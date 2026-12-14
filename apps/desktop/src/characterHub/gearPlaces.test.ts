import type { BodySlotDto, CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import type { ContainerLoadDto } from '../boundary/loadSavedCharacterDetail';
import { assert, assertEqual } from '../testSupport/asserts';
import { GEAR_TABS, gearPlaces, tabKeyStep, tabOfPlace, type GearPlace } from './gearPlaces';
import { gearScreenModel, type GearRow } from './gearScreenModel';

// Each held row gets exactly one place, and the place names the tab it shows on.

function key(itemId: string, ordinal = 0): CopyKeyDto {
  return { itemId, bonus: 0, ordinal };
}

function held(name: string, location: LocationDto, slot: BodySlotDto = location.kind === 'slot' ? location.slot : 'none'): PlacedEquipmentCopyDto {
  const itemId = `item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`;
  const activeState = location.kind === 'slot' || location.kind === 'equipped' ? 'EquippedActive' : location.kind === 'notCarried' ? 'Absent' : 'SelectedInactive';
  return { itemId, name, baseName: name, bonus: 0, activeState, slot, location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1 };
}

const load = (copy: CopyKeyDto): ContainerLoadDto => ({ copy, contentsLbs: 0, capacity: { kind: 'unstated' }, over: false });
const BACKPACK = key('item:backpack');
const POUCH = key('item:belt_pouch');
const BANDOLIER = key('item:bandolier');
const CHEST = key('item:chest');
const SACK = key('item:sack');
const LOOP_A = key('item:box_a');
const LOOP_B = key('item:box_b');

const HELD: PlacedEquipmentCopyDto[] = [
  held('Longsword', { kind: 'slot', slot: 'wield_main' }),
  held('Cloak', { kind: 'equipped' }),
  held('Backpack', { kind: 'carried' }),
  held('Belt Pouch', { kind: 'inside', container: BACKPACK }),
  held('Trail Rations', { kind: 'inside', container: POUCH }),
  held('Bandolier', { kind: 'equipped' }),
  held('Flask', { kind: 'inside', container: BANDOLIER }),
  held('Chest', { kind: 'notCarried' }),
  held('Sack', { kind: 'inside', container: CHEST }),
  held('Torch', { kind: 'inside', container: SACK }),
  held('Shield', { kind: 'notCarried' }, 'shield'),
  held('Dagger', { kind: 'carried' }, 'wield_main'),
  held('Rope', { kind: 'carried' }),
  held('Lost Coin', { kind: 'inside', container: key('item:gone') }),
  held('Box A', { kind: 'inside', container: LOOP_B }),
  held('Box B', { kind: 'inside', container: LOOP_A }),
];
const model = gearScreenModel(HELD, { perItem: [], containerLoads: [BACKPACK, POUCH, BANDOLIER, CHEST, SACK, LOOP_A, LOOP_B].map(load) });
const rowOf = (name: string): GearRow => model.rows.find((row) => row.held.name === name)!;

const places = gearPlaces(model.rows);
const placeOf = (name: string) => places.get(rowOf(name).id);
const expected: Record<string, GearPlace> = {
  Longsword: 'worn', // slot
  Cloak: 'worn', // equipped, not a container
  Backpack: 'pack', // a carried container is a header on Pack
  'Belt Pouch': 'pack', // a container inside a carried one
  'Trail Rations': 'pack', // nested two deep under a carried container
  Bandolier: 'pack', // a worn container is a header on Pack, where its contents are
  Flask: 'pack', // inside a worn container
  Chest: 'stash', // a container not carried
  Sack: 'stash', // a container inside a not-carried one
  Torch: 'stash', // nested two deep under a not-carried container
  Shield: 'stash', // not carried, not a container
  Dagger: 'toMove', // carried, in no container, takes a slot but is not worn: only a slotless wearable stays (D-10)
  Rope: 'toMove', // carried, in no container, wears nowhere
  'Lost Coin': 'toMove', // inside a container no row holds: no outermost container to read
  'Box A': 'toMove', // a containment cycle has no outermost container either
  'Box B': 'toMove',
};
for (const [name, place] of Object.entries(expected)) {
  assertEqual(placeOf(name), place, `place of ${name}`);
}
assertEqual(places.size, model.rows.length, 'every row has a place');
assertEqual(Object.keys(expected).length, HELD.length, 'the test names every row');
const kinds = new Set(HELD.map((row) => row.location.kind));
assertEqual([...kinds].sort().join(','), 'carried,equipped,inside,notCarried,slot', 'the held list has one row of each LocationDto kind');

// A slotless carried row the data calls wearable stays as a loose wearable; the rule comes in as a predicate.
const withRule = gearPlaces(model.rows, (row) => row.held.name === 'Rope');
assertEqual(withRule.get(rowOf('Rope').id), 'looseWearable', 'a slotless wearable, carried, stays');
assertEqual(withRule.get(rowOf('Backpack').id), 'pack', 'the rule does not turn a carried container into a loose row');

// Every place maps to exactly one tab.
assertEqual(tabOfPlace('worn'), 'loadout', 'worn → Loadout');
assertEqual(tabOfPlace('looseWearable'), 'loadout', 'loose wearable → Loadout');
assertEqual(tabOfPlace('pack'), 'pack', 'pack → Pack');
assertEqual(tabOfPlace('toMove'), 'pack', 'to move → Pack, under Not packed, until it is moved');
assertEqual(tabOfPlace('stash'), 'stash', 'stash → Stash');
assertEqual(GEAR_TABS.map((tab) => tab.label).join(', '), 'Loadout, Pack, Stash', 'the three tabs, in order');

// The tab row's keys: arrows wrap, Home and End jump, other keys pass.
assertEqual(tabKeyStep('loadout', 'ArrowRight'), 'pack', 'tab key: right');
assertEqual(tabKeyStep('stash', 'ArrowRight'), 'loadout', 'tab key: right wraps');
assertEqual(tabKeyStep('loadout', 'ArrowLeft'), 'stash', 'tab key: left wraps');
assertEqual(tabKeyStep('pack', 'Home'), 'loadout', 'tab key: Home');
assertEqual(tabKeyStep('pack', 'End'), 'stash', 'tab key: End');
assert(tabKeyStep('pack', 'x') === null, 'tab key: other keys pass');

console.log('gearPlaces.test.ts: 6 cases passed');
