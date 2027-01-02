#!/usr/bin/env bash
# Self-test for apps/desktop/.claude/skills/run-desktop/driver.sh.
#
# Why this exists
# ---------------
# The driver is the ONLY mechanism that satisfies the "drive it on screen"
# acceptance item, and the tranche/7 retrospective ranks on-screen driving as
# the sole mechanism that caught 14% of that tranche's corrections — the only
# one that reaches the "wired into a twin the sheet doesn't read" defect class.
# When the driver breaks, that entire class of defect stops being detectable,
# silently.
#
# It did break. Five separate agents invoked `driver.sh launch` during the
# first corpus-wide catch-up run; not one left a state file behind. Three of
# them independently reported the same wrong diagnosis — "the binary exits
# before any window appears" — because the driver's own failure path destroyed
# the evidence before they could look at it: `cmd_launch` traps EXIT and calls
# `cmd_stop`, so any launch failure kills the app and the X server on the way
# out. By the time the agent ran `pgrep`, there was nothing to find. The app
# was never the problem.
#
# These cases pin the three driver behaviors that produced that outcome:
#   1. readiness detection must be scoped to OUR display (an unscoped
#      `pgrep -f target/debug/codex` latches onto a sibling agent's process and
#      starts the window-search budget before our own binary has started);
#   2. `stop` must not kill unrelated processes that merely mention our Xvfb
#      display on their command line (`pkill -f` matches any command line,
#      including the caller's own shell — this reaped a live test shell);
#   3. the failure path must emit diagnostics BEFORE cleanup runs.
# and two more that came later:
#   4. a launched app belongs to one agent: the display is claimed at launch and
#      recorded, never derived from the agent's name;
#   5. the launch limit does not count the time a build runs.
#
# Runs against throwaway decoy processes and, from case 9, real launches of a
# stand-in `npx` on a real Xvfb. No build, no checkout mutation, about a minute.

set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
# Overridable so the cases can be pointed at a deliberately-regressed copy to
# confirm they still fail against it. A self-test whose detection power is
# never exercised passes with the same confidence whether it works or not —
# this repo has already been bitten twice by exactly that, on the identifier
# audit (see scripts/identifier-discipline-audit.sh's own header).
DRIVER="${RUN_DESKTOP_DRIVER:-$REPO_ROOT/apps/desktop/.claude/skills/run-desktop/driver.sh}"

passed=0
failed=0
TMPDIR_TEST="$(mktemp -d)"
DECOY_PIDS=()
LAUNCH_AGENTS=()

cleanup() {
    local p
    for p in "${LAUNCH_AGENTS[@]:-}"; do
        [[ -n "$p" ]] && { RUN_DESKTOP_AGENT="$p" "$DRIVER" stop >/dev/null 2>&1; rm -rf "/tmp/run-desktop-driver-$p".*; }
    done
    rm -f "/tmp/run-desktop-driver-${AGENT_ID:-none-set}.state"
    for p in "${DECOY_PIDS[@]:-}"; do
        [[ -n "$p" ]] && kill -9 "$p" 2>/dev/null
    done
    rm -rf "$TMPDIR_TEST"
}
trap cleanup EXIT

ok()   { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
nope() { printf 'FAIL %s\n     %s\n' "$1" "$2"; failed=$((failed + 1)); }

# `kill -0` is NOT a liveness check for a process that is our own child: a
# SIGKILLed child stays in the process table as a zombie until reaped, and
# `kill -0` succeeds on a zombie. Using it made case 3 below pass against a
# driver that was demonstrably killing the bystander — caught only by running
# the case against a deliberately-regressed copy.
is_alive() {
    local state
    state="$(awk '{print $3}' "/proc/$1/stat" 2>/dev/null)" || return 1
    [[ -n "$state" && "$state" != "Z" ]]
}

if [[ ! -x "$DRIVER" ]]; then
    nope "driver.sh is present and executable" "not found or not executable at $DRIVER"
    printf '\npassed: %d  failed: %d\n' "$passed" "$failed"
    exit 1
fi

# A decoy whose process NAME is exactly the app binary's, so anything matching
# the real app also matches this. `exec -a` would only change argv[0]; comm
# comes from the executable's own name, so copy a real binary under that name.
DECOY_BIN="$TMPDIR_TEST/codex-desktop"
cp /bin/sleep "$DECOY_BIN"

start_decoy_app() { # $1 = DISPLAY value to give it; $2 = agent name (default: ours)
    # stdout/stderr must be redirected: this function is called inside a
    # command substitution, which blocks until every descendant holding the
    # captured stdout closes it — a backgrounded decoy that inherits it hangs
    # the caller for the decoy's full lifetime.
    DISPLAY="$1" RUN_DESKTOP_AGENT="${2:-$AGENT_ID}" "$DECOY_BIN" 300 >/dev/null 2>&1 &
    local pid=$!
    DECOY_PIDS+=("$pid")
    # Wait for /proc/<pid>/environ to be readable before asserting on it.
    local i
    for i in $(seq 1 50); do
        [[ -r "/proc/$pid/environ" ]] && break
        sleep 0.1
    done
    echo "$pid"
}

AGENT_ID="drivertest-$$"
export RUN_DESKTOP_AGENT="$AGENT_ID"

STATE_FILE="/tmp/run-desktop-driver-$AGENT_ID.state"

# ---------------------------------------------------------------------------
# Case 0: an agent that launched nothing has no display and no app, even while
# another agent's app runs; an agent with a state file has the display it names.
# ---------------------------------------------------------------------------
DISPLAY_NUM=4242 # no X server needed: only process environments are compared
sibling_pid="$(start_decoy_app ":$DISPLAY_NUM" "$AGENT_ID-sibling")"
none="$("$DRIVER" _display_num 2>&1)$("$DRIVER" _app_pid 2>&1)"
echo "DISPLAY_NUM=$DISPLAY_NUM" > "$STATE_FILE"
recorded="$("$DRIVER" _display_num 2>/dev/null)"
if [[ -z "$none" && "$recorded" == "$DISPLAY_NUM" ]]; then
    ok "no state file: no display and no app; with one: the display it records"
else
    nope "no state file: no display and no app; with one: the display it records" \
         "without a state file the driver printed '$none'; with one naming :$DISPLAY_NUM it printed '$recorded'"
fi

OTHER_NUM=$(( DISPLAY_NUM + 1 ))
# ---------------------------------------------------------------------------
# Case 1: readiness detection ignores an app process on a DIFFERENT display.
# This is the documented "known gap" that made a sibling agent's running app
# satisfy our readiness poll. When it fires, the window-search budget starts
# counting before our own binary has even been spawned, so the search always
# times out — and the trap then kills everything, which is what produced the
# "binary exits before any window appears" misdiagnosis.
# ---------------------------------------------------------------------------
foreign_pid="$(start_decoy_app ":$OTHER_NUM")"
found="$("$DRIVER" _app_pid 2>/dev/null)"
if [[ -z "$found" ]]; then
    ok "readiness ignores an app process on another agent's display"
else
    nope "readiness ignores an app process on another agent's display" \
         "_app_pid returned '$found' for a process whose DISPLAY is :$OTHER_NUM, not :$DISPLAY_NUM"
fi
kill -9 "$foreign_pid" 2>/dev/null
wait "$foreign_pid" 2>/dev/null

# ---------------------------------------------------------------------------
# Case 1b: a display number is used again, so a state file left by a crash can
# name the display of another agent's app. That app is still not ours.
# ---------------------------------------------------------------------------
found="$("$DRIVER" _app_pid 2>/dev/null)"
if [[ "$found" != *"$sibling_pid"* ]]; then
    ok "another agent's app on the display of our old state file is not ours"
else
    nope "another agent's app on the display of our old state file is not ours" \
         "_app_pid returned '$found', which includes the other agent's pid $sibling_pid"
fi

# ---------------------------------------------------------------------------
# Case 2: readiness DOES detect an app process on our own display.
# The negative case above is trivially satisfiable by a helper that never
# matches anything; this is the paired positive that makes it meaningful.
# ---------------------------------------------------------------------------
own_pid="$(start_decoy_app ":$DISPLAY_NUM")"
found="$("$DRIVER" _app_pid 2>/dev/null)"
if [[ "$found" == *"$own_pid"* ]]; then
    ok "readiness detects an app process on our own display"
else
    nope "readiness detects an app process on our own display" \
         "_app_pid returned '$found', expected it to include pid $own_pid"
fi
kill -9 "$own_pid" 2>/dev/null
wait "$own_pid" 2>/dev/null

# ---------------------------------------------------------------------------
# Case 3: `stop` does not reap an unrelated process that merely MENTIONS our
# Xvfb display on its command line.
# `pkill -9 -f "Xvfb :$N "` matches any command line containing that string —
# including the command line of a shell that happens to be running the driver,
# or a wrapper script that names the display in a comment. Observed live: a
# test shell killed itself this way mid-run, producing an empty result with no
# error message and no output at all.
# ---------------------------------------------------------------------------
#
# The decoy must genuinely carry the text on its command line. A first attempt
# used `bash -c "echo 'Xvfb :N ...'; sleep 300"`, which proved nothing: bash
# exec-optimizes the final command of a `-c` string, so the surviving process's
# cmdline was just `sleep 300` and the pattern never matched it. `exec -a` sets
# argv[0] directly, which is exactly the shape of the real incident.
bash -c "exec -a 'Xvfb :$DISPLAY_NUM bystander-not-an-x-server' sleep 300" >/dev/null 2>&1 &
bystander_pid=$!
DECOY_PIDS+=("$bystander_pid")
sleep 0.5
# The state file names the sibling's pid as well: pids are used again too.
printf 'XVFB_PID=%s\nTAURI_PID=%s\nDISPLAY_NUM=%s\n' "$sibling_pid" "$sibling_pid" "$DISPLAY_NUM" > "$STATE_FILE"

"$DRIVER" stop >/dev/null 2>&1

if is_alive "$bystander_pid"; then
    ok "stop leaves an unrelated process that merely names our display alive"
else
    nope "stop leaves an unrelated process that merely names our display alive" \
         "pid $bystander_pid was killed by 'driver.sh stop'; its command line only mentioned 'Xvfb :$DISPLAY_NUM '"
fi
if is_alive "$sibling_pid"; then
    ok "stop leaves another agent's process alive when an old state file names its pid and display"
else
    nope "stop leaves another agent's process alive when an old state file names its pid and display" \
         "pid $sibling_pid carries another agent's name and was killed"
fi
kill -9 "$sibling_pid" "$bystander_pid" 2>/dev/null
wait "$bystander_pid" 2>/dev/null

# ---------------------------------------------------------------------------
# Case 4: the failure path can report what it saw, and reports it BEFORE any
# cleanup. `_diagnose` is what the window-search timeout must call; if it
# cannot enumerate windows and app liveness, the timeout message is once again
# an unfalsifiable "no window appeared" and the next agent re-derives the wrong
# root cause from an empty process table.
# ---------------------------------------------------------------------------
diag="$("$DRIVER" _diagnose 2>&1)"
if [[ "$diag" == *"app process"* && "$diag" == *"window"* ]]; then
    ok "_diagnose reports app-process liveness and window inventory"
else
    nope "_diagnose reports app-process liveness and window inventory" \
         "output did not mention both 'app process' and 'window': ${diag:0:300}"
fi

# ---------------------------------------------------------------------------
# Case 5: the window-search budget is generous enough for a cold WebKitGTK
# start. Measured on this box, idle and solo: the "Codex" window appeared
# ~35s after the binary started. The historical budget was 90 iterations of
# `sleep 0.5` = 45s, which leaves no headroom at all on a loaded box — and run
# 1 loaded this box to a load average of 9-12 with six concurrent agents.
# ---------------------------------------------------------------------------
budget="$("$DRIVER" _window_timeout 2>/dev/null)"
if [[ "$budget" =~ ^[0-9]+$ ]] && (( budget >= 120 )); then
    ok "window-search budget is at least 120s (is ${budget}s)"
else
    nope "window-search budget is at least 120s" \
         "_window_timeout printed '${budget}'; a cold WebKitGTK start measured ~35s idle and run 1 ran 6 agents on 4 cores"
fi

# ---------------------------------------------------------------------------
# Case 6: the default limits. The launch limit covers the start of the app; the
# build has its own, because a cold build ran past 900s on a loaded box.
# ---------------------------------------------------------------------------
launch_budget="$("$DRIVER" _launch_timeout 2>/dev/null)"
build_budget="$(env -u RUN_DESKTOP_BUILD_TIMEOUT "$DRIVER" _build_timeout 2>/dev/null)"
if [[ "$launch_budget" =~ ^[0-9]+$ && "$build_budget" =~ ^[0-9]+$ ]] && (( launch_budget >= 600 && build_budget >= 3600 )); then
    ok "launch limit is at least 600s (is ${launch_budget}s), build limit at least 3600s (is ${build_budget}s)"
else
    nope "launch limit is at least 600s, build limit at least 3600s" \
         "_launch_timeout printed '${launch_budget}', _build_timeout printed '${build_budget}'"
fi

# ---------------------------------------------------------------------------
# Case 7: the app is never launched against the operator's real store.
# SD-36 F6d: 287 of 378 character dirs in ~/.local/share/io.electricm0nk.codex
# were ui-smoke litter written through the real app_data_dir. `_data_env` is
# exactly what `launch` exports to `npx tauri dev`; with no override it must
# point under /tmp, never at $HOME/.local/share.
# ---------------------------------------------------------------------------
data_env="$(env -u RUN_DESKTOP_DATA_ROOT -u XDG_DATA_HOME "$DRIVER" _data_env 2>&1)"
data_home="$(sed -n 's/^XDG_DATA_HOME=//p' <<<"$data_env")"
if [[ "$data_home" == /tmp/* && "$data_home" != "$HOME/.local/share"* ]]; then
    ok "default launch data root is isolated ($data_home)"
else
    nope "default launch data root is isolated" \
         "_data_env printed '${data_env}'; expected XDG_DATA_HOME under /tmp"
fi

# ---------------------------------------------------------------------------
# Case 8: a data root that resolves ONTO the real one is refused (exit 3),
# and RUN_DESKTOP_DATA_ROOT is honoured when it is safe.
# ---------------------------------------------------------------------------
fake_home="$TMPDIR_TEST/home"
mkdir -p "$fake_home"
HOME="$fake_home" XDG_DATA_HOME="$fake_home/data" RUN_DESKTOP_DATA_ROOT="$fake_home" \
    "$DRIVER" _data_env >/dev/null 2>&1
rc=$?
safe="$(RUN_DESKTOP_DATA_ROOT="$TMPDIR_TEST/run" "$DRIVER" _data_env 2>/dev/null | sed -n 's/^XDG_DATA_HOME=//p')"
if (( rc == 3 )) && [[ "$safe" == "$TMPDIR_TEST/run/data" ]]; then
    ok "a data root onto the real one is refused; a safe override is honoured"
else
    nope "a data root onto the real one is refused; a safe override is honoured" \
         "refusal exit was $rc (want 3); safe override gave XDG_DATA_HOME='$safe'"
fi

# ---------------------------------------------------------------------------
# Cases 9 to 12: real launches of a stand-in. A script named `npx` first on PATH
# replaces `npx tauri dev`: it writes its display and port down, runs a process
# named `cargo` for $STANDIN_BUILD_SECS, then starts an app stand-in with the
# real binary's name and a window titled Codex (or none, $STANDIN_NO_APP).
# ---------------------------------------------------------------------------
missing=""
for tool in Xvfb xdotool xmessage lsof; do
    command -v "$tool" >/dev/null || missing+=" $tool"
done
if [[ -n "$missing" ]]; then
    printf 'SKIPPED: the launch cases need%s, not on this host\n' "$missing"
else
    mkdir -p "$TMPDIR_TEST/bin" "$TMPDIR_TEST/standin" "$TMPDIR_TEST/app"
    echo '{}' > "$TMPDIR_TEST/app/package.json"
    cp /bin/sleep "$TMPDIR_TEST/standin/cargo"
    ln -s "$(command -v xmessage)" "$TMPDIR_TEST/standin/codex-desktop"
    cat > "$TMPDIR_TEST/bin/npx" <<EOF
#!/bin/bash
echo "\$DISPLAY \$CODEX_DEV_PORT" > "$TMPDIR_TEST/\$RUN_DESKTOP_AGENT.where"
[ "\${STANDIN_BUILD_SECS:-0}" = 0 ] || "$TMPDIR_TEST/standin/cargo" "\$STANDIN_BUILD_SECS"
[ -z "\${STANDIN_NO_APP:-}" ] || { sleep 300; exit; }
"$TMPDIR_TEST/standin/codex-desktop" -title Codex stand-in
EOF
    chmod +x "$TMPDIR_TEST/bin/npx"

    launch_standin() { # $1 = agent; further VAR=value words go to its environment
        local agent="$1"; shift
        LAUNCH_AGENTS+=("$agent")
        launch_out="$(env PATH="$TMPDIR_TEST/bin:$PATH" RUN_DESKTOP_AGENT="$agent" \
            RUN_DESKTOP_DATA_ROOT="$TMPDIR_TEST/data-$agent" RUN_DESKTOP_WINDOW_TIMEOUT=40 "$@" \
            timeout 120 "$DRIVER" launch "$TMPDIR_TEST/app" 2>&1)"
        launch_status=$?
    }
    app_of() { RUN_DESKTOP_AGENT="$1" "$DRIVER" _app_pid 2>/dev/null | tr '\n' ' '; }
    xserver_of() { sed -n 's/^XVFB_PID=//p' "/tmp/run-desktop-driver-$1.state" 2>/dev/null; }

    # Case 9: two names that one slot of a 30-slot name hash would share (the
    # display was once derived that way) get two displays and two ports, and
    # the second agent's launch and stop leave the first one's app and X server.
    slot() { echo $(( $(cksum <<<"$1" | cut -d' ' -f1) % 30 )); }
    first="$AGENT_ID-first"
    n=0
    while second="$AGENT_ID-second$n"; [[ "$(slot "$second")" != "$(slot "$first")" ]]; do n=$((n + 1)); done

    launch_standin "$first"; first_status=$launch_status
    first_app="$(app_of "$first")"; first_x="$(xserver_of "$first")"
    launch_standin "$second"; second_status=$launch_status
    read -r first_display first_port < "$TMPDIR_TEST/$first.where"
    read -r second_display second_port < "$TMPDIR_TEST/$second.where"
    if (( first_status == 0 && second_status == 0 )) \
        && [[ "$first_display" != "$second_display" && "$first_port" != "$second_port" ]] \
        && [[ "$first_port" == $(( 14200 + ${first_display#:} )) && "$second_port" == $(( 14200 + ${second_display#:} )) ]]; then
        ok "two names on one hash slot get two displays and two ports ($first_display/$first_port, $second_display/$second_port)"
    else
        nope "two names on one hash slot get two displays and two ports" \
             "launch exits $first_status and $second_status; $first_display/$first_port and $second_display/$second_port; ${launch_out:0:400}"
    fi
    if [[ -n "$first_app" && -n "$first_x" ]] && is_alive "${first_app%% *}" && is_alive "$first_x"; then
        ok "the second agent's launch leaves the first agent's app and X server alive"
    else
        nope "the second agent's launch leaves the first agent's app and X server alive" \
             "first app '$first_app', first X server '$first_x': at least one is gone"
    fi
    second_app="$(app_of "$second")"; second_x="$(xserver_of "$second")"
    RUN_DESKTOP_AGENT="$second" "$DRIVER" stop >/dev/null 2>&1
    if [[ -n "$first_app" && -n "$second_app" ]] && is_alive "${first_app%% *}" && is_alive "$first_x" \
        && ! is_alive "${second_app%% *}" && ! is_alive "$second_x"; then
        ok "the second agent's stop ends its own app and X server and leaves the first agent's alive"
    else
        nope "the second agent's stop ends its own app and X server and leaves the first agent's alive" \
             "first app '$first_app' X '$first_x' (want alive), second app '$second_app' X '$second_x' (want gone)"
    fi
    RUN_DESKTOP_AGENT="$first" "$DRIVER" stop >/dev/null 2>&1

    # Case 10: a build longer than the launch limit does not use it up.
    launch_standin "$AGENT_ID-build" RUN_DESKTOP_LAUNCH_TIMEOUT=3 STANDIN_BUILD_SECS=8
    if (( launch_status == 0 )) && [[ "$launch_out" == *"Ready."* ]]; then
        ok "a build of 8s under a launch limit of 3s ends with Ready."
    else
        nope "a build of 8s under a launch limit of 3s ends with Ready." "exit $launch_status: ${launch_out:0:600}"
    fi
    RUN_DESKTOP_AGENT="$AGENT_ID-build" "$DRIVER" stop >/dev/null 2>&1

    # Case 11: a build that ends and starts no app still fails on the launch limit.
    launch_standin "$AGENT_ID-noapp" RUN_DESKTOP_LAUNCH_TIMEOUT=3 STANDIN_BUILD_SECS=2 STANDIN_NO_APP=1
    if (( launch_status == 1 )) && [[ "$launch_out" == *"Timed out after 3s waiting for the app process to start"* ]]; then
        ok "a build that ends with no app fails with the timeout text"
    else
        nope "a build that ends with no app fails with the timeout text" "exit $launch_status: ${launch_out:0:600}"
    fi

    # Case 12: a build that never ends is stopped by the build limit, and says so.
    launch_standin "$AGENT_ID-hung" RUN_DESKTOP_BUILD_TIMEOUT=3 STANDIN_BUILD_SECS=60
    if (( launch_status == 1 )) && [[ "$launch_out" == *"The build ran longer than 3s"* ]]; then
        ok "a build over the build limit fails and names the build"
    else
        nope "a build over the build limit fails and names the build" "exit $launch_status: ${launch_out:0:600}"
    fi
fi

printf '\npassed: %d  failed: %d\n' "$passed" "$failed"
(( failed == 0 ))
