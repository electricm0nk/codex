# PCGen import retrospective — STC-47 (tranche-47)

Written 2026-12-13 as a draft while the tail's full run was still going; its figures, the close-out, the review and
the closed board were filled after the board close, each from its command (section 1). **Final for E7.1** on
2026-12-13: section 4a adds the tail and the closure, read against the tail's triage, close-out and review
(`$P/artifacts/tail/triage-run-5.md`, `closeout-run-5.md`, `review-run-5.md`).

**Package:** `docs/stc/stc-47-pcgen-import/`. **Branches:** `tranche-47` (the package and its record) and
`stc47/batch1` (the code of batches 1 to 4 and the tail). First package commit `b7de7a56a5` (2026-12-06,
`git log --reverse --format='%h %ad' --date=short -- docs/stc/stc-47-pcgen-import | head -1`).
**Sources:** `python3 scripts/retro.py summary --since 2026-12-06 --json` (the launch date, `progress.md` front
matter), the repo event files `docs/retro/events/stc47*.jsonl`, the batch event files outside the repo
(`/home/ubuntu/cargo-target/stc47-handoff/*/retro/*.jsonl`), the run rows of `progress.md`, `decisions.md`
§7.10 to §7.14, and the triage, review and close-out of each batch (`artifacts/batch_1` to `batch_4`, `artifacts/tail`).

Every figure carries its command. In the commands, `P=docs/stc/stc-47-pcgen-import` and
`H=/home/ubuntu/cargo-target/stc47-handoff`. A figure with no command is marked an estimate.

## 0. How to re-derive the figures

```bash
python3 scripts/retro.py summary --since 2026-12-06 --json     # the whole log since the launch day, every package
# this package's events in the repo log (the per-card pipeline writes them):
python3 - <<'PY'
import json, glob, collections
ev = [json.loads(l) for f in sorted(glob.glob('docs/retro/events/**/stc47*.jsonl', recursive=True)) for l in open(f) if l.strip()]
print(len(ev), collections.Counter(e['type'] for e in ev))
print(collections.Counter(e.get('recurrence_key') for e in ev if e['type'] == 'incident').most_common())
print(sorted(collections.Counter(e['ts'][:10] for e in ev).items()))
PY
# the batches' events, OUTSIDE the repo log (the batch scripts wrote them in the handoff folder):
python3 - <<'PY'
import json, glob, collections
ev = [(f.split('/')[-3], json.loads(l)) for f in sorted(glob.glob('/home/ubuntu/cargo-target/stc47-handoff/*/retro/*.jsonl')) for l in open(f) if l.strip()]
print(len(ev), collections.Counter(e['type'] for _, e in ev), collections.Counter(b for b, _ in ev))
print(collections.Counter(e.get('recurrence_key') for _, e in ev if e['type'] == 'incident').most_common())
PY
```

The selector of the repo events is the file name, not a date: STC-45, STC-46 and STC-47 ran on the same days.

## 1. Raw tally

| Figure | Value | Command |
|---|---|---|
| Whole log since 2026-12-06, every package | 369 events: verification 141, incident 131, correction 69, rework 16, resolution 8, deferral 4; 109 shards, 0 invalid lines | `retro.py summary --since 2026-12-06 --json`, keys `events.by_type`, `log` |
| Of those, this package's actors (`stc47*`) | 100 | the same, `sum` of `events.by_actor` over keys starting `stc47` |
| Verify runs in the whole log | 141 runs, 5 failed (fail rate 0.0355) | the same, key `verification` |
| Repo event files of this package | 32 files, 100 events | section 0, first Python |
| Repo events by type | incident 46, correction 30, rework 11, verification 8, resolution 4, deferral 1 | the same |
| Repo events by day | 2026-12-06 1, 12-07 59, 12-09 23, 12-10 17 | the same, third line; **no repo event after 2026-12-10** |
| Batch events outside the repo | 31 files, 59 events: incident 24, correction 20, deferral 13, verification 2 | section 0, second Python, run 2026-12-13 after the tail |
| Batch events by folder | batch1 6, batch2 18, batch3 22, batch4 7, tail 6 | the same |
| Difference rows | 10298 at the start; 2290, 1217, 686, 504 after full runs 1 to 4; 436 after the tail's lists | `awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' $P/artifacts/<batch>/after-run-<n>-mechanism-counts.tsv` for batch_1/1 to batch_4/4 and tail/5; `cat tests/fixtures/pcg_characters/difference-count.txt` -> 436 at the close (`3dc9117b4c`) |
| Mechanisms with rows | 50 after run 1; 31 after the tail's lists | `awk -F'\t' '!/^#/&&!/^mechanism/&&$3>0{n++} END{print n}' $P/artifacts/batch_1/after-run-1-mechanism-counts.tsv` (and `tail/after-run-5-mechanism-counts.tsv` -> 31); at the close `awk -F'\t' 'NR>1{print $5}' $P/artifacts/epic_0/difference-table.tsv \| sort -u \| awk 'END{print NR}'` -> 31 |
| Full runs (`verify.sh --full`), seconds | run 1 17871 (box), run 2 25624 (box), run 3 20229 (guest test-01), run 4 18675 (guest test-01), run 5 20521 (guest test-01, the tail) | `grep -n 'Duration\|seconds' $P/artifacts/batch_*/integration-report*.md $P/artifacts/tail/integration-report-5.md` |
| Stages green per full run | run 1 46 of 53, run 2 47, run 3 48, run 4 51 (52 after the close-out), run 5 52 (`preflight-disk` red on the guest's disk); 53 of 53 at `3dc9117b4c` by carry-forward: 45 from run 5 at `136a666f8e`, 8 rerun at `3dc9117b4c` | `grep -E '^    (PASS\|FAIL)'` as cited in each integration report; `$P/artifacts/batch_4/triage-run-4.md` §0; `$P/artifacts/tail/triage-run-5.md` §0, §1 |
| Review findings (all, high) | run 1 13, 3; run 2 9, 0; run 3 11, 4; run 4 12, 3; the tail 6, 1 (T-1 to T-6, all moved to STC-48 R11) | `awk '/^### [A-Z][0-9-]*[0-9] \(/{n++} /^### [A-Z][0-9-]*[0-9] \(high/{h++} END{print n+0,h+0}' $P/artifacts/batch_<n>/review-run-<n>.md` (the tail: `$P/artifacts/tail/review-run-5.md`) |
| Board | 19 of 59 complete, 40 todo on `stc47/batch1`; after the board close (2026-12-13, `decisions.md` §7.15) complete 53, todo 6 (E7.1 to E7.6), 19 of the 53 moved to STC-48 | `awk -F'\|' '$2~/[A-Z]/&&$2!~/ID/{gsub(/ /,"",$5);s[$5]++} END{for(k in s)print k,s[k]}' $P/kanban.md` on `tranche-47` |
| Board before the batches | 13 of 58 at the pause (2026-12-07); 18 of 58 on 2026-12-10 | `progress.md` `## Pause`; `decisions.md` §7.10 |
| Commits in the package since launch | 604 at `983a4e832f`; 426 on `tranche-47` past `origin/develop` at `b7b8e5cb2c` (the board close; the closing doc commits after it add to it) | `git rev-list --count b7de7a56a5..origin/stc47/batch1`; `git rev-list --count origin/develop..b7b8e5cb2c` |
| Days | 8 (2026-12-06 to 2026-12-13, the board close) | first package commit date; the board close's commit date (`git log -1 --format=%ad --date=short b7b8e5cb2c`) |

Incidents by family, the two logs together (keys joined by their first words; section 0):

| Family | Repo log | Outside the repo | What it is |
|---|---|---|---|
| disk (`guest-disk-full`, `disk-full`) | 12 (8 + 4) | 3 | a guest or the box ran out of disk mid-build; the tail's full run first found test-01 at 14G free, below the 20G floor |
| closure list and fence (`fence-*`, `files-you-own-*`, `token-*`) | 20 | 0 | a card wrote outside its list, or the listing script missed or copied a path |
| the test door (`duplicate-door-run`, `wrong-tree-door-run`, `run-tests-door-cwd`, `test-door-cwd-and-env`, `guest-*`, `door-lock-*`) | 3 | 6 | a door run from the wrong tree or folder, a lock shorter than a full run, a guest log out of reach |
| cargo limit (`cargo-*`, `two-cargo-one-lane`) | 1 | 3 | a local cargo start with 3 already running; one 2400 s slot wait |
| name and package guards | 5 | 1 | a guarded word or a package path in new work |
| the ruled-row ledger (`ruled-rows-*`) | 0 | 2 | a re-run dropped earlier ruled rows; stale ruled rows were kept |
| self-matching waits (`pgrep`, `pkill`) | 0 | 2 | a wait loop that matched itself |

The family split is by key name (section 0, the `most_common()` lines); the grouping is the author's reading.

## 2. What the data says

1. **The per-card pipeline closed 18 cards in 4 days; the batches moved 9862 rows in 4 days.** Before 2026-12-10
   each card took a lane, a token, its own full regression and a refuter round. The board went 13 of 58 at the pause
   to 18 of 58 on 2026-12-10, 4 cards in about 24 h (`decisions.md` §7.10). From 2026-12-10 the work ran by file in
   batches with one full run each: 10298 -> 436 rows (section 1) and 1 more card complete (19 of 59).
2. **The repo log stops on 2026-12-10.** All 100 repo events are from 2026-12-06 to 2026-12-10 (section 1). The
   batch scripts wrote their 56 events in the handoff folder, outside the repo. `retro.py summary` does not see them:
   the summary of this package is the summary of the pipeline that was stopped, not of the work that moved the rows.
3. **Disk is again the largest incident family** (15 across both logs). A control exists for the box
   (`preflight-disk`); the door sends a run to a guest without the same check, and it fired at the tail's full run.
4. **Unit tests per packet did not see the regressions the reviews found.** 7 high findings in runs 3 and 4
   (section 1) were confirmed on committed characters, after each packet's own tests passed. Section 4 names them.
5. **A row count is the wrong unit for a cause.** Run 4 added 89 rows, 84 of them from one cause, a second load
   figure (`$P/artifacts/batch_4/triage-run-4.md` §2.2). The classifier filed them under three other mechanisms
   (`review-run-4.md` R4-1). The tail's one fix closed 68 rows and changed 2 (`$P/artifacts/tail/triage-run-5.md`
   §0: the merge record's "70" counted the 2 changed pf_Rogue Disable Device rows as closed; 504 - 436 = 68).
6. **A full run is about 5 to 7 hours and nothing shortened it.** 17871 to 25624 s per run (section 1). One run per
   batch was the right count; four batches meant four of them plus a close-out each.

## 3. What worked

- **The operator's step back (`decisions.md` §7.10, §7.11).** The read-only scan classed 69 mechanisms and 10298
  rows by how they close (33 by a shared mechanism, 17 by data, 16 by hand code, 2 by a ruling, 1 built;
  `awk -F'\t' 'NR>1{c[$5]++;r[$5]+=$3} END{for(k in c)print k,c[k],r[k]}' $P/artifacts/batch_1/plan-class.tsv`).
  Batch 1 alone took the table from 10298 to 2290.
- **Packets by file, one writer per file.** No token locks, no merge conflict in the tail's merges
  (`$H/tail/merge-tail.md` §1: four merges, all clean).
- **One full run per batch, then a triage that names each failed line "moved pin" or "defect".** Run 1: 193 failed
  lines = 130 moved pins + 63 defects (`progress.md`, batch 1 result). The pin-only close-out from run 3 re-ran only
  the failed stages.
- **An adversarial review of each batch diff.** 45 findings in four reviews, 10 high (section 1). Every high finding
  was a wrong number on the sheet that the suite passed.
- **Moving the full run to a guest.** From run 3 the full run went through the door with no guest override and ran
  on test-01 (`$P/artifacts/batch_3/integration-report-3.md` §2); the box kept its cargo slots for the packets.
- **Counting before applying a wide ruling.** D-49 carried a limit of 20 names; the count (62) stopped it before the
  code changed every lookup (section 4).

## 4. What did not work

- **The per-card pipeline, 2026-12-06 to 2026-12-10.** Ten Workflow run rows (A1 to A5, B1 to B5, `progress.md` run
  table) and a full regression per card. Both sends of run A3 stopped in 7 s: the board reader
  returned 0 rows. Runs B4 and B5 ran side by side and a card stopped on a build slot of the
  other run (`progress.md`, run B5). The operator stopped it: "Doing a full regression test on each cause seems
  like overkill" (`decisions.md` §7.10).
- **Full runs 1 and 2 ran on the box by a lead rule.** Both used an empty guest list
  (`grep -n 'RUN_TESTS_GUESTS= bash scripts/verify.sh --full' $P/artifacts/batch_1/integration-report.md $P/artifacts/batch_2/integration-report-2.md`),
  under the dispatch's LOCAL-ONLY rule for a run that keeps a `PCG_PARITY_OUT` folder
  (`grep -n 'LOCAL-ONLY RUNS' $P/workflow-instruction.md`). Run 2 took 25624 s here and held cargo slots the packets
  needed. Run 3, with no override on a guest, took 20229 s. The rule was written for a sample read, not for a full run.
- **Regressions the packets' unit tests could not see.**
  - R3-1 (`review-run-3.md`): class AC bonuses were added whatever the character wore. The shortcut line said no
    armour-weight reader existed; the corpus path already held the worn armour.
  - R4-1 (`review-run-4.md`): two loads on one sheet. The engine weighed gear with no copy sizes, pieces, overrides,
    container factors or created items, so skills, max Dex and AC read a medium load while the sheet printed a light
    one. The packet's test called the engine load on a Medium character with no sets file.
  - R4-2: a carried or stowed item counted as worn on every carried weapon line. The tests put the weapon in hand.
  - R4-3: the class AC gate misread named armour (29 records with no `Armor` or `Shield` tag read as nothing worn).
  Each passed its packet's unit tests and its crate build; each was a shared reader that a sheet-level test on a
  committed character shows at once.
- **The lookup-order ruling had to be narrowed.** D-49 (2026-12-12): for one record name in two books, the newest
  printing wins. The count gave 62 names that change a number (102 by a second predicate that counts every numeric
  leaf; both are right for their own predicate, `triage-run-4.md` §0), over its limit of 20. D-51 (2026-12-13) narrowed
  it to feats: 1 name moves a number; 61 go to STC-48 as one card. The tail then found a second index that must be a
  twin of the lookup (7 names kept the older printing) and 21 names where a variant printing wins over the original,
  which needs a ruling (`$H/tail/merge-tail.md` §2, §4). The ruling was written before the count; the count is what
  decided it.
- **The guest lock limit is shorter than a full run.** The door's `RUN_TESTS_LOCK_LIMIT` is 14400 s; runs 3 and 4 held
  test-01 for 20229 s and 18675 s. After 4 h the lock reads as stale to another caller, who could share the guest
  mid-run. It fired twice (`guest-lock-shorter-than-full-run`, `door-lock-limit-shorter-than-full-run`, section 0). The
  tail added a door heartbeat (`$H/tail/merge-tail.md` §1, t-C); review 4 found that a heartbeat can hold a lock
  forever (R4-9, low, moved to STC-48).
- **The difference count did not reach 0.** 436 rows in 31 mechanisms after the tail's lists (section 1). The rows go to STC-48 by `decisions.md` §7.13 and §7.14, with the review findings the tail did not fix
  and every check outside the suite that exits non-zero.
- **The two-load cause landed in a batch and was found by the review, not the triage.** The triage of run 4 named the
  84 new rows by shape; the review traced them to a shortcut line (`review-run-4.md` R4-1, "the cause
  integration-report-4 §1 left untraced").
- **Events written outside the repo log** (section 2, item 2). A recurrence the summary cannot see is not acted on.

## 4a. The tail and the closure (2026-12-12 to 2026-12-13)

- **The tail.** Three packets (t-A, t-B, t-C) merged clean into `stc47/batch1` (`$P/artifacts/tail/merge-run-5.md`
  §1), plus one fix outside the packets: Recompute reads the load the sheet prints (R4-1). Full run 5 ran 20521 s on
  guest test-01 at `136a666f8e`: 0 failed tests of 439 result lines
  (`cat $H/tail/verify-logs/*.log | awk '/test result: FAILED/{f++} /test result:/{t++} END{print f+0, t}'` -> `0 439`),
  52 of 53 stages green. The close-out raised five floors to the measured counts (none lowered) at `3dc9117b4c`.
- **The rows: 504 -> 436, all 68 real closure.** No row went into a ruled ledger, none was renamed, none is new
  (`$P/artifacts/tail/triage-run-5.md` §2.1, the fate join). One cause closed them: one carried load for the whole
  sheet. `cat tests/fixtures/pcg_characters/difference-count.txt` -> 436 at the close.
- **The move to STC-48.** Operator rulings §7.13 (2026-12-12, batch 5 moves) and §7.14 (2026-12-13, every remaining
  issue may move; only a failure that stops the merge or the three-system build is fixed here), with the lead's §7.15
  on how a moved card is written. The 436 rows went as packets R1 to R7 (`awk -f part.awk` over the table: R1 39, R2
  140, R3 84, R4 35, R5 16, R6 14, R7 108, no `UNASSIGNED`); the 61 names of D-51 as R8; the open review-4 findings
  as R9; the tail's run gaps as R10; the tail review's 6 findings (T-1 high) as R11 (`$P/forward-scope-register.md`
  §8; `docs/stc/stc-48-intake.md` item 4). The board closed 53 of 59: 13 cards complete on their own acceptance, 19
  complete as moved, E7.1 to E7.6 open (`progress.md`, the board close).
- **The guest disk incident.** Run 5's one red stage was `preflight-disk`: test-01 had 14G free against a 20G floor.
  `scripts/reclaim.sh` (dry run) would have freed 1.3KB; it does not scan `~/cargo-target`, where 53G sat in the build
  folders of trees already merged. One door call removed three of them (`/` 15G -> 44G free), the stage passed on
  rerun, and the 8 text stages were rerun at `3dc9117b4c` (`$P/artifacts/tail/closeout-run-5.md` §1, §3). It is the
  disk family again (section 1): a check existed (`preflight-disk`) and caught it, but nothing freed the space by itself.
  The reclaim gap is an R10 line.
- **The UI smoke rows.** `import-errors-section`, `import-report-decline` and `load-restore-starter-characters` were not
  run in the tail: the door sent them to test-01, the app built, and `Xvfb did not come up` (`which Xvfb xvfb-run` on
  the guest printed nothing; retro incident `ui-smoke-guest-no-xvfb`). E7.1 ran them once on this box, which has
  `/usr/bin/Xvfb`, by the lead's order: all three rows `not-run` again. The app built (13 min, from a cold dev build) and launched under Xvfb, but no UI
  probe report arrived within 180000 ms (`run.mjs: app launched but no UI probe report arrived`), so no row ran.
  The launch log shows a second fault: the seventh starter, the imported one, did not seed in the fresh data root
  (`Failed to seed default character: ... did not compute`, three gear modifier warnings: a material and two weapon
  special abilities "not offered" on their base items); the root held 6 characters at the end. The rows and that
  seeding fault are STC-48 packet R10. Log: `/home/ubuntu/cargo-target/stc47-handoff/closure/ui-smoke.log` and
  `ui-smoke-tauri-dev.log` there (outside the repo).
- **Green at one head by carry-forward, not by one run.** 53 of 53 stages at `3dc9117b4c`: 45 from run 5 at
  `136a666f8e`, 8 rerun there; only docs and floors changed between (`git diff --name-only 136a666f8e 3dc9117b4c`).
  The floors pass by arithmetic at the new head, not by a run (`triage-run-5.md` §1).

## 5. Changes for the next package

1. **Plan by file from day one.** Start with the read-only scan of mechanisms and class each by how it closes; open
   packets by file, one writer per file; one full run per batch. No per-card full regression.
2. **The full run goes to a guest.** A local-only rule names the commands it is for; a full run is not one of them.
   Where a run must keep an output folder, the door copies it back.
3. **The door's lock outlives the longest full run.** Set the limit from the slowest recorded run (25624 s), and give
   the heartbeat its own end (R4-9). Check guest disk before sending a full run, as `preflight-disk` does on the box.
4. **A packet that changes a shared reader adds one sheet-level test on a committed character.** Load, worn state and
   armour weight are read by many lines; a unit test on a synthetic Medium character does not reach them (R4-1 to R4-3).
5. **Count before ruling.** A ruling that changes which record a name resolves to is written after the count of names
   whose number moves, with both predicates stated.
6. **Batch events go into the repo log.** The batch script, or the lead's merge of the batch, copies
   `$H/<batch>/retro/*.jsonl` into `docs/retro/events/`, so `retro.py summary` counts them.
7. **Set the row target with its stop.** "0 rows or only ruled rows" was not reachable in the time; the operator moved
   the rest twice (§7.13, §7.14). The next package names, at launch, the batch count after which the rest moves.

## 6. Not covered

- **The defects the tail review found (T-1 to T-6)** are named in section 4a only as packet R11; they were not
  fixed here and are not analysed here (`$P/artifacts/tail/review-run-5.md` §2).
- **`verify.sh --release` and the local sample reads.** Not run when this page was written (`triage-run-5.md` §5);
  the sample reads need a folder the box does not have (R10).
- **E7.1's sweep, and E7.4 to E7.6.** The sweep, the graph, the PR, the merge, the publish and the push into the next
  trees come after this page.
- **Cost in tokens and money.** Nothing in either log records it.
- **Events under another actor name.** Only files named `stc47*` in the repo log, and the handoff folder's
  `*/retro/*.jsonl`, were read. Folders of runs A and B in the handoff folder were not searched for events.
- **The incident families** are a grouping by key name; the keys are free text.
- **The contents of the STC-48 epic.** That list is the tail's; this page names only its sources.
