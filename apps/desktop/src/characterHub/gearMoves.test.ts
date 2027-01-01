import type { BodySlotDto, CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import type { ContainerCapacityDto, ContainerLoadDto } from '../boundary/loadSavedCharacterDetail';
import { assert, assertEqual } from '../testSupport/asserts';
import { inTheWay, mostRoom, putBack, wearPlan, type GearMove, type WearPlan } from './gearMoves';
import { gearScreenModel, type GearModel, type GearRow } from './gearScreenModel';

// The gear screen's move rules: where a worn item comes from and where the items in its way go, as a list of
// moves in the order the screen makes them; the container with the most room; the moves that undo a failed wear.

function key(itemId: string, ordinal = 0): CopyKeyDto {
  return { itemId, bonus: 0, ordinal };
}

function held(name: string, location: LocationDto, slot: BodySlotDto = location.kind === 'slot' ? location.slot : 'none'): PlacedEquipmentCopyDto {
  const itemId = `item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`;
  const activeState = location.kind === 'slot' || location.kind === 'equipped' ? 'EquippedActive' : location.kind === 'notCarried' ? 'Absent' : 'SelectedInactive';
  return { itemId, name, baseName: name, bonus: 0, activeState, slot, location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1 };
}

const load = (name: string, contentsLbs: number, capacity: ContainerCapacityDto): ContainerLoadDto => ({
  copy: key(`item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`),
  contentsLbs,
  capacity,
  over: capacity.kind === 'pounds' && contentsLbs > capacity.lbs,
});
const modelOf = (rows: PlacedEquipmentCopyDto[], loads: ContainerLoadDto[] = []) => gearScreenModel(rows, { perItem: [], containerLoads: loads });
const rowOf = (model: GearModel, name: string): GearRow => model.rows.find((row) => row.held.name === name)!;
const where = (location: LocationDto): string => (location.kind === 'slot' ? `slot:${location.slot}` : location.kind === 'inside' ? `inside:${location.container.itemId}` : location.kind);
const said = (moves: GearMove[]) => moves.map((move) => `${move.row.held.name} -> ${where(move.to)}`).join('; ');
const movesOf = (plan: WearPlan): GearMove[] => {
  if (plan.kind !== 'moves') {
    throw new Error(`expected moves, got ${plan.kind}: ${JSON.stringify(plan.kind === 'none' ? plan.reason : plan.rings.map((row) => row.held.name))}`);
  }
  return plan.moves;
};

const BACKPACK = key('item:backpack');

// 1. Swap from a container (D-6): the helmet in the slot goes into the backpack the new helmet came from.
{
  const model = modelOf([held('Backpack', { kind: 'carried' }), held('Iron Helm', { kind: 'slot', slot: 'head' }), held('Silver Helm', { kind: 'inside', container: BACKPACK }, 'head')], [load('Backpack', 3, { kind: 'pounds', lbs: 60 })]);
  const plan = wearPlan(model, rowOf(model, 'Silver Helm'));
  assertEqual(said(movesOf(plan)), 'Iron Helm -> inside:item:backpack; Silver Helm -> slot:head', 'swap from a container: the occupant goes into that container first, then the incoming item on');
  assertEqual(plan.kind === 'moves' ? plan.cameOff.map((row) => row.held.name).join(', ') : '', 'Iron Helm', 'swap from a container: the note names the occupant');
}

// 2. Empty slot (D-5): one move, nothing comes off.
{
  const model = modelOf([held('Backpack', { kind: 'carried' }), held('Silver Helm', { kind: 'inside', container: BACKPACK }, 'head')]);
  const plan = wearPlan(model, rowOf(model, 'Silver Helm'));
  assertEqual(said(movesOf(plan)), 'Silver Helm -> slot:head', 'empty slot: the item goes on, nothing else moves');
  assertEqual(plan.kind === 'moves' ? plan.cameOff.length : -1, 0, 'empty slot: nothing came off');
}

// 3. Swap from the Stash (D-6): the occupant goes to the Stash.
{
  const model = modelOf([held('Iron Helm', { kind: 'slot', slot: 'head' }), held('Silver Helm', { kind: 'notCarried' }, 'head')]);
  assertEqual(said(movesOf(wearPlan(model, rowOf(model, 'Silver Helm')))), 'Iron Helm -> notCarried; Silver Helm -> slot:head', 'swap from the Stash: the occupant goes to the Stash');
}

// 4. Ring (D-7): one place free → on, no question; both in use → ask, naming the two rings; the answer takes that one off.
{
  const oneOn = modelOf([held('Ring A', { kind: 'slot', slot: 'ring' }), held('Ring C', { kind: 'notCarried' }, 'ring')]);
  assertEqual(said(movesOf(wearPlan(oneOn, rowOf(oneOn, 'Ring C')))), 'Ring C -> slot:ring', 'ring: one place free → on, Ring A stays');
  const bothOn = modelOf([held('Ring A', { kind: 'slot', slot: 'ring' }), held('Ring B', { kind: 'slot', slot: 'ring' }), held('Ring C', { kind: 'notCarried' }, 'ring')]);
  const ask = wearPlan(bothOn, rowOf(bothOn, 'Ring C'));
  assertEqual(ask.kind === 'ask' ? ask.rings.map((row) => row.held.name).join(', ') : ask.kind, 'Ring A, Ring B', 'ring: both in use → ask, with the two rings');
  assertEqual(said(movesOf(wearPlan(bothOn, rowOf(bothOn, 'Ring C'), rowOf(bothOn, 'Ring B')))), 'Ring B -> notCarried; Ring C -> slot:ring', 'ring: the answer takes off the chosen ring');
}

// 5. Hands (D-8): a two-handed weapon over a sword and a shield → both come off, both named.
{
  const model = modelOf([held('Longsword', { kind: 'slot', slot: 'wield_main' }), held('Heavy Shield', { kind: 'slot', slot: 'shield' }), held('Backpack', { kind: 'carried' }), held('Greatsword', { kind: 'inside', container: BACKPACK }, 'wield_two_handed')]);
  const plan = wearPlan(model, rowOf(model, 'Greatsword'));
  assertEqual(said(movesOf(plan)), 'Longsword -> inside:item:backpack; Heavy Shield -> inside:item:backpack; Greatsword -> slot:wield_two_handed', 'hands: a two-handed weapon pushes out the sword and the shield, then goes on');
  assertEqual(plan.kind === 'moves' ? plan.cameOff.map((row) => row.held.name).join(', ') : '', 'Longsword, Heavy Shield', 'hands: both are named');
}

// 6. Hands (D-8): a shield over an off-hand item → the off-hand item comes off, the main hand stays.
{
  const model = modelOf([held('Longsword', { kind: 'slot', slot: 'wield_main' }), held('Dagger', { kind: 'slot', slot: 'wield_off' }, 'wield_main'), held('Heavy Shield', { kind: 'notCarried' }, 'shield')]);
  const plan = wearPlan(model, rowOf(model, 'Heavy Shield'));
  assertEqual(said(movesOf(plan)), 'Dagger -> notCarried; Heavy Shield -> slot:shield', 'hands: a shield pushes out only the off-hand item');
  // A one-handed weapon takes the free hand, and the main hand when the shield holds the off hand.
  const oneHand = modelOf([held('Heavy Shield', { kind: 'slot', slot: 'shield' }), held('Mace', { kind: 'notCarried' }, 'wield_main')]);
  assertEqual(said(movesOf(wearPlan(oneHand, rowOf(oneHand, 'Mace')))), 'Mace -> slot:wield_main', 'hands: a one-hander beside a shield goes in the main hand');
  const offFree = modelOf([held('Longsword', { kind: 'slot', slot: 'wield_main' }), held('Dagger', { kind: 'notCarried' }, 'wield_main')]);
  assertEqual(said(movesOf(wearPlan(offFree, rowOf(offFree, 'Dagger')))), 'Dagger -> slot:wield_off', 'hands: a second one-hander goes in the off hand');
}

// 7. The hands mirror pinned to every case of the engine's `slot_conflict` test (src/rules_core/body_slots.rs,
// `slot_conflict_the_check_over_slots_alone`): the engine names the holders of the first full place; none = fits.
{
  const check = (worn: [string, BodySlotDto][], slot: BodySlotDto) => inTheWay(worn.map(([item, own]) => ({ item, slot: own })), slot).join(' and ');
  const cases: [[string, BodySlotDto][], BodySlotDto, string][] = [
    [[], 'head', ''],
    [[['Hat', 'head']], 'head', 'Hat'],
    [[['A', 'ring']], 'ring', ''],
    [[['A', 'ring'], ['B', 'ring']], 'ring', 'A and B'],
    [[['A', 'wield_two_handed'], ['B', 'head']], 'none', ''],
    [[['Sword', 'wield_main']], 'wield_main', ''],
    [[['Sword', 'wield_main'], ['Dagger', 'wield_main']], 'wield_main', 'Sword'],
    [[['Sword', 'wield_main']], 'shield', ''],
    [[['Sword', 'wield_main'], ['Dagger', 'wield_main']], 'shield', 'Dagger'],
    [[['Tower', 'shield']], 'wield_main', ''],
    [[['Tower', 'shield']], 'wield_two_handed', 'Tower'],
    [[['Sword', 'wield_main']], 'wield_two_handed', 'Sword'],
    [[['Bow', 'wield_two_handed']], 'wield_main', 'Bow'],
    [[['Bow', 'wield_two_handed']], 'shield', 'Bow'],
  ];
  for (const [worn, slot, expected] of cases) {
    assertEqual(check(worn, slot), expected, `mirror of slot_conflict: ${JSON.stringify(worn)} + ${slot}`);
  }
  // Past the engine's first named place: every holder in the way, once each.
  assertEqual(check([['Sword', 'wield_main'], ['Tower', 'shield']], 'wield_two_handed'), 'Sword and Tower', 'mirror: a two-hander names both hands');
}

// 8. Most room (D-9): the carried container with the most weight left; no limit beats a limit; none → the reason.
{
  const rows = [held('Backpack', { kind: 'carried' }), held('Sack', { kind: 'carried' }), held('Chest', { kind: 'notCarried' }), held('Belt Pouch', { kind: 'equipped' }), held('Rope', { kind: 'notCarried' })];
  const limited = modelOf(rows, [load('Backpack', 50, { kind: 'pounds', lbs: 60 }), load('Sack', 5, { kind: 'pounds', lbs: 30 }), load('Belt Pouch', 0, { kind: 'pounds', lbs: 1 }), load('Chest', 0, { kind: 'pounds', lbs: 500 })]);
  const pick = mostRoom(limited, rowOf(limited, 'Rope'));
  assertEqual(pick.kind === 'container' ? pick.container.held.name : pick.reason, 'Sack', 'most room: among three carried containers the one with the most weight left (Sack 25 > Backpack 10 > Pouch 1); the stashed chest is not carried');
  assertEqual(pick.kind === 'container' ? where(pick.to) : '', 'inside:item:sack', 'most room: the move goes into that container');
  const bag = modelOf(rows, [load('Backpack', 50, { kind: 'pounds', lbs: 60 }), load('Sack', 5, { kind: 'pounds', lbs: 30 }), load('Belt Pouch', 9, { kind: 'unlimited' }), load('Chest', 0, { kind: 'pounds', lbs: 500 })]);
  const unlimited = mostRoom(bag, rowOf(bag, 'Rope'));
  assertEqual(unlimited.kind === 'container' ? unlimited.container.held.name : unlimited.reason, 'Belt Pouch', 'most room: no limit beats a limit');
  const full = modelOf(rows, [load('Backpack', 70, { kind: 'pounds', lbs: 60 }), load('Sack', 32, { kind: 'pounds', lbs: 30 }), load('Belt Pouch', 2, { kind: 'pounds', lbs: 1 }), load('Chest', 0, { kind: 'pounds', lbs: 500 })]);
  const over = mostRoom(full, rowOf(full, 'Rope'));
  assertEqual(over.kind === 'container' ? over.container.held.name : over.reason, 'Belt Pouch', 'most room: when all are past capacity it still names one (least over), and the move goes there anyway');
  const self = mostRoom(limited, rowOf(limited, 'Sack'));
  assertEqual(self.kind === 'container' ? self.container.held.name : self.reason, 'Backpack', 'most room: never the item itself');
  const tie = modelOf(rows, [load('Backpack', 0, { kind: 'pounds', lbs: 30 }), load('Sack', 0, { kind: 'pounds', lbs: 30 }), load('Belt Pouch', 0, { kind: 'pounds', lbs: 1 }), load('Chest', 0, { kind: 'pounds', lbs: 500 })]);
  const tied = mostRoom(tie, rowOf(tie, 'Rope'));
  assertEqual(tied.kind === 'container' ? tied.container.held.name : tied.reason, 'Backpack', 'most room: a tie goes to the first in the screen\'s container order');
  const none = modelOf([held('Chest', { kind: 'notCarried' }), held('Rope', { kind: 'carried' })], [load('Chest', 0, { kind: 'pounds', lbs: 500 })]);
  const noPick = mostRoom(none, rowOf(none, 'Rope'));
  assert(noPick.kind === 'none' && noPick.reason.length > 0, 'most room: no carried container → none, with the reason');
  // A container inside the item is not a place for it.
  const nested = modelOf([held('Backpack', { kind: 'carried' }), held('Sack', { kind: 'inside', container: BACKPACK })], [load('Backpack', 1, { kind: 'pounds', lbs: 60 }), load('Sack', 0, { kind: 'unlimited' })]);
  const outer = mostRoom(nested, rowOf(nested, 'Backpack'));
  assert(outer.kind === 'none', 'most room: never a container inside the item');
}

// 9. A failed second call: the moves that put the occupants back where they were, last first.
{
  const model = modelOf([held('Longsword', { kind: 'slot', slot: 'wield_main' }), held('Heavy Shield', { kind: 'slot', slot: 'shield' }), held('Greatbow', { kind: 'notCarried' }, 'wield_two_handed')]);
  const moves = movesOf(wearPlan(model, rowOf(model, 'Greatbow')));
  assertEqual(said(putBack(moves.slice(0, 2))), 'Heavy Shield -> slot:shield; Longsword -> slot:wield_main', 'failed second call: the occupants go back, last moved first');
  assertEqual(putBack([]).length, 0, 'failed first call: nothing to put back');
}

// 10. Nothing to wear: a slotless item, and an item already on.
{
  const model = modelOf([held('Rope', { kind: 'carried' }), held('Iron Helm', { kind: 'slot', slot: 'head' })]);
  const rope = wearPlan(model, rowOf(model, 'Rope'));
  assert(rope.kind === 'none' && rope.reason === 'Rope takes no body slot, so nothing moved.', 'slotless: none, with the reason');
  assert(wearPlan(model, rowOf(model, 'Iron Helm')).kind === 'none', 'already worn: none');
}
