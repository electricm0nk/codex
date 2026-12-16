//! A record of each kind of an added book reaches the catalog the player reads, with its name and
//! description, and a worn armour of the book reaches the Armor Class.
//!
//! The books here are Adventurer's Armory (equipment and feats only), Technology Guide
//! (equipment, feats, spells, one prestige class and class features) and Monster Hunter's
//! Handbook (equipment, feats, spells and class features; it has no armour with an armour bonus,
//! so no Armor Class test), and Animal Archive (equipment, feats, spells, class features, and its
//! companion and familiar creatures in the companion catalog; no armour with an armour bonus either), and
//! Martial Arts Handbook (equipment, feats and class features; no armour bonus), and Advanced Class
//! Origins (equipment, feats, spells and class features; no armour bonus), and Occult Origins (the same
//! four kinds; no armour bonus), and Haunted Heroes Handbook (the same four kinds; no armour bonus), and
//! Heroes of Golarion (equipment, feats and class features; no armour bonus), and Blood of the Beast
//! (feats, spells and class features; no items).
//! The `.pcg` files are our own
//! (`crates/codex-ingest/tests/fixtures/pcg_added_book_armour.pcg`,
//! `pcg_added_book_powered_armour.pcg`), kept outside the comparison's test set: one Fighter each,
//! wearing Field Plate or an HEV Suit. They go through the converter the sidecar runs and the app's
//! own `import_pcg_json`, so what is asserted is what a player's import writes.
//!
//! **Does not cover:** the print of the armour's bonus; the other records of the books; the books'
//! abilities, traits, skills and templates (no catalog serves them by book); a class's own words
//! (the class catalog serves its progression, and the class row of the source states no words).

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
    assert_worn_armour_reaches_the_armor_class("pcg_added_book_armour.pcg", "AA", "Field Plate", 7);
}

/// Rosewood's `BONUS:COMBAT|AC|2|TYPE=Armor` carries a glued `SPROP:` (`aa_equip_arms_armor.lst:13`); the
/// bonus is still an armour bonus.
#[test]
fn rosewood_worn_reaches_the_armor_class() {
    assert_worn_armour_reaches_the_armor_class("pcg_added_book_rosewood.pcg", "AA", "Rosewood", 2);
}

#[test]
fn a_technology_guide_item_feat_spell_class_and_class_feature_are_served() {
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "TG" && entry.name == "HEV Suit")
        .expect("HEV Suit is served from the book");
    let words = item.description.as_deref().unwrap_or_default();
    assert!(words.contains("inhaled poisons"), "HEV Suit's own words: {words:?}");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "TechnologyGuide" && entry.name == "Technologist")
        .expect("Technologist is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("technology"), "Technologist's own words: {words:?}");

    let spells = crate::spell_catalog::build_spell_catalog();
    let spell = spells
        .entries
        .iter()
        .find(|entry| entry.book == "TG" && entry.key == "Detect Radiation")
        .expect("Detect Radiation is served from the book");
    let words = spell.description.as_deref().unwrap_or_default();
    assert!(words.contains("radioactive"), "Detect Radiation's own words: {words:?}");

    let classes = crate::class_catalog::build_class_catalog();
    let levels: Vec<u8> =
        classes.entries.iter().filter(|entry| entry.class_id == "Technomancer").map(|entry| entry.level).collect();
    assert_eq!(levels, (1..=10).collect::<Vec<u8>>(), "Technomancer's ten levels are served");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "technology_guide" && row.key == "Technomancer ~ Recondition")
        .expect("Recondition is served from the book");
    assert!(feature.description.contains("timeworn"), "Recondition's own words: {:?}", feature.description);
}

#[test]
fn a_technology_guide_armour_worn_reaches_the_armor_class() {
    // HEV Suit's record: BONUS:COMBAT|AC|4|TYPE=Armor.
    assert_worn_armour_reaches_the_armor_class("pcg_added_book_powered_armour.pcg", "TG", "HEV Suit", 4);
}

#[test]
fn a_monster_hunters_handbook_item_feat_spell_and_class_feature_are_served() {
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "MHH" && entry.name == "Necklace of Beast's Might (Teeth/Undead)")
        .expect("Necklace of Beast's Might (Teeth/Undead) is served from the book");
    let words = item.description.as_deref().unwrap_or_default();
    assert!(words.contains("bleed"), "the necklace's own words: {words:?}");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "MonsterHuntersHandbook" && entry.name == "Monster Spotter")
        .expect("Monster Spotter is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("disguises"), "Monster Spotter's own words: {words:?}");

    let spells = crate::spell_catalog::build_spell_catalog();
    let spell = spells
        .entries
        .iter()
        .find(|entry| entry.book == "MHH" && entry.key == "Diminish Resistance")
        .expect("Diminish Resistance is served from the book");
    let words = spell.description.as_deref().unwrap_or_default();
    assert!(words.contains("resistance"), "Diminish Resistance's own words: {words:?}");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "monster_hunters_handbook" && row.key == "Oozemaster ~ Ooze Bomb")
        .expect("Ooze Bomb is served from the book");
    assert!(feature.description.contains("acid"), "Ooze Bomb's own words: {:?}", feature.description);
}

#[test]
fn an_animal_archive_item_feat_spell_and_class_feature_are_served() {
    // Six of the book's ten spell keys (Scamper among them) are served from an earlier book's
    // record (first key wins), so the spell checked is one only this book prints.
    // The book's equipment rows print no words of their own (`grep -c DESC: anar_equipment.lst` is
    // 0), so the item is checked by name, book and price.
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "ANAR" && entry.name == "Aquatic Pinger")
        .expect("Aquatic Pinger is served from the book");
    assert_eq!(item.cost_gp, Some(6.0), "Aquatic Pinger's price (COST:6)");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "AnimalArchive" && entry.name == "Familiar Focus")
        .expect("Familiar Focus is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("master"), "Familiar Focus's own words: {words:?}");

    let spells = crate::spell_catalog::build_spell_catalog();
    let spell = spells
        .entries
        .iter()
        .find(|entry| entry.book == "ANAR" && entry.key == "Share Shape")
        .expect("Share Shape is served from the book");
    let words = spell.description.as_deref().unwrap_or_default();
    assert!(words.contains("familiar"), "Share Shape's own words: {words:?}");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "animal_archive" && row.key == "Huntmaster ~ Bestial Challenge")
        .expect("Bestial Challenge is served from the book");
    assert!(feature.description.contains("hunting pack"), "Bestial Challenge's own words: {:?}", feature.description);
}

#[test]
fn a_martial_arts_handbook_item_feat_and_class_feature_are_served() {
    // The book prints no spells, classes or races; no item of it carries an armour bonus
    // (`grep -c 'BONUS:COMBAT|AC' mah_equipment.lst` is 0), so no Armor Class test.
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "MAH" && entry.name == "Belled Catsuit")
        .expect("Belled Catsuit is served from the book");
    let words = item.description.as_deref().unwrap_or_default();
    assert!(words.contains("bells"), "Belled Catsuit's own words: {words:?}");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "MartialArtsHandbook" && entry.name == "Octopus Style")
        .expect("Octopus Style is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("more than one enemy"), "Octopus Style's own words: {words:?}");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "martial_arts_handbook" && row.key == "Softstrike Monk ~ Feather Touch")
        .expect("Feather Touch is served from the book");
    assert!(feature.description.contains("nonlethal"), "Feather Touch's own words: {:?}", feature.description);
}

#[test]
fn an_advanced_class_origins_item_feat_spell_and_class_feature_are_served() {
    // No item of the book carries an armour bonus (`grep -c 'BONUS:COMBAT|AC' aco_equip_*.lst` is
    // 0 for both files), so no Armor Class test. The book's items print no words of their own
    // (`grep -c DESC: aco_equip_*.lst` is 0), so the item is checked by name, book and price.
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "ACO" && entry.name == "Beast Wrestler's Gauntlets (Animals)")
        .expect("Beast Wrestler's Gauntlets (Animals) is served from the book");
    assert_eq!(item.cost_gp, Some(7500.0), "the gauntlets' price (COST:7500)");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "AdvancedClassOrigins" && entry.name == "Amplified Hex")
        .expect("Amplified Hex is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("hexes"), "Amplified Hex's own words: {words:?}");

    let spells = crate::spell_catalog::build_spell_catalog();
    let spell = spells
        .entries
        .iter()
        .find(|entry| entry.book == "ACO" && entry.key == "Blood Salvation")
        .expect("Blood Salvation is served from the book");
    let words = spell.description.as_deref().unwrap_or_default();
    assert!(words.contains("bloodrage"), "Blood Salvation's own words: {words:?}");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "advanced_class_origins" && row.key == "Twilight Sage ~ Necromantic Focus")
        .expect("Necromantic Focus is served from the book");
    assert!(feature.description.contains("necromancy spell"), "Necromantic Focus's own words: {:?}", feature.description);
}

#[test]
fn an_occult_origins_item_feat_spell_and_class_feature_are_served() {
    // The book's one item carries no armour bonus (`grep -c 'BONUS:COMBAT|AC' oo_equip_magic_items.lst`
    // is 0; its +4 to AC is a conditional SPROP line), so no Armor Class test. The item prints no
    // DESC of its own, so it is checked by name, book and price.
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "OO" && entry.name == "Scarab of the Second Throne")
        .expect("Scarab of the Second Throne is served from the book");
    assert_eq!(item.cost_gp, Some(250.0), "the scarab's price (COST:250)");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "OccultOrigins" && entry.name == "Trepanation")
        .expect("Trepanation is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("pressure in the brain"), "Trepanation's own words: {words:?}");

    let spells = crate::spell_catalog::build_spell_catalog();
    let spell = spells
        .entries
        .iter()
        .find(|entry| entry.book == "OO" && entry.key == "Mindshock")
        .expect("Mindshock is served from the book");
    let words = spell.description.as_deref().unwrap_or_default();
    assert!(words.contains("psychic energy"), "Mindshock's own words: {words:?}");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "occult_origins" && row.key == "Wild Talent ~ Gravity Blast")
        .expect("Gravity Blast is served from the book");
    assert!(feature.description.contains("gravity"), "Gravity Blast's own words: {:?}", feature.description);
}

#[test]
fn a_haunted_heroes_handbook_item_feat_spell_and_class_feature_are_served() {
    // None of the book's 13 items carries an armour bonus (`grep -c 'BONUS:COMBAT|AC'
    // hhh_equip_*.lst` is 0 for both files), so no Armor Class test. The item prints no DESC of
    // its own, so it is checked by name, book and price.
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "HHH" && entry.name == "Haunt Detector")
        .expect("Haunt Detector is served from the book");
    assert_eq!(item.cost_gp, Some(25.0), "the detector's price (COST:25)");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "HauntedHeroesHandbook" && entry.name == "Spiritual Training")
        .expect("Spiritual Training is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("possessing spirits"), "Spiritual Training's own words: {words:?}");

    let spells = crate::spell_catalog::build_spell_catalog();
    let spell = spells
        .entries
        .iter()
        .find(|entry| entry.book == "HHH" && entry.key == "Skin Tag")
        .expect("Skin Tag is served from the book");
    let words = spell.description.as_deref().unwrap_or_default();
    assert!(words.contains("malign spirit"), "Skin Tag's own words: {words:?}");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "haunted_heroes_handbook" && row.key == "Skeptic ~ Hauntfinding")
        .expect("Hauntfinding is served from the book");
    assert!(feature.description.contains("knowledge of haunts"), "Hauntfinding's own words: {:?}", feature.description);
}

#[test]
fn a_heroes_of_golarion_item_feat_and_class_feature_are_served() {
    // None of the book's 8 items carries an armour bonus (`grep -c 'BONUS:COMBAT|AC' heog_equip.lst`
    // is 0), so no Armor Class test; the book has no spells. The item is checked by name, book and price.
    let equipment = crate::equipment_catalog::build_equipment_catalog();
    let item = equipment
        .entries
        .iter()
        .find(|entry| entry.book == "HEOG" && entry.name == "Air Repeater")
        .expect("Air Repeater is served from the book");
    assert_eq!(item.cost_gp, Some(600.0), "the air repeater's price (COST:600)");

    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "Heog" && entry.name == "Beast Speaker")
        .expect("Beast Speaker is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("beast speakers"), "Beast Speaker's own words: {words:?}");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "heroes_of_golarion" && row.key == "Discovery ~ Explosive Calligraphy")
        .expect("Explosive Calligraphy is served from the book");
    assert!(feature.description.contains("volatile pigments"), "Explosive Calligraphy's own words: {:?}", feature.description);
}

#[test]
fn a_blood_of_the_beast_feat_spell_and_class_feature_are_served() {
    // The book has no items (its one equipment modifier is not a census kind), so no item and no
    // Armor Class test.
    let feats = crate::feat_catalog::build_feat_catalog();
    let feat = feats
        .entries
        .iter()
        .find(|entry| entry.source == "BloodOfTheBeast" && entry.name == "Rat Stack")
        .expect("Rat Stack is served from the book");
    let words = feat.description.as_deref().unwrap_or_default();
    assert!(words.contains("tight spaces"), "Rat Stack's own words: {words:?}");

    let spells = crate::spell_catalog::build_spell_catalog();
    let spell = spells
        .entries
        .iter()
        .find(|entry| entry.book == "BOTB" && entry.key == "Depilate")
        .expect("Depilate is served from the book");
    let words = spell.description.as_deref().unwrap_or_default();
    assert!(words.contains("hair or fur"), "Depilate's own words: {words:?}");

    let feature = crate::class_feature_descriptions::list_class_feature_descriptions()
        .into_iter()
        .find(|row| row.book == "blood_of_the_beast" && row.key == "Expanded Versatility ~ Act")
        .expect("Expanded Versatility (Act) is served from the book");
    assert!(
        feature.description.contains("versatile performance"),
        "Expanded Versatility (Act)'s own words: {:?}",
        feature.description
    );
}

#[test]
fn the_animal_archive_companions_and_familiars_are_served_as_companions() {
    // The book's 13 race rows are companion and familiar chassis, served by the companion
    // catalog, never the race picker. The five `Familiar (...)` rows copy a base creature
    // whole and add a subtype, so the base creature is the record served.
    let catalog = crate::companion_catalog::build_companion_catalog();
    let mut names: Vec<&str> = catalog
        .entries
        .iter()
        .filter(|entry| entry.book == "ANAR")
        .map(|entry| entry.name.as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "Armadillo", "Companion (Llama)", "Companion (Moose)", "Companion (Panda)",
            "Companion (Walrus)", "Llama", "Moose", "Panda", "Platypus", "Rabbit", "Skunk",
            "Squirrel", "Walrus",
        ]
    );

    let llama = catalog
        .entries
        .iter()
        .find(|entry| entry.key == "animal_archive:companion:llama")
        .expect("the Llama is served");
    assert_eq!(llama.size.as_deref(), Some("M"), "Llama SIZE:M");
    let spit = llama
        .abilities
        .iter()
        .find(|ability| ability.name == "Spit")
        .expect("the Llama's Spit is served under it");
    let words = spit.description.as_deref().unwrap_or_default();
    assert!(words.contains("Fortitude"), "Spit's own words: {words:?}");

    let races = crate::race_catalog::build_race_catalog();
    assert!(
        !races.entries.iter().any(|race| race.race_id == "Llama"),
        "a Llama is not offered as a player race"
    );
}

fn assert_worn_armour_reaches_the_armor_class(fixture: &str, book: &str, name: &str, bonus: i16) {
    let pcg = repo_root().join("crates/codex-ingest/tests/fixtures").join(fixture);
    let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let scratch = std::env::temp_dir().join(format!("codex-added-book-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let out = scratch.join("out.json");
    let wire = codex_ingest::pcg_import::run(&pcg, &out, &repo_root()).expect("the converter reads the file");

    let custom: Vec<&str> = wire.custom.equipment.iter().map(|record| record.name.as_str()).collect();
    assert!(custom.is_empty(), "no line becomes a Create item: {custom:?}");
    let key = codex::rules_core::equipment_resolver::equipment_catalog_rows()
        .iter()
        .find(|row| row.book == book && row.name == name)
        .unwrap_or_else(|| panic!("{name}: no catalog row of the book"))
        .key;
    let worn = wire
        .character_input
        .chosen
        .equipment_selections
        .iter()
        .any(|selection| selection.item_id == key && selection.active_state == "EquippedActive");
    assert!(worn, "{name} ({key}) is worn");

    let root = scratch.join("characters").join("added-book");
    let response = import_pcg_json(&std::fs::read_to_string(&out).unwrap(), &root, "added-book", "2026-12-13T00:00:00Z", "0.0.0-test").expect("the import runs");
    assert!(matches!(response.outcome, CreateCharacterResponse::Saved { .. }), "{:?}", response.outcome);

    let loaded = load_saved_character_at_root(&root).unwrap();
    let armor = loaded.explanations.iter().find(|row| row.id == "defense.armor_class.armor").map(|row| row.value);
    assert_eq!(armor, Some(bonus), "the AC's armour part is {name}'s bonus");
    let _ = std::fs::remove_dir_all(&scratch);
}
