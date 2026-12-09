# E4.10 plan — the path for a new Pathfinder book

Stage `plan`, read-only. SHA read: `cadb95e2e152277945eacd6349cf35546397ee97` (`origin/tranche-47`); wrong-base
check passed (`b7de7a56a5` is an ancestor). Row `E4.10` is `todo`; `E0.MC` is `complete` (`dc730155bf`).
`origin/stc47/e4.10` does not exist (`git ls-remote origin refs/heads/stc47/e4.10` prints nothing): no earlier
attempt to carry on. Lead note for Run B read (D-26 to D-32). No cargo was run; nothing below is proven by a run.

Short forms: `PI` = `crates/codex-ingest/src/pcgen_import`; `R` = `origin/tranche-47`.

## 0. What I checked myself (each with its command)

| Fact | Value | Command |
|---|---|---|
| Oracle folders under the one subtree | 25 | `ls -d $PCGEN_CORPUS_ROOT/pathfinder/paizo/roleplaying_game/*/ \| awk 'END{print NR}'` (oracle at the pin of `scripts/pcgen-oracle-pin.env`) |
| Held book folders | 38 | `git ls-tree -d --name-only R data/sheet_rules/ \| awk -F/ '$NF !~ /^_/' \| awk 'END{print NR}'` |
| The 25 are all held; the other 13 held are exactly the 13 `EXTRA_BOOK_DIRS` ids | 0 / 13 | `comm -23 rpg held` prints 0 lines; `comm -13 rpg held` prints the 13 ids of `closure.rs:35-47` |
| Python `FileFinder.BOOK_DIRS` | 38 keys, sorted by id | `git show R:scripts/supersession_register_gate.py \| awk 'NR>=87&&NR<=124' \| awk 'END{print NR}'` |
| Frozen inventory | 49,450 units, 37 distinct `book`, 19 kinds | `python3 -I -c "import json;u=json.load(open('docs/work-inventory.json'))['units'];print(len(u),len({x['book'] for x in u}),len({x['kind'] for x in u}))"` |
| `EXTRA_BOOK_DIRS` readers outside `closure.rs` | 0 in code (1 comment, `scripts/ground_truth_evidence_guard.py:63`) | `git grep -ln EXTRA_BOOK_DIRS R -- . ':!docs' ':!archived-tests'` |
| `read_inventory` callers | 2 (`mod.rs:323`, `:399`) | read of `PI/sheet_rule/mod.rs` |
| Desktop depends on `codex-ingest` | yes | `git grep -n codex-ingest R -- apps/desktop/src-tauri/Cargo.toml` (line 49) |
| Spine file list for the card | 8 files (below), `files_estimate: true` | `spine.json`, entry `E4.10` |

So a 38-row table changes no read set **at this pin**: today `load_for` reads every child of the subtree (25) plus
13 extras; the table names the same 38.

## 1. Rulings this plan makes (the card's "Plan step")

**1.1 Registration or mention.** One test: *remove the book's entry from this place. Does a reader stop reading,
serving or counting the book, or does a gate go red?*

- **registration** — yes. A list, map, match arm, folder or file a reader walks or looks up by book. The checker
  checks it; a book missing from one that applies to it is a fault.
- **count** — a pinned total a new book moves (for example `closure.rs`'s `len() == 38`, the feat totals at
  `feat_catalog.rs:612`, `feats_all.rs:601`, `apg_acg_feat_catalog.rs:381`). The checker names the file; it never
  checks the number and a count is never a fault. Whoever brings the book moves it with its own command.
- **mention** — everything else: one record's source tag, a comment, a fixture of one record, a doc. Not in the
  checker.

A place may be **kind-conditional** (applies only to a book that has races, or equipment, or feats, or spells).
The kinds a book has come from the oracle (`census_independent.count_objects`, the way `book_census.py` reads
them), never from a hand list.

**1.2 Where the table lives.** In `PI/system_books.rs`, as one Rust const, **not** a TSV and not a new module:

```rust
/// Every book directory a system's converter reads, relative to PCGEN_CORPUS_ROOT. One row per line.
pub const BOOK_DIRS: BookRegistry<&str> = BookRegistry::pathfinder_only(&[ /* 38 rows */ ]);
```

Why: the card fixes the shape (`BookRegistry`, Pathfinder only); a `const` slice cannot be built from
`include_str!`; `system_books.rs` is already in the card's file list, so no new file and no `mod` line; a book id
stays the directory's last segment, as `load_for` derives it today, so the row is a bare `&str` and there is no
second column to drift. Python reads the same rows from the Rust source text (precedent: `sheet_rule_parity.rs:88`
reads `RACE_CORPUS_BOOKS` out of `race_resolver.rs` the same way). Not under `data/` (no `data` token).
Row order: sorted by book id, the order today's Python dict has, so the Python dict is equal **and** in the same
order after the change.

**1.3 "The hand lists become one table" means two lists, not twelve.** Merged onto the table in this card:
`closure::EXTRA_BOOK_DIRS` (13) and `supersession_register_gate.FileFinder.BOOK_DIRS` (38). Every other hand list
(`RACE_CORPUS_BOOKS`, both `BOOK_INPUTS`, `EXPECTED_PER_BOOK`, `ingest_spells` `BOOKS`, `corpus_full` `BOOKS`,
`spell_lane_dump::book_specs`, `equipment_gap.rs`, `gen_book_cache.rs`, `RuleSetId`, the stub list at
`tests/source_audits/stub_registry_matches_stub_manifests.rs`) is a **subset with its own columns**; rewriting them
is scope the card does not grant (several sit under `hub`). They become rows of the checker's place table instead.
`scripts/t2b_remeasure_other_bucket_probe.py:19` holds its own copy of the dirs: a retired probe, left alone,
named in the receipt.

**1.4 Player Companion (lead default, D-14, option A).** One row for the **line**, with the shared evidence, in a
dated addendum at the **end** of `license-matrix.md` — not inside the per-book table, so the card's own pin
(`awk 'NR>=95 && NR<=131 && /^\| /' docs/governance/license-matrix.md | awk 'END{print NR}'` = 37) and the four
"of 37" figures do not move. The row says in words that it is not a 38th book and that each book gets its own
per-book row when it comes in.

**1.5 The checker is a report here, not a gate** (no `gate` token). The receipt says so and names its runners:
E4.11 and STC-48 item 2. AGENTS.md rule 8 applies: the receipt states plainly that the control is unbuilt in this
card and who builds it.

## 2. Order of the changes

Before step 1 (build stage): the wrong-base command; `lane-books` lock; `git status --porcelain`; `df -h /`;
`files_you_own.py` on the 8 spine files plus the files §5 adds; the RED
(`ls scripts/book_onboarding_check.py` → exit 2, the lead's line); and the **before** run, through the door
(a guest fetches the oracle itself, `scripts/run_tests.sh:270`):

    scripts/run_tests.sh -- cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --check

Record exit code and the `records=… converted=… refused=…` line. If it is not exit 0 before any edit, stop:
return `declined` with the line (the card's premise is false). Never `--write`.
Also record, before any edit, the fingerprint of the Python list:

    python3 -I -c "import sys,json,hashlib;sys.path.insert(0,'scripts');from supersession_register_gate import FileFinder as F;print(len(F.BOOK_DIRS),hashlib.sha256(json.dumps(list(F.BOOK_DIRS.items())).encode()).hexdigest())"

### Step 1 — the one table, read by the closure (Rust, root cargo)

1. RED: rewrite `closure.rs:1071-1072` (inside `the_book_subtree_is_keyed_by_game_system`) to read
   `system_books::BOOK_DIRS`. It does not compile until the const exists; quote the compiler line.
2. Add `BOOK_DIRS` to `system_books.rs` (38 rows, one per line, sorted by id). Fix the two doc comments there that
   say Pathfinder "registers none here" so they still read true for `BOOK_PCCS`/`CONVERTED_BOOKS` only.
3. `closure.rs`: delete `EXTRA_BOOK_DIRS`. In `load_for` replace the `read_dir(&books_dir)` collect and the extras
   loop (`:454-467`) with one loop over `system_books::BOOK_DIRS.books(system)`; a row whose directory is missing is
   an error naming the path. Keep `BOOKS_RELATIVE`, the `let [books_relative]` refusal and the
   "pinned corpus not found … set PCGEN_CORPUS_ROOT" check exactly as they are: 3 other readers use the const
   (`corpus_literal_sweep.rs:51`, `v06_corpus_trap_report.rs:71`, `sheet_rule/mod.rs:2246`), and the Starfinder
   branch above it (`:438`) is untouched.
4. Tests (in the existing test fn, plus one new):
   - const facts: Pathfinder has 38 rows; ids (last segment) are unique; every row starts `pathfinder/`; exactly 13
     rows are outside `BOOKS_RELATIVE`; Starfinder and the third system are empty; the Starfinder refusal assert
     stays.
   - new, oracle-present (skips with a printed line when the checkout is absent, the pattern of `mod.rs:2244`):
     every child directory of `BOOKS_RELATIVE` on disk is a table row. This replaces the old silent behaviour (any
     new folder under the subtree was read) with a loud one at a pin move.
5. Grep before deleting: `git grep -n 'EXTRA_BOOK_DIRS\|extra book directory not found' -- . ':!docs' ':!archived-tests'`.

### Step 2 — Python reads the same table

1. RED first, in `scripts/tests/test_supersession_register_gate.py` (existing file, one new test): the rows parsed
   from `system_books.rs` equal `FileFinder.BOOK_DIRS` as an ordered list of `(id, dir)`. It fails while the parser
   does not exist.
2. `scripts/supersession_register_gate.py`: replace the 38-line dict literal (`:86-125`) with a small reader of the
   `pub const BOOK_DIRS` block of `system_books.rs` (rows between the const line and its `]);`, one quoted
   `pathfinder/…` string per line, id = last segment). It **fails closed**: no const, no terminator, zero rows, a
   line in the block it cannot read, or a duplicate id raises with the file name. `FileFinder.BOOK_DIRS` keeps its
   name and type (a dict), so `book_census.py:193`, `class_spell_census.py:288` and every test that passes or
   patches `book_dirs` need no edit.
3. Proof nothing moved: the fingerprint command above prints the same `38 <sha>` as before the edit.

### Step 3 — the inventory for added books

1. `PI/sheet_rule/mod.rs`: add `ADDED_WORK_INVENTORY: PerSystem<Option<&str>>`
   (`pathfinder_1e: Some("docs/work-inventory.pathfinder-1e-added.json")`, the others `None`). `read_inventory`
   reads the frozen file as today, then, when the system has an added file, reads it and appends its units
   **after** the frozen ones (inventory order of every existing unit is unchanged). It refuses, with the file name
   in the message: a missing or unparsable added file; an added unit whose `book` already has units in the frozen
   file; an added unit whose `id` is already present. The `CONVERTED_BOOKS` filter below (`:110-119`) is untouched:
   Pathfinder's list is empty, so it is skipped for Pathfinder, and Starfinder has no added file.
   `InventoryFile`/`InventoryUnit` do not change (they read `units` and 8 fields).
2. RED first (Rust unit tests beside `read_inventory`, on a scratch repo folder under the system temp dir — the
   crate has no `tempfile` dependency and gets none): (a) added file with 0 units → the units equal the frozen
   file's, same order; (b) one added unit of a new book → it is last; (c) an added unit of a frozen book → `Err`;
   (d) no added file → `Err` naming it.
3. `scripts/book_inventory_producer.py` (new; the name the spine gives) and
   `scripts/tests/test_book_inventory_producer.py` (new). Model: the Starfinder producer (its shape is copied, the
   file is neither imported nor read, and no `docs/stc/` path appears).
   - `--out <file> [--book <id> …]` writes; `--check --out <file>` makes the file again for the `books` it lists
     and fails on any difference. With no `--book` it writes the empty file. Deterministic, no timestamp;
     `oracle_sha` from `scripts/pcgen-oracle-pin.env`; off pin → exit 1 (the model's rule).
   - A `--book` must be a row of the one table (read through `FileFinder.BOOK_DIRS`) and must have **no** unit in
     the frozen file; otherwise exit 1. (`core_essentials` is a table row with 0 frozen units; it is not an "added
     book" unless someone names it. That is why "added" is an explicit list held in the output file's `books`,
     never `table − frozen`.)
   - Unit fields: the 8 that `InventoryUnit` reads (`id` = `<book>:<kind>:<slug>`, `book`, `kind`, `name`,
     `corpus_key`, `source_file` as a basename, `source_line`, `type_facet`) plus `origin` and `visible`. No
     status, evidence or wiring field: those came from retired instruments.
   - File name → kind and row → unit rules: recover them from the retired producer in history
     (`git log --diff-filter=D --format=%H -1 -- src/bin/v06_work_inventory.rs`, then `git show <sha>^:<path>`),
     not from guesswork. **Fail closed**: a `.lst` whose family the producer does not know, or a row of a kind it
     does not produce, is exit 1 naming the file (the model's `UNCLASSIFIED_FILES`), never a skipped row.
   - Every `.lst` row of an added book lands in exactly one disposition (unit, `.MOD` of a declared record,
     `.FORGET`, directive, config …), and `units + non-units == rows` per book is checked in the script.
4. Hermetic test (fixture tree in a temp dir, the pattern of `test_book_census.py`): no `--book` → empty `units`;
   a fixture book → the expected ids, kinds and dispositions, rows closing; a book with frozen units → exit 1; an
   unknown file family → exit 1; `--check` passes on a fresh file and fails on an edited one.
5. **The proof that matters (rule 7): the frozen file is ground truth for 37 books.** Run the producer's unit
   derivation on each of the 37 frozen books to a scratch path under `$HAND` (a test hook or a `--dry-run-held`
   flag that bypasses only the "no frozen units" refusal and never writes into the repo) and compare
   `(book, kind, source_file, source_line)` sets with the frozen units, per kind:
   `frozen ∩ produced / frozen` and `produced − frozen`. Write `$HAND/producer-agreement.tsv`, copy the table (counts
   only) into the receipt with its command, and compute it twice (Python sets; `sort | comm` + awk).
   - A kind at 100% both ways on all 37 books goes into the producer's `KINDS_PROVEN` set.
   - A kind below that is **not** produced: the producer refuses a book that holds a row of it (exit 1 naming the
     kind). The receipt lists those kinds with their figures. E4.11 reads that list before it starts; a kind one of
     its books needs and the producer refuses is E4.11's first blocker, stated now, not found later. The builder
     reads the kinds the next books need from the committed book census (counts only; no detail of either book in
     any file of this card) and says in the receipt whether each is in `KINDS_PROVEN`.
6. Commit `docs/work-inventory.pathfinder-1e-added.json` as the producer wrote it with no `--book` (0 units). It is
   committed, not optional: a missing file is an error (1c), so a bad merge cannot drop added books silently.
   `docs/work-inventory.json` is never edited (`sha256sum` before and after, against the hash in
   `docs/work-inventory.FROZEN.md`).

### Step 4 — the checker

1. RED: `python3 -m unittest scripts/tests/test_book_onboarding_check.py` → the module is missing; quote the line.
2. `scripts/book_onboarding_check.py` (new). Standard library only; reads no `docs/stc/` path.
   - `PLACES`: its own table, one row per place: `id`, `path` (may hold `<book>`), `class`
     (`registration` | `count`), `find` (one of a few matchers), `applies` (`always` or a kind), `why` (one line).
     Matchers, no more than needed: `table` (a row of the one table); `path_exists`; `word_in_block` (the book id as
     a whole word between an anchor line and the block's end — never a line number, lines move); `word_in_file`;
     `inventory` (a unit of the book in the frozen **or** the added file); `matrix_row` (a per-book row of the
     licence matrix); `code_in_block` (for the lists keyed by book code).
   - The id → book-code map: `EXPECTED_PER_BOOK` and the gap tables key on a code, and the code map lives in a
     `hub` file (`race_catalog.rs:146`). The checker **reads** it; it does not copy it. If a book has no code there,
     that is itself the printed fault for the code-keyed places.
   - Candidate rows (the two scouts' lists; the builder confirms each anchor at its own base SHA and classes it by
     §1.1): the one table; `data/sheet_rules/<book>/`; `data/corpus/<book>/` and its `LICENSE.json`;
     `data/stubs/<book>.json` with the stub list of `tests/source_audits/stub_registry_matches_stub_manifests.rs`;
     the inventory; `data/supersession-register.json`; the licence matrix per-book row; `RuleSetId`
     (`src/rules_core/rules_catalog/mod.rs:200`) and `schemas/rules/rules_tables.schema.json`;
     `race_resolver.rs` `RACE_CORPUS_BOOKS` and the hand copy in
     `tests/corpus_catalogs/duergar_invisibility_sla_reaches_a_player_via_monster_codex.rs` [race];
     `gen_equipment_gap_tables.rs` `BOOK_INPUTS`, `cache_gen/equipment_gap.rs`, `EXPECTED_PER_BOOK` [equipment];
     `gen_feat_gap_tables.rs` `BOOK_INPUTS`, `rules_catalog/feat_gap_tables.rs`, `feats_all.rs`, the book-name map
     of `feat_catalog.rs` [feat]; `ingest_spells.rs` `BOOKS`, `spell_lane_dump.rs` `book_specs` [spell];
     `gen_book_cache.rs`; `corpus_full.rs` `BOOKS`; `race_catalog.rs` `book_code`;
     `v06_content_state_dump.rs`; `rules_data_package.rs` (the `"<book>/…"` arms, not `:774`);
     `cache_gen/hand_authored_equipment.rs` `BOOKS`, `repair_equipment_copy_citations.rs` and
     `repair_lst_provenance.rs` `BOOKS` (found in this read, not in either scout; class them).
     Counts: `closure.rs` `== 38`, the three feat totals, `EXPECTED_PER_BOOK`'s numbers.
   - CLI: `book_onboarding_check.py <book> [<book> …]`. Per book, one line per fault:
     `<book>\t<place id>\t<path>\t<why>`. Exit 0 no fault; exit 1 any fault; exit 2 usage, a book with no folder in
     the oracle, or no oracle when a kind-conditional place has to be decided (it never guesses a kind). When a
     book has faults, the `count` rows are printed once after them, marked `count`, and do not change the exit code.
     The book's oracle folder: the one table first, else `census_independent.discover_book_dirs` by last segment
     (two folders with one id → exit 2 naming both).
   - Roots (`--repo`, `--corpus`) are injectable for the test, as `FileFinder` and `book_census` do it.
3. `scripts/tests/test_book_onboarding_check.py` (new), hermetic: a fake repo and a fake oracle in a temp dir.
   Asserts: a book in none of the places exits 1 and prints **every** applicable place id (compare with the place
   table, not with a literal count); a book in every place exits 0 and prints nothing; a book with no races is not
   faulted on a race place and is faulted when it has races; a `count` row never makes exit 1; an unknown book
   exits 2; an anchor that is not found in a file is a loud error (exit 2 naming the place), **not** "book missing"
   — a moved anchor must not look like a clean or a faulty book; and one test on the real tree: every `PLACES` path
   and anchor resolves at HEAD (so a renamed list breaks the checker's test, not the next onboarding).
4. Acceptance run on the real tree: one book of the oracle that we do not hold → exit 1 and its list; record the
   place count only. Then the report on the 38 held books (step 6).

### Step 5 — the licence rows (appended docs)

1. `docs/governance/license-matrix.md`: the addendum of §1.4 at the end of the file. One row, same columns as the
   per-book table, for the line. Evidence is measured over the line's folders at the pin, each figure with its
   command and denominator: folders with a `.pcc`; of those, with an `OGL.txt`; with an active `ISOGL:YES`; with a
   `COPYRIGHT:` block. Screening columns: none (nothing of the line is held). The words: not a 38th book; the
   figures "of 37" stand; a book of the line is **not** established by this row — its own per-book row, with its
   own section-15 reading, comes with the book. No book of the line is named; no other publisher gets a row.
2. `docs/governance/ogl-pi-blacklist.md`: one section in the §4 template's form
   (`### Per-book override: Player Companion line (added by …, <date>)`), placed after the last existing
   override and before `## 5.`. Content is only what is true today: no §2 field is reclassified for the line; no
   new field is known, because no record of the line has been converted — the card that converts the first book
   re-checks both bullets and amends this section; the line is setting material, so the term-list scan of §2.3a
   runs on every record and a hit stops the generator, as for the held setting books. No posture is claimed for
   any book of the line. No rule text, no term list additions.
3. After each: the card's 37-pin awk still prints 37; `git diff --stat` shows additions only in both files.

### Step 6 — close the card's own loop

1. `docs/testing/test-inventory.tsv`: rows for the two new Python tests (the edited
   `test_supersession_register_gate.py` keeps its row; update its purpose only if the new test changes what the
   file checks). Then `python3 scripts/test_inventory.py render` and `check`.
2. `cargo clippy --locked --tests` in **both** workspaces (the desktop crate depends on `codex-ingest`, line 49 of
   its `Cargo.toml`), one at a time, before the first commit.
3. The report: `python3 scripts/book_onboarding_check.py <all 38 ids>` → `$HAND/logs/held-38.tsv`. In the receipt:
   books with exit 0 of 38; faults by place id; and for **each** fault kind one sentence — a kind condition the
   checker got wrong (fix the checker, run again), or a real gap in a held book (name the place; expected at least:
   stubs present for 33 of 38, `LICENSE.json` missing in 7 corpus folders, `core_essentials` with no inventory unit
   and no `RuleSetId`, code-keyed tables for the books with a code). A real gap is reported, not repaired: repairing
   held data needs `data`.
4. The 57 files: run the card's command, and write `artifacts/epic_4/e4.10/named-files.tsv`:
   `file`, `class` (`registration` → place id | `count` | `mention`), one line each, all 57 read. The receipt
   gives the three totals summing to 57 and "the checker classes N of 57" with the awk that counts the TSV.
   Repeat the probe with one book that has spells and equipment and one race book; a registration either probe
   finds that is not in `PLACES` is added before the commit.
5. Guards and audits on added lines, after the local commit and before the first push:
   `package_name_guard.py --baseline scripts/package_name_guard_baseline.json` (exit 0), the identifier audit, the
   four-check audit, the name scan. None of the new names holds a package tag.
6. ONE verify, after the last change (each through the door, one cargo command per run, commit first):
   - the **after** run of `sheet_rule_convert -- --check`: exit 0 and the same `records= converted= refused=` line
     as before;
   - `cargo test --locked -p codex-ingest` (the changed crate: lib tests, its integration tests, its bins build);
   - `cargo test --locked` at the repo root for the root tests that read the package and the inventory
     (`sheet_rule_convert_gate`, the gap-table tests);
   - desktop: `cargo test --locked --no-run` in `apps/desktop/src-tauri` (the desktop calls no changed function —
     confirm with `git grep -n 'EXTRA_BOOK_DIRS\|read_inventory\|closure::' -- apps/desktop/src-tauri/src`; if it
     does, run those tests instead of `--no-run`);
   - Python: `python3 -m unittest scripts/tests/test_book_onboarding_check.py`,
     `scripts/tests/test_book_inventory_producer.py`, `scripts/tests/test_supersession_register_gate.py`,
     `scripts/tests/test_book_census.py`, and the tests of `class_spell_census.py` and
     `derive_spell_range_fixtures.py` (both import the gate module);
   - `python3 scripts/supersession_register_gate.py` (the `supersession-gate` stage's command, exit 0) and
     `python3 scripts/book_census.py --check` (`our_folders=38`);
   - `python3 scripts/book_inventory_producer.py --check --out docs/work-inventory.pathfinder-1e-added.json`.
   Quote each `N passed` / `OK` line; a filter that matches 0 tests is a fail.

## 3. Twin surfaces

**No rules number moves in this card.** So the claim to prove on the player's twins (sheet, printed sheet,
comparison) is *nothing moved*, and one instrument covers all three, because all three render
`data/sheet_rules/`: `sheet_rule_convert --check` compares a fresh conversion with the package on disk; exit 0
with the same `records/converted/refused` line before and after means the same bytes. The comparison lists
(`diff`) are not touched and no fold is needed for them.

The twins of **the table itself** — every place that must agree on which books exist:

| Twin | After this card | Proof |
|---|---|---|
| Rust closure (`load_for`) | reads the table | step 1 tests; `--check` after |
| Python `FileFinder.BOOK_DIRS` → supersession gate, `book_census.py`, `class_spell_census.py` | reads the table | fingerprint before = after; step 6 Python runs |
| `data/sheet_rules/` folders (38) | unchanged | `--check` |
| Frozen inventory `additional_book_dirs` (13 absolute paths) and its 6 readers | **not** joined; frozen | named in "does not cover" |
| `scripts/t2b_remeasure_other_bucket_probe.py` own copy | **not** joined | named in the receipt |
| `scripts/ground_truth_evidence_guard.py:63` | walks the tree; its comment names the removed const | comment only; not a list |
| The subset lists of §1.3 | unchanged; rows of the checker | step 4 real-tree anchor test |

The twins of **the population**: the frozen file and the added file feed `read_inventory` only. The other readers
of `docs/work-inventory.json` (the list in `docs/work-inventory.FROZEN.md`: ~60 scripts, root tests,
`class_feature_pool_catalog.rs`, `companion_chassis.rs`, `gen_cache_class_feature.rs`,
`formula_interpreter_corpus_wide.rs`) do **not** read the added file after this card.

## 4. Saved shapes

- **No saved-character shape changes**; no old-file load test is owed (`src/saved_character/**` is not read or
  written).
- **New repo file shape**: `docs/work-inventory.pathfinder-1e-added.json` —
  `schema_version`, `generated_by`, `oracle_sha`, `contract`, `books` (the added ids, with rows and dispositions),
  `totals`, `units` (the 8 read fields + `origin`, `visible`). At this card: `books: []`, `units: []`.
- **Unchanged**: `docs/work-inventory.json` (frozen; hash checked), `InventoryFile`/`InventoryUnit`,
  `data/sheet_rules/**`, `data/corpus/**`, `scripts/oracle_harness/*var*` (no `--write`).
- **Changed source of an in-memory shape**: `FileFinder.BOOK_DIRS` (same dict, read from Rust source).

## 5. Files

Spine (8): `PI/sheet_rule/closure.rs`, `PI/sheet_rule/mod.rs`, `PI/system_books.rs`,
`scripts/book_onboarding_check.py`*, `scripts/tests/test_book_onboarding_check.py`*,
`scripts/book_inventory_producer.py`*, `scripts/tests/test_book_inventory_producer.py`*,
`scripts/supersession_register_gate.py` (* new).

Added by this plan (the spine is an estimate; pass these to `files_you_own.py` too, and name any it does not
return as a fence exit in the receipt with a `retro.py incident`):
`docs/work-inventory.pathfinder-1e-added.json`*, `scripts/tests/test_supersession_register_gate.py`,
`docs/governance/license-matrix.md`, `docs/governance/ogl-pi-blacklist.md`, `docs/testing/test-inventory.tsv` and
its rendered `.md`, the package's `artifacts/epic_4/e4.10/**`.

Read, never written: `race_catalog.rs` and every other `hub` file, `scripts/verify.sh` (`gate`), `data/**`
(`data`), `docs/work-inventory.json`, `scripts/census_independent.py`, `scripts/book_census.py`.
Tokens: none. If a step turns out to need one of those files, commit what is done and return `declined` naming it.

## 6. Tests that prove each part

| Part | Test | RED line to quote |
|---|---|---|
| (a) table, Rust | `the_book_subtree_is_keyed_by_game_system` (rewritten) + the new oracle-present subtree test | compile error: no `BOOK_DIRS` in `system_books` |
| (a) table, Python | new test in `test_supersession_register_gate.py` | missing reader / unequal |
| (a) nothing moved | `sheet_rule_convert --check` before and after; `BOOK_DIRS` fingerprint before and after | — (must be equal) |
| (b) reader | 4 unit tests beside `read_inventory` | assertion on the appended unit / missing-file `Err` |
| (b) producer | `test_book_inventory_producer.py`; the 37-book agreement table | `ModuleNotFoundError` |
| (c) licence | the 37-pin awk; additions-only diff | — |
| (d) checker | `test_book_onboarding_check.py` (hermetic + real-tree anchors); the acceptance run (exit 1); the 38 report | `ModuleNotFoundError`; `ls` exit 2 |

## 7. What this plan's proof does not cover (carry into the receipt)

- The checker's list is a floor. It holds the registrations two scouts, this read and two probes found; a list no
  probe book touches is not in it. E4.11 is its first real test.
- The table equals the old read set **at this oracle pin** only. After a pin move the new subtree test fails
  loudly instead of the converter reading a new folder silently; that is a behaviour change, on purpose.
- The producer is proven only for the kinds in `KINDS_PROVEN`, against 37 books that were all made by the retired
  producer. A new book may use a file family or a row shape none of the 37 has; the producer then refuses, it
  does not guess — but "refuses" is the limit of the proof.
- No added book goes through the converter here. That `read_inventory` + an added unit yields a converted record
  is proven on a unit-test fixture, not on a real book. `.MOD` rows of a new book change **existing** records
  (the closure attaches them corpus-wide); that first shows in E4.11's `--check`.
- The other readers of the frozen inventory and the 6 readers of `additional_book_dirs` do not learn of an added
  book. Whether each must is E4.11's question once a book is in; the checker lists the inventory as one place.
- The licence row states what the line's files declare, by count. It clears no book.
- Nothing runs the checker on its own. Until E4.11 or STC-48 wires it, it is a tool, not a control.
- Not verified by me: that `--check` is green at this SHA; the rules of the retired producer (history not read);
  whether a guest's oracle fetch succeeds for the `--check` run (if the door reports the oracle absent, run it with
  `RUN_TESTS_GUESTS=` and say so).

## 8. Questions settled by default (log each once, as a lead default)

| Question | Default taken |
|---|---|
| Player Companion row | A: one line row in an end-of-file addendum; not a 38th book (card, D-14) |
| Table home | a Rust const in `system_books.rs`; Python reads the source (§1.2) — differs from the scout's TSV lean, because the card fixes the `BookRegistry` shape and a const slice cannot come from `include_str!` |
| Added-inventory file | committed with 0 units; absent is an error |
| Which lists merge | 2 (§1.3); the rest are checker rows |
| Checker in verify | no (no `gate`); receipt names E4.11 and STC-48 |
