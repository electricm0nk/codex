#!/usr/bin/env bash
# Driver for launching and interacting with the Codex desktop (Tauri) app
# under a headless X virtual display. Each subcommand is a short-lived
# invocation that reads/writes a small state file, so there is no
# persistent driver process to keep alive — the X server and the app
# process are the state.
#
# Usage:
#   driver.sh launch [app-root]   # start Xvfb + npx tauri dev, wait for the window
#   driver.sh screenshot <path>   # capture exactly the app window to <path> (PNG)
#   driver.sh click <x> <y>       # click at window-relative coordinates
#   driver.sh type <text>         # type text into the focused element
#   driver.sh key <keyname>       # send a key (Return, Escape, Page_Down, Tab, ...)
#   driver.sh title               # print the window's WM_NAME (titlebar text)
#   driver.sh geometry            # print the window's position/size
#   driver.sh logs                # tail the tauri dev launch log
#   driver.sh stop                # kill the app + Vite + Xvfb, clean up
#
# The app always runs against an ISOLATED app-data root (RUN_DESKTOP_DATA_ROOT,
# default /tmp/run-desktop-driver-<agent>.appdata) — never the operator's real
# character store. See "ISOLATED APP-DATA ROOT" below.

set -euo pipefail

# Multiple concurrent agents (e.g. named swarm teammates) must NOT share a
# display, state file, log file, or process-kill pattern -- doing so causes
# launches/stops to collide across agents (one agent's launch/stop killing
# another's running session, or windows/keystrokes crossing between them).
# Set RUN_DESKTOP_AGENT to a distinct identifier per concurrent agent (e.g.
# RUN_DESKTOP_AGENT=frontend) before invoking this script. Two agents with the
# SAME name still share everything; `default` is the name of an agent that
# sets none.
AGENT_ID="${RUN_DESKTOP_AGENT:-default}"

STATE_FILE="/tmp/run-desktop-driver-${AGENT_ID}.state"
WINDOW_TITLE="Codex"
APP_BIN_NAME="codex-desktop"
LOG_FILE="/tmp/run-desktop-driver-${AGENT_ID}.tauri-dev.log"
XVFB_LOG_FILE="/tmp/run-desktop-driver-${AGENT_ID}.xvfb.log"
DISPLAY_FILE="/tmp/run-desktop-driver-${AGENT_ID}.display"

# The X display is CLAIMED at launch (`Xvfb -displayfd` takes a free one) and
# recorded in the state file. It is never derived from the agent's name: that
# gave 30 slots, and two names on one slot meant the second agent drove the
# first one's app, or killed its X server. Empty = this agent has no app.
DISPLAY_NUM=""
if [ -f "$STATE_FILE" ]; then
  DISPLAY_NUM="$(sed -n 's/^DISPLAY_NUM=//p' "$STATE_FILE")"
fi

# ISOLATED APP-DATA ROOT (SD-36 F6d; operator 2026-09-27: "a lot of test
# characters littering the default database. We only want the one Ironhands
# character"). Every launch through this driver hands the app its own XDG
# roots, so nothing an agent or the ui-smoke harness creates can land in the
# operator's real store. Tauri 2's `app_data_dir()` is
# `dirs::data_dir()/<identifier>` (tauri 2.11.5 src/path/desktop.rs), and on
# Linux `dirs::data_dir()` is $XDG_DATA_HOME when absolute, else
# $HOME/.local/share (dirs 6.0.0 src/lin.rs); config/cache follow
# $XDG_CONFIG_HOME/$XDG_CACHE_HOME the same way. Measured before this existed:
# ~/.local/share/io.electricm0nk.codex/characters held 378 character dirs, 287
# of them ui-smoke litter.
#
# RUN_DESKTOP_DATA_ROOT picks the root (ui-smoke's run.mjs passes a fresh
# per-run mkdtemp dir and removes it afterwards); unset, it defaults to a
# per-agent dir under /tmp that persists between launches so a manual session
# can inspect what it wrote. Layout: <root>/data, <root>/config, <root>/cache —
# scripts/ui-smoke/lib/appDataIsolation.mjs uses the same layout and its test
# asks `_data_env` below rather than restating it. There is deliberately no
# opt-out: to look at the real store, run the app normally, not via this driver.
DATA_ROOT="${RUN_DESKTOP_DATA_ROOT:-/tmp/run-desktop-driver-${AGENT_ID}.appdata}"

# Prints the three XDG_* assignments `launch` exports, or refuses (exit 3)
# when the root is relative or its data dir is (or sits inside) the real one.
# "Real" is resolved from the CALLER's environment, exactly as the app would
# resolve it without this driver.
resolve_data_env() {
  case "$DATA_ROOT" in
    /*) ;;
    *) echo "driver.sh: RUN_DESKTOP_DATA_ROOT must be absolute, got '$DATA_ROOT'" >&2; return 3 ;;
  esac
  local real_data_home="$HOME/.local/share"
  case "${XDG_DATA_HOME:-}" in /*) real_data_home="$XDG_DATA_HOME" ;; esac
  local real iso
  real="$(realpath -m "$real_data_home")"
  iso="$(realpath -m "$DATA_ROOT/data")"
  if [ "$iso" = "$real" ] || [[ "$iso/" == "$real/"* ]]; then
    echo "driver.sh: refusing to launch against the real app-data root ($real) — RUN_DESKTOP_DATA_ROOT=$DATA_ROOT resolves onto it" >&2
    return 3
  fi
  echo "XDG_DATA_HOME=$(realpath -m "$DATA_ROOT/data")"
  echo "XDG_CONFIG_HOME=$(realpath -m "$DATA_ROOT/config")"
  echo "XDG_CACHE_HOME=$(realpath -m "$DATA_ROOT/cache")"
}

# How long to wait for WebKitGTK to create the app window after the binary
# process appears. Measured on the 4-core CI box, idle and solo: ~35s. The
# original budget was 45s, which left no headroom — and a run that put six
# concurrent agents on those 4 cores (load average 9-12) blew through it every
# time, then reported the app as crashed. Override for a slower box.
WINDOW_TIMEOUT_SECS="${RUN_DESKTOP_WINDOW_TIMEOUT:-180}"

# How long to wait for the binary to appear, NOT counting the time a build runs:
# `launch` runs `npx tauri dev`, which compiles first, for minutes on a cold
# build folder and longer on a loaded box.
LAUNCH_TIMEOUT_SECS="${RUN_DESKTOP_LAUNCH_TIMEOUT:-900}"

# The outer limit for that build, so a hung one still ends.
BUILD_TIMEOUT_SECS="${RUN_DESKTOP_BUILD_TIMEOUT:-3600}"

# True when process $1 was started by this agent's launch. Launch puts the
# agent's name in the environment of everything it starts. A pid or a display
# number alone is not proof: both are used again, so a state file left by a
# crash can name another agent's process.
#
# The braces matter: the shell opens the file itself, and `< file 2>/dev/null`
# prints its error when the process is gone or not readable.
is_ours() {
  local environ
  environ="$({ tr '\0' '\n' < "/proc/$1/environ"; } 2>/dev/null || true)"
  grep -qxF "RUN_DESKTOP_AGENT=$AGENT_ID" <<<"$environ" || return 1
  [ -z "${2:-}" ] || grep -qxF "DISPLAY=:$2" <<<"$environ"
}

# Every process that is OUR app on OUR display; nothing without a display.
#
# Two independent match sources, because neither alone is sufficient:
#   - `pgrep -x "$APP_BIN_NAME"` matches on the process's own executable name,
#     so it still finds the binary when CARGO_TARGET_DIR relocates it out of
#     `target/debug/` (which a dispatched agent with a per-agent target dir
#     always does — a path-only match silently finds nothing there);
#   - the legacy `target/debug/codex` command-line match, kept for any build
#     that lands under the old name.
#
# The DISPLAY filter is what makes this safe to act on. `pgrep -f` matches any
# command line CONTAINING the pattern, which includes the caller's own shell
# when the pattern appears in the command it is running; requiring the
# candidate's own environ to carry our DISPLAY and agent name, and its
# executable name to be a codex binary, excludes both that and every sibling
# agent's app.
#
# The environment is read whole before it is searched. `tr < environ | grep -q`
# under `pipefail` was false whenever grep matched and quit while tr still had
# bytes to write (tr dies of SIGPIPE): a live app read as gone for one sample,
# and the window wait then reported it exited (retro key
# ui-smoke-cold-build-launch-timeout; scripts/ui-smoke/lib/launchWindowWait.test.mjs).
our_app_pids() {
  local pid comm
  [ -n "$DISPLAY_NUM" ] || return 0
  {
    pgrep -x "$APP_BIN_NAME" 2>/dev/null || true
    pgrep -f "target/debug/codex" 2>/dev/null || true
  } | sort -u | while read -r pid; do
    [[ -n "$pid" && "$pid" != "$$" ]] || continue
    comm="$(cat "/proc/$pid/comm" 2>/dev/null || true)"
    case "$comm" in *codex*) ;; *) continue ;; esac
    if is_ours "$pid" "$DISPLAY_NUM"; then echo "$pid"; fi
  done
}

# Kill only codex processes whose DISPLAY env matches ours, so one agent's
# stop/cleanup can never reap another agent's running app even if both
# somehow ended up with an unscoped process-name match.
kill_our_codex_processes() {
  local pid
  for pid in $(our_app_pids); do
    kill -9 "$pid" 2>/dev/null || true
  done
}

# What the failure paths print BEFORE cleanup runs.
#
# This is the whole reason three separate agents concluded "the binary exits
# before any window appears" when the binary was fine: `cmd_launch` traps EXIT
# and calls `cmd_stop`, so a launch failure killed the app and the X server on
# the way out. Every post-mortem `pgrep` then came back empty, which reads
# exactly like a crash. Print the evidence while it still exists.
cmd_diagnose() {
  local pids window_count
  [ -n "$DISPLAY_NUM" ] || echo "no display claimed: agent '$AGENT_ID' has no launch recorded in $STATE_FILE"
  pids="$(our_app_pids | tr '\n' ' ')"
  if [ -n "${pids// /}" ]; then
    echo "app process: ALIVE on :$DISPLAY_NUM (pid(s): ${pids% })"
  else
    echo "app process: none running on :$DISPLAY_NUM"
  fi

  echo "window inventory on :$DISPLAY_NUM (looking for WM_NAME exactly '$WINDOW_TITLE'):"
  window_count=0
  local w name
  for w in $(DISPLAY=":$DISPLAY_NUM" xdotool search --name "" 2>/dev/null || true); do
    name="$(DISPLAY=":$DISPLAY_NUM" xdotool getwindowname "$w" 2>/dev/null || true)"
    echo "  window $w  WM_NAME=${name:-<unset>}"
    window_count=$((window_count + 1))
  done
  [ "$window_count" -eq 0 ] && echo "  (no windows — X server unreachable or nothing mapped yet)"

  if [ -f "$LOG_FILE" ]; then
    echo "last 40 lines of $LOG_FILE:"
    tail -n 40 "$LOG_FILE" | sed 's/^/  /'
  else
    echo "no launch log at $LOG_FILE"
  fi
}

resolve_app_root() {
  if [ -n "${1:-}" ]; then
    echo "$1"
    return
  fi
  # .claude/skills/run-desktop/driver.sh -> apps/desktop is three levels up
  local script_dir
  script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  (cd "$script_dir/../../.." && pwd)
}

cmd_launch() {
  local app_root
  app_root="$(resolve_app_root "${1:-}")"
  if [ ! -f "$app_root/package.json" ]; then
    echo "driver.sh launch: $app_root does not look like apps/desktop (no package.json)" >&2
    exit 1
  fi

  # Resolve (and guard) the isolated app-data root BEFORE anything starts.
  local data_env
  data_env="$(resolve_data_env)" || exit 3
  local xdg_data_home xdg_config_home xdg_cache_home
  xdg_data_home="$(sed -n 's/^XDG_DATA_HOME=//p' <<<"$data_env")"
  xdg_config_home="$(sed -n 's/^XDG_CONFIG_HOME=//p' <<<"$data_env")"
  xdg_cache_home="$(sed -n 's/^XDG_CACHE_HOME=//p' <<<"$data_env")"
  mkdir -p "$xdg_data_home" "$xdg_config_home" "$xdg_cache_home"

  # Idempotent: clean up any previous run first.
  cmd_stop || true

  # Ensure we don't leak Xvfb/tauri processes on launch failures or interrupts.
  trap 'cmd_stop || true' EXIT INT TERM
  echo "Starting Xvfb on a free display ..."
  rm -f "$DISPLAY_FILE"
  RUN_DESKTOP_AGENT="$AGENT_ID" Xvfb -displayfd 3 -screen 0 1920x1200x24 \
    3>"$DISPLAY_FILE" >"$XVFB_LOG_FILE" 2>&1 &
  local xvfb_pid=$!
  # Each line is written as soon as it is true: the EXIT trap's `cmd_stop`
  # reaps only what the state file names. WINDOW_ID is added once found.
  echo "XVFB_PID=$xvfb_pid" > "$STATE_FILE"
  DISPLAY_NUM=""
  # Xvfb writes the number, then a newline, when it is ready for clients;
  # `read` succeeds only on the whole line.
  for _ in $(seq 1 100); do
    read -r DISPLAY_NUM 2>/dev/null <"$DISPLAY_FILE" && break
    kill -0 "$xvfb_pid" 2>/dev/null || break
    sleep 0.3
  done
  rm -f "$DISPLAY_FILE"
  [[ "$DISPLAY_NUM" =~ ^[0-9]+$ ]] \
    || { echo "Xvfb did not come up; see $XVFB_LOG_FILE" >&2; exit 1; }
  echo "DISPLAY_NUM=$DISPLAY_NUM" >> "$STATE_FILE"
  echo "Claimed display :$DISPLAY_NUM"

  # The dev server's port follows the claimed display, so two agents never
  # share one. On a shared port `tauri dev` attaches to whichever dev server
  # answers, and one agent's window is then painted by another tree's frontend.
  # `default` keeps the project's own port.
  local dev_port=1420
  [ "$AGENT_ID" = "default" ] || dev_port=$(( 14200 + DISPLAY_NUM ))
  export CODEX_DEV_PORT="$dev_port"

  # The port must be free or `tauri dev` fails outright. We hold its display, so
  # a holder is a leftover of a launch whose X server is gone.
  local stale_port_pids
  stale_port_pids="$(lsof -ti:"$dev_port" 2>/dev/null || true)"
  [ -n "$stale_port_pids" ] && printf '%s\n' "$stale_port_pids" | xargs -r kill -9 2>/dev/null || true

  echo "Launching npx tauri dev on port $dev_port (first build can take several minutes) ..." >&2
  # `--config` merges over tauri.conf.json, so the window loads OUR vite rather
  # than whatever answers on the shared default. `CODEX_DEV_PORT` (exported
  # above) is what vite.config.ts reads for the matching listen port; both sides
  # must move together or tauri waits forever on a port nothing serves.
  echo "App data root: $DATA_ROOT (XDG_DATA_HOME=$xdg_data_home)" >&2
  # `exec env`, so the recorded pid itself carries the agent's name (is_ours).
  (cd "$app_root" && exec env RUN_DESKTOP_AGENT="$AGENT_ID" DISPLAY=":$DISPLAY_NUM" \
     XDG_DATA_HOME="$xdg_data_home" XDG_CONFIG_HOME="$xdg_config_home" XDG_CACHE_HOME="$xdg_cache_home" \
     npx tauri dev --config "{\"build\":{\"devUrl\":\"http://localhost:$dev_port\"}}") \
     >"$LOG_FILE" 2>&1 &
  local tauri_pid=$!

  cat >> "$STATE_FILE" <<EOF
TAURI_PID=$tauri_pid
APP_ROOT=$app_root
DATA_ROOT=$DATA_ROOT
EOF

  # Readiness is checked by polling for the actual binary process, NOT by
  # grepping the log file: `npx tauri dev` relays cargo's output through
  # something PTY-like, and when that's redirected to a file (as here) the
  # writes can arrive in one late burst well after the process is already
  # up and the window exists — a log-only check can report "timed out"
  # minutes after the app was already usable. Process-table state has no
  # such buffering delay. The log is still tailed on a genuine failure.
  #
  # Scoped to OUR display (see our_app_pids). The unscoped form matched any
  # agent's app process, so a sibling's already-running app satisfied this poll
  # instantly — and the window search below then spent its entire budget
  # looking for a window on an empty display while our own binary was still
  # compiling. That produced a "no window appeared" failure whose real cause
  # was that the app had not started yet.
  #
  # Two clocks: a second spent while cargo or rustc runs below our own launch
  # counts against the build limit, every other second against the launch limit.
  local building=0 waited=0 last=$SECONDS now
  while [ -z "$(our_app_pids)" ]; do
    if grep -qi "error\[" "$LOG_FILE" 2>/dev/null || grep -q "panicked at" "$LOG_FILE" 2>/dev/null; then
      echo "Build/launch failed — see $LOG_FILE" >&2
      cmd_diagnose >&2
      exit 1
    fi
    sleep 1
    now=$SECONDS
    if build_running "$tauri_pid"; then
      building=$(( building + now - last ))
    else
      waited=$(( waited + now - last ))
    fi
    last=$now
    if (( building >= BUILD_TIMEOUT_SECS )); then
      echo "The build ran longer than ${BUILD_TIMEOUT_SECS}s and was stopped (raise RUN_DESKTOP_BUILD_TIMEOUT if it was still moving); see $LOG_FILE" >&2
      cmd_diagnose >&2
      exit 1
    fi
    if (( waited >= LAUNCH_TIMEOUT_SECS )); then
      echo "Timed out after ${LAUNCH_TIMEOUT_SECS}s waiting for the app process to start (${building}s of build time not counted; the limit is RUN_DESKTOP_LAUNCH_TIMEOUT); see $LOG_FILE" >&2
      cmd_diagnose >&2
      exit 1
    fi
  done

  # Find the app window by its configured title (tauri.conf.json app.windows[0].title).
  # This also incidentally proves the window title is what it's supposed to be.
  # WebKitGTK's cold-start window/webview creation lags process start by a
  # variable amount (observed anywhere from ~1s to >15s) — budget generously.
  #
  # xdotool's --name regex match is case-insensitive regardless of anchors, so
  # a bare `search --name "$WINDOW_TITLE"` can return the "second, seemingly-
  # inert window whose WM_NAME is the raw binary name" (see Gotchas) whenever
  # the product name and binary name differ only by case — which happens for
  # this app. Filter candidates client-side against an exact, case-sensitive
  # WM_NAME match instead of trusting xdotool's own matching.
  local window_id=""
  local window_attempts=$(( WINDOW_TIMEOUT_SECS * 2 ))
  for _ in $(seq 1 "$window_attempts"); do
    local candidate wm_name
    for candidate in $(DISPLAY=":$DISPLAY_NUM" xdotool search --name "$WINDOW_TITLE" 2>/dev/null || true); do
      wm_name="$(DISPLAY=":$DISPLAY_NUM" xdotool getwindowname "$candidate" 2>/dev/null || true)"
      if [ "$wm_name" = "$WINDOW_TITLE" ]; then
        window_id="$candidate"
        break
      fi
    done
    [ -n "$window_id" ] && break
    # If the app process died while we were waiting, stop waiting and say so —
    # "no window appeared" and "the app crashed" need different fixes, and
    # reporting the first when the second happened is what sent three agents
    # after a nonexistent app bug.
    if [ -z "$(our_app_pids)" ]; then
      echo "App process exited before a window titled '$WINDOW_TITLE' appeared" >&2
      cmd_diagnose >&2
      exit 1
    fi
    sleep 0.5
  done
  if [ -z "$window_id" ]; then
    echo "App process is running but no window titled '$WINDOW_TITLE' appeared within ${WINDOW_TIMEOUT_SECS}s" >&2
    echo "(raise the budget with RUN_DESKTOP_WINDOW_TIMEOUT=<seconds> on a loaded box)" >&2
    cmd_diagnose >&2
    exit 1
  fi

  echo "WINDOW_ID=$window_id" >> "$STATE_FILE"

  trap - EXIT INT TERM

  echo "Ready. DISPLAY=:$DISPLAY_NUM WINDOW_ID=$window_id"
}

load_state() {
  [ -f "$STATE_FILE" ] || { echo "No running app — run 'driver.sh launch' first" >&2; exit 1; }
  # shellcheck disable=SC1090
  source "$STATE_FILE"
}

cmd_screenshot() {
  local out="${1:?usage: driver.sh screenshot <path>}"
  load_state
  DISPLAY=":$DISPLAY_NUM" import -window "$WINDOW_ID" "$out"
  echo "Wrote $out"
}

# No window manager runs under Xvfb. Two consequences, both load-bearing:
#   - `xdotool windowactivate` fails outright (_NET_ACTIVE_WINDOW unsupported)
#     — never call it.
#   - `xdotool type --window <id>` / `key --window <id>` silently deliver
#     nothing to the WebKitGTK webview (xdotool logs "XGetInputFocus
#     returned the focused window of 1" — the synthetic events don't reach
#     the focused DOM element even though they reach the X window). Use
#     `xdotool windowfocus <id>` (ICCCM-based, no WM required) once, then
#     plain unqualified `type`/`key` (no --window), which follow real X
#     input focus and work correctly.
cmd_focus() {
  load_state
  DISPLAY=":$DISPLAY_NUM" xdotool windowfocus "$WINDOW_ID"
}

cmd_click() {
  local x="${1:?usage: driver.sh click <x> <y>}"
  local y="${2:?usage: driver.sh click <x> <y>}"
  load_state
  DISPLAY=":$DISPLAY_NUM" xdotool windowfocus "$WINDOW_ID"
  DISPLAY=":$DISPLAY_NUM" xdotool mousemove --window "$WINDOW_ID" "$x" "$y" click 1
}

cmd_scroll() {
  local x="${1:?usage: driver.sh scroll <x> <y> [ticks] [direction: down|up]}"
  local y="${2:?usage: driver.sh scroll <x> <y> [ticks] [direction: down|up]}"
  local ticks="${3:-5}"
  local direction="${4:-down}"
  local button=5 # 5 = scroll down, 4 = scroll up
  [ "$direction" = "up" ] && button=4
  load_state
  # Scroll-wheel button clicks are focus-independent, unlike
  # Page_Down/Home/End which a focused <select> or input can swallow
  # instead of letting them scroll the page — see Gotchas.
  local args=()
  for _ in $(seq 1 "$ticks"); do args+=(click "$button"); done
  DISPLAY=":$DISPLAY_NUM" xdotool mousemove --window "$WINDOW_ID" "$x" "$y" "${args[@]}"
}

cmd_type() {
  local text="${1:?usage: driver.sh type <text>}"
  load_state
  # xdotool's default per-character delay (~12ms) is fast enough to drop
  # trailing characters into this webview (observed "Aldric Ironhand"
  # arrive as "Aldric Iro"). --delay 50 has been reliable in testing.
  DISPLAY=":$DISPLAY_NUM" xdotool type --delay 50 -- "$text"
}

cmd_key() {
  local keyname="${1:?usage: driver.sh key <keyname>}"
  load_state
  DISPLAY=":$DISPLAY_NUM" xdotool key -- "$keyname"
}

cmd_title() {
  load_state
  DISPLAY=":$DISPLAY_NUM" xprop -id "$WINDOW_ID" WM_NAME
}

cmd_geometry() {
  load_state
  DISPLAY=":$DISPLAY_NUM" xdotool getwindowgeometry "$WINDOW_ID"
}

cmd_logs() {
  [ -f "$LOG_FILE" ] || { echo "No log file at $LOG_FILE — run 'driver.sh launch' first" >&2; exit 1; }
  tail -n "${1:-60}" "$LOG_FILE"
}

# Every descendant of $1, deepest first, listed before anything is killed.
# `pkill -P` reached only children: `npx tauri dev` puts the dev server and the
# app two or more levels down, and they outlived a stop.
descendant_pids() {
  local child
  for child in $(pgrep -P "$1" 2>/dev/null || true); do
    descendant_pids "$child"
    echo "$child"
  done
}

# True while cargo or rustc runs below process $1.
build_running() {
  local pid
  for pid in $(descendant_pids "$1"); do
    case "$(cat "/proc/$pid/comm" 2>/dev/null || true)" in
      cargo|rustc) return 0 ;;
    esac
  done
  return 1
}

# Kills only what this agent's own state file names; no state file = no app.
cmd_stop() {
  if [ -f "$STATE_FILE" ]; then
    # shellcheck disable=SC1090
    source "$STATE_FILE"
    if [ -n "${TAURI_PID:-}" ] && is_ours "$TAURI_PID"; then
      local pid
      for pid in $(descendant_pids "$TAURI_PID") "$TAURI_PID"; do
        kill -9 "$pid" 2>/dev/null || true
      done
    fi
    kill_our_codex_processes
    if [ -n "${XVFB_PID:-}" ] && is_ours "$XVFB_PID"; then
      kill -9 "$XVFB_PID" 2>/dev/null || true
    fi
    rm -f "$STATE_FILE"
  fi
}

case "${1:-}" in
  launch) shift; cmd_launch "$@" ;;
  screenshot) shift; cmd_screenshot "$@" ;;
  focus) shift; cmd_focus "$@" ;;
  click) shift; cmd_click "$@" ;;
  scroll) shift; cmd_scroll "$@" ;;
  type) shift; cmd_type "$@" ;;
  key) shift; cmd_key "$@" ;;
  title) shift; cmd_title "$@" ;;
  geometry) shift; cmd_geometry "$@" ;;
  logs) shift; cmd_logs "$@" ;;
  diagnose) shift; cmd_diagnose "$@" ;;
  stop) shift; cmd_stop "$@" ;;
  # Introspection hooks. Public enough to debug with, named with a leading
  # underscore because they exist for scripts/tests/test_run_desktop_driver.sh
  # to assert against the real derivation rather than re-implement it.
  _display_num) echo "$DISPLAY_NUM" ;;
  _app_pid) our_app_pids ;;
  _window_timeout) echo "$WINDOW_TIMEOUT_SECS" ;;
  _launch_timeout) echo "$LAUNCH_TIMEOUT_SECS" ;;
  _build_timeout) echo "$BUILD_TIMEOUT_SECS" ;;
  _data_env) resolve_data_env ;;
  _diagnose) shift; cmd_diagnose "$@" ;;
  *)
    echo "Usage: driver.sh {launch|screenshot|focus|click|scroll|type|key|title|geometry|logs|diagnose|stop}" >&2
    exit 1
    ;;
esac
