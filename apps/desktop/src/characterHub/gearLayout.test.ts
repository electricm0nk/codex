import { readFileSync } from 'node:fs';
import { createElement, type CSSProperties } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../testSupport/asserts';
import { GearPanels } from './GearScreen';
import { GEAR_LAYOUT, LEAST_NUMBER_PX } from './gearLayout';
import { NUMBER_SIZE } from './LoadoutFigure';
import { StatLine } from './statLine';
import type { BodySlotDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { gearScreenModel } from './gearScreenModel';

// D-3: on the Gear tab the page does not scroll; the figure is whole and shrinks with the window; only lists scroll,
// inside their own box. No DOM on this box: the test pins the style model, the gear screen's markup and the sheet's source.

const scrolls = (style: CSSProperties) => [style.overflow, style.overflowY].some((value) => value === 'auto' || value === 'scroll');
const fillsColumn = (style: CSSProperties) => style.display === 'flex' && style.flexDirection === 'column' && style.flex === '1 1 0';

function verifiesTheGearTabFillsTheCentreAndLeavesItNothingToScroll() {
  // The centre column scrolls only when its children are taller than it; the area takes what is left and may shrink to 0.
  assert(fillsColumn(GEAR_LAYOUT.area), 'the Gear tab area is a column that takes the rest of the centre column');
  assertEqual(GEAR_LAYOUT.area.minHeight, 0, 'the area may shrink to the window, so the centre column never overflows');
  assert(!scrolls(GEAR_LAYOUT.area), 'the area itself does not scroll');
  assert(fillsColumn(GEAR_LAYOUT.tabBox), 'the tab box fills the area');
  assertEqual(GEAR_LAYOUT.tabBox.minHeight, 0, 'the tab box shrinks with the window');
  assert(scrolls(GEAR_LAYOUT.tabBox), 'below the least heights of the figure and the list, the tab box scrolls, never the page');
  assertEqual(GEAR_LAYOUT.tabBox.containerType, 'size', 'the tab box is the size the boxes in it measure against (cqh)');
}

// CODEX-116: a short window must shrink the figure, not scroll the tab box past it. Every link may shrink. The boxes
// above the board keep their own height while the tab box has room for them and the board's 22rem, and give it up in
// order as the tab box gets shorter (each then scrolls in its own box): first the money, carried weight and Market row,
// then the gear heading and the tools row, which keep a least height so their first line stays in view.
// Px of a cap at a tab-box height h (px): parse `max(<a>rem, 100cqh - <b>rem)` / `max(0px, 100cqh - <b>rem)`.
function capAt(value: unknown, h: number): number {
  const m = /^max\((\d+(?:\.\d+)?)(rem|px), 100cqh - (\d+(?:\.\d+)?)rem\)$/.exec(String(value));
  assert(m !== null, `a cap reads max(<least>, 100cqh - <n>rem): ${String(value)}`);
  const least = parseFloat(m![1]!) * (m![2] === 'rem' ? 16 : 1);
  return Math.max(least, h - parseFloat(m![3]!) * 16);
}
function verifiesTheBoxesAboveTheFigureGiveUpTheirHeightInOrder() {
  assert(fillsColumn(GEAR_LAYOUT.link), 'each link between the tab box and the lists is a growing column');
  assertEqual(GEAR_LAYOUT.link.minHeight, 0, 'a link may shrink below its content, so the room left reaches the figure');
  assert(!scrolls(GEAR_LAYOUT.link), 'a link does not scroll');
  assertEqual(GEAR_LAYOUT.topRow.flexWrap, 'wrap', 'money, carried weight and the Market sit in one row and wrap when narrow');
  for (const name of ['topRow', 'head', 'tools'] as const) {
    const box: CSSProperties = GEAR_LAYOUT[name];
    assertEqual(box.flex, 'none', `${name}: its own height while there is room`);
    assert(scrolls(box), `${name}: what it cannot show scrolls inside its own box`);
  }
  // A 1280x1200 window leaves the tab box about 860px: the money row may keep 204px, the heading and tools theirs.
  assert(capAt(GEAR_LAYOUT.topRow.maxHeight, 860) >= 200, 'at a tab box of 860px the money row keeps at least 200px');
  // A 1024x600 window leaves the tab box about 220px: the money row goes, heading and tools keep one line each.
  assertEqual(capAt(GEAR_LAYOUT.topRow.maxHeight, 220), 0, 'at a tab box of 220px the money row gives up all its height');
  for (const name of ['head', 'tools'] as const) {
    assert(capAt(GEAR_LAYOUT[name].maxHeight, 860) >= 300, `${name}: whole at a tab box of 860px`);
    const least = capAt(GEAR_LAYOUT[name].maxHeight, 0);
    assert(least > 0 && least <= 40, `${name}: keeps a first line (at most 40px) in a tiny window (got ${least})`);
  }
  // What stays fixed at 220px: the two least lines, the lists' least height and the board's least height fit.
  const fixed = capAt(GEAR_LAYOUT.head.maxHeight, 220) + capAt(GEAR_LAYOUT.tools.maxHeight, 220) + 16 * (parseFloat(String(GEAR_LAYOUT.lists.minHeight)) + parseFloat(String(GEAR_LAYOUT.board.minHeight)) + 0.5 + 1.1);
  assert(fixed <= 220, `at a tab box of 220px the least heights add to ${fixed}px, more than the box`);
}

function verifiesTheFigureTakesTheHeightAndTheListsScrollInTheirOwnBox() {
  const board: CSSProperties = GEAR_LAYOUT.board;
  assertEqual(board.flex, '1 1 22rem', 'the figure board asks for 22rem first (the dot numbers\' least size), grows into the height left and shrinks with the window');
  assertEqual(board.maxHeight, '34rem', 'up to the figure\'s full size');
  assert(typeof board.minHeight === 'string' && board.minHeight.endsWith('rem') && parseFloat(String(board.minHeight)) > 0, 'and keeps a least height, so the figure never vanishes');
  assert(parseFloat(String(board.minHeight)) <= 2.5, `in a small window the figure shrinks to fit (D-3): its least height is at most 2.5rem (got ${board.minHeight})`);
  assertEqual(board.height, undefined, 'its height comes from the column, not from a guess at the window less the panels above');
  assert(!scrolls(board), 'the board does not scroll (its slot table does, inside it)');
  const lists: CSSProperties = GEAR_LAYOUT.lists;
  assertEqual(lists.flex, '1 1 0', 'the lists share the height left');
  assert(scrolls(lists), 'the lists scroll inside their own box');
  assert(typeof lists.minHeight === 'string' && lists.minHeight.endsWith('rem'), 'the lists box keeps a least height');
  assert(parseFloat(String(lists.minHeight)) <= 2, `the lists box's least height leaves the figure room in a small window (got ${lists.minHeight})`);
}

const noop = () => undefined;
const copy = (itemId: string, name: string, location: LocationDto, slot: BodySlotDto = 'none'): PlacedEquipmentCopyDto => ({
  itemId, name, baseName: name, bonus: 0, activeState: location.kind === 'slot' ? 'EquippedActive' : 'SelectedInactive', slot, location, ordinal: 0, quantity: 1, copies: [{ itemId, bonus: 0, ordinal: 0 }], baseQuantity: 1,
});
const model = gearScreenModel(
  [
    copy('item:longsword', 'Longsword', { kind: 'slot', slot: 'wield_main' }, 'wield_main'),
    copy('item:dagger', 'Dagger', { kind: 'carried' }, 'wield_main'),
    copy('item:backpack', 'Backpack', { kind: 'carried' }),
    copy('item:torch', 'Torch', { kind: 'notCarried' }),
  ],
  { perItem: [], containerLoads: [] },
);
const render = (tab: 'loadout' | 'pack' | 'stash') =>
  renderToStaticMarkup(
    createElement(GearPanels, { model, tab, onTab: noop, sets: { active: 'Default', names: ['Default'] }, armorClass: null, carriedLbs: null, busy: false, refusal: null, onMove: noop, onWear: noop, onDrop: noop, onSell: noop, loadSellPrice: async () => null, onDiscard: noop, onSets: { activate: noop, create: noop, rename: noop, remove: noop }, onCustomizeName: noop, onCustomizeModifier: noop }),
  );

function verifiesTheGearScreenRendersTheColumn() {
  for (const tab of ['loadout', 'pack', 'stash'] as const) {
    const html = render(tab);
    assert(/<section aria-label="Gear"[^>]*style="display:flex;flex:1 1 0;flex-direction:column;min-height:0"/.test(html), `${tab}: the gear screen is a growing column that may shrink`);
    assert(/role="tabpanel"[^>]*style="[^"]*display:flex;flex:1 1 0;flex-direction:column/.test(html), `${tab}: its tab panel is a growing column`);
    assert(/data-testid="gear-lists" style="flex:1 1 0;min-height:[^;]+rem;overflow-y:auto"/.test(html), `${tab}: the lists sit in their own scrolling box`);
    assert(!html.includes('vh'), `${tab}: no height worked out from the window`);
    assert(html.indexOf('Drop keeps the item') > html.indexOf('data-testid="gear-lists"'), `${tab}: the caption scrolls with the lists`);
  }
  const loadout = render('loadout');
  assert(/data-testid="gear-head" style="[^"]*overflow-y:auto/.test(loadout) && loadout.indexOf('data-testid="gear-head"') < loadout.indexOf('role="tablist"') && loadout.indexOf('role="tablist"') < loadout.indexOf('role="tabpanel"'), 'loadout: the heading, the tab buttons and the set row sit in their own box, before the tab panel');
  assert(/data-testid="gear-tools" style="[^"]*overflow-y:auto/.test(loadout) && loadout.indexOf('data-testid="gear-tools"') < loadout.indexOf('data-testid="gear-icons"') && loadout.indexOf('data-testid="gear-filter"') < loadout.indexOf('data-testid="loadout-board"'), 'loadout: the icons and the filter sit in their own box, above the board');
  assert(/data-testid="loadout-board" style="display:flex;flex:1 1 22rem;gap:0.75rem;margin-bottom:0.5rem;max-height:34rem;min-height:[^;]+rem"/.test(loadout), 'loadout: the board takes the height, up to 34rem');
  assert(loadout.indexOf('data-testid="loadout-board"') < loadout.indexOf('data-testid="gear-lists"'), 'loadout: the figure sits above the lists box, not in it, so it stays whole in view');
  assert(loadout.indexOf('data-testid="loadout-list"') > loadout.indexOf('data-testid="gear-lists"'), 'loadout: the wearables list scrolls in the lists box');
  for (const tab of ['pack', 'stash'] as const) {
    const html = render(tab);
    assert(html.indexOf(`data-testid="${tab}-table"`) > html.indexOf('data-testid="gear-lists"'), `${tab}: the table scrolls in the lists box`);
  }
}

function verifiesTheSheetGivesTheGearTabTheColumn() {
  const source = readFileSync(new URL('./CharacterSheet.tsx', import.meta.url), 'utf8');
  assert(source.includes("import { GEAR_LAYOUT } from './gearLayout'"), 'the sheet reads the gear layout');
  assert(source.includes("tab === 'Gear' ? GEAR_LAYOUT.area"), 'on the Gear tab the tab area takes the rest of the centre column');
  assert(source.includes("tab === 'Gear' ? { ...panel, ...GEAR_LAYOUT.tabBox }"), 'on the Gear tab the tab box fills it');
  const gearTab = source.slice(source.indexOf('function GearTab('), source.indexOf('function', source.indexOf('function GearTab(') + 10));
  assert(gearTab.includes('<div style={GEAR_LAYOUT.link}>\n      <div style={GEAR_LAYOUT.topRow}>'), 'the Gear tab is a column: money, weight and Market in one row on top');
  assert(/<div style=\{GEAR_LAYOUT\.link\}>\s*<GearScreen/.test(gearTab), 'the gear screen takes the rest');
}

// CODEX-116: with the stat block open, the Gear tab's row sits at y=960 in a 1280x1200 window and no part of the figure
// is on screen. On the Gear tab the block shows as its one line (D-14's collapsed box), without the triangle, so the
// figure has the column; the open or collapsed choice is kept for the other tabs.
function verifiesTheGearTabShowsTheStatLineSoTheFigureHasTheColumn() {
  const source = readFileSync(new URL('./CharacterSheet.tsx', import.meta.url), 'utf8');
  assert(source.includes("{statBlockOpen && tab !== 'Gear' ? ("), 'the open stat block is drawn on every tab but Gear');
  assert(source.includes("<StatLine stats={stats} open={false} onToggle={tab === 'Gear' ? undefined : toggleStatBlock} />"), 'on the Gear tab the line has no triangle: nothing there would open the block');
  const stats = { hp: 10, initiative: null, ac: 12, encumbrance: undefined };
  const bare = renderToStaticMarkup(createElement(StatLine, { stats, open: false }));
  assert(!bare.includes('<button') && !bare.includes('aria-expanded'), `a line with no toggle has no triangle: ${bare}`);
  assert(bare.includes('HP:') && bare.includes('AC:'), `and still shows the values: ${bare}`);
  const withToggle = renderToStaticMarkup(createElement(StatLine, { stats, open: false, onToggle: noop }));
  assert(withToggle.includes('aria-expanded="false"'), 'with a toggle the line keeps its triangle');
}

// CODEX-41: the figure shrinks with the window, but its dot numbers (the only link from a dot to its table row) keep a
// smallest size wherever the window leaves the board its 22rem; below that, D-3 wins (CODEX-116): the figure stays whole
// and the numbers shrink with it. Px at the least box = the number's size in view-box units x the box's least px / the view box's units,
// taking the smaller of height (200 units) and width (100 units), as `preserveAspectRatio="meet"` does. 1rem = 16px (no root font size is set).
function verifiesTheDotNumbersNeverDropBelowTheirSmallestSize() {
  const px = (value: unknown, what: string) => {
    assert(typeof value === 'string' && value.endsWith('rem'), `${what} is set in rem`);
    return parseFloat(value as string) * 16;
  };
  const loadout = render('loadout');
  assert(loadout.includes('viewBox="0 0 100 200"'), 'the figure draws in a 100 x 200 view box');
  assert(loadout.includes(`font-size="${NUMBER_SIZE}"`), 'each dot number is drawn at the figure\'s number size');
  const minWidth = /data-testid="loadout-figure-drop"[^>]*style="[^"]*min-width:([^;"]+)/.exec(loadout)?.[1];
  assert(LEAST_NUMBER_PX >= 8, `the smallest number size is at least 8px (got ${LEAST_NUMBER_PX})`);
  const basis = String(GEAR_LAYOUT.board.flex).split(' ')[2];
  const byHeight = (NUMBER_SIZE * px(basis, 'the board\'s first height')) / 200;
  assert(byHeight >= LEAST_NUMBER_PX, `at the board's first height the dot numbers are ${byHeight.toFixed(2)}px, under the smallest ${LEAST_NUMBER_PX}px`);
  const byWidth = (NUMBER_SIZE * px(minWidth, 'the figure box\'s least width')) / 100;
  assert(byWidth >= LEAST_NUMBER_PX, `at the figure box's least width the dot numbers are ${byWidth.toFixed(2)}px, under the smallest ${LEAST_NUMBER_PX}px`);
}

verifiesTheGearTabFillsTheCentreAndLeavesItNothingToScroll();
verifiesTheBoxesAboveTheFigureGiveUpTheirHeightInOrder();
verifiesTheFigureTakesTheHeightAndTheListsScrollInTheirOwnBox();
verifiesTheGearScreenRendersTheColumn();
verifiesTheSheetGivesTheGearTabTheColumn();
verifiesTheGearTabShowsTheStatLineSoTheFigureHasTheColumn();
verifiesTheDotNumbersNeverDropBelowTheirSmallestSize();
console.log('gearLayout.test.ts: all assertions passed');
