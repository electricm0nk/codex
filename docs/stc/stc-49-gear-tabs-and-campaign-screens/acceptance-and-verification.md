---
title: STC-49 — acceptance and verification
artifact_type: acceptance-and-verification
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — acceptance and verification

## 1. Definition of Done rows (`scope-draft.md §4`) and their commands

Test names are written by the cards into their receipts; E7.1 reads them from there.

| Row | Command | Expected |
|---|---|---|
| 1 | the place-rule tests of E1.1 (`cd apps/desktop && npm test`) | pass; the receipt shows one place per row |
| 2 | the figure tests of E2.1 and E2.2; the two figure smoke rows of E6.2 | pass |
| 3 | the tests of E1.3, E2.3 and E3.3, one per rule of `decisions.md` D-5 to D-9 | pass; each receipt shows the test red without its rule |
| 4 | the tests of E3.1 and E3.2 | pass |
| 5 | the tests of E3.4; the imported-character line of `artifacts/epic_6/independent-check.md` | pass; the line says what moved |
| 6 | the tests of E4.1 | pass |
| 7 | the tests of E4.2; the per-screen list in its receipt | pass; one line per screen |
| 8 | the tests of E4.3 | pass |
| 9 | the tests of E5.1 to E5.4, frontend and backend | pass |
| 10 | `artifacts/epic_6/independent-check.md`; `search_issues` `Found in E6.1`; the smoke result file; `scripts/verify.sh` (full, no `--quick`) via `scripts/run_tests.sh`, then `echo $?`; the four checks of `no-stub-mvp-doctrine.md` on `git diff origin/develop...` | report exists; every raised card `Done`; smoke green; `0`; clean |
| 11 | YouTrack: `subtask of: CODEX-53 State: -Done` (CODEX-79 excepted until E7.6); `tag: STC-49-intake State: -Done`; `tag: needs-todd #Unresolved` | all three empty |
| 12 | E7 receipts; `gh pr view`; the `develop` pipeline run | merged; green |
| 13 | the tests of E4.4; the pack-character smoke row of E6.2 | pass |

## 2. Rules for every figure

Each figure carries its command and its denominator. A figure not yet derived is marked "estimated". Counts by `awk`,
not `grep -o`.

## 3. Gate set per card

`cd apps/desktop && npm test` and `npm run typecheck`, through `scripts/run_tests.sh`. Backend cards add:
E5.2 `cargo test --locked -p codex --lib campaign::`; E5.3 the same with `campaign::adventure_log`, and
`cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml campaign_folder`. **The lead wrote these three
cargo commands from the file layout and did not run them; E0.1 confirms each selects tests, and corrects this line if
not.** Then `python3 scripts/test_inventory.py check` and the audits of `workflow-instruction.md §6`.

The full run is E6.2, once.

## 4. What the proof does not cover

- A unit test on a model file proves the rule, not the picture. Whether the figure looks right, reads well when
  small, and works in both themes is seen by E6.1 in the running app and by the operator in the alpha build.
- The frontend's mirror of the engine's hands rule is pinned to the cases the Rust rule has today. A new case added
  to the Rust rule later is not caught by that test; the backend's own block still stops a wrong wear.
- The one-time move is tested on built lists and on one imported character. It is not tested on every saved
  character a tester holds.
- No test covers two app windows open on one character at the moment of the one-time move.
- The UI smoke rows check that controls exist and act; they do not check layout at every window size, only the two
  heights E6.2 names.
