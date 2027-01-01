#!/usr/bin/env python3
"""The equipment name census: two lists over the equipment rows the catalog serves.

List (a), `equipment-names.tsv`: every row `equipment_resolver::equipment_catalog_rows` serves whose
`name` is not a PCGen name of the same key. A PCGen name of a key is the name of a pinned PCGen
equipment record with that key (the line's head, or the name after `.COPY=`) or its `OUTPUTNAME`
when that holds no `[...]` placeholder. A row whose name is a licence stand-in (`name_pi_citation`)
and a row whose key no PCGen record holds are counted, not listed.

List (b), `equipment-unmatched.tsv`: every `EQUIPNAME` line of the `.pcg` files the line census
reads (`pcg_line_census.py`: PCGen's own test characters and the local samples) that
`catalog.rs` `equipment_key` does not match, read the way `map.rs` `read_item` reads it (a line of
0 copies is not looked up; the candidates are BASEITEM, DATA's KEY, then the line's name). Each one
is looked up in the pinned PCGen data of its game mode, and gets a status:
  in our data, not matched   a catalog row holds it under another name form (PCGen's KEY, line
                             name or OUTPUTNAME of the record the line names, or the name with
                             `Masterwork`, `+N` and `(...)` taken off)
  in PCGen, not in our data  the PCGen record and its book (the `CAMPAIGN` of the `.pcc` that loads it)
  natural attack             a `Name (Natural/...)` line: PCGen writes a race's attacks as items
  not in PCGen               a player's own item
A line `equipment_key` matches only to a base record (`Longsword (Base)`, the shape PCGen's
`.COPY=` records are made from) is listed too: `in our data, matched to its base` when the line's
name names the record made from that base and we hold it (`Dagger` on BASEITEM `Dagger (Base)`
resolves to the base row, not the `Dagger` row), `in PCGen, not in our data` when we do not, and
`matched to a base record` when the line names no such record. These are counted apart from the
lines `equipment_key` does not match.
A Starfinder file is read against another catalog (`Catalog::load_sf`) and is counted, not matched.
Only PCGen's names leave a sample file: a sample line that names no PCGen record is one
"(a player's own item)" row.

The catalog is read from `data/rules_tables` in the resolver's chain order (`catalog_table_ids`),
not from the built binary.

    python3 scripts/equipment_name_census.py --out-dir <dir>   # write both lists, print the counts
    python3 scripts/equipment_name_census.py --check           # exit 1 while list (a) has a row or
                                                               # list (b) has an `in our data` row
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from collections import Counter, defaultdict
from typing import NamedTuple

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pcg_line_census import _pcg_files  # noqa: E402

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

MATCHED = "matched"
NO_COPIES = "0 copies: not looked up"
STARFINDER = "Starfinder: another catalog"
IN_OUR_DATA = "in our data, not matched"
IN_PCGEN = "in PCGen, not in our data"
NATURAL_ATTACK = "natural attack"
NOT_IN_PCGEN = "not in PCGen"
OWN_ITEM = "(a player's own item)"
BASE_ONLY = "matched to a base record"
OURS_BY_BASE = "in our data, matched to its base"
UNMATCHED = (IN_OUR_DATA, IN_PCGEN, NATURAL_ATTACK, NOT_IN_PCGEN)
LISTED = UNMATCHED + (OURS_BY_BASE, BASE_ONLY)

NAMES_HEADER = ["book", "key", "catalog_name", "pcgen_name", "kind", "pcgen_book", "pcgen_lst", "pcgen_line", "codex_table"]
UNMATCHED_HEADER = ["status", "item", "catalog_key", "pcgen_book", "pcgen_lst", "oracle_lines", "sample_lines"]

# `hand_authored_equipment_rows` (equipment_resolver.rs) in its chain order; each book's tables in
# the order its own `equipment_tables()` then `equipmod_tables()` extend them.
HAND_TABLES = [
    "crb/equipment_data/arms_armor/ARMS_ARMOR_TABLE",
    "crb/equipment_data/general/GENERAL_TABLE",
    "crb/equipment_data/magic_items/MAGIC_ITEMS_TABLE",
    "crb/equipment_data/equipmods/EQUIPMODS_TABLE",
    "apg/equipment_tables/EQUIPMENT_TABLE",
    "acg/equipment_data/general/GENERAL_TABLE",
    "acg/equipment_data/arms_armor/ARMS_ARMOR_TABLE",
    "acg/equipment_data/magic_items/MAGIC_ITEMS_TABLE",
    "acg/equipment_data/equipmods/EQUIPMODS_TABLE",
    "beastiary1/equipment_tables/EQUIPMENT_TABLE",
    "advanced_race_guide/equipment_data/general/GENERAL_TABLE",
    "advanced_race_guide/equipment_data/arms_armor/ARMS_ARMOR_TABLE",
    "advanced_race_guide/equipment_data/magic_items/MAGIC_ITEMS_TABLE",
    "advanced_race_guide/equipment_data/equipmods/EQUIPMODS_TABLE",
    "pathfinder_unchained/equipment_tables/equipment_tables",
    "ultimate_intrigue/equipment_tables/equipment_tables",
    "ultimate_intrigue/equipment_tables/equipmod_tables",
    "ultimate_equipment/equipment_tables/equipment_tables",
    "ultimate_equipment/equipment_tables/equipmod_tables",
    "ultimate_magic/equipment_tables/GENERAL_TABLE",
    "ultimate_magic/equipment_tables/ARMS_ARMOR_TABLE",
    "ultimate_psionics/equipment_tables/EQUIPMENT_TABLE",
    "ultimate_psionics/equipment_tables/EQUIPMODS_TABLE",
    "ultimate_combat/equipment_tables/GENERAL_TABLE",
    "ultimate_combat/equipment_tables/MAGIC_ITEMS_TABLE",
    "ultimate_combat/equipment_tables/ARMS_ARMOR_TABLE",
    "ultimate_combat/equipment_tables/EQUIPMODS_TABLE",
]
GAP_RS = "src/rules_core/rules_catalog/equipment_gap_tables.rs"
# The `EQUIPMENT_BOOK_*` code each hand table's rows carry (a gap row carries its own `book`).
BOOK_CODES = {
    "crb": "CRB", "apg": "APG", "acg": "ACG", "beastiary1": "B1", "advanced_race_guide": "ARG", "pathfinder_unchained": "PU",
    "ultimate_intrigue": "UI", "ultimate_equipment": "UE", "ultimate_magic": "UM", "ultimate_psionics": "UPSI",
    "ultimate_combat": "UC",
}

GAME_MODE_DIRS = {"Pathfinder_RPG": "pathfinder", "35e": "35e", "3e": "3e", "Modern": "modern", "Starfinder": "starfinder"}


class CatalogRow(NamedTuple):
    book: str
    key: str
    name: str
    pi_citation: str | None
    table: str


def fold(name: str) -> str:
    """`catalog.rs` `fold`: ASCII alphanumerics, lowercased."""
    return "".join(ch.lower() for ch in name if ch.isascii() and ch.isalnum())


# ---------------------------------------------------------------------------------------------
# The catalog


def catalog_table_ids(repo: str) -> list[str]:
    """The hand tables, then `equipment_gap_rows`' list as the Rust source orders it."""
    with open(os.path.join(repo, GAP_RS), encoding="utf-8") as fh:
        text = fh.read()
    body = text[text.index("pub fn equipment_gap_rows"):]
    body = body[: body.index(".into_iter()")]
    return HAND_TABLES + [f"equipment_gap_tables/{name}" for name in re.findall(r"&\*([A-Z0-9_]+_GAP_ROWS)", body)]


def read_catalog(repo: str) -> list[CatalogRow]:
    rows = []
    for table in catalog_table_ids(repo):
        with open(os.path.join(repo, "data/rules_tables", table + ".json"), encoding="utf-8") as fh:
            data = json.load(fh)
        book = BOOK_CODES.get(table.split("/", 1)[0], "")
        for row in data["rows"]:
            rows.append(CatalogRow(row.get("book", book), row["key"], row["name"], row.get("name_pi_citation"), table))
    return rows


def catalog_folds(catalog: list[CatalogRow]) -> dict[str, str]:
    """`Catalog::load`'s equipment map: every key folded first, then every name; first wins."""
    folds: dict[str, str] = {}
    for row in catalog:
        folds.setdefault(fold(row.key), row.key)
    for row in catalog:
        folds.setdefault(fold(row.name), row.key)
    return folds


# ---------------------------------------------------------------------------------------------
# The pinned PCGen data


class Record(NamedTuple):
    name: str
    key: str
    output_name: str | None
    copy_base: str | None
    lst: str
    line: int
    book: str


def _pcc_books(mode_root: str, data_root: str) -> tuple[dict[str, str], dict[str, str]]:
    """lst path -> CAMPAIGN of the `.pcc` that loads it (its own folder's first), and dir -> CAMPAIGN."""
    own, borrowed, by_dir = {}, {}, {}
    for dirpath, dirs, files in os.walk(mode_root):
        dirs.sort()
        for name in sorted(f for f in files if f.endswith(".pcc")):
            campaign, loads = None, []
            with open(os.path.join(dirpath, name), encoding="utf-8", errors="replace") as fh:
                for line in fh:
                    if line.startswith("CAMPAIGN:"):
                        campaign = line[len("CAMPAIGN:"):].split("\t")[0].strip()
                    elif line.startswith("EQUIPMENT:") or line.startswith("EQUIPMOD:"):
                        loads.append(line.split(":", 1)[1].split("|")[0].strip())
            if not campaign:
                continue
            by_dir.setdefault(dirpath, campaign)
            for load in loads:
                if load.startswith("@"):
                    borrowed.setdefault(os.path.normpath(os.path.join(data_root, load[1:].lstrip("/"))), campaign)
                else:
                    own.setdefault(os.path.normpath(os.path.join(dirpath, load)), campaign)
    return {**borrowed, **own}, by_dir


def _book_of(path: str, loaded: dict[str, str], by_dir: dict[str, str], mode_root: str) -> str:
    if path in loaded:
        return loaded[path]
    folder = os.path.dirname(path)
    while folder.startswith(mode_root):
        if folder in by_dir:
            return by_dir[folder]
        folder = os.path.dirname(folder)
    return ""


class PcgenIndex:
    """Every equipment record (`*equip*.lst`) of a game mode, by key and by folded name."""

    def __init__(self, data_root: str):
        self.data_root = data_root
        self._modes: dict[str, tuple[dict[str, list[Record]], dict[str, list[Record]]]] = {}

    def mode(self, mode_dir: str):
        if mode_dir not in self._modes:
            self._modes[mode_dir] = self._read(mode_dir)
        return self._modes[mode_dir]

    def _read(self, mode_dir: str):
        root = os.path.join(self.data_root, mode_dir)
        loaded, by_dir = _pcc_books(root, self.data_root)
        by_key: dict[str, list[Record]] = defaultdict(list)
        by_fold: dict[str, list[Record]] = defaultdict(list)
        bases: set[str] = set()
        for dirpath, dirs, files in os.walk(root):
            dirs.sort()
            for name in sorted(f for f in files if f.endswith(".lst") and "equip" in f):
                path = os.path.join(dirpath, name)
                book = _book_of(os.path.normpath(path), loaded, by_dir, root)
                rel = os.path.relpath(path, self.data_root)
                with open(path, encoding="utf-8", errors="replace") as fh:
                    for number, raw in enumerate(fh, 1):
                        record = _record(raw, rel, number, book)
                        if record is None:
                            continue
                        by_key[record.key].append(record)
                        if record.copy_base:
                            bases.add(record.copy_base)
                        for form in {record.name, record.key, record.output_name or ""}:
                            if form and "[" not in form:
                                by_fold[fold(form)].append(record)
        return by_key, by_fold, bases

    def is_base(self, key: str, mode_dir: str) -> bool:
        """A record other records are `.COPY=` of: `Longsword (Base)`, an abstract shape, no item."""
        return key in self.mode(mode_dir)[2]

    def by_key(self, key: str, mode_dir: str = "pathfinder") -> list[Record]:
        return self.mode(mode_dir)[0].get(key, [])

    def by_name(self, name: str, mode_dir: str) -> list[Record]:
        return self.mode(mode_dir)[1].get(fold(name), [])


def _record(raw: str, rel: str, number: int, book: str) -> Record | None:
    line = raw.rstrip("\r\n")
    if not line.strip() or line.startswith("#") or line.startswith("SOURCE"):
        return None
    tokens = [token for token in line.split("\t") if token]
    head = tokens[0].strip()
    if head.endswith((".MOD", ".FORGET")):
        return None
    copy_base = None
    if ".COPY=" in head:
        copy_base, head = head.split(".COPY=", 1)
    tags = {}
    for token in tokens[1:]:
        if ":" in token:
            key, value = token.split(":", 1)
            tags.setdefault(key.strip(), value.strip())
    return Record(head, tags.get("KEY", head), tags.get("OUTPUTNAME"), copy_base, rel, number, book)


# ---------------------------------------------------------------------------------------------
# List (a)


def name_list(catalog: list[CatalogRow], index: PcgenIndex) -> tuple[list[dict], Counter]:
    rows, tally = [], Counter()
    for row in catalog:
        tally["served"] += 1
        if row.pi_citation or row.name.startswith("Codex-Named Unit ("):
            tally["pi-neutral"] += 1
            continue
        records = index.by_key(row.key)
        if not records:
            tally["no PCGen record"] += 1
            continue
        names = {r.name for r in records} | {r.output_name for r in records if r.output_name and "[" not in r.output_name}
        # An equipmod line PCGen leads with `|` names the mod without it: the name is the rest.
        names |= {n[1:] for n in names if n.startswith("|")}
        if row.name in names:
            tally["right"] += 1
            continue
        if any(r.copy_base == row.name for r in records):
            kind = "copy-base-name"
        elif any(r.output_name == row.name for r in records):
            kind = "outputname-placeholder"
        elif any(n.lower() == row.name.lower() for n in names):
            kind = "case-only"
        elif row.name == row.key:
            kind = "key-as-name"
        else:
            kind = "other"
        tally[kind] += 1
        first = records[0]
        rows.append({
            "book": row.book, "key": row.key, "catalog_name": row.name,
            "pcgen_name": " | ".join(sorted({r.name for r in records})), "kind": kind,
            "pcgen_book": first.book, "pcgen_lst": first.lst, "pcgen_line": first.line, "codex_table": row.table,
        })
    return rows, tally


# ---------------------------------------------------------------------------------------------
# List (b)


def split_tags(text: str) -> list[tuple[str, str]]:
    """`parse.rs` `split_tags`: split on `|` outside `[...]`; a leaf value's entities decode."""
    parts, current, depth = [], [], 0
    for ch in text:
        if ch == "[":
            depth += 1
        elif ch == "]":
            depth = max(depth - 1, 0)
        elif ch == "|" and depth == 0:
            parts.append("".join(current))
            current = []
            continue
        current.append(ch)
    parts.append("".join(current))
    tags = []
    for part in parts:
        if not part.strip():
            continue
        key, sep, value = part.partition(":")
        if not sep:
            tags.append((part.strip(), ""))
        else:
            tags.append((key.strip(), value if value.lstrip().startswith("[") else _decode(value)))
    return tags


def _decode(value: str) -> str:
    for entity, ch in (("&nl;", "\n"), ("&cr;", ""), ("&lf;", "\n"), ("&colon;", ":"), ("&pipe;", "|"),
                       ("&lbracket;", "["), ("&rbracket;", "]"), ("&amp;", "&")):
        value = value.replace(entity, ch)
    return value


def _quantity(value: str | None) -> int:
    try:
        return max(round(float(value.strip())), 0) if value is not None else 1
    except ValueError:
        return 1


SIZES = "Fine|Diminutive|Tiny|Small|Medium|Large|Huge|Gargantuan|Colossal"


def _undecorated(name: str) -> str:
    # shortcut: only `Masterwork`, `+N` and a size in parentheses come off; E4.8 owns the name-form rules.
    return re.sub(rf"\((?:{SIZES})\)|\+\d+|\bMasterwork\b", " ", name).strip()


def _pcg_lines(root: str, skip_build: bool, tally: Counter):
    for path in _pcg_files(root, skip_build):
        with open(path, encoding="utf-8", errors="replace") as fh:
            lines = [split_tags(line.strip()) for line in fh.read().lstrip("﻿").splitlines()
                     if line.strip() and not line.strip().startswith("#")]
        lines = [tags for tags in lines if tags]
        if not any(tags[0][0] in ("PCGVERSION", "CHARACTERNAME") for tags in lines):
            tally["files_refused"] += 1
            continue
        tally["files_read"] += 1
        mode = next((tags[0][1] for tags in lines if tags[0][0] == "GAMEMODE"), "")
        for tags in lines:
            if tags[0][0] == "EQUIPNAME":
                yield mode, tags


def _classify(tags, mode, folds, index):
    """(status, record or None, catalog key or None) for one EQUIPNAME line."""
    name = tags[0][1]
    fields = dict(tags[1:])
    if _quantity(fields.get("QUANTITY")) == 0:
        return NO_COPIES, None, None
    if mode == "Starfinder":
        return STARFINDER, None, None
    nested = dict(split_tags(fields.get("CUSTOMIZATION", "").strip()[1:-1])) if fields.get("CUSTOMIZATION", "").strip().startswith("[") else {}
    data = dict(part.split("=", 1) for part in nested.get("DATA", "").split("$") if "=" in part)
    candidates = [c for c in (nested.get("BASEITEM"), data.get("KEY"), name) if c]
    mode_dir = GAME_MODE_DIRS.get(mode, mode.lower())
    names = [n for n in (name, data.get("NAME")) if n]
    for candidate in candidates:
        if fold(candidate) in folds:
            key = folds[fold(candidate)]
            if not index.is_base(key, mode_dir):
                return MATCHED, None, key
            # Matched to a base: the line's own name may name the record made from it.
            made = [r for n in names + [_undecorated(n) for n in names] for r in index.by_name(n, mode_dir)
                    if r.copy_base is not None and fold(r.copy_base) == fold(key) and fold(r.key) != fold(key)]
            if made:
                inside = fold(made[0].key) in folds
                return (OURS_BY_BASE if inside else IN_PCGEN), made[0], folds.get(fold(made[0].key))
            return (BASE_ONLY if key.endswith("(Base)") else MATCHED), None, key
    forms = candidates + [_undecorated(c) for c in candidates]
    records = [r for form in forms if form for r in index.by_name(form, mode_dir)]
    for record in records:
        for form in (record.key, record.name):
            if fold(form) in folds:
                return IN_OUR_DATA, record, folds[fold(form)]
    # The catalog is Pathfinder's: another game mode's decorated item does not become our row by a name form.
    for form in forms if mode_dir == "pathfinder" else ():
        if form and fold(form) in folds:
            return IN_OUR_DATA, None, folds[fold(form)]
    if records:
        return IN_PCGEN, records[0], None
    if re.search(r"\(Natural\b", name):
        return NATURAL_ATTACK, None, None
    return NOT_IN_PCGEN, None, None


def match_list(catalog: list[CatalogRow], index: PcgenIndex, oracle_dir: str, sample_dir: str | None):
    folds = catalog_folds(catalog)
    tally = Counter()
    grouped: dict[tuple, Counter] = defaultdict(Counter)
    for population, root in (("oracle", oracle_dir), ("sample", sample_dir)):
        if not root:
            continue
        for mode, tags in _pcg_lines(root, population == "oracle", tally):
            tally["lines"] += 1
            tally[f"{population}_lines"] += 1
            status, record, key = _classify(tags, mode, folds, index)
            tally[status] += 1
            if status not in LISTED:
                continue
            # Only PCGen's own names leave a sample file.
            if record is not None:
                item = record.key
            elif key is not None:
                item = key
            elif population == "oracle":
                item = tags[0][1]
            else:
                item = OWN_ITEM if status == NOT_IN_PCGEN else f"({status})"
            book, lst = (record.book, f"{record.lst}:{record.line}") if record else ("", "")
            grouped[(status, item, key or "", book, lst)][population] += 1
    rows = [
        {"status": s, "item": i, "catalog_key": k, "pcgen_book": b, "pcgen_lst": l,
         "oracle_lines": c["oracle"], "sample_lines": c["sample"] if sample_dir else "not read"}
        for (s, i, k, b, l), c in sorted(grouped.items(), key=lambda kv: (LISTED.index(kv[0][0]), kv[0][1]))
    ]
    return rows, tally


# ---------------------------------------------------------------------------------------------


def _write(path: str, count_line: str, header: list[str], rows: list[dict]) -> None:
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(f"# count: {count_line}\n")
        fh.write("\t".join(header) + "\n")
        for row in rows:
            fh.write("\t".join(str(row[h]).replace("\t", " ") for h in header) + "\n")


def main(argv: list[str] | None = None, catalog: list[CatalogRow] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--repo", default=REPO_ROOT)
    ap.add_argument("--pcgen-data", default=os.environ.get("PCGEN_CORPUS_ROOT"))
    ap.add_argument("--oracle-dir", default=os.environ.get("PCGEN_REPO_DIR"))
    ap.add_argument("--sample-dir", default=os.environ.get("CODEX_SAMPLE_DIR") or None)
    ap.add_argument("--out-dir")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args(argv)
    for flag, path in (("--pcgen-data", args.pcgen_data), ("--oracle-dir", args.oracle_dir)):
        if not path or not os.path.isdir(path):
            print(f'FAIL: no {flag}; run eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"', file=sys.stderr)
            return 2
    catalog = read_catalog(args.repo) if catalog is None else catalog
    index = PcgenIndex(args.pcgen_data)
    names, a = name_list(catalog, index)
    unmatched, b = match_list(catalog, index, args.oracle_dir, args.sample_dir)
    kinds = " ".join(f"{k}={a[k]}" for k in ("copy-base-name", "outputname-placeholder", "key-as-name", "case-only", "other"))
    count_a = (f"{len(names)} rows of {a['served']} catalog rows served ({kinds}); not judged: "
               f"pi-neutral={a['pi-neutral']} no-PCGen-record={a['no PCGen record']}; right={a['right']}")
    unmatched_lines = sum(b[s] for s in UNMATCHED)
    statuses = " ".join(f"{s}={b[s]}" for s in UNMATCHED)
    count_b = (f"{unmatched_lines} lines not matched of {b['lines']} EQUIPNAME lines "
               f"(oracle {b['oracle_lines']}, sample {b['sample_lines'] if args.sample_dir else 'not read'}; "
               f"files read {b['files_read']}, refused {b['files_refused']}) in {len(unmatched)} rows: {statuses}; "
               f"{MATCHED}={b[MATCHED]} {OURS_BY_BASE}={b[OURS_BY_BASE]} {BASE_ONLY}={b[BASE_ONLY]} {NO_COPIES}={b[NO_COPIES]} {STARFINDER}={b[STARFINDER]}")
    if args.out_dir:
        os.makedirs(args.out_dir, exist_ok=True)
        _write(os.path.join(args.out_dir, "equipment-names.tsv"), count_a, NAMES_HEADER, names)
        _write(os.path.join(args.out_dir, "equipment-unmatched.tsv"), count_b, UNMATCHED_HEADER, unmatched)
    print(f"list (a): {count_a}")
    print(f"list (b): {count_b}")
    if args.check and (names or b[IN_OUR_DATA]):
        print(f"FAIL: list (a) has {len(names)} rows; list (b) has {b[IN_OUR_DATA]} `{IN_OUR_DATA}` lines", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
