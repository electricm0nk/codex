---
title: STC-51 — every place the code treats a rule pack apart from core
artifact_type: pack-differences
bundle_id: STC-51
date: 2026-12-27
---

# Every place the code treats a rule-pack character apart from a core character

Made by card E3.3 (CODEX-453) for ruling 1 (`decisions.md` D-1: all pack differences are fixed in the long run;
depth "level 1 for now"). The later package starts from the rows marked "later" below.

Levels (`decisions.md` D-1): **1** one list, every action on it works for a pack row; **2** also one save store and
one set of commands; **3** also one build screen and one print path; **engine** the formula-sheet engine against
`rules_core`, which none of the three levels covers.

Line numbers are at `origin/tranche-51` head 987d0062efc and were re-read in the files on 2026-12-27 (each cited line
opens the named function, constant or element; a card that edits the file moves them). Source record:
`docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/pack-list-and-waiting-cards.md`.

## The places

| # | Level | Place | File and line | STC-51 closes it? | Status |
|---|---|---|---|---|---|
| 1 | 1 | Load screen: pack rows in their own section, own Open button, not selectable | `apps/desktop/src/characterHub/LoadCharacterScreen.tsx:285`, `:691`, `:714` | Yes: E3.1 (CODEX-451) | proven |
| 2 | 1 | Load screen: the pack list is a second fetch, once on mount, no refresh after a change, other sort order and date format | `apps/desktop/src/characterHub/LoadCharacterScreen.tsx:389`; `apps/desktop/src/packs/build/packCharacterList.ts:35` | Yes: E3.1 (CODEX-451) | proven |
| 3 | 1 | Preview pane and portrait read the core character only | `apps/desktop/src/characterHub/LoadCharacterScreen.tsx:67`, `:344` | Preview: yes, E3.1 (CODEX-451). Portrait for a pack row: no, later (operator: "Later package") | proven |
| 4 | 1 | Delete, Export, Clone and Codex-file Import exist only as core commands; core Delete reports ok for a pack id | `apps/desktop/src-tauri/src/character_hub.rs:2435`, `:8981` (hazard `:8955`), `:9425`, `:9929` | Yes: Delete by E3.1 (CODEX-451); Clone, Export, Import by E3.2 (CODEX-452) | proven |
| 5 | 2 | Nine `pack_*` commands registered beside the core ones | `apps/desktop/src-tauri/src/main.rs:283` | No: E3.1 and E3.2 add four more beside them; one set of commands is later | proven |
| 6 | 2 | Own save store: one JSON file under `pack-characters/`, apart from the characters root | `apps/desktop/src-tauri/src/packs/character.rs:1`, `:26`, `:410`; `apps/desktop/src-tauri/src/character_hub.rs:8312` | No, later | proven |
| 7 | 2 | The core list is per rule system through the adapter; a pack has its own per-pack list | `apps/desktop/src-tauri/src/character_hub.rs:3037`; `apps/desktop/src-tauri/src/rule_system_adapter.rs:167`; `apps/desktop/src/characterHub/characterHubRuntime.ts:34`, `:101`; `apps/desktop/src-tauri/src/packs/character.rs:452` | No, later (the rows already show under every rule set, Q-7) | proven |
| 8 | 3 | Landing: a separate "Rule packs" tile list that opens the pack build screen | `apps/desktop/src/characterHub/LandingScreen.tsx:237`, `:322`; `apps/desktop/src/characterHub/CharacterHubPage.tsx:162`, `:172`, `:386` | No, later | proven |
| 9 | 3 | The pack build screen keeps its own "Saved characters" list and its own saved screen | `apps/desktop/src/packs/build/PackBuildScreen.tsx:145`, `:148` | No, later | proven |
| 10 | 3 | The pack sheet view is its own component; Clone, Open and Campaign are missing on it | `apps/desktop/src/packs/PackSheetTab.tsx:11`; `apps/desktop/src/characterHub/CharacterHubPage.tsx:320` against `:172` | No, later | proven |
| 11 | 3 | Own print path: `pack_print`, its own layout or PDF-form fill, its own controls | `apps/desktop/src-tauri/src/packs/character.rs:480`, `:604`; `apps/desktop/src-tauri/src/print/layout/pack.rs:52`; `apps/desktop/src-tauri/src/packs/form.rs:377`; `apps/desktop/src-tauri/src/print/mod.rs:226`, `:263`; `apps/desktop/src/packs/build/PackBuildScreen.tsx:206` | No, later. E6.3 (CODEX-135) adds marks to the pack form fill; it does not join the print paths | proven |
| 12 | engine | Pack characters are computed by the formula-sheet engine, core characters by `rules_core` | `apps/desktop/src-tauri/src/packs/character.rs:317`; `crates/formula-sheet/src/rows.rs:416` | No, later; in none of the three levels | proven |
| 13 | 2 or 3 | Campaigns hold only core characters: every campaign command reads and writes under the characters root, and no campaign code names a pack | `apps/desktop/src-tauri/src/campaign_folder.rs:886`, `:901`, `:912`; `apps/desktop/src/campaign/charactersModel.ts:25`; `apps/desktop/src/campaign/CampaignSheet.tsx:208` | No, later | proven (see Proofs) |

Not a difference: Settings, Packs manages stored packs and touches no character path
(`apps/desktop/src/settings/SettingsModal.tsx:5`, `apps/desktop/src-tauri/src/main.rs:261`).

## Figures

- Places in the scout record: `awk '/^\| [0-9]+ \|/{n++} END{print n}' docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/pack-list-and-waiting-cards.md` prints 13, and this page's table holds the same 13:
  `awk '/^\| [0-9]+ \|/{n++} END{print n}' docs/stc/stc-51-ui-testing-fixes/pack-differences.md` prints 13 (denominator: table rows; the Settings line is outside the table).
- By level: 4 at level 1 (rows 1 to 4), 3 at level 2 (rows 5 to 7), 4 at level 3 (rows 8 to 11), 1 engine (row 12), 1 at level 2 or 3 (row 13): 4+3+4+1+1 = 13.
- STC-51 closes rows 1, 2 and 4 in full and row 3 in part (the preview, not the portrait). It closes none of rows 5 to 13.

## Proofs and what they do not cover

- Row 13 was "likely" in the scout. Two negative reads close it: `grep -n -i 'pack' apps/desktop/src-tauri/src/campaign_folder.rs` prints nothing,
  and `grep -rn -i 'pack' apps/desktop/src/campaign apps/desktop/src/boundary/campaignFolder` prints nothing (checked with `grep -rln`, no file listed).
  `campaign_folder.rs:886` returns the characters root for every campaign read and write. This proves campaigns have no code path to a pack
  character today; it does not prove what a later package must change to add one (the backup format in `codex::campaign` was not read).
- Rows 1 to 12 are the scout's readings, each cited line re-opened in the tree on 2026-12-27; no app was run. The page lists places found by
  reading for the words pack, `pack_` and `pack-characters`; a difference that never names a pack (a core rule that quietly assumes a core save
  shape) would not be on it.
- Whether the two other built-in rule systems count as packs under ruling 1 is not ruled (scout, Unknowns); they share the core list and are not on this page.
