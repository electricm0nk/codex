#!/usr/bin/env python3
"""Writes the `ruled` ledger rows of the mechanisms the operator ruled on (the operator's rulings).

Joins `ruled_rows.tsv` (mechanism, status, decision) to the difference table
(`character, value, pcgen, codex, mechanism, list`) and writes one ledger row per table row of a mechanism
whose status is `ruled`: a `sheet` row to `explained_desktop.tsv`, an `import` row to `explained.tsv`
(`build, field, pcgen, codex, why, decision`). A mechanism whose status is `fix` gets no row: where PCGen
is right, Codex changes and the difference goes away. Run it after the values settle (the table is made
again); it writes only rows it can name, keeps every ledger row the table does not measure again, and replaces
the rest by what the table now says.

    ruled_rows.py [--table PATH] [--rulings PATH] [--out-dir DIR] [--stale GATE_LOG] [--check]

A ledger row goes when its ruling was withdrawn (its mechanism now has status `fix` and keeps the withdrawn
decision text) or when the comparison gate named it stale: `--stale` reads the gate's output and takes every
`stale ruled row (covers no difference): Explained { build, field, pcgen, codex }` line.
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
    """mechanism -> [(decision, fields, codex, builds)], for the rows marked `ruled`; anything else is refused.

    `fields` is an optional column: a regex a row's field must match in full, so a ruling covers
    one part of a mechanism (empty: every row of it). A mechanism may have several rulings, one per
    part; a row takes the first whose fields it matches. `codex` is an optional column: the value Codex
    reads now, for a row whose value moved after the table was made (empty: the table's)."""
    out = {}
    for row in rulings:
        if row["status"] not in ("ruled", "fix"):
            raise SystemExit(f"{row['mechanism']}: status must be ruled or fix, not {row['status']!r}")
        if row["status"] == "ruled":
            if "§" not in row["decision"]:
                raise SystemExit(f"{row['mechanism']}: a ruled row names the section of the ruling (a §)")
            if "answer 1" in row["decision"] and "(" not in row["decision"]:
                raise SystemExit(f"{row['mechanism']}: an answer-1 ruling cites the rule text (book and rule) in brackets")
            out.setdefault(row["mechanism"], []).append((row["decision"], re.compile(row.get("fields") or ".*"), row.get("codex") or None, re.compile(row.get("builds") or ".*")))
    return out


def withdrawn_decisions(rulings):
    """The decision texts of `fix` rows that no `ruled` row still carries: rows citing them are void."""
    ruled = {r["decision"] for r in rulings if r["status"] == "ruled"}
    return {r["decision"] for r in rulings if r["status"] == "fix"} - ruled


STALE_LINE = re.compile(r'stale ruled row \(covers no difference\): Explained \{ build: "([^"]*)", field: "([^"]*)", pcgen: "([^"]*)", codex: "([^"]*)" \}')


def ledger_rows(table, decisions):
    """list name -> the sorted ledger rows (as cells) for the ruled mechanisms."""
    rows = {name: set() for name in LEDGERS}
    for t in table:
        ruling = next((r for r in decisions.get(t["mechanism"], []) if r[1].fullmatch(t["value"]) and r[3].fullmatch(t["character"])), None)
        if ruling is not None:
            decision, _, codex, _ = ruling
            if t["list"] not in rows:
                raise SystemExit(f"{t['character']} {t['value']}: unknown list {t['list']!r}")
            rows[t["list"]].add((t["character"], t["value"], t["pcgen"], codex or t["codex"], "ruled", decision))
    return {name: sorted(cells) for name, cells in rows.items()}


def merged(path, made, in_table, void=lambda cells: False):
    """The ledger at `path`: every row it holds stays, except one the current table measures again.

    A ruled row leaves the table once it is a ledger row, so a row is dropped only when the table holds
    its (build, field) again: `made` then carries the fresh row if it is still ruled, and none if not.
    `void(cells)` also drops a row (a withdrawn ruling, or one the gate called stale). Returns the text and
    the rows it holds."""
    kept = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines()[1:]:
            cells = line.split("\t")
            if line.strip() and not line.startswith("#") and (len(cells) != 6 or tuple(cells[:2]) not in in_table) and not void(cells):
                kept[tuple(cells[:2])] = tuple(cells)
    kept.update({c[:2]: c for c in made})
    body = sorted(kept.values())
    return "\n".join("\t".join(c) for c in [tuple(HEADER)] + body) + "\n", len(body)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--table", default=str(TABLE))
    ap.add_argument("--rulings", default=str(HERE / "ruled_rows.tsv"))
    ap.add_argument("--out-dir", default=str(HERE))
    ap.add_argument("--stale", help="the comparison gate's output; its stale ruled rows are dropped")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args(argv)
    rulings = read_tsv(args.rulings)
    decisions = ruled_mechanisms(rulings)
    withdrawn = withdrawn_decisions(rulings)
    stale_rows = set(STALE_LINE.findall(pathlib.Path(args.stale).read_text(encoding="utf-8"))) if args.stale else set()
    void = lambda cells: cells[5] in withdrawn or (cells[0], cells[1], cells[2], cells[3]) in stale_rows
    table = read_tsv(args.table)
    made = ledger_rows(table, decisions)
    in_table = {name: {(t["character"], t["value"]) for t in table if t["list"] == name} for name in LEDGERS}
    stale = []
    for name, filename in LEDGERS.items():
        path = pathlib.Path(args.out_dir) / filename
        text, held = merged(path, made[name], in_table[name], lambda cells: len(cells) == 6 and void(cells))
        if args.check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                stale.append(filename)
        else:
            path.write_text(text, encoding="utf-8")
        print(f"{filename}: {held} ruled rows")
    if stale:
        print("stale: " + ", ".join(stale), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
