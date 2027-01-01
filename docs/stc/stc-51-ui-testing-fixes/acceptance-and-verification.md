---
title: STC-51 — acceptance and verification
artifact_type: acceptance-and-verification
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — acceptance and verification

Each card is accepted when its criterion (`epic-breakdown.md` §3) holds and the evidence below is in its receipt. Every
cargo run goes through the door, `scripts/run_tests.sh`, after `python3 scripts/affected_tests.py --base tranche-51`
(D-14). An operator run is forced onto this host with `RUN_TESTS_GUESTS=` (D-13). "Screen" means a screenshot or a
screen-test row in the receipt; "paper" means the printed PDF page in the receipt. Every receipt states what its check
does not cover (AGENTS.md rule 7).

## 1. Per card

| Card | Accepted when | Evidence |
|---|---|---|
| E0.1 | both gates print one line per operator sample; an unlisted difference fails; an open row is counted and does not pass | `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity -- --nocapture`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml pcg_import_parity_desktop -- --nocapture` |
| E0.2 | the export holds the skill points left and the languages; the gates compare them where an export holds the key | the same two gates; the unit tests of the two new keys |
| E0.3 | a receipt holds every named total per sample, the import log's three lists and the open-row count; the first run fails on the first sample's Armor Class | `bash scripts/oracle_harness/pcg_import_parity/run.sh --operator`, then the four operator runs of the card; new: `artifacts/E0/totals-receipt.md` |
| E0.4 | a receipt holds, per tab, click-to-settle ms and per-command ms, and the engine ms of each tab's command | `RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e0-4 node scripts/ui-smoke/run.mjs --spec tab-timing.json --out $HOME/smoke-stc51-e0-4'`; `scripts/run_tests.sh -- cargo test --release --locked --manifest-path apps/desktop/src-tauri/Cargo.toml tab_command_timing -- --ignored --nocapture`; new: `artifacts/E0/tab-switch-receipt.md` |
| E1.1 | the first sample reads Armor Class 26 with no separate enhancement row | `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity -- --nocapture` (operator-1); screen: the Gear tab |
| E1.2 | no stock line is a custom feat; traits, favored class, region and charges land as what they are | `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_stock_parts`; the operator import log in the receipt |
| E1.3 | the second sample reads Constitution 18, 126 hit points, Fortitude +9 (PCGen's values, intake item 9: `grep -a -n -E '^(HP\|STAT\.2\.)' $HOME/workspace/outbox/codex/samples/parity/<sample>.txt`) | `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml pcg_import_parity_desktop_operator_file -- --ignored --nocapture` (operator-2) |
| E1.4 | both samples read "fully allocated"; the gate row for the skill points left is gone | the same desktop operator run; screen: the Skills panel |
| E2.1 | the Attack cell shows the full attack; each band shows distance and value (D-4) | the frontend tests the picker prints for `weaponsTabModel.test.ts` and `attackPanelModel.test.ts`; `npm run typecheck` (from `apps/desktop`); screen: the Weapons tab |
| E2.2 | with the exotic pick the estoc is one-handed and takes finesse; with Slashing Grace, Dexterity on damage (CR-1) | `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test rules_core_damage_total_via_converter`; the `damage_total` unit tests the picker prints |
| E2.3 | the pick is forced from a per-feat list that holds Estoc; Slashing Grace holds Estoc only with the exotic pick | `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml feat_catalog`; `... add_feat_selection`; screen: the level-up and Add Feat pickers |
| E3.1 | a pack row is one row of the one list; select, preview, Load and Delete work | `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml packs::character`; the frontend tests the picker prints; screen: Load Character |
| E3.2 | Clone, Export and Import work for a pack row | the same `packs::character` run; screen: Load Character |
| E3.3 | the page lists every place, each with file, line, level and closing card | `python3 scripts/brief_check.py docs/stc/stc-51-ui-testing-fixes/pack-differences.md` (new page, made by E3.3) reports no missing path |
| E4.1 | both places show the whole list, wrapped; an edit shows in the other without a reopen; no bonus-slot text | the frontend test the picker prints for `LanguagesField.test.ts`; screen: the Skills panel and the Biography tab |
| E5.1 | every held feat prints its text; no "Total" under the skills table | `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_pf_blocks_feats`; `... print_pf_blocks_skills`; paper |
| E5.2 | a four-value set prints on one line inside its box | `... print_pf_blocks_weapons`; `... print_golden`; paper of a character with base attack +16 or more |
| E5.3 | page 1 lists Unarmed and the weapons in hand; page 2 the other weapons | `... print_pf_blocks`; `... print_golden`; paper |
| E5.4 | no Languages block on page 1; the Bio section prints the list | `... print_pf_blocks_languages`; `... print_golden`; `... print_proof`; paper with the Bio box ticked |
| E6.1 | every book shows by its title on five screens; the spell filter offers every served book | `python3 scripts/book_registry.py --check`; the python and frontend tests the picker prints |
| E6.2 | the fighter's gauntlet reads 0 lb; the ruled row is gone | `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity`; screen: the fighter's Gear tab |
| E6.3 | a `marks` entry draws its marks; a mark off the page is refused | `scripts/run_tests.sh -- cargo test --locked -p codex-pack`; `... packs::form` |
| E7.1 | Biography runs no sheet compute; the rest text is unchanged | `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print::blocks::rest`; E0.4's measure before and after |
| E7.2 | one sheet load on open; one reload per gear write | the frontend test the picker prints for `characterSheetRefresh.test.ts`; E0.4's command count before and after |
| E7.3 | each static catalog is called once per app run | the frontend test the picker prints for `catalogOnce.test.ts`; E0.4's command record |
| E7.4 | the named commands are async; a test fails if one goes back to sync | `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --test commands_off_main_thread` |
| E7.5 | one held set per compute; the import difference count stays 0 | `cat tests/fixtures/pcg_characters/difference-count.txt`; the release-profile `tab_command_timing` run before and after |
| E7.6 | either the re-measure shows every tab under the limit, or the cache tests pass | `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e7-6 node scripts/ui-smoke/run.mjs --spec tab-timing.json --out $HOME/smoke-stc51-e7-6'`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml sheet_compute_cache`; new: `artifacts/E7/tab-switch-after.md` |
| E7.7 | the timing rows fail a row over 1000 ms; the receipt names the run and its build | §2 below; new: `artifacts/E7/tab-switch-guard.md` |
| E8.1 | one local screen-test run on the final code is green | `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e8-1 node scripts/ui-smoke/run.mjs --out $HOME/smoke-stc51-e8-1'` (the whole set once); new: `artifacts/E8/screen-test-run.md` |
| E8.2 | the architecture docs say what the code does; no missing path in the pages written; the version reads `0.51.0` and `docs/stc/current-release.json` tranche 51 | `python3 scripts/brief_check.py <each page written>`; the frontend test the picker prints for `buildVersionTriple.test.ts` |
| E8.3 | every card `Done`; the pull request merged; the build green; each intake card names its alpha | `gh pr checks <n> --watch`; `scripts/merge_pr.sh <n>`; `gh run watch <build run id>`; `gh release list --limit 1` |

`...` repeats the command of the row above with the named test filter.

## 2. The tab-switch limit (item 11, answer 3)

Check list (card E7.7, `artifacts/E7/tab-switch-guard.md`). Limit: 1000 ms from click to settled screen; each tab is clicked 3 times
in all (`tab-timing.json` `limit`); the worst click decides; the open and the first Gear visit (the one-time move) are not judged.
It runs on this host only (the screen tests are not in the PR workflow); the off-main-thread and load-once tests run in the PR check.

| Row | Character | Command |
|---|---|---|
| `tab-timing-default-character` | the default character | the command below, `--only <row>` |
| `tab-timing-committed-character` | a committed character (one class) | same |
| `tab-timing-heavy-oracle` | the heavy committed multiclass character (13 levels, 3 classes, a caster) | same |

`RUN_DESKTOP_LAUNCH_TIMEOUT=3600 RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && RUN_DESKTOP_AGENT=<key> node scripts/ui-smoke/run.mjs --spec tab-timing.json --only tab-timing-default-character,tab-timing-committed-character,tab-timing-heavy-oracle --out $HOME/smoke-<key>'`
A row over the limit is red and prints `TAB-LIMIT <row> | OVER | ... | <tab> <worst ms>`. The operator's reading on the alpha is the acceptance of item 11.

## 3. The package

| Gate | Accepted when | Evidence |
|---|---|---|
| Totals | each operator sample's open-work list holds no `fixable` row; the committed count stays 0 | the E0.1 gates on the final code; `cat tests/fixtures/pcg_characters/difference-count.txt` |
| Board | every card of the Epic is `Done`; the board shows only `Done` and `Verified` | `search_issues` `project: CODEX subtask of: CODEX-439 State: -Done, -Verified` returns nothing (`youtrack.md` §4) |
| Test inventory | every new test file is a row | `python3 scripts/test_inventory.py check` |
| No stubs | the four-check audit per code card | `docs/governance/no-stub-mvp-doctrine.md` §"Per-cycle audit", output in each receipt |
| PR check | green on the `tranche-51 -> develop` pull request | `gh pr checks <n>` |
| Build | `publish-tester-release.yml` green after the merge | `gh run list -w publish-tester-release.yml -L 1` |
| Operator | each fix checked on the alpha that holds it (answer 4) | the alpha version on each intake item's card |
