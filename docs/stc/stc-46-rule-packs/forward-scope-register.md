---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: forward-scope-register
date: 2026-12-05
status: planning
---

# STC-46 Forward-Scope Register

## §1 Committed (came in with a handoff)

| Item | From | Where here |
|---|---|---|
| The app imports third-party rule packs; two import methods (one file; a GitHub repo checked at each start) | `../stc-47-intake.md` item 6, operator ruling of 2026-12-03 | DoD 1 |
| One folder line per game system; the engine names none | `../stc-47-intake.md` item 5, widened by the operator on 2026-12-05 | the new folders only (DoD 8); the move of existing data is §3 |

## §2 Structurally implied

| Item | Why it is required | Where here |
|---|---|---|
| A checker the app and pack repos share | the two pack repos drifted apart with two checkers (`intake.md`) | E2 |
| A test stage for new crates | `scripts/verify.sh` tests only `codex-ingest` among `crates/*` | E2.6 |
| Version surfaces for 0.46 | STC-45's C4 found the bump reaches the publish stamp and fixtures | C1 |

## §3 Planned deferrals (ruled later; revisit condition checked at the named point)

| ID | Item | Ruling | Revisit when |
|---|---|---|---|
| L-1 | Packs on packs (add-on packs; closed content parted out to private repos) | *"We will do packs on packs later"* | the next package after STC-46 closes |
| L-2 | Pathfinder 1e and Starfinder 1e as bundled open packs; the folder move of existing data | build beside (`decisions.md §2.1`) | after L-1, or when STC-47 closes, whichever is later. Closed 2026-12-13: STC-46 closed 2026-12-10 and STC-47 merged into develop 2026-12-13 (b11a3ce329) |
| L-3 | The PCGen game modes as bundled packs | `decisions.md §2.6` | after L-2; first measure how much of the level-table engine is hard-coded for Pathfinder |
| L-4 | Pack B on the pack path; the cleanup of game names in existing files | `decisions.md §1.2`, D-20 | after STC-46 closes |
| L-5 | Pack-defined build screens | `decisions.md §4.1` | after Pack B is on the pack path |
| L-6 | Growth after creation | D-14 | when the operator asks, or with L-4 |
| L-7 | GitHub sign-in | D-9 | when the operator registers an OAuth app |
| L-8 | A pack listing; makers selling keys | operator: *"this is for down the road"* | operator's call |
| L-9 | A CMS for pack makers (forms) | `decisions.md §4.7` | after L-4 (two packs on the rules) |

## §4 Excluded from this scope

| Item | Where it went |
|---|---|
| Retiring the `release_notes_path` label (first planned for 0.46, STC-44 DEF-5) | moved to 0.47 (`../stc-45-abilities-feedback/forward-scope-register.md`, `decisions.md §11d` there; `../stc-47-intake.md` items 3, 4) |
| Other Pathfinder books and publishers | `../stc-47-intake.md` |
| Rewriting git history | operator: *"I'm not going to sweat history."* |
