---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: technical-requirements
date: 2026-12-05
status: planning
---

# STC-46 Technical Requirements

## §1 Prerequisites (C0 runs each check and pastes the output)

| ID | Prerequisite | Check | State 2026-12-05 |
|---|---|---|---|
| P-1 | STC-45 is merged to `develop` | `git log --oneline origin/develop -1` names the `tranche-45` merge; `git ls-remote --heads origin tranche-45` | **met**: `origin/develop` at `d1b09d89f4`, "Merge pull request #437 from electricm0nk/tranche-45" (2026-12-06) |
| P-2 | `tranche-46` is on origin: `origin/develop` plus this package's commits | `git ls-remote --heads origin tranche-46 \| awk 'END{print NR}'` → 1 | **met**: pushed by C0, 2026-12-06 |
| P-3 | The Pack A checkout is present and clean | `test -d "$CODEX_PACK_A_DIR/src" && git -C "$CODEX_PACK_A_DIR" status --porcelain \| awk 'END{print NR}'` → 0 | present; v0.1.0 at its `main`; its checks pass (`python3 scripts/pack_check.py` → `OK: 42 kinds, 1620 records`; `python3 -m unittest discover -s tests` → `Ran 45 tests … OK`) |
| P-4 | Write scope in the Pack A repo (D-4); needed before E4.1, not at launch | the operator's reply in `progress.md ## Operator replies` | **given 2026-12-07** |
| P-5 | A read-only key for the Pack A repo, local; needed before E6.5 | `test -n "$PACK_A_REPO" && test -n "$PACK_A_TOKEN" && echo ok`, the two values read from the lab vault into the card's shell at run time | **in the lab vault since 2026-12-07** (`progress.md ## Operator replies`) |
| P-6 | The same two values as CI secrets; needed before E6.5 | `gh secret list \| awk '$1=="PACK_A_REPO"\|\|$1=="PACK_A_TOKEN"' \| awk 'END{print NR}'` → 2 | **set 2026-12-07** (the command prints 2) |
| P-7 | Disk ≥ 24 G free | `df -h /` | 1.1 T free |
| P-8 | No other writer | `git worktree list`; `git status --porcelain` in the lead's tree | checked at C0 |
| P-9 | `gh` is logged in | `gh auth status` | checked at C0 |
| P-10 | Scope accepted | `scope-draft.md` status line | **met**: accepted by the operator, 2026-12-06 |
| P-11 | The test lanes answer | `ssh -p 2222 ubuntu@10.0.0.8 'nproc; free -g'`; the same on port 2223; `test -x scripts/run_tests.sh` | **met** at C0: both guests answer (4 CPUs each); `scripts/run_tests.sh` present |
| P-12 | The graph is current | `ls -l graphify-out/graph.json` in the main checkout | checked at C0 |
| P-13 | The operator's private name list is at hand for E0.1 | the lead has it (not in the repo) | yes |

## §2 Normative requirements

| ID | Requirement |
|---|---|
| R-1 | A pack is data only. The checker refuses any member that is not JSON, PNG, JPEG or the SHA list, any path with `..`, a leading `/` or a link, and any pack over the limits |
| R-2 | One bad record refuses the whole pack. No partial load |
| R-3 | The app and every pack repo run the same checker code. The app never loads a pack the checker refused |
| R-4 | Every checker error names the member, the record, the field, what is wrong and how to fix it. Every error is reported, not the first |
| R-5 | A key is kept only in the system's key store. No key in a file, a save, a log, a receipt, an error text or a commit. A test proves a key does not reach the log |
| R-6 | The app follows no web address found in a pack. Network calls go only to GitHub's API for a source the user added |
| R-7 | Every number on a pack character's sheet tab and printed sheet is an engine explanation row. No rules number is derived in TypeScript or a print block |
| R-8 | A die in a formula is printed, never rolled |
| R-9 | A character saved by any earlier version loads. A pack character loads after its pack updates; a missing record is a warning row, never a crash |
| R-10 | No new file, test, fixture, string, data value or commit message names a third-party game. The name guard passes |
| R-11 | No book content from a third-party pack is committed to this repo. The tests pull Pack A at run time |
| R-12 | The Pack A test fails, never skips, when `PACK_A_REPO` or `PACK_A_TOKEN` is missing |
| R-13 | Today's systems are untouched: Pathfinder 1e, Starfinder 1e and Pack B's game load and print as before (the full verify and their print golden tests) |
| R-14 | Each new test file adds its row to `docs/testing/test-inventory.tsv`, named by what it checks |
| R-15 | No new code, data, fixture or script names a package or reads a path under `docs/stc/` |
| R-16 | Every dispatched agent's model is set explicitly |
| R-17 | Every change in the Pack A repo is inside D-4's list (as widened 2026-12-07). No book re-reading, no new records but the two the widening names |
| R-18 | `docs/packs/` and the checker agree: every rule in the docs has a check, and every check is in the docs (E1.MC and E2.MC compare them) |

## §3 Out of scope

`scope-draft.md §4`. In short: add-on packs; a book filter; moving Pathfinder or Starfinder; the PCGen game modes;
Pack B on the pack path; cleanup of names in existing files; pack-defined build screens; growth; GitHub sign-in
(unless D-9 is overruled); a pack listing; a CMS; history rewrite.

## §4 Test lanes (overlay §15)

Fast lanes: `test-01` (`ssh -p 2222 ubuntu@10.0.0.8`) and `test-02` (`ssh -p 2223 ubuntu@10.0.0.8`). Local lanes
under the 3-cargo limit are always valid; a run never waits for a guest. Every test command goes through
`scripts/run_tests.sh`. The Pack A test needs `PACK_A_REPO` and `PACK_A_TOKEN`; it runs on a local lane or in CI,
never on a guest (no key goes onto a guest). Guests are disposable; no lab credentials on a guest.
