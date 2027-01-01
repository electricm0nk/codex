//! The rule-pack checker. A pack is data only: `read` opens a `.codexpack`
//! (gzip tar, decisions.md D-3) and refuses any member that is not JSON, PNG,
//! JPEG, the SHA list or the one sheet form at `FORM`, any unsafe path or link,
//! and anything over the limits (technical-requirements R-1, decisions.md D-16).

use std::collections::BTreeMap;
use std::io::Read;

use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use tar::{Archive, EntryType};

/// The pack file, and also everything it unpacks to (so a small file cannot
/// inflate past the limit). 500 MB by the operator's ruling of 2026-12-14.
pub const MAX_PACK_BYTES: u64 = 500 * 1024 * 1024;
/// D-16: each image member.
pub const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;
/// The sheet form at `FORM`: its safety check loads the whole PDF, so it has a
/// limit of its own under the pack's.
pub const MAX_FORM_BYTES: u64 = 100 * 1024 * 1024;

/// The size limits `read_within` holds a pack to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub pack_bytes: u64,
    pub image_bytes: u64,
    pub form_bytes: u64,
}

/// The rules' limits, the ones `read` uses (`x-limits` in the manifest schema).
pub const LIMITS: Limits = Limits {
    pack_bytes: MAX_PACK_BYTES,
    image_bytes: MAX_IMAGE_BYTES,
    form_bytes: MAX_FORM_BYTES,
};
/// The member holding `<sha256 hex>  <member>` per line, as `sha256sum` writes it.
pub const SHA_LIST: &str = "SHA256SUMS";

/// The pack's one sheet form, a PDF (rules 1.1, docs/packs/sheet-layout.md). A PDF at any
/// other path is `ReadError::NotData`, so a pack holds at most one.
pub const FORM: &str = "form/sheet.pdf";
/// The form's field map: each form field name to one engine row, track or list of kinds.
pub const FORM_MAP: &str = "form/fields.json";
const FORM_SCHEMA: &str = "form.schema.json";

const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG_MAGIC: &[u8] = b"\xff\xd8\xff";

/// A pack that passed `read`: every member by its path, the SHA list excluded.
#[derive(Debug)]
pub struct Pack {
    pub members: BTreeMap<String, Vec<u8>>,
}

/// Why `read` refused a pack. Every error found is reported, not only the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    PackTooLarge {
        bytes: u64,
    },
    UnpackedTooLarge,
    NotGzipTar(String),
    UnsafePath {
        member: String,
    },
    Link {
        member: String,
    },
    NotData {
        member: String,
    },
    DuplicateMember {
        member: String,
    },
    ImageTooLarge {
        member: String,
        bytes: u64,
    },
    ImageBytesNotItsType {
        member: String,
    },
    ShaListMissing,
    ShaListMalformed {
        line: usize,
    },
    ShaNotListed {
        member: String,
    },
    ShaListedButAbsent {
        member: String,
    },
    ShaMismatch {
        member: String,
    },
    /// The sheet form holds a script (JavaScript, an XFA form, a PostScript object); `found` is the first place.
    FormScript {
        found: String,
    },
    /// The sheet form holds a link or another action that leaves the file or plays media.
    FormLink {
        found: String,
    },
    /// The sheet form holds an embedded file (or embedded media, 3D or rich media).
    FormEmbeddedFile {
        found: String,
    },
    /// The sheet form holds a launch action or an action it runs by itself (on open, on a page, on a field).
    FormLaunch {
        found: String,
    },
    /// The sheet form is not a PDF by its bytes, or a PDF reader cannot open it (it is encrypted, among others).
    FormNotPdf {
        reason: String,
    },
    /// The sheet form is over `MAX_FORM_BYTES`.
    FormTooLarge {
        bytes: u64,
    },
    /// A PDF member that is not the one sheet form at `FORM`.
    ExtraForm {
        member: String,
    },
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mb = MAX_PACK_BYTES / (1024 * 1024);
        let image_mb = MAX_IMAGE_BYTES / (1024 * 1024);
        let form_mb = MAX_FORM_BYTES / (1024 * 1024);
        match self {
            Self::PackTooLarge { bytes } => write!(
                f,
                "::: the pack file is {bytes} bytes, over the limit of {mb} MB. Fix: split it into smaller packs."
            ),
            Self::UnpackedTooLarge => write!(
                f,
                "::: the pack unpacks to over {mb} MB. Fix: split it into smaller packs."
            ),
            Self::NotGzipTar(e) => write!(
                f,
                "::: it is not a gzip tar ({e}). Fix: build the pack with the pack tool, or as tar -czf."
            ),
            Self::UnsafePath { member } => write!(
                f,
                "{member}::: the path climbs out of the pack or starts at /. Fix: name members by paths inside the pack."
            ),
            Self::Link { member } => write!(
                f,
                "{member}::: it is a link. Fix: put the file itself in the pack."
            ),
            Self::NotData { member } => write!(
                f,
                "{member}::: it is not JSON, PNG, JPEG or the sheet form {FORM}. Fix: a pack is data only; remove it."
            ),
            Self::DuplicateMember { member } => write!(
                f,
                "{member}::: the pack holds this member twice. Fix: keep one."
            ),
            Self::ImageTooLarge { member, bytes } => write!(
                f,
                "{member}::: the image is {bytes} bytes, over the limit of {image_mb} MB. Fix: make it smaller."
            ),
            Self::ImageBytesNotItsType { member } => write!(
                f,
                "{member}::: its bytes are not the image type its name says. Fix: save it as that type or rename it."
            ),
            Self::ShaListMissing => write!(
                f,
                "{SHA_LIST}::: the pack has no SHA list. Fix: add {SHA_LIST} as sha256sum writes it."
            ),
            Self::ShaListMalformed { line } => write!(
                f,
                "{SHA_LIST}::line {line}: the line is not <sha256 hex>  <member>. Fix: write it as sha256sum does."
            ),
            Self::ShaNotListed { member } => write!(
                f,
                "{member}::: the SHA list does not name it. Fix: add its line to {SHA_LIST}."
            ),
            Self::ShaListedButAbsent { member } => write!(
                f,
                "{member}::: the SHA list names it but the pack does not hold it. Fix: add it or drop its line from {SHA_LIST}."
            ),
            Self::ShaMismatch { member } => write!(
                f,
                "{member}::: its SHA does not match the list. Fix: write {SHA_LIST} again after the last change."
            ),
            Self::FormScript { found } => write!(
                f,
                "{FORM}::: the sheet form holds a script ({found}). Fix: save the form with no script and no XFA; a pack is data only."
            ),
            Self::FormLink { found } => write!(
                f,
                "{FORM}::: the sheet form holds a link or an action that leaves the file ({found}). Fix: remove it; the app follows no link."
            ),
            Self::FormEmbeddedFile { found } => write!(
                f,
                "{FORM}::: the sheet form holds an embedded file or media ({found}). Fix: remove it; a pack is data only."
            ),
            Self::FormLaunch { found } => write!(
                f,
                "{FORM}::: the sheet form holds a launch action or an action it runs by itself ({found}). Fix: remove the action."
            ),
            Self::FormNotPdf { reason } => write!(
                f,
                "{FORM}::: the sheet form cannot be read as a PDF ({reason}). Fix: save it again as a plain, unencrypted PDF form."
            ),
            Self::FormTooLarge { bytes } => write!(
                f,
                "{FORM}::: the sheet form is {bytes} bytes, over the limit of {form_mb} MB. Fix: save it smaller."
            ),
            Self::ExtraForm { member } => write!(
                f,
                "{member}::: a pack holds one sheet form, at {FORM}. Fix: keep one form, at {FORM}; remove this one."
            ),
        }
    }
}

/// Reads a `.codexpack` and runs the safety checks; the whole pack is refused on any error.
pub fn read(bytes: &[u8]) -> Result<Pack, Vec<ReadError>> {
    read_within(bytes, &LIMITS)
}

/// `read` held to `limits` instead of the rules' own, so a test can try a limit's edge
/// without a file of its size. An error's text still names the rules' limit.
pub fn read_within(bytes: &[u8], limits: &Limits) -> Result<Pack, Vec<ReadError>> {
    if bytes.len() as u64 > limits.pack_bytes {
        return Err(vec![ReadError::PackTooLarge {
            bytes: bytes.len() as u64,
        }]);
    }
    // One byte past the limit is enough to know it is over.
    let mut stream = GzDecoder::new(bytes).take(limits.pack_bytes + 1);
    let mut tarball = Vec::new();
    if let Err(e) = stream.read_to_end(&mut tarball) {
        return Err(vec![ReadError::NotGzipTar(e.to_string())]);
    }
    if tarball.len() as u64 > limits.pack_bytes {
        return Err(vec![ReadError::UnpackedTooLarge]);
    }

    let mut errors = Vec::new();
    let mut members = BTreeMap::new();
    // Members already refused above; the SHA list may still name them.
    let mut refused = Vec::new();
    let mut archive = Archive::new(tarball.as_slice());
    let entries = match archive.entries() {
        Ok(e) => e,
        Err(e) => return Err(vec![ReadError::NotGzipTar(e.to_string())]),
    };
    for entry in entries {
        let mut entry = match entry {
            Ok(e) => e,
            Err(e) => return Err(vec![ReadError::NotGzipTar(e.to_string())]),
        };
        let member = String::from_utf8_lossy(&entry.path_bytes()).into_owned();
        let kind = entry.header().entry_type();
        if kind.is_dir() {
            continue;
        }
        if kind.is_symlink() || kind.is_hard_link() {
            refused.push(member.clone());
            errors.push(ReadError::Link { member });
            continue;
        }
        if !is_safe_path(&member) {
            refused.push(member.clone());
            errors.push(ReadError::UnsafePath { member });
            continue;
        }
        if (kind.is_file() || kind == EntryType::Continuous)
            && member != FORM
            && extension(&member) == "pdf"
        {
            refused.push(member.clone());
            errors.push(ReadError::ExtraForm { member });
            continue;
        }
        if !(kind.is_file() || kind == EntryType::Continuous) || !is_data_name(&member) {
            refused.push(member.clone());
            errors.push(ReadError::NotData { member });
            continue;
        }
        let mut data = Vec::new();
        if let Err(e) = entry.read_to_end(&mut data) {
            return Err(vec![ReadError::NotGzipTar(e.to_string())]);
        }
        if members.insert(member.clone(), data).is_some() {
            errors.push(ReadError::DuplicateMember { member });
        }
    }

    for (member, data) in &members {
        let magic = match extension(member).as_str() {
            "png" => PNG_MAGIC,
            "jpg" | "jpeg" => JPEG_MAGIC,
            _ => continue,
        };
        if data.len() as u64 > limits.image_bytes {
            errors.push(ReadError::ImageTooLarge {
                member: member.clone(),
                bytes: data.len() as u64,
            });
        } else if !data.starts_with(magic) {
            errors.push(ReadError::ImageBytesNotItsType {
                member: member.clone(),
            });
        }
    }

    if let Some(form) = members.get(FORM) {
        if form.len() as u64 > limits.form_bytes {
            errors.push(ReadError::FormTooLarge {
                bytes: form.len() as u64,
            });
        } else {
            check_form(form, &mut errors);
        }
    }

    match members.remove(SHA_LIST) {
        None => errors.push(ReadError::ShaListMissing),
        Some(list) => check_sha_list(&list, &members, &refused, &mut errors),
    }

    if errors.is_empty() {
        Ok(Pack { members })
    } else {
        Err(errors)
    }
}

/// Action types (`/S`) that run a script.
const SCRIPT_ACTIONS: &[&[u8]] = &[b"JavaScript", b"RichMediaExecute"];
/// Action types that reach outside the file or play media. An action that stays in the
/// file (`GoTo`, `Named`, `Hide`, `ResetForm`, `SetOCGState`, `Trans`) passes.
const LEAVING_ACTIONS: &[&[u8]] = &[
    b"URI",
    b"GoToR",
    b"GoToE",
    b"GoToDp",
    b"SubmitForm",
    b"ImportData",
    b"Thread",
    b"Sound",
    b"Movie",
    b"Rendition",
    b"GoTo3DView",
];

/// Reads the sheet form as data and refuses it if it can do anything: rules 1 to 5 of the
/// form (docs/packs/safety.md). Every dictionary of every object is looked at, the
/// trailer and the objects packed in object streams included; a name is matched after its
/// `#xx` escapes are decoded. One error per rule, naming the first place it was found.
fn check_form(data: &[u8], errors: &mut Vec<ReadError>) {
    if !data.starts_with(b"%PDF-") {
        errors.push(ReadError::FormNotPdf {
            reason: "its bytes do not start with %PDF-".into(),
        });
        return;
    }
    let doc = match lopdf::Document::load_mem(data) {
        Ok(doc) => doc,
        Err(e) => {
            errors.push(ReadError::FormNotPdf {
                reason: format!("a PDF reader cannot open it: {e}"),
            });
            return;
        }
    };
    if doc.was_encrypted() || doc.is_encrypted() {
        errors.push(ReadError::FormNotPdf {
            reason: "it is encrypted".into(),
        });
        return;
    }

    // [script, link, embedded file, launch]: the first place each was found.
    let mut first: [Option<String>; 4] = Default::default();
    let mut note = |rule: usize, what: String, at: lopdf::ObjectId| {
        first[rule].get_or_insert_with(|| match at {
            (0, _) => format!("{what} in the trailer"),
            (n, g) => format!("{what} in object {n} {g}"),
        });
    };
    let mut stack: Vec<(lopdf::ObjectId, &lopdf::Object)> =
        doc.objects.iter().map(|(id, o)| (*id, o)).collect();
    let trailer = lopdf::Object::Dictionary(doc.trailer.clone());
    stack.push(((0, 0), &trailer));
    while let Some((at, object)) = stack.pop() {
        let dict = match object {
            lopdf::Object::Dictionary(d) => d,
            lopdf::Object::Stream(s) => &s.dict,
            lopdf::Object::Array(items) => {
                stack.extend(items.iter().map(|o| (at, o)));
                continue;
            }
            _ => continue,
        };
        let name = |key: &[u8]| dict.get(key).and_then(lopdf::Object::as_name).ok();
        for (key, value) in dict.iter() {
            let what = || format!("/{}", String::from_utf8_lossy(key));
            match key.as_slice() {
                b"JS" | b"JavaScript" | b"XFA" => note(0, what(), at),
                b"URI" => note(1, what(), at),
                b"EmbeddedFiles" | b"EF" => note(2, what(), at),
                b"OpenAction" | b"AA" => note(3, what(), at),
                _ => {}
            }
            stack.push((at, value));
        }
        if let Some(action) = name(b"S") {
            let what = format!("/S /{}", String::from_utf8_lossy(action));
            if SCRIPT_ACTIONS.contains(&action) {
                note(0, what, at);
            } else if LEAVING_ACTIONS.contains(&action) {
                note(1, what, at);
            } else if action == b"Launch" {
                note(3, what, at);
            }
        }
        match name(b"Type") {
            Some(b"EmbeddedFile") => note(2, "/Type /EmbeddedFile".into(), at),
            // A file specification with no embedded file names a file outside the form.
            Some(b"Filespec") if !dict.has(b"EF") => note(1, "/Type /Filespec".into(), at),
            _ => {}
        }
        match name(b"Subtype") {
            Some(b"PS") => note(0, "/Subtype /PS".into(), at),
            Some(
                kind @ (b"FileAttachment" | b"RichMedia" | b"3D" | b"Sound" | b"Movie" | b"Screen"),
            ) => note(
                2,
                format!("/Subtype /{}", String::from_utf8_lossy(kind)),
                at,
            ),
            _ => {}
        }
    }
    let [script, link, embedded, launch] = first;
    errors.extend(script.map(|found| ReadError::FormScript { found }));
    errors.extend(link.map(|found| ReadError::FormLink { found }));
    errors.extend(embedded.map(|found| ReadError::FormEmbeddedFile { found }));
    errors.extend(launch.map(|found| ReadError::FormLaunch { found }));
}

/// What a form field is, as a field map fills it: a text field, a check box, or another kind
/// (a push button, a radio button, a choice, a signature) the map does not fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    CheckBox,
    Other,
}

/// One widget (the annotation that shows a field on a page) of a form field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormWidget {
    /// The widget's object in the form, when it is an indirect object.
    pub id: Option<(u32, u16)>,
    /// The page it is on, from 1, or `None` when no page holds it.
    pub page: Option<u32>,
    /// The names of its normal appearance's states other than `Off`: a check box's on state.
    pub on_states: Vec<String>,
}

/// A form field that holds a value, as `form_fields` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub kind: FieldKind,
    /// Its widgets in the order of the field's `/Kids`; the index is a widget's place in it,
    /// from 0. A field that is its own widget has one widget, index 0.
    pub widgets: Vec<FormWidget>,
}

/// The sheet form's fields that hold a value, by full name (`parent.child`): each field's kind
/// and its widgets. The one definition of a widget's index, read by the checker and the print.
/// A form a PDF reader cannot open has none.
pub fn form_fields(form: &[u8]) -> std::collections::BTreeMap<String, FormField> {
    let mut out = std::collections::BTreeMap::new();
    let Ok(doc) = lopdf::Document::load_mem(form) else {
        return out;
    };
    let deref = |o: &lopdf::Object| -> Option<lopdf::Object> {
        doc.dereference(o).ok().map(|(_, o)| o.clone())
    };
    let dict_of = |o: &lopdf::Object| deref(o).and_then(|o| o.as_dict().ok().cloned());
    // Each annotation a page lists, to the page's number.
    let mut on_page = std::collections::BTreeMap::new();
    for (number, page) in doc.get_pages() {
        let annots = doc
            .get_dictionary(page)
            .ok()
            .and_then(|p| p.get(b"Annots").ok())
            .and_then(deref)
            .and_then(|a| a.as_array().ok().cloned())
            .unwrap_or_default();
        for a in annots {
            if let Ok(id) = a.as_reference() {
                on_page.entry(id).or_insert(number);
            }
        }
    }
    let pages: std::collections::BTreeMap<_, _> =
        doc.get_pages().into_iter().map(|(n, id)| (id, n)).collect();
    let fields = doc
        .catalog()
        .ok()
        .and_then(|c| c.get(b"AcroForm").ok())
        .and_then(deref)
        .and_then(|a| a.as_dict().ok()?.get(b"Fields").ok().and_then(deref))
        .and_then(|f| f.as_array().ok().cloned())
        .unwrap_or_default();
    // (field, its parent's full name, the inherited /FT and /Ff); `seen` stops a field tree that loops.
    let mut stack: Vec<(lopdf::Object, String, Option<Vec<u8>>, i64)> = fields
        .into_iter()
        .map(|f| (f, String::new(), None, 0))
        .collect();
    let mut seen = std::collections::BTreeSet::new();
    while let Some((field, parent, ft, ff)) = stack.pop() {
        if let Ok(id) = field.as_reference()
            && !seen.insert(id)
        {
            continue;
        }
        let Some(dict) = dict_of(&field) else {
            continue;
        };
        let part = dict
            .get(b"T")
            .ok()
            .and_then(|t| lopdf::decode_text_string(t).ok());
        let full = match (part, parent.is_empty()) {
            (Some(p), true) => p,
            (Some(p), false) => format!("{parent}.{p}"),
            (None, _) => parent,
        };
        let ft = dict
            .get(b"FT")
            .ok()
            .and_then(|t| t.as_name().ok())
            .map(<[u8]>::to_vec)
            .or(ft);
        let ff = dict
            .get(b"Ff")
            .ok()
            .and_then(|f| f.as_i64().ok())
            .unwrap_or(ff);
        let kids: Vec<lopdf::Object> = dict
            .get(b"Kids")
            .ok()
            .and_then(deref)
            .and_then(|k| k.as_array().ok().cloned())
            .unwrap_or_default();
        // Kids with a name of their own are fields; kids without one are its widgets.
        let named: Vec<lopdf::Object> = kids
            .iter()
            .filter(|k| dict_of(k).is_some_and(|d| d.has(b"T")))
            .cloned()
            .collect();
        if !named.is_empty() {
            stack.extend(named.into_iter().map(|k| (k, full.clone(), ft.clone(), ff)));
            continue;
        }
        if full.is_empty() {
            continue;
        }
        let widget = |w: &lopdf::Object, d: &lopdf::Dictionary| {
            let id = w.as_reference().ok();
            let page = id.and_then(|id| on_page.get(&id).copied()).or_else(|| {
                d.get(b"P")
                    .ok()
                    .and_then(|p| p.as_reference().ok())
                    .and_then(|p| pages.get(&p).copied())
            });
            let on_states = d
                .get(b"AP")
                .ok()
                .and_then(deref)
                .and_then(|ap| ap.as_dict().ok()?.get(b"N").ok().and_then(deref))
                .and_then(|n| n.as_dict().ok().cloned())
                .map(|n| {
                    n.iter()
                        .map(|(k, _)| String::from_utf8_lossy(k).into_owned())
                        .filter(|k| k != "Off")
                        .collect()
                })
                .unwrap_or_default();
            FormWidget {
                id,
                page,
                on_states,
            }
        };
        let widgets: Vec<FormWidget> = if kids.is_empty() {
            let own = dict.get(b"Subtype").ok().and_then(|s| s.as_name().ok()) == Some(b"Widget");
            own.then(|| widget(&field, &dict)).into_iter().collect()
        } else {
            kids.iter()
                .filter_map(|k| dict_of(k).map(|d| widget(k, &d)))
                .collect()
        };
        // ISO 32000 table 226: bit 16 radio, bit 17 push button.
        let kind = match ft.as_deref() {
            Some(b"Tx") => FieldKind::Text,
            Some(b"Btn") if ff & (1 << 15 | 1 << 16) == 0 => FieldKind::CheckBox,
            _ => FieldKind::Other,
        };
        out.insert(full, FormField { kind, widgets });
    }
    out
}

/// The size of a mark, in points, when a `marks` entry gives none.
pub const MARK_SIZE: f32 = 8.0;

/// Where a `marks` entry draws (docs/packs/sheet-layout.md, "marks"): its page, from 1, the size
/// of a mark, and the centre of each of its `max` marks, the first at `x`, `y` and each next one
/// 1.5 sizes to its right. The one definition, read by the checker and the print.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkSpots {
    pub page: u64,
    pub size: f32,
    pub centres: Vec<(f32, f32)>,
}

/// A `marks` entry's spots; `None` for an entry the schema refuses (no page, place or max).
pub fn mark_spots(entry: &serde_json::Value) -> Option<MarkSpots> {
    let num = |key: &str| entry.get(key).and_then(|v| v.as_f64()).map(|v| v as f32);
    let page = entry.get("page").and_then(|v| v.as_u64())?;
    let max = entry.get("max").and_then(|v| v.as_u64()).filter(|&m| (1..=1000).contains(&m))?;
    let (x, y) = (num("x")?, num("y")?);
    let size = num("size").filter(|s| *s > 0.0).unwrap_or(MARK_SIZE);
    let centres = (0..max).map(|i| (x + i as f32 * 1.5 * size, y)).collect();
    Some(MarkSpots { page, size, centres })
}

/// The sheet form's pages in order, each as its box `[x0, y0, x1, y1]` (`/MediaBox`, from the page
/// or the page tree above it; A4 when none says). A form a PDF reader cannot open has none.
pub fn form_pages(form: &[u8]) -> Vec<[f32; 4]> {
    let Ok(doc) = lopdf::Document::load_mem(form) else {
        return vec![];
    };
    let num = |o: &lopdf::Object| match doc.dereference(o).ok()?.1 {
        lopdf::Object::Integer(i) => Some(*i as f32),
        lopdf::Object::Real(r) => Some(*r),
        _ => None,
    };
    let media_box = |page: lopdf::ObjectId| {
        let mut at = Some(page);
        let mut seen = std::collections::BTreeSet::new();
        while let Some(id) = at.filter(|id| seen.insert(*id)) {
            let Ok(dict) = doc.get_dictionary(id) else { break };
            let n: Vec<f32> = dict
                .get(b"MediaBox")
                .ok()
                .and_then(|b| doc.dereference(b).ok()?.1.as_array().ok())
                .map(|a| a.iter().filter_map(num).collect())
                .unwrap_or_default();
            if n.len() == 4 {
                return [n[0].min(n[2]), n[1].min(n[3]), n[0].max(n[2]), n[1].max(n[3])];
            }
            at = dict.get(b"Parent").ok().and_then(|p| p.as_reference().ok());
        }
        [0.0, 0.0, 595.0, 842.0]
    };
    doc.get_pages().into_values().map(media_box).collect()
}

/// The full names (`parent.child`) of the sheet form's fields that hold a value: the
/// names a field map may use, the keys of `form_fields`.
pub fn form_field_names(form: &[u8]) -> std::collections::BTreeSet<String> {
    form_fields(form).into_keys().collect()
}

fn check_sha_list(
    list: &[u8],
    members: &BTreeMap<String, Vec<u8>>,
    refused: &[String],
    errors: &mut Vec<ReadError>,
) {
    let mut listed = BTreeMap::new();
    for (i, line) in String::from_utf8_lossy(list).lines().enumerate() {
        let parsed = line.split_once("  ").or_else(|| line.split_once(" *"));
        match parsed {
            Some((hex, name)) if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
                listed.insert(name.to_string(), hex.to_ascii_lowercase());
            }
            _ => errors.push(ReadError::ShaListMalformed { line: i + 1 }),
        }
    }
    for name in listed
        .keys()
        .filter(|n| !members.contains_key(*n) && !refused.contains(*n))
    {
        errors.push(ReadError::ShaListedButAbsent {
            member: name.clone(),
        });
    }
    for (member, data) in members {
        match listed.get(member) {
            None => errors.push(ReadError::ShaNotListed {
                member: member.clone(),
            }),
            Some(hex) if *hex != format!("{:x}", Sha256::digest(data)) => {
                errors.push(ReadError::ShaMismatch {
                    member: member.clone(),
                })
            }
            Some(_) => {}
        }
    }
}

/// The member holding the manifest.
pub const MANIFEST: &str = "MANIFEST.json";
/// The `major.minor` of the pack rules this checker follows (`docs/packs`, D-5).
pub const RULES_VERSION: (u64, u64) = (1, 2);

const MANIFEST_SCHEMA: &str = include_str!("../../../docs/packs/schema/manifest.schema.json");

/// Why `check_manifest` refused a pack. Every error found is reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    Missing,
    NotJson(String),
    /// decisions.md §4.4: absent or blank.
    MakerMissing,
    /// decisions.md §4.4: absent, or its text blank.
    LicenseMissing,
    /// decisions.md §4.3: the pack's `rules_version` is newer than this app's.
    UpdateTheApp {
        pack: String,
    },
    /// decisions.md §4.3: the pack's major is older than this app's.
    PackMakerMustUpdate {
        pack: String,
    },
    /// Any other break of `manifest.schema.json`, at `field` (a JSON pointer without its leading `/`).
    Schema {
        field: String,
        message: String,
    },
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (major, minor) = RULES_VERSION;
        match self {
            Self::Missing => write!(
                f,
                "{MANIFEST}::: the pack has no manifest. Fix: add {MANIFEST} at the top of the pack."
            ),
            Self::NotJson(e) => write!(
                f,
                "{MANIFEST}::: it is not JSON ({e}). Fix: write it as one JSON object."
            ),
            Self::MakerMissing => write!(
                f,
                "{MANIFEST}::maker: the maker is missing or blank. Fix: name who made the pack; the info screen and the foot of every printed sheet show it."
            ),
            Self::LicenseMissing => write!(
                f,
                "{MANIFEST}::license: the licence is missing or blank. Fix: give the licence text, or an SPDX id plus its text."
            ),
            Self::UpdateTheApp { pack } => write!(
                f,
                "{MANIFEST}::rules_version: the pack follows rules {pack}, newer than this app's {major}.{minor}. Fix: update the app."
            ),
            Self::PackMakerMustUpdate { pack } => write!(
                f,
                "{MANIFEST}::rules_version: the pack follows rules {pack}, an older major than this app's {major}.{minor}. Fix: the pack maker must update it to rules {major}.x."
            ),
            Self::Schema { field, message } => write!(
                f,
                "{MANIFEST}::{field}: {message}. Fix: follow docs/packs/schema/manifest.schema.json."
            ),
        }
    }
}

/// Checks the pack's MANIFEST.json and returns it parsed. A blank or absent
/// maker or licence and the `rules_version` rule get their own errors; every
/// other break of the manifest schema is a `Schema` error.
pub fn check_manifest(pack: &Pack) -> Result<serde_json::Value, Vec<ManifestError>> {
    let Some(bytes) = pack.members.get(MANIFEST) else {
        return Err(vec![ManifestError::Missing]);
    };
    let manifest: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| vec![ManifestError::NotJson(e.to_string())])?;

    let mut errors = Vec::new();
    let blank = |v: Option<&serde_json::Value>| {
        v.and_then(|v| v.as_str())
            .is_none_or(|s| s.trim().is_empty())
    };
    let maker_missing = blank(manifest.get("maker"));
    let license = manifest.get("license");
    let license_missing = match license.and_then(|l| l.as_object()) {
        Some(l) => blank(l.get("text")),
        None => blank(license),
    };
    if maker_missing {
        errors.push(ManifestError::MakerMissing);
    }
    if license_missing {
        errors.push(ManifestError::LicenseMissing);
    }
    if let Some(pack) = manifest.get("rules_version").and_then(|v| v.as_str())
        && let Some(e) = version_rule(pack)
    {
        errors.push(e);
    }

    let schema: serde_json::Value =
        serde_json::from_str(MANIFEST_SCHEMA).expect("the embedded manifest schema is JSON");
    let validator =
        jsonschema::validator_for(&schema).expect("the embedded manifest schema compiles");
    for e in validator.iter_errors(&manifest) {
        let field = e
            .instance_path()
            .as_str()
            .trim_start_matches('/')
            .to_string();
        let top = field.split('/').next().unwrap_or_default();
        // A missing or blank maker or licence already has its own error above.
        let named = match e.kind() {
            jsonschema::error::ValidationErrorKind::Required { property } => {
                property.as_str().unwrap_or_default()
            }
            _ => top,
        };
        if (named == "maker" && maker_missing) || (named == "license" && license_missing) {
            continue;
        }
        errors.push(ManifestError::Schema {
            field,
            message: e.to_string(),
        });
    }

    if errors.is_empty() {
        Ok(manifest)
    } else {
        Err(errors)
    }
}

/// decisions.md §4.3: same major loads; a newer pack asks for a newer app; an
/// older major asks the pack maker. `None` when it loads or is not `major.minor`
/// (the schema reports the shape).
fn version_rule(pack: &str) -> Option<ManifestError> {
    let (major, minor) = pack.split_once('.')?;
    let (major, minor): (u64, u64) = (major.parse().ok()?, minor.parse().ok()?);
    if format!("{major}.{minor}") != pack {
        return None;
    }
    let pack = pack.to_string();
    if (major, minor) > RULES_VERSION {
        Some(ManifestError::UpdateTheApp { pack })
    } else if major < RULES_VERSION.0 {
        Some(ManifestError::PackMakerMustUpdate { pack })
    } else {
        None
    }
}

/// D-16: all records of a pack together (`x-limits.records` in the manifest schema).
pub const MAX_RECORDS: usize = 20_000;

/// Every `*.schema.json` under `docs/packs/schema`, by its path there, embedded
/// at build time (build.rs): a schema changed there changes the check without a code change.
pub const SCHEMAS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/schemas.rs"));

/// The schema of a kind that has none of its own under `kinds/`.
const ENVELOPE: &str = "record.schema.json";

/// Why `check_records` refused a pack. Every error found is reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordError {
    NotJson {
        member: String,
        message: String,
    },
    NotAnArray {
        member: String,
    },
    /// A break of `schema` by `record` (its name, or `#<index>`), at `field`
    /// (a JSON pointer without its leading `/`).
    Schema {
        member: String,
        record: String,
        field: String,
        message: String,
        schema: String,
    },
    /// A record whose `kind` is not its file's, in a kind with no schema of its own.
    KindDiffersFromFile {
        member: String,
        record: String,
        kind: String,
    },
    /// The manifest's `kinds` count is not the number of records in `<kind>.json`.
    CountDiffers {
        kind: String,
        manifest: u64,
        records: usize,
    },
    KindNotInManifest {
        kind: String,
    },
    TooManyRecords {
        records: usize,
    },
}

impl std::fmt::Display for RecordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotJson { member, message } => write!(
                f,
                "{member}::: it is not JSON ({message}). Fix: write the kind's records as one JSON array."
            ),
            Self::NotAnArray { member } => write!(
                f,
                "{member}::: it is not a JSON array. Fix: write the kind's records as one JSON array."
            ),
            Self::Schema {
                member,
                record,
                field,
                message,
                schema,
            } => write!(
                f,
                "{member}:{record}:{field}: {message}. Fix: follow docs/packs/schema/{schema}."
            ),
            Self::KindDiffersFromFile {
                member,
                record,
                kind,
            } => write!(
                f,
                "{member}:{record}:kind: the record's kind is {kind}, not its file's. Fix: move it to {kind}.json or correct its kind."
            ),
            Self::CountDiffers {
                kind,
                manifest,
                records,
            } => write!(
                f,
                "{MANIFEST}::kinds/{kind}: the manifest counts {manifest} records, {kind}.json holds {records}. Fix: set kinds.{kind} to {records}."
            ),
            Self::KindNotInManifest { kind } => write!(
                f,
                "{MANIFEST}::kinds/{kind}: {kind}.json is in the pack but the manifest does not count it. Fix: add {kind} and its record count to kinds."
            ),
            Self::TooManyRecords { records } => write!(
                f,
                "{MANIFEST}::kinds: the pack holds {records} records, over the limit of {MAX_RECORDS}. Fix: split it into smaller packs."
            ),
        }
    }
}

/// `check_records_with` against the schemas embedded from `docs/packs/schema`.
pub fn check_records(pack: &Pack, manifest: &serde_json::Value) -> Result<usize, Vec<RecordError>> {
    check_records_with(pack, manifest, SCHEMAS)
}

/// Checks every top-level `<kind>.json` member: one JSON array, each record
/// against `kinds/<kind>.schema.json` or else the record envelope; the
/// manifest's `kinds` counts against the arrays' lengths; the record limit.
/// Returns the record total. `schemas` are `(path under docs/packs/schema, text)`.
pub fn check_records_with(
    pack: &Pack,
    manifest: &serde_json::Value,
    schemas: &[(&str, &str)],
) -> Result<usize, Vec<RecordError>> {
    let mut compiled = compile_schemas(schemas);
    let envelope = compiled
        .remove(ENVELOPE)
        .expect("the record envelope schema");
    let kinds: BTreeMap<&str, (&str, jsonschema::Validator)> = compiled
        .into_iter()
        .filter_map(|(path, validator)| {
            let kind = path.strip_prefix("kinds/")?.strip_suffix(".schema.json")?;
            Some((kind, (path, validator)))
        })
        .collect();

    let mut errors = Vec::new();
    // Each kind file's record count; `None` when it is not an array.
    let mut found: BTreeMap<&str, Option<usize>> = BTreeMap::new();
    for (member, bytes) in &pack.members {
        let Some(kind) = kind_of_member(member) else {
            continue;
        };
        let records: serde_json::Value = match serde_json::from_slice(bytes) {
            Ok(v) => v,
            Err(e) => {
                found.insert(kind, None);
                errors.push(RecordError::NotJson {
                    member: member.clone(),
                    message: e.to_string(),
                });
                continue;
            }
        };
        let Some(records) = records.as_array() else {
            found.insert(kind, None);
            errors.push(RecordError::NotAnArray {
                member: member.clone(),
            });
            continue;
        };
        found.insert(kind, Some(records.len()));
        let own = kinds.get(kind);
        let (schema, validator) = own.map_or((ENVELOPE, &envelope), |(p, v)| (*p, v));
        for (i, record) in records.iter().enumerate() {
            let label = record
                .get("name")
                .and_then(|n| n.as_str())
                .map_or_else(|| format!("#{i}"), str::to_string);
            // A kind with its own schema reports this through the schema's `kind` const.
            if own.is_none()
                && let Some(k) = record.get("kind").and_then(|k| k.as_str())
                && k != kind
            {
                errors.push(RecordError::KindDiffersFromFile {
                    member: member.clone(),
                    record: label.clone(),
                    kind: k.to_string(),
                });
            }
            for e in validator.iter_errors(record) {
                errors.push(RecordError::Schema {
                    member: member.clone(),
                    record: label.clone(),
                    field: e
                        .instance_path()
                        .as_str()
                        .trim_start_matches('/')
                        .to_string(),
                    message: e.to_string(),
                    schema: schema.to_string(),
                });
            }
        }
    }

    let counted = manifest.get("kinds").and_then(|k| k.as_object());
    for (kind, n) in counted.into_iter().flatten() {
        // A count that is not a whole number is the manifest schema's error.
        let Some(n) = n.as_u64() else { continue };
        let records = match found.get(kind.as_str()) {
            Some(Some(len)) => *len,
            Some(None) => continue,
            None => 0,
        };
        if n != records as u64 {
            errors.push(RecordError::CountDiffers {
                kind: kind.clone(),
                manifest: n,
                records,
            });
        }
    }
    for kind in found.keys() {
        if !counted.is_some_and(|c| c.contains_key(*kind)) {
            errors.push(RecordError::KindNotInManifest {
                kind: kind.to_string(),
            });
        }
    }
    let total: usize = found.values().flatten().sum();
    if total > MAX_RECORDS {
        errors.push(RecordError::TooManyRecords { records: total });
    }

    if errors.is_empty() {
        Ok(total)
    } else {
        Err(errors)
    }
}

/// Every schema compiled, by its path, with the others registered by `$id` so a `$ref` between them resolves.
fn compile_schemas<'s>(schemas: &[(&'s str, &str)]) -> BTreeMap<&'s str, jsonschema::Validator> {
    let mut registry = jsonschema::Registry::new();
    let mut parsed = BTreeMap::new();
    for (path, text) in schemas {
        let schema: serde_json::Value = serde_json::from_str(text).expect("a pack schema is JSON");
        if let Some(id) = schema.get("$id").and_then(|v| v.as_str()) {
            registry = registry
                .add(id, schema.clone())
                .expect("a pack schema's $id is a URI");
        }
        parsed.insert(*path, schema);
    }
    let registry = registry.prepare().expect("the pack schemas resolve");
    parsed
        .into_iter()
        .map(|(path, schema)| {
            let validator = jsonschema::options()
                .with_registry(&registry)
                .build(&schema)
                .expect("a pack schema compiles");
            (path, validator)
        })
        .collect()
}

/// The kind of a top-level `<kind>.json` member other than the manifest.
fn kind_of_member(member: &str) -> Option<&str> {
    let (kind, ext) = member.rsplit_once('.')?;
    (member != MANIFEST && !kind.contains('/') && ext.eq_ignore_ascii_case("json")).then_some(kind)
}

/// The pack's sheet layout member; a pack without one gets the default sheet.
pub const LAYOUT: &str = "layout/sheet.json";
const LAYOUT_SCHEMA: &str = "layout.schema.json";
/// formulas.md: a function name is a function only before `(`.
const FUNCTIONS: &[&str] = &["ceil", "floor", "round", "min", "max"];

/// Why `check_links` refused a pack. Every error found is reported. `record` is
/// the record's name (or `#<index>`), empty for the layout and the manifest;
/// `field` is a JSON pointer without its leading `/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    /// Two records of one kind share a name, so a pointer to it is ambiguous.
    DuplicateName { member: String, name: String },
    /// A pointer (or an item's `slot`) names no record and is not marked `unresolved`.
    NoSuchRecord {
        member: String,
        record: String,
        field: String,
        kind: String,
        name: String,
    },
    /// `choices.from`, a step's `from`/`targets` or a layout list names a kind with no records.
    NoSuchKind {
        member: String,
        record: String,
        field: String,
        kind: String,
    },
    /// A name in a formula, an effect's `target` or a sheet field's `value` is no known value.
    UnknownValue {
        member: String,
        record: String,
        field: String,
        name: String,
    },
    /// A `from_choice` or `by_choice.step` names no build step and no pick list.
    NoSuchPick {
        member: String,
        record: String,
        field: String,
        name: String,
    },
    /// A layout image that is not a member of the pack.
    NoSuchImage { field: String, image: String },
    /// A break of `layout.schema.json` (a piece the rules do not have, among others).
    Layout { field: String, message: String },
    /// A break of `form.schema.json` in the form's field map (a field mapped to two things, among others).
    FormMap { field: String, message: String },
    /// A field map entry naming a field the sheet form does not have (or a map with no form).
    FormNoSuchField { field: String },
    /// A field map entry naming an engine row, a track or a kind the pack does not have.
    FormNoSuchTarget { field: String, target: String },
    /// A `widgets` entry or a group box naming a widget index the form field does not have.
    FormNoSuchWidget {
        field: String,
        name: String,
        widget: u64,
        widgets: usize,
    },
    /// A `widgets` entry on a field that is not text; a group box that is not a check box, or a
    /// check box widget with no single on state in its appearance.
    FormFieldKind { field: String, reason: String },
    /// One widget filled by two entries of the map; `first` is the entry that fills it first.
    FormWidgetTwice { field: String, first: String },
    /// A `marks` entry on a page the sheet form does not have, or with a mark off its page.
    FormMarkPlace { field: String, reason: String },
    /// A whole string that is a web address: the app would follow it.
    Url {
        member: String,
        record: String,
        field: String,
    },
    /// A whole string that is a file path outside the pack.
    FilePath {
        member: String,
        record: String,
        field: String,
    },
    /// A formula that breaks formulas.md "The grammar"; `reason` names the shape.
    Formula {
        member: String,
        record: String,
        field: String,
        reason: &'static str,
    },
    /// A formula with a comparison anywhere but an effect's `when`.
    ComparisonOutsideWhen {
        member: String,
        record: String,
        field: String,
    },
    /// A value named by a function name or a word of the shape of a die.
    ReservedName {
        member: String,
        record: String,
        field: String,
        name: String,
    },
    /// Two build steps with one `order`.
    DuplicateOrder {
        member: String,
        record: String,
        order: String,
    },
    /// Two pieces of one build step with one `name`.
    DuplicatePieceName {
        member: String,
        record: String,
        field: String,
        name: String,
    },
    /// A `from_choice` that names no pick list of its own step or an earlier one.
    FromChoiceNotEarlier {
        member: String,
        record: String,
        field: String,
        name: String,
    },
}

impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateName { member, name } => write!(
                f,
                "{member}:{name}:name: two records of this kind are named {name}. Fix: give each record of a kind its own name."
            ),
            Self::NoSuchRecord {
                member,
                record,
                field,
                kind,
                name,
            } => write!(
                f,
                "{member}:{record}:{field}: no {kind} record is named {name}. Fix: name a record of the pack, or mark the pointer unresolved: true with a note."
            ),
            Self::NoSuchKind {
                member,
                record,
                field,
                kind,
            } => write!(
                f,
                "{member}:{record}:{field}: the pack has no {kind} records. Fix: add {kind}.json or name a kind the pack has."
            ),
            Self::UnknownValue {
                member,
                record,
                field,
                name,
            } => write!(
                f,
                "{member}:{record}:{field}: {name} is no known value. Fix: name an ability, a derived value, a track (.current or .max), a worn slot's field or a build choice's field; see docs/packs/formulas.md."
            ),
            Self::NoSuchPick {
                member,
                record,
                field,
                name,
            } => write!(
                f,
                "{member}:{record}:{field}: no build step or pick list is named {name}. Fix: name a pick_list of a creation_step."
            ),
            Self::NoSuchImage { field, image } => write!(
                f,
                "{LAYOUT}::{field}: the pack has no member {image}. Fix: add the image to the pack or name one it has."
            ),
            Self::Layout { field, message } => write!(
                f,
                "{LAYOUT}::{field}: {message}. Fix: follow docs/packs/schema/{LAYOUT_SCHEMA}."
            ),
            Self::FormMap { field, message } => write!(
                f,
                "{FORM_MAP}::{field}: {message}. Fix: follow docs/packs/schema/{FORM_SCHEMA}."
            ),
            Self::FormNoSuchField { field } => write!(
                f,
                "{FORM_MAP}::{field}: the sheet form {FORM} has no field of this name. Fix: name a field of the form by its full name (parent.child), or add the form."
            ),
            Self::FormNoSuchTarget { field, target } => write!(
                f,
                "{FORM_MAP}::{field}: the pack has no {target}. Fix: name an engine row (an ability, a derived value, <track>.current or .max, <container>.slots or .used), a track or a kind with records."
            ),
            Self::FormNoSuchWidget {
                field,
                name,
                widget,
                widgets,
            } => write!(
                f,
                "{FORM_MAP}::{field}: the form field {name} has {widgets} widget(s), so no widget {widget}. Fix: name a widget by its place in the field's /Kids, from 0 (a field that is its own widget has widget 0 only)."
            ),
            Self::FormFieldKind { field, reason } => write!(
                f,
                "{FORM_MAP}::{field}: {reason}. Fix: a widgets entry names a text field; a group box names a check box whose widget has one on state in its appearance (/AP /N)."
            ),
            Self::FormWidgetTwice { field, first } => write!(
                f,
                "{FORM_MAP}::{field}: this widget is already filled by {first}. Fix: fill each widget once: remove one of the two entries."
            ),
            Self::FormMarkPlace { field, reason } => write!(
                f,
                "{FORM_MAP}::{field}: {reason}. Fix: name a page the form has (from 1) and place the marks inside it: x and y are the first mark's centre in points from the page's lower left corner, each next mark is 1.5 sizes to its right, up to max."
            ),
            Self::Url {
                member,
                record,
                field,
            } => write!(
                f,
                "{member}:{record}:{field}: the value is a web address. Fix: a pack is data only; remove it or write it inside printed words."
            ),
            Self::FilePath {
                member,
                record,
                field,
            } => write!(
                f,
                "{member}:{record}:{field}: the value is a file path. Fix: a pack names only its own members; remove it."
            ),
            Self::Formula {
                member,
                record,
                field,
                reason,
            } => write!(
                f,
                "{member}:{record}:{field}: the formula does not follow the grammar: {reason}. Fix: write it as docs/packs/formulas.md shows."
            ),
            Self::ComparisonOutsideWhen {
                member,
                record,
                field,
            } => write!(
                f,
                "{member}:{record}:{field}: a comparison stands outside an effect's when. Fix: put the condition in an effect's when, or drop the comparison."
            ),
            Self::ReservedName {
                member,
                record,
                field,
                name,
            } => write!(
                f,
                "{member}:{record}:{field}: {name} is reserved (a function name or a die) and cannot name a value. Fix: choose another name; see docs/packs/formulas.md."
            ),
            Self::DuplicateOrder {
                member,
                record,
                order,
            } => write!(
                f,
                "{member}:{record}:order: another build step already has order {order}. Fix: give each step its own order."
            ),
            Self::DuplicatePieceName {
                member,
                record,
                field,
                name,
            } => write!(
                f,
                "{member}:{record}:{field}: another piece of this step is named {name}. Fix: give each piece of a step its own name."
            ),
            Self::FromChoiceNotEarlier {
                member,
                record,
                field,
                name,
            } => write!(
                f,
                "{member}:{record}:{field}: no pick_list of this step or an earlier one is named {name}. Fix: name a pick_list the player has already made; see docs/packs/build-steps.md."
            ),
        }
    }
}

/// What the link check looks names up in: every record of every kind file.
struct Index<'a> {
    /// `(kind, name)` as written.
    records: BTreeMap<(&'a str, &'a str), &'a serde_json::Value>,
    /// Kinds with at least one record.
    kinds: BTreeMap<&'a str, Vec<&'a serde_json::Value>>,
    /// Pick-list (and build-step) names, `_` for space, to the records the player picks from.
    picks: BTreeMap<String, Vec<&'a serde_json::Value>>,
    /// Each pick list's name, `_` for space, with its step's `order`.
    pick_lists: Vec<(String, Option<f64>)>,
}

fn under(name: &str) -> String {
    name.replace(' ', "_")
}

fn str_of<'a>(v: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(|v| v.as_str())
}

impl<'a> Index<'a> {
    fn new(files: &'a [(String, String, Vec<serde_json::Value>)]) -> Self {
        let mut index = Index {
            records: BTreeMap::new(),
            kinds: BTreeMap::new(),
            picks: BTreeMap::new(),
            pick_lists: Vec::new(),
        };
        for (_, kind, records) in files {
            for r in records {
                index.kinds.entry(kind.as_str()).or_default().push(r);
                if let Some(name) = str_of(r, "name") {
                    index.records.insert((kind.as_str(), name), r);
                }
            }
        }
        for step in index.kinds.get("creation_step").into_iter().flatten() {
            if let Some(name) = str_of(step, "name") {
                index.picks.entry(under(name)).or_default();
            }
            let pieces = step.get("pieces").and_then(|p| p.as_array());
            for piece in pieces.into_iter().flatten() {
                let (Some("pick_list"), Some(name)) =
                    (str_of(piece, "piece"), str_of(piece, "name"))
                else {
                    continue;
                };
                let order = step.get("order").and_then(serde_json::Value::as_f64);
                index.pick_lists.push((under(name), order));
                let from = piece.get("from");
                let picked: Vec<_> = match from.and_then(|f| f.as_array()) {
                    Some(pointers) => pointers
                        .iter()
                        .filter_map(|p| {
                            index
                                .records
                                .get(&(str_of(p, "kind")?, str_of(p, "name")?))
                                .copied()
                        })
                        .collect(),
                    None => from
                        .and_then(|f| str_of(f, "kind"))
                        .and_then(|k| index.kinds.get(k))
                        .cloned()
                        .unwrap_or_default(),
                };
                index.picks.entry(under(name)).or_default().extend(picked);
            }
        }
        index
    }

    fn named(&self, kind: &str, written: &str) -> Option<&'a serde_json::Value> {
        self.kinds
            .get(kind)?
            .iter()
            .find(|r| str_of(r, "name").is_some_and(|n| under(n) == written))
            .copied()
    }

    /// The ids of the engine rows the pack gives (formula-sheet `pack_rows`): each ability;
    /// each derived value that computes a number; `<track>.current` and `<track>.max`;
    /// `<container>.slots` and `<container>.used`.
    fn row_ids(&self) -> std::collections::BTreeSet<String> {
        let names = |kind: &str| {
            self.kinds
                .get(kind)
                .into_iter()
                .flatten()
                .filter_map(|r| str_of(r, "name"))
                .collect::<Vec<_>>()
        };
        let numbers = self
            .kinds
            .get("derived_value")
            .into_iter()
            .flatten()
            .filter(|r| {
                r.get("text_only") != Some(&serde_json::Value::Bool(true))
                    && (r.get("formula").is_some() || r.get("by_choice").is_some())
            });
        let mut ids: std::collections::BTreeSet<String> =
            names("ability").into_iter().map(String::from).collect();
        ids.extend(numbers.filter_map(|r| str_of(r, "name")).map(String::from));
        for t in names("track") {
            ids.extend([format!("{t}.current"), format!("{t}.max")]);
        }
        for c in names("slot_container") {
            ids.extend([format!("{c}.slots"), format!("{c}.used")]);
        }
        ids
    }

    /// formulas.md "Names": an ability (name or abbreviation), a derived value, a
    /// track or its `.current`/`.max`, `<slot>.<field>` of an item worn there, or
    /// `<pick list>.<field>` of a record it picks from.
    fn knows_value(&self, written: &str) -> bool {
        let Some((head, field)) = written.split_once('.') else {
            return self.named("derived_value", written).is_some()
                || self.named("track", written).is_some()
                || self.named("ability", written).is_some()
                || self
                    .kinds
                    .get("ability")
                    .into_iter()
                    .flatten()
                    .any(|a| str_of(a, "abbreviation") == Some(written));
        };
        if field.is_empty() || field.contains('.') {
            return false;
        }
        let has = |r: &serde_json::Value| {
            r.get(field).is_some() || r.get("values").and_then(|v| v.get(field)).is_some()
        };
        (self.named("track", head).is_some() && matches!(field, "current" | "max"))
            || self.named("slot_container", head).is_some_and(|slot| {
                let slot = str_of(slot, "name");
                self.kinds.get("item").into_iter().flatten().any(|i| {
                    str_of(i, "slot") == slot
                        && i.get("values").and_then(|v| v.get(field)).is_some()
                })
            })
            || self
                .picks
                .get(head)
                .is_some_and(|recs| recs.iter().any(|r| has(r)))
    }
}

/// The value names a formula reads: every name token that is not a die or a function call.
fn formula_names(formula: &str) -> Vec<&str> {
    let bytes = formula.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'.';
    let mut names = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        if !word(bytes[i]) {
            i += 1;
            continue;
        }
        while i < bytes.len() && word(bytes[i]) {
            i += 1;
        }
        let token = &formula[start..i];
        // A digit-led token is a number or a die (`2d6`), never a name.
        if bytes[start].is_ascii_digit() {
            continue;
        }
        let die = token
            .strip_prefix('d')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        let call = FUNCTIONS.contains(&token) && formula[i..].trim_start().starts_with('(');
        if !die && !call {
            names.push(token);
        }
    }
    names
}

/// `[digits] "d" digits`: a die, and so a word no value may be named by.
fn is_die(word: &str) -> bool {
    word.trim_start_matches(|c: char| c.is_ascii_digit())
        .strip_prefix('d')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The characters `record.schema.json#/$defs/formula` lets through; any other is the schema's error.
fn formula_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_.+*/(),<>=! -".contains(c)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tok<'a> {
    Die,
    Num,
    Name(&'a str),
    Op(&'a str),
}

fn tokens(text: &str) -> Result<Vec<Tok<'_>>, &'static str> {
    let b = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b' ' {
            i += 1;
            continue;
        }
        let start = i;
        if b[i].is_ascii_alphanumeric() || b[i] == b'_' {
            while i < b.len() && word(b[i]) {
                i += 1;
            }
            let w = &text[start..i];
            if is_die(w) {
                out.push(Tok::Die);
            } else if w.as_bytes()[0].is_ascii_digit() {
                if !w.bytes().all(|c| c.is_ascii_digit()) {
                    return Err("a number run into letters");
                }
                // A fraction: `.` then digits.
                if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                    i += 1;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                out.push(Tok::Num);
            } else {
                out.push(Tok::Name(w));
            }
            continue;
        }
        let two = text.get(i..i + 2).unwrap_or("");
        let op = if matches!(two, "<=" | ">=" | "==" | "!=") {
            two
        } else if "+-*/(),.<>".contains(b[i] as char) {
            &text[i..i + 1]
        } else {
            return Err("a character the grammar does not use there");
        };
        i += op.len();
        out.push(Tok::Op(op));
    }
    Ok(out)
}

/// The recogniser of formulas.md "The grammar": it says yes or no, it computes nothing.
struct Recogniser<'a> {
    t: Vec<Tok<'a>>,
    i: usize,
    /// Brackets and function calls open around the current token.
    depth: usize,
}

const COMPARE: &[&str] = &["<", "<=", ">", ">=", "==", "!="];

impl<'a> Recogniser<'a> {
    fn peek(&self) -> Option<Tok<'a>> {
        self.t.get(self.i).copied()
    }

    fn peek_op(&self, ops: &[&str]) -> bool {
        matches!(self.peek(), Some(Tok::Op(o)) if ops.contains(&o))
    }

    fn sum(&mut self) -> Result<(), &'static str> {
        self.summand()?;
        while self.peek_op(&["+", "-"]) {
            self.i += 1;
            self.summand()?;
        }
        Ok(())
    }

    fn summand(&mut self) -> Result<(), &'static str> {
        if self.peek() == Some(Tok::Die) {
            if self.depth > 0 {
                return Err("a die inside a bracket or a function");
            }
            self.i += 1;
            if self.peek_op(&["*", "/"]) {
                return Err("a die in a product");
            }
            return Ok(());
        }
        self.unary()?;
        while self.peek_op(&["*", "/"]) {
            self.i += 1;
            self.unary()?;
        }
        Ok(())
    }

    fn unary(&mut self) -> Result<(), &'static str> {
        if self.peek_op(&["-"]) {
            self.i += 1;
        }
        let tok = self.peek().ok_or("an operator with nothing after it")?;
        self.i += 1;
        match tok {
            Tok::Num => Ok(()),
            Tok::Die if self.depth > 0 => Err("a die inside a bracket or a function"),
            Tok::Die => Err("a die in a product"),
            Tok::Op("(") => {
                self.depth += 1;
                self.sum()?;
                self.close()
            }
            Tok::Name(f) if FUNCTIONS.contains(&f) => {
                if !self.peek_op(&["("]) {
                    return Err("a function name with no ( after it");
                }
                self.i += 1;
                self.depth += 1;
                let mut args = 1;
                self.sum()?;
                while self.peek_op(&[","]) {
                    self.i += 1;
                    self.sum()?;
                    args += 1;
                }
                self.close()?;
                match (f, args) {
                    ("ceil" | "floor" | "round", 1) | ("min" | "max", 2..) => Ok(()),
                    ("min" | "max", _) => Err("min and max take two or more arguments"),
                    _ => Err("ceil, floor and round take one argument"),
                }
            }
            Tok::Name(_) => {
                while self.peek_op(&["."]) {
                    self.i += 1;
                    if !matches!(self.peek(), Some(Tok::Name(_))) {
                        return Err("a . with no field after it");
                    }
                    self.i += 1;
                }
                Ok(())
            }
            Tok::Op(_) => Err("an operator where a value belongs"),
        }
    }

    fn close(&mut self) -> Result<(), &'static str> {
        if !self.peek_op(&[")"]) {
            return Err("an unclosed bracket");
        }
        self.i += 1;
        self.depth -= 1;
        Ok(())
    }
}

/// Whether `text` is a formula of formulas.md "The grammar": `Ok(true)` when it is a
/// condition (holds one comparison, legal only in an effect's `when`), `Ok(false)` when it
/// is a plain formula, `Err` with the shape it breaks otherwise.
pub fn parse_formula(text: &str) -> Result<bool, &'static str> {
    let t = tokens(text)?;
    if t.is_empty() {
        return Err("an empty formula");
    }
    let mut r = Recogniser { t, i: 0, depth: 0 };
    r.sum()?;
    let condition = r.peek_op(COMPARE);
    if condition {
        r.i += 1;
        r.sum()?;
    }
    match r.peek() {
        None => Ok(condition),
        Some(Tok::Op(o)) if COMPARE.contains(&o) => Err("more than one comparison"),
        Some(Tok::Op(")")) => Err("a ) with no ( before it"),
        Some(_) => Err("two values with no operator between them"),
    }
}

/// A whole string, without spaces, the app would open as a web address. A string with a
/// space in it is printed words, even one that opens with a scheme word and a colon.
fn is_url(s: &str) -> bool {
    let s = s.trim().to_ascii_lowercase();
    !s.contains(char::is_whitespace)
        && [
            "http:",
            "https:",
            "ftp:",
            "file:",
            "data:",
            "javascript:",
            "mailto:",
            "//",
            "www.",
        ]
        .iter()
        .any(|p| s.starts_with(p))
}

/// A whole string, without spaces, that is a path on a disk rather than words.
fn is_file_path(s: &str) -> bool {
    let s = s.trim();
    let b = s.as_bytes();
    !s.is_empty()
        && !s.contains(char::is_whitespace)
        && (s.starts_with('/')
            || s.starts_with("~/")
            || s.starts_with("./")
            || s.starts_with("../")
            || s.contains('\\')
            || (b.len() > 2
                && b[0].is_ascii_alphabetic()
                && b[1] == b':'
                && matches!(b[2], b'/' | b'\\')))
}

/// Every node under `value` (not `value` itself) with its path segments, in document order.
fn nodes<'v>(
    value: &'v serde_json::Value,
    path: &mut Vec<String>,
    out: &mut Vec<(Vec<String>, &'v serde_json::Value)>,
) {
    let children: Vec<(String, &serde_json::Value)> = match value {
        serde_json::Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), v)).collect(),
        serde_json::Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v))
            .collect(),
        _ => return,
    };
    for (key, child) in children {
        path.push(key);
        out.push((path.clone(), child));
        nodes(child, path, out);
        path.pop();
    }
}

fn pointer_text(segs: &[String]) -> String {
    segs.iter()
        .map(|s| s.replace('~', "~0").replace('/', "~1"))
        .collect::<Vec<_>>()
        .join("/")
}

/// A `{kind, name}` pointer (with `unresolved` and `note` its only other fields).
fn as_pointer(v: &serde_json::Value) -> Option<(&str, &str, bool)> {
    let o = v.as_object()?;
    if !o
        .keys()
        .all(|k| matches!(k.as_str(), "kind" | "name" | "unresolved" | "note"))
    {
        return None;
    }
    let unresolved = o.get("unresolved") == Some(&serde_json::Value::Bool(true));
    Some((str_of(v, "kind")?, str_of(v, "name")?, unresolved))
}

/// `{kind}` alone: every record of a kind (`choices.from`, a step's `from` or `targets`).
fn as_kind_set(v: &serde_json::Value) -> Option<&str> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| str_of(v, "kind")).flatten()
}

/// Checks every link of a pack (technical-design §4 step 5), after `check_records`:
/// pointers, `choices.from`, formula names, effect targets, build-step choices, an
/// item's slot, the layout (its schema, pointers, image and kinds), the form's field map
/// (its schema and pointers), and that no string in a kind file, the layout, the field map
/// or the manifest is a web address or a file path.
pub fn check_links(pack: &Pack) -> Result<(), Vec<LinkError>> {
    let files: Vec<(String, String, Vec<serde_json::Value>)> = pack
        .members
        .iter()
        .filter_map(|(member, bytes)| {
            let kind = kind_of_member(member)?;
            // Not JSON or not an array is check_records' error.
            let records = serde_json::from_slice::<serde_json::Value>(bytes)
                .ok()?
                .as_array()?
                .clone();
            Some((member.clone(), kind.to_string(), records))
        })
        .collect();
    let index = Index::new(&files);
    let mut errors = Vec::new();

    for (member, kind, records) in &files {
        let mut seen = std::collections::BTreeSet::new();
        for name in records.iter().filter_map(|r| str_of(r, "name")) {
            if !seen.insert(name) {
                errors.push(LinkError::DuplicateName {
                    member: member.clone(),
                    name: name.to_string(),
                });
            }
        }
        // build-steps.md: `order` unique within the pack, a piece's `name` unique within its step.
        let mut orders = std::collections::BTreeSet::new();
        for (i, record) in records.iter().enumerate() {
            let label = str_of(record, "name").map_or_else(|| format!("#{i}"), str::to_string);
            if kind == "creation_step" {
                if let Some(order) = record.get("order")
                    && !orders.insert(order.to_string())
                {
                    errors.push(LinkError::DuplicateOrder {
                        member: member.clone(),
                        record: label.clone(),
                        order: order.to_string(),
                    });
                }
                let mut names = std::collections::BTreeSet::new();
                let pieces = record.get("pieces").and_then(|p| p.as_array());
                for (p, piece) in pieces.into_iter().flatten().enumerate() {
                    if let Some(name) = str_of(piece, "name")
                        && !names.insert(name)
                    {
                        errors.push(LinkError::DuplicatePieceName {
                            member: member.clone(),
                            record: label.clone(),
                            field: format!("pieces/{p}/name"),
                            name: name.to_string(),
                        });
                    }
                }
            }
            let mut all = Vec::new();
            nodes(record, &mut Vec::new(), &mut all);
            for (segs, value) in &all {
                let field = pointer_text(segs);
                check_node(&index, member, &label, &field, value, &mut errors);
                let s: Vec<&str> = segs.iter().map(String::as_str).collect();
                let Some(text) = value.as_str() else { continue };
                // Only a derived value's formula is print text, so only it may print a die.
                let prints_die = matches!(
                    (kind.as_str(), s.as_slice()),
                    ("derived_value", ["formula"])
                ) || matches!(s.as_slice(), ["by_choice", "formulas", _]);
                let formula = prints_die
                    || matches!(
                        (kind.as_str(), s.as_slice()),
                        ("track", ["max"]) | ("slot_container", ["slots"])
                    )
                    || matches!(
                        s.as_slice(),
                        ["effects", _, "value" | "cap" | "minimum" | "when"]
                    );
                let value_name = matches!(s.as_slice(), ["effects", _, "target"])
                    || matches!(
                        (kind.as_str(), s.as_slice()),
                        ("sheet_field", ["filled_by", "value"])
                    );
                // formulas.md: no value is named by a function name or a die.
                let names_value = matches!(
                    (kind.as_str(), s.as_slice()),
                    (
                        "ability" | "derived_value" | "track" | "slot_container" | "creation_step",
                        ["name"]
                    ) | ("ability", ["abbreviation"])
                ) || (kind == "creation_step"
                    && matches!(s.as_slice(), ["pieces", _, "name"])
                    && str_of(
                        &record["pieces"][s[1].parse::<usize>().unwrap_or(0)],
                        "piece",
                    ) == Some("pick_list"));
                let word = under(text);
                if names_value && (FUNCTIONS.contains(&word.as_str()) || is_die(&word)) {
                    errors.push(LinkError::ReservedName {
                        member: member.clone(),
                        record: label.clone(),
                        field: field.clone(),
                        name: text.to_string(),
                    });
                }
                let names = if formula {
                    match parse_formula(text) {
                        Ok(condition) => {
                            if condition && s.last() != Some(&"when") {
                                errors.push(LinkError::ComparisonOutsideWhen {
                                    member: member.clone(),
                                    record: label.clone(),
                                    field: field.clone(),
                                });
                            } else if !condition && s.last() == Some(&"when") {
                                errors.push(LinkError::Formula {
                                    member: member.clone(),
                                    record: label.clone(),
                                    field: field.clone(),
                                    reason: "an effect's when is a condition and needs one comparison",
                                });
                            } else if condition && tokens(text).is_ok_and(|t| t.contains(&Tok::Die))
                            {
                                // The engine never rolls (D-15), so it cannot decide a die.
                                errors.push(LinkError::Formula {
                                    member: member.clone(),
                                    record: label.clone(),
                                    field: field.clone(),
                                    reason: "a condition holds no die, for the engine never rolls",
                                });
                            } else if !prints_die
                                && tokens(text).is_ok_and(|t| t.contains(&Tok::Die))
                            {
                                errors.push(LinkError::Formula {
                                    member: member.clone(),
                                    record: label.clone(),
                                    field: field.clone(),
                                    reason: "a die stands only in a derived value's formula, for this field gives a number and the engine never rolls",
                                });
                            }
                            formula_names(text)
                        }
                        // A formula that does not parse reads no names; a character the
                        // schema's pattern refuses is the schema's error alone.
                        Err(reason) => {
                            if text.chars().all(formula_char) {
                                errors.push(LinkError::Formula {
                                    member: member.clone(),
                                    record: label.clone(),
                                    field: field.clone(),
                                    reason,
                                });
                            }
                            Vec::new()
                        }
                    }
                } else if value_name {
                    vec![text]
                } else {
                    Vec::new()
                };
                for name in names.into_iter().filter(|n| !index.knows_value(n)) {
                    errors.push(LinkError::UnknownValue {
                        member: member.clone(),
                        record: label.clone(),
                        field: field.clone(),
                        name: name.to_string(),
                    });
                }
                let pick = matches!(s.as_slice(), ["by_choice", "step"])
                    || (kind == "creation_step" && s.ends_with(&["kit", "from_choice"]));
                if pick && !index.picks.contains_key(&under(text)) {
                    errors.push(LinkError::NoSuchPick {
                        member: member.clone(),
                        record: label.clone(),
                        field: field.clone(),
                        name: text.to_string(),
                    });
                } else if kind == "creation_step" && s.ends_with(&["kit", "from_choice"]) {
                    // build-steps.md: the pick list of this step or an earlier one.
                    let here = record.get("order").and_then(serde_json::Value::as_f64);
                    let earlier = index
                        .pick_lists
                        .iter()
                        .any(|(n, o)| *n == word && o.zip(here).is_none_or(|(o, h)| o <= h));
                    if !earlier {
                        errors.push(LinkError::FromChoiceNotEarlier {
                            member: member.clone(),
                            record: label.clone(),
                            field: field.clone(),
                            name: text.to_string(),
                        });
                    }
                }
                if kind == "item"
                    && s == ["slot"]
                    && !index.records.contains_key(&("slot_container", text))
                {
                    errors.push(LinkError::NoSuchRecord {
                        member: member.clone(),
                        record: label.clone(),
                        field: field.clone(),
                        kind: "slot_container".into(),
                        name: text.to_string(),
                    });
                }
            }
        }
    }

    if let Some(bytes) = pack.members.get(LAYOUT) {
        match serde_json::from_slice::<serde_json::Value>(bytes) {
            Err(e) => errors.push(LinkError::Layout {
                field: String::new(),
                message: format!("it is not JSON ({e})"),
            }),
            Ok(layout) => {
                let schema = compile_schemas(SCHEMAS)
                    .remove(LAYOUT_SCHEMA)
                    .expect("the layout schema");
                for e in schema.iter_errors(&layout) {
                    errors.push(LinkError::Layout {
                        field: e
                            .instance_path()
                            .as_str()
                            .trim_start_matches('/')
                            .to_string(),
                        message: e.to_string(),
                    });
                }
                let mut all = Vec::new();
                nodes(&layout, &mut Vec::new(), &mut all);
                for (segs, value) in &all {
                    let field = pointer_text(segs);
                    let s: Vec<&str> = segs.iter().map(String::as_str).collect();
                    match (s.as_slice(), value.as_str()) {
                        (["pages", _, "pieces", _, "image"], Some(image))
                            if !pack.members.contains_key(image) =>
                        {
                            errors.push(LinkError::NoSuchImage {
                                field,
                                image: image.to_string(),
                            });
                            continue;
                        }
                        (["pages", _, "pieces", _, "kinds", _], Some(kind))
                            if !index.kinds.contains_key(kind) =>
                        {
                            errors.push(LinkError::NoSuchKind {
                                member: LAYOUT.into(),
                                record: String::new(),
                                field,
                                kind: kind.to_string(),
                            });
                            continue;
                        }
                        _ => {}
                    }
                    check_node(&index, LAYOUT, "", &field, value, &mut errors);
                }
            }
        }
    }

    if let Some(bytes) = pack.members.get(FORM_MAP) {
        match serde_json::from_slice::<serde_json::Value>(bytes) {
            Err(e) => errors.push(LinkError::FormMap {
                field: String::new(),
                message: format!("it is not JSON ({e})"),
            }),
            Ok(form_map) => {
                let schema = compile_schemas(SCHEMAS)
                    .remove(FORM_SCHEMA)
                    .expect("the form schema");
                for e in schema.iter_errors(&form_map) {
                    errors.push(LinkError::FormMap {
                        field: e
                            .instance_path()
                            .as_str()
                            .trim_start_matches('/')
                            .to_string(),
                        message: e.to_string(),
                    });
                }
                let form = pack
                    .members
                    .get(FORM)
                    .map(|f| form_fields(f))
                    .unwrap_or_default();
                let rows = index.row_ids();
                // Each widget a map entry fills, (field, index), to the first entry that fills it.
                let mut filled = BTreeMap::new();
                let entries = form_map.get("fields").and_then(|f| f.as_object());
                for (name, target) in entries.into_iter().flatten() {
                    let segs = ["fields", name.as_str()];
                    match form.get(name) {
                        None => errors.push(LinkError::FormNoSuchField {
                            field: pointer_text(&segs.map(String::from)),
                        }),
                        Some(field) => {
                            let all = (0..field.widgets.len()).map(|w| (name.clone(), w));
                            claim(&mut filled, all, &pointer_text(&segs.map(String::from)));
                        }
                    }
                    form_targets(&index, &rows, target, &segs, &mut errors);
                }
                let list = |key: &str| {
                    form_map
                        .get(key)
                        .and_then(|l| l.as_array())
                        .into_iter()
                        .flatten()
                        .enumerate()
                };
                for (i, entry) in list("widgets") {
                    let at = format!("widgets/{i}");
                    // A shape the schema refuses (no field, no index) is FormMap only.
                    let (Some(name), Some(w)) = (
                        entry.get("field").and_then(|f| f.as_str()),
                        entry.get("widget").and_then(|w| w.as_u64()),
                    ) else {
                        continue;
                    };
                    match form.get(name) {
                        None => errors.push(LinkError::FormNoSuchField {
                            field: format!("{at}/field"),
                        }),
                        Some(field) if field.kind != FieldKind::Text => {
                            errors.push(LinkError::FormFieldKind {
                                field: at.clone(),
                                reason: format!(
                                    "the form field {name} is {}, and a widgets entry fills a text field",
                                    kind_words(field.kind)
                                ),
                            })
                        }
                        Some(field) if w >= field.widgets.len() as u64 => {
                            errors.push(LinkError::FormNoSuchWidget {
                                field: format!("{at}/widget"),
                                name: name.to_string(),
                                widget: w,
                                widgets: field.widgets.len(),
                            })
                        }
                        Some(_) => {
                            let one = [(name.to_string(), w as usize)];
                            if let Some(first) = claim(&mut filled, one, &at) {
                                errors.push(LinkError::FormWidgetTwice { field: at.clone(), first });
                            }
                        }
                    }
                    if let Some(fill) = entry.get("fill") {
                        form_targets(
                            &index,
                            &rows,
                            fill,
                            &["widgets", &i.to_string(), "fill"],
                            &mut errors,
                        );
                    }
                }
                for (g, group) in list("groups") {
                    let boxes = group.get("boxes").and_then(|b| b.as_array());
                    for (b, bx) in boxes.into_iter().flatten().enumerate() {
                        let at = format!("groups/{g}/boxes/{b}");
                        let Some(name) = bx.get("field").and_then(|f| f.as_str()) else {
                            continue;
                        };
                        let widget = bx.get("widget").and_then(|w| w.as_u64());
                        let Some(field) = form.get(name) else {
                            errors.push(LinkError::FormNoSuchField {
                                field: format!("{at}/field"),
                            });
                            continue;
                        };
                        let kind = |reason: String| LinkError::FormFieldKind {
                            field: at.clone(),
                            reason,
                        };
                        if field.kind != FieldKind::CheckBox {
                            errors.push(kind(format!(
                                "the form field {name} is {}, and a group box is a check box",
                                kind_words(field.kind)
                            )));
                            continue;
                        }
                        let covered: Vec<usize> = match widget {
                            Some(w) if w >= field.widgets.len() as u64 => {
                                errors.push(LinkError::FormNoSuchWidget {
                                    field: format!("{at}/widget"),
                                    name: name.to_string(),
                                    widget: w,
                                    widgets: field.widgets.len(),
                                });
                                continue;
                            }
                            Some(w) => vec![w as usize],
                            None => (0..field.widgets.len()).collect(),
                        };
                        if covered.is_empty()
                            || covered
                                .iter()
                                .any(|&w| field.widgets[w].on_states.len() != 1)
                        {
                            errors.push(kind(format!(
                                "the check box {name} has a widget with no single on state in its appearance, so it cannot be set on"
                            )));
                            continue;
                        }
                        let these = covered.into_iter().map(|w| (name.to_string(), w));
                        if let Some(first) = claim(&mut filled, these, &at) {
                            errors.push(LinkError::FormWidgetTwice {
                                field: at.clone(),
                                first,
                            });
                        }
                    }
                    if let Some(fill) = group.get("fill") {
                        form_targets(
                            &index,
                            &rows,
                            fill,
                            &["groups", &g.to_string(), "fill"],
                            &mut errors,
                        );
                    }
                }
                let pages = pack.members.get(FORM).map(|f| form_pages(f)).unwrap_or_default();
                for (i, entry) in list("marks") {
                    let at = format!("marks/{i}");
                    if let Some(spots) = mark_spots(entry) {
                        let place = |field: String, reason: String| LinkError::FormMarkPlace { field, reason };
                        match usize::try_from(spots.page).ok().and_then(|p| pages.get(p.checked_sub(1)?)) {
                            None => errors.push(place(
                                format!("{at}/page"),
                                format!("the sheet form has {} page(s), so no page {}", pages.len(), spots.page),
                            )),
                            Some(&[x0, y0, x1, y1]) => {
                                let r = spots.size / 2.0;
                                let (first, last) = (spots.centres[0], spots.centres[spots.centres.len() - 1]);
                                if first.0 - r < x0 || last.0 + r > x1 || first.1 - r < y0 || first.1 + r > y1 {
                                    errors.push(place(
                                        at.clone(),
                                        format!(
                                            "the marks reach from {}, {} to {}, {}, off page {} ({x0} {y0} {x1} {y1})",
                                            first.0 - r, first.1 - r, last.0 + r, last.1 + r, spots.page
                                        ),
                                    ));
                                }
                            }
                        }
                    }
                    if let Some(fill) = entry.get("fill") {
                        form_targets(&index, &rows, fill, &["marks", &i.to_string(), "fill"], &mut errors);
                    }
                }
                let mut all = Vec::new();
                nodes(&form_map, &mut Vec::new(), &mut all);
                for (segs, value) in &all {
                    // A track target that names nothing is FormNoSuchTarget above, not a second error.
                    let fill_track = match segs.as_slice() {
                        [f, _, t] => f == "fields" && t == "track",
                        [_, _, fill, t] => fill == "fill" && t == "track",
                        _ => false,
                    };
                    if fill_track {
                        continue;
                    }
                    check_node(
                        &index,
                        FORM_MAP,
                        "",
                        &pointer_text(segs),
                        value,
                        &mut errors,
                    );
                }
            }
        }
    }

    if let Some(manifest) = pack
        .members
        .get(MANIFEST)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
    {
        let mut all = Vec::new();
        nodes(&manifest, &mut Vec::new(), &mut all);
        for (segs, value) in &all {
            check_node(
                &index,
                MANIFEST,
                "",
                &pointer_text(segs),
                value,
                &mut errors,
            );
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// The checks every node gets wherever it stands: a pointer resolves, a `{kind}`
/// set names a kind with records, a string is neither a web address nor a file path.
/// Marks each widget of `widgets` filled by the map entry `at`, unless one is filled already:
/// then nothing is marked and the entry that filled it first is returned.
fn claim(
    filled: &mut BTreeMap<(String, usize), String>,
    widgets: impl IntoIterator<Item = (String, usize)>,
    at: &str,
) -> Option<String> {
    let widgets: Vec<_> = widgets.into_iter().collect();
    if let Some(first) = widgets.iter().find_map(|w| filled.get(w)) {
        return Some(first.clone());
    }
    filled.extend(widgets.into_iter().map(|w| (w, at.to_string())));
    None
}

fn kind_words(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Text => "a text field",
        FieldKind::CheckBox => "a check box",
        FieldKind::Other => "neither a text field nor a check box",
    }
}

/// The targets of one field map fill (`row`, `track`, `kinds`, at `segs`) are in the pack.
fn form_targets(
    index: &Index,
    rows: &std::collections::BTreeSet<String>,
    target: &serde_json::Value,
    segs: &[&str],
    errors: &mut Vec<LinkError>,
) {
    let at = |rest: &[&str]| {
        let all: Vec<String> = segs.iter().chain(rest).map(|s| s.to_string()).collect();
        pointer_text(&all)
    };
    let mut missing =
        |field: String, target: String| errors.push(LinkError::FormNoSuchTarget { field, target });
    if let Some(row) = target.get("row").and_then(|r| r.as_str())
        && !rows.contains(row)
        && !is_url(row)
        && !is_file_path(row)
    {
        missing(at(&["row"]), format!("row {row}"));
    }
    if let Some(track) = target.get("track").and_then(|t| str_of(t, "name"))
        && !index.records.contains_key(&("track", track))
    {
        missing(at(&["track"]), format!("track {track}"));
    }
    let kinds = target.get("kinds").and_then(|k| k.as_array());
    for (i, kind) in kinds.into_iter().flatten().enumerate() {
        if let Some(kind) = kind.as_str()
            && !index.kinds.contains_key(kind)
        {
            missing(at(&["kinds", &i.to_string()]), format!("kind {kind}"));
        }
    }
}

fn check_node(
    index: &Index,
    member: &str,
    record: &str,
    field: &str,
    value: &serde_json::Value,
    errors: &mut Vec<LinkError>,
) {
    let (member, record, field) = (member.to_string(), record.to_string(), field.to_string());
    if let Some(text) = value.as_str() {
        if is_url(text) {
            errors.push(LinkError::Url {
                member,
                record,
                field,
            });
        } else if is_file_path(text) {
            errors.push(LinkError::FilePath {
                member,
                record,
                field,
            });
        }
    } else if let Some((kind, name, unresolved)) = as_pointer(value) {
        if !unresolved && !index.records.contains_key(&(kind, name)) {
            errors.push(LinkError::NoSuchRecord {
                member,
                record,
                field,
                kind: kind.to_string(),
                name: name.to_string(),
            });
        }
    } else if let Some(kind) = as_kind_set(value)
        && !index.kinds.contains_key(kind)
    {
        errors.push(LinkError::NoSuchKind {
            member,
            record,
            field,
            kind: kind.to_string(),
        });
    }
}

/// No absolute path, no parent step, no Windows separator or drive.
fn is_safe_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path.split('/').all(|step| step != "..")
}

fn is_data_name(path: &str) -> bool {
    path == SHA_LIST
        || path == FORM
        || matches!(extension(path).as_str(), "json" | "png" | "jpg" | "jpeg")
}

fn extension(path: &str) -> String {
    path.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}

/// What `check` found: one line per error, each
/// `<member>:<record>:<field>: <what is wrong>. Fix: <how>` (technical-design §4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub lines: Vec<String>,
}

impl Report {
    /// The pack passed every check.
    pub fn is_ok(&self) -> bool {
        self.lines.is_empty()
    }
}

/// Runs the manifest, record and link checks over a pack that passed `read` and
/// reports every error of all three, not the first. The records are counted
/// against the manifest whenever it is a JSON object, even one with errors.
pub fn check(pack: &Pack) -> Report {
    let mut lines = Vec::new();
    let manifest = match check_manifest(pack) {
        Ok(m) => Some(m),
        Err(errors) => {
            lines.extend(errors.iter().map(ToString::to_string));
            pack.members
                .get(MANIFEST)
                .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
                .filter(serde_json::Value::is_object)
        }
    };
    if let Some(manifest) = manifest
        && let Err(errors) = check_records(pack, &manifest)
    {
        lines.extend(errors.iter().map(ToString::to_string));
    }
    if let Err(errors) = check_links(pack) {
        lines.extend(errors.iter().map(ToString::to_string));
    }
    Report { lines }
}

/// Builds a `.codexpack` from a source folder the way a pack repo's build does: every
/// file beneath it by its `/` path, in sorted order, with a fresh SHA list (a source
/// `SHA256SUMS` is replaced), as a gzip USTAR tar with mtime 0 and mode 644, so the
/// same folder gives the same bytes. Non-data files go in too, so `read` names them.
pub fn build(dir: &std::path::Path) -> std::io::Result<Vec<u8>> {
    fn walk(
        root: &std::path::Path,
        dir: &std::path::Path,
        out: &mut BTreeMap<String, Vec<u8>>,
    ) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(root, &path, out)?;
            } else {
                let rel = path.strip_prefix(root).expect("a path beneath the root");
                let name = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                out.insert(name, std::fs::read(&path)?);
            }
        }
        Ok(())
    }
    let mut members = BTreeMap::new();
    walk(dir, dir, &mut members)?;
    members.remove(SHA_LIST);
    let list: String = members
        .iter()
        .map(|(name, data)| format!("{:x}  {name}\n", Sha256::digest(data)))
        .collect();
    members.insert(SHA_LIST.to_string(), list.into_bytes());

    let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut tar = tar::Builder::new(gz);
    for (name, data) in &members {
        let mut header = tar::Header::new_ustar();
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        header.set_mtime(0);
        tar.append_data(&mut header, name, data.as_slice())?;
    }
    tar.into_inner()?.finish()
}
