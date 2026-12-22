//! Starfinder import (SD-42 `decisions.md §8`, `§21` Q-A): a file of PCGen's `Starfinder` game mode
//! reads the Starfinder package's records, is saved as a Starfinder character (`gameSystem`), and the
//! Starfinder engine computes it; a companion file (the drone) imports onto its master, and read
//! alone is refused by name.
//!
//! **Does not cover:** whether each imported total equals PCGen's (E1.7's parity harness); Starfinder
//! spells (none of the 3 Starfinder samples casts; a spell line becomes a custom spell), a pick whose
//! option record two choosers offer (the first chooser takes it: a mechanic's second AI), a human's
//! `+2 Racial Stat Bonus` pick (no sample is human); the app's own write of `gameSystem` (E4.1); any
//! Starfinder `.pcg` outside the 3 samples of the pinned oracle.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use codex::rules_core::pilot_compute::sf_companion::follower_choice_key;
use codex::saved_character::equipment_sets::{CopyKey, Location, location_of};
use codex_ingest::pcg_import::catalog::Catalog;
use codex_ingest::pcg_import::map::{
    SF_SOURCE_PACKAGE_ID, character_input_of, companion_master_file, convert, convert_onto_master, starfinder_build, starfinder_verdict,
};
use codex_ingest::pcg_import::parse::parse;
use codex_ingest::pcg_import::wire::ImportFile;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| Catalog::load(&repo_root()).expect("the checkout holds converted rules"))
}

fn sample(name: &str) -> Option<String> {
    let dir = match std::env::var("PCGEN_REPO_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var("HOME").expect("HOME")).join("workspace/repos/pcgen"),
    };
    let path = dir.join("code/testsuite/PCGfiles").join(format!("{name}.pcg"));
    match std::fs::read(&path) {
        Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
        Err(_) => {
            println!("SKIPPED: the oracle's {name}.pcg is absent at {} (decisions.md §22)", path.display());
            None
        }
    }
}

fn verdict(file: &ImportFile) -> Result<(), String> {
    let package = catalog().for_game_mode("Starfinder").expect("the Starfinder catalog").starfinder_package().expect("its package");
    starfinder_verdict(package, &character_input_of(file))
}

#[test]
fn sf_soldier_imports_as_starfinder() {
    let Some(text) = sample("sf_soldier") else { return };
    let file = convert(&text, "sf_soldier.pcg", catalog()).expect("converts");
    assert_eq!(file.game_system, "starfinder-1e");
    assert_eq!(file.character_input.source_package_id, SF_SOURCE_PACKAGE_ID);
    let chosen = &file.character_input.chosen;
    assert_eq!(chosen.race_id, "core:race:android");
    assert_eq!((chosen.class_levels[0].class_id.as_str(), chosen.class_levels[0].level), ("core:class:soldier", 10));
    assert!(chosen.selected_feats.iter().any(|id| id == "core:ability:ace_pilot"), "the theme: {:?}", chosen.selected_feats);
    assert!(chosen.selected_feats.iter().any(|id| id == "core:feat:barricade"), "{:?}", chosen.selected_feats);
    assert!(chosen.selected_choices.iter().any(|c| c.choice_set_id == "core:class:soldier" && c.selection_id == "DEX"), "the key ability");
    // One allocation per SKILL line whose CLASSBOUGHT buys ranks; the `Display ~` lines buy none.
    let ranked = parse(&text).iter().filter(|line| line.key() == "SKILL" && line.get("CLASSBOUGHT").is_some()).count();
    assert_eq!(chosen.skill_allocations.len(), ranked, "{:?}", chosen.skill_allocations);
    assert!(chosen.skill_allocations.iter().any(|s| s.skill_id == "acrobatics" && s.ranks == 10));
    assert!(file.report.unmapped_classes.is_empty() && file.report.unmapped_race.is_none());
    assert!(!file.report.warnings.iter().any(|w| w.contains("game mode")), "{:?}", file.report.warnings);
    assert!(!file.bio.notes.contains("Classes with no Codex record"), "{}", file.bio.notes);
    verdict(&file).expect("the Starfinder engine computes the soldier");

    // The file's 1000 credits left are the engine's credits remaining, not Table 11-5's wealth less the gear.
    let package = catalog().for_game_mode("Starfinder").unwrap().starfinder_package().unwrap();
    let (build, loadout) = starfinder_build(package, &character_input_of(&file));
    let carried = codex::rules_core::pilot_compute::sf_loadout::compute(package, &build, &loadout).expect("the loadout computes");
    assert_eq!(carried.credits_remaining.total, 1000);
}

#[test]
fn sf_mechanic_imports_with_its_gear() {
    let Some(text) = sample("sf_mechanic") else { return };
    let file = convert(&text, "sf_mechanic.pcg", catalog()).expect("converts");
    assert_eq!(file.game_system, "starfinder-1e");
    verdict(&file).expect("the Starfinder engine computes the mechanic");

    let lines = parse(&text);
    let equip: Vec<_> = lines.iter().filter(|line| line.key() == "EQUIPNAME").collect();
    let pieces: u64 = equip.iter().map(|line| line.get("QUANTITY").and_then(|q| q.trim().parse::<f64>().ok()).map_or(1, |q| q.round() as u64)).sum();
    let rows = &file.character_input.chosen.equipment_selections;
    assert_eq!(rows.len() + file.custom.equipment.len(), equip.len(), "every line is a held row or a Create item");
    assert!(rows.iter().all(|row| row.item_id.contains(":equipment:")), "Starfinder records: {rows:?}");
    // The configurable Computer states no price the engine can carry: a Create item at its place.
    let computer = file.custom.equipment.iter().find(|record| record.name.starts_with("Computer (")).expect("the computer is a Create item");
    let computer_key = CopyKey { item_id: format!("custom:{}", computer.id), bonus: 0, ordinal: 0 };
    assert_eq!(location_of(file.equipment_sets.active_set(), &computer_key), Location::Equipped);
    let stacked: u64 = file.equipment_sets.copies.values().map(|facts| u64::from(facts.quantity.expect("a stack states its pieces"))).sum();
    assert_eq!(stacked, pieces, "pieces conserved (the Credit line holds 100,050)");

    // Worn is Equipped, armour included; Carried stays Carried.
    let state = |id: &str| rows.iter().find(|row| row.item_id == id).map(|row| row.active_state.as_str());
    assert_eq!(state("core:equipment:codex_named_unit_equipment_core_scr_equip_lst_416"), Some("EquippedActive"));
    assert_eq!(state("armory:equipment:travel_treads_mk_2"), Some("SelectedInactive"));
    assert!(file.equipment_sets.active_set().locations.iter().all(|entry| entry.location == Location::Equipped), "no Pathfinder body slot");
}

/// The mechanic's gear costs what its lines say (`COST` × `QUANTITY`, summed): an item no record
/// prices (the configured Computer, the Credit and Cred Stick lines: a Create item each) costs its
/// own price, and a stack's pieces past its one row (2 Adaptive Serums) cost theirs. The file's
/// credits left stay the engine's credits remaining.
#[test]
fn sf_mechanic_spends_what_its_gear_lines_cost() {
    let Some(text) = sample("sf_mechanic") else { return };
    let file = convert(&text, "sf_mechanic.pcg", catalog()).expect("converts");
    let lines = parse(&text);
    let number = |line: &codex_ingest::pcg_import::parse::Line, key: &str| line.get(key).and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(0.0);
    let cost: f64 = lines.iter().filter(|line| line.key() == "EQUIPNAME").map(|line| number(line, "COST") * number(line, "QUANTITY")).sum();
    let package = catalog().for_game_mode("Starfinder").unwrap().starfinder_package().unwrap();
    let (build, loadout) = starfinder_build(package, &character_input_of(&file));
    let carried = codex::rules_core::pilot_compute::sf_loadout::compute(package, &build, &loadout).expect("the loadout computes");
    assert_eq!(carried.credits_spent.total, cost.round() as i64, "{:?}", carried.credits_spent);
    assert!(carried.credits_spent.terms.iter().any(|t| t.label.starts_with("Computer (") && t.value == 321_111), "{:?}", carried.credits_spent);
    assert_eq!(carried.credits_remaining.total, 1000);
    verdict(&file).expect("the Starfinder engine computes the mechanic");
}

/// A Starfinder selection line (`PRIMARY FIGHTING STYLE ~ Blitz`; `Opening Volley Choice` keyed
/// `Choose Combat Feat`) is the pick the app's choices dialog makes -- the option record the line's key
/// names, under the rule that offers it -- so the engine holds what the pick grants: Blitz's Rapid
/// Response (+4 initiative, PCGen's 9) and Hit-and-Run's Opening Volley feat (E1.10).
#[test]
fn sf_selection_lines_are_engine_picks() {
    let Some(text) = sample("sf_soldier") else { return };
    let file = convert(&text, "sf_soldier.pcg", catalog()).expect("converts");
    let chosen = &file.character_input.chosen;
    for (slot, option) in [
        ("core:ability:soldier_class_feature_primary_fighting_style", "core:ability:primary_fighting_style_blitz"),
        ("core:ability:soldier_class_feature_secondary_fighting_style", "core:ability:secondary_fighting_style_hit_and_run"),
        ("core:ability:hit_and_run_fighting_style_opening_volley", "core:pool_option:opening_volley_choice_choose_combat_feat"),
        ("core:ability:soldier_class_feature_gear_boost", "core:ability:gear_boost_brutal_blast"),
    ] {
        assert!(chosen.selected_choices.iter().any(|c| c.choice_set_id == slot && c.selection_id == option), "{slot} -> {option}: {:?}", chosen.selected_choices);
    }
    assert!(!file.custom.feats.iter().any(|feat| feat.name.contains("FIGHTING STYLE")), "a pick is no custom feat: {:?}", file.custom.feats);
    verdict(&file).expect("the Starfinder engine computes the soldier with its picks");
    let package = catalog().for_game_mode("Starfinder").unwrap().starfinder_package().unwrap();
    let (build, _) = starfinder_build(package, &character_input_of(&file));
    let held = codex::rules_core::pilot_compute::sf_defense::held(package, &build).expect("held");
    let defense = codex::rules_core::pilot_compute::sf_defense::compute_with(package, &build, &held).expect("defense");
    assert_eq!(defense.initiative.total, 9, "Dex 5 + Rapid Response 4: {:?}", defense.initiative.terms);
    assert!(held.held.rules.contains_key("core:feat:opening_volley"), "Hit-and-Run grants Opening Volley");
}

/// Read alone, with no master to take it, a drone file is no character: it is refused by name.
#[test]
fn a_drone_file_read_alone_is_refused_by_name() {
    let Some(text) = sample("sf_mechanic_drone") else { return };
    let err = convert(&text, "sf_mechanic_drone.pcg", catalog()).expect_err("a drone file is a companion");
    assert!(err.starts_with("sf_mechanic_drone.pcg is a Drone file, a companion of "), "{err}");
    assert!(err.contains("import the master (sf_mechanic.pcg)"), "{err}");
    assert_eq!(companion_master_file(&text).as_deref(), Some("sf_mechanic.pcg"));
}

/// A drone file imports onto its mechanic: the mechanic's own import, with each of the drone's
/// picks saved under the drone chooser the master's drone block reads.
#[test]
fn a_drone_file_imports_onto_its_mechanic() {
    let (Some(master), Some(text)) = (sample("sf_mechanic"), sample("sf_mechanic_drone")) else { return };
    let file = convert_onto_master(&master, "sf_mechanic.pcg", &text, "sf_mechanic_drone.pcg", catalog()).expect("imports onto the mechanic");
    assert_eq!(file.character_input.chosen.class_levels[0].class_id, "core:class:mechanic");
    let chosen: Vec<(String, String)> = file.character_input.chosen.selected_choices.iter().map(|c| (c.choice_set_id.clone(), c.selection_id.clone())).collect();
    let pick = |slot: &str, option: &str| (slot.to_owned(), option.to_owned());
    let mut want = vec![
        pick("core:companion_mod:drone", "core:pool_option:drone_chassis_selection_stealth"),
        pick("core:companion_mod:drone#bonus1", "core:pool_option:drone_skill_unit_computers"),
        pick("core:ability:drone", "core:ability:initial_drone_proficiency_small_arms"),
    ];
    want.extend(["far_shot", "iron_will", "skill_focus", "suppressive_fire"].map(|f| pick("core:companion_mod:drone#bonus2", &format!("core:pool_option:drone_feat_{f}"))));
    want.extend(
        ["excavator", "flight_system", "invisibility_field", "manipulator_arms", "melee_weapon_arm"]
            .map(|m| pick("core:companion_mod:drone#bonus3", &format!("core:ability:drone_mod_{m}"))),
    );
    for pick in &want {
        assert!(chosen.contains(pick), "{pick:?} not saved: {chosen:?}");
    }
    assert!(!file.bio.notes.contains("Import Errors"), "{}", file.bio.notes);
    verdict(&file).expect("the Starfinder engine computes the mechanic with its drone");
}

/// A drone's own feat line (`Skill Focus`, `APPLIEDTO:Computers`) is saved as the drone's: the feat
/// as the pick of the drone feat line that offers it, its skill under the follower's key of the
/// feat's offer. The mechanic's own Skill Focus (Engineering) keeps its key and gains nothing.
#[test]
fn a_drone_files_own_feat_and_its_target_are_saved_as_the_drones() {
    let (Some(master), Some(text)) = (sample("sf_mechanic"), sample("sf_mechanic_drone")) else { return };
    let file = convert_onto_master(&master, "sf_mechanic.pcg", &text, "sf_mechanic_drone.pcg", catalog()).expect("imports onto the mechanic");
    let picks = |slot: &str| -> Vec<String> {
        file.character_input.chosen.selected_choices.iter().filter(|c| c.choice_set_id == slot).map(|c| c.selection_id.clone()).collect()
    };
    assert_eq!(picks("core:pool_option:drone_feat_skill_focus"), ["core:feat:skill_focus"]);
    assert_eq!(picks(&follower_choice_key("drone", "core:feat:skill_focus")), ["computers"]);
    assert_eq!(picks("core:feat:skill_focus"), ["engineering"], "the mechanic's own pick");
    verdict(&file).expect("the Starfinder engine computes the mechanic with its drone");
}

/// A master that holds no drone takes nothing of it: the drone is listed under "Import Errors".
#[test]
fn a_drone_file_whose_master_holds_no_drone_is_listed_under_import_errors() {
    let (Some(master), Some(text)) = (sample("sf_soldier"), sample("sf_mechanic_drone")) else { return };
    let file = convert_onto_master(&master, "sf_soldier.pcg", &text, "sf_mechanic_drone.pcg", catalog()).expect("the soldier imports");
    let errors = file.bio.notes.split("## Import Errors").nth(1).unwrap_or_else(|| panic!("no Import Errors section: {}", file.bio.notes));
    assert!(errors.contains("- Drone: the master holds no Drone"), "{errors}");
    assert!(!errors.contains(".pcg"), "a line names no file (it may carry a name): {errors}");
    assert!(!file.character_input.chosen.selected_choices.iter().any(|c| c.choice_set_id.contains("drone")), "nothing of the drone is taken");
}

/// The sidecar reads the master named by a companion file's MASTER line beside it.
#[test]
fn the_sidecar_imports_a_drone_file_onto_the_master_beside_it() {
    let dir = match std::env::var("PCGEN_REPO_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var("HOME").expect("HOME")).join("workspace/repos/pcgen"),
    }
    .join("code/testsuite/PCGfiles/sf_mechanic_drone.pcg");
    if !dir.is_file() {
        println!("SKIPPED: the oracle's sf_mechanic_drone.pcg is absent");
        return;
    }
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("drone-onto-mechanic.json");
    let file = codex_ingest::pcg_import::run(&dir, &out, &repo_root()).expect("the drone file imports");
    assert_eq!(file.character_input.chosen.class_levels[0].class_id, "core:class:mechanic");
    assert!(file.character_input.chosen.selected_choices.iter().any(|c| c.choice_set_id == "core:companion_mod:drone"));
}
