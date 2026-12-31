/**
 * Schema sanity check for `apps/desktop/scripts/ui-smoke/spec.json`. This
 * cannot launch the app (that's `npm run ui-smoke`'s job, and it needs a
 * live Xvfb + Tauri window this test suite must not depend on), but a
 * malformed spec row is a defect independent of whether the app is running
 * — a dangling `setup` reference or a row with nothing to assert would fail
 * silently or crash mid-run instead of failing fast here.
 */
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { assert } from './asserts';

interface SpecRow {
  id: string;
  screen: string;
  setup?: string[];
  steps: unknown[];
  marker: string;
  expect?: string[];
  forbid?: string[];
  selectsNonEmpty?: string[];
  manual?: string;
  notes?: string;
}

const HERE = dirname(fileURLToPath(import.meta.url));
const SPEC_PATH = join(HERE, '..', '..', 'scripts', 'ui-smoke', 'spec.json');
// The timed tab rows, run with `run.mjs --spec tab-timing.json`: the same row shape, plus `op: 'timeTab'`.
const TAB_TIMING_PATH = join(HERE, '..', '..', 'scripts', 'ui-smoke', 'tab-timing.json');

function loadRows(path = SPEC_PATH): SpecRow[] {
  const parsed = JSON.parse(readFileSync(path, 'utf8')) as { rows: SpecRow[] };
  return parsed.rows;
}

// Every tab-timing row times something; each timeTab step names its tab; an operator sample is named only by
// place ({SAMPLE_<n>}), so no row holds a path into the operator's folder.
function verifiesTabTimingRows(rows: SpecRow[]) {
  for (const row of rows) {
    const steps = row.steps as Array<{ op?: string; target?: unknown; settleMs?: unknown }>;
    assert(steps.some((step) => step.op === 'timeTab'), `tab-timing row '${row.id}' has no timeTab step`);
    for (const step of steps.filter((s) => s.op === 'timeTab')) {
      assert(typeof step.target === 'string' && step.target.length > 0, `tab-timing row '${row.id}' has a timeTab step without a target`);
      assert(step.settleMs === undefined || (Number.isInteger(step.settleMs) && (step.settleMs as number) > 0), `tab-timing row '${row.id}' has a timeTab settleMs that is not whole positive ms`);
    }
    assert(!JSON.stringify(row).includes('outbox'), `tab-timing row '${row.id}' names the operator's folder; name a sample as {SAMPLE_<n>}`);
    // An import and a first open can take minutes on a loaded host (a run lost two rows at the 150 s click
    // wait and the 180 s settle wait): those steps carry their own longer wait.
    for (const step of steps as Array<{ op?: string; target?: unknown; label?: unknown; waitMs?: unknown; settleMs?: unknown }>) {
      assert(step.waitMs === undefined || (Number.isInteger(step.waitMs) && (step.waitMs as number) > 0), `tab-timing row '${row.id}' has a waitMs that is not whole positive ms`);
      if (step.op === 'click' && step.target === 'Close report') {
        assert(typeof step.waitMs === 'number' && step.waitMs >= SLOW_STEP_WAIT_MS, `tab-timing row '${row.id}': the import's 'Close report' click needs waitMs >= ${SLOW_STEP_WAIT_MS}`);
      }
      // The first Gear visit puts loose carried items away, one gear write and one re-read per item, with no
      // click (gearOneTimeMove.tsx); on an imported character with many loose items that runs past 600 s.
      // The Gear switch holds a quiet window, so that work is timed as Gear's and not as the next tab's.
      if (step.op === 'timeTab' && step.target === 'Gear') {
        const gear = step as { quietMs?: unknown; settleMs?: unknown };
        assert(typeof gear.quietMs === 'number' && gear.quietMs >= GEAR_QUIET_MS, `tab-timing row '${row.id}': the Gear switch needs quietMs >= ${GEAR_QUIET_MS}`);
        assert(typeof gear.settleMs === 'number' && gear.settleMs >= GEAR_SETTLE_WAIT_MS, `tab-timing row '${row.id}': the Gear switch needs settleMs >= ${GEAR_SETTLE_WAIT_MS}`);
      }
      if (step.op === 'timeTab' && step.label === 'open (Load)') {
        assert(typeof step.settleMs === 'number' && step.settleMs >= SLOW_STEP_WAIT_MS, `tab-timing row '${row.id}': the open needs settleMs >= ${SLOW_STEP_WAIT_MS}`);
      }
    }
  }
}

const SLOW_STEP_WAIT_MS = 600000;
// The Gear switch: a 15 s quiet window (no command started) and an hour to settle (the one-time move).
const GEAR_QUIET_MS = 15000;
const GEAR_SETTLE_WAIT_MS = 3600000;

function verifiesIdsAreUnique(rows: SpecRow[]) {
  const seen = new Set<string>();
  for (const row of rows) {
    assert(!seen.has(row.id), `duplicate row id: '${row.id}'`);
    seen.add(row.id);
  }
}

function verifiesEverySetupRefExists(rows: SpecRow[]) {
  const ids = new Set(rows.map((row) => row.id));
  for (const row of rows) {
    for (const setupId of row.setup ?? []) {
      assert(ids.has(setupId), `row '${row.id}' has a setup ref to unknown row id '${setupId}'`);
    }
  }
}

// A `manual` row is never executed by run.mjs (it is recorded as
// status "manual" without touching the app), so it is exempt from the
// "has something to assert" rule below — its whole point is that this
// cycle could not confirm a marker/expect live. Every OTHER row must have
// something a real run can fail on.
function verifiesEveryAutomatedRowHasSomethingToAssert(rows: SpecRow[]) {
  for (const row of rows) {
    if (row.manual) continue;
    assert(Boolean(row.marker && row.marker.length > 0), `automated row '${row.id}' has no marker`);
    const hasExpect = Boolean(row.expect && row.expect.length > 0);
    const hasSelects = Boolean(row.selectsNonEmpty && row.selectsNonEmpty.length > 0);
    assert(hasExpect || hasSelects, `automated row '${row.id}' asserts nothing (no expect[] and no selectsNonEmpty[])`);
  }
}

function verifiesNoDuplicateStepOrderIsMalformed(rows: SpecRow[]) {
  for (const row of rows) {
    assert(Array.isArray(row.steps), `row '${row.id}'.steps must be an array`);
    for (const step of row.steps as Array<{ op?: string }>) {
      assert(typeof step === 'object' && step !== null && typeof step.op === 'string', `row '${row.id}' has a malformed step`);
    }
  }
}

// `fullyVisible` / `noScroll` name boxes (a data-testid, else a class); a `resize` step names a window size.
function verifiesLayoutKeysAreWellFormed(rows: SpecRow[]) {
  for (const row of rows as Array<SpecRow & { fullyVisible?: unknown; noScroll?: unknown }>) {
    for (const key of ['fullyVisible', 'noScroll'] as const) {
      const value = row[key];
      if (value === undefined) continue;
      assert(Array.isArray(value) && value.length > 0 && value.every((v) => typeof v === 'string' && v.length > 0), `row '${row.id}'.${key} must be a non-empty list of names`);
    }
    for (const step of row.steps as Array<{ op?: string; w?: unknown; h?: unknown; by?: unknown }>) {
      assert(step.by === undefined || step.by === 'label' || step.by === 'testid', `row '${row.id}' has a step with an unknown 'by': ${String(step.by)}`);
      if (step.op !== 'resize') continue;
      assert(Number.isInteger(step.w) && Number.isInteger(step.h) && (step.w as number) > 0 && (step.h as number) > 0, `row '${row.id}' has a resize step without whole-pixel w and h`);
    }
  }
}

// `settleMs` raises a row's 12 s settle budget (the runner polls for the marker, no 'Loading', the selects).
// The rows that first open the Create form and the feat picker need it: both load from the whole corpus.
function verifiesSettleBudgetsAreWellFormed(rows: SpecRow[]) {
  for (const row of rows as Array<SpecRow & { settleMs?: unknown }>) {
    if (row.settleMs === undefined) continue;
    assert(Number.isInteger(row.settleMs) && (row.settleMs as number) > 12000 && (row.settleMs as number) <= 600000, `row '${row.id}'.settleMs must be whole ms above 12000 and at most 600000`);
  }
  for (const id of ['create-character-render', 'sheet-action-add-feat']) {
    const row = rows.find((r) => r.id === id) as (SpecRow & { settleMs?: unknown }) | undefined;
    assert(row?.settleMs !== undefined, `row '${id}' first loads from the whole corpus and must declare settleMs`);
  }
}

function main() {
  const rows = loadRows();
  verifiesSettleBudgetsAreWellFormed(rows);
  verifiesLayoutKeysAreWellFormed(rows);
  assert(rows.length > 0, 'spec.json must declare at least one row');
  verifiesIdsAreUnique(rows);
  verifiesEverySetupRefExists(rows);
  verifiesEveryAutomatedRowHasSomethingToAssert(rows);
  verifiesNoDuplicateStepOrderIsMalformed(rows);

  const timingRows = loadRows(TAB_TIMING_PATH);
  assert(timingRows.length > 0, 'tab-timing.json must declare at least one row');
  verifiesIdsAreUnique(timingRows);
  verifiesEverySetupRefExists(timingRows);
  verifiesEveryAutomatedRowHasSomethingToAssert(timingRows);
  verifiesNoDuplicateStepOrderIsMalformed(timingRows);
  verifiesLayoutKeysAreWellFormed(timingRows);
  verifiesTabTimingRows(timingRows);
  // The limit of a tab switch: 1000 ms, the worst of at least 3 clicks, on the default character, a committed
  // character and the heavy committed multiclass character.
  const { limit } = JSON.parse(readFileSync(TAB_TIMING_PATH, 'utf8')) as { limit?: { ms?: number; clicks?: number } };
  assert(limit?.ms === 1000 && Number.isInteger(limit.clicks) && (limit.clicks as number) >= 3, 'tab-timing.json states the limit: 1000 ms, at least 3 clicks');
  const limited = timingRows.filter((row) => (row as { limited?: boolean }).limited).map((row) => row.id).sort();
  assert(limited.join() === 'tab-timing-committed-character,tab-timing-default-character,tab-timing-heavy-oracle', `the limited rows: ${limited.join()}`);
  // A limited row that imports its character (its first Gear visit runs the one-time move) loads that character a
  // second time, where the move is saved, and times that load's first Gear visit like any click (no firstExempt).
  for (const row of timingRows.filter((r) => (r as { limited?: boolean }).limited && r.steps.some((s) => (s as { op?: string }).op === 'nativeFile'))) {
    const steps = row.steps as Array<{ op?: string; target?: string; label?: string; once?: boolean; firstExempt?: boolean }>;
    const second = steps.findIndex((s) => s.op === 'timeTab' && s.label === 'open (second load)' && s.once === true);
    assert(second > 0 && steps[second - 2]?.target === '✕', `tab-timing row '${row.id}': a second load (the sheet's '✕' back to the character list, the character, then the open labelled 'open (second load)')`);
    const gear = steps.slice(second + 1).find((s) => s.op === 'timeTab' && s.target === 'Gear');
    assert(gear?.label === 'Gear (second load)' && !gear.firstExempt, `tab-timing row '${row.id}': the second load's first Gear visit is timed and judged`);
  }
}

main();
