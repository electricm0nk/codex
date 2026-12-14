import { readFileSync } from 'node:fs';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { EquipmentCatalogEntryDto } from '../boundary/loadEquipmentCatalog';
import type { BodySlotDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { assert, assertEqual } from '../testSupport/asserts';
import { AMMUNITION_TAGS, MAGIC_KIND_TAGS, MAGIC_MARKER_TAGS, SLOTLESS_WEAR_TAGS, gearCatalog, gearKind, gearKindLabel, isSlotlessWearable } from './gearKind';
import { gearPlaces } from './gearPlaces';
import { GearPanels } from './GearScreen';
import { gearScreenModel } from './gearScreenModel';

// The broad kind of a held item, and whether a slotless one is worn, read from the catalog's data.

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..', '..');
const typesFile = JSON.parse(readFileSync(join(repoRoot, 'data', 'equipment_types.json'), 'utf8')) as {
  types: Record<string, string[]>;
  slots: Array<{ body_slot: string; tags: string[] }>;
};

/** A catalog row as the backend serves it: the record's real `TYPE:` tags from `data/equipment_types.json`. */
function entry(key: string, category: string): EquipmentCatalogEntryDto {
  const types = typesFile.types[key];
  assert(types !== undefined, `${key} is a record of data/equipment_types.json`);
  return { key, category, name: key, costGp: null, weightLbs: null, book: 'CRB', types, description: null };
}

const catalog = gearCatalog([
  entry('Longsword (Base)', 'ArmsArmor'),
  entry('Arrows (20)', 'ArmsArmor'),
  entry('Chain Shirt (Base)', 'ArmsArmor'),
  entry('Heavy Steel Shield (Base)', 'ArmsArmor'),
  entry('Backpack', 'General'),
  entry('Pouch (Belt)', 'General'),
  entry('Bandolier', 'General'),
  entry('Rope (Hemp/50 ft)', 'General'),
  entry("Outfit (Explorer's)", 'General'),
  entry('Potion of Cure Light Wounds', 'MagicItems'),
  entry('Cloak of Resistance +1', 'MagicItems'),
]);

// Kind: one item of each broad kind, a legacy `item:` id, a created item, and one the catalog does not hold.
const kinds: Array<[string, string]> = [
  ['Longsword (Base)', 'weapon'],
  ['Arrows (20)', 'weapon'], // ammunition is on the weapon list, as in the Market
  ['Chain Shirt (Base)', 'armor'],
  ['Heavy Steel Shield (Base)', 'armor'], // a shield with a bash stays armor
  ['Backpack', 'gear'],
  ['Rope (Hemp/50 ft)', 'gear'],
  ['Potion of Cure Light Wounds', 'magicItem'],
  ['Cloak of Resistance +1', 'magicItem'],
  ['item:longsword', 'weapon'], // a legacy id names the same record as `Longsword (Base)`
  ['custom:aa11', 'custom'], // a created item: the catalog never holds one
  ['Plasma Rifle', 'unknown'], // the catalog does not hold it: said so, never guessed
];
for (const [itemId, kind] of kinds) {
  assertEqual(gearKind(itemId, catalog), kind, `kind of ${itemId}`);
}
assertEqual(
  ['weapon', 'armor', 'gear', 'magicItem', 'custom', 'unknown'].map((kind) => gearKindLabel(kind as Parameters<typeof gearKindLabel>[0])).join(', '),
  'Weapon, Armor, Gear, Magic item, Custom, Unknown',
  'the type column words',
);

// Wearable: a slotless row is worn when it is a container or carries a tag of a slotless body place in the data.
function held(itemId: string, location: LocationDto, slot: BodySlotDto = 'none'): PlacedEquipmentCopyDto {
  return { itemId, name: itemId, baseName: itemId, bonus: 0, activeState: 'SelectedInactive', slot, location, ordinal: 0, quantity: 1, copies: [{ itemId, bonus: 0, ordinal: 0 }], baseQuantity: 1 };
}
const carried: LocationDto = { kind: 'carried' };
const HELD = [
  held('Backpack', carried),
  held('Pouch (Belt)', carried),
  held('Bandolier', carried),
  held('Rope (Hemp/50 ft)', carried),
  held('Potion of Cure Light Wounds', carried),
  held("Outfit (Explorer's)", carried),
  held('custom:bb22', carried),
  held('Longsword (Base)', carried, 'wield_main'),
];
// No container load is given: the rule must answer from the catalog's tags, not from the engine's load list.
const model = gearScreenModel(HELD, { perItem: [], containerLoads: [] });
const wearable = (itemId: string) => isSlotlessWearable(model.rows.find((row) => row.held.itemId === itemId)!, catalog);
const expected: Array<[string, boolean]> = [
  ['Backpack', true],
  ['Pouch (Belt)', true],
  ['Bandolier', true],
  ['Rope (Hemp/50 ft)', false],
  ['Potion of Cure Light Wounds', false],
  ["Outfit (Explorer's)", true], // Clothing: the data's Torso place, which has no body slot
  ['custom:bb22', false], // a created item that holds nothing and is not in the catalog
  ['Longsword (Base)', false], // takes a slot: a wearable, but not a slotless one
];
for (const [itemId, want] of expected) {
  assertEqual(wearable(itemId), want, `slotless wearable: ${itemId}`);
}

// A created container the engine weighs as one is worn too, with no catalog row.
const customBag = gearScreenModel([held('custom:bag', carried)], {
  perItem: [],
  containerLoads: [{ copy: { itemId: 'custom:bag', bonus: 0, ordinal: 0 }, contentsLbs: 0, capacity: { kind: 'unstated' }, over: false }],
});
assertEqual(isSlotlessWearable(customBag.rows[0], catalog), true, 'slotless wearable: a created container');

// The rule reaches the places: a carried outfit stays on Loadout, a carried rope is moved.
const places = gearPlaces(model.rows, (row) => isSlotlessWearable(row, catalog));
const placeOf = (itemId: string) => places.get(model.rows.find((row) => row.held.itemId === itemId)!.id);
assertEqual(placeOf("Outfit (Explorer's)"), 'looseWearable', 'a carried outfit stays');
assertEqual(placeOf('Rope (Hemp/50 ft)'), 'toMove', 'a carried rope is moved');

// The screen passes the rule on: with it the carried outfit is on the Loadout tab; without it, it is not.
const noop = () => undefined;
const loadout = (slotlessWearable?: (row: (typeof model.rows)[number]) => boolean) =>
  renderToStaticMarkup(createElement(GearPanels, { model, tab: 'loadout', onTab: noop, slotlessWearable, sets: { active: 'Default', names: ['Default'] }, armorClass: null, carriedLbs: null, busy: false, refusal: null, onMove: noop, onWear: noop, onDrop: noop, onSell: noop, loadSellPrice: async () => null, onDiscard: noop, onSets: { activate: noop, create: noop, rename: noop, remove: noop }, onCustomizeName: noop, onCustomizeModifier: noop }));
assert(loadout((row) => isSlotlessWearable(row, catalog)).includes("Outfit (Explorer's)".replace("'", '&#x27;')), 'the Loadout tab shows the carried outfit');
assert(!loadout().includes('Outfit (Explorer'), 'without the rule the outfit is not on Loadout');

// The tag lists are the data's and the engine's, not copies that can drift.
const slotlessPlaceTags = typesFile.slots.filter((slot) => slot.body_slot === 'none').flatMap((slot) => slot.tags);
assertEqual([...SLOTLESS_WEAR_TAGS].sort().join('|'), [...slotlessPlaceTags].sort().join('|'), 'slotless wear tags = the data\'s slots with no body slot');
const rustList = (file: string, name: string) => {
  const source = readFileSync(join(repoRoot, file), 'utf8');
  const body = new RegExp(`const ${name}: &\\[&str\\] = &\\[([^\\]]*)\\]`).exec(source);
  assert(body !== null, `${name} is in ${file}`);
  return [...body![1].matchAll(/"([^"]+)"/g)].map((match) => match[1]).join('|');
};
assertEqual(MAGIC_MARKER_TAGS.join('|'), rustList('src/rules_core/body_slots.rs', 'MAGIC_MARKER_TAGS'), 'magic markers = the engine\'s');
assertEqual(MAGIC_KIND_TAGS.join('|'), rustList('apps/desktop/src-tauri/src/equipment_catalog.rs', 'MAGIC_KIND_TAGS'), 'magic kinds = the Market\'s');
assertEqual(AMMUNITION_TAGS.join('|'), rustList('apps/desktop/src-tauri/src/equipment_catalog.rs', 'AMMUNITION_TAGS'), 'ammunition tags = the Market\'s');

console.log('gearKind.test.ts: 6 cases passed');
