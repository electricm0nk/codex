#!/usr/bin/env python3
"""A firearm's misfire value and capacity, as `Misfire` and `Capacity` stat-block lines on its
sheet-rule record, filled in place from the pinned PCGen data.

The converter (`sheet_rule/convert.rs`, `firearm_misfire` / `firearm_capacity`) writes the same two
lines on a fresh conversion; this script edits the committed records in place instead of
regenerating the package, from a map file it builds and then applies:

    eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"
    python3 scripts/firearm_lines_from_oracle.py build MAP.tsv   # read the pinned rows
    python3 scripts/firearm_lines_from_oracle.py apply MAP.tsv   # edit the records the map names
    python3 scripts/firearm_lines_from_oracle.py check MAP.tsv   # every Firearm record: lines or a named reason

Map columns: file, rule id, misfire, capacity, reason (empty when both lines are written), and the
PCGen rows (closure rows) the values were read from. `cargo run -p codex-ingest --bin
sheet_rule_convert -- --check` is the second implementation: it fails when a record here differs
from a fresh conversion.
"""
import glob
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RULES = os.path.join(ROOT, "data", "sheet_rules")
COLUMNS = ["file", "rule", "misfire", "capacity", "reason", "pcgen_rows"]


def misfire_of(sprop):
    m = re.match(r"Misfire (?:on )?(\d[\d-]*)", sprop.strip())
    return m.group(1).rstrip("-") if m else None


def capacity_of(contains):
    counts = [int(n) for n in re.findall(r"=\s*(\d+)", "|".join(contains.split("|")[1:]))]
    return max(counts) if counts else None


def firearm_rules():
    for path in sorted(glob.glob(os.path.join(RULES, "**", "*.json"), recursive=True)):
        try:
            rules = json.load(open(path, encoding="utf-8"))
        except ValueError:
            continue
        if not isinstance(rules, list):
            continue
        for rule in rules:
            if isinstance(rule, dict) and "Firearm" in (rule.get("tags") or []):
                yield os.path.relpath(path, ROOT), rule


def read_rows(rows):
    root = os.environ.get("PCGEN_CORPUS_ROOT")
    if not root:
        sys.exit("PCGEN_CORPUS_ROOT is unset: eval \"$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)\"")
    tokens = []
    for cite in rows:
        path, line = cite.rsplit(":", 1)
        lines = open(os.path.join(root, path), encoding="utf-8", errors="replace").read().split("\n")
        fields = [t for t in lines[int(line) - 1].split("\t") if t.strip()]
        # `Pistol.COPY=Pistol of the Infinite Sky` starts from the base line's tokens, as the converter's closure does.
        copy = re.match(r"(.+)\.COPY=", fields[0]) if fields else None
        if copy:
            base = next((l for l in lines if l.split("\t", 1)[0] == copy.group(1)), "")
            tokens += [t for t in base.split("\t")[1:] if t.strip()]
        tokens += fields
    return tokens


def build(map_path):
    out = []
    for path, rule in firearm_rules():
        rows = rule["provenance"]["closure_rows"]
        misfire = capacity = fumble_range = None
        tokens = read_rows(rows)
        for token in tokens:
            key, _, value = token.partition(":")
            if key == "SPROP":
                value = value.removeprefix("SPROP:")
                if misfire_of(value):
                    misfire = misfire_of(value)
                elif "never misfires" in value.lower():
                    misfire = fumble_range = None
            elif key == "FUMBLERANGE":
                # `FUMBLERANGE:1-2`: the misfire where no SPROP states one (the oracle prints it as FIREARM.n.MISFIRE).
                fumble_range = value.strip() or None
            elif key == "CONTAINS":
                capacity = capacity_of(value) or capacity
        misfire = misfire or fumble_range
        reasons = []
        if "#" in rule["id"]:
            reasons.append("a second head: its principal record holds the lines")
        elif rule["id"].split(":")[1] != "equipment":
            reasons.append("an item modifier, not a firearm")
        else:
            if misfire is None:
                reasons.append("never misfires" if any("never misfires" in t.lower() for t in tokens) else "no Misfire in its SPROP rows and no FUMBLERANGE")
            if capacity is None:
                reasons.append("no counted load in a CONTAINS row")
        out.append([path, rule["id"], misfire or "", "" if capacity is None else str(capacity), "; ".join(reasons), " ".join(rows)])
    with open(map_path, "w", encoding="utf-8") as f:
        f.write("\t".join(COLUMNS) + "\n")
        for row in out:
            f.write("\t".join(row) + "\n")
    print(f"rows={len(out)} written to {map_path}")


def load_map(map_path):
    with open(map_path, encoding="utf-8") as f:
        header = f.readline().rstrip("\n").split("\t")
        assert header == COLUMNS, header
        return [dict(zip(COLUMNS, line.rstrip("\n").split("\t"))) for line in f if line.strip()]


def stat(label, text):
    return {"family": {"StatBlock": label}, "pieces": [{"Text": text}], "pick_last": False, "suppress_when_all_zero": False}


def apply(map_path):
    changed = 0
    by_file = {}
    for row in load_map(map_path):
        if row["rule"].count("#") == 0 and row["rule"].split(":")[1] == "equipment" and (row["misfire"] or row["capacity"]):
            by_file.setdefault(row["file"], []).append(row)
    for path, rows in sorted(by_file.items()):
        full = os.path.join(ROOT, path)
        rules = json.load(open(full, encoding="utf-8"))
        for row in rows:
            rule = next(r for r in rules if r["id"] == row["rule"])
            prose = rule.setdefault("prose", [])
            families = [seg["family"] for seg in prose]
            has_misfire, has_capacity = {"StatBlock": "Misfire"} in families, {"StatBlock": "Capacity"} in families
            if has_misfire or (has_capacity and not row["misfire"]):
                continue
            if has_capacity:
                # A record whose Capacity line is already written gets its Misfire line just before it.
                at, new = families.index({"StatBlock": "Capacity"}), [stat("Misfire", row["misfire"])]
            else:
                # The converter appends them at the end of the stat block, before any WhenActive line.
                at = len(prose)
                while at > 0 and prose[at - 1]["family"] == "WhenActive":
                    at -= 1
                new = ([stat("Misfire", row["misfire"])] if row["misfire"] else []) + ([stat("Capacity", row["capacity"])] if row["capacity"] else [])
            prose[at:at] = new
            changed += 1
        with open(full, "w", encoding="utf-8") as f:
            f.write(json.dumps(rules, separators=(",", ":"), ensure_ascii=False) + "\n")
    print(f"records changed={changed} files={len(by_file)}")


def check(map_path):
    named = {row["rule"]: row for row in load_map(map_path)}
    missing = []
    total = with_lines = 0
    for path, rule in firearm_rules():
        total += 1
        families = [seg["family"] for seg in rule.get("prose", [])]
        if {"StatBlock": "Misfire"} in families and {"StatBlock": "Capacity"} in families:
            with_lines += 1
        elif not (rule["id"] in named and named[rule["id"]]["reason"]):
            missing.append(rule["id"])
        elif {"StatBlock": "Misfire"} not in families and any(t.startswith("FUMBLERANGE:") for t in read_rows(rule["provenance"]["closure_rows"])):
            # A reason does not excuse a misfire the pinned line states as `FUMBLERANGE`.
            missing.append(f"{rule['id']} (its PCGen line states FUMBLERANGE)")
    print(f"firearm records={total} with misfire and capacity={with_lines} named with a reason={total - with_lines - len(missing)} unexplained={len(missing)}")
    for rule in missing:
        print(f"  unexplained: {rule}")
    return 1 if missing else 0


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("build", "apply", "check"):
        sys.exit(__doc__)
    sys.exit({"build": build, "apply": apply, "check": check}[sys.argv[1]](sys.argv[2]) or 0)
