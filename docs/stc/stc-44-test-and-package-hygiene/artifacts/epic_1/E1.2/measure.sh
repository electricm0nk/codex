#!/usr/bin/env bash
# E1.2 timing: `cargo test --locked --no-run` (build step only, decisions.md §19), both workspaces,
# same tree, no compile cache (RUSTC_WRAPPER unset), every link timed by time-link.sh.
#   <label>-cold : empty build folder
#   <label>-touch: same folder, after `touch` of the workspace's top source file (recompile one
#                  crate, relink every test binary that depends on it): the link-heavy case
# Usage: measure.sh <tree> <label: before|after> <out-dir>
# Each build waits until no other cargo process runs (a timing on a busy box is not reported).
set -u
TREE=$1 LABEL=$2 OUT=$3
export PATH="$HOME/.cargo/bin:$PATH"
HERE=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
mkdir -p "$OUT"

quiet() {  # wait for 0 cargo processes, up to 40 min
    local i
    for i in $(seq 1 40); do
        [ "$(pgrep -x cargo | awk 'END{print NR}')" -eq 0 ] && return 0
        echo "busy box: $(pgrep -x cargo | awk 'END{print NR}') cargo; waiting 60 s" >>"$OUT/timing.tsv.notes"
        sleep 60
    done
    return 1
}

build() {  # build <run> <workspace> <target-dir>
    local run=$1 ws=$2 target=$3 dir start end status before links linksum
    dir=$TREE; [ "$ws" = desktop ] && dir=$TREE/apps/desktop/src-tauri
    quiet || { printf '%s\t%s\tBUSY\t-\t-\t-\t-\n' "$run" "$ws" >>"$OUT/timing.tsv"; return; }
    before=$(pgrep -x cargo | awk 'END{print NR}')
    : >"$OUT/links-$run-$ws.tsv"
    start=$(date +%s.%N)
    ( cd "$dir" && env -u RUSTC_WRAPPER CARGO_TARGET_DIR="$target" LINK_LOG="$OUT/links-$run-$ws.tsv" \
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$HERE/time-link.sh" cargo test --locked --no-run ) \
        >"$OUT/$run-$ws.log" 2>&1
    status=$?
    end=$(date +%s.%N)
    links=$(awk 'END{print NR}' "$OUT/links-$run-$ws.tsv")
    linksum=$(awk -F'\t' '{s+=$3} END{printf "%.1f", s}' "$OUT/links-$run-$ws.tsv")
    printf '%s\t%s\t%s\t%.1f\t%s\t%s\t%s\n' "$run" "$ws" "$status" "$(echo "$end - $start" | bc)" "$before" "$links" "$linksum" >>"$OUT/timing.tsv"
}

[ -f "$OUT/timing.tsv" ] || printf 'run\tworkspace\texit\tseconds\tpgrep_cargo_before\tlinks\tlink_seconds_sum\n' >"$OUT/timing.tsv"
for ws in root desktop; do
    T=$HOME/cargo-target/stc44-speed-e12-$LABEL-$ws
    rm -rf "$T"
    build "$LABEL-cold" "$ws" "$T"
    if [ "$ws" = root ]; then touch "$TREE/src/lib.rs"; else touch "$TREE/apps/desktop/src-tauri/src/main.rs"; fi
    build "$LABEL-touch" "$ws" "$T"
    rm -rf "$T"
done
echo "DONE $LABEL" >>"$OUT/timing.tsv.notes"
