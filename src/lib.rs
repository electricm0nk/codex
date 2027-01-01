//! Codex: a character-sheet builder.
//!
//! The PCGen converter and oracle harness that used to live in this crate
//! moved to `crates/codex-ingest` (SD-36 Epic A / operator ruling D1): PCGen
//! is a converter input and a test oracle, never a run-time dependency of
//! the live sheet engine. See `codex_ingest::pcgen_import` /
//! `codex_ingest::oracle_validation`.
// The generated per-book spell row chains (spell_resolver.rs, spell_catalog.rs) nest one `Chain` per book;
// the default limit (128) stops a release build at about 100 books.
#![recursion_limit = "512"]

pub mod campaign;
pub mod homebrew_authoring;
pub mod rules_core;
pub mod saved_character;
pub(crate) mod support;

/// Installs the process-wide data root a packaged app reads its bundled `data/` from; see
/// [`support::paths::set_data_root`].
pub use support::paths::set_data_root;
