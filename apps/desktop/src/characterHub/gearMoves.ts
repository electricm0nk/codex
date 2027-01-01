import type { BodySlotDto, LocationDto } from '../boundary/listHeldEquipment';
import { gearPlaces } from './gearPlaces';
import { insideZoneId, moveTargets, placesOf, slotKindsAllowed, type GearModel, type GearRow, type GearTreeItem } from './gearScreenModel';

/**
 * The gear screen's move rules as pure functions: each returns the moves to make, in order; the screen makes
 * them with the move command, reading the held list again after each. Wear (D-5), swap (D-6), ring (D-7),
 * hands (D-8), most room (D-9), and putting occupants back when the incoming item's move fails.
 */

export interface GearMove {
  row: GearRow;
  to: LocationDto;
  /** One piece of a stack; absent moves the row. */
  quantity?: number;
}

/** A wear: the moves (occupants out first, then the item on) and the items that came off; the ring question; or nothing, with why. */
export type WearPlan = { kind: 'moves'; moves: GearMove[]; cameOff: GearRow[] } | { kind: 'ask'; rings: GearRow[] } | { kind: 'none'; reason: string };

/** The pack icon's pick: the carried container with the most weight left, or why there is none. */
export type RoomPick = { kind: 'container'; container: GearRow; to: LocationDto } | { kind: 'none'; reason: string };

type Place = Exclude<BodySlotDto, 'none' | 'wield_two_handed'>;

/** Puts one worn item on the body as the engine's `body_slots::occupy` does: a shield fills its place and the off hand, a two-hander both hands, a one-hander the main hand then the off hand. */
function occupy<T>(held: Map<Place, T[]>, slot: BodySlotDto, item: T): void {
  const fill = (place: Place) => held.set(place, [...(held.get(place) ?? []), item]);
  switch (slot) {
    case 'none':
      return;
    case 'shield':
      fill('shield');
      fill('wield_off');
      return;
    case 'wield_two_handed':
      fill('wield_main');
      fill('wield_off');
      return;
    case 'wield_main':
    case 'wield_off':
      fill((held.get('wield_main') ?? []).length > 0 ? 'wield_off' : 'wield_main');
      return;
    default:
      fill(slot);
  }
}

/** The places one more item of `slot` needs, as the engine's `body_slots::slot_conflict` reads them. */
function needs<T>(held: Map<Place, T[]>, slot: BodySlotDto): Place[] {
  switch (slot) {
    case 'none':
      return [];
    case 'shield':
      return ['shield', 'wield_off'];
    case 'wield_two_handed':
      return ['wield_main', 'wield_off'];
    case 'wield_main':
    case 'wield_off':
      return (held.get('wield_off') ?? []).length === 0 ? [] : ['wield_main'];
    default:
      return [slot];
  }
}

/**
 * Every worn item in the way of one more item of `slot`, given what is `worn` (own slots, in saved order): the
 * holders of each place it needs that is full, once each. Mirrors the engine's `slot_conflict`, which names only
 * the first full place; the backend still checks the final wear, so a drifted mirror is refused there, not saved.
 */
export function inTheWay<T>(worn: ReadonlyArray<{ item: T; slot: BodySlotDto }>, slot: BodySlotDto): T[] {
  const held = new Map<Place, T[]>();
  worn.forEach(({ item, slot: own }) => occupy(held, own, item));
  const full = needs(held, slot).filter((place) => (held.get(place) ?? []).length >= placesOf(place));
  return [...new Set(full.flatMap((place) => held.get(place) ?? []))];
}

/** The place a one-hander goes after `out` comes off: the main hand, else the off hand, as the engine fills them. */
function handFor(worn: ReadonlyArray<{ item: GearRow; slot: BodySlotDto }>, out: ReadonlyArray<GearRow>): BodySlotDto {
  const held = new Map<Place, GearRow[]>();
  worn.filter(({ item }) => !out.includes(item)).forEach(({ item, slot }) => occupy(held, slot, item));
  return (held.get('wield_main') ?? []).length > 0 ? 'wield_off' : 'wield_main';
}

const onePiece = (row: GearRow) => (row.held.quantity > 1 ? { quantity: 1 } : {});

/**
 * Wear `row`: in its own slot (a one-hander in the free hand). What is in the way comes off first and goes where
 * `row` came from (its container, or the Stash); then `row` goes on. A full Ring asks which ring comes off unless
 * `takeOff` answers it. A slotless or already-worn row moves nowhere, with why.
 */
export function wearPlan(model: GearModel, row: GearRow, takeOff?: GearRow): WearPlan {
  const from = row.held.location;
  if (from.kind === 'slot' || from.kind === 'equipped') {
    return { kind: 'none', reason: `${row.label} is already worn.` };
  }
  const own = row.held.slot;
  if (slotKindsAllowed(own).length === 0) {
    return { kind: 'none', reason: `${row.label} takes no body slot, so nothing moved.` };
  }
  // What the engine counts as worn: each copy of every worn row, by its own slot, in saved order.
  const worn = model.rows
    .filter((candidate) => candidate.held.location.kind === 'slot' || candidate.held.location.kind === 'equipped')
    .flatMap((candidate) => candidate.held.copies.map(() => ({ item: candidate, slot: candidate.held.slot })));
  let out = inTheWay(worn, own);
  if (own === 'ring' && out.length > 0) {
    if (!takeOff || !out.includes(takeOff)) {
      return { kind: 'ask', rings: out };
    }
    out = [takeOff];
  }
  const slot = own === 'wield_main' || own === 'wield_off' ? handFor(worn, out) : own;
  const moves: GearMove[] = [...out.map((occupant) => ({ row: occupant, to: from, ...onePiece(occupant) })), { row, to: { kind: 'slot', slot }, ...onePiece(row) }];
  return { kind: 'moves', moves, cameOff: out };
}

/** Weight left in a container: capacity less contents, from the engine's load; a container with no stated limit has the most. */
function roomOf(model: GearModel, item: GearTreeItem): number {
  const load = model.containerLoads.find((candidate) => candidate.copy.itemId === item.copy.itemId && candidate.copy.bonus === item.copy.bonus && candidate.copy.ordinal === item.copy.ordinal);
  return load?.capacity.kind === 'pounds' ? load.capacity.lbs - load.contentsLbs : Infinity;
}

/**
 * The pack icon (D-9): the carried container `row` may go into (not itself, not one inside it) with the most weight
 * left. A tie goes to the first in the screen's container order. Past capacity everywhere, it still names the one
 * with the most left; the move goes there and the engine's `over` tags it. No carried container: none, with why.
 */
export function mostRoom(model: GearModel, row: GearRow): RoomPick {
  const places = gearPlaces(model.rows);
  const allowed = new Set(moveTargets(model, row).flatMap((target) => (target.location.kind === 'inside' ? [target.id] : [])));
  const inOrder: GearTreeItem[] = [];
  const walk = (items: GearTreeItem[]) => items.forEach((item) => (inOrder.push(item), walk(item.children)));
  model.tree.forEach((section) => walk(section.items));
  const candidates = inOrder.filter((item) => item.row.isContainer && places.get(item.row.id) === 'pack' && allowed.has(insideZoneId(item.copy)));
  if (candidates.length === 0) {
    return { kind: 'none', reason: 'No carried container to put it in. Wear or carry a container first.' };
  }
  // reduce keeps the earlier on a tie, so the screen's order breaks it.
  const best = candidates.reduce((pick, item) => (roomOf(model, item) > roomOf(model, pick) ? item : pick));
  return { kind: 'container', container: best.row, to: { kind: 'inside', container: best.copy } };
}

/** After a wear's later call fails: the moves that put the already-moved occupants back where they were, last first. */
export function putBack(done: ReadonlyArray<GearMove>): GearMove[] {
  return [...done].reverse().map((move) => ({ row: move.row, to: move.row.held.location, ...(move.quantity === undefined ? {} : { quantity: move.quantity }) }));
}

