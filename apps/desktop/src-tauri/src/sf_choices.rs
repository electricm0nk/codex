//! Starfinder 1e feats, spells known and gear, chosen through the app (SD-37 E6.5a,
//! `docs/stc/stc-37-starfinder-1e/epic-breakdown.md` Epic E6): the one set of choices the
//! creation form, the level-up dialog and the Starfinder sheet's "Feats, spells and gear" dialog
//! all edit, read from the converted Starfinder package and saved as the `CharacterInput`
//! [`crate::sf_adapter`] reads.
//!
//! # What is offered, and where each answer comes from
//!
//! | Choice | Offered / checked by | Saved as |
//! |---|---|---|
//! | feats | every `feat` record of the package; each one's prerequisite is the record's own `applies`, evaluated by the engine for this character (its held set, with the chassis's base attack bonus) | `selected_feats` (the record ids; the theme and every other held pick are kept) |
//! | a chosen feat's own pick (Weapon Focus's weapon type) | the held set's discovery ([`crate::sf_creation::discover`]): a slot whose choosing rule is a chosen feat | rule choices `(feat, option)` |
//! | spells known | for each class the character casts with, each castable spell level: the engine's spells-known total ([`sf_spells`]) and its terms, and every spell record on that class's list at that level ([`crate::sf_sheet_print::spell_level_on`]) | `spells_selected` (`Known`; a selection saved another way is kept) |
//! | gear | every `equipment` record of the package, printed with its own `Price` row | `equipment_selections`, one per item: equipped (worn armour, a wielded weapon, an installed augmentation) or carried |
//! | upgrades and fusions on an item | every `equipment_modifier` record that fits the item ([`crate::sf_sheet_print::modifier_fits`]) | that selection's `applied_modifiers` |
//!
//! # What is computed, and what is printed
//!
//! The totals these choices reach are the engine's: [`sf_adapter::compute_sheet`] over the
//! character with the choices applied, and the preview returns its EAC, KAC, credits and bulk
//! rows. A loadout over the character's credits, an upgrade that does not fit, two worn armours
//! or a spell off the class's list is the engine's own refusal, by name, and blocks the save.
//!
//! How many feats a character may choose (STC-45 E6.4) is the advancement table's (one at 1st
//! level and one at every odd character level), plus every feat pool and feat-pool offer the held
//! set carries, plus the Custom tab's `feat_budget` add (the Pathfinder shape, `decisions.md` D-10).
//! More feats than that, a feat whose prerequisite the engine evaluates as not met, a feat taken
//! twice that is not repeatable, and more spells at a level than the engine's spells-known total
//! are refused by name; fewer feats or spells are listed, not blocking.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use codex::rules_core::character_input::{AbilityScores, ActiveState, AcquisitionMode, CharacterInput, EquipmentSelection, SelectedChoice, SkillAllocation, SpellSelection};
use codex::rules_core::pilot_compute::sf_chassis::SfChassisRefusal;
use codex::rules_core::pilot_compute::sf_defense::{self, SfHeld};
use codex::rules_core::pilot_compute::sf_abilities::{self, SfAbilityBuild, INCREASE_LEVELS};
use codex::rules_core::pilot_compute::sf_spells;
use codex::rules_core::pilot_compute::sf_skills;
use codex::rules_core::sheet_rule::{evaluate_applies, split_rule_id, Ability, EvalContext, SheetRule, SheetRulePackage};
#[cfg(test)]
use codex::saved_character::local_store::SavedCharacterStore;

use crate::character_hub::{DiagnosticDto, ExplanationDto};
use crate::sf_adapter;
use crate::sf_level_up::{
    character_level, finals, increase_selection, increase_set_id, recorded_increases, SfSkillRanksDto, INCREASE_RECORD,
    REFUSED_INCREASE_NOT_DUE, REFUSED_INCREASE_NOT_FOUR_DIFFERENT, REFUSED_SKILL_RANKS, REFUSED_SKILL_UNKNOWN, SRD_ACQUIRING_SKILLS,
};
use crate::sf_creation::{self, ability_code, parse_ability, pick_problems, ABILITIES, SfCreateResponse, SfCreationSlotDto, SfOptionDto, SfPickDto, NOT_CHOSEN_YET};
use crate::sf_sheet_print::{modifier_fits, spell_level_on, stat_row};

/// A change to a level's increase reaches a later due level that has no record (a file saved before the record).
pub const REFUSED_INCREASE_NOT_RECORDED: &str = "sf_choices.increase_not_recorded";
/// A change would undo an increase step that was only estimated from the final score (a stated level of
/// a file saved before the record, an ability at 18 or more, where +1 and +2 cannot be told apart).
pub const REFUSED_INCREASE_ESTIMATED: &str = "sf_choices.increase_estimated";
/// `selected_choices` set marking a level whose recorded steps are estimates (selection = the level).
const INCREASE_ESTIMATED: &str = "sf.ability_increase_estimated";
pub const REFUSED_NOT_A_FEAT: &str = "sf_choices.not_a_feat";
pub const REFUSED_FEAT_PREREQUISITE: &str = "sf_choices.feat_prerequisite";
pub const REFUSED_FEAT_TWICE: &str = "sf_choices.feat_twice";
pub const REFUSED_FEATS_OVER_COUNT: &str = "sf_choices.feats_over_count";
pub const REFUSED_SPELL_NOT_OFFERED: &str = "sf_choices.spell_not_offered";
pub const REFUSED_SPELLS_OVER_KNOWN: &str = "sf_choices.spells_over_known";
pub const REFUSED_NOT_EQUIPMENT: &str = "sf_choices.not_equipment";
pub const REFUSED_MODIFIER_NOT_OFFERED: &str = "sf_choices.modifier_not_offered";

/// The totals the preview returns: the ones gear and feats reach on the sheet.
pub const TOTAL_ROWS: [&str; 6] = ["sf.eac", "sf.kac", "sf.credits.starting", "sf.credits.spent", "sf.credits.remaining", "sf.bulk"];

const SRD_FEATS: &str = "SRD Table 2-4: Character Advancement (https://www.aonsrd.com/Rules.aspx?ID=56)";

/// One spell known: the class it is known through and the spell record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfSpellPickDto {
    pub class_id: String,
    pub spell_id: String,
}

/// One item the character has: equipped (worn, wielded, installed) or carried, with the
/// upgrades and fusions applied to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfGearDto {
    pub item_id: String,
    #[serde(default)]
    pub equipped: bool,
    #[serde(default)]
    pub modifiers: Vec<String>,
}

/// The character's feats, the feats' own picks, spells known and gear.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfChoicesDto {
    #[serde(default)]
    pub feats: Vec<String>,
    #[serde(default)]
    pub feat_picks: Vec<SfPickDto>,
    #[serde(default)]
    pub spells: Vec<SfSpellPickDto>,
    #[serde(default)]
    pub gear: Vec<SfGearDto>,
    /// Every pick the class, race or theme gave (`(choosing rule, option)`), the sheet dialog's
    /// whole set: `None` (the creation form and the level-up, which ask their own picks) keeps
    /// the saved ones.
    #[serde(default)]
    pub class_picks: Option<Vec<SfPickDto>>,
    /// The ranks in every skill (`skill_allocations`), the creation form's ranks step and the sheet's
    /// "Skill ranks" dialog: `None` (the level-up, which adds its own) keeps the saved ranks.
    #[serde(default)]
    pub skill_ranks: Option<Vec<SfSkillRanksDto>>,
    /// The four scores each ability increase raised, by character level (the sheet dialog's "Ability
    /// increases"): `None` (the creation form, the level-up) keeps the saved ones. A changed level is
    /// undone with every later level's and replayed by the engine's step.
    #[serde(default)]
    pub ability_increases: Option<Vec<SfIncreaseDto>>,
}

/// The four different abilities (`STR`) the increase at character level `level` raises.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfIncreaseDto {
    pub level: u8,
    pub abilities: Vec<String>,
}

/// One ability increase the character has reached: recorded or "not recorded" (a file saved before the record).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfIncreaseRowDto {
    pub level: u8,
    pub recorded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfFeatOptionDto {
    pub id: String,
    pub label: String,
    /// The engine's evaluation of the feat's prerequisite for this character.
    pub eligible: bool,
    pub repeatable: bool,
}

/// One castable spell level of one class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfSpellLevelChoiceDto {
    pub class_id: String,
    pub class_label: String,
    pub level: u8,
    /// The engine's spells-known total at this level.
    pub known: i64,
    /// Its terms, in the engine's words (`Mystic spells known 4`, a connection's spell).
    pub known_terms: Vec<String>,
    /// The spells chosen at this level, in choice order.
    pub chosen: Vec<SfOptionDto>,
    /// Every spell on the class's list at this level.
    pub options: Vec<SfOptionDto>,
}

/// One item of the gear, by its position in [`SfChoicesDto::gear`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfGearLineDto {
    pub position: usize,
    pub item_id: String,
    pub label: String,
    pub equipped: bool,
    pub modifiers: Vec<SfOptionDto>,
    /// Every upgrade, fusion or material that fits this item.
    pub modifier_options: Vec<SfOptionDto>,
}

/// One equipment record the gear picker offers, with its own printed price.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfEquipmentOptionDto {
    pub id: String,
    pub label: String,
    /// The record's `Price` row as it states it (credits); `None` when it states none.
    pub price: Option<String>,
}

/// The choices' next state: the lists, the totals they reach and every problem.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfChoicesPreviewDto {
    /// The choices this preview is for (the saved character's when none were sent).
    pub chosen: SfChoicesDto,
    /// The feats the character's rules grant, printed: the advancement table's rule and every
    /// feat pool or feat pick the held set carries.
    pub feat_rules: Vec<String>,
    /// How many feats the character may choose: advancement, feat pools and the Custom tab's add.
    #[serde(default)]
    pub feats_allowed: i64,
    pub feats: Vec<SfOptionDto>,
    pub feat_options: Vec<SfFeatOptionDto>,
    /// The picks a chosen feat asks for (Weapon Focus: a weapon type).
    pub feat_slots: Vec<SfCreationSlotDto>,
    /// The picks the class, race and theme ask for, each with its options and count, changed in
    /// the sheet dialog (empty in the creation and level-up previews, which ask them themselves).
    #[serde(default)]
    pub class_slots: Vec<SfCreationSlotDto>,
    pub spell_levels: Vec<SfSpellLevelChoiceDto>,
    pub gear: Vec<SfGearLineDto>,
    /// [`TOTAL_ROWS`], the engine's values with the choices applied.
    pub totals: Vec<ExplanationDto>,
    pub problems: Vec<DiagnosticDto>,
    /// Every skill, with the ranks held and the most one skill may hold (the character level).
    #[serde(default)]
    pub skills: Vec<SfSkillRowDto>,
    /// The printed lines the ranks stand beside: each class's `Skill ranks per level` row and the
    /// per-skill maximum. No point total is computed.
    #[serde(default)]
    pub skill_lines: Vec<String>,
    /// Every ability increase the character level has reached, and whether it is recorded.
    #[serde(default)]
    pub increases: Vec<SfIncreaseRowDto>,
    /// The six final ability scores, the engine's rows (`sf.ability_score.*`).
    #[serde(default)]
    pub ability_scores: Vec<ExplanationDto>,
}

/// One skill of the ranks step and the sheet's "Skill ranks" dialog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfSkillRowDto {
    /// Package skill id (`athletics`).
    pub skill: String,
    pub label: String,
    pub ranks: i64,
    /// The most ranks one skill may hold: the character level.
    pub max_ranks: i64,
    /// The engine's class-skill verdict for this character.
    pub class_skill: bool,
}

fn problem(id: &str, message: impl Into<String>) -> DiagnosticDto {
    DiagnosticDto { id: id.to_owned(), message: message.into(), claim_blocking: true }
}

fn refusal_problem(refusal: &SfChassisRefusal) -> DiagnosticDto {
    problem(refusal.id, refusal.message.clone())
}

fn kind_of(id: &str) -> &str {
    split_rule_id(id).1
}

fn is_feat_id(id: &str) -> bool {
    !id.contains('#') && kind_of(id) == "feat"
}

/// A pick a class, race or theme rule asks for: a choice saved under a package rule id
/// (`<book>:<kind>:<slug>`), not the class's key ability (`(class, STR)`) and not a choice of
/// another kind the save carries (`market.credits_adjustment`).
fn is_class_pick(id: &str) -> bool {
    let (book, kind, slug) = split_rule_id(id);
    !book.is_empty() && !slug.is_empty() && !kind.is_empty() && kind != "class"
}

fn label_of(package: &SheetRulePackage, id: &str) -> String {
    package.rule(id).map_or_else(|| id.to_owned(), |r| r.label.clone())
}

/// The choices a saved character holds.
pub fn choices_of(input: &CharacterInput) -> SfChoicesDto {
    let chosen = &input.chosen;
    let feats: Vec<String> = chosen.selected_feats.iter().filter(|id| is_feat_id(id)).cloned().collect();
    SfChoicesDto {
        feat_picks: chosen
            .selected_choices
            .iter()
            .filter(|c| feats.contains(&c.choice_set_id))
            .map(|c| SfPickDto { slot_id: c.choice_set_id.clone(), option_id: c.selection_id.clone() })
            .collect(),
        class_picks: Some(
            chosen
                .selected_choices
                .iter()
                .filter(|c| is_class_pick(&c.choice_set_id) && !feats.contains(&c.choice_set_id))
                .map(|c| SfPickDto { slot_id: c.choice_set_id.clone(), option_id: c.selection_id.clone() })
                .collect(),
        ),
        // The preview's `skills` rows carry the ranks; `None` here keeps them when the choices are sent back.
        skill_ranks: None,
        // `None` when the file records no increase: nothing to keep or show.
        ability_increases: Some(recorded_increases(input))
            .filter(|r| !r.is_empty())
            .map(|r| r.into_iter().map(|(level, steps)| SfIncreaseDto { level, abilities: steps.iter().map(|(a, _)| ability_code(*a).to_owned()).collect() }).collect()),
        feats,
        spells: chosen
            .spells_selected
            .iter()
            .filter(|s| s.acquisition_mode == AcquisitionMode::Known)
            .map(|s| SfSpellPickDto { class_id: s.source_class_id.clone(), spell_id: s.spell_id.clone() })
            .collect(),
        gear: chosen
            .equipment_selections
            .iter()
            .filter(|s| s.active_state != ActiveState::Absent)
            .map(|s| SfGearDto {
                item_id: s.item_id.clone(),
                equipped: s.active_state == ActiveState::EquippedActive,
                modifiers: s.applied_modifiers.clone(),
            })
            .collect(),
    }
}

/// The saved `skill_allocations` of `ranks`; a skill with 0 ranks is not saved.
pub(crate) fn allocations_of(ranks: &[SfSkillRanksDto]) -> Vec<SkillAllocation> {
    // A rank count outside 0..=255 is kept as 255, which the per-skill maximum refuses (the level-up's rule).
    ranks
        .iter()
        .filter(|r| r.ranks != 0)
        .map(|r| SkillAllocation { skill_id: r.skill.clone(), ranks: u8::try_from(r.ranks).unwrap_or(u8::MAX) })
        .collect()
}

/// `input` with its feats, the feats' picks, its spells known and its gear replaced by
/// `choices`. Everything else -- the theme and every other held pick, a spell saved another
/// way, a selection marked absent -- is kept.
pub fn apply(input: &CharacterInput, choices: &SfChoicesDto) -> CharacterInput {
    let mut out = input.clone();
    let chosen = &mut out.chosen;
    let old_feats: BTreeSet<String> = chosen.selected_feats.iter().filter(|id| is_feat_id(id)).cloned().collect();
    chosen.selected_feats.retain(|id| !is_feat_id(id));
    chosen.selected_feats.extend(choices.feats.iter().cloned());
    chosen
        .selected_choices
        .retain(|c| !old_feats.contains(&c.choice_set_id) && !choices.feats.contains(&c.choice_set_id));
    chosen.selected_choices.extend(
        choices.feat_picks.iter().map(|p| SelectedChoice { choice_set_id: p.slot_id.clone(), selection_id: p.option_id.clone() }),
    );
    if let Some(class_picks) = &choices.class_picks {
        chosen.selected_choices.retain(|c| !is_class_pick(&c.choice_set_id) || choices.feats.contains(&c.choice_set_id));
        chosen.selected_choices.extend(
            class_picks.iter().map(|p| SelectedChoice { choice_set_id: p.slot_id.clone(), selection_id: p.option_id.clone() }),
        );
    }
    if let Some(ranks) = &choices.skill_ranks {
        chosen.skill_allocations = allocations_of(ranks);
    }
    chosen.spells_selected.retain(|s| s.acquisition_mode != AcquisitionMode::Known);
    chosen.spells_selected.extend(choices.spells.iter().map(|s| SpellSelection {
        spell_id: s.spell_id.clone(),
        source_class_id: s.class_id.clone(),
        acquisition_mode: AcquisitionMode::Known,
    }));
    chosen.equipment_selections.retain(|s| s.active_state == ActiveState::Absent);
    chosen.equipment_selections.extend(choices.gear.iter().map(|g| {
        let active_state = if g.equipped { ActiveState::EquippedActive } else { ActiveState::SelectedInactive };
        EquipmentSelection {
            item_id: g.item_id.clone(),
            equipped_or_active: g.equipped,
            active_state,
            applied_modifiers: g.modifiers.clone(),
        }
    }));
    out
}

/// Every equipment record the gear picker offers, in name order, each with its own `Price` row.
pub fn equipment_options(package: &SheetRulePackage) -> Vec<SfEquipmentOptionDto> {
    let mut out: Vec<SfEquipmentOptionDto> = package
        .rules_of_kind("equipment")
        .filter(|r| !r.id.contains('#'))
        .map(|r| SfEquipmentOptionDto { id: r.id.clone(), label: r.label.clone(), price: stat_row(r, "Price").map(|p| p.trim().to_owned()) })
        .collect();
    out.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
    out
}

/// Every `equipment_modifier` record that fits `item`, in name order.
fn modifier_options(package: &SheetRulePackage, item: &SheetRule) -> Vec<SfOptionDto> {
    let mut out: Vec<SfOptionDto> = package
        .rules_of_kind("equipment_modifier")
        .filter(|m| !m.id.contains('#') && modifier_fits(item, m).is_ok())
        .map(|m| SfOptionDto { id: m.id.clone(), label: m.label.clone() })
        .collect();
    out.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
    out
}

/// The feat options and their prerequisite gates, evaluated over the held set with the
/// chassis's base attack bonus (the readers' held set leaves the fact at 0; the chassis computes it).
fn feat_options(package: &SheetRulePackage, sf: &SfHeld, base_attack: i64) -> Vec<SfFeatOptionDto> {
    let mut facts = sf.facts.clone();
    facts.base_attack = base_attack;
    let mut out: Vec<SfFeatOptionDto> = package
        .rules_of_kind("feat")
        .filter(|r| !r.id.contains('#'))
        .map(|r| SfFeatOptionDto {
            id: r.id.clone(),
            label: r.label.clone(),
            eligible: evaluate_applies(&r.applies, &sf.held, package, &facts, EvalContext::default()).includes(),
            repeatable: r.repeatable,
        })
        .collect();
    out.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
    out
}

fn held_of(package: &SheetRulePackage, input: &CharacterInput) -> Result<(sf_defense::SfBuild, SfHeld), SfChassisRefusal> {
    let (build, _) = sf_adapter::build_from_input(package, input)?;
    let held = sf_defense::held(package, &build)?;
    Ok((build, held))
}

/// The choices' next state for `input`, the character with the choices applied ([`apply`]).
pub fn preview(package: &SheetRulePackage, input: &CharacterInput) -> SfChoicesPreviewDto {
    preview_with_feat_grants(package, input, 0)
}

/// The Custom tab's `feat_budget` add of the saved character at `root`.
pub(crate) fn feat_grants_at_root(root: &Path) -> i64 {
    crate::character_custom::feat_grants(&crate::character_custom::custom_or_empty(root)).iter().map(|(n, _)| *n).sum()
}

/// [`preview`] with `feat_grants` more feats (the Custom tab's add) in the feats count.
pub fn preview_with_feat_grants(package: &SheetRulePackage, input: &CharacterInput, feat_grants: i64) -> SfChoicesPreviewDto {
    let chosen = choices_of(input);
    let mut out = SfChoicesPreviewDto {
        chosen: chosen.clone(),
        feat_rules: vec![format!("Character feats: one at 1st level and one at every odd character level ({SRD_FEATS})")],
        feats_allowed: 0,
        feats: chosen.feats.iter().map(|id| SfOptionDto { id: id.clone(), label: label_of(package, id) }).collect(),
        feat_options: Vec::new(),
        feat_slots: Vec::new(),
        class_slots: Vec::new(),
        spell_levels: Vec::new(),
        gear: Vec::new(),
        totals: Vec::new(),
        problems: Vec::new(),
        skills: Vec::new(),
        skill_lines: Vec::new(),
        increases: {
            let recorded = recorded_increases(input);
            INCREASE_LEVELS.iter().filter(|l| **l <= character_level(input)).map(|l| SfIncreaseRowDto { level: *l, recorded: recorded.contains_key(l) }).collect()
        },
        ability_scores: Vec::new(),
    };

    // Gear: each item a package equipment record, each modifier one that fits it.
    for (position, gear) in chosen.gear.iter().enumerate() {
        let item = package.rule(&gear.item_id).filter(|r| kind_of(&r.id) == "equipment" && !r.id.contains('#'));
        let Some(item) = item else {
            out.problems.push(problem(REFUSED_NOT_EQUIPMENT, format!("{}: not a Starfinder equipment record", gear.item_id)));
            continue;
        };
        let options = modifier_options(package, item);
        for id in &gear.modifiers {
            if !options.iter().any(|o| &o.id == id) {
                out.problems.push(problem(REFUSED_MODIFIER_NOT_OFFERED, format!("{id}: not an upgrade, fusion or material that fits {}", item.label)));
            }
        }
        out.gear.push(SfGearLineDto {
            position,
            item_id: item.id.clone(),
            label: item.label.clone(),
            equipped: gear.equipped,
            modifiers: gear.modifiers.iter().map(|id| SfOptionDto { id: id.clone(), label: label_of(package, id) }).collect(),
            modifier_options: options,
        });
    }

    // Feats: each a package feat record, its prerequisite met, taken once unless repeatable.
    for id in &chosen.feats {
        if !package.rule(id).is_some_and(|r| is_feat_id(&r.id)) {
            out.problems.push(problem(REFUSED_NOT_A_FEAT, format!("{id}: not a Starfinder feat record")));
        }
    }
    let unknown = out.problems.iter().any(|p| p.id == REFUSED_NOT_A_FEAT || p.id == REFUSED_NOT_EQUIPMENT);
    let held = if unknown { None } else { Some(held_of(package, input)) };
    let sheet = if unknown { None } else { Some(sf_adapter::compute_sheet(package, input)) };
    match (&held, &sheet) {
        (Some(Ok((build, sf))), Some(sheet)) => {
            let base_attack = match sheet {
                Ok(s) => s.chassis.base_attack_bonus.total,
                Err(_) => sf_chassis_bab(package, build),
            };
            out.feat_options = feat_options(package, sf, base_attack);
            let mut seen = BTreeSet::new();
            for id in &chosen.feats {
                let Some(option) = out.feat_options.iter().find(|o| &o.id == id) else { continue };
                if !option.eligible {
                    out.problems.push(problem(REFUSED_FEAT_PREREQUISITE, format!("{}: its prerequisite is not met by this character", option.label)));
                }
                if !seen.insert(id.clone()) && !option.repeatable {
                    out.problems.push(problem(REFUSED_FEAT_TWICE, format!("{}: taken twice; it is not repeatable", option.label)));
                }
            }
            let counts = sf_creation::pool_counts(package, sf);
            let found = sf_creation::discover(package, sf, &counts);
            out.feat_rules.extend(found.chosen_on_the_sheet.iter().cloned());
            let level: i64 = input.chosen.class_levels.iter().map(|c| i64::from(c.level)).sum::<i64>().max(1);
            let advancement = (level + 1) / 2;
            out.feats_allowed = advancement + found.feat_picks + feat_grants;
            let n = chosen.feats.len() as i64;
            let terms = format!("advancement {advancement}, feat pools {}, Custom tab {feat_grants}", found.feat_picks);
            if n > out.feats_allowed {
                out.problems.push(problem(REFUSED_FEATS_OVER_COUNT, format!("Feats: {n} chosen; {} allowed ({terms})", out.feats_allowed)));
            } else if n < out.feats_allowed {
                out.problems.push(DiagnosticDto {
                    id: NOT_CHOSEN_YET.to_owned(),
                    message: format!("Feats: choose {} ({n} chosen; {terms})", out.feats_allowed),
                    claim_blocking: false,
                });
            }
            let (feat_slots, class_slots) = found.slots.into_iter().partition(|s| chosen.feats.contains(&s.slot_id));
            out.feat_slots = feat_slots;
            out.class_slots = class_slots;
            out.problems.extend(pick_problems(&chosen.feat_picks, &out.feat_slots));
            // The class's key-ability pick (`Class ~ Soldier`) is the form's key ability, kept as saved.
            let class_picks: Vec<SfPickDto> = chosen
                .class_picks
                .iter()
                .flatten()
                .filter(|p| !found.key_ability_slots.iter().any(|(id, _)| id == &p.slot_id))
                .cloned()
                .collect();
            out.problems.extend(pick_problems(&class_picks, &out.class_slots));
            spell_levels(package, build, sf, &chosen, &mut out);
            skill_rows(package, input, build, sf, sheet.as_ref().ok().map(|s| &s.skills), level, &mut out);
        }
        (Some(Err(refusal)), _) => out.problems.push(refusal_problem(refusal)),
        _ => {}
    }

    match sheet {
        Some(Ok(sheet)) => {
            let rows = sheet.explanations();
            out.totals = TOTAL_ROWS
                .iter()
                .filter_map(|id| rows.iter().find(|e| e.id == *id))
                .map(|e| ExplanationDto { id: e.id.clone(), value: e.value, detail: e.detail.clone() })
                .collect();
            out.ability_scores = rows
                .iter()
                .filter(|e| e.id.starts_with("sf.ability_score."))
                .map(|e| ExplanationDto { id: e.id.clone(), value: e.value, detail: e.detail.clone() })
                .collect();
        }
        Some(Err(refusal)) if !out.problems.iter().any(|p| p.id == refusal.id) => out.problems.push(refusal_problem(&refusal)),
        Some(Err(_)) | None => {}
    }
    out
}

/// Every skill with its ranks, the maximum (the character level, SRD Acquiring Skills) and the
/// engine's class-skill verdict; each class's printed `Skill ranks per level` row; and the
/// level-up's refusals: ranks in a skill that is not one, more ranks in one skill than the level.
fn skill_rows(
    package: &SheetRulePackage,
    input: &CharacterInput,
    build: &sf_defense::SfBuild,
    sf: &SfHeld,
    computed: Option<&sf_skills::SfSkills>,
    level: i64,
    out: &mut SfChoicesPreviewDto,
) {
    let classes = &input.chosen.class_levels;
    for class in classes {
        for line in crate::sf_level_up::class_lines(package, &class.class_id).into_iter().filter(|l| l.starts_with("Skill ranks per level")) {
            out.skill_lines.push(if classes.len() > 1 { format!("{}: {line}", label_of(package, &class.class_id)) } else { line });
        }
    }
    out.skill_lines.push(format!("Ranks in one skill: at most the character level, {level} ({SRD_ACQUIRING_SKILLS})"));
    // The sheet's own skills when it computed (no second pass); the skills alone when it refused.
    let fallback;
    let skills = match computed {
        Some(skills) => skills,
        None => match sf_skills::compute_with(package, build, sf) {
            Ok(skills) => {
                fallback = skills;
                &fallback
            }
            Err(_) => return,
        },
    };
    let ranks_of = |skill: &str| input.chosen.skill_allocations.iter().filter(|a| a.skill_id == skill).map(|a| i64::from(a.ranks)).sum::<i64>();
    let mut rows: Vec<SfSkillRowDto> = skills
        .skills
        .iter()
        .map(|s| SfSkillRowDto { skill: s.skill.clone(), label: s.label.clone(), ranks: ranks_of(&s.skill), max_ranks: level, class_skill: s.class_skill })
        .collect();
    rows.sort_by(|a, b| a.label.cmp(&b.label));
    for a in &input.chosen.skill_allocations {
        if !rows.iter().any(|r| r.skill == a.skill_id) {
            out.problems.push(problem(REFUSED_SKILL_UNKNOWN, format!("{}: not a Starfinder skill", a.skill_id)));
        }
    }
    for row in rows.iter().filter(|r| r.ranks > r.max_ranks) {
        out.problems.push(problem(
            REFUSED_SKILL_RANKS,
            format!("{}: {} ranks at character level {level}; at most {} ({SRD_ACQUIRING_SKILLS})", row.label, row.ranks, row.max_ranks),
        ));
    }
    out.skills = rows;
}

/// The chassis's base attack bonus when the full sheet refuses (an over-budget loadout still
/// shows which feats the character qualifies for).
fn sf_chassis_bab(package: &SheetRulePackage, build: &sf_defense::SfBuild) -> i64 {
    codex::rules_core::pilot_compute::sf_chassis::compute(package, &build.chassis).map_or(0, |c| c.base_attack_bonus.total)
}

/// The castable spell levels of every class the character casts with, the spells chosen at
/// each, and the problems: a spell not on a held class's list, more than the engine's total.
fn spell_levels(package: &SheetRulePackage, build: &sf_defense::SfBuild, sf: &SfHeld, chosen: &SfChoicesDto, out: &mut SfChoicesPreviewDto) {
    let casting = match sf_spells::compute_with(package, build, sf) {
        Ok(casting) => casting,
        Err(refusal) => {
            out.problems.push(refusal_problem(&refusal));
            return;
        }
    };
    let spells: Vec<&SheetRule> = package.rules_of_kind("spell").filter(|r| !r.id.contains('#')).collect();
    let mut placed: BTreeSet<usize> = BTreeSet::new();
    for class in &casting {
        let slug = split_rule_id(&class.class).2.to_string();
        let class_label = label_of(package, &class.class);
        for level in class.levels.iter().filter(|l| l.castable()) {
            let known = level.known.as_ref().expect("castable");
            let mut options: Vec<SfOptionDto> = spells
                .iter()
                .filter(|s| spell_level_on(s, &slug) == Some(level.level))
                .map(|s| SfOptionDto { id: s.id.clone(), label: s.label.clone() })
                .collect();
            options.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
            let mut picked = Vec::new();
            for (i, pick) in chosen.spells.iter().enumerate() {
                if pick.class_id == class.class && options.iter().any(|o| o.id == pick.spell_id) {
                    placed.insert(i);
                    picked.push(SfOptionDto { id: pick.spell_id.clone(), label: label_of(package, &pick.spell_id) });
                }
            }
            let n = picked.len() as i64;
            if n > known.total {
                out.problems.push(problem(
                    REFUSED_SPELLS_OVER_KNOWN,
                    format!("{class_label} level {} spells: {n} chosen; {} known", level.level, known.total),
                ));
            } else if n < known.total {
                out.problems.push(DiagnosticDto {
                    id: NOT_CHOSEN_YET.to_owned(),
                    message: format!("{class_label} level {} spells: choose {} ({n} chosen)", level.level, known.total),
                    claim_blocking: false,
                });
            }
            out.spell_levels.push(SfSpellLevelChoiceDto {
                class_id: class.class.clone(),
                class_label: class_label.clone(),
                level: level.level,
                known: known.total,
                known_terms: known.terms.iter().map(|t| format!("{} {}", t.label, t.value)).collect(),
                chosen: picked,
                options,
            });
        }
    }
    for (i, pick) in chosen.spells.iter().enumerate() {
        if !placed.contains(&i) {
            out.problems.push(problem(
                REFUSED_SPELL_NOT_OFFERED,
                format!("{}: not a spell this character's {} can know", pick.spell_id, label_of(package, &pick.class_id)),
            ));
        }
    }
}

/// Whether nothing in the preview blocks a save.
pub fn blocked(preview: &SfChoicesPreviewDto) -> bool {
    preview.problems.iter().any(|p| p.claim_blocking)
}

/// The sheet dialog's request: the saved character and, once the player has changed anything,
/// the whole set of choices.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfChoicesRequest {
    #[serde(default)]
    pub character_id: String,
    #[serde(default)]
    pub saved_at: String,
    #[serde(default)]
    pub choices: Option<SfChoicesDto>,
}

/// The scores at creation each held row gives (race, theme, picks; no point buy, before any
/// increase), from the engine's own score computation.
fn creation_adjustments(package: &SheetRulePackage, input: &CharacterInput) -> Option<[i64; 6]> {
    let (build, _) = sf_adapter::build_from_input(package, input).ok()?;
    let level: i64 = build.chassis.classes.iter().map(|(_, l)| i64::from(*l)).sum();
    // The adjustments are read before the increases; any four scores answer the levels reached.
    let increases = INCREASE_LEVELS
        .iter()
        .filter(|&&at| i64::from(at) <= level)
        .map(|&at| (at, vec![Ability::Str, Ability::Dex, Ability::Con, Ability::Int]))
        .collect();
    sf_abilities::compute(package, &build, &SfAbilityBuild { point_buy: [0; 6], increases }).ok().map(|s| s.at_creation)
}

/// `input` with the dialog's `choices` applied ([`apply`]); a changed pick that adjusts an ability
/// score moves the saved (final) score by the difference of the engine's adjustment rows, and a
/// changed ability increase is replayed ([`replay_increases`]); its refusal comes back as the problem.
/// shortcut: a pick change that moves a base score across 17 does not re-derive the recorded increases'
/// steps; replay them from the records if that case is reported.
fn with_choices(package: &SheetRulePackage, input: &CharacterInput, choices: &SfChoicesDto) -> (CharacterInput, Vec<DiagnosticDto>) {
    let mut out = apply(input, choices);
    if let (Some(before), Some(after)) = (creation_adjustments(package, input), creation_adjustments(package, &out)) {
        let s = &mut out.chosen.ability_scores;
        for (i, score) in [&mut s.strength, &mut s.dexterity, &mut s.constitution, &mut s.intelligence, &mut s.wisdom, &mut s.charisma]
            .into_iter()
            .enumerate()
        {
            *score += i16::try_from(after[i] - before[i]).unwrap_or(0);
        }
    }
    let mut problems = Vec::new();
    if let Some(requested) = &choices.ability_increases {
        match replay_increases(&out, requested) {
            Ok(next) => out = next,
            Err(refused) => problems.push(refused),
        }
    }
    (out, problems)
}

fn ability_index(a: Ability) -> usize {
    ABILITIES.iter().position(|(x, _, _)| *x == a).expect("one of the six")
}

/// `input` with the increases in `requested` taken. A level whose four scores differ from its record
/// is undone with every later due level's recorded steps (the final scores less each step), the new
/// four applied and the later levels replayed, each step the engine's `increase_term` (+2, +1 at 17 or
/// more). A level with no record (a file saved before it) is only recorded: the final scores already
/// hold it, so stating it moves none. Refused by name: a level not due, not four different scores, and
/// a change that reaches a later due level with no record.
/// A step stated from "not recorded" is read from the final score (2, or 1 above 18); at 18 or more that
/// is a guess, so the level is marked estimated and a change that would undo it is refused by name.
/// shortcut: below 18 the estimate (+2) is taken as exact; a score also moved by a pick is not told apart.
fn replay_increases(input: &CharacterInput, requested: &[SfIncreaseDto]) -> Result<CharacterInput, DiagnosticDto> {
    let level = character_level(input);
    let saved = recorded_increases(input);
    let mut wanted: BTreeMap<u8, Vec<Ability>> = BTreeMap::new();
    for r in requested {
        if !INCREASE_LEVELS.contains(&r.level) || r.level > level {
            return Err(problem(REFUSED_INCREASE_NOT_DUE, format!("character level {level} has no ability increase at level {} (they come at {INCREASE_LEVELS:?})", r.level)));
        }
        let abilities: Vec<Ability> = r.abilities.iter().filter_map(|a| parse_ability(a)).collect();
        let distinct: BTreeSet<usize> = abilities.iter().map(|a| ability_index(*a)).collect();
        if abilities.len() != r.abilities.len() || distinct.len() != sf_abilities::SCORES_PER_INCREASE || abilities.len() != distinct.len() {
            return Err(problem(
                REFUSED_INCREASE_NOT_FOUR_DIFFERENT,
                format!("the level {} increase chose {:?}: it raises {} different scores", r.level, r.abilities, sf_abilities::SCORES_PER_INCREASE),
            ));
        }
        wanted.insert(r.level, abilities);
    }
    let same = |a: &[Ability], b: &[(Ability, i64)]| a.iter().map(|x| ability_index(*x)).collect::<BTreeSet<_>>() == b.iter().map(|(x, _)| ability_index(*x)).collect();
    let from = wanted.iter().filter(|(l, a)| saved.get(*l).is_some_and(|s| !same(a, s))).map(|(l, _)| *l).min();
    let mut out = input.clone();
    let mut records = saved.clone();
    let mut estimated: BTreeSet<u8> = input
        .chosen
        .selected_choices
        .iter()
        .filter(|c| c.choice_set_id == INCREASE_ESTIMATED)
        .filter_map(|c| c.selection_id.parse().ok())
        .collect();
    if let Some(from) = from {
        let due: Vec<u8> = INCREASE_LEVELS.iter().copied().filter(|l| (from..=level).contains(l)).collect();
        if let Some(missing) = due.iter().find(|l| !saved.contains_key(l)) {
            return Err(problem(
                REFUSED_INCREASE_NOT_RECORDED,
                format!("the level {from} increase cannot change: the level {missing} increase is not recorded (state it first)"),
            ));
        }
        if let Some(guess) = due.iter().find(|l| estimated.contains(l)) {
            return Err(problem(
                REFUSED_INCREASE_ESTIMATED,
                format!("the level {from} increase cannot change: the level {guess} increase was stated from a file saved before the record, and its steps are not exact"),
            ));
        }
        let mut scores = finals(input);
        for l in &due {
            for (a, step) in &saved[l] {
                scores[ability_index(*a)] -= step;
            }
        }
        for l in &due {
            let abilities = wanted.get(l).cloned().unwrap_or_else(|| saved[l].iter().map(|(a, _)| *a).collect());
            let mut record = Vec::new();
            for a in abilities {
                let term = sf_abilities::increase_term(scores[ability_index(a)], *l);
                scores[ability_index(a)] += term.value;
                record.push((a, term.value));
            }
            records.insert(*l, record);
        }
        let s = scores.map(|v| i16::try_from(v).unwrap_or(i16::MAX));
        out.chosen.ability_scores = AbilityScores { strength: s[0], dexterity: s[1], constitution: s[2], intelligence: s[3], wisdom: s[4], charisma: s[5] };
    }
    let now = finals(input);
    for (l, abilities) in wanted.iter().filter(|(l, _)| !saved.contains_key(*l)) {
        if abilities.iter().any(|a| now[ability_index(*a)] >= 18) {
            estimated.insert(*l);
        }
        records.insert(*l, abilities.iter().map(|a| (*a, sf_abilities::increase_term(now[ability_index(*a)] - 2, *l).value)).collect());
    }
    out.chosen.selected_choices.retain(|c| c.choice_set_id != INCREASE_ESTIMATED && !c.choice_set_id.starts_with(&format!("{INCREASE_RECORD}.")));
    out.chosen.selected_choices.extend(estimated.iter().map(|l| SelectedChoice { choice_set_id: INCREASE_ESTIMATED.into(), selection_id: l.to_string() }));
    for (l, record) in &records {
        out.chosen
            .selected_choices
            .extend(record.iter().map(|(a, step)| SelectedChoice { choice_set_id: increase_set_id(*l), selection_id: increase_selection(*a, *step) }));
    }
    Ok(out)
}

/// The dialog's next state for the saved character at `root`.
pub fn preview_at_root(package: &SheetRulePackage, root: &Path, request: &SfChoicesRequest) -> Result<SfChoicesPreviewDto, String> {
    let envelope = sf_adapter::load_starfinder(root)?;
    let input = match &request.choices {
        Some(choices) => with_choices(package, &envelope.character_input, choices),
        None => (envelope.character_input, Vec::new()),
    };
    let (input, refused) = input;
    let mut shown = preview_with_feat_grants(package, &input, feat_grants_at_root(root));
    shown.problems.extend(refused);
    Ok(shown)
}

/// Saves the choices on the saved character at `root`: the next revision, with every total
/// recomputed, or refused with every blocking problem and nothing saved.
pub fn save_at_root(package: &SheetRulePackage, root: &Path, request: &SfChoicesRequest) -> Result<SfCreateResponse, String> {
    let mut envelope = sf_adapter::load_starfinder(root)?;
    let choices = request.choices.clone().unwrap_or_else(|| choices_of(&envelope.character_input));
    let (input, refused) = with_choices(package, &envelope.character_input, &choices);
    let mut shown = preview_with_feat_grants(package, &input, feat_grants_at_root(root));
    shown.problems.extend(refused);
    if blocked(&shown) {
        return Ok(SfCreateResponse::Blocked { diagnostics: shown.problems.into_iter().filter(|p| p.claim_blocking).collect() });
    }
    let sheet = match sf_adapter::compute_sheet(package, &input) {
        Ok(sheet) => sheet,
        Err(refusal) => return Ok(SfCreateResponse::Blocked { diagnostics: vec![refusal_problem(&refusal)] }),
    };
    let next = sf_adapter::next_revision_id(&envelope.character_id, &envelope.revision_id);
    envelope.revision_id = next.clone();
    envelope.latest_authoritative_revision_ref = next;
    envelope.saved_at = request.saved_at.clone();
    envelope.character_input = input;
    crate::character_hub::save_and_mirror(&envelope, root)?;
    Ok(SfCreateResponse::Saved {
        summary: Box::new(sf_adapter::summary_dto(&envelope)),
        explanations: sheet.explanations().into_iter().map(|e| ExplanationDto { id: e.id, value: e.value, detail: e.detail }).collect(),
    })
}

fn package_or_error() -> Result<&'static SheetRulePackage, String> {
    sf_adapter::package().map_err(|r| format!("{}: {}", r.id, r.message))
}

/// The "Feats, spells and gear" dialog's next state for a saved Starfinder character.
#[tauri::command]
pub fn preview_starfinder_choices(app: tauri::AppHandle, request: SfChoicesRequest) -> Result<SfChoicesPreviewDto, String> {
    let root = crate::character_hub::resolve_character_root(&app, &request.character_id)?;
    preview_at_root(package_or_error()?, &root, &request)
}

/// Saves a saved Starfinder character's feats, spells known and gear.
#[tauri::command]
pub fn save_starfinder_choices(app: tauri::AppHandle, request: SfChoicesRequest) -> Result<SfCreateResponse, String> {
    let root = crate::character_hub::resolve_character_root(&app, &request.character_id)?;
    save_at_root(package_or_error()?, &root, &request)
}

/// Every Starfinder equipment record the gear picker offers.
#[tauri::command]
pub fn list_starfinder_equipment_options() -> Result<Vec<SfEquipmentOptionDto>, String> {
    Ok(equipment_options(package_or_error()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::BTreeMap;

    use crate::sf_level_up::tests::{create_seed, level_once, seed_increase};
    use crate::sf_creation::tests::tempdir;

    fn package() -> &'static SheetRulePackage {
        sf_adapter::package().expect("the Starfinder package loads")
    }

    fn saved(root: &Path) -> CharacterInput {
        SavedCharacterStore::load(root).expect("loads").character_input
    }

    fn values(input: &CharacterInput) -> BTreeMap<String, i64> {
        sf_adapter::compute_sheet(package(), input)
            .expect("computes")
            .explanations()
            .into_iter()
            .map(|e| (e.id, i64::from(e.value)))
            .collect()
    }

    /// The seed's feats, feat picks, spells known and gear as the dialog sends them: every spell
    /// the seed knows (a mystic's connection spells included, chosen from the class list) as
    /// a choice.
    fn seed_choices(seed: &CharacterInput) -> SfChoicesDto {
        let mut choices = choices_of(seed);
        // The creation picks are the created character's own; the dialog keeps them.
        choices.class_picks = None;
        choices.spells = seed
            .chosen
            .spells_selected
            .iter()
            .map(|s| SfSpellPickDto { class_id: s.source_class_id.clone(), spell_id: s.spell_id.clone() })
            .collect();
        choices
    }

    const SECTIONS: [(&str, &str); 4] =
        [("SF-Soldier-3", "1. SF-Soldier-3"), ("SF-Mystic-5", "2. SF-Mystic-5"), ("SF-Technomancer-5", "3. SF-Technomancer-5"), ("SF-Envoy-3", "4. SF-Envoy-3")];

    /// The hand-valued fields the loadout reaches (`seed-hand-values.md`, `E4.5-loadout-hand-values.md`).
    const LOADOUT_FIELDS: [(&str, &str); 6] = [
        ("EAC", "sf.eac"),
        ("KAC", "sf.kac"),
        ("Starting credits", "sf.credits.starting"),
        ("Credits spent", "sf.credits.spent"),
        ("Credits remaining", "sf.credits.remaining"),
        ("Bulk", "sf.bulk"),
    ];

    /// Creates `seed` at 1st level through the creation flow and levels it to its level through
    /// the level-up (E6.5); returns the character's root.
    fn build_to_level(characters: &Path, seed: &str, class_slug: &str, want: &CharacterInput) -> std::path::PathBuf {
        let section = SECTIONS.iter().find(|(s, _)| *s == seed).expect("section").1;
        let root = characters.join(seed.to_ascii_lowercase());
        create_seed(seed, &root);
        let class = format!("core:class:{class_slug}");
        let target_level = want.chosen.class_levels.iter().find(|c| c.class_id == class).expect("seed class").level;
        let target_ranks: BTreeMap<String, i64> =
            want.chosen.skill_allocations.iter().map(|a| (a.skill_id.clone(), i64::from(a.ranks))).collect();
        let increase = seed_increase(section);
        for _ in 1..target_level {
            level_once(&root, &class, &target_ranks, &increase);
        }
        root
    }

    /// The four seeds, each created at 1st level, leveled through the level-up and given its
    /// feats, spells known and gear through this dialog's save: the six loadout hand values of
    /// each (EAC, KAC, starting/spent/remaining credits, bulk: 24 of 24) equal E0.4's, and every
    /// sheet total equals the seed's hand-valued input's (`sf_adapter::tests::seeds`, 160 of 160).
    #[test]
    #[ignore = "slow"]
    fn the_seeds_given_their_loadout_through_the_dialog_have_their_hand_values() {
        let characters = tempdir("sf-choices-seeds");
        let hand = crate::sf_adapter::tests::hand_values();
        let mut checked = 0;
        let mut rows = 0;
        for (seed, class_slug, want) in crate::sf_adapter::tests::seeds() {
            let root = build_to_level(&characters, seed, class_slug, &want);
            let request = SfChoicesRequest { character_id: seed.to_ascii_lowercase(), saved_at: "2026-10-06T00:00:00Z".into(), choices: Some(seed_choices(&want)) };
            let shown = preview_at_root(package(), &root, &request).expect("previews");
            assert!(!blocked(&shown), "{seed}: {:?}", shown.problems);
            let done = save_at_root(package(), &root, &request).expect("saves");
            assert!(matches!(done, SfCreateResponse::Saved { .. }), "{seed}: {done:?}");
            let got = values(&saved(&root));
            for (field, row) in LOADOUT_FIELDS {
                let (_, _, value) = hand.iter().find(|(s, f, _)| s == seed && f == field).unwrap_or_else(|| panic!("{seed} {field} hand value"));
                assert_eq!(got.get(row).copied(), *value, "{seed}: {field}");
                let previewed = shown.totals.iter().find(|t| t.id == row).map(|t| i64::from(t.value));
                assert_eq!(previewed, *value, "{seed}: previewed {field}");
                checked += 1;
            }
            let expected = values(&want);
            assert_eq!(got, expected, "{seed}: every sheet total");
            rows += expected.len();
            // The printed lines: the seed's feats, spells and gear print as the hand-built seed's do.
            // (The creation picks -- fighting style, archetype -- print too; the hand-built seed
            // names only the records that feed a total, so the comparison is these choices' kinds.)
            let line_ids = |input: &CharacterInput| -> BTreeSet<String> {
                sf_adapter::compute_sheet(package(), input)
                    .unwrap()
                    .lines
                    .into_iter()
                    .map(|l| l.id)
                    .filter(|id| matches!(kind_of(id), "feat" | "spell" | "equipment" | "equipment_modifier"))
                    .collect()
            };
            assert_eq!(line_ids(&saved(&root)), line_ids(&want), "{seed}: printed lines");
        }
        assert_eq!(checked, 24);
        println!("sf-choices seeds: {checked} loadout hand values, {rows} sheet totals");
        std::fs::remove_dir_all(&characters).ok();
    }

    /// The feats count (STC-45 E6.4): a human soldier at 1st level may choose 2 feats (the advancement table's 1
    /// and the human's bonus feat). A third is refused by name and saves nothing; the Custom tab's `feat_budget`
    /// add of 1 (the Pathfinder shape) makes room for it; fewer feats are listed, not blocking.
    #[test]
    fn feats_past_the_count_are_refused_and_the_custom_tab_feat_add_makes_room() {
        let root = tempdir("sf-choices-feat-count").join("soldier");
        create_seed("SF-Soldier-3", &root);
        let with_feats = |feats: &[String]| SfChoicesRequest {
            character_id: "x".into(),
            saved_at: "t".into(),
            choices: Some(SfChoicesDto { feats: feats.to_vec(), class_picks: None, ..choices_of(&saved(&root)) }),
        };
        let none = preview_at_root(package(), &root, &with_feats(&[])).expect("previews");
        assert_eq!(none.feats_allowed, 2, "{:?}", none.problems);
        assert!(!none.problems.iter().any(|p| p.id == REFUSED_FEATS_OVER_COUNT));
        assert!(none.problems.iter().any(|p| !p.claim_blocking && p.message.starts_with("Feats: choose 2 (0 chosen")), "{:?}", none.problems);
        // Open feats that ask no pick of their own.
        let open: Vec<String> = none
            .feat_options
            .iter()
            .filter(|o| o.eligible && package().rule(&o.id).is_some_and(|r| r.offers.is_none()))
            .map(|o| o.id.clone())
            .take(3)
            .collect();
        assert_eq!(open.len(), 3);

        let two = preview_at_root(package(), &root, &with_feats(&open[..2])).expect("previews");
        assert!(!blocked(&two), "{:?}", two.problems);
        let before = saved(&root);
        let three = preview_at_root(package(), &root, &with_feats(&open)).expect("previews");
        let over = three.problems.iter().find(|p| p.id == REFUSED_FEATS_OVER_COUNT).expect("a third feat is refused");
        assert!(over.claim_blocking && over.message.contains("3 chosen; 2 allowed"), "{over:?}");
        assert!(matches!(save_at_root(package(), &root, &with_feats(&open)).expect("runs"), SfCreateResponse::Blocked { .. }));
        assert_eq!(saved(&root), before, "nothing saved");

        let mut custom = crate::character_custom::load_character_custom_at_root(&root).expect("custom");
        custom.grants.push(crate::character_custom::CustomGrantDto {
            id: "gm-feat".to_owned(),
            label: "Campaign feat".to_owned(),
            target: "feat_budget".to_owned(),
            value: 1,
            reason: "the GM gives one".to_owned(),
        });
        crate::character_custom::save_character_custom_at_root(&root, &custom, "t").expect("a +1 feat grant saves");
        assert_eq!(preview_at_root(package(), &root, &with_feats(&open)).expect("previews").feats_allowed, 3);
        assert!(matches!(save_at_root(package(), &root, &with_feats(&open)).expect("runs"), SfCreateResponse::Saved { .. }));
        assert_eq!(choices_of(&saved(&root)).feats, open);
    }

    /// The feat list is the package's feats, each with the engine's prerequisite verdict for this
    /// character: Quick Draw (BAB +1) is open to a 1st-level soldier (BAB +1) and closed to a
    /// 1st-level mystic (BAB +0); Deflect Projectiles (BAB +8) is closed to both. Choosing a feat
    /// whose prerequisite is not met, or a non-repeatable feat twice, is refused by name.
    #[test]
    fn the_feat_list_carries_the_engines_prerequisite_verdict() {
        let characters = tempdir("sf-choices-feats");
        let soldier = characters.join("soldier");
        create_seed("SF-Soldier-3", &soldier);
        let mystic = characters.join("mystic");
        create_seed("SF-Mystic-5", &mystic);
        let eligible = |root: &Path, id: &str| {
            let shown = preview(package(), &saved(root));
            shown.feat_options.iter().find(|o| o.id == id).unwrap_or_else(|| panic!("{id} offered")).eligible
        };
        assert!(eligible(&soldier, "core:feat:quick_draw"));
        assert!(!eligible(&mystic, "core:feat:quick_draw"));
        assert!(!eligible(&soldier, "core:feat:deflect_projectiles"));
        let shown = preview(package(), &saved(&soldier));
        let on_disk = package().rules_of_kind("feat").filter(|r| !r.id.contains('#')).count();
        assert_eq!(shown.feat_options.len(), on_disk, "every feat record offered");
        assert!(shown.feat_rules[0].starts_with("Character feats: one at 1st level"), "{:?}", shown.feat_rules);

        let try_feats = |root: &Path, feats: &[&str]| {
            let mut choices = choices_of(&saved(root));
            choices.feats = feats.iter().map(|f| f.to_string()).collect();
            save_at_root(package(), root, &SfChoicesRequest { character_id: "x".into(), saved_at: "t".into(), choices: Some(choices) }).expect("runs")
        };
        let ids = |r: SfCreateResponse| match r {
            SfCreateResponse::Blocked { diagnostics } => diagnostics.into_iter().map(|d| d.id).collect::<Vec<_>>(),
            SfCreateResponse::Saved { .. } => vec!["saved".to_owned()],
        };
        assert_eq!(ids(try_feats(&mystic, &["core:feat:quick_draw"])), [REFUSED_FEAT_PREREQUISITE]);
        assert_eq!(ids(try_feats(&soldier, &["core:feat:quick_draw", "core:feat:quick_draw"])), [REFUSED_FEAT_TWICE]);
        assert_eq!(ids(try_feats(&soldier, &["core:feat:no_such_feat"])), [REFUSED_NOT_A_FEAT]);
        assert_eq!(saved(&soldier).chosen.selected_feats.iter().filter(|f| is_feat_id(f)).count(), 0, "a refused save saves nothing");
        assert_eq!(ids(try_feats(&soldier, &["core:feat:quick_draw", "core:feat:weapon_focus"])), ["saved"]);
        let after = saved(&soldier);
        assert!(after.chosen.selected_feats.contains(&"core:ability:mercenary".to_owned()), "the theme is kept");
        assert_eq!(choices_of(&after).feats, ["core:feat:quick_draw", "core:feat:weapon_focus"]);
        // Weapon Focus asks for its weapon type (the engine's discovery), optional.
        let shown = preview(package(), &after);
        let slot = shown.feat_slots.iter().find(|s| s.slot_id == "core:feat:weapon_focus").expect("Weapon Focus's pick");
        assert!(!slot.options.is_empty() && !slot.required);
        std::fs::remove_dir_all(&characters).ok();
    }

    /// A pick the class, race or theme gave (made at creation or a level-up) is changed through
    /// this dialog: the dialog offers every slot the held set asks for with its options, and the
    /// save refuses more picks than the slot's count, an option the slot does not offer and a
    /// slot the character does not have; a change saves and reloads.
    #[test]
    fn a_class_race_or_theme_pick_is_changed_through_the_dialog_with_its_count_and_options_enforced() {
        let characters = tempdir("sf-choices-class-picks");
        let root = characters.join("soldier");
        create_seed("SF-Soldier-3", &root);
        let shown = preview(package(), &saved(&root));
        let slot = shown.class_slots.iter().find(|s| s.kind == "option" && s.options.len() > 1 && !s.required).expect("an option slot");
        let picks = shown.chosen.class_picks.clone().expect("the saved picks");
        let current = picks.iter().find(|p| p.slot_id == slot.slot_id).map(|p| p.option_id.clone());
        let other = slot.options.iter().find(|o| Some(&o.id) != current.as_ref()).expect("another option").id.clone();
        let save = |class_picks: Vec<SfPickDto>| {
            let choices = SfChoicesDto { class_picks: Some(class_picks), ..choices_of(&saved(&root)) };
            save_at_root(package(), &root, &SfChoicesRequest { character_id: "x".into(), saved_at: "t".into(), choices: Some(choices) }).expect("runs")
        };
        let without = |slot_id: &str| picks.iter().filter(|p| p.slot_id != slot_id).cloned().collect::<Vec<_>>();
        let pick = |option: &str| SfPickDto { slot_id: slot.slot_id.clone(), option_id: option.to_owned() };

        let mut over = without(&slot.slot_id);
        over.extend(slot.options.iter().take(slot.count + 1).map(|o| pick(&o.id)));
        assert!(matches!(save(over), SfCreateResponse::Blocked { .. }), "one pick over the count is refused");
        let mut off = without(&slot.slot_id);
        off.push(pick("core:feat:quick_draw"));
        assert!(matches!(save(off), SfCreateResponse::Blocked { .. }), "an option the slot does not offer is refused");
        let mut stray = picks.clone();
        stray.push(SfPickDto { slot_id: "core:ability:no_such_choice".into(), option_id: other.clone() });
        assert!(matches!(save(stray), SfCreateResponse::Blocked { .. }), "a slot the character does not have is refused");
        assert_eq!(choices_of(&saved(&root)).class_picks, Some(picks.clone()), "a refused save saves nothing");

        let mut changed = without(&slot.slot_id);
        changed.push(pick(&other));
        let done = save(changed);
        assert!(matches!(done, SfCreateResponse::Saved { .. }), "{done:?}");
        let after = saved(&root);
        let held: Vec<&str> =
            after.chosen.selected_choices.iter().filter(|c| c.choice_set_id == slot.slot_id).map(|c| c.selection_id.as_str()).collect();
        assert_eq!(held, [other.as_str()], "the new pick replaces the old");
        assert!(after.chosen.selected_choices.iter().any(|c| kind_of(&c.choice_set_id) == "class"), "the key ability is kept");
        std::fs::remove_dir_all(&characters).ok();
    }

    /// An option whose gate (its set's `requires` or its own `applies`) excludes the character is
    /// not offered, and the save refuses it: the held set would not hold it.
    #[test]
    fn an_option_whose_gate_excludes_the_character_is_not_offered_and_its_pick_is_refused() {
        use codex::rules_core::sheet_rule::{offer_option_includes, offer_selects};
        let characters = tempdir("sf-choices-gate");
        let mut found = None;
        'seeds: for (seed, _, _) in crate::sf_creation::tests::seed_requests() {
            let root = characters.join(seed.to_ascii_lowercase());
            create_seed(seed, &root);
            let shown = preview(package(), &saved(&root));
            let (_, sf) = held_of(package(), &saved(&root)).expect("holds");
            for slot in shown.class_slots.iter().filter(|s| s.kind == "option") {
                let chooser = package().rule(&slot.slot_id).expect("the choosing rule");
                let offer = chooser.offers.as_ref().expect("its offer");
                let gated = package().rules.values().find(|r| offer_selects(offer, r) && !slot.options.iter().any(|o| o.id == r.id));
                if let Some(gated) = gated {
                    assert!(!offer_option_includes(package(), &sf.held, &sf.facts, chooser, gated), "{}: left out by its gate", gated.id);
                    found = Some((root, slot.clone(), gated.id.clone(), shown.chosen.class_picks.clone().expect("picks")));
                    break 'seeds;
                }
            }
        }
        let (root, slot, gated, picks) = found.expect("a seed slot with an option its gate leaves out");
        let mut with: Vec<SfPickDto> = picks.into_iter().filter(|p| p.slot_id != slot.slot_id).collect();
        with.push(SfPickDto { slot_id: slot.slot_id.clone(), option_id: gated.clone() });
        let choices = SfChoicesDto { class_picks: Some(with), ..choices_of(&saved(&root)) };
        match save_at_root(package(), &root, &SfChoicesRequest { character_id: "x".into(), saved_at: "t".into(), choices: Some(choices) }).unwrap() {
            SfCreateResponse::Blocked { diagnostics } => {
                assert!(diagnostics.iter().any(|d| d.id == crate::sf_creation::REFUSED_CHOICE_NOT_OFFERED && d.message.contains(&gated)), "{diagnostics:?}")
            }
            other => panic!("{gated} on {}: {other:?}", slot.slot_id),
        }
        std::fs::remove_dir_all(&characters).ok();
    }

    /// A changed pick that adjusts an ability score moves the saved score by the engine's
    /// adjustment rows: the old option's row comes off and the new one's goes on.
    #[test]
    fn changing_an_ability_adjusting_pick_moves_the_saved_scores_by_the_engines_rows() {
        let characters = tempdir("sf-choices-ability-pick");
        let mut found = None;
        for (seed, _, _) in crate::sf_creation::tests::seed_requests() {
            let root = characters.join(seed.to_ascii_lowercase());
            create_seed(seed, &root);
            let shown = preview(package(), &saved(&root));
            if let Some(slot) = shown.class_slots.iter().find(|s| s.kind == "ability" && s.count == 1).cloned() {
                found = Some((root, slot, shown.chosen.class_picks.clone().expect("picks")));
                break;
            }
        }
        let (root, slot, picks) = found.expect("a seed with an ability-score pick");
        let current = picks.iter().find(|p| p.slot_id == slot.slot_id).expect("answered at creation").option_id.clone();
        let other = slot.options.iter().find(|o| o.id != current).expect("another ability").id.clone();
        let before = saved(&root).chosen.ability_scores.clone();
        let mut changed: Vec<SfPickDto> = picks.iter().filter(|p| p.slot_id != slot.slot_id).cloned().collect();
        changed.push(SfPickDto { slot_id: slot.slot_id.clone(), option_id: other.clone() });
        let choices = SfChoicesDto { class_picks: Some(changed), ..choices_of(&saved(&root)) };
        let done = save_at_root(package(), &root, &SfChoicesRequest { character_id: "x".into(), saved_at: "t".into(), choices: Some(choices) }).unwrap();
        assert!(matches!(done, SfCreateResponse::Saved { .. }), "{done:?}");
        let after = saved(&root).chosen.ability_scores.clone();
        let score = |s: &codex::rules_core::character_input::AbilityScores, code: &str| match code {
            "STR" => s.strength,
            "DEX" => s.dexterity,
            "CON" => s.constitution,
            "INT" => s.intelligence,
            "WIS" => s.wisdom,
            _ => s.charisma,
        };
        assert!(score(&after, &current) < score(&before, &current), "{current}: {before:?} -> {after:?}");
        assert!(score(&after, &other) > score(&before, &other), "{other}: {before:?} -> {after:?}");
        std::fs::remove_dir_all(&characters).ok();
    }

    /// Spells known: each castable level of each casting class with the engine's total and terms
    /// and the class's list at that level; more than the total, or a spell off the list, is
    /// refused; fewer is listed, not blocking.
    #[test]
    fn spells_known_are_offered_per_level_from_the_class_list_up_to_the_engines_total() {
        let characters = tempdir("sf-choices-spells");
        let root = characters.join("technomancer");
        create_seed("SF-Technomancer-5", &root);
        let shown = preview(package(), &saved(&root));
        let levels: Vec<(u8, i64)> = shown.spell_levels.iter().map(|l| (l.level, l.known)).collect();
        let casting = sf_spells::compute(package(), &sf_adapter::build_from_input(package(), &saved(&root)).unwrap().0).unwrap();
        let expected: Vec<(u8, i64)> =
            casting[0].levels.iter().filter(|l| l.castable()).map(|l| (l.level, l.known.as_ref().unwrap().total)).collect();
        assert_eq!(levels, expected);
        let first = shown.spell_levels.iter().find(|l| l.level == 1).expect("1st-level spells at technomancer 1");
        assert!(first.options.iter().any(|o| o.id == "core:spell:magic_missile"));
        for option in &first.options {
            assert_eq!(spell_level_on(package().rule(&option.id).unwrap(), "technomancer"), Some(1), "{}", option.id);
        }
        assert!(shown.problems.iter().any(|p| p.id == NOT_CHOSEN_YET && !p.claim_blocking), "{:?}", shown.problems);

        let with_spells = |spells: Vec<&str>| {
            let mut choices = choices_of(&saved(&root));
            choices.spells = spells
                .into_iter()
                .map(|s| SfSpellPickDto { class_id: "core:class:technomancer".into(), spell_id: s.to_owned() })
                .collect();
            preview(package(), &apply(&saved(&root), &choices))
        };
        let over: Vec<&str> = first.options.iter().take(first.known as usize + 1).map(|o| o.id.as_str()).collect();
        let shown_over = with_spells(over);
        assert!(shown_over.problems.iter().any(|p| p.id == REFUSED_SPELLS_OVER_KNOWN && p.claim_blocking), "{:?}", shown_over.problems);
        assert!(with_spells(vec!["core:spell:mystic_cure_level_1"]).problems.iter().any(|p| p.id == REFUSED_SPELL_NOT_OFFERED && p.claim_blocking));
        let ok = with_spells(vec!["core:spell:magic_missile"]);
        assert!(!blocked(&ok), "{:?}", ok.problems);
        assert_eq!(ok.spell_levels.iter().find(|l| l.level == 1).unwrap().chosen.len(), 1);
        std::fs::remove_dir_all(&characters).ok();
    }

    /// Gear: the equipment list is the package's equipment records with their own price rows; an
    /// item's upgrade list is exactly the modifiers the print path places on it; the engine's
    /// totals move with the gear, and its refusals (over budget, an upgrade that does not fit)
    /// block the save by name.
    #[test]
    fn gear_and_upgrades_come_from_the_package_and_reach_the_engines_totals() {
        let options = equipment_options(package());
        assert_eq!(options.len(), package().rules_of_kind("equipment").filter(|r| !r.id.contains('#')).count());
        let squad = options.iter().find(|o| o.id == "core:equipment:defiance_series_squad").expect("listed");
        assert_eq!(squad.price.as_deref(), Some("1220"));

        let characters = tempdir("sf-choices-gear");
        let root = characters.join("soldier");
        create_seed("SF-Soldier-3", &root);
        let base = preview(package(), &saved(&root));
        let total = |p: &SfChoicesPreviewDto, id: &str| p.totals.iter().find(|t| t.id == id).map(|t| i64::from(t.value));
        let mut choices = choices_of(&saved(&root));
        choices.gear.push(SfGearDto { item_id: "core:equipment:second_skin".into(), equipped: true, modifiers: Vec::new() });
        let worn = preview(package(), &apply(&saved(&root), &choices));
        assert!(!blocked(&worn), "{:?}", worn.problems);
        assert!(total(&worn, "sf.kac") > total(&base, "sf.kac"), "armour worn raises KAC");
        assert!(total(&worn, "sf.credits.remaining") < total(&base, "sf.credits.remaining"), "its price is spent");
        let line = &worn.gear[0];
        assert!(!line.modifier_options.is_empty());
        let item = package().rule("core:equipment:second_skin").unwrap();
        let fits: Vec<String> = package()
            .rules_of_kind("equipment_modifier")
            .filter(|m| !m.id.contains('#') && modifier_fits(item, m).is_ok())
            .map(|m| m.id.clone())
            .collect();
        assert_eq!(line.modifier_options.iter().map(|o| o.id.clone()).collect::<BTreeSet<_>>(), fits.into_iter().collect());
        assert!(line.modifier_options.iter().all(|o| o.id != "core:equipment_modifier:weapon_flaming"), "no fusion on armour");

        let mut fusion = choices.clone();
        fusion.gear[0].modifiers = vec!["core:equipment_modifier:weapon_flaming".into()];
        assert!(preview(package(), &apply(&saved(&root), &fusion)).problems.iter().any(|p| p.id == REFUSED_MODIFIER_NOT_OFFERED));
        let mut broke = choices.clone();
        broke.gear = vec![SfGearDto { item_id: "core:equipment:defiance_series_squad".into(), equipped: true, modifiers: Vec::new() }];
        let refused = save_at_root(package(), &root, &SfChoicesRequest { character_id: "x".into(), saved_at: "t".into(), choices: Some(broke) }).unwrap();
        match refused {
            SfCreateResponse::Blocked { diagnostics } => {
                assert!(diagnostics.iter().any(|d| d.id == codex::rules_core::pilot_compute::sf_loadout::REFUSED_OVER_BUDGET), "{diagnostics:?}")
            }
            other => panic!("1,220 credits of armour on 1,000: {other:?}"),
        }
        assert!(saved(&root).chosen.equipment_selections.is_empty(), "nothing saved");
        let mut unknown = choices;
        unknown.gear.push(SfGearDto { item_id: "core:feat:quick_draw".into(), equipped: false, modifiers: Vec::new() });
        assert!(preview(package(), &apply(&saved(&root), &unknown)).problems.iter().any(|p| p.id == REFUSED_NOT_EQUIPMENT));
        std::fs::remove_dir_all(&characters).ok();
    }

    /// Creation and the level-up carry the same choices: a 1st-level technomancer created with a
    /// feat, two spells and a pistol saves them; a soldier leveled to 3rd takes the feat the level
    /// owes in the level-up dialog.
    #[test]
    fn creation_and_level_up_save_the_choices_they_are_given() {
        let characters = tempdir("sf-choices-flows");
        let (_, mut request, _) =
            crate::sf_creation::tests::seed_requests().into_iter().find(|(s, _, _)| *s == "SF-Technomancer-5").expect("seed");
        request.character_id = "tech".into();
        request.choices = Some(SfChoicesDto {
            feats: vec!["core:feat:spell_penetration".into()],
            feat_picks: Vec::new(),
            spells: ["magic_missile", "detect_magic"]
                .iter()
                .map(|s| SfSpellPickDto { class_id: "core:class:technomancer".into(), spell_id: format!("core:spell:{s}") })
                .collect(),
            gear: vec![SfGearDto { item_id: "core:equipment:laser_pistol_azimuth".into(), equipped: false, modifiers: Vec::new() }],
            class_picks: None,
            skill_ranks: None,
            ability_increases: None,
        });
        let (shown, _) = crate::sf_creation::preview(package(), &request);
        let choices = shown.choices.expect("choices previewed at creation");
        assert_eq!(choices.feats.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["core:feat:spell_penetration"]);
        assert_eq!(choices.totals.iter().find(|t| t.id == "sf.credits.spent").map(|t| t.value), Some(350));
        let root = characters.join("tech");
        let done = crate::sf_creation::create_at_root(package(), &root, &request, "test".into()).unwrap();
        assert!(matches!(done, SfCreateResponse::Saved { .. }), "{done:?}");
        assert_eq!(SfChoicesDto { class_picks: None, ..choices_of(&saved(&root)) }, request.choices.clone().unwrap());

        let soldier = characters.join("soldier");
        create_seed("SF-Soldier-3", &soldier);
        level_once(&soldier, "core:class:soldier", &BTreeMap::new(), &[]);
        let mut level = crate::sf_level_up::SfLevelUpRequest {
            character_id: "soldier".into(),
            saved_at: "t".into(),
            class_id: Some("core:class:soldier".into()),
            ..Default::default()
        };
        let mut owed = choices_of(&saved(&soldier));
        owed.feats.push("core:feat:coordinated_shot".into());
        level.choices = Some(owed);
        let (preview3, leveled) = crate::sf_level_up::preview(package(), &saved(&soldier), &level);
        assert!(preview3.rule_lines.iter().any(|l| l.starts_with("Feat: one feat at 3rd level")));
        assert!(preview3.choices.as_ref().is_some_and(|c| c.feats.iter().any(|f| f.id == "core:feat:coordinated_shot")));
        assert!(leveled.is_some(), "{:?}", preview3.problems);
        let done = crate::sf_level_up::level_up_at_root(package(), &soldier, &level).unwrap();
        assert!(matches!(done, SfCreateResponse::Saved { .. }), "{done:?}");
        assert!(saved(&soldier).chosen.selected_feats.contains(&"core:feat:coordinated_shot".to_owned()));
        std::fs::remove_dir_all(&characters).ok();
    }

    fn ranks(pairs: &[(&str, i64)]) -> Option<Vec<SfSkillRanksDto>> {
        Some(pairs.iter().map(|(skill, ranks)| SfSkillRanksDto { skill: (*skill).to_owned(), ranks: *ranks }).collect())
    }

    /// The envoy seed's creation request with `skill_ranks` asked at creation.
    fn envoy_with_ranks(id: &str, skill_ranks: Option<Vec<SfSkillRanksDto>>) -> crate::sf_creation::SfCreationRequest {
        let (_, mut request, _) = crate::sf_creation::tests::seed_requests().into_iter().find(|(s, _, _)| *s == "SF-Envoy-3").expect("envoy seed");
        request.character_id = id.to_owned();
        request.choices = Some(SfChoicesDto { skill_ranks, ..SfChoicesDto::default() });
        request
    }

    fn allocations(input: &CharacterInput) -> Vec<(String, i64)> {
        input.chosen.skill_allocations.iter().map(|a| (a.skill_id.clone(), i64::from(a.ranks))).collect()
    }

    fn refused_by_ranks(response: &SfCreateResponse) -> bool {
        matches!(response, SfCreateResponse::Blocked { diagnostics } if diagnostics.iter().any(|d| d.id == REFUSED_SKILL_RANKS))
    }

    fn ranks_request(id: &str, choices: SfChoicesDto) -> SfChoicesRequest {
        SfChoicesRequest { character_id: id.to_owned(), saved_at: "2026-12-07T00:00:00Z".into(), choices: Some(choices) }
    }

    /// Ranks in one skill above the character level (SRD Acquiring Skills) are refused by the
    /// level-up's own rule (`REFUSED_SKILL_RANKS`) on the choices path, and nothing is saved: 2 at
    /// creation (level 1), 3 through the sheet's edit at level 2. Within the maximum both save, and
    /// the preview's skill rows carry the saved ranks, the maximum and the class-skill flag.
    #[test]
    fn starfinder_skill_ranks_above_the_level_are_refused_and_nothing_is_saved() {
        let characters = tempdir("sf-skill-ranks-refused");
        let root = characters.join("envoy");
        let two = crate::sf_creation::create_at_root(package(), &root, &envoy_with_ranks("envoy", ranks(&[("diplomacy", 2)])), "test".into()).unwrap();
        assert!(refused_by_ranks(&two), "2 ranks at level 1: {two:?}");
        assert!(SavedCharacterStore::load(&root).is_err(), "nothing saved at creation");

        let one = crate::sf_creation::create_at_root(package(), &root, &envoy_with_ranks("envoy", ranks(&[("diplomacy", 1)])), "test".into()).unwrap();
        assert!(matches!(one, SfCreateResponse::Saved { .. }), "{one:?}");
        assert_eq!(allocations(&saved(&root)), [("diplomacy".to_owned(), 1)], "the ranks asked at creation are saved");

        level_once(&root, "core:class:envoy", &BTreeMap::new(), &[]);
        let before = SavedCharacterStore::load(&root).expect("loads");
        let three = save_at_root(package(), &root, &ranks_request("envoy", SfChoicesDto { skill_ranks: ranks(&[("diplomacy", 3)]), ..choices_of(&before.character_input) })).unwrap();
        assert!(refused_by_ranks(&three), "3 ranks at level 2: {three:?}");
        let after = SavedCharacterStore::load(&root).expect("loads");
        assert_eq!((after.revision_id.as_str(), &after.character_input), (before.revision_id.as_str(), &before.character_input), "nothing saved on the sheet");

        let edit = SfChoicesDto { skill_ranks: ranks(&[("diplomacy", 2), ("bluff", 1)]), ..choices_of(&before.character_input) };
        let shown = preview_at_root(package(), &root, &ranks_request("envoy", edit.clone())).unwrap();
        let row = shown.skills.iter().find(|s| s.skill == "diplomacy").expect("a diplomacy row");
        assert_eq!((row.ranks, row.max_ranks, row.class_skill), (2, 2, true), "{row:?}");
        assert!(shown.skill_lines.iter().any(|l| l == "Skill ranks per level: 8"), "{:?}", shown.skill_lines);
        let saved_two = save_at_root(package(), &root, &ranks_request("envoy", edit)).unwrap();
        assert!(matches!(saved_two, SfCreateResponse::Saved { .. }), "{saved_two:?}");
        assert_eq!(allocations(&saved(&root)), [("diplomacy".to_owned(), 2), ("bluff".to_owned(), 1)]);
        std::fs::remove_dir_all(&characters).ok();
    }

    /// Every battleflower archetype asks for 2 ranks in Profession (Dancer). The level-1 maximum is
    /// 1, so creation refuses the 2 and saves the 1 asked; at 2nd level the sheet's edit gives the
    /// second rank and the archetype is taken through the same dialog's class pick.
    #[test]
    fn a_battleflower_archetype_is_taken_with_dancer_ranks_given_at_creation() {
        const FLOWER: &str = "character_operations_manual:ability:envoy_archetype_battleflower";
        const ARCHETYPE: &str = "core:ability:envoy";
        let characters = tempdir("sf-battleflower");
        let root = characters.join("envoy");
        let (shown, _) = crate::sf_creation::preview(package(), &envoy_with_ranks("envoy", ranks(&[("profession_dancer", 2)])));
        assert!(shown.problems.iter().any(|p| p.id == REFUSED_SKILL_RANKS), "{:?}", shown.problems);

        let made = crate::sf_creation::create_at_root(package(), &root, &envoy_with_ranks("envoy", ranks(&[("profession_dancer", 1)])), "test".into()).unwrap();
        assert!(matches!(made, SfCreateResponse::Saved { .. }), "{made:?}");
        assert_eq!(allocations(&saved(&root)), [("profession_dancer".to_owned(), 1)]);
        level_once(&root, "core:class:envoy", &BTreeMap::new(), &[]);

        let mut choices = choices_of(&saved(&root));
        choices.skill_ranks = ranks(&[("profession_dancer", 2)]);
        let picks = choices.class_picks.as_mut().expect("the sheet's class picks");
        picks.retain(|p| p.slot_id != ARCHETYPE);
        picks.push(SfPickDto { slot_id: ARCHETYPE.to_owned(), option_id: FLOWER.to_owned() });
        let shown = preview_at_root(package(), &root, &ranks_request("envoy", choices.clone())).unwrap();
        let slot = shown.class_slots.iter().find(|s| s.slot_id == ARCHETYPE).expect("the archetype slot");
        assert!(slot.options.iter().any(|o| o.id == FLOWER), "the battleflower is offered with 2 ranks: {:?}", slot.options);
        let done = save_at_root(package(), &root, &ranks_request("envoy", choices)).unwrap();
        assert!(matches!(done, SfCreateResponse::Saved { .. }), "{done:?}");
        let input = saved(&root);
        assert!(input.chosen.selected_choices.iter().any(|c| c.choice_set_id == ARCHETYPE && c.selection_id == FLOWER), "the archetype is saved");
        assert_eq!(allocations(&input), [("profession_dancer".to_owned(), 2)]);
        std::fs::remove_dir_all(&characters).ok();
    }

    fn codes(abilities: &[usize]) -> Vec<String> {
        abilities.iter().map(|i| ability_code(ABILITIES[*i].0).to_owned()).collect()
    }

    fn increase_request(id: &str, saved: &CharacterInput, levels: &[(u8, &[usize])]) -> SfChoicesRequest {
        let choices = SfChoicesDto {
            class_picks: None,
            ability_increases: Some(levels.iter().map(|(level, a)| SfIncreaseDto { level: *level, abilities: codes(a) }).collect()),
            ..choices_of(saved)
        };
        ranks_request(id, choices)
    }

    /// A soldier created at 1st level and leveled to `to`, taking `increases` (level, four ability
    /// positions) on the way, at `root`; the other levels add no skill ranks.
    fn soldier_leveled(root: &Path, to: u8, increases: &[(u8, [usize; 4])]) {
        create_seed("SF-Soldier-3", root);
        level_soldier(root, to, increases);
    }

    fn level_soldier(root: &Path, to: u8, increases: &[(u8, [usize; 4])]) {
        let level_of = |root: &Path| crate::sf_level_up::character_level(&saved(root));
        while level_of(root) < to {
            let next = level_of(root) + 1;
            let picks = increases.iter().find(|(l, _)| *l == next).map(|(_, a)| codes(a)).unwrap_or_default();
            level_once(root, "core:class:soldier", &BTreeMap::new(), &picks);
        }
    }

    fn step_of(input: &CharacterInput, level: u8, ability: usize) -> Option<i64> {
        crate::sf_level_up::recorded_increases(input).get(&level)?.iter().find(|(a, _)| *a == ABILITIES[ability].0).map(|(_, s)| *s)
    }

    /// The level-up records each increase (one entry per raised score, `<ability>+<step>`), and the
    /// choices path changes the 5th-level increase: the dropped score loses exactly its recorded step
    /// and the new one gains the engine's step (`increase_term`), both on the saved character.
    #[test]
    fn an_ability_increase_changed_at_five_moves_both_scores_by_the_engine_step() {
        let characters = tempdir("sf-increase-change");
        let root = characters.join("soldier");
        soldier_leveled(&root, 5, &[(5, [0, 1, 2, 3])]);
        let before = saved(&root);
        let record: Vec<&str> =
            before.chosen.selected_choices.iter().filter(|c| c.choice_set_id == "sf.ability_increase.5").map(|c| c.selection_id.as_str()).collect();
        assert_eq!(record.len(), 4, "{record:?}");
        assert!(record.iter().all(|r| r.starts_with(['s', 'd', 'c', 'i']) && r.contains('+')), "{record:?}");
        let (old, new) = (3usize, 4usize);
        let (gone, gain) = (step_of(&before, 5, old).expect("recorded"), sf_abilities::increase_term(crate::sf_level_up::finals(&before)[new], 5).value);
        let done = save_at_root(package(), &root, &increase_request("soldier", &before, &[(5, &[0, 1, 2, new])])).unwrap();
        assert!(matches!(done, SfCreateResponse::Saved { .. }), "{done:?}");
        let after = saved(&root);
        let (b, a) = (crate::sf_level_up::finals(&before), crate::sf_level_up::finals(&after));
        assert_eq!((a[old], a[new]), (b[old] - gone, b[new] + gain), "before {b:?} after {a:?}");
        assert_eq!([a[0], a[1], a[2], a[5]], [b[0], b[1], b[2], b[5]], "the other scores do not move");
        assert_eq!(step_of(&after, 5, new), Some(gain));
        assert_eq!(step_of(&after, 5, old), None);
        std::fs::remove_dir_all(&characters).ok();
    }

    /// Changing the 5th-level increase of a 10th-level character replays the 10th-level one: an
    /// ability raised at 5 now reaches 17 before the 10th-level step, which becomes +1, not +2. The
    /// four scores must differ and a level that is not due is refused, saving nothing.
    #[test]
    fn a_changed_increase_replays_the_later_levels() {
        let characters = tempdir("sf-increase-replay");
        let root = characters.join("soldier");
        // The ability with the highest score at 4th level is `x`: 15 or 16, so a +2 at 5th reaches 17.
        soldier_leveled(&root, 4, &[]);
        let at_four = crate::sf_level_up::finals(&saved(&root));
        let x = (0..6).max_by_key(|i| at_four[*i]).expect("six scores");
        assert!((15..=16).contains(&at_four[x]), "the scenario needs a score of 15 or 16 at level 4: {at_four:?}");
        let others: Vec<usize> = (0..6).filter(|i| *i != x).collect();
        let fifth = [others[0], others[1], others[2], others[3]];
        let tenth = [x, others[0], others[1], others[2]];
        level_soldier(&root, 10, &[(5, fifth), (10, tenth)]);
        let before = saved(&root);
        let b = crate::sf_level_up::finals(&before);
        let at_ten = step_of(&before, 10, x).expect("recorded");
        let base = at_four[x];
        assert_eq!((b[x], at_ten), (base + 2, 2), "x is raised once, at level 10, from {base}");
        let swapped = [others[0], others[1], others[2], x];
        let done = save_at_root(package(), &root, &increase_request("soldier", &before, &[(5, &swapped)])).unwrap();
        assert!(matches!(done, SfCreateResponse::Saved { .. }), "{done:?}");
        let after = saved(&root);
        assert_eq!(step_of(&after, 5, x), Some(2));
        assert_eq!(step_of(&after, 10, x), Some(1), "17 or more: +1 at level 10");
        assert_eq!(crate::sf_level_up::finals(&after)[x], base + 2 + 1);
        let dropped = others[3];
        assert_eq!(crate::sf_level_up::finals(&after)[dropped], b[dropped] - step_of(&before, 5, dropped).expect("recorded"));

        let same = save_at_root(package(), &root, &increase_request("soldier", &after, &[(5, &[others[0], others[0], others[1], others[2]])])).unwrap();
        assert!(
            matches!(&same, SfCreateResponse::Blocked { diagnostics } if diagnostics.iter().any(|d| d.id == crate::sf_level_up::REFUSED_INCREASE_NOT_FOUR_DIFFERENT)),
            "{same:?}"
        );
        let not_due = save_at_root(package(), &root, &increase_request("soldier", &after, &[(6, &fifth)])).unwrap();
        assert!(
            matches!(&not_due, SfCreateResponse::Blocked { diagnostics } if diagnostics.iter().any(|d| d.id == crate::sf_level_up::REFUSED_INCREASE_NOT_DUE)),
            "{not_due:?}"
        );
        assert_eq!(saved(&root), after, "refused changes save nothing");
        std::fs::remove_dir_all(&characters).ok();
    }

    /// A file saved before the increase record has none: it loads with its scores unchanged, the dialog
    /// lists the due increase as not recorded, stating the four moves no score and records them, and a
    /// change after that replays from the record (four scores below 18, so the stated steps are exact).
    #[test]
    fn a_file_saved_before_the_increase_record_loads_with_its_scores_unchanged() {
        let characters = tempdir("sf-increase-old-file");
        let root = characters.join("soldier");
        soldier_leveled(&root, 5, &[(5, [0, 1, 2, 3])]);
        let mut envelope = SavedCharacterStore::load(&root).expect("loads");
        envelope.character_input.chosen.selected_choices.retain(|c| !c.choice_set_id.starts_with("sf.ability_increase"));
        crate::character_hub::save_and_mirror(&envelope, &root).expect("writes the old shape");
        let old = saved(&root);
        assert!(crate::sf_level_up::recorded_increases(&old).is_empty());
        let shown = preview_at_root(package(), &root, &SfChoicesRequest { character_id: "soldier".into(), saved_at: String::new(), choices: None }).unwrap();
        assert_eq!(shown.increases, [SfIncreaseRowDto { level: 5, recorded: false }]);
        assert!(shown.problems.iter().all(|p| !p.claim_blocking), "{:?}", shown.problems);

        let stated = save_at_root(package(), &root, &increase_request("soldier", &old, &[(5, &[1, 2, 3, 4])])).unwrap();
        assert!(matches!(stated, SfCreateResponse::Saved { .. }), "{stated:?}");
        let recorded = saved(&root);
        assert_eq!(crate::sf_level_up::finals(&recorded), crate::sf_level_up::finals(&old), "stating moves no score");
        assert_eq!(crate::sf_level_up::recorded_increases(&recorded)[&5].len(), 4);
        let changed = save_at_root(package(), &root, &increase_request("soldier", &recorded, &[(5, &[1, 2, 3, 5])])).unwrap();
        assert!(matches!(changed, SfCreateResponse::Saved { .. }), "{changed:?}");
        assert_ne!(crate::sf_level_up::finals(&saved(&root)), crate::sf_level_up::finals(&old));
        std::fs::remove_dir_all(&characters).ok();
    }

    /// A level stated from a file saved before the record, for an ability at 18 or more, is only an
    /// estimate (17 + 1 and 16 + 2 look alike): a later change that would undo it is refused, saving nothing.
    #[test]
    fn a_change_that_would_undo_an_estimated_increase_step_is_refused() {
        let characters = tempdir("sf-increase-estimated");
        let root = characters.join("soldier");
        soldier_leveled(&root, 5, &[(5, [0, 1, 2, 3])]);
        let mut envelope = SavedCharacterStore::load(&root).expect("loads");
        envelope.character_input.chosen.selected_choices.retain(|c| !c.choice_set_id.starts_with("sf.ability_increase"));
        envelope.character_input.chosen.ability_scores.strength = 18;
        crate::character_hub::save_and_mirror(&envelope, &root).expect("writes the old shape");
        let old = saved(&root);
        let stated = save_at_root(package(), &root, &increase_request("soldier", &old, &[(5, &[0, 1, 2, 3])])).unwrap();
        assert!(matches!(stated, SfCreateResponse::Saved { .. }), "{stated:?}");
        let recorded = saved(&root);
        assert_eq!(crate::sf_level_up::finals(&recorded), crate::sf_level_up::finals(&old), "stating moves no score");
        let changed = save_at_root(package(), &root, &increase_request("soldier", &recorded, &[(5, &[1, 2, 3, 4])])).unwrap();
        assert!(
            matches!(&changed, SfCreateResponse::Blocked { diagnostics } if diagnostics.iter().any(|d| d.id == REFUSED_INCREASE_ESTIMATED)),
            "{changed:?}"
        );
        assert_eq!(saved(&root), recorded, "a refused change saves nothing");
        std::fs::remove_dir_all(&characters).ok();
    }
}
