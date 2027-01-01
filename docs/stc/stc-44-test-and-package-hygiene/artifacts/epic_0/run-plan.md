**Run A: 3.37 days projected. Run B: 1.65 days projected. No projection is past 7 days. (Re-projected 2026-12-01 with E1.9's measured sweep `S1` = 1.80 h; E0.4's figures were 3.16 and 1.57 days at the estimated 1.54 h.) (If the operator declines E1.9, the same figures are 5.59 and 2.49 days, also under 7.)**

# STC-44 run plan (E0.4)

Written 2026-12-01 on `stc44/main` rebased onto `origin/tranche-44` `43941d5b43`. Every figure below is
measured (with its command) or marked **EST**. The arithmetic is in `E0.4/projection.py`, which reads
nothing and prints every row of the tables below: `python3 artifacts/epic_0/E0.4/projection.py`. A second
implementation of the run totals, awk over the printed card rows, agrees to 0.03 h (receipt "Figures").
Days are wall-clock days of 24 h: the workflow runs around the clock. **Operator gates are not in the
totals.** E0.G and E3.G each add their own wait to Run A.

## 1. The populations

| Population | Value | Command |
|---|---:|---|
| E3 test units (verdict rows E3.1 must write) | 1,369 | `python3 scripts/test_inventory.py census \| awk 'END{print NR}'` (E0.2 recorded 1,364; +5 Python test files added by E0.1 – E0.3 and E2.1) |
| … lines in those units | 611,161 (mean 446.4) | `python3 scripts/test_inventory.py census \| awk -F'\t' '{print $1}' \| xargs wc -l \| awk '$2!="total"{s+=$1} END{print s}'` |
| E3.4 file renames, `tests/` folders | 309 | `content-unit-inventory.md §2` row 1 |
| E3.4 file renames, outside `tests/` | 11 | `content-unit-inventory.md §2` row 2 |
| E3.4 functions named `sd<n>_` | 19 | `content-unit-inventory.md §2` row 3 |
| E3.4 root test programs to group | 292 | `ls tests/*.rs \| awk 'END{print NR}'` |
| E3.4 files whose text names one of the 309 stems | 383 (918 occurrences, 223 of 309 stems referenced) | `python3 E0.4/fanout.py` (receipt) |
| E4 guard total, counted | 4,375 | `python3 scripts/package_name_guard.py` (E0.3 recorded 4,381; −6 from E2.1's renamed variable) |
| … file_or_folder_name | 577 hits · 577 names | same; distinct and files by `awk -F'\t' 'NR>1 && $3!="comment"'` over `--hits` (receipt) |
| … test_or_function_name | 35 hits · 10 tokens · 9 files | same |
| … other_identifier | 251 hits · 13 tokens · 107 files | same |
| … string_or_data | 3,340 hits · 71 tokens · 997 files | same |
| … package_path_read | 172 hits · 84 paths · 93 files | same |
| E4.4 folders to move | 34 | `ls -d docs/release/S[D]-* \| awk 'END{print NR}'` |

Overlap: E3.4 renames the 309 + 11 files first, so E4.3's file_or_folder_name population is what is left of
577 after E3.4. That number is known only after E3.4. This plan does not subtract it: E4.3 is sized on
string_or_data, which dominates.

## 2. Cost per unit (measured at n = 1 to 3)

| Unit | Measured | n | How | Planning value |
|---|---|---:|---|---|
| One sweep today, root + desktop, cold, in sequence (`S0`) | 4.69 h | 1 each | E0.1: 461.7 + 11,813.3 + 437.0 + 4,168.9 s | — |
| One sweep at CI's test profile (`S1`) | 1.80 h | 1 (root), 2 (desktop) | **Measured by E1.9**, profile from `.cargo/config.toml`, cold, quiet (`pgrep -x cargo` > 1 in 0 of 79 load samples): root 541.2 + 4,164.6 s (`artifacts/epic_1/E1.9/root-run4.json`), desktop 728.8 + 1,049.8 s (`desktop-run2.json`; run 1: 741.9 + 1,053.1). `python3 -c "print((541.17+4164.59+728.753+1049.765)/3600)"` → 1.80. Replaces E0.4's 1.54 h (root from E0.1's env-var run 430.6 + 3,457.9 s; desktop EST 437.0 + 1,220.3 s): the root run is 706.7 s (20.4 %) longer than E0.1's env-var run on the same 8,890 tests (E1.9 receipt). E1.9's three busy root runs are not used | 1.80 h |
| Card overhead, no cargo | 0.29 h | 1 | E0.3: run handle `403819edb4` 11:27:07 → receipt commit `c7fbe4c5af` 11:44:18 = 1,031 s, the longest of 4 no-cargo cards (C1 91 s, C2 242 s, E0.2 410 s) | 0.29 h |
| Card overhead, with cargo | 1.80 h | 1 | E0.1: 13:56:13 → 01:53:15 = 43,022 s wall, less its 36,532 s of timed cargo (sum of the 5 local runs) = 6,490 s | 1.80 h |
| One verdict (read, decide, write the row) | 11.7 s | 3 | 3 rows, seed 44 (`random.Random(44).sample` over the census): 06:56:55Z → 06:57:30Z = 35 s. Rows in `E0.4/verdict-sample.tsv` | **117 s (EST ×10)**: the sample did not chase MERGE partners or SLOW timings |
| One scripted rename wave, apply | 146.3 s | 1 | the 309-file map, `git mv` + reference rewrite in a throwaway clone: 309 renamed, 383 rewritten, 0 duplicate targets, `real 2m26.319s` | 146 s + one sweep `S` + 0.29 h review |
| One guard class, map | 12 s for 35 hits | 1 | test_or_function_name, the smallest class: 07:03:08Z → 07:03:20Z. Map in `E0.4/guard-class-sample-map.tsv`. 13 of 35 hits are tests that read a package folder: they go to E4.2 / E3.G, not to a rename | strings and data are sized per file at 117 s (EST), sharded |
| One guard run | 17.4 s | 1 | `time python3 scripts/package_name_guard.py` | — |

**Defaults used (§12 style):** E3.1 shards of 40 units (35 shards); 6 read-only agents at once (6 rounds);
E3.2's population = 1 in 3 rows DELETE or MERGE (the sample: 1 MERGE of 3) = 456, plus 5 % of KEEP = 502;
a MERGE edit costs 3 verdicts; E3.4 = one before-sweep and 4 waves (test files; in-`src` names; grouping;
one repair wave for grouped tests that interfere, R-8). **EST** inputs: frontend tests 0.25 h; the non-cargo
stages of `verify.sh` 0.5 h; the link checker 1.0 h; graphify 0.5 h, PR CI 0.75 h, the 3-OS publish 1.0 h.

## 3. The plan, card by card (with E1.9; sweep `S` = `S1` = 1.80 h, measured)

Run A, critical path. The `ci` lane (E1.6 – E1.8, 3 short cards) runs beside the `speed` lane and is shorter.

| Card | Arithmetic | Hours |
|---|---|---:|
| E0.4 | this card | 0.50 |
| E1.9 | 1.80 + S1 (before = E0.1) | 3.60 |
| E1.10 | 1.80 + 2 × (54.8 + 1,049.8) s, desktop warm before and after (run: E1.9's measured 1,049.8 s, was EST 1,220.3; warm build 54.8 s is E0.1's at the old profile) | 2.42 |
| E1.1 | 1.80 + 2 × S | 5.41 |
| E1.2 | 1.80 + 2 × S | 5.41 |
| E1.3 | 1.80 + 2 × (S + 0.5) | 6.41 |
| E1.4 | 1.80 + 2 × S | 5.41 |
| E1.5 | 1.80 + S | 3.60 |
| E1.MC | 1.80 + S + 0.25 | 3.85 |
| E3.1 | 6 rounds × (0.29 + 40 × 117 s) + 0.29 | 9.78 |
| E3.2 | 0.29 + 502 × 117 s / 6 | 3.00 |
| E3.3 | 1.80 + 2 × S + 456 × 3 × 11.7 s | 9.84 |
| E3.4 | 1.80 + S + 4 × (146 s + S + 0.29) | 12.12 |
| E3.5 | 1.80 + S | 3.60 |
| E3.6 | 1.80 + 0.29 | 2.09 |
| E3.MC | 1.80 + S + 0.25 | 3.85 |
| **Run A** | sum | **80.88 h = 3.37 days** |

Run B.

| Card | Arithmetic | Hours |
|---|---|---:|
| E4.1 | 2 × 0.29 | 0.57 |
| E4.2 | 1.80 + S + 172 × 117 s | 9.18 |
| E4.3 | 1.80 + 997 × 117 s / 6 + 3 × (146 s + S + 0.29) | 13.57 |
| E4.4 | 1.80 + 2 × 0.29 + 1.0 | 3.38 |
| E4.5 | 0.29 | 0.29 |
| E4.MC | 1.80 + S + 0.25 | 3.85 |
| E5.1 | 1.80 + S + (S + 0.5) | 5.91 |
| E5.2 | 0.29 | 0.29 |
| E5.3 | 0.29 + 0.5 + 0.75 + 1.0 | 2.54 |
| **Run B** | sum | **39.57 h = 1.65 days** |

**Without E1.9** (the operator declines it, so every sweep stays at `S0` = 4.69 h): Run A 134.07 h = 5.59 days,
Run B 59.78 h = 2.49 days. Same script, second block of its output.

## 4. Dates

Run A resumes at the E0.G reply (time `T`). Speed lane: T + 36.11 h. E3.1 and E3.2: + 12.78 h, then the
E3.G question. After the E3.G reply: + 31.50 h to the end of E3.MC. Run B starts in a clean session after the
Run A report: + 39.57 h.

Example, if E0.G is answered at 2026-12-01 18:00 (−05:00) and E3.G within the hour of its question:

| Milestone | Date (−05:00) |
|---|---|
| E1.MC complete | 2026-12-03 06:06 |
| E3.G question filed | 2026-12-03 18:53 |
| Run A ends (E3.MC) | 2026-12-05 02:23 |
| Run B ends (E5.3) | 2026-12-06 17:57 |

Each hour an operator gate waits moves every later date by an hour.

## 5. The wall-time target for DoD row 2 (D-3; the operator accepts it at E0.G)

**Target: 5,900 s, root and desktop default suites together, warm, build + run, by
`python3 scripts/test_timing.py` on a quiet box (`pgrep -x cargo` → 0); root ≤ 4,100 s and desktop ≤ 1,800 s.**

| | Baseline, warm (E0.1) | Evidence for the target | Target |
|---|---:|---|---:|
| Root | 11,193.7 s (2.3 + 11,191.4) | at CI's profile, cold: 3,888.5 s (430.6 + 3,457.9); +5 % for the run-to-run spread E0.1 saw (622 s, 5 %) = 4,082.9 | 4,100 s |
| Desktop | 4,568.9 s (54.8 + 4,514.1) | E0.4 EST at CI's profile: 1,657.3 s; +5 % = 1,740.2. **E1.9 measured, cold:** 1,778.5 s (728.8 + 1,049.8) | 1,800 s |
| Together | 15,762.6 s | | **5,900 s (37.4 % of the baseline)** |

The target rests on E1.9: E0.1 found that 84.5 % of the root gap is the test profile, which no E1.1 – E1.5
card changes. The desktop half was an estimate until E1.9 timed it: 728.8 + 1,049.8 s (E1.9 receipt).
**E1.9's quiet root run at the config profile is 541.2 + 4,164.6 s cold: its run alone is 64.6 s over the root
target of 4,100 s** (the target took E0.1's env-var run, 3,457.9 s). Warm, the build drops (E0.1: 2.3 s), so the
warm root is about 4,167 s (EST: E0.1's warm build + E1.9's cold run): E1.1 – E1.5 must take at least 67 s off the
root run for row 2 to pass. Desktop cold 1,778.5 s is under its 1,800 s.

## 6. Cards this plan adds (discovered; same commit as this file)

- **E1.9 — local tests build with CI's test profile.** E0.1's cause (opt-level 1, debuginfo off) is in no E1
  card (`technical-design.md §2` "The unknown": E0.4 adds the card). First in the `speed` lane, because every
  later sweep costs `S1` instead of `S0`: with it, Runs A and B take 73.40 h less (134.07 + 59.78 − 80.88
  − 39.57, measured `S1`; E0.4 projected 80.35 h), net of the 3.60 h E1.9 itself costs.
- **E1.10 — the desktop build script stops rebuilding in a worktree.** E0.1: `apps/desktop/src-tauri/build.rs`
  watches `../../../.git/HEAD`, which does not exist in a worktree, so `codex-desktop` recompiles on every
  `cargo test` (54.8 s warm build, 14 link calls). Second in the `speed` lane.

Card count 35 → 37. E1.1 now depends on E1.10 (was E0.G), so the speed lane is E1.9 → E1.10 → E1.1 → … → E1.MC.

## 7. Re-plan triggers (`workflow-instruction.md §12.2` item 1: more than 1.5 × a figure here)

| Figure | Here | Stop dispatch and re-plan when |
|---|---:|---|
| E3 census | 1,369 | > 2,053 |
| DELETE + MERGE after E3.1 | 456 | > 684 |
| Per-verdict cost in E3.1's first shard | 117 s | > 175 s |
| Sweep `S1` measured by E1.9 | 1.54 h (measured 1.80 h: under the trigger) | > 2.31 h |
| string_or_data files | 997 | > 1,495 |
| package_path_read hits | 172 | > 258 |

## 8. Does not cover

- **Verdict cost** is n = 3, by one agent, shallow: no MERGE partner was read in full and no SLOW time was
  measured. The plan multiplies it by 10 (EST). At the measured 11.7 s, E3.1 is 2.8 h instead of 9.8 h.
- **Desktop at CI's profile** was not timed by E0.1; E1.9 timed it (desktop 728.8 + 1,049.8 s) and the root at
  the config profile (541.2 + 4,164.6 s), one quiet cold root run (n = 1; three busy runs read 3,905.8 – 4,398.2 s run).
- **The rename wave** was applied in a throwaway clone and not built: its verify cost is `S`, not a
  measured build of renamed files. Names were mechanical placeholders (drop `sd<n>`); real names come from
  E3.1's verdict rows.
- **Card overhead** is n = 1 for each kind (E0.3; E0.1). Cards that wait for a cargo slot or the `gate` token
  wait longer; none is modelled.
- **Not sized:** operator gate waits; CI queue time; a failing sweep that needs a fix and a second sweep
  (each adds 1.80 + S to its card); E3.5's population (census-style tests are found by E3.1).
- **Lane `ci`** (E1.6 – E1.8) is not in the totals: it runs beside the speed lane and shares only the `gate`
  token, for at most one card at a time.
