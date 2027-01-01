# Rulings lane: darwins_world_2 run again (branch `system/darwins_world_2`; parked, not for merge)

Branch `system/darwins_world_2` (`git checkout -B system/darwins_world_2 origin/system/darwins_world_2`). Pinned oracle
PCGen `7f818006e3`. Tools: the files of `system/modern` after step T and the merge fix, commit `35c098e9b5`. No name
that PCGen flags is written here.

## Steps

- S1 done: `35c098e9b5`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py darwins_world_2 system/darwins_world_2 40 log.tsv`, 14 s: 2 books, 2 committed yellow, 0
  held, 0 red; 2 book commits (`git log --oneline 35c098e9b5..HEAD | grep -c "as data (parked"`).
- S3 done: `936d5a0f87`. S4 done. S5: this file.

## Totals

- Before (`git show 35c098e9b5^:docs/stc/system-lanes/darwins_world_2-status.md | grep '^Totals'`): `pcc 2; books 2
  (open 2); campaigns 0; homebrew 0; other game mode 0; folders on branch 0; done 0; held 2; check green 0; check
  yellow 0; check red 0; records 0`.
- After: `pcc 2; books 2 (open 2); campaigns 0; homebrew 0; other game mode 0; folders on branch 2; done 2; held 0;
  check green 0; check yellow 2; check red 0; records 1336`.
- Came in (scratch `summary.py`): 2; old reasons: many unmarked names 2 (one also needs a held book). Still held 0.
  Private repo rows 0. pi_review needed 0.
- Race rule (T4 b): the one RACE row with `CR:` and no `MONSTERCLASS:` is the survivors guide's human, now
  `race_generic/human.json`; the 54 rows with both are `monster_generic` in the terrors book (`ls
  data/corpus/darwins_world_2_dw2_*/race_generic`; scratch `racecount.py darwins_world_2` `1, 54, 0, 0`).

## Kinds not ingested, share of rows

KIT 856, ABILITYCATEGORY 101, WEAPONPROF 87, SIZE 85, COMPANIONMOD 12, STAT 6, SAVE 3, ARMORPROF 1; total 1151. Own
object rows 1636, of them a record holds as source or class line 1574: **96.2 %**.

## S4 checks (scratch `chk.py darwins_world_2`)

- `committed books 2; records 1336; files 1340; non-json files 0`; `silent rows 0; rows both in a record and in
  not_units 0; records outside *_mod with a .MOD source 0; records with two values 0`; `flagged names screened (sum
  over books) 2; records or book.json with a hit 0; records renamed or redacted 8`; `committed books with a hold
  reason 0; committed books R4 names 0`; `R4 by grep 0; private-repo.tsv rows 0; same set True`; `status rows 2;
  committed books whose row disagrees 0; rows folder yes with no folder 0`.
- First records of this system. Two ways (scratch `kinds2.py <id>`): `darwins_world_2_dw2_survivorsguide`: the tool
  class 26, class_feature 141, equipment 292, equipment_modifier 31, feat 112, language 7, race 1, race_trait 264,
  skill 3, template 47 (pcgen = held each), plus 320 `_mod` records (records 1244); own count by `.pcc` tag ABILITY
  513, CLASS 26, EQUIPMENT 292, EQUIPMOD 31, LANGUAGE 7, RACE 1, SKILL 3, TEMPLATE 47; records by source tag the same
  but ABILITY 517: the 4 more are `CATEGORY:Internal` rows that carry ability tokens, which the tool writes (its
  Internal rule) and my count left out (listed by a scratch `python3` over the records' source rows). Terrors book:
  ABILITY 14, EQUIPMENT 3, RACE 54, TEMPLATE 21 both ways (`differ: {}`).
- By eye (`eye.py <folder> 5`): 5 records of each kind folder of both books (about 85): names as written,
  descriptions from `DESC`, `.MOD` records carry the row's tokens, licence `OGL`: all match.

## What is not covered (AGENTS.md rule 7)

- As in `35e-rerun.md`. The two-way count left the tool's Internal rule out of my own rule; the 4 rows were named,
  not counted by a second rule.

## Todo

1. 1151 rows of kinds with no record shape; 320 `.MOD` rows of other books held as `_mod` records, not merged.

## Open questions

None.

RERUN darwins_world_2: DONE
