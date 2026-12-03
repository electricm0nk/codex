#!/usr/bin/env python3
"""Write the E4.3 wave-2 prose map rows for one sub-cause (decisions.md section 21 D-15, D-17).

Reads the guard's hit list (`package_name_guard.py --hits`), keeps the counted hits of the named
sub-cause, and writes one map row per changed line to stdout (JSON lines; apply_prose_map.py
applies them). A line no rule handles is reported on stderr and gets no row.

Usage: python3 make_prose_map.py HITS.tsv SUB_CAUSE > rows.jsonl
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, "scripts")
import package_name_guard as guard  # noqa: E402

COUNTED = set(guard.COUNTED_CLASSES)
PROVENANCE_PKG = re.compile(r"^provenance=programs/codex/requirements/\S*$")


def hit_lines(hits_tsv, select):
    lines = defaultdict(set)
    for row in open(hits_tsv).read().splitlines()[1:]:
        path, line, cls, _match = row.split("\t")
        if cls in COUNTED and int(line) > 0 and select(path):
            lines[path].add(int(line))
    return lines


def rule_p(path, text):
    """Fixture provenance= that only points at a package document: drop the line."""
    if PROVENANCE_PKG.match(text) and guard.NAME_RE.search(text):
        return None, True
    return text, False


RULES = {
    "P": (lambda p: p.startswith("tests/fixtures/"), rule_p),
}


def main():
    hits_tsv, sub = sys.argv[1], sys.argv[2]
    select, rule = RULES[sub]
    unhandled = 0
    for path, nums in sorted(hit_lines(hits_tsv, select).items()):
        lines = Path(path).read_text().split("\n")
        for n in sorted(nums):
            old = lines[n - 1]
            new, ok = rule(path, old)
            if not ok:
                unhandled += 1
                print(f"UNHANDLED {path}:{n}: {old[:160]}", file=sys.stderr)
                continue
            print(json.dumps({"sub_cause": sub, "path": path, "line": n, "old": old, "new": new}))
    print(f"unhandled {unhandled}", file=sys.stderr)


if __name__ == "__main__":
    main()
