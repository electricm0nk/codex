#!/usr/bin/env node
// Headless UI smoke runner: drives the real Tauri + React app under Xvfb
// (via .claude/skills/run-desktop/driver.sh) and asserts against DOM truth
// read back from uiProbe.ts's live snapshot (via ui_probe.rs), instead of
// hard-coded pixel coordinates or a screenshot a human has to eyeball.
//
// Usage:
//   RUN_DESKTOP_AGENT=<unique> node scripts/ui-smoke/run.mjs [--only <id>[,<id>...]]
//     [--from <id>] [--out <dir>] [--keep] [--keep-data] [--spec <file>]
//
// `--spec` names the row file, relative to this folder or absolute (default spec.json); tab-timing.json
// holds the timed tab rows (`op: 'timeTab'`, lib/tabTiming.mjs).
//
// The app ALWAYS runs against an isolated, per-run app-data root (SD-36 F6d):
// a fresh mkdtemp dir under os.tmpdir() handed to driver.sh as
// RUN_DESKTOP_DATA_ROOT, which exports it to the app as XDG_DATA_HOME/
// XDG_CONFIG_HOME/XDG_CACHE_HOME (see lib/appDataIsolation.mjs for the Tauri
// path-resolver citation). The run refuses to start if that root resolves onto
// the operator's real store, every row deletes the characters it created
// (via the app's own delete_character command), and the root is removed at the
// end unless --keep-data (or --keep, which leaves the app running on it). Each
// executed row's results.json entry records `app_data_root` and `cleanup`.
//
// See spec.json's own top-level "$comment" for the row schema, and
// SKILL.md / verify-on-screen.sh for the concurrency rules this runner
// inherits (RUN_DESKTOP_AGENT must be unique per concurrently-dispatched
// agent; never 'default').
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import * as driver from './lib/driver.mjs';
import {
  appDataDirFor,
  assertIsolated,
  characterIds,
  cleanupCreatedCharacters,
  createIsolatedDataRoot,
  expandRunPaths,
  fingerprintStore,
  isolatedXdg,
  launchEnv,
  oracleSkipReason,
  pcgenRepoDirFor,
  readProcessEnv,
  removeDataRoot,
} from './lib/appDataIsolation.mjs';
import { extractScreenText } from './lib/clipboard.mjs';
import { folderPickProblem, removeIfMadeSince, shownCampaignPath } from './lib/folderPickGuard.mjs';
import { sendUntilOk } from './lib/commandChannel.mjs';
import {
  centerOf,
  findSelect,
  findTarget,
  pollForFreshProbe,
  readProbeFile,
  layoutProblems,
  screenContains,
  sleepMs,
} from './lib/probe.mjs';
import { applyResult, buildResumeState, buildSkeleton, hasNotRun, summaryLine } from './lib/resultsSkeleton.mjs';
import { selectRows } from './lib/rowSelection.mjs';
import { expandSamples, formatTiming, judgeTabLimits, SAMPLE_DIR_VAR, quietBetween, samplesIn, splitTabTiming, tabSettled } from './lib/tabTiming.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
// A stray folder is removed only when everything in it is newer than this (lib/folderPickGuard.mjs).
const RUN_START_MS = Date.now();
let SPEC_PATH = join(HERE, 'spec.json');

// Applied to EVERY row on top of its own `forbid` list (spec.json's own
// top-level "$comment" documents this same list so it doesn't drift silently
// out of sync with the code that enforces it).
const GLOBAL_FORBID = [
  'could be read from the corpus',
  'failure',
  'Failed to load',
  'requires the desktop runtime',
  'undefined',
  'NaN',
  '[object Object]',
];

// Names that, when clicked in sequence, are expected to walk any screen back
// to the landing page. Reset-to-landing tries each, in order, against
// whatever is currently on screen, re-reading the probe between clicks.
// 'Back to console' leaves the DM toolkit's Encounter builder (no plain Back there), whose console's
// Back reaches the landing page.
const RESET_CLICK_NAMES = ['Back', 'Cancel', 'Close', '✕', '×', 'Close settings', 'Close character', 'Back to console'];
// The candidates reset-to-landing clicks specifically to dismiss an OPEN
// dialog/modal (see resetToLanding's own comment) -- same idea as
// RESET_CLICK_NAMES but tried only after Escape, and only while the probe
// reports at least one open `role=dialog`.
const RESET_CLOSE_NAMES = ['Close settings', 'Close', '✕', '×', 'Cancel', 'Back'];
// Any one of these being present is treated as "we are on the landing screen".
const LANDING_TARGET_NAMES = ['New\nCharacter', 'Load\nCharacter'];
const LANDING_MARKER_PREFIX = 'Browse ';

function parseArgs(argv) {
  const args = { only: null, from: null, out: null, keep: false, keepData: false, xdotool: false, resume: false, spec: null };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--only') {
      args.only = argv[++i];
    } else if (arg === '--from') {
      args.from = argv[++i];
    } else if (arg === '--out') {
      args.out = argv[++i];
    } else if (arg === '--spec') {
      args.spec = argv[++i];
    } else if (arg === '--keep') {
      args.keep = true;
    } else if (arg === '--keep-data') {
      // Keep the run's isolated app-data root on disk after the run (it is
      // removed by default). Rows still delete what they created, so a kept
      // root holds only the seeded starter character.
      args.keepData = true;
    } else if (arg === '--resume') {
      // See this flag's own top-level $comment entry in spec.json for the
      // full contract. Short version: when --out already holds a
      // results.json, skip re-running any row whose entry there is
      // 'green' or 'manual' (carry it forward verbatim) and re-run every
      // other row ('not-run', 'red', 'blocked', or missing entirely) --
      // see lib/resultsSkeleton.mjs's buildResumeState.
      args.resume = true;
    } else if (arg === '--xdotool') {
      // Drives click/type/key via `driver.sh` (xdotool) instead of the DOM
      // command channel -- kept only for direct comparison against the
      // channel's own behavior; not the default path.
      args.xdotool = true;
    } else {
      throw new Error(`unrecognized argument: ${arg}`);
    }
  }
  return args;
}

function loadSpec() {
  const parsed = JSON.parse(readFileSync(SPEC_PATH, 'utf8'));
  const byId = new Map(parsed.rows.map((row) => [row.id, row]));
  return { rows: parsed.rows, byId, limit: parsed.limit };
}

/**
 * Reads a previous run's results.json at `outDir` for `--resume`. Returns
 * `null` (never throws) on a missing file, an empty file, invalid JSON, or
 * anything that doesn't parse to an array -- all treated the same as "no
 * prior results", which `buildResumeState` already handles by re-running
 * everything.
 */
function readResultsFile(outDir) {
  const path = join(outDir, 'results.json');
  if (!existsSync(path)) {
    return null;
  }
  let raw;
  try {
    raw = readFileSync(path, 'utf8');
  } catch {
    return null;
  }
  if (!raw || !raw.trim()) {
    return null;
  }
  try {
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : null;
  } catch {
    return null;
  }
}

function writeResults(outDir, results) {
  writeFileSync(join(outDir, 'results.json'), JSON.stringify(results, null, 2));
}

// ------------------------------------------------------------- probe access
let probePath;
let cmdPath;
let lastSeenTs = 0;
// Set from --xdotool in main() before any row runs. Default (false) routes
// click/type/select/key through the DOM command channel; true falls back to
// driver.sh (xdotool) for direct comparison -- see parseArgs' own comment.
let USE_XDOTOOL = false;
// The isolated app_data_dir the running app resolves (set in main() before
// any row runs; asserted never to be the operator's real store).
let isolatedAppDataDir = null;

/**
 * Checks that every running app process of this agent resolves Tauri's
 * app_data_dir to `isolatedAppDataDir`, read from the LIVE process's own
 * environment (/proc/<pid>/environ) -- proof the isolation reached the
 * binary, not just the env run.mjs built. Returns a problem string or null.
 */
function liveIsolationProblem() {
  const pids = driver.appPids();
  if (pids.length === 0) {
    return 'no running app process found to check';
  }
  for (const pid of pids) {
    const env = readProcessEnv(pid);
    const resolved = env ? appDataDirFor(env) : null;
    if (resolved !== isolatedAppDataDir) {
      return `app pid ${pid} resolves app_data_dir to ${resolved ?? '<unreadable environ>'}, expected ${isolatedAppDataDir}`;
    }
  }
  return null;
}

/** Deletes one character through the app's own delete_character command (DOM command channel). */
function deleteCharacterById(characterId) {
  return sendUntilOk(cmdPath, probePath, { op: 'deleteCharacter', target: characterId }, { ackTimeoutMs: 5000, deadlineMs: 30000 });
}

function latestSnapshot({ requireFresh = false, timeoutMs = 3000 } = {}) {
  const { snapshot, fresh } = pollForFreshProbe(probePath, requireFresh ? lastSeenTs : 0, timeoutMs);
  if (snapshot) {
    lastSeenTs = Math.max(lastSeenTs, snapshot.ts ?? 0);
  }
  return { snapshot, fresh };
}

// ----------------------------------------------------------- step execution
const VIEWPORT_SCROLL_THRESHOLD_Y = 1150;
// How long clickByName will keep polling for a target that isn't on screen
// YET before giving up. The screen just navigated to (by a preceding step in
// the same row) can mount its own content -- a search box, a tab bar -- a
// beat after the navigation-triggering mutation itself, e.g. behind an async
// catalog-data fetch; a single immediate read races that and throws a false
// TargetNotFoundError for an element that was about to exist. Observed
// directly: rows whose FIRST click (from the already-settled landing screen)
// succeeded but whose SECOND click (into the just-mounted next screen) did
// not find its target on the first try.
//
// Also has to absorb the command CHANNEL's own worst case, not just DOM
// mount delay: `clickByNameChannel` sends through `poll_ui_probe_command`,
// which the frontend only drains between one `invoke()` round trip and the
// next (uiProbe.ts's `startCommandChannel` -- deliberately serialized, one
// in-flight poll at a time). That same file documents this webview's
// input-to-paint / IPC latency as varying "anywhere from well under a
// second up to 60+ seconds for the SAME click on the SAME element in
// different sessions, with no observed correlation to system load" -- and a
// single such stall blocks the WHOLE poll chain, not just the one command
// racing it. A 10s budget was sized only for the mount-delay case above and
// is well short of that documented ceiling: reproduced directly (2026-09-18)
// as a cascade -- one command-channel stall mid-run left FOUR consecutive
// rows (settings-tab-bug, settings-tab-enhancement, settings-tab-developer,
// settings-close-esc) all timing out on an element that was genuinely on
// screen the whole time (each row's own resetToLanding/setup immediately
// re-enters the same still-stalled channel, so the cascade doesn't stop
// until the underlying stall itself clears), while the very next command
// sent once the stall cleared succeeded immediately. 75s was meant to
// comfortably clear the documented 60s+ ceiling, but the ceiling itself
// moved: reproduced directly (2026-09-18, equipment-catalog-open-and-search)
// as a single stall measured end-to-end at ~80s -- a lone `click` command
// (no retry loop involved) sent from a settled landing screen produced
// zero probe change for 78+ seconds and then the click's own navigation
// AND the next screen's full async data load both appeared in the very
// next poll, meaning the whole webview/IPC pipeline was frozen for that
// stretch, not merely slow to fetch data (a slow-but-alive pipeline would
// have shown the navigated-to screen's own "loading" state well before its
// data arrived; none did). Unrelated to which screen or how much data it
// loads -- the earlier settings-tab cascade this constant was first raised
// for carries no large payload either. 150s gives headroom above the newly
// observed ~80s instance the same way 75s gave headroom above the
// previously observed ceiling.
const CLICK_TARGET_WAIT_MS = 150000;

class TargetNotFoundError extends Error {
  constructor(name) {
    super(`target not found: '${name}'`);
    this.name = 'TargetNotFoundError';
  }
}

/**
 * Clicks the named target through the DOM command channel: the webview
 * itself finds the element (same name-matching the probe uses -- see
 * `uiProbe.ts`'s `matchCommandTarget`), scrolls it into view, and calls
 * `el.click()`. Retries the *send* (not just the wait) for up to
 * `CLICK_TARGET_WAIT_MS`, because the target this call is racing may not be
 * mounted yet at all (a screen the previous step just navigated to can
 * mount its own content -- a search box, a tab bar -- a beat later, see
 * `CLICK_TARGET_WAIT_MS`'s own comment); a single command's own
 * `sendCommand` ack timeout is much shorter and is not what's being waited
 * out here. The send is repeated only when the webview ANSWERED "not
 * found"; an unanswered command is waited for, never sent twice (SD-36 F4d:
 * a late-acknowledged `click Load` had already opened the sheet, and every
 * re-send then failed on the vanished button).
 */
function clickByNameChannel(name, index, by, waitMs = CLICK_TARGET_WAIT_MS) {
  // Re-sends only on a 'not there yet' answer; a late acknowledgement is waited for, never
  // answered with a second send (lib/commandChannel.mjs's sendUntilOk).
  const result = sendUntilOk(cmdPath, probePath, { op: 'click', target: name, index, ...(by ? { by } : {}) }, { ackTimeoutMs: 2000, deadlineMs: waitMs });
  if (!result.ok) {
    throw new TargetNotFoundError(`${name}${result.error ? ` (${result.error})` : ''}`);
  }
}

/** Clicks the named target via xdotool, scrolling it into view first if the probe says it's below the fold. Only reached with --xdotool. */
function clickByNameXdotool(name, waitMs = CLICK_TARGET_WAIT_MS) {
  const deadline = Date.now() + waitMs;
  let snapshot;
  let target;
  for (;;) {
    ({ snapshot } = latestSnapshot());
    target = findTarget(snapshot, name);
    if (target || Date.now() >= deadline) {
      break;
    }
    sleepMs(150);
  }
  if (target && target.rect.y > VIEWPORT_SCROLL_THRESHOLD_Y) {
    driver.scroll(960, 600, 6);
    ({ snapshot } = latestSnapshot({ requireFresh: true, timeoutMs: 3000 }));
    target = findTarget(snapshot, name);
  }
  if (!target) {
    throw new TargetNotFoundError(name);
  }
  const { x, y } = centerOf(target.rect);
  const baselineTs = snapshot?.ts ?? 0;
  driver.click(x, y);
  // The first click issued after any idle gap in this webview (the very
  // first click of a fresh launch; also, empirically, a row's own first
  // click after the gap since the previous row) can be silently swallowed
  // -- no exception, no DOM mutation, and an identical click moments later
  // succeeds with nothing else different. A same-coordinate immediate
  // re-click was tried as a fix and reverted: firing two clicks ~1.2s apart
  // was caught putting WebKitGTK into a stuck state where every further
  // click AND key event stopped registering for the rest of the process's
  // life. 2000ms is well outside any double-click gesture window (GTK's own
  // default multi-click timeout is a few hundred ms), so a single retry
  // after a full 2s wait targets the same swallowed-first-click pattern
  // without that risk.
  const { fresh } = pollForFreshProbe(probePath, baselineTs, 2000, 100);
  if (!fresh) {
    driver.click(x, y);
  }
}

/**
 * An OS-level click at `offset` ({x, y}, CSS px) from the top-left of the named target's rect: for a
 * spot no control names, such as a point on a map image below its "Add map…" button (a map pin).
 */
function clickAtOffset(name, offset) {
  const deadline = Date.now() + CLICK_TARGET_WAIT_MS;
  let target;
  for (;;) {
    target = findTarget(latestSnapshot().snapshot, name);
    if (target || Date.now() >= deadline) {
      break;
    }
    sleepMs(150);
  }
  if (!target) {
    throw new TargetNotFoundError(name);
  }
  const x = Math.round(target.rect.x + offset.x);
  const y = Math.round(target.rect.y + offset.y);
  const before = latestSnapshot().snapshot?.bodyText ?? '';
  driver.click(x, y);
  // The swallowed-first-click clickByNameXdotool documents: both spots this serves change the screen's
  // text when the click lands (a pin dialog, a detail panel), so the text unchanged after 2 s means
  // the click was swallowed, and it is sent once more. (A fresh probe timestamp is no proof here: a
  // report from any other mutation would hide a swallowed click.)
  sleepMs(2000);
  if ((latestSnapshot().snapshot?.bodyText ?? '') === before) {
    driver.click(x, y);
  }
}

// `by: 'label'` matches the aria-label or the enclosing <label> (uiProbe.ts's labelOf), the
// channel only: xdotool reads the probe's names.
// `waitMs`: a step's own wait for its target (a `click` step's `waitMs`), for a target that comes after slow work.
function clickByName(name, index, by, waitMs = CLICK_TARGET_WAIT_MS) {
  return USE_XDOTOOL && !by ? clickByNameXdotool(name, waitMs) : clickByNameChannel(name, index, by, waitMs);
}

/**
 * Types into whatever currently has focus -- always preceded by a `click`
 * step in every row (see spec.json). Retries like `clickByNameChannel`/
 * `selectByName` (up to `CLICK_TARGET_WAIT_MS`, not a single 5s shot): this
 * command rides the exact same command channel and is subject to the exact
 * same documented webview stall (see `CLICK_TARGET_WAIT_MS`'s own comment --
 * "anywhere from well under a second up to 60+ seconds ... with no observed
 * correlation to system load", confirmed directly on multiple unrelated
 * screens), so giving it a short non-retried timeout while `click`/`select`
 * get a long retried one is an inconsistency in the harness, not a real
 * per-op difference -- whichever command happens to be in flight when a
 * stall hits was failing fast here while its neighbors rode it out.
 */
function typeText(text, keys = false) {
  if (USE_XDOTOOL || keys) {
    // A step's `keys: true`: real key presses through the X server (driver.sh, xdotool), which a rich-text editor
    // takes as typing (its Markdown shortcuts, Enter); the DOM channel inserts the text in one edit.
    if (keys) driver.focus();
    driver.type(text);
    return;
  }
  // Re-sends only on a 'not there yet' answer; a late acknowledgement is waited for, never
  // answered with a second send (lib/commandChannel.mjs's sendUntilOk).
  const result = sendUntilOk(cmdPath, probePath, { op: 'type', text }, { ackTimeoutMs: 2000, deadlineMs: CLICK_TARGET_WAIT_MS });
  if (!result.ok) {
    throw new Error(`type command failed: ${result.error ?? 'unknown error'}`);
  }
}

/**
 * Picks `text` (an <option>'s own text/value) on the `<select>` located by
 * `target`. DOM-command-channel only (`executeCommand`'s own `select` case
 * in uiProbe.ts already supported this op; run.mjs just never exposed it
 * before now) -- added because CreateCharacterForm's race/class selects
 * carry no accessible name of their own (`nameOf()` reports a `<select>`'s
 * full concatenated option text, since it has non-empty textContent, never
 * its `id`), so `target` must be a substring unique to the WANTED select's
 * option list (e.g. an option's own text), not the select's id. No
 * `--xdotool` fallback: this op did not exist before, so there is no prior
 * xdotool-based behavior to preserve parity with.
 */
function selectByName(target, text, index, by) {
  // Re-sends only on a 'not there yet' answer; a late acknowledgement is waited for, never
  // answered with a second send (lib/commandChannel.mjs's sendUntilOk).
  const result = sendUntilOk(cmdPath, probePath, { op: 'select', target, text, ...(index === undefined ? {} : { index }), ...(by ? { by } : {}) }, { ackTimeoutMs: 2000, deadlineMs: CLICK_TARGET_WAIT_MS });
  if (!result.ok) {
    throw new TargetNotFoundError(`${target}${result.error ? ` (${result.error})` : ''}`);
  }
}

/**
 * Dispatches a key (e.g. `Escape`) against `document.activeElement`.
 *
 * Retries like `clickByNameChannel`/`selectByName`/`typeText` (up to
 * `CLICK_TARGET_WAIT_MS`), for the same reason `typeText` does (see its own
 * comment): this is the exact defect reproduced live 2026-09-18 against
 * `sheet-action-add-armor-gear-picker`, whose own spec.json notes describe
 * "the 'key: Escape' command's own ack times out (5000ms) after Add Armor's
 * picker opens" and treat it as a suspected app-side main-thread block
 * specific to the armor catalog. It is not: `buildItemPickerConfig` routes
 * Add Weapon and Add Armor through the IDENTICAL `loadEquipment('ArmsArmor')`
 * query and the same catalog-agnostic `ItemPickerModal`/`mapEquipmentCatalogEntries`
 * (a plain, uncomputed `.map()`, nothing prerequisite-checked or O(n^2)) --
 * there is no armor-specific render path for anything to be slow in.
 * Reproduced directly instead: a lone `key: Escape` command genuinely
 * un-acknowledged for 24+ seconds (a fresh command sent moments later
 * completed in ~100ms), matching this file's own already-documented,
 * screen-independent webview stall (`CLICK_TARGET_WAIT_MS`'s comment). The
 * bug was this function alone never getting the same retry budget every
 * other command-channel op already has, so the one command that happened to
 * be in flight when a stall hit failed the whole row (and, via a dialog left
 * open behind it, blocked every row after it) while an identical stall
 * hitting a `click` step would have been silently ridden out.
 */
function pressKey(key, keys = false) {
  if (USE_XDOTOOL || keys) {
    if (keys) driver.focus();
    driver.key(key);
    return;
  }
  // Re-sends only on a 'not there yet' answer; a late acknowledgement is waited for, never
  // answered with a second send (lib/commandChannel.mjs's sendUntilOk).
  const result = sendUntilOk(cmdPath, probePath, { op: 'key', key }, { ackTimeoutMs: 2000, deadlineMs: CLICK_TARGET_WAIT_MS });
  if (!result.ok) {
    throw new Error(`key command failed: ${result.error ?? 'unknown error'}`);
  }
}

// Print's Save PDF button reads 'Saving…' until the PDF is rendered and written, which on the pegged app takes
// tens of seconds; a row's own wait and marker budget (12 s) are shorter, so a save waits the label out here.
// Set by a saving native dialog; the main loop relaunches the app before the next row (see its comment).
let savedAFile = false;

function waitWhileSaving() {
  const deadline = Date.now() + 120000;
  while (Date.now() < deadline) {
    const { snapshot } = latestSnapshot({ requireFresh: false, timeoutMs: 500 });
    if (snapshot && !screenContains(snapshot, 'Saving…')) {
      return;
    }
    sleepMs(500);
  }
}

// A native file dialog is an X window of its own, so this one step is OS-level input: the command
// channel only reaches the webview. `relativePath` is from the repo root (an absolute path is kept
// as given). GTK's chooser takes a typed path after ctrl+L. An open dialog's title starts "Open"; a
// save dialog's starts "Save", and its target is removed first so GTK asks no overwrite question.
// The campaign folder pickers ("Create the campaign folder in…", "Open a campaign folder") and the map
// picker ("Add a map image") are the app's other titles. A folder picker opened on "Recent" ignores a
// typed folder, so every non-save dialog first goes Home (alt+Home), where the typed path selects.
function chooseInNativeFileDialog(relativePath) {
  const env = { ...process.env, DISPLAY: `:${driver.displayNum()}` };
  const xdotool = (...args) => spawnSync('xdotool', args, { encoding: 'utf8', env });
  // After a Save PDF the app's main thread stays at ~100% CPU, so the next dialog maps (and closes) tens of
  // seconds late; a user's second save works, only slowly (E7.1 r18 hand proof), so these waits are generous.
  const deadline = Date.now() + 60000;
  let dialog = '';
  while (!dialog && Date.now() < deadline) {
    dialog = xdotool('search', '--onlyvisible', '--name', '^(Open|Save|Create the campaign folder|Add a map)').stdout.trim().split(/\s+/)[0] ?? '';
    if (!dialog) {
      sleepMs(250);
    }
  }
  if (!dialog) {
    throw new Error('no native file dialog appeared');
  }
  const target = resolve(driver.APP_ROOT, '..', '..', relativePath);
  const title = xdotool('getwindowname', dialog).stdout.trim();
  const saving = title.startsWith('Save');
  if (saving) {
    rmSync(target, { force: true });
  }
  // A dialog found the moment it maps can drop keys typed before it paints, so it settles first, and
  // the path is typed again (at most 3 times) while the dialog is still open after Return.
  sleepMs(700);
  const stillOpen = () => xdotool('search', '--onlyvisible', '--name', '.').stdout.split(/\s+/).includes(dialog);
  // No window manager runs under Xvfb, so the app's window can take X input focus back while the dialog is
  // open; the unqualified `type` and `Return` then reach the app (the path into the campaign-name field, Return
  // submitting the form with the chooser's default folder). Each is sent only while the dialog holds focus.
  const dialogHasFocus = () => xdotool('getwindowfocus').stdout.trim() === dialog;
  const focusDialog = () => {
    for (let tries = 0; tries < 10; tries += 1) {
      xdotool('windowfocus', '--sync', dialog);
      sleepMs(100);
      if (dialogHasFocus()) return true;
    }
    return false;
  };
  for (let attempt = 0; attempt < 3; attempt += 1) {
    if (!focusDialog()) {
      continue;
    }
    if (!saving) {
      xdotool('key', '--window', dialog, 'alt+Home');
      sleepMs(500);
    }
    xdotool('key', '--window', dialog, 'ctrl+l');
    sleepMs(300);
    // A save dialog selects the offered name up to its extension, and a retry finds the last typed
    // path: select all of it, so the typed path replaces it whole rather than becoming "path.pdf.pdf".
    xdotool('key', '--window', dialog, 'ctrl+a');
    sleepMs(200);
    if (!focusDialog()) {
      continue;
    }
    xdotool('type', '--delay', '30', '--', target);
    sleepMs(300);
    if (!saving) {
      // GTK completes a typed folder inline with its only subfolder, selected; Delete drops it, so
      // `<dir>/` picks <dir> itself.
      xdotool('key', '--window', dialog, 'Delete');
      sleepMs(200);
    }
    if (!dialogHasFocus()) {
      continue; // the path went (partly) elsewhere: retype rather than let Return land in the app
    }
    xdotool('key', 'Return');
    const closeBy = Date.now() + (saving ? 45000 : 3000);
    while (stillOpen() && Date.now() < closeBy) {
      sleepMs(250);
    }
    if (!stillOpen()) {
      if (saving) {
        waitWhileSaving();
        savedAFile = true;
      }
      return title;
    }
  }
  throw new Error(`the native dialog stayed open after typing ${target} three times`);
}

// The control for a campaign folder pick: the path the app took (read from the screen) must be inside the
// run's data root, else the row fails naming both, and a folder this run made there is removed. A pick
// that shows no path yet gets no verdict here; the row's own steps and expects judge it.
function checkCampaignFolderPick() {
  const dataRoot = resolve(isolatedAppDataDir, '..', '..');
  const deadline = Date.now() + 5000;
  let shown = null;
  while (!shown && Date.now() < deadline) {
    shown = shownCampaignPath(latestSnapshot({ requireFresh: false, timeoutMs: 500 }).snapshot);
    if (!shown) sleepMs(250);
  }
  const problem = shown && folderPickProblem(shown, dataRoot);
  if (!problem) return;
  const { removed, older } = removeIfMadeSince(shown, RUN_START_MS);
  const cleanup = removed ? `removed '${shown}' (made by this run)` : older ? `kept '${shown}': ${older} entries predate this run` : 'no folder was made there';
  throw new Error(`${problem}; ${cleanup}`);
}

// A row with `sidecar: true` runs the app's `pcg_import`: built into the target directory the app
// runs from, which is where a dev build looks for it. A failure stops the run, naming the build.
function buildSidecar() {
  const targetDir = process.env.CARGO_TARGET_DIR ?? join(driver.APP_ROOT, 'src-tauri', 'target');
  console.log(`Building pcg_import into ${targetDir}...`);
  const result = spawnSync('cargo', ['build', '--locked', '-p', 'codex-ingest', '--bin', 'pcg_import'], {
    cwd: resolve(driver.APP_ROOT, '..', '..'),
    env: { ...process.env, CARGO_TARGET_DIR: targetDir },
    stdio: 'inherit',
  });
  if (result.status !== 0) {
    throw new Error('cargo build of pcg_import failed');
  }
}

// A row with `examplePack: true` adds the example pack from a file: docs/packs/example built the way a
// pack's build does (every file by its path, a fresh SHA256SUMS, a gzip tar) into
// {XDG_DATA_HOME}/example.codexpack, which lives and dies with the run.
function buildExamplePack(xdgDataHome) {
  const source = resolve(driver.APP_ROOT, '..', '..', 'docs', 'packs', 'example');
  const out = join(xdgDataHome, 'example.codexpack');
  mkdirSync(xdgDataHome, { recursive: true });
  const script = [
    'import hashlib, io, os, sys, tarfile',
    'src, out = sys.argv[1], sys.argv[2]',
    'members = {}',
    'for root, _, files in os.walk(src):',
    '    for name in files:',
    '        path = os.path.join(root, name)',
    "        members[os.path.relpath(path, src).replace(os.sep, '/')] = open(path, 'rb').read()",
    "members.pop('SHA256SUMS', None)",
    "members['SHA256SUMS'] = ''.join(f'{hashlib.sha256(d).hexdigest()}  {n}\\n' for n, d in sorted(members.items())).encode()",
    "with tarfile.open(out, 'w:gz', format=tarfile.USTAR_FORMAT) as tar:",
    '    for name, data in sorted(members.items()):',
    '        info = tarfile.TarInfo(name); info.size = len(data); info.mode = 0o644',
    '        tar.addfile(info, io.BytesIO(data))',
  ].join('\n');
  const result = spawnSync('python3', ['-c', script, source, out], { stdio: 'inherit' });
  if (result.status !== 0) {
    throw new Error('building the example pack failed');
  }
  console.log(`Example pack built: ${out}`);
}

// How long the first probe report may take after the window appears (see main()'s note).
const FIRST_PROBE_DEFAULT_MS = 900000;

// `op: 'resize'` sets the app window to w x h (OS-level, xdotool); `restoreWindowSize` puts it back to the
// whole display after the row, whatever the row's outcome, so a small-window row never leaks into the next.
let windowResized = false;
function windowXdotool(...args) {
  const env = { ...process.env, DISPLAY: `:${driver.displayNum()}` };
  return spawnSync('xdotool', args, { encoding: 'utf8', env });
}
function appWindowId() {
  const state = existsSync(driver.stateFilePath()) ? readFileSync(driver.stateFilePath(), 'utf8') : '';
  const id = /^WINDOW_ID=(\S+)/m.exec(state)?.[1];
  if (!id) throw new Error('resize: no WINDOW_ID in the driver state file');
  return id;
}
function resizeWindow(w, h) {
  const result = windowXdotool('windowsize', appWindowId(), String(w), String(h));
  if (result.status !== 0) throw new Error(`resize: xdotool windowsize failed: ${result.stderr.trim()}`);
  windowResized = true;
  sleepMs(1500); // the webview lays out again after the resize
}
function restoreWindowSize() {
  if (!windowResized) return;
  const [w, h] = windowXdotool('getdisplaygeometry').stdout.trim().split(/\s+/);
  if (w && h) windowXdotool('windowsize', appWindowId(), w, h);
  windowResized = false;
  sleepMs(1500);
}

// The operator's samples, by place, from the folder $CODEX_TAB_TIMING_SAMPLE_DIR names (lib/tabTiming.mjs);
// null when it is unset, and a row naming {SAMPLE_<n>} is then recorded 'manual' with a SKIPPED reason.
const SAMPLES = samplesIn(process.env[SAMPLE_DIR_VAR]);

// A timed tab: how long the screen may take to settle after the click (600 s: on a loaded host a sample's reload
// ran past 180 s), and how long it must stay settled
// (no new command, still no 'Loading') before the time is read, so a command a render starts late is counted.
const TAB_SETTLE_WAIT_MS = 600000;
const TAB_QUIET_MS = 1000;
// The current row's id and its timed tabs, attached to its results.json entry (`timings`).
let currentRowId = '';
let rowTimings = [];

/**
 * `op: 'timeTab'`: clicks the tab `target` (through the command channel, like `click`), waits until the
 * screen has settled (lib/tabTiming.mjs's tabSettled: the tab selected -- `tab`, else `target` -- no command
 * pending, no 'Loading'), and prints the click-to-settled time split into command time and screen time,
 * under `label` (else the tab).
 * Not settled within the wait: the row fails, naming what did not hold.
 */
function timeTab(step) {
  const tab = step.tab ?? step.target;
  // The click waits as long as the switch may take: a sync command still running blocks the webview's ack.
  const ack = sendUntilOk(cmdPath, probePath, { op: 'click', target: step.target, ...(step.index === undefined ? {} : { index: step.index }), ...(step.by ? { by: step.by } : {}) }, { ackTimeoutMs: 2000, deadlineMs: step.settleMs ?? TAB_SETTLE_WAIT_MS });
  if (!ack.ok) {
    throw new TargetNotFoundError(`${step.target}${ack.error ? ` (${ack.error})` : ''}`);
  }
  const deadline = Date.now() + (step.settleMs ?? TAB_SETTLE_WAIT_MS);
  let why = [];
  let last = null;
  for (;;) {
    const { snapshot } = latestSnapshot({ requireFresh: false, timeoutMs: 500 });
    const state = tabSettled(snapshot, { tab, clickId: ack.id });
    if (state.settled) {
      // `quietMs` (a step's own quiet window) holds until a screen's own follow-up commands are done too.
      sleepMs(step.quietMs ?? TAB_QUIET_MS);
      const later = latestSnapshot({ requireFresh: false, timeoutMs: 500 }).snapshot;
      if (tabSettled(later, { tab, clickId: ack.id }).settled && quietBetween(snapshot, later)) {
        const split = splitTabTiming(later, later.lastCommand.at);
        const label = step.label ?? tab;
        rowTimings.push({ tab: label, ...split });
        console.log(formatTiming(currentRowId, label, split));
        return;
      }
    } else {
      why = state.why;
      last = snapshot;
    }
    if (Date.now() >= deadline) {
      // The last records name what the screen waited on (or that no command was recorded since the click).
      const tail = (last?.commands ?? []).slice(-4).map((c) => `${c.cmd} ${c.end == null ? 'pending' : `${c.end - c.start} ms`}${c.start < (last?.lastCommand?.at ?? 0) ? ' (before the click)' : ''}`);
      throw new Error(`timeTab '${tab}': not settled ${step.settleMs ?? TAB_SETTLE_WAIT_MS} ms after the click: ${why.join('; ')}; last commands: ${tail.join(', ') || 'none'}`);
    }
    sleepMs(100);
  }
}

/**
 * A `limited` row (spec `limit: {ms, clicks}`): after its first pass, every timed tab is clicked again until it
 * has been clicked `clicks` times (a step with `once` -- the open -- is not repeated), then the worst click of
 * each tab must be at most `ms` (lib/tabTiming.mjs's judgeTabLimits). A tab over it fails the row.
 */
function judgeRowLimit(row, limit) {
  const timed = (row.steps ?? []).filter((s) => s.op === 'timeTab');
  for (const t of rowTimings) t.round = 1;
  for (let round = 2; round <= limit.clicks; round += 1) {
    for (const step of timed.filter((s) => !s.once)) {
      const before = rowTimings.length;
      timeTab(step);
      for (const t of rowTimings.slice(before)) t.round = round;
    }
  }
  const once = new Set(timed.filter((s) => s.once).map((s) => s.label ?? s.tab ?? s.target));
  const exempt = new Set(timed.filter((s) => s.firstExempt).map((s) => s.label ?? s.tab ?? s.target));
  const judged = rowTimings.map((t) => ({ ...t, exempt: once.has(t.tab) || (exempt.has(t.tab) && t.round === 1) })).filter((t) => !once.has(t.tab));
  const verdict = judgeTabLimits(judged, { limitMs: limit.ms, clicks: limit.clicks });
  console.log(`TAB-LIMIT ${row.id} | ${verdict.ok ? 'ok' : 'OVER'} | limit ${limit.ms} ms, ${limit.clicks} clicks, worst click decides${verdict.over.map((o) => ` | ${o.tab} ${o.worstMs} ms${o.clicks ? ` (${o.clicks} clicks)` : ''}`).join('')}`);
  if (!verdict.ok) throw new Error(`tab switch over ${limit.ms} ms (worst of ${limit.clicks} clicks): ${verdict.over.map((o) => `${o.tab} ${o.worstMs} ms`).join(', ')}`);
}

function runStep(step) {
  switch (step.op) {
    case 'resize':
      resizeWindow(step.w, step.h);
      break;
    case 'nativeFile':
      if (chooseInNativeFileDialog(expandSamples(expandRunPaths(step.text, isolatedAppDataDir && dirname(isolatedAppDataDir), PCGEN_REPO_DIR), SAMPLES)).startsWith('Create the campaign folder')) {
        checkCampaignFolderPick();
      }
      break;
    case 'click':
      if (step.offset) {
        clickAtOffset(step.target, step.offset);
      } else {
        clickByName(expandSamples(step.target, SAMPLES), step.index, step.by, step.waitMs);
      }
      break;
    case 'timeTab':
      timeTab(step);
      break;
    case 'type':
      typeText(expandRunPaths(step.text, isolatedAppDataDir && dirname(isolatedAppDataDir), PCGEN_REPO_DIR), step.keys === true);
      break;
    case 'select':
      selectByName(step.target, step.text, step.index, step.by);
      break;
    case 'key':
      pressKey(step.key, step.keys === true);
      break;
    case 'scroll':
      driver.scroll(960, 600, step.ticks ?? 5, step.direction ?? 'down');
      break;
    case 'wait':
      sleepMs(step.ms ?? 500);
      break;
    default:
      throw new Error(`unknown step op: ${step.op}`);
  }
  // Let the debounced MutationObserver (~150ms) settle before the next step
  // reads the probe.
  sleepMs(220);
}

// The PCGen checkout `{PCGEN_REPO_DIR}` names, and the commit it must be at (scripts/pcgen-oracle-pin.env).
const PCGEN_REPO_DIR = pcgenRepoDirFor(process.env, homedir());
const PCGEN_ORACLE_SHA = (() => {
  try {
    const pin = readFileSync(resolve(driver.APP_ROOT, '..', '..', 'scripts', 'pcgen-oracle-pin.env'), 'utf8');
    return /^PCGEN_ORACLE_SHA=([0-9a-f]+)/m.exec(pin)?.[1] ?? '';
  } catch {
    return '';
  }
})();

// The step a TargetNotFoundError came from, for the red row's reason (SD-37 E6.6: a 200-step row that
// says only "target not found: 'X'" cannot be diagnosed; the step number and screen can).
let currentStepInfo = '';

function runSteps(steps, label = 'row') {
  steps.forEach((step, index) => {
    currentStepInfo = `${label} step ${index + 1}/${steps.length} (${step.op} ${JSON.stringify(step.target ?? step.text ?? step.key ?? '')})`;
    runStep(step);
  });
}

// -------------------------------------------------------- reset-to-landing
function isOnLanding(snapshot) {
  if (!snapshot) return false;
  // A modal (e.g. SettingsModal) overlays the landing screen without
  // unmounting it -- LandingScreen's own targets (New/Load Character, the
  // Browse-* links) stay present in the DOM, just visually covered. Without
  // this check, isOnLanding() false-positives "already on landing" while a
  // dialog is still open from a previous row, so resetToLanding() skips
  // closing it. The next row's own "open settings" click then lands on the
  // now-covering modal backdrop (position:fixed, zIndex 1000, onClick=
  // onClose) instead of the real gear button underneath (zIndex 950),
  // closing the modal instead of opening it -- observed directly as a
  // strict pass/fail alternation across consecutive runs of the same row.
  if (Array.isArray(snapshot.dialogs) && snapshot.dialogs.length > 0) {
    return false;
  }
  if (LANDING_TARGET_NAMES.some((name) => findTarget(snapshot, name))) {
    return true;
  }
  return (snapshot.targets ?? []).some((t) => t.name.startsWith(LANDING_MARKER_PREFIX));
}

/** Returns true on success, false if landing was not reached within the try budget (row should be blocked). */
function resetToLanding(maxAttempts = 6) {
  let { snapshot } = latestSnapshot();
  for (let attempt = 0; attempt < maxAttempts; attempt += 1) {
    if (isOnLanding(snapshot)) {
      return true;
    }
    if (Array.isArray(snapshot?.dialogs) && snapshot.dialogs.length > 0) {
      // A dialog/modal is open (isOnLanding's own dialog guard is exactly
      // why this branch, not the plain click-a-recognized-name branch
      // below, runs first): Escape closes most of this app's dialogs
      // outright (LevelUpDialog, SkillAllocationDialog, ItemPickerModal,
      // ThemeBrowserModal all wire a keydown handler for it), but
      // SettingsModal historically did not reliably respond to a lone
      // Escape from this harness -- so this also tries a named close/
      // cancel control every attempt, not only as a last resort once
      // nothing else is recognized (the previous behavior, which is what
      // let a still-open SettingsModal block every row after it for the
      // rest of a run -- see docs/stc/stc-36-consolidation/artifacts/
      // ui-smoke/final/RECEIPT.md's "4 blocked" rows).
      //
      // `pressKey` can throw (a `key` command that never gets acknowledged
      // within its own timeout, e.g. under a transient command-channel
      // backlog) -- reset-to-landing is a best-effort retry loop, so a
      // single failed Escape must fall through to the next attempt rather
      // than aborting the whole row the way an uncaught exception would.
      try {
        pressKey('Escape');
      } catch {
        // fall through to the next attempt regardless
      }
      sleepMs(220);
      ({ snapshot } = latestSnapshot());
      if (isOnLanding(snapshot)) {
        return true;
      }
      const closeName = RESET_CLOSE_NAMES.find((name) => findTarget(snapshot, name));
      if (closeName) {
        try {
          clickByName(closeName);
        } catch {
          // The close/cancel control the probe just reported can still
          // vanish before the click lands (another close path won the
          // race) -- fall through to the next attempt either way.
        }
        sleepMs(300);
      }
      ({ snapshot } = latestSnapshot({ requireFresh: false, timeoutMs: 2000 }));
      continue;
    }
    // Back and Close can go round in a ring (a sheet opened from the sheet's own Open: Close goes to Load, whose
    // Back goes to the sheet again), so from the fourth attempt the ☰ menu's Main menu is used, as a player would.
    if (attempt >= 3 && findTarget(snapshot, '☰ Menu')) {
      try {
        clickByName('☰ Menu');
        sleepMs(300);
        clickByName('Main menu', 0);
      } catch {
        // fall through to the next attempt regardless
      }
      sleepMs(300);
      ({ snapshot } = latestSnapshot({ requireFresh: true, timeoutMs: 2000 }));
      continue;
    }
    const clickName = RESET_CLICK_NAMES.find((name) => findTarget(snapshot, name));
    if (!clickName) {
      // Nothing we recognize to click and no dialog reported — try Escape
      // once anyway (covers a dialog the probe hasn't caught up to yet)
      // then re-check before giving up this attempt. Same best-effort
      // posture as the dialog branch above: a failed Escape falls through
      // rather than aborting the row.
      try {
        pressKey('Escape');
      } catch {
        // fall through to the next attempt regardless
      }
      sleepMs(220);
      ({ snapshot } = latestSnapshot());
      continue;
    }
    // `clickByName` (the command-channel path), not a raw `driver.click(x,
    // y)` off the probe's own rect: the row that just ran can leave the
    // sheet scrolled (e.g. sheet-action-add-armor-gear-picker's own Gear
    // tab), so a recognized close target's rect can report a negative
    // window-relative y -- off the top of the visible viewport. A direct
    // pixel click at that coordinate lands nowhere (or on whatever else is
    // actually there), so the target is never really clicked and every
    // subsequent attempt re-finds the same still-present target -- observed
    // directly as this exact loop exhausting all 6 attempts on
    // sheet-action-add-armor-gear-picker's own reset, with the probe
    // reporting the recognized '✕' target the whole time.
    // `clickByNameChannel` has the webview itself find the element by name
    // and scroll it into view before calling `el.click()` (see its own
    // comment), which is immune to this. Same best-effort posture as every
    // other branch in this loop: a failed click falls through to the next
    // attempt rather than aborting the row.
    try {
      clickByName(clickName);
    } catch {
      // fall through to the next attempt regardless
    }
    sleepMs(300);
    ({ snapshot } = latestSnapshot({ requireFresh: true, timeoutMs: 2000 }));
  }
  return isOnLanding(snapshot);
}

// ------------------------------------------------------------- assertions
// This webview's input-to-paint latency under Xvfb/software rendering has
// been measured directly to vary wildly -- anywhere from well under a
// second up to 60+ seconds for the SAME click on the SAME element in
// different sessions, with no observed correlation to system load (CPU/RAM
// were idle-normal throughout). 12s is a practical compromise: generous
// enough to absorb most of the variance seen without making a full spec
// walk impractically slow; a row that still needs longer than this is
// flagged RED and the cause (harness timeout vs. real app defect) should be
// re-checked by hand rather than assumed either way.
//
// **Finding the marker is not the same as the screen being settled.** A
// screen whose marker is a static heading present from the very first paint
// (e.g. CreateCharacterForm's "Create a character", rendered by the parent
// page regardless of the form's own load state) used to make this function
// return within one poll interval of the triggering click -- long before any
// of that screen's OWN async content (a race roster, a class-catalog
// preview, an alternate-traits menu, all independently `useEffect`-fetched)
// had a chance to resolve. `assertRow`'s blanket 'Loading' forbid check then
// fired against a screen the row's own wait budget never actually spent any
// time waiting out -- observed directly: create-character-render read
// "'Loading' still present after the row's wait budget" while its own
// underlying fetch (`list_race_creation_roster`) in fact completed in well
// under a second once actually waited for (see the SD-36 UI-smoke DOM
// command channel cycle's own measurements). This function now keeps
// polling, within the SAME budget, until the marker is present AND no
// 'Loading' placeholder remains -- so the budget is genuinely spent waiting
// out real async content, not returned unused the moment a static marker
// happens to be there from the start.
//
// **A `selectsNonEmpty` select can race the exact same way, with no
// 'Loading' text to catch it.** Reproduced directly (2026-09-18,
// sheet-action-trait-add): TraitsSection's own heading ('TRAITS', a static
// label rendered regardless of load state) satisfies `marker` on the very
// first poll, but its 'Trait to add' `<select>` only exists once
// `loadCharacterTraits()`'s own async fetch resolves AND renders no
// 'Loading' placeholder of its own while pending -- so the OLD marker+
// Loading-only wait returned before that fetch had a chance to settle,
// and assertRow's separate, non-polling `selectsNonEmpty` check then read
// a snapshot taken before the select ever mounted. Generalized rather than
// special-cased to this one row (the same race is latent for ANY row
// declaring `selectsNonEmpty` against an independently-fetched select):
// this function now also polls, within the SAME budget, until every select
// the row lists in `selectsNonEmpty` is present. It deliberately does NOT
// also require a positive `optionCount` here -- a select that mounts with
// zero options and stays that way is a real defect assertRow's own
// zero-options check must still catch, not something to wait out.
function waitForRowSettled(row, timeoutMs = 12000) {
  const deadline = Date.now() + timeoutMs;
  const requiredSelects = row.selectsNonEmpty ?? [];
  for (;;) {
    const { snapshot } = latestSnapshot({ requireFresh: false, timeoutMs: 500 });
    const settled =
      screenContains(snapshot, row.marker) &&
      !screenContains(snapshot, 'Loading') &&
      requiredSelects.every((name) => findSelect(snapshot, name));
    if (settled) {
      return snapshot;
    }
    if (Date.now() >= deadline) {
      return snapshot;
    }
    sleepMs(300);
  }
}

function assertRow(row, snapshot) {
  const problems = [];
  if (!screenContains(snapshot, row.marker)) {
    problems.push(`marker not found on screen: '${row.marker}'`);
    return problems; // wrong screen entirely — no point checking further.
  }
  for (const needle of row.expect ?? []) {
    if (!screenContains(snapshot, needle)) {
      problems.push(`expected string missing: '${needle}'`);
    }
  }
  // allowGlobalForbid opts a row OUT of specific GLOBAL_FORBID entries whose
  // wording is a false positive on that one screen's own legitimate copy
  // (e.g. the Bug Report tab's own description text uses the word
  // "failure" to explain what the form is FOR, not to report one) — it
  // never touches the row's own `forbid` list, only which global entries
  // apply to this row.
  const allowed = new Set(row.allowGlobalForbid ?? []);
  const forbidList = [...GLOBAL_FORBID.filter((needle) => !allowed.has(needle)), ...(row.forbid ?? [])];
  for (const needle of forbidList) {
    if (screenContains(snapshot, needle)) {
      problems.push(`forbidden string present: '${needle}'`);
    }
  }
  if (screenContains(snapshot, 'Loading')) {
    problems.push(`'Loading' still present after the row's wait budget`);
  }
  // `fullyVisible` / `noScroll`: the probe's boxes and scroll state (lib/probe.mjs layoutProblems).
  problems.push(...layoutProblems(snapshot, row));
  // `headingExact`: one rendered h1-h3 must read exactly this text (trimmed textContent, from the
  // probe's `headings`), so a stray prefix or suffix fails where a substring marker would pass.
  if (row.headingExact !== undefined && !(snapshot?.headings ?? []).includes(row.headingExact)) {
    problems.push(`no heading reads exactly '${row.headingExact}' (headings: ${JSON.stringify(snapshot?.headings ?? [])})`);
  }
  // `noHeadingMarkers`: no h1-h3 may carry stylesheet-drawn ::before text (the probe's
  // `headingMarkers`), which `headingExact` and `forbid` cannot see.
  if (row.noHeadingMarkers === true && (snapshot?.headingMarkers ?? []).length > 0) {
    problems.push(`heading ::before text drawn: ${JSON.stringify(snapshot.headingMarkers)}`);
  }
  // `targetMinWidth`: {name: px} -- the named control renders at least this wide (the probe's rect).
  for (const [name, minWidth] of Object.entries(row.targetMinWidth ?? {})) {
    const target = findTarget(snapshot, name);
    if (!target) {
      problems.push(`target not found for targetMinWidth: '${name}'`);
    } else if (target.rect.w < minWidth) {
      problems.push(`'${name}' is ${target.rect.w}px wide, under ${minWidth}px`);
    }
  }
  for (const selectName of row.selectsNonEmpty ?? []) {
    const select = findSelect(snapshot, selectName);
    if (!select) {
      problems.push(`select not found: '${selectName}'`);
    } else if (select.optionCount <= 0) {
      problems.push(`select '${selectName}' has zero options`);
    }
  }
  return problems;
}

// ----------------------------------------------------------------- run row
function slugFor(row) {
  return row.id;
}

function runRow(row, spec, outDir) {
  const slug = slugFor(row);
  const shotPath = join(outDir, `${slug}.png`);

  if (row.manual) {
    return { id: row.id, status: 'manual', screenshot: null, rendered_excerpt: null, reason: row.manual };
  }

  // A row reading the PCGen oracle's samples skips loudly (never red, never silently) without it.
  const namesOracle = [row, ...(row.setup ?? []).map((id) => spec.byId.get(id))].some((r) => JSON.stringify(r ?? {}).includes('{PCGEN_REPO_DIR}'));
  const oracleSkip = namesOracle ? oracleSkipReason(PCGEN_REPO_DIR, PCGEN_ORACLE_SHA) : null;
  if (oracleSkip) {
    console.warn(`${row.id}: ${oracleSkip}`);
    return { id: row.id, status: 'manual', screenshot: null, rendered_excerpt: null, reason: oracleSkip };
  }

  // A row naming an operator sample skips loudly without the folder, as an oracle row does without PCGen.
  if (!SAMPLES && [row, ...(row.setup ?? []).map((id) => spec.byId.get(id))].some((r) => /\{SAMPLE_\d+/.test(JSON.stringify(r ?? {})))) {
    const reason = `SKIPPED: ${SAMPLE_DIR_VAR} is not set (the operator's samples stay on this host)`;
    console.warn(`${row.id}: ${reason}`);
    return { id: row.id, status: 'manual', screenshot: null, rendered_excerpt: null, reason };
  }

  const landed = resetToLanding();
  if (!landed) {
    // What the reset was stuck on: the screen, its dialogs and the click targets it could see.
    const stuck = latestSnapshot({ requireFresh: false, timeoutMs: 2000 }).snapshot;
    const stuckPath = join(outDir, `${slug}.BLOCKED.png`);
    driver.screenshot(stuckPath);
    writeFileSync(
      join(outDir, `${slug}.blocked.txt`),
      `dialogs: ${JSON.stringify(stuck?.dialogs ?? [])}\ntargets: ${JSON.stringify((stuck?.targets ?? []).map((t) => t.name))}\n\n${stuck?.bodyText ?? ''}`,
    );
    return {
      id: row.id,
      status: 'blocked',
      screenshot: existsSync(stuckPath) ? stuckPath : null,
      rendered_excerpt: null,
      reason: 'could not reach the landing screen within 6 reset attempts',
    };
  }

  try {
    for (const setupId of row.setup ?? []) {
      const setupRow = spec.byId.get(setupId);
      if (!setupRow) {
        return {
          id: row.id,
          status: 'blocked',
          screenshot: null,
          rendered_excerpt: null,
          reason: `setup row not found: '${setupId}'`,
        };
      }
      runSteps(setupRow.steps ?? [], `setup ${setupId}`);
      // A setup row that declares settleMs waits it out here too: after an app relaunch the first Create visit loads again.
      if (setupRow.settleMs) waitForRowSettled(setupRow, setupRow.settleMs);
    }
    runSteps(row.steps ?? []);
    if (row.limited) judgeRowLimit(row, spec.limit);
  } catch (cause) {
    if (cause instanceof TargetNotFoundError) {
      const stalled = latestSnapshot().snapshot;
      const failedPath = join(outDir, `${slug}.FAILED.png`);
      driver.screenshot(failedPath);
      writeFileSync(join(outDir, `${slug}.txt`), stalled?.bodyText ?? '');
      return {
        id: row.id,
        status: 'red',
        screenshot: existsSync(failedPath) ? failedPath : null,
        rendered_excerpt: (stalled?.bodyText ?? '').slice(0, 400),
        reason: `${cause.message} at ${currentStepInfo}`,
      };
    }
    throw cause;
  }

  const snapshot = waitForRowSettled(row, row.settleMs);
  const problems = assertRow(row, snapshot);
  const renderedExcerpt = (snapshot?.bodyText ?? '').slice(0, 400);

  driver.screenshot(shotPath);
  // The whole screen text beside the screenshot: a red row's expect strings are re-pinned from it.
  writeFileSync(join(outDir, `${slug}.txt`), snapshot?.bodyText ?? '');
  writeFileSync(join(outDir, `${slug}.testids.txt`), (snapshot?.boxes ?? []).map((b) => b.id).join('\n'));

  if (problems.length > 0) {
    const failedPath = join(outDir, `${slug}.FAILED.png`);
    if (existsSync(shotPath)) {
      renameSync(shotPath, failedPath);
    }
    return { id: row.id, status: 'red', screenshot: failedPath, rendered_excerpt: renderedExcerpt, reason: problems.join('; ') };
  }

  return { id: row.id, status: 'green', screenshot: shotPath, rendered_excerpt: renderedExcerpt, reason: null };
}

// --------------------------------------------------------------------- main
function main() {
  const args = parseArgs(process.argv.slice(2));
  if (args.spec) {
    SPEC_PATH = resolve(HERE, args.spec);
  }

  const agent = process.env.RUN_DESKTOP_AGENT;
  if (!agent || agent === 'default') {
    console.error("run.mjs: RUN_DESKTOP_AGENT must be exported to a per-run unique value (not unset, not 'default').");
    console.error('          Two agents sharing "default" share a display and kill each other\'s apps (see SKILL.md).');
    process.exitCode = 2;
    return;
  }

  probePath = `/tmp/run-desktop-driver-${agent}.ui-probe.json`;
  process.env.CODEX_UI_PROBE_FILE = probePath;
  cmdPath = `/tmp/run-desktop-driver-${agent}.ui-probe-cmd.json`;
  process.env.CODEX_UI_PROBE_CMD_FILE = cmdPath;
  USE_XDOTOOL = args.xdotool;

  // Why: the default debug build is so slow the Abilities sub-tabs hang on "Loading" (E3.4, E7.1 incident);
  // opt-level 2 without debuginfo passes. Set here so every launch and the pcg_import build use one profile.
  process.env.CARGO_PROFILE_DEV_OPT_LEVEL = '2';
  process.env.CARGO_PROFILE_DEV_DEBUG = '0';

  const outDir = resolve(args.out ?? join(driver.APP_ROOT, 'scripts', 'ui-smoke', '.out', agent));
  mkdirSync(outDir, { recursive: true });

  const spec = loadSpec();
  const selected = selectRows(spec, args);
  if (selected.some((row) => row.sidecar)) {
    buildSidecar();
  }

  // Denominator discipline: `results` always holds exactly one entry per
  // SELECTED row, from this very first write, before any row has actually
  // executed. A run killed mid-way (e.g. a shell call hitting its own
  // timeout) leaves behind a results.json whose row count still matches the
  // run's own denominator -- the unexecuted rows show up as explicit
  // `not-run` entries, never as a shorter array that a reader could mistake
  // for a complete run (see spec.json's own top-level $comment and
  // lib/resultsSkeleton.mjs's header for the cycle-2 incident this exists
  // to prevent). `rows` is the subset actually executed this invocation --
  // under `--resume` that is fewer than `selected` (green/manual rows from
  // a previous results.json at this --out are preserved, not re-run; see
  // buildResumeState).
  let results;
  let rows;
  if (args.resume) {
    const previous = readResultsFile(outDir);
    ({ results, toRun: rows } = buildResumeState(selected, previous));
    console.log(
      `--resume: ${selected.length - rows.length}/${selected.length} rows already green/manual in ` +
        `${join(outDir, 'results.json')}, re-running ${rows.length}.`,
    );
  } else {
    results = buildSkeleton(selected);
    rows = selected;
  }
  writeResults(outDir, results);

  // ------------------------------------- isolated app-data root (SD-36 F6d)
  // THE GUARD: resolve the store the app will use and refuse to run a single
  // row against the operator's real one.
  const realAppDataDir = appDataDirFor(process.env);
  let dataRoot = null; // created -- and removed at exit -- by THIS run only
  let childEnv = process.env;
  const alreadyAlive = driver.isAlive();
  if (alreadyAlive) {
    // Reusing a live app (--keep from an earlier run): its store is whatever
    // IT was launched with, read from its own environment.
    const liveEnv = readProcessEnv(driver.appPids()[0]);
    isolatedAppDataDir = liveEnv ? appDataDirFor(liveEnv) : null;
  } else {
    dataRoot = createIsolatedDataRoot({ label: agent });
    isolatedAppDataDir = appDataDirFor(isolatedXdg(dataRoot));
    childEnv = launchEnv(process.env, dataRoot);
  }
  try {
    assertIsolated(isolatedAppDataDir, realAppDataDir);
  } catch (cause) {
    console.error(`run.mjs: ${cause instanceof Error ? cause.message : String(cause)}`);
    if (alreadyAlive) {
      console.error(`          the live app for agent '${agent}' was not launched with an isolated root -- stop it (driver.sh stop) and re-run.`);
    }
    if (dataRoot) removeDataRoot(dataRoot, { realAppDataDir });
    process.exitCode = 2;
    return;
  }
  console.log(`App data root: ${isolatedAppDataDir} (isolated; the real store ${realAppDataDir} is never opened)`);
  if (selected.some((row) => row.examplePack)) {
    buildExamplePack(dirname(isolatedAppDataDir));
  }
  // R5 (SD-37): the real store's entry count + sha256 before the app launches, compared after the
  // last row. Written to <out>/real_store.json; a difference fails the run.
  const realStoreBefore = fingerprintStore(realAppDataDir);
  console.log(`Real store before: ${realStoreBefore.entries} entries, sha256 ${realStoreBefore.sha256}`);
  process.on('exit', () => {
    if (!dataRoot) {
      return;
    }
    const held = characterIds(isolatedAppDataDir);
    if (args.keepData) {
      console.log(`App data root kept (--keep-data): ${dataRoot} -- characters: ${held.join(', ') || '(none)'}`);
      return;
    }
    if (driver.isAlive()) {
      console.log(`App data root kept: the app is still running on it (--keep): ${dataRoot}`);
      return;
    }
    removeDataRoot(dataRoot, { realAppDataDir });
    console.log(`Removed isolated app-data root ${dataRoot} (it held ${held.length} character(s) at the end: ${held.join(', ') || 'none'}).`);
  });

  if (!alreadyAlive) {
    // A probe file from a PREVIOUS session (this agent's earlier launch, a
    // manual test edit, anything) can still be sitting at `probePath` —
    // driver.sh's `stop` kills processes, it does not clean up this file.
    // Capture its `ts` (0 if none) as a floor so the post-launch wait below
    // requires a snapshot strictly newer than whatever was already there,
    // rather than accepting stale leftover content as proof the NEW process
    // is ready. Without this, `sinceTs=0` is satisfied instantly by the old
    // file, rows start clicking real (but stale) coordinates against a
    // webview that has not painted its first real frame yet, and the
    // failure mode is a broad, confusing cascade of "could not reach the
    // landing screen" / "target not found" across nearly every row — not a
    // clean, attributable error. Observed directly: this exact cascade,
    // traced back to a leftover probe file from the prior negative-proof
    // run this same cycle.
    const staleTs = readProbeFile(probePath)?.ts ?? 0;

    console.log(`Launching app for agent '${agent}'...`);
    const launchResult = driver.launch(childEnv);
    if (launchResult.status !== 0) {
      console.error('run.mjs: driver.sh launch failed:');
      console.error(launchResult.stderr || launchResult.stdout);
      process.exitCode = 1;
      return;
    }
    // Wait for the very first FRESH probe report (strictly newer than any
    // stale leftover — see above) — proof the DEV-only installUiProbe()
    // hook is wired up and the React app has painted at least once, not
    // just that the OS window exists. driver.sh's own window-wait only
    // proves the OS-level window was mapped; on a cold run that lands well
    // before Vite has finished cold-transforming this app's
    // (corpus-data-heavy) module graph for the browser, so the first real
    // paint can trail the window by a good while longer than a warm run's
    // near-instant one. Measured once on this box: ~61s after the window
    // appeared, on the very first launch of a session. Default here is
    // deliberately generous; override with RUN_DESKTOP_FIRST_PROBE_TIMEOUT_MS
    // if a slower box needs more.
    // The starter seeding runs in the app's setup, before its event loop (main.rs), so on a fresh data root the
    // window stays black until it is done: 363 s on a 24-core box at load average 45-52 (2026-12-14, CODEX-73),
    // where 180 s gave "no UI probe report". FIRST_PROBE_DEFAULT_MS covers that.
    const firstProbeTimeoutMs = Number(process.env.RUN_DESKTOP_FIRST_PROBE_TIMEOUT_MS) || FIRST_PROBE_DEFAULT_MS;
    const { snapshot } = pollForFreshProbe(probePath, staleTs, firstProbeTimeoutMs, 250);
    if (!snapshot) {
      console.error(
        `run.mjs: app launched but no UI probe report arrived within ${firstProbeTimeoutMs}ms at ${probePath}. ` +
          `Either main.tsx's installUiProbe() call, ui_probe.rs's registration in generate_handler!, ` +
          `or CODEX_UI_PROBE_FILE propagation into the tauri dev child process is broken -- or the box is so loaded ` +
          `that the starter seeding in the app's setup outlasts the wait (a black window; check the load average, ` +
          `raise RUN_DESKTOP_FIRST_PROBE_TIMEOUT_MS).`,
      );
      driver.diagnose();
      if (!args.keep) driver.stop();
      process.exitCode = 1;
      return;
    }
    lastSeenTs = snapshot.ts ?? 0;
    const isolationProblem = liveIsolationProblem();
    if (isolationProblem) {
      console.error(`run.mjs: isolation check failed -- ${isolationProblem}. Stopping the app; no row runs.`);
      driver.stop();
      process.exitCode = 2;
      return;
    }
    // A probe report proves React has painted, but not that WebKitGTK's
    // input pipeline is accepting synthetic (xdotool) events yet — observed
    // directly: the very first click issued immediately after this point
    // (e.g. the first row's own click step) can silently miss on a cold
    // launch even though the exact same click succeeds a moment later once
    // the app is "warm" (findTarget/coords were correct both times; only
    // the click's effect was missing). A short settle delay here costs
    // nothing on every row after the first but avoids a first-row false RED
    // on a fresh launch.
    sleepMs(1500);
  } else {
    console.log(`Reusing live app for agent '${agent}'.`);
    const existing = readProbeFile(probePath);
    lastSeenTs = existing?.ts ?? 0;
  }

  // Runs one row and always returns a definite result object (never lets an
  // uncaught exception propagate) -- shared by the main loop and the
  // auto-relaunch retry below so both go through identical error handling.
  //
  // Every executed row also cleans up after itself, whatever its outcome:
  // any character id that appeared under the isolated store while the row
  // ran is deleted through the app's own delete_character command once the
  // app is back on the landing screen (never under an open sheet, whose
  // autosave could write the directory back). The outcome -- created,
  // deleted, leftover -- is recorded on the row's results.json entry along
  // with the app-data root it ran against.
  function executeRow(row) {
    const before = characterIds(isolatedAppDataDir);
    currentRowId = row.id;
    rowTimings = [];
    let result;
    try {
      result = runRow(row, spec, outDir);
    } catch (cause) {
      result = {
        id: row.id,
        status: 'red',
        screenshot: null,
        rendered_excerpt: null,
        reason: `runner exception: ${cause instanceof Error ? cause.message : String(cause)}`,
      };
    }
    try {
      restoreWindowSize();
    } catch (cause) {
      console.warn(`${row.id}: could not restore the window size: ${cause instanceof Error ? cause.message : String(cause)}`);
    }
    let cleanup;
    try {
      if (characterIds(isolatedAppDataDir).some((id) => !before.includes(id))) {
        resetToLanding();
      }
      cleanup = cleanupCreatedCharacters({
        before,
        listIds: () => characterIds(isolatedAppDataDir),
        deleteById: deleteCharacterById,
      });
    } catch (cause) {
      cleanup = { created: [], deleted: [], leftover: [], errors: { runner: cause instanceof Error ? cause.message : String(cause) } };
    }
    if (cleanup.leftover.length > 0) {
      console.warn(`WARN  ${row.id}: cleanup left ${cleanup.leftover.join(', ')} in ${isolatedAppDataDir} (${JSON.stringify(cleanup.errors)})`);
    }
    return { ...result, ...(rowTimings.length > 0 ? { timings: rowTimings } : {}), app_data_root: isolatedAppDataDir, cleanup };
  }

  // Auto-recover: a "command-channel stall" is a row that never actually
  // got a real answer out of the webview -- a click/type/key/select whose
  // own long retry budget (CLICK_TARGET_WAIT_MS, see its own comment) still
  // ran out, or resetToLanding() itself never reaching a recognizable
  // screen -- as opposed to a row that ran cleanly but asserted false (a
  // genuine marker/expect/forbid mismatch). Two of these BACK TO BACK is
  // the signature of the whole webview/IPC pipeline being wedged (this
  // file's own CLICK_TARGET_WAIT_MS comment documents a single such stall
  // measured at 80+ seconds; a wedge outlasting even that budget twice in a
  // row is a process-level problem a fresh launch actually fixes, not
  // something more waiting inside the same process recovers from).
  function looksLikeChannelStall(result) {
    if (result.status === 'blocked') {
      return true;
    }
    if (result.status !== 'red' || !result.reason) {
      return false;
    }
    return /target not found|no probe report acknowledged|(type|key|select) command failed/i.test(result.reason);
  }

  const MAX_AUTO_RELAUNCHES = 3;
  let consecutiveStalls = 0;
  let autoRelaunches = 0;

  // Why a relaunch after a save: once a PDF is saved the app's main thread sits at ~100% CPU (retro incident
  // save-pdf-main-thread-spin, root cause not found), so the next rows' commands go unacknowledged for minutes. A
  // fresh process on the same isolated data root is what a user gets by reopening the app; no row is skipped.
  function relaunchAfterSave(afterId) {
    console.log(`run.mjs: '${afterId}' saved a file; relaunching the app (main thread spins after a save).`);
    driver.stop();
    const staleTs = readProbeFile(probePath)?.ts ?? 0;
    const launchResult = driver.launch(childEnv);
    const firstProbeTimeoutMs = Number(process.env.RUN_DESKTOP_FIRST_PROBE_TIMEOUT_MS) || FIRST_PROBE_DEFAULT_MS;
    const { snapshot } = launchResult.status === 0 ? pollForFreshProbe(probePath, staleTs, firstProbeTimeoutMs, 250) : {};
    const problem = snapshot ? liveIsolationProblem() : 'the app did not relaunch with a fresh probe report';
    if (problem) {
      console.error(`run.mjs: relaunch after save failed -- ${problem}. Stopping.`);
      driver.stop();
      process.exitCode = 2;
      return false;
    }
    lastSeenTs = snapshot.ts ?? 0;
    sleepMs(1500); // same cold-launch settle as the initial launch.
    return true;
  }

  for (const row of rows) {
    savedAFile = false;
    let result = executeRow(row);

    if (looksLikeChannelStall(result)) {
      consecutiveStalls += 1;
    } else {
      consecutiveStalls = 0;
    }

    if (consecutiveStalls >= 2 && autoRelaunches < MAX_AUTO_RELAUNCHES) {
      autoRelaunches += 1;
      console.log(
        `run.mjs: 2 consecutive rows stalled on the command channel -- relaunching the app ` +
          `(auto-relaunch ${autoRelaunches}/${MAX_AUTO_RELAUNCHES}) and retrying '${row.id}'.`,
      );
      driver.stop();
      const staleTs = readProbeFile(probePath)?.ts ?? 0;
      const launchResult = driver.launch(childEnv);
      if (launchResult.status === 0) {
        const firstProbeTimeoutMs = Number(process.env.RUN_DESKTOP_FIRST_PROBE_TIMEOUT_MS) || FIRST_PROBE_DEFAULT_MS;
        const { snapshot } = pollForFreshProbe(probePath, staleTs, firstProbeTimeoutMs, 250);
        const relaunchIsolationProblem = snapshot ? liveIsolationProblem() : null;
        if (relaunchIsolationProblem) {
          console.error(`run.mjs: relaunch isolation check failed -- ${relaunchIsolationProblem}. Stopping.`);
          driver.stop();
          process.exitCode = 2;
          return;
        }
        if (snapshot) {
          lastSeenTs = snapshot.ts ?? 0;
          sleepMs(1500); // same cold-launch settle as the initial launch above.
          const retryResult = executeRow(row);
          if (retryResult.status === 'green') {
            // "log 'auto-relaunch' in that row's reason if it then passes".
            retryResult.reason = 'auto-relaunch';
            consecutiveStalls = 0;
          } else if (!looksLikeChannelStall(retryResult)) {
            // Recovered enough to get a real (non-stall) answer, even if
            // that answer was a genuine red assertion failure -- the
            // channel itself is no longer wedged.
            consecutiveStalls = 0;
          } else {
            // Still stalling even after a fresh process -- keep the streak
            // alive (at 1, not 2) so two MORE consecutive stalls earns
            // another relaunch, up to the cap, rather than relaunching on
            // every single row from here on.
            consecutiveStalls = 1;
          }
          result = retryResult;
        } else {
          console.error(`run.mjs: auto-relaunch ${autoRelaunches} produced no fresh probe report -- continuing without retrying '${row.id}'.`);
        }
      } else {
        console.error(`run.mjs: auto-relaunch ${autoRelaunches}'s driver.sh launch failed -- continuing without retrying '${row.id}'.`);
      }
    }

    results = applyResult(results, result);

    const marker = { green: 'PASS', red: 'FAIL', blocked: 'BLOCKED', manual: 'MANUAL', 'not-run': 'SKIP' }[result.status];
    console.log(`${marker}  ${result.id}${result.reason ? `  -- ${result.reason}` : ''}`);

    writeResults(outDir, results);

    if (savedAFile && row !== rows[rows.length - 1] && !relaunchAfterSave(row.id)) {
      return;
    }
  }

  // Fallback clipboard extraction is only reachable when the probe file
  // never appeared at all for the whole run (checked once, not per-row,
  // since a per-row probe failure already surfaces as a specific assertion
  // failure above, which is more actionable than a raw clipboard dump).
  if (lastSeenTs === 0) {
    console.warn('run.mjs: the probe file never populated during this run — falling back to clipboard extraction for one diagnostic read.');
    const text = extractScreenText();
    if (text) {
      console.warn('--- fallback clipboard extraction (first 400 chars) ---');
      console.warn(text.slice(0, 400));
    }
  }

  const realStoreAfter = fingerprintStore(realAppDataDir);
  const realStoreUntouched = realStoreAfter.entries === realStoreBefore.entries && realStoreAfter.sha256 === realStoreBefore.sha256;
  writeFileSync(
    join(outDir, 'real_store.json'),
    `${JSON.stringify({ real_app_data_dir: realAppDataDir, before: realStoreBefore, after: realStoreAfter, untouched: realStoreUntouched }, null, 2)}\n`,
  );
  console.log(`Real store after:  ${realStoreAfter.entries} entries, sha256 ${realStoreAfter.sha256} -- ${realStoreUntouched ? 'UNTOUCHED (count and sha256 equal)' : 'CHANGED'}`);

  console.log('');
  console.log(summaryLine(results));
  {
    const executed = results.filter((entry) => entry.cleanup);
    const created = executed.reduce((n, entry) => n + entry.cleanup.created.length, 0);
    const deleted = executed.reduce((n, entry) => n + entry.cleanup.deleted.length, 0);
    const leftover = executed.reduce((n, entry) => n + entry.cleanup.leftover.length, 0);
    console.log(
      `Cleanup: ${created} character(s) created across ${executed.length} row(s) with a cleanup record, ${deleted} deleted, ` +
        `${leftover} leftover; store ${isolatedAppDataDir} now holds: ${characterIds(isolatedAppDataDir).join(', ') || '(none)'}`,
    );
  }
  console.log(`Evidence: ${outDir}`);

  if (!args.keep) {
    driver.stop();
  }

  const anyNotRun = hasNotRun(results);
  const anyRed = results.some((r) => r.status === 'red');
  const anyBlocked = results.some((r) => r.status === 'blocked');
  process.exitCode = anyRed || anyBlocked || anyNotRun || !realStoreUntouched ? 1 : 0;
}

main();
