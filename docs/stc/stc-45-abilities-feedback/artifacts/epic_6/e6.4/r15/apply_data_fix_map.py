#!/usr/bin/env python3
"""Apply data_fix_map.tsv to the converted Starfinder package, in place and idempotently.

Usage: python3 apply_data_fix_map.py <repo-root> [--check]
  set_contribution: the variable file's contribution held through rule `key` becomes `value` (an Expr).
  set_members:      the pool member list `key` in _pool_members.json becomes `value`.
--check exits 1 when a file would change (the map is not yet applied).
"""
import json, pathlib, re, sys

HERE = pathlib.Path(__file__).resolve().parent


def write_vars(d):
    return json.dumps(d, separators=(",", ":"), ensure_ascii=False) + "\n"


def write_members(d):
    out = json.dumps(d, indent=2) + "\n"
    # The converter writes ':' inside strings as :.
    return re.sub(r'"[^"\n]*"', lambda m: m.group(0).replace(":", "\\u003a"), out)


def main():
    root = pathlib.Path(sys.argv[1]).resolve()
    check = "--check" in sys.argv
    rows = [l.split("\t") for l in (HERE / "data_fix_map.tsv").read_text().splitlines()[1:] if l.strip()]
    changed = 0
    for path, op, key, value, _source in rows:
        f = root / path
        text = f.read_text()
        d = json.loads(text)
        v = json.loads(value)
        if op == "set_contribution":
            d["contributions"] = [c for c in d["contributions"] if c["rule_id"] != key] + [{"rule_id": key, "expr": v, "when": "Always"}]
            new = write_vars(d)
        elif op == "set_members":
            assert key in d, f"{key} is a pool of {path}"
            d[key] = v
            new = write_members(d)
        else:
            sys.exit(f"unknown op {op}")
        if new != text:
            changed += 1
            if not check:
                f.write_text(new)
        print(f"{op}\t{path}\t{key}\t{'changed' if new != text else 'unchanged'}")
    print(f"rows {len(rows)} changed {changed}")
    sys.exit(1 if check and changed else 0)


if __name__ == "__main__":
    main()
