/**
 * Self-executing test for `apps/desktop/scripts/ui-smoke/lib/probe.mjs`'s
 * target/select lookup — the piece the whole harness depends on to click by
 * DOM-reported name instead of a hard-coded pixel coordinate. A regression
 * here (e.g. picking a disabled duplicate over an enabled one, or matching
 * by substring instead of exact name) would make every row in spec.json
 * click the wrong thing without any of them saying so.
 */
import { assert, assertEqual } from './asserts';
// eslint-disable-next-line import/extensions -- plain Node ESM lib, see mjsModules.d.ts
import { findSelect, findTarget, findTargets, layoutProblems, screenContains } from '../../scripts/ui-smoke/lib/probe.mjs';
import { headingMarkerText, rectInside } from './uiProbe';

function target(name: string, overrides: Partial<{ disabled: boolean; y: number }> = {}) {
  return {
    name,
    tag: 'button',
    disabled: overrides.disabled ?? false,
    rect: { x: 0, y: overrides.y ?? 0, w: 10, h: 10 },
  };
}

function verifiesExactNameMatchOnly() {
  const snapshot = {
    ts: 1,
    headings: [],
    bodyText: '',
    dialogs: [],
    selects: [],
    targets: [target('Back'), target('Back to landing')],
  };
  assertEqual(findTargets(snapshot, 'Back').length, 1, 'exact match only, not substring');
  assertEqual(findTarget(snapshot, 'Back')?.name, 'Back', 'returns the exact match');
  assertEqual(findTarget(snapshot, 'Nonexistent'), undefined, 'no match returns undefined');
}

function verifiesEnabledPreferredOverDisabledDuplicate() {
  const snapshot = {
    ts: 1,
    headings: [],
    bodyText: '',
    dialogs: [],
    selects: [],
    targets: [target('Load', { disabled: true }), target('Load', { disabled: false })],
  };
  const found = findTarget(snapshot, 'Load');
  assert(found !== undefined, 'a match is found');
  assertEqual(found?.disabled, false, 'the enabled duplicate is preferred over the disabled one');
}

function verifiesFallsBackToFirstWhenAllDisabled() {
  const snapshot = {
    ts: 1,
    headings: [],
    bodyText: '',
    dialogs: [],
    selects: [],
    targets: [target('Delete', { disabled: true })],
  };
  const found = findTarget(snapshot, 'Delete');
  assertEqual(found?.name, 'Delete', 'a disabled-only match is still returned, not dropped');
}

function verifiesSelectLookupByExactName() {
  const snapshot = {
    ts: 1,
    headings: [],
    bodyText: '',
    dialogs: [],
    targets: [],
    selects: [
      { name: 'select#1', optionCount: 2 },
      { name: 'character-race', optionCount: 0 },
    ],
  };
  assertEqual(findSelect(snapshot, 'select#1')?.optionCount, 2, 'positional select name resolves');
  assertEqual(findSelect(snapshot, 'character-race')?.optionCount, 0, 'id-fallback select name resolves, including a zero count');
  assertEqual(findSelect(snapshot, 'missing'), undefined, 'unknown select name resolves to undefined');
}

function verifiesScreenContainsChecksHeadingsBodyAndDialogs() {
  const bodySnapshot = { ts: 1, headings: [], bodyText: 'Corpus Ingest Diagnostic', dialogs: [], targets: [], selects: [] };
  assert(screenContains(bodySnapshot, 'Corpus Ingest'), 'matches inside bodyText');

  const headingSnapshot = { ts: 1, headings: ['Race Traits'], bodyText: '', dialogs: [], targets: [], selects: [] };
  assert(screenContains(headingSnapshot, 'Race Traits'), 'matches inside headings');

  const dialogSnapshot = { ts: 1, headings: [], bodyText: '', dialogs: ['Add Armor'], targets: [], selects: [] };
  assert(screenContains(dialogSnapshot, 'Add Armor'), 'matches inside dialog labels (portaled dialogs)');

  assert(!screenContains(dialogSnapshot, 'Nowhere'), 'absent string is correctly reported absent');
  assert(!screenContains(null, 'anything'), 'a null snapshot never matches (never a silent false-pass)');
  // SD-40 E3.6: a text area's value is not in innerText; the probe reports it as fieldValues.
  const fieldSnapshot = { ts: 1, headings: [], bodyText: '', dialogs: [], targets: [], selects: [], fieldValues: ['Born in Absalom.'] };
  assert(screenContains(fieldSnapshot, 'Absalom'), 'matches inside a text area value');
}

// Brief 1 F1: a theme's `h2:before { content: "H2 " }` is invisible to textContent/innerText, so the
// probe reads each heading's computed ::before content and reports any generated text.
function verifiesHeadingMarkerTextReadsOnlyRealGeneratedText() {
  assertEqual(headingMarkerText('"H2 "'), 'H2 ', 'a quoted string is generated text');
  assertEqual(headingMarkerText("'§'"), '§', 'single quotes too');
  assertEqual(headingMarkerText('none'), null, 'none is no marker');
  assertEqual(headingMarkerText('normal'), null, 'normal (the default) is no marker');
  assertEqual(headingMarkerText('""'), null, 'an empty string draws nothing');
}

// A box is whole on screen when every box that clips it (the window, each overflow ancestor) holds it.
function verifiesRectInsideEveryClip() {
  const win = { x: 0, y: 0, w: 1024, h: 600 };
  assert(rectInside({ x: 10, y: 10, w: 100, h: 200 }, [win]), 'inside the window');
  assert(!rectInside({ x: 10, y: 500, w: 100, h: 200 }, [win]), 'cut by the window bottom');
  assert(!rectInside({ x: 10, y: 100, w: 100, h: 200 }, [win, { x: 0, y: 50, w: 1024, h: 150 }]), 'cut by a scrolling box');
  assert(rectInside({ x: 10, y: 10, w: 100, h: 200.4 }, [{ x: 0, y: 0, w: 1024, h: 210 }]), 'half a pixel of rounding is inside');
  assert(!rectInside({ x: 0, y: 0, w: 0, h: 0 }, [win]), 'an empty box is not shown');
}

// The rows' `fullyVisible` and `noScroll` read the probe's `boxes` and `scrolling`.
function verifiesLayoutProblems() {
  const snapshot = {
    boxes: [{ id: 'loadout-figure', fullyVisible: true }, { id: 'gear-lists', fullyVisible: false }],
    scrolling: ['gear-lists'],
  };
  assertEqual(layoutProblems(snapshot, { fullyVisible: ['loadout-figure'], noScroll: ['sheet-mid'] }).length, 0, 'whole figure, no page scroll');
  assertEqual(layoutProblems(snapshot, { fullyVisible: ['gear-lists'] }).length, 1, 'a cut box is a problem');
  assertEqual(layoutProblems(snapshot, { fullyVisible: ['loadout-dot-1'] }).length, 1, 'a missing box is a problem');
  assertEqual(layoutProblems(snapshot, { noScroll: ['gear-lists'] }).length, 1, 'a box that scrolls is a problem');
  assertEqual(layoutProblems({}, { noScroll: ['sheet-mid'] }).length, 1, 'a probe without the field fails, never passes silently');
  assertEqual(layoutProblems(snapshot, {}).length, 0, 'a row with no layout keys has no layout problem');
}

function main() {
  verifiesRectInsideEveryClip();
  verifiesLayoutProblems();
  verifiesHeadingMarkerTextReadsOnlyRealGeneratedText();
  verifiesExactNameMatchOnly();
  verifiesEnabledPreferredOverDisabledDuplicate();
  verifiesFallsBackToFirstWhenAllDisabled();
  verifiesSelectLookupByExactName();
  verifiesScreenContainsChecksHeadingsBodyAndDialogs();
}

main();
