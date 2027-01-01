#!/usr/bin/env python3
"""Run every open book of a game system into a scratch folder outside the repo tree, and print each book's state
and counts and the totals. Nothing is written into the repo; nothing is committed.

  system_lane_trial.py <system> [--out <scratch folder>] [--keep]

An open book: a `.pcc` that owns files (`system_lane.pcc_type` book), is open content (`system_lane.is_open`) and
is of the system's game mode (`system_lane.in_game_mode`), the books of `system_lane_status.py <system> --todo`
before any is done. Each is run as `book_lane.py run` runs it (`book_lane.run_system`), into
`<scratch>/data/pcgen-systems/<system>/corpus/<id>/` (`system_lane.book_rel`), then checked (`book_lane.check_state`). A refused run is red. One line per book:

  <id> TAB <state> TAB pcgen <n> TAB held <n> TAB not written <n> TAB todo <n> TAB records <n> [TAB <first error>]

then `totals: books <n>; green <n>; yellow <n>; red <n>; pcgen <n>; held <n>; not written <n>; todo <n>;
records <n>`. `book_lane_data` must be on PATH (or `BOOK_LANE_DATA`), as for `run`. Without `--out` the scratch
folder is a new temp folder, removed at the end unless `--keep`.

Exit: 0 no book red; 1 a book is red; 2 usage or no oracle.
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import tempfile

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)
import book_inventory_producer as INV  # noqa: E402
import book_lane as L  # noqa: E402
import system_lane as S  # noqa: E402

REPO = os.path.dirname(SCRIPTS)


def scratch_root(path: str) -> str:
    real = os.path.realpath(path)
    if real == os.path.realpath(REPO) or real.startswith(os.path.realpath(REPO) + os.sep):
        raise SystemExit(f"--out {path}: inside the repo tree; the trial writes only outside it")
    os.makedirs(real, exist_ok=True)
    return real


def open_books(corpus: str, system: str) -> list[str]:
    return [p for p in S.system_pccs(corpus, system) if S.pcc_type(corpus, p) == "book" and S.is_open(corpus, p)
            and S.in_game_mode(corpus, p)]


def trial(corpus: str, system: str, out: str, sha: str) -> list[dict]:
    rows = []
    for pcc in open_books(corpus, system):
        bid = S.book_id(corpus, pcc)
        row = {"id": bid, "pcc": pcc, "state": "red", "pcgen": 0, "held": 0, "not_written": 0, "todo": 0,
               "records": 0, "error": ""}
        try:
            m = L.run_system(out, bid, pcc, corpus, sha)
            row.update(pcgen=sum(k["pcgen"] for k in m["kinds"].values()),
                       held=sum(k["held"] for k in m["kinds"].values()), todo=len(m["todo"]),
                       records=m["license"]["records_processed"])
            row["not_written"] = row["pcgen"] - row["held"]
            state, errs = L.check_state(out, bid)
            row["state"], row["error"] = state, (errs[0] if errs else "")
        except (L.Refused, INV.Refused, OSError, ValueError, KeyError) as e:
            row["error"] = f"refused: {e}"
        rows.append(row)
        line = (f"{bid}\t{row['state']}\tpcgen {row['pcgen']}\theld {row['held']}\tnot written {row['not_written']}"
                f"\ttodo {row['todo']}\trecords {row['records']}")
        print(line + (f"\t{row['error']}" if row["error"] else ""), flush=True)
    t = {k: sum(r[k] for r in rows) for k in ("pcgen", "held", "not_written", "todo", "records")}
    states = {s: sum(r["state"] == s for r in rows) for s in ("green", "yellow", "red")}
    print(f"totals: books {len(rows)}; green {states['green']}; yellow {states['yellow']}; red {states['red']}; "
          f"pcgen {t['pcgen']}; held {t['held']}; not written {t['not_written']}; todo {t['todo']}; "
          f"records {t['records']}")
    return rows


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("system")
    ap.add_argument("--out")
    ap.add_argument("--keep", action="store_true")
    a = ap.parse_args(argv)
    corpus = os.environ.get("PCGEN_CORPUS_ROOT")
    if not corpus or not os.path.isdir(os.path.join(corpus, a.system)) or a.system not in S.SYSTEMS:
        print(f"NO ORACLE or unknown system: PCGEN_CORPUS_ROOT has no {a.system}/ or it is not in system_lane.SYSTEMS",
              file=sys.stderr)
        return 2
    try:
        sha = INV.pinned_sha(REPO, os.environ.get("PCGEN_REPO_DIR") or os.path.dirname(corpus))
    except INV.Refused as e:
        print(f"REFUSED {e}", file=sys.stderr)
        return 2
    made = a.out is None
    out = scratch_root(a.out or tempfile.mkdtemp(prefix=f"system_lane_trial_{a.system}_"))
    try:
        rows = trial(corpus, a.system, out, sha)
    finally:
        if made and not a.keep:
            shutil.rmtree(out, ignore_errors=True)
        else:
            print(f"scratch folder: {out}", file=sys.stderr)
    return 1 if any(r["state"] == "red" for r in rows) else 0


if __name__ == "__main__":
    sys.exit(main())
