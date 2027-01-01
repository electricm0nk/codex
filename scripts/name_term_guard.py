#!/usr/bin/env python3
"""Name guard: fail on a guarded word in new work, holding only the words' hashes.

scripts/name_term_hashes.txt holds the SHA-256 (hex) of lowercased ASCII-letter
tokens; the words themselves never enter the repo. Text is split into runs of
letters, camelCase runs are split into words, each word is lowercased, and each
word and each pair of adjacent words written together is hashed and checked.
Output names a file and line, never the word.

Usage:
  name_term_guard.py [FOLDER ...]              scan the new folders (default below); a missing one is skipped
  name_term_guard.py --scan-stdin              scan a diff (or `git log -p`) on stdin: added lines and messages;
                                               text with no diff line in it is refused (exit 2), not scanned as 0 lines
  name_term_guard.py --scan-stdin --plain      scan every line of plain text on stdin
  name_term_guard.py --scan-stdin --token-shapes   also fail on any stdin line shaped like a GitHub token
Exit: 0 clean, 1 a hit, 2 a usage or hash-list error.
"""

import argparse
import hashlib
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
# The pack path's new folders. Files that name a game today are not scanned (new work only).
NEW_FOLDERS = [
    "crates/codex-pack",
    "crates/formula-sheet",
    "apps/desktop/src-tauri/src/packs",
    "apps/desktop/src/packs",
    "docs/packs",
]
# SHA-256 of the exact path of each file whose added lines are not scanned: one rules record of a licensed
# equipment book whose own title word is a guarded word (the path holds the word, so only its hash is kept).
# The same word anywhere else still fails.
_ALLOWED_BUILTIN = {"282f904d5bea61e1c6976efdf42c62402a8ef947bac2addef2933230a3c9dd54"}
# More exact files, one SHA-256 of an exact repo-relative path per line (no folder rule, no pattern): the files of
# the parked system data that an operator ruling allows (the ruling and its date are the file's comment line).
ALLOWED_PATHS_FILE = REPO_ROOT / "scripts/name_term_allowed_path_hashes.txt"


def load_allowed_paths(path):
    """The path hashes of an allow file; a missing file is none; a line that is not SHA-256 hex is an error."""
    try:
        lines = Path(path).read_text().splitlines()
    except FileNotFoundError:
        return set()
    hashes = {l.strip().lower() for l in lines if l.strip() and not l.lstrip().startswith("#")}
    bad = [h for h in hashes if not re.fullmatch(r"[0-9a-f]{64}", h)]
    if bad:
        raise ValueError(f"{path}: {len(bad)} lines not SHA-256 hex")
    return hashes


ALLOWED_PATH_HASHES = _ALLOWED_BUILTIN | load_allowed_paths(ALLOWED_PATHS_FILE)
SKIP_DIRS = {"node_modules", "target", ".git"}

LETTER_RUN = re.compile(r"[A-Za-z]+")
CAMEL_WORD = re.compile(r"[A-Z]+(?![a-z])|[A-Z]?[a-z]+")
TOKEN_SHAPE = re.compile(r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})")
HUNK = re.compile(r"^@@ ")
# shortcut: any one of these lines makes stdin a diff; plain text with a line starting "+" passes as a diff. Use --plain for plain text.
DIFF_LINE = re.compile(r"^(\+|@@ |diff --git |commit [0-9a-f]{7,})")


def words(text):
    return [w.lower() for run in LETTER_RUN.findall(text) for w in CAMEL_WORD.findall(run)]


def candidates(ws):
    return ws + [a + b for a, b in zip(ws, ws[1:])]


def line_hits(line, hashes):
    """Hash prefixes of guarded candidates on one line (never the word)."""
    found = []
    for c in candidates(words(line)):
        h = hashlib.sha256(c.encode()).hexdigest()
        if h in hashes:
            found.append(h[:8])
    return found


def scan_text(text, hashes):
    return [(n, h) for n, line in enumerate(text.splitlines(), 1) for h in line_hits(line, hashes)]


def diff_lines_to_scan(text):
    """Added lines and (outside hunks) indented commit-message lines; not context, removals or headers."""
    out, in_hunk, allowed = [], False, False
    for n, line in enumerate(text.splitlines(), 1):
        if line.startswith("diff --git "):
            allowed = hashlib.sha256(line.rsplit(" b/", 1)[-1].encode()).hexdigest() in ALLOWED_PATH_HASHES
            in_hunk = False
            continue
        if allowed and (in_hunk or HUNK.match(line)):
            if HUNK.match(line) or line[:1] in (" ", "+", "-", "\\"):
                in_hunk = True
                continue
            allowed = in_hunk = False  # a commit header of a log stream ends the allowed file's own hunk
        if HUNK.match(line):
            in_hunk = True
            continue
        if in_hunk and not line[:1] in (" ", "+", "-", "\\"):
            in_hunk = False
        if line.startswith("+") and not line.startswith("+++ "):
            out.append((n, line[1:]))
        elif not in_hunk and line.startswith("    "):
            out.append((n, line))
    return out


def scan_diff(text, hashes):
    return [(n, h) for n, line in diff_lines_to_scan(text) for h in line_hits(line, hashes)]


def token_shapes(text):
    """Every line (removals too: a key once committed is leaked). Reports the line, never the token."""
    return [(n, "token") for n, line in enumerate(text.splitlines(), 1) if TOKEN_SHAPE.search(line)]


def load_hashes(path):
    hashes = {l.strip().lower() for l in Path(path).read_text().splitlines()
              if l.strip() and not l.lstrip().startswith("#")}
    bad = [h for h in hashes if not re.fullmatch(r"[0-9a-f]{64}", h)]
    if bad or not hashes:
        raise ValueError(f"{path}: {len(hashes)} hashes, {len(bad)} not SHA-256 hex")
    return hashes


def scan_folders(root, folders, hashes):
    present, files, hits = 0, 0, []
    for folder in folders:
        base = root / folder
        if not base.is_dir():
            continue
        present += 1
        for p in sorted(base.rglob("*")):
            if not p.is_file() or SKIP_DIRS.intersection(p.relative_to(root).parts):
                continue
            files += 1
            rel = p.relative_to(root).as_posix()
            name_hits = line_hits(rel, hashes)
            if name_hits:  # the path itself holds the word: name it by its hash, never by its text
                rel = f"{folder}/<path sha256 {hashlib.sha256(rel.encode()).hexdigest()[:12]}>"
            hits += [(rel, 0, h) for h in name_hits]
            text = p.read_bytes().decode("utf-8", errors="ignore")
            hits += [(rel, n, h) for n, h in scan_text(text, hashes)]
    return present, files, hits


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("folders", nargs="*", help="folders relative to --root (default: the new folders)")
    ap.add_argument("--root", default=str(REPO_ROOT))
    ap.add_argument("--hashes", default=str(REPO_ROOT / "scripts/name_term_hashes.txt"))
    ap.add_argument("--scan-stdin", action="store_true", help="scan a diff read from stdin")
    ap.add_argument("--token-shapes", action="store_true", help="with --scan-stdin: fail on GitHub-token-shaped text")
    ap.add_argument("--plain", action="store_true", help="with --scan-stdin: scan every line, not only diff lines")
    args = ap.parse_args(argv)
    if args.plain and not args.scan_stdin:
        ap.error("--plain needs --scan-stdin")
    if args.token_shapes and not args.scan_stdin:
        ap.error("--token-shapes needs --scan-stdin")
    try:
        hashes = load_hashes(args.hashes)
    except (OSError, ValueError) as e:
        print(f"Error: hash list: {e}", file=sys.stderr)
        return 2

    if args.scan_stdin:
        text = sys.stdin.read()
        if text.strip() and not args.plain and not any(DIFF_LINE.match(l) for l in text.splitlines()):
            print("Error: stdin has lines and none is a diff line; scanned 0 lines. Add --plain to scan plain text.", file=sys.stderr)
            return 2
        hits = [(n, f"guarded word (hash {h})") for n, h in (scan_text(text, hashes) if args.plain else scan_diff(text, hashes))]
        if args.token_shapes:
            hits += [(n, "token shape") for n, _ in token_shapes(text)]
        for n, what in sorted(hits):
            print(f"FAIL name-terms: {what} at stdin:{n}")
        print(f"name-terms: stdin {len(text.splitlines())} lines, {len(hits)} hits")
        return 1 if hits else 0

    folders = args.folders or NEW_FOLDERS
    present, files, hits = scan_folders(Path(args.root), folders, hashes)
    for rel, n, h in hits:
        print(f"FAIL name-terms: guarded word (hash {h}) at {rel}:{n}" + (" (file name)" if n == 0 else ""))
    print(f"name-terms: {present} of {len(folders)} folders present, {files} files scanned, {len(hits)} hits")
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
