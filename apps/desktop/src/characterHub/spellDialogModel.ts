import type { ClassSpellLevelsDto } from '../boundary/loadClassSpellLevels';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import type { ExplanationDto } from '../boundary/loadSavedCharacterDetail';
import type { CreateSpellDto } from '../boundary/loadCreateCharacter';
import { buildSpellsPerDaySurface, type SpellsPerDayRow } from './spellsPerDayModel';
import type { SharedLimit, TransferItem } from './transferListModel';

/**
 * The Create screen's spells dialog: how many spells of each level the draft character KNOWS (the
 * engine's own spells-known and spellbook-size rows, one quota per class and spell level), the
 * spells that fill each quota, and the race's innate spell-like abilities for the read-only Innate
 * column.
 *
 * Authors no rules data. A spell's level for a class comes from `list_class_spell_levels`; a quota
 * comes from a `*.spells_known.spell_level_<n>` row (a spontaneous caster) or a book's size rows
 * (the wizard's `class_spell.wizard.spellbook_size.*`, the alchemist's and investigator's
 * `*.formula_book_size.*`). A caster that knows its whole list (Cleric, Druid ...)
 * gets no picker: its spells per day are shown as text (operator ruling 2026-10-11). So does a caster
 * the engine states no known count for: per day is not a known-spell quota.
 */

export interface SpellDialogInput {
  /** The draft's classes (`class:<token>`): a whole-list class has no engine row before it casts. */
  heldClassIds: readonly string[];
  perDay: readonly ExplanationDto[];
  /** `draft_spell_options`' `known` rows. */
  known: readonly ExplanationDto[];
  classLevels: readonly ClassSpellLevelsDto[];
  catalog: readonly SpellCatalogEntryDto[];
  innate: readonly string[];
}

/** A caster with no picker on the Create screen, and the sentence that says why and what it casts. */
export interface ReadOnlyCaster {
  classToken: string;
  knowsWholeList: boolean;
  text: string;
}

export interface SpellDialog {
  items: TransferItem[];
  groupLimits: Record<string, number>;
  groupLabels: Record<string, string>;
  /** Pools spanning several levels (a wizard's spells gained after 1st level). */
  sharedLimits: SharedLimit[];
  readOnly: ReadOnlyCaster[];
}

const ID_SEPARATOR = '|';

/** `class_chassis.sorcerer.spontaneous.spells_known.spell_level_1`, `class_spell.acg.bloodrager.spells_known.spell_level_2`. */
const KNOWN_ID = /^class_(?:spell|chassis)\.(?:.+\.)?(?!spontaneous\.)([a-z_]+)\.(?:spontaneous\.)?spells_known\.spell_level_(\d+)$/;

/**
 * A spellbook or formula book's bounds: `class_spell.wizard.spellbook_size.spell_level_0`,
 * `..._spell_level_2_and_higher`, `class_spell.apg.alchemist.formula_book_size.extract_level_1_and_higher`.
 */
const BOOK_ID = /^class_spell\.(?:.+\.)?([a-z_]+)\.(?:spellbook|formula_book)_size\.(?:spell|extract)_level_(\d+)(_and_higher)?$/;

function titleCase(token: string): string {
  return token
    .split('_')
    .map((word) => (word.length === 0 ? word : word[0]!.toUpperCase() + word.slice(1)))
    .join(' ');
}

export interface Quota {
  classToken: string;
  spellLevel: number;
  count: number;
}

/** The spells a class knows without choosing them: `class_chassis.hunter.spontaneous.spells_known.automatic.spell_level_1`. */
const AUTOMATIC_ID = /\.spells_known\.automatic\.spell_level_(\d+)$/;

/** Each class's quota of spells to choose: its spells known less the ones it knows automatically. */
export function knownQuotas(known: readonly ExplanationDto[]): Quota[] {
  const automatic = new Map<string, number>();
  for (const row of known) {
    const match = AUTOMATIC_ID.exec(row.id);
    if (match) automatic.set(`${row.id.slice(0, match.index)}:${match[1]}`, row.value);
  }
  return known.flatMap((row) => {
    const match = KNOWN_ID.exec(row.id);
    if (!match) return [];
    const head = row.id.slice(0, row.id.lastIndexOf('.spells_known.'));
    return [{ classToken: match[1]!, spellLevel: Number(match[2]), count: row.value - (automatic.get(`${head}:${match[2]}`) ?? 0) }];
  });
}

interface BookBounds {
  /** Level 0 when the book holds every cantrip (the wizard's), else `null`. */
  cantrips: number | null;
  /** `<k>_and_higher`: how many of the book's spells may be level k or higher. */
  atOrAbove: Map<number, number>;
}

/** Each class's spellbook or formula book bounds, by class token. */
function bookBounds(known: readonly ExplanationDto[]): Map<string, BookBounds> {
  const books = new Map<string, BookBounds>();
  for (const row of known) {
    const match = BOOK_ID.exec(row.id);
    if (match === null) continue;
    const book = books.get(match[1]!) ?? { cantrips: null, atOrAbove: new Map<number, number>() };
    if (match[3] === undefined) {
      book.cantrips = row.value;
    } else {
      book.atOrAbove.set(Number(match[2]), row.value);
    }
    books.set(match[1]!, book);
  }
  return books;
}

/** The `class:<token>` ids the dialog needs class facts for: every held class and every class with a per-day or known row. */
export function spellClassTokens(perDay: readonly ExplanationDto[], known: readonly ExplanationDto[], heldClassIds: readonly string[] = []): string[] {
  const tokens = new Set(heldClassIds.map(classTokenOf));
  for (const row of buildSpellsPerDaySurface(perDay).rows) tokens.add(row.classToken);
  for (const quota of knownQuotas(known)) tokens.add(quota.classToken);
  for (const token of bookBounds(known).keys()) tokens.add(token);
  return [...tokens].sort().map((token) => `class:${token}`);
}

function classTokenOf(classId: string): string {
  return classId.replace(/^class:/, '');
}

function wholeListText(name: string, rows: SpellsPerDayRow[]): string {
  const a = /^[aeiou]/.test(name) ? 'An' : 'A';
  return rows.length === 0
    ? `${a} ${name} casts no spells at this level yet. Once it does, it can prepare any spell on the ${name} list, so there is nothing to choose now.`
    : `${a} ${name} can prepare any spell on the ${name} list. There is nothing to choose now. ` +
        `Every one it can cast is listed on the character's Spells tab and on the printed sheet. ${perDayText(rows)}`;
}

function perDayText(rows: SpellsPerDayRow[]): string {
  return `Spells per day: ${rows.map((row) => `level ${row.spellLevel}: ${row.count}`).join(', ')}.`;
}

export function creationSpellDialog(input: SpellDialogInput): SpellDialog {
  const perDayRows = buildSpellsPerDaySurface(input.perDay).rows;
  const groupLimits: Record<string, number> = {};
  const groupLabels: Record<string, string> = {};
  const sharedLimits: SharedLimit[] = [];
  const readOnly: ReadOnlyCaster[] = [];
  const items: TransferItem[] = [];
  const byKey = new Map(input.catalog.map((entry) => [entry.key, entry]));

  const quotas = knownQuotas(input.known);
  /** Book level-0 quotas: the book holds every cantrip (wizard, witch, arcanist). */
  const allCantrips = new Set<string>();
  for (const [classToken, book] of bookBounds(input.known)) {
    if (book.cantrips !== null) {
      quotas.push({ classToken, spellLevel: 0, count: book.cantrips });
      allCantrips.add(`${classToken}:0`);
    }
    for (const [spellLevel, count] of book.atOrAbove) quotas.push({ classToken, spellLevel, count });
    const levels = [...book.atOrAbove.keys()].sort((a, b) => a - b);
    for (const from of levels) {
      const groups = levels.filter((level) => level >= from).map((level) => `${classToken}:${level}`);
      if (groups.length > 1) {
        sharedLimits.push({
          key: `${classToken}:${from}+`,
          label: `${titleCase(classToken)} spells of level ${from} or higher`,
          limit: book.atOrAbove.get(from)!,
          groups,
        });
      }
    }
  }

  quotas.sort((left, right) => left.classToken.localeCompare(right.classToken) || left.spellLevel - right.spellLevel);
  for (const quota of quotas) {
    if (quota.count <= 0) continue;
    const classId = `class:${quota.classToken}`;
    const group = `${quota.classToken}:${quota.spellLevel}`;
    groupLimits[group] = quota.count;
    groupLabels[group] = allCantrips.has(group)
      ? `${titleCase(quota.classToken)} level 0 (all cantrips)`
      : `${titleCase(quota.classToken)} level ${quota.spellLevel}`;
    const list = input.classLevels.find((entry) => entry.classId === classId);
    for (const listed of list?.entries ?? []) {
      if (listed.level !== quota.spellLevel) continue;
      items.push({
        id: `${classId}${ID_SEPARATOR}${listed.key}`,
        label: listed.key,
        description: byKey.get(listed.key)?.description ?? 'No description available.',
        qualified: true,
        group,
        facets: spellFacets(quota.spellLevel, byKey.get(listed.key)?.school ?? null, domainsFor(quota.classToken, byKey.get(listed.key))),
      });
    }
  }

  const pickers = new Set(quotas.map((quota) => quota.classToken));
  const wholeList = new Set(input.classLevels.filter((entry) => entry.knowsWholeList).map((entry) => classTokenOf(entry.classId)));
  const readOnlyTokens = new Set([
    ...perDayRows.map((row) => row.classToken),
    ...input.heldClassIds.map(classTokenOf).filter((token) => wholeList.has(token)),
  ]);
  for (const classToken of readOnlyTokens) {
    if (pickers.has(classToken)) continue;
    const name = titleCase(classToken);
    const rows = perDayRows.filter((row) => row.classToken === classToken);
    const knowsWholeList = wholeList.has(classToken);
    readOnly.push({
      classToken,
      knowsWholeList,
      text: knowsWholeList
        ? wholeListText(name.toLowerCase(), rows)
        : `${name}: the engine does not state how many spells a ${name.toLowerCase()} knows yet, so its spells are chosen on the sheet. ${perDayText(rows)}`,
    });
  }

  for (const name of input.innate) {
    const entry = input.catalog.find((candidate) => candidate.key === name);
    items.push({
      id: `innate${ID_SEPARATOR}${name}`,
      label: name,
      description: entry?.description ?? 'A racial spell-like ability. The catalog has no description for it.',
      qualified: true,
      innate: true,
    });
  }

  return { items, groupLimits, groupLabels, sharedLimits, readOnly };
}

/** The sentences above the dialog's lists: the quotas or why there are none, each class with no picker, and the innate spells. */
export function spellDialogNotice(dialog: SpellDialog): string {
  const sentences = dialog.readOnly.map((caster) => caster.text);
  if (Object.keys(dialog.groupLimits).length > 0) {
    return ['Quotas are the spells this character knows at each level (a wizard: its spellbook). Picks are added as known spells.', ...sentences].join(' ');
  }
  if (!dialog.readOnly.some((caster) => caster.knowsWholeList)) {
    sentences.unshift('This character knows no spells it picks at this level, so there is nothing to pick.');
  }
  if (dialog.items.some((item) => item.innate === true)) sentences.push('Innate abilities are listed below.');
  return sentences.join(' ');
}

/**
 * What the spells dialog's quotas depend on: each class and its level count, race, ability scores
 * and alternate racial traits. A change to any of them reloads the quotas (a 2nd Wizard level
 * included, which a key of class ids alone missed).
 */
export function spellOptionsKey(
  heldClasses: readonly { classId: string; level: number }[],
  raceId: string,
  abilityScores: readonly number[],
  alternateTraitKeys: readonly string[]
): string {
  return JSON.stringify([heldClasses.map((held) => `${held.classId}:${held.level}`), raceId, abilityScores, alternateTraitKeys]);
}

/** The create requests for the chosen item ids; every pick is added as Known. Innate ids are never requests. */
export function spellSelectionsFromIds(ids: readonly string[]): CreateSpellDto[] {
  return ids.flatMap((id) => {
    const [classId, spellId] = id.split(ID_SEPARATOR);
    if (classId === undefined || spellId === undefined || classId === 'innate') {
      return [];
    }
    return [{ spellId, sourceClassId: classId, acquisitionMode: 'Known' as const }];
  });
}

/** Keeps only the picks the dialog still offers (not innate, class and level still have slots). */
export function keepOfferedSpells(items: readonly TransferItem[], selected: readonly string[]): string[] {
  const offered = new Set(items.filter((item) => item.innate !== true).map((item) => item.id));
  return selected.filter((id) => offered.has(id));
}

function chosenIn(dialog: SpellDialog, selected: readonly string[], groups: readonly string[]): number {
  return selected.filter((id) => {
    const group = dialog.items.find((item) => item.id === id)?.group;
    return group !== undefined && groups.includes(group);
  }).length;
}

/**
 * How many picks are left and the whole quota. A group inside a shared pool counts once, through the
 * widest pool over it, so a wizard's nested spellbook bounds are not added together.
 */
export function spellPicksLeft(dialog: SpellDialog, selected: readonly string[]): { left: number; total: number } {
  const pooled = new Set(dialog.sharedLimits.flatMap((shared) => shared.groups));
  const widest = dialog.sharedLimits.filter(
    (shared) => !dialog.sharedLimits.some((other) => other !== shared && shared.groups.every((group) => other.groups.includes(group)))
  );
  const caps = [
    ...Object.entries(dialog.groupLimits)
      .filter(([group]) => !pooled.has(group))
      .map(([group, limit]) => ({ groups: [group], limit })),
    ...widest,
  ];
  const total = caps.reduce((sum, cap) => sum + cap.limit, 0);
  const left = caps.reduce((sum, cap) => sum + Math.max(0, cap.limit - chosenIn(dialog, selected, cap.groups)), 0);
  return { left, total };
}

/** One sentence per quota group or shared pool with more picks than slots (empty when every one fits). */
export function spellQuotaOverruns(dialog: SpellDialog, selected: readonly string[]): string[] {
  const groups = Object.entries(dialog.groupLimits).flatMap(([group, limit]) => {
    const chosen = chosenIn(dialog, selected, [group]);
    return chosen > limit ? [`${dialog.groupLabels[group] ?? group}: ${chosen} chosen, ${limit} allowed`] : [];
  });
  const pools = dialog.sharedLimits.flatMap((shared) => {
    const chosen = chosenIn(dialog, selected, shared.groups);
    return chosen > shared.limit ? [`${shared.label}: ${chosen} chosen, ${shared.limit} allowed`] : [];
  });
  return [...groups, ...pools];
}

/** The add-spell windows' filters, in the order they are shown. */
const SPELL_FILTERS = ['Level', 'School', 'Domain'] as const;

/** A row's filter values by filter label; a spell names several domains, so a value may be a list. */
export type SpellFacets = Readonly<Record<string, string | readonly string[]>>;

/**
 * The classes that choose domains (PF1 CRB, APG). Only their rows carry a Domain filter value; the
 * values themselves are the domains each spell record names (decisions.md D-20).
 */
const DOMAIN_CLASSES = new Set(['cleric', 'druid', 'inquisitor']);

/** The domains a record names, for a row of a class with domains; `null` for any other class. */
export function domainsFor(classToken: string, entry: Pick<SpellCatalogEntryDto, 'domains'> | undefined): string[] | null {
  return DOMAIN_CLASSES.has(classToken) ? (entry?.domains ?? []).map((named) => named.domain) : null;
}

/** A spell row's filter values: its level for the class, its record's school and (for a class with domains) the domains the record names. */
export function spellFacets(level: number | null, school: string | null, domains: readonly string[] | null = null): SpellFacets {
  return {
    ...(level === null ? {} : { Level: String(level) }),
    ...(school === null ? {} : { School: school }),
    ...(domains === null || domains.length === 0 ? {} : { Domain: domains }),
  };
}

function facetValues(value: string | readonly string[] | undefined): readonly string[] {
  return value === undefined ? [] : typeof value === 'string' ? [value] : value;
}

/**
 * Each filter with the values the rows carry, sorted (levels numerically). The values come from the
 * spell records, never from a list here; a filter no row has a value for is left out.
 */
export function spellFilterColumns(rows: readonly { facets?: SpellFacets }[]): { label: string; values: string[] }[] {
  return SPELL_FILTERS.map((label) => ({
    label,
    values: [...new Set(rows.flatMap((row) => facetValues(row.facets?.[label])))].sort((a, b) =>
      a.localeCompare(b, undefined, { numeric: true })
    ),
  })).filter((column) => column.values.length > 0);
}

/** The rows every chosen filter value matches; `null` or absent is All. */
export function filterSpellRows<T extends { facets?: SpellFacets }>(
  rows: readonly T[],
  chosen: Readonly<Record<string, string | null | undefined>>
): T[] {
  return rows.filter((row) => Object.entries(chosen).every(([label, value]) => value == null || facetValues(row.facets?.[label]).includes(value)));
}
