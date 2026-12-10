//! Embeds every `*.schema.json` under docs/packs/schema at build time, so a
//! schema added or changed there changes the checker without a code change.

use std::path::{Path, PathBuf};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("docs/packs/schema is readable") {
        let path = entry.expect("a schema folder entry").path();
        if path.is_dir() {
            walk(&path, out);
        } else if path.to_string_lossy().ends_with(".schema.json") {
            out.push(path);
        }
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/packs/schema");
    // A directory here makes cargo rerun on any change beneath it.
    println!("cargo::rerun-if-changed={}", root.display());
    let mut paths = Vec::new();
    walk(&root, &mut paths);
    paths.sort();
    let mut code = String::from("&[\n");
    for path in &paths {
        let rel = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let abs = path.canonicalize().expect("a schema path");
        code.push_str(&format!(
            "    ({rel:?}, include_str!({:?})),\n",
            abs.display().to_string()
        ));
    }
    code.push(']');
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("schemas.rs");
    std::fs::write(out, code).expect("OUT_DIR is writable");
}
