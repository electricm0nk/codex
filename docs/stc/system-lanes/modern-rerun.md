# Rulings lane: modern run again (branch `system/modern`; parked, not for merge)

The tools of step T are on this branch (`rerun.md` part 1), so S1 has no commit here. The run started at
`794a82f195`. Pinned oracle PCGen `7f818006e3`. No name that PCGen flags is written here.

## Steps

- S1: not needed (the branch holds the tools).
- S2 done: scratch `drive.py modern system/modern 40 log.tsv`, 275 s: 52 books, 43 committed (15 of them on the
  branch before, run again; each changed), 9 held, 0 red (`cut -f2 log.tsv | sort | uniq -c`); no folder removed.
  Book commits: 43 (`git log --oneline 794a82f195..HEAD | grep -c "as data (parked"`).
- S3 done: status and private-repo list (`python3 scripts/system_lane_status.py modern`). S4 done. S5: this file.

## Totals

- Before (`git show 794a82f195:docs/stc/system-lanes/modern-status.md | grep '^Totals'`): `pcc 55; books 52 (open
  52); campaigns 3; homebrew 0; other game mode 0; folders on branch 15; done 15; held 37; check green 0; check yellow
  15; check red 0; records 5520`.
- After: `pcc 55; books 52 (open 52); campaigns 3; homebrew 0; other game mode 0; folders on branch 43; done 43; held
  9; check green 1; check yellow 42; check red 0; records 12185`.
- Came in (scratch `summary.py modern 794a82f195:docs/stc/system-lanes/modern-status.md`): 28; by old reason: many
  unmarked names 28 (25 alone, 3 with needs a held book). Among them `modern_weaponslocker` (the Wizards of the Coast
  book beside the MSRD that `modern-tool.md` open question 2 asked about): open content, no flag, no private deal,
  so R1 lets it in.
- Still held 9, per reason (a book under each): needs a held book 6, permission or policy sentence 3, ISLICENSED:YES
  2, pi_review needed 2.
- Private repo: 9 rows in `modern-private-repo.tsv` (3 own, 5 through a need only, 1 own and through a need:
  `awk -F'\t' 'NR>3{print $4}' docs/stc/system-lanes/modern-private-repo.tsv | sort | uniq -c`). All 9 held books are
  R4 books.
- pi_review needed (own) 2, each with 1 marked rules word; both are also R4 books.

## Kinds not ingested, share of rows

`files.not_ingested` rows over 43 books: KIT 3645, WEAPONPROF 1530, ABILITYCATEGORY 252, SIZE 85, ARMORPROF 45,
COMPANIONMOD 23, DATACONTROL 14, SHIELDPROF 6, STAT 6, SAVE 3, ALIGNMENT 1; total 5610. Own object rows 14667, of them
a record holds as source or class line 14036: **95.7 %**.

## S4 checks (scratch `chk.py modern`)

- `committed books 43; records 12185; files 12271; non-json files 0`.
- `silent rows 0; rows both in a record and in not_units 0; records outside *_mod with a .MOD source 0; records with
  two values 0`.
- `flagged names screened (sum over books) 5; records or book.json with a hit 0; records renamed or redacted 5`.
- `committed books with a hold reason 0; committed books R4 names 0`; `R4 by grep 9 (own 4); private-repo.tsv rows 9;
  same set True`.
- `status rows 55; committed books whose row disagrees 0; rows folder yes with no folder 0`.

## What is not covered (AGENTS.md rule 7)

- As in `35e-rerun.md`. Real-world brand names in equipment rows (cars, firearms) are kept by R1 and screened by
  nothing.
- The old receipts on this branch (`modern-tool.md`, `modern-fix.md`) were not changed; they describe rules now
  removed.

## Todo

1. 9 `.pcc` held, all for a private repo.
2. 5610 rows of kinds with no record shape.

## Open questions

None new.

RERUN modern: DONE
