# CODEX-164 cycle receipt

Card ID: CODEX-164 (found in E7.2, CODEX-91). Status: complete.
YouTrack: CODEX-164 State Done (set at landing, read back); tag `todd-review`, decision block at the top of the description; comments: 4 (start, decision, close, found-card pointer; read back by get_issue, totalComments 4).
Found cards: CODEX-168 (`Task`, parent CODEX-1, sprint 233-3, read back on the board; relates to CODEX-164): the hunter's Summon Nature's Ally I-VI known-spell lines are held by Codex, and PCGen's export lists no hunter spell.
Work commits: 1d81c91278, 982addb236 (rebased SHAs in `git log --grep 'found CODEX-164'` on tranche-48). Base: origin/tranche-48 132d255b3d.
Write scope used: `crates/codex-ingest/tests/pcg_import_parity.rs`, `scripts/oracle_harness/pcg_import_parity/{ruled_rows.tsv,explained.tsv}`, `tests/fixtures/pcg_characters/{differences-import.tsv,difference-count.txt}`, this receipt, `progress.md`, the retro event file.

## What the two rows were

1. `psion spell.detectpsionics held absent`. The engine already holds the power: the converted class line `ultimate_psionics:class:psion#known_spell_detect_psionics` (CODEX-121) is rendered, and `spell_use.rs` `explain_class_known_spell_lines` reads it. The comparison's Codex view read only `chosen.spells_selected`, so it never saw the power. **Fix:** the view now reads the class's held `#known_spell_` lines (`class_known_spell_fields`), like it already reads granted feats. The importer is not changed: adding the power to `spellsSelected` would count it a second time.
   - Scope: only lines that add 0 to the known count (a known power). The first green run read every line and measured 5 new hunter rows (`hunter spell.summonnaturesallyi..v absent held`; "127 differences, above the committed 122", guest test-01 at 1d81c91278). PCGen's hunter export holds no spell at all (`grep -c SPELLMEM tests/fixtures/pcg_characters/hunter/hunter.values.txt` -> 0). This became found card CODEX-168, with a `shortcut:` comment at the function.
2. `pf_goldielocks spell.heal held absent`. This was not a name gap. The import maps `Sorcerer/Cleric (Arcane)` to `class:sorcerer_cleric_arcane`, and the engine then refuses Heal. A probe (a temporary `eprintln!` of the `class_spell.` diagnostics in `keep_the_spells_the_engine_takes`, reverted) printed: `Sorcerer/Cleric (Arcane) knows more spells than its table allows at Sorcerer/Cleric (Arcane) level 19: spell level 6 over-known: 4 distinct spells known but only 3 slots`. Codex places Antimagic Field (CRB: Sorcerer/Wizard 6, Cleric 8) at its lower level, 6, as `class_spell_level` does for every class that reads two lists. PCGen's file saves it at 8 (`SPELLLIST:2|Cleric|Sorcerer`, `ce_classes_race.lst:137`). PCGen's own Bestiary kit lists Antimagic Field among the 6th-level spells (`b1_kits_race.lst:2928`, after the two 7th-level spells and before Greater Dispel Magic and Heal). **Decided without the operator** (away rule, `todd-review`): the row is ruled under answer 1, `decisions.md §7.11`. One `ruled_rows.tsv` row: mechanism `class-spell-not-imported`, fields `spell\.heal`, builds `pf_goldielocks`. Codex keeps Heal on the sheet as a custom spell, with a warning. Other options and what changes if the ruling is overturned are on the card.

## Figures (each with its command)
- Difference count 124 -> 122. `awk 'FNR>1' tests/fixtures/pcg_characters/differences-{sheet,import}.tsv | wc -l` -> 122 (107 sheet + 15 import); at the base the import list held 17 rows (`git show origin/tranche-48:tests/fixtures/pcg_characters/differences-import.tsv | awk 'NR>1{n++} END{print n}'`).
- `LEFT48 R2` 11 -> 9 of 140. This uses the CODEX-166 receipt's function over `artifacts/epic_7/stc47-table.tsv` and `part.awk`. Run on the base lists (`git show origin/tranche-48:` into a temp dir) it prints 11. Run on HEAD it prints 9. The denominator is `awk -v P=R2 -f $E/part.awk $D0 | awk 'END{print NR}'` -> 140.
- `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py` -> `explained_desktop.tsv: 196 ruled rows`, `explained.tsv: 49 ruled rows` (48 before, +1 goldielocks Heal); `--check` exit 0.
- Card check: `grep -P '^(pf_goldielocks|psion)\tspell\.(heal|detectpsionics)\t' tests/fixtures/pcg_characters/differences-import.tsv` prints nothing (exit 1).

## Tests (TDD)
- Red, with the view's new loop turned off (`.filter(|_| false)`): `scripts/run_tests.sh -- cargo test -p codex-ingest --test pcg_import_parity -- pcg_import_parity_a_class_known_spell_is_held`, guest test-01 at 132d255b3d plus the change. Output: `panicked at ...:1182:5 ... left: None right: Some("held")`, `0 passed; 1 failed`. The function's own assertion (`["spell.detectpsionics"]`) passed before the line that failed.
- Green, 982addb236, guest test-01: `scripts/run_tests.sh -- cargo test -p codex-ingest --test pcg_import_parity` -> `test result: ok. 21 passed; 0 failed`. This includes the gate `pcg_import_parity_every_difference_is_listed_and_the_count_only_goes_down` over 62 builds and the new test (psion, the psion with no psion level, the hunter).
- 1d81c91278, guest test-01 (the second commit changed only the parity test file, which none of these compile or read):
  - `cargo test -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcgen_import::sheet_rule::` -> `174 passed; 0 failed; 1 ignored`.
  - `cargo test -p codex --lib -- saved_character::equipment_sets::` -> `13 passed; 0 failed`.
- 1d81c91278, guest test-02: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- added_book_records_reach_the_player:: authoring_workbench:: import_writes_equipment_sets:: pcg_import_parity_desktop:: pcg_sample_dir_import:: sf_oracle_parity::` -> `71 passed; 0 failed; 10 ignored`. It reads `difference-count.txt` and the import list. Neither changed in the second commit.
- Python: `python3 -m unittest scripts/oracle_harness/pcg_import_parity/test_ruled_rows.py` (run from its folder) -> `Ran 13 tests ... OK`; `python3 -m unittest scripts/tests/test_check_difference_table.py scripts/tests/test_oracle_harness.py` -> `Ran 23 tests ... OK`.
- Not run (PR check, AGENTS.md rule 10): the slow tier, whole-workspace runs.

## affected_tests.py output (`python3 scripts/affected_tests.py --base origin/tranche-48`, at 982addb236)
```
6 changed files; 13 test files picked
run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- added_book_records_reach_the_player:: authoring_workbench:: import_writes_equipment_sets:: pcg_import_parity_desktop:: pcg_sample_dir_import:: sf_oracle_parity::
    cargo test -p codex --lib -- saved_character::equipment_sets::
    cargo test -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcgen_import::sheet_rule::
  rust integration test targets:
    cargo test -p codex-ingest --test pcg_import_parity
  python script tests:
    python3 -m unittest scripts/oracle_harness/pcg_import_parity/test_ruled_rows.py scripts/tests/test_check_difference_table.py scripts/tests/test_oracle_harness.py
left to the PR check (slow tier): desktop unittests 9 tests, root unittests [codex_ingest] 1 test
```
Every "run now" line ran (above).

## Audits (workflow-instruction §6, range origin/tranche-48...HEAD; files: the 6 listed by `git diff --name-only`)
1. Bundle-tag leaks: none. 2. No-stub: none. 3. Name guard: `stdin 112 lines, 0 hits`, rc 0. 4. PI and 6. PDF: not applicable (no record, no PDF). 5. Four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS` (no production file changed).

## Does not cover
- The hunter's six known-spell lines are not compared (CODEX-168). Neither is any later class whose known-spell line adds 1.
- The Heal row is ruled, not fixed. A file that saves a two-list spell at its higher level is still read at the lower level. The saved character format has no field for the level a spell was learned at.
- The ruling cites PCGen's kit order as evidence of the Bestiary's 6th-level placement. The Bestiary text itself was not read here.
