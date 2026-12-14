import type { CopyKeyDto } from '../boundary/listHeldEquipment';
import { stackLabel, WORN_SLOTS, type GearModel, type GearRow } from './gearScreenModel';

/** One row of the Loadout list: a wearable item, and a tag that says where it is. */
export interface LoadoutListRow {
  row: GearRow;
  /** "Worn", the name of the container it is in, "Stash", or "Carried, not worn". */
  where: string;
}

const worn = (row: GearRow) => row.held.location.kind === 'slot' || row.held.location.kind === 'equipped';

const sameCopy = (a: CopyKeyDto, b: CopyKeyDto) => a.itemId === b.itemId && a.bonus === b.bonus && a.ordinal === b.ordinal;

/**
 * The Loadout list (`decisions.md` D-13): only wearable items (a row that takes a slot, a row worn already, or a
 * slotless wearable by `slotlessWearable`), from every place, sorted by slot in `WORN_SLOTS` order, slotless wearables last; rows of
 * one slot keep the model's order.
 */
export function loadoutList(model: GearModel, slotlessWearable: (row: GearRow) => boolean): LoadoutListRow[] {
  const order = (row: GearRow) => WORN_SLOTS.findIndex(({ slot }) => slot === row.held.slot);
  const where = (row: GearRow): string => {
    const location = row.held.location;
    switch (location.kind) {
      case 'slot':
      case 'equipped':
        return 'Worn';
      case 'notCarried':
        return 'Stash';
      case 'carried':
        return 'Carried, not worn';
      case 'inside': {
        const owner = model.rows.find((candidate) => candidate.held.copies.some((copy) => sameCopy(copy, location.container)));
        return owner ? stackLabel({ ...owner.held, quantity: 1 }) : location.container.itemId;
      }
    }
  };
  return model.rows
    .filter((row) => row.held.slot !== 'none' || worn(row) || slotlessWearable(row))
    .map((row) => ({ row, where: where(row) }))
    .sort((a, b) => order(a.row) - order(b.row));
}

/** Worn items that take no slot (a worn backpack): extra rows at the end of the slot table, with no dot on the figure. */
export function wornSlotless(model: GearModel): GearRow[] {
  return model.rows.filter((row) => row.held.location.kind === 'equipped');
}
