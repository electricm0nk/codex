// Self-executing, DOM-free test for tabTiming.mjs. Run directly:
// `node tabTiming.test.mjs` (exits non-zero on the first failed assertion).
// Synthetic probe snapshots (uiProbe.ts's shape: selectedTabs, commands, mutatedAt, lastCommand.at) check
// the settle rule and the split of a tab switch into command time and screen time.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { expandSamples, formatTiming, samplesIn, splitTabTiming, tabSettled } from './tabTiming.mjs';

const CLICK = 1000;
const settledSnapshot = {
  bodyText: 'Spells known',
  selectedTabs: ['Spells'],
  mutatedAt: 1400,
  lastCommand: { id: 'c1', ok: true, at: CLICK },
  commands: [
    { cmd: 'load_saved_character', start: 100, end: 900 },
    { cmd: 'list_spells', start: 1010, end: 1210 },
    { cmd: 'list_class_spell_levels', start: 1020, end: 1100 },
    { cmd: 'list_progression_ledger', start: 1050, end: 1300 },
  ],
};

// --- the settle rule: tab selected, no command pending, no Loading text ----------------------------
assert.deepEqual(tabSettled(settledSnapshot, { tab: 'Spells', clickId: 'c1' }), { settled: true, why: [] }, 'all three hold: settled');
{
  const { settled, why } = tabSettled({ ...settledSnapshot, selectedTabs: ['Weapons'] }, { tab: 'Spells', clickId: 'c1' });
  assert.equal(settled, false, 'another tab is selected: not settled');
  assert.match(why.join(';'), /'Spells' is not the selected tab/);
}
{
  const pending = { ...settledSnapshot, commands: [...settledSnapshot.commands, { cmd: 'list_feats_for_character', start: 1250 }] };
  const { settled, why } = tabSettled(pending, { tab: 'Spells', clickId: 'c1' });
  assert.equal(settled, false, 'a command without an end is pending: not settled');
  assert.match(why.join(';'), /pending: list_feats_for_character/);
}
{
  const { settled, why } = tabSettled({ ...settledSnapshot, bodyText: 'Loading spells…' }, { tab: 'Spells', clickId: 'c1' });
  assert.equal(settled, false, "'Loading' on screen: not settled");
  assert.match(why.join(';'), /Loading/);
}
{
  const { settled } = tabSettled({ ...settledSnapshot, lastCommand: { id: 'c0', ok: true, at: 500 } }, { tab: 'Spells', clickId: 'c1' });
  assert.equal(settled, false, 'the probe has not reported the click yet: not settled');
}
assert.equal(tabSettled({ ...settledSnapshot, lastCommand: { id: 'c1', ok: false, at: CLICK } }, { tab: 'Spells', clickId: 'c1' }).settled, false, 'a click that failed is never settled');
assert.equal(tabSettled({ ...settledSnapshot, selectedTabs: undefined }, { tab: 'Spells', clickId: 'c1' }).settled, false, 'a snapshot without selectedTabs fails rather than passes');
assert.equal(tabSettled(null, { tab: 'Spells', clickId: 'c1' }).settled, false, 'no snapshot: not settled');

// --- the split: total, command time, remainder -------------------------------------------------
{
  const split = splitTabTiming(settledSnapshot, CLICK);
  // The last thing after the click is the DOM mutation at 1400: total 400 ms.
  assert.equal(split.totalMs, 400, 'total: click to the later of the last mutation and the last command end');
  // Commands inside overlap: 1010..1300 is their union, 290 ms (not the 200 + 80 + 250 = 530 ms sum).
  assert.equal(split.commandMs, 290, 'command time is the union of the command intervals after the click');
  assert.equal(split.screenMs, 110, 'screen time is the remainder');
  assert.deepEqual(split.commands.map((c) => [c.cmd, c.ms]), [['list_spells', 200], ['list_class_spell_levels', 80], ['list_progression_ledger', 250]], 'each command inside the switch, in start order; one that ended before the click is left out');
}
{
  // A command started before the click and still running after it counts from the click on.
  const straddle = { ...settledSnapshot, mutatedAt: 1100, commands: [{ cmd: 'load_saved_character', start: 600, end: 1500 }] };
  const split = splitTabTiming(straddle, CLICK);
  assert.equal(split.totalMs, 500, 'the switch waits for the straddling command to end');
  assert.equal(split.commandMs, 500, 'the straddling command counts only from the click');
  assert.equal(split.screenMs, 0);
  assert.deepEqual(split.commands, [{ cmd: 'load_saved_character', ms: 900, beforeClick: true }], 'its own duration is reported whole, marked as started before the click');
}
{
  // No command and no mutation after the click (the tab was already showing): all zero, never negative.
  const split = splitTabTiming({ ...settledSnapshot, mutatedAt: 800, commands: [] }, CLICK);
  assert.deepEqual([split.totalMs, split.commandMs, split.screenMs], [0, 0, 0]);
}
assert.throws(() => splitTabTiming(settledSnapshot, undefined), /click time/, 'no click time: an error, never a made-up zero');

// --- the printed line --------------------------------------------------------------------------
assert.equal(
  formatTiming('row-a', 'Spells', splitTabTiming(settledSnapshot, CLICK)),
  'TAB-TIMING row-a | Spells | total 400 ms = commands 290 ms + screen 110 ms | list_spells 200 ms, list_class_spell_levels 80 ms, list_progression_ledger 250 ms',
);
assert.equal(
  formatTiming('row-a', 'Pets', { totalMs: 30, commandMs: 0, screenMs: 30, commands: [] }),
  'TAB-TIMING row-a | Pets | total 30 ms = commands 0 ms + screen 30 ms | no command',
);

// --- the samples a row names by place, from a folder an environment variable gives ------------
{
  const dir = mkdtempSync(join(tmpdir(), 'tab-timing-samples-'));
  writeFileSync(join(dir, 'b.pcg'), 'VERSION:6\nCHARACTERNAME:Second Hero\nTABNAME:x\n');
  writeFileSync(join(dir, 'a.pcg'), 'CHARACTERNAME:First Hero\n');
  writeFileSync(join(dir, 'notes.txt'), 'CHARACTERNAME:not a sample\n');
  mkdirSync(join(dir, 'deeper'));
  writeFileSync(join(dir, 'deeper', 'c.pcg'), 'CHARACTERNAME:Not Read\n');
  const samples = samplesIn(dir);
  assert.deepEqual(samples, [{ path: join(dir, 'a.pcg'), name: 'First Hero' }, { path: join(dir, 'b.pcg'), name: 'Second Hero' }], 'the .pcg files right in the folder, sorted, each with its CHARACTERNAME');
  assert.equal(expandSamples('{SAMPLE_2}', samples), join(dir, 'b.pcg'));
  assert.equal(expandSamples('{SAMPLE_1_NAME}', samples), 'First Hero');
  assert.equal(expandSamples('Load', samples), 'Load', 'a text without a placeholder is kept');
  assert.throws(() => expandSamples('{SAMPLE_3}', samples), /sample 3 of 2/, 'a sample the folder does not hold is an error');
  assert.throws(() => expandSamples('{SAMPLE_1}', null), /CODEX_TAB_TIMING_SAMPLE_DIR/, 'no folder: an error that names the variable');
  rmSync(dir, { recursive: true });
}
assert.equal(samplesIn(undefined), null, 'the variable unset: no samples');
assert.equal(samplesIn(''), null, 'the variable empty: no samples');

console.log('tabTiming.test.mjs: ok');
