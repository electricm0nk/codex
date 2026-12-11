---
title: STC-48 — technical design
artifact_type: technical-design
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — technical design

**Provenance, read this first.** The old playbook `docs/governance/book-ingestion-playbook.md` is **retired** (SD-36, 2026-09-15);
its tools `v06_work_inventory` and `reach_gate` are deleted. Its replacement is STC-47 card E4.10 (commit `7da9ca6a6a`,
2026-12-07) and the text of card E4.11, which sit **only on `tranche-47`** and are **not yet used on a real book**. The facts
below were read from `tranche-47` at `94396f2d42` on 2026-12-09 by a read-only search and then spot-checked by the lead
(existence of the files and of the commit; E4.11 `todo`). Nothing here was run. **E0.1 re-reads every item against the merged
tools; a difference is a `correction` and a card that changes this file.** Paths are repo-relative.

## 1. The book path (what one book card does)

| Step | Command or file | Kind of step |
|---|---|---|
| a. Oracle | `scripts/fetch-pcgen-oracle.sh`, so `PCGEN_CORPUS_ROOT` and `PCGEN_REPO_DIR` are set; the pin is `scripts/pcgen-oracle-pin.env` | mechanical |
| b. Book table | add `<id>` to `BOOK_DIRS` in `crates/codex-ingest/src/pcgen_import/system_books.rs`, sorted, one quoted path per line | mechanical, by hand |
| c. Added inventory | `python3 scripts/book_inventory_producer.py --out docs/work-inventory.pathfinder-1e-added.json --book <id>`; `--check --out <file>` exits 1 on a difference. It refuses a frozen book, an unproven kind, or an unclassified `.lst` | mechanical |
| d. Registrations | `python3 scripts/book_onboarding_check.py <id>` prints one line per registration the book is missing from and exits 1 (0 clean, 2 cannot answer); fix each by hand | **judgment**; the list is a floor |
| e. Data | the per-kind generators of §3, then the enrichers | mechanical, plus judgment items below |
| f. License | `data/corpus/<id>/LICENSE.json` (`docs/governance/ogl-pi-blacklist.md §5`); a row in `docs/governance/license-matrix.md` | by hand |
| g. Counts and gates | move the pinned counts (§4), then the gates (§5) | judgment, then mechanical |

**Judgment items, from the E4.10 receipt and E4.11 scout.** Equipment with an armour bonus needs
`data/corpus/<id>/_settled/equipment.json`, or the import is green with a wrong AC. `book_routing` in
`apps/../cache_gen/equipment_gap.rs` needs an arm (E0.1 finds the real path). A third-party copyright line means leaving the
record out. A `data/stubs/<id>.json` is an operator ruling, never the agent's. A new `RuleSetId` breaks every exhaustive
`match`: E4.11's card says "about 20 registration files move, listed from a red build."

**The checker is a floor.** Its own docstring says so. The E4.10 receipt says only the first three fault bullets were checked file
by file, and the checker reported 63 faults over 25 of the held books, mostly old names read literally. A book can pass the
checker and still leave a red build; the build is the truth.

## 2. Files per book

**Per-book (no conflict with other books):** `data/corpus/<id>/` and its `LICENSE.json`; `data/sheet_rules/<id>/`;
`data/class_feature_grants/<id>/`; `src/rules_core/rules_catalog/<id>/` and `pub mod <id>;` in `.../rules_catalog/mod.rs`; the
book's rows in `data/rules_tables/*_GAP_ROWS.json`; a row in `docs/governance/license-matrix.md`.

**Registrations by kind (the checker's `PLACES`):** all books: the book table, the sheet-rule package, the corpus folder and
`LICENSE.json`, an added-inventory unit, the matrix row, the catalog module. Race: `RACE_CORPUS_BOOKS` in
`src/rules_core/race_resolver.rs`; `BOOK_SOURCES` in `ingest_race_traits.rs`. Equipment: `BOOK_INPUTS` in
`gen_equipment_gap_tables.rs`; an arm in `equipment_gap.rs`; an arm in `apps/desktop/src-tauri/src/equipment_catalog.rs`. Feat:
`BOOK_INPUTS` in `gen_feat_gap_tables.rs`. Spell: `BOOKS` in `ingest_spells.rs`; `book_specs()` in `spell_lane_dump.rs`; an arm
in `apps/desktop/src-tauri/src/spell_catalog.rs`; a `<book>::spell_list::SPELL_LIST` line in `src/rules_core/spell_resolver.rs`.
Class: `CLASS_FAMILY_BOOKS` in `src/rules_core/pilot_compute/generic_class_chassis.rs`.

**Shared with ordinary product work (conflict risk):** the book table; the `RuleSetId` enum; `closure.rs`; the count-pinning
tests (§4); `apps/desktop/src-tauri/src/character_hub.rs` (a feat count near line 18136 in E4.11's card); the matrix and
blacklist docs; `docs/testing/test-inventory.tsv` and `.md`; and `data/sheet_rules/_*` (`_vars`, `_report.json`, `_defects`,
`_refused.json`, `_tokens.json`), which the converter rewrites. Every E1 card rebases onto `tranche-48` before it starts
(`workflow-instruction.md §5`) and re-runs the count sweep after any rebase that brings in a change to one of these.

## 3. Generators, in order

Per the E4.11 scout: `sheet_rule_convert` (`--dump <dir>` to scratch, copy only the book's files; never `--write`), then
`gen_settled_corpus`, `gen_cache_equipment_gap`, `gen_equipment_gap_tables`, `gen_feat_gap_tables`, `ingest_spells`,
`gen_cache_class_feature` with the class-feature grants, and for races `ingest_races` and `ingest_race_traits`; then
`cargo run --locked -p codex --bin rules_tables_package -- --write` and `-- --check`. The enrichers (`enrich_*_raw_tokens`,
including `enrich_equipment_raw_tokens` over the whole corpus after any equipment write) are mandatory post-steps
(`docs/architecture/corpus-ingest.md`, "Pitfalls"). Per-book Product Identity redaction happens inside the generators and the
enrichers; no file is edited by hand for it. The scout was written before E4.10: its place list and line numbers are stale and
the receipt says to trust the checker.

## 4. Count pins

The pins that move and never count as faults: `assert_eq!(table.len(), N)` in `closure.rs`; the gap total in `feat_catalog.rs`;
the total in `feats_all.rs`; the total in `apg_acg_feat_catalog.rs`; `EXPECTED_PER_BOOK` in
`tests/corpus_catalogs/equipment_gap_tables.rs`. E4.11 adds the `character_hub.rs` feat count, `equipment_gap_tables.rs`,
`rules_data_package.rs` registry rows, `feat_gap_prereq_tokens.rs`, `src/bin/v06_content_state_dump.rs`, and
`src/rules_core/equipment_resolver.rs`. The rule (`AGENTS.md`, and the retired playbook DoD item 10, which still holds): before a
commit that adds or removes records, `grep` for the old and the new counts across `tests/`, `src/`, `apps/`. A count the
compiler does not protect is the failure.

## 5. What the gates prove (stages of `scripts/verify.sh`)

| Stage | Proves |
|---|---|
| `sheet-rules-check` | the sheet-rule package equals a fresh conversion of every inventory unit, with no source-format literals left |
| `corpus-sweep` | the shipped corpus agrees with the oracle (the stage that catches a wrong number) |
| `pi-sweep` | the Product Identity blacklist is clean over `rules_catalog` and `data/rules_tables` |
| `declared-pi-audit` | the oracle's own `NAMEISPI`/`DESCISPI` declarations agree with what shipped, and the `LICENSE.json` claims hold |
| `token-coverage` | the converter's refused and unconverted records sum |
| `corpus-bundle` | the packaged app's corpus bundle has 0 oracle residue (the app reads the bundle, not `data/corpus`) |
| `supersession-gate` | the supersession register agrees with the book table |
| `pcgen-residue-gate`, `corpus-trap-audit` | no oracle residue; the corpus trap counts |
| `pi-redaction-selftest` | **not** a book gate: a unit test of the dashboard's oracle reader (there is no stage called `pi-redaction`) |

The checker `book_onboarding_check.py` is **not** a stage; nothing runs it automatically. `--quick` adds `corpus-sweep` and
`sheet-rules-check` when `data/` differs from `origin/develop`, and still does not count as a pass.

## 6. Documents that are stale today (E5.4 fixes them)

`docs/architecture/corpus-ingest.md` section "How to onboard a book (historical process; PF1e ingestion is closed)" still says
ingestion is closed and points at the retired playbook; its book counts use another denominator than the new table.
`docs/architecture/rules-data-tables.md` "Adding a new book" is a partial recipe (steps 1–4) that does not mention the book
table, the inventory or the checker. `scripts/book-ingest-workflow.py` is an old dashboard driver and is **not** part of the
path. STC-47 may already have fixed some of this; E5.4 reads the merged files first.

## 7. The YouTrack model

`youtrack.md`. The one design choice worth stating: the board is a **sprint** with manual membership (the only mode that
worked on 2026-12-09), so a card made mid-run needs the add-to-sprint call of `youtrack.md §6` or it will not show.

## 8. The sheet form (E6)

**Provenance.** Read, not run, at `24d1af5c24` on 2026-12-11, from the handover of the STC-49 lead and then checked by
command by this lead. STC-47 changes print files before launch. **E6.1 and each E6 card re-read these against the merged
code; a difference is a `correction`.**

| Fact today | Command |
|---|---|
| A pack member is JSON, PNG, JPEG or the SHA list; anything else is `ReadError::NotData` | `grep -n NotData docs/packs/safety.md` |
| A pack file is at most 50 MB, one image 5 MB | `sed -n '/## The limits/,/## The rules/p' docs/packs/safety.md` |
| The printed sheet of a pack is a 12-column grid of 7 piece kinds; no PDF member, no page background, no free placement | `docs/packs/sheet-layout.md`, "The sheet pieces" |
| The rules are 1.0; a minor only adds, a limit change is a major | `grep -n RULES_VERSION crates/codex-pack/src/lib.rs`; `docs/packs/versions.md` |
| Pack print: `print_document` and `pack_print`, typeset by the shared print frame | `grep -n "fn print_document\|fn pack_print" apps/desktop/src-tauri/src/packs/character.rs` → lines 480, 592 |
| `lopdf = "0.42"` is a test-only dependency of the desktop crate | `grep -n lopdf apps/desktop/src-tauri/Cargo.toml` → line 59, under `[dev-dependencies]` (line 47) |
| The pack checks have their own stage | `bash scripts/verify.sh --list \| grep packs-full` |
| The real form: 4 pages, A4, `Form: AcroForm`, 58,079,950 bytes; **fields not counted** | `pdfinfo <file>`, `ls -l <file>` (the file is outside the repo); E6.1 counts |

**The shape E6 builds (`decisions.md` D-16, D-18).**

1. **Pack:** one optional PDF form member, and a field map: form field name → one engine row, one track, or one list of
   kinds. Rules 1.1. The grid layout stays as it is; a pack may have both (the form prints, the grid draws the sheet tab).
2. **Checker (`crates/codex-pack`):** the form is read as data. It is refused if it can do anything: script, link,
   embedded file, launch or open action. The map is checked against the form's own field names and the pack's rows.
3. **Print (`pack_print`):** form present → fill each mapped field from the engine row, save the file. Form absent → the
   path of today, untouched. The fill never computes a number.
4. **What the app repo holds:** the feature, a small form a script builds for tests and for the example pack. Nothing of
   the publisher's.

**Open design points the cards settle and record:** the fixed member path of the form (E6.2); what a too-long value does
(E6.4); whether the foot line prints on a form sheet (E6.4); what happens if the real form has no usable fields (E6.1).
