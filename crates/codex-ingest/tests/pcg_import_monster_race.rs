//! A monster-race character imports as its race, its racial hit dice and the creature kit that
//! adds to them, and casts at the level its race grants.
//!
//! The proof file is PCGen's own sample `pf_goldielocks.pcg` (`$PCGEN_REPO_DIR/code/testsuite/PCGfiles`),
//! a gold dragon great wyrm, with PCGen's export of it committed under
//! `scripts/oracle_harness/pcg_import_parity/exports/`. Every number is read from the converted data or
//! from that export at test time, never typed.
//!
//! **Does not cover:** the sheet's totals for the character (the desktop comparison); the age
//! template's own stat changes; any other monster race or kit.

use std::path::{Path, PathBuf};

use codex::rules_core::pilot_compute::class_chassis_sheet_rules::{creature_kit_levels, racial_hit_dice};
use codex::rules_core::pilot_compute::granted_casting_levels;
use codex_ingest::pcg_import::catalog::Catalog;
use codex_ingest::pcg_import::map::{blocking_reasons, character_input_of, convert};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn oracle_repo() -> PathBuf {
    match std::env::var("PCGEN_REPO_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var("HOME").expect("HOME")).join("workspace/repos/pcgen"),
    }
}

/// The value of `key` in PCGen's committed export of the sample.
fn exported(export: &str, key: &str) -> String {
    export.lines().find_map(|line| line.strip_prefix(&format!("{key}="))).unwrap_or_else(|| panic!("the export holds {key}")).to_owned()
}

#[test]
fn a_great_wyrm_gold_dragon_imports_with_its_race_kit_and_caster_level() {
    let pcg = oracle_repo().join("code/testsuite/PCGfiles/pf_goldielocks.pcg");
    if !pcg.exists() {
        println!("SKIPPED: the oracle's sample is absent at {} (run scripts/fetch-pcgen-oracle.sh)", pcg.display());
        return;
    }
    let export = std::fs::read_to_string(repo_root().join("scripts/oracle_harness/pcg_import_parity/exports/pf_goldielocks.txt")).expect("the committed export");
    let catalog = Catalog::load(&repo_root()).expect("the checkout holds converted rules");
    let file = convert(&std::fs::read_to_string(&pcg).unwrap(), "pf_goldielocks.pcg", &catalog).expect("the file converts");
    let input = character_input_of(&file);

    // The racial hit dice from the race's record, the rest from one of the class's creature kits.
    let (class_rule, racial) = racial_hit_dice(&input.chosen.race_id).unwrap_or_else(|| panic!("{} states its racial hit dice", input.chosen.race_id));
    let total: u8 = exported(&export, "CLASS.1.LEVEL").parse().unwrap();
    let kits = creature_kit_levels(&class_rule);
    assert!(kits.iter().any(|(_, n)| racial + n == total), "{class_rule}: {racial} racial hit dice and a kit of {:?} make the export's {total}", kits);
    let class_id = format!("class:{}", class_rule.rsplit(':').next().unwrap());
    let held: Vec<_> = input.chosen.class_levels.iter().map(|c| (c.class_id.as_str(), c.level)).collect();
    assert_eq!(held, [(class_id.as_str(), total)], "the import holds the class at the export's level");

    let refused = blocking_reasons(&input);
    assert!(refused.is_empty(), "the import is not refused: {refused:?}");

    let caster: u8 = exported(&export, "SPELLLISTCLASS.1.CASTERLEVEL").parse().unwrap();
    let granted: Vec<_> = granted_casting_levels(&input).into_iter().map(|c| (c.class_id, c.level)).collect();
    assert_eq!(granted, [("class:sorcerer_cleric_arcane".to_owned(), caster)], "the race grants the export's caster level");
}
