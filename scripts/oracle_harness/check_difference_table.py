#!/usr/bin/env python3
"""Checks a difference table against the two committed difference lists of the PCGen comparison.

    check_difference_table.py TABLE --lists DIR --mechanisms TSV --board MD [--counts]

TABLE         `character, value, pcgen, codex, mechanism, list` under a header line; `list` is `sheet` or `import`.
--lists       the folder holding `differences-sheet.tsv`, `differences-import.tsv` and `difference-count.txt`.
--mechanisms  `mechanism, card, cause` under a header line: the card that clears each mechanism.
--board       the kanban file; a card id is the first cell of one of its table rows.

Exit 0 when the table holds exactly the rows of the two lists (the number in `difference-count.txt`), every row
names a mechanism, and every mechanism names a card that is a board row; else 1 with one line per fault.
`--counts` also prints the rows per mechanism, largest first.
"""

import argparse
import collections
import os
import sys


def rows(path):
    with open(path, encoding="utf-8") as handle:
        return [line.split("\t") for line in handle.read().split("\n")[1:] if line.strip()]


def faults(table, lists, mechanisms, board):
    out = []
    table_rows = rows(table)
    listed = collections.Counter()
    for which in ("sheet", "import"):
        listed.update((which, *row) for row in rows(os.path.join(lists, f"differences-{which}.tsv")))
    held = collections.Counter((row[5], *row[:4]) if len(row) == 6 else ("?", *row) for row in table_rows)
    for row in sorted((listed - held).elements()):
        out.append("the table lacks a listed difference (" + row[0] + "): " + "\t".join(row[1:]))
    for row in sorted((held - listed).elements()):
        out.append("a table row no list holds (" + row[0] + "): " + "\t".join(row[1:]))
    with open(os.path.join(lists, "difference-count.txt"), encoding="utf-8") as handle:
        count = int(handle.read().strip())
    if len(table_rows) != count:
        out.append(f"the table holds {len(table_rows)} rows; difference-count.txt says {count}")
    cards = {row[0]: row[1] for row in rows(mechanisms) if len(row) >= 2}
    with open(board, encoding="utf-8") as handle:
        on_board = {line.split("|")[1].strip() for line in handle if line.startswith("|") and line.count("|") >= 2}
    used = collections.Counter(row[4] if len(row) == 6 else "" for row in table_rows)
    for row in table_rows:
        if len(row) != 6 or not row[4].strip():
            out.append("a row with no mechanism: " + "\t".join(row))
    for mechanism in sorted(m for m in used if m.strip()):
        card = cards.get(mechanism, "").strip()
        if not card:
            out.append(f"mechanism `{mechanism}` names no card ({used[mechanism]} rows)")
        elif card not in on_board:
            out.append(f"mechanism `{mechanism}`: its card {card} is not a row of the board")
    for mechanism in sorted(set(cards) - set(used)):
        out.append(f"mechanism `{mechanism}` covers no row of the table (delete it)")
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("table")
    for name in ("lists", "mechanisms", "board"):
        ap.add_argument(f"--{name}", required=True)
    ap.add_argument("--counts", action="store_true")
    args = ap.parse_args()
    found = faults(args.table, args.lists, args.mechanisms, args.board)
    for fault in found:
        print(fault)
    table_rows = rows(args.table)
    cards = {row[0]: row[1] for row in rows(args.mechanisms) if len(row) >= 2}
    used = collections.Counter(row[4] for row in table_rows if len(row) == 6)
    if args.counts:
        for mechanism, n in sorted(used.items(), key=lambda kv: (-kv[1], kv[0])):
            print(f"{n}\t{mechanism}\t{cards.get(mechanism, '')}")
    print(f"{len(table_rows)} rows, {len(used)} mechanisms, {len({cards.get(m) for m in used})} cards: {'FAIL' if found else 'OK'}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
