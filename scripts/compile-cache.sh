# Source this before cargo: `source scripts/compile-cache.sh`. Sourced by scripts/verify.sh.
#
# Routes rustc through sccache, a compile cache shared by every worktree and build folder on this
# box, so a new worktree with an empty CARGO_TARGET_DIR reuses dependency compiles another tree
# already did. Only when sccache is installed: a box without it (the PR check's runner) builds as
# before. Not in .cargo/config.toml, because cargo fails outright when a configured wrapper is
# missing. Values the caller already exported win.
#
# Does not cache workspace crates across worktrees (their absolute paths differ, and cargo builds
# them incrementally, which sccache does not cache), and does not speed up linking or test runs.
if [ -z "${RUSTC_WRAPPER:-}" ] && command -v sccache >/dev/null 2>&1; then
    export RUSTC_WRAPPER=sccache
fi
# Never under /tmp (AGENTS.md: build output under /tmp is wiped and fills the tmpfs).
export SCCACHE_DIR="${SCCACHE_DIR:-$HOME/.cache/sccache}"
export SCCACHE_CACHE_SIZE="${SCCACHE_CACHE_SIZE:-50G}"
