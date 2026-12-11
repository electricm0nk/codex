#!/usr/bin/env python3
"""The `slow` test tier: single tests too slow for the local default run, still run by CI and the release check.

  slow_tier.py run [root|desktop|all]   run every listed test of the tier (default all) and check the tally
  slow_tier.py check                    every `#[ignore = "slow"]` test is listed and every listed test is marked

A slow test carries `#[ignore = "slow"]`, so a plain `cargo test` skips it. `scripts/slow-tier.tsv` lists each
one (workspace, the cargo suite it runs in, its libtest name, the seconds that put it in the tier). `run` gives
cargo exactly those names with `--ignored --exact` and fails unless every listed test ran and passed and no
other test ran. The local default run skips the tier; `scripts/verify.sh` (stage `slow`) and the PR check run it.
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
    if not argv or argv[0] not in ("run", "check"):
        sys.exit(__doc__)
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
        proc = subprocess.Popen(command(ws, listed), cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                text=True)
        lines = []
        for line in proc.stdout:
            sys.stdout.write(line)
            lines.append(line)
        code = proc.wait()
        problems, passed = tally(ws, listed, lines)
        expected = sum(r["workspace"] == ws for r in listed)
        print(f"slow tier {ws}: {passed} of {expected} listed tests passed; cargo exit {code}")
        for p in problems:
            print("  " + p)
        if code != 0 or problems or passed != expected:
            status = 1
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
