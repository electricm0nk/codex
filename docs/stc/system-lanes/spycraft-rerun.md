# Rulings lane: spycraft run again (branch `system/spycraft`; parked, not for merge)

Branch `system/spycraft` (`git checkout -B system/spycraft origin/system/spycraft`). Pinned oracle PCGen `7f818006e3`.
Tools: the files of `system/modern` after step T and the merge fix, commit `2f18b842bb`. No name that PCGen flags is
written here.

## Steps

- S1 done: `2f18b842bb`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py spycraft system/spycraft 40 log.tsv`: 2 books, both held before the run, 0 runs, 0
  commits.
- S3 done: `957851d665` (the held column changed). S4 done. S5: this file.

## Totals

- Before (`git show 2f18b842bb^:docs/stc/system-lanes/spycraft-status.md | grep '^Totals'`) and after: `pcc 2; books 2
  (open 2); campaigns 0; homebrew 0; other game mode 0; folders on branch 0; done 0; held 2; check green 0; check
  yellow 0; check red 0; records 0`.
- Came in 0. Still held 2 (scratch `summary.py`): pi_review needed 2, needs a held book 1. Private repo rows 0 (no
  `ISLICENSED:YES` and no permission sentence: `spycraft-private-repo.tsv`).
- **pi_review needed**, the count of flagged words that are also rules words (the tool's reason,
  `marked rules word(s)`): `spycraft_book` 3, `spycraft_shadowforce_archer` 14 (and it needs the first). Kept held.
  Before, both were held by `pi_review needed` and `many unmarked names` (old held column).

## S4 checks (scratch `chk.py spycraft`)

`committed books 0`: every check is over 0 books and so empty; `R4 by grep 0; private-repo.tsv rows 0; same set
True`; `status rows 2; committed books whose row disagrees 0`.

## What is not covered (AGENTS.md rule 7)

- No record committed: the checks prove nothing about record content. The held books were not run.

## Todo

1. 2 books held by `pi_review needed` (marked names that are also rules words): operator reading.

## Open questions

1. `pi_review needed` with 3 and 14 marked rules words: rule which words may stay inside tokens, so the books can
   come in?

RERUN spycraft: DONE
