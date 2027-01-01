//! `check_manifest` holds MANIFEST.json to the manifest schema, the
//! `rules_version` rule (decisions.md §4.3) and the maker and licence ruling (§4.4).

use std::collections::BTreeMap;

use codex_pack::{ManifestError, Pack, RULES_VERSION, check_manifest};
use serde_json::{Value, json};

fn good() -> Value {
    json!({
        "pack_id": "lantern-road",
        "name": "Lantern Road",
        "version": "0.1.0",
        "rules_version": "1.0",
        "engine": "formula-sheet",
        "maker": "Example Maker",
        "license": "Free to copy and share.",
        "kinds": { "ability": 3 }
    })
}

fn pack_with(manifest: &[u8]) -> Pack {
    Pack {
        members: BTreeMap::from([("MANIFEST.json".to_string(), manifest.to_vec())]),
    }
}

fn check(manifest: Value) -> Result<Value, Vec<ManifestError>> {
    check_manifest(&pack_with(manifest.to_string().as_bytes()))
}

fn with(field: &str, value: Value) -> Value {
    let mut m = good();
    m[field] = value;
    m
}

fn without(field: &str) -> Value {
    let mut m = good();
    m.as_object_mut().unwrap().remove(field);
    m
}

fn messages(errors: &[ManifestError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

#[test]
fn manifest_good_passes_and_is_returned() {
    assert_eq!(check(good()).unwrap(), good());
}

#[test]
fn manifest_licence_as_spdx_and_text_passes() {
    let m = with(
        "license",
        json!({ "spdx": "CC-BY-4.0", "text": "Share with credit." }),
    );
    assert!(check(m).is_ok());
}

#[test]
fn manifest_rules_version_constant_equals_the_schema() {
    let schema: Value = serde_json::from_str(include_str!(
        "../../../docs/packs/schema/manifest.schema.json"
    ))
    .unwrap();
    let (major, minor) = RULES_VERSION;
    assert_eq!(schema["x-rules-version"], json!(format!("{major}.{minor}")));
}

#[test]
fn manifest_newer_minor_says_update_the_app() {
    let (major, minor) = RULES_VERSION;
    let errors = check(with(
        "rules_version",
        json!(format!("{major}.{}", minor + 1)),
    ))
    .unwrap_err();
    assert_eq!(
        errors,
        vec![ManifestError::UpdateTheApp {
            pack: format!("{major}.{}", minor + 1)
        }]
    );
    let text = messages(&errors).join("\n");
    assert!(text.contains("MANIFEST.json::rules_version:"), "{text}");
    assert!(text.contains("Fix: update the app"), "{text}");
}

#[test]
fn manifest_newer_major_says_update_the_app() {
    let (major, _) = RULES_VERSION;
    let errors = check(with("rules_version", json!(format!("{}.0", major + 1)))).unwrap_err();
    assert_eq!(
        errors,
        vec![ManifestError::UpdateTheApp {
            pack: format!("{}.0", major + 1)
        }]
    );
}

#[test]
fn manifest_older_minor_of_the_same_major_passes() {
    // Rules 1.0 is the first; an older minor exists once the app is past x.0.
    let (major, minor) = RULES_VERSION;
    if minor > 0 {
        assert!(
            check(with(
                "rules_version",
                json!(format!("{major}.{}", minor - 1))
            ))
            .is_ok()
        );
    }
    assert!(check(with("rules_version", json!(format!("{major}.0")))).is_ok());
}

#[test]
fn manifest_older_major_says_the_pack_maker_must_update_it() {
    let (major, _) = RULES_VERSION;
    let older = format!("{}.9", major - 1);
    let errors = check(with("rules_version", json!(older))).unwrap_err();
    assert_eq!(
        errors,
        vec![ManifestError::PackMakerMustUpdate { pack: older }]
    );
    let text = messages(&errors).join("\n");
    assert!(
        text.contains("Fix: the pack maker must update it"),
        "{text}"
    );
}

#[test]
fn manifest_rules_version_not_major_minor_is_a_schema_error() {
    let errors = check(with("rules_version", json!("1"))).unwrap_err();
    assert_eq!(errors.len(), 1, "{:?}", messages(&errors));
    assert!(matches!(&errors[0], ManifestError::Schema { field, .. } if field == "rules_version"));
}

#[test]
fn manifest_missing_maker_is_refused_with_its_message() {
    let errors = check(without("maker")).unwrap_err();
    assert_eq!(errors, vec![ManifestError::MakerMissing]);
    let text = messages(&errors).join("\n");
    assert!(
        text.starts_with("MANIFEST.json::maker: the maker is missing"),
        "{text}"
    );
    assert!(text.contains("Fix: "), "{text}");
}

#[test]
fn manifest_blank_maker_is_refused_as_missing() {
    assert_eq!(
        check(with("maker", json!("  "))).unwrap_err(),
        vec![ManifestError::MakerMissing]
    );
}

#[test]
fn manifest_missing_licence_is_refused_with_its_message() {
    let errors = check(without("license")).unwrap_err();
    assert_eq!(errors, vec![ManifestError::LicenseMissing]);
    let text = messages(&errors).join("\n");
    assert!(
        text.starts_with("MANIFEST.json::license: the licence is missing"),
        "{text}"
    );
    assert!(text.contains("Fix: "), "{text}");
}

#[test]
fn manifest_blank_licence_text_is_refused_as_missing() {
    assert_eq!(
        check(with("license", json!(" "))).unwrap_err(),
        vec![ManifestError::LicenseMissing]
    );
    let blank_text = with("license", json!({ "spdx": "MIT", "text": "" }));
    assert_eq!(
        check(blank_text).unwrap_err(),
        vec![ManifestError::LicenseMissing]
    );
}

#[test]
fn manifest_reports_every_error_not_the_first() {
    let mut m = without("maker");
    m.as_object_mut().unwrap().remove("license");
    m["engine"] = json!("dice-pool");
    let errors = check(m).unwrap_err();
    assert!(errors.contains(&ManifestError::MakerMissing), "{errors:?}");
    assert!(
        errors.contains(&ManifestError::LicenseMissing),
        "{errors:?}"
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ManifestError::Schema { field, .. } if field == "engine")),
        "{errors:?}"
    );
    assert_eq!(errors.len(), 3, "{:?}", messages(&errors));
}

#[test]
fn manifest_absent_member_is_refused() {
    let pack = Pack {
        members: BTreeMap::new(),
    };
    assert_eq!(
        check_manifest(&pack).unwrap_err(),
        vec![ManifestError::Missing]
    );
}

#[test]
fn manifest_not_json_is_refused() {
    let errors = check_manifest(&pack_with(b"{not json")).unwrap_err();
    assert!(
        matches!(errors.as_slice(), [ManifestError::NotJson(_)]),
        "{errors:?}"
    );
}

#[test]
fn manifest_schema_examples_hold() {
    // The rules' own examples: every valid manifest passes, every invalid one is refused.
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/packs/schema/examples"
    );
    let mut seen = 0;
    for (sub, ok) in [("valid", true), ("invalid", false)] {
        for entry in std::fs::read_dir(format!("{dir}/{sub}")).unwrap() {
            let path = entry.unwrap().path();
            let example: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            if example["schema"] != "manifest.schema.json" {
                continue;
            }
            seen += 1;
            assert_eq!(
                check(example["instance"].clone()).is_ok(),
                ok,
                "{}",
                path.display()
            );
        }
    }
    assert!(seen >= 7, "only {seen} manifest examples found");
}
