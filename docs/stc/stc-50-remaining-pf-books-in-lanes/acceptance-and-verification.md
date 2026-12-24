---
title: STC-50 — acceptance and verification
artifact_type: acceptance-and-verification
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — acceptance and verification

| Criterion | Accepted when | Command |
|---|---|---|
| Book lane (L1–L6) | lane check exits 0; scope check lists only the D-5 paths | `python3 scripts/book_lane.py check --id <id>`; `git diff --name-only origin/tranche-50...HEAD` |
| B1 | the lane tool's tests green; one unheld book run in a scratch tree changes only its folder | `scripts/run_tests.sh <B1 tests>` |
| B2 | on held books alone the generated lists equal today's | `<B2 generator> --check` |
| B3 | on `develop`, `--write` changes nothing | `<B3 command> --write && git status --porcelain` empty |
| B4 | the workflow test passes | `scripts/run_tests.sh <B4 test>` |
| B5 | `workflow-instruction.md §6` lists each stage with its time | the B5 receipt |
| Batch join | PR check green, merged, alpha build green | `gh pr checks <n>`; `gh run list -w publish-tester-release.yml -L 1` |
| Package | D-3 holds; board read-back | `subtask of: CODEX-201` states; `todo.md` rows equal `tag: STC-50-todo` cards |

Every receipt states what its check does not cover (AGENTS.md rule 7).
