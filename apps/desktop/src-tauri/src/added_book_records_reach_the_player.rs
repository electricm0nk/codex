//! A record of each kind of an added book reaches the catalog the player reads, with its name and
//! description, and a worn armour of the book reaches the Armor Class.
//!
//! The book here is Adventurer's Armory (equipment and feats only). The `.pcg` is our own
//! (`crates/codex-ingest/tests/fixtures/pcg_added_book_armour.pcg`), kept outside the comparison's
//! test set: one Fighter wearing Field Plate. It goes through the converter the sidecar runs and
//! the app's own `import_pcg_json`, so what is asserted is what a player's import writes.
//!
//! **Does not cover:** the print of the armour's bonus; the other records of the book; the book's
//! abilities and traits (no catalog serves them by book).

use std::path::{Path, PathBuf};

use super::*;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

#[test]
fn an_adventurers_armory_item_and_feat_are_served_with_their_words() {
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "AA" && entry.name == "Blade Boot")
        .expect("Blade Boot is served from the book");
    let words = item.description.as_deref().unwrap_or_default();
    assert!(words.contains("offhand"), "Blade Boot's own words: {words:?}");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "AdventurersArmory" && entry.name == "Sly Draw")
        .expect("Sly Draw is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("Sleight of Hand"), "Sly Draw's own words: {words:?}");
}

#[test]
fn an_adventurers_armory_armour_worn_reaches_the_armor_class() {
    let pcg = repo_root().join("crates/codex-ingest/tests/fixtures/pcg_added_book_armour.pcg");
    let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let scratch = std::env::temp_dir().join(format!("codex-added-book-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let out = scratch.join("out.json");
    let wire = codex_ingest::pcg_import::run(&pcg, &out, &repo_root()).expect("the converter reads the file");

    let custom: Vec<&str> = wire.custom.equipment.iter().map(|record| record.name.as_str()).collect();
    assert!(custom.is_empty(), "no line becomes a Create item: {custom:?}");
    let key = codex::rules_core::equipment_resolver::equipment_catalog_rows()
        .iter()
        .find(|row| row.book == "AA" && row.name == "Field Plate")
        .expect("Field Plate: no catalog row of the book")
        .key;
    let worn = wire
        .character_input
        .chosen
        .equipment_selections
        .iter()
        .any(|selection| selection.item_id == key && selection.active_state == "EquippedActive");
    assert!(worn, "Field Plate ({key}) is worn");

    let root = scratch.join("characters").join("added-book");
    let response = import_pcg_json(&std::fs::read_to_string(&out).unwrap(), &root, "added-book", "2026-12-13T00:00:00Z", "0.0.0-test").expect("the import runs");
    assert!(matches!(response.outcome, CreateCharacterResponse::Saved { .. }), "{:?}", response.outcome);

    // Field Plate's record: BONUS:COMBAT|AC|7|TYPE=Armor.
    let loaded = load_saved_character_at_root(&root).unwrap();
    let armor = loaded.explanations.iter().find(|row| row.id == "defense.armor_class.armor").map(|row| row.value);
    assert_eq!(armor, Some(7), "the AC's armour part is Field Plate's bonus");
    let _ = std::fs::remove_dir_all(&scratch);
}
