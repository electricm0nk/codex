# STC-45 intake (SD-45)

Opened 2026-11-30 by the operator: *"SD-44 should be test work only. The other cards that we had kicked to SD-44 should be moved to SD-45."*
Items are listed in the order the operator raised them. The full SD-45 package is authored from this list when SD-44 closes.
SD-45 is also the operator's feedback round on SD-43 (SD-43 ruling 22b-1), which SD-43's docs named SD-44 until 2026-11-30.

## 1. Class Features choices SD-43 did not reach (forwarded from SD-43 E3.33 and E3.34)

- **Raised:** 2026-11-29 (SD-44 intake item 1); moved here 2026-11-30. The operator ruled: "document that work for the next stc package - we will address it next time".
- **Where it came from:** the SD-43 E3.30 census found these cards on 2026-11-28 (commit `82d2b3292b`). They were never dispatched in SD-43. On the SD-43 board they read `forwarded`.
- **Full card text:** `docs/stc/stc-43-market-inventory-and-abilities/epic-breakdown.md` sections `### E3.33` and `### E3.34`. The kanban rows are in the same package's `kanban.md`.
- **The census that prints both populations:**
  `cargo test --locked -j 8 --lib ability_budget_class_features_census_every_class_granted_choice_site -- --nocapture`
  It prints the rows that name `E3.33` and `E3.34`. In `src/rules_core/ability_budget.rs`, `UNREACHABLE_CARDS` maps census causes to these card ids (`PI redaction:` and `converter:` map to E3.33, `engine gate:` maps to E3.34). A test checks that each id has a row in SD-43's `kanban.md`. When SD-44 renames the cards, that mapping and the test move with them.

### 1a. SD-43 E3.33: 42 choice sites lost to the converted data (PI redaction 35, converter 7)

The converted data drops something that the grant reads. The main case: a PI-named class's own `DEFINE:` / `BONUS:VAR` of `<Class>LVL` is removed together with the class name (`_tokens.json`: `DEFINE (PI-redacted token)`). So `Golden Legionnaire LVL`, `Twilight Talon LVL`, `Lantern Bearer LVL` and others have no declarer and no contribution, and the pool they gate stays at 0. 7 more sites are converter misses. Acceptance (from SD-43): the census prints no `unreachable` row that this card owns.

### 1b. SD-43 E3.34: 6 pool sites with a gate no character can meet in the engine

The gates by cause:
- own once-only prerequisite: 2 sites (Vigilante Talent ~ Environment Weapon, ~ Harsh Judgment). The record's own `!PREABILITY:1,...,<itself>` is converted as the gate of its own `BONUS:ABILITYPOOL` line, so a character who holds the record never meets it.
- unconverted gate record: 1 site.
- alignment/deity alignment: 1 site.
- companion race: 1 site.
- unmeetable oracle gate: 1 site.

Acceptance (from SD-43): the census prints no `unreachable` row that this card owns.

## 2. SD-43's forward-scope register and feedback round

- **Raised:** 2026-11-22 (SD-43 ruling 22b-1, "SD-44 is a feedback round, not unfinished scope"); moved from SD-44 to SD-45 on 2026-11-30.
- **What:** the operator's hands-on feedback on every SD-43 screen, and the planned deferrals DEF-1 to DEF-7 in `docs/stc/stc-43-market-inventory-and-abilities/forward-scope-register.md`, each with its condition, checker and revisit command. SD-45's scoping session runs those revisit commands.

### 2a. DEF-1 (Retraining): RULED 2026-12-03, not built; the app polices the count instead

- **The operator:** *"i don't want to get to fancy. Let's just police the number of things a character can have instead of trying to manage retraining. Be it feats or skill points or spells. you get to X at your current level, just don't let them exceed the maximum unless we have the corresponding override enabled. If they want to remove one and add something else back - fine. The retraining mechanic, while it should be respected, is getting a little too deep into 'rules lawyering' at the cost of code and interface complexity."*
- **Ruling:** no retraining mechanic and no "swap" action. DEF-1 closes as "will not build"; it is not carried to a later package.
- **The rule that stands in its place:** at the character's current level, each counted thing (feats, skill points, spells, and the like) has a maximum. The app does not let the character exceed it, unless the override for that thing is on. Remove one and add another is always allowed.
- **What the app has today** (read 2026-12-03 at `dbf1b52b66`; the override flags are the `OverrideFlag` enum in `apps/desktop/src-tauri/src/character_ledger.rs`):

  | Counted thing | Maximum policed | Override for the count |
  |---|---|---|
  | Feats | yes (`src/rules_core/feat_budget.rs`, the refusal at `character_hub.rs` near `admit(OverrideFlag::IgnoreFeatBudget)`) | yes: `IgnoreFeatBudget` |
  | Ability picks (class features, talents and the like) | yes (`src/rules_core/ability_budget.rs`) | yes: `IgnoreAbilityBudget` (`apps/desktop/src-tauri/src/abilities.rs`) |
  | Skill points | yes in the dialog: the `+` button is off at the point budget and at the max rank (`SkillAllocationDialog.tsx`, `disabled={ranks >= max \|\| budget < 1}`); the create form refuses a build that is over | no flag. The Custom tab can add skill points (`withCustomSkillPoints`), which raises the maximum instead |
  | Spells known / spellbook size | the limits exist (`known_limit`, `book_limit` in `character_ledger.rs`). **Not confirmed:** that `add_spell_selection` refuses a spell above the limit | no flag for the count. `SpellsOutsideClassList` is about which spell, not how many |

- **RULED 2026-12-03, how the override works.** The operator: *"i would prefer that the custom tab allow a person to add a skill point or add a feat, etc (singular) instead of just completely ignoring the limits"*.
  - The override is an **added amount on the Custom tab**, one counted thing at a time: +1 feat, +1 skill point, +1 spell known, +1 ability pick. The maximum rises by that amount and the app still polices the new maximum.
  - It is not a switch that turns the limit off.
- **What the Custom tab has today:** a grant with a target of `ability:<name>`, `hit_points` or `skill_points` (`apps/desktop/src-tauri/src/character_custom.rs`, the check that prints "use ability:<name>, hit_points or skill_points"). So skill points already follow the ruling. Feats, ability picks and spells do not: they have no grant target.
- **Candidate cards:**
  1. Custom tab grant targets for the feat budget, the ability pick budget (per pool) and the spells known / spellbook count.
  2. Confirm or build the refusal of a spell above the known / spellbook limit.
- **Q-2a.1: RULED 2026-12-03.** The operator: *"let's just do the add instead of ignore. The ignores that we want are about prerequisites and qualificatiosn. And you should be able to add multiple add's. Let's include with all of those a note field that shows up in the math sheet. So you can give yourself, for example, +1 feat. note: gm granted after defeating the big bad guy."*
  - **The count switches go away:** `IgnoreFeatBudget` and `IgnoreAbilityBudget` are removed. The added amount takes their place.
  - **The switches that stay** are about prerequisites and qualifications: `FeatsWithoutPrerequisites`, `AbilitiesWithoutPrerequisites`, `WeaponsWithoutProficiency`, `ArmorWithoutProficiency`, `SpellsOutsideClassList`, `IgnoreAlignmentRestrictions`. Lead's reading, not ruled: `IgnoreSlotLimits` and `IgnoreEncumbrance` are neither a count of picks nor a prerequisite; they stay as they are unless the operator rules.
  - **More than one add:** a character can hold many adds, also many for the same thing (two rows of +1 feat). Each is its own row.
  - **Each add has a note**, and the note prints on the math sheet next to the amount it adds. Example: `+1 feat`, note `gm granted after defeating the big bad guy`.
  - **Today:** a Custom tab grant already has a free-text `reason` field (`CustomGrantDto` in `character_custom.rs`). Not confirmed: that the math sheet (`apps/desktop/src-tauri/src/print/blocks/math.rs`) prints it.
- **Candidate cards, after this ruling:**
  1. Custom tab adds for the feat budget, the ability pick budget (per pool) and the spells known / spellbook count; many rows allowed.
  2. The note of every add (the new ones, and today's ability score, hit point and skill point adds) prints on the math sheet.
  3. Remove `IgnoreFeatBudget` and `IgnoreAbilityBudget` (the switch, the print tag, the saved field), with a rule for saved characters that have one on. Lead default: the picks stay, and the sheet shows the character as over the maximum until the player adds the amount or removes a pick.
  4. Confirm or build the refusal of a spell above the known / spellbook limit.

### 2b. DEF-2 (Replace-a-pick): RULED 2026-12-03, not built

- **The operator:** *"def-2: 1. same as def-1. player manual process"*.
- **Ruling:** no replace action for tiered tricks. The player removes the lower trick and adds the higher one by hand; the app polices the count (section 2a). DEF-2 closes as "will not build"; it is not carried to a later package.

### 2c. DEF-3 (Abilities tab for Starfinder and Cyberpunk RED): RULED 2026-12-03, in scope

- **The operator:** *"2. get it setup for starfinder. do investigation for something similar missing in cyberpunk and address if you find something. I probably won't do detailed cyberpunk testing until we are much closer to workable in pathfinder. same for starfinder - I'll be relying on you to connect the dots using our lessons learned."*
- **Starfinder:** build the Abilities tab on the Starfinder sheet, with the same rules as Pathfinder's: the pick lists a class gives, the count policed at the current level, the Custom tab add as the override (section 2a).
- **Cyberpunk RED:** an investigation card first: which choices does a Cyberpunk RED character have (Role Ability picks, and the like) that the player cannot make or change in the app today. Each one found becomes a card in this package, not a deferral.
- **Verification rests on the lead, not on operator hands-on testing.** The operator does not test Starfinder or Cyberpunk RED in detail in this round. So each of these cards needs a proof that does not need the operator: a census of every class-granted choice site for the game (the shape of Pathfinder's `ability_budget_class_features_census_every_class_granted_choice_site`), an oracle comparison where an oracle exists, and a UI smoke row.
- **Lessons from SD-43 that these cards carry:** the census comes before the build and names every site; a site the converted data cannot reach is a card with a cause, never an exemption (SD-43 E3.33 / E3.34, item 1 above); a number is not wired until it moves on the sheet the player reads.

- **First investigation, 2026-12-03** (a read-only agent read the code and data at `dbf1b52b66`; no test was run and the lead has not re-derived the rows, so each is a candidate until the package's census confirms it).
  - **Starfinder, candidate cards:**
    1. A class-feature pick is offered only in the creation form and the level-up dialog. After that it cannot be added, changed or filled; a pick skipped once is not offered again (`sf_level_up.rs` near line 332, `sf_choices.rs` near line 364). This is the Abilities tab's job.
    2. Operative exploits cannot be picked at all: the options are in the data, but the pool has no chooser record, so the sheet prints only a "chosen on the sheet" line (`sf_creation.rs` near line 533).
    3. Drone chassis, skill units, feats and mods cannot be picked: the data has them, and the slot finder walks only the master's rules (`sf_creation.rs` near line 407).
    4. An option list does not apply the option's own level or prerequisite gate (`sf_creation.rs` near line 465).
    5. Pool counts are not policed as a maximum (Soldier combat feats, operative exploits). Section 2a's rule applies.
    6. Creation saves no 1st-level skill ranks, and skill ranks cannot be edited after level-up (`sf_creation.rs` near line 365).
    7. The Starfinder data has the same pool shape the Pathfinder census reads (a rule that targets a `Pool` with a count, `granted_by` a class at a level, and `offers`), in `data/starfinder-1e/sheet_rules/<book>/ability/`, `pool_option/` and `_pool_members.json`. So a Starfinder census can be built. The Pathfinder backend (`abilities.rs`) and census (`class_census.rs`) read the Pathfinder package only.
  - **Cyberpunk RED, candidate cards:**
    1. The Role Ability sub-choices (Solo Combat Awareness points, Tech specialty ranks, Medtech points and drugs, Nomad motorpool picks, Exec team members) are made at creation only. They are saved to `cpr_role_choices.txt`; the sheet does not print them, and the Improve dialog does not ask for the points or picks a higher Rank gives.
    2. A Role taken later through Improve gets Rank 1 with no sub-choices.
    3. Cyberware can be installed and never removed.
    4. The cyberdeck, its programs and hardware cannot change after creation: the Market does not sell them and the deck screen saves nothing.
    5. Housing cannot be set at all; Lifepath and STATs cannot be changed after creation (lead's reading: Lifepath and STATs are creation facts, not gaps, unless the operator rules).

### 2d. DEF-4 (PCGen Abilities-tab extras): one requirement named 2026-12-03

- **The operator:** *"the one comment here is that some things you can pick twice and this should be accounted for. Ie: favor class bonus, or extra panache points, etc"*.
- **Requirement:** a pick the rules let a character take more than once can be taken more than once. Each copy uses one pick of the count, the sheet shows how many times it is held, and its effect counts once per copy where the rule says it stacks (two "extra panache" picks give the panache of two).
- **What the app has today:** the engine knows a repeatable record (PCGen `MULT:YES`): `AbilityBudget::repeatable` in `src/rules_core/ability_budget.rs`. It is true for the favored class bonus pool, and for a record marked repeatable on three sub-tabs: Class Features, Background, Misc. On the other sub-tabs a second copy is refused as already held.
- **Not confirmed (candidate cards if false):** (1) that every `MULT:YES` record in the converted data carries the repeatable mark; (2) that the sub-tabs outside those three have no repeatable record; (3) that the tab and the printed sheet show the number of copies; (4) that a stacking effect is counted once per copy on the sheet (the worked case: an extra-panache pick taken twice).
- **The other DEF-4 extras** (tree views, the Stacks and Cost columns): **parked by the operator 2026-12-03**, together with DEF-5 (layout polish): *"the tree views and columns i think are deferred until i go through the ui - i might add those back in later slong with def-5. let's come back to that later."* The operator rules after the hands-on round. `EDITPOOL` (change a pool's size by hand) is answered by the Custom tab add of section 2a. `FRACTIONALPOOL`: not named by the operator; lead's reading: not in STC-45.

### 2e. DEF-5 (Layout polish): open, waits for the operator's hands-on round

- No items yet. The operator adds layout items, and rules on the DEF-4 tree views and columns, after using the SD-43 screens.

### 2f. DEF-6 (Drop and Discard of a container with contents): RULED 2026-12-03, in scope (answers SD-43 Q-12.1)

- **The operator:** *"1 - with a twist. If you discard something with contents, prompt the user with an "Empty first Y/N?" dialogue"*.
- **Drop:** the container goes to Not Carried and its contents go with it, still inside it (nested containers too).
- **Discard of a container that holds something:** the app asks "Empty first? Y/N".
  - **Y:** the contents move out to Carried, as Sell does today (SD-43 E1.5: a nested container keeps its own contents); then the container is discarded.
  - **N:** the container and everything in it are discarded.
- **Discard of an empty container:** no question.
- **Lead defaults, not ruled:** the question has a way to cancel, which discards nothing; the acceptance cases are the ones SD-43 E1.5 used for Sell (empty, nested, inside a Bag of Holding, worn, and the carried weight after).
- **Not confirmed:** what Drop and Discard do to the contents today (`discard_equipment_copy_at_root` in `character_hub.rs`; SD-43 `decisions.md §12` read it and did not run it). The card's first step reads and tests that.

### 2g. DEF-7 (An emptied container re-merges into its stack): RULED 2026-12-03, in scope (answers SD-43 Q-5.2)

- **The operator:** *"1. merge back"*.
- **Ruling:** when a container is emptied, it joins the stack of identical containers again. Three sacks, one filled and then emptied, read `Sack x3`, not `Sack x2` and `Sack`.
- **Lead default, not ruled:** it merges only with a stack it is identical to: the same item, the same place (Carried, Not Carried, or inside the same container), and no difference of its own (a custom name, weight or cost, or an equipped state).

## 3. Process changes from the STC-44 retrospective

- **Raised:** 2026-12-03 (`docs/retro/test-and-package-hygiene-retrospective.md` §6 and §8).
- **What:** (1) a wait helper for background jobs: it refuses to start unless the watched pid, run id or file
  exists, always has a time limit, and at the limit prints the state and returns; (2) tool trials are timed on a
  sample, with one full baseline at the start and one full run at the end; (3) `scripts/files_you_own.py` runs in
  the dispatch prefix before the agent's first command; (4) `scripts/test_timing.py` marks a run `busy` when
  another cargo starts during it; (5) the run script reads `kanban.md` at each step, so a discovered card is
  seen; (6) a receipt's suite figure names its command and scope; (7) the six stale advisory values in
  `scripts/verify-baselines.env` are updated.
- **Confirmed 2026-12-03:** the operator reviewed the seven at the STC-45 intake and keeps all seven as they are.

## 4. A WYSIWYG Markdown editor (MDXEditor) for the text box fields

- **Raised:** 2026-12-03 by the operator: *"In our text box fields like the bio, notes, and campaign manager - I want to bring in mdxeditor so that users can make use of a wysiwyg experience to update/create/edit the markdown that lives under the hood."*
- **What:** the user edits formatted text and sees the result as they type (WYSIWYG). The stored value stays Markdown.
- **Fields the operator named:** the character bio, the character notes, the campaign manager. "like" means the list is not closed; the scoping session makes the full list.
- **What the repo has today** (each line carries its command, run 2026-12-03 at `dbf1b52b66`):
  - MDXEditor is not a dependency: `grep -c -i mdxeditor apps/desktop/package.json` prints `0`.
  - The campaign tabs already have a Markdown editor built on CodeMirror (`apps/desktop/src/editor/MarkdownEditor.tsx`, SD decisions §18), with live preview, a toolbar, `[[wikilinks]]`, image drop and autosave. Its four users: `grep -rIl MarkdownEditor apps/desktop/src | grep -v "test\|editor/"` prints `AdventureLogTab.tsx`, `WikiTab.tsx`, `PartyResourcesTab.tsx`, `MapsTab.tsx`.
  - Plain `<textarea>` fields are in 7 non-test files: `grep -rIl "<textarea" apps/desktop/src --include=*.tsx | grep -v test`.
- **Open questions for the scoping session:**
  - Q-4.1: **RULED 2026-12-03**, the operator: *"everywhere you put codemirror, let's replace with mdxeditor. replace all."* MDXEditor replaces the CodeMirror editor on the campaign tabs and goes into the plain text boxes. The app has one editor. The `@codemirror/*` and `@lezer/markdown` dependencies leave `apps/desktop/package.json` when no file imports them. The replacement keeps what the CodeMirror editor does today: `[[wikilinks]]` with completion and open-on-click, image drop into `Attachments/`, autosave, the read-only limit (`MAX_EDITABLE_BYTES`), and the byte round trip (`editor/roundTrip.ts`).
  - Q-4.2: the closed list of fields.
  - Q-4.3: the printed sheet. Bio and notes print on paper; the print path must render the Markdown these fields now hold.

## 5. A PCGen import fails for a real character (Olaf, a Skald)

- **Raised:** 2026-12-03 by the operator: *"we have some problems with imports. here is an example from trying to import a pcgen file for the olaf character"*, with the app's message. The message starts `Import failed:` and names three refusals.
- **The file:** `~/workspace/outbox/codex/samples/Olaf Dazzlespark Boddason.pcg` (the operator, 2026-12-03). It is outside the repo. PCGen `6.08.00 RC8`. Its class lines: `grep -a "^CLASS:" "<file>"` prints `Skald|LEVEL:8` and `Shifter|LEVEL:1`; `grep -a -c "^SPELLNAME:"` prints 18 and `grep -a -c "^EQUIPNAME:"` prints 71. A second sample, `Aonghus Macleod.pcg`, is in the same folder.
- **Olaf is a multiclass character (Skald 8 / Shifter 1). RULED 2026-12-03**, the operator: *"there is no such thing as an unsupported mix."* Every mix of classes a player can build is supported. The engine has a gate that can refuse one: `is_supported_multiclass_mix` in `src/rules_core/pilot_compute/class_occult_and_psionic.rs`, which passes only when `multiclass_fold::multiclass_mix_rejections` is empty (since SD-36 F3b it admits every class "with a chassis"). The only rule the game itself has here stays: a prestige class cannot be a character's first class. **Candidate card:** a census of every class against `multiclass_mix_rejections`; each class it can reject is a card with the cause, and Skald 8 / Shifter 1 is the first named case. Not confirmed: that this mix is rejected today.
- **Q-5.3: RULED 2026-12-03**, the operator: *"3. - not in the repo."* The Olaf file stays out of the repo. **Lead defaults, not ruled:** the Olaf run is a check on this machine that reads the path from an environment variable and fails, not skips, when the variable is set and the file is absent; because a check that only runs here proves nothing in CI, each of 5a, 5b and the mix census also has a test on a small PCGen file we write ourselves (no personal content, in the repo) that has the same shapes: a worn magic armor, a shield, a ring, a container, a Skald spell from a later book, two classes.

### 5a. Worn items the import path "holds no numbers for" (9 items; the message prints the list twice)

- **The message:** `<item> is worn, and this path holds no numbers for it`, for: Light Steel Shield (Base), Backpack (Masterwork), Bag of Holding (Type II), Celestial Armor, Outfit (Cold-Weather), Helmet, Muleback Cords, Pouch (Belt), Ring of Protection +2. It is printed once under "baseline combat totals" and once under "selected skill modifiers".
- **Where it comes from:** `worn_items_this_path_cannot_read` in `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs`. Its own comment says this path has no corpus: it knows the Chain Shirt and the weapon table and nothing of any other armor or a shield, and that "the corpus path, which the sheet reads, resolves them".
- **So the defect is:** the import is refused by a path that knows less than the sheet does. A backpack, a belt pouch and a cold-weather outfit have no combat number at all, and they block the import too.
- **Requirement:** a PCGen character that wears items the sheet can read imports. The import is judged by what the sheet's own path can resolve.

### 5b. Six Skald spells refused as "not on the real PF1 Bard spell list"

- **The spells:** Allegro, Blistering Invective, Chord of Shards, Compel Hostility, Masterwork Transformation, Tap Inner Beauty.
- **Where it comes from:** `unmet_skald_known_spell_conditions` in `src/rules_core/pilot_compute/class_bard_skald.rs`, which reads the Rust list `bard_spell_list::BARD_SPELL_LIST`.
- **Evidence the list is short, not the character wrong:** all six are in the repo's own spell-list data for later books. For each name, `grep -rl "<name>" data/rules_tables/*/spell_list/SPELL_LIST.json` prints: Allegro, Chord of Shards, Masterwork Transformation → `ultimate_magic`; Blistering Invective, Compel Hostility → `ultimate_combat`; Tap Inner Beauty → `inner_sea_gods`. Not confirmed: that each file lists the spell for the Bard.
- **Requirement:** a class's spell list is every book's list the app holds, not one book's. Lead's reading: the same shape is likely for every class with a Rust spell list, so the card starts with a census of every class list against the data, not with these six spells.

### 5c. The import is all or nothing, and the message is not readable

- **What happens:** one refusal fails the whole import. The message is one paragraph with no line breaks; it lists the supported classes in full and repeats the item list.
- **Requirement (lead's reading, the operator rules):** the import brings the character in, and names what it could not place, one line per thing, in plain words. This is section 2a's rule and the Custom tab applied to import: a paper sheet with a named gap is of more use than no sheet.
- **Q-5.1: RULED 2026-12-03.** The operator: *"these errors need to be far and few between. We need to be able to deal with it. Let's add something to notes that says "Import Errors" the clearly lists what failed to import - AND create an issue automatically in github after prompting the user to approve reporting the import issue."*
  - **The import does not fail on a thing it cannot place.** The character comes in.
  - **"Import Errors" in the character's notes:** a section with that heading that lists each thing that did not import, one line per thing, in plain words (the item or spell, and why).
  - **A GitHub issue for the import problem:** the app asks the user to approve the report first. With a yes, the issue is made; with a no, nothing leaves the machine.
  - **"Far and few between":** 5a and 5b are fixed at the cause, so a real character seldom reaches this path. The notes section and the report are for what is left, not a stand-in for the fix.
- **Q-5.2: RULED 2026-12-03.** The operator: *"2. we have already made a reporting tool that uses the codex-web site as a proxy for doing reports without a github account - use that."* The lead's question was wrong: the service it called new work exists.
  - **The tool:** `apps/desktop/src-tauri/src/report_api.rs` (`send_report`; the web side calls it through `apps/desktop/src/boundary/sendReport.ts`). It sends `POST https://campaign-codex.org/api/report` from Rust with the `x-codex-key` header; the user needs no GitHub account. A report has a `kind` (`bug` or `enhancement`), a `title` and a `body`.
  - **The import report uses it as it is:** after the user approves, the app sends one `bug` report through `send_report`. No new service, no browser hand-off.
- **Limits the cards must respect** (from `report_api.rs`):
  - the body is under 8 KB (`MAX_BODY_BYTES`). A long list of failed things is cut to fit, with a line that says how many more there are; the full list is always in the notes' "Import Errors" section.
  - a build without `CODEX_REPORT_KEY` (any build that is not a release build) cannot send. The dialog then says so with the tool's own reason; the "Import Errors" notes section is written either way.
  - the outcomes no network, timed out and rejected are shown to the user as they are; none reads as sent.
- **Lead defaults, not ruled:** the issue is public, so its body carries the failed item and spell names, the class and level, the app version and the PCGen version, and never the character's name, bio, notes or the file itself; the approval dialog shows the exact text before it is sent; one report per import, not one per failed thing.

### 5d. More PCGen character files for import tests

- **Raised:** 2026-12-03 by the operator: *"can you scour the internet to find more pcg files that we could use for import testing? are there any files in the pcgen repo itself that were used for testing there?"*
- **PCGen's own test files: yes, and we already hold them.** The pinned oracle checkout (`scripts/pcgen-oracle-pin.env`, sparse path `code/testsuite/PCGfiles`) has 42 `.pcg` files there (`find "$PCGEN_REPO_DIR/code/testsuite/PCGfiles" -name "*.pcg" | awk 'END{print NR}'`). By the `GAMEMODE:` line of each: 23 are 3.5e, 11 are 3e, 2 are Modern, 1 is a test mode, and only **4 are Pathfinder** (`pf_Cleric` Cleric 3, `pf_Paladin` Paladin 6, `pf_Rogue` Rogue 12, `pf_goldielocks` a dragon) and **3 are Starfinder** (`sf_mechanic` Mechanic 20, `sf_mechanic_drone`, `sf_soldier` Soldier 10). Our tests already read this folder (`grep -rIl "testsuite/PCGfiles" --include=*.rs .` prints 7 files). None of the 4 is a multiclass character, a class from a later book, or a character with worn magic items of Olaf's kind (lead's reading from the class lines; the gear was not read).
- **Public files on GitHub** (GitHub code search through `gh api search/code`, 7 queries on `extension:pcg` with `GAMEMODE:Pathfinder_RPG`, `GAMEMODE:Pathfinder`, `GAMEMODE:Starfinder` and four class names, 2026-12-03; code search does not index every repo, so this is a floor): 19 files that are players' own characters, in 6 repos.

  | Repo | Files | Licence | Last push |
  |---|---|---|---|
  | `bernerbrau/pathfinder-characters` | 6 | none | 2020-05-22 |
  | `tympaniplayer/PathfinderCharacters` | 5 | none | 2014-12-02 |
  | `sloboda/wadagen` (`tests/Testdata/party_l1/`) | 4 | not a standard one | 2013-04-21 |
  | `andrewmains12/D_D` | 2 | none | 2026-04-28 |
  | `skylarhiebert/pcgen-homebrew` | 1 | none | 2018-09-21 |
  | `SpiderManAPV/customPCGen` | 1 | LGPL-2.1 | 2018-05-10 |

  Nothing was downloaded. Their classes, levels and PCGen versions are not read yet.
- **The web outside GitHub:** three searches found no pack of Pathfinder `.pcg` files. Paizo's pregenerated characters are PDFs. Forum threads share single files only.
- **The limit:** a repo with no licence gives no right to copy its files, and these are other people's characters. So, like Olaf (Q-5.3), they can be fetched to this machine for a local run and cannot be committed to our public repo.
- **A third source, ours to make:** PCGen itself can build characters, and the repo already drives it (`crates/codex-ingest/tests/pcgen_runner_wrapper.rs`, `scripts/oracle_harness/eqm-fixtures/*.pcg`). Files we build are ours to commit, and we choose the shapes: one per class, the multiclass mixes, the worn-item kinds.
- **Fetched 2026-12-03**, the operator: *"grab all the ones you can find and stick them in that same local samples folder"*. 36 files are in `~/workspace/outbox/codex/samples/github/<owner>__<repo>/<path in the repo>` (`find ~/workspace/outbox/codex/samples/github -name "*.pcg" | awk 'END{print NR}'` prints 36). They are outside the repo and stay there. Read from each file's `GAMEMODE:`, `VERSION:` and `CLASS:` lines:
  - **20 are players' own characters**, all Pathfinder: the 19 above and `chrisdolan/pcgen-android`'s `Hrig-5.17.pcg` (Barbarian 14). Classes: Fighter, Rogue, Paladin, Cleric, Wizard, Barbarian, Druid, one animal companion, one familiar, one file with no class line. One has two classes: `kiki.pcg`, Rogue 5 / Shadowdancer 2 (a prestige class). PCGen versions run from 5.16.4 to 6.08.00 RC8.
  - **16 are copies of PCGen's own test characters** from older forks (`PCGen/gmgen`, `PCGen/pcgen-deprecated`, `pcgen-reorg/pcgen`, `aroni125/pcgen-svn`). 3 are byte-for-byte the files in our pinned checkout; the others are the same characters saved by older PCGen versions.
  - **What this set does not hold:** a class from a book after the core rulebook, or a mix of two base classes. Olaf stays the only sample of both. So the set tests old file versions and core classes; it does not test what broke for Olaf.
- **Q-5.4: RULED 2026-12-03.** The operator: *"yes, let's build our own set. one for each character class. randomize the level between level 1 and level 20. include at last a half a dozen multi-class characters. Try to find on the internet some common buildouts for each of these classes that use real equipment. A bunch of level 1 characters using regular leather armor will not expost problems. We need to employ specialized armors, armor, and equipment - especially making use of slots on every single test character"*

### 5e. Our own import test set, built with PCGen and committed

- **One character for each character class** the app offers for Pathfinder. The closed class list is derived by a command when the card is written, not typed by hand.
- **Level:** random from 1 to 20 for each character. Lead default: the random seed is fixed and written in the generator, so the set is the same on every build; and the levels are checked to cover low, middle and high (a draw of twenty level-2 characters is drawn again).
- **At least six multiclass characters.** Lead default: they cover two base classes, three classes, a base class with a prestige class, a caster with a non-caster, and two casters; Skald with Shifter (Olaf's mix) is one of them.
- **Builds come from real play.** For each class, a common build found on the internet (a build guide or a posted character), with its real feats and its real equipment. The source link of each build is recorded next to the character.
- **Equipment is the point of the set.** No character is a level-1 character in plain leather armor. Each one wears and carries what a real character of its level has:
  - special and magic armor and shields (a named armor such as Celestial Armor, a special material such as mithral or dragonhide, an enhancement bonus, an armor special ability);
  - magic and masterwork weapons, with special abilities and materials;
  - **every test character uses its body slots.** The engine's slots are `Armor, Shield, Belt, Body, Chest, Eyes, Feet, Hands, Head, Headband, Neck, Ring, Shoulders, Wrist, WieldMain, WieldOff` (`BodySlot` in `src/rules_core/body_slots.rs`). Lead default: a character of level 8 or higher fills every slot its build can use, a lower one fills what its wealth by level buys, and across the set each slot is filled by at least three different items;
  - containers with contents (a backpack, a belt pouch, a bag of holding) and gear with no combat number (an outfit, cords), because those are the shapes that failed for Olaf (5a).
- **How the files are made:** the repo already writes `.pcg` text and has PCGen load and export it (`scripts/oracle_harness/charbuild_remainder_generate.py`, `sf_parity_builds.py`, `pcg_import_parity/run.sh`). The set uses that way, so PCGen itself has accepted each file and its export is the oracle the import is compared with.
- **What the set proves, and what it does not** (AGENTS.md rule 7): it proves the import for the classes, mixes, items and slots it holds. It does not cover archetypes, races beyond those the builds use, or an item no build wears, unless a build is chosen for that. The card states the items and archetypes the set leaves out, by count and command.
- **Acceptance:** every file of the set imports with an empty "Import Errors" section, and the imported sheet agrees with PCGen's export of the same file. A file that does not is a card with its cause, not an exemption.

### 5f. Drizzt Do'Urden: built in PCGen, imported, and kept as a starter character

- **Raised:** 2026-12-03 by the operator: *"and a cherry on top: I also want Drizzt Do'Urden. Let's make that in pcgen, do the import, and leave that as a starter character going forward."*
- **What:** build the character in PCGen, bring it in through the import of item 5, and add it to the starter characters the app ships (`restore_starter_characters`; `apps/desktop/src/characterHub/starterCharactersModel.ts`, `boundary/restoreStarterCharacters.ts`).
- **Why it is a good test:** the published character is a three-class mix (lead's memory of the 3rd-edition printing, not checked: Fighter 10 / Barbarian 1 / Ranger 5) with two named magic scimitars wielded together, magic armor, and filled body slots. It tests the mix ruling (item 5), two-weapon fighting, and the slot rules of 5e in one character.
- **The open point, which the operator rules:** Drizzt Do'Urden is a character that Wizards of the Coast owns. The name, his story, his panther Guenhwyvar, and the names of his scimitars (Twinkle, Icingdeath) are that company's Product Identity; they are not Open Game Content. This repo is public and the app is given to testers, and the repo's own rule is to strip Product Identity names from what ships (`docs/governance/ogl-pi-blacklist.md`; item 1a of this intake is that rule at work). A shipped starter character with this name is the same kind of name we remove from the data.
- **Q-5.5: RULED 2026-12-03, (b): he ships under his own name.** The operator: *"people have been posting builds of Drizzt for 20 years. I'm not worried about including him as content in our app. Let's bend the rules on this one. I especially want to pursue this because there will certainly be some things that we need to employ customized rules and overrides in order to get correct."*
  - **This is one exception that the operator grants, not a change of the rule.** The Product Identity rule stays for the data and for every other name. The lead stated the risk on 2026-12-03 and the operator accepted it.
  - **The exception is written down where the rule lives:** a dated entry in `docs/governance/ogl-pi-blacklist.md` (the operator owns that file) that names this one character, what it covers (his name, the names of his companion and his two scimitars, on this one starter character), and who granted it. If a licence gate or test reads the starter characters, it gets this one named entry; the gate is not turned off.
  - **What stays out:** no text copied from a book or a novel (his story, a stat block's wording). The bio is our own short words.
- **His second purpose, from the same ruling:** he is the proof case for the custom rules and overrides. Where the Pathfinder rules and the app cannot make him correct, the build uses the Custom tab: the adds with notes of section 2a, custom items for his scimitars and armor, and the prerequisite switches. **Each such use is listed in the card's receipt** with its note, so the list is also the record of what the app could not do by its own rules. A thing that should have worked by the rules and did not becomes a card, not a custom entry.
- **Acceptance:** the PCGen file is built and kept; the import brings him in with an empty "Import Errors" section, or with errors that each have a card; he is in the starter characters and "Restore starter characters" restores him; his printed sheet agrees with PCGen's export, except for the listed custom entries.
- **The drow race is required**, the operator, 2026-12-03: *"yes, we better have the drow race because one of my testers is playing a drow."* The app holds it: `ls data/sheet_rules/*/race | grep -i drow` prints `drow.json` and `drow_noble.json` (Advanced Race Guide), and `apps/desktop/src/characterHub/raceRoster.ts` names drow in its roster. Not confirmed: that a drow character creates, imports and prints with every racial trait correct (darkvision, light blindness, spell resistance, spell-like abilities, weapon familiarity). **Candidate card:** a drow character is one of the test set of 5e and its sheet is compared with PCGen's export, because a tester plays one.
- **Also to settle in scoping:** which printing the build follows (he is a D&D character; the Pathfinder build is our conversion).

## 6. An imported character is wrong on the sheet (Aonghus, Swashbuckler 10 / Gunslinger 1)

- **Raised:** 2026-12-03 by the operator, after an import of `~/workspace/outbox/codex/samples/Aonghus Macleod.pcg`: *"potions cmae in as postion, you need to look into the description/fine print to see that is' cure serious wounds, light wounds, etc. Spidersilk body suit doesn't show up on the defense screen. Damage in weapons is not calculated correctly, for instance - slashing grace feat lets you use dexterity bonus instead of strength - it should be a +8. The to-hit isn't listed. There are 3 attacks at Aonghus's level, each attack has a different to-hit. The Crit range on mourn is incorrect. The Darkwood Buckler came through as a Light Wooden Shield on the weapons tab. I'm not sure what the pcgen file looks like on the inside, but if necessary - build a pdf that shows all the completed values and compare the finished result on the pdf versus the resultant import. Do this with all the test characters that we generate."*
- **The import worked and the sheet is wrong.** This is a different defect from item 5 (the import refused): nothing told the operator; they found each one by eye.

### 6a. The seven defects the operator named

PCGen's own values for this character are in `~/workspace/outbox/codex/samples/parity/Aonghus Macleod.txt` (PCGen's export, made by `scripts/oracle_harness/pcg_import_parity/run.sh --operator`).

| # | What the operator saw | What PCGen says | Lead's first reading of the cause (read, not run) |
|---|---|---|---|
| 1 | A potion's name is only "Potion"; the spell is in the fine print | `pcg.gear.18=Potion of Cure Moderate Wounds` qty 2, `pcg.gear.19=Potion of Cure Light Wounds` qty 4 | the import keeps the base item's name and drops the name PCGen gives the made item |
| 2 | The Spidersilk Bodysuit is not on the defense screen | `AC.ARMOR=3`, `AC.TOTAL=24` | the worn armor's bonus does not reach Armor Class |
| 3 | Mourn's damage bonus is wrong; Slashing Grace gives Dexterity to damage; it should be +8 | `WEAPON.0.DAMAGE=2d4+8` | the feat's "Dexterity instead of Strength" is not applied to the damage of the chosen weapon |
| 4 | No to-hit is listed | `WEAPON.0.TOTALHIT=+20/+15/+10` | the weapons tab prints no attack bonus for the weapon |
| 5 | Three attacks, each with its own to-hit, are not shown | the same line: `+20/+15/+10` | the iterative attacks of a high base attack bonus are not printed |
| 6 | Mourn's critical range is wrong | `WEAPON.0.CRIT=17-20`, `WEAPON.0.MULT=2` | a wider range (keen, or Improved Critical) is not applied to the weapon's base range |
| 7 | The Darkwood Buckler is "Light Wooden Shield" on the weapons tab | `WEAPON.1.NAME=*Darkwood Buckler` | the import maps the item to a table row of another shield and takes that row's name |

Not confirmed: each cause. Each card starts with a failing test on this file.

### 6b. A comparison already exists, and it let all seven through

- **The instrument:** SD-42 E1.7 built it. `scripts/oracle_harness/pcg_import_parity/run.sh` has PCGen export a file's finished values; `crates/codex-ingest/tests/pcg_import_parity.rs` compares them with the import. For Aonghus the result is `~/workspace/outbox/codex/samples/parity/explained_desktop.tsv`.
- **What it holds for Aonghus:** 28 rows of difference (`awk -F'\t' 'NR>1{c[$5]++} END{for(k in c) print c[k], k}' explained_desktop.tsv` prints `20 fixable` and `8 codex-rule`). Its first row is defect 2: `ac  24  19  fixable`.
- **Two faults of the instrument, which are this item's real subject:**
  1. **A known difference is written down and the gate stays green.** 20 rows say "fixable" and were not fixed. A list of explained differences is a warning, not a control (AGENTS.md rule 8).
  2. **It is too narrow.** `grep -i "mourn\|buckler\|crit\|damage" explained_desktop.tsv` prints nothing: it does not compare a weapon's damage, its critical range, its iterative attacks, or an item's name. So defects 1 and 3 to 7 were never looked at (AGENTS.md rule 7).

### 6c. Requirement: compare every finished value, for every test character

- **Every test character** (the set of 5e, Drizzt of 5f, and the local samples: Olaf, Aonghus, the fetched files) has its imported sheet compared with PCGen's finished values.
- **Every value the sheet prints is compared:** each ability score and modifier, hit points, each Armor Class figure and its parts, saves, base attack bonus, CMB and CMD, initiative, speed, each skill total, and for each weapon its name, each attack's to-hit, its damage, its critical range and multiplier; each item's name, quantity and place; each spell known and prepared, per day counts and DCs; each feat and class feature by name.
- **A difference fails the test.** There is no "explained" file that passes. A real rule difference between Codex and PCGen is allowed only as a named entry that the operator rules on, with the rule quoted; the lead's default for the 8 `codex-rule` rows is that each is put to the operator once.
- **The form of PCGen's values.** The operator: "if necessary - build a pdf". Lead default: PCGen's value export (the text the harness already makes) is what the test reads, because a machine can compare it exactly; PCGen's PDF sheet of each character is also made and kept next to it, for a person to read beside our printed sheet.
- **Candidate cards:** the seven of 6a; the 20 `fixable` rows of the existing file (those not among the seven); the wider comparison; the fail-on-difference gate.

### 6d. The weapons tab shows no to-hit, and a ranged weapon shows no range bands (its own item, not only an import defect)

- **Raised:** 2026-12-03 by the operator: *"i don't want this to get lost in the shuffle with weapons - it isn't showing the to-hit bonus. nor do i see range bands - ie: rifle has a to-hit of X at range 1, Y at range band 2, Z at range band 3."*
- **This stands by itself.** It is true for a character made in the app as well as an imported one, so it is not closed by the import cards of 6a. Rows 4 and 5 of 6a point here.
- **Requirement 1, to-hit:** each weapon on the weapons tab and on the printed sheet shows its total attack bonus, and each iterative attack with its own bonus. PCGen for Aonghus: Mourn `+20/+15/+10`; Rifle (Pepperbox) `+18/+13/+8`.
- **Requirement 2, range bands:** each ranged and thrown weapon shows its range increment and a row of bands, each with the distance and the to-hit at that distance. The rule (Pathfinder Core Rulebook, "Range Increment"): each full increment past the first gives a cumulative -2 on the attack roll; a thrown weapon reaches 5 increments and a projectile weapon 10. So a rifle prints its to-hit at band 1, band 2 (-2), band 3 (-4), and so on to its last band.
- **This is a printed rule, not a simulation** (the standing rule: the sheet prints what the player reads at the table). The bands are a small table next to the weapon.
- **Firearms (lead's reading, the card confirms from the rules data):** an early firearm attacks touch Armor Class inside its first range increment and has a maximum of 5 increments; the band row says which bands are touch attacks, and the weapon shows its misfire value and capacity. Aonghus carries two (the pepperbox rifle and the dragon pistol of a cane sword pistol), so he is the test.
- **What the app has today:** `apps/desktop/src/characterHub/weaponsTabModel.ts` holds a weapon's enhancement to attack (`enhancementAttack`) and its critical range, and no total attack bonus and no range field (`grep -n -i "attack\|toHit\|to_hit\|range" weaponsTabModel.ts`). The engine does compute a weapon's attack: SD-42's comparison has a row `weapon.pepperbox_rifle.attack  18  13` (PCGen 18, Codex 13), so the number exists, is wrong for this weapon, and is not shown.
- **Not in PCGen's export today:** the harness's export has no range increment and no per-band line. The wider comparison of 6c adds the range increment to the template; the per-band values are checked against the rule, since PCGen does not print them.
- **Candidate cards:** the total to-hit and iterative attacks on the tab and the printed sheet; the range increment and band table; the firearm lines; the rifle's attack of 13 against PCGen's 18.

## 7. The import puts things in Custom that have a home, and items are missing from our data

- **Raised:** 2026-12-03 by the operator, on the Aonghus import: *"I see a lot of things imported into Custom as well. For example: Notes was printed in custom. Bio was printed in custom. Language was printed in custom. And of course the missing records like spidersilk body suit, ioun stones, etc - that tells me we are still missing a lot of items in the database."*

### 7a. Things with a home of their own land in Custom

- **Notes** go to the character's notes field, **the bio** to the bio fields, **languages** to the character's languages. None of them is a custom record.
- **Requirement:** the import puts each thing PCGen holds in the field the app has for it. Custom is only for a thing that has no field and no record in our data. Lead default: the card starts with a list of every kind of line a `.pcg` file can hold and the app field it goes to, so the three the operator named are not the only ones checked.
- **Tie to item 4:** bio and notes become Markdown in the MDXEditor fields; PCGen's own line codes (`&nl;`, `&colon;` in the Aonghus file's notes) are turned into plain text and line breaks on the way in.

### 7b. An item that is not matched is one of three different cases

Read from the Aonghus file's `EQUIPNAME:` lines and our data, 2026-12-03 at `acccebcff8`. For a name, `find data/sheet_rules -iname "*<name>*" | wc -l`:

| Case | Example in Aonghus | What is true | What to do |
|---|---|---|---|
| **The player's own item** | Mourn, Haggis, Kilt, Fine Scotch (Bottle) | made by the player in PCGen; in no book | Custom is correct. It keeps the player's numbers (Mourn: the estoc's dice, its critical range). |
| **In our data, not matched** | Ioun stones: `ioun_stone` prints 84 files, yet "Pink Rhomboid Ioun Stone" and "Ioun Stone (Mulberry Pentacle - Cracked)" land in Custom. Darkwood Buckler: prints 1 file (`core_rulebook/equipment/darkwood_buckler.json`), yet it shows as Light Wooden Shield (6a row 7) | the record exists; the import does not find it by PCGen's name | a matching defect in the import, not a data gap |
| **Not in our data** | Spider-silk Bodysuit: `spidersilk` prints 0. Estoc (Mourn's base weapon): `estoc` prints 0 | the book is not ingested. In the pinned PCGen data the bodysuit is in `paizo/player_companion/adventurers_armory_2` and the estoc in `paizo/player_companion/melee_tactics_toolbox`; neither folder is in `data/sheet_rules` | a data gap: a book to bring in |

- **The operator's reading is right for the third case and too wide for the second:** some "missing" items are in the data and are not found.

### 7c. Requirement: know how much is missing, by a count, before fixing by example

- **A census of equipment:** every equipment record of the pinned PCGen Pathfinder data, by book, against our data: held, or not held. The result names the books that are not ingested and how many items each has. No figure is written here because the census has not run.
- **A census of the import's matching:** for every item of every test character (5e, Drizzt, Olaf, Aonghus, the fetched files): matched to a record, the player's own, in our data and not matched, or not in our data. The second and third counts are the work.
- **Candidate cards:** the field routing of 7a; the name matching (ioun stones, PCGen's "base item (variant)" names, special-material items such as the darkwood buckler); ingestion of the books the census names, Adventurer's Armory 2 and Melee Tactics Toolbox first because a tester's character needs them.
- **Q-7.1: RULED 2026-12-03, (b): every Paizo book.** The operator: *"2. We should already have all of them in, anything missing is a huge bug"*.
  - **Ruling:** every Paizo Pathfinder book the pinned PCGen data holds is in our data. A book that is not is a defect of this package, not a later wish.
  - **A first measure, which says the gap is large.** By folder name only: our data has 38 book folders (`ls data/sheet_rules | grep -v "^_" | wc -l`); the pinned PCGen data has 217 Paizo folders that hold a `.pcc` file (`find "$PCGEN_REPO_DIR/data/pathfinder/paizo" -name "*.pcc" -printf '%h\n' | sort -u | awk -F/ '{print $NF}' | sort -u | wc -l`); 181 of those names have no folder of the same name in ours (`comm -13` of the two sorted lists). **This is an estimate, not the census:** a folder is matched by its name only, a book of ours may hold several PCGen folders, and a PCGen folder may be an adventure path volume or a small web supplement with a handful of records. The census of 7c gives the real figure, in books and in records.
  - **So "we should already have all of them" is not what the repo holds today.** The lead says this plainly so the scope is set on the real number. The adventure paths (`ap7` to `ap118`), the Player Companion line (which has both of Aonghus's missing items) and the Campaign Setting line are the bulk of the 181 names.
  - **Size (an estimate from the lead's notes of the SD-36 book ingestion, about 1.5 to 2 hours a book, most of it fixed cost per book):** 181 books at that rate is some 270 to 360 hours of run time, which is past the 7-day run limit, so this is planned as its own epic with a generic pass over all books (not one lane per book) and a per-book cost measured on the first book before the rest are dispatched.
  - **Order inside the epic (lead default):** the books the test characters and the operator's testers need first (Adventurer's Armory 2, Melee Tactics Toolbox), then the rest by the count of records each holds.
  - **What every new book brings with it** (SD-27's rule, unchanged): the licence strip of Product Identity names, and the per-book count files.
- **The game system, confirmed 2026-12-03.** The operator: *"Let me also make sure that we are talking about pathfinder 1e books. not starfinder and other game systems. Not older versions of D&D 3.0, etc. I'm shocked that the number is so high"*. Yes: every figure in this item is from `$PCGEN_REPO_DIR/data/pathfinder/paizo`, which is PCGen's Pathfinder 1st edition data from Paizo. Starfinder is a different folder (`data/starfinder`); D&D 3.0 and 3.5 data are not in our pinned checkout at all (`PCGEN_ORACLE_SPARSE_PATHS` in `scripts/pcgen-oracle-pin.env`).
- **A second measure, by size, which explains the high number.** Every folder under `paizo/` that holds a `.pcc`, with the count of data lines in its `.lst` files (a line that is not a comment, not blank and not a `SOURCE` line; a stand-in for records, not a record count) and "have" when a folder of the same name is in `data/sheet_rules`:

  | Paizo line | Have: folders | Have: lines | Lack: folders | Lack: lines |
  |---|---|---|---|---|
  | Roleplaying Game (the hardcover rulebooks) | 24 | 83,930 | 64 | 9,450 |
  | Campaign Setting | 12 | 9,615 | 33 | 4,540 |
  | Player Companion | 0 | 0 | 118 | 18,828 |
  | Adventure Path | 0 | 0 | 46 | 4,126 |
  | other | 0 | 0 | 2 | 4 |
  | **all** | **36** | **93,545** | **263** | **36,948** |

  - **By folders we lack most; by content we hold most:** 93,545 of 130,493 lines, about 72%. The 263 folders we lack hold about 28%, and 165 of them have fewer than 100 lines each (`awk -F'\t' '$3=="lack" && $4<100'` on the per-folder table). The hardcover rulebooks, which are the large books, are in.
  - **The largest folders we lack:** `core_essentials` (5,143 lines; lead's reading, not checked: a PCGen bundle that repeats core content, so it may not be a real gap), `adventurers_armory_2` (1,066), `blood_of_the_beast` (949), `pathfinder_society_field_guide` (808), `seekers_of_secrets` (658).
  - **Why 263 here and 181 above:** the first measure counted distinct folder names; this one counts every folder, and some names repeat under more than one line. Both match by name only. The Roleplaying Game line's 64 "lack" folders are suspect for the same reason (a hardcover of ours may be split into several PCGen folders). The census of 7c settles it.
  - **What this means for the size estimate above:** the cost per book is mostly fixed, so many small books still cost run time; but the content to bring in is about a quarter of what PCGen holds, not four fifths. The hours stay an estimate until the first book is measured.
- **Q-7.3: RULED 2026-12-03, the package is split.** The lead asked how to size STC-45; the operator: *"1"* (the split).
  - **In STC-45:** every item of this intake; the two books the testers' characters need (Adventurer's Armory 2, Melee Tactics Toolbox), plus any other book a test character of 5e or 5f needs; and **both censuses of 7c**, because the equipment census is what sizes the book work.
  - **In STC-47** (first ruled as STC-46; moved by `decisions.md §11d`): every other Paizo Pathfinder 1e book we lack. It is written into `docs/stc/stc-47-intake.md` as item 1. This is a planned split of a ruling made today, ruled by the operator before the scope is frozen; it is not a blocker pushed forward. The ruling "anything missing is a huge bug" stands and STC-47 carries it.
- **Q-7.2: RULED 2026-12-03.** The operator: *"put the extra publishers in stc-46."* The Pathfinder 1e data of the publishers other than Paizo goes to STC-47 (`docs/stc/stc-47-intake.md` item 2; moved from STC-46 by `decisions.md §11d`). Not in STC-45.

## 8. Spells: two kinds of caster, the printed spell page, filters, item spells (operator, 2026-12-03)

The operator, in full:

> "with regard to the overrides and spells. There are some problems. There are two types of casters in
> pathfinder. You have your Wizard type, that uses a spellbook. And you have your Sorcerer type that knows the
> spells. A wizard must choose exactly which spells to study from his/her spellbook each day. Every level the
> wizard type get's additional spells to add to the spellbook. The wizard may also add spells from another
> spellbook, including spells the wizard is not qualified to cast yet. In our spellbook for wizard, we should
> stipulate how many spells of each level the user may cast each day. On the printout, just provide some tick
> boxes that lets the user denote what they are using that day with a pencil, there is no need to provide an
> interface for selecting each days spells in the ui. When adding a spell, we need to provide more filters - the
> domain and the level to help narrow things down. Now with a sorcerer, those types know a spell and can cast
> anything they know up to the limit per day. They may learn extra spells, although they can choose to forget
> spells and learn different ones - we have already discussed this player managed mechanic. We need to provide a
> space on the printout for that simply shows the number of spells of each level known each day and some boxes
> to tick as they use them. Like with the wizard, we need to show schools of magic and levels as filters. Unlike
> wizard types, we need to cap what they are able to learn at each level and include a custom override for
> special situations. There are also situations where a magic item might let a person 'cast' a spell - maybe
> flying boots as an example. We should print those rules on the spellbook page (and note the spell under and
> items section in the ui and provide ticks for the number of times per day it may be used. the rest of the ui
> needs to divide the level 0, 1, 2, etc into their own sections (without a need to show divinity) Spells also
> needs to show the codes for how they are cast - pcgen shows a V for vocal as an example. This is necessary
> because the user might have their hands tied or be gagged which prevents the spell from being cast."

What this rules:

- **8a. Spellbook casters (the Wizard kind).** The spellbook has **no cap**. It may hold a spell the character
  cannot cast yet. The app states how many spells of each level the character may cast each day. The app has
  **no screen for choosing the day's spells**; the printed page has tick boxes.
- **8b. Casters who know spells (the Sorcerer kind).** The spells known at each level are **capped**. The
  override is a Custom tab add, with a note (item 2a). The printed page shows the number per level and tick
  boxes for use.
- **8c. The add-spell window** filters by level and by school (and by domain where a class has domains).
- **8d. Item spells.** A magic item that lets the wearer cast a spell: the Spells tab has an Items section with
  the spell and its uses per day; the printed spell page prints the rule and tick boxes.
- **8e. The Spells tab** has one section per spell level (0, 1, 2, …).
- **8f. Component codes** (V, S, M, …) show for each spell on the tab and the printed page.

**8g. Two ways into a spellbook (operator, later the same day).**

> "i would suggest that you have two avenues for wizard types (and other classes follow this as well so you need
> to evaluate which is which on the spellcasters). An add to spellbook option which is capped per level and only
> allows spells from their current levels, and a copy from spellbook which isnt capped and allows everywhere.
> The user will handle for themselves spellcraft checks on if they can add something in or not."

- **Add to spellbook:** the spells the class gives at each level. Capped per level. Only spell levels the
  character can cast now.
- **Copy from a spellbook:** not capped. Any spell level on the class list. The app makes no Spellcraft check;
  the player does that at the table.
- Other classes work the same way (for example the Magus, the Witch's familiar, the Alchemist's formula book).
  E8.1 sorts every spellcasting class into its kind.

**This refines item 2a and 8a:** a spellbook is capped on the "add" way and not capped on the "copy" way. What
exists (read, not run): `book_limit` in `apps/desktop/src-tauri/src/character_ledger.rs:297` already holds a
per-level spellbook number, and each saved spell has a source (`source_class_id`). Nothing refuses a spell above
`book_limit` today.

What exists today (read 2026-12-03, not run): a Spells tab (`apps/desktop/src/characterHub/spellsTabModel.ts`,
which holds `school`), a per-day model (`spellsPerDayModel.ts`), an add-spell window (`spellDialogModel.ts`), a
printed spells block and a spellbook block with spell cards that already have a "Components" field
(`apps/desktop/src-tauri/src/print/blocks/spells.rs:93`, `:194`, `:199`). What each shows against 8a – 8f is
not yet measured; card E8.1 measures it.

**Open (lead default until the operator says otherwise):** "without a need to show divinity" is read as: the
tab does not group or label spells as arcane or divine. Classes that are neither kind (prepared divine casters
such as the Cleric, who prepare from the whole class list) are treated as the Wizard kind for the printed page:
per-day numbers and tick boxes, no cap, no spellbook.

## 9. Corrections from the reference pass (lead, 2026-12-03)

Four read-only agents checked items 1 to 7 against the code at `dbf1b52b66`. Twelve statements above are
corrected. The table is `decisions.md §14`; where this file and that table differ, the table is right. The
largest: iterative attacks and Dexterity to damage do not exist in the engine; the Darkwood Buckler and the
potions are wrong rows in our data, not import errors; one ioun stone is truly absent; the per-book spell lists
carry no class; the book pipeline cannot take a new book today; this file's "38 book folders" is 37.

