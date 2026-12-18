---
title: STC-48 — content unit inventory
artifact_type: content-unit-inventory
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — content unit inventory

**Unit:** one PCGen record of one kind in one book. **Kinds:** equipment, feat, spell, class, race, class feature.
**Status of every figure below: measured (E0.2, 2026-12-14), not estimated.** Source: `artifacts/epic_0/book-census.tsv`, written by
`python3 scripts/book_census.py --output docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv` (exit 0; `--check` with the same
`--output` exit 0; run after `eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`). One row of that TSV is one PCGen book folder; the
unit counts are PCGen records by `census_independent.count_objects` rules (`.MOD` and `.FORGET` rows are not units; `class` counts distinct `CLASS:` names).
What is still an estimate: "Done means" (held + excluded = PCGen count) is a target, not a count, until each book card holds its records; the per-kind
count is of PCGen units, and what a card holds after exclusions is only known when that card ends.

Command for the book list and the size order (denominator: the 119 Paizo book folders with no data of ours; ten rows shown by `head -10`):
`awk -F'\t' '$1=="paizo"&&$4=="none"{print $7+$8+$9+$10+$11+$12"\t"$3}' docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv | sort -k1,1nr -k2,2 | head -10`
The eleventh book is elemental_masters_handbook at 227 (`... | head -11 | tail -1`), so the ten stay (`decisions.md` D-3).

Per-row command: `awk -F'\t' -v b=<folder> '$1=="paizo"&&$3==b' <the TSV>`; columns 7-12 are the kinds above, 6 is `.MOD` rows, 13-18 are the held counts.
Held now = the sum of columns 13-18 = 0 for every book, and column 4 (`mapped`) is `none` for every book.

| Card | Book (folder) | Equip | Feat | Spell | Class | Race | Class feature | Total | `.MOD` rows | Held now |
|---|---|---|---|---|---|---|---|---|---|---|
| E1.1 | adventurers_armory | 293 | 4 | 0 | 0 | 0 | 0 | 297 | 65 | 0 |
| E1.2 | technology_guide | 239 | 12 | 16 | 1 | 0 | 42 | 310 | 32 | 0 |
| E1.3 | monster_hunters_handbook | 140 | 37 | 9 | 0 | 0 | 64 | 250 | 10 | 0 |
| E1.4 | animal_archive | 133 | 13 | 10 | 0 | 18 | 123 | 297 | 69 | 0 |
| E1.5 | martial_arts_handbook | 13 | 67 | 0 | 0 | 0 | 214 | 294 | 19 | 0 |
| E1.6 | advanced_class_origins | 37 | 15 | 10 | 0 | 0 | 230 | 292 | 85 | 0 |
| E1.7 | occult_origins | 1 | 13 | 18 | 0 | 0 | 217 | 249 | 31 | 0 |
| E1.8 | haunted_heroes_handbook | 13 | 21 | 9 | 0 | 0 | 200 | 243 | 22 | 0 |
| E1.9 | heroes_of_golarion | 8 | 21 | 0 | 0 | 0 | 245 | 274 | 150 | 0 |
| E1.10 | blood_of_the_beast | 0 | 26 | 15 | 0 | 0 | 546 | 587 | 833 | 0 |

Re-derived 2026-12-18 (CODEX-175): the census now counts a `.COPY=` row with no tab as a unit (a no-tab `.FORGET`/`.MOD` stays a directive). Three cells of the table moved: technology_guide Equip 215 -> 239 (Total 286 -> 310), animal_archive Race 13 -> 18 (Total 292 -> 297), blood_of_the_beast `.MOD` rows 832 -> 833; command: `awk -F'\t' -v b=<folder> '$1=="paizo"&&$3==b' artifacts/epic_0/book-census.tsv`. The "Held now" column and the size order are the E0.2 snapshot: the ten books are mapped now, so the `$4=="none"` command above no longer lists them.

The order of the cards is `decisions.md` D-7, not the size order above. The "Done means" figures per kind are the Total columns above and are checked by E5.1.

## E6 units (the sheet form)

**Unit:** one checker rule with its refusal test. **Count: 8, by design, not measured** (`epic-breakdown.md` E6.3, rules 1–8).
Done means 8 of 8 rules have a test that went red for the intended reason and is green. A second unit, the form fields of the
real Pack A form, has **no figure yet**: E6.1 counts them (denominator: all fields of the form, 4 pages) and writes the count
here with its command. That count is a fact about the pack, not a Done figure of this package.

## E7 units (the import rows moved from STC-47)

**Unit:** one row of the frozen STC-47 difference table (`build`, `value`, `pcgen`, `codex`, `mechanism`, `list`).
**Denominator:** the 436 rows of `$D0` (`awk 'FNR>1' $D0 | awk 'END{print NR}'` -> 436), with
`E=docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_7` and `D0=$E/stc47-table.tsv`
(= `git show 3dc9117b4c:docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv`). **Measured** by E0.3 on
2026-12-14 at `tranche-48` `21076091a8`: `awk -f $E/part.awk $D0`.

| Packet | Card | Rows at the start (`ROWS R<n>`) | Still listed at the start (`LEFT48 R<n>`) | Done means |
|---|---|---|---|---|
| R1 | E7.1 | 39 | 39 | `LEFT48 R1` = 0 |
| R2 | E7.2 | 140 | 140 | `LEFT48 R2` = 0 |
| R3 | E7.3 | 84 | 84 | `LEFT48 R3` = 0 |
| R4 | E7.4 | 35 | 35 | `LEFT48 R4` = 0 |
| R5 | E7.5 | 16 | 16 | `LEFT48 R5` = 0 |
| R6 | E7.6 | 14 | 14 | `LEFT48 R6` = 0 |
| R7 | E7.7 | 108 | 108 | `LEFT48 R7` = 0 |
| total | | 436 | 436 | no `UNASSIGNED` row |

The difference lists hold the same 436 rows (`awk 'FNR>1' tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'`
-> 436; `cat tests/fixtures/pcg_characters/difference-count.txt` -> 436). The other E7 units are not rows: R8 has **61
names** (`awk -F'\t' 'NF==4 && $1!="feat"' docs/stc/stc-47-pcgen-import/artifacts/tail/d51-names.tsv | awk 'END{print NR}'`),
plus T-3, the 6 label-shadowed feat names and the 21 variant-feat names it takes in (`decisions.md` D-23; counts as stated
by STC-47 `artifacts/tail/merge-run-5.md` §4, not re-derived here); R9 has 4 findings, R10 8 items, R11 5 findings
(`epic-breakdown.md §5`).
