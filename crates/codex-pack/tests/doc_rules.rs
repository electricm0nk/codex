//! Every rule the pack pages state outside the two rules tables is held by the checker:
//! the formula grammar of docs/packs/formulas.md (each shape of its Rejected table, a
//! comparison outside an effect's `when`, a value named by a function name or a die), the
//! build-step rules of build-steps.md (`order` unique, a piece's `name` unique in its step,
//! `from_choice` naming a pick list of this or an earlier step) and sheet-layout.md's
//! `track` pointer naming a track. Each planted break of the invented example pack gives
//! exactly one error line, at its field; the grammar's yes or no is checked against both
//! example tables of formulas.md.

use std::collections::BTreeMap;
use std::path::Path;

use codex_pack::{Pack, check, parse_formula};
use serde_json::{Value, json};

fn docs() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/packs")
}

/// The example pack's members, by their path in the pack.
fn example() -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    let root = docs().join("example");
    let mut out = BTreeMap::new();
    walk(&root, &root, &mut out);
    out
}

/// The report for the example pack with `plant` applied to one member's JSON.
fn planted(member: &str, plant: impl FnOnce(&mut Value)) -> Vec<String> {
    let mut members = example();
    let mut v: Value = serde_json::from_slice(&members[member]).unwrap();
    plant(&mut v);
    members.insert(member.to_string(), serde_json::to_vec(&v).unwrap());
    check(&Pack { members }).lines
}

fn formula(text: &'static str) -> impl FnOnce(&mut Value) {
    move |v| v[1]["formula"] = json!(text)
}

fn when(text: &'static str) -> impl FnOnce(&mut Value) {
    move |v| {
        v[1]["effects"] = json!([{ "target": "Stamina", "op": "add", "value": 1, "when": text }])
    }
}

/// A fourth ability abbreviated `abbr`, counted in the manifest.
fn fourth_ability(abbr: &str) -> Vec<String> {
    let mut members = example();
    let mut abilities: Value = serde_json::from_slice(&members["ability.json"]).unwrap();
    let mut a = abilities[2].clone();
    a["name"] = json!(format!("Luck {abbr}"));
    a["abbreviation"] = json!(abbr);
    abilities.as_array_mut().unwrap().push(a);
    let mut manifest: Value = serde_json::from_slice(&members["MANIFEST.json"]).unwrap();
    manifest["kinds"]["ability"] = json!(4);
    members.insert(
        "ability.json".into(),
        serde_json::to_vec(&abilities).unwrap(),
    );
    members.insert(
        "MANIFEST.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    check(&Pack { members }).lines
}

/// Exactly one line, at `member` and `field`, with a Fix.
fn one_error_at(lines: &[String], member: &str, field: &str) {
    assert_eq!(
        lines.len(),
        1,
        "want one error at {member} {field}, got {lines:#?}"
    );
    let line = &lines[0];
    assert!(line.starts_with(&format!("{member}:")), "{line}");
    assert!(line.contains(&format!(":{field}")), "{line}");
    assert!(line.contains(". Fix: "), "{line}");
}

#[test]
fn the_example_pack_and_a_comparison_in_a_when_pass() {
    assert_eq!(
        check(&Pack { members: example() }).lines,
        Vec::<String>::new()
    );
    assert_eq!(
        planted("derived_value.json", when("Oil.current < 3")),
        Vec::<String>::new()
    );
    assert_eq!(fourth_ability("LCK"), Vec::<String>::new());
}

#[test]
fn each_rejected_grammar_shape_is_one_error_at_its_formula() {
    for text in [
        "GRT +",
        "(GRT + WIT",
        "GRT WIT",
        "ceil(GRT, WIT)",
        "max(GRT)",
        "2 * d6",
        "ceil(d6 / 2)",
    ] {
        one_error_at(
            &planted("derived_value.json", formula(text)),
            "derived_value.json",
            "formula",
        );
    }
    one_error_at(
        &planted("derived_value.json", when("GRT < WIT < 3")),
        "derived_value.json",
        "effects/0/when",
    );
}

#[test]
fn a_comparison_outside_a_when_is_one_error() {
    let lines = planted("derived_value.json", formula("GRT < WIT"));
    one_error_at(&lines, "derived_value.json", "formula");
    assert!(lines[0].contains("comparison"), "{}", lines[0]);
}

#[test]
fn a_when_with_no_comparison_is_one_error() {
    let lines = planted("derived_value.json", when("Oil.current"));
    one_error_at(&lines, "derived_value.json", "effects/0/when");
    assert!(lines[0].contains("comparison"), "{}", lines[0]);
}

#[test]
fn a_die_in_a_number_field_is_one_error_and_a_die_in_a_derived_formula_passes() {
    // The engine never rolls: it prints a die only beside a derived value's total, so a
    // field that must give a number cannot hold one.
    for field in ["value", "cap", "minimum"] {
        let lines = planted("derived_value.json", |v| {
            let mut e = json!({ "target": "Stamina", "op": "add", "value": 1 });
            e[field] = json!("d6 + 1");
            v[1]["effects"] = json!([e]);
        });
        one_error_at(&lines, "derived_value.json", &format!("effects/0/{field}"));
        assert!(lines[0].contains("die"), "{}", lines[0]);
    }
    let lines = planted("track.json", |v| v[0]["max"] = json!("d6 + 1"));
    one_error_at(&lines, "track.json", "max");
    assert!(lines[0].contains("die"), "{}", lines[0]);
    let lines = planted("slot_container.json", |v| v[0]["slots"] = json!("d6 + 1"));
    one_error_at(&lines, "slot_container.json", "slots");
    assert!(lines[0].contains("die"), "{}", lines[0]);
    assert_eq!(
        planted("derived_value.json", formula("d20 + NRV")),
        Vec::<String>::new()
    );
}

#[test]
fn a_die_in_a_by_choice_formula_passes() {
    // by_choice formulas are print text like the derived value's own formula.
    let lines = planted("derived_value.json", |v| {
        v[1]["by_choice"] = json!({
            "step": "Calling",
            "formulas": { "Ferryman": "d20 + NRV", "Lamplighter": "d6" }
        });
    });
    assert_eq!(lines, Vec::<String>::new());
    // The formulas are read as formulas, so the exemption is the die's alone.
    let lines = planted("derived_value.json", |v| {
        v[1]["by_choice"] = json!({ "step": "Calling", "formulas": { "Ferryman": "GRT +" } });
    });
    one_error_at(&lines, "derived_value.json", "by_choice/formulas/Ferryman");
}

#[test]
fn a_lone_die_is_one_error_in_each_of_the_five_number_fields() {
    for field in ["value", "cap", "minimum"] {
        let lines = planted("derived_value.json", |v| {
            let mut e = json!({ "target": "Stamina", "op": "add", "value": 1 });
            e[field] = json!("d6");
            v[1]["effects"] = json!([e]);
        });
        one_error_at(&lines, "derived_value.json", &format!("effects/0/{field}"));
        assert!(lines[0].contains("die"), "{}", lines[0]);
    }
    let lines = planted("track.json", |v| v[0]["max"] = json!("d6"));
    one_error_at(&lines, "track.json", "max");
    let lines = planted("slot_container.json", |v| v[0]["slots"] = json!("d6"));
    one_error_at(&lines, "slot_container.json", "slots");
}

#[test]
fn a_die_in_an_effect_of_another_record_kind_is_one_error() {
    let lines = planted("calling.json", |v| {
        v[0]["effects"] = json!([{ "target": "Stamina", "op": "add", "value": "d6 + 1" }]);
    });
    one_error_at(&lines, "calling.json", "effects/0/value");
    assert!(lines[0].contains("die"), "{}", lines[0]);
}

#[test]
fn a_die_with_a_value_name_is_one_error_in_an_effect_value_and_a_track_max() {
    let lines = planted("derived_value.json", |v| {
        v[1]["effects"] = json!([{ "target": "Stamina", "op": "add", "value": "d20 + NRV" }]);
    });
    one_error_at(&lines, "derived_value.json", "effects/0/value");
    let lines = planted("track.json", |v| v[0]["max"] = json!("d20 + NRV"));
    one_error_at(&lines, "track.json", "max");
}

#[test]
fn a_value_named_by_a_function_name_or_a_die_is_one_error() {
    for abbr in ["ceil", "d6"] {
        let lines = fourth_ability(abbr);
        one_error_at(&lines, "ability.json", "abbreviation");
        assert!(lines[0].contains("reserved"), "{}", lines[0]);
    }
}

#[test]
fn two_steps_with_one_order_is_one_error() {
    let lines = planted("creation_step.json", |v| v[1]["order"] = json!(1));
    one_error_at(&lines, "creation_step.json", "order");
}

#[test]
fn two_pieces_of_one_step_with_one_name_is_one_error() {
    let lines = planted("creation_step.json", |v| {
        v[1]["pieces"][1]["name"] = json!("Spend Points")
    });
    one_error_at(&lines, "creation_step.json", "pieces/1/name");
}

#[test]
fn a_kit_from_a_pick_list_of_a_later_step_is_one_error() {
    let lines = planted("creation_step.json", |v| {
        v[0]["pieces"].as_array_mut().unwrap().push(json!({
            "piece": "kit_or_money", "name": "Start",
            "kit": { "text": "t", "from_choice": "Gear" },
            "money": { "amount": 1, "unit": "u", "text": "t", "buys": [{ "kind": "item", "count": 1 }] }
        }))
    });
    one_error_at(&lines, "creation_step.json", "pieces/2/kit/from_choice");
}

#[test]
fn a_track_piece_pointing_at_another_kind_is_one_error() {
    let lines = planted("layout/sheet.json", |v| {
        v["pages"][0]["pieces"][4]["track"] = json!({ "kind": "ability", "name": "Grit" })
    });
    one_error_at(&lines, "layout/sheet.json", "pages/0/pieces/4/track");
}

/// The formulas in the first column of the table under `## <heading>` in formulas.md.
fn doc_examples(heading: &str) -> Vec<String> {
    let text = std::fs::read_to_string(docs().join("formulas.md")).unwrap();
    let mut rows = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            inside = line == format!("## {heading}");
        } else if inside && let Some(rest) = line.strip_prefix("| `") {
            rows.push(rest.split_once("` |").unwrap().0.to_string());
        }
    }
    rows
}

#[test]
fn the_grammar_accepts_every_accepted_row_and_refuses_every_rejected_row() {
    let accepted = doc_examples("Accepted examples");
    let rejected = doc_examples("Rejected examples");
    assert!(
        accepted.len() >= 20 && rejected.len() >= 10,
        "{accepted:?} {rejected:?}"
    );
    for text in &accepted {
        assert!(
            parse_formula(text).is_ok(),
            "refused an accepted row: {text}: {:?}",
            parse_formula(text)
        );
    }
    for text in &rejected {
        assert!(
            parse_formula(text).is_err(),
            "accepted a rejected row: {text}"
        );
    }
    assert_eq!(parse_formula("Oil.current < 3"), Ok(true));
    assert_eq!(parse_formula("d20 + WIT"), Ok(false));
}
