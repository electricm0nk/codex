---
title: STC-51 — decisions
artifact_type: decisions
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — decisions

Source: `docs/stc/stc-51-intake.md`. Operator words are quoted from it as they stand. "Lead" marks the lead's reading
or pick; the operator may overturn it. The intake numbers its two rulings and its four answers as one list, 1 to 6;
D-1 and D-2 keep that numbering.

In repo text the operator's two samples are "the first sample (Skald 8 / Shifter 1)" and "the second sample
(Swashbuckler 10 / Gunslinger 1)". Where an operator quote names a character, the name is replaced by that label in
square brackets.

## D-1. The intake rulings (operator, 2026-12-27)

1. **All pack differences are fixed in STC-51.** The lead offered three options; the operator answered *"2"*: fix all
   pack differences in STC-51, also the parts not seen. It agrees with STC-50 intake ruling 6 (operator,
   2026-12-22): *"I don't like the way other packs were treated differently from core in stc-49. We need them to all
   act as indistinguishable from each other."*
   **Depth:** *"level 1 for now"*. In STC-51 a pack character is in the one list and every action on that list works
   for it: load, delete, preview and the others. Levels 2 (one save store and one set of commands) and 3 (one build
   screen and one print path) are not in STC-51. The list of places where the code treats a pack apart is still made
   in this package (card E3.3), so a later package starts from it.
2. **An import is judged on totals.** *"We should focus on totals with our imports."* The lead's reading: where a
   PCGen file is uneven inside (too many points at one level, too few at another) and its total is right, Codex shows
   the total and raises no error and no leftover. The import check compares the totals a player reads (Armor Class,
   skill points left, saves, attack lines), for every operator sample. The operator confirmed it: *"your reading on
   ruling 2 is correct."*

## D-2. The answers of 2026-12-27 (operator: "yes to all", to the lead's four picks)

Each answer below is the lead's pick, in the intake's words, accepted by the operator ("yes to all"). They are the
lead's words, not the operator's.

3. Lead's pick, accepted by the operator: a tab switch on a loaded character takes under 1 second on the operator's
   machine. The measure is in the package's check, so it cannot slip back (item 11).
4. Lead's pick, accepted by the operator: the operator tests the newest alpha from `develop`
   (`gh release list --limit 1`). Each fix is checked on the alpha that holds it.
5. Lead's pick, accepted by the operator: waiting cards that join STC-51 are those a user sees. CODEX-424 (labels show
   bare codes), CODEX-143 (gauntlet weight), CODEX-135 (pack sheet marks). CODEX-150, CODEX-411 and CODEX-412 are in
   through item 11. The other waiting cards (converter, tools, test time) stay out.
6. Lead's pick, accepted by the operator: no graph refresh at the end of this package.

Closed by the lead, not by the operator: the two intake questions that asked for more numbers (what else differs on
the first sample; the skill points left that Codex shows for the second sample). Card E0.3 reads both from the import
itself, on every operator sample.

## D-3. Languages: both places on the screen, the Bio section only on paper

- **Screen** (operator, 2026-12-27, item 5): *"skills panel and biography."* The languages show in the Skills panel and
  in the Biography tab, from the one saved list (`CharacterBioDto.languages`). A change in one place shows in the
  other. Card E4.1. The lead reads "biography" as the Biography tab.
- **Paper** (operator, 2026-12-27, item 14): *"Move languages on the printed page to the Bio section."* On paper the
  languages print in the Bio section, not on page 1. Card E5.4.
- This changes the STC-40 page-1 placement on paper only
  (`grep -n -i 'languages' docs/stc/stc-40-pf-sheet-design/decisions.md`). The STC-40 record is closed and is not
  edited; this entry is the record of the change.
- Ruled 2026-12-27 (Q-1, D-16): a default print, with the Bio box off, carries no languages.

## D-4. Range bands: each band with its own value

Operator, 2026-12-27 (item 7, as the intake records it): each band with its own value. The attack line of a ranged
weapon lists each range band with the attack value at that band, for example 20 ft. +18, 40 ft. +16, 60 ft. +14.
And item 8: *"We need to ensure that all the attack values are present."*

Package defaults on what the intake left open (lead; cards E2.1 and E5.2 use them):

- A band carries the first attack's value. The full attack shows once beside the bands.
- Every band of the weapon is listed and the list wraps. (A projectile weapon has 10 bands, by reading
  `grep -n -i 'projectile' src/rules_core/damage_total.rs`; scout record `artifacts/cycle_0/scout/attack-lines.md` finding 5.)
- On the screen and on paper the words are the same.

## D-5. The estoc chain, and Codex rule CR-1 (Slashing Grace takes the estoc)

The operator's words (all 2026-12-27, item 10):

- *"I will swap it by hand. We just need to make sure that the estoc gives the bonuses of a one-handed finesse weapon
  because of the exotic weapon specialization. I can handle the rest."*
- *"The exotic weapon specialization should force you to choose which weapon. When the logic is fixed, [the second
  sample] can choose Estoc."*
- *"The screen should force you to select from the list. If it's in there already, that's fine."*
- *"I believe it is the exotic specialization that gives the one hand. And once it's one handed you can apply the
  slashing grace feat to it."*
- *"Slashing Grace should take the estoc IF you have exotic weapon specialization on it."*

The lead reads "exotic weapon specialization" as the feat Exotic Weapon Proficiency (Estoc). That is the feat in the
operator's file and in the estoc's record (`data/corpus/melee_tactics_toolbox/equipment/estoc.json`).

The chain, in three parts:

1. Taking Exotic Weapon Proficiency forces a weapon pick from a list, and Estoc is in it (card E2.3). The scout found
   that Estoc is not in today's list, so "if it's in there already" does not hold.
2. With Estoc picked, the estoc is a one-handed weapon that takes Weapon Finesse (card E2.2). This is the estoc's own
   record text: "Wieldable one-handed with Exotic Weapon Proficiency (Estoc), can be used with Weapon Finesse if also
   have Exotic Weapon Proficiency (Estoc)".
3. **Codex rule CR-1.** Slashing Grace's pick list holds Estoc for a character with Exotic Weapon Proficiency (Estoc),
   and for no other character. With that pick and the estoc in one hand, Dexterity goes on the estoc's damage in
   place of Strength (cards E2.2 and E2.3).

CR-1 departs from the feat's printed text: Slashing Grace takes "one kind of slashing weapon", and the estoc is a
piercing weapon (`TYPE:...Piercing` in the estoc's record). The source of CR-1 is the operator's ruling above. The
totals check holds any difference that CR-1 causes as a `codex-rule` row that names CR-1 and this entry, not as a
difference.

Ruled 2026-12-27 (D-16): Q-4, the same rule for the bastard sword, katana and dwarven waraxe ("All four weapons"), and
Q-5, an estoc held without the feat loses finesse ("Yes, by the book"). Card E2.2 appends its entry below when it lands.

## D-6. The import stays true to the file

From the item-10 ruling (*"I will swap it by hand ... I can handle the rest."*): the importer does not rewrite the
operator's custom masterwork longsword into an estoc, and does not drop the workaround feat. The swap, the name and the
workaround feat are the operator's, by hand. The import fixes of E1 change how a stock PCGen line lands (as what it is:
a template, a trait, a favored class, a GM award), not what the file says.

## D-7. A tab switch takes under 1 second

From answer 3. Lead, for how it is held:

- The measure is from the tab click to the settled screen: the tab is selected, no command is pending, and no
  "Loading" text shows (card E0.4).
- The limit is 1000 ms per row, on every sheet tab and every Abilities sub-tab, on a committed character, the default
  character and a heavy committed multiclass character that E0.4 picks (card E7.7). Every one of N clicks after the
  load must be under the limit: the worst click decides, not the best, because the operator's complaint is the switch
  itself. N is stated in the timing spec.
- The screen tests run a dev build at opt-level 2 (scout record `artifacts/cycle_0/scout/performance.md` finding 11),
  not the alpha. So the check guards that build. The acceptance of item 11 is the operator's reading on the alpha
  (answer 4).
- If a tab is still over the limit after E7.1 to E7.6, that is a blocker for E7.7, not a deferral.

## D-8. No graph refresh

Answer 6 (overlay §16). The package has no graph card. `epic-breakdown.md`, `youtrack.md` and the closure epic name
none.

## D-9. Build version for tranche 51: `0.51.<build>`

Overlay §12: `<major>.<tranche-base>.<build>`. Major stays 0. The tranche base is 51. The build number goes on from
the last alpha and never resets (the last alpha at package build: `gh release list --limit 1`). The version surfaces
read `0.50.0` today (`git grep -n '0\.50\.0' -- . ':!docs'`) and move to `0.51.0`, test first where a test pins the
version. `docs/stc/current-release.json` moves to `"tranche": 51` and this package's release notes. If `origin/develop`
already holds a higher version, the higher one stays.

Card E8.2 does it: its owned files hold the version surfaces and `docs/stc/current-release.json`
(`grep -c '0.51' docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json` prints a count above 0). The model
is the STC-50 move, `git show --stat 21a12009220`. This closes the former open question Q-8.

## D-10. Who merges

Overlay §8 (operator ruling 2026-11-20). The lead opens the `tranche-51 -> develop` pull request at closure and merges
it with `scripts/merge_pr.sh <n>` once its check is green. The lead watches the build after the merge
(`publish-tester-release.yml`) to green; a red build is a blocker. No operator gate card comes before `develop`; the
operator reviews the alpha. The operator alone gates `develop -> test` and `test -> main`. No one commits on `develop`.

## D-11. This session runs the package

The lead session that built this package runs it. It dispatches every card through `Workflow` runs and hands nothing
over to another session.

**Cards that wait for a ruling (lead, 2026-12-27).** A card with tag `needs-todd` is not dispatched, and neither is a
card that waits on it; the other cards go on. The card is built after the operator's answer, to that answer, so no
card is built to a pick the operator may overturn. At package build this holds back more than half the cards, most of
them behind E0.1 (Q-6); the list and the walk that counts them are in `HANDOFF.md` "Open questions". So the lead asks the operator for
Q-1 to Q-7 with the go.

## D-12. Package numbers and card ids stay out of code and test names

No code identifier, test name or test file name holds `STC-51`, `stc51`, `CODEX-<n>` or a card id such as `E2.2`.
Tests are named by what they check. Package numbers and card ids belong in receipts, commit messages and these docs.

## D-13. The operator samples stay outside the repo

The two samples are in `$HOME/workspace/outbox/codex/samples` with their PCGen exports and their open-work lists under
`parity/`. They, their exports and their content never enter the repo. A gate labels them `operator-1` and
`operator-2` by sorted place and prints no name. Every run that reads them is forced onto this host with
`RUN_TESTS_GUESTS=` (a guest has no samples and would pass as SKIPPED).

## D-14. Test lanes

Changed 2026-12-27 by D-18 (the broker first).

- **The broker first.** A cargo run that reads no operator sample goes first to the test broker, through the wrapper
  outside the repo `~/.local/bin/stc50-lease <command>` (STC-50 D-17). Its header: `LEASE_WAIT` is the seconds it waits
  for a machine (default 600), `LEASE_TARGET` is `root` (default) or `desktop` (the warm build folder it points
  `CARGO_TARGET_DIR` at), and **exit 75 means no machine: nothing ran**. The wrapper sends the HEAD commit only, so the
  agent commits before it leases; files written on the machine are lost. On exit 75 the agent runs the same command at
  once through `scripts/run_tests.sh` on this host, and never waits or leases again for that step.
- **This host, through the door.** A run that reads an operator sample (`RUN_TESTS_GUESTS=`, D-13), every screen-test
  run, every run that is not cargo, and the fallback after exit 75 go through `scripts/run_tests.sh` here, under its
  cargo limit (`grep -n 'MAX_CARGO=' scripts/run_tests.sh`). The door's own guest list is empty
  (`grep -n '^RUN_TESTS_GUESTS' ~/.config/codex/test-guests.env`) and the door cannot lease
  (`grep -c lab_lease scripts/run_tests.sh` prints 0; CODEX-345, out by answer 5).
- **The picker first.** Each card's test step starts with `python3 scripts/affected_tests.py --base tranche-51` and
  runs what it prints, plus what the agent knows reads the change.
- **The wide check is GitHub.** The PR check (`.github/workflows/pr-tests.yml`) runs the full sets. No local full
  suite, no slow tier and no `verify.sh --release` (AGENTS.md rule 10), on this host or on a leased machine.
- **The one long local run** is the screen tests, once on the final code (card E8.1): no workflow runs them.

## D-15. Entries the cards append

Cards E2.2, E5.3 and E5.4 append their entries at the end of this file, below the last entry, in landing order (D-20).
Each entry names its card and its date.

## D-16. The operator's answers to Q-1 to Q-7 (operator, 2026-12-27)

Given in dialogs on 2026-12-27. The questions and options are `risks-and-open-questions.md` §3; the operator's words
are quoted as he wrote them.

- **Q-6** (the old "explained" rows beside the samples): *"All are open work"*. Pick (a): every row of the old lists
  counts as open work until the operator rules on it. Cards E0.1, E0.3.
- **Q-4** (the one-handed rule for the estoc, the bastard sword, the katana and the dwarven waraxe): *"All four
  weapons"*. Pick (a): one generic rule for every such weapon; characters that hold the feat on them get new numbers.
  Card E2.2.
- **Q-5** (remove finesse from an estoc held without the feat): *"Yes, by the book"*. Pick (a): without Exotic Weapon
  Proficiency (Estoc) the estoc takes neither Weapon Finesse nor Swashbuckler Finesse. Card E2.2.
- **Q-7** (when rule-pack characters show on Load Character): *"Always, as today"*. Pick (a): under every rule set.
  Card E3.1.
- **Q-1** (languages print only when the Bio box is ticked): *"Yes, only with Bio ticked"*. Pick (a). Card E5.4.
- **Q-2** (does a Not Carried weapon print on page 2): *"If it's equipped or in the pack.   Not items that are
  stashed"*. Lead's reading: page 2 lists a weapon that is equipped or carried in a pack; a stashed weapon (Not
  Carried, for example on the mule) does not print. This is not the lead's pick (a); it is close to (c) for stashed
  weapons. Card E5.3.
- **Q-3** (where the other weapons print when Abilities and Feats is not ticked): *"A page of their own"*. Pick (b),
  not the lead's pick (a). Card E5.3.
- **The review's question** (a portrait in a rule-pack character's preview at level 1): *"Later package"*. It stays in
  `later_package` of `artifacts/cycle_0/card-plan.json`. Card E3.1 shows no portrait for a rule-pack row.

The cards E0.1, E0.3, E2.2, E3.1, E5.3 and E5.4 are written to these answers in `card-plan.json`, `card-plan.md`,
`epic-breakdown.md` §3 and their YouTrack descriptions (E5.3's title too). Each of CODEX-440, CODEX-442, CODEX-449,
CODEX-451, CODEX-457 and CODEX-458 carries the answer as a comment, and none carries tag `needs-todd`.

## D-17. The go (operator, 2026-12-27)

The operator, 2026-12-27, verbatim: *"use the stc skill to generate a construct. then create a workflow using
ultracode"*. The lead reads it as the go for this run: the package is built with the STC skills, and its cards run in
a `Workflow` run as `workflow-instruction.md` says.

## D-18. Test lanes: the test broker first (lead, 2026-12-27)

Lead's ruling. The test lanes follow the operator's standing ruling STC-50 D-17
(`docs/stc/stc-50-remaining-pf-books-in-lanes/decisions.md`): Operator: *"Remember to use our test-broker"*. That
entry replaced "local only" for cargo test runs; it made the wrapper `~/.local/bin/stc50-lease` and kept local cargo
as the fallback. So in STC-51 a cargo run that reads no operator sample goes to the test broker first, through that
wrapper. Exit 75 (no machine) means nothing ran; the agent then runs the same command through `scripts/run_tests.sh`
on this host, at once, never waiting. A run that reads an operator sample, and every screen-test run, stays on this
host through the door. D-14, `technical-requirements.md` "Test lanes" and `workflow-instruction.md` §2.2 step 7 and §4
say this. The wrapper and its token file were checked on 2026-12-27 (`ls -la ~/.local/bin/stc50-lease
~/.config/codex/test-broker.token`); no lease was run to check it.

## D-19. E2.3's scope: the weapon chooser feats only (lead, 2026-12-27)

Lead's ruling. In card E2.3, "the save refuses a feat with no target" covers the weapon chooser feats the operator
ruled on (Exotic Weapon Proficiency, Slashing Grace, and the weapon feats that share that one picker). It does not
widen to skill or school chooser feats. It widens another feat's pick list only where the criterion of intake item 10
needs it (Weapon Focus, Slashing Grace's prerequisite). Anything wider is in `later_package`.

## D-20. Three files go by landing order, not by the waits (lead, 2026-12-27)

Lead's ruling, the explicit exception to "one owner at a time, in the plan's order" (`epic-breakdown.md` §2). D-15
says it only for this file; this entry says it for all three:

- `docs/testing/test-inventory.tsv` and `docs/testing/test-inventory.md` (cards E0.4, E1.2, E1.3, E2.3, E3.1, E4.1,
  E7.3, E7.4, E7.6): in landing order. Each card rebases, keeps both sides' rows, adds or changes its own, and
  re-renders the `.md` with `python3 scripts/test_inventory.py render` (never merged by hand).
- `decisions.md` (this file; cards E2.2, E5.3, E5.4): appended below the last entry, in landing order.
- `progress.md`: the lead alone writes it during the run; E8.2 and E8.3 write it at closure, in that order.

## D-21. Run 1 covers E0 to E7 (lead, 2026-12-27)

Lead's ruling. The first `Workflow` run dispatches the cards of epics E0 to E7 and the found cards they file. E8
(closure) starts in a later run, after the lead has read run 1 and dispatched the found cards of E0.3.

## D-22. The exotic wield chain, and CR-1 in the engine (card E2.2, 2026-12-27)

Card E2.2 (CODEX-449), written to D-5 and D-16 (Q-4 "All four weapons", Q-5 "Yes, by the book").

- **The rule.** A weapon whose own sheet-rule record carries a bonus to `weapon wieldcategory` gated on a rules
  variable at 1 or more (the book's `<weapon>ExoticUse` flag, which the book sets from Exotic Weapon Proficiency in
  that weapon in an internal line the corpus does not hold) is held that many steps lighter when the character's
  Exotic Weapon Proficiency names the weapon or the weapon its proficiency names. The engine reads the chain, never a
  weapon's name (`damage_total::held_wield_category`). It moves the estoc, the bastard sword, the katana and the dwarven
  waraxe, and the named and magic weapons built on them: 15 corpus records
  (`grep -rl 'PREVARGTEQ:[A-Za-z]*ExoticUse' data/corpus/*/equipment | wc -l`), 20 sheet-rule chains (the walk of
  `data/sheet_rules/*/equipment` for a `weapon wieldcategory` target gated on a `Var`, in the card's receipt).
- **What follows the held category.** Strength on damage (x1 one-handed, x1.5 two-handed), Power Attack's damage,
  the one-handed damage rules (Slashing Grace), and the light or one-handed piercing test of Swashbuckler Finesse,
  Swashbuckler Weapon Training and the rules like them.
- **Finesse (Q-5).** A weapon whose exotic wield chain the character does not meet takes no Weapon Finesse and is not
  a one-handed piercing weapon for the swashbuckler rules; with the pick it takes both, as its record allows.
- **CR-1, the damage half.** Slashing Grace picked on the Estoc puts Dexterity in place of Strength on the estoc's
  damage only when the estoc is held one-handed, that is with Exotic Weapon Proficiency (Estoc). No new damage rule:
  the Slashing Grace entry already matches its pick by name and refuses a two-handed weapon. The pick-list half of
  CR-1 is card E2.3's.
- **Not read.** A wield chain gated on something other than a rules variable (the dorn-dergar's feat, a sword's
  Strength 18) and the variable's other sources (the tengu's swordtrained trait sets the bastard-sword and katana
  flags) are not read; such a weapon keeps its record's category.

## D-23. The other weapons: page 2, or a page of their own (card E5.3, 2026-12-27)

Card E5.3 (CODEX-457), written to D-16 (Q-2 "If it's equipped or in the pack. Not items that are stashed"; Q-3 "A
page of their own").

- **The split.** Page 1's Weapons block lists the weapon rows the engine flags in hand: each weapon in hand, the
  Unarmed strike, natural and class-feature attacks. Every other weapon row (equipped or carried in a pack, not in
  hand) prints with its numbers in the `otherWeapons` block, its line marked "(carried)" as before. The two blocks are
  built by one function (`gear::weapon_lines`) over the same rows, so the numbers are the engine's in both.
- **Where it prints.** With Abilities and Feats ticked: the first block under that section's title, the top of
  page 2. Not ticked: a page of its own right after page 1 (and, with Primary not ticked, the first page). With
  neither Primary nor Abilities and Feats ticked it still prints, on a page of its own ahead of the other ticked
  sections (corrected by the checker of run 2: the first reading, "it does not print", went against Q-3). A print needs
  one ticked box (`print.no_sections`), so the weapons never print alone.
  A character with no such weapon prints no block and no empty page.
- **Stashed.** A weapon left Not Carried has no engine weapon row, so it prints on no weapons block; the Inventory
  section still lists it under Not Carried. Nothing new in the engine.
- **Vocabulary.** `otherWeapons` is a print-only id of `golden/block_vocabulary.json`.
- **Unchanged.** The Show the math section's Weapons breakdown (`weapons_breakdown`) still lists every weapon row,
  carried ones marked, as before.

## D-24. The languages print in the Bio section, not on page 1 (card E5.4, 2026-12-27)

- **The move.** The `languages` block leaves page 1's list (`layout/pf1e.rs` `SHEET`) and opens the Bio section's
  list, before the Details form: Bio, Languages, Details, Rest and Recovery. It keeps its block, look and words (the
  known list as one comma list). This overrides the STC-40 page-1 placement (STC-40 `decisions.md` §24.3.3); that
  closed file is not edited.
- **Why before the Details.** The Details look fills the rest of its page with ruled lines, so a block placed after
  it was pushed onto the Rest and Recovery page (found by the red run of
  `print_pf_blocks_bio_prints_every_detail_then_notes_then_ruled_lines`). Before it, the ruled lines take what is left.
- **Default print.** The Bio box is off by default, so a default print carries no languages (Q-1, D-16).
- **Pins moved.** `PAGE_ONE_BLOCKS` 13 to 12; the golden headings of the six Pathfinder cases; the vocabulary text;
  the proof case that prints seven languages now ticks the Bio box (`aldric-languages7-<paper>-bio.pdf`).

## D-25. E6.1 is landed and complete; its checker's note is a found card (lead, 2026-12-28)

Lead's ruling (territory and sequencing; not the operator's). The lead merged `origin/stc51/e6-1` into `tranche-51`
(merge commit dd95d49b656). Check: `git merge-base --is-ancestor 58d44506171 origin/tranche-51; echo $?` prints 0, and
the same for 65694a872e3. That was the one open item of the checker's attempt 3, so E6.1 (CODEX-459) is complete and
`Done`. The worktree `.worktrees/stc51-e6-1` and the branch `stc51/e6-1` (local and remote) were removed after
`git log origin/tranche-51..stc51/e6-1` printed nothing; no build folder `$HOME/cargo-target/stc51-e6-1` existed.

The checker's attempt 1 saw one surface the card's criterion does not name: the spell picker on the Spells tab still
shows a book's code (`itemPickerFilter.ts`, `mapSpellCatalogEntries`). It had no card. It is now CODEX-497, card E9.13.

## D-26. E4.1 is complete; its sample rows and the broken screen row are E8.1's (lead, 2026-12-28)

Lead's ruling. Three attempts of E4.1 (CODEX-454) ended partial for one reason: what was left is in
`apps/desktop/scripts/ui-smoke/spec.json`, which only E8.1 writes. So these move into E8.1's text and CODEX-469:

- the two sample rows: each sample's whole language list readable, wrapped, in the Skills panel and in the Biography
  tab, on the built app;
- the repair of the screen row `sheet-languages-stored-aldric`, which E4.1's change broke (it was already in E8.1's
  Notes; it is now in its criterion).

The cross-place edit row was E8.1's from the start. With that, E4.1 is complete on its landed commits 0e3fde66383 and
8f968345be0, and CODEX-454 is `Done`. E7.2's wait on E4.1 is met. A sample row in spec.json reads the sample from a
folder outside the repo and holds no name and no content of it (D-13).

## D-27. E3.1 owns `buildCharacterHubListSurface.ts` (lead, 2026-12-28)

Lead's ruling on Q-9 (`progress.md` "Open blockers"), option (a). `apps/desktop/src/characterHub/buildCharacterHubListSurface.ts`
joins the Owns of E3.1 (CODEX-451): the one list needs each core row's save time, and that file builds the core rows.
No other card owns the file (`grep -c buildCharacterHubListSurface docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json`
counts E3.1's lines only). It is a write-scope question between cards, so it is the lead's and not the operator's: tag
`needs-todd` is off the card. The card lands `stc51/e3-1` in run 3.

## D-28. E1.2 owns `trait_effects.rs` and `trait_picker.rs` for one trait row (lead, 2026-12-28)

Lead's ruling on Q-10, option (a). `src/rules_core/trait_effects.rs` and `apps/desktop/src-tauri/src/trait_picker.rs`
join the Owns of E1.2 (CODEX-445), for three things only: one `SKILL_CHOICE_TRAIT_BONUSES` row for World Traveler
(Diplomacy, Knowledge (local), Sense Motive, +1), the table's length check, and the picker's count text. Then the
second sample's Diplomacy carries its +1 and criterion (2) holds in full. A general fold of converted trait records into
the skill totals (option (c)) is not in this package.

No other open card of the plan owned either file: E7.4 owned `trait_picker.rs` and is `Done`. The found card E9.6 owns
`trait_effects.rs` and waits for E1.2. Tag `needs-todd` is off the card.

## D-29. CODEX-495 is card E9.1: two hands keep 1.5 times Strength (lead, 2026-12-28)

Lead's ruling. The desktop committed-characters gate shows two differences on `tranche-51`: the psychic warrior's
adamantine bastard sword and the samurai's keen katana read Strength x1 on damage where PCGen reads x1.5
(CODEX-495, found by E7.5).

- **The cause to prove first** is E2.2 (D-22): its rule moves the weapon one step lighter whenever the character holds
  Exotic Weapon Proficiency in it, whatever the grip. Both committed characters hold the weapon in both hands.
- **The rule, by the book.** Exotic Weapon Proficiency lets the weapon be used in one hand. Held in two hands it still
  takes 1.5 times Strength. D-22's "What follows the held category" applies to the grip the character has, not to the
  feat alone.
- **Done when** the committed-characters gate reads 0 differences again, with no row added to a list.
- It is a found card of run 3, tier opus. E2.3 and E7.6 wait on it.
- It also carries the note of E2.2's checker: `body_slots.rs` `worn_slot` still holds an estoc with the pick in both
  hands.

## D-30. CODEX-474 is card E9.2: the Gear screen's one-time move is real work of item 11 (lead, 2026-12-28)

Lead's ruling. On the first Gear visit of an imported character the one-time move costs one write and two whole sheet
loads per item, in order and with no click. E0.4 measured it: a tab switch after Gear took 252,100 ms on one sample
and did not settle within 600 s on the other (CODEX-474, its comments of 2026-12-28; `artifacts/E0/tab-switch-receipt.md`).
E0.4's checker left it for the lead to close as explained or move to E7. It is not "explained": the operator's
complaint is the wait itself (D-7). It is a found card of run 3, tier opus; E7.6 and E7.7 wait on it.

## D-31. Not in run 3: CODEX-480, CODEX-481, CODEX-482 and CODEX-473 (lead, 2026-12-28)

Lead's ruling.

- CODEX-480 (Not Carried gear lines), CODEX-481 (old list rows the gates no longer measure) and CODEX-482 (an
  equipment-set quantity) keep tag `needs-todd`. Each needs the operator's ruling, so by D-11 none is dispatched. They
  stay open work of the package (Q-6, D-16) and E8.1 does not start while one is open.
- CODEX-473 (the test guest closes the lease connection mid-run) is not this repo's code: the guest and the wrapper
  are outside the repo. It gets no card in this run. It is a retrospective item; the retro events with
  `--recurrence-key lease-machine-dropped` and `test-broker-connection-closed` are its record.

## D-32. The found cards are epic E9 (lead, 2026-12-28)

Lead's ruling. Runs 1 and 2 filed 26 found cards, CODEX-472 to CODEX-497
(query `subtask of: CODEX-439 summary: "Found in"`; CODEX-497 was filed in this step, D-25). 13 cards plan 21 of them,
1 is closed and 4 are not in run 3:

| Card | YouTrack | Also closes | Tier | Waits for |
|---|---|---|---|---|
| E9.1 | CODEX-495 | | opus | nothing |
| E9.2 | CODEX-474 | | opus | E7.2 |
| E9.3 | CODEX-489 | CODEX-485, CODEX-486, CODEX-490 | opus | nothing |
| E9.4 | CODEX-491 | CODEX-492 | opus | E9.1 |
| E9.5 | CODEX-475 | | opus | nothing |
| E9.6 | CODEX-488 | | opus | E1.2, E1.3, E9.5 |
| E9.7 | CODEX-487 | | opus | nothing |
| E9.8 | CODEX-477 | CODEX-478, CODEX-479 | opus | nothing |
| E9.9 | CODEX-483 | | opus | nothing |
| E9.10 | CODEX-494 | CODEX-484, CODEX-493 | opus | E1.4 |
| E9.11 | CODEX-472 | | opus | nothing |
| E9.12 | CODEX-496 | | sonnet | nothing |
| E9.13 | CODEX-497 | | sonnet | nothing |

The counts: `python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));e=[c for x in d['epics'] if x['id']=='E9' for c in x['cards']];print(len(e), sum(1+len(c['also_closes']) for c in e), len(d['found_cards_not_planned']))"`
prints `13 21 5`.

- **Merged.** Found rows with one file are one card, so two agents never hold that file at once: the four attack-line
  rows (E9.3), the two damage-line rows (E9.4), the three arms of the desktop gate's view (E9.8), the three kinds of
  item line in the importer (E9.10). A merged YouTrack card stays `Open`, names its card, and is set `Done` with it.
- **Closed, not planned.** CODEX-476 (the first sample's armour check penalty): E1.1 closed its 16 rows. Evidence, from
  `artifacts/epic_1/E1.1_cycle_receipt.md` "Figures": at f30d00a2c57 the first sample's desktop line went from 106 to 86
  differences; the 20 rows that left are E1.1's 4 and CODEX-476's 16 (`comm -23` of the E0.3 fields against the new
  differences), and `comm -13` prints nothing, so no row was added. Nothing was run again for this.
- **Waits.** Two open cards never own one file without a wait between them. The orders are in `epic-breakdown.md` §2;
  the check is a walk of `card-plan.json`: for each pair of open cards with a shared owned file, one must reach the
  other through `depends_on` (it found 0 pairs without one on 2026-12-28). The three landing-order files of D-20 stay
  the exception, and an E9 card that makes a new test file adds its inventory row the same way.
- **New waits on plan cards.** E2.1 waits for E9.2 (CharacterSheet.tsx). E2.3 waits for E9.1 (D-29) and E9.3
  (character_hub.rs). E7.6 measures last: it waits for every card that changes the engine, the importer or the sheet's
  screen code (E1.4, E9.1 to E9.7, E9.10) and for E9.12 (its test file). E7.7 waits for E9.2. E8.1 waits for all 13.
- **Tier.** opus, except E9.12 and E9.13, whose fix is stated and mechanical.
- **A cause outside Owns stops the card.** Most causes are guesses. Each card proves its cause first; a cause in a file
  it does not own stops it, and the lead sets the order.
- **Run 3** dispatches the open cards of E1, E2, E3 and E7 and these 13. E8 starts after it (D-21).

## D-22, the grip (card E9.1, 2026-12-28)

Added to D-22 under D-29: a copy the equipment set records in both hands (an imported `EQUIPSET:Both Hands` line, or
the both-hands slot of the Gear screen) keeps its record's wield category with Exotic Weapon Proficiency in it, and so
1.5 times Strength, Power Attack's two-handed damage and no Slashing Grace; the lighter category of D-22 applies only
to a copy held in one hand (`damage_total::resolve_weapon_damage_breakdown_with_grips`).

## D-33. E1.3 owns `class_shared_core.rs` and `skill_allocation.rs` (lead, 2026-12-28)

Lead's ruling on Q-14 (`progress.md` "Open blockers"), option (a). `src/rules_core/pilot_compute/class_shared_core.rs`
and `src/rules_core/skill_allocation.rs` join the Owns of E1.3 (CODEX-446). It is a write-scope question between
cards, so it is the lead's: tag `needs-todd` is off the card.

- **Engine half first.** The effective scores fold the Ability rule of each saved Misc pick once per saved pick: two
  saved `+1 CON Score Bonus` picks give +2. The count comes from the saved picks, not from the held set, which keeps
  one entry per record (E1.3's receipt, "Why the card stopped", point 4). A skill-rank pick is one rank under the
  max-rank rule.
- **Then the import half** in `map.rs`, as the card was written. The red test is on branch `stc51/e1-3`.
- **The other possible home of the rank fold.** The receipt names
  `src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs` as the second candidate. That file is E9.6's, and
  E9.6 waits for E1.3, so a wait already stands between the two cards. If E1.3 proves the fold belongs there, it
  writes it there and says so in its receipt; it does not stop for it.
- No other card that is not `Done` owns `class_shared_core.rs` or `skill_allocation.rs` (E7.5 owned the first and is
  `Done`). E1.4 and E9.6 still wait on this card.

## D-34. E9.1 owns `character_hub.rs` for its wiring lines, and is first in that file (lead, 2026-12-28)

Lead's ruling. Three attempts of E9.1 (CODEX-495) ended on the same wait: its engine half is landed (34a7ece3a6c), and
the prepared wiring lines in `apps/desktop/src-tauri/src/character_hub.rs`
(`load_saved_character_and_weapon_copies_at_root`: the import, the `both_hands` line, the argument) had no owner.

- `apps/desktop/src-tauri/src/character_hub.rs` joins E9.1's Owns, for those lines and nothing else.
- The order of that file is now E7.4 -> E9.1 -> E9.3 -> E2.3 -> E7.6. E9.3 gets a wait on E9.1. E9.3's own code in
  the file is landed (02a1301ba6e, a4816e76f53), so the prepared patch applies to it
  (E9.1's receipt, attempt 3: `git apply --check` exits 0).
- After the lines land, the committed-characters gate runs **once**, on the landed code. The card is complete when
  it reads 0 differences. The command is in E9.1's receipt, attempt 3.
- **The screen and print evidence moves to E8.1** (CODEX-469): the committed samurai's keen katana reads 1d8+10 on
  the Weapons tab and on the printed page, and an estoc held in both hands with Exotic Weapon Proficiency sits in the
  both-hands slot of the Gear screen. E8.1 owns `spec.json`, and its one screen run is the only long local run of the
  package (D-14). E9.1 does not start the app for it.

## D-35. The converter gap is a new card, E9.14; E9.5 waits on it (lead, 2026-12-28)

Lead's ruling: option A of E9.5's checker. E9.5 (CODEX-475) proved its cause on the data (its receipt, "Cause"): the
class-skill records of the Advanced Class Guide classes hang under the favored-class record of the same name, and the
class's own CATEGORY:Class ability has no converted record. The fix is in the converter, outside E9.5's Owns.

- **E9.14** is filed as a found card of E9.5 (its YouTrack id is in `youtrack.md` §7): `Task`, subtask of CODEX-439,
  `Open`, on the board, tier opus, size large.
- **It owns** the converter folder `crates/codex-ingest/src/pcgen_import/sheet_rule/`, the regenerated
  `data/sheet_rules/`, the `UNREAD_RECORD_SELECTED_CLASS_SKILLS` rows in
  `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs`, the fallback test and its count in
  `src/rules_core/pilot_compute/class_skill_sheet_rules.rs`, the two converter tests
  `crates/codex-ingest/tests/sheet_rule_convert_gate.rs` and `crates/codex-ingest/tests/sheet_rule_link_repair.rs`,
  and `docs/architecture/corpus-ingest.md`.
- **What else owns those files, and the waits.** `feat_pillar_and_pool_aggregation.rs` is E9.3's: E9.14 waits for
  E9.3. `class_skill_sheet_rules.rs` is E9.5's: E9.5 waits for E9.14. No other card of the plan owns the converter
  folder, the data tree or the two tests
  (`grep -n 'sheet_rule/\|data/sheet_rules\|sheet_rule_convert_gate\|sheet_rule_link_repair' docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json`
  names E9.14's lines, and read-only lines of other cards). E7.6 measures after it and E8.1 closes after it, so both
  wait for it.
- **The regeneration must not destroy a license or product-identity mark, and the card proves it with a diff**
  (three commands in its criterion): nothing under `data/corpus` changes; every changed file under `data/sheet_rules`
  is listed with its reason; no removed line holds such a field. The tree is regenerated whole by the converter and
  never edited by hand (`data/sheet_rules/GENERATED`).
- `data/sheet_rules` is read by most tests. The picker is expected to answer FULL for it; the full set then runs once
  for this card, with the reason set by the lead (AGENTS.md rule 10, the exception for a file most tests read).
- **E9.5 afterwards:** its red test of branch `stc51/e9-5` lands green and unchanged, then the desktop operator gate
  runs once and the criterion's grep count is taken.
- The plan now holds one card more: `python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`
  prints `found_cards` 14 and `all` 46, and the command of D-32 prints `14 22 5`.

## D-36. E9.13 owns the Spells tab model and its two tests (lead, 2026-12-28)

Lead's ruling on Q-12, option (a). `apps/desktop/src/characterHub/spellsTabModel.ts`,
`apps/desktop/src/characterHub/spellsTabModel.test.ts` and `apps/desktop/src/characterHub/spellPickerOffering.test.ts`
join the Owns of E9.13 (CODEX-497): the same title lookup at the second site, and the expected strings move to the
titles. No other card of the plan owns one of the three
(`grep -c 'spellsTabModel\|spellPickerOffering' docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json`
counts E9.13's lines only). A write-scope question between cards: tag `needs-todd` is off the card.

## D-37. E9.3 owns the Weapons tab model: a pair shows its two-weapon attacks beside the single attack (lead, 2026-12-28)

Lead's ruling on Q-13, question (2), option A. `apps/desktop/src/characterHub/weaponsTabModel.ts` and
`apps/desktop/src/characterHub/weaponsTabModel.test.ts` join the Owns of E9.3 (CODEX-489). For a weapon and a shield
(or two weapons) in hand, the Weapons tab shows the pair's two-weapon attacks beside each weapon's single attack. The
figures are the engine's two-weapon rows, which the print and the gate already read; the screen code computes
nothing. E2.1 owned both files and is `Done`; no other open card owns them.

## D-38. No bash with a buckler: the operator's ruling of the PCGen import package stands (lead, 2026-12-28)

Q-13, question (1), needs no new ruling. The ruling exists:

- **The operator's words** (2026-12-10): "keep our numbers if pcgen looks to be incorrect"
  (`docs/stc/stc-47-pcgen-import/decisions.md` §7.11, answer 1). D-41 of that file gives its reach: every row where
  the printed rule shows that PCGen departs from it; the row then cites the rule text beside the answer.
- **Its use on the buckler** is recorded in that package and committed: the Core Rulebook says "you can't bash someone
  with a buckler", PCGen prints a bash line, and the rows are ruled rows
  (`docs/stc/stc-47-pcgen-import/artifacts/batch_1/triage-run-1.md`, row "shield-as-a-weapon-line").
  `grep -c buckler_darkwood scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv` prints 91, each with the
  decision text `answer 1, decisions.md §7.11 (CRB Shield Bash: a buckler cannot bash; Codex prints no line)`.
- **A limit, stated:** the operator's words are general and do not name the buckler. The buckler rows rest on the
  operator's answer through D-41 of that package, a lead's ruling the operator did not overturn before the package
  closed.

So for E9.3: no code changes for the buckler. The `weapon.buckler_darkwood.*` rows of the second sample (expected
about 9; the command is in E9.3's criterion) become ruled rows with that same decision text, in that sample's desktop
list outside the repo. E9.3 writes them and runs the operator gate once. E9.3's criterion no longer asks for a buckler
attack line. With D-37 both questions of Q-13 are closed and tag `needs-todd` is off CODEX-489.

## D-39. E9.7 stays with the operator and is not in run 4; E7.6 does not wait on it (lead, 2026-12-28)

Lead's ruling.

- E9.7 (CODEX-487; Q-11: an item spell's save DC, the book's 11 against PCGen's 10) keeps tag `needs-todd`. It is a
  rule question, so it is the operator's, and the card is not dispatched in run 4.
- **E7.6 no longer waits on E9.7.** The card can move one save DC row; it changes no path a tab's compute takes, so
  E7.6's measure does not need it. E7.7 never waited on it. E8.1 still waits on it: closure needs every card.
- CODEX-480, CODEX-481 and CODEX-482 keep tag `needs-todd` (D-31) and are not in run 4.

## D-40. A card may claim a file outside its Owns, by a line in `claims.tsv` (lead, 2026-12-28)

Lead's ruling, so that cards stop less. In runs 1 to 3 cards stopped because their proven cause sat in a file they
did not own (Q-9, Q-10, Q-12, Q-14, E9.1's wiring lines, E9.5's converter gap), and each stop cost a lead step. The rule of D-32 ("a
cause outside Owns stops the card") is replaced by this one; the text is `workflow-instruction.md` §2.2, step 5a.

A card that proves its cause in a file outside its Owns may take that file when both hold:

1. no other card that is not `Done` lists the file in Owns in `epic-breakdown.md` §3 (a folder in an Owns line counts
   for every file below it);
2. it claims the file first: it appends one line `<file><tab><card id><tab><date>` to
   `docs/stc/stc-51-ui-testing-fixes/artifacts/claims.tsv` on `tranche-51` and pushes. A rejected push means: fetch,
   read the file again, and if another card now claims the same file, wait for that card or stop.

The receipt lists each claimed file. A file most tests read can never be claimed: the book loader, `Cargo.toml`,
`Cargo.lock`, `scripts/verify.sh`, a shared fixture. A file another open card owns still stops the card, and the lead
sets the order. `claims.tsv` is made with this entry and holds its header line only.

## D-41. The waits of the open cards, set again from the Owns lists (lead, 2026-12-28)

Lead's ruling, after D-33 to D-39. Two cards that are not `Done` never own one file without a wait between them. The
check is `artifacts/cycle_0/wait_check.py` (a walk of `card-plan.json`; its arguments are the `Done` card ids of
`progress.md` "DONE"; the landing-order files of D-20 are left out). On 2026-12-28 it printed
`17 open cards; 12 pairs share a file; 0 without a wait`, run from the repo root as
`python3 docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py $(awk '/^## DONE/{f=1;next} /^## /{f=0} f' docs/stc/stc-51-ui-testing-fixes/progress.md | tr ',' '\n' | awk '$1 ~ /^E[0-9]+\.[0-9]+$/{print $1}')`.

| Card | Waits for, among the cards that are not `Done` | Why |
|---|---|---|
| E1.3 | nothing | first in `map.rs`; D-33 |
| E1.4 | E1.3 | `map.rs`, `pcg_import_stock_parts.rs` |
| E9.10 | E1.4 | `map.rs`, `pcg_import_stock_parts.rs`, `pcg-import.md` |
| E9.1 | nothing | first in `character_hub.rs` (D-34) and in `damage_total.rs` |
| E9.4 | E9.1 | `damage_total.rs` |
| E9.3 | E9.1 | `character_hub.rs` (D-34); new wait |
| E9.14 | E9.3 | `feat_pillar_and_pool_aggregation.rs` (D-35); new card |
| E9.5 | E9.14 | `class_skill_sheet_rules.rs` (D-35); new wait |
| E9.6 | E1.3, E9.5 | `feat_skill_bonus_sheet_rules.rs` after E1.3 (D-33); the rows E9.5 leaves |
| E9.13 | nothing | D-36 |
| E2.3 | E9.1, E9.3 | `character_hub.rs` |
| E7.6 | E1.4, E2.3, E9.1, E9.3, E9.4, E9.5, E9.6, E9.10, E9.14 | it measures last; `character_hub.rs`, `main.rs`; E9.7 removed (D-39) |
| E7.7 | E7.6 | the limit is set on the last measure |
| E9.7 | nothing; tag `needs-todd` | not in run 4 (D-39) |
| E8.1 | every card above, E9.7 too | closure |

Run 4 dispatches these cards: E1.3, E1.4, E2.3, E7.6, E7.7, E9.1, E9.3, E9.4, E9.5, E9.6, E9.10, E9.13 and E9.14. Ready
at its start, because every wait is met: E1.3, E9.1 and E9.13. The longest chain is E9.1 -> E9.3 -> E9.14 -> E9.5 ->
E9.6 -> E7.6 -> E7.7.

## D-42. An item spell with no DC on the item keeps the book's DC: Codex rule CR-2 (operator, 2026-12-28)

The operator's ruling, on Q-11 (card E9.7, CODEX-487), as recorded on the card: **by the book.** Codex keeps the book's
save DC for a spell from an item that states no DC: 10 + the spell's level + the modifier of the lowest score that can
cast it. That is 11 on the measured spell of the second sample (Swashbuckler 10 / Gunslinger 1). PCGen's 10 is not
followed: PCGen reads each item spell at level 0.

- **Codex rule CR-2** is this rule. The name is the lead's; the ruling is the operator's.
- The gate holds these rows under the named rule, not as an open difference: a row of the sample's desktop list
  outside the repo with `why` = `codex-rule` and the decision text `CR-2, decisions.md D-42` (the form E0.1 built:
  a `codex-rule` row passes only when it names the rule and its ruling).
- No DC moves, so option (b) of Q-11 (four pinned DCs to 10) is not taken.
- E9.7 is in run 5. Its card is rewritten to this ruling (`epic-breakdown.md` §3). The tag `needs-todd` is off the card.

## D-43. Codex keeps Not Carried gear on import: Codex rule CR-3 (operator, 2026-12-28)

The operator's ruling on CODEX-480, as recorded on the card: **Codex keeps Not Carried gear.** The import keeps these
lines. The totals gate does not compare Not Carried gear lines with PCGen's export, under a named Codex rule.

- **Codex rule CR-3** is this rule. The name is the lead's; the ruling is the operator's.
- The importer does not change. The gate changes: it leaves the Not Carried gear lines out and prints how many it left
  out, so they stay visible. The card is E9.17 (D-50).

## D-44. Ioun stones: the operator's words, and the lead's reading (operator, 2026-12-28)

**The lead's reading below is superseded by D-61 (2026-12-29).** The operator's words stand. The reading "Codex shows
2" was wrong: the operator said on 2026-12-29 that the two stones are not identical. This entry is kept as the record.

The operator's words on CODEX-482, verbatim: *"ioun stones don't take up a slot, there is no limit."*

**The reading is the lead's, not the operator's words:** the count of the equipment set stands, so Codex shows 2 of the
second sample's ioun stone, as PCGen does. An ioun stone takes no body slot in Codex and has no limit on how many are
worn. The operator did not name the count 2; if the reading is wrong, the card that carries it (E9.19, D-50) is the
place to correct it.

## D-45. The 30 old list rows are deleted (operator, 2026-12-28)

The operator's ruling on CODEX-481, as recorded on the card: **delete the 30 old rows** from the old lists next to the
operator samples. Each live difference has its own card. The 30 is the card's count, filed by E0.3; E9.18 counts each
list again with `awk 'END{print NR}' <list>`, before and after.

- The lists are outside the repo, and they and the samples never enter it (D-13). The card is E9.18 (D-50); it changes
  no repo file but its receipt.
- The 30 is the count E0.3 filed on 2026-12-28 (8 in the root list, 22 in the desktop list; the card's text). The
  card counts each list's rows before and after with a command in its receipt.

## D-46. E1.3 owns `character_hub.rs` for its prepared lines; Add Language closes in the import map (lead, 2026-12-29)

Lead's ruling on the two questions E1.3 (CODEX-446) left after attempt 3 of run 4. Both are the lead's: the first is
write scope between cards, the second is which of the card's own two fixes to take.

- **`apps/desktop/src-tauri/src/character_hub.rs` joins E1.3's Owns**, for the prepared lines of its receipt
  (`artifacts/epic_1/E1.3_cycle_receipt.md`, "Prepared change for sub-cause (a)": `push_skill_total_rows` reads
  `misc_pick_skill_ranks` beside the bought ranks) and nothing else.
- **Who else owns that file.** Among the cards that are not `Done`, only E7.6
  (`python3 docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py <the Done card ids>` lists every pair of
  open cards that share a file). E7.6 already waited on E1.3 through E1.4; it now also names E1.3 in its waits. E2.3
  and E9.3 are `Done`. The order of the file is E7.4 -> E9.1 -> E9.3 -> E2.3 -> E1.3 -> E7.6.
- **The Add Language gate row: option (A).** The source is fixed in the import map (`map.rs`, E1.3's file): the import
  saves `Add Language` as a Misc `gm_awards` pick, and only when it adds a language the LANGUAGE line lacks. A language
  that is already there still makes no record, as the card's "Test first" says.
- **If (A) proves wrong.** If the card's receipt proves that (A) cannot close the row, it takes (B): a `codex-rule` row
  in that sample's desktop list. It then appends its own entry here with the reason and the rule's name (the next free
  CR number). Such a row would rest on this lead's ruling, not on an operator's; the entry must say so.
- After both changes the desktop operator gate runs once. E1.4, E9.6 and E9.16 wait on this card.

## D-47. E9.4: by the book; the four rows are ruled PCGen differences (lead, 2026-12-29)

Lead's ruling on Q-15 (E9.4, CODEX-491 with CODEX-492): the card's option (a). No new operator ruling is needed,
because one exists:

- **The operator's standing answer** (2026-12-10): "keep our numbers if pcgen looks to be incorrect"
  (`docs/stc/stc-47-pcgen-import/decisions.md` §7.11, answer 1).
- **The operator's ruling of the same kind in this package:** D-42 (an item spell's DC, by the book).

So Codex keeps 1d3+1 for the Small shifter claw (Ultimate Wilderness p.26), 1d3 for the thrown silver dagger (Core
Rulebook ch. 8, the Strength bonus; silver, p.155) and 1d6 for the oil flask (Core Rulebook p.157). No code changes.

- The four rows (`artifacts/E0/totals-receipt.md` §7, rows 107, 108, 109 and 113) are ruled PCGen differences on the
  gate's list: rows of the first sample's desktop list outside the repo with `why` = `ruled`, each naming §7.11 of that
  package, this entry, and the book rule with its page.
- **The oil flask's -1 has no proven PCGen cause.** The record and the book give 1d6; why PCGen prints 1d6-1 is not
  known (E9.4's receipt). The row says so in its text. Option (c), a PCGen run with its bonus log, is not taken: the
  book's figure does not depend on it.
- **A limit, stated:** the operator's words of 2026-12-10 are general and name none of these three weapons. This entry
  applies them; it is a lead's ruling.
- `src/rules_core/damage_total.rs` leaves E9.4's Owns. CODEX-491 and CODEX-492 are set `Done` with the card. The tag
  `needs-todd` is off CODEX-491.

## D-48. E9.14 gets the named lines of `skillsModel.test.ts`; E1.4 waits on it (lead, 2026-12-29)

Lead's ruling on Q-16 (E9.14, CODEX-499): the card's option (a). A write-scope question between cards.

- The lines of the test `verifiesEveryRosterClassIsAnsweredOrNamed` in
  `apps/desktop/src/characterHub/skillsModel.test.ts` are granted to E9.14: answered 59 and no Unknown class (the diff
  is in E9.14's receipt on branch `stc51/e9-14`). The rest of the file stays E1.4's.
- **E1.4 waits on E9.14**, because both touch that file. E1.4 has not started (no branch:
  `git ls-remote --heads origin stc51/e1-4` prints nothing).
- E9.14 then: rebase, apply the diff, `npm test -- src/characterHub/skillsModel.test.ts`, land, and run `class_facts::`
  and both committed-characters gates once on the landed head. The tag `needs-todd` is off the card.

## D-49. CODEX-498, CODEX-500 and CODEX-501 are placed (lead, 2026-12-29)

Lead's ruling. Each was read on 2026-12-29.

| YouTrack | Found by | What | Placed |
|---|---|---|---|
| CODEX-498 | E7.2 | opening a character reads six per-field records twice | card **E9.15**, this run, tier opus |
| CODEX-500 | E1.3 | the Misc sub-tab offers no skill to pick for a `+1 Skill Rank` GM award (the same for `Add Language`) | card **E9.16**, this run, tier opus |
| CODEX-501 | E1.3 | the name guard reports hits in earlier cards' receipts and in `progress.md` | docs-only: **E8.2's text**; no card |

- **CODEX-498** is a wait a user sees, inside item 11 (speed after a character is loaded). Its cause is a guess. One
  candidate is the development double mount (the app's root renders inside `React.StrictMode`:
  `grep -n StrictMode apps/desktop/src/main.tsx`), so the card first proves on which build the second read exists; if
  only on a development build, it closes with that proof and no code. It owns `CharacterSheet.tsx` and the refresh
  helper with its test. E7.6 measures after it.
- **CODEX-500** is a defect a user sees, inside item 9 (GM awards on the Misc sub-tab): a pick made on the screen saves
  with no target and adds nothing. It owns `src/rules_core/ability_budget.rs`, `apps/desktop/src-tauri/src/abilities.rs`,
  the Abilities tab and its test, and the lines of `CharacterSheet.tsx` that hand over the target. It waits on E1.3
  (the saved shape and the fold) and on E9.15 (`CharacterSheet.tsx`); E7.6 waits on it (`abilities.rs`).
- **CODEX-501** changes no code and no behaviour: guarded words in receipts and in `progress.md`
  (10 hits at 57e1dc8b3d2, attributed on the card; the command is
  `git diff $(git merge-base HEAD origin/develop)...HEAD | python3 scripts/name_term_guard.py --scan-stdin`). It is the
  receipts' name guard, so it goes into E8.2's criterion: 0 hits on the whole branch before the pull request. E8.2 owns
  the receipts for those lines only, and CODEX-501 is set `Done` with CODEX-470. It was not counted here again: more
  receipts have landed since, and E8.2 counts at its start.

## D-50. CODEX-480, CODEX-481 and CODEX-482 are cards E9.17, E9.18 and E9.19 (lead, 2026-12-29)

Lead's ruling: the cards that carry the operator's rulings D-43, D-45 and D-44.

| Card | YouTrack | Carries | Owns (short) | Waits for | Tier |
|---|---|---|---|---|---|
| E9.17 | CODEX-480 | D-43 (CR-3) | the root gate `pcg_import_parity.rs`, the committed lists of the harness, the root list outside the repo | E9.18 | opus |
| E9.18 | CODEX-481 | D-45 | the root list and the desktop list outside the repo, nothing else | nothing | opus |
| E9.19 | CODEX-482 | D-44 | `map.rs`, `fixtures_tests.rs`, `pcg_import_stock_parts.rs`, `pcg-import.md`, the root list outside the repo | E9.10, E9.17 | opus |

- **E9.18 edits files outside the repo only.** Its receipt holds the command that counts each list's rows, with the
  count before and after, and it keeps a copy of each list as it was. It deletes only rows CODEX-481 names; a row the
  gates report that the card does not name goes to the lead as a count.
- **E9.17** names CR-3 in no code or test name (D-12): the code says the rule in words.
- **E9.19** is last in the `map.rs` order (after E9.10). It first proves whether Codex applies any slot rule or limit
  to an ioun stone today.
- All three are opus: each reads operator files that have no version history, and E9.17 and E9.19 start from a cause
  that is stated, not proven.
- The full text of each card is in `epic-breakdown.md` §3.

## D-51. Closure in run 5: E8.1 and E8.2; E8.3 is the lead's (lead, 2026-12-29)

Lead's ruling.

- **E8.1 (CODEX-469) and E8.2 (CODEX-470) are in run 5.** E8.1 waits on every other card of the run: E1.3, E1.4, E7.6,
  E7.7, E9.4, E9.5, E9.6, E9.7, E9.10, E9.14, E9.15, E9.16, E9.17, E9.18 and E9.19. E8.2 waits on E8.1.
- **E8.3 (CODEX-471) is not in run 5.** The lead does it after E8.2: the board, the branch sweep, the pull request and
  the build watch.
- **E8.1's scan** (`workflow-instruction.md` §11) may return, beside the closure cards, only CODEX-501 (E8.2 closes it,
  D-49) and CODEX-473 (no card, D-31). Any other open card stops E8.1.
- CODEX-473 stays a retrospective item; E8.2 writes it into the retrospective. Its state on the board at closure is
  E8.3's, so the lead's.

## D-52. The waits of run 5, and one lock for the lists outside the repo (lead, 2026-12-29)

Lead's ruling, after D-42 to D-51. Two cards that are not `Done` never own one file without a wait between them. The
check is the one of D-41. On 2026-12-29 it printed `18 open cards; 31 pairs share a file; 0 without a wait`
(the 17 cards of the table and E8.3), run from the repo root as
`python3 docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py $(awk '/^## DONE/{f=1;next} /^## /{f=0} f' docs/stc/stc-51-ui-testing-fixes/progress.md | tr ',' '\n' | awk '$1 ~ /^E[0-9]+\.[0-9]+$/{print $1}')`.

| Card | Waits for, among the cards that are not `Done` | Why |
|---|---|---|
| E1.3 | nothing | first in `map.rs`; `character_hub.rs` before E7.6 (D-46) |
| E9.14 | nothing | E9.3 is `Done`; the named lines of `skillsModel.test.ts` (D-48) |
| E9.15 | nothing | first in `CharacterSheet.tsx` (D-49) |
| E9.18 | nothing | first in both lists outside the repo (D-50) |
| E1.4 | E1.3, E9.14 | `map.rs`, `pcg_import_stock_parts.rs`; `skillsModel.test.ts` (D-48); new wait |
| E9.10 | E1.4 | `map.rs`, `pcg_import_stock_parts.rs`, `pcg-import.md` |
| E9.5 | E9.14 | `class_skill_sheet_rules.rs` (D-35) |
| E9.6 | E1.3, E9.5 | `feat_skill_bonus_sheet_rules.rs` after E1.3 (D-33); the rows E9.5 leaves |
| E9.7 | E9.18 | the desktop list outside the repo; new wait |
| E9.4 | E9.7 | the desktop list outside the repo; new wait |
| E9.17 | E9.18 | the root list outside the repo |
| E9.19 | E9.10, E9.17 | `map.rs` and its tests; the root list outside the repo |
| E9.16 | E1.3, E9.15 | the pick's saved shape; `CharacterSheet.tsx` |
| E7.6 | E1.3, E1.4, E9.4, E9.5, E9.6, E9.10, E9.14, E9.15, E9.16, E9.19 | it measures last; `character_hub.rs`, `abilities.rs` |
| E7.7 | E7.6 | the limit is set on the last measure |
| E8.1 | every card above | closure (D-51) |
| E8.2 | E8.1 | closure |

- **E7.6 does not wait on E9.7, E9.17 or E9.18:** they change a list outside the repo or a test, and no path that a
  tab's compute takes (D-39 stands for E9.7). E8.1 waits on all three.
- **The lists outside the repo are now in the Owns of the cards whose work they are** (E9.4, E9.7, E9.17, E9.18,
  E9.19), written `outbox:parity/explained.tsv` and `outbox:parity/explained_desktop.tsv`, so the check above covers
  them. These are the two lists in the `parity` folder beside the operator samples.
- **One lock for every other edit of those lists.** Other cards (E1.3, E1.4, E9.5, E9.6, E9.10) delete only their own
  closed rows there, and may run beside a list card. Two agents writing one unversioned file can lose a row without an
  error, and a warning would not stop it. So every edit of a list outside the repo, by any card, runs as one command
  under `flock "$HOME/workspace/outbox/codex/samples/parity/.lists.lock" <the edit command>`: it reads the list inside
  the lock, writes it inside the lock, and first copies it to `<list>.pre-<key>` when that copy does not exist. The
  text is `workflow-instruction.md` §2.2, step 9a.
- **Run 5 dispatches** E1.3, E1.4, E7.6, E7.7, E9.4, E9.5, E9.6, E9.7, E9.10, E9.14, E9.15, E9.16, E9.17, E9.18, E9.19,
  E8.1 and E8.2 (the rows of the table). Ready at its start, because every wait is met: E1.3, E9.14, E9.15
  and E9.18. The longest chain is E1.3 -> E1.4 -> E9.10 -> E9.19 -> E7.6 -> E7.7 -> E8.1 -> E8.2.
- The plan now holds 51 cards:
  `python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`
  prints `found_cards` 19 and `all` 51, and the command of D-32 prints `19 27 3`.

## D-53. An awarded language the LANGUAGE line holds makes no pick: Codex rule CR-4 (card E1.3, on the lead's ruling D-46, 2026-12-29)

D-46 took option (A) for `Add Language`: the import saves a Misc `gm_awards` pick only for a language the `LANGUAGE`
line lacks. On the second sample (Swashbuckler 10 / Gunslinger 1) that saves no pick, because PCGen writes each awarded
language on the `LANGUAGE` line too: the award names Dwarven, Sylvan and Catfolk, and the `LANGUAGE` line holds all
three (`grep -n -E '^LANGUAGE|KEY:Add Language' "<the second sample>.pcg"` in the samples folder). So the sheet holds no
`Add Language` line, and the desktop gate's row `ability.addlanguagecatfolkdwarvensylvan` (PCGen held, Codex absent)
cannot close by (A). The card takes (B), as D-46 says.

- **Codex rule CR-4** is this rule: an awarded language that is already on the `LANGUAGE` line is held as a language
  only; it makes no `Add Language` record and no sheet line. The name is the card's (the next free CR number); the
  rule rests on the lead's ruling D-46, not on an operator ruling.
- The gate holds the row as a `codex-rule` row of the second sample's desktop list outside the repo, decision text
  `CR-4, decisions.md D-53: ...` (written under the lock of D-52, with the `.pre-e1-3` copy kept).
- A language the line lacks is still a pick with the language as its target (the import test
  `a_gm_award_language_the_language_line_lacks_is_added_once`).

## D-54. CODEX-502 is card E9.20: bonuses of one named type on a skill do not stack, over every source (lead, 2026-12-29)

Lead's ruling, at the planning step after run 5. CODEX-502 was found by E9.5: on the second sample (Swashbuckler 10 /
Gunslinger 1) two Competence bonuses on Diplomacy summed. E9.6 closed that row in the desktop crate
(`68fba44b11b`, `WornItemBonuses::skill_row_adds`), and its receipt says what the fix does not cover: a worn item's
typed bonus beside a feat's line or a trait's line of the same type still sums.

- **The card is the rule, not the row.** The book's stacking rule holds for every skill and for every named type that
  does not stack: only the highest counts. A penalty, an untyped bonus and the types the game mode lets stack sum
  (`grep -n 'pub fn bonus_always_counts' src/rules_core/equipment_effects.rs`,
  `grep -n 'pub fn stacking_types' src/rules_core/sheet_rule.rs`). The fold is one fold in the engine over every source
  of a skill bonus, not one fold per source with the results added.
- **No operator ruling is needed.** It is the book's rule, and PCGen follows it on the sample.
- **Owns:** the engine's skill bonus fold (`feat_skill_bonus_sheet_rules.rs`), the trait modifier's lines of
  `skill_allocation.rs`, the skill rows of `character_hub.rs`, and `character_custom.rs` (claimed by E9.6, which is
  `Done`). Tier opus. It waits for nothing; E9.21 and E7.6 wait on it.
- CODEX-502 goes from `Submitted` to `Open`. Its sample row is already closed; the card closes when the fold does.

## D-55. CODEX-503 is card E9.21: a Skill Bonus award is a bonus, and a -1 Skill Rank award is kept (lead, 2026-12-29)

Lead's ruling. CODEX-503 was found by E9.16: the rank fold reads a `+1 Skill Bonus` GM award as a skill rank, and drops
a `-1 Skill Rank` award that is a skill's only pick.

- **Cause, read in the converter:** PCGen writes `BONUS:SKILLRANK|%LIST|1` for the rank award and `BONUS:SKILL|%LIST|1`
  for the bonus award, and the converter gives both one record shape
  (`grep -n '"SKILLRANK" =>' -A3 crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`), so the engine cannot
  tell them apart. The card adds the difference to the record. A match on the award's name is not allowed.
- **The record tree is regenerated whole.** `data/sheet_rules/` and the converter folder were E9.14's alone (D-35).
  E9.14 is `Done`; E9.21 is their one writer in this run.
- **Waits for** E9.20 (`character_hub.rs`, `skill_allocation.rs`; the bonus goes through E9.20's fold) and E9.22
  (`ability_budget.rs`, `abilities.rs`). Tier opus, size large. E7.6 waits on it.
- CODEX-503 goes from `Submitted` to `Open`.

## D-56. CODEX-504 and the printed saved id (CODEX-505) are one card, E9.22 (lead, 2026-12-29)

Lead's ruling. Two findings, one cause: nothing serves the display words of a held pick that names a target.

- **CODEX-504** (found by E9.16): the Misc sub-tab's Selected row reads `+1 Skill Rank (skill:bluff)`.
- **CODEX-505** (seen on E9.5's printed page, not filed by the run; filed by the lead on 2026-12-29): the printed
  sheet lists such an award as its saved id, `gm_awards:<record>|skill:diplomacy`. On the second sample's printed page
  `pdftotext -layout <the printed PDF> - | awk '/gm_awards:/' | wc -l` prints 3, of the 3 skill awards that sample
  holds. The print looks the held id up in the option list, and an id with a target is no option's id.
- **One fix serves both:** the backend serves each held pick's label with its target's printed name, and the screen
  model and the print block read it. So one card: E9.22 is CODEX-504, and CODEX-505 is set `Done` with it.
- **The print shows the award's name and its target's name:** `+1 Skill Rank (Diplomacy)`.
- Tier opus (engine, backend, print and screen in one change). It waits for nothing; E9.21 and E7.6 wait on it.
- CODEX-504 goes from `Submitted` to `Open`; CODEX-505 is filed `Open`.

## D-57. The Skills panel's ranks without the award's rank are a defect: CODEX-506, card E9.23 (lead, 2026-12-29)

Lead's ruling, after reading E9.6's receipt ("Does not cover") and the code. The question was: card, or ruled as it is.

- **The panel and the engine disagree, so it is a card.** On the second sample the panel reads Bluff `+16` and `(6)`.
  The engine row `skill.total.bluff` says 7 ranks, the printed table reads the row `skill.ranks.bluff`, and PCGen's
  export says `RANK=7.0` (E9.6's receipt). The panel prints the bought ranks
  (`grep -n 'props.allocation\[skill.name\]' apps/desktop/src/characterHub/CharacterSheet.tsx`), and the total beside
  it counts one more.
- **The fix:** the panel reads the engine's rank row, like the print. The dialog that spends skill points keeps
  showing bought ranks.
- Filed as CODEX-506 on 2026-12-29, `Open`. Card E9.23, tier sonnet: one reader and one line of the panel, and the row
  is already there. It waits for nothing; E7.6 and E8.1 wait on it.

## D-58. E9.10 is not in run 6; its checker's note stays with its next attempt (lead, 2026-12-29)

Lead's ruling.

- **E9.10 (CODEX-494) waits for the operator's answer to Q-17** (the coin shot's damage; tag `needs-todd`;
  `progress.md` "Open blockers"). It is not dispatched in run 6, and the cards that wait on it wait too.
- **The checker's note of attempt 3 is not a card.** The import test's line follows a sample's line figure for
  figure, with the name changed. The next attempt of E9.10 writes that line with made-up figures; the file
  (`pcg_import_stock_parts.rs`) is E9.10's.
- **CODEX-493** (merged into E9.10) was left `In Progress` with no live agent. It is set back to `Open`
  (`workflow-instruction.md` §2.4) and is set `Done` with CODEX-494.

## D-59. The waits of run 6; E9.19 is not in it (lead, 2026-12-29)

Lead's ruling, after D-54 to D-58. The check is the one of D-41. On 2026-12-29 it printed
`11 open cards; 15 pairs share a file; 0 without a wait`, run from the repo root as
`python3 docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py $(awk '/^## DONE/{f=1;next} /^## /{f=0} f' docs/stc/stc-51-ui-testing-fixes/progress.md | tr ',' '\n' | awk '$1 ~ /^E[0-9]+\.[0-9]+$/{print $1}')`.
This table replaces the table of D-52.

| Card | In run 6 | Waits for, among the cards that are not `Done` | Why |
|---|---|---|---|
| E9.20 | yes | nothing | first in `character_hub.rs`, `skill_allocation.rs` and the fold (D-54) |
| E9.22 | yes | nothing | first in `ability_budget.rs`, `abilities.rs`, `character_ledger.rs` (D-56) |
| E9.23 | yes | nothing | `CharacterSheet.tsx`, `skillsModel.ts` and its test; no other open card owns them (D-57) |
| E9.21 | yes | E9.20, E9.22 | `character_hub.rs`, `skill_allocation.rs`; `ability_budget.rs`, `abilities.rs` (D-55) |
| E9.10 | no | the operator's answer to Q-17 | tag `needs-todd` (D-58) |
| E9.19 | no | E9.10 | `map.rs`, `fixtures_tests.rs`, `pcg_import_stock_parts.rs`, `pcg-import.md` |
| E7.6 | no | E9.10, E9.19, E9.20, E9.21, E9.22, E9.23 | it measures last; `character_hub.rs`, `abilities.rs`, `character_ledger.rs` |
| E7.7 | no | E7.6 | the limit is set on the last measure |
| E8.1 | no | every card above | closure (D-51) |
| E8.2 | no | E8.1 | closure |

- **E9.19 (CODEX-482) is not in run 6.** The check asked for was: does it share a file with E9.10. It shares four files
  inside the repo (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};f=lambda k:{o.split(' (')[0] for o in c[k]['owned_files']};print(sorted(f('E9.10')&f('E9.19')))"`
  prints `map.rs`, `fixtures_tests.rs`, `pcg_import_stock_parts.rs` and `pcg-import.md` with their paths). The shared
  files are not a list outside the repo, so the lock of D-52 does not cover them and the wait stays. E9.10's next
  attempt writes at least `pcg_import_stock_parts.rs` (D-58). E9.17, its other wait, is `Done`.
- **E7.6 and E8.1 wait on the four new cards too.** E7.6: `character_hub.rs` (E9.20, E9.21), `abilities.rs` (E9.21,
  E9.22), `character_ledger.rs` (E9.22), and E9.23 changes what the Skills panel reads, which E7.6 measures. E8.1 waits
  on every card. E7.7 and E8.2 keep their waits.
- **Run 6 dispatches** E9.20, E9.21, E9.22 and E9.23. Ready at its start: E9.20, E9.22 and E9.23 (three lanes,
  `workflow-instruction.md` §2.1). The longest chain of the run is E9.20 -> E9.21.
- **After run 6** the package still needs the operator's answer to Q-17, then E9.10 -> E9.19 -> E7.6 -> E7.7 -> E8.1 ->
  E8.2, and E8.3 by the lead (D-51).
- The plan now holds 55 cards:
  `python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`
  prints `found_cards` 23 and `all` 55.
- **E8.1's scan** (D-51) is unchanged: beside the closure cards it may return only CODEX-501 and CODEX-473.

## D-60. The coin shot keeps the thrown weapon's Strength; row 110 is a ruled PCGen difference (operator, 2026-12-29)

The operator's answer to Q-17, as the comment of 2026-12-29 on CODEX-494 records it (the comment gives the answer in
the third person and does not mark it as a word-for-word quotation): *"the silver coins come from the Coin Shot spell.
The +3 is the spell's formula (+1 per 2 caster levels, maximum +10; made at caster level 7). The operator added them
as a custom item to remember them; normally they do not persist."*

**The reading is the lead's, not the operator's words:** the +3 the file writes holds no Strength. So option (a) of
Q-17 stands.

- Codex keeps 1d6+4 for the first sample's coin shot: the die and the +3 the file writes, plus Strength +1 on a thrown
  weapon (Core Rulebook ch. 8, the Strength bonus). PCGen prints 1d6+3.
- Row 110 of `artifacts/E0/totals-receipt.md` §7 (`weapon.coin_shot_silver.damage`) is a ruled PCGen difference of the
  same cause as the thrown dagger's row in D-47. The `ruled` row that E9.10 wrote in the first sample's desktop list
  outside the repo stays; its text cites this entry beside D-47.
- No code changes for this row: `src/rules_core/damage_total.rs` stays as E9.10's attempt 2 left it (82f2dfcd809).
- Q-17 is closed (`progress.md` "Open blockers"). The tag `needs-todd` is off CODEX-494. E9.10's next attempt is ruled
  in D-63.

## D-61. The second sample holds two different ioun stones, one piece each; this replaces the reading of D-44 (operator, 2026-12-29)

The operator's words on CODEX-482, verbatim: *"i believe one of the stones had a custom name because it didn't exist
in pcgen. there should be two but they are not identical."*

**This replaces the lead's reading in D-44 ("the count of the equipment set stands, so Codex shows 2").** That reading
was wrong. D-44 is marked superseded and kept. The operator's words of 2026-12-28 stand: *"ioun stones don't take up a
slot, there is no limit."*

**The reading below is the lead's, checked against the file:**

- The second sample (Swashbuckler 10 / Gunslinger 1) holds two different ioun stones, each a gear line of one piece;
  one of them is a renamed custom copy. Its equipment set lists both, with a count of 2 on the first and 1 on the
  second (`grep -n -i 'ioun' "<the second sample>.pcg"` in the samples folder prints 4 lines: two `EQUIPNAME` lines
  with `QUANTITY:1.0`, and two `EQUIPSET` lines with `QUANTITY:2.0` and `QUANTITY:1.0`).
- The count of 2 on the one stone is a slip in the file. **Codex keeps 1 piece of each stone**, two stones in all.
  That is what the import does today: it takes the smaller of the entry's count and the pieces the line has left
  (`grep -n 'min(left' crates/codex-ingest/src/pcg_import/map.rs`).
- The row "PCGen 2 / Codex 1" (`@equipped`, CODEX-482) is a **ruled PCGen difference**. Its old `oracle-departs` row
  in the root list outside the repo becomes a `ruled` row that cites this entry as `decisions.md` §D-61: the root gate
  asks a ruled row's text for a section mark (`grep -n 'a ruled row names the section'
  crates/codex-ingest/tests/pcg_import_parity.rs`).
- **E9.19's criterion changes** (`epic-breakdown.md` §3): both stones import as their own gear lines, one piece each,
  both worn, with no body slot taken and no count limit; the ruled row cites this entry. If that already holds, the
  card proves it with a test and the gate and changes no engine code. Its title changes with it; the summary of
  CODEX-482 on YouTrack stays the finding as filed.
- **Not proven by this entry:** that both stones show as worn after the import, and that no slot rule or limit applies
  to an ioun stone in Codex. Both are the card's to prove.

## D-62. CODEX-507 is card E9.24: a Starfinder skill rank award on a chosen skill is a rank (lead, 2026-12-29)

Lead's ruling. CODEX-507 was found by E9.21: that card gave PCGen's `BONUS:SKILLRANK` on a chosen skill its own record
target for Pathfinder only, and left Starfinder on the old target behind a `shortcut:` comment (`grep -n 'shortcut:
Starfinder' crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`). So a Starfinder record of that shape adds
its value to the skill's total as a bonus: the ranks, a trained-only skill's gate and the trained class-skill +3 do
not move.

- **It needs no operator ruling.** A rank is a rank by the Starfinder rules, and Pathfinder already reads it so. It is
  a card of run 7.
- **Card E9.24**, tier opus, size medium. Owns: the `SKILLRANK` branch of the converter
  (`crates/codex-ingest/src/pcgen_import/sheet_rule/`), the tree `data/starfinder-1e/sheet_rules/` (regenerated whole
  by the converter, never edited by hand), `src/rules_core/pilot_compute/sf_skills.rs` and the `held_rows` function of
  `src/rules_core/pilot_compute/sf_defense.rs`. The full card is in `epic-breakdown.md` §3.
- **It waits for nothing:** no other open card owns one of those files (the check of D-66). E7.6 and E8.1 wait on it.
- **Two things the card proves first,** because CODEX-507 says they are not known: whether Codex holds a max-rank
  limit for a Starfinder character, and whether any committed Starfinder character holds one of these records.
  CODEX-507 names two records; the card counts them.
- The Pathfinder tree `data/sheet_rules/` must not change in this card.
- CODEX-507 goes from `Submitted` to `Open`. The plan now holds 56 cards: `python3 -c "import
  json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`
  prints `found_cards` 24 and `all` 56.

## D-63. E9.10's next attempt: the ruled row's text and the test line (lead, 2026-12-29)

Lead's ruling, after D-60. E9.10 (CODEX-494, with CODEX-493) is in run 7. Three things are left, and none is engine or
import code:

- **The ruled row's text** in the first sample's desktop list outside the repo cites D-60 beside D-47. It is one edit
  under the lock of D-52. That list is in E9.10's Owns for this row's text only.
- **The checker's nit of attempt 3 (D-58) is fixed in this attempt.** The line of the test
  `a_coin_shot_line_maps_to_its_own_record` follows a sample's line figure for figure, with only the name changed. The
  card writes it again with made-up figures; no test line may copy a sample's line figure for figure. The test stays
  green, and a mutant that drops the `_DAMAGE` branch still turns it red.
- **The card's criterion** now says 1d6+4 and the ruled row, in place of "PCGen's damage (1d6+3)".
- **Runs** (AGENTS.md rule 10): the picker's tests for the test file, and the desktop gate once after the row's text
  changes, because that gate reads the list. The root gate is not run again by this card: no file it compiles or reads
  changes, and E9.19 runs it after.
- CODEX-493 is set `Done` with CODEX-494.

## D-64. A card that regenerates data most tests read may run the full set once, with the reason named (lead, 2026-12-29)

Lead's ruling. It changes one step of the dispatch prefix (`workflow-instruction.md` §2.2, step 7).

- When the picker (`python3 scripts/affected_tests.py`) answers FULL (exit 3) **because the card regenerates data that
  most tests read** (a converted record tree its Owns names as "regenerated whole"), the card may run the full set
  **once**, through the door, on its final code state: `RUN_TESTS_WIDE_REASON='<the file the picker names>:
  regenerated by <card id>' scripts/run_tests.sh -- <the full-set command the picker prints>`. The receipt holds the
  reason, the file the picker named, and where the run ran.
- **Every other case stays as it was:** a FULL for any other file, and an exit 77 of the door, go to the lead; the
  card does not set `RUN_TESTS_WIDE_REASON` for them.
- Why: E9.14 met this and stopped for the lead, and the answer was always the same. AGENTS.md rule 10 already says
  that a file most tests read gets the full set once for that batch, with the file named in the receipt.
- In run 7 this can meet E9.24. The picker does not answer FULL for its files today (`python3
  scripts/affected_tests.py data/starfinder-1e/sheet_rules/core/ability/1_skill_rank.json
  crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs src/rules_core/pilot_compute/sf_skills.rs
  src/rules_core/pilot_compute/sf_defense.rs; echo $?` printed exit 0 on 2026-12-29), so this is the rule for the case
  that it does.

## D-65. Closure in run 7: E8.1 waits on every other card, E8.2 on E8.1; E8.3 is the lead's; E8.1's row list (lead, 2026-12-29)

Lead's ruling. It carries D-51 to run 7.

- **E8.1 (CODEX-469) waits on every other card of run 7:** E9.10, E9.19, E9.24, E7.6 and E7.7. **E8.2 (CODEX-470)
  waits on E8.1.**
- **E8.3 (CODEX-471) is not in run 7.** The lead does it after E8.2 (D-51).
- **E8.1's scan** (`workflow-instruction.md` §11) is unchanged: beside the closure cards it may return only CODEX-501
  (E8.2 closes it, D-49) and CODEX-473 (no card, D-31).
- **E8.1's row list.** It holds every screen and print row that an earlier receipt handed to E8.1. The receipts are
  the files `grep -rl 'E8\.1' docs/stc/stc-51-ui-testing-fixes/artifacts --include='*_cycle_receipt.md' | sort` lists
  (34 files on 2026-12-29, with `| awk 'END{print NR}'`). By the lead's read of each at the line `grep -n 'E8\.1'`
  gives, 6 of the 34 name E8.1 only as the card that waits or that runs the set, and hand it no row: the receipts of
  E0.4, E5.1, E5.4, E9.4, E9.7 and E9.9. The other 28 are in the list. Each row of the list is in `spec.json` and
  green in the one run, or E8.1's receipt names it with the reason it is not a `spec.json` row. No row is dropped
  without a line in the receipt.
  "Offered" means the receipt says "may": E8.1 decides and says why.

- **1.** E2.1: the row `sheet-weapons-rifle-attacks-and-range-bands` reads the new words (the Attack cell holds the
  full attack; a band is a distance and a value).
- **2.** E2.2: Weapons tab, Exotic Weapon Proficiency (Estoc) with an estoc in hand: Wield `One Handed`, damage
  Strength x1.
- **3.** E2.3, four rows: the create form's forced weapon pick and its refusal words; the sheet's Add Feat weapon
  step, with Slashing Grace listing Estoc only after Exotic Weapon Proficiency (Estoc); the level-up weapon step; the
  Weapons tab's damage words `Slashing Grace: Dexterity`.
- **4.** E3.1: `pack-load-character-opens-pack-character` becomes select the row then Load; a Delete row for a
  rule-pack character.
- **5.** E3.2: Clone, Export and Import for a rule-pack character on the built app.
- **6.** E4.1: `sheet-languages-stored-aldric` repaired; each sample's whole language list wrapped in the Skills panel
  and in the Biography tab; an edit in one place read in the other without reopening.
- **7.** E6.1 (offered, not required): a book chip's title.
- **8.** E6.2: the row `import-fighter-fixture-gear-gauntlet`, written out in that receipt.
- **9.** E6.3 (offered): a printed rules 1.2 pack with marks; this card decides and says why.
- **10.** E7.2: the waits of `sheet-gear-enter-on-worn-item` at the values CODEX-150 names.
- **11.** E7.4: a click on a tab while a long command runs lands.
- **12.** E9.1 (D-34): the committed samurai's keen katana reads 1d8+10 on the Weapons tab and on the printed page; an
  estoc in both hands with Exotic Weapon Proficiency sits in the Gear screen's both-hands slot.
- **13.** E9.2: a check, not a new row: no row counts one reload per item on a first Gear visit.
- **14.** E9.3: a Weapons-tab row for a weapon and a light shield in hand (`(two-weapon ` in the Attack cell), and one
  for a light crossbow beside a light shield.
- **15.** E9.5 and E9.14: an Advanced Class Guide class's class-skill total on the Skills panel.
- **16.** E9.6, E9.20 and E9.23: on the second sample the Skills panel and the printed skills table read Bluff +16
  with the rank figure 7, and Perform (Oratory) +10.
- **17.** E9.10 (D-60): the first sample's Weapons tab holds a line named for the coin shot with damage 1d6+4.
- **18.** E9.13: the spell picker's detail shows the book's title.
- **19.** E9.16: Misc sub-tab, `+1 Skill Rank`: Add is disabled until a skill is chosen, then the skill's rank and
  total read 1 higher on the Skills panel and on the printed table; `Add Language`: the chosen language shows in the
  Biography tab and in the Skills panel.
- **20.** E9.21: a `+1 Skill Bonus` pick leaves the rank figure and raises the total by 1; a `-1 Skill Rank` pick
  lowers the rank figure by 1.
- **21.** E9.22: the second sample's Misc Selected list and the printed list name each award's skill, never a saved
  id; `sheet-abilities-repeatable-pick-taken-twice-reads-x2` stays green.
- **22.** E1.2: the first sample's Abilities tab favored class, both samples' Traits sub-tab, the charged item's
  property line and the import log's lists.
- **23.** E1.3: the Misc sub-tab's GM awards on the second sample.
- **24.** E1.4 (offered): after a sample's import the Skills panel reads `fully allocated`.
- **25.** E7.1 names the Biography rows of `tab-timing.json`: that file is E7.7's, not this card's.
- **26.** The rows the receipts of run 7 name for this card (E9.19: both ioun stones worn on the Gear screen; E9.24
  and E7.6, if they name one).

## D-66. The waits of run 7 (lead, 2026-12-29)

Lead's ruling, after D-60 to D-65. The check is the one of D-41. On 2026-12-29 it printed `8 open cards; 7 pairs share
a file; 0 without a wait`, run from the repo root as `python3
docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py $(awk '/^## DONE/{f=1;next} /^## /{f=0} f'
docs/stc/stc-51-ui-testing-fixes/progress.md | tr ',' '\n' | awk '$1 ~ /^E[0-9]+\.[0-9]+$/{print $1}')`. This table
replaces the table of D-59.

| Card | In run 7 | Waits for, among the cards that are not `Done` | Why |
|---|---|---|---|
| E9.10 | yes | nothing | Q-17 is answered (D-60); first in `map.rs`, `fixtures_tests.rs`, `pcg_import_stock_parts.rs`, `pcg-import.md` |
| E9.24 | yes | nothing | the converter's `SKILLRANK` branch, the Starfinder record tree, `sf_skills.rs`, `sf_defense.rs`; no other open card owns them (D-62) |
| E9.19 | yes | E9.10 | the four files it shares with E9.10 (D-59) |
| E7.6 | yes | E9.10, E9.19, E9.24 | it measures last; E9.24 regenerates records a compute reads |
| E7.7 | yes | E7.6 | the limit is set on the last measure |
| E8.1 | yes | every card above | closure (D-65) |
| E8.2 | yes | E8.1 | closure |
| E8.3 | no | E8.2 | the lead does it (D-65) |

- **Run 7 dispatches** E9.10, E9.19, E9.24, E7.6, E7.7, E8.1 and E8.2. Ready at its start: E9.10 and E9.24 (two lanes
  of the three, `workflow-instruction.md` §2.1). The longest chain is E9.10 -> E9.19 -> E7.6 -> E7.7 -> E8.1 -> E8.2.
- **E9.10 and E9.24 share no file,** so they run side by side. E9.10 edits the desktop list outside the repo and E9.19
  the root list, each under the lock of D-52.
- **E7.6 waits on E9.24** by the rule of D-39 and D-52: it waits for every card that changes what a tab's compute
  reads.
- **No question is open for the operator.** The query `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns
  nothing (read 2026-12-29).
- **After run 7:** E8.3, by the lead.

## D-67. CODEX-508 is card E7.8: the first click of every tab is under the limit (lead, 2026-12-29)

Lead's ruling, after run 7 (wf_0c5b585d-d43). E7.7 landed the guard and stayed partial: on its three limited rows the
worst of 3 clicks is over 1000 ms on Class Features, Spells and Traits, and on the heavy row on Background and Misc too
(`grep -a TAB-LIMIT $HOME/smoke-e7-7.log`, a log on this host: for example Class Features 9357 ms and Spells 6146 ms on
the heavy row; denominator 3 rows, 3 clicks of each tab). E7.7 filed the cause as CODEX-508.

- **CODEX-508 is a card of run 8: E7.8, tier opus, State `Open`.** It is in epic E7, because it is speed work of
  intake item 11.
- **It owns the code its finding names:** `list_ability_options` (`apps/desktop/src-tauri/src/abilities.rs`),
  `list_progression_ledger` (`apps/desktop/src-tauri/src/character_hub.rs`,
  `apps/desktop/src-tauri/src/character_ledger.rs`), the kept answers
  (`apps/desktop/src-tauri/src/sheet_compute_cache.rs`), the Traits screen work, and the screen files of the tabs
  E7.7's receipt names (Spells, Background, Misc, Class Features). The full list is the card's Owns line in
  `epic-breakdown.md` §3.
- **Criterion.** On the three limited rows, every tab is under the limit on its worst click, the first click
  included. The limit is the spec's:
  `python3 -c "import json;print(json.load(open('apps/desktop/scripts/ui-smoke/tab-timing.json'))['limit'])"` prints
  `{'ms': 1000, 'clicks': 3}`. No tab that only shows data starts a new engine compute.
- **Order of work.** The card measures first: which command, how many ms, on which click. Then it fixes the cause it
  proved, test first. Then it measures again with the same commands.
- **One card, not two.** No other open card owns one of its files, so one writer holds each file (the check of D-41,
  run for D-70). A split by file would put two cards on one measure and gain nothing.
- **The guard is not changed.** `tab-timing.json` and the guard's code stay E7.7's. The guard does not judge the open
  or the first Gear visit (`firstExempt`: the one-time move, E9.2). E7.8 writes the first Gear visit's time on its
  page and changes nothing for it. Whether that visit is under this ruling is the lead's to say (`progress.md`,
  cycle log of this step).
- **Why E7.6 did not close it.** E7.6 keeps each answer per saved state, so a second ask is served. The first ask of
  each sub-tab still computes, and the worst click is the first (`artifacts/E7/tab-switch-guard.md`).

## D-68. The desktop gate's 25 lines that no card owned are card E9.25 (lead, 2026-12-29)

Lead's ruling. E9.10's last run of the desktop operator gate exits 101 on lines that are not E9.10's. Its count:
25 (`awk '/does not hold|no longer measured/{n++} END{print n}' <log>`, in E9.10's receipt, "Attempt 4"; the log was
in that card's scratch folder, so E9.25 counts again). Nothing was run for this ruling. The package rule stands: every
difference on an operator sample is open work until it is fixed or ruled.

Each group is a found card on the board, filed by the lead on 2026-12-29 as "Found in E9.10". The three are one card
of run 8, **E9.25** (CODEX-509, which also closes CODEX-510 and CODEX-511), tier opus. One card, because all three
are lines of one gate run and rows of one list outside the repo: one writer holds the list, and the desktop crate is
built once.

| Group | YouTrack | Lines in E9.10's run | What E9.25 does |
|---|---|---|---|
| `spell.knownspells.*.times`, first sample | CODEX-510 | 18 | `ruled` rows, under the ruling below |
| `ability.*`, second sample | CODEX-509 | 4 | measures first; then fixes, or rules under an operator ruling that exists, or asks |
| old rows marked `fixable`, second sample | CODEX-511 | 3 | deletes them, under the lock of D-52 |

- **The known spells' times rows are ruled PCGen differences.** No new operator ruling is needed, because one exists:
  the operator's answer 1 of 2026-12-10, "keep our numbers if pcgen looks to be incorrect"
  (`docs/stc/stc-47-pcgen-import/decisions.md` §7.11). The committed list already holds this shape as ruled rows under
  that answer: `awk -F'\t' '$2 ~ /knownspells.*\.times$/' scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv | wc -l`
  prints 34. The reason those rows give: a spell that is only known has no number of uses of its own, and PCGen prints
  TIMES 1 for it. E9.8 proved the same for the first sample (its receipt, kind 2) and left the rows for the lead. Each
  row of E9.25 names §7.11 answer 1, this entry, and the book rule with its page. **A limit, stated:** the operator's
  words are general and name no spell row; this entry applies them, as D-47 did. It is a lead's ruling.
- **The four ability rows have no proven cause.** E9.10 named them: `gritpanacheluck`, `noracialsubtype`,
  `precisestrikelight`, `precisestrikeonehanded`. E9.8 wrote that the sheet has one Precise Strike row where PCGen
  prints a line for each weapon kind, and no line named for the grit, panache and luck line; that is a reading, not a
  proof. So the card measures first, and takes for each row the first that is true: the sheet states the rule under
  another name (the gate reads it); the book gives something the sheet lacks (a fix); PCGen departs from the printed
  rule (a ruled row under §7.11 answer 1 and D-47, with the book rule and its page); none of these (a question for
  the operator, by prefix step 18). No row is ruled without a printed rule that PCGen departs from.
- **The three old rows are deleted.** The operator ruled on old list rows on 2026-12-28: delete them (D-45). The
  rows are marked `fixable`: `awk -F'\t' '$5=="fixable"' "$HOME/workspace/outbox/codex/samples/parity/explained_desktop.tsv" | wc -l`
  prints 3 (read 2026-12-29). The card first shows that each covers no difference now.
- **No operator question is open from this ruling.** One may come from the ability rows after the measure.

## D-69. A card never rebases a pushed branch and never pushes with a force flag (lead, 2026-12-29)

Lead's ruling. In run 7 a card pushed its branch with `--force-with-lease` after a rebase (the E9.24 checker's line in
`progress.md`; the card logged it as a retro incident). The prefix already said "Never force-push", and it also told
every card to rebase: the two do not fit once a branch is pushed, and a card pushes its branch before its turn ends.

- **New line 20 of the dispatch prefix** (`workflow-instruction.md` §2.2): a card never rebases a branch it has
  pushed and never pushes with a force flag (`--force`, `--force-with-lease`, `-f`, a `+` refspec). To take in
  `tranche-51` it merges `origin/tranche-51` into its branch.
- **The cause is removed, not only warned about.** Prefix step 5a and §5 (landing) no longer say "rebase": both now
  say `git merge origin/tranche-51`. A landing is `git fetch origin && git merge origin/tranche-51 && git push origin
  HEAD:tranche-51`, which is a fast-forward of `tranche-51` and needs no force.
- The history of `tranche-51` gets merge commits from here on. That is accepted: the pull request into `develop`
  reads the content.

## D-70. The waits of run 8; closure in run 8 (lead, 2026-12-29)

Lead's ruling, after D-67 to D-69. It carries D-65 to run 8, and this table replaces the table of D-66. The check is
the one of D-41. On 2026-12-29 it printed `6 open cards; 4 pairs share a file; 0 without a wait`, run from the repo
root as `python3
docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py $(awk '/^## DONE/{f=1;next} /^## /{f=0} f'
docs/stc/stc-51-ui-testing-fixes/progress.md | tr ',' '\n' | awk '$1 ~ /^E[0-9]+\.[0-9]+$/{print $1}')`.

| Card | In run 8 | Waits for, among the cards that are not `Done` | Why |
|---|---|---|---|
| E7.8 | yes | nothing | CODEX-508 (D-67); no other open card owns one of its files |
| E9.25 | yes | nothing | the desktop gate's lines (D-68); `pcg_import_parity_desktop.rs` and the desktop list outside the repo |
| E7.7 | yes | E7.8, E9.25 | it measures last and pins the limit |
| E8.1 | yes | E7.8, E9.25, E7.7 | closure: every other card of the run |
| E8.2 | yes | E8.1 | closure |
| E8.3 | no | E8.2 | the lead does it (D-51, D-65) |

- **Run 8 dispatches** E7.8, E9.25, E7.7, E8.1 and E8.2. Ready at its start: E7.8 and E9.25 (two lanes of the three,
  `workflow-instruction.md` §2.1). The longest chain is E7.8 -> E7.7 -> E8.1 -> E8.2.
- **E7.8 and E9.25 share no file,** so they run side by side. If E9.25 proves a cause in a file E7.8 owns, it stops
  and the lead sets the order (prefix step 5).
- **E7.7 runs again, and only measures and pins the limit.** It runs the three limited rows once on the code that
  holds E7.8 and E9.25, and writes the numbers. It waits on E9.25 by the rule of D-39 and D-52: the measure waits for
  every card that may change what a tab's compute reads, and a fix of an ability row may. If a tab is still over the
  limit, E7.7 fixes nothing: it stays partial and tells the lead.
- **E8.1's scan** (`workflow-instruction.md` §11) is unchanged. Its row list is the list of D-65, plus the rows the
  receipts of E7.8 and E9.25 hand to it.
- **No question is open for the operator.** The query `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns
  nothing (read by REST on 2026-12-29).
- **After run 8:** E8.3, by the lead.
- The plan now holds 58 cards:
  `python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`
  prints `found_cards` 26 and `all` 58, and the command of D-32 prints `25 36 3`.

## D-71. A PCGen line whose record states no rule is not an ability: the gate reads "No Racial Subtype" as none (lead, 2026-12-30)

Lead's ruling on Q-18 (E9.25, CODEX-509), option (A), after run 8 (wf_b0df64ea-d80). The lead has told the operator,
who may overturn it.

- **The row.** `ability.noracialsubtype`, the second sample (Swashbuckler 10 / Gunslinger 1). PCGen prints the line
  "No Racial Subtype". Its record is line 2152 of `arg_abilities_race.lst` in the Advanced Race Guide data under
  `$PCGEN_CORPUS_ROOT` (`KEY:Racial Subtype ~ None`), and its whole text is "You have chosen no racial subtype."
  (E9.25's receipt, group (2)). The sheet holds the human racial subtype pool with 0 spent, and no line by that name.
- **The ruling.** A PCGen line whose record states no rule of the book is not an ability. The gate reads it as no
  ability, as it already does for a class's bonus-feat bookkeeping line
  (`grep -n bookkeeping apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`). Nothing is added to the sheet, and
  no row is added to the list outside the repo.
- **A test pins it.** Inline, in `pcg_import_parity_desktop.rs`, beside the test for the race's name and the
  bonus-feat bookkeeping. Red first: today the export side holds the field.
- **How narrow.** The rule is applied to this one record. Another line of this kind gets its own proof in a receipt:
  the record's file and line, and its whole text. The gate reads PCGen's export, and the export does not hold a
  record's text, so the gate cannot guess "no text, no ability" by itself.
- **Why not (B) or (C).** (B) A `codex-rule` row says Codex follows a rule of its own; here no rule is on either
  side. (C) The sheet prints rules. This line is PCGen's note that a pool is empty, and the sheet already shows that
  pool.
- Q-18 is closed.

## D-72. Q-19, the grit, panache and luck pool: the lead rules by the book; the printed text is not found, so the row stays open for the operator (lead, 2026-12-30)

Lead's ruling on Q-19 (E9.25, CODEX-509), and the search it ordered first.

**Superseded in part by D-76 (operator, 2026-12-30).** The operator confirmed the ruling: one combined pool. The
condition below (the printed text must be found first; until then the row stays open for the operator) no longer
holds, and the one-attempt exception has ended. The search record stands as written. The engine card is D-77.

- **The ruling as given.** Option (A), by the book. The lead states that the Advanced Class Guide has a sidebar on
  grit, luck and panache: a character with more than one of them pools them into one combined pool and may spend from
  it for any of them. If that printed text is found, an engine card makes the sheet and the print show one combined
  pool line. If it is not found, nothing is guessed.
- **The search (2026-12-30), in the two places the ruling names.**
  - The repo's corpus: 20 files hold both words within one passage
    (`git grep -l -i -E 'grit.{0,200}panache|panache.{0,200}grit' -- data/corpus | awk 'END{print NR}'`). None holds
    a sentence that pools them. The phrase search
    `git grep -n -i -E 'grit, luck|luck,? and panache|pool (the|these|their) (resources|points)|mix of grit|combined (grit|panache|luck)' -- data/corpus data/sheet_rules data/rules_tables`
    prints 4 lines, and all 4 are the key of PCGen's own display record (`Display Combined Grit Panache Luck`), not
    text of the book.
  - The pinned PCGen data: 8 files hold both words on one line
    (`grep -rl -i -E 'grit.*panache|panache.*grit' "$PCGEN_CORPUS_ROOT/pathfinder" | awk 'END{print NR}'`). The same
    phrase search with `grep -rn -i -E` over `"$PCGEN_CORPUS_ROOT/pathfinder"` prints 2 lines: lines 4130 and 4131 of
    `acg_abilities_class.lst` in the Advanced Class Guide data, which are the display record itself.
  - What those two lines are. PCGen gives the line "Grit, Panache & Luck" to a character that holds 2 abilities of the
    type `GritShared`. Its text is "Shared Pool = " and a number: the panache cap plus the grit limit. The record has
    no rule text and no `SOURCEPAGE`. It shows that PCGen's authors pool the points. It is not the printed text, and it
    names no page.
  - Why the search may miss it. PCGen's data holds records: classes, abilities, feats, gear. A sidebar of a book is
    not a record. So its absence from both places says nothing about the book.
- **So: not found, and nothing is guessed.** The lead's statement of the sidebar is a recollection, not a page that
  was read. The row `ability.gritpanacheluck` stays open: not fixed, not ruled, and not read away by the gate. No
  engine card is filed, and none is in run 9.
- **CODEX-509 keeps the tag `needs-todd`, for Q-19 only.** The question to the operator is narrower now: the page of
  that sidebar and its wording, or the word that the book has none. With the page, option (A) is planned at once: a
  new engine card (the next free E9 id, tier opus, test first) makes the sheet and the print show one combined pool
  line for a character that holds more than one of grit, panache and luck, with the summed points, as a rule the sheet
  prints and not as a counter it plays. The gate row then closes as equal.
- **One stated exception to the tag rule.** A card with the tag is not dispatched (`workflow-instruction.md` §2.1 and
  §2.5; prefix step 1). E9.25 is dispatched in run 9 with the tag on, for the row of D-71 only. The exception is in
  the card's Notes and in `workflow-instruction.md` §2.5, and it ends with that attempt.
- **What waits.** E9.25 cannot be `Done` while the row is open, so E7.7, E8.1 and E8.2 wait for the operator's answer
  (D-75). This is a blocker on the Definition of Done. It is not a deferral.

## D-73. The first Gear visit is a card: CODEX-512, card E7.9 (lead, 2026-12-30)

Lead's ruling, option (b), on the question D-67 and the planning step after run 7 left for the lead.

- **The figures.** `grep -a 'TAB-TIMING.*| Gear' $HOME/smoke-e7-7.log` (a log on this host; 3 limited rows, 3 Gear
  visits each) reads for the first Gear visit 40766 ms (default), 5515 ms (committed) and 12704 ms (heavy). The later
  visits read 114 to 331 ms. E7.8's page reads 35284, 2377 and 12785 ms after its change
  (`artifacts/E7/tab-switch-first-click.md`, "The open and the first Gear visit").
- **What the same lines show; not yet a proven cause.** On the default row the time is `list_equipment_catalog`,
  40615 ms, and the line holds no `move_equipment_copy`. On the other two rows the line holds one
  `move_equipment_copy` (1145 and 5080 ms) and one `load_saved_character` (3050 and 7197 ms). So the guard's
  exemption today also hides a visit where no move ran.
- **CODEX-512 is a found card of run 9: E7.9, tier opus, in epic E7.** The lead filed it as "Found in E7.7": a
  `Task`, subtask of CODEX-439, on the board, State `Open`.
- **It measures first.** For each command of the first Gear visit: is it the one-time move, which is saved and never
  runs again for that character, or does it run on the first Gear visit of every load?
- **Criterion.** (1) A first Gear visit of a load whose move is already saved is under 1000 ms on the three limited
  rows. (2) The one-time move, when it must run, does not block the other tabs, and its measured time is in the
  receipt and in the page E7.8 wrote. (3) The guard's exemption covers only a load where the move really runs. The
  full text is the card in `epic-breakdown.md` §3.
- **Files.** The Gear screen, the one-time move, the equipment catalog's load and, for (3), the guard's files. The
  guard's files are E7.7's too. E7.7 waits on E7.9, so one card writes them at a time (D-75).
- **One thing the card keeps.** The timing rows wait for the made-ready work of a load before their first judged
  data-tab click. Today the Gear step's quiet window of 15000 ms does that. If the Gear step gets shorter, the rows
  still wait for that work (D-74).
- **E7.7 and E8.1 wait on this card.**

## D-74. A data-tab click during the made-ready work of a fresh load waits for it: accepted and written down, not fixed (lead, 2026-12-30)

Lead's ruling on the gap E7.8's checker named (the checker's comment on CODEX-508; `progress.md`, the E7.8 line of
run 8).

- **The gap.** After a load, E7.8 makes the tab answers ready off the load's thread. That work takes 3283, 6715 and
  7928 ms of release wall time on the three characters of the engine timing
  (`grep -a ready_tab_answers $HOME/e7-8-engine-after.log`, a log on this host). A click on a data tab sent before it
  ends waits for it. On the timing rows the work ends during the first Gear visit, so the `3/3 green` of E7.8 does not
  cover such a click.
- **Accepted.** It is load time. The operator accepts several seconds to load a character
  (`docs/stc/stc-51-intake.md` item 11: "I get it taking several seconds to load the character"). The limit of D-7
  is for a tab switch on a loaded character. Nothing is built for the gap.
- **Written down.** E7.7's receipt and the guard page state it under "Does not cover". E8.2 states it in the release
  notes in plain words. The guard does not judge a click in that window: its rows wait for the work first.
- **A limit, stated.** The three figures are one run each, of a release build, on a shared host. The screen rows run
  a dev build. "3 to 8 s" is the range of those three figures. It is not a bound.
- **If the operator reads it otherwise** (the wait feels like a slow tab, not like load), it is a card of a later
  run: the answers made ready before the load returns, or a tab that shows it is still loading.

## D-75. The waits of run 9; closure in run 9 (lead, 2026-12-30)

Lead's ruling, after D-71 to D-74. This table replaces the table of D-70. The check is the one of D-41. On 2026-12-30
it printed `6 open cards; 5 pairs share a file; 0 without a wait`, run from the repo root as `python3
docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py $(awk '/^## DONE/{f=1;next} /^## /{f=0} f'
docs/stc/stc-51-ui-testing-fixes/progress.md | tr ',' '\n' | awk '$1 ~ /^E[0-9]+\.[0-9]+$/{print $1}')`.

| Card | In run 9 | Waits for, among the cards that are not `Done` | Why |
|---|---|---|---|
| E9.25 | yes | nothing | it runs again for its last rows: the row of D-71 now; the row of Q-19 after the operator's answer (D-72) |
| E7.9 | yes | nothing | CODEX-512, the first Gear visit (D-73); it shares no file with E9.25 |
| E7.7 | yes | E7.9, E9.25 | it measures after every other code card; the guard's files are E7.9's first |
| E8.1 | yes | E9.25, E7.9, E7.7 | closure: every other card of the run |
| E8.2 | yes | E8.1 | closure; it states the gap of D-74 in the release notes |
| E8.3 | no | E8.2 | the lead does it (D-51, D-65) |

- **Run 9 dispatches** E9.25, E7.9, E7.7, E8.1 and E8.2. Ready at its start: E9.25 and E7.9 (two lanes of the three,
  `workflow-instruction.md` §2.1). The longest chain is E7.9 -> E7.7 -> E8.1 -> E8.2.
- **E9.25 and E7.9 share no file,** so they run side by side. E9.25 writes the gate's file and builds the desktop
  crate; E7.9 writes other files of that crate. Each has its own tree and its own build folder.
- **E7.7 measures after every other code card.** It runs the three limited rows once, on the code that holds E7.9 and
  E9.25. It waits on E9.25 by the rule of D-39 and D-52: an answer to Q-19 under option (A) is an engine card, and
  that changes what a tab's compute reads.
- **E8.1 waits on every other card of the run.** Its scan (`workflow-instruction.md` §11) is unchanged. CODEX-512 is
  a subtask of CODEX-439, so the scan counts it.
- **The run stops short while Q-19 is open.** E9.25 ends its attempt blocked-escalated with one failing line. E7.7,
  E8.1 and E8.2 are not dispatched before CODEX-509 is `Done`. The lead does not close E9.25 over that line, and no
  card is moved past it.
- **Open for the operator:** Q-19 only. The query `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns
  CODEX-509 (read by REST on 2026-12-30).
- **After run 9:** E8.3, by the lead.
- The plan now holds 59 cards:
  `python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`
  prints `found_cards` 27 and `all` 59.
## D-76. Q-19 is closed: grit, panache and luck are one combined pool; a PCGen line whose record states no rule is not an ability (operator, 2026-12-30)

Operator's ruling on CODEX-509 (E9.25). It closes Q-19 and confirms D-71.

- **What the operator was told.** The lead told the operator its two rulings on CODEX-509. Q1: a PCGen line whose
  record states no rule is not an ability (D-71). Q2: grit, panache and luck are one combined pool, by the book
  (D-72). The lead also said that the printed text still had to be found.
- **The operator's answer, verbatim:** "your rulings are correct". It is the comment of 2026-12-30 02:36 on CODEX-509,
  and it is copied into `progress.md` "Operator replies".
- **What it rules.** Both questions. Q1: D-71 stands, now as the operator's ruling. Q2: a character that holds more
  than one of grit, panache and luck has one combined pool.
- **No page is needed, and none is cited.** The printed sidebar was not found in the repo or in the pinned PCGen data:
  the search and its commands are in D-72. The authority for the combined pool is the operator's ruling. It is not a
  page. No doc, card, receipt or list row of this package gives a page for it, and no card searches for one.
- **The condition of D-72 is superseded.** D-72 said that the printed text had to be found before anything was built,
  and that the row stayed open for the operator until then. That condition no longer holds. The search record of D-72
  stands as written.
- **What follows.** The tag `needs-todd` is off CODEX-509. Q-19 is closed in `progress.md` "Open blockers". The
  exception of D-72 (E9.25 dispatched once with the tag on) ended with run 9: its text is removed from
  `workflow-instruction.md` §2.5 and from the card. The engine card is D-77.
- **No question is open for the operator.** The query `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns
  nothing (read by REST on 2026-12-30, after the changes of this step).

## D-77. The combined pool is card E9.26 (CODEX-514); E9.25 waits on it and closes its last line (lead, 2026-12-30)

Lead's ruling, on D-76. This is the engine card D-72 described.

- **CODEX-514 is a found card of run 10: E9.26, tier opus, test first, in epic E9.** The lead filed it as "Found in
  E9.25": a `Task`, subtask of CODEX-439, on the board, State `Open`.
- **Criterion.** A character that holds more than one of grit, panache and luck shows ONE combined pool line on the
  sheet and on the print, with the summed points. A character that holds one of them is unchanged. The full text is
  the card in `epic-breakdown.md` §3.
- **A rule the sheet prints.** The line states the size of the pool and that a point may be spent for any of the
  abilities that use it. It holds no counter of points spent or won back. Nothing is simulated.
- **It measures first.** Which lines PCGen prints for such a character; which engine rows hold each pool's points; how
  the Grit and Panache lines reach the sheet and the print; whether the engine holds a luck pool at all. One thing is
  a guess and not proven: why the converted rule for PCGen's display record, which is in the repo
  (`data/sheet_rules/advanced_class_guide/class_feature/display_combined_grit_panache_luck.json`), gives no line
  today.
- **The gate row then reads equal.** `ability.gritpanacheluck` is on both sides. It is a fix. It is not a ruled row,
  and no list row is added.
- **E9.25 waits on E9.26.** It then closes its last line: the gate exits 0. It also fixes the two defects its checker
  named in the receipt of run 9: the wrong file list (the sentence on `git diff --name-only 3463f0216e0 6e8d42989b0`)
  and the exit codes that the red and the green run did not record. For the second it writes no exit code that was not
  recorded: it says so and points to the broker run, which has one.
- **Files.** E9.26 owns the engine files where the grit and panache rows are made; E9.25 keeps the gate's file. The
  Owns list is the planner's reading (`git grep -n -E 'panache_max|grit_limit' -- src/rules_core/pilot_compute`); a
  cause proven elsewhere goes by the claim rule (D-40).
- **E9.25, E7.7 and E8.1 wait on this card.**

## D-78. CODEX-513 is card E7.10: the Traits sub-tab's screen work per click is under 500 ms on the default row (lead, 2026-12-30)

Lead's ruling on the card E7.9 found.

- **The finding.** On the default row a Traits click is nearly all screen work. `grep -a 'TAB-TIMING
  tab-timing-default-character | Traits' $HOME/smoke-stc51-e7-9.after1.log $HOME/smoke-stc51-e7-9.after2.log` (logs on
  this host) reads 736, 683 and 654 ms in the first log, and 857, 1031 and 804 ms in the second, on a loaded host and
  the same code for this row. The second log holds one `OVER` line. The commands of each click take 23 to 44 ms
  (CODEX-513).
- **The risk.** E7.7's and E8.1's runs of the three limited rows can read over the limit on Traits by host load alone.
- **CODEX-513 is a card of run 10: E7.10, tier opus, in epic E7.** State `Open`, on the board.
- **Criterion.** The screen work of each Traits click on the default row is under 500 ms, so the limit of 1000 ms
  holds on a loaded host too. The card measures first, names the cause, fixes it test first, and measures again. The
  full text is the card in `epic-breakdown.md` §3.
- **Why 500 ms.** It is half the limit. It is the lead's target, not a measured bound: one run each on a shared host
  proves no bound, so the receipt gives the host's load beside each figure.
- **The cause is not known.** E7.7 raised one guess in run 7: the whole sheet component renders again on a tab change.
  The card proves a cause before it fixes one.
- **Files.** The Abilities tab, its sub-tab, the Traits model, and `CharacterSheet.tsx` for what the sheet renders
  again on such a click. The guard's files stay E7.7's: this card changes none of them.
- **It waits for E7.11** (D-79, D-81). **E7.7 and E8.1 wait on it.**

## D-79. The two gaps of E7.9's check are card E7.11 (CODEX-515): the move's error is shown, and the Close button stays (lead, 2026-12-30)

Lead's ruling on the two gaps the checker of E7.9 named on CODEX-512 ("Small gaps, not blocking").

- **Gap (i): a dropped error.** Since E7.9 the one-time gear move runs at the sheet's open. `CharacterSheet.tsx` drops
  an error the move throws (`grep -n -A1 'setMoveNote(result.lines)' apps/desktop/src/characterHub/CharacterSheet.tsx`
  shows `.catch(() => undefined)`). A failed read after a saved write then shows no note. Before the change the Gear
  screen showed that error as a refusal.
- **Gap (ii): no Close button.** While the loading note shows, the sheet has no Close button.
- **CODEX-515 is a found card of run 10: E7.11, tier sonnet, test first, in epic E7.** The lead filed it as "Found in
  E7.9": a `Task`, subtask of CODEX-439, on the board, State `Open`.
- **Criterion.** (i) An error from the move at the open is shown to the user as it was before the change. A failed
  move never leaves the user with no note. (ii) The Close button stays on the screen while the loading note shows. The
  full text is the card in `epic-breakdown.md` §3.
- **Why a card of this run and not a later one.** Gap (i) can hide a failed write of the user's gear. That is not a
  small thing to leave in a release.
- **Tier sonnet.** Two small behaviours, both stated, in files the card names.
- **Order.** E7.11 and E7.10 both write `CharacterSheet.tsx`. E7.11 goes first: its part is small, and E7.10 then
  measures on the code that holds it (D-81).
- **E7.10, E7.7 and E8.1 wait on this card.**

## D-80. The open of a character whose gear move is not yet saved is slower: accepted and written down, not fixed (lead, 2026-12-30)

Lead's ruling on the load-time growth E7.9 brought.

- **What changed.** E7.9 moved the one-time move of loose gear from the first Gear visit to the sheet's open. The
  sheet shows a loading note until the move's writes and its reload end, so no tab click waits for them.
- **The cost, measured.** `grep -a 'TAB-TIMING.*| open (Load)' $HOME/smoke-stc51-e7-9.after2.log
  $HOME/smoke-stc51-e7-9.after3.log` (logs on this host; the first log is the code before the change, the second the
  code after it) reads for the heavy row 9278 ms before and 16868 ms after, and for the committed row 1660 ms before
  and 3116 ms after. The default row has nothing to move. One run each, of a development build, on a shared host:
  these are two readings, not a bound.
- **Only once for a character.** The move runs only for a character whose move is not yet saved. A second load of the
  same character opens in 231 ms (heavy) and 272 ms (committed): `grep -a 'TAB-TIMING.*| open (second load)'
  $HOME/smoke-stc51-e7-9.after3.log`.
- **Accepted.** It is load time, and it comes once. The operator accepts several seconds to load a character
  (`docs/stc/stc-51-intake.md` item 11). The limit of D-7 is for a tab switch on a loaded character. Nothing is built
  to make this open faster.
- **Written down.** E8.2 states it in the release notes in plain words, with the figures and their command. E7.7's
  receipt and the guard page name it under "Does not cover".
- **What is still built.** The open must be safe while it waits: E7.11 shows a failed move's error and keeps the Close
  button (D-79).
- **If the operator reads it otherwise** (several more seconds at one open are too slow), it is a card of a later run.

## D-81. The waits of run 10; closure in run 10 (lead, 2026-12-30)

Lead's ruling, after D-76 to D-80. This table replaces the table of D-75. The check is the one of D-41. On 2026-12-30
it printed `8 open cards; 7 pairs share a file; 0 without a wait`, run from the repo root as `python3
docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py $(awk '/^## DONE/{f=1;next} /^## /{f=0} f'
docs/stc/stc-51-ui-testing-fixes/progress.md | tr ',' '\n' | awk '$1 ~ /^E[0-9]+\.[0-9]+$/{print $1}')`.

| Card | In run 10 | Waits for, among the cards that are not `Done` | Why |
|---|---|---|---|
| E9.26 | yes | nothing | CODEX-514, the combined pool line (D-77) |
| E7.11 | yes | nothing | CODEX-515, the move's error and the Close button (D-79); it shares no file with E9.26 |
| E9.25 | yes | E9.26 | it closes its last gate line on the code that holds E9.26, and fixes its receipt (D-77) |
| E7.10 | yes | E7.11 | CODEX-513, the Traits sub-tab (D-78); both write `CharacterSheet.tsx`, E7.11 first |
| E7.7 | yes | E9.26, E9.25, E7.11, E7.10 | it measures after every other code card |
| E8.1 | yes | E9.26, E9.25, E7.11, E7.10, E7.7 | closure: every other card of the run |
| E8.2 | yes | E8.1 | closure; the release notes state D-74 and D-80 |
| E8.3 | no | E8.2 | the lead does it (D-51, D-65) |

- **Run 10 dispatches** E9.26, E9.25, E7.10, E7.11, E7.7, E8.1 and E8.2. Ready at its start: E9.26 and E7.11, two
  lanes of the three (`workflow-instruction.md` §2.1). The longest chain is E7.11 -> E7.10 -> E7.7 -> E8.1 -> E8.2.
- **Two open cards never own one file without a wait.** E9.26 owns engine files, and no other open card owns one of
  them. E9.25 owns the gate's file. E7.11 and E7.10 share `CharacterSheet.tsx` and are in order. The guard's files are
  E7.7's alone now that E7.9 is `Done`.
- **E7.7 measures after every other code card.** It runs the three limited rows once, on the code that holds E9.26,
  E9.25, E7.11 and E7.10.
- **E8.1 waits on every other card of the run.** Its scan (`workflow-instruction.md` §11) is unchanged: CODEX-513,
  CODEX-514 and CODEX-515 are subtasks of CODEX-439, so the scan counts them.
- **E8.2 waits on E8.1.** It writes nothing new into `decisions.md`: it only cites entries that exist. A ruling it
  finds missing goes to the lead.
- **E8.3 is not in this run.** The lead does it after E8.2.
- **Open for the operator:** nothing (D-76).
- The plan now holds 62 cards: `python3 -c "import
  json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`
  prints `found_cards` 30 and `all` 62.

## D-82. Q-20 is closed: the combined line's number is the pool's size, and the grit limit has a minimum of 1 (lead, 2026-12-30)

Lead's ruling on Q-20 (E9.26, CODEX-514). It is option (c) of the card's three: by the book.

- **The question.** E9.26's criterion gave the combined line two definitions: "the size of the pool", and "the sum of
  the points each held pool gives at the start of a day". On the second sample (Swashbuckler 10 / Gunslinger 1) the
  first reads 6 and the second 7 (the receipt, section "Attempt 3: the ruling needed"). The sentence was the lead's
  own.
- **The ruling.** The line's number is the pool's size: the sum of each held pool's limit. The criterion sentence is
  amended to say "limit". It is not the sum of the points gained at the start of a day.
- **The rule of the book.** A gunslinger's grit, both the points gained each day and the limit, is the Wisdom modifier
  with a minimum of 1 (Ultimate Combat, the Grit class feature). **The lead cites this from memory.** It is not a page
  that was read. So the card first looks for the text, in the repo corpus and in the pinned data's own lines, and
  cites what it finds with file and line. The pinned data gives the points `MAX(1,WIS)` and the limit `WIS`, and gives
  the limit of Amateur Gunslinger `MAX(1,WIS)` (CODEX-519, read by E9.26 in attempt 3; the commands are in the card).
  The card writes no page number it did not read.
- **The authority.** The operator's standing answer: keep our numbers where PCGen looks to be incorrect
  (`docs/stc/stc-47-pcgen-import/decisions.md` §7.11, answer 1), and the by-the-book rulings of this package (D-42,
  D-47, D-60, D-72, D-76). The card does not wait for a page. It stops and asks only if it finds printed text that
  says the limit has no minimum.
- **CODEX-519 is merged into E9.26.** The converted Grit Limit gets its minimum of 1, test first, by a converter
  change with the tree made again. The hand-written row `class_feature.uc.gunslinger.grit_limit` gets the same
  minimum. The fix is for every character that holds grit. It is not a fix for one sample. CODEX-519 stays `Open` and
  is set `Done` with CODEX-514.
- **The second sample then reads 7.** The panache cap is 6 and the grit limit is 1. PCGen prints 6, because its limit
  has no minimum. The figures are E9.26's readings of its scratch run `after3` (the receipt's table); the 7 is their
  sum with the new limit, and the card reads it on its own gate run.
- **The gate row is a ruled PCGen difference.** If the gate reports the line's number, or the grit line, as a
  difference, each such field is a `ruled` row of the desktop list outside the repo. The row cites this entry and
  §7.11 answer 1. It is written under the lock of D-52. If the gate compares no number on these lines, no row is
  added, because a ruled row that covers no difference fails the gate as stale. This replaces, for the number only,
  the words of D-77 "It is not a ruled row, and no list row is added". For the line itself D-77 stands: it is a fix.
- **What it changes for a user.** The grit limit's text changes for every character with grit whose modifier is below
  1. The combined line changes with it.
- **Q-20 is closed.** The tag `needs-todd` is off CODEX-514. No question is open for the operator on a card of this
  run (`tag: needs-todd subtask of: CODEX-439 #Unresolved` returns nothing, read by REST on 2026-12-30 after the
  changes of this step).

## D-83. CODEX-518 is card E9.27: every panache figure counts the race's favored class bonus (lead, 2026-12-30)

Lead's ruling on a card E9.26 found in run 10.

- **The finding.** On the second sample the hand-written row `class_feature.acg.swashbuckler.panache_max` reads 4
  where PCGen prints a panache maximum of 6 (the desktop operator gate with `PCG_PARITY_OUT=<dir>`, then
  `awk -F'\t' '$1 ~ /panache_max/' <dir>/operator-1.rows.tsv`; PCGen's figure is on the sample's printed sheet;
  both on CODEX-518). The 2 that are missing are the race's favored class bonus to panache. The converted Panache Cap
  reads 6 (E9.26's receipt, measure (2) and the table).
- **Why it is a card of this run.** It is a difference on an operator sample. The package rule stands: every
  difference on an operator sample is open work until it is fixed or ruled.
- **CODEX-518 is card E9.27, tier opus, test first, in epic E9.** State `Open`, on the board.
- **It measures first.** Which row that a user reads shows 4 where PCGen shows 6 is not known. E9.26 found the
  hand-written row on neither the Class Features panel nor the print for a multiclass character, and CODEX-518 says
  it is on both for a one-class swashbuckler. Neither is proven for every surface. The card lists every place a user
  reads a panache figure, with its source.
- **Criterion.** After the fix, every panache figure on the sheet and on the print is one number for one character,
  and it counts the favored class bonus. The fix is at the source and for every character. The full text is the card
  in `epic-breakdown.md` §3.
- **The check with E9.26.** The combined line's panache term is the same cap as the Panache line's own figure.
- **Order.** E9.27 waits for E9.26. It measures on the code that holds the grit limit's minimum, and E9.26's files
  are free for the claim rule only when E9.26 is `Done`. E9.27 owns the hand-written panache files; E9.26 no longer
  owns them (D-85).
- **This card rules no row.** A gate row that moves is fixed or named for the lead.
- **E9.25, E7.7 and E8.1 wait on this card.**

## D-84. CODEX-516 and CODEX-517 are not in this run; the operator is asked to move them to the next package's intake (lead, 2026-12-30)

Lead's ruling on two cards E9.26 found in run 10.

- **CODEX-516:** the luck pool has no points figure and no share in the combined line.
- **CODEX-517:** converted gates that ask for N of fewer than N terms, a count no character can meet (the count and
  the walk that gives it are on the card).
- **Neither is on an operator sample, and neither is one of the intake's items.** No difference of a sample's gate
  comes from them: the desktop operator gate read 0 failing lines after E9.26 (its receipt, "Build scope verified").
- **Not in run 11.** No card is planned for either, and no agent works on them.
- **The lead has asked the operator to move both to the next package's intake.** This is a request. It is not a
  ruling that they are out of the package.
- **Until the operator answers,** both stay `Open` on the board, under the Epic, each with a comment that says so.
  They get no tag, and they are not taken off the Epic.
- **E8.1's open-card scan allows them.** The scan (`workflow-instruction.md` §11) may return, beside the three
  closure cards, CODEX-501 (E8.2 closes it, D-49), CODEX-473 (no card, D-31), CODEX-516 and CODEX-517.
- **E8.2 names both in the release notes** as known gaps that this package does not fix.
- **E8.3 does not close the board over them.** Its criterion is "with no open card". Before E8.3 the operator's
  answer must be there: the cards are moved to the next intake by the operator's word, or they become cards of a
  later run of this package.

## D-85. The waits of run 11; closure in run 11 (lead, 2026-12-30)

Lead's ruling, after D-82 to D-84. This table replaces the table of D-81. The check is the one of D-41. On 2026-12-30
it printed `7 open cards; 6 pairs share a file; 0 without a wait`, run from the repo root as `python3
docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/wait_check.py $(awk '/^## DONE/{f=1;next} /^## /{f=0} f'
docs/stc/stc-51-ui-testing-fixes/progress.md | tr ',' '\n' | awk '$1 ~ /^E[0-9]+\.[0-9]+$/{print $1}')`.

| Card | In run 11 | Waits for, among the cards that are not `Done` | Why |
|---|---|---|---|
| E9.26 | yes | nothing | CODEX-514 with CODEX-519: the grit limit's minimum of 1, and the ruled row for the line's number (D-82) |
| E9.27 | yes | E9.26 | CODEX-518, the panache figure (D-83); it measures on the code that holds E9.26 |
| E9.25 | yes | E9.26, E9.27 | it closes the gate on the code that holds both; E9.26 writes in the list outside the repo before it |
| E7.7 | yes | E9.26, E9.27, E9.25 | it measures after every other code card |
| E8.1 | yes | E9.26, E9.27, E9.25, E7.7 | closure: every other card of the run |
| E8.2 | yes | E8.1 | closure; the release notes state D-74, D-80, D-82 and the two gaps of D-84 |
| E8.3 | no | E8.2 | the lead does it (D-51, D-65), and not before the operator's answer on D-84 |

- **Run 10 ended** with E7.10 (CODEX-513) and E7.11 (CODEX-515) `Done`, and E9.26 stopped on Q-20. E9.25, E7.7, E8.1
  and E8.2 did not start.
- **Run 11 dispatches** E9.26, E9.27, E9.25, E7.7, E8.1 and E8.2. Ready at its start: E9.26 alone. The run is one
  chain: E9.26 -> E9.27 -> E9.25 -> E7.7 -> E8.1 -> E8.2.
- **Two open cards never own one file without a wait.** E9.26's Owns is written again for what is left: the grit
  rows, the converter's folder, `data/sheet_rules/`, the pin in `sheet_rule.rs`, the wire fixtures' folder (the files
  it claimed in run 10, `artifacts/claims.tsv`), and its one row in the desktop list outside the repo. The
  hand-written panache files are E9.27's. `feat_pillar_and_pool_aggregation.rs` has no open owner: run 10 wrote
  nothing in it. E9.26 and E9.25 share the list outside the repo, and E9.25 waits for E9.26. E9.25 owns the gate's
  file alone. The guard's files are E7.7's alone. E8.2 owns the receipts' folder and waits, through E8.1, for every
  card that writes a receipt.
- **Why E9.27 waits for E9.26 though their Owns lists share no file.** E9.27 checks E9.26's combined line, and a
  cause it proves in a file of E9.26 goes by the claim rule, which needs E9.26 `Done`.
- **E7.7 measures after every other code card.** The three limited rows once, on the code that holds E9.26, E9.27
  and E9.25.
- **E8.1 waits on every other card of the run.** Its scan allows CODEX-501, CODEX-473, CODEX-516 and CODEX-517
  (D-84).
- **E8.2 waits on E8.1.** It writes nothing new into `decisions.md`.
- **E8.3 is not in this run.**
- **Open for the operator:** no question on a card of this run. One request is with the operator: to move CODEX-516
  and CODEX-517 to the next package's intake (D-84).
- The plan now holds 63 cards: `python3 -c "import
  json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`
  prints `found_cards` 31 and `all` 63.

## D-86. Closure by the lead: the operator's move of CODEX-516 and CODEX-517; the last defect of E8.2; the cards found by E8.1 (lead, 2026-12-30)

- **CODEX-516 and CODEX-517 go to the STC-52 intake.** The lead asked the operator the question of D-84 with three
  options. The operator's answer, verbatim: "1". Option 1 was: move both cards to the intake of STC-52. Both cards carry
  tag `STC-52-intake` and a comment with the ruling. The lead takes them off this package's Epic and board. This closes
  the open blocker of D-84.
- **The rule the operator's answer sets for found work.** A found defect stays in this package only if it is on one of
  the intake's items or on one of the two operator samples. Every other found defect goes to the next intake.
  CODEX-521 (two screen-test agent names can share one display) is such a card: it gets tag `STC-52-intake` and leaves
  this Epic and board.
- **E8.2 is complete.** Its checker left one defect: 3 name-guard hits in `progress.md` line 318, a line the checker of
  an earlier attempt wrote. `progress.md` is a planning document, so the lead reworded the line in `ca693a39e6f`. The
  guard on the whole branch then prints 0 hits
  (`git diff $(git merge-base origin/tranche-51 origin/develop)...origin/tranche-51 | python3 scripts/name_term_guard.py --scan-stdin | tail -1`).
  The receipt's guard line is corrected to that head. No code changed.
- **The cards E8.1 found.** CODEX-520, CODEX-522 and CODEX-524 were fixed inside E8.1 (commits `f5698bdfd15` and
  `afd92acbe12`). CODEX-523 was a stale class id in a screen-test row, not a code defect; the row is corrected. The lead
  sets all four to Done.
- **E8.3.** No release check and no graph refresh. The gate is the pull request check and the build after the merge
  (AGENTS.md rule 10).
