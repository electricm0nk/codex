//! A pack's GitHub source (technical-design §7.3, D-11): the latest release of `owner/repo`, asked
//! of GitHub's API with the repo's key when the key store keeps one (§7.4). E5.3 builds the rest of
//! the pull (one `.codexpack` asset, download, check, store) on this request.

use super::key;

/// GitHub's API; tests point the pull at a local stand-in instead.
#[allow(dead_code)] // first caller: E5.3's pull command
pub const GITHUB_API: &str = "https://api.github.com";

/// The text a 401 or 404 gives (technical-design §7.4).
pub const KEY_REFUSED: &str = "the key does not open this repo";

/// The latest release of `repo`, with the key the key store keeps for it, if any.
#[allow(dead_code)] // first caller: E5.3's pull command
pub fn latest_release(api_base: &str, repo: &str) -> Result<serde_json::Value, String> {
    // Where no key store answers, no key can have been stored, so the pull goes without one.
    let kept = key::read_key(repo).ok().flatten();
    latest_release_with(api_base, repo, kept.as_deref())
}

/// The latest release of `repo`, sent with `key` when given. No error text carries the key.
pub fn latest_release_with(api_base: &str, repo: &str, key: Option<&str>) -> Result<serde_json::Value, String> {
    let url = format!("{api_base}/repos/{repo}/releases/latest");
    let mut request = ureq::get(&url).set("Accept", "application/vnd.github+json").set("User-Agent", "codex-desktop");
    if let Some(key) = key {
        request = request.set("Authorization", &format!("Bearer {key}"));
    }
    match request.call() {
        Ok(response) => response
            .into_string()
            .map_err(|err| err.to_string())
            .and_then(|body| serde_json::from_str(&body).map_err(|err| err.to_string()))
            .map_err(|err| format!("GitHub's answer for {repo} is not a release ({err})")),
        Err(ureq::Error::Status(401 | 404, _)) => Err(KEY_REFUSED.to_string()),
        Err(ureq::Error::Status(status, _)) => Err(format!("GitHub answered {status} for {repo}")),
        Err(ureq::Error::Transport(err)) => Err(format!("could not reach GitHub ({})", err.kind())),
    }
}
