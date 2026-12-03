---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
target_version: 0.44.0
artifact_type: forward-scope-register
date: 2026-11-30
status: planning — awaiting operator sign-off on scope-draft.md
---

# STC-44 Forward Scope Register

This file is the planning entry point. It has two jobs:

1. It sorts the work that came **into** STC-44 from its predecessor (SD-43) and from the intake.
2. It holds the **planned capability deferrals** that go **out** of STC-44: scope that is not in the
   Definition of Done (`scope-draft.md §4`), each with a condition, a checker and an accepted cost
   (`../../governance/deferral-revisit-doctrine.md`).

**What can never be here.** A card, or any part of a Definition of Done row, that the run did not finish. That
is a blocker: cleared, or escalated to the operator and paused (`../../governance/blocker-closure-doctrine.md`).
No cycle may add a row to §4; only the operator moves scope into it.

## 1. Committed (the predecessor or the operator named it as STC-44 scope)

| Source | Work | Where it lands |
|---|---|---|
| `intake.md` item 2 | Operator sample files moved; 5 tests and 1 script still read the old path | Epic 2 |
| `intake.md` item 3 | Test inventory, naming by function, pruning, a faster release check | Epics 1 and 3 |
| `intake.md` item 4 | Code does not name or read packages; every package moves to `docs/stc/` | Epic 4 |
| Operator, 2026-11-30 (this planning session) | *"We need to do more than just rename them, we need to evaluate their utility as well."* Every test gets a verdict, not only a new name | Epic 3 |
| Operator, 2026-11-30 (this planning session) | *"The one increase in scope I'm interested in is finding ways to streamline our testing and release process"*; *"focus on the software updates this time around"* | Epics 0 and 1 |
| SD-43 retrospective, "Operator conversation" point 2 | The 7-day run line | `scope-draft.md §6`; the run plan |

## 2. Structurally implied (not named, but required to honour the above)

| Work | Why it is required | Where it lands |
|---|---|---|
| A timing baseline before any speed change | Intake item 3 acceptance needs "before and after, with the command". The local suites are about 3.7 to 4.1 times slower than the same suites on GitHub's runner (`scope-draft.md §2`), and the cause is not known | Epic 0 |
| The inventory and the name check cover tests **outside** `tests/` folders | 422 Rust files outside `tests/` hold `#[test]`; 11 files outside `tests/` have SD names; two of item 2's five tests are in `src/` (`scope-draft.md §2`) | Epic 3 |
| `$CODEX_SD42_PCG` is renamed | Item 2 kept it; item 4 forbids it | Epic 2 |
| One written exception for the release-notes pointer | Item 4 forbids tools that read a package path; item 4c needs the release tools to find the notes | `scope-draft.md §5` D-1 (a default, not yet ruled) |
| The always-red "Verify promotion evidence" check is fixed or removed | SD-43 retrospective; intake retro input 7 | Epic 1 |
| The SD-43 retrospective's wrong lines are corrected, and its closed deferrals get resolution events | Review of 2026-11-30 (`scope-draft.md §7`) | Card C1 |

## 3. Candidates (the operator curates; defaults are in `scope-draft.md §5`)

| Candidate | Source | Default |
|---|---|---|
| The five process changes in the SD-43 retrospective §7 | `intake.md` retro input 6 | Three are IN because they are test or release process (resumable shards; census exits non-zero while rows print; the re-plan rule, as text in `workflow-instruction.md`). `FILES YOU OWN` by script is IN as one small card. The release-build look is not applicable: STC-44 has no screen card |
| `docs/release/` folders that are not `SD-*` (`GE-*`, `tranche-17-ui`, `v0.6`, `v0.7`, `v0.8`, `template`) | Found in review | Stay where they are. The intake's acceptance counts `SD-*` only |

## 4. Planned capability deferrals (out of STC-44)

| ID | Capability | Why it is not in the DoD | Condition (when it is worth deciding) | Checker | Accepted cost meanwhile |
|---|---|---|---|---|---|
| DEF-1 | **A permanent CI runner VM or a release-check VM on Proxmox** | Operator, 2026-11-30: *"let's defer the conversation about vms and focus on the software updates this time around."* | Epic 0's baseline and Epic 1's after-numbers exist: `ls docs/stc/stc-44-test-and-package-hygiene/artifacts/epic_1/timing-after.md 2>/dev/null \| awk 'END{print NR}'` prints 1 | The closure card writes the numbers into `release-notes.md`; the operator decides | PR checks stay on GitHub's hosted runners; the local check stays on this VM |
| DEF-2 | **The operator's desktop as a build or test machine** | Same ruling. The operator: *"my personal desktop is probably significantly faster than the proxmox host. I would want to make sure that we sandbox whatever we do there if we went that direction."* **Sandboxing is a requirement of any future design, not an option** | Same as DEF-1 | Same as DEF-1 | The desktop is not used **Update 2026-12-01:** the operator built a sandboxed guest; used from Run B on for green-or-red sweeps (`decisions.md §18`). |
| DEF-3 | **Raising `jobs = 6` in `.cargo/config.toml`, and the Proxmox memory fix it depends on** | It is a host change in `trantor.lab`, outside this repo; the operator kept this run to software updates | Same as DEF-1, and the operator grants host write scope | The operator | Builds use 6 of 24 CPUs |
| DEF-5 | **Retire the `release_notes_path` label in 0.46** | Operator ruling 2026-12-02 (`decisions.md §20`): 0.44 and 0.45 still write the old-form label for installed apps; 0.46 stops. Note: `docs/stc/stc-46-intake.md`. The operator brings the test community to 0.45 first. | 0.46 | — | — |
| DEF-5b | **Also retire in 0.46** (same ruling pattern, lead defaults D-16, D-20, `decisions.md §21`): the `tranche_id` legacy value `STC-CODEX-SD-16`, the `codex-tranche-2-5` evidence id, the GitHub labels `tranche-2.5` and `sd-16-e8`. | 0.46 | — | — |
| DEF-4 | **Pruning `archived-tests/`** | The operator's ruling of 2026-12-01 (`decisions.md §16`): archive now, prune "after the dust settles". The operator opens it. | — | — | — |

## 5. Excluded, not deferred

| Item | Ruling |
|---|---|
| Any new feature, and any defect already discussed | Operator, 2026-11-30: *"don't add anything extra related to new features or defects that have already been discussed."* |
| SD-43 E3.33, E3.34 and SD-43's feedback round | STC-45 (`../stc-45-abilities-feedback/intake.md`), by the operator's ruling of 2026-11-30 |
| Cloud sessions and agent teams as the run model | Operator, 2026-11-30: *"Claude runs local."* |

## 6. No deferrals for STC-44 blockers

A card that cannot close is `blocked-escalated` with an `## Open blockers` entry in `progress.md`, which pauses
the work. The bundle does not close over it.
