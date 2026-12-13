---
title: STC-47 — The PCGen Import — Release Package
status: authored, not launched — launch waits for the operator's go in progress.md "## Operator replies"
bundle_id: STC-47
slug: pcgen-import
scope: docs/stc/stc-47-pcgen-import
artifact_type: release-index
canonical_branch: tranche-47
board: local-file ./kanban.md
target_version: 0.47.0
canonical_source: docs/stc/stc-47-pcgen-import (this folder)
date: 2026-12-06
---

# STC-47 — The PCGen Import — Release Package

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session** — not a cloud session, not
> an agent team, not a timer loop, not a one-shot task. The lead runs with ultracode on and dispatches every wave as
> a Workflow script. `workflow-instruction.md §2` says how to write the script. [`scope-draft.md`](./scope-draft.md)
> is the *what*; [`workflow-instruction.md`](./workflow-instruction.md) is the *how*. Four runs (A: launch and the
> instruments; B: the import, monster classes and Starfinder picks; C: the rest of the comparison cards; D: closure).
> Cards in different lanes run at the same time; the limits are the tokens and the build slots, not the agent count
> (`decisions.md §5`).
>
> **Not launched.** The operator told the lead on 2026-12-06 to build this package from the scope draft. That is not
> the go. Launch waits for the operator's go in `progress.md ## Operator replies` (`scope-draft.md §7`).

This folder is the canonical surface for STC-47, built to the STC standard (the global `stc-bundle-authoring`
chassis and `stc-codex-overlay`).

## 0. Preamble

STC-47 makes a PCGen character file import into Codex and print the numbers PCGen prints, or a number the operator
ruled on. The import does not fail on a file of the test set that PCGen loads: what the engine refuses is left out
and listed under "Import Errors". Beside the import, the first three monster classes become playable, with the
monster race and racial hit dice they stand on, and the last Starfinder picks the player cannot make become picks.
The work is STC-45's Epic 4 and its Starfinder rest, moved here by the operator on 2026-12-05
(`../stc-45-abilities-feedback/decisions.md §15`).

**Names.** This repo is public. No third-party game is named in work this package makes, except PF and SF
(`decisions.md §9`). New tests and fixtures are named by what they guard, not by the package.

## 1. Bundle snapshot

Figures are as of `tranche-47` at `b7de7a56a5`. Every command runs from the repo root.

| Field | Value |
|---|---|
| Bundle ID | `STC-47` |
| Slug | `pcgen-import` |
| Canonical branch | `tranche-47` (exists; pushed to origin 2026-12-06) |
| Board | `./kanban.md` |
| Epics / cards | 6 (C, E0, E4, E5, E6, E7) / 58 at authoring: C 2, E0 6, E4 36, E5 5, E6 4, E7 5 (`awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/' docs/stc/stc-47-pcgen-import/kanban.md \| awk 'END{print NR}'`; denominator: board rows once C0 writes the board; the sum is `scope-draft.md §3`) |
| Cards moved from STC-45 | 28 of the 36 E4 cards (`awk '/^### E4\./{n++}END{print n}' docs/stc/stc-45-abilities-feedback/epic-breakdown.md`) |
| Definition of Done | 13 rows, `scope-draft.md §4`; one gate command each in `acceptance-and-verification.md` (`awk '/^## §4/{f=1;next} /^## §5/{f=0} f && /^[0-9]+\. /{n++} END{print n}' docs/stc/stc-47-pcgen-import/scope-draft.md`) |
| Differences to close | 10,735 rows to 0 (`cat tests/fixtures/pcg_characters/difference-count.txt`) |
| Builds compared | 62 (`awk -F'\t' 'NR>1{b[$1]=1} END{for(k in b)n++; print n}' tests/fixtures/pcg_characters/differences-import.tsv`) |
| Open Starfinder census rows | 27 of 219 choice rows: 26 `cannot pick` + 1 `cannot change` (`awk -F'\t' 'NR>1{n[$9]++}END{for(k in n)print n[k],k}' docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv`); the other verdicts are as `scope-draft.md §2` counts them |
| Target version | `0.47.0`; the publish stamps `0.47.<run>` |
| Dispatch mechanism | `Workflow` script from a live local session, `workflow-instruction.md §2` |
| Cadence | N/A |
| Runs | A: C, E0. B: E4.1 – E4.12, E5, E6, E4.13a, E4.13n2, E4.13n3, E4.13n4. C: the rest of E4.13, E4.MC. D: E7. No run passes 7 days without a re-plan |
| Parallel package | STC-46 runs at the same time; `decisions.md §8` has the rule for each shared file |
| Closure gate | `tranche-47 → develop` PR, merged by the lead when green; retrospective written and cited; sweep; release notes; architecture docs; graphify last — `workflow-instruction.md §11` |

## 2. Files in this folder

| File | Job | Owner |
|---|---|---|
| `intake.md` | The operator's words and rulings, the working model, the questions | operator |
| `forward-scope-register.md` | What came in; what is ruled later | operator |
| `scope-draft.md` | The *what*: epics, Definition of Done, out of scope | operator (authored, not accepted) |
| `decisions.md` | Rulings (quoted), the operator's answers to Q-1 – Q-5 (§7), lead defaults the operator may overrule, the rule with STC-46, standing rules | operator |
| `technical-design.md` | The comparison, the import, the monster classes, the Starfinder picks, the closure instruments | operator |
| `technical-requirements.md` | Prerequisites, normative requirements, out of scope | operator |
| `epic-breakdown.md` | The parallel/serial map, lanes and tokens, then every card with its acceptance | operator |
| `kanban.md` | The board: one row per card; the script reads it | dispatched agents |
| `spine.json` | The binding card list: 58 cards with tier, lane, run, tokens, files and dependencies; the 13 DoD rows with gate commands and closing cards. Commands that name it bare run in this folder | operator |
| `risks-and-open-questions.md` | Ranked risks with controls; the questions (Q-1 – Q-5 answered 2026-12-06; R-1 – R-3 open); non-self-healable conditions | operator |
| `acceptance-and-verification.md` | Every gate's command; traceability from the intake to the cards | operator |
| `content-unit-inventory.md` | What is counted, with baselines and commands | operator |
| `workflow-instruction.md` | The *how*: the dispatch prefix, the per-cycle procedure, closure | operator |
| `progress.md` | Live: summary, run handle, dispatch log, operator replies, cycle log, open blockers | dispatch |
| `receipts.md` | Closure-script receipts; the per-card receipt schema | dispatch |
| `release-notes.md` | Placeholder; E7.2 writes it | dispatch |
| `artifacts/`, `artifacts/README.md` | Per-card receipts and evidence | dispatch; index by the author |
| `references/README.md` | Doctrine, skill and sibling-package pointers | operator |

## 3. In-repo cross-references

- Predecessor: `../stc-45-abilities-feedback/` (its `epic-breakdown.md` holds the moved cards; `artifacts/epic_4/scout/`
  holds 26 scout plans made on `tranche-45`: leads, not evidence). Intake: `../stc-47-intake.md`, items 8, 9 and 10.
  Successor intake: `../stc-48-intake.md`.
- Conduct: `../../../AGENTS.md`, `../../../CLAUDE.md`.
- Doctrine: `../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
  `../../governance/no-stub-mvp-doctrine.md`.
- Architecture docs: `../../architecture/` (closure re-verifies every touched topic).
- The PCGen oracle is pinned: `$PCGEN_CORPUS_ROOT` (data), `$PCGEN_REPO_DIR` (repo root); no local path is written here.

## 4. Relationship to other packages

STC-46 (`../stc-46-rule-packs/`) runs in parallel on `tranche-46`. Its Run 0 is in `develop`. It edits files this
package also edits: the `generate_handler!` list, the test inventory, the UI smoke list, `print/**`, the version
files, `docs/stc/current-release.json`, the gate files and the architecture pages. The second package to merge
rebases them; a generated file is made again, never merged by hand. STC-47 never writes `crates/codex-pack/**`,
`crates/formula-sheet/**`, `docs/packs/**`, `src/saved_character/mod.rs` or `LandingScreen.tsx`
(`decisions.md §8`). STC-48 (`../stc-48-intake.md`) takes the 121 missing first-party books and the legacy wire
value removals.

## 5. Build version target

`0.47.<run>`, where `<run>` is the GitHub run number of the first publish after E7.5 merges
(`workflow-instruction.md §0`).

## 6. Closure obligation

The pipeline is in `workflow-instruction.md §11` and is not repeated here. Its hard gate: every card `complete`
and every acceptance gate green (DoD row 13); **a filed blocker does not satisfy it**. If anything is short, closure
stops before the retrospective and before the PR, and reports what is short with the command that shows it.

## 7. Launch readiness

Authored 2026-12-06, not launched. The operator answered the five questions of `decisions.md §7` on 2026-12-06
(Q-1 "Keep the name" overrules D-4; the other seven answers confirm their defaults). Those are rulings, not the go.
Launch needs the operator's go in `progress.md ## Operator replies`: the operator accepts `decisions.md §3` (lead
defaults), or names the ones to change. C0 also waits for the STC-46 shared-list precondition (`decisions.md §8.4`). Every placeholder is
resolved or has a named resolution point (`workflow-instruction.md §9`; C0 runs the gate).
