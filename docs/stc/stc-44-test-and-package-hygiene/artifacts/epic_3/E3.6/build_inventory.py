#!/usr/bin/env python3
"""E3.6: build docs/testing/test-inventory.tsv once, from the census and the E3.1-E3.4 artifacts.

Run from the repo root:  python3 docs/stc/stc-44-test-and-package-hygiene/artifacts/epic_3/E3.6/build_inventory.py
Then:                    python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check

Sources (all under this package's artifacts/):
  epic_3/verdicts.tsv            purpose, verdict, evidence per unit (E3.1 paths)
  epic_3/E3.3/merge-outcomes.tsv MERGE rows E3.3 corrected to KEEP
  epic_3/E3.3/slow-per-unit.tsv  tests moved to the slow tier, per unit (E3.3 paths = E3.1 paths)
  epic_3/rename-map.tsv          E3.4 file and folder renames (old -> new)
  epic_0/E0.1/local-{root,desktop}-cold.tsv.gz  per-test seconds (suite, test, status, seconds), E3.1 paths
  NEW (below)                    the units added after E3.1, with a purpose read from the file
Prints the counts it used to stderr; writes the .tsv.
"""
import csv, gzip, subprocess, sys
from collections import Counter, defaultdict
from pathlib import Path

PKG = Path(__file__).resolve().parents[3]
A3, A0 = PKG / "artifacts/epic_3", PKG / "artifacts/epic_0/E0.1"
OUT = Path("docs/testing/test-inventory.tsv")
COLUMNS = ["path", "kind", "purpose", "verdict", "evidence", "tier", "run_cost", "renamed_from"]

NEW = {  # units created after E3.1 by other cards; purpose and evidence read from each file
    "apps/desktop/src-tauri/tests/build_script_git_head.rs": (
        "Checks that the desktop build script watches a git HEAD file that exists, so a worktree build does not "
        "recompile the crate every time", "watched_git_head_exists; watched_git_head_is_the_file_git_reports"),
    "scripts/tests/test_files_you_own.py": (
        "Checks that scripts/files_you_own.py lists every caller, registration and test of a named producer",
        "fixture repo categories; unknown symbol fails; three past incident files are listed"),
    "scripts/tests/test_local_test_profile.py": (
        "Checks that local cargo builds use the same test profile values as the PR check, in both cargo workspaces",
        "CI sets the three profile values; root .cargo/config.toml matches; no nearer config overrides the desktop"),
    "scripts/tests/test_pr_tests_workflow.py": (
        "Checks the PR check workflow: two parallel sweeps, docs-only PRs skip them, one always-run job reports",
        "runs the workflow's own shell (classify step with a fake gh, report step) and asserts the job shape"),
    "scripts/tests/test_slow_tier.py": (
        "Checks the slow-tier runner: the cargo command it builds and the tally that decides pass or fail",
        "listed names run as ignored and exact; a listed test that did not run, a failure, an unlisted test fail"),
}


def tsv(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def main():
    census = dict(l.split("\t") for l in subprocess.run(
        [sys.executable, "scripts/test_inventory.py", "census"], check=True, capture_output=True, text=True
    ).stdout.splitlines())
    verdicts = {r["path"]: r for r in tsv(A3 / "verdicts.tsv")}
    corrected = {r["path"] for r in tsv(A3 / "E3.3/merge-outcomes.tsv") if r["outcome"].startswith("kept")}
    slow = {r["file"]: int(r["moved_to_slow"]) for r in tsv(A3 / "E3.3/slow-per-unit.tsv")}
    rm = tsv(A3 / "rename-map.tsv")
    new2old = {r["new"]: r["old"] for r in rm if r["kind"] == "file"}
    dirs = [(r["new"] + "/", r["old"] + "/") for r in rm if r["kind"] == "dir"]

    def old_path(p):
        for q in [p] + [o + p[len(n):] for n, o in dirs if p.startswith(n)]:
            if q in verdicts:
                return q
            if new2old.get(q) in verdicts:
                return new2old[q]
        return None

    cost, mapped, unmapped = defaultdict(float), Counter(), Counter()
    for ws, crate_dirs in (("root", ["", "crates/codex-ingest/"]), ("desktop", ["apps/desktop/src-tauri/"])):
        with gzip.open(A0 / f"local-{ws}-cold.tsv.gz", "rt") as f:
            for line in f:
                suite, test, status, secs = (line.rstrip("\n").split("\t") + ["", "", ""])[:4]
                if not secs:
                    continue  # ignored or not timed
                hit = resolve(suite, test, crate_dirs, verdicts)
                if hit:
                    cost[hit] += float(secs)
                    mapped[ws] += 1
                else:
                    unmapped[ws] += 1

    rows, sources = [], Counter()
    for p, k in sorted(census.items()):
        o = old_path(p)
        if o:
            v = verdicts[o]
            verdict = "KEEP" if o in corrected else v["verdict"]
            purpose, evidence = v["purpose"], v["evidence"]
            sources["verdicts"] += 1
        else:
            purpose, evidence = NEW[p]  # a KeyError here is a unit with no source: stop, do not guess
            verdict, o = "KEEP", p
            sources["new"] += 1
        n_slow = slow.get(o, 0)
        tier = f"default+slow {n_slow}" if n_slow else "default"
        run_cost = f"{cost[o]:.1f}" if o in cost else "-"
        row = [p, k, purpose, verdict, evidence, tier, run_cost, o if o != p else "-"]
        assert not any("\t" in c or "\n" in c for c in row), row
        rows.append(row)

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\t".join(COLUMNS) + "\n" + "".join("\t".join(r) + "\n" for r in rows))
    print(f"rows {len(rows)} sources {dict(sources)} timed-tests mapped {dict(mapped)} unmapped {dict(unmapped)}"
          f" units-with-cost {sum(r[6] != '-' for r in rows)}", file=sys.stderr)


def resolve(suite, test, crate_dirs, units):
    """The E3.1-path unit a timed test lives in, or None when absent or ambiguous."""
    head = suite.split(" [")[0]
    segs = test.split("::")[:-1]
    if head.startswith("unittests "):
        target = head[len("unittests "):]  # src/lib.rs, src/main.rs, src/bin/x.rs
        bases = ["src/"] if target in ("src/lib.rs", "src/main.rs") else [target[:-3] + "/"]
    else:
        target, bases = head, [head.rsplit("/", 1)[0] + "/" if head.endswith("/main.rs") else head[:-3] + "/"]
        bases.append("src/")  # an integration test that `#[path]`-includes a source module runs that module's tests
    hits = set()
    for d in crate_dirs:
        # deepest module that is a file wins; segs[j:i] with j > 0 is a `#[path]`-included module (a::b in b.rs)
        found = None
        for i in range(len(segs), 0, -1):
            for j in range(i):
                for base in bases:
                    stem = d + base + "/".join(segs[j:i])
                    found = next((c for c in (stem + ".rs", stem + "/mod.rs") if c in units), None)
                    if found:
                        break
                if found:
                    break
            if found:
                break
        if not found and d + target in units:
            found = d + target
        if found:
            hits.add(found)
    return hits.pop() if len(hits) == 1 else None


if __name__ == "__main__":
    main()
