#!/usr/bin/env bash
#
# run_tests.sh — the one door for test runs: a free test guest first, this box otherwise.
#
#   scripts/run_tests.sh [--clean] [--tree DIR] -- <command> [args...]
#   scripts/run_tests.sh --usage
#
# The command (a `cargo test ...`, `npm test`, a `scripts/verify.sh` mode, a smoke run) runs in the tree
# (default: the git tree of the current directory). The door takes the first guest whose lock is free and
# that answers ssh within 20 s, sends it the tree's HEAD commit (plus any uncommitted change, as a
# snapshot commit) as a git bundle over ssh, runs the command there, and streams the output back. When
# every guest is held or does not answer, the same command runs here at once, after the box has fewer
# than 3 cargo processes; every cargo the command then starts is counted again at its own start. Either way the caller gets the command's real exit code, and one result file
# (host, guest, SHA, command, exit code, seconds, reason) is written under $RUN_TESTS_STATE/results.
#
# A guest keeps its checkout and build folder between runs. `--clean` wipes the guest first with its
# webhook reset (the merge checks use it): refused while a deploy of the guests' host is running or a
# cargo process runs on the guest; the reset counts as started only when the answer carries
# X-Semaphore-Task-Id (no retry); then the door waits for the guest's new SSH host key and drops the old
# one from known_hosts. Secrets are read from Vault at run time, held in memory, and never printed.
#
# `--usage` prints, from the result files: runs on a guest, runs local, and local runs by reason. A local
# run while a guest was free (`local: guest free`) is a defect. When the send to a guest fails and the guest
# has under RUN_TESTS_MIN_FREE_GB (10) free, the door resets it once by the --clean path (no cargo process
# on it, no deploy running) and sends again; if that fails too it runs here and the reason says
# "out of disk" (`local: guest out of disk`).
#
# Configuration (environment, else the file $RUN_TESTS_CONFIG, default ~/.config/codex/test-guests.env;
# nothing about the lab is written in this script):
#   RUN_TESTS_GUESTS            "name=user@host:port:resetfield ..." in the order they are tried; empty = none
#   RUN_TESTS_RESET_SECRET      Vault KV path <mount>/<path> holding the reset fields, `header`, `integration_token`
#   RUN_TESTS_VAULT_ENV         AppRole file (VAULT_ADDR, VAULT_ROLE_ID, VAULT_SECRET_ID)
#   RUN_TESTS_DEPLOY_REPO, RUN_TESTS_DEPLOY_WORKFLOW   the GitHub workflow a reset must not overlap
#   RUN_TESTS_STATE (~/.local/state/codex-run-tests), RUN_TESTS_LOCK_LIMIT (14400 s),
#   RUN_TESTS_MAX_CARGO (3), RUN_TESTS_LOCAL_WAIT (2400 s), RUN_TESTS_RESET_WAIT (600 s)
#
# Shadow mode (test broker): with TEST_BROKER_URL set, the door also reads the broker's GET /status (bearer token from
# the file TEST_BROKER_TOKEN_FILE, 5 s timeout, RUN_TESTS_SHADOW_TIMEOUT to change it) and records in the result file's
# "shadow" key which machine the broker would have granted, beside the host the lock files chose. It never leases, and
# nothing it finds changes the run; with TEST_BROKER_URL unset nothing happens. A caller that sets RUN_TESTS_GUESTS
# empty gets "forced_empty": true in its result and a count in --usage.
#
# Screen runs: a command with a word naming `ui-smoke` needs a virtual display. A free guest is asked
# `command -v Xvfb` first and passed over (state "no Xvfb") when it has none; with no such guest it runs here.
#
# Wide-run gate (AGENTS.md rule 10): before any guest lock is taken, the door classifies the command. WIDE is:
#   - `slow_tier.py run ...` (any part of the slow tier),
#   - `verify.sh --release`, and `verify.sh` with none of --only, --quick, --plan, --list, -h, --help (the full set;
#     `scripts/verify.sh` with no --local reaches the door as `bash scripts/verify.sh --local ...`),
#   - `cargo test` with no package or target narrowing (-p, --package, --test, --bin, --lib, --doc, --example,
#     --bench) and no test-name filter (a word that is not a flag or the value of a known value flag, before or
#     after `--`): e.g. `cargo test --workspace`, `cargo test --manifest-path <desktop>/Cargo.toml`.
# The words are matched anywhere in the command by file name (`env X=1 cargo test` and `python3 -u .../slow_tier.py
# run` count); a command inside one string (`bash -c "cargo test"`) is not parsed and stays narrow. Any shape this
# rule does not name is narrow: the picker misses tests, so a run added by hand must never be stopped.
# A wide run goes on when (a) `scripts/affected_tests.py` in the tree exits 3 (FULL), (b) RUN_TESTS_WIDE_REASON is
# set non-empty, or (c) CI=true or GITHUB_ACTIONS=true; the result file's "wide" key says which ("picker: FULL",
# "reason: <text>", "ci"; null for a narrow run). Otherwise it exits 77 and runs nothing. A picker that is missing
# (an old branch) or fails (exit 2) refuses a wide run the same way; a reason still passes. A narrow run never
# calls the picker. The picker's own widened commands (`cargo test --workspace`) are wide: pass that as the reason.

set -uo pipefail

CONFIG=${RUN_TESTS_CONFIG:-$HOME/.config/codex/test-guests.env}
# shellcheck source=/dev/null
[[ -z "${RUN_TESTS_GUESTS+set}" && -f "$CONFIG" ]] && . "$CONFIG"
GUESTS=${RUN_TESTS_GUESTS:-}
FORCED_EMPTY=false
[[ -n "${RUN_TESTS_GUESTS+set}" && -z "$RUN_TESTS_GUESTS" ]] && FORCED_EMPTY=true
STATE=${RUN_TESTS_STATE:-$HOME/.local/state/codex-run-tests}
LOCK_LIMIT=${RUN_TESTS_LOCK_LIMIT:-14400}
BEAT_EVERY=${RUN_TESTS_BEAT_EVERY:-60}   # the holder rewrites <lock>/beat this often while its run is alive
MAX_CARGO=${RUN_TESTS_MAX_CARGO:-3}
LOCAL_WAIT=${RUN_TESTS_LOCAL_WAIT:-2400}
RESET_WAIT=${RUN_TESTS_RESET_WAIT:-600}
SSH_OPTS=(-o BatchMode=yes -o ConnectTimeout=20 -o StrictHostKeyChecking=accept-new -o ServerAliveInterval=30 -o ServerAliveCountMax=6)

die() { printf 'run_tests.sh: %s\n' "$1" >&2; exit "${2:-2}"; }
say() { printf 'run_tests.sh: %s\n' "$1" >&2; }

usage_report() {
    python3 -I - "$STATE/results" <<'PY'
import collections, json, pathlib, sys
rows = []
for p in sorted(pathlib.Path(sys.argv[1]).glob("*.json")):
    try:
        rows.append(json.loads(p.read_text()))
    except ValueError:
        pass
def why(r):
    states = set(r.get("guests", {}).values())
    if not states:
        return "no guest configured"
    if any("out of disk" in x for x in states):
        return "guest out of disk"
    if states - {"held", "down"}:
        return "guest free"
    return {frozenset({"held"}): "guests held", frozenset({"down"}): "guests down"}.get(frozenset(states), "held and down")
guest = [r for r in rows if r["host"] == "guest"]
local = [r for r in rows if r["host"] == "local"]
starts = sorted(r["start"] for r in rows)
print(f"runs: {len(rows)}" + (f", from {starts[0]} to {starts[-1]}" if starts else ""))
per = collections.Counter(r["guest"] for r in guest)
print(f"runs on a guest: {len(guest)}" + (" (" + ", ".join(f"{k}: {v}" for k, v in sorted(per.items())) + ")" if per else ""))
print(f"runs local: {len(local)}")
reasons = collections.Counter(why(r) for r in local)
for k in ("guest free", "guest out of disk", "guests held", "guests down", "held and down", "no guest configured"):
    print(f"local: {k}: {reasons[k]}")
print(f"local: forced empty: {sum(1 for r in local if r.get('forced_empty'))}")
PY
}

CLEAN=0
TREE=""
while [[ $# -gt 0 ]]; do
    case "$1" in
        --usage) usage_report; exit $? ;;
        --clean) CLEAN=1 ;;
        --tree) [[ $# -ge 2 ]] || die "--tree needs a directory"; TREE=$2; shift ;;
        --) shift; break ;;
        -h|--help) sed -n '3,40p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) die "unknown argument: $1 (the command goes after --)" ;;
    esac
    shift
done
[[ $# -gt 0 ]] || die "no command given (scripts/run_tests.sh [--clean] [--tree DIR] -- <command>)"
TREE=$(cd -- "${TREE:-.}" && git rev-parse --show-toplevel 2>/dev/null) || die "not a git tree: ${TREE:-.}"
TNAME=$(basename -- "$TREE" | tr -c 'A-Za-z0-9._\n-' '_')
SHA=$(git -C "$TREE" rev-parse HEAD) || die "the tree has no commit"
DIRTY=false
[[ -n "$(git -C "$TREE" status --porcelain)" ]] && DIRTY=true
PUSHED=false
[[ -n "$(git -C "$TREE" for-each-ref --contains "$SHA" --count=1 refs/remotes)" ]] && PUSHED=true

mkdir -p "$STATE/locks" "$STATE/results" "$STATE/logs" || die "cannot write $STATE"
RUN_ID="$(date -u +%Y%m%dT%H%M%SZ)-$$"
LOG="$STATE/logs/$RUN_ID.log"
START_ISO=$(date -u +%Y-%m-%dT%H:%M:%SZ)
START_S=$(date +%s)

declare -A STATES=()
declare -A SPEC_TARGET=() SPEC_PORT=() SPEC_FIELD=()
ORDER=()
CHOSEN=""
TMP_REF=""
SHADOW_OUT=""
SHADOW_PID=""

HB=""
cleanup() {
    [[ -n "$HB" ]] && kill "$HB" 2>/dev/null
    [[ -n "$SHADOW_OUT" ]] && rm -f -- "$SHADOW_OUT"
    [[ -n "$CHOSEN" ]] && rm -rf -- "$STATE/locks/$CHOSEN.lock"
    [[ -n "$TMP_REF" ]] && git -C "$TREE" update-ref -d "$TMP_REF" 2>/dev/null
}
trap cleanup EXIT
trap 'exit 130' INT TERM

gssh() { local g=$1; shift; ssh -p "${SPEC_PORT[$g]}" "${SSH_OPTS[@]}" "${SPEC_TARGET[$g]}" "$@"; }

# Shadow mode: ask the broker what it would grant, in the background, so the run never waits on it before it starts.
# GET /status is read-only; POST /lease would take a machine and make the broker reset it on release.
shadow_probe() {
    TEST_BROKER_URL=$TEST_BROKER_URL TEST_BROKER_TOKEN_FILE=${TEST_BROKER_TOKEN_FILE:-} \
    SHADOW_TIMEOUT=${RUN_TESTS_SHADOW_TIMEOUT:-5} python3 -I - >"$SHADOW_OUT" 2>/dev/null <<'PY'
import json, os, time, urllib.error, urllib.request
out = {"url_set": True}
try:
    tok = open(os.environ["TEST_BROKER_TOKEN_FILE"]).read().strip()
except (KeyError, OSError):
    tok = ""
if not tok:
    out["status"] = "no token"
else:
    t0 = time.time()
    try:
        req = urllib.request.Request(os.environ["TEST_BROKER_URL"].rstrip("/") + "/status", headers={"Authorization": "Bearer " + tok})
        with urllib.request.urlopen(req, timeout=float(os.environ["SHADOW_TIMEOUT"])) as r:
            machines = json.load(r)["machines"]
        # The broker's own order for a free machine: tier, then name (broker/api.py, ORDER BY tier, name).
        free = sorted((m for m in machines if m["state"] == "free"), key=lambda m: (m["tier"], m["name"]))
        out.update(status="ok", free=[m["name"] for m in free], would_grant=free[0]["name"] if free else None,
                   tier=free[0]["tier"] if free else None, refusal=None if free else "no free machine")
    except urllib.error.HTTPError as e:
        out["status"] = f"http {e.code}"
    except Exception as e:  # the message can carry the address: name the kind only
        out["status"] = f"down ({type(e).__name__})"
    out["ms"] = int((time.time() - t0) * 1000)
print(json.dumps(out))
PY
}

write_result() {  # host guest exit reason
    [[ -n "$SHADOW_PID" ]] && { wait "$SHADOW_PID" 2>/dev/null; SHADOW_PID=""; }
    RT_HOST=$1 RT_GUEST=$2 RT_EXIT=$3 RT_REASON=$4 RT_ID=$RUN_ID RT_TREE=$TREE RT_SHA=$SHA RT_DIRTY=$DIRTY \
    RT_PUSHED=$PUSHED RT_FORCED_EMPTY=$FORCED_EMPTY RT_SHADOW=$SHADOW_OUT RT_START=$START_ISO RT_SECONDS=$(( $(date +%s) - START_S )) RT_LOG=$LOG RT_CLEAN=$CLEAN RT_WIDE=$WIDE \
    RT_GUESTS="$(for g in "${ORDER[@]}"; do [[ -n "${STATES[$g]:-}" ]] && printf '%s=%s\n' "$g" "${STATES[$g]}"; done)" \
    python3 -I - "$STATE/results/$RUN_ID.json" "${CMD[@]}" <<'PY'
import json, os, sys
e = os.environ
row = {
    "id": e["RT_ID"], "host": e["RT_HOST"], "guest": e["RT_GUEST"] or None, "tree": e["RT_TREE"],
    "sha": e["RT_SHA"], "dirty": e["RT_DIRTY"] == "true", "pushed": e["RT_PUSHED"] == "true",
    "command": sys.argv[2:], "exit": int(e["RT_EXIT"]), "seconds": int(e["RT_SECONDS"]),
    "start": e["RT_START"], "reason": e["RT_REASON"], "clean": e["RT_CLEAN"] == "1", "log": e["RT_LOG"],
    "guests": dict(l.split("=", 1) for l in e["RT_GUESTS"].splitlines() if l),
    "forced_empty": e["RT_FORCED_EMPTY"] == "true",
    "wide": e["RT_WIDE"] or None,
}
# shadow: the broker's answer beside the lock files' (host, guest, guests above); the door never reads it back
try:
    shadow = json.load(open(e["RT_SHADOW"])) if e["RT_SHADOW"] else None
except (OSError, ValueError):
    shadow = {"url_set": True, "status": "no answer"}
if shadow:
    row["shadow"] = shadow
    print(f"run_tests.sh: shadow: broker {shadow.get('status')}; would grant {shadow.get('would_grant')}; locks gave {e['RT_GUEST'] or 'local'}", file=sys.stderr)
json.dump(row, open(sys.argv[1], "w"), indent=1)
PY
}

CMD=("$@")

# The wide-run gate (header). Prints why a wide run may go ("" for a narrow run); exits 77 when it may not.
wide_gate() {
    local rc
    python3 -I - "${CMD[@]}" <<'PY'
import os, sys
a = [os.path.basename(x) for x in sys.argv[1:]]
VALUE = {"--manifest-path", "-j", "--jobs", "-F", "--features", "--target", "--target-dir", "--profile", "--color",
         "--message-format", "-Z", "--config", "--exclude", "--lockfile-path", "--test-threads", "--format", "--skip"}
NARROW = {"-p", "--package", "--test", "--bin", "--lib", "--doc", "--example", "--bench"}
def cargo_wide(rest):
    skip = False
    for w in rest:
        if skip:
            skip = False
        elif w in NARROW or w.split("=", 1)[0] in NARROW or (w.startswith("-p") and len(w) > 2):
            return False
        elif w in VALUE:
            skip = True
        elif w != "--" and not w.startswith("-"):
            return False  # a test-name filter
    return True
def wide():
    for i, w in enumerate(a):
        nxt = a[i + 1] if i + 1 < len(a) else ""
        if w == "slow_tier.py" and nxt == "run":
            return True
        if w == "verify.sh":
            rest = set(a[i + 1:])
            return "--release" in rest or not rest & {"--only", "--quick", "--plan", "--list", "-h", "--help"}
        if w == "cargo" and nxt == "test":
            return cargo_wide(a[i + 2:])
    return False
sys.exit(3 if wide() else 0)
PY
    rc=$?
    (( rc == 3 )) || return 0   # narrow, or the classifier itself failed: never stop a narrow run
    rc=2
    [[ -f "$TREE/scripts/affected_tests.py" ]] && { ( cd "$TREE" && python3 scripts/affected_tests.py >/dev/null 2>&1 ); rc=$?; }
    if [[ -n "${RUN_TESTS_WIDE_REASON:-}" ]]; then WIDE="reason: $RUN_TESTS_WIDE_REASON"
    elif [[ "${CI:-}" == true || "${GITHUB_ACTIONS:-}" == true ]]; then WIDE="ci"
    elif (( rc == 3 )); then WIDE="picker: FULL"
    else
        say "refused: a wide run (${CMD[*]}). Run the tests the picker names for your change instead:"
        say "  python3 scripts/affected_tests.py --base <ref>"
        say "It exits 3 (FULL) when a file most tests read changed; then this run goes on by itself. To run it anyway,"
        say "  RUN_TESTS_WIDE_REASON='<why>' scripts/run_tests.sh ... (the reason goes into the result file). Nothing was run."
        exit 77
    fi
}
WIDE=""
wide_gate

if [[ -n "${TEST_BROKER_URL:-}" ]]; then
    SHADOW_OUT=$(mktemp "$STATE/shadow.XXXXXX") && { shadow_probe & SHADOW_PID=$!; } || SHADOW_OUT=""
fi

# --- pick a guest: the first whose lock is free and that answers; never wait for one ---
NEEDS_DISPLAY=""
for w in "${CMD[@]}"; do [[ "$w" == *ui-smoke* ]] && NEEDS_DISPLAY=1; done
for spec in $GUESTS; do
    g=${spec%%=*}; rest=${spec#*=}
    SPEC_TARGET[$g]=${rest%%:*}; rest=${rest#*:}; SPEC_PORT[$g]=${rest%%:*}; SPEC_FIELD[$g]=${rest#*:}
    ORDER+=("$g")
    lock="$STATE/locks/$g.lock"
    if ! mkdir "$lock" 2>/dev/null; then
        STATES[$g]=held
        started=$(cat "$lock/beat" 2>/dev/null || cat "$lock/start" 2>/dev/null || echo 0)   # a live holder's beat wins over its start
        if (( $(date +%s) - ${started:-0} > LOCK_LIMIT )); then
            say "guest $g: its lock is older than its limit (${LOCK_LIMIT} s); held by: $(tr '\n' ' ' <"$lock/holder" 2>/dev/null); not taken — remove $lock by hand once that run is gone"
        fi
        continue
    fi
    printf 'pid %s on %s\ntree %s\ncommand %s\n' "$$" "$(hostname)" "$TREE" "${CMD[*]}" >"$lock/holder"
    date +%s >"$lock/start"
    if probe=$(timeout 25 ssh -p "${SPEC_PORT[$g]}" "${SSH_OPTS[@]}" "${SPEC_TARGET[$g]}" true </dev/null 2>&1); then
        # A screen run (ui-smoke) needs a virtual display; a guest without Xvfb is passed over.
        if [[ -n "$NEEDS_DISPLAY" ]] && ! timeout 25 ssh -p "${SPEC_PORT[$g]}" "${SSH_OPTS[@]}" "${SPEC_TARGET[$g]}" "command -v Xvfb" </dev/null >/dev/null 2>&1; then
            STATES[$g]="no Xvfb"; rm -rf -- "$lock"; continue
        fi
        STATES[$g]=free; CHOSEN=$g; break
    fi
    STATES[$g]=down
    say "guest $g does not answer: $(printf '%s' "$probe" | tail -n 1)"
    rm -rf -- "$lock"
done

# A held lock only reads as stale when its holder stopped beating, so a run longer than the limit stays held.
# The loop also ends when the door is gone (SIGKILL), so an orphan cannot keep a dead run's lock fresh.
start_heartbeat() {
    local lock="$STATE/locks/$CHOSEN.lock"
    ( while [[ -d "$lock" ]] && kill -0 "$$" 2>/dev/null; do date +%s >"$lock/beat"; sleep "$BEAT_EVERY"; done ) </dev/null >/dev/null 2>&1 &   # its orphaned sleep must not hold the caller's pipes
    HB=$!
}
[[ -n "$CHOSEN" ]] && start_heartbeat

# --- the wipe (--clean): webhook reset, then the new host key ---
reset_guest() {
    local g=$1 host port old new waited n
    host=${SPEC_TARGET[$g]#*@}; port=${SPEC_PORT[$g]}
    [[ -n "${RUN_TESTS_DEPLOY_REPO:-}" && -n "${RUN_TESTS_DEPLOY_WORKFLOW:-}" ]] \
        || { say "--clean: no deploy check configured (RUN_TESTS_DEPLOY_REPO, RUN_TESTS_DEPLOY_WORKFLOW); not resetting"; return 1; }
    for st in in_progress queued; do
        n=$(gh run list -R "$RUN_TESTS_DEPLOY_REPO" --workflow "$RUN_TESTS_DEPLOY_WORKFLOW" --status "$st" --json databaseId --jq length 2>/dev/null) \
            || { say "--clean: could not read the deploy runs; not resetting"; return 1; }
        [[ "$n" == 0 ]] || { say "--clean: a '$RUN_TESTS_DEPLOY_WORKFLOW' deploy run is $st; not resetting"; return 1; }
    done
    n=$(gssh "$g" 'pgrep -x cargo | wc -l' </dev/null 2>/dev/null) || { say "--clean: guest $g did not answer"; return 1; }
    [[ "$n" == 0 ]] || { say "--clean: guest $g runs $n cargo processes; not resetting"; return 1; }
    old=$(ssh-keyscan -p "$port" -t ed25519 "$host" 2>/dev/null | awk '{print $3}')
    [[ -n "$old" ]] || { say "--clean: could not read guest $g's host key"; return 1; }
    RESET_FIELD=${SPEC_FIELD[$g]} RUN_TESTS_VAULT_ENV=${RUN_TESTS_VAULT_ENV:-} RUN_TESTS_RESET_SECRET=${RUN_TESTS_RESET_SECRET:-} \
        python3 -I - <<'PY' || return 1
import json, os, sys, urllib.request
def fail(msg):
    print(f"run_tests.sh: --clean: {msg}", file=sys.stderr); sys.exit(1)
try:
    env = {}
    for line in open(os.environ["RUN_TESTS_VAULT_ENV"]):
        line = line.strip()
        if "=" in line and not line.startswith("#"):
            k, v = line.split("=", 1)
            env[k.replace("export ", "").strip()] = v.strip().strip("'\"")
    addr = env["VAULT_ADDR"].rstrip("/")
    mount, _, path = os.environ["RUN_TESTS_RESET_SECRET"].partition("/")
    def vault(method, p, body=None, token=None):
        req = urllib.request.Request(addr + p, method=method, data=None if body is None else json.dumps(body).encode())
        req.add_header("Content-Type", "application/json")
        if token:
            req.add_header("X-Vault-Token", token)
        with urllib.request.urlopen(req, timeout=20) as r:
            return json.load(r)
    tok = vault("POST", "/v1/auth/approle/login", {"role_id": env["VAULT_ROLE_ID"], "secret_id": env["VAULT_SECRET_ID"]})["auth"]["client_token"]
    s = vault("GET", f"/v1/{mount}/data/{path}", token=tok)["data"]["data"]
    req = urllib.request.Request(s[os.environ["RESET_FIELD"]].strip(), method="POST", data=b"{}")
    req.add_header("Content-Type", "application/json")
    req.add_header(s["header"].strip(), s["integration_token"].strip())
    with urllib.request.urlopen(req, timeout=30) as r:
        status, task = r.status, r.headers.get("X-Semaphore-Task-Id")
except Exception as e:  # the message can carry the address: name the kind only
    fail(f"the reset call failed ({type(e).__name__}{' ' + str(e.code) if hasattr(e, 'code') else ''}); not retried")
if not task:
    fail(f"the reset answered {status} without X-Semaphore-Task-Id: it did not start; not retried")
print(f"run_tests.sh: --clean: reset started (task {task.strip()[:12]})", file=sys.stderr)
PY
    waited=0
    while :; do
        new=$(ssh-keyscan -p "$port" -t ed25519 "$host" 2>/dev/null | awk '{print $3}')
        [[ -n "$new" && "$new" != "$old" ]] && break
        (( waited >= RESET_WAIT )) && { say "--clean: guest $g's host key did not change within ${RESET_WAIT} s"; return 1; }
        sleep 5; waited=$(( waited + 5 ))
    done
    say "--clean: guest $g has a new host key after ${waited} s; dropping the old one"
    ssh-keygen -R "[$host]:$port" >/dev/null 2>&1
    until gssh "$g" 'test -x "$HOME/.cargo/bin/cargo"' </dev/null >/dev/null 2>&1; do
        (( waited >= RESET_WAIT )) && { say "--clean: guest $g did not come back within ${RESET_WAIT} s"; return 1; }
        sleep 5; waited=$(( waited + 5 ))
    done
}

if (( CLEAN )); then
    [[ -n "$CHOSEN" ]] || die "--clean needs a guest and none is free and answering; nothing was run" 70
    reset_guest "$CHOSEN" || exit 70
fi

# --- send the tree to the guest: HEAD, or a snapshot commit of the uncommitted tree on top of it ---
sync_guest() {
    local g=$1 snap=$SHA idx tree have basis=() s
    if [[ "$DIRTY" == true ]]; then
        # A throwaway index, so the caller's staging area is untouched.
        idx=$(mktemp) && cp "$(cd "$TREE" && realpath "$(git rev-parse --git-path index)")" "$idx" || return 1
        GIT_INDEX_FILE=$idx git -C "$TREE" add --all && tree=$(GIT_INDEX_FILE=$idx git -C "$TREE" write-tree) \
            && snap=$(git -C "$TREE" -c user.name=run_tests -c user.email=run-tests@localhost commit-tree -p "$SHA" -m "uncommitted tree" "$tree")
        s=$?; rm -f "$idx"; (( s == 0 )) || return 1
    fi
    have=$(gssh "$g" "mkdir -p ~/trees && { [ -d ~/codex.git ] || git init -q --bare ~/codex.git; } && if git -C ~/codex.git cat-file -e $snap^{commit} 2>/dev/null; then echo HAVE; else git -C ~/codex.git for-each-ref --format='%(objectname)'; fi" </dev/null) || return 1
    if [[ "$have" != HAVE ]]; then
        for s in $have; do git -C "$TREE" cat-file -e "$s^{commit}" 2>/dev/null && basis+=("^$s"); done
        TMP_REF="refs/run-tests/$TNAME-$$"
        git -C "$TREE" update-ref "$TMP_REF" "$snap" || return 1
        git -C "$TREE" bundle create -q - "$TMP_REF" "${basis[@]}" \
            | gssh "$g" "cat > ~/sync.bundle && git -C ~/codex.git fetch -q ~/sync.bundle +$TMP_REF:refs/heads/$TNAME; s=\$?; rm -f ~/sync.bundle; exit \$s"
        (( PIPESTATUS[0] == 0 && PIPESTATUS[1] == 0 )) || return 1
        git -C "$TREE" update-ref -d "$TMP_REF"; TMP_REF=""
    fi
    gssh "$g" "{ [ -d ~/trees/$TNAME ] || git -C ~/codex.git worktree add -q --detach ~/trees/$TNAME $snap; } && cd ~/trees/$TNAME && git checkout -q -f --detach $snap && git clean -fdq" </dev/null
}

# A failed send to a guest short of disk: the door resets it once by its own --clean path, then sends again.
guest_out_of_disk() {  # free space under RUN_TESTS_MIN_FREE_GB (default 10) on the guest's home
    local kb
    kb=$(gssh "$1" 'df --output=avail -k "$HOME" | tail -n 1' </dev/null 2>/dev/null | tr -d ' ') || return 1
    [[ "$kb" =~ ^[0-9]+$ ]] && (( kb < ${RUN_TESTS_MIN_FREE_GB:-10} * 1048576 ))
}

RC=0
SYNC_FAILED=""
if [[ -n "$CHOSEN" ]] && ! sync_guest "$CHOSEN"; then
    SYNC_FAILED="sync failed"
    if guest_out_of_disk "$CHOSEN"; then
        SYNC_FAILED="sync failed, out of disk"
        say "guest $CHOSEN is out of disk; resetting it once"
        # reset_guest refuses while a cargo process runs on the guest or a deploy runs.
        if reset_guest "$CHOSEN" && sync_guest "$CHOSEN"; then SYNC_FAILED=""; CLEAN=1; fi
    fi
fi
if [[ -n "$SYNC_FAILED" ]]; then
    say "could not send the tree to guest $CHOSEN; running here"
    STATES[$CHOSEN]="$SYNC_FAILED"
    kill "$HB" 2>/dev/null; HB=""
    rm -rf -- "$STATE/locks/$CHOSEN.lock"; CHOSEN=""
fi

if [[ -n "$CHOSEN" ]]; then
    say "running on guest $CHOSEN at $SHA$([[ $DIRTY == true ]] && echo ' plus the uncommitted tree')"
    # shortcut: the guest image has no mold, so the repo's mold link flag is dropped there (RUSTFLAGS set,
    # even empty, makes cargo skip the config's rustflags); install mold in the gold image to drop this.
    remote="cd ~/trees/$TNAME && export PATH=\"\$HOME/.cargo/bin:\$PATH\" CARGO_TARGET_DIR=\"\$HOME/cargo-target/$TNAME\" \
&& { command -v ld.mold >/dev/null || export RUSTFLAGS=; } \
&& { [ ! -f scripts/fetch-pcgen-oracle.sh ] || [ -d \"\$HOME/workspace/repos/pcgen\" ] || bash scripts/fetch-pcgen-oracle.sh --quiet >/dev/null 2>&1 || true; } \
&& exec $(printf '%q ' "${CMD[@]}")"
    gssh "$CHOSEN" "$remote" </dev/null 2>&1 | tee "$LOG"
    RC=${PIPESTATUS[0]}
    write_result guest "$CHOSEN" "$RC" ""
    exit "$RC"
fi

if [[ -z "$GUESTS" ]]; then
    REASON="no guest configured"
    [[ "$FORCED_EMPTY" == true ]] && REASON="no guest configured (RUN_TESTS_GUESTS set empty)"
else
    REASON=$(for g in "${ORDER[@]}"; do printf '%s %s, ' "$g" "${STATES[$g]}"; done); REASON=${REASON%, }
fi
say "running here ($REASON)"
waited=0
while (( $(pgrep -x "${CARGO_LIMIT_NAME:-cargo}" | awk 'END{print NR}') >= MAX_CARGO )); do
    (( waited >= LOCAL_WAIT )) && die "this box kept ${MAX_CARGO}+ cargo processes for ${LOCAL_WAIT} s; nothing was run" 75
    sleep 5; waited=$(( waited + 5 ))
done
# The wait above only keeps a run from starting on a full box. The count that holds the limit is taken at
# every cargo start: the command runs with a `cargo` stand-in first on PATH (scripts/compile-cache.sh), so
# each cargo of a chain, and a cargo a script starts, waits for its own slot. A cargo start that finds none
# within its wait exits 75, and so does the command if it passes that on.
STANDIN=$(mktemp -d "$STATE/cargo-standin.XXXXXX") || die "cannot write $STATE"
if ( CARGO_SLOT_ONLY=1 source "$(dirname -- "${BASH_SOURCE[0]}")/compile-cache.sh" && cargo_slot_standin "$STANDIN" ); then
    PATH="$STANDIN:$PATH"
else
    say "no cargo on PATH: the command runs with no cargo stand-in"
fi
( cd "$TREE" && exec "${CMD[@]}" ) 2>&1 | tee "$LOG"
RC=${PIPESTATUS[0]}
rm -rf -- "$STANDIN"
write_result local "" "$RC" "$REASON"
exit "$RC"
