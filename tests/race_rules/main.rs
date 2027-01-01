//! Integration tests for races and racial traits: core races, alternate racial traits, size, racial spell-like abilities.
//!
//! One test program instead of one per file: each module below was its own `tests/*.rs` program and
//! keeps its tests and assertions unchanged. Run one module: `cargo test --test race_rules <module>::`.

#[path = "../common/mod.rs"]
mod common;
#[path = "../support/paths.rs"]
mod paths;

mod advanced_race_guide_corpus_cache_shape;
mod alternate_racial_traits_are_never_inert;
mod alternate_racial_traits_change_computed_values;
mod apostrophes_do_not_split_explanation_ids;
mod core_races_match_between_tables_and_corpus;
mod dwarf_defensive_training;
mod dwarf_greed;
mod dwarf_hardy;
mod dwarf_race_traits;
mod dwarf_stability;
mod dwarf_stonecunning;
mod elf_elven_immunities;
mod elf_elven_magic;
mod elf_keen_senses;
mod elf_race_traits;
mod gnome_defensive_training;
mod gnome_fighter_race_seam;
mod gnome_hatred;
mod gnome_illusion_resistance;
mod gnome_keen_senses;
mod gnome_race_traits;
mod half_elf_elven_immunities;
mod half_elf_keen_senses;
mod half_elf_race_traits;
mod half_orc_intimidating;
mod half_orc_race_traits;
mod half_orc_race_traits_bounded;
mod halfling_fearless;
mod halfling_keen_senses;
mod halfling_luck;
mod halfling_race_traits;
mod halfling_sure_footed;
mod human_race_traits;
mod race_size_resolution;
mod race_trait_declared_product_identity_is_withheld;
mod race_traits_granted_by_an_alternate_appear_only_when_chosen;
mod racial_sla_catalog_matches_corpus;
