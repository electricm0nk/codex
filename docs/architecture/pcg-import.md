# `.pcg` character import

> Last verified: **2026-12-13 against `tranche-47` (`d1284d48a1`, STC-47 E7.3; every added line checked in the code by the claims critic)** for §"Import Errors and
> the report", §"A companion file", §"A creature race", the copies-per-place note and the two changed bullets of
> §"What it does not import". The code is unchanged from there to `3dc9117b4c`, the head merged into `tranche-47` (`git diff --name-only 983a4e832f 3dc9117b4c -- src crates apps` prints 0 lines).
> The rest is as before.

`pcg_import <file.pcg> --out <character.json> [--data-root <dir>]` (`crates/codex-ingest/src/bin/pcg_import.rs`)
converts a PCGen 6 character to the JSON the app's `import_character` reads. The app never parses a
`.pcg` (`decisions.md` §20 of SD-39); it runs this binary as a sidecar. `--data-root` is the directory
holding `data/`: a packaged app passes its resource directory.

## The file it writes

| Field | Read by |
|---|---|
| `displayLabel`, `characterInput` | `import_character`, as `ImportedCharacterFileDto` |
| `gameSystem` | the envelope's game system (`ImportedCharacterFileDto.gameSystem`): `starfinder-1e` for a `GAMEMODE:Starfinder` file, which computes through `sf_adapter::compute_sheet`; else Pathfinder |
| `bio` | `bio.json` (`CharacterBioDto`), by `import_character`, as an export's; `bio.notes` holds the Notes block (below) |
| `money.totalCopper` | `money.json`, by `import_character`, as an export's; nothing written at 0 |
| `custom.feats`, `custom.equipment`, `custom.spells`, `custom.grants` | `custom.json` (`CharacterCustomDto`); a line whose item Codex has no record of is a Create item in `custom.equipment` |
| `hitPoints` | `hit_points.json`: each level's `HITPOINTS`, when the file states every level's |
| `equipmentSets` | `equipment_sets.json` (`equipment_sets::save`): the imported `EQUIPSET` tree as one set, one stack per place a line is in, with its pieces |
| `report` | shown to the player: one line per line of the file, plus each row the file did not hold |

`import_pcg` (`character_hub.rs`) runs the sidecar and passes its JSON to `import_pcg_json`, which first
writes each line's material, masterwork and special-ability eqmods as a Buy Custom build on its selection
(`custom_equipment_quote`; a build it refuses keeps its `+n` and is a `### Custom parts not applied` line
in Notes), sets each Create item's worn, slot or left-behind state from the set, then saves through
`import_character_from_json` and writes `bio.json` and `equipment_sets.json` after it, so the Default
migration never runs on an import. Every import is a new character: a refused or failed import removes
the fresh character's directory.

**The Notes block.** Everything the import could not map is still imported and listed in `bio.notes`
under `## Imported from PCGen (<file>, <date>)`, one `###` heading per kind: an unknown key, a class or race
Codex lacks, an item with no Codex record (held as a Create item), a `QUANTITY:0` line (not held:
`<item>: 0 copies in the file`), an eqmod or `DATA` property kept as text, a line kept as a custom feat.

**Copies per place.** `EQUIPSET` lines are read first (`read_equipment_sets`, `map.rs`): each entry of the set
`CALCEQUIPSET` names is matched to the `EQUIPNAME` line it names and takes up to that line's pieces; what no entry
places is Not Carried (Carried in a file with no set). One line in two places is two stacks. An entry that states
more than its line holds (`QUANTITY:2.0` on a line of `QUANTITY:1.0`) places the line's pieces, never more: PCGen
prints the entry's count, Codex keeps the line's. A slotless worn item (an ioun stone) lands as Equipped and takes
no body slot, with no limit on how many are worn (`body_slots::slot_conflict` asks nothing of `BodySlot::None`).

## Import Errors and the report (STC-47)

An import saves even when the engine refuses part of it. `import_pcg_json` calls `import_character_from_json`
in a loop: while the answer is `Blocked`, `leave_out_what_the_engine_refuses` takes out every spell, feat,
trait, item or choice pick a claim-blocking diagnostic names, and writes one `<kind> <id>: <the engine's words>`
line each. A diagnostic names an id when it quotes it, or, for an id with a `:`, when the id stands alone
(`refusal_names`). A class level is never taken out. Every copy of a named item goes, from the equipment sets
too. The loop stops when the character computes or when no refusal names anything; a character that still does
not compute is removed, as before.

- **Where the lines go.** `add_import_errors` puts them under the notes' `## Import Errors` heading after the
  import's last `## Imported from PCGen (` heading (`import_block_start`); it joins the section the converter
  wrote (a companion its master cannot take, below), else it adds one. A heading of the same name in the
  player's own notes, before that point, is never read. The report's `importErrors` field is the same lines
  (`import_error_lines`).
- **The load screen.** A saved import with errors reads `Imported "<name>" with N errors (see Import Errors in
  its notes).` (`pcgImportedStatus`, `LoadCharacterScreen.tsx`), and the report panel lists them under Import
  Errors.
- **The report prompt.** After a saved import with errors, the screen asks `import_report_preview`
  (`report_api.rs`) for the exact text it would send and shows it in a prompt. The text has a fixed title
  (`PCGen import errors`), the PCGen version only when it reads as one (at most 32 characters, a digit first,
  only letters, digits and dots), and one line per error. It is cut with `- and N more` so that the body plus
  the diagnostics `send_report_to` appends stays within `MAX_BODY_BYTES` (8 KiB), counted in bytes. A line
  about a player-made item reads only `item: your own item, left out`. Yes sends it once as an anonymous bug
  report (`sendImportReport`, `reportRoute.ts`); No sends nothing.

## A companion file (STC-47)

`pcg_import::run` (`mod.rs`) reads the file a companion's `MASTER` line names (`FILE:`), from the companion's
own folder (`companion_master_file`). When that file is there, `convert_onto_master` imports the master, and
saves each of the companion's non-feat `ABILITY` picks as the master's choice for the companion's chooser
(`companion_pick`: an option a companion mod also offers goes under that mod). One `mapped` report line is
written per pick, and a `### <kind> <name> (<file>)` note lists what was taken. A master that holds no rule
granting a follower of that kind (`holds_a_follower`, `Fact::CompanionSlots`) takes nothing, and the companion
is listed under `## Import Errors`. With the master's file absent, the companion is converted alone. There it is
a character only when the SF engine computes it as one, and otherwise it is refused by name.

## A creature race (STC-47)

A race with no Create record is kept as `race:<the file's race name, lower case>`. For a PF file, the importer adds the ability adjustments
of the race's creature record and of the racial-traits rows it grants (`add_creature_adjustments`, which reads
`creature_ability_adjustments`), and the race's note says they were applied. A class name with no Codex record
counts as a held class when the character holds it under `class:<name>`: a creature's racial class
(`held_class_of`). So each level's saved hit points are kept for that class too (`hit_points`). What the engine
does with the race (racial hit dice as class levels, the casting it grants, its size) is in
[rules-engine.md](./rules-engine.md) §3g.

## How it ships

`apps/desktop/src-tauri/tauri.sidecar.json` names `binaries/pcg_import` as `bundle.externalBin`, and is passed
with `--config` only at bundling, because `tauri-build` fails on an absent `externalBin`. Each publish job in
`.github/workflows/publish-tester-release.yml` builds the binary and copies it to
`apps/desktop/src-tauri/binaries/pcg_import-<target triple>` first. An install holds it beside the app under
its bare name, which is where `import_pcg` looks; a dev run finds it there when the root workspace built into
the same `CARGO_TARGET_DIR`, and a missing one is a named error. `--data-root` is `codex_repo_root()`, the
directory the app itself reads `data/` from.

## What the engine makes it add

The app saves a character only when the rules engine computes it. These rows are in no PCGen file, and
each carries an `added` report line:

- The `power_attack` row. No item is added: a character computes with nothing worn or wielded.
- On a Fighter, `choice:fighter_bonus_feat` and the Weapon Focus it picks (`feat:weapon_focus`, unless the
  file holds it); a character with no Fighter level is given no Weapon Focus.
- On a Human, `choice:human_ability_bonus` for the floating +2, which the score is saved without.
- Each class's default picks from `class_seeds::canonical_seeds_for`. PCGen's own school or bloodline is
  not read into them. A `DOMAIN` line is its class's domain pick in place of the default one; a domain
  the class's chooser does not offer is a custom feat.

A spell the engine's class list refuses (`class_spell.*`) would refuse the character, so it is a custom spell.

A Starfinder file's gear costs what its lines say. The engine prices a held record once per selection, so
what no record prices is one `market.priced_item` row each (`<credits>;<label>`, read by
`sf_loadout::build_from_input` into Credits spent): a Create item's own `COST` times its pieces (a
configured Computer, the `Credit` and `Cred Stick` lines), and a record's price for each piece of a stack
past the first. The file's `MONEY` stays the credits remaining (`market.credits_adjustment`).

## What it does not import

- A file with no `PCGVERSION` or `CHARACTERNAME` line (PCGen 5 and older) is refused by name, exit 1.
- A class or race Codex has no record of is a custom feat and is named in `report.unmappedClasses` or
  `report.unmappedRace`. The file still converts; `import_character` then returns the engine's refusal,
  and `import_pcg_json` leaves out what that refusal names (§"Import Errors and the report"). PCGen's test
  characters and its Modern files are this case. A creature race is not: see §"A creature race".
- An eqmod Buy Custom has no option for is a `properties` line on the copy, a report warning and a
  Notes line; the item still imports with its other properties.
- A companion file (a `MASTER` line, such as a mechanic's drone) read without its master's file beside it
  is refused by name, unless the SF engine computes it alone; with the master's file there, it imports onto
  the master (§"A companion file").
- An alternate racial trait is a custom feat, with one exception: a gnome's `Gnome Knowledge Selection`
  line is the Academician racial trait (+2 on one Knowledge skill, Advanced Race Guide p.32), with its
  `APPLIEDTO` skill as the trait's pick, unless the file names the Explorer trait or the Traveler Gnome
  subtype (Explorer asks for a Knowledge skill too). The +2 is in that skill's total, on the sheet and
  on the print, with the trait named (`feat_skill_bonuses_with_picks`). PCGen prints no +2 here.
- A character trait is a selected trait when the engine
  holds it (`Trait ~ <name>`, or the older `<name> ~ Trait`), with its `APPLIEDTO` skill as the trait's
  pick; one the engine does not hold is a custom feat. A trait the engine holds only as a converted record
  (no row of `trait_effects`' tables) is held and its pick saved, but its skill bonus is not in the skill
  totals: the engine's skill fold reads the tables only.
- A template line is no record when the package holds a template of its label or the name is PCGen's
  bookkeeping (`Creature with Class Levels`, `Race Bonus Language ~ ...`); a template held only under a
  neutral label, and any other name, is a custom feat.

## Key mapping

The table is `MAPPING` in `crates/codex-ingest/src/pcg_import/map.rs`, printed here word for word; the test
`pcg_import_fixtures_the_mapping_doc_lists_every_key` fails when the two differ. A key not in the table
becomes a custom feat and is named in `report.unknownKeys`. `GAMEMODE` is reported, and also picks the
catalog: `Starfinder` reads Starfinder records (`Catalog::for_game_mode`).

| `.pcg` key | Outcome | Goes to |
|---|---|---|
| `CLASS` | mapped | classLevels |
| `RACE` | mapped | raceId |
| `STAT` | mapped | abilityScores, plus the race's adjustments |
| `ABILITY` | mapped | CATEGORY:FEAT to selectedFeats + a target choice; a Favored Class Bonus taken as hit points or skill ranks to custom.grants and skillAllocations; a trait (`Trait ~ <name>`) to selectedTraits + its APPLIEDTO skill pick; Favored Class to the favored-class choice; a gnome's Gnome Knowledge Selection to the Academician racial trait + its APPLIEDTO skill pick; Region of Origin to the biography's Region line; a GM Awards line to the Misc sub-tab's gm_awards pick once per APPLIEDTO entry (Add Language: to bio.languages, and a gm_awards pick only for a language the LANGUAGE line lacks); a `~ None` line (nothing chosen) or a CATEGORY:Internal line to nothing; other categories to a custom feat |
| `FEAT` | mapped | selectedFeats + a target choice (the older form of ABILITY) |
| `SKILL` | mapped | skillAllocations, ranks summed over CLASSBOUGHT |
| `SPELLNAME` | mapped | spellsSelected |
| `EQUIPNAME` | mapped | one equipmentSelections row and one equipmentSets stack per place the line is in, its QUANTITY the stack's pieces; BASEITEM first, PLUSnW/A/S to an applied +n modifier; the custom name and every DATA property per CUSTOM_PROPERTIES |
| `EQUIPSET` | mapped | equipmentSets: a slot word to a Slot (PCGEN_SLOTS), Equipped, Carried, Not Carried, or inside the entry above it; activeState is the set's projection |
| `CALCEQUIPSET` | mapped | which EQUIPSET is the set imported, and its name |
| `MONEY` | mapped | money.totalCopper, gp x 100 |
| `LANGUAGE` | mapped | bio.languages, in file order, once each |
| `ALIGN` | mapped | bio.alignment |
| `DEITY` | mapped | bio.deity |
| `CHARACTERNAME` | mapped | displayLabel |
| `PLAYERNAME` | mapped | bio.playerName |
| `GENDER` | mapped | bio.sex |
| `AGE` | mapped | bio.age |
| `HEIGHT` | mapped | bio.height |
| `WEIGHT` | mapped | bio.weight |
| `HAIRCOLOR` | mapped | bio.hair |
| `EYECOLOR` | mapped | bio.eyes |
| `CHARACTERBIO` | mapped | bio.biography, a paragraph |
| `CHARACTERDESC` | mapped | bio.biography, a paragraph |
| `CHARACTERCOMP` | mapped | bio.notes, under its own heading before the import block |
| `CHARACTERASSET` | mapped | bio.notes, under its own heading before the import block |
| `CHARACTERMAGIC` | mapped | bio.notes, under its own heading before the import block |
| `CHARACTERDMNOTES` | mapped | bio.notes, under its own heading before the import block |
| `TABNAME` | setting | PCGen's own setup; reported only |
| `EXPERIENCE` | mapped | bio.biography, one Label: value line |
| `HANDED` | mapped | bio.biography, one Label: value line |
| `SKINCOLOR` | mapped | bio.biography, one Label: value line |
| `HAIRSTYLE` | mapped | bio.biography, one Label: value line |
| `LOCATION` | mapped | bio.biography, one Label: value line |
| `CITY` | mapped | bio.biography, one Label: value line |
| `BIRTHDAY` | mapped | bio.biography, one Label: value line |
| `BIRTHPLACE` | mapped | bio.biography, one Label: value line |
| `PERSONALITYTRAIT1` | mapped | bio.biography, one Label: value line |
| `PERSONALITYTRAIT2` | mapped | bio.biography, one Label: value line |
| `SPEECHPATTERN` | mapped | bio.biography, one Label: value line |
| `PHOBIAS` | mapped | bio.biography, one Label: value line |
| `INTERESTS` | mapped | bio.biography, one Label: value line |
| `CATCHPHRASE` | mapped | bio.biography, one Label: value line |
| `REGION` | mapped | bio.biography, one Label: value line; None is no line |
| `NOTE` | mapped | bio.notes, under Note: and its name, before the import block; an empty note is skipped |
| `TEMPLATESAPPLIED` | custom | a custom feat per template, unless the package holds a template of that label or the name is PCGen's bookkeeping (Creature with Class Levels, Race Bonus Language ~ ...): then derived |
| `TEMPLATE` | custom | a custom feat per template, unless the package holds a template of that label or the name is PCGen's bookkeeping (Creature with Class Levels, Race Bonus Language ~ ...): then derived |
| `DOMAIN` | mapped | selectedChoices: its class's domain pick, in place of the default one; a domain the class cannot pick is a custom feat |
| `KIT` | custom | a custom feat |
| `MASTER` | custom | a custom feat |
| `FOLLOWER` | custom | a custom feat |
| `CHRONICLEENTRY` | mapped | bio.notes, under Chronicle:, its filled fields; an entry with none is skipped |
| `TEMPBONUS` | custom | a custom feat |
| `CLASSABILITIESLEVEL` | mapped | hitPoints: each level's HITPOINTS, when the file states every level's; skill points per level are derived |
| `WEAPONPROF` | derived | proficiencies |
| `FEATPOOL` | derived | feat budget |
| `USERPOOL` | derived | ability pools |
| `FAVOREDCLASS` | derived | favored class |
| `AGESET` | derived | age category |
| `SPELLBOOK` | derived | the spell lists |
| `SPELLLIST` | derived | the spell lists |
| `PCGVERSION` | setting | PCGen's own setup; reported only |
| `VERSION` | setting | PCGen's own setup; reported only |
| `CAMPAIGN` | setting | PCGen's own setup; reported only |
| `CAMPAIGNS` | setting | PCGen's own setup; reported only |
| `GAMEMODE` | setting | PCGen's own setup; reported only |
| `CHARACTERTYPE` | setting | PCGen's own setup; reported only |
| `ROLLMETHOD` | setting | PCGen's own setup; reported only |
| `PURCHASEPOINTS` | setting | PCGen's own setup; reported only |
| `POOLPOINTS` | setting | PCGen's own setup; reported only |
| `POOLPOINTSAVAIL` | setting | PCGen's own setup; reported only |
| `PREVIEWSHEET` | setting | PCGen's own setup; reported only |
| `TABLABEL` | setting | PCGen's own setup; reported only |
| `AUTOSPELLS` | setting | PCGen's own setup; reported only |
| `USEHIGHERKNOWN` | setting | PCGen's own setup; reported only |
| `USEHIGHERPREPPED` | setting | PCGen's own setup; reported only |
| `LOADCOMPANIONS` | setting | PCGen's own setup; reported only |
| `USETEMPMODS` | setting | PCGen's own setup; reported only |
| `SKILLSOUTPUTORDER` | setting | PCGen's own setup; reported only |
| `SKILLFILTER` | setting | PCGen's own setup; reported only |
| `AUTOSORTSKILLS` | setting | PCGen's own setup; reported only |
| `IGNORECOST` | setting | PCGen's own setup; reported only |
| `ALLOWDEBT` | setting | PCGen's own setup; reported only |
| `AUTORESIZEGEAR` | setting | PCGen's own setup; reported only |
| `AUTOSORTGEAR` | setting | PCGen's own setup; reported only |
| `PORTRAIT` | setting | PCGen's own setup; reported only |
| `PORTRAITTHUMBNAILRECT` | setting | PCGen's own setup; reported only |
| `SUPPRESSBIOFIELDS` | setting | PCGen's own setup; reported only |
| `EXPERIENCETABLE` | setting | PCGen's own setup; reported only |

## Item properties

A line's customisation (`decisions.md §6` of SD-42) is `CUSTOM_PROPERTIES` in the same file, printed here
word for word under the same test. `PCGEN_SLOTS` there maps every location word of PCGen's Pathfinder
`equipmentslots.lst` to a body slot; a word in no row is `Equipped`.

| `EQUIPNAME` property | Goes to |
|---|---|
| `NAME` | CopyFacts.name, when it is not the record's own name |
| `EQMOD PLUSnW/A/S` | applied_modifiers, the copy's +n |
| `EQMOD material, masterwork, special ability` | eqmods: the Buy Custom option key (equipment_sets::eqmod_option_key) |
| `EQMOD / ALTEQMOD _DAMAGE\|<die>` | CopyFacts.damage_override, the die as written |
| `EQMOD Charged Item\|CHARGES[n]` | CopyFacts.properties, one 'Charges: n' line |
| `EQMOD Uses per Day\|CHARGES[n]` | CopyFacts.properties, one 'Uses per day: n' line |
| `EQMOD _WEIGHTADD\|<lb>` | nothing of its own when the line states WT: the line's WT holds it |
| `SIZE` | CopyFacts.size (Medium is no size) |
| `SPROP` | CopyFacts.properties, one line per '; '-separated part |
| `COST (line)` | CopyFacts.cost_override_copper, when it differs from the record's price; COSTMOD is already in it |
| `WT (line)` | CopyFacts.weight_override_lbs, when it differs from the record's weight and the line is customised or the record states none |
| `KEY` | a lookup candidate for the record |

A material that divides an item's weight (mithral, darkwood) is also an `applied_modifiers` entry, so the engine
weighs the copy at its share, unless the record is already made of it: a line whose `WT` equals its record's
weight (`Darkwood Buckler`, 2.5 lb) is weighed once, by the record: the material is then neither a modifier nor a
Buy Custom part, since the app's Buy Custom build would divide the weight again.
