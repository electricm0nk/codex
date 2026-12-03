#!/usr/bin/env python3
"""E8.2: applies `domain_map.tsv` (from `make_domain_map.py`) to the `rules_tables` spell tables.

Each mapped row gains `"domains": [{"domain": ..., "level": ...}, ...]` as its last field, in map
order; no other byte of a table changes. Refuses a map row whose (table, key) is not a row of that
table, and a table row that already carries `domains`. Prints rows changed per table.
Afterwards `cargo run --locked --bin rules_tables_package -- --check` confirms the canonical form.

Usage: python3 apply_domain_map.py   (from the repo root)
"""
import csv
import json
import os
import sys
from collections import OrderedDict

HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    by_row = OrderedDict()
    with open(os.path.join(HERE, "domain_map.tsv")) as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            by_row.setdefault((row["table"], row["key"]), []).append(
                OrderedDict([("domain", row["domain"]), ("level", int(row["level"]))])
            )
    tables = sorted({table for table, _ in by_row})
    for table in tables:
        path = f"data/rules_tables/{table}.json"
        doc = json.load(open(path), object_pairs_hook=OrderedDict)
        index = {row["key"]: row for row in doc["rows"]}
        changed = 0
        for (t, key), domains in by_row.items():
            if t != table:
                continue
            if key not in index:
                sys.exit(f"{table}: no row {key!r}")
            if "domains" in index[key]:
                sys.exit(f"{table}: row {key!r} already carries domains")
            index[key]["domains"] = domains
            changed += 1
        with open(path, "w") as out:
            out.write(json.dumps(doc, indent=2, ensure_ascii=False) + "\n")
        print(f"{table}\trows changed {changed}\tof {len(doc['rows'])}")


if __name__ == "__main__":
    main()
