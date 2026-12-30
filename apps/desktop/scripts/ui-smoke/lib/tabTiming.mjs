// A tab switch's timing, read from uiProbe.ts's snapshot: when the screen has settled after a tab click,
// and how the click-to-settled time splits into backend command time and the rest (screen work). Pure
// functions over a snapshot; run.mjs's `timeTab` step polls the probe and calls them
// (tabTiming.test.mjs tests them on synthetic snapshots).
//
// Times are the webview's own clock (Date.now() in uiProbe.ts): the click's `lastCommand.at`, each
// command's `start`/`end` around the one invoke every command goes through, and `mutatedAt`, the last DOM
// mutation the probe's observer saw. None of them waits for the probe's 150 ms report debounce.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

/** The variable that names the folder of the operator's samples; a row reads them only through it. */
export const SAMPLE_DIR_VAR = 'CODEX_TAB_TIMING_SAMPLE_DIR';

// A loading note: a line of its own, at most about 70 characters, that starts with 'Loading' and ends with '…' or '.'.
const LOADING_NOTE = /^[ \t]*Loading\b[^\n]{0,60}[….][ \t]*$/m;

/**
 * Settled: the probe reported the click (`lastCommand.id === clickId`, ok), `tab` is a selected tab, no
 * command is pending (every record has an `end`), and no loading note is on screen (LOADING_NOTE). `why` names each
 * condition that does not hold.
 */
export function tabSettled(snapshot, { tab, clickId }) {
  if (!snapshot) return { settled: false, why: ['no probe snapshot'] };
  const why = [];
  const last = snapshot.lastCommand;
  if (!last || last.id !== clickId) why.push(`the probe has not reported click ${clickId} yet`);
  else if (!last.ok) why.push(`the click failed: ${last.error ?? 'no reason given'}`);
  if (!Array.isArray(snapshot.selectedTabs)) why.push('the probe reported no selected tabs');
  else if (!snapshot.selectedTabs.includes(tab)) why.push(`'${tab}' is not the selected tab (selected: ${snapshot.selectedTabs.join(', ') || 'none'})`);
  const pending = (snapshot.commands ?? []).filter((c) => c.end == null).map((c) => c.cmd);
  if (pending.length > 0) why.push(`pending: ${pending.join(', ')}`);
  // The screen's loading notes are short lines of their own ('Loading archetype…', 'Loading what this character
  // holds.'); rules text may hold the word inside a line ('Deed Expert Loading') or start a long one with it.
  const note = LOADING_NOTE.exec(snapshot.bodyText ?? '');
  if (note) why.push(`'Loading' on screen: '${note[0].trim()}'`);
  return { settled: why.length === 0, why };
}

/**
 * Quiet: no backend command started between two snapshots taken a quiet window apart (the latest start is
 * the same in both). The probe keeps only its last records, so the list length cannot show this.
 */
export function quietBetween(first, later) {
  if (!first || !later) return false;
  const latestStart = (snapshot) => Math.max(-Infinity, ...(snapshot.commands ?? []).map((c) => c.start));
  return latestStart(first) === latestStart(later);
}

/**
 * Splits the switch that began at `clickAt`. Settled at the later of the last DOM mutation and the last
 * end of a command that ran after the click. `commandMs` is the union of those commands' intervals from
 * the click on (two at once count once); `screenMs` is the rest. Each command is listed with its whole
 * duration, `beforeClick` when it had started before the click.
 */
export function splitTabTiming(snapshot, clickAt) {
  if (!Number.isFinite(clickAt)) throw new Error('splitTabTiming: no click time (lastCommand.at) in the snapshot');
  const inside = (snapshot?.commands ?? []).filter((c) => c.end != null && c.end >= clickAt).sort((a, b) => a.start - b.start);
  const settledAt = Math.max(clickAt, snapshot?.mutatedAt ?? clickAt, ...inside.map((c) => c.end));
  let commandMs = 0;
  let coveredTo = clickAt;
  for (const c of inside) {
    const from = Math.max(c.start, coveredTo);
    if (c.end > from) commandMs += c.end - from;
    coveredTo = Math.max(coveredTo, c.end);
  }
  const totalMs = settledAt - clickAt;
  return {
    totalMs,
    commandMs,
    screenMs: totalMs - commandMs,
    commands: inside.map((c) => ({ cmd: c.cmd, ms: c.end - c.start, ...(c.start < clickAt ? { beforeClick: true } : {}) })),
  };
}

/** The one line a timed tab prints: `TAB-TIMING <row> | <tab> | total = commands + screen | each command`. */
export function formatTiming(rowId, tab, split) {
  const each = split.commands.length > 0 ? split.commands.map((c) => `${c.cmd} ${c.ms} ms${c.beforeClick ? ' (started before the click)' : ''}`).join(', ') : 'no command';
  return `TAB-TIMING ${rowId} | ${tab} | total ${split.totalMs} ms = commands ${split.commandMs} ms + screen ${split.screenMs} ms | ${each}`;
}

/**
 * The `.pcg` files right in `dir` (not below it), sorted, each with its `CHARACTERNAME:` line, so a row
 * can name a sample by place (`{SAMPLE_1}`, `{SAMPLE_1_NAME}`) and the spec never holds a path or a name.
 * `null` when `dir` is unset or empty.
 */
export function samplesIn(dir) {
  if (!dir) return null;
  return readdirSync(dir, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith('.pcg'))
    .map((entry) => join(dir, entry.name))
    .sort()
    .map((path) => ({ path, name: /^CHARACTERNAME:(.*)$/m.exec(readFileSync(path, 'utf8'))?.[1]?.trim() ?? '' }));
}

/** `text` with each `{SAMPLE_<n>}` made the nth sample's path and each `{SAMPLE_<n>_NAME}` its name. */
export function expandSamples(text, samples) {
  return text.replace(/\{SAMPLE_(\d+)(_NAME)?\}/g, (_, n, isName) => {
    if (!samples) throw new Error(`'${text}' names a sample, but ${SAMPLE_DIR_VAR} is not set`);
    const sample = samples[Number(n) - 1];
    if (!sample) throw new Error(`'${text}' names sample ${n} of ${samples.length} in ${SAMPLE_DIR_VAR}`);
    return isName ? sample.name : sample.path;
  });
}

/**
 * A limited row's timings as the guard judges them: the `once` steps (the open) left out, and the first visit of a
 * `firstExempt` step marked `exempt` only when its command record holds the one-time move's write
 * (`move_equipment_copy`); a first visit with nothing to move, or whose move is already saved, is judged like any click.
 */
export function judgedTimings(timings, { once, firstExempt }) {
  const moved = (t) => (t.commands ?? []).some((c) => c.cmd === 'move_equipment_copy');
  return timings.filter((t) => !once.has(t.tab)).map((t) => ({ ...t, exempt: firstExempt.has(t.tab) && t.round === 1 && moved(t) }));
}

/**
 * The limit on a tab switch: each tab's worst click decides (not the best, not the mean). `timings` are a row's
 * timed switches ({tab, totalMs, round, exempt?}); an exempt click (the first Gear visit's one-time move) is not
 * judged. Fewer judged clicks of a tab than `clicks` fails the row: a short run proves nothing.
 */
export function judgeTabLimits(timings, { limitMs, clicks }) {
  const byTab = new Map();
  for (const t of timings.filter((x) => !x.exempt)) byTab.set(t.tab, [...(byTab.get(t.tab) ?? []), t.totalMs]);
  const over = [];
  for (const [tab, times] of byTab) {
    const worstMs = Math.max(...times);
    if (worstMs > limitMs || times.length < clicks - (timings.some((x) => x.exempt && x.tab === tab) ? 1 : 0)) over.push({ tab, worstMs, ...(worstMs > limitMs ? {} : { clicks: times.length }) });
  }
  return { ok: over.length === 0, over };
}
