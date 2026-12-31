//! The operator's sample `.pcg` files (`decisions.md §10`): the one place both cargo workspaces find them.
//!
//! The files live only on the operator's machine, in `$HOME/workspace/outbox/codex/samples/`;
//! `$CODEX_OPERATOR_PCG` narrows the list to one file. No name is written here or printed: a sample is
//! `operator-<n>`, its place in the folder sorted by name. Outputs (`parity/`, `diagnosis/`) stay beside
//! the input, in that folder.
//!
//! An operator sample's list (`parity/explained.tsv` for the sidecar's gate, `parity/explained_desktop.tsv`
//! for the desktop's; `build, field, pcgen, codex, why, decision`) holds its rows under its label. A row
//! lets a difference stand only when the operator ruled on it ([`ListRow::explains`]); every other row is
//! open work: counted, printed, and its difference still fails ([`operator_verdict`]).
//!
//! Included by `#[path]` from the root workspace's `pcg_import_operator_file`, `pcg_import_parity` and
//! `pcg_sample_dir_import` tests and from the desktop crate (`apps/desktop/src-tauri`, a separate
//! workspace that cannot see this crate's `tests/`). Not every includer uses every function.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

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

/// One operator sample: its label, its `.pcg`, and where `run.sh --operator` writes PCGen's export of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorSample {
    /// `operator-<n>`: the file's place (from 1) among the folder's `.pcg` files sorted by name.
    pub label: String,
    pub pcg: PathBuf,
    /// `parity/<stem>.txt` beside the file.
    pub export: PathBuf,
}

/// Every top-level `.pcg` of `dir`, sorted and labelled; `only` narrows the list to that file, which
/// keeps its label. An absent folder holds none (CI): the caller prints `SKIPPED`.
pub fn operator_samples_in(dir: &Path, only: Option<&Path>) -> Vec<OperatorSample> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "pcg")).collect();
    files.sort();
    files
        .into_iter()
        .enumerate()
        .map(|(at, pcg)| {
            let stem = pcg.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            OperatorSample { label: format!("operator-{}", at + 1), export: dir.join("parity").join(format!("{stem}.txt")), pcg }
        })
        .filter(|sample| only.is_none_or(|only| only.file_name() == sample.pcg.file_name()))
        .collect()
}

/// The operator's samples: `$CODEX_OPERATOR_PCG` alone (labelled by its place in its own folder), else
/// every `.pcg` of [`operator_samples_dir`].
pub fn operator_samples() -> Vec<OperatorSample> {
    match std::env::var("CODEX_OPERATOR_PCG") {
        Ok(path) if !path.is_empty() => {
            let path = PathBuf::from(path);
            operator_samples_in(path.parent().unwrap_or(Path::new(".")), Some(&path))
        }
        _ => operator_samples_in(&operator_samples_dir(), None),
    }
}

/// A sample with no PCGen export: one failure each. A totals check that compares nothing must not pass.
pub fn missing_exports(samples: &[OperatorSample]) -> Vec<String> {
    samples.iter().filter(|sample| !sample.export.is_file()).map(|sample| format!("{}: PCGen's export is absent under parity/ (run.sh --operator)", sample.label)).collect()
}

/// One row of an operator sample's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRow {
    pub build: String,
    pub field: String,
    pub pcgen: String,
    pub codex: String,
    pub why: String,
    pub decision: String,
}

/// `text` names `<prefix><digits>` as a word of its own (`CR-1`, `D-5`).
fn names_id(text: &str, prefix: &str) -> bool {
    text.match_indices(prefix).any(|(at, _)| {
        let starts_a_word = text[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        starts_a_word && text[at + prefix.len()..].starts_with(|c: char| c.is_ascii_digit())
    })
}

impl ListRow {
    /// The row is of `field` (a field ending `*` covers every field with that prefix) and of both
    /// values (a `*` value matches any value).
    pub fn covers(&self, field: &str, pcgen: &str, codex: &str) -> bool {
        let cell = |row: &str, value: &str| row == "*" || row == value;
        let field_matches = match self.field.strip_suffix('*') {
            Some(prefix) => field.starts_with(prefix),
            None => self.field == field,
        };
        field_matches && cell(&self.pcgen, pcgen) && cell(&self.codex, codex)
    }

    /// The operator ruled on the row: `ruled` naming the section (`§`) of the ruling, or `codex-rule`
    /// naming the Codex rule (`CR-<n>`) and its ruling (a `§` or a `D-<n>` entry). Any other row
    /// (`fixable`, `oracle-departs`, `desktop-computes`, a `codex-rule` that names no rule) is open work.
    pub fn explains(&self) -> bool {
        match self.why.as_str() {
            "ruled" => self.decision.contains('§'),
            "codex-rule" => names_id(&self.decision, "CR-") && (self.decision.contains('§') || names_id(&self.decision, "D-")),
            _ => false,
        }
    }
}

/// Every row of an operator list, whatever its mark; none when the file is absent.
pub fn operator_list(path: &Path) -> Vec<ListRow> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    text.lines()
        .skip(1)
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            assert_eq!(c.len(), 6, "{}: 6 tab-separated cells: {line:?}", path.display());
            ListRow { build: c[0].into(), field: c[1].into(), pcgen: c[2].into(), codex: c[3].into(), why: c[4].into(), decision: c[5].into() }
        })
        .collect()
}

/// A row of `rows` whose build is no sample's label (an old row keyed `operator`): one failure each.
pub fn rows_for_no_sample(rows: &[ListRow], samples: &[OperatorSample]) -> Vec<String> {
    rows.iter().filter(|row| !samples.iter().any(|sample| sample.label == row.build)).map(|row| format!("an operator list row for no sample (key it by its sample's operator-<n>): {row:?}")).collect()
}

/// One operator sample's differences held to its list.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct OperatorVerdict {
    /// Differences a ruled row lets stand.
    pub explained: usize,
    /// Rows of the list that are open work and cover a difference.
    pub open: usize,
    /// Every difference no ruled row covers, by name; every row that covers no difference.
    pub failures: Vec<String>,
}

/// The `differences` (`build\tfield\tpcgen\tcodex`) of the sample `build`, held to `rows` (its list).
pub fn operator_verdict<S: AsRef<str>>(build: &str, differences: impl IntoIterator<Item = S>, rows: &[ListRow]) -> OperatorVerdict {
    let mine: Vec<&ListRow> = rows.iter().filter(|row| row.build == build).collect();
    let mut used = vec![false; mine.len()];
    let mut out = OperatorVerdict::default();
    for difference in differences {
        let difference = difference.as_ref();
        let cells: Vec<&str> = difference.split('\t').collect();
        let [_, field, pcgen, codex] = cells.as_slice() else { panic!("a difference is 4 cells: {difference:?}") };
        match mine.iter().position(|row| row.covers(field, pcgen, codex)) {
            Some(at) if mine[at].explains() => {
                used[at] = true;
                out.explained += 1;
            }
            Some(at) => {
                out.open += usize::from(!used[at]);
                used[at] = true;
                out.failures.push(format!("open work ({}), not ruled: {difference}", mine[at].why));
            }
            None => out.failures.push(format!("a difference {build}'s list does not hold: {difference}")),
        }
    }
    out.failures.extend(mine.iter().zip(used).filter(|(_, used)| !used).map(|(row, _)| format!("a listed row no longer measured (delete it): {row:?}")));
    out
}
