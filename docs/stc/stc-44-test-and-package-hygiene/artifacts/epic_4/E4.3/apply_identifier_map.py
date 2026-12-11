#!/usr/bin/env python3
"""Apply artifacts/epic_4/identifier-map.tsv (E4.3). Run once, from the repo root, on a clean tree.

1. `git mv` every dir row, then every file row.
2. In every living tracked text file, one pass: old paths (longest first), then old file names and stems, then
   tokens, each as a whole token. Every row is the NAME of a thing (a file, a folder, a macro, a function, a
   fixture id or label), so a comment that names it follows it, as in E3.4; package mentions in prose are not
   touched. Historical records are not rewritten: archived-tests/, docs/release/, docs/stc/, docs/retro/, data/.
"""
import csv, re, subprocess, sys
from pathlib import Path

HISTORY = ("archived-tests/", "docs/release/", "docs/stc/", "docs/retro/", "data/")


def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout


def main():
    rows = list(csv.DictReader(open(sys.argv[1]), delimiter="\t"))
    if git("status", "--porcelain", "--untracked-files=no"):
        sys.exit("tree not clean")
    subst = {}
    for kind in ("dir", "file"):
        for r in rows:
            if r["kind"] != kind:
                continue
            git("mv", r["old"], r["new"])
            subst[r["old"]] = r["new"]
            o, n = Path(r["old"]), Path(r["new"])
            if kind == "dir":  # a bare folder name like `sd14` is too short to replace alone: keep its parent
                subst[f"{o.parent.name}/{o.name}"] = f"{n.parent.name}/{n.name}"
            else:
                subst[o.name] = n.name
                so, sn = o.name.split(".")[0], n.name.split(".")[0]
                subst[so] = sn
    for r in rows:
        if r["kind"] == "token":
            subst[r["old"]] = r["new"]
    keys = sorted(subst, key=len, reverse=True)
    rx = re.compile(r"(?<![A-Za-z0-9_])(" + "|".join(map(re.escape, keys)) + r")(?![A-Za-z0-9_])")
    probe = re.compile("|".join(map(re.escape, keys)))
    changed = 0
    for f in git("ls-files", "-z").split("\0"):
        if not f or f.startswith(HISTORY) or not Path(f).is_file():
            continue
        try:
            text = Path(f).read_text()
        except UnicodeDecodeError:
            continue
        if not probe.search(text):
            continue
        new = rx.sub(lambda m: subst[m.group(1)], text)
        if new != text:
            Path(f).write_text(new)
            changed += 1
    print(f"moved {sum(r['kind'] != 'token' for r in rows)}; files rewritten {changed}")


if __name__ == "__main__":
    main()
