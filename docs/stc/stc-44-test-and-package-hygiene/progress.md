---
canonical: true
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
target_version: 0.44.0
date: 2026-11-30
status: planning — no card dispatched
---

# STC-44 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 3 | 3 | C0, C1, C2 complete |
| E0 measure, guards first | 5 | 5 | complete |
| E1 faster test and release process | 11 | 11 | complete (E1.MC at `5b7a75f9cd`; Run A closed) |
| E2 operator samples | 1 | 1 | E2.1 complete |
| E3 evaluate, prune, rename, inventory | 8 | 8 | complete (E3.MC at `2f5f01ed2e`) |
| E4 code does not name packages | 6 | 0 | not started (Run B) |
| E5 closure | 3 | 0 | not started (Run B) |

Re-derive: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++} END {for (e in n) print e, n[e], c[e]+0}' kanban.md | sort`.

## Run handle

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`. The script is regenerated from
`kanban.md` before every run.)

- **Run 1** (2026-11-30): run id `wf_dafd2536-2c6`, script `artifacts/cycle_0/workflow.js` @ `da7c6ff201`, args `runTag` = r1, `done` = C0, `softAfter` = E0.1 after E2.1. Cards in reach: C1, C2, E0.1, E0.2, E0.3, E2.1, E0.4. Expected stop: E0.G (operator wait).
- **Run 2** (2026-12-01): run id `wf_f83edad5-90f`, script @ `28da7251c7`, args `runTag` = r2, `done` = C0, C1, C2, E0.1 – E0.4, E0.G, E2.1; `softAfter` = E1.9 after E3.1; `shards` = 35 × 40 over `/home/ubuntu/cargo-target/stc44-tests-shards/census.tsv` (1,369 rows). Cards in reach: E3.1, E3.2, E1.9, E1.10, E1.6, E1.7, E1.8. Expected stop: E3.G (operator wait). RED E3.1: `test -s artifacts/epic_3/verdicts.tsv` → exit 1.
- **Run 3** (2026-12-01): args `runTag` = r3, `only` = E1.9, E1.10. Reason: E1.9 came back `blocked-escalated` — its root after-timing overlapped the `ci` lane's `verify.sh --quick` cargo. No other card runs in this run, so the box is quiet (`pgrep -x cargo` → 0 at launch). Run id `wf_88c5ec64-8dd`.
- **Run 4** (2026-12-01): args `runTag` = r4, `only` = E3.3, E3.4, E3.5, E3.6, E3.MC, E1.1 – E1.5, E1.MC (the rest of Run A; `decisions.md §15`, §16, §17). Expected stop: E1.MC complete = end of Run A. Run B starts from a clean session. Run id `wf_86f27090-1a3`. The lead stopped it on 2026-12-02 after E3.MC was complete (`2f5f01ed2e`), before E1.1 wrote anything, so that the E1 cards run with the `decisions.md §19` texts.
- **Run 5** (2026-12-02): args `runTag` = r5, `only` = E1.1 – E1.5, E1.MC; script regenerated from the board at `2f5f01ed2e`. Expected stop: E1.MC complete = end of Run A. Run id `wf_e072a932-a1f`. Result: all six cards complete; Run A closed at `5b7a75f9cd`.
- **Run 6 = Run B** (2026-12-02): args `runTag` = r6, `only` = E4.1 – E4.5, E4.MC, E5.1 – E5.3; script regenerated at `da76bdba75` (prefix sources the compile cache). Started in the lead's same session after a context compaction. Expected stop: E5.3 complete. Run id `wf_17dfcea4-59c`. Result: E4.1 complete; E4.2 `blocked-escalated` on R1 and R2.
- **Run 7** (2026-12-02): args `runTag` = r7, `only` = E4.2 – E4.5, E4.MC, E5.1 – E5.3, after the operator's rulings (`decisions.md §20`). Expected stop: E5.3 complete. Run id `wf_82f04288-a35`. Result: E4.2 complete; E4.3 wave 1 done (guard 3180 → 1904), `blocked-escalated` on R3 – R8.
- **Run 8** (2026-12-02): args `runTag` = r8, `only` = E4.3 – E4.5, E4.MC, E5.1 – E5.3, with `decisions.md §21`. Expected stop: E5.3 complete. Run id `wf_cb22b8e4-f1f`. Result: E4.3 `partial` at `0e34fc9201` (guard 1904 → 675).
- **Run 9** (2026-12-02): args `runTag` = r9, `only` = E4.3 – E4.5, E4.MC, E5.1 – E5.3, with `decisions.md §22` (wave 3). Expected stop: E5.3 complete. Run id `wf_aacfecfc-bbb`. Result: E4.3, E4.4, E4.5 complete (guard 0 in every class); E4.MC declined because E4.4 added card E4.4a after the script was made.
- **Run 10** (2026-12-03): args `runTag` = r10, `only` = E4.4a, E4.MC, E5.1 – E5.3; script regenerated with E4.4a. Expected stop: E5.3 complete.
- **Run 10** result: E4.4a complete; E4.MC `partial` (its suites were still in progress when the turn ended). Run id `wf_12273576-372`.
- **Run 11** (2026-12-03): args `runTag` = r11, `only` = E4.MC, E5.1 – E5.3. Run id `wf_aba8a021-ae8`. Result: E4.MC, E5.1, E5.2 complete; E5.3 opened PR #432 with 7 of 7 checks green (`gh pr view 432 --json statusCheckRollup`).
- **Closure** (lead, 2026-12-03): `gh pr merge 432 --merge` → `5041141e96` on `develop`. `gh run view 47098845211 --json jobs`: Stamp build version, Test before publish, Publish tester release linux / macos / windows, Finalize release — all success. `Linux build check` 47098845121 and `Release tooling tests` 47098845085 success. Release `alpha-v0.44.172-5041141e` (`gh release list --limit 1`). No guest sweep at E5.1: `git diff --stat bd0c151331 5933b073b4 -- ':!docs'` prints nothing, so the E4.MC sweep covers the merged code. Not done: graphify refresh (no graph in the tree; operator decides on a re-extraction); six stale advisory values in `scripts/verify-baselines.env`.
- **Guest sweep at E4.MC** (lead, 2026-12-03, test guest, clean public clone of `bd0c151331`, cold, 4 jobs; `decisions.md §18`): root `cargo test --locked --workspace --no-fail-fast` 8711 passed, 0 failed, 166 ignored (build 261.8 s + run 220.3 s); desktop 1522 passed, 0 failed, 271 ignored (483.2 + 269.2 s); 0 `test result: FAILED` lines (awk over ` test result:` lines of `root.log`, `desktop.log`); slow tier 97 of 97 root, 267 of 267 desktop; `oom.txt` empty. Times from `test_timing.py run` JSON on the guest; the guest is not kept. Not covered: frontend tests, `verify.sh`.
- **Guest sweep after Run A** (lead, 2026-12-02, test guest, clean public clone of `5b7a75f9cd`, cold, 4 jobs; `decisions.md §18`): root 8711 passed, 0 failed (build 191.1 s + run 177.7 s); desktop 1522 passed, 0 failed (351.4 + 162.6 s); slow tier `python3 scripts/slow_tier.py run root` → 97 of 97 passed, `run desktop` → 267 of 267 passed (29.2 min for both, from the driver's time stamps); 0 out-of-memory lines. Figures are from `test_timing.py run` JSON and the `slow tier` tally lines on the guest; the guest is not kept, so they cannot be re-read after the next reset. Not covered: frontend tests, `verify.sh`.

## Dispatch log

(One RED per dispatched card: the acceptance command on the pre-change tree, its exit code and failing line.)

Run 1 (2026-11-30, tree `9be51d2992`):

- C1: `python3 scripts/retro.py summary --since 2026-11-22 --json` → `deferrals.open` = 6 (at least the E3.13 Bloodline one is closed); `awk '/21 workflow runs/' docs/retro/sd43-market-inventory-and-abilities-retrospective.md | awk 'END{print NR}'` → 1.
- C2: `node -p "require('./apps/desktop/package.json').version"` → `0.43.0` (wanted `0.44.0`).
- E0.1: `test -s artifacts/epic_0/timing-baseline.json` → exit 1 (file absent).
- E0.2: `python3 scripts/test_inventory.py census` → exit 2, `can't open file … scripts/test_inventory.py`.
- E0.3: `bash scripts/verify.sh --only package-name-guard-selftest` → exit 2, `unknown stage: package-name-guard-selftest`.
- E2.1: `git grep -n sample_pcg -- ':!*.md' | awk 'END{print NR}'` → 21 (wanted 0); `git grep -n CODEX_SD42_PCG -- ':!*.md' | awk 'END{print NR}'` → 18 (wanted 0).
- E0.4: `test -s artifacts/epic_0/run-plan.md` → exit 1 (file absent).

## Operator replies

Replies are quoted with their date. A gate reply starts with the card id.

- 2026-11-30, scope: *"Claude runs local."*
- 2026-11-30, scope: *"let's defer the conversation about vms and focus on the software updates this time around."*
- 2026-11-30, scope: *"some of them might be obsolete. We need to do more than just rename them, we need to
  evaluate their utility as well."*
- 2026-11-30, D-2 (who approves a delete): *"1: a. i approve."*
- 2026-11-30, D-1 (where the pointer lives): *"i believe the ultimate goal is to have the current-release.json
  file landing in the docs/stc folder though instead of release. I understand though that this is the last epic
  in the list."*
- E0.G 2026-12-01: *"i accept the plan with one caviet. i think the cleanup work should come first. there is
  not point optimizing tests that we will end up retiring."* Accepted: target 5,900 s, E1.9 and E1.10, the dates.
  New order: `decisions.md §15`.
- 2026-12-01, archive not delete: *"instead of deleting, i would prefer to archive them. … create a new
  archived-tests folder and just move them over there where they can be ignored."* Recorded: `decisions.md §16`.
- E3.G 2026-12-01: *"option 1. approve all 18"* — all 18 rows of `artifacts/epic_3/delete-list.md` are approved for archive.
- 2026-12-01, test guest: *"1"* — finish Run A on this VM; use guest `test-01` from Run B on for green-or-red sweeps. Recorded: `decisions.md §18`.
- 2026-12-01, timing runs: *"1"* — keep the speed cards, cut the measuring. Recorded: `decisions.md §19`.

- E4.2 R1 (2026-12-02): *"checkers: archive the checkers of closed packages"* — the lead's option 1: archive (`decisions.md §16`) the checkers and tests whose subject is a closed package's documents; one version-bump checklist outside the packages for the two checklist tests.
- E4.2 R2 (2026-12-02), part 1: *"change the rule on the release notes."* — the `release_notes_path` pattern in `schemas/update/update-manifest.schema.json` may widen. Part 2 (what path the 0.44.0 update file carries, because installed apps validate with the old pattern compiled in: `apps/desktop/src/update/parseUpdateManifest.ts` line 33) is still open; the operator asked for more detail.

- E4.2 R2 part 2 (2026-12-02): *"let's update the logic so the reliance is gone. Then make a note for requirements ingress that in version .46 we will retire the old label/path. I'll make sure our test community all gets up to .45"* — `decisions.md §20`; `DEF-5`; `docs/stc/stc-46-intake.md`. Both E4.2 blockers are answered; E4.2 is re-dispatched in run 7.

- E4.3 (2026-12-02): no operator reply; the lead took defaults D-15 to D-20 (`decisions.md §21`) from the operator's standing rules and `§20`. The operator may overrule each. E4.3 is re-dispatched in run 8.

## Open questions for the operator

**E0.G — accept the wall-time target and the run dates.** Reply in `## Operator replies` with a line starting `E0.G `. No E1 card is dispatched until you do.

Numbers (all from `artifacts/epic_0/run-plan.md`; baseline in `artifacts/epic_0/timing-baseline.md`):

- Today, root + desktop, one full sweep, cold: 15,762.6 s (4.69 h).
- Proposed target: 5,900 s warm (root <= 4,100 s, desktop <= 1,800 s).
- Why it is reachable: CI's test profile alone is 84.5 % of the root run-time gap (11,813 s local vs 3,458 s). E1.9 adopts that profile.
- Dates: Run A 75.76 h = 3.16 days; Run B 1.57 days. Neither passes the 7-day limit (5.59 and 2.49 days without E1.9).
- Estimates, not measurements: verdict cost per test (117 s, 10x the 11.7 s sample); desktop time at CI's profile.

Options:

1. Accept the target and both runs as written. (Recommended.)
2. Accept the dates, set a tighter target (name the number); E1 may need more cards.
3. Accept the target, drop E1.9 (target then misses; Run A 5.59 days, Run B 2.49).
**E3.G — approve the archive list (18 tests).** Reply in `## Operator replies` with a line starting `E3.G `. E3.3 does not run until you do.

Numbers (from `artifacts/epic_3/delete-list.md`; the full table with what each test checked and what still covers it is there):

- 18 rows to archive, 40 to merge, 91 slow, 1,220 keep, of 1,369 tests (`awk -F'\t' 'NR>1{c[$3]++} END{for(k in c) print k, c[k]}' artifacts/epic_3/verdicts.tsv`).
- Per `decisions.md §16`, "delete" means move to `archived-tests/<original path>` with an inventory row; nothing leaves git history.
- 10 of the 18 have nothing else covering them (their recorded output stands); the other 8 name a covering test (`awk -F"|" '/^\| [0-9]+ \|/{n++; if($6 ~ /^ *Nothing/) z++} END{print z, n}' artifacts/epic_3/delete-list.md` prints `10 18`).

Options:

1. Approve all 18. (Recommended; a second reader already challenged every row and overturned one.)
2. Approve all but the rows you name (they become KEEP).
3. Approve none; everything stays and E3.3 only merges and tags slow tests.

## Cycle log

| Date | Card | Status | SHA | Note |
|---|---|---|---|---|
| 2026-11-30 | (authoring) | — | — | Package authored in a planning session. Baselines measured on `e301d33e69`. No card dispatched. |
| 2026-11-30 | C1 | complete | this commit | SD-43 retrospective corrected (5 text fixes); 5 resolution events; deferrals.open 6 -> 1. Receipt `artifacts/cycle_0/C1_cycle_receipt.md`. |
| 2026-11-30 | C2 | complete | this commit | 0.44.0 on the version surfaces; pointer = tranche 44 + this package's interim notes; resolver accepts docs/stc/<dir>/release-notes.md. Receipt `artifacts/cycle_0/C2_cycle_receipt.md`. |
| 2026-11-30 | E0.2 | complete | (see receipt) | `scripts/test_inventory.py census`: 1,364 units; added shell kind (15). |
| 2026-11-30 | E0.3 | complete | `e18a58d6c6` | Package-name guard (count only) and its verify stage `package-name-guard-selftest` (17 cases). First count on `e18a58d6c6`: 4,381 counted (file/folder 577, test/function 35, other identifier 251, string/data 3,346, path read 172); 11,329 comment hits not counted. `python3 scripts/package_name_guard.py`. Hand check 60/60 (seed 45) after the seed-44 check found 6/30 misclassified `#`/HTML comments and they were fixed. Receipt `artifacts/epic_0/E0.3_cycle_receipt.md`. |
| 2026-11-30 | E2.1 | complete | `c15bae01a4` | The 5 operator-file tests and `run.sh --operator` read `$HOME/workspace/outbox/codex/samples/` through one helper (`crates/codex-ingest/tests/common/operator_samples.rs`, included by `#[path]` in both workspaces); override `$CODEX_OPERATOR_PCG`. 0 `SKIPPED`; root 4 passed, desktop 7 passed. Old-token greps 22 -> 2 and 19 -> 4, every remainder under `docs/` (retro logs, a closed bundle's script, `workflow.js`); 0 with `':!docs/'` — acceptance command correction logged. Receipt `artifacts/epic_2/E2.1_cycle_receipt.md`. |
| 2026-12-01 | E0.1 | complete | `4d5b4497f2` | `scripts/test_timing.py` (build / link / run split, per-test times, CI-log reader, skip diff). Cause of the gap: CI builds tests at opt-level 1, debuginfo off (`pr-tests.yml`); same root run on this box 11,813 s local profile vs 3,458 s CI profile (CI 1,927 s); profile = 84.5 % of the root run-time gap. Skip diff 0 / 0 both workspaces; 7 root suites (222.5 s) take a PCGen/operator-file skip branch in CI. Desktop build.rs rebuilds codex-desktop on every cargo run in a worktree (54.8 s warm) — candidate card for E0.4. verify.sh --quick PASS 37/37. Receipt `artifacts/epic_0/E0.1_cycle_receipt.md`; baseline `artifacts/epic_0/timing-baseline.{json,md}`. |
| 2026-12-01 | E0.4 | complete | (see receipt) | Run plan `artifacts/epic_0/run-plan.md`: Run A 3.16 days, Run B 1.57 days, none past 7 (5.59 / 2.49 without E1.9). Target for DoD row 2: 5,900 s root + desktop warm (root ≤ 4,100, desktop ≤ 1,800), from 15,762.6 s. Unit costs at n = 1 – 3: verdict 11.7 s (planned 117 s, EST ×10), rename wave apply 146 s for 309 files, sweep 4.69 h today / 1.54 h at CI's profile. Discovered E1.9 (test profile) and E1.10 (desktop build.rs in a worktree): 35 → 37 cards. Receipt `artifacts/epic_0/E0.4_cycle_receipt.md`. |
| 2026-12-01 | E3.1 | complete | `8cdcbb5ad3` | `artifacts/epic_3/verdicts.tsv`: 1,369 of 1,369 census units, 0 empty evidence; KEEP 1,219, SLOW 91, MERGE 40, DELETE 19. Joined from 35 shard files; columns reordered to G-E3's (header, evidence in `$5`). No shared SLOW bar across shards (11 SLOW rows < 60 s) — E3.3 must set one. Receipt `artifacts/epic_3/E3.1_cycle_receipt.md`. |
| 2026-12-01 | E3.2 | complete | `4973a8926f` | Second reader on 59 of 59 DELETE + MERGE rows: DELETE 18 upheld, 1 overturned to KEEP (`rules_core_equipment_record_via_converter.rs`, a live converter spec that runs every sweep); MERGE 40 upheld. KEEP sample 61 of 1,219: 0 missed DELETE, 1 borderline (`print_proof.rs`, stays KEEP). Counts DELETE 19 → 18, KEEP 1,219 → 1,220. `artifacts/epic_3/delete-list.md` (18 rows) ready for E3.G. Receipt `artifacts/epic_3/E3.2_cycle_receipt.md`. |
| 2026-12-01 | E1.6 | complete | `aa96d461d4` | `pr-tests.yml`: `changes` classifies the PR's files (API), `root` and `desktop` run in parallel, both skipped when every file is under `docs/` or `*.md`; always-run `report` keeps the name `Test (PR into develop)`. Docs-only PR #430: sweeps skipping, report pass, run 14 s (was PR #429: 1h11m20s). Code PR #431: root 47m22s, desktop 39m26s, run 2,858 s cold cache (was 4,209 s, PR #427). `scripts/tests/test_pr_tests_workflow.py` 10 tests; verify.sh --quick PASS 37/37. Probe PRs closed, branches deleted. develop has no required status check (retro correction). Receipt `artifacts/epic_1/E1.6_cycle_receipt.md`. |
| 2026-12-01 | E1.7 | complete | `02fe93b163` | "Verify promotion evidence" fixed, not removed: no PR could pass it (the workflow passes no manifest and no evidence flags; the checker failed both as missing). The checker now reads `shell_consumed_*_evidence:` and `verification_evidence:` from the PR body and skips an unnamed manifest (as the local helper does); the blocked comment lists the body lines. Self-tests 34 -> 40 (6 CLI tests with the workflow's flags: correct beta/stable body ready, 4 incorrect bodies blocked). Real run: PR #428 body blocked, correct body ready. verify.sh --quick PASS 37/37. `test`/`main` have no branch protection, so the gate is still advisory (operator item). Receipt `artifacts/epic_1/E1.7_cycle_receipt.md`. |
| 2026-12-01 | E1.8 | complete | `pending` | `scripts/files_you_own.py` prints callers, registrations, boundary types, producers, tests, ui-smoke rows and docs for named symbols or paths; 4 of 4 incident symbols list the file the incident named (`python3 -m unittest scripts/tests/test_files_you_own.py`: 3 passed); `verify.sh --quick` PASS. Receipt `artifacts/epic_1/E1.8_cycle_receipt.md`. |
| 2026-12-01 | E1.9 | blocked-escalated | (this commit) | `.cargo/config.toml` now carries the PR check's test profile (`[profile.test] opt-level = 1, debug = 0`, `[profile.dev] debug = 0`; `jobs = 6` unchanged); `scripts/tests/test_local_test_profile.py` fails on drift (RED 3 failures, GREEN OK). Desktop at the new profile, quiet, 2 runs: build 728.8 s, run 1,049.8 s (was 437.0 + 4,168.9); 1,789 / 4 / 0 FAILED; replaces run-plan EST (S1 1.54 → 1.57 h). Root: 8,890 / 70 / 0 FAILED in 3 runs, but every root run overlapped `.worktrees/stc44-ci`'s `cargo test --lib` (Cargo `no` lane) — no quiet after-figure. Needs one quiet ~75 min window. Receipt `artifacts/epic_1/E1.9_cycle_receipt.md`. |
| 2026-12-01 | E1.9 (r3) | complete | (this commit) | Root after-timing on a quiet box (lead held every other lane; `pgrep -x cargo` > 1 in 0 of 79 samples): cold, config profile, build 541.2 s, run 4,164.6 s (before 461.7 + 11,813.3; −61.7 % build + run); 8,890 / 70 / 0 FAILED, `test_timing.py diff` vs E0.1 `a_only 0 / b_only 0`. `S1` measured 1.80 h (was 1.54 EST): run-plan re-projected, Run A 80.88 h = 3.37 days, Run B 39.57 h = 1.65 days (`python3 artifacts/epic_0/E0.4/projection.py`). The quiet root run alone is 64.6 s over the 4,100 s root target (E0.4 had used E0.1's env-var run, 3,457.9 s): E1.1 – E1.5 must cut it. Receipt `artifacts/epic_1/E1.9_cycle_receipt.md`. |
| 2026-12-01 | E1.10 | complete | `68eef29c0f` + this commit | `build.rs` watches `git rev-parse --git-path HEAD` (absolute; `build_git_head.rs`) instead of `../../../.git/HEAD`, which is missing in a worktree. Warm desktop `cargo test --locked --no-run` in `.worktrees/stc44-speed`: `Compiling codex-desktop` 1 → 0, wall 52.2 / 46.0 → 10.3 / 10.3 s; HEAD moved (detach, switch) → re-runs. `tests/build_script_git_head.rs` RED 2 failed → GREEN 2 passed; desktop suite 1,791 / 4 / 0 FAILED (+2 new). Audits OK. Discovery: a branch commit does not move HEAD, so `CODEX_GIT_SHA` lags it (unchanged). Receipt `artifacts/epic_1/E1.10_cycle_receipt.md`. |
| 2026-12-02 | E3.3 | complete | `0080afcee0`, `d74becd3e8` + this commit | Archived the 18 approved rows to `archived-tests/` (INVENTORY 18 = approved 18 = files 18; guard 4318 and census 1340 with and without the folder). Merged 34 of 40 MERGE rows (76 Rust tests, 2 frontend files); 6 kept, verdict corrected (different input or function). Slow tier: 364 instances with `#[ignore = "slow"]`, listed in `scripts/slow-tier.tsv`, run by `python3 scripts/slow_tier.py run`, verify stage `slow` and both PR-check jobs. Conservation root 8890 − 6 − 76 − 97 = 8711, desktop 1789 − 267 = 1522, frontend 232 − 2 = 230. Receipt `artifacts/epic_3/E3.3_cycle_receipt.md`. |
| 2026-12-02 | E3.4 | complete | `5f3597283d`, `784e80f18c`, `8f2ab9515b`, `b50fd0beb0` + this commit | `rename-map.tsv` 408 rows (360 files, 2 folders, 46 functions) applied by script. §2 row 1 297 → 0 (command now excludes `archived-tests/`, §16 keeps those 4 names) and row 2 11 → 0; tagged functions 19 → 0. 287 root programs grouped into 6 by area (character_records, class_features, class_levels, corpus_catalogs, race_rules, source_audits); root binaries 297 → 16; two stay alone (they set `CODEX_REPO_ROOT`). Cold root build, quiet box: links 538 → 257, link wall 141.5 → 53.3 s, build 541.6 → 396.8 s. Tests run 8711 = 8711; test by test 8877 = 8877 (`E3.4/conservation.py`); desktop 1522 passed; frontend 230/230; `verify.sh --quick` passed 37. One red in the run (class census counted `tests/*.rs` by depth) fixed. FILES YOU OWN taken late, closed by mechanism (0 living refs to 381 old names). Receipt `artifacts/epic_3/E3.4_cycle_receipt.md`. |

## Epic reports

(Each MC writes its block here.)

### Epic 3 — evaluate, prune, rename, inventory (E3.MC, 2026-12-02, at `24780a3d5d`)

- **Landed:** a verdict for all 1,369 census units (E3.1); 18 approved rows archived, 34 MERGE done (6 corrected to
  KEEP), 364 slow instances in the `slow` tier (E3.3); 408-row rename map, root programs 297 → 16, §2 rows 1 and 2
  → 0 (E3.4); census tests fail while rows print (E3.5); `docs/testing/test-inventory.tsv` 1340 = census, checked
  in `verify.sh --quick` and every PR (E3.6).
- **Merge check:** root 8711 passed / 0 failed / 166 ignored; desktop 1522 / 0 / 271 (+2 harness-free checks);
  frontend typecheck clean, 230/230; `verify.sh --quick` PASS 38; 0 `test result: FAILED` lines.
- **Timing so far** (build + run s, cold, `test_timing.py run`): root E0.1 12,275.0 → E1.9 4,705.8 → E3.MC 947.7;
  desktop E0.1 4,605.9 → E1.9 1,778.6 → E3.MC 925.4. Most of the run-time drop is the slow tier moving out of the
  default run (not measured here). Sources: `artifacts/epic_3/E3.MC/timing-{root,desktop}.json`.
- **Retro (Epic 3 actors, since 2026-12-01):** 22 events — correction 9, rework 7, verification 4, incident 2;
  no incident key more than once; deferrals open 0.

### Epic 1 — faster test and release process (E1.MC, 2026-12-02, at `acb5040bf6`)

- **Landed:**
  - E1.9: the PR check's test profile is now local.
  - E1.10: the desktop `build.rs` no longer rebuilds in a worktree.
  - E1.1: sccache via `scripts/compile-cache.sh`.
  - E1.2: mold.
  - E1.3: `verify.sh --release` keeps one warm tree and build folder.
  - E1.5: the release check runs resumable shards.
  - E1.6: two PR jobs, and a docs-only PR skips both.
  - E1.7: the promotion-evidence check passes a correct body.
  - E1.8: `scripts/files_you_own.py`.
  - E1.4 (cargo-nextest) was rejected, with evidence.
- **Merge check:** root 8711 passed / 0 failed / 166 ignored; desktop 1522 / 0 / 271 (+2 harness-free); frontend
  typecheck clean, 230/230; `verify.sh --quick` PASS 38; 0 `test result: FAILED` lines.
- **Timing (DoD row 2)** is build + run s, warm, quiet, `test_timing.py run`. Root 11,193.7 → **630.8**; desktop
  4,568.9 → **346.2**; together 15,762.6 → **977.0**, against a target of 5,900. It is **met**, at −93.8 %. Most of
  the drop is E1.9's profile and E3.3's slow tier. The build cards save minutes on cold and new-tree builds.
  Per change: `artifacts/epic_1/timing-after.md`.
- **Tests run against E0.1:** root 8,890 → 8,711 (−6 archived, −76 merged, −97 to `slow`); desktop 1,789 → 1,524
  (−267 to `slow`, +2 E1.10). Every missing test is named (`timing-after.md`).
- **Retro (Epic 1 actors, since 2026-12-01):**
  - 28 events: verification 9, correction 7, incident 5, rework 4, resolution 3. Deferrals open: 0.
  - Incident keys `timing-run-busy-box` 2 + `timing-on-busy-box` 1 are one failure. `test_timing.py` refuses a busy
    box at start, and a check for overlap during the run is not built yet (receipt).

### Run A report (E1.MC, 2026-12-02)

- **Cards:** C0 – C2, E0.1 – E0.4, E0.G, E1.1 – E1.10, E1.MC, E2.1, E3.1 – E3.6, E3.G, E3.MC. All are `complete`
  (`awk -F'|' '$10 ~ / A / && $5 !~ /complete/' kanban.md` → none; Run A rows 28, `awk -F'|' '$10 ~ / A /' kanban.md | awk 'END{print NR}'`).
- **Length:**
  - Measured: **49.12 h = 2.05 days wall**, from the run 1 handle `403819edb4` (2026-11-30 11:27:07 −05:00) to the
    end of E1.MC's last gate (2026-12-02 12:34:31).
  - That includes the E0.G wait of 6.30 h (nothing ran), so 42.82 h without it. The E3.G wait (6.80 h) overlapped
    speed-lane work.
  - Projected (E1.9 re-plan, no gate waits): 80.88 h = 3.37 days.
  - Command: `python3 -c "from datetime import datetime as D;f='%Y-%m-%d %H:%M:%S';print((D.strptime('2026-12-02 12:34:31',f)-D.strptime('2026-11-30 11:27:07',f)).total_seconds()/3600)"`
    → 49.12.
- **Runs:** five.
  - Run 1 stopped at E0.G.
  - Run 2 stopped at E3.G.
  - Run 3 re-timed E1.9 on a quiet box.
  - Run 4 was stopped by the lead after E3.MC for the §19 texts.
  - Run 5 ran E1.1 – E1.5 and E1.MC.
- **Why shorter than projected:**
  - E3.1 took 0.31 h of wall against 9.78 h projected: 35 shards in parallel, `e6285f6d9d` 08:27:39 → `8cdcbb5ad3`
    08:46:16.
  - §19 cut the per-card full timing runs.
  - The slow tier made each sweep about 4× shorter (E3.MC).
- **Run B, re-projected: 30.77 h = 1.28 days** (`python3 artifacts/epic_1/E1.MC/projection_run_b.py`; awk over the
  rows → 30.78). The E1.9 re-plan was 39.57 h. It is under 7 days, so Run B may start.
  - Re-measured inputs:
    - sweep in a new lane tree `S_B` = 0.424 h: E1.1's second-tree build with the cache + this card's run steps
      (it was 1.80 h);
    - `string_or_data` files 940 (was 997);
    - `package_path_read` hits 165 (was 172), from `python3 scripts/package_name_guard.py --hits`.
  - Kept as EST: 117 s per unit (E3.1's agent time per verdict was not measured), and 1.80 h card overhead.
  - E5.1's slow-inclusive sweep uses E1.9's S1 (1.80 h) as a stand-in.
- **For the lead before Run B:**
  - Add the test-guest steps to the prefix (§18).
  - `ld.mold` on the guest's PATH (E1.2).
  - Source `scripts/compile-cache.sh` in the prefix (E1.1).
  - The two stale `verify-baselines.env` values (notes only).

## Open blockers

Resolved 2026-12-02: E4.2 R1 and R2 (both answered by `decisions.md §20`, applied in `f12a9863a4`; retro resolution events).

An entry here is a request for an operator ruling. It pauses the card and its dependants. It is never a closure
path.

Resolved 2026-12-02: E4.3 R3–R8 and the guard-lane item (answered by `decisions.md §21` D-15 to D-20, applied in run 8; retro resolution events).
| 2026-12-02 | E3.5 | complete | (this commit) | Scan of print-without-assert tests found 2: `print_reader_answers_for_the_weapon_proficiency_blocked_classes` and `market_price_census`; both now fail while an offending row prints (seeded row fails, 0 rows passes). Receipt `artifacts/epic_3/E3.5_cycle_receipt.md`. |
| 2026-12-02 | E3.6 | complete | `d8acc87f83` + this commit | `docs/testing/test-inventory.tsv` 1340 rows = census 1340 (KEEP 1231, SLOW 91, MERGE 18; run_cost for 1012 of 1018 Rust units, attribution second-checked: 10296 of 10677 timed tests by fn name, rest macro-made), `.md` rendered from it. `scripts/test_inventory.py check` exits 0; unlisted file, gone row, duplicate or stale page exit 1. Stage `test-inventory` in both verify sets (`--quick` PASS 38); PR check runs it in the always-run `changes` job. AGENTS.md § Test Inventory. Fence exit: `pr-tests.yml` + its test (retro incident). Receipt `artifacts/epic_3/E3.6_cycle_receipt.md`. |
| 2026-12-02 | E3.MC | complete | (this commit) | Merge check at `24780a3d5d`: root 8711 passed, 0 failed, 166 ignored (192 result lines); desktop 1522 / 0 / 271; frontend typecheck 0, `npm test` 230/230; `verify.sh --quick` PASS 38. 0 `test result: FAILED`. DoD rows 7–10 re-run: verdicts 1369 = census, 0 empty evidence; 18 archived = approved; slow tier 364 marked; inventory check 1340 = 1340, stage listed; §2 rows 0 and 0. Timing: root build 433.8 + run 513.9 s (cold), desktop 719.0 + 206.4 s. Audits: 17 identifier hits, all comments (E3.4-attributed); four-check OK. Epic 3 report written. Receipt `artifacts/epic_3/E3.MC_cycle_receipt.md`. |
| 2026-12-02 | E1.1 (r5) | complete | `666ae21ab6`, `bd77449508` + this commit | sccache v0.19.0 in `~/.cargo/bin`; `scripts/compile-cache.sh` (sourced by verify.sh) sets `RUSTC_WRAPPER=scripts/sccache-rustc.sh` when sccache is installed, cache `~/.cache/sccache`, cap 50 G. The wrapper unsets `CARGO_TARGET_DIR`: sccache hashes it into every key, which gave 0 of 654 Rust hits in a second tree. Second tree, empty build folder, `--no-run`: root 266.7 → 185.6 s, desktop 709.3 → 436.7 s (−36.2 % both); hits alone −7.6 / −105.2 s, the rest appears with 0 hits too, cause not established (memory risk named for the lead). Dispatch prefix should source compile-cache.sh (lead). `verify.sh --quick` PASS 38. Receipt `artifacts/epic_1/E1.1_cycle_receipt.md`. |
| 2026-12-02 | E1.2 (r5) | complete | `547e4b4aab` + this commit | mold v2.42.1 in `~/.cargo/bin` (+ `ld.mold`); `.cargo/config.toml` `[target.x86_64-unknown-linux-gnu] rustflags = -fuse-ld=mold`; ubuntu-latest cargo jobs (pr-tests root/desktop, publish test, tranche-3-ci) apt-install `mold`; the two ubuntu:22.04 release containers (gcc 11) set `RUSTFLAGS: ""` and keep the system linker (default, lead may overrule). `scripts/tests/test_fast_linker.py` RED 7 failures → GREEN 4 OK. Same tree, no cache, `--no-run`, link time summed by a timed linker: root cold 6.0 → 4.4 s, desktop cold 19.8 → 16.0 s, relink after touch 6.1 → 3.5 / 3.2 → 0.9 s; wall time unchanged within noise (links are 2–3 % of a cold build at `debug = 0`). Every Linux box now needs `ld.mold` on PATH (test guest, prefix: lead). Receipt `artifacts/epic_1/E1.2_cycle_receipt.md`. |
| 2026-12-02 | E1.3 (r5) | complete | `74956f79d0` + this commit | `scripts/verify.sh --release`: checks out the caller's committed HEAD in the one permanent tree `.worktrees/release-check` and builds in `$HOME/cargo-target/release-check` (kept; AGENTS.md exception, D-8); refuses a dirty caller tree and a concurrent release check. Every run with `CARGO_TARGET_DIR` set stamps `.source-tree` and refuses (exit 2) a folder last used by another tree (default: all runs, not only the release check). `scripts/tests/test_release_check_build_folder.py` RED 4 failures + 1 error → GREEN 5 OK. Release tree, same commit, `--no-run`: first check (empty folder) → second check: root 191.6 → 0.2 s, desktop 542.6 → 19.9 s (one `codex-desktop` recompile; a third build 8.8 s, 0). `verify.sh --quick` PASS 38. Receipt `artifacts/epic_1/E1.3_cycle_receipt.md`. |
| 2026-12-02 | E1.4 (r5) | complete | this commit | cargo-nextest 0.9.87 trial, REJECTED. Tests run equal: root `cargo test` 8711 (E3.MC) = `cargo nextest run --workspace` 8711, desktop 1522 = 1522 (166 / 271 skipped both), 0 failed. Run step 8.88x slower at root (513.9 -> 4563.7 s) and 5.10x on desktop (206.4 -> 1052.6 s): one process per test reloads the lib fixtures (mean 12.40 s / 16.52 s per test). Desktop `harness = false` target `old_save_loads_unchanged` breaks the list step (exit 104). `scripts/verify.sh` and CI unchanged; E1.5 wraps `cargo test`. Receipt `artifacts/epic_1/E1.4_cycle_receipt.md`. |
| 2026-12-02 | E1.5 (r5) | complete | `80b2a11e5e` + this commit | `scripts/cargo_shards.py`: builds once, writes `results.json` with every shard `not-run`, runs one shard per cargo test target (`--lib`, `--bin`, `--test`, `--doc`); on the same commit a re-run skips passed shards (replays their saved output) and re-runs only a failed shard's failed tests (`-- --exact`). `verify.sh --release` routes root-full, ingest-full and desktop through it (state `$CARGO_TARGET_DIR/shards/<stage>`); `count_running` counts distinct `Running` lines. Test on a real fixture crate: killed run resumes without re-running finished shards; seeded failure re-run alone (mutation-proved). Real repo `codex-ingest` via `--release`: killed in shard 61 of 175, resume ran 115 and replayed 60 (logs unchanged), 1828 passed / 174 suites = plain `cargo test` (two counts agree); warm run step 488 -> 513 s (+5.1 %). Root and desktop first sharded by E1.MC. Receipt `artifacts/epic_1/E1.5_cycle_receipt.md`. |
| 2026-12-02 | E1.MC (r5) | complete | (this commit) | Merge check at `acb5040bf6`, one full run (§19). Warm, quiet (`pgrep -x cargo` 0 before, 0 of 65 samples above 1), sccache + mold + config profile: root 0.9 + 629.9 s, desktop 73.0 + 273.2 s; together 977.0 s against the 5,900 s target, **met** (baseline 15,762.6, −93.8 %). Root 8711 / 0 / 166, desktop 1522 / 0 / 271, frontend 230/230, `verify.sh --quick` PASS 38; 0 `test result: FAILED`. Against E0.1: root −179 = 6 archived + 76 merged + 97 slow; desktop 1,789 − 267 slow + 2 = 1,524, every missing test named (second count by leaf name agrees). Audits: 17 identifier hits, all E3.4-attributed comments; Run 5 diff 0; four-check OK. `timing-after.md`, Epic 1 report and Run A report written; Run A 49.12 h wall (2.05 days, incl. E0.G wait 6.30 h); Run B re-projected 30.77 h = 1.28 days. Receipt `artifacts/epic_1/E1.MC_cycle_receipt.md`. |
| 2026-12-02 | E4.1 (r6) | complete | `a54dfe297b` + this commit | `scripts/package_name_guard.py --baseline <file>` exits 1 when any counted class rises above the file's `by_class` (a fall passes); floor `scripts/package_name_guard_baseline.json` = 258 / 16 / 226 / 2748 / 165, total 3413 (`--json`, second count awk over `--hits` agrees; E0.3 was 4381). Stage `package-name-guard` in both verify sets; step in the PR check's always-run `changes` job. Selftest RED 3 failures (argparse exit 2) + workflow test 1 → GREEN 22 / 13 OK; code name → exit 1 `other_identifier: 0 -> 1`, comment → exit 0. `verify.sh --quick` PASS 39, 0 `test result: FAILED`. D-5 default applied (no ruling). Receipt `artifacts/epic_4/E4.1_cycle_receipt.md`. |
| 2026-12-02 | E4.2 (r6) | blocked-escalated | this commit | Package-path reads 165 → 83 (`python3 scripts/package_name_guard.py`; awk over `--hits` agrees). 82 removed: 43 repointed to 37 non-package copies (`artifacts/epic_4/E4.2/fixture-copy-map.tsv`, written by its script; JSON with package names scrubbed or projected to the fields tests read), 21 prose rephrased, 12 inputs now named by the caller, 2 `.gitignore` patterns name no package, 2 checks removed (truth-up package-folder scope; evidence-guard default glob), 1 pinned oracle, 1 run output to the build folder. Floor `scripts/package_name_guard_baseline.json` = 258 / 16 / 226 / 2744 / 83. Root 8711 passed after one fix (`source_audits` home path in a copy), desktop 1522 / 0 / 271, frontend 230/230, clippy both 0; slow tier of the touched modules green after removing the census test's SD-43 `kanban.md` check (no job: a closed board); `verify.sh --quick` PASS 39. The 83 wait on rulings R1 (15, doc linters) and R2 (68, release chain) under Open blockers. Receipt `artifacts/epic_4/E4.2_cycle_receipt.md`. |
| 2026-12-02 | E4.2 (r7) | complete | `f12a9863a4` + this commit | Rulings §20 applied: package-path reads 83 → 0 (`python3 scripts/package_name_guard.py`; awk over `--hits` agrees). R2: update-file `release_notes_path` optional, no pattern (parser, type, schemas guard, tests: with and without the label both parse); the writer hashes the pointer's notes and writes the fixed legacy label `LEGACY_NOTES_LABEL`, which the guard lists (18 hits, "retire in 0.46"); written file passes the installed apps' schema (`9a79fa331f` = origin/develop); pointer names `channel_manifest`; publish channel-index, promotion gates, consistency and dev-schema gates read the pointer. R1: `denominator_gate.py`, `box_ledger.py` + tests archived (4 INVENTORY rows), stages `denominator-gate`/`figure-provenance` removed; checklist tests read `docs/governance/version-bump-checklist.md`. Floor 258 / 3 / 205 / 2714 / 0 (total 3180). `verify.sh --quick` 36 PASS + typecheck fixed → `--only` 5 stages PASS; tools/release 62 OK; frontend 230/230. Latent defect found: the writer refused the docs/stc notes the pointer names since 2026-11-30 (0.44 publish would have failed). Receipt `artifacts/epic_4/E4.2_cycle_receipt.md`. |
| 2026-12-02 | E4.3 (r7) | blocked-escalated | this commit | Wave 1 by script from `artifacts/epic_4/identifier-map.tsv` (330 rows: 252 files, 3 folders, 75 tokens; `apply_identifier_map.py`: moved 255, 444 files rewritten): guard 3180 → 1904 (file/folder 258 → 3, test/function 3 → 0, identifier 205 → 9, string 2714 → 1892; awk over `--hits` agrees); floor lowered. Root 8711 passed (first run 4 red: two relative `sd14/` strings missed, fixed, lib + character_records re-run green), desktop 1522, frontend 230/230, inventory 1342 = 1342; clippy both. Remainder 1904 by sub-cause in `E4.3/remainder.tsv`; rulings R3–R7 and default R8 filed in § Open blockers. Receipt `artifacts/epic_4/E4.3_cycle_receipt.md`. |
| 2026-12-02 | E4.3 (r8) | partial | `9e2b0eb1d6`..`1e12a572e6` + this commit | Wave 2 by §21 defaults: guard 1904 → 675 (`python3 scripts/package_name_guard.py`; awk over `--hits` agrees). Lexer (JS quote strings stop at line end, 4), D-18 detector skip list (2 files, 27), D-16/D-20 legacy ids listed "retire in 0.46" (`STC-CODEX-SD-16` 43, evidence id and labels 32; schemas drop the const, writer keeps the id), D-19 rulesets archived + `tranche-3-ci.yml` → `full-test-lane.yml` on demand (46), D-15 by `E4.3/prose-map.jsonl` 859 rows: P 233 (provenance lines), U 191, D 101, S 334. Floor 0 / 0 / 2 / 673 / 0. Remainder 675 by sub-cause in `E4.3/wave2/remainder.tsv` (S1 values 250, S2 prose 263, D1 values 65, D2 27, W2/D-17 47, F 15, G 6, M 2). Receipt `artifacts/epic_4/E4.3_cycle_receipt.md` § Run 8. |
| 2026-12-02 | E4.3 (r9) | complete | `f35c34d71f`..`5d3c3fb6a5` + this commit | Wave 3 by §22 defaults: guard 675 → 0 in every class (`python3 scripts/package_name_guard.py`; awk over `--hits` agrees), floor lowered to 0. W2 47 (doc comments + schemas regenerated), G 6 + M 2, D1 65 (+38 generator values; fields removed, no reader), guard FreeMarker-comment lexer fix 8 (test first), S1/S2/D2/F by `wave3/s-map.jsonl` (489 rows) + 23 wave-2 repair rows. Red `test_derive_derived_evaluator_fixtures.py` fixed: HELD_STATUSES lacked oracle-agree/oracle-unverifiable. Root 192 suites 8711 passed; desktop 1522 passed; frontend 230/230; verify --quick PASS (37). Receipt `artifacts/epic_4/E4.3_cycle_receipt.md` § Run 9. |
| 2026-12-03 | E4.4 (r9) | complete | `3ba267ca5b` + this commit | 34 folders moved by script from `artifacts/epic_4/folder-map.tsv` (`awk -F'\t' 'NR>1' folder-map.tsv | awk 'END{print NR}'` → 34); `ls docs/release | awk '/^S[D]-/'` → 0; pointer moved with resolver, tests, workflows and the guard's allowed file (`POINTER_MOVED`; old-pointer code readers 12 → 0); `scripts/check_doc_links.py` built test first, 15 pre-existing broken links fixed, 0 broken; package audit 3000 → 0; verify --quick `passed: 39`. Discovered E4.4a (332 code-comment lines, card count 37 → 38). Receipt `artifacts/epic_4/E4.4_cycle_receipt.md`. |
| 2026-12-03 | E4.5 (r9) | complete | this commit | `git grep -n 'docs/release/SD-' -- .claude docs/governance | awk 'END{print NR}'` 7 → 0; stc-authoring skill now a pointer to stc-bundle-authoring + stc-codex-overlay; template path fixed |
| 2026-12-03 | E4.4a (r10) | complete | this commit | `git grep -n 'docs/release/S[D]-' -- ':!docs' | grep -v 'S[D]-16/release-notes.md' | awk 'END{print NR}'` 326 → 0 by script from folder-map.tsv; 7 archived copies and INVENTORY.tsv moved together; guard 0; root 6883, desktop 1522, frontend 230/230 green |
| 2026-12-03 | E4.MC (r10) | partial | this commit | At `bd0c151331`: guard total counted 0, rc 0; `ls docs/release | awk '/^SD-/'` → 0; `check_doc_links.py` 0 broken, rc 0; POINTER_MOVED; frontend typecheck rc 0; audits: Epic 4 diff 0 identifier hits, tranche 17 (E3.4-attributed comments), four-check OK. Root/desktop suites, npm test, verify --quick not finished when the turn returned (logs `/home/ubuntu/cargo-target/stc44-guard-logs/e4mc/`). E4.4a's root 6883 is not a --workspace figure. Retro resolution closes E4.4's deferral. Receipt `artifacts/epic_4/E4.MC_cycle_receipt.md`. |
| 2026-12-03 | E4.MC (r11) | complete | this commit | r10 runner at `bd0c151331` read (no re-run: `git diff --stat bd0c151331 origin/tranche-44 -- ':!docs'` empty): root `--workspace` 8711 passed / 0 failed / 166 ignored over 192 result lines, desktop 1522 / 0 / 271 over 6 (+2 harness-free checks), 0 `test result: FAILED` lines (awk + Python agree); frontend typecheck rc 0, npm test 230/230; verify --quick PASS 39 stages; guard 0, folders 0, links 0 re-run at `8808a8e0ae`; audits clean. Correction on E4.4a root 6883 (no --workspace). Guard lane swept after push. |
| 2026-12-03 | E5.1 (r11) | complete | this commit | Final-acceptance scan at `c8b23b07fe`: 38 card rows, only E5.1–E5.3 not complete, no open blocker, 0 open deferrals; `bash scripts/verify.sh` (full) rc 0, `passed: 50` of 50 stages (root 6883 + ingest 1828 = 8711, desktop 1522, slow 97 + 267, frontend 230/230, clippy 0), 0 `test result: FAILED` lines (awk + Python agree), 8,872 s. Retrospective `docs/retro/test-and-package-hygiene-retrospective.md` written and cited from `references/README.md` (timing 15,762.6 → 977.0 s warm; DEF-1 to DEF-3 figures). Sweep: worktrees 1/1, local branches 1/1, remote branches 2/2, build folders 0/0 (logs kept). Six stale `verify-baselines.env` notes left for the lead. Receipt `artifacts/epic_5/E5.1_cycle_receipt.md`. |
| 2026-12-03 | E5.2 (r11) | complete | this commit | `grep -c 'STC-44 INTERIM NOTES' $PKG/release-notes.md` 1 → 0; final notes with R-1 – R-10, each with its command; `resolve_release_notes.py --repo-root .` → `docs/stc/stc-44-test-and-package-hygiene/release-notes.md`, `validate-tranche-notes.py` ok, 22 notes-tooling tests OK. Truth-up: dry-run RED 4 MISSING citations; run 1 fail (own citation), run 2 rc 0, 0 docs mapped → hand-mapped block over 9957 changed paths; 9 architecture docs updated (verify.sh 50/39 stages, slow tier, inventory, archive, guard, PR check, `docs/stc/` layout, no-pattern notes contract). Retro: 1 correction (retrospective R-1 15,762.6 → 15,762.5), 1 rework. Receipt `artifacts/epic_5/E5.2_cycle_receipt.md`. |
| 2026-12-03 | E5.3 (r11) | waiting | this commit | Graphify at `e34eaca6ce` (HEAD = origin/tranche-44, tree clean): `graphify-update.py` exit 1, `no graph found` (graphify-out gitignored, absent in the lane tree), failure receipt in `receipts.md`, no force. Scan: 38 rows, only E5.3 not complete, sentinel 0, resolver rc 0. PR `tranche-44 -> develop` opened; the lead merges when checks are green and watches `publish-tester-release.yml`. Receipt `artifacts/epic_5/E5.3_cycle_receipt.md`. |
