//! Casting rows for the casters whose own class code grounds none: per-day, spells-known and
//! spellbook-size rows for Inquisitor, Oracle, Summoner, Antipaladin, Adept, the six Occult
//! Adventures casters, Magus, the vigilante Warlock and Cabalist, and the bestiary racial casters
//! (Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane)).
//!
//! Every number is the class's own level table, transcribed from the pinned PCGen oracle's class
//! level rows (`CAST:` and `KNOWN:`, each column from spell level 0; file and lines above each
//! table). A row holds from its class level until the next row, as PCGen reads it. The ids are the
//! shapes the per-day model, the add-spell windows and the printed spell page read:
//! `class_spell.<book>.<class>.{base,total}_spells_per_day.spell_level_<n>`,
//! `....spells_known.spell_level_<n>` and `....spellbook_size.*`.

#[allow(unused_imports)]
pub(crate) use super::*;

/// One class level row: the class level it starts at, its line in the oracle file, `CAST:` and
/// `KNOWN:` columns.
type Row = (u8, u32, &'static [i16], &'static [i16]);

/// A per-day table by class level, the shape [`ground_spellbook_size`] reads.
type PerDayTable = fn(u8) -> [Option<i16>; 10];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stat {
    Constitution,
    Intelligence,
    Wisdom,
    Charisma,
}

impl Stat {
    fn from_abbreviation(stat: &str) -> Option<Stat> {
        Some(match stat {
            "CON" => Stat::Constitution,
            "INT" => Stat::Intelligence,
            "WIS" => Stat::Wisdom,
            "CHA" => Stat::Charisma,
            _ => return None,
        })
    }

    /// The ability's name and the character's modifier in it.
    pub(super) fn modifier(self, ability_modifiers: &AbilityModifiers) -> (&'static str, i16) {
        match self {
            Stat::Constitution => ("Constitution", ability_modifiers.constitution),
            Stat::Intelligence => ("Intelligence", ability_modifiers.intelligence),
            Stat::Wisdom => ("Wisdom", ability_modifiers.wisdom),
            Stat::Charisma => ("Charisma", ability_modifiers.charisma),
        }
    }
}

/// The casting ability (PCGen's `SPELLSTAT:`) of every casting class whose ability no other table
/// here states: the two partial casters (their own code grounds their numbers under
/// `partial_caster`) and the Kineticist, whose wild talents are spell-like abilities at its class
/// level and whose concentration reads Constitution (`oa_classes.lst`, `SPELLSTAT:CON`).
const OTHER_CASTING_STATS: &[(&str, Stat)] = &[("paladin", Stat::Charisma), ("ranger", Stat::Wisdom), ("kineticist", Stat::Constitution)];

/// The casting ability of `slug`, from the engine's own class tables: the tabled casters here, the
/// casters' caster-level rows (`CASTER_LEVEL_RULES`), the psionic manifesters' key ability, and
/// [`OTHER_CASTING_STATS`]. `None`: the class does not cast.
///
/// shortcut: a hand roster; the converter now keeps `SPELLSTAT:` on the class record as a
/// `SpellStat` fact: read it from the record and keep this as the fallback.
pub(super) fn casting_stat(slug: &str) -> Option<Stat> {
    let class_id = format!("class:{slug}");
    tabled_caster(slug)
        .map(|caster| caster.stat)
        .or_else(|| super::class_occult_and_psionic::caster_level_rule_spell_stat(&class_id).and_then(Stat::from_abbreviation))
        .or_else(|| super::class_occult_and_psionic::psionic_key_ability(slug).and_then(Stat::from_abbreviation))
        .or_else(|| OTHER_CASTING_STATS.iter().find(|(name, _)| *name == slug).map(|(_, stat)| *stat))
}

/// The class's BASE spells per day at `class_level`, indexed by spell level 0-9, from the engine's
/// hand tables; `None` for a class with no table here. A `Some(0)` is a column the table opens with
/// no base spell (castable through a high ability score only); `None` in a column is a level the
/// class does not cast.
pub(super) fn base_spells_per_day_table(class_id: &str, class_level: u8) -> Option<[Option<i16>; 10]> {
    /// A table that starts at spell level 1.
    fn from_first<const N: usize>(row: [Option<i16>; N]) -> [Option<i16>; 10] {
        let mut out = [None; 10];
        for (index, count) in row.into_iter().enumerate().take(9) {
            out[index + 1] = count;
        }
        out
    }
    let slug = class_id.strip_prefix("class:").unwrap_or(class_id);
    Some(match slug {
        "cleric" => super::class_cleric::cleric_base_spells_per_day_table(class_level),
        "druid" => super::class_druid_shaman::druid_base_spells_per_day_table(class_level),
        "shaman" => super::class_druid_shaman::shaman_base_spells_per_day_table(class_level),
        "wizard" => super::class_wizard_prepared_spellbook::wizard_base_spells_per_day(class_level),
        "witch" => super::class_summoner_witch::witch_base_spells_per_day_table(class_level),
        "arcanist" => super::class_summoner_witch::arcanist_spells_per_day(class_level),
        "warpriest" => super::class_summoner_witch::warpriest_base_spells_per_day(class_level),
        "bard" | "skald" => from_first(super::class_bard_skald::bard_base_spells_per_day_table(class_level)),
        "sorcerer" => from_first(super::class_sorcerer_wizard::sorcerer_base_spells_per_day_table(class_level)),
        "hunter" => from_first(super::class_hunter_cavalier_swashbuckler::hunter_base_spells_per_day_table(class_level)),
        "paladin" => from_first(super::class_paladin_ranger::paladin_base_spells_per_day_table(class_level)),
        "ranger" => from_first(super::class_paladin_ranger::ranger_base_spells_per_day_table(class_level)),
        _ => per_day_array(tabled_caster(slug)?.rows, class_level),
    })
}

/// A class's spells per day and spells known as its converted class record states them for this
/// character: the held `SpellCell` and `SpellsKnown` rules ON the class record
/// (`<book>:class:<slug>`), which the converter lowers from the class's `CAST:` and `KNOWN:` level
/// lines, each indexed by spell level. A rule counts only where its own gate passes (each level
/// line applies from the class level it is written at). A class feature's `SpellsKnown` rule for
/// the class is part of its known table (Vitalist Knacks: two 0-level powers). A rule another
/// record holds (a bonus spell, a template's `-10`) is not the table and is not read. Both arrays
/// all `None`: the record states no table.
pub(super) fn converted_class_table(input: &CharacterInput, class_id: &str) -> ([Option<i16>; 10], [Option<i16>; 10]) {
    use crate::rules_core::sheet_rule::{evaluate_applies, evaluate_expr, held_set, split_rule_id, BonusTarget, CharacterFacts, EvalContext, HeldSeed, SheetValue};
    let (mut per_day, mut known) = ([None; 10], [None; 10]);
    let Ok(package) = crate::rules_core::sheet_rule_package::package() else { return (per_day, known) };
    let slug = class_id.strip_prefix("class:").unwrap_or(class_id);
    let facts = CharacterFacts::from_record(input);
    let held = held_set(package, &HeldSeed::from_record(input), &facts);
    for id in held.rules.keys().filter(|id| !held.removed.contains(*id)) {
        let (_, kind, record) = split_rule_id(id);
        let own = kind == "class" && record == slug;
        let Some(rule) = package.rule(id).filter(|_| own || kind == "class_feature") else { continue };
        let (Some(target), SheetValue::Number(expr)) = (&rule.target, &rule.value) else { continue };
        let (column, level) = match target {
            BonusTarget::SpellCell { class, level } if own && class == slug => (&mut per_day, *level),
            BonusTarget::SpellsKnown { class, level } if class == slug => (&mut known, *level),
            _ => continue,
        };
        if !evaluate_applies(&rule.applies, &held, package, &facts, EvalContext::default()).includes() {
            continue;
        }
        let value = i16::try_from(evaluate_expr(expr, &held, package, &facts, EvalContext::default()).trunc()).unwrap_or(i16::MAX);
        let cell = &mut column[usize::from(level).min(9)];
        *cell = Some(cell.unwrap_or(0) + value);
    }
    (per_day, known)
}

#[derive(Clone, Copy)]
enum Known {
    /// Casts from its whole list, or from a book.
    None,
    /// The `KNOWN:` columns.
    Table,
    /// Occultist: "Each implement school adds one spell per spell level of that school of magic to
    /// the occultist's spell list", with `2+((OccultistLVL+2)/4)` schools
    /// (`oa_abilities_class.lst:983`).
    PerImplementSchool,
}

struct TabledCaster {
    slug: &'static str,
    /// The book segment of the ids.
    book: &'static str,
    name: &'static str,
    source: &'static str,
    stat: Stat,
    known: Known,
    /// A spellbook class: the wizard's spellbook rule, borrowed (ruling D-22).
    spellbook: Option<PerDayTable>,
    rows: &'static [Row],
}

const CASTERS: &[TabledCaster] = &[
    caster("antipaladin", "apg", "Antipaladin", "Advanced Player's Guide", Stat::Charisma, Known::None, None, ANTIPALADIN_ROWS),
    caster("inquisitor", "apg", "Inquisitor", "Advanced Player's Guide", Stat::Wisdom, Known::Table, None, INQUISITOR_ROWS),
    caster("oracle", "apg", "Oracle", "Advanced Player's Guide", Stat::Charisma, Known::Table, None, ORACLE_ROWS),
    caster("summoner", "apg", "Summoner", "Advanced Player's Guide", Stat::Charisma, Known::Table, None, SUMMONER_ROWS),
    // The Unchained Summoner keeps the Summoner's spells per day and known; PCGen holds it as the
    // Summoner class with a flag, so it has no CAST: lines of its own.
    caster("unchained_summoner", "pu", "Unchained Summoner", "Pathfinder Unchained", Stat::Charisma, Known::Table, None, SUMMONER_ROWS),
    caster("guardian_naga", "b1", "Guardian Naga", "Bestiary", Stat::Charisma, Known::Table, None, GUARDIAN_NAGA_ROWS),
    caster("sorcerer_cleric_arcane", "ce", "Sorcerer/Cleric (Arcane)", "Core Essentials", Stat::Charisma, Known::Table, None, SORCERER_CLERIC_ARCANE_ROWS),
    caster("spirit_naga", "b1", "Spirit Naga", "Bestiary", Stat::Charisma, Known::Table, None, SPIRIT_NAGA_ROWS),
    caster("adept", "crb", "Adept", "Core Rulebook", Stat::Wisdom, Known::None, None, ADEPT_ROWS),
    caster("medium", "oa", "Medium", "Occult Adventures", Stat::Charisma, Known::Table, None, MEDIUM_ROWS),
    caster("mesmerist", "oa", "Mesmerist", "Occult Adventures", Stat::Charisma, Known::Table, None, MESMERIST_ROWS),
    caster("occultist", "oa", "Occultist", "Occult Adventures", Stat::Intelligence, Known::PerImplementSchool, None, OCCULTIST_ROWS),
    caster("psychic", "oa", "Psychic", "Occult Adventures", Stat::Intelligence, Known::Table, None, PSYCHIC_ROWS),
    caster("psychic_detective", "oa", "Psychic Detective", "Occult Adventures", Stat::Intelligence, Known::Table, None, PSYCHIC_DETECTIVE_ROWS),
    caster("spiritualist", "oa", "Spiritualist", "Occult Adventures", Stat::Wisdom, Known::Table, None, SPIRITUALIST_ROWS),
    caster("vcabalist", "ui", "Cabalist", "Ultimate Intrigue", Stat::Intelligence, Known::None, Some(vcabalist_per_day), VCABALIST_ROWS),
    caster("vwarlock", "ui", "Warlock", "Ultimate Intrigue", Stat::Intelligence, Known::None, Some(vwarlock_per_day), VWARLOCK_ROWS),
    caster("magus", "um", "Magus", "Ultimate Magic", Stat::Intelligence, Known::None, Some(magus_per_day), MAGUS_ROWS),
];

#[allow(clippy::too_many_arguments)]
const fn caster(
    slug: &'static str,
    book: &'static str,
    name: &'static str,
    source: &'static str,
    stat: Stat,
    known: Known,
    spellbook: Option<PerDayTable>,
    rows: &'static [Row],
) -> TabledCaster {
    TabledCaster { slug, book, name, source, stat, known, spellbook, rows }
}

fn tabled_caster(class_id: &str) -> Option<&'static TabledCaster> {
    let slug = class_id.strip_prefix("class:").unwrap_or(class_id);
    CASTERS.iter().find(|caster| caster.slug == slug)
}

/// The row in force at `level`: the last one starting at or below it.
fn row_at(rows: &'static [Row], level: u8) -> Option<&'static Row> {
    rows.iter().rev().find(|row| row.0 <= level)
}

fn per_day_array(rows: &'static [Row], level: u8) -> [Option<i16>; 10] {
    let mut table = [None; 10];
    if let Some((_, _, cast, _)) = row_at(rows, level) {
        for (spell_level, count) in cast.iter().enumerate().take(10) {
            table[spell_level] = Some(*count);
        }
    }
    table
}

fn magus_per_day(level: u8) -> [Option<i16>; 10] {
    per_day_array(MAGUS_ROWS, level)
}

fn vwarlock_per_day(level: u8) -> [Option<i16>; 10] {
    per_day_array(VWARLOCK_ROWS, level)
}

fn vcabalist_per_day(level: u8) -> [Option<i16>; 10] {
    per_day_array(VCABALIST_ROWS, level)
}

/// Spells known by spell level at `class_level` for a tabled caster with a known rule; `None` for
/// any other class. Read by [`super::spells_known_table`].
pub(super) fn tabled_spells_known(class_id: &str, class_level: u8) -> Option<Vec<Option<i16>>> {
    let caster = tabled_caster(class_id)?;
    let (_, _, cast, known) = row_at(caster.rows, class_level)?;
    match caster.known {
        Known::None => None,
        Known::Table => Some(known.iter().map(|count| Some(*count)).collect()),
        Known::PerImplementSchool => Some(vec![Some(implement_schools(class_level)); cast.len()]),
    }
}

/// The tabled-caster levels a held record gives a character with no level in the class: its
/// `SpellcastingLevels` rule (PCGen's `BONUS:PCLEVEL`). The Investigator's Psychic Detective
/// archetype applies `TEMPLATE:Psychic Detective`, whose `BONUS:PCLEVEL|Psychic
/// Detective|classlevel("Investigator")` makes it a psychic detective of its Investigator level
/// (`oa_templates.lst:10`).
///
/// A class the character has its own levels in is left to its own row (an Inner Sea Gods prestige
/// class's levels in an existing class are not this rule), and the rules naming one class add up, as
/// PCGen totals `PCLEVEL` (a couatl's 8 and the 1 its one named spellcasting class adds), so no row id
/// is pushed twice.
pub fn granted_casting_levels(input: &CharacterInput) -> Vec<CharacterClassLevel> {
    let Ok(package) = crate::rules_core::sheet_rule_package::package() else { return Vec::new() };
    granted_casting_levels_in(package, input)
}

fn granted_casting_levels_in(package: &crate::rules_core::sheet_rule::SheetRulePackage, input: &CharacterInput) -> Vec<CharacterClassLevel> {
    use crate::rules_core::sheet_rule::BonusTarget;
    let mut granted: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
    for (class_id, value) in held_numbers_in(package, input, |_, target| match target {
        BonusTarget::SpellcastingLevels(class) if tabled_caster(class).is_some() => Some(format!("class:{class}")),
        _ => None,
    }) {
        if !input.chosen.class_levels.iter().any(|own| own.class_id == class_id) {
            *granted.entry(class_id).or_insert(0) += value;
        }
    }
    granted
        .into_iter()
        .filter_map(|(class_id, level)| u8::try_from(level).ok().filter(|level| *level > 0).map(|level| CharacterClassLevel { class_id, level }))
        .collect()
}

/// The ability adjustments a creature race with no Create record carries (PCGen's `BONUS:STAT` on
/// its race row and on the racial-traits rows it grants, `b1_races.lst:136`), in the order
/// Strength, Dexterity, Constitution, Intelligence, Wisdom, Charisma: the held `Ability` rules of
/// a `monster` record and of the `internal_flag` rows a race row grants (the only flag rows that
/// convert with their bonuses), each gate checked. A Create race's adjustments are its chassis's.
pub fn creature_ability_adjustments(input: &CharacterInput) -> [i16; 6] {
    use crate::rules_core::sheet_rule::{split_rule_id, Ability, BonusTarget};
    let mut out = [0i16; 6];
    for (index, value) in held_numbers(input, |id, target| match target {
        BonusTarget::Ability(ability) if matches!(split_rule_id(id).1, "monster" | "internal_flag") => {
            Some([Ability::Str, Ability::Dex, Ability::Con, Ability::Int, Ability::Wis, Ability::Cha].iter().position(|a| a == ability)?)
        }
        _ => None,
    }) {
        out[index] += i16::try_from(value).unwrap_or(0);
    }
    out
}

/// The natural armour a creature race with no Create record carries: the held `NaturalArmor`-typed
/// Armor Class rules of a `monster` record and of the `internal_flag` rows its racial traits reach
/// (`ce_abilities_race.lst:1221`, True Dragon Defaults: `BONUS:COMBAT|AC|DragonNaturalArmor|TYPE=NaturalArmor`),
/// each gate checked, summed.
pub fn creature_natural_armor(input: &CharacterInput) -> i16 {
    use crate::rules_core::sheet_rule::{split_rule_id, BonusTarget};
    let Ok(package) = crate::rules_core::sheet_rule_package::package() else { return 0 };
    let natural = |id: &str| package.rule(id).and_then(|rule| rule.bonus_type.as_ref()).is_some_and(|t| t.name == "NaturalArmor");
    held_numbers_in(package, input, |id, target| (matches!(target, BonusTarget::Ac) && matches!(split_rule_id(id).1, "monster" | "internal_flag") && natural(id)).then_some(()))
        .into_iter()
        .map(|(_, value)| i16::try_from(value).unwrap_or(0))
        .sum()
}

/// What the held records' `SpellCell` rules (PCGen's `BONUS:SPELLCAST`) add to each spell level's
/// per-day column of `class` (a slug). The Psychic Detective template's `-10` at every level takes
/// the Investigator's extracts (`oa_templates.lst:10`).
pub(super) fn spell_cell_bonuses(input: &CharacterInput, class: &str) -> [i16; 10] {
    use crate::rules_core::sheet_rule::BonusTarget;
    let mut bonuses = [0i16; 10];
    // The class record's own `SpellCell` rules are its table (read by `converted_class_table`), not a bonus.
    let own_table = |id: &str| matches!(crate::rules_core::sheet_rule::split_rule_id(id), (_, "class", record) if record == class);
    for (level, value) in held_numbers(input, |id, target| match target {
        BonusTarget::SpellCell { class: of, level } if of == class && !own_table(id) => Some(usize::from(*level).min(9)),
        _ => None,
    }) {
        bonuses[level] += i16::try_from(value).unwrap_or(0);
    }
    bonuses
}

/// What worn items do to the spells per day of `class` (a slug), by spell level: the slots their
/// `SpellCell` rules for the class's spell type add (PCGen's `BONUS:SPELLCAST|TYPE=Divine;LEVEL=0|1`,
/// the Cassock of the Clergy), and the multiplier their `SpellCastMultiplier` fact sets on the
/// class table's base slots (`Arcane|1|2`, Ring of Wizardry I; PCGen's `BONUS:SPELLCASTMULT`). Each
/// term names its item. An item counts only while worn (`EquippedActive`).
pub(super) struct WornSlotTerms {
    pub(super) added: [(i16, Vec<String>); 10],
    pub(super) multiplied: [(i16, Vec<String>); 10],
}

pub(super) fn worn_item_slot_terms(input: &CharacterInput, class: &str) -> WornSlotTerms {
    let empty = WornSlotTerms { added: Default::default(), multiplied: Default::default() };
    let Ok(package) = crate::rules_core::sheet_rule_package::package() else { return empty };
    worn_item_slot_terms_in(package, input, class)
}

pub(super) fn worn_item_slot_terms_in(package: &crate::rules_core::sheet_rule::SheetRulePackage, input: &CharacterInput, class: &str) -> WornSlotTerms {
    use crate::rules_core::character_input::ActiveState;
    use crate::rules_core::sheet_rule::{id_slug, split_rule_id, BonusTarget, Effect};
    let mut terms = WornSlotTerms { added: Default::default(), multiplied: Default::default() };
    // The class's casting type, from its record's `SpellType` fact (a class-selection class: its base class's).
    let spell_type = [Some(class), package.base_class_of(class)]
        .into_iter()
        .flatten()
        .filter_map(|slug| package.find("class", slug).and_then(|id| package.rule(id)))
        .flat_map(|rule| rule.grants.iter())
        .find_map(|effect| match effect {
            Effect::FactDeclare { name, value } if name == "SpellType" => Some(value.to_ascii_lowercase()),
            _ => None,
        });
    let Some(spell_type) = spell_type else { return terms };
    let worn: Vec<String> = input.chosen.equipment_selections.iter().filter(|e| e.active_state == ActiveState::EquippedActive).map(|e| id_slug(&e.item_id)).collect();
    let label = |id: &str| package.rule(id.split('#').next().unwrap_or(id)).map_or_else(|| split_rule_id(id).2.to_owned(), |rule| rule.label.clone());
    for ((level, item), value) in held_numbers_in(package, input, |id, target| match target {
        BonusTarget::SpellCell { class: of, level }
            if of.eq_ignore_ascii_case(&spell_type) && split_rule_id(id).1 == "equipment" && worn.iter().any(|slug| slug == split_rule_id(id).2) =>
        {
            Some((usize::from(*level).min(9), label(id)))
        }
        _ => None,
    }) {
        terms.added[level].0 += i16::try_from(value).unwrap_or(0);
        terms.added[level].1.push(item);
    }
    for slug in &worn {
        let Some(rule) = package.find("equipment", slug).and_then(|id| package.rule(id)) else { continue };
        for effect in &rule.grants {
            let Effect::FactDeclare { name, value } = effect else { continue };
            if name != crate::rules_core::sheet_rule::SPELL_CAST_MULTIPLIER_FACT {
                continue;
            }
            let mut fields = value.split('|');
            let (Some(of), Some(Ok(level)), Some(Ok(factor))) = (fields.next(), fields.next().map(str::parse::<usize>), fields.next().map(str::parse::<i16>)) else { continue };
            if (of.eq_ignore_ascii_case(&spell_type) || of.eq_ignore_ascii_case(class)) && level <= 9 {
                let cell = &mut terms.multiplied[level];
                cell.0 = cell.0.max(1) * factor;
                cell.1.push(rule.label.clone());
            }
        }
    }
    terms
}

/// Each held, unremoved rule whose id and target `pick` names and whose gate admits it, with its
/// number, truncated. A monster race's own record is held with what it grants ([`held_set`]: its
/// racial traits, the gold dragon's `BONUS:PCLEVEL` by age, `b1_abilities_race.lst:484`).
pub(super) fn held_numbers<K>(input: &CharacterInput, pick: impl Fn(&str, &crate::rules_core::sheet_rule::BonusTarget) -> Option<K>) -> Vec<(K, i64)> {
    let Ok(package) = crate::rules_core::sheet_rule_package::package() else { return Vec::new() };
    held_numbers_in(package, input, pick)
}

fn held_numbers_in<K>(
    package: &crate::rules_core::sheet_rule::SheetRulePackage,
    input: &CharacterInput,
    pick: impl Fn(&str, &crate::rules_core::sheet_rule::BonusTarget) -> Option<K>,
) -> Vec<(K, i64)> {
    use crate::rules_core::sheet_rule::{evaluate_applies, evaluate_expr, held_set, CharacterFacts, EvalContext, Gate, HeldSeed, SheetValue};
    let facts = CharacterFacts::from_record(input);
    let held = held_set(package, &HeldSeed::from_record(input), &facts);
    // A record that states one bonus twice (the Warlock's `BONUS:PCLEVEL|VWarlock|var("VigilanteLVL")-1`
    // and `...|VigilanteLVL-1`, `ui_abilities_class.lst:973`) counts it once; so does one bonus a
    // record and a record up its grant chain both state (a race and the racial-traits row it grants).
    let record_of = |id: &str| id.split('#').next().unwrap_or(id).to_owned();
    let chain = |id: &str| {
        let mut records = vec![record_of(id)];
        let mut at = id.to_owned();
        while let Some(via) = held.rules.get(&at).and_then(|entry| entry.via.clone()).filter(|via| records.len() < 16 && !records.contains(&record_of(via))) {
            records.push(record_of(&via));
            at = via;
        }
        records
    };
    let mut stated: Vec<(String, Vec<String>)> = Vec::new();
    held.rules
        .keys()
        .filter(|id| !held.removed.contains(*id))
        .filter_map(|id| {
            let rule = package.rule(id)?;
            let (Some(target), SheetValue::Number(expr)) = (&rule.target, &rule.value) else { return None };
            let key = pick(id, target)?;
            let statement = format!("{target:?} {expr:?} {:?}", rule.applies);
            let records = chain(id);
            if stated.iter().any(|(said, by)| *said == statement && (records.contains(&by[0]) || by.contains(&records[0]))) {
                return None;
            }
            stated.push((statement, records));
            if evaluate_applies(&rule.applies, &held, package, &facts, EvalContext::default()) == Gate::Exclude {
                return None;
            }
            Some((key, evaluate_expr(expr, &held, package, &facts, EvalContext::default()).trunc()))
        })
        .collect()
}

/// The known-spell count of every tabled caster whose own class code polices none (Oracle and
/// Inquisitor have their own rule): a spell recorded as known under the class counts at its level
/// on the class's list, and a level holding more than the table's number plus the Custom tab's
/// `spells_known` grants is refused. A spell off the list has no level here; the add path's class
/// list gate answers for it.
pub(super) fn diagnose_tabled_caster_known_counts(input: &CharacterInput, diagnostics: &mut Vec<ComputationDiagnostic>) {
    for class_level in input.chosen.class_levels.iter().chain(&granted_casting_levels(input)) {
        let class_id = class_level.class_id.as_str();
        let Some(caster) = tabled_caster(class_id) else { continue };
        if matches!(caster.slug, "oracle" | "inquisitor") {
            continue;
        }
        let Some(table) = tabled_spells_known(class_id, class_level.level) else { continue };
        let mut known_per_level = [0i16; 10];
        for spell in input.chosen.spells_selected.iter().filter(|s| s.source_class_id == class_id && s.acquisition_mode == AcquisitionMode::Known) {
            if let Some(level) = class_spell_levels::class_spell_level(class_id, &spell.spell_id) {
                known_per_level[usize::from(level).min(9)] += 1;
            }
        }
        let name = caster.name;
        let over: Vec<String> = known_per_level
            .iter()
            .enumerate()
            .filter(|(_, count)| **count > 0)
            .filter_map(|(index, count)| {
                let cap = table.get(index).copied().flatten().unwrap_or(0) + granted_spells_known(input, class_id, index);
                (*count > cap).then(|| {
                    format!("spell level {index} over-known: {count} distinct spells known but only {cap} slots available on the {name} Spells Known table")
                })
            })
            .collect();
        if !over.is_empty() {
            diagnostics.push(ComputationDiagnostic {
                id: format!("class_spell.{}.known_count.unsupported", caster.slug),
                message: format!("{name} knows more spells than its table allows at {name} level {}: {}", class_level.level, over.join("; ")),
                claim_blocking: true,
            });
        }
    }
}

/// Power points, powers known and highest power level (`<class>_manifesting.*` rows, the ids the
/// Spells tab and the printed spell page read) for the psionic classes whose own class code grounds
/// none: the two Gifted Blade pseudo-classes (the Soulknife archetype's manifesting; a pseudo-class
/// level is the manifester level, the Soulknife level less 2), the prestige classes Psychic Fist,
/// Sighted Seeker and War Mind (their 1st-level `Own Manifesting` choice: the class manifests from
/// its own table), and the Unlocked Talent feat's pseudo-class. Each number is the class's
/// `<Class> Power Points` and `<Class> Manifesting Variables` lines (`up_abilities_class.lst`
/// @2184-2185, @1431-1432, @1475-1476, @1569-1570; the feat `up_feats.lst:345`), with Wisdom the
/// key ability (`<Class>PrimeStat|WIS`, `up_classes.lst`). A level past a class's table reads its
/// last row, as PCGen keeps a level row in force.
pub(super) fn explain_psionic_manifesting_without_a_class_table(
    input: &CharacterInput,
    ability_modifiers: &AbilityModifiers,
    explanations: &mut Vec<ComputationExplanation>,
) {
    // Each prestige ladder row is the base points one level adds (`BONUS:VAR|BasePowerPoints|n`).
    const PSYCHIC_FIST: [i16; 10] = [1, 2, 3, 4, 5, 8, 8, 12, 12, 16];
    const SIGHTED_SEEKER: [i16; 10] = [2, 3, 4, 5, 8, 8, 12, 12, 16, 16];
    const WAR_MIND: [i16; 10] = [2, 3, 4, 5, 6, 8, 9, 10, 11, 12];
    let (wis, cap) = (ability_modifiers.wisdom, input.chosen.ability_scores.wisdom - 10);
    for class_level in &input.chosen.class_levels {
        let Some(slug) = class_level.class_id.strip_prefix("class:") else { continue };
        let level = i16::from(class_level.level);
        let prestige = |ladder: &[i16; 10]| {
            let m = level.min(10);
            (m, ladder[..usize::try_from(m).unwrap_or(0)].iter().sum::<i16>() + (wis * m) / 2)
        };
        let (points, known, highest, rule) = match slug {
            "gifted_blade" | "gifted_blade_marksman_power_list" => {
                // `GiftedBladePPL`, `PKL` and `MPL` are the Soulknife level; pseudo-class level 18 is Soulknife 20.
                let s = (level + 2).min(20);
                let base: i16 = [(4, 3), (7, 6), (11, 10), (14, 13), (17, 16)].iter().filter(|(at, _)| s >= *at).map(|(_, less)| s - less).sum();
                let bonus = if s >= 3 { (wis * (s - 2)) / 2 } else { 0 };
                let known = ((s - 1) / 2).min(4) + ((s - 8).max(0) / 3).min(3);
                (base + bonus, known, ((s + 1) / 4).min(4).min(cap), format!("Soulknife level {s}: base points by `GiftedBladePPL`, + (Wisdom modifier {wis} x {})/2; known min(4,(PKL-1)/2)+min(3,(PKL-8)/3); highest min(4,(MPL+1)/4, Wisdom score - 10)", (s - 2).max(0)))
            }
            "psychic_fist" => {
                let (m, points) = prestige(&PSYCHIC_FIST);
                (points, m, ((m + 1) / 2).min(cap), format!("Own Manifesting, manifester level {m}: base ladder summed + (Wisdom modifier {wis} x {m})/2; known {m}; highest min((ML+1)/2, Wisdom score - 10)"))
            }
            "sighted_seeker" => {
                // PCGen's cap reads `SightedSeekeerPLStatScore`, a variable defined nowhere; the Wisdom score is read, as for the other classes.
                let (m, points) = prestige(&SIGHTED_SEEKER);
                (points, m + (m + 4) / 6, (((m + 2) / 3).min(3) + m / 9).min(cap), format!("Own Manifesting, manifester level {m}: base ladder summed + (Wisdom modifier {wis} x {m})/2; known ML+(ML+4)/6; highest min(3,(ML+2)/3)+ML/9, at most Wisdom score - 10"))
            }
            "war_mind" => {
                let (m, points) = prestige(&WAR_MIND);
                (points, 1 + m / 2, (m / 2).max(1).min(cap), format!("Own Manifesting, manifester level {m}: base ladder summed + (Wisdom modifier {wis} x {m})/2; known 1+ML/2; highest max(1,ML/2), at most Wisdom score - 10"))
            }
            "unlocked_talent" => (2, 1, 1, "the Unlocked Talent feat: 2 power points and one 1st-level power".to_owned()),
            _ => continue,
        };
        let name = slug.split('_').map(|word| word[..1].to_ascii_uppercase() + &word[1..]).collect::<Vec<_>>().join(" ");
        for (what, value, label) in [("power_points", points, "power points per day"), ("powers_known", known, "powers known"), ("max_power_level", highest, "highest power level")] {
            explanations.push(ComputationExplanation {
                id: format!("class_feature.untabled.{slug}.{slug}_manifesting.{what}"),
                value,
                detail: format!("{name} level {} Manifesting: {value} {label} ({rule})", class_level.level),
            });
        }
    }
}

/// The count of powers a psionic class may know (Ultimate Psionics): its `<class>_manifesting.powers_known`
/// engine row, one number for every power level, plus the Custom tab's `spells_known:<class>:<level>`
/// grants at any level. A character recording more distinct powers as known under the class than
/// that is refused. A power above the class's highest power level is not policed here.
pub(super) fn diagnose_psionic_powers_known(input: &CharacterInput, explanations: &[ComputationExplanation], diagnostics: &mut Vec<ComputationDiagnostic>) {
    for class_level in &input.chosen.class_levels {
        let class_id = class_level.class_id.as_str();
        let Some(slug) = class_id.strip_prefix("class:") else { continue };
        let row_id = format!("class_feature.untabled.{slug}.{slug}_manifesting.powers_known");
        let Some(row) = explanations.iter().find(|row| row.id == row_id) else { continue };
        let cap = row.value + (0..=9).map(|level| granted_spells_known(input, class_id, level)).sum::<i16>();
        let mut known: Vec<String> = input
            .chosen
            .spells_selected
            .iter()
            .filter(|s| s.source_class_id == class_id && s.acquisition_mode == AcquisitionMode::Known)
            .map(|s| s.spell_id.to_ascii_lowercase())
            .collect();
        known.sort();
        known.dedup();
        let count = i16::try_from(known.len()).unwrap_or(i16::MAX);
        if count > cap {
            let name = slug.split('_').map(|word| word[..1].to_ascii_uppercase() + &word[1..]).collect::<Vec<_>>().join(" ");
            diagnostics.push(ComputationDiagnostic {
                id: format!("class_power.{slug}.powers_known.unsupported"),
                message: format!("{name} level {} over-known: {count} distinct powers known but only {cap} powers known for the class", class_level.level),
                claim_blocking: true,
            });
        }
    }
}

fn implement_schools(level: u8) -> i16 {
    2 + (i16::from(level) + 2) / 4
}

/// Pushes the per-day (base and total), spells-known and spellbook-size rows of every tabled caster
/// among the character's classes, and of every tabled caster a held record gives it levels in
/// ([`granted_casting_levels`]: the Investigator's Psychic Detective archetype).
pub(super) fn explain_tabled_caster_spell_rows(
    input: &CharacterInput,
    ability_modifiers: &AbilityModifiers,
    explanations: &mut Vec<ComputationExplanation>,
) {
    for class_level in input.chosen.class_levels.iter().chain(&granted_casting_levels(input)) {
        let Some(caster) = tabled_caster(&class_level.class_id) else {
            continue;
        };
        let level = class_level.level;
        let Some((_, _, cast, _)) = row_at(caster.rows, level) else {
            continue;
        };
        let TabledCaster { slug, book, name, source, .. } = caster;
        let (stat_name, modifier) = caster.stat.modifier(ability_modifiers);
        let prefix = format!("class_spell.{book}.{slug}");
        let table = format!("the {source} {name} class table");
        for (spell_level, base) in cast.iter().enumerate() {
            // A 0-level column of 0 is cantrips cast at will: no daily number.
            if spell_level == 0 && *base == 0 {
                continue;
            }
            explanations.push(ComputationExplanation {
                id: format!("{prefix}.base_spells_per_day.spell_level_{spell_level}"),
                value: *base,
                detail: format!("{name} base spells per day at {name} level {level}, spell level {spell_level}: {base}, from {table}"),
            });
            let bonus = ability_bonus_spells(modifier, spell_level as i16);
            explanations.push(ComputationExplanation {
                id: format!("{prefix}.total_spells_per_day.spell_level_{spell_level}"),
                value: base + bonus,
                detail: format!(
                    "{name} spells per day at {name} level {level}, spell level {spell_level}: {} = {base} from {table} + {bonus} bonus from {stat_name} modifier {modifier} (none for 0-level spells)",
                    base + bonus
                ),
            });
        }
        for (spell_level, known) in tabled_spells_known(&class_level.class_id, level).unwrap_or_default().iter().enumerate() {
            let Some(known) = known else { continue };
            let rule = match caster.known {
                Known::PerImplementSchool => format!(
                    "one per implement school; {known} implement schools at {name} level {level} (2 + (level + 2) / 4, the {source} implements rule)"
                ),
                _ => format!("from {table}"),
            };
            explanations.push(ComputationExplanation {
                id: format!("{prefix}.spells_known.spell_level_{spell_level}"),
                value: *known,
                detail: format!("{name} spells known at {name} level {level}, spell level {spell_level}: {known}, {rule}"),
            });
        }
        if let Some(per_day) = caster.spellbook {
            ground_spellbook_size(
                &format!("{book}.{slug}"),
                &class_level.class_id,
                name,
                level,
                ability_modifiers.intelligence,
                per_day,
                true,
                explanations,
            );
        }
    }
    // Every held casting class's block, after the rows the class code and the tables above emit, so
    // it adds only what they leave out.
    super::spellcasting::explain_casting_blocks(input, ability_modifiers, explanations);
}

/// `apg_classes.lst:226-242`.
const ANTIPALADIN_ROWS: &[Row] = &[
    (4, 226, &[0, 0], &[]),
    (5, 227, &[0, 1], &[]),
    (6, 228, &[0, 1], &[]),
    (7, 229, &[0, 1, 0], &[]),
    (8, 230, &[0, 1, 1], &[]),
    (9, 231, &[0, 2, 1], &[]),
    (10, 232, &[0, 2, 1, 0], &[]),
    (11, 233, &[0, 2, 1, 1], &[]),
    (12, 234, &[0, 2, 2, 1], &[]),
    (13, 235, &[0, 3, 2, 1, 0], &[]),
    (14, 236, &[0, 3, 2, 1, 1], &[]),
    (15, 237, &[0, 3, 2, 2, 1], &[]),
    (16, 238, &[0, 3, 3, 2, 1], &[]),
    (17, 239, &[0, 4, 3, 2, 1], &[]),
    (18, 240, &[0, 4, 3, 2, 2], &[]),
    (19, 241, &[0, 4, 3, 3, 2], &[]),
    (20, 242, &[0, 4, 4, 3, 3], &[]),
];
/// `apg_classes.lst:65-84`.
const INQUISITOR_ROWS: &[Row] = &[
    (1, 65, &[0, 1], &[4, 2]),
    (2, 66, &[0, 2], &[5, 3]),
    (3, 67, &[0, 3], &[6, 4]),
    (4, 68, &[0, 3, 1], &[6, 4, 2]),
    (5, 69, &[0, 4, 2], &[6, 4, 3]),
    (6, 70, &[0, 4, 3], &[6, 4, 4]),
    (7, 71, &[0, 4, 3, 1], &[6, 5, 4, 2]),
    (8, 72, &[0, 4, 4, 2], &[6, 5, 4, 3]),
    (9, 73, &[0, 5, 4, 3], &[6, 5, 4, 4]),
    (10, 74, &[0, 5, 4, 3, 1], &[6, 5, 5, 4, 2]),
    (11, 75, &[0, 5, 4, 4, 2], &[6, 6, 5, 4, 3]),
    (12, 76, &[0, 5, 5, 4, 3], &[6, 6, 5, 4, 4]),
    (13, 77, &[0, 5, 5, 4, 3, 1], &[6, 6, 5, 5, 4, 2]),
    (14, 78, &[0, 5, 5, 4, 4, 2], &[6, 6, 6, 5, 4, 3]),
    (15, 79, &[0, 5, 5, 5, 4, 3], &[6, 6, 6, 5, 4, 4]),
    (16, 80, &[0, 5, 5, 5, 4, 3, 1], &[6, 6, 6, 5, 5, 4, 2]),
    (17, 81, &[0, 5, 5, 5, 4, 4, 2], &[6, 6, 6, 6, 5, 4, 3]),
    (18, 82, &[0, 5, 5, 5, 5, 4, 3], &[6, 6, 6, 6, 5, 4, 4]),
    (19, 83, &[0, 5, 5, 5, 5, 5, 4], &[6, 6, 6, 6, 5, 5, 4]),
    (20, 84, &[0, 5, 5, 5, 5, 5, 5], &[6, 6, 6, 6, 6, 5, 5]),
];
/// `apg_classes.lst:115-134`.
const ORACLE_ROWS: &[Row] = &[
    (1, 115, &[0, 3], &[4, 2]),
    (2, 116, &[0, 4], &[5, 2]),
    (3, 117, &[0, 5], &[5, 3]),
    (4, 118, &[0, 6, 3], &[6, 3, 1]),
    (5, 119, &[0, 6, 4], &[6, 4, 2]),
    (6, 120, &[0, 6, 5, 3], &[7, 4, 2, 1]),
    (7, 121, &[0, 6, 6, 4], &[7, 5, 3, 2]),
    (8, 122, &[0, 6, 6, 5, 3], &[8, 5, 3, 2, 1]),
    (9, 123, &[0, 6, 6, 6, 4], &[8, 5, 4, 3, 2]),
    (10, 124, &[0, 6, 6, 6, 5, 3], &[9, 5, 4, 3, 2, 1]),
    (11, 125, &[0, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 3, 2]),
    (12, 126, &[0, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 3, 2, 1]),
    (13, 127, &[0, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 3, 2]),
    (14, 128, &[0, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 3, 2, 1]),
    (15, 129, &[0, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 2]),
    (16, 130, &[0, 6, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 4, 3, 2, 1]),
    (17, 131, &[0, 6, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 3, 2]),
    (18, 132, &[0, 6, 6, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 4, 3, 3, 2, 1]),
    (19, 133, &[0, 6, 6, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 3, 3, 2]),
    (20, 134, &[0, 6, 6, 6, 6, 6, 6, 6, 6, 6], &[9, 5, 5, 4, 4, 4, 3, 3, 3, 3]),
];
/// `apg_classes.lst:149-168`.
const SUMMONER_ROWS: &[Row] = &[
    (1, 149, &[0, 1], &[4, 2]),
    (2, 150, &[0, 2], &[5, 3]),
    (3, 151, &[0, 3], &[6, 4]),
    (4, 152, &[0, 3, 1], &[6, 4, 2]),
    (5, 153, &[0, 4, 2], &[6, 4, 3]),
    (6, 154, &[0, 4, 3], &[6, 4, 4]),
    (7, 155, &[0, 4, 3, 1], &[6, 5, 4, 2]),
    (8, 156, &[0, 4, 4, 2], &[6, 5, 4, 3]),
    (9, 157, &[0, 5, 4, 3], &[6, 5, 4, 4]),
    (10, 158, &[0, 5, 4, 3, 1], &[6, 5, 5, 4, 2]),
    (11, 159, &[0, 5, 4, 4, 2], &[6, 6, 5, 4, 3]),
    (12, 160, &[0, 5, 5, 4, 3], &[6, 6, 5, 4, 4]),
    (13, 161, &[0, 5, 5, 4, 3, 1], &[6, 6, 5, 5, 4, 2]),
    (14, 162, &[0, 5, 5, 4, 4, 2], &[6, 6, 6, 5, 4, 3]),
    (15, 163, &[0, 5, 5, 5, 4, 3], &[6, 6, 6, 5, 4, 4]),
    (16, 164, &[0, 5, 5, 5, 4, 3, 1], &[6, 6, 6, 5, 5, 4, 2]),
    (17, 165, &[0, 5, 5, 5, 4, 4, 2], &[6, 6, 6, 6, 5, 4, 3]),
    (18, 166, &[0, 5, 5, 5, 5, 4, 3], &[6, 6, 6, 6, 5, 4, 4]),
    (19, 167, &[0, 5, 5, 5, 5, 5, 4], &[6, 6, 6, 6, 5, 5, 4]),
    (20, 168, &[0, 5, 5, 5, 5, 5, 5], &[6, 6, 6, 6, 6, 5, 5]),
];
/// `b1_classes_race.lst:51-51`.
const GUARDIAN_NAGA_ROWS: &[Row] = &[
    (12, 51, &[0, 6, 6, 6, 4], &[8, 5, 4, 3, 2]),
];
/// `ce_classes_race.lst:139-158`.
const SORCERER_CLERIC_ARCANE_ROWS: &[Row] = &[
    (1, 139, &[5, 3], &[4, 2]),
    (2, 140, &[6, 4], &[5, 2]),
    (3, 141, &[6, 5], &[5, 3]),
    (4, 142, &[6, 6, 3], &[6, 3, 1]),
    (5, 143, &[6, 6, 4], &[6, 4, 2]),
    (6, 144, &[6, 6, 5, 3], &[7, 4, 2, 1]),
    (7, 145, &[6, 6, 6, 4], &[7, 5, 3, 2]),
    (8, 146, &[6, 6, 6, 5, 3], &[8, 5, 3, 2, 1]),
    (9, 147, &[6, 6, 6, 6, 4], &[8, 5, 4, 3, 2]),
    (10, 148, &[6, 6, 6, 6, 5, 3], &[9, 5, 4, 3, 2, 1]),
    (11, 149, &[6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 3, 2]),
    (12, 150, &[6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 3, 2, 1]),
    (13, 151, &[6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 3, 2]),
    (14, 152, &[6, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 3, 2, 1]),
    (15, 153, &[6, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 2]),
    (16, 154, &[6, 6, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 4, 3, 2, 1]),
    (17, 155, &[6, 6, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 3, 2]),
    (18, 156, &[6, 6, 6, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 4, 3, 3, 2, 1]),
    (19, 157, &[6, 6, 6, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 3, 3, 2]),
    (20, 158, &[6, 6, 6, 6, 6, 6, 6, 6, 6, 6], &[9, 5, 5, 4, 4, 4, 3, 3, 3, 3]),
];
/// `b1_classes_race.lst:61-61`.
const SPIRIT_NAGA_ROWS: &[Row] = &[
    (10, 61, &[0, 6, 6, 4], &[7, 5, 3, 2]),
];
/// `cr_classes.lst:504-523`.
const ADEPT_ROWS: &[Row] = &[
    (1, 504, &[3, 1], &[]),
    (2, 505, &[3, 1], &[]),
    (3, 506, &[3, 2], &[]),
    (4, 507, &[3, 2, 0], &[]),
    (5, 508, &[3, 2, 1], &[]),
    (6, 509, &[3, 2, 1], &[]),
    (7, 510, &[3, 3, 2], &[]),
    (8, 511, &[3, 3, 2, 0], &[]),
    (9, 512, &[3, 3, 2, 1], &[]),
    (10, 513, &[3, 3, 2, 1], &[]),
    (11, 514, &[3, 3, 3, 2], &[]),
    (12, 515, &[3, 3, 3, 2, 0], &[]),
    (13, 516, &[3, 3, 3, 2, 1], &[]),
    (14, 517, &[3, 3, 3, 2, 1], &[]),
    (15, 518, &[3, 3, 3, 3, 2], &[]),
    (16, 519, &[3, 3, 3, 3, 2, 0], &[]),
    (17, 520, &[3, 3, 3, 3, 2, 1], &[]),
    (18, 521, &[3, 3, 3, 3, 2, 1], &[]),
    (19, 522, &[3, 3, 3, 3, 3, 2], &[]),
    (20, 523, &[3, 3, 3, 3, 3, 2], &[]),
];
/// `oa_classes.lst:23-42`.
const MEDIUM_ROWS: &[Row] = &[
    (1, 23, &[0], &[2]),
    (2, 24, &[0], &[3]),
    (3, 25, &[0], &[4]),
    (4, 26, &[0, 1], &[4, 2]),
    (5, 27, &[0, 1], &[5, 3]),
    (6, 28, &[0, 1], &[5, 4]),
    (7, 29, &[0, 1, 1], &[6, 4, 2]),
    (8, 30, &[0, 1, 1], &[6, 4, 3]),
    (9, 31, &[0, 2, 1], &[6, 5, 4]),
    (10, 32, &[0, 2, 1, 1], &[6, 5, 4, 2]),
    (11, 33, &[0, 2, 1, 1], &[6, 5, 4, 3]),
    (12, 34, &[0, 2, 2, 1], &[6, 6, 5, 4]),
    (13, 35, &[0, 3, 2, 1, 1], &[6, 6, 5, 4, 2]),
    (14, 36, &[0, 3, 2, 1, 1], &[6, 6, 5, 4, 3]),
    (15, 37, &[0, 3, 2, 2, 1], &[6, 6, 6, 5, 4]),
    (16, 38, &[0, 3, 3, 2, 1], &[6, 6, 6, 5, 4]),
    (17, 39, &[0, 4, 3, 2, 1], &[6, 6, 6, 5, 4]),
    (18, 40, &[0, 4, 3, 2, 2], &[6, 6, 6, 6, 5]),
    (19, 41, &[0, 4, 3, 3, 2], &[6, 6, 6, 6, 5]),
    (20, 42, &[0, 4, 4, 3, 2], &[6, 6, 6, 6, 5]),
];
/// `oa_classes.lst:53-72`.
const MESMERIST_ROWS: &[Row] = &[
    (1, 53, &[0, 1], &[4, 2]),
    (2, 54, &[0, 2], &[5, 3]),
    (3, 55, &[0, 3], &[6, 4]),
    (4, 56, &[0, 3, 1], &[6, 4, 2]),
    (5, 57, &[0, 4, 2], &[6, 4, 3]),
    (6, 58, &[0, 4, 3], &[6, 4, 4]),
    (7, 59, &[0, 4, 3, 1], &[6, 5, 4, 2]),
    (8, 60, &[0, 4, 4, 2], &[6, 5, 4, 3]),
    (9, 61, &[0, 5, 4, 3], &[6, 5, 4, 4]),
    (10, 62, &[0, 5, 4, 3, 1], &[6, 5, 5, 4, 2]),
    (11, 63, &[0, 5, 4, 4, 2], &[6, 6, 5, 4, 3]),
    (12, 64, &[0, 5, 5, 4, 3], &[6, 6, 5, 4, 4]),
    (13, 65, &[0, 5, 5, 4, 3, 1], &[6, 6, 5, 5, 4, 2]),
    (14, 66, &[0, 5, 5, 4, 4, 2], &[6, 6, 6, 5, 4, 3]),
    (15, 67, &[0, 5, 5, 5, 4, 3], &[6, 6, 6, 5, 4, 4]),
    (16, 68, &[0, 5, 5, 5, 4, 3, 1], &[6, 6, 6, 5, 5, 4, 2]),
    (17, 69, &[0, 5, 5, 5, 4, 4, 2], &[6, 6, 6, 6, 5, 4, 3]),
    (18, 70, &[0, 5, 5, 5, 5, 4, 3], &[6, 6, 6, 6, 5, 4, 4]),
    (19, 71, &[0, 5, 5, 5, 5, 5, 4], &[6, 6, 6, 6, 5, 5, 4]),
    (20, 72, &[0, 5, 5, 5, 5, 5, 5], &[6, 6, 6, 6, 6, 5, 5]),
];
/// `oa_classes.lst:85-104`.
const OCCULTIST_ROWS: &[Row] = &[
    (1, 85, &[0, 1], &[]),
    (2, 86, &[0, 2], &[]),
    (3, 87, &[0, 3], &[]),
    (4, 88, &[0, 3, 1], &[]),
    (5, 89, &[0, 4, 2], &[]),
    (6, 90, &[0, 4, 3], &[]),
    (7, 91, &[0, 4, 3, 1], &[]),
    (8, 92, &[0, 4, 4, 2], &[]),
    (9, 93, &[0, 5, 4, 3], &[]),
    (10, 94, &[0, 5, 4, 3, 1], &[]),
    (11, 95, &[0, 5, 4, 4, 2], &[]),
    (12, 96, &[0, 5, 5, 4, 3], &[]),
    (13, 97, &[0, 5, 5, 4, 3, 1], &[]),
    (14, 98, &[0, 5, 5, 4, 4, 2], &[]),
    (15, 99, &[0, 5, 5, 5, 4, 3], &[]),
    (16, 100, &[0, 5, 5, 5, 4, 3, 1], &[]),
    (17, 101, &[0, 5, 5, 5, 4, 4, 2], &[]),
    (18, 102, &[0, 5, 5, 5, 5, 4, 3], &[]),
    (19, 103, &[0, 5, 5, 5, 5, 5, 4], &[]),
    (20, 104, &[0, 5, 5, 5, 5, 5, 5], &[]),
];
/// `oa_classes.lst:118-137`.
const PSYCHIC_ROWS: &[Row] = &[
    (1, 118, &[0, 3], &[4, 2]),
    (2, 119, &[0, 4], &[5, 2]),
    (3, 120, &[0, 5], &[5, 3]),
    (4, 121, &[0, 6, 3], &[6, 3, 1]),
    (5, 122, &[0, 6, 4], &[6, 4, 2]),
    (6, 123, &[0, 6, 5, 3], &[7, 4, 2, 1]),
    (7, 124, &[0, 6, 6, 4], &[7, 5, 3, 2]),
    (8, 125, &[0, 6, 6, 5, 3], &[8, 5, 3, 2, 1]),
    (9, 126, &[0, 6, 6, 6, 4], &[8, 5, 4, 3, 2]),
    (10, 127, &[0, 6, 6, 6, 5, 3], &[9, 5, 4, 3, 2, 1]),
    (11, 128, &[0, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 3, 2]),
    (12, 129, &[0, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 3, 2, 1]),
    (13, 130, &[0, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 3, 2]),
    (14, 131, &[0, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 3, 2, 1]),
    (15, 132, &[0, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 2]),
    (16, 133, &[0, 6, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 4, 3, 2, 1]),
    (17, 134, &[0, 6, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 3, 2]),
    (18, 135, &[0, 6, 6, 6, 6, 6, 6, 6, 5, 3], &[9, 5, 5, 4, 4, 4, 3, 3, 2, 1]),
    (19, 136, &[0, 6, 6, 6, 6, 6, 6, 6, 6, 4], &[9, 5, 5, 4, 4, 4, 3, 3, 3, 2]),
    (20, 137, &[0, 6, 6, 6, 6, 6, 6, 6, 6, 6], &[9, 5, 5, 4, 4, 4, 3, 3, 3, 3]),
];
/// `oa_classes.lst:195-214`.
const PSYCHIC_DETECTIVE_ROWS: &[Row] = &[
    (1, 195, &[0, 1], &[4, 2]),
    (2, 196, &[0, 2], &[5, 3]),
    (3, 197, &[0, 3], &[6, 4]),
    (4, 198, &[0, 3, 1], &[6, 4, 2]),
    (5, 199, &[0, 4, 2], &[6, 4, 3]),
    (6, 200, &[0, 4, 3], &[6, 4, 4]),
    (7, 201, &[0, 4, 3, 1], &[6, 5, 4, 2]),
    (8, 202, &[0, 4, 4, 2], &[6, 5, 4, 3]),
    (9, 203, &[0, 5, 4, 3], &[6, 5, 4, 4]),
    (10, 204, &[0, 5, 4, 3, 1], &[6, 5, 5, 4, 2]),
    (11, 205, &[0, 5, 4, 4, 2], &[6, 6, 5, 4, 3]),
    (12, 206, &[0, 5, 5, 4, 3], &[6, 6, 5, 4, 4]),
    (13, 207, &[0, 5, 5, 4, 3, 1], &[6, 6, 5, 5, 4, 2]),
    (14, 208, &[0, 5, 5, 4, 4, 2], &[6, 6, 6, 5, 4, 3]),
    (15, 209, &[0, 5, 5, 5, 4, 3], &[6, 6, 6, 5, 4, 4]),
    (16, 210, &[0, 5, 5, 5, 4, 3, 1], &[6, 6, 6, 5, 5, 4, 2]),
    (17, 211, &[0, 5, 5, 5, 4, 4, 2], &[6, 6, 6, 6, 5, 4, 3]),
    (18, 212, &[0, 5, 5, 5, 5, 4, 3], &[6, 6, 6, 6, 5, 4, 4]),
    (19, 213, &[0, 5, 5, 5, 5, 5, 4], &[6, 6, 6, 6, 5, 5, 4]),
    (20, 214, &[0, 5, 5, 5, 5, 5, 5], &[6, 6, 6, 6, 6, 5, 5]),
];
/// `oa_classes.lst:151-170`.
const SPIRITUALIST_ROWS: &[Row] = &[
    (1, 151, &[0, 1], &[4, 2]),
    (2, 152, &[0, 2], &[5, 3]),
    (3, 153, &[0, 3], &[6, 4]),
    (4, 154, &[0, 3, 1], &[6, 4, 2]),
    (5, 155, &[0, 4, 2], &[6, 4, 3]),
    (6, 156, &[0, 4, 3], &[6, 4, 4]),
    (7, 157, &[0, 4, 3, 1], &[6, 5, 4, 2]),
    (8, 158, &[0, 4, 4, 2], &[6, 5, 4, 3]),
    (9, 159, &[0, 5, 4, 3], &[6, 5, 4, 4]),
    (10, 160, &[0, 5, 4, 3, 1], &[6, 5, 5, 4, 2]),
    (11, 161, &[0, 5, 4, 4, 2], &[6, 6, 5, 4, 3]),
    (12, 162, &[0, 5, 5, 4, 3], &[6, 6, 5, 4, 4]),
    (13, 163, &[0, 5, 5, 4, 3, 1], &[6, 6, 5, 5, 4, 2]),
    (14, 164, &[0, 5, 5, 4, 4, 2], &[6, 6, 6, 5, 4, 3]),
    (15, 165, &[0, 5, 5, 5, 4, 3], &[6, 6, 6, 5, 4, 4]),
    (16, 166, &[0, 5, 5, 5, 4, 3, 1], &[6, 6, 6, 5, 5, 4, 2]),
    (17, 167, &[0, 5, 5, 5, 4, 4, 2], &[6, 6, 6, 6, 5, 4, 3]),
    (18, 168, &[0, 5, 5, 5, 5, 4, 3], &[6, 6, 6, 6, 5, 4, 4]),
    (19, 169, &[0, 5, 5, 5, 5, 5, 4], &[6, 6, 6, 6, 5, 5, 4]),
    (20, 170, &[0, 5, 5, 5, 5, 5, 5], &[6, 6, 6, 6, 6, 5, 5]),
];
/// `ui_classes.lst:47-66`.
const VCABALIST_ROWS: &[Row] = &[
    (1, 47, &[3, 1], &[]),
    (2, 48, &[4, 2], &[]),
    (3, 49, &[4, 3], &[]),
    (4, 50, &[4, 3, 1], &[]),
    (5, 51, &[4, 4, 2], &[]),
    (6, 52, &[5, 4, 3], &[]),
    (7, 53, &[5, 4, 3, 1], &[]),
    (8, 54, &[5, 4, 4, 2], &[]),
    (9, 55, &[5, 5, 4, 3], &[]),
    (10, 56, &[5, 5, 4, 3, 1], &[]),
    (11, 57, &[5, 5, 4, 4, 2], &[]),
    (12, 58, &[5, 5, 5, 4, 3], &[]),
    (13, 59, &[5, 5, 5, 4, 3, 1], &[]),
    (14, 60, &[5, 5, 5, 4, 4, 2], &[]),
    (15, 61, &[5, 5, 5, 5, 4, 3], &[]),
    (16, 62, &[5, 5, 5, 5, 4, 3, 1], &[]),
    (17, 63, &[5, 5, 5, 5, 4, 4, 2], &[]),
    (18, 64, &[5, 5, 5, 5, 5, 4, 3], &[]),
    (19, 65, &[5, 5, 5, 5, 5, 5, 4], &[]),
    (20, 66, &[5, 5, 5, 5, 5, 5, 5], &[]),
];
/// `ui_classes.lst:20-39`.
const VWARLOCK_ROWS: &[Row] = &[
    (1, 20, &[3, 1], &[]),
    (2, 21, &[4, 2], &[]),
    (3, 22, &[4, 3], &[]),
    (4, 23, &[4, 3, 1], &[]),
    (5, 24, &[4, 4, 2], &[]),
    (6, 25, &[5, 4, 3], &[]),
    (7, 26, &[5, 4, 3, 1], &[]),
    (8, 27, &[5, 4, 4, 2], &[]),
    (9, 28, &[5, 5, 4, 3], &[]),
    (10, 29, &[5, 5, 4, 3, 1], &[]),
    (11, 30, &[5, 5, 4, 4, 2], &[]),
    (12, 31, &[5, 5, 5, 4, 3], &[]),
    (13, 32, &[5, 5, 5, 4, 3, 1], &[]),
    (14, 33, &[5, 5, 5, 4, 4, 2], &[]),
    (15, 34, &[5, 5, 5, 5, 4, 3], &[]),
    (16, 35, &[5, 5, 5, 5, 4, 3, 1], &[]),
    (17, 36, &[5, 5, 5, 5, 4, 4, 2], &[]),
    (18, 37, &[5, 5, 5, 5, 5, 4, 3], &[]),
    (19, 38, &[5, 5, 5, 5, 5, 5, 4], &[]),
    (20, 39, &[5, 5, 5, 5, 5, 5, 5], &[]),
];
/// `um_classes.lst:15-34`.
const MAGUS_ROWS: &[Row] = &[
    (1, 15, &[3, 1], &[]),
    (2, 16, &[4, 2], &[]),
    (3, 17, &[4, 3], &[]),
    (4, 18, &[4, 3, 1], &[]),
    (5, 19, &[4, 4, 2], &[]),
    (6, 20, &[5, 4, 3], &[]),
    (7, 21, &[5, 4, 3, 1], &[]),
    (8, 22, &[5, 4, 4, 2], &[]),
    (9, 23, &[5, 5, 4, 3], &[]),
    (10, 24, &[5, 5, 4, 3, 1], &[]),
    (11, 25, &[5, 5, 4, 4, 2], &[]),
    (12, 26, &[5, 5, 5, 4, 3], &[]),
    (13, 27, &[5, 5, 5, 4, 3, 1], &[]),
    (14, 28, &[5, 5, 5, 4, 4, 2], &[]),
    (15, 29, &[5, 5, 5, 5, 4, 3], &[]),
    (16, 30, &[5, 5, 5, 5, 4, 3, 1], &[]),
    (17, 31, &[5, 5, 5, 5, 4, 4, 2], &[]),
    (18, 32, &[5, 5, 5, 5, 5, 4, 3], &[]),
    (19, 33, &[5, 5, 5, 5, 5, 5, 4], &[]),
    (20, 34, &[5, 5, 5, 5, 5, 5, 5], &[]),
];

#[cfg(test)]
mod known_count_tests {
    use super::{diagnose_tabled_caster_known_counts, tabled_spells_known};
    use crate::rules_core::character_input::{load_character_input_fixture, AcquisitionMode, CharacterClassLevel, SelectedChoice, SpellSelection};
    use crate::rules_core::pilot_compute::GRANTED_SPELLS_KNOWN_CHOICE_ID;
    use crate::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;

    /// Each of the ten, at the class level its table first opens 1st-level spells: knowing one more
    /// 1st-level spell of its list than the table allows is refused, and a `spells_known` grant of
    /// one lifts it.
    #[test]
    fn a_tabled_caster_knowing_one_spell_past_its_table_is_refused_and_a_spells_known_grant_lifts_it() {
        for (slug, level) in [
            ("summoner", 1), ("guardian_naga", 12), ("sorcerer_cleric_arcane", 1), ("spirit_naga", 10), ("medium", 4),
            ("mesmerist", 1), ("occultist", 1), ("psychic", 1), ("psychic_detective", 1), ("spiritualist", 1),
        ] {
            let class_id = format!("class:{slug}");
            let cap = tabled_spells_known(&class_id, level).and_then(|table| table.get(1).copied().flatten()).unwrap_or_else(|| panic!("{slug}: a 1st-level count at {level}"));
            let list = class_spell_list_entries(&class_id).unwrap_or_else(|| panic!("{slug}: a spell list"));
            let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
                .character_input
                .expect("the fixture loads");
            input.chosen.class_levels = vec![CharacterClassLevel { class_id: class_id.clone(), level }];
            input.chosen.spells_selected = list
                .iter()
                .filter(|(_, spell_level)| *spell_level == 1)
                .take(usize::try_from(cap).unwrap() + 1)
                .map(|(spell, _)| SpellSelection { spell_id: (*spell).to_owned(), source_class_id: class_id.clone(), acquisition_mode: AcquisitionMode::Known })
                .collect();
            let mut diagnostics = Vec::new();
            diagnose_tabled_caster_known_counts(&input, &mut diagnostics);
            assert!(diagnostics.len() == 1 && diagnostics[0].message.contains("over-known") && diagnostics[0].claim_blocking, "{slug}: {diagnostics:?}");

            input.chosen.selected_choices.push(SelectedChoice { choice_set_id: GRANTED_SPELLS_KNOWN_CHOICE_ID.to_owned(), selection_id: format!("{class_id}:1:1") });
            let mut diagnostics = Vec::new();
            diagnose_tabled_caster_known_counts(&input, &mut diagnostics);
            assert!(diagnostics.is_empty(), "{slug}: the grant lifts it: {diagnostics:?}");
        }
    }

    /// An Investigator 1 holding the Psychic Detective archetype casts as a psychic detective of its
    /// Investigator level (the archetype applies `TEMPLATE:Psychic Detective`, whose
    /// `BONUS:PCLEVEL|Psychic Detective|classlevel("Investigator")` is `oa_templates.lst:10`): a third
    /// 1st-level spell past the table's two is refused, and a `spells_known` grant of one lifts it.
    /// Without the archetype the Investigator has no psychic detective count to police.
    #[test]
    fn an_investigator_with_the_psychic_detective_archetype_is_held_to_the_psychic_detective_known_count() {
        let class_id = "class:psychic_detective";
        let list = class_spell_list_entries(class_id).expect("a spell list");
        let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("the fixture loads");
        input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:investigator".to_owned(), level: 1 }];
        input.chosen.spells_selected = list
            .iter()
            .filter(|(_, spell_level)| *spell_level == 1)
            .take(3)
            .map(|(spell, _)| SpellSelection { spell_id: (*spell).to_owned(), source_class_id: class_id.to_owned(), acquisition_mode: AcquisitionMode::Known })
            .collect();
        let mut diagnostics = Vec::new();
        diagnose_tabled_caster_known_counts(&input, &mut diagnostics);
        assert!(diagnostics.is_empty(), "no archetype, no psychic detective count: {diagnostics:?}");

        input.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: crate::rules_core::archetype_resolver::ARCHETYPE_CHOICE_ID.to_owned(),
            selection_id: "occult_adventures:class_feature:investigator_archetype_psychic_detective".to_owned(),
        });
        let mut diagnostics = Vec::new();
        diagnose_tabled_caster_known_counts(&input, &mut diagnostics);
        assert!(
            diagnostics.len() == 1 && diagnostics[0].message.contains("3 distinct spells known but only 2 slots") && diagnostics[0].message.contains("Psychic Detective level 1"),
            "the archetype holds the Investigator to the Psychic Detective table: {diagnostics:?}"
        );

        input.chosen.selected_choices.push(SelectedChoice { choice_set_id: GRANTED_SPELLS_KNOWN_CHOICE_ID.to_owned(), selection_id: format!("{class_id}:1:1") });
        let mut diagnostics = Vec::new();
        diagnose_tabled_caster_known_counts(&input, &mut diagnostics);
        assert!(diagnostics.is_empty(), "the grant lifts it: {diagnostics:?}");
    }
}

#[cfg(test)]
mod granted_class_spell_rows_tests {
    use crate::rules_core::character_input::{load_character_input_fixture, AcquisitionMode, CharacterClassLevel, SelectedChoice, SpellSelection};
    use crate::rules_core::pilot_compute::build_pilot_headless_receipt;
    use crate::rules_core::rules_catalog::apg::alchemist_spell_list::ALCHEMIST_SPELL_LIST;

    /// An Investigator holding the Psychic Detective archetype at Investigator levels 1 and 4: the
    /// engine's per-day and spells-known rows are the Psychic Detective table's
    /// (`oa_classes.lst:195` and `:198`), and with a 1st-level extract recorded and prepared it has no
    /// extract-per-day row, because the template's `BONUS:SPELLCAST|CLASS=Investigator;LEVEL=n|-10`
    /// (`oa_templates.lst:10`) takes every extract. The same Investigator without the archetype has the
    /// extract row and no Psychic Detective row.
    #[test]
    fn an_investigator_with_the_psychic_detective_archetype_has_psychic_detective_spell_rows_and_no_extract_rows() {
        let extract = ALCHEMIST_SPELL_LIST.iter().find(|(_, level)| *level == 1).expect("a 1st-level extract").0;
        for (level, base_per_day, known) in [(1u8, &[(1usize, 1i16)][..], &[4i16, 2][..]), (4, &[(1, 3), (2, 1)][..], &[6, 4, 2][..])] {
            let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
                .character_input
                .expect("the fixture loads");
            input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:investigator".to_owned(), level }];
            input.chosen.spells_selected = [AcquisitionMode::Known, AcquisitionMode::Prepared]
                .into_iter()
                .map(|acquisition_mode| SpellSelection { spell_id: extract.to_owned(), source_class_id: "class:investigator".to_owned(), acquisition_mode })
                .collect();
            let rows = |input: &_| build_pilot_headless_receipt(input).computation.explanations;
            let extract_rows = |rows: &[crate::rules_core::pilot_compute::ComputationExplanation]| rows.iter().filter(|row| row.id.starts_with("class_spell.acg.investigator.") && row.id.contains("extracts_per_day")).count();

            let plain = rows(&input);
            assert!(extract_rows(&plain) > 0, "level {level}: without the archetype the Investigator has its extract rows");
            assert!(!plain.iter().any(|row| row.id.contains(".psychic_detective.")), "level {level}: no archetype, no Psychic Detective row");

            input.chosen.selected_choices.push(SelectedChoice {
                choice_set_id: crate::rules_core::archetype_resolver::ARCHETYPE_CHOICE_ID.to_owned(),
                selection_id: "occult_adventures:class_feature:investigator_archetype_psychic_detective".to_owned(),
            });
            let rows = rows(&input);
            let value = |id: String| rows.iter().find(|row| row.id == id).map(|row| row.value).unwrap_or_else(|| panic!("level {level}: the engine row {id}"));
            for (spell_level, base) in base_per_day {
                assert_eq!(value(format!("class_spell.oa.psychic_detective.base_spells_per_day.spell_level_{spell_level}")), *base, "level {level}, spell level {spell_level}: the table's per day");
                value(format!("class_spell.oa.psychic_detective.total_spells_per_day.spell_level_{spell_level}"));
            }
            for (spell_level, count) in known.iter().enumerate() {
                assert_eq!(value(format!("class_spell.oa.psychic_detective.spells_known.spell_level_{spell_level}")), *count, "level {level}, spell level {spell_level}: the table's known");
            }
            assert_eq!(extract_rows(&rows), 0, "level {level}: the template takes every extract: {:?}", rows.iter().filter(|row| row.id.contains("extracts_per_day")).map(|row| &row.id).collect::<Vec<_>>());
        }
    }

    /// The package's other archetype rules that give levels in a tabled caster (the Vigilante's Zealot,
    /// Warlock and Cabalist, `BONUS:PCLEVEL|<class>|VigilanteLVL-1`, `ui_abilities_class.lst:970-975`):
    /// a Vigilante 4 with the archetype has the class's per-day rows at that class's level 3, and a
    /// Zealot its Inquisitor spells-known row; a Vigilante 1 (class level 0) has none.
    #[test]
    fn a_vigilante_with_a_casting_archetype_has_the_granted_class_spell_rows() {
        for (archetype, prefix, known) in [
            ("vigilante_archetype_zealot", "class_spell.apg.inquisitor", Some(4)),
            ("vigilante_archetype_warlock", "class_spell.ui.vwarlock", None),
            ("vigilante_archetype_cabalist", "class_spell.ui.vcabalist", None),
        ] {
            for level in [1u8, 4] {
                let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
                    .character_input
                    .expect("the fixture loads");
                input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:vigilante".to_owned(), level }];
                input.chosen.selected_choices.push(SelectedChoice {
                    choice_set_id: crate::rules_core::archetype_resolver::ARCHETYPE_CHOICE_ID.to_owned(),
                    selection_id: format!("ultimate_intrigue:class_feature:{archetype}"),
                });
                let rows = build_pilot_headless_receipt(&input).computation.explanations;
                let value = |what: &str| rows.iter().find(|row| row.id == format!("{prefix}.{what}.spell_level_1")).map(|row| row.value);
                if level == 1 {
                    assert!(!rows.iter().any(|row| row.id.starts_with(prefix)), "{archetype} at Vigilante 1: class level 0, no row");
                    continue;
                }
                assert_eq!(value("base_spells_per_day"), Some(3), "{archetype} at Vigilante 4: the table's per day at class level 3");
                assert_eq!(value("spells_known"), known, "{archetype} at Vigilante 4: spells known");
            }
        }
    }

    /// A Couatl, holding only its racial hit dice (Couatl Outsider 12), casts as a Sorcerer/Cleric
    /// (Arcane) of the level its race grants: `BONUS:PCLEVEL|Sorcerer/Cleric (Arcane)|8` and the one
    /// level its `ADD:SPELLCASTER|Sorcerer/Cleric (Arcane)` adds (`b1_races.lst:74`), the printed
    /// 9th-level caster. The engine's per-day and known rows are that table's row 9
    /// (`ce_classes_race.lst:147`), and a sixth 1st-level spell known past the row's five is refused.
    #[test]
    fn a_couatl_is_a_tabled_caster_of_the_level_its_race_grants() {
        use super::diagnose_tabled_caster_known_counts;
        use crate::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;
        const PREFIX: &str = "class_spell.ce.sorcerer_cleric_arcane";
        let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("the fixture loads");
        input.chosen.race_id = "race:couatl".to_owned();
        input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:couatl_outsider".to_owned(), level: 12 }];
        let rows = build_pilot_headless_receipt(&input).computation.explanations;
        let value = |what: &str, spell_level: usize| rows.iter().find(|row| row.id == format!("{PREFIX}.{what}.spell_level_{spell_level}")).map(|row| row.value);
        for (spell_level, (base, known)) in [6, 6, 6, 6, 4].into_iter().zip([8, 5, 4, 3, 2]).enumerate() {
            assert_eq!(value("base_spells_per_day", spell_level), Some(base), "spell level {spell_level}: the table's per day at level 9");
            assert_eq!(value("spells_known", spell_level), Some(known), "spell level {spell_level}: the table's known at level 9");
        }

        let class_id = "class:sorcerer_cleric_arcane";
        input.chosen.spells_selected = class_spell_list_entries(class_id)
            .expect("a spell list")
            .iter()
            .filter(|(_, spell_level)| *spell_level == 1)
            .take(6)
            .map(|(spell, _)| SpellSelection { spell_id: (*spell).to_owned(), source_class_id: class_id.to_owned(), acquisition_mode: AcquisitionMode::Known })
            .collect();
        let mut diagnostics = Vec::new();
        diagnose_tabled_caster_known_counts(&input, &mut diagnostics);
        assert!(
            diagnostics.len() == 1 && diagnostics[0].message.contains("6 distinct spells known but only 5 slots") && diagnostics[0].message.contains("level 9"),
            "the race's grant holds the Couatl to the table's count: {diagnostics:?}"
        );
    }

    /// A class the race grants casting levels in has the casting block a held class has: its class
    /// level and caster level are the granted level (PCGen's `PCLEVEL`, the couatl's 9), its
    /// concentration that plus Charisma's modifier, and a save DC at each spell level it casts.
    #[test]
    fn a_granted_casting_class_has_its_level_caster_level_concentration_and_save_dcs() {
        const PREFIX: &str = "class_chassis.sorcerer_cleric_arcane";
        let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("the fixture loads");
        input.chosen.race_id = "race:couatl".to_owned();
        input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:couatl_outsider".to_owned(), level: 12 }];
        input.chosen.ability_scores.charisma = 16;
        let rows = build_pilot_headless_receipt(&input).computation.explanations;
        let value = |id: String| rows.iter().find(|row| row.id == id).map(|row| row.value);
        assert_eq!(value(format!("{PREFIX}.class_level")), Some(9));
        assert_eq!(value(format!("{PREFIX}.caster_level")), Some(9));
        assert_eq!(value(format!("{PREFIX}.concentration")), Some(9 + 3));
        assert_eq!((0..=4).map(|level| value(format!("{PREFIX}.spell_save_dc.spell_level_{level}"))).collect::<Vec<_>>(), [13, 14, 15, 16, 17].map(Some));
        assert_eq!(value(format!("{PREFIX}.spell_save_dc.spell_level_5")), None, "no DC at a spell level the 9th-level table does not cast");
    }

    /// A creature race with no Create record carries its record's own ability adjustments
    /// (`b1_races.lst:74`, the couatl: `BONUS:STAT|STR|...`), read from the converted record.
    #[test]
    fn a_creature_races_record_gives_its_ability_adjustments() {
        use super::creature_ability_adjustments;
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("the package");
        let id = package.find("monster", "couatl").expect("the couatl's record");
        let mut stated = [0i16; 6];
        for (rule_id, rule) in package.rules.iter().filter(|(rule_id, _)| rule_id.split('#').next() == Some(id.as_str())) {
            use crate::rules_core::sheet_rule::{Ability, BonusTarget, Expr, SheetValue};
            if let (Some(BonusTarget::Ability(ability)), SheetValue::Number(Expr::Const(n))) = (&rule.target, &rule.value) {
                let at = [Ability::Str, Ability::Dex, Ability::Con, Ability::Int, Ability::Wis, Ability::Cha].iter().position(|a| a == ability).unwrap();
                stated[at] += i16::try_from(*n).unwrap_or_else(|_| panic!("{rule_id}"));
            }
        }
        assert_ne!(stated, [0; 6], "the couatl's record states adjustments");
        let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("the fixture loads");
        input.chosen.race_id = "race:couatl".to_owned();
        input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:couatl_outsider".to_owned(), level: 12 }];
        assert_eq!(creature_ability_adjustments(&input), stated);
        input.chosen.race_id = "race:human".to_owned();
        assert_eq!(creature_ability_adjustments(&input), [0; 6], "a Create race's adjustments are its chassis's");
    }
}


/// Where a converted class table departs from the hand table at one class level: one line per spell
/// level whose numbers differ. A column one side leaves out and the other states as 0 is not a
/// departure (no spell either way).
#[cfg(test)]
fn table_departures(slug: &str, level: u8, what: &str, hand: &[Option<i16>], converted: &[Option<i16>]) -> Vec<String> {
    (0..hand.len().max(converted.len()))
        .filter_map(|index| {
            let read = |table: &[Option<i16>]| table.get(index).copied().flatten().unwrap_or(0);
            (read(hand) != read(converted)).then(|| format!("{slug} {level}, spell level {index}, {what}: hand {} converted {}", read(hand), read(converted)))
        })
        .collect()
}

/// A proof and not a swap: where the converter lowers a class's `CAST:` and `KNOWN:` level lines
/// onto its class record, the converted table equals the engine's hand table
/// at every class level 1-20, for every class that has both. The hand tables stay the source.
#[cfg(test)]
mod converted_table_proof_tests {
    use super::{base_spells_per_day_table, converted_class_table, table_departures};
    use crate::rules_core::character_input::{load_character_input_fixture, CharacterClassLevel};
    use crate::rules_core::pilot_compute::spells_known_table;
    use crate::rules_core::sheet_rule::{split_rule_id, BonusTarget};

    #[test]
    fn a_departure_is_named_and_a_column_left_out_is_no_spell() {
        assert!(table_departures("x", 1, "known", &[Some(3), Some(1)], &[Some(3), Some(1), None]).is_empty());
        assert!(table_departures("x", 1, "per day", &[Some(0), Some(1)], &[None, Some(1)]).is_empty());
        assert_eq!(table_departures("x", 4, "per day", &[Some(4), Some(2)], &[Some(4), Some(3)]), vec!["x 4, spell level 1, per day: hand 2 converted 3"]);
    }

    #[test]
    fn every_class_with_a_converted_cast_or_known_table_equals_its_hand_table() {
        let Ok(package) = crate::rules_core::sheet_rule_package::package() else { panic!("the rule package loads") };
        let classes: std::collections::BTreeSet<String> = package
            .rules
            .iter()
            .filter_map(|(id, rule)| {
                let (_, kind, record) = split_rule_id(id);
                let on_itself = matches!(&rule.target, Some(BonusTarget::SpellCell { class, .. } | BonusTarget::SpellsKnown { class, .. }) if class == record);
                (kind == "class" && on_itself).then(|| record.to_owned())
            })
            .collect();
        let mut compared = 0;
        let mut departures = Vec::new();
        for slug in &classes {
            let class_id = format!("class:{slug}");
            for level in 1..=20u8 {
                let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
                    .character_input
                    .expect("the fixture loads");
                input.chosen.class_levels = vec![CharacterClassLevel { class_id: class_id.clone(), level }];
                let (per_day, known) = converted_class_table(&input, &class_id);
                if let Some(hand) = base_spells_per_day_table(&class_id, level).filter(|_| per_day.iter().any(Option::is_some)) {
                    compared += 1;
                    departures.extend(table_departures(slug, level, "per day", &hand, &per_day));
                }
                if let Some(hand) = spells_known_table(&class_id, level).filter(|_| known.iter().any(Option::is_some)) {
                    compared += 1;
                    departures.extend(table_departures(slug, level, "known", &hand, &known));
                }
            }
        }
        // Before the converter lowers the Pack A tables, no class record states one: 0 compared.
        eprintln!("{} class records state a table; {compared} class-level tables compared with the hand tables", classes.len());
        assert!(departures.is_empty(), "{} departures:\n{}", departures.len(), departures.join("\n"));
    }
}

#[cfg(test)]
pub(in crate::rules_core::pilot_compute) mod spell_cell_bonus_tests {
    use super::{converted_class_table, spell_cell_bonuses};
    use crate::rules_core::character_input::{load_character_input_fixture, CharacterClassLevel};

    /// A plain Investigator 4: the converted class record holds its own per-day table as
    /// `SpellCell` rules (`<class record>#spells_per_day_<n>`). That table is read by
    /// `converted_class_table`, so it is not a bonus: with no other record moving a column every
    /// bonus is 0, and the extracts per day are not doubled.
    #[test]
    fn the_class_records_own_table_is_not_a_spell_cell_bonus() {
        let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("the fixture loads");
        input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:investigator".to_owned(), level: 4 }];
        let (per_day, _) = converted_class_table(&input, "class:investigator");
        assert!(per_day.iter().any(Option::is_some), "the converted record states the Investigator table: {per_day:?}");
        assert_eq!(spell_cell_bonuses(&input, "investigator"), [0; 10]);
    }

    /// A converted class row holds only where its own gate passes: `bard#spells_per_day_2` and
    /// `bard#spells_known_2` apply from Bard 4, so a Bard 1 has no 2nd-level column and a Bard 4 has one.
    #[test]
    fn a_converted_class_row_counts_only_where_its_gate_passes() {
        let bard = |level: u8| {
            let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
                .character_input
                .expect("the fixture loads");
            input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:bard".to_owned(), level }];
            converted_class_table(&input, "class:bard")
        };
        let (per_day, known) = bard(1);
        assert_eq!((per_day[1], per_day[2]), (Some(1), None), "Bard 1 per day: {per_day:?}");
        assert_eq!((known[1], known[2]), (Some(2), None), "Bard 1 known: {known:?}");
        let (per_day, known) = bard(4);
        assert_eq!((per_day[2], known[2]), (Some(1), Some(2)), "Bard 4: per day {per_day:?}, known {known:?}");
    }

    /// A class feature the class grants that adds spells known to the class is part of its known
    /// table: Vitalist Knacks (`up_abilities_class.lst:954`, `BONUS:SPELLKNOWN|CLASS=Vitalist;LEVEL=0|2`)
    /// gives a Vitalist two 0-level powers known, where the class record's `KNOWN:` column says 0.
    #[test]
    fn a_class_feature_of_the_class_adds_to_its_known_table() {
        let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("the fixture loads");
        input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:vitalist".to_owned(), level: 3 }];
        let (_, known) = converted_class_table(&input, "class:vitalist");
        assert_eq!(known[0], Some(2), "Vitalist 3 known: {known:?}");
    }

    /// One rule record as a converted package holds it, for a hand-made package.
    pub(in crate::rules_core::pilot_compute) fn record(json: serde_json::Value) -> crate::rules_core::sheet_rule::SheetRule {
        let mut rule = serde_json::json!({
            "label": "", "value": "Text", "applies": "Always", "print": true, "pool": "", "subject": "Character", "repeatable": false,
            "provenance": {"book": "testbook", "kind": "", "closure_rows": [], "oracle_pin": "", "converter_version": ""}
        });
        rule.as_object_mut().expect("an object").extend(json.as_object().expect("an object").clone());
        serde_json::from_value(rule).expect("a sheet rule")
    }

    /// A race record states 4 Oracle casting levels, and so does the racial-traits row it grants:
    /// one grant said twice, so 4 levels, not 8. A second row the race grants with its own 1 level
    /// (PCGen's `ADD:SPELLCASTER`, the couatl's shape) still adds: 5.
    #[test]
    fn a_casting_grant_restated_by_the_row_a_race_grants_counts_once() {
        use crate::rules_core::sheet_rule::SheetRulePackage;
        let levels = serde_json::json!({"Number": {"Const": 4}});
        let mut package = SheetRulePackage::new();
        package.insert_rule(record(serde_json::json!({"id": "testbook:race:testling", "value": levels, "target": {"SpellcastingLevels": "oracle"}})));
        package.insert_rule(record(serde_json::json!({
            "id": "testbook:internal_flag:racial_traits_testling", "value": levels, "target": {"SpellcastingLevels": "oracle"},
            "granted_by": [{"by": {"Rule": "testbook:race:testling"}, "when": "Always"}]
        })));
        package.finish();
        let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("the fixture loads");
        input.chosen.race_id = "race:testling".to_owned();
        let granted = super::granted_casting_levels_in(&package, &input);
        assert_eq!(granted, vec![CharacterClassLevel { class_id: "class:oracle".to_owned(), level: 4 }]);

        package.insert_rule(record(serde_json::json!({
            "id": "testbook:internal_flag:racial_traits_testling#bonus2", "value": {"Number": {"Const": 1}}, "target": {"SpellcastingLevels": "oracle"},
            "granted_by": [{"by": {"Rule": "testbook:race:testling"}, "when": "Always"}]
        })));
        package.finish();
        assert_eq!(super::granted_casting_levels_in(&package, &input)[0].level, 5, "a row with its own number adds");
    }

    /// The Sorcerer's base per-day table is reachable here (it was inline in the Sorcerer's own
    /// code), so a sorcerer the Sorcerer's hand emitter does not take (a non-Human, a multiclass)
    /// gets its per-day rows from the one casting block. Sorcerer 4: three 1st, no 2nd; 18: 9th opens.
    #[test]
    fn the_sorcerer_base_per_day_table_is_reachable() {
        let table = super::base_spells_per_day_table("class:sorcerer", 4).expect("the Sorcerer has a table");
        assert_eq!(table[..3], [None, Some(6), Some(3)]);
        assert_eq!(table[3], None);
        let table = super::base_spells_per_day_table("class:sorcerer", 18).expect("the Sorcerer has a table");
        assert_eq!(table[9], Some(3));
    }
}
