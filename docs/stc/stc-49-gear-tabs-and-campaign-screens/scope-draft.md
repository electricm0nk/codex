---
title: STC-49 — scope draft
artifact_type: scope-draft
bundle_id: STC-49
date: 2026-12-10
status: authored, not launched
---

# STC-49 — scope draft

## 1. Intent

Make the gear screen something a player can read at a glance: a figure that shows what is worn, a tab for the pack, a
tab for the stash. Beside it, fix five smaller things the operator asked for on the character sheet and the campaign
screens. Every change follows a written ruling of the operator (`decisions.md`); nothing here is the lead's own idea of
a feature.

## 2. Epics

| Epic | What | Cards |
|---|---|---|
| E0 | Launch gate: preflight and the measured file overlap | 1 |
| E1 | Gear foundation: three tabs, item kind, move rules | 3 |
| E2 | Loadout tab: figure, slot table, list, wear and take off | 3 |
| E3 | Pack and Stash tabs, the two icons, the one-time move | 4 |
| E4 | Character sheet and navigation: collapse, menu, the Cancel defect | 3 |
| E5 | Campaign screens: Campaign Manager screen, Adventure Log | 4 |
| E6 | Proof: independent check; UI smoke rows and the one full check | 2 |
| E7 | Closure | 6 |

Cards are listed with their YouTrack numbers in `youtrack.md §3`; the criteria are in `epic-breakdown.md`.

## 3. Non-goals

- Any change to the rules engine, to weights, or to what an item's slot is. The screens show the engine's numbers.
- Any change to the import. An import that lands "carried, in no container" items is caught by the one-time move
  (E3.4), not changed (`decisions.md` D-12).
- A figure per game system. One figure for all (`decisions.md` D-3).
- A photo-style figure, or any copied artwork. The reference pictures stay on CODEX-41 and never enter the repo.
- The other 111 Paizo books (the operator took CODEX-14 out of this package on 2026-12-09).
- More values on the collapsed stat line than the four ruled (`decisions.md` D-14).
- Print. The printed sheet is not changed by any card.

## 4. Definition of Done

1. The gear screen has three tabs, Loadout, Pack and Stash, and every held item of a character has exactly one place
   (worn, pack or stash) by the tested place rule of E1.1, and shows on that place's tab.
2. The Loadout tab shows the figure, the numbered slot table, the list of wearables sorted by slot, the worn slotless
   items and the set picker; the whole figure is on screen at every window height the test covers, with no page scroll.
3. Wear, swap, the ring question, the hands rule, take off, the pack icon and the vault icon all work by drag **and**
   without drag, and every rule of `decisions.md` D-5 to D-9 has a test that fails without it.
4. The Pack tab and the Stash tab show the container table (weight, type, name; sort inside each container; no
   equipped items), and the Pack tab shows the worn-weight note with the engine's numbers.
5. A character with "carried, in no container" items gets the one-time move with a note that names each item and its
   new place; slotless wearables stay (`decisions.md` D-10 to D-12).
6. The stat block collapses to one line with the same four values the open block shows (`decisions.md` D-14).
7. The menu is at the top left on every screen, and covers no heading or button (`decisions.md` D-15).
8. Menu → Open → Cancel on an open character shows that character again; a character opened from a campaign still
   closes back to the campaign (`decisions.md` D-16).
9. The Campaign Manager screen and the Adventure Log match `decisions.md` D-17 to D-21, with a recap deleted only
   after the question "Are you sure? This will delete for all users."
10. The independent check (E6.1) is done and every card it raised is `Done`; the UI smoke rows follow the new screens;
    the full `scripts/verify.sh` (not `--quick`) exits 0 at the final commit; the four-check wired-integration audit of
    `docs/governance/no-stub-mvp-doctrine.md` is clean on the whole diff.
11. Every work card is `Done`; every card tagged `STC-49-intake` is `Done` with a comment naming its work cards; the
    YouTrack search `tag: needs-todd #Unresolved` returns nothing.
12. Closure is done: the retrospective (with the section "How the YouTrack process worked and did not") written and
    cited, sweep, version `0.49.0`, architecture docs, release notes, the `tranche-49 → develop` PR merged, the alpha
    pipeline green, graphify last.
13. A saved rule-pack character shows in the home screen Load list and opens from it; Close on the build screen asks
    before answers are lost (`decisions.md` D-29). (Added 2026-12-11 from CODEX-80; the row order has no meaning.)

## 5. Cycle dispatch model

One `Workflow` script. Each card is **one dispatched agent call in its own worktree**, with its model set on the same
line. Three lanes run at once, each lane one card after the other (`epic-breakdown.md §1`):

- **Lane G** (gear): E1.1 to E3.4, ten cards.
- **Lane N** (sheet and navigation): E4.2, E4.3, E4.1, E4.4.
- **Lane C** (campaign): E5.1 to E5.4.

A card runs only its own unit tests and the type check. The full check runs **once**, in E6.2
(`decisions.md` D-23).

## 6. Out of scope

Everything in §3, plus: any file of STC-47's or STC-48's packages, and the three backend files STC-48's book cards
write (`risks-and-open-questions.md §4`).

## 7. Launch gate and operator replies

Launch needs the operator's go, written in `progress.md ## Operator replies`. The operator asked on 2026-12-10 for the
package and its cards. That is not the go.
