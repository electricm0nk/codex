---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
board: local-file ./kanban.md
target_version: 0.45.0
artifact_type: scope-draft
date: 2026-12-03
status: accepted — operator, 2026-12-03: "approved". The author's defaults of §5 stand unless the operator overrules one (decisions.md §12).
---

# STC-45 Scope Draft — Abilities Feedback, Import and Editor

## 1. The request (operator, 2026-11-30 to 2026-12-03; `./intake.md`)

STC-45 is the operator's feedback round on SD-43, plus what the operator found on 2026-12-03 when importing
two real PCGen characters. Eight intake items:

1. The Class Features choice sites SD-43 did not reach (42 lost to the converted data, 6 behind a gate no
   character can meet).
2. SD-43's seven planned deferrals, each ruled on 2026-12-03: the app polices counts and the Custom tab adds
   to a count (no retraining, no replace action, no "ignore the budget" switch); an Abilities tab for
   Starfinder; the Cyberpunk RED choice gaps; a pick taken more than once; Drop and Discard of a container;
   an emptied container joins its stack again.
3. Seven process changes from the STC-44 retrospective.
4. MDXEditor in every text box; it replaces the CodeMirror editor.
5. A PCGen import never fails: what it cannot place is listed in the notes under "Import Errors" and can be
   reported through the report API. Our own committed test set, one character per class. Drizzt Do'Urden as
   a starter character.
6. An imported sheet agrees with PCGen on every value it prints. Weapons show to-hit, iterative attacks and
   range bands.
7. The import puts each thing in its own field; items match our records; the two books the testers need come
   in; two censuses size the rest (which is STC-47).

8. Spells: a spellbook has a capped "add" way and an uncapped "copy" way; spells known are capped; the printed spell page has per-day numbers and tick
   boxes; the add-spell window filters by level, school and domain; the Spells tab has a section per level and
   shows component codes; a spell an item gives is listed and printed.

**Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`):** items 5, 6 (the PCGen agreement; weapons stay here, Epic 3) and 7 (the import work of Epic 4),
and the rest of item 2c's Starfinder half (E6.4's 17 open census rows; E6.5, skill ranks). They are
`../stc-47-intake.md` items 9 and 10. The list above is the request as accepted on 2026-12-03.

The operator on verification: *"I probably won't do detailed cyberpunk testing until we are much closer to
workable in pathfinder. same for starfinder - I'll be relying on you to connect the dots using our lessons
learned."* So every card carries a proof that does not need the operator.

## 2. Measured baseline (2026-12-03, `origin/develop` `dbf1b52b66`)

Every count is re-run by Epic 0 before the work that depends on it; this table is the planning figure.

| Figure | Value | Command or source |
|---|---|---|
| Census sites the converted data cannot reach / engine gate | 42 / 6 | SD-43 E3.30, 2026-11-28; **not re-run**; `cargo test --locked -j 8 --lib ability_budget_class_features_census_every_class_granted_choice_site -- --ignored --nocapture` |
| Override flags | 10 | `awk '/pub enum OverrideFlag/,/^}/' apps/desktop/src-tauri/src/character_ledger.rs \| grep -c ','` |
| Custom grant targets | 3 kinds (`ability:<name>`, `hit_points`, `skill_points`) | `apps/desktop/src-tauri/src/character_custom.rs:302-310` |
| Non-test files with a plain `<textarea` | 7 | `grep -rIl '<textarea' apps/desktop/src --include=*.tsx \| grep -v '\.test\.' \| awk 'END{print NR}'` |
| Users of the CodeMirror editor | 4 | `grep -rIl MarkdownEditor apps/desktop/src \| grep -v 'test\|editor/' \| awk 'END{print NR}'` |
| Files that import `@codemirror`, `@lezer` or `marked` | 10, all under `apps/desktop/src/editor/` | `grep -rlE "from ['\"](@codemirror\|@lezer\|marked)" apps/desktop/src \| awk 'END{print NR}'` |
| Hard-coded class spell lists | 12 | `grep -n '_SPELL_LIST:' src/rules_core/rules_catalog/*/*_spell_list.rs \| awk 'END{print NR}'` |
| Book folders in our sheet rules | 37 | `ls -d data/sheet_rules/*/ \| grep -v '/_' \| awk 'END{print NR}'` (the intake's 38 counted the marker file `GENERATED`) |
| PCGen Paizo folders with a `.pcc` that we lack, by name / their data lines | 263 / 36,948 of 130,493 | `./intake.md` item 7, second measure; an estimate until E0.5 |
| PCGen's own Pathfinder / Starfinder test characters | 4 / 3 | `./intake.md` 5d |
| Local samples (never committed) | 2 operator files + 36 fetched | `ls ~/workspace/outbox/codex/samples/*.pcg \| wc -l`; `find ~/workspace/outbox/codex/samples/github -name '*.pcg' \| awk 'END{print NR}'` |
| Explained differences for Aonghus that pass today | 28 (20 `fixable`, 8 `codex-rule`) | `awk -F'\t' 'NR>1{c[$5]++} END{for(k in c) print c[k], k}' ~/workspace/outbox/codex/samples/parity/explained_desktop.tsv` |
| UI smoke rows | 238 | `python3 -c "import json;print(len(json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows']))"` |
| `character_hub.rs` / `CharacterSheet.tsx` lines | 25,920 / 4,719 | `wc -l` (the two files most cards touch; §6) |

**The findings that shape this package** (from the reference pass of 2026-12-03, `decisions.md §14`):

- **A comparison with PCGen exists and passes with known differences.** Rows marked `fixable` count as
  explained; a weapon Codex lacks is dropped from the comparison; damage, critical range and range are not
  compared. E1 turns it into a count that may only go down and must reach 0. (Reaching 0 was E4's job; moved to
  STC-47 by the operator, 2026-12-05, `decisions.md §15`. Here the count may only go down.)
- **Iterative attacks and Dexterity-to-damage do not exist in the engine.** They are built, not wired.
- **"The import never fails" is done by leaving out what the engine refuses, not by saving a character that
  does not compute.** Many callers assume every saved character computes.
- **The Pathfinder book pipeline cannot take a new book today:** its population is a frozen inventory whose
  producer is deleted, and the Player Companion line has no licence classification.
- **Removing the two count switches can break saved characters** (`ledger.json` holds the flag by name).

## 3. Epics

| Epic | Job | From |
|---|---|---|
| **C (chores)** | C0: launch. C1: version `0.45.0`, the release pointer, interim notes | chassis |
| **E0. Instruments and censuses first** | The wait helper; the busy mark in timing; the run script that reads the board at each step and runs `files_you_own.py` first; the six baseline values. Five censuses: books (PCGen against ours, by a mapping table), class spell lists, multiclass members, `.pcg` line kinds to app fields, equipment rows whose name is wrong. The table of counted things. The run plan | items 3, 5, 7 |
| **E1. The import test set and the comparison** | PCGen's export of every printed value, with range, and a PDF per character. The comparison compares every value and its difference count may only go down. Builds from real play, one per class, seeded random levels, six or more multiclass, a drow, Drizzt. The baseline difference table, which is the population E4 clears | items 5e, 5f, 6c |
| **E2. Counts, adds and picks (Pathfinder)** | The 48 unreachable choice sites. Custom tab adds for feats, ability pools and spells, each with a note that prints on the math sheet. Skill points and spells policed in the backend. The two count switches removed with saved files still loading. Repeatable picks | items 1, 2a, 2d |
| **E3. Gear and weapons** | Drop and Discard of a container; the re-merge. To-hit, iterative attacks, range bands and firearm lines on the tab and the printed sheet. Damage ability swaps. Critical range. Firearm attack terms | items 2f, 2g, 6a, 6d |
| **E4. The import** — Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not on the board | Class spell lists from every book; every class mix; the import leaves out what the engine refuses and lists it; "Import Errors"; the report prompt; languages, biography and notes in their own fields; wrong record names; item matching; a player's own item keeps its numbers; the path for a new book; the two books; Drizzt; then every difference of E1's table to zero | items 5, 6, 7 |
| **E5. One editor** | MDXEditor for bio, notes and the other text boxes; it replaces CodeMirror on the campaign tabs with wikilinks, image drop, autosave and the byte round trip kept; the printed sheet renders Markdown | item 4 |
| **E6. Starfinder and Cyberpunk RED** | (Cyberpunk RED deferred 2026-12-04, `decisions.md §4`; E6.4's 17 open rows and E6.5, skill ranks: Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).) The Starfinder choice census, the Abilities tab, exploits and drone picks, gates and counts, skill ranks. The Cyberpunk RED census, role sub-choices loaded, printed and asked for, cyberware removal, the deck, housing | item 2c |
| **E8. Spells** | What the tab, the window and the page show today, measured. Filters. A section per spell level, with component codes. Spellbook casters: no cap, per-day numbers. Item spells. The printed spell page with tick boxes | item 8 |
| **E7. Closure** | Final acceptance; retrospective; architecture docs; graphify last; PR `tranche-45` → `develop`, merged by the lead when green | chassis |

Order: E0 → E1 → (E2, E3, E5, E8 beside each other) → E6 → E7. (Before 2026-12-05: "→ (E4, E6) →"; E4 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).) The instruments and the test set come first
so that every fix has a failing comparison row before it starts.

## 4. Definition of Done

STC-45 is done when every row holds on `tranche-45` and every card is `complete`. Each row's command is in
`acceptance-and-verification.md`.

| # | Row | Proof |
|---|---|---|
| 1 | The class-feature census prints no `unreachable` row; `UNREACHABLE_CARDS` is empty or gone | E2.MC |
| 2 | Feats, ability pools, skill points and spells known and spells added to a spellbook (not spells copied into one, which have no cap) each stop at their maximum in the **backend**; a Custom tab add raises that maximum by its amount; many adds are allowed; each add's note prints on the math sheet next to the amount | E2.MC |
| 3 | `IgnoreFeatBudget` and `IgnoreAbilityBudget` are gone from the UI, the print and new saves; a saved character that holds one still loads and shows as over its maximum | E2.8 |
| 4 | A repeatable pick can be taken more than once, shows its count on the tab and the printed sheet, and its effect counts once per copy where the rule stacks | E2.10 |
| 5 | Drop keeps a container's contents inside it; Discard of a filled container asks "Empty first?" with Yes, No and Cancel; an emptied container joins its identical stack | E3.MC |
| 6 | Every weapon shows its total to-hit and each iterative attack on the tab and the printed sheet; every ranged and thrown weapon shows its range bands; a firearm shows its touch bands, misfire and capacity | E3.MC |
| 7 | **MOVED TO STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not a row of this package's closure.** **The comparison's difference count is 0** for every character of the committed set, with every printed value compared. A rule difference is allowed only as a named entry the operator ruled on | E4.MC |
| 8 | **MOVED TO STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not a row of this package's closure.** Every file of the committed set imports with an empty "Import Errors" section. For the local samples (Olaf, Aonghus, the 36 fetched files), the import succeeds and every listed error has a card that is `complete` or names a book that is STC-47's | E4.MC |
| 9 | **MOVED TO STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not a row of this package's closure.** No import ends in "Import failed" for a file PCGen itself loads. What is left out is listed under "Import Errors" in the notes, one line per thing; the user can approve one report through `send_report`; a build with no key says so | E4.5 |
| 10 | **MOVED TO STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not a row of this package's closure.** Languages, biography and notes from a `.pcg` land in `bio.json`'s own fields; no "Languages" or "Biography" custom feat is made | E4.6 |
| 11 | **MOVED TO STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not a row of this package's closure.** Adventurer's Armory 2 and Melee Tactics Toolbox are in our data with a licence classification; the Spider-silk Bodysuit and the Estoc resolve; the book census is committed with its per-book counts | E4.11, E0.5 |
| 12 | **MOVED TO STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not a row of this package's closure.** Drizzt Do'Urden is built in PCGen, imports, is a starter character that "Restore starter characters" restores, and his custom entries are listed with their notes; the exception is written in `docs/governance/ogl-pi-blacklist.md` | E4.12 |
| 13 | No file under `apps/desktop/src` imports `@codemirror/*`; the packages are out of `package.json`; every field of `decisions.md §8`'s list uses the one editor; the campaign tabs keep wikilinks, image drop, autosave, the read-only limit and the byte round trip; the printed bio and notes render Markdown | E5.MC |
| 14 | **Amended 2026-12-05 (`decisions.md §15`): the Starfinder census prints no site the player cannot pick or change other than the 27 rows named in `../stc-47-intake.md` item 10.** Before: The Starfinder census prints no site the player cannot pick or change on the sheet. (The Cyberpunk RED half was deferred by the operator on 2026-12-04, `decisions.md §4`; before that this row also read: the Cyberpunk RED census prints no choice that is saved and not shown, or given by a Rank and not asked for) | E6.MC |
| 15 | The seven process changes exist as mechanisms or as schema fields, each with its test | E0.MC |
| 17 | The add-spell window filters by level, school and domain. The Spells tab has one section per spell level, shows each spell's component codes, and has an Items section for spells an item gives, with uses per day | E8.MC |
| 18 | The printed spell page shows, per spell level, the number per day and that many tick boxes; for a caster who knows spells, the number known; each spell's component codes; each item spell's rule with its tick boxes. The app has no screen for choosing the day's spells | E8.6 |
| 16 | Full root and desktop suites, the frontend suite and the UI smoke rows this package adds are green at the final commit | E7.1 |

## 5. Decisions and defaults that need the operator's eye

Ruled by the operator on 2026-12-03: everything in `decisions.md §1` to `§11`. The author's defaults, used unless
the operator says otherwise (full table: `decisions.md §12`):

| ID | Question | DEFAULT |
|---|---|---|
| D-1 | How the import "never fails" | It leaves out the element the engine refuses, lists it, and tries again. It does not save a character that does not compute |
| D-2 | A saved character with a removed count switch on | It loads; its picks stay; the sheet shows it over the maximum until the player adds the amount or removes a pick |
| D-3 | "Ignore body slot limits" and "Ignore encumbrance" | They stay as they are |
| D-4 | The form of PCGen's values | The test reads PCGen's text export; a PDF of each character is made and kept beside it for a person |
| D-5 | The 8 `codex-rule` rows | Each is put to the operator once, with the rule quoted, at the E1.7 report |
| D-6 | The report's content | Item, spell, class, level, app and PCGen versions; never the name, bio, notes or the file. The user sees the exact text. One report per import. A list too long for 8 KB is cut with "and N more" |
| D-7 | Which printing of Drizzt | The 3rd edition printing, converted to Pathfinder 1e by the nearest class and feat of the same name |
| D-8 | The bug report form's text boxes | Not user prose; they stay plain |
| D-9 | AA2's third-party copyright line (Frog God Games) | The record it covers is left out and named in the book's licence file; the operator may rule it in |
| D-10 | The Starfinder count override | An add on the Starfinder sheet of the same shape as the Pathfinder Custom tab add |
| D-11 | Lifepath and STATs in Cyberpunk RED | Creation facts; not editable; not gaps |
| D-12 | Operator stops | None planned. The run stops only for the 7-day rule (§6) or a blocker only the operator can clear |

## 6. The 7-day run line and the hot files

A run past about 7 days is re-planned first (operator, 2026-11-30). This package plans **four runs**:

- **Run A:** C, E0, E1 (instruments, censuses, the test set).
- **Run B:** E2, E3, E5, E8 (four lanes beside each other).
- **Run C:** E6 (E6.1 to E6.4 as landed, and E6.MC). Was "E4, E6": E4 and E6.5 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).
- **Run D:** E7.

E0.P writes the projected length of each run from measured per-unit cost. If a projection passes 7 days, or
E1.7's difference table (E4's population; E4 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`)) or E0.5's census multiplies a population by more than 1.5, the lead stops and re-plans
with the operator before dispatch (`workflow-instruction.md §12.2`).

**Hot files.** `apps/desktop/src-tauri/src/character_hub.rs` and `apps/desktop/src/characterHub/CharacterSheet.tsx`
are touched by cards in five epics. Each has a single token in the run script (`hub`, `sheet`): one card holds
it at a time. This is a control, not a warning.

## 7. Non-goals

- Retraining and a replace-a-pick action (ruled out, `decisions.md §2`).
- Every Paizo Pathfinder 1e book beyond what the test characters need, and every other publisher: STC-47
  (`../stc-47-intake.md` items 1 and 2; `decisions.md §11d`). STC-45 runs the census that sizes them.
- Tree views, the Stacks and Cost columns, and layout polish: parked by the operator until the hands-on round
  (`forward-scope-register.md §4`).
- Starfinder and Cyberpunk RED features beyond the choice gaps of item 2c.
- Test VMs, the operator's desktop, Proxmox host changes. **Lifted in part by the operator on 2026-12-03
  (`decisions.md §11e`):** the test guest is used as the fast lane for test runs (card C3). The rest stays out.
- A new report service: the import report uses `send_report` as it is.
- Committing any operator sample or fetched character file. They stay in `~/workspace/outbox/codex/samples/`.
