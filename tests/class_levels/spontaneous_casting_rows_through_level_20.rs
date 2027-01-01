//! The casting rows the Spells tab, the add-spell windows and the printed spell page read, for the
//! three spontaneous casters whose rows stopped short or came in a shape no surface reads:
//!
//! * Bard and Skald: a per-day row for every spell level the class casts at every class level 1-20,
//!   and (Bard) a spells-known row for every spell level it knows. The engine's tables stopped at
//!   class level 10, so a level-11+ bard or skald had no per-day row and a level-11+ bard no
//!   spells-known row.
//! * Bloodrager: its per-day rows use the `base_spells_per_day` shape the per-day model
//!   (`spellsPerDayModel.ts` `PER_DAY_ID`) and the print block (`per_day_id`) read; it emitted
//!   `spells_per_day`, which neither reads.
//!
//! Every expected number is transcribed from the pinned PCGen oracle's class level rows, literally:
//! Bard `core_rulebook/cr_classes.lst:30-49`, Skald `advanced_class_guide/acg_classes.lst:301-320`
//! (`CAST:` and `KNOWN:`; the CAST column's leading 0 is the 0-level column, which has no per-day
//! row). Skald's level-19 KNOWN row (`6,6,5,6,5,5,4`) is copied as the oracle has it.

use codex::rules_core::character_input::{CharacterClassLevel, CharacterInput, load_character_input_fixture};
use codex::rules_core::pilot_compute::{PilotBaseChassisComputation, compute_pilot_base_chassis};

const FIXTURE: &str = include_str!("../fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt");

/// `CAST:` per class level 1-20, spell levels 1+ (shared by Bard and Skald: the two rows are equal).
const CAST: [&[i16]; 20] = [
    &[1],
    &[2],
    &[3],
    &[3, 1],
    &[4, 2],
    &[4, 3],
    &[4, 3, 1],
    &[4, 4, 2],
    &[5, 4, 3],
    &[5, 4, 3, 1],
    &[5, 4, 4, 2],
    &[5, 5, 4, 3],
    &[5, 5, 4, 3, 1],
    &[5, 5, 4, 4, 2],
    &[5, 5, 5, 4, 3],
    &[5, 5, 5, 4, 3, 1],
    &[5, 5, 5, 4, 4, 2],
    &[5, 5, 5, 5, 4, 3],
    &[5, 5, 5, 5, 5, 4],
    &[5, 5, 5, 5, 5, 5],
];

/// Bard `KNOWN:` per class level 1-20, spell levels 0+.
const BARD_KNOWN: [&[i16]; 20] = [
    &[4, 2],
    &[5, 3],
    &[6, 4],
    &[6, 4, 2],
    &[6, 4, 3],
    &[6, 4, 4],
    &[6, 5, 4, 2],
    &[6, 5, 4, 3],
    &[6, 5, 4, 4],
    &[6, 5, 5, 4, 2],
    &[6, 6, 5, 4, 3],
    &[6, 6, 5, 4, 4],
    &[6, 6, 5, 5, 4, 2],
    &[6, 6, 6, 5, 4, 3],
    &[6, 6, 6, 5, 4, 4],
    &[6, 6, 6, 5, 5, 4, 2],
    &[6, 6, 6, 6, 5, 4, 3],
    &[6, 6, 6, 6, 5, 4, 4],
    &[6, 6, 6, 6, 5, 5, 4],
    &[6, 6, 6, 6, 6, 5, 5],
];

fn compute(class_name: &str, level: u8) -> PilotBaseChassisComputation {
    let loaded = load_character_input_fixture(FIXTURE);
    let mut input: CharacterInput = loaded.character_input.expect("the shared fixture loads");
    input.chosen.class_levels = vec![CharacterClassLevel { class_id: format!("class:{class_name}"), level }];
    compute_pilot_base_chassis(&input)
}

/// `(spell level, value)` of every row whose id is `<prefix><spell level>`, in spell-level order.
fn rows(computation: &PilotBaseChassisComputation, prefix: &str) -> Vec<(usize, i16)> {
    let mut found: Vec<(usize, i16)> = computation
        .explanations
        .iter()
        .filter_map(|e| Some((e.id.strip_prefix(prefix)?.parse().ok()?, e.value)))
        .collect();
    found.sort();
    found
}

fn from_one(values: &[i16]) -> Vec<(usize, i16)> {
    values.iter().enumerate().map(|(i, v)| (i + 1, *v)).collect()
}

fn from_zero(values: &[i16]) -> Vec<(usize, i16)> {
    values.iter().enumerate().map(|(i, v)| (i, *v)).collect()
}

#[test]
fn bard_per_day_and_known_rows_match_the_class_table_at_every_level() {
    for level in 1..=20u8 {
        let computation = compute("bard", level);
        let row = usize::from(level - 1);
        assert_eq!(
            rows(&computation, "class_chassis.bard.spontaneous.base_spells_per_day.spell_level_"),
            from_one(CAST[row]),
            "bard {level}: base per day"
        );
        assert_eq!(
            rows(&computation, "class_chassis.bard.spontaneous.total_spells_per_day.spell_level_")
                .into_iter()
                .map(|(spell_level, _)| spell_level)
                .collect::<Vec<_>>(),
            (1..=CAST[row].len()).collect::<Vec<_>>(),
            "bard {level}: a total per-day row for every spell level cast"
        );
        assert_eq!(
            rows(&computation, "class_chassis.bard.spontaneous.spells_known.spell_level_"),
            from_zero(BARD_KNOWN[row]),
            "bard {level}: spells known"
        );
        let access = computation
            .explanations
            .iter()
            .find(|e| e.id == "class_chassis.bard.spontaneous.spell_level_access")
            .expect("bard access row");
        assert_eq!(usize::try_from(access.value).unwrap(), CAST[row].len(), "bard {level}: highest spell level");
    }
}

#[test]
fn skald_per_day_rows_match_the_class_table_at_every_level() {
    for level in 1..=20u8 {
        let computation = compute("skald", level);
        assert_eq!(
            rows(&computation, "class_chassis.skald.spontaneous.base_spells_per_day.spell_level_"),
            from_one(CAST[usize::from(level - 1)]),
            "skald {level}: base per day"
        );
    }
}

#[test]
fn bloodrager_per_day_rows_use_the_base_shape_the_surfaces_read() {
    for level in [4u8, 10, 20] {
        let computation = compute("bloodrager", level);
        let base = rows(&computation, "class_spell.acg.bloodrager.base_spells_per_day.spell_level_");
        assert!(!base.is_empty(), "bloodrager {level}: no base_spells_per_day row");
        assert!(
            rows(&computation, "class_spell.acg.bloodrager.spells_per_day.spell_level_").is_empty(),
            "bloodrager {level}: a per-day row in the unread `spells_per_day` shape"
        );
    }
    // acg_classes.lst:79 (level 20): CAST:0,4,4,3,2.
    assert_eq!(
        rows(&compute("bloodrager", 20), "class_spell.acg.bloodrager.base_spells_per_day.spell_level_"),
        vec![(1, 4), (2, 4), (3, 3), (4, 2)]
    );
}
