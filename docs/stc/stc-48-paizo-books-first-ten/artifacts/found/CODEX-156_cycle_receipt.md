# CODEX-156 cycle receipt

Card ID: CODEX-156 (found in E1.10). Status: complete.
YouTrack: CODEX-156 State Done (read back by MCP `get_issue`); comments: 2 (start with the red figure, closing). No tag: no operator question.
Found cards: none.
Base: `origin/tranche-48` `01f4d72b5a`. Code commit `11dcd0b7df` (before the rebase; see `git log --grep 'found CODEX-156'` on tranche-48). Attempt 2 of this card: attempt 1 made the commit; its picked runs were cut off unread (no evidence); attempt 2 ran them again at the same commit, wrote this receipt and landed.
Write scope: `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` (fix), `crates/codex-ingest/tests/granted_by_rules_exist.rs` (new test, inventory row in `docs/testing/test-inventory.{tsv,md}`), the regenerated packages under `data/sheet_rules/**` and `data/starfinder-1e/sheet_rules/_tokens.json`, this receipt, one `progress.md` cycle-log line, the retro event file.

## Cause and fix

- Cause: the `COMPANIONLIST:` arm of `convert_token` resolved each named race as `race`, then `monster`, else wrote `slug(name)`. A companion race is a `companion` record (`core_rulebook:companion:companion_boar`), and `RACETYPE=Companion` / `RACESUBTYPE=...` entries are types, not names, so the slug fallback wrote bare ids (`companion_boar`, `racetype_companion`) that no rule carries.
- Fix: each entry resolves as `race`, `monster`, `companion` record (then by id slug, for a variant key such as `Demon (Quasit)`); a `RACETYPE=` / `RACESUBTYPE=` entry expands to every race, monster and companion record whose own rows state that type (`races_of_type`); `ANY` adds no id (an empty list offers every race). An entry that resolves to nothing is a converter defect (`companion-list-unresolved`), never a bare id.
- Package regenerated from a fresh `sheet_rule_convert --dump` (1451 files in the commit: `git show --stat 11dcd0b7df | tail -1`). The SF `_tokens.json` was stale on the base before this change (retro `incident`, key `stale-generated-package`).

## Tests (TDD)

- Red (attempt 1, card comment of 2026-12-17 02:33): new `granted_by_rules_exist` on the old package -> 13939 of 48318 Rule granters named no rule (93 distinct bare ids, all in companion-mod files).
- Green at `11dcd0b7df`: `every_rule_granter_of_the_pf_package_is_a_rule ... ok`, `every_rule_granter_of_the_sf_package_is_a_rule ... ok`, `2 passed; 0 failed` (in result `20261217T024214Z-1577013`, below).

## affected_tests.py output

`python3 scripts/affected_tests.py --base origin/tranche-48` at `11dcd0b7df` -> `1452 changed files; 90 test files picked` (1451 committed plus the untracked retro file). Rules: `convert.rs` rule 2 (module `pcgen_import::sheet_rule::convert`), the test rule 1, each `data/sheet_rules/**` file rule 3 ("named by 59 tests, 0 stages"). Slow tests left to the PR check: 200 (desktop main 116, root lib 41, `sheet_rule_convert_gate` 21, others). Full output: picker run at `/tmp/claude-1000/s/266940383631/scratchpad/picker156.txt` (scratch; the command above re-derives it).

Every "run now" command ran, at `11dcd0b7df`:
- Root, one door run (`scripts/run_tests.sh -- bash -c "<the 10 root cargo commands>; scripts/verify.sh --local --only sheet-rules-check --only sf-sheet-rules-check"`), result `20261217T024214Z-1577013`, test-01, exit 0, 488 s: every `test result:` line `0 failed` (`-p codex --lib -- rules_core::...` 432 passed, 42 ignored; `-p codex-ingest --lib -- pcgen_import::...` 154 passed; the 19 `codex-ingest` test targets including `granted_by_rules_exist`, `sf_drone_companion`, `sheet_rule_link_repair`); `PASS sheet-rules-check (records=53490 converted=53490 refused=0 rules=83447 ... verdict=PASS)`, `PASS sf-sheet-rules-check (records=8582 converted=8582 refused=0 ...)`, `RESULT: PASS`.
- Desktop, one door run (the two picked `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml` commands, then the picked `npm test` files), result `20261217T024244Z-1577824`, test-02, 2848 s, exit 1: `--bin codex-desktop -- character_hub:: ... sf_creation::` -> `749 passed; 0 failed; 117 ignored`; `--test packaged_resources` -> `2 passed; 0 failed; 1 ignored`; the npm step printed `FAIL` for all 3 files with no failure text, `0/3 test files passed` (this is the exit 1; retro `incident`, key `guest-npm-test-fail`, cause on the guest not diagnosed).
- Frontend, local: `(cd apps/desktop && npm test -- src/characterHub/raceCreationCoverage.test.ts src/characterHub/rulesAndFeaturesSection.test.ts src/starfinderCatalog/starfinderCatalog.test.ts)` -> `3/3 test files passed`.
- Python: `python3 -m unittest docs/stc/stc-36-consolidation/artifacts/epic-f/scripts/structural_diff_test.py scripts/tests/test_affected_tests.py scripts/tests/test_test_inventory.py scripts/tests/test_token_coverage.py` -> `Ran 111 tests`, `OK` (local).
- `python3 scripts/test_inventory.py check` -> `ok: 1442 units = 1442 inventory rows`.

## Acceptance

Card criterion: every `granted_by` Rule id is an existing rule id. `granted_by_rules_exist` asserts it over both packages on disk: 0 dangling (was 13939 of 48318). Card example: `git grep -c '"Rule":"companion_boar"' origin/tranche-48 -- data/sheet_rules | wc -l` prints 0 after landing.

## Audits (workflow-instruction §6, on the card diff `origin/tranche-48...HEAD`)

1. Bundle-tag leaks: printed nothing.
2. No-stub (case-insensitive): printed nothing.
3. Name guard: `name-terms: stdin 10354 lines, 0 hits`, exit 0.
4. PI: `bash scripts/verify.sh --local --only pi-sweep --only declared-pi-audit` -> PASS at `11dcd0b7df` (retro `verification` event `1797475214727-...`). No new record: only `granted_by` and `offers` of existing records change.
5. Wired integration (four checks, `crates/**/*.rs` added to the paths): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

## Build scope

Root `codex` lib and `class_census` bin, `codex-ingest` lib, three bins and 19 test targets (picker filters), the two sheet-rule verify stages, desktop `codex-desktop` bin (the picker's module list) and `packaged_resources`, three frontend files; all at `11dcd0b7df` on test guests. No full workspace run and no slow tier (PR check, AGENTS.md rule 10).

## Does not cover

- The test checks that each Rule granter exists, not that it is the right one: a `RACETYPE=` expansion is as wide as the rows that state the type; whether every expanded race is a legal companion for that class was not checked against the books.
- Variant keys are matched by id slug; a variant whose slug matches a record of another book picks the first by sorted id.
- No player-facing companion pick was run in the app or on a printed sheet.
