//! A pack's GitHub source (technical-design §7.3, D-11): the repo's latest release must carry exactly
//! one `.codexpack` asset; the app downloads it, checks it and stores it. Every GitHub source is
//! checked again at each start; any failure keeps the last pack pulled and records why.

use std::io::Read;
use std::path::Path;

use serde::Serialize;

use super::{key, store};

/// GitHub's API; tests point the pull at a local stand-in instead.
pub const GITHUB_API: &str = "https://api.github.com";

/// The text a 401 or 404 gives (technical-design §7.4).
pub const KEY_REFUSED: &str = "the key does not open this repo";

const PACK_SUFFIX: &str = ".codexpack";

/// The latest release of `repo`, sent with `key` when given. No error text carries the key.
pub fn latest_release_with(api_base: &str, repo: &str, key: Option<&str>) -> Result<serde_json::Value, String> {
    let body = get(&format!("{api_base}/repos/{repo}/releases/latest"), "application/vnd.github+json", repo, key)?;
    serde_json::from_slice(&body).map_err(|err| format!("GitHub's answer for {repo} is not a release ({err})"))
}

/// One GET to GitHub, with `key` when given, read up to the largest pack the checker takes.
fn get(url: &str, accept: &str, repo: &str, key: Option<&str>) -> Result<Vec<u8>, String> {
    let mut request = ureq::get(url).set("Accept", accept).set("User-Agent", "codex-desktop");
    if let Some(key) = key {
        // ureq drops this header on a redirect (the asset's download host), so the key goes only to GitHub.
        request = request.set("Authorization", &format!("Bearer {key}"));
    }
    match request.call() {
        Ok(response) => {
            let mut body = Vec::new();
            response
                .into_reader()
                .take(codex_pack::MAX_PACK_BYTES + 1)
                .read_to_end(&mut body)
                .map_err(|err| format!("could not read GitHub's answer for {repo} ({err})"))?;
            if body.len() as u64 > codex_pack::MAX_PACK_BYTES {
                return Err(format!("GitHub's answer for {repo} is larger than {} bytes", codex_pack::MAX_PACK_BYTES));
            }
            Ok(body)
        }
        Err(ureq::Error::Status(401 | 404, _)) => Err(KEY_REFUSED.to_string()),
        Err(ureq::Error::Status(status, _)) => Err(format!("GitHub answered {status} for {repo}")),
        Err(ureq::Error::Transport(err)) => Err(format!("could not reach GitHub ({})", err.kind())),
    }
}

/// What one pull did.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "outcome", content = "pack", rename_all = "camelCase")]
pub enum Pull {
    /// A pack newer than the stored one (or the first) was downloaded, checked and stored.
    Stored(store::StoredPack),
    /// The latest release is the version already stored; nothing was downloaded.
    Unchanged(store::StoredPack),
}

/// Pulls `repo`'s latest release into the store unless its version is the one stored. A release
/// without exactly one `.codexpack` asset, or whose pack fails the checker, stores nothing.
pub fn pull_with(app_data_dir: &Path, api_base: &str, repo: &str, key: Option<&str>) -> Result<Pull, String> {
    let release = latest_release_with(api_base, repo, key)?;
    let tag = release.get("tag_name").and_then(serde_json::Value::as_str).unwrap_or("");
    // shortcut: the tag is compared with the stored manifest version ("v" dropped); a tag that does
    // not name the version only costs a download at each start.
    let stored = store::list(app_data_dir)?
        .into_iter()
        .find(|p| p.offered && p.source.as_ref().and_then(|s| s.repo.as_deref()) == Some(repo));
    if let Some(pack) = stored.filter(|p| p.version.as_deref() == Some(tag.trim_start_matches('v'))) {
        return Ok(Pull::Unchanged(pack));
    }
    let assets: Vec<&serde_json::Value> = release
        .get("assets")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter(|a| a.get("name").and_then(serde_json::Value::as_str).is_some_and(|n| n.ends_with(PACK_SUFFIX)))
        .collect();
    let [asset] = assets[..] else {
        return Err(format!("the latest release of {repo} carries {} `{PACK_SUFFIX}` assets; it must carry exactly one", assets.len()));
    };
    let url = asset
        .get("url")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| format!("the `{PACK_SUFFIX}` asset of {repo}'s latest release has no download address"))?;
    let bytes = get(url, "application/octet-stream", repo, key)?;
    store::store(app_data_dir, &bytes, store::SourceKind::Github, Some(repo))
        .map(Pull::Stored)
        .map_err(|errors| format!("the pack in {repo}'s latest release fails the checker: {}", errors.join("; ")))
}

/// Pulls `repo` with the key the key store keeps for it, if any.
pub fn pull(app_data_dir: &Path, api_base: &str, repo: &str) -> Result<Pull, String> {
    // Where no key store answers, no key can have been stored, so the pull goes without one.
    let kept = key::read_key(repo).ok().flatten();
    pull_with(app_data_dir, api_base, repo, kept.as_deref())
}

/// Checks every stored GitHub source again (at each start): a newer passing pack replaces the
/// stored one; any failure keeps it and records why for the pack screen.
pub fn check_sources(app_data_dir: &Path, api_base: &str) {
    let Ok(packs) = store::list(app_data_dir) else { return };
    for pack in packs {
        let Some(repo) = pack.source.as_ref().filter(|s| s.kind == store::SourceKind::Github).and_then(|s| s.repo.clone()) else {
            continue;
        };
        let error = pull(app_data_dir, api_base, &repo).err();
        if let Err(err) = store::record_check(app_data_dir, &pack.pack_id, error.as_deref()) {
            eprintln!("Could not record the check of a pack source: {err}");
        }
    }
}

/// The pack screen's "add from GitHub" (technical-design §7.5): pulls `repo` with the key the key
/// store keeps for it (`save_pack_key` first, for a private repo).
#[tauri::command]
pub fn add_github_pack(app: tauri::AppHandle, repo: String) -> Result<Pull, String> {
    use tauri::Manager;
    let dir = app.path().app_data_dir().map_err(|err| format!("could not resolve app data directory: {err}"))?;
    pull(&dir, GITHUB_API, &repo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packs::store::{self, tests::{copy_tree, example_dir, scratch}};
    use std::collections::HashMap;
    use std::fs;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    const REPO: &str = "example-owner/example-pack";

    /// Each path's answer: status and body.
    type Routes = Arc<Mutex<HashMap<String, (u16, Vec<u8>)>>>;

    /// A local stand-in for GitHub's API (test-only): answers each path with the status and body
    /// set for it (404 otherwise) and counts the requests each path received.
    struct StandIn {
        base: String,
        routes: Routes,
        hits: Arc<Mutex<HashMap<String, usize>>>,
    }

    impl StandIn {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://{}", listener.local_addr().unwrap());
            let routes: Routes = Arc::default();
            let hits: Arc<Mutex<HashMap<String, usize>>> = Arc::default();
            let (r, h) = (Arc::clone(&routes), Arc::clone(&hits));
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else { break };
                    let mut head = Vec::new();
                    let mut byte = [0u8; 1];
                    while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).map(|n| n == 1).unwrap_or(false) {
                        head.push(byte[0]);
                    }
                    let head = String::from_utf8_lossy(&head).to_string();
                    let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
                    *h.lock().unwrap().entry(path.clone()).or_default() += 1;
                    let (status, body) = r.lock().unwrap().get(&path).cloned().unwrap_or((404, b"{}".to_vec()));
                    let _ = write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                    let _ = stream.write_all(&body);
                }
            });
            Self { base, routes, hits }
        }

        fn answer(&self, path: &str, status: u16, body: Vec<u8>) {
            self.routes.lock().unwrap().insert(path.to_string(), (status, body));
        }

        fn hits(&self, path: &str) -> usize {
            self.hits.lock().unwrap().get(path).copied().unwrap_or(0)
        }

        /// The latest release, tagged `tag`, carrying the assets named, each served at `/asset/<i>`.
        fn release(&self, tag: &str, assets: &[&str]) {
            let assets: Vec<_> = assets
                .iter()
                .enumerate()
                .map(|(i, name)| serde_json::json!({"name": name, "url": format!("{}/asset/{i}", self.base)}))
                .collect();
            let body = serde_json::json!({"tag_name": tag, "assets": assets});
            self.answer(&format!("/repos/{REPO}/releases/latest"), 200, serde_json::to_vec(&body).unwrap());
        }
    }

    /// The example pack at `version`.
    fn example_pack(work: &Path, version: &str) -> Vec<u8> {
        let src = work.join(format!("src-{version}"));
        copy_tree(&example_dir(), &src);
        let manifest_path = src.join("MANIFEST.json");
        let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
        manifest["version"] = serde_json::Value::String(version.into());
        fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        codex_pack::build(&src).unwrap()
    }

    /// A stand-in whose latest release carries the example pack at 0.1.0, pulled once into `app`.
    fn pulled_once(app: &Path) -> StandIn {
        let api = StandIn::start();
        api.release("v0.1.0", &["example.codexpack"]);
        api.answer("/asset/0", 200, example_pack(app, "0.1.0"));
        assert!(matches!(pull_with(app, &api.base, REPO, None), Ok(Pull::Stored(_))));
        api
    }

    fn only_pack(app: &Path) -> store::StoredPack {
        let listed = store::list(app).unwrap();
        assert_eq!(listed.len(), 1, "{listed:?}");
        listed.into_iter().next().unwrap()
    }

    /// The stored 0.1.0 pack is still offered, and the pack screen's source says why the check failed.
    fn kept_with_error(app: &Path, says: &str) {
        let pack = only_pack(app);
        assert!(pack.offered, "{:?}", pack.errors);
        assert_eq!(pack.version.as_deref(), Some("0.1.0"));
        let error = pack.source.and_then(|s| s.last_error).expect("the failure is recorded");
        assert!(error.contains(says), "{error}");
    }

    #[test]
    fn new_version_is_downloaded_checked_and_stored() {
        let app = scratch("github-new");
        let api = pulled_once(&app);
        let pack = only_pack(&app);
        assert!(pack.offered, "{:?}", pack.errors);
        let source = pack.source.unwrap();
        assert_eq!((source.kind, source.repo.as_deref(), source.last_error), (store::SourceKind::Github, Some(REPO), None));

        api.release("v0.2.0", &["example.codexpack"]);
        api.answer("/asset/0", 200, example_pack(&app, "0.2.0"));
        check_sources(&app, &api.base);
        assert_eq!(only_pack(&app).version.as_deref(), Some("0.2.0"));
        assert_eq!(api.hits("/asset/0"), 2);
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn same_version_is_not_downloaded_again() {
        let app = scratch("github-same");
        let api = pulled_once(&app);
        assert!(matches!(pull_with(&app, &api.base, REPO, None), Ok(Pull::Unchanged(_))));
        check_sources(&app, &api.base);
        assert_eq!(api.hits("/asset/0"), 1);
        assert_eq!(api.hits(&format!("/repos/{REPO}/releases/latest")), 3);
        assert_eq!(only_pack(&app).source.unwrap().last_error, None);
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn release_with_no_pack_asset_keeps_the_last_pack() {
        let app = scratch("github-none");
        let api = pulled_once(&app);
        api.release("v0.2.0", &["notes.zip"]);
        check_sources(&app, &api.base);
        kept_with_error(&app, "carries 0 `.codexpack` assets");
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn release_with_two_pack_assets_keeps_the_last_pack() {
        let app = scratch("github-two");
        let api = pulled_once(&app);
        api.release("v0.2.0", &["a.codexpack", "b.codexpack"]);
        check_sources(&app, &api.base);
        kept_with_error(&app, "carries 2 `.codexpack` assets");
        assert_eq!(api.hits("/asset/1"), 0);
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn refused_key_keeps_the_last_pack() {
        let app = scratch("github-401");
        let api = pulled_once(&app);
        api.answer(&format!("/repos/{REPO}/releases/latest"), 401, br#"{"message":"Bad credentials"}"#.to_vec());
        check_sources(&app, &api.base);
        kept_with_error(&app, KEY_REFUSED);
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn network_down_keeps_the_last_pack() {
        let app = scratch("github-down");
        pulled_once(&app);
        check_sources(&app, "http://127.0.0.1:1");
        kept_with_error(&app, "could not reach GitHub");
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn newer_pack_that_fails_the_checker_keeps_the_last_pack() {
        let app = scratch("github-bad");
        let api = pulled_once(&app);
        api.release("v0.2.0", &["example.codexpack"]);
        api.answer("/asset/0", 200, b"not a pack".to_vec());
        check_sources(&app, &api.base);
        kept_with_error(&app, "fails the checker");
        // A later good check clears the recorded failure.
        api.answer("/asset/0", 200, example_pack(&app, "0.2.0"));
        check_sources(&app, &api.base);
        assert_eq!(only_pack(&app).source.unwrap().last_error, None);
        fs::remove_dir_all(&app).unwrap();
    }

    /// One real pull of a private pack repo (local only, never on a test guest, not a CI test):
    /// runs when PACK_A_REPO and PACK_A_TOKEN are set, else is a counted skip. The pull must get
    /// through GitHub (the key, the latest release, its one asset, the download); a pack the
    /// checker refuses is stored nowhere (D-11), and only that count is printed, never its text.
    #[test]
    fn real_pull_of_a_private_pack_repo() {
        let (Ok(repo), Ok(key)) = (std::env::var("PACK_A_REPO"), std::env::var("PACK_A_TOKEN")) else {
            eprintln!("SKIPPED real_pull_of_a_private_pack_repo: PACK_A_REPO and PACK_A_TOKEN are not set");
            return;
        };
        let app = scratch("github-real");
        match pull_with(&app, GITHUB_API, &repo, Some(&key)) {
            Ok(pulled) => {
                assert!(matches!(pulled, Pull::Stored(_)));
                let pack = only_pack(&app);
                assert!(pack.offered, "the stored pack is not offered");
                eprintln!("real pull: downloaded, checked, stored and offered");
            }
            Err(err) => {
                let checker = format!("the pack in {repo}'s latest release fails the checker: ");
                assert!(err.starts_with(&checker), "the real pull failed before the checker: {}", err.replace(&key, "<key>").replace(&repo, "<repo>"));
                assert_eq!(store::list(&app).unwrap(), Vec::new(), "a refused pack is stored nowhere");
                eprintln!("real pull: downloaded; the checker refused it ({} bytes of error text); nothing stored", err.len() - checker.len());
            }
        }
        fs::remove_dir_all(&app).unwrap();
    }
}
