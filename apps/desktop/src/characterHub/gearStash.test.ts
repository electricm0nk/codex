import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { assert } from '../testSupport/asserts';
import { gearScreenModel } from './gearScreenModel';
import { GearPanels } from './GearScreen';

// The Stash tab: the same table as Pack for everything not worn and not carried.

const key = (itemId: string): CopyKeyDto => ({ itemId, bonus: 0, ordinal: 0 });
const held = (name: string, location: LocationDto): PlacedEquipmentCopyDto => {
  const itemId = `item:${name.toLowerCase()}`;
  return { itemId, name, baseName: name, bonus: 0, activeState: 'SelectedInactive', slot: 'none', location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1 };
};
const rows = [
  held('Chest', { kind: 'notCarried' }),
  held('Ingot', { kind: 'inside', container: key('item:chest') }),
  held('Candle', { kind: 'inside', container: key('item:chest') }),
  held('Anvil', { kind: 'notCarried' }),
];
const noop = () => undefined;
const render = (tab: 'pack' | 'stash') =>
  renderToStaticMarkup(
    createElement(GearPanels, {
      model: gearScreenModel(rows, { perItem: [], containerLoads: [{ copy: key('item:chest'), contentsLbs: 0, capacity: { kind: 'pounds' as const, lbs: 30 }, over: false }] }),
      tab,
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
const stash = render('stash');
const pack = render('pack');
for (const column of ['weight', 'type', 'name']) {
  assert(stash.includes(`data-testid="stash-sort-${column}"`), `Stash shows the ${column} column header as a sort button`);
}
for (const id of ['chest', 'ingot', 'candle', 'anvil']) {
  assert(stash.includes(`data-testid="gear-row-item:${id}-0-0"`), `${id} is a row on Stash`);
  assert(!pack.includes(`data-testid="gear-row-item:${id}-0-0"`), `${id} is not a row on Pack`);
}
assert(stash.includes('data-testid="pack-weight"') && stash.includes('data-testid="pack-type"'), 'Stash rows carry the weight and type cells');
