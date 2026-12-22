# CODEX-187 cycle receipt

Card ID: CODEX-187 (found in E7.7, CODEX-96). Status: complete.
YouTrack: CODEX-187 State Done (read back after the write); tag `todd-review` with its decision block at the top of the description; comments: 4 (start, step, decision, done).
Found cards: none.
Commits on `stc48/found-CODEX-187` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-187'`): the code, ledger and list commit (`98cb6eaa14` before the rebase), and this receipt. Base: origin/tranche-48 `b3c4497e3f`.

## Criterion
"Put a true dragon's sorcerer spellcasting (known spells, innate Foresight) on the sheet." The rows are the 42 `pf_goldielocks spell.*` rows of `tests/fixtures/pcg_characters/differences-sheet.tsv` (`awk -F'\t' '$1=="pf_goldielocks" && $2 ~ /^spell\./' tests/fixtures/pcg_characters/differences-sheet.tsv | awk 'END{print NR}'` on the base gives 42, and 0 after).

## What the baseline showed (the card's cause was wrong)
On the base, a dump of the desktop gate (`PCG_PARITY_OUT=$D cargo test ... -- pcg_import_parity_desktop_pf_goldielocks`, run on test-01 at b3c4497e3f) shows the 38 known spells already on the sheet. Each has a `spell_use.class.sorcerer_cleric_arcane.<l>.<spell>.caster_level` row of 19, and DC rows where the spell allows a save. The importer keeps them and the casting block reads the racial casting class at level 19. The 42 absent fields break down by sub-cause (33 + 4 + 2 + 3 = 42):
- **33** `spell.knownspells.<l>.<spell>.times` (PCGen prints `TIMES=1` for a known spell). Codex gives a known spell no uses row: it decided this before this card (`spell_use.rs` tests, "a known spell has no uses number"), and the psion ruling says the same (`ruled_rows.tsv` `per-spell-numbers-no-engine-row`). **Ruled.**
- **4** `spell.innate.0.foresight.*`. They were on the sheet, keyed `foresightac`: the CRB Foresight record's principal label is its first bonus's, "Foresight (AC)" (`jq -r '.[0].label' data/sheet_rules/core_rulebook/spell/foresight.json`). **Fixed.**
- **2** DCs: Teleport (Greater) (save "None and Will negates (object)") and Wish ("None, see text"). `allows_save` refused any save line that starts with "none". PCGen prints a DC unless the save info is exactly empty, `None` or `No` (PCGen `plugin/exporttokens/SpellMemToken.java`, `DC` branch). **Fixed.**
- **3** Heal `.casterlevel/.dc` and Antimagic Field `.casterlevel` (with their 2 `.times` rows counted in the 33 above, 5 rows in all). The STC-47 ruling on this character already covers them (`class-spell-not-imported`, answer 1 §7.11): Antimagic Field is placed at Sorcerer 6, so Heal is kept as a custom spell. **Ruled**, on the same decision text.

## Files (lead grant 2026-12-17)
- `src/rules_core/pilot_compute/spellcasting/spell_use.rs`. `allows_save`: a save line allows a save unless it is "None" or "No" alone. `explain_held_spell_lines`: a spell's label with a trailing qualifier is cut back to the name when only the cut words fold to the line's `#spell<n>_<slug>` ("Foresight (AC)" -> "Foresight"). Two new tests.
- `scripts/oracle_harness/pcg_import_parity/ruled_rows.tsv`: 2 rulings under `creature-race-not-on-the-sheet` for `pf_goldielocks`. The first is Heal and Antimagic Field (fields `spell\.knownspells\.(6\.heal|8\.antimagicfield)\..*`, the decision text of `class-spell-not-imported`). The second is known-spell uses (fields `spell\.knownspells\.[0-9]\.[a-z]+\.times`, CRB Sorcerer, Spells, answer 1 §7.11).
- `scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv`: written by `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py`, 196 -> 232 ruled rows (+36). `explained.tsv` did not change (51). `ruled_rows.py --check` exits 0.
- `tests/fixtures/pcg_characters/differences-sheet.tsv`: 42 rows deleted, 49 -> 7 (`awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l`). `difference-count.txt`: 51 -> 9 (7 sheet + 2 import).
- This receipt, the `progress.md` cycle-log line, `docs/retro/events/stc48-found-codex-187.jsonl`.
- No new test file, so no test-inventory row. No converter change, so no data regeneration. Version files untouched (D-27).

## Tests (TDD)
New tests (in `rules_core::pilot_compute::spellcasting::spell_use::tests`):
- `a_creature_races_spell_is_keyed_by_the_spells_name_not_its_first_bonus`: a gold dragon with Dragon 30 has `spell_use.race.dragon_gold.0.foresight.*` (CL 30, DC 27, At Will) and no `foresightac`.
- `a_spell_whose_save_line_names_a_save_after_none_has_a_dc`: a wizard 17 with Int 20 gets Teleport (Greater) DC 22 and Wish DC 24; Acid Splash gets none.

Red: `scripts/run_tests.sh -- cargo test --locked -p codex --lib -- a_creature_races_spell_is_keyed_by_the_spells_name a_spell_whose_save_line_names_a_save_after_none` on test-01 at b3c4497e3f plus the uncommitted tests gave `0 passed; 2 failed`. The failures were `left: None right: Some(30)` (the row was `foresightac`) and `left: None right: Some(22)`.
Green: both tests passed inside the picked `rules_core::pilot_compute::spellcasting::` run below.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` at 98cb6eaa14 printed `5 changed files; 14 test files picked`. Run now: 1 desktop unit set, 2 rust unit sets, 1 integration target, 1 python set. 10 slow tests are left to the PR check (desktop main 9, codex_ingest lib 1). Rules: `spell_use.rs` rule 2 (module of lib codex); the 4 data files rule 3.

Runs (through `scripts/run_tests.sh`, `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-187[-desk]`, head 98cb6eaa14):
| what | host | result |
|---|---|---|
| `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- added_book_records_reach_the_player:: authoring_workbench:: import_writes_equipment_sets:: pcg_import_parity_desktop:: pcg_sample_dir_import:: --include-ignored` | test-01 | `79 passed; 0 failed`, CMD_EXIT=0. This includes `pcg_import_parity_desktop_pf_goldielocks` (no new difference, no listed difference left unmeasured, no stale ruled row), `_committed_characters`, `_pf_cleric/_paladin/_rogue` and `_the_lists_hold_the_committed_number...`. |
| `cargo test --locked -p codex --lib -- rules_core::pilot_compute::spellcasting:: saved_character::equipment_sets::` | test-02 | `66 passed; 0 failed` |
| `cargo test --locked -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcgen_import::sheet_rule::` | test-02 | `187 passed; 0 failed; 1 ignored` |
| `cargo test --locked -p codex-ingest --test pcg_import_parity` | test-02 | `21 passed; 0 failed` |
| `python3 -m unittest scripts/oracle_harness/pcg_import_parity/test_ruled_rows.py scripts/tests/test_check_difference_table.py scripts/tests/test_oracle_harness.py` | test-02 | `test_ruled_rows` failed to import (`ModuleNotFoundError: ruled_rows`: an invocation error, run from the repo root); the other 23 passed. Locally, `cd scripts/oracle_harness/pcg_import_parity && python3 -m unittest test_ruled_rows` gave `Ran 13 tests ... OK`. `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` exits 0. |

The `--include-ignored` desktop gate runs because it is the gate that reads the changed lists and ledger. The slow tier and the whole-workspace runs are left to the PR check (AGENTS.md rule 10).

## Audits (diff `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: no output.
2. No-stub (case-insensitive): no output.
3. Name guard: `name-terms: stdin 199 lines, 0 hits`, exit 0.
4. PI: `bash scripts/verify.sh --local --only pi-sweep --only declared-pi-audit` gave `passed: 2 pi-sweep declared-pi-audit`, `RESULT: PASS`. No record changed.
5. Wired integration (the four checks of `docs/governance/no-stub-mvp-doctrine.md` §Per-cycle audit, base origin/tranche-48): `OK_NO_TOKENS`, `OK_NO_MOCK_LEAKS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

## Decision without the operator (todd-review)
36 of the 42 rows are ruled, not changed: the 33 known-spell uses and the 5 Heal and Antimagic Field rows (3 of them counted apart from the uses). The reasons, the options and what an overturn changes are in the block at the top of CODEX-187's description. A first attempt printed `1` as the uses in the comparison view. It was dropped before any test ran: it would have made the psion's ruled row stale and reversed that ruling (retro `rework`).

## Does not cover
- The label cut is proven for Foresight (real data) only. 26 of 2949 spell records have a principal label that ends in a bonus qualifier (`for f in data/sheet_rules/*/spell/*.json; do jq -r '.[0].label' $f; done | grep -cE '\((AC|Reflex save|Fortitude save|Will save|[A-Z][a-z]+ save|CL|Str|Dex|Con|Int|Wis|Cha|attack|damage)\)$'`, a pattern that counts low). Only a held `#spell<n>_<slug>` line is cut. A class's own known-spell lines and `spells_selected` keep their names as before.
- The DC rule now gives a DC to every held spell whose save line is "None ..." with more words after it. The desktop gate saw no row move on the committed builds, but such spells were not listed one by one.
- The 33 known-spell uses rows stay different from PCGen by ruling. The sheet prints no uses for a known spell.
- The printed PDF of the dragon's spell page was not inspected; the proof is the engine rows and the comparison gate.
