---
title: STC-49 — technical design
artifact_type: technical-design
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — technical design

**Provenance, read this first.** Every "what exists" fact below was read by the lead from `tranche-49` at `2d30b76c08`
(= `origin/develop`) on 2026-12-10, with the command beside it. **Nothing was run or built.** The designs in §2 to §4
are the lead's reading of the code; a card that finds the code differs logs a `correction` and follows the code.
Paths are repo-relative. `src/` at the root is the Rust library; the frontend is `apps/desktop/src/`.

## 1. What exists

### 1.1 Gear

| Thing | Where | Fact and command |
|---|---|---|
| The gear screen | `apps/desktop/src/characterHub/GearScreen.tsx` | 722 lines (`wc -l`). One column: `SetPicker`, then a section per location. Used only by `CharacterSheet.tsx` (`grep -rln "GearScreen\|GearPanels" apps/desktop/src --include=*.tsx` → 2 files, itself and the sheet) |
| Its model | `apps/desktop/src/characterHub/gearScreenModel.ts`, test `gearScreenModel.test.ts` | 439 and 516 lines. Exports `WORN_SLOTS`, `gearScreenModel`, `moveTargets`, `doubleClickTarget`, `dropTarget`, `DRAG_FORMAT` (`grep -n "^export" …`) |
| Slot list | `WORN_SLOTS` | `awk '/WORN_SLOTS/,/^\]/' apps/desktop/src/characterHub/gearScreenModel.ts \| grep -c "slot:"` prints `21` today. CODEX-39 said 18 on 2026-12-09; **E2.1 lists the slots by name and uses the list, not either count** |
| A held row | `PlacedEquipmentCopyDto` in `apps/desktop/src/boundary/listHeldEquipment.ts` | has `slot` (`'none'` for an item that takes no slot), `location`, `copies`, `quantity`. **It has no kind or type field** |
| Where an item is | `LocationDto`, same file | five kinds: `slot`, `equipped` (worn, no slot), `carried` (loose), `notCarried`, `inside` (a container) |
| The move | `apps/desktop/src/boundary/moveEquipmentCopy.ts` → command `move_equipment_copy` | moves one copy or a stack to a `LocationDto`. Comes back `Blocked`, nothing saved, for a full slot, a wrong slot, a target that is not a container, or a cycle. **Capacity is not in that list** |
| A swap today | `doubleClickTarget` in the model | already returns `swapOut`: the slot's occupant goes to Carried first. This package changes where it goes (§2.3) |
| Drag | `DRAG_FORMAT`, `dropTarget` | the screen already drags rows onto location zones |
| Weights and loads | `GearContext`: `perItem`, `containerLoads` (`ContainerLoadDto` in `apps/desktop/src/boundary/loadSavedCharacterDetail.ts`: `contentsLbs`, `capacity`, `over`) | all from the engine |
| Past capacity | `ContainerLoadDto.over`; the override `ignoreContainerCapacity`; `overrideTag` on a tree item | a container can be over its capacity today; the screen warns |
| Item category | `EquipmentCatalogEntryDto.category` in `apps/desktop/src/boundary/loadEquipmentCatalog.ts` | the catalog has a category per record; a held row can be joined to it by `itemId` |
| Sets | `SetPicker` in `GearScreen.tsx`; `apps/desktop/src/boundary/equipmentSets.ts` | pick, new, rename, delete exist |

### 1.2 Sheet and navigation

| Thing | Where | Fact |
|---|---|---|
| The stat block | region `combatRow` of `SHEET_LAYOUT` in `apps/desktop/src/characterHub/sheetLayout.ts`; boxes `squareBlock` (`panels/SquareBlock.tsx`) and `combatStrip`; rendered in `CharacterSheet.tsx` | the four values are on the sheet from the engine: `hp`, `initiativeRow(engineRecords.explanations)`, the Armor Class tile, `describeEncumbrance(...).levelLabel` (`encumbranceTabModel.ts`) |
| A collapse pattern | `setLeftCollapsed` in `CharacterSheet.tsx` | the left rail already collapses |
| The menu | `apps/desktop/src/layout/AppMenu.tsx`, test `AppMenu.test.ts` | a sheet with a top bar puts it in the bar, left. `App.tsx` adds its own copy on screens without a bar: `<AppMenu items={[]} fixed />`, placed `{ position: 'fixed', right: 18, top: 18 }`, dropdown `right: 0` |
| Open → Cancel | `apps/desktop/src/characterHub/CharacterHubPage.tsx` | each sheet's `onOpen` does `setSheetReturnMode('load'); setMode('load')` (three copies: SF sheet, the third sheet kind, default sheet). The Load screen always gets `onCancel={() => setMode('landing')}`. The open character is still in the `sheet` state. No test file exists for this page |

### 1.3 Campaign

| Thing | Where | Fact |
|---|---|---|
| Campaign Manager screen | `apps/desktop/src/campaign/CampaignManagerScreen.tsx`, test `campaignManagerScreen.test.ts` | `<h2>Campaign Manager</h2>`; `OpenCampaignBanner` (an `ActionBanner` from `characterHub/LandingScreen.tsx`, art `CAMPAIGN_MANAGER_ART`, 100 px); bottom bar: New campaign…, Open folder…, Edit, Help, Cancel |
| Adventure Log tab | `apps/desktop/src/campaign/tabs/AdventureLogTab.tsx` (144 lines) | a full-width table (Session, In-game date, Author, Title), no column widths; the selected entry opens in `MdxMarkdownEditor` **below** the table; "+" adds |
| Its boundary | `apps/desktop/src/boundary/campaignFolder/adventureLog.ts` | `listAdventureLog`, `newAdventureLogEntry` only. **No delete.** `campaignFiles.ts` has read, write, stat, list: **no general delete** |
| Backend | `src/campaign/adventure_log.rs` (`list`, `new_entry`); commands in `apps/desktop/src-tauri/src/campaign_folder.rs`; registered in `apps/desktop/src-tauri/src/main.rs` | `delete_wiki_folder` is the house pattern for a delete command |
| `campaign.json` | `CampaignFolderSnapshot`: Rust in `src/campaign/mod.rs`, TypeScript in `apps/desktop/src/boundary/campaignFolder/types.ts` | fields: schema version, name, rule set id and label, description, members, created, updated. No option fields |
| The dialogs | `apps/desktop/src/campaign/EditCampaignScreen.tsx`, `CreateCampaignScreen.tsx` | save through `saveCampaignJson` |

## 2. Gear design

### 2.1 Place of an item (E1.1)

One pure function gives each held row exactly one **place**. The three tabs render from it; nothing else decides.

| Row's `location` | Place |
|---|---|
| `slot`, `equipped` | worn → Loadout |
| `inside` a container whose outermost container is worn or carried | pack → Pack |
| a container that is worn or carried | pack → it is a header on Pack (a worn backpack is also a worn row on Loadout; that is one item in one place, shown as a header where its contents are) |
| `notCarried`, or `inside` a container whose outermost container is `notCarried` | stash → Stash |
| `carried`, not a container, slotless wearable (§2.2) | loose wearable → the Loadout list, tag "Carried, not worn" (`decisions.md` D-10: it stays) |
| `carried`, anything else | **to move** → E3.4 moves it at once (§2.6) |

The Loadout **list** shows wearables from every place, each with a where-tag (`decisions.md` D-13). That is a second
view of the same item, not a second place.

### 2.2 Kind, and "slotless wearable" (E1.2)

- **Kind** ("type" column): joined in the frontend, from the catalog's `category` by `itemId`. E1.2 derives the list of
  categories the held items can have, with the command, and maps them to the broad kinds the operator named (weapon,
  armor, gear, magic item). An item the catalog does not hold (a `custom:` item) gets a kind the card names. **The lead
  did not derive this list.**
- **Slotless wearable:** a wearable is a row whose `slot` is not `'none'`, or a slotless wearable. The data must say
  which slotless items are wearable (a backpack, a belt pouch, a bandolier, a shirt) and which are not (a rope, a
  potion). E1.2 finds the rule the frontend can answer from data it already loads. Starting points: the catalog
  category; whether the row is a container (`isContainer`); the type tokens in `data/equipment_types.json` (which the
  backend reads; the frontend does not today). **If no data rule answers it, that is a `needs-todd` question, not a
  hand-made list.**

### 2.3 Move rules (E1.3)

Pure functions over the model; the screen calls the existing move command with what they return.

- **Wear** (D-5): the first free slot of the item's kind in `WORN_SLOTS` order; today's `doubleClickTarget` does this.
- **Swap** (D-6): the occupant moves to **the incoming row's own `location`** (its container, or `notCarried`), then the
  incoming item moves to the slot. Today the occupant goes to Carried; that changes. Order of calls: occupants out
  first, then the incoming item in. **If the second call comes back `Blocked` or fails, the screen moves the occupants
  back and shows the message; if a move back fails too, it says exactly what is where.** The held list is read again
  after every call; a `CopyKeyDto` is never reused across calls.
- **Ring** (D-7): first empty place; both in use → the screen asks which ring comes off.
- **Hands** (D-8): the places a wield needs are a rule of the engine (`slot_conflict` in `src/rules_core/body_slots.rs`:
  a two-handed weapon needs both hands; a shield needs the shield place and the off hand). The frontend mirrors that
  rule to know what to take off. A mirror can drift, so two things hold it: a test pins the mirror to each case the
  Rust rule has, and the final wear call still goes through the backend, which blocks if the mirror missed an occupant.
- **Most room** (D-9): among carried containers the item may go into (not itself, not inside itself), the one with the
  most weight left = capacity minus `contentsLbs`, both from `containerLoads`. No weight limit = the most room. A tie:
  the first in the screen's container order.
- **Over capacity** (D-6, D-9): the move command does not block on capacity (§1.1). After the move, the tag reads
  `ContainerLoadDto.over`; the screen does not work the weight out itself.

### 2.4 Loadout (E2.1 to E2.3)

- **Figure:** a new vector component, drawn in code. One dot per slot of `WORN_SLOTS`, the Ring with two. Dots carry a
  number; the slot table carries the same number, the slot's label, and the item's name or "Open". Hollow dot = open,
  filled = in use. The figure is one `svg` with a `viewBox`; it takes the height its box has, so it scales with the
  window. Only numbers are drawn on the figure, so no label text has to stay readable when it shrinks.
- **No page scroll:** the tab is a column that fills the height left under the sheet's bar; the list and the slot table
  scroll inside their own boxes.
- **Drag and no drag:** a drop anywhere on the figure wears the item (D-5). The same action runs from a button on the
  selected row and from Enter or a double-click (the existing `rowActivates` path).

### 2.5 Pack and Stash (E3.1 to E3.3)

- One table component for both tabs. Per container: a header (name, load, the over-capacity tag), then rows with
  weight, type, name. Sort state is per tab, applied inside each container and each nested level.
- The Pack note reads the engine: the sum of `perItem` weights for worn rows with a slot; one line per worn slotless
  row. It adds weights the engine gave; it works no rule out.
- The two icons are drop zones and buttons. They call the move rules of §2.3.

### 2.6 The one-time move (E3.4)

When the gear tabs open and the place function returns "to move" for any row: move each one (most room, else Stash),
then show a note that lists each item and where it went. The note can be closed; the items stay. Nothing is stored to
say it ran: after it, no row is "to move" (`decisions.md` D-11). A move that fails is named in the note with the
backend's message, and that item shows at the top of the Pack tab as "Not packed" until it is moved. That row group
exists only in this failure state **(lead)**.

## 3. Sheet and navigation design

- **Collapse (E4.1):** one list of the four values in one place (label, value source). The open block and the
  collapsed line both read it, and a test checks they agree for one character. The triangle is a real button with
  `aria-expanded`. The state lives above the sheet so it holds across characters while the app runs.
- **Menu (E4.2):** the `fixed` copy changes from `right: 18` to `left: 18`, and its dropdown from `right: 0` to
  `left: 0`. Then each screen that shows the fixed copy is checked for a heading or button under it; a screen that
  needs room gets it in the screen's own layout.
- **Cancel (E4.3):** a small pure function decides where Cancel goes, from "was a sheet open when Load was entered"
  and "does that character still exist". `CharacterHubPage.tsx` calls it. The earlier `sheetReturnMode` is kept while
  the Load screen is open from a sheet and restored on Cancel.
- **Rule-pack characters (E4.4):** the Load screen asks `packListCharacters` for each stored pack and shows those
  rows beside the others; one pure function builds the rows. Open sets the pack and the character to open, and the
  hub shows `PackBuildScreen`, which calls its own `open`. Close asks when an answer exists and no save was made. The
  saved list is loaded again after a save. No backend change.

## 4. Campaign design

- **Campaign Manager screen (E5.1):** the banner keeps its art and gradient and becomes a non-interactive element with
  the fixed text "Campaign Manager". The `h2` is removed. A fourth bar button, Open campaign, sits second.
- **Option (E5.2):** one boolean on `CampaignFolderSnapshot`, on both sides, named for what it does (show the in-game
  date column). Rust: `#[serde(default)]`, so a `campaign.json` without it opens with `false` = hidden. No schema
  version change. A check box in both dialogs. The Create dialog starts unchecked.
- **Delete (E5.3):** a library function in `src/campaign/adventure_log.rs` that deletes one entry by its path, and
  refuses any path that is not an entry of the Adventure Log folder of that campaign; a command in
  `campaign_folder.rs`; registered in `main.rs`; a boundary function in `adventureLog.ts`.
- **Adventure Log (E5.4):** two columns. Left: the toolbar (Add, Edit, Delete) and the list; the date column is
  narrow and present only when the option is on. Right: the pane. Read-only view = the recap's Markdown rendered with
  no editing; Edit swaps it for the existing `MdxMarkdownEditor`; Done swaps back. The shown entry is the selected one,
  or the first row.

## 5. Shared files

| File | Who writes it here | Rule |
|---|---|---|
| `docs/testing/test-inventory.tsv` and `.md` | every card that adds a test file | add the row; `python3 scripts/test_inventory.py render`; on a rebase keep both rows and render again; never merge the `.md` by hand |
| `apps/desktop/scripts/ui-smoke/spec.json`, `docs/testing/ui-smoke-inventory.md` | **E6.2 only** | cards list in their receipt the smoke rows their change breaks. Today 51 of 259 rows mention gear, campaign or menu ids (`python3 -c "import json,re;r=json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows'];print(sum(bool(re.search(r'gear-\|adventure-log\|campaign\|app-menu\|Open campaign',json.dumps(x))) for x in r),len(r))"`); the predicate is that text match, so it is a ceiling, not the count of rows that break |
| `apps/desktop/src/characterHub/CharacterSheet.tsx` | E1.1 (only where the gear screen is mounted), then E4.1 | E4.1 depends on E1.1; no other card writes it |

## 6. What this design does not cover

- No screen was rendered. Sizes, the smallest readable text and the look in both themes are proved by the cards.
- The move command's behaviour past capacity was read from its doc comment and from the existing smoke row name
  `sheet-gear-container-over-capacity`, not run.
- The catalog join's cost (how many records load, and when) was not measured; E1.2 measures it.
