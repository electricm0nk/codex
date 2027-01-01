# CODEX-170 cycle receipt

Card ID: CODEX-170 (found in CODEX-147; CODEX-147 waits on it). Status: complete (attempt 3, below; attempt 2 was partial).
YouTrack: CODEX-170 State Done; tag `todd-review` (the Brigand decision block at the top of the description); comments: 7 (lead read by REST, 2026-12-20, after the last write of run 3).
Found cards: CODEX-190 (Done) and CODEX-191 (Done; receipt `artifacts/found/CODEX-191_cycle_receipt.md`). Lead read by REST, 2026-12-20.
Commits on `stc48/found-CODEX-170` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-170'`): attempt 1 `eca29bd243` (Guileful Polyglot languages, Brigand); this attempt `71ef5d5a1e`, `0322698e5b`, `f8d5cdf265`, `ec184dc968`, `2c57bb91a4`, `30ebb4bc78`, `1130687d55`, plus this receipt. Base: origin/tranche-48 `2c255295b4` (attempt 1), `91170935a4` at landing.

## Criterion
"Add engine records or printed targets for: the race-alternate favored class bonus (pf_Paladin `ability.bonusenergyresistance2x`), the Kingmaker campaign trait Brigand, and Guileful Polyglot's languages." Rows of `tests/fixtures/pcg_characters/differences-sheet.tsv`, all three deleted (`git diff origin/tranche-48... -- tests/fixtures/pcg_characters/differences-sheet.tsv | grep '^-[^-]'`):
- `pf_Paladin ability.bonusenergyresistance2x held absent` (this attempt)
- `pf_Rogue ability.brigand held absent` (attempt 1)
- `pf_Rogue ability.guilefulpolyglotaklogianthallitvarisian held absent` (attempt 1)

`difference-count.txt` 113 -> 110 (`cat tests/fixtures/pcg_characters/difference-count.txt`); sheet rows 100 (`awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l`).

## What remains (why partial)
One sub-cause, 1 of 1: the race gate of the Favored Class sub-tab's race alternates. Every race alternate is offered with the right class gate, but its race gate (`Holds core_rulebook:template:ishuman` and the like) is never met, because no race identity template is held: a race's `Racial Traits ~ <race>` record converts from its `.MOD` row only and drops the plain row's `TEMPLATE:` (CODEX-190). The importer path and the printed sheet are closed (the pf_Paladin row is gone and the gate passes); adding a race alternate by hand in the Favored Class sub-tab shows it unqualified ("requires IsHuman"). Measurement: `grep -rl 'template:is[a-z]*"' data/sheet_rules | wc -l` -> 1239 files carry such a gate; `python3 -I <script below>` -> 925 records whose own row is a `.MOD`, 179 of them with no record for the plain row they modify (class_feature 67, ability 61, feat 48, spell 2, race_trait 1). The fix is a converter closure change with a 179-record ripple; it is CODEX-190's.

## Files (lead grant)
Code:
- `scripts/ingest_race_trait_generic.py`: `--favored-class-bonus` writes every live `*_abilities_race*.lst` row whose TYPE has the segment `FavoredClassBonus` (books with a corpus dir; held rows skipped), no ledger needed.
- `crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs`: `favored_class_bonus_records` adds those corpus entries to the converter population as `race_trait` units (the work inventory leaves them out by design).
- `src/rules_core/sheet_rule.rs`: `HeldSeed::from_character` takes Favored Class picks (not the hit point and skill rank records); `held_set_skipping` holds the favored class's FavoredClass record, as its class's (`holder_class`, so Paladin's Detect Evil stays the class's spell rows); `label_with_languages` prints `(Nx)` for a favored class bonus taken N times; `find` lets a race trait printing that states words only yield to one stating a number (as equipment already did).
- `src/rules_core/ability_budget.rs`: the Favored Class sub-tab offers the favored class's race alternates (gated by `ability_prereqs::unmet`), one printing per name (`find`'s); the gap entry `race_alternates` is gone; Class Features shows no favored class bonus pool.
- `crates/codex-ingest/src/pcg_import/map.rs`: a race alternate FCB line (`TYPE:...FavoredClass<X>`) maps to its record, as Favored Class picks at the class's levels after the HP and skill rank bonuses; saves the favored class when the file has none.
- Attempt 1: `apps/desktop/src-tauri/src/trait_picker.rs`, `src/rules_core/trait_effects.rs` (Brigand), `sheet_rule.rs` `label_with_languages` (Guileful Polyglot).

Data:
- `data/corpus/**/race_trait_generic/*.json`: 754 new records (`git diff --name-only --diff-filter=A origin/tranche-48... -- data/corpus | wc -l`): advanced_class_guide 70, advanced_players_guide 54, advanced_race_guide 291, blood_of_the_beast 67, heroes_of_golarion 10, horror_adventures 22, occult_adventures 41, ultimate_intrigue 7, ultimate_psionics 124, ultimate_wilderness 68; all `license` OGL, 0 redacted (`... | xargs grep -l 'redacted PI' | wc -l` -> 0). 493 of them restamped to the audit's wiring class by `cargo run -p codex-ingest --bin restamp_wiring_class -- <the ten books>` (all `static -> computed`; no other file moved).
- `data/corpus/<9 books>/LICENSE.json`: `records_processed` restated to the on-disk count with a dated note (advanced_class_guide states none).
- `data/sheet_rules`: 807 new files (754 race_trait + 53 `_vars`), 221 modified (granted_by back-links and the like), by `cargo run -q --locked -p codex-ingest --bin sheet_rule_convert -- --write`; refused 0; race_trait 2635 -> 3389. A second converter run after the restamp moved nothing. `scripts/oracle_harness/var_names.json` +54 lines.

Tests and pins:
- `src/rules_core/sheet_rule.rs` test `a_favored_class_race_alternate_is_held_per_level_and_prints_its_count`.
- `src/rules_core/ability_budget.rs` tests `ability_budget_favored_class_offers_the_favored_class_race_alternates`, `ability_budget_favored_class_offers_one_printing_of_a_race_alternate`; updated `..._counts_only_levels_of_the_favored_class` and the census test.
- `crates/codex-ingest/src/pcg_import/fixtures_tests.rs`: `pcg_import_fixtures_a_race_alternate_favored_class_bonus_is_its_record`; the pool-pick test accepts subtab `favored_class`.
- `scripts/tests/test_ingest_race_trait_generic.py`: `FavoredClassBonusRowTests` (4).
- Re-pinned with the reason in place: `apps/desktop/src-tauri/src/corpus_ingest_diagnostic.rs` (advanced_race_guide corpus-only 1701 -> 1992 = live 2498 - 506), `src/rules_core/pilot_compute/conditional_notes.rs` (Ac +1, aspect entries +4, combat maneuver entries +1, each record named), `crates/codex-ingest/tests/sheet_rule_convert_gate.rs` (the 754 records outside the inventory, counted), `tests/corpus_catalogs/sheet_rule_book_collision_census.rs` (5 race_trait names two books print), `docs/governance/corpus-trap-baseline.tsv` + `scripts/corpus_trap_audit_baseline.py` + `scripts/tests/test_corpus_trap_audit_baseline.sh` (shared name 249 -> 251: `acg_abilities_race.lst` 55/59 and 183/201 print one KEY twice).
- `tests/fixtures/pcg_characters/differences-sheet.tsv`, `difference-count.txt`.
- No new test file, so no inventory row; `python3 scripts/test_inventory.py check` -> `ok: 1443 units = 1443 inventory rows`. Version files untouched (D-27).

## Tests (TDD)
Red first: `ability_budget_favored_class_offers_one_printing_of_a_race_alternate` on test-01 before its change -> `left: [advanced_players_guide..., advanced_race_guide...] right: [advanced_race_guide...]`, 1 failed. The other new tests of this attempt were written before their code but first run after it: no red run is on record for them.
Rework: holding the FavoredClass record without its class dropped Paladin's Detect Evil spell rows (3 new parity differences, slow run at `71ef5d5a1e`); fixed in `0322698e5b` (retro `rework`).

Runs (all through `scripts/run_tests.sh`; S = scratchpad logs):
| head | what | host | result |
|---|---|---|---|
| 71ef5d5a1e | engine: `cargo test --locked --lib -- rules_core::ability_budget::tests::ability_budget_favored_class rules_core::sheet_rule::evaluate_tests::a_favored_class rules_core::sheet_rule::evaluate_tests::a_language_choice` | test-01 | 5 passed, 0 failed |
| 71ef5d5a1e | importer: `cargo test --locked -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcg_import::map::` | test-02 | 37 passed, 0 failed |
| 71ef5d5a1e | picker lane B (16 commands) | here | 14 exit 0; python unittest 1 failure = CODEX-189 cause 4 (ACG remediation dry run; 0 of its 1107 changed paths were new records); frontend 0/3 for want of `node_modules` in the tree, then locally with one linked in: `3/3 test files passed` |
| 71ef5d5a1e | picker lane A cmd 1, desktop bin | test-02 | 1502 passed, 1 failed (ARG corpus-only count; re-pinned in f8d5cdf265) |
| 0322698e5b | `cargo test ... codex-desktop --bin codex-desktop -- --include-ignored pcg_import_parity_desktop abilities::tests::abilities_favored_class` | test-01 | `39 passed; 0 failed` (pf_Paladin green, its row deleted and not measured) |
| 0322698e5b | lane A: codex lib picker list | test-02 | 1716 passed, 1 failed (situational census; re-pinned in ec184dc968, then 8 of 8 `conditional_notes::`) |
| ec184dc968 | lane A: corpus_catalogs; ingest targets; verify trap stage | test-02 | 3 failures, each fixed and re-run below (LICENSE counts; 5 book collisions; trap: 493 wiring-class mismatches, all new records, and 2 shared KEYs) |
| 2c57bb91a4 | lane C: codex lib list; corpus_catalogs; ingest targets `--no-fail-fast`; ingest lib list; desktop `corpus_ingest_diagnostic:: pcg_import_parity_desktop abilities:: trait_picker` | test-01 | 1718 passed 0 failed; 38/0; 262 passed 1 failed (`gate_race_trait`, fixed in 30ebb4bc78: `sheet_rule_convert_gate` 32 passed 0 failed); 599/0; 100/0 |
| 1130687d55 | `scripts/verify.sh --local --only corpus-trap-audit --only corpus-trap-audit-selftest --only shape-coverage-standing-gate` | test-01 | PASS, PASS, PASS (`wiring-class-mismatch=0 ... shared-name-distinct-records=251`, all at registered counts) |
| 1130687d55 | lane D: the run-now commands the picker added after `find` changed (11) | test-01 | 11 of 11 exit 0, every `test result:` 0 failed: codex lib list 2236 passed; codex-ingest lib list 640; character_records 53; class_features 591; class_level_progression_11_to_20 352; class_level_progression_2_to_10 1136; class_levels 224; corpus_catalogs 117; race_rules 183; source_audits 12; codex-ingest targets `--no-fail-fast` 317 over 46 result lines |

Slow tier and whole-workspace runs: left to the PR check (AGENTS.md rule 10). The parity gate's slow tests ran once at `0322698e5b`; the commits after it change pins, corpus metadata (`wiring_class`, `LICENSE.json`) and `find` for five race_trait names no committed character holds, which the non-slow parity tests at `2c57bb91a4` read.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` at `1130687d55`:
```
1811 changed files; 605 test files picked
note: a search by name; a test that reads the changed code only through another function or module is not picked, and its slow tests are not listed; the PR check is the gate (back-test: python3 scripts/affected_tests.py backtest --commits 300)

run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop
    cargo test -p codex --bin class_census
    cargo test -p codex --lib -- rules_core::ability_budget:: rules_core::ability_prereqs:: rules_core::body_slots:: rules_core::character_input:: rules_core::class_census:: rules_core::class_feature_pool_catalog:: rules_core::composed_input:: rules_core::converted_prose:: rules_core::corpus_loader:: <module> <module> <module> <module> (lead, 2026-12-20: the names of some existing modules are cut from this pasted line as `<module>`; the picker prints the full list again: `python3 scripts/affected_tests.py --base <ref>`)
    cargo test -p codex-ingest --bin corpus_literal_sweep
    cargo test -p codex-ingest --bin declared_pi_shipping_audit
    cargo test -p codex-ingest --bin enrich_companion_raw_tokens
    cargo test -p codex-ingest --bin enrich_equipment_raw_tokens
    cargo test -p codex-ingest --bin enrich_monster_ability_raw_tokens
    cargo test -p codex-ingest --bin enrich_monster_raw_tokens
    cargo test -p codex-ingest --bin enrich_spell_raw_tokens
    cargo test -p codex-ingest --bin gen_book_cache
    cargo test -p codex-ingest --bin gen_equipment_gap_tables
    cargo test -p codex-ingest --bin ingest_pu_classes
    cargo test -p codex-ingest --bin ingest_race_traits
    cargo test -p codex-ingest --bin ingest_races
    cargo test -p codex-ingest --bin neutral_name_token_map
    cargo test -p codex-ingest --bin reconcile_description_pi_stamps
    cargo test -p codex-ingest --bin repair_spell_citations
    cargo test -p codex-ingest --bin restamp_wiring_class
    cargo test -p codex-ingest --bin settle_equipment_prices
    cargo test -p codex-ingest --bin sheet_rule_convert
    cargo test -p codex-ingest --bin v06_corpus_trap_report
    cargo test -p codex-ingest --lib -- oracle_validation::race_trait_formula_bar_check:: oracle_validation::selected_parity_dimensions:: pcg_import::fixtures_tests:: pcg_import::map:: pcgen_import::cache_gen::acg:: pcgen_import::cache_gen::class_feature:: pcgen_import::cache_gen::class_feature_grants:: pcgen_import::cache_gen::equipment_copy_citation_repair:: pcgen_import::cache_gen::equipment_ga
  rust integration test targets:
    cargo test -p codex --test character_records -- animal_companion_reaches_view_model:: barbarian_damage_reduction_reaches_snapshot:: flat_footed_armor_class_excludes_dodge:: hybrid_diagnostic_grounded_contradiction:: pilot_ability_modifiers_and_base_chassis:: pilot_baseline_attack_and_armor_class:: pilot_headless_receipt:: pilot_receipt_preserves_chassis_and_diagnostics:: pilot_selected_skill_m
    cargo test -p codex --test class_features -- barbarian_level11_greater_rage:: barbarian_level1_chassis:: barbarian_rage_power_slots:: bard_base_attack_and_saves:: bard_base_spells_per_day:: bard_bonus_spells:: bard_fascinate_dc:: bard_level1_class_features_and_spell_blockers:: bard_spell_level_access_ladder:: bard_spell_save_dcs:: bard_spells_known_counts:: bard_total_spells_per_day:: bard_ver
    cargo test -p codex --test class_level_progression_11_to_20 -- druid_level11:: druid_level12:: druid_level13:: druid_level14:: druid_level15:: paladin_level13:: paladin_level14:: paladin_level15:: paladin_level16:: paladin_level17:: paladin_level18:: paladin_level19:: paladin_level20:: ranger_level12:: ranger_level13:: ranger_level14:: ranger_level15:: ranger_level18:: ranger_level19:: ranger_
    cargo test -p codex --test class_level_progression_2_to_10 -- barbarian_level10:: barbarian_level2:: barbarian_level3:: barbarian_level4:: barbarian_level5:: barbarian_level6:: barbarian_level7:: barbarian_level8:: barbarian_level9:: bard_level10:: bard_level2:: bard_level3:: bard_level4:: bard_level5:: bard_level6:: bard_level7:: bard_level8:: bard_level9:: cleric_level10:: cleric_level2:: cl
    cargo test -p codex --test class_levels -- barbarian_level_up_grants_every_new_explanation:: bard_level_up_grants_every_new_explanation:: caster_level_per_casting_class:: casting_rows_for_tabled_casters:: choice_pick_links_within_its_namespace:: class_chassis_and_hit_points_pin:: class_skill_bonus_follows_class_record:: cleric_level_up_grants_every_new_explanation:: domain_and_spirit_picks_hol
    cargo test -p codex --test corpus_catalogs -- acg_class_coverage_report:: apg_class_coverage_report:: class_feature_corpus_keys_unique:: core_rulebook_corpus_cache_shape:: corpus_license_counts_match_records_on_disk:: corpus_records_carry_valid_license_fields:: <module> derived_evaluator_fixture_check_class_feature:: derived_evaluator_fixture_check_class_feature_consumer_quantity: (lead, 2026-12-20: the names of some existing modules are cut from this pasted line as `<module>`; the picker prints the full list again: `python3 scripts/affected_tests.py --base <ref>`)
    cargo test -p codex --test race_rules -- advanced_race_guide_corpus_cache_shape:: alternate_racial_traits_are_never_inert:: alternate_racial_traits_change_computed_values:: apostrophes_do_not_split_explanation_ids:: dwarf_defensive_training:: dwarf_greed:: dwarf_hardy:: dwarf_race_traits:: dwarf_stability:: dwarf_stonecunning:: elf_elven_immunities:: elf_elven_magic:: elf_keen_senses:: elf_rac
    cargo test -p codex --test source_audits -- deferral_text_matches_existing_total_engines:: generator_name_key_screening_static_audit:: rendered_prose_has_no_ingest_vocabulary:: shipping_source_has_no_bundle_tag_identifiers::
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --test packaged_resources
    cargo test -p codex-ingest --test ability_pool_picks --test class_proficiency_line_gate --test class_records_and_closure_attestation --test class_weapon_proficiency_grant_by_type --test class_weapon_proficiency_via_converter --test corpus_cache_advanced_class_guide --test corpus_cache_advanced_players_guide --test corpus_compose_to_pilot_compute --test corpus_trap_report_matches_baseline --tes
  python script tests:
    python3 -m unittest docs/stc/stc-36-consolidation/artifacts/epic-f/scripts/structural_diff_test.py scripts/tests/test_book_onboarding_check.py scripts/tests/test_census_prestige_class_entry_requirements.py scripts/tests/test_check_difference_table.py scripts/tests/test_derive_spell_caster_level_duration_fixtures.py scripts/tests/test_derive_spell_range_fixtures.py scripts/tests/test_ingest_cla
  shell script tests:
    bash scripts/tests/test_corpus_literal_sweep.sh
    bash scripts/tests/test_corpus_trap_audit_baseline.sh
  frontend tests:
    (cd apps/desktop && npm test -- src/characterHub/raceCreationCoverage.test.ts src/characterHub/rosterErrorMessage.test.ts src/characterHub/rulesAndFeaturesSection.test.ts)
  verify.sh stages:
    bash scripts/verify.sh --local --only corpus-trap-audit --only corpus-trap-audit-selftest --only declared-pi-audit --only shape-coverage-standing-gate

left to the PR check (slow tier, never per batch; 328; names in --json):
  desktop tests/packaged_resources.rs [packaged_resources]: 1 tests
  desktop unittests src/main.rs [codex_desktop]: 231 tests
  root tests/ability_pool_picks.rs [ability_pool_picks]: 2 tests
  root tests/class_levels/main.rs [class_levels]: 6 tests
  root tests/class_proficiency_line_gate.rs [class_proficiency_line_gate]: 3 tests
  root tests/class_weapon_proficiency_via_converter.rs [class_weapon_proficiency_via_converter]: 1 tests
  root tests/race_rules/main.rs [race_rules]: 1 tests
  root tests/sheet_rule_convert_gate.rs [sheet_rule_convert_gate]: 21 tests
  root tests/sheet_rule_gated_fact_grants.rs [sheet_rule_gated_fact_grants]: 2 tests
  root tests/sheet_rule_link_repair.rs [sheet_rule_link_repair]: 4 tests
  root tests/sheet_rule_natural_attack_suffix_collision.rs [sheet_rule_natural_attack_suffix_collision]: 2 tests
  root tests/sheet_rule_weapon_selectors.rs [sheet_rule_weapon_selectors]: 6 tests
  root unittests src/lib.rs [codex]: 47 tests
  root unittests src/lib.rs [codex_ingest]: 1 tests
```
(Long command lines are cut at 400 characters and the rule-per-file list, 1750+ lines, is left out; the command re-derives both.)

## Audits (diff `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: no output.
2. No-stub tokens (case-insensitive, crates src apps scripts): no output.
3. Name guard: `git diff origin/tranche-48... | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 73300 lines, 0 hits`, exit 0. No third-party game name in added code, test or file-name lines (`grep -inE 'kingmaker|golarion|paizo|tranche|stc-?48'` on the added lines: none).
4. PI: `scripts/verify.sh --local --only pi-sweep` -> `PASS pi-sweep`; `cargo run --locked -p codex-ingest --bin declared_pi_shipping_audit` -> `declared-pi-audit: CLEAN` (the stage's first run failed on a guest out of disk; `run_tests.sh` reset the guest and the rerun was clean). New records: 754 of 754 OGL, 0 PI skipped, 0 unresolved.
5. Wired integration (four checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.

## Does not cover
- The race gate (CODEX-190): no race alternate is qualified in the Favored Class sub-tab for any race; a player can add one only with the override.
- The importer matches a race alternate by its KEY slug, else by its label; two candidates with one label and no slug match import nothing (a warning names the line). Only the committed pf_Paladin build exercises the path end to end.
- `(Nx)` printing is proven for one record (human paladin energy resistance, 1 and 2 copies).
- `find`'s numeric preference for race traits is proven for the druid energy resistance printing; the four other names on the collision list were checked by hand (`jq '[.[]|select(.target!=null)]|length'`: 0 for the earlier printing, 1 or 2 for the later).
- The ingest script still stamps `static`/`display`; a rerun of it would need `restamp_wiring_class` again (the shape CODEX-189 cause 4 records; its dry run now reports 1600, 1107 before, comment on CODEX-189).
- The slow tier and full sets outside the picked lists.

## The `.MOD` measurement script
Run from the repo root with `python3 -I`; reads `$PCGEN_CORPUS_ROOT` (default the pinned checkout's data dir).
```python
import json,os,glob,collections
root=os.environ.get('PCGEN_CORPUS_ROOT',os.path.expanduser('~/workspace/repos/pcgen/data')).rstrip('/')+'/'
cache={}
def lines(p):
    if p not in cache:
        try: cache[p]=open(root+p,encoding='utf-8',errors='replace').read().split('\n')
        except OSError: cache[p]=[]
    return cache[p]
recrows=set(); modrecs=[]
for f in glob.glob('data/sheet_rules/*/*/*.json'):
    try: d=json.load(open(f))
    except ValueError: continue
    for r in d if isinstance(d,list) else []:
        cr=(r.get('provenance') or {}).get('closure_rows') or []
        if not cr or '#' in r['id']: continue
        p,n=cr[0].rsplit(':',1); recrows.add((p,int(n)))
        L=lines(p); first=L[int(n)-1].split('\t')[0] if int(n)<=len(L) else ''
        if first.endswith('.MOD'): modrecs.append((r['id'],p,first))
idx=collections.defaultdict(list)
for p in glob.glob(root+'pathfinder/**/*.lst',recursive=True):
    rel=p[len(root):]
    if '/_pfs/' in rel: continue
    for i,l in enumerate(lines(rel),1):
        if not l or l.startswith('#'): continue
        f=l.split('\t'); name=f[0].strip()
        if name.endswith('.MOD') or '.COPY=' in name or not name: continue
        key=next((x[4:] for x in f if x.startswith('KEY:')),name)
        cat=next((x[9:] for x in f if x.startswith('CATEGORY:')),'')
        idx[key.upper()].append((rel,i,cat.upper()))
aff=collections.Counter()
for rid,p,first in modrecs:
    nm=first[:-4]; cat=''
    if nm.startswith('CATEGORY=') and '|' in nm: cat,nm=nm[9:].split('|',1)
    cands=[c for c in idx.get(nm.upper(),[]) if (not cat or c[2]==cat.upper())]
    if cands and not any((c[0],c[1]) in recrows for c in cands): aff[rid.split(':')[1]]+=1
print('records whose own row is a .MOD:',len(modrecs))
print('of them, plain target row has no record:',sum(aff.values()),dict(aff))
```


# Attempt 3 (2026-12-17): the remainder, CODEX-190, closed

Status: complete. CODEX-170 is Done and CODEX-190 is Done; both were read back by REST. Found card: CODEX-191 (Open, a subtask of CODEX-1, relates to CODEX-190, on sprint 233-3; read back).
Base: origin/tranche-48 `b3613e2173`. Commits: `git log --grep 'found CODEX-170' origin/tranche-48` after landing (code `ef2a6427c8`; the first data regeneration `8ff3d890bd` was replaced; guards and data `a9f6eafcea`; tests `71a6eeea99`; own-row citation `5f1170c89a` (code plus data); then this receipt). The hashes are from before the rebase.

## Cause and fix
A race's `Racial Traits ~ <race>` record is converted from its `.MOD` row. `core_rulebook:ability:racial_traits_human` cites `human_abilities_globalvar.lst:10`, and its corpus record has no category, so `mods_for` matched nothing and the plain row `human_abilities_race.lst:10` (`TEMPLATE:Race ~ Human`) was never read. The chain race -> Racial Traits -> Race ~ Human -> IsHuman stopped at its first link.
Fix (`crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs` `PinnedTree::mod_target`; `crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs` `plain_targets_of_mod_records`, used by `build_index`): some records are converted from a `.MOD` row of their own key, outside a `_pfs/` overlay, where no record holds the plain row the `.MOD` row modifies. Such a record now starts its closure from that plain row, then reads every `.MOD` row of the key, which is the order PCGen uses. This applies only when the record is the one such claimant of that plain row. The global `Default` ability is extended by many books' `.MOD` records, and each of them would otherwise hold the whole object and count its bonuses again.
The record is still cited by its own row first (`convert.rs` `cited_rows`), because readers join a corpus record to its rules on `closure_rows[0]` (`reference_library_catalog.rs`, `intelligent_item_catalog.rs`). Tokens are still read plain row first.
Result: `jq -c '.[0].provenance.closure_rows[0:2]' data/sheet_rules/core_rulebook/ability/racial_traits_human.json` -> `human_abilities_globalvar.lst:10`, `human_abilities_race.lst:10`. `core_rulebook:template:race_human` is granted by `racial_traits_human`, `_half_elf` and `_half_orc`, and it grants `template:ishuman`.

## Figures (each with its command)
- Records that now read their plain row: 101 (ability 44, feat 36, class_feature 20, spell 1). Records whose own row is no longer first: 0. Command: `python3 -I plain_read.py origin/tranche-48 HEAD` (script below). Before `cited_rows`, the same 101 showed as a moved first row (`first_row.py`), and `lost_own.py` printed nothing.
- The third regeneration changed only the citation order, in 128 rules (records and their `#` sub-rules) over 101 files. Checked by a one-off comparison at `5f1170c89a`: no other field moved.
- Records whose own row is a `.MOD`: 925 -> 776. Those whose plain row has no record, by the looser match of attempt 2's script: 179 -> 29. Command: the receipt's `.MOD` measurement script, `python3 -I`. All 29 have their plain row in one of 10 books with no `data/sheet_rules/<book>` folder (`ls -d data/sheet_rules/<book>` -> nothing for each). That is a different cause, a book-scope question with no race gate in it, so it is found card CODEX-191.
- `data/sheet_rules`: 1002 files changed against origin/tranche-48 (`git diff --shortstat origin/tranche-48 HEAD -- data/sheet_rules`). Converter: `cargo run -q --locked -p codex-ingest --bin sheet_rule_convert -- --write` -> `records=54244 converted=54244 refused=0 rules=84234`. `scripts/oracle_harness/var_names.json` moved with it. `data/corpus` is untouched.

## Rework
The first regeneration (`8ff3d890bd`) had no key check, no overlay check and no single-claimant check. It moved 149 records, including `_pfs/` overlay records, `apg fiery_body` (its corpus line had drifted onto `Fester (Mass).MOD`) and every book's `Default` record. Summoner's `StandardSummonerAllowed` then read N, not 1, and 2 seven-kind records lost their own row. Retro event `rework` (`docs/retro/events/stc48-found-codex-170.jsonl`).

## Behaviour changes, each pinned
- A human's race now grants its bonus feat through `Racial Traits ~ Human` (CRB p.21): new test `feat_budget_a_humans_race_grants_its_bonus_feat`. The feat-budget tests that mean "no racial feat" now take a dwarf (`without_a_racial_feat`), where before they took a human whose chain was broken.
- A starting human Fighter has 528 -> 531 eligible feats: Barrage of Styles, Defiant Luck and Surge of Success are gated on a human. I found them by printing the eligible rows once at origin/tranche-48 and once at HEAD and diffing (temporary `eprintln!`, not committed). The pin and its reason are in `src/rules_core/feat_prereqs.rs`.
- In the Favored Class sub-tab, a human paladin's race alternate is qualified: `assert!(human.qualified)` in `ability_budget_favored_class_offers_the_favored_class_race_alternates`. The aasimar alternate stays unqualified for a human.

## Tests (TDD)
- Red: `ability_budget_favored_class_offers_the_favored_class_race_alternates` with the new `qualified` assertion, at `ef2a6427c8` (code, data not regenerated), on test-01 -> `a human holds the human identity template the alternate is gated on: ["requires IsHuman"]`, 1 failed. Green after regeneration (in the codex lib list below).
- Red: `closure::tests::a_mod_rows_plain_target_is_read_first` -> compile error, `mod_target` not found; then green.
- `plain_target_tests::a_mod_record_starts_from_its_plain_row_only_as_its_one_claimant` was written after its code. There is no red run on record for it.
- New tests are in existing files, so there are no new inventory rows.

Runs, all through `scripts/run_tests.sh`:
| head | what | host | result |
|---|---|---|---|
| ef2a6427c8 | `cargo test --locked -p codex-ingest --lib -- pcgen_import::sheet_rule::closure::` | guest | 20 passed (then 21 with the claimant test) |
| a9f6eafcea | picker cmds 2, 3, 9, 10 (class_census; codex lib list; corpus_catalogs collision census; source_audits) | test-01 | 1 ok; 617 passed 9 failed (8 feat_budget, 1 feat_prereqs, fixed in `71a6eeea99`); 1 ok; 1 ok |
| a9f6eafcea | picker cmds 4-8, 12, 13 (codex-ingest bins, lib list, 24 integration targets, python unittest) | test-02 | every `test result:` ok (24 lines); lib 219 passed; python `Ran 82 tests ... OK` |
| a9f6eafcea + test edits | `cargo test --locked -p codex --lib -- --include-ignored rules_core::feat_budget:: rules_core::feat_prereqs:: rules_core::ability_budget::tests::ability_budget_favored_class` | test-01 | 59 passed, 0 failed |
| a9f6eafcea | `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- --include-ignored pcg_import_parity_desktop` (the parity gate's slow tests, once for this code state) | here (both guests held) | `36 passed; 0 failed` in 7243.82 s, committed characters included |
| a9f6eafcea | picker cmd 1 (desktop bin list) | here | `731 passed; 1 failed` in 6887.95 s: `reference_library_catalog::tests::every_record_joins_a_converted_rule_on_its_own_source_row` (Racial Traits ~ Goblin and others no longer cited by their own row first; fixed by `cited_rows`) |
| a9f6eafcea | picker cmd 11 (packaged_resources) | here | `2 passed; 0 failed` |
| 5f1170c89a | desktop `reference_library_catalog:: intelligent_item_catalog::`; codex lib `rules_core::rules_catalog:: rules_core::ability_budget::tests::ability_budget_favored_class`; codex-ingest bins `enrich_pu_class_feature_mod_closure`, `enrich_class_raw_tokens` (every reader of `closure_rows[0]`, by `grep -rln 'closure_rows.first()\|closure_rows\[0\]'`) | test-01 | 26 passed 0 failed; 668 passed 1 failed; 0 tests. The 1 failure is `golden_tests::every_catalog_table_view_and_lookup_matches_its_golden_digest` with 5 equipment gap digests. It fails the same way at origin/tranche-48 `b3613e2173` (same 5 ids, run on test-01); it is CODEX-167's, not this change's |
| 5f1170c89a | `cargo test --locked -p codex-ingest --lib -- ...convert::cited_rows_tests ...closure:: ...plain_target_tests` | test-01 | red first (`cited_rows` not found), then 22 passed |
| 71a6eeea99 | `scripts/verify.sh --local --only pi-sweep --only declared-pi-audit --only corpus-trap-audit` | test-01 | PASS, PASS (clean), PASS (all defect kinds at their registered counts) |
| 71a6eeea99 | frontend `npm test -- src/characterHub/raceCreationCoverage.test.ts src/characterHub/rulesAndFeaturesSection.test.ts` (node_modules linked from another tree) | here | `2/2 test files passed` |
The collision census's `bloodrager_bloodline_tracker` failed after the first regeneration and passed after the second. Nothing was unlisted.

Slow tier and whole-workspace runs: left to the PR check (AGENTS.md rule 10).

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` at `a9f6eafcea`. Commands are cut at 400 characters and the per-file rule list is left out; the command re-derives both.
```
1007 changed files; 105 test files picked
note: a search by name; a test that reads the changed code only through another function or module is not picked, and its slow tests are not listed; the PR check is the gate (back-test: python3 scripts/affected_tests.py backtest --commits 300)

run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- abilities:: character_hub:: character_ledger:: class_catalog:: class_catalog_generic:: class_feature_descriptions:: class_feature_feat_bridge:: class_spell_levels:: companion_pool_catalog:: equipment_catalog:: reference_library_catalog:: sf_creation::
    cargo test -p codex --bin class_census
    cargo test -p codex --lib -- rules_core::ability_budget:: rules_core::ability_prereqs:: rules_core::body_slots:: rules_core::character_input:: rules_core::class_census:: rules_core::converted_prose:: rules_core::corpus_loader:: rules_core::damage_total:: rules_core::desc_template:: rules_core::display_name:: rules_core::equipment_record:: rules_core::feat_budget:: rules_core::feat_prereqs:: ru
    cargo test -p codex-ingest --bin corpus_literal_sweep
    cargo test -p codex-ingest --bin ingest_races
    cargo test -p codex-ingest --bin sheet_rule_convert
    cargo test -p codex-ingest --bin v06_corpus_trap_report
    cargo test -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcg_import::map:: pcgen_import::class_feature_vars:: pcgen_import::feat_prereq_tokens:: pcgen_import::race_trait_tokens:: pcgen_import::sf_corpus:: pcgen_import::sheet_rule:: pcgen_import::sheet_rule::always_held:: pcgen_import::sheet_rule::attest:: pcgen_import::sheet_rule::closure:: pcgen_import::sheet_rule::convert:: pcgen_imp
  rust integration test targets:
    cargo test -p codex --test corpus_catalogs -- sheet_rule_book_collision_census::
    cargo test -p codex --test source_audits -- rendered_prose_has_no_ingest_vocabulary::
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --test packaged_resources
    cargo test -p codex-ingest --test ability_pool_picks --test class_proficiency_line_gate --test class_records_and_closure_attestation --test class_weapon_proficiency_grant_by_type --test class_weapon_proficiency_via_converter --test feat_prerequisite_enforcement --test granted_by_rules_exist --test pcg_import_parity --test racial_trait_prose_from_converted_package --test sf_core_proof --test sf
  python script tests:
    python3 -m unittest docs/stc/stc-36-consolidation/artifacts/epic-f/scripts/structural_diff_test.py scripts/tests/test_oracle_harness.py scripts/tests/test_token_coverage.py
  frontend tests:
    (cd apps/desktop && npm test -- src/characterHub/raceCreationCoverage.test.ts src/characterHub/rulesAndFeaturesSection.test.ts)

left to the PR check (slow tier, never per batch; 208; names in --json):
left to the PR check (slow tier, never per batch; 208; names in --json):
  desktop tests/packaged_resources.rs [packaged_resources]: 1 tests
  desktop unittests src/main.rs [codex_desktop]: 124 tests
  root tests/ability_pool_picks.rs [ability_pool_picks]: 2 tests
  root tests/class_proficiency_line_gate.rs [class_proficiency_line_gate]: 3 tests
  root tests/class_weapon_proficiency_via_converter.rs [class_weapon_proficiency_via_converter]: 1 tests
  root tests/sheet_rule_convert_gate.rs [sheet_rule_convert_gate]: 21 tests
  root tests/sheet_rule_gated_fact_grants.rs [sheet_rule_gated_fact_grants]: 2 tests
  root tests/sheet_rule_link_repair.rs [sheet_rule_link_repair]: 4 tests
  root tests/sheet_rule_natural_attack_suffix_collision.rs [sheet_rule_natural_attack_suffix_collision]: 2 tests
  root tests/sheet_rule_weapon_selectors.rs [sheet_rule_weapon_selectors]: 6 tests
  root unittests src/lib.rs [codex]: 41 tests
  root unittests src/lib.rs [codex_ingest]: 1 tests

why (rule per changed file):
  crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs: rule 2 rust source: lib codex-ingest of codex-ingest, module pcgen_import::sheet_rule::closure
  crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs: rule 2 rust source: lib codex-ingest of codex-ingest, module pcgen_import::sheet_rule
  data/sheet_rules/_defects/inline-formula-in-prose.json: rule 3 data: named by 60 tests, 0 stages
  data/sheet_rules/_defects/undeclared-in-pinned-tree.json: rule 3 data: named by 60 tests, 0 stages
  data/sheet_rules/_defects/unresolved-references.json: rule 3 data: named by 61 tests, 0 stages
```

## Audits (diff `origin/tranche-48...HEAD`)
1-4. Wired integration (the four checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. `git diff origin/tranche-48...HEAD | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 10411 lines, 0 hits`. Added code lines match no package, tranche or third-party game name (`grep -inE 'kingmaker|golarion|paizo|tranche|stc-?48|sd-?[0-9]'` on `^+` lines of crates, src, apps and scripts gives no output).
6. PI: `pi-sweep` PASS, `declared-pi-audit` clean (table above). The re-pointed closures read the unscreened plain row, the same way every `.MOD` row from another book is already read.

## Does not cover
- `character_hub::tests::no_offered_race_trips_the_unknown_size_diagnostic_and_an_unoffered_one_does` takes about 1 s per race in a debug build: more than 1,100 races, timed with a temporary `eprintln!`, about the same at origin (dwarf 3.48 s, elf 1.11 s) as at this head (dwarf 2.59 s, elf 0.84 s). It passed inside the cmd 1 run above.
- The 29 records whose plain row is in an unconverted book (CODEX-191).
- Records converted from a `.MOD` row whose plain row two or more such records claim, like `Default`. They read only their own row, as before.
- A record whose corpus line drifted onto a row of another key (`apg fiery_body`). It keeps its old closure. The drift itself is not measured.
- Race qualification is proven for human (engine test) and by grant chain for half-elf and half-orc (`race_human.json` granted_by). The other 39 `racial_traits_*` records each now start from their plain row (`for f in data/sheet_rules/*/ability/racial_traits_*.json; do jq -r '.[0].provenance.closure_rows[0]' $f; done`: none is a `globalvar` row), but no test for each race checks its identity template.
- A human who replaced Bonus Feat with an alternate trait depends on that alternate's record setting `Human_ReplaceBonusFeat`. No test reads that path.

## Scripts
`first_row.py` (records whose first closure row changed between two refs):
```python
import json,subprocess,sys,collections
a,b=sys.argv[1],sys.argv[2]
files=subprocess.run(['git','diff','--name-only','--diff-filter=M',a,b,'--','data/sheet_rules'],capture_output=True,text=True).stdout.split()
def first(ref,f):
    try: d=json.loads(subprocess.run(['git','show',f'{ref}:{f}'],capture_output=True,text=True).stdout)
    except ValueError: return {}
    return {r['id']:(r.get('provenance') or {}).get('closure_rows',[None])[:1] for r in d if isinstance(r,dict) and 'id' in r and '#' not in r['id']} if isinstance(d,list) else {}
c=collections.Counter()
for f in files:
    x,y=first(a,f),first(b,f)
    for i in y:
        if i in x and x[i]!=y[i]: c[i.split(':')[1]]+=1
print(sum(c.values()),dict(c))
```
`lost_own.py` is the same walk. It prints every id whose old `closure_rows[0]` is not in its new `closure_rows`.
`plain_read.py` is the same walk. It counts ids whose `closure_rows[0]` is unchanged and whose `closure_rows[1]` is a row the old list did not hold, and counts ids whose first row changed.
