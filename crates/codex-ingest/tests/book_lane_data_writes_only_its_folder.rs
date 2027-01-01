//! `book_lane_data` (the Rust part of `scripts/book_lane.py run`) on a copy of one held book folder: it writes the
//! book's `_settled/` bundle inside `--out` and changes no file of the repo it reads. Skips, never false-passes,
//! without the pinned PCGen checkout.

use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(e.file_name()));
        } else {
            std::fs::copy(&p, to.join(e.file_name())).unwrap();
        }
    }
}

fn status(repo: &Path) -> String {
    String::from_utf8(Command::new("git").arg("-C").arg(repo).args(["status", "--porcelain"]).output().unwrap().stdout).unwrap()
}

#[test]
fn book_lane_data_writes_the_settled_bundle_inside_its_out_folder_only() {
    let (Ok(data), Ok(_)) = (std::env::var("PCGEN_CORPUS_ROOT"), std::env::var("PCGEN_REPO_DIR")) else {
        eprintln!("skipping: no pinned PCGen checkout (PCGEN_CORPUS_ROOT, PCGEN_REPO_DIR)");
        return;
    };
    let book = "pathfinder_society_field_guide";
    let rel = "pathfinder/paizo/campaign_setting/pathfinder_society_field_guide";
    if !Path::new(&data).join(rel).is_dir() {
        eprintln!("skipping: {rel} absent from the oracle");
        return;
    }
    let repo = codex_ingest::repo_root();
    let before = status(&repo);
    let tmp = std::env::temp_dir().join(format!("book_lane_data_test_{}", std::process::id()));
    let out: PathBuf = tmp.join(book);
    let _ = std::fs::remove_dir_all(&tmp);
    copy_dir(&repo.join("data/corpus").join(book), &out);
    std::fs::remove_dir_all(out.join("_settled")).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_book_lane_data"))
        .arg("--repo").arg(&repo).args(["--book", book, "--pcgen-path", rel]).arg("--out").arg(&out)
        .output()
        .unwrap();
    let settled = out.join("_settled/equipment.json").is_file();
    std::fs::remove_dir_all(&tmp).unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    assert!(settled, "the book's equipment records give a settled bundle inside --out");
    assert_eq!(status(&repo), before, "book_lane_data changed a file of the repo it read");
}

/// A3 (system lane 35e): `--game-mode <folder>` names the game mode under `system/gameModes/` whose ability
/// categories the member typing reads; an unknown one is refused by name, and `35e` is read on an empty book folder.
#[test]
fn book_lane_data_reads_the_game_mode_it_is_given() {
    let (Ok(_), Ok(pcgen)) = (std::env::var("PCGEN_CORPUS_ROOT"), std::env::var("PCGEN_REPO_DIR")) else {
        eprintln!("skipping: no pinned PCGen checkout (PCGEN_CORPUS_ROOT, PCGEN_REPO_DIR)");
        return;
    };
    if !Path::new(&pcgen).join("system/gameModes/35e").is_dir() {
        eprintln!("skipping: system/gameModes/35e absent from the oracle");
        return;
    }
    let repo = codex_ingest::repo_root();
    let before = status(&repo);
    let book = "35e_game_mode_probe";
    let tmp = std::env::temp_dir().join(format!("book_lane_data_gm_{}", std::process::id()));
    let out = tmp.join(book);
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&out).unwrap();
    let run = |mode: &str| {
        Command::new(env!("CARGO_BIN_EXE_book_lane_data"))
            .arg("--repo").arg(&repo)
            .args(["--book", book, "--pcgen-path", "35e/wizards_of_the_coast/rsrd/basics/_rsrd_basics.pcc", "--game-mode", mode])
            .arg("--out").arg(&out)
            .output()
            .unwrap()
    };
    let bad = run("No_Such_Mode");
    let good = run("35e");
    std::fs::remove_dir_all(&tmp).unwrap();
    assert!(!bad.status.success(), "an unknown game mode must be refused");
    assert!(String::from_utf8_lossy(&bad.stderr).contains("No_Such_Mode"), "{}", String::from_utf8_lossy(&bad.stderr));
    assert!(good.status.success(), "{}", String::from_utf8_lossy(&good.stderr));
    assert_eq!(status(&repo), before, "book_lane_data changed a file of the repo it read");
}
