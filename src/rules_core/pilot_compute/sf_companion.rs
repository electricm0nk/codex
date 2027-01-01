//! A Starfinder follower (a mechanic's drone): the held set its master hands out, and its sheet
//! totals.
//!
//! The oracle builds the drone from the master (pinned oracle `starfinder/paizo/core`): the
//! mechanic's AI selection `Drone` offers a follower of role `Drone` whose race is `Drone`
//! (`scr_abilities.lst:1369`: `FOLLOWERS:Drone|1 COMPANIONLIST:Drone|Drone`, converted as a
//! `Fact::CompanionSlots { role }` grant plus `offers: Races`), and the companion modifier for that
//! role (`scr_companionmods.lst:13`, converted as `<book>:companion_mod:drone`, held through the
//! race) hands the drone its special abilities, its chassis / skill unit / feat / mod picks and
//! its level variables, read from the master (`MASTERVAR("DroneCompanionLVL")`).
//!
//! So a follower is ONE more held set over the same package ([`follower_held`]): the follower's
//! race, the master's picks (keyed by the choosing rule's id like every other Starfinder pick),
//! and the master link (`CharacterFacts::master_vars`: every master variable a held companion rule
//! reads, each the master's own value).
//!
//! [`totals`] reads the follower's sheet totals off that held set with the master's own totals
//! (`decisions.md §5`: HP, EAC, KAC, saves, attack bonuses and skill totals are sheet totals):
//!
//! | Total | Terms |
//! |---|---|
//! | ability scores | the chassis's `Base ability scores` row, plus every held `Ability` row (the drone's ability increases) |
//! | Hit Points, Stamina, Resolve | every held `Hp` / `Stamina` / `Resolve` row (the drone class's `10 x Drone LVL`); Resolve adds Upgraded Power Core's ½ level (minimum 1) when held |
//! | base attack, base saves | the drone class's `BaseAttack` / `BaseSave` rows |
//! | saves | base save, the ability modifier (Fortitude none: a drone has no Constitution), every held `Save` row |
//! | EAC, KAC, initiative | [`super::sf_defense::compute_with`] over the follower (no armour) |
//! | skills | [`super::sf_skills::compute_with`]; ranks are the held skill units' `ranks in <skill>` rows |
//! | melee, ranged | [`super::sf_attack::compute_with`] over the follower's base attack |
//!
//! Named, never guessed: a follower role whose `offers` name several races and whose race the
//! save does not choose ([`REFUSED_COMPANION_RACE`]).

use std::collections::BTreeMap;

use super::sf_chassis::{ability_modifier, SfChassisBuild, SfChassisRefusal, SfTerm, SfTotal};
use super::sf_defense::{fold, held_rows, SfBuild, SfHeld};
use super::sf_skills::SfSkills;
use crate::rules_core::game_system::GameSystem;
use crate::rules_core::sheet_rule::{
    evaluate_expr, held_set, split_rule_id, Ability, Applies, BonusTarget, CharacterFacts, Choice, Effect, EvalContext, Expr, Fact, Granter,
    HeldSeed, OptionSet, ProseFamily, ProsePiece, RuleId, Save, SheetRule, SheetRulePackage, VarId,
};

pub const REFUSED_COMPANION_RACE: &str = "sf_drone_print.companion_race_unchosen";
pub const REFUSED_COMPANION_CHASSIS: &str = "sf_companion.chassis_scores";

/// The kind of a converted companion modifier (`companion_mod.rs` in the converter).
const COMPANION_MOD_KIND: &str = "companion_mod";

/// The chassis row that states a follower's base ability scores (`Str 12, Dex 14, Int 6, Wis 10, Cha 6`).
const BASE_SCORES: &str = "Base ability scores";

/// The prefix of a skill unit's ranks target (`Other("ranks in computers")`).
const RANKS_IN: &str = "ranks in ";

/// The drone special ability that gives a drone Resolve Points (SF CRB p.76; PCGen's record,
/// `scr_abilities.lst:1408`, states it in its description only).
const UPGRADED_POWER_CORE: &str = "upgraded_power_core";

const SRD_SAVES: &str = "SRD Saving Throws (https://www.aonsrd.com/Rules.aspx?ID=105)";

/// The master's picks as the engine's facts read them (`choice -> [(option, option)]`).
pub type Choices = BTreeMap<RuleId, Vec<(RuleId, String)>>;

/// Between a follower's race and a choosing rule in [`follower_choice_key`]; no rule id holds it.
const FOLLOWER_KEY: char = '>';

/// The key a follower's own pick of `chooser` is saved under on its master (`drone>core:feat:skill_focus`),
/// for a choice the master may answer too (a feat both hold): `follower_race` is the follower's race
/// slug (`CharacterFacts::race`). [`follower_seeds`] lays it over the master's pick of `chooser`.
pub fn follower_choice_key(follower_race: &str, chooser: &str) -> String {
    format!("{follower_race}{FOLLOWER_KEY}{chooser}")
}

/// Every follower the master's held rules hand out: `(the offering rule, its follower race)`.
fn followers(package: &SheetRulePackage, master: &SfHeld, choices: &Choices) -> Result<Vec<(RuleId, RuleId)>, SfChassisRefusal> {
    let mut out = Vec::new();
    for id in master.held.rules.keys().filter(|id| !master.held.removed.contains(*id)) {
        let Some(rule) = package.rule(id) else { continue };
        let Some(Choice { from: OptionSet::Races(races), .. }) = &rule.offers else { continue };
        if !rule.grants.iter().any(|e| matches!(e, Effect::FactGrant(Fact::CompanionSlots { .. }))) {
            continue;
        }
        let race = match races.as_slice() {
            [one] => one.clone(),
            _ => match choices.get(id).and_then(|c| c.first()) {
                Some((chosen, _)) if races.contains(chosen) => chosen.clone(),
                _ => {
                    return Err(SfChassisRefusal {
                        id: REFUSED_COMPANION_RACE,
                        message: format!("{id}: a follower of {} races and none chosen", races.len()),
                    });
                }
            },
        };
        out.push((id.clone(), race));
    }
    Ok(out)
}

/// The records `pool`'s member list names (`_pool_members.json` of the Starfinder package: its named
/// rules, and the principals of its member pool carrying one of its tags); empty for a pool with no list.
pub fn pool_member_ids(package: &SheetRulePackage, pool: &str) -> Vec<String> {
    let Some(list) = crate::rules_core::ability_budget::pool_members_in(GameSystem::Starfinder1e, pool) else { return Vec::new() };
    package
        .rules
        .values()
        .filter(|r| {
            !r.id.contains('#')
                && (list.rules.contains(&r.id) || (r.pool == list.member_pool && r.tags.iter().any(|t| list.any_tags.iter().any(|x| x.eq_ignore_ascii_case(t)))))
        })
        .map(|r| r.id.clone())
        .collect()
}

/// Each follower's held seed and facts: its race, the master's picks with its own laid over them
/// ([`follower_choice_key`]) and the master link; and,
/// held through the seed, each option saved for one of the follower's held pool lines whose pool
/// lists its members (the combat chassis's initial mods), iterated until the held set settles.
pub fn follower_seeds(package: &SheetRulePackage, master: &SfHeld, master_choices: &Choices) -> Result<Vec<(HeldSeed, CharacterFacts)>, SfChassisRefusal> {
    let followers = followers(package, master, master_choices)?;
    if followers.is_empty() {
        return Ok(Vec::new());
    }
    let master_vars = master_vars(package, master);
    let mut out = Vec::new();
    for (_, race) in followers {
        let slug = race.rsplit(':').next().unwrap_or(&race).to_string();
        // The master's picks, with the follower's own (`<race>><chooser>`) laid over them; another follower's left out.
        let own = format!("{slug}{FOLLOWER_KEY}");
        let mut choices: Choices = master_choices.iter().filter(|(key, _)| !key.contains(FOLLOWER_KEY)).map(|(k, v)| (k.clone(), v.clone())).collect();
        choices.extend(master_choices.iter().filter_map(|(key, picks)| Some((key.strip_prefix(&own)?.to_owned(), picks.clone()))));
        let facts = CharacterFacts {
            race: Some(slug),
            level: companion_level(package, &race, &master_vars),
            choices: choices.clone(),
            master_vars: master_vars.clone(),
            ..CharacterFacts::default()
        };
        let mut seed = HeldSeed { rule_ids: vec![race.clone()], ..HeldSeed::default() };
        for _ in 0..4 {
            let held = held_set(package, &seed, &facts);
            let mut ids = vec![race.clone()];
            for (chooser, picks) in choices.iter().filter(|(c, _)| held.rules.contains_key(*c) && !held.removed.contains(*c)) {
                let Some(BonusTarget::Pool(pool)) = package.rule(chooser).filter(|r| r.offers.is_none()).and_then(|r| r.target.as_ref()) else { continue };
                let members = pool_member_ids(package, pool);
                ids.extend(picks.iter().map(|(o, _)| o).filter(|o| members.contains(*o) && !ids.contains(*o)).cloned().collect::<Vec<_>>());
            }
            if ids == seed.rule_ids {
                break;
            }
            seed.rule_ids = ids;
        }
        out.push((seed, facts));
    }
    Ok(out)
}

/// The follower's own level (its `Level`, the drone mods' `PRELEVEL`): the master's value of the
/// variable its companion modifier's gate reads (`Drone Companion LVL`, the mechanic's drone level).
fn companion_level(package: &SheetRulePackage, race: &str, master_vars: &BTreeMap<VarId, i64>) -> i64 {
    package
        .rules_of_kind(COMPANION_MOD_KIND)
        .filter(|r| r.granted_by.iter().any(|g| matches!(&g.by, Granter::Rule(by) if by == race)))
        .filter_map(|r| match &r.applies {
            Applies::Compare { lhs: Expr::MasterVar(id), .. } => master_vars.get(id).copied(),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

/// The held set of every follower the master holds (module doc), over the master's own picks.
pub fn follower_held(package: &SheetRulePackage, master: &SfHeld) -> Result<Vec<SfHeld>, SfChassisRefusal> {
    Ok(follower_seeds(package, master, &master.facts.choices)?
        .into_iter()
        .map(|(seed, facts)| SfHeld { held: held_set(package, &seed, &facts), facts, class_skills: Default::default(), class_skill_groups: Default::default() })
        .collect())
}

/// Every master variable a companion modifier reads (`Expr::MasterVar`), with the master's value.
fn master_vars(package: &SheetRulePackage, master: &SfHeld) -> BTreeMap<VarId, i64> {
    let mut ids: Vec<VarId> = Vec::new();
    for rule in package.rules_of_kind(COMPANION_MOD_KIND) {
        for id in rule.var_ids() {
            if rule_reads_master_var(rule, &id) && !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    ids.into_iter()
        .filter(|id| package.vars.contains_key(id))
        .map(|id| {
            let value = evaluate_expr(&Expr::Var(id.clone()), &master.held, package, &master.facts, EvalContext::default()).trunc();
            (id, value)
        })
        .collect()
}

/// Whether `rule` reads `id` as a master variable (its gate, value or a line's terms).
fn rule_reads_master_var(rule: &SheetRule, id: &VarId) -> bool {
    let text = serde_json::to_string(rule).unwrap_or_default();
    text.contains(&format!("{{\"MasterVar\":\"{id}\"}}"))
}

/// One follower's sheet totals (module doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfCompanionTotals {
    /// The follower's level (`Drone LVL`, the master's drone level).
    pub level: i64,
    /// Str Dex Con Int Wis Cha; `None` for an ability the chassis states no score for (a drone's Constitution).
    pub ability_scores: [Option<i64>; 6],
    pub hit_points: SfTotal,
    pub stamina: SfTotal,
    pub resolve: SfTotal,
    pub base_attack_bonus: SfTotal,
    pub fortitude: SfTotal,
    pub reflex: SfTotal,
    pub will: SfTotal,
    pub eac: SfTotal,
    pub kac: SfTotal,
    pub initiative: SfTotal,
    pub armor_check_penalty: i64,
    pub melee: SfTotal,
    pub ranged: SfTotal,
    /// Package skill id -> ranks (the held skill units').
    pub skill_ranks: BTreeMap<String, i64>,
    pub skills: SfSkills,
}

fn ability_index(a: Ability) -> usize {
    match a {
        Ability::Str => 0,
        Ability::Dex => 1,
        Ability::Con => 2,
        Ability::Int => 3,
        Ability::Wis => 4,
        Ability::Cha => 5,
    }
}

/// The base scores the held chassis states (`Base ability scores: Str 12, Dex 14, ...`).
fn chassis_scores(package: &SheetRulePackage, follower: &SfHeld) -> Result<[Option<i64>; 6], SfChassisRefusal> {
    let stated: Vec<(&RuleId, String)> = follower
        .held
        .rules
        .keys()
        .filter(|id| !follower.held.removed.contains(*id))
        .filter_map(|id| package.rule(id).map(|r| (id, r)))
        .flat_map(|(id, rule)| {
            rule.prose.iter().filter(|seg| matches!(&seg.family, ProseFamily::StatBlock(l) if l == BASE_SCORES)).map(move |seg| {
                (id, seg.pieces.iter().filter_map(|p| if let ProsePiece::Text(s) = p { Some(s.as_str()) } else { None }).collect::<String>())
            })
        })
        .collect();
    let [(id, text)] = stated.as_slice() else {
        return Err(SfChassisRefusal {
            id: REFUSED_COMPANION_CHASSIS,
            message: format!("{} held rows state the follower's {BASE_SCORES}: {:?}", stated.len(), stated.iter().map(|(id, _)| id).collect::<Vec<_>>()),
        });
    };
    let mut out = [None; 6];
    for part in text.split(',') {
        let mut words = part.split_whitespace();
        let (Some(name), Some(score), None) = (words.next(), words.next(), words.next()) else {
            return Err(SfChassisRefusal { id: REFUSED_COMPANION_CHASSIS, message: format!("{id}: {part:?} is no `<ability> <score>`") });
        };
        let at = ["Str", "Dex", "Con", "Int", "Wis", "Cha"].iter().position(|a| a.eq_ignore_ascii_case(name));
        match (at, score.parse::<i64>()) {
            (Some(at), Ok(score)) => out[at] = Some(score),
            _ => return Err(SfChassisRefusal { id: REFUSED_COMPANION_CHASSIS, message: format!("{id}: {part:?} is no `<ability> <score>`") }),
        }
    }
    Ok(out)
}

fn sum(terms: Vec<SfTerm>) -> SfTotal {
    SfTotal { total: terms.iter().map(|t| t.value).sum(), terms }
}

/// The follower's held `Resolve` rows, plus Upgraded Power Core's pool when it holds that ability:
/// 1 per 2 levels (minimum 1), the record's own words (its PCGen record carries no bonus).
fn resolve_terms(sf: &SfHeld, level: i64, mut terms: Vec<SfTerm>) -> Vec<SfTerm> {
    if let Some(id) = sf.held.rules.keys().find(|id| !sf.held.removed.contains(*id) && split_rule_id(id).2 == UPGRADED_POWER_CORE) {
        terms.push(SfTerm { label: "Upgraded Power Core: 1 per 2 levels (minimum 1)".into(), value: (level / 2).max(1), source: id.to_string() });
    }
    terms
}

/// The sheet totals of one follower (module doc), off its held set from [`follower_held`].
pub fn totals(package: &SheetRulePackage, follower: &SfHeld) -> Result<SfCompanionTotals, SfChassisRefusal> {
    let mut not_folded = Vec::new();
    let rows = |sf: &SfHeld, target: BonusTarget, not_folded: &mut Vec<_>| fold(held_rows(package, sf, &|t| *t == target, not_folded));
    let mut scores = chassis_scores(package, follower)?;
    for a in [Ability::Str, Ability::Dex, Ability::Con, Ability::Int, Ability::Wis, Ability::Cha] {
        if let Some(score) = scores[ability_index(a)].as_mut() {
            *score += rows(follower, BonusTarget::Ability(a), &mut not_folded).iter().map(|t| t.value).sum::<i64>();
        }
    }
    // An ability with no score (a drone's Constitution) adds nothing: modifier 0.
    let ability_scores = scores.map(|s| s.unwrap_or(10));
    let mut skill_ranks = BTreeMap::new();
    for id in follower.held.rules.keys().filter(|id| !follower.held.removed.contains(*id)) {
        let Some(rule) = package.rule(id) else { continue };
        let Some(BonusTarget::Other(text)) = &rule.target else { continue };
        let Some(skill) = text.strip_prefix(RANKS_IN) else { continue };
        let line = crate::rules_core::sheet_rule::evaluate(rule, &follower.held, package, &follower.facts, super::sf_defense::ctx_for(&follower.held, id));
        if let crate::rules_core::sheet_rule::SheetLineValue::Resolved(n) = line.value {
            *skill_ranks.entry(skill.replace(' ', "_")).or_insert(0) += i64::from(n);
        }
    }
    let principal = |kind: &str| follower.held.rules.keys().find(|id| split_rule_id(id).1 == kind && !id.contains('#')).cloned().unwrap_or_default();
    let (race, class) = (principal("race"), principal("class"));
    let level = follower.facts.level;
    let build = SfBuild {
        chassis: SfChassisBuild { classes: vec![(class, u8::try_from(level.max(0)).unwrap_or(u8::MAX))], race, ability_scores, key_ability_choice: None },
        theme: None,
        armor: None,
        picks: Vec::new(),
        skill_ranks: skill_ranks.clone(),
        choices: follower.facts.choices.iter().map(|(c, options)| (c.clone(), options.iter().map(|(o, _)| o.clone()).collect())).collect(),
    };
    let facts = CharacterFacts { ability_scores, ability_mods: ability_scores.map(ability_modifier), skill_ranks: skill_ranks.clone(), ..follower.facts.clone() };
    let mut sf = SfHeld { held: follower.held.clone(), facts, class_skills: follower.class_skills.clone(), class_skill_groups: follower.class_skill_groups.clone() };
    sf.class_skills = super::sf_defense::class_skills_of(package, &sf.held, &sf.facts).0;
    let mods = sf.facts.ability_mods;
    let base_attack_bonus = sum(rows(&sf, BonusTarget::BaseAttack, &mut not_folded));
    let save = |save: Save, ability: Option<Ability>, not_folded: &mut Vec<_>| {
        let mut terms = rows(&sf, BonusTarget::BaseSave(save), not_folded);
        if let Some(a) = ability {
            terms.push(SfTerm { label: format!("{a:?} modifier"), value: mods[ability_index(a)], source: SRD_SAVES.into() });
        }
        terms.extend(rows(&sf, BonusTarget::Save(save), not_folded));
        sum(terms)
    };
    // A drone has no Constitution score, so its Fortitude adds no ability modifier.
    let fortitude = save(Save::Fortitude, scores[ability_index(Ability::Con)].map(|_| Ability::Con), &mut not_folded);
    let reflex = save(Save::Reflex, Some(Ability::Dex), &mut not_folded);
    let will = save(Save::Will, Some(Ability::Wis), &mut not_folded);
    let defense = super::sf_defense::compute_with(package, &build, &sf)?;
    let skills = super::sf_skills::compute_with(package, &build, &sf)?;
    let attacks = super::sf_attack::compute_with(package, &sf, &base_attack_bonus, &[]);
    Ok(SfCompanionTotals {
        level,
        ability_scores: scores,
        hit_points: sum(rows(&sf, BonusTarget::Hp, &mut not_folded)),
        stamina: sum(rows(&sf, BonusTarget::Stamina, &mut not_folded)),
        resolve: sum(resolve_terms(&sf, level, rows(&sf, BonusTarget::Resolve, &mut not_folded))),
        base_attack_bonus,
        fortitude,
        reflex,
        will,
        eac: defense.eac,
        kac: defense.kac,
        initiative: defense.initiative,
        armor_check_penalty: defense.armor_check_penalty,
        melee: attacks.melee,
        ranged: attacks.ranged,
        skill_ranks,
        skills,
    })
}

#[cfg(test)]
mod tests {
    use super::super::sf_defense::{held, seed_support::package};
    use super::*;

    /// A human mechanic 1 whose AI is a drone on the hover chassis (the desktop's Mechanic 1 build,
    /// `artifacts/epic_5/E5.4-mechanic-1-build.md` of the Starfinder package).
    fn mechanic_1() -> SfBuild {
        let s = |x: &str| x.to_string();
        SfBuild {
            chassis: SfChassisBuild { classes: vec![(s("core:class:mechanic"), 1)], race: s("core:race:human"), ability_scores: [11, 14, 12, 18, 10, 8], key_ability_choice: None },
            theme: Some(s("core:ability:mercenary")),
            armor: None,
            picks: vec![s("core:ability:2_racial_stat_bonus"), s("core:ability:mechanic_artificial_intelligence_drone")],
            skill_ranks: BTreeMap::new(),
            choices: BTreeMap::from([
                (s("core:ability:2_racial_stat_bonus"), vec![s("INT")]),
                (s("core:companion_mod:drone"), vec![s("core:pool_option:drone_chassis_selection_hover")]),
                (s("core:companion_mod:drone#bonus1"), vec![s("core:pool_option:drone_skill_unit_perception")]),
                (s("core:companion_mod:drone#bonus2"), vec![s("core:pool_option:drone_feat_iron_will")]),
            ]),
        }
    }

    /// The hover drone at 1st level, by the SRD drone rules (Drones, https://www.aonsrd.com/Classes.aspx?ItemName=Drone;
    /// hover chassis, https://www.aonsrd.com/DroneChassis.aspx?ItemName=Hover): Hit Points 10 (10 per level), base attack
    /// +1, Fortitude +0 (poor, no Constitution), Reflex +5 (good +2, Dex 16 +3), Will +1 (poor +0, Wis 8 -1, the picked Iron Will +2), base scores
    /// Str 6 Dex 16 Int 6 Wis 8 Cha 6 (no increase before 4th level), no Constitution; the Perception skill unit gives ranks
    /// equal to the drone's level (1), and the hover chassis' own Acrobatics unit the same.
    #[test]
    fn a_hover_drone_at_1st_level_totals_its_srd_values() {
        let package = package();
        let master = held(package, &mechanic_1()).expect("the mechanic holds");
        let followers = follower_held(package, &master).expect("the drone holds");
        let [drone] = followers.as_slice() else { panic!("one follower, got {}", followers.len()) };
        let t = totals(package, drone).expect("the drone totals");
        assert_eq!(t.level, 1);
        assert_eq!(t.ability_scores, [Some(6), Some(16), None, Some(6), Some(8), Some(6)]);
        assert_eq!(t.hit_points.total, 10, "{:?}", t.hit_points);
        assert_eq!(t.base_attack_bonus.total, 1, "{:?}", t.base_attack_bonus);
        assert_eq!((t.fortitude.total, t.reflex.total, t.will.total), (0, 5, 1), "{:?} {:?} {:?}", t.fortitude, t.reflex, t.will);
        assert_eq!(t.skill_ranks.get("perception"), Some(&1), "{:?}", t.skill_ranks);
        assert_eq!(t.melee.total, 1 - 2, "base attack +1, Str 6 -2: {:?}", t.melee);
        assert_eq!(t.ranged.total, 1 + 3, "base attack +1, Dex 16 +3: {:?}", t.ranged);
        assert_eq!(t.armor_check_penalty, 0);
        assert_eq!(t.resolve.total, 0, "no Resolve Points before Upgraded Power Core: {:?}", t.resolve);
    }

    /// SF CRB p.76, Upgraded Power Core (Drone Special Ability, drone level 10): "Your drone gains a
    /// pool of Resolve Points equal to 1 per 2 levels it has (minimum 1)". A mechanic 10's drone is
    /// level 10 and holds it: 5 Resolve Points.
    #[test]
    fn a_10th_level_drone_with_upgraded_power_core_has_half_its_level_in_resolve() {
        let package = package();
        let mut build = mechanic_1();
        build.chassis.classes = vec![("core:class:mechanic".to_string(), 10)];
        let master = held(package, &build).expect("the mechanic holds");
        let followers = follower_held(package, &master).expect("the drone holds");
        let [drone] = followers.as_slice() else { panic!("one follower, got {}", followers.len()) };
        assert!(drone.held.rules.keys().any(|id| split_rule_id(id).2 == UPGRADED_POWER_CORE), "the drone holds Upgraded Power Core");
        let t = totals(package, drone).expect("the drone totals");
        assert_eq!(t.level, 10);
        assert_eq!(t.resolve.total, 5, "{:?}", t.resolve);
    }

    /// A drone's own feat target is its own: the mechanic holds Skill Focus (Engineering), the drone
    /// Skill Focus (Computers) through its drone feat, saved under the follower's key of the feat's
    /// offer. Neither holds the other's skill.
    #[test]
    fn a_followers_own_pick_of_a_choice_its_master_also_answers_stays_its_own() {
        let package = package();
        let s = |x: &str| x.to_string();
        let mut build = mechanic_1();
        build.picks.push(s("core:feat:skill_focus"));
        build.choices.insert(s("core:feat:skill_focus"), vec![s("engineering")]);
        build.choices.insert(s("core:companion_mod:drone#bonus2"), vec![s("core:pool_option:drone_feat_skill_focus")]);
        build.choices.insert(s("core:pool_option:drone_feat_skill_focus"), vec![s("core:feat:skill_focus")]);
        build.choices.insert(follower_choice_key("drone", "core:feat:skill_focus"), vec![s("computers")]);
        let master = held(package, &build).expect("the mechanic holds");
        let followers = follower_held(package, &master).expect("the drone holds");
        let [drone] = followers.as_slice() else { panic!("one follower, got {}", followers.len()) };
        assert!(drone.held.holds("core:feat:skill_focus"), "the drone holds its Skill Focus");
        let picked = |held: &SfHeld| held.facts.choices.get("core:feat:skill_focus").map(|c| c.iter().map(|(o, _)| o.clone()).collect::<Vec<_>>());
        assert_eq!(picked(drone), Some(vec![s("computers")]));
        assert_eq!(picked(&master), Some(vec![s("engineering")]));
    }

    /// A master with no follower-granting pick has no follower.
    #[test]
    fn a_mechanic_without_a_drone_has_no_follower() {
        let mut build = mechanic_1();
        build.picks.retain(|p| !p.ends_with("_drone"));
        let master = held(package(), &build).expect("holds");
        assert!(follower_held(package(), &master).expect("no refusal").is_empty());
    }
}
