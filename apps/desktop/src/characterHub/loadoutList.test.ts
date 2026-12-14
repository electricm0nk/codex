import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { BodySlotDto, CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { assert, assertEqual } from '../testSupport/asserts';
import { gearScreenModel } from './gearScreenModel';
import { gearCatalog, isSlotlessWearable } from './gearKind';
import { loadoutList, wornSlotless } from './loadoutList';
import { loadoutSlots } from './loadoutSlots';
import { LoadoutSlotTable } from './LoadoutFigure';
import { GearPanels } from './GearScreen';

// The Loadout list: only wearable items, from every place, sorted by slot in the worn-slot order with slotless
// wearables last; each row tagged with where the item is. Worn slotless items are extra slot-table rows, with no dot.

function key(itemId: string): CopyKeyDto {
  return { itemId, bonus: 0, ordinal: 0 };
}

function held(name: string, location: LocationDto, slot: BodySlotDto = 'none'): PlacedEquipmentCopyDto {
  const itemId = `item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`;
  const activeState = location.kind === 'slot' || location.kind === 'equipped' ? 'EquippedActive' : 'SelectedInactive';
  return { itemId, name, baseName: name, bonus: 0, activeState, slot, location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1 };
}

const backpack = key('item:backpack');
const model = gearScreenModel(
  [
    held('Rope', { kind: 'carried' }),
    held('Potion of Cure Light Wounds', { kind: 'inside', container: backpack }),
    held('Ring of Swimming', { kind: 'inside', container: backpack }, 'ring'),
    held('Backpack', { kind: 'equipped' }),
    held('Ring of Protection', { kind: 'slot', slot: 'ring' }, 'ring'),
    held('Helmet', { kind: 'notCarried' }, 'head'),
    held('Gauntlets', { kind: 'carried' }, 'hands'),
  ],
  { perItem: [], containerLoads: [{ copy: backpack, contentsLbs: 1, capacity: { kind: 'pounds', lbs: 60 }, over: false }] },
);
// The real data rule, with no catalog rows: the backpack is a container the engine weighs, so it is worn; rope and potion are not.
const catalog = gearCatalog([]);
const wearable = (row: (typeof model.rows)[number]) => isSlotlessWearable(row, catalog);
const list = loadoutList(model, wearable);
const names = list.map((entry) => entry.row.held.name);

// 1. Only wearables: no rope, no potion.
assert(!names.includes('Rope'), `the rope is not on the Loadout list: ${names.join(', ')}`);
assert(!names.some((name) => name.startsWith('Potion')), `the potion is not on the Loadout list: ${names.join(', ')}`);

// 2. Sorted by slot in the worn-slot order (Head, Hands, Ring), slotless wearables last; one slot's rows keep the held order.
assertEqual(names.join(' | '), 'Helmet | Gauntlets | Ring of Swimming | Ring of Protection | Backpack', 'order by slot');

// 3. Each row's where-tag.
const tags = list.map((entry) => `${entry.row.held.name}: ${entry.where}`).join(' | ');
assertEqual(tags, 'Helmet: Stash | Gauntlets: Carried, not worn | Ring of Swimming: Backpack | Ring of Protection: Worn | Backpack: Worn', 'where-tags');

// A worn item is on the list even when no rule calls it wearable (a cloak saved as worn with no slot).
assertEqual(loadoutList(model, () => false).map((entry) => entry.row.held.name).join(' | '), 'Helmet | Gauntlets | Ring of Swimming | Ring of Protection | Backpack', 'worn rows count as wearable');

// 4. The worn backpack is an extra slot-table row with no dot; nothing else is.
const extra = wornSlotless(model);
assertEqual(extra.map((row) => row.held.name).join(','), 'Backpack', 'worn slotless rows');
const table = renderToStaticMarkup(createElement(LoadoutSlotTable, { slots: loadoutSlots(model), extra }));
const extraRows = table.match(/<tr[^>]*data-testid="loadout-extra-[^"]*"[^>]*>.*?<\/tr>/g) ?? [];
assertEqual(extraRows.length, 1, 'one extra slot-table row');
const backpackRow = extraRows[0] ?? '';
assert(backpackRow.includes('>Backpack<') && backpackRow.includes('>No slot<'), `the extra row names the backpack and no slot: ${backpackRow}`);
assert(table.lastIndexOf('data-testid="loadout-slot-') < table.indexOf('data-testid="loadout-extra-'), 'extra rows come after the slot rows');

// 5. The Loadout tab renders the list in that order with the tags, and the set picker; the rope is not on it.
const noop = () => undefined;
const html = renderToStaticMarkup(
  createElement(GearPanels, { model, tab: 'loadout', onTab: noop, slotlessWearable: wearable, sets: { active: 'Default', names: ['Default', 'Travel'] }, armorClass: null, carriedLbs: null, busy: false, refusal: null, onMove: noop, onWear: noop, onDrop: noop, onSell: noop, loadSellPrice: async () => null, onDiscard: noop, onSets: { activate: noop, create: noop, rename: noop, remove: noop }, onCustomizeName: noop, onCustomizeModifier: noop }),
);
const at = (name: string) => html.indexOf(`data-testid="gear-row-item:${name}-0-0"`);
assert(at('helmet') > 0 && at('helmet') < at('gauntlets') && at('gauntlets') < at('ring_of_swimming') && at('ring_of_swimming') < at('ring_of_protection') && at('ring_of_protection') < at('backpack'), 'the tab lists the rows in slot order');
assert(at('rope') < 0 && at('potion_of_cure_light_wounds') < 0, 'the tab leaves out the rope and the potion');
assertEqual((html.match(/data-testid="loadout-where"/g) ?? []).length, 5, 'every list row carries its where-tag');
assert(html.includes('>Carried, not worn<') && html.includes('>Stash<'), 'the tags are on the tab');
assert(!html.includes('data-testid="gear-location-'), 'no location sections on Loadout: one list, no Carried / Not carried break');
assert(html.includes('data-testid="gear-set-select"') && html.includes('>Travel<'), 'the set picker is on the Loadout tab');

console.log('loadoutList.test.ts: 5 cases passed');
