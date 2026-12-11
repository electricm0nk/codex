// Probe: the engine row of the value one picked record targets, before/after. Prints counts and field names only.
use formula_sheet::{Character, pack_rows};
use serde_json::Value;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, list, pick, id) = (&a[1], &a[2], &a[3], &a[4]);
    let mut recs = vec![];
    for e in std::fs::read_dir(format!("{dir}/src")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "json") && !p.ends_with("MANIFEST.json") {
            let v: Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
            recs.extend(v.as_array().cloned().unwrap_or_default());
        }
    }
    let mut c = Character::default();
    c.picks.insert(list.clone(), vec![pick.clone()]);
    let base = pack_rows(&recs, &Character::default());
    let with = pack_rows(&recs, &c);
    for (label, s) in [("not picked", &base), ("picked", &with)] {
        match s.rows.iter().find(|r| &r.id == id) {
            Some(r) => println!("{label}: row present; parts {}; part labels {:?}", r.parts.len(),
                r.parts.iter().map(|p| if p.label.contains(pick.as_str()) { "<the picked record>" } else { "other" }).collect::<Vec<_>>()),
            None => println!("{label}: no row; errors {}", s.errors.len()),
        }
    }
    if std::env::var("PROBE_ERRORS").is_ok() { for e in &base.errors { if e.contains("Armor") { eprintln!("{e}"); } } }
    let changed = base.rows.iter().find(|r| &r.id == id).map(|r| &r.value) != with.rows.iter().find(|r| &r.id == id).map(|r| &r.value);
    println!("row value changed by the pick: {changed}");
}
