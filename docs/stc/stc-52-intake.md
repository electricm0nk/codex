# STC-52 intake

Items for the requirements intake of the STC-52 package. The operator opened the intake on 2026-12-29. Nothing here is
built yet. Open questions are marked **OPEN**. The package folder and the branch `tranche-52` are made at package
build, not here.

## Goal (operator, 2026-12-29)

- **End date.** *"we finish STC-52 no later than early Sunday morning on Jan 3rd. At that point we will start STC-53
  which I expect to be a longer run."* The date is Sunday 2027-01-03.
- **First.** *"fix any lingering display, or usability issues that impact pathfinder 1st ed."*
- **Second.** *"really build planning information and or automation before we tackle the rest of the books. We have
  unwired game systems where we prepped the data. We also have a plan to move even the existing core into the pack
  system. I want to get to a place where each game system can be worked on independently."*

- **Expanded (operator, 2026-12-29).** *"i want to move as rapidly as possible to get to the game system
  compartmentalization. I recognize that pathfinder 1e is a huge system with tons of books. Part of the migration to
  the pack system is to identify achieve a state where we can even run concurrent sessions there. And then we want to
  build a plan that let's us do 6 day long sessions. They run all week while i'm at work, then i get a day to package
  and start the next run."*
  The lead's reading: (a) the split into game systems comes as fast as possible; (b) Pathfinder first edition itself
  is cut into parts that several sessions can work on at the same time; (c) the rhythm after STC-52 is a run of 6
  days and 1 day for the operator to close it and start the next.

The lead's reading, to be confirmed item by item: STC-52 is a short package. It fixes Pathfinder first edition screen
and print problems. It makes the plan and the tools for the long run of STC-53. It does not wire a new game system
into the app.

The base (operator, 2026-12-29): the intake starts from the latest STC-51 code. A second refresh follows when the
STC-51 run is complete. The STC-51 session answers status questions (local session id
`cd46888a-aa2d-4e66-b6b8-651707999248`).

## Rulings that stand (operator; not asked again)

- A name that PCGen ships unflagged is OK, also when another book flags the same word (R1, 2026-12-25).
- A name that PCGen flags is hidden in its own record only (2026-12-26).
- Private-deal books stay out of the public repo (R4).
- No brand names of other publishers in new public work. Pathfinder and Starfinder are OK (2026-12-05).
- `starfinder` and `pathfinder_2e` are skipped in the PCGen system conversion.
- Codex is always free. A paid service needs the operator's explicit yes (2026-12-05).

## Rulings of this intake

1. **The plan, plus the first real cut (operator, 2026-12-29: "1"; item 1).** The lead offered: (1) STC-52 writes the
   plan and builds the tool that says which files belong to which game system and to which part of Pathfinder first
   edition, with a check that stops a session that writes outside its part; (2) the plan only; (3) the plan, the cut,
   and one small system as a pack in the app. The operator picked 1. STC-52 wires no new game system into the app.
   The aim: STC-53 starts with several sessions on its first day. How hard the cut is: not known at this ruling; a
   read-only scout reads the code for it (started 2026-12-29).
2. **The three books with a permission sentence stay out (operator, 2026-12-29: "keep them out"; item 2).**
   `35e_itck`, `3e_hallowedmight` and `modern_moderndispatch075` are private-deal books. Each `.pcc` says that names
   of the book are used in PCGen with the permission of their owner (lines 25, 21 and 31; read in the pinned PCGen
   data at `PCGEN_ORACLE_SHA` of `scripts/pcgen-oracle-pin.env`). The permission was given to PCGen, and the books do
   not mark which names are meant. `35e_forgedmagic` stays held too: it needs a private-deal book.
3. **No private-deal books now (operator, 2026-12-29: "no more private books right now"; item 3).** The private repo
   is not built in STC-52. The 69 rows of the `*-private-repo.tsv` lists and the 3 books of ruling 2 wait. No date.
4. **The pack system is the way to many sessions (operator, 2026-12-29).** *"I want the pack system to be properly
   compartentalized and well documented so that we can start doing multiple concurrent cloud sessions that can build
   independently instead of depending on hermes. When that is true it doesn't matter how much slower it is because
   we can do so many at once."* The lead's reading, for the package: (a) a part of the repo can be built and checked
   alone, in a cloud session, with no need for the host (`hermes`); (b) the documents say how, well enough that a
   fresh cloud session can start from them; (c) speed of one session does not count, the number of sessions does.
   This sets what "the first cut" of ruling 1 must reach.
5. **The Windows installer stays unsigned (operator, 2026-12-29: "stay unsigned"; item 4).** The lead offered: (1)
   stay unsigned in STC-52; (2) plan the Microsoft Store path; (3) pay for Microsoft's signing service. The operator
   picked 1. No money is spent. Facts looked up on 2026-12-29 (Microsoft's pages on code signing options and on
   Store distribution): a signature alone does not remove the first-download warning; Microsoft signs for free only
   an MSIX package in its Store; its signing service costs about 10 US dollars a month (an estimate from its page)
   and takes single persons only from the USA and Canada. Not looked up: the Store sign-up fee, and a cheaper
   certificate for open-source projects.
6. **Pack sameness levels 2 and 3 and the engine split go into the STC-52 plan and are built in STC-53 (operator,
   2026-12-29: "option 1"; item 5, rows 5.1 to 5.4).** The lead offered: (1) STC-52 designs them as one piece with
   the split by game system, no screen code this week; (2) build level 2 in STC-52; (3) leave them out of both. The
   operator picked 1.

### Under discussion, not ruled: what a pack carries

Operator, 2026-12-29: *"I'm of the opinion that the packs should come to some degree with their own plan for rending
character sheets, both on screen and in physical print. They might also need to include customer logic on the
character build. We are collaborating here though, so don't take that as an order - let's talk"*

The talk so far (2026-12-29):

- The lead: rules as data exist twice today. Pathfinder has the sheet rules (`data/sheet_rules`, read by
  `src/rules_core/sheet_rule.rs`), with much hand-written code beside them. Packs have formulas and a sheet layout as
  data (`crates/formula-sheet`, `docs/architecture/rule-packs.md`), small and separate. The question for the plan:
  which of the two becomes the one language. The lead's first pick: grow the pack language. A rule the lead would
  keep in every case: the data describes logic; a pack never holds a program.
- The operator on the lead's claim that most parked systems are alike: *"i worry that your sample size for D20s is
  too small to say they are all similar"*. And: the likeness comes from one common ancestor of the 1970s; the
  existing pack repo and a second planned pack repo are for very different games. So likeness is measured, not
  assumed, and the measure must hold a game that is not of that family.
- The operator's idea: *"Could we implement a system that allows the 'code' to be data formated very specifically so
  that our code could read it to render and print?"* The lead: yes, and it is what both languages above are.

7. **Count first, then pick the one language (operator, 2026-12-29: "1").** The first job of STC-52: take a small
   Pathfinder book, a parked system, and a game that is not of that family, and list every rule the pack language
   cannot say today. The lead's estimate: about one day. The pick between the two languages is made with that list.
8. **The rest of what STC-51 pushes forward is sorted by the two goals (operator, 2026-12-29: "1"; item 5).** A row
   joins STC-52 only if a Pathfinder player sees it, or if it helps sessions run alone. Every other row goes on the
   STC-53 list. The lead sorts each row (item 5, column "Where"); the operator corrects the sort.
9. **The STC-50 intake leftovers are cleaned up, the history stays (operator, 2026-12-29: "1"; item 6).** The lead:
   saved the one unsaved file of the old worktree (`docs/retro/events/stc50-intake.jsonl`) into this branch; removed
   the worktree `.worktrees/stc50-intake`; deleted the branch `docs/stc50-intake` locally and on `origin` (it was an
   ancestor of this branch: `git merge-base --is-ancestor origin/docs/stc50-intake HEAD`); put a note at the top of
   `docs/stc/stc-50-system-lanes-handoff.md` that the work is done. The handoff file stays, because three documents
   under `docs/stc/system-lanes/` point to it (`git grep -l 'stc-50-system-lanes-handoff'`).
10. **The run record is one file per package with a strict player part (operator, 2026-12-29: "1"; item 8).** The
    lead offered: (1) keep `release-notes.md` per package and fix one part in it, "What changed for a player", in a
    form a program can read (what changed, which game system, since which build), made a must at the close by the
    template and the skills; (2) one running list for the whole repo; (3) both, the list built by a tool. The
    operator picked 1. A tool that builds one list from the files can follow later with no loss.
11. **The Pathfinder problems come from the operator's own test (operator, 2026-12-29: "1. i will do this when the
    STC-51 run merges to alpha").** The operator tests the alpha that holds STC-51 and names each problem here, or
    files a card (project `CODEX`, tag `STC-52-intake`). The lead adds one row per problem to the table below. No
    agent searches the screens for problems.
12. **If Sunday is at risk, the fixes stay and the planning goes (operator, 2026-12-29).** *"if it's starting to look
    like we can't get it done by Sunday, we keep the STC-51 bugs and kick all the planning to the next sprint"*
    The lead's reading: the order of what gives way is fixed. The Pathfinder fixes found on the STC-51 alpha (first
    goal, ruling 11) are kept. The count, the plan, the first cut, the cloud try-out and the run record (rulings 1,
    4, 6, 7, 10) move to STC-53 as a whole. The package build names the day and the test on which the lead makes
    that call, so it is not made too late.
13. **A caster that prepares from its whole class list gets a clear message, and chooses on the sheet (operator,
    2027-01-01: "1"; problem P3).** At creation the Spells button says plainly that this class can prepare any spell
    on its list and that there is nothing to choose now. The player marks the spells for the day on the character
    sheet. No picker at creation for this kind. The package first finds what the sheet lets such a character do
    today; the lead did not check it. The ruling of 2026-10-11 (no picker for this kind) stands; this ruling adds
    the clear message and the choice on the sheet. The hand-written list of these classes is a known weak point
    (a class from a new book is not on it); the package decides if the fix replaces it.
    **Changed by the operator on 2027-01-01, the same day:** no picker for the day in the app. Verbatim: *"in the
    character sheet print out you provided checkboxes to spells per day by per level. The intention was to show each
    known spell with checkboxes that a user could fill in by pencil if they are known that day. In the UI we should
    list all the known spells along with their descriptions - we don't need a for-the-day-picker, the checkboxes on
    the printed sheet will do that"*. So:
    - **In the app:** the character's Spells view lists every known spell with its description. Nothing is marked
      for the day in the app.
    - **On the printed sheet:** each known spell has its own checkboxes, which the player fills in by pencil for the
      day. Today the print has checkboxes for the spells per day of each level, not for each spell (the operator's
      words; the lead did not open a print). This is problem P4.
    - The lead's reading, not the operator's words: for a caster that prepares from its whole class list, "known"
      is every spell of the class list at the spell levels the character can cast. That list is long. The package
      measures how long for a druid before it fixes the layout of the print.
    - The clear message at creation stays.

## Items

| # | Item | Question for the operator | State |
|---|---|---|---|
| 1 | Other game systems in the app | Does STC-52 teach the app one of these systems, and which one first? | Ruled: ruling 1. No system is wired. The plan and the first cut. |
| 2 | Four held books | In or out, per book, after the operator reads each permission sentence | Ruled: ruling 2. All four stay out. |
| 3 | The private repo for the private-deal books | Build it in STC-52 or later? | Ruled: ruling 3. Later, no date. |
| 4 | Windows signing | Stay unsigned, try another free path, or pay? | Ruled: ruling 5. Unsigned. |
| 5 | What STC-51 pushes forward | Which of these join STC-52? Not final until STC-51 closes. | Ruled: rulings 6 and 8. Sorted below; read again when STC-51 closes. |
| 6 | Old leftovers of the STC-50 intake | Delete the branch and worktree? What happens to the handoff file? | Ruled and done: ruling 9. |
| 7 | CODEX-368: refresh the public website for gamers | In STC-52, or its own work in the website repo? | Closed: done already (operator, 2026-12-29). Another session updates the public site. |
| 8 | A fixed form for the record of a run, so that the agent of the public site reads it and works from it | Which form? | Ruled: ruling 10. |

### Item 1: other game systems

- The data: 207 book folders in 10 systems under `data/pcgen-systems/<system>/corpus/<book id>/`
  (`git ls-files data/pcgen-systems | awk -F/ '{print $3"/"$5}' | sort -u | wc -l`). Per system
  (`for s in data/pcgen-systems/*/; do echo "$(ls $s/corpus | wc -l) $s"; done`): 35e 82, 3e 68, modern 42,
  deadlands 5, 5e 2, darwins_world_2 2, sidewinder 2, spycraft 2, gaslight 1, sagaborn_rpg 1.
- It is data only. No engine, sheet or app code reads it
  (`git grep -n pcgen-systems -- apps crates .github scripts/verify.sh` prints nothing). Source:
  `docs/stc/system-lanes/README.md`.
- Every book's check is green or yellow, none red. A green check proves the records were written and counted. It
  does not prove that a rules engine can compute a character from them (AGENTS.md rule 7).
- Related rulings: STC-50 intake ruling 3 (books as real packs that the app loads: "a later package") and ruling 6
  (every pack acts like core).

### Item 2: four held books

Source: `docs/stc/system-lanes/more-books-receipt.md` M3 and the `<S>-status.md` rows
(`grep -h '^| <id> ' docs/stc/system-lanes/*-status.md`).

| Book | Why held |
|---|---|
| `35e_itck` | Its own permission sentence, line 25 of its `.pcc`: proper names used with the author's permission |
| `3e_hallowedmight` | Its own permission sentence, line 21 of its `.pcc`, the same shape |
| `modern_moderndispatch075` | Its own permission sentence, line 31 of its `.pcc`; it also needs the held book `modern_blood_and_secrets` |
| `35e_forgedmagic` | It needs `35e_playersguidetoarcanis`, a private-deal book (`ISLICENSED:YES`). It follows item 3. |

The lead shows each sentence to the operator in plain words when this item comes up.

### Item 3: the private repo

- 69 private-deal books: 35e 49, 3e 9, modern 10, fantasy_craft 1
  (`for S in 35e 3e modern fantasy_craft; do awk 'NR>3' docs/stc/system-lanes/$S-private-repo.tsv | wc -l; done`).
- None of them is written anywhere. The private repo does not exist.
- Nothing reads these books until item 1 gives their system an engine.

### Item 4: Windows signing

- SignPath refused the project (operator, in the STC-52 intake brief of 2026-12-29: they want more community
  adoption first). The Windows installer is unsigned.
- Not looked up yet: the other free paths and the price of the paid ones.

### Item 5: what STC-51 pushes forward

Not final until STC-51 closes. The package build reads the sources again.
Read on 2026-12-29 with `origin/tranche-51` at `b8112a857e6` merged into this branch. A second refresh follows when
the STC-51 run is complete (operator, 2026-12-29).

From `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json`, key `later_package`, and
`docs/stc/stc-51-ui-testing-fixes/forward-scope-register.md`, "Candidates":

| # | What | Where (lead's sort, ruling 8) |
|---|---|---|
| 5.1 | Pack sameness level 2: one save store and one set of commands for core and rule-pack characters | plan in STC-52, build in STC-53 (ruling 6) |
| 5.2 | Pack sameness level 3: one build screen, one sheet view, one print path | plan in STC-52, build in STC-53 (ruling 6) |
| 5.3 | The engine split: rule-pack characters are computed by another engine | plan in STC-52, build in STC-53 (ruling 6) |
| 5.4 | Campaigns hold only core characters (likely, not proven) | plan in STC-52, build in STC-53 (ruling 6) |
| 5.5 | A portrait for a rule-pack character | STC-53 list: pack screen work, goes with 5.1 to 5.4 |
| 5.6 | The rest of the sync commands off the main thread | STC-53 list; joins STC-52 only if the operator's testing shows a slow action |
| 5.7 | Re-export of the committed characters with the new export keys | STC-53 list: a long run, no player sees it |
| 5.8 | A record for the gnome knowledge choice | **STC-52**: a Pathfinder player sees it |
| 5.9 | Do the two other built-in rule systems count as packs under ruling 1 of STC-51? | **STC-52**, as a question the plan answers |
| 5.10 | The save guard for skill and school chooser feats; a wider feat pick list (STC-51 `decisions.md` D-19) | **STC-52**: a Pathfinder player sees it |
| 5.11 | CODEX-193: frozen-book class features that are `.MOD` rescues | STC-53 list: converter work |
| 5.12 | CODEX-101: monster, kit and racial-hit-dice classes past the first three | STC-53 list: new content |
| 5.13 | CODEX-178: the Python script tests run in no gate | **STC-52**: a session that runs alone needs its checks in a gate |
| 5.14 | The other open STC-50 todo cards (`project: CODEX tag: STC-50-todo #Unresolved`) | sorted card by card at package build, by the same rule; STC-53 list where the rule does not put it in |
| 5.15 | STC-50 retrospective section 8: join recipe, one pull request per package, card Done at merge, split the root slow tier | **STC-52**: they help sessions run alone |

- YouTrack `project: CODEX tag: next-package-intake`, read 2026-12-29: 4 cards. CODEX-150 and CODEX-135 are `Done`
  (STC-51 took them). CODEX-193 and CODEX-101 are open.
- Cards found during STC-51 (`progress.md`, section "Discovered"): CODEX-472 to CODEX-507. All are planned as
  STC-51 cards except CODEX-473 (retrospective item, not a package item) and CODEX-501 (docs only). None is pushed
  to STC-52 as of 2026-12-29. Read again when STC-51 closes.

### Item 6: old leftovers

- Branch `docs/stc50-intake` (local and `origin`) is fully in this branch
  (`git merge-base --is-ancestor origin/docs/stc50-intake HEAD` exits 0). Its worktree:
  `.worktrees/stc50-intake`.
- `docs/stc/stc-50-system-lanes-handoff.md` describes the cloud lanes as work to do. That work is done
  (`docs/stc/system-lanes/README.md`). Its "next steps" are out of date.

### Item 7: CODEX-368

- Found by the query `project: CODEX tag: STC-52-intake` on 2026-12-29: one card, CODEX-368, "STC-52 intake: refresh
  the public website for gamers", state `Done`, made 2026-12-23.
- The public site lives in another repo (`electricm0nk/codex-web`), not here.

### Item 8: a run record that the public site's agent can read

- Operator, 2026-12-29: *"one thing we do need to start doing is formalizing how we log our runs so that an agent
  updating the public site can just read that and go. That's probably as much updating the STC templates and skills
  as anything else"*
- What exists: each package writes `release-notes.md` at its close, with a section "User-Visible Changes" (for
  example `docs/stc/stc-50-remaining-pf-books-in-lanes/release-notes.md`). 30 of 42 package folders hold one
  (`ls docs/stc/*/release-notes.md | wc -l`, `ls -d docs/stc/stc-*/ | wc -l`). The repo has no single change list
  over all packages (`ls CHANGELOG* docs/CHANGELOG*` finds none).
- The templates and skills are outside this repo (`~/.claude/skills/stc-bundle-authoring`,
  `~/.claude/skills/stc-codex-overlay`). A change there needs its own write permission at package build.

## Pathfinder first edition problems found in testing (first goal)

One row per problem: what the operator saw, where (screen, character, book), and what is expected (ruling 11).

| # | Screen | What was seen | What is expected | Card |
|---|---|---|---|---|
| P1 | The new-character form (`apps/desktop/src/characterHub/CreateCharacterForm.tsx`) | Under the Create Character button: many error lines about a monster race that is withheld | The player does not see these lines | none yet |
| P2 | The new-character form | The Create Character button does not take the player to the main character editor screen | The button opens the main character editor screen for the new character | none yet |
| P3 | The Spells button, new druid | The list of spells to choose is empty | The druid's spells are listed and the player can choose | none yet |
| P4 | The printed character sheet, spells part | Checkboxes for the spells per day of each level, not for each spell | Each known spell is listed with its own checkboxes, to fill in by pencil for the day (ruling 13) | none yet |
| P5 | The Spells view of a character in the app | Not tested by the lead; for a druid the list at creation was empty (P3) | Every known spell is listed with its description (ruling 13) | none yet |
| P6 | The import of a `.pcg` file; the druid sample | The file holds the nature bond "animal companion" and no companion. Codex added a wolf | No companion is added. The companion stays open, and the player can add one | CODEX-574 |

Operator, 2027-01-01, on the alpha `alpha-v0.51.210-7a18d86b`, verbatim: *"I created a druid. 1. there are a ton of
errors under the create character button about monster race withheld. We don't need to see that. 2. create character
button should take you to the main character editor screen. 3. The spells button lists no spells to choose"*

Operator, 2027-01-02, after the package run, verbatim: *"one more bug - a druid was imported without an animal
comanion. Codex added a wolf instead of leaving it open to be added. This happened on the import of"* the druid
sample. The lead's read, from a word search only: the app falls back to a fixed default species when none is
selected (`pilot_compute::ground_selected_companion_or_default`). It is card CODEX-574 of STC-52 (package decision D-49).

Not known at intake; the card that fixes each row finds it first by a repeat of the steps: the druid's race, level
and books; where the button takes the player today (P2); which Spells button and which screen (P3). The file named
in P1 is where the lead's search found the word "withheld" in the form
(`grep -rli withheld apps/desktop/src/characterHub`); the lead did not open the app.

### A druid sample from the operator (2027-01-01)

The operator put a new PCGen character file in the outbox for tests of druids: *"You can use this for testing
druids."* It is in `$HOME/workspace/outbox/codex/samples/`, the newest `.pcg` file there
(`ls -t "$HOME"/workspace/outbox/codex/samples/*.pcg | head -1`). The name of the character stays out of this repo,
as in the STC-51 intake.

Read from the file by the lead (`grep -a -E '^(CLASS:|RACE:|ALIGN|CAMPAIGN:)' <file>`): druid, class level 11; race
undine; alignment CN; one book set plus a campaign of the operator's own. The file holds 3 `SPELLNAME:` lines
(`grep -a -c '^SPELLNAME:' <file>`). The folder holds no PCGen export (`.txt`) for this character, so there is no
PCGen sheet to compare with yet. The lead did not import the file into the app.

Use: the cards for P3, P4 and P5 take this character as their test case (import, the Spells view, the print).

### P3, the lead's read (2027-01-01, asked by the operator)

Operator, 2027-01-01: he suspects the druid problem is the same for every caster of that kind, and asked for a read
of the class rules on d20pfsrd.com. A fetch agent read seven class pages there (druid, cleric, wizard, sorcerer,
bard, ranger, arcanist); the quotes are in the session, not in this file.

The rules have three kinds of caster, not one:

| Kind | Classes read | What the player chooses | When |
|---|---|---|---|
| Prepares from the whole class list | druid, cleric, ranger (from class level 4) | nothing to learn; each day, which spells fill the slots | each day |
| Prepares from a book | wizard, arcanist | the spells in the book (3 plus the ability modifier at level 1, 2 per level after), then each day which to prepare | at creation, at each level, each day |
| Casts from spells known, no preparation | sorcerer, bard | the spells known (4 of level 0 and 2 of level 1 at level 1) | at creation, at each level |

What the app does today, read from the code, not from the screen:

- `apps/desktop/src/characterHub/spellDialogModel.ts` gives a picker only to a class with a spells-known count or a
  book size. A class that prepares from its whole list gets no picker, only one sentence ("... knows every spell on
  its list") and its spells per day. The file's own comment names an operator ruling of 2026-10-11 for this.
- So the empty list the operator saw is what the code means to do for a druid. The operator's suspicion is right in
  this form: every class of the first kind gets the same empty picker. The code holds them as a list written by hand:
  `grep -n WHOLE_LIST_CASTERS apps/desktop/src/characterHub/spellDialogModel.ts` (7 class names). A class of that kind
  from a new book is not on the list.
- A sorcerer and a wizard are the other two kinds and have a picker in this code. The lead did not test them.

Does not cover: the lead did not open the app; did not check that the sentence shows, or where; did not check what
the sheet does for a druid after creation (whether a player can mark the spells prepared for the day); read 7
classes, not all; did not find the text of the ruling of 2026-10-11.

Ruled: ruling 13.

## Cards moved from STC-51 with the tag `STC-52-intake`

Query: `project: CODEX tag: STC-52-intake`, read 2026-12-30 (two times; the third read, on 2026-12-31, gave 6 cards: these 5 and
CODEX-368, which is `Done`). The package build reads the tag again; this list is not
the source. The STC-51 lead session pointed to these cards; the lead read each card and its comments.

The rule the operator set for the rest of STC-51 (told by the STC-51 lead session, 2026-12-30): a new found bug
stays in STC-51 only if it is on one of the operator's 16 intake items or on the two sample characters. Every other
found bug gets the tag `STC-52-intake`. More cards can arrive this way.

| Card | What | The card's own facts | The lead's sort |
|---|---|---|---|
| CODEX-516 | The luck pool of the sleuth has no points figure on the sheet and no share in the combined grit, panache and luck line | Found in STC-51 card E9.26. STC-51 `decisions.md` D-76: grit, panache and luck are one combined pool. Neither operator sample holds it. | **STC-52**, first goal: a Pathfinder player sees it |
| CODEX-517 | Converted gates that ask for at least N of fewer than N terms, so no character can meet them | The card counts 51 gates in 23 files after E9.26, and holds the walk that derives the count. The lead did not run it again. The card: each shape needs its own reading before a fix. | **STC-52**, first goal: a player cannot take what the gate guards. Size not known; the package measures first. |
| CODEX-521 | Two screen-test agent names can get the same display, and the second run then drives the app of the first | Found in STC-51 card E8.1. The card names the line (`apps/desktop/.claude/skills/run-desktop/driver.sh` line 43) and a command that shows two names on one display. The lead did not run it. State `Submitted`, which no board column shows; the package build sets it to `Open`. | **STC-52**, second goal: two sessions that test screens at one time must not share an app |
| CODEX-473 | A test guest closes the lease connection in the middle of a run (exit 255) | The card: the guest and the lease tool are outside this repo. STC-51 `decisions.md` D-31 made it a retrospective item. | **Not sorted. Waits for the operator.** The operator's brief for this intake says: "CODEX-473 is a retrospective item, not a package item." The STC-51 lead tagged it by its own reading of the rule; the operator did not name it. |
| CODEX-525 | The tool `scripts/oracle_harness/pcg_import_parity/ruled_rows.py` can put back 4 parity rows that were removed by hand; the parity gate then fails | Found at the close of STC-51. The card: `ruled_rows.py --check` exits 1 now, and no workflow runs it. The rulings file holds operator rulings, so the fix reads them first. The lead did not run the tool. Type `Feature`, state `Open`, arrived 2026-12-31. | **STC-52**, second goal: a session that runs the tool alone turns a gate red. Small. |

CODEX-521 and CODEX-473 arrived on 2026-12-30 (second note of the STC-51 lead session). The lead of STC-51 tagged
them by its reading of the operator's rule; the operator did not name them. Both are off the STC-51 Epic and board
(each card's last comment).

CODEX-516 and CODEX-517 (operator ruling of 2026-12-30, in each card's last comment): moved to the STC-52 intake. State `Open`,
type `Task`, still under the STC-51 Epic CODEX-439 and on its board; the STC-51 lead takes them off at STC-51 closure.

## Second refresh of item 5 (2026-12-31, STC-51 closed)

Read with `origin/develop` at `338a7284eaa` merged into this branch. STC-51 is in `develop` by pull request #471.

- **The list `later_package` did not change in content.** It holds the same 10 entries as rows 5.1 to 5.10
  (`python3 -c "import json;print(len(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['later_package']))"`).
- **`forward-scope-register.md` did not change** (`git diff b8112a857e6 HEAD -- docs/stc/stc-51-ui-testing-fixes/forward-scope-register.md` is empty).
- **Known issues of the STC-51 release notes** (`docs/stc/stc-51-ui-testing-fixes/release-notes.md`, section "Known
  Issues"): CODEX-516, CODEX-517, CODEX-521, CODEX-473. All four are in the cards table above. For CODEX-517 the
  release notes count 51 gates in 21 files, the card says 23 files; the 51 gates agree. The lead ran neither count.
- **From the STC-51 retrospective** (`docs/retro/stc-51-ui-testing-fixes-retrospective.md`, section 2), things that
  happened again and again and have no fix yet:
  - The lease of a test guest dropped in the middle of a run: 17 incidents, by the retrospective's own count and
    command (not run again by the lead). This is CODEX-473. Each time the run fell back to the host; no result was lost.
  - A cold desktop build ran past the 900 s launch limit of the screen run, so no row ran and the run was repeated.
    The retrospective names no card for it. **Candidate for STC-52, second goal** (a session that runs alone starts
    cold); the package build makes the card if the operator agrees.
- **The announced card arrived on 2026-12-31: CODEX-525** (cards table above). `origin/develop` at `7a18d86bce4` is
  merged into this branch. Newest alpha: `alpha-v0.51.210-7a18d86b` (`gh release list --limit 1`).

## Scout facts for ruling 1 (read-only agent, 2026-12-29, read at `cff0a6a298b`)

Each figure is the scout's, with its command. The package build derives them again. Nothing was built or run.

- **By game system the repo splits mostly by path today.** Data folders are one system each
  (`git ls-files <dir> | wc -l`): `data/sheet_rules` 77,871, `data/corpus` 68,925, `data/rules_tables` 693,
  `data/class_feature_grants` 569 (Pathfinder); `data/pcgen-systems` 72,138 (the 10 parked systems);
  `data/starfinder-1e` 17,821; the data folder of the third built-in system 55. Code folders are mixed: `src` 633, `apps/desktop/src` 659,
  `apps/desktop/src-tauri/src` 109, `crates/codex-ingest` 299, `scripts` 383, `tests` 1,002.
- **Starfinder shares the Pathfinder engine.** Its own files: `src/rules_core/pilot_compute/sf_*.rs`,
  `apps/desktop/src-tauri/src/sf_*.rs`, `apps/desktop/src-tauri/src/print/layout/sf1e.rs`. The third built-in system
  is compiled into the app (its own folder under `src/rules_core/`); it is not a rule pack. `rules_core` has branches per system
  (`src/rules_core/game_system.rs`).
- **The pack system:** a `.codexpack` is a gzip tar of JSON records, never code. Checker `crates/codex-pack`, engine
  `crates/formula-sheet`, app code `apps/desktop/src-tauri/src/packs/` and `apps/desktop/src/packs/`. Documents:
  `docs/architecture/rule-packs.md`, `docs/packs/`.
- **The plan to move core into packs is an ordered list, not a design.**
  `docs/stc/stc-46-rule-packs/forward-scope-register.md`, L-1 to L-4: packs on packs; Pathfinder and Starfinder as
  bundled packs with the folder move; game modes as packs, after a measure of how much of the engine is
  Pathfinder-only; the second pack on the pack path. The folder move (one data folder per game system) is not done.
- **Pathfinder by book: clean for `data/corpus/<book>`, not for `data/sheet_rules/<book>`.** The sheet-rule
  converter has no book option and rewrites the whole tree. Shape that works today: record lanes side by side, then
  one owner for the join.
- **Shared files that are still edited by hand per book:** `BOOK_INPUTS` in
  `crates/codex-ingest/src/bin/gen_equipment_gap_tables.rs` and `gen_feat_gap_tables.rs`; `BookSpec` in
  `crates/codex-ingest/src/pcgen_import/cache_gen/feat_gap.rs`; `BOOK_SOURCES` in
  `crates/codex-ingest/src/bin/ingest_race_traits.rs`; `RACE_CORPUS_BOOKS` in `src/rules_core/race_resolver.rs`; the
  book list in `src/rules_core/rules_catalog/feats_all.rs`; `HAND_CODES` in `scripts/book_registry.py`;
  `docs/governance/license-matrix.md`. `scripts/book_registry.py` writes the other lists (45 marked lists in 24
  files: `git grep -c 'BEGIN GENERATED book_registry' -- '*.rs' '*.ts' '*.tsx' | awk -F: '{s+=$2;n++} END{print s,n}'`).
- **Files every cut collides on** (commits since 2026-12-01 per file, of 2,465:
  `git log --since=2026-12-01 --name-only --pretty=format: | sort | uniq -c | sort -rn | head -40`; lines by `wc -l`):
  `docs/testing/test-inventory.md` 213 and `docs/testing/test-inventory.tsv` 203;
  `apps/desktop/src-tauri/src/character_hub.rs` 115 commits, 29,149 lines (the largest single obstacle);
  `src/rules_core/sheet_rule.rs` 69; `apps/desktop/scripts/ui-smoke/spec.json` 62. A count of commits shows
  traffic, not conflicts.
- **A tool to build on exists.** `scripts/receipt_return_check.py` refuses a changed file outside a card's
  `files_you_own.txt`. It takes exact paths only and is tied to receipts. There is no CODEOWNERS file. Generators
  write through the shell, so the check must read the git diff, not the edit tool.
- **Not found out:** how many tests belong to each system; whether `data/sheet_rules/_vars` and `_tokens` can be
  split per book; how much engine code is Pathfinder-only; whether a part builds in a cloud session without the
  host (ruling 4). The scout read names and paths; it ran no trial join and no cloud build.

## Open questions

1. The Pathfinder first edition problems of the first goal: P1 to P5 are listed (2027-01-01). More can follow
   while the operator tests (ruling 11).
2. CODEX-473: a package item or a retrospective item (see the cards table and the second refresh).
3. What else the operator wants in STC-52.

## Not done at intake

- The package folder `docs/stc/stc-52-<description>/` and the branch `tranche-52` are made at package build.
- The pull request of this intake. `tranche-51` is in `develop` (pull request #471, state `MERGED`:
  `gh pr view 471 --json state,mergedAt`), and `origin/develop` is merged into this branch
  (`git rev-list --left-right --count HEAD...origin/develop` prints 0 on the right). The pull request is allowed now.
  The lead holds it until the operator's Pathfinder problems are in, or the operator says to open it.
