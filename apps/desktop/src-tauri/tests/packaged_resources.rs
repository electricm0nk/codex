//! A packaged app has only what `tauri.conf.json` bundles, laid out under its resource directory.
//! This test builds exactly that layout (symlinks to each bundled source, nothing else), points the
//! rules crate's data root at it, and asks the engine for the things the shipped app asks for.
//!
//! It exists because the class roster failed in every installed build with
//! `could not read /home/runner/work/codex/codex/tests/fixtures/...`: the engine read test fixtures
//! and data directories from a path baked in at compile time, and nothing checked that the bundle
//! carried what the engine reads. Test builds always found the checkout, so no test could see it.
//!
//! One process, one data root: `set_data_root` is process-wide and first-call-wins, so this file
//! must keep all of its checks in a single `#[test]`.

use std::fs;
use std::path::{Path, PathBuf};

use codex::rules_core::class_census::{
    class_creation_roster, load_mix_panel, load_sweep_fixture, MIX_PANEL_RELATIVE_PATH,
};
use codex::rules_core::class_seeds::FIXTURE_RELATIVE_PATH;
use codex::rules_core::equipment_types::{equipment_types, EQUIPMENT_TYPES_PATH};
use codex::rules_core::record_vars::RECORD_VARS_PATH;
use codex::rules_core::rest_text::{parse_rest_table, rest_table, REST_TABLE_PATH};

#[cfg(unix)]
fn symlink(source: &Path, dest: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(source, dest)
}

#[cfg(windows)]
fn symlink(source: &Path, dest: &Path) -> std::io::Result<()> {
    if source.is_dir() {
        std::os::windows::fs::symlink_dir(source, dest)
    } else {
        std::os::windows::fs::symlink_file(source, dest)
    }
}

fn src_tauri() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Lay out the bundle the way Tauri does: each `resources` entry's source appears at its
/// destination under the resource root.
fn packaged_root() -> PathBuf {
    let conf: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(src_tauri().join("tauri.conf.json")).unwrap()).unwrap();
    let resources = conf["bundle"]["resources"].as_object().expect("bundle.resources is a map");

    let root = std::env::temp_dir().join(format!("codex-packaged-root-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();

    for (source, dest) in resources {
        let source = fs::canonicalize(src_tauri().join(source))
            .unwrap_or_else(|e| panic!("bundled resource {source} does not exist: {e}"));
        let dest = root.join(dest.as_str().unwrap().trim_end_matches('/'));
        // Entries may nest (`corpus_fixtures/` and `corpus_fixtures/spell/`): the child is already
        // reachable through the parent's link. Accept that only when it is the same source.
        if dest.exists() {
            assert_eq!(
                fs::canonicalize(&dest).unwrap(),
                source,
                "two bundle entries disagree about what lives at {}",
                dest.display()
            );
            continue;
        }
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        symlink(&source, &dest).unwrap_or_else(|e| panic!("cannot lay out {}: {e}", dest.display()));
    }
    root
}

fn assert_bundled(root: &Path, relative: &str) {
    assert!(
        root.join(relative).exists(),
        "the engine reads `{relative}` at runtime but tauri.conf.json does not bundle it"
    );
}

#[test]
#[ignore = "slow"]
fn the_packaged_bundle_carries_everything_the_rules_engine_reads() {
    let root = packaged_root();
    assert!(codex::set_data_root(root.clone()), "data root must install on first call");

    // Every runtime path the engine joins onto its data root.
    for relative in [
        FIXTURE_RELATIVE_PATH,
        MIX_PANEL_RELATIVE_PATH,
        RECORD_VARS_PATH,
        EQUIPMENT_TYPES_PATH,
        REST_TABLE_PATH,
        "data/sheet_rules",
        "data/starfinder-1e/sheet_rules",
        "data/rules_tables",
        "data/class_feature_grants",
        "data/corpus",
        "data/cyberpunk-red/corpus",
    ] {
        assert_bundled(&root, relative);
    }

    // And the user-visible behaviour: the roster the Create dialog shows.
    load_sweep_fixture().expect("the shared sweep fixture loads from the packaged root");
    load_mix_panel().expect("the multiclass mix panel loads from the packaged root");
    let roster = class_creation_roster().expect("the class roster builds from the packaged root");
    assert!(
        roster.len() > 31,
        "roster has {} classes: the app would offer only the built-in 31-class fallback",
        roster.len()
    );

    assert!(
        equipment_types().is_ok(),
        "the equipment type sidecar does not load from the packaged root: {:?}",
        equipment_types().as_ref().err()
    );

    // SD-43 E2.4: the rest and recovery table the Bio page and the Biography tab print.
    assert!(rest_table().is_ok(), "the rest table does not load from the packaged root: {:?}", rest_table().as_ref().err());

    assert!(
        codex::rules_core::corpus_loader::live_sheet_rules().is_some(),
        "live_sheet_rules found no rules under the packaged root (it returns None silently)"
    );
    assert!(
        codex::rules_core::sheet_rule_package::package().is_ok(),
        "the sheet-rule package does not load from the packaged root"
    );

    // Every game system's package and the rules-table package resolve under the installed root,
    // not the compile-time checkout (the per-system roots read `runtime_repo_root`).
    let installed = codex::rules_core::game_system::runtime_repo_root();
    assert_eq!(installed, root, "the per-system package root ignores the installed data root");
    assert!(
        codex::rules_core::corpus_loader::live_sheet_rules_for(codex::rules_core::game_system::GameSystem::Starfinder1e)
            .is_some(),
        "the Starfinder sheet-rule package does not load from the packaged root"
    );
    // Cyberpunk RED has no sheet-rule package; its corpus root is what the engine reads, and it must
    // resolve under the installed root at its own path (the tracked LICENSE.json proves it is there).
    let cpr = codex::rules_core::game_system::GameSystem::CyberpunkRed.package_roots(&installed);
    assert_eq!(cpr.corpus, root.join("data/cyberpunk-red/corpus"), "the CPR corpus root moved");
    assert!(
        cpr.corpus.join("LICENSE.json").is_file(),
        "the Cyberpunk RED corpus root resolves under the packaged root but carries no LICENSE.json"
    );
    assert_eq!(
        codex::rules_core::rules_data_package::runtime_package_root(),
        root.join("data/rules_tables"),
        "the rules-table package is not read from the packaged root"
    );

    the_cyberpunk_corpus_and_a_starter_sheet_load_from_the_packaged_root(&cpr.corpus);
}

/// SD-43 E2.4 (`decisions.md §8`): `bundle.resources` maps the rest and recovery table to the path
/// the engine reads under its data root, and the bundled file parses. (No data root is installed
/// here: the test above holds the process's one `set_data_root` and loads the table through it.)
#[test]
fn the_rest_and_recovery_table_is_bundled_at_the_path_the_engine_reads() {
    let conf: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(src_tauri().join("tauri.conf.json")).unwrap()).unwrap();
    let resources = conf["bundle"]["resources"].as_object().expect("bundle.resources is a map");
    let source = resources
        .iter()
        .find(|(_, dest)| dest.as_str() == Some(REST_TABLE_PATH))
        .map(|(source, _)| source.clone())
        .unwrap_or_else(|| panic!("tauri.conf.json bundles nothing at {REST_TABLE_PATH}"));
    let text = fs::read_to_string(src_tauri().join(&source)).unwrap_or_else(|e| panic!("bundled {source}: {e}"));
    let rows = parse_rest_table(&text).expect("the bundled rest table parses");
    assert!(!rows.is_empty(), "the bundled rest table holds rows");
}

/// Nyx Calder, the Complete Package Netrunner starter (`cpr_adapter::starter_requests`), as the
/// Create screen saves her: `cpr_character_input.txt` and `cpr_sheet_choices.txt` exactly as
/// the starter restore writes them.
const NYX_INPUT: &str = "\
stat.int = 7
stat.ref = 6
stat.dex = 6
stat.tech = 7
stat.cool = 6
stat.will = 5
stat.luck = 6
stat.move = 6
stat.body = 6
stat.emp = 7
";

const NYX_CHOICES: &str = "\
role = Netrunner
role.rank = 4
skill.Athletics = 2
skill.Brawling = 2
skill.Concentration = 4
skill.Conversation = 2
skill.Education = 4
skill.Evasion = 4
skill.First Aid = 2
skill.Human Perception = 2
skill.Language (Streetslang) = 2
skill.Local Expert (Your Home) = 4
skill.Perception = 4
skill.Persuasion = 2
skill.Stealth = 4
skill.Basic Tech = 6
skill.Conceal/Reveal Object = 4
skill.Cryptography = 4
skill.Cybertech = 6
skill.Electronics/Security Tech = 6
skill.Handgun = 6
skill.Library Search = 6
skill.Streetwise = 4
skill.Language (English) = 4
armor.body = Light Armorjack
armor.head = Light Armorjack
cyberware = Neural Link
cyberware = Interface Plugs
weapon = Heavy Pistol
deck = Cyberdeck (Standard Quality)
deck.program = Sword
deck.program = Sword
deck.program = Armor
deck.program = Worm
deck.program = See Ya
deck.program = Eraser
cash = 460
ammo = 50 Basic H Pistol Ammunition
";

/// Every Cyberpunk RED file the engine and the Create screen read sits under the packaged corpus
/// root and parses, and one starter's whole sheet composes from that root alone.
fn the_cyberpunk_corpus_and_a_starter_sheet_load_from_the_packaged_root(corpus: &Path) {
    use codex::rules_core::cpr::input::{parse_cpr_character_input, parse_cpr_sheet_choices};
    use codex::rules_core::cpr::sheet::{compose_sheet, CprSheetCatalogs};

    // The manifest names every per-kind file the corpus carries; each one must be in the bundle
    // and readable as the record list the engine deserialises.
    let manifest: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(corpus.join("MANIFEST.json")).expect("MANIFEST.json is bundled under the packaged root"),
    )
    .expect("MANIFEST.json parses");
    let kinds = manifest["kinds"].as_array().expect("MANIFEST.json lists its kinds");
    assert!(!kinds.is_empty(), "MANIFEST.json under the packaged root lists no kinds");
    let mut expected_files: Vec<String> =
        kinds.iter().map(|k| k["file"].as_str().expect("every kind names its file").to_owned()).collect();
    for file in &expected_files {
        let text = fs::read_to_string(corpus.join(file))
            .unwrap_or_else(|e| panic!("the Cyberpunk RED corpus file {file} is not readable under the packaged root: {e}"));
        let records: serde_json::Value =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file} under the packaged root does not parse: {e}"));
        assert!(records.is_array(), "{file} under the packaged root is not a record list");
    }
    // Nothing the bundle carries is outside the manifest (plus the manifest and the licence).
    expected_files.extend(["LICENSE.json".to_owned(), "MANIFEST.json".to_owned()]);
    expected_files.sort();
    let mut bundled: Vec<String> = fs::read_dir(corpus)
        .expect("the packaged CPR corpus root is a directory")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8 name"))
        .collect();
    bundled.sort();
    assert_eq!(bundled, expected_files, "the packaged CPR corpus and its MANIFEST.json disagree");

    // One starter computed under the packaged root: every catalog the sheet reads, then the sheet.
    let catalogs = CprSheetCatalogs::load(corpus).expect("every CPR sheet catalog loads from the packaged root");
    let input = parse_cpr_character_input(NYX_INPUT).expect("Nyx Calder's saved STATs parse");
    let choices = parse_cpr_sheet_choices(NYX_CHOICES).expect("Nyx Calder's saved choices parse");
    let sheet = compose_sheet(&catalogs, &input, &choices).expect("Nyx Calder's sheet composes under the packaged root");

    assert!(
        sheet.rows.iter().all(|r| r.id.starts_with("cpr.")),
        "a CPR sheet row does not carry a cpr. id"
    );
    assert_eq!(sheet.rows.len(), 213, "Nyx Calder's sheet has a different row count under the packaged root");
    let value = |id: &str| {
        sheet.rows.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("Nyx Calder's sheet has no row {id}")).value
    };
    // The figures `artifacts/epic_7/cpr-seed-builds.md` derives for her.
    for (id, expected) in [
        ("cpr.derived.hit_points", 40),
        ("cpr.derived.humanity_current", 56),
        ("cpr.derived.emp_current", 5),
        ("cpr.role.netrunner.rank", 4),
        ("cpr.skill.handgun", 12),
        ("cpr.netrunning.net_actions", 3),
        ("cpr.netrunning.deck_slots_used", 6),
        ("cpr.netrunning.deck_slots_available", 7),
        ("cpr.cash", 460),
    ] {
        assert_eq!(value(id), expected, "Nyx Calder's {id} under the packaged root");
    }
}

/// What a packaged app carries outside `bundle.resources`: the `.pcg` import sidecar and the
/// print assets (`decisions.md §25`). The sidecar is an `externalBin` named only in
/// `tauri.sidecar.json`, passed at bundling, because `tauri-build` refuses a missing `externalBin`
/// and a plain `cargo build` has none. The four Liberation Sans faces and the two Typst templates are
/// compiled into the binary (`print/typst.rs`), so no installer needs them as resources; a face or
/// template left out of the `include_*!` list would print without it.
#[test]
fn the_sidecar_and_the_print_assets_reach_every_installer() {
    let read = |relative: &str| {
        fs::read_to_string(src_tauri().join(relative)).unwrap_or_else(|e| panic!("cannot read {relative}: {e}"))
    };

    // The sidecar config names exactly the import binary, and only it carries an `externalBin`.
    let sidecar: serde_json::Value =
        serde_json::from_str(&read("tauri.sidecar.json")).expect("tauri.sidecar.json parses");
    assert_eq!(
        sidecar["bundle"]["externalBin"],
        serde_json::json!(["binaries/pcg_import"]),
        "tauri.sidecar.json does not bundle the pcg_import sidecar"
    );
    let conf: serde_json::Value = serde_json::from_str(&read("tauri.conf.json")).expect("tauri.conf.json parses");
    assert!(
        conf["bundle"].get("externalBin").is_none(),
        "tauri.conf.json names an externalBin: every plain cargo build would fail on the missing binary"
    );

    // The bundled name is a binary the ingest crate builds and the name the app looks up beside itself.
    assert!(
        src_tauri().join("../../../crates/codex-ingest/src/bin/pcg_import.rs").is_file(),
        "codex-ingest builds no pcg_import binary for the sidecar"
    );
    assert!(
        read("src/character_hub.rs").contains(r#"format!("pcg_import{}", std::env::consts::EXE_SUFFIX)"#),
        "the app does not look up the sidecar under the name tauri.sidecar.json installs"
    );

    // Every release job builds the binary under its target-triple name and bundles with the config.
    let workflow = read("../../../.github/workflows/publish-tester-release.yml");
    let builds: Vec<&str> = workflow.lines().filter(|l| l.contains("npx tauri build")).collect();
    assert_eq!(builds.len(), 3, "publish-tester-release.yml has {} tauri build jobs, not Linux, macOS and Windows", builds.len());
    for line in &builds {
        assert!(
            line.contains("--config src-tauri/tauri.sidecar.json"),
            "a release job bundles without the sidecar config: {}",
            line.trim()
        );
    }
    let copies = workflow
        .lines()
        .filter(|l| l.trim_start().starts_with("cp ") && l.contains("apps/desktop/src-tauri/binaries/pcg_import-"))
        .count();
    assert_eq!(copies, builds.len(), "a release job bundles without placing the pcg_import-<triple> binary");

    // Every font face, template and game-system logo (SD-41 `decisions.md §35` Q10) on disk is
    // compiled in, and every compiled-in path exists.
    let typst = read("src/print/typst.rs");
    let compiled: Vec<String> = typst
        .split("include_")
        .skip(1)
        .filter_map(|rest| rest.split('"').nth(1))
        .filter_map(|path| path.strip_prefix("../../"))
        .map(str::to_owned)
        .collect();
    let mut on_disk: Vec<String> = Vec::new();
    for (dir, extension) in [("resources/fonts", "ttf"), ("resources/print", "typ"), ("resources/print/looks", "typ"), ("resources/print/logos", "png")] {
        for entry in fs::read_dir(src_tauri().join(dir)).unwrap_or_else(|e| panic!("cannot list {dir}: {e}")) {
            let path = entry.expect("entry").path();
            if path.extension().and_then(|e| e.to_str()) == Some(extension) {
                on_disk.push(format!("{dir}/{}", path.file_name().unwrap().to_str().unwrap()));
            }
        }
    }
    on_disk.sort();
    let mut compiled_sorted = compiled.clone();
    compiled_sorted.sort();
    assert_eq!(compiled_sorted, on_disk, "print/typst.rs does not compile in exactly the fonts, templates and logos on disk");
    let looks = on_disk.iter().filter(|path| path.starts_with("resources/print/looks/")).count();
    assert!(looks >= 1, "the block looks: at least the table look is compiled in");
    let logos: Vec<&str> = on_disk.iter().filter(|path| path.starts_with("resources/print/logos/")).map(String::as_str).collect();
    assert_eq!(
        logos,
        ["resources/print/logos/cpr.png", "resources/print/logos/pf1e.png", "resources/print/logos/sf1e.png"],
        "the Cyberpunk RED, Pathfinder and Starfinder logos are compiled in"
    );
    assert!(src_tauri().join("resources/print/logos/SOURCES.md").is_file(), "the logos' sources are cited beside them");
    assert_eq!(on_disk.len(), 6 + logos.len() + looks, "four Liberation Sans faces, the frame and the dispatcher, the logos and the {looks} looks");
}
