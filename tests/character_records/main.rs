//! Integration tests for the character record: input loading, the pilot receipt and view model, saved-character and homebrew package stores, the wire contracts, feats, skills, money and equipment cost.
//!
//! One test program instead of one per file: each module below was its own `tests/*.rs` program and
//! keeps its tests and assertions unchanged. Run one module: `cargo test --test character_records <module>::`.

#[path = "../common/mod.rs"]
mod common;
#[path = "../support/paths.rs"]
mod paths;

mod animal_companion_reaches_view_model;
mod barbarian_damage_reduction_reaches_snapshot;
mod boundary_contract_wire_fixture_round_trip;
mod character_hub_list_saved_characters;
mod character_input_permutation_classification;
mod character_input_record;
mod equipment_cost_resolution;
mod feat_damage_bonus_resolution;
mod feat_eligibility_combat_category;
mod feat_eligibility_general_category;
mod feat_eligibility_item_creation_category;
mod feat_eligibility_metamagic_category;
mod feat_prereqs_wire_fixture_round_trip;
mod flat_footed_armor_class_excludes_dodge;
mod homebrew_package_store_lifecycle;
mod homebrew_package_validation;
mod homebrew_preview_bridge;
mod hybrid_diagnostic_grounded_contradiction;
mod level_up_preview_matches_level_up_engine;
mod level_up_wire_fixture_round_trip;
mod max_hit_points;
mod money_conversion;
mod package_store_atomic_write;
mod pilot_ability_modifiers_and_base_chassis;
mod pilot_baseline_attack_and_armor_class;
mod pilot_headless_receipt;
mod pilot_input_contract;
mod pilot_receipt_feats_match_feat_engine;
mod pilot_receipt_preserves_chassis_and_diagnostics;
mod pilot_receipt_signature_threading;
mod pilot_receipt_skills_match_skill_engine;
mod pilot_selected_skill_modifiers;
mod pilot_total_saves;
mod pilot_view_model;
mod printed_sheet_cell_map_blocks_unsupported_cells;
mod rogue_on_starting_loadout_computes;
mod saved_character_store_delete;
mod saved_character_store_round_trip;
mod selected_skill_class_skill_bonus;
mod size_modifiers_on_armor_class;
mod size_modifiers_on_touch_cmb_cmd_and_attack;
mod skill_allocation_wire_fixture_round_trip;
mod skill_ranks_class_skill_bonus;
mod skill_ranks_cross_class_cap;
mod skill_ranks_max_rank_diagnostics;
mod skill_ranks_untrained_use;
mod worn_vs_carried;
