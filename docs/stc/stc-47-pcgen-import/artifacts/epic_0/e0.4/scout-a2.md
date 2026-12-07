# E0.4 scout (run A2)
SHA read: origin/tranche-47 = b90d931ccca8757ef2c996784e54ed655d523e51 ; card branch origin/stc47/e0.4 = f18dd67252a04065b27bf0555c9023b75a7cd162
Base check: b7de7a56a5 is an ancestor of origin/tranche-47 (git merge-base --is-ancestor): OK.
Kanban at origin/tranche-47: C0 complete; E0.4 todo (not complete; dependency met).

## Holds (checked at origin/tranche-47)
- Root reader header names all three shapes on lines 33-35 (sed -n 28,38p); desktop header names the class list on line 32; line 251 root doc comment of feat_name names the parameterised feat.
- RED: awk count over the two files at tranche-47 = 3 (root) + 1 (desktop) = 4; same awk on stc47/e0.4 = 0 + 0. The lead's RED command exits 1 at tranche-47 as stated.
- difference-count.txt = 10735 at both refs (the fold raises it, per D-29).
- Files: crates/codex-ingest/tests/pcg_import_parity.rs, apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs (+ test inventory rows, receipt, retro events). Fold writes differences-sheet.tsv, differences-import.tsv, difference-count.txt.

## Moved
0 claims moved. (Card text says the awk "prints 4": confirmed 4.)

## Run A1 state on origin/stc47/e0.4 (merge with git merge --no-edit; do not redo)
7 commits past tranche-47 (bc626d4d75 .. f18dd67252): per-shape tests, feat targets keyed by sorted words, class-list/Non-Standard fixes, proficiency-group fix, header comments updated, receipt + verify.json.
verify.json (stage fix, sha 5f391aa589): desktop full unit run ok (1336 passed); root parity gate fails only on 162 added feat-target rows (10897 vs committed 10735); desktop parity fails 3 tests on 96 added classlist.* rows; both by design (D-29). Mutation REDs recorded for all three shapes. clippy clean; inventory check ok.

## Open questions (D-14 default: take decisions.md default and log)
- None blocking. Remaining work is the diff fold (writes lists + count >= 10735).
