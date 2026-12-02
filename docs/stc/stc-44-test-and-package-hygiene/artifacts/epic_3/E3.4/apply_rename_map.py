#!/usr/bin/env python3
"""Apply artifacts/epic_3/rename-map.tsv (E3.4). Run once, from the repo root, on a clean tree.

1. `git mv` every dir and file row (a root program lands in tests/<area>/).
2. A root program that joins an area: its three crate-root-relative constructs are rewritten, nothing else
   (`mod common;` -> `use crate::common;`, `#[path = "support/paths.rs"] mod paths;` -> `use crate::paths;`,
   `include_*!("<relative>")` -> `include_*!("../<relative>")`). Every `#[test]` and assertion is unchanged.
3. tests/<area>/main.rs is written: the shared modules once, then one `mod` per member.
4. `fn` rows: the old function name becomes the new one, whole word, in its own file and in scripts/slow-tier.tsv.
5. scripts/slow-tier.tsv: a root row whose suite moved into an area names the area program and `<module>::<test>`.
6. References in living files: old path -> new path, then (for renamed files) old stem -> new stem as a whole
   token. Historical records are not rewritten: archived-tests/, docs/release/, docs/stc/, docs/retro/ and
   data/ (except the three docs/release rows, whose references inside their own package folder follow them).
"""
import csv, os, re, subprocess, sys
from collections import defaultdict
from pathlib import Path

MAP = Path(sys.argv[1])
SLOW = Path("scripts/slow-tier.tsv")
HISTORY = ("archived-tests/", "docs/release/", "docs/stc/", "docs/retro/", "data/")
BARE_SKIP = {"v06_corpus_trap_report"}  # the binary of the same name keeps it; only path forms move
AREA_DOC = {
    "character_records": "the character record: input loading, the pilot receipt and view model, saved-character "
                         "and homebrew package stores, the wire contracts, feats, skills, money and equipment cost",
    "class_features": "per-class chassis and class features at levels 1 to 11: attack, saves, spells, choices",
    "class_levels": "level-up grants and explanations, multiclass totals, the Advanced Player's Guide, Advanced "
                    "Class Guide and Pathfinder Unchained class chassis, capstones",
    "corpus_catalogs": "the shipped corpus and catalogs: cache shapes, catalogs against the corpus, licence and "
                       "product-identity screening, fixtures re-derived from the PCGen oracle",
    "race_rules": "races and racial traits: core races, alternate racial traits, size, racial spell-like abilities",
    "source_audits": "static audits of the source tree: no stubs, no package-tagged identifiers, no baked paths",
}


def git(*a, check=True):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=check).stdout


def tok(s):
    return re.compile(r"(?<![A-Za-z0-9_\-])" + re.escape(s) + r"(?![A-Za-z0-9_])")


def regroup(text):
    text = re.sub(r"^#\[path = \"support/paths\.rs\"\]\n(\s*)mod paths;", r"\1use crate::paths;", text, flags=re.M)
    text = re.sub(r"^(\s*)mod common;", r"\1use crate::common;", text, flags=re.M)
    text = re.sub(r'\b(include_str|include_bytes|include)!(\s*\(\s*)"(?!/)([^"]*)"', r'\1!\2"../\3"', text)
    return text


def maps(rows):
    path_map, stem_map = [], []
    for r in rows:
        if r["kind"] == "dir":
            path_map += [(r["old"] + "/", r["new"] + "/"), (r["old"], r["new"])]
            stem_map.append((Path(r["old"]).name, Path(r["new"]).name))
    for r in rows:
        if r["kind"] == "file":
            path_map.append((r["old"], r["new"]))
            so, sn = Path(r["old"]).stem, Path(r["new"]).stem
            if so != sn and so not in BARE_SKIP:
                stem_map.append((so, sn))
    return path_map, stem_map


def rewrite_references(rows, path_map, stem_map):
    """One pass per file: old paths first (longest first), then old stems as whole tokens."""
    paths, stems = dict(path_map), dict(stem_map)
    path_rx = re.compile(r"(?<![A-Za-z0-9_\-/])(" + "|".join(map(re.escape, sorted(paths, key=len, reverse=True)))
                         + r")(?![A-Za-z0-9_\-])")
    stem_rx = re.compile(r"(?<![A-Za-z0-9_\-])(" + "|".join(map(re.escape, sorted(stems, key=len, reverse=True)))
                         + r")(?![A-Za-z0-9_])")
    probe = re.compile("|".join(map(re.escape, set(stems) | {Path(p).stem for p in paths})))
    own_pkg = {"/".join(Path(r["old"]).parts[:3]) + "/": r for r in rows if r["old"].startswith("docs/release/")}
    changed = 0
    for f in git("ls-files", "-z").split("\0"):
        if not f or f == str(SLOW) or not Path(f).is_file():
            continue
        pkg_rows = [r for k, r in own_pkg.items() if f.startswith(k)]
        if f.startswith(HISTORY) and not pkg_rows:
            continue
        try:
            text = Path(f).read_text()
        except (UnicodeDecodeError, IsADirectoryError):
            continue
        if not probe.search(text):
            continue
        if pkg_rows:
            new = text
            for r in pkg_rows:
                new = tok(Path(r["old"]).name).sub(Path(r["new"]).name, new)
                new = tok(Path(r["old"]).stem).sub(Path(r["new"]).stem, new)
        else:
            new = path_rx.sub(lambda m: paths[m.group(1)], text)
            new = stem_rx.sub(lambda m: stems[m.group(1)], new)
        if new != text:
            Path(f).write_text(new)
            changed += 1
    print(f"files with references rewritten {changed}")


def main():
    rows = list(csv.DictReader(open(MAP), delimiter="\t"))
    if sys.argv[2:] == ["--references-only"]:  # resume after the move stage (the first run's pass was too slow)
        rewrite_references(rows, *maps(rows))
        return
    if git("status", "--porcelain"):
        sys.exit("tree not clean")
    members = defaultdict(list)
    path_map, stem_map = [], []
    for r in rows:
        if r["kind"] == "dir":
            git("mv", r["old"], r["new"])
            path_map.append((r["old"] + "/", r["new"] + "/"))
            path_map.append((r["old"], r["new"]))
            stem_map.append((Path(r["old"]).name, Path(r["new"]).name))
    for r in rows:
        if r["kind"] != "file":
            continue
        old, new = r["old"], r["new"]
        Path(new).parent.mkdir(parents=True, exist_ok=True)
        git("mv", old, new)
        if r["area"] != "-":
            members[r["area"]].append(Path(new).stem)
            p = Path(new)
            p.write_text(regroup(p.read_text()))
        path_map.append((old, new))
        so, sn = Path(old).stem, Path(new).stem
        if so != sn and so not in BARE_SKIP:
            stem_map.append((so, sn))
    for area, mods in members.items():
        body = "\n".join(Path(f"tests/{area}/{m}.rs").read_text() for m in mods)
        lines = [f"//! Integration tests for {AREA_DOC[area]}.", "//!",
                 "//! One test program instead of one per file: each module below was its own `tests/*.rs` "
                 "program and", "//! keeps its tests and assertions unchanged. Run one module: "
                 f"`cargo test --test {area} <module>::`.", ""]
        if "crate::common" in body:
            lines += ['#[path = "../common/mod.rs"]', "mod common;"]
        if "crate::paths" in body:
            lines += ['#[path = "../support/paths.rs"]', "mod paths;"]
        lines += [""] + [f"mod {m};" for m in sorted(mods)]
        Path(f"tests/{area}/main.rs").write_text("\n".join(lines) + "\n")
    # fn rows
    fn_map = []
    for r in rows:
        if r["kind"] == "fn":
            f, name = r["old"].rsplit("::", 1)
            f = dict(path_map).get(f, f)
            p = Path(f)
            t, n = tok(name).subn(r["new"], p.read_text())
            if not n:
                sys.exit(f"fn not found: {r['old']}")
            p.write_text(t)
            fn_map.append((name, r["new"]))
    # slow tier
    area_of = {Path(r["old"]).stem: (r["area"], Path(r["new"]).stem) for r in rows
               if r["kind"] == "file" and r["area"] != "-"}
    out = []
    for i, line in enumerate(SLOW.read_text().splitlines()):
        if i:
            ws, suite, test, sec = line.split("\t")
            m = re.match(r"tests/(\w+)\.rs \[(\w+)\]$", suite)
            if ws == "root" and m and m.group(1) in area_of:
                area, mod = area_of[m.group(1)]
                suite, test = f"tests/{area}/main.rs [{area}]", f"{mod}::{test}"
            for a, b in fn_map:
                test = re.sub(rf"\b{a}$", b, test)
            line = "\t".join([ws, suite, test, sec])
        out.append(line)
    SLOW.write_text("\n".join(out) + "\n")
    rewrite_references(rows, path_map, stem_map)
    print(f"moved {sum(r['kind'] in ('file', 'dir') for r in rows)}; functions {len(fn_map)}; "
          f"areas {len(members)} ({sum(map(len, members.values()))} modules)")


if __name__ == "__main__":
    main()
