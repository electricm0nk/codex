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

**Late requirement (operator, 2026-12-11; intake card CODEX-82).** A rule pack may carry the publisher's own character
sheet as a PDF form. The app fills the form with the character's values and saves that as the printed sheet. The app
side is Epic E6. The pack side is not in this package (§3).

## 2. Epics

| Epic | What | Cards |
|---|---|---|
| E0 | Launch gate: preflight; count the ten books again; the intake step for the work STC-47 left (E0.3) | 3 |
| E1 | One card per book, in a fixed order, one after the other | 10 |
| E2 | Proof: an independent check; the full gate and the count floors | 2 |
| E3 | Research: the license sort of every other publisher and system (read-only; runs beside E1) | 1 |
| E4 | Retire two legacy wire values (waits on the testers' version) | 2 |
| E5 | Closure | 6 |
| E6 | Late requirement: a rule pack prints on its own sheet form (PDF). Runs beside E1 and ends before E2.2 (`decisions.md` D-19). E6.6–E6.8: the follow-up for one widget, check boxes and groups (`decisions.md` D-24) | 8 |
| E7 | The import rows moved from STC-47: 436 difference rows (R1–R7), the 61 names of D-51 (R8), review findings (R9, R11), the tail's gaps (R10). After E6.5, before E2.2 (`decisions.md` D-23) | 11 |

Cards are listed with their YouTrack numbers in `youtrack.md §3`; the criteria are in `epic-breakdown.md`.

## 3. Non-goals

- Any publisher other than Paizo. Other OGL publishers wait for the pack model; non-OGL ones go to a private repo
  (`decisions.md` D-4). **The license sort (E3.1) only reads and writes a table; it moves no data.**
- The other 111 missing Paizo books (intake card CODEX-14, tag `STC-49-intake`).
- A cloud run (`decisions.md` D-9).
- Changing the book tools. A fault in them is a new card (`workflow-instruction.md §2.6`), raised to the operator, not
  fixed inline unless the fix is the card's own criterion.
- Starfinder and every other game system.
- **The pack side of E6.** The smaller copy of the PDF, the field map and the sources of the pack's blank sheet fields
  are work in the pack's own private repo (`forward-scope-register.md`). This was outside the Definition of Done when E6
  was scoped: a planned deferral, not a blocker. Revisit: when that repo's package carries them, print Pack A once and look.
- The publisher's PDF, art or font in this repo, in any form, tests included (`decisions.md` D-17).
- Any screen change for E6, and a new Print control (`decisions.md` D-20).
- Options 2 and 3 of CODEX-82: copying the arrangement (pack work only) and free placement in the app's own print.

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
10. Every work card is `Done`; every card tagged `STC-48-intake` was closed (`Done`) when its work cards were made, with a comment naming them (`decisions.md` D-2); the YouTrack search `project: CODEX tag: needs-todd #Unresolved` returns nothing.
11. The retrospective has the section "How the YouTrack process worked and did not" (`decisions.md` D-14), built from the `youtrack` retro notes of the run.
12. Closure is done: retrospective written and cited, sweep, architecture docs, release notes, the `tranche-48 → develop` PR
    merged, the alpha pipeline green, graphify last.
13. **The sheet form (E6).** A pack that holds a sheet form prints through it: a test fills a form made by the test, reads
    it back, and each mapped field equals its engine row. A pack with no form prints as before. The checker refuses each
    of the 8 unsafe or wrong shapes of `epic-breakdown.md` E6.3, one test each. The example pack carries a small form and
    prints through it. `bash scripts/verify.sh --only packs-full` and `--only desktop` pass. No `.pdf` file is in the diff
    except the forms a repo script builds (`workflow-instruction.md §6` audit 6). **Follow-up (E6.6–E6.8, `decisions.md`
    D-24):** a map entry may fill one widget, named by (field name, widget index), and a group of check boxes left to right up
    to an engine row or a track; a single check box is a group of one; a number a group cannot show is marked as far as it
    goes, prints whole on the added page and gives a warning. The checker refuses each of the 10 wrong shapes of
    `epic-breakdown.md` E6.6, one test each. A test fills one widget of a three-widget field and a group, reads them back,
    and the marked boxes move with the character. The example pack's form carries one check box and one group and prints
    through them. Every map valid before E6.6 stays valid; the rules stay 1.1.
14. **The import rows moved from STC-47 (E7).** With `E`, `D0` and `LEFT48` of `epic-breakdown.md §5`, each of
    `for n in 1 2 3 4 5 6 7; do test "$(LEFT48 R$n)" = 0 && echo R${n}_OK; done` prints `R1_OK` to `R7_OK` (the 436 rows of
    `$D0` are gone from the two difference lists or ruled under STC-47 D-41); `ruled_rows.py --check` exits 0 and the citation
    awk prints 0. R8: `awk -F'\t' 'NR>1 && $5==""' $E/d51-names.tsv | awk 'END{print NR}'` prints 0. R9 to R11: the acceptance
    lines of E7.9, E7.10 and E7.11 hold, each with its output in that card's receipt.

## 5. Cycle dispatch model

One `Workflow` script, one phase per epic row of `epic-breakdown.md`. Each card is **one dispatched agent call in its own
worktree**, with its model set on the same line. The ten book cards run **one after the other**: every book touches the same
shared files (the book table, the count pins), and speed is not what this run is for (`decisions.md` D-7). Two things run beside
them: E3.1, and the E6 chain (one E6 card at a time; it writes no book file).

## 6. Out of scope

Everything in §3, plus: any change to the app's screens; any change to the pack system outside E6's write scope
(`technical-requirements.md §3` item 4); STC-47's files; and the
cleanup of the `docs/stc/stc-48-intake.md` file (which STC-47 carries; see `forward-scope-register.md`).

## 7. Launch gates and operator replies

Launch needs both: (1) the operator's go, written in `progress.md ## Operator replies`; (2) STC-47 merged to `develop`
(`decisions.md` D-6). The operator told the lead on 2026-12-09 to write the package and **not** start it. That is not the go.
