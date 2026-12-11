---
title: STC-48 — content unit inventory
artifact_type: content-unit-inventory
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — content unit inventory

**Unit:** one PCGen record of one kind in one book. **Kinds:** equipment, feat, spell, class, race, class feature.
**Status of every figure below: estimated.** Source: `docs/stc/stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv`, on the old census (files, not records). E0.2 replaces this table with measured figures and writes the command beside each.

Command for the book list and the size order (denominator: the 121 Paizo book folders with no data of ours):
`awk -F'\t' '$1=="paizo"&&$4=="none"{print $7+$8+$9+$10+$11+$12"\t"$3}' docs/stc/stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv | sort -k1,1nr -k2,2 | head -10`

| Card | Book (folder) | Size (sum of kinds, estimated) | Held now | Done means |
|---|---|---|---|---|
| E1.1 | adventurers_armory | 297 | 0 | held + excluded = PCGen count, per kind |
| E1.2 | technology_guide | 286 | 0 | same |
| E1.3 | monster_hunters_handbook | 250 | 0 | same |
| E1.4 | animal_archive | 292 | 0 | same |
| E1.5 | martial_arts_handbook | 294 | 0 | same |
| E1.6 | advanced_class_origins | 292 | 0 | same |
| E1.7 | occult_origins | 249 | 0 | same |
| E1.8 | haunted_heroes_handbook | 243 | 0 | same |
| E1.9 | heroes_of_golarion | 274 | 0 | same |
| E1.10 | blood_of_the_beast | 587 | 0 | same |

"Held now = 0" is by the census column 4 (`none`) for each book (`awk -F'\t' '$1=="paizo"&&$4=="none"' ... | grep -c <id>`).

The order of the cards is `decisions.md` D-7, not the size order above. The "Done means" figures per kind are filled in by E0.2 and are checked by E5.1.

## E6 units (the sheet form)

**Unit:** one checker rule with its refusal test. **Count: 8, by design, not measured** (`epic-breakdown.md` E6.3, rules 1–8).
Done means 8 of 8 rules have a test that went red for the intended reason and is green. A second unit, the form fields of the
real Pack A form, has **no figure yet**: E6.1 counts them (denominator: all fields of the form, 4 pages) and writes the count
here with its command. That count is a fact about the pack, not a Done figure of this package.
