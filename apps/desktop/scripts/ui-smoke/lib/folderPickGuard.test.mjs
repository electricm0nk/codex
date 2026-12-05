// Self-executing, DOM-free test for folderPickGuard.mjs. Run directly:
// `node folderPickGuard.test.mjs` (exits non-zero on the first failed assertion).
// After a native folder pick, the runner reads the campaign path the screen shows and fails the row
// when it is outside the run's data root, removing the folder only when this run made all of it.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { folderPickProblem, removeIfMadeSince, shownCampaignPath } from './folderPickGuard.mjs';

// --- shownCampaignPath: the first screen line that is an absolute path ----------------------------
const createForm = 'Create a campaign\nBack\nYour name\nCampaign name\nCreate the campaign folder in\n/r/data/Smoke Campaign\nChoose folder…\nCreate campaign';
assert.equal(shownCampaignPath({ bodyText: createForm }), '/r/data/Smoke Campaign', 'the create form shows <folder>/<name>');
const editScreen = 'Edit campaign\n/r/data/Smoke Campaign\nCampaign members (1)';
assert.equal(shownCampaignPath({ bodyText: editScreen }), '/r/data/Smoke Campaign', 'the edit screen shows the campaign folder');
assert.equal(shownCampaignPath({ bodyText: 'Create the campaign folder in\nNo folder chosen' }), null, 'no folder chosen: no path');
assert.equal(shownCampaignPath(null), null, 'no snapshot: no path');

// --- folderPickProblem: both paths in the reason when outside the root -----------------------------
assert.equal(folderPickProblem('/r/data/Smoke Campaign', '/r'), null, 'inside the data root: no problem');
const outside = folderPickProblem('/home/u/Map Campaign/tmp/r/data', '/r');
assert.match(outside, /\/home\/u\/Map Campaign\/tmp\/r\/data/, 'the reason names the path the app took');
assert.match(outside, /'\/r'/, "the reason names the run's data root");
assert.ok(folderPickProblem('/rr/data/X', '/r'), 'a sibling with the root as a name prefix is outside');

// --- removeIfMadeSince: only a folder whose every entry is newer than the run's start ---------------
const scratch = mkdtempSync(join(tmpdir(), 'folder-pick-guard-'));
try {
  const runStart = Date.now() - 60_000;
  const made = join(scratch, 'made');
  mkdirSync(join(made, 'Wiki'), { recursive: true });
  writeFileSync(join(made, 'Wiki', 'a.md'), 'x');
  assert.deepEqual(removeIfMadeSince(made, runStart), { removed: true, older: 0 }, 'all newer: removed');
  assert.equal(existsSync(made), false, 'the folder is gone');

  const mixed = join(scratch, 'mixed');
  mkdirSync(mixed);
  writeFileSync(join(mixed, 'old.txt'), 'x');
  writeFileSync(join(mixed, 'new.txt'), 'y');
  const old = new Date(runStart - 3_600_000);
  utimesSync(join(mixed, 'old.txt'), old, old);
  assert.deepEqual(removeIfMadeSince(mixed, runStart), { removed: false, older: 1 }, 'one older file: kept');
  assert.equal(existsSync(join(mixed, 'new.txt')), true, 'nothing in a kept folder is removed');

  assert.deepEqual(removeIfMadeSince(join(scratch, 'absent'), runStart), { removed: false, older: 0 }, 'absent: nothing to do');
} finally {
  rmSync(scratch, { recursive: true, force: true });
}

console.log('folderPickGuard.test.mjs: all assertions passed');
