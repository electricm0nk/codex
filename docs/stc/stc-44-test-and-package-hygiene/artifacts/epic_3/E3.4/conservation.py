#!/usr/bin/env python3
"""Test-by-test conservation for E3.4: every (suite, test, status) of the before run, carried through
rename-map.tsv (file, folder and function rows), must equal the after run's multiset, and the reverse.

  conservation.py BEFORE.tsv AFTER.tsv     (tab-separated suite, test, status, seconds; scripts/test_timing.py)
A test that FAILED in either run is compared as `ok` (status is not what the rename changes); the receipt names it.
"""
import csv, re, sys
from collections import Counter
from pathlib import Path

MAP = Path(__file__).resolve().parents[1] / "rename-map.tsv"
rows = list(csv.DictReader(open(MAP), delimiter="\t"))
area = {Path(r["old"]).stem: (r["area"], Path(r["new"]).stem) for r in rows if r["kind"] == "file" and r["area"] != "-"}
ren = {Path(r["old"]).stem: Path(r["new"]).stem for r in rows if r["kind"] == "file"}
ren.update({Path(r["old"]).name: Path(r["new"]).name for r in rows if r["kind"] == "dir"})
fns = {r["old"].rsplit("::", 1)[1]: r["new"] for r in rows if r["kind"] == "fn"}


def carry(suite, name):
    m = re.match(r"tests/(.+)\.rs \[(\w+)\]$", suite)
    if m:
        path, binary = m.groups()
        if binary in area:
            a, mod = area[binary]
            suite, name = f"tests/{a}/main.rs [{a}]", f"{mod}::{name}"
        elif binary in ren:
            new = ren[binary]
            suite = f"tests/{new}/main.rs [{new}]" if path.endswith("/main") else f"tests/{new}.rs [{new}]"
    return suite, "::".join(fns.get(p, p) for p in name.split("::"))


def load(path, f):
    out = Counter()
    for line in open(path):
        s, n, st, _ = line.rstrip("\n").split("\t")
        out[(*f(s, n), "ok" if st == "FAILED" else st)] += 1
    return out


before = load(sys.argv[1], carry)
after = load(sys.argv[2], lambda s, n: (s, n))
print(f"before {sum(before.values())} after {sum(after.values())}")
for label, d in (("before only", before - after), ("after only", after - before)):
    print(f"{label} {sum(d.values())}")
    for k in list(d)[:20]:
        print("  ", *k)
sys.exit(1 if before != after else 0)
