# System lane receipt: darwins_world_2 (parked branch `system/darwins_world_2`, not for merge)

Branch `system/darwins_world_2` from `origin/tranche-50` (`git checkout -b system/darwins_world_2 origin/tranche-50`;
no such branch before). Pinned oracle PCGen `7f818006e3`; `PCGEN_REPO_DIR`, `PCGEN_CORPUS_ROOT` set, `book_lane_data`
on PATH (built once in job 2 S2 of deadlands; no crate change here). `$SCRATCH` is outside the repo. No held or
protected name is written here.

## Steps

- S1 done: `6dbec64e1b`, the tools of `system/deadlands` `aa69e0a261`, files only (`git diff --name-only
  origin/tranche-50...system/deadlands -- scripts crates docs/testing`: 17 files). Tests: the six unit files
  (`test_system_lane.py`, `test_system_records.py`, `test_book_lane.py`, `test_system_lane_trial.py`,
  `test_book_inventory_producer.py`, `test_system_lane_no_protected_names.py`) `137 passed`;
  `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows`.
- S2 done: `6d4e271213`; test `test_system_lane.py::SmallSystemEntries` (its `darwins_world_2` row; red first
  `KeyError: 'darwins_world_2'`). Six unit files `137 passed`; Pathfinder producer `--check` `OK ... books=23`.
- S3 done, no tool change. S4 done: both books held. S5 done: `--todo` lists 0 books. S6 done: status `7a0be61112`.
- S7: this receipt.

## S2

- Game mode: `grep -rh '^GAMEMODE:' "$PCGEN_CORPUS_ROOT/darwins_world_2" | sort | uniq -c` `2 GAMEMODE:Darwins_World_2`;
  folder `system/gameModes/Darwins_World_2` exists.
- Core: the survivors guide (`dw2_survivorsguide.pcc`, id `darwins_world_2_dw2_survivorsguide`); the terrors book
  says `PRECAMPAIGN:1,<the survivors guide's campaign name>`.
- SRD: the MSRD (`modern/wizards_of_the_coast/msrd`): both `.pcc` list the Modern System Reference Document in their
  `COPYRIGHT:` (Section 15) lines (`grep -h '^COPYRIGHT:' $(find "$PCGEN_CORPUS_ROOT/darwins_world_2" -name '*.pcc')`).
- Entry `{"game_mode": "Darwins_World_2", "core": "darwins_world_2/rpg_objects/darwins_world_2/survivors_guide",
  "srd": "modern/wizards_of_the_coast/msrd"}`; id prefix `darwins_world_2_` (2 unique ids).

## S3: trial

`python3 scripts/system_lane_trial.py darwins_world_2 --out $SCRATCH/trial_dw2 --keep`: `totals: books 2; green 0;
yellow 0; red 2; pcgen 1016; held 1016; not written 0; todo 15; records 1336` (records over pcgen: 320 `.MOD` rows of
MSRD records written as `<kind>_mod/` records in the survivors guide, `book.json` `rows.mod_rows_as_records`).
Silent rows (`python3 -I $SCRATCH/silent.py $SCRATCH/trial_dw2 darwins_world_2_`): `books 2; rows 2787; silent rows
0; not_ingested files whose count differs 0`.

Kinds not read (counted `files.not_ingested` rows, `python3 -c` over the two `book.json`): KIT 856 (5 files),
ABILITYCATEGORY 101, WEAPONPROF 87 (2 files), SIZE 85, COMPANIONMOD 12, STAT 6, SAVE 3, ARMORPROF 1; total 1151.
`.pcc` rule lines: 12 in the survivors guide (`rows.pcc_rule_lines`; `ALLOWDUPES`, `COMPANIONLIST`, `FORWARDREF`,
`HIDETYPE` by the tag list `grep -vhE '^\s*#|^\s*$' <the two .pcc> | grep -oE '^[A-Z!]+:' | sort | uniq -c`). Every
`.pcc` tag is one the tools know.

## S4, S5: holds and books

Held per reason (`awk -F' [|] ' '/^[|] darwins_world_2_/{print $12}' docs/stc/system-lanes/darwins_world_2-status.md
| sed 's/ |$//; s/ ([^)]*)//g; s/ darwins_world_2_[a-z0-9_]*//g' | tr ';' '\n' | sed 's/^ *//' | sort | uniq -c`):
**many unmarked names 2** (survivors guide 367, terrors 54), **needs held book 1** (terrors needs the survivors
guide). Committed 0, held 2, red 0. No hand list.

## S6

Status `python3 scripts/system_lane_status.py darwins_world_2`. **Totals line: `pcc 2; books 2 (open 2); campaigns 0;
homebrew 0; other game mode 0; folders on branch 0; done 0; held 2; check green 0; check yellow 0; check red 0;
records 0`.** `find data/corpus -maxdepth 1 -name 'darwins_world_2_*' | wc -l` 0: every S6 check is over 0 books
(silent rows 0, `.MOD` outside `_mod` 0, two values 0, name and term hits 0, committed held 0, folders agree,
non-JSON files 0). These checks are empty.

## What is not covered (AGENTS.md rule 7)

- The name screen counts against MSRD words; ordinary English capitalised words count too (upper bound).
- Race kinds: in the trial 1 race row with `CR:` and no `MONSTERCLASS:` sits in `monster_generic`
  (`races_any.py darwins_world_2_` over the trial: 54 MONSTERCLASS+CR, 1 CR only), the modern shape of M2; the
  entry has no `race_rule` (todo 2). No record is committed, so nothing is wrong on the branch.
- No record committed: the S6 checks prove nothing about record content.

## Todo

1. Both books held (`many unmarked names`); operator ruling needed.
2. If a book is ever committed: give the entry `race_rule: monsterclass` (MSRD race shape) with a test.

## Open questions for the operator

1. Darwin's World is a setting with its own names; keep it held whatever the threshold?

SYSTEM LANE darwins_world_2: DONE
