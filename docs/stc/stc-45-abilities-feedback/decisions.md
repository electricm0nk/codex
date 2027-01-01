---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
artifact_type: decisions
date: 2026-12-03
status: planning — §1 to §11 are operator rulings (quoted); §12 holds the author's defaults; §14 corrects the intake
---

# STC-45 Decisions

A ruling is quoted in the operator's own words. A default is the author's choice and the operator may overrule
it. `intake.md` holds the full conversation; this file holds what binds a card.

## §1 — Both groups of unreachable choice sites are in scope (OPERATOR, 2026-12-03)

The 42 sites the converted data cannot reach and the 6 sites behind a gate no character can meet. The operator
reviewed both ("i understand 1b … sounds good"). Cards: E2.1 to E2.4.

## §2 — No retraining, no replace-a-pick (OPERATOR, 2026-12-03)

> "Let's just police the number of things a character can have instead of trying to manage retraining. Be it
> feats or skill points or spells. you get to X at your current level, just don't let them exceed the maximum
> unless we have the corresponding override enabled. If they want to remove one and add something else back -
> fine."

> "def-2: 1. same as def-1. player manual process"

The app counts at the current level. A player who retrains removes one thing and adds another by hand. Neither
action is built. Cards: E2.6 (the counts that are not yet policed in the backend).

## §3 — The override is an add on the Custom tab, with a note (OPERATOR, 2026-12-03)

> "let's just do the add instead of ignore. The ignores that we want are about prerequisites and qualificatiosn.
> And you should be able to add multiple add's. Let's include with all of those a note field that shows up in
> the math sheet. So you can give yourself, for example, +1 feat. note: gm granted after defeating the big bad
> guy."

- `IgnoreFeatBudget` and `IgnoreAbilityBudget` are removed (E2.8).
- The prerequisite and qualification switches stay: `FeatsWithoutPrerequisites`,
  `AbilitiesWithoutPrerequisites`, `WeaponsWithoutProficiency`, `ArmorWithoutProficiency`,
  `SpellsOutsideClassList`, `IgnoreAlignmentRestrictions`.
- `SpellsOutsideClassList` admits a spell that is not on the class list. It does not admit a spell above the
  count (E2.6; today it does, `apps/desktop/src-tauri/src/pf1_adapter.rs:1508-1510`).
- Many adds are allowed. Each has an amount and a note. The note prints on the math sheet (E2.7).

## §4 — Starfinder gets the tab; Cyberpunk RED gets an investigation; the lead proves both (OPERATOR, 2026-12-03)

> "get it setup for starfinder. do investigation for something similar missing in cyberpunk and address if you
> find something. I probably won't do detailed cyberpunk testing until we are much closer to workable in
> pathfinder. same for starfinder - I'll be relying on you to connect the dots using our lessons learned."

**Changed by the operator, 2026-12-04:** "E6 - let's defer cyberpunk red.  keep on with starfinder." The Cyberpunk RED cards (E6.6 – E6.9) leave this package and its
Definition of Done (row 14 is Starfinder only). They are `forward-scope-register.md` P-7 and `../stc-47-intake.md`
item 7. E6.1 – E6.5 and E6.MC stay.

Each gap the census finds is a card (E6). Proof is a census that exits non-zero while a gap prints, engine tests,
and UI smoke rows. No card waits on the operator's hands.

## §5 — A pick can be taken more than once (OPERATOR, 2026-12-03)

> "some things you can pick twice and this should be accounted for. Ie: favor class bonus, or extra panache
> points, etc"

PCGen marks these `MULT:YES`, and `STACK` says whether the effect adds. Cards: E2.9, E2.10.

## §6 — Containers (OPERATOR, 2026-12-03)

- Drop keeps the contents inside the container.
- Discard of a filled container: *"prompt the user with an 'Empty first Y/N?' dialogue"*. Yes: the contents go to
  Carried, then the container is discarded. No: the container and its contents are discarded.
- An emptied container: *"merge back"* into its stack.

Cards: E3.1, E3.2.

## §7 — The seven process changes are all kept (OPERATOR, 2026-12-03: "1")

The five changes of `../../retro/test-and-package-hygiene-retrospective.md §6`, the two of its §8 (sample timing;
the wait helper), and the six stale baseline values. Cards: E0.1 to E0.4; rules in `workflow-instruction.md §12.2`.

## §8 — MDXEditor everywhere (OPERATOR, 2026-12-03)

> "I want to bring in mdxeditor so that users can make use of a wysiwyg experience to update/create/edit the
> markdown that lives under the hood."

> "everywhere you put codemirror, let's replace with mdxeditor. replace all."

One editor. The stored value stays Markdown text. The campaign tabs keep wikilinks, image drop, autosave, the
read-only size limit and the byte round trip.

**The field list (E5.3, E5.4):**

| Field | File |
|---|---|
| Adventure log, party resources, wiki pages, map notes | `apps/desktop/src/campaign/tabs/{AdventureLogTab,PartyResourcesTab,WikiTab,MapsTab}.tsx` |
| Biography, Notes | `apps/desktop/src/characterHub/CharacterSheet.tsx` (`FreeTextTab`) |
| Campaign description | `apps/desktop/src/campaign/{CreateCampaignScreen,EditCampaignScreen}.tsx` |
| Custom record description; rest text | `apps/desktop/src/characterHub/CustomDialog.tsx` |
| Item description | `CreateItemDialog.tsx` |
| DM toolkit notes | `DmToolkitScreen.tsx` |

Not in the list: the bug report form in `App.tsx` (D-8). The printed sheet renders the Markdown (E5.6).

## §9 — The import (OPERATOR, 2026-12-03)

> "these errors need to be far and few between. We need to be able to deal with it. Let's add something to notes
> that says "Import Errors" the clearly lists what failed to import - AND create an issue automatically in
> github after prompting the user to approve reporting the import issue."

> "we have already made a reporting tool that uses the codex-web site as a proxy for doing reports without a
> github account - use that."

> "there is no such thing as an unsupported mix. 3. - not in the repo."

- An import does not fail for a file PCGen loads (E4.4; how: D-1).
- The notes get an "Import Errors" section (E4.4).
- The report goes through `send_report` after the user approves it (E4.5).
- Every class mix computes (E4.2).
- The operator's sample files stay out of the repo (E1.6 reads them through an environment variable).

## §10 — Our own test set, and Drizzt (OPERATOR, 2026-12-03)

> "let's build our own set. one for each character class. randomize the level between level 1 and level 20.
> include at last a half a dozen multi-class characters. Try to find on the internet some common buildouts for
> each of these classes that use real equipment. … We need to employ specialized armors, armor, and equipment -
> especially making use of slots on every single test character"

> "I also want Drizzt Do'Urden. Let's make that in pcgen, do the import, and leave that as a starter character
> going forward."

> "people have been posting builds of Drizzt for 20 years. I'm not worried about including him as content in our
> app. Let's bend the rules on this one. I especially want to pursue this because there will certainly be some
> things that we need to employ customized rules and overrides in order to get correct."

> "we better have the drow race because one of my testers is playing a drow."

- Drizzt is **one named exception** to the Product Identity rule, by this ruling. E4.12 writes it in
  `../../governance/ogl-pi-blacklist.md`. It is not a precedent for a second name. No book or novel text is copied.
- The set has a drow character. The fetched files (no licence) are never committed.

## §11 — The sheet agrees with PCGen; weapons show their numbers; the books (OPERATOR, 2026-12-03)

> "build a pdf that shows all the completed values and compare the finished result on the pdf versus the
> resultant import. Do this with all the test characters that we generate."

> "i don't want this to get lost in the shuffle with weapons - it isn't showing the to-hit bonus. nor do i see
> range bands - ie: rifle has a to-hit of X at range 1, Y at range band 2, Z at range band 3."

> "Notes was printed in custom. Bio was printed in custom. Language was printed in custom."

> "We should already have all of them in, anything missing is a huge bug"

- Every value the sheet prints is compared with PCGen for every committed character; the difference count goes
  to 0 (E1.2, E4.13).
- The Weapons tab and the printed sheet show the total to-hit, each iterative attack and the range bands (E3).
- The split (operator, "1"): STC-45 brings in Adventurer's Armory 2, Melee Tactics Toolbox and any book a test
  character needs, and runs the censuses. Every other Paizo Pathfinder 1e book and every other publisher is
  STC-47 (`../stc-47-intake.md` items 1 and 2; retargeted from STC-46 by §11d). Pathfinder 1e only.

## §11a — Spells: two kinds of caster (OPERATOR, 2026-12-03)

The full ruling is quoted in `intake.md` item 8. In short:

- **A spellbook has two ways in** (the operator's second message, quoted in `intake.md` 8g):
  - **Add to spellbook:** capped per level by what the class gives; only spell levels the character can cast now.
  - **Copy from a spellbook:** not capped; any spell level on the class list, also one the character cannot cast
    yet. The app makes no Spellcraft check.
  - **The override, by kind (operator, 2026-12-03):** *"remember the override - copy works for wizard types. but
    for sorcerer types they need the override."* A spellbook caster has no Custom tab add for spells: "copy" is
    the way past the cap. A caster who knows spells gets the Custom tab add (`+N spells known at level L`, with
    its note), built in E2.6.
  - Each saved spell records which way it came in. Other spellbook classes follow the same rule; E8.1 sorts every
    spellcasting class into its kind.
- **Spells known are capped**, with a Custom tab add for special cases. *"Unlike wizard types, we need to cap
  what they are able to learn at each level and include a custom override for special situations."*
- **No screen for the day's spells.** *"there is no need to provide an interface for selecting each days spells
  in the ui."* The printed page has the number per level and tick boxes.
- The add-spell window filters by level, school and domain. The Spells tab has one section per spell level.
  Each spell shows its component codes: *"the user might have their hands tied or be gagged"*.
- A spell an item gives is listed in an Items section of the Spells tab and printed on the spell page with tick
  boxes for its uses per day.

Cards: E2.6 (the cap and the add), E8.1 – E8.6.

## §11b — Go wide (OPERATOR, 2026-12-03)

> "approved. … Let's try to go as wide and quickly as possible."

- A lane starts as soon as its own dependencies are `complete`. The run letters (A to D) are report points, not
  waits. The lead starts the next run in the same session when one returns.
- For this, five first cards no longer wait for E1.MC: E3.1, E5.1, E8.1 and E6.1 wait for C0 only, and E2.1
  waits for E0.10. E6.2 still waits for E2.MC. E4 still waits for E2.MC and E3.MC.
- **What does not widen:** at most 3 cargo processes on the box (the host stops the VM when the guest runs out
  of memory); one writer per tree; the `gate`, `hub` and `sheet` tokens; one writer in `data/`.
- **Cost accepted:** E3's weapon fixes start before E1's test characters exist, so those cards prove themselves
  with their own tests first and meet the comparison later, in E4.13.
- The 7-day rule and the 1.5 rule stay.

## §11d — The Pathfinder books go to STC-47; STC-46 is Solaris Arcanum only (OPERATOR, 2026-12-03, relayed)

> "I want to bump all pathfinder related content to STC-47. STC-46 should be pure Solaris Arcanum."

The operator said this in session codex-a5, which relayed it to the lead; the lead did not hear it directly.
Every Pathfinder pointer of this package that named STC-46 now names STC-47: the other Paizo Pathfinder 1e
books and the other publishers (`../stc-47-intake.md` items 1 and 2, moved from `../stc-46-intake.md` items 3
and 4). **Second relayed ruling, the same day:** the peer asked "A. keep them in 0.46 as one chore card, or B. move them
to 0.47, so 0.46 is Solaris Arcanum only"; the operator answered **"B"**. So the legacy wire values (STC-44
DEF-5, DEF-5b) are `../stc-47-intake.md` items 3 and 4, `../stc-46-intake.md` is removed, and the live "retire
in 0.46" markers become "retire in 0.47" (card C2: the strings under `scripts/` and `apps/`, and the line in
`docs/architecture/release-pipeline.md`, in one commit so the page and the guard agree). The closed STC-44 package keeps its text.

**Later the same day (relayed, for information):** the Solaris Arcanum package left this repo. It is STC-01 of the
private repo `electricm0nk/codex-solaris-arcanum`, content only. This repo has no `tranche-46` branch and no
STC-46 package (`git branch -a --list '*tranche-46*' | awk 'END{print NR}'` → 0). Whether the number STC-46 is used
again here is the operator's call. The app side of rule packs is `../stc-46-intake.md` item 1 (moved from `../stc-47-intake.md` item 6 on 2026-12-05, when the operator opened a new STC-46).
Nothing in this package's Definition of Done changes: only the name of the package that takes the planned
deferrals P-3 and P-4. An earlier quote that says "stc-46" is kept as the operator said it.

## §11e — The test guest is the fast lane (OPERATOR, 2026-12-03)

> "we established this new test vm on faster hardware but are not using it. how do we enforce it's usage?"

> "i don't want to just test the vm for the sake of testing it. I want to ensure that it gets used as the default
> answer to all tests going forward"

> "i don't want it to be THE place where tests run. I want it to be A place where tests run. It's the fast lane,
> not the only lane"

- The guest `test-01` is tried first for a test run; this box is the other lane. Card C3 builds the mechanism: one
  door for tests, guest first, a counted fallback, a fourth slot in the run script.
- This lifts `scope-draft.md §7`'s "Test VMs" non-goal for this one use. Host changes and the operator's desktop
  stay out of scope.
- **Lead defaults the operator may overrule:** (1) the guest keeps its build cache between runs and is wiped only
  before a merge check and at E7.1; (2) the wipe uses the webhook reset (changed 2026-12-04: this session proved it at 03:35:03Z, the reset ran in
  50 s; the owner's other session then relayed "switch to the webhook... Stop using the `token` field", and the
  lab runbook's Reset paragraph records the same procedure; the operator then confirmed to the lead directly, 2026-12-04: "switch is authorized"; the `token` method is
  not used); (3) it switches on for cards dispatched after C3 lands; a card that is
  running finishes the old way.
- **Two guests, 2026-12-04 (relayed by the owner's other session, which quoted the operator; the operator confirmed to the lead directly: "the note from the other agent about test-02 is authorized"):** "make sure that
  the availability of those two test machines are now to be considered doctrine for it's run and all future runs.
  They are to be considered 'fast lanes, both' not the only lanes. If they are busy or unavailable, local lanes can
  be utilized." So: `test-01` (ssh port 2222, reset field `url`) and `test-02` (ssh port 2223, reset field `url2`)
  are both fast lanes; one header secret serves both resets. A test run tries a free guest first and goes local when
  both are held or do not answer; a run never waits for a guest. The lead checked `test-02` on 2026-12-04
  (`ssh -p 2223 ubuntu@10.0.0.8 'nproc; free -g; rustc --version; node --version'`: 4, 15, 1.96.0, v22.23.5).
  Guest rules: nothing is kept on a guest (results are copied back); no lab credential goes on a guest; one holder
  per guest (C3's lock, one per guest); no ask for more size. C3 carries the mechanism, so later packages get it
  from `scripts/run_tests.sh`, not from this file.
- Why it was not used before: no script in the repo knew the guest; STC-44 used it by hand
  (`../stc-44-test-and-package-hygiene/decisions.md §18`).

## §11c — Fable for the lead, the merge checks and the hard cards (OPERATOR, 2026-12-03: "let's go with 2")

For this package only. The lead's session runs on Fable. The Tier column says `fable` for 16 cards
(`awk -F'|' '$4 ~ /fable/' kanban.md | awk 'END{print NR}'`): the eight merge checks, E7.1, and E1.2, E1.7,
E2.1, E2.8, E4.4, E4.10, E6.2. Every other dispatched card is `opus` or `sonnet`. The reason: the weekly quota
is use-it-or-lose-it before 2026-12-09, and these are the cards where a quiet mistake costs most. When a usage
limit stops a run, the lead starts a new run from the board; it never resumes a run that had parallel lanes.

## §15 — The import and the rest of Starfinder go to STC-47; STC-45 wraps (OPERATOR, 2026-12-05)

> "Move all of e4.  And find a good place to stop starfinder,moving the remainding work to stc-47.   I want to wrap 45 and then start 46 and 47 in parallel"

Before it the operator said: *"I am considering bumping the import stuff to stc-47"*; the lead gave three options (move only E4.13; move all of E4; move nothing) and the operator chose all of E4.

- **Epic 4 leaves this package:** all 28 cards (E4.1 to E4.12, E4.13a to E4.13n, E4.13, E4.MC); none was started. They are `../stc-47-intake.md` item 9, with the 26 scout plans of `artifacts/epic_4/scout/`. DoD rows 7 to 12 and gate G-E4 leave with them. The two operator rulings that waited inside the import (E4.13l, E4.13n) go with it.
- **Starfinder stops at `6896a61271`** (the lead's choice of the place, as asked): E6.1 to E6.3 complete; E6.4 closed at 192 `ok` census rows with 17 open; E6.5 (skill ranks, 10 rows) not started. The 27 open rows and E6.5 are `../stc-47-intake.md` item 10. Why this place: E6.4's lane was idle after attempt 6, the tree was clean, and every landed pick has its test. DoD row 14 and G-E6 now read "the census prints no more than the 27 named rows".
- **What stays:** E3.MC, E8.MC, E6.MC (a merge check of what landed), then closure E7.1 to E7.5. E7.1 no longer waits for E4.MC.
- **What the release does not do** (for the release notes): a PCGen import can still end in "Import failed"; an imported sheet does not agree with PCGen on every value (10,735 differences at E3.16; the comparison still only goes down); Adventurer's Armory 2, Melee Tactics Toolbox and Drizzt are not in.
- **Next:** the operator starts STC-46 and STC-47 beside each other. Both change Pathfinder files; the order of the folder move is a question in `../stc-46-intake.md`.

**Lead note to §15, 2026-12-05:** card E6.10 (found by E3.MC in r13: gate stage `sf-sheet-rules-check` is red since E6.4's attempt 6 wrote 2 Starfinder rule files the converter does not write) STAYS in this package. It is a red gate stage on work that landed, not "the remaining work" of Starfinder; closure cannot pass with it. It joins `DATA_CARDS`. The operator may overrule: revert the 2 files instead (then 8 census rows open again).

## §12 — Defaults, each with what settles it

| ID | Default | The alternative not taken | Settled by |
|---|---|---|---|
| D-1 | The import leaves out the element the engine refuses, lists it, and tries again | Save a character that does not compute. Not taken: `load_saved_character_and_weapon_copies_at_root`, `recompute_character_at_root` and `mutate_saved_character_gated_at_root` assume every saved character computes | the operator, at any time before E4.4 |
| D-2 | A saved character with a removed switch on loads; its picks stay; the sheet shows it over the maximum | Add the missing amount as a grant on load. Not taken: it writes a note the player did not write | the operator, before E2.8 |
| D-3 | `IgnoreSlotLimits` and `IgnoreEncumbrance` stay | Turn them into adds | the operator, before E2.8 |
| D-4 | The test reads PCGen's text export; a PDF is kept beside it | Read numbers out of the PDF. Not taken: a PDF read can be wrong in silence | E1.1's receipt |
| D-5 | Each `codex-rule` row is put to the operator once at E1.7; until the reply it counts as a difference | Keep them as passes | the operator's reply |
| D-6 | The report holds error lines and versions only; the user sees the exact text; one report per import; cut with "and N more" under 8 KB | Send the file. Not taken: it holds the player's own text | the operator, before E4.5 |
| D-7 | Drizzt: the 3rd edition printing, converted to Pathfinder 1e by the nearest class and feat of the same name | A fan Pathfinder build | the operator, before E1.5 |
| D-8 | The bug report form keeps plain text boxes | The editor there too | the operator, before E5.4 |
| D-9 | AA2's record under a third-party copyright line is left out and named in the book's licence file | Bring it in | the operator, before E4.11 |
| D-10 | The Starfinder count override is an add of the Pathfinder shape | A switch | the operator, before E6.4 |
| D-11 | Cyberpunk RED Lifepath and STATs are creation facts, not gaps | Make them editable | the operator, before E6.6 |
| D-12 | No planned operator stop | A stop after Run A | the 7-day rule and the 1.5 rule (`workflow-instruction.md §12.2`) |
| D-13 | Discard's question has a Cancel | Yes and No only | the operator, before E3.1 |
| D-14 | Only an identical container joins a stack (same record, same name, same state) | Join by record only | the operator, before E3.2 |
| D-15 | Levels come from a seeded generator, and the seed is in `builds.tsv` | A new roll per run. Not taken: a test must repeat | E1.3's receipt |
| D-17 | "without a need to show divinity" = the Spells tab does not group or label spells as arcane or divine | A divine/arcane split | the operator, before E8.3 |
| D-18 | A prepared caster with no spellbook (Cleric, Druid) is shown as the Wizard kind without a spellbook: per-day numbers and tick boxes, no cap | Cap them | the operator, before E8.4 |
| D-19 | Tick boxes: one box per spell per day at each level, printed in a row beside the level | A box beside each spell | the operator, at the first printed page |
| D-20 | (LEAD, 2026-12-03, E8.2) The Domain filter: for a class that has domains, the drop-down lists every domain the offered spell records name. It does not need the character's own domains (no domain picker exists) | Wait for a domain picker. Not taken: it is a new feature outside `§11a` | the operator, at any time |
| D-21 | **OVERRULED by the operator, 2026-12-03: *"Do not defer politics."*** (the lead reads "politics" as "psionics": it is the one deferral the lead had just reported). Psionic powers ARE shown on the spell surfaces in this package: card E8.10. The lead's default had been to defer them as P-7 | — | ruled |
| D-22 | (LEAD, 2026-12-03, E8.7, E8.8) Where our data and the pinned data state no per-level spellbook number for a class, the class keeps the borrowed wizard rule and the census marks it `borrowed`. The bestiary racial-caster classes stay in scope | Rule them out of the roster | the operator, at any time |
| D-23 | E3.4 closes on the 29 census rules it settled (`9bcdcec998`); its other 39 rules are the whole population of cards E3.11 (10), E3.12 (3 bow + 2 mythic; gate `hub` added) and E3.13 (24), which E3.MC waits for. The 2 mythic rows stay in scope: E3.12 applies them where a character can hold the mythic feat, and proves by command any row no character can hold (a count by mechanism, not an exemption) | Dispatch E3.4 a third time with `hub`. Not taken: the remainder already has owner cards with the right gates, and one card would hold `hub` for 39 rules | the operator, before E3.MC (lead default, 2026-12-04) |
| D-24 | The 1.5 rule fired on E4.13 (run-plan figure 0 discovered cards; E1.7 found 14 cards, 77 mechanisms, 9945 rows). Re-measured 2026-12-04: Run C 38.5 h, and it passes 7 days at 108 E4.13 cards (`python3 -I artifacts/epic_0/e0.p/project_runs.py`). The lead holds every Run C card (E4.*, E6.2 on) until the operator replies; Runs A and B go on, because no figure of theirs moved | Stop all dispatch. Not taken: the figure sizes Run C only, and no Run C card is ready before E2.MC and E3.MC | CLOSED 2026-12-04: the operator replied "1.  go one with all 14"; the hold on Run C is lifted and all 14 E4.13 cards stay in STC-45 |
| D-25 | E2.4's four sites left (receipt `artifacts/epic_2/E2.4_cycle_receipt.md`). (1) Resonant Power goes into E2.9's acceptance. (2) Vow Monk is new card E2.11 (converter and `data/`, token `data`), which also removes `UNREACHABLE_CARDS`. (3) and (4): a gate on a fact the character does not carry (alignment, deity alignment, a companion's race) is open to pick and prints as a rule; the census counts it `printed rule`. Reason: the app is a paper sheet generator that prints the rule and does not simulate (standing operator rule 2026-09-07); SD-43 E3.34 allowed "or ruled a printed rule". E2.4 closes on (3), (4) and the two renamed owners | New cards for alignment and deity on the character, deity alignments in 459 records, and a companion record. Not taken: three new saved shapes that no intake item asks for | the operator may overrule: then the two sites get cards in STC-47 or here |
| D-26 | E2.4 closes on 5 of its 6 sites (attempt 2, `3075f3658e`: 2 fixed, 1 printed rule, 2 with named owners E2.9 and E2.11). The sixth, Companion Andoren Falconry, has an open gate now but no grant: the converter reads `FOLLOWER:` rows for Starfinder only. E2.11 takes it (it already holds the converter and `data/`), and removes the census list, where one entry still says `E2.4` | A third E2.4 attempt for a one-line rename and a 25-minute census. Not taken: E2.11 deletes that list | E2.11's acceptance (0 `unreachable` rows) |
| D-27 | Engine lane order: E2.9 – E2.12 run before E2.8. E2.8 waits on E8.3 (spells lane), which waits on E3.6 (gear lane); E2.9 – E2.12 do not use E2.8's work (the map in `epic-breakdown.md §0`: adds and repeats are two chains, serial only because they share files). Board: E2.9 depends on E2.7; E2.8 on E2.12, E5.4, E8.3; E2.MC on E2.8 | Leave the engine lane idle until E8.3 closes | none needed; the order is the lead's |
| D-28 | E2.12 closes on what it built (known-count rule: engine 10 of 10 classes, hub 6 of 10; `de48cb1b1a`). E2.13 is re-scoped to Psychic Detective by the Investigator archetype path (the oracle gives the class no hit die, BAB or saves of its own, so a single-class chassis would be made-up numbers). The three other host-only classes (Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane): monster or creature-kit classes) are an operator question, per D-22 | Keep E2.13 as written. Not taken: it breaks the no-stub doctrine | CLOSED 2026-12-05: the operator replied "3.  Move to stc-47.  We do want characters to play monster classes but it isn't a priority". The three classes are `forward-scope-register.md` P-8 and `../stc-47-intake.md` item 8 |
| D-29 | E3.13 closes on 8 of its 9 `no weapon row` rows (`790dfa09ce`). The ninth, Hand of the Acolyte, needs a thrown line on a held weapon, which is E3.14's whole card; the row goes into E3.14's acceptance. E8.4's Gate column is `sheet` (the lead's board error: the card edits `CharacterSheet.tsx`; it declined 3 times in r5). E3.MC also depends on E3.16 (the last found gear card) | Run E3.14 first and E3.13 a third time | E3.14's acceptance |
| D-30 | E8.5's Gate column is `sheet` (it adds an Items section to the Spells tab in `CharacterSheet.tsx`; it declined 3 times in r11; the lead's board error, second of its kind after E8.4). E8.6 stays without it: it writes `print/blocks/spells.rs`. New card E8.11 owns the two gaps E2.13 left for a granted casting class; E8.MC depends on it | Leave the gaps in E2.13's Does not cover | E8.11's acceptance |
| D-31 | After r12 (lead, 2026-12-05). (a) E3.17 and E8.12 say "the `data` token" in their card text, and the board has no such Gate value: both join `DATA_CARDS` in `artifacts/cycle_0/gen_workflow.py`, the same way as E2.11 (D-25). (b) E6.4 is `partial` after 3 attempts with 65 census rows left; 44 of the 60 `never offered` rows are traced to no class, race, theme or archetype. Default: E6.4 runs again. A record that is not a player's choice (a helper record, a template) is a census instrument error: the census gets a state for it only with a command that proves no record of the package grants it, the count is in the receipt, and no row is dropped without that proof. A record that some class, race, theme or archetype grants must be pickable. | The operator may overrule (b): say that the 44 rows must be offered. |
| D-32 | After r14 (lead, 2026-12-06). E7.4 returned `blocked-escalated`: `graphify-out/` is gitignored and exists only in the lead checkout (`git check-ignore graphify-out`), which this run must not write in; a copy in a lane tree re-detects 126519 of 137984 files as new (the E7.4 receipt), so an update there is a full extraction (the 2026-12-03 build: 34,054,745 tokens, `graphify-out/cost.json`). Default: the 2026-11-17 operator disposition, as at the SD-42 and STC-44 closures (`stc-44-test-and-package-hygiene/artifacts/epic_5/E5.3_cycle_receipt.md`): the failure receipt is filed, the graph stays as it is, closure continues. E7.4's acceptance is amended to: the graphify gate ran last on a clean tree at `origin/tranche-45`, its receipt is in `receipts.md`, and the receipt names the SHA the graph really indexes. The graph refresh is a forward item (`forward-scope-register.md` P-11): it runs in the lead checkout after the merge to `develop`. | The operator may overrule: run the graphify skill's `--update` in `/home/ubuntu/workspace/repos/codex` after `git pull` on `develop`. **OPERATOR, 2026-12-06: "I think we can defer graphify updates until after stc47 or 48". The default stands; the refresh waits until after STC-47 or STC-48.** |
| D-16 | Iterative attacks print the rule (base attack bonus steps). Haste, two-weapon and natural attacks are built only if the difference table names them | Build all | E1.7's table |

## §13 — Standing rules that bind this package

- The corpus is never regenerated; `data/` is edited in place by a script from a committed map file (STC-44 D-15, D-22).
- No new file, test, function, string or data value names a package or reads a path under `docs/stc/` (`scripts/package_name_guard.py`).
- The PCGen oracle is read only through `$PCGEN_REPO_DIR` and `$PCGEN_CORPUS_ROOT`.
- PCGen code and data are never in a live path of the app.
- Every number the player reads is an engine explanation row; the frontend does not re-derive a rules number.
- Print the rule; do not simulate play.
- The lead merges `tranche-45 → develop`; the operator gates `develop → test` and `test → main`.

## §14 — Corrections to the intake, from the reference pass (LEAD, 2026-12-03)

Four read-only agents checked the intake against the code at `dbf1b52b66`. Nothing was run. `intake.md` is
corrected in the same commit as this file.

| Intake said | What the code shows | Where |
|---|---|---|
| The census test checks the SD-43 kanban rows | That check was removed (commit `c5b690718e`). Only the three strings of `UNREACHABLE_CARDS` name cards | `src/rules_core/ability_budget.rs:2596-2600` |
| Olaf's 9 worn items are their own defect | The message shows only together with another refusal (here the Skald spells). Not confirmed by a run; E4.3 proves it | `apps/desktop/src-tauri/src/pf1_adapter.rs:813-821` |
| The six Skald spells are in our per-book spell lists, so the fix is a lookup | Those rows carry no class. They cannot say the Bard gets the spell. The class lists must be built (E0.6, E4.1) | `data/rules_tables/*/spell_list/SPELL_LIST.json` |
| The Darkwood Buckler is an import name problem | Our record's `name` is "Light Wooden Shield (Base)". It is a wrong data row (E4.7) | `data/rules_tables/crb` arms and armour table |
| Potions lose their name in the import | Our record's `name` is "Potion" (E4.7) | the magic items table |
| The ioun stones are in our data and not matched | The Pink Rhomboid should match by reading. The Mulberry Pentacle is not in our data at all | `grep -rli mulberry data/sheet_rules` prints nothing |
| Weapons need their numbers shown | The total to-hit is computed and printed, and not on the tab. Iterative attacks do not exist. Dexterity to damage does not exist. Keen is not found | `apps/desktop/src/characterHub/weaponsTabModel.ts:40-75`; `src/rules_core/pilot_compute/damage_total.rs:417` |
| The importer is `pcgen_import/` | It is `crates/codex-ingest/src/pcg_import/` | — |
| 38 book folders | 37; the 38th entry is the marker file `GENERATED` | `ls -d data/sheet_rules/*/ \| grep -v '/_' \| awk 'END{print NR}'` |
| Two books come in by running the ingest | The pipeline's population is the frozen `docs/work-inventory.json`; its producer is deleted; Player Companion has no licence row (E4.10) | `docs/work-inventory.FROZEN.md`; `docs/governance/license-matrix.md` |
| Removing the two switches is a deletion | A saved `ledger.json` holds the flag by name and would stop loading (E2.8) | `apps/desktop/src-tauri/src/character_ledger.rs:114`, `:152-153` |
| Intake 2a: police the spellbook size | Refined by the operator the same day (§11a): the "add" way is capped by `book_limit`; the "copy" way is not | `apps/desktop/src-tauri/src/character_ledger.rs:296-297` |
| The grant's reason prints | It prints in the Custom block, not on the math sheet (E2.7) | `apps/desktop/src-tauri/src/print/blocks/extras.rs:32`; `math.rs:11-31` |
