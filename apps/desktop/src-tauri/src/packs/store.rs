//! The pack store (decisions.md D-12, technical-design §7.1): one checked file per pack in the
//! app's data folder, `packs/<pack_id>.codexpack`, beside `<pack_id>.source.json` (where it came
//! from). A newer copy replaces the old one. Every stored pack is read and checked again each time
//! the store is listed, so a pack that fails (an app update with stricter rules, a damaged file) is
//! listed with its errors and is not offered.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::Manager;

use codex::campaign::folder;

const PACKS_DIR: &str = "packs";
const PACK_EXT: &str = "codexpack";
const SOURCE_SUFFIX: &str = ".source.json";

/// Where a stored pack came from (technical-design §7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    File,
    Github,
}

/// `<pack_id>.source.json`: `{kind, repo?, pulled_at, version}`; `pulled_at` is Unix seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackSource {
    pub kind: SourceKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    pub pulled_at: u64,
    pub version: String,
    /// Why the last check of a GitHub source failed; the stored pack is kept (D-11).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

/// One stored pack as the pack screen lists it. `errors` holds every checker line; a pack is
/// offered only when it has none.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredPack {
    pub pack_id: String,
    pub name: Option<String>,
    pub version: Option<String>,
    pub maker: Option<String>,
    pub license: Option<serde_json::Value>,
    pub source: Option<PackSource>,
    pub errors: Vec<String>,
    pub offered: bool,
}

fn packs_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(PACKS_DIR)
}

fn pack_path(app_data_dir: &Path, pack_id: &str) -> PathBuf {
    packs_dir(app_data_dir).join(format!("{pack_id}.{PACK_EXT}"))
}

fn source_path(app_data_dir: &Path, pack_id: &str) -> PathBuf {
    packs_dir(app_data_dir).join(format!("{pack_id}{SOURCE_SUFFIX}"))
}

/// The manifest's `pack_id` rule; a name that breaks it never reaches a path.
fn is_pack_id(id: &str) -> bool {
    let b = id.as_bytes();
    (1..=64).contains(&b.len())
        && b[0] != b'-'
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// Reads and checks pack bytes: every error of `read`, else every error of `check`.
fn check_bytes(bytes: &[u8]) -> Result<(codex_pack::Pack, serde_json::Value), Vec<String>> {
    let pack = codex_pack::read(bytes).map_err(|errors| errors.iter().map(ToString::to_string).collect::<Vec<_>>())?;
    let report = codex_pack::check(&pack);
    if !report.is_ok() {
        return Err(report.lines);
    }
    let manifest = codex_pack::check_manifest(&pack).map_err(|errors| errors.iter().map(ToString::to_string).collect::<Vec<_>>())?;
    Ok((pack, manifest))
}

fn text(manifest: &serde_json::Value, field: &str) -> Option<String> {
    manifest.get(field).and_then(serde_json::Value::as_str).map(str::to_string)
}

/// Checks the pack and, only when it passes, stores it as `packs/<pack_id>.codexpack` with its
/// source record, replacing any older copy (D-12: newest only). A failing pack stores nothing and
/// returns every error.
pub fn store(app_data_dir: &Path, bytes: &[u8], kind: SourceKind, repo: Option<&str>) -> Result<StoredPack, Vec<String>> {
    let (_, manifest) = check_bytes(bytes)?;
    let pack_id = text(&manifest, "pack_id").filter(|id| is_pack_id(id)).ok_or_else(|| vec!["MANIFEST.json::pack_id: not a pack id. Fix: follow docs/packs/schema/manifest.schema.json.".to_string()])?;
    let pulled_at = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let source = PackSource {
        kind,
        repo: repo.map(str::to_string),
        pulled_at,
        version: text(&manifest, "version").unwrap_or_default(),
        last_error: None,
    };
    let dir = packs_dir(app_data_dir);
    fs::create_dir_all(&dir).map_err(|err| vec![format!("{}: {err}", dir.display())])?;
    let source_json = serde_json::to_vec_pretty(&source).map_err(|err| vec![err.to_string()])?;
    folder::write_atomic(&pack_path(app_data_dir, &pack_id), bytes).map_err(|err| vec![err.message])?;
    folder::write_atomic(&source_path(app_data_dir, &pack_id), &source_json).map_err(|err| vec![err.message])?;
    Ok(describe(pack_id, Some(&manifest), Some(source), Vec::new()))
}

fn describe(pack_id: String, manifest: Option<&serde_json::Value>, source: Option<PackSource>, errors: Vec<String>) -> StoredPack {
    let field = |name: &str| manifest.and_then(|m| text(m, name));
    StoredPack {
        name: field("name"),
        version: field("version"),
        maker: field("maker"),
        license: manifest.and_then(|m| m.get("license")).cloned(),
        source,
        offered: errors.is_empty(),
        errors,
        pack_id,
    }
}

/// Reads and checks one stored pack. A pack whose manifest still parses keeps its name, version,
/// maker and licence in the listing even when it fails.
fn inspect(app_data_dir: &Path, pack_id: &str) -> StoredPack {
    let source = fs::read(source_path(app_data_dir, pack_id))
        .ok()
        .and_then(|b| serde_json::from_slice::<PackSource>(&b).ok());
    let path = pack_path(app_data_dir, pack_id);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(err) => return describe(pack_id.to_string(), None, source, vec![format!("{}: {err}", path.display())]),
    };
    let manifest = codex_pack::read(&bytes)
        .ok()
        .and_then(|pack| pack.members.get(codex_pack::MANIFEST).and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok()))
        .filter(serde_json::Value::is_object);
    let mut errors = check_bytes(&bytes).err().unwrap_or_default();
    if let Some(id) = manifest.as_ref().and_then(|m| text(m, "pack_id")) {
        if id != pack_id {
            errors.push(format!("{}: holds the pack `{id}`, not `{pack_id}`. Fix: add the pack again.", path.display()));
        }
    }
    describe(pack_id.to_string(), manifest.as_ref(), source, errors)
}

/// Every stored pack, sorted by pack id, each read and checked now. No store folder lists nothing.
pub fn list(app_data_dir: &Path) -> Result<Vec<StoredPack>, String> {
    let dir = packs_dir(app_data_dir);
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("{}: {err}", dir.display())),
    };
    let mut ids: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let path = e.path();
            (path.extension().and_then(|x| x.to_str()) == Some(PACK_EXT))
                .then(|| path.file_stem().and_then(|s| s.to_str()).map(str::to_string))
                .flatten()
        })
        .collect();
    ids.sort();
    Ok(ids.iter().map(|id| inspect(app_data_dir, id)).collect())
}

/// Records why the last check of `pack_id`'s source failed (`None` clears it); the pack is kept.
pub fn record_check(app_data_dir: &Path, pack_id: &str, error: Option<&str>) -> Result<(), String> {
    let path = source_path(app_data_dir, pack_id);
    let bytes = fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    let mut source: PackSource = serde_json::from_slice(&bytes).map_err(|err| format!("{}: {err}", path.display()))?;
    source.last_error = error.map(str::to_string);
    let json = serde_json::to_vec_pretty(&source).map_err(|err| err.to_string())?;
    folder::write_atomic(&path, &json).map_err(|err| err.message)
}

/// Loads a stored pack that passes the checker; a pack that fails is refused with its errors.
// Its first non-test caller is the pack adapter (E6.1).
#[cfg_attr(not(test), allow(dead_code))]
pub fn load(app_data_dir: &Path, pack_id: &str) -> Result<codex_pack::Pack, Vec<String>> {
    if !is_pack_id(pack_id) {
        return Err(vec![format!("`{pack_id}` is not a pack id.")]);
    }
    let path = pack_path(app_data_dir, pack_id);
    let bytes = fs::read(&path).map_err(|err| vec![format!("{}: {err}", path.display())])?;
    check_bytes(&bytes).map(|(pack, _)| pack)
}

/// Removes a stored pack and its source record; a pack that is already gone is not an error.
pub fn remove(app_data_dir: &Path, pack_id: &str) -> Result<(), String> {
    if !is_pack_id(pack_id) {
        return Err(format!("`{pack_id}` is not a pack id."));
    }
    for path in [pack_path(app_data_dir, pack_id), source_path(app_data_dir, pack_id)] {
        match fs::remove_file(&path) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(format!("{}: {err}", path.display())),
            _ => {}
        }
    }
    Ok(())
}

/// The pack screen's "remove" (technical-design §7.5).
#[tauri::command]
pub fn remove_pack(app: tauri::AppHandle, pack_id: String) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|err| format!("could not resolve app data directory: {err}"))?;
    remove(&dir, &pack_id)
}

/// The pack screen's list (technical-design §7.5): every stored pack, checked at this call.
#[tauri::command]
pub fn list_packs(app: tauri::AppHandle) -> Result<Vec<StoredPack>, String> {
    let dir = app.path().app_data_dir().map_err(|err| format!("could not resolve app data directory: {err}"))?;
    list(&dir)
}

/// Upload one file (technical-design §7.2): reads the `.codexpack` the file dialog picked, checks
/// it and stores it as a `file` source. A file that fails stores nothing and returns every error.
pub fn upload_pack_impl(app_data_dir: &Path, path: &Path) -> Result<StoredPack, Vec<String>> {
    let bytes = fs::read(path).map_err(|err| vec![format!("{}: {err}", path.display())])?;
    store(app_data_dir, &bytes, SourceKind::File, None)
}

#[tauri::command]
pub fn upload_pack(app: tauri::AppHandle, path: String) -> Result<StoredPack, Vec<String>> {
    let dir = app.path().app_data_dir().map_err(|err| vec![format!("could not resolve app data directory: {err}")])?;
    upload_pack_impl(&dir, Path::new(&path))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn example_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/packs/example")
    }

    pub(crate) fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codex-pack-store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    pub(crate) fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let path = entry.unwrap().path();
            let target = to.join(path.file_name().unwrap());
            if path.is_dir() {
                copy_tree(&path, &target);
            } else {
                fs::copy(&path, &target).unwrap();
            }
        }
    }

    /// The example pack with its maker blanked: it reads, but the checker refuses it.
    fn bad_pack_bytes(work: &Path) -> Vec<u8> {
        let src = work.join("bad-src");
        copy_tree(&example_dir(), &src);
        let manifest_path = src.join("MANIFEST.json");
        let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
        manifest["maker"] = serde_json::Value::String(String::new());
        fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        codex_pack::build(&src).unwrap()
    }

    #[test]
    fn stored_good_pack_lists_and_is_offered() {
        let app = scratch("good");
        let bytes = codex_pack::build(&example_dir()).unwrap();
        let stored = store(&app, &bytes, SourceKind::File, None).expect("the example pack passes");
        assert!(pack_path(&app, &stored.pack_id).is_file());
        assert!(source_path(&app, &stored.pack_id).is_file());

        let listed = list(&app).unwrap();
        assert_eq!(listed.len(), 1);
        let pack = &listed[0];
        assert_eq!(pack.pack_id, "lantern-road");
        assert_eq!(pack.name.as_deref(), Some("Lantern Road"));
        assert_eq!(pack.version.as_deref(), Some("0.1.0"));
        assert_eq!(pack.maker.as_deref(), Some("Example Maker"));
        assert!(pack.license.is_some());
        assert_eq!(pack.source.as_ref().map(|s| (s.kind, s.version.as_str())), Some((SourceKind::File, "0.1.0")));
        assert!(pack.errors.is_empty(), "{:?}", pack.errors);
        assert!(pack.offered);
        assert!(load(&app, "lantern-road").is_ok());
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn stored_bad_pack_lists_with_its_errors_and_is_not_offered() {
        let app = scratch("bad");
        let bytes = bad_pack_bytes(&app);
        // A file in the store that no longer passes (a stricter app, a damaged copy).
        fs::create_dir_all(packs_dir(&app)).unwrap();
        fs::write(pack_path(&app, "lantern-road"), &bytes).unwrap();

        let listed = list(&app).unwrap();
        assert_eq!(listed.len(), 1);
        let pack = &listed[0];
        assert_eq!(pack.pack_id, "lantern-road");
        assert_eq!(pack.name.as_deref(), Some("Lantern Road"));
        assert!(!pack.offered);
        assert!(pack.errors.iter().any(|e| e.starts_with("MANIFEST.json::maker:")), "{:?}", pack.errors);
        assert!(load(&app, "lantern-road").is_err());
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn unreadable_stored_pack_lists_with_its_errors() {
        let app = scratch("junk");
        fs::create_dir_all(packs_dir(&app)).unwrap();
        fs::write(pack_path(&app, "junk"), b"not a pack").unwrap();
        let listed = list(&app).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].pack_id, "junk");
        assert_eq!(listed[0].name, None);
        assert!(!listed[0].offered);
        assert!(!listed[0].errors.is_empty());
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn bad_pack_is_not_stored_and_returns_every_error() {
        let app = scratch("refuse");
        let bytes = bad_pack_bytes(&app);
        let errors = store(&app, &bytes, SourceKind::File, None).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("MANIFEST.json::maker:")), "{errors:?}");
        assert_eq!(list(&app).unwrap(), Vec::new());
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn newer_pack_replaces_the_stored_one() {
        let app = scratch("replace");
        let src = app.join("src");
        copy_tree(&example_dir(), &src);
        store(&app, &codex_pack::build(&src).unwrap(), SourceKind::File, None).unwrap();
        let manifest_path = src.join("MANIFEST.json");
        let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
        manifest["version"] = serde_json::Value::String("0.2.0".into());
        fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        store(&app, &codex_pack::build(&src).unwrap(), SourceKind::Github, Some("owner/repo")).unwrap();

        let listed = list(&app).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].version.as_deref(), Some("0.2.0"));
        let source = listed[0].source.as_ref().unwrap();
        assert_eq!((source.kind, source.repo.as_deref()), (SourceKind::Github, Some("owner/repo")));
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn uploaded_example_pack_is_stored_and_offered() {
        let app = scratch("upload-good");
        let file = app.join("picked.codexpack");
        fs::write(&file, codex_pack::build(&example_dir()).unwrap()).unwrap();
        let stored = upload_pack_impl(&app, &file).expect("the example pack passes");
        assert_eq!(stored.pack_id, "lantern-road");
        let listed = list(&app).unwrap();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].offered, "{:?}", listed[0].errors);
        assert_eq!(listed[0].source.as_ref().map(|s| (s.kind, s.repo.clone())), Some((SourceKind::File, None)));
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn uploaded_bad_file_stores_nothing_and_returns_every_error() {
        let app = scratch("upload-bad");
        // Two planted errors: both must come back, not only the first.
        let src = app.join("bad-src");
        copy_tree(&example_dir(), &src);
        let manifest_path = src.join("MANIFEST.json");
        let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
        manifest["maker"] = serde_json::Value::String(String::new());
        manifest["name"] = serde_json::Value::String(String::new());
        fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        let file = app.join("picked.codexpack");
        fs::write(&file, codex_pack::build(&src).unwrap()).unwrap();

        let errors = upload_pack_impl(&app, &file).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("MANIFEST.json::maker:")), "{errors:?}");
        assert!(errors.iter().any(|e| e.starts_with("MANIFEST.json::name:")), "{errors:?}");
        assert!(!packs_dir(&app).exists(), "a bad file stores nothing");

        let missing = upload_pack_impl(&app, &app.join("absent.codexpack")).unwrap_err();
        assert_eq!(missing.len(), 1, "{missing:?}");
        assert!(!packs_dir(&app).exists());
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn source_record_written_before_pull_errors_still_loads() {
        // A `<pack_id>.source.json` as E5.1 wrote it, before the GitHub check recorded its failures.
        let old = br#"{"kind":"github","repo":"owner/repo","pulledAt":1765000000,"version":"0.1.0"}"#;
        let source: PackSource = serde_json::from_slice(old).expect("the old source record loads");
        assert_eq!((source.kind, source.version.as_str(), source.last_error.as_deref()), (SourceKind::Github, "0.1.0", None));
        assert_eq!(serde_json::to_vec(&source).unwrap(), old.to_vec(), "a record with no failure is written as before");
    }

    #[test]
    fn removed_pack_leaves_the_store_and_the_list() {
        let app = scratch("remove");
        store(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        remove(&app, "lantern-road").unwrap();
        assert!(!pack_path(&app, "lantern-road").exists());
        assert!(!source_path(&app, "lantern-road").exists());
        assert_eq!(list(&app).unwrap(), Vec::new());
        assert!(remove(&app, "lantern-road").is_ok(), "removing a pack that is gone is not an error");
        assert!(remove(&app, "../escape").is_err());
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn pack_whose_source_record_is_lost_or_broken_is_still_listed_and_offered() {
        let app = scratch("lost-source");
        store(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        for record in [Some(&b"{not json"[..]), None] {
            match record {
                Some(bytes) => fs::write(source_path(&app, "lantern-road"), bytes).unwrap(),
                None => fs::remove_file(source_path(&app, "lantern-road")).unwrap(),
            }
            let listed = list(&app).unwrap();
            assert_eq!(listed.len(), 1);
            assert_eq!((listed[0].source.as_ref(), listed[0].offered, listed[0].errors.len()), (None, true, 0));
            remove(&app, "lantern-road").unwrap();
            store(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        }
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn load_refuses_a_name_that_is_not_a_pack_id() {
        let app = scratch("traverse");
        assert!(load(&app, "../escape").is_err());
        assert!(load(&app, "").is_err());
        fs::remove_dir_all(&app).unwrap();
    }
}
