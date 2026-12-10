//! A two-value track of kinds/track.schema.json: its max computes from a number or a formula and
//! is changed by effects on `<name>.max`; its current side starts at `max` or `zero`; a formula
//! reads either side (`<name>.current`, `<name>.max`, the bare name as the current side). An
//! invented character throughout.

use formula_sheet::{Computed, Effect, Num, Track, parse};

fn read(name: &str) -> Option<Num> {
    let v = match name {
        "GRT" => 4,
        "Level" => 2,
        _ => return None,
    };
    Some(Num::from(v))
}

fn effect(target: &str, value: &str) -> Effect {
    Effect::new(target, "add", value, None, None, None).unwrap()
}

#[test]
fn track_max_as_a_plain_number_is_that_number() {
    let t = Track::new("Oil", "6", None)
        .unwrap()
        .compute(None, &[], &read)
        .unwrap();
    assert_eq!(t.max, Num::from(6));
}

#[test]
fn track_max_as_a_formula_reads_the_character() {
    let t = Track::new("Oil", "GRT + Level * 2", None)
        .unwrap()
        .compute(None, &[], &read)
        .unwrap();
    assert_eq!(t.max, Num::from(8));
}

#[test]
fn track_max_holding_a_die_or_a_comparison_is_refused() {
    assert_eq!(
        Track::new("Oil", "d6 + GRT", None).unwrap_err(),
        "a die in a track's max: the engine never rolls"
    );
    assert_eq!(
        Track::new("Oil", "GRT > 2", None).unwrap_err(),
        "a comparison outside an effect's when"
    );
}

#[test]
fn track_start_max_or_absent_sets_current_to_the_max() {
    for start in [None, Some("max")] {
        let t = Track::new("Oil", "6", start)
            .unwrap()
            .compute(None, &[], &read)
            .unwrap();
        assert_eq!(t.current, Num::from(6));
    }
}

#[test]
fn track_start_zero_sets_current_to_zero() {
    let t = Track::new("Oil", "6", Some("zero"))
        .unwrap()
        .compute(None, &[], &read)
        .unwrap();
    assert_eq!(t.current, Num::from(0));
}

#[test]
fn track_start_other_than_max_or_zero_is_refused() {
    assert_eq!(
        Track::new("Oil", "6", Some("half")).unwrap_err(),
        "a track's start is max or zero"
    );
}

#[test]
fn track_max_is_lowered_by_an_effect_on_its_max_side() {
    let effects = [
        effect("Oil.max", "-2"),
        effect("Oil.current", "-5"),
        effect("Ash.max", "-1"),
    ];
    let t = Track::new("Oil", "6", None)
        .unwrap()
        .compute(None, &effects, &read)
        .unwrap();
    assert_eq!((t.max, t.current), (Num::from(4), Num::from(4)));
}

#[test]
fn track_current_written_on_the_character_is_kept_within_zero_and_max() {
    let oil = Track::new("Oil", "6", None).unwrap();
    let at = |c: i64| oil.compute(Some(Num::from(c)), &[], &read).unwrap().current;
    assert_eq!(
        (at(3), at(9), at(-1)),
        (Num::from(3), Num::from(6), Num::from(0))
    );
}

#[test]
fn track_reads_either_side_by_name() {
    let t = Track::new("Oil", "6", None)
        .unwrap()
        .compute(Some(Num::from(2)), &[], &read)
        .unwrap();
    assert_eq!(t.read("Oil.current"), Some(Num::from(2)));
    assert_eq!(t.read("Oil.max"), Some(Num::from(6)));
    assert_eq!(t.read("Oil"), Some(Num::from(2)));
    assert_eq!(t.read("Oil.other"), None);
    assert_eq!(t.read("Ash.max"), None);
}

#[test]
fn track_with_a_space_in_its_name_is_read_with_an_underscore() {
    let t = Track::new("Spare Oil", "3", None)
        .unwrap()
        .compute(None, &[], &read)
        .unwrap();
    assert_eq!(t.read("Spare_Oil.max"), Some(Num::from(3)));
    assert_eq!(t.read("Spare Oil.max"), None);
}

#[test]
fn track_sides_feed_a_formula_that_reads_both() {
    let t = Track::new("Oil", "6", None)
        .unwrap()
        .compute(Some(Num::from(2)), &[], &read)
        .unwrap();
    let both = |w: &str| t.read(w).or_else(|| read(w));
    let left = parse("Oil.max - Oil.current")
        .unwrap()
        .compute(&both)
        .unwrap();
    assert_eq!(left, Computed::Number(Num::from(4)));
}

#[test]
fn track_max_naming_an_unknown_value_is_an_error() {
    let err = Track::new("Oil", "WIT + 1", None)
        .unwrap()
        .compute(None, &[], &read)
        .unwrap_err();
    assert_eq!(err, formula_sheet::ComputeError::UnknownName("WIT".into()));
}
