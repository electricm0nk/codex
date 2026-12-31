//! A pack's sheet form, filled for one character (docs/packs/sheet-layout.md, "The sheet form"):
//! each field the pack's field map names gets its engine value as the field's value and as the
//! appearance a viewer and a printer draw; every page gets the pack's foot line. The fill computes
//! nothing: a `row` is the engine row's value, a `track` its `.current` and `.max` rows, a `kinds`
//! entry the names of the records of those kinds the character picked, as the sheet's pieces print
//! them. A value longer than its field is never cut silently: the field shows the part that fits,
//! ending in `…`, and the whole value prints on a page added after the form's own pages, which a
//! warning names.

use std::collections::{BTreeMap, BTreeSet};

use codex_pack::{FieldKind, FormWidget};
use formula_sheet::Row;
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, ObjectId, Stream};
use serde_json::Value;

/// The resource name of the standard Helvetica font every appearance the fill writes uses.
const FONT: &str = "CxHelv";
/// The inner margin of a field, in points.
const PAD: f32 = 2.0;
/// The largest size of a field whose `DA` sets the size 0 ("fit"), and the default for a list.
const AUTO_MAX: f32 = 12.0;
const AUTO_MULTILINE: f32 = 9.0;
/// The foot line's size, in points, and its smallest size once it is shrunk to the page's width.
const FOOT_SIZE: f32 = 6.0;
/// The text of the added page.
const ADDED_SIZE: f32 = 10.0;
const ADDED_MARGIN: f32 = 36.0;
/// Field flag Multiline (PDF 32000-1, table 228: bit 13).
const MULTILINE: i64 = 1 << 12;
/// Annotation flags Print, ReadOnly, Locked (table 165).
const FOOT_FLAGS: i64 = 4 | 64 | 128;

/// A filled sheet: the saved PDF, and a line for each field whose value did not fit.
pub struct FilledForm {
    pub pdf: Vec<u8>,
    pub warnings: Vec<String>,
}

/// What fills one field, as the sheet's pieces print it; a row the engine did not give is
/// `not computed`, as the printed sheet says.
pub fn field_text(target: &Value, rows: &[Row], records: &[Value], picks: &BTreeMap<String, Vec<String>>) -> String {
    let row = |id: &str| rows.iter().find(|r| r.id == id).map_or_else(|| "not computed".to_owned(), |r| r.value.clone());
    if let Some(id) = target.get("row").and_then(Value::as_str) {
        return row(id);
    }
    if let Some(name) = target.pointer("/track/name").and_then(Value::as_str) {
        return format!("{} / {}", row(&format!("{name}.current")), row(&format!("{name}.max")));
    }
    let kinds: Vec<&str> = target.get("kinds").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    let picked: BTreeSet<&str> = picks.values().flatten().map(String::as_str).collect();
    let text = |r: &Value, key: &str| r.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    records
        .iter()
        .filter(|r| kinds.contains(&text(r, "kind").as_str()) && picked.contains(text(r, "name").as_str()))
        .map(|r| text(r, "name"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// One field of the form by its full name: the field's object, its kind and its widgets, as
/// `codex_pack::form_fields` lists them (the checker's own definition of a widget's index).
struct Field {
    id: ObjectId,
    kind: FieldKind,
    widgets: Vec<FormWidget>,
}

fn deref<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Object> {
    doc.dereference(o).ok().map(|(_, o)| o)
}

fn num(doc: &Document, o: &Object) -> Option<f32> {
    match deref(doc, o)? {
        Object::Integer(i) => Some(*i as f32),
        Object::Real(r) => Some(*r),
        _ => None,
    }
}

fn rect(doc: &Document, o: Option<&Object>) -> Option<[f32; 4]> {
    let a = deref(doc, o?)?.as_array().ok()?;
    let n: Vec<f32> = a.iter().filter_map(|v| num(doc, v)).collect();
    (n.len() == 4).then(|| [n[0].min(n[2]), n[1].min(n[3]), n[0].max(n[2]), n[1].max(n[3])])
}

/// The field a widget shows: the widget itself when it carries the field's name, else its parent.
fn field_of(doc: &Document, widget: ObjectId) -> ObjectId {
    let dict = doc.get_dictionary(widget).ok();
    match dict.filter(|d| !d.has(b"T")).and_then(|d| d.get(b"Parent").ok()).and_then(|p| p.as_reference().ok()) {
        Some(parent) => parent,
        None => widget,
    }
}

/// The form's fields that hold a value, by full name (`parent.child`), the same names and widget
/// indexes the checker gives a field map (`codex_pack::form_fields`). shortcut: a field none of
/// whose widgets is an indirect object is left out (nothing can address it to write); read such a
/// widget in place when a form needs it.
fn fields_in(doc: &Document, form: &[u8]) -> BTreeMap<String, Field> {
    codex_pack::form_fields(form)
        .into_iter()
        .filter_map(|(name, f)| {
            let id = field_of(doc, f.widgets.iter().find_map(|w| w.id)?);
            Some((name, Field { id, kind: f.kind, widgets: f.widgets }))
        })
        .collect()
}

/// `fields_in` of a document already loaded.
#[cfg(test)]
fn fields(doc: &Document) -> BTreeMap<String, Field> {
    let mut form = vec![];
    doc.clone().save_to(&mut form).expect("the form saves");
    fields_in(doc, &form)
}

/// A field attribute (`DA`, `Q`, `Ff`) from the object or the first field above it that sets it,
/// else the form's own default (`/AcroForm`).
fn inherited(doc: &Document, from: ObjectId, key: &[u8]) -> Option<Object> {
    let mut at = Some(from);
    let mut seen = BTreeSet::new();
    while let Some(id) = at.filter(|id| seen.insert(*id)) {
        let dict = doc.get_dictionary(id).ok()?;
        if let Ok(v) = dict.get(key) {
            return deref(doc, v).cloned();
        }
        at = dict.get(b"Parent").ok().and_then(|p| p.as_reference().ok());
    }
    let acro = doc.catalog().ok()?.get(b"AcroForm").ok().and_then(|a| deref(doc, a))?.as_dict().ok()?;
    acro.get(key).ok().and_then(|v| deref(doc, v)).cloned()
}

fn is_multiline(doc: &Document, field: ObjectId) -> bool {
    inherited(doc, field, b"Ff").and_then(|f| f.as_i64().ok()).unwrap_or(0) & MULTILINE != 0
}

fn widget_id(w: &FormWidget, name: &str) -> Result<ObjectId, String> {
    w.id.ok_or_else(|| format!("form/sheet.pdf: field {name} has a widget that is not an indirect object; the print cannot write it."))
}

fn kind_name(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Text => "a text field",
        FieldKind::CheckBox => "a check box",
        FieldKind::Other => "a button, choice or signature field",
    }
}

/// Helvetica's advance widths (thousandths of the size) of the printable ASCII characters; any
/// other character counts as 1000, the widest, so a width is never under-measured.
const WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667, 611, 778, 722,
    278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333,
    500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

fn width(s: &str, size: f32) -> f32 {
    s.chars().map(|c| if (' '..='~').contains(&c) { WIDTHS[c as usize - 32] as f32 } else { 1000.0 }).sum::<f32>() * size / 1000.0
}

/// The text as the standard font's WinAnsi bytes. shortcut: a character outside WinAnsi prints as
/// `?` (the field's value keeps it); embed a font when a pack needs another script.
fn win_ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            ' '..='~' => c as u8,
            '\u{a0}'..='\u{ff}' => c as u32 as u8,
            '€' => 0x80,
            '…' => 0x85,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            _ => b'?',
        })
        .collect()
}

/// The longest start of `s` that fits `avail` with `…` after it.
fn ellipsize(s: &str, avail: f32, size: f32) -> String {
    let mut out: String = s.to_owned();
    while !out.is_empty() && width(&format!("{out}…"), size) > avail {
        out.pop();
    }
    format!("{}…", out.trim_end())
}

/// Lines of at most `avail` wide: a line break of the text stays one; a word longer than a line is
/// broken by character.
fn wrap(text: &str, avail: f32, size: f32) -> Vec<String> {
    let mut lines = vec![];
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let joined = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
            if width(&joined, size) <= avail {
                line = joined;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            for c in word.chars() {
                if !line.is_empty() && width(&format!("{line}{c}"), size) > avail {
                    lines.push(std::mem::take(&mut line));
                }
                line.push(c);
            }
        }
        lines.push(line);
    }
    lines
}

/// The font size a field's `DA` sets (`/<font> <size> Tf`); 0 or none means "fit".
fn da_size(da: &[u8]) -> f32 {
    let da = String::from_utf8_lossy(da);
    let tokens: Vec<&str> = da.split_whitespace().collect();
    tokens.iter().position(|t| *t == "Tf").and_then(|i| i.checked_sub(1)).and_then(|i| tokens[i].parse().ok()).unwrap_or(0.0)
}

/// The lines a field of `w` by `h` shows of `text`, their size, and whether the text was cut.
fn fit(text: &str, w: f32, h: f32, size: f32, multiline: bool) -> (Vec<String>, f32, bool) {
    let avail = w - 2.0 * PAD;
    let size = if size > 0.0 { size } else if multiline { AUTO_MULTILINE.min(h - 2.0 * PAD).max(1.0) } else { ((h - 2.0 * PAD) / 1.15).clamp(1.0, AUTO_MAX) };
    if !multiline {
        return if width(text, size) <= avail { (vec![text.to_owned()], size, false) } else { (vec![ellipsize(text, avail, size)], size, true) };
    }
    let mut lines = wrap(text, avail, size);
    let room = (((h - 2.0 * PAD) / (size * 1.15)).floor() as usize).max(1);
    if lines.len() <= room {
        return (lines, size, false);
    }
    lines.truncate(room);
    let last = lines.pop().unwrap_or_default();
    lines.push(ellipsize(&format!("{last} "), avail, size));
    (lines, size, true)
}

/// An appearance stream of `w` by `h` that draws `lines` at `size`, left, centred or right
/// (`quadding` 0, 1, 2), top down; the font is in the stream's own resources.
fn appearance(doc: &mut Document, font: ObjectId, lines: &[String], size: f32, w: f32, h: f32, quadding: i64, multiline: bool) -> Result<ObjectId, String> {
    let lead = size * 1.15;
    let mut ops = vec![Operation::new("BMC", vec!["Tx".into()]), Operation::new("q", vec![]), Operation::new("BT", vec![]), Operation::new("Tf", vec![FONT.into(), size.into()]), Operation::new("g", vec![0.into()])];
    for (i, line) in lines.iter().enumerate() {
        let x = match quadding {
            1 => (w - width(line, size)) / 2.0,
            2 => w - PAD - width(line, size),
            _ => PAD,
        };
        let y = if multiline { h - PAD - size - i as f32 * lead } else { ((h - size * 0.718) / 2.0).max(0.0) };
        ops.push(Operation::new("Tm", vec![1.into(), 0.into(), 0.into(), 1.into(), x.into(), y.into()]));
        ops.push(Operation::new("Tj", vec![Object::String(win_ansi(line), lopdf::StringFormat::Literal)]));
    }
    ops.extend([Operation::new("ET", vec![]), Operation::new("Q", vec![]), Operation::new("EMC", vec![])]);
    let content = Content { operations: ops }.encode().map_err(|e| e.to_string())?;
    let dict = dictionary! {
        "Type" => "XObject", "Subtype" => "Form",
        "BBox" => vec![0.into(), 0.into(), w.into(), h.into()],
        "Resources" => dictionary! { "Font" => dictionary! { FONT => font } },
    };
    Ok(doc.add_object(Stream::new(dict, content)))
}

/// A page's box, from the page or the page tree above it; A4 when none says.
fn media_box(doc: &Document, page: ObjectId) -> [f32; 4] {
    let mut at = Some(page);
    let mut seen = BTreeSet::new();
    while let Some(id) = at.filter(|id| seen.insert(*id)) {
        let Ok(dict) = doc.get_dictionary(id) else { break };
        if let Some(r) = rect(doc, dict.get(b"MediaBox").ok()) {
            return r;
        }
        at = dict.get(b"Parent").ok().and_then(|p| p.as_reference().ok());
    }
    [0.0, 0.0, 595.0, 842.0]
}

/// Puts an annotation on a page, whose `Annots` may be absent, an array, or a reference to one.
fn annotate(doc: &mut Document, page: ObjectId, annotation: ObjectId) -> Result<(), String> {
    let annots = doc.get_dictionary(page).map_err(|e| e.to_string())?.get(b"Annots").ok().cloned();
    let list = match &annots {
        Some(Object::Reference(id)) => doc.get_object_mut(*id).and_then(Object::as_array_mut).map_err(|e| e.to_string())?,
        Some(Object::Array(_)) => doc.get_dictionary_mut(page).and_then(|d| d.get_mut(b"Annots")).and_then(Object::as_array_mut).map_err(|e| e.to_string())?,
        _ => {
            doc.get_dictionary_mut(page).map_err(|e| e.to_string())?.set("Annots", Vec::<Object>::new());
            doc.get_dictionary_mut(page).and_then(|d| d.get_mut(b"Annots")).and_then(Object::as_array_mut).map_err(|e| e.to_string())?
        }
    };
    list.push(annotation.into());
    Ok(())
}

/// The foot line at the foot of a page, as a locked, printing annotation with its own appearance
/// (so the page's own resources are not touched). Shrunk to the page's width, never cut.
fn foot(doc: &mut Document, font: ObjectId, page: ObjectId, line: &str) -> Result<(), String> {
    let [x0, y0, x1, _] = media_box(doc, page);
    let w = x1 - x0 - 36.0;
    let size = FOOT_SIZE.min(w / width(line, 1.0).max(1.0));
    let h = size * 1.6;
    let ap = appearance(doc, font, &[line.to_owned()], size, w, h, 1, false)?;
    let annotation = doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Stamp", "F" => FOOT_FLAGS,
        "Rect" => vec![(x0 + 18.0).into(), (y0 + 4.0).into(), (x0 + 18.0 + w).into(), (y0 + 4.0 + h).into()],
        "Contents" => lopdf::text_string(line), "P" => page,
        "AP" => dictionary! { "N" => ap },
    });
    annotate(doc, page, annotation)
}

/// Adds pages after the last with each cut field's whole value, and returns the first's number.
fn added_pages(doc: &mut Document, font: ObjectId, cut: &[(String, String)], foot_line: &str) -> Result<usize, String> {
    let pages = doc.get_pages();
    let first_number = pages.len() + 1;
    let last = *pages.values().last().ok_or("the sheet form has no page")?;
    let [x0, y0, x1, y1] = media_box(doc, last);
    let root = doc.catalog().and_then(|c| c.get(b"Pages")).and_then(Object::as_reference).map_err(|e| e.to_string())?;
    let avail = x1 - x0 - 2.0 * ADDED_MARGIN;
    let lead = ADDED_SIZE * 1.3;
    let mut lines: Vec<(f32, String)> = vec![(ADDED_MARGIN, "Values longer than their field on the sheet".to_owned()), (ADDED_MARGIN, String::new())];
    for (name, value) in cut {
        lines.push((ADDED_MARGIN, format!("{name}:")));
        lines.extend(wrap(value, avail - 12.0, ADDED_SIZE).into_iter().map(|l| (ADDED_MARGIN + 12.0, l)));
    }
    let per_page = (((y1 - y0 - 2.0 * ADDED_MARGIN) / lead).floor() as usize).max(1);
    for chunk in lines.chunks(per_page) {
        let mut ops = vec![Operation::new("BT", vec![]), Operation::new("Tf", vec![FONT.into(), ADDED_SIZE.into()])];
        for (i, (x, line)) in chunk.iter().enumerate() {
            let y = y1 - ADDED_MARGIN - ADDED_SIZE - i as f32 * lead;
            ops.push(Operation::new("Tm", vec![1.into(), 0.into(), 0.into(), 1.into(), (x0 + x).into(), y.into()]));
            ops.push(Operation::new("Tj", vec![Object::String(win_ansi(line), lopdf::StringFormat::Literal)]));
        }
        ops.push(Operation::new("ET", vec![]));
        let content = doc.add_object(Stream::new(dictionary! {}, Content { operations: ops }.encode().map_err(|e| e.to_string())?));
        let page = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => root, "Contents" => content,
            "MediaBox" => vec![x0.into(), y0.into(), x1.into(), y1.into()],
            "Resources" => dictionary! { "Font" => dictionary! { FONT => font } },
        });
        let tree = doc.get_dictionary_mut(root).map_err(|e| e.to_string())?;
        let count = tree.get(b"Count").and_then(Object::as_i64).unwrap_or(0);
        tree.set("Count", count + 1);
        tree.get_mut(b"Kids").and_then(Object::as_array_mut).map_err(|e| e.to_string())?.push(page.into());
        foot(doc, font, page, foot_line)?;
    }
    Ok(first_number)
}

/// Draws `value` as the appearance of one text widget, by the field's size rule (`fit`); true when
/// the value was cut.
fn draw(doc: &mut Document, font: ObjectId, widget: ObjectId, name: &str, value: &str, multiline: bool) -> Result<bool, String> {
    let dict = doc.get_dictionary(widget).map_err(|e| e.to_string())?;
    let [x0, y0, x1, y1] = rect(doc, dict.get(b"Rect").ok()).ok_or_else(|| format!("form/sheet.pdf: field {name} has a widget with no /Rect."))?;
    let da = inherited(doc, widget, b"DA").and_then(|o| o.as_str().ok().map(<[u8]>::to_vec)).unwrap_or_default();
    let q = inherited(doc, widget, b"Q").and_then(|o| o.as_i64().ok()).unwrap_or(0);
    let (lines, size, cut) = fit(value, x1 - x0, y1 - y0, da_size(&da), multiline);
    let ap = appearance(doc, font, &lines, size, x1 - x0, y1 - y0, q, multiline)?;
    doc.get_dictionary_mut(widget).map_err(|e| e.to_string())?.set("AP", dictionary! { "N" => ap });
    Ok(cut)
}

/// A `widgets` or `groups` list of the map, or none.
fn entries<'a>(map: Option<&'a Value>, key: &str) -> impl Iterator<Item = (usize, &'a Value)> {
    map.and_then(|m| m.get(key)).and_then(Value::as_array).into_iter().flatten().enumerate()
}

/// The marks of a `marks` entry, `count` of its spots, as one locked, printing annotation over
/// them, drawn in page space (its box is its rectangle): page content, so no field changes.
fn draw_marks(doc: &mut Document, page: ObjectId, at: &str, spots: &codex_pack::MarkSpots, shape: &str, count: usize) -> Result<(), String> {
    let r = spots.size / 2.0;
    let (first, last) = (spots.centres[0], spots.centres[spots.centres.len() - 1]);
    let bbox: Vec<Object> = vec![(first.0 - r).into(), (first.1 - r).into(), (last.0 + r).into(), (last.1 + r).into()];
    let op = |name: &str, n: &[f32]| Operation::new(name, n.iter().map(|v| Object::Real(*v)).collect());
    // A cross's stroke is a sixth of its size; a dot is four Bézier quarters (k = 0.5523).
    let mut ops = vec![op("g", &[0.0]), op("G", &[0.0]), op("w", &[spots.size / 6.0])];
    let k = 0.5523 * r;
    for &(x, y) in spots.centres.iter().take(count) {
        match shape {
            "box" => ops.extend([op("re", &[x - r, y - r, spots.size, spots.size]), op("f", &[])]),
            "cross" => ops.extend([op("m", &[x - r, y - r]), op("l", &[x + r, y + r]), op("m", &[x - r, y + r]), op("l", &[x + r, y - r]), op("S", &[])]),
            _ => ops.extend([
                op("m", &[x + r, y]),
                op("c", &[x + r, y + k, x + k, y + r, x, y + r]),
                op("c", &[x - k, y + r, x - r, y + k, x - r, y]),
                op("c", &[x - r, y - k, x - k, y - r, x, y - r]),
                op("c", &[x + k, y - r, x + r, y - k, x + r, y]),
                op("f", &[]),
            ]),
        }
    }
    let content = Content { operations: ops }.encode().map_err(|e| e.to_string())?;
    let ap = doc.add_object(Stream::new(dictionary! { "Type" => "XObject", "Subtype" => "Form", "BBox" => bbox.clone() }, content));
    let annotation = doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Stamp", "F" => FOOT_FLAGS, "Rect" => bbox, "P" => page,
        "NM" => lopdf::text_string(at), "AP" => dictionary! { "N" => ap },
    });
    annotate(doc, page, annotation)
}

/// The sheet form filled from the field map (`form/fields.json`, or none) and saved: each `fields`
/// entry's value and appearance is its engine value; a `widgets` entry draws one widget only and
/// leaves the field's value alone; a `groups` entry marks its check boxes up to its number; a
/// `marks` entry draws that many marks of its own at its page position, changing no field. Every
/// page carries the foot line, and the copy sets `NeedAppearances` false so a viewer draws the
/// appearances written here rather than rebuilding them from the field values.
pub fn fill(form: &[u8], map: Option<&Value>, values: impl Fn(&Value) -> String, foot_line: &str) -> Result<FilledForm, String> {
    let mut doc = Document::load_mem(form).map_err(|e| format!("form/sheet.pdf: {e}"))?;
    let font = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" });
    let fields = fields_in(&doc, form);
    // What prints whole on the added page: (name, value, the warning up to its page number).
    let mut cut: Vec<(String, String, String)> = vec![];
    let long = |name: &str| format!("{name}: the value is longer than its field; the field ends in … and the whole value prints on page");
    let empty = serde_json::Map::new();
    for (name, target) in map.and_then(|m| m.get("fields")).and_then(Value::as_object).unwrap_or(&empty) {
        let field = fields.get(name).ok_or_else(|| format!("form/fields.json::fields/{name}: the sheet form has no field of this name."))?;
        if field.kind != FieldKind::Text {
            return Err(format!("form/fields.json::fields/{name}: the form field is {}; the map fills text fields only.", kind_name(field.kind)));
        }
        let multiline = is_multiline(&doc, field.id);
        let value = values(target);
        let value = if multiline { value } else { value.replace('\n', ", ") };
        // UTF-16 with its mark: some readers' PDFDocEncoding tables drop a line break.
        let mut v = vec![];
        lopdf::encode_utf16_be(&value, &mut v);
        let v = Object::String(v, lopdf::StringFormat::Hexadecimal);
        doc.get_dictionary_mut(field.id).map_err(|e| e.to_string())?.set("V", v);
        let mut was_cut = false;
        for w in &field.widgets {
            was_cut |= draw(&mut doc, font, widget_id(w, name)?, name, &value, multiline)?;
        }
        if was_cut {
            cut.push((name.clone(), value, long(name)));
        }
    }
    for (i, entry) in entries(map, "widgets") {
        let name = entry.get("field").and_then(Value::as_str).unwrap_or_default();
        let field = fields.get(name).ok_or_else(|| format!("form/fields.json::widgets/{i}: the sheet form has no field {name}."))?;
        if field.kind != FieldKind::Text {
            return Err(format!("form/fields.json::widgets/{i}: the form field {name} is {}; a widget entry fills one widget of a text field.", kind_name(field.kind)));
        }
        let index = entry.get("widget").and_then(Value::as_u64).unwrap_or(0) as usize;
        let w = field.widgets.get(index).ok_or_else(|| format!("form/fields.json::widgets/{i}: the field {name} has no widget {index}."))?;
        let multiline = is_multiline(&doc, field.id);
        let value = values(entry.get("fill").unwrap_or(&Value::Null));
        let value = if multiline { value } else { value.replace('\n', ", ") };
        let label = format!("{name} (widget {index})");
        if draw(&mut doc, font, widget_id(w, name)?, &label, &value, multiline)? {
            let warning = long(&label);
            cut.push((label, value, warning));
        }
    }
    for (i, group) in entries(map, "groups") {
        let at = format!("form/fields.json::groups/{i}");
        let fill = group.get("fill").unwrap_or(&Value::Null);
        // A track fills to its current, the row the screen shows (`<name>.current`).
        let target = match fill.pointer("/track/name").and_then(Value::as_str) {
            Some(track) => serde_json::json!({ "row": format!("{track}.current") }),
            None => fill.clone(),
        };
        let value = values(&target);
        let boxes: Vec<&Value> = group.get("boxes").and_then(Value::as_array).into_iter().flatten().collect();
        // The display rule: box i (from 1) is on when i is at most the number. A number the boxes
        // cannot show marks what it can (no box, or every box) and is never dropped silently.
        let (marked, shown) = match value.trim().parse::<i64>() {
            Ok(n) if n < 0 => (0, false),
            Ok(n) if n as u64 > boxes.len() as u64 => (boxes.len(), false),
            Ok(n) => (n as usize, true),
            Err(_) => (0, false),
        };
        for (place, b) in boxes.iter().enumerate() {
            let name = b.get("field").and_then(Value::as_str).unwrap_or_default();
            let field = fields.get(name).ok_or_else(|| format!("{at}/boxes/{place}: the sheet form has no field {name}."))?;
            if field.kind != FieldKind::CheckBox {
                return Err(format!("{at}/boxes/{place}: the form field {name} is {}; a group fills check boxes.", kind_name(field.kind)));
            }
            let one = b.get("widget").and_then(Value::as_u64);
            let picked: Vec<&FormWidget> = match one {
                Some(w) => vec![field.widgets.get(w as usize).ok_or_else(|| format!("{at}/boxes/{place}: the field {name} has no widget {w}."))?],
                None => field.widgets.iter().collect(),
            };
            let mut state = None;
            for w in picked {
                let s = if place < marked { w.on_states.first().cloned().ok_or_else(|| format!("{at}/boxes/{place}: the check box {name} has no on state."))? } else { "Off".to_owned() };
                doc.get_dictionary_mut(widget_id(w, name)?).map_err(|e| e.to_string())?.set("AS", Object::Name(s.clone().into_bytes()));
                state.get_or_insert(s);
            }
            // A whole-field ref sets the field's value too; a widget ref leaves it alone.
            if let (None, Some(s)) = (one, state) {
                doc.get_dictionary_mut(field.id).map_err(|e| e.to_string())?.set("V", Object::Name(s.into_bytes()));
            }
        }
        if !shown {
            let first = boxes.first().and_then(|b| b.get("field")).and_then(Value::as_str).unwrap_or_default().to_owned();
            let which = if marked == 0 { "no box is marked" } else { "every box is marked" };
            let warning = format!("{at} ({first}): the number {value} is not one its {} boxes can show; {which} and the whole value prints on page", boxes.len());
            cut.push((first, value, warning));
        }
    }
    let pages: Vec<ObjectId> = doc.get_pages().into_values().collect();
    for (i, entry) in entries(map, "marks") {
        let at = format!("marks/{i}");
        let spots = codex_pack::mark_spots(entry).ok_or_else(|| format!("form/fields.json::{at}: the entry has no page, place or max."))?;
        let page = *usize::try_from(spots.page).ok().and_then(|p| pages.get(p.checked_sub(1)?)).ok_or_else(|| format!("form/fields.json::{at}: the sheet form has no page {}.", spots.page))?;
        let fill = entry.get("fill").unwrap_or(&Value::Null);
        // A track fills to its current, as a group does.
        let target = match fill.pointer("/track/name").and_then(Value::as_str) {
            Some(track) => serde_json::json!({ "row": format!("{track}.current") }),
            None => fill.clone(),
        };
        let value = values(&target);
        let most = spots.centres.len();
        // The rule of a group: a number the spot cannot show draws what it can and is never dropped.
        let (count, shown) = match value.trim().parse::<i64>() {
            Ok(n) if n < 0 => (0, false),
            Ok(n) if n as u64 > most as u64 => (most, false),
            Ok(n) => (n as usize, true),
            Err(_) => (0, false),
        };
        if count > 0 {
            draw_marks(&mut doc, page, &at, &spots, entry.get("shape").and_then(Value::as_str).unwrap_or("dot"), count)?;
        }
        if !shown {
            let label = format!("{at} (page {})", spots.page);
            let which = if count == 0 { "no mark is drawn" } else { "every mark is drawn" };
            let warning = format!("form/fields.json::{label}: the number {value} is not one its {most} marks can show; {which} and the whole value prints on page");
            cut.push((label, value, warning));
        }
    }
    let root = doc.trailer.get(b"Root").and_then(Object::as_reference).map_err(|e| e.to_string())?;
    match doc.get_dictionary(root).map_err(|e| e.to_string())?.get(b"AcroForm").ok().cloned() {
        Some(Object::Reference(acro)) => doc.get_dictionary_mut(acro).map_err(|e| e.to_string())?.set("NeedAppearances", false),
        Some(Object::Dictionary(_)) => doc.get_dictionary_mut(root).and_then(|c| c.get_mut(b"AcroForm")).and_then(Object::as_dict_mut).map_err(|e| e.to_string())?.set("NeedAppearances", false),
        _ => {}
    }
    for page in pages {
        foot(&mut doc, font, page, foot_line)?;
    }
    let mut warnings = vec![];
    if !cut.is_empty() {
        let whole: Vec<(String, String)> = cut.iter().map(|(name, value, _)| (name.clone(), value.clone())).collect();
        let first = added_pages(&mut doc, font, &whole, foot_line)?;
        warnings = cut.iter().map(|(_, _, warning)| format!("{warning} {first}.")).collect();
    }
    let mut pdf = vec![];
    doc.save_to(&mut pdf).map_err(|e| e.to_string())?;
    Ok(FilledForm { pdf, warnings })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A small form the test builds: two pages, the fields on the first, each `(name, rect, Ff)`;
    /// a name `a.b` is field `b` under the parent `a`. Invented names; no file of any publisher.
    pub(crate) fn test_form(fields: &[(&str, [i64; 4], i64)]) -> Vec<u8> {
        let mut doc = Document::with_version("1.7");
        let pages = doc.new_object_id();
        let page = |doc: &mut Document| {
            let contents = doc.add_object(Stream::new(dictionary! {}, b"0 0 m 10 10 l S".to_vec()));
            doc.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "Contents" => contents })
        };
        let (first, second) = (page(&mut doc), page(&mut doc));
        doc.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => vec![first.into(), second.into()], "Count" => 2, "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()] }));
        let (mut top, mut widgets) = (vec![], vec![]);
        for (name, r, ff) in fields {
            let widget = |t: &str| dictionary! { "Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx", "Ff" => *ff, "T" => Object::string_literal(t), "Rect" => r.iter().map(|n| Object::from(*n)).collect::<Vec<_>>(), "P" => first, "DA" => "/Helv 0 Tf 0 g" };
            match name.split_once('.') {
                None => {
                    let id = doc.add_object(widget(name));
                    top.push(Object::from(id));
                    widgets.push(Object::from(id));
                }
                Some((parent, child)) => {
                    let parent_id = doc.new_object_id();
                    let mut kid = widget(child);
                    kid.set("Parent", parent_id);
                    let kid_id = doc.add_object(kid);
                    doc.objects.insert(parent_id, Object::Dictionary(dictionary! { "T" => Object::string_literal(parent), "Kids" => vec![kid_id.into()] }));
                    top.push(parent_id.into());
                    widgets.push(kid_id.into());
                }
            }
        }
        doc.get_dictionary_mut(first).unwrap().set("Annots", widgets);
        let acro = doc.add_object(dictionary! { "Fields" => top });
        let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages, "AcroForm" => acro });
        doc.trailer.set("Root", catalog);
        let mut out = vec![];
        doc.save_to(&mut out).unwrap();
        out
    }

    /// Each field of a saved form by full name: its value, and the text its appearance draws.
    pub(crate) fn read_back(pdf: &[u8]) -> BTreeMap<String, (String, String)> {
        let doc = Document::load_mem(pdf).expect("the filled form parses");
        fields(&doc)
            .into_iter()
            .map(|(name, f)| {
                let value = doc.get_dictionary(f.id).ok().and_then(|d| d.get(b"V").ok()).and_then(|v| lopdf::decode_text_string(v).ok()).unwrap_or_default();
                let drawn = f.widgets.first().and_then(|w| w.id).and_then(|w| drawn_text(&doc, w)).unwrap_or_default();
                (name, (value, drawn))
            })
            .collect()
    }

    /// The text an annotation's normal appearance draws, its lines joined by `\n`.
    pub(crate) fn drawn_text(doc: &Document, annotation: ObjectId) -> Option<String> {
        let ap = doc.get_dictionary(annotation).ok()?.get(b"AP").ok()?.as_dict().ok()?.get(b"N").ok()?.as_reference().ok()?;
        let stream = doc.get_object(ap).ok()?.as_stream().ok()?;
        Some(stream_text(&stream.content))
    }

    /// The `Tj` strings of a content stream, a line each (WinAnsi `…` read back as `…`).
    pub(crate) fn stream_text(content: &[u8]) -> String {
        let content = Content::decode(content).unwrap();
        content
            .operations
            .iter()
            .filter(|o| o.operator == "Tj")
            .filter_map(|o| o.operands.first()?.as_str().ok())
            .map(|b| b.iter().map(|&c| if c == 0x85 { '…' } else { c as char }).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The foot lines a saved sheet draws, one per page that carries one.
    pub(crate) fn foot_lines(pdf: &[u8]) -> Vec<String> {
        let doc = Document::load_mem(pdf).unwrap();
        doc.get_pages()
            .values()
            .flat_map(|p| doc.get_page_annotations(*p).unwrap_or_default().into_iter().filter(|a| a.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Stamp")).filter_map(|a| a.get(b"Contents").ok().and_then(|c| lopdf::decode_text_string(c).ok())).collect::<Vec<_>>())
            .collect()
    }

    fn row(id: &str, value: &str) -> Row {
        Row { id: id.into(), label: id.into(), value: value.into(), parts: vec![] }
    }

    #[test]
    fn a_form_is_filled_from_engine_rows_and_reads_back_field_by_field() {
        let form = test_form(&[("Box 1", [10, 700, 100, 720], 0), ("Box 2", [10, 670, 100, 690], 0), ("Sheet.Gear", [10, 560, 200, 660], MULTILINE), ("Free", [10, 530, 100, 550], 0)]);
        let rows = [row("Grit", "4"), row("Oil.current", "6"), row("Oil.max", "7")];
        let records = vec![serde_json::json!({"kind": "item", "name": "Tin Lantern"}), serde_json::json!({"kind": "item", "name": "Coil of Rope"}), serde_json::json!({"kind": "item", "name": "Bridge Token"})];
        let picks = BTreeMap::from([("Gear".to_owned(), vec!["Tin Lantern".to_owned(), "Coil of Rope".to_owned()])]);
        let map = serde_json::json!({"fields": {"Box 1": {"row": "Grit"}, "Box 2": {"track": {"kind": "track", "name": "Oil"}}, "Sheet.Gear": {"kinds": ["item"]}}});
        let filled = fill(&form, Some(&map), |t| field_text(t, &rows, &records, &picks), "Pack A 1.0.0 · Maker · CC0-1.0: free").unwrap();
        assert!(filled.warnings.is_empty(), "every value fits: {:?}", filled.warnings);
        let got = read_back(&filled.pdf);
        assert_eq!(got["Box 1"], ("4".to_owned(), "4".to_owned()), "a row: value and appearance are the engine row");
        assert_eq!(got["Box 2"], ("6 / 7".to_owned(), "6 / 7".to_owned()), "a track: current / max");
        assert_eq!(got["Sheet.Gear"], ("Tin Lantern\nCoil of Rope".to_owned(), "Tin Lantern\nCoil of Rope".to_owned()), "a list: the picked records of the kind, a line each");
        assert_eq!(got["Free"], (String::new(), String::new()), "a field the map does not name stays empty");
        assert_eq!(foot_lines(&filled.pdf), vec!["Pack A 1.0.0 · Maker · CC0-1.0: free"; 2], "the foot line is on every page");
        assert_eq!(Document::load_mem(&filled.pdf).unwrap().get_pages().len(), 2, "no page added when every value fits");

        // A row the engine did not give fills `not computed`, as the printed sheet says.
        let none = fill(&form, Some(&map), |t| field_text(t, &[], &records, &picks), "f").unwrap();
        assert_eq!(read_back(&none.pdf)["Box 1"].0, "not computed");
        // No map: every field stays empty, the foot line still prints.
        let bare = fill(&form, None, |_| unreachable!("no field is filled"), "f").unwrap();
        assert!(read_back(&bare.pdf).values().all(|(v, d)| v.is_empty() && d.is_empty()));
    }

    #[test]
    fn a_value_longer_than_its_field_ends_in_an_ellipsis_and_prints_whole_on_an_added_page() {
        let form = test_form(&[("Short", [10, 700, 40, 716], 0), ("List", [10, 600, 120, 625], MULTILINE)]);
        let long = "Lamplighter of the Long Night Road";
        let lines = "Tin Lantern\nCoil of Rope\nBridge Token\nSpare Wick";
        let map = serde_json::json!({"fields": {"Short": {"row": "Calling"}, "List": {"row": "Gear"}}});
        let rows = [row("Calling", long), row("Gear", lines)];
        let filled = fill(&form, Some(&map), |t| field_text(t, &rows, &[], &BTreeMap::new()), "Pack A foot").unwrap();
        let got = read_back(&filled.pdf);
        assert_eq!(got["Short"].0, long, "the field's value is the whole engine row");
        let shown = &got["Short"].1;
        assert!(shown.ends_with('…') && long.starts_with(shown.trim_end_matches('…')) && shown.len() < long.len(), "the field shows the start that fits, then …: {shown}");
        assert!(width(shown, (16.0 - 2.0 * PAD) / 1.15) <= 30.0 - 2.0 * PAD, "what the field shows fits its width at the field's size");
        let list = &got["List"].1;
        assert!(list.ends_with('…') && list.lines().count() < 4, "the list shows the lines that fit, the last ending in …: {list}");

        let doc = Document::load_mem(&filled.pdf).unwrap();
        let pages = doc.get_pages();
        assert_eq!(pages.len(), 3, "one page is added after the form's two");
        let added = stream_text(&doc.get_page_content(pages[&3]).unwrap());
        assert!(added.contains(&format!("Short:\n{long}")), "the added page holds the whole value: {added}");
        for line in lines.lines() {
            assert!(added.contains(line), "the added page holds every line of the list: {line}");
        }
        assert_eq!(foot_lines(&filled.pdf).len(), 3, "the added page carries the foot line too");
        assert_eq!(filled.warnings.len(), 2, "one warning per cut field: {:?}", filled.warnings);
        assert!(filled.warnings[0].contains("page 3"), "the warning names the page: {}", filled.warnings[0]);
    }

    #[test]
    fn a_map_naming_a_field_that_is_not_text_is_refused_by_name() {
        let mut doc = Document::load_mem(&test_form(&[("Tick", [10, 10, 20, 20], 0)])).unwrap();
        let id = fields(&doc)["Tick"].id;
        doc.get_dictionary_mut(id).unwrap().set("FT", "Btn");
        let mut form = vec![];
        doc.save_to(&mut form).unwrap();
        let map = serde_json::json!({"fields": {"Tick": {"row": "Grit"}}});
        let err = fill(&form, Some(&map), |_| "4".into(), "f").err().expect("refused");
        assert!(err.contains("fields/Tick") && err.contains("text fields only"), "{err}");
    }

    /// `form` with more fields on its first page, each `(name, check box?, widgets)`: one widget
    /// is the field itself; more are its `/Kids`. A check box's widgets draw `Yes` and `Off` and
    /// start off. Invented names; no file of any publisher.
    pub(crate) fn with_fields(form: &[u8], extra: &[(&str, bool, usize)]) -> Vec<u8> {
        let mut doc = Document::load_mem(form).unwrap();
        let first = doc.get_pages()[&1];
        let acro = doc.catalog().unwrap().get(b"AcroForm").unwrap().as_reference().unwrap();
        let mut y = 400;
        for (name, check, count) in extra {
            let mut widget = |doc: &mut Document| {
                y -= 14;
                let mut d = dictionary! { "Type" => "Annot", "Subtype" => "Widget", "Rect" => vec![300.into(), y.into(), 380.into(), (y + 12).into()], "P" => first };
                if *check {
                    let on = doc.add_object(Stream::new(dictionary! { "Subtype" => "Form", "BBox" => vec![0.into(), 0.into(), 80.into(), 12.into()] }, b"0 0 m 8 8 l S".to_vec()));
                    let off = doc.add_object(Stream::new(dictionary! { "Subtype" => "Form", "BBox" => vec![0.into(), 0.into(), 80.into(), 12.into()] }, vec![]));
                    d.set("AP", dictionary! { "N" => dictionary! { "Yes" => on, "Off" => off } });
                    d.set("AS", "Off");
                }
                d
            };
            let mut field = dictionary! { "T" => Object::string_literal(*name), "FT" => if *check { "Btn" } else { "Tx" }, "DA" => "/Helv 0 Tf 0 g" };
            let mut annots = vec![];
            let id = if *count == 1 {
                let w = widget(&mut doc);
                field.extend(&w);
                let id = doc.add_object(field);
                annots.push(id);
                id
            } else {
                let id = doc.new_object_id();
                let kids: Vec<ObjectId> = (0..*count)
                    .map(|_| {
                        let mut w = widget(&mut doc);
                        w.set("Parent", id);
                        doc.add_object(w)
                    })
                    .collect();
                field.set("Kids", kids.iter().map(|k| Object::from(*k)).collect::<Vec<_>>());
                doc.objects.insert(id, Object::Dictionary(field));
                annots.extend(kids);
                id
            };
            if *check {
                doc.get_dictionary_mut(id).unwrap().set("V", "Off");
            }
            for a in annots {
                doc.get_dictionary_mut(first).unwrap().get_mut(b"Annots").unwrap().as_array_mut().unwrap().push(a.into());
            }
            doc.get_dictionary_mut(acro).unwrap().get_mut(b"Fields").unwrap().as_array_mut().unwrap().push(id.into());
        }
        let mut out = vec![];
        doc.save_to(&mut out).unwrap();
        out
    }

    /// A field of a saved form by full name: its `V` as text or name (empty when none), and each
    /// widget's `/AS` (empty when none) and drawn text, in `codex_pack::form_fields` order.
    pub(crate) fn widgets_of(pdf: &[u8], name: &str) -> (String, Vec<(String, String)>) {
        let doc = Document::load_mem(pdf).unwrap();
        let field = &codex_pack::form_fields(pdf)[name];
        let id = |w: &codex_pack::FormWidget| w.id.unwrap();
        let text = |o: &Object| lopdf::decode_text_string(o).ok().or_else(|| o.as_name().ok().map(|n| String::from_utf8_lossy(n).into_owned())).unwrap_or_default();
        let v = doc.get_dictionary(field_of(&doc, id(&field.widgets[0]))).unwrap().get(b"V").map(text).unwrap_or_default();
        let ws = field.widgets.iter().map(|w| (doc.get_dictionary(id(w)).unwrap().get(b"AS").map(text).unwrap_or_default(), drawn_text(&doc, id(w)).unwrap_or_default())).collect();
        (v, ws)
    }

    /// The marked widgets of the named boxes, in order: `true` where `/AS` is the on state.
    pub(crate) fn marks(pdf: &[u8], names: &[&str]) -> Vec<bool> {
        names.iter().flat_map(|n| widgets_of(pdf, n).1.into_iter().map(|(state, _)| state == "Yes")).collect()
    }

    fn need_appearances(pdf: &[u8]) -> Option<bool> {
        let doc = Document::load_mem(pdf).unwrap();
        let acro = doc.catalog().unwrap().get(b"AcroForm").unwrap();
        let acro = doc.dereference(acro).unwrap().1.as_dict().unwrap();
        acro.get(b"NeedAppearances").and_then(Object::as_bool).ok()
    }

    #[test]
    fn a_widget_entry_fills_that_widget_only_and_leaves_the_field_value_alone() {
        let form = with_fields(&test_form(&[("Box 1", [10, 700, 100, 720], 0)]), &[("Box 4", false, 3)]);
        let map = serde_json::json!({"widgets": [{"field": "Box 4", "widget": 2, "fill": {"row": "Wits"}}]});
        let filled = fill(&form, Some(&map), |t| field_text(t, &[row("Wits", "3")], &[], &BTreeMap::new()), "f").unwrap();
        assert!(filled.warnings.is_empty(), "{:?}", filled.warnings);
        let (value, widgets) = widgets_of(&filled.pdf, "Box 4");
        assert_eq!(value, "", "the field's value is not written");
        let drawn: Vec<&str> = widgets.iter().map(|(_, d)| d.as_str()).collect();
        assert_eq!(drawn, ["", "", "3"], "widget 2 shows the value; widgets 0 and 1 do not");
        assert_eq!(read_back(&filled.pdf)["Box 1"], (String::new(), String::new()), "a field the map does not name stays empty");

        // A value too wide for the one widget follows the rule of a field: `…`, the added page, a warning.
        let long = "Lamplighter of the Long Night Road and the Bridge Beyond";
        let cut = fill(&form, Some(&map), |_| long.into(), "f").unwrap();
        assert!(widgets_of(&cut.pdf, "Box 4").1[2].1.ends_with('…'));
        let doc = Document::load_mem(&cut.pdf).unwrap();
        let added = stream_text(&doc.get_page_content(doc.get_pages()[&3]).unwrap());
        assert!(added.contains(&format!("Box 4 (widget 2):\n{long}")), "{added}");
        assert_eq!(cut.warnings.len(), 1);
        assert!(cut.warnings[0].contains("Box 4 (widget 2)") && cut.warnings[0].contains("page 3"), "{}", cut.warnings[0]);
    }

    /// Ticks 1-3 and a printed box of two widgets (`Pair`); the group sets `Pair`'s widget 0 only.
    fn group_form() -> Vec<u8> {
        with_fields(&test_form(&[("Box 1", [10, 700, 100, 720], 0)]), &[("Tick 1", true, 1), ("Tick 2", true, 1), ("Pair", true, 2), ("Tick 3", true, 1), ("Single", true, 1)])
    }

    fn group_map() -> Value {
        serde_json::json!({"groups": [
            {"boxes": [{"field": "Tick 1"}, {"field": "Tick 2"}, {"field": "Pair", "widget": 0}, {"field": "Tick 3"}], "fill": {"track": {"kind": "track", "name": "Oil"}}},
            {"boxes": [{"field": "Single"}], "fill": {"row": "Grit"}}
        ]})
    }

    fn fill_group(current: &str) -> FilledForm {
        let rows = [row("Oil.current", current), row("Oil.max", "4"), row("Grit", "1")];
        fill(&group_form(), Some(&group_map()), |t| field_text(t, &rows, &[], &BTreeMap::new()), "f").unwrap()
    }

    #[test]
    fn a_group_marks_each_box_up_to_its_number_and_a_single_box_is_a_group_of_one() {
        let filled = fill_group("3");
        assert!(filled.warnings.is_empty(), "{:?}", filled.warnings);
        assert_eq!(widgets_of(&filled.pdf, "Tick 1"), ("Yes".into(), vec![("Yes".into(), String::new())]), "box 1 of 3: on, its value too");
        assert_eq!(widgets_of(&filled.pdf, "Tick 2").1[0].0, "Yes");
        assert_eq!(widgets_of(&filled.pdf, "Pair"), ("Off".into(), vec![("Yes".into(), String::new()), ("Off".into(), String::new())]), "a widget ref: that widget only, the field's value and other widget stay");
        assert_eq!(widgets_of(&filled.pdf, "Tick 3"), ("Off".into(), vec![("Off".into(), String::new())]), "box 4 > 3: off");
        assert_eq!(widgets_of(&filled.pdf, "Single").1[0].0, "Yes", "a group of one is on at 1 or more");
        assert_eq!(Document::load_mem(&filled.pdf).unwrap().get_pages().len(), 2, "no page added");
        assert_eq!(marks(&fill_group("1").pdf, &["Tick 1", "Tick 2", "Tick 3"]), [true, false, false], "the track's current moves the marks");
        assert_eq!(marks(&fill_group("0").pdf, &["Tick 1", "Tick 2", "Tick 3"]), [false, false, false]);
    }

    /// The group's number on the added page, under its first field's name, and the warning.
    fn assert_cannot_show(filled: &FilledForm, value: &str, marked: bool) {
        assert_eq!(marks(&filled.pdf, &["Tick 1", "Tick 2", "Pair", "Tick 3"]), [marked, marked, marked, false, marked], "Pair's widget 1 is not in the group");
        let doc = Document::load_mem(&filled.pdf).unwrap();
        let pages = doc.get_pages();
        assert_eq!(pages.len(), 3, "one page added");
        let added = stream_text(&doc.get_page_content(pages[&3]).unwrap());
        assert!(added.contains(&format!("Tick 1:\n{value}")), "{added}");
        assert_eq!(filled.warnings.len(), 1, "{:?}", filled.warnings);
        assert!(filled.warnings[0].contains("groups/0") && filled.warnings[0].contains("Tick 1") && filled.warnings[0].contains("page 3"), "{}", filled.warnings[0]);
    }

    #[test]
    fn a_group_number_that_is_not_whole_marks_no_box_and_prints_on_an_added_page() {
        assert_cannot_show(&fill_group("not computed"), "not computed", false);
        assert_cannot_show(&fill_group("2.5"), "2.5", false);
    }

    #[test]
    fn a_group_number_below_zero_marks_no_box_and_prints_on_an_added_page() {
        assert_cannot_show(&fill_group("-1"), "-1", false);
    }

    #[test]
    fn a_group_number_past_its_boxes_marks_every_box_and_prints_on_an_added_page() {
        assert_cannot_show(&fill_group("5"), "5", true);
    }

    /// The drawing operations of each mark annotation (`/NM` `marks/<i>`) on page `page`, by entry.
    fn mark_ops(pdf: &[u8], page: u32) -> BTreeMap<String, Vec<Operation>> {
        let doc = Document::load_mem(pdf).unwrap();
        let id = doc.get_pages()[&page];
        doc.get_page_annotations(id)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|a| {
                let name = lopdf::decode_text_string(a.get(b"NM").ok()?).ok()?;
                let ap = a.get(b"AP").ok()?.as_dict().ok()?.get(b"N").ok()?.as_reference().ok()?;
                let ops = Content::decode(&doc.get_object(ap).ok()?.as_stream().ok()?.content).ok()?.operations;
                Some((name, ops))
            })
            .collect()
    }

    fn paints(ops: &[Operation]) -> usize {
        ops.iter().filter(|o| o.operator == "f" || o.operator == "S").count()
    }

    #[test]
    fn fill_with_a_marks_entry_draws_that_many_marks_at_its_position_and_changes_no_field() {
        let form = test_form(&[("Box 1", [10, 700, 100, 720], 0)]);
        let map = |shape: &str, fill: Value| serde_json::json!({"fields": {"Box 1": {"row": "Grit"}}, "marks": [{"page": 2, "x": 100, "y": 200, "shape": shape, "size": 10, "max": 6, "fill": fill}]});
        let rows = [row("Grit", "4"), row("Wounds", "4"), row("Oil.current", "2"), row("Oil.max", "5")];
        let values = |t: &Value| field_text(t, &rows, &[], &BTreeMap::new());
        let filled = fill(&form, Some(&map("box", serde_json::json!({"row": "Wounds"}))), values, "f").unwrap();
        assert!(filled.warnings.is_empty(), "{:?}", filled.warnings);
        // The printed sheet for a reader to look at: MARKS_SHEET_PDF=<path> writes it.
        if let Ok(path) = std::env::var("MARKS_SHEET_PDF") {
            std::fs::write(path, &filled.pdf).unwrap();
        }
        let ops = mark_ops(&filled.pdf, 2);
        let boxes: Vec<Vec<f32>> = ops["marks/0"].iter().filter(|o| o.operator == "re").map(|o| o.operands.iter().map(|n| n.as_float().unwrap()).collect()).collect();
        let want: Vec<Vec<f32>> = (0..4).map(|i| vec![95.0 + 15.0 * i as f32, 195.0, 10.0, 10.0]).collect();
        assert_eq!(boxes, want, "4 marks for the row's 4: the first centred at 100, 200, each next 1.5 sizes to the right");
        assert_eq!(paints(&ops["marks/0"]), 4);
        assert!(mark_ops(&filled.pdf, 1).is_empty(), "no mark on page 1");
        let bare = fill(&form, Some(&serde_json::json!({"fields": {"Box 1": {"row": "Grit"}}})), values, "f").unwrap();
        assert_eq!(read_back(&filled.pdf), read_back(&bare.pdf), "the marks change no field");
        assert_eq!(Document::load_mem(&filled.pdf).unwrap().get_pages().len(), 2, "no page added");

        // Every shape draws one mark per point; a track fills to its current.
        for shape in ["dot", "box", "cross"] {
            let got = fill(&form, Some(&map(shape, serde_json::json!({"track": {"kind": "track", "name": "Oil"}}))), values, "f").unwrap();
            assert_eq!(paints(&mark_ops(&got.pdf, 2)["marks/0"]), 2, "{shape}: Oil's current, 2");
        }
        // A row of 0 draws none.
        let none = fill(&form, Some(&map("box", serde_json::json!({"row": "Grit"}))), |_| "0".into(), "f").unwrap();
        assert!(mark_ops(&none.pdf, 2).values().all(|o| paints(o) == 0) && none.warnings.is_empty());
        // A number the spot cannot show draws what it can and prints whole on an added page.
        for (value, drawn) in [("9", 6), ("-1", 0), ("not computed", 0)] {
            let over = fill(&form, Some(&map("box", serde_json::json!({"row": "Wounds"}))), |_| value.into(), "f").unwrap();
            assert_eq!(mark_ops(&over.pdf, 2).values().map(|o| paints(o)).sum::<usize>(), drawn, "{value}");
            assert_eq!(over.warnings.len(), 1, "{value}: {:?}", over.warnings);
            assert!(over.warnings[0].contains("marks/0") && over.warnings[0].contains("page 3"), "{}", over.warnings[0]);
            let doc = Document::load_mem(&over.pdf).unwrap();
            assert!(stream_text(&doc.get_page_content(doc.get_pages()[&3]).unwrap()).contains(value), "{value}");
        }
        // A page the form does not have stops the print, named.
        let mut off = map("box", serde_json::json!({"row": "Wounds"}));
        off["marks"][0]["page"] = 3.into();
        let err = fill(&form, Some(&off), values, "f").err().expect("refused");
        assert!(err.contains("marks/0") && err.contains("page 3"), "{err}");
    }

    #[test]
    fn the_filled_form_sets_need_appearances_false() {
        let mut doc = Document::load_mem(&group_form()).unwrap();
        let acro = doc.catalog().unwrap().get(b"AcroForm").unwrap().as_reference().unwrap();
        doc.get_dictionary_mut(acro).unwrap().set("NeedAppearances", true);
        let mut form = vec![];
        doc.save_to(&mut form).unwrap();
        assert_eq!(need_appearances(&fill(&form, Some(&group_map()), |_| "1".into(), "f").unwrap().pdf), Some(false));
        assert_eq!(need_appearances(&fill(&test_form(&[("A", [10, 10, 50, 30], 0)]), None, |_| unreachable!(), "f").unwrap().pdf), Some(false));
    }
}
