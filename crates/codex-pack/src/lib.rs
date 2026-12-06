//! The rule-pack checker. A pack is data only: `read` opens a `.codexpack`
//! (gzip tar, decisions.md D-3) and refuses any member that is not JSON, PNG,
//! JPEG or the SHA list, any unsafe path or link, and anything over the
//! limits (technical-requirements R-1, decisions.md D-16).

use std::collections::BTreeMap;
use std::io::Read;

use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use tar::{Archive, EntryType};

/// D-16: the pack file, and also everything it unpacks to (so a small file
/// cannot inflate past the limit).
pub const MAX_PACK_BYTES: u64 = 50 * 1024 * 1024;
/// D-16: each image member.
pub const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;
/// The member holding `<sha256 hex>  <member>` per line, as `sha256sum` writes it.
pub const SHA_LIST: &str = "SHA256SUMS";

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
    PackTooLarge { bytes: u64 },
    UnpackedTooLarge,
    NotGzipTar(String),
    UnsafePath { member: String },
    Link { member: String },
    NotData { member: String },
    DuplicateMember { member: String },
    ImageTooLarge { member: String, bytes: u64 },
    ImageBytesNotItsType { member: String },
    ShaListMissing,
    ShaListMalformed { line: usize },
    ShaNotListed { member: String },
    ShaListedButAbsent { member: String },
    ShaMismatch { member: String },
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mb = MAX_PACK_BYTES / (1024 * 1024);
        let image_mb = MAX_IMAGE_BYTES / (1024 * 1024);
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
                "{member}::: it is not JSON, PNG or JPEG. Fix: a pack is data only; remove it."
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
        }
    }
}

/// Reads a `.codexpack` and runs the safety checks; the whole pack is refused on any error.
pub fn read(bytes: &[u8]) -> Result<Pack, Vec<ReadError>> {
    if bytes.len() as u64 > MAX_PACK_BYTES {
        return Err(vec![ReadError::PackTooLarge {
            bytes: bytes.len() as u64,
        }]);
    }
    // One byte past the limit is enough to know it is over.
    let mut stream = GzDecoder::new(bytes).take(MAX_PACK_BYTES + 1);
    let mut tarball = Vec::new();
    if let Err(e) = stream.read_to_end(&mut tarball) {
        return Err(vec![ReadError::NotGzipTar(e.to_string())]);
    }
    if tarball.len() as u64 > MAX_PACK_BYTES {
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
        if data.len() as u64 > MAX_IMAGE_BYTES {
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
pub const RULES_VERSION: (u64, u64) = (1, 0);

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

/// A whole string the app would open as a web address.
fn is_url(s: &str) -> bool {
    let s = s.trim().to_ascii_lowercase();
    [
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
/// item's slot, the layout (its schema, pointers, image and kinds), and that no
/// string in a kind file, the layout or the manifest is a web address or a file path.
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
        for (i, record) in records.iter().enumerate() {
            let label = str_of(record, "name").map_or_else(|| format!("#{i}"), str::to_string);
            let mut all = Vec::new();
            nodes(record, &mut Vec::new(), &mut all);
            for (segs, value) in &all {
                let field = pointer_text(segs);
                check_node(&index, member, &label, &field, value, &mut errors);
                let s: Vec<&str> = segs.iter().map(String::as_str).collect();
                let Some(text) = value.as_str() else { continue };
                let formula = matches!(
                    (kind.as_str(), s.as_slice()),
                    ("derived_value", ["formula"])
                ) || matches!(s.as_slice(), ["by_choice", "formulas", _])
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
                let names = if formula {
                    formula_names(text)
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
    path == SHA_LIST || matches!(extension(path).as_str(), "json" | "png" | "jpg" | "jpeg")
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
