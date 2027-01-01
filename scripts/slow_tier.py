#!/usr/bin/env python3
"""The `slow` test tier: single tests too slow for the local default run, still run by CI and the release check.

  slow_tier.py run [root|desktop|all] [--part K/N]   run every listed test of the tier (default all), or only
                                                     part K of N of each workspace, and check the tally
  slow_tier.py parts <root|desktop> N                print each part's test count and listed seconds (read only)
  slow_tier.py check                    every `#[ignore = "slow"]` test is listed and every listed test is marked

A slow test carries `#[ignore = "slow"]`, so a plain `cargo test` skips it. `scripts/slow-tier.tsv` lists each
one (workspace, the cargo suite it runs in, its libtest name, the seconds that put it in the tier). `run` gives
cargo exactly those names with `--ignored --exact` and fails unless every listed test ran and passed and no
other test ran. The local default run skips the tier; `scripts/verify.sh` (stage `slow`) and the PR check run it.
`--part K/N` lets CI run one workspace's tier as N side-by-side jobs: the tally of a part is just as strict, against
that part's rows only.
"""
import re, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_timing import ANSI, SUITE, TEST, suite_name  # noqa: E402

REPO = Path(__file__).resolve().parents[1]
LIST = REPO / "scripts/slow-tier.tsv"
ATTR = '#[ignore = "slow"]'
WORKSPACES = {"root": (REPO, ["--workspace"]), "desktop": (REPO / "apps/desktop/src-tauri", [])}


def rows(path=LIST):
    lines = Path(path).read_text().splitlines()
    return [dict(zip(lines[0].split("\t"), l.split("\t"))) for l in lines[1:] if l.strip()]


def command(ws, listed):
    _dir, extra = WORKSPACES[ws]
    names = sorted({r["test"] for r in listed if r["workspace"] == ws})
    return ["cargo", "test", "--locked", *extra, "--no-fail-fast", "--", "--ignored", "--exact", *names]


def parts(ws, listed, n):
    """The listed rows of `ws` split into n lists, by test name (`--exact` matches a name in every suite that holds
    it, so all rows of one name go to one part). Greedy largest-first by listed seconds onto the lightest part,
    ties broken by name and part index, so the split follows from the list alone. The seconds are an old listing,
    good for relative weight only, not a cost."""
    weight = {}
    for r in listed:
        if r["workspace"] == ws:
            weight[r["test"]] = weight.get(r["test"], 0.0) + float(r["seconds"])
    home, loads = {}, [0.0] * n
    for name in sorted(weight, key=lambda t: (-weight[t], t)):
        i = min(range(n), key=lambda i: (loads[i], i))
        home[name], loads[i] = i, loads[i] + weight[name]
    split = [[] for _ in range(n)]
    for r in sorted((r for r in listed if r["workspace"] == ws), key=lambda r: (r["suite"], r["test"])):
        split[home[r["test"]]].append(r)
    return split


def part_arg(text):
    """(k, n) of a `K/N` with 1 <= K <= N; exits with a message otherwise."""
    m = re.fullmatch(r"(\d+)/(\d+)", text or "")
    if not m or not 1 <= int(m.group(1)) <= int(m.group(2)):
        sys.exit(f"--part wants K/N with 1 <= K <= N, got {text!r}")
    return int(m.group(1)), int(m.group(2))


def tally(ws, listed, log_lines):
    """(problems, passed) of one workspace's run log against the list."""
    want = {(r["suite"], r["test"]) for r in listed if r["workspace"] == ws}
    seen, failed, suite, libtest = set(), [], None, False
    for raw in log_lines:
        text = ANSI.sub("", raw.rstrip("\n"))
        m = SUITE.match(text)
        if m:
            suite, libtest = suite_name(*m.groups()), False
            continue
        if re.match(r"^running \d+ tests?$", text):
            libtest = True  # a `harness = false` binary prints no header and ignores the filter
            continue
        m = TEST.match(text)
        if m and suite and libtest:
            key = (suite, m.group(1))
            if m.group(2) == "ok":
                seen.add(key)
            elif m.group(2) == "FAILED":
                failed.append(key)
    problems = [f"FAILED {s} {t}" for s, t in failed]
    problems += [f"listed but did not run: {s} {t}" for s, t in sorted(want - seen - set(failed))]
    problems += [f"ran but is not listed: {s} {t}" for s, t in sorted(seen - want)]
    return problems, len(seen & want)


def marked_names(repo=REPO):
    """Function names under a `#[ignore = "slow"]` line in tracked Rust sources (a macro row names itself)."""
    out = subprocess.run(["git", "grep", "-h", "-A6", "-F", ATTR, "--", "*.rs"], cwd=repo,
                         capture_output=True, text=True).stdout
    names, pending = [], False
    for line in out.splitlines():
        if ATTR in line:
            pending = True
            continue
        if pending:
            m = re.match(r"\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(", line) or re.match(r"\s*(\w+):\s", line)
            if m:
                names.append(m.group(1))
                pending = False
    return names


def check(listed, repo=REPO):
    leaves = {r["test"].rsplit("::", 1)[-1] for r in listed}
    marked = marked_names(repo)
    problems = [f"marked slow but not in {LIST.name}: {n}" for n in sorted(set(marked) - leaves)]
    problems += [f"in {LIST.name} but not marked slow: {n}" for n in sorted(leaves - set(marked))]
    return problems


def main(argv):
    if not argv or argv[0] not in ("run", "check", "parts"):
        sys.exit(__doc__)
    if argv[0] == "parts":
        if len(argv) != 3 or argv[1] not in WORKSPACES or not argv[2].isdigit() or int(argv[2]) < 1:
            sys.exit(__doc__)
        for k, p in enumerate(parts(argv[1], rows(), int(argv[2])), 1):
            print(f"part {k}/{argv[2]}: {len(p)} tests, {sum(float(r['seconds']) for r in p):.1f} listed seconds")
        return 0
    part = None
    if "--part" in argv:
        i = argv.index("--part")
        part = part_arg(argv[i + 1] if i + 1 < len(argv) else None)
        argv = argv[:i] + argv[i + 2:]
    # `check <root>` reads another git tree (the verify.sh self-test uses a fixture tree)
    root = Path(argv[1]) if argv[0] == "check" and len(argv) > 1 else REPO
    listed = rows()
    problems = check(listed, root)
    if argv[0] == "check" or problems:
        print("\n".join(problems) or f"slow tier: {len(listed)} listed tests, every one marked")
        return 1 if problems else 0
    which = argv[1] if len(argv) > 1 else "all"
    status = 0
    for ws in (WORKSPACES if which == "all" else [which]):
        cwd, _ = WORKSPACES[ws]
        mine = parts(ws, listed, part[1])[part[0] - 1] if part else listed
        if not any(r["workspace"] == ws for r in mine):
            sys.exit(f"--part {part[0]}/{part[1]} holds no {ws} test")  # cargo with no names runs every ignored test
        proc = subprocess.Popen(command(ws, mine), cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                text=True)
        lines = []
        for line in proc.stdout:
            sys.stdout.write(line)
            sys.stdout.flush()  # a CI log then times each test, not the whole step
            lines.append(line)
        code = proc.wait()
        problems, passed = tally(ws, mine, lines)
        expected = sum(r["workspace"] == ws for r in mine)
        print(f"slow tier {ws}: {passed} of {expected} listed tests passed; cargo exit {code}"
              + (f"; part {part[0]}/{part[1]}" if part else ""))
        for p in problems:
            print("  " + p)
        if code != 0 or problems or passed != expected:
            status = 1
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
