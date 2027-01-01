//! One compute per saved state. A character's tab answers (the sheet load, which the gear description
//! reads too, the progression ledger and each Abilities sub-tab's options) are kept per character root
//! and answer, beside a digest of every file under that root. The next ask computes again only when
//! the digest differs. A write changes the files, so no writer has to remember to clear anything: the
//! custom records, the biography, the ledger, the equipment sets, the campaign memberships and an
//! outside edit of the save all move the digest alike. What a compute reads outside the root (the
//! corpus, the sheet rule packages) is fixed for the app's run.

use std::any::Any;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use sha2::{Digest, Sha256};

/// How many answers are kept; past it the oldest goes. A sheet has about ten answers, so this holds
/// several characters' worth.
const KEPT_ANSWERS: usize = 64;

struct Kept {
    state: [u8; 32],
    /// When it was kept, to find the oldest.
    stamp: u64,
    value: Arc<dyn Any + Send + Sync>,
}

struct Answers {
    kept: BTreeMap<(PathBuf, String), Kept>,
    next_stamp: u64,
    /// The answers a thread is computing now, with the saved state it computes for: another ask of that
    /// state waits for it instead of computing the same answer again.
    computing: BTreeMap<(PathBuf, String), [u8; 32]>,
}

static ANSWERS: Mutex<Answers> = Mutex::new(Answers { kept: BTreeMap::new(), next_stamp: 0, computing: BTreeMap::new() });
/// Woken each time a compute ends, kept or not.
static COMPUTED: Condvar = Condvar::new();

fn answers() -> MutexGuard<'static, Answers> {
    ANSWERS.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
thread_local! {
    static COMPUTES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Called first by each engine compute whose answer is kept, so a test can count the computes its
/// thread ran (each test runs on a thread of its own).
#[cfg(test)]
pub(crate) fn note_compute() {
    COMPUTES.with(|computes| computes.set(computes.get() + 1));
}

#[cfg(test)]
fn computes_on_this_thread() -> usize {
    COMPUTES.with(std::cell::Cell::get)
}

/// A digest of every file under `root`: each one's path below the root, its length and its bytes, in
/// path order. `None` when the root or a file in it does not read; such an answer is never kept.
fn saved_state(root: &Path) -> Option<[u8; 32]> {
    let mut files = Vec::new();
    collect_files(root, &mut files).ok()?;
    files.sort();
    let mut digest = Sha256::new();
    for path in files {
        let bytes = std::fs::read(&path).ok()?;
        let name = path.strip_prefix(root).ok()?.to_string_lossy().into_owned();
        digest.update((name.len() as u64).to_le_bytes());
        digest.update(name.as_bytes());
        digest.update((bytes.len() as u64).to_le_bytes());
        digest.update(&bytes);
    }
    Some(digest.finalize().into())
}

fn collect_files(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect_files(&entry.path(), files)?;
        } else {
            files.push(entry.path());
        }
    }
    Ok(())
}

/// `answer` of the character at `root`: the kept one when the root's files are what they were when it
/// was computed, else `compute`'s. A result is kept only when the files did not change while it
/// computed (a first load that migrates an old save writes, so its result is not kept; the next is).
/// An error is never kept. While another thread computes the same answer for the same saved state,
/// this one waits for it and takes its result.
pub(crate) fn kept_answer<T: Clone + Send + Sync + 'static>(
    root: &Path,
    answer: &str,
    compute: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let key = (root.to_path_buf(), answer.to_owned());
    let before = saved_state(root);
    let _computing = match before {
        Some(state) => {
            let mut answers = answers();
            loop {
                if let Some(value) = answers.kept.get(&key).filter(|kept| kept.state == state).and_then(|kept| kept.value.downcast_ref::<T>()) {
                    return Ok(value.clone());
                }
                if answers.computing.get(&key) != Some(&state) {
                    break;
                }
                answers = COMPUTED.wait(answers).unwrap_or_else(PoisonError::into_inner);
            }
            answers.computing.insert(key.clone(), state);
            Some(Computing { key: key.clone(), state })
        }
        None => None,
    };
    // The lock is not held here: a compute may ask for another kept answer.
    let value = compute()?;
    match before {
        Some(state) if saved_state(root) == Some(state) => keep(key, state, value.clone()),
        _ => forget(&key),
    }
    Ok(value)
}

/// A compute in progress; dropped when it ends (an error or a panic included), after its result is kept.
struct Computing {
    key: (PathBuf, String),
    state: [u8; 32],
}

impl Drop for Computing {
    fn drop(&mut self) {
        let mut answers = answers();
        if answers.computing.get(&self.key) == Some(&self.state) {
            answers.computing.remove(&self.key);
        }
        COMPUTED.notify_all();
    }
}

/// After a load: the answers of the tabs that only show data (the Spells tab's ledger, each Abilities
/// sub-tab's options) are computed now, each on a thread of its own, so a tab's first click finds its
/// answer kept, or waits for the compute already under way. Each is a read of the files under the root:
/// no write, so they run without the character files lock, and a write while one computes leaves that
/// result unkept. An error is the tab's to show when it asks, so it is dropped here.
pub(crate) fn ready_tab_answers(root: &Path) -> Vec<std::thread::JoinHandle<()>> {
    let mut asks: Vec<Box<dyn FnOnce(&Path) + Send>> = vec![Box::new(|root| drop(crate::character_ledger::list_progression_ledger_at_root(root)))];
    for subtab in crate::abilities::ability_subtabs_at_root(root) {
        asks.push(Box::new(move |root| drop(crate::abilities::list_ability_options_at_root(root, subtab))));
    }
    asks.into_iter()
        .map(|ask| {
            let root = root.to_path_buf();
            std::thread::spawn(move || ask(&root))
        })
        .collect()
}

#[cfg(test)]
fn being_computed_or_kept(root: &Path, answer: &str) -> bool {
    let key = (root.to_path_buf(), answer.to_owned());
    let answers = answers();
    answers.computing.contains_key(&key) || answers.kept.contains_key(&key)
}

fn keep<T: Send + Sync + 'static>(key: (PathBuf, String), state: [u8; 32], value: T) {
    let mut answers = answers();
    let stamp = answers.next_stamp;
    answers.next_stamp += 1;
    answers.kept.insert(key, Kept { state, stamp, value: Arc::new(value) });
    while answers.kept.len() > KEPT_ANSWERS {
        let Some(oldest) = answers.kept.iter().min_by_key(|(_, kept)| kept.stamp).map(|(key, _)| key.clone()) else { break };
        answers.kept.remove(&oldest);
    }
}

fn forget(key: &(PathBuf, String)) {
    answers().kept.remove(key);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character_hub::{
        describe_held_equipment_at_root, list_held_equipment_stacks_at_root, load_character_bio_at_root,
        load_saved_character_at_root, save_character_bio_at_root, seed_default_characters_at,
    };
    use crate::character_ledger::list_progression_ledger_at_root;

    /// The seeded default character in a temp app-data folder, loaded until its files hold still (a first
    /// load may write: the ledger it builds, an old save's migration).
    fn loaded_character(label: &str) -> PathBuf {
        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("time after the epoch").as_nanos();
        let app = std::env::temp_dir().join(format!("codex-sheet-compute-cache-{label}-{}-{unique}", std::process::id()));
        seed_default_characters_at(&app, "test-version").expect("the starters seed");
        let mut roots: Vec<PathBuf> = std::fs::read_dir(app.join("characters")).expect("a characters folder").map(|entry| entry.expect("an entry").path()).collect();
        roots.sort();
        let root = roots.into_iter().next().expect("a seeded character");
        load_saved_character_at_root(&root).expect("the first load");
        load_saved_character_at_root(&root).expect("the second load");
        root
    }

    fn json<T: serde::Serialize>(value: &T) -> serde_json::Value {
        serde_json::to_value(value).expect("the answer serializes")
    }

    #[test]
    fn a_second_load_of_an_unchanged_character_runs_no_compute() {
        let root = loaded_character("unchanged");
        let first = load_saved_character_at_root(&root).expect("a load");
        let before = computes_on_this_thread();
        let again = load_saved_character_at_root(&root).expect("a load");
        assert_eq!(computes_on_this_thread() - before, 0, "the unchanged character's second load computes nothing");
        assert_eq!(json(&again), json(&first), "and answers what the compute answered");
    }

    #[test]
    fn a_write_makes_the_next_load_compute() {
        let root = loaded_character("write");
        let mut bio = load_character_bio_at_root(&root).expect("the bio");
        bio.deity = format!("{} and another", bio.deity);
        save_character_bio_at_root(&root, &bio).expect("the bio saves");
        let before = computes_on_this_thread();
        load_saved_character_at_root(&root).expect("a load");
        assert_eq!(computes_on_this_thread() - before, 1, "the load after a write computes once");
        load_saved_character_at_root(&root).expect("a load");
        assert_eq!(computes_on_this_thread() - before, 1, "and the load after it is kept again");
    }

    #[test]
    fn an_outside_edit_of_the_save_makes_the_next_load_compute() {
        let root = loaded_character("outside-edit");
        let old_label = load_saved_character_at_root(&root).expect("a load").summary.display_label;
        let mut edited = 0;
        for entry in std::fs::read_dir(&root).expect("the root reads") {
            let path = entry.expect("an entry").path();
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            if text.contains(&old_label) {
                std::fs::write(&path, text.replace(&old_label, "Edited Outside")).expect("the edit writes");
                edited += 1;
            }
        }
        assert!(edited > 0, "the save names the character's label");
        let before = computes_on_this_thread();
        let loaded = load_saved_character_at_root(&root).expect("a load");
        assert_eq!(computes_on_this_thread() - before, 1, "the load after an outside edit computes once");
        assert_eq!(loaded.summary.display_label, "Edited Outside", "and reads the edited save");
    }

    #[test]
    fn the_gear_description_ledger_and_ability_options_reuse_the_compute_of_their_saved_state() {
        let root = loaded_character("other-answers");
        let copy = list_held_equipment_stacks_at_root(&root).expect("the held gear").into_iter().flat_map(|row| row.copies).next().expect("a held copy");
        list_progression_ledger_at_root(&root).expect("the ledger");
        crate::abilities::list_ability_options_at_root(&root, "misc").expect("the Misc options");
        let before = computes_on_this_thread();
        describe_held_equipment_at_root(&root, &copy).expect("the gear description");
        assert_eq!(computes_on_this_thread() - before, 0, "the gear description reads the sheet load's compute");
        list_progression_ledger_at_root(&root).expect("the ledger");
        assert_eq!(computes_on_this_thread() - before, 0, "the second ledger computes nothing");
        crate::abilities::list_ability_options_at_root(&root, "misc").expect("the Misc options");
        assert_eq!(computes_on_this_thread() - before, 0, "the second Misc options compute nothing");
    }

    /// The asks of the tabs that only show data: the ledger (Spells) and each Abilities sub-tab's options.
    fn ask_every_tab(root: &Path) {
        list_progression_ledger_at_root(root).expect("the ledger");
        for subtab in crate::abilities::ability_subtabs_at_root(root) {
            crate::abilities::list_ability_options_at_root(root, subtab).unwrap_or_else(|err| panic!("the {subtab} options: {err}"));
        }
    }

    #[test]
    fn a_first_visit_of_each_tab_after_the_load_runs_no_compute() {
        let root = loaded_character("first-visit");
        for made_ready in ready_tab_answers(&root) {
            made_ready.join().expect("the answers are made ready");
        }
        let before = computes_on_this_thread();
        ask_every_tab(&root);
        assert_eq!(computes_on_this_thread() - before, 0, "each tab's first ask after the load finds its answer ready");
        let mut bio = load_character_bio_at_root(&root).expect("the bio");
        bio.deity = format!("{} and another", bio.deity);
        save_character_bio_at_root(&root, &bio).expect("the bio saves");
        let before = computes_on_this_thread();
        list_progression_ledger_at_root(&root).expect("the ledger");
        assert_eq!(computes_on_this_thread() - before, 1, "a write still makes the next ask compute");
    }

    #[test]
    fn a_tab_asked_while_its_answer_is_made_ready_waits_for_it_and_computes_nothing() {
        let root = loaded_character("asked-while-made-ready");
        let made_ready = ready_tab_answers(&root);
        let started = std::time::Instant::now();
        while !being_computed_or_kept(&root, "progression_ledger") {
            assert!(started.elapsed() < std::time::Duration::from_secs(60), "the ledger is made ready after the load");
            std::thread::yield_now();
        }
        let before = computes_on_this_thread();
        list_progression_ledger_at_root(&root).expect("the ledger");
        assert_eq!(computes_on_this_thread() - before, 0, "the ask waits for the ledger being made ready instead of computing it again");
        for thread in made_ready {
            thread.join().expect("the answers are made ready");
        }
    }
}
