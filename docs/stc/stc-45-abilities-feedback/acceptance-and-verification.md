---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
artifact_type: acceptance-and-verification
date: 2026-12-03
status: planning
---

# STC-45 Acceptance and Verification

Each gate lists the command that proves it. Commands run from the repo root of the card's tree. A count is taken
with `awk` or Python, never `grep -o`. A script or test marked *new* does not exist until its card builds it;
until then the gate cannot pass, which is the intended RED. Each card's own acceptance is in `epic-breakdown.md`;
this file holds the gate of each epic and the trace from intake to card.

`PKG=docs/stc/stc-45-abilities-feedback`
`CENSUS='cargo test --locked -j 8 --lib ability_budget_class_features_census_every_class_granted_choice_site -- --ignored --nocapture'`

## G-W Every code-bearing card

- TDD: the receipt quotes the failing line before the change and the `N passed` line after.
- The identifier audit and the four-check wired-integration audit on added lines (`workflow-instruction.md §6`
  step 5): `OK_NO_BUNDLE_TAGS`, `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
- A test filter that matches 0 tests is a fail.
- The receipt has the rows `closure check`, `RED`, `Does not cover`.
- `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` exits 0.
- `python3 scripts/test_inventory.py check` exits 0.

## G-W5 Every card that adds or changes a record under `data/` (the 5th audit)

Every changed value that matches a term of `src/rules_core/pi_screening.rs` `PI_BLACKLIST_TERMS` has
`license: "PI"` or `"PI-REDACTED"` and `pi_marker: "redacted"`. Proof:
`cargo run --locked -p codex-ingest --bin declared_pi_shipping_audit` and
`bash scripts/verify.sh --only pi-sweep --only declared-pi-audit` exit 0, and the receipt pastes both tails.
Drizzt's starter seed is the one named exception (`decisions.md §10`). (Drizzt, card E4.12, moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).)

## G-C Package and chores

| Card | Command | Expected |
|---|---|---|
| C0 | `git ls-remote --heads origin tranche-45 \| awk 'END{print NR}'` | 1 |
| C0 | the placeholder gate, `workflow-instruction.md §9` | every match is class (a) or (b) |
| C0 | `python3 -I $PKG/artifacts/cycle_0/gen_workflow.py` | `85 cards` (or the board's count after a discovery) |
| C1 | `node -p "require('./apps/desktop/package.json').version"` | `0.45.0` |
| C1 | `python3 tools/release/resolve_release_notes.py --repo-root .` | `$PKG/release-notes.md` |

## G-E0 Instruments and censuses (DoD row 15)

| Card | Command | Expected |
|---|---|---|
| E0.1 | `python3 -m unittest scripts.tests.test_wait_for` (*new*; the box has no `pytest`, corrected by E0.MC) | `OK` |
| E0.2 | `python3 -m unittest scripts.tests.test_test_timing` | `OK`, with the busy test |
| E0.3 | `awk '/agent\(/ && !/model:/' $PKG/artifacts/cycle_0/workflow.js` | prints nothing |
| E0.4 | `bash scripts/verify.sh --show-actuals` | no stage fails on a floor, and no line of the six names measures **below** its recorded value. A `stale` note (measured above recorded) is the file's own "not a failure": every card that adds a test moves a floor, so the six can equal the measured values only at the commit that writes the file. E7.1 holds `gate` and writes the values its final full run measures (`workflow-instruction.md §12.2` row 6: one baseline at the start, one full run at the end). Corrected by E0.MC attempt 2: 5 of 6 read behind at `09a51b70b5` by 18, 18, 8, 1 and 5 |
| E0.5 | `python3 scripts/book_census.py --check` (*new*) | exit 0 |
| E0.6 – E0.9 | `test -s $PKG/artifacts/epic_0/<file>.tsv` for the four census files; a fresh run of each census (samples read through `CODEX_SAMPLE_DIR`, output to a scratch folder) | exit 0 for `test -s`; each fresh file equals the committed one (`cmp`). `--check` exits 0 for E0.6. For E0.8 and E0.9 `--check` exits 1 until `G-E4` rows "Fields" and "Names and matching" are met (the scripts' own contract; corrected by E0.MC). G-E4 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`); at this package's closure these two `--check` runs still exit 1, and that is not a fail here. E0.7 is a cargo test with no `--check`: `1 passed` |
| E0.10 | `$CENSUS` | `1 passed`; the counts by cause are in `content-unit-inventory.md §1` |
| E0.P | `test -s $PKG/artifacts/epic_0/run-plan.md` | four projections |

## G-E1 The test set and the comparison

| Check | Command | Expected |
|---|---|---|
| One build per class | `python3 scripts/oracle_harness/check_builds.py` (*new*) | exit 0 |
| A file per build | `ls tests/fixtures/pcg_characters/*/*.pcg \| awk 'END{print NR}'` | the row count of `builds.tsv` plus one: Drizzt (E1.5) is a named conversion, not a drawn build, and has no row (55 = 54 + 1; corrected by E1.MC) |
| An export and a PDF per file | `for d in tests/fixtures/pcg_characters/*/; do ls "$d"*.values.txt "$d"*.pdf >/dev/null \|\| echo "$d"; done` | prints nothing |
| The comparison runs | `cargo test --locked -p codex-ingest --test pcg_import_parity`; `cd apps/desktop/src-tauri && cargo test --locked pcg_import_parity_desktop` | pass at the committed count |
| It can fail | the injected-difference test of E1.2 | fails and names the value |
| No `fixable` | `awk -F'\t' '$5=="fixable"' <the ledger files> \| awk 'END{print NR}'` | 0 |
| The table is whole | row count of `$PKG/artifacts/epic_1/difference-table.tsv` | equals the printed difference count |
| No sample in the repo | `git ls-files \| awk '/outbox\|samples\/github/' \| awk 'END{print NR}'` | 0 |

## G-E2 Counts, adds and picks (DoD rows 1 – 4)

| Check | Command | Expected |
|---|---|---|
| No unreachable site | `$CENSUS 2>&1 \| awk '/unreachable/' \| awk 'END{print NR}'` | 0 |
| The cards table is gone | `git grep -n UNREACHABLE_CARDS -- src \| awk 'END{print NR}'` | 0 |
| The switches are gone | `git grep -n -i 'ignoreFeatBudget\|ignoreAbilityBudget' -- apps src crates \| awk 'END{print NR}'` | only the lines of the old-file reader, listed in E2.8's receipt |
| Old files load | E2.8's old-file test | passes |
| Each count is refused in the backend | the tests of E2.5, E2.6 | pass |
| The note prints | the `print_pf_blocks` test of E2.7 | passes for six targets |
| A pick twice | the tests of E2.9, E2.10; the UI smoke row | pass |

## G-E3 Gear and weapons (DoD rows 5, 6)

The tests of E3.1 to E3.8. UI smoke rows: the Discard question; the three attacks and band 2 of the rifle.
The lead reads the printed weapon block of the Swashbuckler/Gunslinger build and quotes it in E3.MC's receipt.

## G-E4 The import (DoD rows 7 – 12)

**MOVED TO STC-47 by the operator, 2026-12-05 (`decisions.md §15`). This gate is not run at this package's closure. The text below is kept for STC-47.**

| Check | Command | Expected |
|---|---|---|
| Differences | `cat tests/fixtures/pcg_characters/difference-count.txt` | `0` |
| Committed set imports clean | the import test over the set prints the count of "Import Errors" lines | 0 |
| Local samples | `CODEX_SAMPLE_DIR=$HOME/workspace/outbox/codex/samples` + E1.6's test | 38 files saved; each error line maps to a `complete` card or an STC-47 book, by a table in E4.MC's receipt |
| Class lists | E0.6's census `--check` | 0 `absent` rows for books we hold |
| Class mixes | E0.7's census | 0 rejections |
| Fields | E0.8's census `--check` | 0 `custom-wrong` rows |
| Names and matching | E0.9's census `--check` | 0 rows in list (a); 0 `in our data, not matched` rows in list (b) |
| The two books | `python3 scripts/book_onboarding_check.py adventurers_armory_2 melee_tactics_toolbox` (*new*; the folder names are E4.11's) | exit 0 |
| Drizzt | the starter-seed test; `list_starter_seed_errors` returns none | passes |
| The report | E4.5's tests | pass |

## G-E5 One editor (DoD row 13)

| Check | Command | Expected |
|---|---|---|
| No CodeMirror | `grep -rlE "from ['\"](@codemirror\|@lezer\|marked)" apps/desktop/src \| awk 'END{print NR}'` | 0 |
| Out of the package file | `awk '/@codemirror\|@lezer\|"marked"/' apps/desktop/package.json \| awk 'END{print NR}'` | 0 |
| Plain text boxes | `grep -rIl '<textarea' apps/desktop/src --include=*.tsx \| grep -v '\.test\.'` | `App.tsx` only |
| Frontend | `cd apps/desktop && npm run typecheck && npm test` | pass |
| Print | E5.6's print test | passes |

## G-E6 Starfinder and Cyberpunk RED (DoD row 14)

**Amended 2026-12-05 (`decisions.md §15`): Starfinder stops at `6896a61271`. The gate passes when the census prints no row of the verdicts `cannot pick` or `cannot change` other than the 27 named in `../stc-47-intake.md` item 10 (`awk -F'\t' 'NR>1 && ($9=="cannot pick"||$9=="cannot change")' artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}'` prints 27 or less), and every other check below that does not name skill ranks passes.**

The Starfinder census test prints 0 gap rows and exits 0. UI smoke row: open the Starfinder Abilities tab and pick.
(The Cyberpunk RED census and its smoke row were deferred by the operator on 2026-12-04, `decisions.md §4`.)

## G-E8 Spells (DoD rows 17, 18)

| Check | Command | Expected |
|---|---|---|
| The census | E8.1's test | 0 gap rows |
| Filters | `spellDialogModel.test.ts`; the UI smoke row | pass |
| Sections and codes | `spellsTabModel.test.ts`; the UI smoke row | pass |
| Spellbook: "add" is capped, "copy" is not; spells known are capped | the wizard and sorcerer tests of E2.6 and E8.4 | pass |
| Item spells | E8.5's test | passes |
| The printed page | the three `print_pf_blocks` tests; the lead's reading of three printed pages | pass; quoted |

## G-CL Closure (DoD row 16)

| Check | Command | Expected |
|---|---|---|
| Every card complete | `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/ && $5 !~ /^ complete *$/' $PKG/kanban.md \| awk 'END{print NR}'` | 0 before E7.1 other than the E7 rows |
| Card count | `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/' $PKG/kanban.md \| awk 'END{print NR}'` | 85 + the added cards (28 so far: E8.7, E8.8, E8.10 (first numbered E8.9), E3.9, C2, C3, C4, E3.10, E5.7, E3.11, E3.12, E3.13, E4.13a – E4.13n; E2.11 was added and E6.6 – E6.9 left on 2026-12-04, then C5 (found by E5.MC), then E2.12 (found by E2.6), then E3.14 and E3.15 (found by E3.6), then E2.13 (found by E2.12), then E3.16 (found by E3.12), then E8.11 (found by E2.13), then E3.17, E3.18 and E8.12 (found by E3.MC), then E8.13 (found by E8.MC), so the count is 119), each named in `epic-breakdown.md §0`. **Amended 2026-12-05:** the 28 cards of Epic 4 and E6.5 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`); the count was 90; then E6.10 (found by E3.MC attempt 2), so the count is 91 |
| The widest verify | `bash scripts/verify.sh --release` | green; every `test result: FAILED` attributed by name |
| UI smoke | `cd apps/desktop && node scripts/ui-smoke/run.mjs` for the rows this package adds | pass |
| Doc links | `python3 scripts/check_doc_links.py` | exit 0 |
| Clean tree | `git status --porcelain \| awk 'END{print NR}'` | 0 |

## Traceability

"(moved)": DoD rows 7 to 12 and every E4 card moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`). The other cards of those rows landed here.

| Intake item | DoD rows | Cards |
|---|---|---|
| 1 Unreachable sites | 1 | E0.10, E2.1 – E2.4 |
| 2a Counts and adds | 2, 3 | E2.5 – E2.8 |
| 2b Replace-a-pick | — (ruled out) | `forward-scope-register.md` P-5 |
| 2c Starfinder (Cyberpunk RED deferred 2026-12-04, `forward-scope-register.md` P-7) | 14 | E6.1 – E6.4 (E6.5 and 17 open rows of E6.4 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`)) |
| 2d Repeatable picks | 4 | E2.9, E2.10 |
| 2e Layout polish | — (parked) | P-1, P-2 |
| 2f, 2g Containers | 5 | E3.1, E3.2 |
| 3 Process changes | 15 | E0.1 – E0.4 |
| 4 Editor | 13 | E5.1 – E5.6 |
| 5a – 5c Import never fails; report | 8, 9 (moved) | E4.1 – E4.5 (moved) |
| 5d, 5e Test set | 7, 8 (moved) | E1.3, E1.4, E1.6 |
| 5f Drizzt | 12 (moved) | E1.5, E4.12 (moved) |
| 6a – 6c Agreement with PCGen | 7 (moved) | E1.1, E1.2, E1.7, E4.13 (moved) |
| 6d Weapons | 6 | E3.3 – E3.8 |
| 7a Fields | 10 (moved) | E0.8, E4.6 (moved) |
| 7b Items | 7, 11 (moved) | E0.9, E4.7 – E4.9 (moved) |
| 7c Censuses; the two books | 11 (moved) | E0.5, E4.10, E4.11 (moved) |
| 8 Spells | 2, 17, 18 | E2.6, E8.1 – E8.6 |
