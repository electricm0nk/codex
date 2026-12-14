# STC-47 run plan (E0.P)

**Written 2026-12-07 at 03:45 -05:00 on `3a216e24f5` (origin/tranche-47), during run A5.** The lead rewrites this
file with a date when the 7-day rule or the 1.5 rule fires (`workflow-instruction.md §12.2`); each run's merge check
writes the re-measured projection of the next run here.

**Every projection below is printed by one command** (it reads `kanban.md`, E0.3's `populations.tsv` and `git log`;
its full output is `e0.p/projection.txt`):

```bash
cd docs/stc/stc-47-pcgen-import
python3 -I artifacts/epic_0/e0.p/project_runs.py              # defaults: 1000 rows per cycle, 0 extra books
python3 -I artifacts/epic_0/e0.p/project_runs.py --self-test  # prints `self-test ok`
# sensitivities: --rows-per-cycle <n> (rows one E4.13 cycle closes), --books <n> (books E4.11 adds past its two)
```

## 1. The model and its inputs

A run's projection = max(its longest lane, its cargo slot-hours / 3), over the run's cards not `complete` (lanes run
in parallel; the box allows 3 cargo processes). 7 days = 168 h. A card's cargo column maps to a class: `none` → `no`
(0 slots), `desktop` and `root` → `1` (1 slot), `all` → `all` (3 slots). A `fable` card is priced as an `opus` card;
C0 (`lead`) is not priced.

| Input | Value | Source (re-derive with) |
|---|---|---|
| Cost of one cycle, class `no` | 18.1 min | STC-45 `artifacts/epic_0/run-plan.md` §0b (E8.MC, n=17 median): `grep -n 'n=17 median' docs/stc/stc-45-abilities-feedback/artifacts/epic_0/run-plan.md` |
| Cost of one cycle, class `1` | 122.3 min | the same line (n=59 median) |
| Cost of one cycle, class `all` | 130.9 min | the same line (n=9 median) |
| Both comparison gates, added to every cycle of a card with a population | 1659.93 s = 27.7 min | E0.3's `e0.3/gates.txt`: root `6 passed ... finished in 23.91s`, desktop `12 passed ... finished in 1636.02s` (`grep 'test result' artifacts/epic_0/e0.3/gates.txt`) |
| Rows per E4.13 population | 23 cards, 10,993 rows | `awk -F'\t' 'NR>1{s+=$2; n++} END{print n, s}' artifacts/epic_0/e0.3/populations.tsv` |
| Rows one cycle closes | **1000, ESTIMATE** | no E4.13 card has run; cycles = ceil(rows / 1000), at least 1, at most 6 |
| One book (E4.11 brings two) | 2 h, ESTIMATE | STC-45 run-plan.md §2 (SD-28 E13, "roughly 1.5-2 hours") |
| One publish (E7.5) | 3475 s | STC-45 run-plan.md §2 (publish-tester-release run 176) |

**Why STC-45's prices and not this package's.** The command's first table shows this package's 5 completed cards by
wall time from git (E0.1 285.5, C1 289.3, E0.4 473.9, E0.2 540.6, E0.3 113.8 min). Those hold runs A1 to A3, which
stopped on rulings (D-26 to D-31), not on work; n=5 prices nothing. The calibration line checks STC-45's prices
against Run A as run, from the lead's record (progress.md `## Run handle` and `## Cycle log`; the durations are the
lead's A5 dispatch note): A1 11,052 s (24 agents, 0 of 7 closed), A2 4,469 s (22 agents, 2 closed), A3 two starts of
7 s each, A4 6,928 s (19 agents, 2 closed), E0.1's landing 122 s (one agent): 22,585 s = 6.27 h. The same 5 cards at
STC-45's prices: 5.04 h. **Run A ran 1.24 times its price** (projection.txt, line `calibration:`), with three runs
spent on rulings; the plan carries that factor as a warning, not as a multiplier.

## 2. Projections (the four)

| Run | Cards left (of the run) | Longest lane | Cargo slot-h / 3 | **Projection** | 7-day rule |
|---|---|---|---|---|---|
| A | 2 of 8 (E0.P, E0.MC) | 2.5 h (main) | 2.2 h | **2.5 h** | ok |
| B | 25 of 25 | 10.9 h (monster) | 45.2 h | **45.2 h** | ok |
| C | 20 of 20 | 18.5 h (engine) | 65.1 h | **65.1 h** | ok |
| D | 5 of 5 | 4.4 h (main) | 2.2 h | **4.4 h** | ok |

- Every cell: the defaults command, lines `Run A:` to `Run D:`.
- Cards per run (denominators): `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$10); n[$10]++} END{for(r in n) print r, n[r]}' kanban.md` → A 8, B 25, C 20, D 5 (58).
- Second implementation of Run C (every card of Run C is cargo `all`, so slot-h / 3 is the sum of its prices: 23
  cycles of `all` + gates, plus E4.13 and E4.MC at one `all` cycle each):
  `awk 'BEGIN{c=130.9*60; p=23.91+1636.02; printf "%.1f\n", (23*(c+p)+2*c)/3600}'` → 65.1, equal to the script.
- **No run is projected past 7 days. No run's launch is stopped.** Runs B and C are cargo-bound, not lane-bound:
  every card of Run C and 15 of Run B's 25 are cargo `all`
  (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$10); gsub(/ /,"",$8); if($10=="B"){n++; if($8=="all")a++}} END{print a" of "n}' kanban.md`).
- Guest load at plan time: `scripts/run_tests.sh --usage` → 395 runs since 2026-12-05T00:29Z, 313 on a guest
  (test-01 203, test-02 110), 82 local, of which 55 found both guests held. The model prices every `all` cycle as
  3 local slots; a cycle served by a guest takes none, so the slot figure is an upper bound while the guests answer.

## 3. The E4.13 cards priced by rows

Rows → cycles by the default rule (projection.txt lines `pop`): E4.13b 4,268 rows → **5 cycles** (13.2 h);
E4.13e 1,305 rows → **2 cycles** (5.3 h); the other 21 population cards (E4.8 and E4.13a, n2, n3, n4 in Run B; 16 in
Run C) → 1 cycle each (2.5 – 2.6 h). 28 cycles over 23 cards
(`awk -F'\t' 'NR>1{c=int(($2+999)/1000); if(c<1)c=1; if(c>6)c=6; s+=c} END{print s}' artifacts/epic_0/e0.3/populations.tsv` → 28).
E4.13b alone holds 4,268 of 10,993 rows (38.8 %).

**Cycles per E4.13 card, uniform** (every population card of Run C takes k cycles; lines `uniform cycles=`):

| Cycles per card | Run C longest lane | Run C slot-h / 3 | Run C projection | 7-day rule |
|---|---|---|---|---|
| 1 | 18.5 h | 51.9 h | 51.9 h | ok |
| 2 | 37.0 h | 99.5 h | 99.5 h | ok |
| 3 | 55.5 h | 147.1 h | 147.1 h | ok |
| 4 | 74.0 h | 194.6 h | 194.6 h | past 7 days |
| 5 | 92.5 h | 242.2 h | 242.2 h | past 7 days |
| 6 | 111.0 h | 289.8 h | 289.8 h | past 7 days |

**Break-even: 3.44 cycles per card** (line `break-even:`), = 9.09 h of one `all` card each. By rows: Run C passes
7 days only when one cycle closes fewer than 92 rows (`--rows-per-cycle 92` → 165.6 h ok; `--rows-per-cycle 91` →
168.2 h, past). Sensitivities: `--rows-per-cycle 500` → B 47.9 h, C 81.0 h; `--rows-per-cycle 200` → B 53.1 h, C
123.3 h; `--books 3` → B 51.2 h (lane books 14.2 h).

**The first E4.13 card to close is the first measurement** (`workflow-instruction.md §12.2`). Its cost per cycle
and rows per cycle replace the 1000-row estimate. If the E4.13 cards so far average more than 3.44 cycles' worth of
an `all` card (9.09 h each), or one cycle closes fewer than 92 rows, Run C is on course to pass 7 days: the lead stops
dispatch and re-plans before Run C continues. A ruling or discovery that multiplies a population here by more than
1.5 fires the 1.5 rule.

## 4. The run table (every board card once)

Per run: the cards, their lane, cargo, tokens, rows, cycles and price (h) at the defaults. Lanes and tokens are the
board's, unchanged: **this plan narrows nothing and widens nothing** (`decisions.md §5.10`); no measurement here
argues for a lane change.

### Run A

| Card | Status | Lane | Cargo | Tokens | Rows | Cycles | Price (h) |
|---|---|---|---|---|---|---|---|
| C0 | complete | main | none | — | — | — | — (done) |
| C1 | complete | main | desktop | gate | — | — | — (done) |
| E0.1 | complete | inst-a | none | — | — | — | — (done) |
| E0.2 | complete | inst-b | none | — | — | — | — (done) |
| E0.4 | complete | cmp | all | diff (fold) | — | — | — (done) |
| E0.3 | complete | cmp | all | diff (fold) | — | — | — (done) |
| E0.P | todo | main | none | — | — | 1 | 0.3 |
| E0.MC | todo | main | all | — | — | 1 | 2.2 |

### Run B

| Card | Status | Lane | Cargo | Tokens | Rows | Cycles | Price (h) |
|---|---|---|---|---|---|---|---|
| E4.1 | todo | spells | all | data | — | 1 | 2.2 |
| E4.2 | todo | mix | all | hub,gate,classcore | — | 1 | 2.2 |
| E4.3 | todo | hubimport | desktop | adapter | — | 1 | 2.0 |
| E4.4 | todo | hubimport | desktop | hub | — | 1 | 2.0 |
| E4.5 | todo | hubimport | desktop | — | — | 1 | 2.0 |
| E4.9 | todo | ingest | all | map,diff (fold) | — | 1 | 2.2 |
| E4.13n3 | todo | ingest | all | map,adapter,sheet,diff (fold) | 2 | 1 | 2.6 |
| E4.6 | todo | ingest | all | map,diff (fold) | — | 1 | 2.2 |
| E4.7 | todo | names | all | data,diff (fold) | — | 1 | 2.2 |
| E4.8 | todo | ingest | root | map,diff (fold) | 120 | 1 | 2.5 |
| E4.10 | todo | books | root | — | — | 1 | 2.0 |
| E4.11 | todo | books | all | data,hub | — | 1 | 6.2 |
| E4.12 | todo | hubimport | desktop | hub,print | — | 1 | 2.0 |
| E5.1 | todo | monster | all | data,hub,classcore | — | 1 | 2.2 |
| E5.2 | todo | monster | all | adapter,classcore | — | 1 | 2.2 |
| E5.3 | todo | monster | all | adapter,classcore,print | — | 1 | 2.2 |
| E5.4 | todo | monster | all | data,map,classcore | — | 1 | 2.2 |
| E5.MC | todo | monster | all | — | — | 1 | 2.2 |
| E6.5 | todo | sf-sheet | desktop | sfcensus (fold) | — | 1 | 2.0 |
| E6.4b | todo | sf-sheet | desktop | sfcensus (fold) | — | 1 | 2.0 |
| E6.4a | todo | sf-drone | desktop | sfcensus (fold) | — | 1 | 2.0 |
| E6.MC | todo | sf-sheet | all | sfcensus (fold) | — | 1 | 2.2 |
| E4.13a | todo | cmp | all | diff (fold) | 661 | 1 | 2.6 |
| E4.13n2 | todo | skills | all | data,hub,diff (fold) | 4 | 1 | 2.6 |
| E4.13n4 | todo | traits | root | data,diff (fold) | 1 | 1 | 2.5 |

### Run C

| Card | Status | Lane | Cargo | Tokens | Rows | Cycles | Price (h) |
|---|---|---|---|---|---|---|---|
| E4.13b | todo | skills | all | hub,print,diff (fold) | 4268 | 5 | 13.2 |
| E4.13c | todo | engine | all | adapter,print,diff (fold) | 638 | 1 | 2.6 |
| E4.13n1 | todo | engine | all | hub,adapter,sheet,print,diff (fold) | 90 | 1 | 2.6 |
| E4.13d | todo | engine | all | data,hub,diff (fold) | 664 | 1 | 2.6 |
| E4.13e | todo | cmp | all | diff (fold) | 1305 | 2 | 5.3 |
| E4.13k | todo | engine | all | hub,map,adapter,classcore,diff (fold) | 49 | 1 | 2.6 |
| E4.13f | todo | engine | all | builds,diff (fold) | 862 | 1 | 2.6 |
| E4.13o | todo | engine | all | diff (fold) | 225 | 1 | 2.6 |
| E4.13j | todo | engine | all | data,hub,adapter,classcore,diff (fold) | 76 | 1 | 2.6 |
| E4.13h | todo | spells | all | map,classcore,print,diff (fold) | 456 | 1 | 2.6 |
| E4.13p | todo | spells | all | map,diff (fold) | 153 | 1 | 2.6 |
| E4.13q | todo | spells | all | classcore,diff (fold) | 111 | 1 | 2.6 |
| E4.13i | todo | builds | all | hub,map,builds,diff (fold) | 178 | 1 | 2.6 |
| E4.13g | todo | builds | all | hub,builds,diff (fold) | 648 | 1 | 2.6 |
| E4.13l1 | todo | cmp | all | diff (fold) | 381 | 1 | 2.6 |
| E4.13l2 | todo | ingest | all | map,diff (fold) | 61 | 1 | 2.6 |
| E4.13m | todo | ingest | all | map,data,diff (fold) | 30 | 1 | 2.6 |
| E4.13n5 | todo | cmp | all | diff (fold) | 10 | 1 | 2.6 |
| E4.13 | todo | main | all | — | — | 1 | 2.2 |
| E4.MC | todo | main | all | — | — | 1 | 2.2 |

### Run D

| Card | Status | Lane | Cargo | Tokens | Rows | Cycles | Price (h) |
|---|---|---|---|---|---|---|---|
| E7.1 | todo | main | all | — | — | 1 | 2.2 |
| E7.2 | todo | main | none | — | — | 1 | 0.3 |
| E7.3 | todo | main | none | — | — | 1 | 0.3 |
| E7.4 | todo | main | none | — | — | 1 | 0.3 |
| E7.5 | todo | main | none | gate | — | 1 | 1.3 |

## 5. What this plan does not cover

- **Operator waits** (a reply has no wall-time figure). Runs A1 to A3 show the cost: three of four Run A starts ended
  on a ruling.
- **STC-46's load** on the shared guests and cargo slots: the model gives this package all 3 slots. The plan read
  `scripts/run_tests.sh --usage` once, at the time it ran (§2); it is not a forecast.
- **Rows per cycle is an estimate.** Rows are counted by mechanism; one mechanism of 4,268 rows may close in one fix,
  or a few rows may need several. The first E4.13 card to close measures it.
- **STC-45's class prices** come from another package's cards (n=17, 59, 9) on the same box; this package's n=5 is
  shown, not used (§1). The `1` and `all` medians hold slot waits, so they overstate a quiet box.
- **The gate add-on** (27.7 min) is one local, warm run of each comparison (E0.3); a guest run or a cold target dir
  differs. Merge checks (E0.MC, E5.MC, E6.MC, E4.MC) and E7.1's `verify.sh --release` are priced at one `all` cycle;
  STC-45 measured its full gate at 6,962 s and 7,324 s, which one `all` cycle (7,854 s) covers only just.
- **Retries** (`partial` or `declined` re-dispatches) are priced only through the medians.
- **Books** stay the 2 h estimate until E4.11 measures one.

## 6. Re-measured 2026-12-07 (E0.MC, the close of Run A): Run B's projection

Written by the Run A merge check at `e12b915ef6` (origin/tranche-47), with 7 of Run A's 8 cards `complete` and E0.MC
itself in its build (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$10); if($10=="A"){n++; if($5 ~ /complete/)c++}} END{print c" of "n}' kanban.md` → 7 of 8).
The tables of §4 are E0.P's and are not rewritten here; the Status column of its Run A table is as of E0.P.

**Run B: 45.2 h projected, 25 of 25 cards left, longest lane 10.9 h (monster). Not past 7 days (168 h). The 7-day
rule does not stop Run B.** The command is E0.P's, run again at this base; it prints the same Run B, C and D lines
as `e0.p/projection.txt`, and its Run A line now reads `cards_left=1` (E0.MC):

```bash
cd docs/stc/stc-47-pcgen-import
python3 -I artifacts/epic_0/e0.p/project_runs.py | awk '/^Run [ABCD]:/'
# Run A: cards_left=1 longest_lane_h=2.2 (main) cargo_slot_h_div3=2.2 projection_h=2.2 ok
# Run B: cards_left=25 longest_lane_h=10.9 (monster) cargo_slot_h_div3=45.2 projection_h=45.2 ok
# Run C: cards_left=20 longest_lane_h=18.5 (engine) cargo_slot_h_div3=65.1 projection_h=65.1 ok
# Run D: cards_left=5 longest_lane_h=4.4 (main) cargo_slot_h_div3=2.2 projection_h=4.4 ok
```

With Run A's calibration factor applied as a multiplier (1.24, line `calibration:`), Run B reads 56.0 h
(`awk 'BEGIN{printf "%.1f\n", 45.2*1.24}'`), still under 168 h. Run B would pass 7 days only past 3.72 times its
price (`awk 'BEGIN{printf "%.2f\n", 168/45.2}'`).

**Measured in Run A against E0.P's prices** (the denominators are the prices of §1):

- **One full verify, cold, on a wiped guest: 6982 s = 1.94 h**, against the `all` cycle price of 130.9 min = 7854 s
  (0.89 of the price; `awk 'BEGIN{printf "%.2f\n", 6982/7854}'`). Source: the door's result file
  `20261207T092352Z-3449182` (`seconds`). STC-45 measured its full gate at 6,962 s and 7,324 s (§5); the price of a
  merge check holds, with about 15 min of room for everything else the card does.
- **Both comparison gates on a guest:** root `6 passed ... finished in 10.98s`, desktop
  `12 passed ... finished in 683.70s` (door runs `20261207T092744Z-3456159`, 103 s, and
  `20261207T092928Z-3458972`, 1117 s, guest test-02, with the build). E0.3's local figures were 23.91 s and
  1636.02 s. The gate add-on of §1 (27.7 min per cycle) is an upper bound on a guest: the two door runs took
  1220 s = 20.3 min including the compile.
- **Cards by wall time from git** (the command's first table; minutes; they hold the stops of runs A1 to A3):
  E0.1 285.5, C1 289.3, E0.4 473.9, E0.2 540.6, E0.3 113.8, E0.P 412.8. As §1 says, n=6 with ruling stops prices
  nothing; the calibration line (6.27 h measured over A1 to A4 against 5.04 h priced, 1.24) is the usable figure.
- **Guest load at this time:** `scripts/run_tests.sh --usage` → 398 runs since 2026-12-05T00:29Z, 316 on a guest
  (test-01 204, test-02 112), 82 local, 55 of them with both guests held, 0 with a guest free.

**What changed for Run B's plan, and what did not.**

- Nothing in lanes, tokens or card order. No measurement here argues for one.
- **Guest disk is a cost the model does not hold.** Guest test-01 filled twice in run A5 (95 % at E0.P, 97 % at
  E0.MC); each time a verify started and failed in its first stage. The wipe (`--clean`) took 45 s to a new host
  key and makes the next build cold. Run B sends 25 cards through the two guests; without a disk control at the
  door, the same stop recurs (retro key `disk-full`, 2 firings; see the E0.MC receipt, "Discovered").
- **Run B does not start while E0.MC is open.** The name gate of D-17 exits 1 on this branch's history
  (`progress.md`, `## Open blockers`); that is a ruling, not a cost, and the projection above does not price the
  wait.

**Not covered by this block:** operator waits; STC-46's load on the guests; a warm-guest full verify (not
measured: the one run was cold); rows per E4.13 cycle (still the 1000-row estimate, no E4.13 card has run).
