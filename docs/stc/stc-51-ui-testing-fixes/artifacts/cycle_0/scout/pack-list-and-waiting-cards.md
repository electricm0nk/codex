# Scout record: the Load list, rule packs, and the waiting cards

Cycle 0 of STC-51, 2026-12-27. Read-only pass: no build, no test and no app was run. Each claim has a status
(proven, likely, guess) and its evidence. Line numbers are at `tranche-51` as cut from `origin/develop`.
Scope source: `docs/stc/stc-51-intake.md` (item 1, ruling 1, answer 5).

## Findings: item 1 (Load Character)

1. **Proven.** The Load screen builds two lists. Core rows come from `props.surface.rows` (the selected rule set's
   `list_saved_characters`). Pack rows come from a second effect that calls `loadPackCharacterList` once on mount, with
   no rule-set filter. Pack rows are drawn below the core rows in their own section with their own Open button. They
   never set `selectedId`, so no bar action reaches them.
   Evidence: `apps/desktop/src/characterHub/LoadCharacterScreen.tsx:341-342`, `:389-409`, `:285-313`, `:691`, `:714-747`.
2. **Proven.** Actions on the screen: select (with a preview), Load, Delete, Export, Clone, Import (Codex file or PCGen
   file), Restore starter characters, Cancel. No Print. Per row: select, Load, Delete, Export, Clone. List level: Import,
   Restore, Cancel. Evidence: `LoadCharacterScreen.tsx:715-747`, `:411`, `:418`, `:443`, `:472`, `:567`, `:519`, `:594`, `:612`.
3. **Proven.** Every per-row action goes to a core command that looks only under the characters root. A pack character
   is one file, `pack-characters/<id>.json`, so none of them can find it.
   Evidence: `apps/desktop/src-tauri/src/character_hub.rs:8312-8318`, `:8981`, `:9929-9935`, `:8394`;
   `apps/desktop/src-tauri/src/packs/character.rs:1-7`, `:26`, `:378-382`.
4. **Proven (hazard).** A pack row sent to the core Delete reports "Deleted" and removes nothing: `delete_character`
   returns `ok: true` when no folder exists at the id. A pack row needs its own delete command.
   Evidence: `character_hub.rs:8955-8960`; `LoadCharacterScreen.tsx:488-494`.
5. **Proven.** The pack commands are build_steps, new, apply_step, compute, save, load, list, sheet_inputs and print.
   There is no delete, clone, export or import for a pack character. Load and preview can use `pack_load_character`
   (it returns the character, its rows and errors).
   Evidence: `packs/character.rs:549-621`; `apps/desktop/src-tauri/src/main.rs:283-291`;
   `apps/desktop/src/packs/build/buildSteps.ts:110-163`; `crates/formula-sheet/src/rows.rs:29-34`.
6. **Proven.** Load for a pack row can keep the existing route (`onOpenPackCharacter` opens the pack screen; its Close
   returns to Load). `CharacterHubPage.tsx` needs no change. Evidence: `apps/desktop/src/characterHub/CharacterHubPage.tsx:172-182`, `:377-381`.
7. **Proven.** Core and pack rows are sorted and dated differently: core newest first with a date only; pack rows
   grouped by pack with date and time. One list needs one order and one format.
   Evidence: `apps/desktop/src/characterHub/buildCharacterHubListSurface.ts:22-27`, `:74-76`;
   `apps/desktop/src/packs/build/packCharacterList.ts:19-31`; `LoadCharacterScreen.tsx:303`; `packs/character.rs:473`.
8. **Proven.** The pack list is fetched once on mount, and the hub's reload re-lists core rows only. A pack Delete,
   Clone or Import will not show until the screen re-reads the list itself.
   Evidence: `LoadCharacterScreen.tsx:390-409`; `CharacterHubPage.tsx:121-132`.
9. **Proven.** Tests and docs that break or go stale when the section goes: `LoadCharacterScreen.test.ts:6`, `:100-120`;
   the screen-test row `pack-load-character-opens-pack-character` (`apps/desktop/scripts/ui-smoke/spec.json:6359`);
   `docs/architecture/desktop-app.md:207`, `:562`; `docs/architecture/rule-packs.md:177`; `docs/architecture/persistence.md:365`.

## Findings: ruling 1 (every place the code treats a pack apart)

Thirteen places and one non-difference. Level is the lead's three levels of ruling 1.

| # | Level | Place | Evidence | Status |
|---|---|---|---|---|
| 1 | 1 | Load screen: separate section, own Open, not selectable | `LoadCharacterScreen.tsx:285-313`, `:691`, `:714-747` | proven |
| 2 | 1 | Load screen: the pack list is a second fetch, once, no rule-set filter | `LoadCharacterScreen.tsx:389-409`; `packs/build/packCharacterList.ts:35-49` | proven |
| 3 | 1 | Preview pane and portrait are core only | `LoadCharacterScreen.tsx:67-151`, `:344-364` | proven |
| 4 | 1 | Delete, Export, Clone and Codex-file Import exist only as core commands | `character_hub.rs:2435`, `:8981`, `:9425`, `:9929` | proven |
| 5 | 2 | Nine separate `pack_*` commands beside the core ones | `main.rs:283-291` | proven |
| 6 | 2 | Own save store: one JSON file under `pack-characters/`, apart from the characters root | `packs/character.rs:1-7`, `:26`, `:410-422`; `character_hub.rs:8312-8318` | proven |
| 7 | 2 | The core list is per rule system through the adapter; a pack has its own per-pack list | `character_hub.rs:3037-3042`; `rule_system_adapter.rs:167`; `characterHubRuntime.ts:34-35`, `:101-107`; `packs/character.rs:452-476` | proven |
| 8 | 3 | Landing: a separate "Rule packs" tile list that opens the pack build screen | `LandingScreen.tsx:237-264`, `:302-305`, `:322`; `CharacterHubPage.tsx:162-167`, `:172-182`, `:386-409` | proven |
| 9 | 3 | The pack build screen keeps its own "Saved characters" list and its own saved screen | `packs/build/PackBuildScreen.tsx:145-148`, `:167-185`, `:187-204` | proven |
| 10 | 3 | The pack sheet view is its own component; Clone, Open and Campaign are missing on it | `packs/PackSheetTab.tsx:11`; `CharacterHubPage.tsx:320-352` against `:172-182` | proven |
| 11 | 3 | Own print path: `pack_print`, own layout or PDF-form fill, own controls | `packs/character.rs:480-542`, `:604-621`; `print/layout/pack.rs:52`; `packs/form.rs:377`; `print/mod.rs:226`, `:263`; `PackBuildScreen.tsx:206-309` | proven |
| 12 | engine | Pack characters are computed by the formula-sheet engine, core by `rules_core` | `packs/character.rs:317-366`; `crates/formula-sheet/src/rows.rs:416` | proven |
| 13 | 2 or 3 | Campaigns hold only core characters | `apps/desktop/src/campaign/charactersModel.ts:25-47`; `campaign/CampaignSheet.tsx:208`, `:365`; `CharacterHubPage.tsx:274` | likely |
| n/a | none | Settings, Packs manages packs and touches no character path: not a difference to fix | `settings/SettingsModal.tsx:5`, `:169`; `main.rs:261-282` | proven |

Level 1 adds four pack commands (delete, clone, export, import) beside the core ones. Two sets of commands is
consistent with level 1; one set is level 2 (`docs/stc/stc-51-intake.md:18-22`).

## Findings: CODEX-424 (book labels)

1. **Proven.** Hand-written label maps cover few of the books served. Equipment: 6 labels. Spells: 10 labels, and the
   book filter buttons come only from the 10-code order list, so the other served spell books cannot be filtered. Feats
   (two maps): 5 entries; an unmapped feat shows its raw variant name. Intelligent items: 2 entries.
   Evidence: `apps/desktop/src/equipmentCatalog/EquipmentCatalogScreen.tsx:26-40`;
   `apps/desktop/src/spellCatalog/SpellCatalogScreen.tsx:32`, `:62`, `:156-183`;
   `apps/desktop/src/characterHub/manageItems.ts:124`, `:140`; `apps/desktop/src/characterHub/itemPickerFilter.ts:204-210`;
   `apps/desktop/src/intelligentItemCatalog/IntelligentItemCatalogScreen.tsx:17-24`.
   Counts, as the scout ran them: `jq -r '.registry.equipment_catalog_book[]?.code' data/corpus/*/book.json | sort -u | wc -l` -> 132;
   the same with `spell_catalog_known_book` -> 88;
   `for f in data/corpus/*/book.json; do jq -r '.registry.rule_set_variant[]?.variant' "$f"; done | sort -u | awk 'END{print NR}'` -> 139.
2. **Proven.** The title each label needs is in the data: every `book.json` has a `campaign` field.
   `scripts/book_registry.py` already writes label blocks for two screens; its row renderer needs one added value
   (`{campaign}`) and a way to read an existing registry list under another block name. `--check` runs in
   `scripts/verify.sh`, so a generated block cannot go stale.
   Evidence: `jq -c '.campaign' data/corpus/core_rulebook/book.json`; `scripts/book_registry.py:44`, `:191-196`, `:234-244`; `scripts/verify.sh:834`.

## Findings: CODEX-143 (spiked gauntlet weight)

1. **Proven.** The engine fix already landed (commit `c8d16b51756`, 2026-12-16, CODEX-144): a carried gauntlet weighs
   0 lb beside a worn medium or heavy suit that is not a breastplate, pinned by an engine test.
   Evidence: `src/rules_core/encumbrance.rs:509`, `:535`, `:567-587`, test at `:1012-1031`;
   `git merge-base --is-ancestor c8d16b51756 HEAD` -> true.
2. **Proven.** Four of the card's five rows are right by the book: bloodrager, shifter, slayer and unchained barbarian
   wear breastplates (1 lb is correct). Only the fighter wears full plate.
   Evidence: `for c in bloodrager fighter shifter slayer unchained_barbarian; do grep -E '^pcg.gear' tests/fixtures/pcg_characters/$c/$c.values.txt | grep 'location=Equipped' | grep -i -E 'plate|breast'; done`.
3. **Likely.** The fighter row stays at 1 lb because of how the check measures: it resets every copy to
   selected-inactive before weighing, and the engine rule counts only equipped suits. The row was ruled on 2026-12-11,
   before the engine fix. Not measured: whether the sheet the player reads shows 0 lb.
   Evidence: `crates/codex-ingest/tests/pcg_import_parity.rs:385-405` (line 392); `encumbrance.rs:577`;
   `git log --format='%h %ad %s' --date=short -S "fighter	gear.gauntlet_spiked@carried.weight" -- scripts/oracle_harness/pcg_import_parity/explained.tsv` -> `1f952d604f2` 2026-12-11.

## Findings: CODEX-135 (pack sheet marks)

**Proven.** The form can fill only named form fields, through three map shapes (fields, widgets, groups). The checker
refuses an entry that names a field the form lacks, so the map cannot draw at a page position. The task is additive:
a `marks` shape in the schema, drawing in the form fill, a checker rule for a position off the page, the rules version
from (1,1) to (1,2) with a versions row, and the example form.
Evidence: `apps/desktop/src-tauri/src/packs/form.rs:368-377`, `:406`, `:423`; `crates/codex-pack/src/lib.rs:43`, `:355`,
`:662`, `:1113`, `:2099-2127`; `docs/packs/schema/form.schema.json:6`, `:21`, `:46`; `docs/packs/versions.md:1`, `:16`;
`scripts/build_example_form.py:2`, `:108`; `scripts/tests/test_pack_example.py:66-90`.

## The three cards on the board

**Proven.** None has a comment. CODEX-424: Submitted Bug, tag `STC-50-todo`. CODEX-143: Submitted Bug, no tag.
CODEX-135: Open Feature, tag `next-package-intake`. Evidence: the YouTrack issue read of each card (comment count 0).

## Intake corrections

1. Answer 5 and the waiting-cards table describe CODEX-143 as an open engine fault. The engine rule landed; of the 5
   rows only the fighter is open, and its likely cause is the check, not the engine.
2. CODEX-424's description counts "132 other codes" and "88 more": its own commands count totals. 132 equipment codes
   in all (126 without a label), 88 spell codes in all (78 without), 139 variant values against 5 feat labels. It names
   3 label surfaces; there are 5. The spell filter cannot filter most served books, which is more than a label fault.
3. Ruling 1 names three kinds of difference (screens, engine, print path). The code shows two more: the save store
   and the commands. Campaigns are core only too (likely). The engine split is in none of the three offered levels.

## Unknowns

- Not ruled: does a pack character in the one list follow the landing's rule-set selection? Core rows do
  (`characterHubRuntime.ts:101-107`); pack rows show under every rule set today.
- Not ruled: do the two other built-in rule systems count as "packs" under ruling 1? They share the core list and
  commands, but each has its own sheet (`CharacterHubPage.tsx:284-318`).
- Not measured: whether the desktop sheet already shows the fighter fixture's gauntlet at 0 lb.
- Does a pack character need a portrait at level 1? Core keeps one per character folder; a pack character has none.
