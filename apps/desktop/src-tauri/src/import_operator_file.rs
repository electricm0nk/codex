//! The app path of the local proof run (SD-42 `decisions.md §10`, E4.5; OPERATOR Q3, Q9): the
//! operator's own file goes through the converter the sidecar runs and the app's `import_pcg_json`
//! into a fresh root, and the held list the gear screen reads is checked. Counts only are printed, one
//! line per sample, labelled `operator-<n>`; every sample is checked before the test fails.
//!
//! The files are every `.pcg` in `$HOME/workspace/outbox/codex/samples/`, or `$CODEX_OPERATOR_PCG`
//! alone (`operator_samples`); none there (CI), the test prints `SKIPPED: …` and passes.
//!
//! **Does not cover:** a `.pcg` below the samples folder's top level; the screen's pixels and the print
//! (E4.MC, E5.G); PCGen's totals (`pcg_import_parity`, E4.13).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::*;
use super::operator_samples::operator_samples;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

#[test]
#[ignore = "slow"]
fn import_operator_file_held_list() {
    let samples = operator_samples();
    if samples.is_empty() {
        println!("SKIPPED: no operator .pcg under {} (decisions.md §10)", super::operator_samples::operator_samples_dir().display());
        return;
    }
    let failures: Vec<String> = samples
        .iter()
        .filter_map(|sample| std::panic::catch_unwind(|| held_list(&sample.label, &sample.pcg)).err().map(|_| format!("{}: failed (its line above)", sample.label)))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// One sample's held list, checked; a failed check panics.
fn held_list(label: &str, pcg: &Path) {
    let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let scratch = std::env::temp_dir().join(format!("codex-import-operator-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let out = scratch.join("out.json");
    let wire = codex_ingest::pcg_import::run(pcg, &out, &repo_root()).expect("the converter reads the operator's file");
    let root = scratch.join("characters").join("operator");
    let response = import_pcg_json(&std::fs::read_to_string(&out).unwrap(), &root, "operator", "2026-11-19T00:00:00Z", "0.0.0-test").expect("the import runs");
    assert!(matches!(response.outcome, CreateCharacterResponse::Saved { .. }), "the import saves a character");

    let rows = list_held_equipment_at_root(&root).unwrap();
    // Every stack the wire holds (a Carried one needs no location entry).
    let placed: BTreeSet<String> = wire.equipment_sets.copies.keys().cloned().collect();
    let listed: Vec<String> = rows.iter().flat_map(|row| row.copies.iter().map(|copy| copy.map_key())).collect();
    let listed_set: BTreeSet<String> = listed.iter().cloned().collect();
    let wire_pieces: u64 = wire.equipment_sets.copies.values().filter_map(|facts| facts.quantity).map(u64::from).sum();
    let row_pieces: u64 = rows.iter().map(|row| u64::from(row.quantity)).sum();
    let names: BTreeSet<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    // A stack's own name, or a Create item's (Codex has no record of its base).
    let custom_names: Vec<&String> = wire.equipment_sets.copies.values().filter_map(|facts| facts.name.as_ref()).chain(wire.custom.equipment.iter().map(|record| &record.name)).collect();
    let custom_shown = custom_names.iter().filter(|name| names.contains(name.as_str())).count();
    // The file's largest stacks are a row each (the trail rations of one sample).
    let largest = wire.equipment_sets.copies.values().filter_map(|facts| facts.quantity).max().unwrap_or(0);
    let largest_stacks = wire.equipment_sets.copies.values().filter(|facts| facts.quantity == Some(largest)).count();
    let largest_rows = rows.iter().filter(|row| u64::from(row.quantity) == u64::from(largest)).count();
    println!(
        "{label} app: held rows {}, stacks on the wire {}, stacks listed {}, pieces wire {wire_pieces} rows {row_pieces}, custom names {} shown {custom_shown}, rows of the largest stack ({largest}) {largest_rows}",
        rows.len(),
        placed.len(),
        listed_set.len(),
        custom_names.len()
    );
    assert_eq!(listed.len(), listed_set.len(), "no stack is listed twice");
    let unlisted = placed.difference(&listed_set).count() + listed_set.difference(&placed).count();
    assert_eq!(unlisted, 0, "every stack on the wire is on the held list, and nothing else");
    assert_eq!(row_pieces, wire_pieces, "the held list holds every piece the file places");
    assert_eq!(custom_shown, custom_names.len(), "every custom name reads on its row");
    assert_eq!(largest_rows, largest_stacks, "each of the largest stacks is one row");
    let _ = std::fs::remove_dir_all(&scratch);
}
