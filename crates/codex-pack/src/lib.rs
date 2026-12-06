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
