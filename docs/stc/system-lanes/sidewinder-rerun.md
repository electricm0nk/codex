# Rulings lane: sidewinder run again (branch `system/sidewinder`; parked, not for merge)

Branch `system/sidewinder` (`git checkout -B system/sidewinder origin/system/sidewinder`). Pinned oracle PCGen
`7f818006e3`. Tools: the files of `system/modern` after step T and the merge fix, commit `eb3575ce87`. No name that
PCGen flags is written here.

## Steps

- S1 done: `eb3575ce87`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py sidewinder system/sidewinder 40 log.tsv`, 12 s: 2 books, 2 committed yellow, 0 held, 0
  red; 2 book commits (`git log --oneline eb3575ce87..HEAD | grep -c "as data (parked"`).
- S3 done: `4eeef70bb0`. S4 done. S5: this file.

## Totals

- Before (`git show eb3575ce87^:docs/stc/system-lanes/sidewinder-status.md | grep '^Totals'`): `pcc 2; books 2 (open
  2); campaigns 0; homebrew 0; other game mode 0; folders on branch 0; done 0; held 2; check green 0; check yellow 0;
  check red 0; records 0`.
- After: `pcc 2; books 2 (open 2); campaigns 0; homebrew 0; other game mode 0; folders on branch 2; done 2; held 0;
  check green 0; check yellow 2; check red 0; records 919`.
- Came in (scratch `summary.py`): 2; old reasons: many unmarked names 2 (one also needs a held book). Still held 0.
  Private repo rows 0. pi_review needed 0.

## Kinds not ingested, share of rows

SIZE 85, WEAPONPROF 81, ABILITYCATEGORY 51, ARMORPROF 8, STAT 6, SAVE 3, SHIELDPROF 1; total 235. Own object rows 1201,
of them a record holds as source or class line 1173: **97.7 %**.

## S4 checks (scratch `chk.py sidewinder`)

- `committed books 2; records 919; files 923; non-json files 0`; `silent rows 0; rows both in a record and in
  not_units 0; records outside *_mod with a .MOD source 0; records with two values 0`; `flagged names screened (sum
  over books) 0; records or book.json with a hit 0; records renamed or redacted 0`; `committed books with a hold
  reason 0; committed books R4 names 0`; `R4 by grep 0; private-repo.tsv rows 0; same set True`; `status rows 2;
  committed books whose row disagrees 0; rows folder yes with no folder 0`.
- First records of this system. Two ways (scratch `kinds2.py <id>`): `sidewinder_recoiled` (the core book): the tool
  ability 23, class 19, equipment 394, equipment_modifier 9, feat 40, language 134, race 1, skill 6 (pcgen = held
  each; 275 more `_mod` records, 901 files); own count by `.pcc` tag ABILITY 63, CLASS 19, EQUIPMENT 394, EQUIPMOD 9,
  LANGUAGE 134, RACE 1, SKILL 6 (626); records by source tag the same (`differ: {}`). `sidewinder_fge_1_1`: CLASS 3,
  EQUIPMENT 8, ABILITY 7 both ways.
- By eye (`eye.py data/corpus/sidewinder_recoiled 5`): 5 records of each of the 12 kind folders: names as written,
  descriptions from `DESC`, `.MOD` records carry the row's tokens, licence `OGL` for every one (`awk` on the output:
  0 lines without `OGL`): all match.

## What is not covered (AGENTS.md rule 7)

- As in `35e-rerun.md`. No row is flagged, so the flagged-name check had nothing to look for.

## Todo

1. 235 rows of kinds with no record shape; 275 `.MOD` rows of other books held as `_mod` records.

## Open questions

None.

RERUN sidewinder: DONE
