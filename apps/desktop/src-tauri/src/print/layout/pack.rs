//! A pack character's printed sheet (technical-design §6, §7.9; docs/packs/sheet-layout.md): the
//! pack's `layout/sheet.json` turned into a `SheetDocument`, piece by piece, as the sheet tab
//! (`apps/desktop/src/packs/PackSheetTab.tsx`) draws it. Every number is an engine explanation row's
//! `value`, printed as given with its parts; nothing here works a number out (R-7). A row no piece
//! places (a slot count, a warning row) prints after the pages under "More rows", so no row is
//! dropped. A pack with no layout prints the default sheet: every row, then the records picked at
//! each pick list.

use std::collections::{BTreeMap, BTreeSet};

use formula_sheet::Row;
use serde_json::Value;

use crate::print::model::{Look, Place, SheetBlock, SheetDocument, SheetImage, SheetRow};

/// What a pack character's sheet is made from: the engine's rows, the character's picks by pick
/// list, the pack's records and members (its layout and images), and the sheet's title and paper.
pub struct PackSheet<'a> {
    pub title: String,
    pub paper: &'static str,
    pub rows: &'a [Row],
    pub picks: &'a BTreeMap<String, Vec<String>>,
    pub records: &'a [Value],
    pub members: &'a BTreeMap<String, Vec<u8>>,
}

/// The layout member of a pack file (docs/packs/sheet-layout.md).
pub(crate) const LAYOUT_MEMBER: &str = "layout/sheet.json";

fn text<'v>(v: &'v Value, key: &str) -> &'v str {
    v.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// One engine row as a printed line: its label (or the piece's), its value, its parts as notes.
/// A row the engine did not give prints `not computed`, as the sheet tab does.
fn row_line(rows: &[Row], id: &str, label: Option<&str>) -> SheetRow {
    match rows.iter().find(|r| r.id == id) {
        Some(row) => SheetRow::new(label.unwrap_or(&row.label), [row.value.clone()])
            .with_notes(row.parts.iter().map(|p| format!("{}: {}", p.label, p.value))),
        None => SheetRow::new(label.unwrap_or(id), ["not computed".to_owned()]),
    }
}

fn place(piece: &Value) -> Place {
    let n = |key: &str, default: u64| piece.pointer(&format!("/place/{key}")).and_then(Value::as_u64).unwrap_or(default) as u8;
    let under = piece.pointer("/place/under").and_then(Value::as_bool).unwrap_or(false);
    Place { x: n("x", 0), span: n("span", 12), under, row_span: n("row_span", 1) }
}

/// The pack's sheet: its layout's pages (each page's title a section title, each later page on a
/// new page), then the rows no piece placed. A piece the rules do not have is refused by name.
pub fn layout(sheet: &PackSheet) -> Result<SheetDocument, String> {
    let picked: BTreeSet<&str> = sheet.picks.values().flatten().map(String::as_str).collect();
    let mut placed: BTreeSet<String> = BTreeSet::new();
    let mut blocks = Vec::new();
    let layout: Option<Value> = match sheet.members.get(LAYOUT_MEMBER) {
        Some(bytes) => Some(serde_json::from_slice(bytes).map_err(|err| format!("print.pack_layout: {LAYOUT_MEMBER}: {err}"))?),
        None => None,
    };
    let pages = layout.as_ref().and_then(|l| l.get("pages")).and_then(Value::as_array).cloned().unwrap_or_default();
    for (page_index, page) in pages.iter().enumerate() {
        let mut page_blocks = Vec::new();
        if let Some(title) = page.get("title").and_then(Value::as_str) {
            page_blocks.push(SheetBlock::new(title, vec![]).in_look(Look::SectionTitle));
        }
        for (piece_index, piece) in page.get("pieces").and_then(Value::as_array).into_iter().flatten().enumerate() {
            let heading = text(piece, "heading");
            let block = match text(piece, "piece") {
                "text" => SheetBlock::new(heading, vec![SheetRow::new(text(piece, "text"), [])]),
                "number" => {
                    let id = text(piece, "row");
                    placed.insert(id.to_owned());
                    SheetBlock::new(heading, vec![row_line(sheet.rows, id, piece.get("label").and_then(Value::as_str))])
                }
                "track" => {
                    let name = piece.pointer("/track/name").and_then(Value::as_str).unwrap_or_default();
                    let ids = [format!("{name}.current"), format!("{name}.max")];
                    let lines = ids.iter().map(|id| row_line(sheet.rows, id, None)).collect();
                    placed.extend(ids);
                    SheetBlock::new(heading, lines)
                }
                "box_group" => {
                    let boxes = piece.get("boxes").and_then(Value::as_u64).unwrap_or(0) as usize;
                    SheetBlock::new(heading, vec![SheetRow::new(text(piece, "label"), ["□".repeat(boxes)])])
                }
                "list" => {
                    let kinds: Vec<&str> = piece.get("kinds").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
                    let blank = piece.get("blank_lines").and_then(Value::as_u64).unwrap_or(0) as usize;
                    let mut lines: Vec<SheetRow> = sheet
                        .records
                        .iter()
                        .filter(|r| kinds.contains(&text(r, "kind")) && picked.contains(text(r, "name")))
                        .map(|r| SheetRow::new(text(r, "name"), []))
                        .collect();
                    lines.extend(std::iter::repeat_with(|| SheetRow::new("", [])).take(blank));
                    SheetBlock::new(heading, lines)
                }
                "rule_text" => {
                    let (kind, name) = (piece.pointer("/record/kind").and_then(Value::as_str), piece.pointer("/record/name").and_then(Value::as_str));
                    let record = sheet.records.iter().find(|r| r.get("kind").and_then(Value::as_str) == kind && r.get("name").and_then(Value::as_str) == name);
                    let name = name.unwrap_or_default();
                    let words = record.and_then(|r| r.get("text")).and_then(Value::as_str).map(str::to_owned).unwrap_or_else(|| format!("{name} has no text in this pack"));
                    SheetBlock::new(if heading.is_empty() { name } else { heading }, vec![SheetRow::new(words, [])])
                }
                "image" => {
                    let member = text(piece, "image");
                    let bytes = sheet.members.get(member).cloned().unwrap_or_default();
                    let image = SheetImage { path: format!("/{member}"), source: member.to_owned(), bytes };
                    SheetBlock::new(heading, vec![]).in_look(Look::Portrait).with_image(Some(image))
                }
                other => return Err(format!("print.pack_layout: /pages/{page_index}/pieces/{piece_index}/piece: `{other}` is not a sheet piece")),
            };
            page_blocks.push(block.at(place(piece)));
        }
        if page_index > 0 {
            if let Some(first) = page_blocks.first_mut() {
                first.new_page = true;
            }
        }
        blocks.extend(page_blocks);
    }
    let rest: Vec<SheetRow> = sheet.rows.iter().filter(|r| !placed.contains(&r.id)).map(|r| row_line(sheet.rows, &r.id, None)).collect();
    if !rest.is_empty() {
        blocks.push(SheetBlock::new(if layout.is_some() { "More rows" } else { "Rows" }, rest));
    }
    if layout.is_none() {
        for (list, names) in sheet.picks {
            blocks.push(SheetBlock::new(list.as_str(), names.iter().map(|n| SheetRow::new(n.as_str(), [])).collect()));
        }
    }
    Ok(SheetDocument { title: sheet.title.clone(), paper: sheet.paper, blocks })
}

/// The foot line of every page of a pack's sheet (decisions.md §4.4): the pack's name, version,
/// maker and licence, from its manifest. A licence of an SPDX id and text prints both.
pub fn foot_line(manifest: &Value) -> String {
    let license = match manifest.get("license") {
        Some(l @ Value::Object(_)) => format!("{}: {}", text(l, "spdx"), text(l, "text")),
        Some(l) => l.as_str().unwrap_or_default().to_owned(),
        None => String::new(),
    };
    format!("{} {} · {} · {license}", text(manifest, "name"), text(manifest, "version"), text(manifest, "maker"))
}
