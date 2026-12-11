#!/usr/bin/env python3
"""Writes the `ruled` ledger rows of the mechanisms the operator ruled on (decisions.md §2, §7.11 Q1).

Joins `ruled_rows.tsv` (mechanism, status, decision) to the difference table
(`character, value, pcgen, codex, mechanism, list`) and writes one ledger row per table row of a mechanism
whose status is `ruled`: a `sheet` row to `explained_desktop.tsv`, an `import` row to `explained.tsv`
(`build, field, pcgen, codex, why, decision`). A mechanism whose status is `fix` gets no row: where PCGen
is right, Codex changes and the difference goes away. Run it after the values settle (the table is made
again); it writes only rows it can name, keeps every ledger row the table does not measure again, and replaces
the rest by what the table now says.

    ruled_rows.py [--table PATH] [--rulings PATH] [--out-dir DIR] [--check]

`--check` writes nothing and exits 1 when a ledger differs from what a write would make.
"""
import argparse
import csv
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
# The table sits in the import bundle's epic_0 folder; found by its shape, not named by a bundle number.
STC_ROOT = HERE.parents[2] / "docs" / "stc"
TABLE = next(iter(sorted(STC_ROOT.glob("stc-*-pcgen-import/artifacts/epic_0/difference-table.tsv"))), HERE / "difference-table.tsv")
LEDGERS = {"sheet": "explained_desktop.tsv", "import": "explained.tsv"}
HEADER = ["build", "field", "pcgen", "codex", "why", "decision"]


def read_tsv(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def ruled_mechanisms(rulings):
    """mechanism -> (decision, fields), for the rows marked `ruled`; anything else is refused.

    `fields` is an optional column: a regex a row's field must match in full, so a ruling covers
    one part of a mechanism (empty: every row of it)."""
    out = {}
    for row in rulings:
        if row["status"] not in ("ruled", "fix"):
            raise SystemExit(f"{row['mechanism']}: status must be ruled or fix, not {row['status']!r}")
        if row["status"] == "ruled":
            if "§" not in row["decision"]:
                raise SystemExit(f"{row['mechanism']}: a ruled row names the section of the ruling (a §)")
            if "answer 1" in row["decision"] and "(" not in row["decision"]:
                raise SystemExit(f"{row['mechanism']}: an answer-1 ruling cites the rule text (book and rule) in brackets")
            out[row["mechanism"]] = (row["decision"], re.compile(row.get("fields") or ".*"))
    return out


def ledger_rows(table, decisions):
    """list name -> the sorted ledger rows (as cells) for the ruled mechanisms."""
    rows = {name: set() for name in LEDGERS}
    for t in table:
        if t["mechanism"] in decisions and decisions[t["mechanism"]][1].fullmatch(t["value"]):
            if t["list"] not in rows:
                raise SystemExit(f"{t['character']} {t['value']}: unknown list {t['list']!r}")
            rows[t["list"]].add((t["character"], t["value"], t["pcgen"], t["codex"], "ruled", decisions[t["mechanism"]][0]))
    return {name: sorted(cells) for name, cells in rows.items()}


def merged(path, made, in_table):
    """The ledger at `path`: every row it holds stays, except one the current table measures again.

    A ruled row leaves the table once it is a ledger row, so a row is dropped only when the table holds
    its (build, field) again: `made` then carries the fresh row if it is still ruled, and none if not."""
    kept = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines()[1:]:
            cells = line.split("\t")
            if line.strip() and not line.startswith("#") and (len(cells) != 6 or tuple(cells[:2]) not in in_table):
                kept[tuple(cells[:2])] = tuple(cells)
    kept.update({c[:2]: c for c in made})
    body = sorted(kept.values())
    return "\n".join("\t".join(c) for c in [tuple(HEADER)] + body) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--table", default=str(TABLE))
    ap.add_argument("--rulings", default=str(HERE / "ruled_rows.tsv"))
    ap.add_argument("--out-dir", default=str(HERE))
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args(argv)
    decisions = ruled_mechanisms(read_tsv(args.rulings))
    table = read_tsv(args.table)
    made = ledger_rows(table, decisions)
    in_table = {name: {(t["character"], t["value"]) for t in table if t["list"] == name} for name in LEDGERS}
    stale = []
    for name, filename in LEDGERS.items():
        path = pathlib.Path(args.out_dir) / filename
        text = merged(path, made[name], in_table[name])
        if args.check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                stale.append(filename)
        else:
            path.write_text(text, encoding="utf-8")
        print(f"{filename}: {len(made[name])} ruled rows")
    if stale:
        print("stale: " + ", ".join(stale), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
