---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
artifact_type: technical-requirements
date: 2026-11-30
status: planning
---

# STC-44 Technical Requirements

## 1. Pre-launch prerequisites

| ID | Prerequisite | Check | State 2026-11-30 |
|---|---|---|---|
| P-1 | SD-43 is merged to `develop` | `git merge-base --is-ancestor 9c51a0fbb3 origin/develop && echo ok` | to be run by C0 |
| P-2 | `tranche-44` is on origin | `git ls-remote --heads origin tranche-44 \| awk 'END{print NR}'` → 1 | 0; C0 pushes it |
| P-3 | The operator samples are present | `ls "$HOME/workspace/outbox/codex/samples/" \| awk 'END{print NR}'` ≥ 1 | to be run by C0; if 0, E2.1 cannot prove its acceptance and is `blocked-escalated` |
| P-4 | The PCGen oracle is present and on pin | `bash scripts/fetch-pcgen-oracle.sh --check` | to be run by C0 |
| P-5 | Disk for a full sweep | `df -h /` shows ≥ 24 G free | 1.3 T free |
| P-6 | No other writer in the repo | `git worktree list`; `git status --porcelain` in the main checkout | the main checkout holds one uncommitted file the author did not write (`docs/retro/events/root.jsonl`); the run works only in `.worktrees/` trees and never in the main checkout |
| P-7 | `gh` is logged in | `gh auth status` | to be run by C0 |
| P-8 | The scope is accepted | `scope-draft.md` status line | accepted 2026-11-30 |

## 2. Normative requirements

| ID | Requirement |
|---|---|
| NR-1 | **Measure first.** No E1 change lands before E0.1's baseline; each is kept only if the same instrument shows it is faster |
| NR-2 | **A kept test checks what it checked before.** A rename, a move, a merge or a regrouping does not change an assertion. Each such card proves the tests-run count is conserved |
| NR-3 | **No test is deleted without the operator's approval** of its row (E3.G) |
| NR-4 | **Every test unit has an inventory row**, and the check that enforces it runs in `scripts/verify.sh` and CI |
| NR-5 | **No test, function, type, module, file, folder, string literal, fixture, data file, script or workflow names a package or reads a package path.** Comments and docs may. The release pointer is the one exception |
| NR-6 | **Instruments have selftests** that can fail, and each states what it does not cover |
| NR-7 | **Software only.** No card changes the Proxmox host, `jobs = 6`, creates a VM, or uses the operator's desktop |
| NR-8 | **Scripts make mechanical changes.** A rename or move of more than 20 files is applied from a reviewed map file by a script kept in `artifacts/`, not by hand edits |
| NR-9 | **Widest build scope.** A merge check runs the root workspace, `apps/desktop/src-tauri` and the frontend |
| NR-10 | **At most 3 cargo processes on the box**; a timing run or a full sweep holds all three slots |
| NR-11 | **No run passes 7 days** without a re-plan the operator accepts |
| NR-12 | **Every figure carries its command and its denominator** |
| NR-13 | `AGENTS.md` in full, including TDD for every script and every code change |

## 3. Out of scope

- New features; defects already discussed; anything in `../stc-45-abilities-feedback/intake.md`.
- Test VMs, the operator's desktop, Proxmox changes (`forward-scope-register.md §4`).
- Improving the content of kept tests; raising coverage.
- Renaming saved-file or wire names that users' files already hold (escalated if found, E4.3).
- Editing comments or docs only because they name a package.
- `docs/release/` folders that are not `SD-*`, other than moving `current-release.json`.
