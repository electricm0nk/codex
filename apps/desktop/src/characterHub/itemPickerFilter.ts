import type { EquipmentCatalogEntryDto } from '../boundary/loadEquipmentCatalog';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import type { FeatCatalogEntryDto } from '../boundary/listFeats';
import type { MarketCategory, MarketEntryDto, MarketVariantDto } from '../boundary/listMarket';
import type { ActiveStateDto } from '../boundary/addEquipmentSelection';
import { copperToGp } from '../boundary/characterMoney';
import { spellFacets, type SpellFacets } from './spellDialogModel';
import { EQUIPMENT_CATEGORY_ORDER, equipmentCategoryFor } from './equipmentCategories';
import { applyMarketFilters, filterOptions, MARKET_FILTERS, OTHER, type FilterEntry } from './marketFilters';

/**
 * Pure logic backing `ItemPickerModal`: mapping the two real catalog DTOs
 * (equipment, spell — otherwise shaped nothing alike) onto one generic
 * display row, and filtering those rows by the search box's text. Kept
 * separate from the React component so it's unit-testable without a DOM
 * (this repo has no jsdom/testing-library — see `characterSheetRefresh.ts`
 * for the same split applied to the mutation-outcome mapping).
 */

export interface ItemPickerEntry {
  /** The catalog `key` — what gets sent back as `itemId` / `spellId` on select. */
  key: string;
  name: string;
  detail: string;
  /**
   * Feat entries only: `'Weapon'`, `'Skill'` or `'SpellSchool'` when this
   * feat needs a chosen target, absent otherwise.
   *
   * Carried on the picker entry so the Add Feat flow can tell, at the
   * moment of the pick, whether a second target step is required — without
   * re-querying the catalog or hardcoding a list of chooser feats in the
   * frontend, which would be rules knowledge duplicated out of the engine.
   */
  chooserTargetKind?: string | null;
  /**
   * True when this row must be shown but not selectable — a feat whose real
   * corpus prerequisites this character does not meet.
   *
   * When listed it is greyed and explained: a player can see why their build
   * cannot take Improved Two-Weapon Fighting, and offering it and then refusing
   * the mutation is the offered-then-refused shape the no-stub doctrine calls a
   * dead affordance. The Add Feat picker leaves these rows out while its "Hide
   * feats I don't qualify for" box is ticked (`visibleItemPickerEntries`).
   */
  disabled?: boolean;
  /**
   * Why this row is disabled. Required whenever `disabled` is true — a
   * greyed-out row with no reason is exactly as unhelpful as no enforcement.
   */
  disabledReason?: string;
  /**
   * A note shown on a row that IS selectable: prerequisites the rules engine
   * could not evaluate. Never a reason to disable.
   */
  unverifiedNote?: string;
  /**
   * Which category this row belongs to in the picker's category list (equipment kinds today).
   * Absent for catalogs with no categories; a row with none is filed under `Uncategorized` when
   * the picker does show categories.
   */
  group?: string;
  /** Values the picker's filters read (a spell's `Level`, `School` and `Domain`); see `spellFilterColumns`. */
  facets?: SpellFacets;
}

/** Friendly labels for `EquipmentCategory` variants — mirrors `EquipmentCatalogScreen`'s own map. */
const EQUIPMENT_CATEGORY_LABELS: Record<string, string> = {
  ArmsArmor: 'Arms & Armor',
  General: 'General',
  MagicItems: 'Magic Items',
  Equipmods: 'Equipment Mods',
};

/**
 * How much corpus description prose one picker row may carry.
 *
 * The picker is a scan-and-select list rendered inside a modal, and the
 * catalog's descriptions are not uniformly short: median 107 characters, but
 * 817 of the 2856 described records run past 200 and the longest is 5971.
 * Pasting those in full turns a 3830-row list into an unscrollable wall.
 *
 * So the picker shows a bounded summary and the **Equipment Catalog screen
 * shows the full text** — a division of labour, not a loss. The bound is
 * marked with an ellipsis whenever it bites, so a truncated line always
 * announces itself rather than reading as the whole description.
 */
export const ITEM_PICKER_DESCRIPTION_MAX_CHARS = 140;

/**
 * Trims description prose to a readable one-liner for a picker row.
 *
 * Cuts on a word boundary rather than mid-word, and appends `…` only when
 * something was actually removed — a description that already fits is
 * returned byte-for-byte, so short rules text (the median case) is never
 * decorated with a truncation mark it does not deserve.
 *
 * Newlines collapse to spaces because the picker row is a single line; the
 * full, paragraph-preserving text is on the catalog screen.
 */
export function summariseItemDescription(
  description: string,
  maxChars: number = ITEM_PICKER_DESCRIPTION_MAX_CHARS
): string {
  const flat = description.replace(/\s+/g, ' ').trim();
  if (flat.length <= maxChars) return flat;

  const cut = flat.slice(0, maxChars);
  const lastSpace = cut.lastIndexOf(' ');
  // A single word longer than the bound has no boundary to cut on; hard-cut
  // it rather than returning the whole thing and defeating the bound.
  const trimmed = (lastSpace > 0 ? cut.slice(0, lastSpace) : cut).replace(/[\s,;:.]+$/, '');
  return `${trimmed}…`;
}

/**
 * `typesError`: why the backend could not read the equipment type data, when it could not. Every row
 * then says so, so a missing category list is stated rather than looking like "everything is
 * uncategorized".
 */
export function mapEquipmentCatalogEntries(
  entries: EquipmentCatalogEntryDto[],
  typesError?: string | null,
): Array<ItemPickerEntry & FilterEntry> {
  return entries.map((entry) => {
    // Unknown/future categories fall back to the raw variant string verbatim
    // rather than a fabricated label.
    const category = EQUIPMENT_CATEGORY_LABELS[entry.category] ?? entry.category;
    // The corpus description prose the Rust adapter already renders. Until this
    // hop existed the field crossed the IPC boundary and was read by nothing,
    // so a player picking equipment saw a bare category label and had no way
    // to tell a Longsword from a Longspear except by name.
    //
    // `null`/blank stays absent: the detail line is then exactly what it was
    // before, not a category followed by a dangling separator.
    const description =
      typeof entry.description === 'string' && entry.description.trim().length > 0
        ? summariseItemDescription(entry.description)
        : null;

    // v0.8 F-7: the corpus gp cost, verbatim, between category and prose.
    // `null` (every PU row) shows nothing — never a fabricated 0 gp. The
    const cost = entry.costGp === null ? null : `${entry.costGp} gp`;
    // v0.8 F-15: weight, same rule — `null` is "no weight recorded", shown as
    // nothing, never as 0 lb (backend keeps `None` distinct on purpose).
    const weight = entry.weightLbs === null ? null : `${entry.weightLbs} lb`;
    return {
      key: entry.key,
      name: entry.name,
      detail: [category, cost, weight, description].filter((part): part is string => part !== null).join(' · '),
      group: equipmentCategoryFor(entry),
      // The raw catalog category and tags, for the Market's filter columns (`marketFilters.ts`).
      category: entry.category,
      types: entry.types,
      ...(typesError ? { unverifiedNote: `Categories unavailable: ${typesError}` } : {}),
    };
  });
}

export function mapSpellCatalogEntries(entries: SpellCatalogEntryDto[]): ItemPickerEntry[] {
  return entries.map((entry) => ({
    key: entry.key,
    // The spell catalog DTO has no separate display-name field (see
    // `SpellCatalogEntryDto`'s doc comment) — `key` is the spell's real
    // corpus identity and doubles as the display name.
    name: entry.key,
    // Book first, since the catalog spans CRB, APG, ACG and ARG and a
    // player picking a spell needs to know which book it comes from.
    // `school`/`level` are omitted rather than defaulted when the corpus
    // row genuinely lacks them (a real `apg_spells.lst` gap), so the
    // detail line never asserts a school or level the corpus never gave.
    //
    // The level is labelled "Lowest class level", not "Level", because
    // that is what the catalog record's own field is: the MINIMUM across
    // every class named in its corpus `CLASSES:` tag. Hideous Laughter is
    // `CLASSES:Bard=1|Sorcerer,Wizard=2`, so it reads 1 here even for a
    // Wizard who learns it at 2. This picker browses all 1185 records
    // across every class, so it has no one class to answer for — unlike
    // the Spells tab, which resolves each row against its own
    // `sourceClassId` via `list_class_spell_levels` (see
    // `spellsTabModel.ts`). Same wording as `SpellCatalogScreen.tsx`,
    // the other cross-class browse.
    detail: [
      entry.book,
      entry.school,
      entry.level === null ? null : `Lowest class level ${entry.level}`,
    ]
      .filter((part): part is string => part !== null)
      .join(' · '),
    // School only: with no one class to answer for, the record's level is a minimum, not a level to filter on.
    facets: spellFacets(null, entry.school),
  }));
}

/**
 * Friendly book labels for `RuleSetId` variants — mirrors the spell
 * catalog's own `book` strings. Every variant `list_feat_catalog` can
 * actually emit needs an entry: a missing one reaches the player as the raw
 * `RuleSetId` variant name (`Arg`, `Pu`) sitting beside properly-coded
 * CRB/APG/ACG rows. `feat_catalog.rs` serves Crb 185, Apg 172, Acg 129, Arg
 * 187 and Pu 17 (690 total), so ARG and PU alone are 204 of the picker's
 * rows. `Bestiary1` is deliberately absent: that book contributes equipment
 * but no feats.
 */
const FEAT_SOURCE_LABELS: Record<string, string> = {
  Crb: 'CRB',
  Apg: 'APG',
  Acg: 'ACG',
  Arg: 'ARG',
  Pu: 'PU',
};

export function mapFeatCatalogEntries(entries: FeatCatalogEntryDto[], admitUnmet = false): ItemPickerEntry[] {
  return entries.map((entry) => ({
    key: entry.key,
    name: entry.name,
    // Book first, then category, then the corpus description — the
    // catalog spans CRB, APG, ACG, ARG and PU, and a player picking a feat
    // needs to know which book it comes from, exactly as
    // `mapSpellCatalogEntries` already does. An unknown/future book falls
    // back to the raw variant string rather than a fabricated label, and
    // the description is omitted rather than invented when the corpus
    // record states no description (a real gap: CRB's "Heighten Spell +N"
    // records and APG's base "Elemental Fist" — see
    // `FeatTableEntry.description`'s own doc comment).
    detail: [FEAT_SOURCE_LABELS[entry.source] ?? entry.source, entry.category, entry.description]
      .filter((part): part is string => Boolean(part))
      .join(' · '),
    chooserTargetKind: entry.chooserTargetKind,
    // `eligibility` is absent on the character-less `listFeats` response,
    // which leaves every row selectable — the previous behaviour, unchanged,
    // for the browse surfaces that have no character to check against.
    // Under the prerequisites override an unmet feat can be added, and still says what it lacks.
    disabled: entry.eligibility ? !entry.eligibility.eligible && !admitUnmet : undefined,
    disabledReason: entry.eligibility?.unavailableReason ?? undefined,
    unverifiedNote:
      entry.eligibility && !entry.eligibility.eligible && admitUnmet
        ? `Allowed by override: ${entry.eligibility.unavailableReason ?? 'prerequisites not met'}`
        : entry.eligibility && entry.eligibility.eligible && entry.eligibility.unverified.length > 0
          ? entry.eligibility.unverified.join('; ')
          : undefined,
  }));
}

/**
 * One sentence describing what the Add Feat picker actually serves, derived
 * from the catalog response itself.
 *
 * The Feats tab's caption used to read *"Add feats from the real CRB feat
 * catalog."* — true when `feat_catalog.rs` served CRB alone, and false from
 * the moment APG, ACG, ARG and PU landed: the catalog serves 690 feats across
 * 5 books, and 204 of them (ARG's 187 and PU's 17) sat behind a caption
 * telling the player they were not there.
 *
 * The point of deriving it is that the replacement cannot rot the same way. A
 * sixth book's feats change this sentence by being in the response, with
 * nobody editing a string. `FEAT_SOURCE_LABELS` is reused so the caption names
 * books exactly as the picker's own rows label them, and an unknown/future
 * book falls back to its raw `RuleSetId` variant rather than being dropped
 * from the count of books.
 *
 * Returns `null` for an empty response — the catalog failed to load or is
 * genuinely empty, and a caption is not the place to guess which.
 */
export function describeFeatCatalogCoverage(entries: readonly FeatCatalogEntryDto[]): string | null {
  if (entries.length === 0) {
    return null;
  }
  const books: string[] = [];
  for (const entry of entries) {
    const label = FEAT_SOURCE_LABELS[entry.source] ?? entry.source;
    if (!books.includes(label)) {
      books.push(label);
    }
  }
  const bookWord = books.length === 1 ? 'book' : 'books';
  const featWord = entries.length === 1 ? 'feat' : 'feats';
  return `Add feats from the real feat catalog: ${entries.length} ${featWord} across ${books.length} ${bookWord} (${books.join(', ')}).`;
}

/** Case-insensitive substring match against either the name or the detail line. */
export function filterItemPickerEntries(entries: ItemPickerEntry[], searchTerm: string): ItemPickerEntry[] {
  const term = searchTerm.trim().toLowerCase();
  if (!term) {
    return entries;
  }
  return entries.filter(
    (entry) => entry.name.toLowerCase().includes(term) || entry.detail.toLowerCase().includes(term)
  );
}

/** The Add Feat picker's checkbox. */
export const HIDE_UNMET_FEATS_LABEL = "Hide feats I don't qualify for";

/** The rows the picker lists: with `hideUnavailable`, none of the disabled ones. */
export function visibleItemPickerEntries(entries: ItemPickerEntry[], hideUnavailable: boolean): ItemPickerEntry[] {
  return hideUnavailable ? entries.filter((entry) => !entry.disabled) : entries;
}

/**
 * What Add would add: the listed row with this key, unless it is disabled. Add is disabled when
 * this is null, so a stale key left by a re-filter or by ticking the box cannot add anything.
 */
export function selectableItemPickerEntry(rows: ItemPickerEntry[], selectedKey: string | null): ItemPickerEntry | null {
  return rows.find((entry) => entry.key === selectedKey && !entry.disabled) ?? null;
}

/** Label a row is filed under in the category list; rows with no group are `Uncategorized`. */
function groupOf(entry: ItemPickerEntry): string {
  return entry.group ?? 'Uncategorized';
}

/** The search box narrowing, then (when `group` is not null) the category narrowing. */
export function filterItemPickerEntriesInGroup(
  entries: ItemPickerEntry[],
  searchTerm: string,
  group: string | null
): ItemPickerEntry[] {
  const searched = filterItemPickerEntries(entries, searchTerm);
  return group === null ? searched : searched.filter((entry) => groupOf(entry) === group);
}

/**
 * Categories that have at least one row matching the search, with how many. Counts follow the
 * search so the list shows where the matches are. Known categories keep their display order;
 * a category this list does not know comes after them, alphabetically; `Uncategorized` is last.
 */
export function itemPickerGroupCounts(
  entries: ItemPickerEntry[],
  searchTerm: string
): Array<{ group: string; count: number }> {
  const counts = new Map<string, number>();
  for (const entry of filterItemPickerEntries(entries, searchTerm)) {
    counts.set(groupOf(entry), (counts.get(groupOf(entry)) ?? 0) + 1);
  }
  // Known categories in display order, then any this list does not know, then Uncategorized last.
  const rank = (group: string) => {
    if (group === 'Uncategorized') return Number.MAX_SAFE_INTEGER;
    const index = EQUIPMENT_CATEGORY_ORDER.indexOf(group);
    return index === -1 ? EQUIPMENT_CATEGORY_ORDER.length : index;
  };
  return [...counts.entries()]
    .map(([group, count]) => ({ group, count }))
    .sort((a, b) => rank(a.group) - rank(b.group) || a.group.localeCompare(b.group));
}

/** A `list_market` row in the picker's row shape, plus what Market buys it at. */
export interface MarketRow extends ItemPickerEntry, FilterEntry {
  /** The plain item's catalog price; `null` when the record has none. */
  priceGp: number | null;
  /** Empty when the row takes no `+N`. */
  variants: MarketVariantDto[];
}

export function mapMarketEntries(entries: MarketEntryDto[]): MarketRow[] {
  const picked = mapEquipmentCatalogEntries(entries);
  return entries
    .map((entry, index) => ({ ...picked[index], priceGp: entry.costGp, variants: entry.variants }))
    .sort((a, b) => a.name.localeCompare(b.name));
}

/** The whole price of `row` at `bonus` (0 plain), as the backend listed it; `null` when it lists none. */
export function marketPriceGp(row: MarketRow, bonus: number): number | null {
  return bonus === 0 ? row.priceGp : row.variants.find((variant) => variant.bonus === bonus)?.priceGp ?? null;
}

export function formatMarketPrice(amount: number | null, currency: string): string {
  return amount === null ? 'No listed price' : `${amount.toLocaleString('en-US', { maximumFractionDigits: 2 })} ${currency}`;
}

/** The rows the Market lists: every row under the chosen filter values (no cap; the list is windowed). */
export function marketShownRows<T extends MarketRow>(rows: T[], category: MarketCategory, chosen: MarketFilterChoice): T[] {
  return applyMarketFilters(category, rows, chosen);
}

export type MarketFilterChoice = Readonly<Record<string, string | null | undefined>>;

/** One filter column as the dialog shows it: its values with counts over the rows the other columns leave. */
export interface MarketFilterColumnView {
  label: string;
  chosen: string | null;
  /** The rows `All` holds: those every other column's choice leaves. */
  total: number;
  options: Array<{ label: string; count: number }>;
}

/** The filter columns for `category` over `rows`; a column whose rows are all `Other` (it would split nothing) is left out. */
export function marketFilterColumns(category: MarketCategory, rows: MarketRow[], chosen: MarketFilterChoice): MarketFilterColumnView[] {
  return MARKET_FILTERS[category]
    .map((col) => {
      const base = applyMarketFilters(category, rows, { ...chosen, [col.label]: null });
      return { label: col.label, chosen: chosen[col.label] ?? null, total: base.length, options: filterOptions(col, base) };
    })
    .filter((col) => col.options.some((option) => option.label !== OTHER));
}

/** The fixed height of one Market row; the windowed list places rows by it. */
export const MARKET_ROW_PX = 30;

/** The rows `[start, end)` to mount for a scroll position, with `overscan` rows either side. */
export function marketWindow(total: number, scrollTop: number, viewportPx: number, overscan = 10): { start: number; end: number } {
  const visible = Math.ceil(viewportPx / MARKET_ROW_PX);
  const top = Math.min(Math.max(0, Math.floor(scrollTop / MARKET_ROW_PX)), Math.max(0, total - visible));
  return { start: Math.max(0, top - overscan), end: Math.min(total, top + visible + overscan) };
}

/** Where a Market purchase went, in the words after its price: worn, carried with the slot refusal, or carried. */
export function marketPlacementWords(activeState: ActiveStateDto, carriedReason: string | null): string {
  if (activeState === 'EquippedActive') {
    return 'worn';
  }
  return carriedReason ? `carried: ${carriedReason}` : 'carried';
}

/** What a buy or sale moved, in gp, off the two balances the backend reported. */
export function marketMoneyMoved(beforeCopper: number, afterCopper: number): number {
  return copperToGp(Math.abs(afterCopper - beforeCopper));
}
