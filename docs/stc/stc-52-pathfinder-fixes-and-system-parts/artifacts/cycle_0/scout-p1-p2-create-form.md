> **Package copy (STC-52, cycle 0).** This is the read-only scout's record `p1-p2-create-form`, copied at package build on 2027-01-01.
> Its scripts are in `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/`. Every figure here is the scout's claim; `decisions.md` and `epic-breakdown.md` hold the figures the
> package author ran again. The name of another publisher's game is replaced by "the third built-in system", and its short folder word by
> `<t3>`; put the real folder word back before you run a command that holds `<t3>`. `<the tranche-52 worktree>` is the root of the
> worktree the scout read. The scout's proposed card names (A, B, C, S1, T1 ...) are not the package's card ids; see `card-plan.json`.

# P1 and P2: the new-character form (Pathfinder)

Read in `<the tranche-52 worktree>` at `6e652fbbff3` (`git log -1 --oneline`). Read only: no build, no test, no app run.
Short names: FORM = `apps/desktop/src/characterHub/CreateCharacterForm.tsx`, HUB = `apps/desktop/src-tauri/src/character_hub.rs`, PAGE = `apps/desktop/src/characterHub/CharacterHubPage.tsx`.

---
## P1. The "monster race withheld" lines

### 1. What the code does today
- FORM 1809-1822: under the Create button it prints "Races not offered:" and one `<li>` per entry of `props.rosterDiagnostics`. Always, before any submit, for every race and class. It is not tied to the druid.
- Chain: FORM 278 `loadRaceRosterSurface()` -> `raceRoster.ts` 184-187 (copies `response.diagnostics`) -> command `list_race_creation_roster` (HUB 10324) -> `build_race_creation_roster` (HUB 10281-10319) -> `monster_race_roster` (HUB 10219-10275).
- HUB 10210: `MONSTER_RACE_WITHHELD = "monster race withheld from character creation —"`. `monster_race_roster` pushes one such line into `diagnostics` for each creature it does not offer (10252, 10256, 10272). Reasons: no racial hit dice on the record; no matching monster class row; no size or no land speed (`src/rules_core/race_creation.rs`, `monster_race_creation_chassis`).
- How many lines:
  - 82 on 2026-12 code: 73 "no readable base land speed" + 9 "no racial hit dice", printed by the desktop test `every_offered_monster_race_agrees_with_its_converted_record` (recorded in `docs/stc/stc-47-pcgen-import/artifacts/epic_5/E5.1_cycle_receipt.md` line 15).
  - Today about 91: 81 + 10 of 1282 distinct monster keys. Estimate from the data files, not from the app: `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_withheld.py <repo>`. The card prints the real figure with the test above and `--nocapture`.
- The lines were seen before and passed over: `docs/stc/stc-49-gear-tabs-and-campaign-screens/artifacts/found/CODEX-138_cycle_receipt.md`, last section: "82 monster lines on screen".

### 2. Cause (found)
One list carries two different things. `RaceCreationRosterResponse.diagnostics` was made for real faults: a corpus file that cannot be read, or a race with a missing field. Its doc says "Empty in a healthy checkout" (HUB 10175-10180; the same text in `raceRoster.ts` 66-71). Commit `0fcf15f022e` (2026-12-10, `git log -S'MONSTER_RACE_WITHHELD' -- apps/desktop/src-tauri/src/character_hub.rs`) added the monster races and put every creature held back by rule (a ghost or a shark has no walking speed) in that same list. The form prints the whole list, as it was told to.

The owner of the fix is the backend response, not the form. The class roster already has the right shape: `ClassCreationRosterResponse { classes, withheld, diagnostics }` (HUB 10387-10397): `withheld` = held back by rule, `diagnostics` = a gap, empty in a healthy checkout. Give the race roster the same split.

What must STAY visible to the player:
- `corpus root not found: ...` when no race loads: the red box, FORM 300-306 via `rosterErrorMessage` (`raceRoster.ts` 200). It reads `diagnostics`.
- `<path>: <message>` for an unreadable corpus file, `<race>: could not be resolved ...` and `withheld from character creation — ...` for a RACE OF THE RACE CORPUS (HUB 10289-10304). These are data faults; a test holds them at zero in a healthy checkout. The form block at 1813 stays for them.
Do not delete the form block, and do not filter by text in the form.

### 3. Every place the fix must reach
| Place | Change |
|---|---|
| HUB 10169-10181 `RaceCreationRosterResponse` | add `withheld: Vec<String>` (name and reason); doc comments of both fields |
| HUB 10219-10275 `monster_race_roster` | push to `withheld` at the 3 sites; the prefix const is then not needed |
| HUB 10281-10319 `build_race_creation_roster` | both constructors (early return 10285, final 10318) |
| HUB tests | 10791 `creation_roster_offers_every_ingested_race_...` (filter by prefix goes; assert `diagnostics` is empty), 13761 `every_offered_monster_race_agrees_...` (counts reasons), 13809 `every_monster_table_creature_is_offered_or_withheld_by_name` (looks for the name in `diagnostics`) |
| `apps/desktop/src/characterHub/raceRoster.ts` 64-73 | the mirrored type and its comment; `RaceRosterSurface` stays as it is |
| FORM 1809-1812 | comment only |
| `createLayout.test.ts` (the only test that renders `CreateCharacterFields`) | assert: with `rosterDiagnostics: []` no "Races not offered"; with one real line it shows |
| `apps/desktop/scripts/ui-smoke/spec.json` row `create-character-render` | `forbid` gains "Races not offered" |

Other readers of the roster that need no change, they read only `races`: `CharacterSheet.tsx` 2738, `print/blocks/core.rs` 74, `print/blocks/print_pf_blocks.rs` 307 (test), `pf_catalog_dump_hash.rs` 125 (compares two renders; it holds no saved hash). Command registration does not change (`main.rs` 95 and 489). Print path: not touched.
List derived by: `grep -rnE "list_race_creation_roster|RaceCreationRosterResponse|rosterDiagnostics|MONSTER_RACE_WITHHELD|loadRaceRosterSurface|rosterErrorMessage" apps src crates tests`.

---
## P2. The Create button must open the main character editor screen

### 1. What the code does today
- FORM 929-1007 `handleSubmit`: checks, then `createCharacterRuntime(request)` (`characterHubRuntime.ts` 121), then `updateCharacterBio`, then `saveCharacterCustom` if there is Custom data, then `props.onCreated()`.
- PAGE 406: `<CreateCharacterForm onCreated={reload} />`. `reload` only refreshes the Load list. PAGE 398-400 says why: the form stays open "so they can see the computed character sheet (or blocked diagnostics)". That text is from 2026-07-07 (`git log -S'stay on the form so they can see' -- apps/desktop/src/characterHub/CharacterHubPage.tsx` -> `734136af40d`), before the real sheet was the norm.
- So after a save the player sees a small panel UNDER the withheld lines: "<name> is ready", "Your character was computed and saved." and 6 numbers (FORM 1824-1843; text from `buildCreateCharacterOutcomeSurface.ts` 100-119). The button is enabled again. Each click makes a new id (`generateId`, FORM 925), so a second click saves a second copy of the character.

**The main character editor screen** is PAGE mode `'sheet'` -> `CharacterSheet` (PAGE 320-353). It is where Load opens a saved character (PAGE 369-375) and where every edit is made (level up, feats, gear, spells, Custom).

### 2. Cause (found)
No code opens the sheet after a create. Not a fault in a call: it was designed to stay. The parts exist:
- `loadSavedCharacterDetail({ characterId })` gives the sheet's `detail`; `toRowSurface(detail.summary)` gives its `row`. `LoadCharacterScreen.tsx` 545-549 and PAGE 333 do this already.
- The `Saved` answer of `create_character` is not enough to open the sheet: it has no `explanations`, feats, spells or gear lists (HUB 1369-1392). One `load_saved_character` call is needed. About 1.2 s in the recorded run of `docs/stc/stc-51-ui-testing-fixes/artifacts/epic_9/E9.15_cycle_receipt.md` line 38 (a committed sample; not measured for a new character).

### 3. Every place the fix must reach
| Place | What |
|---|---|
| FORM 264 and 334 `onCreated: () => void` (2 prop types) and 1000 | pass the new `characterId` and the follow-up warnings. Call it AFTER the bio and Custom saves (Custom changes the saved scores), as today |
| PAGE 386-409 | on create: `reload()`, load the detail, `setLoadFromSheet(false)`, `setSheet({row, detail})`, `setSheetReturnMode('load')`, `setMode('sheet')`. Only if the mode is still `'create'`: the player can press Back while the save runs |
| Failure of the load | the character IS saved: stay on the form and say "saved, but could not be opened: <reason>. Open it from Load Character." Create must not be enabled again for the same draft, or a retry saves a copy |
| Warnings that die with the form | `bioSaveWarning` (FORM 987-997: bio or Custom not saved) must be shown on the sheet. The sheet has a red alert for this kind (`mutationError`, `CharacterSheet.tsx` 2694 and 4230): start it from a new optional prop |
| Campaign copy warnings | no work: `load_saved_character` brings its own campaign state, and the sheet shows `mirrorWarnings` (`CharacterSheet.tsx` 2784, 4647) |
| `startingWealthNote` ("starts with 0 gp because ...") | today only in the panel. The same reason is in the form's Equipment dialog (`CreationEquipmentDialog.tsx` 62, from `starting_wealth_for_class`). Pass it with the warnings or leave it there; lead's choice, small |
| Blocked outcome (FORM 1845-1874) and the `error` line | unchanged: the player must act on them |
| Saved panel (FORM 1828-1843) and the `saved` branch of `buildCreateCharacterOutcomeSurface.ts` | the panel is no longer seen. Remove the render and then the `highlights` code with its test cases, or it is dead code |
| PAGE comment 398-400, `docs/architecture/desktop-app.md` §"Character flow" and the sequence diagram (213-241) | say what happens now |
| Starfinder and the third built-in system forms | same pattern: `StarfinderCreateForm.tsx` 119/182, `<ThirdSystem>CreateForm.tsx` 168/436, PAGE 402/404. PAGE 284-318 already sends each system to its own sheet, so one handler serves all three. See question 1 |
| No Rust, DTO, command or print change | |

**Screen tests (ui-smoke) are the big part.** `spec.json` rows that click "Create character": 46 of 326 rows; Pathfinder 21, Starfinder 9, the third built-in system 16. Command:
`python3 -c "import json;d=json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows'];print(len(d),sum(any(s.get('op')=='click' and s.get('target')=='Create character' for s in r.get('steps',[])) for r in d))"`; the split is by "Starfinder 1e" in the steps and the third system's word in the row id.
- Most of them go on with `Back`, `Load Character`, `<name>`, `Load`. The sheet has no `Back`, so they break. Fix: delete those 4 steps; the row is on the sheet already.
- `create-character-fill-and-submit` and `create-weapon-feat-with-its-weapon-creates` expect "<name> is ready": change to the sheet's own text ("☰ Menu" and the name).
- `load-character-select-and-open` starts with `Back` after a create and is a setup of most of the 24 rows that stand on `create-character-fill-and-submit`. Change `Back` to `✕`: close returns to the Load list.
- `encounter-builder-add-monster-and-rating` goes `Back` -> `DM Toolkit`: needs `✕`, then Cancel.
- `create-weapon-feat-asks-for-its-weapon-before-creating` and `create-<third-system>-complete-package-refuses-63` test a refusal: they stay on the form, no change.
- No workflow runs ui-smoke (AGENTS.md rule 10), so a green PR check will not find these rows. `docs/testing/ui-smoke-inventory.md` is rendered from the spec: render it again.

---
## 4. Proposed cards

### Card A (P1): the race roster keeps "held back by rule" apart from faults
- Done when:
  1. Rust: in a healthy checkout `build_race_creation_roster().diagnostics` is EMPTY and `withheld` names every monster-table creature not offered (the three HUB tests above, changed; red first).
  2. Frontend: `createLayout.test.ts` proves no "Races not offered" for an empty list and that a real fault line still shows.
  3. In the app: a new druid, nothing under the Create button. Row `create-character-render` forbids "Races not offered".
- Owns: HUB (10169-10319 and the 3 tests), `raceRoster.ts`, FORM 1809-1812 (comment), `createLayout.test.ts`. The `spec.json` line goes to Card C.
- Tests (from `python3 scripts/affected_tests.py <files>`):
  - `(cd apps/desktop && npm test -- src/characterHub/createLayout.test.ts src/characterHub/raceCreationCoverage.test.ts src/characterHub/raceRoster.test.ts src/characterHub/rosterErrorMessage.test.ts)`
  - For HUB the picker names 20 modules and `--test commands_off_main_thread`, and leaves 212 slow tests to the PR check. Narrow run for the work itself: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- character_hub::tests`
  - plus `npm run typecheck`.
- Must not touch: which races are offered, `race_creation.rs`, `race_resolver.rs`, the red "No race could be read" box, the class roster.
- Size: small. One field, one function, three tests.

### Card B (P2): Create opens the character sheet
- Done when: in the app, a new druid is filled in and Create is pressed: the sheet of that character opens with the `☰ Menu`, and `✕` goes to a Load list that holds it once. A refused create stays on the form with its reasons. A failed bio or Custom save shows its warning on the sheet. A failed open says the character is saved and does not allow a second save.
- Test first: put the "what happens after create" decision in a small pure function in `hubNavigation.ts` (next to `loadCancelTarget`) and test it in `hubNavigation.test.ts`: saved and opened -> sheet; saved and not opened -> form with message; player already left -> no jump. That test also reads PAGE as text and counts `setLoadFromSheet(true);` as 3 and matches the `onOpenSheet` block: keep both true.
- Owns: FORM (`handleSubmit`, prop types, saved panel), PAGE, `hubNavigation.ts` + test, `buildCreateCharacterOutcomeSurface.ts` + test, `CharacterSheet.tsx` (one optional prop, one initial state), `createLayout.test.ts` if the prop is renamed, `docs/architecture/desktop-app.md`. With question 1 = all systems: also `StarfinderCreateForm.tsx`, `<ThirdSystem>CreateForm.tsx`.
- Tests: `(cd apps/desktop && npm test)`, whole set. The picker finds no rule for PAGE and the two other forms and widens to it; plus `npm run typecheck`.
- Must not touch: Rust, the create request, the order bio -> Custom -> open, the Load screen, the campaign path to the sheet.
- Size: small to medium. Little code; the care is in the failure and warning paths.

### Card C: screen-test rows for A and B
- Done when: every row that clicks "Create character" (command above), and every row that has one as a setup, is green in one ui-smoke run on the final code; the inventory is rendered.
- Owns: `apps/desktop/scripts/ui-smoke/spec.json`, `docs/testing/ui-smoke-inventory.md`.
- Tests: `(cd apps/desktop && npm test -- scripts/ui-smoke/lib/resultsSkeleton.test.mjs src/testSupport/uiSmokeProbe.test.ts src/testSupport/uiSmokeSpecSchema.test.ts)`, then the ui-smoke rows.
- Size: medium. 20 Pathfinder rows (the 21 above less the one refusal row), plus `load-character-select-and-open`. With all systems 24 more (9 Starfinder + 16 the third built-in system less one refusal row), plus the 2 rows that stand on them and click `Back`, and `sf-skill-ranks-sheet`. Mechanical, but each needs the app.
- Best as part of the package's one screen-test card at the end: STC-51 had one card only that writes `spec.json` (`docs/stc/stc-51-ui-testing-fixes/epic-breakdown.md` line 983).

### Same time or not
- A and B: different parts of FORM, but both touch FORM and `createLayout.test.ts`. One worker, A then B, is the cheap way. Two workers only if B alone holds both files and A leaves the comment and the render test to B.
- A collides with any card that writes HUB (P3 spell options, if it changes `draft_spell_options`).
- B collides with P3 in FORM (the Spells dialog lives there) and with P5 in `CharacterSheet.tsx`.
- C runs last, after every card that changes a screen.

---
## 5. Questions for the operator
1. **Do Starfinder and the third built-in system get the same behaviour?** (a) All three: one handler, both other sheets already exist, 27 more screen-test rows to change (Card C). (b) Pathfinder only, as the first goal says; the others keep the panel. (c) Pathfinder now, the others in STC-53. **Pick: (b)**, because the intake's first goal is Pathfinder and ruling 12 puts the time first; write the handler so (a) is later two lines.
2. **May the player see somewhere why a creature is not offered?** (a) No, nowhere (the operator's words: "We don't need to see that"). (b) In the Monster catalog entry. **Pick: (a).** No need to ask unless the operator wants it.

Not a question: where `✕` goes after a create. The Load list, as for every other character; the new one is in it.

---
## 6. Does not cover
- The app was not opened; nothing was built or tested. The screens are read from code.
- Today's number of withheld lines is a count over the data files, not the app's own. It does not check the reason "no matching monster class row" or a missing size, and its race-key check read only `data/corpus/*/race/`.
- Whether the held-back creatures SHOULD be offered (a flying or swimming creature with no walking speed) was not judged. It is a rules question outside P1.
- The installed alpha was not read. If its corpus bundle is not complete, real fault lines could be in the list too; those would stay after Card A, on purpose.
- The time from the click to the open sheet for a new character was not measured.
- Rule-pack characters (`PackBuildScreen`) have their own create path: not read.
- The ui-smoke rows were read by script for their steps, not one by one. The fix per row is derived from the step list, not tried.
- The affected-test lists are a search by name (the script says so).
