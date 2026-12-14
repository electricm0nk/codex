//! `check_links` holds every link of a pack to what it names (technical-design §4
//! step 5): a pointer names a record or says why it does not; `choices.from` names a
//! kind with records; every name in a formula, an effect's target and a sheet field's
//! value is a known value; a build-step choice names a pick list; the layout holds to
//! its schema and its pointers, image and kinds exist; no string is a web address or a
//! file path. Every pack here is invented.

mod common;

use std::collections::BTreeMap;

use codex_pack::{FORM, FORM_MAP, LAYOUT, LinkError, MANIFEST, Pack, check_links};
use serde_json::{Value, json};

/// A pack whose every link resolves: each test breaks one.
fn good() -> BTreeMap<&'static str, Value> {
    BTreeMap::from([
        (
            "ability",
            json!([
                { "kind": "ability", "name": "Grit", "abbreviation": "GRT" },
                { "kind": "ability", "name": "Wits", "abbreviation": "WIT" }
            ]),
        ),
        (
            "derived_value",
            json!([
                { "kind": "derived_value", "name": "Stamina", "formula": "GRT + Wits * 2" },
                { "kind": "derived_value", "name": "Gloom", "formula": "8 - Pack_Frame.light" },
                { "kind": "derived_value", "name": "Aim",
                  "formula": "d20 + max(GRT, WIT, 2) + ceil(Stamina / 2) - 2d6" },
                { "kind": "derived_value", "name": "Reach",
                  "by_choice": { "step": "Calling", "formulas": { "Lamplighter": "Calling.reach + 1" } } }
            ]),
        ),
        (
            "track",
            json!([{ "kind": "track", "name": "Oil", "max": "Wits + 2",
                     "effects": [{ "target": "Stamina", "op": "add", "value": "Oil.max - Oil.current",
                                   "when": "Oil.current < 3" }] }]),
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
        (
            "calling",
            json!([{ "kind": "calling", "name": "Lamplighter", "text": "Keeps the lamps.", "reach": 2,
                     "choices": [
                         { "name": "Tool", "from": { "kind": "item" } },
                         { "name": "Spare", "from": [{ "kind": "item", "name": "Rope" }] }
                     ],
                     "effects": [{ "target": "Oil.max", "op": "add", "value": -2 }] }]),
        ),
        (
            "creation_step",
            json!([
                { "kind": "creation_step", "name": "Who You Are", "order": 1,
                  "pieces": [{ "piece": "pick_list", "name": "Calling", "from": { "kind": "calling" } }] },
                { "kind": "creation_step", "name": "Gear", "order": 2,
                  "pieces": [{ "piece": "kit_or_money", "name": "Kit",
                               "kit": { "text": "The calling's kit.", "from_choice": "Calling" },
                               "money": { "amount": 10 } }] }
            ]),
        ),
        (
            "sheet_field",
            json!([{ "kind": "sheet_field", "name": "Stamina Box", "filled_by": { "value": "Stamina" } }]),
        ),
        (
            LAYOUT,
            json!({ "pages": [{ "title": "The Lamplighter", "pieces": [
                { "piece": "image", "place": { "x": 0, "span": 3 }, "image": "images/crest.png" },
                { "piece": "number", "place": { "x": 3, "span": 3 }, "row": "Grit" },
                { "piece": "track", "place": { "x": 6, "span": 6 }, "track": { "kind": "track", "name": "Oil" } },
                { "piece": "list", "place": { "x": 0, "span": 12 }, "kinds": ["item"] },
                { "piece": "rule_text", "place": { "x": 0, "span": 12 },
                  "record": { "kind": "ability", "name": "Grit" } }
            ] }] }),
        ),
        (
            FORM_MAP,
            json!({ "fields": {
                "Box 1": { "row": "Grit" },
                "Box 2": { "track": { "kind": "track", "name": "Oil" } },
                "Box 3": { "kinds": ["item"] }
            } }),
        ),
        (
            MANIFEST,
            json!({ "name": "Lamp Roads", "maker": "Invented",
                    "license": "Free to share. The maker's page is at https://example.invalid/lamps." }),
        ),
    ])
}

/// `<kind>` names `<kind>.json`; a key with a `.` is a member path as it stands.
fn pack(files: &BTreeMap<&'static str, Value>) -> Pack {
    let mut members: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(k, v)| {
            let member = if k.contains('.') {
                k.to_string()
            } else {
                format!("{k}.json")
            };
            (member, v.to_string().into_bytes())
        })
        .collect();
    members.insert("images/crest.png".into(), b"\x89PNG\r\n\x1a\n".to_vec());
    members.insert(FORM.into(), common::clean_form());
    Pack { members }
}

fn errors(files: &BTreeMap<&'static str, Value>) -> Vec<LinkError> {
    check_links(&pack(files)).expect_err("a planted link error")
}

fn lines(errors: &[LinkError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

#[test]
fn links_a_pack_whose_links_all_resolve_passes() {
    assert_eq!(check_links(&pack(&good())), Ok(()));
}

#[test]
fn links_a_pack_with_no_layout_passes() {
    let mut files = good();
    files.remove(LAYOUT);
    assert_eq!(check_links(&pack(&files)), Ok(()));
}

#[test]
fn links_a_name_twice_in_one_kind_is_refused() {
    let mut files = good();
    files
        .get_mut("item")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(json!({ "kind": "item", "name": "Rope" }));
    let got = errors(&files);
    assert_eq!(
        got,
        vec![LinkError::DuplicateName {
            member: "item.json".into(),
            name: "Rope".into()
        }]
    );
}

#[test]
fn links_a_pointer_naming_no_record_is_refused() {
    let mut files = good();
    files.get_mut("calling").unwrap()[0]["choices"][1]["from"][0]["name"] = json!("Ladder");
    let got = errors(&files);
    assert_eq!(
        got,
        vec![LinkError::NoSuchRecord {
            member: "calling.json".into(),
            record: "Lamplighter".into(),
            field: "choices/1/from/0".into(),
            kind: "item".into(),
            name: "Ladder".into(),
        }]
    );
}

#[test]
fn links_an_unresolved_pointer_with_its_note_passes() {
    let mut files = good();
    files.get_mut("calling").unwrap()[0]["choices"][1]["from"][0] = json!({ "kind": "item", "name": "Ladder", "unresolved": true, "note": "Named in the book, never printed." });
    assert_eq!(check_links(&pack(&files)), Ok(()));
}

#[test]
fn links_an_item_slot_naming_no_slot_container_is_refused() {
    let mut files = good();
    files.get_mut("item").unwrap()[1]["slot"] = json!("Belt");
    let got = errors(&files);
    assert_eq!(
        got,
        vec![LinkError::NoSuchRecord {
            member: "item.json".into(),
            record: "Rope".into(),
            field: "slot".into(),
            kind: "slot_container".into(),
            name: "Belt".into(),
        }]
    );
}

#[test]
fn links_choices_from_a_kind_with_no_records_is_refused() {
    let mut files = good();
    files.get_mut("calling").unwrap()[0]["choices"][0]["from"]["kind"] = json!("trinket");
    // A second pick list, so the first (which a formula reads) still resolves.
    files.get_mut("creation_step").unwrap()[0]["pieces"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "piece": "pick_list", "name": "Charm", "from": { "kind": "lineage" } }));
    let got = errors(&files);
    assert_eq!(
        got,
        vec![
            LinkError::NoSuchKind {
                member: "calling.json".into(),
                record: "Lamplighter".into(),
                field: "choices/0/from".into(),
                kind: "trinket".into(),
            },
            LinkError::NoSuchKind {
                member: "creation_step.json".into(),
                record: "Who You Are".into(),
                field: "pieces/1/from".into(),
                kind: "lineage".into(),
            },
        ]
    );
}

#[test]
fn links_a_formula_name_that_is_no_known_value_is_refused() {
    let mut files = good();
    let dv = files.get_mut("derived_value").unwrap();
    // One unknown name of each shape: a plain name, a track side, a worn field, a chosen field.
    dv[0]["formula"] = json!("GRT + Nerve");
    dv[1]["formula"] = json!("8 - Pack_Frame.weight + Oil.depth");
    dv[3]["by_choice"]["formulas"]["Lamplighter"] = json!("Calling.colour");
    files.get_mut("slot_container").unwrap()[0]["slots"] = json!("min(GRT, Grt)");
    let got = errors(&files);
    let unknown: Vec<(&str, &str, &str)> = got
        .iter()
        .map(|e| match e {
            LinkError::UnknownValue {
                record,
                field,
                name,
                ..
            } => (record.as_str(), field.as_str(), name.as_str()),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        unknown,
        vec![
            ("Stamina", "formula", "Nerve"),
            ("Gloom", "formula", "Pack_Frame.weight"),
            ("Gloom", "formula", "Oil.depth"),
            ("Reach", "by_choice/formulas/Lamplighter", "Calling.colour"),
            ("Pack Frame", "slots", "Grt"),
        ]
    );
}

#[test]
fn links_an_effect_target_or_sheet_value_that_is_no_known_value_is_refused() {
    let mut files = good();
    files.get_mut("track").unwrap()[0]["effects"][0]["target"] = json!("Courage");
    files.get_mut("sheet_field").unwrap()[0]["filled_by"]["value"] = json!("Luck");
    let got = errors(&files);
    assert_eq!(
        got,
        vec![
            LinkError::UnknownValue {
                member: "sheet_field.json".into(),
                record: "Stamina Box".into(),
                field: "filled_by/value".into(),
                name: "Luck".into(),
            },
            LinkError::UnknownValue {
                member: "track.json".into(),
                record: "Oil".into(),
                field: "effects/0/target".into(),
                name: "Courage".into(),
            },
        ]
    );
}

#[test]
fn links_a_build_choice_naming_no_pick_list_is_refused() {
    let mut files = good();
    files.get_mut("creation_step").unwrap()[1]["pieces"][0]["kit"]["from_choice"] = json!("Trade");
    files.get_mut("derived_value").unwrap()[3]["by_choice"]["step"] = json!("Trade");
    let got = errors(&files);
    let fields: Vec<&str> = got
        .iter()
        .map(|e| match e {
            LinkError::NoSuchPick { field, name, .. } if name == "Trade" => field.as_str(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(fields, vec!["pieces/0/kit/from_choice", "by_choice/step"]);
}

#[test]
fn links_a_layout_piece_the_rules_do_not_have_is_refused() {
    let mut files = good();
    files.get_mut(LAYOUT).unwrap()["pages"][0]["pieces"][1]["piece"] = json!("dial");
    let got = errors(&files);
    assert!(
        got.iter().any(
            |e| matches!(e, LinkError::Layout { field, .. } if field == "pages/0/pieces/1/piece")
        ),
        "{got:?}"
    );
}

#[test]
fn links_a_layout_pointer_image_or_kind_naming_nothing_is_refused() {
    let mut files = good();
    let pieces = &mut files.get_mut(LAYOUT).unwrap()["pages"][0]["pieces"];
    pieces[0]["image"] = json!("images/seal.png");
    pieces[2]["track"]["name"] = json!("Lamp");
    pieces[3]["kinds"] = json!(["item", "trinket"]);
    let got = errors(&files);
    assert_eq!(
        got,
        vec![
            LinkError::NoSuchImage {
                field: "pages/0/pieces/0/image".into(),
                image: "images/seal.png".into()
            },
            LinkError::NoSuchRecord {
                member: LAYOUT.into(),
                record: String::new(),
                field: "pages/0/pieces/2/track".into(),
                kind: "track".into(),
                name: "Lamp".into(),
            },
            LinkError::NoSuchKind {
                member: LAYOUT.into(),
                record: String::new(),
                field: "pages/0/pieces/3/kinds/1".into(),
                kind: "trinket".into(),
            },
        ]
    );
}

#[test]
fn links_a_web_address_the_app_would_follow_is_refused() {
    let mut files = good();
    files.get_mut("item").unwrap()[1]["picture"] = json!("https://example.invalid/rope.png");
    files.get_mut("calling").unwrap()[0]["source_page"] = json!("  WWW.example.invalid ");
    files.get_mut(MANIFEST).unwrap()["homepage"] = json!("javascript:alert(1)");
    let got = errors(&files);
    assert_eq!(
        got,
        vec![
            LinkError::Url {
                member: "calling.json".into(),
                record: "Lamplighter".into(),
                field: "source_page".into()
            },
            LinkError::Url {
                member: "item.json".into(),
                record: "Rope".into(),
                field: "picture".into()
            },
            LinkError::Url {
                member: MANIFEST.into(),
                record: String::new(),
                field: "homepage".into()
            },
        ]
    );
}

#[test]
fn links_a_web_address_inside_printed_words_passes() {
    let mut files = good();
    files.get_mut("calling").unwrap()[0]["text"] =
        json!("Keeps the lamps; see https://example.invalid for maps.");
    assert_eq!(check_links(&pack(&files)), Ok(()));
}

#[test]
fn links_a_file_path_is_refused() {
    let mut files = good();
    let items = files.get_mut("item").unwrap();
    items[0]["picture"] = json!("/home/someone/lantern.png");
    items[1]["picture"] = json!("C:\\art\\rope.png");
    files.get_mut("calling").unwrap()[0]["sheet"] = json!("../sheets/calling.json");
    files.get_mut(LAYOUT).unwrap()["pages"][0]["title"] = json!("~/sheet-title.txt");
    let got = errors(&files);
    let fields: Vec<(&str, &str)> = got
        .iter()
        .map(|e| match e {
            LinkError::FilePath { member, field, .. } => (member.as_str(), field.as_str()),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        fields,
        vec![
            ("calling.json", "sheet"),
            ("item.json", "picture"),
            ("item.json", "picture"),
            (LAYOUT, "pages/0/title"),
        ]
    );
}

#[test]
fn links_errors_name_member_record_and_field_with_a_fix() {
    let mut files = good();
    files.get_mut("item").unwrap()[1]["slot"] = json!("Belt");
    files.get_mut("derived_value").unwrap()[0]["formula"] = json!("Nerve");
    let got = lines(&errors(&files));
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got[0].starts_with("derived_value.json:Stamina:formula: "),
        "{}",
        got[0]
    );
    assert!(got[1].starts_with("item.json:Rope:slot: "), "{}", got[1]);
    assert!(got.iter().all(|l| l.contains(". Fix: ")), "{got:?}");
}

#[test]
fn links_a_pack_with_no_form_field_map_passes() {
    let mut files = good();
    files.remove(FORM_MAP);
    assert_eq!(check_links(&pack(&files)), Ok(()));
}

#[test]
fn links_a_form_field_mapped_to_two_things_is_refused_at_that_field() {
    let mut files = good();
    files.get_mut(FORM_MAP).unwrap()["fields"]["Box 1"]["kinds"] = json!(["item"]);
    let got = errors(&files);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        matches!(&got[0], LinkError::FormMap { field, .. } if field == "fields/Box 1"),
        "{got:?}"
    );
    assert!(
        lines(&got)[0].starts_with("form/fields.json::fields/Box 1: "),
        "{:?}",
        lines(&got)
    );
}

#[test]
fn links_a_form_field_map_that_is_not_json_is_refused() {
    let mut p = pack(&good());
    p.members.insert(FORM_MAP.into(), b"{ not json".to_vec());
    let got = check_links(&p).expect_err("a broken field map");
    assert!(
        matches!(got.as_slice(), [LinkError::FormMap { field, .. }] if field.is_empty()),
        "{got:?}"
    );
}

#[test]
fn links_a_web_address_in_the_form_field_map_is_refused() {
    let mut files = good();
    files.get_mut(FORM_MAP).unwrap()["fields"]["Box 1"]["row"] =
        json!("https://example.invalid/row");
    let got = errors(&files);
    assert!(
        got.iter()
            .any(|e| matches!(e, LinkError::Url { member, field, .. }
            if member == FORM_MAP && field == "fields/Box 1/row")),
        "{got:?}"
    );
}

#[test]
fn links_a_map_naming_a_field_the_form_does_not_have_is_refused_form_no_such_field() {
    let mut files = good();
    files.get_mut(FORM_MAP).unwrap()["fields"]["Box 9"] = json!({ "row": "Grit" });
    let got = errors(&files);
    assert!(
        matches!(got.as_slice(), [LinkError::FormNoSuchField { field }] if field == "fields/Box 9"),
        "{got:?}"
    );
    assert!(
        lines(&got)[0].starts_with("form/fields.json::fields/Box 9: "),
        "{:?}",
        lines(&got)
    );
    // A child field is named by its full name: `Name` alone is no field of the form.
    let mut files = good();
    files.get_mut(FORM_MAP).unwrap()["fields"]["Name"] = json!({ "row": "Grit" });
    let got = errors(&files);
    assert!(
        matches!(got.as_slice(), [LinkError::FormNoSuchField { field }] if field == "fields/Name"),
        "{got:?}"
    );
    // A map with no form names fields of nothing: each is refused.
    let mut p = pack(&good());
    p.members.remove(FORM);
    let got = check_links(&p).expect_err("a map without its form");
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(
        got.iter()
            .all(|e| matches!(e, LinkError::FormNoSuchField { .. })),
        "{got:?}"
    );
}

#[test]
fn links_a_form_field_named_by_its_full_name_passes_and_an_unmapped_field_stays_free() {
    let mut files = good();
    files.get_mut(FORM_MAP).unwrap()["fields"]["Sheet.Name"] = json!({ "row": "Stamina" });
    assert_eq!(check_links(&pack(&files)), Ok(()));
    // The good map leaves `Sheet.Name` unnamed: the player writes in it.
    assert_eq!(check_links(&pack(&good())), Ok(()));
}

#[test]
fn links_a_map_naming_a_row_track_or_kind_the_pack_does_not_have_is_refused_form_no_such_target() {
    let mut files = good();
    let map = &mut files.get_mut(FORM_MAP).unwrap()["fields"];
    map["Box 1"] = json!({ "row": "Grat" });
    map["Box 2"] = json!({ "track": { "kind": "track", "name": "Ink" } });
    map["Box 3"] = json!({ "kinds": ["item", "spell"] });
    let got = errors(&files);
    let targets: Vec<(&str, &str)> = got
        .iter()
        .filter_map(|e| match e {
            LinkError::FormNoSuchTarget { field, target } => {
                Some((field.as_str(), target.as_str()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        targets,
        [
            ("fields/Box 1/row", "row Grat"),
            ("fields/Box 2/track", "track Ink"),
            ("fields/Box 3/kinds/1", "kind spell")
        ],
        "{got:?}"
    );
    assert_eq!(got.len(), 3, "one error per bad target, not two: {got:?}");
    // A track is a row by its two sides and a slot container by its slots and use; the track
    // itself and an item are no rows.
    for row in [
        "Oil.current",
        "Oil.max",
        "Pack Frame.slots",
        "Pack Frame.used",
        "Wits",
        "Reach",
    ] {
        let mut files = good();
        files.get_mut(FORM_MAP).unwrap()["fields"]["Box 1"] = json!({ "row": row });
        assert_eq!(check_links(&pack(&files)), Ok(()), "{row}");
    }
    for row in ["Oil", "Pack Frame", "Lantern"] {
        let mut files = good();
        files.get_mut(FORM_MAP).unwrap()["fields"]["Box 1"] = json!({ "row": row });
        let got = errors(&files);
        assert!(
            matches!(got.as_slice(), [LinkError::FormNoSuchTarget { .. }]),
            "{row}: {got:?}"
        );
    }
}
