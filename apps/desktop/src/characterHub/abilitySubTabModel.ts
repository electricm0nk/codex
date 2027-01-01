import { TARGET_SEPARATOR, type AbilityOptionDto, type ParameterChoiceDto } from '../boundary/abilities';

/**
 * Pure model behind the generic Abilities sub-tab (SD-43 E3.3). Every number is an engine row
 * (`abilities.budget.<subtab>.<pool>.{granted,spent,remaining}`) copied as served: nothing here
 * adds, subtracts or counts (NR-1). Qualification and its reasons are the engine option's own.
 */
export interface AbilityPoolLine {
  id: string;
  label: string;
  granted: number;
  spent: number;
  remaining: number;
  /** The granted row's derivation text, verbatim. */
  detail: string;
}

export interface AbilityAvailableRow {
  id: string;
  label: string;
  pool: string;
  category: string | null;
  qualified: boolean;
  unmet: string[];
  /** The engine's rule text for the record, when it carries one. */
  description: string | null;
  /** Why Add is disabled, in the engine's words; `null` when Add is live. */
  addBlockedBy: string | null;
  /** The parameter Add asks for first (E3.26), the engine's; `null` when it takes none. */
  parameter: ParameterChoiceDto | null;
}

export interface AbilitySelectedRow {
  id: string;
  label: string;
  pool: string | null;
  category: string | null;
  /** How many times the held list carries this pick: a repeatable record (PCGen `MULT:YES`) taken twice reads `x2`. */
  copies: number;
  /** Why the row's Add (one more copy) is disabled, in the engine's or the pool's words; `null` when it is live. */
  addBlockedBy: string | null;
}

/** A held row's name with its copies: `Minor Magic x2`; one copy prints the name alone. */
export function formatHeldPick(row: AbilitySelectedRow): string {
  return row.copies > 1 ? `${row.label} x${row.copies}` : row.label;
}

export interface AbilitySubTabModel {
  pools: AbilityPoolLine[];
  available: AbilityAvailableRow[];
  selected: AbilitySelectedRow[];
}

const FIELDS = ['granted', 'spent', 'remaining'] as const;

function capitalised(id: string): string {
  const words = id.replace(/_/g, ' ');
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** One pool's budget line as printed: `Traits: 2 of 2 spent, 0 remaining`. */
export function formatPoolLine(pool: AbilityPoolLine): string {
  return `${pool.label}: ${pool.spent} of ${pool.granted} spent, ${pool.remaining} remaining`;
}

export function buildAbilitySubTabModel(input: {
  subtab: string;
  budget: ReadonlyArray<{ id: string; value: number; detail?: string }>;
  options: readonly AbilityOptionDto[];
  selectedIds: readonly string[];
  /** The words the engine serves for each held id (`heldLabels` of the options answer): the Selected row's label. */
  heldLabels?: Readonly<Record<string, string>>;
  search: string;
  qualifiedOnly: boolean;
  /** `abilitiesWithoutPrerequisites` is on: an unqualified option can be added (the engine flags it). */
  allowUnqualified?: boolean;
}): AbilitySubTabModel {
  const prefix = `abilities.budget.${input.subtab}.`;
  const pools = new Map<string, AbilityPoolLine>();
  for (const row of input.budget) {
    if (!row.id.startsWith(prefix)) continue;
    const rest = row.id.slice(prefix.length);
    const dot = rest.lastIndexOf('.');
    const field = rest.slice(dot + 1) as (typeof FIELDS)[number];
    if (dot < 0 || !FIELDS.includes(field)) continue;
    const id = rest.slice(0, dot);
    const pool = pools.get(id) ?? { id, label: capitalised(id), granted: 0, spent: 0, remaining: 0, detail: '' };
    pool[field] = row.value;
    if (field === 'granted') pool.detail = row.detail ?? '';
    pools.set(id, pool);
  }

  // The Custom tab's `ability_pool:<subtab>` grants (the engine's `custom` pool): a full pool still takes this many picks.
  const customRoom = pools.get('custom')?.remaining ?? 0;
  const held = new Set(input.selectedIds);
  const blockedBy = (option: AbilityOptionDto): string | null => {
    const pool = pools.get(option.pool);
    return !option.qualified && input.allowUnqualified !== true
      ? option.unmet.join('; ') || 'The engine marks this option unqualified.'
      : pool !== undefined && pool.remaining <= 0 && customRoom <= 0 && !option.replaces
        ? `No room in the ${option.pool} pool: ${pool.spent} of ${pool.granted} spent, ${pool.remaining} remaining.`
        : null;
  };
  const notRepeatable = (label: string) => `The engine does not mark ${label} repeatable.`;
  const query = input.search.trim().toLowerCase();
  const available = input.options
    .filter((option) => !held.has(option.id))
    .filter((option) => !input.qualifiedOnly || option.qualified)
    .filter((option) => query === '' || option.label.toLowerCase().includes(query))
    .map((option): AbilityAvailableRow => {
      const addBlockedBy = blockedBy(option);
      return { id: option.id, label: option.label, pool: option.pool, category: option.category, qualified: option.qualified, unmet: option.unmet, description: option.description ?? null, addBlockedBy, parameter: option.parameter ?? null };
    });

  // A repeatable pick held twice is one row with its copies (the held list carries its id once per copy).
  const copies = new Map<string, number>();
  for (const id of input.selectedIds) copies.set(id, (copies.get(id) ?? 0) + 1);
  const selected = [...copies].map(([id, count]): AbilitySelectedRow => {
    const option = input.options.find((candidate) => candidate.id === id);
    // The label is the engine's words for the held id; this model builds none from the id itself.
    const served = input.heldLabels?.[id];
    if (option === undefined && id.includes(TARGET_SEPARATOR)) {
      // A pick naming a parameter (E3.26) is held as `<option id>|<value>`: it keeps its option's pool and category.
      const base = input.options.find((candidate) => candidate.id === id.slice(0, id.indexOf(TARGET_SEPARATOR)));
      if (base !== undefined) {
        const label = served ?? `${base.label} (choice not named by the engine)`;
        return { id, label, pool: base.pool, category: base.category, copies: count, addBlockedBy: notRepeatable(base.label) };
      }
    }
    const label = served ?? option?.label ?? `${id} (no longer in the loaded rules)`;
    const addBlockedBy = option?.repeatable === true ? blockedBy(option) : notRepeatable(label);
    return { id, label, pool: option?.pool ?? null, category: option?.category ?? null, copies: count, addBlockedBy };
  });

  return { pools: [...pools.values()], available, selected };
}
