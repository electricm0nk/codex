# STC-45 run plan (E0.P)

**Written 2026-12-03 at 17:30 -05:00 on `017c03c9f8` (origin/tranche-45), during run r1.** The lead rewrites
this file with a date when the 7-day rule or the 1.5 rule fires (`workflow-instruction.md §12.2`), and the last
merge check of each run writes the re-measured projection of the next run here (§10 item 5).

**Every projection below is printed by one command** (it reads `kanban.md` and `git log`; its full output is
`e0.p/projection.txt`):

```bash
python3 -I docs/stc/stc-45-abilities-feedback/artifacts/epic_0/e0.p/project_runs.py            # defaults
python3 -I docs/stc/stc-45-abilities-feedback/artifacts/epic_0/e0.p/project_runs.py --self-test
# sensitivities: --builds <n> (E1.3's character count), --books <n> (books E1.4 adds), --e413 <n> (E4.13 cards)
```

## 0. Re-measure, 2026-12-04 (the 1.5 rule fired on E4.13) — written by the lead

**Amended 2026-12-05.** Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`): all 28 cards of
Epic 4 and E6.5. The four Cyberpunk RED cards E6.6 – E6.9 left on 2026-12-04 (`decisions.md §4`). The Run C
figures below and in §0a, §1 and §3 still count them; they are kept as a record. The board now holds 90 cards
(`awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`). By run, complete of total: A 25 of 25,
B 53 of 55, C 4 of 5, D 0 of 5 (§0a's per-run command). Run C is E6.1 – E6.4 and E6.MC; no E4.13 card runs here,
so the break-even figures below no longer apply to this package.

(Superseded by §0a, which also checks this section's figures against its command.)

E1.7 returned (`artifacts/epic_1/E1.7_cycle_receipt.md`): 10818 listed differences, 77 mechanisms, 14 discovered
cards E4.13a – E4.13n (`awk -F'|' '$2 ~ /^ E4\.13[a-z]/' kanban.md | awk 'END{print NR}'` → 14; the plan's figure was 0).
`python3 -I docs/stc/stc-45-abilities-feedback/artifacts/epic_0/e0.p/project_runs.py`, 2026-12-04, board at 111 rows:

| Run | Cards left | Projection | 7-day rule |
|---|---|---|---|
| A | 5 | 5.1 h | ok |
| B | 29 | 18.5 h | ok |
| C | 37 | 38.5 h (import lane) | ok; passes 7 days at 108 E4.13 cards |
| D | 5 | 4.1 h | ok |

**Not covered:** the script prices each E4.13 card as one card. E4.13b alone holds 4268 rows and E4.13e 1305; a card
of that size can need more than one cycle, so 38.5 h is a floor, not a measure. The question is filed in
`progress.md` (operator questions); Run C is held until the reply (`decisions.md §12` D-24).

## 0a. Run A report and the re-measure at its close, 2026-12-04 — written by E1.MC

**Run A.** 24 of 25 cards `complete` (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$10); gsub(/ /,"",$5); n[$10]++; if($5=="complete")c[$10]++} END{for(r in n) print r,c[r]+0,"of",n[r]}' kanban.md`
→ `A 24 of 25`, `B 27 of 46`, `C 1 of 34`, `D 0 of 5`; board 110 rows). The one left is C3 (lane main). Epic 0 and
Epic 1 are closed by their merge checks; E1.MC's full gate, `slow` included, is 51 of 51 stages at `0b57427b47`.
Wall time from r1's start to 2026-12-04T19:14 -05:00: 104568 s = **29.0 h**
(`echo $(( $(date +%s) - $(git log -1 --format=%ct 093d0279ce) ))`), against §1's 16.1 h (12.8 h left + 3.3 h
elapsed): **1.8 times the plan.** Where it went, from the per-card table of the command below (wall time, waits
included): E0.MC 610.3 min (two attempts, and a wait on C4), E1.5 439.8 min, C2 411.4 min, E1.2 254.9 min; §1 priced
each at its class median (130.9, 13.9, 13.9 and 85.9 min; E1.5 with 1.8 min of PCGen on top).

**The re-measure.** `python3 -I docs/stc/stc-45-abilities-feedback/artifacts/epic_0/e0.p/project_runs.py`, run
2026-12-04 on the tree of E1.MC's commit (base `56d6e8c1ce`, E1.MC's row `complete`); full output
`artifacts/epic_1/e1.mc/projection.txt`:

| Run | Cards left | Longest lane | Cargo slot-h / 3 | **Projection** | 7-day rule |
|---|---|---|---|---|---|
| A | 1 (C3) | 1.9 h | 0.6 h | **1.9 h** | ok |
| B | 19 | 15.8 h | 16.8 h | **16.8 h** | ok |
| C | 33 | 58.7 h (import) | 25.7 h | **58.7 h, a floor** | ok; passes 7 days at 57 more E4.13 card-cycles |
| D | 5 | 4.2 h | 2.1 h | **4.2 h** | ok |

Card cost behind it (the same output): `no` n=16 median 16.7 min; `1` n=30 median 116.9 min; `all` n=4 median
127.6 min. The `1` median was 85.9 min in §2 (n=6): it is 1.36 times that, which is what moved Run C.

**No projection is past 7 days. No run's launch is stopped.** Run C's hold (D-24) was lifted by the operator's reply
of 2026-12-04, "1.  go one with all 14" (`progress.md`).

**§0 above, checked** (the lead's note to E1.MC: check, do not repeat). At `23b0e276cf`, the commit that holds §0,
the same command prints A 5 / 5.4 h, B 28 / 20.6 h, C 37 / 46.8 h, D 5 / 4.1 h and "passes 7 days at 81 discovered
E4.13 cards" (run in a detached worktree at that commit). §0 says A 5.1 h, B 29 / 18.5 h, C 38.5 h and 108 cards.
The board size (111) and run D reproduce; the other three projections and the break-even do not. The script reads
`git log`, so a run made before the lead's commit saw fewer finished cards: the likely cause, not proved. §0's
conclusion (no run past 7 days) holds at both sets of figures. Read the break-even as cards **more than** the 14 on
the board: the script adds `--e413 <n>` cards to the board's rows.

**Run C's figure is a floor, with its size.** The script prices each of the 14 E4.13 cards as one cycle of a
`1` card. No E4.13 card has run, so there is no measured cost per row. The table's rows are not spread evenly: the
largest mechanism alone is 4268 of 10794 rows (`awk -F'\t' 'NR>1{c[$5]++} END{for(m in c) print c[m]"\t"m}' artifacts/epic_1/difference-table.tsv | sort -rn | head -1`).
If every E4.13 card takes k cycles (`--e413 <14 × (k − 1)>`, line `run C:`):

| Cycles per E4.13 card | `--e413` | Run C |
|---|---|---|
| 1 (the default) | 0 | 58.7 h |
| 2 | 14 | 86.0 h |
| 3 | 28 | 113.3 h |
| 4 | 42 | 140.5 h |
| 5.07 on average (the break-even: 57 more cycles over 14 cards) | 57 | 169.8 h, past 7 days (`--e413 56` → 167.8 h) |

**The first E4.13 card to finish is the first measurement.** If it takes more than 5 cycles' worth of a `1` card
(5 × 116.9 min = 9.7 h), or the cards so far average that, Run C is on course to pass 7 days and the 7-day rule
applies (`workflow-instruction.md §12.2`).

**Not covered:** the book figure is still the 2 h estimate from another bundle (§2; E4.11 is the first
measurement); operator waits inside Run C (E4.13n's 112 rule rows, E4.13l's two refused files) have no wall-time
model; retries are priced only through the medians; E1.MC's own row will enter the `all` class at its wait on
E0.MC since E1.7 (about 13 h of wall time, of which the card ran about 3.5 h), not at its run time, and moves the
`all` median from 127.6 to 130.9 min once its receipt is committed (ESTIMATE: the middle of five values, the fifth
above the other four; not re-run).

## 0b. Run B report and the re-measure at its close, 2026-12-06 — written by E8.MC

**Run B.** 55 of 55 cards `complete` (the per-run command of §0a → `A 25 of 25`, `B 55 of 55`, `C 6 of 6`,
`D 0 of 5`; board 91 rows, `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`). Epics 2, 3, 5 and 8
are closed by their merge checks. The run's last full gate, `slow` included, is 51 of 51 stages at `4568fd029b` on
a fresh guest (`artifacts/epic_8/e8.mc/verify_full_r14.log`; E3.MC cites the same run). E6.MC closed Epic 6 while
this report was written (`44f1329718`), with its own full gate at the same SHA, so the board shows Run C at 6 of 6
too; Run C's own report is E6.MC's to write and is not in this file.

**Wall time.** From Run A's close (2026-12-04T19:14 -05:00, §0a) to 2026-12-06T01:49 -05:00: 110121 s = **30.6 h**
(`echo $(( $(date +%s) - $(date -d '2026-12-04T19:14:00-05:00' +%s) ))`), against §0a's 16.8 h for the 19 cards
then left: **1.8 times the plan.** Two things this figure holds that the plan did not price: Run B grew from 46
cards to 55 after §0a (discovered cards; `B 27 of 46` there, `B 55 of 55` here), and r11 stopped on the account's
weekly usage limit (`progress.md ## Dispatch log`, row r12). Run B's lanes also ran before Run A closed, so 30.6 h
is the tail of the run, not its whole length; from r1's start it is 214572 s = 59.6 h
(`echo $(( $(date +%s) - $(git log -1 --format=%ct 093d0279ce) ))`, taken 2 minutes earlier).

**Where it went** (wall time per card, waits included; the per-card table of the command below, lanes engine,
gear, editor and spells): E8.3 1542.3 min, E5.4 715.1 min, E3.4 609.6 min, E2.2 494.6 min, E3.10 427.3 min,
E2.1 415.0 min (`awk -F'\t' 'NF==4 && $2 ~ /^(engine|gear|editor|spells)$/ {print $4"\t"$1}' artifacts/epic_8/e8.mc/projection.txt | sort -rn | head -6`).
The merge checks: E3.MC and E8.MC each took three attempts. Attempt 1 met four red stages that follow one data
card (E8.5; closed by E8.12 and E3.18); attempt 2 met one that follows another (E6.4; closed by E6.10). Both ran a
full gate of about 2 h each time. The control now exists: `verify.sh --quick --data-changed` runs the package
checks on a data change (E6.10).

**The re-measure.** `python3 -I docs/stc/stc-45-abilities-feedback/artifacts/epic_0/e0.p/project_runs.py`, run
2026-12-06 on the tree of E8.MC's closing commit (base `44f1329718`, E8.MC's and E6.MC's rows `complete`); full output
`artifacts/epic_8/e8.mc/projection.txt`:

| Run | Cards left | Longest lane | Cargo slot-h / 3 | **Projection** | 7-day rule |
|---|---|---|---|---|---|
| A | 0 | 0.0 h | 0.0 h | **0.0 h** | ok |
| B | 0 | 0.0 h | 0.0 h | **0.0 h** | ok |
| C | 0 | 0.0 h | 0.0 h | **0.0 h** | ok |
| D | 5 (E7.1 – E7.5) | 4.4 h | 2.2 h | **4.4 h** | ok |

Card cost behind it (the same output): `no` n=17 median 18.1 min; `1` n=59 median 122.3 min; `all` n=9 median
130.9 min (§0a: 16.7, 116.9 and 127.6 min).

**No projection is past 7 days. No run's launch is stopped.** Run C was E6.MC alone since the operator moved Epic 4
to STC-47 (2026-12-05, `decisions.md §15`); the script's last line (`run C passes 7 days at 83 discovered E4.13
cards`) describes cards that are no longer on this board.

**Not covered:** Run D's 4.4 h is five cards at class medians; E7.1's final full run is one more
gate of about 2 h (6962 s and 7324 s measured by E8.MC), inside its `all` price or not (not measured). The PR, the merge and the publish (E7.5) wait on
CI and have no wall-time model, and neither do operator waits.

## 1. Projections (the four)

7 days = 168 h. The projection of a run = max(its longest lane, its cargo slot-hours / 3), over the cards of
that run not yet `complete`. Lanes run in parallel; the cargo semaphore is 3.

| Run | Cards left (of the run) | Longest lane | Cargo slot-h / 3 | **Projection** | 7-day rule |
|---|---|---|---|---|---|
| A (C, E0, E1) | 10 of 23 | 12.8 h (tests) | 5.8 h | **12.8 h** remaining (+ 3.3 h elapsed) | ok |
| B (E2, E3, E5, E8) | 32 of 37 | 16.5 h (engine) | 21.6 h | **21.6 h** | ok |
| C (E4, E6) | 23 of 24 (E4.13 with 0 discovered cards) | 24.8 h (import) | 15.7 h | **24.8 h** | ok |
| D (E7) | 5 of 5 | 4.1 h | 2.2 h | **4.1 h** | ok |

- Command for every cell: the defaults command above, lines `run A:` … `run D:`.
- Cards per run (denominators): `awk -F'|' -v R=<run> '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$10); if ($10==R) n++} END{print n}' kanban.md` → A 23, B 37, C 24, D 5. C0 (the lead's) is not priced.
- Run A elapsed: `echo $(( $(date +%s) - $(git log -1 --format=%ct 093d0279ce) ))` → 3.3 h at 2026-12-03T17:30 (r1 start = the run script's commit, `progress.md ## Run handle`).
- **No run is projected past 7 days. No run's launch is stopped.**

### Where each run could pass 7 days (the figures the 1.5 rule compares against)

| Figure in this plan | Value | Projection it drives | Command |
|---|---|---|---|
| E1.3 characters (one per class held + Drizzt) | 186 + 1 (upper bound: every distinct class file, before E1.3's prestige/NPC rule) | Run A | `find data/sheet_rules/*/class -maxdepth 1 -name '*.json' -printf '%f\n' \| sort -u \| awk 'END{print NR}'` → 186 |
| Books E4.11 brings in | 2 + 0 named by E1.4 so far | Run C | `awk -F'\t' 'NR>1 && $NF=="needed-by-test-set"' artifacts/epic_0/book-census.tsv \| awk 'END{print NR}'` → 0 (all 186 rows `-` until E1.4 fills the column) |
| E4.13 discovered cards | 0 (E1.7 has not run) | Run C | `awk -F'\|' '$2 ~ /^ E4\.13[a-z]/' kanban.md \| awk 'END{print NR}'` → 0 |
| **E4.13 cards at which Run C passes 7 days** | **101** | Run C | defaults command, last line |

Sensitivities (same script): `--builds 60` → Run A 9.0 h; `--builds 100` → 10.2 h; `--books 5` → Run C 34.8 h
(and the break-even falls to 94 E4.13 cards). **The live risk is E4.13:** E1.7 sets its size; E1.MC re-measures
Run C with E1.7's mechanism count, and more than 101 mechanism cards stops Run C's launch.

## 2. The measured cost of one unit

| Unit | Cost | Command | Cold/warm, busy |
|---|---|---|---|
| One PCGen export (value `.txt`) | **45.0 s** | `eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"; bash scripts/pcgen-run-character.sh -c "$PCGEN_REPO_DIR/code/testsuite/PCGfiles/pf_Cleric.pcg" -e <pf.ftl as run.sh builds it> -o <scratch>/pf_Cleric.txt`, timed with `date +%s.%N` before and after | gradle warm (configuration cache); **busy**: 3 cargo processes, load 24.7 |
| One PCGen PDF sheet | **61.2 s** | the same with `-e outputsheets/<DEFAULT.PDF>` (as `run.sh` resolves it) | warm; **busy**: 3 cargo, load 26.8 |
| One character in PCGen (E1.4, E1.5) | **106.2 s** = 45.0 + 61.2 | sum of the two rows | busy |
| One import comparison | **1.31 s** = 9.18 s / 7 exports (run time only; the test binary's build is inside the card's cargo cost) | `awk '/Running/{r=$0} /test result:/{print r" \|\| "$0}' /tmp/codex-verify-ATcQKo/ingest-full.log \| grep pcg_import_parity` → `1 passed … finished in 9.18s` | warm; busy (E0.4's run, r1 live) |
| One full suite (verify.sh root-lib, root-full, ingest-full, desktop, frontend-install, frontend-test) | **2181 s = 36.4 min** | `stat -c '%n %w %y' /tmp/codex-verify-ATcQKo/*`: root-lib born 16:01:00 → frontend-test last written 16:37:21, at `0db105f7f8` (E0.4) | warm target dir; **busy** (r1 lanes live) |
| One book | **1.5 – 2 h, ESTIMATE** (not measured in STC-45; priced at 2 h) | `sed -n 44p artifacts/e13-cost-calibration.md` (SD-28 E13, `ultimate_campaign`, 2026-08-03: "roughly 1.5-2 hours", tooling overhead subtracted) | that book entered an existing pipeline; E4.10 builds STC-45's path first and is priced as its own card. E4.11 is the first STC-45 measurement and replaces this figure |
| One publish (E7.5's watch) | **3475 s = 57.9 min** | `gh run list -w publish-tester-release.yml -L 1 --json createdAt,updatedAt` → run 176, 14:10:59Z → 15:08:54Z | n/a |

### The cost of one card (measured in r1)

Wall time = the card's first receipt commit minus the previous completion in its lane (or r1's start). It
includes the wait for a cargo slot or a token; lanes are serial, so that is the real price.

| Cargo class | n | Median | Max | Cards |
|---|---|---|---|---|
| `no` | 11 | **13.9 min** | 32.5 min | C1, E0.1, E0.2, E0.3, E0.5, E0.6, E0.8, E0.9, E1.1, E5.1, E5.2 |
| `1` | 6 | **85.9 min** | 142.1 min | E0.7, E0.10, E3.1, E3.2, E6.1, E8.1 |
| `all` | 1 | **130.9 min** | 130.9 min | E0.4 (holds one full suite) |

Command: the defaults command, the per-card table and the three `cargo …:` lines. Second implementation for one
row: `a=$(git log --reverse --format=%ct -- artifacts/epic_0/E0.8_cycle_receipt.md | head -1); b=$(… E0.9 …); echo $((b-a))` → 1198 s = 20.0 min, equal to the script's E0.9 row.

**How a card is priced:** its cargo class's median; plus 106.2 s per character on E1.4 (186) and E1.5 (1); plus
1.31 s per character on E1.7; plus 2 h per book on E4.11; plus one publish on E7.5. A `fable` card is priced as
an `opus` card (no `fable` card has completed yet).

## 3. Per run: the cards and what dominates

- **Run A** — C2, E0.P, E0.MC (lane main); E1.2 – E1.7, E1.MC (lane tests). Lane tests dominates: 7 cards, and
  E1.4's 186 characters × 106.2 s = 5.5 h of PCGen.
- **Run B** — E2.1 – E2.MC (engine, 11), E3.3 – E3.MC (gear, 7), E5.3 – E5.MC (editor, 5), E8.2 – E8.MC (spells, 9).
  The cargo semaphore dominates (21.6 h of slot time / 3 > the longest lane at 16.5 h): 31 of the 32 cards need
  a slot (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$10); gsub(/ /,"",$5); gsub(/ /,"",$8); if ($10=="B" && $5!="complete") {n++; if ($8!="no") c++}} END{print c" of "n}' kanban.md`).
- **Run C** — E4.1 – E4.MC (import, 14 + E4.13's discovered cards), E6.2 – E6.MC (systems, 9). Lane import
  dominates: 14 cargo cards and two books.
- **Run D** — E7.1 – E7.5 (main). E7.1's `verify.sh --release` (priced as one `all` card, which holds one full
  suite) and E7.5's publish.

## 4. What this plan does not cover

- **The `all` class rests on one card (E0.4).** Seven MCs and E7.1 are priced from it; E0.MC is the second
  sample. `verify.sh --release` runs more stages than E0.4's six; E7.1 may cost more.
- **The `1` class has 6 samples, three of which waited on slots** (E0.7, E3.2, E8.1 > 100 min). The median
  includes that wait, which is correct while the box runs three cargo lanes, and overstates a quiet box.
- **Unit timings are one sample each on a busy box** (3 cargo processes, load ≈ 25). No cold-cache timing.
- **The book figure is an estimate from another bundle**, not a measurement: STC-45's first book (E4.11) is.
- **E1.3's character count is an upper bound** (186 class files; prestige, NPC and monster classes are not yet
  removed). The 1.5 rule triggers only on a larger number.
- **E4.13's population is unknown** until E1.7; the projection prices 0 discovered cards and names the break-even.
- **Operator questions** (E1.7's rule rows, the open `progress.md` blockers on E5.3 and E8.2) are not priced: a
  card waiting on an operator ruling has no wall-time model.
- **Retries** (`partial` / `declined` re-dispatches, up to 2) are not priced beyond what r1's medians already hold.
