//! The build script embeds `CODEX_GIT_SHA` and asks cargo to re-run it when the file below changes.
//! A watched path that does not exist makes cargo re-run the build script, and so recompile this
//! crate, on every build — which is what happened in every git worktree, where `.git` is a file.
//! Integration tests run with the package root as the working directory, as the build script does.

#[path = "../build_git_head.rs"]
mod build_git_head;

#[test]
fn watched_git_head_exists() {
    let head = build_git_head::git_head_path().expect("this crate is built from a git checkout");
    assert!(head.is_file(), "build script watches {}, which is not a file", head.display());
}

#[test]
fn watched_git_head_is_the_file_git_reports() {
    let head = build_git_head::git_head_path().expect("this crate is built from a git checkout");
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--git-path", "HEAD"])
        .output()
        .expect("git runs");
    let reported = String::from_utf8(output.stdout).expect("utf-8");
    let reported = std::env::current_dir().expect("cwd").join(reported.trim());
    assert_eq!(
        std::fs::canonicalize(&head).ok(),
        std::fs::canonicalize(&reported).ok(),
        "build script watches {}, git's HEAD is {}",
        head.display(),
        reported.display()
    );
}
