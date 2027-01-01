# E0.3 scout (read-only)
SHA read: origin/tranche-47 = 87acc7e0a1f6438ce71f980e8d5f291d57375173 (descends from b7de7a56a5). Row E0.3 is `todo`, E0.4 is `complete` (f23a6aac18). No dependency block.
S=docs/stc/stc-45-abilities-feedback  P=docs/stc/stc-47-pcgen-import

## Still holds
- STC-45 table: `git show origin/tranche-47:$S/artifacts/epic_1/difference-table.tsv | awk 'END{print NR-1}'` = 10735; mechanisms.tsv 72 rows; 21 owner cards (awk of card section).
- Old-owner counts: E3.13 177, E3.9 40, E3.4 8 (=225); E8.5 153; E8.10 111; E4.9 6; E4.13l 441 (381+60 per decisions D-8/§5; the two l mechanisms monster-character-refused / drone-file-refused); E4.13n 107, 10 mechanisms.
- classify.py exists at $S/artifacts/epic_1/e1.7/classify.py (369 lines). Args: --characters --exports --rows --mechanisms --out (required all). It sys.exits on a row with no mechanism (step 3 stop rule) and on a build with no engine rows under --rows (needs PCG_PARITY_OUT folder from the desktop gate).
- check_difference_table.py exists at scripts/oracle_harness/ with --lists --mechanisms --board; prints `N rows, M mechanisms, K cards: OK|FAIL`.
- Board rows E4.8, E4.9, E4.13a-k,m, E4.13l1, E4.13l2, E4.13n1-n5, E4.13o, E4.13p, E4.13q all exist in kanban.md. Lane tree .worktrees/stc47-cmp exists at 87acc7e0a1 (branch stc47/cmp).
- Disk: 1.1T free.

## What moved (3 claims)
1. Table size: committed lists now total 10993 = 1545 import + 9448 sheet (`awk 'END{print NR-1}'` of each list; difference-count.txt = 10993). The STC-45 table (10735) is 258 short: that is E0.4's added rows (162 import `feat.*` parameter rows, 96 sheet `classlist` rows; `$P/artifacts/epic_0/e0.4/added-rows.tsv`). Card text's 10,735 is history; D-lead note says 10993.
2. classify.py has no rule for those 258 rows, so it will stop on them. Needs new mechanisms (E0.4 receipt: magus+antipaladin 29 rows "engine holds no class list"; pf_Cleric etc.; feat-parameter rows; E0.4 receipt bullet at line 38) with an owner among E4.8/E4.13a-k,m/o-q/l1/l2/n1-5 (acceptance 3rd line). Also the 4 STC-45 owner-card counts are re-split; STC-45 mechanisms.tsv owner column must be rewritten in the copy (not edited in place).
3. Counts per mechanism by the old map (derived 2026-12-07 with awk on the STC-45 table+mechanisms): E3.13 = shield-as-a-weapon-line 147 + weapon-with-no-codex-row 30; E3.9 = second-copy 39 + iterative-attack-no-engine-row 1; E3.4 = weapon-damage-ability 8; E8.5 = item-spell-numbers 121 + item-spell-not-imported 32; E8.10 = psionic-manifesting-numbers 111; E4.9 = armour-or-shield-bonus-of-an-item 6. These are the 8 mechanisms moving to E4.13o (225), E4.13p (153), E4.13q (111) and E4.13d (6). Row totals unchanged by E0.4 for these.

## File list (card Files line)
P/artifacts/epic_0/difference-table.tsv; P/artifacts/epic_0/e0.3/{classify.py, mechanisms.tsv, mechanism-counts.txt, populations.tsv, gates.txt} plus files_you_own.txt, the receipt P/artifacts/epic_0/E0.3_cycle_receipt.md, the test-inventory row only if a test is added (none planned). kanban row: Status and last column only. No comparison test and no committed list edited.

## Mapping for owner re-point (decisions.md §2, §5/D-8)
E4.13n: baseline-attack-figure -> n1; one-skill-per-craft-perform-profession -> n2; custom-name-cut-at-120-characters -> n3; trait-number-held-by-no-record -> n4; domain-slot-counted-apart, carried-weapon-attack-as-if-wielded, item-outside-the-equipment-set, pcgen-omits-the-armour-check-penalty, pcgen-omits-a-worn-item-skill-bonus, pcgen-lists-a-both-hands-item-twice -> n5. E4.13l: monster-character-refused -> l1 (pf_goldielocks, 381); drone-file-refused -> l2 (60). Two Q-5c rows go to E4.13d (D-25).

## RED
`cd <lane tree> && test -f docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv` exits 1 (absent). Matches the lead's RED. Also STC-45 table vs current lists: expected check_difference_table FAIL (10735 vs 10993, plus board owners closed).

## Build plan notes
- Step 1 needs both comparison tests local with PCG_PARITY_OUT (`RUN_TESTS_GUESTS= PCG_PARITY_OUT=... scripts/run_tests.sh -- cargo test ...`, one cargo command per run; root `pcg_import_parity` and desktop `pcg_import_parity_desktop_` with --include-ignored, as in E0.4 receipt lines 46-47). E0.4 receipt shows root 1 failed / desktop 3 failed at card head only on the 258 rows if lists were not yet written; lists now are, so expect all pass - verify, quote the N passed lines.
- Lock `merge`/diff token is the fold's; `lane-cmp` and `diff` per row. Delete CARGO_TARGET_DIR after.

## Open questions (D-14 default = take decisions.md default and log)
1. Owner for the 29 magus/antipaladin class-list rows and the feat-parameter rows: no existing mechanism. Default: new mechanisms named by rule; owners by mechanism: class-list rows -> E4.13a (casting/class list view) unless engine lacks the list, then E4.13h (spells lane); feat parameter -> E4.13e. If no listed card fits, stop and `blocked-escalated` (card rule).
2. Does the comparison's difference-count stay 10993 after the re-run (step 2)? Default: a mismatch is a stop, not a rewrite of lists.
Operator file and 38 samples remain uncovered (gates run with CODEX_OPERATOR_PCG missing and CODEX_SAMPLE_DIR unset).
