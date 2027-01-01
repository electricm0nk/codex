---
title: STC-50 — technical design
artifact_type: technical-design
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — technical design

## 1. Why STC-48's path cannot go wide

One STC-48 book changed 1683 files outside its own corpus folder (intake scout facts, `git show --name-only` over the
card's commits): 23 hand-edited registration lists, 17 files with pinned counts, 871 generated shared outputs, 756
book-own files under other roots, 16 other. Every existing generator and Python tool reads the one book table
(`BOOK_DIRS`, `crates/codex-ingest/src/pcgen_import/system_books.rs`); `book_inventory_producer.py` refuses a book not
in it (`grep -n 'not a row of the book table' scripts/book_inventory_producer.py`). The sheet-rule converter loads every
book as one tree and rewrites all of `data/sheet_rules`.

## 2. The split

| Output | Who makes it | When |
|---|---|---|
| `data/corpus/<id>/<kind>/*.json`, `_settled/`, `LICENSE.json`, `book.json` | the lane (B1 tool) | track A |
| registration lists (book table, `RuleSetId`, `pub mod`, chain lists, generator tables) | B2 generator from all `book.json` | each join |
| `data/sheet_rules/**` incl. `_*`; gap tables; settle; class-feature grants; `rules_tables` package | whole-tree generators, once | each join |
| pinned counts and aggregate files | B3 command | each join |

A lane's data can pass its own check and fail at the join, because the converter is whole-tree (a book's `.MOD` rows
change other books' files). That is why the join runs the converter once over the tree, and why a failing book is
dropped from the batch rather than fixed past the box (risk R-1).

## 3. `book.json` (B1 owns the schema)

`id`, `pcgen_path`, `kind` (player, setting, adventure path part), `license` (OGL and PI counts; the file
`LICENSE.json`), `kinds` (per kind: PCGen count, held count, excluded units with reasons), `needs` (book ids),
`todo` (entries: what, where, command). The same file for held books (B2). Nothing reads "is this a pack" (D-6).

## 4. Generators a lane may run (after B1)

`scripts/book_lane.py run|check|needs` and the shared binary `book_lane_data` (one-book modes of `ingest_spells`,
`ingest_race_traits`, `gen_cache_feat_gap`, `gen_cache_equipment_gap`, `gen_cache_class_feature --coordinates`,
`gen_settled_corpus`, and the enrichers for the book's records); the Python one-book runs of
`book_inventory_producer.py` and `book_census.py` with the book given in memory. Nothing else. Before B1 (P0 only): the
old generators with an uncommitted table row (D-8).

## 5. Order of the join

`docs/stc/stc-48-paizo-books-first-ten/technical-design.md §3` keeps the generator order; B2's `--write` comes first,
B3's `--write` last, then the stages of `workflow-instruction.md §6`.
