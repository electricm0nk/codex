//! A class's class skills, read from the CONVERTED rule package (`data/sheet_rules/`) --
//! SD-36 Epic F3b3. The same walk [`class_proficiency_sheet_rules`] makes for weapon
//! proficiency, collecting `Fact::ClassSkill` / `Fact::ClassSkillGroup` instead.
//!
//! # Mechanism (one rule, no per-class cases)
//!
//! For `(class slug, class level)`: seed [`HeldSeed`] with that one class at that level, run
//! [`held_set`] (the class principal's `Granter::Class` / `Granter::Rule` edges to a fixpoint,
//! the class's Path-A canonical member picks recorded as the proficiency reader records them),
//! and collect every class-skill fact a held rule grants. A gated grant counts only when its gate
//! is decidable from class-level facts ([`gate_is_class_decidable`]) and evaluates true.
//!
//! A class whose class skills ARE a choice (Expert, CRB p.450: any ten) answers with its Path-A
//! canonical picks from `class_seeds` (SD-36 F3c2, [`add_canonical_class_skill_picks`]): one rule
//! over the converted chooser (`offers: Skills` + `ClassSkillChosen(<own id>)`).
//!
//! # Only skills; default picks named (SD-36 F7c)
//!
//! A `ClassSkill` id that names no converted skill record (Samurai's `samurai_mount`) is not a
//! skill: it is dropped from `skills` and named in [`ClassSkillView::not_skills`]. A class skill
//! (or family) every one of whose granting rules the walk holds only because of a Path-A canonical
//! seed -- held with the seeds, not held by the same walk without them -- or that an Expert-style
//! chooser pick adds, is a [`ClassSkillView::default_picks`] entry: the sheet marks it
//! `(default pick)` (`class_seeds::DEFAULT_PICK_MARKER`), because the player never chose it.
//!
//! # Unknown, never "no class skills"
//!
//! Every PF1 class has class skills. A walk that reaches no class-skill grant at all, a class
//! with no converted record, or a package that does not load is [`ClassSkillAnswer::Unknown`]
//! with its reason -- never an empty list (which would print every skill without its +3).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock};

use super::class_proficiency_sheet_rules::gate_is_class_decidable;
use crate::rules_core::sheet_rule::{
    chooser_offered, held_set, resolve_gated_fact_grant, CharacterFacts, Choice, Effect, EvalContext, Fact, GatedFact, Granter, HeldSeed,
    OptionSet, SheetRulePackage,
};
use crate::rules_core::sheet_rule_package;

/// What the converted record says one class's class skills are at one level.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClassSkillView {
    /// Skill ids as the package spells them (`"climb"`, `"knowledge_nature"`).
    pub skills: BTreeSet<String>,
    /// Whole skill families (`"Craft"`, `"Knowledge"`).
    pub groups: BTreeSet<String>,
    /// The rules that granted them (display/provenance only).
    pub granted_by: BTreeSet<String>,
    /// SD-36 F7c (a): ids a held rule granted as `ClassSkill` that name no converted skill
    /// record (Samurai's `samurai_mount`). Not skills: never in `skills`, named here.
    pub not_skills: BTreeSet<String>,
    /// SD-36 F7c (c): the members of `skills` that hold only because the reader applied a
    /// Path-A canonical seed (`class_seeds::canonical_seeds_for`) -- a default pick, not the
    /// player's. A skill any other held rule also grants is not listed.
    pub default_picks: BTreeSet<String>,
    /// The same for `groups`.
    pub default_pick_groups: BTreeSet<String>,
}

impl ClassSkillView {
    /// Whether `skill` (a package skill id, `"climb"`) is a class skill in this view: named
    /// directly, or a member of a granted family (`"knowledge_nature"` under `"Knowledge"`).
    pub fn contains(&self, skill: &str) -> bool {
        self.skills.contains(skill)
            || self.groups.iter().any(|group| {
                let family = group.to_ascii_lowercase();
                skill == family || skill.strip_prefix(&family).is_some_and(|rest| rest.starts_with('_'))
            })
    }
}

/// The reader's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassSkillAnswer {
    Known(ClassSkillView),
    Unknown { reason: String },
}

/// The class's class skills at `class_level`, from the process-wide converted package.
/// Cached per `(class, level)`.
pub fn class_skill_view(class_slug: &str, class_level: u8) -> ClassSkillAnswer {
    cached_view(class_slug, class_level, &[])
}

/// SD-36 F3c4: the class's class skills for THIS character -- [`class_skill_view`] plus the
/// character's own Path-A picks linked to the converted options they name
/// ([`sheet_rule_package::linked_picks`]; a sorcerer's `bloodline:aquatic` holds the Aquatic
/// pick option, whose record grants Swim). One rule for every class and every pick; a pick
/// whose chooser this class does not hold is ignored here. With no linked pick it is exactly
/// [`class_skill_view`].
pub fn class_skill_view_for(
    input: &crate::rules_core::character_input::CharacterInput,
    class_slug: &str,
    class_level: u8,
) -> ClassSkillAnswer {
    let picks: Vec<(String, String)> =
        sheet_rule_package::linked_picks(input).into_iter().map(|l| (l.chooser, l.option)).collect();
    cached_view(class_slug, class_level, &picks)
}

fn cached_view(class_slug: &str, class_level: u8, picks: &[(String, String)]) -> ClassSkillAnswer {
    type Key = (String, u8, Vec<(String, String)>);
    static CACHE: OnceLock<Mutex<BTreeMap<Key, ClassSkillAnswer>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));
    let key = (class_slug.to_string(), class_level, picks.to_vec());
    if let Ok(guard) = cache.lock()
        && let Some(answer) = guard.get(&key)
    {
        return answer.clone();
    }
    let answer = match sheet_rule_package::package() {
        Ok(package) => class_skill_view_with(package, class_slug, class_level, picks),
        Err(reason) => ClassSkillAnswer::Unknown { reason: format!("the converted rule package did not load: {reason}") },
    };
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, answer.clone());
    }
    answer
}

/// The same answer over an explicit package.
pub fn class_skill_view_in(package: &SheetRulePackage, class_slug: &str, class_level: u8) -> ClassSkillAnswer {
    class_skill_view_with(package, class_slug, class_level, &[])
}

/// [`class_skill_view_in`] with the character's linked picks `(chooser, option)`: a pick counts
/// only when this class's own walk offers its chooser.
pub fn class_skill_view_with(
    package: &SheetRulePackage,
    class_slug: &str,
    class_level: u8,
    picks: &[(String, String)],
) -> ClassSkillAnswer {
    let Some(principal) = package.find("class", class_slug) else {
        return ClassSkillAnswer::Unknown { reason: format!("no converted class record for `{class_slug}`") };
    };
    let level = i64::from(class_level);
    let seed = HeldSeed { classes: vec![(class_slug.to_string(), level)], ..HeldSeed::default() };
    let mut facts = CharacterFacts { level, class_levels: vec![(class_slug.to_string(), level)], ..CharacterFacts::default() };
    for (choice, member) in canonical_member_picks(package, class_slug, class_level) {
        facts.choices.entry(choice).or_default().push((member.clone(), member));
    }
    let mut held = held_set(package, &seed, &facts);
    let own: Vec<&(String, String)> =
        picks.iter().filter(|(chooser, _)| chooser_offered(package, &held, &facts, chooser)).collect();
    // SD-36 F7c (c): the same walk with the player's own picks only (no canonical seed). A rule
    // held here is not a default pick; a rule held only in `held` is there because of a seed.
    let mut unseeded_facts = CharacterFacts { level, class_levels: vec![(class_slug.to_string(), level)], ..CharacterFacts::default() };
    for (chooser, option) in &own {
        unseeded_facts.choices.entry(chooser.clone()).or_default().push((option.clone(), option.clone()));
    }
    if !own.is_empty() {
        for (chooser, option) in own {
            let entry = facts.choices.entry(chooser.clone()).or_default();
            if !entry.iter().any(|(o, _)| o == option) {
                entry.push((option.clone(), option.clone()));
            }
        }
        held = held_set(package, &seed, &facts);
    }
    if !held.rules.contains_key(principal) {
        return ClassSkillAnswer::Unknown {
            reason: format!("the class principal rule {principal} is not held at level {class_level}"),
        };
    }
    let unseeded = held_set(package, &seed, &unseeded_facts);
    let seed_only = |id: &String| !unseeded.rules.contains_key(id) || unseeded.removed.contains(id);
    // Per skill / group: whether some grant of it is NOT seed-only.
    let mut fixed_skills: BTreeSet<String> = BTreeSet::new();
    let mut fixed_groups: BTreeSet<String> = BTreeSet::new();
    let mut view = ClassSkillView::default();
    for (id, entry) in &held.rules {
        if held.removed.contains(id) {
            continue;
        }
        let Some(rule) = package.rule(id) else { continue };
        let ctx = EvalContext { holder_class: entry.holder_class.clone(), ..EvalContext::default() };
        for effect in &rule.grants {
            let fact = match effect {
                Effect::FactGrant(fact) => Some(fact.clone()),
                Effect::GatedFactGrant { fact, when } if gate_is_class_decidable(when) => {
                    match resolve_gated_fact_grant(fact, when, package, &held, &facts, ctx.clone()) {
                        GatedFact::Granted(fact) => Some(fact),
                        GatedFact::Conditional { .. } | GatedFact::Excluded => None,
                    }
                }
                _ => None,
            };
            match fact {
                // SD-36 F7c (a): one rule -- a class skill is a converted skill record. An id
                // that names none is not a skill; it is named in `not_skills`, never listed.
                Some(Fact::ClassSkill(skill)) if package.find("skill", &skill).is_none() => {
                    view.not_skills.insert(skill);
                }
                Some(Fact::ClassSkill(skill)) => {
                    if !seed_only(id) {
                        fixed_skills.insert(skill.clone());
                    }
                    view.skills.insert(skill);
                    view.granted_by.insert(id.clone());
                }
                Some(Fact::ClassSkillGroup(group)) => {
                    if !seed_only(id) {
                        fixed_groups.insert(group.clone());
                    }
                    view.groups.insert(group);
                    view.granted_by.insert(id.clone());
                }
                _ => {}
            }
        }
    }
    if let Err(reason) = add_canonical_class_skill_picks(package, class_slug, class_level, &mut view) {
        return ClassSkillAnswer::Unknown { reason };
    }
    // A chooser pick (Expert) is a canonical seed by construction: it is a default pick unless
    // a rule the unseeded walk holds grants the same skill outright.
    view.default_picks = view.skills.iter().filter(|skill| !fixed_skills.contains(*skill)).cloned().collect();
    view.default_pick_groups = view.groups.iter().filter(|group| !fixed_groups.contains(*group)).cloned().collect();
    if view.skills.is_empty() && view.groups.is_empty() {
        return ClassSkillAnswer::Unknown {
            reason: format!(
                "the converted closure of `{class_slug}` at level {class_level} reaches no class-skill grant \
                 (every PF1 class has class skills, so an empty walk is an incomplete closure, not an empty list)"
            ),
        };
    }
    ClassSkillAnswer::Known(view)
}

/// SD-36 F3c2: a class whose class skills are a CHOICE (Expert, CRB p.450) answers with its
/// Path-A canonical picks, seeded through `class_seeds` like every other choice. One rule: a
/// canonical seed whose choice id is a converted rule that offers `OptionSet::Skills` under its
/// own id AND grants `ClassSkillChosen(<that id>)` (PCGen's `CHOOSE:SKILL` + `CSKILL:LIST`) makes
/// the picked skill a class skill. A pick the chooser does not admit, or that names no converted
/// skill, is `Err` (the class then answers Unknown by name) -- never dropped, never guessed.
/// A class with no such seed is untouched: its answer stays what its record's walk says.
fn add_canonical_class_skill_picks(
    package: &SheetRulePackage,
    class_slug: &str,
    class_level: u8,
    view: &mut ClassSkillView,
) -> Result<(), String> {
    let (choices, _) = crate::rules_core::class_seeds::canonical_seeds_for(class_slug, class_level);
    for c in choices {
        let Some(picker) = package.rule(&c.choice_set_id) else { continue };
        let Some(Choice { id, from: OptionSet::Skills(options), .. }) = &picker.offers else { continue };
        if id != &c.choice_set_id
            || !picker.grants.iter().any(|e| matches!(e, Effect::FactGrant(Fact::ClassSkillChosen(ch)) if ch == id))
        {
            continue;
        }
        let skill = c.selection_id.strip_prefix("skill:").unwrap_or(&c.selection_id);
        let admitted = options.iter().any(|o| o == "all" || o == "any" || o == skill);
        if !admitted || package.find("skill", skill).is_none() {
            return Err(format!(
                "`{class_slug}`'s canonical class-skill pick `{}` under {id} is not a converted skill the chooser \
                 admits (options {options:?})",
                c.selection_id
            ));
        }
        view.skills.insert(skill.to_string());
        view.granted_by.insert(id.clone());
    }
    Ok(())
}

/// The class's Path-A canonical member picks (the proficiency reader's rule, SD-36 F1c-5 D8):
/// `(choice id, selected member id)` where the choice is a converted rule offering
/// `OptionSet::Rules` under its own id and the member is granted by that choice.
fn canonical_member_picks(package: &SheetRulePackage, class_slug: &str, class_level: u8) -> Vec<(String, String)> {
    let (choices, _) = crate::rules_core::class_seeds::canonical_seeds_for(class_slug, class_level);
    choices
        .into_iter()
        .filter(|c| {
            package.rule(&c.choice_set_id).is_some_and(|picker| {
                matches!(&picker.offers, Some(Choice { id, from: OptionSet::Rules { .. }, .. }) if id == &c.choice_set_id)
            }) && package.rule(&c.selection_id).is_some_and(|member| {
                member.granted_by.iter().any(|g| matches!(&g.by, Granter::Choice(ch) if ch == &c.choice_set_id))
            })
        })
        .map(|c| (c.choice_set_id, c.selection_id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(slug: &str) -> ClassSkillView {
        match class_skill_view(slug, 1) {
            ClassSkillAnswer::Known(view) => view,
            ClassSkillAnswer::Unknown { reason } => panic!("{slug}: {reason}"),
        }
    }

    #[test]
    fn barbarian_reads_its_core_class_skill_record() {
        // cr_abilities_class.lst:2831 CSKILL:Acrobatics|Climb|TYPE=Craft|Handle Animal|Intimidate|
        // Knowledge (Nature)|Perception|Ride|Survival|Swim
        let view = known("barbarian");
        for skill in ["acrobatics", "climb", "handle_animal", "intimidate", "knowledge_nature", "perception", "ride", "survival", "swim"] {
            assert!(view.contains(skill), "{skill}: {view:?}");
        }
        assert!(view.contains("craft_alchemy"), "TYPE=Craft covers each Craft skill: {view:?}");
        assert!(!view.contains("diplomacy") && !view.contains("knowledge_arcana"), "{view:?}");
    }

    #[test]
    fn wizard_reads_none_of_the_three_selected_skills() {
        // cr_abilities_class.lst:2565: Appraise, Craft, Fly, Knowledge (all), Linguistics,
        // Profession, Spellcraft.
        let view = known("wizard");
        for skill in ["climb", "intimidate", "swim"] {
            assert!(!view.contains(skill), "{skill}: {view:?}");
        }
        assert!(view.contains("knowledge_arcana") && view.contains("spellcraft"), "{view:?}");
    }

    /// SD-36 F7c (a): a class-skill list holds only skills. Samurai's Mount record
    /// (`ultimate_combat:class_feature:samurai_mount`, uc_abilities_class.lst:188) grants
    /// `ClassSkill("samurai_mount")`, which names no converted skill record: it is dropped from
    /// the list and named in `not_skills`, never printed as a skill.
    #[test]
    fn samurai_class_skills_hold_only_skills() {
        let view = known("samurai");
        assert!(!view.skills.contains("samurai_mount"), "{view:?}");
        assert!(view.not_skills.contains("samurai_mount"), "the dropped id is named: {view:?}");
        let package = sheet_rule_package::package().as_ref().expect("package");
        for skill in &view.skills {
            assert!(package.find("skill", skill).is_some(), "{skill} is not a converted skill: {view:?}");
        }
    }

    /// SD-36 F7c (a): the scan. Every census class at levels 1 and 20: no Known class-skill list
    /// names an id that is not a converted skill record.
    #[test]
    fn no_census_class_skill_list_names_a_non_skill() {
        let package = sheet_rule_package::package().as_ref().expect("package");
        let (mut answers, mut dropped) = (0usize, BTreeMap::<String, BTreeSet<String>>::new());
        for entry in crate::rules_core::class_census::census().values() {
            let slug = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);
            for level in [1u8, 20] {
                let ClassSkillAnswer::Known(view) = class_skill_view(slug, level) else { continue };
                answers += 1;
                for skill in &view.skills {
                    assert!(package.find("skill", skill).is_some(), "{slug} {level}: {skill} is not a skill");
                }
                if !view.not_skills.is_empty() {
                    dropped.entry(slug.to_string()).or_default().extend(view.not_skills.iter().cloned());
                }
            }
        }
        println!("F7c(a) census class-skill answers {answers} (census x levels 1,20); classes with a dropped non-skill id: {}", dropped.len());
        for (class, ids) in &dropped {
            println!("  DROPPED {class}: {ids:?}");
        }
        assert!(dropped.contains_key("samurai"), "{dropped:?}");
    }

    /// SD-36 F7c (c): a class skill held only through a Path-A canonical seed is a default pick.
    /// Expert's ten (CRB p.450, "any ten": the player's choice) are all default picks; a class
    /// skill the class line grants outright (Barbarian's list) never is.
    #[test]
    fn expert_picks_are_default_picks_and_a_fixed_list_has_none() {
        let expert = known("expert");
        assert_eq!(expert.default_picks, expert.skills, "every Expert class skill is a canonical pick: {expert:?}");
        assert_eq!(expert.default_picks.len(), 10, "{expert:?}");
        let barbarian = known("barbarian");
        assert!(barbarian.default_picks.is_empty() && barbarian.default_pick_groups.is_empty(), "{barbarian:?}");
    }

    /// SD-36 F7c (c): Psion's class skills come from its canonical discipline (Egoist, F3c3), a
    /// seeded sub-class pick, so each is a default pick too -- the same rule, no class case.
    #[test]
    fn psion_discipline_class_skills_are_default_picks() {
        let psion = known("psion");
        assert!(psion.default_picks.contains("autohypnosis") && psion.default_picks.contains("heal"), "{psion:?}");
        assert!(psion.default_pick_groups.contains("Knowledge"), "{psion:?}");
    }

    /// A multiclass character's main class credits its own class skills: the two Advanced Class
    /// Guide classes at the levels a sample holds them answer Known with their record's list.
    #[test]
    fn swashbuckler_and_skald_at_their_sample_levels_read_their_class_skill_records() {
        let cases = [
            ("swashbuckler", 10u8, &["diplomacy", "escape_artist", "sense_motive"][..], &[][..]),
            ("skald", 8, &["appraise", "spellcraft", "use_magic_device"][..], &["Knowledge"][..]),
        ];
        // Both answers print before any assert, so one red class never hides the other's answer.
        let answers: Vec<_> = cases.iter().map(|(slug, level, ..)| class_skill_view(slug, *level)).collect();
        for ((slug, level, ..), answer) in cases.iter().zip(&answers) {
            println!("{slug} {level}: {answer:?}");
        }
        for ((slug, level, skills, groups), answer) in cases.iter().zip(answers) {
            let ClassSkillAnswer::Known(view) = answer else { panic!("{slug} {level}: {answer:?}") };
            for skill in *skills {
                assert!(view.contains(skill), "{slug} {level}: {skill}: {view:?}");
            }
            for group in *groups {
                assert!(view.groups.contains(*group), "{slug} {level}: {group}: {view:?}");
            }
        }
    }

    #[test]
    fn a_class_with_no_converted_record_is_unknown_never_empty() {
        assert!(matches!(class_skill_view("no_such_class", 1), ClassSkillAnswer::Unknown { .. }));
    }

    /// The Advanced Class Guide classes whose `CATEGORY:Class` ability sits in the book's
    /// globalvar file answer from that converted record at every level (no fallback row
    /// stands in for them), and their oracle rows for Climb / Intimidate / Swim hold
    /// (`acg_abilities_class.lst`, each class's `CSKILL:` row).
    #[test]
    fn every_globalvar_class_ability_class_answers_its_class_skills() {
        let rows = [
            ("arcanist", [false, false, false]),
            ("brawler", [true, true, true]),
            ("hunter", [true, true, true]),
            ("investigator", [true, true, false]),
            ("shaman", [false, false, false]),
            ("skald", [true, true, true]),
            ("slayer", [true, true, true]),
            ("swashbuckler", [true, true, true]),
            ("warpriest", [true, true, true]),
        ];
        for (slug, want) in rows {
            for level in 1..=20 {
                let ClassSkillAnswer::Known(view) = class_skill_view(slug, level) else {
                    panic!("{slug} {level}: the reader must answer from the converted class ability");
                };
                let got = ["climb", "intimidate", "swim"].map(|s| view.contains(s));
                assert_eq!(got, want, "{slug} {level}: climb, intimidate, swim");
            }
        }
    }
}
