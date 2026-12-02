#!/usr/bin/env python3
"""Write artifacts/epic_3/rename-map.tsv for E3.4 from verdicts.tsv.

Rows (tab-separated): kind, old, new, area, source
  kind   file  - one tracked file: `git mv old new`, then every reference rewritten
         dir   - one tracked folder: `git mv old new`
         fn    - one Rust function name, rewritten as a whole word in the file named by `old` (old = path::name)
  area   the grouped root test program the file joins (tests/<area>/main.rs), or `-`
  source verdicts (proposed_name), override (this script, a verdict name that collides, carries a tag, or is
         missing), or keep (the file keeps its name and only moves into its area)

Population (each is a rule below, never a hand list of paths):
  1. a tracked .rs/.py/.ts/.tsx/.mjs/.sh test or source file, outside archived-tests/, whose base name carries a
     package tag (sd<n>, ge0<n>, v0<n>), except src/bin and crates/*/src/bin binaries (a binary's name is a tool
     interface; the package-name guard counts it for Epic 4)
  2. every root test program tests/*.rs, which moves into one of the grouped programs (AREAS); two stay alone
     because each sets a process-wide environment variable its library reads once (R-8)
  3. the two existing grouped programs' folders, renamed by function
  4. Rust functions whose name carries a package tag or an epic/card/wave id
Run from the repo root: python3 <this> > artifacts/epic_3/rename-map.tsv
"""
import csv, os, re, subprocess, sys
from pathlib import Path

PKG = Path(__file__).resolve().parents[3]
VERDICTS = PKG / "artifacts/epic_3/verdicts.tsv"
TAG = re.compile(r"(?:^|[_\-])(sd\d+|ge0\d|v0\d)(?=$|[_\-.])", re.I)
ALONE = {"rules_catalog_feature_facts_read_the_package", "rules_catalog_reads_the_package"}
DIRS = {
    "tests/sd13_progression": "tests/class_level_progression_2_to_10",
    "tests/sd18_widening": "tests/class_level_progression_11_to_20",
}

# Verdict names that collide in one folder, still carry a tag, are missing, or point into another folder.
OVERRIDE = {
    # root programs (stem -> stem)
    "ge06_pilot_input_contract": "pilot_input_contract",
    "sd13_half_orc_bounded_race_semantics": "half_orc_race_traits_bounded",
    "sd13_half_orc_race_semantics_recognition": "half_orc_race_traits",
    "sd13_paladin_partial_caster_effective_caster_level": "paladin_effective_caster_level",
    "sd20_contract_receipt_signature_threading": "pilot_receipt_signature_threading",
    "sd27_size_modifiers_to_armor_class": "size_modifiers_on_armor_class",
    "sd27_size_modifiers_to_touch_cmb_cmd_and_attack": "size_modifiers_on_touch_cmb_cmd_and_attack",
    "sd13_paladin_total_spells_per_day": "paladin_total_spells_per_day",
    "sd13_sorcerer_spell_save_dcs": "sorcerer_spell_save_dcs",
    "sd13_sorcerer_spells_known_counts": "sorcerer_spells_known_counts",
    "sd13_sorcerer_spells_per_day_counts": "sorcerer_base_spells_per_day",
    "sd13_sorcerer_total_spells_per_day": "sorcerer_total_spells_per_day",
    "sd13_wizard_base_attack_and_saves": "wizard_base_attack_and_saves",
    "sd13_wizard_evocation_school_powers": "wizard_evocation_school_powers",
    "sd13_wizard_level1_prepared_spell_baseline": "wizard_level1_prepared_caster_baseline",
    "sd13_wizard_spell_save_dcs": "wizard_spell_save_dcs",
    "sd14_saved_character_envelope": "saved_character_store_round_trip",
    "sd18_barbarian_level11_greater_rage": "barbarian_level11_greater_rage",
    "sd18_fighter_level11_armor_training3": "fighter_level11_armor_training_3",
    "sd18_monk_level11_diamond_body": "monk_level11_diamond_body",
    "sd18_paladin_level11_aura_of_justice": "paladin_level11_aura_of_justice",
    "sd18_ranger_level11_quarry": "ranger_level11_quarry",
    "sd18_ranger_level16_improved_evasion": "ranger_level16_improved_evasion",
    "sd18_ranger_level17_hide_in_plain_sight": "ranger_level17_hide_in_plain_sight",
    "sd18_rogue_level11_sneak_attack": "rogue_level11_sneak_attack",
    "sd18_dwarf_defensive_training": "dwarf_defensive_training",
    "sd18_dwarf_greed": "dwarf_greed",
    "sd18_dwarf_hardy": "dwarf_hardy",
    "sd18_dwarf_stability": "dwarf_stability",
    "sd18_dwarf_stonecunning": "dwarf_stonecunning",
    "sd18_elf_elven_immunities": "elf_elven_immunities",
    "sd18_elf_elven_magic": "elf_elven_magic",
    "sd18_elf_keen_senses": "elf_keen_senses",
    "sd18_gnome_defensive_training": "gnome_defensive_training",
    "sd18_gnome_hatred": "gnome_hatred",
    "sd18_gnome_illusion_resistance": "gnome_illusion_resistance",
    "sd18_gnome_keen_senses": "gnome_keen_senses",
    "sd18_half_elf_elven_immunities": "half_elf_elven_immunities",
    "sd18_half_elf_keen_senses": "half_elf_keen_senses",
    "sd18_half_orc_intimidating": "half_orc_intimidating",
    "sd18_halfling_fearless": "halfling_fearless",
    "sd18_halfling_keen_senses": "halfling_keen_senses",
    "sd18_halfling_luck": "halfling_luck",
    "sd18_halfling_sure_footed": "halfling_sure_footed",
    "sd_governance_stub_registry_divergence": "stub_registry_matches_stub_manifests",
    # files outside the root programs (path -> base name)
    "crates/codex-ingest/tests/v06_corpus_trap_report.rs": "corpus_trap_report_matches_baseline.rs",
    "crates/codex-ingest/tests/sd20_spellbook_abjuration.rs": "spellbook_coverage_abjuration.rs",
    "crates/codex-ingest/tests/sd20_spellbook_conjuration.rs": "spellbook_coverage_conjuration.rs",
    "crates/codex-ingest/tests/sd20_spellbook_divination.rs": "spellbook_coverage_divination.rs",
    "crates/codex-ingest/tests/sd20_spellbook_enchantment.rs": "spellbook_coverage_enchantment.rs",
    "crates/codex-ingest/tests/sd20_spellbook_evocation.rs": "spellbook_coverage_evocation.rs",
    "crates/codex-ingest/tests/sd20_spellbook_illusion.rs": "spellbook_coverage_illusion.rs",
    "crates/codex-ingest/tests/sd20_spellbook_necromancy.rs": "spellbook_coverage_necromancy.rs",
    "crates/codex-ingest/tests/sd20_spellbook_transmutation.rs": "spellbook_coverage_transmutation.rs",
    "crates/codex-ingest/tests/sd20_spellbook_universal.rs": "spellbook_coverage_universal.rs",
    "scripts/sd32-t2a-residual-census.py": "class_feature_category_label_census.py",
    "scripts/sd32_t9_census.py": "onboarding_backlog_census.py",
    "scripts/sd32_t9_corpus_wide_pi_rescan.py": "corpus_wide_pi_rescan.py",
    "scripts/sd32_t9_pi_exposure_audit.py": "pi_exposure_audit.py",
    "scripts/sd32_t9_pi_final_disposition.py": "pi_final_disposition.py",
    "scripts/sd32_t9_pi_review_companion_monsterability.py": "pi_review_companion_monster_ability.py",
    "scripts/sd32_t9_pi_review_feat_equipment.py": "pi_review_feat_equipment.py",
    "scripts/sd32_t9_pi_review_spell.py": "pi_review_spell.py",
    "docs/release/SD-31-corpus-closure-grind/artifacts/sd31-e6-f1-002-ability-scaling-check.py":
        "ability-scaling-check.py",
    "docs/release/SD-31-corpus-closure-grind/artifacts/sd31-e6-f7-002-write-copy-spell-cache.py":
        "write-copy-spell-cache.py",
    "docs/release/SD-38-cyberpunk-red/artifacts/cycle_0/gen_sd38_workflow.py": "gen_workflow.py",
}

# 4. Rust functions (path::old -> new). Paths are pre-move; the apply script follows the file's own row.
FUNCTIONS = [
    ("apps/desktop/src-tauri/src/class_feature_descriptions.rs::slug_matches_v06_work_inventorys_own_algorithm",
     "slug_matches_work_inventorys_own_algorithm"),
    ("apps/desktop/src-tauri/src/class_feature_feat_bridge.rs::slug_matches_v06_work_inventorys_own_algorithm",
     "slug_matches_work_inventorys_own_algorithm"),
    ("apps/desktop/src-tauri/src/character_hub.rs::feat_budget_rows_read_the_book_for_the_classes_e1_mc_refuted",
     "feat_budget_rows_read_the_book_for_the_refuted_classes"),
    ("crates/codex-ingest/src/bin/ingest_race_traits.rs::in_scope_roster_is_exactly_the_34_races_sd31_e6_f4_006_names",
     "in_scope_roster_is_exactly_the_34_named_races"),
    ("crates/codex-ingest/src/pcgen_import/formula_interpreter_corpus_wide.rs::"
     "f1_population_matches_the_current_true_formula_bearing_count_not_the_stale_sd32_census",
     "f1_population_matches_the_current_true_formula_bearing_count_not_the_stale_backlog_census"),
    ("crates/codex-ingest/src/pcgen_import/cache_gen/class_feature.rs::"
     "generate_writes_the_corpus_declared_undispatched_owner_for_the_t2a_t12_overlap",
     "generate_writes_the_corpus_declared_undispatched_owner_for_a_category_label_overlap"),
    ("src/rules_core/ability_budget.rs::ability_budget_background_and_misc_categories_are_e0_1s",
     "ability_budget_background_and_misc_categories_match_the_census"),
    ("src/rules_core/ability_budget.rs::ability_budget_class_features_granted_pools_on_e0_1_data_gap_list_render_their_sentence",
     "ability_budget_class_features_granted_pools_on_the_data_gap_list_render_their_sentence"),
    ("src/rules_core/pilot_compute/prestige_class_features.rs::none_of_the_wave48_ids_leak_onto_an_unrelated_class",
     "none_of_these_prestige_ids_leak_onto_an_unrelated_class"),
    ("crates/codex-ingest/tests/ge05_vendored_pcg_fixtures.rs::ge05_artifact", "pilot_fixture_artifact"),
    ("crates/codex-ingest/tests/sd17_b1_martial_class.rs::reports_malformed_class_lines_with_malformed_sd17_b1_diagnostic",
     "reports_malformed_martial_class_lines_with_a_malformed_diagnostic"),
    ("crates/codex-ingest/tests/sd17_b_races_and_abilities.rs::"
     "hand_build_malformed_races_and_abilities_produces_malformed_sd17_b3_diagnostic",
     "hand_build_malformed_races_and_abilities_produces_a_malformed_diagnostic"),
    ("crates/codex-ingest/tests/sd17_b_spellcasting_class.rs::"
     "reports_malformed_class_lines_with_malformed_sd17_b2_diagnostic",
     "reports_malformed_spellcasting_class_lines_with_a_malformed_diagnostic"),
    ("crates/codex-ingest/tests/sd17_c_ir_convert.rs::ir_diagnostic_converter_error_factory_carries_sd17_c_slice_tag",
     "ir_diagnostic_converter_error_factory_carries_its_slice_tag"),
    ("tests/ge06_pilot_base_computation.rs::computes_ge06_pilot_ability_modifiers_with_explanations",
     "computes_pilot_ability_modifiers_with_explanations"),
    ("tests/ge06_pilot_base_computation.rs::computes_ge06_fighter_base_chassis_with_explanations",
     "computes_fighter_base_chassis_with_explanations"),
    ("tests/ge06_pilot_input_contract.rs::loads_ge06_deterministic_pilot_input_contract_as_chosen_input",
     "loads_deterministic_pilot_input_contract_as_chosen_input"),
    ("tests/sd21_wizard_chassis_computes.rs::wizard_level_3_with_ge06_combat_posture",
     "wizard_level_3_with_pilot_combat_posture"),
    ("tests/sd21_wizard_chassis_computes.rs::wizard_level3_with_ge06_combat_posture_clears_the_combat_baseline_diagnostic",
     "wizard_level3_with_pilot_combat_posture_clears_the_combat_baseline_diagnostic"),
    ("tests/sd21_wizard_chassis_computes.rs::wizard_level3_with_ge06_combat_posture_clears_the_selected_skill_diagnostic",
     "wizard_level3_with_pilot_combat_posture_clears_the_selected_skill_diagnostic"),
    ("tests/sd21_wizard_chassis_computes.rs::wizard_level3_without_the_ge06_feats_still_stays_blocked",
     "wizard_level3_without_the_pilot_feats_still_stays_blocked"),
    ("tests/v06_wizard_rogue_skill_allocation_grounding.rs::"
     "real_wizard_ge06_fixture_gets_zero_class_skill_bonus_on_climb_intimidate_swim",
     "real_wizard_pilot_fixture_gets_zero_class_skill_bonus_on_climb_intimidate_swim"),
]
# A leading package prefix is dropped (ge08_x -> x, sd14_x -> x, sd19_x -> x) for every function in these files.
PREFIX_FILES = {"tests/ge08_package_file_lifecycle.rs": "ge08_", "tests/ge08_preview_bridge.rs": "ge08_",
                "tests/ge08_validation_and_diagnostics.rs": "ge08_",
                "tests/sd14_saved_character_envelope.rs": "sd1[49]_"}

# Grouped root programs by function. A rule is (area, regex over the old stem); the first match wins.
AREAS = [
    ("source_audits", r"wired_integration_audit|multiclass_dispatch_audit|static_audit|no_baked_manifest|no_foreign_home|identifier_discipline|stub_registry|"
                      r"live_side_names|rules_tables_citation|pi_blacklist_terms|generator_name_key|"
                      r"stale_total_engine_deferral|ingest_vocabulary"),
    ("race_rules", r"(?<![a-z])race|racial|dwarf|elf|gnome|halfling|half_orc|human_full_trait|aasimar|"
                   r"apostrophes|declared_product_identity_in_shipped_race"),
    ("character_records", r"character_hub|character_input|saved_character|package_store|ge06|ge08|"
                          r"sd20_contract|_parity$|sd20_feat_|sd20_damage|sd20_skill|money|equipment_cost|"
                          r"durability|worn_vs_carried|selected_skill|flat_footed|size_modifiers|"
                          r"snapshot_damage|companion_reaches|hybrid_diagnostic|rogue_ui"),
    ("corpus_catalogs", r"coverage_audit|corpus|cache|catalog|fixture_check|equipment|spell_list|beastiary|bestiary|"
                        r"dm_toolkit|license|pi_|product_identity|sheet_rule|feat_catalog|table_store|"
                        r"rules_tables|duergar|natural_attack|copied|variant_spell|delta_spell|"
                        r"provenance|key_uniqueness|feat_effects|arg_and_pu_feat|book_|cpr_"),
    ("class_levels", r"levelup|level_up|explanation_filter|sd25_|sd21_|sd22_|sd24_|multiclass|sd36_|sd49_|"
                     r"druid_level16|caster_level|sd27_pu_|unchained|prepared_spell_level|known_spells"),
    ("class_features", r"."),
]


def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout


def main():
    verdicts = {r["path"]: r for r in csv.DictReader(open(VERDICTS), delimiter="\t")}
    rows = []

    def new_base(path):
        if path in OVERRIDE:
            return OVERRIDE[path], "override"
        stem = Path(path).stem
        if stem in OVERRIDE:
            return OVERRIDE[stem] + Path(path).suffix, "override"
        v = verdicts.get(path)
        if not v or TAG.search(os.path.basename(v["proposed_name"])) or "/" in v["proposed_name"]:
            sys.exit(f"no usable name for {path}")
        return os.path.basename(v["proposed_name"]), "verdicts"

    # 2. root programs
    for f in sorted(git("ls-files", "tests/*.rs").split()):
        if f.count("/") != 1:
            continue
        stem = Path(f).stem
        if stem in ALONE:
            continue
        tagged = TAG.search(stem) or stem.startswith("sd_")
        base, src = new_base(f) if tagged else (Path(f).name, "keep")
        area = next(a for a, rx in AREAS if re.search(rx, stem))
        rows.append(("file", f, f"tests/{area}/{base}", area, src))
    # 1. tagged files elsewhere
    for f in sorted(git("ls-files").split("\n")):
        b = os.path.basename(f)
        if (not f or f.startswith("archived-tests/") or not re.search(r"\.(rs|py|ts|tsx|mjs|sh)$", b)
                or not TAG.search(Path(b).stem) or re.search(r"(^|/)src/bin/", f)
                or (f.startswith("tests/") and f.count("/") == 1)
                or any(f.startswith(d + "/") for d in DIRS)):
            continue
        if f.endswith(".sh") and f.startswith("docs/"):
            continue  # package run logs' shell wrappers: not a test, not in either acceptance row; Epic 4's move
        base, src = new_base(f)
        rows.append(("file", f, str(Path(f).parent / base), "-", src))
    # 3. folders
    for old, new in DIRS.items():
        rows.append(("dir", old, new, "-", "override"))
    # 4. functions
    fns = list(FUNCTIONS)
    for f, prefix in PREFIX_FILES.items():
        for m in re.finditer(rf"^\s*(?:pub\s+)?(?:async\s+)?fn\s+({prefix}\w+)", Path(f).read_text(), re.M):
            fns.append((f"{f}::{m.group(1)}", re.sub(rf"^{prefix}", "", m.group(1))))
    for old, new in fns:
        f, name = old.rsplit("::", 1)
        if not re.search(rf"\bfn\s+{name}\b", Path(f).read_text()) or TAG.search(new):
            sys.exit(f"bad function row {old}")
        rows.append(("fn", old, new, "-", "override"))
    # collisions
    seen = {}
    for kind, old, new, *_ in rows:
        if kind == "fn":
            continue
        if new in seen or (kind == "file" and Path(new).exists() and new != old):
            sys.exit(f"collision: {new} ({old}, {seen.get(new)})")
        seen[new] = old
    print("kind\told\tnew\tarea\tsource")
    for r in rows:
        print("\t".join(r))


if __name__ == "__main__":
    main()
