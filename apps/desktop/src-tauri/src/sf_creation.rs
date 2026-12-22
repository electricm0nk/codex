//! Starfinder 1e character creation (SD-37 E6.2, `docs/stc/stc-37-starfinder-1e/epic-breakdown.md`
//! Epic E6): race -> theme -> class -> point buy, read from the converted Starfinder package
//! (`data/starfinder-1e/sheet_rules`) and saved as the `CharacterInput` [`crate::sf_adapter`] reads.
//!
//! # What the flow offers
//!
//! | Step | Offered | Source |
//! |---|---|---|
//! | race | every `race` record with a racial Hit Points row (the row the chassis needs: `sf_chassis` refuses a race without one, so a drone frame is not offered) | the race record; its name is its `Race`-category ability's label |
//! | theme | every `theme`-pool record tagged `Theme Selection` | the theme record |
//! | class | every `class` record, with its key-ability options | `sf_chassis::key_ability_options` |
//! | choices | every open pick the held set (race, theme, class at 1st level) carries | below |
//! | point buy | the budget, the creation cap and the computed scores | `sf_abilities` |
//!
//! A pick is one of three shapes, all read from the held set, never from a per-race table:
//!
//! - **offer**: a held rule whose own `offers` is a `Rules` set the engine counts as open
//!   (`offer_open`); the options are the records `offer_selects` names. Saved as a rule choice
//!   `(chooser, option)`, which the engine holds (`held_set`'s choice step).
//! - **pool**: a held rule targeting `Pool(<p>)` (a `BONUS:ABILITYPOOL`) with no offer of its own,
//!   where `<p>` is the slug of one record (`2_racial_stat_bonus`): that record is held (saved as
//!   a pick) and its own value choice is asked once per pool point.
//! - **value**: a held rule whose own `offers` picks a skill (`Skills`) or, for a `Chosen` target,
//!   an ability score (`FreeText`, the oracle's `CHOOSE:PCSTAT`). Saved as `(rule, value)`.
//!
//! Feat picks (the `feat` pool, offers from a feat pool) and the other offer kinds (languages,
//! spellcaster classes, ...) are listed as "chosen on the sheet", not asked here: no sheet total
//! this flow computes reads them.
//!
//! # The scores
//!
//! The point buy is `sf_abilities::compute` over the held set (race, theme and chosen racial
//! adjustments folded by the engine). The save stores the FINAL scores, the shape
//! `sf_adapter`'s module table reads. A build the engine refuses (over budget, a score above
//! 18 at creation, a race without a racial Hit Points row) is a named, blocking diagnostic and
//! nothing is saved.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use codex::rules_core::character_input::{
    AbilityScores, CharacterClassLevel, CharacterInput, ChosenCharacterState, SelectedChoice,
};
use codex::rules_core::pilot_compute::sf_abilities::{self, SfAbilityBuild, MAX_SCORE_AT_CREATION, POINT_BUY_BUDGET};
use codex::rules_core::pilot_compute::sf_chassis::{self, SfChassisRefusal};
use codex::rules_core::pilot_compute::sf_defense::{self, SfHeld};
use codex::rules_core::sheet_rule::{
    evaluate_applies, evaluate_expr, offer_open, offer_option_includes, offer_selects, split_rule_id, Ability, BonusTarget, EvalContext, OptionSet,
    SheetRule, SheetRulePackage, SheetValue,
};
#[cfg(test)]
use codex::saved_character::local_store::SavedCharacterStore;
use codex::saved_character::{SavedCharacterEnvelope, SavedCharacterRevisionKind, CURRENT_SAVED_CHARACTER_SCHEMA_VERSION};

use crate::character_hub::{CharacterSummaryDto, DiagnosticDto, ExplanationDto};
use crate::sf_adapter::{self, STARFINDER_RULE_SYSTEM_ID};

pub const REFUSED_NO_RACE: &str = "sf_creation.race_not_chosen";
pub const REFUSED_NO_THEME: &str = "sf_creation.theme_not_chosen";
pub const REFUSED_NO_CLASS: &str = "sf_creation.class_not_chosen";
pub const REFUSED_UNKNOWN_RECORD: &str = "sf_creation.record_not_offered";
pub const REFUSED_CHOICE_UNFILLED: &str = "sf_creation.choice_unfilled";
pub const REFUSED_CHOICE_NOT_OFFERED: &str = "sf_creation.choice_not_offered";
pub const REFUSED_NO_NAME: &str = "sf_creation.name_missing";
/// An optional pick left open: listed, never blocking.
pub const NOT_CHOSEN_YET: &str = "sf_creation.not_chosen_yet";

/// The kind of a slot answered in the player's own words (no option list).
pub(crate) const TEXT_SLOT: &str = "text";
const SRD_POINT_BUY: &str = "SRD Buying Ability Scores (https://www.aonsrd.com/Rules.aspx?ID=42)";
pub(crate) const ABILITIES: [(Ability, &str, &str); 6] = [
    (Ability::Str, "STR", "Strength"),
    (Ability::Dex, "DEX", "Dexterity"),
    (Ability::Con, "CON", "Constitution"),
    (Ability::Int, "INT", "Intelligence"),
    (Ability::Wis, "WIS", "Wisdom"),
    (Ability::Cha, "CHA", "Charisma"),
];
/// Pools whose picks are feats: chosen on the sheet, not in this flow.
const FEAT_POOLS: [&str; 2] = ["feat", "combat_feat"];

/// Whether the package's member list for `pool` (`_pool_members.json`) names feats (the battleflower's
/// training feat): its picks are feats the feats count makes room for.
fn pool_lists_feats(pool: &str) -> bool {
    pool_lists()[pool]["member_pool"] == "feat"
}

/// The package's pool member lists (`_pool_members.json`).
fn pool_lists() -> &'static serde_json::Value {
    static LISTS: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    LISTS.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/starfinder-1e/sheet_rules/_pool_members.json")).expect("the member lists parse")
    })
}

/// The records `pool`'s member list names (`_pool_members.json`: its named rules, and the
/// principals of its member pool carrying one of its tags); empty for a pool with no list.
pub(crate) fn pool_member_ids(package: &SheetRulePackage, pool: &str) -> Vec<String> {
    let list = &pool_lists()[pool];
    let strings = |key: &str| -> Vec<&str> { list[key].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect() };
    let (named, tags) = (strings("rules"), strings("any_tags"));
    let member_pool = list["member_pool"].as_str().unwrap_or_default();
    package
        .rules
        .values()
        .filter(|r| {
            !r.id.contains('#')
                && (named.contains(&r.id.as_str()) || (r.pool == member_pool && r.tags.iter().any(|t| tags.iter().any(|x| x.eq_ignore_ascii_case(t)))))
        })
        .map(|r| r.id.clone())
        .collect()
}

/// Points spent on each ability, Str Dex Con Int Wis Cha.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PointBuyDto {
    pub strength: i64,
    pub dexterity: i64,
    pub constitution: i64,
    pub intelligence: i64,
    pub wisdom: i64,
    pub charisma: i64,
}

impl PointBuyDto {
    fn as_array(&self) -> [i64; 6] {
        [self.strength, self.dexterity, self.constitution, self.intelligence, self.wisdom, self.charisma]
    }
}

/// One answered pick: the choice it answers and the option chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfPickDto {
    pub slot_id: String,
    pub option_id: String,
}

/// The creation form's state: what the player has chosen so far.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfCreationRequest {
    #[serde(default)]
    pub character_id: String,
    #[serde(default)]
    pub display_label: String,
    #[serde(default)]
    pub saved_at: String,
    #[serde(default)]
    pub race_id: Option<String>,
    #[serde(default)]
    pub theme_id: Option<String>,
    #[serde(default)]
    pub class_id: Option<String>,
    /// `STR` .. `CHA`, for a class whose key ability is a choice.
    #[serde(default)]
    pub key_ability: Option<String>,
    #[serde(default)]
    pub point_buy: PointBuyDto,
    #[serde(default)]
    pub picks: Vec<SfPickDto>,
    /// Feats, spells known and gear chosen at creation ([`crate::sf_choices`]); `None` until the
    /// player chooses any.
    #[serde(default)]
    pub choices: Option<crate::sf_choices::SfChoicesDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfOptionDto {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfClassOptionDto {
    pub id: String,
    pub label: String,
    /// `STR` .. `CHA`: one entry for a class with a fixed key ability, two for a choice.
    pub key_ability_options: Vec<SfOptionDto>,
}

/// The point-buy rules, from the engine's own constants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PointBuyRulesDto {
    pub budget: i64,
    pub max_score_at_creation: i64,
    pub source: String,
}

/// One pick the flow asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfCreationSlotDto {
    /// The choice id the pick is saved under (the choosing rule's id).
    pub slot_id: String,
    /// What is being chosen, from the choosing record's label.
    pub label: String,
    /// `option` (a record), `skill` or `ability`.
    pub kind: String,
    /// How many options this slot takes.
    pub count: usize,
    /// Whether one option may be taken more than once.
    pub repeatable: bool,
    pub options: Vec<SfOptionDto>,
    /// The option the package marks as taking nothing (tagged `No Archetype`, `No Variant
    /// Ability`), preselected by the form; `None` when the slot has no such option.
    pub default_option_id: Option<String>,
    /// Whether the creation scores depend on it (an ability-score pick, or options that adjust
    /// an ability score): only these block creation while open. Every other pick may stay open,
    /// as a PCGen ability pool may, and is listed as not chosen yet.
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfScoreTermDto {
    pub label: String,
    pub value: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfAbilityScoreDto {
    /// `STR` .. `CHA`.
    pub ability: String,
    pub label: String,
    /// The score at creation (base, race, theme, point buy).
    pub score: i64,
    pub modifier: i64,
    pub terms: Vec<SfScoreTermDto>,
}

/// The form's next state: the lists, the picks still open and the computed scores.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfCreationPreviewDto {
    pub races: Vec<SfOptionDto>,
    pub themes: Vec<SfOptionDto>,
    pub classes: Vec<SfClassOptionDto>,
    pub point_buy_rules: PointBuyRulesDto,
    pub slots: Vec<SfCreationSlotDto>,
    /// Picks the held set carries that this flow does not ask (feats, languages, ...).
    pub chosen_on_the_sheet: Vec<String>,
    /// Empty until a race is chosen; the engine's scores otherwise.
    pub ability_scores: Vec<SfAbilityScoreDto>,
    pub points_spent: i64,
    pub points_unspent: i64,
    /// Everything that keeps the character from being created (`claimBlocking`), and the
    /// optional picks still open (not blocking), by stable id.
    pub problems: Vec<DiagnosticDto>,
    /// The feats, spells known and gear of the 1st-level character ([`crate::sf_choices`]), once
    /// the scores compute.
    #[serde(default)]
    pub choices: Option<crate::sf_choices::SfChoicesPreviewDto>,
}

/// The created character, or why it was not created (nothing saved).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum SfCreateResponse {
    Saved {
        summary: Box<CharacterSummaryDto>,
        /// The `sf.*` explanation rows of the saved character (every sheet total).
        explanations: Vec<ExplanationDto>,
    },
    Blocked { diagnostics: Vec<DiagnosticDto> },
}

fn problem(id: &str, message: impl Into<String>) -> DiagnosticDto {
    DiagnosticDto { id: id.to_owned(), message: message.into(), claim_blocking: true }
}

fn refusal_problem(refusal: &SfChassisRefusal) -> DiagnosticDto {
    problem(refusal.id, refusal.message.clone())
}

pub(crate) fn ability_code(a: Ability) -> &'static str {
    ABILITIES.iter().find(|(x, _, _)| *x == a).map_or("", |(_, code, _)| code)
}

pub(crate) fn ability_option(a: Ability) -> SfOptionDto {
    let (_, code, name) = ABILITIES.iter().find(|(x, _, _)| *x == a).copied().unwrap_or((a, "", ""));
    SfOptionDto { id: code.to_owned(), label: name.to_owned() }
}

pub(crate) fn parse_ability(code: &str) -> Option<Ability> {
    ABILITIES.iter().find(|(_, c, name)| c.eq_ignore_ascii_case(code.trim()) || name.eq_ignore_ascii_case(code.trim())).map(|(a, _, _)| *a)
}

fn principals_of_kind<'a>(package: &'a SheetRulePackage, kind: &'a str) -> impl Iterator<Item = &'a SheetRule> + 'a {
    package.rules_of_kind(kind).filter(|r| !r.id.contains('#'))
}

fn siblings<'a>(package: &'a SheetRulePackage, id: &str) -> Vec<&'a SheetRule> {
    let prefix = format!("{id}#");
    package.rules.range(prefix.clone()..).take_while(|(k, _)| k.starts_with(&prefix)).map(|(_, r)| r).collect()
}

/// The race records the chassis can compute: each carries a racial Hit Points row.
pub fn race_options(package: &SheetRulePackage) -> Vec<SfOptionDto> {
    let mut out: Vec<SfOptionDto> = principals_of_kind(package, "race")
        .filter(|race| {
            std::iter::once(*race).chain(siblings(package, &race.id)).any(|r| r.target == Some(BonusTarget::Hp))
        })
        .map(|race| {
            // The `Race`-category ability the race grants carries the bare race name; the race
            // principal's own label names its first ability row (`Ysoki (Str)`).
            let name = package
                .granted_from(&race.id)
                .iter()
                .filter_map(|id| package.rule(id))
                .find(|r| r.pool == "race" && !r.id.contains('#'))
                .map_or_else(|| race.label.clone(), |r| r.label.clone());
            SfOptionDto { id: race.id.clone(), label: name }
        })
        .collect();
    out.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
    out
}

/// The theme records: `theme`-pool principals tagged `Theme Selection`.
pub fn theme_options(package: &SheetRulePackage) -> Vec<SfOptionDto> {
    let mut out: Vec<SfOptionDto> = package
        .rules
        .values()
        .filter(|r| !r.id.contains('#') && r.pool == "theme" && r.tags.iter().any(|t| t == "Theme Selection"))
        .map(|r| SfOptionDto { id: r.id.clone(), label: r.label.clone() })
        .collect();
    out.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
    out
}

/// The class records and each one's key-ability options.
pub fn class_options(package: &SheetRulePackage) -> Vec<SfClassOptionDto> {
    let mut out: Vec<SfClassOptionDto> = principals_of_kind(package, "class")
        .filter_map(|class| {
            let keys = sf_chassis::key_ability_options(class).ok()?;
            Some(SfClassOptionDto {
                id: class.id.clone(),
                label: class.label.clone(),
                key_ability_options: keys.into_iter().map(ability_option).collect(),
            })
        })
        .collect();
    out.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
    out
}

fn point_buy_rules() -> PointBuyRulesDto {
    PointBuyRulesDto { budget: POINT_BUY_BUDGET, max_score_at_creation: MAX_SCORE_AT_CREATION, source: SRD_POINT_BUY.to_owned() }
}

/// The `CharacterInput` the request describes at 1st level, with `auto_picks` held and the
/// given scores (the point buy before race and theme while the scores are being computed).
fn compose_input(request: &SfCreationRequest, auto_picks: &[String], answered: &[SfPickDto], scores: [i64; 6]) -> CharacterInput {
    let mut selected_feats: Vec<String> = request.theme_id.iter().cloned().collect();
    for pick in auto_picks {
        if !selected_feats.contains(pick) {
            selected_feats.push(pick.clone());
        }
    }
    let mut selected_choices: Vec<SelectedChoice> = Vec::new();
    if let (Some(class), Some(key)) = (&request.class_id, &request.key_ability) {
        selected_choices.push(SelectedChoice { choice_set_id: class.clone(), selection_id: key.clone() });
    }
    selected_choices.extend(
        request
            .picks
            .iter()
            .chain(answered)
            .map(|p| SelectedChoice { choice_set_id: p.slot_id.clone(), selection_id: p.option_id.clone() }),
    );
    let s = scores.map(|v| i16::try_from(v).unwrap_or(i16::MAX));
    CharacterInput {
        case_id: None,
        source_package_id: STARFINDER_RULE_SYSTEM_ID.to_owned(),
        chosen: ChosenCharacterState {
            race_id: request.race_id.clone().unwrap_or_default(),
            class_levels: request
                .class_id
                .iter()
                .map(|class_id| CharacterClassLevel { class_id: class_id.clone(), level: 1 })
                .collect(),
            ability_scores: AbilityScores {
                strength: s[0],
                dexterity: s[1],
                constitution: s[2],
                intelligence: s[3],
                wisdom: s[4],
                charisma: s[5],
            },
            selected_feats,
            // The ranks asked at creation are held while the picks are discovered: a gate reads them.
            skill_allocations: request
                .choices
                .as_ref()
                .and_then(|c| c.skill_ranks.as_deref())
                .map(crate::sf_choices::allocations_of)
                .unwrap_or_default(),
            equipment_selections: Vec::new(),
            selected_choices,
            selected_traits: Vec::new(),
            spells_selected: Vec::new(),
            class_ability_activations: Vec::new(),
            ability_selections: Vec::new(),
        },
        selection_provenance: Vec::new(),
    }
}

fn ctx_of(sf: &SfHeld, id: &str) -> EvalContext {
    let principal = id.split('#').next().unwrap_or(id);
    let entry = sf.held.rules.get(id).or_else(|| sf.held.rules.get(principal)).cloned().unwrap_or_default();
    EvalContext { holder_class: entry.holder_class, spell_level: entry.spell_level.unwrap_or(0), item_tags: Vec::new() }
}

fn count_of(package: &SheetRulePackage, sf: &SfHeld, rule: &SheetRule, expr: &codex::rules_core::sheet_rule::Expr) -> i64 {
    let n = evaluate_expr(expr, &sf.held, package, &sf.facts, ctx_of(sf, &rule.id));
    if n.den == 0 { 0 } else { n.num / n.den }
}

/// The skills an option set names (every base skill when it names none, or `all`): the
/// package's `Base`-tagged skill records, not their `Display` twins.
pub(crate) fn skill_options(package: &SheetRulePackage, listed: &[String]) -> Vec<SfOptionDto> {
    let every = listed.is_empty() || listed.iter().any(|s| s == "all");
    let mut seen = BTreeSet::new();
    let mut out: Vec<SfOptionDto> = principals_of_kind(package, "skill")
        .filter(|r| r.tags.iter().any(|t| t == "Base"))
        .filter_map(|r| {
            let slug = split_rule_id(&r.id).2.to_string();
            (every || listed.contains(&slug)).then(|| (slug, r.label.clone()))
        })
        .filter(|(slug, _)| seen.insert(slug.clone()))
        .map(|(id, label)| SfOptionDto { id, label })
        .collect();
    out.sort_by(|a, b| a.label.cmp(&b.label));
    out
}

/// The class skills and skill families the held rules grant other than through `chooser`'s own
/// picks: what a cross-class pick may not take.
fn class_skills_but(package: &SheetRulePackage, sf: &SfHeld, chooser: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    use codex::rules_core::sheet_rule::{Effect, Fact};
    let (mut skills, mut groups) = (BTreeSet::new(), BTreeSet::new());
    // shortcut: a gated class-skill grant (`GatedFactGrant`) is not read; the package has none. Read it
    // through `resolve_gated_fact_grant` when one appears.
    for rule in held_rules(package, sf) {
        for effect in &rule.grants {
            match effect {
                Effect::FactGrant(Fact::ClassSkill(s)) => {
                    skills.insert(s.clone());
                }
                Effect::FactGrant(Fact::ClassSkillGroup(g)) => {
                    groups.insert(g.clone());
                }
                Effect::FactGrant(Fact::ClassSkillChosen(c)) if c != chooser => {
                    skills.extend(sf.facts.choices.get(c).into_iter().flatten().map(|(o, _)| o.clone()));
                }
                _ => {}
            }
        }
    }
    (skills, groups)
}

/// Every rule the held set holds, each once: the held records and their `#` siblings.
fn held_rules<'a>(package: &'a SheetRulePackage, sf: &SfHeld) -> Vec<&'a SheetRule> {
    let mut rules: Vec<&SheetRule> = Vec::new();
    let mut seen = BTreeSet::new();
    for id in sf.held.rules.keys().filter(|id| !sf.held.removed.contains(*id)) {
        let Some(rule) = package.rule(id) else { continue };
        for r in std::iter::once(rule).chain(siblings(package, id)) {
            // The held set holds whole records; a sibling with a gate of its own (a level- or
            // archetype-gated pool row) counts only when its gate includes this character.
            let holds = !r.id.contains('#')
                || evaluate_applies(&r.applies, &sf.held, package, &sf.facts, ctx_of(sf, &r.id)).includes();
            if holds && !sf.held.removed.contains(&r.id) && seen.insert(r.id.clone()) {
                rules.push(r);
            }
        }
    }
    rules
}

/// What the held set asks for, and the pool records it holds on the player's behalf.
pub(crate) struct Discovery {
    pub(crate) slots: Vec<SfCreationSlotDto>,
    pub(crate) chosen_on_the_sheet: Vec<String>,
    pub(crate) auto_picks: Vec<String>,
    /// The class's key-ability pick as the package states it (`Class ~ Soldier` offers
    /// `Strength` / `Dexterity`): the choosing template and each option's ability. The form's
    /// key-ability field answers it, so it is not asked twice.
    pub(crate) key_ability_slots: Vec<(String, Vec<(Ability, String)>)>,
    /// The feats the held set's feat pools and feat-pool offers grant (a race's bonus feat, a
    /// soldier's combat feats), beside the advancement table's.
    pub(crate) feat_picks: i64,
}

/// What the held set asks for, with the picks of every follower it holds (the mechanic's drone,
/// `sf_drone_print::follower_held`) beside its own: each keyed by the follower's choosing rule,
/// its options gated and counted by the follower's own held set. The follower's feats count and
/// automatic picks stay its own, and its picks never block creation. A follower the save cannot
/// settle (several races, none chosen) offers nothing here; the sheet names the refusal. A feat's
/// own choice (the drone's Skill Focus skill) is keyed by the follower's key
/// (`sf_companion::follower_choice_key`): the master may hold the same feat with its own answer.
pub(crate) fn discover(package: &SheetRulePackage, sf: &SfHeld, pool_counts_from: &BTreeMap<String, i64>) -> Discovery {
    let mut found = discover_held(package, sf, pool_counts_from, false);
    for follower in crate::sf_drone_print::follower_held(package, sf).unwrap_or_default() {
        let own = discover_held(package, &follower, &pool_counts(package, &follower), true);
        for mut slot in own.slots.into_iter().chain(member_list_slots(package, &follower)) {
            if let (Some(race), true) = (follower.facts.race.as_deref(), package.rule(&slot.slot_id).is_some_and(|r| r.pool == "feat")) {
                slot.slot_id = codex::rules_core::pilot_compute::sf_companion::follower_choice_key(race, &slot.slot_id);
            }
            if !found.slots.iter().any(|s| s.slot_id == slot.slot_id) {
                slot.required = false;
                found.slots.push(slot);
            }
        }
    }
    found
}

/// A follower's pool lines whose pool lists its members (the combat chassis's initial mods, a
/// drone feat's feat): each an option slot of the members whose own gate includes the follower.
fn member_list_slots(package: &SheetRulePackage, sf: &SfHeld) -> Vec<SfCreationSlotDto> {
    let mut out = Vec::new();
    for rule in held_rules(package, sf) {
        let (None, Some(BonusTarget::Pool(pool)), SheetValue::Number(value)) = (&rule.offers, &rule.target, &rule.value) else { continue };
        let count = count_of(package, sf, rule, value);
        let members: Vec<&SheetRule> = pool_member_ids(package, pool)
            .iter()
            .filter_map(|id| package.rule(id))
            .filter(|m| evaluate_applies(&m.applies, &sf.held, package, &sf.facts, ctx_of(sf, &m.id)).includes())
            .collect();
        if count <= 0 || members.is_empty() {
            continue;
        }
        let mut options: Vec<SfOptionDto> = members.iter().map(|r| SfOptionDto { id: r.id.clone(), label: r.label.clone() }).collect();
        options.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
        out.push(SfCreationSlotDto {
            slot_id: rule.id.clone(),
            label: rule.label.clone(),
            kind: "option".into(),
            count: count as usize,
            repeatable: members.iter().all(|m| m.repeatable),
            options,
            default_option_id: None,
            required: false,
        });
    }
    out
}

/// What one held set asks for. A follower's (`follower`) feat picks are its own: an offer from a
/// feat pool is an option slot, not a pick of the master's feats dialog.
fn discover_held(package: &SheetRulePackage, sf: &SfHeld, pool_counts_from: &BTreeMap<String, i64>, follower: bool) -> Discovery {
    let mut slots: Vec<SfCreationSlotDto> = Vec::new();
    let mut later: Vec<String> = Vec::new();
    let mut pools: BTreeMap<String, (i64, Vec<String>)> = BTreeMap::new();
    let mut auto_picks: Vec<String> = Vec::new();
    let mut key_ability_slots: Vec<(String, Vec<(Ability, String)>)> = Vec::new();
    let mut feat_picks = 0;

    for rule in held_rules(package, sf) {
        let own_offer = rule.offers.as_ref().filter(|o| o.id == rule.id);
        if let (Some(BonusTarget::Pool(pool)), SheetValue::Number(value), None) = (&rule.target, &rule.value, own_offer) {
            let entry = pools.entry(pool.clone()).or_default();
            entry.0 += count_of(package, sf, rule, value);
            entry.1.push(rule.label.clone());
        }
        // A class feature that names a feat and grants nothing itself (Weapon Specialization at 3rd, the
        // technomancer's Spell Focus) is that feat, recorded as a feat pick: one more in the feats count.
        let class_feature_feat = split_rule_id(&rule.id).2.split_once("_class_feature_").map(|(_, feat)| feat);
        if class_feature_feat.is_some_and(|feat| rule.grants.is_empty() && rule.target.is_none() && package.find("feat", feat).is_some()) {
            feat_picks += 1;
        }
        let Some(offer) = own_offer else { continue };
        let count = count_of(package, sf, rule, &offer.count);
        // A record held for a pool (`2_racial_stat_bonus`) answers its own choice once per pool point.
        let count = pool_counts_from.get(&rule.id).map_or(count, |n| count * n);
        // A repeatable chooser picked more than once (the solarian's Skill Adept choice, twice) answers
        // its own choice once per time it was picked.
        let times = sf.facts.choices.values().flatten().filter(|(o, _)| *o == rule.id).count() as i64;
        let count = if rule.repeatable && times > 1 { count * times } else { count };
        if count <= 0 {
            continue;
        }
        match &offer.from {
            OptionSet::Rules { pool, .. } if FEAT_POOLS.contains(&pool.as_str()) && !follower => {
                feat_picks += count;
                later.push(format!("{} ({count} {pool} pick{})", rule.label, if count == 1 { "" } else { "s" }));
            }
            OptionSet::Rules { .. } => {
                if !offer_open(package, &sf.held, &sf.facts, rule) {
                    continue;
                }
                let members: Vec<&SheetRule> = package.rules.values().filter(|r| offer_selects(offer, r)).collect();
                if members.is_empty() {
                    later.push(format!("{} (no option in the package)", rule.label));
                    continue;
                }
                // Each option's gate (the set's `requires`, the option's own `applies`), as the held
                // set's choice step tests it before it holds a pick: a gated-out option is not offered.
                let members: Vec<&SheetRule> =
                    members.into_iter().filter(|m| offer_option_includes(package, &sf.held, &sf.facts, rule, m)).collect();
                if members.is_empty() {
                    later.push(format!("{} (no option open to this character yet)", rule.label));
                    continue;
                }
                let abilities: Option<Vec<(Ability, String)>> =
                    members.iter().map(|r| parse_ability(&r.label).map(|a| (a, r.id.clone()))).collect();
                if let (Some(abilities), "template") = (abilities, split_rule_id(&rule.id).1) {
                    key_ability_slots.push((rule.id.clone(), abilities));
                    continue;
                }
                let default_option_id =
                    members.iter().find(|r| r.tags.iter().any(|t| t.starts_with("No "))).map(|r| r.id.clone());
                let required = members.iter().any(|m| {
                    std::iter::once(*m).chain(siblings(package, &m.id)).any(|r| matches!(r.target, Some(BonusTarget::Ability(_))))
                });
                let mut options: Vec<SfOptionDto> =
                    members.iter().map(|r| SfOptionDto { id: r.id.clone(), label: r.label.clone() }).collect();
                options.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
                // Options that are repeatable choosers of their own (`MULT:YES` with a `CHOOSE`) may be
                // picked again: each pick asks its own choice once more.
                let repeatable = members.iter().all(|m| m.repeatable && m.offers.as_ref().is_some_and(|o| o.id == m.id));
                slots.push(SfCreationSlotDto {
                    slot_id: rule.id.clone(),
                    label: rule.label.clone(),
                    kind: "option".into(),
                    count: count as usize,
                    repeatable,
                    options,
                    default_option_id,
                    required,
                });
            }
            OptionSet::Skills(listed) => {
                // A cross-class pick (`CHOOSE:SKILL|CROSSCLASS`, the solarian's Skill Adept) offers the
                // skills that are not class skills yet; its own saved pick, a class skill by this
                // choice, stays offered so the slot can be changed.
                let cross = listed.iter().any(|s| s == "crossclass");
                let mut options = skill_options(package, if cross { &[] } else { listed.as_slice() });
                if cross {
                    let (skills, groups) = class_skills_but(package, sf, &rule.id);
                    let grouped =
                        |slug: &str| package.find("skill", slug).and_then(|id| package.rule(id)).is_some_and(|r| r.tags.iter().any(|t| groups.contains(t)));
                    options.retain(|o| !skills.contains(&o.id) && !grouped(&o.id));
                }
                slots.push(SfCreationSlotDto {
                    slot_id: rule.id.clone(),
                    label: rule.label.clone(),
                    kind: "skill".into(),
                    count: count as usize,
                    repeatable: false,
                    options,
                    default_option_id: None,
                    required: false,
                });
            }
            OptionSet::FreeText if rule.target == Some(BonusTarget::Chosen(rule.id.clone())) => {
                slots.push(SfCreationSlotDto {
                    slot_id: rule.id.clone(),
                    label: rule.label.clone(),
                    kind: "ability".into(),
                    count: count as usize,
                    repeatable: rule.repeatable,
                    options: ABILITIES.iter().map(|(a, _, _)| ability_option(*a)).collect(),
                    default_option_id: None,
                    required: true,
                });
            }
            // Any other free-text pick (the scholar's other field of science): the player's own words,
            // saved as `(rule, text)` and printed where the record names its choice.
            OptionSet::FreeText => {
                slots.push(SfCreationSlotDto {
                    slot_id: rule.id.clone(),
                    label: rule.label.clone(),
                    kind: TEXT_SLOT.into(),
                    count: count as usize,
                    repeatable: false,
                    options: Vec::new(),
                    default_option_id: None,
                    required: false,
                });
            }
            // Bonus languages (`LANGBONUS`): the package's language records carrying an offered tag
            // (`Spoken`), saved as `(rule, language)` like any other pick.
            OptionSet::Languages(tags) => {
                let mut options: Vec<SfOptionDto> = principals_of_kind(package, "language")
                    .filter(|r| tags.is_empty() || r.tags.iter().any(|t| tags.iter().any(|w| w.eq_ignore_ascii_case(t))))
                    .map(|r| SfOptionDto { id: r.id.clone(), label: r.label.clone() })
                    .collect();
                options.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
                slots.push(SfCreationSlotDto {
                    slot_id: rule.id.clone(),
                    label: format!("{}: languages", rule.label),
                    kind: "language".into(),
                    count: count as usize,
                    repeatable: false,
                    options,
                    default_option_id: None,
                    required: false,
                });
            }
            // A follower's race (the mechanic's AI taken as a drone): the one race is preselected.
            OptionSet::Races(races) => {
                let options: Vec<SfOptionDto> =
                    races.iter().filter_map(|id| package.rule(id)).map(|r| SfOptionDto { id: r.id.clone(), label: r.label.clone() }).collect();
                slots.push(SfCreationSlotDto {
                    slot_id: rule.id.clone(),
                    label: rule.label.clone(),
                    kind: "option".into(),
                    count: count as usize,
                    repeatable: false,
                    default_option_id: (options.len() == 1).then(|| options[0].id.clone()),
                    options,
                    required: false,
                });
            }
            _ => later.push(rule.label.clone()),
        }
    }

    for (pool, (n, from)) in pools {
        if n <= 0 {
            continue;
        }
        if FEAT_POOLS.contains(&pool.as_str()) {
            feat_picks += n;
            later.push(format!("{} ({n} feat{})", from.join(", "), if n == 1 { "" } else { "s" }));
            continue;
        }
        // A pool whose one member is a feat (a verthani's or an exocortex's Skill Focus) is a feat the
        // feats count makes room for: the feat is chosen in the feats dialog or on the Abilities tab.
        if package.find("feat", &pool).is_some() || pool_lists_feats(&pool) {
            feat_picks += n;
        }
        // The pool's one record: an ability-category pick named by the pool itself.
        let record = package.find("ability", &pool).and_then(|id| package.rule(id)).filter(|r| r.offers.is_some());
        match record {
            Some(r) => auto_picks.push(r.id.clone()),
            None => later.push(format!("{} ({n} {} pick{})", from.join(", "), pool.replace('_', " "), if n == 1 { "" } else { "s" })),
        }
    }
    later.sort();
    later.dedup();
    Discovery { slots, chosen_on_the_sheet: later, auto_picks, key_ability_slots, feat_picks }
}

/// The pool counts for each record a pool holds (the record's id -> pool points).
pub(crate) fn pool_counts(package: &SheetRulePackage, sf: &SfHeld) -> BTreeMap<String, i64> {
    let mut out: BTreeMap<String, i64> = BTreeMap::new();
    for r in held_rules(package, sf) {
        if r.offers.as_ref().is_some_and(|o| o.id == r.id) {
            continue;
        }
        if let (Some(BonusTarget::Pool(pool)), SheetValue::Number(value)) = (&r.target, &r.value) {
            if let Some(record) = package.find("ability", pool) {
                *out.entry(record.clone()).or_default() += count_of(package, sf, r, value);
            }
        }
    }
    out
}

/// The key ability the request settles: the class's only one, or the player's choice.
fn chosen_key_ability(package: &SheetRulePackage, request: &SfCreationRequest) -> Option<Ability> {
    let class = package.rule(request.class_id.as_deref()?)?;
    match sf_chassis::key_ability_options(class).ok()?.as_slice() {
        [only] => Some(*only),
        options => request.key_ability.as_deref().and_then(parse_ability).filter(|a| options.contains(a)),
    }
}

/// The held set of the request at 1st level, with every pool record held and the package's
/// key-ability pick answered, iterated until both settle.
fn settle(package: &SheetRulePackage, request: &SfCreationRequest) -> Result<(SfHeld, Discovery, CharacterInput), SfChassisRefusal> {
    let points = request.point_buy.as_array();
    let key = chosen_key_ability(package, request);
    let mut auto: Vec<String> = Vec::new();
    let mut answered: Vec<SfPickDto> = Vec::new();
    let mut last = None;
    for _ in 0..5 {
        let input = compose_input(request, &auto, &answered, points.map(|p| 10 + p));
        let (build, _) = sf_adapter::build_from_input(package, &input)?;
        let sf = sf_defense::held(package, &build)?;
        let counts = pool_counts(package, &sf);
        let found = discover(package, &sf, &counts);
        let mut changed = false;
        for p in &found.auto_picks {
            if !auto.contains(p) {
                auto.push(p.clone());
                changed = true;
            }
        }
        for (slot_id, options) in &found.key_ability_slots {
            if let Some((_, option)) = options.iter().find(|(a, _)| Some(*a) == key) {
                let pick = SfPickDto { slot_id: slot_id.clone(), option_id: option.clone() };
                if !answered.contains(&pick) {
                    answered.push(pick);
                    changed = true;
                }
            }
        }
        if !changed {
            return Ok((sf, found, input));
        }
        last = Some((sf, found, input));
    }
    Ok(last.expect("the loop ran"))
}

/// The answered picks checked against the slots: every slot full, every pick offered.
pub(crate) fn pick_problems(picks: &[SfPickDto], slots: &[SfCreationSlotDto]) -> Vec<DiagnosticDto> {
    let mut out = Vec::new();
    for slot in slots {
        let chosen: Vec<&str> =
            picks.iter().filter(|p| p.slot_id == slot.slot_id).map(|p| p.option_id.as_str()).collect();
        if chosen.len() > slot.count {
            out.push(problem(
                REFUSED_CHOICE_NOT_OFFERED,
                format!("{}: {} chosen, {} offered", slot.label, chosen.len(), slot.count),
            ));
        } else if chosen.len() < slot.count {
            out.push(DiagnosticDto {
                id: if slot.required { REFUSED_CHOICE_UNFILLED } else { NOT_CHOSEN_YET }.to_owned(),
                message: format!("{}: choose {} ({} chosen)", slot.label, slot.count, chosen.len()),
                claim_blocking: slot.required,
            });
        }
        let distinct: BTreeSet<&str> = chosen.iter().copied().collect();
        if !slot.repeatable && distinct.len() != chosen.len() {
            out.push(problem(REFUSED_CHOICE_NOT_OFFERED, format!("{}: the same option chosen twice", slot.label)));
        }
        for option in &chosen {
            if slot.kind == TEXT_SLOT {
                if option.trim().is_empty() {
                    out.push(problem(REFUSED_CHOICE_NOT_OFFERED, format!("{}: an answer is blank", slot.label)));
                }
            } else if !slot.options.iter().any(|o| o.id == *option) {
                out.push(problem(REFUSED_CHOICE_NOT_OFFERED, format!("{}: {option} is not one of its options", slot.label)));
            }
        }
    }
    for pick in picks {
        if !slots.iter().any(|s| s.slot_id == pick.slot_id) {
            out.push(problem(REFUSED_CHOICE_NOT_OFFERED, format!("{}: no such choice for this character", pick.slot_id)));
        }
    }
    out
}

/// The creation form's next state for `request` (`preview_starfinder_character`).
pub fn preview(package: &SheetRulePackage, request: &SfCreationRequest) -> (SfCreationPreviewDto, Option<CharacterInput>) {
    let races = race_options(package);
    let themes = theme_options(package);
    let classes = class_options(package);
    let points = request.point_buy.as_array();
    let points_spent: i64 = points.iter().sum();
    let mut out = SfCreationPreviewDto {
        races,
        themes,
        classes,
        point_buy_rules: point_buy_rules(),
        slots: Vec::new(),
        chosen_on_the_sheet: Vec::new(),
        ability_scores: Vec::new(),
        points_spent,
        points_unspent: POINT_BUY_BUDGET - points_spent,
        problems: Vec::new(),
        choices: None,
    };
    for (field, value, list, id) in [
        ("race", &request.race_id, &out.races, REFUSED_NO_RACE),
        ("theme", &request.theme_id, &out.themes, REFUSED_NO_THEME),
    ] {
        match value {
            None => out.problems.push(problem(id, format!("choose a {field}"))),
            Some(v) if !list.iter().any(|o| &o.id == v) => {
                out.problems.push(problem(REFUSED_UNKNOWN_RECORD, format!("{v}: not a Starfinder {field} this flow offers")))
            }
            Some(_) => {}
        }
    }
    match &request.class_id {
        None => out.problems.push(problem(REFUSED_NO_CLASS, "choose a class")),
        Some(c) => match out.classes.iter().find(|o| &o.id == c) {
            None => out.problems.push(problem(REFUSED_UNKNOWN_RECORD, format!("{c}: not a Starfinder class this flow offers"))),
            Some(class) if class.key_ability_options.len() > 1 => {
                let ok = request
                    .key_ability
                    .as_deref()
                    .and_then(parse_ability)
                    .is_some_and(|a| class.key_ability_options.iter().any(|o| o.id == ability_code(a)));
                if !ok {
                    out.problems.push(problem(
                        sf_chassis::REFUSED_KEY_ABILITY,
                        format!("{}: choose the key ability ({})", class.label, class.key_ability_options.iter().map(|o| o.label.as_str()).collect::<Vec<_>>().join(" or ")),
                    ));
                }
            }
            Some(_) => {}
        },
    }
    if !out.problems.iter().all(|p| p.id != REFUSED_NO_RACE && p.id != REFUSED_UNKNOWN_RECORD) {
        return (out, None);
    }
    let (sf, found, input) = match settle(package, request) {
        Ok(settled) => settled,
        Err(refusal) => {
            out.problems.push(refusal_problem(&refusal));
            return (out, None);
        }
    };
    out.problems.extend(pick_problems(&request.picks, &found.slots));
    out.slots = found.slots;
    out.chosen_on_the_sheet = found.chosen_on_the_sheet;
    let _ = sf;
    let (build, _) = match sf_adapter::build_from_input(package, &input) {
        Ok(b) => b,
        Err(refusal) => {
            out.problems.push(refusal_problem(&refusal));
            return (out, None);
        }
    };
    let abilities = SfAbilityBuild { point_buy: points, increases: BTreeMap::new() };
    match sf_abilities::compute(package, &build, &abilities) {
        Ok(scores) => {
            out.ability_scores = ABILITIES
                .iter()
                .enumerate()
                .map(|(i, (_, code, name))| SfAbilityScoreDto {
                    ability: (*code).to_owned(),
                    label: (*name).to_owned(),
                    score: scores.scores[i].total,
                    modifier: sf_chassis::ability_modifier(scores.scores[i].total),
                    terms: scores.scores[i].terms.iter().map(|t| SfScoreTermDto { label: t.label.clone(), value: t.value }).collect(),
                })
                .collect();
            out.points_unspent = scores.points_unspent;
            let finals = scores.finals();
            let mut input = input;
            let s = finals.map(|v| i16::try_from(v).unwrap_or(i16::MAX));
            input.chosen.ability_scores =
                AbilityScores { strength: s[0], dexterity: s[1], constitution: s[2], intelligence: s[3], wisdom: s[4], charisma: s[5] };
            // Feats, spells known and gear: applied to the 1st-level character and previewed by
            // the same reader the sheet's dialog uses.
            if let Some(choices) = &request.choices {
                input = crate::sf_choices::apply(&input, &crate::sf_choices::SfChoicesDto { class_picks: None, ..choices.clone() });
            }
            let mut shown = crate::sf_choices::preview(package, &input);
            // This form asks the class, race and theme picks itself (`slots`); the sheet dialog changes them.
            (shown.class_slots, shown.chosen.class_picks) = (Vec::new(), None);
            for p in &shown.problems {
                if !out.problems.iter().any(|q| q.id == p.id && q.message == p.message) {
                    out.problems.push(p.clone());
                }
            }
            out.choices = Some(shown);
            (out, Some(input))
        }
        Err(refusal) => {
            out.problems.push(refusal_problem(&refusal));
            (out, None)
        }
    }
}

/// Creates the character the request describes at `root`: recomputed with every Starfinder
/// total and saved, or refused with every problem and nothing saved.
pub fn create_at_root(
    package: &SheetRulePackage,
    root: &Path,
    request: &SfCreationRequest,
    app_version: String,
) -> Result<SfCreateResponse, String> {
    let (preview, input) = preview(package, request);
    let mut diagnostics: Vec<DiagnosticDto> = preview.problems.into_iter().filter(|p| p.claim_blocking).collect();
    if request.display_label.trim().is_empty() {
        diagnostics.push(problem(REFUSED_NO_NAME, "enter the character's name"));
    }
    let input = match input {
        Some(input) if diagnostics.is_empty() => input,
        _ => return Ok(SfCreateResponse::Blocked { diagnostics }),
    };
    let sheet = match sf_adapter::compute_sheet(package, &input) {
        Ok(sheet) => sheet,
        Err(refusal) => return Ok(SfCreateResponse::Blocked { diagnostics: vec![refusal_problem(&refusal)] }),
    };
    let envelope = SavedCharacterEnvelope {
        character_id: request.character_id.clone(),
        revision_id: format!("{}.rev.1", request.character_id),
        revision_kind: SavedCharacterRevisionKind::Authoritative,
        saved_at: request.saved_at.clone(),
        schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
        app_or_runtime_version: app_version,
        content_or_rules_provenance: STARFINDER_RULE_SYSTEM_ID.to_owned(),
        game_system: STARFINDER_RULE_SYSTEM_ID.to_owned(),
        latest_authoritative_revision_ref: format!("{}.rev.1", request.character_id),
        display_label: request.display_label.trim().to_owned(),
        character_input: input,
    };
    crate::character_hub::save_and_mirror(&envelope, root)?;
    Ok(SfCreateResponse::Saved {
        summary: Box::new(sf_adapter::summary_dto(&envelope)),
        explanations: sheet
            .explanations()
            .into_iter()
            .map(|e| ExplanationDto { id: e.id, value: e.value, detail: e.detail })
            .collect(),
    })
}

fn package_or_error() -> Result<&'static SheetRulePackage, String> {
    sf_adapter::package().map_err(|r| format!("{}: {}", r.id, r.message))
}

/// The Starfinder creation form's next state: the race, theme and class lists, the picks the
/// chosen race, theme and class ask for, and the engine's point-buy scores.
#[tauri::command]
pub fn preview_starfinder_character(request: SfCreationRequest) -> Result<SfCreationPreviewDto, String> {
    Ok(preview(package_or_error()?, &request).0)
}

/// Creates and saves a Starfinder 1e character at 1st level.
#[tauri::command]
pub fn create_starfinder_character(app: tauri::AppHandle, request: SfCreationRequest) -> Result<SfCreateResponse, String> {
    let root = crate::character_hub::resolve_character_root(&app, &request.character_id)?;
    create_at_root(package_or_error()?, &root, &request, app.package_info().version.to_string())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use std::path::PathBuf;

    use crate::rule_system_adapter::RuleSystemAdapter;
    use crate::sf_adapter::StarfinderAdapter;

    const SEED_BUILDS: &str = "tests/fixtures/starfinder/seed-builds.md";

    fn package() -> &'static SheetRulePackage {
        sf_adapter::package().expect("the Starfinder package loads")
    }

    pub(crate) fn tempdir(label: &str) -> PathBuf {
        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("time").as_nanos();
        let path = std::env::temp_dir().join(format!("codex-sf-creation-{label}-{}-{unique}", std::process::id()));
        std::fs::create_dir_all(&path).expect("temp dir");
        path
    }

    fn pick(slot: &str, option: &str) -> SfPickDto {
        SfPickDto { slot_id: slot.to_owned(), option_id: option.to_owned() }
    }

    fn points([strength, dexterity, constitution, intelligence, wisdom, charisma]: [i64; 6]) -> PointBuyDto {
        PointBuyDto { strength, dexterity, constitution, intelligence, wisdom, charisma }
    }

    fn request(race: &str, theme: &str, class: &str, key: Option<&str>, spent: [i64; 6], picks: Vec<SfPickDto>) -> SfCreationRequest {
        SfCreationRequest {
            character_id: format!("sf-create-{}", split_rule_id(class).2),
            display_label: format!("{} {}", split_rule_id(race).2, split_rule_id(class).2),
            saved_at: "2026-10-05T00:00:00Z".into(),
            race_id: Some(race.into()),
            theme_id: Some(theme.into()),
            class_id: Some(class.into()),
            key_ability: key.map(str::to_owned),
            point_buy: points(spent),
            picks,
            choices: None,
        }
    }

    /// Each seed's `Points spent` row and its creation-score row (`At 1st level`, or `**Final**`
    /// for a seed with no 5th-level increase) from `seed-builds.md`: bytes the engine does not read.
    fn seed_rows(section: &str) -> ([i64; 6], [i64; 6]) {
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(SEED_BUILDS)).expect("seed-builds.md");
        let body: String = text.split("\n## ").find(|s| s.starts_with(section)).expect("seed section").to_owned();
        let row = |prefix: &str| -> Option<[i64; 6]> {
            let line = body.lines().find(|l| l.starts_with(prefix))?;
            let cells: Vec<i64> = line
                .split('|')
                .skip(2)
                .take(6)
                .map(|c| c.trim().trim_matches('*').trim_start_matches('+').replace('\u{2212}', "-"))
                .map(|c| if c.is_empty() { 0 } else { c.parse().expect("number") })
                .collect();
            Some(cells.try_into().expect("six cells"))
        };
        let spent = row("| Points spent").expect("points row");
        let at_creation = row("| At 1st level").or_else(|| row("| **Final**")).expect("score row");
        (spent, at_creation)
    }

    fn scores(preview: &SfCreationPreviewDto) -> Vec<i64> {
        preview.ability_scores.iter().map(|s| s.score).collect()
    }

    fn slot<'a>(preview: &'a SfCreationPreviewDto, label_part: &str) -> &'a SfCreationSlotDto {
        preview
            .slots
            .iter()
            .find(|s| s.label.contains(label_part))
            .unwrap_or_else(|| panic!("no slot {label_part:?} in {:?}", preview.slots.iter().map(|s| &s.label).collect::<Vec<_>>()))
    }

    /// The four seeds as creation requests (`seed-builds.md` §1-§4: race, theme, class, key
    /// ability and the racial/theme picks), each with its own `Points spent` row.
    pub(crate) fn seed_requests() -> Vec<(&'static str, SfCreationRequest, [i64; 6])> {
        let (soldier_spent, soldier_scores) = seed_rows("1. SF-Soldier-3");
        let (mystic_spent, mystic_scores) = seed_rows("2. SF-Mystic-5");
        let (tech_spent, tech_scores) = seed_rows("3. SF-Technomancer-5");
        let (envoy_spent, envoy_scores) = seed_rows("4. SF-Envoy-3");
        vec![
            (
                "SF-Soldier-3",
                request("core:race:human", "core:ability:mercenary", "core:class:soldier", Some("STR"), soldier_spent, vec![
                    pick("core:ability:2_racial_stat_bonus", "STR"),
                    pick("core:ability:human", "core:ability:human_no_variant_ability"),
                    pick("core:ability:soldier", "core:ability:soldier_no_archetype"),
                    pick("core:ability:soldier_class_feature_primary_fighting_style", "core:ability:primary_fighting_style_sharpshoot"),
                ]),
                soldier_scores,
            ),
            (
                "SF-Mystic-5",
                request("core:race:lashunta", "core:ability:priest", "core:class:mystic", None, mystic_spent, vec![
                    pick("core:ability:lashunta", "core:ability:lashunta_no_variant_ability"),
                    pick("core:ability:mystic", "core:ability:mystic_no_archetype"),
                    pick("core:ability:mystic_class_feature_connection", "core:ability:empath"),
                    pick("core:ability:lashunta_default_dimorphic", "core:ability:lashunta_subrace_damaya"),
                    pick("core:ability:2_racial_bonus_to_skill", "diplomacy"),
                    pick("core:ability:2_racial_bonus_to_skill", "medicine"),
                ]),
                mystic_scores,
            ),
            (
                "SF-Technomancer-5",
                request("core:race:android", "core:ability:scholar", "core:class:technomancer", None, tech_spent, vec![
                    pick("core:ability:android", "core:ability:android_no_no_variant_ability"),
                    pick("core:ability:scholar_theme_benefit_theme_knowledge", "core:pool_option:scholar_theme_chosen_skill_physical_science"),
                    pick("core:pool_option:scholar_theme_chosen_skill_physical_science", "core:ability:physical_science_specialty_physics"),
                ]),
                tech_scores,
            ),
            (
                "SF-Envoy-3",
                request("core:race:ysoki", "core:ability:icon", "core:class:envoy", None, envoy_spent, vec![
                    pick("core:ability:ysoki", "core:ability:ysoki_no_variant_ability"),
                    pick("core:ability:envoy_class_feature_envoy_improvisation", "core:ability:envoy_improvisation_inspiring_boost"),
                ]),
                envoy_scores,
            ),
        ]
    }

    /// The lists come from the package: the four seed races (and no drone frame, which has no
    /// racial Hit Points), the four seed themes, the Core classes with their key abilities, and
    /// the engine's point-buy budget and creation cap.
    #[test]
    fn the_creation_lists_come_from_the_starfinder_package() {
        let (preview, _) = preview(package(), &SfCreationRequest::default());
        let race_ids: Vec<&str> = preview.races.iter().map(|r| r.id.as_str()).collect();
        for race in ["core:race:human", "core:race:lashunta", "core:race:android", "core:race:ysoki"] {
            assert!(race_ids.contains(&race), "{race} in {race_ids:?}");
        }
        assert!(!race_ids.contains(&"core:race:drone"), "a drone frame is not a playable race");
        let ysoki = preview.races.iter().find(|r| r.id == "core:race:ysoki").unwrap();
        assert_eq!(ysoki.label, "Ysoki");
        let theme_ids: Vec<&str> = preview.themes.iter().map(|r| r.id.as_str()).collect();
        for theme in ["core:ability:mercenary", "core:ability:priest", "core:ability:scholar", "core:ability:icon", "core:ability:themeless"] {
            assert!(theme_ids.contains(&theme), "{theme} in {theme_ids:?}");
        }
        let soldier = preview.classes.iter().find(|c| c.id == "core:class:soldier").expect("soldier");
        assert_eq!(soldier.key_ability_options.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["STR", "DEX"]);
        let envoy = preview.classes.iter().find(|c| c.id == "core:class:envoy").expect("envoy");
        assert_eq!(envoy.key_ability_options.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["CHA"]);
        assert_eq!(preview.point_buy_rules.budget, 10);
        assert_eq!(preview.point_buy_rules.max_score_at_creation, 18);
        assert!(preview.ability_scores.is_empty(), "no scores before a race is chosen");
        let ids: Vec<&str> = preview.problems.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, [REFUSED_NO_RACE, REFUSED_NO_THEME, REFUSED_NO_CLASS]);
    }

    /// A human asks for its `+2 Racial Stat Bonus` (any one ability: the oracle's
    /// `Human Race Selection ~ Default` `BONUS:ABILITYPOOL|+2 Racial Stat Bonus|1`), and the
    /// chosen ability moves that score by 2; a half-elf asks for the same pick.
    #[test]
    fn a_human_asks_for_its_racial_stat_bonus_and_the_score_moves() {
        for race in ["core:race:human", "core:race:half_elf"] {
            let r = request(race, "core:ability:mercenary", "core:class:envoy", None, [0; 6], Vec::new());
            let (open, _) = preview(package(), &r);
            let bonus = slot(&open, "+2 Racial Stat Bonus");
            assert_eq!((bonus.kind.as_str(), bonus.count), ("ability", 1), "{race}");
            assert_eq!(bonus.options.len(), 6, "{race}");
            assert!(open.problems.iter().any(|p| p.id == REFUSED_CHOICE_UNFILLED), "{race}: an open pick blocks creation");
            let mut chosen = r.clone();
            chosen.picks.push(pick(&bonus.slot_id, "CON"));
            let (after, _) = preview(package(), &chosen);
            let con = |p: &SfCreationPreviewDto| p.ability_scores[2].score;
            assert_eq!(con(&after), con(&open) + 2, "{race}: the +2 lands on Con");
        }
    }

    /// The four seeds created through the flow: each creation score equals the seed's
    /// `seed-builds.md` row (24 of 24), and the saved character loads through
    /// `StarfinderAdapter` with no blocking diagnostic and its `sf.*` rows.
    #[test]
    fn the_seed_builds_created_through_the_flow_have_their_creation_scores() {
        let characters = tempdir("seeds");
        let mut checked = 0;
        for (seed, mut r, want) in seed_requests() {
            let (open, _) = preview(package(), &r);
            assert!(open.problems.iter().all(|p| !p.claim_blocking), "{seed}: {:?} (slots {:?})", open.problems, open.slots);
            assert_eq!(scores(&open), want.to_vec(), "{seed}");
            checked += 6;
            r.character_id = seed.to_ascii_lowercase();
            let root = characters.join(&r.character_id);
            let created = create_at_root(package(), &root, &r, "test".into()).expect("creates");
            let SfCreateResponse::Saved { summary, explanations } = created else { panic!("{seed}: {created:?}") };
            assert_eq!(summary.game_system, STARFINDER_RULE_SYSTEM_ID);
            assert!(explanations.iter().any(|e| e.id == "sf.stamina"), "{seed}");
            let loaded = StarfinderAdapter.load_saved_character(&root).expect("loads");
            assert!(loaded.diagnostics.iter().all(|d| !d.claim_blocking), "{seed}: {:?}", loaded.diagnostics);
            let a = &loaded.ability_scores;
            assert_eq!(
                [a.strength, a.dexterity, a.constitution, a.intelligence, a.wisdom, a.charisma].map(i64::from).to_vec(),
                want.to_vec(),
                "{seed}: saved final scores"
            );
        }
        assert_eq!(checked, 24);
        std::fs::remove_dir_all(&characters).ok();
    }

    /// A refused build saves nothing: over the 10-point budget, a score above 18 at creation,
    /// an open pick, a missing name.
    #[test]
    fn a_refused_build_is_blocked_and_nothing_is_saved() {
        let characters = tempdir("refused");
        let (_, soldier, _) = seed_requests().remove(0);
        let mut over = soldier.clone();
        over.point_buy.charisma += 1;
        let mut cap = soldier.clone();
        cap.point_buy = points([8, 0, 0, 0, 0, 0]);
        let mut open = soldier.clone();
        open.picks.retain(|p| p.slot_id != "core:ability:2_racial_stat_bonus");
        let mut unnamed = soldier.clone();
        unnamed.display_label = "  ".into();
        for (r, want) in [
            (over, sf_abilities::REFUSED_POINT_BUY_OVER_BUDGET),
            (cap, sf_abilities::REFUSED_SCORE_OVER_18_AT_CREATION),
            (open, REFUSED_CHOICE_UNFILLED),
            (unnamed, REFUSED_NO_NAME),
        ] {
            let root = characters.join(want.replace('.', "-"));
            let created = create_at_root(package(), &root, &r, "test".into()).expect("answers");
            let SfCreateResponse::Blocked { diagnostics } = created else { panic!("{want}: saved {created:?}") };
            assert!(diagnostics.iter().any(|d| d.id == want && d.claim_blocking), "{want}: {diagnostics:?}");
            assert!(!root.join("character.json").exists() && SavedCharacterStore::load(&root).is_err(), "{want}: nothing saved");
        }
        std::fs::remove_dir_all(&characters).ok();
    }

    /// The soldier's key ability is asked once: the class's `Str or Dex` choice. The package's
    /// own key-ability pick (`Class ~ Soldier` offers `Strength` / `Dexterity`) is answered by it,
    /// not asked again, and is saved with the character; with no choice the build is refused.
    #[test]
    fn the_key_ability_is_asked_once_and_answers_the_packages_own_pick() {
        let (_, soldier, _) = seed_requests().remove(0);
        let (open, input) = preview(package(), &soldier);
        assert!(!open.slots.iter().any(|s| s.slot_id == "core:template:class_soldier"), "{:?}", open.slots);
        let input = input.expect("computes");
        let has = |set: &str, sel: &str| input.chosen.selected_choices.iter().any(|c| c.choice_set_id == set && c.selection_id == sel);
        assert!(has("core:class:soldier", "STR"), "the chassis reads the class-id choice");
        assert!(has("core:template:class_soldier", "core:pool_option:soldier_key_ability_strength"), "the package pick is answered");
        let mut none = soldier.clone();
        none.key_ability = None;
        let (refused, _) = preview(package(), &none);
        assert!(refused.problems.iter().any(|p| p.id == sf_chassis::REFUSED_KEY_ABILITY && p.claim_blocking), "{:?}", refused.problems);
        let mut illegal = soldier.clone();
        illegal.key_ability = Some("WIS".into());
        let (refused, _) = preview(package(), &illegal);
        assert!(refused.problems.iter().any(|p| p.id == sf_chassis::REFUSED_KEY_ABILITY), "{:?}", refused.problems);
    }

    /// A lashunta asks for its subrace (damaya or korasha, the converted options) and its two
    /// Student skills; the subrace's adjustments come from the chosen record.
    #[test]
    fn a_lashunta_asks_for_its_subrace_and_student_skills() {
        let r = request("core:race:lashunta", "core:ability:priest", "core:class:mystic", None, [0; 6], Vec::new());
        let (open, _) = preview(package(), &r);
        let subrace = slot(&open, "DIMORPHIC");
        let ids: Vec<&str> = subrace.options.iter().map(|o| o.id.as_str()).collect();
        assert!(ids.contains(&"core:ability:lashunta_subrace_damaya") && ids.contains(&"core:ability:lashunta_subrace_korasha"), "{ids:?}");
        let student = slot(&open, "+2 Racial Bonus to Skill");
        assert_eq!((student.kind.as_str(), student.count), ("skill", 2));
        let mut korasha = r.clone();
        korasha.picks.push(pick(&subrace.slot_id, "core:ability:lashunta_subrace_korasha"));
        let mut damaya = r.clone();
        damaya.picks.push(pick(&subrace.slot_id, "core:ability:lashunta_subrace_damaya"));
        let (k, _) = preview(package(), &korasha);
        let (d, _) = preview(package(), &damaya);
        assert_ne!(scores(&k), scores(&d), "the subrace's own rows move the scores");
    }

    /// A race's bonus languages (`LANGBONUS`: the Int modifier's count of `Spoken` languages) are a
    /// pick: offered from the package's language records with the offer's tag, refused over the
    /// count or off the list, and changed afterwards through the sheet dialog with the same checks.
    #[test]
    fn a_races_bonus_languages_are_picked_and_changed_with_their_count_and_tag_enforced() {
        // Int 14 (4 points spent): modifier +2, two bonus languages.
        let r = request("core:race:human", "core:ability:mercenary", "core:class:envoy", None, [0, 0, 0, 4, 0, 0], vec![pick(
            "core:ability:2_racial_stat_bonus",
            "CHA",
        )]);
        let (open, _) = preview(package(), &r);
        let languages = open.slots.iter().find(|s| s.slot_id == "core:race:human").expect("the human's bonus-language slot");
        assert_eq!((languages.kind.as_str(), languages.count, languages.required), ("language", 2, false));
        let ids: Vec<&str> = languages.options.iter().map(|o| o.id.as_str()).collect();
        assert!(ids.contains(&"core:language:codex_named_unit_language_core_scr_languages_lst_24"), "a Spoken language is offered: {ids:?}");
        assert!(!ids.contains(&"core:language:understand_ignan"), "an Understand-only language is not");
        assert!(!open.chosen_on_the_sheet.iter().any(|l| l.contains("(languages)")), "{:?}", open.chosen_on_the_sheet);

        let with = |langs: &[&str]| {
            let mut c = r.clone();
            c.picks.extend(langs.iter().map(|l| pick("core:race:human", l)));
            c
        };
        let refused = |p: &SfCreationPreviewDto| p.problems.iter().any(|x| x.id == REFUSED_CHOICE_NOT_OFFERED);
        let (over, _) = preview(package(), &with(&["core:language:codex_named_unit_language_core_scr_languages_lst_24", "core:language:auran", "core:language:codex_named_unit_language_core_scr_languages_lst_8"]));
        assert!(refused(&over), "three picks over a count of two are refused");
        let (off, _) = preview(package(), &with(&["core:language:understand_ignan"]));
        assert!(refused(&off), "a language the offer's tag leaves out is refused");
        let (two, input) = preview(package(), &with(&["core:language:codex_named_unit_language_core_scr_languages_lst_24", "core:language:auran"]));
        assert!(!refused(&two), "{:?}", two.problems);

        // The sheet dialog offers the same slot with the saved picks, and refuses a third.
        let input = input.expect("a saveable build");
        let dialog = crate::sf_choices::preview(package(), &input);
        let slot = dialog.class_slots.iter().find(|s| s.slot_id == "core:race:human").expect("the dialog's bonus-language slot");
        assert_eq!(slot.count, 2);
        let saved = dialog.chosen.class_picks.clone().unwrap_or_default();
        assert_eq!(saved.iter().filter(|p| p.slot_id == "core:race:human").count(), 2, "{saved:?}");
        let mut changed = dialog.chosen.clone();
        let picks = changed.class_picks.get_or_insert_with(Vec::new);
        picks.retain(|p| p.slot_id != "core:race:human");
        picks.extend(["core:language:codex_named_unit_language_core_scr_languages_lst_24", "core:language:codex_named_unit_language_core_scr_languages_lst_8", "core:language:auran"].map(|l| pick("core:race:human", l)));
        let after = crate::sf_choices::preview(package(), &crate::sf_choices::apply(&input, &changed));
        assert!(after.problems.iter().any(|x| x.id == REFUSED_CHOICE_NOT_OFFERED), "the dialog refuses a third language: {:?}", after.problems);
    }

    /// A free-text pick (the scholar's "another field of biological science") is a `text` slot: the
    /// player's own words, saved as `(rule, text)`; a blank answer and a second answer over the count
    /// are refused, and the sheet dialog changes the saved words with the same checks.
    #[test]
    fn a_free_text_pick_is_typed_saved_and_changed_with_its_count_enforced() {
        let field = "core:ability:another_field_of_biological_science";
        let (_, mut r, _) = seed_requests().remove(2);
        r.picks.retain(|p| !p.slot_id.starts_with("core:ability:scholar") && !p.slot_id.starts_with("core:pool_option:scholar"));
        r.picks.push(pick("core:ability:scholar_theme_benefit_theme_knowledge", "core:pool_option:scholar_theme_chosen_skill_life_science"));
        r.picks.push(pick("core:pool_option:scholar_theme_chosen_skill_life_science", field));
        let (open, _) = preview(package(), &r);
        let text = open.slots.iter().find(|s| s.slot_id == field).unwrap_or_else(|| panic!("the field's text slot in {:?}", open.slots));
        assert_eq!((text.kind.as_str(), text.count, text.options.len()), ("text", 1, 0));
        assert!(!open.chosen_on_the_sheet.iter().any(|l| l.contains("Another Field")), "{:?}", open.chosen_on_the_sheet);
        let refused = |p: &SfCreationPreviewDto| p.problems.iter().any(|x| x.id == REFUSED_CHOICE_NOT_OFFERED);
        let with = |words: &[&str]| {
            let mut c = r.clone();
            c.picks.extend(words.iter().map(|w| pick(field, w)));
            c
        };
        assert!(refused(&preview(package(), &with(&["  "])).0), "a blank answer is refused");
        assert!(refused(&preview(package(), &with(&["Mycology", "Virology"])).0), "two answers over a count of one are refused");
        let (typed, input) = preview(package(), &with(&["Mycology"]));
        assert!(!refused(&typed) && typed.problems.iter().all(|p| !p.claim_blocking), "{:?}", typed.problems);
        let input = input.expect("a saveable build");
        assert!(input.chosen.selected_choices.iter().any(|c| c.choice_set_id == field && c.selection_id == "Mycology"), "saved as (rule, text)");

        let dialog = crate::sf_choices::preview(package(), &input);
        let slot = dialog.class_slots.iter().find(|s| s.slot_id == field).expect("the dialog's text slot");
        assert_eq!(slot.kind, "text");
        let mut changed = dialog.chosen.clone();
        let picks = changed.class_picks.get_or_insert_with(Vec::new);
        picks.retain(|p| p.slot_id != field);
        picks.push(pick(field, "Xenomycology"));
        let after_input = crate::sf_choices::apply(&input, &changed);
        let after = crate::sf_choices::preview(package(), &after_input);
        assert!(after.problems.iter().all(|p| p.id != REFUSED_CHOICE_NOT_OFFERED), "{:?}", after.problems);
        assert!(after_input.chosen.selected_choices.iter().any(|c| c.choice_set_id == field && c.selection_id == "Xenomycology"), "the change is saved");
    }

    /// The solarian's cross-class skills (`Skill Adept`: its one repeatable choice, picked twice, each
    /// `CHOOSE:SKILL|CROSSCLASS`) are a skill slot of count 2 over the skills that are not already the
    /// character's class skills; a class skill is refused, and a chosen skill becomes a class skill.
    #[test]
    fn a_cross_class_skill_pick_offers_only_skills_that_are_not_class_skills() {
        let feature = "core:ability:solarian_class_feature_skill_adept";
        let adept = "core:pool_option:solarian_skill_adept_solarian_skill_adept_choice";
        let mut r = request("core:race:android", "core:ability:themeless", "core:class:solarian", None, [0; 6], vec![pick(
            "core:ability:android",
            "core:ability:android_no_no_variant_ability",
        )]);
        let (first, _) = preview(package(), &r);
        let choice = first.slots.iter().find(|s| s.slot_id == feature).expect("the Skill Adept slot");
        assert_eq!((choice.count, choice.repeatable), (2, true), "its one repeatable option is picked twice");
        r.picks.extend([pick(feature, adept), pick(feature, adept)]);
        let (open, input) = preview(package(), &r);
        assert!(open.problems.iter().all(|x| x.id != REFUSED_CHOICE_NOT_OFFERED), "{:?}", open.problems);
        let slot = open.slots.iter().find(|s| s.slot_id == adept).unwrap_or_else(|| panic!("the skill adept slot in {:?}", open.slots));
        assert_eq!((slot.kind.as_str(), slot.count), ("skill", 2));
        let input = input.expect("computes");
        let (build, _) = sf_adapter::build_from_input(package(), &input).expect("builds");
        let class_skills = sf_defense::held(package(), &build).expect("held").class_skills;
        assert!(class_skills.contains("athletics"), "{class_skills:?}");
        let ids: Vec<&str> = slot.options.iter().map(|o| o.id.as_str()).collect();
        assert!(!ids.contains(&"athletics"), "a class skill is not offered: {ids:?}");
        assert!(ids.contains(&"computers"), "a cross-class skill is: {ids:?}");
        let mut over = r.clone();
        over.picks.push(pick(adept, "athletics"));
        assert!(preview(package(), &over).0.problems.iter().any(|x| x.id == REFUSED_CHOICE_NOT_OFFERED), "a class skill is refused");
        let mut chosen = r.clone();
        chosen.picks.push(pick(adept, "computers"));
        let (picked, input) = preview(package(), &chosen);
        assert!(picked.problems.iter().all(|x| x.id != REFUSED_CHOICE_NOT_OFFERED), "{:?}", picked.problems);
        let still = picked.slots.iter().find(|s| s.slot_id == adept).expect("the slot stays open to change");
        assert!(still.options.iter().any(|o| o.id == "computers"), "the chosen skill stays an option of its own slot");
        let (build, _) = sf_adapter::build_from_input(package(), &input.expect("computes")).expect("builds");
        assert!(sf_defense::held(package(), &build).expect("held").class_skills.contains("computers"), "the pick is a class skill");
    }

    /// What `discover` asks of a single-class build of `request` at `level` (14s, no auto picks).
    fn discover_at(request: &SfCreationRequest, level: u8) -> (Discovery, CharacterInput) {
        let mut input = compose_input(request, &[], &[], [14; 6]);
        input.chosen.class_levels.iter_mut().for_each(|c| c.level = level);
        (discover_in(&input), input)
    }

    fn discover_in(input: &CharacterInput) -> Discovery {
        let (build, _) = sf_adapter::build_from_input(package(), input).expect("builds");
        let sf = sf_defense::held(package(), &build).expect("held");
        discover(package(), &sf, &pool_counts(package(), &sf))
    }

    /// A mechanic whose AI is the drone is offered the drone's own picks (the chassis, the skill
    /// unit, the drone feats, the drone mods, the initial proficiency), keyed by the drone's choosing
    /// rules; the drone's feats do not join the master's feats count.
    #[test]
    fn a_mechanic_with_the_drone_is_offered_the_chassis_slot() {
        let drone = crate::sf_drone_print::tests::mechanic_1_input();
        let found = discover_in(&drone);
        let ids: Vec<&str> = found.slots.iter().map(|s| s.slot_id.as_str()).collect();
        let chassis = found.slots.iter().find(|s| s.slot_id == "core:companion_mod:drone").unwrap_or_else(|| panic!("no chassis slot in {ids:?}"));
        assert_eq!(chassis.count, 1);
        for option in ["combat", "hover", "stealth"] {
            let id = format!("core:pool_option:drone_chassis_selection_{option}");
            assert!(chassis.options.iter().any(|o| o.id == id), "{id} offered: {:?}", chassis.options);
        }
        for slot in ["core:companion_mod:drone#bonus1", "core:companion_mod:drone#bonus2", "core:companion_mod:drone#bonus3", "core:ability:drone"] {
            assert!(ids.contains(&slot), "{slot} offered: {ids:?}");
        }
        let mut exocortex = drone.clone();
        for feat in exocortex.chosen.selected_feats.iter_mut().filter(|f| f.ends_with("_drone")) {
            *feat = "core:ability:mechanic_artificial_intelligence_exocortex".to_owned();
        }
        let plain = discover_in(&exocortex);
        assert!(plain.slots.iter().all(|s| !s.slot_id.starts_with("core:companion_mod:")), "no drone, no drone slot");
        let (build, _) = sf_adapter::build_from_input(package(), &drone).expect("builds");
        let sf = sf_defense::held(package(), &build).expect("held");
        let master = discover_held(package(), &sf, &pool_counts(package(), &sf), false);
        assert_eq!(found.feat_picks, master.feat_picks, "the drone's feats are the drone's");
        assert_eq!(found.auto_picks, master.auto_picks, "the drone's automatic picks are the drone's");
    }

    /// A drone's feat that asks its own choice (the drone feat Skill Focus asks a skill) is offered
    /// under the follower's key, beside the mechanic's own Skill Focus slot, and the drone's saved
    /// pick under that key is no refused choice.
    #[test]
    fn a_drones_own_feat_choice_is_offered_under_the_followers_key() {
        let mut input = crate::sf_drone_print::tests::mechanic_1_input();
        input.chosen.selected_feats.push("core:feat:skill_focus".into());
        let choices = &mut input.chosen.selected_choices;
        choices.retain(|c| c.choice_set_id != "core:companion_mod:drone#bonus2");
        let key = codex::rules_core::pilot_compute::sf_companion::follower_choice_key("drone", "core:feat:skill_focus");
        for (set, option) in [
            ("core:feat:skill_focus", "engineering"),
            ("core:companion_mod:drone#bonus2", "core:pool_option:drone_feat_skill_focus"),
            ("core:pool_option:drone_feat_skill_focus", "core:feat:skill_focus"),
            (key.as_str(), "computers"),
        ] {
            choices.push(SelectedChoice { choice_set_id: set.into(), selection_id: option.into() });
        }
        let found = discover_in(&input);
        let ids: Vec<&str> = found.slots.iter().map(|s| s.slot_id.as_str()).collect();
        assert!(ids.contains(&"core:feat:skill_focus"), "the mechanic's own slot: {ids:?}");
        let drone = found.slots.iter().find(|s| s.slot_id == key).unwrap_or_else(|| panic!("no {key} slot in {ids:?}"));
        assert_eq!(drone.kind, "skill");
        let picks = [SfPickDto { slot_id: key.clone(), option_id: "computers".into() }];
        let refused: Vec<String> = pick_problems(&picks, &found.slots).into_iter().filter(|p| p.id == REFUSED_CHOICE_NOT_OFFERED).map(|p| p.message).collect();
        assert!(refused.is_empty(), "{refused:?}");
    }

    /// A drone mod the chosen chassis does not allow (the flight system on a combat drone below
    /// 11th level) is not offered, and the save refuses it; an allowed mod is not refused.
    #[test]
    fn a_drone_mod_the_chassis_does_not_allow_blocks_the_save() {
        let mechanic = |chassis: &str, drone_mod: &str| {
            request(
                "core:race:human",
                "core:ability:themeless",
                "core:class:mechanic",
                None,
                [0, 0, 0, 10, 0, 0],
                vec![
                    pick("core:ability:mechanic_class_feature_artificial_intelligence", "core:ability:mechanic_artificial_intelligence_drone"),
                    pick("core:companion_mod:drone", &format!("core:pool_option:drone_chassis_selection_{chassis}")),
                    pick("core:companion_mod:drone#bonus3", &format!("core:ability:drone_mod_{drone_mod}")),
                ],
            )
        };
        let refused = |r: &SfCreationRequest| preview(package(), r).0.problems.into_iter().filter(|p| p.id == REFUSED_CHOICE_NOT_OFFERED).collect::<Vec<_>>();
        let allowed = mechanic("combat", "camera");
        assert!(refused(&allowed).is_empty(), "{:?}", refused(&allowed));
        let flying = mechanic("combat", "flight_system");
        let problems = refused(&flying);
        assert!(problems.iter().any(|p| p.claim_blocking && p.message.contains("drone_mod_flight_system")), "{problems:?}");
        let root = tempdir("drone-mod").join("flying");
        let created = create_at_root(package(), &root, &flying, "test".into()).expect("answers");
        assert!(matches!(created, SfCreateResponse::Blocked { .. }), "{created:?}");
        assert!(!root.exists(), "nothing saved");
    }

    /// Greater resistance is gated "greater taken < resistance taken": with resistance held it is
    /// offered (its own pick does not count against its gate), and once held it offers the greater
    /// resistance to the energy its resistance holds.
    #[test]
    fn a_drone_with_resistance_is_offered_greater_resistance_to_its_energy() {
        let with = |mods: &[&str], energy: bool| {
            let mut input = crate::sf_drone_print::tests::mechanic_1_input();
            input.chosen.class_levels[0].level = 20;
            let choices = &mut input.chosen.selected_choices;
            choices.retain(|c| c.choice_set_id != "core:companion_mod:drone#bonus3");
            choices.extend(mods.iter().map(|m| SelectedChoice { choice_set_id: "core:companion_mod:drone#bonus3".into(), selection_id: format!("core:ability:drone_mod_{m}") }));
            if energy {
                choices.push(SelectedChoice { choice_set_id: "core:ability:drone_mod_resistance".into(), selection_id: "core:ability:drone_resistance_acid".into() });
            }
            discover_in(&input)
        };
        let mods = |found: &Discovery| found.slots.iter().find(|s| s.slot_id == "core:companion_mod:drone#bonus3").map(|s| s.options.iter().map(|o| o.id.clone()).collect::<Vec<_>>()).unwrap_or_default();
        assert!(!mods(&with(&["camera"], false)).contains(&"core:ability:drone_mod_greater_resistance".to_owned()), "no resistance, no greater resistance");
        let found = with(&["resistance"], true);
        assert!(mods(&found).contains(&"core:ability:drone_mod_greater_resistance".to_owned()), "{:?}", mods(&found));
        let found = with(&["resistance", "greater_resistance"], true);
        let ids: Vec<&str> = found.slots.iter().map(|s| s.slot_id.as_str()).collect();
        let greater = found.slots.iter().find(|s| s.slot_id == "core:ability:drone_mod_greater_resistance").unwrap_or_else(|| panic!("no greater resistance slot in {ids:?}"));
        assert_eq!(greater.options.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["core:ability:drone_greater_resistance_acid"]);
        // Held, the pick stays among the mods slot's options, so the save keeps it and the slot can change it.
        assert!(mods(&found).contains(&"core:ability:drone_mod_greater_resistance".to_owned()), "held greater resistance left the mods slot: {:?}", mods(&found));
        let picks: Vec<SfPickDto> = ["resistance", "greater_resistance"]
            .iter()
            .map(|m| SfPickDto { slot_id: "core:companion_mod:drone#bonus3".into(), option_id: format!("core:ability:drone_mod_{m}") })
            .collect();
        let refused: Vec<String> =
            pick_problems(&picks, &found.slots).into_iter().filter(|p| p.id == REFUSED_CHOICE_NOT_OFFERED).map(|p| p.message).collect();
        assert!(refused.is_empty(), "the save refuses the held picks: {refused:?}");
    }

    /// The technomancer's cache capacitor holds 1, 2 and 3 spells from 6th, 12th and 18th level (its
    /// progression variable reads the technomancer's level): each capacity is a slot whose one option is
    /// that spell slot, and a held spell slot is typed in.
    #[test]
    fn the_cache_capacitor_opens_one_slot_at_6th_12th_and_18th_level_and_each_is_typed() {
        let lines = [
            "core:ability:technomancer_class_feature_cache_capacitor",
            "core:ability:technomancer_class_feature_cache_capacitor#bonus1",
            "core:ability:technomancer_class_feature_cache_capacitor#bonus2",
        ];
        let race = pick("core:ability:android", "core:ability:android_no_no_variant_ability");
        let r = request("core:race:android", "core:ability:themeless", "core:class:technomancer", None, [0; 6], vec![race.clone()]);
        for (level, open) in [(5u8, 0usize), (6, 1), (11, 1), (12, 2), (17, 2), (18, 3), (20, 3)] {
            let (found, _) = discover_at(&r, level);
            let slots: Vec<&SfCreationSlotDto> = found.slots.iter().filter(|s| lines.contains(&s.slot_id.as_str())).collect();
            assert_eq!(slots.len(), open, "technomancer {level}: {slots:?}");
            assert!(slots.iter().all(|s| s.count == 1 && s.options.len() == 1), "{slots:?}");
        }
        let slot_1 = "core:ability:technomancer_cache_capacitor_slot_1";
        let mut held = r.clone();
        held.picks.push(pick(lines[0], slot_1));
        let (found, _) = discover_at(&held, 6);
        let typed = found.slots.iter().find(|s| s.slot_id == slot_1).unwrap_or_else(|| panic!("the spell slot's text slot in {:?}", found.slots));
        assert_eq!((typed.kind.as_str(), typed.count), (TEXT_SLOT, 1));
    }

    /// The battleflower's training (`BONUS:ABILITYPOOL|Bellflower Training Feat|1`, a pool whose member
    /// list names seven feats) is one more feat in the feats count the feats dialog refuses past.
    #[test]
    fn the_battleflower_training_is_one_more_feat_in_the_feats_count() {
        // The archetype asks for 2 ranks in Profession (Dancer).
        let envoy = |archetype: &str| {
            let r = request("core:race:human", "core:ability:themeless", "core:class:envoy", None, [0; 6], vec![pick("core:ability:envoy", archetype)]);
            let (_, mut input) = discover_at(&r, 2);
            input.chosen.skill_allocations.push(codex::rules_core::character_input::SkillAllocation { skill_id: "profession_dancer".into(), ranks: 2 });
            discover_in(&input)
        };
        let plain = envoy("core:ability:envoy_no_archetype");
        let flower = envoy("character_operations_manual:ability:envoy_archetype_battleflower");
        assert_eq!(flower.feat_picks - plain.feat_picks, 1, "{:?} vs {:?}", flower.chosen_on_the_sheet, plain.chosen_on_the_sheet);
        assert!(flower.chosen_on_the_sheet.iter().any(|l| l.contains("Battleflower Training")), "{:?}", flower.chosen_on_the_sheet);
    }

    /// The Starfinder choice census (STC-45 E6.1, intake §2c): every choice a Starfinder class,
    /// theme, race or archetype gives, with four answers each -- can the player pick it, can the
    /// player change it after, is its gate (the option's own level or prerequisite) enforced, is
    /// its count enforced -- and one verdict. A gap verdict names the card that owns it.
    mod choice_census {
        use super::*;
        use codex::rules_core::character_input::SkillAllocation;
        use codex::rules_core::sheet_rule::{offer_requires, Applies, Expr, Granter};

        /// The card that owns each gap verdict. A
        /// card that closes its gaps strikes its line: a gap with no card then fails the census.
        /// Every line is struck: any gap verdict fails the census.
        const GAP_CARDS: &[(&str, &str)] = &[];
        /// Verdicts that are not gaps.
        const NOT_GAPS: [&str; 5] = ["ok", "creation fact", "granted", "not a class, theme, race or archetype choice", "no record grants it"];
        /// The given-by of a record that no `granted_by`, offer or pool member list reaches: a helper
        /// record (a GM award, a template), not a class, theme, race or archetype choice.
        const NO_GRANT: &str = "no record grants it (no grant, offer or pool member list reaches it)";
        /// The census level: every class grant (`at_level` <= 20) is held.
        const LEVEL: u8 = 20;
        /// A guard on the branch walk, far above what the package needs.
        const MAX_BUILDS: usize = 20_000;

        #[derive(Clone)]
        struct Row {
            kind: String,
            root: String,
            level: String,
            pick: String,
            change: String,
            gate: String,
            count: String,
            note: String,
        }

        impl Row {
            fn verdict(&self) -> &'static str {
                if self.root.starts_with("out of scope") {
                    return "not a class, theme, race or archetype choice";
                }
                if self.root == NO_GRANT {
                    return "no record grants it";
                }
                match (self.pick.as_str(), self.change.as_str(), self.gate.as_str(), self.count.as_str()) {
                    ("no", ..) => "cannot pick",
                    (_, "no", ..) => "cannot change",
                    (_, _, "no", _) => "gate not enforced",
                    (_, _, _, "no") => "count not enforced",
                    (_, _, _, "creation fact") => "creation fact",
                    (_, _, _, "granted") => "granted",
                    _ => "ok",
                }
            }
        }

        fn row(kind: &str, pick: &str, change: &str, gate: &str, count: &str, note: impl Into<String>) -> Row {
            Row {
                kind: kind.into(),
                root: String::new(),
                level: String::new(),
                pick: pick.into(),
                change: change.into(),
                gate: gate.into(),
                count: count.into(),
                note: note.into(),
            }
        }

        fn base(id: &str) -> &str {
            id.split('#').next().unwrap_or(id)
        }

        /// The site a rule is part of: its id for its own offer, or `<base> pool <pool>` for a pool
        /// line (a record's `#bonusN` lines feeding one pool are one site).
        fn site_of(rule: &SheetRule) -> Option<String> {
            match (rule.offers.as_ref().filter(|o| o.id == rule.id), &rule.target, &rule.value) {
                (Some(_), ..) => Some(rule.id.clone()),
                // A constant of 0 or less takes picks away from a pool (a racial alternate's -1): no choice.
                (None, Some(BonusTarget::Pool(_)), SheetValue::Number(Expr::Const(n))) if *n <= 0 => None,
                (None, Some(BonusTarget::Pool(pool)), SheetValue::Number(_)) => Some(format!("{} pool {pool}", base(&rule.id))),
                _ => None,
            }
        }

        /// For each record, the rules that can hand it to a character other than its own
        /// `granted_by`: a pool line holding its pool's one record (`discover`'s auto pick), and an
        /// offer listing it.
        fn choosers(package: &SheetRulePackage) -> BTreeMap<String, Vec<String>> {
            let mut chooser_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for chooser in package.rules.values() {
                if let Some(BonusTarget::Pool(pool)) = &chooser.target {
                    if let Some(record) = package.find("ability", pool).or_else(|| package.find("pool_option", pool)) {
                        chooser_of.entry(record.clone()).or_default().push(chooser.id.clone());
                    }
                }
                let Some(offer) = chooser.offers.as_ref().filter(|o| o.id == chooser.id) else { continue };
                if !matches!(offer.from, OptionSet::Rules { .. }) {
                    continue;
                }
                for member in package.rules.values().filter(|r| offer_selects(offer, r)) {
                    chooser_of.entry(member.id.clone()).or_default().push(chooser.id.clone());
                }
            }
            // A pool line whose pool has a member list (`_pool_members.json`, the Abilities tab's
            // members) reaches every member of that list.
            let lists: BTreeMap<String, serde_json::Value> =
                serde_json::from_str(include_str!("../../../../data/starfinder-1e/sheet_rules/_pool_members.json")).expect("the member lists parse");
            for (pool, list) in &lists {
                let lines: Vec<&String> = package.rules.values().filter(|r| r.target == Some(BonusTarget::Pool(pool.clone()))).map(|r| &r.id).collect();
                if lines.is_empty() {
                    continue;
                }
                let named: Vec<&str> = list["rules"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect();
                let tags: Vec<&str> = list["any_tags"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect();
                let member_pool = list["member_pool"].as_str().unwrap_or_default();
                for member in package.rules.values().filter(|r| {
                    !r.id.contains('#')
                        && (named.contains(&r.id.as_str()) || (r.pool == member_pool && r.tags.iter().any(|t| tags.iter().any(|x| x.eq_ignore_ascii_case(t)))))
                }) {
                    chooser_of.entry(member.id.clone()).or_default().extend(lines.iter().map(|l| (*l).clone()));
                }
            }
            chooser_of
        }

        /// Who gives a site, walking `granted_by`, the offers that list a record and the pool lines
        /// that hold one up to a class, race, theme or archetype (or, out of scope, a site that is
        /// itself an item, feat, spell, ...); with the class level of the first class grant on the way.
        fn root_of(package: &SheetRulePackage, chooser_of: &BTreeMap<String, Vec<String>>, id: &str) -> (String, String) {
            let mut queue = std::collections::VecDeque::from([(base(id).to_owned(), None::<u8>)]);
            let mut seen = BTreeSet::new();
            // Whether the walk reached a record of another kind (a feat, an item, a spell, ...), which
            // a player may take: then the site is not traced, not "no record grants it".
            let mut reached_other = false;
            while let Some((id, level)) = queue.pop_front() {
                // A chooser's `#bonusN` line is held through its record.
                let id = base(&id).to_owned();
                if !seen.insert(id.clone()) {
                    continue;
                }
                let Some(rule) = package.rule(&id) else { continue };
                let kind = split_rule_id(&id).1;
                reached_other |= !matches!(kind, "ability" | "pool_option" | "template" | "companion_mod");
                let tagged = |t: &str| rule.tags.iter().any(|x| x == t);
                let found = match kind {
                    "class" | "race" => Some(format!("{kind} {id}")),
                    "ability" if rule.pool == "theme" && tagged("Theme Selection") => Some(format!("theme {id}")),
                    "ability" if rule.pool == "archetype" && tagged("Archetype") => Some(format!("archetype {id}")),
                    "ability" | "pool_option" | "template" | "companion_mod" => None,
                    other if seen.len() == 1 => Some(format!("out of scope ({other})")),
                    _ => None,
                };
                if let Some(found) = found {
                    return (found, level.map_or_else(|| "-".to_owned(), |l| l.to_string()));
                }
                for grant in &rule.granted_by {
                    match &grant.by {
                        Granter::Class { id: class, at_level } => {
                            if let Some(c) = package.find("class", class) {
                                queue.push_back((c.clone(), level.or(Some(*at_level))));
                            }
                        }
                        Granter::Race(race) => queue.push_back((race.clone(), level)),
                        Granter::Rule(r) | Granter::Choice(r) => queue.push_back((r.clone(), level)),
                        Granter::ClassSpellList { .. } | Granter::Deity(_) => {}
                    }
                }
                for chooser in chooser_of.get(&id).into_iter().flatten() {
                    queue.push_back((chooser.clone(), level));
                }
            }
            // Every record on the walk is a helper no record grants (a GM award and the awards it offers).
            if !reached_other {
                return (NO_GRANT.to_owned(), "-".to_owned());
            }
            // Not traced is not out of scope: the site keeps its gap verdict.
            ("not traced (no grant or offer reaches a class, race, theme or archetype)".to_owned(), "-".to_owned())
        }

        /// The held set of a 20th-level single-class character with its picks answered, every pool
        /// record held and the key-ability pick answered (creation's `settle`, at the census level).
        /// `held`: Abilities-tab picks the build holds (saved as held records, as the tab's Add saves them).
        fn settle_at(package: &SheetRulePackage, request: &SfCreationRequest, held: &[String]) -> Option<(SfHeld, Discovery, CharacterInput)> {
            let key = chosen_key_ability(package, request);
            let mut auto: Vec<String> = held.to_vec();
            let mut answered: Vec<SfPickDto> = Vec::new();
            let mut last = None;
            for _ in 0..5 {
                // 14s: every count read off an ability modifier (bonus languages) opens.
                let mut input = compose_input(request, &auto, &answered, [14; 6]);
                input.chosen.class_levels.iter_mut().for_each(|c| c.level = LEVEL);
                // Full ranks in every skill an option's gate reads (the battleflower's Profession (Dancer)):
                // the level-up adds ranks, so a rank gate is one the player can meet.
                input.chosen.skill_allocations =
                    rank_gated_skills(package).iter().map(|s| SkillAllocation { skill_id: s.clone(), ranks: LEVEL }).collect();
                let (build, _) = sf_adapter::build_from_input(package, &input).ok()?;
                let sf = sf_defense::held(package, &build).ok()?;
                let counts = pool_counts(package, &sf);
                let found = discover(package, &sf, &counts);
                let mut changed = false;
                for p in &found.auto_picks {
                    if !auto.contains(p) {
                        auto.push(p.clone());
                        changed = true;
                    }
                }
                for (slot_id, options) in &found.key_ability_slots {
                    if let Some((_, option)) = options.iter().find(|(a, _)| Some(*a) == key).or(options.first()) {
                        let pick = SfPickDto { slot_id: slot_id.clone(), option_id: option.clone() };
                        if !answered.contains(&pick) {
                            answered.push(pick);
                            changed = true;
                        }
                    }
                }
                if !changed {
                    return Some((sf, found, input));
                }
                last = Some((sf, found, input));
            }
            last
        }

        /// The pools the Abilities tab's Class Features adds to and removes from for this build
        /// (`abilities::add_starfinder_pick_at_root`): a pool the engine's budget grants that lists at
        /// least one member taking no parameter; with the held record of each such member the
        /// character qualifies for (what the tab's Add would save).
        fn abilities_tab(package: &SheetRulePackage, input: &CharacterInput) -> (BTreeSet<String>, Vec<String>) {
            use codex::rules_core::ability_budget::{ability_budget_in, ability_options_in, SubTab};
            use codex::rules_core::game_system::GameSystem;
            let system = GameSystem::Starfinder1e;
            let Ok(budget) = ability_budget_in(system, package, input, SubTab::ClassFeatures) else { return Default::default() };
            let Ok(options) = ability_options_in(system, package, input, SubTab::ClassFeatures) else { return Default::default() };
            let open: Vec<_> = options.into_iter().filter(|o| o.parameter.is_none() && budget.pool(&o.pool).is_some_and(|p| p.granted > 0)).collect();
            let records = open.iter().filter(|o| o.qualified).filter_map(|o| o.id.split_once(':').map(|(_, record)| record.to_owned())).collect();
            (open.into_iter().map(|o| o.pool).collect(), records)
        }

        /// The skills a record's gate reads ranks of (`SkillRanks` in an `applies`).
        fn rank_gated_skills(package: &SheetRulePackage) -> &'static [String] {
            static SKILLS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
            SKILLS.get_or_init(|| {
                fn walk(v: &serde_json::Value, out: &mut BTreeSet<String>) {
                    match v {
                        serde_json::Value::Object(map) => map.iter().for_each(|(k, v)| match (k.as_str(), v.as_str()) {
                            ("SkillRanks", Some(skill)) => {
                                out.insert(skill.to_owned());
                            }
                            _ => walk(v, out),
                        }),
                        serde_json::Value::Array(items) => items.iter().for_each(|v| walk(v, out)),
                        _ => {}
                    }
                }
                let mut out = BTreeSet::new();
                for rule in package.rules.values() {
                    walk(&serde_json::to_value(&rule.applies).expect("an applies serializes"), &mut out);
                }
                out.into_iter().collect()
            })
        }

        /// The four answers for one held choice rule in one build, from what `discover` made of it.
        /// Changing a pick after creation or level-up: the "Feats, spells and gear" dialog does,
        /// for every slot its preview of this build offers (`dialog`: a chosen feat's pick, or a
        /// class, race or theme pick).
        fn classify(
            package: &SheetRulePackage,
            sf: &SfHeld,
            found: &Discovery,
            counts: &BTreeMap<String, i64>,
            dialog: &crate::sf_choices::SfChoicesPreviewDto,
            tab_pools: &BTreeSet<String>,
            rule: &SheetRule,
        ) -> Option<Row> {
            let changeable = |slot_id: &str| {
                if dialog.feat_slots.iter().chain(&dialog.class_slots).any(|s| s.slot_id == slot_id) { "yes" } else { "no" }
            };
            let Some(offer) = rule.offers.as_ref().filter(|o| o.id == rule.id) else {
                let (Some(BonusTarget::Pool(pool)), SheetValue::Number(value)) = (&rule.target, &rule.value) else { return None };
                if count_of(package, sf, rule, value) <= 0 {
                    return None;
                }
                // A follower's pool line whose pool lists its members is a slot of its own (`member_list_slots`).
                if let Some(slot) = found.slots.iter().find(|s| s.slot_id == rule.id) {
                    return Some(row("pool", "yes", changeable(&slot.slot_id), "yes", "yes", format!("{} option(s), count {}", slot.options.len(), slot.count)));
                }
                if FEAT_POOLS.contains(&pool.as_str()) {
                    return Some(row("feat pool", "yes", "yes", "yes", "yes", "feats are chosen in the feats dialog; the pool's count joins the feats count it refuses past"));
                }
                return Some(match package.find("ability", pool).filter(|r| found.auto_picks.contains(r)) {
                    Some(record) => row("pool", "yes", "n/a", "n/a", "granted", format!("holds {record}, whose own choice is its own site")),
                    None if tab_pools.contains(pool) => row("pool", "yes", "yes", "yes", "yes", "added and removed on the Abilities tab's Class Features: count and gate refused in the backend"),
                    None if pool_lists_feats(pool) => row("feat pool", "yes", "yes", "yes", "yes", "its member list names feats: chosen in the feats dialog; the pool's count joins the feats count it refuses past"),
                    None => row("pool", "no", "no", "n/a", "no", "no chooser record: printed as chosen on the sheet"),
                });
            };
            if found.key_ability_slots.iter().any(|(id, _)| id == &rule.id) {
                return Some(row("key ability", "yes", "n/a", "n/a", "creation fact", "answered by the class's key ability"));
            }
            // A follower's feat choice is offered under the follower's key (`discover`).
            let follower_key = sf.facts.race.as_deref().map(|race| codex::rules_core::pilot_compute::sf_companion::follower_choice_key(race, &rule.id));
            if let Some(slot) = found.slots.iter().find(|s| s.slot_id == rule.id || Some(&s.slot_id) == follower_key.as_ref()) {
                // `discover` offers only the members whose gate (the set's `requires`, the member's own
                // `applies`) includes this character: a gated set's gate is enforced when every option
                // the slot offers passes the held set's own option test.
                let gated = matches!(offer.from, OptionSet::Rules { .. })
                    && (offer_requires(offer) != Applies::Always
                        || package.rules.values().any(|r| offer_selects(offer, r) && r.applies != Applies::Always));
                let enforced = slot.options.iter().all(|o| package.rule(&o.id).is_some_and(|m| offer_option_includes(package, &sf.held, &sf.facts, rule, m)));
                let gate = match (gated, enforced) {
                    (false, _) => "n/a",
                    (true, true) => "yes",
                    (true, false) => "no",
                };
                return Some(row(&slot.kind, "yes", changeable(&slot.slot_id), gate, "yes", format!("{} option(s), count {}", slot.options.len(), slot.count)));
            }
            let n = count_of(package, sf, rule, &offer.count);
            if counts.get(&rule.id).map_or(n, |p| n * p) <= 0 {
                return None;
            }
            Some(match &offer.from {
                OptionSet::Rules { pool, .. } if FEAT_POOLS.contains(&pool.as_str()) => {
                    row("feat pool", "yes", "yes", "yes", "yes", "feats are chosen in the feats dialog; the offer's count joins the feats count it refuses past")
                }
                OptionSet::Rules { .. } if !offer_open(package, &sf.held, &sf.facts, rule) => return None,
                OptionSet::Rules { .. } => row("option", "no", "no", "n/a", "no", "no option in the package: printed as chosen on the sheet"),
                OptionSet::Languages(_) => row("languages", "no", "no", "n/a", "no", "printed as chosen on the sheet"),
                OptionSet::Skills(_) => row("skill", "no", "no", "n/a", "no", "a cross-class skill pick: printed as chosen on the sheet"),
                _ => row("other", "no", "no", "n/a", "no", "printed as chosen on the sheet"),
            })
        }

        /// A pool line of a negative constant takes a pick away (a racial alternate's -1 on the +2
        /// stat bonus): it is not a choice site. A record that no grant, offer or pool member list
        /// reaches (a GM award, a template) is not a gap; a member of a pool a class fills is traced
        /// to that class.
        #[test]
        fn census_a_pool_deduction_is_no_site_and_a_record_nothing_grants_is_no_gap() {
            let package = package();
            let rule = |id: &str| package.rule(id).unwrap_or_else(|| panic!("{id} is in the package"));
            assert_eq!(site_of(rule("core:ability:technomancer_class_feature_magic_hack#bonus1")), None, "a -1 pool line is no site");
            assert_eq!(
                site_of(rule("core:ability:operative_exploit_combat_trick")).as_deref(),
                Some("core:ability:operative_exploit_combat_trick pool feat"),
                "a +1 pool line stays a site"
            );
            let chooser_of = choosers(package);
            let (root, _) = root_of(package, &chooser_of, "core:ability:1_bonus_feat");
            assert_eq!(root, NO_GRANT, "a GM award is held by nothing");
            let mut gap = row("never offered", "no", "no", "n/a", "no", "");
            gap.root = root;
            assert_eq!(gap.verdict(), "no record grants it");
            let (root, _) = root_of(package, &chooser_of, "core:ability:1_level_1_spell_cast");
            assert_eq!(root, NO_GRANT, "offered only by a GM award that nothing grants");
            let (root, _) = root_of(package, &chooser_of, "core:ability:technomancer_cache_capacitor_slot_2");
            assert_eq!(root, "class core:class:technomancer", "offered by the cache capacitor's second line");
            let (root, _) = root_of(package, &chooser_of, "core:ability:operative_exploit_combat_trick");
            assert_eq!(root, "class core:class:operative", "an exploit is a member of the operative's exploit pool");
            let (root, _) = root_of(package, &chooser_of, "core:ability:drone_mod_weapon_proficiency");
            assert_eq!(root, "race core:race:drone", "a member of the drone chassis's pool");
        }

        /// Census on the real package. Prints one `census` line per site and one `verdict` line per
        /// verdict with its count; fails when a gap names no card.
        #[test]
        #[ignore = "slow"]
        fn starfinder_choice_census_every_class_theme_race_and_archetype_choice_has_a_verdict_and_each_gap_a_card() {
            let package = package();
            let chooser_of = choosers(package);
            let (lists, _) = preview(package, &SfCreationRequest::default());
            let start = |race: &str, theme: &str, class: &SfClassOptionDto| SfCreationRequest {
                race_id: Some(race.to_owned()),
                theme_id: Some(theme.to_owned()),
                class_id: Some(class.id.clone()),
                key_ability: class.key_ability_options.first().map(|o| o.id.clone()),
                ..SfCreationRequest::default()
            };
            let (race0, theme0, class0) = (&lists.races[0].id, &lists.themes[0].id, &lists.classes[0]);
            // A build is a creation request and the Abilities-tab picks it holds.
            let mut queue: std::collections::VecDeque<(SfCreationRequest, Vec<String>)> = std::collections::VecDeque::new();
            queue.extend(lists.classes.iter().map(|c| (start(race0, theme0, c), Vec::new())));
            queue.extend(lists.races.iter().map(|r| (start(&r.id, theme0, class0), Vec::new())));
            queue.extend(lists.themes.iter().map(|t| (start(race0, &t.id, class0), Vec::new())));

            // Each (slot, option) is branched once, from the first build that offers it.
            let mut tried: BTreeSet<(String, String)> = BTreeSet::new();
            let mut sites: BTreeMap<String, Row> = BTreeMap::new();
            let (mut builds, mut refused, mut save_refused) = (0usize, 0usize, 0usize);
            while let Some((request, held)) = queue.pop_front() {
                builds += 1;
                assert!(builds <= MAX_BUILDS, "the branch walk passed {MAX_BUILDS} builds");
                let Some((sf, found, input)) = settle_at(package, &request, &held) else {
                    refused += 1;
                    println!("refused\t{:?}\t{:?}\t{:?}\t{held:?}", request.race_id, request.class_id, request.picks.iter().map(|p| &p.option_id).collect::<Vec<_>>());
                    continue;
                };
                let counts = pool_counts(package, &sf);
                let dialog = crate::sf_choices::preview(package, &input);
                let (tab_pools, tab_records) = abilities_tab(package, &input);
                for rule in held_rules(package, &sf) {
                    let Some(site) = site_of(rule) else { continue };
                    if let Some(r) = classify(package, &sf, &found, &counts, &dialog, &tab_pools, rule) {
                        sites.entry(site).or_insert(r);
                    }
                }
                // The save check of this build's own picks (`pick_problems`' "not one of its options"). A pick the save refuses
                // that the same build without it offers is a pick its slot drops once held: its site cannot be
                // picked. A pick that needs the pick it replaced (a feat after its prerequisite) is refused rightly.
                for slot in &found.slots {
                    let picks: Vec<SfPickDto> = request.picks.iter().filter(|p| p.slot_id == slot.slot_id).cloned().collect();
                    let offered = |id: &str| slot.options.iter().any(|o| o.id == id);
                    for pick in picks.iter().filter(|p| slot.kind != TEXT_SLOT && !offered(&p.option_id)) {
                        let mut without = request.clone();
                        without.picks.retain(|p| p != pick);
                        let drops_once_held = settle_at(package, &without, &held)
                            .is_some_and(|(_, f, _)| f.slots.iter().any(|s| s.slot_id == slot.slot_id && s.options.iter().any(|o| o.id == pick.option_id)));
                        println!("save refused\t{}\t{}\t{}", slot.slot_id, pick.option_id, if drops_once_held { "dropped once held" } else { "needs the pick it replaced" });
                        if drops_once_held {
                            save_refused += 1;
                            let site = package.rule(&slot.slot_id).and_then(site_of).unwrap_or_else(|| slot.slot_id.clone());
                            sites.insert(site, row(&slot.kind, "no", "no", "n/a", "yes", "the save refuses a pick this slot offers before it is held"));
                        }
                    }
                }
                // A follower's choices (the drone's), each read in the follower's own held set.
                for follower in crate::sf_drone_print::follower_held(package, &sf).unwrap_or_default() {
                    let counts = pool_counts(package, &follower);
                    for rule in held_rules(package, &follower) {
                        let Some(site) = site_of(rule) else { continue };
                        if let Some(r) = classify(package, &follower, &found, &counts, &dialog, &BTreeSet::new(), rule) {
                            sites.entry(site).or_insert(r);
                        }
                    }
                }
                for slot in found.slots.iter().filter(|s| s.kind == "option") {
                    for option in &slot.options {
                        if tried.insert((slot.slot_id.clone(), option.id.clone())) {
                            let mut child = request.clone();
                            // A slot with room left takes one more pick (a drone's greater resistance
                            // needs its resistance taken); a full slot's picks are replaced.
                            if child.picks.iter().filter(|p| p.slot_id == slot.slot_id).count() >= slot.count {
                                child.picks.retain(|p| p.slot_id != slot.slot_id);
                            } else if child.picks.iter().any(|p| p.slot_id == slot.slot_id) {
                                // An added pick may gate on the own choice of a pick already in the slot (greater
                                // resistance to an energy needs resistance to it): each such empty choice takes its first option.
                                let own_choices: BTreeSet<String> = child.picks.iter().filter(|p| p.slot_id == slot.slot_id).map(|p| p.option_id.clone()).collect();
                                for other in found.slots.iter().filter(|s| s.kind == "option" && own_choices.contains(&s.slot_id)) {
                                    if let Some(first) = other.options.first().filter(|_| !child.picks.iter().any(|p| p.slot_id == other.slot_id)) {
                                        child.picks.push(SfPickDto { slot_id: other.slot_id.clone(), option_id: first.id.clone() });
                                    }
                                }
                            }
                            child.picks.push(SfPickDto { slot_id: slot.slot_id.clone(), option_id: option.id.clone() });
                            queue.push_back((child, held.clone()));
                        }
                    }
                }
                // Each Abilities-tab member that is a choice site itself is held once, from the first build
                // that offers it (an operative exploit's own bonus feat is read only on a build that holds it).
                let a_site = |id: &String| package.rule(id).into_iter().chain(siblings(package, id)).any(|r| site_of(r).is_some());
                for record in tab_records.into_iter().filter(a_site) {
                    if tried.insert(("abilities tab".to_owned(), record.clone())) {
                        let mut more = held.clone();
                        more.push(record);
                        queue.push_back((request.clone(), more));
                    }
                }
            }

            // Every choice site in the package that no build held (or held open): nothing offers it.
            for rule in package.rules.values() {
                let Some(site) = site_of(rule) else { continue };
                sites.entry(site).or_insert_with(|| row("never offered", "no", "no", "n/a", "no", "no census build holds it open: nothing in the app offers it"));
            }
            for (site, r) in sites.iter_mut() {
                let id = site.split(' ').next().unwrap_or(site);
                (r.root, r.level) = root_of(package, &chooser_of, id);
            }

            // The per-level choices every class gives, read from the creation, level-up and choices code.
            let mut level_rows: Vec<(String, Row)> = Vec::new();
            // Skill ranks: `pick` reads the ranks the creation saves, `change` an edit through the choices
            // path (the sheet's "Skill ranks" dialog), `count` the per-skill maximum refused on that path.
            use crate::sf_choices::{apply as apply_choices, preview as preview_choices, SfChoicesDto};
            use crate::sf_level_up::{SfSkillRanksDto, REFUSED_SKILL_RANKS};
            let skills = skill_options(package, &[]);
            let ranks_in = |skill: &str, ranks: i64| SfChoicesDto { skill_ranks: Some(vec![SfSkillRanksDto { skill: skill.to_owned(), ranks }]), ..SfChoicesDto::default() };
            let over_maximum = |input: &CharacterInput| preview_choices(package, input).problems.iter().any(|p| p.id == REFUSED_SKILL_RANKS);
            let yes_no = |b: bool| if b { "yes" } else { "no" };
            for class in &lists.classes {
                let asked = SfCreationRequest { choices: Some(ranks_in(&skills[0].id, 1)), ..start(race0, theme0, class) };
                let (shown, created) = preview(package, &asked);
                let created = created.filter(|_| !shown.problems.iter().any(|p| p.id == REFUSED_SKILL_RANKS));
                let pick = created.as_ref().is_some_and(|i| i.chosen.skill_allocations.iter().any(|a| a.skill_id == skills[0].id && a.ranks == 1));
                let change = created.as_ref().is_some_and(|i| {
                    let edited = apply_choices(i, &ranks_in(&skills[1].id, 1));
                    edited.chosen.skill_allocations.iter().map(|a| (a.skill_id.as_str(), a.ranks)).eq([(skills[1].id.as_str(), 1)]) && !over_maximum(&edited)
                });
                let count = created.as_ref().is_some_and(|i| over_maximum(&apply_choices(i, &ranks_in(&skills[1].id, 2))));
                let mut ranks = row("skill ranks", yes_no(pick), yes_no(change), "n/a", yes_no(count), "asked at creation and saved; the sheet's Skill ranks dialog edits them (the choices path); the level-up adds them; ranks in one skill above the character level are refused on each");
                (ranks.root, ranks.level) = (format!("class {}", class.id), "1-20".to_owned());
                level_rows.push((format!("{} skill ranks", class.id), ranks));
            }
            let mut feats = row("advancement feats", "yes", "yes", "yes", "yes", "the feats dialog checks prerequisites and repeats, and refuses a feat past the count (advancement, feat pools, the Custom tab's feat add)");
            (feats.root, feats.level) = ("character level".to_owned(), "1, 3, 5, ...".to_owned());
            level_rows.push(("character feats".to_owned(), feats));
            // Ability increases: a level-5 soldier built through the level-up, its increase changed through
            // the choices path (`save_at_root`); `change` is `yes` only if the saved scores move.
            let moved = {
                use crate::sf_choices::{choices_of, save_at_root, SfChoicesDto, SfChoicesRequest, SfIncreaseDto};
                let root = tempdir("sf-census-increase").join("soldier");
                crate::sf_level_up::tests::create_seed("SF-Soldier-3", &root);
                for level in 2..=5u8 {
                    let four: Vec<String> = if level == 5 { ["STR", "DEX", "CON", "INT"].map(String::from).to_vec() } else { Vec::new() };
                    crate::sf_level_up::tests::level_once(&root, "core:class:soldier", &BTreeMap::new(), &four);
                }
                let before = SavedCharacterStore::load(&root).expect("loads").character_input;
                let changed = SfChoicesDto {
                    class_picks: None,
                    ability_increases: Some(vec![SfIncreaseDto { level: 5, abilities: ["STR", "DEX", "CON", "WIS"].map(String::from).to_vec() }]),
                    ..choices_of(&before)
                };
                let request = SfChoicesRequest { character_id: "soldier".into(), saved_at: "2026-12-07T00:00:00Z".into(), choices: Some(changed) };
                let saved = matches!(save_at_root(package, &root, &request), Ok(SfCreateResponse::Saved { .. }));
                let after = SavedCharacterStore::load(&root).expect("loads").character_input;
                std::fs::remove_dir_all(root.parent().expect("the temp folder")).ok();
                saved && crate::sf_level_up::finals(&after) != crate::sf_level_up::finals(&before)
            };
            let mut increases = row("ability increases", "yes", yes_no(moved), "yes", "yes", "the level-up records each raised score and refuses an increase not due or not four different scores; the sheet's Ability increases picker changes one after, undoing it and replaying the later levels by the engine's step");
            (increases.root, increases.level) = ("character level".to_owned(), "5, 10, 15, 20".to_owned());
            level_rows.push(("character ability increases".to_owned(), increases));

            let card_of = |r: &Row| -> Option<&'static str> {
                GAP_CARDS.iter().find(|(key, _)| *key == r.kind).or_else(|| GAP_CARDS.iter().find(|(key, _)| *key == r.verdict())).map(|(_, card)| *card)
            };
            let mut verdicts: BTreeMap<&str, usize> = BTreeMap::new();
            let mut unowned: Vec<String> = Vec::new();
            println!("census\tsite\tkind\tgiven by\tlevel\tpick\tchange\tgate\tcount\tverdict\tcard\tnote");
            for (site, r) in sites.iter().chain(level_rows.iter().map(|(s, r)| (s, r))) {
                let verdict = r.verdict();
                *verdicts.entry(verdict).or_default() += 1;
                let card = if NOT_GAPS.contains(&verdict) { Some("-") } else { card_of(r) };
                if card.is_none() {
                    unowned.push(format!("{site}: {verdict}"));
                }
                println!(
                    "census\t{site}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{verdict}\t{}\t{}",
                    r.kind, r.root, r.level, r.pick, r.change, r.gate, r.count, card.unwrap_or("NONE"), r.note
                );
            }
            println!("builds\t{builds}\trefused\t{refused}\tsave refused\t{save_refused}\tsites\t{}", sites.len() + level_rows.len());
            for (verdict, n) in &verdicts {
                println!("verdict\t{verdict}\t{n}");
            }
            assert!(builds > refused, "every census build was refused");
            assert!(unowned.is_empty(), "{} gap(s) name no card: {unowned:#?}", unowned.len());
        }
    }
}
