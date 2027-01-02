> **Package copy (STC-52, cycle 0).** This is the read-only scout's record `p3-p5-spells-app`, copied at package build on 2027-01-01.
> Its scripts are in `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/`. Every figure here is the scout's claim; `decisions.md` and `epic-breakdown.md` hold the figures the
> package author ran again. The name of another publisher's game is replaced by "the third built-in system", and its short folder word by
> `<t3>`; put the real folder word back before you run a command that holds `<t3>`. `<the tranche-52 worktree>` is the root of the
> worktree the scout read. The scout's proposed card names (A, B, C, S1, T1 ...) are not the package's card ids; see `card-plan.json`.

# Scout facts: P3 and P5 (whole-list casters in the app), ruling 13

Read at `tranche-52`, head `6e652fbbff3` (`git log -1 --oneline`). Reading only: no build, no test, no app start.
All paths are from the repo root. "Whole-list caster" = a class that prepares from its whole class spell list (druid,
cleric, ranger ...). "DTO" = the data record a desktop command returns to the screen.
Short names: `hub/` = `apps/desktop/src/characterHub/`, `tauri/` = `apps/desktop/src-tauri/src/`.

The ruling as changed on 2027-01-01 (intake, ruling 13): no picker for the day in the app; "In the UI we should list
all the known spells along with their descriptions". For a whole-list caster the lead reads "known" as every spell of
the class list at the spell levels the character can cast.

## 1. What the code does today

### 1a. At creation (P3)

- The picker model is `creationSpellDialog` (`hub/spellDialogModel.ts:127-205`). A class gets a picker only from a
  `*.spells_known.*` row or a `*book_size.*` row (lines 136-157). Every other class with a spells-per-day row becomes
  a `readOnly` sentence (lines 182-191). The hand-written set is line 49: cleric, druid, paladin, ranger, warpriest,
  shaman, antipaladin. Not on the set: "the engine does not state how many spells a ... knows yet".
- **Does the sentence show? Yes, but late and weak.** Two places in `hub/CreateCharacterForm.tsx`:
  1. In the dialog, in the grey 0.8rem notice line under the title (`:1413-1425`; drawn at
     `hub/TransferListDialog.tsx:333`). For a druid of level 1 the notice is: "This character knows no spells it picks
     at this level, so there is nothing to pick. Innate abilities are listed below. Druid knows every spell on its
     list. Spells per day: level 0: 3, level 1: ..." So it first says the character knows NO spells, then that it
     knows EVERY spell. It also names innate abilities when there are none.
  2. In the Spells box on the form (`:1405-1409`, 0.75rem, grey). It is there only AFTER the dialog was opened once:
     the load effect returns early while the dialog is closed and no spell is picked (`:573-576`), so `spellDialog`
     is null and the box has no text.
- Below the notice the dialog says "No spells to choose" (`hub/TransferListDialog.tsx`, the `grouped` branch), then
  an empty area up to 820 px high, then "Click an item to read its full description." That is the "list is empty" the
  operator saw.
- **Ranger, paladin, antipaladin below class level 4:** no per-day row, so no `readOnly` entry. The dialog says only
  "knows no spells it picks ... nothing to pick". No word that the class casts from level 4. (The engine's own rows
  decide this; read, not run.)
- The engine rows come from `draft_spell_options` (`tauri/character_hub.rs:2238-2279`), registered in
  `tauri/main.rs:95,474`. Callers: `apps/desktop/src/boundary/draftSpellOptions.ts`, then the form only.

### 1b. The Spells tab (P5), druid with no spell selections

`SpellsTab`, `hub/CharacterSheet.tsx:1023-1330`; model `hub/spellsTabModel.ts`.

- Rows come ONLY from the saved `spellsSelected` (`CharacterSheet.tsx:1135`). A druid gets none at creation:
  `src/rules_core/class_seeds.rs` seeds no spell for druid (the `"druid"` arm, second value `Vec::new()`).
- `spellLevelSections` (`spellsTabModel.ts:384-451`) still makes one section per castable level from the per-day rows.
  So the druid sees: an opening sentence "Spells this character knows, from the real spell catalog. Save DCs are not
  shown for this build yet." (wording depends on the snapshot), a note on levels, an "Add Spell" button, then the
  bare headings "Level 0 - Druid: 4 per day", "Level 1 - ..." with nothing under them. No message says why. "No spells
  selected yet." does not show, because the sections exist (`:1223-1226`).
- "Add Spell" offers the whole druid list at every level, and saves a pick as `Known`. Each row has a "Forget" button.
- **Warpriest exception:** it is seeded with "Light", Known and Prepared (`class_seeds.rs`, the `"warpriest"` arm).
  Its tab shows "Prepared - Warpriest". Ruling 13 says nothing is marked for the day in the app.
- The tab asks class lists for the classes of the held spells plus ONE routed class (`CharacterSheet.tsx:1085-1086`).
  The routed class is the wizard if held, else the FIRST held class (`hub/spellRoutingModel.ts`). A Fighter 1 / Druid
  5 is routed to fighter: the tab says "Fighter does not cast spells" and never asks for the druid list. The fix must
  ask for every class with a per-day row.

### 1c. Where "every spell of the class list at castable levels" comes from

Everything needed exists. No new data is needed for the list itself.

| Piece | Source |
|---|---|
| Castable levels | engine rows `class_chassis.<class>.total_spells_per_day.spell_level_<n>` / `class_spell.<class>.total_...` with value above 0. Screen reader: `castableSpellLevels(explanations, classId)`, `spellsTabModel.ts:330-334`. Print reader: `per_day_id`, `tauri/print/blocks/spells.rs`. Producer for every class, multiclass too: `explain_casting_blocks`, `src/rules_core/pilot_compute/spellcasting.rs:713-750` (fills what a class's own code does not ground) |
| The class list with levels | `class_spell_list_entries(class_id)`, `src/rules_core/rules_catalog/class_spell_levels.rs`; served by `list_class_spell_levels` (`tauri/class_spell_levels.rs:293`) |
| Description, school, components, book | `list_spells` (`tauri/spell_catalog.rs:1042-1069`, `:1176`), already loaded by the tab (`CharacterSheet.tsx:1060`). Join key = the spell key |

A druid of class level 11 has a base row for levels 0 to 6 (level 6: base 1): `grep -n "11 => " src/rules_core/pilot_compute/class_cleric.rs` in
`cleric_base_spells_per_day_table`, which the druid table calls.

### 1d. How many spells

Command, from the repo root: `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_class_list.py <class> <highest spell level>`.
It reads `data/rules_tables/class_spell_levels/STATIC_CLASS_SPELL_LISTS.json`, the list it names, and
`data/rules_tables/advanced_race_guide/class_spell_levels/ARG_CLASS_SPELL_LEVELS.json`, as the engine function does.
"Core" = how many of those are also in the Core Rulebook spell table.

| Arguments | Spells | Core | Per level from 0 |
|---|---|---|---|
| `druid 6` (class level 11) | **474** | 135 | 14, 89, 102, 95, 73, 56, 45 |
| `druid 1` (class level 1) | 103 | 33 | 14, 89 |
| `cleric 6` | 619 | 190 | 13, 107, 136, 113, 97, 91, 62 |
| `ranger 4` (all) | 264 | 51 | 0, 82, 82, 67, 33 |
| `shaman 6` | 373 | 183 | 17, 62, 71, 68, 67, 50, 38 |

Second count of the 474 with jq (same answer): unique names with level 6 or lower in `crb/druid_spell_list/DRUID_SPELL_LIST.json`
plus the `class:druid` row of the ARG file, `sort -u | wc -l`. The druid list is 547 spells at all levels.

Size of the text: all 474 are in a `SPELL_LIST.json` table and 473 have a description there; the 474 texts are about
299,000 characters, median 512, longest 3,297 (one-off python over `data/rules_tables/*/spell_list/SPELL_LIST.json`; not
saved as a script, so treat as an estimate). One spell has no text in the table: "Share Language (Communal)". The app serves text from the converted rules,
not from this table (`serve_description`, `spell_catalog.rs:474`), so the blank ones on screen can be others.

## 2. Cause

- **P3:** found. The model is right by the ruling of 2026-10-11, the message is wrong and hidden: (a) the notice opens
  with "knows no spells", (b) the box text waits for the first open, (c) a ranger below level 4 gets no class sentence,
  (d) the class set is hand-written.
- **P5:** found. The tab lists saved picks only; nothing derives the list for a class that needs no picks.
- Ruled out: missing class lists, missing descriptions, missing per-day rows for a non-human or multiclass druid
  (`explain_casting_blocks` covers them).

### Can the hand-written set be replaced by an engine fact?

**Not by a fact that exists today; yes by a small one.**

- `data/sheet_rules/core_rulebook/class/druid.json` carries `ClassType`, `Abb`, `SpellType`, `SpellStat`. No "knows whole
  list" fact. Fact names over all class records: `ClassType`, `Abb`, `SpellType`, `SpellStat`, `CreatureKitLevels`, `SPELLTYPE`
  (`grep -rhoE '"FactDeclare": ?\{"name": ?"[A-Za-z]+"' data/sheet_rules/*/class/*.json | sort | uniq -c`).
- The source HAS it. PCGen class lines say `KNOWNSPELLS:LEVEL=0|LEVEL=1|...`:
  `grep -rn "KNOWNSPELLS:LEVEL" "$PCGEN_CORPUS_ROOT/pathfinder" --include='*class*.lst'`. Classes with a level of 1 or more: adept,
  antipaladin, cleric, druid, paladin, ranger, shaman, warpriest, one monster's own class, and two classes of other publishers.
  With `LEVEL=0` only (all cantrips, not the whole list): magus, witch and the two vigilante casters.
- The converter reads the token and DROPS that form on purpose:
  `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs:2392-2398` ("`LEVEL=n` (the whole list) stays metadata").
  Its test pins that it adds no `#known_spell_` line (`:4780`); a new fact does not break that assert.
- So the set is already wrong: **adept** is missing. An adept reads "the engine does not state how many spells ...".
  The engine has adept per-day rows and a list (`class_casting_tables.rs`, `caster("adept", ... Known::None ...)`).
- Precedent for adding such a fact: `SpellStat` (commit `030f66d2b33`, data in `aca03c9253d`).

Two ways:
- **A. Record fact.** `KNOWNSPELLS` with any `LEVEL=n`, n >= 1, adds `FactDeclare { name: "KnowsWholeList", value: "true" }`. Regenerate
  with `cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --write`. `class_spell_levels.rs::corpus_class_facts` reads it beside
  `SpellType` and the DTO gets `knowsWholeList`. Right for a new book with no code change.
- **B. Derived.** Has a class list and per-day rows, no known row, no book row. No data change, but a class whose known
  table is merely missing would claim its whole list. That is a wrong claim on the sheet; today that case is told honestly.

Pick A. Fall back to B with a stated limit only if the regenerated diff touches more than class files and the token/generated stamps.

### Wizard and sorcerer paths, by reading only

- **Sorcerer: looks sound.** Quota = `class_chassis.sorcerer.spontaneous.spells_known.spell_level_<n>` (4 and 2 at level 1, pinned by
  `the_draft_spell_options_state_a_sorcerers_spells_known_per_level`, `character_hub.rs:13373`); spells from the class list at that level.
- **Wizard: looks sound.** Quota = 3 + Int at level 1 plus 2 per level, with nested bounds per spell level
  (`class_wizard_prepared_spellbook.rs`, `spellbook_size_rows`). The tab shows add/copy and "not castable yet".
- Small weak points, not in P3/P5: (1) quotas are checked only in the form (`spellQuotaOverruns`); the create command adds
  `selected_spells` with no count check (`character_hub.rs:2047-2054`). (2) Wizard, arcanist and warpriest always start with "Light"
  seeded; picking Light too appends it again (`apply_add_spell_selection` is a plain push). (3) A Fighter 1 / Sorcerer 1 cannot add
  sorcerer spells on the sheet: the routed class is fighter (see 1b). Point 3 is a real defect for multiclass casters.

### The druid sample

- It is the newest `.pcg` (`ls -t "$HOME"/workspace/outbox/codex/samples/*.pcg | head -1`): druid 11, undine, Wisdom 16, game mode
  `Pathfinder_RPG`.
- Import path: the `pcg_import` sidecar -> `codex_ingest::pcg_import::run` -> `map::convert` (`crates/codex-ingest/src/pcg_import/mod.rs`,
  `map.rs:255`), then `import_pcg_json` (`character_hub.rs:9950`).
- **Its own campaign line cannot stop the import.** `CAMPAIGN` is `KeyRule::Setting` (`map.rs:134`): noted, never looked up. `convert` refuses only a
  file with no PCGVERSION/CHARACTERNAME, or a Starfinder companion read alone. Both books-and-campaign names sit on one line
  (`A|CAMPAIGN:B`); harmless here, but the parity test's `file_books` (`pcg_import_parity_desktop.rs:569-572`) splits on lines only and would
  read one wrong book id from it.
- **Its 3 `SPELLNAME` lines (spell levels 7, 8, 9) are NOT on Codex's druid list and above what a druid 11 casts.** The druid's engine check
  reads only PREPARED spells (`class_druid_shaman.rs:1895`), so these KNOWN ones are kept under `class:druid`. Expected on the tab: a
  "Level not known" section, each "Not on the Druid spell list". Read from code, not run.
- They come from the feat Fey Spell Lore, which the character has. Its text
  (`data/sheet_rules/ultimate_intrigue/feat/fey_spell_lore.json`) adds 10 spells to the druid list, one per level 0 to 9. The engine does not apply it
  (the record has no `grants`). So for the sample the list of 474 misses 7 castable spells (levels 0 to 6): the right total is 481.

## 3. Every place a fix must reach

- Fact: `convert.rs` (`KNOWNSPELLS` arm + test), fact name const in `src/rules_core/sheet_rule.rs` (beside `SPELL_STAT_FACT`, `:655`), regenerated
  `data/sheet_rules/**` (expected about 8 class files plus `_tokens.json`/`GENERATED`; the run decides).
- DTO: `tauri/class_spell_levels.rs` (struct, `corpus_class_facts`, `build_class_spell_levels` two arms, tests) and its TypeScript twin
  `apps/desktop/src/boundary/loadClassSpellLevels.ts`. Every test that builds a `ClassSpellLevelsDto` by hand: `spellDialogModel.test.ts`,
  `spellsTabModel.test.ts`, `spellPickerOffering.test.ts`, `addSpellAffordanceModel.test.ts`. No command registration changes.
- Creation: `spellDialogModel.ts` (drop line 49, take the flag from `classLevels`), `CreateCharacterForm.tsx:573-605` (load at class choice, not
  at open) and `:1389-1425` (texts). A class with no per-day row yet needs its token asked too: `spellClassTokens` uses only per-day/known rows.
- Sheet screen: `spellsTabModel.ts` (new derived rows), `CharacterSheet.tsx` `SpellsTab` (ask for every casting class; rows with no "Forget", no
  "Known/Prepared" words; merge with saved picks, no double row). The header comment of `spellsTabModel.ts` must change too.
- Print: `tauri/print/blocks/spells.rs` `spells` and `spellbook` read `spells_selected` only, the same gap (P4, another scout). It must use the SAME
  fact and the same "per day above 0" rule. Put the fact reader where both can call it: `class_spell_levels.rs` is a sibling
  module of `print`, so a `pub(crate) fn knows_whole_list(class_id)` there serves both.
- Second readers that count spells: `known N of M` lines are not touched (a whole-list class has no M). Level-up, ledger and export read
  saved picks only; do NOT save the derived list into the character.
- Docs: `docs/architecture/desktop-app.md:158,193`; `docs/testing/test-inventory.tsv` if a test file is added;
  `apps/desktop/scripts/ui-smoke/spec.json` (no druid or cleric Spells row today:
  `grep -n '"sheet-spells' apps/desktop/scripts/ui-smoke/spec.json` lists wizard and psion rows).

## 4. Proposed work cards

Order: S1, then S2 and S3 at the same time. P4's print card needs S1.

### S1. The class record says "knows its whole list", and the app serves it
- Done when: `list_class_spell_levels` answers `knowsWholeList: true` for cleric, druid, paladin, ranger, warpriest, shaman, antipaladin AND adept;
  false for wizard, sorcerer, magus, witch, hunter, fighter (a unit test in `class_spell_levels.rs`), and
  `cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --check` exits 0.
- Owns: `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`, `src/rules_core/sheet_rule.rs` (one const), `data/sheet_rules/*/class/*.json` +
  stamps, `tauri/class_spell_levels.rs`, `boundary/loadClassSpellLevels.ts`, the four hand-built DTO tests if the field is required.
- Tests now (from `python3 scripts/affected_tests.py <files>`): desktop bin `class_spell_levels:: character_hub:: character_ledger:: pf1_adapter::
  print::blocks::print_pf_blocks:: tab_command_timing:: pcg_import_parity_desktop::`; `cargo test -p codex-ingest --lib -- pcgen_import::sheet_rule::convert::`;
  the 4 frontend tests `addSpellAffordanceModel spellDialogModel spellPickerOffering spellsTabModel`. For `convert.rs` + a class data file the picker
  names 74 test files and leaves 201 slow tests to the PR check. Run the picker again with the full list, `sheet_rule.rs` included.
- Must not touch: the converter version (unless a gate demands it), any other kind of record, `known_spell_lines`.
- Size: medium. Few lines, but a data regeneration that needs the pinned PCGen checkout and a wide test list.
- Parallel: not with any other card that edits `convert.rs` or regenerates `data/sheet_rules`.

### S2. Creation: a clear message for a whole-list caster (P3)
- Text, draft: "A druid can prepare any spell on the druid list. There is nothing to choose now. All of them are listed on the character's Spells
  tab and on the printed sheet." then the per-day line. Below the first casting level: "... from class level 4" only if the engine states it, else "no
  spells at this level yet".
- Done when: the message is in the Spells box as soon as the class is chosen, without opening the dialog; the dialog notice does not contain "knows
  no spells" for such a class, and does not name innate abilities when there are none; the same holds for cleric, ranger 1, ranger 4 and adept; a
  wizard and a sorcerer get the same picker as before; `WHOLE_LIST_CASTERS` is gone (`grep -rn WHOLE_LIST_CASTERS apps/desktop/src` is empty).
- Owns: `hub/spellDialogModel.ts`, `hub/spellDialogModel.test.ts`, `hub/CreateCharacterForm.tsx` (Spells part only).
- Tests now: `(cd apps/desktop && npm test -- src/characterHub/createLayout.test.ts src/characterHub/spellDialogModel.test.ts src/characterHub/spellPickerOffering.test.ts)`, plus
  `npm run typecheck`.
- Must not touch: quotas, `draft_spell_options`, the transfer dialog for feats and gear.
- Size: small.
- Parallel: **collides with P1 and P2** on `CreateCharacterForm.tsx`. Best: one agent does P1, P2 and S2 in order. Safe beside S3 and the print card.
- Cost to watch: loading at class choice runs the engine once more per change of class, race or score. The form already does this for its preview
  (`:610-612`). Ask only when a class is chosen.

### S3. The Spells tab lists every known spell of a whole-list caster (P5)
- Done when: for the imported druid sample the tab shows levels 0 to 6 with 14, 89, 102, 95, 73, 56, 45 spells (474, command in 1d), each with school,
  level, components and description, no "Prepared"/"Known" word and no "Forget" on a listed spell; a Fighter 1 / Druid 1 shows the druid list; a held pick that is on
  the list is shown once; a held pick off the list stays visible with "Forget"; a wizard's and a sorcerer's tab are unchanged.
  Model test with a small hand list; the 474 in a Rust test on `build_class_spell_levels` (levels 0 to 6 of `class:druid`); one ui-smoke row with a druid.
- Owns: `hub/spellsTabModel.ts`, `hub/spellsTabModel.test.ts`, `hub/CharacterSheet.tsx` (`SpellsTab` only), `apps/desktop/scripts/ui-smoke/spec.json`,
  `docs/architecture/desktop-app.md` (one line).
- Reuse: `castableSpellLevels`, `resolveSelectedSpellEntries` (feed it derived selections), `SpellFilterSelects` for level and school.
- Tests now: the picker's list for `spellsTabModel.ts CharacterSheet.tsx`: frontend `AbilitiesTab buildItemPickerConfig <thirdSystem>SheetModel featPickerHideUnmet
  rulesAndFeaturesSection sheetCampaignOpen sheetLayout sheetTabs spellPickerOffering spellsTabModel` (`.test.ts`, in `hub/`), and its two Rust groups
  (named only because their text mentions `CharacterSheet.tsx`).
- Must not touch: the saved character, `addSpellSelection`, the print.
- Size: medium: a small model change, but a long list, a merge rule and a screen row.
- Parallel: with S2 and the print card, yes. Not with another card on `CharacterSheet.tsx` or `spec.json` (any new screen test collides on `spec.json`; the
  lead should join those rows once).
- Check by eye or timer: 474 rows with about 300,000 characters in one tab. Not measured.

### S4 (only if the operator says yes to Q2). A feat that adds spells to the class list
- Fey Spell Lore's 10 spells join the druid list for a character who has the feat, in the tab and the print. Size: medium (no such mechanism exists;
  how many other records do this is not counted). Not parallel with S1.

Also for the lead's bug list, one small card: the routed class for "Add Spell" is the first held class, so Fighter / Sorcerer cannot add sorcerer
spells (`hub/spellRoutingModel.ts`). S3 touches the same screen part but not this file.

## 5. Questions only the operator can answer

- **Q1. How does a list of 474 spells open?** (a) All text open, in sections per spell level that fold, with the Level and School filters
  on top. (b) Names only; a click opens the text. (c) All text open, no folding. **Pick: (a)**: it keeps his words "along with their descriptions".
- **Q2. His druid has the feat Fey Spell Lore, which adds 10 spells to the druid list. Codex does not add them.** (a) Build it now (S4). (b) Next package;
  the 3 spells of the file stay visible as picks. (c) Never; the player adds them by hand with the override. **Pick: (b)**, the package ends on 2027-01-03.
- **Q3. Books.** The list holds every book: 474, of which 135 are in the Core Rulebook. (a) Keep all books. (b) Add a book filter on the tab. (c) Core first, the rest
  folded. **Pick: (a)** for STC-52; (b) is cheap later.

"Add Spell" on a whole-list caster needs no question: keep it only when the override is on, since every list spell is already shown.

## 6. Does not cover

- No app start, no screen seen, no test run, no import run. What the sample shows after import is read from code.
- The print path (P4) beyond the fact that it reads saved picks only.
- Whether each of the 474 has a description as SERVED by the app (converted rules); only the source tables were checked.
- Domain spells (a cleric's, or a druid's with a domain bond): they are not in the class list and not in the 474.
- Archetypes that change a class list, and any feat but Fey Spell Lore.
- The rule that a caster needs Wisdom 10 + spell level: the engine rows do not check it. The sample (Wisdom 16) meets it for level 6.
- Speed of the tab with 474 rows, and the engine cost of the earlier load at creation.
- Casters of other publishers' books, and Starfinder and the third built-in system characters.
- The affected-tests picker searches by name; a test that reads the code through another module is not in its list.
- The level-up screen's spell step was not read.
