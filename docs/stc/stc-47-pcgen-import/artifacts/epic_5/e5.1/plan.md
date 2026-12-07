# E5.1 plan (read-only stage; no code)

SHA read: `cadb95e2e152277945eacd6349cf35546397ee97` (`origin/tranche-47`). Base check `b7de7a56a5` ancestor: OK.
`origin/stc47/e5.1` does not exist (`git ls-remote origin stc47/e5.1` prints nothing): no earlier attempt to carry on.
Kanban: E5.1 `todo`; E0.MC and E0.1 `complete`. Read whole: the card, `scout.md`, the lead's note for Run B,
D-26 to D-32, `decisions.md §5`, the E0.1 receipt.

Every figure below was measured at that SHA. Counts over JSON use
`git archive origin/tranche-47 <paths> | tar -x` into a scratch folder, then Python; the command is beside each.

## 0. What the scout got wrong (two corrections logged in `$HAND/retro`)

1. The race resolver does **not** read `data/sheet_rules`. It reads `data/corpus/<book>/race/` through a settled
   bundle (`race_resolver.rs:1-10, 707-720`). The bundle's producer is
   `crates/codex-ingest/src/bin/gen_settled_corpus.rs` (not `src/bin/`).
2. The file list is wider than the card and the scout say. Five seams are missing from both (see §2).

## 1. Facts the plan stands on

| Fact | Value | Command |
|---|---|---|
| Monster-tagged class records, all books | 41 of 189 class files; all 41 hold a base attack row and 3 save rows; 0 slugs shared with a conventional class; 0 slugs stated by two books | Python over `data/sheet_rules/*/class/*.json`: `tags` holds `Monster`; targets hold `BaseAttack` and 3 `BaseSave` |
| Of those, in `bestiary` | 27 | same |
| Settled monster rows the engine already holds | 1197 rows in `data/rules_tables/*/monster_data/MONSTERS.json` (`rules_catalog::monster_chassis::MONSTER_BOOKS`); 1187 hold a `monster_class` token of the shape `<class>:<n>`; 1197 hold a `size`; 12 names appear in two books | Python over those files: `len(rows)`, `bool(r['monster_class'])`, `bool(r['size'])`, name counter |
| Racial hit dice above 20 | 70 of the 1187 (largest 33); 0 state 0 | same, `int(monster_class.rsplit(':',1)[1])` |
| Corpus monster files | 1243 in `data/corpus/*/monster/` (1187 with a settled `monster_class`); converted monster files 1270 in `data/sheet_rules/*/monster/` | `git ls-tree -r --name-only origin/tranche-47 -- data/corpus \| awk -F/ '$4=="monster"{n++}END{print n}'` (and the same over `data/sheet_rules`) |
| A monster file slug that is also a race file slug (`data/corpus`) | 0 | `comm -12` of the two sorted slug lists |
| The three creatures (package rows) | Naga (Guardian): size L, Walk 40, type Aberration, `Aberration:12`. Couatl: L, Walk 20 / Fly 60, Outsider, `Couatl Outsider:12`. Dragon (Gold): T, Walk 60 / Swim 60, Dragon, `Dragon:8` | Python over `data/rules_tables/bestiary/monster_data/MONSTERS.json` |
| The converted monster record already declares its size | `FactDeclare {name: "BaseSize", value: "L"}` on the principal rule of `bestiary:monster:naga_guardian` and `…:couatl`; `"T"` on `…:dragon_gold` | Python over the three files, `d[0]['grants']` |
| The class records already gate on the race | `aberration`, `dragon`: `Holds RaceType <type>`; `couatl_outsider`: `All[Holds Race bestiary:monster:couatl, Holds RaceType Outsider]` | Python, `d[0]['applies']` |
| `CharacterFacts.race_types` has no writer | 0 writes outside the struct definition | `git grep -n 'race_types\b' origin/tranche-47 -- src crates apps/desktop/src-tauri/src` prints the field and one reader |
| E0.1's denominator | 1869 races with racial hit dice (all `pathfinder/`), 1809 first-party; pin `7f818006e3` | `python3 scripts/oracle_harness/monster_class_census.py --tsv docs/stc/stc-47-pcgen-import/artifacts/epic_0/monster-kit-classes.tsv --check` |

## 2. The five seams the card and the scout do not name

| # | Seam | Where | Why it blocks the acceptance |
|---|---|---|---|
| S1 | The held-set seed finds a race only by kind `race` | `src/rules_core/sheet_rule.rs:2524-2525` (`package.find("race", race)`) | a held monster race holds none of its own converted rules (line 1884 already reads both kinds) |
| S2 | The size lookup is a hand table of 39 rows | `race_resolver.rs` `RACE_SIZES`, `race_size_for_race_token` (20+ callers) | this is the source of `defense.size_modifier.unknown_race` |
| S3 | `compute_class_chassis` and `is_supported_multiclass_mix` | `src/rules_core/pilot_compute/class_occult_and_psionic.rs:761-1150` (in the `classcore` token) | the single-class arm calls `generic_class_chassis::resolve`, which reads 16 class-family books; `bestiary` is not one |
| S4 | The class levels of a new character are composed in `pf1_adapter.rs` (`adapter` token, **not held**) and extended in `build_create_input` (`character_hub.rs:2007`, `hub` token, held) | | the racial levels must be added in `build_create_input`, never in `compose_character_input` |
| S5 | A class ceiling defaults to 20 when the record states none | `class_chassis_sheet_rules.rs:520-527`, `row_at` | 70 monster rows state more than 20 racial hit dice and get no chassis row |

Add to `files_you_own.py`: `src/rules_core/sheet_rule.rs`, `src/rules_core/pilot_compute/class_occult_and_psionic.rs`,
`src/rules_core/pilot_compute/class_chassis_sheet_rules.rs`, `src/rules_core/race_creation.rs`,
`apps/desktop/src-tauri/src/character_hub.rs`, `apps/desktop/src-tauri/src/pf_catalog_dump_hash.rs` (a pinned
hash of the roster). Not needed: `gen_settled_corpus.rs`, `settled_corpus.rs` (decision P-1).

## 3. Decisions of this plan (each a default; logged; the lead may overrule)

**P-1. The monster side of the race resolver reads the package table, not a new bundle.**
`rules_catalog::monster_chassis::MONSTER_BOOKS` already states, settled and without tokens, exactly the four things
the card lists: size, type, speeds, ability changes (`stat_adjustments`), plus the name and the book. It is
package-backed, so the pure function `race_size_for_race_token` may read it. It is the transcription of the same
`monster/` records the card names. Reading `data/corpus/<book>/monster/*.json` directly would hand the live side a
`raw_tokens` array (ruling B16 forbids it), and a new settled bundle is a producer change plus a data write that
states nothing new. Fallback, only if the table cannot be read from that seam: the scout's default 4.
Cost of P-1, to state in the receipt: the table holds 1197 rows against 1243 corpus files (46 fewer in Bestiary 1:
280 against 326). Name the 46 by mechanism from the transcriber's own filter before calling them anything.

**P-2. `<n>` travels as one `FactDeclare` on the monster record; no schema change.**
`Effect::FactDeclare { name, value }` is how the same record already states `BaseSize`, and
`DEITY_FAVORED_WEAPON_FACT` / `WEAPON_TREATED_AS_MARTIAL_FACT` are the precedent for a named constant in
`sheet_rule.rs`. New constant (one), value = the class record's rule id and the count, split on the last `:`.
No new `Effect` variant, so `schemas/**` and every old record deserialize unchanged. The class record is **not**
given a `Grant` per monster for Pathfinder: the class is held as a class level, like any class; a grant line per
monster would add about 1,200 entries to 25 class records for nothing. The Starfinder arm stays byte for byte.

**P-3. One gate, in one function.** A Monster-tagged class level is accepted when the held race's converted record
declares that class with exactly that count. Anything else is a named, claim-blocking diagnostic (new id; not
`class_chassis.unsupported`), so the refusal says why. `is_conventional` and every conventional population stay
as they are: the 122 / 78 / 61 pins do not move. E5.2 adds its `PRERACE` arm to this same function; E5.4 lifts
"exactly" for the age kit. A count above or below the race's is refused in E5.1, never silently folded.

**P-4. The saved shape does not change.** `race_id` takes new values of the existing form
(`race:` + the lower-cased key, the rule `race_creation_chassis` and the import's fallback already use), and
`class_levels` takes a monster class id (`class:<slug>`) as an ordinary entry, first in the list. No new field,
no schema version bump. Check to run: for every offered monster race, `id_slug(race_id)` equals the slug of its
converted record; a mismatch is a withheld race, counted.

**P-5. Races win a shared key; the monster map is separate.** `RaceCorpus` keeps `chassis` for races and gains a
second map for monster races. `race_keys()` is unchanged (so the 39-row pin test and the trait catalog do not
move); a new accessor lists monster races. `resolve_key` and `resolve` look in races first. Two books stating one
monster name: the newest printing wins (supersession ruling; the scout's default 2), the other is counted.

**P-6. Ceiling of a Monster-tagged class that states none: no ceiling.** Its rows are closed-form expressions, and
E5.4 needs Dragon at 30. Default on. If a pinned test shows a ceiling of 20 on a monster class is relied on, turn
it off, withhold the 70 races and state the count by this mechanism.

**P-7. The creation form's class step is unchanged.** A monster race picked in the form gives its racial levels
plus the class the player picks. A creature with racial hit dice only is made by a create request whose class is
the race's own monster class (the acceptance test, and later the import). The class picker gains no option.
Question for the lead, not a blocker: whether the form should offer "racial hit dice only".

**P-8. `race_types` is filled for a monster race only.** Filling it for the 39 existing races would newly satisfy
`Holds RaceType Humanoid` gates on saved characters; that is a behaviour change outside this card. Say so in the
receipt under "Does not cover".

## 4. Order of the changes

Each step: the failing test first, its failing line quoted, then the smallest change. One cargo command at a time.

**Step 0. Before the first write.** Locks: `lane-monster`, `data`, `hub`, `classcore`, the build slot.
`files_you_own.py` with the card's list plus §2's additions. Reproduce the lead's RED (grep, exit 1).

**Step 1. The acceptance test, RED.** Home: the `tests` module of `character_hub.rs` (`hub` token; it holds
`request_for_class` at 10534 and `tempdir` at 21401, and it reaches `create_character_at_root`). Not
`pf1_adapter.rs` (no `adapter` token). No new file, so no inventory row and no `main.rs` line.
For each of the three creatures the test:
1. reads the class id and `n` from the creature's converted record (the P-2 fact), and asserts they are the
   card's three pairs (12, 12, 8) as a literal cross-check;
2. creates the creature through `create_character_at_root` with that monster class as its class (P-7) and asserts
   `Saved`;
3. saves a change through a real hub door (a skill allocation or a feat add) and asserts `Saved`;
4. loads the file and asserts `class_levels` holds `(class:<slug>, n)`;
5. asserts base attack and the three saves of the snapshot equal `ClassChassis::row_at(n)` of
   `data/sheet_rules/bestiary/class/<slug>.json`, **and** equal three literal rows the builder derives with a
   second implementation (Python over the record's `Expr`, command in the receipt). Without the literals the test
   compares the reader with itself.
6. one more creature, mixed: Naga (Guardian) with one level of a conventional class saves, and holds both entries.
Expected RED line: `defense.size_modifier.unknown_race` or `class_chassis.unsupported` in the `Blocked`
diagnostics. If the create is refused earlier by something else, quote that line and fix it in its step.

**Step 2. The converter** (`convert.rs:2014`; test under `crates/codex-ingest/tests/` or the module's own tests).
RED: a Pathfinder monster record with `MONSTERCLASS:<class>:<n>` converts with no racial-hit-dice fact.
Change: the arm's guard becomes Starfinder + `race` (as today, same output) **or** Pathfinder + `monster` or
`race`. Pathfinder branch: split on the last `:`; resolve the class through `ctx.index.classes`; `n` must be a
whole number from 1 to 255; push the P-2 fact. Unresolved class or unreadable `n`: `ctx.defect(...)`, never a
guess. Kind `companion` is not in the guard (a companion is not a playable race); count them in the receipt.
Bump `CONVERTER_VERSION` to `0.16.0` and sweep the old string:
`git grep -n 'sheet_rule_convert/0\.15\.0' -- crates src apps scripts tests ':!data'`.

**Step 3. The data, made again** (`data` token; local run, needs the oracle; `pgrep -x cargo` < 3 first).
`cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --write`, then whatever the tree's own checks name
(`golden_digests.txt`, `_report.json`, `_tokens.json`, `_defects/`). Prove the diff is only what was meant:
- every changed line is a `converter_version` line or a line of the new fact:
  `git diff -U0 -- data/sheet_rules | awk '/^[+-][^+-]/ && !/converter_version/ && !/<the fact name>/{n++} END{print n+0}'` prints 0
  (plus the `_report`/`_defects` lines, listed by name);
- no Starfinder record changes beyond the version line (`git diff --stat -- data/starfinder-1e` read the same way);
- the licence field and the PI strip are on every record that changed (the tree's own licence check).
Receipt figures from this step: records that gained the fact, by kind; defects added, by reason.

**Step 4. The race side of the engine** (`race_resolver.rs`, `race_creation.rs`, `sheet_rule.rs`).
1. `RaceCorpus` gains the monster map from `MONSTER_BOOKS` (P-1, P-5); `resolve` returns a `ResolvedRace` with no
   traits, size from the row's size code, walk speed and the other modes from `speeds`, `race_type` from the row.
2. `race_size_for_race_token`: after the 39-row table, the same monster lookup. The 39-row pin test is untouched;
   a new test pins that every monster race's size equals its converted record's `BaseSize` fact (two sources, one
   answer; a disagreement names the creature).
3. `race_creation_chassis`: a monster race reads its ability changes from `stat_adjustments` and its vision as
   the record states it, or the honest "not stated" the function already has for a missing reading; it never
   borrows a race trait.
4. `sheet_rule.rs`: the seed finds the race by kind `race`, then `monster` (S1); `from_record` and
   `from_character` fill `race_types` for a monster race (P-8) and read its size from the resolver instead of
   defaulting to Medium.
   Check after S1: a held monster record's `Ability` rows must not be added a second time to scores the form
   already adjusted. Today no Pathfinder reader folds `BonusTarget::Ability`
   (`git grep -n 'BonusTarget::Ability\b' origin/tranche-47 -- src apps/desktop/src-tauri/src` shows Starfinder
   readers only); confirm it on the built tree with the Naga's six scores.

**Step 5. The class side of the engine** (`classcore`: `generic_class_chassis.rs`, `multiclass_fold.rs`,
`class_shared_core.rs`, `class_occult_and_psionic.rs`; plus `class_chassis_sheet_rules.rs` for P-6).
1. One reader: the held race's racial class and count, from the converted record (P-2).
2. `generic_class_chassis`: a second, separate population of the 41 Monster-tagged records from every book with a
   `class/` folder. `covered_classes()` and the conventional map are unchanged.
3. The P-3 gate, called from `has_supported_class_chassis`, `compute_class_chassis` and `multiclass_member`
   (through the isolated input, which keeps the race). `multiclass_fold::chassis_record` reaches the monster
   record so the fold reads its saves, hit die and skill ranks.
4. P-6.
Tests: each of the 41 records resolves a row at level 1 for a race that grants it; a Human with a monster class is
refused with the new id; a Naga with 11 or 13 Aberration levels is refused with the new id.

**Step 6. The hub** (`hub`: `character_hub.rs`, `race_catalog.rs`).
1. `build_create_input`: after `compose_character_input`, if the race grants racial levels and the request's class
   is not that monster class, insert the entry first in `class_levels`; if it is that class, set its level to `n`.
2. `validate_hit_point_levels`, starting wealth and the level count of the summary must take the racial levels;
   fix what the RED shows, nothing else.
3. `build_race_creation_roster`: append the monster races that resolve end to end (a package row, a converted
   record with the fact, a class chassis row at `n`, slugs that agree). Each withheld race adds one diagnostic
   line with its mechanism. Sort after the existing races.
4. Level-up and the class creation roster must not offer a monster class: add the pin test; no code change is
   expected, because both read the conventional population.
5. `class_catalog_generic.rs`: touch it only if a held monster class shows no name or progression on the sheet.
   If it is not touched, the receipt says so (the card's list is a lead).

**Step 7. The race picker** (`raceRoster.ts`, its two tests; `CreateCharacterForm.tsx` only if the list needs it).
One generic pass: the roster's monster races under one "Monster" group, with a text filter if the form has none
(the list grows from 39 to about 1,100). No per-creature entry, no number derived in TypeScript: size, speed and
ability changes are the roster's fields, as for every race today. `body: null` for all of them (no height or
weight source). npm tests go through the door as D-30 says.

**Step 8. The count sweep, then one verify.** Grep the old and the new value of each, across `tests/`, `src/`,
`apps/`, `crates/`, `scripts/`:
- the roster size (39 today: `character_hub.rs` tests near 9694-9840 and 10449-10530, `raceRoster.test.ts`,
  `raceCreationCoverage.test.ts`, `v06_work_inventory.rs` `probe_race_creation_roster`, the reach gate's
  `races_reach`), and the roster hash in `pf_catalog_dump_hash.rs`;
- the converter version string; `golden_digests.txt`; any record or defect count in `_report.json` that a test pins;
- class counts only if P-3 was broken (they must not move: 122, 78, 61).
Then clippy in both workspaces, the audits, `package_name_guard.py`, `test_inventory.py check`, commit, and ONE
`scripts/verify.sh` pass at full scope (root workspace and desktop). The acceptance command runs through the door.

## 5. Every twin the number must move on

| Number | Sheet (hub snapshot) | Printed sheet | Comparison (import) |
|---|---|---|---|
| Class line and levels | `class_levels` in the saved file; the summary's level | reads the same snapshot | the `diff` fold runs both comparison tests again; E5.1 writes no list |
| Base attack, three saves | `compute_class_chassis` rows (single class and the fold) | same explanation rows | same fold |
| Hit points, skill points | `multiclass_fold` / `hit_die_source` from the monster class record | same rows | same fold |
| Size modifier: AC, touch, attack, CMB, CMD | `combat_size_modifiers` (`class_shared_core.rs:1410`) | same rows | same fold |
| Size: carrying capacity, weapon damage steps | `contract::encumbrance_size_for_race`, `damage_total.rs:1095, 1213`, `pilot_compute_corpus.rs:627-1051` | same rows | same fold |
| Size and Vision words | the roster DTO | `print/blocks/core.rs:73`, `print_pf_blocks.rs:308` read `list_race_creation_roster`: they move with the roster, with no edit to a `print` file | not compared |
| Land speed and other modes | `land_speed_row` (`character_hub.rs:3732-3794`) through `race_corpus()` | same row | same fold |
| Ability changes | the roster's `abilityAdjustments`, added once by the form into the saved scores | the saved scores | the import states final scores |

All eight callers of `race_size_for_race_token` in `pilot_compute*`, `contract.rs`, `damage_total.rs` and
`pre_tokens.rs` move together because S2 is fixed inside the function, not at a call site.
Import: `pcg_import/map.rs` and `catalog.rs` are `map` token files, not held. If a comparison row needs one of
them, commit what is done and return `declined` naming the file. The Dragon build (`pf_goldielocks`) is E5.4's.

## 6. Saved shapes

None changes (P-4). `race_id` and `class_levels[].class_id` take new values only; no field, no version.
So no old-save test is owed by the rule; still add one cheap assertion to the acceptance test: a file saved with a
monster race loads back equal. Existing saved characters: a race key still resolves to its race first (P-5), and
no existing race gains `race_types` (P-8), so no saved character's numbers move. Prove it with the unchanged
print and seed hashes (`pf_seed_render_hash.rs` must not move; if it moves, stop: that is a `print` token file).

## 7. Tests and what each proves

| Test | Where | Proves | Does not prove |
|---|---|---|---|
| `a_monster_race_holds_its_racial_hit_dice_as_class_levels` | `character_hub.rs` tests | the three creatures create, save a change, hold `(class, n)` from the record, and total the class row; one mixed creature saves | the other monster races; races above 20 hit dice unless one of the three is |
| converter: a Pathfinder monster record states its racial class and count | `codex-ingest` | the arm, the `n`, the defect on an unresolved class, Starfinder unchanged | the 1,270 real records (step 3's diff does) |
| every offered monster race agrees in two sources | `race_resolver.rs` or `character_hub.rs` tests | size (package row against `BaseSize` fact) and `n` (package `monster_class` tail against the converted fact) for the whole roster | that either source matches the oracle beyond what E0.1 and the converter state |
| the 41 monster classes resolve; a race that does not grant one is refused; a wrong count is refused | `generic_class_chassis.rs`, `class_shared_core.rs` | P-3, P-6 | spell rows, class features (E5.2, E5.3) |
| no picker offers a monster class | `character_hub.rs` tests | "not a free pick" | the form's rendering |
| roster tests, `raceRoster.test.ts`, `raceCreationCoverage.test.ts` | hub, TS | the picker's one generic pass, the withheld list by mechanism | a click-through of the form (`ui-smoke`, only if `spec.json` gains a row) |

## 8. The receipt's count, and how to state it

"Monster races that resolve" = the roster's monster entries (step 6.3). State it against 1869 and 1809 (E0.1), and
close the gap by mechanism, each with its count and command, summing to the gap:
other publishers and books with no converted data; kind `companion`; no package row (the 46 and any other);
class unresolved; `n` unreadable; older printing of a shared name (12 names); slug disagreement; no chassis row
at `n` (0 if P-6 holds, else up to 70). Two implementations for the headline number: the roster test's count and
a Python join of the three data sources. The two sides count different things (oracle lines against offered
races); say that in the text, as E0.1 does.

## 9. What this plan's proof does not cover

- Only three records were read end to end; the plan's shape claims for the other 1,194 rest on counts, not reads.
- Not checked: how `validate_hit_point_levels`, starting wealth and the feat seeds of `compose_character_input`
  behave for a monster class as the only class; a `MONSTERCLASS` on a `.MOD` or `.COPY` line; a record with two
  `MONSTERCLASS` tokens (0 of 1243 corpus files hold two; 11 hold none); the `Compare Var … Eq 0` clause on the
  base attack row of the three class records (what sets that variable).
- Not checked: whether `MONSTER_BOOKS` is loadable in every runtime that calls `race_size_for_race_token`
  (the ingest crate's `pre_tokens.rs:166` is one caller). If not, P-1 falls back.
- No cargo command was run in this stage; every RED line above is expected, not observed.
- Wall time: step 3 rewrites about 5×10^4 files' version lines (estimate, from the kind counts of
  `data/sheet_rules`); if E0.P's measure puts the card past one cycle, split at the seam the card names:
  steps 2-3 (converter and data), then steps 4-8 (engine, hub, picker).
