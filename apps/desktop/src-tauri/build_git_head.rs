/// The file git rewrites when this checkout's HEAD moves (checkout, switch, detached commit), as an
/// absolute path. In a plain checkout that is `<repo>/.git/HEAD`; in a git worktree `.git` is a file
/// and HEAD lives under `<repo>/.git/worktrees/<name>/`, so ask git rather than build the path.
/// None outside a git checkout (e.g. a source tarball).
pub fn git_head_path() -> Option<std::path::PathBuf> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--git-path", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let relative = String::from_utf8(output.stdout).ok()?;
    let head = std::env::current_dir().ok()?.join(relative.trim());
    head.is_file().then_some(head)
}
