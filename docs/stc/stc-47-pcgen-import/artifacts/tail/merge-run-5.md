# Merge of the tail: result

Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1`. Started at `2373ca0e61`,
pushed head `136a666f8e`. Logs are in `/home/ubuntu/cargo-target/stc47-handoff/tail/logs/`.

## 1. Merges (all clean, no conflict)

| commit | merged |
|---|---|
| `17c8699c5f` | origin/tranche-47 (rulings D-51 to D-53, the batch-4 record) |
| `3986b441f2` | origin/stc47/t-A `81eb29800c` (R4-1, R4-2, R4-3, R4-4, R4-6) |
| `84a644b462` | origin/stc47/t-B `72951f4e74` (newest printing for a feat; size template wording) |
| `80378d2b43` | origin/stc47/t-C `83058e1373` (onboarding race check, census line, name guard, door heartbeat) |

## 2. needsOtherFiles items applied (commit `0f600e26d2`), each with a test seen failing first

- **A: Recompute reads the load the sheet prints.** `character_hub.rs`: the sheet's weighing is one helper now
  (`sheet_weighing`). `load_saved_character` and the new `pub(crate) sheet_load_at_root` both call it.
  `recomputeCharacter.rs` holds that load (`SheetLoad::hold`) while it computes. The test is an added assertion in
  `small_gear_under_the_light_limit_reads_a_light_load_on_every_number_the_load_moves`: Recompute's AC equals the
  sheet's AC, both under the light limit and at a medium load. Red: Recompute 18, sheet 19 (`logs/red1.log`).
- **B: the feat prerequisite index is a twin of `find`.** `feat_prereqs.rs` `feat_rule_index` now keeps the record
  `find` resolves. New test: `the_prerequisite_index_keeps_the_printing_find_resolves`. Red: 7 names kept
  the older printing (`logs/red1.log`).
- **B: stale census comment.** `sheet_rule_book_collision_census.rs`: the comment now says `find()` picks
  `ultimate_wilderness`.
- **B, optional (write book dates into the package):** not done, because it is optional. The drift test guards it.

## 3. Re-pins

| test | old | new | the fix that explains it |
|---|---|---|---|
| `feat_prereqs::prerequisite_tests::a_starting_fighter_keeps_a_real_catalog_and_every_denial_states_why` | 547 | 545 | B's feat_prereqs twin. I compared the eligible sets with and without the index fix: only the 2 catalog rows of Extended Animal Focus leave. The newer printing requires the Hunter's Animal Focus, and a Fighter 1 has none. |
| `pcg_import_parity_desktop_pf_rogue` and `pcg_import_parity_desktop_committed_characters` (slow). Lists: `tests/fixtures/pcg_characters/differences-sheet.tsv` 352 -> 284 rows; `difference-count.txt` 504 -> 436 | 70 listed rows | gone. 2 rows changed: pf_Rogue `skill.disabledevice` 29/24 -> 29/27 and `.misc` 11/6 -> 11/9 | R4-1 (one load). The closed rows are pf_Rogue 24, summoner 16, brawler 10, fighter 10 and skald 10: armour check -3, max Dex 3, AC and the skill misc parts of a medium load the sheet does not print. Triage-4 section 2.2 predicted up to 84; 70 closed. The two Disable Device rows lose the -3 and keep a -2 from another cause (STC-48). Commit `136a666f8e`. |

Counts: `awk 'NR>1 && NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l` gives 284. The import list
has 152 rows, so the total is 436. The failure list is in `logs/slow1-failures.txt`.

Elowen's Fly 7 did not move. The slow desktop run passed her print test. Her printed load is Medium (the values-elowen
test asserts `Load Medium`), so the one load still gives -3, and 7 is the value the one load gives.

## 4. Defects found, not fixed (outside the packet; need a ruling)

- **Label shadows slug in the feat prerequisite index.** For 6 Mythic Adventures names (mythic_paragon,
  mythic_spell_lore, potent_surge, titan_strike, two_fisted_drinker, valiant_vault), the key of the feat's slug is taken
  first by the label of its `mythic_feat_output_*` record, which has gate `Always`. So the real feat's gate is never
  checked. This was true before the tail. It is a question of which record a name means, not which printing.
  The new test skips it with a `shortcut:` line. The fix (index slugs before labels) would move the Fighter count.
- **Packet B notDone:** for 21 names, the Mythic version wins over the original feat. Needs a lead ruling.
- The `artifacts/.../difference table` (the check_difference_table.py input) still holds the 70 closed rows. It is docs, so the next triage regenerates it.

## 5. Pre-check suites at `0f600e26d2`, plus reruns at `136a666f8e`

| suite | where | result |
|---|---|---|
| `cargo test --locked --no-run` root | test-01 | exit 0 |
| `cargo test --locked --no-run` apps/desktop/src-tauri | test-01 | exit 0 |
| `scripts/verify.sh --local --only clippy` (3 crates) | test-01 | PASS |
| `npm run typecheck` apps/desktop | test-01 | exit 0 |
| `cargo test --locked --lib` root | test-01 | 3416 passed, 0 failed, 56 ignored |
| `cargo test --locked --no-fail-fast -p codex-ingest` | test-01 | 61 result lines, 1140 passed, 0 failed (awk over `logs/pre1.log`) |
| `cargo test --locked --no-fail-fast` apps/desktop/src-tauri | test-01 | 7 result lines, 1702 passed, 0 failed |
| `scripts/verify.sh --local --only slow` | test-02 | root 100 of 100 (`every_skill_bonus_feat_is_counted` now green); desktop 278 of 280. The 2 failures are the parity lists in section 3 |
| rerun at `136a666f8e`: desktop `pcg_import_parity_desktop` with `--include-ignored` | test-02 | 33 passed, 0 failed |
| rerun: `-p codex-ingest --test pcg_import_parity --include-ignored` | test-02 | 19 passed, 0 failed |

Guards at the head: `package_name_guard.py --baseline` PASS. `test_inventory.py check` ok (1419 = 1419; no test file
was added). `name_term_guard.py --scan-stdin --token-shapes` on `git diff 2373ca0e61...HEAD`: 0 hits.

Generated files: no golden digest, class-facts wire or token-coverage regeneration. No `data/` or rules-table file
changed in the tail.

Not run: verify.sh --full and any comparison run. The slow stage was not rerun whole after the re-pin: only the 2 failed tests and their suites were.
CARGO_TARGET_DIR `/home/ubuntu/cargo-target/stc47-batch1` is kept as told; every build ran on the guests.
Retro: 2 incidents in `/home/ubuntu/cargo-target/stc47-handoff/tail/retro/`. The first is the guest slow log (only reachable on its own
guest). The second is a self-matching pgrep wait.
