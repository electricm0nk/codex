# System lane receipt: sidewinder (parked branch `system/sidewinder`, not for merge)

Branch `system/sidewinder` from `origin/tranche-50` (new). Pinned oracle PCGen `7f818006e3`; `PCGEN_REPO_DIR`,
`PCGEN_CORPUS_ROOT` set, `book_lane_data` on PATH (no crate change here). `$SCRATCH` is outside the repo. No held or
protected name is written here.

## Steps

- S1 done: `6b1215dd77`, the tools of `system/darwins_world_2` `f1cf640da9`, files only (`git diff --name-only
  origin/tranche-50...system/darwins_world_2 -- scripts crates docs/testing`: 17 files). The six unit files
  `137 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows`.
- S2 done: `65a642f887`; test `test_system_lane.py::SmallSystemEntries` (its `sidewinder` row; red first
  `KeyError: 'sidewinder'`). Six unit files `137 passed`; Pathfinder producer `--check` `OK ... books=23`.
- S3 done, no tool change. S4 done: both books held. S5 done: `--todo` lists 0. S6 done: status `acbf86a621`.
- S7: this receipt.

## S2

- Game mode: `grep -rh '^GAMEMODE:' "$PCGEN_CORPUS_ROOT/sidewinder" | sort | uniq -c` `2 GAMEMODE:Sidewinder`;
  folder `system/gameModes/Sidewinder` exists.
- Core: `sidewinder_recoiled` (`BOOKTYPE:Campaign Setting`); the magazine `fge-1-1.pcc` says
  `PRECAMPAIGN:1,<the recoiled book's campaign name>`.
- SRD: the MSRD: both `.pcc` list the SRD and the Modern System Reference Document in their `COPYRIGHT:` lines
  (`grep -h '^COPYRIGHT:' $(find "$PCGEN_CORPUS_ROOT/sidewinder" -name '*.pcc')`); the game is built on the d20
  Modern rules (its Section 15 also names a d20 Modern companion).
- Entry `{"game_mode": "Sidewinder", "core": "sidewinder/doghouse_rules/sidewinder_recoiled_rpg", "srd":
  "modern/wizards_of_the_coast/msrd"}`; id prefix `sidewinder_` (2 unique ids).

## S3: trial

`python3 scripts/system_lane_trial.py sidewinder --out $SCRATCH/trial_sw --keep`: `totals: books 2; green 0; yellow
0; red 2; pcgen 644; held 644; not written 0; todo 13; records 919` (275 `.MOD` rows of MSRD records as
`<kind>_mod/` records in `sidewinder_recoiled`). Silent rows (`python3 -I $SCRATCH/silent.py $SCRATCH/trial_sw
sidewinder_`): `books 2; rows 1436; silent rows 0; not_ingested files whose count differs 0`.

Kinds not read (counted `files.not_ingested` rows, `python3 -c` over the two `book.json`): SIZE 85, WEAPONPROF 81
(2 files), ABILITYCATEGORY 51, ARMORPROF 8, STAT 6, SAVE 3, SHIELDPROF 1; total 235. `.pcc` rule lines 4
(recoiled). Every `.pcc` tag is one the tools know.

## S4, S5: holds and books

Held per reason (`awk -F' [|] ' '/^[|] sidewinder_/{print $12}' docs/stc/system-lanes/sidewinder-status.md | sed
's/ |$//; s/ ([^)]*)//g; s/ sidewinder_[a-z0-9_]*//g; s/)$//' | tr ';' '\n' | sed 's/^ *//' | sort | uniq -c`):
**many unmarked names 2** (recoiled 304, magazine 14), **needs held book 1**. Committed 0, held 2, red 0. No hand
list.

## S6

Status `python3 scripts/system_lane_status.py sidewinder`. **Totals line: `pcc 2; books 2 (open 2); campaigns 0;
homebrew 0; other game mode 0; folders on branch 0; done 0; held 2; check green 0; check yellow 0; check red 0;
records 0`.** `find data/corpus -maxdepth 1 -name 'sidewinder_*' | wc -l` 0: every S6 check is over 0 books and so
empty.

## What is not covered (AGENTS.md rule 7)

- The name screen counts against MSRD words; ordinary capitalised English counts too (upper bound).
- Race kinds were not looked at (no book committed); a d20 Modern based book may need `race_rule` as modern (M2).
- No record committed: the S6 checks prove nothing about record content.

## Todo

1. Both books held (`many unmarked names`); operator ruling needed.

## Open questions for the operator

1. Keep the setting held whatever the threshold?

SYSTEM LANE sidewinder: DONE
