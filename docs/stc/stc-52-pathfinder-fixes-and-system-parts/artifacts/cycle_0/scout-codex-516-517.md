> **Package copy (STC-52, cycle 0).** This is the read-only scout's record `codex-516-517`, copied at package build on 2027-01-01.
> Its scripts are in `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/`. Every figure here is the scout's claim; `decisions.md` and `epic-breakdown.md` hold the figures the
> package author ran again. The name of another publisher's game is replaced by "the third built-in system", and its short folder word by
> `<t3>`; put the real folder word back before you run a command that holds `<t3>`. `<the tranche-52 worktree>` is the root of the
> worktree the scout read. The scout's proposed card names (A, B, C, S1, T1 ...) are not the package's card ids; see `card-plan.json`.

# Scout facts: CODEX-516 and CODEX-517

Read-only. Tree: `<the tranche-52 worktree>`, head `6e652fbbff3` (`git log -1 --format=%h`).
All paths are relative to that tree. PCGen data: `$PCGEN_CORPUS_ROOT`, at the pin `7f818006e37` (`git -C $PCGEN_REPO_DIR rev-parse HEAD`).
Nothing was built and no test was run. Statements about behaviour are read from code and data.
Short names: CONV = `crates/codex-ingest/src/pcgen_import/sheet_rule/`. ACG = `pathfinder/paizo/roleplaying_game/advanced_class_guide/acg_abilities_class.lst` under `$PCGEN_CORPUS_ROOT`.
"Gate" = a converted condition (`Applies` in `src/rules_core/sheet_rule.rs:448`).

================================================================
# CODEX-516: the sleuth's luck pool
================================================================

## (1) What the code does today
- The pool record is `data/sheet_rules/advanced_class_guide/class_feature/sleuth_sleuth_s_luck.json` ("Sleuth's Luck").
  It is words only: no `also` (the "N points" part of a line), no variable, no `GritShared` tag. It is granted by
  `investigator_archetype_sleuth` at investigator level 1. So the line prints, with no number.
- Grit and panache work like this: a `Display ... Points` record has `also: Uses points = <variable>` and is granted only
  when fewer than 2 `GritShared` records are held. `display_combined_grit_panache_luck.json` is granted by `default` when
  2 or more are held, and prints Panache Cap (`_vars/vd55a6caa3eb51378.json`) + Grit Limit (`_vars/vd55383ff036bbb8c.json`).
- So a sleuth/gunslinger or sleuth/swashbuckler gets NO combined line: only 1 held record has the tag.
- The hand-written engine has no luck row: `git grep -n -i -E 'sleuth|luck_pool' -- src/rules_core/pilot_compute` prints nothing.

## (2) Cause: the PCGen data has none of it
- `ACG:3329` (`KEY:Sleuth ~ Sleuth's Luck`) holds only name, key, category, TYPE, DESC, SOURCEPAGE. No DEFINE, BONUS or
  ASPECT. Its TYPE has no `GritShared`.
- `ACG:4131` (the combined record) has `BONUS:VAR|GritPanacheLuckPoints|Panache_Cap` and `|GritLimit`, no luck term.
- `grep -rn GritShared --include=*.lst $PCGEN_CORPUS_ROOT/pathfinder | cut -d: -f1,2` prints 6 lines: uc_abilities_class:39,
  uc_feats:282, ACG:1954, 3889, 3918, 4130. None is the sleuth.
- So the converter is faithful. This is not a converter defect. The rule text on the record itself gives the number:
  "luck points equal to her Charisma modifier (minimum 1)", and "usually cannot go higher than her Charisma modifier (minimum 1)".
  Start of day and limit are equal.

## (3) Every place a fix must reach
- **The data comes from a converter correction**, as STC-51 did for the grit minimum: `BASE_TERM_FLOORS`, CONV`convert.rs:1558`,
  used at about line 3067 (commit `d5d374b8ff8`). `MISSPELT_VARIABLES` (`convert.rs:1019`) is a second example. No
  general "add these tokens to this record" table was found among the const tables of CONV
  (`grep -n -E "^(pub )?(const|static) [A-Z_]+" -r crates/codex-ingest/src/pcgen_import/sheet_rule`).
- What the correction must add, in PCGen terms:
  1. record `Sleuth ~ Sleuth's Luck`: TYPE `GritShared`; `DEFINE:LuckPoints|0`; `BONUS:VAR|LuckPoints|max(1,CHA)`.
  2. a points figure for a pure sleuth ("N points"), hidden when the combined line shows.
  3. record `Display Combined Grit Panache Luck`: `BONUS:VAR|GritPanacheLuckPoints|LuckPoints`.
- **Trap 1, order.** The new variable must also be in the define index (`tree.define_index`; the test at the end of
  `convert.rs`, `grit_limit_minimum_tests`, fills it by hand), or it converts to 0. The tag must be in the index facets
  too. Adding the tokens when the source file is loaded (CONV`closure.rs`, `PinnedTree`) reaches all of these at once;
  adding them in `convert_token` does not.
- **Trap 2, two figures.** An `ASPECT:CheckCount` put straight on the luck record prints its points ALSO beside the
  combined line; `also` has no gate. The grit/panache way is a separate `Display Luck Points` record with the grant
  condition `!PREABILITY:2,...TYPE.GritShared`. That record does not exist in PCGen. A new record moves pinned record
  counts (`scripts/book_counts.py:46,77`, `crates/codex-ingest/tests/sheet_rule_convert_gate.rs`, `docs/work-inventory.json`).
  Alternative: put the number in the prose slot, as panache does ("[Max Points = N]"); then no new record and no
  second points figure, but a pure sleuth has no check boxes/"N points" part.
- **Screen:** no code change expected. `render_sheet` -> `map_sheet_lines_dto` (`apps/desktop/src-tauri/src/character_hub.rs`, about 870)
  -> `apps/desktop/src/characterHub/CharacterSheet.tsx:2009` prints each `also`.
- **Print:** no code change expected. `apps/desktop/src-tauri/src/print/blocks/feats.rs:45-70` (`line_values`, `line_row`).
- No command registration and no DTO field changes.
- **Hand-written engine:** a `class_feature.acg.investigator.luck...` row is NOT needed for the player's line (STC-51
  receipt E9.26 found the converted lines are what is read). Adding one makes a second place for the same number. Skip it.
- **Data that moves:** the luck record, the combined record, one new `_vars/*.json`, maybe a new display record, and
  `data/sheet_rules/_tokens.json` if the added tokens are counted there. Also `scripts/oracle_harness/var_names.json` (it names the variables).
- **Side effect of the tag:** `Signature Deed` (uc_feats:282) asks for a `GritShared` record or Gunslinger Grit; a
  sleuth would meet that part. Its class part (gunslinger or swashbuckler 11) still stands.
- **Tests to extend:** `src/rules_core/sheet_rule.rs:4787` (`the_live_combined_pool_line_sums_...`, live package) and the
  grit test in `convert.rs`. No fixture names the sleuth (`git grep -n -i sleuth -- tests crates/codex-ingest/tests` prints nothing).
- **PCGen comparison:** PCGen prints no luck number. A future imported sleuth will differ from PCGen and needs a ruled row.

## (4) Proposed card
**516-A. A sleuth's luck points print, and count in the combined pool**
- Done when: a live-package test passes with (a) Investigator 1 + Sleuth, Charisma 16: one luck figure 3; Charisma 8: 1;
  (b) the same with Gunslinger 1, Wisdom 14: one "Grit, Panache & Luck" line = 3 + 2, and no separate grit or luck points
  figure; (c) the existing swashbuckler/gunslinger readings (6, and 4 alone) unchanged. The line is read on the screen and the print.
- Owns: CONV`convert.rs` and/or `closure.rs` (the correction table); `src/rules_core/sheet_rule.rs` (tests only); the
  regenerated files listed above.
- Tests: `python3 scripts/affected_tests.py <the 2 data files> src/rules_core/sheet_rule.rs` picks 130 test files and
  leaves 221 slow tests to the PR check. For `convert.rs` + `prereq.rs`: 25 test files, 44 slow tests. By name: `codex --lib rules_core::sheet_rule::`,
  `codex-ingest --lib pcgen_import::sheet_rule::`, `codex-ingest --test sheet_rule_convert_gate`, `--test pcg_import_parity`.
- Must not touch: the grit and panache figures, `pilot_compute/`, the gates of CODEX-517, `data/corpus` (PCGen's own text).
- Size: small to medium. Little code; the new display record (if chosen) and its count pins are the medium part.
- At the same time as others: NOT at the same time as 517-A or any other converter card on `data/sheet_rules`: each writes
  the whole tree. Run it in the same lane, one tree write for both.

## (5) Question for the operator
Q1. The record says feats that give grit or panache points "can also grant a sleuth luck points". The PCGen gates do not let
a pure sleuth take Extra Grit or Extra Panache (they ask for grit/panache or the matching Amateur feat).
 1. Leave the feats as they are; where the feat can be taken, its +2 counts once, in the pool it names. **(pick)**
 2. Let a sleuth take Extra Panache and Extra Grit, +2 luck each.
 3. As 1, plus one sentence on the luck line.

## (6) Does not cover
- No sleuth was built and no screen opened. That the archetype is held when a player picks it is read from the grant and
  from the test at `sheet_rule.rs:5307` for another archetype, not proven for the sleuth.
- Amateur Gunslinger / Amateur Swashbuckler: neither carries `GritShared`, so such a feat plus luck gives no combined line. Not ruled.
- The printed book page was not read; the number is from the record's text. Regain rules are words only.

================================================================
# CODEX-517: gates that ask for N of fewer than N terms
================================================================

## The count is settled: 51 gates in 23 FILES. "21" is a count of file NAMES.
- The card's walk adds `n`, the bare file name, to its set, not the path. Two names are in two folders each:
  `student_of_war.json` (adventurers_guide, seekers_of_secrets) and `extra_stamina.json` (blood_of_the_beast,
  pathfinder_unchained). 23 - 2 = 21.
- Command: `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py data/sheet_rules` prints
  `51 gates 23 paths 21 basenames 51 n>=2`, then one line per shape, then one line per gate. It is the card's walk with the
  full path as key. The release notes' guess (`docs/stc/stc-51-ui-testing-fixes/release-notes.md:106-109`) is right.
- **Shared tree, second system:** the same command on `data/starfinder-1e` prints 1 gate in 1 file:
  `data/starfinder-1e/sheet_rules/core/feat/adaptive_fighting.json` (3 of 1, `TYPE=Combat` feats). That is the shape the
  converter already fixed in `131da8664f1` (2026-12-30), and the last commit on that tree is `6542607d1ab` (2026-12-29).
  So the **Starfinder tree was not made again after the fix and is stale** (inferred from data and dates; the check was
  not run). The stage that would catch it, `sf-sheet-rules-check` (`scripts/verify.sh:2692`), is in no workflow
  (`grep -rn sf-sheet-rules-check .github` prints nothing).

## File list (gates; what the source says; what it means)
By term kind the walk prints 16 shapes. By cause (my reading of each source line) there are 4 groups, A to D: 20 + 5 + 24 + 2 = 51; E is one gate of A that needs more.

**A. The source asks for more than the list can give: 20 gates, 11 files.** PCGen cannot meet them either (each named item
counts once). They are number errors in the data; the rule is "all listed".
| File under data/sheet_rules | Gates | Source token |
|---|---|---|
| _vars/v08983277e639c204.json (Favored Terrain Cold, mastery 5 to 10) | 6 | `PREABILITY:5..10,...,Terrain Mastery N (Cold)`; uc_abilities_class.lst:1645-1650; masteries 1 to 4 are right |
| taldor_echoes_of_glory/class/lion_blade.json | 5 | `PRESKILL:4,Bluff=6,Disguise=8,Stealth=8` (the old book names 5 skills; two became Stealth, one is gone) |
| advanced_race_guide/class_feature/discovery_greater_plague_bomb.json | 1 | `PREABILITY:12,` 2 items |
| ultimate_intrigue/class_feature/phantom_thief_talent_loyal_aid.json | 1 | `PREABILITY:4,` 2 items |
| disciples_doctrine/class_feature/arcanist_exploit_charmer.json | 1 | `PREABILITY:2,` 1 item |
| halflings_of_golarion/feat/jinxed_spell.json | 1 | `PREABILITY:2,...,Halfling ~ Halfling Jinx` |
| inner_sea_combat/feat/cannon_master.json | 1 | `PREABILITY:2,...,Siege Engineer` |
| inner_sea_gods/feat/protector_s_strike.json | 1 | `PREABILITY:2,...,Smite Evil` (group E) |
| kobolds_of_golarion/feat/kobold_style.json | 1 | `PREABILITY:3,...,Combat Expertise` |
| melee_tactics_toolbox/feat/leaping_evasion.json | 1 | `PREABILITY:3,...,Lightning Reflexes` |
| people_of_the_river/spell/masterpiece_bear_s_jig.json | 1 | `PREMULT:2,[PRESKILL:1,A=11,B=11]` (one inner test; the feat row of the same book says `PRESKILL:2`, both) |

**B. Under `Not`: a limit on how often a feat is taken: 5 gates, 5 files.** believer_s_boon (2), expanded_preparation (3),
lay_of_the_land (4), all in advanced_class_guide/feat; extra_stamina (3) in blood_of_the_beast and pathfinder_unchained.
Source: `!PREABILITY:N,[CHECKMULT,]CATEGORY=FEAT,<itself>`. Here the effect is the OPPOSITE of the card's title: "not (N of 1)" is
always true, so **the limit never works and the player can take the feat without end.** In PCGen the 3 with CHECKMULT work;
Extra Stamina has no CHECKMULT and does not work there either, but its text says "up to three times".

**C. A count over a TYPE: 24 gates, 5 files.**
- core_rulebook/class/loremaster.json, 5 gates: `PREABILITY:3,CATEGORY=FEAT,TYPE=Metamagic,TYPE=ItemCreation` = any 3 of
  these feats. The converter asks for 3 of 2 terms.
- adventurers_guide/class/student_of_war.json 8 and seekers_of_secrets/class/student_of_war.json 8: `PRESKILL:2,TYPE.Knowledge=4`.
- seekers_of_secrets/feat/dilettante.json 1: `PRESKILL:5,TYPE.Knowledge=2`.
- bestiary/feat/multiattack.json 2: `PREWEAPONPROF:3,TYPE.Natural`.

**D. Two names glued by a missing comma: 2 gates, 2 files.** ultimate_intrigue/class_feature/phantom_thief_talent_minor_magic.json
(`Rogue Talent ~ Minor MagicPhantom Thief ~ Broad Education`, ui_abilities_class.lst:865) and
weapon_masters_handbook/feat/spear_dancing_spiral.json (`Two-Weapon Fighting Weapon Finesse`, wmh_feats.lst:53). Each
makes a `MissingRule`. A count fix alone does not open them.

**E. Protector's Strike needs more than a count.** `Smite Evil` is no record key (`grep -rnE "KEY:Smite Evil(\t|$)"` with a real
tab prints 0 lines). The converter resolved it to one archetype's record, `hospitaler_smite_evil`, so a plain paladin
would still be refused. Other PCGen rows ask for `TYPE.Smite Evil` (7 tokens); that is the right reading.

PCGen's meaning was read in `$PCGEN_REPO_DIR/code/src/java`: `pcgen/persistence/lst/prereq/AbstractPrerequisiteListParser.java`
(several items: a group that sums counts; one item: the count goes on the item), `plugin/pretokens/test/PreMultTester.java`,
`PreSkillTester.java`, `PreWeaponProfTester.java`, `pcgen/core/prereq/PrerequisiteUtilities.java`.

## (1) What the code does today
- The gates are made in CONV`prereq.rs`: `at_least` (line 35) writes `AtLeast{n, of}` with no look at `of.len()`. Callers that made the 51:
  PREMULT (251), PREABILITY (314; a `shortcut:` comment at 348 names the gap), PRESKILL (403), PREWEAPONPROF (about 628).
- The reader counts terms, not records: `src/rules_core/sheet_rule.rs:2588`. `Holds{RuleTag,count}` counts records (`held_count`, 2421), but
  **`Holds{Rule,count}` ignores its count** (`holds`, about 2530). A limit for group B written as `Holds{Rule,count:3}` would
  refuse the SECOND pick. It must be `Compare{HeldCount(Rule) >= N}`; `held_count` sums the copies (`copies`, 2182).
- What the player meets (`feat_prereqs/converted_gate.rs`, `verdict_for` + `unverifiable_reason`):
  - refused ("unmet"): the feats, class features and classes of A and C, except those below;
  - not refused, shown as "not verified": multiattack (weapon proficiency is not modelled), and both of D (missing record);
  - never limited: group B;
  - a number that is too low: Favored Terrain Cold, for masteries 5 to 10.
- Shadowed by a newer printing in the class list: Taldor's Lion Blade and Seekers' Student of War
  (`apps/desktop/src-tauri/src/class_catalog_generic.rs:258-259`). So 13 of the 51 gates are likely never read by a player.

## (2) Cause
One converter helper that trusts the count (A, B, C), plus errors in the PCGen data (A, D, E). **The fix belongs in the
converter.** A reader fix ("N over the length means all") would be wrong: it would turn group B into "only once", and make
group C too easy (1 feat of each of 2 types in place of 3).

Smallest converter change that is right, in this order, only when `n > items`:
1. PREABILITY, the item is the record's own key: `Compare{HeldCount(Rule own id) >= n}` (B). Compare the KEY, not the id:
   Blood of the Beast's Extra Stamina resolves to the Unchained record.
2. PREABILITY, all items are TYPE: `Compare{Sum(HeldCount tag...) >= n}` (loremaster). `exclude_from_tag_count` (line 47) already writes this form.
   `describe_expr` (`level_up_option_filter.rs`, about 404) has no good words for a sum; check the text the player reads.
3. PRESKILL with TYPE: one sentence with the count, "requires 4 ranks in each of 2 knowledge skills" (`Situational`, never refuses).
   The same for PREWEAPONPROF TYPE ("3 natural weapons").
4. Else the list is all named items: use `n = items` (A).
5. Group D and E: a small table of corrected item texts beside `MISSPELT_VARIABLES`.
Keep it to `n > items`. Widening to all TYPE counts would move more gates: 63 gates in 56 files hold a tag term with n at or
below the length (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk_wider.py data/sheet_rules`), and some of
those (one named + one TYPE) would get EASIER than the book.

## (3) Every place a fix must reach
- CONV`prereq.rs`; maybe `convert.rs` for the correction table. Unit tests in `prereq.rs` (pattern: line 1150 on).
- **The data is made again by the program, never by hand:** `cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- --write`, and
  once more with `--system starfinder-1e`. It rewrites the whole tree; the diff should be the 23 files + 1 Starfinder file.
  STC-51 proved this kind of diff with a check that each file changes only its gate (E9.26 receipt, 28 files).
- Readers of the gates, to check but not to change: `sheet_rule.rs`, `feat_prereqs.rs`, `feat_prereqs/converted_gate.rs`, `level_up_option_filter.rs`,
  `ability_prereqs.rs`, `class_census.rs` (1212, 1490: loremaster changes from `AtLeast` to `Compare`, which it classes in
  another arm), `pilot_compute/prestige_class_entry_gate.rs`, `pilot_compute/resolved_prose.rs`.
- **Order of checks for group B:** both add paths test the gate BEFORE the pick is added (`character_hub.rs:2111` and `:6210`), so a limit of N
  works there. But a character who holds N copies then fails its own gate. Test that the Nth pick still prints and that Lay of the
  Land's terrain number does not vanish. The "not myself" form is already common in the tree (Shackle Smash in Inner Sea Intrigue is one), so the pattern is not new.
- Fixtures that may hold the texts: `tests/fixtures/desktop_wire/level-up-fighter6-wire.json` (E9.26 had to rewrite it, with
  `CODEX_WRITE_F4C_WIRE=1`), `class-roster-wire.json`, `tests/fixtures/class_census/*`.
- Screen and print: no code. The requirement text and refusals come from the gate.

**Does it need a full run?** A full-tree WRITE is needed. By AGENTS.md rule 10 the local work is the picker's list; the slow tier,
which holds the "tree equals a fresh conversion" test (`package_on_disk_is_fresh_and_clean`), runs in the PR check. The
Starfinder tree has no such test in any workflow, so its `--check` must be run by the card.

## (4) Proposed cards
**517-A. A count over fewer items than it asks for converts to a rule a player can meet or that limits**
- Done when: (a) the walk prints `0 gates` on `data/sheet_rules` and on `data/starfinder-1e`; (b) `sheet_rule_convert -- --check` exits 0 for both
  systems; (c) the diff of `data/` changes only gates, in the 23 + 1 files (a difference is named in the receipt);
  (d) live tests: Kobold Style is open to a small character with Combat Expertise; Loremaster's feat part is met by 3 metamagic
  feats and not by 2; Protector's Strike is open to a plain paladin with base attack +5; a 4th Extra Stamina is refused and the 3rd is not, and the 3rd still prints;
  Favored Terrain Cold moves at mastery 5.
- Owns: CONV`prereq.rs`, CONV`convert.rs` (table only), the 23 + 1 data files, wire/census fixtures that move.
- Tests: picker on `prereq.rs` + `convert.rs`: 25 test files now, 44 slow tests left to the PR check. Picker on 4 of the data files: 60 test files,
  199 slow. Picker on the Starfinder file: 19 test files, 3 slow.
- Must not touch: the `AtLeast` reader; gates with n at or below the item count; the PCGen checkout.
- Size: medium. The code is small; 5 readings, two trees and the limit test make it medium.
- At the same time as others: no, not with 516-A or any converter card (`prereq.rs`, `convert.rs`, `data/sheet_rules`). Yes with screen, print and script cards.
**Lane:** 517-A code, then 516-A code, then ONE tree write and one check for both.

**517-B (small; joins 5.13, checks in a gate).** The Starfinder tree's freshness check runs in a workflow.
- Done when: a workflow runs `sheet_rule_convert -- --system starfinder-1e --check` and it is red on a changed tree file.
- Owns: one file in `.github/workflows/`. Waits on 517-A (the tree is stale now). May run beside other cards except other workflow cards.

## (5) Questions for the operator
None must be answered before the work. One is optional:
Q2. Extra Stamina: its text says "up to three times"; PCGen does not enforce it. 1. Enforce the text **(pick)**. 2. Follow PCGen, no limit.

## (6) Does not cover
- No `--check` and no test was run. "Refused" and "stale" are read from code and data.
- The books were not read. Group A's "all listed" agrees with the PCGen `PRETEXT` words for Cannon Master, Kobold Style,
  Leaping Evasion, Protector's Strike and Spear Dancing Spiral; for the others (terrain, charmer, jinxed spell, loyal aid, plague
  bomb, bear's jig) it is the plain reading, with no text that confirms it.
- Lion Blade (Taldor) wants a skill the data lost (Gather Information in the old rules). "All listed" gives 3 skills.
- The 63 wider gates, and gates that count the same term twice (Loremaster's two equal knowledge terms,
  `PREWEAPONPROF:2,TYPE.Martial,TYPE.Martial`), were not read one by one. They can be met, maybe too easily.
- Records the converter refused, and gates in `data/pcgen-systems` (the parked systems), were not walked.
