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
