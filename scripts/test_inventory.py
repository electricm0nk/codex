#!/usr/bin/env python3
"""Test census: `census` prints one `path<TAB>kind` row per test unit (tracked files only, archived-tests/ excluded).

Kinds: rust-tests-dir, rust-src (file holds #[test] / #[tokio::test]), frontend (*.test.{ts,tsx,mjs,js}),
python (test_*.py, *_test.py), shell (test_*.sh, test-*.sh, *.test.sh, *_test.sh).
"""
import re, subprocess, sys

RUST_ATTR = re.compile(rb"#\[(tokio::)?test\]")
FRONTEND = re.compile(r"\.test\.(ts|tsx|mjs|js)$")
PYTHON = re.compile(r"^test_.*\.py$|_test\.py$")
SHELL = re.compile(r"^test[_-].*\.sh$|\.test\.sh$|_test\.sh$")
TESTS_DIR = re.compile(r"(^|/)tests?/")
ARCHIVE = "archived-tests/"  # retired tests, kept to read, never run or counted


def kind(path):
    name = path.rsplit("/", 1)[-1]
    if path.endswith(".rs"):
        with open(path, "rb") as f:
            if RUST_ATTR.search(f.read()):
                return "rust-tests-dir" if TESTS_DIR.search(path) else "rust-src"
        return None
    if FRONTEND.search(path):
        return "frontend"
    if PYTHON.search(name):
        return "python"
    if SHELL.search(name):
        return "shell"
    return None


def census():
    files = subprocess.run(["git", "ls-files", "-z"], check=True, capture_output=True).stdout.decode().split("\0")
    for p in filter(None, files):
        if p.startswith(ARCHIVE):
            continue
        try:
            k = kind(p)
        except OSError:  # tracked but absent or a dangling symlink
            continue
        if k:
            print(f"{p}\t{k}")


if __name__ == "__main__":
    if sys.argv[1:] != ["census"]:
        sys.exit("usage: test_inventory.py census")
    census()
