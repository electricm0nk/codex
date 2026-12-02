//! Integration tests for the shipped corpus and catalogs: cache shapes, catalogs against the corpus, licence and product-identity screening, fixtures re-derived from the PCGen oracle.
//!
//! One test program instead of one per file: each module below was its own `tests/*.rs` program and
//! keeps its tests and assertions unchanged. Run one module: `cargo test --test corpus_catalogs <module>::`.

#[path = "../common/mod.rs"]
mod common;
#[path = "../support/paths.rs"]
mod paths;

mod acg_class_coverage_report;
mod acg_equipment_and_spell_field_completion;
mod acg_equipment_resolves;
mod acg_spell_list_resolves;
mod apg_class_coverage_report;
mod apg_equipment_resolves;
mod apg_spell_list_resolves;
mod bestiary1_cr3_monsters_resolve;
mod bestiary1_monster_subset_01_resolves;
mod bestiary1_monster_subset_02_resolves;
mod bestiary1_monster_subset_03_resolves;
mod bestiary1_monster_subset_04_resolves;
mod bestiary1_monster_subset_05_resolves;
mod bestiary1_monster_subset_06_resolves;
mod bestiary1_monster_subset_07_resolves;
mod bestiary1_monster_subset_08_resolves;
mod bestiary1_natural_attack_provenance;
mod class_feature_catalogs_serve_converted_prose;
mod class_feature_corpus_keys_unique;
mod class_feature_declared_product_identity_is_withheld;
mod copied_spell_rows_inherit_their_base_spell_fields;
mod core_rulebook_corpus_cache_shape;
mod corpus_license_counts_match_records_on_disk;
mod corpus_records_carry_valid_license_fields;
mod cpr_corpus_manifest;
mod crb_equipment_and_spell_field_completion;
mod crb_feat_catalog_matches_corpus;
mod crb_table_store_completeness;
mod crb_variant_spells_inherit_base_level;
mod derived_evaluator_fixture_check_class_feature;
mod derived_evaluator_fixture_check_class_feature_consumer_quantity;
mod derived_evaluator_fixture_check_companion;
mod derived_evaluator_fixture_check_companion_save_dc;
mod derived_evaluator_fixture_check_monster;
mod derived_evaluator_fixture_check_monster_sla;
mod derived_evaluator_fixture_check_spell_range;
mod duergar_invisibility_sla_reaches_a_player_via_monster_codex;
mod encounter_difficulty_and_party_cr_match_rulebook_cases;
mod encounter_difficulty_from_bestiary_monsters;
mod equipment_and_spell_coverage_report;
mod equipment_gap_tables;
mod equipment_modifier_price_comes_from_its_corpus_cost;
mod equipment_provenance_narrowing_is_durable;
mod feat_effects_reach_both_compute_paths;
mod known_wizard_spells_must_be_on_the_wizard_list;
mod pathfinder_unchained_corpus_cache_shape;
mod pi_screening_regeneration_round_trip;
mod pi_table_sweep;
mod race_guide_and_unchained_feats_apply_their_bonuses;
mod sheet_rule_book_collision_census;
mod unchained_class_features_reach_the_sheet_by_corpus_key;
