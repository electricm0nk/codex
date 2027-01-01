# Scout E4.13n3 (read-only), SHA read: 84ab183f8ad7ccf02f5ab6258a35556dfb2ac255 (origin/tranche-47)
Wrong-base check passed (b7de7a56 is an ancestor). Kanban: E4.9 `complete` (de628ae417); E4.13n3 `todo`; no origin/stc47/e4.13n3 branch.

## Holds
- `MAX_NAME: usize = 120` at map.rs:179; used once, map.rs:1683 (`custom_record`: `name: clipped(name, MAX_NAME)`); `clipped` at :1696 replaces the tail with `…`. Card's awk prints 2 lines (holds).
- `custom_record` has one constructor (E4.9 receipt); E4.9's `custom_item` is landed, so no ordering problem.
- Population: 2 rows, mechanism custom-name-cut-at-120-characters, both sf_mechanic, list `import`:
  `git show origin/tranche-47:docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv | awk -F'\t' '$5=="custom-name-cut-at-120-characters"' | awk 'END{print NR}'` -> 2
  (row A: pcgen=1 codex=absent, whole name; row B: pcgen=absent codex=1, the cut name). Both in tests/fixtures/pcg_characters/differences-import.tsv; 0 in differences-sheet.tsv.
- Print: gear.typ lays a name in a `1fr` table column (`pad(left, text(size:9pt, r.label))`), so Typst wraps at break points by default. The print test the card asks for is expected to pass without the `print` token (to be proven by a test, not assumed).

## Moved
1. difference-count.txt is 10993, not the STC-45 plan's 10735 (`cat tests/fixtures/pcg_characters/difference-count.txt`). Acceptance: lowered by 2 -> 10991 at the fold (fold writes it; D-29 style: >= check).
2. Population is 2 here (the STC-45 plan's 107 was E4.13n whole).
3. Sheet claim: the STC-45 text says `CharacterSheet.tsx` wraps the name. No `nowrap`/ellipsis on a gear/custom item name was found in GearScreen.tsx or the sheet's gear code (only the header `props.name` and campaign, CharacterSheet.tsx:428,438, which are the character, not items). GearScreen.tsx:177 has `whiteSpace: 'nowrap'` on a button (check what it holds). The sheet test must be written to see whether a long item name wraps; not yet proven.
4. THE CUT IS NOT ONLY IN map.rs. Three more 120 caps will reject or contradict a 150-char name once map.rs stops cutting:
   - apps/desktop/src-tauri/src/character_custom.rs:47 `MAX_NAME` and :252 `validate_records` returns Err for name > 120 (called by validate_custom :297, used on save at :857 and :971). An imported 150-char record would make every later custom save fail.
   - apps/desktop/src/characterHub/customModel.ts:148 `MAX_NAME = 120`, :375-376 a "name over 120 characters" problem.
   - crates/codex-ingest/src/pcg_import/fixtures_tests.rs:234 asserts `record.name.chars().count() <= 120` over the fixtures.
   Does the card's file list (tokens map, adapter, sheet, diff) cover character_custom.rs and customModel.ts? Unclear; adapter/sheet likely, confirm with decisions.md §5.5.

## File list (proposed)
- crates/codex-ingest/src/pcg_import/map.rs (drop the name clip; keep description/stat clips)
- crates/codex-ingest/src/pcg_import/fixtures_tests.rs:234 (assertion)
- apps/desktop/src-tauri/src/character_custom.rs (name cap; keep or lift to match an import) and apps/desktop/src/characterHub/customModel.ts (same cap)
- tests: a map.rs `#[cfg(test)]` test (RED); a sheet test (apps/desktop, vitest) that a long name wraps; a print test (apps/desktop/src-tauri print blocks) that the gear line carries the whole name
- fold only: differences-import.tsv, difference-table.tsv, e0.3/mechanisms.tsv (delete the mechanism), difference-count.txt

## RED
The lead's RED command exits 1 (no output): it finds the mechanism's 2 rows still in the table and lists. The card's own RED: a map.rs test, a created item with a 150-char name keeps all 150 chars; fails today because `clipped(.., 120)` returns 119 chars + `…`. Run through the door: `scripts/run_tests.sh -- cargo test --locked -p codex-ingest <test name>`.

## Open questions (default per D-14)
1. Lift the 120 cap in character_custom.rs and customModel.ts, or raise it? Default: remove the name length cap on import only is impossible (the validator is shared); default: raise MAX_NAME in both to the longest real name's need, e.g. 400 (the MAX_STAT_TEXT value), and cap stays a guard. State the number in the receipt; "whole name" claim does not cover names beyond it. If lead wants literally no cap: remove the check.
2. Hand-made items (CreateItemDialog) share the validator; the ruling says "a player-made item", so the same lift applies. Default: yes.
3. If the print test shows no wrap: stop and escalate with the exact change (`print` token not held), per the card.
Does not cover: names from our own data; a name with no break point (Typst/CSS overflow).
