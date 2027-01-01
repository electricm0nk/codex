import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { BodySlotDto, CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { assert, assertEqual } from '../testSupport/asserts';
import { gearScreenModel, WORN_SLOTS } from './gearScreenModel';
import { FIGURE_DOTS, loadoutSlots } from './loadoutSlots';
import { LoadoutFigure, LoadoutSlotTable } from './LoadoutFigure';
import { GearPanels } from './GearScreen';

// The Loadout figure: one numbered dot per body slot (the Ring two), each matched to a slot-table row with the
// same number; an open slot and a slot in use differ in the dot's fill mode and the table's text, not only colour.

function key(itemId: string, ordinal = 0): CopyKeyDto {
  return { itemId, bonus: 0, ordinal };
}

function held(name: string, location: LocationDto, slot: BodySlotDto = location.kind === 'slot' ? location.slot : 'none'): PlacedEquipmentCopyDto {
  const itemId = `item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`;
  const activeState = location.kind === 'slot' || location.kind === 'equipped' ? 'EquippedActive' : 'SelectedInactive';
  return { itemId, name, baseName: name, bonus: 0, activeState, slot, location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1 };
}

// 1. Every body slot of WORN_SLOTS has its dots (the Ring two, every other slot one); no dot is without a slot.
const bodySlots = WORN_SLOTS.filter((row) => row.slot !== 'none').map((row) => row.slot);
for (const slot of bodySlots) {
  const dots = FIGURE_DOTS.filter((dot) => dot.slot === slot);
  assertEqual(dots.length, slot === 'ring' ? 2 : 1, `dots for ${slot}`);
}
for (const dot of FIGURE_DOTS) {
  assert(bodySlots.includes(dot.slot), `dot ${dot.number} sits on a body slot of WORN_SLOTS: ${dot.slot}`);
}
assertEqual(FIGURE_DOTS.length, bodySlots.length + 1, 'one dot per body slot, plus the second ring');
assertEqual(FIGURE_DOTS.map((dot) => dot.number).join(','), FIGURE_DOTS.map((_, index) => index + 1).join(','), 'dots are numbered 1..n in order');
for (const dot of FIGURE_DOTS) {
  assert(dot.x >= 0 && dot.x <= 100 && dot.y >= 0 && dot.y <= 200, `dot ${dot.number} is inside the figure's view box`);
  for (const other of FIGURE_DOTS.filter((candidate) => candidate.number > dot.number)) {
    assert(Math.hypot(dot.x - other.x, dot.y - other.y) >= 9, `dots ${dot.number} and ${other.number} do not overlap`);
  }
}

// 2. Every dot has a table row with the same number and its slot; the Ring has two rows.
const empty = gearScreenModel([], { perItem: [], containerLoads: [] });
const slots = loadoutSlots(empty);
assertEqual(slots.map((row) => `${row.number}:${row.slot}`).join(','), FIGURE_DOTS.map((dot) => `${dot.number}:${dot.slot}`).join(','), 'table rows match dots by number and slot');
assertEqual(slots.filter((row) => row.slot === 'ring').length, 2, 'the Ring has two table rows');
assert(slots.every((row) => row.item === null && !row.inUse), 'an empty character has every slot open');

// 3. Worn items fill their dots and rows: one ring fills the first Ring place only.
const worn = gearScreenModel(
  [held('Longsword', { kind: 'slot', slot: 'wield_main' }), held('Ring of Protection', { kind: 'slot', slot: 'ring' }), held('Rope', { kind: 'carried' })],
  { perItem: [], containerLoads: [] },
);
const filled = loadoutSlots(worn);
const of = (slot: BodySlotDto) => filled.filter((row) => row.slot === slot);
assertEqual(of('wield_main')[0].item, 'Longsword', 'the sword fills Main hand');
assertEqual(of('ring').map((row) => row.item ?? 'Open').join(' | '), 'Ring of Protection | Open', 'one ring: first place in use, second open');
assertEqual(filled.filter((row) => row.inUse).length, 2, 'a carried rope fills no slot');

// 4. Open and in use differ in a property that is not colour: the dot's fill mode and the table's text.
const svg = renderToStaticMarkup(createElement(LoadoutFigure, { slots: filled }));
const dotTag = (slot: BodySlotDto, index = 0) => {
  const number = of(slot)[index].number;
  const match = svg.match(new RegExp(`<circle[^>]*data-testid="loadout-dot-${number}"[^>]*>`));
  assert(match !== null, `dot ${number} is drawn: ${svg.slice(0, 200)}`);
  return match![0];
};
assert(dotTag('wield_main').includes('data-state="in-use"') && !dotTag('wield_main').includes('fill="none"'), `an in-use dot is filled: ${dotTag('wield_main')}`);
assert(dotTag('head').includes('data-state="open"') && dotTag('head').includes('fill="none"'), `an open dot is hollow: ${dotTag('head')}`);
assert(dotTag('ring', 1).includes('fill="none"'), 'the second ring place is hollow');
assert(svg.includes('viewBox="0 0 100 200"'), 'one svg with a view box, so it scales with its box');
assert(!/#[0-9a-fA-F]{3,6}\b|rgb\(/.test(svg), `the figure uses only theme colour variables: ${svg.match(/#[0-9a-fA-F]{3,6}\b|rgb\([^)]*\)/)?.[0]}`);
assertEqual((svg.match(/<circle/g) ?? []).length, FIGURE_DOTS.length, 'one circle per dot');

const table = renderToStaticMarkup(createElement(LoadoutSlotTable, { slots: filled }));
const rowOf = (slot: BodySlotDto, index = 0) => {
  const number = of(slot)[index].number;
  const match = table.match(new RegExp(`<tr[^>]*data-testid="loadout-slot-${number}"[^>]*>.*?</tr>`));
  assert(match !== null, `table row ${number} is there`);
  return match![0];
};
assert(rowOf('wield_main').includes('>Longsword<') && !rowOf('wield_main').includes('>Open<'), `an in-use row names the item: ${rowOf('wield_main')}`);
assert(rowOf('head').includes('>Open<'), `an open row says Open: ${rowOf('head')}`);
assert(rowOf('head').includes(`>${of('head')[0].number}<`) && rowOf('head').includes('>Head<'), 'a row carries the dot number and the slot label');
assertEqual((table.match(/<tr[^>]*data-testid="loadout-slot-/g) ?? []).length, FIGURE_DOTS.length, 'one table row per dot');


// 5. The Loadout tab shows the figure and the table; Pack and Stash do not.
const noop = () => undefined;
const panels = (tab: 'loadout' | 'pack' | 'stash') =>
  renderToStaticMarkup(createElement(GearPanels, { model: worn, tab, onTab: noop, armorClass: null, carriedLbs: null, busy: false, refusal: null, onMove: noop, onWear: noop, onDrop: noop, onSell: noop, loadSellPrice: async () => null, onDiscard: noop, onSets: { activate: noop, create: noop, rename: noop, remove: noop }, onCustomizeName: noop, onCustomizeModifier: noop }));
assert(panels('loadout').includes('data-testid="loadout-figure"') && panels('loadout').includes('data-testid="loadout-slot-table"'), 'the Loadout tab shows the figure and the slot table');
assert(!panels('pack').includes('loadout-figure') && !panels('stash').includes('loadout-figure'), 'Pack and Stash do not');

console.log('loadoutSlots.test.ts: 5 cases passed');
