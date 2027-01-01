//! The key that opens a private pack repo (decisions.md D-10, technical-design §7.4, R-5): kept
//! only in the system's key store (the `keyring` crate: the macOS Keychain, the Windows Credential
//! Manager, the Secret Service on Linux), one entry per source named by `owner/repo`. The key text
//! is never put in a file, a save, a log or an error text.

/// The key store's service name; each entry's user is the source's `owner/repo`.
const SERVICE: &str = "codex-pack-source";

/// The start of every error text when the system's key store does not answer.
pub const NO_KEY_STORE: &str = "the system's key store did not answer";

fn entry(repo: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, repo).map_err(store_error)
}

/// keyring's error texts name the store's failure, never the secret (`BadEncoding` prints no bytes).
fn store_error(err: keyring::Error) -> String {
    format!("{NO_KEY_STORE} ({err})")
}

/// Keeps `key` for `repo` in the system's key store, replacing a key kept before.
pub fn store_key(repo: &str, key: &str) -> Result<(), String> {
    if key.trim().is_empty() {
        return Err("the key is empty".to_string());
    }
    entry(repo)?.set_password(key).map_err(store_error)
}

/// The key kept for `repo`, or `None` when none is kept.
pub fn read_key(repo: &str) -> Result<Option<String>, String> {
    match entry(repo)?.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) => Err(store_error(err)),
    }
}

/// Removes the key kept for `repo`; removing a key that is not kept is not an error.
pub fn delete_key(repo: &str) -> Result<(), String> {
    match entry(repo)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(store_error(err)),
    }
}

/// The pack screen's "add from GitHub" keeps the pasted key here (technical-design §7.5).
#[tauri::command]
pub fn save_pack_key(repo: String, key: String) -> Result<(), String> {
    store_key(&repo, &key)
}

/// The pack screen's "remove" forgets a source's key.
#[tauri::command]
pub fn forget_pack_key(repo: String) -> Result<(), String> {
    delete_key(&repo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packs::github;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex, OnceLock};

    /// Every log record any crate writes while the tests run (keyring, ureq, this module).
    struct Capture(Mutex<Vec<String>>);
    impl log::Log for Capture {
        fn enabled(&self, _: &log::Metadata) -> bool {
            true
        }
        fn log(&self, record: &log::Record) {
            self.0.lock().unwrap().push(format!("{} {}", record.target(), record.args()));
        }
        fn flush(&self) {}
    }
    fn captured_logs() -> &'static Capture {
        static CAPTURE: OnceLock<Capture> = OnceLock::new();
        let capture = CAPTURE.get_or_init(|| Capture(Mutex::new(Vec::new())));
        if log::set_logger(capture).is_ok() {
            log::set_max_level(log::LevelFilter::Trace);
        }
        capture
    }

    /// Made-up key text: never a real key.
    fn made_up_key() -> String {
        format!("made-up-key-text-{}-not-a-real-key", std::process::id())
    }

    fn require_store() -> bool {
        std::env::var_os("CODEX_KEY_STORE_REQUIRED").is_some()
    }

    /// A local stand-in for GitHub's API (test-only): answers every request 401 and keeps each
    /// request's head so the test can see the key was sent.
    fn refusing_stand_in() -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let heads = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&heads);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).map(|n| n == 1).unwrap_or(false) {
                    head.push(byte[0]);
                }
                seen.lock().unwrap().push(String::from_utf8_lossy(&head).to_lowercase());
                let body = r#"{"message":"Bad credentials"}"#;
                let _ = write!(
                    stream,
                    "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        (base, heads)
    }

    #[test]
    fn key_is_stored_read_and_deleted_in_the_system_key_store() {
        let repo = format!("example-owner/key-store-test-{}", std::process::id());
        let key = made_up_key();
        match store_key(&repo, &key) {
            Ok(()) => {
                assert_eq!(read_key(&repo).unwrap().as_deref(), Some(key.as_str()));
                delete_key(&repo).unwrap();
                assert_eq!(read_key(&repo).unwrap(), None);
                delete_key(&repo).expect("deleting a key that is not kept is not an error");
            }
            Err(err) => {
                // No key store answers on this host (a test guest, CI): every call says so, and no
                // call's text carries the key.
                assert!(!require_store(), "CODEX_KEY_STORE_REQUIRED is set and the key store did not answer: {err}");
                assert!(err.starts_with(NO_KEY_STORE), "{err}");
                assert!(!err.contains(&key));
                let read = read_key(&repo).unwrap_err();
                assert!(read.starts_with(NO_KEY_STORE) && !read.contains(&key), "{read}");
                eprintln!("no key store answers on this host: the store/read/delete round trip was not run ({err})");
            }
        }
        assert!(store_key(&repo, "  ").unwrap_err().contains("empty"));
    }

    /// Set by the parent test below on the copy of this test binary it starts.
    const NO_KEY_SERVICE_CHILD: &str = "CODEX_KEY_TEST_NO_KEY_SERVICE_CHILD";
    const RESULT_MARK: &str = "SAVE-PACK-KEY-RESULT ";

    /// A host with no key service (no session bus, no runtime folder, no display): `save_pack_key`
    /// answers within 5 s, on Linux with the no-key-store error, and the key is in no output. The
    /// test starts this test binary again with those removed from its environment, because the
    /// environment is shared by every test thread of this process.
    #[test]
    fn save_pack_key_answers_within_five_seconds_on_a_host_with_no_key_service() {
        if std::env::var_os(NO_KEY_SERVICE_CHILD).is_some() {
            let repo = format!("example-owner/no-key-service-test-{}", std::process::id());
            match save_pack_key(repo.clone(), made_up_key()) {
                Ok(()) => {
                    // macOS and Windows keep keys with no session bus: forget the made-up one.
                    delete_key(&repo).unwrap();
                    println!("{RESULT_MARK}ok");
                }
                Err(err) => println!("{RESULT_MARK}err {err}"),
            }
            return;
        }
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "packs::key::tests::save_pack_key_answers_within_five_seconds_on_a_host_with_no_key_service",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(NO_KEY_SERVICE_CHILD, "1")
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .env_remove("XDG_RUNTIME_DIR")
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let key = format!("made-up-key-text-{}-not-a-real-key", child.id());
        let started = std::time::Instant::now();
        while child.try_wait().unwrap().is_none() {
            if started.elapsed() > std::time::Duration::from_secs(5) {
                let _ = child.kill();
                panic!("save_pack_key did not answer within 5 s on a host with no key service");
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let output = child.wait_with_output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "the child test failed:\n{stdout}\n{stderr}");
        assert!(!stdout.contains(&key) && !stderr.contains(&key), "the key text is in the child's output");
        let result = stdout
            .lines()
            // libtest prints the test's name on the same line before the child's own output.
            .find_map(|line| line.split_once(RESULT_MARK).map(|(_, result)| result))
            .unwrap_or_else(|| panic!("the child printed no result, so this test would prove nothing:\n{stdout}"));
        if cfg!(target_os = "linux") {
            assert!(result.starts_with(&format!("err {NO_KEY_STORE}")), "{result}");
        }
    }

    #[test]
    fn failed_pull_puts_the_key_in_no_log_line_and_no_error_text() {
        let logs = captured_logs();
        let key = made_up_key();
        let repo = format!("example-owner/failed-pull-test-{}", std::process::id());
        let (base, heads) = refusing_stand_in();

        // The key given with the pull: sent, refused, and named nowhere.
        let err = github::latest_release_with(&base, &repo, Some(&key)).unwrap_err();
        assert_eq!(err, github::KEY_REFUSED);
        let sent = heads.lock().unwrap().clone();
        assert!(
            sent.iter().any(|h| h.contains(&format!("authorization: bearer {}", key.to_lowercase()))),
            "the stand-in did not receive the key, so this test would prove nothing"
        );

        // The key kept in the key store, when one answers on this host: read, sent, refused.
        match store_key(&repo, &key) {
            Ok(()) => {
                let before = heads.lock().unwrap().len();
                let err = github::pull(&std::env::temp_dir().join("codex-key-test-no-store"), &base, &repo).unwrap_err();
                assert_eq!(err, github::KEY_REFUSED);
                let sent = heads.lock().unwrap()[before..].to_vec();
                assert!(sent.iter().any(|h| h.contains(&key.to_lowercase())), "the stored key was not sent");
                delete_key(&repo).unwrap();
            }
            Err(store_err) => {
                assert!(!require_store(), "CODEX_KEY_STORE_REQUIRED is set and the key store did not answer: {store_err}");
                assert!(!store_err.contains(&key));
            }
        }

        // A pull that cannot reach the server at all.
        let down = github::latest_release_with("http://127.0.0.1:1", &repo, Some(&key)).unwrap_err();
        assert!(!down.contains(&key), "{down}");

        let lines = logs.0.lock().unwrap().clone();
        assert!(!lines.is_empty(), "no log line was captured, so the log check would prove nothing");
        let leaked = lines.iter().filter(|line| line.contains(&key)).count();
        assert_eq!(leaked, 0, "{leaked} of {} log lines carry the key text", lines.len());
    }
}
