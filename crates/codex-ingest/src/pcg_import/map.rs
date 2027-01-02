//! From `.pcg` lines to the file `import_character` reads.
//!
//! [`MAPPING`] says what happens to each key, and `docs/architecture/pcg-import.md` prints it. A key
//! not in the table, or a name Codex does not hold, becomes a custom record with a report line: a
//! line of the file is never dropped, and every line has exactly one report line.
//!
//! **Rows the file does not hold.** The app saves a character only when the rules engine computes
//! it, and today the engine reads its combat baseline off a held Weapon Focus and each class's
//! default picks, the rows Create gives every new character. Those rows are added here, each with
//! an `Added` report line, rather than the import being refused for lacking them; a row the engine
//! computes the character without is not added, since the file does not hold it. A spell
//! the engine's class list refuses would refuse the whole character, so it becomes a custom spell.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use codex::rules_core::body_slots::{BodySlot, Enhanceable};
use codex::rules_core::ability_budget::{
    AbilityOption, FAVORED_BONUS_POOL, FAVORED_CLASS_CHOICE_ID, SubTab, ability_options, parameter_choice, parameter_pool,
};
use codex::rules_core::class_seeds::canonical_seeds_for;
use codex::rules_core::corpus_loader::{BookCorpusRoot, load_equipment_corpus};
use codex::rules_core::equipment_effects::stand_in_record;
use codex::rules_core::equipment_resolver::equipment_converted_resolve;
use codex::rules_core::game_system::{GameSystem, runtime_repo_root};
use codex::rules_core::money::gp_to_copper;
use codex::rules_core::settled_corpus::corpus_book_dirs;
use codex::rules_core::size::SizeCategory;
use codex::rules_core::source_content::SourcePackageContent;
use codex::rules_core::character_input::{
    AbilityScores, AbilitySelection, AcquisitionMode, ActiveState, CharacterClassLevel, CharacterInput, ChosenCharacterState, EquipmentSelection,
    SelectedChoice, SkillAllocation, SpellSelection,
};
use codex::rules_core::feat_effects::chooser_contract_for_feat;
use codex::rules_core::feat_identity;
use codex::rules_core::pilot_compute::{
    RACE_ALTERNATE_TRAIT_CHOICE_ID, build_pilot_headless_receipt, compute_pilot_base_chassis, creature_ability_adjustments,
    race_alternate_trait_selection_id,
};
use codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;
use codex::rules_core::pilot_compute_corpus::{compute_combat_baseline_from_corpus, compute_selected_skill_modifiers_from_corpus};
use codex::rules_core::pilot_compute::sf_abilities::{self, SfAbilityBuild};
use codex::rules_core::pilot_compute::sf_chassis::{self, SfChassisBuild};
use codex::rules_core::pilot_compute::sf_defense::{self, SfBuild};
use codex::rules_core::pilot_compute::sf_loadout::{self, SfLoadout};
use codex::rules_core::pilot_compute::{sf_attack, sf_companion, sf_skills, sf_spells};
use codex::rules_core::sheet_rule::{
    Ability, BonusTarget, Choice, Effect, Expr, Fact, OptionSet, SheetRule, SheetRulePackage, display_label, offer_selects, split_rule_id,
};
use codex::rules_core::sheet_rule_package::linked_picks;
use codex::saved_character::equipment_sets::{
    CopyFacts, CopyKey, DEFAULT_SET_NAME, EquipmentSet, EquipmentSets, Location, SetEntry, copy_keys, eqmod_option_key, project,
};

use super::catalog::{Catalog, fold, slug};
use super::parse::{Line, Tag, looks_like_a_character, parse};
use super::wire::*;

/// What the importer does with a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyRule {
    /// A character field; the text says which.
    Field(&'static str),
    /// A custom record: a thing about the character Codex has no field for.
    Record(&'static str),
    /// Codex derives it; the file's value is reported, not read.
    Derived(&'static str),
    /// PCGen's own setup.
    Setting,
}

/// Every key PCGen 6.x writes that the fixtures hold. A key missing here is an unknown key.
pub const MAPPING: &[(&str, KeyRule)] = &[
    ("CLASS", KeyRule::Field("classLevels")),
    ("RACE", KeyRule::Field("raceId")),
    ("STAT", KeyRule::Field("abilityScores, plus the race's adjustments")),
    ("ABILITY", KeyRule::Field("CATEGORY:FEAT to selectedFeats + a target choice; a Favored Class Bonus taken as hit points or skill ranks to custom.grants and skillAllocations; a trait (`Trait ~ <name>`) to selectedTraits + its APPLIEDTO skill pick; Favored Class to the favored-class choice; a gnome's Gnome Knowledge Selection to the Academician racial trait + its APPLIEDTO skill pick; Region of Origin to the biography's Region line; a GM Awards line to the Misc sub-tab's gm_awards pick once per APPLIEDTO entry (Add Language: to bio.languages, and a gm_awards pick only for a language the LANGUAGE line lacks); a `~ None` line (nothing chosen) or a CATEGORY:Internal line to nothing; other categories to a custom feat")),
    ("FEAT", KeyRule::Field("selectedFeats + a target choice (the older form of ABILITY)")),
    ("SKILL", KeyRule::Field("skillAllocations, ranks summed over CLASSBOUGHT")),
    ("SPELLNAME", KeyRule::Field("spellsSelected")),
    ("EQUIPNAME", KeyRule::Field("one equipmentSelections row and one equipmentSets stack per place the line is in, its QUANTITY the stack's pieces; BASEITEM first, PLUSnW/A/S to an applied +n modifier; the custom name and every DATA property per CUSTOM_PROPERTIES")),
    ("EQUIPSET", KeyRule::Field("equipmentSets: a slot word to a Slot (PCGEN_SLOTS), Equipped, Carried, Not Carried, or inside the entry above it; activeState is the set's projection")),
    ("CALCEQUIPSET", KeyRule::Field("which EQUIPSET is the set imported, and its name")),
    ("MONEY", KeyRule::Field("money.totalCopper, gp x 100")),
    ("LANGUAGE", KeyRule::Field("bio.languages, in file order, once each")),
    ("ALIGN", KeyRule::Field("bio.alignment")),
    ("DEITY", KeyRule::Field("bio.deity")),
    ("CHARACTERNAME", KeyRule::Field("displayLabel")),
    ("PLAYERNAME", KeyRule::Field("bio.playerName")),
    ("GENDER", KeyRule::Field("bio.sex")),
    ("AGE", KeyRule::Field("bio.age")),
    ("HEIGHT", KeyRule::Field("bio.height")),
    ("WEIGHT", KeyRule::Field("bio.weight")),
    ("HAIRCOLOR", KeyRule::Field("bio.hair")),
    ("EYECOLOR", KeyRule::Field("bio.eyes")),
    ("CHARACTERBIO", KeyRule::Field("bio.biography, a paragraph")),
    ("CHARACTERDESC", KeyRule::Field("bio.biography, a paragraph")),
    ("CHARACTERCOMP", KeyRule::Field("bio.notes, under its own heading before the import block")),
    ("CHARACTERASSET", KeyRule::Field("bio.notes, under its own heading before the import block")),
    ("CHARACTERMAGIC", KeyRule::Field("bio.notes, under its own heading before the import block")),
    ("CHARACTERDMNOTES", KeyRule::Field("bio.notes, under its own heading before the import block")),
    ("TABNAME", KeyRule::Setting),
    ("EXPERIENCE", KeyRule::Field("bio.biography, one Label: value line")),
    ("HANDED", KeyRule::Field("bio.biography, one Label: value line")),
    ("SKINCOLOR", KeyRule::Field("bio.biography, one Label: value line")),
    ("HAIRSTYLE", KeyRule::Field("bio.biography, one Label: value line")),
    ("LOCATION", KeyRule::Field("bio.biography, one Label: value line")),
    ("CITY", KeyRule::Field("bio.biography, one Label: value line")),
    ("BIRTHDAY", KeyRule::Field("bio.biography, one Label: value line")),
    ("BIRTHPLACE", KeyRule::Field("bio.biography, one Label: value line")),
    ("PERSONALITYTRAIT1", KeyRule::Field("bio.biography, one Label: value line")),
    ("PERSONALITYTRAIT2", KeyRule::Field("bio.biography, one Label: value line")),
    ("SPEECHPATTERN", KeyRule::Field("bio.biography, one Label: value line")),
    ("PHOBIAS", KeyRule::Field("bio.biography, one Label: value line")),
    ("INTERESTS", KeyRule::Field("bio.biography, one Label: value line")),
    ("CATCHPHRASE", KeyRule::Field("bio.biography, one Label: value line")),
    ("REGION", KeyRule::Field("bio.biography, one Label: value line; None is no line")),
    ("NOTE", KeyRule::Field("bio.notes, under Note: and its name, before the import block; an empty note is skipped")),
    ("TEMPLATESAPPLIED", KeyRule::Record("a custom feat per template, unless the package holds a template of that label or the name is PCGen's bookkeeping (Creature with Class Levels, Race Bonus Language ~ ...): then derived")),
    ("TEMPLATE", KeyRule::Record("a custom feat per template, unless the package holds a template of that label or the name is PCGen's bookkeeping (Creature with Class Levels, Race Bonus Language ~ ...): then derived")),
    ("DOMAIN", KeyRule::Field("selectedChoices: its class's domain pick, in place of the default one; a domain the class cannot pick is a custom feat")),
    ("KIT", KeyRule::Record("a custom feat")),
    ("MASTER", KeyRule::Record("a custom feat")),
    ("FOLLOWER", KeyRule::Record("a custom feat")),
    ("CHRONICLEENTRY", KeyRule::Field("bio.notes, under Chronicle:, its filled fields; an entry with none is skipped")),
    ("TEMPBONUS", KeyRule::Record("a custom feat")),
    ("CLASSABILITIESLEVEL", KeyRule::Field("hitPoints: each level's HITPOINTS, when the file states every level's; skill points per level are derived")),
    ("WEAPONPROF", KeyRule::Derived("proficiencies")),
    ("FEATPOOL", KeyRule::Derived("feat budget")),
    ("USERPOOL", KeyRule::Derived("ability pools")),
    ("FAVOREDCLASS", KeyRule::Derived("favored class")),
    ("AGESET", KeyRule::Derived("age category")),
    ("SPELLBOOK", KeyRule::Derived("the spell lists")),
    ("SPELLLIST", KeyRule::Derived("the spell lists")),
    ("PCGVERSION", KeyRule::Setting),
    ("VERSION", KeyRule::Setting),
    ("CAMPAIGN", KeyRule::Setting),
    ("CAMPAIGNS", KeyRule::Setting),
    ("GAMEMODE", KeyRule::Setting),
    ("CHARACTERTYPE", KeyRule::Setting),
    ("ROLLMETHOD", KeyRule::Setting),
    ("PURCHASEPOINTS", KeyRule::Setting),
    ("POOLPOINTS", KeyRule::Setting),
    ("POOLPOINTSAVAIL", KeyRule::Setting),
    ("PREVIEWSHEET", KeyRule::Setting),
    ("TABLABEL", KeyRule::Setting),
    ("AUTOSPELLS", KeyRule::Setting),
    ("USEHIGHERKNOWN", KeyRule::Setting),
    ("USEHIGHERPREPPED", KeyRule::Setting),
    ("LOADCOMPANIONS", KeyRule::Setting),
    ("USETEMPMODS", KeyRule::Setting),
    ("SKILLSOUTPUTORDER", KeyRule::Setting),
    ("SKILLFILTER", KeyRule::Setting),
    ("AUTOSORTSKILLS", KeyRule::Setting),
    ("IGNORECOST", KeyRule::Setting),
    ("ALLOWDEBT", KeyRule::Setting),
    ("AUTORESIZEGEAR", KeyRule::Setting),
    ("AUTOSORTGEAR", KeyRule::Setting),
    ("PORTRAIT", KeyRule::Setting),
    ("PORTRAITTHUMBNAILRECT", KeyRule::Setting),
    ("SUPPRESSBIOFIELDS", KeyRule::Setting),
    ("EXPERIENCETABLE", KeyRule::Setting),
];

const SOURCE_PACKAGE_ID: &str = "pf1.core_rulebook";
/// A Starfinder character's `sourcePackageId` and `gameSystem`: the id the app's Starfinder
/// adapter is routed by (`rule_system_adapter.rs`).
pub const SF_SOURCE_PACKAGE_ID: &str = GameSystem::Starfinder1e.id();
const PF_GAME_SYSTEM: &str = "pf1";
/// The app's Starfinder credits row (`sf_adapter.rs` `MARKET_CREDITS_CHOICE`): credits beyond what
/// the held items' prices explain.
const SF_CREDITS_CHOICE: &str = "market.credits_adjustment";
const WORN: &str = "EquippedActive";
const CARRIED: &str = "SelectedInactive";
const POWER_ATTACK_ROW: &str = "power_attack";
const WEAPON_FOCUS_FEAT: &str = "feat:weapon_focus";
const FIGHTER_BONUS_CHOICE: &str = "choice:fighter_bonus_feat";
const FIGHTER_BONUS_SELECTION: &str = "feat:weapon_focus:weapon:longsword";
/// Why a row the file does not hold is added (module doc).
const ENGINE_ROW_WHY: &str = "the rules engine computes a character only with this row, as Create gives every character";
const ABILITY_NAMES: [(&str, &str); 6] = [
    ("STR", "strength"),
    ("DEX", "dexterity"),
    ("CON", "constitution"),
    ("INT", "intelligence"),
    ("WIS", "wisdom"),
    ("CHA", "charisma"),
];

/// `custom.json`'s largest grant (`character_custom.rs` `MAX_GRANT_VALUE`).
const MAX_GRANT_VALUE: i32 = 12;
/// `custom.json`'s limits (`character_custom.rs`): a record past them refuses the whole file.
const MAX_RECORDS: usize = 200;
const MAX_NAME: usize = 400;
const MAX_DESCRIPTION: usize = 10_000;
const MAX_STATS: usize = 40;
const MAX_STAT_TEXT: usize = 400;

/// PCGen's location words with a place on the body: the 26 `EQSLOT` names of the pinned oracle's
/// `system/gameModes/Pathfinder/equipmentslots.lst` (as `data/equipment_types.json` maps them), then
/// the hand and natural-weapon words of PCGen's `Constants.java`. `BodySlot::None` reads as
/// Equipped; a word in no row reads as Equipped with one warning per import (`decisions.md` SD-a).
pub const PCGEN_SLOTS: &[(&str, BodySlot)] = &[
    ("Armor", BodySlot::Armor),
    ("Belt", BodySlot::Belt),
    ("Body", BodySlot::Body),
    ("Chest", BodySlot::Chest),
    ("Eyes", BodySlot::Eyes),
    ("Feet", BodySlot::Feet),
    ("Hands", BodySlot::Hands),
    ("Head", BodySlot::Head),
    ("Headband", BodySlot::Headband),
    ("Neck", BodySlot::Neck),
    ("Ring", BodySlot::Ring),
    ("Shield", BodySlot::Shield),
    ("Shoulders", BodySlot::Shoulders),
    ("Wrist", BodySlot::Wrist),
    ("Torso", BodySlot::None),
    ("Weapon", BodySlot::WieldMain),
    ("Tattoo Head", BodySlot::None),
    ("Tattoo Shoulders", BodySlot::None),
    ("Tattoo Neck", BodySlot::None),
    ("Tattoo Chest", BodySlot::None),
    ("Tattoo Body", BodySlot::None),
    ("Tattoo Belt", BodySlot::None),
    ("Tattoo Wrist", BodySlot::None),
    ("Tattoo Hands", BodySlot::None),
    ("Tattoo Ring", BodySlot::None),
    ("Tattoo Feet", BodySlot::None),
    ("Primary Hand", BodySlot::WieldMain),
    ("Secondary Hand", BodySlot::WieldOff),
    ("Both Hands", BodySlot::WieldTwoHanded),
    ("Double Weapon", BodySlot::WieldTwoHanded),
    ("Two Weapons", BodySlot::WieldMain),
    ("Unarmed", BodySlot::None),
    ("Natural-Primary", BodySlot::None),
    ("Natural-Secondary", BodySlot::None),
];

/// What an `EQUIPNAME` line's customisation becomes (`decisions.md` §6). A `DATA` key in no row, and
/// an eqmod Buy Custom has no option for, is a property line and a warning (SD-e).
pub const CUSTOM_PROPERTIES: &[(&str, &str)] = &[
    ("NAME", "CopyFacts.name, when it is not the record's own name"),
    ("EQMOD PLUSnW/A/S", "applied_modifiers, the copy's +n"),
    ("EQMOD material, masterwork, special ability", "eqmods: the Buy Custom option key (equipment_sets::eqmod_option_key)"),
    ("EQMOD / ALTEQMOD _DAMAGE|<die>", "CopyFacts.damage_override, the die as written"),
    ("EQMOD Charged Item|CHARGES[n]", "CopyFacts.properties, one 'Charges: n' line"),
    ("EQMOD Uses per Day|CHARGES[n]", "CopyFacts.properties, one 'Uses per day: n' line"),
    ("EQMOD _WEIGHTADD|<lb>", "nothing of its own when the line states WT: the line's WT holds it"),
    ("SIZE", "CopyFacts.size (Medium is no size)"),
    ("SPROP", "CopyFacts.properties, one line per '; '-separated part"),
    ("COST (line)", "CopyFacts.cost_override_copper, when it differs from the record's price; COSTMOD is already in it"),
    ("WT (line)", "CopyFacts.weight_override_lbs, when it differs from the record's weight and the line is customised or the record states none"),
    ("KEY", "a lookup candidate for the record"),
];

/// Converts the text of one `.pcg`. Refuses only a file that is not a PCGen character.
pub fn convert(text: &str, source_file: &str, catalog: &Catalog) -> Result<ImportFile, String> {
    let lines = parse(text);
    if !looks_like_a_character(&lines) {
        return Err(format!(
            "{source_file} is not a PCGen 6 character: it has no PCGVERSION or CHARACTERNAME line (PCGen 5 and older wrote another format)"
        ));
    }
    // `decisions.md §8`: the game mode picks the catalog, so a Starfinder file reads Starfinder records.
    let game_mode = lines.iter().find(|line| line.key() == "GAMEMODE").map(|line| line.value().to_owned()).unwrap_or_default();
    let catalog = catalog.for_game_mode(&game_mode)?;
    let mut importer = Importer::new(source_file, catalog);
    importer.read_equipment_sets(&lines);
    importer.gnome_explorer = lines
        .iter()
        .any(|line| line.key() == "ABILITY" && matches!(line.get("KEY"), Some("Gnome ~ Explorer" | "Gnome Racial Subtype ~ Traveler Gnome")));
    for line in &lines {
        importer.read(line);
    }
    let file = importer.finish(&lines);
    // A companion file (a `MASTER` line: a mechanic's drone) imports onto its master
    // ([`convert_onto_master`]); read alone, it is a character only when the Starfinder engine
    // computes it as one, and is otherwise refused by name.
    if let (Some(package), Some(master)) = (catalog.starfinder_package(), lines.iter().find(|line| line.key() == "MASTER"))
        && let Err(reason) = starfinder_verdict(package, &character_input_of(&file))
    {
        let kind = master.get("TYPE").unwrap_or("companion");
        let master_file = master.get("FILE").unwrap_or("its master's file");
        return Err(format!(
            "{source_file} is a {kind} file, a companion of {}: Codex computes a {kind} on its master's sheet, so import the master ({master_file}). The Starfinder engine does not compute it alone: {reason}",
            master.value()
        ));
    }
    Ok(file)
}

/// The master's file a companion file names (`MASTER:<name>|...|FILE:<file>`), when it is one.
pub fn companion_master_file(text: &str) -> Option<String> {
    parse(text).iter().find(|line| line.key() == "MASTER").and_then(|line| line.get("FILE")).map(str::to_owned)
}

/// A companion file (a mechanic's drone) imported onto its master: the master's own import, with
/// each pick of the companion saved as the master's choice for the companion's chooser (the key the
/// master's companion block reads). A master that holds no follower of the companion's kind takes
/// nothing: the companion is listed under the notes' "Import Errors".
pub fn convert_onto_master(master_text: &str, master_file: &str, text: &str, source_file: &str, catalog: &Catalog) -> Result<ImportFile, String> {
    let mut file = convert(master_text, master_file, catalog)?;
    let lines = parse(text);
    let master = lines.iter().find(|line| line.key() == "MASTER").ok_or_else(|| format!("{source_file} is not a companion file: it has no MASTER line"))?;
    let kind = master.get("TYPE").unwrap_or("companion").to_owned();
    let name = lines.iter().find(|line| line.key() == "CHARACTERNAME").map_or("", |line| line.value().trim()).to_owned();
    let package = catalog.for_game_mode(&file.report.game_mode)?.starfinder_package().filter(|package| holds_a_follower(package, &character_input_of(&file), &kind));
    let Some(package) = package else {
        // A line names no character and no file: either may carry a name, and the line may be reported.
        file.bio.notes.push_str(&format!("\n## Import Errors\n\n- {kind}: the master holds no {kind}, so nothing of it was taken\n"));
        return Ok(file);
    };
    let mut taken = Vec::new();
    for line in lines.iter().filter(|line| line.key() == "ABILITY" && line.get("CATEGORY") != Some("FEAT")) {
        let key = line.get("KEY").unwrap_or(line.value());
        let Some(pick) = companion_pick(package, line, key) else { continue };
        file.report.lines.push(ReportLine {
            key: line.key().to_owned(),
            from: format!("{source_file}: {key}"),
            outcome: Outcome::Mapped,
            to: format!("selectedChoices {} {} ({kind} {name})", pick.choice_set_id, pick.selection_id),
        });
        taken.push(key.to_owned());
        file.character_input.chosen.selected_choices.push(pick);
    }
    for line in lines.iter().filter(|line| line.key() == "ABILITY" && line.get("CATEGORY") == Some("FEAT")) {
        let key = line.get("KEY").unwrap_or(line.value());
        let picks = companion_feat_picks(package, &character_input_of(&file), &kind, key, &applied_to(line));
        if picks.is_empty() {
            continue;
        }
        let to = picks.iter().map(|pick| format!("{} {}", pick.choice_set_id, pick.selection_id)).collect::<Vec<_>>().join(", ");
        file.report.lines.push(ReportLine { key: line.key().to_owned(), from: format!("{source_file}: {key}"), outcome: Outcome::Mapped, to: format!("selectedChoices {to} ({kind} {name})") });
        taken.push(key.to_owned());
        file.character_input.chosen.selected_choices.extend(picks);
    }
    file.bio.notes.push_str(&format!("\n### {kind} {name} ({source_file})\n- taken onto {master_file}: {}\n", taken.join(", ")));
    Ok(file)
}

/// A companion's own feat line (`Skill Focus`, `APPLIEDTO:Computers`), as the follower of role `kind`
/// holds it: the feat as the pick of the follower's held pool line whose member list names it (the
/// drone feat `Skill Focus`), unless the follower holds it already; each target as the pick of the
/// feat's own skill offer under the follower's key ([`sf_companion::follower_choice_key`]), so a
/// master holding the same feat keeps its own. Empty when the follower holds no way to the feat.
fn companion_feat_picks(package: &SheetRulePackage, master: &CharacterInput, kind: &str, key: &str, targets: &[String]) -> Vec<ChoiceWire> {
    let Some(feat) = package.find("feat", &slug(key)) else { return Vec::new() };
    let (build, _) = starfinder_build(package, master);
    let Ok(held) = sf_defense::held(package, &build) else { return Vec::new() };
    let Ok(followers) = sf_companion::follower_held(package, &held) else { return Vec::new() };
    let Some(follower) = followers.iter().find(|f| f.facts.race.as_deref().is_some_and(|race| fold(race) == fold(kind))) else { return Vec::new() };
    let mut picks = Vec::new();
    if !follower.held.holds(feat) {
        let chooser = follower.held.rules.keys().filter(|id| !follower.held.removed.contains(*id)).filter_map(|id| package.rule(id)).find(|rule| {
            matches!((&rule.offers, &rule.target), (None, Some(BonusTarget::Pool(pool))) if sf_companion::pool_member_ids(package, pool).iter().any(|m| m == feat))
                && !follower.facts.choices.get(&rule.id).is_some_and(|chosen| !chosen.is_empty())
        });
        let Some(chooser) = chooser else { return Vec::new() };
        picks.push(ChoiceWire { choice_set_id: chooser.id.clone(), selection_id: feat.to_owned() });
    }
    let race = follower.facts.race.as_deref().unwrap_or(kind);
    if let Some(Choice { id, from: OptionSet::Skills(listed), .. }) = package.rule(feat).and_then(|rule| rule.offers.as_ref()) {
        for skill in targets.iter().map(|target| slug(target)) {
            if package.find("skill", &skill).is_some() && (listed.is_empty() || listed.iter().any(|named| named == "all" || *named == skill)) {
                picks.push(ChoiceWire { choice_set_id: sf_companion::follower_choice_key(race, id), selection_id: skill });
            }
        }
    }
    picks
}

/// Whether a rule the master holds hands out a follower of role `kind` (`Fact::CompanionSlots`).
fn holds_a_follower(package: &SheetRulePackage, input: &CharacterInput, kind: &str) -> bool {
    let (build, _) = starfinder_build(package, input);
    let Ok(held) = sf_defense::held(package, &build) else { return false };
    held.held.rules.keys().filter(|id| !held.held.removed.contains(*id)).filter_map(|id| package.rule(id)).any(|rule| {
        rule.grants.iter().any(|effect| matches!(effect, Effect::FactGrant(Fact::CompanionSlots { role, .. }) if role.eq_ignore_ascii_case(kind)))
    })
}

/// A companion's pick line (`Drone Chassis Selection` keyed `Drone Chassis ~ Stealth`, `Drone Feat ~
/// Far Shot`): the option its key names, alone or as the line's name with the key's choice.
fn companion_pick(package: &SheetRulePackage, line: &Line, key: &str) -> Option<ChoiceWire> {
    let choice = key.split_once(" ~ ").map_or(key, |(_, right)| right);
    let mut pick = starfinder_pick(package, &[slug(key), slug(&format!("{} {choice}", line.value()))], &[])?;
    // An option a drone mod offers too (Skill Subroutines' skill units) is the companion modifier's pick.
    let option = package.rule(&pick.selection_id)?;
    if let Some(slot) = package
        .rules
        .values()
        .find(|rule| split_rule_id(&rule.id).1 == "companion_mod" && rule.offers.as_ref().is_some_and(|offer| offer_selects(offer, option)))
    {
        pick.choice_set_id = slot.id.clone();
    }
    Some(pick)
}

/// The option record one of `wanted` names (a core record first), under the first rule that offers it
/// (a core rule first) and is not full: a rule whose fixed count the `taken` picks already fill takes
/// no more, so a mechanic's second AI is the pick of Control Net's "Add Another AI".
pub(super) fn starfinder_pick(package: &SheetRulePackage, wanted: &[String], taken: &[ChoiceWire]) -> Option<ChoiceWire> {
    let option = package
        .rules
        .values()
        .filter(|rule| !rule.id.contains('#') && wanted.iter().any(|w| split_rule_id(&rule.id).2 == w))
        .min_by_key(|rule| !rule.id.starts_with("core:"))?;
    // A core slot first, as for the option: another book's rule that also offers it (a trick that
    // grants tricks) is one the character may not hold. The sort is stable: file order otherwise.
    let mut slots: Vec<&SheetRule> = package.rules.values().filter(|rule| rule.offers.as_ref().is_some_and(|offer| offer_selects(offer, option))).collect();
    slots.sort_by_key(|rule| !rule.id.starts_with("core:"));
    let open = |slot: &SheetRule| match slot.offers.as_ref().map(|offer| &offer.count) {
        Some(Expr::Const(count)) => taken.iter().filter(|pick| pick.choice_set_id == slot.id).count() < usize::try_from(*count).unwrap_or(0),
        _ => true,
    };
    let slot = slots.iter().find(|slot| open(slot)).or(slots.first())?;
    Some(ChoiceWire { choice_set_id: slot.id.clone(), selection_id: option.id.clone() })
}

/// Some of an `EQUIPNAME` line's pieces in one place of the imported set: one stack.
struct Placement {
    /// The `EQUIPSET` entry's `ID`; `None` for pieces no entry places (Not Carried).
    entry: Option<String>,
    /// The top-level location word (`Armor`, `Carried`, …); empty inside a container.
    word: String,
    /// The entry this one is inside.
    parent: Option<String>,
    pieces: u32,
    /// One piece's weight, the line's `WT`; what a Create item container holds is summed from it.
    weight_lbs: f64,
    /// The stack once the line is read: a row of `equipment`, or a custom record's id.
    held: Option<Held>,
    /// The line's custom name and properties, the same in every place it is in.
    facts: CopyFacts,
}

enum Held {
    Row(usize),
    Custom(String),
}

/// What [`Importer::customised`] reads from one mapped line.
#[derive(Default)]
struct Customised {
    facts: CopyFacts,
    modifiers: Vec<String>,
    eqmods: Vec<String>,
}

/// The Notes block's sub-headings, in the order the block prints them (`decisions.md §7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NoteKind {
    Item,
    Property,
    NoCopies,
    UnknownKey,
    Class,
    Race,
    Spell,
    Eqmod,
    Location,
    CustomFeat,
}

impl NoteKind {
    fn heading(self) -> &'static str {
        match self {
            NoteKind::Item => "Items with no Codex record",
            NoteKind::Property => "Properties kept as text",
            NoteKind::NoCopies => "Lines with 0 copies",
            NoteKind::UnknownKey => "PCGen keys with no mapping",
            NoteKind::Class => "Classes with no Codex record",
            NoteKind::Race => "Race with no Codex record",
            NoteKind::Spell => "Spells not kept",
            NoteKind::Eqmod => "Eqmods kept as text",
            NoteKind::Location => "Locations read as Equipped",
            NoteKind::CustomFeat => "Lines kept as custom feats",
        }
    }
}

/// A row the file does not hold, added for the engine (module doc), until the engine has had its
/// say: a choice (with the feat it adds), a spell, and the report lines it writes when kept.
#[derive(Clone)]
struct DefaultRow {
    choice: Option<ChoiceWire>,
    feat: Option<String>,
    spell: Option<SpellWire>,
    report: Vec<String>,
}

/// A spell the file names and Codex holds, until the engine has had its say.
struct FileSpell {
    wire: SpellWire,
    class: String,
    level: Option<String>,
    book: Option<String>,
    report_line: usize,
}

struct Importer<'a> {
    catalog: &'a Catalog,
    report: Report,
    label: String,
    race_name: String,
    classes: Vec<(String, u8)>,
    scores: BTreeMap<&'static str, i16>,
    floating: Vec<&'static str>,
    feats: Vec<String>,
    choices: Vec<ChoiceWire>,
    skills: Vec<SkillWire>,
    equipment: Vec<EquipmentWire>,
    spells: Vec<SpellWire>,
    file_spells: Vec<FileSpell>,
    languages: Vec<String>,
    /// The `GM Awards` lines' Misc sub-tab picks, one per time taken: the record and the skill it names, if any.
    gm_awards: Vec<(String, Option<String>)>,
    /// The `Add Language` award's languages, with its record: [`Self::finish`] keeps those the `LANGUAGE` line lacks.
    award_languages: Vec<(String, String)>,
    bio: BioWire,
    money: MoneyWire,
    biography: Vec<(String, String)>,
    /// The player's notes: each box's or `NOTE`'s heading and text, in file order.
    player_notes: Vec<(String, String)>,
    /// The file's domain picks, until the engine has had its say: the pick, its line and report line.
    domains: Vec<(ChoiceWire, Line, usize)>,
    custom: CustomWire,
    /// Each `EQUIPNAME` line's places, in file order, and the next line's index.
    placements: Vec<Vec<Placement>>,
    next_item: usize,
    set_name: String,
    /// The Notes block's lines: kind, the report line they come from (file order), text.
    notes: Vec<(NoteKind, usize, String)>,
    /// Starfinder's ability increases as the file states them: (ability, the +n PCGen applied).
    increases: Vec<(&'static str, i16)>,
    /// Starfinder picks read from selection lines, until the engine has had its say: the pick, its
    /// line and the report line it wrote.
    picks: Vec<(ChoiceWire, Line, usize)>,
    /// Each `CLASSABILITIESLEVEL` line's class name, level and `HITPOINTS`, in file order.
    level_hit_points: Vec<(String, u8, Option<u8>)>,
    /// The favored class bonus taken as hit points: one per level so spent.
    favored_hit_points: i32,
    /// The favored class bonus taken as skill ranks: one skill name per rank.
    favored_skill_ranks: Vec<String>,
    /// The race alternate favored class bonuses: the class id each is for, its converted record and how
    /// many levels were spent on it (its line's `APPLIEDTO` entries).
    favored_alternates: Vec<(String, String, usize)>,
    /// A core class the file holds as its unchained class: (core id, unchained id).
    unchained: Vec<(String, String)>,
    /// The traits the engine holds, as `selected_traits` names them.
    traits: Vec<String>,
    /// The `Region of Origin` line's region: the biography's Region line when no `REGION` line names one.
    region_of_origin: Option<String>,
    /// The file names the gnome's Explorer trait, the other one with a chosen Knowledge skill.
    gnome_explorer: bool,
    /// Pathfinder `CATEGORY:Special Ability` lines kept as custom feats until
    /// [`Self::take_the_pool_picks`] finds the class feature pick each is: its key, its report line
    /// its custom feat's index and its `APPLIEDTO` entries.
    pool_lines: Vec<(String, usize, usize, Vec<String>)>,
    /// The Abilities tab picks the file holds (a rogue talent, a mercy).
    selections: Vec<AbilitySelectionWire>,
    /// The rows the file does not hold, added for the engine, and the default spells still to add.
    defaults: Vec<DefaultRow>,
    default_spells: Vec<SpellWire>,
    /// The file holds Power Attack as a temporary bonus ([`power_attack_bonus`]).
    power_attack_on: bool,
}

impl<'a> Importer<'a> {
    fn new(source_file: &str, catalog: &'a Catalog) -> Self {
        Importer {
            catalog,
            report: Report { source_file: source_file.to_owned(), ..Report::default() },
            label: String::new(),
            race_name: String::new(),
            classes: Vec::new(),
            scores: BTreeMap::new(),
            floating: Vec::new(),
            feats: Vec::new(),
            choices: Vec::new(),
            skills: Vec::new(),
            equipment: Vec::new(),
            spells: Vec::new(),
            file_spells: Vec::new(),
            languages: Vec::new(),
            gm_awards: Vec::new(),
            award_languages: Vec::new(),
            bio: BioWire::default(),
            money: MoneyWire::default(),
            biography: Vec::new(),
            player_notes: Vec::new(),
            domains: Vec::new(),
            custom: CustomWire::default(),
            placements: Vec::new(),
            next_item: 0,
            set_name: DEFAULT_SET_NAME.to_owned(),
            notes: Vec::new(),
            increases: Vec::new(),
            picks: Vec::new(),
            level_hit_points: Vec::new(),
            favored_hit_points: 0,
            favored_skill_ranks: Vec::new(),
            favored_alternates: Vec::new(),
            unchained: Vec::new(),
            traits: Vec::new(),
            region_of_origin: None,
            gnome_explorer: false,
            pool_lines: Vec::new(),
            selections: Vec::new(),
            defaults: Vec::new(),
            default_spells: Vec::new(),
            power_attack_on: false,
        }
    }

    /// The class id Codex holds for `class_id`: its unchained class when the file says so.
    /// The held class a file's class name is: its record's, or the id a class Codex has no record of
    /// is held by (a creature's racial class, [`Self::class_levels`]) when the character holds it.
    fn held_class_of(&self, name: &str, class_levels: &[ClassLevelWire]) -> Option<String> {
        match self.catalog.class_id(name) {
            Some(id) => Some(self.held_class_id(id)),
            None => Some(format!("class:{}", slug(name))).filter(|id| class_levels.iter().any(|held| held.class_id == *id)),
        }
    }

    /// A creature race with no Create record: its record's ability adjustments, and those of the
    /// racial-traits rows it grants ([`creature_ability_adjustments`]), added to the file's scores,
    /// as a Create race's adjustments are ([`Self::final_scores`]).
    fn add_creature_adjustments(&mut self, race_id: &str, class_levels: &[ClassLevelWire], scores: &mut AbilitiesWire) {
        let adjustments = creature_ability_adjustments(&engine_input(&self.chosen_so_far(race_id, class_levels, scores)));
        let fields = [&mut scores.strength, &mut scores.dexterity, &mut scores.constitution, &mut scores.intelligence, &mut scores.wisdom, &mut scores.charisma];
        for (score, adjustment) in fields.into_iter().zip(adjustments) {
            *score += adjustment;
        }
        if adjustments == [0; 6] {
            return;
        }
        // The race's note and Create feat said no adjustment was applied; its record's were.
        const APPLIED: &str = "its creature record's ability adjustments are applied";
        for (kind, _, text) in &mut self.notes {
            if *kind == NoteKind::Race {
                *text = text.replace("no racial ability adjustment applied", APPLIED);
            }
        }
        for feat in &mut self.custom.feats {
            feat.description = feat.description.replace("no racial ability adjustment was applied", APPLIED);
        }
    }

    fn held_class_id(&self, class_id: &str) -> String {
        self.unchained.iter().find(|(core, _)| core == class_id).map_or(class_id, |(_, unchained)| unchained).to_owned()
    }

    /// EQUIPSET lines may sit before or after what they name, so they are read first. Each entry of
    /// the imported set (`CALCEQUIPSET`) is matched to the `EQUIPNAME` line it names (by name, then
    /// by the line's `KEY` or `BASEITEM`) and takes up to that line's pieces; what no entry places
    /// is Not Carried (Carried in a file with no set). One line in two places is two stacks (`decisions.md` SD-c).
    fn read_equipment_sets(&mut self, lines: &[Line]) {
        let worn_set = lines
            .iter()
            .find(|line| line.key() == "CALCEQUIPSET")
            .map(|line| line.value().to_owned())
            .filter(|set| !set.is_empty())
            .or_else(|| {
                lines
                    .iter()
                    .filter(|line| line.key() == "EQUIPSET")
                    .filter_map(|line| line.get("ID"))
                    .find(|id| id.split('.').count() == 2)
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        if let Some(name) = lines
            .iter()
            .filter(|line| line.key() == "EQUIPSET" && line.get("ID") == Some(worn_set.as_str()))
            .map(|line| line.value().trim())
            .find(|name| !name.is_empty())
        {
            self.set_name = name.chars().take(codex::saved_character::equipment_sets::SET_NAME_MAX_CHARS).collect();
        }
        let items: Vec<(String, Vec<String>, Option<&str>)> = lines
            .iter()
            .filter(|line| line.key() == "EQUIPNAME")
            .map(|line| {
                let (base_item, data) = customization(line);
                let record = self.item_key(line.value(), base_item.as_deref(), &data);
                let others = [data.get("KEY").cloned(), base_item].into_iter().flatten().map(|name| fold(&name)).collect();
                (fold(line.value()), others, record)
            })
            .collect();
        let mut left: Vec<u32> = lines.iter().filter(|line| line.key() == "EQUIPNAME").map(|line| quantity(line.get("QUANTITY"))).collect();
        let weights: Vec<f64> = lines.iter().filter(|line| line.key() == "EQUIPNAME").map(|line| amount(line.get("WT")).unwrap_or(0.0)).collect();
        self.placements = items.iter().map(|_| Vec::new()).collect();
        let top_level = worn_set.split('.').count() + 1;
        for line in lines.iter().filter(|line| line.key() == "EQUIPSET") {
            let (Some(id), Some(value)) = (line.get("ID"), line.get("VALUE")) else { continue };
            if !id.starts_with(&format!("{worn_set}.")) {
                continue;
            }
            // PCGen writes the item's output name here (`Winged Boots` for `Boots (Winged)`): the
            // record that name resolves to is the line's record.
            let record = self.catalog.equipment_key(value);
            let value = fold(value);
            let by_name = items.iter().enumerate().position(|(at, (name, _, _))| *name == value && left[at] > 0);
            let by_key = || items.iter().enumerate().position(|(at, (_, others, _))| others.contains(&value) && left[at] > 0);
            let by_record = || record.and_then(|record| items.iter().enumerate().position(|(at, (_, _, held))| *held == Some(record) && left[at] > 0));
            let Some(at) = by_name.or_else(by_key).or_else(by_record) else {
                self.report.warnings.push(format!("EQUIPSET {id} ({}) names no line with pieces left; not read", line.get("VALUE").unwrap_or_default()));
                continue;
            };
            let pieces = quantity(line.get("QUANTITY")).min(left[at]);
            left[at] -= pieces;
            let depth = id.split('.').count();
            self.placements[at].push(Placement {
                entry: Some(id.to_owned()),
                word: if depth == top_level { line.value().trim().to_owned() } else { String::new() },
                parent: (depth > top_level).then(|| id.rsplit_once('.').map_or_else(String::new, |(parent, _)| parent.to_owned())),
                pieces,
                weight_lbs: weights[at],
                held: None,
                facts: CopyFacts::default(),
            });
        }
        // PCGen counts only the set's entries as carried (its export lists nothing else): pieces no
        // entry places are Not Carried, unless the file states no set at all.
        let has_set = lines.iter().any(|line| line.key() == "EQUIPSET" && line.get("ID").is_some_and(|id| id.starts_with(&format!("{worn_set}."))));
        let unplaced = if has_set { "Not Carried" } else { "Carried" };
        for ((places, rest), weight_lbs) in self.placements.iter_mut().zip(left).zip(weights) {
            if rest > 0 {
                places.push(Placement { entry: None, word: unplaced.to_owned(), parent: None, pieces: rest, weight_lbs, held: None, facts: CopyFacts::default() });
            }
        }
    }

    /// The record an `EQUIPNAME` line names: its base item, its `KEY`, then its own name.
    fn item_key(&self, name: &str, base_item: Option<&str>, data: &BTreeMap<String, String>) -> Option<&'a str> {
        let catalog: &'a Catalog = self.catalog;
        [base_item, data.get("KEY").map(String::as_str), Some(name)].into_iter().flatten().find_map(|candidate| catalog.equipment_key(candidate))
    }

    fn read(&mut self, line: &Line) {
        let key = line.key().to_owned();
        match key.as_str() {
            "CHARACTERNAME" => {
                self.label = line.value().to_owned();
                self.mapped(line, "displayLabel");
            }
            "CLASS" => self.read_class(line),
            "RACE" => self.read_race(line),
            "STAT" => self.read_stat(line),
            "ABILITY" => self.read_ability(line),
            "FEAT" => self.read_old_feat(line),
            "SKILL" => self.read_skill(line),
            "SPELLNAME" => self.read_spell(line),
            "EQUIPNAME" => self.read_item(line),
            "MONEY" => self.read_money(line),
            "LANGUAGE" => {
                self.languages.extend(line.tags.iter().filter(|tag| tag.key == "LANGUAGE").map(|tag| tag.value.trim().to_owned()));
                self.mapped(line, "bio.languages");
            }
            "CHARACTERBIO" | "CHARACTERDESC" => self.player_text(line, "bio.biography", None),
            // PCGen's word for no region, as for no deity.
            "REGION" if line.value().trim() == "None" => self.note(line, Outcome::Derived, "no region"),
            key if BIOGRAPHY_FACTS.contains(&key) => self.player_text(line, "bio.biography", None),
            "CHARACTERCOMP" | "CHARACTERASSET" | "CHARACTERMAGIC" | "CHARACTERDMNOTES" => self.player_text(line, "bio.notes", Some(bio_label(&key).to_owned())),
            "NOTE" => {
                let text = line.get("VALUE").unwrap_or_default().trim().to_owned();
                if text.is_empty() {
                    self.note(line, Outcome::Derived, "an empty note; nothing to keep");
                } else {
                    self.player_notes.push((format!("Note: {}", line.value().trim()), text));
                    self.mapped(line, "bio.notes");
                }
            }
            "CHRONICLEENTRY" => {
                // A campaign log entry: its filled fields are the player's text; PCGen's `Y` and empty fields are none.
                let fields = [("CAMPAIGN", "Campaign"), ("ADVENTURE", "Adventure"), ("PARTY", "Party"), ("DATE", "Date"), ("EXPERIENCE", "Experience"), ("GM", "GM"), ("CHRONICLE", "Chronicle")];
                let text: Vec<String> = fields
                    .iter()
                    .filter_map(|(field, label)| line.get(field).map(str::trim).filter(|value| !value.is_empty() && *value != "0").map(|value| format!("{label}: {value}")))
                    .collect();
                if text.is_empty() {
                    self.note(line, Outcome::Derived, "an empty chronicle entry; nothing to keep");
                } else {
                    self.player_notes.push(("Chronicle".to_owned(), text.join("; ")));
                    self.mapped(line, "bio.notes");
                }
            }
            "DOMAIN" => self.read_domain(line),
            "ALIGN" => {
                self.bio.alignment = alignment_name(line.value());
                self.mapped(line, "bio.alignment");
            }
            "DEITY" => {
                // PCGen's word for no deity. The bio's Deity is read by the rules, so it stays empty.
                if line.value() == "None" {
                    self.note(line, Outcome::Derived, "no deity");
                } else {
                    self.bio.deity = line.value().to_owned();
                    self.mapped(line, "bio.deity");
                }
            }
            "PLAYERNAME" => self.bio_field(line, "bio.playerName", |bio| &mut bio.player_name),
            "GENDER" => self.bio_field(line, "bio.sex", |bio| &mut bio.sex),
            "AGE" => self.bio_field(line, "bio.age", |bio| &mut bio.age),
            "HEIGHT" => self.bio_field(line, "bio.height", |bio| &mut bio.height),
            "WEIGHT" => self.bio_field(line, "bio.weight", |bio| &mut bio.weight),
            "HAIRCOLOR" => self.bio_field(line, "bio.hair", |bio| &mut bio.hair),
            "EYECOLOR" => self.bio_field(line, "bio.eyes", |bio| &mut bio.eyes),
            "EQUIPSET" | "CALCEQUIPSET" => self.mapped(line, "activeState"),
            "TEMPBONUS" => {
                self.power_attack_on |= power_attack_bonus(line.value());
                self.read_by_rule(line, &key);
            }
            "CLASSABILITIESLEVEL" => self.read_level_hit_points(line),
            "TEMPLATESAPPLIED" | "TEMPLATE" => self.read_template(line, &key),
            _ => self.read_by_rule(line, &key),
        }
    }

    /// The player's own text: a biography line (`heading` none) or a notes box under `heading`.
    fn player_text(&mut self, line: &Line, to: &str, heading: Option<String>) {
        let text = line.value().trim().to_owned();
        if !text.is_empty() {
            match heading {
                Some(heading) => self.player_notes.push((heading, text)),
                None => self.biography.push((line.key().to_owned(), text)),
            }
        }
        self.mapped(line, to);
    }

    /// `DOMAIN:Glory|…|SOURCE:[TYPE:PCClass|NAME:Cleric|…]`: the class's domain pick, which takes the
    /// place of the class's default one ([`Self::keep_the_domains_the_engine_takes`]). A domain the
    /// package links to no option of the class's chooser stays a custom feat.
    fn read_domain(&mut self, line: &Line) {
        let class = line.tags.iter().filter(|tag| tag.key == "SOURCE").flat_map(Tag::nested).find(|tag| tag.key == "NAME").and_then(|tag| self.catalog.class_id(&tag.value));
        let pick = class.map(|id| ChoiceWire {
            choice_set_id: format!("choice:{}_domain", id.strip_prefix("class:").unwrap_or(id)),
            selection_id: format!("domain:{}", slug(line.value())),
        });
        match pick.filter(|pick| self.links(pick)) {
            Some(pick) => {
                let to = format!("{} {}", pick.choice_set_id, pick.selection_id);
                self.domains.push((pick, line.clone(), self.report.lines.len()));
                self.mapped(line, &to);
            }
            None => self.custom_feat(line, DOMAIN_NOT_PICKED),
        }
    }

    /// Each `CATEGORY:Special Ability` line that names a class feature pick the character's pools
    /// offer (`Rogue Talent` keyed `Canny Observer ~ Rogue Talent`, `Mercy` keyed `Staggered Mercy`)
    /// is that pick, taken at the character's level, in place of its custom feat. A pick opens the
    /// pools it grants, so the offer is read again after each round that took one. A pick the engine
    /// refuses where it computes without it stays a custom feat.
    fn take_the_pool_picks(&mut self, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) {
        let Ok(package) = codex::rules_core::sheet_rule_package::package().as_ref() else { return };
        let level = class_levels.iter().map(|class| class.level).sum::<u8>();
        let pick_with = |option: &AbilityOption, target: Option<String>| AbilitySelectionWire {
            subtab: SubTab::ClassFeatures.id().to_owned(),
            pool: option.pool.clone(),
            record_key: option.id.strip_prefix(&format!("{}:", option.pool)).unwrap_or(&option.id).to_owned(),
            level,
            target,
        };
        let pick_of = |option: &AbilityOption| pick_with(option, None);
        // The picks made before this step (a second domain) stay.
        let before = self.selections.len();
        // Each pick, with the line it maps (`None`: an opener the file holds no line for).
        let mut taken: Vec<(Option<usize>, AbilitySelectionWire)> = Vec::new();
        loop {
            let options = self.class_feature_options(package, race_id, class_levels, scores);
            let matched = self.match_pool_lines(&options, &taken);
            if !matched.is_empty() {
                for (at, option, target) in matched {
                    let pick = pick_with(option, target);
                    self.selections.push(pick.clone());
                    taken.push((Some(at), pick));
                }
                continue;
            }
            // Only a line some class feature record is named for can be behind an opener.
            let named: BTreeSet<Vec<String>> = package.rules.values().filter(|rule| rule.print && split_rule_id(&rule.id).1 == "class_feature").map(|rule| name_words(&rule.label)).collect();
            let behind_one = self.pool_lines.iter().enumerate().any(|(at, (key, _, _, _))| {
                !taken.iter().any(|(line, _)| *line == Some(at)) && (named.contains(&name_words(key)) || named.contains(&name_words(key.split(" ~ ").next().unwrap_or(key))))
            });
            if !behind_one {
                break;
            }
            // A line no offer names may be the pick of a pool another pick opens: the file's older data
            // holds `Crippling Strike` as a rogue talent, the current data as the `Advanced Talent`
            // talent's pick. One opener (a rule that adds to a pool or offers a choice) is tried at a time.
            let openers: Vec<&AbilityOption> = options
                .iter()
                .filter(|option| option.qualified && option.parameter.is_none())
                .filter(|option| package.rule(&pick_of(option).record_key).is_some_and(|rule| rule.offers.is_some() || matches!(rule.target, Some(BonusTarget::Pool(_)))))
                .collect();
            let mut opened = false;
            for opener in openers {
                self.selections.push(pick_of(opener));
                let behind = self.class_feature_options(package, race_id, class_levels, scores);
                let matched: Vec<(usize, AbilitySelectionWire)> =
                    self.match_pool_lines(&behind, &taken).into_iter().filter(|(_, option, _)| option.pool != opener.pool).map(|(at, option, target)| (at, pick_with(option, target))).collect();
                if let Some((at, pick)) = matched.into_iter().next() {
                    taken.push((None, self.selections.last().expect("the opener").clone()));
                    self.selections.push(pick.clone());
                    taken.push((Some(at), pick));
                    opened = true;
                    break;
                }
                self.selections.pop();
            }
            if !opened {
                break;
            }
        }
        // Undo each pick the engine refuses the character with (an opener goes with the pick it opened).
        let reasons = |this: &Self| blocking_reasons(&engine_input(&this.chosen_so_far(race_id, class_levels, scores)));
        self.selections.truncate(before);
        let mut kept: Vec<(usize, AbilitySelectionWire)> = Vec::new();
        let mut without = reasons(self);
        let mut opener: Option<AbilitySelectionWire> = None;
        for (at, pick) in taken {
            let Some(at) = at else {
                opener = Some(pick);
                continue;
            };
            let added = opener.take().into_iter().chain([pick.clone()]).collect::<Vec<_>>();
            self.selections.extend(added.iter().cloned());
            let with = reasons(self);
            if with.is_subset(&without) {
                without = with;
                kept.push((at, pick));
            } else {
                self.selections.truncate(self.selections.len() - added.len());
            }
        }
        // Each kept pick's line is mapped; its custom feat and Notes line go, and the custom feats are numbered again.
        let mut gone: Vec<usize> = Vec::new();
        for (at, pick) in &kept {
            let (_, report_line, feat, _) = self.pool_lines[*at];
            self.report.lines[report_line].outcome = Outcome::Mapped;
            self.report.lines[report_line].to = format!("abilitySelections {} {}", pick.pool, pick.record_key);
            self.notes.retain(|(kind, line, _)| !(*kind == NoteKind::CustomFeat && *line == report_line));
            gone.push(feat);
        }
        gone.sort_unstable();
        for feat in gone.into_iter().rev() {
            self.custom.feats.remove(feat);
        }
        for (index, record) in self.custom.feats.iter_mut().enumerate() {
            record.id = format!("pcg-feat-{}", index + 1);
        }
        // A kept pick whose record asks for a value (`CHOOSE:LANG`) is one copy per `APPLIEDTO` entry of its
        // line, each copy with its parameter pick naming the entry; the engine must take them all, else none.
        for (at, pick) in &kept {
            let entries = self.pool_lines[*at].3.clone();
            let Some(rule) = package.rule(&pick.record_key).filter(|rule| parameter_choice(package, rule).is_some()) else { continue };
            if entries.is_empty() || (entries.len() > 1 && !rule.repeatable) {
                continue;
            }
            let (before, without) = (self.selections.len(), reasons(self));
            for (n, entry) in entries.iter().enumerate() {
                if n > 0 {
                    self.selections.push(pick.clone());
                }
                self.selections.push(AbilitySelectionWire { pool: parameter_pool(rule), target: Some(entry.clone()), ..pick.clone() });
            }
            if !reasons(self).is_subset(&without) {
                self.selections.truncate(before);
            }
        }
        self.pool_lines.clear();
    }

    /// The Class Features sub-tab's offer for the character so far.
    fn class_feature_options(&self, package: &SheetRulePackage, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) -> Vec<AbilityOption> {
        let input = engine_input(&self.chosen_so_far(race_id, class_levels, scores));
        ability_options(package, &input, &compute_pilot_base_chassis(&input), SubTab::ClassFeatures)
    }

    /// Each pool line not yet taken whose name is an offered pick's label (`Staggered Mercy` is
    /// `Mercy (Staggered)`; `Canny Observer ~ Rogue Talent` is `Canny Observer`) or its record's own
    /// name (`Guileful Polyglot Language Selection`), with that offer; or one of the values a pick
    /// asks for (`Channel Positive Energy ~ Cleric`), with that offer and the value as its target.
    fn match_pool_lines<'o>(&self, options: &'o [AbilityOption], taken: &[(Option<usize>, AbilitySelectionWire)]) -> Vec<(usize, &'o AbilityOption, Option<String>)> {
        let mut out: Vec<(usize, &AbilityOption, Option<String>)> = Vec::new();
        for (at, (key, _, _, _)) in self.pool_lines.iter().enumerate() {
            if taken.iter().any(|(line, _)| *line == Some(at)) {
                continue;
            }
            let names = [name_words(key), name_words(key.split(" ~ ").next().unwrap_or(key))];
            let open = |option: &AbilityOption| {
                !self.selections.iter().any(|pick| option.id == format!("{}:{}", pick.pool, pick.record_key)) && !out.iter().any(|(_, other, _)| other.id == option.id)
            };
            let found = options
                .iter()
                .find(|option| {
                    option.parameter.is_none() && (names.contains(&name_words(&option.label)) || names.contains(&name_words(option.id.rsplit(':').next().unwrap_or_default()))) && open(option)
                })
                .map(|option| (option, None))
                .or_else(|| {
                    options.iter().filter(|option| open(option)).find_map(|option| {
                        let value = option.parameter.as_ref()?.values.iter().find(|value| names.contains(&name_words(value)))?;
                        Some((option, Some(value.clone())))
                    })
                });
            if let Some((option, target)) = found {
                out.push((at, option, target));
            }
        }
        out
    }

    /// Each file domain the engine computes in its class's default's place is a pick, and the default
    /// goes ([`Self::add_engine_rows`]). One the engine refuses where the default computes (a domain
    /// whose granted powers it does not compute) stays a custom feat, with a Notes line and a warning.
    fn keep_the_domains_the_engine_takes(&mut self, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) {
        for (pick, line, report_line) in std::mem::take(&mut self.domains) {
            let class = pick.choice_set_id.trim_start_matches("choice:").trim_end_matches("_domain").to_owned();
            let level = class_levels.iter().find(|held| held.class_id == format!("class:{class}")).map_or(1, |held| held.level);
            let default = canonical_seeds_for(&class, level).0.into_iter().find(|seed| seed.choice_set_id == pick.choice_set_id);
            let reasons = |this: &Self, choice: Option<ChoiceWire>| {
                let mut chosen = this.chosen_so_far(race_id, class_levels, scores);
                chosen.selected_choices.extend(choice);
                blocking_reasons(&engine_input(&chosen))
            };
            let with_default = reasons(self, default.map(|seed| ChoiceWire { choice_set_id: seed.choice_set_id, selection_id: seed.selection_id }));
            if reasons(self, Some(pick.clone())).is_subset(&with_default) {
                self.choices.push(pick);
                continue;
            }
            // The class's one domain choice holds one domain; a second (the cleric's) is the `domain` pool's pick.
            if let Some(second) = self.domain_pool_pick(line.value().trim(), race_id, class_levels, scores) {
                let without = reasons(self, None);
                self.selections.push(second.clone());
                if reasons(self, None).is_subset(&without) {
                    self.report.lines[report_line].to = format!("abilitySelections {} {}", second.pool, second.record_key);
                    continue;
                }
                self.selections.pop();
            }
            self.custom_feat(&line, DOMAIN_NOT_PICKED);
            // The custom feat wrote a new report line; it replaces the pick's own.
            let written = self.report.lines.pop().expect("the custom feat's report line");
            self.report.lines[report_line] = written;
            self.report.warnings.push(format!("{}: the engine does not compute this domain's powers, so it is a custom feat", line.value().trim()));
        }
    }

    /// The Class Features sub-tab's `domain` pool pick labelled `name`, taken at the character's level, when offered.
    fn domain_pool_pick(&self, name: &str, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) -> Option<AbilitySelectionWire> {
        let package = codex::rules_core::sheet_rule_package::package().as_ref().ok()?;
        let option = self.class_feature_options(package, race_id, class_levels, scores).into_iter().find(|option| option.pool == "domain" && option.qualified && option.label == name)?;
        Some(AbilitySelectionWire {
            subtab: SubTab::ClassFeatures.id().to_owned(),
            record_key: option.id.strip_prefix("domain:").unwrap_or(&option.id).to_owned(),
            pool: option.pool,
            level: class_levels.iter().map(|class| class.level).sum(),
            target: None,
        })
    }

    /// Whether the package links `pick` to an option a chooser of the file's race and classes offers.
    fn links(&self, pick: &ChoiceWire) -> bool {
        let chosen = ChosenWire {
            race_id: self.catalog.race(&self.race_name).map(|race| race.id.clone()).unwrap_or_default(),
            class_levels: self.classes.iter().map(|(class_id, level)| ClassLevelWire { class_id: class_id.clone(), level: *level }).collect(),
            ability_scores: AbilitiesWire { strength: 10, dexterity: 10, constitution: 10, intelligence: 10, wisdom: 10, charisma: 10 },
            selected_feats: Vec::new(),
            skill_allocations: Vec::new(),
            equipment_selections: Vec::new(),
            selected_choices: vec![pick.clone()],
            selected_traits: Vec::new(),
            spells_selected: Vec::new(),
            ability_selections: Vec::new(),
        };
        linked_picks(&engine_input(&chosen)).iter().any(|link| link.choice_set_id == pick.choice_set_id)
    }

    /// `TEMPLATESAPPLIED:[NAME:Gear Gnome]` or `TEMPLATE:<name>`: a template the package holds (by its
    /// record's label) is applied by what grants it, and PCGen's own bookkeeping names hold nothing
    /// Codex lacks, so neither is a record. Any other name is a custom feat, as before.
    fn read_template(&mut self, line: &Line, key: &str) {
        let nested = line.tags.first().map(Tag::nested).unwrap_or_default();
        let name = nested.iter().find(|tag| tag.key == "NAME").map_or(line.value(), |tag| tag.value.as_str()).trim().to_owned();
        if self.catalog.starfinder_package().is_none() {
            if name == "Creature with Class Levels" || name.starts_with("Race Bonus Language ~ ") {
                self.note(line, Outcome::Derived, "PCGen's bookkeeping: the race's class levels or language offer");
                return;
            }
            if held_template_labels().contains(&fold(&name)) {
                self.note(line, Outcome::Derived, "a template the rules hold");
                return;
            }
        }
        self.read_by_rule(line, key);
    }

    fn read_by_rule(&mut self, line: &Line, key: &str) {
        match MAPPING.iter().find(|(name, _)| *name == key).map(|(_, rule)| *rule) {
            Some(KeyRule::Setting) => self.note(line, Outcome::Setting, ""),
            Some(KeyRule::Derived(what)) => self.note(line, Outcome::Derived, what),
            Some(KeyRule::Record(_)) => self.custom_feat(line, "Imported from PCGen."),
            Some(KeyRule::Field(_)) | None => {
                if !self.report.unknown_keys.iter().any(|known| known == key) {
                    self.report.unknown_keys.push(key.to_owned());
                }
                self.unmapped(NoteKind::UnknownKey, format!("{key}: kept as a custom feat"));
                self.custom_feat(line, "A PCGen line Codex has no mapping for.");
            }
        }
    }

    fn read_class(&mut self, line: &Line) {
        let level: u8 = line.get("LEVEL").and_then(|level| level.trim().parse().ok()).unwrap_or(0);
        let name = line.value().to_owned();
        if level == 0 {
            self.note(line, Outcome::Derived, "a class held at level 0 grants nothing");
            return;
        }
        match self.catalog.class_id(&name) {
            Some(id) => {
                self.classes.push((id.to_owned(), level));
                if let Some(subclass) = line.get("SUBCLASS").filter(|value| *value != "None" && *value != name) {
                    self.report.warnings.push(format!(
                        "{name} {level}: PCGen's subclass {subclass} is not read; the class's picks are Codex's defaults"
                    ));
                }
                let to = format!("{id} {level}");
                self.mapped(line, &to);
            }
            None => {
                self.report.unmapped_classes.push(format!("{name} {level}"));
                self.unmapped(NoteKind::Class, format!("{name} {level}: kept as a custom feat"));
                self.custom_feat(line, "A class Codex has no record of.");
            }
        }
    }

    fn read_race(&mut self, line: &Line) {
        self.race_name = line.value().to_owned();
        match self.catalog.race(&self.race_name).map(|race| race.id.clone()) {
            Some(id) => self.mapped(line, &id),
            None => {
                self.report.unmapped_race = Some(self.race_name.clone());
                self.unmapped(NoteKind::Race, format!("{}: kept as a custom feat; no racial ability adjustment applied", self.race_name));
                self.custom_feat(line, "A race Codex has no record of; no racial ability adjustment was applied.");
            }
        }
    }

    fn read_stat(&mut self, line: &Line) {
        let target = ABILITY_NAMES.iter().find(|(short, _)| *short == line.value()).map(|(_, long)| *long);
        let score = line.get("SCORE").and_then(|score| score.trim().parse::<i16>().ok());
        match (target, score) {
            (Some(ability), Some(score)) => {
                self.scores.insert(ability, score);
                self.mapped(line, &format!("abilityScores.{ability}"));
            }
            _ => self.custom_feat(line, "A statistic Pathfinder has no such score for."),
        }
    }

    /// `CLASSABILITIESLEVEL:Cleric=2|HITPOINTS:8|…`: the level's hit die result (before Constitution).
    fn read_level_hit_points(&mut self, line: &Line) {
        let (class, level) = line.value().rsplit_once('=').unwrap_or((line.value(), ""));
        let level = level.trim().parse::<u8>().unwrap_or(0);
        let rolled = line.get("HITPOINTS").and_then(|value| value.trim().parse::<u8>().ok());
        self.level_hit_points.push((class.trim().to_owned(), level, rolled));
        self.mapped(line, if rolled.is_some() { "hitPoints.levels" } else { "skill points per level (derived)" });
    }

    /// `ABILITY:Favored Class Bonus|…|KEY:Bonus Hit Point|APPLIEDTO:,,` (one entry per level spent
    /// so) or `KEY:Bonus Skill Point|APPLIEDTO:Diplomacy,Diplomacy` (one skill per rank), PCGen's
    /// `BONUS:HP|CURRENTMAX|1` and `BONUS:SKILLRANK|LIST|1` per entry. True when
    /// the line is one of the two, or a race alternate the engine holds a record of
    /// ([`Self::race_alternate_record`]); any other favored class bonus is a custom feat, as before.
    fn read_favored_class_bonus(&mut self, line: &Line, name: &str) -> bool {
        if line.value() != "Favored Class Bonus" {
            return false;
        }
        let entries: Vec<String> = line.get("APPLIEDTO").unwrap_or_default().split(',').map(|entry| entry.trim().to_owned()).collect();
        // The older saves key them `Bonus Hit Point` / `Bonus Skill Point`, the current data
        // `Favored Class Bonus ~ Hit Point` / `~ Skill Rank`.
        match name {
            "Bonus Hit Point" | "Favored Class Bonus ~ Hit Point" => {
                let levels = i32::try_from(entries.len()).unwrap_or(0);
                self.favored_hit_points += levels;
                self.mapped(line, &format!("custom.grants hit_points +{levels} (favored class bonus)"));
                true
            }
            "Bonus Skill Point" | "Favored Class Bonus ~ Skill Rank" => {
                let ranks: Vec<String> = entries.into_iter().filter(|skill| !skill.is_empty()).collect();
                let to = format!("skillAllocations +1 rank each: {} (favored class bonus)", ranks.join(", "));
                self.favored_skill_ranks.extend(ranks);
                self.mapped(line, &to);
                true
            }
            _ => {
                let Some((class_id, record)) = self.race_alternate_record(line, name) else { return false };
                let copies = entries.len().max(1);
                self.mapped(line, &format!("abilitySelections {FAVORED_BONUS_POOL} {record} x{copies} (race alternate favored class bonus)"));
                self.favored_alternates.push((class_id, record, copies));
                true
            }
        }
    }

    /// The class (`class:paladin`) and the converted race alternate record a favored class bonus line names:
    /// its `TYPE:` names the class (`FavoredClassPaladin`), its `KEY:` the record, by the record's slug
    /// (`Favored Class Bonus ~ Energy Resistance Paladin`) or, in older saves, by its label (`Bonus Energy
    /// Resistance`). None when no record, or more than one, answers.
    fn race_alternate_record(&self, line: &Line, name: &str) -> Option<(String, String)> {
        let class = line
            .tags
            .iter()
            .filter(|tag| tag.key == "TYPE")
            .flat_map(|tag| tag.value.split('.'))
            .find_map(|ty| ty.strip_prefix("FavoredClass").filter(|class| !class.is_empty() && *class != "Bonus"))?;
        let class_id = self.catalog.class_id(class)?.to_owned();
        let package = codex::rules_core::sheet_rule_package::package().as_ref().ok()?;
        let tag = format!("FavoredClass{class}");
        let candidates: Vec<&SheetRule> =
            package.rules.values().filter(|rule| !rule.id.contains('#') && rule.tags.iter().any(|t| t == "FavoredClassBonus") && rule.tags.contains(&tag)).collect();
        let by_slug: BTreeSet<&str> = candidates.iter().map(|rule| split_rule_id(&rule.id).2).filter(|s| *s == slug(name)).collect();
        let slugs = if by_slug.is_empty() {
            candidates.iter().filter(|rule| display_label(rule).eq_ignore_ascii_case(name)).map(|rule| split_rule_id(&rule.id).2).collect()
        } else {
            by_slug
        };
        // One record printed by two books is one record (`SheetRulePackage::find`).
        let [only] = slugs.into_iter().collect::<Vec<_>>()[..] else { return None };
        Some((class_id, package.find("race_trait", only)?.clone()))
    }

    /// The race alternate favored class bonuses are Favored Class picks: one per level spent, at the levels of
    /// their class left after the +1 hit point and +1 skill rank bonuses (`imported`, kept as Custom grants,
    /// the earliest levels), and that class is saved as the favored class when the file saves none. A bonus
    /// past the class's last level is charged to that level and named in a warning.
    fn take_favored_alternates(&mut self, class_levels: &[ClassLevelWire], imported: usize) {
        let alternates = std::mem::take(&mut self.favored_alternates);
        let Some(favored) = alternates.first().map(|(class, _, _)| class.clone()) else { return };
        if !self.choices.iter().any(|choice| choice.choice_set_id == FAVORED_CLASS_CHOICE_ID) {
            self.choices.push(ChoiceWire { choice_set_id: FAVORED_CLASS_CHOICE_ID.to_owned(), selection_id: favored.clone() });
        }
        let mut before = 0u8;
        let mut levels: Vec<u8> = Vec::new();
        for class in class_levels {
            if class.class_id == favored {
                levels.extend((1..=class.level).map(|n| before.saturating_add(n)));
            }
            before = before.saturating_add(class.level);
        }
        let mut open = levels.iter().copied().skip(imported);
        for (class_id, record, copies) in alternates {
            for _ in 0..copies {
                let level = match open.next() {
                    Some(level) if class_id == favored => level,
                    _ => {
                        self.report.warnings.push(format!("favored class bonus {record}: no level of the favored class is left for it; charged to the last"));
                        levels.last().copied().unwrap_or(1)
                    }
                };
                self.selections.push(AbilitySelectionWire {
                    subtab: SubTab::FavoredClass.id().to_owned(),
                    pool: FAVORED_BONUS_POOL.to_owned(),
                    record_key: record.clone(),
                    level,
                    target: None,
                });
            }
        }
    }

    fn read_ability(&mut self, line: &Line) {
        let name = line.get("KEY").unwrap_or(line.value()).to_owned();
        let category = line.get("CATEGORY").unwrap_or_default().to_owned();
        if self.catalog.starfinder_package().is_none() && self.read_favored_class_bonus(line, &name) {
            return;
        }
        // `ABILITY:Favored Class|…|KEY:Skald`: the favored class, saved as the Abilities tab saves it.
        if self.catalog.starfinder_package().is_none()
            && line.value() == "Favored Class"
            && let Some(class_id) = self.catalog.class_id(&name).map(str::to_owned)
        {
            self.choices.retain(|choice| choice.choice_set_id != FAVORED_CLASS_CHOICE_ID);
            self.choices.push(ChoiceWire { choice_set_id: FAVORED_CLASS_CHOICE_ID.to_owned(), selection_id: class_id.clone() });
            self.mapped(line, &format!("selectedChoices {FAVORED_CLASS_CHOICE_ID} {class_id}"));
            return;
        }
        // `Monk ~ Unchained Class`: PCGen holds the unchained class as the core class plus this line.
        if category == "Class"
            && let Some(core) = name.strip_suffix(" ~ Unchained Class")
            && let (Some(core_id), Some(unchained_id)) = (self.catalog.class_id(core), self.catalog.class_id(&format!("Unchained {core}")))
        {
            let (core_id, unchained_id) = (core_id.to_owned(), unchained_id.to_owned());
            self.mapped(line, &format!("{unchained_id} (PCGen's {core} with this line)"));
            self.unchained.push((core_id, unchained_id));
            return;
        }
        if category == "FEAT" {
            let targets = applied_to(line);
            self.read_feat(line, &name, &targets);
            return;
        }
        if self.catalog.starfinder_package().is_some() && (self.read_starfinder_ability(line, &name, &category) || self.read_starfinder_pick(line, &name)) {
            return;
        }
        if let Some(ability) = floating_bonus_ability(&name) {
            self.floating.push(ability);
            self.mapped(line, &format!("abilityScores.{ability} +2"));
            return;
        }
        // PCGen's "none chosen" lines (`Region ~ None`) and its internal lines (`Add Swashbuckler Feat`, whose
        // feats are lines of their own) hold nothing.
        if self.catalog.starfinder_package().is_none() && (name.ends_with(" ~ None") || category == "Internal") {
            self.note(line, Outcome::Derived, "PCGen's none-chosen or internal line; nothing to keep");
            return;
        }
        if self.catalog.starfinder_package().is_none() && line.value() == "GM Awards" && self.read_gm_award(line, &name) {
            return;
        }
        if self.catalog.starfinder_package().is_none() && line.value() == "Region of Origin" {
            self.region_of_origin = Some(name.trim().to_owned());
            self.mapped(line, "bio.biography Region line");
            return;
        }
        if name == "Gnome Knowledge Selection" && self.read_gnome_knowledge(line) {
            return;
        }
        // D-39: a trait line is a selected trait when the engine holds the trait; else a custom feat.
        // The current data keys a trait `Trait ~ <name>`, older saves `<name> ~ Trait`.
        let is_trait = line.tags.iter().any(|tag| tag.key == "TYPE" && tag.value.split('.').next() == Some("Trait"));
        let trait_name = name.strip_prefix("Trait ~ ").or_else(|| name.strip_suffix(" ~ Trait")).unwrap_or(&name);
        if let Some(trait_id) = is_trait.then(|| held_trait_id(trait_name)).flatten() {
            let pick = applied_to(line).first().and_then(|skill| self.catalog.skill_id(skill)).and_then(|skill| trait_skill_pick(&trait_id, skill));
            match pick {
                Some(pick) => {
                    self.mapped(line, &format!("selectedTraits {trait_id}, selectedChoices {} {}", pick.choice_set_id, pick.selection_id));
                    self.choices.push(pick);
                }
                None => self.mapped(line, &format!("selectedTraits {trait_id}")),
            }
            self.traits.push(trait_id);
            return;
        }
        if line.get("TYPE") == Some("VIRTUAL") || line.get("TYPE") == Some("AUTOMATIC") {
            self.note(line, Outcome::Derived, "granted by PCGen's rules");
            return;
        }
        let description = line.get("DESC").unwrap_or("Imported from PCGen.").to_owned();
        let (report_line, feat) = (self.report.lines.len(), self.custom.feats.len());
        self.custom_named_feat(line, &name, &description);
        if category == "Special Ability" && self.catalog.starfinder_package().is_none() && self.custom.feats.len() > feat {
            self.pool_lines.push((name, report_line, feat, applied_to(line)));
        }
    }

    /// `ABILITY:Gnome Racial Knowledge|…|KEY:Gnome Knowledge Selection|APPLIEDTO:Knowledge (Engineering)`: the
    /// Academician racial trait with that skill as its pick. Two gnome traits ask for a Knowledge skill, and
    /// the line names neither: a file that names the other (Explorer) is not read as Academician. False then,
    /// and for another race or another skill: the line stays a custom feat.
    fn read_gnome_knowledge(&mut self, line: &Line) -> bool {
        if self.gnome_explorer || self.catalog.race(&self.race_name).is_none_or(|race| race.id != "race:gnome") {
            return false;
        }
        let Some(skill) = applied_to(line).first().and_then(|skill| self.catalog.skill_id(skill)).filter(|skill| skill.starts_with("skill:knowledge_")) else {
            return false;
        };
        let Some(pick) = offered_skill_pick("race_trait", "gnome_academician", skill) else { return false };
        self.mapped(line, &format!("selectedChoices {RACE_ALTERNATE_TRAIT_CHOICE_ID} Gnome ~ Academician, {} {}", pick.choice_set_id, pick.selection_id));
        self.choices.push(ChoiceWire {
            choice_set_id: RACE_ALTERNATE_TRAIT_CHOICE_ID.to_owned(),
            selection_id: race_alternate_trait_selection_id("Gnome ~ Academician"),
        });
        self.choices.push(pick);
        true
    }

    /// `ABILITY:GM Awards|…|KEY:+1 CON Score Bonus|APPLIEDTO:,`: the Misc sub-tab's `gm_awards` pick, once per time
    /// PCGen took it (each `APPLIEDTO` entry, empty or not, is one time), the entry as the pick's skill where the record
    /// asks for one. `Add Language` is the languages it names: each one the `LANGUAGE` line lacks is added to it and is one
    /// pick with the language as its target; a language already there adds nothing ([`Self::finish`] decides, once every
    /// line is read). False when no package record has the line's name: it stays a custom feat.
    fn read_gm_award(&mut self, line: &Line, name: &str) -> bool {
        let entries: Vec<String> = line.get("APPLIEDTO").unwrap_or_default().split(',').map(|entry| entry.trim().to_owned()).collect();
        let Ok(package) = codex::rules_core::sheet_rule_package::package().as_ref() else { return false };
        // The first record by id with the name: the one the Misc sub-tab offers (it lists one record per name).
        let Some(rule) = package.rules.values().find(|rule| !rule.id.contains('#') && rule.tags.iter().any(|tag| tag == "GM_Award") && display_label(rule) == name)
        else {
            return false;
        };
        if name == "Add Language" {
            self.award_languages.extend(entries.into_iter().filter(|entry| !entry.is_empty()).map(|entry| (rule.id.clone(), entry)));
            self.mapped(line, "bio.languages and abilitySelections misc gm_awards, each language the LANGUAGE line lacks");
            return true;
        }
        let names_a_skill = matches!(&rule.offers, Some(Choice { from: OptionSet::Skills(_), .. }));
        for entry in &entries {
            let target = names_a_skill.then(|| self.catalog.skill_id(entry)).flatten();
            self.gm_awards.push((rule.id.clone(), target));
        }
        self.mapped(line, &format!("abilitySelections misc gm_awards {} x{}", rule.id, entries.len()));
        true
    }

    /// A Starfinder theme, a class's key-ability choice (`Soldier Key Ability ~ DEX`) or an ability
    /// increase (`PC Level 5 Stat Boost ~ CON +2`). False for any other line.
    fn read_starfinder_ability(&mut self, line: &Line, name: &str, category: &str) -> bool {
        if category == "Theme" {
            let Some(id) = self.catalog.theme_id(name).map(str::to_owned) else { return false };
            self.feats.push(id.clone());
            self.mapped(line, &format!("selectedFeats {id} (theme)"));
            return true;
        }
        let Some((left, right)) = name.split_once(" ~ ") else { return false };
        let ability = |word: &str| ABILITY_NAMES.iter().find(|(short, _)| short.eq_ignore_ascii_case(word)).map(|(short, long)| (*short, *long));
        if let Some(class) = left.strip_suffix(" Key Ability") {
            let (Some(class_id), Some((short, _))) = (self.catalog.class_id(class).map(str::to_owned), ability(right.trim())) else { return false };
            self.choices.push(ChoiceWire { choice_set_id: class_id.clone(), selection_id: short.to_owned() });
            self.mapped(line, &format!("selectedChoices {class_id} {short}"));
            return true;
        }
        if left.starts_with("PC Level ") && left.ends_with(" Stat Boost") {
            let mut words = right.split_whitespace();
            let (Some((_, long)), Some(Ok(plus))) = (words.next().and_then(ability), words.next().map(|n| n.trim_start_matches('+').parse::<i16>())) else {
                return false;
            };
            self.increases.push((long, plus));
            self.mapped(line, &format!("abilityScores.{long} +{plus}"));
            return true;
        }
        false
    }

    /// A Starfinder selection line (`PRIMARY FIGHTING STYLE ~ Blitz`; `Opening Volley Choice` keyed
    /// `Choose Combat Feat`) is the pick the app's choices dialog makes: the option record the key
    /// names (alone, or after the line's own name) under the first rule that offers it. False when
    /// no record or no offer matches.
    fn read_starfinder_pick(&mut self, line: &Line, key: &str) -> bool {
        let Some(package) = self.catalog.starfinder_package() else { return false };
        let Some(pick) = starfinder_pick(package, &[slug(key), slug(&format!("{} {key}", line.value()))], &self.choices) else { return false };
        // A repeatable pick (`MULT:YES`) taken n times is one line whose `APPLIEDTO` holds n entries
        // (`APPLIEDTO:,` is two): the save lists the option once per time it was taken.
        let times = match line.get("APPLIEDTO") {
            Some(entries) if package.rule(&pick.selection_id).is_some_and(|rule| rule.repeatable) => entries.split(',').count(),
            _ => 1,
        };
        self.mapped(line, &format!("selectedChoices {} {}{}", pick.choice_set_id, pick.selection_id, if times > 1 { format!(" x{times}") } else { String::new() }));
        for _ in 0..times {
            self.picks.push((pick.clone(), line.clone(), self.report.lines.len() - 1));
            self.choices.push(pick.clone());
        }
        true
    }

    /// A pick the Starfinder engine refuses would refuse the whole character, so picks are undone,
    /// last first, until its verdict is the one it gives without them (the credits the file states
    /// are held after this); each undone line is a custom feat, as before picks were read.
    fn keep_the_picks_the_engine_takes(&mut self, package: &SheetRulePackage, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) {
        let verdict = |this: &Self| starfinder_verdict(package, &engine_input(&this.chosen_so_far(race_id, class_levels, scores)));
        let mut without = self.chosen_so_far(race_id, class_levels, scores);
        without.selected_choices.retain(|choice| !self.picks.iter().any(|(pick, _, _)| pick == choice));
        let unpicked = starfinder_verdict(package, &engine_input(&without));
        for (pick, line, report_line) in std::mem::take(&mut self.picks).into_iter().rev() {
            if verdict(self) == unpicked {
                break;
            }
            self.choices.retain(|choice| *choice != pick);
            let name = line.get("KEY").unwrap_or(line.value()).to_owned();
            self.custom_named_feat(&line, &name, line.get("DESC").unwrap_or("Imported from PCGen."));
            // The custom feat wrote a new report line; it replaces the pick's own.
            let written = self.report.lines.pop().expect("the custom feat's report line");
            self.report.lines[report_line] = written;
            self.report.warnings.push(format!("{name}: the Starfinder engine refuses the pick, so it is a custom feat"));
        }
    }

    /// The older form: `FEAT:Weapon Focus (Longsword)|...`, or a separate `APPLIEDTO`.
    fn read_old_feat(&mut self, line: &Line) {
        let raw = line.value().to_owned();
        let mut targets = applied_to(line);
        let (name, inline) = split_parenthesised(&raw);
        if self.catalog.feat_key(&raw).is_some() {
            self.read_feat(line, &raw, &targets);
        } else {
            targets.extend(inline.map(str::to_owned));
            self.read_feat(line, name, &targets);
        }
    }

    fn read_feat(&mut self, line: &Line, name: &str, targets: &[String]) {
        let Some(key) = self.catalog.feat_key(name).map(str::to_owned) else {
            let description = line.get("DESC").unwrap_or("A feat Codex has no record of.").to_owned();
            self.custom_named_feat(line, name, &description);
            return;
        };
        let Some(contract) = chooser_contract_for_feat(&key) else {
            self.feats.push(key.clone());
            if let Some(picks) = self.offered_skill_picks(&key, targets) {
                let to = picks.iter().map(|pick| format!("{} {}", pick.choice_set_id, pick.selection_id)).collect::<Vec<_>>().join(", ");
                self.choices.extend(picks);
                self.mapped(line, &format!("selectedFeats {key}, selectedChoices {to}"));
                return;
            }
            if !targets.is_empty() {
                self.report.warnings.push(format!("{key}: its target {} has no place to go on this feat", targets.join(", ")));
            }
            self.mapped(line, &format!("selectedFeats {key}"));
            return;
        };
        if targets.is_empty() {
            self.feats.push(key.clone());
        }
        for target in targets {
            self.feats.push(key.clone());
            self.choices.push(ChoiceWire {
                choice_set_id: contract.choice_set_id.to_owned(),
                selection_id: format!("{}{}", contract.selection_prefix, target.trim()),
            });
        }
        self.mapped(line, &format!("selectedFeats {key} {}", targets.join(", ")));
    }

    /// A Pack B feat that offers a skill (`Skill Focus`): each target the file names is the feat's
    /// own pick, keyed as the choices dialog saves it (the offer's id, the skill's slug). `None` when
    /// the feat offers no skill or a target is no skill it offers.
    fn offered_skill_picks(&self, key: &str, targets: &[String]) -> Option<Vec<ChoiceWire>> {
        let package = self.catalog.starfinder_package()?;
        let Some(Choice { id, from: OptionSet::Skills(listed), .. }) = package.rule(key)?.offers.as_ref() else { return None };
        let offered = |skill: &str| listed.is_empty() || listed.iter().any(|named| named == "all" || named == skill);
        let picks: Option<Vec<ChoiceWire>> = targets
            .iter()
            .map(|target| {
                let skill = slug(target);
                (package.find("skill", &skill).is_some() && offered(&skill)).then(|| ChoiceWire { choice_set_id: id.clone(), selection_id: skill })
            })
            .collect();
        picks.filter(|picks| !picks.is_empty())
    }

    fn read_skill(&mut self, line: &Line) {
        let name = line.value().to_owned();
        // A skill bought in two classes is `CLASSBOUGHT:[..]CLASSBOUGHT:[..]` with no `|` between, so the
        // tag splitter keeps both in one value: split that value again into one entry per class.
        let ranks: f32 = line
            .tags
            .iter()
            .filter(|tag| tag.key == "CLASSBOUGHT")
            .flat_map(|tag| tag.value.split("]CLASSBOUGHT:[").map(|part| Tag { key: tag.key.clone(), value: format!("[{}]", part.trim().trim_start_matches('[').trim_end_matches(']')) }).collect::<Vec<_>>())
            .flat_map(|entry| entry.nested())
            .filter(|tag| tag.key == "RANKS")
            .filter_map(|tag| tag.value.trim().parse::<f32>().ok())
            .sum();
        if ranks <= 0.0 {
            self.note(line, Outcome::Derived, "no ranks bought");
            return;
        }
        // A half rank is a 3.5e cross-class rank; Pathfinder has none, so it does not round up.
        let whole = ranks.floor().min(f32::from(u8::MAX)) as u8;
        match self.catalog.skill_id(&name) {
            Some(skill_id) if whole > 0 => {
                let to = format!("{skill_id} {whole}");
                self.skills.push(SkillWire { skill_id, ranks: whole });
                self.mapped(line, &to);
            }
            Some(_) => self.note(line, Outcome::Derived, "a half rank buys nothing in Pathfinder"),
            None => {
                let description = format!("A skill Codex has no record of: {ranks} ranks.");
                self.custom_named_feat(line, &name, &description);
            }
        }
    }

    fn read_spell(&mut self, line: &Line) {
        let name = line.value().to_owned();
        let class = line.get("CLASS").unwrap_or_default();
        // A class Codex holds no record of but casts from a list of its own (a creature's casting
        // class, which its race grants levels in: `Sorcerer/Cleric (Arcane)`).
        let class_id = self.catalog.class_id(class).map(str::to_owned).or_else(|| {
            let id = format!("class:{}", slug(class));
            class_spell_list_entries(&id).is_some().then_some(id)
        });
        let (true, Some(source_class_id)) = (self.catalog.holds_spell(&name), class_id) else {
            let why = if self.catalog.holds_spell(&name) { "no Codex class to cast it" } else { "no Codex record" };
            self.unmapped(NoteKind::Spell, format!("{name} ({class}): {why}; kept as a custom spell"));
            self.custom_spell(line, &name, class);
            return;
        };
        let granted = line
            .tags
            .iter()
            .filter(|tag| tag.key == "SOURCE")
            .flat_map(Tag::nested)
            .any(|tag| tag.key == "TYPE" && tag.value != "CLASS");
        let mode = if granted {
            AcquisitionMode::Granted
        } else if line.get("BOOK").unwrap_or_default().contains("Prepared") {
            AcquisitionMode::Prepared
        } else {
            AcquisitionMode::Known
        };
        let wire = SpellWire { spell_id: name.clone(), source_class_id: source_class_id.clone(), acquisition_mode: mode_name(mode) };
        self.mapped(line, &format!("spellsSelected {name} ({source_class_id})"));
        self.file_spells.push(FileSpell {
            wire,
            class: class.to_owned(),
            level: line.get("SPELLLEVEL").map(str::to_owned),
            book: line.get("BOOK").map(str::to_owned),
            report_line: self.report.lines.len() - 1,
        });
    }

    fn read_item(&mut self, line: &Line) {
        let index = self.next_item;
        self.next_item += 1;
        let name = line.value().to_owned();
        if quantity(line.get("QUANTITY")) == 0 {
            // `decisions.md` SD-d: nothing is held, and the player is told.
            self.report.warnings.push(format!("{name}: 0 copies in the file"));
            self.unmapped(NoteKind::NoCopies, format!("{name}: 0 copies in the file"));
            self.mapped(line, "not held: 0 copies in the file");
            return;
        }
        let places = self.placements.get(index).map_or(&[][..], Vec::as_slice);
        // PCGen's NATURALATTACKS make an item (`Bite (Natural/Primary)`, set in a `Natural-*` entry):
        // the attack is the race's or template's, which the rules hold, not a carried item.
        if name.contains("(Natural/") || places.iter().any(|place| place.word.starts_with("Natural-")) {
            self.note(line, Outcome::Derived, "not held: a natural attack of the race or template");
            return;
        }
        let (base_item, data) = customization(line);
        // Worn: a top-level place that is neither Carried nor Not Carried.
        let places = self.placements.get(index).map_or(&[][..], Vec::as_slice);
        let worn: u32 = places.iter().filter(|place| !matches!(place.word.as_str(), "" | "Carried" | "Not Carried")).map(|place| place.pieces).sum();
        let carried = places.iter().map(|place| place.pieces).sum::<u32>() - worn;
        let Some(item_key) = self.item_key(&name, base_item.as_deref(), &data).map(str::to_owned) else {
            let before = self.custom.equipment.len();
            self.custom_item(line, &name, base_item.as_deref().unwrap_or(&name), &data);
            if self.custom.equipment.len() > before {
                let id = self.custom.equipment[before].id.clone();
                for place in self.placements.get_mut(index).into_iter().flatten() {
                    place.held = Some(Held::Custom(id.clone()));
                }
            }
            return;
        };

        let custom = self.customised(line, &name, base_item.as_deref(), &data, &item_key);
        for place in self.placements.get_mut(index).into_iter().flatten() {
            place.held = Some(Held::Row(self.equipment.len()));
            place.facts = custom.facts.clone();
            // The state is the set's projection, set in `place_copies`.
            self.equipment.push(EquipmentWire {
                item_id: item_key.clone(),
                active_state: CARRIED.to_owned(),
                applied_modifiers: custom.modifiers.clone(),
                eqmods: custom.eqmods.clone(),
            });
        }
        self.mapped(line, &format!("equipmentSelections {item_key}: {worn} worn, {carried} carried"));
    }

    /// A mapped line's customisation under [`CUSTOM_PROPERTIES`]; a property Codex has no field
    /// for is kept as a property line, with a warning naming it (SD-e).
    fn customised(&mut self, line: &Line, name: &str, base_item: Option<&str>, data: &BTreeMap<String, String>, item_key: &str) -> Customised {
        let mut out = Customised::default();
        let mut kept_as_text: Vec<String> = Vec::new();
        let custom_name = data.get("NAME").map_or(name, String::as_str).trim();
        let record_names = [Some(item_key), base_item].into_iter().flatten().map(fold).collect::<Vec<_>>();
        if !custom_name.is_empty() && !record_names.contains(&fold(custom_name)) {
            out.facts.name = Some(custom_name.to_owned());
        }
        let eqmods = ["EQMOD", "ALTEQMOD"].into_iter().filter_map(|field| data.get(field)).flat_map(|mods| mods.split('.'));
        let held = held_qualities(item_key);
        // A resized copy repeats its record's own EQMOD list (Celestial Armor's +3): the record already folds that +N.
        let own = equipment_converted_resolve(item_key, equipment_corpus()).map_or(&[][..], |record| record.eqmod_references.as_slice());
        let in_record = |eqmod: &str| own.iter().any(|part| part == eqmod.split('|').next().unwrap_or(eqmod).trim());
        let mut lightening: Vec<String> = Vec::new();
        let line_weight = line.get("WT").and_then(|wt| wt.trim().parse::<f64>().ok());
        let record_states_line_weight = line_weight
            .zip(record_weight_and_cost(item_key).and_then(|(weight, _)| weight))
            .is_some_and(|(line, record)| (line - record).abs() <= 1e-6);
        for eqmod in eqmods.map(|eqmod| eqmod.trim().replace("&pipe;", "|")).filter(|eqmod| !eqmod.is_empty()) {
            if let Some(die) = eqmod.strip_prefix("_DAMAGE|") {
                out.facts.damage_override.get_or_insert_with(|| die.trim().to_owned());
            } else if let Some(property) = charged_item_property(&eqmod) {
                // Buy Custom has no part for charges or uses per day, so the copy shows them as a property.
                out.facts.properties.push(property);
            } else if eqmod.starts_with("_WEIGHTADD|") && line_weight.is_some() {
                // PCGen's own weight change, already in the line's `WT`, which the copy weighs.
            } else if let Some(modifier) = enhancement_key(&eqmod) {
                if !in_record(&eqmod) && !out.modifiers.contains(&modifier) {
                    out.modifiers.push(modifier);
                }
            } else if let Some(option) = eqmod_option_key(&eqmod) {
                // A material that divides the weight (mithral, darkwood) is also a modifier the
                // engine weighs by: PCGen writes no `WT` for it, and weighs the copy at its share.
                let lighter = lightens(&option);
                // A record already made of it (`Darkwood Buckler`, 2.5 lb, the line's `WT`) is not lightened
                // again: no modifier, and no Buy Custom part, which the app would weigh by too.
                if lighter && record_states_line_weight {
                    continue;
                }
                if lighter && !lightening.contains(&option) {
                    lightening.push(option.clone());
                }
                if !out.eqmods.contains(&option) {
                    out.eqmods.push(option);
                }
                // The option key drops a parameter (`|SPELLNAME[...]`); the line keeps it as text.
                if eqmod.contains('|') {
                    out.facts.properties.push(eqmod);
                }
            } else if !held.contains(&fold(eqmod.rsplit(" ~ ").next().unwrap_or(&eqmod))) && !in_record(&eqmod) {
                // A quality the record already holds (`DISARM` on a heavy flail) is no line of its own (E4.21).
                kept_as_text.push(format!("EQMOD {eqmod}"));
            }
        }
        out.modifiers.extend(lightening);
        out.facts.properties.extend(kept_as_text.iter().cloned());
        if let Some(sprop) = data.get("SPROP") {
            out.facts.properties.extend(sprop.split("; ").map(str::trim).filter(|part| !part.is_empty()).map(str::to_owned));
        }
        if let Some(code) = data.get("SIZE") {
            match SizeCategory::from_base_size_code(code) {
                Some(SizeCategory::Medium) => {}
                Some(size) => out.facts.size = Some(size),
                None => {
                    out.facts.properties.push(format!("SIZE {code}"));
                    kept_as_text.push("SIZE".to_owned());
                }
            }
        }
        for (key, value) in data.iter().filter(|(key, _)| !matches!(key.as_str(), "NAME" | "EQMOD" | "ALTEQMOD" | "SPROP" | "SIZE" | "COSTMOD" | "KEY")) {
            out.facts.properties.push(format!("{key} {value}"));
            kept_as_text.push(key.clone());
        }
        for field in kept_as_text {
            let kind = if field.starts_with("EQMOD ") { NoteKind::Eqmod } else { NoteKind::Property };
            self.unmapped(kind, format!("{name}: {field} kept as text"));
            self.report.warnings.push(format!("{name}: {field} kept as text"));
        }
        // A record the converter cannot resolve states nothing to differ from.
        if let Some((weight, cost)) = record_weight_and_cost(item_key) {
            let differs = |line_value: f64, record: Option<f64>| record.is_none_or(|record| (record - line_value).abs() > 1e-6);
            // PCGen never reads `WT` back: it weighs the record and the line's eqmods. A plain line
            // whose record states a weight is that record (`Amulet of Natural Armor +2|WT:0.02`, record
            // 0, is a stale save); its `WT` fills only a record that states none.
            let customised = line.tags.iter().any(|tag| tag.key == "CUSTOMIZATION");
            if let Some(wt) = line.get("WT").and_then(|wt| wt.trim().parse::<f64>().ok()).filter(|wt| (customised || weight.is_none()) && differs(*wt, weight)) {
                out.facts.weight_override_lbs = Some(wt);
            }
            if let Some(gp) = line.get("COST").and_then(|gp| gp.trim().parse::<f64>().ok()).filter(|gp| differs(*gp, cost)) {
                out.facts.cost_override_copper = Some(gp_to_copper(gp));
            }
        }
        out
    }

    /// The imported set and each stack's pieces, from the places the lines were read into. Every
    /// row's `activeState` becomes the set's projection, the state the app's load keeps.
    fn place_copies(&mut self) -> EquipmentSets {
        let row_keys = copy_keys(self.equipment.iter().map(|row| (row.item_id.as_str(), copy_bonus(&row.applied_modifiers))));
        let mut custom_ordinals: BTreeMap<String, u32> = BTreeMap::new();
        let mut keyed: Vec<(&Placement, CopyKey)> = Vec::new();
        for place in self.placements.iter().flatten() {
            let key = match &place.held {
                Some(Held::Row(row)) => row_keys[*row].clone(),
                Some(Held::Custom(id)) => {
                    let ordinal = custom_ordinals.entry(id.clone()).or_insert(0);
                    *ordinal += 1;
                    CopyKey { item_id: format!("custom:{id}"), bonus: 0, ordinal: *ordinal - 1 }
                }
                None => continue,
            };
            keyed.push((place, key));
        }
        let by_entry: BTreeMap<&str, &CopyKey> = keyed.iter().filter_map(|(place, key)| Some((place.entry.as_deref()?, key))).collect();
        // What each entry holds, in lb, over every entry nested below it.
        let mut contents: BTreeMap<&str, f64> = BTreeMap::new();
        for (place, _) in &keyed {
            let mut parent = place.parent.as_deref();
            while let Some(entry) = parent {
                *contents.entry(entry).or_insert(0.0) += f64::from(place.pieces) * place.weight_lbs;
                parent = keyed.iter().find(|(above, _)| above.entry.as_deref() == Some(entry)).and_then(|(above, _)| above.parent.as_deref());
            }
        }
        // The file states no capacity, so a Create item container holds what the file puts in it.
        for (place, _) in &keyed {
            let (Some(Held::Custom(id)), Some(lbs)) = (&place.held, place.entry.as_deref().and_then(|entry| contents.get(entry))) else { continue };
            if let Some(record) = self.custom.equipment.iter_mut().find(|record| record.id == *id) {
                record.container_capacity_lbs = Some(record.container_capacity_lbs.unwrap_or(0.0).max(*lbs));
            }
        }
        let starfinder = self.catalog.starfinder_package().is_some();
        let mut unknown_words: Vec<String> = Vec::new();
        let mut locations = Vec::new();
        let mut copies = BTreeMap::new();
        for (place, key) in &keyed {
            let location = match &place.parent {
                Some(parent) => by_entry.get(parent.as_str()).map_or(Location::Carried, |container| Location::Inside { container: (*container).clone() }),
                // Starfinder has no Pathfinder body slots: a worn line is Equipped (`decisions.md §8`).
                None if starfinder && !matches!(place.word.as_str(), "Carried" | "Not Carried") => Location::Equipped,
                None => location_word(&place.word).unwrap_or_else(|| {
                    if !unknown_words.contains(&place.word) {
                        unknown_words.push(place.word.clone());
                    }
                    Location::Equipped
                }),
            };
            if location != Location::Carried {
                locations.push(SetEntry { copy: key.clone(), location });
            }
            // PCGen's `QUANTITY` counts bundles; a stack counts pieces (`decisions.md §20`, E1.8).
            let pieces = match place.held {
                Some(Held::Row(_)) => place.pieces.saturating_mul(record_base_quantity(&key.item_id)),
                _ => place.pieces,
            };
            copies.insert(key.map_key(), CopyFacts { quantity: Some(pieces), ..place.facts.clone() });
        }
        for (at, word) in unknown_words.into_iter().enumerate() {
            let text = format!("{word}: a PCGen location Codex has no slot for; read as Equipped");
            self.notes.push((NoteKind::Location, at, text.clone()));
            self.report.warnings.push(text);
        }
        let set = EquipmentSet { name: self.set_name.clone(), locations };
        let states = project(&set, &row_keys);
        for (row, state) in self.equipment.iter_mut().zip(states) {
            row.active_state = format!("{state:?}");
        }
        EquipmentSets { copies, ..EquipmentSets::new(set) }
    }

    /// Records a line the import could not map directly, at the report line being written (file order).
    fn unmapped(&mut self, kind: NoteKind, text: String) {
        self.notes.push((kind, self.report.lines.len(), text));
    }

    /// `## Imported from PCGen (<file>, <date>)`, then each kind's lines once, in file order.
    fn notes_block(&mut self) -> String {
        let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs() / 86_400);
        let mut block = format!("## Imported from PCGen ({}, {})\n", self.report.source_file, iso_date(days));
        self.notes.sort_by_key(|(kind, at, _)| (*kind, *at));
        let mut written: Vec<(NoteKind, &str)> = Vec::new();
        for (kind, _, text) in &self.notes {
            if written.contains(&(*kind, text.as_str())) {
                continue;
            }
            if !written.iter().any(|(seen, _)| seen == kind) {
                block.push_str(&format!("\n### {}\n", kind.heading()));
            }
            block.push_str(&format!("- {text}\n"));
            written.push((*kind, text));
        }
        if written.is_empty() {
            block.push_str("\nEverything in the file was mapped.\n");
        }
        block
    }

    fn read_money(&mut self, line: &Line) {
        match line.value().trim().parse::<f64>() {
            Ok(gold) if gold >= 0.0 => {
                self.money.total_copper = (gold * 100.0).round() as u64;
                let to = format!("money.totalCopper {}", self.money.total_copper);
                self.mapped(line, &to);
            }
            _ => self.custom_feat(line, "A money line Codex could not read as gold pieces."),
        }
    }

    fn bio_field(&mut self, line: &Line, to: &str, field: fn(&mut BioWire) -> &mut String) {
        *field(&mut self.bio) = line.value().trim().to_owned();
        self.mapped(line, to);
    }

    fn mapped(&mut self, line: &Line, to: &str) {
        self.note(line, Outcome::Mapped, to);
    }

    fn note(&mut self, line: &Line, outcome: Outcome, to: &str) {
        self.report.lines.push(ReportLine {
            key: line.key().to_owned(),
            from: short(line.value()),
            outcome,
            to: to.to_owned(),
        });
    }

    fn added(&mut self, to: &str, why: &str) {
        self.report.lines.push(ReportLine { key: String::new(), from: why.to_owned(), outcome: Outcome::Added, to: to.to_owned() });
    }

    fn custom_feat(&mut self, line: &Line, description: &str) {
        let name = if line.value().trim().is_empty() { line.key().to_owned() } else { line.value().trim().to_owned() };
        self.custom_named_feat(line, &name, description);
    }

    fn custom_named_feat(&mut self, line: &Line, name: &str, description: &str) {
        // Q5: every line kept as a custom feat is a Notes line, unless its caller already wrote one.
        if self.notes.last().is_none_or(|(_, at, _)| *at != self.report.lines.len()) {
            self.unmapped(NoteKind::CustomFeat, format!("{name} ({}): kept as a custom feat", line.key()));
        }
        let stats = vec![CustomStat { label: "PCGen key".to_owned(), value: line.key().to_owned() }];
        let record = custom_record("feat", self.custom.feats.len(), name, description, stats);
        self.push_custom(line, record, |custom| &mut custom.feats);
    }

    fn custom_spell(&mut self, line: &Line, name: &str, class: &str) {
        let stats = spell_stats(class, line.get("SPELLLEVEL"), line.get("BOOK"));
        let record = custom_record("spell", self.custom.spells.len(), name, "A spell Codex has no record of.", stats);
        self.push_custom(line, record, |custom| &mut custom.spells);
    }

    /// A line no record maps is a Create item (`decisions.md §7`): weighed and priced per piece from
    /// the line, held at its places by `place_copies`, which also makes it a container when the set
    /// puts anything inside it.
    fn custom_item(&mut self, line: &Line, name: &str, base: &str, data: &BTreeMap<String, String>) {
        let mut stats: Vec<CustomStat> = line
            .get("NOTE")
            .filter(|value| !value.trim().is_empty())
            .map(|value| CustomStat { label: "Note".to_owned(), value: value.to_owned() })
            .into_iter()
            .collect();
        // E4.9: an armour's or shield's `+N` is a bonus the engine reads; a weapon's stays text, since a
        // custom `attack` or `damage` bonus reaches every weapon.
        let mut bonuses: Vec<CustomBonus> = Vec::new();
        for bonus in ["EQMOD", "ALTEQMOD"].into_iter().filter_map(|field| data.get(field)).flat_map(|mods| mods.split('.')).filter_map(own_item_bonus) {
            if !bonuses.contains(&bonus) {
                bonuses.push(bonus);
            }
        }
        // Q2, Q5: the line's customization stays on the Create item as text, and each field is a Notes line.
        for (key, value) in data.iter().filter(|(key, _)| !matches!(key.as_str(), "KEY" | "NAME")).take(MAX_STATS - stats.len()) {
            stats.push(CustomStat { label: key.clone(), value: value.clone() });
            if key.ends_with("EQMOD") && value.split('.').all(|eqmod| own_item_bonus(eqmod).is_some()) {
                continue; // Read as bonuses: the item's own line names them.
            }
            let kind = if key.ends_with("EQMOD") { NoteKind::Eqmod } else { NoteKind::Property };
            self.unmapped(kind, format!("{name}: {key} {value} kept as text"));
        }
        let reason = format!("no Codex record for {base}");
        let mut record = custom_record("equipment", self.custom.equipment.len(), name, &format!("Imported from PCGen: {reason}."), stats);
        record.weight_lbs = amount(line.get("WT"));
        record.price_gp = amount(line.get("COST"));
        let item_line = if bonuses.is_empty() {
            format!("{name}: {reason}")
        } else {
            let read: Vec<String> = bonuses.iter().map(|bonus| format!("{:+} {} to AC", bonus.value, bonus.bonus_type)).collect();
            format!("{name}: not in our books: kept as your own item ({reason}; {})", read.join(", "))
        };
        record.bonuses = bonuses;
        self.report.warnings.push(item_line.clone());
        self.unmapped(NoteKind::Item, item_line);
        self.push_custom(line, record, |custom| &mut custom.equipment);
    }

    fn push_custom(&mut self, line: &Line, record: CustomRecord, list: fn(&mut CustomWire) -> &mut Vec<CustomRecord>) {
        let name = record.name.clone();
        let records = list(&mut self.custom);
        if records.len() < MAX_RECORDS {
            records.push(record);
            self.note(line, Outcome::Custom, &name);
        } else {
            self.report.warnings.push(format!("{name}: past the {MAX_RECORDS} custom records a character holds; only this report lists it"));
            self.note(line, Outcome::Custom, "this report only");
        }
    }

    fn finish(mut self, lines: &[Line]) -> ImportFile {
        let equipment_sets = self.place_copies();
        // An awarded language the LANGUAGE line lacks is a Misc pick; one the line holds adds nothing.
        for (record_key, language) in std::mem::take(&mut self.award_languages) {
            if !self.languages.contains(&language) {
                self.languages.push(language.clone());
                self.gm_awards.push((record_key, Some(language)));
            }
        }
        self.report.game_mode = lines
            .iter()
            .find(|line| line.key() == "GAMEMODE")
            .map(|line| line.value().to_owned())
            .unwrap_or_default();
        let starfinder = self.catalog.starfinder_package();
        if self.report.game_mode != "Pathfinder_RPG" && starfinder.is_none() {
            self.report.warnings.push(format!(
                "This character was made in PCGen's {} game mode. Codex reads it against its Pathfinder 1e records.",
                if self.report.game_mode.is_empty() { "(unnamed)" } else { &self.report.game_mode }
            ));
        }
        let race = self.catalog.race(&self.race_name).cloned();
        let mut ability_scores = self.final_scores(race.as_ref());
        let race_id = race.as_ref().map_or_else(|| format!("race:{}", self.race_name.to_lowercase()), |race| race.id.clone());
        let class_levels = self.class_levels();
        if race.is_none() && starfinder.is_none() {
            self.add_creature_adjustments(&race_id, &class_levels, &mut ability_scores);
        }
        let (source_package_id, game_system) = match starfinder {
            Some(package) => {
                ability_scores = self.starfinder_scores(package, &race_id, &class_levels, ability_scores);
                self.keep_the_picks_the_engine_takes(package, &race_id, &class_levels, &ability_scores);
                (SF_SOURCE_PACKAGE_ID, SF_SOURCE_PACKAGE_ID)
            }
            None => {
                let imported = self.add_favored_class_bonus();
                self.take_favored_alternates(&class_levels, imported);
                self.keep_the_domains_the_engine_takes(&race_id, &class_levels, &ability_scores);
                let level = class_levels.iter().map(|class| class.level).sum::<u8>();
                for (record_key, target) in std::mem::take(&mut self.gm_awards) {
                    self.selections.push(AbilitySelectionWire { subtab: SubTab::Misc.id().to_owned(), pool: "gm_awards".to_owned(), record_key, level, target });
                }
                self.take_the_pool_picks(&race_id, &class_levels, &ability_scores);
                self.add_engine_rows(&class_levels, &race_id);
                self.keep_the_spells_the_engine_takes(&race_id, &class_levels, &ability_scores);
                self.fit_the_fighter_bonus_pick(&race_id, &class_levels, &ability_scores);
                self.fit_the_power_attack_toggle(&race_id, &class_levels, &ability_scores);
                self.keep_the_defaults_the_engine_needs(&race_id, &class_levels, &ability_scores);
                (SOURCE_PACKAGE_ID, PF_GAME_SYSTEM)
            }
        };
        let hit_points = if starfinder.is_none() { self.hit_points(&class_levels) } else { None };
        self.close_biography();
        // The player's notes first, so what the app adds after the import block stays under it.
        let player: String = self.player_notes.iter().map(|(heading, text)| format!("## {heading}\n\n{text}\n\n")).collect();
        self.bio.notes = player + &self.notes_block();

        let display_label = if self.label.trim().is_empty() { "Imported character".to_owned() } else { self.label.trim().to_owned() };
        let mut file = ImportFile {
            display_label,
            game_system: game_system.to_owned(),
            character_input: CharacterInputWire {
                source_package_id: source_package_id.to_owned(),
                chosen: ChosenWire {
                    race_id,
                    class_levels,
                    ability_scores,
                    selected_feats: self.feats,
                    skill_allocations: self.skills,
                    equipment_selections: self.equipment,
                    selected_choices: self.choices,
                    selected_traits: self.traits,
                    spells_selected: self.spells,
                    ability_selections: self.selections,
                },
            },
            bio: self.bio,
            money: self.money,
            custom: self.custom,
            equipment_sets,
            hit_points,
            report: self.report,
        };
        if let Some(package) = starfinder {
            hold_the_files_credits(package, &mut file);
        }
        file
    }

    /// Each level's hit die result as the file states it, in file order, when it states one for every
    /// level of every held class; else none (the sheet's default: the full die, then the average).
    fn hit_points(&mut self, class_levels: &[ClassLevelWire]) -> Option<HitPointsWire> {
        let levels: Vec<HitPointLevelWire> = self
            .level_hit_points
            .iter()
            .filter_map(|(class, _, rolled)| Some(HitPointLevelWire { class_id: self.held_class_of(class, class_levels)?, value: (*rolled)? }))
            .collect();
        let whole = class_levels
            .iter()
            .all(|held| levels.iter().filter(|level| level.class_id == held.class_id).count() == usize::from(held.level));
        if levels.is_empty() {
            return None;
        }
        if !whole || levels.len() != class_levels.iter().map(|held| usize::from(held.level)).sum::<usize>() {
            self.report.warnings.push("the file's hit points per level do not cover every level held, so the sheet uses the default rule".to_owned());
            return None;
        }
        Some(HitPointsWire { levels })
    }

    /// The favored class bonus (Pathfinder CRB Chapter 2): each level's +1 hit point is a
    /// `hit_points` grant, each +1 skill rank is the rank (added to the skill) and a `skill_points`
    /// grant that pays for it, so the skill point pool still balances. A grant holds at most 12
    /// (`custom.json`'s limit), so a larger bonus is several grants. Returns the levels so spent.
    fn add_favored_class_bonus(&mut self) -> usize {
        let ranks = std::mem::take(&mut self.favored_skill_ranks);
        let mut paid = 0;
        for name in &ranks {
            match self.catalog.skill_id(name) {
                Some(skill_id) => {
                    match self.skills.iter_mut().find(|skill| skill.skill_id == skill_id) {
                        Some(skill) => skill.ranks = skill.ranks.saturating_add(1),
                        None => self.skills.push(SkillWire { skill_id, ranks: 1 }),
                    }
                    paid += 1;
                }
                None => self.report.warnings.push(format!("favored class bonus: {name} is a skill Codex has no record of; its rank is not added")),
            }
        }
        let grants = [
            ("hit_points", self.favored_hit_points, "hit point"),
            ("skill_points", paid, "skill rank"),
        ];
        for (target, total, what) in grants {
            let mut left = total;
            while left > 0 {
                let value = left.min(MAX_GRANT_VALUE);
                left -= value;
                let id = format!("favored-class-{}-{}", target.replace('_', "-"), self.custom.grants.len());
                self.custom.grants.push(GrantWire {
                    id,
                    label: "Favored class bonus".to_owned(),
                    target: target.to_owned(),
                    value,
                    reason: format!("PCGen's favored class bonus: +1 {what} per level spent so ({total} in all)"),
                });
            }
        }
        usize::try_from(self.favored_hit_points.max(0) + paid).unwrap_or(0)
    }

    /// PCGen saves the score before the race's adjustment; Codex saves it after, as Create does.
    fn final_scores(&mut self, race: Option<&super::catalog::RaceEntry>) -> AbilitiesWire {
        for (_, ability) in ABILITY_NAMES {
            if !self.scores.contains_key(ability) {
                self.report.warnings.push(format!("the file states no {ability}; it reads as 10"));
            }
        }
        let mut floating = self.floating.clone();
        // A Human's first +2 is saved as `choice:human_ability_bonus` (`add_engine_rows`), which the
        // engine adds itself, so the score is saved before it, as Create saves it.
        if race.is_some_and(|race| race.id == "race:human") && !floating.is_empty() {
            floating.remove(0);
        }
        let score = |ability: &str| -> i16 {
            let base = self.scores.get(ability).copied().unwrap_or(10);
            let adjustment = race.and_then(|race| race.adjustments.get(ability).copied()).unwrap_or(0);
            let chosen = floating.iter().filter(|chosen| **chosen == ability).count() as i16 * 2;
            base + adjustment + chosen
        };
        let scores = AbilitiesWire {
            strength: score("strength"),
            dexterity: score("dexterity"),
            constitution: score("constitution"),
            intelligence: score("intelligence"),
            wisdom: score("wisdom"),
            charisma: score("charisma"),
        };
        if race.is_some_and(|race| race.floating_bonus_points > 0) && self.floating.is_empty() {
            self.report.warnings.push(format!("{}'s +2 to one ability is not stated in the file, so it is not applied", self.race_name));
        }
        scores
    }

    /// Starfinder's final scores (`decisions.md §8`): PCGen's `STAT` score is the score before the
    /// race and the theme, so the engine's own race and theme rows (`sf_abilities`, over a level-1
    /// build with no point buy) are added to it, then each increase the file states, as PCGen applied it.
    fn starfinder_scores(&mut self, package: &SheetRulePackage, race_id: &str, class_levels: &[ClassLevelWire], file: AbilitiesWire) -> AbilitiesWire {
        let theme = self.feats.iter().find(|id| package.rule(id).is_some_and(|rule| rule.pool == "theme")).cloned();
        let build = SfBuild {
            chassis: SfChassisBuild {
                classes: class_levels.first().map(|class| (class.class_id.clone(), 1)).into_iter().collect(),
                race: race_id.to_owned(),
                ability_scores: [10; 6],
                key_ability_choice: None,
            },
            theme,
            armor: None,
            picks: Vec::new(),
            skill_ranks: BTreeMap::new(),
            choices: BTreeMap::new(),
        };
        let adjustment = match sf_abilities::compute(package, &build, &SfAbilityBuild::default()) {
            Ok(scores) => scores.finals().map(|score| (score - 10) as i16),
            Err(refusal) => {
                self.report.warnings.push(format!("the race and theme ability adjustments are not applied: {}", refusal.message));
                [0; 6]
            }
        };
        let mut scores = [file.strength, file.dexterity, file.constitution, file.intelligence, file.wisdom, file.charisma];
        for (index, (_, long)) in ABILITY_NAMES.iter().enumerate() {
            scores[index] += adjustment[index] + self.increases.iter().filter(|(ability, _)| ability == long).map(|(_, plus)| plus).sum::<i16>();
        }
        let [strength, dexterity, constitution, intelligence, wisdom, charisma] = scores;
        AbilitiesWire { strength, dexterity, constitution, intelligence, wisdom, charisma }
    }

    /// A class Codex holds is the class; a file with none keeps its first class's name, so the
    /// engine's refusal names what it could not compute rather than an empty character.
    fn class_levels(&mut self) -> Vec<ClassLevelWire> {
        let mut levels: Vec<ClassLevelWire> = Vec::new();
        for (class_id, level) in &self.classes {
            let class_id = &self.held_class_id(class_id);
            match levels.iter_mut().find(|held| held.class_id == *class_id) {
                Some(held) => held.level = held.level.saturating_add(*level),
                None => levels.push(ClassLevelWire { class_id: class_id.clone(), level: *level }),
            }
        }
        if levels.is_empty() {
            let name = self.report.unmapped_classes.first().cloned().unwrap_or_else(|| "none".to_owned());
            let (class, level) = name.rsplit_once(' ').unwrap_or((name.as_str(), "1"));
            levels.push(ClassLevelWire {
                class_id: format!("class:{}", super::catalog::slug(class)),
                level: level.parse().unwrap_or(1),
            });
        }
        levels
    }

    /// Adds each class's default picks and the Fighter's bonus-feat row; the default spells wait
    /// until the file's own spells are in ([`Self::keep_the_defaults_the_engine_needs`]).
    fn add_engine_rows(&mut self, class_levels: &[ClassLevelWire], race_id: &str) {
        for class in class_levels {
            let slug = class.class_id.strip_prefix("class:").unwrap_or(&class.class_id);
            let (choices, spells) = canonical_seeds_for(slug, class.level);
            for choice in choices {
                // The file's own domain picks (`DOMAIN` lines) take the default's place.
                if choice.choice_set_id.ends_with("_domain") && self.choices.iter().any(|held| held.choice_set_id == choice.choice_set_id) {
                    continue;
                }
                let to = format!("{} {} (default pick)", choice.choice_set_id, choice.selection_id);
                // A seed naming a plain feat (the Monk's Dodge) is checked against the feat list.
                let grants_a_feat = choice.selection_id.starts_with("feat:") && !choice.selection_id.contains(":weapon:");
                let feat = (grants_a_feat && !feat_identity::holds(&self.feats, &choice.selection_id)).then(|| choice.selection_id.clone());
                self.feats.extend(feat.clone());
                let choice = ChoiceWire { choice_set_id: choice.choice_set_id, selection_id: choice.selection_id };
                self.choices.push(choice.clone());
                self.defaults.push(DefaultRow { choice: Some(choice), feat, spell: None, report: vec![to] });
            }
            self.default_spells.extend(spells.into_iter().map(|spell| SpellWire {
                spell_id: spell.spell_id,
                source_class_id: spell.source_class_id,
                acquisition_mode: mode_name(spell.acquisition_mode),
            }));
        }
        if class_levels.iter().any(|class| class.class_id == "class:fighter") {
            self.choices.retain(|choice| choice.choice_set_id != FIGHTER_BONUS_CHOICE);
            let choice = ChoiceWire { choice_set_id: FIGHTER_BONUS_CHOICE.to_owned(), selection_id: FIGHTER_BONUS_SELECTION.to_owned() };
            self.choices.push(choice.clone());
            let mut report = vec![format!("{FIGHTER_BONUS_CHOICE} {FIGHTER_BONUS_SELECTION}")];
            // The bonus feat that slot picks is Weapon Focus; a non-Fighter is given none.
            let feat = (!feat_identity::holds(&self.feats, WEAPON_FOCUS_FEAT)).then(|| WEAPON_FOCUS_FEAT.to_owned());
            if let Some(feat) = &feat {
                self.feats.push(feat.clone());
                report.push(format!("selectedFeats {feat}"));
            }
            self.defaults.push(DefaultRow { choice: Some(choice), feat, spell: None, report });
        }
        if let (true, Some(ability)) = (race_id == "race:human", self.floating.first().copied()) {
            self.choices.push(ChoiceWire { choice_set_id: "choice:human_ability_bonus".to_owned(), selection_id: format!("ability:{ability}") });
        }
        self.equipment.push(EquipmentWire { item_id: POWER_ATTACK_ROW.to_owned(), active_state: CARRIED.to_owned(), applied_modifiers: Vec::new(), eqmods: Vec::new() });
        self.added(&format!("equipmentSelections {POWER_ATTACK_ROW}"), ENGINE_ROW_WHY);
    }

    /// The fighter's bonus-feat pick names the weapon of a Weapon Focus the file holds
    /// ([`fighter_bonus_selections`]) when the engine computes the character no worse with it than
    /// with the longsword it is given; else the longsword stays.
    fn fit_the_fighter_bonus_pick(&mut self, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) {
        let Some(at) = self.choices.iter().position(|choice| choice.choice_set_id == FIGHTER_BONUS_CHOICE) else { return };
        let reasons = |this: &Self| blocking_reasons(&engine_input(&this.chosen_so_far(race_id, class_levels, scores)));
        let given = reasons(self);
        for selection in fighter_bonus_selections(&self.choices) {
            let before = std::mem::replace(&mut self.choices[at].selection_id, selection.clone());
            if reasons(self).is_subset(&given) {
                for row in self.defaults.iter_mut().filter(|row| row.choice.as_ref().is_some_and(|choice| choice.choice_set_id == FIGHTER_BONUS_CHOICE)) {
                    row.choice = Some(self.choices[at].clone());
                    row.report[0] = format!("{FIGHTER_BONUS_CHOICE} {selection}");
                }
                return;
            }
            self.choices[at].selection_id = before;
        }
    }

    /// The Power Attack toggle is on when the file holds Power Attack as a temporary bonus and the
    /// engine computes the character no worse with it on; else it stays off.
    fn fit_the_power_attack_toggle(&mut self, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) {
        let Some(at) = self.equipment.iter().position(|row| row.item_id == POWER_ATTACK_ROW).filter(|_| self.power_attack_on) else { return };
        let reasons = |this: &Self| blocking_reasons(&engine_input(&this.chosen_so_far(race_id, class_levels, scores)));
        let off = reasons(self);
        self.equipment[at].active_state = WORN.to_owned();
        if !reasons(self).is_subset(&off) {
            self.equipment[at].active_state = CARRIED.to_owned();
        }
    }

    /// The default spells go in after the file's own, then every default row is tried away, last
    /// first: a row the character computes as well without (no blocking reason it does not
    /// already have) is not added, so the import holds no pick the file does not hold unless the
    /// engine refuses the character without it. Each kept row writes its `Added` report lines.
    fn keep_the_defaults_the_engine_needs(&mut self, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) {
        for spell in std::mem::take(&mut self.default_spells) {
            if !self.spells.contains(&spell) {
                let report = vec![format!("spellsSelected {} ({})", spell.spell_id, spell.acquisition_mode)];
                self.spells.push(spell.clone());
                self.defaults.push(DefaultRow { choice: None, feat: None, spell: Some(spell), report });
            }
        }
        if self.defaults.is_empty() {
            return;
        }
        let reasons = |this: &Self| blocking_reasons(&engine_input(&this.chosen_so_far(race_id, class_levels, scores)));
        let mut kept = Vec::new();
        let mut with = reasons(self);
        for row in std::mem::take(&mut self.defaults).into_iter().rev() {
            let held = (self.choices.clone(), self.feats.clone(), self.spells.clone());
            // The row's own entries were pushed after the file's, so the last equal one is the row's.
            if let Some(at) = row.choice.as_ref().and_then(|choice| self.choices.iter().rposition(|held| held == choice)) {
                self.choices.remove(at);
            }
            if let Some(at) = row.feat.as_ref().and_then(|feat| self.feats.iter().rposition(|held| held == feat)) {
                self.feats.remove(at);
            }
            if let Some(at) = row.spell.as_ref().and_then(|spell| self.spells.iter().rposition(|held| held == spell)) {
                self.spells.remove(at);
            }
            let without = reasons(self);
            if without.is_subset(&with) {
                with = without;
                continue;
            }
            (self.choices, self.feats, self.spells) = held;
            kept.push(row);
        }
        for to in kept.into_iter().rev().flat_map(|row| row.report) {
            self.added(&to, ENGINE_ROW_WHY);
        }
    }

    /// Adds the file's spells one at a time, known before prepared. The engine's class lists are
    /// narrower than PCGen's (a Paladin's holds no Ultimate Combat spell), and one refused spell
    /// refuses the whole character, so a spell that brings a new refusal becomes a custom spell.
    fn keep_the_spells_the_engine_takes(&mut self, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) {
        let mut file_spells = std::mem::take(&mut self.file_spells);
        for spell in &mut file_spells {
            spell.wire.source_class_id = self.held_class_id(&spell.wire.source_class_id);
        }
        file_spells.sort_by_key(|spell| spell.wire.acquisition_mode != "Known");
        let refusals = |this: &Self| -> usize {
            let input = engine_input(&this.chosen_so_far(race_id, class_levels, scores));
            build_pilot_headless_receipt(&input)
                .computation
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.claim_blocking && diagnostic.id.starts_with("class_spell."))
                .count()
        };
        let before = refusals(self);
        for spell in file_spells {
            if self.spells.contains(&spell.wire) {
                continue;
            }
            self.spells.push(spell.wire.clone());
            if refusals(self) <= before {
                continue;
            }
            self.spells.pop();
            let name = spell.wire.spell_id.clone();
            let text = format!("{name}: Codex's {} spell list does not take it, so it is a custom spell", spell.class);
            self.notes.push((NoteKind::Spell, spell.report_line, text.clone()));
            self.report.warnings.push(text);
            let stats = spell_stats(&spell.class, spell.level.as_deref(), spell.book.as_deref());
            let record = custom_record("spell", self.custom.spells.len(), &name, "A spell Codex's class list does not take yet.", stats);
            if self.custom.spells.len() < MAX_RECORDS {
                self.custom.spells.push(record);
            }
            let line = &mut self.report.lines[spell.report_line];
            line.outcome = Outcome::Custom;
            line.to = name;
        }
    }

    fn chosen_so_far(&self, race_id: &str, class_levels: &[ClassLevelWire], scores: &AbilitiesWire) -> ChosenWire {
        ChosenWire {
            race_id: race_id.to_owned(),
            class_levels: class_levels.to_vec(),
            ability_scores: scores.clone(),
            selected_feats: self.feats.clone(),
            skill_allocations: self.skills.clone(),
            equipment_selections: self.equipment.clone(),
            selected_choices: self.choices.clone(),
            selected_traits: self.traits.clone(),
            spells_selected: self.spells.clone(),
            ability_selections: self.selections.clone(),
        }
    }

    /// The bio's languages and biography, written last because many lines feed each: the
    /// biography's paragraphs, then its short facts, one `Label: value` line each.
    fn close_biography(&mut self) {
        for language in &self.languages {
            if !language.is_empty() && !self.bio.languages.contains(language) {
                self.bio.languages.push(language.clone());
            }
        }
        if let Some(region) = self.region_of_origin.take()
            && !self.biography.iter().any(|(key, _)| key == "REGION")
        {
            self.biography.push(("REGION".to_owned(), region));
        }
        let (text, facts): (Vec<_>, Vec<_>) = self.biography.iter().partition(|(key, _)| key == "CHARACTERBIO" || key == "CHARACTERDESC");
        let facts = facts.iter().map(|(key, value)| format!("{}: {value}", bio_label(key))).collect::<Vec<_>>().join("\n");
        let paragraphs = text.iter().map(|(_, value)| value.clone()).chain((!facts.is_empty()).then_some(facts));
        self.bio.biography = paragraphs.collect::<Vec<_>>().join("\n\n");
    }
}

/// The Starfinder build and carried loadout of `input`: the table of the app's Starfinder adapter
/// (`sf_adapter.rs` `build_from_input`, retyped here because the sidecar does not link the app).
pub fn starfinder_build(package: &SheetRulePackage, input: &CharacterInput) -> (SfBuild, SfLoadout) {
    let chosen = &input.chosen;
    let classes: Vec<(String, u8)> = chosen.class_levels.iter().map(|class| (class.class_id.clone(), class.level)).collect();
    let scores = &chosen.ability_scores;
    let ability_scores = [scores.strength, scores.dexterity, scores.constitution, scores.intelligence, scores.wisdom, scores.charisma].map(i64::from);
    let mut key_ability_choice = None;
    let mut choices: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut credits_adjustment = 0_i64;
    let mut priced = Vec::new();
    for choice in &chosen.selected_choices {
        if choice.choice_set_id == SF_CREDITS_CHOICE {
            credits_adjustment += choice.selection_id.parse::<i64>().unwrap_or(0);
        } else if choice.choice_set_id == sf_loadout::PRICED_ITEM_CHOICE {
            priced.extend(sf_loadout::parse_priced(&choice.selection_id));
        } else if classes.iter().any(|(class, _)| *class == choice.choice_set_id) {
            key_ability_choice = match choice.selection_id.as_str() {
                "STR" => Some(Ability::Str),
                "DEX" => Some(Ability::Dex),
                "CON" => Some(Ability::Con),
                "INT" => Some(Ability::Int),
                "WIS" => Some(Ability::Wis),
                "CHA" => Some(Ability::Cha),
                _ => key_ability_choice,
            };
        } else {
            choices.entry(choice.choice_set_id.clone()).or_default().push(choice.selection_id.clone());
        }
    }
    let (themes, mut picks): (Vec<String>, Vec<String>) =
        chosen.selected_feats.iter().cloned().partition(|id| package.rule(id).is_some_and(|rule| rule.pool == "theme"));
    let is_armor = |id: &str| package.rule(id).is_some_and(|rule| rule.tags.iter().any(|tag| tag == "ARMOR"));
    let mut armor = None;
    let mut carried: Vec<(String, u32)> = Vec::new();
    let mut applied = Vec::new();
    for selection in chosen.equipment_selections.iter().filter(|selection| selection.active_state != ActiveState::Absent) {
        applied.extend(selection.applied_modifiers.iter().cloned());
        let worn = selection.active_state == ActiveState::EquippedActive;
        if worn && armor.is_none() && is_armor(&selection.item_id) {
            armor = Some(selection.item_id.clone());
            continue;
        }
        if worn && !picks.contains(&selection.item_id) {
            picks.push(selection.item_id.clone());
        }
        match carried.iter_mut().find(|(id, _)| *id == selection.item_id) {
            Some((_, quantity)) => *quantity += 1,
            None => carried.push((selection.item_id.clone(), 1)),
        }
    }
    let build = SfBuild {
        chassis: SfChassisBuild { classes, race: chosen.race_id.clone(), ability_scores, key_ability_choice },
        theme: themes.into_iter().next(),
        armor,
        picks,
        skill_ranks: chosen.skill_allocations.iter().map(|skill| (skill.skill_id.clone(), i64::from(skill.ranks))).collect(),
        choices,
    };
    (build, SfLoadout { starting_credits: None, carried, applied, credits_adjustment, priced })
}

/// The Starfinder engine's verdict on `input`: every total the app's Starfinder sheet computes
/// (`sf_adapter.rs` `compute_sheet`: chassis, defense, skills, spells, carried, attacks), or the
/// first refusal by its id and message. The sheet's printed lines are the app's and not run here.
pub fn starfinder_verdict(package: &SheetRulePackage, input: &CharacterInput) -> Result<(), String> {
    let refused = |refusal: sf_chassis::SfChassisRefusal| format!("{}: {}", refusal.id, refusal.message);
    let (build, loadout) = starfinder_build(package, input);
    let (build, _) = sf_abilities::with_item_bonuses(package, &build);
    let mut chassis = sf_chassis::compute(package, &build.chassis).map_err(refused)?;
    let held = sf_defense::held(package, &build).map_err(refused)?;
    sf_chassis::fold_held(package, &mut chassis, &held);
    sf_defense::compute_with(package, &build, &held).map_err(refused)?;
    sf_skills::compute_with(package, &build, &held).map_err(refused)?;
    sf_spells::compute_with(package, &build, &held).map_err(refused)?;
    sf_loadout::compute(package, &build, &loadout).map_err(refused)?;
    sf_attack::compute_with(package, &held, &chassis.base_attack_bonus, &loadout.carried);
    Ok(())
}

/// A Starfinder character's credits are what its file says it has left (`MONEY`), not the level's
/// wealth less the gear's prices (`sf_loadout`): the difference is the app's credits row, the one
/// the Market writes ([`SF_CREDITS_CHOICE`]).
fn hold_the_files_credits(package: &SheetRulePackage, file: &mut ImportFile) {
    price_what_no_record_prices(package, file);
    let left = i64::try_from(file.money.total_copper / 100).unwrap_or(i64::MAX);
    let (build, mut loadout) = starfinder_build(package, &character_input_of(file));
    // Any amount that clears the budget check; the row is then what makes the remainder `left`.
    loadout.credits_adjustment = i64::MAX / 4;
    let Ok(carried) = sf_loadout::compute(package, &build, &loadout) else { return };
    let adjustment = left - (carried.starting_credits.total - carried.credits_spent.total);
    if adjustment != 0 {
        file.character_input.chosen.selected_choices.push(ChoiceWire { choice_set_id: SF_CREDITS_CHOICE.to_owned(), selection_id: adjustment.to_string() });
        file.report.lines.push(ReportLine {
            key: String::new(),
            from: format!("the file's {left} credits left"),
            outcome: Outcome::Added,
            to: format!("selectedChoices {SF_CREDITS_CHOICE} {adjustment}"),
        });
    }
}

/// What the file's gear cost that no held record prices, as the app's credits spent rows
/// ([`sf_loadout::PRICED_ITEM_CHOICE`]): a Create item's own price (`COST`) times its pieces, and a
/// record's price for each piece of a stack past the one its selection counts.
// shortcut: the rows hold the import's credits and do not follow a later edit of the item or stack in the app; upgrade when the SF engine reads Create items and stack pieces itself.
fn price_what_no_record_prices(package: &SheetRulePackage, file: &mut ImportFile) {
    let chosen = &file.character_input.chosen;
    let keys = copy_keys(chosen.equipment_selections.iter().map(|row| (row.item_id.as_str(), copy_bonus(&row.applied_modifiers))));
    let pieces = |key: &CopyKey| file.equipment_sets.copies.get(&key.map_key()).and_then(|facts| facts.quantity).unwrap_or(1);
    let mut rows: Vec<(String, f64)> = Vec::new();
    for (row, key) in chosen.equipment_selections.iter().zip(&keys) {
        let more = pieces(key).saturating_sub(1);
        let Some(rule) = package.rule(&row.item_id).filter(|_| more > 0 && row.active_state != "Absent") else { continue };
        let Ok(each) = sf_loadout::price(rule) else { continue };
        rows.push((format!("{} × {more} more", rule.label), each as f64 * f64::from(more)));
    }
    for (map_key, facts) in &file.equipment_sets.copies {
        let Some(id) = map_key.split('|').next().and_then(|item| item.strip_prefix("custom:")) else { continue };
        let Some(record) = file.custom.equipment.iter().find(|record| record.id == id) else { continue };
        let (Some(each), count) = (record.price_gp, facts.quantity.unwrap_or(1)) else { continue };
        rows.push((format!("{} × {count}", record.name), each * f64::from(count)));
    }
    for (label, credits) in rows {
        let credits = credits.round() as i64;
        if credits == 0 {
            continue;
        }
        file.character_input.chosen.selected_choices.push(ChoiceWire { choice_set_id: sf_loadout::PRICED_ITEM_CHOICE.to_owned(), selection_id: format!("{credits}{}{label}", sf_loadout::PRICED_ITEM_SEPARATOR) });
        file.report.lines.push(ReportLine {
            key: String::new(),
            from: format!("{label}: {credits} credits no record prices"),
            outcome: Outcome::Added,
            to: format!("selectedChoices {} {credits}", sf_loadout::PRICED_ITEM_CHOICE),
        });
    }
}

/// The engine's input for an import, as the app's `character_input_from_dto` reads the wire.
pub fn character_input_of(file: &ImportFile) -> CharacterInput {
    let mut input = engine_input(&file.character_input.chosen);
    input.source_package_id = file.character_input.source_package_id.clone();
    input
}

fn spell_stats(class: &str, level: Option<&str>, book: Option<&str>) -> Vec<CustomStat> {
    [("Class", Some(class)), ("Level", level), ("Book", book)]
        .into_iter()
        .filter_map(|(label, value)| {
            let value = value.filter(|value| !value.trim().is_empty())?;
            Some(CustomStat { label: label.to_owned(), value: value.to_owned() })
        })
        .collect()
}

/// The engine's own input for `chosen`, as `character_input_from_dto` builds it in the app.
fn engine_input(chosen: &ChosenWire) -> CharacterInput {
    CharacterInput {
        case_id: None,
        source_package_id: SOURCE_PACKAGE_ID.to_owned(),
        chosen: ChosenCharacterState {
            race_id: chosen.race_id.clone(),
            class_levels: chosen.class_levels.iter().map(|class| CharacterClassLevel { class_id: class.class_id.clone(), level: class.level }).collect(),
            ability_scores: AbilityScores {
                strength: chosen.ability_scores.strength,
                dexterity: chosen.ability_scores.dexterity,
                constitution: chosen.ability_scores.constitution,
                intelligence: chosen.ability_scores.intelligence,
                wisdom: chosen.ability_scores.wisdom,
                charisma: chosen.ability_scores.charisma,
            },
            selected_feats: chosen.selected_feats.clone(),
            skill_allocations: chosen.skill_allocations.iter().map(|skill| SkillAllocation { skill_id: skill.skill_id.clone(), ranks: skill.ranks }).collect(),
            equipment_selections: chosen
                .equipment_selections
                .iter()
                .map(|row| {
                    let active_state = match row.active_state.as_str() {
                        WORN => ActiveState::EquippedActive,
                        "Absent" => ActiveState::Absent,
                        _ => ActiveState::SelectedInactive,
                    };
                    EquipmentSelection {
                        item_id: row.item_id.clone(),
                        equipped_or_active: active_state == ActiveState::EquippedActive,
                        active_state,
                        applied_modifiers: row.applied_modifiers.clone(),
                    }
                })
                .collect(),
            selected_choices: chosen
                .selected_choices
                .iter()
                .map(|choice| SelectedChoice { choice_set_id: choice.choice_set_id.clone(), selection_id: choice.selection_id.clone() })
                .collect(),
            selected_traits: chosen.selected_traits.clone(),
            spells_selected: chosen
                .spells_selected
                .iter()
                .map(|spell| SpellSelection {
                    spell_id: spell.spell_id.clone(),
                    source_class_id: spell.source_class_id.clone(),
                    acquisition_mode: match spell.acquisition_mode.as_str() {
                        "Prepared" => AcquisitionMode::Prepared,
                        "Granted" => AcquisitionMode::Granted,
                        _ => AcquisitionMode::Known,
                    },
                })
                .collect(),
            class_ability_activations: Vec::new(),
            ability_selections: chosen
                .ability_selections
                .iter()
                .map(|pick| AbilitySelection {
                    subtab: pick.subtab.clone(),
                    pool: pick.pool.clone(),
                    record_key: pick.record_key.clone(),
                    level: pick.level,
                    target: pick.target.clone(),
                })
                .collect(),
        },
        selection_provenance: Vec::new(),
    }
}

/// Whether a `TEMPBONUS` line's value is Power Attack taken as a temporary bonus
/// (`FEAT=Power Attack (Two-Handed)`).
pub fn power_attack_bonus(value: &str) -> bool {
    value.strip_prefix("FEAT=").is_some_and(|feat| feat == "Power Attack" || feat.starts_with("Power Attack ("))
}

/// The fighter bonus-feat selections that name a Weapon Focus the file holds, in file order
/// (`feat:weapon_focus:` and the target as the Weapon Focus pick saves it).
pub fn fighter_bonus_selections(choices: &[ChoiceWire]) -> Vec<String> {
    let Some(contract) = chooser_contract_for_feat(WEAPON_FOCUS_FEAT) else { return Vec::new() };
    choices.iter().filter(|choice| choice.choice_set_id == contract.choice_set_id).map(|choice| format!("{WEAPON_FOCUS_FEAT}:{}", choice.selection_id)).collect()
}

/// Why the app would refuse to save `input` (`resolve_unified_pilot_snapshot` in `pf1_adapter.rs`):
/// every blocking diagnostic but the two posture ones, which the corpus pillars decide, and those
/// pillars' unmet conditions, read against the import's own corpus.
pub fn blocking_reasons(input: &CharacterInput) -> BTreeSet<String> {
    let receipt = build_pilot_headless_receipt(input);
    let mut reasons: BTreeSet<String> = receipt
        .computation
        .diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic.claim_blocking && diagnostic.id != "combat.baseline_unsupported" && diagnostic.id != "skill.selected_modifier.unsupported"
        })
        .map(|diagnostic| diagnostic.id.clone())
        .collect();
    reasons.extend(compute_combat_baseline_from_corpus(&receipt.computation, input, equipment_corpus()).err().into_iter().flatten());
    reasons.extend(compute_selected_skill_modifiers_from_corpus(&receipt.computation, input, equipment_corpus()).err().into_iter().flatten());
    reasons
}

/// The `selected_traits` id of the trait `name` when the engine computes it with no pick: a row of
/// one of `trait_effects`'s tables. A trait whose bonus needs the player's pick (a skill of a
/// choice) is not one: the file does not carry the pick.
/// A name's words, lower-cased and sorted: `Staggered Mercy` and `Mercy (Staggered)` are one name.
fn name_words(name: &str) -> Vec<String> {
    let mut words: Vec<String> = name.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_lowercase).collect();
    words.sort();
    words
}

/// The skill pick a trait line's `APPLIEDTO` names, keyed as the engine reads it: a hand-table
/// choice trait's `trait_choice:<id>`, else the converted record's own skill offer. `None` when the
/// trait offers no such skill.
fn trait_skill_pick(trait_id: &str, skill: String) -> Option<ChoiceWire> {
    use codex::rules_core::trait_effects as t;
    let table = t::SKILL_CHOICE_TRAIT_BONUSES.iter().find(|row| row.trait_id == trait_id).map(|row| row.skill_options.to_vec());
    let family = t::FAMILY_CHOICE_TRAIT_BONUSES.iter().find(|row| row.trait_id == trait_id).map(|row| t::family_choice_skill_options(row));
    if let Some(options) = table.or(family) {
        return options.iter().any(|option| *option == skill).then(|| ChoiceWire { choice_set_id: t::trait_skill_choice_id(trait_id), selection_id: skill });
    }
    offered_skill_pick("trait", trait_id.rsplit(':').next()?, skill)
}

/// The pick of `skill` under the skill offer of the converted record `kind`/`slug`. `None` when the
/// record offers no such skill.
fn offered_skill_pick(kind: &str, slug: &str, skill: String) -> Option<ChoiceWire> {
    let package = codex::rules_core::sheet_rule_package::package().as_ref().ok()?;
    let rule = package.find(kind, slug)?;
    let Choice { id, from: OptionSet::Skills(listed), .. } = package.rule(rule)?.offers.as_ref()? else { return None };
    let bare = skill.strip_prefix("skill:").unwrap_or(&skill);
    (listed.is_empty() || listed.iter().any(|named| named == "all" || named == bare)).then(|| ChoiceWire { choice_set_id: id.clone(), selection_id: skill.clone() })
}

/// The folded labels of the package's template records.
fn held_template_labels() -> &'static BTreeSet<String> {
    static LABELS: OnceLock<BTreeSet<String>> = OnceLock::new();
    LABELS.get_or_init(|| {
        codex::rules_core::sheet_rule_package::package()
            .as_ref()
            .map(|package| package.rules_of_kind("template").filter(|rule| !rule.id.contains('#')).flat_map(|rule| [fold(&rule.label), fold(&display_label(rule))]).collect())
            .unwrap_or_default()
    })
}

/// `Special Ability ~ Charged Item / 10 Maximum|CHARGES[10]` and `Special Ability ~ Uses per Day / 2|CHARGES[2]`:
/// the copy's property line, `Charges: 10` or `Uses per day: 2`.
fn charged_item_property(eqmod: &str) -> Option<String> {
    let (key, rest) = eqmod.split_once('|')?;
    let label = if key.contains("Charged Item") {
        "Charges"
    } else if key.contains("Uses per Day") {
        "Uses per day"
    } else {
        return None;
    };
    let rest = rest.replace("&lbracket;", "[").replace("&rbracket;", "]");
    let charges = rest.strip_prefix("CHARGES[")?.split(']').next()?.trim().to_owned();
    (!charges.is_empty()).then(|| format!("{label}: {charges}"))
}

fn held_trait_id(name: &str) -> Option<String> {
    use codex::rules_core::trait_effects as t;
    let id = format!("trait:trait_{}", slug(name));
    let held = [
        t::FLAT_SKILL_TRAIT_BONUSES.iter().map(|row| row.trait_id).collect::<Vec<_>>(),
        t::SAVE_TRAIT_BONUSES.iter().map(|row| row.trait_id).collect(),
        t::INITIATIVE_TRAIT_BONUSES.iter().map(|row| row.trait_id).collect(),
        t::CONCENTRATION_TRAIT_BONUSES.iter().map(|row| row.trait_id).collect(),
        t::ABILITY_DIFF_SKILL_TRAIT_BONUSES.iter().map(|row| row.trait_id).collect(),
        t::SITUATIONAL_SKILL_TRAIT_BONUSES.iter().map(|row| row.trait_id).collect(),
        t::CASTER_LEVEL_SKILL_TRAIT_BONUSES.iter().map(|row| row.trait_id).collect(),
    ];
    // A trait the Traits sub-tab offers (a converted `trait` record) is held too: the app saves it the same way.
    let offered = || codex::rules_core::sheet_rule_package::package().as_ref().is_ok_and(|package| package.find("trait", &format!("trait_{}", slug(name))).is_some());
    (held.iter().flatten().any(|held| *held == id) || offered()).then_some(id)
}

fn custom_record(kind: &str, index: usize, name: &str, description: &str, stats: Vec<CustomStat>) -> CustomRecord {
    CustomRecord {
        id: format!("pcg-{kind}-{}", index + 1),
        name: clipped(name, MAX_NAME),
        description: clipped(description, MAX_DESCRIPTION),
        stats: stats
            .into_iter()
            .map(|stat| CustomStat { label: clipped(&stat.label, MAX_STAT_TEXT), value: clipped(&stat.value, MAX_STAT_TEXT) })
            .collect(),
        weight_lbs: None,
        price_gp: None,
        container_capacity_lbs: None,
        bonuses: Vec::new(),
    }
}

fn clipped(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    text.chars().take(limit - 1).chain(std::iter::once('…')).collect()
}

fn short(text: &str) -> String {
    clipped(text.trim(), 200)
}

/// Days since 1970-01-01 as `YYYY-MM-DD` (the proleptic Gregorian calendar, Hinnant's civil_from_days).
fn iso_date(days: u64) -> String {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// A `QUANTITY` as whole pieces; `0` is zero (SD-d), an absent or unreadable one is 1.
fn quantity(value: Option<&str>) -> u32 {
    value
        .and_then(|value| value.trim().parse::<f64>().ok())
        .map_or(1, |value| value.round().clamp(0.0, f64::from(u32::MAX)) as u32)
}

/// A line's `WT` or `COST`: a number, 0 or more (`custom.json` refuses any other).
fn amount(value: Option<&str>) -> Option<f64> {
    value.and_then(|value| value.trim().parse::<f64>().ok()).filter(|value| value.is_finite() && *value >= 0.0)
}

/// The record's own weight (lb) and price (gp) for one piece, from the settled record the engine
/// resolves `item_key` to; `None` when no record resolves.
/// The settled equipment corpus the engine weighs a copy by, read once.
pub fn equipment_corpus() -> &'static SourcePackageContent<'static> {
    static CORPUS: OnceLock<SourcePackageContent<'static>> = OnceLock::new();
    CORPUS.get_or_init(|| {
        let dirs = corpus_book_dirs(&runtime_repo_root().join("data/corpus"));
        let ids: Vec<String> = dirs.iter().map(|dir| dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()).collect();
        let roots: Vec<BookCorpusRoot<'_>> = ids.iter().zip(&dirs).map(|(book_id, dir)| BookCorpusRoot { book_id, dir: dir.as_path() }).collect();
        load_equipment_corpus(&roots)
    })
}

/// The pieces one bundle of `item_key` holds, as the engine divides by (`encumbrance::copy_bundles`):
/// the record's `base_quantity`, else its stand-in's, else 1 (also for a key the corpus lacks).
pub fn record_base_quantity(item_key: &str) -> u32 {
    let corpus = equipment_corpus();
    let Some(record) = equipment_converted_resolve(item_key, corpus) else { return 1 };
    record.base_quantity.or_else(|| stand_in_record(record, corpus).and_then(|base| base.base_quantity)).unwrap_or(1).max(1)
}

fn record_weight_and_cost(item_key: &str) -> Option<(Option<f64>, Option<f64>)> {
    let corpus = equipment_corpus();
    let record = equipment_converted_resolve(item_key, corpus)?;
    // A derived record stating neither reads the record it is made from, as the engine weighs it.
    let base = stand_in_record(record, corpus);
    let (weight, cost) = record.weight_and_cost();
    Some((weight.or_else(|| base.and_then(|base| base.weight_lbs)), cost.or_else(|| base.and_then(|base| base.cost_gp))))
}

/// The qualities a record, or the record it is made from, already holds, folded by their last
/// word: `Special Quality ~ Disarm` → `disarm` (the eqmod code PCGen writes, `DISARM`).
fn held_qualities(item_key: &str) -> Vec<String> {
    let corpus = equipment_corpus();
    let Some(record) = equipment_converted_resolve(item_key, corpus) else {
        return Vec::new();
    };
    [Some(record), stand_in_record(record, corpus)]
        .into_iter()
        .flatten()
        .flat_map(|record| &record.eqmod_references)
        .map(|reference| fold(reference.rsplit(" ~ ").next().unwrap_or(reference)))
        .collect()
}

/// Whether `material` (a Buy Custom material key) divides an item's weight (`BONUS:EQM|WEIGHTDIV`).
fn lightens(material: &str) -> bool {
    material.starts_with("Material ~ ")
        && equipment_converted_resolve(material, equipment_corpus()).and_then(|record| record.weight_divisor).is_some_and(|divisor| divisor > 1.0)
}

/// A line's `CUSTOMIZATION`: its `BASEITEM` and its `DATA` fields.
fn customization(line: &Line) -> (Option<String>, BTreeMap<String, String>) {
    let customization = line.tags.iter().find(|tag| tag.key == "CUSTOMIZATION").map(Tag::nested).unwrap_or_default();
    let base_item = customization.iter().find(|tag| tag.key == "BASEITEM").map(|tag| tag.value.clone());
    let data = customization.iter().find(|tag| tag.key == "DATA").map(|tag| data_fields(&tag.value)).unwrap_or_default();
    (base_item, data)
}

/// The `+N` a row's modifiers give its copy key, as the engine reads it (`encumbrance::copy_bonus`).
fn copy_bonus(modifiers: &[String]) -> u8 {
    (1..=10u8)
        .filter(|n| [Enhanceable::Armor, Enhanceable::Shield, Enhanceable::Weapon].iter().any(|kind| modifiers.contains(&kind.modifier_key(*n))))
        .max()
        .unwrap_or(0)
}

/// A top-level location word: Carried, Not Carried, Equipped, or a [`PCGEN_SLOTS`] row.
fn location_word(word: &str) -> Option<Location> {
    match word {
        "Carried" => Some(Location::Carried),
        "Not Carried" => Some(Location::NotCarried),
        "Equipped" => Some(Location::Equipped),
        _ => PCGEN_SLOTS.iter().find(|(name, _)| name.eq_ignore_ascii_case(word)).map(|(_, slot)| match slot {
            BodySlot::None => Location::Equipped,
            slot => Location::Slot { slot: *slot },
        }),
    }
}

fn applied_to(line: &Line) -> Vec<String> {
    line.get("APPLIEDTO")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|target| !target.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `Weapon Focus (Longsword)` is `Weapon Focus` and `Longsword`. A name with no such tail is itself.
fn split_parenthesised(raw: &str) -> (&str, Option<&str>) {
    match raw.trim().strip_suffix(')').and_then(|body| body.split_once(" (")) {
        Some((name, inner)) => (name, Some(inner)),
        None => (raw.trim(), None),
    }
}

/// `+2 Strength`, PCGen's key for the Human, Half-Elf and Half-Orc floating bonus.
fn floating_bonus_ability(key: &str) -> Option<&'static str> {
    let ability = key.strip_prefix("+2 ")?.trim().to_lowercase();
    ABILITY_NAMES.iter().map(|(_, long)| *long).find(|long| *long == ability)
}

/// `NAME=x$KEY=y$EQMOD=A.B` into its fields.
fn data_fields(data: &str) -> BTreeMap<String, String> {
    data.split('$')
        .filter_map(|field| field.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

/// A `+N` eqmod as the key `attach_equipment_modifier` takes: PCGen's `PLUS1W`, or the key itself
/// as newer files write it (`Special Ability ~ +1 ~ Weapon`).
/// An own item's `+N` armour or shield eqmod as the `ac` bonus of that type (E4.9); `None` for any
/// other eqmod, a weapon's `+N` included.
fn own_item_bonus(eqmod: &str) -> Option<CustomBonus> {
    let key = enhancement_key(eqmod.trim())?;
    let (value, kind) = key.strip_prefix("Special Ability ~ +")?.split_once(" ~ ")?;
    let value = value.parse().ok().filter(|_| matches!(kind, "Armor" | "Shield"))?;
    Some(CustomBonus { target: "ac".to_owned(), bonus_type: kind.to_owned(), value })
}

fn enhancement_key(eqmod: &str) -> Option<String> {
    let is_key = (1..=5u8).any(|n| [Enhanceable::Armor, Enhanceable::Shield, Enhanceable::Weapon].iter().any(|kind| kind.modifier_key(n) == eqmod));
    if is_key {
        return Some(eqmod.to_owned());
    }
    let rest = eqmod.strip_prefix("PLUS")?;
    let mut chars = rest.chars();
    let bonus = chars.next()?.to_digit(10).filter(|bonus| (1..=5).contains(bonus))?;
    let kind = match chars.as_str() {
        "W" => "Weapon",
        "A" => "Armor",
        "S" => "Shield",
        _ => return None,
    };
    Some(format!("Special Ability ~ +{bonus} ~ {kind}"))
}

fn mode_name(mode: AcquisitionMode) -> String {
    match mode {
        AcquisitionMode::Known => "Known",
        AcquisitionMode::Prepared => "Prepared",
        AcquisitionMode::Granted => "Granted",
    }
    .to_owned()
}

fn alignment_name(code: &str) -> String {
    match code.trim() {
        "LG" => "Lawful Good",
        "NG" => "Neutral Good",
        "CG" => "Chaotic Good",
        "LN" => "Lawful Neutral",
        "TN" | "NN" | "N" => "Neutral",
        "CN" => "Chaotic Neutral",
        "LE" => "Lawful Evil",
        "NE" => "Neutral Evil",
        "CE" => "Chaotic Evil",
        other => other,
    }
    .to_owned()
}

const DOMAIN_NOT_PICKED: &str = "A domain Codex cannot pick for this class.";

/// The short personal facts PCGen keeps; each is a `Label: value` line of the biography.
const BIOGRAPHY_FACTS: [&str; 15] = [
    "EXPERIENCE", "HANDED", "SKINCOLOR", "HAIRSTYLE", "LOCATION", "CITY", "BIRTHDAY", "BIRTHPLACE", "PERSONALITYTRAIT1", "PERSONALITYTRAIT2",
    "SPEECHPATTERN", "PHOBIAS", "INTERESTS", "CATCHPHRASE", "REGION",
];

fn bio_label(key: &str) -> &'static str {
    match key {
        "CHARACTERCOMP" => "Companions",
        "CHARACTERASSET" => "Assets",
        "CHARACTERMAGIC" => "Magic items",
        "CHARACTERDMNOTES" => "GM notes",
        "EXPERIENCE" => "Experience",
        "HANDED" => "Handed",
        "SKINCOLOR" => "Skin",
        "HAIRSTYLE" => "Hair style",
        "LOCATION" => "Location",
        "CITY" => "City",
        "BIRTHDAY" => "Birthday",
        "BIRTHPLACE" => "Birthplace",
        "PERSONALITYTRAIT1" | "PERSONALITYTRAIT2" => "Personality",
        "SPEECHPATTERN" => "Speech",
        "PHOBIAS" => "Phobias",
        "INTERESTS" => "Interests",
        "CATCHPHRASE" => "Catch phrase",
        "REGION" => "Region",
        _ => "Note",
    }
}

#[cfg(test)]
mod custom_record_name_tests {
    /// Q-E1.7-7 (`decisions.md §2.5`): a player-made item's name is not cut at 120 characters.
    #[test]
    fn custom_record_keeps_a_150_character_name_whole() {
        let name: String = "Long custom item name ".repeat(7).chars().take(150).collect();
        assert_eq!(name.chars().count(), 150);
        let record = super::custom_record("equipment", 0, &name, "", Vec::new());
        assert_eq!(record.name, name, "the whole name, {} of 150 characters", record.name.chars().count());
    }
}

#[cfg(test)]
mod iso_date_tests {
    #[test]
    fn iso_date_reads_known_days() {
        assert_eq!(super::iso_date(0), "1970-01-01");
        assert_eq!(super::iso_date(11_016), "2000-02-29");
        assert_eq!(super::iso_date(20_774), "2026-11-17");
    }
}
