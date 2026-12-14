# STC-49: independent check against every ruling (E6.1 = CODEX-72)

Checked at `origin/tranche-49` = `52371a15a0`, by an agent that built none of it. Sources: the 15 intake cards
(CODEX-39 to CODEX-52, CODEX-80) with all their comments, read from YouTrack on 2026-12-14; `decisions.md`; the code
and tests on the tranche. The check reads code and tests; it does not run the app. Why, and where the in-app checks
went: the last section.

Verdicts: **holds**, **does not hold** (each has a found card), **cannot tell** (with what would tell).

## How the rulings were counted

- A ruling is one rule a user can see in the app. Each product decision of `decisions.md` (D-3 to D-21, D-29) is split
  into the separate rules it states. The method rules are D-22 and D-27; they are checked on the diff.
- Two intake comments were not copied into `decisions.md`. They have their own rows (`I-` ids).
- The process decisions (D-1, D-2, D-23 to D-26, D-28, D-30, D-31) say how the run works. They make no rule about
  the app, so they have no row: 9 decisions.
- **Row count:** `awk -F'|' '/^\| (D|I)-/{n++} END{print n}' independent-check.md` = **72** (70 `D-` rows and 2
  `I-` rows).
- **Ruling count:** 72 = 70 rules split from 22 decisions + 2 intake comments, so there is one row per ruling. Of the
  31 decisions (`grep -c '^\*\*D-' decisions.md` = 31), 22 have rows: D-3 to D-21 (19), D-22, D-27 and D-29. Command:
  `awk -F'|' '/^\| D-/{split($2,a,"."); gsub(/ /,"",a[1]); s[a[1]]=1} END{for(k in s) n++; print n}'` = 22. The
  arithmetic: 31 - 9 process = 22.
- **Verdicts:** `awk -F'|' '/^\| (D|I)-/{gsub(/^ +| +$/,"",$4); c[$4]++} END{for(k in c) print c[k], k}' independent-check.md`:
  64 holds, 3 does not hold, 5 cannot tell (E6.1). After CODEX-109's in-app checks: 67 holds, 5 does not hold, 0 cannot
  tell (D-3.4 and D-3.5 do not hold, CODEX-116; D-3.6, D-11.1, D-15.1, D-15.2 hold).

## Rows

| Id | Ruling | Verdict | Evidence |
|---|---|---|---|
| D-3.1 | One gender-neutral line figure, vector art in the app; no copied art; the reference pictures not in the repo | holds | `LoadoutFigure.tsx` `OUTLINE`: one SVG path. `git ls-files \| grep -icE 'blueprint-reference\|reference-body\|reference-equipped'` = 0 |
| D-3.2 | Layout C: a numbered dot on each slot, matched to a slot-table row (number, slot, item or "Open"); no leader lines | holds | `loadoutSlots.ts` `FIGURE_DOTS`/`loadoutSlots`; `LoadoutSlotTable`; no line elements in `LoadoutFigure.tsx`; `loadoutSlots.test.ts` |
| D-3.3 | An open slot and a slot in use differ without colour alone | holds | the dot is hollow (`fill="none"`) or filled; the table says "Open" in italics; `data-state` open/in-use |
| D-3.4 | The whole figure is always visible; the page does not scroll; only lists scroll | **does not hold** | Seen in the app (CODEX-109, `f196d8f00c`, imported PF character, Gear tab, Loadout): holds only at 1920x1200 with the stat block collapsed. At 1920x1200 with the stat block open (the default) the figure is cut below the hips and the Gear tab's box scrolls; at 1280x1200 collapsed it is cut below the waist; at 1280x1200 open and at 1024x600 none of it is on screen. Cause: the board's and lists' least heights (10rem, 6rem, CODEX-106 pick A) under the money/weight/Market row and the tab, set and icon rows. **CODEX-116** |
| D-3.5 | In a small window the figure shrinks to fit; no minimum window size | **does not hold** | Code: the SVG `viewBox` with `height: 100%` in a flex board, no window minimum. Seen in the app (CODEX-109): at 1024x600 the figure does not shrink into view; the tab box scrolls and no part of the figure is on screen. Same cause as D-3.4. **CODEX-116**. Readability: row I-1 |
| D-3.6 | Light and dark themes both work | holds | Seen in the app (CODEX-109): the Gear tab in the dark theme and, after Options -> Appearance -> Light, in the light theme, at 1920x1200: the figure's lines, the hollow open dots and the filled in-use dots (1 Main hand, 5 Armor), the slot table and the "Open" text are all readable in both. Code uses theme variables only (`theme.css`) |
| D-4.1 | Three tabs: Loadout, Pack, Stash | holds | `gearPlaces.ts` `GEAR_TABS`; `gearPlaces.test.ts` |
| D-4.2 | An item is in one of three places; there is no "carried, in no container" | **does not hold** | The screen still puts items there: Enter or double-click on a worn row goes to `{kind:'carried'}` (`doubleClickTarget`; `gearScreenModel.test.ts:495`), and the Move to menu offers "Carried" (`moveTargets`). **CODEX-107** |
| D-4.3 | Loadout = worn or held; Pack = carried containers and their contents; Stash = everything else | holds | `gearPlaces`, `tabOfPlace`; `gearPlaces.test.ts`, `gearStash.test.ts` |
| D-5 | A dropped item picks its own slot; slot empty: wear it | holds | `figureDrop` in `GearScreen.tsx` (a drop anywhere on the figure) -> `wearPlan`; `gearMoves.test.ts`, `gearWear.test.ts` |
| D-6.1 | Slot in use: swap, no question | holds | `wearPlan`: occupants out, then the item on; no question except the ring |
| D-6.2 | The swapped-out item goes where the incoming item came from | holds | `wearPlan`: occupant `to: from` (the incoming row's location) |
| D-6.3 | If it does not fit there, it goes there anyway, tagged (over capacity) | holds | The backend has no container-capacity refusal on a move (`grep -n ignore_container_capacity apps/desktop/src-tauri/src/character_hub.rs`: a flag, no refusal). The tag is the engine's `over` (`gearIcons.ts` `overCapacity`) |
| D-7 | Ring: first empty place; both in use: ask which ring comes off; the only question | holds | `wearPlan` returns `ask`; the `gear-ring-question` dialog; `gearMoves.test.ts` |
| D-8 | Hands: everything in the way comes off, no question; a note names it; each follows D-6 | holds | `inTheWay` mirrors `slot_conflict`; the note reads "Took off X; moved to <place>" (`gearWear.ts`) |
| D-9.1 | Icons: pack and vault on Loadout, vault on Pack, pack on Stash | holds | `gearIcons.ts` `GEAR_ICONS`; `gearIcons.test.ts` |
| D-9.2 | Pack icon: the carried container with the most weight left; no weight limit counts as most | holds | `mostRoom`, `roomOf` (`Infinity` for no stated limit) |
| D-9.3 | Fits nowhere: goes into that container anyway, tagged (over capacity) | holds | `mostRoom` still names the container with the most left; the engine's `over` tags it |
| D-9.4 | No carried container: the pack icon is greyed out, with a short reason | holds | `packIconAction` -> disabled, "No carried container. Wear or carry a container first." |
| D-9.5 | Vault icon: the item goes to the Stash | holds | `vaultIconAction` -> `notCarried` |
| D-9.6 | Taking a worn item off is a move to one of the two icons | **does not hold** | Enter or double-click on a worn row moves it to Carried, not to an icon's place (`GearScreen.tsx` `activate`). **CODEX-107** |
| D-9.7 | Each icon is also a button acting on the selected item | holds | `iconButton` `onClick` -> `applyIcon(selectedRow)` |
| D-10.1 | Slotless wearables that are carried loose stay where they are | holds | `gearPlaces` `looseWearable`; `isSlotlessWearable` (every container counts: CODEX-56, `needs-todd`) |
| D-10.2 | Everything else moves: to the carried container with the most room, else to the Stash | holds | `oneTimeMoves`; `gearOneTimeMove.test.ts`; a carried slot item counts too (CODEX-64, `needs-todd`, pick A) |
| D-11.1 | Once, the first time the gear tabs open, with a note naming each item and where it went | holds | Seen in the app (CODEX-109, acceptance row 5): imported `crates/codex-ingest/tests/fixtures/pcg_stacks.pcg` ("Stack Tester"; Caltrops x100050 and Javelin x3 carried in no container; a worn Backpack). First Gear open: the note "Loose items were put away / Caltrops ×100050: moved to the Stash. / Javelin ×3: moved to the Stash." with a Close button; the Javelins now read "Stash · Not Carried"; carried weight 39 lb -> 33 lb. Stash, not the Backpack, because the engine gives the imported Backpack no container load (it is in the "not shown (outside demo corpus)" list), so the Pack icon reads "No carried container" and D-10's "else the Stash" applies. Close, then Weapons and Gear again: no note, nothing moved. Close the character, load it again, Gear: no note, nothing moved |
| D-11.2 | The note can be closed; the items stay moved | holds | `OneTimeMoveNote` Close only clears the lines |
| D-11.3 | "Once" is held by the data, not a stored mark | holds | No stored mark. After the move no row is "to move". But CODEX-107 makes the screen create loose items, and the note then shows again for an item the user just took off |
| D-12 | The import is not changed | holds | `git diff --name-only origin/develop...HEAD \| grep -i import` prints nothing |
| D-13.1 | Loadout list: only wearable items, from every place, by slot, no Carried/Not carried break, a where-tag on each row | holds | `loadoutList.ts`; `loadoutList.test.ts` |
| D-13.2 | Worn slotless items: extra rows at the end of the slot table, no dot | holds | `wornSlotless`; `LoadoutSlotTable` `extra` rows with no number |
| D-13.3 | Sets (pick, new, rename, delete) on the Loadout tab | holds | `SetPicker` shown only when `tab === 'loadout'` |
| D-13.4 | Pack table: equipped items not shown | holds | Worn rows have place `worn` and show on Loadout (`tabOfPlace`) |
| D-13.5 | Pack table: weight, then type, before the name | holds | `gearRow(..., columns)`: `pack-weight`, `pack-type`, then the label |
| D-13.6 | A click on weight, type or name sorts inside each container only; containers keep their order; a second click reverses, with an arrow; each level by itself | holds | `packTable`, `nextPackSort`; arrows ▲/▼; `gearPack.test.ts` |
| D-13.7 | Type = the broad kind (weapon, armor, gear, magic item), from the data | holds | `gearKind.ts` (the Market's rule; plus Custom and Unknown, never guessed); `gearKind.test.ts` |
| D-13.8 | Pack note: one total of worn slot items' weight; one line per worn slotless item, its weight and what it holds | holds | `packNote`; `gearPack.test.ts` |
| D-14.1 | A triangle collapses the stat block: down = open, left = collapsed; open by default | holds | `StatBlockToggle` ▾/◂; `statBlockOpen = true` at start |
| D-14.2 | Collapsed = one box, the name box's height and width, one line | holds | `NAME_BOX_STYLE` shared (height 3.4rem); both are full-width blocks of the centre column (`CharacterSheet.tsx` `centre`) |
| D-14.3 | The line: HP, Initiative, AC, Encumbrance, this character's real values, from the same source as the open block | holds | one `StatSources` feeds `SquareBlock`, `ArmorClassPanel` and `StatLine`; `statLine.test.ts` |
| D-14.4 | No conditions on the line | holds | `STAT_LINE` has four entries; no conditions |
| D-14.5 | No triangle on the Create screen | holds | `statLine.test.ts` `verifiesTheCreateScreenHasNoTriangle` |
| D-14.6 | The list of values in one place | holds | `STAT_LINE` |
| D-14.7 | (lead) Open/collapsed remembered while the app runs, open at each start; encumbrance short form ("Light") | holds | module `statBlockOpen`; `levelLabel.replace(/ Load$/, '')` |
| D-15.1 | The menu is at the top left on every screen | holds | Seen in the app (CODEX-109), ui-probe rect of "☰ Menu" on each screen: x 18, y 18 (fixed copy) on landing, Load, Create, the 7 catalogs (Equipment, Spell, Class Progression, Race Traits, Monster, Companion, Intelligent Item Components), DM toolkit, Campaign Manager, campaign create, campaign edit, the SF sheet ("SF Check Soldier"), the third system's sheet (its seeded starter character), pack build (Lantern Road, step 1); x 24, y 17-20, first in its bar, on the PF sheet and the campaign sheet. 19 screens. Also at 1024x600 on landing, Load, Create, Equipment catalog, Campaign Manager |
| D-15.2 | (lead) The dropdown opens to the right; the menu covers no heading and no button | holds | Seen in the app (CODEX-109): the dropdown's items start at the menu's left edge and extend right (landing: Options at x 19-179; PF sheet: Main menu ... Options at x 25-185). On each of the 19 screens of D-15.1 the menu's rect overlaps no other control's rect (ui-probe targets; script check, 0 overlaps on every screen), and on the screenshots no heading sits under it; closest are the SF and third-system sheets, whose name heading starts about 8 px right of the menu |
| D-16.1 | Menu -> Open -> Cancel goes back to the open character | holds | `loadCancelTarget`; `hubNavigation.test.ts` |
| D-16.2 | (lead) A character opened from a campaign still closes back to the campaign after Open and Cancel | holds | `onOpen` no longer sets `sheetReturnMode` (`CharacterHubPage.tsx`) |
| D-16.3 | (lead) The open character deleted on Load: Cancel goes to the main screen | holds | `loadCancelTarget`: not in rows -> `landing` |
| D-17.1 | The open button becomes a static "Campaign Manager" display in the same place; gradient and art stay | holds | `CampaignManagerDisplay`: no click, same art, tint and scrim; top of the detail column |
| D-17.2 | The "Campaign Manager" heading above the list goes away | holds | the `<h2>` was removed (`git diff origin/develop...HEAD -- apps/desktop/src/campaign/CampaignManagerScreen.tsx`) |
| D-17.3 | An Open campaign button between New campaign and Open folder; disabled with no selection; no double-click | holds | `CampaignActionBar`; `grep -n onDoubleClick CampaignManagerScreen.tsx` prints nothing |
| D-18.1 | A read-only pane to the right of the list; a click on an entry shows it | holds | `AdventureLogView` (`MDXEditor readOnly`); `pick` |
| D-18.2 | With no entry selected the pane shows the latest recap (the first row) | holds | `shownEntry`; `adventureLogModel.test.ts` |
| D-18.3 | (lead) In a narrow window the pane goes below the list | holds | `flexWrap: 'wrap'` with bases 20rem and 24rem |
| D-19.1 | The In-game date column is much smaller | holds | `columnStyle`: 6.5rem |
| D-19.2 | A per-campaign option saved in `campaign.json`, in the Create and Edit dialogs | holds | `show_adventure_log_date` in `src/campaign/mod.rs`; check boxes in both dialogs; `withDateOption` |
| D-19.3 | Hidden by default, for new campaigns and older ones | holds | `#[serde(default)]`; `NEW_CAMPAIGN_SHOW_DATE = false`; test `campaign_date_column_option_defaults_off_and_round_trips` |
| D-19.4 | (lead) The option hides the column only; the date stays in the file | holds | `adventureLogColumns` only; nothing writes recaps |
| D-20.1 | The "+" button goes away; Add, Edit, Delete instead | holds | `AdventureLogTab.tsx` toolbar |
| D-20.2 | Edit opens the editor in the pane; it reads Done; Done goes back | holds | `editButtonLabel`; `editing` swaps in `MdxMarkdownEditor` |
| D-20.3 | (lead) Edit and Delete act on the shown entry; disabled when the log is empty | holds | `disabled={!panePath}`, `disabled={!shown \|\| linked !== null}` |
| D-20.4 | (lead) Add keeps what "+" did | holds | the name and title form, Create, Cancel; the new entry opens in the editor |
| D-21.1 | Delete asks: "Are you sure? This will delete for all users." | holds | `ADVENTURE_LOG_DELETE_QUESTION`; `deleteShownEntry` |
| D-21.2 | (lead) Delete removes the recap file only; pictures stay | holds | `adventure_log::delete_entry` is one `fs::remove_file`; test `adventure_log_delete_command_removes_one_entry` |
| D-21.3 | (lead) After a delete the pane shows the latest recap left | holds | `setSelected(null)` and a re-list |
| D-22.1 | Frontend files, except E5.2 and E5.3's backend files | holds | `git diff --name-only origin/develop...HEAD \| grep '\.rs$'` = 8 files: the 4 named, plus one fixture line each in `folder.rs`, `maps.rs`, `migrate.rs`, `wiki.rs` (needed to compile; stated in the CODEX-69 receipt). None of the 8 is changed on any `stc48`/`tranche-48` remote branch |
| D-22.2 | No card writes `character_hub.rs`, `equipment_catalog.rs`, `spell_catalog.rs`; a swap is two calls of the existing move command | holds | `git diff --name-only origin/develop...HEAD \| grep -E 'character_hub.rs\|equipment_catalog.rs\|spell_catalog.rs'` prints nothing; `wearItem` calls `moveEquipmentCopy` |
| D-27.1 | No third-party game name except PF and SF; no package or tranche name in code, tests or file names | holds | `git diff origin/develop...HEAD \| python3 scripts/name_term_guard.py --scan-stdin`: 0 hits, exit 0. The bundle-tag grep of section 6.1: 0 lines |
| D-29.1 | (lead) Saved rule-pack characters show in the home Load list, with the pack's name, and open from there | holds | `PackCharacterRows`, `loadPackCharacterList`; `packCharacterList.test.ts` |
| D-29.2 | (lead) Close before the save asks "Close and lose this character?"; no draft | holds | `closeAfterAsking`, `mustAskBeforeClose`; Main menu too (CODEX-102) |
| I-1 | CODEX-41, Todd's small-window comment: labels stay readable when scaled (a smallest text size, tested) | **does not hold** | `LoadoutFigure.tsx` numbers at `fontSize={4.6}` of a 200-unit height. At the board's least (10rem = 160 px) that is 3.7 px; it reaches 6 px only at a 261 px board (arithmetic, not measured). No smallest size, no test. **CODEX-108** |
| I-2 | CODEX-49: the pane renders the recap's Markdown with the existing engine; Edit uses the existing `MdxMarkdownEditor`; no second editor | holds | `AdventureLogView` uses `MDXEditor` with `markdownPlugins` and `readOnly`; Edit mounts `MdxMarkdownEditor` |

## Found cards (every card this check raised)

| Card | Rows | What |
|---|---|---|
| CODEX-107 | D-4.2, D-9.6 (and D-11.3's note) | Enter or double-click on a worn item, and the Move to menu's "Carried", put an item carried in no container |
| CODEX-108 | I-1 | The figure's numbers drop below a readable size on a short board |
| CODEX-109 | D-3.4, D-3.6, D-11.1, D-15.1, D-15.2 | The in-app checks this card could not run; acceptance row 5 (the imported character) is among them. Done: results in the rows above |
| CODEX-116 | D-3.4, D-3.5 | Raised by CODEX-109: the figure is not wholly visible in the running app; the Gear tab's box scrolls (relates to CODEX-109, not CODEX-72) |

`search_issues` `Found in E6.1` returns these three. Each is subtask of CODEX-53, `Open`, on the board, and
relates to CODEX-72.

## Why the app was not run

Card E6.1 asks for three checks in the running app. Running it is a cargo build of the desktop crate
(`npx tauri dev`). `workflow-instruction.md` section 2.1 lets only E5.2, E5.3, E6.2 and the closure start cargo. Two
STC-48 cargo lanes were running on this machine. The `release-check` build folder is off limits (AGENTS.md). The
in-app checks went to CODEX-109, for the card that builds the app (E6.2). This is flagged `needs-todd` on CODEX-72,
with the options and the pick. The five "cannot tell" rows were CODEX-109's. Its in-app results now stand in those rows (and in D-3.5, which the app
contradicted); receipt: `artifacts/found/CODEX-109_cycle_receipt.md`.

## Does not cover

- What the operator thinks of the look (the alpha build).
- Any rendered pixel, except the rows CODEX-109 saw in the app (D-3.4, D-3.5, D-3.6, D-11.1, D-15.1, D-15.2). Every other "holds" is from code and the unit tests the cards added, read and not re-run here (the
  pull request check runs them; AGENTS.md rule 10).
- Rulings that change numbers on save (D-10, D-11) were not run on a real saved character.
- The process decisions (9, listed above) were not checked.
