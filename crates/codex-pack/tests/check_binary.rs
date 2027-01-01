//! `codex-pack-check <file-or-src-dir>` prints the checker's report and exits non-zero on
//! any error. A source folder is built into a pack first, the way a pack repo's build does.
//! The packs here are the invented example (docs/packs/example) and copies of it.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/packs/example")
}

/// `cargo test` sets the binary's path; `cargo clippy --tests` builds no binary and sets
/// none, so the test then looks beside its own `deps` folder, where cargo puts the binary.
fn binary() -> Command {
    let path = option_env!("CARGO_BIN_EXE_codex-pack-check")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let exe = std::env::current_exe().unwrap();
            let dir = exe.parent().and_then(Path::parent).unwrap();
            dir.join(format!("codex-pack-check{}", std::env::consts::EXE_SUFFIX))
        });
    Command::new(path)
}

fn run(arg: &Path) -> Output {
    binary().arg(arg).output().expect("the binary runs")
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let dest = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &dest);
        } else {
            std::fs::copy(&path, &dest).unwrap();
        }
    }
}

/// A fresh copy of the example pack under the test's scratch folder.
fn example_copy(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example(), &dir);
    dir
}

#[test]
fn check_binary_passes_the_example_source_folder() {
    let out = run(&example());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "exit {:?}\n{stdout}", out.status);
    assert!(stdout.is_empty(), "{stdout}");
    assert!(String::from_utf8_lossy(&out.stderr).ends_with(": 0 errors\n"));
}

#[test]
fn check_binary_passes_a_built_pack_file() {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("example.codexpack");
    std::fs::write(&file, codex_pack::build(&example()).unwrap()).unwrap();
    let out = run(&file);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn check_binary_build_is_byte_for_byte_repeatable() {
    assert_eq!(
        codex_pack::build(&example()).unwrap(),
        codex_pack::build(&example()).unwrap()
    );
}

#[test]
fn check_binary_fails_a_planted_error_copy_with_a_fix_per_line() {
    let dir = example_copy("planted-maker");
    let path = dir.join("MANIFEST.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    manifest["maker"] = serde_json::json!("");
    std::fs::write(&path, manifest.to_string()).unwrap();
    std::fs::write(dir.join("notes.txt"), "not data").unwrap();

    let out = run(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{stdout}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(!lines.is_empty(), "no report lines");
    assert!(lines.iter().all(|l| l.contains(". Fix: ")), "{stdout}");
    // The read refusal stops the pack before its manifest is read.
    assert!(
        lines.iter().any(|l| l.starts_with("notes.txt:")),
        "{stdout}"
    );

    std::fs::remove_file(dir.join("notes.txt")).unwrap();
    let out = run(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{stdout}");
    assert!(
        stdout.lines().any(|l| l.starts_with("MANIFEST.json:")),
        "{stdout}"
    );
}

#[test]
fn check_binary_refuses_a_die_in_an_effect_when_with_one_line() {
    // The engine never rolls, so it cannot decide a condition that holds a die.
    let dir = example_copy("planted-die-when");
    let path = dir.join("track.json");
    let mut tracks: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    tracks[0]["effects"] = serde_json::json!([
        { "target": "Stamina", "op": "add", "value": 1, "when": "d20 >= GRT" }
    ]);
    std::fs::write(&path, tracks.to_string()).unwrap();

    let out = run(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{stdout}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 1, "{stdout}");
    assert!(
        lines[0].starts_with("track.json:Oil:effects/0/when: "),
        "{stdout}"
    );
    assert!(lines[0].contains("no die"), "{stdout}");
    assert!(lines[0].contains(". Fix: "), "{stdout}");
}

#[test]
fn check_binary_reads_a_printed_sentence_opening_with_a_scheme_word_as_words() {
    // A sentence that opens with a scheme word and a colon is printed text; a whole
    // address with no space in it is still one the app would follow.
    let dir = example_copy("planted-scheme-word");
    let path = dir.join("item.json");
    let mut items: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    items[0]["text"] = serde_json::json!("Data: a printed sentence.");
    items[1]["text"] = serde_json::json!("data:text/plain,x");
    std::fs::write(&path, items.to_string()).unwrap();

    let out = run(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{stdout}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 1, "{stdout}");
    assert!(
        lines[0].starts_with("item.json:Coil of Rope:text: the value is a web address."),
        "{stdout}"
    );
}

#[test]
fn check_binary_refuses_a_missing_path_and_no_argument() {
    let out = run(Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("no-such-pack")
        .as_path());
    assert_eq!(out.status.code(), Some(2));
    let out = binary().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn check_binary_passes_the_example_of_rules_1_0_under_newer_rules() {
    // A minor only adds (docs/packs/versions.md): the example as written for 1.0, that is with no
    // sheet form and the 1.0 stamp, still passes the checker of every later 1.x.
    let dir = std::env::temp_dir().join(format!("codex-pack-example-1-0-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_tree(&example(), &dir);
    std::fs::remove_dir_all(dir.join("form")).unwrap();
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("MANIFEST.json")).unwrap()).unwrap();
    manifest["rules_version"] = "1.0".into();
    std::fs::write(dir.join("MANIFEST.json"), serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
    assert!(codex_pack::RULES_VERSION > (1, 0) && codex_pack::RULES_VERSION.0 == 1);
    let pack = codex_pack::read(&codex_pack::build(&dir).unwrap()).expect("the example reads");
    assert_eq!(codex_pack::check(&pack).lines, Vec::<String>::new());
    std::fs::remove_dir_all(&dir).unwrap();
}

fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_tree(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

#[test]
fn check_binary_passes_the_example_with_a_sheet_form_and_its_field_map() {
    let dir = example_copy("with-form");
    std::fs::create_dir_all(dir.join("form")).unwrap();
    // Built here, not a file of the repo.
    std::fs::write(dir.join(codex_pack::FORM), common::clean_form()).unwrap();
    let map = serde_json::json!({ "fields": {
        "Box 1": { "row": "Grit" },
        "Box 2": { "track": { "kind": "track", "name": "Oil" } },
        "Box 3": { "kinds": ["item"] }
    } });
    std::fs::write(dir.join(codex_pack::FORM_MAP), map.to_string()).unwrap();
    let out = run(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "exit {:?}\n{stdout}", out.status);
}

#[test]
fn check_binary_refuses_the_whole_pack_for_a_form_with_a_script_naming_the_form_and_a_fix() {
    let dir = example_copy("with-unsafe-form");
    std::fs::create_dir_all(dir.join("form")).unwrap();
    let mut form = common::Form::new(&["Box 1"]);
    let at = form.catalog;
    form.set(
        at,
        "OpenAction",
        lopdf::dictionary! { "S" => "JavaScript", "JS" => lopdf::Object::string_literal("app.alert(1)") },
    );
    std::fs::write(dir.join(codex_pack::FORM), form.bytes()).unwrap();
    let out = run(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{stdout}");
    let lines: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("form/sheet.pdf::: "))
        .collect();
    assert_eq!(lines.len(), 2, "a script and an open action: {stdout}");
    assert!(lines.iter().all(|l| l.contains(". Fix: ")), "{stdout}");
}
