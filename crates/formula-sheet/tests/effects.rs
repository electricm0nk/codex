//! An effect of record.schema.json `$defs/effect` changes one value of a character: one case per
//! field (`target`, `op` add and set, `value`, `when`, `cap`, `minimum`) and per stacking rule
//! (`sum`, `highest`), on an invented character.

use formula_sheet::{Effect, Num, Stacking, apply_effects};

fn read(name: &str) -> Option<Num> {
    let v = match name {
        "GRT" => 4,
        "Oil.current" => 2,
        _ => return None,
    };
    Some(Num::from(v))
}

fn effect(target: &str, op: &str, value: &str) -> Effect {
    Effect::new(target, op, value, None, None, None).unwrap()
}

fn on_reach(base: i64, effects: &[Effect], stacking: Stacking) -> Num {
    apply_effects("Reach", Num::from(base), effects, stacking, &read).unwrap()
}

#[test]
fn effect_target_changes_only_the_value_it_names() {
    let effects = [effect("Reach", "add", "2"), effect("Guard", "add", "5")];
    assert_eq!(on_reach(3, &effects, Stacking::Sum), Num::from(5));
}

#[test]
fn effect_op_add_adds_its_value_to_the_base() {
    assert_eq!(
        on_reach(3, &[effect("Reach", "add", "-2")], Stacking::Sum),
        Num::from(1)
    );
}

#[test]
fn effect_op_set_replaces_the_base_before_adds() {
    let effects = [effect("Reach", "add", "1"), effect("Reach", "set", "6")];
    assert_eq!(on_reach(3, &effects, Stacking::Sum), Num::from(7));
}

#[test]
fn effect_op_other_than_add_or_set_is_refused() {
    let err = Effect::new("Reach", "multiply", "2", None, None, None).unwrap_err();
    assert_eq!(err, "an effect's op is add or set");
}

#[test]
fn effect_value_is_a_formula_read_from_the_character() {
    let effects = [effect("Reach", "add", "GRT / 2")];
    assert_eq!(on_reach(3, &effects, Stacking::Sum), Num::from(5));
}

#[test]
fn effect_value_cap_or_minimum_holding_a_die_is_refused() {
    let die = "a die in an effect's value, cap or minimum: the engine never rolls";
    assert_eq!(
        Effect::new("Reach", "add", "d6", None, None, None).unwrap_err(),
        die
    );
    assert_eq!(
        Effect::new("Reach", "add", "1", None, Some("d6 + 2"), None).unwrap_err(),
        die
    );
    assert_eq!(
        Effect::new("Reach", "add", "1", None, None, Some("d4")).unwrap_err(),
        die
    );
}

#[test]
fn effect_when_applies_the_effect_only_while_it_holds() {
    let low = Effect::new("Reach", "add", "3", Some("Oil.current < 3"), None, None).unwrap();
    let high = Effect::new("Reach", "add", "10", Some("Oil.current >= 3"), None, None).unwrap();
    assert_eq!(on_reach(1, &[low, high], Stacking::Sum), Num::from(4));
}

#[test]
fn effect_when_without_a_comparison_is_refused() {
    assert!(Effect::new("Reach", "add", "1", Some("GRT"), None, None).is_err());
}

#[test]
fn effect_cap_holds_the_result_at_or_below_it() {
    let capped = Effect::new("Reach", "add", "5", None, Some("GRT + 2"), None).unwrap();
    assert_eq!(on_reach(3, &[capped], Stacking::Sum), Num::from(6));
}

#[test]
fn effect_minimum_holds_the_result_at_or_above_it() {
    let lowered = Effect::new("Reach", "add", "-1", None, None, Some("1")).unwrap();
    assert_eq!(
        on_reach(1, std::slice::from_ref(&lowered), Stacking::Sum),
        Num::from(1)
    );
    assert_eq!(on_reach(4, &[lowered], Stacking::Sum), Num::from(3));
}

#[test]
fn effect_cap_or_minimum_of_an_effect_whose_when_fails_does_not_apply() {
    let off = Effect::new("Reach", "add", "0", Some("GRT > 9"), Some("1"), None).unwrap();
    assert_eq!(on_reach(5, &[off], Stacking::Sum), Num::from(5));
}

#[test]
fn effect_stacking_sum_adds_every_effect() {
    let effects = [effect("Reach", "add", "2"), effect("Reach", "add", "3")];
    assert_eq!(on_reach(1, &effects, Stacking::Sum), Num::from(6));
}

#[test]
fn effect_stacking_highest_counts_only_the_largest_add() {
    let effects = [effect("Reach", "add", "2"), effect("Reach", "add", "3")];
    assert_eq!(on_reach(1, &effects, Stacking::Highest), Num::from(4));
}

#[test]
fn effect_stacking_parses_from_the_schema_words_and_defaults_to_sum() {
    assert_eq!("sum".parse::<Stacking>(), Ok(Stacking::Sum));
    assert_eq!("highest".parse::<Stacking>(), Ok(Stacking::Highest));
    assert!("lowest".parse::<Stacking>().is_err());
    assert_eq!(Stacking::default(), Stacking::Sum);
}

#[test]
fn effect_value_reading_an_unknown_name_is_an_error() {
    let err = apply_effects(
        "Reach",
        Num::from(1),
        &[effect("Reach", "add", "Nope")],
        Stacking::Sum,
        &read,
    )
    .unwrap_err();
    assert_eq!(err, formula_sheet::ComputeError::UnknownName("Nope".into()));
}
