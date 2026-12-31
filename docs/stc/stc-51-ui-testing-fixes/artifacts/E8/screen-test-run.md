# E8.1 screen-test run: the rows of every changed screen, and the one run of the whole set

Card E8.1 (CODEX-469). Code under test: `origin/tranche-51` at `913bb48e3c5` (this card changes no code; the
commits after it on the branch change only `spec.json`, the inventory page and package docs). Host: this machine, a
dev build at opt-level 2 (`RUN_TESTS_GUESTS=` empty), samples read from `$CODEX_TAB_TIMING_SAMPLE_DIR`.

## 1. The run

One run of the whole set, in five passes into one results file (`--resume` re-runs only the rows that are not green
or manual, and the rows that are new or changed since the pass before):

| Pass | Command | Spec rows | Result line |
| --- | --- | --- | --- |
| 1 | `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules \|\| npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e8-1f node scripts/ui-smoke/run.mjs --out $HOME/smoke-stc51-e8-1'` | 294 | `274/294 green, 17 red, 0 blocked, 3 manual, 0 not-run` |
| 2 | same, `RUN_DESKTOP_AGENT=stc51-e8-1 ... --resume --out $HOME/smoke-stc51-e8-1` | 323 | `305/323 green, 15 red, 0 blocked, 3 manual, 0 not-run` |
| 3 | same as 2 | 323 | `311/323 green, 9 red, 0 blocked, 3 manual, 0 not-run` |
| 4 | same as 2 | 323 | `314/323 green, 6 red, 0 blocked, 3 manual, 0 not-run` |
| 5 | `... --only sheet-sample-first-sample-gear-pack-charged-item --out $HOME/smoke-stc51-e8-1-pass4` (the one row added after pass 4 started; a fifth `--resume` would have re-run the six reds on unchanged code) | 324 | `1/1 green, 0 red, 0 blocked, 0 manual, 0 not-run` |

Each result line is the last summary line of its log (`grep -a 'green,' $HOME/smoke-stc51-e8-1-full.log
$HOME/smoke-stc51-e8-1-resume*.log`); the logs and `results.json` are on this host only. The 3 manual rows are
`manual-character-import`, `manual-character-export` and `manual-portrait-upload` (native OS file dialogs).
Rows: `python3 -c "import json;print(len(json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows']))"`
prints 324 (289 at the card's base, `git show 913bb48e3c5:apps/desktop/scripts/ui-smoke/spec.json | python3 -c
"import json,sys;print(len(json.load(sys.stdin)['rows']))"`).

### 1.1 Final state

On the final `spec.json` (324 rows): **315 green, 6 red, 3 manual** (pass 4's 314 green plus pass 5's 1; the
results file `$HOME/smoke-stc51-e8-1/results.json` and `$HOME/smoke-stc51-e8-1-pass4/results.json`; count:
`python3 -c "import json,collections,os;rs=json.load(open(os.path.expanduser('~/smoke-stc51-e8-1/results.json')));print(collections.Counter(r['status'] for r in rs))"`
prints `Counter({'green': 314, 'red': 6, 'manual': 3})`). The six reds, each a product defect with a found card:

| Row | Red | Card |
| --- | --- | --- |
| `sheet-add-feat-weapon-feat-asks-for-its-weapon` | `expected string missing: 'Estoc'` | CODEX-522 |
| `sheet-add-feat-slashing-grace-lists-estoc-only-with-its-proficiency` | `expected string missing: 'Longsword\n1d8 · threat 19-20/x2'` | CODEX-522 |
| `level-up-weapon-feat-asks-for-its-weapon` | `expected string missing: 'Longsword\n1d8 · threat 19-20/x2'` | CODEX-522 |
| `sheet-weapons-estoc-with-its-proficiency-one-handed` | `target not found: 'Estoc'` at the weapon step | CODEX-522 |
| `sheet-weapons-estoc-slashing-grace-dexterity` | `target not found: 'Estoc'` at the weapon step | CODEX-522 |
| `level-up-f7c-prestige-skill-labels` | `no <select> named 'Aldori Swordlord'` | CODEX-523 |

CODEX-522: after a weapon feat is picked, the picker's title changes to "<feat> — choose a weapon" but its list stays
the feat list (`ItemPickerModal.tsx` reloads only when `open` changes). CODEX-523: the row selected the class by a name
the class roster no longer carries (see §1.3).

### 1.3 Attempt 2: the six reds closed, the create-form rows added, the rows that read the changed code run again

Code: `origin/tranche-51` plus this card's three code commits on `stc51/e8-1` (claims of D-40 in
`artifacts/claims.tsv`: `CharacterSheet.tsx`, `buildItemPickerConfig.test.ts`, `manageItems.ts`, `manageItems.test.ts`,
`CreateCharacterForm.tsx`):

- CODEX-522: the sheet keys the item picker on its kind (`key={itemPickerOpen ?? 'closed'}`), so the step after a weapon
  feat mounts a fresh picker that loads the feat's weapons. Unit test `buildItemPickerConfig.test.ts`.
- CODEX-520: the create form's Feats dialog no longer marks a weapon feat unqualified (`manageItems.ts`, its weapon is
  asked under Feats; skill and school chooser feats keep the old rule). Unit test `manageItems.test.ts`.
- CODEX-524 (found here): with the weapon feat selected and no weapon yet, the draft previews failed ("Failed to load the
  draft ... preview", the harness's global forbid); they now leave that feat out until its weapon is chosen
  (`CreateCharacterForm.tsx`, `buildRequest(true)`); Create still sends it and is refused.
- CODEX-523 is not a code defect: the class ids were renamed on 2026-12-19 (`2514d2c5ba3`, before the package base
  `95a0a22eb43`: `git merge-base --is-ancestor 2514d2c5ba3 95a0a22eb43` exits 0), and the class the row picks is offered
  under its renamed name and id (`tests/fixtures/desktop_wire/level-up-fighter6-wire.json`, the prestige option with id
  `class:codex_named_unit_class_adventurers_guide_ag_classes_lst_3`, whose gate holds the two skill lines the row reads).
  The row now selects it by that name and id.

Rows changed in attempt 2 (`spec.json`, 326 rows): two new create-form rows
(`create-weapon-feat-asks-for-its-weapon-before-creating`, `create-weapon-feat-with-its-weapon-creates`);
`level-up-f7c-prestige-skill-labels` (the renamed class); the three sheet rows that add feats
(`sheet-add-feat-slashing-grace-lists-estoc-only-with-its-proficiency`, `sheet-weapons-estoc-with-its-proficiency-one-handed`,
`sheet-weapons-estoc-slashing-grace-dexterity`) now make their own Human Fighter 6: the committed Aldric's feat slots are
shared by every row of a run, and in the first run after the fix rows before them had filled his slots
(`sheet-override-tag-feat` keeps Improved Two-Weapon Fighting; dump: "No feat pool has room."). The estoc rows read the
real figures: the estoc is 2d4 (`Estoc (carried)\n+10/+5\n2d4\n+4`, forbid `2d4\n+6`), and the Slashing Grace words
show only when Dexterity is above Strength (the row types Strength 10, Dexterity 18; the dump reads `Feat damage:
Slashing Grace: Dexterity +4 in place of Strength +1 +3`).

The rows that read the changed code, run once on the final code (`afd92acbe12`): the rows whose steps name a picker or
the Feats dialog (Add Feat, Add Spell, Attach Modifier, the picker searches, Move to selected, a create-form Manage),
21 rows, plus `level-up-f7c-prestige-skill-labels`; the list is `$HOME/smoke-stc51-e8-1-a2green.rows`, made by the
python filter in the receipt. Command: `scripts/run_tests.sh -- bash -c "cd apps/desktop && RUN_DESKTOP_AGENT=stc51-e8-1
node scripts/ui-smoke/run.mjs --only <the 22 ids> --out $HOME/smoke-stc51-e8-1-final"` (`RUN_TESTS_GUESTS=` empty,
this host). Result line: `22/22 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 22 rows)`
(`grep -a 'green,' $HOME/smoke-stc51-e8-1-final.log`).

The other 304 rows (326 - 22) stand on the run of §1 (code `913bb48e3c5`): the three code changes reach no other row.
The picker key changes only what happens when the picker's kind changes; the create form's feat items and draft
request differ only when a weapon feat is selected on the form, and no other row selects a feat there (the filter of
the receipt finds no other row naming `Move to selected` or a create-form `Manage`).

### 1.4 Final state

326 rows: **323 green, 0 red, 3 manual** (the 3 manual rows of §1). Derivation: §1.1's results file holds 324 rows, 314
green, 6 red, 3 manual, plus pass 5's 1 green row; the 22 rows of §1.3 are green on the final code, and they hold the
six reds and the two new rows (`python3 -c "import json,os;a={r['id']:r['status'] for r in json.load(open(os.path.expanduser('~/smoke-stc51-e8-1/results.json')))};a.update({r['id']:r['status'] for r in json.load(open(os.path.expanduser('~/smoke-stc51-e8-1-pass4/results.json')))});a.update({r['id']:r['status'] for r in json.load(open(os.path.expanduser('~/smoke-stc51-e8-1-final/results.json')))});import collections;print(len(a),collections.Counter(a.values()))"`).

### 1.2 Every red of pass 1, attributed

| Row | Red | Cause | Fix | Green in pass |
| --- | --- | --- | --- | --- |
| `create-character-warrior`, `create-character-inquisitor-generic` | `target not found: 'New Character'` at setup | the row before left a sheet open while its load still ran; the reset to the landing screen came first (load average 18 to 20, `uptime`) | none | 2 |
| `level-up-fighter6-into-arcane-archer-accept` | `target not found: 'AlertnessCRB'` | the feat picker names the book by its title (book titles from the book data, this package) | click `AlertnessCore Rulebook` | 3 |
| `import-pcg-sample-report` | marker `Javelin ×3Carried, not worn6 lb · Carried` | the one-time move at the first open puts the loose items into the Backpack (this package) | reads the move note, the javelins `In Backpack` and the Backpack's `31 of 60 lb` | 2 |
| `sheet-bio-deity-moves-melee` | `target not found: 'Languages'` | the Languages field is a text box whose own text is its list, so a click by name does not find it (this package) | `by: label` | 2 |
| `sheet-market-filter-armor` | marker `Full Plate` | with the books the build now holds, Full Plate is past the rows the list shows | reads Chain Shirt and Adamantine Breastplate | 3 |
| `sheet-market-sort-by-price` | the two lines not next to each other | Death Ray (140,000 gp) now sorts between them | reads the three lines | 3 |
| `sheet-gear-sacks-one-row` | `target not found: 'Move Sack ×4 to'` | the one-time move at the reopen puts the loose Dagger into the Sack stack itself (this package) | reads the move note and the split | 3 |
| `import-errors-section` | marker missing, screen `Importing…` | the import ran past the row's 30 s wait under load | `settleMs` 300000 (waits for the marker) | 3 |
| `sheet-notes-markdown-heading-and-list` | `Flank with the rogue` missing, `Flank ` saved | the blur came 1.5 s after the X server's key presses, before the editor had taken them all (red in passes 1 to 3) | wait 8 s | 4 |
| `sheet-menu-recompute`, `sheet-menu-clone`, `sheet-menu-export` | the menu items not on screen (red in passes 1 to 3) | the menu click came while the sheet's open still ran | wait 20 s before the menu click | 4 |
| `level-up-f7c-prestige-skill-labels` | `no <select> named 'Aldori Swordlord'` (passes 1 to 3) | level up no longer offers Aldori Swordlord; found card CODEX-523 | none in this card's files | red |
| `settings-tab-packs-add-example-pack-from-file`, `sheet-print-dialog-opens` | marker / target not found | load at the time (the next pack rows of pass 1 were green) | none | 2 |

## 2. The row list of the card (epic-breakdown.md §3, E8.1 Notes), each item to a row or a reason

New rows are named; "changed" rows existed at the base. Green means green in the run of §1.

| Item | Row(s) | State |
| --- | --- | --- |
| (1) E2.1 full attack and band words | `sheet-weapons-rifle-attacks-and-range-bands` (changed) | green |
| (2) E2.2 estoc with its proficiency: One Handed, Strength x1 | `sheet-weapons-estoc-with-its-proficiency-one-handed` (new) | green in attempt 2 (§1.3): `One Handed`, damage +4 with Strength +4 (two-handed would read +6) |
| (3a) E2.3 create form's forced weapon pick and refusal | `create-weapon-feat-asks-for-its-weapon-before-creating`, `create-weapon-feat-with-its-weapon-creates` (new, attempt 2) | green after CODEX-520 and CODEX-524 (§1.3). The refusal is the browser's check of the required weapon select: Create stays on the form, nothing is saved; its bubble is not page text, and the form's own words ("Choose a weapon for ... under Feats before creating.") are the guard behind it and do not show while the select is required |
| (3b) E2.3 sheet Add Feat weapon step; Slashing Grace lists the estoc only after Exotic Weapon Proficiency (Estoc) | `sheet-add-feat-weapon-feat-asks-for-its-weapon`, `sheet-add-feat-slashing-grace-lists-estoc-only-with-its-proficiency` (new) | green in attempt 2 (§1.3) |
| (3c) E2.3 level-up weapon step | `level-up-weapon-feat-asks-for-its-weapon` (new) | green in attempt 2 (§1.3); it reads the weapon's picker line, which no other line of the sheet shows |
| (3d) E2.3 `Slashing Grace: Dexterity` on the Weapons tab | `sheet-sample-second-sample-skills-and-weapons` (new, green); `sheet-weapons-estoc-slashing-grace-dexterity` (new) | both green; the second one, in attempt 2, on its own Human Fighter 6 with Dexterity above Strength (§1.3) |
| (4) E3.1 select then Load; Delete | `pack-load-character-opens-pack-character` (changed), `pack-load-character-deletes-pack-character` (new) | green |
| (5) E3.2 Clone, Export and Import back | `pack-load-character-clones-pack-character`, `pack-load-character-export-then-import` (new) | green |
| (6) E4.1 languages | `sheet-languages-stored-aldric` (changed); `sheet-languages-biography-edit-reads-in-skills-panel`, `sheet-languages-skills-edit-reads-in-biography`, `sheet-sample-second-sample-biography-languages`, `sheet-sample-first-sample-biography-languages` (Biography tab, the field does not scroll), the two `...-skills-and-weapons` rows (Skills panel, does not scroll) (new) | green |
| (7) E6.1 a book chip's title (offered) | not added | decided: the book title from the book data is read on the spell picker (`sheet-add-spell-picker-detail-names-the-book`) and on the feat picker (the Alertness click); a catalog chip row would read the same lookup again |
| (8) E6.2 the gauntlet row | `import-fighter-fixture-gear-gauntlet` (new) | green; changed from the receipt's text: the one-time move puts the loose gauntlet in the Stash at the first open, so the row reads the move note and the carried total 71.5 lb |
| (9) E6.3 a printed rules 1.2 pack with marks (offered) | not added | decided: it needs a pack with marks the screen run can add; the example pack is not a rules 1.2 pack (E6.3 receipt), and no committed file holds one |
| (10) E7.2 the gear row's waits (0.8 s, 4 s) | `sheet-gear-enter-on-worn-item` (changed) | green |
| (11) E7.4 a tab click during a long command lands | `sheet-sample-second-sample-tab-click-while-the-open-runs`, `sheet-tab-click-lands-while-open-catalogs-load` (new) | green (see §3 on what the second one proves) |
| (12) E9.1 samurai katana 1d8+10, screen and print; an estoc in both hands in the both-hands slot | `import-samurai-katana-both-hands-weapons-and-gear`, `import-samurai-katana-both-hands-gear-slot` (new); printed page §4 | green; the estoc: no committed file and no sample holds an estoc in both hands, the katana (same rule) stands for it |
| (13) E9.2 no row counts one reload per item on a first Gear visit | check | none does: `python3 -c "import json;[print(r['id']) for r in json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows'] if 'reload' in json.dumps(r).lower() and 'gear' in json.dumps(r).lower()]"` names 4 rows (deity, drop, slot kinds, worn item); each names a reload in its notes, none counts reloads |
| (14) E9.3 a weapon beside a light shield `(two-weapon `; a light crossbow beside a light shield | `sheet-sample-first-sample-skills-and-weapons` (new) | green |
| (15) E9.5, E9.14 an Advanced Class Guide class's class-skill total | `sheet-sample-second-sample-skills-and-weapons` (Swashbuckler's Bluff) | green |
| (16) E9.6, E9.20, E9.23 Bluff +16 rank 7, Perform (Oratory) +10, screen and print | same row; printed page §4 | green |
| (17) E9.10 the coin shot 1d6+4 | `sheet-sample-first-sample-skills-and-weapons` (the parts 1d6, +1 and the feat term +3); printed page §4 (`1d6+4`) | green |
| (18) E9.13 the spell picker's book title | `sheet-add-spell-picker-detail-names-the-book` (new) | green |
| (19) E9.16 `+1 Skill Rank` waits for a skill, then rank and total 1 higher on the panel and the print; `Add Language` in both places | `sheet-misc-skill-award-asks-for-a-skill`, `sheet-misc-skill-award-raises-the-skill`, `sheet-misc-add-language-award-reads-in-both-places` (new); printed page §4 | green |
| (20) E9.21 `+1 Skill Bonus`; `-1 Skill Rank` | `sheet-misc-skill-bonus-award-leaves-the-rank`, `sheet-misc-minus-skill-rank-award-lowers-the-rank` (new) | green |
| (21) E9.22 the second sample's Misc Selected list and print name the skill; the repeatable row stays green | `sheet-sample-second-sample-misc-gm-awards` (new), printed page §4; `sheet-abilities-repeatable-pick-taken-twice-reads-x2` | green |
| (22) E1.2 the first sample's favored class; both samples' Traits; the charged item's line; the import log's lists | `sheet-sample-first-sample-favored-class`, `sheet-sample-second-sample-traits`, `sheet-sample-first-sample-traits`, `sheet-sample-first-sample-gear-pack-charged-item`, `import-sample-report-second-sample-lists`, `import-sample-report-first-sample-lists` (new) | green |
| (23) E1.3 the second sample's GM awards on Misc | `sheet-sample-second-sample-misc-gm-awards` | green |
| (24) E1.4 `fully allocated` after a sample's import (offered) | `sheet-sample-second-sample-skills-and-weapons` | green |
| (25) E7.1 the Biography rows of `tab-timing.json` | not a `spec.json` row | that file is E7.7's |
| (26) E9.19 both ioun stones worn; E9.24, E7.6 | `sheet-sample-second-sample-gear-ioun-stones-worn` (new) | green; E9.24 and E7.6 name no row |
| Run 8: E7.8, a row reading a Class Features reference row past the first 40 | search | none: the rows that open the Class Features sub-tab are `sheet-abilities-starfinder-class-features-pick-one`, `sheet-abilities-subtab-class-features` and `sheet-sample-first-sample-favored-class`; they read a Starfinder pick list, the sub-tab names and the favored class line, not a reference row past the 40th |
| Run 9: E7.9, the loading note at the open | `sheet-one-time-move-loading-note-close` (new) | green: the Close click finds the note's button; the note's own words are not read, because a row that ends on a screen with "Loading" fails the harness's global check |
| Run 10: E7.11, the Close button beside the loading note | same row | green |
| Run 10: E7.11, the note of a failed move | no row | no committed file and no sample holds a move that fails |
| Run 10, 11: E9.26 the combined pool line 7, grit "cannot go higher than 1", sheet and print | `sheet-sample-second-sample-combined-pool-line` (new); printed page §4 | green |
| Run 11: E9.27 a one-class swashbuckler's panache figure with favored class picks | no row | no committed file and no sample holds one: the committed swashbuckler has no favored class pick, the second sample is multiclass (E9.27 receipt) |
| E9.25, E7.10 | none named | their receipts name no row |

## 3. Red before the fixes (test first)

The four changed rows ran alone with `--only` on the card's base `913bb48e3c5` before the change to `spec.json`
(`$HOME/smoke-stc51-e8-1-red`): `1/4 green, 3 red`; `pack-load-character-opens-pack-character` red at the
`Open Lantern Road character (Lantern Road)` click; `sheet-weapons-rifle-attacks-and-range-bands` red on
`Full attack: +9/+4/-1` and the two band lines; `sheet-languages-stored-aldric` red at the `Languages` click;
`sheet-gear-enter-on-worn-item` green with its old 20 s and 30 s waits. Its short waits (0.8 s, 4 s) on the code before
the gear fix: §3.1.

The new rows ran with `--only` on the code before the package: a scratch tree at
`95a0a22eb43` (the merge base of `tranche-51` and `develop`) with the screen harness of `tranche-51` laid over it
(`run.mjs`, `lib/`, `src/testSupport/uiProbe.ts`), its own build folder, removed after. Red, by row:

- the three pack rows: `target not found: 'Lantern Road character'` (the list had per-character Open buttons);
- the two languages edit rows: marker `LANGUAGES\nCommon, Dwarven` / `Common, Halfling` not found (the other place
  kept the old list);
- the two import report rows: the `TEMPLATESAPPLIED ... derived` and `Favored Class mapped` lines missing;
- the sample sheet rows: the open of a sample did not finish, or a tab click was not taken
  (`no probe report acknowledged command ... within 2000ms` at `Load` and at `Biography`);
- the samurai rows: the sheet did not open in the row's time;
- the gauntlet row: `Close report` not found; the loading note row: `one-time-move-pending-close` not found;
- the weapon step rows: marker `... — choose a weapon` not found, and the level-up row `Search feats…` not found;
- the five Misc award rows: `Choose a skill first.` not found, `Choice for <award>` not found;
- the two Aldric estoc rows: `Estoc` not found; the spell picker row: `Core Rulebook` missing.
- green there: `sheet-tab-click-lands-while-open-catalogs-load` (so it does not tell the code before from after; the
  sample row of item 11 is the one that does, by the unacknowledged clicks above).

Not run on the old code: the sample rows after the first five (the old app stalled at each sample's open; stopped by
pid to save the host), and the rows added after that run (`sheet-sample-second-sample-tab-click-while-the-open-runs`,
`sheet-sample-first-sample-gear-pack-charged-item`).

### 3.1 Attempt 2: red before the fixes

- The two create-form rows, on the card branch with the two frontend fixes set aside (the tree of `origin/tranche-51`
  for those files; `$HOME/smoke-stc51-e8-1-a2red`): `0/2 green, 2 red`, both `target not found: 'Exotic Weapon
  Proficiency (Core Rulebook)' at row step 11`: the Feats dialog is open (`Options (781)`, Qualified ticked) and the
  weapon feat is not listed (CODEX-520). With CODEX-520's fix and before CODEX-524's, the refusal row was red on
  `forbidden string present: 'Failed to load'` (`$HOME/smoke-stc51-e8-1-a2g4`).
- The five rows of CODEX-522 and the prestige row: red in the run of §1 (§1.1), on the code before the fix.
- The unit tests: `buildItemPickerConfig.test.ts` red `the sheet keys the item picker on its kind, so the weapon step
  reloads its list`; `manageItems.test.ts` red `a weapon feat the character qualifies for is selectable: expected true,
  got false` (`npm test -- buildItemPickerConfig manageItems.test`, `0/2 test files passed`); green after the fix
  (`2/2 test files passed`).
- `sheet-gear-enter-on-worn-item` with its short waits on the code before the gear fix: red on the code before the gear fix: scratch tree at `95a0a22eb43` with the screen harness of the card branch laid over it (`run.mjs`, `lib/`, `src/testSupport/uiProbe.ts`), its own build folder, the final `spec.json` passed by `--spec`; `RUN_DESKTOP_AGENT=stc51-e8-1o node scripts/ui-smoke/run.mjs --spec <final spec.json> --only sheet-gear-enter-on-worn-item --out $HOME/smoke-stc51-e8-1-gearred`: `0/1 green, 1 red`, exit 1, `expected string missing: 'In Backpack'; forbidden string present: 'LongswordWorn'; forbidden string present: 'Main hand\tLongsword'` (after 0.8 s and 4 s the longsword is still worn: the old Gear screen had not finished the move). Green on the final code in attempt 1's run (§1). Tree and build folder removed after.

## 4. Printed pages (Save PDF on the built app, read with `pdftotext -layout`; the PDFs deleted after)

- The committed samurai: `+3 keen katana  +24/+19/+14  1d8+10  15-20/x2  —`.
- The second sample: skills table `Bluff +16`, `Perform (Oratory) +10`; Misc list `+1 Skill Rank (Diplomacy)`,
  `+1 Skill Rank (Bluff)`, `+1 Skill Rank (Knowledge (Planes))`; class features `Grit, Panache & Luck  7 points`,
  `Shared Pool = 7`, `usually cannot go higher than 1`.
- The first sample: weapons `Silver Coin Shot (carried)  +9/+4  1d6+4`, `Masterwork Light Crossbow (Small) (carried)
  +8/+3  1d6`.
- Aldric after a `+1 Skill Rank` award on Bluff: skills table `Bluff +0` (the screen read -1 with no rank before),
  Misc list `+1 Skill Rank (Bluff)`.

## 5. What this run does not cover

- The Windows and macOS builds and the release build (a dev build on Linux only).
- A row that is green proves its marker and expected strings on that screen, nothing between them; a Weapons-tab row
  reads the damage parts, not a sum (the tab shows no sum).
- Sample rows are skipped where `$CODEX_TAB_TIMING_SAMPLE_DIR` is unset; the PR check does not run screen tests.
- The 304 rows outside §1.3 ran on `913bb48e3c5`, not on the final code; §1.3 says why the change reaches none of them.
- The create form's own refusal words do not show while the weapon select is required (the browser's check comes first).
