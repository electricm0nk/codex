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
