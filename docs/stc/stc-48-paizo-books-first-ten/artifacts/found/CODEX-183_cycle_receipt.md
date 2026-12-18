# CODEX-183 cycle receipt

Card ID: CODEX-183 (found in E7.7, CODEX-96). Status: partial (29 of 30 rows closed; the 30th waits on CODEX-182).
YouTrack: CODEX-183 State In Progress (read back by REST after each write); comments: 3 (start, data written, partial).
Found cards: none new. The open row belongs to CODEX-182 (Open), linked `relates to`, with a comment on CODEX-182.
Commits on `stc48/found-CODEX-183` (rebased onto origin/tranche-48 at landing; find them with `git log --grep 'found CODEX-183'`):
`f62ed74bfa` (converter, engine, regenerated data), `69ae6f0f7a` (difference list), then the census re-pin and this receipt.
Base: origin/tranche-48 `53fc3d6051`.

## Criterion
"Natural attacks from a held template become attack lines on the sheet; waits on CODEX-181." Rows: the 30
`pf_goldielocks weapon.{bite_natural_primary,claws_natural_primary,natural_primary_slap_tail,natural_primary_wing}.*`
rows of `tests/fixtures/pcg_characters/differences-sheet.tsv`.

## Files (lead grant 2026-12-17)
- `src/rules_core/pilot_compute/creature_race.rs`: `held_natural_attacks` reads a creature race's held template
  `#natural` rules (count and die from the rule, `2 Claws` -> 2 x Claws) as `ClassFeatureAttack`s: Strength to hit and
  to damage, every held `WeaponAttack(Named <name>)` / `Damage(Named <name>)` bonus valued for the character
  (Wing `-5` / `-(STR/2)`, Tail Slap `-5` / `+(STR/2)`), and Multiattack `+3` to hit on a rule tagged
  `NaturalSecondary`. `creature_held_rules` is the held-set builder `creature_speed_rows` already used, now shared.
  New test `a_creatures_held_template_natural_attacks_are_attack_lines`.
- `src/rules_core/damage_total.rs`: `ClassFeatureAttack.attack_terms` (named attack-roll terms); `class_feature_attacks`
  appends `held_natural_attacks`. So both the Weapons rows (`granted_attack_rows`) and the attack rows read them.
- `src/rules_core/pilot_compute_corpus.rs`: `granted_attack_combat_rows` adds `attack_terms` to the value and names each
  in the row's words (`+ Wing attack (-5) + Multiattack (+3)`); not worded "secondary natural attack", so the line keeps
  PCGen's key (`Wing (Natural/Primary)`: the `.pcg` equips all four `Natural-Primary`, `pf_goldielocks.pcg:202-208`).
- `src/rules_core/pilot_compute/mod.rs`: re-export.
- `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`: a `NATURALATTACKS` entry PCGen types
  `NaturalSecondary` (`ce_templates.lst:1009`: Wing, Tail Slap) puts that tag on its rule. New test
  `a_secondary_natural_attack_carries_the_natural_secondary_tag`.
- `data/sheet_rules/**`: regenerated once, `cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --write`
  (10 min 49 s local). 352 files changed (`git show --stat f62ed74bfa -- data | tail -1`), 356 tags added; a script that
  removes the `NaturalSecondary` tag from each new file and compares with `git show HEAD:<file>` found 0 files with any
  other change (scratchpad check, re-derivable the same way). `data/corpus` is not written by this converter.
- `tests/fixtures/pcg_characters/differences-sheet.tsv`: 30 rows deleted, 1 added
  (`pf_goldielocks weapon.bite_natural_primary.damage 4d8+24 4d8+16`); `difference-count.txt` 110 -> 81
  (`awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l` 100 -> 71, plus 10 import rows).
- `src/rules_core/pilot_compute/conditional_notes.rs`: census re-pin, "aspect entries" +3 (see "Red found on the base").
- This receipt, the `progress.md` cycle-log line, `docs/retro/events/stc48-found-codex-183.jsonl`.
- No new test file, so no test-inventory row. Version files untouched (D-27).

## Tests (TDD)
- Red: `scripts/run_tests.sh -- cargo test --locked --lib rules_core::pilot_compute::creature_race` on test-01, code
  written, data not yet regenerated -> `combat.weapon_attack_bonus.tailslap ... left: 33 right: 36`, `4 passed; 1 failed`
  (the dice, counts and damage terms already matched; the missing +3 is Multiattack, which needs the tag).
  The converter test was written with the converter change and ran green first (`1 passed`); its red was not run.
- Green after the regeneration: same command, test-01 at `69ae6f0f7a` -> `5 passed; 0 failed`.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` at `f62ed74bfa` -> `357 changed files; 537 test files
picked`; run now: 1 desktop unit set, `--bin class_census`, 1 `codex --lib` set, 3 `codex-ingest` bins, 1
`codex-ingest --lib` set, 9 root integration commands, `packaged_resources`, 1 ingest multi-target command, 1 python, 1
frontend; 309 slow tests left to the PR check (desktop main 211, root lib 48, `sheet_rule_convert_gate` 21, others).
Rules: each Rust file by its module, `data/sheet_rules/**` by its data rule. Full print: scratchpad `picker.txt`.

Runs (all through `scripts/run_tests.sh`, own `CARGO_TARGET_DIR`s `$HOME/cargo-target/stc48-found-CODEX-183[-b]`):
| head | command | host | result |
|---|---|---|---|
| f62ed74bfa | the 16 non-desktop run-now commands of the picker, one script | test-02 | 15 `CMD_EXIT=0`, 1 `CMD_EXIT=101`; `test result` lines sum 5739 passed, 1 failed (`awk '{p+=$4; f+=$6}'`); the one failure is `conditional_notes_census_matches_the_package` (below); `pcg_import_parity` 21 passed |
| f62ed74bfa | desktop `pcg_import_parity_desktop:: --include-ignored` | test-01 | 35 passed, 1 failed in 3435.55 s: pf_goldielocks, 30 listed rows no longer measured and 1 new (`bite damage 4d8+24 vs 4d8+16`); fields 345, equal 274, differences 71 |
| 69ae6f0f7a | desktop `pcg_import_parity_desktop_pf_goldielocks`, `..._the_lists_hold...`, `..._a_class_feature...` (`--include-ignored`) | test-01 | 4 passed, 0 failed |
| 69ae6f0f7a | `--lib rules_core::pilot_compute::creature_race`; `scripts/verify.sh --local --only sheet-rules-check` | test-01 | 5 passed; `RESULT: PASS` |
| 69ae6f0f7a + re-pin | `--lib rules_core::pilot_compute::conditional_notes` | test-01 | 8 passed, 0 failed |

Not run locally: the desktop picker list beyond the parity tests (1700+ tests) and the frontend pair (no frontend file
changed; the picker named them for the data rule); they and the slow tier are the PR check's (AGENTS.md rule 10).

## Red found on the base
`conditional_notes_census_matches_the_package` was red on origin/tranche-48 before this card: `aspect entries` left 461,
right 458. My data change only adds tags, which the census does not read. The +3 are SaveBonus aspects that the CODEX-170
regenerations (`8ff3d890bd`, `5f1170c89a`) gave three mythic_adventures feat records converted from a `.MOD` row, once
they hold their plain race-ability row: `android_constructed`, `syrinx_pride`, `aquatic_elf_elven_immunities` (a python
count of `Aspect` prose segments per rule over `git diff --name-only 197b0be5a6 origin/tranche-48 -- data/sheet_rules`,
7 rules up, 4 of them the favored-class bonuses the pin already counts). Re-pinned with a comment naming them.

## Remainder (1 row, one sub-cause)
- `pf_goldielocks weapon.bite_natural_primary.damage` PCGen `4d8+24`, Codex `4d8+16`. The missing `+8` is the true
  dragon's Bite ability (`Dragon ~ Bite`, `ce_abilities_race.lst:1239`, `BONUS:WEAPONPROF=Bite|DAMAGE|max(0,STR/2)`),
  which is in neither `data/corpus` nor `data/sheet_rules` (`grep -rl 'ce_abilities_race.lst:1239' data` prints nothing;
  `grep -c 'Dragon ~ Bite' data/sheet_rules/_defects/unresolved-references.json` -> its unresolved reference). That is
  CODEX-182 (Open). `held_natural_attacks` already sums every held `Damage(Named Bite)` bonus, so the row closes with
  CODEX-182 and no further code here.

## Audits (section 6, on `origin/tranche-48...HEAD`)
1. Bundle-tag leaks (data excluded): printed nothing (rc=1).
2. No-stub: printed nothing (rc=1).
3. Name guard: `name-terms: stdin 2843 lines, 0 hits`, rc=0.
4. PI: no record added; the regenerated files differ only by a tag.
5. Four-check: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. PDF: not applicable.

## Does not cover
- Only a held **template**'s natural attacks are read (rule kind `template`); a monster race row's own `NATURALATTACKS`
  are not made lines here.
- Primary natural attacks get full Strength to damage, as PCGen gives a `Natural-Primary` line; PCGen's rule of 1.5
  Strength for a sole natural attack and 0.5 for a secondary one equipped `Natural-Secondary` is not modelled. The
  template's own `±(STR/2)` rows are what make Wing and Tail Slap right here.
- Multiattack's `+3` is read from the feat being held (`feat_identity::holds`), not from the converted Multiattack rule,
  whose target is the generic `Attack` (the converter turns `TOHIT.NaturalSecondary` into `Attack`); that converter
  gap is not changed.
- Reach (`DragonBiteReach`) and any natural attack's special property (`SPROP`) are not on the line.
- One character (pf_goldielocks) proves the line; no other committed sample holds a template natural attack.
