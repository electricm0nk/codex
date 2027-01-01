# Close-out of full run 4

Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1`. Run 4 was at `32afcb94d6`.
The close-out commits are `2e4b3f26ad` and `2373ca0e61` (head, pushed). Run 4 failed 2 stages of 53: `package-name-guard` and `slow`. Those are the 4 failed
tests below. Their sources are `integ4/slow-failed.tsv`, `integ4/package-name-guard-failed.tsv` and
`verify-logs/slow.log` lines 72-82 and 2265-2270.

## 1. Decision for each failed test

| test | decision | reason |
|---|---|---|
| package-name-guard: `scripts/oracle_harness/pcg_import_parity/test_classify.py:7` (`package_path_read`) | **small defect, fixed** in `2e4b3f26ad` | The test loaded `classify.py` by the literal package path. It now finds the file with the same `stc-*-pcgen-import` glob that `ruled_rows.py`'s `STC_ROOT` uses. Checks: `python3 -m unittest scripts/oracle_harness/pcg_import_parity/test_classify.py` gives 2 OK, and `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` gives PASS, exit 0. The edit is a test file's import line, so it has no test of its own. |
| `equipment_catalog::tests::description_coverage_is_pinned_per_book` (in 3 desktop binaries) | **moved pin as meant**, re-pinned in `2e4b3f26ad`: UE 565 -> 587, ISG 136 -> 138. The total, 5646 -> 5670, is re-pinned in `2373ca0e61`. The run-4 failure had stopped at the per-book pins, which is why the total showed up only in the rerun. | `ba0a533aed` (`converted_prose::record_description`) now serves a record that states no words of its own the words of its `#spell` lines. That undoes the loss pinned at 586 -> 565 and 139 -> 136, when the item-spell regeneration moved those words onto the spell lines. The values are the run's own `left` (integration report). |
| `print_pf_blocks_every_ranked_skill_prints_the_load_responses_total` (Elowen's Fly) | **moved pin as meant**, re-pinned in `2e4b3f26ad`: 8 -> 7 | `e458063eae` added the load to `armor_check_penalty_from_corpus`: by CRB Table 7-4, the worse of the armor and load penalties applies. Elowen carries a Medium load (the `values-elowen` test asserts `Load Medium` and passes), and Medium gives -3. Her Chain Shirt gives -2. -3 is right by the rule. The card id in that test's comment was removed. |
| `feat_skill_bonus_sheet_rules::tests::every_skill_bonus_feat_is_counted` | **defect left; stopped under D-49** | See §2. |

## 2. Defect left: same-name lookup order (ruling D-49 stop)

- Test: `rules_core::pilot_compute::feat_skill_bonus_sheet_rules::tests::every_skill_bonus_feat_is_counted` (slow, root lib).
  The run gave (43,39,2,0,2) against the pin (43,40,2,0,1). `feat:aquatic_combatant` resolves to the
  `melee_tactics_toolbox` record. That record's value is `Text`, while `ultimate_wilderness`'s is Number 2 on Skill swim, so the character loses +2 Swim.
- Cause: `SheetRulePackage::find` (`src/rules_core/sheet_rule.rs:1340`) picks `core_rulebook` first, then the
  lexicographically first book id.
- D-49 asks to switch to "newest printing wins" and to count first the names whose answer moves. Counting command:
  `PCGEN_CORPUS_ROOT=... VARIANT="mythic_adventures pathfinder_unchained" python3 /home/ubuntu/cargo-target/stc47-handoff/batch4/d49count.py`.
  It is run from the tree after `scripts/fetch-pcgen-oracle.sh`. Book dates are each book's `.pcc` `SOURCEDATE:`, read as
  the converter's `book_source_dates` reads them. "Changes a number" means the sorted `(sibling suffix, value, target)`
  of the record's rules differ between the old winner and the newest printing.
  - 783 names that are in two or more books and not in the Core Rulebook. For 494 of them the winner moves. **62 change a number** (15 ability, 22 equipment, 9 monster, 6 companion,
    3 class_feature, 3 race_trait, 1 each feat, internal_flag, skill, trait). Example: `equipment:aklys` is bestiary 1d6 and ultimate_equipment 1d8.
  - If the variant lines are counted too, 68 names change a number.
  - 62 is more than 20, so **I stopped and made no change**, as D-49 says. The list is
    `/home/ubuntu/cargo-target/stc47-handoff/batch4/d49-names-that-change-a-number-no-variant-lines.tsv`.
    The list with the variant lines is `d49-names-that-change-a-number.tsv`. `core_essentials` has no single SOURCEDATE, so the 2 names it shares are left out.
- Owner file: `src/rules_core/sheet_rule.rs` (`find`). The runtime package holds no book dates: `Printing.source_date`
  exists only on class records. A newest-first order needs a book-date table at runtime, about 30-60 lines plus a test.
  It also moves 62 names, so the next full run would move many pins and difference rows.
- **Needs a lead or operator ruling:** apply D-49 to all 62 names, or narrow it (for example to `feat` only, which is 1 name: `aquatic_combatant`).
  Until then this test stays red. I did not re-pin it, because a re-pin would accept the lost +2 Swim.

## 3. Stage table after the reruns

| stage | result | command |
|---|---|---|
| 51 stages of the full set | PASS in run 4 at `32afcb94d6` | `verify.sh` full run (integration report 4) |
| package-name-guard | **PASS** at `2e4b3f26ad` | `closeout/rerun.sh rerun package-name-guard slow`: one door call on guest test-01, 01:10:51Z to 03:35:27Z |
| slow | **FAIL** at `2e4b3f26ad` | same call. Root: 99 of 100 passed; the one failure is `every_skill_bonus_feat_is_counted` (§2). Desktop: 277 of 280 passed; the 3 failures are `description_coverage_is_pinned_per_book` in 3 binaries, on the total 5646 against 5670. Elowen's Fly passed. |
| slow, the description test only, after `2373ca0e61` | the named test passed (1 passed) | `scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test --locked --test market_counts description_coverage_is_pinned_per_book -- --include-ignored'` on test-01 |

I did not run the slow stage a second time. It takes about 2.4 hours, and it would still fail on the test in §2 until a ruling
comes. I changed no shipping code (both commits touch tests only), so no other stage had to run again.
Door usage: guest runs 870 -> 872, local runs 425 -> 425 (`closeout/usage-before.txt`, `usage-after.txt`).
No exit-75 slot waits. Logs are in `closeout/rerun.log` and `closeout/logs/`. The CARGO_TARGET_DIR is deleted.

## 4. Verdict

**Not green: `slow`**, on 1 test: `every_skill_bonus_feat_is_counted`, which is stopped under D-49 and waits on a ruling (§2). There are 52 green stages of 53: 51 from the full run, plus `package-name-guard` rerun here. In the slow stage, the desktop half's one remaining failure (the description total) is re-pinned, and that test passes at `2373ca0e61`.
