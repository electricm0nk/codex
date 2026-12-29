//! Stock PCGen lines land as what they are, not as custom feats: a template the package holds or
//! PCGen's own bookkeeping, a trait keyed `Trait ~ <name>` with its skill pick, the favored class,
//! PCGen's "none chosen" lines and internal lines, the region of origin, a charged item, a uses-per-day
//! part, a `_WEIGHTADD` eqmod, a darkwood record's material eqmod, and a chronicle entry.
//! Every case is inline `.pcg` text: the committed characters hold none of these line kinds.
//!
//! **Does not cover:** a template the package holds only under a neutral label (the lookup is by
//! the record's label, so such a template still becomes a custom feat); a template whose effects
//! the engine does not otherwise hold (the line makes no record either way, so nothing of it is
//! applied from the line); a trait whose skill pick names a skill the trait does not offer; a
//! region line read after the file's own `REGION` line names another region (the `REGION` line
//! wins); an eqmod that carries charges under another name than `Charged Item`; a trait the engine
//! holds only as a converted record (its skill bonus does not reach the skill totals: the engine's
//! skill fold reads `trait_effects`' tables only); a `_WEIGHTADD` line with no `WT` (kept as text); a
//! material line whose `WT` equals its record's by chance while the record is not made of the material.

use std::path::{Path, PathBuf};

use codex::rules_core::ability_budget::FAVORED_CLASS_CHOICE_ID;
use codex::rules_core::feat_budget::feat_budget;
use codex::rules_core::pilot_compute::{apply_human_ability_bonus, compute_pilot_base_chassis};
use codex::rules_core::sheet_rule_package;
use codex::rules_core::skill_allocation::{misc_pick_skill_ranks, sheet_skill_trait_modifiers};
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
    assert!(picks.contains(&("trait_choice:trait_world_traveler", "skill:diplomacy")), "{picks:?}");
    assert!(picks.contains(&("advanced_players_guide:trait:trait_devotee_of_the_green", "skill:knowledge_nature")), "{picks:?}");
    // The engine's trait column (a skill with ranks): each skill a table trait names carries its +1.
    let modifiers = sheet_skill_trait_modifiers(&character_input_of(&file));
    for skill in ["skill:diplomacy", "skill:knowledge_geography", "skill:knowledge_nature"] {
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

const CON_AWARD: &str = "core_rulebook:ability:1_con_score_bonus__6aa4ec4db6fe0d14";
const SKILL_RANK_AWARD: &str = "core_rulebook:ability:1_skill_rank__40f367562f28f03e";
const FEAT_AWARD: &str = "core_rulebook:ability:1_bonus_feat__a00bd7220ab2874e";

/// A `GM Awards` line is the Misc sub-tab's `gm_awards` pick, once per time PCGen took it (`APPLIEDTO:,` is
/// two), each with its value; the engine applies it. `Add Language` naming a language the `LANGUAGE` line
/// already holds adds nothing.
#[test]
fn gm_award_lines_are_misc_picks_once_per_time_taken() {
    let file = import(
        "LANGUAGE:Common|LANGUAGE:Elven\n\
ABILITY:GM Awards|TYPE:NORMAL|CATEGORY:Special Ability|KEY:+1 Bonus Feat|APPLIEDTO:|TYPE:GM_Award.SpecialQuality|DESC:GM awarded PC with +1 feat.\n\
ABILITY:GM Awards|TYPE:NORMAL|CATEGORY:Special Ability|KEY:+1 CON Score Bonus|APPLIEDTO:,|TYPE:GM_Award.SpecialQuality|DESC:GM awarded PC with +1 CON bonus.\n\
ABILITY:GM Awards|TYPE:NORMAL|CATEGORY:Special Ability|KEY:+1 Skill Rank|APPLIEDTO:Diplomacy,Bluff|TYPE:GM_Award.SpecialQuality|DESC:GM awarded PC with +1 skill rank (won't exceed max ranks).\n\
ABILITY:GM Awards|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Add Language|APPLIEDTO:Elven|TYPE:GM_Award.SpecialQuality|DESC:GM awarded PC with bonus Language.\n\
USERPOOL:GM Awards|POOLPOINTS:0.0\n\
SKILL:Bluff|OUTPUTORDER:1|CLASSBOUGHT:[CLASS:Paladin|RANKS:0.0|COST:2|CLASSSKILL:N]\n\
SKILL:Diplomacy|OUTPUTORDER:2|CLASSBOUGHT:[CLASS:Paladin|RANKS:0.0|COST:1|CLASSSKILL:Y]\n",
    );
    assert!(custom_feats(&file).is_empty(), "no GM award is a custom record: {:?}", custom_feats(&file));
    let picks: Vec<(&str, &str, Option<&str>)> = file
        .character_input
        .chosen
        .ability_selections
        .iter()
        .filter(|pick| pick.pool == "gm_awards")
        .map(|pick| (pick.subtab.as_str(), pick.record_key.as_str(), pick.target.as_deref()))
        .collect();
    let count = |key: &str| picks.iter().filter(|(subtab, record, _)| *subtab == "misc" && *record == key).count();
    assert_eq!(count(CON_AWARD), 2, "`APPLIEDTO:,` is two picks: {picks:?}");
    assert_eq!(count(FEAT_AWARD), 1, "{picks:?}");
    assert_eq!(count(SKILL_RANK_AWARD), 2, "one pick per skill: {picks:?}");
    assert!(picks.iter().all(|(_, record, _)| !record.ends_with(":add_language")), "Elven is on the LANGUAGE line already: {picks:?}");

    let input = character_input_of(&file);
    let scores = apply_human_ability_bonus(&input, &mut Vec::new());
    assert_eq!(scores.constitution, 14 + 2, "the award taken twice raises Constitution by 2");
    let skill_targets: Vec<&str> = input.chosen.ability_selections.iter().filter(|pick| pick.record_key == SKILL_RANK_AWARD).filter_map(|pick| pick.target.as_deref()).collect();
    assert_eq!(skill_targets, ["skill:diplomacy", "skill:bluff"]);
    let ranks: Vec<(String, u8)> = misc_pick_skill_ranks(&input).into_iter().collect();
    assert_eq!(ranks, [("skill:bluff".to_owned(), 1), ("skill:diplomacy".to_owned(), 1)], "a rank each, under the max-rank rule");
    assert_eq!(file.bio.languages, ["Common", "Elven"], "Elven is not added twice");
    let package = sheet_rule_package::package().as_ref().expect("the package");
    let budget = feat_budget(package, &input, &compute_pilot_base_chassis(&input), &[]);
    let without = {
        let mut plain = input.clone();
        plain.chosen.ability_selections.retain(|pick| pick.record_key != FEAT_AWARD);
        feat_budget(package, &plain, &compute_pilot_base_chassis(&plain), &[])
    };
    let granted = |b: &codex::rules_core::feat_budget::FeatBudget| b.pools().iter().map(|pool| pool.granted).sum::<i64>();
    assert_eq!(granted(&budget), granted(&without) + 1, "the award's one feat slot");
}

/// `Add Language` adds a language the `LANGUAGE` line lacks, once, as one Misc `gm_awards` pick with that language as
/// its target; a language the line already holds makes no record. The order of the two lines does not matter.
#[test]
fn a_gm_award_language_the_language_line_lacks_is_added_once() {
    let language = "LANGUAGE:Common|LANGUAGE:Elven\n";
    let award = "ABILITY:GM Awards|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Add Language|APPLIEDTO:Elven,Dwarven|TYPE:GM_Award.SpecialQuality|DESC:GM awarded PC with bonus Language.\n";
    for text in [format!("{language}{award}"), format!("{award}{language}")] {
        let file = import(&text);
        assert!(custom_feats(&file).is_empty(), "{:?}", custom_feats(&file));
        assert_eq!(file.bio.languages.len(), 3, "{:?}", file.bio.languages);
        assert!(["Common", "Elven", "Dwarven"].iter().all(|name| file.bio.languages.iter().any(|held| held == name)), "{:?}", file.bio.languages);
        let picks: Vec<(&str, &str, Option<&str>)> = file
            .character_input
            .chosen
            .ability_selections
            .iter()
            .filter(|pick| pick.pool == "gm_awards")
            .map(|pick| (pick.subtab.as_str(), pick.record_key.as_str(), pick.target.as_deref()))
            .collect();
        assert_eq!(picks, [("misc", "core_rulebook:ability:add_language", Some("Dwarven"))], "only the language the line lacks");
    }
}

/// A skill bought in two classes is one `SKILL` line with two `CLASSBOUGHT` entries written back to back, with no `|`
/// between them (`]CLASSBOUGHT:[`). The saved rank is the sum of both entries, so the skill points left match PCGen's.
#[test]
fn a_skill_bought_in_two_classes_saves_the_ranks_of_both() {
    let file = import(
        "SKILL:Diplomacy|OUTPUTORDER:1|CLASSBOUGHT:[CLASS:Paladin|RANKS:4.0|COST:1|CLASSSKILL:Y]CLASSBOUGHT:[CLASS:Fighter|RANKS:6.0|COST:1|CLASSSKILL:Y]\n\
SKILL:Ride|OUTPUTORDER:2|CLASSBOUGHT:[CLASS:Paladin|RANKS:1.0|COST:1|CLASSSKILL:Y]\n",
    );
    let ranks: Vec<(&str, u8)> =
        file.character_input.chosen.skill_allocations.iter().map(|skill| (skill.skill_id.as_str(), skill.ranks)).collect();
    assert_eq!(ranks, [("skill:diplomacy", 10), ("skill:ride", 1)], "both classes' ranks of a skill line are saved");
}

/// The Eqmods section of the Notes block, one entry per line.
fn eqmods_kept_as_text(file: &ImportFile) -> Vec<String> {
    let Some((_, section)) = file.bio.notes.split_once("### Eqmods kept as text\n") else { return Vec::new() };
    section.lines().take_while(|line| !line.starts_with("###")).filter_map(|line| line.strip_prefix("- ")).map(str::to_owned).collect()
}

/// A darkwood record already weighs what darkwood weighs (`Darkwood Buckler`, 2.5 lb): the line's
/// `Material ~ Darkwood` eqmod names the material the record is made of, and the line's `WT` states the
/// same weight, so the copy is halved once (by the record), not a second time by a modifier or a Buy Custom part.
#[test]
fn a_darkwood_shield_line_keeps_the_weight_its_line_states_halved_once() {
    use codex::rules_core::encumbrance::modifier_weight_divisor;
    use codex_ingest::pcg_import::map::equipment_corpus;
    let file = import(
        "EQUIPNAME:Darkwood Buckler|OUTPUTORDER:1|COST:203.0|WT:2.5|QUANTITY:1.0|NOTE:|CUSTOMIZATION:[BASEITEM:Darkwood Buckler|DATA:NAME=Darkwood Buckler$EQMOD=Material ~ Darkwood]\n",
    );
    let row = file.character_input.chosen.equipment_selections.first().expect("the buckler is held");
    assert_eq!(row.item_id, "Darkwood Buckler");
    assert_eq!(modifier_weight_divisor(&row.applied_modifiers, equipment_corpus()), 1.0, "the record already holds the darkwood weight: {:?}", row.applied_modifiers);
    // The app applies each eqmod as a Buy Custom part (`import_pcg_json`), whose material divides the weight again.
    assert!(row.eqmods.is_empty(), "no Buy Custom material on a record made of it: {:?}", row.eqmods);
    let weights: Vec<Option<f64>> = file.equipment_sets.copies.values().map(|facts| facts.weight_override_lbs).collect();
    assert_eq!(weights, [None], "the record's 2.5 lb is the line's: {:?}", file.equipment_sets.copies);
}

/// `Special Ability ~ Uses per Day / 2|CHARGES[2]`: Buy Custom has no part for it (the app would list it
/// as not applied), so the copy shows the uses as a property line, as it shows a charged item's charges.
#[test]
fn a_uses_per_day_eqmod_is_a_property_line() {
    let file = import(
        "EQUIPNAME:Disguise Kit|OUTPUTORDER:1|COST:50.0|WT:8.0|QUANTITY:1.0|NOTE:|CUSTOMIZATION:[BASEITEM:Disguise Kit|DATA:NAME=Disguise Kit$EQMOD=Special Ability ~ Uses per Day / 2&pipe;CHARGES&lbracket;2&rbracket;]\n",
    );
    let row = file.character_input.chosen.equipment_selections.first().expect("the kit is held");
    assert!(row.eqmods.is_empty(), "no Buy Custom part to apply: {:?}", row.eqmods);
    let properties: Vec<&String> = file.equipment_sets.copies.values().flat_map(|facts| &facts.properties).collect();
    assert_eq!(properties, ["Uses per day: 2"], "{:?}", file.equipment_sets.copies);
    assert!(!file.bio.notes.contains("Uses per Day"), "{}", file.bio.notes);
}

/// `_WEIGHTADD|n` is PCGen's own weight change, already in the line's `WT` (a 1 lb tool plus 19 is
/// `WT:20.0`): the copy weighs the line's `WT`, and the eqmod makes no text note.
#[test]
fn a_weightadd_eqmod_makes_no_text_note() {
    let file = import(
        "EQUIPNAME:Heavy Tool|OUTPUTORDER:1|COST:50|WT:20.0|QUANTITY:1.0|NOTE:|CUSTOMIZATION:[BASEITEM:Masterwork Tool|DATA:NAME=Heavy Tool$EQMOD=_WEIGHTADD&pipe;19]\n\
EQUIPNAME:Light Dart|OUTPUTORDER:2|COST:0.5|WT:0.02|QUANTITY:1.0|NOTE:|CUSTOMIZATION:[BASEITEM:Dart (Base)|DATA:NAME=Light Dart$SIZE=S$EQMOD=_WEIGHTADD&pipe;-0,23]\n",
    );
    assert_eq!(eqmods_kept_as_text(&file), Vec::<String>::new(), "{}", file.bio.notes);
    assert!(!file.report.warnings.iter().any(|warning| warning.contains("_WEIGHTADD")), "{:?}", file.report.warnings);
    let mut weights: Vec<Option<f64>> = file.equipment_sets.copies.values().map(|facts| facts.weight_override_lbs).collect();
    weights.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(weights, [Some(0.02), Some(20.0)], "each copy weighs its line's WT: {:?}", file.equipment_sets.copies);
    let properties: Vec<&String> = file.equipment_sets.copies.values().flat_map(|facts| &facts.properties).collect();
    assert!(properties.iter().all(|property| !property.contains("_WEIGHTADD")), "{properties:?}");
}

/// A shot PCGen builds on `Dart (Base)` (a custom name, `_DAMAGE|1d6+3` on both heads) is its own copy:
/// it keeps its own name and the die as written, so the Weapons tab reads the shot, not a dart.
#[test]
fn a_coin_shot_line_maps_to_its_own_record() {
    let file = import(
        "EQUIPNAME:Lead Pellet Shot|OUTPUTORDER:1|COST:0.5|WT:0.02|QUANTITY:1.0|NOTE:|CUSTOMIZATION:[BASEITEM:Dart (Base)|DATA:NAME=Lead Pellet Shot$SIZE=S$EQMOD=_WEIGHTADD&pipe;-0,23._DAMAGE&pipe;1d6+3$ALTEQMOD=_DAMAGE&pipe;1d6+3$SPROP=Lead Pellet Shot]\n",
    );
    assert!(custom_feats(&file).is_empty(), "{:?}", custom_feats(&file));
    let copies: Vec<(Option<&str>, Option<&str>)> =
        file.equipment_sets.copies.values().map(|facts| (facts.name.as_deref(), facts.damage_override.as_deref())).collect();
    assert_eq!(copies, [(Some("Lead Pellet Shot"), Some("1d6+3"))], "{:?}", file.equipment_sets.copies);
}

/// `CHRONICLEENTRY` is a campaign log entry, not a feat: an empty entry (PCGen writes `Y` and empty fields)
/// keeps nothing; an entry with text keeps it in the notes, as the file says.
#[test]
fn a_chronicleentry_line_makes_no_custom_feat() {
    let empty = import("CHRONICLEENTRY:Y|CAMPAIGN:|ADVENTURE:|PARTY:|DATE:|EXPERIENCE:0|GM:|CHRONICLE:\n");
    assert!(custom_feats(&empty).is_empty(), "{:?}", custom_feats(&empty));
    assert!(kept_as_custom_feats(&empty).is_empty(), "{}", empty.bio.notes);
    assert!(empty.report.lines.iter().any(|line| line.key == "CHRONICLEENTRY" && line.outcome == Outcome::Derived), "{:?}", empty.report.lines);

    let filled = import("CHRONICLEENTRY:Y|CAMPAIGN:River Kings|ADVENTURE:The Fort|PARTY:|DATE:|EXPERIENCE:1200|GM:Sam|CHRONICLE:We held the fort.\n");
    assert!(custom_feats(&filled).is_empty(), "{:?}", custom_feats(&filled));
    for text in ["River Kings", "The Fort", "1200", "Sam", "We held the fort."] {
        assert!(filled.bio.notes.contains(text), "{text}: {}", filled.bio.notes);
    }
}
