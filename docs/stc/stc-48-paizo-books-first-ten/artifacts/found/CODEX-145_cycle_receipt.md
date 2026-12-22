# CODEX-145 cycle receipt

Card ID: CODEX-145 (found in E7.2, CODEX-91)

Status: **complete** (2 of 2 R2 rows closed).

Write scope: lead grant 1 (2026-12-16 08:40, on CODEX-145, way b): `src/rules_core/corpus_loader.rs`,
`src/rules_core/equipment_resolver.rs`, `fn book_source_date` in `src/rules_core/sheet_rule.rs`; lead grant 2
(2026-12-16 12:26, on CODEX-145): `apps/desktop/src-tauri/src/corpus_fixtures.rs`, function
`add_what_a_character_can_hold` (and its tests). `book_source_date` is `pub`, not `pub(crate)`: grant 2 has the desktop
crate call it, which `pub(crate)` does not allow. Plus the shared row files
`tests/fixtures/pcg_characters/differences-import.tsv`, `differences-sheet.tsv`, `difference-count.txt`, this receipt,
`artifacts/found/CODEX-145/` (lists and their scripts), the retro log and the progress line. Settled bundles not rewritten.

Commits (before the rebase): `ab9bcaa222` (engine, grant 1), `750b356aa5` (sheet corpus, grant 2). Rebased SHAs:
`git log --grep 'CODEX-145:' origin/tranche-48`. Base: `origin/tranche-48` `c6c6581d73`.

## 1. What changed
- `load_equipment_corpus` stamps each equipment record's `source_ref.source_path` with `root.book_id` (settled bundles
  carry an empty one).
- `EquipmentLookup::of` keeps **load order** (the provenance sort is gone: every production producer left
  `source_path` empty, so it was a no-op; with the book stamped it would have re-ordered the desktop bundles), and an
  identity two books print answers with its **newest dated printing** (`book_source_date`): a later book's record
  replaces the held one when `printed(new) > printed(held)`, compared as `Option`. So:
  - **A book with no date in `BOOK_SOURCE_DATES`** (`None`) never replaces a dated printing, and a dated printing
    replaces it; between two undated books the one loaded first answers (as before). Tested.
  - Equal dates: the first loaded answers.
  - Only the identity pass ranks printings; the name, normalized-name and legacy-slug passes keep first-loaded.
- Alchemist's Kit: APG (2010-08) 5 lb / 25 gp -> UE (2012-08) 24 lb / 40 gp, as PCGen (later `.pcc` RANK wins).

## 2. The two R2 rows
`LEFT48 R2` (function of `epic-breakdown.md §5`): **13 at the base -> 11 after** (same function over
`git show origin/tranche-48:<file>` for the base).
- **Closed:** import row `investigator gear.alchemist_kit_s@backpack.weight 24 5`. Gate
  `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity`:
  - with the fix, row still listed (guest test-01, base + change): `125 differences, below the committed 126`, and
    `a listed difference is no longer measured ...: investigator gear.alchemist_kit_s@backpack.weight 24 5`; no other
    row moved (`62 of 62 builds compared`).
  - row deleted, count 126 -> 125, at `ab9bcaa222` (guest test-01): `test result: ok. 20 passed; 0 failed`, exit 0.
- **Closed (grant 2):** sheet row `investigator carried.weight 55.5 36.5`. The desktop weighs gear through
  `corpus_fixture_bundle()` (`character_hub.rs`, `compute_encumbrance_sized(..., corpus_fixture_bundle(), ...)`), and
  `add_what_a_character_can_hold` kept the first printing it met (Core Rulebook, then by book name), so APG's 5 lb kit
  was the only kit the sheet held. It now stamps each record with its book directory name and keeps an identity's
  newest dated printing (`book_source_date`; a book with no date never replaces a dated printing; a tie keeps the
  first), still skipping fixture names and `Shield (` names. The bundle still holds one record per identity.
  - Before grant 2, with the engine change only (guest test-01), the desktop gate
    `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- pcg_import_parity_desktop:: --include-ignored`
    -> `35 passed; 1 failed`: `a difference the committed list does not hold: investigator carried.weight 55.5 36.5`.
  - Red, new unit test `corpus_fixtures::tests::what_a_character_can_hold_takes_the_newest_printing_of_an_item_two_books_print`
    before the change (guest test-01): `5 passed; 1 failed`, `left: [""]`, `right: ["ultimate_equipment"]`.
  - Green: `... --bin codex-desktop -- corpus_fixtures::` -> `6 passed; 0 failed`.
  - Row deleted, count 125 -> 124; desktop gate above at `750b356aa5` (guest test-02):
    `test result: ok. 36 passed; 0 failed` (2137 s), exit 0.
  - Import gate at `750b356aa5` (it adds the sheet list's row count to its own; count 124):
    `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity` (run here, guests held) -> `20 passed; 0 failed`, exit 0.

## 3. Items whose answer moves (the lead's "72")
Two figures, two predicates, both over `data/corpus/*/_settled/equipment.json` (42 bundles at the base: `ls data/corpus/*/_settled/equipment.json | awk 'END{print NR}'`):
- **383** identities are printed by more than one book; **72** of them have printings that differ in weight or price
  (the figure on the card):
  `python3 -I -c "import glob,json;by={};[by.setdefault(e['record']['identity'],[]).append((f.split('/')[2],e['record'].get('weight_lbs'),e['record'].get('cost_gp'))) for f in glob.glob('data/corpus/*/_settled/equipment.json') for e in json.load(open(f))['records'].values()];sh=[v for v in by.values() if len({x[0] for x in v})>1];print(len(sh),sum(len({x[1:] for x in v})>1 for v in sh))"`
  -> `383 72`. `python3 -I docs/stc/stc-48-paizo-books-first-ten/artifacts/found/CODEX-145/shared_printings.py`
  prints `shared identities 383; moved 58` on stderr.
- **58** identities change their answer (first book id, the import's load order, `settled_corpus::corpus_book_dirs`
  sorts book directories) -> newest dated printing. List with old and new values:
  `artifacts/found/CODEX-145/moved.tsv` (59 lines with the header;
  `awk 'NR>1' docs/stc/stc-48-paizo-books-first-ten/artifacts/found/CODEX-145/moved.tsv | awk 'END{print NR}'` -> 58).
  Of these, 14 lose a stated weight (old a number, new `None`) and 2 lose a stated price
  (`awk -F'\t' 'NR>1 && $6=="None" && $3!="None"' ...moved.tsv | awk 'END{print NR}'` -> 14; `$7=="None" && $4!="None"` -> 2):
  the newest printing's record states none. Accepted by the lead's grant ("newest printing wins"); listed so the
  operator sees it. Examples: Powder Horn 50 -> 3 gp, Celestial Shield 7 -> 5 lb / 13170 -> 4020 gp, Black Powder
  (Dose) 0 lb -> none.
- The 72 vs 58 difference is logged: `retro.py correction` (`docs/retro/events/stc48-found-codex-145.jsonl`).
- **The sheet's corpus** (grant 2, a different load order: Core Rulebook first, fixture names skipped):
  `python3 -I docs/stc/stc-48-paizo-books-first-ten/artifacts/found/CODEX-145/sheet_moves.py` ->
  `identities 7803 records change 181 weight or price moves 49`: of the 7803 identities the sheet adds, 181 now come
  from another book, and 49 of those change weight or price.
- Pinned counts: none moved. The sheet bundle still holds one record per identity (`corpus_fixtures::` tests pass,
  including `corpus_fixture_bundle_has_two_spells_and_every_market_arm_and_armor`); the catalog rows are the generated
  tables (`equipment_catalog_rows`), not the resolver; the full root run below failed only on a digest that fails at
  the base.

## 4. Tests (TDD)
- Red, base + new tests only (guest test-01):
  `scripts/run_tests.sh -- cargo test --locked --lib -- rules_core::equipment_resolver::tests::an_ rules_core::equipment_resolver::tests::every_identity rules_core::corpus_loader::tests::an_equipment_record`
  -> `1 passed; 3 failed`: `an_equipment_record_carries_the_book_that_printed_it` (left `""`),
  `an_identity_two_books_print_resolves_to_the_newest_printing` (left `(5, 25)`, right `(24, 40)`),
  the undated test (left `(24, 40)`). `every_identity_resolves_to_its_newest_printing` passed at the base because no
  record had a book then (every date `None`): it is the population property, not the red proof.
- Green, final code (guest test-01):
  `scripts/run_tests.sh -- cargo test --locked --lib -- rules_core::equipment_resolver rules_core::corpus_loader`
  -> `27 passed; 0 failed; 1 ignored`.
- Tests added: `corpus_loader::tests::an_equipment_record_carries_the_book_that_printed_it`,
  `equipment_resolver::tests::an_identity_two_books_print_resolves_to_the_newest_printing`,
  `equipment_resolver::tests::an_undated_book_yields_to_a_dated_printing_and_two_undated_keep_load_order`;
  replaced: `every_identity_resolves_to_the_first_record_in_provenance_order` -> `every_identity_resolves_to_its_newest_printing`.
  All in existing files (no inventory row change).
- `python3 -I scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` -> `explained_desktop.tsv: 196 ruled rows`,
  `explained.tsv: 48 ruled rows`, exit 0.

## 5. Affected tests (AGENTS.md rule 10)
**Batch 1 (grant 1).** Changed files: `src/rules_core/corpus_loader.rs`, `src/rules_core/equipment_resolver.rs`,
`src/rules_core/sheet_rule.rs`, `tests/fixtures/pcg_characters/difference-count.txt`,
`tests/fixtures/pcg_characters/differences-import.tsv`. Picker `python3 scripts/affected_tests.py --base origin/tranche-48`
(exit 3):
```
3 changed files; 131 test files picked
FULL: a changed file most tests read; run the full set once for this batch:
  src/rules_core/corpus_loader.rs: the book corpus loader
    cargo test --workspace
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
    (cd apps/desktop && npm test)
    python3 -m unittest scripts/tests/test_*.py
why: corpus_loader.rs rule FULL; equipment_resolver.rs rule 2 (module rules_core::equipment_resolver); sheet_rule.rs rule 2 (module rules_core::sheet_rule)
```
FULL named `corpus_loader.rs`, so the full Rust set ran once, at `ef20846e8a` (the code of `ab9bcaa222`; the amend
changed only `differences-sheet.tsv` and `difference-count.txt`, re-proved by the two gate runs at `ab9bcaa222` in §2 and
`pcg_import_parity_desktop_the_lists_hold_the_committed_number_and_name_known_builds --include-ignored` -> 1 passed):
- `scripts/run_tests.sh -- cargo test --locked --workspace --no-fail-fast` (guest test-02): 212 result lines, 9285
  passed, **1 failed**, 167 ignored (`awk '/^test result:/{n++; p+=$4; f+=$6; i+=$8} END{print n,p,f,i}'` over the log).
  The failure, `rules_core::rules_catalog::golden_tests::every_catalog_table_view_and_lookup_matches_its_golden_digest`
  (5 gap-table ids), **fails identically at the base** `c6c6581d73` (separate tree, guest test-02, `0 passed; 1 failed`,
  same 5 digests): E7.2's gap-table regeneration `b2745f217f` without a re-pin. Found card **CODEX-167**.
- `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --no-fail-fast`
  (guest test-01): 6 result lines, 1739 passed, **1 failed**, 285 ignored. The failure,
  `character_hub::tests::every_offered_monster_race_agrees_with_its_converted_record` (skunk, platypus, walrus: 4 of
  1095), **fails identically at the base** (run here, both guests held: `0 passed; 1 failed`, same 4 lines). Already
  card **CODEX-152** (found in E1.6, Open).
- Not run: `npm test` and `scripts/tests/test_*.py` (no file they read changed: no frontend or Python file in the
  diff); the slow tier (left to the PR check) except the desktop parity gate run in §2 with `--include-ignored`.

**Batch 2 (grant 2).** Changed since batch 1: `apps/desktop/src-tauri/src/corpus_fixtures.rs`, `book_source_date`
`pub(crate)` -> `pub` in `src/rules_core/sheet_rule.rs`, `differences-sheet.tsv`, `difference-count.txt`. The picker
(exit 3, FULL still names `corpus_loader.rs` from batch 1; 11 changed files with the docs, 141 test files) adds
`corpus_fixtures.rs: rule 2 rust source: bin codex-desktop of codex-desktop, module corpus_fixtures`. The full set does
not run again (rule 10: once per code state for a FULL file; batch 2 does not touch `corpus_loader.rs`). Ran:
- the picker's desktop line, at `750b356aa5` (guest test-01):
  `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- abilities:: added_book_records_reach_the_player:: authoring_workbench:: characterHub::recomputeCharacter:: character_hub:: class_feature_descriptions:: class_feature_feat_bridge:: class_spell_levels:: companion_pool_catalog:: corpus_fixtures:: corpus_full:: equipment_catalog:: import_the_two_new_books:: import_writes_equipment_sets:: intelligent_item_catalog:: pcg_import_parity_desktop:: pcg_sample_dir_import:: pf1_adapter:: reference_library_catalog:: rule_system_adapter:: sf_adapter:: sf_catalog:: sf_choices:: sf_creation:: sf_drone_print:: sf_level_up:: sf_oracle_parity:: sf_sheet_print:: spell_catalog::`
  -> `927 passed; 1 failed; 130 ignored`; the one failure is the monster race test above (CODEX-152, fails at the base).
- the desktop parity gate with `--include-ignored` (§2) -> `36 passed; 0 failed`.
- the import parity gate (§2 bullet "Import gate").
- the root `sheet_rule` change is visibility only; `rules_core::sheet_rule` ran green in batch 1's full run.

## 6. Audits (on this card's diff, `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: no output. 2. No-stub (case-insensitive): no output. 3. Name guard:
`name-terms: stdin 300 lines, 0 hits`, exit 0 (both commits). 4. PI: no record written (no corpus or bundle file changed). 5. Wired
integration, four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`. 6. Not an
E6 card.

## 7. Rows of §7
- **YouTrack:** CODEX-145 `Done` (read back after the write); comments by this card: 5 (start, an early partial
  report written before grant 2 was seen, its correction, found card, done). Tag `todd-review` and its block were
  already on the card (the newest-printing decision); unchanged.
- **Found cards:** CODEX-167 (golden digests not re-pinned after E7.2's gap tables; on the sprint, relates to CODEX-145).
  CODEX-152 already existed for the monster race test.
- **Does not cover:** which record a held item resolves to by its display name or a legacy slug when two books print
  it (only the identity pass ranks printings); whether a newest printing whose record states no weight is the better
  answer (14 items lose a weight, §3); the third corpus the desktop builds (`corpus_full.rs`, 6 books, loaded through
  `load_equipment_corpus`, so it follows the resolver rule; no gate reads its weights); characters outside the committed
  and sample files.
