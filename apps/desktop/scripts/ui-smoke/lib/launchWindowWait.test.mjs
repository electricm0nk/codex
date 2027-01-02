// Self-executing test for driver.sh's launch wait. Run directly:
// `node launchWindowWait.test.mjs` (exits non-zero on the first failed assertion).
//
// Why this exists: the UI smoke launch ended with "App process exited before a
// window titled 'Codex' appeared" while the driver's own next lines said the app
// was alive (retro key ui-smoke-cold-build-launch-timeout, 3 firings). The
// mechanism: driver.sh runs under `set -o pipefail` and asked
// `tr < /proc/<pid>/environ | grep -q DISPLAY=...`; grep -q exits on its first
// match, and when tr still has bytes to write it dies of SIGPIPE, so the
// pipeline reads as "no match" and a live app looks gone for one sample. One
// missed sample in the window wait was fatal. Rare for a short environment,
// certain for one longer than a pipe's buffer — so the stand-in app below
// carries one, which makes the old miss happen on every sample.
//
// The stand-in replaces `npx tauri dev` (a script named npx first on PATH): it
// starts a dev-server stand-in and app stand-ins whose executable name is the
// real binary's. A first one with a short environment lets the old readiness
// poll find it; a second one with a long environment opens an X window under its
// start title before the first leaves, so an app is alive the whole time; the
// window is given the app title late. (Two processes rather than one exec: a
// process in the middle of an exec refuses reads of its environ, which would be
// a miss of the stand-in's own making.)
//
// Needs Xvfb, xdotool and xmessage; a host without them skips loudly.
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { DRIVER_SH } from './driver.mjs';

const missing = ['Xvfb', 'xdotool', 'xmessage'].filter(
  (tool) => spawnSync('sh', ['-c', `command -v ${tool}`]).status !== 0,
);
if (missing.length > 0) {
  console.log(`SKIPPED: launchWindowWait.test.mjs needs ${missing.join(', ')}, not on this host`);
  process.exit(0);
}

const scratch = mkdtempSync(join(tmpdir(), 'launchWindowWait-test-'));

function driver(args, env) {
  const result = spawnSync(DRIVER_SH, args, { encoding: 'utf8', env, timeout: 120_000 });
  return { status: result.status, out: `${result.stdout ?? ''}${result.stderr ?? ''}` };
}

function alive(pid) {
  try {
    const state = readFileSync(`/proc/${pid}/stat`, 'utf8').split(' ')[2];
    return state !== 'Z';
  } catch {
    return false;
  }
}

// A codex process of somebody else, like a cargo test binary of this repo: its name and command line
// match the driver's search, and its environment cannot be read. An executable without read permission
// gives the last part every time; a cargo test that ends between two reads gives it now and then.
// The driver once printed the shell's own error for it, which this test read as an app process.
function startUnreadableCodexProcess() {
  const dir = join(scratch, 'target', 'debug');
  mkdirSync(dir, { recursive: true });
  const bin = join(dir, 'codex-other');
  copyFileSync(spawnSync('sh', ['-c', 'command -v sleep'], { encoding: 'utf8' }).stdout.trim(), bin);
  chmodSync(bin, 0o111);
  return spawn(bin, ['600'], { stdio: 'ignore' });
}

// `#!/bin/bash`, not `#!/usr/bin/env bash`: env execs bash and the process name becomes `bash`.
function writeScript(path, body) {
  writeFileSync(path, `#!/bin/bash\n${body}`);
  chmodSync(path, 0o755);
}

// One stand-in tree under `dir`; `renameAfter` null = the window never gets the app title.
function standIn(dir, renameAfter) {
  const bin = join(dir, 'bin');
  const first = join(dir, 'first');
  const second = join(dir, 'second');
  const appRoot = join(dir, 'app');
  for (const d of [bin, first, second, appRoot]) mkdirSync(d, { recursive: true });
  writeFileSync(join(appRoot, 'package.json'), '{}\n');
  // Same executable name as the real binary, so the driver's own match applies.
  symlinkSync(spawnSync('sh', ['-c', 'command -v xmessage'], { encoding: 'utf8' }).stdout.trim(), join(second, 'codex-desktop'));
  const pad = 'x'.repeat(100_000);
  writeScript(join(first, 'codex-desktop'), 'sleep 4\n');
  const rename =
    renameAfter === null
      ? ''
      : `for _ in $(seq 1 200); do w=$(xdotool search --name '^codex-desktop$' 2>/dev/null | head -1); [ -n "$w" ] && break; sleep 0.1; done\n` +
        `sleep ${renameAfter}\nxdotool set_window --name Codex "$w"\n`;
  writeScript(
    join(bin, 'npx'),
    `echo $$ > "${join(dir, 'npx.pid')}"\nsleep 600 &\necho $! > "${join(dir, 'devserver.pid')}"\n` +
      `"${join(first, 'codex-desktop')}" &\necho $! > "${join(dir, 'first.pid')}"\nsleep 2\n` +
      // bash exports in name order, so DISPLAY comes before the pads.
      `(export PAD_A=${pad} PAD_B=${pad}; exec "${join(second, 'codex-desktop')}" -title codex-desktop stand-in) &\n` +
      `app=$!\necho $app > "${join(dir, 'app.pid')}"\n${rename}wait $app\n`,
  );
  return { bin, appRoot };
}

function pidsOf(dir) {
  return ['npx.pid', 'devserver.pid', 'first.pid', 'app.pid']
    .filter((name) => existsSync(join(dir, name)))
    .map((name) => Number(readFileSync(join(dir, name), 'utf8').trim()));
}

const agent = `launch-wait-test-${process.pid}`;
const otherCodex = startUnreadableCodexProcess();
const startedPids = [];
try {
  // --- a live app whose window takes its title late is waited for, not declared dead ---
  {
    const dir = join(scratch, 'late-title');
    const { bin, appRoot } = standIn(dir, 4);
    const env = {
      ...process.env,
      PATH: `${bin}:${process.env.PATH}`,
      RUN_DESKTOP_AGENT: agent,
      RUN_DESKTOP_DATA_ROOT: join(dir, 'data'),
      RUN_DESKTOP_WINDOW_TIMEOUT: '40',
    };
    const launched = driver(['launch', appRoot], env);
    startedPids.push(...pidsOf(dir));
    assert.doesNotMatch(launched.out, /App process exited before a window titled/, `launch declared a live app dead:\n${launched.out}`);
    assert.equal(launched.status, 0, `launch failed:\n${launched.out}`);
    assert.match(launched.out, /Ready\. DISPLAY=/, 'launch reports the window');
    assert.doesNotMatch(launched.out, /\/proc\//, `launch printed a read error of another process:\n${launched.out}`);
    assert.match(driver(['_app_pid'], env).out, /^(\d+\n)+$/, '_app_pid prints pids only, beside an unreadable codex process');
    driver(['stop'], env);
    const left = pidsOf(dir).filter(alive);
    assert.deepEqual(left, [], `stop left launch processes alive: ${left.join(' ')}`);
  }

  // --- a launch that does fail leaves nothing it started running ---
  {
    const dir = join(scratch, 'no-title');
    const { bin, appRoot } = standIn(dir, null);
    const env = {
      ...process.env,
      PATH: `${bin}:${process.env.PATH}`,
      RUN_DESKTOP_AGENT: agent,
      RUN_DESKTOP_DATA_ROOT: join(dir, 'data'),
      RUN_DESKTOP_WINDOW_TIMEOUT: '5',
    };
    const launched = driver(['launch', appRoot], env);
    startedPids.push(...pidsOf(dir));
    assert.notEqual(launched.status, 0, 'a window that never gets the app title fails the launch');
    assert.match(launched.out, /no window titled 'Codex' appeared/, `the failure names the missing window:\n${launched.out}`);
    const left = pidsOf(dir).filter(alive);
    assert.deepEqual(left, [], `a failed launch left processes alive: ${left.join(' ')}`);
    assert.equal(driver(['_app_pid'], env).out.trim(), '', 'no app process on the display after a failed launch');
  }

  console.log('launchWindowWait.test.mjs: all assertions passed');
} finally {
  otherCodex.kill('SIGKILL');
  driver(['stop'], { ...process.env, RUN_DESKTOP_AGENT: agent });
  for (const pid of startedPids) {
    try {
      process.kill(pid, 'SIGKILL');
    } catch {
      // already gone
    }
  }
  rmSync(scratch, { recursive: true, force: true });
}
