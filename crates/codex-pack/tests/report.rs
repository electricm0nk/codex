//! `check` runs the manifest, record and link checks over one pack and reports
//! every error, not the first, one line each: `<member>:<record>:<field>: <what is
//! wrong>. Fix: <how>` (technical-design §4). A `read` refusal says how to fix too.
//! Every pack here is invented.

use std::collections::BTreeMap;

use codex_pack::{Pack, ReadError, check};
use serde_json::{Value, json};

/// A pack that passes every check; each test plants errors in it.
fn good() -> BTreeMap<&'static str, Value> {
    BTreeMap::from([
        (
            "ability",
            json!([
                { "kind": "ability", "name": "Grit", "abbreviation": "GRT", "range_min": 1, "range_max": 6 },
                { "kind": "ability", "name": "Wits", "abbreviation": "WIT", "range_min": 1, "range_max": 6 }
            ]),
        ),
        (
            "derived_value",
            json!([{ "kind": "derived_value", "name": "Stamina", "formula": "GRT + Wits * 2" }]),
        ),
        (
            "slot_container",
            json!([{ "kind": "slot_container", "name": "Pack Frame", "slots": "GRT + 1",
                     "accepts": ["item"] }]),
        ),
        (
            "item",
            json!([
                { "kind": "item", "name": "Lantern", "slot": "Pack Frame", "values": { "light": 2 } },
                { "kind": "item", "name": "Rope" }
            ]),
        ),
    ])
}

/// The kind files as members, with a manifest that counts them.
fn pack(files: &BTreeMap<&'static str, Value>) -> Pack {
    let mut members = BTreeMap::new();
    let mut kinds = serde_json::Map::new();
    for (kind, records) in files {
        members.insert(format!("{kind}.json"), records.to_string().into_bytes());
        kinds.insert(
            kind.to_string(),
            json!(records.as_array().map_or(0, Vec::len)),
        );
    }
    let manifest = json!({
        "pack_id": "lantern-road",
        "name": "Lantern Road",
        "version": "0.1.0",
        "rules_version": "1.0",
        "engine": "formula-sheet",
        "maker": "Example Maker",
        "license": "Free to copy and share.",
        "kinds": kinds
    });
    members.insert("MANIFEST.json".into(), manifest.to_string().into_bytes());
    Pack { members }
}

#[test]
fn report_a_good_pack_has_no_lines() {
    let report = check(&pack(&good()));
    assert!(report.lines.is_empty(), "{:?}", report.lines);
    assert!(report.is_ok());
}

#[test]
fn report_five_planted_errors_give_five_lines_with_member_record_field_and_fix() {
    let mut files = good();
    // Record stage: two schema breaks.
    files.get_mut("ability").unwrap()[0]["range_max"] = json!("six");
    files.get_mut("item").unwrap()[0]["values"]["light"] = json!("bright");
    // Link stage: an unknown formula name, a slot naming nothing, a web address.
    files.get_mut("derived_value").unwrap()[0]["formula"] = json!("GRT + Nerve");
    files.get_mut("item").unwrap()[1]["slot"] = json!("Belt");
    files.get_mut("ability").unwrap()[1]["text"] = json!("https://example.invalid/wits");

    let report = check(&pack(&files));
    assert!(!report.is_ok());
    let mut got = report.lines.clone();
    got.sort();
    assert_eq!(got.len(), 5, "{got:#?}");
    let heads: Vec<&str> = got
        .iter()
        .map(|l| l.split_once(": ").expect("a <where>: <what> line").0)
        .collect();
    assert_eq!(
        heads,
        [
            "ability.json:Grit:range_max",
            "ability.json:Wits:text",
            "derived_value.json:Stamina:formula",
            "item.json:Lantern:values/light",
            "item.json:Rope:slot",
        ]
    );
    assert!(got.iter().all(|l| l.contains(". Fix: ")), "{got:#?}");
}

#[test]
fn report_a_manifest_error_does_not_hide_record_and_link_errors() {
    let mut files = good();
    files.get_mut("item").unwrap()[1]["slot"] = json!("Belt");
    files.get_mut("ability").unwrap()[0]["range_max"] = json!("six");
    let mut p = pack(&files);
    let mut manifest: Value = serde_json::from_slice(&p.members["MANIFEST.json"]).unwrap();
    manifest["maker"] = json!(" ");
    p.members
        .insert("MANIFEST.json".into(), manifest.to_string().into_bytes());

    let lines = check(&p).lines;
    assert_eq!(lines.len(), 3, "{lines:#?}");
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("MANIFEST.json::maker: "))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("ability.json:Grit:range_max: "))
    );
    assert!(lines.iter().any(|l| l.starts_with("item.json:Rope:slot: ")));
}

#[test]
fn report_a_read_refusal_names_its_member_and_a_fix() {
    let errors = [
        ReadError::PackTooLarge { bytes: 1 },
        ReadError::UnpackedTooLarge,
        ReadError::NotGzipTar("bad".into()),
        ReadError::UnsafePath {
            member: "../x.json".into(),
        },
        ReadError::Link {
            member: "a.json".into(),
        },
        ReadError::NotData {
            member: "run.sh".into(),
        },
        ReadError::DuplicateMember {
            member: "a.json".into(),
        },
        ReadError::ImageTooLarge {
            member: "i.png".into(),
            bytes: 1,
        },
        ReadError::ImageBytesNotItsType {
            member: "i.png".into(),
        },
        ReadError::ShaListMissing,
        ReadError::ShaListMalformed { line: 3 },
        ReadError::ShaNotListed {
            member: "a.json".into(),
        },
        ReadError::ShaListedButAbsent {
            member: "b.json".into(),
        },
        ReadError::ShaMismatch {
            member: "a.json".into(),
        },
        ReadError::FormScript {
            found: "/JS in object 4 0".into(),
        },
        ReadError::FormLink {
            found: "/S /URI in object 4 0".into(),
        },
        ReadError::FormEmbeddedFile {
            found: "/EF in object 4 0".into(),
        },
        ReadError::FormLaunch {
            found: "/OpenAction in object 4 0".into(),
        },
        ReadError::FormNotPdf {
            reason: "its bytes do not start with %PDF-".into(),
        },
        ReadError::FormTooLarge { bytes: 1 },
        ReadError::ExtraForm {
            member: "sheet.pdf".into(),
        },
    ];
    for e in &errors {
        let line = e.to_string();
        let (head, rest) = line.split_once(": ").expect("a <where>: <what> line");
        assert_eq!(head.matches(':').count(), 2, "{line}");
        assert!(rest.contains(". Fix: "), "{line}");
    }
    assert!(
        ReadError::NotData {
            member: "run.sh".into()
        }
        .to_string()
        .starts_with("run.sh::: ")
    );
}
