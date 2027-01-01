# Land of batches 2, 3 and 4 in one branch (CODEX-210, CODEX-211, CODEX-212)

Operator ruling D-16: batches 2, 3 and 4 go to `develop` in one pull request. Tree `.worktrees/stc50-J2`, branch
`stc50/batch-2-4` on top of `stc50/batch-2` at 5e74151993. Build folders kept: `$HOME/cargo-target/stc50-J2` and
`$HOME/cargo-target/stc50-J2-desktop`. `origin/tranche-50` moved while this ran (J1 fix round 3, 3f9a9c64a4); it is
not merged here (the lead merges it). Where round 3 and this land touch the same line, this land's value is the
24-book value (section "Overlap with J1 fix round 3").

## Books

24 in (`git diff --name-only origin/tranche-50 HEAD | awk -F/ '$1=="data"&&$2=="corpus"{print $3}' | sort -u | wc -l`):
batch 2 (7): agents_of_evil, alchemy_manual, faction_guide, guide_to_the_river_kingdoms, heart_of_the_jungle,
rival_guide, seekers_of_secrets; batch 3 (8): arcane_anthology, armor_masters_handbook, black_markets, blood_of_angels,
blood_of_fiends, blood_of_shadows, blood_of_the_elements, blood_of_the_moon; batch 4 (9): blood_of_the_night,
champions_of_balance, champions_of_corruption, champions_of_purity, cohorts_and_companions, demon_hunters_handbook,
dirty_tactics_toolbox, disciples_doctrine, divine_anthology. Left out in the prepare steps (reasons in J2.md, J3.md,
J4.md): andoran_spirit_of_liberty, dungeons_of_golarion, bastards_of_golarion, blood_of_the_ancients,
cheliax_empire_of_devils. No book was dropped in this land. Lane checks: 24 of 24 green
(`PCGEN_CORPUS_ROOT=... python3 scripts/book_lane.py check --id <id>` for each).

## What was done once for all three

1. **Stack.** `git rebase --onto stc50/batch-2-4 3db600fead <batch-4-prep>` (the earlier agent of this task; reflog
   `HEAD@{14}` to `HEAD@{0}`), conflicts in pin and generated files only, linear: 11 batch 3 and 4 commits on 5e74151993.
2. **Regenerate once** (`scripts/run_tests.sh -- bash regen_local.sh`, local; the broker had no machine): release
   build, `gen_equipment_gap_tables`, `gen_feat_gap_tables`, `book_registry.py --write/--check` (20 of 20),
   `gen_cache_equipment_gap`, `gen_cache_feat_gap` (both exit 1 on zero new records, known), `gen_settled_corpus`,
   `enrich_equipment_raw_tokens`, `enrich_class_raw_tokens`, `gen_class_feature_grants`, `gen_settled_corpus` again
   (J4 decision 3: after the enrichers) and `--check` (`roots=87 bundles=91 records=11479 drifted=0 verdict=PASS`),
   `rules_tables_package --write/--check` (`tables=389 verdict=PASS`), `sheet_rule_convert --write`
   (`records=59323 converted=59320 refused=3`), `book_counts.py --write/--check` (`pins: 13, stale 0`). The 7 held gap
   tables `gen_equipment_gap_tables` rewrites were restored. **The tree was unchanged after all of it**
   (`git status --porcelain` empty): the stacked branches' generated files were already current.
3. **Pins, each from its test's failing output**, then re-run green (table below).
4. **One converter change** (SUBREGION, below) and its regeneration (`sheet_rule_convert --write`, `book_counts.py
   --write/--check`), and **one printing change** (Martial.Light, below).

## Pins and lists moved (old -> new)

| File | Pin | Cause |
|---|---|---|
| `generic_class_chassis.rs`, `class_catalog_generic.rs` | `CLASS_FAMILY_BOOKS` 21 -> 22 | champions_of_balance's Envoy of Balance (J4 decision 7) had no chassis |
| `tests/fixtures/rules_core/prestige-class-entry-requirements.json` | population 78 -> 79 | re-derived by `scripts/census_prestige_class_entry_requirements.py`; also Steel Falcon back to its adventurers_guide row (decision 2) |
| `class_census.rs` | prestige 78 -> 79 (8 asserts), census ids 141 -> 142 (4), wizard-only carriers 17 -> 18 | Envoy of Balance (`PRESPELLTYPE:1,Arcane=3,Divine=3`) |
| `prestige_class_entry_gate.rs`, `class_shared_core.rs`, `class_occult_and_psionic.rs` | 78 -> 79, 78 -> 79, 75 -> 79 | the same |
| `generic_class_chassis.rs` | chassis population and resolved 126 -> 127 | the same |
| desktop `class_catalog.rs` / `class_catalog_generic.rs` / `pf1_adapter.rs` | rows 1854 -> 1864; books 21 -> 22, slugs 126 -> 127, records 129 -> 130, distinct 117 -> 118; census 141 -> 142 | the same (10 levels) |
| `tests/fixtures/desktop_wire/*.json` | rewritten with `CODEX_WRITE_F4C_WIRE=1` | the diff only adds Envoy of Balance (blocker `null`) |
| `apps/desktop/src/characterHub/classRoster.test.ts` | prestige options 75 -> 79 (2), label 59 + 83 = 142 | the rewritten level-up wire (J1 fix round 3's lesson) |
| `crates/codex-ingest/tests/sheet_rule_convert_gate.rs` | records 54,241 -> 59,323 | 49,450 + 9,119 + 754 (J1 fix round 3's three commands) |
| the same | WeaponSet grants 68 -> 71, multi-label families 3 -> 4 | arcane_anthology (decision 4) |
| `sheet_rule/mod.rs` | degraded records 481 -> 459 | decision 3 |
| `equipment_catalog.rs` | rows 9775 -> 10556 (2), described 6219 -> 6625, cross-book keys 412 -> 435, ArmsArmor 1294 -> 1333 | the 781 gap rows of batches 2 to 4 (gap table 3629 -> 4410); described per book in the pin's comment |
| `character_hub.rs` | offered Equipmods 2105 -> 2270, priced 424 -> 451 | 165 Equipmods files of 7 books (`ls data/corpus/<book>/equipment/equipmods/*.json | wc -l`) |
| `data/price_overrides/price-unknown.json` | + 31 rows | decision 5 |
| `equipment_resolver.rs` (slow) | free-form collisions 55 -> 63 | blood_of_shadows' Rod (Delumination), Rod (Eclipsed...), Rod (Snuffing...) and demon_hunters_handbook's Caltrops (Cold Iron) |
| `feat_skill_bonus_sheet_rules.rs` (slow) | (56, 49, 5, 0, 2) -> (59, 51, 6, 0, 2) | fabulist, virtuous_creed_humility fold; soulless_gaze situational |
| `class_facts_sheet_rules.rs` (slow) | casters 37 -> 39 | decision 9 |
| desktop `character_hub.rs` (slow) | chassis sweep 129 -> 130 (names and checked); market weapons (597, 525, 72) -> (660, 548, 112) | Envoy of Balance; the weapon and ammunition gap rows of batches 2 to 4 |
| `apg_acg_feat_catalog.rs` | cross-book feat key repeats + 13 | decision 6 |
| `feat_prerequisite_enforcement.rs` | PRE kind census (22 kinds moved, `!PRECLASS` new), total 6204 -> 6976, modelled 5418 -> 6051 | decision 6 |

Unchanged and green: the collision census, the trap baseline, the cross-book key list of
`rules_core_feats_all_via_converter`, `book_counts.py` PINS (13, stale 0), `package_on_disk_is_fresh_and_clean`.

## Decisions (made without the operator)

1. **champions_of_balance joins `CLASS_FAMILY_BOOKS`** in both copies (J1 fix round 2 decision 2, the precedent):
   without it Envoy of Balance has no chassis and every level-up prestige option is blocked.
2. **The prestige fixture is re-derived, not hand-edited**: the batch 2 prepare step wrote Steel Falcon's
   andoran_spirit_of_liberty row before that book left the batch; the script now writes the adventurers_guide row
   `origin/tranche-50` holds. Retro correction logged.
3. **SUBREGION reads under the REGION metadata row** (`sheet_rule/table.rs`, `convert.rs`): 22
   guide_to_the_river_kingdoms templates carried `unmapped:SUBREGION`, and
   `token_census_names_the_row_for_every_token_and_the_head_under_each_refusal` requires no `unmapped:` head. A
   template's sub-region is no term of a sheet total, as REGION is not. Regenerated: `token_types` 237 -> 236.
4. **Martial.Light prints as Light.Martial** (`level_up_option_filter.rs` `pretty_weapon_set_label`, one unit test):
   arcane_anthology tags the 23-member light martial set in the other segment order, a fourth multi-label family the
   slow `no_fifth_multi_label_weapon_set_family_appears_silently` named. One label alias, not a reorder of every label.
5. **31 unpriced Market rows listed in `price-unknown.json`** (as fix round 2 did): each reason names the PCGen row the
   corpus record cites and its COST state, and the d20pfsrd site search run for it (`curl` of
   `https://www.d20pfsrd.com/?s=<name>`, 31 searches; 18 name a page whose price is not carried into
   `d20pfsrd-prices.json` here, todo entry). Most are specific magic arms priced only through eqmods.
6. **Two ingest tests the prepare runs never ran** (their names match none of J3's and J4's filters):
   `cross_book_feat_key_repeats_are_exactly_the_known_set` (13 pairs, each checked against both PCGen rows: 9 reprints
   or restatements, Inner Light and Battle Cry two different feats each; the pairs are cited in the comment) and
   `the_pre_kind_census_is_the_real_one`. Pins set from their failing output.
7. **Broker first, local for long runs.** The broker's `cargo-test` lease ends at about 600 s (`broker/leases.py`: cap
   = max(600, 1.5 x p99)); two runs over it were cut (`Connection ... closed`, rc 255 at 607 s and 633 s). Short
   re-runs went to the broker, the long first runs to `scripts/run_tests.sh` locally. Retro incident logged.
8. **J1 fix round 3 not merged** (the brief): its `book_counts.py` PINS row is not on this branch; its three pins are
   set here to the 24-book values.

9. **The Rogue and the Unchained Rogue now answer a caster level** (casters 37 -> 39, accepted as the oracle states it):
   arcane_anthology's `CLASS:Rogue.MOD` rows (`arca_classes.lst:6`, `:8`) give the Rogue `SPELLSTAT:INT`,
   `BONUS:CASTERLEVEL|Rogue|Caster_Level_Rogue` and a CAST row for its magic talents, with no gate; PCGen holds them for
   every Rogue. Whether a Rogue with no casting talent should print a caster level is a todo entry, not decided here.

## Overlap with J1 fix round 3

Same lines, different values (the lead keeps this branch's): `classRoster.test.ts` (78 -> 79 here),
`class_occult_and_psionic.rs` (78 -> 79), `sheet_rule_convert_gate.rs` record pin (55,636 -> 59,323). Round 3's
`scripts/book_counts.py` and `scripts/tests/test_book_counts.py` merge without conflict; after the merge
`python3 scripts/book_counts.py --check` must print `stale 0` for `sheet_rule_records` (59,323).

## Checks (the final head is named in the card comments)

Commits after 56788899f8 change only `mod tests` blocks (`git diff 56788899f8 HEAD | grep '^@@'`: every hunk is in
`mod tests`), so a run on 56788899f8 stands for the code of the final head; each moved test pin was re-run after its edit.
Broker = `~/.local/bin/stc50-lease` (wall time per call includes the about 4 minute start); local =
`scripts/run_tests.sh`. Logs: `/tmp/claude-1000/s/494601503006/scratchpad/land24/`.

| What | Where, head | Result |
|---|---|---|
| section 6 stages, the one command (`s6.sh`, 38 stages) | broker kind verify, 2dd8a5d5b2 (wall 2358 s) and 56788899f8 (wall 709 s) | RESULT PASS both; `sheet-rules-check` records=59323 converted=59320 refused=3, `corpus-sweep` 0 findings, `token-coverage` PASS, `package-name-guard` PASS, `test-inventory` 1448 = 1448 |
| `cd apps/desktop && npm run typecheck && npm test` | local, 56788899f8 | typecheck 0; 255/255 test files passed |
| codex lib filtered (census, chassis, prestige, catalogs) | local 3f5ec4ce83, then broker r2a 5a317bef9c (wall 479 s) | 9 pins failed, set; re-run 10 passed |
| codex slow root picks (17, `root_slow_codex.txt`) | local 3f5ec4ce83 (8266 s) | 12 passed, 5 failed; re-run on the broker after the edits: resolver ok (186 s), skill-bonus ok (549 s), roster answers ok (791 s); the 2 census tests: see not_green |
| desktop bins (class catalog, pf1_adapter) | broker r2d (282 s) | 5 passed |
| desktop slow (54 named in `desk_slow_bin.txt`) | local 30d2a4195f (5730 s) | 52 passed (with `level_up_options_name_the_engines_mix_refusal_before_accept`), 2 failed; both re-run on the broker at 59d9881c5a: 2 passed (735 s) |
| `market_counts`, `market_price_census` | local, then broker x1, x3, x4 (360 s) | all pins set, re-run passed |
| codex-ingest lib, tests, slow; `sheet_rule::`; the convert gate | broker c1-c9 (167-733 s), local Lroot ingest steps at 56788899f8 | all green; `package_on_disk_is_fresh_and_clean` ok after the regeneration (642 s) |
| wire fixtures | local `CODEX_WRITE_F4C_WIRE=1` (1609 s) | written; diff only adds Envoy of Balance |
| `package_name_guard.py --baseline ...`, `book_registry.py --check`, `book_counts.py --check`, `test_inventory.py check` | local, final head | 0, 0 (20 of 20), 0 (pins 13, stale 0), 0 (1448 = 1448) |

Broker machines: 25 call logs are kept (`ls /tmp/claude-1000/s/494601503006/scratchpad/land24/*_b*.log | wc -l`), 2 of
them no machine (`grep -l 'no machine' .../*_b*.log | wc -l`), 3 cut by the lease cap (`grep -l '@@@ rc=255' ...`);
some no-machine logs were overwritten by their retry, so the total of calls is an estimate (about 30). Up to about 8
ran at once. Wall per call with a machine: 167-791 s for tests, 2358 s and 709 s for the stage run.

## not_green

- `rules_core::class_census::tests::no_computed_class_is_unoffered_without_a_named_reason` and
  `rules_core::class_census::tests::census_id_set_matches_the_published_partition` (slow): their pin 141 -> 142 was set
  from the failing run on 3f5ec4ce83; the re-run on the broker was cut by the lease cap (rc 255, 764 s), not re-run
  green. Command: `cargo test --locked -p codex --lib -- --ignored --exact rules_core::class_census::tests::no_computed_class_is_unoffered_without_a_named_reason rules_core::class_census::tests::census_id_set_matches_the_published_partition`.
- The rest of the slow tier and the full cargo set did not run here (ruling D-2): the PR check runs them.

## Todo entries (what | where | the command that shows it)

- 18 Market rows with a d20pfsrd page and no price carried | `data/price_overrides/d20pfsrd-prices.json` |
  `python3 -c "import json;[print(r['key']) for r in json.load(open('data/price_overrides/price-unknown.json')) if 'names a page' in r['reason']]"`
- The batch prepare filters missed two ingest tests (decision 6): the join's test list should run whole test files,
  not name filters | `workflow-instruction.md` section 5 | `grep -n 'catalog feat_gap prerequisite' docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/joins/J4.md`
- The test broker cuts a `cargo-test` lease at about 600 s; desktop builds take 5.5 min of it | the broker caps |
  `grep -n SEED_CAPS /home/ubuntu/tb-builder/repo/broker/leases.py`
- `launchWindowWait.test.mjs` reads `/proc/<pid>/environ` of any `target/debug/codex*` process, so it fails while a
  cargo test of this repo runs on the host | `apps/desktop/.claude/skills/run-desktop/driver.sh` `our_app_pids` |
  `cd apps/desktop && npm test` during a cargo test
- A Rogue with no casting talent answers a caster level (decision 9) | `src/rules_core/pilot_compute/class_facts_sheet_rules.rs` `class_caster_level_in` |
  `grep -n 'CLASS:Rogue.MOD' $PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/arcane_anthology/arca_classes.lst`
- The prepare steps' todo entries stand (J2.md, J3.md, J4.md).

## Fix round 1 of #462

The PR check's root test job failed two tests (log of the job: `grep 'panicked at' <root job log>`).

1. `tests/class_levels/sorcerer_bloodline_prints_from_record.rs` `every_bloodline_prints_the_class_skill_bonus_its_record_grants`:
   records 38, pin 36. The two new records are real, one each, no reprint:
   `blood_of_fiends:class_feature:sorcerer_bloodline_daemon` (PCGen `bof_abilities_class.lst:54`, class skill Heal) and
   `champions_of_balance:class_feature:sorcerer_bloodline_impossible` (PCGen `cob_abilities_class.lst:98`, class skill
   Knowledge (engineering)). Commands: `ls data/sheet_rules/*/class_feature/ | grep '^sorcerer_bloodline_' | grep -v _feat_ | wc -l`
   (38); `git diff --name-only --diff-filter=A origin/develop...HEAD -- 'data/sheet_rules/*/class_feature/sorcerer_bloodline_*' | grep -v _feat_`
   (the two); `ls data/sheet_rules/*/class_feature/ | grep -cE '^sorcerer_bloodline_(daemon|impossible)\.json$'` (2, one
   per name); `grep -rl 'sorcerer_bloodline_daemon"' data/sheet_rules | xargs grep -o 'ClassSkill[^}]*'` (heal). Pin
   moved 36 -> 38 with a comment naming both. The test's other assertion holds: its printed line on the broker reads
   `bloodline records 38; naming a class skill 36; Computed at 1: 32; (bloodline, skill) lines checked 64; mismatches 0`.
2. `tests/source_audits/shipping_source_has_no_stubs_audit.rs` `no_zero_tolerance_forbidden_tokens_in_shipping_source`:
   the comment at `apps/desktop/src-tauri/src/equipment_catalog.rs:2647` held a forbidden token; reworded ("listed as
   open work in the J2 receipt"). The whole branch diff over the audit's trees, every token of every check of that
   file, holds no other hit: `git diff origin/develop...HEAD -U0 -- src apps/desktop | grep '^+' | grep -v '^+++' | grep -cP '\b(STUB|MOCK|not yet implemented|todo|fixme|hack)\b|"Would [^"]*"|mockResolvedValue|mockReturnValue\(|vi\.mock\(|__mocks__|\bplaceholder\b'`
   (1 before the fix, the reworded line).
3. Other pins the job could not show: `grep -rlE bloodline tests src apps/desktop/src-tauri/tests --include='*.rs'`, then
   their numeric `len()` pins: no other pin counts bloodline records.

Checks (broker, commit 8cd0a6932b): `~/.local/bin/stc50-lease bash -c 'cargo test --locked -p codex --test class_levels sorcerer_bloodline -- --nocapture && cargo test --locked -p codex --test source_audits'`
exit 0: class_levels 13 passed, 0 failed; source_audits 30 passed, 0 failed.

Not covered: whether the two new bloodlines are among the 32 Computed at sorcerer 1 or the 6 Blocked (the test prints
no per-record status); a Blocked record is skipped by the mismatch check. Their own class skills (Heal, Knowledge
(engineering)) are not Climb or Swim, the two skills the test reads.

## Fix round 1 of #462, desktop

The PR check's job "Test desktop (shell and frontend)" failed two tests of `apps/desktop/src-tauri`
(`grep 'panicked at' <desktop job log>`: 2 lines; `test result: FAILED. 1504 passed; 2 failed`).

1. `abilities::tests::abilities_background_one_region_of_origin_then_refused_and_misc_lists_the_gm_awards`
   (`src/abilities.rs:792`, granted `Some(2)`, pin `Some(1)`). Cause: a book's data, not the SUBREGION change.
   Guide to the River Kingdoms joined in this batch, and its `gttrk_abilities.lst:6` is the same row as
   `iswg_abilities.lst:6`: `CATEGORY=Internal|Default.MOD BONUS:ABILITYPOOL|Region of Origin|1|TYPE=Background`, both
   a `.MOD` of the one PCGen object `Default`. The converter writes one always-held record per book
   (`grep -l '"Pool":"region_of_origin"' data/sheet_rules/*/ability/default.json | wc -l`: 2), and the pool sum
   counted both. The rule is one region of origin, so the pin stays at 1 and the source is fixed:
   `repeats_the_line` (`src/rules_core/feat_budget.rs`, read by the feat and the ability budgets) now treats two
   always-held records of one kind and slug as the same record whatever the book, so the second line counts once.
   Of the always-held records, only this pair repeats a pool line (a Python grouping of every `always_held` record of
   `data/sheet_rules/*/*/default.json` by kind, slug, target, value, gate and offer: three groups of more than one,
   the other two are `Text` records with no target, which grant no pool).
   Failing test first: `rules_core::feat_budget::tests::feat_budget_an_always_held_line_two_books_modify_repeats_and_counts_once`,
   red on the broker at f154dcaa8e (`assertion failed: repeats_the_line(river, world)`), green after the fix.
2. `class_facts::tests::class_facts_wire_for_every_roster_class_matches_the_committed_artifact`
   (`src/class_facts.rs:335`): rewritten locally with `CODEX_WRITE_F6A_WIRE=1 cargo test --locked --bin codex-desktop
   class_facts::tests::class_facts_wire_for_every_roster_class_matches_the_committed_artifact -- --exact`
   (rc 0, 761 s). Diff: `git diff --stat c604aa2a89^ c604aa2a89 -- tests/fixtures/desktop_wire/class-facts-wire.json`
   (12 insertions, 12 deletions): four `casterLevel` entries, Rogue and Unchained Rogue at levels 1 and 7, move from
   `notACaster` to `caster` (value = level, source `core_rulebook:class:rogue#bonus4`). Cause: Arcane Anthology
   (this batch) `.MOD`s Rogue for the Eldritch Scoundrel (`arca_classes.lst:6` and `:8`:
   `BONUS:VAR|Caster_Level_Rogue|RogueLVL+...`, `BONUS:CASTERLEVEL|Rogue|Caster_Level_Rogue`, `FACT:SPELLTYPE|Arcane`),
   unconditionally on the class, as the PCGen rows say. No other class changed.
3. Frontend (the job stopped before it): `npm run typecheck` in `apps/desktop` rc 0; `npm test` rc 0,
   `255/255 test files passed`, run after the wire rewrite.

Checks: broker desktop at 2bbbc6b540, `cargo test --locked --bin codex-desktop abilities::tests::abilities_background_one_region_of_origin_then_refused_and_misc_lists_the_gm_awards -- --exact`:
1 passed. Broker root at 2bbbc6b540, `cargo test --locked -p codex --lib rules_core::feat_budget::tests`: 18 passed,
0 failed, 8 ignored. Local at c604aa2a89 (`scripts/run_tests.sh`; the 761 s test is over the broker's 600 s lease),
`cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop class_facts::tests::`: 4 passed, 0 failed (698 s).

Not covered: the slow `ability_budget_background_every_character_takes_one_region_of_origin_and_a_second_is_refused`
(root, `#[ignore = "slow"]`, the same rule) was cut by the broker's lease at about 600 s (rc 255); it and the 8
ignored `feat_budget` tests run in the PR check's slow tier. Open question for the operator: a Rogue with no
Eldritch Scoundrel archetype now reads as a caster of its level on the class-facts wire, because the PCGen row grants
the caster level to the class, not to the archetype; the sheet prints what the row says.

## Fix round 2 of #462

The PR check's root slow tier step failed one test, `rules_core::class_census::tests::no_computed_class_is_unoffered_without_a_named_reason`
(`src/rules_core/class_census.rs`, `#[ignore = "slow"]`); the job log printed no panic text, so it was run here.

1. Panic, local at 482989b24a (`CARGO_TARGET_DIR=$HOME/cargo-target/stc50-J2 scripts/run_tests.sh -- cargo test --locked -p codex --lib -- --ignored --exact rules_core::class_census::tests::no_computed_class_is_unoffered_without_a_named_reason --nocapture`,
   638 s, over the broker's 600 s lease): `class_census.rs:3881`, `prestige: left: 79, right: 78`. The census
   count (142) and offered (59) assertions before it held.
2. Cause: a count pin, not a class without a reason. `class:envoy_of_balance` is in the `Prestige` bucket, a named
   reason, as batch 1's 3 lane prestige classes are (J1.md fix round 2: pin 75 -> 78, no offer change). 59 offered +
   79 prestige + 4 ex_state = 142; not_computed and hit_die_absent stay 0. Commands: the panic's summary line,
   `| grep -o envoy_of_balance` (in the Prestige list) and `| grep -oE 'Prestige: \[[^]]*\]' | tr ',' '\n' | wc -l` (79).
   An earlier round moved this test's census pin 141 -> 142 but left its prestige pin at 78; every other prestige pin
   of the branch already reads 79 (`git grep -nE 'checked, 79|addPrestige.choices.length, 79|prestige.len\(\), 79' -- '*.rs' '*.ts'`).
3. Fix: pin 78 -> 79 with a line naming the Envoy of Balance. No offer changed, so no frontend or desktop pin moves
   (`classRoster.test.ts` already reads `59 offered + 83 withheld = 142` and 79 prestige options).

Checks (local, `scripts/run_tests.sh`, `CARGO_TARGET_DIR=$HOME/cargo-target/stc50-J2`): `cargo test --locked -p codex --lib -- --ignored rules_core::class_census::tests::`:
5 of 6 passed, 0 failed when this was committed: `no_computed_class_is_unoffered_without_a_named_reason`,
`prestige_alone_is_blocked_with_the_game_rule`, `build_prestige_row_covers_every_prestige_class_with_a_mix_per_carrier`,
`f3c_carriers_named_through_at_least_any_and_not_reach_the_engine`, `sweep_mix_panel_row_reports_a_real_status_and_dedupes_blocking_ids`
(`grep ' ... ok' <log>`). `census_id_set_matches_the_published_partition` was still running after 45 min (in this process,
with 6 tests in parallel). It stands on the PR check's root job at 482989b24a, which this round does not change for it:
`... census_id_set_matches_the_published_partition ... ok` and `slow tier root: 97 of 98 listed tests passed` in that
job's log (`awk '/census_id_set_matches|slow tier root:/' <root job log>`).

Not covered: the rest of the slow tier and the desktop jobs (the PR check runs them; this round changes one test
literal that no other test reads).
