---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: scope-draft
date: 2026-12-06
status: DRAFT — not accepted, not launched
---

# STC-47 Scope Draft — The PCGen Import

## §1 Intent

A PCGen character file imports into Codex and prints the same numbers PCGen prints, or a number the operator ruled
on. The import never fails on a file PCGen loads: what the engine refuses is left out and listed under "Import
Errors". Beside the import, the first three monster classes become playable, and the last Starfinder picks the player
cannot make become picks. The work is STC-45's Epic 4 and its Starfinder rest, moved here by the operator on
2026-12-05 (`../stc-45-abilities-feedback/decisions.md §15`). Source: `../stc-47-intake.md`, items 8, 9 and 10, with
the rulings of 2026-12-06 written in those items.

## §2 Measured baseline (2026-12-06, `origin/develop` `354fa5e310`)

| Figure | Value | Command |
|---|---|---|
| Differences between the import and PCGen | 10,735 rows | `awk 'END{print NR-1}' docs/stc/stc-45-abilities-feedback/artifacts/epic_1/difference-table.tsv` |
| Import cards moved from STC-45 | 28 (E4.1 – E4.13, E4.13a – E4.13n, E4.MC) | `grep -c '^### E4\.' docs/stc/stc-45-abilities-feedback/epic-breakdown.md` |
| Scout plans for those cards | 26 | `ls docs/stc/stc-45-abilities-feedback/artifacts/epic_4/scout \| awk 'END{print NR}'` |
| Open Starfinder census rows | 27 of 285 rows (10 skill ranks, 15 never offered, 1 other, 1 ability increase) | `awk -F'\t' 'NR>1{t++} NR>1 && ($9=="cannot pick"\|\|$9=="cannot change"){n++} END{print n" of "t}' docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv` |
| "retire in 0.47" lines to retarget to 0.48 | 16 in 4 files | `grep -rn -i "retire in 0.47" --include=*.py --include=*.json scripts \| awk 'END{print NR}'` |

Not measured: how many monster and kit classes the pinned PCGen data holds (card E0.1); how many traits the test set
names that our data lacks (card E0.2); any time per card (card E0.P).

## §3 Epics

| Epic | What it delivers | Cards |
|---|---|---|
| C | Launch and version chores: version 0.47 on every surface; every "retire in 0.47" note says 0.48 | C0, C1 |
| E0 | Instruments: the monster and kit class count, the missing-trait count, the difference table re-derived at the base, the run plan | E0.1 – E0.3, E0.P, E0.MC |
| E4 | The import: STC-45's Epic 4, 28 cards as written, IDs kept so the scout plans still match; the rulings of 2026-12-06 applied (E4.13l: both refused files are made to work; E4.13n: 10 rulings, `../stc-47-intake.md` item 9) | E4.1 – E4.13n, E4.MC |
| E5 | Monster classes: Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane) playable from a monster race or a creature kit; the hub test stops naming them as waiting | E5.1 – E5.3, E5.MC |
| E6 | Starfinder picks: skill ranks asked at creation and edited on the sheet, the maximum checked in the backend; the drone's picks offered; an ability increase changed after the level-up | E6.4, E6.5, E6.MC |
| E7 | Closure | E7.1 – E7.2 |

E5 and E4.13l meet: `pf_goldielocks` needs the Sorcerer/Cleric (Arcane) class. E6 and E4.13l meet: `sf_mechanic_drone`
needs the drone. The epic breakdown orders them so each fix is made once.

## §4 Definition of Done

Every row gets a gate in `acceptance-and-verification.md`. Rows 1 – 6 are STC-45's rows 7 – 12, moved as written.

1. **The comparison's difference count is 0** for every character of the committed set, every printed value
   compared. A rule difference stays only as a `ruled` row that names the operator's ruling.
2. **Every file of the committed set imports with an empty "Import Errors" section**, `pf_goldielocks` and
   `sf_mechanic_drone` included.
3. **No import ends in "Import failed"** for a file PCGen loads. What is left out is listed under "Import Errors", one
   line per thing; the user can approve one report through `send_report`; a build with no key says so.
4. **Languages, biography and notes** from a `.pcg` land in `bio.json`'s own fields.
5. **Adventurer's Armory 2 and Melee Tactics Toolbox** are in our data with a licence classification; the Spider-silk
   Bodysuit and the Estoc resolve.
6. **Drizzt Do'Urden is a starter character** that "Restore starter characters" restores.
7. **The three monster classes are playable** and print; the hub test names none of them as waiting. The count of the
   other monster and kit classes is committed.
8. **The Starfinder census prints no row the player cannot pick or change** (the 27 rows of §2 are `ok`).
9. **No "retire in 0.47" string is left**; the upgrade path for installed apps is unchanged (no legacy wire value
   removed).
10. **Nothing that exists breaks:** the full verify (`scripts/verify.sh --release`) is green.

## §5 Out of scope

| Item | Where it went |
|---|---|
| The 121 Paizo PF1e books we lack | `../stc-48-intake.md` item 2 |
| Removing the `release_notes_path` label and the other legacy wire values (the testers have not upgraded) | `../stc-48-intake.md` items 1 and 3 |
| Pathfinder books of other publishers | their own private repo, as add-on packs (`../stc-47-intake.md` item 2) |
| Monster and kit classes past the first three | a later package, sized by card E0.1 |
| The Pathfinder folder move | STC-46 deferral L-2 (`../stc-46-rule-packs/forward-scope-register.md §3`) |
| Rule packs; the choice gaps of Pack B's game | STC-46; Pack B's repo |

## §6 Size, runs and the other package

About 40 cards (28 + 2 + 5 + 4 + 3, an estimate at authoring). STC-46 runs in parallel: its Run 0 is in `develop`
(`git merge-base --is-ancestor 1d418a5b46 origin/develop` exits 0), it writes no file under `data/` and no Pathfinder
module. Still shared: the `generate_handler!` list in `main.rs` and rows of `docs/testing/test-inventory.tsv`; the
second package to merge rebases them. E0.P writes the run plan with a measured projection; no run passes 7 days
without a re-plan. Test lanes: `test-01` and `test-02` first, local lanes when they are busy, through
`scripts/run_tests.sh`.

## §7 Acceptance

The operator accepts this draft by a reply recorded in `progress.md ## Operator replies`. **Not accepted = no launch.**
The other twelve package files are written after acceptance.
