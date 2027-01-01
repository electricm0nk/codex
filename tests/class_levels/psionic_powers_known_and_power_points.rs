//! The psionic classes on the spell surfaces (Ultimate Psionics): the engine rows the Spells tab, the
//! add-spell window and the printed spell page read for a class that manifests powers, its power
//! list, and the count of powers it may know.
//!
//! Each class is read at its first manifesting level (the first class level whose `KNOWN:` row
//! exists in `up_classes.lst`: level 2 for the Marksman, level 1 for the others), with every
//! ability score 16 so the highest power level is not held at 0 by a score of 10. The power points,
//! powers known and highest power level are the class's `<class>_manifesting` rows.

use codex::rules_core::character_input::{
    AcquisitionMode, CharacterClassLevel, CharacterInput, SelectedChoice, SpellSelection, load_character_input_fixture,
};
use codex::rules_core::pilot_compute::{GRANTED_SPELLS_KNOWN_CHOICE_ID, PilotBaseChassisComputation, compute_pilot_base_chassis};
use codex::rules_core::rules_catalog::class_spell_levels::{class_spell_level, class_spell_list_entries};

const FIXTURE: &str = include_str!("../fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt");

/// (class, first manifesting level, power points, powers known, highest power level), every
/// ability score 16 (modifier 3). Base power points and powers known per level are each class's
/// own `<Class> Power Points` / `<Class> Manifesting Variables` lines (`up_abilities_class.lst`);
/// the bonus power points are (key ability modifier x manifester level) / 2.
const CASES: &[(&str, u8, i16, i16, i16)] = &[
    // `CrypticPowersKnown|CrypticPKL` (up_abilities_class.lst:165)
    ("cryptic", 1, 2, 1, 1),
    ("dread", 1, 2, 1, 1),
    // `MarksmanPowersKnown|min(9,floor((3*MarksmanPKL-1)/4))` (up_abilities_class.lst:322)
    // Marksman level 2: base 1+1 (the ladder summed), bonus (3 x 2)/2 = 3.
    ("marksman", 2, 5, 1, 1),
    ("psion", 1, 3, 3, 1),
    ("psychic_warrior", 1, 2, 1, 1),
    // `TacticianPowersKnown|TacticianPKL` (up_abilities_class.lst:908)
    ("tactician", 1, 3, 1, 1),
    // `VitalistPowersKnown|1+floor((VitalistPKL+1)/2)` (up_abilities_class.lst:948)
    ("vitalist", 1, 3, 2, 1),
    ("wilder", 1, 3, 1, 1),
    // The two Gifted Blade pseudo-classes (the Soulknife archetype's manifesting): a pseudo-class
    // level is the manifester level, the Soulknife level less 2. `Gifted Blade Power Points`
    // (up_abilities_class.lst:2184): no base points below `GiftedBladePPL` 4, bonus
    // (WIS modifier x (PPL-2))/2 = (3 x 1)/2 = 1.
    ("gifted_blade", 1, 1, 1, 1),
    ("gifted_blade_marksman_power_list", 1, 1, 1, 1),
    // `Psychic Fist Power Points` (up_abilities_class.lst:1431): base 1, bonus (3 x 1)/2 = 1.
    ("psychic_fist", 1, 2, 1, 1),
    // `Sighted Seeker Power Points` (up_abilities_class.lst:1475): base 2, bonus 1.
    ("sighted_seeker", 1, 3, 1, 1),
    // `War Mind Power Points` (up_abilities_class.lst:1569): base 2, bonus 1.
    ("war_mind", 1, 3, 1, 1),
    // The `Unlocked Talent` feat (up_feats.lst:345): "You gain 2 power points and one 1st-level
    // power"; its pseudo-class row `KNOWN:0,1` (up_classes.lst:1306).
    ("unlocked_talent", 1, 2, 1, 1),
];

/// The pinned oracle's `KNOWN:` rows (`up_classes.lst`) by class level, summed (powers known) and
/// counted less the 0-level column (the highest power level): Gifted Blade @575, Psychic Fist @1048,
/// Sighted Seeker @1122 and War Mind @1254 (the prestige rows read with `<Class>OwnManifesting` 1).
/// The engine's rows come from each class's `Manifesting Variables` formulas, a second derivation.
const KNOWN_TABLES: &[(&str, &[i16], &[i16])] = &[
    ("gifted_blade", &[1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 5, 6, 6, 6, 7, 7, 7, 7], &[1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4]),
    ("gifted_blade_marksman_power_list", &[1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 5, 6, 6, 6, 7, 7, 7, 7], &[1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4]),
    ("psychic_fist", &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], &[1, 1, 2, 2, 3, 3, 4, 4, 5, 5]),
    ("sighted_seeker", &[1, 3, 4, 5, 6, 7, 8, 10, 11, 12], &[1, 1, 1, 2, 2, 2, 3, 3, 4, 4]),
    ("war_mind", &[1, 2, 2, 3, 3, 4, 4, 5, 5, 6], &[1, 1, 1, 2, 2, 3, 3, 4, 4, 5]),
];

fn input(class_name: &str, level: u8) -> CharacterInput {
    let mut input: CharacterInput = load_character_input_fixture(FIXTURE).character_input.expect("the shared fixture loads");
    input.chosen.class_levels = vec![CharacterClassLevel { class_id: format!("class:{class_name}"), level }];
    let scores = &mut input.chosen.ability_scores;
    (scores.strength, scores.dexterity, scores.constitution, scores.intelligence, scores.wisdom, scores.charisma) = (16, 16, 16, 16, 16, 16);
    input.chosen.spells_selected.clear();
    input
}

fn row(computation: &PilotBaseChassisComputation, class_name: &str, what: &str) -> Option<i16> {
    let id = format!("class_feature.untabled.{class_name}.{class_name}_manifesting.{what}");
    computation.explanations.iter().find(|row| row.id == id).map(|row| row.value)
}

#[test]
fn each_psionic_class_reads_its_power_points_and_powers_known_at_its_first_manifesting_level() {
    let mut wrong = Vec::new();
    for &(class, level, points, known, highest) in CASES {
        let computation = compute_pilot_base_chassis(&input(class, level));
        let read = (row(&computation, class, "power_points"), row(&computation, class, "powers_known"), row(&computation, class, "max_power_level"));
        if read != (Some(points), Some(known), Some(highest)) {
            wrong.push(format!("{class} {level}: (power points, powers known, highest level) {read:?}, expected {:?}", (points, known, highest)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The powers known and highest power level of each pseudo-class and prestige class, at every class
/// level its `KNOWN:` table covers, equal the table (every ability score 20, so no score caps the level).
#[test]
fn each_psionic_pseudo_and_prestige_class_reads_its_known_table_at_every_level() {
    let mut wrong = Vec::new();
    for &(class, known, highest) in KNOWN_TABLES {
        for (index, (&known, &highest)) in known.iter().zip(highest).enumerate() {
            let level = u8::try_from(index + 1).unwrap();
            let mut input = input(class, level);
            input.chosen.ability_scores.wisdom = 20;
            let computation = compute_pilot_base_chassis(&input);
            let read = (row(&computation, class, "powers_known"), row(&computation, class, "max_power_level"));
            if read != (Some(known), Some(highest)) {
                wrong.push(format!("{class} {level}: (powers known, highest level) {read:?}, expected {:?}", (known, highest)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A class's power points are its base ladder summed to its level, plus the bonus: PCGen adds every
/// `BONUS:VAR|BasePowerPoints|n|PREVARGTEQ:<Class>PPL,k` row whose level is reached. Psion level 5,
/// Intelligence 16: 2+4+5+6+8 = 25, plus (3 x 5)/2 = 7, is 32; Psychic Warrior level 5, Wisdom 16:
/// 1+1+2+2+2 = 8, plus 7, is 15; War Mind level 10, Wisdom 16: 2+3+4+5+6+8+9+10+11+12 = 70, plus 15, is 85.
#[test]
fn a_psionic_class_power_points_are_its_base_ladder_summed_to_its_level() {
    for (class, level, points) in [("psion", 5, 32), ("psychic_warrior", 5, 15), ("war_mind", 10, 85)] {
        assert_eq!(row(&compute_pilot_base_chassis(&input(class, level)), class, "power_points"), Some(points), "{class} {level}");
    }
}

/// Each psionic class's power list is the converted `power` records' `CLASSES:` tag: a class the
/// tag names holds the power at the tag's level (`up_powers.lst`: `Control Sound` is
/// `CLASSES:Cryptic,Psion,Wilder=2`; `Ability As One` is `CLASSES:Tactician=8`).
#[test]
fn each_psionic_class_holds_its_power_list() {
    for &(class, ..) in CASES {
        let entries = class_spell_list_entries(&format!("class:{class}")).unwrap_or_default();
        assert!(!entries.is_empty(), "{class}: no power list");
        assert!(entries.iter().all(|(_, level)| *level <= 9), "{class}: a power level above 9 (level 0 is a talent)");
    }
    for class in ["cryptic", "psion", "wilder"] {
        assert_eq!(class_spell_level(&format!("class:{class}"), "Control Sound"), Some(2), "{class}");
    }
    assert_eq!(class_spell_level("class:tactician", "Ability As One"), Some(8));
    assert_eq!(class_spell_level("class:psion", "Ability As One"), None, "not on the psion's list");
}

/// One power past the engine's powers-known row is refused (claim-blocking, "over-known"), and the
/// Custom tab's `spells_known:<class>:<level>` grant of one lifts it.
#[test]
fn a_psionic_class_knowing_one_power_past_its_count_is_refused_and_a_spells_known_grant_lifts_it() {
    for &(class, level, _, known, _) in CASES {
        let class_id = format!("class:{class}");
        let list = class_spell_list_entries(&class_id).unwrap_or_else(|| panic!("{class}: a power list"));
        let mut input = input(class, level);
        input.chosen.spells_selected = list
            .iter()
            .filter(|(_, power_level)| *power_level == 1)
            .take(usize::try_from(known).unwrap())
            .map(|(power, _)| SpellSelection { spell_id: (*power).to_owned(), source_class_id: class_id.clone(), acquisition_mode: AcquisitionMode::Known })
            .collect();
        assert_eq!(input.chosen.spells_selected.len(), usize::try_from(known).unwrap(), "{class}: enough 1st-level powers to fill the count");
        let over_known = |input: &CharacterInput| {
            compute_pilot_base_chassis(input).diagnostics.into_iter().filter(|d| d.claim_blocking && d.message.contains("over-known")).collect::<Vec<_>>()
        };
        assert!(over_known(&input).is_empty(), "{class}: the count itself is allowed: {:?}", over_known(&input));

        let extra = list.iter().find(|(power, power_level)| *power_level == 1 && !input.chosen.spells_selected.iter().any(|s| s.spell_id == *power)).expect("one more 1st-level power");
        input.chosen.spells_selected.push(SpellSelection { spell_id: extra.0.to_owned(), source_class_id: class_id.clone(), acquisition_mode: AcquisitionMode::Known });
        let refused = over_known(&input);
        assert!(refused.len() == 1 && refused[0].message.contains(&format!("{} distinct powers known but only {known}", known + 1)), "{class}: one over is refused: {refused:?}");

        input.chosen.selected_choices.push(SelectedChoice { choice_set_id: GRANTED_SPELLS_KNOWN_CHOICE_ID.to_owned(), selection_id: format!("{class_id}:1:1") });
        assert!(over_known(&input).is_empty(), "{class}: the grant lifts it: {:?}", over_known(&input));
    }
}
