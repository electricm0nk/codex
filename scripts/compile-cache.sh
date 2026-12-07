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
if [ -z "${RUSTC_WRAPPER:-}" ] && command -v sccache >/dev/null 2>&1; then
    RUSTC_WRAPPER="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/sccache-rustc.sh"
    export RUSTC_WRAPPER
fi
# Never under /tmp (AGENTS.md: build output under /tmp is wiped and fills the tmpfs).
export SCCACHE_DIR="${SCCACHE_DIR:-$HOME/.cache/sccache}"
export SCCACHE_CACHE_SIZE="${SCCACHE_CACHE_SIZE:-50G}"

# The 3-cargo limit as a control, not a warning: a `cargo` typed in a shell that sourced this file waits
# for a slot (polling CARGO_LIMIT_POLL s, up to CARGO_LIMIT_WAIT s) and then exits 75 without starting.
# A run through scripts/run_tests.sh already waited for its slot and sets CARGO_SLOT_HELD=1: not held twice.
# CARGO_LIMIT_NAME is the process name counted (tests use a stand-in so other lanes' cargo is not counted).
# shortcut: the check-then-start is not atomic, so two calls in the same second can both start; upgrade to a lock dir if that recurs.
cargo() {
    if [ -z "${CARGO_SLOT_HELD:-}" ]; then
        local name="${CARGO_LIMIT_NAME:-cargo}" max="${RUN_TESTS_MAX_CARGO:-3}" waited=0
        local limit="${CARGO_LIMIT_WAIT:-2400}" poll="${CARGO_LIMIT_POLL:-60}"
        while [ "$(pgrep -x "$name" | awk 'END{print NR}')" -ge "$max" ]; do
            if [ "$waited" -ge "$limit" ]; then
                echo "cargo: ${max}+ cargo processes ran for ${limit} s; not started" >&2
                return 75
            fi
            sleep "$poll"; waited=$((waited + poll))
        done
    fi
    command cargo "$@"
}
