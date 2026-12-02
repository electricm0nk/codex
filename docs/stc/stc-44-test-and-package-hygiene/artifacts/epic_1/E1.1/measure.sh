#!/usr/bin/env bash
# E1.1 timing: `cargo test --locked --no-run` (build step only, decisions.md §19), both workspaces.
#   before : second tree, empty build folder, no compiler wrapper
#   warm   : first tree (the lane tree), empty build folder, sccache with an empty cache
#   after  : second tree, a new empty build folder, sccache (cache filled by the first tree)
# Usage: measure.sh <first-tree> <second-tree> <out-dir>
# Each build waits until no other cargo process runs (a timing on a busy box is not reported).
set -u
FIRST=$1 SECOND=$2 OUT=$3
T=$HOME/cargo-target
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$OUT"
# The sccache server takes its cache folder and size cap from the shell that starts it.
source "$FIRST/scripts/compile-cache.sh"

quiet() {  # wait for 0 cargo processes, up to 40 min
    local i
    for i in $(seq 1 40); do
        [ "$(pgrep -x cargo | awk 'END{print NR}')" -eq 0 ] && return 0
        echo "busy box: $(pgrep -x cargo | awk 'END{print NR}') cargo; waiting 60 s" >>"$OUT/timing.tsv.notes"
        sleep 60
    done
    return 1
}

build() {  # build <label> <tree> <target-dir> <wrapper: yes|no> <workspace: root|desktop>
    local label=$1 tree=$2 target=$3 wrap=$4 ws=$5 dir start end status before
    dir=$tree; [ "$ws" = desktop ] && dir=$tree/apps/desktop/src-tauri
    quiet || { printf '%s\t%s\tBUSY\t-\t-\n' "$label" "$ws" >>"$OUT/timing.tsv"; return; }
    before=$(pgrep -x cargo | awk 'END{print NR}')
    start=$(date +%s.%N)
    if [ "$wrap" = yes ]; then
        ( cd "$dir" && source "$tree/scripts/compile-cache.sh" && CARGO_TARGET_DIR=$target cargo test --locked --no-run ) \
            >"$OUT/$label-$ws.log" 2>&1
    else
        ( cd "$dir" && env -u RUSTC_WRAPPER CARGO_TARGET_DIR="$target" cargo test --locked --no-run ) \
            >"$OUT/$label-$ws.log" 2>&1
    fi
    status=$?
    end=$(date +%s.%N)
    printf '%s\t%s\t%s\t%.1f\t%s\n' "$label" "$ws" "$status" "$(echo "$end - $start" | bc)" "$before" >>"$OUT/timing.tsv"
}

printf 'run\tworkspace\texit\tseconds\tpgrep_cargo_before\n' >"$OUT/timing.tsv"
# SKIP_BEFORE=1 keeps an earlier run's before rows (the before run does not use the wrapper).
[ -n "${SKIP_BEFORE:-}" ] || for ws in root desktop; do build before "$SECOND" "$T/stc44-speed-second-before" no "$ws"; done
sccache --stop-server >/dev/null 2>&1; sccache --start-server >/dev/null 2>&1; sccache --zero-stats >/dev/null 2>&1
for ws in root desktop; do build warm "$FIRST" "$T/stc44-speed" yes "$ws"; done
sccache --show-stats >"$OUT/stats-after-warm.txt" 2>&1
sccache --zero-stats >/dev/null 2>&1
for ws in root desktop; do build after "$SECOND" "$T/stc44-speed-second-after" yes "$ws"; done
sccache --show-stats >"$OUT/stats-after-second-tree.txt" 2>&1
du -sh "$HOME/.cache/sccache" >"$OUT/cache-size.txt" 2>&1
echo DONE >>"$OUT/timing.tsv.notes"
