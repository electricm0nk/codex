//! SD-36 Epic F6b: the skill bonuses a character's held FEAT records grant, folded per skill --
//! read off the converted records, never a per-feat table.
//!
//! # Mechanism (one rule, no per-feat cases)
//!
//! Input: the character's rendered sheet lines (`render_sheet` via
//! [`PilotBaseChassisComputation::with_sheet_rules`](super::PilotBaseChassisComputation::with_sheet_rules)),
//! so the fold reads exactly the lines the sheet prints, evaluated by the one evaluator. A line
//! folds into a skill total when:
//!
//! - it is a feat line (`kind == "feat"`) whose converted rule targets
//!   `BonusTarget::Skill(<skill>)` or `BonusTarget::SkillGroup(<family>)`, and
//! - it resolved to a number (`SheetLineValue::Resolved`), and
//! - it carries no situational condition (a conditional bonus is printed on its own line and
//!   not added to the always-on total -- "print the rule text once").
//!
//! Per skill, contributions fold by bonus type the way the package's own `Var` fold does:
//! untyped, negative and `STACKING_TYPES` contributions sum; two of any other type take the max.
//!
//! A held feat line that targets a skill but evaluated to words is Unknown by name
//! ([`FeatSkillBonuses::unknown`]); a conditional one is listed in
//! [`FeatSkillBonuses::situational`]. Neither is added.
//!
//! Not in this fold (named remainder): `BonusTarget::Chosen` feats whose target is the
//! character's pick (Skill Focus: `pilot_compute_corpus::skill_focus_bonus`), `SkillSituation`
//! targets (printed with their situation), and character traits (`skill_allocation`'s trait rows).
//! Racial traits, class features and the abilities a worn item grants (the bracers' Aspect of the
//! Falcon) fold the same way, apart ([`FeatSkillBonuses::racial_and_class`]). A stowed item's
//! granted lines carry no number (`with_sheet_rules`), so they add nothing.
//! A racial trait whose target is its own pick (the gnome's Academician) folds into the skill the
//! saved choice names ([`feat_skill_bonuses_with_picks`]).

use std::collections::{BTreeMap, BTreeSet};

use crate::rules_core::character_input::SelectedChoice;
use crate::rules_core::sheet_rule::{split_rule_id, BonusTarget, Granter, SheetLine, SheetLineValue, SheetRulePackage, WeaponRef, STACKING_TYPES};

/// One feat line's contribution to a skill (or a skill family).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatSkillContribution {
    /// The package skill id (`perception`, `sense_motive`), or the family (`knowledge`) for a
    /// `SkillGroup` target.
    pub skill: String,
    /// `true` for a `SkillGroup` target: the bonus applies to every skill of the family.
    pub group: bool,
    pub value: i32,
    /// The feat line's rule id (`core_rulebook:feat:alertness#bonus1`).
    pub rule_id: String,
    /// The feat line's label, as the sheet prints it.
    pub label: String,
    /// The bonus type's name, when typed.
    pub bonus_type: Option<String>,
}

/// A feat line that targets a skill but is not added to its total, and why.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatSkillNotFolded {
    pub skill: String,
    pub rule_id: String,
    pub label: String,
    /// The situational condition, or the reason the value is Unknown.
    pub reason: String,
}

/// The fold's answer for one character.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatSkillBonuses {
    /// Folded total per skill id (exact targets).
    pub skills: BTreeMap<String, i32>,
    /// Folded total per skill family (`SkillGroup` targets), applied to every family member.
    pub groups: BTreeMap<String, i32>,
    /// Every folded contribution, in line order.
    pub contributions: Vec<FeatSkillContribution>,
    /// Conditional lines: printed with their condition, not added.
    pub situational: Vec<FeatSkillNotFolded>,
    /// Lines whose value the evaluator left as words: Unknown, not added.
    pub unknown: Vec<FeatSkillNotFolded>,
    /// The same fold over the held racial traits' and class features' lines (Keen Senses' +2
    /// Perception, Trapfinding's Disable Device), which the sheet's skill totals add as their
    /// `skill.trait_modifier` rows (SD-42 E4.17 (b)). Not on the wire: the sheet prints those lines
    /// itself.
    #[serde(skip)]
    pub racial_and_class: Option<Box<FeatSkillBonuses>>,
    /// The character's trait lines, one per trait and skill with the trait's bonus type
    /// (`skill_allocation::trait_skill_lines`), which the sheet's `skill.trait_modifier` rows add.
    /// Set by the sheet; not on the wire.
    #[serde(skip)]
    pub traits: Option<Box<FeatSkillBonuses>>,
}

/// The skill (or family) a feat rule targets, if it targets one.
fn skill_target(target: Option<&BonusTarget>) -> Option<(String, bool)> {
    match target? {
        BonusTarget::Skill(skill) => Some((skill.clone(), false)),
        BonusTarget::SkillGroup(family) => Some((family.to_lowercase(), true)),
        _ => None,
    }
}

/// Folds `contributions` by bonus type (see the module doc).
fn fold(contributions: &[&FeatSkillContribution]) -> i32 {
    fold_skill_lines(contributions).0
}

/// The one fold of a skill's bonuses over the lines of every source (feats, traits, racial traits,
/// class features, item-granted abilities, worn items): a penalty, an untyped bonus and the types
/// the game mode lets stack (`STACKING_TYPES`) sum; of any other type only the highest counts (the
/// first of equal ones). Returns the total and, for each line left out, why, in the sheet's words.
pub fn fold_skill_lines(lines: &[&FeatSkillContribution]) -> (i32, Vec<String>) {
    fn non_stacking(c: &FeatSkillContribution) -> Option<&str> {
        c.bonus_type.as_deref().filter(|name| c.value >= 0 && !STACKING_TYPES.contains(name))
    }
    let mut highest: BTreeMap<&str, &FeatSkillContribution> = BTreeMap::new();
    let mut total = 0;
    for c in lines.iter().copied() {
        match non_stacking(c) {
            None => total += c.value,
            Some(name) => {
                let best = highest.entry(name).or_insert(c);
                if c.value > best.value {
                    *best = c;
                }
            }
        }
    }
    total += highest.values().map(|c| c.value).sum::<i32>();
    let left_out = lines
        .iter()
        .filter_map(|c| {
            let name = non_stacking(c)?;
            let best = highest[name];
            (!std::ptr::eq(*c, best)).then(|| {
                format!("{} {:+} {name} does not count: {} {:+} is the higher {name} bonus, and {name} bonuses do not stack", c.label, c.value, best.label, best.value)
            })
        })
        .collect();
    (total, left_out)
}

/// What the `added` lines add to a skill beside the `held` lines already counted in another term
/// of its total, in one fold over both: the fold of both less the fold of `held`. The words are
/// the lines the fold of both leaves out that the fold of `held` alone did not.
pub fn skill_lines_add(held: &[&FeatSkillContribution], added: &[&FeatSkillContribution]) -> (i32, Vec<String>) {
    let (before, held_left_out) = fold_skill_lines(held);
    let both: Vec<&FeatSkillContribution> = held.iter().chain(added).copied().collect();
    let (after, left_out) = fold_skill_lines(&both);
    (after - before, left_out.into_iter().filter(|words| !held_left_out.contains(words)).collect())
}

impl FeatSkillBonuses {
    /// The folded lines that apply to `skill` (`knowledge_local`): its own, and every family line
    /// it belongs to (`knowledge`), the class-skill family rule.
    pub fn lines_on(&self, skill: &str) -> Vec<&FeatSkillContribution> {
        self.contributions
            .iter()
            .filter(|c| if c.group { skill == c.skill || skill.strip_prefix(c.skill.as_str()).is_some_and(|rest| rest.starts_with('_')) } else { c.skill == skill })
            .collect()
    }

    /// Every line a skill's total counts before its worn items, in the order the sheet adds them:
    /// the feats' ([`Self::lines_on`]), the traits' and the racial traits' and class features'.
    pub fn held_lines_on(&self, skill: &str) -> Vec<&FeatSkillContribution> {
        let mut lines = self.lines_on(skill);
        for other in [&self.traits, &self.racial_and_class].into_iter().flatten() {
            lines.extend(other.lines_on(skill));
        }
        lines
    }
}

/// The feat skill-bonus fold over a character's rendered `lines`, and beside it
/// ([`FeatSkillBonuses::racial_and_class`]) the same fold over its racial traits and class features,
/// printed or not: `unprinted` are the held rules that print no line
/// (`PilotBaseChassisComputation::held_unprinted_lines`), such as a flier's Maneuverability (Clumsy),
/// whose -8 on Fly counts all the same.
pub fn feat_skill_bonuses(package: &SheetRulePackage, lines: &[SheetLine], unprinted: &[SheetLine]) -> FeatSkillBonuses {
    feat_skill_bonuses_with_picks(package, lines, unprinted, &[])
}

/// [`feat_skill_bonuses`], with the character's saved `choices`: a racial trait whose target is the skill
/// its own pick names (the gnome's Academician, +2 on one Knowledge skill) adds to that skill.
pub fn feat_skill_bonuses_with_picks(package: &SheetRulePackage, lines: &[SheetLine], unprinted: &[SheetLine], choices: &[SelectedChoice]) -> FeatSkillBonuses {
    let mut out = skill_bonuses_of(package, lines.iter(), &[], |line| line.kind == "feat");
    out.racial_and_class = Some(Box::new(skill_bonuses_of(package, lines.iter().chain(unprinted), choices, |line| {
        matches!(line.kind.as_str(), "race_trait" | "class_feature") || is_item_granted_ability(package, line)
    })));
    out
}

/// The skills a line's bonus goes to: the rule's fixed skill or family, or for a racial trait whose
/// target is its own choice, each skill the saved picks name (`skill:knowledge_engineering`).
fn line_skills(package: &SheetRulePackage, line: &SheetLine, choices: &[SelectedChoice]) -> BTreeSet<(String, bool)> {
    let target = package.rule(&line.id).and_then(|rule| rule.target.as_ref());
    match target {
        Some(BonusTarget::Chosen(choice)) if line.kind == "race_trait" => choices
            .iter()
            .filter(|pick| pick.choice_set_id == *choice)
            .filter_map(|pick| Some((pick.selection_id.strip_prefix("skill:")?.to_owned(), false)))
            .collect(),
        _ => skill_target(target).into_iter().collect(),
    }
}

/// An `ability` line an equipment record grants (`ABILITY:...|AUTOMATIC|...` on the item).
fn is_item_granted_ability(package: &SheetRulePackage, line: &SheetLine) -> bool {
    let principal = line.id.split('#').next().unwrap_or(&line.id);
    line.kind == "ability"
        && package.rule(principal).is_some_and(|rule| {
            rule.granted_by.iter().any(|grant| matches!(&grant.by, Granter::Rule(granter) if split_rule_id(granter).1 == "equipment"))
        })
}

/// What the abilities a worn item grants add to ranged attack rolls (the bracers' Aspect of the
/// Falcon, +1 competence): their resolved, unconditional lines that target every attack or ranged
/// attacks, folded by bonus type. Returns the total and each line as `<label> <+n>`.
pub fn worn_item_ranged_attack_bonus(package: &SheetRulePackage, lines: &[SheetLine]) -> (i32, Vec<String>) {
    let (every, ranged) = worn_item_attack_lines(package, lines);
    let contributions: Vec<FeatSkillContribution> = every.into_iter().chain(ranged).collect();
    let of: Vec<&FeatSkillContribution> = contributions.iter().collect();
    (fold(&of), contributions.iter().map(|c| format!("{} {:+}", c.label, c.value)).collect())
}

/// The lines [`worn_item_ranged_attack_bonus`] folds, unfolded: those on every attack, then those
/// on ranged attacks only.
fn worn_item_attack_lines(package: &SheetRulePackage, lines: &[SheetLine]) -> (Vec<FeatSkillContribution>, Vec<FeatSkillContribution>) {
    let (mut every, mut ranged) = (Vec::new(), Vec::new());
    for line in lines.iter().filter(|line| line.condition.is_none() && is_item_granted_ability(package, line)) {
        let Some(rule) = package.rule(&line.id) else { continue };
        let SheetLineValue::Resolved(value) = line.value else { continue };
        let into = match rule.target {
            Some(BonusTarget::Attack | BonusTarget::WeaponAttack(WeaponRef::Any)) => &mut every,
            Some(BonusTarget::WeaponAttack(WeaponRef::Ranged)) => &mut ranged,
            _ => continue,
        };
        into.push(FeatSkillContribution {
            skill: "attack".to_owned(),
            group: false,
            value,
            rule_id: line.id.clone(),
            label: line.label.clone(),
            bonus_type: rule.bonus_type.as_ref().map(|t| t.name.clone()),
        });
    }
    (every, ranged)
}

/// What a ranged attack takes from worn items beyond what every attack takes, for a character over
/// the live rule package: a thrown line adds it to its melee line's value, which already holds the
/// every-attack lines. The value is the ranged fold less the every-attack fold (one bonus type
/// counts once across both); the words name the ranged-only lines. `(0, "")` when no worn item
/// grants a rule, or no package loads.
pub fn worn_item_ranged_attack_term(input: &crate::rules_core::character_input::CharacterInput) -> (i16, String) {
    worn_item_attack_terms(input).ranged_over_every()
}

/// What worn items add to attack rolls, rendered once per character: the lines the abilities they
/// grant state on every or every ranged attack ([`worn_item_ranged_attack_bonus`]), and a worn
/// record's own lines on attacks with a weapon it names (Greater Bracers of Archery: +2 competence
/// with a longbow or shortbow). [`WornAttackTerms::for_weapon`] folds the ones a weapon takes.
#[derive(Debug, Clone, Default)]
pub struct WornAttackTerms {
    every: Vec<FeatSkillContribution>,
    ranged: Vec<FeatSkillContribution>,
    named: Vec<(String, FeatSkillContribution)>,
}

impl WornAttackTerms {
    /// The term one weapon line takes: the every-attack lines, the named lines that name the weapon
    /// (`names`: its key and the weapon its proficiency names, so a longbow's line covers the
    /// composite longbow), and the every-ranged-attack lines when `ranged`; one bonus type counts
    /// once (the higher). Returns the value and each line as `<label> <+n>`.
    pub fn for_weapon(&self, names: &[&str], ranged: bool) -> (i16, String) {
        use super::feat_pillar_and_pool_aggregation::normalize_weapon_identity;
        let wanted: Vec<String> = names.iter().map(|name| normalize_weapon_identity(name)).collect();
        let named = self.named.iter().filter(|(weapon, _)| wanted.contains(&normalize_weapon_identity(weapon))).map(|(_, c)| c);
        let ranged_lines = self.ranged.iter().filter(|_| ranged);
        let of: Vec<&FeatSkillContribution> = self.every.iter().chain(ranged_lines).chain(named).collect();
        let words: Vec<String> = of.iter().map(|c| format!("{} {:+}", c.label, c.value)).collect();
        (i16::try_from(fold(&of)).unwrap_or(0), words.join(", "))
    }

    /// What a ranged line takes beyond a melee line with no named weapon: see
    /// [`worn_item_ranged_attack_term`].
    pub fn ranged_over_every(&self) -> (i16, String) {
        let words: Vec<String> = self.ranged.iter().map(|c| format!("{} {:+}", c.label, c.value)).collect();
        (self.for_weapon(&[], true).0 - self.for_weapon(&[], false).0, words.join(", "))
    }
}

/// [`WornAttackTerms`] for a character, over the live rule package. Empty when no worn item grants
/// a rule or states a weapon line of its own (`#weapon0`), or no package loads.
pub fn worn_item_attack_terms(input: &crate::rules_core::character_input::CharacterInput) -> WornAttackTerms {
    use crate::rules_core::character_input::ActiveState;
    use crate::rules_core::sheet_rule::{render_sheet, slug, CharacterFacts, HeldSeed};
    let Some(package) = crate::rules_core::corpus_loader::live_sheet_rules() else { return WornAttackTerms::default() };
    let mut worn = input.clone();
    worn.chosen.equipment_selections.retain(|selection| selection.active_state == ActiveState::EquippedActive);
    let records: Vec<&str> = worn
        .chosen
        .equipment_selections
        .iter()
        .filter_map(|selection| package.find("equipment", &slug(selection.item_id.strip_prefix("item:").unwrap_or(&selection.item_id))).map(String::as_str))
        .collect();
    let states_weapon_lines = |id: &str| package.rule(&format!("{id}#weapon0")).is_some();
    if !records.iter().any(|id| !package.granted_from(id).is_empty() || states_weapon_lines(id)) {
        return WornAttackTerms::default();
    }
    // A named weapon line gates on proficiency with that weapon; the character record carries none,
    // so the facts take the engine's own verdict for each weapon a worn record names.
    let mut facts = CharacterFacts::from_record(&worn);
    for id in &records {
        for rule in (0..).map_while(|n| package.rule(&format!("{id}#weapon{n}"))) {
            let Some(BonusTarget::WeaponAttack(WeaponRef::Named(weapon)) | BonusTarget::Damage(WeaponRef::Named(weapon))) = &rule.target else { continue };
            let proficient = super::feat_pillar_and_pool_aggregation::equipped_weapon_stat_block(weapon)
                .and_then(|entry| super::feat_pillar_and_pool_aggregation::character_is_proficient_with(input, entry));
            if proficient == Some(true) {
                facts.proficiencies.insert(weapon.clone());
            }
        }
    }
    let lines = render_sheet(package, &HeldSeed::from_record(&worn), &facts);
    let (every, ranged) = worn_item_attack_lines(package, &lines);
    let mut terms = WornAttackTerms { every, ranged, named: Vec::new() };
    for line in lines.iter().filter(|line| line.condition.is_none()) {
        let Some(rule) = package.rule(&line.id) else { continue };
        let SheetLineValue::Resolved(value) = line.value else { continue };
        let Some(BonusTarget::WeaponAttack(WeaponRef::Named(weapon))) = &rule.target else { continue };
        if records.contains(&line.id.split('#').next().unwrap_or(&line.id)) {
            let bonus_type = rule.bonus_type.as_ref().map(|t| t.name.clone());
            terms.named.push((weapon.clone(), FeatSkillContribution { skill: "attack".to_owned(), group: false, value, rule_id: line.id.clone(), label: line.label.clone(), bonus_type }));
        }
    }
    terms
}

/// The skill-bonus fold over the `lines` the filter keeps.
fn skill_bonuses_of<'a>(package: &SheetRulePackage, lines: impl Iterator<Item = &'a SheetLine>, choices: &[SelectedChoice], keep: impl Fn(&SheetLine) -> bool) -> FeatSkillBonuses {
    let mut out = FeatSkillBonuses::default();
    let targeted = lines.filter(|l| keep(l)).flat_map(|line| line_skills(package, line, choices).into_iter().map(move |target| (line, target)));
    for (line, (skill, group)) in targeted {
        let Some(rule) = package.rule(&line.id) else { continue };
        if let Some(condition) = &line.condition {
            out.situational.push(FeatSkillNotFolded {
                skill,
                rule_id: line.id.clone(),
                label: line.label.clone(),
                reason: condition.clone(),
            });
            continue;
        }
        match &line.value {
            SheetLineValue::Resolved(value) => out.contributions.push(FeatSkillContribution {
                skill,
                group,
                value: *value,
                rule_id: line.id.clone(),
                label: line.label.clone(),
                bonus_type: rule.bonus_type.as_ref().map(|t| t.name.clone()),
            }),
            other => out.unknown.push(FeatSkillNotFolded {
                skill,
                rule_id: line.id.clone(),
                label: line.label.clone(),
                reason: format!("the {} line's value did not resolve to a number ({other:?})", line.kind),
            }),
        }
    }
    let mut keys: Vec<(String, bool)> = out.contributions.iter().map(|c| (c.skill.clone(), c.group)).collect();
    keys.sort();
    keys.dedup();
    for (skill, group) in keys {
        let of: Vec<&FeatSkillContribution> =
            out.contributions.iter().filter(|c| c.skill == skill && c.group == group).collect();
        let total = fold(&of);
        if group {
            out.groups.insert(skill, total);
        } else {
            out.skills.insert(skill, total);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules_core::character_input::CharacterInput;
    use crate::rules_core::class_census::load_sweep_fixture;
    use crate::rules_core::sheet_rule_package;

    fn package() -> &'static SheetRulePackage {
        sheet_rule_package::package().as_ref().expect("the converted package loads")
    }

    /// The census fixture (Human Fighter 1) with `feat` held as its level-1 character feat.
    fn fixture_with_feat(feat_slug: &str) -> CharacterInput {
        let fixture = load_sweep_fixture().expect("census fixture");
        let mut input = crate::rules_core::class_seeds::input_for(&fixture, "fighter", 1);
        let feat_id = format!("feat:{feat_slug}");
        input.chosen.selected_feats.retain(|f| f != "feat:power_attack");
        input.chosen.selected_feats.push(feat_id.clone());
        let mut replaced = 0;
        for choice in input.chosen.selected_choices.iter_mut() {
            if choice.choice_set_id == "choice:level_1_character_feat" {
                *choice = SelectedChoice { choice_set_id: choice.choice_set_id.clone(), selection_id: feat_id.clone() };
                replaced += 1;
            }
        }
        assert_eq!(replaced, 1, "the fixture records its level-1 character feat pick once");
        input
    }

    fn fold_for(input: &CharacterInput) -> FeatSkillBonuses {
        let computed = crate::rules_core::pilot_compute::compute_pilot_base_chassis(input).with_sheet_rules(input, package(), &[]);
        feat_skill_bonuses(package(), &computed.sheet_lines, &[])
    }

    /// CRB p.117, Alertness: "You get a +2 bonus on Perception and Sense Motive skill checks. If
    /// you have 10 or more ranks in one of these skills, the bonus increases to +4 for that
    /// skill." Level 1 (at most 1 rank): +2 on each.
    #[test]
    fn alertness_adds_two_to_perception_and_sense_motive_at_level_one() {
        let bonuses = fold_for(&fixture_with_feat("alertness"));
        assert_eq!(bonuses.skills.get("perception"), Some(&2), "{bonuses:#?}");
        assert_eq!(bonuses.skills.get("sense_motive"), Some(&2), "{bonuses:#?}");
        assert_eq!(bonuses.skills.len(), 2, "Alertness touches exactly two skills: {bonuses:#?}");
    }

    /// Negative control: the fixture's own feats (Power Attack, Dodge, Weapon Focus) grant no
    /// skill bonus, so nothing folds.
    #[test]
    fn the_fixture_s_own_feats_fold_nothing() {
        let fixture = load_sweep_fixture().expect("census fixture");
        let input = crate::rules_core::class_seeds::input_for(&fixture, "fighter", 1);
        let bonuses = fold_for(&input);
        assert!(bonuses.contributions.is_empty() && bonuses.groups.is_empty(), "{bonuses:#?}");
    }

    fn wearing_bracers(mut input: CharacterInput, state: crate::rules_core::character_input::ActiveState) -> CharacterInput {
        input.chosen.equipment_selections.push(crate::rules_core::character_input::EquipmentSelection {
            item_id: "item:bracers_of_falcon_s_aim".to_owned(),
            equipped_or_active: state == crate::rules_core::character_input::ActiveState::EquippedActive,
            active_state: state,
            applied_modifiers: Vec::new(),
        });
        input
    }

    fn sheet_lines(input: &CharacterInput) -> Vec<SheetLine> {
        crate::rules_core::pilot_compute::compute_pilot_base_chassis(input).with_sheet_rules(input, package(), &[]).sheet_lines
    }

    /// APG Aspect of the Falcon, which worn Bracers of Falcon's Aim grant: +3 competence on
    /// Perception and +1 competence on ranged attack rolls. The same bracers carried, not worn, give
    /// nothing.
    #[test]
    fn worn_bracers_fold_perception_three_and_ranged_attack_one_and_carried_ones_nothing() {
        use crate::rules_core::character_input::ActiveState;
        let fixture = load_sweep_fixture().expect("census fixture");
        let fighter = crate::rules_core::class_seeds::input_for(&fixture, "fighter", 1);
        let worn = wearing_bracers(fighter.clone(), ActiveState::EquippedActive);
        let folded = fold_for(&worn).racial_and_class.expect("the racial and class fold");
        assert_eq!(folded.skills.get("perception"), Some(&3), "{folded:#?}");
        assert_eq!(worn_item_ranged_attack_bonus(package(), &sheet_lines(&worn)).0, 1);
        let carried = wearing_bracers(fighter, ActiveState::SelectedInactive);
        let folded = fold_for(&carried).racial_and_class.expect("the racial and class fold");
        assert_eq!(folded.skills.get("perception"), None, "{folded:#?}");
        assert_eq!(worn_item_ranged_attack_bonus(package(), &sheet_lines(&carried)).0, 0);
    }

    /// No double count: over every census class at levels 1 and 10, wearing the bracers moves the
    /// racial-and-class fold by Perception +3 alone, and the feat fold not at all.
    #[test]
    #[ignore = "slow"]
    fn worn_bracers_add_perception_three_once_for_every_census_class() {
        use crate::rules_core::character_input::ActiveState;
        let fixture = load_sweep_fixture().expect("census fixture");
        let mut checked = 0;
        for (id, entry) in crate::rules_core::class_census::census() {
            if entry.is_prestige {
                continue;
            }
            let class = id.trim_start_matches("class:");
            for level in [1, 10].into_iter().filter(|level| *level <= entry.max_level) {
                let bare = crate::rules_core::class_seeds::input_for(&fixture, class, level);
                let worn = wearing_bracers(bare.clone(), ActiveState::EquippedActive);
                let (before, after) = (fold_for(&bare), fold_for(&worn));
                assert_eq!(before.skills, after.skills, "{class} {level}: the feat fold");
                let (mut expected, got) = (before.racial_and_class.expect("fold").skills, after.racial_and_class.expect("fold").skills);
                *expected.entry("perception".to_owned()).or_default() += 3;
                assert_eq!(got, expected, "{class} {level}: only Perception +3");
                checked += 1;
            }
        }
        eprintln!("census class/level pairs checked: {checked}");
        assert!(checked > 100, "{checked}");
    }

    /// Typed bonuses of one type take the max; untyped and stacking types sum.
    #[test]
    fn the_fold_stacks_by_bonus_type() {
        let c = |value, bonus_type: Option<&str>| FeatSkillContribution {
            skill: "stealth".into(),
            group: false,
            value,
            rule_id: String::new(),
            label: String::new(),
            bonus_type: bonus_type.map(str::to_owned),
        };
        let (a, b, d, e, f) = (c(2, None), c(1, None), c(2, Some("Competence")), c(3, Some("Competence")), c(1, Some("Racial")));
        assert_eq!(fold(&[&a, &b, &d, &e, &f]), 2 + 1 + 3 + 1);
    }

    /// One fold over the lines of two sources: a feat's +2 Competence and a worn item's +3
    /// Competence on one skill count +3, and the words name the feat's line as the one left out;
    /// the same pair untyped counts +5; a +2 and a -1 of one type count +1. What the worn item adds
    /// beside the feat's line is the fold of both less the fold of the feat's line alone.
    #[test]
    fn one_fold_over_two_sources_takes_the_higher_of_one_type() {
        let c = |label: &str, value, bonus_type: Option<&str>| FeatSkillContribution {
            skill: "diplomacy".into(),
            group: false,
            value,
            rule_id: String::new(),
            label: label.into(),
            bonus_type: bonus_type.map(str::to_owned),
        };
        let (feat, worn) = (c("Feat", 2, Some("Competence")), c("Ring", 3, Some("Competence")));
        let (total, left_out) = fold_skill_lines(&[&feat, &worn]);
        assert_eq!(total, 3);
        assert_eq!(left_out, ["Feat +2 Competence does not count: Ring +3 is the higher Competence bonus, and Competence bonuses do not stack"]);
        assert_eq!(skill_lines_add(&[&feat], &[&worn]), (1, left_out.clone()), "the ring adds 1 over the feat's 2");
        let (feat, worn) = (c("Feat", 2, None), c("Ring", 3, None));
        assert_eq!(fold_skill_lines(&[&feat, &worn]), (5, Vec::new()));
        let (bonus, penalty) = (c("Feat", 2, Some("Competence")), c("Curse", -1, Some("Competence")));
        assert_eq!(fold_skill_lines(&[&bonus, &penalty]), (1, Vec::new()));
        let family = FeatSkillContribution { skill: "knowledge".into(), group: true, ..c("Lore", 2, Some("Competence")) };
        let exact = FeatSkillContribution { skill: "knowledge_local".into(), ..c("Local", 1, Some("Competence")) };
        let bonuses = FeatSkillBonuses { contributions: vec![family, exact], ..Default::default() };
        assert_eq!(fold_skill_lines(&bonuses.lines_on("knowledge_local")).0, 2, "a family line and an exact line of one type: the higher");
        assert_eq!(bonuses.lines_on("knowledge_arcana").len(), 1, "the family line only");
        assert!(bonuses.lines_on("linguistics").is_empty());
    }

    /// The lines a skill's total already counts before its worn items are the feats', the traits' and
    /// the racial traits' and class features', in one set: a trait's +1 Trait beside a held +2 Trait
    /// line of another source counts the higher, and a worn item's line folds against all three.
    #[test]
    fn the_held_lines_of_a_skill_hold_its_traits_beside_its_feats_and_racial_lines() {
        let c = |label: &str, value, bonus_type: &str| FeatSkillContribution {
            skill: "diplomacy".into(),
            group: false,
            value,
            rule_id: String::new(),
            label: label.into(),
            bonus_type: Some(bonus_type.into()),
        };
        let one = |line: FeatSkillContribution| Some(Box::new(FeatSkillBonuses { contributions: vec![line], ..Default::default() }));
        let bonuses = FeatSkillBonuses {
            contributions: vec![c("Feat", 1, "Insight")],
            traits: one(c("Ease of Faith", 1, "Trait")),
            racial_and_class: one(c("Gift", 2, "Trait")),
            ..Default::default()
        };
        let held = bonuses.held_lines_on("diplomacy");
        assert_eq!(held.iter().map(|line| line.label.as_str()).collect::<Vec<_>>(), ["Feat", "Ease of Faith", "Gift"]);
        let (total, left_out) = fold_skill_lines(&held);
        assert_eq!(total, 3, "Insight +1 and the higher Trait, +2");
        assert_eq!(left_out, ["Ease of Faith +1 Trait does not count: Gift +2 is the higher Trait bonus, and Trait bonuses do not stack"]);
        let worn = c("Charm", 3, "Trait");
        assert_eq!(skill_lines_add(&held, &[&worn]).0, 1, "a worn +3 Trait adds 1 over the held +2 Trait");
    }

    /// Population measure: every converted feat record carrying a skill bonus (a principal or
    /// `#bonusN` rule targeting `Skill` / `SkillGroup`), held alone as the census fixture's
    /// level-1 character feat. Each is counted as folding (at least one of its skill rules adds
    /// to a total), situational only, Unknown, or not rendered (no skill line printed: the rule's
    /// own gate is false on this fixture -- e.g. a bonus that needs ranks, a class or a trait).
    /// Denominator: the feats the package holds with such a rule. Printed with
    /// `--nocapture`; the counts are pinned so a converter or evaluator change shows here.
    #[test]
    #[ignore = "slow"]
    fn every_skill_bonus_feat_is_counted() {
        let package = package();
        let mut feats: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (id, rule) in &package.rules {
            let mut parts = id.split(':');
            let (Some(_book), Some("feat"), Some(slug)) = (parts.next(), parts.next(), parts.next()) else { continue };
            if skill_target(rule.target.as_ref()).is_some() {
                let slug = slug.split('#').next().unwrap_or(slug).to_owned();
                feats.entry(slug).or_default().push(id.clone());
            }
        }
        let rules: usize = feats.values().map(Vec::len).sum();
        let (mut folds, mut situational, mut unknown, mut not_rendered) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for slug in feats.keys() {
            let bonuses = fold_for(&fixture_with_feat(slug));
            if !bonuses.contributions.is_empty() {
                folds.push(slug.clone());
            } else if !bonuses.unknown.is_empty() {
                unknown.push(format!("{slug}: {:?}", bonuses.unknown.iter().map(|u| &u.reason).collect::<Vec<_>>()));
            } else if !bonuses.situational.is_empty() {
                situational.push(slug.clone());
            } else {
                not_rendered.push(slug.clone());
            }
        }
        eprintln!("feat slugs with a skill-bonus rule: {} ({rules} rules)", feats.len());
        eprintln!("  fold into a skill total: {} {folds:?}", folds.len());
        eprintln!("  situational only (printed, not added): {} {situational:?}", situational.len());
        eprintln!("  Unknown (words): {} {unknown:?}", unknown.len());
        eprintln!("  no skill line rendered on the fixture: {} {not_rendered:?}", not_rendered.len());
        assert!(folds.iter().any(|f| f == "alertness"));
        assert_eq!(
            (feats.len(), folds.len(), situational.len(), unknown.len(), not_rendered.len()),
            // 43 -> 52 slugs: the added books' feats and race-trait feats (`aquatic_elf_keen_senses`,
            // `android_vision`, ...) and the product-identity renames (seven neutral `codex_named_unit_feat_*` slugs
            // replace seven named ones). `android_vision` joins `sociable` with no line: its rule is a race
            // default's (`print: false`), printed by the race, not by the feat alone on the fixture.
            // 52 -> 55: the first book lane batch's `jackal_blood` (dark_markets) and `master_swimmer`
            // (aquatic_adventures) fold; `master_delver` (cities_of_golarion) is situational only. 55 -> 56:
            // the second batch's `jackal_heritage` (rival_guide) folds. 56 -> 59 (land of batches 2 to 4):
            // `fabulist` (champions_of_balance) and `virtuous_creed_humility` (champions_of_purity) fold;
            // `soulless_gaze` (champions_of_corruption) is situational only. 59 -> 69 (the big join's books): 3 fold,
            // 6 situational only, 1 more with no line on the fixture (`enlightened_noble`); the test's own print.
            (69, 54, 12, 0, 3),
            "pin the measured counts (feat slugs; fold; situational only; Unknown; no line on the fixture)"
        );
    }
}
