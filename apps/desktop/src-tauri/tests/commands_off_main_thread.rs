//! The commands a sheet tab or a sheet write calls run off the main thread, and the character
//! commands that read or write a saved character hold the character-files lock.
//!
//! A sync `#[tauri::command]` runs on the main thread: while it computes, the window cannot repaint
//! or take a tab click. `#[tauri::command(async)]` runs the same body on the async runtime. Once two
//! commands can run at once, two of them on one save could interleave a read-modify-write or a
//! `.tmp` rename, so every command that resolves a character root locks first
//! (`character_hub::lock_character_files`).
//!
//! This test reads the source, as `every_character_root_writer_mirrors.rs` does, and fails naming
//! each listed command that is not async and each character command that resolves a root unlocked.

use std::fs;
use std::path::PathBuf;

/// The commands the sheet tabs call when they open, as the tab-switch timing record lists them
/// (each tab's `TAB-TIMING` line), with the file that defines each.
const TAB_COMMANDS: &[(&str, &str)] = &[
    ("src/character_hub.rs", "load_saved_character"),
    ("src/character_hub.rs", "list_held_equipment"),
    ("src/character_hub.rs", "list_feat_levels"),
    ("src/character_hub.rs", "list_race_creation_roster"),
    ("src/character_hub.rs", "list_class_creation_roster"),
    ("src/character_hub.rs", "load_character_bio"),
    ("src/character_hub.rs", "load_character_money"),
    ("src/character_hub.rs", "load_character_portrait"),
    ("src/character_hub.rs", "list_feats_for_character"),
    ("src/character_hub.rs", "list_progression_ledger"),
    ("src/character_hub.rs", "describe_held_equipment"),
    ("src/character_custom.rs", "load_character_custom"),
    ("src/abilities.rs", "list_ability_options"),
    ("src/feat_catalog.rs", "list_feats"),
    ("src/spell_catalog.rs", "list_spells"),
    ("src/class_spell_levels.rs", "list_class_spell_levels"),
    ("src/trait_picker.rs", "list_available_character_traits"),
    ("src/class_feature_descriptions.rs", "list_class_feature_descriptions"),
    ("src/class_feature_feat_bridge.rs", "list_class_feature_feat_bridge_descriptions"),
    ("src/print/blocks/rest.rs", "load_rest_text"),
    ("src/equipment_catalog.rs", "list_equipment_catalog"),
    ("src/class_facts.rs", "list_class_facts"),
];

/// The writes the Pathfinder sheet sends (its `apps/desktop/src/boundary` callers).
const SHEET_WRITE_COMMANDS: &[(&str, &str)] = &[
    ("src/character_hub.rs", "add_equipment_selection"),
    ("src/character_hub.rs", "add_feat_selection"),
    ("src/character_hub.rs", "add_spell_selection"),
    ("src/character_hub.rs", "add_trait_selection"),
    ("src/character_hub.rs", "adjust_character_money"),
    ("src/character_hub.rs", "attach_equipment_modifier"),
    ("src/character_hub.rs", "delete_character_portrait"),
    ("src/character_hub.rs", "discard_equipment_copy"),
    ("src/character_hub.rs", "level_up_character"),
    ("src/character_hub.rs", "move_equipment_copy"),
    ("src/character_hub.rs", "purchase_custom_equipment"),
    ("src/character_hub.rs", "purchase_equipment"),
    ("src/character_hub.rs", "record_and_prepare_spell_selection"),
    ("src/character_hub.rs", "remove_equipment_selection"),
    ("src/character_hub.rs", "remove_feat_selection"),
    ("src/character_hub.rs", "remove_spell_selection"),
    ("src/character_hub.rs", "remove_trait_selection"),
    ("src/character_hub.rs", "rename_equipment_copy"),
    ("src/character_hub.rs", "save_character_portrait"),
    ("src/character_hub.rs", "set_character_campaigns"),
    ("src/character_hub.rs", "set_equipment_active_state"),
    ("src/character_hub.rs", "set_skill_allocations"),
    ("src/character_hub.rs", "update_character_bio"),
    ("src/abilities.rs", "add_ability_selection"),
    ("src/abilities.rs", "remove_ability_selection"),
    ("src/character_custom.rs", "create_custom_item"),
    ("src/character_custom.rs", "save_character_custom"),
    ("src/character_custom.rs", "import_custom_items"),
    ("src/character_custom.rs", "export_custom_items"),
    ("src/character_hub.rs", "create_equipment_set"),
    ("src/character_hub.rs", "rename_equipment_set"),
    ("src/character_hub.rs", "delete_equipment_set"),
    ("src/character_hub.rs", "activate_equipment_set"),
    ("src/character_hub.rs", "clone_character"),
];

/// Commands that resolve a root and do not lock: `import_pcg` writes only a fresh root (a new id no
/// other command can name until it returns), and its conversion takes minutes that would hold every
/// other character command.
const UNLOCKED_FRESH_ROOT_COMMANDS: &[&str] = &["import_pcg"];

/// The files whose commands resolve a character root (`resolve_character_root(`) and so must lock.
const LOCKING_FILES: &[&str] = &["src/character_hub.rs", "src/character_custom.rs", "src/abilities.rs", "src/print/blocks/rest.rs"];

fn source(relative: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)).unwrap_or_else(|err| panic!("{relative}: {err}"))
}

/// The file's lines less each top-level `#[cfg(test)] mod … { … }` (live code may follow one).
fn live_lines(text: &str) -> Vec<&str> {
    let mut live = Vec::new();
    let mut in_test_module = false;
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if !in_test_module && line.starts_with("mod ") && i > 0 && lines[i - 1].trim() == "#[cfg(test)]" {
            in_test_module = true;
            live.pop();
        } else if in_test_module {
            in_test_module = *line != "}";
        } else {
            live.push(*line);
        }
    }
    live
}

fn is_fn_line(line: &str, name: &str) -> bool {
    let trimmed = line.trim_start();
    ["pub fn ", "pub async fn ", "pub(crate) fn ", "fn "].iter().any(|prefix| trimmed.strip_prefix(prefix).is_some_and(|rest| rest.starts_with(&format!("{name}(")) || rest.starts_with(&format!("{name}<"))))
}

/// The attribute and doc lines just above line `i`.
fn attributes_above<'a>(lines: &[&'a str], i: usize) -> Vec<&'a str> {
    lines[..i].iter().rev().take_while(|l| l.trim().starts_with("#[") || l.trim().starts_with("///")).copied().collect()
}

/// Whether `name` in `relative` is an async command; `None` when no such command is found.
fn command_is_async(relative: &str, name: &str) -> Option<bool> {
    let text = source(relative);
    let lines = live_lines(&text);
    let i = (0..lines.len()).find(|&i| is_fn_line(lines[i], name) && attributes_above(&lines, i).iter().any(|a| a.trim().starts_with("#[tauri::command")))?;
    Some(lines[i].contains("async fn ") || attributes_above(&lines, i).iter().any(|a| a.trim() == "#[tauri::command(async)]"))
}

#[test]
fn every_tab_and_sheet_write_command_is_async() {
    let mut sync = Vec::new();
    for (relative, name) in TAB_COMMANDS.iter().chain(SHEET_WRITE_COMMANDS) {
        match command_is_async(relative, name) {
            Some(true) => {}
            Some(false) => sync.push(format!("{relative}: {name} is a sync command (main thread)")),
            None => sync.push(format!("{relative}: no #[tauri::command] fn {name}")),
        }
    }
    assert!(sync.is_empty(), "{} of {} listed commands are not async:\n{}", sync.len(), TAB_COMMANDS.len() + SHEET_WRITE_COMMANDS.len(), sync.join("\n"));
}

/// Each command (a `#[tauri::command` fn) in the file: its name, its body and whether it is async.
fn commands(relative: &str) -> Vec<(String, Vec<String>, bool)> {
    let text = source(relative);
    let lines = live_lines(&text);
    let mut commands: Vec<(String, Vec<String>, Option<bool>)> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let name = ["pub fn ", "pub async fn ", "pub(crate) fn ", "fn "].iter().find_map(|prefix| trimmed.strip_prefix(prefix)).and_then(|rest| rest.split(['(', '<']).next());
        if let Some(name) = name {
            let attributes = attributes_above(&lines, i);
            let is_async = attributes.iter().any(|a| a.trim().starts_with("#[tauri::command")).then(|| line.contains("async fn ") || attributes.iter().any(|a| a.trim() == "#[tauri::command(async)]"));
            commands.push((name.to_owned(), Vec::new(), is_async));
        } else if let Some((_, body, _)) = commands.last_mut() {
            body.push((*line).to_owned());
        }
    }
    commands.into_iter().filter_map(|(name, body, is_async)| is_async.map(|is_async| (name, body, is_async))).collect()
}

/// Each command whose body resolves a character root, with its body.
fn root_commands(relative: &str) -> Vec<(String, Vec<String>)> {
    commands(relative).into_iter().filter(|(_, body, _)| body.iter().any(|l| l.contains("resolve_character_root("))).map(|(name, body, _)| (name, body)).collect()
}

#[test]
fn every_character_command_locks_the_character_files_before_it_resolves_the_root() {
    let mut found = 0;
    let mut unlocked = Vec::new();
    for relative in LOCKING_FILES {
        for (name, body) in root_commands(relative) {
            found += 1;
            if UNLOCKED_FRESH_ROOT_COMMANDS.contains(&name.as_str()) {
                continue;
            }
            let lock = body.iter().position(|l| l.contains("lock_character_files()"));
            let resolve = body.iter().position(|l| l.contains("resolve_character_root(")).expect("filtered on it");
            if !lock.is_some_and(|lock| lock < resolve) {
                unlocked.push(format!("{relative}: {name} resolves a character root without lock_character_files() first"));
            }
        }
    }
    // Reach floor: the scan must still see the commands (`grep -c 'resolve_character_root(' <file>`).
    assert!(found >= 40, "the scan found only {found} character commands; it no longer reads the commands");
    assert!(unlocked.is_empty(), "{} of {found} character commands do not lock:\n{}", unlocked.len(), unlocked.join("\n"));
}

/// A sync command runs on the main thread, so a sync command that takes the character-files lock
/// freezes the window for as long as any async command holds it. Every locking command is async.
#[test]
fn every_command_that_takes_the_character_files_lock_is_async() {
    let mut found = 0;
    let mut sync = Vec::new();
    for relative in LOCKING_FILES {
        for (name, body, is_async) in commands(relative) {
            if body.iter().any(|l| l.contains("lock_character_files()")) {
                found += 1;
                if !is_async {
                    sync.push(format!("{relative}: {name} takes lock_character_files() on the main thread"));
                }
            }
        }
    }
    // Reach floor: `grep -c 'let _files = .*lock_character_files();' <file>` over the locking files.
    assert!(found >= 40, "the scan found only {found} locking commands; it no longer reads the commands");
    assert!(sync.is_empty(), "{} of {found} locking commands are sync:\n{}", sync.len(), sync.join("\n"));
}
