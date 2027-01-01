import type { CopyKeyDto, LocationDto } from '../boundary/listHeldEquipment';
import { mostRoom } from './gearMoves';
import { gearPlaces, type GearTab } from './gearPlaces';
import type { GearModel, GearRow } from './gearScreenModel';

/**
 * The pack icon and the vault icon (`decisions.md` D-9): each is a drop zone and a button acting on the selected row.
 * Pack: into the carried container with the most room (`mostRoom`). Vault: to the Stash.
 */
export type GearIcon = 'pack' | 'vault';

/** Which icons each tab shows: both on Loadout, the vault on Pack, the pack on Stash. */
export const GEAR_ICONS: Readonly<Record<GearTab, ReadonlyArray<GearIcon>>> = { loadout: ['pack', 'vault'], pack: ['vault'], stash: ['pack'] };

/** What pressing an icon (or dropping on it) does: the move, or why it is greyed out. */
export type IconAction = { kind: 'move'; to: LocationDto; label: string } | { kind: 'disabled'; reason: string };

const NOTHING_SELECTED = 'Select an item first.';

/** The pack icon: greyed out with no carried container (whatever is selected), else the most-room container for `row`. */
export function packIconAction(model: GearModel, row: GearRow | null): IconAction {
  const places = gearPlaces(model.rows);
  if (!model.rows.some((candidate) => candidate.isContainer && places.get(candidate.id) === 'pack')) {
    return { kind: 'disabled', reason: 'No carried container. Wear or carry a container first.' };
  }
  if (!row) {
    return { kind: 'disabled', reason: NOTHING_SELECTED };
  }
  const pick = mostRoom(model, row);
  // A carried container exists, so "none" here means it is the item itself, holds it already, or sits inside it.
  return pick.kind === 'container' ? { kind: 'move', to: pick.to, label: `Into ${pick.container.label}` } : { kind: 'disabled', reason: `No other carried container for ${row.label}.` };
}

/** The vault icon: the Stash (`notCarried`); greyed out for an item already there, or nothing selected. */
export function vaultIconAction(model: GearModel, row: GearRow | null): IconAction {
  if (!row) {
    return { kind: 'disabled', reason: NOTHING_SELECTED };
  }
  if (gearPlaces(model.rows).get(row.id) === 'stash') {
    return { kind: 'disabled', reason: `${row.label} is already in the Stash.` };
  }
  return { kind: 'move', to: { kind: 'notCarried' }, label: 'Stash' };
}

/** "(over capacity)": the engine's `over` flag for that container copy, nothing worked out here; none while the character ignores capacity limits. */
export function overCapacity(model: GearModel, copy: CopyKeyDto, ignoreCapacity = false): boolean {
  return !ignoreCapacity && model.containerLoads.some((load) => load.over && load.copy.itemId === copy.itemId && load.copy.bonus === copy.bonus && load.copy.ordinal === copy.ordinal);
}
