---
bundle_id: STC-47
slug: pcgen-import
status: final notes; the figures were re-derived after the last full run (run 5) and the board close of 2026-12-13
---

# STC-47 Release Notes

Version 0.47.0. Every figure below carries the command that gives it. The figures were re-derived after the last full run of
the package (run 5) and the board close of 2026-12-13.

## Summary

STC-47 makes the PCGen import read a character the way PCGen prints it. It does not reach PCGen's numbers everywhere.
The comparison of the committed test characters with PCGen's own export listed 10298 differing values at the start of
batch 1 and lists 436 at the close (`cat tests/fixtures/pcg_characters/difference-count.txt` at `3dc9117b4c`). By the operator's
ruling of 2026-12-12 and 2026-12-13 (`decisions.md` section 7.13 and 7.14) batch 4 and a fix-only tail are the last
work of this package; every difference row, review finding and check left open moves to STC-48. Known Issues lists them.

**436 difference rows moved to STC-48.** They are not fixed in 0.47. Each belongs to exactly one STC-48 packet, R1 to R7
(`docs/stc/stc-48-intake.md` item 4; `forward-scope-register.md` section 8).

The count after each full run of the committed comparison, from the count file's history
(`git log --format=%h -- tests/fixtures/pcg_characters/difference-count.txt`, then `git show <sha>:tests/fixtures/pcg_characters/difference-count.txt`):

| Point | Rows |
|---|---|
| start of batch 1 (`182b546811`) | 10298 |
| after full run 1 (`0c8b54cf4b`) | 2290 |
| after full run 2 (`86a0b159d4`) | 1217 |
| after full run 3 (`c7cb0a0068`) | 686 |
| after full run 4 (`e99c1a948a`) | 504 |
| after the tail's lists (`136a666f8e`) | 436 |

The version moves from 0.46.0 to 0.47.0 on every surface (`artifacts/cycle_0/C1_cycle_receipt.md`).

## User-Visible Changes

Each line names the test that holds it (`git grep -n "fn <name>"` or the file named).

- **Import Errors.** What the engine refuses is left out of an import, the character saves, and the refusals are
  listed under Import Errors in the character's notes. Tests: `an_import_with_a_spell_no_book_holds_saves_and_lists_the_spell_under_import_errors`,
  `import_errors_join_the_section_the_converter_wrote`, `import_errors_skip_a_players_note_of_the_same_heading`,
  `every_committed_character_imports_with_no_import_errors` (`apps/desktop/src-tauri/src/pcg_sample_dir_import.rs`,
  `character_hub.rs`).
- **The report prompt.** After an import with errors, one prompt shows the report text and asks whether to send it. The
  report holds no name, biography, notes or file name. Tests: `import_report_holds_no_name_biography_notes_or_file_name`,
  `import_report_of_500_errors_fits_the_limit_with_diagnostics_and_ends_with_and_n_more` (`report_api.rs`); the prompt's
  screen test is in `apps/desktop/src/characterHub/LoadCharacterScreen.test.ts` (`ImportReportPrompt`).
- **Languages, biography, notes and domains** go to their own fields on import. Tests:
  `stored_languages_round_trip_and_feed_the_load_response`, `biography_and_notes_round_trip_clone_and_old_file`
  (`character_hub.rs`), `print_pf_blocks_notes_and_biography_print_their_markdown` (`print/blocks/print_pf_blocks.rs`).
- **A new starter character**, the imported drow two-weapon ranger, is the seventh starter (marker
  `.default_character_seeded_7`; test `a_fresh_install_seeds_every_pathfinder_starter_and_its_marker`). It carries its
  own name by the operator's ruling (`decisions.md` section 7.1). Check at closure: the test's name says every starter;
  that it asserts seven was not re-read for this draft.
- **Monster races.** A monster race is a race and its racial hit dice are class levels (`a_monster_race_holds_its_racial_hit_dice_as_class_levels`,
  `every_offered_monster_race_agrees_with_its_converted_record`); a naga takes its own naga class; a couatl casts as
  Sorcerer/Cleric (Arcane) from its race; a gold dragon's age kit adds its Dragon levels (import test
  `a_great_wyrm_gold_dragon_imports_with_its_race_kit_and_caster_level` in `crates/codex-ingest/tests/pcg_import_monster_race.rs`;
  this test prints SKIPPED and returns when the PCGen oracle sample is absent). Monster casters print their spell rows
  (`print_pf_blocks_a_guardian_naga_tabled_caster_prints_its_spell_rows`, `print_pf_blocks_a_spirit_naga_tabled_caster_prints_its_spell_rows`,
  `print_pf_blocks_a_couatls_sorcerer_cleric_arcane_tabled_caster_prints_its_spell_rows`). A creature race's natural armour
  is the Armor Class natural part on both rule twins (`a_creatures_natural_armor_is_its_armor_class_natural_part_on_both_twins`).
  Not claimed: that a player can pick every monster class in a fresh Create flow; the cards E5.2 to E5.4 are open on the
  board (`kanban.md`) until the lead's closing pass.
- **Starfinder picks.** The drone's picks are offered, saved and checked beside the mechanic's (`a_mechanic_with_the_drone_is_offered_the_chassis_slot`,
  `a_drone_mod_the_chassis_does_not_allow_blocks_the_save`, `sf_creation.rs`); a drone companion file imports onto its
  mechanic, or is listed under Import Errors when there is none (`a_drone_file_saves_onto_its_mechanic_with_no_import_error`,
  `a_drone_file_with_no_mechanic_to_take_it_is_listed_under_import_errors`); an ability increase is recorded at the
  level-up and can be changed after (`an_ability_increase_changed_at_five_moves_both_scores_by_the_engine_step`,
  `sf_choices.rs`); skill ranks above the level are refused (`starfinder_skill_ranks_above_the_level_are_refused_and_nothing_is_saved`).
- **The two newest equipment books** join the book table and their equipment resolves (`the_two_new_books_items_resolve`,
  `apps/desktop/src-tauri/src/import_the_two_new_books.rs`).
- **A line for every owned weapon.** Each held copy of a weapon is its own attack line on the sheet and the print
  (`every_weapon_copy_is_its_own_line`, `character_hub.rs`); a weapon stowed in a container left behind has a carried line.
- **One load on the sheet.** The armour check penalty, the maximum Dexterity bonus, Armor Class and the skills read the
  load the sheet prints, and Recompute reads the same load (`small_gear_under_the_light_limit_reads_a_light_load_on_every_number_the_load_moves`,
  `the_armor_check_penalty_row_and_the_skills_read_one_load_with_a_strength_belt`, `character_hub.rs`).
- **Smaller changes**: a class's spell list from every book we hold; every class joins a mix at a level it has;
  Craft, Perform and Profession are one skill per specialty; a player-made item keeps its whole name and the sheet wraps
  it; Starfinder player-made items reach the sheet and print; legacy item names resolve by identity; a feat two books
  print resolves to the newest printing.

## Defects Fixed

- One load for the whole sheet: a halfling rogue under her light limit read medium-load armour check, maximum Dexterity,
  Armor Class and skills (batch-4 review R4-1, high). The close removed 70 listed rows (`awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l` gives 284, from 352).
- A carried or stowed item no longer counts as worn on a carried weapon line (R4-2, high).
- Named armour and shields read their base item and proficiency weight for the class armour gate (R4-3, high).
- Psionic Body counts the feats a held record grants (R4-4); the headless receipt reads the load for the class armour
  gate (R4-6).
- A feat that two books print resolves to the newest printing, and the feat prerequisite index keeps the record that
  lookup resolves (`the_prerequisite_index_keeps_the_printing_find_resolves`); a Fighter 1's eligible catalog drops 2
  rows (547 to 545).
- Smaller fixes of the tail: the onboarding race check needs a race record; the name guard's allow entry ends at its hunk;
  the test door's heartbeat ends with its door.

## Operational Notes

- Every version surface reads 0.47.0, and the publish stamp writes `0.47.<run>`.
- The retirement notes of the legacy wire values now say 0.48. No wire value is removed. Installed apps still upgrade.
- The pointer `docs/stc/current-release.json` names this package's notes; 0.47 never goes back to 0.46 (decisions D-19).
  Re-check after any rebase on `develop`: `python3 tools/release/resolve_release_notes.py --repo-root .`.
- The test door `scripts/run_tests.sh` holds a lock heartbeat; a lock is taken only by `mkdir` and a stale lock is reported, not taken.

## Verification Evidence

Figures are from the tail's merge record and the batch records. Run again at closure.

- Difference rows 436: `cat tests/fixtures/pcg_characters/difference-count.txt` (after run 5 and the close).
  Split: `awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-import.tsv | wc -l` gives 152 and the sheet list gives 284.
- Table check: `python3 scripts/oracle_harness/check_difference_table.py docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv --lists tests/fixtures/pcg_characters --mechanisms docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv --board docs/stc/stc-47-pcgen-import/kanban.md --counts` prints `436 rows, 31 mechanisms, 14 cards: OK`, exit 0, on `tranche-47` after the board close.
- Full run 4 at `2373ca0e61`: 52 of 53 stages green, `slow` red on one test (`artifacts/batch_4/triage-run-4.md` section 0). The tail
  fixed that test and re-pinned two lists. Tail pre-checks at `0f600e26d2`: root lib 3416 passed, 0 failed; `codex-ingest`
  1140 passed over 61 result lines; desktop 1702 passed over 7 result lines; slow stage root 100 of 100, desktop 278 of 280
  (the 2 were the parity lists, re-pinned at `136a666f8e`; rerun 33 and 19 passed).
- Full run 5 (the tail), `bash scripts/verify.sh --local --full` through the door at `136a666f8e`: 53 stages on guest test-01,
  20521 s, 52 passed and `preflight-disk` red on the guest's disk; 0 `FAILED` test lines (`artifacts/tail/integration-report-5.md`).
  The close-out freed the guest's disk and reran 8 stages at `3dc9117b4c`, all PASS; between the two heads only docs and
  the floors file changed. Every stage of the full set is green at `3dc9117b4c`, 45 by run 5 and 8 by the rerun
  (`artifacts/tail/triage-run-5.md` §0, §1).
- Test inventory: `python3 scripts/test_inventory.py check` ok at `136a666f8e` (1419 rows equal 1419 files; no test file added in the tail).
- Name guard: `git diff <base>...HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes` prints 0 hits at `136a666f8e`.
- Board: `awk -F'|' '$2~/[A-Z]/&&$2!~/ID/{gsub(/ /,"",$5);s[$5]++} END{for(k in s)print k,s[k]}' docs/stc/stc-47-pcgen-import/kanban.md` gives
  complete 53, todo 6 (E7.1 to E7.6) after the board close of 2026-12-13; 19 of the 53 closed as moved to STC-48 (decisions §7.15).

## Known Issues

**The import does not print PCGen's numbers everywhere.** 436 of the 10298 differing values at the start remain
(`cat tests/fixtures/pcg_characters/difference-count.txt`): 152 on the import side and 284 on the sheet side
(`awk -F'\t' 'NR>1&&$6!=""{l[$6]++} END{for(k in l)print k,l[k]}' docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv`).
By the operator's ruling (`decisions.md` section 7.13 and 7.14) all of them move to STC-48 as cards named by mechanism.
A card with rows left closes as moved; no row is dropped, and no row is ruled only to close a card. Rows by mechanism
(`awk -F'\t' 'NR>1{n[$5]++} END{for(k in n) print n[k], k}' docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv | sort -rn`; the same list is `artifacts/tail/after-run-5-mechanism-counts.tsv`, column 3):

| Mechanism | Rows |
|---|---|
| creature-race-not-on-the-sheet | 100 |
| drone-values-not-on-the-import | 59 |
| gear-weight-not-read | 57 |
| special-ability-no-engine-row | 53 |
| load-and-carried-weight-no-engine-row | 32 |
| weapon-attack-total | 21 |
| skill-parts-no-engine-row | 19 |
| weapon-with-no-codex-row | 10 |
| natural-attack-as-a-gear-line | 8 |
| armour-check-penalty | 7 |
| per-spell-numbers-no-engine-row | 7 |
| casting-total-unattributed | 6 |
| spell-only-codex-holds | 6 |
| weapon-damage-ability | 6 |
| feat-only-codex-holds | 5 |
| starfinder-ability-names | 5 |
| feat-target-not-resolved | 4 |
| armour-or-shield-bonus-of-an-item | 3 |
| class-granted-bonus-feats | 3 |
| class-speed-bonus | 3 |
| feat-target-only-codex-holds | 3 |
| natural-armour-bonus | 3 |
| worn-item-skill-bonus | 3 |
| armour-and-shield-lines-no-engine-row | 2 |
| casting-no-engine-row | 2 |
| class-spell-not-imported | 2 |
| starfinder-bulk-and-credits | 2 |
| thrown-weapon-line | 2 |
| armour-or-load-slows-speed | 1 |
| item-granted-skill-ranks | 1 |
| psionic-manifesting-numbers | 1 |

The 31 mechanisms sum to 436 (`awk -F'\t' 'NR>1' docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv | wc -l`).
The population behind each row is in its card's receipt under "Does not cover" and in
`artifacts/batch_4/triage-run-4.md` section 4.

**Review findings still open (moved to STC-48)**, from `artifacts/batch_4/review-run-4.md` (packet R9) and the tail's
review `artifacts/tail/review-run-5.md` (packet R11):

- T-1 (high): after a change made on the sheet (a level, a feat, skill ranks), the Armor Class tile can show the value
  of a second load figure while touch, flat-footed and the skills show the sheet's load. It lasts until the sheet is
  reopened. Seen by code reading on a character near the light-load limit.
- T-2 (medium): the CMD row's explanation can state a class bonus its number does not hold, for some named armour.
- T-3 (medium): one feat name now resolves to a later publisher's different feat text. Needs a ruling.
- T-4 to T-6 (low): the book onboarding check no longer faults a book with no race folder; Recompute can write a
  default equipment set for an old save; barding a character marks worn reads as armour.
- R4-5 (medium): an item's spell DC takes the lowest spell level on any class list of any later book, so a core item can
  read a DC from a later book's list. Needs a ruling.
- R4-10 (low): a creature Created before the fix keeps unadjusted ability scores; there is no load-time migration.
- R4-11 (low): an item's every-attack line reaches ranged lines only, so ranged and melee lines can differ by its value.
- R4-12 (low): a converter test's filter skips every non-Enhancement weapon proficiency chain without a count.
- R4-1 to R4-4 and R4-6 to R4-9 were fixed in the tail (decisions D-53; `artifacts/tail/review-run-5.md` section 1).

**Defects the tail found and did not fix** (`artifacts/tail/merge-run-5.md` section 4; packet R10):

- For 6 Mythic Adventures feat names the label of a Mythic output record takes the index slot before the real feat's slug,
  so the real feat's gate is never checked. Fixing it would move the Fighter count.
- For 21 names the Mythic version wins over the original feat. Needs a ruling.
- The 61 names other than feats that change a number when the book lookup order changes (decisions D-51) go to STC-48 as one card.
- Two pf_Rogue Disable Device rows keep a -2 from another cause.
- The difference table under `artifacts/epic_0` is regenerated by the next triage; the lists are the truth.

**Checks not run.** The local sample reads (38 sample files, the potion names): no sample folder on the build box
(packet R10). `verify.sh --release` had not run when these notes were written. The description-total test was proven
in 1 of its 3 binaries. Operator-file and pilot parity tests print SKIPPED when the PCGen oracle is absent: whether they
compared or skipped on the guests was not checked (review N-9). The three UI smoke rows this package adds (`import-errors-section`, `import-report-decline`,
`load-restore-starter-characters`) did not run: the test guests have no Xvfb, and one local run at the close launched
the app but got no UI probe report within 180 seconds. In that run the imported seventh starter character did not seed
in a fresh data folder (three gear modifier warnings). Both move to STC-48 (packet R10). A new install may not show
that starter until it is fixed.

**What this proof does not cover.** The committed comparison holds the committed test characters only. A character
shape that none of them has is not compared, and a matching row proves one number, not the build.

## Update Eligibility

Update eligibility is set at publish time by the release manifest (`tools/release/check_release_manifest.py`). This
document does not decide it. The first tester publish of 0.47.x comes after the merge of `tranche-47` into `develop`;
the repo keeps `0.47.0` until the workflow stamps `0.47.<run>`.
