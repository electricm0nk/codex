# System lane receipt: sagaborn_rpg (parked branch `system/sagaborn_rpg`, not for merge)

Branch `system/sagaborn_rpg` from `origin/tranche-50` (new). Pinned oracle PCGen `7f818006e3`; `PCGEN_REPO_DIR`,
`PCGEN_CORPUS_ROOT` set, `book_lane_data` on PATH (no crate change here). `$SCRATCH` is outside the repo. No held or
protected name is written here.

## Steps

- S1 done: `d5add2909e`, the tools of `system/gaslight` `157668e6ac`, files only (`git diff --name-only
  origin/tranche-50...system/gaslight -- scripts crates docs/testing`: 17 files). The six unit files `139 passed`;
  `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows`.
- S2 done: `c4cdc1c2ed`; test `test_system_lane.py::SmallSystemEntries` (its `sagaborn_rpg` row; red first
  `KeyError: 'sagaborn_rpg'`). Six unit files `139 passed`; Pathfinder producer `--check` `OK ... books=23`.
- S3 done, no tool change (decision below). S4 done: the book is held. S5 done: `--todo` lists 0. S6 done: status
  `7c9abe996b`. S7: this receipt.

## S2

- Game mode: `grep -rh '^GAMEMODE:' "$PCGEN_CORPUS_ROOT/sagaborn_rpg" | sort | uniq -c` `1 GAMEMODE:Sagaborn`; folder
  `system/gameModes/Sagaborn` exists (the system folder is `sagaborn_rpg`, the game mode `Sagaborn`).
- One book (`_sagaborn.pcc`, `BOOKTYPE:Core Rules`, id `sagaborn_rpg_sagaborn`): no other book, so no core.
- SRD: the 3e SRD: its `COPYRIGHT:` lines give `Open Game License v 1.0a Copyright 2000` and the System Reference
  Document `Copyright 2000` (`grep -h '^COPYRIGHT:' <the .pcc>`).
- Entry `{"game_mode": "Sagaborn", "srd": "3e/wizards_of_the_coast/srd"}`; id prefix `sagaborn_rpg_`.

## S3: trial

`python3 scripts/system_lane_trial.py sagaborn_rpg --out $SCRATCH/trial_sagaborn_rpg --keep`: `totals: books 1;
green 0; yellow 0; red 1; pcgen 0; held 0; not written 0; todo 0; records 0`, the book `refused: UNCLASSIFIED_FILES`
`srs_abilities.lst` and `srs_spells.lst`. No folder written, so `silent.py` has no `book.json` to read.

- **Cause**: the two files are not UTF-8 (`file` says ISO-8859; `python3` decode: `'utf-8' codec can't decode byte
  0xbd`); `book_inventory_producer.lines_of` returns None for a file that is not UTF-8 (the Rust tools' rule,
  `read_to_string`), and the run refuses the book naming the files. Lines with a byte over 127 (`python3` over the
  bytes): `srs_abilities.lst` 2, `srs_spells.lst` 1, all `0xbd`.
- **Rows held back**, my row rule (`awk -F'\t'`: first field not blank, not `#`, not `SOURCE...:`):
  `srs_abilities.lst` 226 rows, `srs_spells.lst` 216 rows: 442 rows of read kinds (ABILITY, SPELL) not ingested.
  The refusal names both files: not silent, but no `book.json` counts them.
- **Decision: not taught.** Reading the files would need a decode rule in the Python enumeration and in the Rust
  writer (`book_lane_data` reads with `read_to_string`), a shared change beyond the 20-minute box; and the book is
  held by the hold rules anyway (below), so no record would be committed. Todo 2.
- Other kinds not read: not counted (the run stops before `book.json`); by the `.pcc` tags the book lists
  ABILITYCATEGORY, ALIGNMENT, ARMORPROF, COMPANIONMOD, DATACONTROL, KIT, SAVE, SHIELDPROF, SIZE, STAT, WEAPONPROF
  files (`ls` of its folder: 22 `.lst`), each a counted todo line of `book.json` once the book runs.

## S4, S5: holds and books

`python3 -c` with `book_lane.hold_reason(<corpus>, <the .pcc>)`: `many unmarked names (123)`; status file
(`awk -F' [|] ' '/^[|] sagaborn_rpg_/{print $1, $8, $12}' docs/stc/system-lanes/sagaborn_rpg-status.md`):
`sagaborn_rpg_sagaborn none many unmarked names (123)`. Per reason: **many unmarked names 1** (and red at run
time: refused). Committed 0, held 1, red 0 in the status totals (a held book is not run). No hand list.

## S6

Status `python3 scripts/system_lane_status.py sagaborn_rpg`. **Totals line: `pcc 1; books 1 (open 1); campaigns 0;
homebrew 0; other game mode 0; folders on branch 0; done 0; held 1; check green 0; check yellow 0; check red 0;
records 0`.** `find data/corpus -maxdepth 1 -name 'sagaborn_rpg_*' | wc -l` 0: every S6 check is over 0 books and
so empty.

## What is not covered (AGENTS.md rule 7)

- The `many unmarked names` count reads the book's rows through `_object_rows`, which opens files with `errors=
  "replace"`: the two non-UTF-8 files are counted there, so the hold holds; the run itself never reads them.
- The kinds-not-read counts of this book are from the file list, not from a `book.json` (none was made).
- No record committed: the S6 checks prove nothing about record content.

## Todo

1. The book is held; operator ruling needed.
2. Non-UTF-8 files (`srs_abilities.lst`, `srs_spells.lst`, 442 rows): a decode rule (Latin-1 for the byte `0xbd`)
   in the enumeration and in `book_lane_data`, with a test, before the book can run.

## Open questions for the operator

1. Should the lane read Latin-1 PCGen files (decode rule shared with the Rust writer), or leave such files refused?

SYSTEM LANE sagaborn_rpg: DONE
