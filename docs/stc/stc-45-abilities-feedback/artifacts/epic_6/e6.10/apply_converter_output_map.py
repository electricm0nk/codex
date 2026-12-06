#!/usr/bin/env python3
"""Copy the converter's own output for the files converter_output_map.tsv names into the package, in place.

Usage: python3 apply_converter_output_map.py <repo-root> <dump-dir> [--check]
  <dump-dir> is `sheet_rule_convert --system starfinder-1e --dump <dir>`'s output. Each row's file is
  copied from the dump only when the dump's bytes have the row's sha256; no other file is touched.
--check exits 1 when a named file on disk is not the mapped bytes (the map is not yet applied).
"""
import hashlib, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
PREFIX = "data/starfinder-1e/sheet_rules/"


def main():
    root, dump = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve()
    check = "--check" in sys.argv
    rows = [l.split("\t") for l in (HERE / "converter_output_map.tsv").read_text().splitlines()[1:] if l.strip()]
    stale = 0
    for path, sha, _source in rows:
        target = root / path
        if hashlib.sha256(target.read_bytes()).hexdigest() == sha:
            continue
        stale += 1
        if check:
            print(f"not applied: {path}")
            continue
        data = (dump / path.removeprefix(PREFIX)).read_bytes()
        if hashlib.sha256(data).hexdigest() != sha:
            sys.exit(f"{path}: the dump's bytes are not the mapped converter output")
        target.write_bytes(data)
        print(f"applied: {path}")
    print(f"rows={len(rows)} {'not_applied' if check else 'applied'}={stale}")
    sys.exit(1 if check and stale else 0)


main()
