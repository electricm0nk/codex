//! A creature race's numbers that its held records set rather than its race row: the size a held
//! template sets (a true dragon grows by age, `ce_templates.lst:920`, Dragon Size Tracker:
//! `SIZE:DragonSizeTracker`). Every caller reads the size through [`character_size`], so the
//! receipt, the corpus path, the sheet and the print take one size, on Create and on Import alike.

use super::*;

/// The character's creature size: the size a held template sets, else its race row's
/// ([`race_size_for_race_token`]). `None` for a race this repo has not ingested.
pub fn character_size(input: &CharacterInput) -> Option<SizeCategory> {
    creature_size(input).or_else(|| race_size_for_race_token(&input.chosen.race_id))
}

/// The size category a held template's `SIZE:` line sets, for a creature race (a race with a
/// monster row); `None` for any other race, or a creature no template resizes. Two templates
/// setting a size give the larger.
// shortcut: PCGen applies the last template's size; the larger is the same for every creature whose templates only grow it. Upgrade when a shrinking template is held with a growing one.
pub fn creature_size(input: &CharacterInput) -> Option<SizeCategory> {
    use crate::rules_core::sheet_rule::{split_rule_id, BonusTarget, SIZE_CATEGORY_TARGET};
    use SizeCategory as S;
    crate::rules_core::race_resolver::monster_race(&input.chosen.race_id)?;
    let ordinal = super::class_casting_tables::held_numbers(input, |id, target| {
        (matches!(target, BonusTarget::Other(what) if what == SIZE_CATEGORY_TARGET) && split_rule_id(id).1 == "template").then_some(())
    })
    .into_iter()
    .map(|(_, ordinal)| ordinal)
    .max()?;
    [S::Fine, S::Diminutive, S::Tiny, S::Small, S::Medium, S::Large, S::Huge, S::Gargantuan, S::Colossal].get(usize::try_from(ordinal).ok()?).copied()
}

/// The movement modes a creature race's held records state beyond its own row, one `speed.<mode>`
/// row each: the base speed a held record's stat block prints plus the held speed bonuses for that
/// mode, gated at the creature's grown size (`ce_abilities_race.lst:1258`, Dragon Fly Speed:
/// `MOVE:Fly,100` and `BONUS:MOVEADD|TYPE.Fly|50` at Small, Large and Gargantuan or larger). Empty
/// for a race with no monster row.
pub fn creature_speed_rows(input: &CharacterInput) -> Vec<ComputationExplanation> {
    use crate::rules_core::sheet_rule::{
        evaluate_applies, evaluate_expr, held_set, size_ordinal, split_rule_id, BonusTarget, CharacterFacts, EvalContext, HeldSeed, ProseFamily, ProsePiece, SheetValue,
    };
    if crate::rules_core::race_resolver::monster_race(&input.chosen.race_id).is_none() {
        return Vec::new();
    }
    let Ok(package) = crate::rules_core::sheet_rule_package::package() else { return Vec::new() };
    let mut facts = CharacterFacts::from_record(input);
    if let Some(size) = character_size(input) {
        facts.size = size_ordinal(size);
        facts.base_size = facts.size;
    }
    let held = held_set(package, &HeldSeed::from_record(input), &facts);
    let number = |expr| evaluate_expr(expr, &held, package, &facts, EvalContext::default()).trunc();
    let mut rows = Vec::new();
    for id in held.rules.keys().filter(|id| !held.removed.contains(*id) && split_rule_id(id).1 != "monster") {
        let Some(rule) = package.rule(id) else { continue };
        for segment in rule.prose.iter().filter(|segment| segment.family == ProseFamily::StatBlock("Speed".into())) {
            let [ProsePiece::Text(mode), feet, ..] = segment.pieces.as_slice() else { continue };
            let base = match feet {
                ProsePiece::Text(text) => text.trim().parse::<i64>().ok(),
                ProsePiece::Slot(expr) => Some(number(expr)),
                _ => None,
            };
            let (mode, Some(base)) = (mode.trim(), base) else { continue };
            let bonuses: Vec<(String, i64)> = held
                .rules
                .keys()
                .filter(|bonus| !held.removed.contains(*bonus))
                .filter_map(|bonus| package.rule(bonus).map(|rule| (bonus, rule)))
                .filter(|(_, rule)| matches!(&rule.target, Some(BonusTarget::Speed(of)) if of.eq_ignore_ascii_case(mode)))
                .filter(|(_, rule)| evaluate_applies(&rule.applies, &held, package, &facts, EvalContext::default()).includes())
                .filter_map(|(bonus, rule)| match &rule.value {
                    SheetValue::Number(expr) => Some((bonus.clone(), number(expr))),
                    _ => None,
                })
                .collect();
            let feet: i64 = base + bonuses.iter().map(|(_, feet)| feet).sum::<i64>();
            let Ok(value) = i16::try_from(feet) else { continue };
            let mut detail = format!("{} {} ft. ({id})", mode, base);
            for (bonus, feet) in &bonuses {
                detail.push_str(&format!("; {bonus} {feet:+} ft."));
            }
            rows.push(ComputationExplanation { id: format!("speed.{}", mode.to_ascii_lowercase()), value, detail });
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::{character_size, creature_speed_rows};
    use crate::rules_core::character_input::{load_character_input_fixture, CharacterClassLevel, CharacterInput};
    use crate::rules_core::size::SizeCategory;

    const EXPORT: &str = include_str!("../../../scripts/oracle_harness/pcg_import_parity/exports/pf_goldielocks.txt");

    /// The value of `key` in PCGen's committed export of its gold dragon great wyrm sample.
    fn exported(key: &str) -> String {
        EXPORT.lines().find_map(|line| line.strip_prefix(&format!("{key}="))).unwrap_or_else(|| panic!("the export holds {key}")).to_owned()
    }

    fn first_number(text: &str) -> i16 {
        text.split('/').next().unwrap().trim_start_matches('+').parse().unwrap()
    }

    /// A gold dragon great wyrm as an import saves it: the race, its racial class at the export's
    /// level, and the export's scores (the import bakes the creature's adjustments into them). No
    /// gear, feat or skill.
    pub(super) fn gold_dragon_great_wyrm() -> CharacterInput {
        let mut input = load_character_input_fixture(include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("the fixture loads");
        let chosen = &mut input.chosen;
        chosen.race_id = "race:dragon (gold)".to_owned();
        chosen.class_levels = vec![CharacterClassLevel { class_id: "class:dragon".to_owned(), level: exported("CLASS.1.LEVEL").parse().unwrap() }];
        let score = |n: u8| exported(&format!("STAT.{n}.SCORE")).parse::<i16>().unwrap();
        let s = &mut chosen.ability_scores;
        (s.strength, s.dexterity, s.constitution, s.intelligence, s.wisdom, s.charisma) = (score(0), score(1), score(2), score(3), score(4), score(5));
        chosen.selected_feats.clear();
        chosen.selected_choices.clear();
        chosen.skill_allocations.clear();
        // The fixture's toggle line (`power_attack`) stays; its items go.
        chosen.equipment_selections.retain(|selection| !selection.item_id.starts_with("item:"));
        input
    }

    /// The great wyrm's race row says Tiny (`b1_races.lst`, `FACT:BaseSize|T`); the size its held
    /// Dragon Size Tracker template sets by age is Colossal, the size PCGen's export reads (Armor
    /// Class size part -8). A race no template resizes keeps its row's size.
    #[test]
    fn a_creatures_size_is_the_size_its_held_template_sets() {
        let input = gold_dragon_great_wyrm();
        assert_eq!(character_size(&input).map(SizeCategory::armor_class_size_modifier), Some(exported("AC.SIZE").parse().unwrap()));
        assert_eq!(character_size(&input), Some(SizeCategory::Colossal));
        let mut human = input;
        human.chosen.race_id = "race:human".to_owned();
        assert_eq!(character_size(&human), Some(SizeCategory::Medium));
    }

    /// A character's hit dice are its total class levels, its racial class included (PCGen's `HD`;
    /// the export's 30 Dragon levels), on both fact builders; so the templates a great wyrm's record
    /// grants by hit-dice band (`HD:<lo>-<hi>:TEMPLATE:`) are held: its Colossal natural attacks,
    /// its Colossal reach and the great wyrm template.
    #[test]
    fn a_creatures_hit_dice_hold_its_hit_dice_banded_templates() {
        use crate::rules_core::pilot_compute::compute_pilot_base_chassis;
        use crate::rules_core::sheet_rule::{held_set, CharacterFacts, HeldSeed};
        let input = gold_dragon_great_wyrm();
        let hit_dice: i64 = exported("CLASS.1.LEVEL").parse().unwrap();
        let from_character = CharacterFacts::from_character(&input, &compute_pilot_base_chassis(&input));
        assert_eq!(from_character.hit_dice, hit_dice, "from_character");
        let facts = CharacterFacts::from_record(&input);
        assert_eq!(facts.hit_dice, hit_dice, "from_record");
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("the package loads");
        let held = held_set(package, &HeldSeed::from_record(&input), &facts);
        for id in ["bestiary:template:dragon_attacks_colossal", "bestiary:template:dragon_colossal", "bestiary:template:great_wyrm"] {
            assert!(held.rules.contains_key(id) && !held.removed.contains(id), "{id} is held");
        }
    }

    /// The great wyrm's fly speed is what its held Dragon Fly Speed row states (Fly 100) plus the
    /// three +50 steps its Colossal size reaches, as PCGen's export moves it; a mode the creature's
    /// own row states (walk, swim) is not repeated here.
    #[test]
    fn a_grown_creatures_fly_speed_is_its_held_rows_base_and_size_steps() {
        let rows = creature_speed_rows(&gold_dragon_great_wyrm());
        let moves: Vec<(String, i16)> = (0..exported("MOVE.COUNT").parse::<u8>().unwrap())
            .map(|n| (format!("speed.{}", exported(&format!("MOVE.{n}.NAME")).to_ascii_lowercase()), exported(&format!("MOVE.{n}.RATE")).trim_end_matches(" ft.").parse().unwrap()))
            .collect();
        let fly = moves.iter().find(|(id, _)| id == "speed.fly").expect("the export flies");
        let got: Vec<(String, i16)> = rows.iter().map(|row| (row.id.clone(), row.value)).collect();
        assert_eq!(got, std::slice::from_ref(fly), "{rows:?}");
        let mut human = gold_dragon_great_wyrm();
        human.chosen.race_id = "race:human".to_owned();
        assert!(creature_speed_rows(&human).is_empty());
    }

    /// The corpus path (the sheet's combat numbers; the headless baseline refuses a creature's racial
    /// class) reads the grown size: the Armor Class size part, the melee attack, CMB and CMD are
    /// PCGen's export's for the Colossal great wyrm (CMB and CMD take the special size modifier, and
    /// Strength, not Dexterity, once the creature is no longer Tiny or smaller).
    #[test]
    fn the_corpus_path_reads_a_grown_creatures_size_terms() {
        use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
        use crate::rules_core::pilot_compute::{compute_pilot_base_chassis, ArmorClassPart};
        use crate::rules_core::pilot_compute_corpus::compute_combat_baseline_from_corpus;
        let input = gold_dragon_great_wyrm();
        let base = compute_pilot_base_chassis(&input);
        let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/corpus/core_rulebook");
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: &core }]);
        let twin = compute_combat_baseline_from_corpus(&base, &input, &corpus).unwrap_or_else(|unmet| panic!("{unmet:?}"));
        let number = |key: &str| exported(key).parse::<i16>().unwrap();
        assert_eq!(twin.armor_class_parts.value(ArmorClassPart::Size), number("AC.SIZE"), "size part");
        assert_eq!(twin.melee_attack_bonus, first_number(&exported("ATTACK.MELEE.TOTAL")), "melee");
        assert_eq!(twin.combat_maneuver_bonus, number("VAR.CMB"), "CMB");
        assert_eq!(twin.combat_maneuver_defense, number("VAR.CMD"), "CMD");
        assert_eq!(twin.armor_class, number("AC.TOTAL"), "Armor Class");
        assert_eq!(twin.touch_armor_class, number("AC.TOUCH"), "touch AC");
    }
}
