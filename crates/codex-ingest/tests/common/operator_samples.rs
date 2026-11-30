//! The operator's sample `.pcg` (`decisions.md §10`): the one place both cargo workspaces find it.
//!
//! The file lives only on the operator's machine, in `$HOME/workspace/outbox/codex/samples/`;
//! `$CODEX_OPERATOR_PCG` overrides it. No name is written here, so the repo never carries it.
//! Outputs (`parity/`, `diagnosis/`) stay beside the input, in that folder.
//!
//! Included by `#[path]` from the root workspace's `pcg_import_diagnosis`, `pcg_import_operator_file`
//! and `pcg_import_parity` tests and from the desktop crate (`apps/desktop/src-tauri`, a separate
//! workspace that cannot see this crate's `tests/`). Not every includer uses both functions.
#![allow(dead_code)]

use std::path::PathBuf;

/// `$HOME/workspace/outbox/codex/samples/`.
pub fn operator_samples_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join("workspace/outbox/codex/samples")
}

/// `$CODEX_OPERATOR_PCG`, else the one `.pcg` in [`operator_samples_dir`]; with neither, a
/// `<operator>.pcg` path there that does not exist, so the caller prints `SKIPPED` and passes (CI).
pub fn operator_pcg() -> PathBuf {
    let dir = operator_samples_dir();
    match std::env::var("CODEX_OPERATOR_PCG") {
        Ok(path) if !path.is_empty() => PathBuf::from(path),
        _ => std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .find(|path| path.extension().is_some_and(|ext| ext == "pcg"))
            .unwrap_or_else(|| dir.join("<operator>.pcg")),
    }
}
