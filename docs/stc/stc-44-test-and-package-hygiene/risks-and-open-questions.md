---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
artifact_type: risks-and-open-questions
date: 2026-11-30
status: planning
---

# STC-44 Risks and Open Questions

## 1. Ranked risks

| ID | Risk | What makes it likely | Control (a mechanism, not a warning) |
|---|---|---|---|
| R-1 | **A kept test is lost** in a delete, merge, rename or regrouping, and nothing notices | 1,349 units and 10,120 Rust tests change name or place | The conservation check in E3.3, E3.4 and E3.MC (tests run before − named removals = tests run after), from the timing instrument's count; E3.2's second reader; E3.G |
| R-2 | **A test is deleted that still had a job** | A verdict is a judgment | Evidence classes (a)–(d) in `decisions.md §6`; E3.2 tries to overturn each DELETE; the operator approves each row |
| R-3 | **The size of E3 or E4 is far larger than planned**, and a run passes 7 days | The guard's real count is not known until E0.3; SD-43's Abilities epic grew from 12 to 35 cards | E0.4 projects from measured per-unit cost; E0.G; the re-plan rule (`workflow-instruction.md §12.2`) stops dispatch on a projection past 7 days |
| R-4 | **A speed change makes the suite check less** (a runner that skips tests, a cache that serves a stale build) | That is how a suite gets fast by accident; the local/CI gap may itself be this | Tests-run count compared on every E1 card and at E1.MC; E1.3's foreign-tree guard; E1.4 adopts nextest only on an equal count |
| R-5 | **The guard miscounts**: it counts comments, or misses code | Seven file types, each with its own comment rules | Per-language fixtures; the 60-line hand check in E0.3; its "does not cover" list |
| R-6 | **A rename breaks a saved file, a wire name or the update contract** | Package names may be inside serialized names | E4.3 lists such hits and escalates; `old_save_loads_unchanged` and the release-tooling tests run at E4.MC |
| R-7 | **The folder move breaks the release** (the notes resolver, `publish-tester-release.yml`) | The pointer and 34 folders move in one card | E4.4 moves the pointer and its readers in one commit; the resolver command is in its acceptance; E5.3 watches the publish to green |
| R-8 | **Grouped tests interfere** (shared global state, environment variables, the working directory) | 292 programs become a few | E3.4 runs each group and gives a conflicting test a lock or its own program; the receipt lists them |
| R-9 | **Whole-repo cards collide with another writer** | E3.3 – E4.4 touch files everywhere | Serial lanes; nothing else is dispatched while they run; the prefix's `git status` rule; P-6 |
| R-10 | **Timing numbers are noise** | Another cargo process on the box; a cold or warm cache | Timing cards hold all three cargo slots, check `pgrep -x cargo` is 0, and state cold or warm with each number |
| R-11 | **This package's own links break in E4.4** | It cites `docs/release/SD-43-…` paths, which are real until E4.4 moves them | E4.4's acceptance greps this folder; the link check |

## 2. Open questions → defaults taken (mirror of `decisions.md §12`)

| ID | Question | Default | Settles |
|---|---|---|---|
| D-1 | The pointer exception | One pointer file; ends at `docs/stc/current-release.json` (operator) | settled on location; the exception itself is a default |
| D-3 | The wall-time target | Set at E0.4 | operator at E0.G |
| D-4 | Non-`SD-*` folders | Stay | operator before E4.4 |
| D-5 | Branch names and the guard | Not counted | operator before E4.1 |
| D-6 | The retrospective's process changes | Four in, one not applicable | operator before launch |
| D-7 | Docs link checker | Built in E4.4 | operator before E4.4 |
| D-8 | Permanent verify build folder | Allowed, written into `AGENTS.md` | operator before E1.3 |
| D-9 | Graphify at closure | Runs last, never `--force` | operator before E5.3 |

## 3. Non-self-healable conditions (card → `blocked-escalated`; a filed blocker pauses, never closes)

- The operator samples are absent (E2.1).
- The tests-run count drops and the card cannot name every missing test.
- A DELETE row the operator did not approve would have to go for a card to pass.
- A package name inside a saved-file, wire or update-contract name (E4.3).
- "Verify promotion evidence" can only be made honest by removing it (E1.7).
- A projection past 7 days (E0.4, or any later re-plan).
- A red publish at E5.3.
- Any change that would need the Proxmox host, a VM or the operator's desktop.
