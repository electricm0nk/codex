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

/// Every `.pcg` under `$CODEX_SAMPLE_DIR` (any depth), sorted; `None` when the variable is unset or empty.
/// A set variable naming a folder that holds no `.pcg` panics: a check that reads nothing must not pass.
pub fn sample_dir_pcgs() -> Option<Vec<PathBuf>> {
    let dir = PathBuf::from(std::env::var("CODEX_SAMPLE_DIR").ok().filter(|dir| !dir.is_empty())?);
    let mut files = Vec::new();
    let mut folders = vec![dir.clone()];
    while let Some(folder) = folders.pop() {
        for path in std::fs::read_dir(&folder).unwrap_or_else(|err| panic!("{}: {err}", folder.display())).flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ext| ext == "pcg") {
                files.push(path);
            }
        }
    }
    files.sort();
    assert!(!files.is_empty(), "CODEX_SAMPLE_DIR={} holds no .pcg", dir.display());
    Some(files)
}

/// `$CODEX_OPERATOR_PCG`, else the `.pcg` in [`operator_samples_dir`] (of several, the first by name
/// that has an export, else the first by name); with neither, a
/// `<operator>.pcg` path there that does not exist, so the caller prints `SKIPPED` and passes (CI).
pub fn operator_pcg() -> PathBuf {
    let dir = operator_samples_dir();
    match std::env::var("CODEX_OPERATOR_PCG") {
        Ok(path) if !path.is_empty() => PathBuf::from(path),
        _ => {
            let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "pcg")).collect();
            files.sort();
            // With more than one sample there: the one PCGen's export exists for (`parity/<stem>.txt`).
            let exported = |path: &PathBuf| dir.join("parity").join(path.file_stem().unwrap_or_default()).with_extension("txt").is_file();
            let at = files.iter().position(exported).unwrap_or(0);
            files.into_iter().nth(at).unwrap_or_else(|| dir.join("<operator>.pcg"))
        }
    }
}
