/**
 * Self-executing, DOM-free test for `uiProbe.ts`'s DOM command channel name
 * matcher (`matchCommandTarget`) — the piece that decides which on-screen
 * element a `{op:'click', target:'X'}` command from
 * `scripts/ui-smoke/lib/commandChannel.mjs` actually resolves to. A
 * regression here (e.g. falling back to substring before prefix, or picking
 * the wrong tier's candidate for a given `index`) would make the harness's
 * deterministic click/type channel silently drive the wrong control instead
 * of failing loudly — worse than the `xdotool` pixel-coordinate driving it
 * replaces, which at least always hits *something* at a fixed point.
 *
 * Pure function, no DOM: importing `uiProbe.ts` itself is safe under plain
 * Node/tsx because every DOM/Tauri access it makes lives inside function
 * bodies (`installUiProbe`, `executeCommand`, ...), never at module scope.
 */
import { assert, assertEqual } from './asserts';
import { __testables } from './uiProbe';

const { matchCommandTarget, executeCommand, labelOf } = __testables;

function verifiesExactMatchWinsOverPrefixAndContains() {
  const names = ['Back to landing', 'Back', 'Go Back'];
  assertEqual(matchCommandTarget(names, 'Back'), 1, 'the exact match (index 1) is chosen over the prefix/contains matches');
}

function verifiesPrefixWinsOverContainsWhenNoExactMatchExists() {
  // 'Backpack' and 'Back to landing' both start with 'Back' (the prefix
  // tier); 'Go Back' only contains it. The first prefix candidate (index 1,
  // 'Backpack') wins over both the second prefix candidate and the
  // contains-only one.
  const names = ['Go Back', 'Backpack', 'Back to landing'];
  assertEqual(matchCommandTarget(names, 'Back'), 1, 'the first prefix match is chosen over the contains-only match');
}

function verifiesContainsIsTheLastResortTier() {
  const names = ['Go Back now'];
  assertEqual(matchCommandTarget(names, 'Back'), 0, 'falls through to a substring match when nothing exact or prefixed exists');
}

function verifiesNoMatchReturnsNegativeOne() {
  const names = ['Cancel', 'Close'];
  assertEqual(matchCommandTarget(names, 'Back'), -1, 'no candidate at any tier reports -1');
}

function verifiesIndexSelectsWithinTheMatchedTier() {
  const names = ['Add', 'Remove', 'Add', 'Add'];
  assertEqual(matchCommandTarget(names, 'Add', 0), 0, 'index 0 (default) is the first exact match');
  assertEqual(matchCommandTarget(names, 'Add', 1), 2, 'index 1 is the second exact match, not the second candidate overall');
  assertEqual(matchCommandTarget(names, 'Add', 2), 3, 'index 2 is the third exact match');
}

function verifiesAnOutOfRangeIndexFallsBackToTheFirstMatchInTier() {
  const names = ['Add', 'Add'];
  assertEqual(matchCommandTarget(names, 'Add', 5), 0, 'an index past the end of the matched tier does not report -1');
}

function verifiesANegativeIndexCountsFromTheEndOfTheTier() {
  // SD-41 E3.3: the Market's Buy-side "Negotiate" is the last of a list whose length is the inventory's.
  const names = ['Negotiate', 'Sell', 'Negotiate', 'Negotiate'];
  assertEqual(matchCommandTarget(names, 'Negotiate', -1), 3, 'index -1 is the last exact match');
  assertEqual(matchCommandTarget(names, 'Negotiate', -2), 2, 'index -2 is the one before it');
}

function verifiesEmptyNamesListReportsNoMatch() {
  assert(matchCommandTarget([], 'anything') === -1, 'an empty candidate list can never match');
}

// `by: 'label'` steps (SD-41 E3.3): a row of buttons all reading "Move to" / "Drop" is told apart by
// each one's aria-label, and a checkbox has no name but the <label> around it.
function fakeControl(ariaLabel: string | null, labelText: string | null, groupLabel: string | null = null): Element {
  return {
    getAttribute: (name: string) => (name === 'aria-label' ? ariaLabel : null),
    closest: (selector: string) =>
      selector === 'label' && labelText !== null
        ? { textContent: labelText }
        : selector === '[role="group"][aria-label]' && groupLabel !== null
          ? { getAttribute: () => groupLabel }
          : null,
  } as unknown as Element;
}

function verifiesLabelOfReadsTheAriaLabelThenTheEnclosingLabel() {
  assertEqual(labelOf(fakeControl('Move Dagger to', 'ignored')), 'Move Dagger to', 'the aria-label wins');
  assertEqual(labelOf(fakeControl(null, ' Only Show Affordable')), 'Only Show Affordable', 'a checkbox reads its <label>, trimmed');
  assertEqual(labelOf(fakeControl('  ', 'Container')), 'Container', 'a blank aria-label falls through to the <label>');
  assertEqual(labelOf(fakeControl(null, null, 'Discard Dagger')), 'Discard Dagger', 'a bare button reads the labelled group it sits in');
  assertEqual(labelOf(fakeControl(null, null)), '', 'no label at all reads empty');
}

const cases: [string, () => void][] = [
  ['labelOf reads the aria-label, then the enclosing <label>', verifiesLabelOfReadsTheAriaLabelThenTheEnclosingLabel],
  ['exact match wins over prefix and contains', verifiesExactMatchWinsOverPrefixAndContains],
  ['prefix wins over contains when no exact match exists', verifiesPrefixWinsOverContainsWhenNoExactMatchExists],
  ['contains is the last-resort tier', verifiesContainsIsTheLastResortTier],
  ['no match returns -1', verifiesNoMatchReturnsNegativeOne],
  ['index selects within the matched tier', verifiesIndexSelectsWithinTheMatchedTier],
  ['an out-of-range index falls back to the first match in tier', verifiesAnOutOfRangeIndexFallsBackToTheFirstMatchInTier],
  ['a negative index counts from the end of the tier', verifiesANegativeIndexCountsFromTheEndOfTheTier],
  ['an empty names list reports no match', verifiesEmptyNamesListReportsNoMatch],
];

let failures = 0;
for (const [label, run] of cases) {
  try {
    run();
    console.log(`  ok - ${label}`);
  } catch (cause) {
    failures += 1;
    console.error(`  FAIL - ${label}: ${cause instanceof Error ? cause.message : String(cause)}`);
  }
}

if (failures > 0) {
  console.error(`${failures}/${cases.length} matchCommandTarget cases failed.`);
  process.exit(1);
}
console.log(`All ${cases.length} matchCommandTarget cases passed.`);

// `deleteCharacter` (SD-36 F6d): the harness's per-row cleanup deletes the
// characters a row created through the app's own `delete_character` command.
// Neither case below needs a DOM or a Tauri runtime: an empty id must be
// refused before anything is invoked, and outside a Tauri window the
// boundary's own "runtime not available" refusal must come back as an
// ok:false answer the runner can report -- never an unhandled rejection that
// would silently stall the command channel.
async function verifiesDeleteCharacterCommand() {
  const noId = await executeCommand({ id: 'c1', op: 'deleteCharacter' });
  assertEqual(noId.ok, false, 'deleteCharacter without a target id is refused');
  assert(/character id/.test(noId.error ?? ''), `the refusal names the missing id (got '${noId.error}')`);
  const noRuntime = await executeCommand({ id: 'c2', op: 'deleteCharacter', target: 'character:x' });
  assertEqual(noRuntime.ok, false, 'deleteCharacter outside a Tauri runtime answers ok:false');
  assertEqual(noRuntime.id, 'c2', 'the answer echoes the command id');
  assert(/runtime/i.test(noRuntime.error ?? ''), `the answer carries the boundary's error (got '${noRuntime.error}')`);
}

// `type` into a rich-text editor (the campaign tabs' MDXEditor): the focused element is a contenteditable,
// not a form control, so the text goes in as the browser's own insertText edit at the caret. A minimal fake
// DOM stands in: the three form-control classes `executeCommand` checks against, and a document whose
// focused element is editable.
async function verifiesTypeIntoAContentEditable() {
  const g = globalThis as Record<string, unknown>;
  for (const name of ['HTMLInputElement', 'HTMLTextAreaElement', 'HTMLSelectElement']) g[name] ??= class {};
  const inserted: unknown[][] = [];
  const editable = { isContentEditable: true, getAttribute: (attr: string) => (attr === 'aria-label' ? 'editable markdown' : null), textContent: '' };
  const caret: string[] = [];
  g.document = {
    activeElement: editable,
    getSelection: () => ({
      selectAllChildren: (el: unknown) => caret.push(el === editable ? 'select editor' : 'select other'),
      collapseToEnd: () => caret.push('collapse to end'),
    }),
    execCommand: (...args: unknown[]) => (caret.push('insert'), inserted.push(args), true),
  };
  const typed = await executeCommand({ id: 't1', op: 'type', text: 'A typed line' });
  assertEqual(typed.ok, true, `type into a focused contenteditable succeeds (got '${typed.error}')`);
  assertEqual(JSON.stringify(inserted), JSON.stringify([['insertText', false, 'A typed line']]), 'the text is inserted as one insertText edit');
  // The probe's click has no coordinates, so the caret would sit at the start and the line would join the page's heading.
  assertEqual(caret.join(', '), 'select editor, collapse to end, insert', 'the caret moves to the end of the editor before the text goes in');
  g.document = { activeElement: { isContentEditable: false }, execCommand: () => true };
  const refused = await executeCommand({ id: 't2', op: 'type', text: 'x' });
  assertEqual(refused.ok, false, 'type with nothing editable focused is refused');
  delete g.document;
}

verifiesDeleteCharacterCommand()
  .then(() => console.log('  ok - deleteCharacter command refuses a missing id and reports a boundary failure'))
  .then(verifiesTypeIntoAContentEditable)
  .then(() => console.log('  ok - type inserts text at the end of a focused contenteditable and refuses an unfocused page'))
  .catch((cause: unknown) => {
    console.error(`  FAIL - command channel: ${cause instanceof Error ? cause.message : String(cause)}`);
    process.exit(1);
  });
