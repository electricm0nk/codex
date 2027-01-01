import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import type { ContainerLoadDto } from '../boundary/loadSavedCharacterDetail';
import { assert, assertEqual } from '../testSupport/asserts';
import { GEAR_ICONS, overCapacity, packIconAction, vaultIconAction } from './gearIcons';
import { gearScreenModel, type GearModel, type GearRow } from './gearScreenModel';
import { GearPanels } from './GearScreen';

// The pack icon and the vault icon: which tab shows which, where each sends the selected item, when the pack icon is
// greyed out and why, and the "(over capacity)" tag read from the engine's `over` flag.

const key = (itemId: string): CopyKeyDto => ({ itemId, bonus: 0, ordinal: 0 });
const idOf = (name: string) => `item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`;
const held = (name: string, location: LocationDto): PlacedEquipmentCopyDto => {
  const itemId = idOf(name);
  return { itemId, name, baseName: name, bonus: 0, activeState: 'SelectedInactive', slot: location.kind === 'slot' ? location.slot : 'none', location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1 };
};
const load = (name: string, contentsLbs: number, lbs: number | null, over = lbs !== null && contentsLbs > lbs): ContainerLoadDto => ({
  copy: key(idOf(name)),
  contentsLbs,
  capacity: lbs === null ? { kind: 'unlimited' } : { kind: 'pounds', lbs },
  over,
});
const modelOf = (rows: PlacedEquipmentCopyDto[], loads: ContainerLoadDto[]) => gearScreenModel(rows, { perItem: [], containerLoads: loads });
const rowOf = (model: GearModel, name: string): GearRow => model.rows.find((row) => row.held.name === name)!;
const to = (action: ReturnType<typeof packIconAction>) => (action.kind === 'move' ? (action.to.kind === 'inside' ? `inside:${action.to.container.itemId}` : action.to.kind) : `disabled: ${action.reason}`);

// 1. Which icons each tab shows (D-9).
assertEqual(GEAR_ICONS.loadout.join(','), 'pack,vault', 'Loadout shows the pack icon and the vault icon');
assertEqual(GEAR_ICONS.pack.join(','), 'vault', 'Pack shows the vault icon');
assertEqual(GEAR_ICONS.stash.join(','), 'pack', 'Stash shows the pack icon');

// 2. The pack icon picks the container E1.3's most-room rule names: Sack (25 lb left) over Backpack (10 lb left).
const rows = [
  held('Backpack', { kind: 'equipped' }),
  held('Sack', { kind: 'carried' }),
  held('Chest', { kind: 'notCarried' }),
  held('Rope', { kind: 'notCarried' }),
  held('Helm', { kind: 'slot', slot: 'head' }),
];
const loads = [load('Backpack', 50, 60), load('Sack', 5, 30), load('Chest', 0, 500)];
const model = modelOf(rows, loads);
assertEqual(to(packIconAction(model, rowOf(model, 'Rope'))), 'inside:item:sack', 'pack icon: the stashed rope goes into the carried container with the most weight left');
assertEqual(to(packIconAction(model, rowOf(model, 'Helm'))), 'inside:item:sack', 'pack icon: a worn helm comes off into the same container');
const packed = packIconAction(model, rowOf(model, 'Rope'));
assertEqual(packed.kind === 'move' ? packed.label : '', 'Into Sack', 'pack icon: the move names its container');

// 3. No carried container: disabled, with a reason, whether or not an item is selected.
const bare = modelOf([held('Chest', { kind: 'notCarried' }), held('Rope', { kind: 'notCarried' })], [load('Chest', 0, 500)]);
for (const row of [rowOf(bare, 'Rope'), null]) {
  const action = packIconAction(bare, row);
  assert(action.kind === 'disabled' && /no carried container/i.test(action.reason), `pack icon with no carried container is disabled with the reason (${to(action)})`);
}
assert(packIconAction(model, null).kind === 'disabled', 'pack icon with nothing selected is disabled');

// 4. The vault icon moves to the Stash (`notCarried`); an item already in the Stash, or nothing selected, is disabled.
assertEqual(to(vaultIconAction(model, rowOf(model, 'Helm'))), 'notCarried', 'vault icon: a worn helm goes to the Stash');
assertEqual(to(vaultIconAction(model, rowOf(model, 'Sack'))), 'notCarried', 'vault icon: a carried sack goes to the Stash');
assert(vaultIconAction(model, rowOf(model, 'Rope')).kind === 'disabled', 'vault icon: a stashed rope is already in the Stash');
const inChest = modelOf([held('Chest', { kind: 'notCarried' }), held('Ingot', { kind: 'inside', container: key('item:chest') })], [load('Chest', 1, 500)]);
assert(vaultIconAction(inChest, rowOf(inChest, 'Ingot')).kind === 'disabled', 'vault icon: an item in a stashed chest is already in the Stash');
assert(vaultIconAction(model, null).kind === 'disabled', 'vault icon with nothing selected is disabled');

// 5. "(over capacity)" follows the engine's `over` flag, never a weight sum of its own.
const overModel = modelOf(rows, [load('Backpack', 10, 60, true), load('Sack', 50, 30, false), load('Chest', 0, 500)]);
assert(overCapacity(overModel, key(idOf('Backpack'))), 'over capacity: shown when the engine says over');
assert(!overCapacity(overModel, key(idOf('Backpack')), true), 'over capacity: not shown when the character ignores container capacity limits');
assert(!overCapacity(overModel, key(idOf('Sack'))), 'over capacity: not shown when the engine says not over, whatever the weights');
assert(!overCapacity(overModel, key(idOf('Rope'))), 'over capacity: not shown for a row the engine gave no load');

// 6. The screen: the icons per tab with their text labels, the greyed pack icon's reason, the tag on the container.
const noop = () => undefined;
const render = (panelModel: GearModel, tab: 'loadout' | 'pack' | 'stash', selectedId: string | null = null) =>
  renderToStaticMarkup(
    createElement(GearPanels, {
      model: panelModel,
      tab,
      selectedId,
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
const loadout = render(model, 'loadout', rowOf(model, 'Helm').id);
assert(loadout.includes('data-testid="gear-icon-pack"') && loadout.includes('data-testid="gear-icon-vault"'), 'Loadout renders both icons');
assert(/data-testid="gear-icon-pack"[^>]*aria-label="Pack: put Helm into Sack"/.test(loadout), 'the pack icon has a text label naming the item and the container');
assert(/data-testid="gear-icon-vault"[^>]*aria-label="Vault: put Helm in the Stash"/.test(loadout), 'the vault icon has a text label naming the item');
const packTab = render(model, 'pack');
assert(packTab.includes('data-testid="gear-icon-vault"') && !packTab.includes('data-testid="gear-icon-pack"'), 'Pack renders only the vault icon');
const stashTab = render(bare, 'stash', rowOf(bare, 'Rope').id);
assert(stashTab.includes('data-testid="gear-icon-pack"') && !stashTab.includes('data-testid="gear-icon-vault"'), 'Stash renders only the pack icon');
assert(/data-testid="gear-icon-pack"[^>]*disabled=""/.test(stashTab), 'the pack icon is greyed out with no carried container');
assert(/aria-describedby="gear-icon-pack-reason"/.test(stashTab) && /id="gear-icon-pack-reason"[^>]*>No carried container/.test(stashTab), 'the greyed pack icon points a screen reader at its reason');
const tagged = render(overModel, 'pack');
assert(tagged.includes(`data-testid="gear-over-capacity-${idOf('Backpack')}-0-0"`), 'the over-capacity container shows the tag');
assert(!tagged.includes(`data-testid="gear-over-capacity-${idOf('Sack')}-0-0"`), 'a container the engine says is not over shows no tag');
