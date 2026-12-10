#!/usr/bin/env python3
"""Run one cargo test suite as resumable shards: one shard per test target, plus the doc tests.

  cargo_shards.py --state DIR -- <cargo test args>      (run from the workspace folder)

Builds once (`cargo test <args> --no-run`), lists the test targets from cargo's JSON messages, writes the
results skeleton DIR/results.json (every shard `not-run`), then runs each shard as `cargo test <args>
<selector>`, saving its output under DIR/logs/ and its status in results.json after it ends.

Run again with the same DIR, commit, folder and args, and it resumes: a shard that passed is not run again
(its saved output is printed instead, so per-suite counts in the log stay whole); a shard that did not finish
runs in full; a shard that failed re-runs only its failed tests (`-- --exact <names>`), or in full when no
failed test name could be read from its output. A different commit, folder or args starts fresh.

Everything goes to stdout, which the caller logs; the wrapper's own lines start `cargo_shards:`.
Exit 0 only when every shard passed (on its last attempt). Exit 75 when a cargo start found no slot within
its wait (the 3-cargo limit; verify.sh puts the counting stand-in on PATH): the run stops there. `scripts/verify.sh --release` runs its root,
codex-ingest and desktop suites through this.
"""
import argparse, json, os, re, shutil, subprocess, sys
from pathlib import Path

FAILED = re.compile(r"^test (.+) \.\.\. FAILED$")
NO_SLOT = 75  # the exit code of a cargo start that found no slot within its wait (scripts/verify.sh)
KIND_ORDER = {"lib": 0, "proc-macro": 0, "bin": 1, "test": 2, "example": 3, "bench": 4}


def say(msg):
    print(f"cargo_shards: {msg}", flush=True)


def head():
    p = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True)
    # shortcut: the key is the commit, not uncommitted changes; the release check runs only committed trees.
    return p.stdout.strip() if p.returncode == 0 else None


def discover(cargo_args):
    """Build once; return the shard selectors, in run order, or cargo's exit code if the build failed."""
    p = subprocess.Popen(["cargo", "test", *cargo_args, "--no-run", "--message-format=json-render-diagnostics"],
                         stdout=subprocess.PIPE, text=True)
    found = {}
    for line in p.stdout:
        if not line.startswith("{"):
            continue
        msg = json.loads(line)
        if msg.get("reason") != "compiler-artifact" or not msg.get("profile", {}).get("test"):
            continue
        t = msg["target"]
        kind = t["kind"][0]
        if kind in ("lib", "proc-macro"):
            found[(0, "")] = ["--lib"]
            if t.get("doctest"):
                found[(9, "")] = ["--doc"]
        elif kind in KIND_ORDER:
            found[(KIND_ORDER[kind], t["name"])] = [f"--{kind}", t["name"]]
    code = p.wait()
    if code != 0:
        return code
    return [found[k] for k in sorted(found)]


def save(state, results):
    tmp = state / "results.json.tmp"
    tmp.write_text(json.dumps(results, indent=1))
    os.replace(tmp, state / "results.json")


def run_logged(cmd, log):
    """Run cmd, copying its output to stdout and to log. Returns (exit code, failed test names)."""
    failed = []
    with open(log, "w") as f:
        p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
        for line in p.stdout:
            sys.stdout.write(line)
            f.write(line)
            m = FAILED.match(line.rstrip("\n"))
            if m:
                failed.append(m.group(1))
        sys.stdout.flush()
        return p.wait(), failed


def replay(state, shard):
    for log in shard["logs"]:
        sys.stdout.write((state / log).read_text(errors="replace"))
    sys.stdout.flush()


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--state", required=True, type=Path)
    ap.add_argument("cargo", nargs=argparse.REMAINDER)
    a = ap.parse_args(argv)
    args = a.cargo[1:] if a.cargo[:1] == ["--"] else a.cargo
    cargo_args, harness_args = (args[:args.index("--")], args[args.index("--") + 1:]) if "--" in args else (args, [])
    state = a.state
    key = {"folder": str(Path.cwd().resolve()), "commit": head(), "args": args}

    results = None
    if (state / "results.json").exists():
        results = json.loads((state / "results.json").read_text())
        if results.get("key") != key:
            say(f"{state} holds another run ({results.get('key')}); starting fresh")
            results = None
    if results is None:
        shutil.rmtree(state, ignore_errors=True)

    say(f"building: cargo test {' '.join(cargo_args)} --no-run")
    shards = discover(cargo_args)
    if shards == NO_SLOT:
        say("no cargo slot within the wait; no shard ran")
        return NO_SLOT
    if isinstance(shards, int):
        say("the build failed; no shard ran")
        return 101
    if results is None or [s["selector"] for s in results["shards"]] != shards:
        if results is not None:
            say("the test targets changed since the saved run; starting fresh")
            shutil.rmtree(state, ignore_errors=True)
        (state / "logs").mkdir(parents=True, exist_ok=True)
        results = {"key": key, "shards": [{"selector": s, "status": "not-run", "failed": [], "logs": [],
                                           "passed_on_rerun": []} for s in shards]}
        save(state, results)  # the skeleton: every shard listed before any runs
        say(f"results skeleton {state / 'results.json'}: {len(shards)} shards")

    for i, shard in enumerate(results["shards"]):
        sel = " ".join(shard["selector"])
        if shard["status"] == "passed":
            say(f"shard {i + 1}/{len(shards)} {sel}: passed in an earlier run; its saved output follows")
            replay(state, shard)
            continue
        cmd = ["cargo", "test", *cargo_args, *shard["selector"]]
        if shard["status"] == "failed" and shard["failed"]:
            replay(state, shard)
            rerun = shard["failed"]
            cmd += ["--", *harness_args, "--exact", *rerun]
            say(f"shard {i + 1}/{len(shards)} {sel}: re-running only its {len(rerun)} failed test(s): {' '.join(rerun)}")
        else:
            rerun = None
            if harness_args:
                cmd += ["--", *harness_args]
            shard["logs"] = []  # a shard that did not finish, or failed with no test named, runs in full
            say(f"shard {i + 1}/{len(shards)} {sel}: running")
        log = f"logs/{i + 1:03d}-{len(shard['logs']) + 1}.log"
        shard["status"] = "running"
        shard["logs"].append(log)
        save(state, results)
        code, failed = run_logged(cmd, state / log)
        if code == NO_SLOT:  # not a failed shard: it and the ones after it stay to run; a second run resumes
            shard["status"] = "failed" if rerun else "not-run"
            save(state, results)
            say(f"shard {i + 1}/{len(shards)} {sel}: no cargo slot within the wait; stopped here, run again to resume")
            return NO_SLOT
        if code == 0:
            shard["status"], shard["failed"] = "passed", []
            if rerun:
                shard["passed_on_rerun"] += rerun
                say(f"passed on re-run: {' '.join(rerun)} ({sel})")
        else:
            shard["status"], shard["failed"] = "failed", failed
        save(state, results)

    bad = [s for s in results["shards"] if s["status"] != "passed"]
    for s in bad:
        say(f"FAILED shard {' '.join(s['selector'])}: {' '.join(s['failed']) or '(no test name read)'}")
    say(f"{len(shards) - len(bad)} of {len(shards)} shards passed; state {state / 'results.json'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
