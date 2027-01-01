# System lane receipt: spycraft (parked branch `system/spycraft`, not for merge)

Branch `system/spycraft` from `origin/tranche-50` (new). Pinned oracle PCGen `7f818006e3`; `PCGEN_REPO_DIR`,
`PCGEN_CORPUS_ROOT` set, `book_lane_data` on PATH (no crate change here). `$SCRATCH` is outside the repo. No held or
protected name is written here.

## Steps

- S1 done: `0b1f5e967d`, the tools of `system/sidewinder` `26ae9d20b7`, files only (`git diff --name-only
  origin/tranche-50...system/sidewinder -- scripts crates docs/testing`: 17 files). The six unit files `137 passed`;
  `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows`.
- S2 done: `cc0d10e253`; test `test_system_lane.py::SmallSystemEntries` (its `spycraft` row; red first `KeyError:
  'spycraft'`). Six unit files `137 passed`; Pathfinder producer `--check` `OK ... books=23`.
- S3 done; one tool fix found in the trial: `68413fdc56` (below), test `test_system_lane.py::MarkedRulesWordsReason`
  (red first: `'marked rules word(s): 3' not found in 'pi_review needed (...'`). Six unit files `138 passed`;
  Pathfinder producer `--check` `OK ... books=23`.
- S4 done: both books held. S5 done: `--todo` lists 0. S6 done: status `499d5b3b8e`. S7: this receipt.

## S2

- Game mode: `grep -rh '^GAMEMODE:' "$PCGEN_CORPUS_ROOT/spycraft" | sort | uniq -c` `2 GAMEMODE:Spycraft`; folder
  `system/gameModes/Spycraft` exists.
- Core: `spycraft.pcc` (`BOOKTYPE:Core Rules`, id `spycraft_book`); the setting book says
  `PRECAMPAIGN:1,<the core book's campaign name>`.
- SRD: the 3e SRD: both `.pcc` give `Open Game License v 1.0 Copyright 2000`, the setting book also the System
  Rules Document of 2000 (`grep -h '^COPYRIGHT:' $(find "$PCGEN_CORPUS_ROOT/spycraft" -name '*.pcc')`).
- Entry `{"game_mode": "Spycraft", "core": "spycraft/crafty_games/spycraft/spycraft", "srd":
  "3e/wizards_of_the_coast/srd"}`; id prefix `spycraft_` (2 unique ids).

## S3: trial and the tool fix

`python3 scripts/system_lane_trial.py spycraft --out $SCRATCH/trial_spycraft --keep` (before the fix): `totals:
books 2; green 0; yellow 0; red 2; pcgen 1640; held 1640; not written 0; todo 12; records 1640`. Silent rows
(`python3 -I $SCRATCH/silent.py $SCRATCH/trial_spycraft spycraft_`): `books 2; rows 2615; silent rows 0;
not_ingested files whose count differs 0`.

**Fix**: the trial's hold reason `pi_review needed (marked rules word(s) <up to six words> ...)` wrote words the book
marks `NAMEISPI:YES` (ordinary rules words, but marked names) into the reason, and the reason goes into the
committed status file. `book_lane.hold_rules` now writes `marked rules word(s): <n>`. The modern status file on
`system/modern` still lists such words for its 2 `pi_review` books (not run again here; todo 2).

Kinds not read (counted `files.not_ingested` rows, `python3 -c` over the two trial `book.json`): SIZE 96,
WEAPONPROF 62 (2 files), ABILITYCATEGORY 44 (2 files), STAT 6, SAVE 3; total 211. `.pcc` rule lines 2 (core).
Spycraft's own shapes (gadgets, agent classes) are rows of read tags. Every `.pcc` tag is one the tools know.

## S4, S5: holds and books

Per book (`awk -F' [|] ' '/^[|] spycraft_/{print $1, $12}' docs/stc/system-lanes/spycraft-status.md`):
- `spycraft_book`: pi_review needed (marked rules words: 3); many unmarked names (468).
- `spycraft_shadowforce_archer`: pi_review needed (14); many unmarked names (130); needs held book `spycraft_book`.
Per reason: **many unmarked names 2, pi_review needed 2, needs held book 1**. Committed 0, held 2, red 0. No hand list.

## S6

Status `python3 scripts/system_lane_status.py spycraft`. **Totals line: `pcc 2; books 2 (open 2); campaigns 0;
homebrew 0; other game mode 0; folders on branch 0; done 0; held 2; check green 0; check yellow 0; check red 0;
records 0`.** `find data/corpus -maxdepth 1 -name 'spycraft_*' | wc -l` 0: every S6 check is over 0 books and so
empty.

## What is not covered (AGENTS.md rule 7)

- The name screen counts against 3e SRD words; ordinary capitalised English counts too (upper bound).
- No record committed: the S6 checks prove nothing about record content.

## Todo

1. Both books held; operator ruling needed.
2. `system/modern` `modern-status.md` still lists marked rules words in the `held` column of 2 books (status made
   before this fix); a status run there with the fixed tool would drop them.

## Open questions for the operator

1. The setting book's Section 15 names a licensed franchise product; keep the book held whatever the threshold?

SYSTEM LANE spycraft: DONE
