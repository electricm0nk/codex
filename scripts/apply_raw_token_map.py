#!/usr/bin/env python3
"""Apply a raw-token map file to corpus records in place.

The map is a TSV with the header `record	key	old_value	new_value	pcgen_line`:
* `record`: the record's path under `data/corpus/`;
* `old_value` empty: append `{key, new_value}` to the record's `data.raw_tokens` (made when absent);
* `old_value` set: replace the first `key` token holding exactly `old_value` with `new_value`.

A row whose `new_value` the record already holds for `key` is skipped, so a second run changes
nothing. Only `data.raw_tokens` is touched; the licence, `pi_field` and `pi_marker` stamps stay as
they are, as does the file's own layout; the run refuses a record that lacks any of the three. `--check` writes nothing and
exits 1 when a row is not applied yet.
"""
import argparse
import csv
import json
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
STAMPS = ("license", "pi_field", "pi_marker")


def apply_row(record, key, old, new):
    """Return True when the row changed `record`; raise when an `old_value` is not there."""
    tokens = record["data"].setdefault("raw_tokens", [])
    if any(token.get("key") == key and token.get("value") == new for token in tokens):
        return False
    if not old:
        tokens.append({"key": key, "value": new})
        return True
    for token in tokens:
        if token.get("key") == key and token.get("value") == old:
            token["value"] = new
            return True
    raise ValueError(f"no {key} token holds {old!r}")


def run(map_path, corpus_root, check):
    rows = list(csv.DictReader(open(map_path, encoding="utf-8"), delimiter="\t"))
    pending, changed, newline = [], {}, {}
    for row in rows:
        path = Path(corpus_root, row["record"])
        if path not in changed:
            text = path.read_text(encoding="utf-8")
            newline[path] = "\n" if text.endswith("\n") else ""
        record = changed.get(path) or json.loads(text)
        missing = [stamp for stamp in STAMPS if stamp not in record]
        if missing:
            raise ValueError(f"{row['record']}: no {', '.join(missing)}")
        if apply_row(record, row["key"], row["old_value"], row["new_value"]):
            pending.append(row["record"])
            changed[path] = record
    if not check:
        for path, record in changed.items():
            path.write_text(json.dumps(record, indent=2, ensure_ascii=False) + newline[path], encoding="utf-8")
    print(f"map rows {len(rows)}; rows {'to apply' if check else 'applied'} {len(pending)}; records {len(changed)}")
    return 1 if check and pending else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("map")
    parser.add_argument("--corpus-root", default=str(REPO / "data/corpus"))
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    return run(args.map, args.corpus_root, args.check)


if __name__ == "__main__":
    sys.exit(main())
