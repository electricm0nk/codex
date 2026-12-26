# Rulings lane: deadlands run again (branch `system/deadlands-clean`, to become `system/deadlands`; parked, not for merge)

Branch `system/deadlands-clean` from BASE `50868e6006`, clean history (R5): no old receipt, status file or hand list
copied. Pinned oracle PCGen `7f818006e3`. Tools: the files of `system/modern` after step T and the merge fix
(`git diff --name-only BASE origin/system/modern -- scripts crates docs/testing`), commit `a3606f8b85`. No name that
PCGen flags is written here.

## Steps

- S1 done: `a3606f8b85`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py deadlands system/deadlands-clean 40 log.tsv` (appendix of `rerun.md`), 28 s: 5 books, 5
  committed yellow, 0 held, 0 red (`cut -f2 log.tsv | sort | uniq -c`); 5 commits (`git log --oneline BASE..HEAD |
  grep -c "as data (parked"`).
- S3 done: status and private-repo list (`python3 scripts/system_lane_status.py deadlands --branch
  system/deadlands-clean`). S4 done (below). S5: this file.

## Totals

- Before (`git show origin/system/deadlands:docs/stc/system-lanes/deadlands-status.md | grep '^Totals'`): `pcc 5;
  books 5 (open 5); campaigns 0; homebrew 0; other game mode 0; folders on branch 0; done 0; held 5; check green 0;
  check yellow 0; check red 0; records 0`.
- After: `pcc 5; books 5 (open 5); campaigns 0; homebrew 0; other game mode 0; folders on branch 5; done 5; held 0;
  check green 0; check yellow 5; check red 0; records 1713`.
- Came in: 5, all held before by `many unmarked names` alone (scratch `summary.py`; the old held column,
  `awk -F' [|] ' '/^[|] deadlands_/{print $1, $12}'` on the old status file). Still held 0. Private repo rows 0
  (`deadlands-private-repo.tsv`). pi_review needed 0.

## Kinds not ingested, share of rows

Rows of tags with no record shape (`files.not_ingested`, 5 books): KIT 1509, SIZE 85, ABILITYCATEGORY 59, WEAPONPROF 57,
DATACONTROL 23, ALIGNMENT 11, BIOSET 10, ARMORPROF 7, STAT 6, SAVE 3, SHIELDPROF 2; total 1772. Own object rows
(`rows.source_rows` summed) 2609, of them a record holds as source or class line 2056: **78.8 %**.

## S4 checks

- Scratch `chk.py deadlands`: `committed books 5; records 1713; files 1723; non-json files 0`; `silent rows 0; rows
  both in a record and in not_units 0; records outside *_mod with a .MOD source 0; records with two values 0`;
  `flagged names screened (sum over books) 0; records or book.json with a hit 0; records renamed or redacted 0`
  (no row of deadlands or a need is flagged `NAMEISPI:YES`); `committed books with a hold reason 0; committed books
  R4 names 0`; `R4 by grep 0; private-repo.tsv rows 0; same set True`; `status rows 5; committed books whose row
  disagrees 0; rows folder yes with no folder 0`.
- First records of this system, first book `deadlands_d20`, two ways (scratch `kinds2.py deadlands_d20`, appendix):
  the tool (`book.json` kinds, pcgen = held for every kind): class 33, class_feature 164, equipment 188,
  equipment_modifier 16, feat 87, language 39, monster 17, monster_ability 1, race 1, skill 165, spell 556, template
  29; record files 1296. Own count over the source rows by `.pcc` tag: ABILITY 252, CLASS 33, EQUIPMENT 188, EQUIPMOD
  16, LANGUAGE 39, RACE 18, SKILL 165, SPELL 556, TEMPLATE 29 (sum 1296); records by the tag of their source file:
  the same 9 numbers (`differ: {}`); ABILITY 252 = class_feature 164 + feat 87 + monster_ability 1, RACE 18 =
  monster 17 + race 1.
- By eye (`eye.py data/corpus/deadlands_d20 5`): 5 records of each of the 12 kind folders (60) against their source
  rows: names as written, descriptions from `DESC` (or the merged `DESC` of a `.MOD` where the row writes `See
  Text`), licence `OGL`: all match.

## What is not covered (AGENTS.md rule 7)

- No row of deadlands is flagged, so the flagged-name check had nothing to look for; setting names are kept (R1).
- The two-way count is for the first book only; the eye check reads 60 records of 1296 in that book.

## Todo

1. 1772 rows of kinds with no record shape.
2. S6 (delete and push of `system/deadlands`): result in `rerun-progress.md` on `system/modern`.

## Open questions

None.

RERUN deadlands: DONE
