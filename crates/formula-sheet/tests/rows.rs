//! A whole pack's explanation rows `{id, label, value, parts}`: every ability, derived value,
//! track side and slot container a character has, computed from the pack's records and the
//! character's choices. The example pack's sample character must give the rows written in
//! docs/packs/example_expected_rows.json. Every other record here is invented.

use std::path::Path;

use formula_sheet::{Character, Row, pack_rows};
use serde_json::{Value, json};

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// Every `<kind>.json` array at the top of a pack source folder, as one record list.
fn records_of(dir: &Path) -> Vec<Value> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .expect("a pack source folder")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json") && !p.ends_with("MANIFEST.json"))
        .collect();
    files.sort();
    files
        .iter()
        .flat_map(|p| {
            let v: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
            v.as_array().cloned().unwrap_or_default()
        })
        .collect()
}

fn character(v: Value) -> Character {
    serde_json::from_value(v).unwrap()
}

fn row<'a>(rows: &'a [Row], id: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

#[test]
fn rows_example_sample_character_gives_the_expected_rows() {
    let expected: Value = serde_json::from_slice(
        &std::fs::read(root().join("docs/packs/example_expected_rows.json")).unwrap(),
    )
    .unwrap();
    let records = records_of(&root().join("docs/packs/example"));
    let sheet = pack_rows(&records, &character(expected["character"].clone()));
    assert_eq!(sheet.errors, Vec::<String>::new());
    let want: Vec<Row> = serde_json::from_value(expected["rows"].clone()).unwrap();
    assert_eq!(sheet.rows, want);
}

fn base_pack() -> Vec<Value> {
    vec![
        json!({"kind": "ability", "name": "Grit", "abbreviation": "GRT"}),
        json!({"kind": "ability", "name": "Wits", "abbreviation": "WIT"}),
        json!({"kind": "derived_value", "name": "Guard", "formula": "6 + GRT", "formula_text": "6 + Grit"}),
    ]
}

#[test]
fn rows_effect_of_a_picked_record_is_a_part_of_its_target() {
    let mut pack = base_pack();
    pack.push(json!({"kind": "calling", "name": "Warden", "effects": [
        {"target": "GRT", "op": "add", "value": 1},
        {"target": "Guard", "op": "add", "value": 2, "when": "WIT > 5"}
    ]}));
    pack.push(
        json!({"kind": "creation_step", "name": "Start", "order": 1, "pieces": [
            {"piece": "pick_list", "name": "Calling", "from": {"kind": "calling"}}
        ]}),
    );
    let c =
        character(json!({"abilities": {"Grit": 3, "Wits": 2}, "picks": {"Calling": ["Warden"]}}));
    let sheet = pack_rows(&pack, &c);
    assert_eq!(sheet.errors, Vec::<String>::new());
    let grit = row(&sheet.rows, "Grit");
    assert_eq!(grit.value, "4");
    assert_eq!(
        serde_json::to_value(&grit.parts).unwrap(),
        json!([{"label": "chosen", "value": "3"}, {"label": "Warden", "value": "+1"}])
    );
    // Guard reads the raised Grit; the `when` on its own effect does not hold.
    let guard = row(&sheet.rows, "Guard");
    assert_eq!(guard.value, "10");
    assert_eq!(guard.parts.len(), 1);
}

#[test]
fn rows_unpicked_record_gives_no_effect() {
    let mut pack = base_pack();
    pack.push(json!({"kind": "calling", "name": "Warden", "effects": [{"target": "Grit", "op": "set", "value": 9}]}));
    let sheet = pack_rows(
        &pack,
        &character(json!({"abilities": {"Grit": 3, "Wits": 2}})),
    );
    assert_eq!(row(&sheet.rows, "Grit").value, "3");
}

#[test]
fn rows_by_choice_takes_the_formula_of_the_chosen_record() {
    let mut pack = base_pack();
    pack.push(json!({"kind": "path", "name": "Seer"}));
    pack.push(json!({"kind": "path", "name": "Brute"}));
    pack.push(
        json!({"kind": "creation_step", "name": "Start", "order": 1, "pieces": [
            {"piece": "pick_list", "name": "Path", "from": {"kind": "path"}}
        ]}),
    );
    pack.push(
        json!({"kind": "derived_value", "name": "Focus", "by_choice": {"step": "Path",
        "formulas": {"Seer": "WIT * 2", "Brute": "GRT * 2"}}}),
    );
    let c = character(json!({"abilities": {"Grit": 3, "Wits": 2}, "picks": {"Path": ["Seer"]}}));
    let sheet = pack_rows(&pack, &c);
    let focus = row(&sheet.rows, "Focus");
    assert_eq!(focus.value, "4");
    assert_eq!(focus.parts[0].label, "Seer: WIT * 2");
}

#[test]
fn rows_derived_minimum_raises_the_value_and_says_so() {
    let mut pack = base_pack();
    pack.push(
        json!({"kind": "derived_value", "name": "Reach", "formula": "GRT - 5", "minimum": 1}),
    );
    let sheet = pack_rows(
        &pack,
        &character(json!({"abilities": {"Grit": 3, "Wits": 2}})),
    );
    let reach = row(&sheet.rows, "Reach");
    assert_eq!(reach.value, "1");
    assert_eq!(reach.parts.last().unwrap().label, "minimum");
}

#[test]
fn rows_derived_values_compute_in_any_order() {
    let mut pack = base_pack();
    // Ward reads Guard, which is listed after it.
    pack.insert(
        0,
        json!({"kind": "derived_value", "name": "Ward", "formula": "Guard + 1"}),
    );
    let sheet = pack_rows(
        &pack,
        &character(json!({"abilities": {"Grit": 3, "Wits": 2}})),
    );
    assert_eq!(sheet.errors, Vec::<String>::new());
    assert_eq!(row(&sheet.rows, "Ward").value, "10");
    assert_eq!(
        sheet.rows[0].id, "Grit",
        "abilities come first, in pack order"
    );
}

#[test]
fn rows_a_loop_or_an_unknown_name_is_an_error_not_a_hang() {
    let mut pack = base_pack();
    pack.push(json!({"kind": "derived_value", "name": "A", "formula": "B + 1"}));
    pack.push(json!({"kind": "derived_value", "name": "B", "formula": "A + 1"}));
    pack.push(json!({"kind": "derived_value", "name": "C", "formula": "nothing_here"}));
    let sheet = pack_rows(
        &pack,
        &character(json!({"abilities": {"Grit": 3, "Wits": 2}})),
    );
    assert_eq!(sheet.errors.len(), 3, "{:?}", sheet.errors);
    assert!(sheet.errors.iter().any(|e| e.contains("nothing_here")));
    assert_eq!(
        row(&sheet.rows, "Guard").value,
        "9",
        "the rest still computes"
    );
}

#[test]
fn rows_a_die_formula_is_print_text() {
    let mut pack = base_pack();
    pack.push(json!({"kind": "derived_value", "name": "Dodge", "formula": "d20 + WIT"}));
    let sheet = pack_rows(
        &pack,
        &character(json!({"abilities": {"Grit": 3, "Wits": 2}})),
    );
    assert_eq!(row(&sheet.rows, "Dodge").value, "d20 + 2");
}

#[test]
fn rows_over_full_container_is_a_warning_row() {
    let mut pack = base_pack();
    pack.push(json!({"kind": "slot_container", "name": "Belt", "slots": 1, "accepts": ["item"]}));
    pack.push(json!({"kind": "item", "name": "Knife", "slot": "Belt", "slot_cost": 1}));
    pack.push(json!({"kind": "item", "name": "Pouch", "slot": "Belt", "slot_cost": 1}));
    pack.push(
        json!({"kind": "creation_step", "name": "Gear", "order": 1, "pieces": [
            {"piece": "pick_list", "name": "Gear", "from": {"kind": "item"}}
        ]}),
    );
    let c = character(
        json!({"abilities": {"Grit": 3, "Wits": 2}, "picks": {"Gear": ["Knife", "Pouch"]}}),
    );
    let sheet = pack_rows(&pack, &c);
    assert_eq!(row(&sheet.rows, "Belt.used").value, "2");
    let warning = row(&sheet.rows, "Belt.warning.1");
    assert_eq!(warning.value, "warning");
    assert_eq!(warning.label, "Belt holds 2 slots of gear; it has 1");
}

#[test]
fn rows_track_sides_and_an_effect_on_its_max() {
    let mut pack = base_pack();
    pack.push(json!({"kind": "track", "name": "Oil", "max": "GRT + 3", "start": "zero"}));
    pack.push(json!({"kind": "flaw", "name": "Leaky", "effects": [{"target": "Oil.max", "op": "add", "value": -2}]}));
    pack.push(
        json!({"kind": "creation_step", "name": "Start", "order": 1, "pieces": [
            {"piece": "pick_list", "name": "Flaw", "from": [{"kind": "flaw", "name": "Leaky"}]}
        ]}),
    );
    let c = character(
        json!({"abilities": {"Grit": 3, "Wits": 2}, "picks": {"Flaw": ["Leaky"]},
        "track_current": {"Oil": 9}}),
    );
    let sheet = pack_rows(&pack, &c);
    assert_eq!(row(&sheet.rows, "Oil.max").value, "4");
    assert_eq!(
        row(&sheet.rows, "Oil.current").value,
        "4",
        "kept within the max"
    );
}

/// The parts of `id` when the picked record Warden carries `effects` (Grit 3, so Guard's base is 9).
fn parts_with(pack: Vec<Value>, effects: Value, id: &str) -> (String, Value) {
    let mut pack = pack;
    pack.push(json!({"kind": "calling", "name": "Warden", "effects": effects}));
    pack.push(
        json!({"kind": "creation_step", "name": "Start", "order": 1, "pieces": [
            {"piece": "pick_list", "name": "Calling", "from": {"kind": "calling"}}
        ]}),
    );
    let c =
        character(json!({"abilities": {"Grit": 3, "Wits": 2}, "picks": {"Calling": ["Warden"]}}));
    let sheet = pack_rows(&pack, &c);
    assert_eq!(sheet.errors, Vec::<String>::new());
    let r = row(&sheet.rows, id);
    (r.value.clone(), serde_json::to_value(&r.parts).unwrap())
}

#[test]
fn rows_effect_cap_that_binds_is_a_part() {
    let got = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "add", "value": 5, "cap": 12}]),
        "Guard",
    );
    assert_eq!(
        got,
        (
            "12".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "+5"},
                {"label": "cap", "value": "12"}])
        )
    );
}

#[test]
fn rows_effect_minimum_that_binds_is_a_part() {
    let got = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "add", "value": -8, "minimum": 6}]),
        "Guard",
    );
    assert_eq!(
        got,
        (
            "6".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "-8"},
                {"label": "minimum", "value": "6"}])
        )
    );
}

#[test]
fn rows_effect_cap_that_does_not_bind_is_no_part() {
    let got = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "add", "value": 1, "cap": 12}]),
        "Guard",
    );
    assert_eq!(
        got,
        (
            "10".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "+1"}])
        )
    );
}

#[test]
fn rows_two_sets_show_only_the_set_that_counts() {
    let got = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "set", "value": 3}, {"target": "Guard", "op": "set", "value": 7}]),
        "Guard",
    );
    assert_eq!(
        got,
        (
            "7".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "= 7"}])
        )
    );
}

#[test]
fn rows_track_max_cap_that_binds_is_a_part() {
    let mut pack = base_pack();
    pack.push(json!({"kind": "track", "name": "Oil", "max": "GRT + 3"}));
    let got = parts_with(
        pack,
        json!([{"target": "Oil.max", "op": "add", "value": 4, "cap": 8}]),
        "Oil.max",
    );
    assert_eq!(
        got,
        (
            "8".into(),
            json!([{"label": "GRT + 3", "value": "6"}, {"label": "Warden", "value": "+4"},
                {"label": "cap", "value": "8"}])
        )
    );
}

#[test]
fn rows_cap_and_minimum_that_both_bind_show_both_and_the_minimum_wins() {
    let got = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "add", "value": 1, "cap": 8, "minimum": 10}]),
        "Guard",
    );
    assert_eq!(
        got,
        (
            "10".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "+1"},
                {"label": "cap", "value": "8"}, {"label": "minimum", "value": "10"}])
        )
    );
}

#[test]
fn rows_bound_under_a_when_that_does_not_hold_is_no_part() {
    let got = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "add", "value": 5, "cap": 8, "when": "WIT > 5"}]),
        "Guard",
    );
    assert_eq!(
        got,
        ("9".into(), json!([{"label": "6 + Grit", "value": "9"}]))
    );
}

#[test]
fn rows_highest_stacking_shows_the_largest_add_and_still_applies_every_bound() {
    let mut pack = base_pack();
    pack[2]["stacking"] = json!("highest");
    let got = parts_with(
        pack,
        json!([{"target": "Guard", "op": "add", "value": 1, "cap": 11},
               {"target": "Guard", "op": "add", "value": 4}]),
        "Guard",
    );
    assert_eq!(
        got,
        (
            "11".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "+4"},
                {"label": "cap", "value": "11"}])
        )
    );
}

#[test]
fn rows_two_sets_of_equal_value_show_one_set_part() {
    let got = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "set", "value": 7}, {"target": "Guard", "op": "set", "value": 7}]),
        "Guard",
    );
    assert_eq!(
        got,
        (
            "7".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "= 7"}])
        )
    );
}

#[test]
fn rows_bound_written_as_a_formula_shows_its_computed_value() {
    let cap = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "add", "value": 5, "cap": "GRT + 4"}]),
        "Guard",
    );
    assert_eq!(
        cap,
        (
            "7".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "+5"},
                {"label": "cap", "value": "7"}])
        )
    );
    let minimum = parts_with(
        base_pack(),
        json!([{"target": "Guard", "op": "add", "value": -8, "minimum": "WIT * 2"}]),
        "Guard",
    );
    assert_eq!(
        minimum,
        (
            "4".into(),
            json!([{"label": "6 + Grit", "value": "9"}, {"label": "Warden", "value": "-8"},
                {"label": "minimum", "value": "4"}])
        )
    );
}

/// Local only: Pack A's checkout at `$CODEX_PACK_A_DIR` (read, never written). A sample build
/// sets each ability to the middle of its range and makes the first choice of every by_choice;
/// every derived value with a formula must compute. Prints counts only, never Pack A content.
#[test]
#[ignore = "local: reads Pack A from $CODEX_PACK_A_DIR"]
fn rows_pack_a_formulas_compute_for_a_sample_build() {
    let dir = std::env::var("CODEX_PACK_A_DIR").expect("CODEX_PACK_A_DIR is set");
    let records = records_of(&Path::new(&dir).join("src"));
    let mut c = Character::default();
    for a in records.iter().filter(|r| r["kind"] == "ability") {
        let (lo, hi) = (
            a["range_min"].as_i64().unwrap_or(0),
            a["range_max"].as_i64().unwrap_or(0),
        );
        c.abilities
            .insert(a["name"].as_str().unwrap().into(), (lo + hi) / 2);
    }
    let formulas: Vec<&Value> = records
        .iter()
        .filter(|r| {
            r["kind"] == "derived_value"
                && (r.get("formula").is_some() || r.get("by_choice").is_some())
        })
        .collect();
    for r in &formulas {
        if let Some(bc) = r.get("by_choice") {
            let first = bc["formulas"]
                .as_object()
                .unwrap()
                .keys()
                .next()
                .unwrap()
                .clone();
            c.picks
                .insert(bc["step"].as_str().unwrap().into(), vec![first]);
        }
    }
    let sheet = pack_rows(&records, &c);
    let computed = formulas
        .iter()
        .filter(|r| {
            sheet
                .rows
                .iter()
                .any(|row| Some(row.id.as_str()) == r["name"].as_str())
        })
        .count();
    println!(
        "Pack A: {} derived values with a formula; {computed} computed; {} errors",
        formulas.len(),
        sheet.errors.len()
    );
    assert_eq!(computed, formulas.len(), "{} errors", sheet.errors.len());
}
