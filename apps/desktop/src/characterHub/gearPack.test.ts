import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { BodySlotDto, CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { assert, assertEqual } from '../testSupport/asserts';
import { gearScreenModel, type GearRow, type GearTreeItem } from './gearScreenModel';
import { gearPlaces } from './gearPlaces';
import { nextPackSort, packNote, packTable, type PackSort } from './gearPack';
import { GearPanels } from './GearScreen';

// The Pack tab: carried containers with their contents, sorted by weight, type or name inside each container only;
// no equipped item as a row; the note's worn weight read from the engine's per-item weights.

function key(itemId: string): CopyKeyDto {
  return { itemId, bonus: 0, ordinal: 0 };
}

function held(name: string, location: LocationDto, slot: BodySlotDto = 'none', extra: Partial<PlacedEquipmentCopyDto> = {}): PlacedEquipmentCopyDto {
  const itemId = `item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`;
  const activeState = location.kind === 'slot' || location.kind === 'equipped' ? 'EquippedActive' : 'SelectedInactive';
  return { itemId, name, baseName: name, bonus: 0, activeState, slot, location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1, ...extra };
}

const bagA = key('item:bag_a');
const bagB = key('item:bag_b');
const bagC = key('item:bag_c');
const pouch = key('item:pouch');
const backpack = key('item:backpack');
const rows = [
  // Worn: in slots, and a worn backpack with no slot.
  held('Helmet', { kind: 'slot', slot: 'head' }, 'head'),
  held('Chain Shirt', { kind: 'slot', slot: 'armor' }, 'armor', { weightOverrideLbs: 99 }),
  held('Backpack', { kind: 'equipped' }),
  // Three carried bags, contents given out of name order; a pouch nested in Bag B.
  held('Bag C', { kind: 'carried' }),
  held('Bag A', { kind: 'carried' }),
  held('Bag B', { kind: 'carried' }),
  held('Zither', { kind: 'inside', container: bagA }),
  held('Apple', { kind: 'inside', container: bagA }),
  held('Mallet', { kind: 'inside', container: bagA }),
  held('Yarn', { kind: 'inside', container: bagB }),
  held('Pouch', { kind: 'inside', container: bagB }),
  held('Coin', { kind: 'inside', container: pouch }),
  held('Bead', { kind: 'inside', container: pouch }),
  held('Banana', { kind: 'inside', container: bagC }),
  held('Torch', { kind: 'inside', container: backpack }),
  // Not carried: Stash, never on Pack.
  held('Anvil', { kind: 'notCarried' }),
];
const load = (copy: CopyKeyDto, contentsLbs: number) => ({ copy, contentsLbs, capacity: { kind: 'pounds' as const, lbs: 30 }, over: false });
const perItem = [
  { itemId: 'item:helmet', weightLbs: 3 },
  { itemId: 'item:chain_shirt', weightLbs: 25 },
  { itemId: 'item:backpack', weightLbs: 2 },
  { itemId: 'item:bag_c', weightLbs: 0.5 },
  { itemId: 'item:bag_a', weightLbs: 0.5 },
  { itemId: 'item:bag_b', weightLbs: 0.5 },
  { itemId: 'item:zither', weightLbs: 1 },
  { itemId: 'item:apple', weightLbs: 4 },
  { itemId: 'item:mallet', weightLbs: 2 },
  { itemId: 'item:yarn', weightLbs: 0.1 },
  { itemId: 'item:pouch', weightLbs: 0.5 },
  { itemId: 'item:coin', weightLbs: 0.02 },
  { itemId: 'item:bead', weightLbs: 0.01 },
  { itemId: 'item:banana', weightLbs: 0.3 },
  { itemId: 'item:torch', weightLbs: 1 },
];
const model = gearScreenModel(rows, {
  perItem,
  containerLoads: [load(bagA, 7), load(bagB, 0.63), load(bagC, 0.3), load(pouch, 0.03), load(backpack, 1)],
});
const places = gearPlaces(model.rows);
const topLevel = model.tree.flatMap((section) => section.items).filter((item) => places.get(item.row.id) === 'pack' || places.get(item.row.id) === 'toMove');
// The kind column: a made-up kind per name so the type sort has something to order.
const kinds: Record<string, string> = { Zither: 'Gear', Apple: 'Weapon', Mallet: 'Armor' };
const kindOf = (row: GearRow) => kinds[row.held.name] ?? 'Gear';
const names = (items: GearTreeItem[]): string => items.map((item) => (item.children.length > 0 ? `${item.row.held.name}[${names(item.children)}]` : item.row.held.name)).join(', ');
const sorted = (sort: PackSort | null) => packTable(topLevel, sort, kindOf);

// 1. The operator's example: Bag A, Bag B, Bag C, sort by name: Bag A first with its contents in name order, then B, then C.
//    Nothing leaves its container: the sort is inside each one, not across them.
const byName = sorted({ key: 'name', descending: false });
assertEqual(byName.loose.length, 0, 'no loose rows on this character');
assertEqual(names(byName.containers), 'Backpack[Torch], Bag A[Apple, Mallet, Zither], Bag B[Pouch[Bead, Coin], Yarn], Bag C[Banana]', 'sort by name: inside each container, containers keep their order');

// 2. A second click on the same column reverses, and a nested container sorts by itself at its own level.
const reversed = nextPackSort({ key: 'name', descending: false }, 'name');
assertEqual(JSON.stringify(reversed), JSON.stringify({ key: 'name', descending: true }), 'a second click reverses');
assertEqual(JSON.stringify(nextPackSort(reversed, 'weight')), JSON.stringify({ key: 'weight', descending: false }), 'a new column starts ascending');
assertEqual(JSON.stringify(nextPackSort(null, 'type')), JSON.stringify({ key: 'type', descending: false }), 'the first click sorts ascending');
assertEqual(names(sorted(reversed).containers), 'Backpack[Torch], Bag A[Zither, Mallet, Apple], Bag B[Yarn, Pouch[Coin, Bead]], Bag C[Banana]', 'name reversed, at every level');

// 3. Weight sorts by the engine's weight; type by the kind column.
assertEqual(names(sorted({ key: 'weight', descending: false }).containers), 'Backpack[Torch], Bag A[Zither, Mallet, Apple], Bag B[Yarn, Pouch[Bead, Coin]], Bag C[Banana]', 'sort by weight');
assertEqual(names(sorted({ key: 'type', descending: false }).containers), 'Backpack[Torch], Bag A[Mallet, Zither, Apple], Bag B[Yarn, Pouch[Bead, Coin]], Bag C[Banana]', 'sort by type (Armor, Gear, Weapon); a tie keeps the list order');

// 4. No equipped item is a row: the helmet and the chain shirt are not on Pack; the worn backpack is a header only.
const all = (items: GearTreeItem[]): string[] => items.flatMap((item) => [item.row.held.name, ...all(item.children)]);
const onPack = all([...byName.loose, ...byName.containers]);
assert(!onPack.includes('Helmet') && !onPack.includes('Chain Shirt'), `no equipped item on Pack: ${onPack.join(', ')}`);
assert(!onPack.includes('Anvil'), 'a stashed item is not on Pack');

// 5. A carried item in no container (still to be moved) is its own group, sorted the same way.
const loose = gearScreenModel([...rows, held('Rope', { kind: 'carried' }), held('Chalk', { kind: 'carried' })], { perItem, containerLoads: model.containerLoads });
const loosePlaces = gearPlaces(loose.rows);
const looseTop = loose.tree.flatMap((section) => section.items).filter((item) => ['pack', 'toMove'].includes(loosePlaces.get(item.row.id)!));
assertEqual(names(packTable(looseTop, { key: 'name', descending: false }, kindOf).loose), 'Chalk, Rope', 'loose rows by name');
assertEqual(names(packTable(looseTop, { key: 'name', descending: true }, kindOf).loose), 'Rope, Chalk', 'loose rows reversed');

// 6. The note: the worn-with-slot total is the sum of the engine's perItem weights for those rows (3 + 25 = 28),
//    not the file's weight override (99), not the worn backpack (2), not the carried bags.
const note = packNote(model);
assertEqual(note.wornSlotLbs, 28, 'worn-with-slot total from the engine');
assertEqual(note.unweighed, 0, 'every worn-with-slot row has an engine weight');
const engineSum = perItem.filter((entry) => ['item:helmet', 'item:chain_shirt'].includes(entry.itemId)).reduce((sum, entry) => sum + entry.weightLbs, 0);
assertEqual(note.wornSlotLbs, engineSum, 'the note reads the perItem rows and nothing else');
// The same character with other engine weights moves the note with them: a note from any other source would not.
const reweighed = gearScreenModel(rows, { perItem: perItem.map((entry) => (entry.itemId === 'item:helmet' ? { ...entry, weightLbs: 5 } : entry)), containerLoads: model.containerLoads });
assertEqual(packNote(reweighed).wornSlotLbs, 30, 'the note follows the engine weights');
// One line per worn slotless item: its own weight and what it holds, both from the engine.
assertEqual(note.slotless.map((line) => line.text).join(' | '), 'Backpack: 2 lb, holds 1 lb', 'one line per worn slotless item');
// A worn-with-slot row with no engine weight is counted, not guessed.
const unweighed = gearScreenModel(rows, { perItem: perItem.filter((entry) => entry.itemId !== 'item:helmet'), containerLoads: model.containerLoads });
assertEqual(packNote(unweighed).wornSlotLbs, 25, 'only the weighed rows add up');
assertEqual(packNote(unweighed).unweighed, 1, 'the unweighed row is counted');

// 7. The screen: the Pack tab shows the three column headers as sort buttons, the note, and no equipped row.
const noop = () => undefined;
const html = renderToStaticMarkup(
  createElement(GearPanels, {
    model,
    tab: 'pack',
    onTab: noop,
    armorClass: null,
    carriedLbs: null,
    busy: false,
    refusal: null,
    onMove: noop,
    onWear: noop,
    onDrop: noop,
    onSell: noop,
    loadSellPrice: async () => null,
    onDiscard: noop,
    onSets: { activate: noop, create: noop, rename: noop, remove: noop },
    onCustomizeName: noop,
    onCustomizeModifier: noop,
  }),
);
for (const column of ['weight', 'type', 'name']) {
  assert(html.includes(`data-testid="pack-sort-${column}"`), `the ${column} column header is a sort button`);
}
assert(html.includes('data-testid="pack-note"') && html.includes('28 lb'), 'the note shows the worn-with-slot total');
assert(html.includes('Backpack: 2 lb, holds 1 lb'), 'the note names the worn backpack');
assert(!html.includes('data-testid="gear-row-item:helmet-0-0"'), 'the helmet is not a row on Pack');
assert(html.includes('data-testid="gear-row-item:apple-0-0"'), 'a bag item is a row on Pack');
