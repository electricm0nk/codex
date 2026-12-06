# STC-46 intake (version 0.46)

Notes for the requirements intake of a new STC-46 package. The operator opens the package. These are first notes:
the operator said *"Let's write up notes for us to refine later."* Nothing here is scoped or accepted.

The number is used again. The first STC-46 of this repo moved to its own private repo on 2026-12-03
(`stc-45-abilities-feedback/decisions.md §11d`); this repo has no `tranche-46` branch.

## Names in this note

This repo is public. Operator, 2026-12-05: *"I just didn't want a copyrighted term to show up, that way i don't have
to explain anything to anyone who might just set a bot to crawl public repos looking for terms."* So this note names
no third-party game. The two third-party packs that exist are **Pack A** and **Pack B**; each lives in its own private
repo, and which is which is kept out of this repo. Pathfinder 1e and Starfinder 1e are named: they are largely open
game content (operator, 2026-12-05). Quotes below are cut with `[…]` where they named a third-party game.

## Operator rulings (2026-12-05)

1. **New work only.** New code and new docs name no third-party game. Engines are named by how the sheet works.
   Files that name one today stay as they are for now. *"Let's get this add-on/3rd party stuff working properly. Then
   we can go back and clean up current."* The app's existing Pack B code is to be fixed later.
2. **No history rewrite.** *"I'm not going to sweat history."*
3. **Closed-licence content goes to private repos.** Pathfinder and Starfinder are largely open content. The parts
   under closed copyright are to be parted out as add-on packs in private repos (operator: *"That's why i want to part
   out these overlays to be in private repos."*).
4. **Pack A has nothing in the app.** What is public about it is a "coming soon" note.
5. **The app is always free.** No money is involved.
6. **Describe packs by function only** (relayed by the Pack A lead session): a rule system that does not ship with
   the app; third parties can write, give away or sell packs. Record no other motive. No book content goes into this
   public repo.
7. **One open pack per game system; closed content in add-on packs.** *"one of the things that i really hated about
   pathfinder in pcgen is that there are 100s of books and they all of this book is a prereq of that book - it's a
   major pain.  So as we are talking about these extra sources, i want to include a pack that covers each game
   systems ogl content.  And then packs for the non-open stuff.  This also lets us have multiple channels working on
   game systems independently without having to worry about stepping on toes."* An add-on pack needs only its game's
   open pack (the lead's reading: two closed books that need each other share one add-on pack).
8. **No book filter inside an open pack.** *"we will not be splitting hairs on ogl books.  all or nothing.  we will
   have the ability to do that with 3rd party publishers though through the private repos."* The choice of
   closed content is made by which add-on packs are loaded.

## The operator's words (2026-12-05, in the STC-45 session)

> "while we are working on STC-45, I want to make some notes for our next run.  We move STC-46 to a different repo,
> so I'd like to make a new STC-46.  The objective here is the concept of allowing the import of 3rd party game
> systems.  Let's write up notes for us to refine later.  I'd also like to get our repo situated so that the engine
> is very much distinct from the game system data.  We should be able to be in a place where there is no problem
> working on additional game systems at the same time.  We already have […] as 3rd party rules libraries that
> finished their initial runs, so we need to develop the front end engine so that it can connect to them."

## Objective

1. **The app imports a game system that does not ship with it.** A third party builds the rules as a pack; the app
   loads the pack and makes characters with it.
2. **The engine is separate from the game system data.** A change to one game system does not touch the engine or
   another game system.
3. **Two or more game systems can be worked on at the same time** with no file conflicts.
4. **Packs can sit on top of packs.** An add-on pack adds records to a base pack (ruling 3). *Later, not this package*
   (operator, 2026-12-05: *"We will do packs on packs later"*).
5. **The app connects to the two packs that exist:** Pack A and Pack B.

## Items

1. **The app imports third-party rule packs.** Moved here from `stc-47-intake.md` item 6 (operator ruling of
   2026-12-03, relayed). Two import methods were ruled then: (1) upload one pack file; (2) name a GitHub repo whose
   release files the app checks at each start. Source: the Pack A repo's intake rulings 6, 9, 11, 12 (not re-read
   for this note).

   The format today is "draft-0", set in the pack repos, not here. One `MANIFEST.json` (pack_id, name, version,
   format, kinds with counts) and one JSON array per kind. Records carry `effects`, `choices` and pointers
   `{kind, name}`. Each formula is kept twice: as printed text, and as a `formula` string. Nothing evaluates `formula`
   today. Packs hold creation steps as records and (Pack B) a map of which record or formula fills each box of the
   blank sheet. They hold **no screen design and no page layout**; those are still to be designed. Source: the Pack A
   lead session, 2026-12-05; authority in each pack repo's `decisions.md`.

2. **One folder line for each game system; the engine has none of their names.** Moved here from
   `stc-47-intake.md` item 5 (Pathfinder behind its own folder line), and made wider by the operator's words above.
   Today Pathfinder data sits directly under `data/`, beside a folder for Starfinder and one for Pack B's game
   (`ls data`). First measures on `tranche-45` at `150ff60947`, files that hold a game system's name in any letter
   case, of all `.rs`, `.ts` and `.tsx` files in the folder
   (`grep -rli <name> <folder> --include=*.rs --include=*.ts --include=*.tsx | wc -l`; the total is
   `find <folder> -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' \) | wc -l`):

   | Folder | Files | pathfinder | starfinder | Pack B's game |
   |---|---|---|---|---|
   | `src` | 434 | 88 | 27 | 22 |
   | `apps/desktop/src-tauri/src` | 95 | 41 | 30 | 19 |
   | `apps/desktop/src` | 584 | 51 | 48 | 47 |
   | `crates` | 284 | 122 | 48 | 4 |

   This counts a name in a comment or a test the same as a name in a rule. It is a first size, not a work list.
   The older measure (literal path hits: `data/corpus` 182 code files, `data/sheet_rules` 56, `data/rules_tables`
   15) is the Pack A session's and was not re-run. Runs after STC-45 merges, because STC-45 edits the same files.

3. **The front end connects to a pack.** New, from the operator's words above. The app's screens (make a
   character, pick choices, the sheet, print) read their steps from the loaded game system, not from screens written
   for one game. Not measured: how many screens are written for one game today.

4. **Connect the two packs that exist.** Both are released at v0.1.0, as reported by their sessions on 2026-12-05
   (not re-run here): Pack A 42 kinds, 1,620 records; Pack B 62 kinds, 1,202 records
   (`python3 -c "import json;m=json.load(open('src/MANIFEST.json'));print(len(m['kinds']),sum(m['kinds'].values()))"`
   in each pack repo). Each repo has `scripts/pack_check.py`, `scripts/pack_build.py` (one `.codexpack` file) and
   tests. Nothing in the app reads a pack yet.

   The app keeps its own copy of Pack B's records and code. The pack began as a copy of the app's records and was
   then re-read against the book, so the two copies will drift. The app's code holds things the pack does not:
   arithmetic, form logic (picks-left counters, defaults, shop model), and 8 rulings where the book is silent. Those
   rulings must move into the pack as records before the app copy can go (ruling 1: later). Source: the Pack B
   session, from its E3.3 cycle receipt (read the app at `bd0c151331`).

5. **Add-on packs.** Later, not this package (operator: *"We will do packs on packs later"*). New, from ruling 3. An add-on pack names the base pack it needs and the versions that work.
   Open: may it change or remove base records, or only add; which pack wins when two add-ons touch one record
   (`data/supersession-register.json` already says which printing wins between books); what a saved character
   records about its pack stack.

6. **More bundled game systems from the PCGen data.** New, operator 2026-12-05: *"pcgen has a bunch of other game
   systems.  WE only did the two big ones.  I want to get to a place where we can bring those in, but think we should
   do those more as the bundled package system."* The pinned oracle has 18 game modes besides the shared and test
   folders (`ls $PCGEN_REPO_DIR/system/gameModes`). LST files per data folder
   (`find $PCGEN_CORPUS_ROOT/<folder> -name '*.lst' | wc -l`, pin `7f818006e3`): `pathfinder` 2,939; `35e` 1,296;
   `3e` 918; `modern` 462; `starfinder` 131; `pathfinder_pfs` 110; 9 more folders of 18 to 106 files each;
   `pathfinder_2e` 47; `5e` 33. Most are d20-family and written in the LST format the converter already reads, so
   the lead expects them on the level-table engine, each a bundled base pack made by one converter pass per game
   mode. Not checked: how much of each game mode's own rules (stats, BAB and save tables, bonus types) the engine
   reads from data today versus hard-codes for Pathfinder; 5e and Pathfinder 2e are not d20-family in that sense.
   Names: some of these game modes are not open content; ruling 1 applies to them.

## Direction (operator, 2026-12-05)

**Build beside, prove with Pack A.** *"My first thought is to build the package system up next to what we already
have.  And instead of rearranging pathfinder or starfinder - we use [Pack A] to prove it out.  A brand new game that
doesn't have thousands upon thousands of data points."* Pathfinder, Starfinder and Pack B stay on today's load path
for now; the pack path is built beside it. Pack A needs the formula-sheet engine, so this package builds that engine,
sized by what Pack A needs.

**Done, first draft:** *"we update the ui to include adding in packs.  The default is defining a github repo that
can be pulled from.  The secondary path is uploading a single file.  We use what is built by [Pack A] as our tests.  We
must also produce strong documentation and rules on how new packs can be built.  When we build new packs we should
follow those rules.  I'm sure that will evolve once we get into it but keeping strong requirements documentation for
the pack system is critical."*

1. The UI adds packs. Default: name a GitHub repo the app pulls from. Second: upload one pack file.
2. The tests use the pack file Pack A builds.
3. Strong documentation and rules for building a pack. New packs follow them. The rules will change as the work goes
   on; the requirements document is kept current.
4. Making and printing a Pack A character from the loaded pack (answer A below).
5. The pack rules as a JSON Schema plus plain-language docs in `docs/packs/`; the checker's errors say what is wrong,
   where, and how to fix it, so a person or an AI can build, check and fix in a loop.
6. A small made-up example pack in `docs/packs/`: invented names, no book content; it is also the public test pack.
7. An "AI start here" page in `docs/packs/`: what to read in which order, and the steps from a book to a pack.
   Operator on 5 to 7: *"yes, include 3 and 4"* (the lead's items 3 and 4 were the example pack and this page).

Answers on this draft (operator, 2026-12-05):

- **A. Done includes making and printing a Pack A character** from the loaded pack. Operator: *"yes."*
- **B. Tests pull Pack A's release from its private GitHub repo** at run time; no book content is committed here.
  Operator: *"yes, with a key or we could start with a login passthru of some kind."* For people: GitHub sign-in or
  a pasted key. For CI: a key held as a CI secret (CI cannot sign in).
- **C. The pack rules live in `docs/packs/`, with their own section in the repo README.** Operator: *"document lives
  under docs/packs and needs it's own special section in the readme."* **One checker program** enforces them: the app
  runs it on every import and refuses a pack that fails; each pack repo runs the same checker before release.
  Operator: *"i think a checker program is probably a good idea."* Today each pack repo has its own check script,
  which is how the two packs drifted apart; Pack A is brought to the shared rules in this package, Pack B later.

**Keys for private repos are in this package.** The GitHub import accepts a key or a sign-in for a private repo
(Pack A is private). The key is kept in the system's key store, never in a plain file, a saved character or a log.
If a key stops working, the app says so and keeps the last pack it pulled.

**Screens: default build screens; the pack may define its sheet layout** (operator chose option 2, 2026-12-05). A
pack describes screens as data, never as code: a pack from outside may not run code in the app. The app has screen
pieces (pick list, point-buy row, node graph, gear slots, text box, two-value track). Build screens are the app's
default screens, drawn from the pack's build steps. The printed sheet may follow a layout the pack describes from the
app's sheet pieces; with none, the app prints a default sheet. Pack-defined build screens are a later package. What
exists: print already goes `layout/<system>.rs` -> `SheetDocument` (`apps/desktop/src-tauri/src/print/model.rs`)
-> one shared Typst frame, so a pack layout is a data form of one `layout/` file. The checker refuses a layout that
names a piece the app does not have.

**An idea to explore: a small CMS.** Operator: *"i'm kind of having thoughts of a little cms type system.  not sure
if there are opensource plugins we could leverage."* Then, on which CMS: *"both really.  it would be nice to offer
advanced ability to those that want it/can use it.  But also easier paths for those that don't have the energy or
knowlege.  Ideally we are going to produce something that someone could feed into an ai to do most of the heavy
lifing (as we are doing with the entire project)"*. Three kinds of pack maker: one who writes the JSON by hand; one
who uses forms (a CMS that edits a pack repo's JSON, or screens drawn from data); one who hands the rules to an AI.
The lead's proposal: write the pack rules as a JSON Schema, so one schema serves the checker, a CMS's forms and
later the app's screens; the desktop app already depends on `ajv` (a JSON Schema checker) and
`@mdxeditor/editor` (`apps/desktop/package.json`). Candidate tools, named from memory and not checked: Decap CMS and
Sveltia CMS (edit JSON in a GitHub repo through a web page); JSON Forms and react-jsonschema-form (draw forms from a
JSON Schema). The CMS itself is later; the schema form of the rules is the door to it.

**Later, not this package: a pack listing.** Operator: *"we could provide a system for game developers to advertise
their packs.  i would think they could do this as simply as just letting adding/selling distinct keys to a github
library."* The app stays free (ruling 5); any sale is between the pack maker and the buyer.

## The working model (talk of 2026-12-05, not yet ruled)

The operator's frame: *"i really do not want to spend a month rearchitecting what is already nearly working."* The
operator shares instincts, not orders; this model is the lead's reading of them.

**What the app already has.** `src/rules_core/game_system.rs` keys data roots by a `GameSystem` enum.
`apps/desktop/src-tauri/src/rule_system_adapter.rs` has a `RuleSystemAdapter` trait, one implementation per system.
Pathfinder and Starfinder share one engine. Pathfinder data is already one folder per book (`data/corpus/<book>`),
and `data/supersession-register.json` already says which printing wins. So the app is part of the way there.

**Three layers.**

| Layer | Lives in | Holds |
|---|---|---|
| Engine | the app | how a sheet is worked out; no game names, no book text |
| Base pack | bundled with the app, or a private repo | a game's names, text and records; names the engine it needs |
| Add-on pack | a private repo | more records on top of a base pack (closed-licence books on top of open Pathfinder) |

Pathfinder 1e and Starfinder 1e become *bundled* base packs: they load the way any pack loads. The operator's first
idea was a shared base pack under both; what they share is d20 rules logic, which is engine code, so that base is an
engine, not a pack.

**Engines are named by how the sheet works, never by a game.** Operator: *"we might call it D6 Variant A."* The dice
were only an example; the point is a name a crawler cannot match. The lead proposes function names (for example
"level-table"). The app is a paper sheet maker; it prints rules and does not run play, so an engine needs only what
computes and prints the sheet.

- **Level-table engine:** class levels, level tables, bonus-type stacking. Pathfinder, Starfinder. Exists in Rust;
  stays there. Moving Pathfinder rules into pack data is the "month" path and is not proposed.
- **Formula-sheet engine:** abilities, formulas, resource tracks, growth by spending points. Both third-party packs.
  Does not exist. This is the largest new work.

**What the formula-sheet engine must express**, from the two pack sessions' readings of their records (2026-12-05;
shapes only, no book values):

| Need | Pack A | Pack B |
|---|---|---|
| Formulas: `+ - * /`, round up/down, min, max, floor value | yes | yes |
| Read a field of worn gear | yes | yes |
| Pick a term by an earlier choice | yes | — |
| Effects: add, set, with a cap, a minimum, a condition | — | yes |
| Highest-of / worst-once over many sources | — | yes |
| Two-value tracks (current / max); a value read from the *current* side; a max lowered for good by other records | yes | yes |
| Slot containers (a base gives N slots, options fill them, mounts add bases) | yes | yes |
| Growth by spending points | on a node graph | by cost table; more than one role, each with a rank |
| More than one build method, each an ordered step list | yes | yes |
| Fixed kits with either/or picks; money budgets, one part use-or-lose | partly (kit or money) | yes |
| Repeatable write-in entries; roll tables whose result is text | — | yes |

Several rows (conditional effects, highest-of stacking, gear containers) look like things the level-table engine
already does for Pathfinder. Whether that means one engine with parts, or two engines, is open.

## Questions: settled and open (2026-12-05)

- **One engine or two.** For this package: the formula-sheet engine is built beside the level-table engine
  (Direction). Whether they merge later is for a later package.
- **Must the formula-sheet engine land in this package?** Yes, sized by Pack A (Direction).
- **Engine names.** By function; the list is to be set. Lead proposal, not ruled: `level-table`, `formula-sheet`.
- **The guard (lead proposal, not ruled).** A verify stage fails when code in the new pack and engine folders names
  a third-party game (ruling 1: new work only, so it covers new folders only).
- **The pack format.** Owner: this repo (`docs/packs/`, answer C).
  **Version rule, ruled 2026-12-05 (operator: *"1"*):** the rules version is `major.minor`. A minor change only adds;
  a major change may break packs. The app loads a pack whose major matches its own. A pack with a newer version than
  the app gets "update the app"; a pack with an older major gets "the pack maker must update it". The checker tells a
  pack maker what changed at a major step. The two packs differ in field names today; the app
  needs one contract.
- **Are the games that ship with the app (Pathfinder 1e, Starfinder 1e) also packs?** Later. They stay on today's
  load path in this package (Direction); the working model says they become bundled open packs after.
- **Level-table engine reads its game mode from data.** Later, with item 6. For item 6 to be cheap, a new game mode
  must be a data folder plus a converter pass, with no new engine code. How far the engine is from that is not
  measured.
- **Which closed-licence content parts out first** (ruling 3). Later; not in this package.
- **Where the line is.** Which crate or folder is "engine", and the check that fails the build when engine code
  names a game system (a control, not a warning: AGENTS.md rule 8). The same check can hold ruling 1 for new code.
- **Order against STC-47.** Building beside (Direction) leaves Pathfinder files alone, so the two need not wait on
  each other. The folder move (item 2) is the part that collides, and it is later. To confirm when scoped.
- **Licence: ruled 2026-12-05 (operator: *"1"*).** The checker refuses a pack with no maker name or no licence. The
  app shows the maker and the licence on the pack's info screen and in a small line at the foot of the printed sheet.
  No "I accept" step. The packs have no such field today (draft-0).
- **Trust: ruled 2026-12-05 (operator: *"All those sound good"*).** The checker guards the door. Data only: JSON and
  plain text, nothing that runs. A size limit per pack (first figure 50 MB, an estimate, to set in the rules). The app
  follows no web address found in a pack. No file paths. Images only as PNG or JPEG, with their own size limit. Every
  record is checked against the schema before anything loads; one bad record refuses the whole pack, with a list of
  every error. No partial load.
- **Saved characters: ruled 2026-12-05 (operator: *"1"*).** A character always uses the newest pack loaded. A record
  the character uses that the new pack no longer has shows a clear warning on that line; nothing breaks. No old pack
  versions are kept. Still open: what the save file records (pack id and version, for the warning text) and what
  shows when the whole pack is gone.
- **Work at the same time.** What proves it: two game systems changed on two branches merge with no conflict.

## Not in this note

No scope, no cards, no sizes, no Definition of Done. Those come with the package.
