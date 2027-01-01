# Rulings lane: sagaborn_rpg run again (branch `system/sagaborn_rpg`; parked, not for merge)

Branch `system/sagaborn_rpg` (`git checkout -B system/sagaborn_rpg origin/system/sagaborn_rpg`). Pinned oracle PCGen
`7f818006e3`. Tools: the files of `system/modern` after step T and the merge fix, commit `75e76e10e9`. No name that
PCGen flags is written here.

## Steps

- S1 done: `75e76e10e9`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py sagaborn_rpg system/sagaborn_rpg 40 log.tsv`, 7 s: 1 book, committed yellow; 1 book
  commit (`git log --oneline 75e76e10e9..HEAD | grep -c "as data (parked"`). The run no longer refuses the 2 files
  that are not UTF-8 (T4 c).
- S3 done: `f7d9dbc207`. S4 done. S5: this file.

## Totals

- Before (`git show 75e76e10e9^:docs/stc/system-lanes/sagaborn_rpg-status.md | grep '^Totals'`): `pcc 1; books 1
  (open 1); campaigns 0; homebrew 0; other game mode 0; folders on branch 0; done 0; held 1; check green 0; check
  yellow 0; check red 0; records 0`.
- After: `pcc 1; books 1 (open 1); campaigns 0; homebrew 0; other game mode 0; folders on branch 1; done 1; held 0;
  check green 0; check yellow 1; check red 0; records 543`.
- Came in: 1 (`sagaborn_rpg_sagaborn`), held before by many unmarked names alone (and its run was refused for the 2
  files). Still held 0. Private repo rows 0. pi_review needed 0.
- Windows-1252: `book.json` `files.read_as_windows_1252` lists `srs_abilities.lst` and `srs_spells.lst` and its todo
  holds the line `2 own file(s) not UTF-8, read as Windows-1252 ...` (`python3 -c` over `book.json`). 3 records of
  those files hold a letter outside ASCII, each the fraction sign one half where the text reads it (scratch `python3`
  over the records' `data`); 0 records hold U+FFFD.

## Kinds not ingested, share of rows

SIZE 71, DATACONTROL 34, COMPANIONMOD 34, WEAPONPROF 32, ABILITYCATEGORY 21, ARMORPROF 12, ALIGNMENT 11, STAT 6, SAVE 3,
SHIELDPROF 3, KIT 0 (a KIT file with no row); total 227. Own object rows 699, of them a record holds as source or class
line 640: **91.6 %**.

## S4 checks (scratch `chk.py sagaborn_rpg`)

- `committed books 1; records 543; files 545; non-json files 0`; `silent rows 0; rows both in a record and in
  not_units 0; records outside *_mod with a .MOD source 0; records with two values 0`; `flagged names screened (sum
  over books) 5; records or book.json with a hit 0; records renamed or redacted 7`; `committed books with a hold
  reason 0; committed books R4 names 0`; `R4 by grep 0; private-repo.tsv rows 0; same set True`; `status rows 1;
  committed books whose row disagrees 0`.
- First records of this system. Two ways (scratch `kinds2.py sagaborn_rpg_sagaborn`): the tool ability 177, class
  10, equipment 96, equipment_modifier 10, language 9, race 10, skill 13, spell 216, template 2 (543; pcgen = held
  each); own count by `.pcc` tag ABILITY 168, CLASS 10, EQUIPMENT 96, EQUIPMOD 10, LANGUAGE 9, RACE 10, SKILL 13,
  SPELL 216, TEMPLATE 2 (534); records by source tag the same but ABILITY 177: the 9 more are `CATEGORY:Internal`
  rows the tool writes (scratch `python3` over the records' source rows: 9 Internal).
- By eye (`eye.py data/corpus/sagaborn_rpg_sagaborn 5`): 5 records of each of the 9 kind folders: names as written
  (a renamed record for a flagged row carries the Codex name), descriptions from `DESC`, licence `OGL` but 3 redacted
  records of flagged rows: all match.

## What is not covered (AGENTS.md rule 7)

- As in `35e-rerun.md`. Windows-1252 is a guess from the bytes of the 2 files (the bytes read as letters that fit
  the text); a byte that Windows-1252 leaves undefined would be U+FFFD (none here).

## Todo

1. 227 rows of kinds with no record shape; check the 2 Windows-1252 files upstream (they could be saved as UTF-8).

## Open questions

None.

RERUN sagaborn_rpg: DONE
