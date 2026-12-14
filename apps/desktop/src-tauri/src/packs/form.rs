//! A pack's sheet form, filled for one character (docs/packs/sheet-layout.md, "The sheet form"):
//! each field the pack's field map names gets its engine value as the field's value and as the
//! appearance a viewer and a printer draw; every page gets the pack's foot line. The fill computes
//! nothing: a `row` is the engine row's value, a `track` its `.current` and `.max` rows, a `kinds`
//! entry the names of the records of those kinds the character picked, as the sheet's pieces print
//! them. A value longer than its field is never cut silently: the field shows the part that fits,
//! ending in `…`, and the whole value prints on a page added after the form's own pages, which a
//! warning names.

use std::collections::{BTreeMap, BTreeSet};

use formula_sheet::Row;
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Dictionary, Document, Object, ObjectId, Stream};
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

/// One field of the form by its full name: the field's object, its widgets, and what it inherits.
struct Field {
    id: ObjectId,
    widgets: Vec<ObjectId>,
    kind: Vec<u8>,
    flags: i64,
    da: Vec<u8>,
    quadding: i64,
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

/// The form's fields that hold a value, by full name (`parent.child`), the same names the checker
/// gives a field map (`codex_pack::form_field_names`).
fn fields(doc: &Document) -> BTreeMap<String, Field> {
    let mut out = BTreeMap::new();
    let Some(acro) = doc.catalog().ok().and_then(|c| c.get(b"AcroForm").ok()).and_then(|a| deref(doc, a)).and_then(|a| a.as_dict().ok()) else {
        return out;
    };
    let bytes = |d: &Dictionary, key: &[u8]| d.get(key).ok().and_then(|o| deref(doc, o)).and_then(|o| o.as_str().or_else(|_| o.as_name()).ok()).map(<[u8]>::to_vec);
    let int = |d: &Dictionary, key: &[u8]| d.get(key).ok().and_then(|o| deref(doc, o)).and_then(|o| o.as_i64().ok());
    let roots = acro.get(b"Fields").ok().and_then(|f| deref(doc, f)).and_then(|f| f.as_array().ok()).cloned().unwrap_or_default();
    let (da, q) = (bytes(acro, b"DA").unwrap_or_default(), int(acro, b"Q").unwrap_or(0));
    // (field, its parent's full name, inherited FT, Ff, DA, Q); `seen` stops a field tree that loops.
    let mut stack: Vec<(Object, String, Vec<u8>, i64, Vec<u8>, i64)> = roots.into_iter().map(|f| (f, String::new(), vec![], 0, da.clone(), q)).collect();
    let mut seen = BTreeSet::new();
    while let Some((field, parent, kind, flags, da, q)) = stack.pop() {
        let Ok(id) = field.as_reference() else { continue };
        if !seen.insert(id) {
            continue;
        }
        let Ok(dict) = doc.get_dictionary(id) else { continue };
        let full = match (dict.get(b"T").ok().and_then(|t| lopdf::decode_text_string(t).ok()), parent.is_empty()) {
            (Some(p), true) => p,
            (Some(p), false) => format!("{parent}.{p}"),
            (None, _) => parent,
        };
        let kind = bytes(dict, b"FT").unwrap_or(kind);
        let flags = int(dict, b"Ff").unwrap_or(flags);
        let da = bytes(dict, b"DA").unwrap_or(da);
        let q = int(dict, b"Q").unwrap_or(q);
        let kids: Vec<ObjectId> = dict.get(b"Kids").ok().and_then(|k| deref(doc, k)).and_then(|k| k.as_array().ok()).into_iter().flatten().filter_map(|k| k.as_reference().ok()).collect();
        let (named, widgets): (Vec<ObjectId>, Vec<ObjectId>) = kids.into_iter().partition(|k| doc.get_dictionary(*k).is_ok_and(|d| d.has(b"T")));
        if named.is_empty() {
            let widgets = if widgets.is_empty() { vec![id] } else { widgets };
            if !full.is_empty() {
                out.insert(full, Field { id, widgets, kind, flags, da, quadding: q });
            }
        } else {
            stack.extend(named.into_iter().map(|k| (Object::Reference(k), full.clone(), kind.clone(), flags, da.clone(), q)));
        }
    }
    out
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

/// The sheet form filled from the field map (`form/fields.json`, or none) and saved: each mapped
/// field's value and appearance is its engine value; every page carries the foot line.
pub fn fill(form: &[u8], map: Option<&Value>, values: impl Fn(&Value) -> String, foot_line: &str) -> Result<FilledForm, String> {
    let mut doc = Document::load_mem(form).map_err(|e| format!("form/sheet.pdf: {e}"))?;
    let font = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" });
    let fields = fields(&doc);
    let mut cut: Vec<(String, String)> = vec![];
    let empty = serde_json::Map::new();
    for (name, target) in map.and_then(|m| m.get("fields")).and_then(Value::as_object).unwrap_or(&empty) {
        let field = fields.get(name).ok_or_else(|| format!("form/fields.json::fields/{name}: the sheet form has no field of this name."))?;
        if field.kind != b"Tx" {
            return Err(format!("form/fields.json::fields/{name}: the form field is a /{} field; the map fills text fields only.", String::from_utf8_lossy(&field.kind)));
        }
        let multiline = field.flags & MULTILINE != 0;
        let value = values(target);
        let value = if multiline { value } else { value.replace('\n', ", ") };
        // UTF-16 with its mark: some readers' PDFDocEncoding tables drop a line break.
        let mut v = vec![];
        lopdf::encode_utf16_be(&value, &mut v);
        let v = Object::String(v, lopdf::StringFormat::Hexadecimal);
        doc.get_dictionary_mut(field.id).map_err(|e| e.to_string())?.set("V", v);
        let mut was_cut = false;
        for &widget in &field.widgets {
            let dict = doc.get_dictionary(widget).map_err(|e| e.to_string())?;
            let [x0, y0, x1, y1] = rect(&doc, dict.get(b"Rect").ok()).ok_or_else(|| format!("form/sheet.pdf: field {name} has a widget with no /Rect."))?;
            let da = dict.get(b"DA").ok().and_then(|o| o.as_str().ok()).map(<[u8]>::to_vec).unwrap_or_else(|| field.da.clone());
            let q = dict.get(b"Q").ok().and_then(|o| o.as_i64().ok()).unwrap_or(field.quadding);
            let (lines, size, cut_here) = fit(&value, x1 - x0, y1 - y0, da_size(&da), multiline);
            was_cut |= cut_here;
            let ap = appearance(&mut doc, font, &lines, size, x1 - x0, y1 - y0, q, multiline)?;
            doc.get_dictionary_mut(widget).map_err(|e| e.to_string())?.set("AP", dictionary! { "N" => ap });
        }
        if was_cut {
            cut.push((name.clone(), value));
        }
    }
    let pages: Vec<ObjectId> = doc.get_pages().into_values().collect();
    for page in pages {
        foot(&mut doc, font, page, foot_line)?;
    }
    let mut warnings = vec![];
    if !cut.is_empty() {
        let first = added_pages(&mut doc, font, &cut, foot_line)?;
        warnings = cut.iter().map(|(name, _)| format!("{name}: the value is longer than its field; the field ends in … and the whole value prints on page {first}.")).collect();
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
                let drawn = f.widgets.first().and_then(|w| drawn_text(&doc, *w)).unwrap_or_default();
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
}
