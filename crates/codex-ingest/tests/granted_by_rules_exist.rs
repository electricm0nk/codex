//! Every `granted_by` entry of the generated sheet-rule packages that names a rule
//! (`{"by":{"Rule":"<id>"}}`) names a rule the package holds. A companion modifier is granted by
//! each race a `COMPANIONLIST:<role>|<race,...>` names; a bare name no rule carries
//! (`companion_boar` for `core_rulebook:companion:companion_boar`, or `racetype_companion` for
//! `RACETYPE=Companion`) is a grant that points at nothing, and the follower never holds the
//! modifier.
//!
//! Reads the packages on disk (`data/sheet_rules`, `data/starfinder-1e/sheet_rules`), kept fresh
//! by `sheet_rule_convert --check`, so it holds the converter's output.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            json_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "json") {
            out.push(path);
        }
    }
}

/// `(rule ids, (file, rule id, granter id) for each Rule granter)` of one package.
fn package(rel: &str) -> (BTreeSet<String>, Vec<(String, String, String)>) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
    let mut files = Vec::new();
    json_files(&dir, &mut files);
    let (mut ids, mut grants) = (BTreeSet::new(), Vec::new());
    for path in files {
        let Ok(Value::Array(rules)) = serde_json::from_str::<Value>(&std::fs::read_to_string(&path).expect("reads")) else { continue };
        for rule in rules {
            let Some(id) = rule["id"].as_str() else { continue };
            ids.insert(id.to_string());
            for g in rule["granted_by"].as_array().into_iter().flatten() {
                if let Some(by) = g["by"]["Rule"].as_str() {
                    grants.push((path.display().to_string(), id.to_string(), by.to_string()));
                }
            }
        }
    }
    (ids, grants)
}

fn assert_granters_exist(rel: &str) {
    let (ids, grants) = package(rel);
    assert!(!grants.is_empty(), "{rel}: no Rule granter read; the package path is wrong");
    let dangling: Vec<_> = grants.iter().filter(|(_, _, by)| !ids.contains(by)).collect();
    let names: BTreeSet<&str> = dangling.iter().map(|(_, _, by)| by.as_str()).collect();
    assert!(
        dangling.is_empty(),
        "{rel}: {} of {} Rule granters name no rule ({} distinct, first {:?}); first: {:?}",
        dangling.len(),
        grants.len(),
        names.len(),
        names.iter().take(10).collect::<Vec<_>>(),
        dangling.first()
    );
}

#[test]
fn every_rule_granter_of_the_pf_package_is_a_rule() {
    assert_granters_exist("data/sheet_rules");
}

#[test]
fn every_rule_granter_of_the_sf_package_is_a_rule() {
    assert_granters_exist("data/starfinder-1e/sheet_rules");
}
