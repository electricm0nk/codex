# System lane receipt: fantasy_craft (parked branch `system/fantasy_craft`, not for merge)

Branch `system/fantasy_craft` from `origin/tranche-50` (new). Pinned oracle PCGen `7f818006e3`; `PCGEN_REPO_DIR`,
`PCGEN_CORPUS_ROOT` set, `book_lane_data` on PATH (no crate change here). `$SCRATCH` is outside the repo. No held or
protected name is written here.

## Steps

- S1 done: `93271b5936`, the tools of `system/5e` `bd07573d2c`, files only (`git diff --name-only
  origin/tranche-50...system/5e -- scripts crates docs/testing`: 17 files). The six unit files `144 passed`;
  `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows`.
- S2 done: `e789c9af7d`; test `test_system_lane.py::SmallSystemEntries` (its `fantasy_craft` row and the
  `pcc_mode` asserts; red first `KeyError: 'fantasy_craft'` and the game-mode assert). Six unit files `144 passed`;
  Pathfinder producer `--check` `OK ... books=23`.
- S3 done, no tool change. S4 done: the book is held. S5 done: `--todo` lists 0. S6 done: status `cd2bd286e0`.
  S7: this receipt.

## S2

- Game mode: `grep -rh '^GAMEMODE:' "$PCGEN_CORPUS_ROOT/fantasy_craft" | sort | uniq -c` `1 GAMEMODE:FantasyCraft`;
  the folder is `system/gameModes/Fantasy_Craft` (`ls "$PCGEN_REPO_DIR/system/gameModes"`). The tools used one name
  for both (the folder passed to `book_lane_data --game-mode`, and the name `in_game_mode`/`mode_hold` compare with
  the `.pcc`). **New key `pcc_mode`** (`system_lane.pcc_mode(s)`: `pcc_mode`, else `game_mode`): entry
  `{"game_mode": "Fantasy_Craft", "pcc_mode": "FantasyCraft", "srd": "3e/wizards_of_the_coast/srd"}`. Other systems
  have no `pcc_mode`: unchanged.
- One book (`fantasycraft_free_demo.pcc`, id `fantasy_craft_fantasycraft_free_demo`): no core.
- SRD: the 3e SRD: its first `COPYRIGHT:` line gives the OGL v1.0a of 2000 and the System Rules Document of 2000.

## S3: trial

`python3 scripts/system_lane_trial.py fantasy_craft --out $SCRATCH/trial_fantasy_craft --keep`: `totals: books 1;
green 0; yellow 0; red 1; pcgen 2337; held 2337; not written 0; todo 11; records 2337`, red for a hold only.
Silent rows (`python3 -I $SCRATCH/silent.py $SCRATCH/trial_fantasy_craft fantasy_craft_`): `books 1; rows 3200;
silent rows 0; not_ingested files whose count differs 0`. Rows of a read tag in a form the tools do not read (the
gaslight rule, `rows.not_units`): 3. `.pcc` rule lines 12.

Kinds not read (counted `files.not_ingested` rows, `python3 -c` over `book.json`): SIZE 222, KIT 189 (2 files),
WEAPONPROF 119, ABILITYCATEGORY 51, COMPANIONMOD 10, ARMORPROF 8, STAT 6, SAVE 3, SHIELDPROF 1; total 609. Fantasy
Craft's own shapes (its own classes and origins) are rows of read tags; every `.pcc` tag is one the tools know.

## S4, S5: holds and books

`awk -F' [|] ' '/^[|] fantasy_craft_/{print $1, $4, $12}' docs/stc/system-lanes/fantasy_craft-status.md`:
`fantasy_craft_fantasycraft_free_demo FantasyCraft ISLICENSED:YES in its .pcc; many unmarked names (601)`. Per
reason: **ISLICENSED:YES 1, many unmarked names 1**. The `.pcc`'s second `COPYRIGHT:` line claims its marks, names,
places and text for the publisher (read, not quoted). Committed 0, held 1, red 0. No hand list.

## S6

Status `python3 scripts/system_lane_status.py fantasy_craft`. **Totals line: `pcc 1; books 1 (open 1); campaigns 0;
homebrew 0; other game mode 0; folders on branch 0; done 0; held 1; check green 0; check yellow 0; check red 0;
records 0`.** `find data/corpus -maxdepth 1 -name 'fantasy_craft_*' | wc -l` 0: every S6 check is over 0 books and so
empty.

## What is not covered (AGENTS.md rule 7)

- Fantasy Craft is a d20 variant with its own core rules; the 3e SRD words are a thin vocabulary for it (601 counted).
- No record committed: the S6 checks prove nothing about record content.

## Todo

1. The book is held (`ISLICENSED:YES`, a claim on names in its `COPYRIGHT:` line); operator ruling needed.

## Open questions for the operator

1. A free demo whose `COPYRIGHT:` claims names, places and text: keep it held whatever the threshold?

SYSTEM LANE fantasy_craft: DONE
