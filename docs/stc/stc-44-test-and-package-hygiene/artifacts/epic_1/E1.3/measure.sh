#!/usr/bin/env bash
# E1.3 timing: the release check's build step (cargo test --locked --no-run), root and desktop.
# before = first release check (empty build folder, as every release check started before E1.3);
# after  = second release check on the unchanged commit (the permanent folder kept).
# A scratch release tree and folder stand in for the permanent ones (VERIFY_RELEASE_*), removed after.
set -u
export PATH="$HOME/.cargo/bin:$PATH"
LANE=/home/ubuntu/workspace/repos/codex/.worktrees/stc44-speed
OUT=${OUT:-/home/ubuntu/cargo-target/stc44-speed-logs/e13}  # run outside the tree: --release refuses a dirty caller tree
export VERIFY_RELEASE_TREE=/home/ubuntu/workspace/repos/codex/.worktrees/stc44-speed-e13-release
export VERIFY_RELEASE_TARGET_DIR=/home/ubuntu/cargo-target/stc44-speed-e13-release
export RETRO_DISABLE=1
rm -rf "$VERIFY_RELEASE_TARGET_DIR"
printf 'run\tworkspace\texit\twall_s\tcompiling_lines\tpgrep_cargo_before\tsha\n' > "$OUT/timing.tsv"
release() {  # one release check's setup (checkout + guard), no stages beyond preflight-disk
    (cd "$LANE" && bash scripts/verify.sh --release --only preflight-disk) > "$OUT/release-$1.log" 2>&1
    echo "release-$1 exit=$?" >> "$OUT/release-$1.log"
}
build() {  # $1 run, $2 workspace, $3 dir
    while [ "$(pgrep -x cargo | awk 'END{print NR}')" -ne 0 ]; do sleep 60; done
    local n; n=$(pgrep -x cargo | awk 'END{print NR}')
    local log="$OUT/$1-$2.log" t0 t1 st
    t0=$(date +%s.%N)
    ( cd "$3" && source "$VERIFY_RELEASE_TREE/scripts/compile-cache.sh" && export CARGO_TARGET_DIR="$VERIFY_RELEASE_TARGET_DIR" && exec cargo test --locked --no-run ) > "$log" 2>&1
    st=$?
    t1=$(date +%s.%N)
    printf '%s\t%s\t%s\t%.1f\t%s\t%s\t%s\n' "$1" "$2" "$st" "$(echo "$t1 - $t0" | bc)" \
        "$(awk '/^ *Compiling /' "$log" | awk 'END{print NR}')" "$n" "$(git -C "$VERIFY_RELEASE_TREE" rev-parse --short=10 HEAD)" >> "$OUT/timing.tsv"
}
release first
build before root "$VERIFY_RELEASE_TREE"
build before desktop "$VERIFY_RELEASE_TREE/apps/desktop/src-tauri"
release second
build after root "$VERIFY_RELEASE_TREE"
build after desktop "$VERIFY_RELEASE_TREE/apps/desktop/src-tauri"
echo DONE >> "$OUT/timing.tsv.notes"
