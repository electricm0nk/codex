//! Stock PCGen lines land as what they are, not as custom feats: a template the package holds or
//! PCGen's own bookkeeping, a trait keyed `Trait ~ <name>` with its skill pick, the favored class,
//! PCGen's "none chosen" lines and internal lines, the region of origin, and a charged item.
//! Every case is inline `.pcg` text: the committed characters hold none of these line kinds.
//!
//! **Does not cover:** a template the package holds only under a neutral label (the lookup is by
//! the record's label, so such a template still becomes a custom feat); a template whose effects
//! the engine does not otherwise hold (the line makes no record either way, so nothing of it is
//! applied from the line); a trait whose skill pick names a skill the trait does not offer; a
//! region line read after the file's own `REGION` line names another region (the `REGION` line
//! wins); an eqmod that carries charges under another name than `Charged Item`. A trait the engine
//! holds only as a converted record (World Traveler) is held with its pick, but its skill bonus does
//! not reach the skill totals: the engine's skill fold reads `trait_effects`' tables only.

use std::path::{Path, PathBuf};

use codex::rules_core::ability_budget::FAVORED_CLASS_CHOICE_ID;
use codex::rules_core::skill_allocation::sheet_skill_trait_modifiers;
use codex_ingest::pcg_import::catalog::Catalog;
use codex_ingest::pcg_import::map::{character_input_of, convert};
use codex_ingest::pcg_import::wire::{ImportFile, Outcome};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const HEAD: &str = "PCGVERSION:2.0\nGAMEMODE:Pathfinder_RPG\nCHARACTERNAME:Stock Tester\nSTAT:STR|SCORE:14\nSTAT:DEX|SCORE:12\n\
STAT:CON|SCORE:14\nSTAT:INT|SCORE:10\nSTAT:WIS|SCORE:10\nSTAT:CHA|SCORE:10\nRACE:Human\nCLASS:Paladin|LEVEL:1\n";

fn import(body: &str) -> ImportFile {
    let catalog = Catalog::load(&repo_root()).expect("the checkout holds converted rules");
    convert(&format!("{HEAD}{body}"), "stock.pcg", &catalog).expect("converts")
}

fn custom_feats(file: &ImportFile) -> Vec<&str> {
    file.custom.feats.iter().map(|feat| feat.name.as_str()).collect()
}

/// The Notes block's "Lines kept as custom feats" section, one entry per line.
fn kept_as_custom_feats(file: &ImportFile) -> Vec<String> {
    let Some((_, section)) = file.bio.notes.split_once("### Lines kept as custom feats\n") else { return Vec::new() };
    section.lines().take_while(|line| !line.starts_with("###")).filter_map(|line| line.strip_prefix("- ")).map(str::to_owned).collect()
}

#[test]
fn a_template_line_with_a_package_record_or_a_bookkeeping_name_makes_no_record() {
    let file = import(
        "TEMPLATESAPPLIED:[NAME:Creature with Class Levels]\nTEMPLATESAPPLIED:[NAME:Race Bonus Language ~ All]\n\
TEMPLATESAPPLIED:[NAME:Race Bonus Language ~ Dwarven]\nTEMPLATESAPPLIED:[NAME:Gear Gnome]\nTEMPLATESAPPLIED:[NAME:Human Ethnicity]\n\
TEMPLATE:Half-Shade\n",
    );
    assert_eq!(custom_feats(&file), ["Half-Shade"], "only the invented template is a custom record");
    assert_eq!(kept_as_custom_feats(&file), ["Half-Shade (TEMPLATE): kept as a custom feat"], "{}", file.bio.notes);
    let derived = file.report.lines.iter().filter(|line| line.key == "TEMPLATESAPPLIED" && line.outcome == Outcome::Derived).count();
    assert_eq!(derived, 5, "each stock template line is reported once, as derived: {:?}", file.report.lines);
}

#[test]
fn a_trait_keyed_trait_tilde_name_is_the_selected_trait_with_its_skill_pick() {
    let file = import(
        "ABILITY:Traits|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Trait ~ World Traveler|APPLIEDTO:Diplomacy|TYPE:Trait.RaceTrait.HumanTrait\n\
ABILITY:Traits|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Trait ~ Devotee of the Green|APPLIEDTO:Knowledge (Nature)|TYPE:Trait.BasicTrait.FaithTrait\n\
ABILITY:Traits|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Trait ~ Charming|TYPE:Trait.BasicTrait.SocialTrait\n\
SKILL:Diplomacy|OUTPUTORDER:1|CLASSBOUGHT:[CLASS:Paladin|RANKS:1.0|COST:1|CLASSSKILL:Y]\n\
SKILL:Knowledge (Geography)|OUTPUTORDER:2|CLASSBOUGHT:[CLASS:Paladin|RANKS:1.0|COST:2|CLASSSKILL:N]\n\
SKILL:Knowledge (Nature)|OUTPUTORDER:3|CLASSBOUGHT:[CLASS:Paladin|RANKS:1.0|COST:2|CLASSSKILL:N]\n",
    );
    assert!(custom_feats(&file).is_empty(), "no trait is a custom record: {:?}", custom_feats(&file));
    let chosen = &file.character_input.chosen;
    assert_eq!(chosen.selected_traits, ["trait:trait_world_traveler", "trait:trait_devotee_of_the_green", "trait:trait_charming"]);
    let picks: Vec<(&str, &str)> = chosen.selected_choices.iter().map(|c| (c.choice_set_id.as_str(), c.selection_id.as_str())).collect();
    assert!(picks.contains(&("advanced_players_guide:trait:trait_world_traveler", "skill:diplomacy")), "{picks:?}");
    assert!(picks.contains(&("advanced_players_guide:trait:trait_devotee_of_the_green", "skill:knowledge_nature")), "{picks:?}");
    // The engine's trait column (a skill with ranks): each skill a table trait names carries its +1.
    // World Traveler is held only as a converted record, which the engine's skill fold does not read,
    // so its Diplomacy +1 is not asserted here (see the module doc).
    let modifiers = sheet_skill_trait_modifiers(&character_input_of(&file));
    for skill in ["skill:knowledge_geography", "skill:knowledge_nature"] {
        assert_eq!(modifiers.get(skill).copied(), Some(1), "{skill}: {modifiers:?}");
    }
}

#[test]
fn a_favored_class_line_saves_the_choice_and_placeholders_make_no_record() {
    let file = import(
        "ABILITY:Favored Class|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Paladin|TYPE:FavoredClass\n\
ABILITY:Human Ethnicity|TYPE:NORMAL|CATEGORY:Background|KEY:Human Ethnicity ~ None|TYPE:HumanEthnicity\n\
ABILITY:Human Racial Subtype|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Racial Subtype ~ None|TYPE:Universal Subtype\n\
ABILITY:Region of Origin|TYPE:NORMAL|CATEGORY:Background|KEY:Region ~ None|TYPE:Region\n\
ABILITY:Paladin Bonus Feat Selection|TYPE:NORMAL|CATEGORY:Internal|KEY:Add Paladin Feat|APPLIEDTO:,|TYPE:Paladin Bonus Feat Selection\n\
ABILITY:Gnome Racial Knowledge|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Gnome Knowledge Selection|APPLIEDTO:Knowledge (Engineering)|TYPE:\n",
    );
    let favored: Vec<&str> =
        file.character_input.chosen.selected_choices.iter().filter(|c| c.choice_set_id == FAVORED_CLASS_CHOICE_ID).map(|c| c.selection_id.as_str()).collect();
    assert_eq!(favored, ["class:paladin"]);
    assert_eq!(custom_feats(&file), ["Gnome Knowledge Selection"], "a choice no data holds stays a custom record");

    let region = import(
        "REGION:None\nABILITY:Region of Origin|TYPE:NORMAL|CATEGORY:Background|KEY:Far Steppes|TYPE:Region|DESC:A cold plain\n",
    );
    assert!(custom_feats(&region).is_empty(), "{:?}", custom_feats(&region));
    assert!(region.bio.biography.lines().any(|line| line == "Region: Far Steppes"), "{}", region.bio.biography);
    assert!(!region.bio.biography.contains("Region: None"), "PCGen's word for no region is no line: {}", region.bio.biography);
}

#[test]
fn a_charged_item_eqmod_is_a_property_line() {
    let file = import(
        "EQUIPNAME:Disguise Kit|OUTPUTORDER:1|COST:50.0|WT:8.0|QUANTITY:1.0|NOTE:|CUSTOMIZATION:[BASEITEM:Disguise Kit|DATA:NAME=Disguise Kit$EQMOD=Special Ability ~ Charged Item / 10 Maximum&pipe;CHARGES&lbracket;10&rbracket;]\n",
    );
    let row = file.character_input.chosen.equipment_selections.first().expect("the kit is held");
    assert!(row.eqmods.is_empty(), "no Buy Custom part to apply (the app would list it as not applied): {:?}", row.eqmods);
    let properties: Vec<&String> = file.equipment_sets.copies.values().flat_map(|facts| &facts.properties).collect();
    assert_eq!(properties, ["Charges: 10"], "{:?}", file.equipment_sets.copies);
    assert!(!file.bio.notes.contains("Charged Item"), "{}", file.bio.notes);
}
