#!/usr/bin/env python3
"""Mark each test in a map file as the `slow` tier: insert `#[ignore = "slow"]` under its test attribute.

  slow_tier_apply.py MAP.tsv resolve   # print workspace, test, file, line for every row; exit 1 on any miss
  slow_tier_apply.py MAP.tsv apply     # resolve, then insert the attribute (idempotent)

MAP columns (header row): workspace, suite, test, seconds. workspace is root or desktop; suite is the
`cargo test` Running label (`unittests src/lib.rs [codex]`, `tests/x.rs [x]`); test is the libtest name.
The file is found by the test's module path; the function by `fn <last segment>(`.
"""
import re, subprocess, sys
from pathlib import Path

ROOT = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True,
                           check=True).stdout.strip())
ATTR = '#[ignore = "slow"]'
TEST_ATTR = re.compile(r'^\s*#\[(tokio::)?test(\(.*\))?\]\s*$')


def crate_dir(ws, suite):
    """(source dir, root file) of the binary a suite label names."""
    base = ROOT if ws == "root" else ROOT / "apps/desktop/src-tauri"
    m = re.match(r"(unittests )?(\S+) \[(\S+)\]$", suite)
    rel, target = m.group(2), m.group(3)
    if ws == "desktop":
        return base / rel
    if target == "codex":
        return ROOT / rel
    hits = sorted(p for p in [ROOT / rel, *(ROOT / "crates").glob("*/" + rel)] if p.exists())
    if target == "codex_ingest":
        hits = [ROOT / "crates/codex-ingest" / rel]
    if len(hits) != 1:
        raise SystemExit(f"suite {suite}: {len(hits)} candidate files {hits}")
    return hits[0]


def module_files(root_file, mods):
    """Candidate files for module path `mods` under a crate root file (inline mods stay in the parent)."""
    # a first module loaded by #[path = "..."] from the root file
    decl = re.findall(r'#\[path\s*=\s*"([^"]+)"\]\s*(?:pub\s+)?mod\s+(\w+);', root_file.read_text())
    paths = {name: (root_file.parent / p).resolve() for p, name in decl}
    if mods and mods[0] in paths:
        f = paths[mods[0]]
        return [f, *[c for c in module_files(f, mods[1:]) if c != f]] if len(mods) > 1 else [f]
    d = root_file.parent
    cands = [root_file]
    for i in range(len(mods)):
        sub = d.joinpath(*mods[: i + 1])
        for f in (sub.with_suffix(".rs"), sub / "mod.rs"):
            if f.exists():
                cands.append(f)
    # also a `#[path]`-less `tests.rs` beside the module file
    return list(dict.fromkeys(reversed(cands)))


def resolve(ws, suite, test):
    root_file = crate_dir(ws, suite)
    parts = test.split("::")
    fn, mods = parts[-1], parts[:-1]
    pat = re.compile(r"^\s*(pub(\([^)]*\))?\s+)?(async\s+)?fn\s+" + re.escape(fn) + r"\s*\(")
    case = re.compile(r"^\s*" + re.escape(fn) + r":\s")  # one row of a test-generating macro
    for f in module_files(root_file, mods):
        lines = f.read_text().splitlines()
        hit = [i for i, l in enumerate(lines) if pat.match(l)]
        if len(hit) == 1:
            return f, hit[0]
        if len(hit) > 1:
            raise SystemExit(f"{test}: {len(hit)} definitions in {f}")
        hit = [i for i, l in enumerate(lines) if case.match(l)]
        if len(hit) == 1:
            return f, -1 - hit[0]
    # a module loaded by #[path = "..."]: the function must be unique in its crate's source folder
    found = [(f, i) for f in sorted(root_file.parent.rglob("*.rs"))
             for i, l in enumerate(f.read_text().splitlines()) if pat.match(l)]
    if len(found) == 1 and mods and found[0][0].stem == mods[-1]:
        return found[0]
    raise SystemExit(f"{ws} {suite} {test}: not found (looked in {module_files(root_file, mods)})")


def attr_line(lines, fn_idx):
    """Index of the #[test] attribute above fn_idx, scanning up through attributes and doc comments."""
    i = fn_idx - 1
    while i >= 0 and (lines[i].strip().startswith("#[") or lines[i].strip().startswith("///")
                      or lines[i].strip().startswith("//") or lines[i].strip().endswith(")]")):
        if TEST_ATTR.match(lines[i]):
            return i
        i -= 1
    return None


def main():
    path, mode = sys.argv[1], sys.argv[2]
    rows = [l.split("\t") for l in Path(path).read_text().splitlines()[1:] if l.strip()]
    edits = {}
    for ws, suite, test, _secs in rows:
        f, idx = resolve(ws, suite, test)
        lines = f.read_text().splitlines()
        if idx < 0:  # macro row: the attribute goes on the line above the row
            idx = -1 - idx
            print(f"{ws}\t{test}\t{f.relative_to(ROOT)}\t{idx + 1}\tmacro-row")
            if ATTR not in lines[idx - 1]:
                edits.setdefault(f, set()).add(-1 - idx)
            continue
        a = attr_line(lines, idx)
        if a is None:
            raise SystemExit(f"{test}: no #[test] attribute above {f}:{idx + 1}")
        block = lines[a:idx]
        if any("#[ignore" in l and ATTR not in l for l in block):
            raise SystemExit(f"{test}: already ignored for another reason at {f}:{a + 1}")
        print(f"{ws}\t{test}\t{f.relative_to(ROOT)}\t{idx + 1}")
        if not any(ATTR in l for l in block):
            edits.setdefault(f, set()).add(a)
    if mode != "apply":
        return
    for f, attrs in edits.items():
        lines = f.read_text().splitlines(keepends=True)
        for a in sorted(attrs, key=lambda a: a if a >= 0 else -1 - a, reverse=True):
            at = a + 1 if a >= 0 else -1 - a  # below a #[test] line, or above a macro row
            indent = re.match(r"\s*", lines[at if a < 0 else a]).group()
            lines.insert(at, f"{indent}{ATTR}\n")
        f.write_text("".join(lines))
    print(f"inserted {sum(len(v) for v in edits.values())} attributes in {len(edits)} files", file=sys.stderr)


if __name__ == "__main__":
    main()
