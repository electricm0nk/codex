> **Package copy (STC-52, cycle 0).** This is the read-only scout's record `p4-spells-print`, copied at package build on 2027-01-01.
> Its scripts are in `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/`. Every figure here is the scout's claim; `decisions.md` and `epic-breakdown.md` hold the figures the
> package author ran again. The name of another publisher's game is replaced by "the third built-in system", and its short folder word by
> `<t3>`; put the real folder word back before you run a command that holds `<t3>`. `<the tranche-52 worktree>` is the root of the
> worktree the scout read. The scout's proposed card names (A, B, C, S1, T1 ...) are not the package's card ids; see `card-plan.json`.

# P4 + ruling 13: a checkbox per known spell on the printed Pathfinder sheet (scout facts)

Read on branch `tranche-52`, nothing built or run except grep, python3 and `scripts/affected_tests.py` (it only prints).
Paths are relative to `<the tranche-52 worktree>`. Short names used below:
`SPELLS_RS` = `apps/desktop/src-tauri/src/print/blocks/spells.rs`, `SPELLS_TYP` = `apps/desktop/src-tauri/resources/print/looks/spells.typ`,
`PF_TESTS` = `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs`.
Counts come from `python3 <this folder>/p4count.py`, page estimates from `python3 <this folder>/p4pages.py` (run both from the repo root).

## 1. What the code does today

The print is made in Rust + Typst, not in the screen code. Path: `apps/desktop/src/characterHub/PrintDialog.tsx` ->
`boundary/saveSheetPdf.ts` -> `print/mod.rs` `sheet_document_at_root` -> `print/layout/pf1e.rs:52` `Placed::full("spells", blocks::spells)`
-> `SPELLS_RS` `pub fn spells` -> `SPELLS_TYP`. `spellsPerDayModel.ts` is a screen file; the print has its own copy of its id rule
(`SPELLS_RS` `per_day_id`, `known_id`).

Two places print spells:
- **Spells block**, in the section "Abilities and Feats" (ticked by default, `print/mod.rs` `PrintSections::FIRST_TIME`).
- **Spellbook block** (`SPELLS_RS` `spellbook`), one card with full text per held spell. Not ticked by default.

Both read only the saved picks, `loaded.spells_selected`. Neither asks for a class list. `class_spell_list_entries` is used only
to find the level of a spell that is already held (`SPELLS_RS` `spell_level`).

What the Spells block prints, per class:
1. class name and caster level;
2. a table, one row per spell level: Level, DC, Per day, "Known / Prepared", Used. "Used" draws as many boxes as the per-day count
   (`SPELLS_TYP` `box-count`, `used`);
3. the held spell names per level, run together in a paragraph with component codes, two levels side by side. **No box near a name.**

| Kind of caster | Example | What prints today |
|---|---|---|
| Prepares from the whole class list | druid, cleric | The level table with boxes. "Known / Prepared" reads `0 / 0`. **No spell name at all**, unless the save holds picks. |
| Prepares from a book | wizard | The level table with boxes; `n / m` counts; the book's spells as a run-together paragraph, no boxes. |
| Casts from spells known | sorcerer, bard | The same, with `n of N / m` where N is the engine's known count; names as a paragraph, no boxes. |
| Psionic | psion | Power points with one box per point; powers as a paragraph. |

The druid sample: its file has 3 `SPELLNAME` lines, all `CLASS:Druid`, `BOOK:Known Spells`, at spell levels 7, 8 and 9
(`grep -a '^SPELLNAME' <file>`). None of the 3 is on the repo's druid list (last lines of `p4pages.py`). A druid of class level 11
casts up to level 6 (`src/rules_core/pilot_compute/class_cleric.rs` `cleric_base_spells_per_day_table`, row 11, shared by the druid).
By the code, the import keeps them as Known for the druid (`crates/codex-ingest/src/pcg_import/map.rs` `read_spell`), so the print
shows these 3 and none of the spells the druid can prepare. They print at the lowest level of any class, under the note
"no spell list for this class", which is false for a druid (`SPELLS_RS`, `caster.lowest`).

## 2. Cause

Not a defect in the code: a default of an earlier package that the operator has now overruled.
`docs/stc/stc-45-abilities-feedback/decisions.md:297`, row D-19: *"Tick boxes: one box per spell per day at each level, printed in a
row beside the level"*, alternative not taken: *"A box beside each spell"*, who can change it: *"the operator, at the first printed page"*.
Commit e5987838c5c built it. Ruling 13 picks the alternative. D-18 in the same table made a caster with no book print numbers only.

Second cause, for whole-list casters: no code turns "knows its whole list" into spell rows. The only code that names these classes is a
list written by hand on the creation screen (`apps/desktop/src/characterHub/spellDialogModel.ts:49`, `WHOLE_LIST_CASTERS`, 7 names).
It lacks the adept, which the engine holds as a caster with no known table and no book
(`src/rules_core/pilot_compute/class_casting_tables.rs`, `CASTERS`, `Known::None, None`: antipaladin and adept).

**A rule can replace the hand list** (not tested): a class casts from its whole list when its engine rows hold a per-day count above 0, and
hold no `spells_known` row, no `spellbook_size` row, no `formula_book_size` row and no psionic `_manifesting` row. By the row ids in
`src/rules_core/pilot_compute`, this should select cleric, druid, paladin, ranger, warpriest, shaman, antipaladin and adept.
Risk: a book class whose size row is missing would print its whole list. Card 1's test guards that.

## 3. How long is the list? Facts and estimates

**Known list of a druid of class level 11 = 474 spells** (levels 0 to 6: 14, 89, 102, 95, 73, 56, 45). The full druid list is 547.
Command: `python3 p4count.py` (the main table plus the Advanced Race Guide rows, joined as `class_spell_list_entries` does). Same command, others:

| Class, castable levels at class level 11 | Spells |
|---|---|
| cleric, 0-6 | 619 |
| warpriest, 0-4 | 466 |
| shaman, 0-6 | 373 |
| ranger, 1-3 | 231 |
| paladin, 1-3 | 164 |
| antipaladin, 1-3 | 132 |

The castable levels in this table: druid and cleric are read from the engine's table; the others are my estimate from the rules.

The 474 come from 25 books: Core Rulebook 135, Advanced Player's Guide 60, all others 279 (same command; a spell printed in two books counts for the one the script reads first). I found no
"books this character uses" setting (grep for `enabled_books|allowed_books|active_sources|source_books|enabled_sources` in
`src/rules_core/character_input.rs` and `apps/desktop/src-tauri/src/character_hub.rs`: no hit). So "all books held" is the only list today.

**Pages, ESTIMATES** (`p4pages.py`: letter widths of the bundled font, 9 pt as today, box 0.34 cm as today, margins of `frame.typ`,
component codes assumed `(V, S, M/DF)` for every spell, Wisdom modifier assumed +4, so 4, 5, 5, 5, 4, 2, 1 boxes per level; no PDF was made):

| Layout, US Letter | 474 spells | Core Rulebook only (135) |
|---|---|---|
| One line per spell, 2 columns, tight rows | about 4.4 pages | about 1.3 |
| The same, row padding of today's table | about 5.5 pages | about 1.6 |
| 3 columns | no gain: about 4.4 to 5.2; 261 names wrap | about 1.2 to 1.4 |
| Names run together as today, no boxes | about 2.5 pages | not measured |
| The Spellbook's full-text cards | **about 84 pages** | not measured |

Two columns give 474 print lines, 4 of them wrapped. On A4 the 474 spells take about 4.1 pages (tight). A level-20 druid: about 5.1 pages;
a level-20 cleric (717 spells): about 6.8. The default sheet of the Pathfinder test character is 5 pages on A4 and 6 on Letter today
(`print_golden.json`, `pf1e-a4-none`, `pf1e-letter-none`), so a druid's sheet roughly doubles.

**Names to check:** 4 of the 474 keys are an internal stand-in, `Codex-Named Unit (spell_..._lst_NN)` (`p4pages.py`, "masked names").
They must not print. `src/rules_core/sheet_rule.rs` `display_label` gives a readable name from the converted rule;
`src/rules_core/converted_prose.rs` joins such a row to its rule by source line.

## 4. Proposed layout (the smallest that meets the ruling)

- One line per known spell: **N boxes, then the name and component codes.** 9 pt, two columns, grouped under a small heading per spell level
  that also carries the DC and the per-day count (`Level 3 · DC 17 · 5 per day`). The heading repeats after a page break.
- **N = the spells-per-day count of that level.** A caster may prepare one spell several times, up to that count, so N is the exact upper limit.
  Level 0: one box (a level-0 spell is not used up, so a second copy has no use).
- No box on a spell of a level the character has no slots for yet (a wizard's copied spell; the 3 sample spells). The name still prints.
- "Known" counts the whole list for a whole-list caster, not `0`.
- Build it in Typst as a table of row pairs, not as `columns()`: a table breaks over pages and repeats its heading.
- **Do not add the whole list to `spells_selected`**, in the save or in the load response. The engine, the remove button and the Spellbook cards read that field;
  the Spellbook section would grow to about 84 pages (estimate).
- The Spellbook section stays as it is: full cards for the spells the save holds. Ruling 13 asks for descriptions in the app, not on paper.

## 5. Every place the fix must reach

| Place | Why |
|---|---|
| `SPELLS_RS` `spells()` | add the whole-list rows; give each `spell` row its box count; level-0 rule; Known count; the false `lowest` note |
| `SPELLS_TYP` `class-look`, `look` metadata | the new line; add a `spell-boxes` fact, which the tests read |
| `src/rules_core/rules_catalog/class_spell_levels.rs` `class_spell_list_entries` | read only; already imported in `SPELLS_RS` |
| `PF_TESTS` `print_pf_blocks_spells_print_used_boxes_per_level` | asserts `boxes` = sum of per-day, and that a spell row has nothing after its codes |
| `PF_TESTS` `..._spell_page_prints_per_day_boxes_number_known_codes_and_item_spells` | asserts `boxes`, and the text `Fireball(V, S, M)` |
| `PF_TESTS` psion, archetype and 3 monster-caster spell-page tests | read the same rows |
| `apps/desktop/src-tauri/src/print/golden/print_golden.json` | headings and page counts; re-record only if a count moves |
| `docs/architecture/desktop-app.md` (about line 436) | says "that many tick boxes" per level |
| Package `decisions.md` | record that STC-45 D-19 is replaced by ruling 13 |

Not touched: command registration (no new command), `PrintDialog.tsx`, Starfinder (`layout/sf1e.rs`) and the third built-in system (`layout/<t3>.rs`);
only `layout/pf1e.rs:52` calls `blocks::spells`. No new test file is needed, so no test-inventory row.
**Screen twin:** P3 and P5 need the same answer to "is this a whole-list caster". It must be one rule with one test, not a third hand list.

## 6. Work cards

**Card 1. One rule for "casts from its whole class list"** (shared by P3, P4, P5). Size: small, one pure function and one test.
- Done when: a Rust test over every casting class at class levels 1 to 20 gives exactly the 8 classes of section 2; no book class and no spells-known class is selected.
- Owns: one function over the engine rows. Suggested place: a small new module beside `apps/desktop/src-tauri/src/class_spell_levels.rs`, or in `SPELLS_RS` if the P3/P5 scouts keep a screen-side copy. The screen gets the answer from Rust or from the same rows; the lead decides with P5.
- Must not touch: `spells_selected`, the engine's per-day rows.
- Parallel: must land before card 2 and before P3/P5. Collides with them on `spellDialogModel.ts` only if it also replaces the hand list there; give that line to P3.

**Card 2. The printed Spells block: a line with boxes per known spell.** Size: medium; one Rust function, one Typst look, and slow print tests to change.
- Done when (tests in `PF_TESTS`, first red, then green):
  - druid, class level 11: one `spell` row for each entry of `class_spell_list_entries("class:druid")` at levels 0 to 6 (the test reads the count, it does not hold 474); each row of level 1 and up has as many boxes as the engine's per-day row; level 0 has 1;
  - wizard: boxes on each book spell of a castable level, none above it; sorcerer: boxes on each known spell;
  - no printed name starts with `Codex-Named Unit`; the PDF has no Typst warning on A4 and US Letter;
  - the druid sample's sheet is rendered once by hand and looked at; its page count goes in the receipt, in place of the estimates here.
- Owns: `SPELLS_RS`, `SPELLS_TYP`, the spell tests of `PF_TESTS`, `golden/print_golden.json` (if it moves), the spells lines of `docs/architecture/desktop-app.md`.
- Must not touch: `frame.typ`, `spellbook.typ`, the Starfinder and third-system layouts, `CharacterSheet.tsx`, the save format.
- Parallel: yes with P1, P2, P3 and P5 (screen files). Not with any other card that edits `PF_TESTS` or `print_golden.json`.

Tests that read card 2's files (`python3 scripts/affected_tests.py` with `SPELLS_RS`, `SPELLS_TYP`, `PF_TESTS`): 44 test files picked. Most come from the
directory name `resources/`, not from the spell look. The ones that matter:
`cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- print::blocks::print_pf_blocks:: print::blocks::spells:: print::print_golden:: print::print_smoke:: print::print_proof::`.
The spell print tests are in the slow tier (`grep -n print_pf_blocks scripts/slow-tier.tsv`), so the card runs its own 2 to 4 by name and leaves the rest to the PR check.
For `SPELLS_RS` alone the picker names 4 files and misses `PF_TESTS`; run it by hand.

## 7. Questions only the operator can answer

**Q1. A druid's printed list is long: about 4 to 6 pages at class level 11 (estimate). What prints?**
1. Every spell of the class list at castable levels, in the default section. **My pick**: it is what ruling 13 says, and it needs no new setting.
2. The same list, but in the optional Spellbook section, so that a default print stays short.
3. Only the spells of books the player ticks. This needs a new setting; I found none today.

**Q2. How many boxes per spell?**
1. As many as the spells per day of that level; one box for level 0. **My pick**: it allows the same spell to be prepared several times.
2. One box per spell ("known that day", nothing more).
3. A fixed number, for example 3.

**Q3. Does the row of boxes per spell level stay?**
1. It goes for casters who prepare (the boxes at the spells replace it), and stays for sorcerer-type casters, who spend slots per level and not per spell. **My pick.**
2. It stays for everyone.
3. It goes for everyone.

None of the three blocks card 1. Card 2 can start on the picks; each answer changes a few lines.

## 8. Does not cover

- No print was made and no app was opened. "What prints today" is read from code and tests. All page figures are estimates.
- The druid sample was not imported; how the importer and engine treat its 3 off-list spells was read, not run. I did not find why PCGen gave them to a druid.
- The whole-list rule of section 2 was not run over the classes.
- Domain spells and a cleric's domain slot, spirit magic of the shaman, and spells an archetype adds or removes from a list: not checked. The druid's per-day rows leave the domain slot out (`class_druid_shaman.rs`).
- Whether the class lists themselves are right (a missing or wrong spell) was not checked.
- Real component codes were not measured; a longer code means more wrapped lines.
- Level ceilings of warpriest, shaman, ranger, paladin and antipaladin at class level 11 are from memory of the rules.
- Starfinder and the third built-in system prints were not read beyond the check that they do not call this block.
