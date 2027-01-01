#!/usr/bin/env python3
"""Rename equipment records in place from a name map: the rules tables and the corpus.

The map is a TSV with a header line: `table  key  old_name  new_name  kind`.
  table  a rules table id (`crb/equipment_data/arms_armor/ARMS_ARMOR_TABLE`: the row of
         `data/rules_tables/<table>.json`), or `corpus/<book>` (the record under
         `data/corpus/<book>/equipment/`)
A map row addresses exactly one record by table, key and old name: keys repeat (an equipmod key is
held twice in its table), the pair does not. A map row that matches 0 or 2 or more records is
refused and nothing is written. A row that already holds the new name (and no record the old) is
done and is skipped, so `apply` can run again.

A corpus record named `<base> (Base)` is cut from that base, and the converter reads its base item
from that name when it has no `BASEITEM` token. Before such a record is renamed it is given
`BASEITEM:<base> (Base)` in `data.raw_tokens`, so the base link survives the rename; a record whose
`BASEITEM` names another base is refused.

    rename_equipment_records.py make-map --names <equipment-names.tsv> --out <map.tsv>
        # list (a) of `equipment_name_census.py` -> the map: PCGen's name, a leading `|` dropped;
        # a corpus row for each list (a) row whose corpus record holds the same wrong name
    rename_equipment_records.py apply --map <map.tsv>   # write; prints the counts
    rename_equipment_records.py check --map <map.tsv>   # exit 1 while a mapped record holds its old name

Run from the repo root (or pass `--repo`). Then `cargo run --bin rules_tables_package -- --write` and
`cargo run --bin gen_settled_corpus`.
"""

from __future__ import annotations

import argparse
import glob
import json
import os
import sys

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HEADER = ["table", "key", "old_name", "new_name", "kind"]
CORPUS = "corpus/"


class Refused(Exception):
    pass


def read_map(path: str) -> list[dict]:
    with open(path, encoding="utf-8") as fh:
        lines = [line.rstrip("\n") for line in fh if line.strip() and not line.startswith("#")]
    if lines[0].split("\t") != HEADER:
        raise Refused(f"{path}: header is not {HEADER}")
    return [dict(zip(HEADER, line.split("\t"))) for line in lines[1:]]


def _load(path: str) -> tuple[dict, str]:
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    doc = json.loads(text)
    # The file as read must be the file this script writes, else a write would change more than a name.
    return doc, text if _dump(json.loads(text), text) == text else ""


def _dump(doc: dict, like: str) -> str:
    return json.dumps(doc, indent=2, ensure_ascii=False) + ("\n" if like.endswith("\n") else "")


class Files:
    """Every file a map reaches, read once, written once."""

    def __init__(self, repo: str):
        self.repo = repo
        self.docs: dict[str, tuple[dict, str]] = {}
        self._corpus: dict[str, list[str]] = {}

    def doc(self, path: str) -> dict:
        if path not in self.docs:
            self.docs[path] = _load(path)
        return self.docs[path][0]

    def corpus_files(self, book: str) -> list[str]:
        if book not in self._corpus:
            root = os.path.join(self.repo, "data/corpus", book, "equipment")
            self._corpus[book] = sorted(glob.glob(os.path.join(root, "**", "*.json"), recursive=True))
        return self._corpus[book]

    def records(self, table: str) -> list[tuple[str, dict]]:
        """(file, record) for each record `table` names; a record is a dict holding `key` and `name`."""
        if table.startswith(CORPUS):
            out = []
            for path in self.corpus_files(table[len(CORPUS):]):
                data = self.doc(path).get("data")
                if isinstance(data, dict):
                    out.append((path, data))
            return out
        path = os.path.join(self.repo, "data/rules_tables", table + ".json")
        if not os.path.isfile(path):
            raise Refused(f"no table {table}")
        return [(path, row) for row in self.doc(path)["rows"] if isinstance(row, dict)]

    def write(self, paths: set[str]) -> None:
        odd = sorted(p for p in paths if not self.docs[p][1])
        if odd:
            raise Refused("not written as this script writes JSON, nothing written: " + ", ".join(odd))
        for path in sorted(paths):
            doc, text = self.docs[path]
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(_dump(doc, text))


def _carry_base(record: dict, old: str) -> bool:
    """Give a `<base> (Base)`-named corpus record its `BASEITEM` token; True when one was added."""
    if not old.endswith(" (Base)") or old == record.get("key"):
        return False
    tokens = record.setdefault("raw_tokens", [])
    held = [t.get("value") for t in tokens if isinstance(t, dict) and t.get("key") == "BASEITEM"]
    if held and held != [old]:
        raise Refused(f"{record.get('key')}: BASEITEM {held} is not its name {old!r}")
    if held:
        return False
    tokens.append({"key": "BASEITEM", "value": old})
    return True


def apply(rows: list[dict], repo: str, write: bool) -> dict:
    files = Files(repo)
    plan, done, problems = [], 0, []
    for row in rows:
        records = files.records(row["table"])
        old = [(p, r) for p, r in records if r.get("key") == row["key"] and r.get("name") == row["old_name"]]
        new = [(p, r) for p, r in records if r.get("key") == row["key"] and r.get("name") == row["new_name"]]
        if len(old) == 1:
            plan.append((row, *old[0]))
        elif not old and new:
            done += 1
        else:
            problems.append(f"{row['table']}\t{row['key']}\t{row['old_name']}: {len(old)} records hold the old name, {len(new)} the new")
    if problems:
        raise Refused("refused, nothing written:\n  " + "\n  ".join(problems))
    touched, bases = set(), 0
    for row, path, record in plan:
        if row["table"].startswith(CORPUS):
            bases += _carry_base(record, row["old_name"])
        record["name"] = row["new_name"]
        touched.add(path)
    if write:
        files.write(touched)
    return {"renamed": len(plan), "already": done, "base_items_carried": bases, "files": len(touched)}


def make_map(names_tsv: str, repo: str) -> list[dict]:
    with open(names_tsv, encoding="utf-8") as fh:
        lines = [line.rstrip("\n").split("\t") for line in fh if not line.startswith("#")]
    header, body = lines[0], lines[1:]
    census = [dict(zip(header, line)) for line in body]
    by_pair: dict[tuple, list[str]] = {}
    for path in sorted(glob.glob(os.path.join(repo, "data/corpus/*/equipment/**/*.json"), recursive=True)):
        with open(path, encoding="utf-8") as fh:
            data = json.load(fh).get("data")
        if isinstance(data, dict):
            by_pair.setdefault((data.get("key"), data.get("name")), []).append(os.path.relpath(path, repo).split(os.sep)[2])
    rows = []
    for c in census:
        # shortcut: a key two PCGen records hold (an item and its equipmod) takes the first name in
        # the census's sorted list; both are PCGen names of the key, so the census accepts either.
        new = c["pcgen_name"].split(" | ")[0]
        new = new[1:] if new.startswith("|") else new
        rows.append({"table": c["codex_table"], "key": c["key"], "old_name": c["catalog_name"], "new_name": new, "kind": c["kind"]})
        books = by_pair.get((c["key"], c["catalog_name"]), [])
        if len(books) > 1:
            raise Refused(f"{c['key']} {c['catalog_name']!r}: {len(books)} corpus records")
        if books:
            rows.append({"table": CORPUS + books[0], "key": c["key"], "old_name": c["catalog_name"], "new_name": new, "kind": c["kind"]})
    return rows


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("mode", choices=["make-map", "apply", "check"])
    ap.add_argument("--map")
    ap.add_argument("--names")
    ap.add_argument("--out")
    ap.add_argument("--repo", default=REPO_ROOT)
    args = ap.parse_args(argv)
    try:
        if args.mode == "make-map":
            rows = make_map(args.names, args.repo)
            with open(args.out, "w", encoding="utf-8") as fh:
                fh.write("\t".join(HEADER) + "\n")
                for row in rows:
                    fh.write("\t".join(row[h] for h in HEADER) + "\n")
            print(f"map rows: {len(rows)} ({sum(r['table'].startswith(CORPUS) for r in rows)} corpus)")
            return 0
        rows = read_map(args.map)
        counts = apply(rows, args.repo, write=args.mode == "apply")
    except Refused as err:
        print(f"FAIL: {err}", file=sys.stderr)
        return 1
    print(f"map rows {len(rows)}: " + " ".join(f"{k}={v}" for k, v in counts.items()))
    if args.mode == "check" and counts["renamed"]:
        print(f"FAIL: {counts['renamed']} records still hold their old name", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
