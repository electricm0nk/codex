//! The Rust part of the lane tool (`scripts/book_lane.py run` calls it; STC-50 workflow-instruction.md 4.1):
//! the one-book steps of `enrich_member_typing` and `gen_settled_corpus`, on one book folder.
//!
//! ```text
//! book_lane_data --repo <root> --book <id> --pcgen-path <path> --out <repo>/data/corpus/<id> [--game-mode <folder>]
//! ```
//!
//! `--game-mode` names the folder under `system/gameModes/` whose ability categories the member typing reads
//! (default `Pathfinder`; system lane 35e passes `35e`). With a game mode other than `Pathfinder` the member typing
//! scope holds only the records of the same system folder (the first segment of `--pcgen-path`).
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

fn opt_arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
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

/// The PCGen data folders of the system lanes (`scripts/system_lane.py` `SYSTEMS`): a Pathfinder or Starfinder run
/// (the default `Pathfinder` game mode) never reads their records into its scope.
/// Small systems lane S2: the eight small systems are named at once (one build), each a system lane folder.
const SYSTEM_LANE_FOLDERS: &[&str] = &[
    "35e", "3e", "modern", "deadlands", "darwins_world_2", "sidewinder", "spycraft", "gaslight", "sagaborn_rpg",
    "5e", "fantasy_craft",
];

/// Whether the root of another held book's record is in the member-typing scope of a run: with the default
/// `Pathfinder` game mode every root but a system lane's; with a system lane's game mode none (the book's own record
/// roots are always in scope: a system book's records must not depend on which other books are on the branch).
fn in_scope(mode: &str, _system: &str, root: &str) -> bool {
    let top = root.split('/').next().unwrap_or_default();
    mode == "Pathfinder" && !SYSTEM_LANE_FOLDERS.contains(&top)
}

/// The member tags written for a book of `system` (the first segment of its PCGen path). A Pathfinder or Starfinder
/// book: every tag screened by the fixed Pathfinder term list (`screen_member_tags`). A system lane book (fix lane 5
/// F4, operator ruling R1: only PCGen's own flags hide a name): the tags as PCGen ships them, deduplicated in order.
fn member_tags_for(system: &str, tags: Vec<String>) -> Vec<String> {
    if !SYSTEM_LANE_FOLDERS.contains(&system) {
        return screen_member_tags(tags);
    }
    let mut out: Vec<String> = Vec::new();
    for tag in tags {
        if !out.iter().any(|have| have.eq_ignore_ascii_case(&tag)) {
            out.push(tag);
        }
    }
    out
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
    let mode = opt_arg(&args, "--game-mode").unwrap_or_else(|| "Pathfinder".to_string());
    let game_mode = env_dir("PCGEN_REPO_DIR").join("system/gameModes").join(&mode);
    if !game_mode.is_dir() {
        eprintln!("--game-mode {mode}: {} is not a directory", game_mode.display());
        std::process::exit(2);
    }
    let system = pcgen_path.split('/').next().unwrap_or_default().to_string();
    let in_scope = |root: &str| in_scope(&mode, &system, root);

    // Member typing: the scope is every held book plus this one (read only); the writes are this book's records.
    let mut roots = BTreeSet::new();
    roots.insert(pcgen_path.split('/').take(4).collect::<Vec<_>>().join("/"));
    let mut others = Vec::new();
    json_files(&repo.join("data/corpus"), &mut others);
    for path in &others {
        if let Some(r) = fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).as_ref().and_then(source_root) {
            if in_scope(&r) {
                roots.insert(r);
            }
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
        let tags = member_tags_for(&system, typing.missing(&category, &key, &carried));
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

#[cfg(test)]
mod tests {
    use super::{in_scope, member_tags_for};

    /// Fix lane 5 F4 (operator ruling R1): the fixed Pathfinder term list does not act on a system book's member tags
    /// (a tag is kept as PCGen ships it, deduplicated); a Pathfinder or Starfinder book keeps the screen.
    #[test]
    fn a_system_book_keeps_its_member_tags_and_pathfinder_keeps_the_screen() {
        let tags = || vec!["LamashtuTeratomaType".to_string(), "Stare".to_string(), "Stare".to_string()];
        assert_eq!(member_tags_for("35e", tags()), vec!["LamashtuTeratomaType".to_string(), "Stare".to_string()]);
        assert_eq!(member_tags_for("modern", tags()), vec!["LamashtuTeratomaType".to_string(), "Stare".to_string()]);
        for system in ["pathfinder", "starfinder"] {
            let screened = member_tags_for(system, tags());
            assert_eq!(screened.len(), 2, "{system}: {screened:?}");
            assert!(screened[0].starts_with("codex_named_unit_term_"), "{system}: {screened:?}");
        }
    }

    /// F8 (system lane 35e): a Pathfinder or Starfinder run never takes a 35e record of another book into its
    /// member-typing scope; a system run takes no other book's records at all (a book's records must not depend on
    /// which other books are on the branch: book 1 was typed by book 2's `.MOD` rows).
    #[test]
    fn a_pathfinder_scope_leaves_out_system_lane_folders() {
        assert!(in_scope("Pathfinder", "pathfinder", "pathfinder/paizo/roleplaying_game/core_rulebook"));
        assert!(in_scope("Pathfinder", "starfinder", "starfinder/paizo/core_rulebook"));
        assert!(!in_scope("Pathfinder", "pathfinder", "35e/wizards_of_the_coast/rsrd/basics"));
        assert!(!in_scope("35e", "35e", "35e/paradigm_concepts/arcanis/players_guide_to_arcanis"));
        assert!(!in_scope("35e", "35e", "pathfinder/paizo/roleplaying_game/core_rulebook"));
        // system lane modern B1: the 3e and modern folders are system lane folders too
        assert!(!in_scope("Pathfinder", "pathfinder", "3e/wizards_of_the_coast/srd/basics"));
        assert!(!in_scope("Pathfinder", "pathfinder", "modern/wizards_of_the_coast/msrd/basics"));
        assert!(!in_scope("Modern", "modern", "modern/rpg_objects/modern_dispatch/001_alternate_armors"));
        // small systems lane S2: every small system folder is a system lane folder
        for top in ["deadlands", "darwins_world_2", "sidewinder", "spycraft", "gaslight", "sagaborn_rpg", "5e",
                    "fantasy_craft"] {
            assert!(!in_scope("Pathfinder", "pathfinder", &format!("{top}/publisher/book")), "{top}");
        }
    }
}
