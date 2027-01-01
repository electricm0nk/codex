---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: scope-draft
date: 2026-12-05
status: ACCEPTED by the operator 2026-12-06 (P-10) — launched
---

# STC-46 Scope Draft — Rule Packs

## §1 Intent

The app loads a game system that does not ship with it, and makes and prints a character with it. A pack is data
only. The app gets a pack from a GitHub repo, or from one uploaded file, and checks it with the same checker every
pack repo runs. A new engine, `formula-sheet`, computes the sheet. The rules for building a pack are written down in
`docs/packs/`, as a JSON Schema and as plain docs, for a person, a form tool or an AI. Everything is built beside
today's game systems; none of them moves. Pack A is the proof (`decisions.md §2.1`).

## §2 Epics

| Epic | What it delivers | Cards |
|---|---|---|
| C | Launch and version chores | C0, C1 |
| E0 | Instruments: the name guard, Pack A's shape census, the run plan | E0.1 – E0.3, E0.P, E0.MC |
| E1 | The pack rules: schema 1.0, formula grammar, build steps, sheet layout, the example pack, the docs and the AI page, the README section | E1.1 – E1.7, E1.MC |
| E2 | The checker: read the file, the safety checks, the schema, the links between records, the version rule, errors that say how to fix, the binary | E2.1 – E2.6, E2.MC |
| E3 | The `formula-sheet` engine: formulas, effects, tracks, gear, explanation rows | E3.1 – E3.5, E3.MC |
| E4 | Pack A meets the rules (in the Pack A repo, `decisions.md` D-4) and releases `v0.2.0` | E4.1 – E4.3, E4.MC |
| E5 | The app gets packs: the store, the upload, the GitHub source, the key, the pack screen, the landing screen | E5.1 – E5.6, E5.MC |
| E6 | A character from a pack: the adapter and the save, the build screens, the sheet tab, the print, the end-to-end tests | E6.1 – E6.5, E6.MC |
| E7 | Closure | E7.1 – E7.5 |

## §3 Definition of Done

Every item has a gate in `acceptance-and-verification.md`.

1. **The app adds a pack from a GitHub repo** (default) and **from one uploaded file**. A private repo works with a
   key kept in the system's key store. At each start the app checks the repo's latest release; on failure it keeps
   the last pack and says why.
2. **One checker** (`codex-pack-check`, the library the app links) refuses a pack that breaks a rule, with every
   error saying what, where and how to fix. The app runs it on every import; the binary runs in a pack repo.
3. **The rules are written down** in `docs/packs/`: JSON Schema 1.0, plain docs, the formula grammar, the build
   steps, the sheet layout, the version rule, the safety limits, an "AI start here" page, and an invented example
   pack. The repo README has a section for packs.
4. **A Pack A character is made and printed** from the loaded pack: through the default build screens to the end of
   creation, then the sheet tab and the printed sheet, every number an engine explanation row, the maker and the
   licence at the sheet's foot.
5. **The tests use Pack A's real file**, pulled from its private repo with `PACK_A_REPO` and `PACK_A_TOKEN`, in CI
   and locally; with either missing the test fails. The example pack proves the same path in tests that need no
   secret.
6. **Saved characters follow the newest pack**; a record that has gone shows a warning on its line.
7. **Pack A's repo uses the shared checker** and releases `v0.2.0`, which the app loads.
8. **No new file names a third-party game**: the name guard passes on every new folder.
9. **Nothing that exists breaks:** the full verify (`scripts/verify.sh --release`) is green; Pathfinder 1e,
   Starfinder 1e and Pack B's game load and print as before.

## §4 Out of scope (ruled later; `forward-scope-register.md §3`)

Packs on packs (add-on packs); a book filter inside a pack; moving Pathfinder or Starfinder into packs; the PCGen
game modes; Pack B on the pack path and the cleanup of game names in existing files; pack-defined build screens;
growth after creation; GitHub sign-in (unless the operator registers the app before launch, D-9); a pack listing
or store; a CMS; rewriting git history.

## §5 Size and runs

51 cards at authoring. Run 0: C0, C1, E0.1, E2.1, E0.4, E0.3, E0.MC (every edit to a file STC-47 also edits, so
STC-47 can start after it). Run A: E0.2, E0.P, E1, E2.2 – E2.MC (the rules and the checker). Run B: E3, E4, E5 (the engine, Pack A,
the import). Run C: E6 (a character from a pack). Run D: E7. E0.P writes the run plan with a measured projection;
no run passes 7 days without a re-plan (`workflow-instruction.md §12.2`). Not measured at authoring: any time.

## §6 Acceptance

The operator accepts this draft by a reply recorded in `progress.md ## Operator replies`, and with it either
accepts `decisions.md §5` or names the defaults to change. **Not accepted = no launch.**
