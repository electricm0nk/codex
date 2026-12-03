---
canonical: true
owner: stc44-e5.1
purpose: STC-44 (test and package hygiene) retrospective, grounded in the retro log, the package's progress log and its receipts, written at E5.1.
date: 2026-12-03
bundle: STC-44
branch: tranche-44
---

# STC-44 retrospective — test and package hygiene

STC-44 made the local test sweep about 16 times faster, gave every test a verdict, archived 18 tests, moved 364
slow tests to a separate tier, renamed the tests by role, built a test inventory that every PR checks, and took
every package name out of code: 34 package folders moved from `docs/release/` to `docs/stc/`, and the guard that
counts package names in code reads 0. Every number below carries the command that produced it. Commands run from
the repo root at the E5.1 commit unless a path says otherwise. `PKG=docs/stc/stc-44-test-and-package-hygiene`.

Numbers from the retro log come from

```
python3 scripts/retro.py summary --since 2026-11-30 --json
```

whose output at writing is kept in `$PKG/artifacts/epic_5/E5.1/retro-summary.json` (`generated_at`
`2026-12-03T08:09:22Z`; the log keeps growing, so a later re-run reads higher). The window starts at the package's
launch day (C0, 2026-11-30).

## 1. Raw tally

- **Board:** 38 card rows (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/' $PKG/kanban.md | awk 'END{print NR}'`). 35 at
  authoring; 3 discovered during the run: E1.9 and E1.10 (by E0.4) and E4.4a (by E4.4). At writing, 35 are
  `complete` and E5.1 – E5.3 are the closure cards
  (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ && $5 !~ /^ complete *$/' $PKG/kanban.md` → the three E5 rows only).
- **Time:** 4 calendar days, 2026-11-30 to 2026-12-03; 111 commits on the branch before E5.1
  (`git log --oneline e301d33e69..c8b23b07fe | awk 'END{print NR}'`), by day 14 / 40 / 49 / 8
  (`git log --format=%ad --date=short e301d33e69..c8b23b07fe | sort | uniq -c`). Ten workflow runs before this one
  (`awk '/^- \*\*Run [0-9]+/' $PKG/progress.md | awk 'END{print NR}'` → 10); E5.1 runs in run 11.
- **Retro events in the window:** 112 (`events.total`): verification 30, correction 33, rework 18, incident 16,
  resolution 13, deferral 1, note 1 (`events.by_type`). 82 written by agents, 30 derived (`events.by_origin`).
- **Corrections:** 33, no subject corrected twice (`corrections.repeat_subjects` = `[]`); 4 caught before
  implementation or merge (`corrections.caught_before`: implementation 3, merge 1), 4 carry a blast radius.
- **Incidents:** 16, 295 minutes lost by the incidents' own estimates (`incidents.time_lost_minutes`); 1 silent.
- **Rework:** 18. **Deferrals:** 1 filed, 1 resolved, 0 open (`deferrals.open`).
- **Verification runs logged:** 30, 2 failed (`class-census`, `frontend-typecheck`), both green later
  (`verification`).
- **Near misses:** 0 logged (`near_misses.total`).

## 2. Before / after timing (the figures DEF-1 to DEF-3 wait for)

All local figures are on this VM (24 CPUs, `jobs = 6` from `.cargo/config.toml`), measured by
`scripts/test_timing.py run <suite>` (it refuses to start unless `pgrep -x cargo` prints 0), build + run in
seconds. The suite is each workspace's default `cargo test --locked [--workspace] --no-fail-fast`.

| Suite | Before (E0.1) | After (E1.MC) | Change | Before source | After source |
|---|---:|---:|---:|---|---|
| root, warm | 11,193.7 (2.3 + 11,191.4) | **630.8** (0.9 + 629.9) | −94.4 % | `$PKG/artifacts/epic_0/E0.1/local-root-warm.json` | `$PKG/artifacts/epic_1/E1.MC/root-warm.json` |
| desktop, warm | 4,568.9 (54.8 + 4,514.1) | **346.2** (73.0 + 273.2) | −92.4 % | `E0.1/local-desktop-warm.json` | `E1.MC/desktop-warm.json` |
| together, warm | 15,762.6 | **977.0** | −93.8 % | | |
| root, cold | 12,275.0 (461.7 + 11,813.3) | 947.7 (433.8 + 513.9) at E3.MC; 848.4 (304.7 + 543.7) at E4.MC | −92.3 % / −93.1 % | `E0.1/local-root-cold.json` | `$PKG/artifacts/epic_3/E3.MC/timing-root.json`, `$PKG/artifacts/epic_4/E4.MC/timing-root.json` |
| desktop, cold | 4,605.9 (437.0 + 4,168.9) | 925.4 (719.0 + 206.4) at E3.MC | −79.9 % | `E0.1/local-desktop-cold.json` | `E3.MC/timing-desktop.json` |

Re-derive any row: `python3 -c "import json,sys;r=json.load(open(sys.argv[1]));print(r['build_seconds'],r['run_seconds'])" <file>`.
Target (operator, E0.G, 2026-12-01): 5,900 s together, root ≤ 4,100, desktop ≤ 1,800. Met with 4,923.0 s to
spare (`python3 -c "t=630.815+346.22;print(round(t,1),round(100*(t-15762.6)/15762.6,1),round(5900-t,1))"` →
`977.0 -93.8 4923.0`).

**What made the drop** (each figure from its card's receipt; rows are not additive):

| Change | Before → after | Card |
|---|---|---|
| Local test profile = the PR check's (`opt-level 1`, `debug 0`) | root run 11,813.3 → 4,164.6 s; desktop run 4,168.9 → 1,049.8 s (cold) | E1.9 |
| 364 slow tests moved to the `slow` tier (97 root, 267 desktop) | root run 4,164.6 → 513.9 s (cold) | E3.3, measured at E3.MC |
| Shared compile cache (sccache) | new tree, empty build folder, `--no-run`: root 266.7 → 185.6 s, desktop 709.3 → 436.7 s | E1.1 |
| mold linker | summed link time, cold: root 6.0 → 4.4 s, desktop 19.8 → 16.0 s; wall within noise | E1.2 |
| One warm release-check tree and build folder | second check, `--no-run`: root 191.6 → 0.2 s, desktop 542.6 → 19.9 s | E1.3 |
| Desktop `build.rs` watches the real git HEAD | warm desktop `--no-run` 52.2 → 10.3 s | E1.10 |
| PR check: two parallel jobs, docs-only PRs skip | docs-only PR 4,280 → 14 s; code PR 4,209 → 2,858 s | E1.6 |
| cargo-nextest | **rejected**: run step root 513.9 → 4,563.7 s (one process per test) | E1.4 |

The full table with each command is `$PKG/artifacts/epic_1/timing-after.md`.

**Other machines** (for DEF-1, DEF-2):

- GitHub's hosted runner, before (E0.1, run 46445725217): root build 245.3 + run 1,927.3 s; desktop 162.4 +
  1,452.5 s (`$PKG/artifacts/epic_0/E0.1/ci-root.json`, `ci-desktop.json`). After: the PR check's code-PR wall
  time 2,858 s (E1.6 receipt, PR #431, two parallel jobs). No per-suite after-figure from CI was taken.
- The sandboxed test guest (`decisions.md §18`, operator 2026-12-01), after Run A, clean clone of `5b7a75f9cd`,
  cold, 4 jobs: root 191.1 + 177.7 s, desktop 351.4 + 162.6 s, slow tier 97 + 267 passed in 29.2 min, 0
  out-of-memory lines (`$PKG/progress.md`, "Guest sweep after Run A"; from `test_timing.py run` JSON on the guest,
  which is reset and **cannot be re-read** — these are recorded figures, not re-derivable). Again at E4.MC (clean
  clone of `bd0c151331`, cold, 4 jobs): root 261.8 + 220.3 s, desktop 483.2 + 269.2 s, 8,711 and 1,522 passed,
  slow tier 97 + 267 passed (`$PKG/progress.md`, "Guest sweep at E4.MC"; same caveat).
- **Full release gate on this VM** (E5.1, `bash scripts/verify.sh` at `c8b23b07fe`, every stage including the
  slow tier, clippy and the class census): 8,872 s wall, 50 of 50 stages PASS
  (`$PKG/artifacts/epic_5/E5.1/verify.log`; duration from the derived retro event `1796294229831-stc44-e5.1-b14bd5`
  in `docs/retro/events/stc44-e5.1.jsonl`). No before-figure for the full gate exists; E0.1 timed the default suites
  only.
- **DEF-3** (`jobs = 6` and the Proxmox memory fix): untouched. Builds use 6 of 24 CPUs. Nothing in this package
  measured a higher `jobs` value on this VM; the guest's 4-job figures are a different machine.

## 3. What the data says

1. **The speed came from two configuration choices, not from the build tooling.** E0.1 named the cause before any
   change: the local suite built tests at `opt-level 0` while CI used `opt-level 1` — 8,355 s of a 9,886 s root
   gap (84.5 %, `$PKG/artifacts/epic_0/timing-baseline.md`). Adopting the profile (E1.9) and moving slow tests out
   of the default run (E3.3) account for almost all of the 93.8 %. The build cards (cache, linker, warm release
   tree) save minutes on cold and new-tree builds only. Measuring first kept Epic 1 from optimising the wrong
   step: link time, the obvious suspect, is 2 – 3 % of a cold build at `debug = 0` (E1.2).
2. **Package names in code took three runs and two operator rulings, not one card.** The guard counted 4,381
   package names in code at E0.3 (`$PKG/artifacts/epic_0/guard-baseline.json` `total`), 3,413 at E4.1's floor,
   and 0 at E4.3 run 9 (`python3 scripts/package_name_guard.py | awk '/total counted/'` → `total counted: 0`).
   E4.2 and E4.3 returned `blocked-escalated` three times (R1 – R8), answered by `decisions.md §20` – `§22`. The
   plan priced E4.3 as one card; the strings class (3,346 at baseline) needed three waves of mapped edits.
3. **Briefs were again the most-corrected artifact.** 21 of the 33 corrections name a package document, a
   dispatch prompt or a receipt as the subject (predicate: the subject matches
   `STC-44|dispatch|receipt|retrospective|content-unit|decisions|acceptance|kanban|intake|SD-43|epic-breakdown|run-plan|technical-design`,
   case-insensitive, over `corrections.by_subject` in the kept JSON). The remaining 12 are code, scripts or agent
   output (verdict shards, the guard's lexer, a fixture checker).
4. **No correction repeated and no deferral stayed open.** The one deferral (E4.4's 332 code-comment lines) became
   card E4.4a and was closed in run 10.
5. **One failure recurred: timing on a busy box.** Incident keys `timing-on-busy-box` (2) and
   `timing-run-busy-box` (2) are the same failure: another lane's cargo ran during a timing run. It cost E1.9 a
   whole re-run (run 3). `test_timing.py` refuses to start on a busy box; nothing stops another lane from starting
   during the run.
6. **`FILES YOU OWN` was still late.** `closure-check-after-first-write` (2), `files-you-own-late` (1),
   `files-you-own-fence-exit` (1) and E4.3's fence-exit incident (1): 5 incidents after E1.8 built
   `scripts/files_you_own.py`. A script that exists but is run after the first write is a warning, not a control.

## 4. What worked

- **Measure, then plan the target.** E0.1's baseline and E0.4's run plan gave the operator a number to accept
  (E0.G), and E1.MC checked against it.
- **A guard first, then the work, with a floor that may only fall.** `scripts/package_name_guard_baseline.json`
  in `verify.sh` and in the PR check made every wave of E4.3 a monotone count.
- **Scripts and map files for mechanical edits.** The 408-row test rename map, the 330-row identifier map, the
  prose and s-maps and the 34-row folder map are all committed under `$PKG/artifacts/` and re-runnable.
- **Archive, not delete** (operator, `decisions.md §16`): 18 tests moved to `archived-tests/` with inventory rows
  (`awk -F'\t' 'NR>1' archived-tests/INVENTORY.tsv | awk 'END{print NR}'` → 22: the 18 tests and the 4 E4.2
  checker rows).
- **Parallel verdict shards.** E3.1 ran 35 shards: 0.31 h of wall time against 9.78 h projected (Run A report).
- **One merge check per epic, read not repeated.** E4.MC r11 read r10's runner output instead of re-running a
  clean gate, after proving the tree differed only in `docs/`.

## 5. What did not work

- **Run count.** Eleven runs for 38 cards. Runs 6 – 9 each stopped on E4.2 / E4.3 for a ruling or a partial
  wave; run 9's E4.MC was declined because E4.4 added a card after the script was generated.
- **Cards discovered mid-run do not reach the running script.** E4.4a needed run 10.
- **Timing runs on a shared box** (section 3, item 5).
- **The closure check as a habit, not a gate** (section 3, item 6).
- **A suite figure without its scope.** E4.4a's receipt quoted root 6,883 from `cargo test --locked` without
  `--workspace`; only the `codex` package ran. E4.MC corrected it to 8,711 over 192 result lines.

## 6. Changes for the next bundle

Each is a mechanism, or says it is not one.

1. **Run `scripts/files_you_own.py` in the dispatch prefix, before the agent's first command,** and write its
   output into the card's evidence folder. A mechanism: the closure list exists before any write can happen.
2. **`test_timing.py` samples `pgrep -x cargo` during the run and marks the JSON `busy` when a sample is above 1.**
   A mechanism; not built in STC-44 (the E1.MC report names it).
3. **Price a guard-to-zero card by class, not by file.** Plan one card per hit class with its own count; the
   strings class alone was 3,346 hits. A planning rule, not a mechanism.
4. **Regenerate the workflow script when a card is discovered,** or let the script read `kanban.md` at each step.
   The second is a mechanism.
5. **A receipt's suite figure names its command and scope** (`--workspace` or not). A receipt-schema field, which
   the lead's check reads.

## 7. Not covered

- The timing figures are one run each (n = 1) on one VM; E3.MC's cold root run step (513.9 s) and E1.MC's warm one
  (629.9 s) show a spread of at least 116 s that is not modelled.
- The `slow` tier (364 tests) is not in the before/after table; it runs in `verify.sh`'s `slow` stage and the
  PR check, and was timed only on the guest.
- No macOS or Windows build was timed; CI after-figures are wall times of one PR, not per suite.
- The guard proves the absence of the listed name patterns; a package named another way (a card id alone, a date)
  is not counted.
- The retro tally is what agents logged. An event nobody wrote is not in it.
- The final-acceptance gate (E5.1) is recorded in `$PKG/artifacts/epic_5/E5.1_cycle_receipt.md`, not repeated here.

## 8. Operator conversation (2026-12-03)

The operator is satisfied with the speed result. Two findings from the operator's side, and the lead's own.

1. **Too much measurement for the tool trials (operator).** The package went in because the tests took too long.
   The lead proposed tool changes (sccache, mold) and then timed every test before and after each one. A trial
   against a sample would have answered "does this tool help" at a fraction of the cost. The operator stopped the
   full timing runs for E1.1 – E1.3 on 2026-12-01 (`$PKG/decisions.md §19`). Lead's note: the one full baseline
   (E0.1) found the real cause; the repeated full runs per tool card did not add a decision.
   **Change:** one full baseline at the start and one full run at the end. Between them, a tool trial is timed on
   a sample (one crate or one test program), and a full run is made only if the sample cannot decide.
2. **Watchers that time out or watch the wrong thing (operator; seen in other sessions in the last two weeks
   too).** The lead starts a wait on a background job; the wait ends early on a time limit or matches the wrong
   process, file or run; the lead then waits with nothing to wake it until the operator asks. **Change (a
   mechanism, not built here):** one wait helper that (a) refuses to start unless the watched thing exists (a
   pid, a run id, a file that is growing), (b) always has a time limit, and (c) at the limit prints the state and
   returns, so the lead is woken and must look. Until it exists, the lead checks the watched thing once right
   after the start and never ends a turn on a wait that has no limit.
3. **Unclear words to the operator (lead).** "Tester", "parser", and "297 programs, 8,711 tests" each cost the
   operator a question. A term is explained the first time it is used.
4. **A wrong account before the code was read (lead).** The lead said the app reads `docs/release/`; the code
   showed the path is only a label. Read the code, then explain.
5. **Lead defaults D-15 to D-24** were applied without a stop and reported after. Operator, 2026-12-03: "with reguard to the ten
   decisions and five changes - i'm good with those." The ten defaults stand, and the five changes of section 6
   are accepted.
6. **macOS and Windows builds on `develop`:** considered and declined by the operator (about 30 minutes per
   build is acceptable; the testers use the beta or stable channel). No change.
