import { knownClass } from './classCatalog';
import { SPELL_BOOK_LABELS } from '../bookLabels';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import type { ClassSpellLevelsDto } from '../boundary/loadClassSpellLevels';
import type { SpellSelectionDto } from '../boundary/loadSavedCharacterDetail';
import type { AcquisitionModeDto, SpellWayInDto } from '../boundary/addSpellSelection';
import type { ProgressionLedgerDto } from '../boundary/listProgressionLedger';
import { buildSpellsPerDaySurface } from './spellsPerDayModel';
import { mapSpellCatalogEntries, type ItemPickerEntry } from './itemPickerFilter';
import type { ExplanationDto } from '../boundary/loadSavedCharacterDetail';
import { domainsFor, knownQuotas, spellFacets } from './spellDialogModel';

/**
 * Pure logic backing `SpellsTab`: resolving each persisted
 * `spellsSelected` entry to its real spell-catalog record so the sheet can
 * render a name, school, level and effect text instead of a bare internal
 * id. A class that knows its whole class list picks no spell, so its rows are
 * the class list itself (`withWholeClassLists`), derived for the view and
 * never saved.
 *
 * Why this exists (traced against source, not assumed): `SpellsTab`
 * previously rendered *only* `corpusDerived.schoolCoverage`, and
 * `load_saved_character` (`character_hub.rs`, the
 * `compute_pilot_with_corpus(&envelope.character_input,
 * corpus_fixture_bundle())` call) builds that section against
 * `corpus_fixtures.rs`'s bundled fixture set — whose `SPELL_FIXTURES` is
 * literally two files, `spell_abjuration.txt` and `spell_illusion.txt`.
 * Any other spell a character actually held resolved against nothing, fell
 * into `CorpusDerivedDto.unresolvedSpellIds`, and reached the player as a
 * raw id string in a "not shown (outside demo corpus)" line. All 652 real
 * records — with level and effect text — were present in
 * `rules_tables::crb::spell_list::SPELL_LIST` the whole time and already
 * served over the working `list_spells` command that the Add Spell picker
 * uses. Same defect shape as the feats one `featsTabModel.ts` fixed: the
 * data was ingested and correct everywhere except where a player looks.
 *
 * Per the operator's standing ruling, a spell's real description *is* a
 * legitimate deliverable — this tab computes no slots, DCs or
 * prepared/known posture, and does not pretend to.
 *
 * ## Spell level is per class, and this module resolves it per row
 *
 * A catalog record's own `level` is the MINIMUM spell level across every
 * class named in its corpus `CLASSES:` tag — it belongs to whichever class
 * gets the spell earliest, not to the character reading the sheet.
 * `Hideous Laughter` is `CLASSES:Bard=1|Sorcerer,Wizard=2`, so the record
 * carries 1 and every Wizard saw "Level 1" for a spell a Wizard learns at
 * 2. Re-derived from the shipped tables: **67 of the 580 spells on the
 * Wizard list** showed a wrong number that way, every one biased low; the
 * other casting classes have the same defect at their own rates (Druid
 * 19.2%, Cleric 15.6%, Bard 4.9%).
 *
 * **The multiclass rule: each row is resolved against its own persisted
 * `sourceClassId`.** Every `SpellSelectionDto` already records which held
 * class the spell was learned from, so there is nothing to arbitrate — a
 * Wizard 3 / Bard 2 who holds Hideous Laughter twice sees the Bard row at
 * 1 and the Wizard row at 2, both correct, with no "primary class"
 * tiebreak and no rule that could silently pick the wrong one. This is
 * deliberately NOT a per-character choice: the alternative (resolve every
 * spell against one class) would be a fresh way to show a wrong number to
 * the exact characters the fix is for.
 *
 * **Three outcomes, kept distinct** (`ResolvedSpellEntry.classLevelStatus`),
 * because they are different facts and read differently to a player:
 * the class's level is known; the class has a list and this spell is not
 * on it; or no list for that class exists here. The last case still shows
 * the record's own number — it is real data — but explicitly labelled as
 * the lowest class level rather than presented as this class's. Nothing
 * ever falls back to the record level wearing a class's name, which is
 * precisely the defect being removed (`docs/governance/no-stub-mvp-doctrine.md`).
 */

/**
 * Why a row does or does not carry a class-specific spell level.
 *
 * - `'class-level'` — the engine has a list for the row's source class and
 *   the spell is on it; `classLevel` is that class's real level.
 * - `'not-on-class-list'` — the engine has a list for that class and the
 *   spell is not on it, i.e. no member of that class can cast it at all.
 * - `'class-list-unknown'` — no list for that source class reached this
 *   model (never ingested, not requested, or not loaded yet). Knowable in
 *   principle for Magus/Summoner/Oracle, but not known here.
 */
export type SpellClassLevelStatus = 'class-level' | 'not-on-class-list' | 'class-list-unknown';

export interface ResolvedSpellEntry {
  /** The exact `spellId` as persisted, unchanged. */
  raw: string;
  /**
   * The catalog record's `key` when one resolved, else `raw` verbatim; a
   * stand-in key reads as an unnamed spell of its school (`shownName`).
   * Callers render this directly — a selection is never dropped or blanked
   * just because the catalog has no row for it.
   */
  name: string;
  /** Which book the resolved record came from, or `null` when unresolved. */
  book: string | null;
  /** `null` rather than a fabricated value when nothing resolved. */
  school: string | null;
  /**
   * The catalog record's own level — the MINIMUM across every class named
   * in its corpus `CLASSES:` tag, so it is nobody's level in particular.
   * Kept verbatim for provenance; render `classLevel` instead wherever a
   * character's own class is in play.
   */
  level: number | null;
  /**
   * The spell's level for THIS row's `sourceClassId`. `null` whenever
   * `classLevelStatus` is not `'class-level'` — never back-filled from
   * `level`, which is the wrong number this field exists to replace.
   */
  classLevel: number | null;
  /** Which of the three per-class outcomes this row landed in. */
  classLevelStatus: SpellClassLevelStatus;
  /** The spell's real effect text, or `null` when nothing resolved. */
  effectText: string | null;
  /** The record's component codes verbatim (`"V, S, M"`), or `null` when the record holds none. */
  components: string | null;
  /** Whether a real catalog record backed this row. */
  resolved: boolean;
  /** Persisted verbatim — how the character holds the spell; `null` for a spell listed off the class list, not held. */
  acquisitionMode: AcquisitionModeDto | null;
  /** Persisted verbatim — which held class the spell was learned from. */
  sourceClassId: string;
}

/**
 * Folds a persisted `spellId` or a catalog `key` to a comparable identity:
 * lowercase, alphanumeric only.
 *
 * Exact-match is the primary path and the common case — `spell_resolver.rs`
 * matches `spell.name == spell_id` and `SPELL_LIST` by `entry.key ==
 * spell_id`, and the Add Spell picker pushes `entry.key` straight from the
 * catalog, so a spell added in-app round-trips byte-identical. The fold is
 * defensive only, covering apostrophe/case drift in ids that entered by
 * another route (e.g. an imported character, or `"mages disjunction"` for
 * `"Mage's Disjunction"`). It deliberately does NOT strip a prefix the way
 * `normalizeFeatIdentity` does: spell ids carry no `spell:` prefix anywhere
 * in the backend, so inventing one here would be guessing.
 */
function normalizeSpellIdentity(raw: string): string {
  return raw.toLowerCase().replace(/[^a-z0-9]/g, '');
}

/**
 * The distinct `sourceClassId`s these selections reference, sorted.
 *
 * This is exactly the argument `loadClassSpellLevels` should be called
 * with: a character never pulls a spell list it holds no spells from, and
 * sorting keeps the request stable across re-renders so the result can be
 * cached on it.
 */
export function spellSourceClassIds(spellsSelected: SpellSelectionDto[]): string[] {
  return [...new Set(spellsSelected.map((selection) => selection.sourceClassId))].sort();
}

/** A spell the tab shows: a held pick, or (`acquisitionMode: null`) a spell of a whole class list. */
export type ShownSpell = Omit<SpellSelectionDto, 'acquisitionMode'> & { acquisitionMode: AcquisitionModeDto | null };

/** Every class with a spells-per-day engine row, as `class:<token>`. */
export function castingClassIds(explanations: readonly ExplanationDto[]): string[] {
  return [...new Set(buildSpellsPerDaySurface(explanations).rows.map((row) => `class:${row.classToken}`))];
}

/** The loaded classes that know their whole class list, where the app holds that list. */
export function wholeListClassIds(classSpellLevels: readonly ClassSpellLevelsDto[]): string[] {
  return classSpellLevels.filter((entry) => entry.knowsWholeList && entry.known).map((entry) => entry.classId);
}

/**
 * The held picks, and before them every spell of each whole-list class at the spell levels it casts
 * (a per-day row above 0). A held pick that is listed for its class is left out, so it shows once.
 */
export function withWholeClassLists(
  held: SpellSelectionDto[],
  classSpellLevels: readonly ClassSpellLevelsDto[],
  explanations: readonly ExplanationDto[]
): ShownSpell[] {
  const wholeList = new Set(wholeListClassIds(classSpellLevels));
  const listed = classSpellLevels
    .filter((entry) => wholeList.has(entry.classId))
    .flatMap((entry) => {
      const castable = new Set(castableSpellLevels(explanations, entry.classId));
      return entry.entries
        .filter((spell) => castable.has(spell.level))
        .map((spell): ShownSpell => ({ spellId: spell.key, sourceClassId: entry.classId, acquisitionMode: null }));
    });
  if (listed.length === 0) return held;
  const identity = (spell: ShownSpell) => `${spell.sourceClassId}|${normalizeSpellIdentity(spell.spellId)}`;
  const shown = new Set(listed.map(identity));
  return [...listed, ...held.filter((spell) => !shown.has(identity(spell)))];
}

/** The corpus's internal stand-in for a name the book's licence holds back; never shown to a player. */
const STAND_IN_NAME = 'Codex-Named Unit';

/** The name a row shows: its key, or for a stand-in key what the record does say, its school. */
function shownName(key: string, school: string | null): string {
  if (!key.startsWith(STAND_IN_NAME)) return key;
  return school === null ? 'Unnamed spell' : `Unnamed ${school.toLowerCase()} spell`;
}

/**
 * Resolves every persisted spell selection against the loaded catalog and
 * the per-class spell levels. Returns one row per input, in input order —
 * never fewer, so a caller can rely on this list being parallel to
 * `spellsSelected`.
 *
 * `classSpellLevels` is the `classes` array of a `list_class_spell_levels`
 * response. An empty array — a failed or not-yet-finished load — leaves
 * every row `'class-list-unknown'`, which renders as a labelled record
 * level rather than a class level nobody verified.
 */
export function resolveSelectedSpellEntries(
  spellsSelected: readonly ShownSpell[],
  catalog: SpellCatalogEntryDto[],
  classSpellLevels: ClassSpellLevelsDto[] = []
): ResolvedSpellEntry[] {
  const byIdentity = new Map<string, SpellCatalogEntryDto>();
  for (const entry of catalog) {
    // First writer wins, so an exact-key record is never displaced by a
    // later record that merely folds to the same identity.
    const identity = normalizeSpellIdentity(entry.key);
    if (!byIdentity.has(identity)) {
      byIdentity.set(identity, entry);
    }
  }

  // Folded on the same identity as the catalog, so a stored id that needs
  // the fold to reach its catalog record reaches its class level too.
  const levelsByClass = new Map<string, Map<string, number>>();
  for (const classEntry of classSpellLevels) {
    if (!classEntry.known) {
      // A class the engine cannot answer for is deliberately absent from
      // this map — it must read as unknown, not as an empty list, which
      // would wrongly claim the class casts nothing.
      continue;
    }
    const byKey = new Map<string, number>();
    for (const entry of classEntry.entries) {
      const identity = normalizeSpellIdentity(entry.key);
      if (!byKey.has(identity)) {
        byKey.set(identity, entry.level);
      }
    }
    levelsByClass.set(classEntry.classId, byKey);
  }

  return spellsSelected.map((selection) => {
    const identity = normalizeSpellIdentity(selection.spellId);
    const matched = byIdentity.get(identity) ?? null;
    const classList = levelsByClass.get(selection.sourceClassId) ?? null;

    let classLevel: number | null = null;
    let classLevelStatus: SpellClassLevelStatus = 'class-list-unknown';
    if (classList !== null && (matched !== null || selection.acquisitionMode === null)) {
      // Look up under the catalog record's canonical key as well as the
      // stored id's own fold, so either spelling reaches the same answer.
      const found = classList.get(normalizeSpellIdentity(matched?.key ?? selection.spellId)) ?? classList.get(identity);
      if (found === undefined) {
        // The class has a real list and this spell is not on it — a fact,
        // not a gap. Saying so beats showing a level that is not theirs.
        classLevelStatus = 'not-on-class-list';
      } else {
        classLevel = found;
        classLevelStatus = 'class-level';
      }
    }
    // An unresolved held pick (matched === null) stays 'class-list-unknown':
    // with no catalog record behind it, the row makes no claims at all. A
    // listed spell came off the class list, so its level is known.

    return {
      raw: selection.spellId,
      name: shownName(matched?.key ?? selection.spellId, matched?.school ?? null),
      book: matched?.book ?? null,
      // These stay `null` both when nothing resolved AND when the resolved
      // record genuinely lacks the field (a real `apg_spells.lst` gap —
      // see `SpellCatalogEntryDto`). Callers render the absence either way
      // rather than substituting a plausible-looking value.
      school: matched?.school ?? null,
      level: matched?.level ?? null,
      classLevel,
      classLevelStatus,
      effectText: matched?.description ?? null,
      components: matched?.components ?? null,
      resolved: matched !== null,
      acquisitionMode: selection.acquisitionMode,
      sourceClassId: selection.sourceClassId,
    };
  });
}

/** A row of a section: the resolved spell, how it came into a spellbook, and whether it can be cast now. */
export interface SpellTabRow extends ResolvedSpellEntry {
  /** A spellbook class's known spell: "add" or "copy", from the level history. `null` otherwise. */
  wayIn: SpellWayInDto | null;
  /** A spellbook spell of a level its class has no spells per day at yet. */
  notCastableYet: boolean;
}

/** One section of the Spells tab: a spell level, its heading, its per-day, known and book lines and its rows. */
export interface SpellLevelSection {
  /** `null` for the rows with no level for their own class. */
  level: number | null;
  heading: string;
  /** `"Wizard: 4 per day"`, one per class with a per-day engine row at this level. */
  perDay: string[];
  /** `"Sorcerer: known 2 of 3"`, one per class with a spells-known engine row at this level. */
  known: string[];
  /** `"Wizard: 5 of 7 left at this level"`: what "Add to spellbook" may still add at this level. */
  spellbook: string[];
  rows: SpellTabRow[];
}

/** A spellbook's bounds: `class_spell.wizard.spellbook_size.spell_level_0`, `class_spell.um.magus.spellbook_size.spell_level_2_and_higher`. */
const SPELLBOOK_ID = /^class_spell\.(?:.+\.)?([a-z_]+)\.spellbook_size\.spell_level_(\d+)(_and_higher)?$/;

/** The engine's spellbook rows for `classId`: level 0 bounds cantrips alone, level n (n >= 1) bounds n and higher. */
function spellbookBounds(explanations: readonly ExplanationDto[], classId: string): Map<number, number> {
  const bounds = new Map<number, number>();
  for (const row of explanations) {
    const match = SPELLBOOK_ID.exec(row.id);
    if (match !== null && `class:${match[1]}` === classId) bounds.set(Number(match[2]), row.value);
  }
  return bounds;
}

/** A psionic class's manifesting rows: `class_feature.untabled.psion.psion_manifesting.power_points` (print's `power_id`). */
const POWER_ID = /^class_feature\.untabled\.([a-z_]+)\.([a-z_]+)_manifesting\.(power_points|powers_known|max_power_level)$/;

/** A class that manifests powers: its engine rows for power points per day, powers known and its highest power level. */
export interface PsionicClass {
  classId: string;
  powerPoints: number | null;
  powersKnown: number | null;
  highestLevel: number | null;
}

/** The psionic classes the engine emits manifesting rows for, in engine order. */
export function psionicClasses(explanations: readonly ExplanationDto[]): PsionicClass[] {
  const found = new Map<string, PsionicClass>();
  for (const row of explanations) {
    const match = POWER_ID.exec(row.id);
    if (match === null || match[1] !== match[2]) continue;
    const classId = `class:${match[1]}`;
    const entry = found.get(classId) ?? { classId, powerPoints: null, powersKnown: null, highestLevel: null };
    if (match[3] === 'power_points') entry.powerPoints = row.value;
    else if (match[3] === 'powers_known') entry.powersKnown = row.value;
    else entry.highestLevel = row.value;
    found.set(classId, entry);
  }
  return [...found.values()];
}

/**
 * The Powers lines, one per psionic class: `"Psion: 3 power points per day · known 1 of 3 powers ·
 * highest power level 1"`. The per-day number is the power point total, not slots; N counts the
 * class's distinct known powers, M is the engine's powers-known row. Every number is an engine row.
 */
export function powerLines(resolved: ResolvedSpellEntry[], explanations: readonly ExplanationDto[]): string[] {
  const value = (n: number | null) => (n === null ? '—' : String(n));
  return psionicClasses(explanations).map((psionic) => {
    const known = new Set(resolved.filter((row) => row.sourceClassId === psionic.classId && row.acquisitionMode === 'Known').map((row) => row.raw.toLowerCase())).size;
    return `${describeSourceClass(psionic.classId)}: ${value(psionic.powerPoints)} power points per day · known ${known} of ${value(psionic.powersKnown)} powers · highest power level ${value(psionic.highestLevel)}`;
  });
}

/** The Items section: each `item_spell.*` engine row's detail (the item, the spell, its uses), verbatim, in engine order. */
export function itemSpellLines(explanations: readonly ExplanationDto[]): string[] {
  return explanations.filter((row) => row.id.startsWith('item_spell.')).map((row) => row.detail);
}

/** The class keeps a spellbook: the engine states its spellbook size (E8.1's `spellbook` kind). */
export function spellbookClass(explanations: readonly ExplanationDto[], classId: string): boolean {
  return spellbookBounds(explanations, classId).size > 0;
}

/** The spell levels `classId` casts now: those with a per-day engine row above 0, lowest first. */
export function castableSpellLevels(explanations: readonly ExplanationDto[], classId: string): number[] {
  return buildSpellsPerDaySurface(explanations)
    .rows.filter((row) => `class:${row.classToken}` === classId && row.count > 0)
    .map((row) => row.spellLevel);
}

/** The level history's copied spells, as `class id|spell id` (lowercase); every other spell came in by "add". */
export function copiedSpellKeys(ledger: ProgressionLedgerDto): Set<string> {
  const spells = [...ledger.levels.flatMap((level) => level.spells), ...ledger.withoutLevel.spells];
  return new Set(spells.filter((spell) => spell.wayIn === 'copy').map((spell) => `${spell.classId}|${spell.id.toLowerCase()}`));
}

/**
 * What "Add to spellbook" may still add at `level`: the engine's bound for that level, less the
 * spells that came in by "add" under every bound that reaches it (a copied spell takes no room) —
 * the rule `spellbook_add_refusal_at_root` refuses by. `null` when no bound names the level.
 */
function spellbookRoom(bounds: Map<number, number>, added: number[], level: number): { left: number; limit: number } | null {
  const limit = bounds.get(level);
  if (limit === undefined) return null;
  const reaching = level === 0 ? [0] : [...bounds.keys()].filter((bound) => bound >= 1 && bound <= level);
  const left = Math.min(
    ...reaching.map((bound) => bounds.get(bound)! - added.filter((at) => (bound === 0 ? at === 0 : at >= bound)).length)
  );
  return { left: Math.max(left, 0), limit };
}

/**
 * The Spells tab's sections: one per spell level (0, 1, 2, …), lowest first, then the rows with no
 * class level ("Level not known") — a row is never filed under the record's minimum-across-classes
 * level, which is nobody's level. No arcane/divine grouping (D-17). A level the engine caps for a
 * class that knows spells, or gives spells per day at, gets its section even when it is still empty;
 * its cap M is the engine's spells-known row, and N counts that class's `Known` rows at that level.
 *
 * A spellbook class (`spellbookClass`) also reads, per level, how many more spells "Add to spellbook"
 * may put in (`copied`: the level history's copied spells, `copiedSpellKeys`; `null` while it has
 * not loaded, when no way in or room is claimed), each known spell's way in, and a spell of a level
 * it has no spells per day at yet is marked "not castable yet".
 *
 * A psionic class (`psionicClasses`) adds a section for each power level from 1 to its highest
 * (the engine's `max_power_level` row); a level only its powers reach is headed "Power level N".
 * Its power points and powers known are the Powers lines (`powerLines`), not a per-level line.
 */
/**
 * The tab's first sentence. Without the snapshot's spellbook block no save DC is shown, so it says so;
 * it names spells per day as missing only when no section prints an engine per-day line.
 */
export function spellsTabOpening(sections: readonly SpellLevelSection[], hasSpellbook: boolean): string {
  const lead = 'Spells this character knows, from the real spell catalog.';
  if (hasSpellbook) return `${lead} Save DCs and slot totals below are real computed values.`;
  const perDayShown = sections.some((section) => section.perDay.length > 0);
  return `${lead} ${perDayShown ? 'Save DCs are' : 'Save DCs and spells per day are'} not shown for this build yet.`;
}

export function spellLevelSections(
  resolved: ResolvedSpellEntry[],
  explanations: readonly ExplanationDto[],
  copied: ReadonlySet<string> | null = null
): SpellLevelSection[] {
  const psionic = psionicClasses(explanations);
  const psionicIds = new Set(psionic.map((entry) => entry.classId));
  // A manifester's cap is its one powers-known row (the Powers line); the class record's per-level known table is not a per-level cap here.
  const quotas = knownQuotas(explanations).filter((quota) => !psionicIds.has(`class:${quota.classToken}`));
  const perDay = buildSpellsPerDaySurface(explanations).rows;
  const bookClasses = new Set(resolved.map((row) => row.sourceClassId).filter((classId) => spellbookClass(explanations, classId)));
  const rows: SpellTabRow[] = resolved.map((row) => {
    const book = bookClasses.has(row.sourceClassId);
    const castable = book ? castableSpellLevels(explanations, row.sourceClassId) : [];
    return {
      ...row,
      wayIn: book && copied !== null && row.acquisitionMode === 'Known' ? (copied.has(`${row.sourceClassId}|${row.raw.toLowerCase()}`) ? 'copy' : 'add') : null,
      notCastableYet: book && row.classLevel !== null && castable.length > 0 && !castable.includes(row.classLevel),
    };
  });
  const levels = new Set<number>([...quotas.map((quota) => quota.spellLevel), ...perDay.map((row) => row.spellLevel)]);
  for (const row of rows) {
    if (row.classLevel !== null) levels.add(row.classLevel);
  }
  // A psionic class's power levels, 1 to its highest, each get a section; a level only powers reach is headed "Power level N".
  const powerLevels = new Set(psionic.flatMap((entry) => Array.from({ length: Math.max(entry.highestLevel ?? 0, 0) }, (_, index) => index + 1)));
  for (const level of powerLevels) levels.add(level);
  const powersOnly = (level: number) =>
    !quotas.some((quota) => quota.spellLevel === level) &&
    !perDay.some((row) => row.spellLevel === level) &&
    rows.filter((row) => row.classLevel === level).every((row) => psionicIds.has(row.sourceClassId)) &&
    (powerLevels.has(level) || rows.some((row) => row.classLevel === level));
  const added = (classId: string): number[] => {
    const seen = new Set<string>();
    return rows
      .filter((row) => row.sourceClassId === classId && row.wayIn === 'add' && row.classLevel !== null && !seen.has(row.raw.toLowerCase()) && seen.add(row.raw.toLowerCase()))
      .map((row) => row.classLevel!);
  };
  const sections: SpellLevelSection[] = [...levels]
    .sort((a, b) => a - b)
    .map((level) => ({
      level,
      heading: psionicIds.size > 0 && powersOnly(level) ? `Power level ${level}` : `Level ${level}`,
      perDay: perDay
        .filter((row) => row.spellLevel === level)
        .map((row) => `${describeSourceClass(`class:${row.classToken}`)}: ${row.count} per day${row.basis === 'base' ? ' (class table only)' : ''}`),
      known: quotas
        .filter((quota) => quota.spellLevel === level)
        .map((quota) => {
          const classId = `class:${quota.classToken}`;
          const n = rows.filter((row) => row.sourceClassId === classId && row.acquisitionMode === 'Known' && row.classLevel === level).length;
          return `${describeSourceClass(classId)}: known ${n} of ${quota.count}`;
        }),
      spellbook:
        copied === null
          ? []
          : [...bookClasses].flatMap((classId) => {
              const room = castableSpellLevels(explanations, classId).includes(level) ? spellbookRoom(spellbookBounds(explanations, classId), added(classId), level) : null;
              return room === null ? [] : [`${describeSourceClass(classId)}: ${room.left} of ${room.limit} left at this level`];
            }),
      rows: rows.filter((row) => row.classLevel === level),
    }));
  const unlevelled = rows.filter((row) => row.classLevel === null);
  if (unlevelled.length > 0) {
    sections.push({ level: null, heading: 'Level not known', perDay: [], known: [], spellbook: [], rows: unlevelled });
  }
  return sections;
}

/**
 * Human-readable label for a `class:foo` id, via the served class roster (`classCatalog.ts`:
 * every census class, offered or withheld, so a prestige class taken at level-up reads its own
 * label), falling back to a title-cased derivation
 * of the id itself (mirroring `characterProgression.ts`'s `parseOneClass`)
 * rather than showing the raw token or inventing a name.
 */
function describeSourceClass(classId: string): string {
  if (classId.startsWith('override:')) {
    return 'Allowed by override';
  }
  const option = knownClass(classId);
  if (option) {
    return option.label;
  }
  const derived = classId
    .split(':')
    .slice(1)
    .join(' ')
    .replace(/_/g, ' ')
    .replace(/\b\w/g, (character) => character.toUpperCase());
  return derived || classId;
}

/** How one held spell's provenance line reads, e.g. `"Prepared · Wizard"`, `"Known · Wizard · copied from a spellbook"`; `null` for a listed spell. */
export function describeSpellAcquisition(entry: ResolvedSpellEntry & { wayIn?: SpellWayInDto | null }): string | null {
  if (entry.acquisitionMode === null) return null;
  const way = entry.wayIn === 'copy' ? ' · copied from a spellbook' : entry.wayIn === 'add' ? ' · added to the spellbook' : '';
  return `${entry.acquisitionMode} · ${describeSourceClass(entry.sourceClassId)}${way}`;
}

/**
 * The level clause of the detail line, or `null` when no honest one can be
 * written. Never states a bare "Level N" — every number it emits is
 * qualified by whose level it is.
 *
 * - class level known -> `"Wizard level 2"`
 * - spell off that class's list -> `"Not on the Bard spell list"`
 * - no list for that class -> `"Lowest class level 1"`, the record's own
 *   number under a label naming what it actually measures (the minimum
 *   across every class on the record), or `null` if the record has none.
 */
function describeSpellLevelClause(entry: ResolvedSpellEntry): string | null {
  const className = describeSourceClass(entry.sourceClassId);
  switch (entry.classLevelStatus) {
    case 'class-level':
      return entry.classLevel === null ? null : `${className} level ${entry.classLevel}`;
    case 'not-on-class-list':
      return `Not on the ${className} spell list`;
    case 'class-list-unknown':
      return entry.level === null ? null : `Lowest class level ${entry.level}`;
  }
}

/**
 * The Add Spell picker's rows for `sourceClassId` — narrowed to the spells
 * that class can actually learn.
 *
 * `sourceClassId` is the same class `resolveSpellRouting` will attribute
 * the pick to, so the list the player browses and the list the mutation is
 * validated against are the same list. `classSpellLevels` is a
 * `list_class_spell_levels` response's `classes` array.
 *
 * ## The defect this closes
 *
 * The picker loaded `list_spells` unfiltered and offered all **1185**
 * catalog records to everyone. For a Wizard 1, **543** of those are on no
 * wizard list in any ingested book — Cleric-only, Druid-only, Bard-only,
 * Alchemist-only spells no wizard can ever learn — and every one of them
 * was accepted and persisted under `class:wizard`. Numbers re-derived from
 * the shipped tables by `tests/corpus_catalogs/known_wizard_spells_must_be_on_the_wizard_list.rs`,
 * not quoted from memory.
 *
 * ## What is filtered, and what deliberately is not
 *
 * **Filtered: class-list membership.** A spell not on the routed class's
 * own list is removed, because no amount of levelling makes it legal. The
 * engine refuses it too (`class_spell_membership_refusal` in
 * `pilot_compute.rs`); this stops the picker from *offering* a pick the
 * engine would then reject.
 *
 * **Spell level: by the way in.** PF1 CRB *Spellbooks* caps only the two
 * free spells gained at each new level ("of spell levels he can cast"), so
 * "Add to spellbook" passes `onlyLevels` (`castableSpellLevels`) and offers
 * only the levels the class casts now. *Spells Copied from Another's
 * Spellbook or a Scroll* places no character-level restriction on what a
 * wizard may add to her book, so "Copy from a spellbook" (and a caster with
 * no book) passes none: a Wizard 1 holding a 9th-level wizard spell she
 * cannot yet prepare is a legal PF1 character. Each row
 * states the level **for this class** (`"Wizard level 9"`), which is the
 * number the player needs and the number the unfiltered picker got wrong:
 * a catalog record's own `level` is the minimum across every class in its
 * `CLASSES:` tag, so `Hideous Laughter` read "Level 1" to a Wizard who
 * learns it at 2.
 *
 * ## A class with no ingested list is not narrowed
 *
 * `known: false` (Magus, Summoner, Oracle) means no membership fact
 * exists here. Narrowing on a rule this crate does not have would be
 * inventing one, so the full catalog is offered with the record's own
 * level under its honest `"Lowest class level"` label — the same wording
 * `SpellCatalogScreen` and the Spells tab already use for that case (see
 * `docs/governance/no-stub-mvp-doctrine.md`).
 */
export function buildSpellPickerOffering(
  catalog: SpellCatalogEntryDto[],
  classSpellLevels: ClassSpellLevelsDto[],
  sourceClassId: string | null,
  onlyLevels?: readonly number[]
): ItemPickerEntry[] {
  const classEntry =
    sourceClassId === null
      ? undefined
      : classSpellLevels.find((entry) => entry.classId === sourceClassId && entry.known);

  if (!classEntry || sourceClassId === null) {
    // Deliberately the same mapping the picker used before this function
    // existed, reused rather than restated: when nothing can be narrowed,
    // nothing about the rows should change either.
    return mapSpellCatalogEntries(catalog);
  }

  // Folded on the same identity as `resolveSelectedSpellEntries`, so a
  // catalog key and a class-list key that differ only in punctuation or
  // case still join — the picker and the sheet must agree on membership or
  // a spell could be offered here and unresolvable there.
  const levelByIdentity = new Map<string, number>();
  for (const entry of classEntry.entries) {
    const identity = normalizeSpellIdentity(entry.key);
    if (!levelByIdentity.has(identity)) {
      levelByIdentity.set(identity, entry.level);
    }
  }

  const className = describeSourceClass(sourceClassId);
  const entries: ItemPickerEntry[] = [];
  for (const entry of catalog) {
    const classLevel = levelByIdentity.get(normalizeSpellIdentity(entry.key));
    if (classLevel === undefined || (onlyLevels !== undefined && !onlyLevels.includes(classLevel))) {
      continue;
    }
    entries.push({
      key: entry.key,
      // The spell catalog DTO has no separate display-name field — `key`
      // is the spell's real corpus identity and doubles as the name.
      name: entry.key,
      // The class's own level replaces the record's minimum-across-classes
      // one; `school` is still omitted rather than defaulted when the
      // corpus row genuinely lacks it (a real `apg_spells.lst` gap).
      detail: [SPELL_BOOK_LABELS[entry.book] ?? entry.book, entry.school, `${className} level ${classLevel}`]
        .filter((part): part is string => part !== null)
        .join(' · '),      facets: spellFacets(classLevel, entry.school, domainsFor(sourceClassId.replace(/^class:/, ''), entry)),
    });
  }

  return entries;
}

/**
 * The book + school + level line, e.g.
 * `"CRB · Enchantment · Wizard level 2"`.
 *
 * Each part is included only when it is genuinely known, so a resolved APG
 * record whose corpus row carries no `SCHOOL:`/`CLASSES:` token reads
 * `"APG"` rather than claiming a school or level it does not have.
 * Returns `null` when nothing at all is known — an unresolved row must
 * make no claim rather than render a placeholder that looks like data.
 *
 * The level clause is always attributed (see `describeSpellLevelClause`).
 * The bare `"Level 1"` this line once carried was the record's minimum
 * across classes presented as if it were the reader's own — the defect
 * this model now fixes.
 */
export function describeSpellSchoolAndLevel(entry: ResolvedSpellEntry): string | null {
  const parts: string[] = [];
  if (entry.book !== null) {
    parts.push(SPELL_BOOK_LABELS[entry.book] ?? entry.book);
  }
  if (entry.school !== null) {
    parts.push(entry.school);
  }
  const levelClause = describeSpellLevelClause(entry);
  if (levelClause !== null) {
    parts.push(levelClause);
  }
  return parts.length === 0 ? null : parts.join(' · ');
}
