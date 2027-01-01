#!/usr/bin/env python3
"""Census: every record the pinned PCGen data marks `MULT:YES`, and whether the converted record carries `repeatable`.

A converted record names its source rows in `provenance.closure_rows` (`<path under the corpus root>:<line>`). Its
`MULT` is the last `MULT:` token over those rows, in order (a `.MOD` row overrides the row it modifies), as the
converter folds it. A record PCGen marks `MULT:YES` whose converted record is not `repeatable` is a mismatch: the
character could take it only once. Every `MULT:YES` row of a book the package converts (a file some closure row
names) that no converted record carries is listed as not converted.

    repeatable_mark_census.py [--data DIR] [--corpus-root DIR] [--out FILE]

Prints the counts; exits 1 when any mismatch is found. `--corpus-root` defaults to `$PCGEN_CORPUS_ROOT`
(`eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`).
"""
import argparse
import glob
import json
import os
import sys


def token(row, name):
    """The last `<name>:` token of a tab-separated `.lst` row, or None."""
    value = None
    for cell in row.split("\t"):
        cell = cell.strip()
        if cell.startswith(name + ":"):
            value = cell[len(name) + 1:]
    return value


def census(data_dir, corpus_root):
    lines = {}

    def row(path, number):
        if path not in lines:
            with open(os.path.join(corpus_root, path), encoding="utf-8", errors="replace") as handle:
                lines[path] = handle.read().split("\n")
        return lines[path][number - 1] if 0 < number <= len(lines[path]) else ""

    records = []
    carried = set()
    for file in sorted(glob.glob(os.path.join(data_dir, "*", "*", "*.json"))):
        with open(file, encoding="utf-8") as handle:
            for rule in json.load(handle):
                mult = None
                for ref in rule.get("provenance", {}).get("closure_rows", []):
                    path, _, number = ref.rpartition(":")
                    if not number.isdigit() or not os.path.exists(os.path.join(corpus_root, path)):
                        continue
                    carried.add((path, int(number)))
                    value = token(row(path, int(number)), "MULT")
                    if value is not None:
                        mult = value.upper() == "YES"
                if mult:
                    records.append({"id": rule["id"], "repeatable": bool(rule.get("repeatable"))})
    not_converted = []
    for path in sorted({path for path, _ in carried}):
        row(path, 1)
        for number, text in enumerate(lines[path], start=1):
            if not text.lstrip().startswith("#") and (token(text, "MULT") or "").upper() == "YES" and (path, number) not in carried:
                not_converted.append(f"{path}:{number}")
    mismatches = [record["id"] for record in records if not record["repeatable"]]
    return {
        "records_pcgen_marks_mult_yes": len(records),
        "of_them_repeatable": len(records) - len(mismatches),
        "mult_yes_and_not_repeatable": len(mismatches),
        "mismatches": mismatches,
        "mult_yes_rows_no_converted_record_carries": len(not_converted),
        "not_converted": not_converted,
        "records": records,
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--data", default="data/sheet_rules")
    parser.add_argument("--corpus-root", default=os.environ.get("PCGEN_CORPUS_ROOT"))
    parser.add_argument("--out")
    args = parser.parse_args(argv)
    if not args.corpus_root or not os.path.isdir(args.corpus_root):
        print("no corpus root: run eval \"$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)\" or pass --corpus-root", file=sys.stderr)
        return 2
    result = census(args.data, args.corpus_root)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            json.dump(result, handle, indent=1)
            handle.write("\n")
    for key in ("records_pcgen_marks_mult_yes", "of_them_repeatable", "mult_yes_and_not_repeatable", "mult_yes_rows_no_converted_record_carries"):
        print(f"{key}: {result[key]}")
    for record in result["mismatches"]:
        print(f"MULT:YES and not repeatable: {record}")
    return 1 if result["mismatches"] else 0


if __name__ == "__main__":
    sys.exit(main())
