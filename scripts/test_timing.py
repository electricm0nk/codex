#!/usr/bin/env python3
"""Time a cargo test suite with build, link and run time split; read the same split from a CI job log.

  test_timing.py run SUITE --out X.json [--tests-tsv X.tsv] [--log X.log] [--dir D] [--allow-busy] [--no-locked]
      SUITE is `root` (`cargo test --locked --workspace --no-fail-fast` at the repo root) or
      `desktop` (`cargo test --locked --no-fail-fast` in apps/desktop/src-tauri). --dir overrides the folder.
      Build = wall time of the same command with --no-run. Link = every linker call during that build,
      timed by a `cc` shim put first on PATH (calls with `-c` are C compiles and are not counted).
      Run = wall time of the command itself; each test binary runs with libtest's --report-time
      (RUSTC_BOOTSTRAP=1 set for the test process only, through the cargo runner) so every test has a time.
      Refuses to start when another cargo process is running, unless --allow-busy.
      The JSON holds "busy": true when cargo was running at the start or a sample (every 1 s) saw a second cargo.
  test_timing.py ci JOB.log --out-dir D
      Splits a GitHub Actions job log of pr-tests.yml into root and desktop; writes ci-<suite>.json and .tsv.
  test_timing.py diff A.tsv B.tsv
      Tests that run in A and are skipped (ignored) or absent in B, and the reverse.
"""
from collections import Counter
import argparse, datetime as dt, json, os, re, shutil, subprocess, sys, tempfile, threading, time
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
SUITES = {
    "root": (REPO, ["--workspace"]),
    "desktop": (REPO / "apps/desktop/src-tauri", []),
}
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
STAMP = re.compile(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.(\d+))?Z ?(.*)$")
SUITE = re.compile(r"^\s*(Running|Doc-tests)\s+(.*?)\s*$")
TEST = re.compile(r"^test (.+?) \.\.\. (ok|FAILED|ignored)(?:,[^<]*)?(?: <([\d.]+)s>)?\s*$")
RESULT = re.compile(r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out")
FINISHED = re.compile(r"^\s*Finished `test` profile")
STEP = re.compile(r"^##\[group\]Run (.*)$")


def stamp(line):
    """(epoch seconds, text) of one `ISO-8601Z text` log line; (None, line) when unstamped."""
    m = STAMP.match(line)
    if not m:
        return None, ANSI.sub("", line)
    frac = (m.group(2) or "0")[:6].ljust(6, "0")  # GitHub writes 7 digits
    t = dt.datetime.fromisoformat(m.group(1) + "." + frac).replace(tzinfo=dt.timezone.utc).timestamp()
    return t, ANSI.sub("", m.group(3))


def suite_name(kind, rest):
    if kind == "Doc-tests":
        return "Doc-tests " + rest
    desc, _, path = rest.partition(" (")
    binary = re.sub(r"-[0-9a-f]+\)?$", "", path.rstrip(")").rsplit("/", 1)[-1])
    return f"{desc} [{binary}]"


def parse_log(lines):
    """Suites, tests and counts from `cargo test` output whose lines carry an ISO timestamp."""
    suites, tests, cur, last = [], [], None, None
    for raw in lines:
        t, text = stamp(raw)
        last = t if t is not None else last
        m = SUITE.match(text)
        if m:
            if cur and cur["seconds"] is None and cur["_start"] is not None and t is not None:
                cur["seconds"] = round(t - cur["_start"], 4)
            cur = {"suite": suite_name(*m.groups()), "_start": t, "seconds": None,
                   "passed": 0, "failed": 0, "ignored": 0, "filtered_out": 0, "has_result": False}
            suites.append(cur)
            continue
        m = TEST.match(text)
        if m and cur:
            tests.append((cur["suite"], m.group(1), m.group(2), float(m.group(3)) if m.group(3) else None))
            continue
        m = RESULT.match(text)
        if m and cur:
            cur.update(passed=int(m.group(1)), failed=int(m.group(2)), ignored=int(m.group(3)),
                       filtered_out=int(m.group(4)), has_result=True)
            if cur["_start"] is not None and t is not None:
                cur["seconds"] = round(t - cur["_start"], 4)
    if cur and cur["seconds"] is None and cur["_start"] is not None and last is not None:
        cur["seconds"] = round(last - cur["_start"], 4)
    for s in suites:
        del s["_start"]
    tot = lambda k: sum(s[k] for s in suites)
    counts = {"suites": len(suites), "passed": tot("passed"), "failed": tot("failed"),
              "ignored": tot("ignored"), "filtered_out": tot("filtered_out"),
              "run": tot("passed") + tot("failed"), "test_lines": len(tests)}
    timed = sorted((x for x in tests if x[3] is not None), key=lambda x: -x[3])[:50]
    slowest = [{"suite": s, "test": n, "status": st, "seconds": sec} for s, n, st, sec in timed]
    by_line = {}
    for x in tests:
        by_line[x[2]] = by_line.get(x[2], 0) + 1
    return {"suites": suites, "tests": tests, "counts": counts, "counts_from_test_lines": by_line,
            "slowest": slowest}


def parse_ci_log(lines):
    """Root and desktop cargo steps of a pr-tests.yml job log, each with build and run time split."""
    steps, cur = [], None
    for raw in lines:
        t, text = stamp(raw)
        m = STEP.match(text)
        if m:
            if cur and t is not None:
                cur["end"] = t  # a step ends where the next one starts, as GitHub counts it
            cur = {"cmd": m.group(1).strip(), "start": t, "end": t, "finished": None, "lines": []}
            steps.append(cur)
            continue
        if cur is None:
            continue
        if t is not None:
            cur["end"] = t
        if cur["finished"] is None and FINISHED.match(text):
            cur["finished"] = t
        cur["lines"].append(raw)
    out = {}
    for s in steps:
        if not s["cmd"].startswith("cargo test"):
            continue
        name = "root" if "--workspace" in s["cmd"] else "desktop"
        r = parse_log(s["lines"])
        fin = s["finished"]
        r.update(source="ci", command=s["cmd"],
                 build_seconds=round(fin - s["start"], 4) if fin else None,
                 run_seconds=round(s["end"] - fin, 4) if fin else None,
                 link_invocations=None, link_seconds_sum=None, link_seconds_wall=None)
        out[name] = r
    return out


def union_seconds(intervals):
    total, end = 0.0, None
    for a, b in sorted(intervals):
        if end is None or a > end:
            total += b - a
            end = b
        elif b > end:
            total += b - end
            end = b
    return total


def skip_diff(a, b):
    """Test names that run in a more often than in b (skipped as ignored, or absent), and the reverse.

    Keyed on the name and its count, not the suite: a GitHub job log writes cargo's `Running` line (stderr)
    and the test lines (stdout) as two streams, so a CI test can sit under the neighbouring suite.
    """
    ran = lambda rows: Counter(n for _, n, st, _ in rows if st != "ignored")
    ra, rb = ran(a), ran(b)
    return {"a_only": sorted((ra - rb).items()), "b_only": sorted((rb - ra).items())}


def write_tsv(path, tests):
    with open(path, "w") as f:
        for s, n, st, sec in tests:
            f.write(f"{s}\t{n}\t{st}\t{'' if sec is None else sec}\n")


def read_tsv(path):
    rows = []
    for line in Path(path).read_text().splitlines():
        s, n, st, sec = line.split("\t")
        rows.append((s, n, st, float(sec) if sec else None))
    return rows


def cargo_count():
    return len(subprocess.run(["pgrep", "-x", "cargo"], capture_output=True, text=True).stdout.split())


class CargoSampler(threading.Thread):
    """Samples the cargo process count while a run goes; finish() says whether any sample was above 1
    (1 is the run's own cargo)."""

    def __init__(self, interval=1.0):
        super().__init__(daemon=True)
        self.interval, self.peak, self._stop_evt = interval, 0, threading.Event()

    def run(self):
        while not self._stop_evt.wait(self.interval):
            self.peak = max(self.peak, cargo_count())

    def finish(self):
        self._stop_evt.set()
        self.join()
        return self.peak > 1


def stream(cmd, cwd, env, log):
    """Run cmd, writing every output line to log with an ISO timestamp; return (exit code, lines)."""
    lines = []
    p = subprocess.Popen(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         text=True, errors="replace", bufsize=1)
    for text in p.stdout:
        line = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%fZ ") + text.rstrip("\n")
        lines.append(line)
        log.write(line + "\n")
        log.flush()
    return p.wait(), lines


def run(args):
    workdir, extra = SUITES[args.suite]
    workdir = Path(args.dir).resolve() if args.dir else workdir
    busy = cargo_count()
    if busy and not args.allow_busy:
        sys.exit(f"test_timing: {busy} cargo process(es) running; a timing needs a quiet box")
    target = Path(os.environ.get("CARGO_TARGET_DIR") or workdir / "target")
    cold = not target.exists() or not any(target.iterdir())
    real_cc = shutil.which("cc")
    if not real_cc:
        sys.exit("test_timing: no `cc` on PATH")
    shim = Path(tempfile.mkdtemp(prefix="test-timing-shim-", dir=target.parent if target.parent.is_dir() else None))
    links = shim / "links.log"
    (shim / "cc").write_text(
        "#!/bin/sh\n"
        f'case " $* " in *" -c "*) exec {real_cc} "$@";; esac\n'
        f's=$(date +%s.%N); {real_cc} "$@"; r=$?; echo "$s $(date +%s.%N)" >> {links}; exit $r\n')
    (shim / "runner").write_text('#!/bin/sh\nRUSTC_BOOTSTRAP=1 exec "$@" -Z unstable-options --report-time\n')
    for f in ("cc", "runner"):
        (shim / f).chmod(0o755)
    env = dict(os.environ, PATH=f"{shim}:{os.environ.get('PATH', '')}",
               CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER=str(shim / "runner"))
    cmd = ["cargo", "test"] + ([] if args.no_locked else ["--locked"]) + extra + ["--no-fail-fast"]
    log_path = Path(args.log) if args.log else Path(args.out).with_suffix(".log")
    sampler = CargoSampler()
    sampler.start()
    try:
        with open(log_path, "w") as log:
            t0 = time.time()
            build_rc, _ = stream(cmd + ["--no-run"], workdir, env, log)
            t1 = time.time()
            rc, lines = (build_rc, []) if build_rc else stream(cmd, workdir, env, log)
            t2 = time.time()
        spans = [tuple(map(float, l.split())) for l in links.read_text().splitlines()] if links.exists() else []
    finally:
        shutil.rmtree(shim, ignore_errors=True)
        busy_during = sampler.finish()
    r = parse_log(lines)
    tests = r.pop("tests")
    r = {"source": "local", "suite": args.suite, "dir": str(workdir), "command": " ".join(cmd),
         "cargo_processes_before": busy, "busy": bool(busy) or busy_during, "target_dir": str(target), "target_dir_empty_at_start": cold,
         "env_profile": {k: v for k, v in os.environ.items() if k.startswith("CARGO_PROFILE_")},
         "build_seconds": round(t1 - t0, 3), "link_invocations": len(spans),
         "link_seconds_sum": round(sum(b - a for a, b in spans), 3),
         "link_seconds_wall": round(union_seconds(spans), 3),
         "run_seconds": round(t2 - t1, 3), "exit_code": rc, "log": str(log_path), **r}
    Path(args.out).write_text(json.dumps(r, indent=1) + "\n")
    if args.tests_tsv:
        write_tsv(args.tests_tsv, tests)
    return 0


def ci(args):
    out = Path(args.out_dir)
    out.mkdir(parents=True, exist_ok=True)
    for name, r in parse_ci_log(Path(args.log).read_text(errors="replace").splitlines()).items():
        write_tsv(out / f"ci-{name}.tsv", r.pop("tests"))
        (out / f"ci-{name}.json").write_text(json.dumps(r, indent=1) + "\n")
        print(name, r["build_seconds"], r["run_seconds"], r["counts"])
    return 0


def diff(args):
    d = skip_diff(read_tsv(args.a), read_tsv(args.b))
    for side in ("a_only", "b_only"):
        print(f"{side}\t{len(d[side])}")
        for n, k in d[side]:
            print(f"{side}\t{n}\t{k}")
    return 0


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("suite", choices=sorted(SUITES))
    r.add_argument("--out", required=True)
    r.add_argument("--tests-tsv")
    r.add_argument("--log")
    r.add_argument("--dir")
    r.add_argument("--allow-busy", action="store_true")
    r.add_argument("--no-locked", action="store_true", help="for a crate with no Cargo.lock (the self-test)")
    c = sub.add_parser("ci")
    c.add_argument("log")
    c.add_argument("--out-dir", required=True)
    d = sub.add_parser("diff")
    d.add_argument("a")
    d.add_argument("b")
    a = p.parse_args(argv)
    return {"run": run, "ci": ci, "diff": diff}[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())
