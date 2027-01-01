//! One-off generation entry point for the ACG JSON cache (SD-26 Epic 3,
//! Criterion 3.3). Run via `cargo run --bin gen_cache_acg` with
//! `PCGEN_CORPUS_ROOT` pointing at a local PCGen `data/` checkout
//! (defaults to `$HOME/workspace/repos/pcgen/data`, the same
//! default `gen_cache_apg`/`tests/lst_equipment_parser.rs` and siblings
//! already use). Writes
//! `data/corpus/advanced_class_guide/{class,spell,equipment}/*.json`.
//!
//! This binary is the generator itself, not a standing production
//! surface -- it is re-run only when
//! `codex::rules_core::rules_catalog::acg` changes (per `decisions.md
//! §11.3`, the cache dumps that module's current state; it does not run
//! at app runtime).

use std::path::PathBuf;
use std::process::Command;

use codex_ingest::pcgen_import::cache_gen::acg;

fn real_now_iso8601() -> String {
    let output = Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .expect("system `date` must be available to stamp ingested_at");
    String::from_utf8(output.stdout)
        .expect("date output is valid UTF-8")
        .trim()
        .to_string()
}

fn main() {
    // HOME-relative default: the operator keeps `workspace/` in the home
    // directory and syncs it between machines, so this resolves correctly on
    // any box. `PCGEN_CORPUS_ROOT` still wins when set.
    let corpus_root = match std::env::var("PCGEN_CORPUS_ROOT") {
        Ok(configured) => PathBuf::from(configured),
        Err(_) => {
            let home = std::env::var("HOME")
                .expect("HOME must be set to locate the default PCGen corpus checkout");
            PathBuf::from(home).join("workspace/repos/pcgen/data")
        }
    };

    let manifest_dir = codex_ingest::repo_root().display().to_string();
    let out_dir = PathBuf::from(manifest_dir).join("data/corpus/advanced_class_guide");

    let ingested_at = real_now_iso8601();

    match acg::generate(&corpus_root, &out_dir, &ingested_at) {
        Ok(report) => {
            println!(
                "ACG cache generated: {} classes, {} spells, {} equipment records; ingested_at={ingested_at}",
                report.classes_written, report.spells_written, report.equipment_written
            );
            if !report.unresolved_citations.is_empty() {
                eprintln!(
                    "WARNING: {} record(s) had no resolvable LST citation: {:?}",
                    report.unresolved_citations.len(),
                    report.unresolved_citations
                );
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("ACG cache generation failed: {e:?}");
            std::process::exit(1);
        }
    }
}
