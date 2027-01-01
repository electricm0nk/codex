//! `check_records` holds every record of a pack to its kind's schema (or the
//! record envelope for a kind with no schema), the manifest's `kinds` counts to
//! the files' lengths, and the whole pack to the record limit (technical-design §4 step 4).

use std::collections::BTreeMap;

use codex_pack::{MAX_RECORDS, Pack, RecordError, SCHEMAS, check_records, check_records_with};
use serde_json::{Value, json};

const SCHEMA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/packs/schema");

fn ability(name: &str) -> Value {
    json!({ "kind": "ability", "name": name, "abbreviation": "AB", "range_min": 1, "range_max": 6 })
}

fn note(name: &str) -> Value {
    json!({ "kind": "travel_rule", "name": name, "text": "Printed as written.", "text_only": true })
}

/// A pack of `<kind>.json` members and a manifest that counts them.
fn pack(files: &[(&str, Value)]) -> (Pack, Value) {
    let mut members = BTreeMap::new();
    let mut kinds = serde_json::Map::new();
    for (kind, records) in files {
        members.insert(format!("{kind}.json"), records.to_string().into_bytes());
        kinds.insert(
            kind.to_string(),
            json!(records.as_array().map_or(0, Vec::len)),
        );
    }
    (Pack { members }, json!({ "kinds": kinds }))
}

fn check(files: &[(&str, Value)]) -> Result<usize, Vec<RecordError>> {
    let (p, m) = pack(files);
    check_records(&p, &m)
}

fn lines(errors: &[RecordError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

/// Every `*.schema.json` under docs/packs/schema, by its path there.
fn schema_folder() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.to_string_lossy().ends_with(".schema.json") {
                let rel = path
                    .strip_prefix(SCHEMA_DIR)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(std::path::Path::new(SCHEMA_DIR), &mut out);
    out.sort();
    out
}

fn borrowed(schemas: &[(String, String)]) -> Vec<(&str, &str)> {
    schemas
        .iter()
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect()
}

#[test]
fn records_good_kinds_pass_and_return_the_record_total() {
    let got = check(&[
        ("ability", json!([ability("Grit"), ability("Nerve")])),
        ("travel_rule", json!([note("Night Road")])),
    ]);
    assert_eq!(got, Ok(3));
}

#[test]
fn records_every_record_example_piece_holds() {
    // The rules' own examples: each valid record passes, each invalid one is refused.
    let mut seen = 0;
    for (sub, ok) in [("valid", true), ("invalid", false)] {
        for entry in std::fs::read_dir(format!("{SCHEMA_DIR}/examples/{sub}")).unwrap() {
            let path = entry.unwrap().path();
            let example: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            let schema = example["schema"].as_str().unwrap();
            let kind = match schema.strip_prefix("kinds/") {
                Some(k) => k.trim_end_matches(".schema.json").to_string(),
                None if schema == "record.schema.json" => {
                    example["instance"]["kind"].as_str().unwrap().to_string()
                }
                None => continue,
            };
            seen += 1;
            let got = check(&[(&kind, json!([example["instance"].clone()]))]);
            assert_eq!(got.is_ok(), ok, "{}: {got:?}", path.display());
            if let Err(errors) = got {
                assert!(
                    errors
                        .iter()
                        .any(|e| matches!(e, RecordError::Schema { .. })),
                    "{}: {errors:?}",
                    path.display()
                );
            }
        }
    }
    // 23 record examples today (find docs/packs/schema/examples -name '*.json' minus 7 manifest ones).
    assert!(seen >= 23, "only {seen} record examples found");
}

#[test]
fn records_schema_break_names_member_record_and_field() {
    let mut bad = ability("Grit");
    bad["range_max"] = json!("six");
    let errors = check(&[("ability", json!([ability("Nerve"), bad]))]).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    let line = &lines(&errors)[0];
    assert!(line.starts_with("ability.json:Grit:range_max: "), "{line}");
    assert!(line.contains("Fix: "), "{line}");
}

#[test]
fn records_without_a_name_are_labelled_by_index() {
    let errors =
        check(&[("travel_rule", json!([note("A"), { "kind": "travel_rule" }]))]).unwrap_err();
    assert!(
        lines(&errors)[0].starts_with("travel_rule.json:#1:"),
        "{errors:?}"
    );
}

#[test]
fn records_kind_without_a_schema_is_held_to_the_envelope() {
    let mut bad = note("Night Road");
    bad.as_object_mut().unwrap().remove("text");
    let errors = check(&[("travel_rule", json!([bad]))]).unwrap_err();
    assert!(
        matches!(errors[0], RecordError::Schema { .. }),
        "{errors:?}"
    );
}

#[test]
fn records_kind_differing_from_its_file_is_refused() {
    // Else a record could escape its kind's schema by sitting in a schema-less file.
    let errors = check(&[("travel_rule", json!([ability("Grit")]))]).unwrap_err();
    assert_eq!(
        errors,
        vec![RecordError::KindDiffersFromFile {
            member: "travel_rule.json".into(),
            record: "Grit".into(),
            kind: "ability".into(),
        }]
    );
}

#[test]
fn records_count_differing_from_the_manifest_is_refused() {
    let (p, mut m) = pack(&[("ability", json!([ability("Grit"), ability("Nerve")]))]);
    m["kinds"]["ability"] = json!(3);
    let errors = check_records(&p, &m).unwrap_err();
    assert_eq!(
        errors,
        vec![RecordError::CountDiffers {
            kind: "ability".into(),
            manifest: 3,
            records: 2
        }]
    );
}

#[test]
fn records_kind_file_the_manifest_does_not_count_is_refused() {
    let (p, mut m) = pack(&[("ability", json!([ability("Grit")]))]);
    m["kinds"].as_object_mut().unwrap().remove("ability");
    let errors = check_records(&p, &m).unwrap_err();
    assert_eq!(
        errors,
        vec![RecordError::KindNotInManifest {
            kind: "ability".into()
        }]
    );
}

#[test]
fn records_kind_the_manifest_counts_without_a_file_is_refused_unless_zero() {
    let (p, mut m) = pack(&[]);
    m["kinds"] = json!({ "ability": 0 });
    assert_eq!(check_records(&p, &m), Ok(0));
    m["kinds"] = json!({ "ability": 2 });
    let errors = check_records(&p, &m).unwrap_err();
    assert_eq!(
        errors,
        vec![RecordError::CountDiffers {
            kind: "ability".into(),
            manifest: 2,
            records: 0
        }]
    );
}

#[test]
fn records_over_the_limit_are_refused() {
    let many: Vec<Value> = (0..=MAX_RECORDS)
        .map(|i| note(&format!("Rule {i}")))
        .collect();
    let errors = check(&[("travel_rule", json!(many))]).unwrap_err();
    assert_eq!(
        errors,
        vec![RecordError::TooManyRecords {
            records: MAX_RECORDS + 1
        }]
    );
}

#[test]
fn records_limit_constant_equals_the_schema() {
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{SCHEMA_DIR}/manifest.schema.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(manifest["x-limits"]["records"], json!(MAX_RECORDS));
}

#[test]
fn records_member_not_json_or_not_an_array_is_refused() {
    let mut members = BTreeMap::new();
    members.insert("ability.json".to_string(), b"{ not json".to_vec());
    members.insert("item.json".to_string(), b"{}".to_vec());
    let manifest = json!({ "kinds": { "ability": 0, "item": 0 } });
    let errors = check_records(&Pack { members }, &manifest).unwrap_err();
    assert!(
        matches!(&errors[0], RecordError::NotJson { member, .. } if member == "ability.json"),
        "{errors:?}"
    );
    assert_eq!(
        errors[1],
        RecordError::NotAnArray {
            member: "item.json".into()
        }
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
}

#[test]
fn records_manifest_layout_and_images_are_not_kind_files() {
    let (mut p, m) = pack(&[("ability", json!([ability("Grit")]))]);
    p.members
        .insert("MANIFEST.json".into(), m.to_string().into_bytes());
    p.members.insert("layout/sheet.json".into(), b"{}".to_vec());
    p.members
        .insert("images/a.png".into(), b"\x89PNG\r\n\x1a\n".to_vec());
    assert_eq!(check_records(&p, &m), Ok(1));
}

#[test]
fn records_every_error_is_reported_not_the_first() {
    let mut bad = ability("Grit");
    bad["range_min"] = json!("one");
    let mut worse = note("Night Road");
    worse["text_only"] = json!("yes");
    let (p, mut m) = pack(&[("ability", json!([bad])), ("travel_rule", json!([worse]))]);
    m["kinds"]["ability"] = json!(5);
    let errors = check_records(&p, &m).unwrap_err();
    assert_eq!(errors.len(), 3, "{errors:?}");
}

#[test]
fn records_embedded_schemas_are_the_docs_schema_folder() {
    let folder = schema_folder();
    let mut embedded: Vec<(String, String)> = SCHEMAS
        .iter()
        .map(|(p, s)| (p.to_string(), s.to_string()))
        .collect();
    embedded.sort();
    assert_eq!(embedded, folder);
}

#[test]
fn records_schema_change_in_docs_changes_the_check_without_code_change() {
    let mut copy = schema_folder();
    // Edit 1: a copy of the ability schema stops requiring range_max.
    let mut no_max = ability("Grit");
    no_max.as_object_mut().unwrap().remove("range_max");
    // Edit 2: a new kind schema in the copy, for a kind the code never names.
    let lamp =
        json!({ "kind": "lamp", "name": "Tin Lantern", "text": "Burns.", "text_only": true });
    let (p, m) = pack(&[("ability", json!([no_max])), ("lamp", json!([lamp]))]);
    // Embedded: range_max is required; lamp has no schema, so the envelope holds it.
    let errors = check_records(&p, &m).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        lines(&errors)[0].starts_with("ability.json:Grit:"),
        "{errors:?}"
    );

    for (path, text) in &mut copy {
        if path == "kinds/ability.schema.json" {
            let mut s: Value = serde_json::from_str(text).unwrap();
            s["required"]
                .as_array_mut()
                .unwrap()
                .retain(|r| r != "range_max");
            *text = s.to_string();
        }
    }
    copy.push((
        "kinds/lamp.schema.json".into(),
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$id": "urn:codex-pack:rules-1.0:kinds:lamp",
            "allOf": [{ "$ref": "urn:codex-pack:rules-1.0:record" }],
            "type": "object",
            "required": ["fuel"],
            "properties": { "kind": { "const": "lamp" } }
        })
        .to_string(),
    ));
    let errors = check_records_with(&p, &m, &borrowed(&copy)).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        lines(&errors)[0].starts_with("lamp.json:Tin Lantern:"),
        "{errors:?}"
    );
}
