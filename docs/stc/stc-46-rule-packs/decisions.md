---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: decisions
date: 2026-12-05
status: planning — §1 to §4 are operator rulings; §5 holds lead defaults the operator may overrule
---

# STC-46 Decisions

Rulings are quoted from the operator's session of 2026-12-05 (`intake.md`). Quotes are cut with `[…]` where they
named a third-party game. The operator shared some of these as instincts, not orders (*"do take what i'm saying
as an order, i'm just sharing my instincts"* — the operator meant *not*); each became a ruling when the operator
chose it from a list or confirmed it.

## §1 Names

1. **No third-party game name in new work.** *"I just didn't want a copyrighted term to show up, that way i don't
   have to explain anything to anyone who might just set a bot to crawl public repos looking for terms."* New code,
   docs, tests, fixtures, data and commit messages name no third-party game. The packs are **Pack A** and
   **Pack B**; which is which stays out of this repo. Pathfinder 1e and Starfinder 1e are named (*"pathfinder and
   and starfinder are largely ogl"*).
2. **New work only; history stays.** *"i think we start with new work only for now."* *"Let's get this
   add-on/3rd party stuff working properly. Then we can go back and clean up current. I'm not going to sweat
   history."* Files that name a game today are not cleaned in this package.
3. **Engines are named by how the sheet works.** *"instead of calling calling an adapter "[…]" or "[…]", we might
   call it D6 Variant A."* Then: *"My main point in calling out dice was not that it was a dice-based engine."*
4. **Describe packs by function only** (relayed by the Pack A lead session): a rule system that does not ship with
   the app; third parties can write, give away or sell packs. No book content goes into this public repo.
5. **The app is always free.** *"this will always be free, never money involved."*

## §2 Shape

1. **Build beside; prove with Pack A.** *"My first thought is to build the package system up next to what we
   already have. And instead of rearranging pathfinder or starfinder - we use [Pack A] to prove it out. A brand
   new game that doesn't have thousands upon thousands of data points."*
2. **Not a month.** *"i really do not want to spend a month rearchitecting what is already nearly working."*
3. **One open pack per game system; closed content in add-on packs** (later). *"i want to include a pack that
   covers each game systems ogl content. And then packs for the non-open stuff. This also lets us have multiple
   channels working on game systems independently without having to worry about stepping on toes."*
4. **No book filter in an open pack.** *"we will not be splitting hairs on ogl books. all or nothing."*
5. **Packs on packs are later.** *"No. We will do packs on packs later."*
6. **The PCGen game modes come in later as bundled packs.** *"I want to get to a place where we can bring those
   in, but think we should do those more as the bundled package system."*

## §3 Definition of Done (operator, 2026-12-05)

*"we update the ui to include adding in packs. The default is defining a github repo that can be pulled from. The
secondary path is uploading a single file. We use what is built by [Pack A] as our tests. We must also produce
strong documentation and rules on how new packs can be built. When we build new packs we should follow those rules.
I'm sure that will evolve once we get into it but keeping strong requirements documentation for the pack system is
critical."*

| # | Item | Ruling |
|---|---|---|
| 1 | The UI adds packs: a GitHub repo (default), one uploaded file (second) | quote above |
| 2 | The tests use Pack A's built file, pulled from its private repo | *"yes, with a key or we could start with a login passthru of some kind"* |
| 3 | The pack rules in `docs/packs/`, with their own section in the repo README | *"document lives under docs/packs and needs it's own special section in the readme"* |
| 4 | Make and print a Pack A character from the loaded pack | *"yes"* |
| 5 | The rules as a JSON Schema; one checker run by the app on every import and by each pack repo | *"i think a checker program is probably a good idea."* |
| 6 | A small made-up example pack | *"yes, include 3 and 4"* |
| 7 | An "AI start here" page | the same |

STC-46 leaves Pathfinder files alone (§2.1). The two share the version, `verify.sh`, the PR check and the test
list. Operator, 2026-12-05: *"Make sure our epic orders are such that we do work that is blocking stc47 first. When
that is cleared we can start that to run in parallel."* So Run 0 (`epic-breakdown.md §0`) goes first, and STC-47
starts after E0.MC.

## §4 Behaviour rulings

1. **Screens:** default build screens drawn from the pack's build steps; the pack may describe its own sheet
   layout; pack-defined build screens are later (operator chose option 2). A pack describes screens as data, never
   as code.
2. **Saved characters follow the newest pack** (operator: *"1"*). A record the character uses that the new pack
   no longer has shows a warning on that line. No old pack versions are kept.
3. **Rules version `major.minor`** (operator: *"1"*). The app loads a pack whose major matches its own. Newer
   pack → "update the app"; older major → "the pack maker must update it".
4. **Maker and licence are required and shown** on the pack's info screen and at the foot of the printed sheet;
   no "I accept" step (operator: *"1"*).
5. **Trust** (operator: *"All those sound good"*): data only; a size limit; no web address followed; no file
   paths; PNG or JPEG images only, with their own limit; every record checked before anything loads; one bad
   record refuses the whole pack with a list of every error.
6. **Keys for private repos are in this package.** The key is kept in the system's key store, never in a plain
   file, a saved character or a log.
7. **Three kinds of pack maker** (operator: *"both really … Ideally we are going to produce something that someone
   could feed into an ai to do most of the heavy lifing"*): by hand, by forms, by an AI. The CMS is later; the
   JSON Schema is its door.

## §5 Lead defaults (LEAD, 2026-12-05; the operator may overrule each before launch)

| ID | Default | Why | Alternative not taken |
|---|---|---|---|
| D-1 | Folder `docs/stc/stc-46-rule-packs/`; branch `tranche-46`; board `./kanban.md` | the overlay's naming; a function name | — |
| D-2 | Launch after STC-45 merges to `develop` | STC-45 edits `game_system.rs`, the landing screen and the print model | launch beside STC-45 with a file fence |
| D-3 | The pack file stays draft-0's form: a gzip tar named `<pack_id>-<version>.codexpack`, with a SHA-256 list of its members | Pack A already builds it; its v0.1.0 release carries one | one JSON file (images would need base64) |
| D-4 | **Write scope in the Pack A repo for E4 only:** rename fields to rules 1.0, add maker and licence, shape its sheet layout, run the shared checker, release `v0.2.0`. No book re-reading, no new records. **Widened by the operator on 2026-12-07 (E4.1's blocker, ruling (a)):** Pack A may also add the records that name the values its derived values read: a `derived_value` or `track` for the threat level set at creation, and one `slot_container` for worn armor, with Pack A's armor given `slot` and `values`; the 4 context names become text-only. Still no book re-reading and no other new record. **Widened again by the operator on 2026-12-07 (E4.4's blocker, ruling (a)):** lane `packa` may write the one text-kept effect that is a plain number on an engine value (a `constellation_node`, extra key `regenerates_out_of_combat`) as a rules 1.0 `add` in `effects` (1 record; the regeneration stays text), and release `v0.2.1` with one `.codexpack` asset. The 2 other in-reach effects (`feature` `when` 1; `action` `value_text`+`when` 1) stay text: in reach, kept text, a play-time condition the engine does not compute. No other record change | Done item 2 needs a Pack A file that passes the checker; Pack A is private | the operator does E4 by hand. **Needs an operator yes** |
| D-5 | The rules are JSON Schema (2020-12) files under `docs/packs/schema/`, rules version `1.0` | one schema feeds the checker, form tools and an AI (§4.7) | rules in prose only |
| D-6 | The checker is one Rust crate, `crates/codex-pack` (library + binary `codex-pack-check`). The app links the library; a pack repo installs the binary with `cargo install --git` from a tagged commit of this repo | one program, the same answer everywhere | a Python checker (the app cannot link it) |
| D-7 | The new engine is the crate `crates/formula-sheet`; the engine name is `formula-sheet`. Today's Pathfinder engine is called `level-table` in docs only; its code is not renamed here | §1.3; build beside (§2.1) | one crate for checker and engine |
| D-8 | The name guard checks the new folders against a list of SHA-256 hashes of lowercased words, not the words | a word list in a public repo is the thing a crawler finds | a word list kept outside the repo (CI would need a secret) |
| D-9 | GitHub access by a pasted key (a fine-grained read-only token) in this package; GitHub sign-in is later | sign-in needs an OAuth app the operator registers | sign-in now. **The operator may choose sign-in by registering the app before launch** |
| D-10 | The key store is the `keyring` crate (the OS's own store) | §4.6 | a file encrypted by the app |
| D-11 | A GitHub pack source is the repo's latest release, which must carry exactly one `.codexpack` asset. The app checks it at each start; on any failure it keeps the last pack it pulled and says why | the ruled import method; Pack A's release already has this shape | a branch or a tag the user names |
| D-12 | The app keeps one file per pack in its data folder: `packs/<pack_id>.codexpack`, plus where it came from | §4.2: newest only | keep old versions |
| D-13 | A pack character's save sets `game_system` to the pack id and adds `pack: {id, version, rules_version}`. Old saves are unchanged | the envelope already keys on `game_system` | a new envelope version |
| D-14 | "Make a character" = the pack's build steps to the end of creation. Growth after creation (spending points) is later | Done item 4 says make and print | growth in this package |
| D-15 | A formula that holds a die is printed as text, never rolled | the app prints the rule; it does not simulate play | a roll button |
| D-16 | Limits: 50 MB per pack, 5 MB per image, 20,000 records per pack. Estimates, set in the schema and changed only by a rules version | §4.5 | no limits |
| D-17 | The example pack is invented (names, numbers, text), lives as source under `docs/packs/example/`, and the tests build it with the checker at run time; no built file is committed | Done item 6; nothing binary in docs | a committed `.codexpack` |
| D-18 | The Pack A test reads `PACK_A_REPO` (owner/name) and `PACK_A_TOKEN` from the environment (a CI secret in CI). With either missing the test **fails**; it never skips. The local checkout, for E4 only, is `CODEX_PACK_A_DIR` | the repo name stays out of this repo; a skipped test is a hole | a skip without the secret |
| D-19 | Tiers: `fable` for every merge check (`*.MC`) and E7.1; `opus` for implementation; `sonnet` for well-specified mechanical cards; no `haiku` card (every card may wait on a build) | STC-45's tiering; the operator's global tiering | — |
| D-20 | Pack B and its code in the app are untouched. Its cleanup is later (§1.2) | §1.2 | — |

## §6 Standing rules carried

`workflow-instruction.md §12` holds them: one writer per tree; never `git stash`; RED before dispatch; zero tests
is a fail; every figure with its command and denominator; a test adds its inventory row; no package name in code;
the 7-day rule and the 1.5 rule; merge checks on the top tier; the script reads the board.

## §7 Corrections to the intake

| # | The intake said | The repo or pack says | Checked by |
|---|---|---|---|
| 1 | Only Pack B has a sheet field map | Pack A has 119 `sheet_field` records with `sheet_page`, `position`, `section`, `filled_by` | `python3 -c "import json;print(len(json.load(open('src/sheet_field.json'))))"` in `$CODEX_PACK_A_DIR` → 119 |
| 2 | — | `LandingScreen.tsx` already lists a coming-soon tile for Pack A's game under a hard-coded id (`RuleSetId`, line 14) | `sed -n 14p apps/desktop/src/characterHub/LandingScreen.tsx` |
