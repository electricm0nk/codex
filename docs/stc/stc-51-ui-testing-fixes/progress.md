---
title: STC-51 — progress
artifact_type: progress
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — progress

**Status: runs 1 and 2 ended; 19 of the 32 plan cards are complete; the lead planned the found cards as epic E9 on 2026-12-28 (D-25 to D-32); run 3 is next.** Only the lead writes this file during the
run (E8.2 and E8.3 write it at closure). Card state lives in YouTrack (`youtrack.md`); this file is the lead's log.

## Cycle log

- 2026-12-27 package built on `tranche-51`: core docs (first author), YouTrack cards CODEX-439 to CODEX-471 and board
  `Codex STC-51`, `youtrack.md`, `workflow-instruction.md`, this file, the indexes, `README.md`, `HANDOFF.md`
  (second author). No card started.
- 2026-12-27 the operator's go and answers to Q-1 to Q-7 (D-16, D-17); lead rulings D-18 to D-21. Cards E0.1, E0.3,
  E2.2, E2.3, E3.1, E5.3, E5.4 written to them in the card plan, `epic-breakdown.md` and YouTrack; tag `needs-todd`
  off CODEX-440, 442, 449, 451, 457, 458. Preflight run, below. No card started.
- 2026-12-27 E4.1 (CODEX-454) attempt 1: checker verdict partial. Commits 0e3fde66383, 248a83366ab on `tranche-51`;
  receipt `artifacts/epic_4/E4.1_cycle_receipt.md`. Found cards: none. Remaining: (1) no screen-test run yet. The
  existing rows `sheet-languages-stored-aldric` and `sheet-biography-stored-aldric` can run now. The two-sample and
  cross-place rows need spec.json (E8.1). (2) Red not run. (3) Green not run through the door, and no exit codes.
  (4) The receipt lacks §8 fields. Card stays `In Progress`.
- 2026-12-27 E0.1 (CODEX-440) attempt 1: checker verdict complete. Commits 126a75ac129, 987d0062efc on `tranche-51`;
  receipt `artifacts/epic_0/E0.1_cycle_receipt.md`. Found cards: CODEX-472 (the second sample's PCGen export differs
  between two runs), now on the board. Receipt prose swaps the two samples in the largest-QUANTITY note (the 84 are
  the second sample's, operator-1). The picker's FULL set (the shared helper `operator_samples.rs`) is the lead's,
  once. Card `Done`.
- 2026-12-27 E3.3 (CODEX-453) attempt 1: checker verdict complete. Commit da7c18c93f3 on `tranche-51`; receipt
  `artifacts/epic_3/E3.3_cycle_receipt.md`; page `pack-differences.md` (13 places). Found cards: none. Receipt
  summarizes the §7 audits instead of pasting them; the checker ran them on the commit, all clean. Card `Done`.
- 2026-12-27 E5.1 (CODEX-455) attempt 1: checker verdict partial. Commits f7162d4fb51, 6360e5c64bd, 76668b65a6a on
  `tranche-51`; receipt `artifacts/epic_5/E5.1_cycle_receipt.md`. Found cards: none. The code looks right, and the
  audits are clean when re-run. Remaining: (1) the receipt names commits that are on no branch (382aaacd373,
  7095d35a22b) and the wrong base. (2) The audit output and the four no-stub checks are not pasted. (3) No printed page
  is named (§6). (4) The `Total` assertion was never seen red. (5) The after-count has no command. (6) No exit codes.
  (7) The screen Feats tab is not checked. Card back to `In Progress`.
- 2026-12-27 E6.1 (CODEX-459) attempt 1: checker verdict partial. Commits 1651bc6c3ba, 68b0d584cd4, 59563a1c8b9 on
  `tranche-51`; receipt `artifacts/epic_6/E6.1_cycle_receipt.md`. Found cards: none. Four label counts re-derived and
  equal (143, 125, 139, 179). Remaining: (1) the Racial traits Manage dialog still shows the bare book code
  (`manageItems.ts:58`, `alternateTraitItems` uses `row.alternate.book`, the code from `race_catalog.rs` `book_code`).
  (2) The receipt gives no exit codes. Card back to `In Progress`.
- 2026-12-27 E0.4 (CODEX-443) attempt 1: checker verdict partial. Commits 9063081b424, 7f4f1fc3331, 3b29895bef9,
  402a6f05b31, bc05698856b, 0a9d4de4802, 797a7b2c618 on `tranche-51`; receipt `artifacts/epic_0/E0.4_cycle_receipt.md`
  (measure `artifacts/E0/tab-switch-receipt.md`). Found cards: CODEX-473 (test guest drops lease connections, exit
  255), CODEX-474 (a gear write no click sent repeats on an imported sample); both re-filed by the checker to §2.6
  (parent, link, board, `Found in E0.4:`). 93 of 108 switches measured; the four row sums re-derived and equal.
  Remaining: (1) the first sample's 15 switches, Spells to Weapons, blocked by CODEX-474. (2) The receipt's picker
  output is E0.1's diff, not E0.4's. (3) The red runs give no exit codes and did not go through the door. The agent
  force-pushed its card branch (retro incident). Card stays `In Progress`.
- 2026-12-27 E6.3 (CODEX-461) attempt 1: checker verdict complete. Commits b01fee7e10b, db4cb3657e6, a6e1c8f8425,
  ef163a6af8e, b8236f93fae on `tranche-51`; receipt `artifacts/epic_6/E6.3_cycle_receipt.md`. Found cards: none.
  Figures re-derived and equal (12 of 12 schemas at 1.2, 5 of 5 rule-page headings, 24 changed files). Note: 16 files
  outside Owns (rules 1.2 stamps, headings, a safety.md row, a test constant, `crates/codex-pack/tests/links.rs`), owned
  by no card and forced by the bump; for the lead to ratify. Card `Done`.
- 2026-12-27 E4.1 (CODEX-454) attempt 2: checker verdict partial. Commits 0e3fde66383, 8f968345be0 on `tranche-51`;
  receipt `artifacts/epic_4/E4.1_cycle_receipt.md`. Found cards: none. Attempt 1's defects 2 to 4 are closed: red at
  aedd255b83b, exit 1, then green through the door, exit 0. The receipt is on the §8 template. Screen rows were run:
  `sheet-biography-stored-aldric` green, `sheet-languages-stored-aldric` red at step 6. The probe names a text area by
  its text (`uiProbe.ts:126-129`). Remaining, all in spec.json (E8.1's file): (1) rows for both samples, wrapped, and
  for the cross-place edit; (2) repair of the row this card broke. Another dispatch of E4.1 cannot close these. The
  lead rules that E8.1 carries them, or grants spec.json to E4.1. Card stays `In Progress`.
- 2026-12-27 E0.2 (CODEX-441) attempt 1: checker verdict complete. Commits 93903e2f5be, bb929c35d47, b7ec46d4144 on
  `tranche-51`; receipt `artifacts/epic_0/E0.2_cycle_receipt.md`. Found cards: none. Diff is the 3 Owns files plus the
  receipt (`git diff --name-only 925aca52e59 b7ec46d4144`); both re-made operator exports hold both keys, 7 and 5
  languages, equal to the `.pcg` LANGUAGE tags. Receipt nits (not fixed): title is E0's, not the card's; its Commit SHA
  is the pre-rebase 32e18b5efcf; the desktop red states no exit code. Card `Done`.
- 2026-12-27 E6.1 (CODEX-459) attempt 2: checker verdict partial. Commit 58d44506171 on `stc51/e6-1`, not yet on
  `tranche-51`; receipt `artifacts/epic_6/E6.1_cycle_receipt.md`. Found cards: none. The code closes defect 1: the
  race-trait Manage rows map the code to its title, and all 11 `race_catalog.rs` `BOOK_` codes have a label. Remaining:
  (1) land 58d44506171. (2) The receipt is unchanged; the "Attempt 2" line the report names does not exist, so the exit
  codes are still missing. (3) "Does not cover (1)" is stale. (4) The TS assertion was never seen red. (5) The
  typecheck did not run (exit 127). Card stays `In Progress`.
- 2026-12-27 E2.2 (CODEX-449) attempt 1: checker verdict complete. Commits 82be6d848bd, 71f3a8da2aa, 26b8606420f,
  cad7e91cb62, 8541b40b881 on `tranche-51`; receipt `artifacts/epic_2/E2.2_cycle_receipt.md`. Found cards: none.
  The diff is the three Owns code files, `decisions.md` D-22, the receipt and the retro events. The screen and print
  Wield cells read the changed breakdown. Re-derived figures match: 15 records, 20 chains, 0 spec.json rows. Receipt
  nits: the red and green runs give no exit codes, only the `test result` lines. Candidate for the lead:
  `body_slots.rs` `worn_slot` still holds an estoc with the pick in both hands; not in the criterion, and no card is
  filed. Card `Done`.
- 2026-12-27 E4.1 (CODEX-454) attempt 3: checker verdict partial. The agent reported blocked-escalated; no new commit.
  Commits 0e3fde66383, 8f968345be0 on `tranche-51`; receipt `artifacts/epic_4/E4.1_cycle_receipt.md`. Found cards: none.
  Not operator-only, so no tag `needs-todd`. `epic-breakdown.md` E8.1 already carries the repair of
  `sheet-languages-stored-aldric` (its Notes) and the cross-place edit row (its criterion). Only the two-sample rows
  are missing from E8.1's text. The lead adds them to CODEX-469, or rules under §6 that the card may run a scratch
  spec outside the repo (`run.mjs --spec <file>`, run.mjs:9-11). Card stays `In Progress`; E4.1 waits for that decision.
- 2026-12-27 E5.1 (CODEX-455) attempt 2: checker verdict complete. Commits f7162d4fb51, 6360e5c64bd, 76668b65a6a,
  49c28196f71, 1068711e9d3 on `tranche-51`; receipt `artifacts/epic_5/E5.1_cycle_receipt.md`. Found cards: none.
  The diff is the four Owns files and the receipt. The printed PDF shows the feat text under Combat Expertise and
  Slashing Grace, and 0 'Total'. The counts reproduce: feat 4080/510/608, class 229/23/23, spell 3630/546/681. Receipt
  nit: it names the pre-rebase 955960700a7 for 49c28196f71 (same print files). Card `Done`.
- 2026-12-27 E0.3 (CODEX-442) attempt 1: checker verdict complete. Commits e0998033573, bdb3c017d0a, aec98a946f7 on
  `tranche-51`; receipts `artifacts/epic_0/E0.3_cycle_receipt.md` and `artifacts/E0/totals-receipt.md`. Found cards:
  CODEX-475 to CODEX-494 (20; 480, 481, 482 tagged `needs-todd`), added to the board by the lead. Open rows 98
  (operator-1, the second sample) and 116 (operator-2, the first sample), 214 in all, 0 without a card; the receipt's
  tables give the same counts per sample and per card (awk over `totals-receipt.md` §7). The door result files give
  exit 101 for both gates and 0 for both operator-file tests; the desktop log holds `operator-2 ac 26 29`. Receipt nit:
  the door's result key is `exit`, not `exit_code`. Card `Done`.
- 2026-12-27 E6.1 (CODEX-459) attempt 3: checker verdict partial. Commits 58d44506171, 6dea194faa3, 65694a872e3 on
  `stc51/e6-1`, not on `tranche-51`; receipt `artifacts/epic_6/E6.1_cycle_receipt.md` (on `stc51/e6-1`). Found cards:
  none. Attempt 2's defects 2 to 5 are closed: the receipt now has exit codes, the TS assertion was seen red (exit 1)
  and then green (exit 0), the stale limit is rewritten, and the typecheck is left to the PR check. Label counts
  re-derived and equal (143, 125, 139). Remaining, for the lead only: (1) land `stc51/e6-1` on `tranche-51`. The
  branch no longer fast-forwards (d8b8310045c came after it), but `git merge-tree --write-tree` merges it cleanly.
  Card stays `In Progress`.
- 2026-12-27 E5.2 (CODEX-456) attempt 1: checker verdict complete. Commits e4a6e48fdb5, 55bb47794f9, 880b58c2010,
  6321bf10671, 4fd5786c41c, 15065c372f6 on `tranche-51`; receipt `artifacts/epic_5/E5.2_cycle_receipt.md`. Found cards:
  none. The page-1 four-value lines were re-counted at 4 on Letter and 4 on A4 (grep -c and awk agree, pdftotext over the
  kept PDFs). Nits, none blocking: the code comments say the Weapons tab shows the same band words, which is not true
  until E2.1; only filters of the picker's module ran (the PR check runs the rest); one green run states no exit code.
  Card `Done`; worktree, branches and build folder already removed.
- 2026-12-27 E6.2 (CODEX-460) attempt 1: checker verdict complete. Commits 581911506a6, fbd92637a61 on `tranche-51`;
  receipt `artifacts/epic_6/E6.2_cycle_receipt.md`. Found cards: none. Re-derived: gauntlet-weight rows of
  `explained.tsv` 5 -> 4 and ruled rows 52 -> 51 (`grep -c -P` and `awk 'NR>1'` at 1068711e9d3 and origin/tranche-51);
  the four kept rows are breastplate wearers (their `values.txt`); PCGen's fighter `TOTAL.WEIGHT=71.5 lbs.` equals the
  screen's 71.5 lb; the `encumbrance.rs` change is inside `mod tests`. Nits, none blocking: the red run states no exit
  code; the desktop picked tests did not finish (three broker drops, retro `test-broker-connection-closed`), left to
  the PR check with the reason in the receipt. Card `Done`; worktree, branches and build folder already removed.
- 2026-12-27 E0.4 (CODEX-443) attempt 2: checker verdict complete. Commits 7c5a837baa2, 2c4c2cf209b, 0f289ecf41d,
  a6eb6a86ad2, 587994d0e43, 52376270b19, 6693b1196b6 on `tranche-51`; receipt `artifacts/epic_0/E0.4_cycle_receipt.md`
  (measure `artifacts/E0/tab-switch-receipt.md`). Found cards: CODEX-473, CODEX-474 (attempt 1; both Open; CODEX-474's
  cause is the Gear one-time move, for the lead to close as explained or move to E7). 108 of 108 switches; both sample
  sums and the four committed-row sums re-derived and equal (awk over the tables). Nit, not blocking: the committed rows were
  not re-run under the new quiet window (the receipt says so). Card `Done`; worktree, branches and build folder already removed.
- 2026-12-27 E5.3 (CODEX-457) attempt 1: checker verdict partial. Commits c1acade21fc, 2632f17bacc, 615be9b2193,
  109b0f4f579, 3cb4f8b92ce, 725fe63393c, c5873f5d797 on `tranche-51`; receipt `artifacts/epic_5/E5.3_cycle_receipt.md`.
  Found cards: none. Remaining: (1) the two `print_pf_blocks_weapons_print_each_*` tests that failed in run 1 were never
  shown green; the receipt says run 2 passed them, but its filters match 4 other tests; (2) four tests that read the
  Weapons block or its look matched no run's filters (`a_base_attack_sixteen_...`, `print_pf_blocks_page1_weapons_has_no_blank_rows`,
  `print_pf_blocks_custom_record_...`, `print_pf_blocks_page1_skills_alternate_rows_shaded`); (3) with neither Primary
  nor Abilities and Feats ticked the other weapons do not print (`pf1e.rs` `ticked.main || ticked.feats`), against Q-3,
  with no ruling; (4) the receipt names the SHAs from before the rebase and gives a summary of the audits, not the
  outputs. My audit re-run over the range is clean. Card set back to `In Progress`. The worktree and build folder were
  already removed.
- 2026-12-27 E3.1 (CODEX-451) attempt 1: checker verdict blocked-escalated. Commits c6316f5f8b5, 0ac9242e699,
  713efc6dc54, f8552eb7cb6, 884b8d03d59 on `stc51/e3-1` only, not on `tranche-51` (`git log origin/tranche-51..stc51/e3-1`
  lists 5); receipt `artifacts/epic_3/E3.1_cycle_receipt.md` on that branch. Found cards: none. The one sort order needs
  each core row's save time, and 713efc6dc54 adds it in `buildCharacterHubListSurface.ts`, a file in the card's Reads,
  not its Owns. Card `Open` with tag `needs-todd` and the question as a comment. Worktree, branch and remote branch kept.
- 2026-12-27 E7.3 (CODEX-464) attempt 1: checker verdict complete. Commits 65e63c3e61d, c11f34731f8 on `tranche-51`;
  receipt `artifacts/epic_7/E7.3_cycle_receipt.md`. Found cards: none. The five catalog calls each appear once in the 18
  TAB-TIMING lines of the default-character row (awk over `$HOME/smoke-e7-3b.log`). None of the five Rust catalog files
  reads the pack store, so a pack change has nothing to clear. Nits: the receipt names the pre-rebase SHA f46d4588ffc, and
  its red/green ran outside `scripts/run_tests.sh` with no exit codes. Card `Done`; worktree and build folder already removed.
- 2026-12-27 E1.1 (CODEX-444) attempt 1: checker verdict complete. Commits d5bd4d4c143, a7c76fb626b, f30d00a2c57,
  dee41f185b7 on `tranche-51`; receipt `artifacts/epic_1/E1.1_cycle_receipt.md`. Found cards: none. The diff touches only
  map.rs, fixtures_tests.rs, the receipt and the retro file (`git diff --name-only 4810111cd85 dee41f185b7`); audits 1 to 3
  give 0, 0, 0 and the name guard 0 hits on that range. Nits: the runs ran at the pre-rebase d3022d3b48f (the rebase
  brought in other cards' code, not map.rs), and the red/green lines carry test-result lines but no exit codes. The
  first sample's Armor Class 26 rests on the receipt's desktop gate run; its scratch output is gone, not re-run here.
  Card `Done`; worktree, branch and build folder already removed.
- 2026-12-27 E7.1 (CODEX-462) attempt 1: checker verdict partial. Commits de02d94cc01, 06ebddfc00c, 318977a58e9 on `tranche-51`;
  receipt `artifacts/epic_7/E7.1_cycle_receipt.md`. Found cards: none. Open: E0.4's measure (`tab_command_timing`, release)
  was not run after the change, so the criterion's before/after sentence rests on a debug unit measure; the name guard on
  the whole card diff gives 1 hit in the receipt (`git diff 70c8b52a4d8 318977a58e9 | python3 scripts/name_term_guard.py --scan-stdin`);
  the receipt's `rest_text` grep names 6 files, not 3; the final-code green has no wrapper command and no exit code. Card
  `In Progress`; worktree `.worktrees/stc51-e7-1` kept.
- 2026-12-27 E5.3 (CODEX-457) attempt 2: checker verdict complete. Commits 5f5986e1279, 8888e1719f5, 16222b2c899,
  a919a76f23d, 3616449fa9e on `tranche-51`; receipt `artifacts/epic_5/E5.3_cycle_receipt.md`. Found cards: none. The four
  defects of attempt 1 are closed: the Primary guard is gone from `pf1e.rs` (red exit 101, then `10 passed; 0 failed`,
  exit 0). Nits: the receipt's build-scope line names the pre-rebase 386b5adb846 (same print code as 3cb4f8b92ce), and a
  test doc comment says "(Q-3)". Card `Done`; worktree, branch and build folder already removed.
- 2026-12-27 E7.5 (CODEX-466) attempt 1: checker verdict complete. Commits 19b91e5863f, a5197eb0a93, 4200eec47db,
  5750f2dc35c on `tranche-51`; receipt `artifacts/epic_7/E7.5_cycle_receipt.md`. Found cards: CODEX-495 (desktop
  committed gate, 2 weapon-damage rows the receipt shows on base c11f34731f8; added to the board by the checker). The diff
  touches only `sheet_rule.rs`, the receipt and the retro file (`git diff --name-only 8925ce822f3 5750f2dc35c`); the
  landed code equals the tested 901a08d9403 (`git diff 901a08d9403 4200eec47db -- src/rules_core/sheet_rule.rs` empty).
  Nits: red/green lines carry test-result lines but no exit codes; the scratch debug commit 05bd11d5643 is not in the
  object store, so its 0 mismatches was not re-checked. Card `Done`; worktree, branches and build folder already removed.
- 2026-12-27 E1.2 (CODEX-445) attempt 1: checker verdict blocked-escalated. Commits 2c88ab53484, 5e42b11a61a,
  37d4aca43f1 on `tranche-51`; receipt `artifacts/epic_1/E1.2_cycle_receipt.md`. Found cards: none. Criterion parts (1),
  (3), (4), (5) and the Knowledge +1 of (2) are landed in `map.rs` and asserted inline; the second sample's World Traveler
  +1 Diplomacy does not reach the skill totals (the engine reads trait bonuses only from `trait_effects`' tables;
  `git grep -n -i world_traveler origin/tranche-51 -- src apps/desktop/src-tauri/src` prints nothing), a fix outside the
  card's Owns: Q-10. The diff touches only the Owns, the receipt and the retro file; name and stub greps on it are clean.
  Nits: the receipt names the pre-rebase SHAs 6064974edf5 and 60e257e6ea9; the red line carries a test-result line but no
  exit code; no screen evidence (stated, left to E8.1). Card `Open` with `needs-todd`; worktree, branch and build folder
  already removed.
- 2026-12-27 E7.1 (CODEX-462) attempt 2: checker verdict complete. Commits de02d94cc01, 06ebddfc00c, 318977a58e9,
  3f2d81978a6, 4628b883bda, f2265034aa0 on `tranche-51`; receipt `artifacts/epic_7/E7.1_cycle_receipt.md`. Found cards: none.
  The five defects of attempt 1 are closed: E0.4's release measure shows Biography `load_rest_text` 0 / 0 ms after for all
  three characters (before as in `artifacts/E0/tab-switch-receipt.md`); the name guard on the card diff gives 0 hits; the
  final-code green ran through `scripts/run_tests.sh`, exit 0. Nit: the receipt's inventory count 1462 predates the rebase
  (`git show 3f2d81978a6:docs/testing/test-inventory.tsv | awk 'NR>1{n++} END{print n}'` gives 1463; the extra row is E1.2's).
  Card `Done`; worktree and build folder removed (no remote branch).
- 2026-12-27 E5.4 (CODEX-458) attempt 1: checker verdict complete. Commits b1e95c1af6d, d65795a684a, 6ad15f426e7,
  2c5da8d3af7 on `tranche-51`; receipt `artifacts/epic_5/E5.4_cycle_receipt.md`. Found cards: none. `languages` leaves
  `SHEET` and opens `BIO` (layout/pf1e.rs, D-24); tests assert no Languages on page 1, the list on the Bio page, none in a
  default print, Letter and A4. Nit: `golden/block_vocabulary.json:41` says "after the details", the block prints before
  them. Proof PDFs no longer on disk (not re-read). Card `Done`; worktree removed (no build folder, no remote branch).

- 2026-12-27 E7.4 (CODEX-465) attempt 1: checker verdict partial. Commits 2028ff48f0d, ea5f71ee430, 3a00495b0e0,
  eb320b4530d, bf12ef58850 on `tranche-51`; receipt `artifacts/epic_7/E7.4_cycle_receipt.md`. Found cards: CODEX-496 (board
  membership not checked: no Vault AppRole login on this host). Remains: the Gear tab's four equipment-set writes
  (`activate_equipment_set`, `create_equipment_set`, `rename_equipment_set`, `delete_equipment_set`, character_hub.rs) are
  still sync and absent from `SHEET_WRITE_COMMANDS`; they now take the lock on the main thread. Decide the sheet menu's
  `clone_character`. Lead ruling owed on the one-line write outside Owns (`equipment_catalog.rs`). Card back to `In Progress`.
- 2026-12-27 E7.4 (CODEX-465) attempt 2: checker verdict complete. Commits ed186badf88, 6f23a9e9c64, b63768bc968 on
  `tranche-51`; receipt `artifacts/epic_7/E7.4_cycle_receipt.md` ("Attempt 2"). Found cards: CODEX-496 (no new one; board
  membership still not checked, no Vault AppRole login on this host: the lead adds it). All 14 sync commands that took
  the lock are now async. An awk scan over the four locking files finds 53 lockers, all `(async)`. 142 sync and 68 async
  attributes (`git grep -c '#\[tauri::command\]' origin/tranche-51 -- apps/desktop/src-tauri/src | awk -F: '{s+=$NF} END{print s}'`).
  The `equipment_catalog.rs` one-line write is accepted: no card owns the file. Card `Done`; worktree, branch and build
  folder already removed.

- 2026-12-28 lead planning step before run 3 (run 2, wf_98e25276-4d6, ended). Lead rulings D-25 to D-32 in `decisions.md`,
  carried into `epic-breakdown.md` §2 and §3, `artifacts/cycle_0/card-plan.json`, `card-plan.md`, `youtrack.md` and YouTrack.
  E6.1 (CODEX-459): landed by the lead's merge dd95d49b656 (`git merge-base --is-ancestor 58d44506171 origin/tranche-51`
  exits 0); `Done`; worktree and branch `stc51/e6-1` removed, local and remote. E4.1 (CODEX-454): complete, `Done`; its
  two sample rows and the repair of `sheet-languages-stored-aldric` are E8.1's (D-26). E3.1 (CODEX-451) and E1.2
  (CODEX-445): the files they asked for join their Owns (D-27, D-28); tag `needs-todd` off; `In Progress`. Found cards:
  CODEX-497 filed (the spell picker's book code, from E6.1's checker). The found cards are epic E9, 13 cards for 21 found
  cards (D-32); CODEX-476 `Done` on E1.1's receipt; CODEX-480, 481, 482 keep `needs-todd` and CODEX-473 gets no card
  (D-31). CODEX-496 and CODEX-497 added to the board.

- 2026-12-28 E3.1 (CODEX-451) run 3, checker attempt 1: verdict partial. The code is landed and meets the criterion: 1009aef3f7c, bfa15dcaf38 and 91c7da58195 plus the receipt commits ed8122f6694, 181c081245b and cd0f68ceb96 are all ancestors of origin/tranche-51. The receipt is not true: its "Commit SHA" line still names c6316f5f8b5, 0ac9242e699 and 713efc6dc54 as "not landed", and none of the three is on tranche-51 (`git merge-base --is-ancestor <sha> origin/tranche-51` fails). It still calls buildCharacterHubListSurface.ts "outside Owns" after D-27. The fix is a receipt-only commit. YouTrack is set back to `In Progress` with the defect commented. Receipt: `artifacts/epic_3/E3.1_cycle_receipt.md`. Found cards: none. The worktree, branch and build folder are already gone.

- 2026-12-28 E7.2 (CODEX-463) run 3, checker attempt 1: verdict partial. Commits 50686ad669e (code and test), 5a53394d6ef and ea6363c919b (receipt) are ancestors of origin/tranche-51. Sentences 1 and 2 of the criterion are met: the open's mount skips its second read, and each gear write or sale handler has one `republishFromDisk` and no second read (9 removed: `git diff 50686ad669e~1 50686ad669e -- apps/desktop/src/characterHub/CharacterSheet.tsx | awk '/^-.*await refreshEngineRecords\(\);/{n++} END{print n}'`). Remaining: sentence 3, E0.4's measure of the command count before and after for an open and for a gear move (only the open after is measured; the before count is read from the code; no gear move measured), and receipt evidence (red and green not through `scripts/run_tests.sh`, no exit codes, §7 audit output not pasted). YouTrack is set back from `Done` to `In Progress` with the defects commented. Receipt: `artifacts/epic_7/E7.2_cycle_receipt.md`. Found cards: none. Worktree `stc51-e7-2` kept for attempt 2.

- 2026-12-28 E1.2 (CODEX-445) run 3, checker attempt 1: verdict complete. Commits b72eb84397c (red test), 92730132cb5 (World Traveler row in `SKILL_CHOICE_TRAIT_BONUSES`, length check 5 -> 6, picker count 56 + 17) and f21b9a76611 (receipt) are ancestors of origin/tranche-51, with runs 1 and 2's 2c88ab53484, 5e42b11a61a, 37d4aca43f1. The run-3 diff touches only the D-28 files and the stock-parts test; the row's description matches `data/corpus/advanced_players_guide/ability/world_traveler.json` with the `%1` written out; §7 greps and the name guard on the six card commits are clean (`name-terms: stdin 646 lines, 0 hits`). Nits: the run-3 red line has a test-result line but no exit code; no screen evidence for parts (3) and (5), stated in the receipt and left to E8.1. Receipt: `artifacts/epic_1/E1.2_cycle_receipt.md`. Found cards: none. Card `Done`; worktree, branch and build folder already removed.

- 2026-12-28 E9.5 (CODEX-475) run 3, checker attempt 1: verdict partial. Only the receipt and the retro events landed: 26779696120 is an ancestor of origin/tranche-51. The red test 74e05034b96 is on `stc51/e9-5` only (`git log origin/tranche-51..stc51/e9-5 --oneline` prints it). No fix landed, so the criterion is not met. The cause is proven on the data and lies outside Owns: the class line's `ABILITY:Class|AUTOMATIC|<Class>` is unresolved for 9 ACG classes, 9 of 3062 entries (`python3 -c "import json,re;d=json.load(open('data/sheet_rules/_defects/unresolved-references.json'));print(sum(1 for x in d if re.match(r'^[a-z_]+:class:[a-z_]+: Class\|',x)))"`). No converted record cites `acg_abilities_globalvar.lst` :11, :13, :496 or :670 (`git grep -l`). Remaining: the converter fix, the card's option A (converter `sheet_rule/`, regenerated `data/sheet_rules`, the 9 fallback rows in `feat_pillar_and_pool_aggregation.rs`, ordered after E9.3); the lead sets the order. Receipt defects: the test panics before it prints skald's answer (the card says print both); the Commit SHA field names no SHA; the red run has no exit code. YouTrack stays `Open`, defects commented. Receipt: `artifacts/epic_9/E9.5_cycle_receipt.md`. Found cards: none. Worktree `stc51-e9-5` and branch kept, because they hold the unmerged red test.

- 2026-12-28 E9.7 (CODEX-487) run 3, checker attempt 1: verdict blocked-escalated. Commit 4ff5ed68e0f (one green test `an_item_level_zero_spell_that_states_no_dc_reads_ten`, the receipt, the retro event; no production change) is an ancestor of origin/tranche-51 and touches only Owns plus the retro event. The card's premise is false: Touch of the Sea is 1st level on 20 of 20 class-list rows (`awk -F'\t' '$2=="Touch of the Sea"{print $3}' docs/stc/stc-45-abilities-feedback/artifacts/epic_0/class-spell-lists.tsv | sort | uniq -c` prints `20 1`, re-run by the checker), so Codex's 11 is 10 + 1 + 0; PCGen's export books the item spell at level 0 (checked read-only in the second sample's export). A true level-0 item spell already reads 10, so the stated red does not exist. Making the gate row read 10 would move a 1st-level item DC, which the criterion forbids. Ruling asked on the card (tag `needs-todd`, State `Open`): Q-11 below. Nits: the Commit SHA field names no SHA; the engine-level figure `Some(1)` came from an uncommitted probe. Receipt: `artifacts/epic_9/E9.7_cycle_receipt.md`. Found cards: none. Worktree, branch and build folder already removed; no remote branch.

- 2026-12-28 E9.1 (CODEX-495) run 3, checker attempt 1: verdict partial. Commits 4396a6aea16 (red), 34a7ece3a6c (fix), 8d0c9bc4666 (D-22, the grip), 62371f94c4a and 1f8e04b8c67 (receipt) are ancestors of origin/tranche-51 and touch only Owns plus the retro event (`git diff --name-only 72e61b594cb 1f8e04b8c67` lists 5 files). The engine half is right: a copy recorded at `WieldTwoHanded` keeps its record's category. Remaining: `apps/desktop/src-tauri/src/character_hub.rs` does not pass the grip (`git grep -n 'resolve_weapon_damage_breakdown_with_grips\|recorded_both_hands_copies' origin/tranche-51 -- '*.rs' | grep -v src/rules_core/` prints nothing), so the Weapons tab, the print and the desktop gate still read x1 and 2 differences; the gate has not run on landed code (its 0 was on scratch commit 31fbdc342c5); no tab or print evidence. A lead ordering question (character_hub.rs order E7.4 -> E9.3 -> E2.3 -> E7.6; the four lines are in the receipt), no needs-todd. Receipt `docs/stc/stc-51-ui-testing-fixes/artifacts/epic_9/E9.1_cycle_receipt.md`. Found cards: none. Worktree, branch and build folder already removed by the card agent.
- 2026-12-28 E9.12 (CODEX-496) run 3, checker attempt 1: verdict partial. Commits 9c9bbc3dae2 (test) and 0b260ae7814 (receipt) are ancestors of origin/tranche-51 and touch only Owns. The code meets the criterion: the scan skips each top-level test module and reads the live code after it. In character_hub.rs the 3 test modules end at a column-0 `}` (lines 9869, 27343 and 28726; `awk 'NR>9776 && $0=="}"{print NR; exit}' apps/desktop/src-tauri/src/character_hub.rs`, then the same from 10638 and 27352), and 19 top-level functions lie between the first two modules. Audits 1 to 3 and the name guard, re-run on 9c9bbc3dae2^..9c9bbc3dae2, are clean. Remaining (receipt only): it names a808a811b67, which is not on tranche-51 (`git merge-base --is-ancestor a808a811b67 origin/tranche-51` fails; same test file as 9c9bbc3dae2); the red run did not go through the wrapper, and neither run has an exit code; the develop-base audits and the four no-stub checks are not pasted. YouTrack set back to `In Progress`, defects commented. Receipt: `artifacts/epic_9/E9.12_cycle_receipt.md`. Found cards: none. Worktree, branch and build folder already removed; no remote branch.
- 2026-12-28 E9.9 (CODEX-483) run 3, checker attempt 1: verdict complete. Commits 23c68520d8a (test file) and bb163f58d07 (receipt) are ancestors of origin/tranche-51 and touch only Owns. PCGen's rounding is proven at the pin (7f81800): TOTALWT prints through `new DecimalFormat(value)` with no rounding mode (`grep -rn setRoundingMode code/src/java/pcgen/core code/src/java/plugin/lsttokens | wc -l` prints 0) and Pathfinder `WEIGHTPATTERN:#.##`, so half to even; the receipt's export printed 0.125 lb as 0.12 and 0.375 lb as 0.38. One `weight_text` now makes both sides' text; the test `pcg_import_parity_a_weight_reads_as_pcgen_prints_it` holds 0.125 -> 0.12 and 0.134 against 0.12 apart; red exit 101 and green exit 0 (27 of 27), leased. The 8 CODEX-483 rows (`grep -c 'CODEX-483 |$' docs/stc/stc-51-ui-testing-fixes/artifacts/E0/totals-receipt.md` prints 8) are gone in the receipt's operator run: operator-2 root differences 10 -> 2, both CODEX-480 (run output not kept, so the 0 is the receipt's figure). YouTrack already `Done`. Receipt: `artifacts/epic_9/E9.9_cycle_receipt.md`. Found cards: none. Worktree, branch and build folder already removed; no remote branch.
- 2026-12-28 E9.8 (CODEX-477, also CODEX-478, CODEX-479) run 3, checker attempt 1: verdict complete. Commits a442f09f0b9 (gate file) and 28104285957 (receipt, retro event) are ancestors of origin/tranche-51 and touch only Owns plus the retro event (`git diff --name-only 8f6f72436de 28104285957` lists 3 files). The green run's commit 1a9426895e8 has the same gate file (`git diff 1a9426895e8 a442f09f0b9 -- apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs | wc -l` prints 0). Kinds (1) and (3) are read where the sheet holds them. In the receipt's operator run (output not kept), CODEX-477 went 14 -> 4 and CODEX-478 20 -> 8; the 8 left are the class-skill +3 of E9.5 (CODEX-475). Kind (2): the sheet holds no uses number for a known spell (`spell_use.rs:97`), 18 rows left. The test-first times = 1 was dropped because it made ruled rows stale (34 ruled rows: `awk -F'\t' '$2 ~ /knownspells.*\.times$/' scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv | wc -l`); a retro correction is logged. Owed by the lead under the criterion's last clause: an engine card for the 4 class-feature lines the sheet lacks (precisestrikelight, precisestrikeonehanded, gunslingerbatteredgunbatteredmusket, gritpanacheluck); for the 18 known-spell times rows, a question to the operator, because D-16 Q-6 keeps the old rows open until he rules. Receipt: `artifacts/epic_9/E9.8_cycle_receipt.md`. Found cards: none filed (`subtask of: CODEX-439 summary: "Found in E9.8"` gives 0). Worktree, branch and build folder already removed; no remote branch.
- 2026-12-28 E9.13 (CODEX-497) run 3, checker attempt 1: verdict blocked-escalated. Commit a01f4b73908 (the owned lookup `SPELL_BOOK_LABELS[entry.book] ?? entry.book` in `mapSpellCatalogEntries`, its tests, the receipt) is on `stc51/e9-13` only (`git log origin/tranche-51..origin/stc51/e9-13 --oneline` prints it; not an ancestor of origin/tranche-51). The claim holds: the narrowed-class picker builds its detail in `buildSpellPickerOffering`, `apps/desktop/src/characterHub/spellsTabModel.ts` (`git show origin/tranche-51:apps/desktop/src/characterHub/spellsTabModel.ts | grep -n 'entry.book'` prints lines 600 and 626), owned by no card; and `spellPickerOffering.test.ts` line 147 expects `'CRB · Enchantment · Lowest class level 1'` from the owned path, so the owned part alone turns that test red. Not landed, so the criterion is not met on the screen. Receipt gaps for the next attempt: the four no-stub checks are summarised, not pasted; the runs carry no exit codes; no screen evidence. YouTrack stays `Open`, tag `needs-todd`, the question commented. Receipt: `artifacts/epic_9/E9.13_cycle_receipt.md` (on `stc51/e9-13`). Found cards: none. Worktree `stc51-e9-13` and branch kept, because they hold the unmerged commit.
- 2026-12-28 E3.1 (CODEX-451) run 3, checker attempt 2: verdict complete. Commits 1009aef3f7c (red tests), bfa15dcaf38 (one list, preview, Load, Delete), 91c7da58195 (core row save time, owned per D-27) and the receipt commits ed8122f6694, 181c081245b, cd0f68ceb96, f78893b4d15 are ancestors of origin/tranche-51. Across the 7 commits the diff touches 12 files: the 10 owned files, the receipt and the retro file (`for s in 1009aef3f7c bfa15dcaf38 91c7da58195 ed8122f6694 181c081245b cd0f68ceb96 f78893b4d15; do git show --format= --name-only $s; done | sort -u | wc -l`). The receipt now names the landed SHAs and maps the old ones (attempt 1's defect is fixed). The name guard gives `stdin 755 lines, 0 hits` on `git diff 1009aef3f7c~1 91c7da58195`. Nit, not blocking: the receipt's Figures and Row-count sections still quote 1460 inventory rows from run 2. The inventory holds 1464 at bfa15dcaf38 (`git show bfa15dcaf38:docs/testing/test-inventory.tsv | awk 'NR>1&&NF{n++} END{print n}'`). YouTrack stays `Done`, checker comment added. Receipt: `artifacts/epic_3/E3.1_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E3.1"` gives 0). Worktree, branch and build folder already removed; no remote branch.
- 2026-12-28 E9.3 (CODEX-489, also CODEX-485, CODEX-486, CODEX-490) run 3, checker attempt 1: verdict blocked-escalated. Commits 02a1301ba6e (red tests), a4816e76f53 (fix), 6d17ae4e0ba and 1484d68d583 (receipt, retro events) are ancestors of origin/tranche-51 and touch only Owns plus the receipt and `docs/retro/events/stc51-e9-3.jsonl` (`git show --stat` of each). Three lines landed: the mace and light shield read the two-weapon rows +7/+2 and +3, the light crossbow -2 fired with one hand (CRB p.145), the pepperbox rifle no -4 (UC p.9). Desktop gate: 8 of the card's 17 E0 §7 rows gone, 0 added (`comm -23`/`comm -13` of `$HOME/scratch-stc51-e9-3/{base,after}/operator-<n>.differences.tsv`; 58 -> 55 and 82 -> 77 by `awk 'END{print NR}'`), re-derived by the checker. Remaining, both on the card with tag `needs-todd` (Q-13): the darkwood buckler line (CODEX-485, 9 rows; PCGen's Inner Sea Primer data against the CRB rule) and the Weapons tab's two-weapon figures (`apps/desktop/src/characterHub/weaponsTabModel.ts`, owned by no card). Receipt defects for the next attempt: its Commit SHA field names the pre-rebase SHAs 52204e96ba6 and 431d12a6553, not the landed ones; the red and green runs carry no exit codes. YouTrack stays `Open`, tag `needs-todd`. Receipt: `artifacts/epic_9/E9.3_cycle_receipt.md`. Found cards: none. Worktree, branch and build folder already removed by the card agent.
- 2026-12-28 E1.3 (CODEX-446) run 3, checker attempt 1: verdict blocked-escalated. Commit 03af663c3e6 (the receipt and `docs/retro/events/stc51-e1-3.jsonl`; no production change) is an ancestor of origin/tranche-51; the red test `gm_award_lines_are_misc_picks_once_per_time_taken` is commit 2f5cf533450 on `stc51/e1-3` only (`git log origin/tranche-51..origin/stc51/e1-3 --oneline` prints it), red at its first assertion (no GM award is a custom record), exit 101, leased. The card's own first step stopped it: the engine holds a Misc `gm_awards` pick and `+1 Bonus Feat` adds its slot (2 -> 3), but two `+1 CON Score Bonus` picks leave Constitution 14 and Fortitude 4 (uncommitted probe, quoted in the receipt). Checked by reading: `apply_human_ability_bonus` (`src/rules_core/pilot_compute/class_shared_core.rs:2743`) adds only the human bonus and the class boosts, and `git grep -n 'BonusTarget::Ability' origin/tranche-51 -- 'src/rules_core/*.rs' 'apps/desktop/src-tauri/src/*.rs' | grep -v sf_` prints 3 lines, none a fold of a held pick (one monster/internal_flag fold, one test, one label). The fix is in `src/rules_core/`, outside Owns: Q-14 below, on the card (tag `needs-todd`, State `Open`). The criterion is not met: nothing landed in `map.rs`. Receipt: `artifacts/epic_1/E1.3_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E1.3"` gives 0). Worktree `stc51-e1-3` and branch kept (they hold the unmerged red test); build folder already removed.
- 2026-12-28 E9.11 (CODEX-472) run 3, checker attempt 1: verdict complete. Commits 522bff1e08d (run.sh), 552538be1f6 and a30b675522e (receipt, retro event) are ancestors of origin/tranche-51 and touch only Owns plus the retro event (`git diff --name-only 03af663c3e6 a30b675522e` lists 3 files). `run.sh --compare` sets aside the `WEAPON.<i>` and `pcg.gear.<n>` numbering and keys each weapon's lines by its name. `run.sh --operator` exports each sample twice and exits 3, naming the lines, when the two exports differ. The first branch of the criterion holds: two `--operator` runs gave byte-identical exports for 2 of 2 samples (the receipt's figure; the exports were kept outside the repo). Correction to the card: the export that moved is the first sample's (Skald 8 / Shifter 1). Its Shifter Claw applies both the Small and the Medium template, and PCGen's data gives `Shifter Claw 2 (Small)` PRESIZEEQ:S 1d3 and `(Medium)` PRESIZEEQ:M 1d4 (re-read by the checker in `uw_templates.lst`). The right die is 1d3. PCGen exports 1d4 at the pin. The buckler exports 1d3. No gate row reads the claw (`grep -i claw parity/gate.log` prints nothing). Audits 2 to 4 were re-run on `03af663c3e6..a30b675522e` and are clean (name guard: `stdin 248 lines, 0 hits`). Nit: the red/green and `--operator` runs were bare `bash run.sh`, not through `RUN_TESTS_GUESTS= scripts/run_tests.sh`. The card's Tests-to-run names the bare command, and the exit codes are real (2, 3, 0). YouTrack already `Done`; checker comment added. Receipt: `artifacts/epic_9/E9.11_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.11"` gives 0). Worktree, branch and build folder already removed; no remote branch.
- 2026-12-28 E9.1 (CODEX-495) run 3, checker attempt 2: verdict partial. Commits 65aab20e5aa (receipt) and e9a909a25ce (retro event) are ancestors of origin/tranche-51 and touch only the receipt and `docs/retro/events/stc51-e9-1.jsonl`. No code changed in this attempt. The status word is now right: partial, State `In Progress`. Defects 1 to 3 of attempt 1 are still open. (1) `git grep -n 'resolve_weapon_damage_breakdown_with_hands' origin/tranche-51 -- apps` prints `character_hub.rs:33` and `:3287`, so the Weapons tab, the print and the desktop gate still read Strength x1 and 2 differences. (2) The gate has not run on landed code. (3) There is no evidence from the tab, the print or the Gear both-hands slot. This is the lead's ordering call, not the operator's: place the four lines in E9.1, fold them into E9.3, or place them after E9.3. Receipt: `artifacts/epic_9/E9.1_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.1"` gives 0). There is no worktree, branch or build folder left to remove.
- 2026-12-28 E9.5 (CODEX-475) run 3, checker attempt 2: verdict partial. Commits 26779696120 and 8039e27bb35 (receipt, retro events) are ancestors of origin/tranche-51. The red test 74e05034b96 and f0e1edf1ac7 is on `stc51/e9-5` only (`git log origin/tranche-51..stc51/e9-5 --oneline` prints both). No fix landed, so the criterion is not met. The three receipt defects of attempt 1 are closed: both answers print and both are Unknown, the four SHAs are named, and the door exit is 101. Re-derived on origin/tranche-51: 9 `Class|<Class>` rows of 3062 in `_defects/unresolved-references.json` (the receipt's python command). Not blocked-escalated: the lead's order is needed, not an operator ruling. Remaining: option A (converter `sheet_rule/`, regenerated `data/sheet_rules`, the 9 fallback rows in `feat_pillar_and_pool_aggregation.rs`, after E9.3), then the green run, the desktop operator gate and the criterion's grep count. YouTrack stays `Open`, comment 7-2986. Receipt: `artifacts/epic_9/E9.5_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.5"` gives 0). Worktree `stc51-e9-5` and branch kept, because they hold the unmerged red test.
- 2026-12-28 E9.12 (CODEX-496) run 3, checker attempt 2: verdict complete. Commits 9c9bbc3dae2 (test), 0b260ae7814 and 0e1d64d660d (receipt) are ancestors of origin/tranche-51 and touch only Owns. The criterion holds on origin/tranche-51: the 3 test modules of character_hub.rs (lines 9797, 10659, 27422) end at a column-0 `}` (9890, 27413, 28796), and 19 top-level functions lie between the first two (`awk 'NR>9890 && NR<10659 && /^(pub(\([a-z]+\))? )?(async )?fn /{n++} END{print n}' apps/desktop/src-tauri/src/character_hub.rs`). The attempt-1 receipt defects are closed: the receipt names 9c9bbc3dae2, red exit 101 and green exit 0 both ran through the lease wrapper, and both audit bases and the four no-stub checks are pasted. The name guard on the card's test file plus receipt reads 84 lines with 0 hits. YouTrack set to `Done`, comment 7-2988. Receipt: `artifacts/epic_9/E9.12_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.12"` gives 0). No worktree, branch or build folder left to remove.
- 2026-12-28 E9.1 (CODEX-495) run 3, checker attempt 3: verdict partial. Commit 31743f62497 (receipt "Attempt 3", deferral retro event) is an ancestor of origin/tranche-51 and touches only the receipt and `docs/retro/events/stc51-e9-1.jsonl`; no code changed. Defects 1 to 3 of attempt 1 stay open: `git grep -n 'resolve_weapon_damage_breakdown_with_hands' origin/tranche-51 -- apps` still prints `character_hub.rs:33` and `:3287`, so the tab, the print and the desktop gate still read Strength x1 and 2 differences; the gate has not run on landed code; no tab, print or Gear both-hands evidence. Third attempt on the same wait: redispatch cannot close it (AGENTS.md rule 8). The lead must order the four character_hub.rs lines (grant to E9.1, fold into E9.3, or place them; E9.3 last touched the file at a4816e76f53 and is Open with needs-todd). YouTrack stays `In Progress`, comment 7-2990. Receipt: `artifacts/epic_9/E9.1_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.1"` gives 0). No worktree, branch or build folder left to remove.
- 2026-12-28 E9.5 (CODEX-475) run 3, checker attempt 3: verdict partial. Commits 26779696120, 8039e27bb35 and 6c1a659a343 (receipt, retro events) are ancestors of origin/tranche-51; the red test 74e05034b96 and f0e1edf1ac7 is on `stc51/e9-5` only (`git log --oneline origin/tranche-51..origin/stc51/e9-5` prints both). No code changed; the criterion is not met. The status word is now partial (attempt-2 defect 2 closed). Re-derived on origin/tranche-51: 9 `Class|<Class>` rows of 3062 (the receipt's python command), 0 records cite `acg_abilities_globalvar.lst:13`, 9 fallback rows at `feat_pillar_and_pool_aggregation.rs:973`, and no commit touched `sheet_rule`, `data/sheet_rules` or `src/rules_core` since 8e692096206. Third attempt on the same wait: redispatch cannot close it (AGENTS.md rule 8). The lead must order option A (converter card owning `crates/codex-ingest/src/pcgen_import/sheet_rule/`, regenerated `data/sheet_rules`, the 9 fallback rows, after E9.3). YouTrack stays `Open`, comment 7-2992. Receipt: `artifacts/epic_9/E9.5_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.5"` gives 0). Worktree `stc51-e9-5`, branch and build folder kept, because they hold the unmerged red test.
- 2026-12-28 E7.2 (CODEX-463) run 3, checker attempt 2: verdict complete. Commits 50686ad669e (code and test) and daec60b83bb (receipt) are ancestors of origin/tranche-51. The code diff touches only the three Owns files (`git diff --name-only f2739ffb086 50686ad669e`). Sentence 1: the mount skips its read when `detailHoldsEngineRecordsFor` holds. `CharacterHubPage.tsx:322` is the only `<CharacterSheet` caller (`grep -rn '<CharacterSheet\b' apps/desktop/src --include=*.tsx`). Sentence 2: 9 doubled reads were removed, the sale handler included (`git show 50686ad669e -- apps/desktop/src/characterHub/CharacterSheet.tsx | awk '/^-.*await refreshEngineRecords\(\);/{n++} END{print n}'`). 0 are left on origin/tranche-51. Sentence 3: the receipt's tab-timing table compares the parent f2739ffb086 with 50686ad669e. On both rows an open goes from 3 to 1 `load_saved_character`, and the Gear move goes from 2 to 1. This table was not re-derived, because the smoke logs are deleted. Attempt-1 defects 2 and 3 are closed: red exit 1 and green exit 0 ran through the door, and the audits are pasted. The card commit has 0 name-guard hits (`git show 50686ad669e | python3 scripts/name_term_guard.py --scan-stdin`). Nit: the receipt's top "Does not cover" (1) and (2) still describe attempt 1. YouTrack was already `Done`; checker comment 7-2994 added. Receipt: `artifacts/epic_7/E7.2_cycle_receipt.md`. Found cards: CODEX-498 (`subtask of: CODEX-439 summary: "Found in E7.2"` gives 0, because its title does not carry the phrase). The checker added CODEX-498 to the board. Worktree `stc51-e7-2` removed. There was no build folder and no remote branch.
- 2026-12-28 E3.2 (CODEX-452) run 3, checker attempt 1: verdict complete. Commits ac5db874b19 (red test), 0688b5bed6a (change) and 1aa82836d3f (receipt) are ancestors of origin/tranche-51 and touch only the five Owns files plus the receipt (`git diff --name-only ac5db874b19^ 1aa82836d3f`). Clone, Export and Import of a pack row are wired from the Load list buttons to `pack_clone_character`, `pack_export_character` and `pack_import_character` (registered in main.rs); the id passes `character_path`; an unstored pack is refused with the store's lines and nothing is saved; the screen asks the pack import first and only `NotPackCharacter` reaches the core import. Audits 1 to 4 re-run on the card range are clean (name guard `stdin 392 lines, 0 hits`; 366 on the code commits as the receipt says). 17 passed + 1 ignored matches 18 `#[test]` in character.rs (`awk '/#\[test\]/{n++} END{print n}'`). No screen-test run: the receipt says the built-app proof is E8.1's. Not re-run after the rebase (no other commit touched the Owns files: `git log --oneline -3 origin/tranche-51 -- <Owns>`). YouTrack already `Done`; checker comment 7-2997. Receipt: `artifacts/epic_3/E3.2_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E3.2"` gives 0). Worktree, branch and build folder already removed.
- 2026-12-28 E9.2 (CODEX-474) run 3, checker attempt 1: verdict complete. Commits 659faecd101 (code and test) and 917e665d0d7 (receipt) are ancestors of origin/tranche-51 and touch only the four Owns files plus the receipt (`git diff --name-only 659faecd101^ 917e665d0d7`). 659faecd101 holds the same patch as the pre-rebase 0d1b30eccb5. The one-time move writes through `onChange(write, false)` and re-reads the held list after each write. It calls `refresh` (`handleGearRefresh`: the sheet re-read and `load_character_custom`) once, after the last write, and not at all when nothing is to move. A failed refresh adds one line to the note. Re-derived from `$HOME/smoke-stc51-e9-2/results.json` (python count over `timings`): on Gear, sample-1 has 4 `move_equipment_copy` and 1 `load_saved_character` (51,800 ms), and sample-2 has 3 and 1 (8,094 ms). Spells takes 6,896 and 5,522 ms, over D-7, with no gear write. No `move_equipment_copy` appears outside Gear on any of the 18 timing entries per row. The before figures match the E0 tab-switch receipt, line 171. Audits 1 to 3 on `659faecd101^..917e665d0d7` are clean. Nits: (1) red and green ran as plain `npm test`, not through `scripts/run_tests.sh`, and give no exit codes. (2) The receipt pastes the picker's existing file name `cyberpunkSheetModel.test.ts`, a guarded word (`git diff 659faecd101^ 917e665d0d7 | python3 scripts/name_term_guard.py --scan-stdin` gives 1 hit at stdin:294). The receipt's 0 hits counted the code diff only. (3) The Commit SHA field names the pre-rebase SHA, with a grep that finds the tranche SHA. YouTrack already `Done`; checker comment 7-2999. Receipt: `artifacts/epic_9/E9.2_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.2"` gives 0). Worktree, branch and build folder already removed; no remote branch.
- 2026-12-28 E2.1 (CODEX-448) run 3, checker attempt 1: verdict partial. Commits ba8accb9bd0 (code and test) and 71c0372d875 (receipt) are ancestors of origin/tranche-51 and touch only the six Owns files plus the receipt (`git diff --name-only ba8accb9bd0^ 71c0372d875` lists 7). Met: the Attack cell reads every `combat.weapon_iterative_attack.<line>.<n>` row; the Melee and Ranged tiles read the baseline then `combat.baseline_<kind>_iterative_attack.<n>`; a band reads its far distance and its own row value (the engine's first attack less the band penalty, `damage_total.rs:2641`). Defect: a thrown weapon's full attack is gone from the screen. Its bands come from the `<w>thrown` line, the Attack cell shows the melee line, and the thrown line's `combat.weapon_iterative_attack.<w>thrown.<n>` rows (`pilot_compute_corpus.rs:1804`) are read nowhere. Before this change they printed in the band text. This breaks "thrown weapon ... with the full attack shown once beside the bands". Fix: add `bandAttacks` from the thrown line's iterative rows and print it once at the head of the bands, test first in verifiesAThrownWeaponReadsItsRangeAndBandsFromItsThrownLine. Screen row red only on old words (E8.1 owns spec.json); 0 sample-name hits in the two commits. YouTrack set back to `In Progress`, comment 7-3002. Receipt: `artifacts/epic_2/E2.1_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E2.1"` gives 0). Worktree, branch, build folder and remote branch already removed.
- 2026-12-28 E2.1 (CODEX-448) run 3, checker attempt 2: verdict complete. Commits ba8accb9bd0 (code and test), 71c0372d875 (receipt) and 2eb3c2f2bee (thrown fix, receipt section) are ancestors of origin/tranche-51 and touch only the six Owns files plus the receipt (`git diff --name-only 63958244117 2eb3c2f2bee -- apps docs/stc/stc-51-ui-testing-fixes/artifacts` lists 7). Attempt-1 defect closed: `bandAttacks` reads the thrown line's `combat.weapon_iterative_attack.<w>thrown.<n>` rows (`pilot_compute_corpus.rs:1804`) only when the bands come from that line, and CharacterSheet.tsx prints it once at the head of the bands ("Full attack +14/+9/+4"); the thrown test asserts it. Audits 1 to 3 and the four no-stub checks re-run by the checker on `63958244117..2eb3c2f2bee` are clean (name guard `stdin 332 lines, 0 hits`). Picker re-derived over the six files: `6 changed files; 15 test files picked`, 11 frontend, as the receipt says. Nits: (1) the fix's red and green ran as `node scripts/run-tests.mjs`, not through `scripts/run_tests.sh`, with no exit codes, and only 2 of the 11 picked frontend files ran after the CharacterSheet.tsx change; (2) the receipt's Commit SHA field and pasted audits predate 2eb3c2f2bee; (3) in weaponsTabModel.ts the `bands` doc comment now sits above `bandAttacks`. No screen proof of the thrown cell (no sample throws; the receipt says so). YouTrack set to `Done`, comment 7-3005. Receipt: `artifacts/epic_2/E2.1_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E2.1"` gives 0). Worktree `stc51-e2-1`, local and remote branch `stc51/e2-1` removed; no build folder.
- 2026-12-28 E9.13 (CODEX-497) run 4, checker attempt 1: verdict partial. Commits 78feb64c981 (owned lookup in `mapSpellCatalogEntries`, fallback test, receipt) and f5819d9587e (the same lookup in `buildSpellPickerOffering` and `describeSpellSchoolAndLevel`, expected strings moved to titles, receipt) are ancestors of origin/tranche-51 and touch only the five Owns files plus the receipt (`git diff --name-only 57e1dc8b3d2 f5819d9587e` lists 6). The code holds: all three detail builders the Spells tab reads (callers `CharacterSheet.tsx` 1235, 3131, 3137, 3142) now read `SPELL_BOOK_LABELS[entry.book] ?? entry.book`. The checker re-ran audits 1 to 3 and the four no-stub checks on `57e1dc8b3d2..f5819d9587e` and all came back clean (name guard `stdin 238 lines, 0 hits`; the receipt says 243). Remaining, the same gaps attempt 1 named, not closed: (1) the tests ran as bare `npm test`, not through `scripts/run_tests.sh`, and show no exit codes; (2) the audit output and the four no-stub checks are summarised as "OK_AUDITS", not pasted; (3) there is no screen proof for a Screen card (§6), and no named E8.1 row; (4) the picker output is not pasted, and the Commit SHA field holds a command. Process: the agent force-pushed `stc51/e9-13`, and the "NOT for landing" wip commit 78feb64c981 is in tranche history. YouTrack set back from `Done` to `In Progress`, comment 7-3019. Receipt: `artifacts/epic_9/E9.13_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.13"` gives 0). Worktree already removed; no build folder; local and remote `stc51/e9-13` kept at f5819d9587e for the next attempt.
- 2026-12-28 E9.1 (CODEX-495) run 4, checker attempt 1: verdict complete. Commits 5db4c2b8ad0 (the D-34 wiring in `character_hub.rs`: the import, the `both_hands` line, the argument; 4 lines added, 2 removed), e3418259425 and 1325b8bdecb (receipt) are ancestors of origin/tranche-51 (`git merge-base --is-ancestor`). The code diff changes only `character_hub.rs`. The engine half 34a7ece3a6c is landed, and its test asserts both hands x1.5, one hand x1 and no feat x1.5. `git grep resolve_weapon_damage_breakdown_with_hands origin/tranche-51 -- apps` prints nothing. The receipt shows the gate run on the landed code (pre-rebase cd9be752178, leased): exit 0, `55 builds, differences sum 0`, no list file changed. The rebase brought only TypeScript and docs (`git diff --name-only 57e1dc8b3d2 d7a78e122a2`). By D-34 the Weapons tab, print and Gear-slot evidence belongs to E8.1 (CODEX-469). YouTrack stays `Done`, checker comment 7-3021. Receipt: `artifacts/epic_9/E9.1_cycle_receipt.md` ("Run 4"). Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.1"` gives 0). There was no worktree, branch or build folder left to remove.
- 2026-12-28 E9.13 (CODEX-497) run 4, checker attempt 2: verdict complete. Commits 78feb64c981, f5819d9587e (code, tests, receipt) and 7d5891d609e (receipt, retro event `docs/retro/events/stc51-e9-13.jsonl`) are ancestors of origin/tranche-51 (`git merge-base --is-ancestor`). The five attempt-1 gaps are closed. Red and green ran through `scripts/run_tests.sh` with exit codes: red EXIT 1, 0/3 files; green EXIT 0, 9/9 files; typecheck EXIT 0. The audits are pasted, and so are the picker output and the SHAs. The name guard reads `stdin 238 lines, 0 hits`, re-run by the checker on `57e1dc8b3d2..f5819d9587e`, where OK_NO_TOKENS and OK_NO_PACKAGE_NAMES were also re-run clean. The retro incident is logged (wip-commit-landed-force-push). The screen proof is named for E8.1, as E3.2 and E2.2 were: E8.1 checks for a title such as "Core Rulebook" in the picker detail line. YouTrack set to `Done`, comment 7-3023. Receipt: `artifacts/epic_9/E9.13_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.13"` gives 0). Worktree `stc51-e9-13` and remote branch `stc51/e9-13` removed; no build folder.

- 2026-12-28 Lead's planning step after run 3 (wf_853010d4-551): rulings D-33 to D-41 (`decisions.md`). D-33: E1.3 owns `class_shared_core.rs` and `skill_allocation.rs` (Q-14 option (a)). D-34: E9.1 owns `character_hub.rs` for its wiring lines and is first in that file; the gate runs once on landed code; the screen and print evidence moves to E8.1. D-35: the converter gap is the new card E9.14 = CODEX-499, after E9.3; E9.5 waits on it. D-36: E9.13 owns the Spells tab model and its two tests (Q-12 option (a)). D-37: E9.3 owns the Weapons tab model (Q-13 question 2, option A). D-38: no bash with a buckler, by the operator's answer 1 of the PCGen import package (`docs/stc/stc-47-pcgen-import/decisions.md` §7.11); the second sample's buckler rows become ruled rows (Q-13 question 1). D-39: E9.7 stays `needs-todd` and is not in run 4; E7.6 no longer waits on it. D-40: the claim rule (`workflow-instruction.md` §2.2 step 5a; `artifacts/claims.tsv`). D-41: the waits of the open cards, set again (the command of D-41 prints `17 open cards; 12 pairs share a file; 0 without a wait`). YouTrack: CODEX-499 made and on the board; tag `needs-todd` off CODEX-446, 489, 497; the ruling comments are 7-3008 to 7-3015; links and descriptions as `youtrack.md` §7 "Run 4" says. No code changed and no test ran.
- 2026-12-28 E1.3 (CODEX-446) run 4, checker attempt 1: verdict partial. Commits 626047d5ed5 (red test), 79d7bbfb37b (engine folds + import), a8d9e03cc2e (retro), f360e87acaa (receipt), all ancestors of origin/tranche-51. Met: two `+1 CON Score Bonus` picks fold +2, so on the second sample hp 126, Fortitude +9 and CON 18 are equal in the desktop gate; no GM award is a custom feat; the feat slot; Add Language adds only a missing language; the hp, save.fortitude and stat.CON rows are gone from the operator list (`awk -F'\t' '$2=="hp"||$2=="save.fortitude"||$2=="stat.CON"' explained_desktop.tsv | wc -l` gives 0; the `.pre-e1.3` copy has 3). Not met: Bluff and Knowledge (planes) +1 on screen and print. `misc_pick_skill_ranks` has no shipping caller (`git grep -n misc_pick_skill_ranks origin/tranche-51` lists only its definition and 2 tests). The sheet's `push_skill_total_rows` (`apps/desktop/src-tauri/src/character_hub.rs`) needs the receipt's 3-line patch, and that file is not this card's (D-34 order). Also open: 2 gate-name rows (`pcg_import_parity_desktop.rs`, E9.8's file) and 1 Add Language row (needs a codex-rule row or a ruling). Defect to fix next attempt: the new fn is placed between `character_level`'s doc comment and its fn (`src/rules_core/skill_allocation.rs:631-641`). Receipt: `artifacts/epic_1/E1.3_cycle_receipt.md`. Found cards: CODEX-500 and CODEX-501, added to the board by the checker. Worktree `stc51-e1-3` and its build folder are kept.
- 2026-12-28 E9.4 (CODEX-491, also CODEX-492) run 4, checker attempt 1: verdict blocked-escalated. Commit 68265d0a314 (receipt, retro correction `docs/retro/events/stc51-e9-4.jsonl`) is an ancestor of origin/tranche-51; no code changed (`git show --stat 68265d0a314` lists 2 files). The criterion's stop branch applies: on all four rows PCGen's figure is not the book's rule. Re-derived in the pinned PCGen checkout: `uw_abilities_class.lst` line 14 holds `ShifterClawDamage|3|PRESIZEEQ:S` and `|4|PRESIZEEQ:M` (p.26); the first sample holds both claw templates (`grep -n TEMPLATESAPPLIED`, lines 92 and 94); `WeaponToken.java:2255` skips THROWN and RANGED at range -1; the oil record is `DAMAGE:1d6`, p.157. The 4 rows are totals-receipt §7 rows 107, 108, 109 and 113. 0 sample-name hits in the commit. Question Q-15 under Open blockers; CODEX-491 stays `Open` with `needs-todd`, checker comment 7-3032. Receipt: `artifacts/epic_9/E9.4_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.4"` gives 0). Worktree, branch and build folder already removed; no remote branch.
- 2026-12-28 E9.3 (CODEX-489, also CODEX-485, CODEX-486, CODEX-490) run 4, checker attempt 1: verdict complete. Commits ea8670a652a (tests), b88b14a464b (`combat.two_weapon_attack.<line>.<n>` rows; the Weapons tab's Attack cell shows them beside the single attack) and 2329aec9b4b (receipt) are ancestors of origin/tranche-51. They touch only Owns plus the receipt (`git show --stat` of each). Pre-rebase 7fb38966608/e0522f14132 are byte-equal on the four owned files (`git diff --stat` prints nothing). Re-derived: 17 card rows in E0 §7 (the receipt's awk); 91 committed buckler rows (`grep -c`); the samples' desktop list gained 9 `weapon.buckler_darkwood*` rows, all `ruled` with the committed text, and lost 0 (`diff` against `.pre-e9-3`). The built app's screen text (`$HOME/smoke-stc51-e9-3`) reads `+11/+6 (two-weapon +7/+2)`, `+11/+6 (two-weapon +3)`, `+8/+3` and `+18/+13/+8`, with no darkwood line. Audits are clean, with 0 sample-name hits. Receipt nits (no criterion gap): `grep -ci buckler` on the second sample's screen text gives 4, not 0, and every hit is "Swashbuckler" (`grep -ic darkwood` = 0). The frontend red and green runs used a bare `npm test`, not the door, and the red runs carry no exit code. YouTrack: Done (already set by the card), checker comment 7-3037. Receipt: `artifacts/epic_9/E9.3_cycle_receipt.md`. Found cards: none (`subtask of: CODEX-439 summary: "Found in E9.3"` gives 0). Worktree, local branch and build folder were already removed; the remote branch `stc51/e9-3` was deleted by the checker (merged by content).
- 2026-12-28 E1.3 (CODEX-446) run 4, checker attempt 2: verdict partial. Commits 9390723bb3c (claim of `pcg_import_parity_desktop.rs` in `artifacts/claims.tsv`), 0e69f9ecbf3 (the doc comment is back above `fn character_level`), f16b1a966b5 (gate name rule `abilities_by_their_names` with its inline test) and e61a51d35e0 (receipt and retro), all ancestors of origin/tranche-51. The attempt-1 defects are fixed: the doc comment and the pasted picker and audit output. The 2 gate-name rows are closed, so 7 of the card's 13 rows are closed. Desktop gate, second sample: 270 -> 274 equal (the receipt's printed lines). Not met: Bluff and Knowledge (planes) +1 on screen and print. `git grep -n misc_pick_skill_ranks origin/tranche-51 -- '*.rs'` still lists no shipping caller. (a) 5 skill rows need the lead to grant `apps/desktop/src-tauri/src/character_hub.rs` for the receipt's 3 prepared lines (E9.3 is now Done; E2.3 and E7.6 still own the file). (c) 1 Add Language row needs a lead ruling, (A) a Misc pick in map.rs or (B) a codex-rule row. Both are on the card, comment 7-3042. Receipt: `artifacts/epic_1/E1.3_cycle_receipt.md`. Found cards: CODEX-500 and CODEX-501 (from attempt 1; no new ones). The worktree `stc51-e1-3`, its branch and the build folder are kept.

## TODO

Every card of the plan, 32 of 32
(`python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count']['all'])"`). Ready at go, because they
wait for nothing and carry no tag `needs-todd`: E0.1 (done), E0.4 (done), E2.2 (done), E3.3 (done), E4.1 (done), E5.1 (done), E6.1 (done), E6.3 (done).

Run 3 (2026-12-28, D-32). The plan now holds 45 cards (the same command prints 45): the 13 cards of E9 are added.
Open plan cards: E1.3, E1.4, E2.1 (done), E2.3, E3.1 (done), E3.2 (done), E7.2 (done), E7.6, E7.7, and E8.1 to E8.3 (closure, after run 3).
Open found cards: E9.1 to E9.13 (E9.2 done). Ready at the start of run 3, because every wait is met: E1.2, E3.1, E7.2, E9.1, E9.3,
E9.5, E9.7, E9.8 (done), E9.9 (done), E9.11 (done), E9.12 (done), E9.13. Not in run 3: CODEX-480, CODEX-481, CODEX-482 (tag `needs-todd`), CODEX-473.

Run 4 (2026-12-28, D-33 to D-41). E9.14 is added to the plan; its card count is the command at the top of this section. Dispatched:
E1.3, E1.4, E2.3, E7.6, E7.7, E9.1, E9.3, E9.4, E9.5, E9.6, E9.10, E9.13, E9.14. Ready at its start: E1.3, E9.1, E9.13.
Not in run 4: E9.7 (CODEX-487), CODEX-480, CODEX-481, CODEX-482 (tag `needs-todd`), CODEX-473. E8.1 to E8.3 come after it.

## DONE

E0.1 (CODEX-440), E0.2 (CODEX-441), E0.3 (CODEX-442), E0.4 (CODEX-443), E2.2 (CODEX-449), E3.3 (CODEX-453), E5.1 (CODEX-455), E5.2 (CODEX-456), E6.2 (CODEX-460), E6.3 (CODEX-461), E7.3 (CODEX-464), E1.1 (CODEX-444), E5.3 (CODEX-457), E7.5 (CODEX-466), E7.1 (CODEX-462), E5.4 (CODEX-458), E7.4 (CODEX-465), E6.1 (CODEX-459), E4.1 (CODEX-454), E1.2 (CODEX-445), E9.9 (CODEX-483), E9.8 (CODEX-477, CODEX-478, CODEX-479), E3.1 (CODEX-451), E9.11 (CODEX-472), E9.12 (CODEX-496), E7.2 (CODEX-463), E3.2 (CODEX-452), E9.2 (CODEX-474), E2.1 (CODEX-448), E9.1 (CODEX-495), E9.13 (CODEX-497), E9.3 (CODEX-489, CODEX-485, CODEX-486, CODEX-490).

## Discovered

CODEX-472 (Found in E0.1). CODEX-473, CODEX-474 (Found in E0.4). CODEX-475 to CODEX-494 (Found in E0.3). CODEX-495 (Found in E7.5). CODEX-496 (Found in E7.4). CODEX-497 (Found in E6.1, filed 2026-12-28). CODEX-498 (Found in E7.2, filed 2026-12-28). CODEX-499 (Found in E9.5, filed 2026-12-28 by the lead: card E9.14, D-35).

Planned 2026-12-28 (D-32), status TODO: E9.1 CODEX-495; E9.2 CODEX-474; E9.3 CODEX-489 with CODEX-485, 486, 490; E9.4
CODEX-491 with CODEX-492; E9.5 CODEX-475; E9.6 CODEX-488; E9.7 CODEX-487; E9.8 CODEX-477 with CODEX-478, 479; E9.9
CODEX-483; E9.10 CODEX-494 with CODEX-484, 493; E9.11 CODEX-472; E9.12 CODEX-496; E9.13 CODEX-497. Closed: CODEX-476
(`Done`, by E1.1). Waiting for the operator: CODEX-480, CODEX-481, CODEX-482. No card: CODEX-473 (retrospective).

## Status matrix

| Card | YouTrack | Tier | State | Receipt | Commit |
|---|---|---|---|---|---|
| E0.1 | CODEX-440 | opus | `Done` | complete (attempt 1) | 126a75ac129, 987d0062efc |
| E0.2 | CODEX-441 | opus | `Done` | complete (attempt 1) | 93903e2f5be, bb929c35d47, b7ec46d4144 |
| E0.3 | CODEX-442 | opus | `Done` | complete (attempt 1) | e0998033573, bdb3c017d0a, aec98a946f7 |
| E0.4 | CODEX-443 | opus | `Done` | complete (attempt 2) | 9063081b424, 7f4f1fc3331, 3b29895bef9, 402a6f05b31, bc05698856b, 0a9d4de4802, 797a7b2c618; 7c5a837baa2, 2c4c2cf209b, 0f289ecf41d, a6eb6a86ad2, 587994d0e43, 52376270b19, 6693b1196b6 |
| E1.1 | CODEX-444 | opus | `Done` | complete (attempt 1) | d5bd4d4c143, a7c76fb626b, f30d00a2c57, dee41f185b7 |
| E1.2 | CODEX-445 | opus | `Done` | complete (run 3, after D-28) | 2c88ab53484, 5e42b11a61a, 37d4aca43f1; b72eb84397c, 92730132cb5, f21b9a76611 |
| E1.3 | CODEX-446 | opus | `In Progress` | TODO: run 4 partial, attempt 2 (7 of 13 rows); skill rows wait on a lead grant of character_hub.rs, Add Language on a ruling | 626047d5ed5, 79d7bbfb37b, f360e87acaa, 0e69f9ecbf3, f16b1a966b5, e61a51d35e0 |
| E1.4 | CODEX-447 | opus | `Open` | not started | — |
| E2.1 | CODEX-448 | sonnet | `Done` | complete (attempt 2) | ba8accb9bd0, 71c0372d875, 2eb3c2f2bee |
| E2.2 | CODEX-449 | opus | `Done` | complete (attempt 1) | 82be6d848bd, 71f3a8da2aa, 26b8606420f, cad7e91cb62, 8541b40b881 |
| E2.3 | CODEX-450 | opus | `Open` | not started | — |
| E3.1 | CODEX-451 | opus | `Done` | complete (run 3, checker attempt 2, after D-27) | 1009aef3f7c, bfa15dcaf38, 91c7da58195, ed8122f6694, 181c081245b, cd0f68ceb96, f78893b4d15 |
| E3.2 | CODEX-452 | sonnet | `Done` | complete (attempt 1) | ac5db874b19, 0688b5bed6a, 1aa82836d3f |
| E3.3 | CODEX-453 | sonnet | `Done` | complete (attempt 1) | da7c18c93f3 |
| E4.1 | CODEX-454 | sonnet | `Done` | complete by D-26 (attempt 3; the screen rows are E8.1's) | 0e3fde66383, 8f968345be0 |
| E5.1 | CODEX-455 | sonnet | `Done` | complete (attempt 2) | f7162d4fb51, 6360e5c64bd, 76668b65a6a, 49c28196f71, 1068711e9d3 |
| E5.2 | CODEX-456 | opus | `Done` | complete (attempt 1) | e4a6e48fdb5, 55bb47794f9, 880b58c2010, 6321bf10671, 4fd5786c41c, 15065c372f6 |
| E5.3 | CODEX-457 | sonnet | `Done` | complete (attempt 2) | c1acade21fc, 2632f17bacc, 615be9b2193, 109b0f4f579, 3cb4f8b92ce, 725fe63393c, c5873f5d797; 5f5986e1279, 8888e1719f5, 16222b2c899, a919a76f23d, 3616449fa9e |
| E5.4 | CODEX-458 | sonnet | `Done` | complete (attempt 1) | b1e95c1af6d, d65795a684a, 6ad15f426e7, 2c5da8d3af7 |
| E6.1 | CODEX-459 | sonnet | `Done` | complete (attempt 3, landed by D-25) | 1651bc6c3ba, 68b0d584cd4, 59563a1c8b9; 58d44506171, 6dea194faa3, 65694a872e3 (merge dd95d49b656) |
| E6.2 | CODEX-460 | opus | `Done` | complete (attempt 1) | 581911506a6, fbd92637a61 |
| E6.3 | CODEX-461 | opus | `Done` | complete (attempt 1) | b01fee7e10b, db4cb3657e6, a6e1c8f8425, ef163a6af8e, b8236f93fae |
| E7.1 | CODEX-462 | sonnet | `Done` | complete (attempt 2) | de02d94cc01, 06ebddfc00c, 318977a58e9, 3f2d81978a6, 4628b883bda, f2265034aa0 |
| E7.2 | CODEX-463 | sonnet | `Done` | complete (attempt 2) | 50686ad669e, 5a53394d6ef, ea6363c919b, daec60b83bb |
| E7.3 | CODEX-464 | sonnet | `Done` | complete (attempt 1) | 65e63c3e61d, c11f34731f8 |
| E7.4 | CODEX-465 | opus | `Done` | complete (attempt 2) | 2028ff48f0d, ea5f71ee430, 3a00495b0e0, eb320b4530d, bf12ef58850, ed186badf88, 6f23a9e9c64, b63768bc968 |
| E7.5 | CODEX-466 | opus | `Done` | complete (attempt 1) | 19b91e5863f, a5197eb0a93, 4200eec47db, 5750f2dc35c |
| E7.6 | CODEX-467 | opus | `Open` | not started | — |
| E7.7 | CODEX-468 | sonnet | `Open` | not started | — |
| E8.1 | CODEX-469 | opus | `Open` | not started | — |
| E8.2 | CODEX-470 | sonnet | `Open` | not started | — |
| E8.3 | CODEX-471 | sonnet | `Open` | not started | — |
| E9.1 | CODEX-495 | opus | `Done` | complete (run 4, attempt 1, by D-34; the screen and print rows are E8.1's) | 4396a6aea16, 34a7ece3a6c, 8d0c9bc4666, 62371f94c4a, 5db4c2b8ad0, e3418259425, 1325b8bdecb |
| E9.2 | CODEX-474 | opus | `Done` | complete (attempt 1) | 659faecd101, 917e665d0d7 |
| E9.3 | CODEX-489 (also CODEX-485, CODEX-486, CODEX-490) | opus | `Done` | complete (run 4, attempt 1); screen-test row for E8.1 | 02a1301ba6e, a4816e76f53, ea8670a652a, b88b14a464b, 2329aec9b4b |
| E9.4 | CODEX-491 (also CODEX-492) | opus | `Open` | TODO: attempt 1 blocked-escalated, PCGen's four figures are not the book's rule; waits for Q-15 (operator) | 68265d0a314 |
| E9.5 | CODEX-475 | opus | `In Progress` | TODO: attempt 3 partial, converter gap; D-35: waits for E9.14 | 26779696120, 8039e27bb35, 6c1a659a343 |
| E9.6 | CODEX-488 | opus | `Open` | TODO: not started | — |
| E9.7 | CODEX-487 | opus | `Open` | TODO: attempt 1 blocked-escalated, the row is a 1st-level spell; waits for Q-11 (operator); not in run 4 (D-39) | 4ff5ed68e0f |
| E9.8 | CODEX-477 (also CODEX-478, CODEX-479) | opus | `Done` | complete (attempt 1) | a442f09f0b9, 28104285957 |
| E9.9 | CODEX-483 | opus | `Done` | complete (attempt 1) | 23c68520d8a, bb163f58d07 |
| E9.10 | CODEX-494 (also CODEX-484, CODEX-493) | opus | `Open` | TODO: not started | — |
| E9.11 | CODEX-472 | opus | `Done` | complete (attempt 1) | 522bff1e08d, 552538be1f6, a30b675522e |
| E9.12 | CODEX-496 | sonnet | `Done` | complete (attempt 2) | 9c9bbc3dae2, 0b260ae7814, 0e1d64d660d |
| E9.13 | CODEX-497 | sonnet | `Done` | complete (run 4, attempt 2); screen proof in E8.1 | 78feb64c981, f5819d9587e, 7d5891d609e |
| E9.14 | CODEX-499 | opus | `Open` | TODO: not started; new card of D-35; in run 4, waits for E9.3 | — |

## Open blockers

Q-9 and Q-10 (below the table) are closed by the lead on 2026-12-28 (D-27, D-28: option (a) for each; both are
write-scope questions between cards). Q-1 to Q-7 are answered (operator, 2026-12-27, D-16). The query
`tag: needs-todd subtask of: CODEX-439 #Unresolved` returns CODEX-480, CODEX-481 and CODEX-482 (read 2026-12-28): each
waits for the operator's ruling and is not in run 3 (D-31).

After run 3 (lead, 2026-12-28): Q-12, Q-13 and Q-14 are closed by D-36, D-37 with D-38, and D-33; E9.1's wait and E9.5's
order are closed by D-34 and D-35. **Open for the operator: Q-11 only** (E9.7, CODEX-487), beside CODEX-480, CODEX-481
and CODEX-482. The same query now returns those four.

| # | Question, short | Answer (operator, 2026-12-27) | Card |
|---|---|---|---|
| Q-1 | Languages only in the Bio section: a default print then has none | "Yes, only with Bio ticked" (a) | E5.4 (CODEX-458) |
| Q-2 | A weapon on the mule on page 2? | "If it's equipped or in the pack.   Not items that are stashed" (lead's reading: equipped or in a pack prints on page 2; stashed does not) | E5.3 (CODEX-457) |
| Q-3 | Where page 2's weapons print without the Abilities and Feats section | "A page of their own" (b) | E5.3 (CODEX-457) |
| Q-4 | One one-hand rule for the estoc, bastard sword, katana and dwarven waraxe | "All four weapons" (a) | E2.2 (CODEX-449) |
| Q-5 | No finesse on an estoc held without the exotic feat | "Yes, by the book" (a) | E2.2 (CODEX-449) |
| Q-6 | Old rows marked `codex-rule`, `oracle-departs`, `desktop-computes` | "All are open work" (a) | E0.1 (CODEX-440), E0.3 (CODEX-442) |
| Q-7 | Rule-pack characters under every rule set? | "Always, as today" (a) | E3.1 (CODEX-451) |
| review | A portrait in a rule-pack character's preview at level 1 | "Later package" | E3.1 (CODEX-451); `later_package` |

Closed 2026-12-28 by D-27, option (a). Was open, 2026-12-27: **Q-9, E3.1 (CODEX-451), write scope.** The one Load list sorts core and rule-pack rows newest first
together; a core row on the screen carries only a date label, built in `apps/desktop/src/characterHub/buildCharacterHubListSurface.ts`
(card's Reads, owned by no card). (a) add that file to E3.1's Owns and land `stc51/e3-1` as it is (3 lines, commit
713efc6dc54; the card agent's pick); (b) name another source for each core row's save time; (c) sort the two kinds as
separate blocks (breaks "one sort order"). The question is on the card, tag `needs-todd`.

Closed 2026-12-28 by D-28, option (a). Was open, 2026-12-27: **Q-10, E1.2 (CODEX-445), write scope.** World Traveler (the second sample's trait) is held only as a
converted record, and the engine adds trait bonuses to skill totals only from `src/rules_core/trait_effects.rs`' tables,
so its +1 Diplomacy (criterion (2)) cannot be reached from the card's files. (a) add `src/rules_core/trait_effects.rs` and
`apps/desktop/src-tauri/src/trait_picker.rs` to E1.2's Owns: one `SKILL_CHOICE_TRAIT_BONUSES` row (diplomacy,
knowledge_local, sense_motive, +1), the length pin at `trait_effects.rs:2353` 5 -> 6, the picker's count prose (the card
agent's pick); (b) close E1.2 on the rest and move the +1 to a new engine card; (c) a general engine fold of converted
trait records into skill totals (a larger engine card). The question is on the card, tag `needs-todd`.

Open 2026-12-28, the operator's (D-39: not in run 4; E7.6 no longer waits on this card, E8.1 does): **Q-11, E9.7 (CODEX-487), rule.** The gate row `spell.magicitem.0.touchofthesea.dc` (PCGen 10 / Codex 11) is a
1st-level spell an item grants with no stated DC; PCGen reads every such item spell at level 0. (a) by the book: Codex keeps
11, the row is ruled a PCGen difference and held in the gate's open-work list (the card agent's pick); (b) follow PCGen:
every item spell with no stated DC reads level 0 (Feather Fall 11 -> 10, Detect Thoughts 13 -> 10, Fly 14 -> 10, Freedom of
Movement 16 -> 10; the pinned test changes); (c) close with no change, the difference stays open. E7.6 waited on this card until D-39.
The question is on the card, tag `needs-todd`.

Open 2026-12-28 (E9.4 run 4, attempt 1): **Q-15, E9.4 (CODEX-491, also CODEX-492), rule.** On the four rows (totals-receipt §7 rows 107, 108, 109, 113) PCGen's figure is not the book's rule. The Small claw's 1d4 comes from a second template, Shifter Claw 2 (Medium) (`PRESIZEEQ:M`), that the first sample (Skald 8 / Shifter 1) holds beside the Small one; the class record (Ultimate Wilderness p.26) gives 1d3 for Small. PCGen's range -1 thrown line skips the Thrown type and drops Strength (+1), so the silver dagger reads 1d3-1 where the book (CRB Ch. 8 Strength Bonus, silver p.155) gives 1d3. The oil flask's -1 (record 1d6, CRB p.157) has no cause in the book or the record. (a) by the book: Codex keeps 1d3+1, 1d3 and 1d6, the four rows are ruled PCGen differences on the gate's list, both cards close with no code change (the card agent's pick); (b) follow PCGen: read every claw template the file holds and drop Strength from thrown lines; (c) option (a) after the oil's -1 is traced in a PCGen run with its bonus log. E7.6 and E8.1 wait on this card. The question is on the card, tag `needs-todd`.

Closed 2026-12-28 by D-36, option (a). Was open: **Q-12, E9.13 (CODEX-497), write scope.** The Spells tab's picker builds its detail line in two places: `mapSpellCatalogEntries` (owned, un-narrowed classes) and `buildSpellPickerOffering` plus `describeSpellSchoolAndLevel` in `apps/desktop/src/characterHub/spellsTabModel.ts` (owned by no card; every narrowed class). (a) add `spellsTabModel.ts`, `spellsTabModel.test.ts` and `spellPickerOffering.test.ts` to E9.13's Owns (the same lookup at two sites, the expected strings move to the titles; the card agent's pick); (b) a new card for them, landed with or before E9.13; (c) accept un-narrowed classes only (fails the criterion). The question is on the card, tag `needs-todd`.

Closed 2026-12-28: question (1) by D-38 (the operator's answer 1 of the PCGen import package stands, option (a)), question (2) by D-37 (option (a)). Was open: **Q-13, E9.3 (CODEX-489), rule and write scope.** (1) The darkwood buckler (CODEX-485, 9 rows `weapon.buckler_darkwood.*`): PCGen's 1d3 bash line comes from the Inner Sea Primer's `Buckler.MOD` (every buckler typed ShieldBash for Buckler Bash), while the CRB buckler cannot bash, the rule Codex follows (`is_shield_with_no_bash`, STC-47 answer 1). (a) keep the CRB rule and rule the 9 rows (no code; the card agent's pick); (b) list a bash line for every buckler. (2) The Weapons tab reads each weapon's single attack (+11/+6) for the mace and shield pair; the engine, print and gate hold the two-weapon rows +7/+2 and +3. (a) grant `apps/desktop/src/characterHub/weaponsTabModel.ts` and its test to a small card so the tab shows a pair's two-weapon attacks (the card agent's pick); (b) the print and gate rows meet the criterion. The question is on the card, tag `needs-todd`.

Closed 2026-12-28 by D-33, option (a). Was open: **Q-14, E1.3 (CODEX-446), write scope.** A held Misc `gm_awards` pick of `+1 CON Score Bonus` does not move Constitution, hit points or Fortitude: the effective scores (`apply_human_ability_bonus`, `src/rules_core/pilot_compute/class_shared_core.rs:2743`) fold no held Ability rule of a saved pick; `+1 Skill Rank` (a `Chosen` target) is likely not folded either (`feat_skill_bonus_sheet_rules.rs:24`, by reading, not run). (a) add `class_shared_core.rs` and the skill fold file (`src/rules_core/skill_allocation.rs`) to E1.3's Owns: fold each saved Misc pick's Ability rule once per pick, a skill-rank pick as one rank under max ranks, then the import half in `map.rs` (the card agent's pick); (b) a new E9 engine card for the fold, E1.3 waits for it; (c) import only, into the saved scores and ranks with no Misc pick (against "a stock part lands as what it is"; double-counts once the engine folds). `src/rules_core/` has one writer at a time (epic-breakdown §2). E1.4 and E9.6 wait on this card. The question is on the card, tag `needs-todd`.

Q-8 (the version to `0.51.0`, D-9) is closed: E8.2 owns the version surfaces in `card-plan.json`.

## Operator replies

The operator's go and answers go here, with their dates. A comment on a card counts too; the lead copies it here.

### 2026-12-27: the answers (given in dialogs)

- Q-6: "All are open work". Q-4: "All four weapons". Q-5: "Yes, by the book". Q-7: "Always, as today".
  Q-1: "Yes, only with Bio ticked". Q-2: "If it's equipped or in the pack.   Not items that are stashed". Q-3: "A page
  of their own". The review's portrait question: "Later package". Readings and picks: `decisions.md` D-16.

### 2026-12-27: the go

The operator, verbatim: "use the stc skill to generate a construct. then create a workflow using ultracode". The lead
reads it as the go for this run (D-17). Run 1 covers E0 to E7 (D-21).

#### Preflight at go (`workflow-instruction.md` §1), 2026-12-27, in `.worktrees/tranche-51`, head `6a5dac65a28`

| # | Command | Output |
|---|---|---|
| 1 | `git status --porcelain`; `git fetch origin && git status -sb` | empty before the lead's first write of this step (`git pull --ff-only`: "Already up to date"); `## tranche-51...origin/tranche-51` (no ahead, no behind). A rerun after the card edits listed only the lead's own three edited files |
| 2 | `git merge-base --is-ancestor origin/develop origin/tranche-51; echo $?` | `0` (`origin/develop` at `95a0a22eb43`) |
| 3 | `git worktree list` | no `stc51-*` card worktree; `stc51-intake` (clean, its head `e08cf35be1c` is on `origin/tranche-51`), `tranche-51`, and older known trees of other packages (`release-check`, `stc45-main`, `stc47-mix`, `stc50-*`, `test-speed`, `tranche-45` to `tranche-49`) |
| 4 | `df -h --output=avail $HOME \| tail -1` | `779G` |
| 5 | `bash scripts/fetch-pcgen-oracle.sh` | exit 0; `pcgen-oracle: OK 7f818006e371188e5717fd18d74d18a420747fc6` (the pin) |
| 6 | `ls $HOME/workspace/outbox/codex/samples/*.pcg \| awk 'END{print NR}'` | `2` |
| 7 | `ls scripts/run_tests.sh scripts/affected_tests.py scripts/test_inventory.py scripts/merge_pr.sh apps/desktop/scripts/ui-smoke/run.mjs` | all five listed |
| 8 | `command -v Xvfb xdotool node java` | four paths (`/usr/bin/Xvfb`, `/usr/bin/xdotool`, `/usr/bin/node`, java under `~/.sdkman`) |
| 9 | YouTrack `search_issues` `subtask of: CODEX-439` | 32 cards (two result pages, 20 and 12), all `Open`, against `card_count.all` of the plan (`python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count']['all'])"` prints 32); no found cards (`youtrack.md` §7 is empty) |
| 10 | YouTrack `search_issues` `tag: needs-todd subtask of: CODEX-439 #Unresolved` | nothing (the six tags removed 2026-12-27 after the answers) |
| 11 | `progress.md` "Operator replies" | the go, above |

Also checked for D-18: `ls -la ~/.local/bin/stc50-lease ~/.config/codex/test-broker.token` lists both (the token file
mode `-rw-------`); no lease was run.
