import type { CopyKeyDto } from '../boundary/listHeldEquipment';
import { lb, type GearModel, type GearRow, type GearTreeItem } from './gearScreenModel';

/** The Pack table's columns a click sorts by (`decisions.md` D-13). */
export type PackSortKey = 'weight' | 'type' | 'name';
export interface PackSort {
  key: PackSortKey;
  descending: boolean;
}

export const PACK_COLUMNS: ReadonlyArray<{ key: PackSortKey; label: string }> = [
  { key: 'weight', label: 'Weight' },
  { key: 'type', label: 'Type' },
  { key: 'name', label: 'Name' },
];

/** A click on a column: the same column again reverses; another column starts ascending. */
export function nextPackSort(current: PackSort | null, key: PackSortKey): PackSort {
  return { key, descending: current?.key === key ? !current.descending : false };
}

const sameCopyKey = (a: CopyKeyDto, b: CopyKeyDto) => a.itemId === b.itemId && a.bonus === b.bonus && a.ordinal === b.ordinal;

const NATURAL = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });

/**
 * The Pack table: the tab's top-level items split into loose rows (carried in no container) and containers, the
 * containers in the order given; with a sort, each container's contents, and each nested container's own, sort by
 * the column at their own level and never leave their container. A tie keeps the given order; a row with no engine
 * weight sorts after every weighed row either way.
 */
export function packTable(items: ReadonlyArray<GearTreeItem>, sort: PackSort | null, kindOf: (row: GearRow) => string): { loose: GearTreeItem[]; containers: GearTreeItem[] } {
  const compare = (a: GearRow, b: GearRow): number => {
    if (!sort) {
      return 0;
    }
    if (sort.key === 'weight' && (a.weightLbs === null || b.weightLbs === null)) {
      return Number(a.weightLbs === null) - Number(b.weightLbs === null);
    }
    const order = sort.key === 'weight' ? a.weightLbs! - b.weightLbs! : sort.key === 'type' ? NATURAL.compare(kindOf(a), kindOf(b)) : NATURAL.compare(a.label, b.label);
    return sort.descending ? -order : order;
  };
  const level = (list: ReadonlyArray<GearTreeItem>): GearTreeItem[] => [...list].sort((a, b) => compare(a.row, b.row)).map((item) => ({ ...item, children: level(item.children) }));
  const withContents = (item: GearTreeItem) => ({ ...item, children: level(item.children) });
  return { loose: level(items.filter((item) => !item.row.isContainer)), containers: items.filter((item) => item.row.isContainer).map(withContents) };
}

export interface PackNote {
  /** The sum of the engine's weights of the worn rows that use a slot. */
  wornSlotLbs: number;
  /** Worn rows in a slot the engine gave no weight for: counted, never guessed. */
  unweighed: number;
  /** One line per worn slotless row: its own weight and, for a container, what it holds, both the engine's. */
  slotless: { row: GearRow; text: string }[];
}

/** The Pack tab's note (`decisions.md` D-13): it adds the engine's weights and works no rule out. */
export function packNote(model: GearModel): PackNote {
  const inSlot = model.rows.filter((row) => row.held.location.kind === 'slot');
  const weighed = inSlot.filter((row) => row.weightLbs !== null);
  const slotless = model.rows
    .filter((row) => row.held.location.kind === 'equipped')
    .map((row) => {
      const load = model.containerLoads.find((candidate) => row.held.copies.some((copy) => sameCopyKey(copy, candidate.copy)));
      const own = row.weightLbs === null ? 'no weight given' : `${lb(row.weightLbs)} lb`;
      return { row, text: `${row.label}: ${own}${load ? `, holds ${lb(load.contentsLbs)} lb` : ''}` };
    });
  return { wornSlotLbs: weighed.reduce((sum, row) => sum + row.weightLbs!, 0), unweighed: inSlot.length - weighed.length, slotless };
}
