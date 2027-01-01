# CODEX-125 cycle receipt

Card ID: CODEX-125

Status: complete. Write scope: `apps/desktop/src-tauri/src/starter_drow_ranger.import.json`, this receipt, the progress line.

## Is Scimitar right
Yes. The source character file holds the feat: `grep -n -i 'weapon focus' tests/fixtures/pcg_characters/drizzt_dourden/drizzt_dourden.pcg` prints line 55, `ABILITY:FEAT|...|KEY:Weapon Focus|APPLIEDTO:Scimitar`. Commit dd905409d3 makes the converter try the file's Weapon Focus as the fighter bonus pick; 1b1b72b812 lets the engine take it on any weapon (read, not bisected). origin/tranche-48 did not yet fix the file (`git diff --stat HEAD origin/tranche-48 -- apps/desktop/src-tauri/src/starter_drow_ranger.import.json` printed nothing at the check).

## Rewrite
`CODEX_WRITE_IMPORTED_STARTER=1 cargo test --locked --bin codex-desktop -- starter_seed_the_imported_starter_json_is_the_converters_output_for_its_build` (run local, in apps/desktop/src-tauri, because a guest run would write the file on the guest): 1 passed.
`diff <(git show HEAD:$F | jq -S .) <(jq -S . $F)` with `F=apps/desktop/src-tauri/src/starter_drow_ranger.import.json`:
```
91c91
<           "selectionId": "feat:weapon_focus:weapon:longsword"
---
>           "selectionId": "feat:weapon_focus:weapon:Scimitar"
```
Exactly one line in the `jq -S` view. The raw file diff is larger: `git show --numstat f8d4206eda -- apps` prints `85 85` (the converter rewrote the file in its own layout; 170 lines changed in the stat, one value changed).

## Test
`scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- character_hub::starter_seed_tests` (guest test-02, head 09d2f43243 plus the changed file, attempt 1): `test result: ok. 27 passed; 0 failed; 9 ignored; ... finished in 211.73s`; the line `starter_seed_the_imported_starter_json_is_the_converters_output_for_its_build ... ok`.

## Test at the final code state (attempt 3)
Same command, run in this card's tree at `91a5e31476` (the tranche-48 head with the JSON fix; `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-CODEX-125`, deleted after): `test result: ok. 27 passed; 0 failed; 9 ignored; 0 measured; 1678 filtered out; finished in 229.23s`, exit 0. This run stands as the evidence; it replaces the pre-rebase run for the claim "green on the landed JSON".
The restore test the card's Fix text names is `starter_seed_restore_brings_back_the_imported_starter_with_its_custom_entries_and_their_notes` (it calls `restore_starter_characters_at`, `character_hub.rs` line 3010): `... ok` in that run. So is `starter_seed_an_imported_starter_that_warns_or_holds_a_bad_custom_entry_is_refused`.

## Section 6 audits (card diff `f8d4206eda~1..91a5e31476`, 3 files: the JSON, this receipt, progress.md)
1. Bundle-tag leaks: `git diff $R -- . ':!docs/stc' | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'` printed nothing (grep exit 1).
2. No-stub: `git diff $R -- crates src apps scripts | grep -niE '^\+.*\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b'` printed nothing (grep exit 1, case-insensitive).
3. Name guard: `git diff $R | python3 scripts/name_term_guard.py --scan-stdin` printed `name-terms: stdin 335 lines, 0 hits`, exit 0.
6. No foreign PDF: `git diff --name-only --diff-filter=A $R | grep -i '\.pdf$'` printed nothing; `git diff --name-only $R | grep -c '^apps/desktop/src/'` printed 0 (D-20 write scope holds).
Audits 4 and 5 do not apply: no record or pack file, no code path, one data file the converter writes.

## Not run
Per AGENTS.md rule 10 and the operator's 2026-12-14 test rule, no `scripts/verify.sh --local --only desktop`, no slow tier: the PR check runs them. The evidence is the run above. Not covered: any test other than `starter_seed_tests` that reads the JSON.

## Section 7 rows
- Changed files (`git show --stat f8d4206eda`): `apps/desktop/src-tauri/src/starter_drow_ranger.import.json`, this receipt, `docs/stc/stc-48-paizo-books-first-ten/progress.md`.
- Build scope: test run on guest test-02 at the tree of `09d2f43243` plus the changed JSON, which landed as `f8d4206eda` (tranche-48 head `9a19e50abc`, parent chain unchanged for `apps/`). Command above.
- Readers of the JSON, two greps on `91a5e31476`. `grep -n IMPORTED_STARTER_JSON apps/desktop/src-tauri/src/*.rs` prints `character_hub.rs` lines 2529 (include_str), 2696 (a doc comment), 2785 (starter registry entry), 28140 and 28146 (two tests that parse the constant). `grep -n 'starter_drow_ranger.import.json' apps/desktop/src-tauri/src/*.rs` prints 2529 and 28096 (the converter-equality test, which reads the file by path). The tests at 28089, 28111 and 28137 sit in `character_hub::starter_seed_tests`; that one filter ran them.
- YouTrack: CODEX-125 read back with mcp get_issue after attempt 2: State Done, resolvedAt 2026-12-14 23:09:05, totalComments 3 (the third is the closing comment, 23:11:26).
- Found cards: none.
- Does not cover: any starter other than the drow ranger; the full desktop stage and the slow tier (the PR check runs them); that the pick Scimitar plays correctly in print (only that the JSON equals the converter's output for its build and that the seed tests pass).
