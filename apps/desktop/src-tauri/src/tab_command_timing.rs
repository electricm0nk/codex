//! The engine time of each sheet tab's commands, in the build it runs in (meant for `--release`):
//! a committed character (`tests/fixtures/pcg_characters/fighter`, one class) and the two heavy
//! committed multiclass characters (`rogue`, 19 levels in 2 classes; `oracle`, 13 levels in 3 classes,
//! a caster) go the way a player's import goes (the converter the sidecar runs, then the app's
//! `import_pcg_json` into a fresh root), then each command a tab sends when it opens is called by its
//! body, without the window and without the command transport. One line per command:
//! `ENGINE <character> | <tab> | <command> | first <ms> ms, again <ms> ms` (`first` is that command's
//! first call in this process, which builds what is kept once per app run; `again` is the second). After
//! the open, the line `ready_tab_answers` is the wall time of the work the load command starts off its
//! thread; the tab lines after it are timed once that work is done, as a click after it finds them.
//!
//! The tabs and their commands are the ones the screen-test timing rows record
//! (`apps/desktop/scripts/ui-smoke/tab-timing.json`); a tab that sends no engine command (Weapons,
//! Defense, Pets, Custom, Notes) has no line.
//!
//! Ignored: it measures, it decides nothing. Run:
//! `cargo test --release --locked --manifest-path apps/desktop/src-tauri/Cargo.toml tab_command_timing -- --ignored --nocapture`.
//!
//! **Does not cover:** the command transport (serialising the answer, the window's IPC) and the screen
//! work: those are in the screen-test timing, whose command time includes this engine time; a
//! Starfinder character; the operator's samples (the screen-test rows read them on the operator's host).

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::character_hub::{CreateCharacterResponse, import_pcg_json};

const CHARACTERS: [&str; 3] = ["fighter", "rogue", "oracle"];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn ms(since: Instant) -> u128 {
    since.elapsed().as_millis()
}

/// Calls `run` twice and prints its line; an `Err` answer fails the test (a timing of a refusal is no timing).
fn time<T>(character: &str, tab: &str, command: &str, run: impl Fn() -> Result<T, String>) {
    let start = Instant::now();
    run().unwrap_or_else(|err| panic!("{character} {tab} {command}: {err}"));
    let first = ms(start);
    let start = Instant::now();
    run().unwrap_or_else(|err| panic!("{character} {tab} {command}: {err}"));
    println!("ENGINE {character} | {tab} | {command} | first {first} ms, again {} ms", ms(start));
}

/// Imports the committed character `name` into a fresh root under `scratch` and returns the root.
fn import(name: &str, scratch: &Path) -> PathBuf {
    let pcg = repo_root().join(format!("tests/fixtures/pcg_characters/{name}/{name}.pcg"));
    let out = scratch.join(format!("{name}.json"));
    let start = Instant::now();
    codex_ingest::pcg_import::run(&pcg, &out, &repo_root()).unwrap_or_else(|err| panic!("{name}: the converter reads the file: {err}"));
    let root = scratch.join("characters").join(name);
    let response = import_pcg_json(&std::fs::read_to_string(&out).unwrap(), &root, name, "2026-12-27T00:00:00Z", "0.0.0-test").expect("the import runs");
    assert!(matches!(response.outcome, CreateCharacterResponse::Saved { .. }), "{name}: the committed character saves");
    println!("ENGINE {name} | import | converter + import_pcg_json | {} ms", ms(start));
    root
}

fn time_tabs(name: &str, root: &Path) {
    time(name, "open (Load)", "load_saved_character", || crate::rule_system_adapter::load_saved_character_via_envelope(root));
    // The command `load_saved_character` makes the data tabs' answers ready after its load, off its thread; the
    // lines after this one are the asks a tab's first click sends once that work is done.
    let start = Instant::now();
    let made_ready = crate::sheet_compute_cache::ready_tab_answers(root);
    let threads = made_ready.len();
    for thread in made_ready {
        thread.join().expect("the answers are made ready");
    }
    println!("ENGINE {name} | open (Load) | ready_tab_answers ({threads} threads, off the load's thread) | {} ms", ms(start));
    time(name, "Gear", "list_held_equipment", || crate::character_hub::list_held_equipment_stacks_at_root(root));
    time(name, "Gear", "list_equipment_catalog", || Ok::<_, String>(crate::equipment_catalog::list_equipment_catalog()));
    time(name, "Spells", "list_spells", || Ok::<_, String>(crate::spell_catalog::list_spells(Default::default())));
    let sheet = crate::rule_system_adapter::load_saved_character_via_envelope(root).expect("the sheet loads");
    let mut class_ids: Vec<String> = sheet.spells_selected.iter().map(|spell| spell.source_class_id.clone()).collect();
    class_ids.sort();
    class_ids.dedup();
    time(name, "Spells", &format!("list_class_spell_levels ({} classes)", class_ids.len()), || {
        Ok::<_, String>(crate::class_spell_levels::list_class_spell_levels(crate::class_spell_levels::ClassSpellLevelsRequest { class_ids: class_ids.clone() }))
    });
    time(name, "Spells", "list_progression_ledger", || crate::character_ledger::list_progression_ledger_at_root(root));
    time(name, "Abilities: Feats", "list_feats_for_character", || crate::character_hub::list_feats_for_character_at_root(root, &Default::default()));
    for (tab, subtab) in [
        ("Abilities: Racial Abilities", "racial_abilities"),
        ("Abilities: Traits", "traits"),
        ("Abilities: Archetype", "archetype"),
        ("Abilities: Background", "background"),
        ("Abilities: Class Features", "class_features"),
        ("Abilities: Class Features", "favored_class"),
        ("Abilities: Misc", "misc"),
    ] {
        time(name, tab, &format!("list_ability_options ({subtab})"), || crate::abilities::list_ability_options_at_root(root, subtab));
    }
    time(name, "Abilities: Traits", "list_available_character_traits", || Ok::<_, String>(crate::trait_picker::list_available_character_traits()));
    time(name, "Actions", "list_class_feature_descriptions", || Ok::<_, String>(crate::class_feature_descriptions::list_class_feature_descriptions()));
    time(name, "Actions", "list_class_feature_feat_bridge_descriptions", || Ok::<_, String>(crate::class_feature_feat_bridge::list_class_feature_feat_bridge_descriptions()));
    time(name, "Biography", "load_rest_text", || crate::print::blocks::rest::rest_text_at_root(root));
}

#[test]
#[ignore = "a measure: run with --release -- --ignored --nocapture"]
fn tab_command_timing_prints_the_engine_time_of_each_tab_command() {
    println!("ENGINE build: {}", if cfg!(debug_assertions) { "debug (not the release profile: the figures are not the alpha's)" } else { "release" });
    let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let scratch = std::env::temp_dir().join(format!("codex-tab-command-timing-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    for name in CHARACTERS {
        let root = import(name, &scratch);
        time_tabs(name, &root);
    }
    let _ = std::fs::remove_dir_all(&scratch);
}
