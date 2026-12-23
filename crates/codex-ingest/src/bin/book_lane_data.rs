//! The Rust part of the lane tool (`scripts/book_lane.py run` calls it; STC-50 workflow-instruction.md 4.1):
//! the one-book steps of `enrich_member_typing` and `gen_settled_corpus`, on one book folder.
//!
//! ```text
//! book_lane_data --repo <root> --book <id> --pcgen-path <path> --out <repo>/data/corpus/<id>
//! ```
//!
//! Every path is an argument: nothing is read through the compile-time repo root, so one prebuilt copy serves
//! every lane tree. Writes only under `--out`: `data.member_types` on its ability records, and its
//! `_settled/<kind>.json` bundles. Reads the other books' records under `<repo>/data/corpus` (the member typing
//! scope) and the oracle (`PCGEN_CORPUS_ROOT`, `PCGEN_REPO_DIR`). The per-kind generators keyed by compiled
//! per-book tables (spells, feats, equipment, class features) are not here: the batch join runs them.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use codex_ingest::pcgen_import::corpus_settled_bundle::bundles_for_book;
use codex_ingest::pcgen_import::member_typing::{record_identity, screen_member_tags, with_member_types, MemberTyping, ABILITY_KINDS};
use serde_json::Value;

fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            json_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
            out.push(path);
        }
    }
}

fn arg(args: &[String], name: &str) -> String {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| {
        eprintln!("usage: book_lane_data --repo <root> --book <id> --pcgen-path <path> --out <dir>; {name} missing");
        std::process::exit(2)
    })
}

fn env_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(std::env::var(name).unwrap_or_else(|_| {
        eprintln!("{name} unset: eval \"$(bash scripts/fetch-pcgen-oracle.sh --quiet)\"");
        std::process::exit(2)
    }));
    if !dir.is_dir() {
        eprintln!("{name}={} is not a directory", dir.display());
        std::process::exit(2);
    }
    dir
}

/// The PCGen root a record cites: its file's directory, at most four segments deep (as `enrich_member_typing`).
fn source_root(doc: &Value) -> Option<String> {
    let src = doc.get("source")?.get("path")?.as_str()?;
    let dir: Vec<&str> = src.split('/').collect();
    let dir = &dir[..dir.len().saturating_sub(1)];
    (!dir.is_empty()).then(|| dir[..dir.len().min(4)].join("/"))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let repo = PathBuf::from(arg(&args, "--repo"));
    let book = arg(&args, "--book");
    let pcgen_path = arg(&args, "--pcgen-path");
    let out = PathBuf::from(arg(&args, "--out"));
    if !out.is_dir() || out.file_name().and_then(|n| n.to_str()) != Some(book.as_str()) {
        eprintln!("--out {} is not a folder named {book}", out.display());
        std::process::exit(2);
    }
    let oracle_data = env_dir("PCGEN_CORPUS_ROOT");
    let game_mode = env_dir("PCGEN_REPO_DIR").join("system/gameModes/Pathfinder");

    // Member typing: the scope is every held book plus this one (read only); the writes are this book's records.
    let mut roots = BTreeSet::new();
    roots.insert(pcgen_path.split('/').take(4).collect::<Vec<_>>().join("/"));
    let mut others = Vec::new();
    json_files(&repo.join("data/corpus"), &mut others);
    for path in &others {
        if let Some(r) = fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).as_ref().and_then(source_root) {
            roots.insert(r);
        }
    }
    let mut mine = Vec::new();
    json_files(&out, &mut mine);
    mine.sort();
    let mut records = Vec::new();
    for path in mine {
        let kind = path.strip_prefix(&out).ok().and_then(|p| p.components().next()).and_then(|c| c.as_os_str().to_str()).unwrap_or_default().to_string();
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let Ok(doc) = serde_json::from_str::<Value>(&text) else { continue };
        if let Some(r) = source_root(&doc) {
            roots.insert(r);
        }
        if ABILITY_KINDS.contains(&kind.as_str()) {
            records.push((path, kind, text, doc));
        }
    }
    let mut category_files: Vec<PathBuf> = fs::read_dir(&game_mode).expect("game mode dir").flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|e| e.to_str()) == Some("lst")).collect();
    category_files.sort();
    let typing = MemberTyping::from_oracle(&oracle_data, &roots, &category_files).expect("read the oracle");
    let mut typed = 0usize;
    for (path, kind, text, doc) in &records {
        let Some((category, key, carried)) = record_identity(doc, kind) else { continue };
        let tags = screen_member_tags(typing.missing(&category, &key, &carried));
        let Some(new) = with_member_types(text, &tags) else {
            eprintln!("{}: no two-space `data` object to write into", path.display());
            std::process::exit(1);
        };
        if &new != text {
            typed += 1;
            fs::write(path, new).unwrap_or_else(|e| panic!("write {path:?}: {e}"));
        }
    }

    // The settled bundles of this book: `_settled/` beside its kind folders.
    let mut bundles = 0usize;
    for artifact in bundles_for_book(&out) {
        if !artifact.path.starts_with(&out) {
            eprintln!("refused: bundle path {} is outside --out", artifact.path.display());
            std::process::exit(1);
        }
        fs::create_dir_all(artifact.path.parent().unwrap()).expect("create _settled");
        fs::write(&artifact.path, &artifact.text).unwrap_or_else(|e| panic!("write {:?}: {e}", artifact.path));
        bundles += 1;
    }
    println!("book_lane_data {book}: {} ability record(s), {typed} member-typed now; {bundles} settled bundle(s)", records.len());
}
