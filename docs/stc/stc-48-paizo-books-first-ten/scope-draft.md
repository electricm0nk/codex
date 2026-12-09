---
title: STC-48 — scope draft
artifact_type: scope-draft
bundle_id: STC-48
date: 2026-12-09
status: authored, not launched
---

# STC-48 — scope draft

## 1. Intent

Put the ten largest not-yet-held Paizo Pathfinder 1e books into Codex's data, through the book path STC-47 builds and proves
(`technical-design.md §1`). Prove, as a side effect, that YouTrack cards can carry a whole run: the operator reads progress on
the board `Codex STC-48`, not in this folder.

## 2. Epics

| Epic | What | Cards |
|---|---|---|
| E0 | Launch gate: preflight; count the ten books again | 2 |
| E1 | One card per book, in a fixed order, one after the other | 10 |
| E2 | Proof: an independent check; the full gate and the count floors | 2 |
| E3 | Research: the license sort of every other publisher and system (read-only; runs beside E1) | 1 |
| E4 | Retire two legacy wire values (waits on the testers' version) | 2 |
| E5 | Closure | 6 |

Cards are listed with their YouTrack numbers in `youtrack.md §3`; the criteria are in `epic-breakdown.md`.

## 3. Non-goals

- Any publisher other than Paizo. Other OGL publishers wait for the pack model; non-OGL ones go to a private repo
  (`decisions.md` D-4). **The license sort (E3.1) only reads and writes a table; it moves no data.**
- The other 111 missing Paizo books (intake card CODEX-14, tag `STC-49-intake`).
- A cloud run (`decisions.md` D-9).
- Changing the book tools. A fault in them is a new card (`workflow-instruction.md §2.6`), raised to the operator, not
  fixed inline unless the fix is the card's own criterion.
- Starfinder and every other game system.

## 4. Definition of Done

1. For each of the 10 books and each of the six kinds (equipment, feat, spell, class, race, class feature), every unit the
   pinned PCGen data declares is **held** in our data or is on the book's **named exclusion list** with a reason; the held and
   excluded counts sum to the PCGen count, per book and kind. `python3 scripts/book_census.py --check` exits 0.
2. `python3 scripts/book_onboarding_check.py` for each of the 10 books exits 0.
3. Each of the 10 books has its `data/corpus/<book>/LICENSE.json` and a row in `docs/governance/license-matrix.md`; the
   `pi-sweep` and `declared-pi-audit` stages pass.
4. For each book and kind it has, a test shows a record of the book reaching the surface the player reads, with its name and
   description (not its identifier alone).
5. The full `scripts/verify.sh` (not `--quick`) exits 0 at the final commit; count floors in `scripts/verify-baselines.env`
   are raised in their own commit.
6. The independent check (E2.1) is done; every finding is fixed or is a card that is itself `Done`.
7. The license sort (E3.1) exists as one table with one row per other publisher and game system in the pinned PCGen data.
8. The two legacy wire values are retired (E4.1, E4.2) with the testers' version confirmed by the operator, **or** the operator
   has ruled in writing that they move to a later package (`## Open blockers` is not that ruling).
9. The four-check wired-integration audit of `docs/governance/no-stub-mvp-doctrine.md` is clean on the whole diff.
10. Every work card is `Done`; every card tagged `STC-48-intake` was closed (`Done`) when its work cards were made, with a comment naming them (`decisions.md` D-2); the YouTrack search `tag: needs-todd #Unresolved` returns nothing.
11. The retrospective has the section "How the YouTrack process worked and did not" (`decisions.md` D-14), built from the `youtrack` retro notes of the run.
12. Closure is done: retrospective written and cited, sweep, architecture docs, release notes, the `tranche-48 → develop` PR
    merged, the alpha pipeline green, graphify last.

## 5. Cycle dispatch model

One `Workflow` script, one phase per epic row of `epic-breakdown.md`. Each card is **one dispatched agent call in its own
worktree**, with its model set on the same line. The ten book cards run **one after the other**: every book touches the same
shared files (the book table, the count pins), and speed is not what this run is for (`decisions.md` D-7). E3.1 is the one
card that runs beside them.

## 6. Out of scope

Everything in §3, plus: any change to the app's screens, to the pack system, to STC-47's or STC-46's files, and to the
cleanup of the `docs/stc/stc-48-intake.md` file (which STC-47 carries; see `forward-scope-register.md`).

## 7. Launch gates and operator replies

Launch needs both: (1) the operator's go, written in `progress.md ## Operator replies`; (2) STC-47 merged to `develop`
(`decisions.md` D-6). The operator told the lead on 2026-12-09 to write the package and **not** start it. That is not the go.
