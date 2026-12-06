//! The local samples check, converter half: every `.pcg` under `$CODEX_SAMPLE_DIR` goes through the
//! converter the `pcg_import` sidecar runs, and one line per file says converted or not, with each
//! error line. Files are named by their place in the sorted list, never by name: no sample's name or
//! text is printed. Unset, the output says `skipped: CODEX_SAMPLE_DIR is not set` (CI).
//! The committed Skald/Shifter build (`tests/fixtures/pcg_characters/skald`, our own file) goes the
//! same path on every run, so the path is checked where the samples are absent.
//!
//! The app half (save, and the notes' "Import Errors" lines) is the desktop's `pcg_sample_dir_import`.
//!
//! **Does not cover:** whether the converted file computes or saves (the desktop half); PCGen's totals
//! (`pcg_import_parity`). It asserts only that the fixture converts; a sample that does not convert is
//! printed, not failed.

use std::path::{Path, PathBuf};

#[path = "common/operator_samples.rs"]
mod operator_samples;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One result line per file; `Ok` when the converter wrote its import file.
fn convert(label: &str, pcg: &Path, scratch: &Path) -> Result<(), String> {
    let result = codex_ingest::pcg_import::run(pcg, &scratch.join("out.json"), &repo_root()).map(|wire| {
        let mut lines = wire.report.unmapped_classes.iter().map(|class| format!("class not in our data: {class}")).collect::<Vec<_>>();
        lines.extend(wire.report.unmapped_race.iter().map(|race| format!("race not in our data: {race}")));
        lines
    });
    match &result {
        Ok(lines) => {
            println!("{label}: converted");
            lines.iter().for_each(|line| println!("{label}:   {line}"));
        }
        Err(err) => println!("{label}: not converted: {err}"),
    }
    result.map(|_| ())
}

#[test]
fn every_pcg_in_the_sample_dir_converts_or_says_why() {
    let scratch = std::env::temp_dir().join(format!("codex-pcg-sample-dir-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let fixture = repo_root().join("tests/fixtures/pcg_characters/skald/skald.pcg");
    convert("fixture skald", &fixture, &scratch).expect("the committed Skald/Shifter build converts");
    match operator_samples::sample_dir_pcgs() {
        None => println!("skipped: CODEX_SAMPLE_DIR is not set"),
        Some(files) => {
            let converted = files.iter().enumerate().filter(|(at, pcg)| convert(&format!("sample {} of {}", at + 1, files.len()), pcg, &scratch).is_ok()).count();
            println!("samples: {} file results, {converted} converted", files.len());
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
}
