#!/usr/bin/env bash
#
# verify.sh — the single verification command for this repo.
#
# WHY THIS EXISTS
# ---------------
# Verification used to be composed ad-hoc by whoever was running it, so every
# run had different gaps. Four distinct ways this repo shipped broken while a
# verification run reported green, all of them structural rather than careless:
#
#   1. `apps/desktop/src-tauri` is a SEPARATE cargo crate. The repo root has no
#      `[workspace]` table, so a root-level sweep never touches it. It shipped
#      un-compilable, twice. It also has no lib target, so `cargo test --lib`
#      fails there outright — plain `cargo test` is the correct command.
#   2. `cargo test` fail-fasts. One failure meant 124 of 488 suites ran and the
#      output still looked like a completed run. `--no-fail-fast` is mandatory,
#      and the number of suites actually executed is checked, not just the
#      summary line.
#   3. Piping a command to `grep`/`tail` yields the PIPE's exit status, not the
#      command's. That produced a false green on a full sweep that had failed.
#      Nothing in this script pipes a verified command. Every command writes to
#      a log file and its status is captured on the very next line.
#   4. The frontend test runner reports `0/0 test files passed.` and exits 0
#      when `node_modules` is absent. Install state is checked and repaired
#      before the suite runs, and a zero file count is a hard failure.
#
# EXIT-CODE DISCIPLINE
# --------------------
# `set -e` is deliberately NOT used: every stage must run so the summary is
# complete, and a stage's failure must be recorded rather than abort the run.
# `pipefail` is set as a belt-and-braces measure, but no verified command is
# ever piped in the first place. The single pattern used everywhere is:
#
#     ( cd "$dir" && exec cmd... ) >"$log" 2>&1
#     status=$?          # <- captured directly, first statement after the command
#
# Log parsing happens AFTER the status is captured and can only turn a pass
# into a fail (an extra assertion), never a fail into a pass.
#
# USAGE
# -----
#   scripts/verify.sh                  # full gate (slow: builds ~490 test binaries)
#   scripts/verify.sh --quick          # fast subset, no full sweep, no clippy; when data/ differs from
#                                      # the fork point off origin/develop (or it is unknown) it adds
#                                      # corpus-sweep, sheet-rules-check and sf-sheet-rules-check
#   scripts/verify.sh --plan ...       # print the stages the run would select, run none
#   scripts/verify.sh --local ...      # run on this box, not through scripts/run_tests.sh (a free
#                                      # test guest first): the default goes through that door
#   scripts/verify.sh --only clippy    # one stage (repeatable)
#   scripts/verify.sh --list           # list stages and which set they're in
#   scripts/verify.sh --show-actuals   # also print measured numbers in baseline format
#   scripts/verify.sh -j 4             # cargo build parallelism (default 2)
#   scripts/verify.sh --release        # the release check: full gate at this tree's commit, run in
#                                      # the one permanent release tree and build folder (warm)
#
# BUILD FOLDER GUARD
# ------------------
# A run with CARGO_TARGET_DIR set writes this tree's path to `$CARGO_TARGET_DIR/.source-tree` and
# refuses (exit 2) a folder last used by another tree: cargo would serve that tree's artifacts.
# `--release` checks out the caller's committed HEAD in `.worktrees/release-check` beside the main
# checkout (VERIFY_RELEASE_TREE) and builds in `$HOME/cargo-target/release-check`
# (VERIFY_RELEASE_TARGET_DIR), the one folder AGENTS.md lets outlive its run. There its root-full,
# ingest-full and desktop suites run as resumable shards (scripts/cargo_shards.py, state in
# `$CARGO_TARGET_DIR/shards/<stage>`): a release check stopped midway, run again on the same commit,
# skips the shards that passed and re-runs only the tests that failed.
#
# RETROSPECTIVE EVENT
# -------------------
# Every run emits one `verification` event to the retrospective log (see
# `scripts/retro.py` and `docs/retro/schema.json`), pass or fail. It is emitted
# here rather than typed by whoever ran the command because a run nobody chose
# to record is exactly the one worth having: the stage that failed, got fixed
# in two minutes, and would never have seemed worth writing down. It is also
# what makes the denominator honest — a near-miss count means nothing without
# the number of runs behind it.
#
# The emission cannot affect this script's result. It happens after the
# summary, its status is discarded, and `RETRO_DISABLE=1` turns it off.
#
# Baselines live in scripts/verify-baselines.env, which documents how each
# number is compared and how to re-measure it deliberately.
#
# Exit status: 0 only if every selected stage passed. Non-zero otherwise.

set -uo pipefail

# ---------------------------------------------------------------------------
# Location
# ---------------------------------------------------------------------------

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/.." && pwd)
DESKTOP_DIR="$REPO_ROOT/apps/desktop"
TAURI_DIR="$DESKTOP_DIR/src-tauri"

# A quick run on a tree whose data/ differs from its fork point off origin/develop also runs the package
# checks (corpus-sweep, sheet-rules-check, sf-sheet-rules-check); an unknown fork point counts as changed.
# Retro key data-card-skips-corpus-sweep-and-rule-package-check: twice a card that wrote data/ ran only
# --quick and a red package check reached a merge check. Decided here, where the caller's origin/develop
# is, and passed through the door as --data-changed / --data-unchanged (a guest holds only the sent commit).
case " $* " in
    *" --data-changed "*|*" --data-unchanged "*|*" --only "*) ;;
    *" --quick "*)
        fork=$(git -C "$REPO_ROOT" merge-base HEAD origin/develop 2>/dev/null)
        if [[ -z "$fork" ]] || ! git -C "$REPO_ROOT" diff --quiet "$fork" -- data/ \
            || [[ -n "$(git -C "$REPO_ROOT" ls-files --others --exclude-standard -- data/)" ]]; then
            set -- "$@" --data-changed
        else
            set -- "$@" --data-unchanged
        fi ;;
esac
# The test door (scripts/run_tests.sh): a run goes to a free test guest first and runs here otherwise.
# `--local` runs here directly (the door itself passes it); the release check, --list and --help stay here.
case " $* " in
    *" --local "*|*" --release "*|*" --list "*|*" -h "*|*" --help "*) ;;
    *) exec bash "$SCRIPT_DIR/run_tests.sh" --tree "$REPO_ROOT" -- bash scripts/verify.sh --local "$@" ;;
esac
# Shared compile cache (sccache) for every cargo stage below, when it is installed.
source "$REPO_ROOT/scripts/compile-cache.sh"
BASELINES_FILE="$SCRIPT_DIR/verify-baselines.env"
PIN_FILE="$SCRIPT_DIR/pcgen-oracle-pin.env"

if [[ ! -f "$BASELINES_FILE" ]]; then
    printf 'verify.sh: missing baselines file: %s\n' "$BASELINES_FILE" >&2
    exit 2
fi
# shellcheck source=verify-baselines.env
. "$BASELINES_FILE"

if [[ ! -f "$PIN_FILE" ]]; then
    printf 'verify.sh: missing PCGen oracle pin file: %s\n' "$PIN_FILE" >&2
    exit 2
fi
# shellcheck source=pcgen-oracle-pin.env
. "$PIN_FILE"

# ---------------------------------------------------------------------------
# Options
# ---------------------------------------------------------------------------

JOBS=2
MODE=full
SHOW_ACTUALS=0
ONLY_STAGES=()
RELEASE=0
DATA_CHANGED=0
PLAN=0
ARGS=("$@")

# Stage sets. `quick` is everything that does not build the ~490-binary root
# sweep or run clippy over the whole tree — on a 4-core box those two dominate.
# `preflight-disk` is first in BOTH sets deliberately: disk exhaustion is this
# repo's #2 recorded incident class (docs/retro/tranche-7-retrospective.md
# §4.1, 5 of 34) and a ~490-binary root-full build is exactly what tips a box
# over — it must fail loudly before that build starts, not be discovered by
# `ld terminated with signal 7 [Bus error]` partway through it.
ALL_STAGES=(preflight-disk preflight-oracle oracle-pin-selftest producer-selftest doneness-selftest package-name-guard-selftest package-name-guard name-terms slow-list-check doc-links-selftest doc-links test-inventory book-registry pi-redaction-selftest provenance-selftest reachability-audit-selftest reachability-audit groundtruth-guard-selftest supersession-gate-selftest shape-coverage-standing-gate-selftest shape-coverage-standing-gate cycle-scope-gate-selftest missing-engine-tables corpus-bundle tauri-resources-tracked pcgen-residue-gate crate-wall token-coverage-selftest token-coverage pi-sweep declared-pi-audit audit-selftest reclaim-selftest driver-selftest corpus-sweep-selftest corpus-trap-audit-selftest root-lib root-full ingest-full packs-full desktop slow corpus-sweep sheet-rules-check sf-sheet-rules-check rules-schema-check corpus-trap-audit supersession-gate frontend-install frontend-test frontend-typecheck clippy class-dump class-census)
QUICK_STAGES=(preflight-disk preflight-oracle oracle-pin-selftest producer-selftest doneness-selftest package-name-guard-selftest package-name-guard name-terms slow-list-check doc-links-selftest doc-links test-inventory book-registry pi-redaction-selftest provenance-selftest reachability-audit-selftest reachability-audit groundtruth-guard-selftest supersession-gate-selftest shape-coverage-standing-gate-selftest shape-coverage-standing-gate cycle-scope-gate-selftest missing-engine-tables corpus-bundle tauri-resources-tracked pcgen-residue-gate crate-wall token-coverage-selftest token-coverage pi-sweep declared-pi-audit audit-selftest reclaim-selftest driver-selftest corpus-sweep-selftest corpus-trap-audit-selftest root-lib frontend-install frontend-test frontend-typecheck class-dump class-census)

usage() {
    sed -n '3,51p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --quick)        MODE=quick ;;
        --local)        ;;  # handled above: run here, not through the test door
        --data-changed) DATA_CHANGED=1 ;;  # set above, before the door
        --data-unchanged) DATA_CHANGED=0 ;;
        --plan)         PLAN=1 ;;
        --full)         MODE=full ;;
        --release)      RELEASE=1 ;;
        --show-actuals) SHOW_ACTUALS=1 ;;
        --only)
            [[ $# -ge 2 ]] || { printf 'verify.sh: --only needs a stage name\n' >&2; exit 2; }
            ONLY_STAGES+=("$2"); shift ;;
        -j)
            [[ $# -ge 2 ]] || { printf 'verify.sh: -j needs a number\n' >&2; exit 2; }
            JOBS="$2"; shift ;;
        --list)
            printf 'stage                full  quick\n'
            for stage in "${ALL_STAGES[@]}"; do
                in_quick=no
                for q in "${QUICK_STAGES[@]}"; do [[ "$q" == "$stage" ]] && in_quick=yes; done
                printf '%-20s yes   %s\n' "$stage" "$in_quick"
            done
            printf '\nslow tier: tests marked #[ignore = "slow"], listed in scripts/slow-tier.tsv; skipped by a plain\n'
            printf 'cargo test, run by stage `slow` here and by the PR check. Run it alone: python3 scripts/slow_tier.py run\n'
            exit 0 ;;
        -h|--help)      usage; exit 0 ;;
        *)              printf 'verify.sh: unknown argument: %s\n' "$1" >&2; exit 2 ;;
    esac
    shift
done

if [[ ${#ONLY_STAGES[@]} -gt 0 ]]; then
    SELECTED=("${ONLY_STAGES[@]}")
    for stage in "${SELECTED[@]}"; do
        known=no
        for s in "${ALL_STAGES[@]}"; do [[ "$s" == "$stage" ]] && known=yes; done
        [[ "$known" == yes ]] || { printf 'verify.sh: unknown stage: %s (see --list)\n' "$stage" >&2; exit 2; }
    done
elif [[ "$MODE" == quick ]]; then
    SELECTED=("${QUICK_STAGES[@]}")
    (( DATA_CHANGED )) && SELECTED+=(corpus-sweep sheet-rules-check sf-sheet-rules-check)
else
    SELECTED=("${ALL_STAGES[@]}")
fi
if (( PLAN )); then
    printf '%s\n' "${SELECTED[@]}"
    exit 0
fi

# ---------------------------------------------------------------------------
# Release check and build folder guard (see BUILD FOLDER GUARD above)
# ---------------------------------------------------------------------------

refuse() { printf 'verify.sh: %s\n' "$1" >&2; exit 2; }
HERE=$(cd -- "$REPO_ROOT" && pwd -P)

if (( RELEASE )); then
    main_checkout=$(dirname -- "$(git -C "$REPO_ROOT" rev-parse --path-format=absolute --git-common-dir)")
    RELEASE_TREE=${VERIFY_RELEASE_TREE:-$main_checkout/.worktrees/release-check}
    export CARGO_TARGET_DIR=${VERIFY_RELEASE_TARGET_DIR:-$HOME/cargo-target/release-check}
    mkdir -p "$CARGO_TARGET_DIR"
    exec 9>"$CARGO_TARGET_DIR/.release-check.lock"
    flock -n 9 || refuse "another release check holds $CARGO_TARGET_DIR; wait for it"
    if [[ "$HERE" != "$(cd -- "$RELEASE_TREE" 2>/dev/null && pwd -P)" ]]; then
        [[ -z "$(git -C "$REPO_ROOT" status --porcelain)" ]] \
            || refuse "the release check runs a commit; $REPO_ROOT has uncommitted changes"
        sha=$(git -C "$REPO_ROOT" rev-parse HEAD)
        if [[ -d "$RELEASE_TREE" ]]; then
            [[ -z "$(git -C "$RELEASE_TREE" status --porcelain)" ]] \
                || refuse "the release tree $RELEASE_TREE has uncommitted changes; nothing but the release check writes there"
            git -C "$RELEASE_TREE" checkout -q --detach "$sha" || refuse "could not check out $sha in $RELEASE_TREE"
        else
            git -C "$REPO_ROOT" worktree add -q --detach "$RELEASE_TREE" "$sha" \
                || refuse "could not create the release tree $RELEASE_TREE"
        fi
        # fd 9 (the lock) stays open across exec; the commit's own verify.sh runs the check.
        # Its retro events go to the caller's tree: one written in the release tree dirties it and the next check refuses.
        export RETRO_EVENTS_DIR=${RETRO_EVENTS_DIR:-$HERE/docs/retro/events}
        exec bash "$RELEASE_TREE/scripts/verify.sh" "${ARGS[@]}"
    fi
fi

if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
    stamp="$CARGO_TARGET_DIR/.source-tree"
    if [[ -f "$stamp" && "$(<"$stamp")" != "$HERE" ]]; then
        refuse "build folder $CARGO_TARGET_DIR was last used by $(<"$stamp"), not $HERE; give this tree its own CARGO_TARGET_DIR (or delete the folder)"
    fi
    mkdir -p "$CARGO_TARGET_DIR" && printf '%s\n' "$HERE" >"$stamp"
fi

# ---------------------------------------------------------------------------
# Logs
#
# A worktree-unique scratch dir so concurrent agents on sibling worktrees never
# read each other's logs. Kept on failure so the real output is inspectable;
# the path is always printed.
# ---------------------------------------------------------------------------

LOG_DIR=${VERIFY_LOG_DIR:-$(mktemp -d "${TMPDIR:-/tmp}/codex-verify-XXXXXX")}
mkdir -p "$LOG_DIR"

# ---------------------------------------------------------------------------
# Reporting
# ---------------------------------------------------------------------------

PASS_NAMES=()
FAIL_NAMES=()
declare -a NOTES=()
declare -a ACTUALS=()

note()   { NOTES+=("$1"); }
actual() { ACTUALS+=("$1"); }

say() { printf '%s\n' "$*"; }
hr()  { printf -- '---------------------------------------------------------------\n'; }

stage_start() {
    hr
    printf '==> %s\n' "$1"
}

stage_pass() { PASS_NAMES+=("$1"); printf '    PASS  %s%s\n' "$1" "${2:+  ($2)}"; }
stage_fail() {
    local why="${2:-}"
    # A stage whose cargo never started for want of a slot says so by name: it is not a test failure.
    if compgen -G "$CARGO_SLOT_MARK*" >/dev/null; then
        rm -f -- "$CARGO_SLOT_MARK"*
        SLOT_WAIT_NAMES+=("$1")
        why="cargo slot wait ran out: ${RUN_TESTS_MAX_CARGO:-3} or more other cargo processes ran on this machine for the whole wait; not a test failure, run the stage again${why:+ — $why}"
    fi
    FAIL_NAMES+=("$1"); printf '    FAIL  %s%s\n' "$1" "${why:+  ($why)}"
}

# ---------------------------------------------------------------------------
# The cargo limit inside a run
# ---------------------------------------------------------------------------
# The door (scripts/run_tests.sh) lets a run start on a box with a free slot. Between two stages the run
# holds no cargo process, so another lane takes the slot and the next stage was one process too many (retro
# key cargo-limit). So every cargo start of this run goes through the stand-in of scripts/compile-cache.sh,
# first on PATH: a stage's own, the shard tool's, a script's (slow_tier.py). It waits for a slot on this
# machine (a test guest or a CI runner counts its own processes), and when the wait runs out it leaves
# $CARGO_SLOT_MARK and exits 75 without starting. A wait cut short from outside (a stage's `timeout`) leaves
# its `.waiting` file, which stage_fail reads as the same thing.
SLOT_WAIT_NAMES=()
export CARGO_SLOT_MARK="$LOG_DIR/cargo-slot-wait-ran-out"
cargo_slot_standin "$LOG_DIR/bin" && export PATH="$LOG_DIR/bin:$PATH"

# Sums cargo's `test result: ok. N passed;` lines in a log.
# Pure log parsing — never consulted to decide pass/fail on its own.
count_passed() {
    awk '/^test result:/ { for (i = 1; i <= NF; i++) if ($(i+1) == "passed;") total += $i } END { print total + 0 }' "$1"
}

# Counts lines matching a pattern, ALWAYS emitting exactly one integer.
#
# `grep -c` prints its count and then exits 1 when the count is zero, so the
# obvious `$(grep -c ... || echo 0)` emits "0\n0" — two fields where the caller
# expects one. That silently truncated a `read` in this very script and left a
# clippy warning count empty, which then compared as 0 and passed. Non-numeric
# output is reported as the empty string so callers can tell "no matches" from
# "the count could not be taken" instead of conflating them as zero.
count_matching() {
    local pattern="$1" file="$2" n
    [[ -f "$file" ]] || { printf ''; return; }
    n=$(grep -c "$pattern" "$file" 2>/dev/null)
    if [[ "$n" =~ ^[0-9]+$ ]]; then
        printf '%s' "$n"
    else
        printf ''
    fi
}

# Counts the test binaries cargo actually executed: distinct `Running` lines, since a shard re-run of failed
# tests (release check) prints its binary's line again.
count_running() {
    awk '/^[[:space:]]*Running / && !seen[$0]++ { n++ } END { print n + 0 }' "$1" 2>/dev/null || printf '0'
}

# Runs `cargo test <args>` in <dir>, output to <log>. The release check runs it as resumable shards.
cargo_suite() {
    local log="$1" dir="$2" stage="$3"; shift 3
    if (( RELEASE )); then
        ( cd "$dir" && exec python3 "$REPO_ROOT/scripts/cargo_shards.py" --state "$CARGO_TARGET_DIR/shards/$stage" -- "$@" ) >"$log" 2>&1
    else
        ( cd "$dir" && exec cargo test "$@" ) >"$log" 2>&1
    fi
}

# Enforces a FLOOR. Passing when actual >= baseline; notes a stale baseline
# when actual > baseline so the recorded number gets updated deliberately.
check_floor() {
    local label="$1" actual_n="$2" baseline_n="$3" var="$4"
    actual "$var=$actual_n"
    if (( actual_n < baseline_n )); then
        printf '    %s: %s, baseline floor is %s — tests were LOST\n' "$label" "$actual_n" "$baseline_n"
        return 1
    fi
    if (( actual_n > baseline_n )); then
        note "$var baseline is stale: $baseline_n recorded, $actual_n measured. Update $BASELINES_FILE."
    fi
    return 0
}

# ---------------------------------------------------------------------------
# Stage: preflight-disk
#
# Fires FIRST in both stage sets, before any build starts. `root-full` builds
# ~490 test binaries and is exactly what has repeatedly tipped this box over
# (docs/retro/tranche-7-retrospective.md §4.1: `/tmp` tmpfs at 91% -> `ld
# terminated with signal 7 [Bus error]`; `/` at 91%, 98%, 98%; `/home` at
# 100%, 0 bytes available). The disk-pressure event this script already emits
# at the very end (`emit_disk_pressure_event` below) only ever *records* that
# after the fact — it cannot stop a build already in flight from failing on
# ENOSPC/SIGBUS partway through. This stage is the check that runs before any
# of that time is spent, checking both the repo's own filesystem and the
# filesystem the scratch log dir lives on (mktemp defaults to /tmp, a
# tmpfs — the exact partition that hit 91% and produced the Bus error above).
# ---------------------------------------------------------------------------

PREFLIGHT_DISK_MIN_FREE_GB=${PREFLIGHT_DISK_MIN_FREE_GB:-20}
PREFLIGHT_DISK_MAX_PERCENT=${PREFLIGHT_DISK_MAX_PERCENT:-90}

# Prints "used_pct avail_kb mount" for the filesystem containing `path`, or
# nothing if `df` can't be read. Never piped to the caller's exit-status path.
df_stats_for() {
    local path="$1" line
    line=$(df -Pk "$path" 2>/dev/null | awk 'NR==2 { gsub(/%/, "", $5); print $5, $4, $6 }')
    printf '%s' "$line"
}

check_disk_budget() {
    local label="$1" path="$2" used avail_kb mount avail_gb
    read -r used avail_kb mount < <(df_stats_for "$path")
    if [[ ! "$used" =~ ^[0-9]+$ || ! "$avail_kb" =~ ^[0-9]+$ ]]; then
        printf '    %s (%s, mounted at %s): could not read df output — skipping this check\n' \
            "$label" "$path" "${mount:-?}"
        return 0
    fi
    avail_gb=$(( avail_kb / 1024 / 1024 ))
    printf '    %s (%s, mounted at %s): %s%% used, %sG available\n' \
        "$label" "$path" "$mount" "$used" "$avail_gb"
    if (( used >= PREFLIGHT_DISK_MAX_PERCENT || avail_gb < PREFLIGHT_DISK_MIN_FREE_GB )); then
        return 1
    fi
    return 0
}

run_preflight_disk() {
    stage_start "preflight-disk — disk budget check before any build starts"
    local ok=0

    check_disk_budget "repo filesystem" "$REPO_ROOT" || ok=1
    # LOG_DIR (see "Logs" above) is already created by the time any stage
    # runs — check the filesystem it actually landed on, which is /tmp by
    # default (a tmpfs, and the exact partition that hit 91% and produced
    # the Bus error this stage exists to head off).
    check_disk_budget "scratch-log filesystem" "$LOG_DIR" || ok=1

    if (( ok != 0 )); then
        printf '    FAIL: disk budget below floor (max %s%% used, min %sG free).\n' \
            "$PREFLIGHT_DISK_MAX_PERCENT" "$PREFLIGHT_DISK_MIN_FREE_GB"
        printf '    A full sweep builds ~490 test binaries and needs real headroom; this is\n'
        printf '    exactly the condition that produced "ld terminated with signal 7 [Bus\n'
        printf '    error]" and aborted builds in this repo before (the tranche 7 retrospective
'
        printf '    §4.1). Reclaim space before re-running:\n'
        printf '        scripts/reclaim.sh --apply\n'
        printf '    (dry-run first with no flags to see what it would remove). Override the\n'
        printf '    floor deliberately with PREFLIGHT_DISK_MIN_FREE_GB / PREFLIGHT_DISK_MAX_PERCENT\n'
        printf '    if this box'"'"'s real headroom is genuinely different.\n'
        stage_fail preflight-disk "below the disk budget floor — see scripts/reclaim.sh"
        return
    fi
    stage_pass preflight-disk "disk budget OK"
}

# ---------------------------------------------------------------------------
# Stage: preflight-oracle
#
# Runs `scripts/fetch-pcgen-oracle.sh --check` — never touches the network.
# The `corpus-sweep` stage below already sha256-checks every CITED corpus
# file, but only in the FULL gate, only after a cargo build, and it names
# what changed rather than what to run to fix it. This stage is the cheap,
# build-free, whole-cone check that runs first and prints the exact fetch
# command when the oracle is absent or off-pin — placed in BOTH stage sets
# (right after preflight-disk) because a `--quick` run with no
# `PCGEN_CORPUS_ROOT` set does not fail today: corpus-gated tests print
# `skipping: no PCGEN_CORPUS_ROOT...` and pass (e.g. `tests/lst_equipment_parser.rs:501`),
# so a corpus-less quick run is a weaker green with nothing saying so.
# ---------------------------------------------------------------------------

run_preflight_oracle() {
    stage_start "preflight-oracle — scripts/fetch-pcgen-oracle.sh --check"
    local log="$LOG_DIR/preflight-oracle.log"

    ( cd "$REPO_ROOT" && exec bash scripts/fetch-pcgen-oracle.sh --check ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        printf '    FAIL: the PCGen oracle is absent or off-pin. Remediation from the log:\n'
        sed 's/^/        /' "$log"
        stage_fail preflight-oracle "exit $status — $log"
        return
    fi

    # Exit 0 without the OK token means the script took a path nobody
    # intended — the same "exit 0 without CLEAN" guard corpus-sweep and
    # pi-sweep already carry.
    if ! grep -q '^pcgen-oracle: OK' "$log"; then
        stage_fail preflight-oracle "exited 0 without the pcgen-oracle: OK token — $log"
        return
    fi

    # Starfinder cone (SD-37 E0.1): the fetch script's own probe already
    # fails --check on a missing SF cone; this is a second, independent
    # implementation of the same check, so a regression in the probe cannot
    # turn the stage green. Only demanded when the pin names the SF paths.
    local sf_root
    sf_root=$(sed -n 's/^export PCGEN_REPO_DIR=//p' "$log" | tail -1)
    if grep -q '^PCGEN_ORACLE_SPARSE_PATHS=.*data/starfinder' "$REPO_ROOT/scripts/pcgen-oracle-pin.env"; then
        if [[ -z "$sf_root" || ! -f "$sf_root/data/starfinder/paizo/core/_starfinder_core_rulebook.pcc" || ! -d "$sf_root/system/gameModes/Starfinder" ]]; then
            printf '    FAIL: the pin names the Starfinder cone but %s lacks data/starfinder/paizo/core/_starfinder_core_rulebook.pcc or system/gameModes/Starfinder\n' "${sf_root:-<unresolved>}"
            stage_fail preflight-oracle "Starfinder cone missing from the oracle checkout — $log"
            return
        fi
        actual "Starfinder cone present (core .pcc + game mode)"
    fi

    local sha
    sha=$(sed -n 's/^pcgen-oracle: OK \([0-9a-f]*\).*$/\1/p' "$log" | tail -1)
    actual "PCGEN_ORACLE_SHA=${sha:-unknown}"

    stage_pass preflight-oracle "oracle at pin ${sha:-$PCGEN_ORACLE_SHA}"
}

# ---------------------------------------------------------------------------
# Stage: oracle-pin-selftest
#
# Mirrors corpus-sweep-selftest verbatim: runs
# scripts/tests/test_fetch_pcgen_oracle.sh, the detection self-test for
# fetch-pcgen-oracle.sh. Cheap — a git init in mktemp, no build, no real
# network — and it never reads the real PCGen checkout.
# ---------------------------------------------------------------------------

run_oracle_pin_selftest() {
    stage_start "oracle-pin-selftest — scripts/tests/test_fetch_pcgen_oracle.sh"
    local log="$LOG_DIR/oracle-pin-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_fetch_pcgen_oracle.sh"

    if [[ ! -f "$script" ]]; then
        stage_fail oracle-pin-selftest "self-test script missing at scripts/tests/test_fetch_pcgen_oracle.sh"
        return
    fi

    bash "$script" >"$log" 2>&1
    local status=$?

    local tally
    tally=$(sed -n 's/^passed: \([0-9]*\)  failed: \([0-9]*\)$/\1 passed, \2 failed/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail oracle-pin-selftest "self-test exit $status${tally:+; $tally} — $log"
        return
    fi

    # A self-test that discovers no cases proves nothing — the same guard
    # every other selftest stage in this script carries.
    local passed
    passed=$(sed -n 's/^passed: \([0-9]*\).*$/\1/p' "$log" | tail -1)
    if [[ -z "$passed" || "$passed" -eq 0 ]]; then
        stage_fail oracle-pin-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass oracle-pin-selftest "${tally:-$passed cases passed}"
}

# ---------------------------------------------------------------------------
# Stage: producer-selftest
#
# Runs `python3 -m unittest scripts/tests/test_pf1e_dashboard_producer.py` --
# the doneness-verdict-table self-test (launch-readiness remediation Step
# 4D, blocker B6). Grids `WIRING_CLASS_VALUES x` the generator's own status
# vocabulary over a fabricated document and asserts nothing lands in
# `doneness_unmapped`, plus the specific `(ambiguous, literal-/fixture-
# verified) -> held` and `(static, literal-verified) -> done` rulings. Cheap
# (stdlib unittest, no build, no network, a temp file per test) — placed in
# BOTH stage sets next to oracle-pin-selftest/corpus-sweep-selftest, the
# same "self-test for a table that raises on purpose deserves its own gate"
# reasoning those two carry.
# ---------------------------------------------------------------------------

run_producer_selftest() {
    stage_start "producer-selftest — python3 -m unittest scripts/tests/test_pf1e_dashboard_producer.py"
    local log="$LOG_DIR/producer-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_pf1e_dashboard_producer.py"

    if [[ ! -f "$script" ]]; then
        stage_fail producer-selftest "self-test script missing at scripts/tests/test_pf1e_dashboard_producer.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    # unittest's own summary line, e.g. "Ran 5 tests in 0.010s" -- parsed the
    # same way the bash selftests parse their own "passed: N  failed: M"
    # tally, so a run that silently discovered 0 tests (a bad import path, a
    # renamed TestCase) is caught the same way as those stages' "0 cases ran"
    # guard, not read as a vacuous pass.
    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail producer-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail producer-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass producer-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: doneness-selftest
#
# Runs `python3 -m unittest scripts/tests/test_doneness.py` -- SD-36 D3
# extracted `scripts/observer/doneness.py`'s doneness_verdict/EXCLUDED_BOOKS
# out of the producer so `coverage_ledger.py` no longer needs the whole
# 5,000+-line file; this self-test proves the extraction stays
# byte-identical to the producer's own copy across every (wiring_class,
# status, kind) combination both modules define. Cheap (Python, no build,
# no network) -- in BOTH stage sets.
# ---------------------------------------------------------------------------

run_doneness_selftest() {
    stage_start "doneness-selftest — python3 -m unittest scripts/tests/test_doneness.py"
    local log="$LOG_DIR/doneness-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_doneness.py"

    if [[ ! -f "$script" ]]; then
        stage_fail doneness-selftest "self-test script missing at scripts/tests/test_doneness.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail doneness-selftest "self-test exit $status${ran:+; ran $ran} — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail doneness-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass doneness-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: package-name-guard-selftest
#
# Selftest for scripts/package_name_guard.py, the count-only guard on package
# names and package paths in code outside comments and in names
# (STC-44 E0.3, decisions.md section 9). One fixture per language; a fixture
# with the name only in a comment must count 0. Python, no build, no network:
# in BOTH stage sets. The ratchet itself is the next stage, package-name-guard.
# ---------------------------------------------------------------------------

run_package_name_guard_selftest() {
    stage_start "package-name-guard-selftest — python3 -m unittest scripts/tests/test_package_name_guard.py"
    local log="$LOG_DIR/package-name-guard-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_package_name_guard.py"

    if [[ ! -f "$script" ]]; then
        stage_fail package-name-guard-selftest "self-test script missing at scripts/tests/test_package_name_guard.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail package-name-guard-selftest "self-test exit $status${ran:+; ran $ran} — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail package-name-guard-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass package-name-guard-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: name-terms
#
# The name guard (STC-46 E0.1, decisions.md D-8): no third-party game name in
# the pack path's new folders (scripts/name_term_guard.py NEW_FOLDERS; a missing
# folder is skipped). scripts/name_term_hashes.txt holds SHA-256 hashes, never
# the words. Its self-test runs first. Python, no build: in BOTH stage sets.
# ---------------------------------------------------------------------------

run_name_terms() {
    stage_start "name-terms — python3 scripts/name_term_guard.py"
    local log="$LOG_DIR/name-terms.log"
    ( cd "$REPO_ROOT" && python3 -m unittest scripts/tests/test_name_term_guard.py \
        && python3 scripts/name_term_guard.py ) >"$log" 2>&1
    local status=$?
    if (( status != 0 )); then
        stage_fail name-terms "exit $status; $(grep -E '^(FAIL|Error)' "$log" | head -1) — $log"
        return
    fi
    stage_pass name-terms "$(tail -1 "$log")"
}

# ---------------------------------------------------------------------------
# Stage: slow-list-check
#
# A test marked #[ignore = "slow"] with no row in scripts/slow-tier.tsv (or a
# row with no marked test) cannot land: the full gate's `slow` stage would
# run nothing for it. Python + git grep, no cargo: in BOTH stage sets. Its
# self-test (a fixture tree holding an unlisted slow test must fail) is in
# scripts/tests/test_slow_tier.py and runs first, with the test picker's tests
# (scripts/tests/test_affected_tests.py, Python and git only), the brief checker's and the merge script's
# (scripts/tests/test_brief_check.py, test_merge_pr.py: fake trees and fake gh/git, no network).
# ---------------------------------------------------------------------------

run_slow_list_check() {
    stage_start "slow-list-check — python3 scripts/slow_tier.py check"
    local log="$LOG_DIR/slow-list-check.log"
    ( cd "$REPO_ROOT" && python3 -m unittest scripts/tests/test_slow_tier.py scripts/tests/test_affected_tests.py \
        scripts/tests/test_brief_check.py \
        scripts/tests/test_merge_pr.py && python3 scripts/slow_tier.py check ) >"$log" 2>&1
    local status=$?
    if (( status != 0 )); then
        stage_fail slow-list-check "exit $status; $(grep -vE '^(\.|-|Ran|OK|$)' "$log" | head -1) — $log"
        return
    fi
    stage_pass slow-list-check "$(tail -1 "$log")"
}

# ---------------------------------------------------------------------------
# Stage: package-name-guard
#
# The ratchet (STC-44 E4.1): fails when any class of package names in code
# rises above scripts/package_name_guard_baseline.json. A fall passes; lower the
# baseline in the same commit. Python, no build: in BOTH stage sets. The PR
# check runs the same command (.github/workflows/pr-tests.yml, job changes).
# ---------------------------------------------------------------------------

run_package_name_guard() {
    stage_start "package-name-guard — python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json"
    local log="$LOG_DIR/package-name-guard.log"

    ( cd "$REPO_ROOT" && exec python3 scripts/package_name_guard.py \
        --baseline scripts/package_name_guard_baseline.json ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        stage_fail package-name-guard "$(grep -E '^FAIL|Error' "$log" | head -1) (exit $status) — $log"
        return
    fi
    stage_pass package-name-guard "no class rose above the baseline"
}

# ---------------------------------------------------------------------------
# Stage: doc-links-selftest, doc-links
#
# Every relative link in a tracked docs/**/*.md resolves to a tracked file or
# folder (scripts/check_doc_links.py, STC-44 E4.4). The selftest runs first;
# then the check on this tree. Python, no build, no network: in BOTH stage sets.
# ---------------------------------------------------------------------------

run_doc_links_selftest() {
    stage_start "doc-links-selftest — python3 -m unittest scripts/tests/test_check_doc_links.py"
    local log="$LOG_DIR/doc-links-selftest.log"

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v scripts/tests/test_check_doc_links.py ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail doc-links-selftest "self-test exit $status${ran:+; ran $ran} — $log"
        return
    fi
    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail doc-links-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi
    stage_pass doc-links-selftest "$ran cases passed"
}

run_doc_links() {
    stage_start "doc-links — python3 scripts/check_doc_links.py"
    local log="$LOG_DIR/doc-links.log"

    ( cd "$REPO_ROOT" && exec python3 scripts/check_doc_links.py --repo-root . ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        stage_fail doc-links "$(tail -1 "$log"); first: $(head -1 "$log") (exit $status) — $log"
        return
    fi
    stage_pass doc-links "$(tail -1 "$log")"
}

# ---------------------------------------------------------------------------
# Stage: test-inventory
#
# Every test unit is a row of docs/testing/test-inventory.tsv and every row's
# file is still a test unit; the .md is rendered from the .tsv. Runs the
# selftest (scripts/tests/test_test_inventory.py) first, then the check on this
# tree. Python, no build, no network: in BOTH stage sets.
# ---------------------------------------------------------------------------

run_test_inventory() {
    stage_start "test-inventory — scripts/test_inventory.py selftest, then check"
    local log="$LOG_DIR/test-inventory.log"

    ( cd "$REPO_ROOT" && python3 -m unittest -v scripts/tests/test_test_inventory.py \
        && exec python3 scripts/test_inventory.py check ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail test-inventory "exit $status${ran:+; selftest ran $ran} — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail test-inventory "0 selftest cases ran — $log"
        return
    fi

    stage_pass test-inventory "$ran selftest cases; $(tail -1 "$log")"
}

# ---------------------------------------------------------------------------
# Stage: book-registry
#
# The per-book registration lists (the book table, the RuleSetId variants, the
# catalog chains and registry lines, the generator tables) are generated from
# data/corpus/*/book.json by scripts/book_registry.py. Runs its selftest, then
# --check: a list whose block differs from what the manifests render fails.
# Python, no build, no network: in BOTH stage sets.
# ---------------------------------------------------------------------------

run_book_registry() {
    stage_start "book-registry — scripts/book_registry.py selftest, then --check"
    local log="$LOG_DIR/book-registry.log"

    ( cd "$REPO_ROOT" && python3 -m unittest -v scripts/tests/test_book_registry.py \
        && exec python3 scripts/book_registry.py --check ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        stage_fail book-registry "exit $status; $(grep -m1 -E 'stale|FAIL|Error' "$log") — $log"
        return
    fi
    stage_pass book-registry "$(tail -1 "$log")"
}

# ---------------------------------------------------------------------------
# Stage: pi-redaction-selftest
#
# Runs `python3 -m unittest scripts/tests/test_pi_redaction.py` -- the
# self-test for `scripts/observer/pi_redaction.py`, Decision 12's declared-PI
# oracle reader (SD31-D14-PROV-001, 2026-08-17: "withhold the name, keep the
# row"). Builds scratch pcgen-shaped fixtures (never the real pinned oracle,
# same posture `groundtruth-guard-selftest` already takes) and mutation-proves
# the core reader, the ambiguous-name exclusion (a bare word declared PI in
# one book must not flag an unrelated non-PI record sharing that word
# elsewhere -- the real false positive this cycle found: an unrelated
# Spycraft "Teleport" ritual colliding with the Core Rulebook's ordinary
# "Teleport" spell), and the exact-match leak scanner/redactor
# `site-dashboard-pi-gate` and the producer both depend on. Cheap (stdlib
# unittest, no build, no network) -- placed in BOTH stage sets next to
# `producer-selftest`, same "self-test for a screen that raises on purpose
# deserves its own gate" reasoning.
# ---------------------------------------------------------------------------

run_pi_redaction_selftest() {
    stage_start "pi-redaction-selftest — python3 -m unittest scripts/tests/test_pi_redaction.py"
    local log="$LOG_DIR/pi-redaction-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_pi_redaction.py"

    if [[ ! -f "$script" ]]; then
        stage_fail pi-redaction-selftest "self-test script missing at scripts/tests/test_pi_redaction.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail pi-redaction-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail pi-redaction-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass pi-redaction-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: provenance-selftest
#
# Runs `python3 -m unittest scripts/tests/test_provenance.py` -- the
# self-test for `scripts/observer/provenance.py`, Decision 14's provenance
# schema (SD31-D14-PROV-001, 2026-08-17 CONFIRMED ruling). Proves each of
# the six gate invariants both passes on clean data and fails on
# deliberately broken data: totality, exactly-one-authoritative-pair,
# denominator = authoritative + variant (mutation-proven against the real
# anti-gaming shape -- widening DENOMINATOR_STATUSES to also count
# `duplicate` fails the test), packaging-artifact trending to zero,
# descoped-structural requiring a signature, and a provenance change moving
# zero doneness fields. THIS SCHEMA IS NOT APPLIED TO THE MANDATE
# DENOMINATOR THIS CYCLE (the Supersession Register rebuild has not landed
# and race attribution is frozen per `§13`'s amendment) -- this stage
# guards the schema/gate MACHINERY only. Cheap (stdlib unittest, no build,
# no network) -- placed in BOTH stage sets next to `pi-redaction-selftest`.
# ---------------------------------------------------------------------------

run_provenance_selftest() {
    stage_start "provenance-selftest — python3 -m unittest scripts/tests/test_provenance.py"
    local log="$LOG_DIR/provenance-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_provenance.py"

    if [[ ! -f "$script" ]]; then
        stage_fail provenance-selftest "self-test script missing at scripts/tests/test_provenance.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail provenance-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail provenance-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass provenance-selftest "$ran cases passed"
}
# ---------------------------------------------------------------------------
# Stage: reachability-audit-selftest
#
# Runs `python3 -m unittest scripts/tests/test_reachability_audit.py` --
# SD31-E0-F1's own self-test (`decisions.md §4`). Feeds
# `scripts/reachability_audit.py` a FABRICATED dead-end (a wiring_class/
# status pair `_doneness_verdict_uncapped()` has no rule for) and confirms
# it is both reported and fails the audit's own exit code, per "prove it can
# fail before it is trusted" (`SD-30 state-goals-and-lessons.md §3.1`).
# Cheap (stdlib unittest, no build, no network) -- placed in BOTH stage sets
# next to producer-selftest, the same self-test-for-a-table-that-raises-on-
# purpose reasoning that stage carries.
# ---------------------------------------------------------------------------

run_reachability_audit_selftest() {
    stage_start "reachability-audit-selftest — python3 -m unittest scripts/tests/test_reachability_audit.py"
    local log="$LOG_DIR/reachability-audit-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_reachability_audit.py"

    if [[ ! -f "$script" ]]; then
        stage_fail reachability-audit-selftest "self-test script missing at scripts/tests/test_reachability_audit.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail reachability-audit-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail reachability-audit-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass reachability-audit-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: groundtruth-guard-selftest
#
# Runs `python3 -m unittest scripts/tests/test_ground_truth_evidence_guard.py
# scripts/tests/test_sample_ground_truth_units.py` -- the self-tests for
# `scripts/ground_truth_evidence_guard.py` and
# `scripts/sample_ground_truth_units.py` (SD31-E2-F1-002). Adversarial
# review Finding 14 (`SD31-W2-INTEGRATE-001`): ~800 lines of new Python
# shipped with no gate coverage at all. The guard's own LIVE run against
# the real ground-truth sample is deliberately kept OUT of this gate --
# `OPEN-ISSUES.md` rows 14/15 -- because it currently reds on the
# untouched-45 residual this cycle was barred from repairing, and
# `verify.sh` has only two stage tiers (no "registered but not default").
# The SELF-TESTS carry no such dependency (a hermetic fake corpus tree
# under a temp dir, same pattern as producer-selftest/
# reachability-audit-selftest above) and pass right now, so wiring them in
# is zero-risk. Cheap (stdlib unittest, no build, no network).
# ---------------------------------------------------------------------------

run_groundtruth_guard_selftest() {
    stage_start "groundtruth-guard-selftest — python3 -m unittest scripts/tests/test_ground_truth_evidence_guard.py scripts/tests/test_sample_ground_truth_units.py"
    local log="$LOG_DIR/groundtruth-guard-selftest.log"
    local script1="$REPO_ROOT/scripts/tests/test_ground_truth_evidence_guard.py"
    local script2="$REPO_ROOT/scripts/tests/test_sample_ground_truth_units.py"

    if [[ ! -f "$script1" || ! -f "$script2" ]]; then
        stage_fail groundtruth-guard-selftest "self-test script(s) missing: $script1 / $script2"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script1" "$script2" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail groundtruth-guard-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail groundtruth-guard-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass groundtruth-guard-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: supersession-gate-selftest
#
# Runs `python3 -m unittest scripts/tests/test_supersession_register_gate.py`
# -- SD31-D10-REGISTER-001's own self-test. Decision 10 (`decisions.md`) is
# the FIRST authorization in this package to shrink the mandate denominator,
# and it is a standing rule a cycle may apply WITHOUT a per-entry operator
# signature (unlike the Structural Exclusion Register, `decisions.md §3`) --
# so this gate, not a signature, is the only thing protecting that number.
# This self-test seeds a bad entry of BOTH refusal shapes the card demands
# (two records that materially differ; a variant-line book with no
# `reprint_proof`) plus two structural ones (core_essentials on either side;
# backwards SOURCEDATE order) and confirms each is refused, then confirms a
# genuinely clean entry — and a variant-line entry carrying real
# `reprint_proof` — both pass. Hermetic (a tiny fake corpus tree under a
# temp dir, same pattern as reachability-audit-selftest/
# groundtruth-guard-selftest above), no oracle dependency. Cheap, in BOTH
# stage sets.
# ---------------------------------------------------------------------------

run_supersession_gate_selftest() {
    stage_start "supersession-gate-selftest — python3 -m unittest scripts/tests/test_supersession_register_gate.py"
    local log="$LOG_DIR/supersession-gate-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_supersession_register_gate.py"

    if [[ ! -f "$script" ]]; then
        stage_fail supersession-gate-selftest "self-test script missing at scripts/tests/test_supersession_register_gate.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail supersession-gate-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail supersession-gate-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass supersession-gate-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: shape-coverage-standing-gate-selftest
#
# Runs `python3 -m unittest scripts/tests/test_shape_coverage_standing_gate.py`
# -- SD-32 Gate 3's own self-test (card `gate-3-closure-invariant`,
# AT-32-G3-001/002/003). `scripts/shape_ledger.py`'s `classify_unit()`
# structurally always returns a family (falls through to F0/F8 rather than
# ever emitting an uncovered result), so on the real inventory
# `unclassified_count` can never organically go non-zero -- "prove it can
# fail before it is trusted" (`SD-30 state-goals-and-lessons.md §3.1`, the
# same discipline `reachability-audit-selftest` above applies) therefore
# feeds the gate a FABRICATED uncovered row and a fabricated pile mismatch
# and confirms both are reported and fail the gate's own exit code, plus
# confirms the fail-closed-on-empty-predicate path (AT-32-G3-002). Cheap
# (stdlib unittest, no build, no network) -- placed in BOTH stage sets next
# to supersession-gate-selftest, the same self-test-for-a-gate-that-raises-
# on-purpose reasoning that stage carries.
# ---------------------------------------------------------------------------

run_shape_coverage_standing_gate_selftest() {
    stage_start "shape-coverage-standing-gate-selftest — python3 -m unittest scripts/tests/test_shape_coverage_standing_gate.py"
    local log="$LOG_DIR/shape-coverage-standing-gate-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_shape_coverage_standing_gate.py"

    if [[ ! -f "$script" ]]; then
        stage_fail shape-coverage-standing-gate-selftest "self-test script missing at scripts/tests/test_shape_coverage_standing_gate.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail shape-coverage-standing-gate-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail shape-coverage-standing-gate-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass shape-coverage-standing-gate-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: shape-coverage-standing-gate
#
# Runs `scripts/shape_coverage_standing_gate.py` against the live
# `docs/work-inventory.json` and `data/corpus/` -- SD-32's Gate 3 closure
# invariant (AT-32-G3-001/002/003, `decisions.md` Decision 1a). Re-derives
# the shape ledger fresh on every invocation (reusing
# `scripts/shape_ledger.py`'s classification rather than re-deriving them)
# and fails when either `unclassified_count` is non-zero (an object no
# named shape covers) or the per-family piles do not reconcile to the
# population considered (a `build_ledger` regression that silently drops
# rows) -- "sum the piles, always" (`workflow-instruction.md §9` standing
# lesson 5). Cheap (Python + JSON, no cargo build, no network) -- placed in
# BOTH stage sets next to reachability-audit, the same live-corpus-run-
# every-time reasoning that stage carries.
# ---------------------------------------------------------------------------

run_shape_coverage_standing_gate() {
    stage_start "shape-coverage-standing-gate — python3 scripts/shape_coverage_standing_gate.py"
    local log="$LOG_DIR/shape-coverage-standing-gate.log"
    local script="$REPO_ROOT/scripts/shape_coverage_standing_gate.py"

    if [[ ! -f "$script" ]]; then
        stage_fail shape-coverage-standing-gate "script missing at scripts/shape_coverage_standing_gate.py"
        return
    fi

    (
        cd "$REPO_ROOT" && exec python3 "$script" \
            --inventory "$REPO_ROOT/docs/work-inventory.json" \
            --corpus-root "$REPO_ROOT/data/corpus"
    ) >"$log" 2>&1
    local status=$?

    local population unclassified piles sha no_record budget_exceeded
    population=$(sed -n 's/^population (not-done units considered): \([0-9]*\)$/\1/p' "$log" | tail -1)
    unclassified=$(sed -n 's/^unclassified: \([0-9]*\)$/\1/p' "$log" | tail -1)
    piles=$(sed -n 's/^piles reconcile: \([A-Za-z]*\).*$/\1/p' "$log" | tail -1)
    no_record=$(sed -n 's/^join-status split.*no_record=\([0-9]*\)$/\1/p' "$log" | tail -1)
    budget_exceeded=$(sed -n 's/^.*exceeded: \([A-Za-z]*\)$/\1/p' "$log" | tail -1)
    sha=$(sed -n 's/^corpus SHA: \(.*\)$/\1/p' "$log" | tail -1)
    actual "SHAPE_COVERAGE_POPULATION=${population:-unknown}"
    actual "SHAPE_COVERAGE_NO_RECORD=${no_record:-unknown}"

    if (( status != 0 )); then
        stage_fail shape-coverage-standing-gate "population=${population:-?} unclassified=${unclassified:-?} piles_reconcile=${piles:-?} no_record=${no_record:-?} budget_exceeded=${budget_exceeded:-?} corpus_sha=${sha:-?} — $log"
        return
    fi

    stage_pass shape-coverage-standing-gate "population=${population:-?} unclassified=${unclassified:-?} no_record=${no_record:-?} corpus_sha=${sha:-?}"
}

# ---------------------------------------------------------------------------
# Stage: cycle-scope-gate-selftest
#
# Runs `python3 -m unittest scripts/tests/test_cycle_scope_gate.py` -- the
# batch floor's own self-test (SD-35 `AT-35-E1-001`, `decisions.md §2`).
# `scripts/cycle_scope_gate.py --min 500 <scope flags>` is the nonzero exit
# every SD-35 dispatch runs before touching anything; the three cases the
# criterion names are executed here against synthetic inventories (a 12-unit
# scope exits 1; a 500-unit scope exits 0; a 12-unit scope that is the whole
# remainder exits 0), plus the `--receipt` math (id-set moved into DONE,
# relabels, Rust lines from `git diff --numstat` on a throwaway repo, compile
# sessions from cargo fingerprint timestamps, the live-side PCGen count from
# `pcgen_residue_gate.py`). A floor that stops failing is the incident this
# stage exists to catch (`workflow-instruction.md §12` row 27). Cheap (stdlib
# unittest, no build, no network) -- placed in BOTH stage sets next to the
# other self-tests, the same prove-it-can-fail reasoning they carry.
# ---------------------------------------------------------------------------

run_cycle_scope_gate_selftest() {
    stage_start "cycle-scope-gate-selftest — python3 -m unittest scripts/tests/test_cycle_scope_gate.py"
    local log="$LOG_DIR/cycle-scope-gate-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_cycle_scope_gate.py"

    if [[ ! -f "$script" ]]; then
        stage_fail cycle-scope-gate-selftest "self-test script missing at scripts/tests/test_cycle_scope_gate.py"
        return
    fi
    if [[ ! -f "$REPO_ROOT/scripts/cycle_scope_gate.py" ]]; then
        stage_fail cycle-scope-gate-selftest "gate missing at scripts/cycle_scope_gate.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail cycle-scope-gate-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail cycle-scope-gate-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass cycle-scope-gate-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: missing-engine-tables
#
# Runs `scripts/missing_engine_tables.py --check` -- SD-34 `AT-34-E1-003`'s
# per-kind enumeration of bucket A ("engine has no table for this kind"),
# re-derived against the live (now frozen, SD-36 D3) inventory on every run.
# Fails on a bucket-A kind with no engine-surface citation
# (`UnknownKindError`). The CONTENT ANCHOR resolution this stage used to also
# require (SD-35 `AT-35-E1-002`, against `src/bin/v06_work_inventory.rs`) is
# retired along with that generator -- `engine_surface` in the written
# artifact is now a historical citation only; see the script's own module
# docstring. Cheap (Python + JSON, no build) -- in BOTH stage sets.
# ---------------------------------------------------------------------------

run_missing_engine_tables() {
    stage_start "missing-engine-tables — python3 scripts/missing_engine_tables.py --check"
    local log="$LOG_DIR/missing-engine-tables.log"
    local script="$REPO_ROOT/scripts/missing_engine_tables.py"

    if [[ ! -f "$script" ]]; then
        stage_fail missing-engine-tables "script missing at scripts/missing_engine_tables.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 "$script" --check ) >"$log" 2>&1
    local status=$?

    local population kinds unknown
    population=$(sed -n 's/^population=\([0-9]*\) kinds=[0-9]*$/\1/p' "$log" | tail -1)
    kinds=$(sed -n 's/^population=[0-9]* kinds=\([0-9]*\)$/\1/p' "$log" | tail -1)
    unknown=$(sed -n 's/^UNKNOWN_KIND: \(.*\)$/\1/p' "$log" | tail -1)
    actual "MISSING_ENGINE_TABLES_POPULATION=${population:-unknown}"

    if (( status != 0 )); then
        stage_fail missing-engine-tables "exit $status population=${population:-?} kinds=${kinds:-?}${unknown:+ — $unknown} — $log"
        return
    fi

    if [[ -z "$population" ]]; then
        stage_fail missing-engine-tables "exited 0 without printing a population — $log"
        return
    fi

    stage_pass missing-engine-tables "population=${population} kinds=${kinds:-?}"
}

# Stages denominator-gate and figure-provenance were archived with scripts/denominator_gate.py
# (archived-tests/INVENTORY.tsv; STC-44 decisions.md section 20, R1): their subject was closed
# packages' documents.

# ---------------------------------------------------------------------------
# Stage: corpus-bundle (SD-36 consolidation, corpus-bundle correctness follow-up / decisions.md §8)
#
# The Tauri bundle ships a SANITISED mirror of `data/corpus/`
# (`apps/desktop/src-tauri/resources/corpus_bundle/`, generated by
# `scripts/gen-corpus-bundle.mjs`) rather than the raw corpus, because the raw
# corpus carries PCGen ingest residue the pcgen-residue-gate stage below
# forbids on the shipped side (`decisions.md` §11, ruling B17). This stage
# proves the generator is a real, working build step, not merely present in
# git: it (re)runs it, requires non-empty output, and requires the residue
# gate to read the regenerated bundle as clean -- all BEFORE the general
# pcgen-residue-gate / crate-wall / desktop stages run, so a defect here is
# attributed to the bundle specifically rather than surfacing later as an
# unattributed residue-gate failure.
# ---------------------------------------------------------------------------

run_corpus_bundle() {
    stage_start "corpus-bundle — node scripts/gen-corpus-bundle.mjs, then 0 residue hits"
    local log="$LOG_DIR/corpus-bundle.log"
    local bundle_dir="$TAURI_DIR/resources/corpus_bundle"
    local script="$REPO_ROOT/scripts/gen-corpus-bundle.mjs"

    if [[ ! -f "$script" ]]; then
        stage_fail corpus-bundle "generator missing at scripts/gen-corpus-bundle.mjs"
        return
    fi
    if ! command -v node >/dev/null 2>&1; then
        stage_fail corpus-bundle "node not found on PATH -- required on every OS the release workflow builds on"
        return
    fi

    ( cd "$REPO_ROOT" && exec node "$script" ) >"$log" 2>&1
    local gen_status=$?
    if (( gen_status != 0 )); then
        stage_fail corpus-bundle "generator exited $gen_status — $log"
        return
    fi

    local copied
    copied=$(sed -n 's/^files_copied=\([0-9]*\).*/\1/p' "$log" | tail -1)
    if [[ ! "${copied:-}" =~ ^[1-9][0-9]*$ ]]; then
        stage_fail corpus-bundle "generator did not report a positive files_copied= count (got '${copied:-<none>}') — $log"
        return
    fi
    if [[ ! -d "$bundle_dir" ]]; then
        stage_fail corpus-bundle "generator ran but produced no directory at $bundle_dir"
        return
    fi

    # The generator's RESIDUE_PATTERNS array is a by-hand JS re-expression of
    # `pcgen_residue_gate.py`'s DATA_PATTERNS (there is no cross-language
    # import). Re-derive DATA_PATTERNS' own vocabulary directly from the
    # Python module and require every term to appear in the generator's
    # source text, so the two cannot silently drift apart.
    local sync_log="$LOG_DIR/corpus-bundle-pattern-sync.log"
    ( cd "$REPO_ROOT" && exec python3 - "$script" ) >"$sync_log" 2>&1 <<'PYEOF'
import re
import sys

sys.path.insert(0, "scripts")
import pcgen_residue_gate as gate  # noqa: E402

js_path = sys.argv[1]
with open(js_path, encoding="utf-8") as fh:
    js_source = fh.read()

missing = []
for name, pattern in gate.DATA_PATTERNS.items():
    # The identifying vocabulary term itself (strip regex metacharacters the
    # dict key already carries none of except the PRE[A-Z]+: family and the
    # JSON-key quoting, both handled by name below).
    if name.endswith(" (JSON key)"):
        term = name.split(" (JSON key)")[0].strip('"')
        needle = f'"{term}"'
    else:
        needle = name
    if needle not in js_source:
        missing.append(f"{name!r} (looked for {needle!r})")

if missing:
    print(f"missing_terms={len(missing)}")
    for m in missing:
        print(f"  {m}")
    sys.exit(1)
print(f"checked_terms={len(gate.DATA_PATTERNS)} verdict=PASS")
PYEOF
    local sync_status=$?
    if (( sync_status != 0 )); then
        stage_fail corpus-bundle "generator's RESIDUE_PATTERNS has drifted from pcgen_residue_gate.py's DATA_PATTERNS — $sync_log"
        return
    fi

    # Scoped, fast re-expression of `pcgen_residue_gate.py`'s DATA_PATTERNS
    # against ONLY the freshly generated bundle -- `awk`, not `grep -o`, per
    # the standing "derive counts with awk" rule (some harnesses shim `grep`
    # to ugrep, whose `-o` silently drops matches on large files).
    local residue_log="$LOG_DIR/corpus-bundle-residue.log"
    grep -rEc '\braw_tokens\b|\braw_bonus_chains\b|\bPcgenFormulaEvaluator\b|\brender_pcgen_desc\b|\bbonus_stack_reader\b|\bpre_tokens\b|\bBONUS:|\bDEFINE:|\bPRE[A-Z]+:|\bSAB:|\bDESC:|%CHOICE|%LIST|\bTYPE=' \
        "$bundle_dir" >"$residue_log" 2>/dev/null
    local scoped_hits
    scoped_hits=$(awk -F: '{sum += $NF} END {print sum + 0}' "$residue_log")

    # The standing, full-repo gate, re-run so this stage's own verdict agrees
    # with the shipped-data class the general pcgen-residue-gate stage scores
    # (`_scan_shipped_data`, driven by `tauri.conf.json`'s `bundle.resources`,
    # which already includes `corpus_bundle/`) -- two independent
    # measurements of the same "0 residue in what ships" claim.
    local gate_log="$LOG_DIR/corpus-bundle-full-residue.log"
    ( cd "$REPO_ROOT" && exec python3 scripts/pcgen_residue_gate.py --check --closure ) >"$gate_log" 2>&1
    local gate_status=$?
    local gate_verdict
    gate_verdict=$(grep -E '^live_files=[0-9]+ live_hits=[0-9]+ .*verdict=' "$gate_log" | tail -1)

    if (( scoped_hits != 0 )); then
        stage_fail corpus-bundle "scoped scan found $scoped_hits residue hit(s) directly under $bundle_dir — $residue_log"
        return
    fi
    if (( gate_status != 0 )) || [[ "$gate_verdict" != *verdict=PASS ]]; then
        stage_fail corpus-bundle "full residue gate did not pass after regenerating the bundle: ${gate_verdict:-exit $gate_status} — $gate_log"
        return
    fi

    stage_pass corpus-bundle "files_copied=$copied pattern_sync=ok scoped_residue_hits=0 full_gate=${gate_verdict}"
}

# ---------------------------------------------------------------------------
# Stage: tauri-resources-tracked (SD-36 consolidation, corpus-bundle correctness follow-up)
#
# The defect this stage exists to catch: commit 3e1a8f8d39 pointed
# `tauri.conf.json`'s `bundle.resources` at `resources/corpus_bundle/`, a
# path with ZERO git-tracked files under it (the directory itself was
# untracked). `tauri-build` resolves resource paths at build time, so a
# clean clone with no locally-generated bundle would fail to build, and CI
# would ship nothing -- and no existing stage checked that a declared
# resource path actually resolves to something a clean checkout has. This
# stage re-derives, for every key in `bundle.resources`, whether `git
# ls-files` finds at least one tracked file under it (a tracked `.gitkeep`
# counts, which is exactly the fix for the corpus-bundle case: the directory
# is gitignored except for that one file).
#
# SD-37 E6.1 (`decisions.md §7`): every game system's sheet-rule package root
# (`GameSystem::sheet_rules_relative` in `src/rules_core/game_system.rs`, read
# here, never restated) must be a `bundle.resources` source that ships at the
# same relative path, so a packaged app's resource root carries each system's
# package. A system root missing from the bundle fails the stage.
# ---------------------------------------------------------------------------

run_tauri_resources_tracked() {
    stage_start "tauri-resources-tracked — every bundle.resources path, the sidecar source and the compiled-in print assets are git-tracked"
    local log="$LOG_DIR/tauri-resources-tracked.log"
    local conf="$TAURI_DIR/tauri.conf.json"

    if [[ ! -f "$conf" ]]; then
        stage_fail tauri-resources-tracked "tauri.conf.json missing at $conf"
        return
    fi

    python3 - "$TAURI_DIR" "$REPO_ROOT" "$conf" >"$log" 2>&1 <<'PYEOF'
import json
import os
import subprocess
import sys

tauri_dir, repo_root, conf_path = sys.argv[1], sys.argv[2], sys.argv[3]
with open(conf_path, encoding="utf-8") as fh:
    conf = json.load(fh)

resources = conf.get("bundle", {}).get("resources", {})
if isinstance(resources, list):
    resources = {r: r for r in resources}
if not resources:
    print("no bundle.resources entries found -- nothing to check")
    sys.exit(1)

problems = []
for key in sorted(resources):
    abs_src = os.path.normpath(os.path.join(tauri_dir, key))
    rel = os.path.relpath(abs_src, repo_root)
    out = subprocess.run(
        ["git", "-C", repo_root, "ls-files", "--", rel],
        capture_output=True, text=True, check=False,
    )
    tracked = [line for line in out.stdout.splitlines() if line.strip()]
    print(f"{key} -> {rel}: tracked_files={len(tracked)}")
    if not tracked:
        problems.append(f"{key} -> {rel} (0 git-tracked files)")

import re

game_system_rs = os.path.join(repo_root, "src/rules_core/game_system.rs")
with open(game_system_rs, encoding="utf-8") as fh:
    source = fh.read()
fn = re.search(r"fn sheet_rules_relative\(self\)[^{]*\{(.*?)\n    \}", source, re.S)
# Arms read `=> Some("<root>")`; `=> None` is a system with no sheet-rule package (Cyberpunk RED).
system_roots = re.findall(r'=>\s*Some\(\s*"([^"]+)"\s*\)', fn.group(1)) if fn else []
no_package = re.findall(r'(\w+)\s*=>\s*None\b', fn.group(1)) if fn else []
print(f"systems without a sheet-rule package: {', '.join(no_package) or 'none'}")
if not system_roots:
    print(f"no sheet_rules_relative arms read from {game_system_rs} -- cannot check")
    sys.exit(1)

bundled = {}
for key, target in resources.items():
    rel = os.path.relpath(os.path.normpath(os.path.join(tauri_dir, key)), repo_root)
    bundled[rel] = target.rstrip("/")
missing = []
for root in system_roots:
    target = bundled.get(root)
    print(f"system root {root}: bundled_as={target}")
    if target != root:
        missing.append(f"{root} (bundled as {target})")
if missing:
    problems.append("game-system sheet-rule roots not bundled at their own path: " + ", ".join(missing))

def tracked(rel):
    out = subprocess.run(["git", "-C", repo_root, "ls-files", "--error-unmatch", "--", rel],
                         capture_output=True, text=True, check=False)
    return out.returncode == 0

# `decisions.md §25`: the `.pcg` import sidecar is an `externalBin` named only in
# `tauri.sidecar.json` (passed at bundling), and each name is a binary codex-ingest builds from a
# tracked source. A clean clone without the config or the source ships no importer.
sidecar_path = os.path.join(tauri_dir, "tauri.sidecar.json")
sidecar_rel = os.path.relpath(sidecar_path, repo_root)
if not tracked(sidecar_rel):
    problems.append(f"{sidecar_rel} (sidecar config not git-tracked)")
    external_bins = []
else:
    with open(sidecar_path, encoding="utf-8") as fh:
        external_bins = json.load(fh).get("bundle", {}).get("externalBin", [])
    if not external_bins:
        problems.append(f"{sidecar_rel} names no externalBin")
if conf.get("bundle", {}).get("externalBin"):
    problems.append("tauri.conf.json names an externalBin (tauri-build fails on every plain build)")
for entry in external_bins:
    name = os.path.basename(entry)
    src = f"crates/codex-ingest/src/bin/{name}.rs"
    ok = tracked(src)
    print(f"sidecar {entry} -> {src}: tracked={ok}")
    if not ok:
        problems.append(f"sidecar {entry} has no tracked binary source {src}")
print(f"sidecar_external_bins={len(external_bins)}")

# `decisions.md §25`: the print fonts and templates are compiled in with
# include_bytes!/include_str! (`print/typst.rs`), not bundled as resources, so a clean clone
# compiles only when each named file is tracked.
typst_rs = os.path.join(tauri_dir, "src/print/typst.rs")
with open(typst_rs, encoding="utf-8") as fh:
    includes = re.findall(r'include_(?:bytes|str)!\(\s*"([^"]+)"\s*\)', fh.read())
assets = [os.path.relpath(os.path.normpath(os.path.join(os.path.dirname(typst_rs), p)), repo_root) for p in includes]
untracked_assets = [a for a in assets if not tracked(a)]
for a in assets:
    print(f"print asset {a}: tracked={a not in untracked_assets}")
if not assets:
    problems.append(f"no include_bytes!/include_str! read from {typst_rs} -- cannot check print assets")
if untracked_assets:
    problems.append("print assets compiled in but not git-tracked: " + ", ".join(untracked_assets))
print(f"print_assets_tracked={len(assets) - len(untracked_assets)} of {len(assets)}")

if problems:
    print("UNTRACKED_RESOURCE_PATHS:")
    for p in problems:
        print(" ", p)
    sys.exit(1)

print(f"system_roots_bundled={len(system_roots)}")
print(f"resources_checked={len(resources)} verdict=PASS")
PYEOF
    local status=$?

    if (( status != 0 )); then
        stage_fail tauri-resources-tracked "a bundle.resources path, the sidecar source or a compiled-in print asset is not git-tracked (a clean clone cannot build) — $log"
        return
    fi

    local summary
    summary=$(grep -E '^resources_checked=[0-9]+ verdict=PASS$' "$log" | tail -1)
    stage_pass tauri-resources-tracked "${summary:-see $log}"
}

# ---------------------------------------------------------------------------
# Stage: pcgen-residue-gate
#
# Runs `scripts/pcgen_residue_gate.py --check` -- `AT-35-E1-005`
# (`docs/stc/stc-35-corpus-sheet-completion/epic-breakdown.md`), enforcing
# SD-35 `decisions.md` §11: PCGen is a converter input and a test oracle,
# never live code. The script greps the LIVE side (`src/rules_core` minus
# `cache_gen/`, `src/saved_character`, `src/campaign`, `src/homebrew_authoring`,
# `apps/desktop`) for the PCGen surface -- `raw_tokens`, `PcgenFormulaEvaluator`,
# `render_pcgen_desc`, `bonus_stack_reader`, `pre_tokens`, and the token-syntax
# literals -- and fails when either the file count or the hit count is above
# `scripts/pcgen-residue-baseline.env`. The baseline is a ratchet: only
# `--rebaseline` after a reduction moves it, never a hand edit. Cheap (stdlib
# re/os.walk, no build, no network) -- in BOTH stage sets next to
# denominator-gate for the same live-check-with-an-exit-code reasoning.
#
# CLOSURE IS THE STAGE'S MODE, from AT-35-E6-004 (2026-09-13) on. The live
# side reached `live_files=0 live_hits=0`, so the stage runs
# `--check --closure` by default and passes ONLY at zero: the ratchet was the
# way down, zero is the floor, and a re-entry of one live-side PCGen read now
# fails the stage instead of sliding under a 260/12736 baseline. Reverting to
# the ratchet is `PCGEN_RESIDUE_GATE_CLOSURE=0` and is a diagnostic aid, never
# the shipping posture (`decisions.md` §11; `epic-breakdown.md AT-35-E6-004`).
# ---------------------------------------------------------------------------

run_pcgen_residue_gate() {
    local script="$REPO_ROOT/scripts/pcgen_residue_gate.py"
    local baseline="$REPO_ROOT/scripts/pcgen-residue-baseline.env"
    local -a flags=(--check)
    local label="--check"
    if [[ "${PCGEN_RESIDUE_GATE_CLOSURE:-1}" == 1 ]]; then
        flags+=(--closure)
        label="--check --closure"
    fi
    stage_start "pcgen-residue-gate — python3 scripts/pcgen_residue_gate.py $label"
    local log="$LOG_DIR/pcgen-residue-gate.log"

    if [[ ! -f "$script" ]]; then
        stage_fail pcgen-residue-gate "script missing at scripts/pcgen_residue_gate.py"
        return
    fi
    if [[ "${PCGEN_RESIDUE_GATE_CLOSURE:-1}" != 1 && ! -f "$baseline" ]]; then
        stage_fail pcgen-residue-gate "baseline missing at scripts/pcgen-residue-baseline.env (record it with --rebaseline)"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 "$script" "${flags[@]}" ) >"$log" 2>&1
    local status=$?

    local verdict_line files hits verdict
    verdict_line=$(grep -E '^live_files=[0-9]+ live_hits=[0-9]+ .*verdict=' "$log" | tail -1)
    files=$(printf '%s\n' "$verdict_line" | sed -n 's/^live_files=\([0-9]*\) .*/\1/p')
    hits=$(printf '%s\n' "$verdict_line" | sed -n 's/.* live_hits=\([0-9]*\) .*/\1/p')
    verdict=$(printf '%s\n' "$verdict_line" | sed -n 's/.*verdict=\([A-Z_]*\)$/\1/p')

    if (( status != 0 )); then
        stage_fail pcgen-residue-gate "${verdict_line:-no verdict line (exit $status)} — $log"
        return
    fi
    if [[ "$verdict" != PASS ]]; then
        stage_fail pcgen-residue-gate "exit 0 without verdict=PASS: ${verdict_line:-none} — $log"
        return
    fi

    stage_pass pcgen-residue-gate "${verdict_line:-live_files=${files:-?} live_hits=${hits:-?} verdict=PASS}"
}

# ---------------------------------------------------------------------------
# Stage: crate-wall (SD-36 Epic A / operator ruling D1)
#
# Cheap, no build: the mechanical proof that `codex-desktop` can never link
# the PCGen converter/oracle crate (`crates/codex-ingest`) through its normal
# dependency graph, only through `[dev-dependencies]`. Four independent
# checks, each catching a different way the wall could quietly develop a
# hole (a new normal dep, a reversed dep direction, a manifest edit under
# the wrong section header, a runtime import the residue gate's own
# `codex_ingest` pattern exists to catch).
# ---------------------------------------------------------------------------

run_crate_wall() {
    stage_start "crate-wall — codex-ingest reaches codex-desktop only via [dev-dependencies]"
    local log="$LOG_DIR/crate-wall.log"
    : >"$log"
    local ok=0

    local tree_log="$LOG_DIR/crate-wall-tree.log"
    ( cd "$TAURI_DIR" && exec cargo tree --locked -e normal,build --prefix none ) >"$tree_log" 2>&1
    local tree_status=$?
    local ingest_lines codex_lines
    ingest_lines=$(count_matching '^codex-ingest ' "$tree_log")
    codex_lines=$(count_matching '^codex ' "$tree_log")
    {
        printf 'cargo tree (normal,build) in apps/desktop/src-tauri: exit=%s codex-ingest-lines=%s codex-lines=%s\n' \
            "$tree_status" "${ingest_lines:-NaN}" "${codex_lines:-NaN}"
    } >>"$log"
    if (( tree_status != 0 )); then
        printf '    cargo tree failed (exit %s) — %s\n' "$tree_status" "$tree_log"
        ok=1
    elif [[ "${ingest_lines:-NaN}" != "0" ]]; then
        printf "    codex-ingest appears %s time(s) in codex-desktop's normal+build graph — %s\n" \
            "${ingest_lines:-NaN}" "$tree_log"
        ok=1
    elif [[ ! "${codex_lines:-}" =~ ^[1-9][0-9]*$ ]]; then
        printf '    codex does not appear in the tree at all (%s lines) -- the tree was not actually read — %s\n' \
            "${codex_lines:-NaN}" "$tree_log"
        ok=1
    fi

    local meta_log="$LOG_DIR/crate-wall-metadata.log"
    ( cd "$REPO_ROOT" && exec cargo metadata --locked --format-version 1 --no-deps ) 2>"$meta_log" \
        | python3 -c '
import json, sys
m = json.load(sys.stdin)
p = {x["name"]: x for x in m["packages"]}
assert "codex" in p, "codex package missing from metadata"
assert "codex-ingest" in p, "codex-ingest package missing from metadata"
assert not any(d["name"] == "codex-ingest" for d in p["codex"]["dependencies"]), \
    "codex depends on codex-ingest"
assert any(d["name"] == "codex" for d in p["codex-ingest"]["dependencies"]), \
    "codex-ingest does not depend on codex"
' >>"$meta_log" 2>&1
    local meta_status=$?
    if (( meta_status != 0 )); then
        printf '    cargo metadata dependency-direction check failed (exit %s) — %s\n' "$meta_status" "$meta_log"
        ok=1
    fi
    printf 'cargo metadata dependency-direction check: exit=%s\n' "$meta_status" >>"$log"

    local manifest="$TAURI_DIR/Cargo.toml"
    if ! awk '/^\[/{s=$0} /codex-ingest/ && s!="[dev-dependencies]"{bad=1} END{exit bad}' "$manifest"; then
        printf '    codex-ingest is named outside [dev-dependencies] in %s\n' "$manifest"
        ok=1
    fi
    printf 'manifest section check on %s: %s\n' "$manifest" "$([[ $ok == 0 ]] && echo ok || echo checked)" >>"$log"

    local gate_log="$LOG_DIR/crate-wall-residue.log"
    ( cd "$REPO_ROOT" && exec python3 scripts/pcgen_residue_gate.py --check ) >"$gate_log" 2>&1
    local gate_status=$?
    if (( gate_status != 0 )); then
        printf '    pcgen_residue_gate.py --check failed (exit %s) — %s\n' "$gate_status" "$gate_log"
        ok=1
    fi
    cat "$gate_log" >>"$log"

    if (( ok != 0 )); then
        stage_fail crate-wall "see $log"
        return
    fi
    stage_pass crate-wall "0 codex-ingest in normal+build graph, dep direction codex-ingest->codex confirmed, manifest + residue gate clean"
}

# ---------------------------------------------------------------------------
# Stage: token-coverage-selftest
#
# Runs `python3 -m unittest scripts/tests/test_token_coverage.py` -- the
# self-test behind the `token-coverage` stage below, carrying the RED->GREEN
# proof SD-35 `AT-35-E2-004` names: a planted double-count (one record twice
# in the census, or one token twice on a record) fails the check; removing it
# passes. Same shape as the now-retired `shape-engine-boundary-selftest`: a zero case count is
# a failure, not a vacuous pass. Cheap (Python, synthetic fixtures, no build)
# -- in BOTH stage sets.
# ---------------------------------------------------------------------------

run_token_coverage_selftest() {
    stage_start "token-coverage-selftest — python3 -m unittest scripts/tests/test_token_coverage.py"
    local log="$LOG_DIR/token-coverage-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_token_coverage.py"

    if [[ ! -f "$script" ]]; then
        stage_fail token-coverage-selftest "self-test script missing at scripts/tests/test_token_coverage.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 -m unittest -v "$script" ) >"$log" 2>&1
    local status=$?

    local ran
    ran=$(sed -n 's/^Ran \([0-9]*\) tests\? in .*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail token-coverage-selftest "self-test exit $status${ran:+; ran $ran}  — $log"
        return
    fi

    if [[ -z "$ran" || "$ran" -eq 0 ]]; then
        stage_fail token-coverage-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass token-coverage-selftest "$ran cases passed"
}

# ---------------------------------------------------------------------------
# Stage: token-coverage
#
# Runs `scripts/token_coverage.py --check` -- SD-35 `AT-35-E2-004`: the
# token-coverage ledger. Re-derives `artifacts/epic-2-sheet-rule/
# token-coverage.json` from the converter's token census
# (`data/sheet_rules/_tokens.json`), its refusal report, and the live
# `docs/work-inventory.json`, and checks the sums: every non-DONE unit is
# under >= 1 token type or `token-less`; the refused set across all token
# types equals `_refused.json`'s id set; no record or token is counted
# twice; per-shape totals agree. Fails when a sum does not hold OR when the
# committed ledger is stale (it rewrites it, so the fix is one commit) --
# from this criterion on the remainder is named by token type
# (`workflow-instruction.md §12` row 33). Cheap (Python + JSON, no build) --
# in BOTH stage sets.
# ---------------------------------------------------------------------------

run_token_coverage() {
    stage_start "token-coverage — python3 scripts/token_coverage.py --check"
    local log="$LOG_DIR/token-coverage.log"
    local script="$REPO_ROOT/scripts/token_coverage.py"

    if [[ ! -f "$script" ]]; then
        stage_fail token-coverage "script missing at scripts/token_coverage.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 "$script" --check ) >"$log" 2>&1
    local status=$?

    local verdict_line non_done refused verdict
    verdict_line=$(grep -E '^non_done=[0-9]+ .*verdict=' "$log" | tail -1)
    non_done=$(printf '%s\n' "$verdict_line" | sed -n 's/^non_done=\([0-9]*\) .*/\1/p')
    refused=$(printf '%s\n' "$verdict_line" | sed -n 's/.* refused=\([0-9]*\) .*/\1/p')
    verdict=$(printf '%s\n' "$verdict_line" | sed -n 's/.*verdict=\([A-Z_]*\)$/\1/p')
    actual "TOKEN_COVERAGE_NON_DONE=${non_done:-unknown}"
    actual "TOKEN_COVERAGE_REFUSED=${refused:-unknown}"

    if (( status != 0 )); then
        stage_fail token-coverage "${verdict_line:-no verdict line (exit $status)} — $log"
        return
    fi
    if [[ "$verdict" != PASS ]]; then
        stage_fail token-coverage "exit 0 without verdict=PASS: ${verdict_line:-none} — $log"
        return
    fi

    stage_pass token-coverage "$verdict_line"
}

# ---------------------------------------------------------------------------
# Stage: reachability-audit
#
# Runs `scripts/reachability_audit.py` against the live `docs/work-inventory.json`
# (SD31-E0-F1/F2, `decisions.md §4`) -- the standing gate: does a path to
# `done` exist, given current engine capability, for every unit on the
# board? Exits non-zero ONLY when a `(wiring_class, status)` cell raises
# `ValueError` (unmapped -- absent from every rollup) AND carries on-board
# units; a `no-done-path` dead end (today: `ambiguous`, Decision 4's
# 2,109-unit gap) is a KNOWN, epic-owned capability gap, reported but not by
# itself gate-failing, so this stage does not turn permanently red while
# Epic 1/Epic 2 are still in flight. The reachable-ceiling number itself is
# read from this stage's own log, not re-derived by the caller.
# ---------------------------------------------------------------------------

run_reachability_audit() {
    stage_start "reachability-audit — python3 scripts/reachability_audit.py"
    local log="$LOG_DIR/reachability-audit.log"
    local script="$REPO_ROOT/scripts/reachability_audit.py"

    if [[ ! -f "$script" ]]; then
        stage_fail reachability-audit "script missing at scripts/reachability_audit.py"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 "$script" ) >"$log" 2>&1
    local status=$?

    local ceiling
    ceiling=$(sed -n 's/^  REACHABLE CEILING: \([0-9.]*\)%.*$/\1/p' "$log" | tail -1)
    actual "REACHABILITY_CEILING_PERCENT=${ceiling:-unknown}"

    if (( status != 0 )); then
        printf '    FAIL: an unmapped (wiring_class, status) cell carries on-board units. From the log:\n'
        grep -A5 'FAIL: unmapped' "$log" | sed 's/^/        /'
        stage_fail reachability-audit "exit $status — $log"
        return
    fi

    stage_pass reachability-audit "reachable ceiling ${ceiling:-unknown}%"
}

# ---------------------------------------------------------------------------
# Stage: root crate lib tests
# ---------------------------------------------------------------------------

run_root_lib() {
    stage_start "root-lib — cargo test --locked --lib -j $JOBS  (repo root)"
    local log="$LOG_DIR/root-lib.log"
    ( cd "$REPO_ROOT" && exec cargo test --locked --lib -j "$JOBS" ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        stage_fail root-lib "cargo exit $status — $log"
        return
    fi
    local passed; passed=$(count_passed "$log")
    if ! check_floor "root lib tests" "$passed" "$BASELINE_ROOT_LIB_TESTS" BASELINE_ROOT_LIB_TESTS; then
        stage_fail root-lib "$passed passed, floor $BASELINE_ROOT_LIB_TESTS — $log"
        return
    fi
    stage_pass root-lib "$passed passed"
}

# ---------------------------------------------------------------------------
# Stage: root crate full sweep
#
# --no-fail-fast is the whole point: without it a single failure stops the run
# and the summary still reads like a completed pass. The executed-binary count
# is checked for the same reason — a run can be green and still have skipped
# most of the suite.
#
# The aggregate counts above (total passed, total binaries) cannot catch one
# specific suite being silently dropped from execution: a suite disappearing
# and a different suite appearing in the same run holds both numbers steady.
# That is exactly what happened for a full tranche
# (docs/retro/events/tranche8-incident-retro.jsonl, 2026-08-01): root-full was
# RED on 29 of 33 runs, always attributed to the same "environmental"
# fixture bucket, and that normalized red concealed two parity suites that
# never executed once across the whole tranche while the aggregate pass/
# binary counts looked unremarkable. `expected_test_suites`/
# `executed_test_suites` below name the gap directly instead of hoping a
# floor on a total catches it.
#
# The expected suite list is DERIVED from the filesystem — every top-level
# `tests/*.rs` file is one cargo integration-test binary by cargo's own
# auto-discovery convention (subdirectories like tests/fixtures and
# tests/sd16-e5-f1 are not auto-discovered, so `-maxdepth 1` already excludes
# them correctly) — never hand-maintained. A hand-kept list of "critical"
# suites rots exactly like the roster and allowlist failures already in this
# log; this one can't drift because it IS the filesystem at check time.
# ---------------------------------------------------------------------------

expected_test_suites() {
    local dir="${1:-$REPO_ROOT/tests}"
    # a folder with a main.rs is one grouped program too: cargo prints it as `Running tests/<dir>/main.rs`
    { find "$dir" -maxdepth 1 -name '*.rs' -printf '%f\n'; find "$dir" -mindepth 2 -maxdepth 2 -name main.rs -printf '%P\n'; } 2>/dev/null \
        | sed 's/\.rs$//' | sort
}

# Cargo prints "     Running tests/<name>.rs (target/.../deps/<name>-<hash>)"
# for every integration-test binary it actually runs, name included in the
# line itself (verified against this repo's own cargo output before relying
# on it). Sorted+uniqued so a suite run under `--test-threads` retries once
# still diffs cleanly.
executed_test_suites() {
    grep -E '^[[:space:]]*Running tests/' "$1" 2>/dev/null \
        | sed -E 's#^[[:space:]]*Running tests/([^[:space:]]+)\.rs.*#\1#' \
        | sort -u
}

run_root_full() {
    stage_start "root-full — cargo test --locked --no-fail-fast -j $JOBS  (repo root)"
    say "    building ~490 test binaries; this is the slow one"
    local log="$LOG_DIR/root-full.log"
    cargo_suite "$log" "$REPO_ROOT" root-full --locked --no-fail-fast -j "$JOBS"
    local status=$?

    local passed binaries
    passed=$(count_passed "$log")
    binaries=$(count_running "$log")

    local missing missing_n
    missing=$(comm -23 <(expected_test_suites) <(executed_test_suites "$log"))
    missing_n=0
    [[ -n "$missing" ]] && missing_n=$(printf '%s\n' "$missing" | grep -c .)

    if (( status != 0 )); then
        stage_fail root-full "cargo exit $status; $passed passed across $binaries suites — $log"
        return
    fi

    local ok=0
    check_floor "root full tests" "$passed" "$BASELINE_ROOT_FULL_TESTS" BASELINE_ROOT_FULL_TESTS || ok=1
    check_floor "root test binaries executed" "$binaries" "$BASELINE_ROOT_TEST_BINARIES" BASELINE_ROOT_TEST_BINARIES || ok=1
    if (( missing_n > 0 )); then
        printf '    %s tests/*.rs file(s) present but NEVER EXECUTED (no "Running" line in the log): %s\n' \
            "$missing_n" "$(printf '%s' "$missing" | tr '\n' ' ')"
        ok=1
    fi
    if (( ok != 0 )); then
        stage_fail root-full "$passed passed across $binaries suites, $missing_n suite(s) never ran — $log"
        return
    fi
    stage_pass root-full "$passed passed across $binaries suites, all $(expected_test_suites | grep -c .) tests/*.rs suites executed"
}

# ---------------------------------------------------------------------------
# Stage: codex-ingest crate full sweep (SD-36 Epic A)
#
# The PCGen converter and oracle harness's own crate, walled off from `codex`
# (operator ruling D1). Same shape as root-full and the same reason: a
# workspace member with its own `tests/*.rs` auto-discovery needs the same
# never-executed check root-full already has, not merely an aggregate floor.
# `cargo test --locked --no-fail-fast -p codex-ingest` at the repo root
# builds against the SAME workspace `Cargo.lock` as root-full/root-lib (one
# build graph — this is why CI's `cargo test --locked` becomes `--locked
# --workspace`, never a separate lockfile for this crate).
# ---------------------------------------------------------------------------

run_ingest_full() {
    stage_start "ingest-full — cargo test --locked --no-fail-fast -p codex-ingest -j $JOBS  (repo root)"
    local log="$LOG_DIR/ingest-full.log"
    cargo_suite "$log" "$REPO_ROOT" ingest-full --locked --no-fail-fast -p codex-ingest -j "$JOBS"
    local status=$?

    local passed binaries
    passed=$(count_passed "$log")
    binaries=$(count_running "$log")

    local missing missing_n
    missing=$(comm -23 <(expected_test_suites "$REPO_ROOT/crates/codex-ingest/tests") <(executed_test_suites "$log"))
    missing_n=0
    [[ -n "$missing" ]] && missing_n=$(printf '%s\n' "$missing" | grep -c .)

    if (( status != 0 )); then
        stage_fail ingest-full "cargo exit $status; $passed passed across $binaries suites — $log"
        return
    fi

    local ok=0
    check_floor "ingest full tests" "$passed" "$BASELINE_INGEST_FULL_TESTS" BASELINE_INGEST_FULL_TESTS || ok=1
    check_floor "ingest test binaries executed" "$binaries" "$BASELINE_INGEST_TEST_BINARIES" BASELINE_INGEST_TEST_BINARIES || ok=1
    if (( missing_n > 0 )); then
        printf '    %s codex-ingest tests/*.rs file(s) present but NEVER EXECUTED (no "Running" line in the log): %s\n' \
            "$missing_n" "$(printf '%s' "$missing" | tr '\n' ' ')"
        ok=1
    fi
    if (( ok != 0 )); then
        stage_fail ingest-full "$passed passed across $binaries suites, $missing_n suite(s) never ran — $log"
        return
    fi
    stage_pass ingest-full "$passed passed across $binaries suites, all $(expected_test_suites "$REPO_ROOT/crates/codex-ingest/tests" | grep -c .) tests/*.rs suites executed"
}

# ---------------------------------------------------------------------------
# Stage: every other crate under crates/ (STC-46 E0.4)
#
# ingest-full tests only codex-ingest and root-full only the root package, so a
# new crate under crates/ was tested by no stage. This one finds them from
# crates/*/Cargo.toml (the package name, not the folder), so a new crate needs
# no edit here, and fails when it finds none rather than passing on nothing.
# ---------------------------------------------------------------------------

run_packs_full() {
    stage_start "packs-full — cargo test --locked --no-fail-fast -p <crate> -j $JOBS for every crate under crates/ but codex-ingest  (repo root)"
    local manifest name names=() results=() failed=0
    for manifest in "$REPO_ROOT"/crates/*/Cargo.toml; do
        [[ -f "$manifest" ]] || continue
        name=$(awk -F'"' '/^\[/ { in_pkg = ($0 == "[package]") } in_pkg && /^name[[:space:]]*=/ { print $2; exit }' "$manifest")
        [[ -n "$name" && "$name" != codex-ingest ]] && names+=("$name")
    done
    if (( ${#names[@]} == 0 )); then
        stage_fail packs-full "no crate under crates/ but codex-ingest"
        return
    fi
    for name in "${names[@]}"; do
        local log="$LOG_DIR/packs-full-$name.log"
        cargo_suite "$log" "$REPO_ROOT" "packs-full-$name" --locked --no-fail-fast -p "$name" -j "$JOBS"
        local status=$?
        local passed binaries
        passed=$(count_passed "$log")
        binaries=$(count_running "$log")
        results+=("$name: $passed passed across $binaries suites")
        if (( status != 0 )); then
            printf '    %s: cargo exit %s — %s\n' "$name" "$status" "$log"
            failed=1
        elif (( passed == 0 )); then
            printf '    %s: 0 tests passed — %s\n' "$name" "$log"
            failed=1
        fi
    done
    local IFS=';'
    if (( failed )); then
        stage_fail packs-full "${results[*]}"
        return
    fi
    stage_pass packs-full "${results[*]}"
}

# ---------------------------------------------------------------------------
# Stage: desktop crate
#
# Separate crate, separate Cargo.lock, separate invocation. Plain `cargo test`
# — NOT `--lib`: this crate is bin-only and `--lib` errors out with
# "no library targets found", which is easy to misread as a clean run.
# ---------------------------------------------------------------------------

run_desktop() {
    stage_start "desktop — cargo test --locked --no-fail-fast -j $JOBS  (apps/desktop/src-tauri)"
    local log="$LOG_DIR/desktop.log"
    cargo_suite "$log" "$TAURI_DIR" desktop --locked --no-fail-fast -j "$JOBS"
    local status=$?

    if (( status != 0 )); then
        stage_fail desktop "cargo exit $status — $log"
        return
    fi
    local passed; passed=$(count_passed "$log")
    if ! check_floor "desktop tests" "$passed" "$BASELINE_DESKTOP_TESTS" BASELINE_DESKTOP_TESTS; then
        stage_fail desktop "$passed passed, floor $BASELINE_DESKTOP_TESTS — $log"
        return
    fi
    stage_pass desktop "$passed passed"
}

# ---------------------------------------------------------------------------
# Stage: the `slow` tier (STC-44 decisions.md §17)
#
# Single tests that took 60 s or more carry #[ignore = "slow"], so root-full,
# ingest-full and desktop skip them. This stage runs exactly the tests listed in
# scripts/slow-tier.tsv, in both workspaces, and fails unless every listed test
# ran and passed and no unlisted test ran (scripts/slow_tier.py tallies it).
# ---------------------------------------------------------------------------

run_slow() {
    stage_start "slow — python3 scripts/slow_tier.py run  (repo root and apps/desktop/src-tauri)"
    local log="$LOG_DIR/slow.log"
    ( cd "$REPO_ROOT" && exec python3 scripts/slow_tier.py run ) >"$log" 2>&1
    local status=$?
    local summary; summary=$(grep -E '^slow tier (root|desktop):' "$log" | tr '\n' ';')
    if (( status != 0 )); then
        # Name each failed test here: through the door the log stays in the guest's /tmp.
        grep -E '^  (FAILED|listed but did not run:) ' "$log" | while IFS= read -r line; do say "    $line"; done
        stage_fail slow "exit $status; ${summary:-no tally} — $log"
        return
    fi
    stage_pass slow "$summary"
}

# ---------------------------------------------------------------------------
# Stage: frontend install
#
# apps/desktop/scripts/run-tests.mjs spawns each test file through
# node_modules/.bin/tsx. With node_modules absent the glob still runs, finds
# its files, and every spawn fails — or, worse, an empty tree reports
# "0/0 test files passed." Either way the suite looks harmless. Repair first.
# ---------------------------------------------------------------------------

run_frontend_install() {
    stage_start "frontend-install — npm ci if node_modules is absent  (apps/desktop)"
    if [[ -x "$DESKTOP_DIR/node_modules/.bin/tsx" ]]; then
        stage_pass frontend-install "node_modules present"
        return
    fi
    local log="$LOG_DIR/frontend-install.log"
    say "    node_modules/.bin/tsx missing — running npm ci"
    ( cd "$DESKTOP_DIR" && exec npm ci ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        stage_fail frontend-install "npm ci exit $status — $log"
        return
    fi
    if [[ ! -x "$DESKTOP_DIR/node_modules/.bin/tsx" ]]; then
        stage_fail frontend-install "npm ci succeeded but tsx is still missing — $log"
        return
    fi
    stage_pass frontend-install "npm ci"
}

# ---------------------------------------------------------------------------
# Stage: frontend tests
# ---------------------------------------------------------------------------

run_frontend_test() {
    stage_start "frontend-test — npm test  (apps/desktop)"
    local log="$LOG_DIR/frontend-test.log"
    ( cd "$DESKTOP_DIR" && exec npm test ) >"$log" 2>&1
    local status=$?

    # `<n>/<total> test files passed.` is the runner's own summary line.
    # Extracted with grep -o + parameter expansion rather than a GNU-awk
    # capture group, so this does not silently report 0/0 under mawk.
    local summary ran total rest
    summary=$(grep -o '[0-9][0-9]*/[0-9][0-9]* test files passed\.' "$log" 2>/dev/null | tail -1)
    ran=${summary%%/*}
    rest=${summary#*/}
    total=${rest%% *}
    ran=${ran:-0}
    total=${total:-0}

    if (( status != 0 )); then
        stage_fail frontend-test "npm test exit $status; $ran/$total files passed — $log"
        return
    fi
    # Zero files is the false-green case, and it exits 0 in some shapes. It is
    # never a legitimate result for this repo.
    if (( total == 0 )); then
        stage_fail frontend-test "0 test files discovered — the suite did not actually run — $log"
        return
    fi
    if (( ran != total )); then
        stage_fail frontend-test "$ran of $total files passed — $log"
        return
    fi
    if ! check_floor "frontend test files" "$total" "$BASELINE_FRONTEND_TEST_FILES" BASELINE_FRONTEND_TEST_FILES; then
        stage_fail frontend-test "$total files, floor $BASELINE_FRONTEND_TEST_FILES — $log"
        return
    fi
    stage_pass frontend-test "$ran/$total files"
}

# ---------------------------------------------------------------------------
# Stage: frontend typecheck
# ---------------------------------------------------------------------------

run_frontend_typecheck() {
    stage_start "frontend-typecheck — npm run typecheck  (apps/desktop)"
    local log="$LOG_DIR/frontend-typecheck.log"
    ( cd "$DESKTOP_DIR" && exec npm run typecheck ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        stage_fail frontend-typecheck "tsc exit $status — $log"
        return
    fi
    stage_pass frontend-typecheck "tsc --noEmit clean"
}

# ---------------------------------------------------------------------------
# Stage: clippy
#
# Compared against the RECORDED baseline rather than a hardcoded literal, and
# counted from cargo's real diagnostic lines. Cargo emits a per-target summary
# ("`codex` (lib) generated N warnings") in the same `warning:` shape, so those
# are excluded — counting them would inflate the total and let real new lint
# debt hide under an inflated ceiling.
# ---------------------------------------------------------------------------

# Lints one crate. Writes "status errors warnings log" on ONE line for the
# caller; makes no pass/fail decision itself. `errors` or `warnings` come back
# empty when the count could not be taken, which the caller treats as a
# failure rather than as zero.
clippy_one_crate() {
    local label="$1" dir="$2"
    local log="$LOG_DIR/clippy-$label.log"
    ( cd "$dir" && exec cargo clippy --locked --tests -j "$JOBS" -- -D warnings ) >"$log" 2>&1
    local status=$?

    local errors warnings
    errors=$(count_matching '^error' "$log")
    # Cargo emits a per-target summary ("`codex` (lib) generated N warnings")
    # in the same `warning:` shape as a real diagnostic. Counting those would
    # inflate the total and let genuinely new lint debt hide under an inflated
    # ceiling, so they are excluded. Done with a temp file rather than a pipe
    # so the count is a single clean integer.
    local filtered="$log.diagnostics"
    grep '^warning:' "$log" 2>/dev/null | grep -v 'generated [0-9]* warning' >"$filtered" 2>/dev/null
    warnings=$(wc -l <"$filtered" 2>/dev/null | tr -d ' ')
    [[ "$warnings" =~ ^[0-9]+$ ]] || warnings=""

    printf '%s %s %s %s' "$status" "${errors:-NaN}" "${warnings:-NaN}" "$log"
}

run_clippy() {
    stage_start "clippy — cargo clippy --locked --tests -j $JOBS  (THREE crates)"
    local ok=0 summary=()

    # Three crates now: root `codex` never reaches apps/desktop/src-tauri
    # (separate crate/lockfile) OR crates/codex-ingest (a workspace member,
    # but the root package with no `default-members` means a bare
    # `cargo clippy` here still lints `codex` alone, same as build/test).
    local names=(root desktop ingest)
    local dirs=("$REPO_ROOT" "$TAURI_DIR" "$REPO_ROOT/crates/codex-ingest")
    local ceilings=("$BASELINE_CLIPPY_WARNINGS_ROOT" "$BASELINE_CLIPPY_WARNINGS_DESKTOP" "$BASELINE_CLIPPY_WARNINGS_INGEST")
    local vars=(BASELINE_CLIPPY_WARNINGS_ROOT BASELINE_CLIPPY_WARNINGS_DESKTOP BASELINE_CLIPPY_WARNINGS_INGEST)

    local i label status errors warnings log
    for i in 0 1 2; do
        label="${names[$i]}"
        read -r status errors warnings log <<<"$(clippy_one_crate "$label" "${dirs[$i]}")"
        actual "${vars[$i]}=$warnings"
        summary+=("$label:$warnings")

        # A count that could not be taken must FAIL, never be treated as zero.
        # An empty/NaN count compares as 0 in bash arithmetic, which would pass
        # any ceiling — this script shipped exactly that bug once already.
        if ! [[ "$errors" =~ ^[0-9]+$ && "$warnings" =~ ^[0-9]+$ ]]; then
            printf '    %s: could not count clippy output (errors=%s warnings=%s) — %s\n' \
                "$label" "$errors" "$warnings" "$log"
            ok=1; continue
        fi
        if (( status != 0 )); then
            printf '    %s: cargo exit %s — %s\n' "$label" "$status" "$log"
            ok=1; continue
        fi
        if (( errors != 0 )); then
            printf '    %s: %s errors — %s\n' "$label" "$errors" "$log"
            ok=1; continue
        fi
        # CEILING, not a floor: new lint debt fails, paying debt down does not.
        if (( warnings > ${ceilings[$i]} )); then
            printf '    %s: %s warnings exceeds recorded ceiling %s — %s\n' \
                "$label" "$warnings" "${ceilings[$i]}" "$log"
            ok=1; continue
        fi
        if (( warnings < ${ceilings[$i]} )); then
            note "${vars[$i]} ceiling is loose: ${ceilings[$i]} recorded, $warnings measured. Lower it in $BASELINES_FILE."
        fi
    done

    if (( ok != 0 )); then
        stage_fail clippy "${summary[*]} — logs in $LOG_DIR"
        return
    fi
    stage_pass clippy "${summary[*]} warnings, 0 errors"
}

# ---------------------------------------------------------------------------
# Stage: class state dump
#
# Every class must compute at every level. The binary prints one JSON document
# to stdout; `levels_blocked` must be empty for all of them. Parsed with
# python3 (already a hard dependency of this repo's release scripts) rather
# than by grepping, so a shape change in the dump is an error, not a silent
# zero match.
# ---------------------------------------------------------------------------

# ---------------------------------------------------------------------------
# Stage: audit-selftest
#
# Runs scripts/tests/test_identifier_discipline_audit.sh — the detection
# self-test for scripts/identifier-discipline-audit.sh.
#
# Why this is a gate stage and not a script somebody remembers to run: the
# audit script's own header records TWO occasions on which the gate passed
# clean over a real planted bundle tag (the misplaced `\b`, and the missing
# `:(glob)` pathspec magic). Both were found by hand, neither by a test. A
# gate whose detection power is untested emits `OK_NO_BUNDLE_TAGS` with the
# same confidence whether it is working or broken — which makes the token
# worthless exactly when it matters. Added 2026-08-10 by SD-29 Epic 1, whose
# acceptance criterion is that this audit "returns 0 findings".
#
# No build, no baseline, seconds to run: it operates on throwaway git repos
# under mktemp, never on this checkout.
# ---------------------------------------------------------------------------

run_pi_sweep() {
    stage_start "pi-sweep — Product-Identity blacklist over src/rules_core/rules_catalog + data/rules_tables"
    local log="$LOG_DIR/pi-sweep.log"

    # The provenance gate for kind-lane ingestion
    # (docs/stc/stc-29-corpus-wide-catch-up-lanes/decisions.md §37.3,
    # AT-29-003a). Cheap — reads ~137 source files, builds one small bin — so
    # it runs in `quick` too: a lane must not be able to land a PI leak in a
    # generated table on a fast loop and discover it only on a full sweep.
    ( cd "$REPO_ROOT" && exec cargo run --locked --quiet -j "$JOBS" --bin pi_sweep_rules_tables ) >"$log" 2>&1
    local status=$?

    local summary
    summary=$(sed -n 's/^pi-sweep: \([0-9]* hits .*\)$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail pi-sweep "unbaselined PI hit or stale baseline row (exit $status) — $log"
        return
    fi

    # A sweep that examined nothing asserts nothing — the same 0-matched
    # failure mode `audit-selftest` guards against.
    if ! grep -q '^pi-sweep: CLEAN' "$log"; then
        stage_fail pi-sweep "binary exited 0 without reporting CLEAN — $log"
        return
    fi

    stage_pass pi-sweep "${summary:-clean}"
}

# Stage: declared-pi-audit
#
# SD31-PI-REPAIR-001 (OPEN-ISSUES rows 38/39). `pi-sweep` above is the
# heuristic 55-term blacklist over `src/rules_core/rules_catalog` and the `data/rules_tables` package; this stage
# is the corpus's OWN per-record declaration (`NAMEISPI:`/`DESCISPI:`),
# cross-checked against what actually shipped under `data/corpus/`. Two real
# defects reached `tranche/11` past every other gate because nothing did
# this cross-check: `cache_gen::ultimate_equipment.rs` shipped a
# `NAMEISPI:YES` record's real name unredacted, and `ingest_races.rs`
# hardcoded `pi_field: None` while a `LICENSE.json` claimed the declared-PI
# reader ran. Both are now checked directly, and a `LICENSE.json` opting
# into the structured `declared_pi_reader_verified` claim is verified
# against its own named writer source, not trusted as prose.
run_declared_pi_audit() {
    stage_start "declared-pi-audit — corpus NAMEISPI:/DESCISPI: declarations vs. what shipped"
    local log="$LOG_DIR/declared-pi-audit.log"

    ( cd "$REPO_ROOT" && exec cargo run --locked --quiet -j "$JOBS" -p codex-ingest --bin declared_pi_shipping_audit ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        stage_fail declared-pi-audit "unredacted PI-declared record or unverified LICENSE.json claim (exit $status) — $log"
        return
    fi

    if ! grep -q '^declared-pi-audit: CLEAN' "$log"; then
        stage_fail declared-pi-audit "binary exited 0 without reporting CLEAN — $log"
        return
    fi

    stage_pass declared-pi-audit "clean"
}

# Stage: driver-selftest
#
# Runs scripts/tests/test_run_desktop_driver.sh — the self-test for
# apps/desktop/.claude/skills/run-desktop/driver.sh.
#
# Why this is a gate stage. The driver is the only mechanism that satisfies the
# "drive it on screen" acceptance item, and the tranche/7 retrospective ranks
# on-screen driving as the sole mechanism reaching the "wired into a twin the
# sheet doesn't read" defect class — 14% of that tranche's corrections, a class
# no passing test can reach by construction. When the driver breaks, that whole
# class stops being detectable and nothing says so: five agents invoked
# `driver.sh launch` during the first corpus-wide catch-up run, not one left a
# state file, three independently reported the same wrong root cause, and every
# player-visible family that run ingested shipped without on-screen
# verification. Nothing in the gate noticed.
#
# No build, no display, seconds to run: it drives throwaway decoy processes.
# ---------------------------------------------------------------------------
run_driver_selftest() {
    stage_start "driver-selftest — scripts/tests/test_run_desktop_driver.sh"
    local log="$LOG_DIR/driver-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_run_desktop_driver.sh"

    if [[ ! -f "$script" ]]; then
        stage_fail driver-selftest "self-test script missing at scripts/tests/test_run_desktop_driver.sh"
        return
    fi

    bash "$script" >"$log" 2>&1
    local status=$?

    local tally
    tally=$(sed -n 's/^passed: \([0-9]*\)  failed: \([0-9]*\)$/\1 passed, \2 failed/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail driver-selftest "self-test exit $status${tally:+; $tally} — $log"
        return
    fi

    # Same 0-matched guard the other self-test stages carry: a self-test that
    # discovered no cases proves nothing while looking identical to one that
    # passed them all.
    local passed
    passed=$(sed -n 's/^passed: \([0-9]*\).*$/\1/p' "$log" | tail -1)
    if [[ -z "$passed" || "$passed" -eq 0 ]]; then
        stage_fail driver-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass driver-selftest "${tally:-$passed cases passed}"
}

run_audit_selftest() {
    stage_start "audit-selftest — scripts/tests/test_identifier_discipline_audit.sh"
    local log="$LOG_DIR/audit-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_identifier_discipline_audit.sh"

    if [[ ! -f "$script" ]]; then
        stage_fail audit-selftest "self-test script missing at scripts/tests/test_identifier_discipline_audit.sh"
        return
    fi

    bash "$script" >"$log" 2>&1
    local status=$?

    local tally
    tally=$(sed -n 's/^passed: \([0-9]*\)  failed: \([0-9]*\)$/\1 passed, \2 failed/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail audit-selftest "self-test exit $status${tally:+; $tally} — $log"
        return
    fi

    # A self-test that discovers no cases proves nothing -- the same
    # 0-tests-matched failure mode other stages in this file guard against.
    local passed
    passed=$(sed -n 's/^passed: \([0-9]*\).*$/\1/p' "$log" | tail -1)
    if [[ -z "$passed" || "$passed" -eq 0 ]]; then
        stage_fail audit-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass audit-selftest "${tally:-$passed cases passed}"
}

# ---------------------------------------------------------------------------
# Stage: reclaim-selftest
#
# Runs scripts/tests/test_reclaim_orphan_targets.sh — the self-test for
# scripts/reclaim.sh's orphaned codex-target-* coverage and its liveness
# guards. Sits next to audit-selftest because it holds the same lesson: an
# unverified gate is worth little, and reclaim.sh guarding the #1 recorded
# incident class (disk-full/disk-pressure, 43 of ~60 incidents as of
# 2026-08-11) must not become another one. The safety property under test —
# never delete a live agent's target dir — is the difference between a
# reclaimed 27G and a destroyed 30-minute rebuild.
# ---------------------------------------------------------------------------

run_reclaim_selftest() {
    stage_start "reclaim-selftest — scripts/tests/test_reclaim_orphan_targets.sh"
    local log="$LOG_DIR/reclaim-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_reclaim_orphan_targets.sh"

    if [[ ! -f "$script" ]]; then
        stage_fail reclaim-selftest "self-test script missing at scripts/tests/test_reclaim_orphan_targets.sh"
        return
    fi

    bash "$script" >"$log" 2>&1
    local status=$?

    local tally
    tally=$(sed -n 's/^passed: \([0-9]*\)  failed: \([0-9]*\)$/\1 passed, \2 failed/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail reclaim-selftest "self-test exit $status${tally:+; $tally} — $log"
        return
    fi

    # A self-test that discovers no cases proves nothing — same guard the
    # audit-selftest stage carries.
    local passed
    passed=$(sed -n 's/^passed: \([0-9]*\).*$/\1/p' "$log" | tail -1)
    if [[ -z "$passed" || "$passed" -eq 0 ]]; then
        stage_fail reclaim-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass reclaim-selftest "${tally:-$passed cases passed}"
}

# ---------------------------------------------------------------------------
# Stage: corpus-sweep-selftest
#
# Runs scripts/tests/test_corpus_literal_sweep.sh — the detection self-test
# for the `corpus_literal_sweep` binary. Same lesson as audit-selftest and
# reclaim-selftest, and the reason it is a stage rather than something someone
# remembers to run: the sweep below is the ONLY instrument that can confirm a
# `static` unit's bar, and an instrument whose ability to say NO is untested
# emits its CLEAN token with identical confidence whether it is working or
# dead. Two gates in this repo have already shipped with exactly that defect.
#
# Cheap after the first build, and it never reads the real corpus — every case
# runs against a synthetic repo root and a synthetic PCGen corpus under mktemp.
# ---------------------------------------------------------------------------

run_corpus_sweep_selftest() {
    stage_start "corpus-sweep-selftest — scripts/tests/test_corpus_literal_sweep.sh"
    local log="$LOG_DIR/corpus-sweep-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_corpus_literal_sweep.sh"

    if [[ ! -f "$script" ]]; then
        stage_fail corpus-sweep-selftest "self-test script missing at scripts/tests/test_corpus_literal_sweep.sh"
        return
    fi

    bash "$script" >"$log" 2>&1
    local status=$?

    local tally
    tally=$(sed -n 's/^passed: \([0-9]*\)  failed: \([0-9]*\)$/\1 passed, \2 failed/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail corpus-sweep-selftest "self-test exit $status${tally:+; $tally} — $log"
        return
    fi

    # A self-test that discovers no cases proves nothing — the same guard
    # audit-selftest and reclaim-selftest each carry.
    local passed
    passed=$(sed -n 's/^passed: \([0-9]*\).*$/\1/p' "$log" | tail -1)
    if [[ -z "$passed" || "$passed" -eq 0 ]]; then
        stage_fail corpus-sweep-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass corpus-sweep-selftest "${tally:-$passed cases passed}"
}

# ---------------------------------------------------------------------------
# Stage: corpus-sweep
#
# Runs `corpus_literal_sweep` over every shipped record in `data/corpus/` and
# the real PCGen corpus. This is the corpus-literal byte-equality check a
# `static` unit's bar names: `wiring_class` calls a record `static` when its
# whole token closure is literal magnitudes, which makes "the shipped bytes
# equal the corpus bytes" a bar that is knowable WITHOUT any consumer-delta
# probe — and that nothing checked until this stage existed.
#
# FULL only, and deliberately a FAILURE rather than a skip when the corpus is
# absent: `v06_corpus_trap_report` prints `SKIP: no PCGen corpus`, and a skip
# is exactly how a gate dies without anyone noticing. The corpus location is
# `PCGEN_CORPUS_ROOT`, defaulting to `$HOME/workspace/repos/pcgen/data` — the
# same HOME-relative default `v06_work_inventory` uses, per SD-27 decisions.md
# §30 (workspace/ is Syncthing-synced; an absolute other-user path is not).
# The cheap, build-free, whole-cone check that this stage's absent-corpus
# failure mode should point you at FIRST is `preflight-oracle` (above,
# earlier in both stage sets) — it names the exact fetch command. This stage
# additionally sha256-checks every CITED corpus file's bytes, which
# `preflight-oracle` does not: complementary, not redundant.
#
# The record count is a FLOOR in scripts/verify-baselines.env, same direction
# as the test counts: the population growing is fine, the population silently
# shrinking is the failure this repo has actually suffered.
# ---------------------------------------------------------------------------

run_corpus_sweep() {
    stage_start "corpus-sweep — cargo run --locked --bin corpus_literal_sweep  (repo root)"
    local log="$LOG_DIR/corpus-sweep.log"

    ( cd "$REPO_ROOT" && exec cargo run --locked --quiet -j "$JOBS" -p codex-ingest --bin corpus_literal_sweep ) >"$log" 2>&1
    local status=$?

    local summary
    summary=$(sed -n 's/^corpus-literal-sweep: \([0-9]* records examined.*\)$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail corpus-sweep "byte-level mismatch, absent corpus, or malformed record (exit $status) — $log"
        return
    fi

    # Exit 0 without the CLEAN token means the binary took a path nobody
    # intended — the pi-sweep stage carries the identical guard for the
    # identical reason.
    if ! grep -q '^corpus-literal-sweep: CLEAN' "$log"; then
        stage_fail corpus-sweep "binary exited 0 without reporting CLEAN — $log"
        return
    fi

    # A sweep that examined nothing asserts nothing. The binary exits 2 on a
    # zero population on its own; this is the second, independent reading of
    # the same fact, because the one failure this check exists to prevent is
    # the binary silently changing what it counts.
    local examined tokens
    examined=$(sed -n 's/^corpus-literal-sweep: \([0-9]*\) records examined.*$/\1/p' "$log" | tail -1)
    tokens=$(sed -n 's/^corpus-literal-sweep: .* \([0-9]*\) tokens compared.*$/\1/p' "$log" | tail -1)
    if [[ -z "$examined" || "$examined" -eq 0 || -z "$tokens" || "$tokens" -eq 0 ]]; then
        stage_fail corpus-sweep "0 records or 0 tokens compared — the sweep asserts nothing — $log"
        return
    fi
    if (( examined < BASELINE_CORPUS_LITERAL_RECORDS )); then
        stage_fail corpus-sweep "population shrank: $examined records examined, baseline floor is $BASELINE_CORPUS_LITERAL_RECORDS — $log"
        return
    fi
    if (( examined > BASELINE_CORPUS_LITERAL_RECORDS )); then
        note "BASELINE_CORPUS_LITERAL_RECORDS=$examined (was $BASELINE_CORPUS_LITERAL_RECORDS)"
    fi
    actual "BASELINE_CORPUS_LITERAL_RECORDS=$examined"

    stage_pass corpus-sweep "${summary:-clean}"
}

# ---------------------------------------------------------------------------
# Stage: rules-schema-check
#
# SD-37 E2.2. `schemas/rules/*.schema.json` is the published contract of the sheet-rule package
# (`SheetRule`, `VarTable`), generated from the serde types in `src/rules_core/sheet_rule.rs` by
# the `sheet_rule::schema_publish_tests` test (a test-only `schemars` derive). The stage
# regenerates every schema into a scratch directory and diffs it against the published files, so a
# type change with no regeneration, and a hand edit of a published file, both turn it red. It also
# runs the test in compare mode, which fails on drift on its own.
# ---------------------------------------------------------------------------
run_rules_schema_check() {
    stage_start "rules-schema-check — regenerate schemas/rules/*.schema.json from the serde types and diff"
    local log="$LOG_DIR/rules-schema-check.log"
    local scratch="$LOG_DIR/rules-schema-regen"
    rm -rf "$scratch"
    mkdir -p "$scratch"
    {
        ( cd "$REPO_ROOT" && RULES_SCHEMA_OUT="$scratch" cargo test --locked -j "$JOBS" --lib sheet_rule::schema_publish_tests::published_schemas_match_the_serde_types -- --test-threads=8 ) 2>&1
        echo "--- regenerated vs published (diff -r) ---"
        diff -r "$scratch" "$REPO_ROOT/schemas/rules"
        echo "diff exit $?"
        ( cd "$REPO_ROOT" && cargo test --locked -j "$JOBS" --lib sheet_rule::schema_publish_tests -- --test-threads=8 ) 2>&1
    } >"$log" 2>&1
    local regen_ok diff_ok test_ok
    regen_ok=$(awk '/^test result: ok\. 1 passed/ {n++} END {print n+0}' "$log")
    diff_ok=$(awk '/^diff exit 0$/ {n++} END {print n+0}' "$log")
    test_ok=$(awk '/^test result: ok\. 3 passed/ {n++} END {print n+0}' "$log")
    if [[ "$regen_ok" -ne 1 || "$diff_ok" -ne 1 || "$test_ok" -ne 1 ]]; then
        stage_fail rules-schema-check "a published schema drifts from the serde types, or a schema test did not run (regen=$regen_ok diff=$diff_ok tests=$test_ok) — $log"
        return
    fi
    stage_pass rules-schema-check "$(ls "$REPO_ROOT/schemas/rules"/*.schema.json | wc -l) schemas regenerate byte-equal; 3 schema tests pass"
}

# ---------------------------------------------------------------------------
# Stage: sheet-rules-check
#
# Runs `cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --check` -- `AT-35-E2-001`
# (`docs/stc/stc-35-corpus-sheet-completion/epic-breakdown.md`): the generated
# `data/sheet_rules/` package equals a fresh conversion of every
# `docs/work-inventory.json` unit byte for byte, carries no source-format
# literal (`BONUS:`, `DEFINE:`, `PRE<X>:`, `%CHOICE`, `CL=`, `TYPE=`, `%<n>`),
# every referenced variable has a `_vars/` table, and converted + refused sums
# to the population. Needs the pinned oracle checkout (`preflight-oracle`).
# ---------------------------------------------------------------------------
run_sheet_rule_convert_check() {
    stage_start "sheet-rules-check — cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --check  (repo root)"
    local log="$LOG_DIR/sheet-rules-check.log"
    ( cd "$REPO_ROOT" && exec cargo run --locked --quiet -j "$JOBS" -p codex-ingest --bin sheet_rule_convert -- --check ) >"$log" 2>&1
    local status=$?
    if [[ "$status" -ne 0 ]]; then
        stage_fail sheet-rules-check "package stale, source-format literal, or a variable with no table (exit $status) — $log"
        return
    fi
    local line
    line=$(grep -E '^records=[0-9]+ converted=[0-9]+ refused=[0-9]+ .*verdict=PASS' "$log" | tail -n 1)
    if [[ -z "$line" ]]; then
        stage_fail sheet-rules-check "binary exited 0 without a verdict=PASS line — $log"
        return
    fi
    stage_pass sheet-rules-check "$line"
}

# ---------------------------------------------------------------------------
# Stage: sf-sheet-rules-check
#
# SD-37 E3.4 (`docs/stc/stc-37-starfinder-1e/epic-breakdown.md` E3.4): the Starfinder
# package and corpus are fresh. Runs, from the repo root,
#   cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --check
#   cargo run --locked -p codex-ingest --bin sf_corpus -- --check
# -- `data/starfinder-1e/sheet_rules/` equals a fresh conversion of the converted books' units
# of `docs/work-inventory.starfinder-1e.json` byte for byte (same literal and variable-table
# checks as sheet-rules-check), and `data/starfinder-1e/corpus/` equals a fresh licence-screened
# generation. Needs the pinned oracle checkout with data/starfinder (`preflight-oracle`).
# ---------------------------------------------------------------------------
run_sf_sheet_rules_check() {
    stage_start "sf-sheet-rules-check — sheet_rule_convert --system starfinder-1e --check; sf_corpus --check  (repo root)"
    local log="$LOG_DIR/sf-sheet-rules-check.log"
    {
        ( cd "$REPO_ROOT" && exec cargo run --locked --quiet -j "$JOBS" -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --check )
        echo "convert_exit=$?"
        ( cd "$REPO_ROOT" && exec cargo run --locked --quiet -j "$JOBS" -p codex-ingest --bin sf_corpus -- --check )
        echo "corpus_exit=$?"
    } >"$log" 2>&1
    if ! grep -qx 'convert_exit=0' "$log" || ! grep -qx 'corpus_exit=0' "$log"; then
        stage_fail sf-sheet-rules-check "Starfinder package or corpus stale, or an input missing ($(grep -E '^(convert|corpus)_exit=' "$log" | tr '\n' ' ')) — $log"
        return
    fi
    local pkg corpus
    pkg=$(grep -E '^records=[0-9]+ converted=[0-9]+ refused=[0-9]+ .*verdict=PASS' "$log" | tail -n 1)
    corpus=$(grep -E '^records=[0-9]+ redacted=[0-9]+ .*verdict=PASS' "$log" | tail -n 1)
    if [[ -z "$pkg" || -z "$corpus" ]]; then
        stage_fail sf-sheet-rules-check "a binary exited 0 without its verdict=PASS line — $log"
        return
    fi
    stage_pass sf-sheet-rules-check "package: $pkg; corpus: $corpus"
}

# ---------------------------------------------------------------------------
# Stage: corpus-trap-audit-selftest
#
# Runs scripts/tests/test_corpus_trap_audit_baseline.sh — the detection
# self-test for the comparator `corpus-trap-audit` below decides its verdict
# with. Same reasoning as corpus-sweep-selftest: this gate must stay green
# over SD-33's registered inherited debt while failing instantly on a
# `wiring-class-mismatch` recurrence, and a comparator that lost its ability
# to say NO would look identical from the outside. `SD30-CARRY-001` drove
# that same check to 0 on 2026-08-14 and it regressed to 7,015 defects
# unnoticed, because nothing re-ran it.
#
# QUICK as well as FULL: synthetic payloads only, never reads the corpus.
# ---------------------------------------------------------------------------

run_corpus_trap_audit_selftest() {
    stage_start "corpus-trap-audit-selftest — scripts/tests/test_corpus_trap_audit_baseline.sh"
    local log="$LOG_DIR/corpus-trap-audit-selftest.log"
    local script="$REPO_ROOT/scripts/tests/test_corpus_trap_audit_baseline.sh"

    if [[ ! -f "$script" ]]; then
        stage_fail corpus-trap-audit-selftest "self-test script missing at scripts/tests/test_corpus_trap_audit_baseline.sh"
        return
    fi

    bash "$script" >"$log" 2>&1
    local status=$?

    local tally
    tally=$(sed -n 's/^passed: \([0-9]*\)  failed: \([0-9]*\)$/\1 passed, \2 failed/p' "$log" | tail -1)

    if (( status != 0 )); then
        stage_fail corpus-trap-audit-selftest "self-test exit $status${tally:+; $tally} — $log"
        return
    fi

    local passed
    passed=$(sed -n 's/^passed: \([0-9]*\).*$/\1/p' "$log" | tail -1)
    if [[ -z "$passed" || "$passed" -eq 0 ]]; then
        stage_fail corpus-trap-audit-selftest "0 cases ran — the self-test asserts nothing — $log"
        return
    fi

    stage_pass corpus-trap-audit-selftest "${tally:-$passed cases passed}"
}

# ---------------------------------------------------------------------------
# Stage: corpus-trap-audit
#
# Runs `v06_corpus_trap_report --audit --json` -- `AT-34-E1-007`
# (`docs/stc/stc-34-book-completion/epic-breakdown.md`), closing a gap
# `forward-scope-register.md` C1.8 carried unclosed through SD-31, SD-32,
# and SD-33: this cross-checks every already-ingested `data/corpus/**`
# record's `wiring_class` and citation against a fresh re-derivation from
# the real PCGen `.lst` source it cites, catching drift a stale cache
# value cannot self-report. FULL only (needs the real PCGen corpus,
# `PCGEN_CORPUS_ROOT`), placed next to `corpus-sweep`, same dependency and
# the same "fail loudly, never skip" posture on an absent corpus.
#
# **Own timeout wrapper is part of this stage's deliverable**
# (`epic-breakdown.md`'s AT-34-E1-007 evidence, citing
# `forward-scope-register.md D1.2`: a sibling stage,
# the now-retired `site-dashboard-check`, hung for two full 600s producer timeouts with
# *no* wrapper in either `verify.sh` or the script it called, across three
# separate diffs, before anyone noticed). `CORPUS_TRAP_AUDIT_TIMEOUT_S`
# overrides the default, the same `${VAR:-default}` shape every other
# tunable in this file already uses.
#
# **Population is computed independently of the binary's own output**, the
# same reasoning `corpus-sweep`'s own independent `examined`/`tokens`
# parse and `pi-sweep`'s CLEAN-token guard already carry: this stage's
# `find`-based count of every `data/corpus/<book>/<kind>/*.json` file
# mirrors `audit_ingested_cache`'s own book/kind/record walk
# (`src/pcgen_import/corpus_traps.rs`) exactly -- a vacuous PASS naming no
# population fails the stage (`workflow-instruction.md §12` row 15).
# ---------------------------------------------------------------------------

run_corpus_trap_audit() {
    local timeout_s="${CORPUS_TRAP_AUDIT_TIMEOUT_S:-300}"
    stage_start "corpus-trap-audit — timeout ${timeout_s}s cargo run --locked --bin v06_corpus_trap_report -- --audit --json"
    local log="$LOG_DIR/corpus-trap-audit.log"

    # Independent population count: same 3-level book/kind/record walk
    # `audit_ingested_cache` performs, computed here rather than trusted
    # from the binary's own report.
    local population
    population=$(find "$REPO_ROOT/data/corpus" -mindepth 3 -maxdepth 3 -type f -name '*.json' 2>/dev/null | wc -l | tr -d ' ')

    ( cd "$REPO_ROOT" && exec timeout "${timeout_s}s" cargo run --locked --quiet -j "$JOBS" -p codex-ingest --bin v06_corpus_trap_report -- --audit --json ) >"$log" 2>&1
    local status=$?

    if (( status == 124 )); then
        stage_fail corpus-trap-audit "timed out after ${timeout_s}s bounding its own runtime; population=${population:-?} not fully examined — $log"
        return
    fi
    if (( status == 1 )); then
        stage_fail corpus-trap-audit "usage/IO error (exit 1) — corpus absent or PCGEN_CORPUS_ROOT misconfigured, not a skip — $log"
        return
    fi

    # Per-kind verdict, not an aggregate `defects == 0`. SD-34
    # `decisions.md` §13 rules the four trap kinds SD-33 registered in
    # `forward-scope-register.md` D1.1 to stay REGISTERED, NOT ABSORBED --
    # reported at their own counts, by name, every run -- while leaving
    # AT-34-E1-007's `exits 0` bar unchanged. An aggregate check cannot hold
    # both: it is blind to which kind moved, so it stays red forever over
    # registered debt and tells nobody anything, decaying into exactly the
    # unwired gate this stage exists to end. The comparator is a ratchet on
    # named kinds -- an unregistered kind, a kind above its pin, or a kind
    # below its pin all FAIL -- and it is itself covered by
    # `corpus-trap-audit-selftest`, which mutation-proves its ability to say
    # NO. That is strictly more information than the aggregate it replaces.
    local verdict
    verdict=$(python3 "$REPO_ROOT/scripts/corpus_trap_audit_baseline.py" "$log" 2>&1)
    local verdict_status=$?

    local tally
    tally=$(sed -n 's/^tally=//p' <<<"$verdict")

    if (( verdict_status == 1 )); then
        stage_fail corpus-trap-audit "could not parse --json output ($(sed -n 's/^PARSE_ERROR=//p' <<<"$verdict" | head -1)) — $log"
        return
    fi

    # The binary exits 2 while any DEFECT stands, including registered debt.
    # 0 and 2 both hand the verdict to the comparator; anything else is the
    # stage's own problem and fails here.
    if (( status != 0 && status != 2 )); then
        stage_fail corpus-trap-audit "unexpected exit $status — ${tally:-no tally} — $log"
        return
    fi

    if (( verdict_status != 0 )); then
        local why
        why=$(sed -n 's/^reason=//p' <<<"$verdict" | paste -sd '; ' -)
        stage_fail corpus-trap-audit "records_examined=${population:-?} ${tally} — ${why} — $log"
        return
    fi

    # A pass naming no population is vacuous (`workflow-instruction.md §12`
    # row 15) -- the same guard the population count above exists for.
    if [[ -z "${population:-}" || "${population:-0}" -eq 0 ]]; then
        stage_fail corpus-trap-audit "examined 0 records — a vacuous pass is not a pass — $log"
        return
    fi

    stage_pass corpus-trap-audit "records_examined=${population} ${tally} — all defect kinds at their registered counts"
}

# ---------------------------------------------------------------------------
# Stage: supersession-gate
#
# Runs `scripts/supersession_register_gate.py` against the committed
# `docs/stc/stc-31-corpus-closure-grind/artifacts/SUPERSESSION-REGISTER.json`
# (SD31-D10-REGISTER-001, `decisions.md` Decision 10 + its amendment). For
# every `objects[]` entry it RE-DERIVES both sides' raw `.lst` row from the
# pinned oracle (never trusts the register's own cached copy) and refuses
# the entry if the two are not still field-identical after stripping
# provenance/pricing tokens — a corpus drift or a hand-edited entry both
# fail here. It also refuses any entry naming `pathfinder_unchained` or
# `mythic_adventures` without a `reprint_proof` (default: variant, not a
# reprint), any entry naming `core_essentials` (Decision 9: not a book),
# and a backwards SOURCEDATE order. FULL only (needs the pinned oracle),
# placed immediately after `corpus-sweep`, same dependency.
# ---------------------------------------------------------------------------

run_supersession_gate() {
    stage_start "supersession-gate — python3 scripts/supersession_register_gate.py"
    local log="$LOG_DIR/supersession-gate.log"
    local script="$REPO_ROOT/scripts/supersession_register_gate.py"
    local register="$REPO_ROOT/data/supersession-register.json"

    if [[ ! -f "$script" ]]; then
        stage_fail supersession-gate "script missing at scripts/supersession_register_gate.py"
        return
    fi
    if [[ ! -f "$register" ]]; then
        stage_fail supersession-gate "register missing at data/supersession-register.json"
        return
    fi

    ( cd "$REPO_ROOT" && exec python3 "$script" --register "$register" ) >"$log" 2>&1
    local status=$?

    local checked
    checked=$(sed -n 's/^supersession_register_gate: \([0-9]*\) objects checked.*$/\1/p' "$log" | tail -1)

    if (( status != 0 )); then
        printf '    FAIL: at least one register entry was refused. From the log:\n'
        grep -A20 '  FAIL:' "$log" | sed 's/^/        /'
        stage_fail supersession-gate "exit $status — $log"
        return
    fi

    if ! grep -q '^  OK:' "$log"; then
        stage_fail supersession-gate "binary exited 0 without reporting OK — $log"
        return
    fi

    stage_pass supersession-gate "${checked:-0} objects, all clean"
}

run_class_dump() {
    stage_start "class-dump — cargo run --locked --bin v06_class_state_dump  (repo root)"
    local log="$LOG_DIR/class-dump.log"
    local json="$LOG_DIR/class-dump.json"
    ( cd "$REPO_ROOT" && exec cargo run --locked --quiet -j "$JOBS" --bin v06_class_state_dump ) >"$json" 2>"$log"
    local status=$?

    if (( status != 0 )); then
        stage_fail class-dump "binary exit $status — $log"
        return
    fi

    local report
    report=$(python3 - "$json" "$BASELINE_COMPUTED_CLASSES" <<'PY'
import json, sys

path, expected = sys.argv[1], int(sys.argv[2])
try:
    with open(path) as handle:
        doc = json.load(handle)
except Exception as exc:                       # shape change must be loud
    print(f"FAIL unparseable dump: {exc}")
    raise SystemExit(0)

classes = doc.get("classes")
if not isinstance(classes, list):
    print("FAIL dump carries no `classes` list")
    raise SystemExit(0)

blocked = [c.get("id", "?") for c in classes if c.get("levels_blocked")]
total = len(classes)

if blocked:
    print(f"FAIL {len(blocked)} of {total} classes blocked: {', '.join(sorted(blocked))}")
elif total < expected:
    print(f"FAIL only {total} classes in the dump, expected at least {expected}")
else:
    print(f"OK {total}/{total} computing")
    print(f"ACTUAL BASELINE_COMPUTED_CLASSES={total}")
PY
)
    local py_status=$?
    if (( py_status != 0 )); then
        stage_fail class-dump "dump parser exit $py_status — $json"
        return
    fi

    local verdict; verdict=$(printf '%s\n' "$report" | head -1)
    local measured; measured=$(printf '%s\n' "$report" | sed -n 's/^ACTUAL //p')
    [[ -n "$measured" ]] && actual "$measured"

    case "$verdict" in
        OK*)   stage_pass class-dump "${verdict#OK }" ;;
        *)     stage_fail class-dump "${verdict#FAIL } — $json" ;;
    esac
}

run_class_census() {
    stage_start "class-census — cargo run --locked --bin class_census -- --json  (repo root)"
    local log="$LOG_DIR/class-census.log"
    local json="$LOG_DIR/class-census.json"
    ( cd "$REPO_ROOT" && exec cargo run --locked --quiet -j "$JOBS" --bin class_census -- --json "$json" ) >"$log" 2>&1
    local status=$?

    if (( status != 0 )); then
        stage_fail class-census "binary exit $status — $log"
        return
    fi

    # Baselines can only rise (mirrors `run_class_dump`'s own posture): the
    # stage fails if ANY of the four measured floors §2 declares drops
    # below what was last recorded in scripts/verify-baselines.env, never
    # on a rise. F0-check finding 6: this used to check only
    # `BASELINE_CENSUS_IDS`/`BASELINE_CENSUS_COMPUTED` -- the other two
    # (`BASELINE_CENSUS_PRESTIGE_ALONE_BLOCKED`/`BASELINE_CENSUS_MIX_COMPUTED`)
    # were declared in verify-baselines.env with no consumer at all. The
    # check itself now lives in scripts/check_class_census_baselines.py
    # (unit-tested by scripts/tests/test_check_class_census_baselines.py,
    # including a negative control per baseline) rather than an inline,
    # untested heredoc.
    local report
    report=$(cd "$REPO_ROOT" && python3 scripts/check_class_census_baselines.py "$json" \
        --baseline-ids "$BASELINE_CENSUS_IDS" \
        --baseline-computed "$BASELINE_CENSUS_COMPUTED" \
        --baseline-prestige-alone-blocked "$BASELINE_CENSUS_PRESTIGE_ALONE_BLOCKED" \
        --baseline-mix-computed "$BASELINE_CENSUS_MIX_COMPUTED" \
        --baseline-prestige-mix-computed "$BASELINE_CENSUS_PRESTIGE_MIX_COMPUTED")
    local py_status=$?

    while IFS= read -r line; do
        [[ -n "$line" ]] && actual "$line"
    done < <(printf '%s\n' "$report" | sed -n 's/^ACTUAL //p')

    if (( py_status != 0 )); then
        local fail_lines; fail_lines=$(printf '%s\n' "$report" | grep '^FAIL ' | tr '\n' ';')
        stage_fail class-census "${fail_lines:-baseline check exit $py_status} — $json"
        return
    fi

    # F0e: the same stage also checks docs/architecture/status.md's
    # generated class-coverage table for drift against THIS run's own
    # freshly-produced census JSON (never a second `cargo run` -- `--json`
    # reuses the file already written above), so a census that moves
    # without a regenerated table fails this stage, not a separate one.
    local table_log="$LOG_DIR/class-census-table.log"
    ( cd "$REPO_ROOT" && exec python3 scripts/gen_class_status_table.py --json "$json" --check ) >"$table_log" 2>&1
    local table_status=$?
    if (( table_status != 0 )); then
        stage_fail class-census "status.md class-coverage table drift (exit $table_status) — $table_log"
        return
    fi

    local ok_line; ok_line=$(printf '%s\n' "$report" | grep '^OK ' | head -1)
    stage_pass class-census "${ok_line#OK }; $(tail -1 "$table_log")"
}

# ---------------------------------------------------------------------------
# Run
# ---------------------------------------------------------------------------

MODE_LABEL="$MODE"
(( ${#ONLY_STAGES[@]} > 0 )) && MODE_LABEL="--only"
say "codex verify — mode: $MODE_LABEL, jobs: $JOBS"
say "repo:  $REPO_ROOT"
say "logs:  $LOG_DIR"

for stage in "${SELECTED[@]}"; do
    case "$stage" in
        preflight-disk)      run_preflight_disk ;;
        preflight-oracle)    run_preflight_oracle ;;
        oracle-pin-selftest) run_oracle_pin_selftest ;;
        producer-selftest)   run_producer_selftest ;;
        doneness-selftest)   run_doneness_selftest ;;
        package-name-guard-selftest) run_package_name_guard_selftest ;;
        package-name-guard)  run_package_name_guard ;;
        name-terms)          run_name_terms ;;
        slow-list-check)     run_slow_list_check ;;
        doc-links-selftest)  run_doc_links_selftest ;;
        doc-links)           run_doc_links ;;
        test-inventory)      run_test_inventory ;;
        book-registry)       run_book_registry ;;
        pi-redaction-selftest) run_pi_redaction_selftest ;;
        provenance-selftest) run_provenance_selftest ;;
        reachability-audit-selftest) run_reachability_audit_selftest ;;
        reachability-audit)  run_reachability_audit ;;
        groundtruth-guard-selftest) run_groundtruth_guard_selftest ;;
        supersession-gate-selftest) run_supersession_gate_selftest ;;
        shape-coverage-standing-gate-selftest) run_shape_coverage_standing_gate_selftest ;;
        shape-coverage-standing-gate) run_shape_coverage_standing_gate ;;
        cycle-scope-gate-selftest) run_cycle_scope_gate_selftest ;;
        missing-engine-tables) run_missing_engine_tables ;;
        corpus-bundle)       run_corpus_bundle ;;
        tauri-resources-tracked) run_tauri_resources_tracked ;;
        pcgen-residue-gate)  run_pcgen_residue_gate ;;
        crate-wall)          run_crate_wall ;;
        token-coverage-selftest) run_token_coverage_selftest ;;
        token-coverage)      run_token_coverage ;;
        pi-sweep)            run_pi_sweep ;;
        declared-pi-audit)   run_declared_pi_audit ;;
        audit-selftest)      run_audit_selftest ;;
        reclaim-selftest)    run_reclaim_selftest ;;
        driver-selftest)     run_driver_selftest ;;
        corpus-sweep-selftest) run_corpus_sweep_selftest ;;
        corpus-trap-audit-selftest) run_corpus_trap_audit_selftest ;;
        corpus-sweep)        run_corpus_sweep ;;
        sheet-rules-check) run_sheet_rule_convert_check ;;
        sf-sheet-rules-check) run_sf_sheet_rules_check ;;
        rules-schema-check) run_rules_schema_check ;;
        corpus-trap-audit)   run_corpus_trap_audit ;;
        supersession-gate)   run_supersession_gate ;;
        root-lib)            run_root_lib ;;
        root-full)           run_root_full ;;
        ingest-full)         run_ingest_full ;;
        packs-full)          run_packs_full ;;
        desktop)             run_desktop ;;
        slow)                run_slow ;;
        frontend-install)    run_frontend_install ;;
        frontend-test)       run_frontend_test ;;
        frontend-typecheck)  run_frontend_typecheck ;;
        clippy)              run_clippy ;;
        class-dump)          run_class_dump ;;
        class-census)        run_class_census ;;
    esac
done

# ---------------------------------------------------------------------------
# Summary
# ---------------------------------------------------------------------------

hr
say "SUMMARY"
say "  passed:  ${#PASS_NAMES[@]}  ${PASS_NAMES[*]:-}"
if (( ${#FAIL_NAMES[@]} > 0 )); then
    say "  FAILED:  ${#FAIL_NAMES[@]}  ${FAIL_NAMES[*]}"
fi
if (( ${#SLOT_WAIT_NAMES[@]} > 0 )); then
    say "  slot wait ran out: ${SLOT_WAIT_NAMES[*]}  (no cargo slot within the wait; not test failures; run these stages again)"
fi

if (( ${#NOTES[@]} > 0 )); then
    say ""
    say "BASELINE NOTES (not failures — update deliberately):"
    for n in "${NOTES[@]}"; do say "  - $n"; done
fi

if (( SHOW_ACTUALS == 1 )); then
    say ""
    say "MEASURED (scripts/verify-baselines.env format):"
    for a in "${ACTUALS[@]}"; do say "  $a"; done
fi

# ---------------------------------------------------------------------------
# Retrospective event
#
# Runs after every stage has finished and its own status is discarded, so it
# is incapable of turning a FAIL into a PASS or the reverse — the one property
# that matters, given point 3 above. Every way it could go wrong (no python3,
# no emitter, a bad schema) collapses to a no-op: a missing event is a gap in
# a retrospective, whereas a verify.sh that fails because its logging failed
# would be a gate nobody trusts.
# ---------------------------------------------------------------------------

RESULT=PASS
(( ${#FAIL_NAMES[@]} > 0 )) && RESULT=FAIL

emit_retro_event() {
    [[ -z "${RETRO_DISABLE:-}" ]] || return 0
    local emitter="$SCRIPT_DIR/retro.py"
    [[ -f "$emitter" ]] || return 0
    command -v python3 >/dev/null 2>&1 || return 0

    local passed_csv="" failed_csv=""
    (( ${#PASS_NAMES[@]} > 0 )) && passed_csv=$(IFS=,; printf '%s' "${PASS_NAMES[*]}")
    (( ${#FAIL_NAMES[@]} > 0 )) && failed_csv=$(IFS=,; printf '%s' "${FAIL_NAMES[*]}")

    # `--mode=` and not `--mode `: MODE_LABEL is literally "--only" for an
    # --only run, and a separate argument beginning with a dash is read as the
    # next flag rather than as this one's value. The whole emission then fails
    # with a usage error that the `|| true` below swallows in silence.
    local args=(
        "$emitter" verification
        --source verify.sh
        --derived
        --mode="$MODE_LABEL"
        --result "$RESULT"
        --log-dir "$LOG_DIR"
        --duration-seconds "$SECONDS"
        --quiet
    )
    [[ -n "$passed_csv" ]] && args+=(--stages-passed "$passed_csv")
    [[ -n "$failed_csv" ]] && args+=(--stages-failed "$failed_csv")

    python3 "${args[@]}" >/dev/null 2>&1 || true
}

# Disk pressure, observed at the moment it is most likely to be true.
#
# The disk has hit 100% twice on this box, once livelocking a partition
# resize, and a full test sweep building ~490 binaries is the single largest
# consumer on it. Nobody remembers to record that afterwards, and by the time
# anyone looks the space has usually been reclaimed — so the one honest place
# to notice is here, right after the build that caused it.
#
# `dedupe_key` is per day per filesystem: a hundred verify runs on a bad day
# produce one event, not a hundred, so the count means "days under pressure"
# rather than "times anyone happened to run the gate".
emit_disk_pressure_event() {
    [[ -z "${RETRO_DISABLE:-}" ]] || return 0
    local emitter="$SCRIPT_DIR/retro.py"
    [[ -f "$emitter" ]] || return 0
    command -v python3 >/dev/null 2>&1 || return 0
    command -v df >/dev/null 2>&1 || return 0

    local threshold=${RETRO_DISK_THRESHOLD:-90}
    local used_pct mount
    read -r used_pct mount < <(df -P "$REPO_ROOT" 2>/dev/null | awk 'NR==2 { gsub(/%/, "", $5); print $5, $6 }')
    [[ "$used_pct" =~ ^[0-9]+$ ]] || return 0
    (( used_pct >= threshold )) || return 0

    python3 "$emitter" incident \
        --source verify.sh --derived \
        --impact "$mount at ${used_pct}% used after a verify run" \
        --detected-by "df, at the end of scripts/verify.sh" \
        --recurrence-key disk-pressure \
        --dedupe-key "disk-pressure:$(date -u +%Y-%m-%d):$mount" \
        --used-percent "$used_pct" \
        --quiet >/dev/null 2>&1 || true
}

emit_retro_event
emit_disk_pressure_event

# Only the full gate is a complete verification. Say so, so a --quick pass is
# never mistaken for one.
say ""
if (( ${#FAIL_NAMES[@]} > 0 )); then
    say "RESULT: FAIL — logs in $LOG_DIR"
    exit 1
fi
if [[ "$MODE" == quick && ${#ONLY_STAGES[@]} -eq 0 ]]; then
    say "RESULT: PASS (--quick subset only; run without --quick before merging)"
else
    say "RESULT: PASS"
fi
say "logs in $LOG_DIR"
exit 0
