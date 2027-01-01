# Rulings lane: gaslight run again (branch `system/gaslight`; parked, not for merge)

Branch `system/gaslight` (`git checkout -B system/gaslight origin/system/gaslight`). Pinned oracle PCGen `7f818006e3`.
Tools: the files of `system/modern` after step T and the merge fix, commit `6e8d3b09ca`. No name that PCGen flags is
written here.

## Steps

- S1 done: `6e8d3b09ca`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py gaslight system/gaslight 40 log.tsv`, 12 s: 1 book, committed yellow; 1 book commit
  (`git log --oneline 6e8d3b09ca..HEAD | grep -c "as data (parked"`).
- S3 done: `f88cbd4831`. S4 done. S5: this file.

## Totals

- Before (`git show 6e8d3b09ca^:docs/stc/system-lanes/gaslight-status.md | grep '^Totals'`): `pcc 1; books 1 (open
  1); campaigns 0; homebrew 0; other game mode 0; folders on branch 0; done 0; held 1; check green 0; check yellow 0;
  check red 0; records 0`.
- After: `pcc 1; books 1 (open 1); campaigns 0; homebrew 0; other game mode 0; folders on branch 1; done 1; held 0;
  check green 0; check yellow 1; check red 0; records 1907`.
- Came in: 1 (`gaslight_players_guide_2nd`), held before by many unmarked names alone. Still held 0. Private repo
  rows 0. pi_review needed 0.
- Race rule (T4 b): of the 50 RACE rows (scratch `racecount.py gaslight`: CR and no MONSTERCLASS 6, both 30, neither
  14), the tool writes 8 `race_generic` and 42 `companion_generic` records (records by the `.pcc` tag of their
  source, `kinds2.py`: RACE 50; `ls data/corpus/gaslight_players_guide_2nd/race_generic | wc -l` 8); no
  `monster_generic` folder: the book's creature rows are companion rows by the tools' companion rule.

## Kinds not ingested, share of rows

ABILITYCATEGORY 96, SIZE 85, WEAPONPROF 62, COMPANIONMOD 23, DATACONTROL 20, KIT 9, STAT 6, ARMORPROF 4, SHIELDPROF 4,
SAVE 3; total 312. Own object rows 2768, of them a record holds as source or class line 2248: **81.2 %**.

## S4 checks (scratch `chk.py gaslight`)

- `committed books 1; records 1907; files 1909; non-json files 0`; `silent rows 0; rows both in a record and in
  not_units 0; records outside *_mod with a .MOD source 0; records with two values 0`; `flagged names screened (sum
  over books) 1; records or book.json with a hit 0; records renamed or redacted 2` (the one flagged row of the book,
  `grep -rn "NAMEISPI:YES" "$PCGEN_CORPUS_ROOT/gaslight" --include=*.lst | wc -l` 1: its own record and a domain
  record whose `SPELLLEVEL` token named it); `committed books with a hold reason 0; committed books R4 names 0`;
  `R4 by grep 0; private-repo.tsv rows 0; same set True`; `status rows 1; committed books whose row disagrees 0`.
- First records of this system. Two ways (scratch `kinds2.py gaslight_players_guide_2nd`): the tool ability 164,
  class 27, class_feature 333, companion 116, domain 10, equipment 152, equipment_modifier 31, feat 308, language 208,
  monster_ability 10, race 8, race_trait 114, skill 200, spell 200, template 26 (1907; pcgen = held each); own count
  by `.pcc` tag ABILITY 994, CLASS 27, DOMAIN 10, EQUIPMENT 152, EQUIPMOD 31, LANGUAGE 208, RACE 50, SKILL 200, SPELL
  200, TEMPLATE 26 (1898); records by source tag the same but ABILITY 1003: the 9 more are `CATEGORY:Internal` rows
  that carry ability tokens (8 `race_trait_generic`, 1 `class_feature_generic`; scratch `python3` over the records'
  source rows), which the tool writes and my count left out.
- By eye (`eye.py data/corpus/gaslight_players_guide_2nd 5`): 5 records of each of the 15 kind folders: names as
  written, descriptions from `DESC`, licence `OGL` but the redacted domain record above (`PI-REDACTED`, the flagged
  name in a token): all match.
- The 3 tag-headed rows of `gaslight-tool.md` (two `ABILITY:` `.MOD` rows, one `DEITY:` row) stay listed in
  `rows.not_units` as not ingested, with their todo line (that file's todo 2).

## What is not covered (AGENTS.md rule 7)

- As in `35e-rerun.md`. My two-way count leaves the Internal rule out; the 9 rows were named, not counted twice.

## Todo

1. 312 rows of kinds with no record shape; 3 tag-headed rows not ingested (does PCGen read `ABILITY:...MOD` rows?).

## Open questions

None new.

RERUN gaslight: DONE
