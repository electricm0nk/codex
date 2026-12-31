// Self-executing, DOM-free test for tabTiming.mjs and uiProbe.ts's command records. Run through tsx (it
// imports uiProbe.ts): `npm test -- tabTiming.test.mjs` in apps/desktop (exits non-zero on the first
// failed assertion). Synthetic probe snapshots (uiProbe.ts's shape: selectedTabs, commands, mutatedAt,
// lastCommand.at) check the settle rule and the split of a tab switch into command time and screen time.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { expandSamples, formatTiming, judgedTimings, judgeTabLimits, quietBetween, samplesIn, splitTabTiming, tabSettled } from './tabTiming.mjs';
import { ipcCommandOf, recordingFetch } from '../../../src/testSupport/uiProbe.ts';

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
  // The screen's loading notes start their line ('Loading archetype…'); a rules text may hold the word inside a line.
  const archetypes = { ...settledSnapshot, bodyText: 'Techslinger\nReplaces Deed Deadeye, Deed Expert Loading, Guntraining' };
  assert.equal(tabSettled(archetypes, { tab: 'Spells', clickId: 'c1' }).settled, true, "'Loading' inside a line of rules text: settled");
  const note = { ...settledSnapshot, bodyText: 'Abilities\nArchetype\n  Loading archetype…' };
  assert.equal(tabSettled(note, { tab: 'Spells', clickId: 'c1' }).settled, false, "a loading note on its own line: not settled");
  assert.match(tabSettled(note, { tab: 'Spells', clickId: 'c1' }).why.join(';'), /Loading archetype…/, 'the reason quotes the note');
  const rules = { ...settledSnapshot, bodyText: 'Gunsmith\nLoading a firearm is a move action that provokes attacks of opportunity unless the wielder has a feat.' };
  assert.equal(tabSettled(rules, { tab: 'Spells', clickId: 'c1' }).settled, true, "a long rules line that starts with 'Loading': settled");
  assert.equal(tabSettled({ ...settledSnapshot, bodyText: 'Loading…' }, { tab: 'Spells', clickId: 'c1' }).settled, false, "a bare 'Loading…': not settled");
  assert.equal(tabSettled({ ...settledSnapshot, bodyText: 'Loading what this character holds.' }, { tab: 'Spells', clickId: 'c1' }).settled, false, 'a note that ends with a full stop: not settled');
}
{
  const { settled } = tabSettled({ ...settledSnapshot, lastCommand: { id: 'c0', ok: true, at: 500 } }, { tab: 'Spells', clickId: 'c1' });
  assert.equal(settled, false, 'the probe has not reported the click yet: not settled');
}
assert.equal(tabSettled({ ...settledSnapshot, lastCommand: { id: 'c1', ok: false, at: CLICK } }, { tab: 'Spells', clickId: 'c1' }).settled, false, 'a click that failed is never settled');
assert.equal(tabSettled({ ...settledSnapshot, selectedTabs: undefined }, { tab: 'Spells', clickId: 'c1' }).settled, false, 'a snapshot without selectedTabs fails rather than passes');
assert.equal(tabSettled(null, { tab: 'Spells', clickId: 'c1' }).settled, false, 'no snapshot: not settled');

// --- the quiet window: no command started between two settled snapshots --------------------------
// A screen may start commands of its own after it first looks settled (the Gear tab's one-time move of
// loose items: a gear write and a re-read per item); the switch has not settled while that goes on.
assert.equal(quietBetween(settledSnapshot, settledSnapshot), true, 'the same commands at both ends: quiet');
{
  const later = { ...settledSnapshot, commands: [...settledSnapshot.commands, { cmd: 'move_equipment_copy', start: 2500, end: 2600 }] };
  assert.equal(quietBetween(settledSnapshot, later), false, 'a command that started and ended inside the window: not quiet');
}
{
  // The probe keeps the last 300 records, so the list length alone cannot show a new command.
  const later = { ...settledSnapshot, commands: [...settledSnapshot.commands.slice(1), { cmd: 'load_saved_character', start: 2700, end: 2800 }] };
  assert.equal(quietBetween(settledSnapshot, later), false, 'a new command while the oldest record dropped out: not quiet');
}
assert.equal(quietBetween(null, settledSnapshot), false, 'no first snapshot: not quiet');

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

// --- the command records: uiProbe.ts wraps the fetch every Tauri invoke posts --------------------
// Tauri defines window.__TAURI_INTERNALS__.invoke read-only, so the probe cannot replace it (the first
// screen run threw "Attempted to assign to readonly property" and the probe never reported).
{
  assert.equal(ipcCommandOf('ipc://localhost/list_spells'), 'list_spells', 'Linux and macOS: ipc://localhost/<cmd>');
  assert.equal(ipcCommandOf('http://ipc.localhost/plugin%3Adialog%7Copen'), 'plugin:dialog|open', 'Windows: http://ipc.localhost/<cmd>, decoded');
  assert.equal(ipcCommandOf(new URL('ipc://localhost/load_saved_character')), 'load_saved_character', 'a URL object');
  assert.equal(ipcCommandOf('http://localhost:14261/src/main.tsx'), null, 'any other fetch is not a command');

  const log = [];
  let ends = 0;
  const answers = [];
  const fakeFetch = (input) => new Promise((resolve) => answers.push({ input, resolve }));
  const fetchWithRecords = recordingFetch(fakeFetch, log, () => { ends += 1; });

  const asked = fetchWithRecords('ipc://localhost/list_spells', { method: 'POST' });
  assert.equal(log.length, 1, 'a command is recorded when it is sent');
  assert.equal(log[0].cmd, 'list_spells');
  assert.equal(log[0].end, undefined, 'no end while the answer is pending');
  answers[0].resolve(new Response('[1,2,3]', { headers: { 'content-type': 'application/json' } }));
  const response = await asked;
  assert.equal(log[0].end, undefined, 'the headers alone do not end it: the body is still on its way');
  assert.deepEqual(await response.json(), [1, 2, 3], 'the answer reaches the caller unchanged');
  assert.ok(log[0].end >= log[0].start, 'it ends when its body is read');
  assert.equal(ends, 1, 'the end is reported once');

  const probeOwn = fetchWithRecords('ipc://localhost/record_ui_probe');
  answers[1].resolve(new Response('null'));
  await (await probeOwn).text();
  assert.equal(log.length, 1, "the probe's own commands are not recorded");

  const page = fetchWithRecords('http://localhost:14261/x.js');
  answers[2].resolve(new Response(''));
  await page;
  assert.equal(log.length, 1, 'a fetch that is not a command is not recorded');

  const failing = recordingFetch(() => Promise.reject(new Error('protocol refused')), log, () => { ends += 1; });
  await assert.rejects(failing('ipc://localhost/list_feats_for_character'), /protocol refused/, 'a failed request still fails for its caller');
  assert.ok(log[1].end != null && ends === 2, 'a failed request ends its record, so it never stays pending');
}

// --- a_row_over_its_limit_fails_and_a_row_under_it_passes: the worst of N clicks decides -------------
{
  const clicks = (tab, ...ms) => ms.map((totalMs, i) => ({ tab, totalMs, round: i + 1 }));
  const under = [...clicks('Spells', 400, 900, 1000), ...clicks('Pets', 30, 40, 35)];
  assert.deepEqual(judgeTabLimits(under, { limitMs: 1000, clicks: 3 }), { ok: true, over: [] }, 'every click at or under 1000 ms: the row passes');
  const oneSlow = [...clicks('Spells', 400, 1001, 300), ...clicks('Pets', 30, 40, 35)];
  const verdict = judgeTabLimits(oneSlow, { limitMs: 1000, clicks: 3 });
  assert.equal(verdict.ok, false, 'one slow click of three fails the row, though the best and the mean are under');
  assert.deepEqual(verdict.over, [{ tab: 'Spells', worstMs: 1001 }], 'the failure names the tab and its worst click');
  const exempt = [{ tab: 'Gear', totalMs: 60000, round: 1, exempt: true }, ...clicks('Gear', 0, 200).slice(1)];
  assert.equal(judgeTabLimits(exempt, { limitMs: 1000, clicks: 2 }).ok, true, 'the first Gear visit (the one-time move) is not judged');
  assert.equal(judgeTabLimits(clicks('Spells', 10), { limitMs: 1000, clicks: 3 }).ok, false, 'fewer clicks than the spec states: the row fails, a short run proves nothing');
}

// --- a_first_gear_visit_with_no_move_is_judged_and_one_with_a_move_is_exempt --------------------------
{
  const gear = (round, totalMs, ...cmds) => ({ tab: 'Gear', totalMs, round, commands: cmds.map((cmd) => ({ cmd, ms: 1 })) });
  const steps = { once: new Set(['open (Load)']), firstExempt: new Set(['Gear']) };
  const open = { tab: 'open (Load)', totalMs: 9000, round: 1, commands: [] };
  const noMove = judgedTimings([open, gear(1, 35000, 'list_equipment_catalog', 'list_held_equipment'), gear(2, 200, 'list_held_equipment'), gear(3, 210, 'list_held_equipment')], steps);
  assert.equal(noMove.some((t) => t.tab === 'open (Load)'), false, 'the open (once) is left out');
  assert.equal(noMove[0].exempt, false, 'a first Gear visit with no move_equipment_copy on its record is judged');
  assert.deepEqual(judgeTabLimits(noMove, { limitMs: 1000, clicks: 3 }), { ok: false, over: [{ tab: 'Gear', worstMs: 35000 }] }, 'so a slow catalog load on it fails the row');
  const moved = judgedTimings([open, gear(1, 12000, 'list_held_equipment', 'move_equipment_copy', 'load_saved_character'), gear(2, 200, 'list_held_equipment'), gear(3, 210, 'list_held_equipment')], steps);
  assert.equal(moved[0].exempt, true, 'a first Gear visit whose record holds the move write is exempt');
  assert.equal(judgeTabLimits(moved, { limitMs: 1000, clicks: 3 }).ok, true, 'and the later visits decide');
  const laterMove = judgedTimings([gear(1, 200, 'list_held_equipment'), gear(2, 5000, 'move_equipment_copy')], steps);
  assert.equal(laterMove[1].exempt, false, 'only the first visit can be exempt, whatever a later one sends');
}

console.log('tabTiming.test.mjs: ok');
