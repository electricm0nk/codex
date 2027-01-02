# One design: a pack character and a core character are the same thing to the app

For STC-53. It designs pack sameness levels 2 and 3, the engine split, and the move of the existing core into the pack
system (ruling 6, `decisions.md` D-33). It builds nothing.

It is written for the language that the rule of D-32 picks: **the pack language, grown** ("pick A", `one-language.md`).
The operator has not picked yet (O-11). A part that changes with the other pick ("pick B") is marked **[B]**; section 9
collects them. Nothing in the first five cards of section 6 is marked, so they can start before he answers.

Words: a **system** is one game (Pathfinder, Starfinder, the third built-in system, or one rule pack). The **hub** is the
part of the app that lists, opens, copies, prints and deletes characters.

## 1. The design in short

1. **The hub stops knowing systems.** It asks one interface, the adapter, and gets one neutral answer: a name card, rows,
   lines, problems, a layout. A pack gets an adapter like the three built-in systems have.
2. **One save store.** Each character is one folder under `characters/`, as the built-in systems do today. Pack
   characters move there once, and the old file stays as a `.bak`.
3. **One set of commands.** 9 of the 13 pack commands go away. 4 become the general "build by steps" commands.
4. **Campaigns then work for packs nearly for free,** because a backup is a copy of a folder.
5. **One build frame, one sheet view, one print path.** The Pathfinder form and the Pathfinder sheet stay as they are,
   as the inside of the common frame.
6. **The engines stay apart for now.** They join later, one whole system at a time, never one book at a time.
7. **The two other built-in systems count as packs** for points 1 to 5, and not for point 6 (section 7).
8. **The core moves last:** packs on packs first, then Pathfinder in five steps (section 8).

## 2. The facts

Read at commit `ff7d6a84165`. The third built-in system is not named in this repo's new text; `c?r_` stands for its file
prefix, as in `scripts/owner-map.toml`.

### 2.1 The adapter: what each system does today

`grep -n '^    fn ' apps/desktop/src-tauri/src/rule_system_adapter.rs | head -8` prints the 8 methods.
The bodies: `for s in pf1 sf 'c?r' stub; do awk '/^impl RuleSystemAdapter/{p=1} p{print} p&&/^}/{exit}' apps/desktop/src-tauri/src/${s}_adapter.rs; done`.
A pack has no adapter; its column names the functions of `apps/desktop/src-tauri/src/packs/character.rs` that do the same work.

| Method | Pathfinder | Starfinder | Third built-in | A pack today |
|---|---|---|---|---|
| `rule_system_id` | `pf1` | `starfinder-1e` | its id | no adapter; `game_system` = the pack id |
| `chassis_resolve` | computes | computes | an empty answer and a blocking message | none |
| `level_up` | computes | an empty plan (it has its own command) | an empty plan | none |
| `save_character` | writes a new revision | the same, its own saves only | the same, its own store | `save_character`; no revision |
| `append_to_character` | adds items | adds items | refuses by name | none; items are picks |
| `recompute` | computes | computes | refuses by name | `compute_character` |
| `list_saved_characters` | every `CharacterInput` save, Starfinder's too | its own | its own | `list_characters`, one pack at a time |
| `load_saved_character` | full | 13 of 28 fields are fixed empty or a refusal | 22 of 28 | `load_character`, another shape |

- The count of 28 fields: `awk '/^pub struct LoadSavedCharacterResponse/{p=1} p&&/^    pub /{n++} p&&/^}/{print n; exit}' apps/desktop/src-tauri/src/character_hub.rs`.
  The 13 and the 22 I counted by hand in the two `load_saved_character` bodies. **The shared answer is a Pathfinder answer.**
- `chassis_resolve` and `level_up` have no caller in the shipped app:
  `for f in $(git ls-files 'apps/desktop/src-tauri/src/*.rs'); do awk -v f=$f '/^(pub\(crate\) )?mod tests/{exit} /\.(chassis_resolve|level_up)\(/{print f}' $f; done`
  prints one file, and `main.rs` compiles that one for tests only. They can leave the interface.
- `rule_system_id` returns a `&'static str`. A pack's id is known only at run time, so the type must change.

### 2.2 The two save formats, field by field

Core: `src/saved_character/mod.rs`, written by `render_envelope` in `src/saved_character/local_store.rs`. Pack:
`PackCharacter` in `apps/desktop/src-tauri/src/packs/character.rs`. Shown by
`grep -n -A28 'pub struct SavedCharacterEnvelope' src/saved_character/mod.rs` and
`grep -n -A13 'pub struct PackCharacter\|pub struct Choices\|pub struct PackRef' apps/desktop/src-tauri/src/packs/character.rs`.

| What | Core character | Pack character | In the one store |
|---|---|---|---|
| Place | a folder `characters/<id>/` | one file `pack-characters/<id>.json` | the folder |
| Head | `envelope.txt`, lines `key = value` | the top of the JSON | `envelope.txt` |
| Id | `character_id` | `character_id`, a UUID | the same id |
| Name | `display_label`, never empty in practice | `display_label`, may be empty; then the screen shows "<pack> character" | the label the screen shows, written down |
| Time | `saved_at`, text (ISO) | `saved_at`, Unix seconds | ISO text |
| System | `game_system`: `pf1`, `starfinder-1e`, the third id | `game_system`: the pack id | `pack:<pack id>` (section 3.2) |
| Content version | `content_or_rules_provenance` | `pack {id, version, rules_version}` | `pack:<pack id>@<version>` |
| Shape version | `schema_version` 2 | `schema_version` 1, another count | the envelope's 2; the payload keeps its own |
| Revision | `revision_id`, `revision_kind`, `latest_authoritative_revision_ref` | none | starts at `<id>.rev.1` |
| App version | `app_or_runtime_version` | none | the app that moved or saved it |
| The choices | `authoritative_character_input.txt`; the third system has files of its own | `choices {abilities, picks, track_current, texts}` | `pack_character.json`, the old file's bytes |
| Beside it | portrait, bio, money, custom, ledger, equipment sets, hit points, campaigns | none | portrait, bio and campaigns at once; the rest only if a pack needs it |

### 2.3 The commands of a pack character

`grep -c 'packs::character::pack_' apps/desktop/src-tauri/src/main.rs` prints 13. `pack_compute` has no caller in the
screens: `grep -rn "'pack_compute'" apps/desktop/src` prints nothing.

### 2.4 The "core" commands are Pathfinder commands

This is the finding that changes the plan. The list shows Clone, Export and the campaign view for every core row. I ran
them on one saved character of each system (section 10 has the program):

| Action | Pathfinder (4 characters) | Starfinder (1) | Third built-in (3) | A pack (by its own command) |
|---|---|---|---|---|
| Clone | saved | **blocked** | **error** | works |
| Export, then import that file | saved | **blocked**: the file does not say its system, so it is read as Pathfinder | **error** at the export | works |
| Open from a campaign backup | full | loads by the Pathfinder path, with a blocking problem | **error** | no campaign takes a pack |

The pack column is read from the STC-51 result (`pack-differences.md`, row 4), not run again. The other columns are from my run.

So "one set of commands" is not "send packs to the core commands". The core commands must first learn to ask the adapter.
Two built-in systems gain from it on the same day. Found work: the YouTrack card CODEX-563, for the STC-53 intake.

## 3. The decisions

### 3.1 The neutral sheet result

A new type in `rule_system_adapter.rs`, given by every adapter. It is the pack engine's answer (`Row` in
`crates/formula-sheet/src/rows.rs`) and today's `SheetLineDto`, side by side:

```rust
pub struct SheetView {
    pub card: CharacterCard,       // id, name, system id, system name, one line about the character, saved at, made with
    pub rows: Vec<Row>,            // id, label, value as text, parts: one computed number each
    pub lines: Vec<SheetLineDto>,  // one held thing each: kind, label, value, words, condition (the type of today)
    pub problems: Vec<DiagnosticDto>, // id, message, blocking (the type of today)
    pub layout: Option<Value>,     // the layout of the pack, as data; none = the system's own screen or the plain list
}
```

- **Values are text.** Packs print fractions and dice; `ExplanationDto.value` is an `i16` and cannot hold them.
- **The card is read from the files alone.** No engine, no pack on the device. The list and a campaign need this.
- **No list of abilities ("can print", "can clone").** Every system does every common action. A flag would bring the
  differences back.
- **It starts as an addition.** `LoadSavedCharacterResponse` gets one more field, `sheet`. A default method of the interface
  fills it from `explanations`, `sheet_lines` and `diagnostics`, so the three built-in systems have it at once. Then the
  Pathfinder fields that Starfinder and the third system fill with empty values leave their answers.
- **What is thin at the start:** an engine row of a built-in system has no label, only an id and a detail text. Until the
  engine gives one, the plain list shows the detail text. The Pathfinder sheet does not use the plain list.
- For **paper** a neutral form exists already: all four systems build a `SheetDocument` (`apps/desktop/src-tauri/src/print/model.rs`).
  It stays. Screen and paper stay two forms.

The interface after the change. `root` is the character's folder.

| Method | What it gives |
|---|---|
| `id` | the system id, as `&str` |
| `card(root)` | the card, with no compute |
| `sheet(root)` | the `SheetView` |
| `rename_copy(root, new id, new name)` | after the folder is copied: writes the new id and name into the payload, if the payload holds them |
| `export(root)`, `import(json, root, new id)` | the system's own file, always with its system in it |
| `print(root, request)` | the finished PDF. Not a `SheetDocument`, because a pack may fill a PDF form instead |

Delete, portrait, bio and campaigns need no method: they work on the folder. `save_character`, `append_to_character` and
`recompute` stay beside it for the two d20 systems until nothing calls them.

### 3.2 One store, not one list over two

**Decision: one store.** One list over two stores is what STC-51 built for level 1, and each later feature (portrait,
campaign, backup) would have to be made twice. The folder form wins over the one-file form because everything beside the
payload, and the campaign backup, already works on a folder.

**The system id of a pack is `pack:<pack id>`.** A pack id holds only small letters, digits and dashes
(`is_pack_id`, `apps/desktop/src-tauri/src/packs/store.rs`), so it can never contain the colon. Without the prefix a stranger's
pack named `starfinder-1e` would be opened by the Starfinder engine: the checker does not refuse that name today.

**The move of old pack characters.** At start, before the first list, with the lock on the character files held:

1. For each `pack-characters/<id>.json`: read it. If it does not read, or a newer app wrote it, leave it and report it.
2. Write a folder `characters/.moving-<id>/` with `envelope.txt` and `pack_character.json` (the old bytes, unchanged).
   Read both back and compare.
3. Rename it to `characters/<id>/`. Then rename the old file to `<id>.json.bak`. The campaign move already ends that way.
4. If `characters/<id>/` is there already: the same payload means the last run stopped between the two renames, so only the
   old file is renamed. Another payload means two characters with one id: change nothing and report it.

- It needs no pack on the device and computes nothing. A removed pack loses no character.
- It can stop at any point and run again. Nothing is deleted. A half-written `.moving-` folder is made again.
- The list must skip names that start with a dot; today it would count the folder as an unreadable character.
- **Going back to an older app:** it does not show the moved characters, and says that some could not be read. They are safe:
  take `.bak` off the file name. The release notes must say this.
- **Files a player exported before still import.** The one import tells the two kinds of file apart, as `pack_import_character` does today.

Proof the card must give: for each old file of a test folder, the rows before and after the move are equal; a second run changes
no byte; a stop after each of the four steps, then a second run, ends in the same state.

### 3.3 Which commands stay

| Pack command today | Becomes |
|---|---|
| `pack_list_characters` | `list_saved_characters` |
| `pack_load_character`, `pack_sheet_inputs` | `load_saved_character` (the layout is in the `SheetView`) |
| `pack_delete_character` | `delete_character` |
| `pack_clone_character` | `clone_character`: copy the folder without `campaigns.json`, then `rename_copy` |
| `pack_export_character`, `pack_import_character` | `export_character`, `import_character` |
| `pack_print` | `save_sheet_pdf`, `print_sheet_pdf` |
| `pack_compute` | nothing: no screen calls it |
| `pack_build_steps`, `pack_new_character`, `pack_apply_step`, `pack_save_character` | `build_steps`, `build_start`, `build_apply`, `build_save`, with a system id. A pack is the only system that answers them at first **[B]** |

9 go, 4 get a general name: 13. The 6 commands about the packs themselves (list, upload, remove, two for the key, GitHub) stay:
they are about a file, not a character.

Three rules for the card:

- **Delete answers "not there" for an id with no folder.** Today the core delete reports success for it, the pack delete refuses.
  The pack's rule wins.
- **Clone must not save what does not compute.** The Pathfinder clone checks that today. Keep it: call `sheet` on the copy and remove
  the copy when a problem blocks.
- **Export always writes the system.** An import file with no system is Pathfinder, as today.

### 3.4 Campaigns

`campaign_mirror::mirror` copies a folder and looks at no system. So a pack character can join once it has a folder. What must change
is who asks for the name and the id. Three places try the Pathfinder store and then the third system's store:
`summarize` and `backup_character_id` in `src/campaign/characters.rs`, `character_identity` in `character_hub.rs`. A fourth,
`load_campaign_character_at` in `campaign_folder.rs`, opens every backup as a Pathfinder character.

- The first three read `envelope.txt` only. The fourth uses the adapter, as the normal load does.
- **A backup whose pack is not on this device:** it is listed, it can be imported, and its files can be compared. Opening it says which
  pack and version it needs. Nothing is refused or lost.
- The form "new campaign" offers the stored packs beside the built-in systems. `ruleSetId` is free text, so the file does not change.
- The game master's numbers (encounter rating) stay Pathfinder's. They are rules, not a pack difference.

### 3.5 One build screen, one sheet view, one print path

- **Build: one frame, several insides.** The landing screen shows one list of systems, packs included. Every tile opens the same frame:
  title, steps, back, the question before leaving, and at the end **Create opens the sheet** (`decisions.md` D-6). Inside it a pack shows its
  steps from data, and each built-in system shows its form of today. Changing the Pathfinder form into data steps is not part of this: it comes
  with the move of its rules (section 8). **[B]**
- **Sheet: one place, one plain view.** `SheetFrame.tsx` already holds all three built-in sheets. The pack's sheet moves into it, with the same
  bar: Print, Clone, Campaign, Portrait, Close. The view that draws a `SheetView` by its layout is today's `PackSheetTab`, made general. It is
  also the preview of the Load screen and of a campaign member, for every system. Pathfinder, Starfinder and the third system keep their own
  centre, because they can edit there and the plain view cannot.
- **Paper: one door.** `sheet_document_at_root` in `print/mod.rs` chooses a layout by system. The print moves behind the adapter; the pack's two
  ways (layout, or a filled form) become its `print`. One print dialog: paper for everyone, the section boxes only for a system that has sections.
  The maker and the licence at the foot of a pack's page stay; STC-46 rules that (`decisions.md` §4.4 there).
- The pack screen's own "Saved characters" list goes. The Load screen is the one list.

### 3.6 The engines

**Decision: three engines stay behind one interface, and a system changes its engine once, as a whole.**

`one-language.md` says that a book stays in the old language until its rules are all sayable. That is right for the files and not enough for
a character. One Pathfinder character holds records of many books, and they add to the same numbers. Two engines cannot share one sum. So:

- The program that translates rules runs book by book, and a book's new records lie beside its old ones.
- A hidden comparison computes test characters with both engines and lists each value that differs. No player sees it.
- Pathfinder changes over when that list is empty for the whole system, in one release.

What the pack engine must learn first is the list G1 to G11 of `one-language.md`. Two things to do beside that list:

- **The same formula grammar stands in two Rust crates.** Make it one before G1 (`one-language.md`, last table).
- **Each command reads and checks the whole pack again** (`load_pack` calls `store::load`, which calls `codex_pack::check`; `load_character` and
  `render_pdf` do it more than once). That is fine for the example pack. It is not for 101,468 rules. Keep a loaded pack in memory until its
  file changes. No time was measured.

## 4. The 13 places, one by one

The rows of `docs/stc/stc-51-ui-testing-fixes/pack-differences.md` (`grep -c '^| [0-9]' docs/stc/stc-51-ui-testing-fixes/pack-differences.md` prints 13).
"Card" is the order of section 6. "Part" is the owner in `scripts/owner-map.toml`.

| # | Place | Now | Target state | Card | Part |
|---|---|---|---|---|---|
| 1 | Load screen: own section for packs | closed by STC-51 | stays closed; the row type loses its `core` or `pack` mark | 3 | `app-shell` |
| 2 | Load screen: second fetch of the pack list | the order and dates are one; the second fetch is still there | one fetch | 3 | `app-shell` |
| 3 | Preview and portrait | the preview works, as a second component; no portrait | one preview from `SheetView`; portrait for every system | 3, then 5 | `app-shell`, `pf1e-screens` |
| 4 | Delete, Export, Clone, Import | closed, by four commands beside the core ones | one command each, for all systems | 3 | `app-shell`, `pf1e-screens` |
| 5 | The `pack_*` commands | 13 | 0; four general build commands | 2, 3, 4, 5 | `rule-packs`, `app-shell` |
| 6 | Own save store | one JSON file each | one folder each, in the one store | 2 | `rule-packs`, `app-shell` |
| 7 | The list: per system against per pack | two ways | one way: the card of each folder. The core rows still follow the chosen system; pack rows always show (operator, STC-51 Q-7) | 1, 3 | `app-shell` |
| 8 | Landing: own list "Rule packs" | own list | one list of systems | 5 | `app-shell` |
| 9 | Pack build screen: own "Saved characters" list and saved screen | own | gone; Create opens the sheet | 5 | `rule-packs` |
| 10 | Pack sheet: own component, no Clone, Open or Campaign | own | in `SheetFrame`, with the same bar | 5 | `rule-packs`, `app-shell` |
| 11 | Own print path | own command, own controls | the one print command and dialog; the pack keeps its layout or form | 4 | `app-shell`, `rule-packs` |
| 12 | Another engine | another engine | first one answer for all (card 1); later one engine, system by system (section 8) **[B]** | 1, then 8 to 12 | `rule-packs`, `converter`, `pf1e-engine` |
| 13 | Campaigns hold only core characters | proven again (2.4): the view opens Pathfinder only | every system, packs included | 6 | `campaigns` |

## 5. What stays different on purpose

- A pack's maker, licence and version show on its sheet and at the foot of its page.
- A pack can be added, updated and removed; a built-in system cannot.
- A saved pack character follows the newest stored pack, and a record that is gone becomes a warning line (STC-46 `decisions.md` §4.2).
- Each built-in system keeps its own editing screens until its rules are data.

## 6. The build order, and which line owns each card

The lines are those of `split-plan.md`, section 2. Its table defers to this one ("where it differs from this table, E6.3 is right").
The days are a proposal; no card was timed.

| Card | What | Line, parts | Waits for | Day |
|---|---|---|---|---|
| **1** | **The common types.** `SheetView`, `CharacterCard`, the new interface methods with default bodies, the `pack:` id, the envelope read alone (`card`) | Shell: `app-shell` | the opening cards of `split-plan.md`, section 6 | 1 to 2 |
| **2** | **The pack adapter and the one store.** The adapter in `packs/`, the move of old files, loaded packs kept in memory | Packs: `rule-packs` | 1 | 2 to 3 |
| **3** | **One set of commands.** List, load, delete, clone, export, import and portrait ask the adapter. The Load screen has one row type. Starfinder and the third system clone and export right | Shell, with both parts for this one card: `app-shell pf1e-screens` | 2 | 3 to 4 |
| **4** | **One print path** | Shell: `app-shell`; the pack side is in card 2's adapter | 2 | 4 |
| **5** | **One way in, one sheet view.** Landing list, build frame, the pack sheet in `SheetFrame`, the plain view as preview. The leftover `pack_*` commands go | Shell: `app-shell`; the pack screens by Packs, first | 3, 4 | 4 to 5 |
| **6** | **Campaigns hold every system** | Packs: `campaigns` | 2, 3 | 4 to 5 |
| **7** | **The formula grammar in one crate**, then the first language change, G2 **[B]** | Packs: `rule-packs` | the pick (O-11) for G2 | when Packs is free |
| **8** | **The list of rules that live only in Rust** (section 8.2), each with a place to go | Engine: `pf1e-engine` | nothing | 1 to 5 |
| **9** | **The translator, first on the small book**, with the comparison **[B]** | Data: `converter` | the pick; the language changes that the book's rules need, for a full result | after the first run, or its last days |

- **Why card 3 has two parts:** the commands stand in `character_hub.rs`, which is `pf1e-screens`; their interface is `app-shell`. This is the
  exception of `split-plan.md`, section 3, rule 3. The screens line does not touch that file until the card lands. Best moment: together with the move of
  the commands by topic (row 13 of `later_package`), so the file is cut once.
- **Starfinder and the third system need no card of their own.** The default bodies of card 1 serve them. Their `rename_copy`, `export` and `print`
  are a shared change that card 3 asks the other systems line for (`split-plan.md`, section 4).
- **The critical chain is 1, 2, 3, 5.** If card 2 is not in `develop` at the end of day 3, cards 5 and 6 leave the run. Cards 1 to 4 are of use without them.
- Card 8 runs from the first day beside everything else. It writes a list and moves no rule.

## 7. Row 5.9: do the two other built-in systems count as packs?

**Yes, for everything a player sees and every command (levels 1 to 3). No, not yet, for how their rules are kept.**

- The operator's ruling asks for characters that are *"indistinguishable from each other"* (STC-51 `decisions.md` D-1). Section 2.4 shows that
  these two systems are treated apart from Pathfinder today, in places where a pack no longer is: a pack can be cloned. To leave them out would
  fix packs and keep the same fault for two systems. They cost little: cards 1 to 6 name no system.
- **Starfinder** shares the Pathfinder language and engine, so it goes the same way, after Pathfinder. It must wait for the second creature:
  its drone reads its master's numbers today (`one-language.md`).
- **The third built-in system** has its own engine in Rust
  (`git ls-files 'src/rules_core/c?r/*' | xargs cat | wc -l` prints 9841 lines, tests included) and no rules in either language.
  It becomes a pack only when someone writes its rules as data. That is not in STC-53. Until then it stays built in, behind the same interface.

## 8. The core moves into the pack system

The items are those of `docs/stc/stc-46-rule-packs/forward-scope-register.md`, section 3.

### 8.1 The order of L-1 to L-4

| Order | Item | When | Line | Why here |
|---|---|---|---|---|
| 1 | **L-4, first half:** the second pack on the pack path | from the first day, beside the run | its own repo, one session; no part of this repo | It needs nothing of this page. A second game is the best test of the language before G1 to G11 are built. It writes in another repo, so the operator must say yes first |
| 2 | **L-1:** packs on packs | STC-53, after card 2 | Packs: `rule-packs` | L-2 needs it: open content in the base pack, closed books in add-on packs |
| 3 | **L-2:** Pathfinder, then Starfinder, as bundled packs | starts in STC-53 with step a; the folder on a closing day; the rest after | section 8.3 | the large one |
| 4 | **L-3:** the PCGen game modes as bundled packs | after L-2 step c | Data: `converter`, then one session per system | They come through the same translator. Before it works there is nothing to ship |
| 5 | **L-4, second half:** the game names in existing files | last | Shell, with the other systems line | The name is an id inside saved characters. Cleaning it needs a list of old ids in the one store (card 1 is the place) |

This keeps the order that STC-46 set (L-1, L-2, L-3) and splits L-4, which waits for none of them. L-3's condition is *"first measure how much of the
level-table engine is hard-coded for Pathfinder"*. Under pick A that measure is not needed: the systems do not run on that engine. **[B]**

**L-1, the smallest form that does the job.** The manifest gets an optional `needs`: pack ids with the lowest version that works. An add-on's records are added
to the base's; a pointer may name a record of a pack it needs. An add-on may not replace a record. A character names its base pack and the add-ons it uses. That is a
1.x change: it only adds. Changing a base record waits until a real pack asks for it.

### 8.2 What Pathfinder as a bundled pack needs

**The data.** Under 1.2 the checker refuses it, for one reason first: a pack holds at most 20,000 records (`MAX_RECORDS`, `crates/codex-pack/src/lib.rs`).

| Folder | Size today | Command |
|---|---|---|
| `data/sheet_rules` | 101,468 rules in 70,101 files | `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/kinds.py use data/sheet_rules`, first two lines, for the rules; section 10 for the files |
| the same, its value tables | 7,734 files | `git ls-files data/sheet_rules/_vars \| wc -l` |
| the same, in bytes | 167 MB, 17 MB packed | `du -sb data/sheet_rules`; `tar cz data/sheet_rules \| wc -c` |
| `data/corpus` (catalogs, words) | 68,925 files, 143 MB | `git ls-files data/corpus \| wc -l`; `du -sb data/corpus` |
| the small tables | 693 and 569 files | `git ls-files data/rules_tables \| wc -l`; `git ls-files data/class_feature_grants \| wc -l` |

- The limit of records must rise; a 1.x version may do that. The limit of 500 MB is enough for these folders.
- 26.0 % of the rules can be said today (`one-language.md`). The rest waits for G1 to G11 and the second creature. **[B]**
- **Two sources must become one.** The catalogs read `data/corpus`, the sheet reads `data/sheet_rules`. In a pack a thing is one record with its words, its
  price and its rules. The translator must join them.
- The licence text and the owners' notices of every book go into the pack's `license`. The names and texts that are held back today stay held back.
- One pack per game and no book filter inside it: STC-46 rules that (`decisions.md` §2.3 and §2.4 there).

**The app.** A bundled pack is a third kind of source, beside file and GitHub: read-only, part of the install, not removable, and checked in the build instead of at each start.

**The engine parts written for Pathfinder.** These rules stand in Rust and in no data. Lines include tests and tables; they show where the weight is, not how much work it is.
Each line count is `git ls-files 'src/rules_core/<name>*' | xargs cat | wc -l`.

| Part | `<name>`, lines | Where it goes under pick A **[B]** |
|---|---|---|
| The class chassis: attack, saves, spells per day, companions | `pilot_compute`, 120,985 | tables as `rules_table` records; G3; the second creature |
| The lists for the screens | `rules_catalog`, 37,138 | the pack's own records; the lists are read from them |
| Level-up | `level_up`, 4,891 | G3: growth after creation |
| Race and its choices | `race_`, 4,192 | records, build steps, G8 |
| Ability picks and feat count | `ability_budget`, 3,483; `feat_budget`, 1,068 | G8: a pick count that is a formula |
| Who may take a feat | `feat_prereqs`, 2,273 | G1, G8 |
| Skills, the +3 of a class skill | `skill_allocation`, 1,874 | records and formulas |
| The spellbook | `spellbook`, 1,798 | G8; prepared and used is a track |
| Gear: effects, load, money | `equipment_effects`, 1,718; `encumbrance`, 1,058; `money`, 653 | G6; item slots exist already |
| Which bonuses add up | `stacking_types` in `sheet_rule.rs` | G4 |
| The PCGen import | `crates/codex-ingest/src/pcg_import` | stays a program; it must write a pack character instead of a `CharacterInput` |

Card 8 turns this table into the full list. Until it is done nobody knows if each of these rules fits G1 to G11. **That is the largest unknown of the whole move.**
A rule that fits nowhere is not put into the pack as a program: a pack never holds one (the lead's rule in the intake). It becomes a general function of the
engine, named by what it does, or the language grows again.

### 8.3 The steps, and the line of each

| Step | What | Line |
|---|---|---|
| **a. The name card** | Pathfinder gets a manifest (id, name, version, licence, which engine). The landing list reads manifests, bundled and stored alike. Its rules do not move. The id is `pathfinder-1e`; old saves say `pf1` and keep working through the list of old ids | Shell; the manifest by Data |
| **b. The folder** | `data/sheet_rules`, `data/corpus` and the small tables go under one folder per system, as Starfinder's data is already. One pull request on a closing day, nothing else in it (`split-plan.md`, section 7) | Data, with a lead's line in the pull request |
| **c. The translation** | the small book first, then book by book, with the comparison (section 3.6). The language grows as the books ask for it **[B]** | Data for the program; Packs for the language; Engine reads the differences |
| **d. The hand-written rules** | the list of card 8, part by part, each with the comparison | Engine, with Packs for the engine function |
| **e. The change-over** | saved characters get pack choices from their `CharacterInput`, with the old file kept. The form and the sheet read steps and layout. One release, when the comparison is empty | Engine for the saves, Screens for the form and sheet, Import for the PCGen file |

Steps a and b change nothing for a player and can be done under either pick. Steps c to e are more than one package; no size is known.
Only after step e for Pathfinder **and** Starfinder can the old engine go.

**What stops it:** the small book cannot be made equal; or a comparison shows a value that the books support and the new engine cannot give. Then the operator
decides again with that result. Steps a and b and cards 1 to 6 keep their worth.

## 9. If the operator picks the other language (pick B)

Cards 1 to 6, step a and step b do not change. This changes:

| Part | With pick B |
|---|---|
| The four build commands (3.3), the build frame (3.5) | the same for a player. The steps, the layout, the form and the slots must be built as data in the sheet-rule language first: 4 parts |
| Row 12 and section 3.6 | the packs move, not Pathfinder: every pack is translated into the sheet-rule language, and the written promise to pack makers is broken |
| Card 7 | S1 (abilities, saves and games named by data) instead of G2. It is work in `sheet_rule.rs`, so the shell line has it |
| Card 9 | the translator goes the other way: from the existing pack, compared with its sheet of today |
| L-3 | its condition counts again: measure first what the engine fixes for Pathfinder. A first look: `git grep -n 'GameSystem::' -- src/rules_core \| wc -l` prints 132, in 24 files |
| L-2 steps c, d, e | no translation. Pathfinder is a pack by its folder and manifest; its hand-written rules may stay in the built-in engine |
| The third built-in system, later | needs S1 first |

If he says "wait" (the third option of `one-language.md`): cards 1 to 6 and 8 run; card 9 runs as the trial; card 7 does only the one grammar.

## 10. The programs behind the figures

**The rule files of `data/sheet_rules`** (prints `70101`):
`git ls-files data/sheet_rules | awk -F/ '$3!~/^_/ && NF>3' | wc -l`.

**The trial of section 2.4.** A test module put at the end of `character_hub.rs`, run once and taken out again. It restores the starter characters, saves the
Starfinder test character `rule_system_adapter::tests::sf_soldier_3_input()`, and calls for each folder `load_saved_character_at_root` (the function of the campaign
view), `clone_character_at_roots`, `export_character_to_json`, and `import_character_from_json` on that export. It was run with
`scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- throwaway_probe --nocapture`.

## 11. Does not cover

- **Nothing was built or timed.** The days and the sizes are a plan. The move of old files was designed on paper; no real pack character was moved.
- **The trial used one character per system** and the functions behind the commands, not the app on the screen.
- **The line counts are not work.** They include tests and tables, and one line of a table is not one rule.
- **Whether Pathfinder's hand-written rules fit the language** is open until card 8.
- **Speed.** Nobody has run the pack engine on a character with hundreds of records, or the checker on a pack of this size.
- **The second pack's state** was not read: it is private.
- **A difference that names no pack** can be missing. The 13 rows were found by reading for the word "pack"; the ones of section 2.4 were found by running commands, and
  only four were run.
