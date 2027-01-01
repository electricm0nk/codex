# Rulings lane: fantasy_craft run again (branch `system/fantasy_craft`; parked, not for merge)

Branch `system/fantasy_craft` (`git checkout -B system/fantasy_craft origin/system/fantasy_craft`). Pinned oracle PCGen
`7f818006e3`. Tools: the files of `system/modern` after step T and the merge fix, commit `ee156f0387`. No name that
PCGen flags is written here.

## Steps

- S1 done: `ee156f0387`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py fantasy_craft system/fantasy_craft 40 log.tsv`: 1 book, held before the run, no run, no
  commit.
- S3 done: `c65e97eaba`. S4 done. S5: this file.

## Totals

- Before (`git show ee156f0387^:docs/stc/system-lanes/fantasy_craft-status.md | grep '^Totals'`) and after: `pcc 1;
  books 1 (open 1); campaigns 0; homebrew 0; other game mode 0; folders on branch 0; done 0; held 1; check green 0;
  check yellow 0; check red 0; records 0`.
- Came in 0. Still held 1: `ISLICENSED:YES` (R4); before, also `many unmarked names` (removed by R1).
- Private repo: 1 row, `fantasy_craft_fantasycraft_free_demo`,
  `fantasy_craft/crafty_games/core_rulebook_demo/fantasycraft_free_demo.pcc:23 (ISLICENSED:YES)`, own.

## S4 checks (scratch `chk.py fantasy_craft`)

`committed books 0`: the record checks are empty; `R4 by grep 1 (own 1); private-repo.tsv rows 1; same set True`;
`status rows 1; committed books whose row disagrees 0`.

## What is not covered (AGENTS.md rule 7)

- No record committed; the book was not run.

## Todo

1. The book goes to a private repo (R4).

## Open questions

None.

RERUN fantasy_craft: DONE
