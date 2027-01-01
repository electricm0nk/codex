# Rulings lane: 35e run again (branch `system/35e-clean`, to become `system/35e`; parked, not for merge)

Branch `system/35e-clean` from BASE `50868e6006` (`git merge-base origin/tranche-50 origin/system/modern`), clean
history (R5): no old receipt, status file or hand list was copied. Pinned oracle PCGen `7f818006e3`. Tools: the files
of `system/modern` after step T (`git diff --name-only BASE origin/system/modern -- scripts crates docs/testing`, 16
files), commit `02ef39d27e`; then the merge fix `ffb51fa4e5` of `system/modern` (found by S4 here), commit
`fe50d7b796`. No name that PCGen flags is written here.

## Steps

- S1 done: `02ef39d27e` (tools), `36a48747e2` (hand list `35e-holds.tsv`: only the 2 rows whose reason is a licence
  or permission, reasons rewritten without names; the old list had 21 rows, 19 of them about names or a setting:
  `rerun.md` T1). Six unit files `143 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453
  inventory rows`.
- S2 done, twice: run 1 (`python3 -I drive.py 35e system/35e-clean 60 log.tsv`, 625 s): 74 committed, 58 held
  (`cut -f2 log.tsv | sort | uniq -c`). The S4 check then found 2 records with two values (below); after the tool
  fix, run 2 (460 s): 6 books changed and committed again, 68 unchanged (only `ingested_at` differed: put back), 58
  held. Commits of book data on the branch: 80 (`git log --oneline BASE..HEAD | grep -c "as data (parked"`), one per
  book per changed run; no book removed (the branch started empty).
- S3 done: `f17cdea8d9` (status and private-repo list); after run 2 `python3 scripts/system_lane_status.py 35e
  --branch system/35e-clean` changed neither file.
- S4 done (below). S5: this file.

## Totals

- Before (`git show origin/system/35e:docs/stc/system-lanes/35e-status.md | grep '^Totals'`): `pcc 142; books 132
  (open 132); campaigns 6; homebrew 1; other game mode 3; folders on branch 62; done 62; held 74; check green 0;
  check yellow 62; check red 0; records 21510`.
- After (`grep '^Totals' docs/stc/system-lanes/35e-status.md`): `pcc 142; books 132 (open 132); campaigns 6;
  homebrew 1; other game mode 3; folders on branch 74; done 74; held 62; check green 0; check yellow 74; check red 0;
  records 25964`.

Counts by scratch `summary.py 35e origin/system/35e:docs/stc/system-lanes/35e-status.md` (appendix of `rerun.md`;
old and new held reasons sorted into categories by words, never printed):

- **Came in** (held before, on the branch now): 12. By old reason (a book under each reason it had): hand list 11,
  needs a held book 3, designated term 1. By reason set: hand list alone 8, hand list + needs 2, needs alone 1,
  designated term + hand list 1. All 62 books on the old branch are on the new one.
- **Still held** 62 (`.pcc` of every type), per reason (a book under each): permission or policy sentence 46, needs a
  held book 26, pi_review needed 23, ISLICENSED:YES 16, game mode 4, hand list 2, homebrew 1, not open content 1.
- **Private repo** (R4): 50 rows in `35e-private-repo.tsv` (`awk -F'\t' 'NR>3' docs/stc/system-lanes/35e-private-repo.tsv
  | wc -l`): 26 by their own lines only, 23 own and through a need, 1 through a need only (`awk -F'\t' 'NR>3{print $4}'
  ... | sort | uniq -c`); places: 95 permission or policy sentences, 18 `ISLICENSED:YES` lines.
- **pi_review needed** (own reason) 23: 11 by a `LICENSE:` line that claims names (each also `ISLICENSED:YES`, fix lane 5 F7) (marked rules words 0), 12 with
  marked rules words (counts 1, 1, 1, 3, 3, 3, 3, 5, 7, 26, 26, 26; 4 of them also a `LICENSE:` line): the per-book
  list is printed by `summary.py` (ids only); these stay held.

## Kinds not ingested, share of rows

Rows of own files of a tag with no record shape, over the 74 committed books (`files.not_ingested`): KIT 18539,
ABILITYCATEGORY 643, COMPANIONMOD 522, BIOSET 268, WEAPONPROF 236, SIZE 96, DATACONTROL 43, ARMORPROF 21, ALIGNMENT 11,
SHIELDPROF 7, STAT 6, SAVE 3; total 20395. Rows of own object files (`book.json` `rows.source_rows`, summed) 36024;
of them a record holds as its source or a class line 32587: **90.5 %** (the rest are `.MOD` rows merged into records
or held as `_mod` records, `.FORGET` rows, Internal rows and the other rows `rows.not_units` names).

## S4 checks (scratch `chk.py 35e`, appendix of `rerun.md`; each line what it printed)

- `committed books 74; records 25964; files 26112; non-json files 0` (`git ls-files 'data/corpus/35e_*'`).
- `silent rows 0; rows both in a record and in not_units 0; records outside *_mod with a .MOD source 0; records with
  two values 0`. Run 1 printed `records with two values 2` (a spell row that writes `RANGE` and `TARGETAREA` twice,
  a spell row that writes `TEMPDESC` twice; each with a `.MOD` merge): fixed in the tool (`ffb51fa4e5`), run 2.
- `flagged names screened (sum over books) 197; records or book.json with a hit 0; records renamed or redacted 162`.
- `committed books with a hold reason 0; committed books R4 names 0`.
- `R4 by grep 50 (own 49); private-repo.tsv rows 50; same set True`.
- `status rows 142; committed books whose row disagrees 0; rows folder yes with no folder 0`.

## What is not covered (AGENTS.md rule 7)

- Unflagged names (setting, person, place, brand) are now kept by ruling R1; no screen looks for them.
- The flagged-name check reads `NAMEISPI:YES` rows of own and needed files; a flagged name that is also a rules word
  is not searched outside its own record (the tool's G3d rule), and a name glued to another word is not found.
- The R4 grep is my own regex over `.pcc` lines; the needs closure is the tool's (`system_records.needed_pccs`).
- The two-value check reads `data.effective_tokens` (merges and copies) only; a token twice in `raw_tokens` is the
  row as written.
- The 58 held books were not run (their hold is decided before the run).

## Todo

1. 62 `.pcc` held (50 for a private repo); 23 `pi_review needed` wait for an operator reading.
2. 20395 rows of kinds with no record shape (KIT the most).
3. S6 (the delete and push of `system/35e`): result in `rerun-progress.md` on `system/modern`.

## Open questions

1. (Fix lane 5 F7: the earlier question was wrong: the 11 books held by a `LICENSE:` line that claims names all carry `ISLICENSED:YES` too, so R4 holds them.) The books held only as `pi_review needed` for a flagged name that is also a rules word: 35e_dragons, 35e_evil, 35e_questionloyalty, 35e_midnight35; keep them held, or rule them? Derived by the command in
   `docs/stc/system-lanes/rerun.md` (branch `system/modern`), open questions.

RERUN 35e: DONE
