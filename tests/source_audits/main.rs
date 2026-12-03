//! Integration tests for static audits of the source tree: no stubs, no package-tagged identifiers, no baked paths.
//!
//! One test program instead of one per file: each module below was its own `tests/*.rs` program and
//! keeps its tests and assertions unchanged. Run one module: `cargo test --test source_audits <module>::`.

#[path = "../common/mod.rs"]
mod common;
#[path = "../support/paths.rs"]
mod paths;

mod deferral_text_matches_existing_total_engines;
mod generator_name_key_screening_static_audit;
mod live_code_names_no_ingest_qualifier;
mod multiclass_dispatch_files_no_stub_audit;
mod no_baked_manifest_dir_in_production;
mod no_foreign_home_paths;
mod pi_blacklist_terms_rust_python_agree;
mod rendered_prose_has_no_ingest_vocabulary;
mod rules_tables_citation_burn_down;
mod shipping_source_has_no_bundle_tag_identifiers;
mod shipping_source_has_no_stubs_audit;
mod stub_registry_matches_stub_manifests;
