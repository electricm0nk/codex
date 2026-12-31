//! `check_links` holds every link of a pack to what it names (technical-design §4
//! step 5): a pointer names a record or says why it does not; `choices.from` names a
//! kind with records; every name in a formula, an effect's target and a sheet field's
//! value is a known value; a build-step choice names a pick list; the layout holds to
//! its schema and its pointers, image and kinds exist; no string is a web address or a
//! file path. Every pack here is invented.

mod common;

use std::collections::BTreeMap;

use codex_pack::{
    FORM, FORM_MAP, FieldKind, LAYOUT, LinkError, MANIFEST, Pack, check_links, form_fields,
};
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

/// The good pack carrying the widget form (`common::widget_form`) and the map `map`.
fn widget_pack(map: Value) -> Pack {
    let mut files = good();
    files.insert(FORM_MAP, map);
    let mut p = pack(&files);
    p.members.insert(FORM.into(), common::widget_form());
    p
}

fn widget_errors(map: Value) -> Vec<LinkError> {
    check_links(&widget_pack(map)).expect_err("a planted form map error")
}

/// A map using all three shapes on the widget form; every test breaks one entry of it.
fn all_shapes() -> Value {
    json!({
        "fields": { "Box 1": { "row": "Grit" } },
        "widgets": [
            { "field": "Notes", "widget": 0, "fill": { "row": "Wits" } },
            { "field": "Notes", "widget": 2, "fill": { "track": { "kind": "track", "name": "Oil" } } }
        ],
        "groups": [
            { "boxes": [ { "field": "Tick 1" }, { "field": "Tick 2" }, { "field": "Pair", "widget": 0 } ],
              "fill": { "track": { "kind": "track", "name": "Oil" } } },
            { "boxes": [ { "field": "Tick 3" } ], "fill": { "row": "Oil.max" } }
        ]
    })
}

/// The one error of `got`, its line starting `form/fields.json::<at>: ` and naming a fix.
fn one_at(got: &[LinkError], at: &str) {
    assert_eq!(got.len(), 1, "{got:?}");
    let line = got[0].to_string();
    assert!(line.starts_with(&format!("{FORM_MAP}::{at}: ")), "{line}");
    assert!(line.contains(". Fix: "), "{line}");
}

#[test]
fn links_a_map_with_all_three_shapes_passes_and_form_fields_indexes_widgets_in_kids_order() {
    assert_eq!(check_links(&widget_pack(all_shapes())), Ok(()));
    // Either list alone is a map; `fields` is optional.
    for only in ["widgets", "groups"] {
        let mut map = json!({});
        map[only] = all_shapes()[only].clone();
        assert_eq!(check_links(&widget_pack(map)), Ok(()), "{only}");
    }
    let fields = form_fields(&common::widget_form());
    let notes = &fields["Notes"];
    assert_eq!(notes.kind, FieldKind::Text);
    let pages: Vec<Option<u32>> = notes.widgets.iter().map(|w| w.page).collect();
    assert_eq!(
        pages,
        [Some(1), Some(2), Some(2)],
        "widgets 0, 1, 2 on the pages placed"
    );
    assert!(notes.widgets.iter().all(|w| w.id.is_some()));
    let pair = &fields["Pair"];
    assert_eq!(pair.kind, FieldKind::CheckBox);
    let on: Vec<&[String]> = pair
        .widgets
        .iter()
        .map(|w| w.on_states.as_slice())
        .collect();
    assert_eq!(on, [&["Left".to_string()][..], &["Right".to_string()][..]]);
    assert_eq!(
        fields["Tick 1"].widgets.len(),
        1,
        "a field that is its own widget has index 0 only"
    );
    assert_eq!(fields["Tick 1"].widgets[0].on_states, ["Yes"]);
    assert!(fields["Blank"].widgets[0].on_states.is_empty());
    assert_eq!(fields["Sheet.Name"].kind, FieldKind::Text);
    // `form_field_names` is built from it: the same names.
    let names: Vec<&String> = fields.keys().collect();
    let by_name = codex_pack::form_field_names(&common::widget_form());
    assert_eq!(names, by_name.iter().collect::<Vec<_>>());
}

#[test]
fn links_a_widget_entry_naming_no_field_is_refused_form_no_such_field() {
    let mut map = all_shapes();
    map["widgets"][1]["field"] = json!("Notes 2");
    let got = widget_errors(map);
    assert!(
        matches!(&got[..], [LinkError::FormNoSuchField { field }] if field == "widgets/1/field"),
        "{got:?}"
    );
    one_at(&got, "widgets/1/field");
    // No form: every entry names a field of nothing.
    let mut p = widget_pack(json!({ "widgets": all_shapes()["widgets"].clone() }));
    p.members.remove(FORM);
    let got = check_links(&p).expect_err("a map without its form");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got.iter()
            .all(|e| matches!(e, LinkError::FormNoSuchField { .. })),
        "{got:?}"
    );
}

#[test]
fn links_a_widget_entry_past_the_fields_widgets_is_refused_form_no_such_widget() {
    let mut map = all_shapes();
    map["widgets"][1]["widget"] = json!(3);
    let got = widget_errors(map);
    assert!(
        matches!(&got[..], [LinkError::FormNoSuchWidget { field, name, widget: 3, widgets: 3 }]
            if field == "widgets/1/widget" && name == "Notes"),
        "{got:?}"
    );
    one_at(&got, "widgets/1/widget");
    // A field that is its own widget has widget 0 only.
    let mut map = all_shapes();
    map["widgets"][0] = json!({ "field": "Box 2", "widget": 1, "fill": { "row": "Wits" } });
    let got = widget_errors(map);
    assert!(
        matches!(&got[..], [LinkError::FormNoSuchWidget { widgets: 1, .. }]),
        "{got:?}"
    );
}

#[test]
fn links_a_widget_entry_on_a_check_box_is_refused_form_field_kind() {
    for (field, widget) in [("Tick 4", 0), ("Pair", 1)] {
        let mut map = all_shapes();
        map["widgets"][0] = json!({ "field": field, "widget": widget, "fill": { "row": "Wits" } });
        let got = widget_errors(map);
        assert!(
            matches!(&got[..], [LinkError::FormFieldKind { field, .. }] if field == "widgets/0"),
            "{got:?}"
        );
        one_at(&got, "widgets/0");
        assert!(
            got[0].to_string().contains(field),
            "the line names the form field: {}",
            got[0]
        );
    }
}

#[test]
fn links_a_widget_entry_naming_no_row_is_refused_form_no_such_target() {
    let mut map = all_shapes();
    map["widgets"][0]["fill"] = json!({ "row": "Grat" });
    map["widgets"][1]["fill"] = json!({ "track": { "kind": "track", "name": "Ink" } });
    let got = widget_errors(map);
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
            ("widgets/0/fill/row", "row Grat"),
            ("widgets/1/fill/track", "track Ink")
        ]
    );
    assert_eq!(got.len(), 2, "one error per bad target: {got:?}");
    let mut map = all_shapes();
    map["widgets"][0]["fill"] = json!({ "kinds": ["item", "spell"] });
    let got = widget_errors(map);
    assert!(
        matches!(&got[..], [LinkError::FormNoSuchTarget { field, .. }] if field == "widgets/0/fill/kinds/1"),
        "{got:?}"
    );
}

#[test]
fn links_a_group_box_naming_no_field_is_refused_form_no_such_field() {
    let mut map = all_shapes();
    map["groups"][0]["boxes"][1]["field"] = json!("Tick 9");
    let got = widget_errors(map);
    assert!(
        matches!(&got[..], [LinkError::FormNoSuchField { field }] if field == "groups/0/boxes/1/field"),
        "{got:?}"
    );
    one_at(&got, "groups/0/boxes/1/field");
}

#[test]
fn links_a_group_box_past_the_fields_widgets_is_refused_form_no_such_widget() {
    for (field, widget, widgets) in [("Pair", 2, 2), ("Tick 2", 1, 1)] {
        let mut map = all_shapes();
        map["groups"][0]["boxes"][2] = json!({ "field": field, "widget": widget });
        let got = widget_errors(map);
        assert!(
            matches!(&got[..], [LinkError::FormNoSuchWidget { field: at, name, widgets: n, .. }]
                if at == "groups/0/boxes/2/widget" && name == field && *n == widgets),
            "{got:?}"
        );
        one_at(&got, "groups/0/boxes/2/widget");
    }
}

#[test]
fn links_a_group_box_on_a_text_field_or_a_box_with_no_on_state_is_refused_form_field_kind() {
    for bad in [
        json!({ "field": "Box 3" }),
        json!({ "field": "Notes", "widget": 1 }),
        json!({ "field": "Sheet.Name" }),
        json!({ "field": "Blank" }),
    ] {
        let mut map = all_shapes();
        map["groups"][1]["boxes"][0] = bad.clone();
        let got = widget_errors(map);
        assert!(
            matches!(&got[..], [LinkError::FormFieldKind { field, .. }] if field == "groups/1/boxes/0"),
            "{bad}: {got:?}"
        );
        one_at(&got, "groups/1/boxes/0");
    }
}

#[test]
fn links_a_group_filled_from_no_row_or_track_is_refused_form_no_such_target() {
    let mut map = all_shapes();
    map["groups"][0]["fill"] = json!({ "track": { "kind": "track", "name": "Ink" } });
    map["groups"][1]["fill"] = json!({ "row": "Oil" });
    let got = widget_errors(map);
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
            ("groups/0/fill/track", "track Ink"),
            ("groups/1/fill/row", "row Oil")
        ]
    );
    assert_eq!(
        got.len(),
        2,
        "one error per bad target, not a second NoSuchRecord: {got:?}"
    );
}

#[test]
fn links_a_group_filled_from_kinds_or_with_no_box_is_refused_form_map() {
    let form_map_at = |map: Value, at: &str| {
        let got = widget_errors(map);
        assert!(
            !got.is_empty()
                && got
                    .iter()
                    .all(|e| matches!(e, LinkError::FormMap { field, .. } if field == at)),
            "{at}: {got:?}"
        );
    };
    let mut map = all_shapes();
    map["groups"][0]["fill"] = json!({ "kinds": ["item"] });
    form_map_at(map, "groups/0/fill");
    let mut map = all_shapes();
    map["groups"][1]["boxes"] = json!([]);
    form_map_at(map, "groups/1/boxes");
    // A widgets entry without its widget index, and a map with none of the three shapes.
    let mut map = all_shapes();
    map["widgets"][0].as_object_mut().unwrap().remove("widget");
    form_map_at(map, "widgets/0");
    form_map_at(json!({}), "");
}

#[test]
fn links_one_widget_filled_by_two_entries_is_refused_form_widget_twice() {
    let twice = |plant: &dyn Fn(&mut Value), at: &str, first: &str| {
        let mut map = all_shapes();
        plant(&mut map);
        let got = widget_errors(map);
        assert!(
            matches!(&got[..], [LinkError::FormWidgetTwice { field, first: f }] if field == at && f == first),
            "{at}: {got:?}"
        );
        one_at(&got, at);
    };
    // A `fields` entry and a `widgets` entry on one field.
    twice(
        &|m| m["widgets"][0] = json!({ "field": "Box 1", "widget": 0, "fill": { "row": "Wits" } }),
        "widgets/0",
        "fields/Box 1",
    );
    // Two `widgets` entries on one widget.
    twice(
        &|m| m["widgets"][1]["widget"] = json!(0),
        "widgets/1",
        "widgets/0",
    );
    // One box in two groups, and twice in one group.
    twice(
        &|m| m["groups"][1]["boxes"][0] = json!({ "field": "Tick 1" }),
        "groups/1/boxes/0",
        "groups/0/boxes/0",
    );
    twice(
        &|m| m["groups"][0]["boxes"][1] = json!({ "field": "Tick 1" }),
        "groups/0/boxes/1",
        "groups/0/boxes/0",
    );
    // A whole-field box ref and a widget ref of that field.
    twice(
        &|m| m["groups"][1]["boxes"][0] = json!({ "field": "Pair" }),
        "groups/1/boxes/0",
        "groups/0/boxes/2",
    );
}

/// `all_shapes` with two `marks` entries on the widget form's two A4 pages (595 by 842 points).
fn with_marks() -> Value {
    let mut map = all_shapes();
    map["marks"] = json!([
        { "page": 1, "x": 40, "y": 40, "shape": "dot", "max": 10, "fill": { "row": "Grit" } },
        { "page": 2, "x": 500, "y": 800, "shape": "cross", "size": 12, "max": 4,
          "fill": { "track": { "kind": "track", "name": "Oil" } } }
    ]);
    map
}

#[test]
fn a_mark_off_the_page_and_a_mark_on_a_missing_page_are_refused() {
    assert_eq!(check_links(&widget_pack(with_marks())), Ok(()));
    let mut only = json!({});
    only["marks"] = with_marks()["marks"].clone();
    assert_eq!(check_links(&widget_pack(only)), Ok(()), "marks alone are a map");

    let place = |plant: &dyn Fn(&mut Value), at: &str, says: &str| {
        let mut map = with_marks();
        plant(&mut map);
        let got = widget_errors(map);
        assert!(
            matches!(&got[..], [LinkError::FormMarkPlace { field, .. }] if field == at),
            "{at}: {got:?}"
        );
        one_at(&got, at);
        assert!(got[0].to_string().contains(says), "{}", got[0]);
    };
    // Off the page: the first mark past the left edge, the last of a row past the right edge (560 +
    // 3 * 18 + 6 = 620 > 595), a mark past the top (840 + 6 > 842).
    place(&|m| m["marks"][0]["x"] = json!(2), "marks/0", "off page 1");
    place(&|m| m["marks"][1]["x"] = json!(560), "marks/1", "off page 2");
    place(&|m| m["marks"][1]["y"] = json!(840), "marks/1", "off page 2");
    // A page the form does not have.
    place(&|m| m["marks"][1]["page"] = json!(3), "marks/1/page", "2 page(s)");
    // With no form at all, every page is missing.
    let mut files = good();
    let mut map = json!({});
    map["marks"] = with_marks()["marks"].clone();
    files.insert(FORM_MAP, map);
    let mut p = pack(&files);
    p.members.remove(FORM);
    let got = check_links(&p).expect_err("no form, no page");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got.iter().all(|e| matches!(e, LinkError::FormMarkPlace { .. })), "{got:?}");
    // A fill naming nothing, and a shape the schema lacks.
    let mut map = with_marks();
    map["marks"][0]["fill"] = json!({ "row": "Luck" });
    assert!(matches!(&widget_errors(map)[..], [LinkError::FormNoSuchTarget { field, .. }] if field == "marks/0/fill/row"));
    let mut map = with_marks();
    map["marks"][0]["shape"] = json!("star");
    assert!(matches!(&widget_errors(map)[..], [LinkError::FormMap { field, .. }] if field == "marks/0/shape"));
}
