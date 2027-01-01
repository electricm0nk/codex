//! The casting rows the Spells tab, the add-spell windows and the printed spell page read, for the
//! seventeen casters whose class code emitted none: Inquisitor, Oracle, Summoner, Antipaladin (APG);
//! Adept (Core); Medium, Mesmerist, Occultist, Psychic, Psychic Detective, Spiritualist (Occult
//! Adventures); Magus (Ultimate Magic); the vigilante Warlock and Cabalist (Ultimate Intrigue); and
//! the bestiary racial casters Guardian Naga, Spirit Naga and Sorcerer/Cleric (Arcane).
//!
//! Each class is read at its first casting level: the first class level whose `CAST:` row opens a
//! spell slot (a 0-level column of 0 is cantrips cast at will, not a slot). Every expected number is
//! transcribed from the pinned PCGen oracle's class level rows (file and line beside each case).

use codex::rules_core::character_input::{CharacterClassLevel, CharacterInput, load_character_input_fixture};
use codex::rules_core::pilot_compute::{PilotBaseChassisComputation, compute_pilot_base_chassis};

const FIXTURE: &str = include_str!("../fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt");

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Knows,
    PreparesFromList,
    Spellbook,
}

/// (class, id prefix, first casting level, base per day by spell level, known by spell level, kind).
type Case = (&'static str, &'static str, u8, &'static [(usize, i16)], &'static [(usize, i16)], Kind);

const CASES: &[Case] = &[
    // apg_classes.lst:226 `4 CAST:0,0`
    ("antipaladin", "class_spell.apg.antipaladin", 4, &[(1, 0)], &[], Kind::PreparesFromList),
    // apg_classes.lst:65 `CAST:0,1 KNOWN:4+InquisitorKnownHack,2+InquisitorKnownHack` (the hack is 0)
    ("inquisitor", "class_spell.apg.inquisitor", 1, &[(1, 1)], &[(0, 4), (1, 2)], Kind::Knows),
    // apg_classes.lst:115 `CAST:0,3 KNOWN:4,2`
    ("oracle", "class_spell.apg.oracle", 1, &[(1, 3)], &[(0, 4), (1, 2)], Kind::Knows),
    // apg_classes.lst:149 `CAST:0,1 KNOWN:4,2`
    ("summoner", "class_spell.apg.summoner", 1, &[(1, 1)], &[(0, 4), (1, 2)], Kind::Knows),
    // b1_classes_race.lst:51 `12 CAST:0,6,6,6,4 KNOWN:8,5,4,3,2`
    (
        "guardian_naga",
        "class_spell.b1.guardian_naga",
        12,
        &[(1, 6), (2, 6), (3, 6), (4, 4)],
        &[(0, 8), (1, 5), (2, 4), (3, 3), (4, 2)],
        Kind::Knows,
    ),
    // ce_classes_race.lst:139 `CAST:5,3 KNOWN:4,2`
    ("sorcerer_cleric_arcane", "class_spell.ce.sorcerer_cleric_arcane", 1, &[(0, 5), (1, 3)], &[(0, 4), (1, 2)], Kind::Knows),
    // b1_classes_race.lst:61 `10 CAST:0,6,6,4 KNOWN:7,5,3,2`
    (
        "spirit_naga",
        "class_spell.b1.spirit_naga",
        10,
        &[(1, 6), (2, 6), (3, 4)],
        &[(0, 7), (1, 5), (2, 3), (3, 2)],
        Kind::Knows,
    ),
    // cr_classes.lst:504 `CAST:3,1`
    ("adept", "class_spell.crb.adept", 1, &[(0, 3), (1, 1)], &[], Kind::PreparesFromList),
    // oa_classes.lst:26 `4 CAST:0,1 KNOWN:4,2` (levels 1-3 are `CAST:0`: knacks only)
    ("medium", "class_spell.oa.medium", 4, &[(1, 1)], &[(0, 4), (1, 2)], Kind::Knows),
    // oa_classes.lst:53 `CAST:0,1 KNOWN:4,2`
    ("mesmerist", "class_spell.oa.mesmerist", 1, &[(1, 1)], &[(0, 4), (1, 2)], Kind::Knows),
    // oa_classes.lst:85 `CAST:0,1`; known: one spell per spell level per implement school, and the
    // school count is `2+((OccultistLVL+2)/4)` = 2 at level 1 (oa_abilities_class.lst:983)
    ("occultist", "class_spell.oa.occultist", 1, &[(1, 1)], &[(0, 2), (1, 2)], Kind::Knows),
    // oa_classes.lst:118 `CAST:0,3 KNOWN:4,2`
    ("psychic", "class_spell.oa.psychic", 1, &[(1, 3)], &[(0, 4), (1, 2)], Kind::Knows),
    // oa_classes.lst:195 `CAST:0,1 KNOWN:4,2`
    ("psychic_detective", "class_spell.oa.psychic_detective", 1, &[(1, 1)], &[(0, 4), (1, 2)], Kind::Knows),
    // oa_classes.lst:151 `CAST:0,1 KNOWN:4,2`
    ("spiritualist", "class_spell.oa.spiritualist", 1, &[(1, 1)], &[(0, 4), (1, 2)], Kind::Knows),
    // ui_classes.lst:47 `CAST:3,1`
    ("vcabalist", "class_spell.ui.vcabalist", 1, &[(0, 3), (1, 1)], &[], Kind::Spellbook),
    // ui_classes.lst:20 `CAST:3,1`
    ("vwarlock", "class_spell.ui.vwarlock", 1, &[(0, 3), (1, 1)], &[], Kind::Spellbook),
    // um_classes.lst:15 `CAST:3,1`
    ("magus", "class_spell.um.magus", 1, &[(0, 3), (1, 1)], &[], Kind::Spellbook),
];

fn compute(class_name: &str, level: u8) -> PilotBaseChassisComputation {
    let loaded = load_character_input_fixture(FIXTURE);
    let mut input: CharacterInput = loaded.character_input.expect("the shared fixture loads");
    input.chosen.class_levels = vec![CharacterClassLevel { class_id: format!("class:{class_name}"), level }];
    compute_pilot_base_chassis(&input)
}

/// `(spell level, value)` of every row whose id is `<prefix>.<family>.spell_level_<n>`.
fn rows(computation: &PilotBaseChassisComputation, prefix: &str, family: &str) -> Vec<(usize, i16)> {
    let head = format!("{prefix}.{family}.spell_level_");
    let mut found: Vec<(usize, i16)> = computation
        .explanations
        .iter()
        .filter_map(|row| Some((row.id.strip_prefix(&head)?.parse().ok()?, row.value)))
        .collect();
    found.sort();
    found
}

#[test]
fn each_tabled_caster_reads_its_per_day_rows_at_its_first_casting_level() {
    let mut wrong = Vec::new();
    for &(class, prefix, level, per_day, known, kind) in CASES {
        let computation = compute(class, level);
        let base = rows(&computation, prefix, "base_spells_per_day");
        if base != per_day {
            wrong.push(format!("{class} {level}: base per day {base:?}, expected {per_day:?}"));
        }
        let total: Vec<usize> = rows(&computation, prefix, "total_spells_per_day").into_iter().map(|(n, _)| n).collect();
        let expected_levels: Vec<usize> = per_day.iter().map(|(n, _)| *n).collect();
        if total != expected_levels {
            wrong.push(format!("{class} {level}: total per day at spell levels {total:?}, expected {expected_levels:?}"));
        }
        let read_known = rows(&computation, prefix, "spells_known");
        if read_known != known {
            wrong.push(format!("{class} {level}: spells known {read_known:?}, expected {known:?}"));
        }
        let book = computation.explanations.iter().filter(|row| row.id.starts_with(&format!("{prefix}.spellbook_size."))).count();
        if (kind == Kind::Spellbook) != (book > 0) {
            wrong.push(format!("{class} {level}: {book} spellbook-size rows for a {kind:?} caster"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The table holds past its last row: a level-20 class reads its level-20 row, and the bestiary
/// classes (one row each) keep it at every higher level.
#[test]
fn tabled_casters_read_their_last_row_at_level_20() {
    // apg_classes.lst:84 `CAST:0,5,5,5,5,5,5`; um_classes.lst:34 the same; b1_classes_race.lst:51.
    for (class, prefix, expected) in [
        ("inquisitor", "class_spell.apg.inquisitor", vec![(1, 5), (2, 5), (3, 5), (4, 5), (5, 5), (6, 5)]),
        ("magus", "class_spell.um.magus", vec![(0, 5), (1, 5), (2, 5), (3, 5), (4, 5), (5, 5), (6, 5)]),
        ("guardian_naga", "class_spell.b1.guardian_naga", vec![(1, 6), (2, 6), (3, 6), (4, 4)]),
    ] {
        assert_eq!(rows(&compute(class, 20), prefix, "base_spells_per_day"), expected, "{class} 20");
    }
    // Occultist implement schools at 20: 2 + (20 + 2) / 4 = 7 per spell level 0-6.
    assert_eq!(rows(&compute("occultist", 20), "class_spell.oa.occultist", "spells_known"), (0..=6).map(|n| (n, 7)).collect::<Vec<_>>());
}

/// Below its first casting level a class has no per-day row; the Medium's knacks (levels 1-3) are
/// known but have no daily number.
#[test]
fn a_tabled_caster_below_its_first_slot_has_no_per_day_row() {
    let medium = compute("medium", 1);
    assert_eq!(rows(&medium, "class_spell.oa.medium", "base_spells_per_day"), vec![]);
    assert_eq!(rows(&medium, "class_spell.oa.medium", "spells_known"), vec![(0, 2)]);
    assert_eq!(rows(&compute("antipaladin", 3), "class_spell.apg.antipaladin", "base_spells_per_day"), vec![]);
}
