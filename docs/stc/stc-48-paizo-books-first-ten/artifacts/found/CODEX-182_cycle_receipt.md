# CODEX-182 cycle receipt

Card ID: CODEX-182 (found in E7.7, CODEX-96). Status: partial (15 of the card's 21 pf_goldielocks rows closed; 6 left
by 3 sub-causes, below).
YouTrack: CODEX-182 State In Progress (read back by REST after each write); comments: 5 (2 from CODEX-183 before this card, then 3 by this card: start, data written, partial).
Found cards: none. The 6 rows left are this card's own criterion, so they stay on it.
Base: origin/tranche-48 `d4a6ad7509`. Commits (find them with `git log --grep 'found CODEX-182'`): the keyed-row
converter fix and regenerated data, the flag-variable and unprinted-DR/SR fix and regenerated data, the difference
list, then this receipt.

## Criterion
"Converter resolves the true dragon's special abilities (Dragon ~ Bite ... Spell Resistance)". Rows: the 21 rows the
card names, `pf_goldielocks` `ability.{bite, blindsense, claw, crush, damagereduction, darkvision, dragonagecategory,
dragonsenses, frightfulpresence, immunities, immunitytofire, lowlightvision, spelllikeabilities, spellresistance,
spells, tailslap, tailsweep, vulnerabilitytocold, wing}`, `dr` and `sr` of
`tests/fixtures/pcg_characters/differences-sheet.tsv` (`grep -cP '^pf_goldielocks\t(ability\.|dr\t|sr\t)'
<file>` at the base -> 21).

## Causes found and fixed
1. **A special ability a creature's racial traits grant printed no line.** Every internal-flag rule was written
   `print: false` (`mod.rs`, "a flag is held silently"), also the `CATEGORY:Special Ability` rows (`Bite`, `Claw`,
   ... `Spells`, `Dragon Age Category`, `Dragon Senses`) that PCGen lists. Now only an `Internal` row is silent
   (`InternalFlagDecl::holds_silently`); a special ability prints as its row's `VISIBLE` says.
2. **A keyed racial row was dropped by bare-name checks.** `Crush <tab> KEY:Dragon ~ Crush` and `Tail Sweep` were
   skipped as "extended by another row" (`Crush (Huge)` ... are `Internal` size rows), and `Dragon ~ Breath Weapon`
   as an id collision with the bare `Breath Weapon` of `ce_abilities.lst:62`. A row PCGen names by its key alone
   (`InternalFlagDecl::named_by_key_only`) now skips the extension check, takes its key's id when its name's id is
   taken (`core_essentials:internal_flag:dragon_breath_weapon`), and registers its key pair only (its bare name stays
   another row's: `Special Ability|Crush` is `ce_abilities_race.lst:2344`). The same rule converted the 31 companion
   and familiar `Racial Traits <tab> KEY:Racial Traits ~ <X>` rows that had collided on `racial_traits`.
3. **A flag row's own variable read as its seed 0.** `own_var_contribs` was built for inventory records only, so
   `Damage Reduction / Magic` (`DEFINE:DragonDR|0`, `BONUS:VAR|DragonDR|5*floor((DragonAgeCategory-3)/2)`,
   `DR:DragonDR`) wrote `DR 0/Magic`. Flags' own `DEFINE` / `BONUS:VAR` rows are now indexed (`index_own_variables`),
   after the filled pools, so no flag fills a variable pool (a first try before them moved `Racial Traits ~ Horror`'s
   evolution offer to its horror-type pool; reverted).
4. **A held rule that prints no line gave no DR or SR.** `resistances` read printed lines only; the dragon's DR row is
   `Internal`. `Resistances::add_held_unprinted` reads the DR/SR entries of held `print: false` character rules
   (item rules left out: a worn item's DR/SR is read off the item); the desktop load calls it
   (`held_unprinted_lines_for`, `character_hub.rs`).

## Files (lead grant 2026-12-17)
- `crates/codex-ingest/src/pcgen_import/sheet_rule/internal_flag.rs`: `holds_silently`, `named_by_key_only`, the
  extension and id rules. New test `a_keyed_racial_row_converts_beside_a_size_row_and_a_flag_of_its_name`.
- `crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs`: print by `holds_silently`; key-only pair registration;
  `index_own_variables` (shared with the record loop) for flags. New test module `internal_flag_variable_tests`,
  test `a_flag_rows_own_variable_is_its_own_bonus_not_its_seed`.
- `src/rules_core/pilot_compute/resistances.rs`: `add_held_unprinted`, `add_dr_and_sr_entries` (the entry parser
  `resistances` already had, shared); module doc. New test `a_held_unprinted_line_gives_its_dr_and_sr_but_no_immunity`.
- `apps/desktop/src-tauri/src/character_hub.rs`: `held_unprinted_lines_for`, called after `resistances_for`.
- `data/sheet_rules/**`, `scripts/oracle_harness/var_names.json`: regenerated with
  `cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- --write` (local, 5 min 58 s, then 5 min 21 s
  for the final code). `git diff --stat origin/tranche-48...HEAD -- data | tail -1` -> 143 files changed.
  `_report.json` `rules_written` 84246 -> 84343, `var_tables` 7053 -> 7055.
  `unresolved-references.json` 2976 -> 2943: 35 removed (31 `Internal|Racial Traits ~ <X>` of `bestiary:companion:*`
  and `bestiary:monster:dog`, and 4 of True Dragon Defaults: `Dragon ~ Breath Weapon`, `Dragon ~ Crush`,
  `Dragon ~ Tail Sweep`, `True Dragon ~ Dragon Senses`), 2 added (`core_essentials:internal_flag:crush: Ability
  Focus|Crush`, `...tail_sweep: Ability Focus|Tail Sweep`, the new rules' own feat references). Derived with a python
  set diff against `git show origin/tranche-48:data/sheet_rules/_defects/unresolved-references.json`.
  `internal-flag-id-collision.json` 33 -> 0 entries (file removed); `internal-flag-extended-by-another-row.json`
  17 -> 15; `internal-flag-pair-shared.json` 10 -> 9 (same python set diff). `data/corpus` is not written by this
  converter, so it is unchanged. Files added: 31 `racial_traits_*` flags and `core_essentials:internal_flag:{crush,
  tail_sweep, dragon_breath_weapon, true_dragon_dragon_senses}`
  (`git diff --name-status origin/tranche-48...HEAD -- data/sheet_rules | awk '$1=="A"'`).
- `tests/fixtures/pcg_characters/differences-sheet.tsv`: 16 rows deleted (14 `ability.*`, `dr 20/Magic absent`,
  `sr 34 0`), 1 added (`sr 34 11`); `difference-count.txt` 72 -> 57
  (`awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l` 70 -> 55, plus 2 import rows,
  `awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-import.tsv | wc -l`).
- This receipt, the `progress.md` cycle-log line, `docs/retro/events/stc48-found-codex-182.jsonl`.
- No new test file, so no test-inventory row. Version files untouched (D-27).

## Rows: 21 = 15 closed + 6 left
Closed (pf_goldielocks parity on test-01 at `2e2dc255e2`, `PCG_PARITY_OUT` dump): `ability.` bite, claw, crush,
damagereduction, dragonagecategory, dragonsenses, frightfulpresence, immunities, spelllikeabilities, spellresistance,
spells, tailslap, tailsweep, wing (14), and `dr` (Codex now `20/Magic`, as PCGen) -> 15.
Left, by sub-cause (sums to 6):
- **Challenge rating never computed (1 row: `sr` PCGen 34, Codex 11).** The SR rule converts as `SR: CR+11`
  (`Slot(Sum[ChallengeRating, 11])`), but `CharacterFacts.challenge_rating` is set to 0 and nowhere else
  (`grep -rn 'challenge_rating' src/rules_core/sheet_rule.rs` -> the field, its 0 default and its read). PCGen's 34 is
  11 + CR 23 (race `CR:7` plus the 11 dragon-age `BONUS:MISC|CR` rows the character holds, 16). A CR model is an engine
  capability this card does not hold.
- **Default's sense-threshold rows are not carried (3 rows: blindsense, darkvision, lowlightvision).** PCGen grants
  the generic `Darkvision` / `Low-Light Vision` / `Blindsense` special abilities (`ce_abilities_race.lst:18-20`) from
  `Default.MOD` rows 32-34 (`PREVARGTEQ:DarkvisionRange,1` ...). `convert_uncovered_global_rows` carries only a
  threshold row that DEFINEs its own variable (`is_threshold_grant_row`); rows 32-38 read variables DEFINEd on row 59.
  Also the three generic rows are in no converted unit. The `vision` field already matches PCGen.
- **Race subtype facts are never filled (2 rows: immunitytofire, vulnerabilitytocold).** PCGen grants `Fire Traits`
  (`Immunity to Fire`, `Vulnerability to Cold`) from `Default.MOD` row 1660 `PRERACE:1,RACESUBTYPE=Fire`. The engine's
  `CharacterFacts.race_subtypes` is read (`Holdable::RaceSubtype`) but never filled
  (`grep -rn 'race_subtypes' src/rules_core` -> the field and its one read), and the subtype-grant rows are not
  carried into `core_essentials:ability:default` (its test names them as not carried).

## Tests (TDD)
- Red, converter: `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --lib sheet_rule::internal_flag`
  (guest) with `holds_silently` returning `true` (the old behaviour) -> 3 passed, 1 failed:
  `left: [breath_weapon, true_dragon_defaults]` (crush and dragon_breath_weapon missing; defects named them as
  extended and collided). Green after the fix: 4 passed.
- Red, flag variable: `... --lib internal_flag_variable_tests` -> `left: [Const(0)] right: [Const(20)]`; green: 1
  passed (with the 4 above, `--lib internal_flag` -> 6 passed).
- Red, resistances: `scripts/run_tests.sh -- cargo test --locked -p codex --lib rules_core::pilot_compute::resistances`
  with an empty `add_held_unprinted` -> `left: [(Some(5), "Magic")] right: [(Some(20), "Magic")]`, 4 passed 1 failed;
  green: 5 passed.
- Parity red (expected failure on the old list), test-01 at `5ed2db0850` then `2e2dc255e2`:
  `pcg_import_parity_desktop_pf_goldielocks` with `PCG_PARITY_OUT` -> 16 failures: 15 rows no longer measured, `sr`
  now 34/11; fields 345, equal 290, differences 55.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` at `4985efc01c` -> `150 changed files; 489 test files
picked`; run now: 2 desktop commands (the unit set of 48 modules, `--test packaged_resources`), `--bin class_census`,
1 `codex --lib` set, 3 `codex-ingest` bins, 1 `codex-ingest --lib` set, 7 root integration commands, 1 ingest
multi-target command, 1 python, 1 frontend (19 commands); 200 slow tests left to the PR check. Rules: each Rust file
by its module, `data/sheet_rules/**` and the difference lists by their data rule. Full print: scratchpad
`c182/picker.txt` (re-derive with the same command).

Runs (all through `scripts/run_tests.sh`, own `CARGO_TARGET_DIR`s `$HOME/cargo-target/stc48-found-CODEX-182[-b]`):
| head | command | host | result |
|---|---|---|---|
| 4985efc01c | the 15 non-desktop Rust run-now commands of the picker (each with `--locked`), the python one, and `scripts/verify.sh --local --only sheet-rules-check`, one script | test-01 | 15 + 1 `CMD_EXIT=0`; `test result` lines sum 4682 passed, 0 failed (`awk '/^test result/{p+=$4; f+=$6}'`, and a python regex sum agrees); python 89 tests OK; `sheet-rules-check` `RESULT: PASS` |
| 4985efc01c | desktop `--bin codex-desktop -- pcg_import_parity_desktop:: resistances_reach_the_load_response level_and_spell_resistance_are_rows` | test-02 | 30 passed, 0 failed, 8 ignored (slow) |
| 4985efc01c | desktop `--include-ignored pcg_import_parity_desktop_reads_abilities_casting_senses_iterative_attacks_and_damage_reduction resistances_reach_the_load_response` (the two slow tests that read DR) | test-02 | 2 passed, 0 failed |

Not run locally: the rest of the desktop unit set of the picker (1699 filtered out above), `packaged_resources` and the
frontend pair (no frontend file changed; the picker named them for the data rule); they and the slow tier, including
`pcg_import_parity_desktop_committed_characters` (every other build, which the new printed lines and the unprinted
DR/SR could move), are the PR check's (AGENTS.md rule 10).

## Audits (section 6)
1. Bundle-tag leaks (`git diff origin/develop... -- . ':!docs/stc' ':!data'`): printed nothing.
2. No-stub (`origin/develop...` and the card's `origin/tranche-48...`, case-insensitive): 0 lines each.
3. Name guard (`git diff origin/tranche-48... | python3 scripts/name_term_guard.py --scan-stdin`):
   `name-terms: stdin 1557 lines, 0 hits`, rc=0.
4. PI: the new rules are converted pinned rows of the same books (core_essentials, bestiary); no new record kind.
   `scripts/verify.sh --local --only pi-sweep` and `--only declared-pi-audit` on test-02 at `4985efc01c`: `RESULT: PASS` each.
5. Four-check on the card's diff: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. PDF: not applicable.

## Does not cover
- One character (pf_goldielocks) proves the rows; no other committed sample holds a true dragon.
- The new printed lines (each racial special ability of every creature race, 31 companion trait rows now converted)
  and the unprinted DR/SR are not compared for the other 40-odd committed builds here; the PR check's
  `pcg_import_parity_desktop_committed_characters` is the gate for them.
- `Crush` and `Tail Sweep` print their dice and DC from `CrushDice` / `TailSweepDC` ..., which the size templates set;
  the printed numbers are not compared (PCGen exports no field for them).
- The Bite rule's value (`DragonBiteReach`, target `weapon reach`) now folds from its row; no engine reader of that
  target was checked.
- The 6 rows above.
