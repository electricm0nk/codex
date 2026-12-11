//! The local samples check, app half: every `.pcg` under `$CODEX_SAMPLE_DIR` goes through the
//! converter the sidecar runs and the app's `import_pcg_json` into a fresh root, and one line per file
//! says saved or not, then each line of the saved notes' "Import Errors" section, or each claim-blocking
//! message when the engine refused it. Files are named by their place in the sorted list, never by name.
//! Unset, the output says `skipped: CODEX_SAMPLE_DIR is not set` (CI). The committed Skald/Shifter build
//! (`tests/fixtures/pcg_characters/skald`, our own file) goes the same path on every run.
//!
//! **Does not cover:** PCGen's totals (`pcg_import_parity_desktop`); the screen and the print. It asserts
//! only that the fixture saves, that PCGen's own sample gold dragon great wyrm saves with no import
//! error, and that its sample drone file saves onto its mechanic with no import error; a sample that does not save is printed, not failed (the gate on all of them saving is a later
//! card's).

use std::path::{Path, PathBuf};

use crate::character_hub::{CreateCharacterResponse, import_pcg_json, load_character_bio_at_root};

// `character_hub` loads it too, privately; this module is not its child, so it loads its own copy.
#[allow(clippy::duplicate_mod)]
#[path = "../../../../crates/codex-ingest/tests/common/operator_samples.rs"]
mod operator_samples;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The lines under the notes' `Import Errors` heading, up to the next heading.
fn import_error_lines(notes: &str) -> Vec<String> {
    notes
        .lines()
        .skip_while(|line| !(line.starts_with('#') && line.trim_start_matches('#').trim() == "Import Errors"))
        .skip(1)
        .take_while(|line| !line.starts_with('#'))
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().to_owned())
        .collect()
}

/// Imports one file into a fresh root under `scratch`, prints its result lines; `true` when saved.
fn import(label: &str, pcg: &Path, scratch: &Path) -> bool {
    let out = scratch.join("out.json");
    let root = scratch.join("characters").join("sample");
    let _ = std::fs::remove_dir_all(&root);
    let result = codex_ingest::pcg_import::run(pcg, &out, &repo_root())
        .and_then(|_| import_pcg_json(&std::fs::read_to_string(&out).map_err(|err| err.to_string())?, &root, "sample", "2026-12-04T00:00:00Z", "0.0.0-test"));
    let (saved, lines) = match result {
        Ok(response) => match response.outcome {
            CreateCharacterResponse::Saved { .. } => (true, import_error_lines(&load_character_bio_at_root(&root).expect("a saved character's bio loads").notes)),
            CreateCharacterResponse::Blocked { diagnostics } => (false, diagnostics.into_iter().filter(|d| d.claim_blocking).map(|d| d.message).collect()),
        },
        Err(err) => (false, vec![err]),
    };
    println!("{label}: {}", if saved { "saved" } else { "not saved" });
    lines.iter().for_each(|line| println!("{label}:   {line}"));
    saved
}

#[test]
fn import_error_lines_reads_only_its_own_section() {
    let notes = "Story.\n\n## Import Errors\n\n- Wand: not in our books\n- Fireball: not on the class list\n\n### Custom parts not applied\n\n- x";
    assert_eq!(import_error_lines(notes), ["- Wand: not in our books", "- Fireball: not on the class list"]);
    assert!(import_error_lines("no section").is_empty());
}

#[test]
fn every_pcg_in_the_sample_dir_saves_or_says_why() {
    let scratch = std::env::temp_dir().join(format!("codex-pcg-sample-dir-app-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let fixture = repo_root().join("tests/fixtures/pcg_characters/skald/skald.pcg");
    assert!(import("fixture skald", &fixture, &scratch), "the committed Skald/Shifter build saves");
    match operator_samples::sample_dir_pcgs() {
        None => println!("skipped: CODEX_SAMPLE_DIR is not set"),
        Some(files) => {
            let saved = files.iter().enumerate().filter(|(at, pcg)| import(&format!("sample {} of {}", at + 1, files.len()), pcg, &scratch)).count();
            println!("samples: {} file results, {saved} saved", files.len());
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

/// Where one of PCGen's own samples lives: `$PCGEN_REPO_DIR/code/testsuite/PCGfiles/<name>.pcg`, through
/// that variable only (`scripts/fetch-pcgen-oracle.sh` prints it). `Err` says why the test is skipped.
fn oracle_sample_path(repo_dir: Option<&str>, name: &str) -> Result<PathBuf, String> {
    match repo_dir.filter(|dir| !dir.is_empty()) {
        Some(dir) => Ok(Path::new(dir).join(format!("code/testsuite/PCGfiles/{name}.pcg"))),
        None => Err(format!("SKIPPED {name}: PCGEN_REPO_DIR is not set (run scripts/fetch-pcgen-oracle.sh and export what it prints)")),
    }
}

#[test]
fn the_oracle_sample_resolves_only_through_its_variable() {
    assert_eq!(oracle_sample_path(Some("/oracle"), "x"), Ok(PathBuf::from("/oracle/code/testsuite/PCGfiles/x.pcg")));
    for unset in [None, Some("")] {
        let why = oracle_sample_path(unset, "x").expect_err("no variable, no path");
        assert!(why.starts_with("SKIPPED x: PCGEN_REPO_DIR is not set"), "{why}");
    }
}

/// The converter's file, and the saved notes' import errors (`Ok`) or the claim-blocking messages (`Err`).
type OracleImport = (codex_ingest::pcg_import::wire::ImportFile, Result<Vec<String>, Vec<String>>);

/// One of PCGen's own samples through the converter and the app's import into a fresh root. `None`
/// (a loud skip that names the sample) when `PCGEN_REPO_DIR` is unset; a set variable whose checkout
/// lacks the sample fails, so a broken oracle never reads green.
fn import_oracle_sample(name: &str) -> Option<OracleImport> {
    let pcg = match oracle_sample_path(std::env::var("PCGEN_REPO_DIR").ok().as_deref(), name) {
        Ok(pcg) => pcg,
        Err(why) => {
            eprintln!("{why}");
            println!("{why}");
            return None;
        }
    };
    assert!(pcg.is_file(), "PCGEN_REPO_DIR is set but the oracle sample {} is absent (run scripts/fetch-pcgen-oracle.sh)", pcg.display());
    let scratch = std::env::temp_dir().join(format!("codex-pcg-oracle-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let out = scratch.join("out.json");
    let root = scratch.join("characters").join(name);
    let file = codex_ingest::pcg_import::run(&pcg, &out, &repo_root()).expect("the converter reads the file");
    let response = import_pcg_json(&std::fs::read_to_string(&out).unwrap(), &root, name, "2026-12-10T00:00:00Z", "0.0.0-test").expect("the import runs");
    let outcome = match response.outcome {
        CreateCharacterResponse::Saved { .. } => Ok(import_error_lines(&load_character_bio_at_root(&root).expect("the bio loads").notes)),
        CreateCharacterResponse::Blocked { diagnostics } => Err(diagnostics.into_iter().filter(|d| d.claim_blocking).map(|d| format!("{}: {}", d.id, d.message)).collect::<Vec<_>>()),
    };
    let _ = std::fs::remove_dir_all(&scratch);
    Some((file, outcome))
}

/// PCGen's sample gold dragon great wyrm saves through the app's import: its race, its 30 Dragon
/// levels (8 racial hit dice, 22 from its age kit) and its race's casting are all held, and the notes
/// list no import error.
#[test]
fn a_great_wyrm_gold_dragon_saves_with_no_import_error() {
    let Some((_, outcome)) = import_oracle_sample("pf_goldielocks") else { return };
    assert_eq!(outcome, Ok(Vec::new()), "the file saves and its notes list no import error");
}

/// PCGen's sample drone file imports onto its mechanic (the master file beside it): the mechanic
/// saves with no import error, holds its drone (the block prints the drone race), and its save holds
/// the drone's chassis under the drone's chooser.
///
/// **Does not cover:** the chassis, feats and mods printing on the block. This mechanic holds two AIs,
/// so its drone's level comes from its `Mechanic AI Level Divestment` picks, whose records the
/// converted package does not hold; the drone's level reads 0 and its companion modifier is not held.
#[test]
fn a_drone_file_saves_onto_its_mechanic_with_no_import_error() {
    use crate::rule_system_adapter::RuleSystemAdapter;
    let Some((file, outcome)) = import_oracle_sample("sf_mechanic_drone") else { return };
    assert_eq!(outcome, Ok(Vec::new()), "the mechanic saves and its notes list no import error");
    let chosen = &file.character_input.chosen;
    assert!(chosen.class_levels.iter().any(|c| c.class_id == "core:class:mechanic"), "{:?}", chosen.class_levels);
    assert!(
        chosen.selected_choices.iter().any(|c| c.choice_set_id == "core:companion_mod:drone" && c.selection_id == "core:pool_option:drone_chassis_selection_stealth"),
        "{:?}",
        chosen.selected_choices
    );
    let chassis = crate::sf_adapter::StarfinderAdapter.chassis_resolve(&codex_ingest::pcg_import::map::character_input_of(&file));
    assert!(chassis.sheet_lines.iter().any(|l| l.kind == crate::sf_drone_print::COMPANION_KIND && l.id == "core:race:drone"), "the drone block prints");
}
