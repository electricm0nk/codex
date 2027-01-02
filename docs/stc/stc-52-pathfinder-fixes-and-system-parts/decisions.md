---
title: STC-52 — decisions
artifact_type: decisions
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — decisions

Source: `docs/stc/stc-52-intake.md`. Operator words are quoted from it as they stand. "Lead" marks a choice of the
package build; the operator may overturn it. A choice that only the operator may make is in the last section,
"Open for the operator", with at most 3 options and a pick. A card that does not depend on an open choice goes on;
a card that does depend on one works on the pick.

The scout records are `artifacts/cycle_0/scout-*.md`. A figure in this file was run again at package build, on
`tranche-52` at `6e652fbbff3` (`git log -1 --format=%h` before the package commit), unless the text says "the
scout's" or "estimate".

In repo text the operator's druid character is "the druid sample". It is the newest file of
`ls -t "$HOME"/workspace/outbox/codex/samples/*.pcg | head -1`. Its name stays out of the repo.

Words used: **part** = a named set of files that one session may write alone. **Shared** = files that several parts
need; one owner at a time. **Join** = the single step after the book sessions that runs the whole-tree generators.
**Whole-list caster** = a class that prepares its spells from its whole class list. **Gate** = a converted condition
on a feat, class or feature. **Door** = `scripts/run_tests.sh`. **Picker** = `scripts/affected_tests.py`.
**DTO** = the data record a desktop command returns to the screen.

## D-1. The intake rulings bind

Rulings 1 to 13 and the problem rows P1 to P5 of the intake are the operator's. This package does not change one.
Where each lands:

| Ruling | Lands in |
|---|---|
| 1 (the plan, plus the first cut) | E5.1, E5.2, E5.3 |
| 2, 3, 5 (held books, no private repo, unsigned installer) | non-goals; no card |
| 4 (a part builds alone in a cloud session) | E5.3, E5.4 |
| 6 (pack sameness levels 2 and 3 and the engine split: plan now, build in STC-53) | E6.3 |
| 7 (count first, then pick the one language) | E6.1, E6.2 |
| 8 (the sorting rule) | D-4 and `forward-scope-register.md` |
| 9 (old leftovers) | done at intake |
| 10 (the run record) | E6.4, E6.5, E7.2 |
| 11 (problems come from the operator's own test) | P1 to P5; D-4 |
| 12 (if Sunday is at risk) | D-3 |
| 13 (whole-list casters) | E2.1 to E2.4 |

## D-2. Two goals, in a fixed order (operator)

The first goal is what a Pathfinder first edition player sees. The second goal is planning and tools. The cards of
the first goal are dispatched first and get a free agent first. The cards of the second goal run beside them, on
files that do not collide (`epic-breakdown.md`, sections 1 and 3).

Inside the first goal the order is: the operator's own problems P1 to P5 (E1, E2); then the two cards the operator
moved here (E3.1, E3.2); then rows 5.10 and 5.8 (E3.3 to E3.5).

## D-3. Ruling 12: the checkpoints (lead)

Operator: *"if it's starting to look like we can't get it done by Sunday, we keep the STC-51 bugs and kick all the
planning to the next sprint"*. The intake adds: the package build names the day and the test, so that the call is
not made too late.

All times are UTC; the operator's zone is 5 hours behind (`date +%z` on the host prints `-0500`).

| Checkpoint | Time | Test | If the test fails |
|---|---|---|---|
| C0 | Saturday 2027-01-02 11:00 | Is E2.1 `complete`? | The lead switches E2.1 to the derived rule of D-8, so that E2.2, E2.3 and E2.4 can start |
| C1 | Saturday 2027-01-02 17:00 | Of the 6 P cards (E1.1, E1.2, E2.1, E2.2, E2.3, E2.4), how many have a receipt with status `complete`? | Fewer than 4: the lead drops the planning |
| cut-off | when E7.1 is `complete`; not a clock time | Which cards of E5 and E6 are not Done? | They move to STC-53 as one block before E7.2 starts. This is a fixed rule, not a failed test. See below |
| C2 | Saturday 2027-01-02 23:00 | Is every card of E1, E2 and E3 `complete`? An E3.5 that is `partial` by plan is counted apart (below) | No new card starts. The planning is dropped if it still runs. See below for E3 |
| C3 | Sunday 2027-01-03 06:00 | Is the pull request `tranche-52 -> develop` open? | The lead tells the operator the new time and what is open, and asks about each E4 card that still holds E7.2: hold the close, or move it |

The test of C1 is a command, not a feeling:
`for c in E1.1 E1.2 E2.1 E2.2 E2.3 E2.4; do grep -l -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null; done | wc -l`.
Why 4 of 6: by the size estimates (small about 2 hours, medium about 4; estimates, not measured) the longest P chain
is E1.1, then E1.2, then E2.3: 2 + 4 + 4 = about 10 hours after the start. E2.3 waits for E1.2 and for E2.1, and the
form chain is the longer of the two. C1 is about 12 hours after the start (the start is about 05:00 UTC), so the
margin is about 2 hours, not more. By the same estimates E1.1 is due at hour 2, E2.1 at 4, E1.2 at 6, E2.2 and E2.4
at 8, E2.3 at 10. The test stays at 4 of 6: three cards (E1.1, E2.1, E1.2) are due 6 hours before C1, so fewer
than 4 at C1 means that E1.2 or E2.1 is more than 6 hours late, or that all three cards behind them are more than
2 to 4 hours late. A count of 4 or 5 is a pass with a warning: the lead writes in `progress.md` which P card is
open and why.

**What "drops the planning" means.**

- Every card of E5 and E6 that is not Done moves to STC-53 as one block. The lead does not pick single planning
  cards to finish. A planning card that is In Progress stops; its branch stays and is named in `later_package`.
- **A tool card (E4) that is not yet In Progress moves too. This is the lead's widening of ruling 12, not the
  operator's words.** Ruling 12 names the planning, and the intake's reading of it names rulings 1, 4, 6, 7 and 10.
  The tool cards are in the second goal but are not planning. The lead's reason: a tool card that has not started
  when the fixes are late takes an agent and a cargo slot from them. In practice this is E4.3 (CODEX-178), which
  waits for E3.1; E4.1 and E4.2 are on the start list. It is question O-15, and the lead works on the pick until
  the operator answers. An E4 card that is In Progress finishes: the tool cards are small and E7.1 uses E4.1.
  An intake card that a moved E4 card served is opened again with the tag `STC-53-intake`.
- Work that is already merged stays merged.
- Each moved card leaves the Epic and the board in the same step and gets the tag `STC-53-intake`. The lead adds it
  to `later_package` of the card plan and writes one retro `deferral` event with the checkpoint as its cause.
- The lead tells the operator in one message: which checkpoint, the count, what moved.

**The first goal never moves this way.** A P card that is open at C2 keeps every free agent until it is Done. For
each card of E3 that is open at C2 the lead asks the operator, with the tag `needs-todd`: hold the close for it, or
move it to STC-53. Until the answer comes the card goes on.

**The planning cut-off: a fixed rule for planning that is late while the fixes are on time.** The checkpoints drop
the planning only when a test fails. Without one more rule a late planning card would hold the close with no limit,
or be open at the merge. Ruling 12 is about missing Sunday, and late planning can cause that too. So: at the moment
E7.1 is `complete`, whatever the checkpoints said, every card of E5 and E6 that is not Done moves to STC-53 as one
block, by the steps above, before E7.2 is dispatched. A tool card that is not yet In Progress moves with it (O-15);
one that is In Progress finishes and E7.2 waits for it; if it still holds E7.2 at C3 the lead asks the operator.
The cards that move are the ones this prints:
`for c in E5.1 E5.2 E5.3 E5.4 E6.1 E6.2 E6.3 E6.4 E6.5; do grep -q -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null || echo $c; done`.
E7.2 waits for every card of E4, E5 and E6 that is still in the plan, so the release notes and the merge come after
the last of them (`epic-breakdown.md`, section 1).

**E3.5 and C2.** E3.5 may end `partial` by plan: its probe can find that a pick screen must be built (its item 5).
That is not lateness. The lead asks the operator about it at once, when the receipt lands (tag `needs-todd`): build
the screen in STC-52, or move the rest. At C2 such an E3.5 is counted apart: the count prints 10, and C2 passes when
the one missing card is E3.5 with a receipt that says `partial`. It does not drop the planning.

**The times add up, by the estimates.** The sum is in `scope-draft.md`, "Time". C3 is at 06:00 because a C2 that
passes exactly at 23:00 is followed by E7.1 (about 4 hours) and E7.2 (about 2 hours).

## D-4. What is in, and the sort of the waiting cards (lead, by ruling 8)

Ruling 8: a row joins STC-52 only if a Pathfinder player sees it, or if it helps sessions run alone. The lead sorts;
the operator corrects.

- **In, first goal:** P1 to P5; CODEX-516; CODEX-517; rows 5.8 and 5.10.
- **In, second goal:** rulings 1, 4, 6, 7, 10; CODEX-521; CODEX-525; CODEX-178 (row 5.13); the launch limit of a
  cold build (the intake's second refresh names it a candidate "if the operator agrees"; the operator's frame for
  this package build lists it); row 5.15; row 5.9 as a question that E6.3 answers.
- **The tag was read again at package build.** The YouTrack search `project: CODEX tag: STC-52-intake` (a search,
  not a shell command) gave 6 cards on 2027-01-01:
  CODEX-516, 517, 521, 525, 473 and 368. CODEX-368 is `Done`. They are the cards of the intake's table; no new card
  arrived.
- **CODEX-473 gets no card.** The operator's brief for the intake: "CODEX-473 is a retrospective item, not a package
  item." It is named in the retrospective (E7.3).
- **Row 5.14, the other open STC-50 todo cards.** The YouTrack search `project: CODEX tag: STC-50-todo #Unresolved`
  (a search, not a shell command) gave 58 cards on 2027-01-01 (three pages of 20, 20 and 18). Two join this package: CODEX-389 (a screen-test helper test fails while
  a cargo test runs on the host) is the same defect as CODEX-521 and is closed by E4.1; CODEX-436 (the time of the
  root PR job) is closed by a measured figure in E7.3 (D-26). The other 56 go on the STC-53 list. Most are join,
  converter and book cards, which the split plan of E5.3 places. Some are things a player can see, for example
  CODEX-385 (a plain Rogue reads as a caster) and CODEX-405 (two charms take no body slot). They stay out for one
  reason: the time to Sunday goes to the problems the operator named (ruling 11). The operator corrects this sort
  by moving a card's tag.
- **A bug found during the run.** It stays in STC-52 only if it is on P1 to P5 or on the druid sample. Every other
  found bug gets a card with the tag `STC-53-intake`. This is the operator's rule for the rest of STC-51, carried
  over by the lead.

## D-5. P1: the roster keeps "held back by rule" apart from faults (lead)

Cause (scout record `scout-p1-p2-create-form.md`): one list, `diagnostics`, carries real faults of the race data and
every creature that is held back by rule. The form prints the whole list.

- The fix is in the backend response: a new field `withheld`, as the class roster already has. `diagnostics` is then
  empty in a healthy checkout.
- The form keeps its block and the red box for real faults. It does not filter lines by their text.
- Nowhere in the app says why a creature is not offered. Operator: *"We don't need to see that."*
- Whether a creature with no walking speed should be offered is a rules question. It is not part of P1.

## D-6. P2: Create opens the sheet, for Pathfinder now (lead)

"The main character editor screen" is the hub's sheet mode, the screen that Load opens. It was designed to stay on
the form; no call fails.

- After a create: the bio save, the Custom save, one `load_saved_character` call, then the switch to the sheet.
- A failed open says that the character is saved, and does not allow a second save of the same draft.
- A warning of the bio or Custom save shows on the sheet.
- **Pathfinder only in STC-52.** The first goal is Pathfinder. The handler is written so that the two other built-in
  systems can use it; their forms and their screen-test rows stay as they are. That work is in `later_package`.

## D-7. "Known" for a whole-list caster (the intake's reading, kept)

Ruling 13, the operator: *"In the UI we should list all the known spells along with their descriptions"*. The
intake's reading: for a whole-list caster, "known" is every spell of the class list at the spell levels the
character can cast. A spell level counts when the engine's per-day row for it is above 0.

The list holds every book the app holds. No setting limits a character to certain books today. A book filter is in
`later_package`.

How long the list is, for a druid of class level 11: 474 spells at spell levels 0 to 6, of 547 on the druid list;
135 of the 474 are in the Core Rulebook table
(`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_class_list.py druid 6`).
A cleric at the same levels: 619 (the same command with `cleric 6`, first line).

## D-8. One fact says "knows its whole list" (lead)

Today 7 class names are written by hand in the creation screen
(`grep -n WHOLE_LIST_CASTERS apps/desktop/src/characterHub/spellDialogModel.ts`). The adept is missing from it, by
the scout's reading.

- **The way:** the PCGen class line states it (`KNOWNSPELLS` with `LEVEL=n`, n of 1 or more). The converter reads
  the token and drops that form today. E2.1 keeps it as a class fact, `KnowsWholeList`, and the app serves it as
  `knowsWholeList`. A class of a new book then needs no code change.
- **One reader:** `knows_whole_list(class_id)` in `apps/desktop/src-tauri/src/class_spell_levels.rs`. The creation
  screen, the Spells tab and the print all take the answer from it. No second list, in no language.
- **The fallback, with its limit:** a derived rule (the class has a class list and per-day rows, and no spells-known
  row, no book-size row and no psionic row). It needs no data write. Its limit: a class whose known table is merely
  missing would claim its whole list, which is a wrong claim on the sheet. The lead switches to it only if the
  written diff of E2.1 reaches past class records and stamps, or at checkpoint C0. If it is used, the receipt says
  so, the limit is a `shortcut:` comment at the function, and the fact way goes to `later_package`.
- A plain rogue must answer false. CODEX-385 says a plain Rogue reads as a caster since a book joined; E2.1's test
  holds the rogue in its false list.

## D-9. The derived list is never saved (lead)

The whole list is computed for the view and for the print. It is not written into `spells_selected`, in the save or
in the load answer. The engine, the "Forget" button, the level-up, the export and the Spellbook cards read that
field. By the scout's estimate the Spellbook section alone would grow to about 84 pages.

## D-10. Stand-in names never reach a player (lead)

4 of the 474 druid keys are an internal stand-in of the form `Codex-Named Unit (...)` (the scout's count; its
command is `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/p4pages.py`,
the lines under "masked names"). E2.3 and E2.4 each carry a test that no shown or printed name starts with it. The
readable name comes from the converted rule.

## D-11. STC-45 D-19 is replaced by ruling 13

`docs/stc/stc-45-abilities-feedback/decisions.md`, row D-19, chose boxes per spell level and named the alternative
"a box beside each spell"; it said who can change it: the operator, at the first printed page. Ruling 13 is that
change. The STC-45 file is closed and is not edited. E2.4 builds the new layout.

## D-12. The druid sample's three held spells (lead)

The sample holds 3 spell lines at spell levels 7 to 9 (`grep -a -c '^SPELLNAME:' <file>`). By the scouts' reading
they come from a feat that adds spells to the druid list, which Codex does not apply; they are not on Codex's druid
list, and a druid of class level 11 casts up to level 6. They stay visible as held picks, on the tab and on the
print. E2.4 removes the false note "no spell list for this class" for a class that has a list. Building the feat is
question O-5.

## D-13. The converter lane is one chain (lead)

E2.1, E3.1 and E3.2 each change the converter and each write the whole tree `data/sheet_rules`. They run one at a
time, in that order. E2.1 is first because E2.2, E2.3 and E2.4 wait for it.

- The data is written by the program, never by hand:
  `cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- --write`.
- Each card proves its diff: every changed data file is of the kind the card names, or it is listed in the receipt
  with its reason.
- The "tree equals a fresh conversion" test is in the slow tier and runs in the PR check. The Starfinder tree has no
  such test in any workflow, so E3.1 runs its `--check` itself and E4.3 puts it in the PR check.
- CODEX-435 reports that `--check` once took over 40 minutes on a loaded host. A card runs it in the background and
  does not treat a long run as a failure.

## D-14. No hand-written engine row for the luck pool (lead)

E3.2 adds no row under `src/rules_core/pilot_compute/`. The converted lines are what the screen and the print read
(STC-51 receipt E9.26). A second place for the same number is a twin.

## D-15. CODEX-517: the count, and the five readings (lead)

The count is 51 gates in 23 files
(`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py data/sheet_rules | head -1`
prints `51 gates 23 paths 21 basenames`). The "21" of the STC-51 release notes counts file names: two names are in
two folders each. The same command on `data/starfinder-1e` prints 1 gate in 1 file.

The fix is in the converter, and only where the count is above the number of items. A change in the reader would
turn a repeat limit into "only once". The readings, in this order:

1. The item is the record's own key: a repeat limit, "held fewer than N times". It must count copies (`HeldCount`).
2. All items are types: a count over the types together, "any N of these".
3. A skill or weapon-proficiency count over a type: one sentence with the count, which never refuses.
4. Else the list is all named items: "all listed".
5. Two names glued by a missing comma, and one name that is no record key: a small table of corrected item texts.

What the card's title does not say: for the 5 gates under "not", the limit never works today, so a player can take
the feat without end. Those are fixed too. The 5:
`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py data/sheet_rules | awk -F' [|] ' 'NR>1 && $3 ~ /Not/' | wc -l`.

Not in this card: the 63 gates in 56 files whose count is at or below their item count
(`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk_wider.py data/sheet_rules | head -1`).
They were counted, not read. They are in `later_package`.

Does not cover: the books were not read. "All listed" agrees with PCGen's own requirement text for 5 of the group;
for the others it is the plain reading.

## D-16. CODEX-517 and CODEX-516 follow the book's text where PCGen does not enforce it (lead's pick; O-6)

Extra Stamina's text says "up to three times"; PCGen sets no limit. E3.1 works on the pick: the text. The sleuth and
the feats that give grit or panache: E3.2 works on the pick: leave them as PCGen has them.

## D-17. CODEX-516: a correction table in the converter, and a display record (lead)

Cause (scout record `scout-codex-516-517.md`): the PCGen data has no luck figure. The converter is faithful to its
source. The number is in the record's own rule text: luck points equal the Charisma modifier, at least 1.

- The fix is a correction table in the converter, as STC-51 made for the grit minimum. It is applied when the
  source file is loaded, so that the define index and the tag index see the added tokens.
- A sleuth alone gets its own points figure from a separate display record, as grit and panache have. The other way
  (the number in the prose) gives a pure sleuth no "N points" part and no boxes, and the printed sheet is the
  product. The cost: a new record moves pinned record counts; the card owns those pins and names each move.
- With two or more of grit, panache and luck the one combined line shows, and no separate figure.
- PCGen prints no luck number. An imported sleuth will differ from PCGen by that figure and needs a ruled row when
  one is imported.

## D-18. Row 5.10: how far (lead)

STC-51 D-19 left two gaps that a player sees: a skill, school or power feat cannot be taken at creation, and
Weapon Specialization refuses Estoc while Weapon Focus takes it.

- E3.3: every chooser feat names a real target, on every path, and can be taken at creation.
- E3.4: the weapon feats that follow another feat's pick (Weapon Specialization, Greater Weapon Focus, Greater
  Weapon Specialization).
- `later_package`: the lists of Improved Critical, Martial Weapon Proficiency, Rapid Reload and Improved Natural
  Attack. Each needs its own rule.
- The import still writes its picks past the guard, so old and imported characters load.

## D-19. Row 5.8: the gnome's +2 follows the book (lead's pick; O-7)

The line of the STC-51 sample is in no pinned data, but the rule behind it is: a gnome subtype grants the
Academician trait, +2 on one Knowledge skill. PCGen at the pin does not apply it either. E3.5 probes first, then
works on the pick: follow the book, with one ruled difference to PCGen. The test uses a made fixture, not an
operator sample.

## D-20. `character_hub.rs`: one holder at a time, by function (lead)

The file has 29,165 lines (`wc -l apps/desktop/src-tauri/src/character_hub.rs`) and was changed by 115 commits since
2026-12-01 (`git log --since=2026-12-01 --no-merges --format=%h -- apps/desktop/src-tauri/src/character_hub.rs | wc -l`).
Four cards edit it. They hold it one at a time, in the order E1.1, E3.5 (only if its probe needs the file), E3.3,
E3.4. Each owns named functions (`epic-breakdown.md`, section 3). E2.1 and E2.2 do not edit it.

The same rule holds for `CreateCharacterForm.tsx` (E1.1, E1.2, E2.2, E3.3) and `CharacterSheet.tsx` (E1.2, E2.3,
E3.3).

## D-21. One writer for the screen-test spec (lead)

`apps/desktop/scripts/ui-smoke/spec.json` is written by E7.1 only, as in STC-51. A fix card proves its change with
unit and model tests; the screen rows follow in E7.1. E1.2 breaks the rows that click Create and then `Back`; 46 of
326 rows click Create
(`python3 -c "import json;d=json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows'];print(len(d),sum(any(s.get('op')=='click' and s.get('target')=='Create character' for s in r.get('steps',[])) for r in d))"`).
No workflow runs those rows, so the PR check stays green in between. E7.1 changes the Pathfinder rows among them.

## D-22. The test inventory: who merges it (lead)

A new test file adds its row to `docs/testing/test-inventory.tsv`. The file collides between cards. The card that
adds the row merges it, at its own merge, after a fetch: it adds its row, runs
`python3 scripts/test_inventory.py render` and `python3 scripts/test_inventory.py check`. On a conflict it takes the
branch's file, adds its row again and renders again. The rendered page is never edited by hand.

## D-23. CODEX-521 and the cold build are one card (lead)

Both are in one function of `apps/desktop/.claude/skills/run-desktop/driver.sh`, with the same tests.

- The display is claimed, not derived from a name: `Xvfb -displayfd`, written to the agent's state file. An agent
  with no state file has no app. A stricter "is it alive" test alone is not enough: today a second launch also
  kills the first agent's X server and whatever holds the shared dev port.
- The launch clock does not count a second while `cargo` or `rustc` runs below the agent's own launch. One outer
  limit ends a hung build.
- CODEX-389 is the same ownership fault in the helper's test and closes with this card.
- It lands before two cards run screen rows at one time.

## D-24. CODEX-525: two rows go from `ruled` to `fix`; no operator ruling is overturned (lead)

`python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` exits 1 and prints
`stale: explained_desktop.tsv`. Cause (scout record `scout-tools-521-525-cold-178.md`, part c): Codex changed in
STC-51, and two rulings rows still say "ruled" for 4 rows that no longer differ.

The operator's ruling that those rows cite (STC-47 `decisions.md`, Q-E1.7-9) covers 2 other rows, which stay. An
agent later stretched it to these 4. Here PCGen was right: both bonuses are competence bonuses and do not stack.
E4.2 sets the status of the two rulings rows to `fix`, with a decision text that says why, and adds a test. The
ledgers do not change. The STC-47 folder is not edited.

## D-25. CODEX-178: one job in the PR check, no new `verify.sh` stage (lead)

113 Python script test files exist (`git ls-files 'scripts/tests/test_*.py' | wc -l`). 93 of them are in no
`verify.sh` stage
(`for f in scripts/tests/test_*.py; do grep -v '^ *#' scripts/verify.sh | grep -q "$(basename $f)" || echo $f; done | wc -l`),
and by the scout's reading no workflow runs the other 20 either.

- One new job in `.github/workflows/pr-tests.yml`. No new `verify.sh` stage: `AGENTS.md` rule 10 says not to run
  locally what the PR check runs.
- The 6 shell self-tests (`git ls-files 'scripts/tests/test_*.sh' | wc -l`) stay out: the card is about the Python
  tests, and one of the six needs a display. They are in `later_package`.
- The same card adds `--no-fail-fast` to the desktop test step (STC-50 retrospective, section 8) and the Starfinder
  tree's freshness check (D-13).
- How many script tests are red today is not known. The card lists them first.
- It lands last of the cards that edit `pr-tests.yml`, so that an open branch does not meet the new job before its
  fix.

## D-26. Row 5.15, lesson by lesson (lead)

The section is `docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md`, section 8. It has 8 rows
(`awk '/^## 8/,/^This retrospective/' docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md | grep -c '^| [A-Z]'`
prints 9: the 8 rows and the heading row). The slow-tier row holds two items, so the table below has 9 lines.

| Lesson | In STC-52 |
|---|---|
| The three missing join steps, or a script that runs the order | `later_package`: the steps are in the prose recipe; a script is needed only when new books join, and the split plan may change the order |
| One pull request per package | Holds for STC-52: one pull request, `tranche-52 -> develop`. For STC-53 it is question O-8 |
| `--no-fail-fast` before a fix push | E4.3 |
| A card is `Open` when made and `Done` at merge | A rule of `workflow-instruction.md` and `youtrack.md`; the skill text is in E6.5's diff. No tool: it would need the YouTrack key |
| Split the root slow tier | Not done. The reason is mostly gone: the root job took 47 minutes on pull request 471 (the scout's figure, one sample: `gh api repos/electricm0nk/codex/actions/jobs/163717599016 --jq '.steps[]|[.name,.started_at,.completed_at]|@tsv'`). E7.3 puts that figure on CODEX-436 |
| Lanes make the heavy record kinds | Replaced by the split plan (E5.3) |
| A test that fails on a book id with no row in a generated map | Nothing to do, by the scout's reading: the wire codes are generated (its note: T-50 done) and the other maps that could panic were swept (CODEX-421 `Done`). The scout did not read deeper (scout record `scout-tools-521-525-cold-178.md`, part e) |
| Teach the door to lease a test machine (CODEX-345, the second half of the slow-tier row) | Not done. The broker's wrapper is the fast lane today (`workflow-instruction.md`, section 4). In `later_package` |
| Agents log events, not only receipts | A rule of this package: `technical-requirements.md` R-7 and the dispatch prefix, step 14 |

## D-27. The owner map (lead)

No owner map exists today. The scout's draft placed every tracked file: 254,923 (`git ls-files | wc -l`).

- One checked-in TOML file, `scripts/owner-map.toml`, read by `scripts/owner_map.py`. The first rule that matches
  wins. A `{name}` in a glob is one path segment and makes a part such as `pf1e-book:<book>`, so a new book needs no
  edit.
- Parts: `starfinder-1e`, `third-builtin`, `parked:{system}`, `rule-packs`, `campaigns`, `pf1e-book:{book}`,
  `pf1e-join`, `pf1e-import`, `pf1e-engine`, `pf1e-screens`, `pf1e-print`. Shared, one owner each: `app-shell`,
  `converter`, `tools`. The card may change the list; it says why.
- A catch-all rule says "not claimed by another part", not "proven Pathfinder". The tool lists the files that only a
  catch-all places. The count of those: 1,546 (the draft's `replay.py`, last line; run again at this review, command in D-30).
- `validate` also fails on a glob that matches no file. That keeps the map honest when a folder moves.
- **The third built-in system's folder word is a guarded word.** The map does not spell it: its globs use a `?` for
  one letter, and `validate` proves that each glob still matches files. No entry is added to the name guard's
  allow list.
- `changed_files` and the `BROAD` table are imported from `scripts/affected_tests.py`, not copied.

## D-28. The write-scope check (lead)

- Input: part names and a diff. Exit 0 inside the part, 1 with one line per foreign file, 2 on bad input.
- It reads the map from the base commit, so a session cannot widen its own part.
- It runs in two places: in the dispatch prefix (before the first commit and before each push), and in the `changes`
  job of the PR check, which reads a line `Write-scope: <parts>` from the pull request body. `Write-scope: lead
  <reason>` passes for a join or a package pull request. No line fails.
- No git hook: a cloud clone has none, and the host's hook slot is held by the name guard.
- From the merge of E5.2 on, every pull request into `develop` needs the line. This package's own pull request
  carries `Write-scope: lead <reason>`.
- In STC-52 itself the check is built, not yet used on the cards: the cards of this package are held apart by the
  serial-files table. STC-53 is its first real use.

## D-29. Two cuts wait for the first hour of STC-53 (lead)

- **The lists every session edits** (the test inventory, the slow-tier list, the screen-test spec). Splitting or
  generating them collides with every card that adds a test, and it is not known whether GitHub's own merge honours a
  union merge. It is the first card of STC-53, before its sessions start. Until then D-22 holds.
- **The test module of `character_hub.rs`.** 17,020 of its lines are one test module (the scout's count:
  `awk 'NR>=10711&&NR<27731' apps/desktop/src-tauri/src/character_hub.rs | wc -l`). Moving it out is a move only,
  with a large proof. It collides with every card of E1 and E3 on that file.

Both are in `later_package`, and E5.3 lists them as opening cards.

## D-30. What the split plan must decide (lead)

E5.3 writes `artifacts/epic_5/split-plan.md` and `docs/architecture/parts.md`. The plan decides:

1. The lines of the first day of STC-53. The scout's proposal, from a replay of the map on the commits since 2026-12-01 (the
   draft's `replay.py`; the count and the command are below this list): a Pathfinder data line (converter, join, and book sessions below it), the Pathfinder engine, the
   Pathfinder screens and print, the PCGen import, rule packs and the one language, Starfinder, and one owner for the
   app shell and the tools.
2. Engine and screens as one line or two.
3. How a part asks for a shared change.
4. How work comes together (O-8), whether GitHub refuses a red merge (O-9), who owns shared code (O-10).
5. The order of the folder move against the map. A glob map makes the move not needed for parallel work.
6. The 6-day rhythm the operator asked for: a run of 6 days and 1 day for the operator to close it and start the
   next.

The scout's main finding, which the plan must face: shared code, not data, blocks parallel sessions. By its replay,
575 of 1,104 commits touched a shared part. The 1,104 are the commits with no merges, dated from
2026-12-01T00:00:00Z to 2027-01-02T00:00:00Z, that changed a file outside the records, on `tranche-52` at
`520d2e39866`. The figures are the first printed line, and the fourth (the rows whose second value is `True` sum to
575: 253 + 142 + 74 + 42 + 64). The command, from the repo root:
`cd "$(git rev-parse --show-toplevel)" && T=$(mktemp -d "$HOME/owner-map-draft.XXXXXX"); cp docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/owner-map-draft/* "$T"/; W=$(basename "$(ls -d data/*-red)"); sed -i -e "s/<t3>/${W:0:1}${W:5:1}${W:10:1}/g" -e "s/<third system word>/${W:1:5}/g" "$T"/owner-map.toml; python3 "$T"/replay.py; rm -rf "$T"`.
The copy in the package holds two stand-ins for the third system's folder word, `<t3>` and `<third system word>`;
the `sed` puts the word back in a copy outside the repo, from the name of the system's data folder, so that the
word is not spelled here. The script now holds fixed times. The scout's own figures were 563 of 1,091: its window had
no clock time, so git used the time of day of the run and the window moved (the likely cause; not proven).

## D-31. The cloud start is proven once, or named as open (lead)

Ruling 4 asks that a part can be built and checked alone in a cloud session. E5.4 does one real run from the parts
page. The scouts did not show that a part builds alone in the cloud. If E5.4 falls at a checkpoint, that stays
open and is said so in the release notes: the map and the check then prove who may write what, not that a part
builds alone.

## D-32. The language count, and the rule for the pick, fixed before the count (lead)

Ruling 7: take a small Pathfinder book, a parked system and a game that is not of that family, and list every rule
the pack language cannot say today.

- **The unit.** One row per kind of the sheet-rule language: 210 kinds in 25 enums
  (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/kinds.py schema | tail -1`).
  Pathfinder data uses 197 of them in 101,468 rules (the same script with `use data/sheet_rules`, first two lines).
- **Both directions.** Also one row per shape of the pack language, with "can the sheet-rule language say it".
  Without that half the count can only favour one answer.
- **The samples.** The small book `qadira_gateway_to_the_east`. All ten parked systems by script, and `gaslight` by
  hand. The existing pack repo, by its own list of gaps. That repo is private: counts and function words only enter
  this repo, no record name. That part of the count needs the host.
- **Verdicts.** `yes` = the schema accepts it and the engine computes it today. `change` = a 1.x version could add
  it. `no` = it needs a new major version or a part the pack engine does not have. A kind a pack can only print as
  text is not `yes`.
- **The rule for the pick, fixed now:** the language that needs fewer `no` rows over all three samples; if equal,
  the one with no game word in its core. If the winner still has a `no` that covers more than 5 % of the Pathfinder
  rules, the page says what happens to those rules. The 5 % is a proposal, not a measured limit.
- **Who picks:** the operator, from the page (O-11). The rule gives the page its recommendation.
- Does not cover, and the page must say so: rules that are hand-written Rust and in no data are not counted, and
  can be the larger part.

## D-33. The design for ruling 6 is written on the recommended language (lead)

E6.3 does not wait for the operator's pick. It is written for the language the rule of D-32 picks and marks each
part that changes with the other pick. It answers row 5.9 (do the two other built-in systems count as packs). It
builds nothing: ruling 6 puts the build in STC-53.

**The existing core moves into the pack system.** The operator, in the intake's goal: *"We also have a plan to move
even the existing core into the pack system"*. STC-46 holds the ordered list for it: items L-1 to L-4 of
`docs/stc/stc-46-rule-packs/forward-scope-register.md`, section 3 (packs on packs; Pathfinder and Starfinder first
edition as bundled open packs, with the folder move of the existing data; the PCGen game modes as bundled packs; the
second pack on the pack path). E6.3 places the four in an order for STC-53 and says what Pathfinder as a pack needs.
E5.3 sets the folder move against the owner map (D-30, point 5). The four are in `later_package`.

## D-34. The run record (lead, on ruling 10)

Ruling 10: one file per package, with a part "What changed for a player" in a form a program can read: what
changed, which game system, since which build.

- **The form:** one fenced block, `json player-changes`, in `release-notes.md` under `## What changed for a player`.
  A list of objects with exactly three keys: `system`, `since`, `text`. Not a second file: the ruling says one file,
  and both gates already read it.
- **`since`:** `0.<package number>` means the first build of that line; `0.<package number>.<build>` names a build.
  The build number does not exist before the merge, so both are allowed.
- **`text`:** one line in player words, 300 characters at most, with no card, package or decision id and no path.
- **Nothing changed:** the block holds `[]`. A missing section fails.
- **The checker:** `scripts/tranche/validate-tranche-notes.py` is extended. The pull request check and the build
  already run it on the notes that `docs/stc/current-release.json` names.
- **The system ids:** read from `src/rules_core/game_system.rs` at run time, plus `rule-packs` and `all`. The
  checker spells no id, because one of them is a guarded word.
- **The first example:** the STC-51 notes get the block in the same commit, or the check is red while
  `current-release.json` still names STC-51. This adds one section to the notes of a closed package and changes
  nothing else in it. Builds that are already out are not harmed: each build links its notes at its own commit.
  Which old notes get the block is question O-12.
- STC-52's own notes are the second example (E7.2).

## D-35. Skills and templates outside the repo wait for the operator (lead)

The templates and skills are under `~/.claude/skills`, outside this repo. E6.5 prepares their change as
`artifacts/epic_6/skills.diff`. Applying it is a planned step that waits for the operator's yes (tag `needs-todd`,
O-13). If the answer is no, the rule still holds, because the checker is in the repo.

## D-36. Run rules (operator's frame and standing rules; written out in `workflow-instruction.md`)

1. One card is one dispatched agent with its own git worktree under the repo's `.worktrees/` folder, on branch
   `stc52/<key>`, cut from the newest `origin/tranche-52`. `<key>` is the card id in lower case with `-` for `.`
   (E2.1 gives `stc52/e2-1`; `workflow-instruction.md`, section 2.2).
2. Its own `CARGO_TARGET_DIR` under `$HOME/cargo-target/`, never under `/tmp`, deleted at the end. At most 3 cargo
   runs at one time on the host.
3. The model is set by name on every dispatch: opus for code and review, sonnet for mechanical work, haiku for
   housekeeping.
4. Test first: a failing test, for the right reason, then the smallest fix.
5. Each card starts its test step with `python3 scripts/affected_tests.py --base origin/tranche-52` and runs what it
   prints through `scripts/run_tests.sh`. No slow tier, no full set and no `verify.sh --release` in a card. The test
   guests `test-01` and `test-02` are fast lanes, never a reason to wait; the host is always valid.
6. A card lands on `tranche-52` by a merge: fetch, merge, push, up to 5 tries. Never a rebase, never a force push.
7. A new test adds its inventory row (D-22).
8. Retro events with `scripts/retro.py` at the moment they happen; `RETRO_ACTOR` is set per agent.
9. The name guard on every diff: `git diff -U0 origin/tranche-52... | python3 scripts/name_term_guard.py --scan-stdin`.
10. YouTrack project `CODEX`: the dispatched agent moves its card `Open`, `In Progress`, `Done`. `Verified` is the
    operator's.
11. No package number and no card id in a code name or a test name. A test file is named by its role.

## D-37. Graph refresh at closure: no, by default; the operator may change it

Overlay section 16: the default is no. The package has no graph card. If the operator says yes (O-14), the graph
card is the last card, after the merge into `develop`.

## D-38. Build version for tranche 52: `0.52.<build>`

Overlay section 12: the middle number is the tranche. The version surfaces read `0.51.0` today
(`git grep -l '0\.51\.0' -- . ':!docs'` lists them, with the test files that pin the version). E7.2 moves them to `0.52.0` and moves
`docs/stc/current-release.json` to this package's notes. The build number goes on from the last alpha and never
resets.

## D-39. Closure is short (`AGENTS.md` rule 10)

The last steps are: the board, the docs, the sweep, the pull request, the build watch. The one local run over 30
minutes is the screen-test run of E7.1. Its named reason: no workflow runs the screen tests, and E1.2 changes the
flow of every Pathfinder row that clicks Create. No release check, no slow tier and no full set run locally.

## D-40. Who merges, and who may change what outside the repo

The lead opens and merges `tranche-52 -> develop` with `scripts/merge_pr.sh` once the check is green, and watches
the build. The operator gates `test` and `main`. The repo settings on GitHub (O-9) and the files under
`~/.claude/skills` (O-13) are the operator's.

## D-41. What this package build did not check

- Nothing was built, no test was run and the app was not opened. The figures here come from `grep`, `awk`, `git` and
  small Python scripts over the files.
- The scouts' readings of cause are readings. Each card repeats the steps first and stops if the cause is another.
- The sizes and the hours are estimates. No card was timed.
- The YouTrack lists were read once, on 2027-01-01; the 56 cards of row 5.14 were sorted by their titles. Two were
  opened and read: CODEX-385 and CODEX-389.
- The druid sample was not imported.
- The owner-map draft's copy in the package holds a stand-in for the third system's folder word, so it does not run
  as it is. D-30 gives the command that puts the word back in a copy outside the repo; its replay was run that way at
  this review. The draft's other figures are marked "the scout's".

## D-42. The language the rule picks: the pack language, grown (E6.2; the pick is the operator's, O-11)

The rule of D-32 was applied to the finished count. Over the three samples the pack language has 1 `no` row and the
sheet-rule language 17 (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --tables`, T1).
**The rule picks the pack language, grown.** This is a recommendation, not the pick. The page is
`artifacts/epic_6/one-language.md`; the question is on CODEX-546 with the tag `needs-todd`.

- **What can turn it.** 15 of the 17 rows are creation screens, printed sheet and PDF form. If the operator says that those
  are no job of a rule language, the result is narrow (1 against 2), and without item slots it turns (1 against 0).
- **The 5 % line.** No `no` row reaches it. Both `no` kinds together cover 3.2 % of the Pathfinder rules (the same command,
  T3). They are companion rules that read their master's numbers, and for Pathfinder those print as words today as well.
- **What the rule does not weigh.** 74.0 % of the Pathfinder rules wait for a change of the pack language (100 less the
  26.0 % of T3), and rules hand-written in Rust are in no count.
- **Until the operator picks:** E6.3 is written for the pack language and marks what changes with the other pick (D-33).
  No rule is moved in STC-52.

## Open for the operator

Each question has at most 3 options and the lead's pick. The cards named work on the pick until the answer comes.
On YouTrack each is a comment on its card with the tag `needs-todd`.

| # | Question | Options | Pick | Cards |
|---|---|---|---|---|
| O-1 | A druid of class level 11 knows 474 spells (command in D-7). How does that list open on the Spells tab? | (a) all text open, one folding section per spell level, the Level and School filters on top; (b) names only, a click opens the text; (c) all text open, no folding | (a) | E2.3 |
| O-2 | What prints for a whole-list caster? The list is about 4 to 6 pages for that druid (the scout's estimate; no PDF was made) | (a) every spell of the class list at castable levels, in the default section; (b) the same list, in the optional Spellbook section; (c) only the spells of books the player ticks, which needs a new setting | (a) | E2.4 |
| O-3 | How many boxes beside each printed spell? | (a) as many as the spells per day of that level, and one box for level 0; (b) one box per spell; (c) a fixed number | (a) | E2.4 |
| O-4 | Does the row of boxes per spell level stay on the print? | (a) it goes for casters who prepare and stays for casters with spells known; (b) it stays for everyone; (c) it goes for everyone | (a) | E2.4 |
| O-5 | The druid sample has a feat that adds spells to the druid list. Codex does not apply it, so by the scout's reading 7 castable spells are missing from the sample's list | (a) build it in STC-52; (b) next package, and the sample's 3 held spells stay visible as picks; (c) never, the player adds them by hand | (b) | E2.3, E2.4 |
| O-6 | Two places where the book's text and PCGen differ: Extra Stamina ("up to three times", no limit in PCGen), and a pure sleuth taking the feats that give grit or panache (PCGen does not allow it) | (a) Extra Stamina follows the text, the sleuth feats stay as PCGen has them; (b) both follow PCGen; (c) both follow the text | (a) | E3.1, E3.2 |
| O-7 | The gnome's +2 on one Knowledge skill: the book grants it, PCGen prints no +2 | (a) follow the book, one ruled difference to PCGen; (b) only make the import line readable, no number; (c) leave it | (a) | E3.5 |
| O-8 | How do the sessions of STC-53 deliver? | (a) each session opens its own pull request into `develop`; (b) each session pushes a branch, and one join session makes one pull request a day; (c) code parts by their own pull request, data parts through the join | (c) | E5.3 |
| O-9 | Should GitHub itself refuse a merge into `develop` when the check is red? Today no rule does; only `scripts/merge_pr.sh` reads the result. The setting is the operator's | (a) yes, the operator adds the check as required; (b) no, leave it to `merge_pr.sh` | (a) | E5.3 |
| O-10 | Does one session own all shared code (the app shell and the tools; the converter with the Pathfinder data line)? | (a) yes, one owner line; (b) no, each part may change shared code in a small separate pull request | (a) | E5.3 |
| O-11 | Who makes the pick of the one rule-data language when the count is in? | (a) the operator, from the decision page; (b) the lead, by the fixed rule, and the operator can overturn it | (a) | E6.2, E6.3 |
| O-12 | Which old release notes get the new player part? | (a) STC-51 only; (b) STC-51 and STC-50; (c) none, the rule holds from STC-52 on | (a) | E6.4 |
| O-13 | May the package change the three skill and template files outside the repo? | (a) yes, exactly the prepared diff; (b) yes, after the operator has read it; (c) no, the rule stays only in this repo | (b) | E6.5 |
| O-14 | Refresh the graph at the end of this package? | (a) no; (b) yes, as the last card after the merge | (a): no, by default; the operator may change it | E7.3 |
| O-15 | Ruling 12 moves the planning when Sunday is at risk. Does a tool card (E4) that has not started move with it? In practice this is E4.3 (CODEX-178), which waits for E3.1 (D-3) | (a) yes: an E4 card that is not yet In Progress moves with the planning, one that runs finishes; (b) no: a tool card never moves at a checkpoint, and if one is open at the end the lead asks the operator; (c) every E4 card that is not Done moves, a running one too | (a) | E4.3 |

The count of questions: `python3 -c "import json;print(len(json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'))['open_for_operator']))"`.

Not a question, because the operator's words settle it: whether a player sees why a creature is not offered (D-5:
no).

## D-43. The lead's grant to E3.5: two files (lead, 2027-01-02 07:32 UTC)

The E3.5 agent (attempt 3) asked for two files its card did not own. The lead grants both:

- `src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs`. No other card owns it
  (`grep -c feat_skill_bonus docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json`
  printed 0 before this grant).
- `apps/desktop/src-tauri/src/character_hub.rs`: only `sheet_lines_for` plus one test, beside
  `resolve_alternate_trait_choices`. The turn is E3.5's by the order E1.1 (Done) -> E3.5 -> E3.3 -> E3.4.

The +2 follows the book (question O-7, the lead's pick). Once it lands, the desktop parity gate that runs only on
this host is red on one row until the operator allows that row in the samples' `parity/explained_desktop.tsv` in the
outbox. No agent edits that file: it holds operator rulings. The row and the gate's command go in the E3.5 receipt
and on CODEX-537 with the tag `needs-todd`.

## D-44. The lead's grant to E3.1: two files, the evidence files, and the printing fix (lead, 2027-01-02 09:40 UTC)

The E3.1 agent (attempt 2) asked for a grant. The lead grants all four points:

1. `src/rules_core/feat_prereqs.rs`: the pinned count 771 -> 772 with its comment, plus one test. No card owns the
   file (`grep -c feat_prereqs.rs docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json`
   printed 0 before this grant).
2. `src/rules_core/sheet_rule.rs`: `held_record_gate`, plus two tests (Lay of the Land, Believer's Boon). The file is
   a serial file of E2.1 (Done) and E3.2. E3.2 waits for E3.1, so E3.1 has the turn now. It lands before E3.2 starts.
3. The evidence files `artifacts/epic_3/E3.1-rules-core.patch` and `artifacts/epic_3/printing_mismatch_count.py` stay
   in the package.
4. CODEX-564 (a gate names an older printing of a feat; the Extra Stamina live test of this card cannot pass without
   it): fix it, pick (a). It is on an intake item: the live test is a done-when line of E3.1 (CODEX-517). The limits:
   - the fix stays in the converter files E3.1 owns (`prereq.rs`, `convert.rs`) and in `data/` written by the converter;
   - the diff of `data/` changes only gates; `printing_mismatch_count.py` prints 0 feats after it, and the receipt
     holds its output before and after;
   - if the fix needs one more file, the agent does not touch it. Then CODEX-564 stays for STC-53, the Extra Stamina
     live test is recorded as not met with that reason, and the card ends `partial`.
   When the fix lands, the agent comments on CODEX-564 with the commit and sets it to `Done`.

## D-45. E3.1 and CODEX-564: the reader accepts another printing of the same feat (lead, 2027-01-02 UTC)

The E3.1 agent showed that point 4 of D-44 would cause a regression: class features grant the older printing by id,
so a gate moved to the newer printing refuses characters who pass today. The lead takes the agent's option (a) and
replaces the limits of D-44 point 4 with these:

- One more change in `src/rules_core/sheet_rule.rs`: `Evaluator::holds` also accepts another printing of the same
  feat. "Same" means the category is feat, the slug is equal and the label is equal. A helper of about 10 lines.
- No data change for CODEX-564. The `AtLeast` reader is not touched. `printing_mismatch_count.py` keeps its figure,
  because the gates keep their ids; the receipt says so.
- Tests, red first: the live test of the card (Extra Stamina picks 1 to 3 pass, pick 4 is refused); a character who
  holds one printing meets a gate that names the other; a mythic feat and a feat with the same slug and another label
  do not count.
- The agent runs `cargo test -p codex --lib -- rules_core::sheet_rule::` and the tests the picker prints. Each pinned
  count that moves is in the receipt with its old value, its new value and its reason. If a count moves and the agent
  cannot explain it by this change, it takes the change out, CODEX-564 stays for STC-53 and the card ends `partial`.
- On success the agent comments on CODEX-564 with the commit and sets it to `Done`. Other record kinds were not
  counted; that stays a line in the forward-scope register for STC-53.

Why this is in the package: the app already reads two printings as one object (`SheetRulePackage::find` holds the
newest). The reader of a gate did not. The Extra Stamina live test is a done-when line of E3.1.

## D-46. `scripts/book_counts.py` is E4.3's after E3.2 lands (lead, 2027-01-02 12:35 UTC)

E4.3 found two red tests in `scripts/tests/test_book_counts.py`. The fix is a change in `scripts/book_counts.py`,
a file E3.2 owns and holds now. The diff is in `artifacts/epic_4/E4.3_cycle_receipt.md`.

- The lead cannot send a message to the E3.2 agent in the running workflow. So E3.2 does not take the diff.
- When E3.2 has landed on `origin/tranche-52`, the file is E4.3's, for that diff only. E4.3 first merges
  `origin/tranche-52`, then runs `python3 -m unittest scripts/tests/test_book_counts.py`.
- If it prints `OK` without the diff (E3.2 moved the same count), E4.3 applies nothing and says so in the receipt.
- If it is still red, E4.3 applies the diff on the new state, runs the test again, and lands it.
- If the E4.3 agent has ended before E3.2 lands, the lead dispatches this step after the run, before the package
  pull request opens.

## D-47. After the run: E7.1 and E7.2 start while E3.5 and E6.5 wait for the operator (lead, 2027-01-02 13:50 UTC)

The run `wf_6b70a0d4-5ca` ended with 20 of 25 cards done (its result: `state`). Open: E3.5 (partial), E4.3 (partial
by plan: its item 5 is proven on the package pull request), E6.5 (blocked on question O-13), E7.1 and E7.2 (not
started, because they wait for E3.5 and E6.5). No card moved at a checkpoint.

The lead starts E7.1 and then E7.2 now. Reasons:

- E3.5 has no agent work left before the operator's answer. Its landed code (the +2 for an imported gnome) changes no
  screen flow. If the operator picks (b), the pick screen is new work, and E7.1's own rule makes the rows of that
  screen run again. If the operator picks (c), the revert changes no screen row.
- E6.5 writes only outside the repo. The docs and the release notes of E7.2 say of it: prepared, waits for the operator.
- The end of the package is early Sunday 2027-01-03. The pull request check takes about 3 hours.

What does not change: the pull request is not merged while a card is open. E3.5 and E6.5 each need the operator's
answer first (`progress.md`, "Open blockers"). The pull request may be opened before the answers, so that its check runs.

## D-48. Grants after the closure run: three architecture docs to E7.2; CODEX-554 gets its own agent (lead, 2027-01-02 16:35 UTC)

1. E7.2 (CODEX-551) may edit `docs/architecture/release-pipeline.md`, `docs/architecture/README.md` and
   `docs/architecture/testing.md`. Its done-when item 3 (the architecture docs agree with the code) needs them, and no
   open card owns them. The exact edits are in `artifacts/epic_7/E7.2_cycle_receipt.md` and in the check's remainder
   (the version stamp 0.52, the pointer example, the notes label sentence, the index row for `parts.md`, the
   `script-tests` job and the Starfinder freshness step in the "PR check" bullet).
2. CODEX-554 (found in E5.2): `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`
   fails on `tranche-52` (string_or_data 0 -> 3, package_path_read 0 -> 2), so the package pull request cannot pass.
   One agent fixes it. It may edit `scripts/owner-map.toml`, `scripts/tranche/validate-tranche-notes.py`,
   `scripts/tranche/tests/test_validate_tranche_notes.py` and the tests of the owner map that read the changed lines.
   The rule: remove the name, or say the same thing without a package name. The baseline file is not raised. If a hit
   cannot be removed without losing what the file does, the agent stops and reports that hit; the lead decides.

## D-49. P6: an imported druid with no companion gets no wolf (CODEX-574; lead, 2027-01-02 16:55 UTC)

The operator reported one more problem after the run (intake row P6): the import of the druid sample added a wolf.
The file holds the nature bond "animal companion" and no companion record. It is a first-goal item from the
operator's own test, so it is STC-52 work (ruling 11). It has no row in `card-plan.json`: this entry is its brief.

- **Objective.** A character whose class gives a companion, and who has chosen none, has no companion. The app does
  not invent a species. The sheet and the print show one line that says the companion is not chosen, and the player
  can add one with the picker the app already has.
- **Scope.** The import is the must. A character made in the app goes the same way if it is the same code path; the
  agent says in the receipt which paths changed. A class whose default was a fixed species (the wolf, the horse of
  the mounted classes) is in scope for the same rule; each pinned test that moves is named with its old and new
  meaning. If the mounted classes need a ruling the operator has not given, they stay as they are and the agent
  reports it.
- **Files.** The agent finds them first and lists them in the receipt before it writes. Expected, by a word search
  only: `src/rules_core/pilot_compute/companion.rs`, `apps/desktop/src-tauri/src/pf1_adapter.rs`,
  `apps/desktop/src-tauri/src/character_hub.rs`, `apps/desktop/src-tauri/src/companion_catalog.rs`, the print block
  of the companion, the import map under `crates/codex-ingest/src/pcg_import/`. No other agent changes code now.
- **Done when.** (1) A test, red first, imports the druid sample's shape (nature bond, no companion) and finds no
  companion stat block and no species. (2) The sheet and the print show the open line and no wolf; evidence as
  section 6 of `workflow-instruction.md` says. (3) A companion the player selects still shows as before. (4) A file
  that does name a companion still imports it, or the receipt says that the import never read one, with its command.
  (5) CODEX-571 (a debug build aborts on a companion of level 0): the agent says if it has the same cause; it fixes it
  only if the fix is in the files it already changes. (6) The screen-test rows that show a druid's companion run again
  and are green; one new row covers the open line.
- **Print.** A paper sheet may carry an empty line to fill in by pencil. The agent takes the smallest form that the
  existing print block allows, and shows it in the receipt.

## D-50. Operator ruling on E3.5: the three rows are allowed; the pick screen goes to STC-53 (2027-01-02)

The lead asked (options 1 to 3, `progress.md` "Open blockers", E3.5). The operator, 2027-01-02, verbatim: *"Allow the
three rows in your compare file. The pick screen goes to STC-53. My pick."*

- The three rows of `artifacts/epic_3/E3.5_cycle_receipt.md` ("The rows for the operator") are ruled: operator-2
  `ability.obsessive` (held / absent), `skill.knowledgeengineering` (9 / 11), `skill.knowledgeengineering.misc` (7 / 9).
  They go in by the tool that owns the lists (`scripts/oracle_harness/pcg_import_parity/ruled_rows.py`), not by a hand
  edit of the file in the outbox. This replaces the sentence of D-43 that no agent adds them: the operator has ruled.
- The pick screen (a gnome made in the app names the Knowledge skill) is not STC-52 work. It gets its own card with the
  tag `STC-53-intake`, a line in `forward-scope-register.md` and a row in `later_package` of the card plan.
- E3.5 (CODEX-537) closes when the rows are in, the desktop parity gate shows no operator-2 failure, and the receipt
  says so. The operator-3 failure of that gate is CODEX-560 and is not this card's.
