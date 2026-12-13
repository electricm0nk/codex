# STC-47 intake (version 0.47)

Items for the requirements intake of the STC-47 package. The operator opens the package.

Moved here from `stc-46-intake.md` (its items 3 and 4) on 2026-12-03, by the operator's ruling relayed from
session codex-a5: *"I want to bump all pathfinder related content to STC-47. STC-46 should be pure Solaris
Arcanum."* (`stc-45-abilities-feedback/decisions.md §11d`). Where a quote below says "stc-46", it is the
operator's earlier wording; the work is STC-47's.

1. **Every Paizo Pathfinder 1e book the pinned PCGen data holds is in our data.** **MOVED to `stc-48-intake.md`
   item 2 on 2026-12-06** (operator chose "Import now, books to 48"). The figures below are the first estimate;
   STC-48's item carries the census figures. Kept for the record. Operator ruling of 2026-12-03
   (`stc-45-abilities-feedback/intake.md` item 7, Q-7.1: *"We should already have all of them in, anything missing
   is a huge bug"*; Q-7.3: the split). STC-45 brings in the books its test characters need and runs the equipment
   census; this package brings in the rest. First measures, by folder name only (the commands and the cautions are
   in that item): we hold 36 Paizo folders and lack 263; by data lines we hold about 72%. The Player Companion line
   (118 folders, none held) and the Adventure Path line (46, none held) are the bulk. The scope is set from
   STC-45's census, not from these estimates. Pathfinder 1e only: no Starfinder, no D&D 3.0 or 3.5. The other
   publishers in PCGen's Pathfinder data are a separate question (`stc-45` Q-7.2).

2. **The other publishers' Pathfinder 1e books.** **MOVED OUT of STC-47 on 2026-12-06** (operator: *"The non paizo
   books need their own repo and will use the packaging system."*). They become add-on packs in their own private
   repo, built on the STC-46 pack system (`stc-46-rule-packs/intake.md` ruling 8: third-party publishers are chosen
   through the private repos). Not STC-47 work; the text below is kept for the record. Operator ruling of 2026-12-03 (`stc-45-abilities-feedback/intake.md`
   Q-7.2: *"put the extra publishers in stc-46"*). The pinned PCGen data has 16 folders next to `paizo`
   (`ls "$PCGEN_REPO_DIR/data/pathfinder" | grep -v paizo`): 4 Winds Fantasy Gaming, Alluria Publishing, Ascension
   Games, Dreamscarred Press, Everyman Gaming, homebrew, Kobold Press, Legendary Games, Minotaur Games, pcgen,
   PFSRD Publishing, Rite Publishing, Storm Bunny Studios, Super Genius Games, Total Party Kill Games, Tripod
   Machine. To settle when the package is scoped: which of these our data already holds; whether `homebrew` and
   `pcgen` are books at all; and each publisher's licence, which is not Paizo's (the Dreamscarred Press licence
   gate and `docs/governance/third-party-tier-licensing-survey.md` apply before any of them ships).

3. **Retire the `release_notes_path` label in the update file.** **MOVED to `stc-48-intake.md` item 1 on
   2026-12-06** (operator: *"Only item 3 to STC-48"*; item 4 followed it the same day). STC-47 keeps one task
   from items 3 and 4: retarget every "retire in 0.47" string in the code to 0.48 (16 lines in 4 files:
   `grep -rn -i "retire in 0.47" --include=*.py --include=*.json scripts | awk 'END{print NR}'`). The text below is
   kept for the record. Operator ruling of 2026-12-02
   (`stc-44-test-and-package-hygiene/decisions.md §20`, `forward-scope-register.md` DEF-5). Since 0.44 the app does
   not need the label. The update files of 0.44 and 0.45 still carry it in the old form
   (`docs/release/<folder>/release-notes.md`) so that installed apps of 0.43 and older accept them. In 0.47 (first ruled as 0.46): the
   release tool stops writing the label, the field leaves the schema, and the legacy string leaves the package-name
   guard's list. Precondition (operator): the test community is on 0.45.

4. **Retire the other legacy wire values kept for installed apps** **MOVED to `stc-48-intake.md` item 3 on
   2026-12-06** (operator: *"My testers are not upgraded yet. I don't want to break the upgrade thing yet. That is
   what I wanted to bump"*). The operator's first answer named item 2 and item 3; the intent was the upgrade items, 3
   and 4. Item 2 stays moved out for its own reason (the non-Paizo books' own repo). Kept for the record: (lead defaults D-16 and D-20,
   `stc-44-test-and-package-hygiene/decisions.md §21`, DEF-5b): the `tranche_id` value `STC-CODEX-SD-16` in the update
   and channel files, the `codex-tranche-2-5` promotion-evidence id, and the GitHub labels `tranche-2.5` and
   `sd-16-e8` (new labels by function; the old ones stay on closed issues). Same precondition as item 3.
   **Precondition, 2026-12-06: not met.** The operator: *"My testers are not upgraded yet."* (An earlier reading of
   *"It is supposed to be in stc-45."* as "met" was wrong and is withdrawn.) 0.45 and 0.46 are released
   (`gh release list -L 5`), but the testers have not installed them.

   Items 3 and 4 moved here from `stc-46-intake.md` items 1 and 2 on 2026-12-03: the operator answered "B"
   (move them to 0.47, so 0.46 is Solaris Arcanum only), relayed from session codex-a5
   (`stc-45-abilities-feedback/decisions.md §11d`). `stc-46-intake.md` is removed. The Solaris Arcanum package later left this repo: it is STC-01 of
   the private repo `electricm0nk/codex-solaris-arcanum` (relayed, 2026-12-03); this repo has no `tranche-46` branch. The "retire in 0.46" strings in the code are
   retargeted to 0.47 by STC-45 card C2.

5. **Pathfinder behind its own folder line.** **MOVED to `stc-46-intake.md` item 2 on 2026-12-05** (the operator opened a new STC-46 for third-party game systems and the engine/data split; the text below is kept for the record). Operator ruling of 2026-12-03, relayed from session codex-a5: *"lets
   drop the pathfinder folder moves into STC-47, also add the implementation of the 3rd party import system to that
   packages ingress (we'll hammer out details there later)"* (STC-46 intake ruling 7: one folder per game system, so
   that one system can be removed by removing its folders). Today Pathfinder data sits directly under `data/`
   (`ls data`: corpus, sheet_rules, rules_tables, converted, class_feature_grants, token_mapping and more), beside
   `data/starfinder-1e` and `data/cyberpunk-red`. Move it under `data/pathfinder-1e/`, and give Pathfinder code its
   own folder line where the shared engine allows. First measure, literal path hits only (it misses paths joined in
   pieces and 9 `tauri.conf.json` entries): `data/corpus` 182 code files, `data/sheet_rules` 56, `data/rules_tables`
   15. These three figures are the STC-46 session's; they were not re-run on `tranche-45`. Source and commands:
   the private repo `electricm0nk/codex-solaris-arcanum`, `docs/stc/stc-01-solaris-arcanum/artifacts/cycle_0/inventory/system-seams.md` sections 4
   and 5. Runs after STC-45 merges, because STC-45 edits the same files.

6. **The app imports third-party rule packs.** **MOVED to `stc-46-intake.md` item 1 on 2026-12-05** (the operator opened a new STC-46 for third-party game systems and the engine/data split; the text below is kept for the record). Operator ruling of 2026-12-03 (the same relayed quote as item 5). A
   rule system that does not ship with the app arrives as a pack: one file of data, formulas, screen steps and sheet
   layout, no program code. Two import methods: (1) upload one pack file; (2) name a GitHub repo whose release files
   the app checks at each start. The first pack (Solaris Arcanum) is built in the private repo `electricm0nk/codex-solaris-arcanum` (STC-01 there; content only, no
   checker, no engine). Its format is a draft; STC-47 settles the format when it builds the app side. This item is
   the implementation inside the app. Details are settled when STC-47 is scoped. Source:
   that repo, `docs/stc/stc-01-solaris-arcanum/intake.md` rulings 6, 9, 11, 12 and `scope-draft.md`.
   Cyberpunk RED as a pack is a candidate that follows it (`electricm0nk/codex-cyberpunk-red`, an empty scaffold today).

7. **The Cyberpunk RED choice gaps.** Operator ruling of 2026-12-04 in STC-45: *E6 - let's defer cyberpunk red.  keep on with starfinder.* Four cards moved
   here as written (`stc-45-abilities-feedback/epic-breakdown.md`, E6.6 – E6.9): a census of every choice a role,
   role ability, cyberware, the deck and housing give; role sub-choices loaded, printed and asked for; cyberware can
   be removed; the deck and housing are saved. Known gaps at STC-45 authoring are listed in card E6.6. Not measured. **Moved again, 2026-12-04:** the operator: *"the cyberpunk work is moving to a new repo.  There is already an agent running on isolating that logic.  you can send over those cards for it to work on"*. The lead sent the four cards to that session (`session_01REZ5D3bqZ2jnMpzBvtHJof`) the same day; delivery is not confirmed read. The lead reads "a new repo" as `electricm0nk/codex-cyberpunk-red` (not stated by the operator). The work is not STC-47's.

8. **Characters can play monster classes.** Operator ruling of 2026-12-05 in STC-45: *"3.  Move to stc-47.  We do want characters to play monster classes but it isn't a priority"* The app gives class
   levels from a monster race or a creature kit, the way PCGen does. First three classes, left by STC-45 card E2.13:
   Guardian Naga and Spirit Naga (`TYPE:Monster`, need their naga race) and Sorcerer/Cleric (Arcane) (a hidden class
   that creature kits give). The engine already holds their spells-known rule (STC-45 E2.12, 10 of 10 classes); the
   hub test names the three as waiting. Not measured: how many monster and kit classes the pinned data holds.
   **Scope, 2026-12-06:** the operator chose "Keep the first 3 in 47": STC-47 makes the three named classes playable
   and counts the other monster and kit classes in the pinned data. The classes past the three go to a later package,
   sized by that count. Source:
   `stc-45-abilities-feedback/artifacts/epic_2/E2.12_cycle_receipt.md` (attempt 3) and `E2.13_cycle_receipt.md`.

9. **The PCGen import.** Operator ruling of 2026-12-05 in STC-45: *"Move all of e4.  And find a good place to stop starfinder,moving the remainding work to stc-47.   I want to wrap 45 and then start 46 and 47 in parallel"* All of STC-45's Epic 4 moved here, 28 cards as written
   (`stc-45-abilities-feedback/epic-breakdown.md`, "Epic 4"; `decisions.md §15`), none started: class spell lists from every book; every class
   mix; the import leaves out what the engine refuses and lists it under "Import Errors"; the report prompt; languages, biography and
   notes in their own fields; wrong record names; item matching; a player's own item keeps its numbers; the path for a new Pathfinder
   book; Adventurer's Armory 2 and Melee Tactics Toolbox; Drizzt as a starter character; and the difference table (cards E4.13a to
   E4.13n): the imported sheet agrees with PCGen on every printed value. The table held 10,735 differences at STC-45 card E3.16
   (`tests/fixtures/pcg_characters/difference-count.txt` is the live figure). A work plan for each of 26 cards, each checked
   by a second reader, is in `stc-45-abilities-feedback/artifacts/epic_4/scout/` (leads, not evidence; made at `tranche-45` on
   2026-12-05). Two operator rulings wait inside it: the two files the import refuses (E4.13l) and the 112 rule rows where Codex and
   PCGen disagree (E4.13n, STC-45 default D-5). The instruments exist: the test set and the comparison (STC-45 Epic 1).
   **Ruling on E4.13l, 2026-12-06:** the operator chose "Make both work". Both files stay in the test set:
   `pf_goldielocks` closes through item 8 (its class, Sorcerer/Cleric (Arcane), is one of the three) and its race;
   `sf_mechanic_drone` closes when the import takes drone companion files. No `ruled` row, no file dropped. (The
   first question put to the operator asked what the import does with a refused file; that is already card E4.4's
   behaviour, and the question was re-asked as the card states it.)
   **Rulings on E4.13n, 2026-12-06** (questions in `stc-45-abilities-feedback/progress.md` `## Operator questions`;
   Q-E1.7-5 was mooted by STC-45 card E3.15):
   - Q-E1.7-1 (90 rows): **PCGen's way.** The sheet's melee and ranged attack lines are base attack + ability +
     size, with no weapon, and print every iterative attack (`+15/+10/+5`); each weapon line keeps its own number.
   - Q-E1.7-3 (4 rows): **one skill per specialty.** Craft, Perform and Profession are one skill per specialty
     (Perform (Dance), Profession (Cook), ...), each with its own ranks; the sheet prints a line for each one taken.
   - Q-E1.7-8 (3 rows): **Codex's way.** The armour check penalty applies to the skills it hits, per the rules; a
     `ruled` row (`oracle-departs`) covers the 3 rows.
   - Q-E1.7-2 (2 rows): **keep it apart.** The Cleric's domain slot stays its own line (it holds only a domain
     spell); a `ruled` row covers the 2 rows.
   - Q-E1.7-7 (2 rows): **keep the whole name.** A player-made item's name is not cut at 120 characters; the sheet
     wraps a long name.
   - Q-E1.7-9 (2 rows): **Codex's way.** The worn aeon stone's +2 insight applies; a `ruled` row (`oracle-departs`)
     covers the 2 rows.
   - Q-E1.7-4 (1 row): **Codex's way.** A carried crossbow prints its normal two-handed attack; one-handed firing
     is a table choice. A `ruled` row covers the row.
   - Q-E1.7-6 (1 row): **Codex's way.** Items in no equipment set are kept as Not Carried; a `ruled` row covers
     the row.
   - Q-E1.7-10 (1 row): **Codex's way.** An item held in both hands is 1 piece, as the file says; a `ruled` row
     (`oracle-departs`) covers the row.
   - Q-E1.7-11 (1 row): **add the trait record.** The campaign trait Chance Savior enters our own data with its +2
     initiative. STC-47 also counts the traits the test set names that our data lacks.
   Of the 10 rulings, 3 are fixes (Q-1, Q-3, Q-7), 1 adds data (Q-11) and 6 are `ruled` rows (Q-2, Q-4, Q-6, Q-8,
   Q-9, Q-10). Row counts are E1.7's (`progress.md` lines 182-192); E3.15 moved the card's total from 112 to 107.
   **Corrections filed by STC-47 card E7.1, 2026-12-13** (`stc-47-pcgen-import/decisions.md §10`, rows 1 and 2):
   1. The first text of this item named `stc-45-abilities-feedback/artifacts/epic_1/difference-count.txt` as the live
      count. No such file exists; the committed count is `tests/fixtures/pcg_characters/difference-count.txt`
      (`git ls-files | awk '/difference-count/'`). The line above was corrected when the package was authored
      (`c820d640df`, `git log --oneline -S'epic_1/difference-count' -- docs/stc/stc-47-intake.md`). That file read
      10,735 at STC-45 card E3.16 and reads 436 at STC-47's close
      (`cat tests/fixtures/pcg_characters/difference-count.txt`); the 436 rows moved to STC-48
      (`stc-48-intake.md` item 4).
   2. "the 112 rule rows" above is 107 rows: 112 at STC-45 card E1.7, 5 removed by STC-45 card E3.15
      (`stc-47-pcgen-import/decisions.md §2`).

10. **The rest of the Starfinder picks.** The same ruling. STC-45 stopped Starfinder at `6896a61271`: the choice census
   (`stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv`) holds 192 `ok` rows and 27 open: 15 `cannot pick / never offered`,
   1 `cannot pick / other`, 1 `cannot change / ability increases` (card E6.4's rest), and 10 `cannot pick / skill ranks` (card E6.5, not
   started: ranks policed at the level's maximum in the backend and editable on the sheet). Command:
   `awk -F'\t' 'NR>1 && ($9=="cannot pick"||$9=="cannot change"){n[$9" / "$2" / "$10]++} END{for(k in n) print n[k], k}'` on that file.
   Source: `stc-45-abilities-feedback/artifacts/epic_6/E6.4_cycle_receipt.md` (six attempts; its remainder and next-cycle plan).
   **Ruling on skill ranks (E6.5), 2026-12-06:** the operator chose "Creation + sheet". Creation asks for the level-1
   ranks, the sheet lets the player change ranks at any time, and the backend refuses more than the level's maximum.
   The Pathfinder side already has this: `SkillAllocationDialog.tsx` is used by `CreateCharacterForm.tsx` and
   `CharacterSheet.tsx` (`grep -rln SkillAllocationDialog apps/desktop/src`). The other 17 rows (the drone 16, the
   ability increase 1) follow E6.4's attempt-6 plan; the drone ties to the E4.13l ruling on `sf_mechanic_drone`.

**Order against STC-46, verified 2026-12-06.** STC-46's Run 0 (every STC-46 edit to a file STC-47 also edits) is
complete and in `develop`: `git merge-base --is-ancestor 1d418a5b46 origin/develop` exits 0, and this tree holds all
of `origin/develop` at `354fa5e310`. STC-46 writes no file under `data/` and no Pathfinder module
(`stc-46-rule-packs/epic-breakdown.md`, "Cross-bundle"). The Pathfinder folder move is not in STC-46: it is planned
deferral L-2, revisited after STC-47 closes (`stc-46-rule-packs/forward-scope-register.md §3`). Still shared: the
`generate_handler!` list in `main.rs` and rows of `docs/testing/test-inventory.tsv`; the second package to merge
rebases them.
