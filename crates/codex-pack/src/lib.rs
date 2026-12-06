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
