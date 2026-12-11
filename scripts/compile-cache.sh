# Source this before cargo: `source scripts/compile-cache.sh`. Sourced by scripts/verify.sh.
#
# Routes rustc through sccache, a compile cache shared by every worktree and build folder on this
# box, so a new worktree with an empty CARGO_TARGET_DIR reuses dependency compiles another tree
# already did. Only when sccache is installed: a box without it (the PR check's runner) builds as
# before. Not in .cargo/config.toml, because cargo fails outright when a configured wrapper is
# missing. Values the caller already exported win.
#
# The wrapper (scripts/sccache-rustc.sh) drops CARGO_TARGET_DIR, which sccache would otherwise hash
# into every key, so a compile done in one build folder is a hit in another.
#
# Does not cache workspace crates across worktrees (their absolute paths differ, and cargo builds
# them incrementally, which sccache does not cache), and does not speed up linking or test runs.
_COMPILE_CACHE_FILE="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/$(basename -- "${BASH_SOURCE[0]}")"
if [ -n "${CARGO_SLOT_ONLY:-}" ]; then
    :  # the cargo stand-in below sources this file for the slot functions alone
elif [ -z "${RUSTC_WRAPPER:-}" ] && command -v sccache >/dev/null 2>&1; then
    RUSTC_WRAPPER="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/sccache-rustc.sh"
    export RUSTC_WRAPPER
fi
if [ -z "${CARGO_SLOT_ONLY:-}" ]; then
    # Never under /tmp (AGENTS.md: build output under /tmp is wiped and fills the tmpfs).
    export SCCACHE_DIR="${SCCACHE_DIR:-$HOME/.cache/sccache}"
    export SCCACHE_CACHE_SIZE="${SCCACHE_CACHE_SIZE:-50G}"
fi

# The 3-cargo limit as a control, not a warning. Every cargo start on this box asks `cargo_slot_wait`:
#   - a `cargo` typed in a shell that sourced this file (the function below);
#   - any cargo started inside a run of scripts/run_tests.sh on this box or of scripts/verify.sh: both put
#     the stand-in that `cargo_slot_standin` writes first on PATH, so a stage, a chain of commands, the shard
#     tool and a script that starts cargo itself are each counted, at each start.
# Nothing skips the count because a run "holds" a slot: a run holds no process between two cargo commands,
# another lane takes the slot, and the next command was a 4th process (retro key cargo-limit). The old mark
# CARGO_SLOT_HELD is not read any more. A cargo that a counted cargo starts (a test that calls cargo) carries
# CARGO_SLOT_COUNTED and is not counted against its own parent.
# A test guest and a CI runner count their own processes, not this box's.
# CARGO_LIMIT_NAME is the process name counted (tests use a stand-in so other lanes' cargo is not counted).

# Waits for a free slot and claims it: 0 when the caller may start cargo now; 75 when RUN_TESTS_MAX_CARGO (3)
# or more cargo processes ran for CARGO_LIMIT_WAIT s (2400; polled every CARGO_LIMIT_POLL s, 5: a waiting
# start must see a freed slot before a later arrival takes it). The count and
# the claim are one step under a lock, and a helper keeps the lock CARGO_SLOT_SETTLE s (1) more, until the
# cargo the caller starts is a process the next count sees: two starts at the same moment cannot both take
# the one free slot. $1: a pid left out of the count (the caller's own, when its process is named cargo).
# shortcut: with no flock on the machine, or a lock file that cannot be opened, the count runs unlocked.
cargo_slot_wait() {
    local name="${CARGO_LIMIT_NAME:-cargo}" max="${RUN_TESTS_MAX_CARGO:-3}" waited=0 self="${1:-0}" rc
    local limit="${CARGO_LIMIT_WAIT:-2400}" poll="${CARGO_LIMIT_POLL:-5}"
    local lock="${CARGO_SLOT_LOCK:-$HOME/.cache/codex-cargo-slot.lock}"
    _cargo_slot_free() { [ "$(pgrep -x "$name" | awk -v self="$self" '$1 != self {n++} END {print n + 0}')" -lt "$max" ]; }
    while :; do
        (
            flock 8 2>/dev/null || exit 4
            _cargo_slot_free || exit 3
            ( sleep "${CARGO_SLOT_SETTLE:-1}" ) </dev/null >/dev/null 2>&1 &
        ) 8>"$lock" 2>/dev/null
        rc=$?
        [ "$rc" -eq 0 ] && return 0
        if [ "$rc" -ne 3 ] && _cargo_slot_free; then return 0; fi
        if [ "$waited" -ge "$limit" ]; then
            echo "cargo: ${max} or more cargo processes ran for ${limit} s; not started" >&2
            return 75
        fi
        sleep "$poll"; waited=$((waited + poll))
    done
}

cargo() {
    if [ -z "${CARGO_SLOT_COUNTED:-}" ]; then cargo_slot_wait || return; fi
    CARGO_SLOT_COUNTED=1 command cargo "$@"
}

# Writes the stand-in `$1/cargo`: put $1 first on PATH and every cargo start under it is counted, however it
# is started. It counts, then becomes the real cargo (exec: same pid, so a `timeout` or a signal still
# reaches cargo). With CARGO_SLOT_MARK set, a wait that ran out appends a line to that file, and a wait in
# progress keeps `$CARGO_SLOT_MARK.waiting.<pid>`, so the caller can tell a start that never happened.
cargo_slot_standin() {
    local real
    real=$(type -P cargo) || return 1
    mkdir -p "$1" || return 1
    cat >"$1/cargo" <<STANDIN
#!/usr/bin/env bash
# Written for one run by scripts/compile-cache.sh (cargo_slot_standin).
if [ -z "\${CARGO_SLOT_COUNTED:-}" ]; then
    [ -n "\${CARGO_SLOT_MARK:-}" ] && : >"\$CARGO_SLOT_MARK.waiting.\$\$"
    # in a shell of its own: were this process named cargo, a subshell of it would be counted as one more
    CARGO_SLOT_ONLY=1 bash -c 'source "\$1" && cargo_slot_wait "\$2"' _ "$_COMPILE_CACHE_FILE" \$\$; rc=\$?
    [ -n "\${CARGO_SLOT_MARK:-}" ] && rm -f -- "\$CARGO_SLOT_MARK.waiting.\$\$"
    if [ "\$rc" -ne 0 ]; then
        [ -n "\${CARGO_SLOT_MARK:-}" ] && echo "\$*" >>"\$CARGO_SLOT_MARK"
        exit "\$rc"
    fi
fi
CARGO_SLOT_COUNTED=1 exec "$real" "\$@"
STANDIN
    chmod +x "$1/cargo"
}
