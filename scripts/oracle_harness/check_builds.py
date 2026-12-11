#!/usr/bin/env python3
"""Gate over our own Pathfinder 1e import test set, `tests/fixtures/pcg_characters/builds.tsv`.

    check_builds.py [--builds PATH] [--repo DIR]      exit 0 when every rule holds, else 1 with one line per fault
    check_builds.py --draw --seed N [--repo DIR]      print the seeded level draw (class<TAB>level), the generator
                                                      the file's `level` column is taken from

The class list is derived from `data/sheet_rules/*/class/*.json`, never typed: a class's principal record (an id
with no `#`) whose tags hold both `Base` and `PC`, or a tag ending in ` Class Selection` (Pathfinder Unchained's
four replacement base classes); minus the fallen states whose slug starts `ex_` (Ex-Paladin and the like: a
character becomes one by breaking a code, nobody builds one). Prestige, NPC, monster and companion classes are out.

Rules: one row per class (its first-listed class); the row's level is the seeded draw for that class and the
class levels sum to it; every class named exists in the data; at least 6 multiclass rows, one of them
Skald/Shifter; at least one drow; containers on at least 3 rows; every one of the 16 body slots filled at level 3
or above; the armour and the main-hand weapon of every row carry an enhancement bonus, a special material or a
named magic item; a link per row.
"""

import argparse
import csv
import glob
import json
import os
import random
import re
import sys

DEFAULT_BUILDS = "tests/fixtures/pcg_characters/builds.tsv"

# `BodySlot` in src/rules_core/body_slots.rs, minus `WieldTwoHanded` and `None`.
SLOTS = [
    "Armor", "Shield", "Belt", "Body", "Chest", "Eyes", "Feet", "Hands", "Head",
    "Headband", "Neck", "Ring", "Shoulders", "Wrist", "WieldMain", "WieldOff",
]
COLUMNS = ["slug", "classes", "level", "race", "feats", *SLOTS, "containers", "link"]
MIN_MULTICLASS = 6
MIN_CONTAINER_ROWS = 3

# An enhancement bonus, a special material, or a named magic armour or weapon.
_MAGIC = re.compile(
    r"\+\d|\b(mithral|adamantine|darkwood|cold iron|alchemical silver|silvered|dragonhide|darkleaf|"
    r"celestial armor|elven chain|ghost touch|flaming|frost|shock|holy|keen|bane|agile|"
    r"glamered|shadow|fortification|spell resistance)\b",
    re.IGNORECASE,
)


def _class_records(repo):
    for path in sorted(glob.glob(os.path.join(repo, "data", "sheet_rules", "*", "class", "*.json"))):
        with open(path) as f:
            for rec in json.load(f):
                if "#" not in rec["id"]:
                    yield rec["id"].rsplit(":", 1)[-1], rec.get("tags", [])


def all_classes(repo):
    return sorted({slug for slug, _ in _class_records(repo)})


def base_classes(repo):
    out = set()
    for slug, tags in _class_records(repo):
        base = ("Base" in tags and "PC" in tags) or any(t.endswith(" Class Selection") for t in tags)
        if base and not slug.startswith("ex_"):
            out.add(slug)
    return sorted(out)


def seeded_levels(seed, classes):
    rng = random.Random(seed)
    return {c: rng.randint(1, 20) for c in sorted(classes)}


def is_magic_or_special(item):
    return bool(_MAGIC.search(item))


def parse_classes(text):
    """`skald:6/shifter:4` -> [("skald", 6), ("shifter", 4)]; None if malformed."""
    out = []
    for part in text.split("/"):
        m = re.fullmatch(r"([a-z0-9_]+):(\d+)", part.strip())
        if not m:
            return None
        out.append((m.group(1), int(m.group(2))))
    return out or None


def slot_errors(row):
    if int(row["level"]) < 3:
        return []
    return [f"{row['slug']}: level {row['level']} leaves slot {s} empty" for s in SLOTS if not row[s].strip()]


def check_rows(rows, seed, repo, min_multiclass=MIN_MULTICLASS):
    errors = []
    bases = base_classes(repo)
    known = set(all_classes(repo))
    draw = seeded_levels(seed, bases)
    primaries = {}
    multiclass = 0
    skald_shifter = drow = containers = 0
    for row in rows:
        slug = row["slug"]
        if not row["link"].startswith("https://"):
            errors.append(f"{slug}: no https link to the build it follows")
        for col in ("race", "feats"):
            if not row[col].strip():
                errors.append(f"{slug}: {col} is empty")
        classes = parse_classes(row["classes"])
        if classes is None:
            errors.append(f"{slug}: classes `{row['classes']}` is not class:level[/class:level...]")
            continue
        try:
            level = int(row["level"])
        except ValueError:
            errors.append(f"{slug}: level `{row['level']}` is not a number")
            continue
        for c, _ in classes:
            if c not in known:
                errors.append(f"{slug}: class {c} is not in data/sheet_rules/*/class/")
        if sum(n for _, n in classes) != level:
            errors.append(f"{slug}: class levels sum to {sum(n for _, n in classes)}, row level is {level}")
        primary = classes[0][0]
        if primary != slug:
            errors.append(f"{slug}: slug differs from its first-listed class {primary}")
        if primary in primaries:
            errors.append(f"{slug}: class {primary} already has a row ({primaries[primary]})")
        primaries[primary] = slug
        if primary in draw and draw[primary] != level:
            errors.append(f"{slug}: level {level} is not the seeded draw {draw[primary]} (seed {seed})")
        if len(classes) > 1:
            multiclass += 1
        names = {c for c, _ in classes}
        if {"skald", "shifter"} <= names:
            skald_shifter += 1
        if row["race"].strip().lower() == "drow":
            drow += 1
        if row["containers"].strip():
            containers += 1
        errors.extend(slot_errors(row))
        for s in ("Armor", "WieldMain"):
            if not is_magic_or_special(row[s]):
                errors.append(f"{slug}: {s} `{row[s]}` is plain (no enhancement, special material or named magic)")
    for c in bases:
        if c not in primaries:
            errors.append(f"{c}: no row for this class")
    for c in primaries:
        if c not in draw:
            errors.append(f"{c}: has a row but is not a base class of the derived list")
    if multiclass < min_multiclass:
        errors.append(f"{multiclass} multiclass rows, need at least {min_multiclass}")
    if not skald_shifter:
        errors.append("no Skald/Shifter multiclass row")
    if not drow:
        errors.append("no drow row")
    if containers < MIN_CONTAINER_ROWS:
        errors.append(f"{containers} rows carry containers, need at least {MIN_CONTAINER_ROWS}")
    return errors


def read_builds(path):
    """The file's `# seed: N` comment line and its rows."""
    seed = None
    lines = []
    with open(path, newline="") as f:
        for line in f:
            m = re.match(r"#\s*seed:\s*(\d+)", line)
            if m:
                seed = int(m.group(1))
            elif not line.startswith("#"):
                lines.append(line)
    reader = csv.DictReader(lines, delimiter="\t")
    if reader.fieldnames != COLUMNS:
        raise SystemExit(f"{path}: columns {reader.fieldnames} differ from {COLUMNS}")
    if seed is None:
        raise SystemExit(f"{path}: no `# seed: N` line")
    return seed, list(reader)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    ap.add_argument("--repo", default=root)
    ap.add_argument("--builds")
    ap.add_argument("--draw", action="store_true")
    ap.add_argument("--seed", type=int)
    args = ap.parse_args(argv)
    if args.draw:
        if args.seed is None:
            ap.error("--draw needs --seed")
        for c, lvl in seeded_levels(args.seed, base_classes(args.repo)).items():
            print(f"{c}\t{lvl}")
        return 0
    seed, rows = read_builds(args.builds or os.path.join(args.repo, DEFAULT_BUILDS))
    errors = check_rows(rows, seed, args.repo)
    for e in errors:
        print(e)
    multi = sum(1 for r in rows if "/" in r["classes"])
    print(f"{len(rows)} rows, {len(base_classes(args.repo))} classes, {multi} multiclass, seed {seed}: "
          f"{'FAIL ' + str(len(errors)) + ' faults' if errors else 'OK'}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
