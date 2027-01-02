//! The gnome's knowledge choice (`Gnome Knowledge Selection`) is the Academician racial trait with the
//! skill the player chose, not a custom feat. Inline `.pcg` text: no committed character holds the line.
//!
//! **Does not cover:** the skill total itself (the desktop's `a_racial_traits_chosen_skill_gets_its_bonus`); the trait's own line (`Gnome ~ Academician`), which
//! stays a custom feat as every alternate racial trait line does; a file whose `RACE` line comes after it.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use codex::rules_core::pilot_compute::compute_pilot_base_chassis;
use codex::rules_core::pilot_compute::feat_skill_bonus_sheet_rules::feat_skill_bonuses_with_picks;
use codex::rules_core::sheet_rule_package;
use codex_ingest::pcg_import::catalog::Catalog;
use codex_ingest::pcg_import::map::{blocking_reasons, character_input_of, convert};
use codex_ingest::pcg_import::wire::ImportFile;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn import(race: &str, chosen: &str) -> ImportFile {
    import_with(race, chosen, "")
}

fn import_with(race: &str, chosen: &str, after: &str) -> ImportFile {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    let catalog = CATALOG.get_or_init(|| Catalog::load(&repo_root()).expect("the checkout holds converted rules"));
    let line = if chosen.is_empty() {
        String::new()
    } else {
        format!("ABILITY:Gnome Racial Knowledge|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Gnome Knowledge Selection|APPLIEDTO:{chosen}|TYPE:\n")
    };
    let text = format!(
        "PCGVERSION:2.0\nGAMEMODE:Pathfinder_RPG\nCHARACTERNAME:Stock Gnome\nSTAT:STR|SCORE:14\nSTAT:DEX|SCORE:12\nSTAT:CON|SCORE:14\n\
STAT:INT|SCORE:10\nSTAT:WIS|SCORE:10\nSTAT:CHA|SCORE:10\nRACE:{race}\nCLASS:Fighter|LEVEL:1\n{line}{after}"
    );
    convert(&text, "stock-gnome.pcg", catalog).expect("converts")
}

fn holds_custom_line(file: &ImportFile) -> bool {
    file.custom.feats.iter().any(|feat| feat.name == "Gnome Knowledge Selection") || file.bio.notes.contains("Gnome Knowledge Selection")
}

fn choices(file: &ImportFile) -> Vec<(&str, &str)> {
    file.character_input.chosen.selected_choices.iter().map(|c| (c.choice_set_id.as_str(), c.selection_id.as_str())).collect()
}

#[test]
fn a_gnomes_knowledge_choice_is_the_academician_trait_with_its_skill() {
    let file = import("Gnome", "Knowledge (Engineering)");
    assert!(!holds_custom_line(&file), "{:?}\n{}", file.custom.feats, file.bio.notes);
    let held = choices(&file);
    assert!(held.contains(&("choice:race_alternate_trait", "race_trait:Gnome ~ Academician")), "{held:?}");

    // The pick is saved under the offer of the record the engine holds for the trait.
    let package = sheet_rule_package::package().as_ref().expect("the converted package loads");
    let rule = package.find("race_trait", "gnome_academician").and_then(|id| package.rule(id)).expect("the trait's record");
    let offer = rule.offers.as_ref().expect("the trait asks for a skill").id.as_str();
    assert!(held.contains(&(offer, "skill:knowledge_engineering")), "{held:?}");

    // The engine holds the trait, and computes the character as it does the same gnome without the line.
    let input = character_input_of(&file);
    let computed = compute_pilot_base_chassis(&input).with_sheet_rules(&input, package, &["Gnome ~ Academician".to_owned()]);
    assert!(computed.sheet_lines.iter().any(|line| line.id == rule.id), "the sheet has the trait's line");
    // The trait's +2 goes to the skill the import saved, and to no other.
    let bonuses = feat_skill_bonuses_with_picks(package, &computed.sheet_lines, &[], &input.chosen.selected_choices);
    let racial = bonuses.racial_and_class.expect("the racial fold");
    let academician: Vec<_> = racial.contributions.iter().filter(|line| line.label == "Academician").map(|line| (line.skill.as_str(), line.value)).collect();
    assert_eq!(academician, [("knowledge_engineering", 2)]);
    assert_eq!(racial.skills.get("knowledge_engineering"), Some(&2));
    assert_eq!(racial.skills.get("knowledge_history"), None);
    assert_eq!(blocking_reasons(&input), blocking_reasons(&character_input_of(&import("Gnome", ""))));
}

#[test]
fn the_line_stays_a_custom_feat_when_the_trait_does_not_fit_it() {
    assert!(holds_custom_line(&import("Human", "Knowledge (Engineering)")), "another race has no Academician trait");
    assert!(holds_custom_line(&import("Gnome", "Climb")), "the trait names a Knowledge skill only");
    let explorer = "ABILITY:Gnome Racial Trait|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Gnome ~ Explorer|TYPE:RacialTraits\n";
    assert!(holds_custom_line(&import_with("Gnome", "Knowledge (Engineering)", explorer)), "the choice is Explorer's, not Academician's");
    assert!(choices(&import("Gnome", "Climb")).iter().all(|(set, _)| *set != "choice:race_alternate_trait"));
}
