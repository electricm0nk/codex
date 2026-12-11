//! An item of each of the two added Player Companion books imports as a catalog item, and the worn
//! armour's bonus reaches the Armor Class.
//!
//! The `.pcg` is our own (`crates/codex-ingest/tests/fixtures/pcg_two_new_books.pcg`), kept outside
//! the comparison's test set: one Fighter wearing the Spider-silk Bodysuit (Adventurer's Armory 2)
//! and carrying an Estoc (Melee Tactics Toolbox). It goes through the converter the sidecar runs and
//! the app's own `import_pcg_json`, so what is asserted is what a player's import writes.
//!
//! **Does not cover:** the print of the bodysuit's bonus; the other items of either book; the
//! proficiency the estoc needs (the record is printed as it stands).

use std::path::{Path, PathBuf};

use super::*;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

#[test]
fn the_two_new_books_items_resolve() {
    let pcg = repo_root().join("crates/codex-ingest/tests/fixtures/pcg_two_new_books.pcg");
    let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let scratch = std::env::temp_dir().join(format!("codex-two-new-books-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let out = scratch.join("out.json");
    let wire = codex_ingest::pcg_import::run(&pcg, &out, &repo_root()).expect("the converter reads the file");

    // Both lines resolve to catalog keys: neither is a Create item.
    let custom: Vec<&str> = wire.custom.equipment.iter().map(|record| record.name.as_str()).collect();
    assert!(custom.is_empty(), "no line becomes a Create item: {custom:?}");
    let held: Vec<(&str, &str)> = wire
        .character_input
        .chosen
        .equipment_selections
        .iter()
        .map(|selection| (selection.item_id.as_str(), selection.active_state.as_str()))
        .collect();
    for (name, state) in [("Spider-silk Bodysuit", "EquippedActive"), ("Estoc", "SelectedInactive")] {
        let key = codex::rules_core::equipment_resolver::equipment_catalog_rows()
            .into_iter()
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("{name}: no catalog row"))
            .key;
        assert!(held.iter().any(|(item, held_state)| *item == key && *held_state == state), "{name} ({key}) held {state}: {held:?}");
    }

    let root = scratch.join("characters").join("two-books");
    let response = import_pcg_json(&std::fs::read_to_string(&out).unwrap(), &root, "two-books", "2026-12-11T00:00:00Z", "0.0.0-test").expect("the import runs");
    assert!(matches!(response.outcome, CreateCharacterResponse::Saved { .. }), "{:?}", response.outcome);

    // The worn bodysuit's armour bonus (+3, its record's BONUS:COMBAT|AC|3|TYPE=Armor) is the AC's armour part.
    let loaded = load_saved_character_at_root(&root).unwrap();
    let armor = loaded.explanations.iter().find(|row| row.id == "defense.armor_class.armor").map(|row| row.value);
    assert_eq!(armor, Some(3), "the AC's armour part is the bodysuit's bonus");
    let _ = std::fs::remove_dir_all(&scratch);
}

