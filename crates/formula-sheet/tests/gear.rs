//! Gear and slot containers of kinds/slot_container.schema.json and kinds/item.schema.json: a
//! container's slots compute from a number or a formula; the worn items that name it fill it by
//! their slot_cost; a formula reads a field of the gear worn in it (`<slot>.<field>`); an
//! over-full container or an item of a kind it does not accept is a warning row, not an error.
//! An invented character and invented gear throughout.

use formula_sheet::{Computed, Num, SlotContainer, Worn, parse};

fn read(name: &str) -> Option<Num> {
    match name {
        "GRT" => Some(Num::from(3)),
        _ => None,
    }
}

fn worn(name: &str, slot: &str, cost: u32, values: &[(&str, i64)]) -> Worn {
    Worn {
        kind: "item".into(),
        name: name.into(),
        slot: slot.into(),
        slot_cost: cost,
        values: values
            .iter()
            .map(|(k, v)| (k.to_string(), Num::from(*v)))
            .collect(),
    }
}

fn frame() -> SlotContainer {
    SlotContainer::new("Pack Frame", "4", &["item"]).unwrap()
}

#[test]
fn gear_slots_as_a_number_or_a_formula_compute() {
    let plain = frame().compute(&[], &read).unwrap();
    assert_eq!(plain.slots, Num::from(4));
    let formula = SlotContainer::new("Pack Frame", "GRT + 1", &["item"])
        .unwrap()
        .compute(&[], &read)
        .unwrap();
    assert_eq!(formula.slots, Num::from(4));
}

#[test]
fn gear_slots_holding_a_die_or_accepting_nothing_is_refused() {
    assert_eq!(
        SlotContainer::new("Pack Frame", "d4", &["item"]).unwrap_err(),
        "a die in a container's slots: the engine never rolls"
    );
    assert_eq!(
        SlotContainer::new("Pack Frame", "4", &[]).unwrap_err(),
        "a container accepts at least one kind"
    );
}

#[test]
fn gear_worn_items_fill_their_container_by_slot_cost() {
    let gear = [
        worn("Lamp", "Pack Frame", 1, &[]),
        worn("Rope", "Pack Frame", 2, &[]),
        worn("Hat", "Head", 1, &[]),
    ];
    let v = frame().compute(&gear, &read).unwrap();
    assert_eq!(v.used, Num::from(3));
    assert!(v.warnings.is_empty());
}

#[test]
fn gear_over_full_container_is_a_warning_row_not_an_error() {
    let gear = [
        worn("Lamp", "Pack Frame", 1, &[("light", 2)]),
        worn("Rope", "Pack Frame", 2, &[]),
        worn("Tent", "Pack Frame", 2, &[]),
    ];
    let v = frame().compute(&gear, &read).unwrap();
    assert_eq!((v.used, v.slots), (Num::from(5), Num::from(4)));
    assert_eq!(
        v.warnings,
        vec!["Pack Frame holds 5 slots of gear; it has 4".to_string()]
    );
    assert_eq!(v.read("Pack_Frame.light"), Some(Num::from(2)));
}

#[test]
fn gear_of_a_kind_the_container_does_not_accept_is_a_warning_and_fills_nothing() {
    let mut charm = worn("Charm", "Pack Frame", 1, &[("light", 5)]);
    charm.kind = "trinket".into();
    let v = frame().compute(&[charm], &read).unwrap();
    assert_eq!(v.used, Num::from(0));
    assert_eq!(v.read("Pack_Frame.light"), Some(Num::from(0)));
    assert_eq!(
        v.warnings,
        vec!["Charm is a trinket; Pack Frame takes item".to_string()]
    );
}

#[test]
fn gear_field_read_sums_the_worn_items_in_that_slot() {
    let gear = [
        worn("Lamp", "Pack Frame", 1, &[("light", 2)]),
        worn("Candle", "Pack Frame", 1, &[("light", 1)]),
        worn("Torch", "Hand", 1, &[("light", 4)]),
    ];
    let v = frame().compute(&gear, &read).unwrap();
    assert_eq!(v.read("Pack_Frame.light"), Some(Num::from(3)));
}

#[test]
fn gear_field_no_worn_item_carries_reads_zero() {
    let v = frame().compute(&[], &read).unwrap();
    assert_eq!(v.read("Pack_Frame.light"), Some(Num::from(0)));
}

#[test]
fn gear_read_answers_only_its_own_slot_fields() {
    let v = frame().compute(&[], &read).unwrap();
    assert_eq!(v.read("Pack_Frame"), None);
    assert_eq!(v.read("Pack Frame.light"), None);
    assert_eq!(v.read("Head.light"), None);
    assert_eq!(v.read("Pack_Frame.light.more"), None);
}

#[test]
fn gear_field_feeds_a_formula() {
    let v = frame()
        .compute(&[worn("Lamp", "Pack Frame", 1, &[("light", 2)])], &read)
        .unwrap();
    let both = |w: &str| v.read(w).or_else(|| read(w));
    let dark = parse("8 - Pack_Frame.light")
        .unwrap()
        .compute(&both)
        .unwrap();
    assert_eq!(dark, Computed::Number(Num::from(6)));
}

#[test]
fn gear_slots_naming_an_unknown_value_is_an_error() {
    let err = SlotContainer::new("Pack Frame", "WIT", &["item"])
        .unwrap()
        .compute(&[], &read)
        .unwrap_err();
    assert_eq!(err, formula_sheet::ComputeError::UnknownName("WIT".into()));
}
