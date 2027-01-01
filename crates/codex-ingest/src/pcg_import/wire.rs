//! The JSON `pcg_import` writes. `displayLabel` and `characterInput` are the file `import_character`
//! reads, field for field; serde ignores the rest there. `bio`, `money` and `custom` are the shapes of
//! the character's own `bio.json`, `money.json` and `custom.json`, `equipmentSets` is the character's
//! `equipment_sets.json` (one stack per placement of an `EQUIPNAME` line), and `report` is shown to the player.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportFile {
    pub display_label: String,
    /// The rule system the character is saved under: `"pf1"`, or `GameSystem::Starfinder1e.id()`
    /// for a file of PCGen's `Starfinder` game mode (`decisions.md §8`).
    pub game_system: String,
    pub character_input: CharacterInputWire,
    pub bio: BioWire,
    pub money: MoneyWire,
    pub custom: CustomWire,
    pub equipment_sets: codex::saved_character::equipment_sets::EquipmentSets,
    /// The character's `hit_points.json`: each level's hit die result as the file states it
    /// (`CLASSABILITIESLEVEL` `HITPOINTS`), when it states one for every level of every class.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hit_points: Option<HitPointsWire>,
    pub report: Report,
}

/// `hit_points.json` (`CharacterHitPointsDto`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HitPointsWire {
    pub levels: Vec<HitPointLevelWire>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HitPointLevelWire {
    pub class_id: String,
    pub value: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterInputWire {
    pub source_package_id: String,
    pub chosen: ChosenWire,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChosenWire {
    pub race_id: String,
    pub class_levels: Vec<ClassLevelWire>,
    pub ability_scores: AbilitiesWire,
    pub selected_feats: Vec<String>,
    pub skill_allocations: Vec<SkillWire>,
    pub equipment_selections: Vec<EquipmentWire>,
    pub selected_choices: Vec<ChoiceWire>,
    pub selected_traits: Vec<String>,
    pub spells_selected: Vec<SpellWire>,
    /// The picks of the Abilities tab (a rogue talent, a mercy), as the app saves them
    /// (`character_hub.rs` `AbilitySelectionDto`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ability_selections: Vec<AbilitySelectionWire>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilitySelectionWire {
    /// The sub-tab id (`class_features`).
    pub subtab: String,
    pub pool: String,
    /// The converted record's id (`book:kind:slug`).
    pub record_key: String,
    /// The character level the pick is taken at.
    pub level: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassLevelWire {
    pub class_id: String,
    pub level: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilitiesWire {
    pub strength: i16,
    pub dexterity: i16,
    pub constitution: i16,
    pub intelligence: i16,
    pub wisdom: i16,
    pub charisma: i16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillWire {
    pub skill_id: String,
    pub ranks: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentWire {
    pub item_id: String,
    /// `EquippedActive` (worn or wielded), `SelectedInactive` (carried), or `Absent`.
    pub active_state: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied_modifiers: Vec<String>,
    /// The Buy Custom option keys (materials, masterwork, special abilities) the line's eqmods
    /// are (`equipment_sets::eqmod_option_key`); applying them to the copy is the app's (E4.1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eqmods: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceWire {
    pub choice_set_id: String,
    pub selection_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellWire {
    pub spell_id: String,
    pub source_class_id: String,
    /// `Known`, `Prepared` or `Granted`.
    pub acquisition_mode: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BioWire {
    pub player_name: String,
    pub alignment: String,
    pub deity: String,
    pub sex: String,
    pub age: String,
    pub height: String,
    pub weight: String,
    pub hair: String,
    pub eyes: String,
    /// The file's `LANGUAGE` tags, in file order, once each.
    #[serde(default)]
    pub languages: Vec<String>,
    /// The file's biography and description, then its short facts, one `Label: value` line each.
    #[serde(default)]
    pub biography: String,
    /// The Notes block (`decisions.md §7`): every line the import could not map directly, once.
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoneyWire {
    pub total_copper: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomWire {
    /// `custom.json`'s grants (`CustomGrantDto`): the favored class bonus's hit points and skill
    /// points, which the sheet adds to its hit point total and its skill point pool.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grants: Vec<GrantWire>,
    pub feats: Vec<CustomRecord>,
    pub equipment: Vec<CustomRecord>,
    pub spells: Vec<CustomRecord>,
}

/// `custom.json`'s grant (`CustomGrantDto`): `target` is `hit_points` or `skill_points`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantWire {
    pub id: String,
    pub label: String,
    pub target: String,
    pub value: i32,
    pub reason: String,
}

/// `custom.json`'s record (`CustomRecordDto`). An equipment record is a Create item (SD-41 §25): the
/// three amounts are the line's `WT` and `COST` per piece and, for a container, its capacity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomRecord {
    pub id: String,
    pub name: String,
    pub description: String,
    pub stats: Vec<CustomStat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_lbs: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_gp: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container_capacity_lbs: Option<f64>,
    /// The numbers the engine reads off a worn custom item (`CustomBonusDto`): an own armour's or
    /// shield's `+N` (E4.9). Left out: a text record, as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bonuses: Vec<CustomBonus>,
}

/// One number a custom item states (`character_custom.rs` `CustomBonusDto`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomBonus {
    pub target: String,
    pub bonus_type: String,
    pub value: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomStat {
    pub label: String,
    pub value: String,
}

/// What became of one line of the file, or of one row the importer had to add.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    /// Read into a character field; `to` names it.
    Mapped,
    /// Codex holds no such thing, so it is a custom record, listed and printed but not computed from.
    Custom,
    /// Codex works this out from class and race, so the file's own number is not read.
    Derived,
    /// How PCGen was set up. It says nothing about the character.
    Setting,
    /// In no line of the file: a row the rules engine needs for this character to compute.
    Added,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportLine {
    pub key: String,
    pub from: String,
    pub outcome: Outcome,
    pub to: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub source_file: String,
    pub game_mode: String,
    /// Keys the mapping table has no row for. Each such line is a custom record.
    pub unknown_keys: Vec<String>,
    /// Classes with no Codex record. An import of nothing but these does not compute.
    pub unmapped_classes: Vec<String>,
    /// The file's race, when Codex has no record of it. Such an import does not compute either.
    pub unmapped_race: Option<String>,
    pub warnings: Vec<String>,
    pub lines: Vec<ReportLine>,
}
