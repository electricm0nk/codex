//! Custom: the GM's grants and house-rule records for one character, saved as `custom.json` beside
//! the character (the same sidecar precedent as `hit_points.json` and `bio.json`).
//!
//! Two kinds of entry, honestly different:
//!
//! * **Grants** change numbers. An ability grant (`ability:wisdom`, +1) is applied to the saved
//!   ability score itself, the same place a racial adjustment already lives, so AC, saves, attacks,
//!   skills and hit points all follow from the engine; no second, display-only "twin" is kept.
//!   Editing or removing a grant applies only the difference. `hit_points` and `skill_points`
//!   grants are read by the sheet (the hit point total and the skill point pool), and a skill save
//!   past the pool is refused. `feat_budget` and `ability_pool:<sub-tab>` grants raise a count's
//!   maximum; the engine's budget still polices it. A `spells_known:<class>:<spell level>` grant is
//!   saved on the character as a choice the engine's known-spell rule reads, the way an ability
//!   grant is saved on the score.
//! * **Records** are things the rules corpus does not have: a custom feat, piece of equipment,
//!   spell or magic device, each a name, a description and free-form stat lines. They are listed on
//!   the sheet and printed.
//! * **Custom equipment** may also state typed `bonuses` and a body `slot`. Worn, it applies
//!   ([`WornItemBonuses`]) and holds its slot against stock items too; carried, it adds nothing. An
//!   ability bonus goes in at the score on the copy of the input the sheet computes from, never the
//!   saved one, so what the score drives follows from the engine. Its other numbers move the totals
//!   the engine returned, by the same stacking rule as the `Var` fold.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::character_ledger::{ledger_after_custom_change_at_root, write_character_ledger_at_root, AdmittedRecordDto, OverrideFlag};
use crate::character_hub::{
    adjust_character_money_at_root, load_character_money_at_root, worn_stock_slots, CharacterMoneyDto, CreateCharacterResponse, DiagnosticDto, PriceMode, ExplanationDto, LoadSavedCharacterResponse, ResolvedEquipmentEffectDto,
    SkillAllocationDto, WeaponFeatEffectDto,
};
use codex::rules_core::body_slots::{slot_conflict, BodySlot};
use codex::rules_core::character_input::{AbilityScores, ActiveState, CharacterInput, SelectedChoice};
use codex::rules_core::pilot_compute::GRANTED_SPELLS_KNOWN_CHOICE_ID;
use codex::rules_core::pilot_view_model::PilotSnapshot;
use codex::rules_core::pilot_compute::ArmorClassPart;
use codex::rules_core::pilot_compute::feat_skill_bonus_sheet_rules::{FeatSkillBonuses, FeatSkillNotFolded};
use codex::rules_core::equipment_effects::{bonus_always_counts, worn_item_stated_bonuses, WornItemStatedBonuses, NOT_AGAINST_TOUCH};
use codex::rules_core::source_content::SourcePackageContent;
use codex::rules_core::skill_allocation::SHEET_SKILL_IDS;
use codex::saved_character::equipment_sets::CopyKey;
use codex::saved_character::local_store::SavedCharacterStore;

const CUSTOM_FILE_NAME: &str = "custom.json";
const MAX_ENTRIES: usize = 200;
/// Q-E1.7-7 (`decisions.md §2.5`): a player-made item keeps its whole name; the sheet wraps it.
const MAX_NAME: usize = 400;
const MAX_DESCRIPTION: usize = 10_000;
const MAX_STATS: usize = 40;
const MAX_STAT_TEXT: usize = 400;
const MAX_GRANT_VALUE: i32 = 12;
const ABILITIES: [&str; 6] = ["strength", "dexterity", "constitution", "intelligence", "wisdom", "charisma"];
const SAVES: [&str; 3] = ["fortitude", "reflex", "will"];
/// The sheet's three skill rows that name no subtype, so they are not in `SHEET_SKILL_IDS`.
const SHEET_FAMILY_SKILLS: [&str; 3] = ["craft", "perform", "profession"];
const FLAT_TARGETS: [&str; 8] = ["attack", "damage", "ac", "speed", "initiative", "hit_points", "cmb", "cmd"];
const MAX_BONUS_VALUE: i32 = 100;
const UNTYPED: &str = "Untyped";
/// The engine's words for a bonus's type (`SheetRule` `BonusType.name`), and `Untyped`.
const BONUS_TYPES: [&str; 18] = [
    UNTYPED, "Alchemical", "Armor", "Circumstance", "Competence", "Deflection", "Dodge", "Enhancement", "Insight", "Luck",
    "Morale", "NaturalArmor", "Profane", "Racial", "Resistance", "Sacred", "Shield", "Size",
];
/// What a touch attack ignores. An enhancement bonus to AC is one on armor or a shield.
/// The prefix naming a custom item to `set_equipment_active_state`, as `list_held_equipment` lists it.
pub(crate) const CUSTOM_ITEM_PREFIX: &str = "custom:";

/// One number the GM changed: `target` is `ability:<name>`, `hit_points`, `skill_points`, `feat_budget` (more
/// feats), `ability_pool:<sub-tab>` (more picks on an Abilities sub-tab) or `spells_known:<class>:<spell
/// level>` (more spells known).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomGrantDto {
    pub id: String,
    pub label: String,
    pub target: String,
    pub value: i32,
    /// Why (the quest, the god, the house rule), shown with the grant.
    #[serde(default)]
    pub reason: String,
}

/// One line of a custom record's stats ("Damage" / "1d8").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomStatDto {
    pub label: String,
    pub value: String,
}

/// One number a custom item states. `target` is a name in [`bonus_target_is_known`]; `bonus_type` is
/// one of [`BONUS_TYPES`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomBonusDto {
    pub target: String,
    pub bonus_type: String,
    pub value: i32,
}

/// A custom feat, item, spell or device: a raw object the GM gives stats and a description. Custom
/// equipment may also state `bonuses` and a `slot`, and is `worn`, carried or `left_behind`; a record with none of
/// the three is saved as the text record it always was.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomRecordDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub stats: Vec<CustomStatDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bonuses: Vec<CustomBonusDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot: Option<BodySlot>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub worn: bool,
    /// Owned and not on the character: on the ground, at an inn. Never with `worn`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub left_behind: bool,
    /// SD-41 `decisions.md §25`, custom equipment only: what it weighs, counted while carried
    /// (`compute_encumbrance`'s `extra`). Left out: it weighs nothing, as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_lbs: Option<f64>,
    /// What it cost when created, in gp; above 0 it was deducted then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_gp: Option<f64>,
    /// Set: the item is a container holding this many lb (`containers::container_loads`' `created`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container_capacity_lbs: Option<f64>,
}

/// What the GM lets this character do without qualifying. Each flag is read by the command that
/// enforces the rule it names; off, which is the default, that command refuses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Overrides {
    pub feats_without_prerequisites: bool,
    pub weapons_without_proficiency: bool,
    pub spells_outside_class_list: bool,
    pub armor_without_proficiency: bool,
    pub ignore_slot_limits: bool,
    pub ignore_alignment_restrictions: bool,
    pub ignore_encumbrance: bool,
    /// SD-41 `decisions.md §32` (b): no container is flagged over its capacity (the screen and the
    /// print read it off the load response; the load figure stays the engine's).
    pub ignore_container_capacity: bool,
    /// An Abilities sub-tab pick is admitted although its prerequisites are unmet (`abilities::add_ability_selection_at_root`).
    pub abilities_without_prerequisites: bool,
    /// SD-43 House Rule (`decisions.md §11`): the off-hand weapon's two-weapon attack row takes no
    /// off-hand penalty (`pilot_compute::two_weapon_attack_penalties`), only the primary hand's.
    pub ambidextrous: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterCustomDto {
    #[serde(default)]
    pub grants: Vec<CustomGrantDto>,
    #[serde(default)]
    pub feats: Vec<CustomRecordDto>,
    #[serde(default)]
    pub equipment: Vec<CustomRecordDto>,
    #[serde(default)]
    pub spells: Vec<CustomRecordDto>,
    #[serde(default)]
    pub devices: Vec<CustomRecordDto>,
    /// Brief 2 E2: the conditions the character is under (`"Shaken"`), shown on the sheet's
    /// Conditions box (`Normal` when empty). `#[serde(default)]` so a `custom.json` saved before
    /// this field existed loads with none.
    #[serde(default)]
    pub conditions: Vec<String>,
    /// `#[serde(default)]`: a `custom.json` saved before this field existed has every flag off.
    #[serde(default)]
    pub overrides: Overrides,
    /// SD-43 E2.4 (`decisions.md §8`, §30 Q-2.2): the GM's own rest and recovery words; set, they
    /// print instead of the rest table's rows on the Bio page and the Biography tab. Left out: the
    /// table prints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest_text: Option<String>,
    /// SD-43 House Rule (`decisions.md §11`): how a level gained after the first takes its hit points.
    /// Left out (a new character): the rules' default, the die's average rounded up, nothing stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp_method: Option<HpMethod>,
}

/// The seven level-up hit point methods (intake item 3). Level 1 always takes the full die (Q-3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HpMethod {
    UserRolled,
    Random,
    RandomHalfFloor,
    Average,
    AverageRoundUp,
    Maximum,
    Percentage,
}

impl HpMethod {
    /// The die result (before Constitution) a level gained under this method takes on a `die`.
    /// `entry` is the player's roll (User Rolled) or percentage of the die maximum (Percentage);
    /// `roll` rolls the die, called only by the two Random methods. Q-3.2: Average and Percentage
    /// round down, Percentage never below 1.
    pub fn level_up_result(self, die: u8, entry: Option<u8>, roll: impl FnOnce(u8) -> u8) -> Result<u8, String> {
        match self {
            HpMethod::UserRolled => match entry {
                Some(value) if (1..=die).contains(&value) => Ok(value),
                Some(value) => Err(format!("the rolled hit points {value} are outside the d{die}")),
                None => Err(format!("the house rule is User Rolled: enter the d{die} result")),
            },
            HpMethod::Random => Ok(roll(die)),
            HpMethod::RandomHalfFloor => Ok(roll(die).max(die / 2)),
            HpMethod::Average => Ok(die.div_ceil(2)),
            HpMethod::AverageRoundUp => Ok(die / 2 + 1),
            HpMethod::Maximum => Ok(die),
            HpMethod::Percentage => match entry {
                Some(percent) if (1..=100).contains(&percent) => Ok(((u16::from(die) * u16::from(percent) / 100) as u8).max(1)),
                Some(percent) => Err(format!("the percentage {percent} is outside 1 to 100")),
                None => Err(format!("the house rule is Percentage: enter a percentage of the d{die} maximum")),
            },
        }
    }
}

/// The targets a custom item's bonus may name (`decisions.md §13`). `ability:<name>` and
/// `hit_points` are the grants' words for the same numbers.
pub(crate) fn bonus_target_is_known(target: &str) -> bool {
    match target.split_once(':') {
        Some(("ability", name)) => ABILITIES.contains(&name),
        Some(("save", name)) => SAVES.contains(&name),
        Some(("skill", name)) => {
            SHEET_FAMILY_SKILLS.contains(&name) || SHEET_SKILL_IDS.iter().any(|id| id.strip_prefix("skill:") == Some(name))
        }
        Some(_) => false,
        None => FLAT_TARGETS.contains(&target),
    }
}

fn validate_records(kind: &str, records: &[CustomRecordDto], seen: &mut BTreeSet<String>) -> Result<(), String> {
    if records.len() > MAX_ENTRIES {
        return Err(format!("too many custom {kind} (at most {MAX_ENTRIES})"));
    }
    for record in records {
        if record.id.trim().is_empty() || !seen.insert(record.id.clone()) {
            return Err(format!("a custom {kind} entry has a missing or duplicate id ({:?})", record.id));
        }
        if record.name.trim().is_empty() {
            return Err(format!("a custom {kind} entry needs a name"));
        }
        if record.name.chars().count() > MAX_NAME {
            return Err(format!("the custom {kind} {:?} has a name over {MAX_NAME} characters", record.name));
        }
        if record.description.chars().count() > MAX_DESCRIPTION {
            return Err(format!("the description of {:?} is over {MAX_DESCRIPTION} characters", record.name));
        }
        if record.stats.len() > MAX_STATS {
            return Err(format!("{:?} has more than {MAX_STATS} stat lines", record.name));
        }
        for stat in &record.stats {
            if stat.label.trim().is_empty() || stat.value.trim().is_empty() {
                return Err(format!("{:?} has a stat line with no label or no value", record.name));
            }
            if stat.label.chars().count() > MAX_STAT_TEXT || stat.value.chars().count() > MAX_STAT_TEXT {
                return Err(format!("{:?} has a stat line over {MAX_STAT_TEXT} characters", record.name));
            }
        }
        let amounts = [("weight", record.weight_lbs), ("price", record.price_gp), ("container capacity", record.container_capacity_lbs)];
        if kind != "equipment" && (!record.bonuses.is_empty() || record.slot.is_some() || record.worn || record.left_behind || amounts.iter().any(|(_, amount)| amount.is_some())) {
            return Err(format!("{:?}: only custom equipment can state bonuses, a weight, a price or a capacity, take a slot or be worn", record.name));
        }
        if let Some((what, amount)) = amounts.iter().find_map(|(what, amount)| amount.filter(|lbs| !(lbs.is_finite() && *lbs >= 0.0)).map(|amount| (what, amount))) {
            return Err(format!("the {what} of {:?} is {amount}, which must be a number, 0 or more", record.name));
        }
        if record.worn && record.left_behind {
            return Err(format!("{:?} cannot be both worn and left behind", record.name));
        }
        if record.bonuses.len() > MAX_STATS {
            return Err(format!("{:?} has more than {MAX_STATS} bonuses", record.name));
        }
        for bonus in &record.bonuses {
            if !bonus_target_is_known(&bonus.target) {
                return Err(format!("{:?} has a bonus with an unknown target {:?}", record.name, bonus.target));
            }
            if !BONUS_TYPES.contains(&bonus.bonus_type.as_str()) {
                return Err(format!("{:?} has a bonus with an unknown bonus type {:?}", record.name, bonus.bonus_type));
            }
            if bonus.value == 0 || bonus.value.abs() > MAX_BONUS_VALUE {
                return Err(format!("{:?} has a bonus with value {}, which must be from -{MAX_BONUS_VALUE} to {MAX_BONUS_VALUE} and not 0", record.name, bonus.value));
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_custom(custom: &CharacterCustomDto) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    if custom.grants.len() > MAX_ENTRIES {
        return Err(format!("too many grants (at most {MAX_ENTRIES})"));
    }
    for grant in &custom.grants {
        if grant.id.trim().is_empty() || !seen.insert(grant.id.clone()) {
            return Err(format!("a grant has a missing or duplicate id ({:?})", grant.id));
        }
        let target_ok = match grant.target.strip_prefix("ability:") {
            Some(name) => ABILITIES.contains(&name),
            None => ["hit_points", "skill_points", FEAT_GRANT_TARGET].contains(&grant.target.as_str()) || is_pick_grant_target(&grant.target) || known_grant_target(&grant.target).is_some(),
        };
        if !target_ok {
            return Err(format!(
                "the grant {:?} has an unknown target {:?} (use ability:<name>, hit_points, skill_points, {FEAT_GRANT_TARGET}, {PICK_GRANT_PREFIX}<{}> or {KNOWN_GRANT_PREFIX}<class>:<spell level>)",
                grant.label,
                grant.target,
                PICK_GRANT_SUBTABS.join("|")
            ));
        }
        if grant.value < 1 && (grant.target == FEAT_GRANT_TARGET || is_pick_grant_target(&grant.target) || known_grant_target(&grant.target).is_some()) {
            return Err(format!("the grant {:?} adds {} to a count; an add is at least 1", grant.label, grant.value));
        }
        if grant.value.abs() > MAX_GRANT_VALUE {
            return Err(format!("the grant {:?} has value {}, outside -{MAX_GRANT_VALUE}..={MAX_GRANT_VALUE}", grant.label, grant.value));
        }
        if grant.label.trim().is_empty() || grant.label.chars().count() > MAX_NAME || grant.reason.chars().count() > MAX_DESCRIPTION {
            return Err(format!("the grant {:?} needs a label of at most {MAX_NAME} characters and a shorter reason", grant.label));
        }
    }
    validate_records("feat", &custom.feats, &mut seen)?;
    validate_records("equipment", &custom.equipment, &mut seen)?;
    validate_records("spell", &custom.spells, &mut seen)?;
    validate_records("device", &custom.devices, &mut seen)?;
    if custom.rest_text.as_ref().is_some_and(|text| text.chars().count() > MAX_DESCRIPTION) {
        return Err(format!("the rest and recovery text is over {MAX_DESCRIPTION} characters"));
    }
    Ok(())
}

/// The grant target that adds feats to the feat budget.
const FEAT_GRANT_TARGET: &str = "feat_budget";
/// `ability_pool:<sub-tab>`: a grant that adds picks to an Abilities sub-tab's budget.
const PICK_GRANT_PREFIX: &str = "ability_pool:";
/// The sub-tabs whose pools count picks a grant can add to. Archetype has no count; Favored Class counts levels.
const PICK_GRANT_SUBTABS: [&str; 4] = ["traits", "class_features", "background", "misc"];

fn is_pick_grant_target(target: &str) -> bool {
    target.strip_prefix(PICK_GRANT_PREFIX).is_some_and(|subtab| PICK_GRANT_SUBTABS.contains(&subtab))
}

/// `spells_known:<class>:<spell level>`: a grant that lets a caster who knows spells know more at that level.
const KNOWN_GRANT_PREFIX: &str = "spells_known:";

/// The class id and spell level a `spells_known:<class>:<spell level>` target names.
fn known_grant_target(target: &str) -> Option<(String, u8)> {
    let (class, level) = target.strip_prefix(KNOWN_GRANT_PREFIX)?.split_once(':')?;
    let level = level.parse::<u8>().ok().filter(|level| *level <= 9)?;
    (!class.is_empty() && class.chars().all(|c| c.is_ascii_lowercase() || c == '_')).then(|| (format!("class:{class}"), level))
}

/// The engine's record of the `spells_known:` grants (`GRANTED_SPELLS_KNOWN_CHOICE_ID`): one choice
/// per class and spell level, with the amounts summed.
fn granted_known_choices(custom: &CharacterCustomDto) -> Vec<SelectedChoice> {
    let mut sums: BTreeMap<(String, u8), i32> = BTreeMap::new();
    for grant in &custom.grants {
        if let Some(key) = known_grant_target(&grant.target) {
            *sums.entry(key).or_default() += grant.value;
        }
    }
    sums.into_iter()
        .map(|((class_id, level), amount)| SelectedChoice { choice_set_id: GRANTED_SPELLS_KNOWN_CHOICE_ID.to_owned(), selection_id: format!("{class_id}:{level}:{amount}") })
        .collect()
}

/// The Custom tab's `skill_points` grants, summed.
pub(crate) fn skill_point_grants(custom: &CharacterCustomDto) -> i64 {
    custom.grants.iter().filter(|grant| grant.target == "skill_points").map(|grant| i64::from(grant.value)).sum()
}

/// The grants to one count target, as the engine's budgets take them: the amount and the words its row names.
fn count_grants(custom: &CharacterCustomDto, target: &str) -> Vec<(i64, String)> {
    custom
        .grants
        .iter()
        .filter(|grant| grant.target == target)
        .map(|grant| {
            let note = if grant.reason.trim().is_empty() { String::new() } else { format!(" ({})", grant.reason.trim()) };
            (i64::from(grant.value), format!("the Custom tab grant {} +{}{note}", grant.label, grant.value))
        })
        .collect()
}

/// The Custom tab's `feat_budget` grants.
pub(crate) fn feat_grants(custom: &CharacterCustomDto) -> Vec<(i64, String)> {
    count_grants(custom, FEAT_GRANT_TARGET)
}

/// The Custom tab's `ability_pool:<subtab>` grants.
pub(crate) fn pick_grants(custom: &CharacterCustomDto, subtab: &str) -> Vec<(i64, String)> {
    count_grants(custom, &format!("{PICK_GRANT_PREFIX}{subtab}"))
}

/// The total ability-score change the grants make, in `ABILITIES` order.
fn ability_totals(custom: &CharacterCustomDto) -> [i32; 6] {
    let mut totals = [0; 6];
    for grant in &custom.grants {
        if let Some(name) = grant.target.strip_prefix("ability:") {
            if let Some(slot) = ABILITIES.iter().position(|ability| *ability == name) {
                totals[slot] += grant.value;
            }
        }
    }
    totals
}

fn score_mut(scores: &mut AbilityScores, slot: usize) -> &mut i16 {
    match slot {
        0 => &mut scores.strength,
        1 => &mut scores.dexterity,
        2 => &mut scores.constitution,
        3 => &mut scores.intelligence,
        4 => &mut scores.wisdom,
        _ => &mut scores.charisma,
    }
}

/// One bonus of a worn custom item that counts after stacking.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WornBonus {
    item_id: String,
    item_name: String,
    target: String,
    bonus_type: String,
    value: i16,
}

/// A stock item's targets that reach the sheet here and in no engine total, beside `skill:<name>`.
const ONLY_THE_LOAD_HOLDS: [&str; 5] = ["initiative", "speed", "speed_percent", "cmb", "cmd"];

/// The types of an Armor Class bonus that also count on CMD (CRB p.199). A penalty to Armor Class
/// counts whatever its type, once, for an item that does not state CMD itself.
const ON_CMD_TOO: [&str; 8] = ["Circumstance", "Deflection", "Dodge", "Insight", "Luck", "Morale", "Profane", "Sacred"];

/// What the character's worn custom items add, and what a worn stock item states on a number only the
/// load holds: a skill's row, initiative's, CMB's and CMD's rows and the speed rows.
/// A carried item is not in it. Same-type bonuses to one target take the higher, except a penalty, an
/// untyped bonus and the types the game mode says stack ([`bonus_always_counts`]), the rule of the
/// sheet engine's `Var` fold. A stock item's score, save, attack and Armor Class bonuses are already in
/// the engine's numbers, so a custom bonus of that type adds only what it beats them by.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct WornItemBonuses(Vec<WornBonus>);

impl WornItemBonuses {
    pub(crate) fn of(custom: &CharacterCustomDto) -> Self {
        Self::beside(custom, &WornItemStatedBonuses::default())
    }

    fn beside(custom: &CharacterCustomDto, stock: &WornItemStatedBonuses) -> Self {
        let in_the_engine = |target: &str| !target.starts_with("skill:") && !ONLY_THE_LOAD_HOLDS.contains(&target);
        let mut counted: Vec<WornBonus> = stock
            .rows()
            .iter()
            .filter(|row| !in_the_engine(&row.target))
            .map(|row| WornBonus {
                item_id: row.item_name.clone(),
                item_name: row.item_name.clone(),
                target: row.target.clone(),
                bonus_type: row.bonus_type.clone().unwrap_or_else(|| UNTYPED.to_owned()),
                value: row.value,
            })
            .collect();
        for record in custom.equipment.iter().filter(|record| record.worn) {
            for bonus in &record.bonuses {
                let value = bonus.value.clamp(-MAX_BONUS_VALUE, MAX_BONUS_VALUE) as i16;
                let row = WornBonus {
                    item_id: record.id.clone(),
                    item_name: record.name.clone(),
                    target: bonus.target.clone(),
                    bonus_type: bonus.bonus_type.clone(),
                    value,
                };
                let always_counts = bonus_always_counts(value, Some(&bonus.bonus_type).filter(|word| *word != UNTYPED).map(String::as_str));
                let same_type = counted
                    .iter()
                    .position(|held| held.value > 0 && held.target == row.target && held.bonus_type == row.bonus_type);
                match same_type {
                    Some(index) if !always_counts => {
                        if value > counted[index].value {
                            counted[index] = row;
                        }
                    }
                    _ => counted.push(row),
                }
            }
        }
        counted.retain_mut(|row| {
            if !in_the_engine(&row.target) {
                return true;
            }
            match stock.counted(&row.target, &row.bonus_type) {
                Some(held) if !bonus_always_counts(row.value, Some(&row.bonus_type)) => {
                    row.value -= held;
                    row.value > 0
                }
                _ => true,
            }
        });
        let stock_armor_class = stock.rows().iter().filter(|row| row.target == "ac").map(|row| WornBonus {
            item_id: row.item_name.clone(),
            item_name: row.item_name.clone(),
            target: row.target.clone(),
            bonus_type: row.bonus_type.clone().unwrap_or_else(|| UNTYPED.to_owned()),
            value: row.value,
        });
        // What is left of a custom bonus is what it adds over a stock one of its type, so these sum.
        let armor_class: Vec<WornBonus> = stock_armor_class.chain(counted.iter().filter(|row| row.target == "ac").cloned()).collect();
        let stated_on_cmd: Vec<WornBonus> = counted.iter().filter(|row| row.target == "cmd").cloned().collect();
        let mut from_armor_class: BTreeMap<String, i16> = BTreeMap::new();
        for row in armor_class {
            let adds = if row.value < 0 {
                if stated_on_cmd.iter().any(|stated| stated.item_name == row.item_name) { 0 } else { row.value }
            } else if !ON_CMD_TOO.contains(&row.bonus_type.as_str()) {
                0
            } else if bonus_always_counts(row.value, Some(&row.bonus_type)) {
                row.value
            } else {
                // One type on one number takes the higher, of what AC gives it and what CMD states.
                let stated = stated_on_cmd.iter().filter(|held| held.bonus_type == row.bonus_type).map(|held| held.value).max().unwrap_or(0);
                let so_far = from_armor_class.entry(row.bonus_type.clone()).or_default();
                let before = stated.max(*so_far);
                *so_far += row.value;
                stated.max(*so_far) - before
            };
            if adds != 0 {
                counted.push(WornBonus { target: "cmd".to_owned(), value: adds, ..row });
            }
        }
        Self(counted)
    }

    /// The bonuses of the file beside this character, folded with what `input` wears. An unreadable
    /// `custom.json` adds nothing here, so the sheet still opens; the Custom tab reads the same file
    /// and says what is wrong with it.
    pub(crate) fn at_root(root: &Path, input: &CharacterInput, corpus: &SourcePackageContent) -> Self {
        Self::beside(&custom_or_empty(root), &worn_item_stated_bonuses(&input.chosen.equipment_selections, corpus))
    }

    fn sum(&self, target: &str, counts: impl Fn(&WornBonus) -> bool) -> i16 {
        self.0.iter().filter(|bonus| bonus.target == target && counts(bonus)).map(|bonus| bonus.value).sum()
    }

    fn total(&self, target: &str) -> i16 {
        self.sum(target, |_| true)
    }

    /// What the worn items' bonuses on `target` add to the `skill.trait_modifier` row of `skill`, beside
    /// `held`, the racial-trait, class-feature and item-granted lines already in that row. One type on
    /// one skill takes the higher across both ([`bonus_always_counts`]): the ring's +2 Competence beside
    /// the cracked mulberry pentacle's +1 Competence adds 1.
    fn skill_row_adds(&self, target: &str, skill: &str, held: Option<&FeatSkillBonuses>) -> i16 {
        let held: Vec<(i16, Option<&str>)> = held
            .into_iter()
            .flat_map(|held| &held.contributions)
            .filter(|c| c.skill == skill || (c.group && skill.strip_prefix(c.skill.as_str()).is_some_and(|rest| rest.starts_with('_'))))
            .map(|c| (c.value.clamp(-MAX_BONUS_VALUE, MAX_BONUS_VALUE) as i16, c.bonus_type.as_deref()))
            .collect();
        let worn = self.0.iter().filter(|bonus| bonus.target == target).map(|bonus| (bonus.value, Some(bonus.bonus_type.as_str()).filter(|word| *word != UNTYPED)));
        let fold = |rows: &[(i16, Option<&str>)]| {
            let mut typed_max: BTreeMap<&str, i16> = BTreeMap::new();
            let mut summed = 0;
            for &(value, bonus_type) in rows {
                match bonus_type {
                    Some(name) if !bonus_always_counts(value, bonus_type) => {
                        let most = typed_max.entry(name).or_insert(value);
                        *most = (*most).max(value);
                    }
                    _ => summed += value,
                }
            }
            summed + typed_max.values().sum::<i16>()
        };
        let both: Vec<(i16, Option<&str>)> = held.iter().copied().chain(worn).collect();
        fold(&both) - fold(&held)
    }

    /// `+1 Deflection (Ring of Hats), -1 Untyped (Curse)`, for a row's detail.
    fn sources(&self, target: &str) -> String {
        let words: Vec<String> = self
            .0
            .iter()
            .filter(|bonus| bonus.target == target)
            .map(|bonus| format!("{:+} {} ({})", bonus.value, bonus.bonus_type, bonus.item_name))
            .collect();
        words.join(", ")
    }

    /// Raises the scores on `input`, which must be the copy the sheet computes from, not one that is
    /// saved.
    pub(crate) fn raise_abilities(&self, input: &mut CharacterInput) {
        for (slot, name) in ABILITIES.iter().enumerate() {
            *score_mut(&mut input.chosen.ability_scores, slot) += self.total(&format!("ability:{name}"));
        }
    }

    /// The tiles `recompute_character` and the load both read off the snapshot.
    pub(crate) fn apply_to_snapshot(&self, snapshot: &mut PilotSnapshot) {
        snapshot.combat.baseline_melee_attack_bonus += self.total("attack");
        snapshot.defense.baseline_armor_class += self.total("ac");
        snapshot.defense.total_save.fortitude += self.total("save:fortitude");
        snapshot.defense.total_save.reflex += self.total("save:reflex");
        snapshot.defense.total_save.will += self.total("save:will");
    }

    /// Every other number the sheet reads off the load: the rows behind the AC and its parts, touch, flat-footed, CMB,
    /// CMD, initiative and each skill, the Weapons tab's damage, `AC by Source`, and a
    /// `custom_item.<target>` row per target saying what moved it. The sheet adds `custom_item.speed`
    /// and `custom_item.hit_points` to the two totals it holds itself.
    pub(crate) fn apply_to_sheet(&self, sheet: &mut LoadSavedCharacterResponse) {
        if self.0.is_empty() {
            return;
        }
        let touch = self.sum("ac", |bonus| !NOT_AGAINST_TOUCH.contains(&bonus.bonus_type.as_str()));
        let flat_footed = self.sum("ac", |bonus| bonus.bonus_type != "Dodge");
        let rows = [
            ("defense.baseline_armor_class", "ac", self.total("ac")),
            ("defense.touch_armor_class", "ac", touch),
            ("defense.flat_footed_armor_class", "ac", flat_footed),
            ("combat.combat_maneuver_bonus", "cmb", self.total("cmb")),
            ("defense.combat_maneuver_defense", "cmd", self.total("cmd")),
            ("initiative.total", "initiative", self.total("initiative")),
            ("combat.baseline_melee_attack_bonus", "attack", self.total("attack")),
            ("combat.baseline_ranged_attack_bonus", "attack", self.total("attack")),
        ];
        for (id, target, moved) in rows {
            if !self.0.iter().any(|bonus| bonus.target == target) {
                continue;
            }
            if let Some(row) = sheet.explanations.iter_mut().find(|row| row.id == id) {
                row.value += moved;
                row.detail = format!("{}; worn items: {}", row.detail, self.sources(target));
            }
        }
        // Each custom AC bonus also goes in the part its type names, so 10 + the parts is the AC row.
        for bonus in self.0.iter().filter(|bonus| bonus.target == "ac") {
            let id = ArmorClassPart::of_bonus_type(Some(&bonus.bonus_type)).id();
            if let Some(row) = sheet.explanations.iter_mut().find(|row| row.id == id) {
                row.value += bonus.value;
                row.detail = format!("{}; worn item: {:+} {} ({})", row.detail, bonus.value, bonus.bonus_type, bonus.item_name);
            }
        }

        let mut targets: Vec<&str> = self.0.iter().map(|bonus| bonus.target.as_str()).collect();
        targets.sort_unstable();
        targets.dedup();
        for target in targets {
            let sources = self.sources(target);
            // Untrained Perform (Craft, Profession) is the family's one row.
            let skill = target.strip_prefix("skill:").map(|skill| {
                skill.strip_suffix("_untrained").filter(|family| SHEET_FAMILY_SKILLS.contains(family)).unwrap_or(skill)
            });
            if let Some(skill) = skill.filter(|skill| !skill_has_a_sheet_row(skill, &sheet.skill_allocations)) {
                // `Perform` is one row, and a bonus on one Perform is on no other: the number prints
                // under the panel with its subtype, where the panel prints what no row adds.
                for bonus in self.0.iter().filter(|bonus| bonus.target == target) {
                    sheet.feat_skill_bonuses.situational.push(FeatSkillNotFolded {
                        skill: skill.to_owned(),
                        rule_id: bonus.item_id.clone(),
                        label: format!("{}: {:+} {} on {}", bonus.item_name, bonus.value, bonus.bonus_type, skill_words(skill)),
                        reason: "no row of its own on the sheet".to_owned(),
                    });
                }
            } else if let Some(skill) = skill {
                let id = format!("skill.trait_modifier.{skill}");
                let adds = self.skill_row_adds(target, skill, sheet.feat_skill_bonuses.racial_and_class.as_deref());
                match sheet.explanations.iter_mut().find(|row| row.id == id) {
                    Some(row) => {
                        row.value += adds;
                        row.detail = format!("{}; worn items: {sources}", row.detail);
                    }
                    None => sheet.explanations.push(ExplanationDto { id, value: adds, detail: format!("Worn items: {sources}") }),
                }
            }
            sheet.explanations.push(ExplanationDto {
                id: format!("custom_item.{}", target.replace(':', ".")),
                value: self.total(target),
                detail: format!("Worn items: {sources}"),
            });
        }

        let effects = &mut sheet.corpus_derived.equipment_effects;
        effects.armor_class_delta += self.total("ac");
        for bonus in self.0.iter().filter(|bonus| bonus.target == "ac") {
            let item_id = format!("{CUSTOM_ITEM_PREFIX}{}", bonus.item_id);
            match effects.per_item.iter_mut().find(|row| row.item_id == item_id) {
                Some(row) => row.armor_class_bonus = Some(row.armor_class_bonus.unwrap_or(0) + bonus.value),
                None => effects.per_item.push(ResolvedEquipmentEffectDto {
                    item_id,
                    equipment_record_key: bonus.item_name.clone(),
                    category: "custom".to_owned(),
                    armor_class_bonus: Some(bonus.value),
                    armor_class_enhancement: None,
                    max_dex: None,
                    spell_failure: None,
                    armor_check_penalty: None,
                    spell_resistance_bonus: None,
                }),
            }
        }
        for weapon in &mut sheet.weapon_damage {
            for bonus in self.0.iter().filter(|bonus| bonus.target == "damage") {
                weapon.feat_effects.push(WeaponFeatEffectDto { feat_key: bonus.item_name.clone(), damage_bonus: bonus.value });
            }
        }
    }
}

/// Whether the Skills panel has a row for this skill: the sheet's skills, the one row each of the
/// three families with a subtype prints, and each specialty the character holds ranks in.
fn skill_has_a_sheet_row(skill: &str, allocations: &[SkillAllocationDto]) -> bool {
    SHEET_SKILL_IDS.iter().any(|id| id.strip_prefix("skill:") == Some(skill))
        || ["craft", "perform", "profession"].contains(&skill)
        || allocations.iter().any(|allocation| allocation.ranks > 0 && allocation.skill_id.strip_prefix("skill:") == Some(skill))
}

/// `perform_string_instruments` as the book writes it: `Perform (String Instruments)`.
fn skill_words(skill: &str) -> String {
    let title = |word: &str| {
        let mut letters = word.chars();
        letters.next().map(|first| first.to_ascii_uppercase().to_string() + letters.as_str()).unwrap_or_default()
    };
    let mut words = skill.split('_').map(title);
    let family = words.next().unwrap_or_default();
    let subtype: Vec<String> = words.collect();
    if subtype.is_empty() {
        family
    } else {
        format!("{family} ({})", subtype.join(" "))
    }
}

/// The worn custom items that hold a slot, as `(name, slot)`.
pub(crate) fn worn_custom_slots(custom: &CharacterCustomDto) -> Vec<(String, BodySlot)> {
    custom
        .equipment
        .iter()
        .filter(|record| record.worn)
        .filter_map(|record| record.slot.filter(|slot| *slot != BodySlot::None).map(|slot| (record.name.clone(), slot)))
        .collect()
}

/// The file beside the character, or nothing when it cannot be read; see [`WornItemBonuses::at_root`].
pub(crate) fn custom_or_empty(root: &Path) -> CharacterCustomDto {
    load_character_custom_at_root(root).unwrap_or_default()
}

/// Whether `record` goes onto the body in this change: it was not worn before, or not there. What is
/// already on stays, whatever let it on, so a change refuses only what it puts on.
fn newly_placed(previous: &CharacterCustomDto, record: &CustomRecordDto) -> bool {
    record.worn && !previous.equipment.iter().any(|before| before.id == record.id && before.worn && before.slot == record.slot)
}

/// The first custom item this change puts on that does not fit, after everything else worn, in the
/// slot check's words.
fn slot_refusal(input: &CharacterInput, previous: &CharacterCustomDto, custom: &CharacterCustomDto) -> Result<Option<String>, String> {
    if custom.overrides.ignore_slot_limits {
        return Ok(None);
    }
    let placed_in = |records: Vec<CustomRecordDto>| worn_custom_slots(&CharacterCustomDto { equipment: records, ..Default::default() });
    let (fresh, settled): (Vec<_>, Vec<_>) = custom.equipment.iter().cloned().partition(|record| newly_placed(previous, record));
    let mut worn = worn_stock_slots(input)?;
    worn.extend(placed_in(settled));
    for (name, slot) in placed_in(fresh) {
        let refs: Vec<(&str, BodySlot)> = worn.iter().map(|(name, slot)| (name.as_str(), *slot)).collect();
        if let Some(refusal) = slot_conflict(&refs, slot)? {
            return Ok(Some(refusal));
        }
        worn.push((name, slot));
    }
    Ok(None)
}

/// Whether the rules would refuse this worn custom item a place beside everything else worn: the
/// override let it on. Asked of the one record, so another's overflow does not tag it.
fn custom_item_overflows_its_slot(input: &CharacterInput, custom: &CharacterCustomDto, index: usize) -> Result<bool, String> {
    let Some(slot) = custom.equipment[index].slot.filter(|slot| *slot != BodySlot::None) else {
        return Ok(false);
    };
    let mut others = custom.clone();
    others.equipment.remove(index);
    let mut worn = worn_stock_slots(input)?;
    worn.extend(worn_custom_slots(&others));
    let refs: Vec<(&str, BodySlot)> = worn.iter().map(|(name, slot)| (name.as_str(), *slot)).collect();
    Ok(slot_conflict(&refs, slot)?.is_some())
}

/// The rows for the custom items at `indices`, newly worn under `ignore_slot_limits`.
fn slot_override_rows(input: &CharacterInput, custom: &CharacterCustomDto, indices: impl Iterator<Item = usize>) -> Result<Vec<AdmittedRecordDto>, String> {
    let mut rows = Vec::new();
    for index in indices {
        if custom.overrides.ignore_slot_limits && custom_item_overflows_its_slot(input, custom, index)? {
            rows.push(AdmittedRecordDto::copy(&format!("{CUSTOM_ITEM_PREFIX}{}", custom.equipment[index].id), 0, OverrideFlag::IgnoreSlotLimits));
        }
    }
    Ok(rows)
}

/// Writes `custom.json` and what the ledger becomes for it, the ledger read before anything is written.
fn write_custom_and_ledger(root: &Path, previous: &CharacterCustomDto, custom: &CharacterCustomDto, admitted: Vec<AdmittedRecordDto>) -> Result<(), String> {
    let ledger = ledger_after_custom_change_at_root(root, previous, custom, admitted)?;
    write_custom(root, custom)?;
    if let Some(ledger) = ledger {
        write_character_ledger_at_root(root, &ledger)?;
    }
    Ok(())
}

/// The same bound a grant's score keeps, on the score the sheet computes from.
fn worn_score_refusal(scores: &AbilityScores, custom: &CharacterCustomDto) -> Option<String> {
    let worn = WornItemBonuses::of(custom);
    let mut scores = scores.clone();
    ABILITIES.iter().enumerate().find_map(|(slot, name)| {
        let moved = worn.total(&format!("ability:{name}"));
        let next = i32::from(*score_mut(&mut scores, slot)) + i32::from(moved);
        (moved != 0 && !(1..=60).contains(&next)).then(|| format!("the worn items would make {name} {next}, outside 1..=60"))
    })
}

/// Wears, stows or leaves behind one custom item, the backend half of the Equipment control for a `custom:<id>` row.
/// A refusal is `Blocked`, as a stock item's is, and leaves both files as they were. Past that,
/// `mutate_saved_character_at_root` supplies the recompute gate and the new revision.
pub(crate) fn set_custom_item_state_at_root(root: &Path, id: &str, active_state: ActiveState, saved_at: &str) -> Result<CreateCharacterResponse, String> {
    let previous = load_character_custom_at_root(root)?;
    let mut custom = previous.clone();
    let mut admitted = Vec::new();
    let Some(index) = custom.equipment.iter().position(|record| record.id == id) else {
        return Err(format!("'{CUSTOM_ITEM_PREFIX}{id}' cannot change state: this character does not carry it"));
    };
    custom.equipment[index].worn = active_state == ActiveState::EquippedActive;
    custom.equipment[index].left_behind = active_state == ActiveState::Absent;
    if custom.equipment[index].worn {
        let existing = SavedCharacterStore::load(root).map_err(|err| err.message)?;
        let refusal = match slot_refusal(&existing.character_input, &previous, &custom)? {
            Some(refusal) => Some(("equipment.slot_taken", refusal)),
            None => worn_score_refusal(&existing.character_input.chosen.ability_scores, &custom).map(|refusal| ("equipment.score_range", refusal)),
        };
        if let Some((id, message)) = refusal {
            return Ok(CreateCharacterResponse::Blocked {
                diagnostics: vec![DiagnosticDto { id: id.to_owned(), message, claim_blocking: true }],
            });
        }
        admitted = slot_override_rows(&existing.character_input, &custom, std::iter::once(index))?;
    }
    let outcome = crate::pf1_adapter::mutate_saved_character_at_root(root, saved_at, |_| {})?;
    if matches!(outcome, CreateCharacterResponse::Saved { .. }) {
        write_custom_and_ledger(root, &previous, &custom, admitted)?;
    }
    Ok(outcome)
}

fn write_custom(root: &Path, custom: &CharacterCustomDto) -> Result<(), String> {
    let path = root.join(CUSTOM_FILE_NAME);
    let json = serde_json::to_string_pretty(custom).map_err(|err| format!("failed to serialize custom data: {err}"))?;
    std::fs::write(&path, json).map_err(|err| format!("{}: {err}", path.display()))?;
    crate::character_hub::after_write(root);
    Ok(())
}

/// Copies the file beside one character to beside another; no file, nothing to copy.
pub(crate) fn copy_character_custom(from: &Path, to: &Path) -> Result<(), String> {
    let source = from.join(CUSTOM_FILE_NAME);
    if !source.exists() {
        return Ok(());
    }
    std::fs::copy(&source, to.join(CUSTOM_FILE_NAME)).map(|_| ()).map_err(|err| format!("{}: {err}", source.display()))
}

/// Writes what an imported file states, as it states it: its ability grants are already in the
/// file's scores, so this is not a save that applies them.
pub(crate) fn restore_character_custom_at_root(root: &Path, custom: &CharacterCustomDto) -> Result<(), String> {
    write_custom(root, custom)
}

pub(crate) fn load_character_custom_at_root(root: &Path) -> Result<CharacterCustomDto, String> {
    let path = root.join(CUSTOM_FILE_NAME);
    if !path.exists() {
        return Ok(CharacterCustomDto::default());
    }
    let contents = std::fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    serde_json::from_str(&contents).map_err(|err| format!("{}: invalid custom JSON: {err}", path.display()))
}

/// Validates `custom`, applies the change in ability-grant totals to the saved ability scores (a
/// new revision, only when something changed), then writes `custom.json`. Nothing is written when
/// validation fails or the character would no longer compute.
pub(crate) fn save_character_custom_at_root(root: &Path, custom: &CharacterCustomDto, saved_at: &str) -> Result<(), String> {
    validate_custom(custom)?;
    let existing = SavedCharacterStore::load(root).map_err(|err| err.message)?;
    let previous = load_character_custom_at_root(root)?;
    let (before, after) = (ability_totals(&previous), ability_totals(custom));
    let delta: Vec<i32> = (0..6).map(|slot| after[slot] - before[slot]).collect();

    if let Some(refusal) = slot_refusal(&existing.character_input, &previous, custom)? {
        return Err(refusal);
    }
    let mut scores = existing.character_input.chosen.ability_scores.clone();
    for (slot, change) in delta.iter().enumerate() {
        let next = i32::from(*score_mut(&mut scores, slot)) + change;
        if !(1..=60).contains(&next) {
            return Err(format!("the grants would make {} {next}, outside 1..=60", ABILITIES[slot]));
        }
        *score_mut(&mut scores, slot) = next as i16;
    }
    if let Some(refusal) = worn_score_refusal(&scores, custom) {
        return Err(refusal);
    }

    if delta.iter().any(|change| *change != 0) {
        let outcome = crate::pf1_adapter::mutate_saved_character_at_root(root, saved_at, |input| {
            for (slot, change) in delta.iter().enumerate() {
                let score = score_mut(&mut input.chosen.ability_scores, slot);
                *score = (i32::from(*score) + change) as i16;
            }
        })?;
        if let CreateCharacterResponse::Blocked { diagnostics } = outcome {
            return Err(format!(
                "the character no longer computes with these grants: {}",
                diagnostics.into_iter().map(|d| d.message).collect::<Vec<_>>().join("; ")
            ));
        }
    }

    let known = granted_known_choices(custom);
    let held_known: Vec<&SelectedChoice> = existing.character_input.chosen.selected_choices.iter().filter(|choice| choice.choice_set_id == GRANTED_SPELLS_KNOWN_CHOICE_ID).collect();
    if held_known != known.iter().collect::<Vec<_>>() {
        let outcome = crate::pf1_adapter::mutate_saved_character_at_root(root, saved_at, |input| {
            input.chosen.selected_choices.retain(|choice| choice.choice_set_id != GRANTED_SPELLS_KNOWN_CHOICE_ID);
            input.chosen.selected_choices.extend(known.iter().cloned());
        })?;
        if let CreateCharacterResponse::Blocked { diagnostics } = outcome {
            return Err(format!(
                "the character no longer computes with these grants: {}",
                diagnostics.into_iter().map(|d| d.message).collect::<Vec<_>>().join("; ")
            ));
        }
    }

    let newly_worn = (0..custom.equipment.len()).filter(|index| newly_placed(&previous, &custom.equipment[*index]));
    let admitted = slot_override_rows(&existing.character_input, custom, newly_worn)?;
    write_custom_and_ledger(root, &previous, custom, admitted)
}

/// The copy key a custom item is held under (`list_held_equipment`, `equipment_sets.json`).
pub(crate) fn custom_copy(record: &CustomRecordDto) -> CopyKey {
    CopyKey { item_id: format!("{CUSTOM_ITEM_PREFIX}{}", record.id), bonus: 0, ordinal: 0 }
}

/// The capacity of the custom container `item_id` names (`custom:<id>`), if it is one.
pub(crate) fn custom_container_capacity(custom: &CharacterCustomDto, item_id: &str) -> Option<f64> {
    let id = item_id.strip_prefix(CUSTOM_ITEM_PREFIX)?;
    custom.equipment.iter().find(|record| record.id == id)?.container_capacity_lbs
}

/// SD-41 E2.3 (`decisions.md §25`): an item made at the table, with no corpus base.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomItemRequest {
    pub character_id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub weight_lbs: Option<f64>,
    #[serde(default)]
    pub price_gp: Option<f64>,
    #[serde(default)]
    pub container_capacity_lbs: Option<f64>,
    #[serde(default)]
    pub slot: Option<BodySlot>,
    pub saved_at: String,
    #[serde(default)]
    pub price_mode: PriceMode,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum CreateCustomItemResponse {
    /// `custom` with the new record last, the balance after the price, and the new copy.
    Created { custom: Box<CharacterCustomDto>, money: CharacterMoneyDto, copy: CopyKey },
    Blocked { diagnostics: Vec<DiagnosticDto> },
}

/// Writes a new custom equipment record and charges its price (above 0) at `price_mode`, through
/// the money path a purchase takes: `Cashless` charges nothing, the other two 100%; short of funds
/// it is `Blocked` and nothing is written. The item is named in no set, so it is Carried in every
/// one (`decisions.md §5.3, §10`). An invalid record (no name, a negative weight) is an error.
pub(crate) fn create_custom_item_at_root(root: &Path, request: &CreateCustomItemRequest) -> Result<CreateCustomItemResponse, String> {
    let mut custom = load_character_custom_at_root(root)?;
    let record = CustomRecordDto {
        id: uuid::Uuid::new_v4().to_string(),
        name: request.name.trim().to_owned(),
        description: request.description.clone(),
        slot: request.slot,
        weight_lbs: request.weight_lbs,
        price_gp: request.price_gp,
        container_capacity_lbs: request.container_capacity_lbs,
        ..Default::default()
    };
    let copy = custom_copy(&record);
    custom.equipment.push(record);
    validate_custom(&custom)?;
    let cost_copper = match request.price_mode {
        PriceMode::Cashless => 0,
        PriceMode::Standard | PriceMode::CharacterBuild => request.price_gp.filter(|gp| *gp > 0.0).map_or(0, codex::rules_core::money::gp_to_copper),
    };
    let balance_copper = load_character_money_at_root(root)?.total_copper;
    if balance_copper < cost_copper {
        return Ok(CreateCustomItemResponse::Blocked {
            diagnostics: vec![DiagnosticDto {
                id: "money.equipment_purchase.insufficient_funds".to_owned(),
                message: format!(
                    "{:?} costs {cost_copper} cp but the character's balance is only {balance_copper} cp. The item was not made and no funds were charged.",
                    request.name.trim()
                ),
                claim_blocking: true,
            }],
        });
    }
    save_character_custom_at_root(root, &custom, &request.saved_at)?;
    let money = if cost_copper > 0 {
        adjust_character_money_at_root(root, -i64::try_from(cost_copper).map_err(|_| "the price overflows a signed 64-bit total".to_owned())?)?
    } else {
        load_character_money_at_root(root)?
    };
    Ok(CreateCustomItemResponse::Created { custom: Box::new(custom), money, copy })
}

#[tauri::command(async)]
pub fn create_custom_item(app: tauri::AppHandle, request: CreateCustomItemRequest) -> Result<CreateCustomItemResponse, String> {
    let _files = crate::character_hub::lock_character_files();
    let root = crate::character_hub::resolve_character_root(&app, &request.character_id)?;
    create_custom_item_at_root(&root, &request)
}

/// SD-43 `decisions.md §21`: one exchange file, many custom equipment records, the game system named.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomItemsFileDto {
    pub game_system: String,
    pub items: Vec<CustomRecordDto>,
}

/// What an import did: `custom` as saved, and how many items it added and how many same-name items it edited.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedCustomItemsDto {
    pub custom: Box<CharacterCustomDto>,
    pub added: usize,
    pub edited: usize,
}

/// The character's game system as an exchange file names it (`GameSystem::id`), routed the way
/// `load_saved_character_via_envelope` routes the envelope: Pathfinder's `pf1` and the legacy
/// values are Pathfinder.
fn character_game_system(root: &Path) -> Result<&'static str, String> {
    use codex::rules_core::game_system::GameSystem;
    let envelope = codex::saved_character::local_store::peek_game_system(root).map_err(|err| err.message)?;
    Ok(GameSystem::from_id(&envelope).unwrap_or(GameSystem::Pathfinder1e).id())
}

/// Writes the custom equipment `item_ids` names to `path` (its folder made if missing), as carried:
/// where the item is on this character is not part of the item. Returns how many were written.
pub(crate) fn export_custom_items_at_root(root: &Path, item_ids: &[String], path: &Path) -> Result<usize, String> {
    let game_system = character_game_system(root)?.to_owned();
    let custom = load_character_custom_at_root(root)?;
    let mut items = Vec::new();
    for id in item_ids {
        let record = custom.equipment.iter().find(|record| &record.id == id).ok_or_else(|| format!("'{CUSTOM_ITEM_PREFIX}{id}' cannot be exported: this character does not carry it"))?;
        items.push(CustomRecordDto { worn: false, left_behind: false, ..record.clone() });
    }
    if items.is_empty() {
        return Err("pick at least one custom item to export".to_owned());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(&CustomItemsFileDto { game_system, items: items.clone() }).map_err(|err| format!("failed to serialize custom items: {err}"))?;
    std::fs::write(path, json).map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(items.len())
}

/// Adds the file's items to this character's custom equipment, through the save every custom edit
/// takes. An item whose name (trimmed, any case) this character already has edits that item, which
/// keeps its id and where it is; any other is added carried, with a new id, and costs nothing (an
/// exchange copies an item, it is not a purchase). A file from another game system is refused.
pub(crate) fn import_custom_items_at_root(root: &Path, path: &Path, saved_at: &str) -> Result<ImportedCustomItemsDto, String> {
    let text = std::fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let file: CustomItemsFileDto = serde_json::from_str(&text).map_err(|err| format!("{} is not a custom items file: {err}", path.display()))?;
    let game_system = character_game_system(root)?;
    if file.game_system != game_system {
        return Err(format!("{} holds {} custom items; this is a {game_system} character, so nothing was imported", path.display(), file.game_system));
    }
    let mut custom = load_character_custom_at_root(root)?;
    let (mut added, mut edited) = (0, 0);
    for item in file.items {
        let same_name = |record: &&mut CustomRecordDto| record.name.trim().eq_ignore_ascii_case(item.name.trim());
        if let Some(record) = custom.equipment.iter_mut().find(same_name) {
            *record = CustomRecordDto { id: record.id.clone(), worn: record.worn, left_behind: record.left_behind, ..item };
            edited += 1;
        } else {
            custom.equipment.push(CustomRecordDto { id: uuid::Uuid::new_v4().to_string(), worn: false, left_behind: false, ..item });
            added += 1;
        }
    }
    save_character_custom_at_root(root, &custom, saved_at)?;
    Ok(ImportedCustomItemsDto { custom: Box::new(custom), added, edited })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportCustomItemsRequest {
    pub character_id: String,
    pub item_ids: Vec<String>,
    pub path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCustomItemsRequest {
    pub character_id: String,
    pub path: String,
    pub saved_at: String,
}

#[tauri::command(async)]
pub fn export_custom_items(app: tauri::AppHandle, request: ExportCustomItemsRequest) -> Result<usize, String> {
    let _files = crate::character_hub::lock_character_files();
    let root = crate::character_hub::resolve_character_root(&app, &request.character_id)?;
    export_custom_items_at_root(&root, &request.item_ids, Path::new(&request.path))
}

#[tauri::command(async)]
pub fn import_custom_items(app: tauri::AppHandle, request: ImportCustomItemsRequest) -> Result<ImportedCustomItemsDto, String> {
    let _files = crate::character_hub::lock_character_files();
    let root = crate::character_hub::resolve_character_root(&app, &request.character_id)?;
    import_custom_items_at_root(&root, Path::new(&request.path), &request.saved_at)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterCustomRequest {
    pub character_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveCharacterCustomRequest {
    pub character_id: String,
    pub custom: CharacterCustomDto,
    pub saved_at: String,
}

#[tauri::command(async)]
pub fn load_character_custom(app: tauri::AppHandle, request: CharacterCustomRequest) -> Result<CharacterCustomDto, String> {
    let _files = crate::character_hub::lock_character_files();
    let root = crate::character_hub::resolve_character_root(&app, &request.character_id)?;
    load_character_custom_at_root(&root)
}

#[tauri::command(async)]
pub fn save_character_custom(app: tauri::AppHandle, request: SaveCharacterCustomRequest) -> Result<CharacterCustomDto, String> {
    let _files = crate::character_hub::lock_character_files();
    let root = crate::character_hub::resolve_character_root(&app, &request.character_id)?;
    save_character_custom_at_root(&root, &request.custom, &request.saved_at)?;
    Ok(request.custom)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::character_hub::{load_saved_character_at_root, seed_default_characters_at};

    /// The AC row, the printed AC and the parts, after asserting `10 + Σ parts` is both. The base
    /// row is the 10 itself, not a part.
    fn armor_class_parts_custom_hold(case: &str, sheet: &LoadSavedCharacterResponse) -> (i16, Vec<(String, i16)>) {
        let row = sheet.explanations.iter().find(|row| row.id == "defense.baseline_armor_class").expect("the AC row").value;
        let printed = sheet.snapshot.as_ref().expect("a snapshot").baseline_armor_class;
        let parts: Vec<(String, i16)> = sheet
            .explanations
            .iter()
            .filter(|row| row.id.starts_with("defense.armor_class.") && row.id != codex::rules_core::pilot_compute::ARMOR_CLASS_BASE_ROW_ID)
            .map(|row| (row.id.clone(), row.value))
            .collect();
        let total = 10 + parts.iter().map(|(_, value)| value).sum::<i16>();
        assert_eq!((row, total), (printed, printed), "{case}: the AC row and 10 + {parts:?} are the printed AC");
        (printed, parts)
    }

    fn part(sheet: &LoadSavedCharacterResponse, name: &str) -> (i16, String) {
        let row = sheet.explanations.iter().find(|row| row.id == format!("defense.armor_class.{name}")).expect("the part");
        (row.value, row.detail.clone())
    }

    fn worn_skill_bonus(item_name: &str, skill: &str, bonus_type: &str, value: i16) -> WornBonus {
        WornBonus { item_id: item_name.to_owned(), item_name: item_name.to_owned(), target: format!("skill:{skill}"), bonus_type: bonus_type.to_owned(), value }
    }

    fn held_skill_line(label: &str, skill: &str, bonus_type: Option<&str>, value: i32) -> codex::rules_core::pilot_compute::feat_skill_bonus_sheet_rules::FeatSkillContribution {
        codex::rules_core::pilot_compute::feat_skill_bonus_sheet_rules::FeatSkillContribution {
            skill: skill.to_owned(),
            group: false,
            value,
            rule_id: format!("pack_a:ability:{label}"),
            label: label.to_owned(),
            bonus_type: bonus_type.map(str::to_owned),
        }
    }

    /// A worn ring's +2 Competence on Bluff beside an item-granted ability's +1 Competence already in
    /// Bluff's row: one type on one skill takes the higher, so the ring adds 1 and the row reads 2,
    /// not 3. An untyped held line and a Circumstance ring still add whole.
    #[test]
    fn a_worn_items_skill_bonus_takes_the_higher_of_its_type_beside_the_rows_held_lines() {
        let ring = WornItemBonuses(vec![worn_skill_bonus("Ring", "bluff", "Competence", 2)]);
        let held = FeatSkillBonuses { contributions: vec![held_skill_line("Stone", "bluff", Some("Competence"), 1)], ..Default::default() };
        assert_eq!(ring.skill_row_adds("skill:bluff", "bluff", Some(&held)), 1, "Competence +1 and +2 count +2");
        let untyped = FeatSkillBonuses { contributions: vec![held_skill_line("Knack", "bluff", None, 1)], ..Default::default() };
        assert_eq!(ring.skill_row_adds("skill:bluff", "bluff", Some(&untyped)), 2, "an untyped line stacks");
        let on_diplomacy = FeatSkillBonuses { contributions: vec![held_skill_line("Stone", "diplomacy", Some("Competence"), 1)], ..Default::default() };
        assert_eq!(ring.skill_row_adds("skill:bluff", "bluff", Some(&on_diplomacy)), 2, "a line on another skill does not fold");
        let circumstance = WornItemBonuses(vec![worn_skill_bonus("Ring", "bluff", "Circumstance", 2)]);
        assert_eq!(circumstance.skill_row_adds("skill:bluff", "bluff", Some(&held)), 2, "another type adds whole");
        assert_eq!(ring.skill_row_adds("skill:bluff", "bluff", None), 2, "no held lines: the ring whole");
    }

    /// A Perform specialty the character holds ranks in has its own Skills panel row, so a worn item's
    /// bonus on it lands there (the ring's +2 on Perform (Oratory)); one with no ranks has none.
    #[test]
    fn a_ranked_perform_specialty_has_a_sheet_row_for_a_worn_items_bonus() {
        let ranked = [SkillAllocationDto { skill_id: "skill:perform_oratory".to_owned(), ranks: 1 }];
        assert!(skill_has_a_sheet_row("perform_oratory", &ranked), "1 rank: the specialty's own row");
        let unranked = [SkillAllocationDto { skill_id: "skill:perform_oratory".to_owned(), ranks: 0 }];
        assert!(!skill_has_a_sheet_row("perform_oratory", &unranked), "0 ranks: no row");
        assert!(!skill_has_a_sheet_row("perform_sing", &ranked), "another specialty: no row");
        assert!(skill_has_a_sheet_row("bluff", &[]), "a sheet skill: its row");
    }

    fn worn(id: &str, name: &str, bonus_type: &str, value: i32) -> CustomRecordDto {
        CustomRecordDto {
            id: id.to_owned(),
            name: name.to_owned(),
            bonuses: vec![CustomBonusDto { target: "ac".to_owned(), bonus_type: bonus_type.to_owned(), value }],
            worn: true,
            ..Default::default()
        }
    }

    /// Aldric wearing a custom `+1 Deflection` ring, then also a `-1` untyped curse: each lands in the
    /// AC row and in the part its type names, so the parts still add up to the AC beside them.
    #[test]
    #[ignore = "slow"]
    fn armor_class_parts_custom_items_land_in_the_row_and_their_part() {
        let app_data = std::env::temp_dir().join(format!("codex-armor-class-parts-custom-{}", std::process::id()));
        std::fs::create_dir_all(&app_data).expect("a temp dir");
        seed_default_characters_at(&app_data, "0.0.0-test").expect("starter seeding succeeds");
        let root = app_data.join("characters").join("00000000-0000-0000-0000-000000000001");
        let before = load_saved_character_at_root(&root).expect("Aldric loads");
        let (ac, _) = armor_class_parts_custom_hold("aldric", &before);

        let ring = worn("r1", "Ring of Hats", "Deflection", 1);
        let custom = CharacterCustomDto { equipment: vec![ring.clone()], ..Default::default() };
        save_character_custom_at_root(&root, &custom, "2026-11-12T00:00:00Z").expect("the ring saves");
        let ringed = load_saved_character_at_root(&root).expect("loads");
        let (ringed_ac, _) = armor_class_parts_custom_hold("aldric + ring", &ringed);
        let deflection = part(&ringed, "deflection");
        assert_eq!((ringed_ac, deflection.0), (ac + 1, part(&before, "deflection").0 + 1));
        assert!(deflection.1.contains("Ring of Hats"), "the part names the item: {}", deflection.1);

        let custom = CharacterCustomDto { equipment: vec![ring, worn("c1", "Curse", "Untyped", -1)], ..Default::default() };
        save_character_custom_at_root(&root, &custom, "2026-11-12T00:00:01Z").expect("the curse saves");
        let both = load_saved_character_at_root(&root).expect("loads");
        std::fs::remove_dir_all(&app_data).ok();
        let (both_ac, _) = armor_class_parts_custom_hold("aldric + ring + curse", &both);
        let misc = part(&both, "misc");
        assert_eq!(
            (both_ac, part(&both, "deflection").0, misc.0),
            (ac, part(&before, "deflection").0 + 1, part(&before, "misc").0 - 1)
        );
        assert!(misc.1.contains("Curse"), "the part names the item: {}", misc.1);
    }

    fn seeded(case: &str) -> std::path::PathBuf {
        let app_data = std::env::temp_dir().join(format!("codex-custom-items-exchange-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&app_data);
        std::fs::create_dir_all(&app_data).expect("a temp dir");
        seed_default_characters_at(&app_data, "0.0.0-test").expect("starter seeding succeeds");
        app_data
    }

    fn item(id: &str, name: &str, description: &str) -> CustomRecordDto {
        CustomRecordDto { id: id.to_owned(), name: name.to_owned(), description: description.to_owned(), weight_lbs: Some(2.0), worn: false, ..Default::default() }
    }

    /// Item 4: two items exported from Aldric land on Elowen as two; the same file, edited, imported
    /// again edits them in place (same name) rather than adding a third and fourth.
    #[test]
    fn custom_items_exchange_exports_two_and_a_same_name_import_edits() {
        let app_data = seeded("roundtrip");
        let characters = app_data.join("characters");
        let aldric = characters.join("00000000-0000-0000-0000-000000000001");
        let elowen = characters.join("00000000-0000-0000-0000-000000000002");
        let custom = CharacterCustomDto { equipment: vec![item("a1", "Lucky Sock", "Smells of luck."), item("a2", "Bent Key", "Opens one door."), item("a3", "Left Here", "")], ..Default::default() };
        save_character_custom_at_root(&aldric, &custom, "2026-11-22T00:00:00Z").expect("Aldric's items save");

        let file = app_data.join("Custom Items").join("aldric.json");
        let exported = export_custom_items_at_root(&aldric, &["a1".to_owned(), "a2".to_owned()], &file).expect("export");
        assert_eq!(exported, 2);
        let written: CustomItemsFileDto = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(written.game_system, "pathfinder-1e", "the file names its game system");

        let first = import_custom_items_at_root(&elowen, &file, "2026-11-22T00:00:01Z").expect("import");
        assert_eq!((first.added, first.edited), (2, 0));
        let names: Vec<_> = load_character_custom_at_root(&elowen).unwrap().equipment.into_iter().map(|record| record.name).collect();
        assert_eq!(names, ["Lucky Sock", "Bent Key"]);

        let mut edited = written.clone();
        edited.items[0].description = "Smells of more luck.".to_owned();
        std::fs::write(&file, serde_json::to_string(&edited).unwrap()).unwrap();
        let second = import_custom_items_at_root(&elowen, &file, "2026-11-22T00:00:02Z").expect("re-import");
        assert_eq!((second.added, second.edited), (0, 2));
        let after = load_character_custom_at_root(&elowen).unwrap();
        assert_eq!(after.equipment.len(), 2, "edited, not duplicated");
        assert_eq!(after.equipment[0].description, "Smells of more luck.");
        assert_eq!(after, *second.custom);
        std::fs::remove_dir_all(&app_data).ok();
    }

    /// House Rules (decisions.md §11): a new character has every rule off, and a rule set on one
    /// character is saved beside that character only.
    #[test]
    fn house_rules_are_off_on_a_new_character_and_set_per_character() {
        let app_data = seeded("house-rules");
        let characters = app_data.join("characters");
        let aldric = characters.join("00000000-0000-0000-0000-000000000001");
        let elowen = characters.join("00000000-0000-0000-0000-000000000002");
        assert_eq!(load_character_custom_at_root(&aldric).unwrap().overrides, Overrides::default(), "a new character: every flag off");
        let on = CharacterCustomDto { overrides: Overrides { ignore_slot_limits: true, ..Default::default() }, ..Default::default() };
        save_character_custom_at_root(&aldric, &on, "2026-11-26T00:00:00Z").expect("Aldric's rule saves");
        assert!(load_character_custom_at_root(&aldric).unwrap().overrides.ignore_slot_limits, "A has it on");
        assert_eq!(load_character_custom_at_root(&elowen).unwrap().overrides, Overrides::default(), "B stays off");
        std::fs::remove_dir_all(&app_data).ok();
    }

    /// House rule HP at level-up (decisions.md §11, Q-3.2): each of the seven methods on a d10.
    #[test]
    fn hp_method_each_of_the_seven_on_a_d10() {
        let never = |_: u8| -> u8 { panic!("only the Random methods roll") };
        assert_eq!(HpMethod::UserRolled.level_up_result(10, Some(7), never), Ok(7), "User Rolled: the player's result");
        assert_eq!(HpMethod::Random.level_up_result(10, None, |die| { assert_eq!(die, 10); 3 }), Ok(3), "Random: the roll");
        assert_eq!(HpMethod::RandomHalfFloor.level_up_result(10, None, |_| 2), Ok(5), "Random, 50% floor: a 2 reads 5");
        assert_eq!(HpMethod::RandomHalfFloor.level_up_result(10, None, |_| 8), Ok(8), "Random, 50% floor: an 8 stays 8");
        assert_eq!(HpMethod::Average.level_up_result(10, None, never), Ok(5), "Average: 5.5 rounds down");
        assert_eq!(HpMethod::AverageRoundUp.level_up_result(10, None, never), Ok(6), "Average, round up: 6");
        assert_eq!(HpMethod::Maximum.level_up_result(10, None, never), Ok(10), "Maximum: the die");
        assert_eq!(HpMethod::Percentage.level_up_result(10, Some(75), never), Ok(7), "Percentage: 7.5 rounds down");
        assert_eq!(HpMethod::Percentage.level_up_result(10, Some(1), never), Ok(1), "Percentage: floor of 1");
        for refused in [(HpMethod::UserRolled, None), (HpMethod::UserRolled, Some(0)), (HpMethod::UserRolled, Some(11)), (HpMethod::Percentage, None), (HpMethod::Percentage, Some(0)), (HpMethod::Percentage, Some(101))] {
            assert!(refused.0.level_up_result(10, refused.1, never).is_err(), "{refused:?} is refused");
        }
    }

    /// Random, 50% floor: whatever the die shows, a d10 never gives below 5.
    #[test]
    fn hp_method_random_half_floor_never_below_5_on_a_d10() {
        for roll in 1..=10 {
            let result = HpMethod::RandomHalfFloor.level_up_result(10, None, |_| roll).unwrap();
            assert_eq!(result, roll.max(5), "a roll of {roll}");
        }
    }

    /// Q-E1.7-7 (`decisions.md §2.5`): a created item with a 154-character name saves whole, and the
    /// printed Gear block carries every word of it, wrapped over more than one line (its first and
    /// last word print at two heights). Typst raises no diagnostic.
    #[test]
    #[ignore = "slow"]
    fn custom_item_long_name_prints_whole_and_wrapped() {
        use crate::print::{render_sheet_pdf_at_root, Paper, PrintRequest, PrintSections};
        let app_data = seeded("long-name");
        let aldric = app_data.join("characters").join("00000000-0000-0000-0000-000000000001");
        let name = format!("Firstword{} Lastword", " wrapped".repeat(17));
        assert_eq!(name.chars().count(), 154);
        let request = CreateCustomItemRequest {
            character_id: "00000000-0000-0000-0000-000000000001".to_owned(),
            name: name.clone(),
            description: String::new(),
            weight_lbs: Some(1.0),
            price_gp: None,
            container_capacity_lbs: None,
            slot: None,
            saved_at: "2026-12-07T00:00:00Z".to_owned(),
            price_mode: crate::character_hub::PriceMode::Cashless,
        };
        let created = create_custom_item_at_root(&aldric, &request).expect("a long name is created");
        assert!(matches!(created, CreateCustomItemResponse::Created { .. }), "{created:?}");
        assert_eq!(load_character_custom_at_root(&aldric).unwrap().equipment.last().map(|record| record.name.clone()), Some(name.clone()), "the saved name is whole");
        let printed = PrintRequest { paper: Paper::A4, sections: Some(PrintSections::FIRST_TIME), campaigns: Vec::new() };
        let rendered = render_sheet_pdf_at_root(&aldric, &printed).expect("the sheet renders");
        assert!(rendered.warnings.is_empty(), "Typst reports no diagnostics: {:?}", rendered.warnings);
        let raw = pdf_extract::extract_text_from_mem(&rendered.pdf).expect("the PDF's text extracts");
        let bare: String = raw.split_whitespace().collect();
        let gear = &bare[bare.find("GearItem").expect("the Gear block")..bare.find("MoneyPP").expect("the Money block")];
        let whole: String = name.split_whitespace().collect();
        assert!(gear.contains(&whole), "the Gear block prints the whole name: {gear}");
        // The extracted text joins a wrapped cell into one line, so the wrap is read from where each
        // word sits: the name's first and last word print at two heights, in the Gear block and in
        // the Custom block alike.
        let doc = pdf_extract::Document::load_mem(&rendered.pdf).expect("the PDF parses");
        let mut words = WordHeights::default();
        pdf_extract::output_doc(&doc, &mut words).expect("the PDF's words extract");
        words.flush();
        let at = |wanted: &str| words.words.iter().filter(|(word, ..)| word.contains(wanted)).map(|(_, page, y)| (*page, *y)).collect::<Vec<_>>();
        let (first, last) = (at("Firstword"), at("Lastword"));
        assert_eq!((first.len(), last.len()), (2, 2), "the name prints twice (Gear, Custom)");
        for (first, last) in first.iter().zip(&last) {
            assert!(first.0 == last.0 && (first.1 - last.1).abs() > 1.0, "the name wraps: first word at {first:?}, last at {last:?}");
        }
        std::fs::remove_dir_all(&app_data).ok();
    }

    /// Each word of a PDF with its page and the height it prints at (the Starfinder print's wrap
    /// test reads it too).
    #[derive(Default)]
    pub(crate) struct WordHeights {
        pub(crate) words: Vec<(String, u32, f64)>,
        page: u32,
        word: String,
        y: f64,
    }

    impl WordHeights {
        pub(crate) fn flush(&mut self) {
            if !self.word.is_empty() {
                self.words.push((std::mem::take(&mut self.word), self.page, self.y));
            }
        }
    }

    impl pdf_extract::OutputDev for WordHeights {
        fn begin_page(&mut self, page: u32, _: &pdf_extract::MediaBox, _: Option<(f64, f64, f64, f64)>) -> Result<(), pdf_extract::OutputError> {
            self.flush();
            self.page = page;
            Ok(())
        }
        fn end_page(&mut self) -> Result<(), pdf_extract::OutputError> {
            self.flush();
            Ok(())
        }
        fn output_character(&mut self, trm: &pdf_extract::Transform, _: f64, _: f64, _: f64, text: &str) -> Result<(), pdf_extract::OutputError> {
            if text.trim().is_empty() || (!self.word.is_empty() && (trm.m32 - self.y).abs() > 1.0) {
                self.flush();
            }
            if !text.trim().is_empty() {
                if self.word.is_empty() {
                    self.y = trm.m32;
                }
                self.word.push_str(text.trim());
            }
            Ok(())
        }
        fn begin_word(&mut self) -> Result<(), pdf_extract::OutputError> {
            Ok(())
        }
        fn end_word(&mut self) -> Result<(), pdf_extract::OutputError> {
            self.flush();
            Ok(())
        }
        fn end_line(&mut self) -> Result<(), pdf_extract::OutputError> {
            self.flush();
            Ok(())
        }
    }

    /// Q-4.3: a file from another game system is refused with a message, and nothing is written.
    #[test]
    fn custom_items_exchange_refuses_a_starfinder_file_into_a_pathfinder_character() {
        let app_data = seeded("cross-system");
        let aldric = app_data.join("characters").join("00000000-0000-0000-0000-000000000001");
        let file = app_data.join("starfinder.json");
        let starfinder = CustomItemsFileDto { game_system: "starfinder-1e".to_owned(), items: vec![item("s1", "Laser Spoon", "")] };
        std::fs::write(&file, serde_json::to_string(&starfinder).unwrap()).unwrap();
        let before = load_character_custom_at_root(&aldric).unwrap();
        let refusal = import_custom_items_at_root(&aldric, &file, "2026-11-22T00:00:00Z").expect_err("a Starfinder file is refused");
        assert!(refusal.contains("starfinder-1e") && refusal.contains("pathfinder-1e"), "the message names both systems: {refusal}");
        assert_eq!(load_character_custom_at_root(&aldric).unwrap(), before, "nothing was imported");
        std::fs::remove_dir_all(&app_data).ok();
    }
}
