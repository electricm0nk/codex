#!/usr/bin/env python3
"""E0.P: measured card cost from this run's commits, and the projected length of runs A to D.

Reads the board (kanban.md beside this package) and `git log`; prints the per-card table, the card cost
by cargo class, and one projection per run. Unit costs not derivable from git are passed in as constants
below, each with the command that measured it (run-plan.md quotes them).

    python3 -I docs/stc/stc-45-abilities-feedback/artifacts/epic_0/e0.p/project_runs.py [--self-test]
"""
import statistics
import subprocess
import sys
from datetime import datetime
from pathlib import Path

PKG = Path(__file__).resolve().parents[3]
REPO = PKG.parents[2]
RUN_START_SHA = "093d0279ce"  # progress.md ## Run handle, r1: "script at 093d0279ce"
SEVEN_DAYS = 7 * 24 * 3600

# Unit costs (seconds). Each was measured by the command run-plan.md quotes beside it.
PCGEN_TXT = 45.0      # one PCGen value export, pf_Cleric, busy box
PCGEN_PDF = 61.2      # one PCGen PDF sheet, pf_Cleric, busy box
IMPORT_CMP = 9.18 / 7  # pcg_import_parity: 1 test over 7 exports, finished in 9.18s (ingest-full.log)
FULL_SUITE = 2181.0   # verify.sh six stages at 0db105f7f8: root-lib birth 16:01:00 -> frontend-test mtime 16:37:21
BOOK = 2 * 3600.0     # ESTIMATE: SD-28 E13 receipt, "roughly 1.5-2 hours" per book (upper end)
PUBLISH = 3475.0      # publish-tester-release run 176: 14:10:59Z -> 15:08:54Z


def git_time(*args):
    out = subprocess.run(["git", "-C", str(REPO), "log", *args], capture_output=True, text=True,
                         check=True).stdout.split()
    return datetime.fromisoformat(out[0]) if out else None


def board():
    rows = []
    for line in (PKG / "kanban.md").read_text().splitlines():
        f = [c.strip() for c in line.split("|")]
        if len(f) > 10 and f[1][:1] in "CE" and f[1][1:2].isdigit():
            rows.append(dict(id=f[1], tier=f[3], status=f[4], deps=f[5], lane=f[6], cargo=f[7],
                             run=f[9]))
    return rows


def card_times(rows):
    """Wall time per completed card: its first receipt commit minus the previous completion in its lane
    (or the run start). Lanes are serial, so this is dispatch-to-commit plus any slot or token wait."""
    start = git_time("-1", "--format=%cI", RUN_START_SHA)
    done = []
    for r in rows:
        if r["status"] != "complete" or r["tier"] == "lead":
            continue
        rec = list(PKG.glob(f"artifacts/*/{r['id']}_cycle_receipt.md"))
        if not rec:
            continue
        t = git_time("--reverse", "--format=%cI", "--", str(rec[0].relative_to(REPO)))
        if t and t >= start:
            done.append((t, r))
    done.sort(key=lambda x: x[0])
    last = {}
    out = []
    for t, r in done:
        prev = last.get(r["lane"], start)
        out.append((r["id"], r["lane"], r["cargo"], (t - prev).total_seconds()))
        last[r["lane"]] = t
    return out


def cargo_class(c):
    return "all" if c == "all" else ("no" if c == "no" else "1")


def project(rows, cost, builds, books_extra, e413_cards):
    """Per run: (cards left, longest lane seconds, cargo slot-seconds / 3, projection seconds)."""
    res = {}
    for run in "ABCD":
        lanes, slot = {}, 0.0
        left = [r for r in rows if r["run"] == run and r["status"] != "complete" and r["tier"] != "lead"]
        extra_cards = e413_cards if run == "C" else 0
        for r in left + [dict(id="E4.13x", lane="import", cargo="1")] * extra_cards:
            k = cargo_class(r["cargo"])
            s = cost[k]
            if r["id"] == "E1.4":
                s += builds * (PCGEN_TXT + PCGEN_PDF)
            if r["id"] == "E1.5":
                s += PCGEN_TXT + PCGEN_PDF
            if r["id"] == "E1.7":
                s += (builds + 1) * IMPORT_CMP
            if r["id"] == "E4.11":
                s += (2 + books_extra) * BOOK
            if r["id"] == "E7.5":
                s += PUBLISH
            lanes[r["lane"]] = lanes.get(r["lane"], 0.0) + s
            slot += s * {"no": 0, "1": 1, "all": 3}[k]
        longest = max(lanes.values(), default=0.0)
        res[run] = (len(left) + extra_cards, longest, slot / 3, max(longest, slot / 3))
    return res


def main():
    rows = board()
    times = card_times(rows)
    print("card\tlane\tcargo\tminutes")
    for cid, lane, cargo, s in times:
        print(f"{cid}\t{lane}\t{cargo}\t{s / 60:.1f}")
    by = {}
    for _, _, c, s in times:
        by.setdefault(cargo_class(c), []).append(s)
    cost = {}
    for k in ("no", "1", "all"):
        v = by.get(k, [])
        cost[k] = statistics.median(v) if v else 0.0
        print(f"cargo {k}: n={len(v)} median={cost[k] / 60:.1f} min max={max(v, default=0) / 60:.1f} min")
    # cargo 1 has few samples; never price it below the no-cargo median.
    cost["1"] = max(cost["1"], cost["no"])
    builds = int(sys.argv[sys.argv.index("--builds") + 1]) if "--builds" in sys.argv else 186
    e413 = int(sys.argv[sys.argv.index("--e413") + 1]) if "--e413" in sys.argv else 0
    books = int(sys.argv[sys.argv.index("--books") + 1]) if "--books" in sys.argv else 0
    print(f"inputs: builds={builds} e413_cards={e413} extra_books={books}")
    for run, (n, longest, slot3, proj) in project(rows, cost, builds, books, e413).items():
        flag = "STOP (past 7 days)" if proj > SEVEN_DAYS else "ok"
        print(f"run {run}: cards_left={n} longest_lane_h={longest / 3600:.1f} cargo_slot_h_div3="
              f"{slot3 / 3600:.1f} projection_h={proj / 3600:.1f} {flag}")
    # Run C's break-even: how many E4.13 cards reach 7 days.
    k = 0
    while project(rows, cost, builds, books, k)["C"][3] <= SEVEN_DAYS:
        k += 1
    print(f"run C passes 7 days at {k} discovered E4.13 cards")


def self_test():
    rows = [dict(id="E1.4", tier="opus", status="todo", lane="tests", cargo="no", run="A"),
            dict(id="X.1", tier="opus", status="todo", lane="tests", cargo="all", run="A"),
            dict(id="X.2", tier="opus", status="complete", lane="tests", cargo="1", run="A")]
    r = project(rows, {"no": 100.0, "1": 200.0, "all": 300.0}, 2, 0, 0)["A"]
    assert r[0] == 2, r
    assert abs(r[1] - (100 + 2 * (PCGEN_TXT + PCGEN_PDF) + 300)) < 1e-6, r
    assert abs(r[2] - 300.0) < 1e-6, r  # 300 s x 3 slots / 3
    print("self-test ok")


if __name__ == "__main__":
    self_test() if "--self-test" in sys.argv else main()
