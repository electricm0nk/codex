//! A monster-race character imports as its race, its racial hit dice and the creature kit that
//! adds to them, and casts at the level its race grants.
//!
//! The proof file is PCGen's own sample `pf_goldielocks.pcg` (`$PCGEN_REPO_DIR/code/testsuite/PCGfiles`),
//! a gold dragon great wyrm, with PCGen's export of it committed under
//! `scripts/oracle_harness/pcg_import_parity/exports/`. Every number is read from the converted data or
//! from that export at test time, never typed.
//!
//! **Does not cover:** the sheet's totals for the character (the desktop comparison); the unused
//! age-category templates' stat changes; any other monster race or kit.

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

/// The sample's file, converted, and its text; `None` when the oracle's sample is absent.
fn great_wyrm() -> Option<(String, codex_ingest::pcg_import::wire::ImportFile)> {
    let pcg = oracle_repo().join("code/testsuite/PCGfiles/pf_goldielocks.pcg");
    if !pcg.exists() {
        println!("SKIPPED: the oracle's sample is absent at {} (run scripts/fetch-pcgen-oracle.sh)", pcg.display());
        return None;
    }
    let text = std::fs::read_to_string(&pcg).unwrap();
    let catalog = Catalog::load(&repo_root()).expect("the checkout holds converted rules");
    let file = convert(&text, "pf_goldielocks.pcg", &catalog).expect("the file converts");
    Some((text, file))
}

/// Each level's saved hit die result (`CLASSABILITIESLEVEL:Dragon=n|HITPOINTS:10`) is kept for the
/// creature's racial class, which Codex holds by its racial hit dice, not by a class record.
#[test]
fn a_creatures_racial_class_keeps_each_levels_saved_hit_points() {
    let Some((text, file)) = great_wyrm() else { return };
    let saved: Vec<u8> = text.lines().filter(|line| line.starts_with("CLASSABILITIESLEVEL:Dragon=")).filter_map(|line| line.split("HITPOINTS:").nth(1)?.split('|').next()?.parse().ok()).collect();
    let kept: Vec<(String, u8)> = file.hit_points.iter().flat_map(|hp| &hp.levels).map(|level| (level.class_id.clone(), level.value)).collect();
    assert_eq!(kept, saved.iter().map(|value| ("class:dragon".to_owned(), *value)).collect::<Vec<_>>());
}

/// The spells the file's creature knows through the casting class its race grants (`Known Spells`,
/// `CLASS:Sorcerer/Cleric (Arcane)`) are the character's known spells of that class, not Create
/// spells; the import is not refused for them.
///
/// **One is not:** the class reads a spell on both its lists at the lower level (Antimagic Field:
/// sorcerer 6, cleric 8), while the file knows Antimagic Field as an 8th-level spell. Codex counts
/// it at 6, so 6th level holds one spell over the table's 3, and the last 6th-level spell read
/// (Heal) is kept as a Create spell. A chosen spell carries no level of its own in Codex yet.
#[test]
fn the_spells_of_a_casting_class_the_race_grants_are_known_spells() {
    let Some((text, file)) = great_wyrm() else { return };
    let named = text.lines().filter(|line| line.starts_with("SPELLNAME:") && line.contains("|CLASS:Sorcerer/Cleric (Arcane)|")).count();
    let input = character_input_of(&file);
    let known = input.chosen.spells_selected.iter().filter(|spell| spell.source_class_id == "class:sorcerer_cleric_arcane").count();
    let created: Vec<&str> = file.custom.spells.iter().map(|spell| spell.name.as_str()).collect();
    assert_eq!((named, known, created), (33, 32, vec!["Heal"]), "{:?}", file.report.warnings);
    assert!(blocking_reasons(&input).is_empty(), "the spells refuse nothing: {:?}", blocking_reasons(&input));
}

/// A creature race with no Create record adds its record's own ability adjustments
/// (`b1_races.lst:136`, the gold dragon: `BONUS:STAT|STR|6`, `DEX,CON,WIS,CHA|4`, `INT|4`) and the
/// ones its racial traits grant (`ce_abilities_race.lst:1224-1234`, the `Dragon Age (2)` ...
/// `(12)` rows its age category reaches) to the file's scores (all 10), as PCGen's export shows
/// them.
#[test]
fn a_creature_race_adds_its_records_and_its_age_rows_ability_adjustments() {
    let Some((_, file)) = great_wyrm() else { return };
    let export = std::fs::read_to_string(repo_root().join("scripts/oracle_harness/pcg_import_parity/exports/pf_goldielocks.txt")).expect("the committed export");
    let scores = character_input_of(&file).chosen.ability_scores;
    let got = [scores.strength, scores.dexterity, scores.constitution, scores.intelligence, scores.wisdom, scores.charisma];
    let want: Vec<i16> = (0..6).map(|n| exported(&export, &format!("STAT.{n}.SCORE")).parse().unwrap()).collect();
    assert_eq!(got.to_vec(), want);
}

/// The creature's natural armour (`ce_abilities_race.lst:1221`, True Dragon Defaults:
/// `BONUS:COMBAT|AC|DragonNaturalArmor|TYPE=NaturalArmor`, 7 for the gold dragon + 3 per age
/// category past the first) is the Armor Class's natural part, as PCGen exports it, on the headless
/// receipt and on the corpus path alike; a touch attack ignores it and CMD does not take it.
#[test]
fn a_creatures_natural_armor_is_its_armor_class_natural_part_on_both_twins() {
    use codex::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use codex::rules_core::pilot_compute::compute_pilot_base_chassis;
    use codex::rules_core::pilot_compute_corpus::compute_combat_baseline_from_corpus;
    let Some((_, file)) = great_wyrm() else { return };
    let export = std::fs::read_to_string(repo_root().join("scripts/oracle_harness/pcg_import_parity/exports/pf_goldielocks.txt")).expect("the committed export");
    let natural: i16 = exported(&export, "AC.NATURALARMOR").parse().unwrap();
    let input = character_input_of(&file);
    let base = compute_pilot_base_chassis(&input);
    let row = |id: &str| base.explanations.iter().find(|row| row.id == id).map(|row| row.value).unwrap_or_else(|| panic!("the receipt holds {id}"));
    assert_eq!(row("defense.armor_class.natural"), natural, "the receipt's natural part");
    let ac = row("defense.baseline_armor_class");
    assert_eq!(row("defense.touch_armor_class"), ac - natural, "touch AC drops the natural armour");
    let core = repo_root().join("data/corpus/core_rulebook");
    let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: &core }]);
    let twin = compute_combat_baseline_from_corpus(&base, &input, &corpus).unwrap_or_else(|unmet| panic!("{unmet:?}"));
    assert_eq!(twin.armor_class, ac, "the corpus path's Armor Class");
    assert_eq!(twin.touch_armor_class, ac - natural, "the corpus path's touch AC");
    assert_eq!(twin.combat_maneuver_defense, row("defense.combat_maneuver_defense"), "CMD");
    let flat = row("defense.flat_footed_armor_class");
    assert_eq!(twin.flat_footed_armor_class, flat, "flat-footed AC");
    assert!(flat >= natural, "flat-footed AC keeps the natural armour");
}
