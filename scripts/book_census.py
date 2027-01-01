#!/usr/bin/env python3
"""Book census: every PCGen Pathfinder book against the records we hold.

One TSV row per PCGen book folder (the unit `census_independent.discover_book_dirs`
already uses: an immediate child of a `paizo/<line>` folder or of a third-party
publisher folder that holds a `.pcc`). Unlike `census_independent.py`, nothing is
excluded: player companions, adventure paths and cards get a row too, mapped to
`none` when we hold no folder for them.

Mapping is by table, never by name: `supersession_register_gate.FileFinder.BOOK_DIRS`
(our folder -> PCGen folder).

Per kind (equipment, feat, spell, class, race, class_feature):
  pcgen_<kind>  PCGen units, by `census_independent.count_objects` rules (.MOD and
                .FORGET rows are not units), except `class`, which counts distinct
                `CLASS:` names (count_objects counts level rows for that kind).
                `race` in a bestiary-type book is a monster and is not counted.
  held_<kind>   record files under data/corpus/<mapped>/<kind>/ (recursive *.json;
                equipment leaves out its `equipmods/` subfolder, a separate kind).
`pcgen_mod_rows` counts the book's .MOD rows (edits to objects of other books).
The last column, `needed_by_test_set`, is carried forward from the committed file
untouched (`-` until a test character names the book).

    python3 scripts/book_census.py --output <tsv>            # write the TSV
    python3 scripts/book_census.py --check [--output <tsv>]  # check

`--check` fails when the .pcc accounting does not close (books + extra .pcc inside
books + .pcc outside any book != every .pcc), or when a folder of ours does not map
to exactly one row; given `--output`, also when that TSV differs from a fresh run
(last column aside).
"""

from __future__ import annotations

import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import census_independent as CI  # noqa: E402
from supersession_register_gate import FileFinder  # noqa: E402

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KINDS = ("equipment", "feat", "spell", "class", "race", "class_feature")
HEADER = (
    ["publisher", "line", "folder", "mapped", "pcc_files", "pcgen_mod_rows"]
    + [f"pcgen_{k}" for k in KINDS]
    + [f"held_{k}" for k in KINDS]
    + ["needed_by_test_set"]
)


def _pcc_files(d: str) -> list[str]:
    out = []
    for dirpath, _dirs, files in os.walk(d):
        out += [os.path.join(dirpath, f) for f in files if f.lower().endswith(".pcc")]
    return out


def _distinct_classes(book_dir: str, book_id: str) -> int:
    names = set()
    for dirpath, _dirs, files in os.walk(book_dir):
        for fn in files:
            if not fn.lower().endswith(".lst"):
                continue
            if CI._classify_kind_by_filename(fn, book_id) != ("kind", "class"):
                continue
            with open(os.path.join(dirpath, fn), encoding="utf-8", errors="replace") as fh:
                for line in fh:
                    first = line.split("\t", 1)[0].strip()
                    if not first.upper().startswith("CLASS:"):
                        continue
                    name = first.split(":", 1)[1]
                    if name.upper().endswith((".MOD", ".FORGET")):
                        continue
                    names.add(name)
    return len(names)


def _held(data_root: str, mapped: str, kind: str) -> int:
    d = os.path.join(data_root, "corpus", mapped, kind)
    n = 0
    for dirpath, dirs, files in os.walk(d):
        if kind == "equipment":
            dirs[:] = [x for x in dirs if x != "equipmods"]
        n += sum(1 for f in files if f.endswith(".json"))
    return n


def build(pcgen_root: str, data_root: str, book_dirs: dict[str, str]):
    """Returns (rows, accounting). Rows exclude the carried last column."""
    pf_root = os.path.join(pcgen_root, "pathfinder")
    by_path = {}
    for ours, theirs in book_dirs.items():
        by_path.setdefault(os.path.relpath(theirs, "pathfinder"), []).append(ours)
    rows = []
    in_books = 0
    for bd in CI.discover_book_dirs(pcgen_root):
        book_dir = os.path.join(pf_root, bd.rel_path)
        counts = CI.count_objects(pf_root, [bd])
        units = counts["counts_by_book_kind"].get(bd.book_id, {})
        unenum = counts["kind_unenumerable_by_book"].get(bd.book_id, {})
        pcgen = {
            "equipment": units.get("equipment", 0),
            "feat": units.get("feat", 0),
            "spell": units.get("spell", 0),
            "class": _distinct_classes(book_dir, bd.book_id),
            "race": units.get("race", 0),
            "class_feature": unenum.get("class_feature", 0),
        }
        mapped = by_path.get(bd.rel_path, [])
        if len(mapped) > 1:
            raise SystemExit(f"mapping table names {bd.rel_path} twice: {mapped}")
        mapped = mapped[0] if mapped else "none"
        held = {k: (_held(data_root, mapped, k) if mapped != "none" else 0) for k in KINDS}
        pcc = len(_pcc_files(book_dir))
        in_books += pcc
        publisher, _, line = bd.category.partition("/")
        rows.append(
            [publisher, line or "-", bd.book_id, mapped, str(pcc), str(counts["mod_continuation"])]
            + [str(pcgen[k]) for k in KINDS]
            + [str(held[k]) for k in KINDS]
        )
    total = len(_pcc_files(pf_root))
    accounting = {
        "pcc_total": total,
        "rows": len(rows),
        "extra_pcc_inside_books": in_books - len(rows),
        "pcc_outside_books": total - in_books,
    }
    return rows, accounting


def _read(path: str) -> list[list[str]]:
    if not os.path.isfile(path):
        return []
    with open(path, encoding="utf-8") as fh:
        return [ln.rstrip("\n").split("\t") for ln in fh][1:]


def write(path: str, rows) -> None:
    carried = {tuple(r[:4]): r[-1] for r in _read(path) if len(r) == len(HEADER)}
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("\t".join(HEADER) + "\n")
        for r in rows:
            fh.write("\t".join(r + [carried.get(tuple(r[:4]), "-")]) + "\n")


def check(path: str, rows, accounting, data_root: str, book_dirs: dict[str, str]) -> list[str]:
    errors = []
    if path and [r[:-1] for r in _read(path)] != rows:
        errors.append(f"{path} is stale or missing: rerun scripts/book_census.py --output {path}")
    a = accounting
    if a["rows"] + a["extra_pcc_inside_books"] + a["pcc_outside_books"] != a["pcc_total"]:
        errors.append(f".pcc accounting does not close: {a}")
    sheet_root = os.path.join(data_root, "sheet_rules")
    ours = sorted(
        d for d in os.listdir(sheet_root)
        if not d.startswith("_") and os.path.isdir(os.path.join(sheet_root, d))
    ) if os.path.isdir(sheet_root) else []
    mapped_counts = {}
    for r in rows:
        mapped_counts[r[3]] = mapped_counts.get(r[3], 0) + 1
    for d in ours:
        if d not in book_dirs:
            errors.append(f"our folder {d} has no entry in the mapping table")
        elif mapped_counts.get(d, 0) != 1:
            errors.append(f"our folder {d} maps to {mapped_counts.get(d, 0)} rows, not 1")
    for key in sorted(book_dirs):
        if mapped_counts.get(key, 0) != 1:
            errors.append(f"mapping-table entry {key} -> {book_dirs[key]} matches {mapped_counts.get(key, 0)} rows")
    print(
        f"rows={a['rows']} pcc_total={a['pcc_total']} difference={a['pcc_total'] - a['rows']} "
        f"(extra .pcc inside book folders={a['extra_pcc_inside_books']}, "
        f".pcc outside any book folder={a['pcc_outside_books']}) "
        f"our_folders={len(ours)} mapped_rows={sum(1 for r in rows if r[3] != 'none')}"
    )
    return errors


def main(argv=None) -> int:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--pcgen-root", default=os.environ.get("PCGEN_CORPUS_ROOT"))
    p.add_argument("--data-root", default=os.path.join(REPO_ROOT, "data"))
    p.add_argument("--output", help="the TSV to write (required without --check)")
    p.add_argument("--check", action="store_true")
    args = p.parse_args(argv)
    if not args.pcgen_root or not os.path.isdir(os.path.join(args.pcgen_root, "pathfinder")):
        print("PCGEN_CORPUS_ROOT is unset or has no pathfinder/ folder; "
              'run: eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"', file=sys.stderr)
        return 2
    book_dirs = FileFinder.BOOK_DIRS
    rows, accounting = build(args.pcgen_root, args.data_root, book_dirs)
    if not args.check:
        if not args.output:
            p.error("--output is required without --check")
        write(args.output, rows)
        print(f"wrote {len(rows)} rows to {args.output}")
        return 0
    errors = check(args.output, rows, accounting, args.data_root, book_dirs)
    for e in errors:
        print(f"FAIL: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
