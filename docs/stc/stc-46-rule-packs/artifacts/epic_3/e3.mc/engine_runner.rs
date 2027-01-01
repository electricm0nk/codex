// Evidence only (E3.MC): the engine's pack_rows on a pack source folder and a character file; prints
// rows, error lines and the error text, tab-separated. die_probe.py runs it beside the checker binary; cap_probe.py reads one row.
// Build it as a one-file crate outside the repo: a Cargo.toml with edition 2024, an empty [workspace] table,
// and the dependencies formula-sheet (path = <repo>/crates/formula-sheet) and serde_json = "1".
use formula_sheet::{Character, pack_rows};
use serde_json::Value;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut files: Vec<_> = std::fs::read_dir(&a[1]).unwrap().map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json") && !p.ends_with("MANIFEST.json")).collect();
    files.sort();
    let records: Vec<Value> = files.iter().flat_map(|p| {
        let v: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
        v.as_array().cloned().unwrap_or_default()
    }).collect();
    let e: Value = serde_json::from_slice(&std::fs::read(&a[2]).unwrap()).unwrap();
    let c: Character = serde_json::from_value(e["character"].clone()).unwrap();
    let s = pack_rows(&records, &c);
    // With a third argument: print that row as JSON (cap_probe.py). Else the counts (die_probe.py).
    if let Some(id) = a.get(3) {
        let r = s.rows.iter().find(|r| &r.id == id).expect("the row");
        println!("{}", serde_json::to_string(r).unwrap());
        return;
    }
    println!("{}\t{}\t{}", s.rows.len(), s.errors.len(), s.errors.join(" | "));
}
