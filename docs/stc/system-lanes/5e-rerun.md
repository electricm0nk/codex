# Rulings lane: 5e run again (branch `system/5e`; parked, not for merge)

Branch `system/5e` (`git checkout -B system/5e origin/system/5e`). Pinned oracle PCGen `7f818006e3`. Tools: the files of
`system/modern` after step T and the merge fix, commit `11aa4022a8`. No name that PCGen flags is written here.

## Steps

- S1 done: `11aa4022a8`; six unit files `144 passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units =
  1453 inventory rows`.
- S2 done: scratch `drive.py 5e system/5e 40 log.tsv`: 2 books, both held before the run, 0 runs, 0 commits.
- S3 done: `842fcee8dc`. S4 done. S5: this file.

## Totals

- Before (`git show 11aa4022a8^:docs/stc/system-lanes/5e-status.md | grep '^Totals'`) and after: `pcc 2; books 2 (open
  1); campaigns 0; homebrew 0; other game mode 0; folders on branch 0; done 0; held 2; check green 0; check yellow 0;
  check red 0; records 0`.
- Came in 0. Still held 2: `5e_universal_rules` not open content; `5e_system_reference_document_5_0` needs it.
  Private repo rows 0.

## The `universal_rules` book, for the operator (not guessed)

`5e/wizards_of_the_coast/universal_rules/_universal_rules.pcc` (21 lines, `grep -c . <pcc>`; 12 of them comments,
`grep -c '^#'`) holds `CAMPAIGN:`, `KEY:`, `TYPE:Core_Rule_Universal`, `INFOTEXT:Supports 6.06.00` and the file lines
`DATACONTROL:*/_universal/datacontrols_no_align.lst`, `RACE:*/_universal/races.lst`, `ABILITY:ur_abilities.lst`,
`CLASS:ur_classes.lst`, `TEMPLATE:ur_templates.lst` (`grep -v '^#' <pcc> | grep -v '^\s*$'`). It has **no** publisher
line (`PUBNAME...`), **no** `COPYRIGHT:` line, **no** `ISOGL:` line and no `SOURCE...:` line (`grep -E
'^(PUBNAME|COPYRIGHT|ISOGL|SOURCE)' <pcc>`: nothing). Its folder holds only the `.pcc` and 3 `.lst` files, and no text
file; no file of the folder holds "Open Game License" or "OGL" (`grep -ril "open game license\|OGL" <folder>`:
nothing). Rows (not blank, not `#`, not `SOURCE...:`; `grep -v -E '^(#|[[:space:]]*$|SOURCE[A-Z]*:)' <file> | wc -l`):
`ur_abilities.lst` 169, `ur_classes.lst` 3, `ur_templates.lst` 6; the two `*/_universal/` files are outside the 5e
folder. So by the rule (no `ISOGL:` line and no Open Game License text or block) it is not open, and the SRD 5.0 book
that needs it stays held.

## S4 checks (scratch `chk.py 5e`)

`committed books 0`: every check is over 0 books and so empty; `R4 by grep 0; private-repo.tsv rows 0; same set True`;
`status rows 2; committed books whose row disagrees 0`.

## What is not covered (AGENTS.md rule 7)

- No record committed. The held books were not run.

## Todo

1. Both books held until the operator rules on `universal_rules`.

## Open questions

1. `universal_rules` (PCGen's own rules glue for 5e, no licence lines at all): may it be treated as open, so the SRD
   5.0 book can come in?

RERUN 5e: DONE
