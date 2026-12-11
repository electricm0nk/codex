---
title: STC-49 — risks and open questions
artifact_type: risks-and-open-questions
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — risks and open questions

## 1. Self-healable (the agent fixes it, no question)

| Risk | Fix |
|---|---|
| A rebase brings in another lane's test-inventory rows | keep both; render again; never merge the `.md` by hand |
| An existing test breaks because a screen changed | change the test in the same commit, with the reason in the receipt |
| A UI smoke row breaks | name it in the receipt; E6.2 changes the spec |
| YouTrack write fails | `YT-PENDING` in the receipt; the lead reconciles (`workflow-instruction.md §2.6` step 8) |
| A card is not on the board | the add of `youtrack.md §6` |
| The design in `technical-design.md` differs from the code | log a `correction`; follow the code; say so in the receipt |

## 2. Not self-healable (needs the operator: `needs-todd`)

| Risk | Question it becomes |
|---|---|
| The data cannot tell a slotless wearable from other slotless items (E1.2) | the evidence, and up to three ways to mark them |
| The item kind cannot be joined in the frontend (E1.2) | add a field to the backend row (a file STC-48 writes), or another way |
| A screen needs a number the engine does not give | which number, where |
| A write outside the card's lane | the path and the reason |
| The moved menu has no room on some screen without a layout change the operator would notice | the screen, and two layouts |

## 3. Open flags

| Flag | State |
|---|---|
| The figure's look is judged by eye | E6.1 looks; the operator sees the alpha build; a change after that is a new card |
| `decisions.md` D-25 reads the chassis pause rule narrowly | lead's choice; the operator may overturn |
| The three cargo test commands were written, not run | E0.1 confirms them |
| YouTrack as the only board is still an experiment | the retrospective answers it (E7.2) |

## 4. Cross-bundle file-touch partition

**STC-48** (authored, not launched). Its book cards write `apps/desktop/src-tauri/src/character_hub.rs`,
`equipment_catalog.rs`, `spell_catalog.rs` and `docs/testing/test-inventory.tsv`
(`grep -rhno "apps/desktop[A-Za-z0-9_/.-]*\|docs/testing[A-Za-z0-9_/.-]*" docs/stc/stc-48-paizo-books-first-ten/ | sed 's/^[0-9]*://' | sort -u`,
run in the `tranche-48` tree). This package writes none of the three backend files. Its two backend cards write
`src/campaign/mod.rs`, `src/campaign/adventure_log.rs`, `apps/desktop/src-tauri/src/campaign_folder.rs` and
`apps/desktop/src-tauri/src/main.rs`; none is in that list.

**STC-47** (running). Measured on 2026-12-10: of the 365 files `tranche-47` changes against `develop`, 4 are files
this package also writes. Command:

```bash
git diff --name-only origin/develop...origin/tranche-47 | grep -E "^apps/desktop/src/(characterHub/(GearScreen|gearScreenModel|GearDetail|CharacterSheet|CharacterHubPage|sheetLayout|encumbranceTabModel|panels/SquareBlock)|layout/|campaign/|boundary/campaignFolder/|App.tsx)|^src/campaign/|^apps/desktop/src-tauri/src/(campaign_folder|main)\.rs|^apps/desktop/scripts/ui-smoke/spec.json|^docs/testing/test-inventory"
```

| Shared file | Rule |
|---|---|
| `apps/desktop/scripts/ui-smoke/spec.json` | both add or change rows; keep both; render again |
| `docs/testing/test-inventory.tsv`, `docs/testing/test-inventory.md` | both add rows; keep both; render again |
| `apps/desktop/src/characterHub/GearDetail.test.ts` | STC-47 changed it; a Lane G card that changes it rebases and keeps both changes |

The predicate of "also writes" is the path pattern in the command, which is this package's lane list
(`epic-breakdown.md §2`) as file prefixes; a new file a card makes is not in it. E0.1 runs the command again; the
package that merges second rebases.

## 5. Highest risk

Lane G is ten cards in a row on one screen. A fault in an early card (the place rule, the move rules) reaches every
later one. That is why E1.1 to E1.3 are pure functions with tests before any screen is drawn, and why E6.1 checks
every ruling again with a fresh reader.

## 6. Lead choices the operator may overturn

Each is marked **(lead)** in `decisions.md`. None changes a ruling; each fills a point the rulings left open.

| # | Choice | Where |
|---|---|---|
| 1 | The one-time move is held by the data, with no stored mark; a later import of loose items makes it run again | D-11 |
| 2 | The import keeps writing loose items; the one-time move catches them | D-12 |
| 3 | Each slotless line of the Pack note shows the item's own weight and, for a container, what it holds | D-13 |
| 4 | A container with no weight limit counts as the most room | D-9 |
| 5 | Each pushed-out item (ring, hands) goes where the incoming item came from | D-8 |
| 6 | A second click on a column reverses the sort; nested containers sort by level | D-13 |
| 7 | A failed one-time move shows the item as "Not packed" at the top of the Pack tab | `technical-design.md §2.6` |
| 8 | The collapsed stat line: state held while the app runs; short encumbrance word | D-14 |
| 9 | The moved menu's dropdown opens to the right | D-15 |
| 10 | Open campaign is disabled with no selection; no double-click to open | D-17 |
| 11 | The log pane goes below the list in a narrow window; Edit reads Done while the editor is open | D-18, D-20 |
| 12 | Delete removes the recap file only; attached pictures stay | D-21 |
| 13 | Two backend cards (E5.2, E5.3) are an exception to "frontend files only" | D-22 |
| 14 | Three lanes at once; the full check once at the end | D-23 |
| 15 | Saved rule-pack characters show in the home screen Load list (not behind the pack tile) | D-29 |
| 16 | Close on the pack build screen asks first; no draft is kept | D-29 |
| 17 | The pull from `develop` at go is a merge, not a rebase | D-30 |
