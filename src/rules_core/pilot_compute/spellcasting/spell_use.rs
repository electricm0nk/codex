//! Per-spell rows: for every spell the character holds a use of -- a
//! spell recorded under a class, a racial spell-like ability, a spell a worn item casts -- its caster
//! level, its save DC when the spell allows a save, and its uses with their time unit, under
//! `spell_use.<kind>.<source>.<spell level>.<spell>.<field>` (`<kind>`: `class`, `race`, `item`).


use super::casting_key;
use crate::rules_core::character_input::{AcquisitionMode, CharacterInput};
use crate::rules_core::feat_identity::fold;
use crate::rules_core::pilot_compute::{AbilityModifiers, ComputationExplanation};
use crate::rules_core::sheet_rule::{
    held_set, id_slug, render_held_unprinted, render_sheet, slug, split_rule_id, BonusTarget, CharacterFacts, HeldSeed, HeldSet, ProseFamily, ProsePiece, SheetLineValue, SheetRulePackage, SheetValue,
    ValueRole,
};

/// Pushes the per-spell rows of every held spell use, after the casting blocks (it reads their
/// caster levels). A row already present is not pushed twice.
pub(in crate::rules_core::pilot_compute) fn explain_spell_uses(
    input: &CharacterInput,
    ability_modifiers: &AbilityModifiers,
    explanations: &mut Vec<ComputationExplanation>,
) {
    let Ok(package) = crate::rules_core::sheet_rule_package::package() else { return };
    explain_class_spells(input, ability_modifiers, package, explanations);
    explain_held_spell_lines(input, package, explanations);
    explain_class_known_spell_lines(input, package, explanations);
    explain_unchained_summon_monster(explanations);
}

/// A class's automatically known spell (`KNOWNSPELLS`, converted to the class record's held
/// `#known_spell_<spell>` line, a spells-known bonus at the spell's level): its caster level is the
/// class's. A known spell has no uses number of its own.
fn explain_class_known_spell_lines(input: &CharacterInput, package: &SheetRulePackage, explanations: &mut Vec<ComputationExplanation>) {
    let facts = CharacterFacts::from_record(input);
    let seed = HeldSeed::from_record(input);
    for line in render_sheet(package, &seed, &facts).into_iter().chain(render_held_unprinted(package, &seed, &facts)) {
        let Some((_, spell)) = line.id.split_once("#known_spell_") else { continue };
        let (_, "class", class) = split_rule_id(&line.id) else { continue };
        let Some(BonusTarget::SpellsKnown { level, .. }) = package.rule(&line.id).and_then(|rule| rule.target.as_ref()) else { continue };
        let Some(caster_level) = explanations.iter().find(|row| casting_key(&row.id).is_some_and(|(c, kind, _)| c == class && kind == "caster_level")).map(|row| row.value) else {
            continue;
        };
        let name = line.label.split_once(": ").map_or(spell, |(_, rest)| rest.split(" (level").next().unwrap_or(rest));
        push(
            explanations,
            format!("spell_use.class.{class}.{level}.{}.caster_level", fold(spell)),
            caster_level,
            format!("{name}: caster level {caster_level}, the {class} caster level (known automatically)"),
        );
    }
}

/// The Unchained Summoner's Summon Monster spell-like ability, from its class rows: the summon
/// monster spell it casts now, at its caster level, its uses per day. Its converted lines are gated
/// on the Summoner's class level, which an Unchained Summoner does not have, so they are not held.
fn explain_unchained_summon_monster(explanations: &mut Vec<ComputationExplanation>) {
    const NUMERALS: [&str; 9] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
    let value_of = |id: &str| explanations.iter().find(|row| row.id == id).map(|row| row.value);
    let feature = "class_feature.pu.unchained_summoner";
    let (Some(level), Some(uses), Some(caster_level)) = (
        value_of(&format!("{feature}.summon_monster_spell_level")),
        value_of(&format!("{feature}.summon_monster_uses_per_day")),
        value_of("class_chassis.unchained_summoner.caster_level"),
    ) else {
        return;
    };
    let Some(numeral) = usize::try_from(level).ok().and_then(|level| NUMERALS.get(level.checked_sub(1)?)) else { return };
    let name = format!("Summon Monster {numeral}");
    let prefix = format!("spell_use.class.unchained_summoner.0.{}", fold(&name));
    push(explanations, format!("{prefix}.caster_level"), caster_level, format!("{name}: caster level {caster_level}, the Unchained Summoner caster level"));
    push(explanations, format!("{prefix}.times"), uses, format!("{name}: {uses} uses per day, 3 + the Charisma modifier"));
    push(explanations, format!("{prefix}.time_unit"), 0, format!("Day: {name}"));
}

fn push(explanations: &mut Vec<ComputationExplanation>, id: String, value: i16, detail: String) {
    if !explanations.iter().any(|row| row.id == id) {
        explanations.push(ComputationExplanation { id, value, detail });
    }
}

/// Whether the spell's record states a saving throw other than "None" alone (`Will negates
/// (harmless)` allows one; so do `None and Will negates (object)` and `None, see text`, a save in some
/// use). A spell with no record, or a record with no saving-throw line, is not known to allow one:
/// no DC row.
fn allows_save(package: &SheetRulePackage, spell: &str) -> bool {
    let Some(rule) = package.find("spell", &slug(spell)).and_then(|id| package.rule(id)) else { return false };
    rule.prose.iter().filter(|segment| matches!(&segment.family, ProseFamily::StatBlock(label) if label == "Saving throw")).any(|segment| {
        let text: String = segment.pieces.iter().filter_map(|piece| if let ProsePiece::Text(text) = piece { Some(text.as_str()) } else { None }).collect();
        let text = text.trim();
        !text.is_empty() && !text.eq_ignore_ascii_case("none") && !text.eq_ignore_ascii_case("no")
    })
}

/// A spell recorded under a class: the class's caster level (its casting block) and, when the
/// spell allows a save, 10 + its level on the class's list + the class's casting ability modifier.
/// A prepared spell's times: the slots the character prepared it in (one per recorded preparation).
/// A spell only known has no uses number of its own.
fn explain_class_spells(
    input: &CharacterInput,
    ability_modifiers: &AbilityModifiers,
    package: &SheetRulePackage,
    explanations: &mut Vec<ComputationExplanation>,
) {
    for selection in &input.chosen.spells_selected {
        let class_id = selection.source_class_id.as_str();
        let class = class_id.strip_prefix("class:").unwrap_or(class_id);
        let Some(level) = crate::rules_core::rules_catalog::class_spell_levels::class_spell_level(class_id, &selection.spell_id) else { continue };
        let Some(caster_level) = explanations
            .iter()
            .find(|row| casting_key(&row.id).is_some_and(|(c, kind, _)| c == class && kind == "caster_level"))
            .map(|row| row.value)
        else {
            continue;
        };
        let spell = fold(&selection.spell_id);
        let prefix = format!("spell_use.class.{class}.{level}.{spell}");
        let name = &selection.spell_id;
        push(explanations, format!("{prefix}.caster_level"), caster_level, format!("{name}: caster level {caster_level}, the {class} caster level"));
        if selection.acquisition_mode == AcquisitionMode::Prepared {
            let times = input.chosen.spells_selected.iter().filter(|other| other.acquisition_mode == AcquisitionMode::Prepared && other.source_class_id == selection.source_class_id && other.spell_id == selection.spell_id).count();
            let times = i16::try_from(times).unwrap_or(i16::MAX);
            push(explanations, format!("{prefix}.times"), times, format!("{name}: prepared {times} times"));
        }
        let Some(stat) = super::super::class_casting_tables::casting_stat(class) else { continue };
        if allows_save(package, name) {
            let (stat_name, modifier) = stat.modifier(ability_modifiers);
            let dc = 10 + i16::from(level) + modifier;
            push(explanations, format!("{prefix}.save_dc"), dc, format!("{name}: save DC {dc} = 10 + spell level {level} + {stat_name} modifier {modifier}"));
        }
    }
}

/// A held sheet line that casts a spell -- a racial spell-like ability (pool `spell_like_ability` on
/// a race trait, or a creature race's line on its record or a racial-traits row) or a spell a held item casts (an item record's `spell<n>_<spell>` line) -- with
/// its numbers as the line resolves them: caster level, save DC, uses and their unit. An at-will
/// line has no uses number and the unit "At Will" (a constant one, "Constant"). Spell level 0, as
/// the comparison keys these books.
fn explain_held_spell_lines(input: &CharacterInput, package: &SheetRulePackage, explanations: &mut Vec<ComputationExplanation>) {
    let facts = CharacterFacts::from_record(input);
    let race = id_slug(&input.chosen.race_id);
    // The race's applied traits are seeded as the race resolver names them (the equipment resolver's
    // seed does the same): the race record alone does not grant them.
    let mut seed = HeldSeed::from_record(input);
    seed.race_traits = crate::rules_core::race_resolver::applied_race_trait_keys(
        &input.chosen.race_id,
        &crate::rules_core::pilot_compute::selected_alternate_trait_keys(input),
    );
    let held = held_set(package, &seed, &facts);
    // A creature race's racial-traits rows are internal (not printed); their spell lines are its own.
    let creature_lines = render_held_unprinted(package, &seed, &facts).into_iter().filter(|line| split_rule_id(&line.id).1 == "internal_flag");
    for line in render_sheet(package, &seed, &facts).into_iter().chain(creature_lines) {
        let Some(rule) = package.rule(&line.id) else { continue };
        if !rule.also.iter().any(|(role, _)| *role == ValueRole::CasterLevel) {
            continue;
        }
        let (_, kind, record) = split_rule_id(&line.id);
        let casts = rule.pool == "spell_like_ability" || line.id.contains("#spell");
        let source = match kind {
            // A creature race's: its record's, or a racial-traits row it grants.
            "race_trait" | "monster" | "internal_flag" if casts => format!("race.{race}"),
            "equipment" if casts => format!("item.{record}"),
            "class_feature" | "ability" | "class" if casts => match holding_class(&held, package, &line.id) {
                Some(class) => format!("class.{class}"),
                None => continue,
            },
            _ => continue,
        };
        // A spell line is labelled with the spell's key (`Summoner Summon Monster II`); the spell's
        // own record, named by the line's `#spell<n>_<spell>` suffix, carries its name. A record whose
        // first line is a bonus carries that bonus's qualifier ("Foresight (AC)"): when the words
        // without it are the suffix's spell, they are the name.
        let spell_slug = line.id.split_once("#spell").and_then(|(_, rest)| rest.split_once('_')).map(|(_, spell)| spell);
        let label = spell_slug
            .and_then(|spell| package.find("spell", spell))
            .and_then(|id| package.rule(id))
            .map_or_else(|| line.label.clone(), |rule| rule.label.clone());
        let label = match (spell_slug, label.strip_suffix(')').and_then(|rest| rest.rsplit_once(" ("))) {
            (Some(spell), Some((name, _))) if fold(&label) != fold(spell) && fold(name) == fold(spell) => name.to_owned(),
            _ => label,
        };
        // shortcut: a converted label that repeats its name ("Fly (Fly)", "Heal (Heal)") reads as the
        // name; drop this once the converter writes the plain name.
        let label = match label.strip_suffix(')').and_then(|rest| rest.split_once(" (")) {
            Some((name, again)) if name == again => name.to_owned(),
            _ => label,
        };
        let spell = fold(&label);
        let prefix = format!("spell_use.{source}.0.{spell}");
        let label = &label;
        let mut unit = None;
        for ((role, _), (_, value)) in rule.also.iter().zip(&line.also) {
            let SheetLineValue::Resolved(n) = value else { continue };
            let n = i16::try_from(*n).unwrap_or(i16::MAX);
            match role {
                ValueRole::CasterLevel => push(explanations, format!("{prefix}.caster_level"), n, format!("{label}: caster level {n}")),
                ValueRole::SaveDc => push(explanations, format!("{prefix}.save_dc"), n, format!("{label}: save DC {n}")),
                ValueRole::Uses { period } => {
                    push(explanations, format!("{prefix}.times"), n, format!("{label}: {n} uses per {period}"));
                    unit = Some(capitalized(period));
                }
            }
        }
        // An item that states no DC of its own: CRB "Saving Throws Against Magic Item Powers", 10 + the
        // spell's level + the modifier of the lowest ability score that casts a spell of that level.
        let states_dc = rule.also.iter().any(|(role, _)| *role == ValueRole::SaveDc);
        if kind == "equipment" && !states_dc && allows_save(package, label) && let Some(level) = item_spell_level(label, split_rule_id(&line.id).0) {
            let modifier = level / 2;
            let dc = 10 + level + modifier;
            push(
                explanations,
                format!("{prefix}.save_dc"),
                dc,
                format!("{label}: save DC {dc} = 10 + spell level {level} + {modifier}, the modifier of {}, the lowest score that casts a level-{level} spell", 10 + level),
            );
        }
        let unit = unit.or_else(|| {
            let constant = rule.prose.iter().any(|segment| {
                matches!(segment.family, ProseFamily::Special) && segment.pieces.iter().any(|piece| matches!(piece, ProsePiece::Text(text) if text == "Constant"))
            });
            matches!(rule.value, SheetValue::Text).then(|| if constant { "Constant".to_owned() } else { "At Will".to_owned() })
        });
        if let Some(unit) = unit {
            push(explanations, format!("{prefix}.time_unit"), 0, format!("{unit}: {label}"));
        }
    }
}

/// The lowest level the spell has on any class's list.
/// The level an item's spell is read at for its DC (`decisions.md` D-28): its lowest level on the
/// lists of the classes printed by the item's book's date (a list's table is named by its class's
/// book; the Advanced Race Guide's additions count from that book's date), so a later book that
/// prints the spell lower does not move an older item's DC. A book with no date, or a spell no list
/// of that date holds, reads its lowest level on any list.
fn item_spell_level(spell: &str, item_book: &str) -> Option<i16> {
    use crate::rules_core::rules_catalog::advanced_race_guide::class_spell_levels::ARG_CLASS_SPELL_LEVELS;
    use crate::rules_core::rules_catalog::rows;
    use crate::rules_core::rules_data_package::ClassSpellListIndexRow;
    use crate::rules_core::sheet_rule::book_source_date;
    let item_date = book_source_date(item_book);
    let in_print = |book: &str| item_date.zip(book_source_date(book)).is_some_and(|(item, list)| list <= item);
    let class_book = |table: &'static str| match table.split('/').next().unwrap_or_default() {
        "crb" => "core_rulebook",
        "apg" => "advanced_players_guide",
        "acg" => "advanced_class_guide",
        book => book,
    };
    let lists = rows::<ClassSpellListIndexRow>("class_spell_levels/STATIC_CLASS_SPELL_LISTS")
        .iter()
        .filter(|row| in_print(class_book(row.list)))
        .map(|row| rows::<(&'static str, u8)>(row.list));
    let additions = ARG_CLASS_SPELL_LEVELS.iter().filter(|_| in_print("advanced_race_guide")).map(|(_, list)| *list);
    lists
        .chain(additions)
        .filter_map(|list| list.iter().find(|(key, _)| *key == spell).map(|(_, level)| i16::from(*level)))
        .min()
        .or_else(|| lowest_spell_level(spell))
}

fn lowest_spell_level(spell: &str) -> Option<i16> {
    use crate::rules_core::rules_catalog::class_spell_levels::{class_spell_level, classes_with_spell_lists};
    classes_with_spell_lists().into_iter().filter_map(|class| class_spell_level(class, spell)).min().map(i16::from)
}

/// The class a held class-feature line is held through: its own holder class, else the first rule
/// up its grant chain that has one or is a class record. `None`: no class holds it.
fn holding_class(held: &HeldSet, package: &SheetRulePackage, id: &str) -> Option<String> {
    // A record's `#spell<n>` line is held through its record when it is no held entry of its own.
    let mut at = id.to_owned();
    for _ in 0..16 {
        let (_, kind, record) = split_rule_id(&at);
        if kind == "class" {
            return Some(record.to_owned());
        }
        let rule = held.rules.get(&at)?;
        if let Some(class) = &rule.holder_class {
            return Some(class.clone());
        }
        at = rule.via.clone().filter(|via| package.rule(via).is_some())?;
    }
    None
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use crate::rules_core::character_input::{AcquisitionMode, SpellSelection};
    use crate::rules_core::pilot_compute::spellcasting::casting_block_tests::{character, rows};
    use crate::rules_core::pilot_compute::ComputationExplanation;

    fn row<'a>(rows: &'a [ComputationExplanation], id: &str) -> Option<&'a ComputationExplanation> {
        rows.iter().find(|row| row.id == id)
    }

    /// A wizard 5 with Intelligence 20 who knows Bleed (Will negates) and Acid Splash (no save): each
    /// has caster level 5; Bleed has DC 10 + 0 + 5 = 15 and Acid Splash none.
    #[test]
    fn a_class_spell_has_the_class_caster_level_and_a_dc_only_when_it_allows_a_save() {
        let mut input = character("race:human", &[("wizard", 5)], ("int", 20));
        input.chosen.spells_selected = ["Bleed", "Acid Splash"]
            .iter()
            .map(|spell| SpellSelection { spell_id: (*spell).to_owned(), source_class_id: "class:wizard".to_owned(), acquisition_mode: AcquisitionMode::Known })
            .collect();
        let rows = rows(&input);
        assert_eq!(row(&rows, "spell_use.class.wizard.0.bleed.caster_level").map(|r| r.value), Some(5));
        assert_eq!(row(&rows, "spell_use.class.wizard.0.bleed.save_dc").map(|r| r.value), Some(15));
        assert_eq!(row(&rows, "spell_use.class.wizard.0.acidsplash.caster_level").map(|r| r.value), Some(5));
        assert!(row(&rows, "spell_use.class.wizard.0.acidsplash.save_dc").is_none(), "Acid Splash allows no save");
    }

    /// A prepared spell is prepared a number of times: one per prepared slot the character records
    /// for it. A paladin 6 who prepared Lesser Restoration twice and Compel Hostility once has a times
    /// row of 2 and of 1; a spell only known has no times row.
    #[test]
    fn a_prepared_spell_is_prepared_once_per_recorded_slot() {
        let mut input = character("race:human", &[("paladin", 6)], ("cha", 14));
        let pick = |spell: &str, acquisition_mode| SpellSelection { spell_id: spell.to_owned(), source_class_id: "class:paladin".to_owned(), acquisition_mode };
        input.chosen.spells_selected = vec![
            pick("Restoration (Lesser)", AcquisitionMode::Prepared),
            pick("Restoration (Lesser)", AcquisitionMode::Prepared),
            pick("Compel Hostility", AcquisitionMode::Prepared),
            pick("Bless Weapon", AcquisitionMode::Known),
        ];
        let rows = rows(&input);
        assert_eq!(row(&rows, "spell_use.class.paladin.1.restorationlesser.times").map(|r| r.value), Some(2), "{rows:?}");
        assert_eq!(row(&rows, "spell_use.class.paladin.1.compelhostility.times").map(|r| r.value), Some(1));
        assert!(row(&rows, "spell_use.class.paladin.1.blessweapon.caster_level").is_some(), "the known spell has its caster level");
        assert!(row(&rows, "spell_use.class.paladin.1.blessweapon.times").is_none(), "a spell only known is not prepared");
    }

    /// An Unchained Summoner 4 with Charisma 18 casts Summon Monster II as a spell-like ability
    /// (Pathfinder Unchained, Summon Monster I: "a number of times per day equal to 3 + his Charisma
    /// modifier"): caster level 4, 7 uses a day.
    #[test]
    fn an_unchained_summoners_summon_monster_is_a_class_spell_use() {
        let rows = rows(&character("race:human", &[("unchained_summoner", 4)], ("cha", 18)));
        let prefix = "spell_use.class.unchained_summoner.0.summonmonsterii";
        assert_eq!(row(&rows, &format!("{prefix}.caster_level")).map(|r| r.value), Some(4), "{:?}", rows.iter().filter(|r| r.id.contains("summon")).collect::<Vec<_>>());
        assert_eq!(row(&rows, &format!("{prefix}.times")).map(|r| r.value), Some(7));
        assert!(row(&rows, &format!("{prefix}.time_unit")).is_some_and(|r| r.detail.starts_with("Day:")), "{rows:?}");
        assert!(!rows.iter().any(|r| r.id.starts_with("spell_use.class.unchained_summoner.0.summonmonsteri.")), "only the level the summoner casts now");
    }

    /// A class's automatically known spell (its converted `#known_spell_<spell>` line, the class's
    /// `KNOWNSPELLS`): a hunter 3 knows Summon Nature's Ally I (ACG Hunter: "all the Summon Nature's
    /// Ally spells are automatically known"), at the hunter caster level 3; a known spell has no uses row.
    #[test]
    fn a_class_known_spell_line_has_the_class_caster_level() {
        let rows = rows(&character("race:human", &[("hunter", 3)], ("wis", 16)));
        let prefix = "spell_use.class.hunter.1.summonnaturesallyi";
        assert_eq!(row(&rows, &format!("{prefix}.caster_level")).map(|r| r.value), Some(3), "{:?}", rows.iter().filter(|r| r.id.contains("summon")).collect::<Vec<_>>());
        assert!(row(&rows, &format!("{prefix}.times")).is_none(), "a known spell has no uses number");
        assert!(!rows.iter().any(|r| r.id.starts_with("spell_use.class.hunter.2.summonnaturesallyii.")), "not known before hunter 4");
    }

    /// A gnome with Charisma 16 holds Gnome Magic's Ghost Sound: caster level = character level,
    /// 1/day, DC 10 + 0 + 3 = 13. With Charisma 10 the gnome holds none (the trait needs 11).
    #[test]
    fn a_racial_spell_like_ability_has_its_caster_level_uses_and_dc() {
        let rows = rows(&character("race:gnome", &[("fighter", 3)], ("cha", 16)));
        assert_eq!(row(&rows, "spell_use.race.gnome.0.ghostsound.caster_level").map(|r| r.value), Some(3));
        assert_eq!(row(&rows, "spell_use.race.gnome.0.ghostsound.times").map(|r| r.value), Some(1));
        let unit = row(&rows, "spell_use.race.gnome.0.ghostsound.time_unit").expect("the time unit");
        assert!(unit.value == 0 && unit.detail.starts_with("Day:"), "{unit:?}");
        assert_eq!(row(&rows, "spell_use.race.gnome.0.ghostsound.save_dc").map(|r| r.value), Some(13));

        let rows = super::super::casting_block_tests::rows(&character("race:gnome", &[("fighter", 3)], ("cha", 10)));
        assert!(!rows.iter().any(|row| row.id.starts_with("spell_use.race.gnome.0.ghostsound.")), "no Ghost Sound below Charisma 11");
    }

    /// An inquisitor 5 holds its Detect Alignment line (Detect Evil at will, caster level = inquisitor
    /// level): a class spell-use row keyed by the inquisitor.
    #[test]
    fn a_class_feature_spell_is_keyed_by_the_class_that_holds_it() {
        let rows = rows(&character("race:human", &[("inquisitor", 5)], ("wis", 16)));
        let held: Vec<&str> = rows.iter().filter(|row| row.id.starts_with("spell_use.class.inquisitor.")).map(|row| row.id.as_str()).collect();
        assert!(held.iter().any(|id| id.ends_with(".detectevil.caster_level")), "{held:?}");
        assert_eq!(rows.iter().find(|row| row.id.starts_with("spell_use.class.inquisitor.") && row.id.ends_with(".detectevil.caster_level")).map(|r| r.value), Some(5));
    }

    /// A character holding the hand of the mage casts Mage Hand at will at caster level 2: a caster
    /// level row and an "At Will" time unit, no uses row.
    #[test]
    fn a_worn_item_spell_has_its_caster_level_and_an_at_will_unit() {
        let mut input = character("race:human", &[("fighter", 1)], ("cha", 10));
        input.chosen.equipment_selections.push(crate::rules_core::character_input::EquipmentSelection {
            item_id: "item:hand_of_the_mage".to_owned(),
            ..input.chosen.equipment_selections[0].clone()
        });
        let rows = rows(&input);
        assert_eq!(row(&rows, "spell_use.item.hand_of_the_mage.0.magehand.caster_level").map(|r| r.value), Some(2));
        assert!(row(&rows, "spell_use.item.hand_of_the_mage.0.magehand.times").is_none(), "at will has no uses number");
        let unit = row(&rows, "spell_use.item.hand_of_the_mage.0.magehand.time_unit").expect("the time unit");
        assert!(unit.value == 0 && unit.detail.starts_with("At Will:"), "{unit:?}");
    }

    fn wearing(item: &str) -> crate::rules_core::character_input::CharacterInput {
        let mut input = character("race:human", &[("fighter", 1)], ("cha", 10));
        input.chosen.equipment_selections.push(crate::rules_core::character_input::EquipmentSelection {
            item_id: format!("item:{item}"),
            ..input.chosen.equipment_selections[0].clone()
        });
        input
    }

    /// CRB "Saving Throws Against Magic Item Powers": an item spell's DC is 10 + the spell's level + the
    /// modifier of the lowest score that casts a spell of that level, at the spell's lowest level on
    /// the class lists printed by the item's book's date (`decisions.md` D-28). Feather Fall (1st) 11,
    /// Detect Thoughts 13 (2nd on the Core Rulebook's lists; the later Psychic's 1st does not move a
    /// Core Rulebook helm), Fly (3rd) 14, Freedom of Movement (4th) 16. The winged boots' line keeps its
    /// own numbers: caster level 8, 3 uses a day. A DC the record states wins (Celestial Armor's Fly,
    /// 14); a spell that allows no save (Mage Hand) has no DC.
    #[test]
    fn an_item_spell_that_states_no_dc_takes_ten_plus_its_level_plus_the_lowest_casting_scores_modifier() {
        for (item, spell, dc) in [("ring_of_feather_falling", "featherfall", 11), ("helm_of_telepathy", "detectthoughts", 13), ("boots_winged", "fly", 14), ("ring_of_freedom_of_movement", "freedomofmovement", 16), ("celestial_armor", "fly", 14)] {
            let rows = rows(&wearing(item));
            let dc_row = row(&rows, &format!("spell_use.item.{item}.0.{spell}.save_dc"));
            assert_eq!(dc_row.map(|r| r.value), Some(dc), "{item}: {dc_row:?}");
        }
        let boots = rows(&wearing("boots_winged"));
        assert_eq!(row(&boots, "spell_use.item.boots_winged.0.fly.caster_level").map(|r| r.value), Some(8));
        assert_eq!(row(&boots, "spell_use.item.boots_winged.0.fly.times").map(|r| r.value), Some(3));
        assert!(row(&boots, "spell_use.item.boots_winged.0.fly.time_unit").is_some_and(|r| r.detail.starts_with("Day:")), "{boots:?}");
        assert!(row(&rows(&wearing("hand_of_the_mage")), "spell_use.item.hand_of_the_mage.0.magehand.save_dc").is_none(), "Mage Hand allows no save");
    }

    /// An item's level-0 spell that allows a save and states no DC: 10 + 0 + 0 = 10 (the lowest score
    /// that casts a level-0 spell is 10, modifier 0).
    #[test]
    fn an_item_level_zero_spell_that_states_no_dc_reads_ten() {
        use crate::rules_core::pilot_compute::class_casting_tables::spell_cell_bonus_tests::record;
        let mut package = crate::rules_core::sheet_rule::SheetRulePackage::new();
        package.insert_rule(record(serde_json::json!({"id": "testbook:equipment:circlet_of_dazing", "label": "Circlet of Dazing"})));
        package.insert_rule(record(serde_json::json!({
            "id": "testbook:equipment:circlet_of_dazing#spell1_daze", "label": "Daze",
            "value": {"Number": {"Const": 1}},
            "also": [[{"Uses": {"period": "day"}}, {"Number": {"Const": 1}}], ["CasterLevel", {"Number": {"Const": 1}}]]
        })));
        package.insert_rule(record(serde_json::json!({
            "id": "testbook:spell:daze", "label": "Daze",
            "prose": [{"family": {"StatBlock": "Saving throw"}, "pieces": [{"Text": "Will negates"}], "pick_last": false, "suppress_when_all_zero": false}]
        })));
        package.finish();
        let mut input = character("race:human", &[("fighter", 1)], ("cha", 10));
        input.chosen.equipment_selections.push(crate::rules_core::character_input::EquipmentSelection {
            item_id: "item:circlet_of_dazing".to_owned(),
            ..input.chosen.equipment_selections[0].clone()
        });
        let mut rows = Vec::new();
        super::explain_held_spell_lines(&input, &package, &mut rows);
        let dc = row(&rows, "spell_use.item.circlet_of_dazing.0.daze.save_dc");
        assert_eq!(dc.map(|r| r.value), Some(10), "{rows:?}");
    }

    /// The level an item's spell is read at (`decisions.md` D-28): its lowest on the lists of the
    /// classes printed by the item's book's date. Detect Thoughts is 2nd for every Core Rulebook class
    /// and 1st for the Psychic (Occult Adventures, 2015-07): a Core Rulebook item reads 2, an Occult
    /// Adventures item 1; a book with no date reads the lowest on any list, as does a spell no list
    /// of its date holds.
    #[test]
    fn an_item_spell_is_read_at_its_level_on_the_class_lists_of_the_items_date() {
        assert_eq!(super::item_spell_level("Detect Thoughts", "core_rulebook"), Some(2));
        assert_eq!(super::item_spell_level("Detect Thoughts", "occult_adventures"), Some(1));
        assert_eq!(super::item_spell_level("Detect Thoughts", "no_such_book"), Some(1));
        assert_eq!(super::item_spell_level("Feather Fall", "core_rulebook"), Some(1));
        assert_eq!(super::item_spell_level("No Such Spell", "core_rulebook"), None);
    }

    /// A class feature's spell-like abilities are lines beside its record (`<record>#spell<n>_<spell>`),
    /// held through the record the class grants: each is keyed by the class, with the numbers its
    /// line states. At will: a caster level, a DC and the unit "At Will". Counted: uses and their unit.
    #[test]
    fn a_class_features_spell_lines_are_keyed_by_the_class_that_grants_the_feature() {
        use crate::rules_core::pilot_compute::class_casting_tables::spell_cell_bonus_tests::record;
        let mut package = crate::rules_core::sheet_rule::SheetRulePackage::new();
        package.insert_rule(record(serde_json::json!({"id": "testbook:class:caller", "label": "Caller"})));
        package.insert_rule(record(serde_json::json!({
            "id": "testbook:class_feature:caller_sight", "label": "Caller's Sight",
            "granted_by": [{"by": {"Class": {"id": "caller", "at_level": 1}}, "when": "Always"}]
        })));
        package.insert_rule(record(serde_json::json!({
            "id": "testbook:class_feature:caller_sight#spell0_detect_evil", "label": "Detect Evil",
            "prose": [{"family": "Special", "pieces": [{"Text": "At will"}], "pick_last": false, "suppress_when_all_zero": false}],
            "also": [["CasterLevel", {"Number": {"Const": 5}}], ["SaveDc", {"Number": {"Const": 14}}]]
        })));
        package.insert_rule(record(serde_json::json!({
            "id": "testbook:class_feature:caller_sight#spell1_discern_lies", "label": "Discern Lies",
            "value": {"Number": {"Const": 5}},
            "also": [[{"Uses": {"period": "rounds/day"}}, {"Number": {"Const": 5}}], ["CasterLevel", {"Number": {"Const": 5}}]]
        })));
        package.insert_rule(record(serde_json::json!({"id": "testbook:spell:detect_evil", "label": "Detect Evil", "print": false})));
        package.insert_rule(record(serde_json::json!({"id": "testbook:spell:discern_lies", "label": "Discern Lies", "print": false})));
        package.finish();
        let input = character("race:human", &[("caller", 5)], ("cha", 18));
        let mut rows = Vec::new();
        super::explain_held_spell_lines(&input, &package, &mut rows);
        let evil = "spell_use.class.caller.0.detectevil";
        assert_eq!(row(&rows, &format!("{evil}.caster_level")).map(|r| r.value), Some(5), "{rows:?}");
        assert_eq!(row(&rows, &format!("{evil}.save_dc")).map(|r| r.value), Some(14));
        assert!(row(&rows, &format!("{evil}.time_unit")).is_some_and(|r| r.detail.starts_with("At Will:")), "{rows:?}");
        let lies = "spell_use.class.caller.0.discernlies";
        assert_eq!(row(&rows, &format!("{lies}.times")).map(|r| r.value), Some(5), "{rows:?}");
        assert!(row(&rows, &format!("{lies}.time_unit")).is_some_and(|r| r.detail.starts_with("Rounds/day:")), "{rows:?}");
        assert!(!rows.iter().any(|r| r.id.contains("callerssight")), "the record's own line casts nothing: {rows:?}");
    }

    /// An item that casts one spell at will: its record and the spell line it states
    /// (`<item>#spell<n>_<spell>`, value Text, a caster level and a save DC, no uses). The use rows are
    /// keyed by the item record: caster level, save DC and the unit "At Will", no uses number.
    #[test]
    fn an_at_will_item_spell_has_its_caster_level_dc_and_an_at_will_unit() {
        use crate::rules_core::pilot_compute::class_casting_tables::spell_cell_bonus_tests::record;
        let mut package = crate::rules_core::sheet_rule::SheetRulePackage::new();
        package.insert_rule(record(serde_json::json!({"id": "testbook:equipment:ring_of_falling_slowly", "label": "Ring of Falling Slowly"})));
        package.insert_rule(record(serde_json::json!({
            "id": "testbook:equipment:ring_of_falling_slowly#spell1_feather_fall", "label": "Feather Fall",
            "also": [["CasterLevel", {"Number": {"Const": 1}}], ["SaveDc", {"Number": {"Const": 11}}]]
        })));
        package.finish();
        let mut input = character("race:human", &[("fighter", 1)], ("cha", 10));
        input.chosen.equipment_selections.push(crate::rules_core::character_input::EquipmentSelection {
            item_id: "item:ring_of_falling_slowly".to_owned(),
            ..input.chosen.equipment_selections[0].clone()
        });
        let mut rows = Vec::new();
        super::explain_held_spell_lines(&input, &package, &mut rows);
        let prefix = "spell_use.item.ring_of_falling_slowly.0.featherfall";
        assert_eq!(row(&rows, &format!("{prefix}.caster_level")).map(|r| r.value), Some(1), "{rows:?}");
        assert_eq!(row(&rows, &format!("{prefix}.save_dc")).map(|r| r.value), Some(11));
        assert!(row(&rows, &format!("{prefix}.times")).is_none(), "at will has no uses number");
        assert!(row(&rows, &format!("{prefix}.time_unit")).is_some_and(|r| r.detail.starts_with("At Will:")), "{rows:?}");
    }

    /// A class's spell-like ability line is labelled with the spell's key (`Summoner Summon Monster
    /// II`, PCGen's key for the summoner's own copy of the spell); the use rows carry the spell's
    /// own name, its record's label ("Summon Monster II"), as the comparison and the printed spell
    /// page name it.
    #[test]
    fn a_class_spell_like_ability_is_keyed_by_the_spells_own_name() {
        use crate::rules_core::pilot_compute::class_casting_tables::spell_cell_bonus_tests::record;
        let mut package = crate::rules_core::sheet_rule::SheetRulePackage::new();
        package.insert_rule(record(serde_json::json!({"id": "testbook:class:caller", "label": "Caller"})));
        package.insert_rule(record(serde_json::json!({
            "id": "testbook:class:caller#spell1_summoner_summon_monster_ii", "label": "Summoner Summon Monster II",
            "value": {"Number": {"Const": 7}},
            "also": [[{"Uses": {"period": "day"}}, {"Number": {"Const": 7}}], ["CasterLevel", {"Number": {"Const": 4}}]]
        })));
        package.insert_rule(record(serde_json::json!({"id": "testbook:spell:summoner_summon_monster_ii", "label": "Summon Monster II", "print": false})));
        package.finish();
        let input = character("race:human", &[("caller", 4)], ("cha", 18));
        let mut rows = Vec::new();
        super::explain_held_spell_lines(&input, &package, &mut rows);
        let prefix = "spell_use.class.caller.0.summonmonsterii";
        assert_eq!(row(&rows, &format!("{prefix}.caster_level")).map(|r| r.value), Some(4), "{rows:?}");
        assert_eq!(row(&rows, &format!("{prefix}.times")).map(|r| r.value), Some(7));
        assert!(!rows.iter().any(|r| r.id.contains("summonersummonmonster")), "{rows:?}");
    }

    /// A creature race's spell-like ability, granted by the racial-traits row its creature record
    /// grants (the gold dragon's `SPELLS:Innate|TIMES=ATWILL|CASTERLEVEL=(max(TL,1))|Bless`, from age
    /// category 4, `b1_abilities_race.lst:484`), is a race spell use: a Dragon 30 casts Bless at will
    /// at caster level 30.
    #[test]
    fn a_creature_races_spell_like_ability_is_a_race_spell_use() {
        let rows = rows(&character("race:dragon_gold", &[("dragon", 30)], ("cha", 26)));
        assert_eq!(row(&rows, "spell_use.race.dragon_gold.0.bless.caster_level").map(|r| r.value), Some(30));
        let unit = row(&rows, "spell_use.race.dragon_gold.0.bless.time_unit").expect("the time unit");
        assert!(unit.detail.starts_with("At Will:"), "{unit:?}");
    }

    /// A great wyrm gold dragon (age category 12) casts Foresight at will (Bestiary, Gold Dragon:
    /// "12 foresight"), DC 19 + Charisma. The spell's record carries the label of its first bonus
    /// ("Foresight (AC)"); the rows are keyed by the spell's name, as the printed spell page names it.
    #[test]
    fn a_creature_races_spell_is_keyed_by_the_spells_name_not_its_first_bonus() {
        let rows = rows(&character("race:dragon_gold", &[("dragon", 30)], ("cha", 26)));
        let prefix = "spell_use.race.dragon_gold.0.foresight";
        assert_eq!(row(&rows, &format!("{prefix}.caster_level")).map(|r| r.value), Some(30), "{:?}", rows.iter().filter(|r| r.id.contains("foresight")).collect::<Vec<_>>());
        assert_eq!(row(&rows, &format!("{prefix}.save_dc")).map(|r| r.value), Some(27));
        assert!(row(&rows, &format!("{prefix}.time_unit")).is_some_and(|r| r.detail.starts_with("At Will:")));
        assert!(!rows.iter().any(|r| r.id.contains("foresightac")), "the bonus's qualifier is no part of the name");
    }

    /// A spell whose saving-throw line names a save after "None" (Teleport, Greater: "None and Will
    /// negates (object)"; Wish: "None, see text") allows a save in some use: it has a DC. Only a line
    /// that is "None" alone (Acid Splash) has none. A wizard 17 with Intelligence 20: 10 + 7 + 5 = 22,
    /// 10 + 9 + 5 = 24.
    #[test]
    fn a_spell_whose_save_line_names_a_save_after_none_has_a_dc() {
        let mut input = character("race:human", &[("wizard", 17)], ("int", 20));
        input.chosen.spells_selected = ["Teleport (Greater)", "Wish", "Acid Splash"]
            .iter()
            .map(|spell| SpellSelection { spell_id: (*spell).to_owned(), source_class_id: "class:wizard".to_owned(), acquisition_mode: AcquisitionMode::Known })
            .collect();
        let rows = rows(&input);
        assert_eq!(row(&rows, "spell_use.class.wizard.7.teleportgreater.save_dc").map(|r| r.value), Some(22), "{rows:?}");
        assert_eq!(row(&rows, "spell_use.class.wizard.9.wish.save_dc").map(|r| r.value), Some(24));
        assert!(row(&rows, "spell_use.class.wizard.0.acidsplash.save_dc").is_none(), "Acid Splash allows no save");
    }
}
