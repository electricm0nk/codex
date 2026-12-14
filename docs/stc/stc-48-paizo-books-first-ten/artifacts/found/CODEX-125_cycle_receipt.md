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
`scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- character_hub::starter_seed_tests` (guest test-02, head 09d2f43243 plus the changed file): `test result: ok. 27 passed; 0 failed; 9 ignored; ... finished in 211.73s`; the line `starter_seed_the_imported_starter_json_is_the_converters_output_for_its_build ... ok`.

## Not run
Per AGENTS.md rule 10 and the operator's 2026-12-14 test rule, no `scripts/verify.sh --local --only desktop`, no slow tier: the PR check runs them. The evidence is the run above. Not covered: any test other than `starter_seed_tests` that reads the JSON.

## Section 7 rows
- Changed files (`git show --stat f8d4206eda`): `apps/desktop/src-tauri/src/starter_drow_ranger.import.json`, this receipt, `docs/stc/stc-48-paizo-books-first-ten/progress.md`.
- Build scope: test run on guest test-02 at the tree of `09d2f43243` plus the changed JSON, which landed as `f8d4206eda` (tranche-48 head `9a19e50abc`, parent chain unchanged for `apps/`). Command above.
- Readers of the JSON (`grep -n IMPORTED_STARTER_JSON apps/desktop/src-tauri/src/*.rs`): `character_hub.rs` lines 2529 (include_str), 2785 (starter registry entry), 28096 (the converter-equality test, which reads the file), 28140 and 28146 (two tests that parse the constant). All sit in `character_hub::starter_seed_tests`; that one filter ran them (27 passed).
- YouTrack: CODEX-125 State Done; closing comment added after attempt 2 (comment count read back below in the card).
- Found cards: none.
- Does not cover: any starter other than the drow ranger; the full desktop stage and the slow tier (the PR check runs them); that the pick Scimitar plays correctly in print (only that the JSON equals the converter's output for its build and that the seed tests pass); a rerun of the cargo test at `9a19e50abc` (the run is from the pre-rebase tree, the JSON bytes are identical).
