#!/usr/bin/env python3
"""Census of a rule-pack source folder: one TSV row per (kind, field).

usage: pack_shape_census.py <src-dir> <out.tsv>
Reads <src-dir>/*.json (each a list of records; MANIFEST.json is skipped). Writes kind names, field names,
counts and value-type names only, never a record value. `engine_needs` is `unassigned` until the schema
work decides which fields the engine reads.
"""
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

TYPES = {bool: "bool", int: "int", float: "float", str: "str", list: "list", dict: "dict", type(None): "null"}


def census(src):
    rows = []
    for f in sorted(Path(src).glob("*.json")):
        if f.name == "MANIFEST.json":
            continue
        recs = json.loads(f.read_text())
        if not isinstance(recs, list):
            raise SystemExit(f"{f.name}: not a list of records")
        count, types = Counter(), defaultdict(set)
        for r in recs:
            for k, v in r.items():
                count[k] += 1
                types[k].add(TYPES[type(v)])
        rows += [(f.stem, k, count[k], len(recs), ",".join(sorted(types[k])), "unassigned") for k in sorted(count)]
    return rows


def main(argv):
    if len(argv) != 3 or not Path(argv[1]).is_dir():
        raise SystemExit(__doc__)
    rows = census(argv[1])
    head = "kind\tfield\trecords\tkind_records\tvalue_types\tengine_needs"
    Path(argv[2]).write_text(head + "\n" + "".join("\t".join(map(str, r)) + "\n" for r in rows))


if __name__ == "__main__":
    main(sys.argv)
