#!/usr/bin/env python3
"""The `.pcg` line census: every line kind, where the importer sends it, and where it belongs.

A line's kind is its first tag's key, read the way `crates/codex-ingest/src/pcg_import/parse.rs`
reads a line (BOM stripped, each line trimmed, blank and `#` lines skipped, split on `|` outside
`[...]`, empty parts dropped, the key cut at the first `:`). A file with no `PCGVERSION` or
`CHARACTERNAME` line is refused by the importer (`looks_like_a_character`) and is counted, not read.

Populations:
  PCGen's own test characters: every `*.pcg` under `--oracle-dir` (default `$PCGEN_REPO_DIR`),
      leaving out `build/` folders (a copy of `characters/` made by PCGen's build).
  The local samples: every `*.pcg` under `--sample-dir` (default `$CODEX_SAMPLE_DIR`; optional).
      Only kinds and counts leave a sample file; a key that is not key-shaped is folded into one row.

Today's target is the `MAPPING` row of `map.rs` (a key not in it is an unknown key: a custom feat).
The right target is `RIGHT` below: an app field token, `Setting`, `Derived` or `custom` (no app
field holds that kind of thing). Every MAPPING key and every kind seen must have a `RIGHT` entry.

Verdicts:
  right         today's rule is the right one (a Field whose text names the right field token).
  custom-wrong  today it becomes a custom record, and the app has a field (or it is a setting).
  custom-right  today it becomes a custom record, and no app field holds it.
  dropped       today it is only reported (Setting/Derived), and the app has a place for it.

    python3 scripts/pcg_line_census.py --output <tsv>   # write the TSV, print the tallies
    python3 scripts/pcg_line_census.py --check          # exit 1 while any row is custom-wrong
"""

from __future__ import annotations

import argparse
import os
import re
import sys
from collections import Counter

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MAP_RS = os.path.join(REPO_ROOT, "crates/codex-ingest/src/pcg_import/map.rs")

SETTING = "Setting"
DERIVED = "Derived"
CUSTOM = "custom"
NOT_A_KEY = "(not key-shaped: a continuation line)"
HEADER = ["line_kind", "count", "today_target", "right_target", "verdict", "oracle_lines", "sample_lines", "files"]

# Where each kind of thing lives in the app. A field token is a name `MAPPING`'s Field text must
# contain once the importer sends the line there (`CharacterBioDto`: character_hub.rs; the domain
# choice: class_seeds.rs `choice:cleric_domain` / `choice:inquisitor_domain`).
RIGHT = {
    "CLASS": "classLevels",
    "RACE": "raceId",
    "STAT": "abilityScores",
    "ABILITY": "selectedFeats",
    "FEAT": "selectedFeats",
    "SKILL": "skillAllocations",
    "SPELLNAME": "spellsSelected",
    "EQUIPNAME": "equipmentSelections",
    "EQUIPSET": "equipmentSets",
    "CALCEQUIPSET": "which EQUIPSET",
    "MONEY": "money.totalCopper",
    "CLASSABILITIESLEVEL": "hitPoints",
    "CHARACTERNAME": "displayLabel",
    "ALIGN": "bio.alignment",
    "DEITY": "bio.deity",
    "PLAYERNAME": "bio.playerName",
    "GENDER": "bio.sex",
    "AGE": "bio.age",
    "HEIGHT": "bio.height",
    "WEIGHT": "bio.weight",
    "HAIRCOLOR": "bio.hair",
    "EYECOLOR": "bio.eyes",
    "LANGUAGE": "bio.languages",
    # PCGen's free-text boxes: the biography and the description of the character ...
    "CHARACTERBIO": "bio.biography",
    "CHARACTERDESC": "bio.biography",
    # ... and the boxes that are notes about the character.
    "CHARACTERCOMP": "bio.notes",
    "CHARACTERASSET": "bio.notes",
    "CHARACTERMAGIC": "bio.notes",
    "CHARACTERDMNOTES": "bio.notes",
    "NOTE": "bio.notes",
    "DOMAIN": "selectedChoices",
    # Short personal facts: a line each of the biography.
    "EXPERIENCE": "bio.biography",
    "HANDED": "bio.biography",
    "SKINCOLOR": "bio.biography",
    "HAIRSTYLE": "bio.biography",
    "LOCATION": "bio.biography",
    "CITY": "bio.biography",
    "BIRTHDAY": "bio.biography",
    "BIRTHPLACE": "bio.biography",
    "PERSONALITYTRAIT1": "bio.biography",
    "PERSONALITYTRAIT2": "bio.biography",
    "SPEECHPATTERN": "bio.biography",
    "PHOBIAS": "bio.biography",
    "INTERESTS": "bio.biography",
    "CATCHPHRASE": "bio.biography",
    "REGION": "bio.biography",
    # Things about the character the app has no field for.
    "TEMPLATESAPPLIED": CUSTOM,
    "TEMPLATE": CUSTOM,
    "KIT": CUSTOM,
    "MASTER": CUSTOM,
    "FOLLOWER": CUSTOM,
    "CHRONICLEENTRY": CUSTOM,
    "TEMPBONUS": CUSTOM,
    "WEAPONPROF": DERIVED,
    "FEATPOOL": DERIVED,
    "USERPOOL": DERIVED,
    "FAVOREDCLASS": DERIVED,
    "AGESET": DERIVED,
    "SPELLBOOK": DERIVED,
    "SPELLLIST": DERIVED,
    # PCGen's own window and program settings.
    "TABNAME": SETTING,
    "AUTOSORTGEAR": SETTING,
    **{
        key: SETTING
        for key in (
            "PCGVERSION VERSION CAMPAIGN CAMPAIGNS GAMEMODE CHARACTERTYPE ROLLMETHOD PURCHASEPOINTS POOLPOINTS "
            "POOLPOINTSAVAIL PREVIEWSHEET TABLABEL AUTOSPELLS USEHIGHERKNOWN USEHIGHERPREPPED LOADCOMPANIONS "
            "USETEMPMODS SKILLSOUTPUTORDER SKILLFILTER AUTOSORTSKILLS IGNORECOST ALLOWDEBT AUTORESIZEGEAR PORTRAIT "
            "PORTRAITTHUMBNAILRECT SUPPRESSBIOFIELDS EXPERIENCETABLE"
        ).split()
    },
    # A multi-line value's next line: it belongs to the line above it.
    NOT_A_KEY: "the line above",
}


class CensusError(Exception):
    pass


_ROW = re.compile(r'^\s*\("([A-Z0-9_]+)",\s*KeyRule::(Field|Record|Derived)\("(.*)"\)\),\s*$|^\s*\("([A-Z0-9_]+)",\s*KeyRule::Setting\),\s*$')


def read_mapping(path: str) -> dict[str, tuple[str, str]]:
    """`MAPPING`'s rows: key -> (rule, text). Fails if a row of the table does not parse."""
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    start = text.find("pub const MAPPING")
    if start < 0:
        raise CensusError(f"{path}: no `pub const MAPPING`")
    body = text[start:text.index("\n];", start)].splitlines()[1:]
    mapping = {}
    for line in body:
        if not line.strip():
            continue
        m = _ROW.match(line)
        if not m:
            raise CensusError(f"{path}: a MAPPING row this census cannot read: {line.strip()}")
        if m.group(4):
            mapping[m.group(4)] = (SETTING, "")
        else:
            mapping[m.group(1)] = (m.group(2), m.group(3))
    return mapping


def _first_key(line: str) -> str | None:
    depth, part = 0, []
    for ch in line + "|":
        if ch == "[":
            depth += 1
        elif ch == "]":
            depth = max(depth - 1, 0)
        elif ch == "|" and depth == 0:
            if "".join(part).strip():
                return "".join(part).split(":", 1)[0].strip()
            part = []
            continue
        part.append(ch)
    return None


def line_kinds(text: str) -> list[str] | None:
    """The kind of every data line, or None when the importer refuses the file."""
    kinds = []
    for raw in text.lstrip("﻿").split("\n"):
        line = raw.strip()
        if line and not line.startswith("#"):
            key = _first_key(line)
            if key is not None:
                kinds.append(key)
    if not {"PCGVERSION", "CHARACTERNAME"} & set(kinds):
        return None
    return kinds


def _pcg_files(root: str, skip_build: bool) -> list[str]:
    out = []
    for dirpath, dirs, files in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d != ".git" and not (skip_build and d == "build"))
        out += [os.path.join(dirpath, f) for f in sorted(files) if f.lower().endswith(".pcg")]
    return out


def _verdict(rule: str | None, text: str, right: str) -> str:
    custom_today = rule in (None, "Record") or (rule == "Field" and "custom" in text)
    if right == CUSTOM:
        if custom_today:
            return "custom-right"
        if rule in (SETTING, "Derived"):
            return "dropped"
    elif right in (SETTING, DERIVED):
        if rule == right:
            return "right"
        if custom_today:
            return "custom-wrong"
    else:
        if rule == "Field" and right in text:
            return "right"
        if custom_today:
            return "custom-wrong"
        if rule in (SETTING, "Derived"):
            return "dropped"
    raise CensusError(f"no verdict for rule {rule} {text!r} against right target {right!r}")


def build(map_rs: str, oracle_dir: str, sample_dir: str | None, right: dict[str, str] | None = None):
    right = RIGHT if right is None else right
    mapping = read_mapping(map_rs)
    lines = {"oracle": Counter(), "sample": Counter()}
    files = Counter()
    stats = Counter()
    for population, root in (("oracle", oracle_dir), ("sample", sample_dir)):
        if not root:
            continue
        for path in _pcg_files(root, skip_build=population == "oracle"):
            stats[f"{population}_files_read"] += 1
            with open(path, encoding="utf-8", errors="replace") as fh:
                kinds = line_kinds(fh.read())
            if kinds is None:
                stats[f"{population}_files_refused"] += 1
                continue
            kinds = [k if re.fullmatch(r"[A-Z][A-Z0-9_]*", k) else NOT_A_KEY for k in kinds]
            lines[population].update(kinds)
            files.update(set(kinds))
    seen = set(lines["oracle"]) | set(lines["sample"])
    missing = sorted((seen | set(mapping)) - set(right))
    if missing:
        raise CensusError("no right target for: " + ", ".join(missing))
    rows = []
    for kind in sorted(seen | set(mapping) | (set(right) - {NOT_A_KEY})):
        rule, text = mapping.get(kind, (None, ""))
        today = "unknown key: a custom feat" if rule is None else (f"{rule}: {text}" if text else rule)
        rows.append({
            "line_kind": kind,
            "count": lines["oracle"][kind] + lines["sample"][kind],
            "today_target": today,
            "right_target": right[kind],
            "verdict": _verdict(rule, text, right[kind]),
            "oracle_lines": lines["oracle"][kind],
            "sample_lines": lines["sample"][kind] if sample_dir else "not read",
            "files": files[kind],
        })
    return rows, stats


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--map-rs", default=MAP_RS)
    ap.add_argument("--oracle-dir", default=os.environ.get("PCGEN_REPO_DIR"))
    ap.add_argument("--sample-dir", default=os.environ.get("CODEX_SAMPLE_DIR") or None)
    ap.add_argument("--output")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args(argv)
    if not args.oracle_dir or not os.path.isdir(args.oracle_dir):
        print('FAIL: no PCGen checkout; run eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"', file=sys.stderr)
        return 2
    try:
        rows, stats = build(args.map_rs, args.oracle_dir, args.sample_dir)
    except CensusError as err:
        print(f"FAIL: {err}", file=sys.stderr)
        return 2
    if args.output:
        with open(args.output, "w", encoding="utf-8") as fh:
            fh.write("\t".join(HEADER) + "\n")
            for row in rows:
                fh.write("\t".join(str(row[h]) for h in HEADER) + "\n")
    verdicts = Counter(row["verdict"] for row in rows)
    print(
        f"rows={len(rows)} lines={sum(row['count'] for row in rows)} "
        f"oracle_files={stats['oracle_files_read']} (refused {stats['oracle_files_refused']}) "
        f"sample_files={stats['sample_files_read'] if args.sample_dir else 'not read'}"
        f"{' (refused ' + str(stats['sample_files_refused']) + ')' if args.sample_dir else ''} "
        + " ".join(f"{v}={verdicts[v]}" for v in ("right", "custom-wrong", "custom-right", "dropped"))
    )
    if args.check and verdicts["custom-wrong"]:
        wrong = ", ".join(row["line_kind"] for row in rows if row["verdict"] == "custom-wrong")
        print(f"FAIL: {verdicts['custom-wrong']} custom-wrong rows: {wrong}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
