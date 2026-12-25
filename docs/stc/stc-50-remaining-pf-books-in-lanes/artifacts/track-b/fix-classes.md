# Tool fix "classes" receipt (todo T-8): PARTIAL

Status: the list generator is done and tested; the Rust side is written but **not compiled or run** (see
"Not run").

Tree `.worktrees/stc50-fix-classes`, branch `stc50/fix-classes` from `origin/tranche-50` at bd00293914.

## What changed

1. **The class-family book list is generated.** `scripts/book_registry.py` has a 21st list, `class_family_books`
   (row `    "{id}",`, ordered by `at`, a new book gets it when its `book.json` counts a PCGen class:
   `kinds.class.pcgen > 0`). The block sits inside `CLASS_FAMILY_BOOKS` in
   `src/rules_core/pilot_compute/generic_class_chassis.rs`; `core_rulebook` and `advanced_players_guide` stay after
   the block, by hand, so a joined book always goes before them (the order test pins them last). The 19 held books
   that were in the list carry their entry (`at` and their history comment) in `book.json` `registry`.
2. **One list, not two.** The desktop copy in `apps/desktop/src-tauri/src/class_catalog_generic.rs` is gone; it
   imports `codex::rules_core::pilot_compute::CLASS_FAMILY_BOOKS` (a `pub use` re-export). The list became
   `&[&str]` (an array type would carry its length, a number the join would move by hand). The desktop length pin
   (`assert_eq!(n, 21)`) now counts the `book.json` files that name the list, plus 2.
3. **A class two books print gets a newest-printing verdict.** `reprint::newest_class_printing`
   (`crates/codex-ingest/src/pcgen_import/sheet_rule/reprint.rs`) answers when the reference resolver gave none:
   the printings' `CLASS:` rows share name and `KEY:`, their `TYPE:` tags agree, no book is a variant line, every
   book has a `SOURCEDATE:` and exactly one is latest. `stamp_class_printings` uses it as the fallback, so
   `provenance.printing.newest` is written and `multiclass_fold::resolve_printings` (case 1) picks that printing.
4. **The fold's shared-slug test accepts a verdict.** `every_slug_two_books_state_has_one_chassis_across_its_printings`
   still requires one chassis across printings, unless the converter named the newest printing; then
   `resolve_printings` must return exactly that printing. The Cyphermage expectation in
   `the_chassis_cites_the_newest_printing_in_any_order` moves from `newest: None` to the Adventurer's Guide printing
   (the rule now names it; the cited book was already Adventurer's Guide).

## Decisions (made without the operator)

1. **Single source over two generated copies**: the task named both copies; one list read by both crates removes the
   drift the old doc comment warned about ("same books, same ORDER") and needs no second marker block.
2. **The class rule is name, key and type, not token identity.** A revised reprint changes the numbers (Steel Falcon:
   `asol_classes.lst:10` MAXLEVEL 5, Will `(lvl+1)/3`; `ag_classes.lst:397` MAXLEVEL 10, Will `(lvl+1)/2`), and a
   class row has no `DESC:`, so the field-by-field test of `newest_printing` can never prove a revised class. PCGen
   keys a class by its `KEY:` (else its name), so one key in two non-variant books is one class. The reference
   resolver (`newest_printing`, used for every ambiguous reference) is unchanged; only the class stamp falls back.
3. **`melee_tactics_toolbox` moved before the three batch-1 books** (`at` 15; it has no class record, so no output
   moves) so that `--join` of the batch-1 books reproduces the committed list exactly (proof below).
4. The supersession register (`scripts/supersession_register_gate.py`) was not changed: it holds identical pairs only
   (first print owns), so a revised class cannot be an entry; the rule lives in the converter.

## Proof

- `python3 -m unittest scripts/tests/test_book_registry.py`: red first (`KeyError: 'class_family_books'`, 2 errors
  of 5), then `Ran 5 tests ... OK`. New test `test_join_gives_a_book_with_a_class_the_class_family_row_after_the_held_books`;
  the join test now also checks a book with no class kind stays out.
- `python3 scripts/book_registry.py --check`: `21 of 21 lists current` (the block equals what the 19 manifests render).
- Join reproduction for chronicle_of_the_righteous, city_of_strangers, dark_markets (hand-added in J1 fix round 2):
  `test_join_of_the_last_joined_class_books_reproduces_the_class_family_list` deletes their entries in a scratch
  copy, `--write` (19 rows -> 16), `--join` the three, `--write`: the rows equal the committed
  list, same order (the join writes no history comment lines). All 6 tests: `Ran 6 tests ... OK`.
- `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: `PASS`, total counted 0.
- `python3 scripts/test_inventory.py render` and `check`: `ok: 1449 units = 1449 inventory rows` (row added for
  `reprint.rs`, now a file with tests).

## Not run (why the status is partial)

The host's cargo slots stayed full: `scripts/run_tests.sh -- bash <scratch>/proof.sh` waited 2400 s and exited 75
(`this box kept 3+ cargo processes for 2400 s; nothing was run`, 18:16); an earlier single `cargo test` waited the
same way (`ps -ef | grep -cE "[c]argo (test|build|run)"` printed 16 to 20 during the wait). So none of these ran:

1. `cargo test --locked -p codex-ingest --lib -- pcgen_import::sheet_rule::reprint::tests` (2 new tests). The red
   step was never observed: the stub (`None`) was replaced by the rule before any compile.
2. `cargo build --locked --release -p codex-ingest --bin sheet_rule_convert`, then `sheet_rule_convert --write` on
   the held tree. Expected: 4 held class files gain `printing.newest` = the Adventurer's Guide printing (Cyphermage in
   `adventurers_guide` and `inner_sea_magic`, Red Mantis Assassin in `adventurers_guide` and `inner_sea_world_guide`;
   today `newest` is absent, `python3 -c` over `data/sheet_rules/*/class/<slug>.json` `[0].provenance.printing`).
   Those regenerated files are not in this branch; the converter's `--check` will call them stale until a run writes them.
3. The andoran_spirit_of_liberty proof: lane folder checked out, `book_registry.py --join andoran_spirit_of_liberty`,
   `--write`, rebuild, `sheet_rule_convert --write`, then
   `cargo test --locked -p codex --lib -- rules_core::pilot_compute::multiclass_fold:: rules_core::pilot_compute::generic_class_chassis::`
   with the Steel Falcon pin rows added. The prepared script is the list above in order.
4. The desktop crate (`class_catalog_generic.rs` import and the derived length pin) was not compiled.
5. The 5-record hand comparison with the PCGen lines was done on the class rows only (Steel Falcon
   `asol_classes.lst:10` / `ag_classes.lst:397`, Cyphermage `ism_classes.lst:62` / `ag_classes.lst:89`, Red Mantis
   Assassin `iswg_classes.lst:57` / `ag_classes.lst:325`, Student of War `sos_classes.lst:36` / `ag_classes.lst:441`,
   Lion Blade `isi_classes.lst:43` / `teog_classes.lst:5`): name and `TYPE:PC.Prestige` agree in each pair; no
   converted output was compared, because the converter did not run.

The changed Rust files parse (`rustfmt --edition 2024 --check <file>`: no `error` line for each of the 5 files).


## How a join uses it

1. `python3 scripts/book_registry.py --join <ids>` then `--write`: a book whose `book.json` counts a PCGen class gets
   `registry.class_family_books` (`at` = the last + 1) and its row in `CLASS_FAMILY_BOOKS`, before the core books.
   No hand edit of `generic_class_chassis.rs` or `class_catalog_generic.rs`.
2. `sheet_rule_convert --write` (section 5 step 5): a class the book prints again (Steel Falcon in
   andoran_spirit_of_liberty) is stamped with `printing.newest` = the latest-dated printing.
3. Pins the join still moves (by hand, from the failing test's print): the shared-slug list in
   `multiclass_fold.rs` (`every_slug_two_books_state_has_one_chassis_across_its_printings`), the shadowed-slug list in
   `generic_class_chassis.rs` and in `class_catalog_generic.rs`, and the chassis / census counts J1 fix round 2 names.

## Not covered

- Order: a joined book goes after every held book. Where order matters (desktop first-listed-wins for a shadowed slug,
  `class_catalog_generic.rs`) a joined book never wins over a held book; the core chassis table reads the verdict, not
  the order.
- `kinds.class.pcgen > 0` admits a book whose classes are only `.MOD` lines or monster classes; harmless (the readers
  skip non-conventional records), but the row is there.
- Two printings in one book, two books with the same `SOURCEDATE:`, or an undated book get no verdict (as before).
- Same name and key with a different class meaning. 42 class names are printed by two or more Pathfinder book
  folders (`grep -rn -P "^CLASS:[^\t]+\t.*\bHD:" --include=*.lst $PCGEN_CORPUS_ROOT/pathfinder`, `.MOD`/`.COPY`
  rows left out, grouped by name; the same awk over its output with `/psionics/` gives 33); 33 are one third-party psionics line printed twice. I read 8 side by side
  (Steel Falcon, Pathfinder Delver, Student of War, Pathfinder Savant, Lion Blade, Arcane Trickster, Cyphermage,
  Red Mantis Assassin): all reprints of one class. Lion Blade (`isi_classes.lst:43` HD 8, `teog_classes.lst:5` HD 6)
  shows why HD is not an identity field.
- No corpus class records are written (the converter's class rules carry the chassis); T-8's "class" todo in each
  book's `book.json` stays.
