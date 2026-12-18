# CODEX-180 cycle receipt

Card ID: CODEX-180 (found in E7.3, CODEX-92). Status: complete.
YouTrack: CODEX-180 State Done (read back after the write); comments: 3 (start, step, done). Tag `todd-review`, decision block at the top of the description (the `Credit` line counted as spent).
Found cards: none.
Commits on `stc48/found-CODEX-180` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-180'`): the code commit and this receipt. Base: origin/tranche-48 `58f3604e2e`.

## Criterion
"SF credits spent counts an imported item with no record (custom Computer) and Credit/Cred Stick lines." The row is `sf_mechanic	credits.spent	2495502	2072840` of `tests/fixtures/pcg_characters/differences-import.tsv`; acceptance: the row leaves the list.
Row count, both lists: `awk 'FNR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'` gives 1 on the base (`git show origin/tranche-48:<file>` of each) and 0 after. `difference-count.txt`: 1 -> 0. This was the last listed difference of the two gates.
PCGen's figure: `awk -F'|' '/^EQUIPNAME/{c=$3;q=$5;sub("COST:","",c);sub("QUANTITY:","",q);s+=c*q} END{printf "%d\n", s}' $PCGEN_REPO_DIR/code/testsuite/PCGfiles/sf_mechanic.pcg` -> 2495502 (22 `EQUIPNAME` lines).

## Cause (re-derived at this head)
The red run below printed every credits-spent term of the imported mechanic: 19 record terms, each `× 1`, total 2072840. Missing, 422662 = 321111 + 100050 + 1 + 1500:
- `Computer (...)` (COST 321111, `sf_mechanic.pcg:263`), `Credit` (COST 1 × QUANTITY 100050, line 265) and `Cred Stick` (COST 1, line 264) are Create items (`custom.equipment`, with `price_gp` from the line's `COST`). `Credit` and `Cred Stick` have records (`data/starfinder-1e/sheet_rules/core/equipment/credit.json`, `cred_stick.json`) but state no bulk, so the importer keeps them as Create items. `sf_loadout` priced only `equipment_selections`, so a Create item cost nothing.
- `Adaptive Serum Mk 2` QUANTITY 2 (line 259) is one selection row with a 2-piece stack (`equipment_sets`); the engine counts selections, so it priced 1.

## Fix (lead grant 2026-12-17; files)
- `src/rules_core/pilot_compute/sf_loadout.rs`: `SfLoadout::priced: Vec<(label, credits)>`, each added to credits spent as a term with source `PRICED_SOURCE` and no bulk. The save carries it as `selected_choices` rows of set `market.priced_item` (`PRICED_ITEM_CHOICE`), selection `<credits>|<label>` (`parse_priced`); `build_from_input` reads them, a malformed row is refused as `sf_adapter.priced_item` (`REFUSED_PRICED_ITEM`). Module doc table gains the row. New test `sf_seed::sf_a_saved_price_with_no_record_adds_to_credits_spent`.
- `apps/desktop/src-tauri/src/sf_adapter.rs`: the app's adapter re-exports `build_from_input`, so the sheet's `sf.credits.spent` row prints the term by its label; doc table row for `selected_choices` names both `market.*` sets. New test `tests::a_saved_price_with_no_record_reaches_the_credits_rows` (read, totals, printed detail, refusal). `sf_choices::is_class_pick` already treats a `market.*` set as no pick, so a choices save keeps the rows.
- `crates/codex-ingest/src/pcg_import/map.rs`: `starfinder_build` (the sidecar's copy) reads the rows; new `price_what_no_record_prices`, called first in `hold_the_files_credits`, writes one row per Create item copy (`price_gp` × pieces) and per record stack past its first piece (record price × the extra pieces), each with a report line. The `MONEY` adjustment is computed after, so credits remaining stays the file's 1000.
- `crates/codex-ingest/tests/pcg_import_sf.rs`: new test `sf_mechanic_spends_what_its_gear_lines_cost` (spent = the file's COST × QUANTITY sum, the Computer term 321111, remaining 1000).
- `tests/fixtures/pcg_characters/differences-import.tsv` (row deleted), `difference-count.txt` (0).
- `docs/architecture/pcg-import.md`: one paragraph on the Starfinder priced rows.
- This receipt, the `progress.md` cycle-log line, `docs/retro/events/stc48-found-codex-180.jsonl`.
- No converter change, so no data regenerated. Version files untouched (D-27). No new test file, so `docs/testing/test-inventory.tsv` is unchanged.

## Decision without the operator (`todd-review`)
The card offered a ruled row for the `Credit` line. Chosen: count `Credit` and `Cred Stick` as spent at the line's price, as PCGen sums them and as the engine prices any held item; the file's `MONEY` stays the credits remaining. Other options: rule 100051 as money in hand against PCGen; or also add it to credits remaining. Overturning it: skip items tagged `Credit`/`Coin` in `price_what_no_record_prices` and add one ruled row to `scripts/oracle_harness/pcg_import_parity/explained.tsv`. Block at the top of CODEX-180.

## Tests (TDD)
Red: the importer test with `price_what_no_record_prices` call commented out, `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_sf -- sf_mechanic_spends` -> `0 passed; 1 failed`, `left: 2072840 right: 2495502`. The engine and desktop tests were written before their code but first run after it (they do not compile without the new field; not run red on their own).
Green, through `scripts/run_tests.sh`, on the uncommitted tree at base `58f3604e2e`:
- `cargo test --locked -p codex-ingest --test pcg_import_parity --test pcg_import_sf --test pcg_import_custom --test pcg_import_stacks --test equipment_sets_pcg_population` (guest test-01): equipment_sets_pcg_population 1 passed; pcg_import_custom 7 passed; pcg_import_parity 21 passed; pcg_import_sf 9 passed; pcg_import_stacks 9 passed; 0 failed. The parity run before the fixture edit failed only with "a listed difference is no longer measured ... sf_mechanic credits.spent" and "0 differences, below the committed 1".
- `cargo test --locked -p codex --lib -- rules_core::pilot_compute::sf_loadout:: rules_core::ability_budget::` (guest test-02, after its out-of-disk reset): 25 passed, 0 failed, 21 ignored (slow, left to the PR check).
- `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- sf_adapter:: sf_choices:: sf_oracle_parity:: import_writes_equipment_sets:: pcg_sample_dir_import::` (local, both guests held): 53 passed, 0 failed, 4 ignored (slow).
- `cargo test --locked -p codex-ingest --lib -- pcg_import::`: (guest test-01) 42 passed, 0 failed, 0 ignored.
- `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- pcg_import_parity_desktop:: --include-ignored` (the desktop gate reads `difference-count.txt`) (guest test-02): 37 passed, 0 failed, 0 ignored, 2290.33 s.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` (4 changed Rust files): `4 changed files; 408 test files picked`; unit-test commands for `codex-desktop` (28 modules, sf_adapter, sf_choices, sf_oracle_parity, import_writes_equipment_sets, pcg_sample_dir_import among them), `codex --lib` (64 modules, sf_loadout and ability_budget among them), `codex-ingest --lib` (pcg_import::map, fixtures_tests and 6 others), and 11 `codex` / 1 `codex-ingest` integration commands; 254 slow tests left to the PR check. Rules: sf_adapter.rs rule 2 (module sf_adapter), map.rs rule 2 (pcg_import::map), pcg_import_sf.rs rule 1, sf_loadout.rs rule 2 (rules_core::pilot_compute::sf_loadout). The picker matches by name: most of its 408 files name `SfLoadout`-free words such as `credits` or `map`. Run: the modules and targets that build or read the changed functions (`build_from_input`, `compute`, `starfinder_build`, `hold_the_files_credits`) and the two parity gates that read the changed fixtures, listed above. Not run: the PF class and race modules and other modules the picker named by word match (they do not call `sf_loadout` or the SF importer path: `grep -rln 'sf_loadout\|starfinder_build\|hold_the_files_credits' src apps crates --include=*.rs` lists sf_loadout.rs, ability_budget.rs, sf_adapter.rs, map.rs, pcg_import_sf.rs, pcg_import_parity.rs). They run in the PR check.

## Audits (card diff against origin/tranche-48)
1. Bundle-tag leaks: nothing printed.
2. No-stub tokens (case-insensitive): nothing printed.
3. `git diff origin/tranche-48 | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 320 lines, 0 hits`, exit 0.
4. PI: no record added or changed; not run.
5. Wired integration four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

## Does not cover
- A Create item's price edited in the app after the import: the priced row holds the import's credits and does not follow the edit; a Create item made in the app writes no priced row (the Market does not sell Create items). The code says so in a `shortcut:` comment on `price_what_no_record_prices`.
- A stack whose pieces change in the app after import: its extra-pieces row stays as imported.
- Clippy and rustfmt were not run; the PR check runs them.
- Starfinder files other than the three oracle samples and the committed characters.

## Attempt 2 (checker finding: audit 3)
- The checker found the guarded-word scan of audit 3 failed on the whole card diff (code commit plus this receipt): one hit, a short game-term word in the affected_tests.py paragraph above. The earlier 320-line, 0-hit figure covered the code commit `dd9f74e741` only. The word is reworded; no code changed in attempt 2, so the unit and parity results above stand for the same code state (AGENTS.md rule 10).
- Audit 3 over the whole card diff, re-run: `git diff 58f3604e2e HEAD | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 405 lines, 0 hits`, exit 0.
