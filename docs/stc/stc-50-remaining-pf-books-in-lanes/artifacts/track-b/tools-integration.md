# Tools integration: the seven tool fixes in one branch

Tree `.worktrees/stc50-tools`, branch `stc50/tools` from `origin/tranche-50` at 409a88c705. Race ruling D-2: narrow
tests only (no full set, no slow tier, no `verify.sh --quick`). Decisions made without the operator are marked
**Decision**. This task ran twice: the first agent made the merges, the Python checks, the converter output and one
local cargo queue entry; the second (this receipt's writer) committed the converter output, ran the owed tests on the
test broker, finished section 5 and wrote this file.

## Per fix

All seven are merged with `git merge --no-ff`, in the given order. None was reverted.

| Fix | Merge | Conflicts and how resolved | Rust compiled and tested here |
|---|---|---|---|
| join-tools | 5f926a2347, then b6f97056ad | none at merge. Items 2, 3, 5 lived uncommitted in the fix tree; copied in as b6f97056ad, with the two inventory rows the receipt asked for (`gen_cache_equipment_gap.rs`, `gen_cache_feat_gap.rs`) | yes |
| neutral-names | 82302dea6e | none | yes |
| classes | 4c06d018ed, then 06bcd82883 | none at merge. `book_onboarding_check.py` looked for the old `const CLASS_FAMILY_BOOKS: [&str; 17] = [` header; it now reads the slice header the fix made, and the `BY_HAND` text in `book_counts.py` says the row comes from `--join` | yes |
| monsters | e5eefe2d6c | `scripts/tests/test_book_registry.py`: kept both sides' tests (the class family join test and the monster/companion join test) | yes |
| spells | b2e26389d3 | none | yes |
| traits | 469a24efd9 | `scripts/book_lane.py`: join-tools added `--after-join` and `keep_unchanged_stamps`, traits added `make`, `files` and the `only` argument; both kept. Both fixes made `run` keep `book.json` `registry`: **Decision**: one place owns it (the keep at the manifest write, `scripts/book_lane.py` line 291). `scripts/book_registry.py`: the spell fix's `spell_file` derive and the traits fix's class feature `file` derive both kept. `scripts/tests/test_book_lane.py`: both test classes kept | no Rust in this fix |
| auto-pins | acd989791f | none (4cc05f1151 renders the inventory page from the merged rows) | Python only |

7ad52fbcb5 commits what `sheet_rule_convert --write` makes on the merged head (24 files under `data/sheet_rules`).
**Decision**: this is generated output of the merged tools, not a book folder, so it is committed. Without it the
converter's `--check` would call those files stale. It holds two changes, both of which the fix receipts expected:
the neutral ids of `andoran_birthplace_of_freedom` and `cities_of_golarion` lose the term (`..._monster_andoran_birthplace_...`
becomes `..._monster_pi_birthplace_...`, and `..._cities_of_golarion_...` becomes `..._cities_of_pi_...`; fix-neutral-names),
and Cyphermage and Red Mantis Assassin get `printing.newest` in their 4 class files (fix-classes). `git show --stat 7ad52fbcb5`.

## Generated lists against origin/tranche-50

`python3 scripts/book_registry.py --check`: `book_registry: 33 of 33 lists current`. The only change it makes to a
list the 11 joined books already had is in `CLASS_FAMILY_BOOKS`: `melee_tactics_toolbox` moves up one place
(`git diff origin/tranche-50 HEAD -- src/rules_core/pilot_compute/generic_class_chassis.rs | grep -E '^[-+] +"'`).
This is right: fix-classes decision 3 moved it so that `--join` of the three batch-1 class books gives the committed
list back. The book has no class record, so no output moves. The new lists (spell, monster, companion) start as empty
blocks for the held books.

## Tests and results

Python, after the last merge and again on the final head (oracle env set, lane tool on PATH):
- `cd scripts && python3 -m unittest discover -s tests -p 'test_book_*.py'`: OK.
- `python3 -m unittest scripts/tests/test_codex_neutral_name.py scripts/tests/test_declared_pi_shipping_defect2_regen.py scripts/tests/test_ingest_ability_pi_rename.py scripts/tests/test_ingest_simple_filename_kinds.py scripts/tests/test_pins_from_tests.py scripts/tests/test_transcribers_write_the_data_package.py scripts/tests/test_transcribe_monster_tables.py scripts/tests/test_classify_companion_rows_book_dirs.py`: OK (skipped=1).
- `python3 scripts/book_registry.py --check`: 33 of 33 current. `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`: `ok: 1452 units = 1452 inventory rows`. `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: PASS.

Cargo, head 7ad52fbcb5 (the code is the same at the final head; later commits change only this receipt and section 5).

Local, one queue entry through `scripts/run_tests.sh` (`CARGO_TARGET_DIR=$HOME/cargo-target/stc50-tools`, release):
- `cargo build --locked --release -p codex-ingest --bin gen_equipment_gap_tables --bin gen_feat_gap_tables --bin sheet_rule_convert`: ok, 332 s.
- `gen_equipment_gap_tables` on the head: `git status --porcelain data/rules_tables src crates` printed nothing. This is
  join-tools item 2 on the real tree: the 7 held gap tables the old binary rewrote stay as they are. `gen_feat_gap_tables`: nothing changed.
- `sheet_rule_convert --write` (246 s), then `--check`: `records=55636 converted=55636 refused=0 ... verdict=PASS`.
- `cargo test --locked --release --no-fail-fast -p codex-ingest --bin gen_equipment_gap_tables --bin gen_cache_feat_gap --bin gen_cache_equipment_gap --bin enrich_equipment_raw_tokens --bin gen_feat_gap_tables --bin gen_book_cache --bin ingest_spells`:
  all green: 10 + 9 + 1 + 1 + 34 + 10 + 26 passed, 0 failed (1009 s).
- `cargo test --locked --release --no-fail-fast -p codex-ingest --lib -- pcgen_import::sheet_rule::reprint:: pcgen_import::cache_gen::feat_gap:: pcgen_import::cache_gen::spell_lane_dump::`: 27 passed, 0 failed.
- I stopped the rest of the local entry (codex lib, desktop) once the broker had run the same tests green.

Test broker (`~/.local/bin/stc50-lease`, debug profile, warm build folder). 6 calls started: 4 at once, then 2 more.
Machines: at most 2 at a time. 3 of the first 4 calls got `no machine` (exit 75) after the 604 s wait.
- `cargo test --locked --no-fail-fast -p codex --lib -- rules_core::codex_neutral_name:: rules_core::pi_screening:: rules_core::pilot_compute::multiclass_fold:: rules_core::pilot_compute::generic_class_chassis:: rules_core::rules_data_package:: rules_core::rules_catalog::control_tests:: rules_core::spell_resolver:: rules_core::class_census:: rules_core::sheet_rule::schema_publish_tests:: rules_core::rules_catalog::monster_chassis:: rules_core::rules_catalog::companion_chassis::`:
  172 passed, 0 failed, 7 ignored. Wall time 338 s.
- `cargo test --locked --no-fail-fast -p codex-ingest --bin sheet_rule_convert --bin declared_pi_shipping_audit --test sheet_rule_convert_gate`:
  22 + 3 + 33 passed, 0 failed (22 ignored in the gate). Wall time 706 s.
- `LEASE_TARGET=desktop ... cargo test --locked --no-fail-fast --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- class_catalog_generic:: class_catalog:: spell_catalog:: corpus_ingest_diagnostic::`:
  58 passed, 0 failed. Wall time 478 s, on the second try (the first got no machine).
- `cargo check --locked --workspace --all-targets`: finished, exit 0, no error. Wall time 517 s.
- I stopped the codex-ingest bins and lib calls once the local entry had run them green.

No compile error and no failing test, so no source fix was needed.

**Decision, about the picker:** `python3 scripts/affected_tests.py --base origin/tranche-50` says FULL, because
`src/rules_core/rules_data_package.rs` (the rules-table loader) changed. On the held books that change is only empty
marker blocks (fix-spells and fix-monsters). Under ruling D-2 the full set is not run here. The PR check is the gate.

## The join recipe

`docs/stc/stc-50-remaining-pf-books-in-lanes/workflow-instruction.md` section 5 now holds one ordered command list:
environment; lane data; the lane-data fix-ups (licence text, neutral names with the race-trait `--remediate`, traits
through `book_lane.py make`); zero-record leave-out; added inventory; monster and companion transcribers; registry;
by-hand gap rows from `book_lane.py files`; spells (`ingest_spells`, `gen_cache_spell_lane_dump`); the whole-tree
generators; registry again; normaliser; `gen_book_cache` per monster or companion book; enrichers; `gen_settled_corpus`
after them; lane recount with `--after-join`; converter; `book_counts.py --write`, `--pins-from-tests`, `--check`;
the judgment rows last; the section 6 stages. Every command in it was checked by name against the scripts (`-h`, or
a grep of the argument parser). `python3 scripts/brief_check.py docs/stc/stc-50-remaining-pf-books-in-lanes/workflow-instruction.md`
reported one finding, a missing path to this receipt; it is gone once this file is committed.

## What is unproven

- The section 5 recipe has never run end to end on a batch. Each step was proven only by its fix's own receipt, on
  that fix's books.
- `book_counts.py --pins-from-tests` has never run live (fix-auto-pins "Not covered"). The first join that uses it is
  its first run.
- The fix-classes andoran_spirit_of_liberty proof (a Steel Falcon verdict on a lane book) did not run. Only the held
  Cyphermage and Red Mantis Assassin verdicts are proven, by the converter output in 7ad52fbcb5.
- The champions_of_purity `cop_feats.lst:11` neutral feat rename was not run on the real line. The unit test is green.
- The spell blocks generated for a new book compiled only in fix-spells' proof state. Here the blocks are empty.

## Not covered

- No full set, no slow tier, no `verify.sh` stage, no frontend test (D-2). Of the picker's list, only the modules the
  merges touched ran.
- Ignored (slow) tests in the filtered modules did not run (7 in the codex lib, 22 in `sheet_rule_convert_gate`).
- Integration test targets of `codex` and `codex-ingest` that read `data/sheet_rules` were not run, except
  `sheet_rule_convert_gate`. The converter output they read changed in 7ad52fbcb5.
- No book was joined and no batch pin moved (task item 5).
