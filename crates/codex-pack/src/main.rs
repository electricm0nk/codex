//! `codex-pack-check <file-or-src-dir>`: prints the checker's report, one line per
//! error with its fix, and exits 1 on any error (2 when the path cannot be read). A
//! folder is built into a pack first, the way a pack repo's build does.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [arg] = args.as_slice() else {
        eprintln!("usage: codex-pack-check <file.codexpack | pack source folder>");
        return ExitCode::from(2);
    };
    let path = Path::new(arg);
    let bytes = if path.is_dir() {
        codex_pack::build(path)
    } else {
        std::fs::read(path)
    };
    let bytes = match bytes {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return ExitCode::from(2);
        }
    };
    let lines = match codex_pack::read(&bytes) {
        Err(errors) => errors.iter().map(ToString::to_string).collect(),
        Ok(pack) => codex_pack::check(&pack).lines,
    };
    for line in &lines {
        println!("{line}");
    }
    eprintln!("{}: {} errors", path.display(), lines.len());
    if lines.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
