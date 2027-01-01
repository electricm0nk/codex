//! SD-36 Epic F3b (`docs/stc/stc-36-consolidation/epic-f-class-completion.md` §5):
//! the multiclass gate and fold for EVERY class with a chassis -- one mechanical rule,
//! no class named.
//!
//! # Gate ([`multiclass_member`], [`is_supported_multiclass_mix`](super::is_supported_multiclass_mix))
//!
//! A class level joins a mix when
//! - it is a non-prestige class whose ISOLATED single-class input (the same input with
//!   only this class level) passes [`has_supported_class_chassis`](super::has_supported_class_chassis),
//!   or a prestige class whose converted record has a chassis row at that level; AND
//! - each of its three save progressions has a source the fold can sum: the CRB class
//!   table (`good_saves_for`, the pre-F3b reading for the 11 tabled classes); a Pathfinder
//!   Unchained class's own chassis rows; or else the converted chassis record's
//!   [`ClassChassis::save_shape`] is `Good` or `Poor`; for a prestige save that is
//!   `Unrecognized`, the oracle's own good/poor declaration
//!   (`data/class_saves/declared-prestige-save-shapes.json`) when the class's formulas
//!   agree with it. Otherwise `Degraded`, `Unrecognized` or no record at all is a NAMED claim-blocking diagnostic
//!   ([`SAVE_SHAPE_DEGRADED`], [`SAVE_SHAPE_UNRECOGNIZED`], [`SAVE_SHAPE_UNKNOWN`]) --
//!   never folded in as a poor save.
//!
//! A mix also needs at least one non-prestige class (a prestige class cannot be a first
//! class; F2b's `prestige_class.requires_base_class_levels`).
//!
//! # Fold
//!
//! - BAB: sum of each class's own BAB (the isolated single-class chassis; a prestige
//!   class's converted row).
//! - Saves: each class's EXACT (untruncated) save value summed, floored once
//!   (`compute_multiclass_base_chassis`, unchanged rule, now in exact rationals).
//! - HP ([`explain_multiclass_fold`]): per class `hit_die_source::class_hit_points` (SD-36
//!   F6b: the bespoke class module's die first, then the converted record's), the maximized
//!   die only for the first-listed class's first level (character level 1), + Con each
//!   level; any class with no hit die => [`HIT_POINTS_UNKNOWN`], no total printed.
//! - Skill points: per class `ClassChassis::skill_points`; a class whose record states no
//!   skill ranks per level => [`SKILL_POINTS_UNKNOWN`], no total printed. Since SD-36 F3b2
//!   every chassis-bearing class record states its ranks (converted from `STARTSKILLPTS`).
//! - Class-feature lines: each class's isolated single-class run, explanation ids
//!   re-scoped `multiclass.<class>.<original id>` (skipped when the mix already printed
//!   the same id itself; character-level totals -- a level-1 hit-point line, the chassis BAB/save rows
//!   -- are not copied, the fold computes those once). The isolated run's claim-blocking
//!   CLASS-LINE diagnostics (`class_feature.*`, `class_spell.*`, `class_chassis.<class>.*`)
//!   carry over re-scoped the same way, so a class feature that cannot compute alone does
//!   not compute in a mix either. Character-level pillar diagnostics (combat, defense,
//!   skills, the chassis gate, a prestige class's "alone" rule and entry gate) are not
//!   carried: the mix computes and answers those itself.
//! - Prestige entry requirements print met/unmet ([`PRESTIGE_ENTRY_GATE_MET`] /
//!   [`PRESTIGE_ENTRY_GATE_UNMET`]), never claim-blocking.
//! - Class skills and weapon proficiencies were already unions over `class_levels`
//!   (`selected_skill_*_is_class_skill`, `skill_allocation::class_skill_set`, the
//!   proficiency union); nothing to change here.

use std::collections::BTreeMap;
use std::sync::OnceLock;

#[allow(unused_imports)]
pub(crate) use super::*;
use super::class_chassis_sheet_rules::{
    self, ChassisUnknown, ClassChassis, SaveProgression, SKILL_POINTS_UNKNOWN,
};
use crate::rules_core::sheet_rule::Rat;

/// A class level this gate cannot place in a mix (no chassis at that level).
pub(crate) const MULTICLASS_CLASS_UNSUPPORTED: &str = "multiclass.class_unsupported";
/// A save whose converted record shows the words-not-`Expr` symptom.
pub(crate) const SAVE_SHAPE_DEGRADED: &str = "multiclass.save_shape.degraded";
/// A save whose `Expr` is neither PF1 good nor poor progression.
pub(crate) const SAVE_SHAPE_UNRECOGNIZED: &str = "multiclass.save_shape.unrecognized";
/// A class with no class table and no converted chassis record to read saves from.
pub(crate) const SAVE_SHAPE_UNKNOWN: &str = "multiclass.save_shape.unknown";
/// A prestige class in a mix whose entry requirements the character meets.
pub(crate) const PRESTIGE_ENTRY_GATE_MET: &str = "multiclass.prestige_entry_gate.met";
/// A prestige class in a mix whose entry requirements the character does not meet.
pub(crate) const PRESTIGE_ENTRY_GATE_UNMET: &str = "multiclass.prestige_entry_gate.unmet";
/// The character's hit-point total across every class.
pub(crate) const MULTICLASS_HIT_POINTS: &str = "multiclass.hit_points";
/// The character's class skill-point total across every class.
pub(crate) const MULTICLASS_SKILL_POINTS: &str = "multiclass.skill_points";
/// A single-class character's class skill-point total.
pub(crate) const CLASS_CHASSIS_SKILL_POINTS: &str = "class_chassis.skill_points";

const SAVE_NAMES: [&str; 3] = ["Fortitude", "Reflex", "Will"];

/// The input with `class_level` as its only class -- the isolated single-class run the
/// gate and the fold both read.
pub(crate) fn isolated_input(input: &CharacterInput, class_level: &CharacterClassLevel) -> CharacterInput {
    let mut isolated = input.clone();
    isolated.chosen.class_levels = vec![class_level.clone()];
    isolated
}

/// Every chassis-bearing converted class record in every book, keyed by slug, one answer per
/// slug by [`resolve_printings`] (SD-36 F3 polish P3: never "the alphabetically-first book wins").
fn all_book_records() -> &'static BTreeMap<String, ClassChassis> {
    static TABLE: OnceLock<BTreeMap<String, ClassChassis>> = OnceLock::new();
    TABLE.get_or_init(|| {
        printings_by_slug()
            .into_iter()
            .filter_map(|(slug, printings)| resolve_printings(printings).map(|chassis| (slug, chassis)))
            .collect()
    })
}

/// Every conventional chassis-bearing class record in every book, grouped by slug (each group in
/// book-directory order).
pub(crate) fn printings_by_slug() -> BTreeMap<String, Vec<ClassChassis>> {
    let mut out: BTreeMap<String, Vec<ClassChassis>> = BTreeMap::new();
    for book in &class_books() {
        for ((_, slug), chassis) in class_chassis_sheet_rules::records(&[book.as_str()]) {
            if chassis.is_conventional() {
                out.entry(slug).or_default().push(chassis);
            }
        }
    }
    out
}

/// Every book of the Pathfinder package with a `class/` folder, in directory-name order.
pub(crate) fn class_books() -> Vec<String> {
    let root = crate::support::paths::repo_root().join("data/sheet_rules");
    let mut books: Vec<String> = std::fs::read_dir(&root)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().join("class").is_dir())
                .filter_map(|e| e.file_name().to_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    books.sort();
    books
}

/// One slug's chassis from its printings, by the supersession ruling (`decisions.md` §12: the
/// newest printing of ONE object wins). Publication order and the one-object proof live only in the
/// converter's resolver (`codex-ingest` `sheet_rule::reprint`), which since SD-36 F6c exports its
/// reading on each printing (`ClassChassis::printing`, `reprint::stamp_class_printings`):
///
/// 1. the resolver proved the printings one object -> its newest printing answers (Hellknight:
///    identical class rows, Adventurer's Guide 2017-06 over Inner Sea World Guide 2011-03).
///    A class printed again under its name, key and type is one class whatever its numbers
///    (`reprint::newest_class_printing`: Cyphermage, Red Mantis Assassin, Steel Falcon);
/// 2. not proved, but every printing states the SAME chassis ([`ClassChassis::same_chassis`]): no
///    printing can change a number, and the newest by its book's `SOURCEDATE:` is cited (the
///    first in the list when dates are missing or tie);
/// 3. otherwise nothing answers (the fold then names the class's saves and hit points Unknown),
///    never a book chosen by its directory name.
pub(crate) fn resolve_printings(printings: Vec<ClassChassis>) -> Option<ClassChassis> {
    let verdict = printings.iter().find_map(|p| p.printing.as_ref()?.newest.clone());
    if let Some(newest) = verdict
        && let Some(winner) = printings.iter().find(|p| format!("{}:class:{}", p.book, p.slug) == newest)
    {
        return Some(winner.clone());
    }
    let first = printings.first()?;
    if !printings.iter().all(|other| first.same_chassis(other)) {
        return None;
    }
    let date = |p: &ClassChassis| p.printing.as_ref().and_then(|x| x.source_date.clone());
    let latest = printings.iter().filter_map(date).max();
    let mut newest = printings.iter().filter(|p| latest.is_some() && date(p) == latest);
    match (newest.next(), newest.next()) {
        (Some(only), None) => Some(only.clone()),
        _ => Some(first.clone()),
    }
}

/// The converted chassis record for `class_id` (`"class:<slug>"`): the generic
/// class-family population first (its book precedence), then any other book.
pub(crate) fn chassis_record(class_id: &str) -> Option<&'static ClassChassis> {
    // An old save's class renamed since (its name is product identity) reads under its new slug.
    let class_id = &crate::rules_core::sheet_rule_package::current_class_id(class_id);
    generic_class_chassis::record(class_id)
        .or_else(|| all_book_records().get(class_id.strip_prefix("class:")?))
        .or_else(|| generic_class_chassis::monster_record(class_id))
}

fn blocking(id: &str, message: String) -> ComputationDiagnostic {
    ComputationDiagnostic { id: id.to_owned(), message, claim_blocking: true }
}

/// PF1's base-class fractional save value at `level` (`level/2 + 2` good, `level/3`
/// poor), exact.
fn table_save_value(level: u8, good: bool) -> Rat {
    let level = i64::from(level);
    if good { Rat { num: level + 4, den: 2 } } else { Rat { num: level, den: 3 } }
}

/// PF1's prestige-class fractional save value at `level` (`(level+1)/2` good, `(level+1)/3`
/// poor), exact -- the forms `class_chassis_sheet_rules`'s classifier reads as prestige good/poor.
fn prestige_save_value(level: u8, good: bool) -> Rat {
    Rat::int(i64::from(level) + 1) / Rat::int(if good { 2 } else { 3 })
}

/// A Pathfinder Unchained class's three exact saves at `level`, read off its own chassis rows
/// (no CRB table answers it: `table_class_id` would read the core class's rows, and Unchained
/// Monk's Will is poor where the core Monk's is good). A save is good when every row
/// `1..=max_level` is `level/2 + 2`, poor when every row is `level/3`; any other shape answers
/// nothing, so the class falls through to the named refusal. `None` for any other class.
fn unchained_save_values(class_id: &str, level: u8) -> Option<[Rat; 3]> {
    let pu = pu_class_chassis::PuClassId::from_class_id_str(class_id)?;
    let rows: Vec<_> = (1..=pu.max_supported_level())
        .map(|l| pu_class_chassis::class_chassis_resolve(pu, l, RuleSetId::Pu))
        .collect::<Option<_>>()?;
    let mut saves = [Rat::ZERO; 3];
    for (index, save) in saves.iter_mut().enumerate() {
        let at = |row: &pu_class_chassis::ClassTableRow| [row.fort_save, row.ref_save, row.will_save][index];
        let every = |form: fn(i16) -> i16| rows.iter().all(|row| at(row) == form(i16::from(row.level)));
        *save = if every(|l| l / 2 + 2) {
            table_save_value(level, true)
        } else if every(|l| l / 3) {
            table_save_value(level, false)
        } else {
            return None;
        };
    }
    Some(saves)
}

/// The good/poor word the pinned oracle declares for a prestige class's save whose converted
/// formula is no PF1 form, from the committed table `scripts/declared_prestige_save_shapes.py`
/// writes (it holds words, never oracle text).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DeclaredSave {
    Good,
    Poor,
    /// The oracle's declaration and its own formula disagree: only the printed table settles it.
    Conflict,
}

#[derive(serde::Deserialize)]
struct DeclaredEntry {
    class_id: String,
    fortitude: DeclaredSave,
    reflex: DeclaredSave,
    will: DeclaredSave,
}

/// The oracle's good/poor save declarations, written by `scripts/declared_prestige_save_shapes.py`.
const DECLARED_PRESTIGE_SAVE_SHAPES: &str = include_str!("../../../data/class_saves/declared-prestige-save-shapes.json");

fn declared_prestige_saves() -> &'static BTreeMap<String, [DeclaredSave; 3]> {
    static TABLE: OnceLock<BTreeMap<String, [DeclaredSave; 3]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct File {
            entries: Vec<DeclaredEntry>,
        }
        let file: File = serde_json::from_str(DECLARED_PRESTIGE_SAVE_SHAPES).expect("the declared prestige save table must parse");
        file.entries.into_iter().map(|e| (e.class_id, [e.fortitude, e.reflex, e.will])).collect()
    })
}

/// Save `index`'s declared shape for `class_id`, or `None` when the table has no entry.
pub(crate) fn declared_prestige_save_shape(class_id: &str, index: usize) -> Option<DeclaredSave> {
    declared_prestige_saves().get(class_id)?.get(index).copied()
}

/// One class level's place in a mix: whether it is a prestige class, and its three
/// exact save values -- or the named reason it cannot join.
pub(crate) struct MulticlassMember {
    pub(crate) prestige: bool,
    pub(crate) saves: [Rat; 3],
}

pub(crate) fn multiclass_member(
    input: &CharacterInput,
    class_level: &CharacterClassLevel,
) -> Result<MulticlassMember, ComputationDiagnostic> {
    // Base-save ruling Q-5b ("PCGen's way"): each class's base save
    // is rounded down on its own, then the classes add.
    multiclass_member_with(input, class_level, declared_prestige_save_shape).map(|mut member| {
        member.saves = member.saves.map(Rat::floor);
        member
    })
}

/// [`multiclass_member`] with the declared-shape lookup passed in, so a test can drive the
/// conflict refusal the committed table no longer reaches.
fn multiclass_member_with(
    input: &CharacterInput,
    class_level: &CharacterClassLevel,
    declared_save: impl Fn(&str, usize) -> Option<DeclaredSave>,
) -> Result<MulticlassMember, ComputationDiagnostic> {
    let class_id = class_level.class_id.as_str();
    let level = class_level.level;
    let prestige = generic_class_chassis::is_prestige(class_id);
    if monster_class_not_granted(input, class_id, level) {
        return Err(blocking(MONSTER_CLASS_NOT_GRANTED_DIAGNOSTIC_ID, monster_class_not_granted_message(input, class_id, level)));
    }
    let has_chassis = if prestige {
        generic_class_chassis::resolve(class_id, level).is_some()
    } else {
        has_supported_class_chassis(&isolated_input(input, class_level))
    };
    if !has_chassis {
        return Err(blocking(
            MULTICLASS_CLASS_UNSUPPORTED,
            format!(
                "{class_id} {level}: no class chassis at this level (the class alone does not \
                 pass the chassis gate{}), so the mix cannot fold it",
                if prestige { "; its converted record has no row at this level" } else { "" }
            ),
        ));
    }
    if let Some((fort, reflex, will)) = table_class_id(class_id).and_then(good_saves_for) {
        return Ok(MulticlassMember {
            prestige,
            saves: [
                table_save_value(level, fort),
                table_save_value(level, reflex),
                table_save_value(level, will),
            ],
        });
    }
    if let Some(saves) = unchained_save_values(class_id, level) {
        return Ok(MulticlassMember { prestige, saves });
    }
    let Some(record) = chassis_record(class_id) else {
        return Err(blocking(
            SAVE_SHAPE_UNKNOWN,
            format!(
                "{class_id} {level}: no class table and no converted chassis record states this \
                 class's save progressions, so its saves cannot be folded into a mix (never \
                 assumed poor)"
            ),
        ));
    };
    let mut saves = [Rat::ZERO; 3];
    for (index, save) in saves.iter_mut().enumerate() {
        let name = SAVE_NAMES[index];
        match record.save_shape(index) {
            Some(SaveProgression::Good | SaveProgression::Poor) => {
                *save = record.save_value_exact(index, level).ok_or_else(|| {
                    blocking(
                        MULTICLASS_CLASS_UNSUPPORTED,
                        format!("{class_id} {level}: {name} has no value at this level"),
                    )
                })?;
            }
            Some(SaveProgression::Degraded) => {
                return Err(blocking(
                    SAVE_SHAPE_DEGRADED,
                    format!(
                        "{class_id} {level}: the converted {name} save degraded to words \
                         ({}:class:{}), so it cannot be folded into a mix (never assumed poor)",
                        record.book, record.slug
                    ),
                ));
            }
            Some(SaveProgression::Unrecognized) | None => {
                // A prestige class's formula that is no PF1 form: the oracle's own good/poor
                // declaration answers, when the class's formulas agree with it.
                let declared = if prestige { declared_save(class_id, index) } else { None };
                *save = match declared {
                    Some(DeclaredSave::Good) => prestige_save_value(level, true),
                    Some(DeclaredSave::Poor) => prestige_save_value(level, false),
                    Some(DeclaredSave::Conflict) | None => {
                        return Err(blocking(
                            SAVE_SHAPE_UNRECOGNIZED,
                            format!(
                                "{class_id} {level}: the converted {name} save progression \
                                 ({}:class:{}) is neither PF1's good nor poor class-level save{}, so \
                                 it cannot be folded into a mix (never assumed poor)",
                                record.book,
                                record.slug,
                                if declared.is_some() {
                                    ", and the oracle's good/poor declaration for it disagrees with \
                                     its own formula"
                                } else {
                                    ""
                                }
                            ),
                        ));
                    }
                };
            }
        }
    }
    Ok(MulticlassMember { prestige, saves })
}

/// SD-36 F6c (a): the named reason the engine would refuse a level-up, read BEFORE it is taken.
/// `id` is the fold's own claim-blocking diagnostic id, `summary` its plain reading (one per
/// diagnostic id, never per class), `message` the fold's full words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelUpMixBlocker {
    pub id: String,
    pub summary: String,
    pub message: String,
}

/// The plain reading of a mix-gate diagnostic id, printed on a Level Up option.
pub fn mix_blocker_summary(id: &str) -> String {
    match id {
        SAVE_SHAPE_UNRECOGNIZED => "save progression in the source data matches no PF1 form".to_owned(),
        SAVE_SHAPE_DEGRADED => "save progression in the source data is words, not a number".to_owned(),
        SAVE_SHAPE_UNKNOWN => "no source states this class's save progressions".to_owned(),
        MULTICLASS_CLASS_UNSUPPORTED => "no class chassis at this class level".to_owned(),
        PRESTIGE_REQUIRES_BASE_CLASS_LEVELS_DIAGNOSTIC_ID => PRESTIGE_REQUIRES_BASE_CLASS_LEVELS_MESSAGE.to_owned(),
        MONSTER_CLASS_NOT_GRANTED_DIAGNOSTIC_ID => "a monster class only the race it names may hold: its racial hit dice, or its own class".to_owned(),
        other => other.to_owned(),
    }
}

/// Whether `class_id`, at its level in `leveled` (the character AFTER the level-up is applied,
/// with its seeds), can join the mix -- the same per-class gate ([`multiclass_member`]) the
/// sheet's multiclass chassis runs, so an option this names is exactly one the engine refuses.
/// `None` for a single-class build (no mix to join) or a class that joins.
pub fn level_up_mix_blocker(leveled: &CharacterInput, class_id: &str) -> Option<LevelUpMixBlocker> {
    if leveled.chosen.class_levels.len() < 2 {
        return None;
    }
    let class_level = leveled.chosen.class_levels.iter().find(|held| held.class_id == class_id)?;
    multiclass_member(leveled, class_level).err().map(|diagnostic| LevelUpMixBlocker {
        summary: mix_blocker_summary(&diagnostic.id),
        id: diagnostic.id,
        message: diagnostic.message,
    })
}

/// Why `input` (a length-2+ mix) is not a supported mix, as named claim-blocking
/// diagnostics: each class that cannot join, or F2b's game rule when every class is a
/// prestige class. Empty for a supported mix.
pub(crate) fn multiclass_mix_rejections(input: &CharacterInput) -> Vec<ComputationDiagnostic> {
    let mut out = Vec::new();
    let mut any_base = false;
    for class_level in &input.chosen.class_levels {
        match multiclass_member(input, class_level) {
            Ok(member) => any_base |= !member.prestige,
            Err(diagnostic) => {
                any_base |= !generic_class_chassis::is_prestige(&class_level.class_id);
                out.push(diagnostic);
            }
        }
    }
    if !any_base {
        out.push(blocking(
            PRESTIGE_REQUIRES_BASE_CLASS_LEVELS_DIAGNOSTIC_ID,
            PRESTIGE_REQUIRES_BASE_CLASS_LEVELS_MESSAGE.to_owned(),
        ));
    }
    out
}

/// A mix member's base attack bonus: the isolated single-class chassis, or a prestige
/// class's converted row.
pub(crate) fn member_base_attack_bonus(
    input: &CharacterInput,
    class_level: &CharacterClassLevel,
    ability_modifiers: &AbilityModifiers,
) -> Option<i16> {
    if generic_class_chassis::is_prestige(&class_level.class_id) {
        return generic_class_chassis::resolve(&class_level.class_id, class_level.level)
            .map(|row| row.base_attack_bonus);
    }
    let isolated = isolated_input(input, class_level);
    let (bab, _) = compute_class_chassis(&isolated, ability_modifiers, &mut Vec::new(), &mut Vec::new())?;
    Some(bab)
}

/// SD-36 F3 polish P1: the class lines whose value reads the CHARACTER's base attack bonus with
/// this class's own levels substituted per the class's rule (the line's value is that substituted
/// BAB plus a constant). ONE rule for every such line: in a mix, the base attack bonus the OTHER
/// classes give adds to it (the fold's total BAB minus this class's own). Monk's Flurry of Blows
/// (CRB p.57): "the monk's base attack bonus from monk levels is equal to her monk level", and
/// BAB from other classes adds. Classification of every class line that speaks of a base attack
/// bonus: `tests/class_levels/multiclass_sheet_line_details.rs::p1_scan_every_class_line_that_speaks_of_a_base_attack_bonus_is_classified`.
pub(crate) const LINES_READING_CHARACTER_BAB: &[&str] = &["class_chassis.monk.flurry_of_blows_attack_bonus"];

/// `explanation` (a [`LINES_READING_CHARACTER_BAB`] line from a class's isolated run) with the
/// other classes' base attack bonus `others` added.
fn with_other_classes_bab(explanation: ComputationExplanation, others: i16) -> ComputationExplanation {
    let value = explanation.value + others;
    ComputationExplanation {
        detail: format!(
            "{}. In this mix the base attack bonus from the character's other classes ({others:+}) \
             adds (the class's own levels stand in for its own base attack bonus only): {} {others:+} \
             = {value}",
            explanation.detail, explanation.value
        ),
        value,
        ..explanation
    }
}

/// `true` for an isolated-run explanation that is a character-level total the fold
/// computes once (the chassis BAB/save rows, a class's own level-1 hit-point total, which holds only
/// when that class is the character's first level), not a class line.
fn is_character_level_total(id: &str) -> bool {
    id == "class_chassis.base_attack_bonus"
        || id == CLASS_CHASSIS_SKILL_POINTS
        || id.starts_with("class_chassis.base_save.")
        || id.ends_with(".level_1_hit_points")
}

/// `true` for an isolated-run explanation that is this class's own line (a class
/// feature, spell, pool or per-class chassis line), as opposed to a race, ability,
/// feat, combat or defense line the mix computes itself.
fn is_class_line(id: &str) -> bool {
    (id.starts_with("class_feature.") || id.starts_with("class_spell.") || id.starts_with("class_chassis."))
        && !is_character_level_total(id)
}

/// One class's class skill-point term: `levels x max(1, ranks + Int)` (CRB p.30), the ranks read
/// from its chassis record, else from its converted class principal (or the base class a
/// class-selection class is taken on, [`class_chassis_sheet_rules::skill_ranks_per_level_from_package`]).
/// `Ok((total, ranks, source))`; a class neither states is [`SKILL_POINTS_UNKNOWN`], named.
pub(crate) fn class_skill_points(
    class_id: &str,
    levels: u8,
    intelligence_modifier: i16,
) -> Result<(i16, u8, String), ChassisUnknown> {
    let slug = class_id.strip_prefix("class:").unwrap_or(class_id);
    let (ranks, source) = chassis_record(class_id)
        .and_then(|r| r.skill_ranks_per_level.map(|ranks| (ranks, format!("{}:class:{}", r.book, r.slug))))
        .or_else(|| class_chassis_sheet_rules::skill_ranks_per_level_from_package(slug))
        .ok_or_else(|| ChassisUnknown {
            id: SKILL_POINTS_UNKNOWN,
            message: format!(
                "{class_id}: no converted class record states this class's skill ranks per level, \
                 so its skill points are Unknown"
            ),
        })?;
    Ok((i16::from(levels) * (i16::from(ranks) + intelligence_modifier).max(1), ranks, source))
}

/// A single-class character's class skill points (SD-36 F3b3): the same per-class term the
/// fold sums ([`ClassChassis::skill_points`]: skill ranks per level + Intelligence modifier, at
/// least 1, times the class's levels), so a class alone and the same class in a mix print one
/// number. Racial and favored-class extras are not the class's: the single-class path adds none
/// to any skill-point total (Human's extra rank is a printed recognition line,
/// `race.human.trait_bundle.extra_skill_ranks`), so neither does this line. A class whose record
/// states no skill ranks per level is [`SKILL_POINTS_UNKNOWN`], named, never 0.
pub(crate) fn explain_single_class_skill_points(
    input: &CharacterInput,
    ability_modifiers: &AbilityModifiers,
    explanations: &mut Vec<ComputationExplanation>,
    diagnostics: &mut Vec<ComputationDiagnostic>,
) {
    let [class_level] = input.chosen.class_levels.as_slice() else { return };
    let class_id = &class_level.class_id;
    match class_skill_points(class_id, class_level.level, ability_modifiers.intelligence) {
        Ok((total, ranks, source)) => explanations.push(ComputationExplanation {
            id: CLASS_CHASSIS_SKILL_POINTS.to_owned(),
            value: total,
            detail: format!(
                "{class_id} {} skill points {total}: {ranks} skill ranks per level + Intelligence \
                 modifier ({:+}), at least 1, times {} level(s) ({source}); class term only -- \
                 racial and favored-class ranks are not the class's",
                class_level.level, ability_modifiers.intelligence, class_level.level
            ),
        }),
        Err(unknown) => diagnostics.push(ComputationDiagnostic {
            id: unknown.id.to_owned(),
            message: unknown.message,
            claim_blocking: false,
        }),
    }
}

/// The fold's character-level totals and per-class lines for a supported mix (see the
/// module doc). Called once by `compute_pilot_base_chassis`, after every in-mix
/// explanation is pushed.
pub(crate) fn explain_multiclass_fold(
    input: &CharacterInput,
    ability_modifiers: &AbilityModifiers,
    explanations: &mut Vec<ComputationExplanation>,
    diagnostics: &mut Vec<ComputationDiagnostic>,
) {
    let class_levels = &input.chosen.class_levels;

    // Hit points and skill points: per-class terms, summed only when every class has one.
    let mut hp_terms: Vec<(String, i16)> = Vec::new();
    let mut sp_terms: Vec<(String, i16)> = Vec::new();
    let mut hp_unknown = false;
    let mut sp_unknown = false;
    for (index, class_level) in class_levels.iter().enumerate() {
        let class_id = &class_level.class_id;
        // SD-36 F6b: the one hit-die rule (`hit_die_source`): the bespoke class module that
        // computes the class's hit points first (the CRB Monk's d8), then the converted record
        // (a class-selection class reads the base class line it is taken on).
        let hp = super::hit_die_source::class_hit_points(
            class_id,
            class_level.level,
            index == 0,
            ability_modifiers.constitution,
        )
        .map(|(value, _)| value);
        let sp = class_skill_points(class_id, class_level.level, ability_modifiers.intelligence)
            .map(|(total, ..)| total);
        for (result, terms, unknown) in [(hp, &mut hp_terms, &mut hp_unknown), (sp, &mut sp_terms, &mut sp_unknown)] {
            match result {
                Ok(value) => terms.push((format!("{class_id} {}: {value}", class_level.level), value)),
                Err(unknown_total) => {
                    *unknown = true;
                    diagnostics.push(ComputationDiagnostic {
                        id: unknown_total.id.to_owned(),
                        message: unknown_total.message,
                        claim_blocking: false,
                    });
                }
            }
        }
    }
    for (id, what, terms, unknown, rule) in [
        (
            MULTICLASS_HIT_POINTS,
            "hit points",
            &hp_terms,
            hp_unknown,
            "maximized hit die at character level 1 (the first-listed class), the non-rolling \
             average (die/2 + 1) at every other level, + Constitution modifier per level (at \
             least 1)",
        ),
        (
            MULTICLASS_SKILL_POINTS,
            "skill points",
            &sp_terms,
            sp_unknown,
            "each class's skill ranks per level + Intelligence modifier (at least 1), times its \
             levels",
        ),
    ] {
        if unknown {
            continue;
        }
        let total: i16 = terms.iter().map(|(_, v)| v).sum();
        let parts: Vec<&str> = terms.iter().map(|(t, _)| t.as_str()).collect();
        explanations.push(ComputationExplanation {
            id: id.to_owned(),
            value: total,
            detail: format!("Multiclass {what} {total}: {rule} ({})", parts.join("; ")),
        });
    }

    // The character's BAB, for a class line that reads it (`LINES_READING_CHARACTER_BAB`).
    let member_babs: Vec<Option<i16>> = class_levels
        .iter()
        .map(|class_level| member_base_attack_bonus(input, class_level, ability_modifiers))
        .collect();
    let total_bab: Option<i16> = member_babs.iter().copied().sum();

    // Each class's own lines, verbatim from its isolated single-class run -- except a line that
    // reads the character's base attack bonus, which gets the other classes' BAB added.
    for (class_level, own_bab) in class_levels.iter().zip(member_babs) {
        let slug = class_level.class_id.strip_prefix("class:").unwrap_or(&class_level.class_id);
        let isolated = compute_pilot_base_chassis(&isolated_input(input, class_level));
        for explanation in isolated.explanations {
            if !is_class_line(&explanation.id) || explanations.iter().any(|e| e.id == explanation.id) {
                continue;
            }
            let explanation = match (LINES_READING_CHARACTER_BAB.contains(&explanation.id.as_str()), total_bab, own_bab) {
                (true, Some(total), Some(own)) => with_other_classes_bab(explanation, total - own),
                // The unchained flurry count steps at the character's total base attack bonus.
                (false, Some(total), _) if explanation.id == super::class_monk::UNCHAINED_MONK_FLURRY_ATTACK_COUNT => {
                    super::class_monk::unchained_monk_flurry_line(class_level.level, total)
                }
                _ => explanation,
            };
            explanations.push(ComputationExplanation {
                id: format!("multiclass.{slug}.{}", explanation.id),
                ..explanation
            });
        }
        for diagnostic in isolated.diagnostics {
            // Only the class's own blocking lines: the character-level pillars
            // (combat, defense, skills, the chassis gate) are computed by the mix
            // itself, and a prestige class alone is blocked on those by rule. A
            // line the mix already raised under its own id (a check that runs for
            // a class alone or mixed) is not raised twice.
            if !diagnostic.claim_blocking
                || !is_class_line(&diagnostic.id)
                || diagnostic.id == "class_chassis.unsupported"
                || diagnostic.id.starts_with("class_chassis.prestige_entry_gate.")
                || diagnostics.iter().any(|d| d.id == diagnostic.id)
            {
                continue;
            }
            diagnostics.push(ComputationDiagnostic {
                id: format!("multiclass.{slug}.{}", diagnostic.id),
                ..diagnostic
            });
        }
        if generic_class_chassis::is_prestige(&class_level.class_id)
            && let Some(gate) =
                prestige_class_entry_gate::evaluate_prestige_class_entry(&class_level.class_id, input)
        {
            diagnostics.push(ComputationDiagnostic {
                id: if gate.qualifies { PRESTIGE_ENTRY_GATE_MET } else { PRESTIGE_ENTRY_GATE_UNMET }
                    .to_owned(),
                message: if gate.qualifies {
                    format!(
                        "{} ({}): entry requirements met ({} clause(s) satisfied, {} unmodelled)",
                        gate.display_name,
                        class_level.class_id,
                        gate.met.len(),
                        gate.unmodelled.len()
                    )
                } else {
                    format!(
                        "{} ({}): entry requirements NOT met -- {} (printed, not enforced: the \
                         sheet prints the class the player chose)",
                        gate.display_name,
                        class_level.class_id,
                        gate.unmet.join("; ")
                    )
                },
                claim_blocking: false,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The declared save table is shipping data: the engine reads it from `data/`, not from a test
    /// fixture, and the file there is the table the fold reads.
    #[test]
    fn the_declared_prestige_save_table_ships_under_data() {
        let shipped = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/data/class_saves/declared-prestige-save-shapes.json"))
            .expect("the declared save table is under data/class_saves");
        assert_eq!(DECLARED_PRESTIGE_SAVE_SHAPES, shipped);
        assert!(!declared_prestige_saves().is_empty());
    }

    /// Base-save ruling Q-5b ("PCGen's way"): a mix rounds each
    /// class's base save down, then adds. Fighter 1 and Barbarian 1 each have good Fortitude
    /// `1/2 + 2`: +2 each, so +4 (not the 5 of `floor(2.5 + 2.5)`).
    #[test]
    fn a_mix_rounds_each_class_base_save_then_adds() {
        let mut input = crate::rules_core::class_census::load_sweep_fixture().expect("fixture");
        input.chosen.class_levels = vec![
            CharacterClassLevel { class_id: "class:fighter".to_owned(), level: 1 },
            CharacterClassLevel { class_id: "class:barbarian".to_owned(), level: 1 },
        ];
        let computation = crate::rules_core::pilot_compute::compute_pilot_base_chassis(&input);
        assert_eq!(computation.base_saves.fortitude, 4, "{:?}", computation.diagnostics);
        assert_eq!(computation.base_saves.reflex, 0, "1/3 + 1/3: 0 + 0");
    }

    #[test]
    fn a_prestige_save_folds_its_own_table_form_exactly() {
        // Arcane Archer good Fortitude `(level+1)/2`: exactly 2 at 3rd (the prestige
        // table's +2), not the base-class form's 3.5.
        let record = chassis_record("class:arcane_archer").expect("CRB record");
        assert_eq!(record.save_shape(0), Some(SaveProgression::Good));
        assert_eq!(record.save_value_exact(0, 3), Some(Rat { num: 2, den: 1 }));
        // Loremaster poor Fortitude `(level+1)/3` at 2nd: exactly 1.
        let record = chassis_record("class:loremaster").expect("CRB record");
        assert_eq!(record.save_value_exact(0, 2), Some(Rat { num: 1, den: 1 }));
        // Magus good Will `level/2 + 2` at 1st: 5/2, untruncated.
        let record = chassis_record("class:magus").expect("UM record");
        assert_eq!(record.save_value_exact(2, 1), Some(Rat { num: 5, den: 2 }));
    }

    /// SD-36 F3b3 (3): the four prestige classes whose carrier mix stays Blocked on
    /// `multiclass.save_shape.unrecognized`. Each slot below is the converted `Expr`, a faithful
    /// conversion of the oracle's own formula; the formula is not a PF1 save progression, so the
    /// classifier is right and nothing is guessed. PCGen's parser divides before it adds, so
    /// `classlevel+1/3` is `level + 1/3`, whose value at 10th level is 10 -- more than any PF1
    /// save table gives a 10-level class (prestige good +5, CRB p.374+). Mammoth Rider's
    /// `(classlevel+2)/2` gives +6 at 10th and +2 at 2nd, where the prestige good table gives
    /// +5 and +1, and its own row declares `ClassSaveGood_Fortitude` (the oracle contradicting its
    /// formula). The oracle lines: isg_classes.lst:25 (Exalted, Inner Sea Gods p.200),
    /// isg_classes.lst:48 (Sentinel, p.202), isc_classes.lst:29 (Ulfen Guard, Inner Sea Combat
    /// p.34), ag_classes.lst:260 (Mammoth Rider, Adventurer's Guide p.128).
    #[test]
    fn the_four_unrecognized_prestige_saves_are_oracle_formula_defects_not_a_missed_shape() {
        // (class, [Fort, Ref, Will] unrecognized?, value at 10th of each unrecognized slot)
        let cases: [(&str, [bool; 3], [i16; 3]); 4] = [
            ("class:exalted", [true, true, true], [10, 10, 10]),
            ("class:sentinel", [true, true, true], [10, 10, 10]),
            ("class:ulfen_guard", [true, true, true], [11, 10, 11]),
            ("class:mammoth_rider", [true, false, false], [6, 3, 3]),
        ];
        for (class_id, unrecognized, at_ten) in cases {
            let record = chassis_record(class_id).unwrap_or_else(|| panic!("{class_id} record"));
            let row = record.row_at(10).unwrap_or_else(|| panic!("{class_id} row 10"));
            assert_eq!([row.fort_save, row.ref_save, row.will_save], at_ten, "{class_id} at 10th");
            for (index, flagged) in unrecognized.into_iter().enumerate() {
                let shape = record.save_shape(index);
                if flagged {
                    assert_eq!(shape, Some(SaveProgression::Unrecognized), "{class_id} {}", SAVE_NAMES[index]);
                    // Above PF1's prestige good save at 10th (+5): not a progression the
                    // classifier missed.
                    assert!([row.fort_save, row.ref_save, row.will_save][index] > 5, "{class_id}");
                } else {
                    assert_eq!(shape, Some(SaveProgression::Poor), "{class_id} {}", SAVE_NAMES[index]);
                }
            }
            assert_declared_saves_fold(class_id);
        }
    }

    /// E4.2: an unrecognized prestige save folds the oracle's own good/poor declaration
    /// (`declared-prestige-save-shapes.json`), in the exact prestige form; a recognized save keeps
    /// its converted value; a save whose declaration disagrees with the class's own formula and
    /// has no ruling is still refused by name.
    fn assert_declared_saves_fold(class_id: &str) {
        let fixture = crate::rules_core::class_census::load_sweep_fixture().expect("fixture");
        let level = CharacterClassLevel { class_id: class_id.to_owned(), level: 3 };
        let record = chassis_record(class_id).expect("record");
        let declared: Vec<DeclaredSave> =
            (0..3).map(|i| declared_prestige_save_shape(class_id, i).expect("fixture entry")).collect();
        match multiclass_member(&fixture, &level) {
            Ok(member) => {
                for (index, save) in member.saves.into_iter().enumerate() {
                    let expected = match (record.save_shape(index), declared[index]) {
                        (Some(SaveProgression::Good | SaveProgression::Poor), _) => record.save_value_exact(index, 3).expect("value"),
                        (_, DeclaredSave::Good) => prestige_save_value(3, true),
                        (_, DeclaredSave::Poor) => prestige_save_value(3, false),
                        (_, DeclaredSave::Conflict) => panic!("{class_id} {}: a conflict must not fold", SAVE_NAMES[index]),
                    };
                    // Each class's save rounds down on its own (ruling Q-5b).
                    assert_eq!(save, expected.floor(), "{class_id} {}", SAVE_NAMES[index]);
                }
                assert!(member.prestige, "{class_id}");
            }
            Err(d) => {
                assert!(declared.contains(&DeclaredSave::Conflict), "{class_id} must fold its declared saves: {d:?}");
                assert_eq!(d.id, SAVE_SHAPE_UNRECOGNIZED, "{d:?}");
                assert!(d.message.contains("disagrees with its own formula"), "{}", d.message);
            }
        }
    }

    /// Negative control for the refusal the committed table no longer reaches: Sentinel's three
    /// converted saves are unrecognized, so a declaration that conflicts with the formula, or no
    /// declaration, refuses the member by name -- never folds it as a poor save.
    #[test]
    fn a_conflicting_or_missing_save_declaration_refuses_the_member_by_name() {
        let fixture = crate::rules_core::class_census::load_sweep_fixture().expect("fixture");
        let level = CharacterClassLevel { class_id: "class:sentinel".to_owned(), level: 1 };
        let conflict = multiclass_member_with(&fixture, &level, |_, i| {
            Some(if i == 0 { DeclaredSave::Conflict } else { DeclaredSave::Poor })
        })
        .err()
        .expect("a conflicting declaration must refuse the member");
        assert_eq!(conflict.id, SAVE_SHAPE_UNRECOGNIZED, "{conflict:?}");
        assert!(conflict.claim_blocking);
        for word in ["class:sentinel", "Fortitude", "disagrees with its own formula"] {
            assert!(conflict.message.contains(word), "{word}: {}", conflict.message);
        }
        let missing = multiclass_member_with(&fixture, &level, |_, _| None)
            .err()
            .expect("a missing declaration must refuse the member");
        assert_eq!(missing.id, SAVE_SHAPE_UNRECOGNIZED, "{missing:?}");
        assert!(missing.claim_blocking && !missing.message.contains("disagrees"), "{}", missing.message);
    }

    /// The prestige-good (`(level+1)/2`) and prestige-poor (`(level+1)/3`) exact forms: +1 and
    /// +2/3 at 1st, +5 and +3 2/3 at 10th.
    #[test]
    fn a_declared_prestige_save_folds_the_prestige_table_form() {
        assert_eq!(prestige_save_value(1, true), Rat::int(1));
        assert_eq!(prestige_save_value(1, false), Rat { num: 2, den: 3 });
        assert_eq!(prestige_save_value(10, true), Rat { num: 11, den: 2 });
        assert_eq!(prestige_save_value(10, false), Rat { num: 11, den: 3 });
    }

    /// The declared-shape fixture names exactly the prestige classes whose converted record has
    /// an unrecognized save (over every chassis-bearing record), so a class that joins or leaves
    /// that population fails here by name. No conflict is left: Sentinel's Fortitude (its formula
    /// the good save's, its declaration poor) is good by the operator's ruling of 2026-12-09
    /// (Q-6), which `scripts/declared_prestige_save_shapes.py` applies.
    #[test]
    fn every_unrecognized_prestige_save_has_a_declared_shape_entry() {
        let unrecognized: Vec<String> = all_book_records()
            .iter()
            .filter(|(slug, record)| {
                generic_class_chassis::is_prestige(&format!("class:{slug}"))
                    && (0..3).any(|i| record.save_shape(i) == Some(SaveProgression::Unrecognized))
            })
            .map(|(slug, _)| format!("class:{slug}"))
            .collect();
        let fixture: Vec<String> = declared_prestige_saves().keys().cloned().collect();
        assert_eq!(fixture, unrecognized, "the fixture's classes are the unrecognized population");
        let conflicts: Vec<(&String, usize)> = declared_prestige_saves()
            .iter()
            .flat_map(|(c, s)| (0..3).filter(|i| s[*i] == DeclaredSave::Conflict).map(move |i| (c, i)))
            .collect();
        assert_eq!(conflicts, Vec::<(&String, usize)>::new());
        assert_eq!(declared_prestige_save_shape("class:sentinel", 0), Some(DeclaredSave::Good), "Q-6: good");
    }

    #[test]
    fn two_more_prestige_saves_the_f3c_carriers_reach_are_the_same_oracle_formula_defect() {
        // SD-36 F3c: the carrier rule now names a carrier for Pure Legion Enforcer and Evangelist,
        // so their mixes reach the save gate for the first time. Both oracle `BONUS:SAVE` lines
        // are the same defect as F3b3 §3, converted faithfully:
        // - Pure Legion Enforcer (isc_classes.lst, Inner Sea Combat): `classlevel()+3/2`,
        //   `classlevel()+1/3`, `classlevel()+3/2` -- level + 3/2 (Ulfen Guard's shape), +11 at 10th.
        // - Evangelist (isg_classes.lst, Inner Sea Gods): Reflex `classlevel()/3+1` under its own
        //   `ClassSaveGood_Reflex` declaration; +4 at 10th, which is none of PF1's four save forms
        //   at 10th (base good 7, base poor 3, prestige good 5, prestige poor 3).
        let pf1_forms_at_ten = [7i16, 3, 5];
        let cases: [(&str, [bool; 3], [i16; 3]); 2] = [
            ("class:pure_legion_enforcer", [true, true, true], [11, 10, 11]),
            ("class:evangelist", [false, true, false], [3, 4, 3]),
        ];
        for (class_id, unrecognized, at_ten) in cases {
            let record = chassis_record(class_id).unwrap_or_else(|| panic!("{class_id} record"));
            let row = record.row_at(10).unwrap_or_else(|| panic!("{class_id} row 10"));
            let values = [row.fort_save, row.ref_save, row.will_save];
            assert_eq!(values, at_ten, "{class_id} at 10th");
            for (index, flagged) in unrecognized.into_iter().enumerate() {
                let shape = record.save_shape(index);
                if flagged {
                    assert_eq!(shape, Some(SaveProgression::Unrecognized), "{class_id} {}", SAVE_NAMES[index]);
                    assert!(!pf1_forms_at_ten.contains(&values[index]), "{class_id} {}", SAVE_NAMES[index]);
                } else {
                    assert_eq!(shape, Some(SaveProgression::Poor), "{class_id} {}", SAVE_NAMES[index]);
                }
            }
            assert_declared_saves_fold(class_id);
        }
    }

    /// SD-36 F3 polish P3, the pin: every class slug more than one book states (denominator:
    /// every conventional chassis-bearing class record in every book), named, and each one's
    /// printings state the same chassis, or the converter names its newest printing -- so neither this table nor
    /// `generic_class_chassis`'s book-precedence table can print a number that depends on which
    /// printing answered. A printing that differs fails here, naming the slug.
    #[test]
    fn every_slug_two_books_state_has_one_chassis_across_its_printings() {
        let printings = printings_by_slug();
        let records: usize = printings.values().map(Vec::len).sum();
        let shared: Vec<(&str, Vec<&str>)> = printings
            .iter()
            .filter(|(_, p)| p.len() > 1)
            .map(|(slug, p)| (slug.as_str(), p.iter().map(|c| c.book.as_str()).collect()))
            .collect();
        println!("{records} chassis records over {} slugs; shared by 2+ books: {shared:?}", printings.len());
        assert_eq!(
            shared,
            vec![
                // The lane books of batches 5 to 13: undead_slayers_handbook reprints the Arcane Trickster,
                // andoran_spirit_of_liberty a class adventurers_guide reprints, taldor_echoes_of_glory the Lion Blade.
                ("arcane_trickster", vec!["core_rulebook", "undead_slayers_handbook"]),
                ("codex_named_unit_class_adventurers_guide_ag_classes_lst_170", vec!["adventurers_guide", "inner_sea_world_guide"]),
                // STC-50 batch 2 (J2): seekers_of_secrets prints two classes adventurers_guide reprints
                // (this test's failing-run print).
                ("codex_named_unit_class_adventurers_guide_ag_classes_lst_279", vec!["adventurers_guide", "seekers_of_secrets"]),
                ("codex_named_unit_class_adventurers_guide_ag_classes_lst_325", vec!["adventurers_guide", "inner_sea_world_guide"]),
                ("codex_named_unit_class_adventurers_guide_ag_classes_lst_397", vec!["adventurers_guide", "andoran_spirit_of_liberty"]),
                ("codex_named_unit_class_inner_sea_magic_ism_classes_lst_62", vec!["adventurers_guide", "inner_sea_magic"]),
                ("lion_blade", vec!["inner_sea_intrigue", "taldor_echoes_of_glory"]),
                ("student_of_war", vec!["adventurers_guide", "seekers_of_secrets"]),
            ],
            "the shared-slug population moved"
        );
        for (slug, group) in printings.iter().filter(|(_, p)| p.len() > 1) {
            // A revised reprint states another chassis: the converter's newest-printing verdict answers it.
            let verdict = group.iter().find_map(|p| p.printing.as_ref()?.newest.clone());
            if let Some(newest) = &verdict {
                let cited = resolve_printings(group.clone()).map(|c| format!("{}:class:{}", c.book, c.slug));
                assert_eq!(cited.as_ref(), Some(newest), "{slug}: the verdict's printing answers");
            }
            for other in group[1..].iter().filter(|_| verdict.is_none()) {
                assert!(
                    group[0].same_chassis(other),
                    "{slug}: {} and {} state different chassis -- the fold would print a number \
                     that depends on which printing answered",
                    group[0].book,
                    other.book
                );
            }
            assert!(chassis_record(&format!("class:{slug}")).is_some(), "{slug}");
        }
    }

    /// SD-36 F6c (P3): the chassis cites the converter's newest-printing verdict, in any input
    /// order. Hellknight: the resolver proved one object, Adventurer's Guide (2017-06) over Inner
    /// Sea World Guide (2011-03). Cyphermage: its rows differ in non-`SOURCE` tokens and state no
    /// `DESC:`, so the class rule (`reprint::newest_class_printing`: one class name, key and type)
    /// names the newest by `SOURCEDATE:`: Adventurer's Guide (2017-06) over Inner Sea Magic (2011-07).
    #[test]
    fn the_chassis_cites_the_newest_printing_in_any_order() {
        let printings = printings_by_slug();
        let cited = |slug: &str, reversed: bool| {
            let mut group = printings[slug].clone();
            if reversed {
                group.reverse();
            }
            resolve_printings(group).map(|c| c.book)
        };
        for slug in ["codex_named_unit_class_inner_sea_magic_ism_classes_lst_62", "codex_named_unit_class_adventurers_guide_ag_classes_lst_170", "codex_named_unit_class_adventurers_guide_ag_classes_lst_325"] {
            for reversed in [false, true] {
                assert_eq!(cited(slug, reversed).as_deref(), Some("adventurers_guide"), "{slug} (reversed: {reversed})");
            }
        }
        let reading = |book: &str, slug: &str| class_chassis_sheet_rules::record(book, slug).and_then(|c| c.printing.clone());
        let ag = reading("adventurers_guide", "codex_named_unit_class_adventurers_guide_ag_classes_lst_170").expect("hellknight printing reading");
        assert_eq!(ag.newest.as_deref(), Some("adventurers_guide:class:codex_named_unit_class_adventurers_guide_ag_classes_lst_170"), "{ag:?}");
        assert_eq!(ag.source_date.as_deref(), Some("2017-06"));
        let ism = reading("inner_sea_magic", "codex_named_unit_class_inner_sea_magic_ism_classes_lst_62").expect("cyphermage printing reading");
        let newest = Some("adventurers_guide:class:codex_named_unit_class_inner_sea_magic_ism_classes_lst_62");
        assert_eq!(ism.newest.as_deref(), newest, "one class name, key and type in two dated books: the newest printing: {ism:?}");
        assert_eq!(ism.source_date.as_deref(), Some("2011-07"));
        assert_eq!(chassis_record("class:codex_named_unit_class_inner_sea_magic_ism_classes_lst_62").map(|c| c.book.as_str()), Some("adventurers_guide"));
    }

    /// P3, the rule: printings that agree answer; printings that disagree answer nothing (never
    /// the first book by directory name).
    #[test]
    fn printings_that_disagree_answer_nothing() {
        let warrior = class_chassis_sheet_rules::record("core_rulebook", "warrior").expect("warrior").clone();
        let commoner = class_chassis_sheet_rules::record("core_rulebook", "commoner").expect("commoner").clone();
        assert!(!warrior.same_chassis(&commoner));
        assert!(resolve_printings(vec![warrior.clone(), commoner.clone()]).is_none());
        assert!(resolve_printings(vec![commoner.clone(), warrior.clone()]).is_none());
        assert_eq!(resolve_printings(vec![warrior.clone(), warrior.clone()]).map(|c| c.slug), Some("warrior".to_owned()));
        assert!(resolve_printings(Vec::new()).is_none());
    }

    #[test]
    fn a_class_whose_record_states_no_skill_ranks_is_named_unknown() {
        // Eidolon: `STARTSKILLPTS:EidolonSkillPoints` (apg_classes.lst:211), a variable its
        // closure does not define -- no row (`_defects/skill-ranks-unresolved.json`), never 0.
        let err = class_skill_points("class:eidolon", 3, 0).expect_err("eidolon states no ranks");
        assert_eq!(err.id, SKILL_POINTS_UNKNOWN);
        assert!(err.message.contains("class:eidolon"), "{}", err.message);
    }

    #[test]
    fn skill_ranks_come_from_the_record_or_the_base_class_it_is_taken_on() {
        // Monk's CRB principal is not chassis-bearing (degraded BAB, F3a) but states 4
        // (cr_classes.lst STARTSKILLPTS:4, CRB p.56): 3 levels, Int +1 = 15.
        assert_eq!(class_skill_points("class:monk", 3, 1).map(|(t, r, _)| (t, r)).ok(), Some((15, 4)));
        // Unchained Rogue is taken on Rogue (8, CRB p.67; Pathfinder Unchained p.20 keeps 8):
        // 2 levels, Int -1 = 14.
        let (total, ranks, source) = class_skill_points("class:unchained_rogue", 2, -1).expect("base class row");
        assert_eq!((total, ranks), (14, 8), "{source}");
        assert!(source.ends_with(":class:rogue"), "{source}");
        // Int low enough: at least 1 per level (CRB p.30).
        assert_eq!(class_skill_points("class:fighter", 4, -3).map(|(t, ..)| t).ok(), Some(4));
    }

    /// The ten classes the member census refused at a level they have: the four Pathfinder
    /// Unchained classes (no CRB table, no converted record) and the six prestige classes whose
    /// converted save formula is no PF1 form. Each joins a mix beside a Fighter 1 at 3rd level.
    #[test]
    fn every_class_at_a_level_it_has_joins_a_mix_beside_a_fighter() {
        let fixture = crate::rules_core::class_census::load_sweep_fixture().expect("fixture");
        let mut refused = Vec::new();
        for class_id in [
            "class:unchained_barbarian",
            "class:unchained_monk",
            "class:unchained_rogue",
            "class:unchained_summoner",
            "class:exalted",
            "class:evangelist",
            "class:ulfen_guard",
            "class:mammoth_rider",
            "class:pure_legion_enforcer",
            "class:sentinel",
        ] {
            let mut input = fixture.clone();
            input.chosen.class_levels = vec![
                CharacterClassLevel { class_id: "class:fighter".to_owned(), level: 1 },
                CharacterClassLevel { class_id: class_id.to_owned(), level: 3 },
            ];
            for d in multiclass_mix_rejections(&input) {
                refused.push(format!("{class_id}: {}: {}", d.id, d.message));
            }
        }
        assert!(refused.is_empty(), "{refused:#?}");
    }

    /// The Unchained saves read the class's own chassis rows: good where every row is
    /// `level/2 + 2`, poor where every row is `level/3`, folded in the exact base-class form.
    #[test]
    fn an_unchained_class_folds_the_save_shape_its_own_rows_state() {
        let fixture = crate::rules_core::class_census::load_sweep_fixture().expect("fixture");
        // (class, [Fort, Ref, Will] good?): Pathfinder Unchained's tables, pinned against the
        // CRB/APG rows in `rules_catalog::pathfinder_unchained::class_chassis` tests.
        for (class_id, good) in [
            ("class:unchained_barbarian", [true, false, false]),
            ("class:unchained_monk", [true, true, false]),
            ("class:unchained_rogue", [false, true, false]),
            ("class:unchained_summoner", [false, false, true]),
        ] {
            assert!(chassis_record(class_id).is_none(), "{class_id} has no converted record");
            let level = CharacterClassLevel { class_id: class_id.to_owned(), level: 3 };
            let member = multiclass_member(&fixture, &level).unwrap_or_else(|d| panic!("{class_id}: {d:?}"));
            assert_eq!(member.saves, good.map(|g| table_save_value(3, g).floor()), "{class_id}");
            assert!(!member.prestige, "{class_id}");
        }
    }

    /// The member census: every census class at each level 1 to 20, as one member of a
    /// two-class mix beside a base partner that joins (Fighter 1; Rogue 1 for Fighter), asked of
    /// `multiclass_mix_rejections`. One row per (class, level), joining or not, with each reason.
    /// A level above the class's own `max_level` has no row and is rejected by design; the
    /// `ceiling` column says which. The partner is a base class, so the all-prestige rule cannot
    /// fire here: its count is printed and is 0 by construction. Set `MULTICLASS_MEMBERS_OUT` to
    /// write the TSV.
    #[test]
    #[ignore = "slow"]
    fn every_census_class_at_levels_1_to_20_is_asked_whether_it_joins_a_two_class_mix() {
        let reasons = [
            MULTICLASS_CLASS_UNSUPPORTED,
            SAVE_SHAPE_UNKNOWN,
            SAVE_SHAPE_DEGRADED,
            SAVE_SHAPE_UNRECOGNIZED,
            PRESTIGE_REQUIRES_BASE_CLASS_LEVELS_DIAGNOSTIC_ID,
        ];
        let fixture = crate::rules_core::class_census::load_sweep_fixture().expect("fixture");
        let census = crate::rules_core::class_census::census();
        let mut counts: BTreeMap<(&str, bool), usize> = BTreeMap::new();
        let (mut pairs, mut joins) = (0usize, 0usize);
        let mut rows = vec!["class_id\tfamily\tprestige\tmax_level\tlevel\tceiling\tpartner\tstatus\treason\tmessage".to_owned()];
        for (class_id, entry) in &census {
            let partner = if class_id == "class:fighter" { "class:rogue" } else { "class:fighter" };
            let partner_level = CharacterClassLevel { class_id: partner.to_owned(), level: 1 };
            assert!(multiclass_member(&fixture, &partner_level).is_ok(), "partner {partner} must join");
            for level in 1..=20u8 {
                pairs += 1;
                let within = level <= entry.max_level;
                let mut input = fixture.clone();
                input.chosen.class_levels =
                    vec![CharacterClassLevel { class_id: class_id.clone(), level }, partner_level.clone()];
                let rejections = multiclass_mix_rejections(&input);
                assert_eq!(is_supported_multiclass_mix(&input), rejections.is_empty(), "{class_id} {level}");
                let head = format!(
                    "{class_id}\t{:?}\t{}\t{}\t{level}\t{}\t{partner} 1",
                    entry.family,
                    entry.is_prestige,
                    entry.max_level,
                    if within { "within" } else { "above" }
                );
                if rejections.is_empty() {
                    joins += 1;
                    rows.push(format!("{head}\tjoins\t-\t-"));
                }
                for d in &rejections {
                    let reason = reasons
                        .into_iter()
                        .find(|r| *r == d.id)
                        .unwrap_or_else(|| panic!("{class_id} {level}: unnamed reason {d:?}"));
                    *counts.entry((reason, within)).or_default() += 1;
                    rows.push(format!("{head}\trejected\t{reason}\t{}", d.message.replace(['\t', '\n'], " ")));
                }
            }
        }
        let mut summary = vec![format!("# total\tpairs={pairs}\tclasses={}\tlevels=1..=20\tjoins={joins}", census.len())];
        for reason in reasons {
            let within = counts.get(&(reason, true)).copied().unwrap_or(0);
            let above = counts.get(&(reason, false)).copied().unwrap_or(0);
            summary.push(format!("# count\t{reason}\t{}\twithin_max_level={within}\tabove_max_level={above}", within + above));
        }
        println!("{}", summary.join("\n"));
        for class_id in ["class:skald", "class:shifter"] {
            assert!(rows.iter().any(|row| row.starts_with(&format!("{class_id}\t"))), "{class_id} has no row");
        }
        assert_eq!(pairs, census.len() * 20);
        if let Ok(out) = std::env::var("MULTICLASS_MEMBERS_OUT") {
            rows.extend(summary);
            std::fs::write(&out, rows.join("\n") + "\n").unwrap_or_else(|e| panic!("{out}: {e}"));
        }
        // "There is no such thing as an unsupported mix": no class is refused at a level it has.
        // A level above the class's own `max_level` stays refused (no such level exists).
        let within: Vec<&String> =
            rows.iter().filter(|r| r.contains("\twithin\t") && r.contains("\trejected\t")).collect();
        assert_eq!(within.len(), 0, "rejected at a level the class has: {within:#?}");
    }
}
