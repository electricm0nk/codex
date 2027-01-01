# Rulings lane: 3e run again (branch `system/3e`; parked, not for merge)

Branch `system/3e` (`git checkout -B system/3e origin/system/3e`). Pinned oracle PCGen `7f818006e3`. Tools: the files
of `system/modern` after step T and the merge fix (`git diff --name-only BASE origin/system/modern -- scripts crates
docs/testing`, BASE `50868e6006`), commit `087e3da071` (it also deletes `scripts/srd_pi_terms.txt`, R3). No name that
PCGen flags is written here.

## Steps

- S1 done: `087e3da071`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py 3e system/3e 40 log.tsv`, 416 s: 77 books, 65 committed (10 of them on the branch
  before, run again; each changed), 12 held, 0 red (`cut -f2 log.tsv | sort | uniq -c`); no folder removed (no book
  on the branch is held now). Book commits: 65 (`git log --oneline 087e3da071..HEAD | grep -c "as data (parked"`).
- S3 done: status and private-repo list (`python3 scripts/system_lane_status.py 3e`). S4 done. S5: this file.

## Totals

- Before (`git show 087e3da071^:docs/stc/system-lanes/3e-status.md | grep '^Totals'`): `pcc 86; books 77 (open 77);
  campaigns 7; homebrew 0; other game mode 2; folders on branch 10; done 10; held 71; check green 0; check yellow 10;
  check red 0; records 5051`.
- After: `pcc 86; books 77 (open 77); campaigns 7; homebrew 0; other game mode 2; folders on branch 65; done 65; held
  15; check green 1; check yellow 64; check red 0; records 18476`.
- Came in (scratch `summary.py 3e 087e3da071^:docs/stc/system-lanes/3e-status.md`): 55; by old reason: many unmarked
  names 55 (48 alone, 7 with needs a held book).
- Still held 15 (every type), per reason (a book under each): pi_review needed 10, permission or policy sentence 7,
  ISLICENSED:YES 6, needs a held book 4, game mode 3.
- Private repo: 8 rows in `3e-private-repo.tsv` (7 own, 1 own and through a need: `awk -F'\t' 'NR>3{print $4}'
  docs/stc/system-lanes/3e-private-repo.tsv | sort | uniq -c`).
- pi_review needed (own) 10: 3 by a `LICENSE:` line that claims names (each also `ISLICENSED:YES`, fix lane 5 F7) (marked rules words 0); 7 with marked
  rules words (3, 3, 3, 3, 3, 7, 37).

## Kinds not ingested, share of rows

`files.not_ingested` rows over 65 books: KIT 5894, WEAPONPROF 534, ABILITYCATEGORY 326, BIOSET 157, ARMORPROF 105,
COMPANIONMOD 93, SIZE 85, DATACONTROL 23, SHIELDPROF 14, ALIGNMENT 11, STAT 6, SAVE 3; total 7251. Own object rows
24754, of them a record holds as source or class line 24021: **97.0 %**.

## S4 checks (scratch `chk.py 3e`)

- `committed books 65; records 18476; files 18606; non-json files 0`.
- `silent rows 0; rows both in a record and in not_units 0; records outside *_mod with a .MOD source 0; records with
  two values 0`.
- `flagged names screened (sum over books) 83; records or book.json with a hit 0; records renamed or redacted 240`.
- `committed books with a hold reason 0; committed books R4 names 0`; `R4 by grep 8 (own 8); private-repo.tsv rows 8;
  same set True`.
- `status rows 86; committed books whose row disagrees 0; rows folder yes with no folder 0`.

## What is not covered (AGENTS.md rule 7)

- As in `35e-rerun.md`: unflagged names are kept (R1); a flagged name that is a rules word is searched only in its
  own record; the R4 grep is my own regex with the tool's needs; two values are read in `effective_tokens` only.
- The old receipts on this branch (`3e-tool.md`) were not changed (outside this lane's write scope); they describe
  rules that are now removed.
- The 12 held books were not run.

## Todo

1. 15 `.pcc` held (8 for a private repo); 10 `pi_review needed` wait for an operator reading.
2. 7251 rows of kinds with no record shape.

## Open questions

1. (Fix lane 5 F7: the earlier question was wrong: the 3 books held by a `LICENSE:` line that claims names all carry `ISLICENSED:YES` too, so R4 holds them.) The books held only as `pi_review needed` for a flagged name that is also a rules word: 3e_dragons, 3e_evil; keep them held, or rule them? Derived by the command in
   `docs/stc/system-lanes/rerun.md` (branch `system/modern`), open questions.

RERUN 3e: DONE
