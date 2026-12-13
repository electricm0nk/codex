#!/usr/bin/env python3
"""E0.P: the projected length of runs A to D, with the E4.13 cards priced by rows.

Copied from STC-45's E0.P script and re-pointed (STC-47 E0.P): this package's board; the cost per cargo class from
STC-45's latest measured projection (its run-plan.md section 0b, E8.MC); E0.3's measured comparison-gate times; and
the E4.13 rule from "one cycle per card" to cost by rows, read from E0.3's populations.tsv.

A run's projection is the larger of its longest lane and its cargo slot-hours divided by 3 (the box's cargo limit).
Prints one `Run X:` line per run, ending `ok` or `passes 7 days at <h> h`; then the table of cycles per E4.13 card
(1 to 6) for Run C and the break-even. It also prints this package's own measured card times from git: they are
shown, not priced (n is small and runs A1 to A3 stopped on rulings; run-plan.md says why).

    cd docs/stc/stc-47-pcgen-import && python3 -I artifacts/epic_0/e0.p/project_runs.py [--self-test]
    sensitivities: --rows-per-cycle <n> (default 1000), --books <n> (books E4.11 adds beyond its two)
"""
import math
import statistics
import subprocess
import sys
from datetime import datetime
from pathlib import Path

PKG = Path(__file__).resolve().parents[3]
REPO = PKG.parents[2]
RUN_START_SHA = "b7de7a56a5"  # tranche-47's first commit past origin/develop (C0; workflow-instruction.md §0)
SEVEN_DAYS = 7 * 24 * 3600

# Cost of one card cycle per cargo class (seconds): STC-45 run-plan.md §0b (E8.MC's re-measure, 2026-12-06):
# "`no` n=17 median 18.1 min; `1` n=59 median 122.3 min; `all` n=9 median 130.9 min".
COST = {"no": 18.1 * 60, "1": 122.3 * 60, "all": 130.9 * 60}
# The board's cargo column (none/desktop/root/all) to those classes: one workspace is one slot.
CARGO = {"none": "no", "desktop": "1", "root": "1", "all": "all"}
SLOTS = {"no": 0, "1": 1, "all": 3}
# E0.3's measured gates (artifacts/epic_0/e0.3/gates.txt): the root comparison "6 passed ... finished in 23.91s"
# and the desktop comparison "12 passed ... finished in 1636.02s". Every card with a population runs both, every
# cycle, on top of its class price (STC-45's class price held a 9.18 s comparison, not this one).
PARITY = 23.91 + 1636.02
BOOK = 2 * 3600.0     # ESTIMATE: SD-28 E13 receipt, "roughly 1.5-2 hours" per book (upper end); STC-45 §2
PUBLISH = 3475.0      # STC-45 run-plan.md §2: publish-tester-release run 176, 14:10:59Z -> 15:08:54Z
ROWS_PER_CYCLE = 1000  # ESTIMATE: no E4.13 card has run; the first to close is the first measurement
MAX_CYCLES = 6

# Run A as run so far (the lead's record, progress.md ## Run handle and ## Cycle log, A5 dispatch note): seconds.
RUN_A_SO_FAR = {"A1": 11052, "A2": 4469, "A3 (two starts)": 7 + 7, "A4": 6928, "E0.1 landing": 122}
RUN_A_CLOSED = ["C1", "E0.2", "E0.4", "E0.3", "E0.1"]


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


def populations():
    """card -> rows, from E0.3's populations.tsv (card, rows, mechanisms)."""
    lines = (PKG / "artifacts/epic_0/e0.3/populations.tsv").read_text().splitlines()[1:]
    return {f[0]: int(f[1]) for f in (ln.split("\t") for ln in lines if ln.strip())}


def cycles_by_rows(rows, per_cycle):
    return min(MAX_CYCLES, max(1, math.ceil(rows / per_cycle)))


def card_times(rows):
    """Wall time per completed card: its first receipt commit minus the previous completion in its lane
    (or the run start). Shown only: it holds the runs that stopped on rulings."""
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
    last, out = {}, []
    for t, r in done:
        prev = last.get(r["lane"], start)
        out.append((r["id"], r["lane"], r["cargo"], (t - prev).total_seconds()))
        last[r["lane"]] = t
    return out


def price(r, pops, cost, per_cycle, cycles=None, books_extra=0):
    """Seconds for one card. A card with a population costs one cycle per `per_cycle` rows (1 to 6), or
    `cycles` cycles when given (the uniform table); each cycle is its class price plus both comparison gates."""
    k = CARGO[r["cargo"]]
    s = cost[k]
    if r["id"] in pops:
        n = cycles if cycles is not None else cycles_by_rows(pops[r["id"]], per_cycle)
        s = n * (cost[k] + PARITY)
    if r["id"] == "E4.11":
        s += (2 + books_extra) * BOOK
    if r["id"] == "E7.5":
        s += PUBLISH
    return s, k


def project(rows, pops, cost, per_cycle, cycles=None, books_extra=0):
    """Per run: (cards left, longest lane, its name, cargo slot-seconds / 3, projection)."""
    res = {}
    for run in "ABCD":
        lanes, slot = {}, 0.0
        left = [r for r in rows if r["run"] == run and r["status"] != "complete" and r["tier"] != "lead"]
        for r in left:
            s, k = price(r, pops, cost, per_cycle, cycles, books_extra)
            lanes[r["lane"]] = lanes.get(r["lane"], 0.0) + s
            slot += s * SLOTS[k]
        lane = max(lanes, key=lanes.get, default="-")
        longest = lanes.get(lane, 0.0)
        res[run] = (len(left), longest, lane, slot / 3, max(longest, slot / 3))
    return res


def run_line(run, n, longest, lane, slot3, proj):
    flag = "ok" if proj <= SEVEN_DAYS else f"STOP: passes 7 days at {proj / 3600:.1f} h"
    return (f"Run {run}: cards_left={n} longest_lane_h={longest / 3600:.1f} ({lane}) "
            f"cargo_slot_h_div3={slot3 / 3600:.1f} projection_h={proj / 3600:.1f} {flag}")


def break_even(rows, pops, cost, per_cycle):
    """Smallest uniform cycles per population card (step 0.01) at which Run C passes 7 days."""
    k = 1.0
    while project(rows, pops, cost, per_cycle, cycles=k)["C"][4] <= SEVEN_DAYS:
        k = round(k + 0.01, 2)
        if k > 100:
            return None
    return k


def arg(name, default):
    return int(sys.argv[sys.argv.index(name) + 1]) if name in sys.argv else default


def main():
    rows, pops = board(), populations()
    per_cycle, books = arg("--rows-per-cycle", ROWS_PER_CYCLE), arg("--books", 0)
    print("# this package's completed cards, wall time from git (shown, not priced)")
    print("card\tlane\tcargo\tminutes")
    for cid, lane, cargo, s in card_times(rows):
        print(f"{cid}\t{lane}\t{cargo}\t{s / 60:.1f}")
    print("# cost per cycle (STC-45 run-plan.md §0b): " + "; ".join(
        f"{k} {v / 60:.1f} min" for k, v in COST.items()) + f"; comparison gates {PARITY / 60:.1f} min per cycle")
    # Calibration: Run A's closed cards at these prices against the lead's measured run time.
    closed = [dict(r, status="todo") for r in rows if r["id"] in RUN_A_CLOSED]
    cal = project(closed, {}, COST, per_cycle)["A"][4]
    real = sum(RUN_A_SO_FAR.values())
    print(f"calibration: run A's {len(closed)} closed cards priced {cal / 3600:.2f} h; measured "
          f"{real} s = {real / 3600:.2f} h over A1-A4 ({real / cal:.2f} x the price)")
    print(f"inputs: rows_per_cycle={per_cycle} extra_books={books} population cards={len(pops)} "
          f"rows={sum(pops.values())}")
    print("# population cards: card, run, lane, rows, cycles, hours")
    for r in rows:
        if r["id"] in pops:
            s, _ = price(r, pops, COST, per_cycle)
            print(f"pop\t{r['id']}\t{r['run']}\t{r['lane']}\t{pops[r['id']]}\t"
                  f"{cycles_by_rows(pops[r['id']], per_cycle)}\t{s / 3600:.1f}")
    for run, v in project(rows, pops, COST, per_cycle, books_extra=books).items():
        print(run_line(run, *v))
    print("# cycles per population card, uniform: Run C's projection")
    for k in range(1, MAX_CYCLES + 1):
        p = project(rows, pops, COST, per_cycle, cycles=k)["C"]
        print(f"uniform cycles={k}: run C longest_lane_h={p[1] / 3600:.1f} ({p[2]}) "
              f"cargo_slot_h_div3={p[3] / 3600:.1f} projection_h={p[4] / 3600:.1f} "
              f"{'ok' if p[4] <= SEVEN_DAYS else 'past 7 days'}")
    be = break_even(rows, pops, COST, per_cycle)
    print(f"break-even: run C passes 7 days at {be} cycles per population card "
          f"({be * (COST['all'] + PARITY) / 3600:.2f} h of one `all` card per card)")


def self_test():
    pops = {"E4.13x": 2500, "E4.13y": 10}
    rows = [dict(id="E4.13x", tier="opus", status="todo", lane="engine", cargo="all", run="C"),
            dict(id="E4.13y", tier="opus", status="todo", lane="cmp", cargo="all", run="C"),
            dict(id="E0.Z", tier="opus", status="todo", lane="main", cargo="none", run="A"),
            dict(id="E0.Y", tier="opus", status="todo", lane="main", cargo="desktop", run="A"),
            dict(id="E0.W", tier="opus", status="complete", lane="main", cargo="all", run="A"),
            dict(id="C9", tier="lead", status="todo", lane="main", cargo="none", run="A")]
    cost = {"no": 100.0, "1": 200.0, "all": 300.0}
    assert [cycles_by_rows(n, 1000) for n in (1, 1000, 1001, 4268, 9999)] == [1, 1, 2, 5, 6]
    a = project(rows, pops, cost, 1000)["A"]
    assert a[0] == 2 and abs(a[1] - 300.0) < 1e-6 and abs(a[3] - 200.0 / 3) < 1e-6, a  # none+desktop, 1 slot
    c = project(rows, pops, cost, 1000)["C"]
    x = 3 * (300.0 + PARITY)  # 2500 rows -> 3 cycles
    assert abs(c[1] - x) < 1e-6 and c[2] == "engine", c
    assert abs(c[3] - (x + 300.0 + PARITY)) < 1e-6, c  # `all`: 3 slots / 3
    assert abs(project(rows, pops, cost, 1000, cycles=2)["C"][1] - 2 * (300.0 + PARITY)) < 1e-6
    assert run_line("C", *c).startswith("Run C: ") and run_line("C", *c).endswith(" ok")
    assert "passes 7 days at" in run_line("C", 1, SEVEN_DAYS + 1, "x", 0, SEVEN_DAYS + 1)
    be = break_even(rows, pops, dict(cost, all=30000.0), 1000)  # Run C: 2 cards x k x (30000 + PARITY) s
    assert be is not None and abs(be - SEVEN_DAYS / (2 * (30000.0 + PARITY))) < 0.011, be
    print("self-test ok")


if __name__ == "__main__":
    self_test() if "--self-test" in sys.argv else main()
