#!/usr/bin/env python3
"""Check that every relative link in docs/**/*.md resolves to a tracked file or folder.

    python3 scripts/check_doc_links.py [--repo-root DIR]

Reads inline links `[t](x)`, images `![t](x)` and reference definitions `[r]: x` in every tracked
Markdown file under docs/. Skips links with a scheme (https:, mailto:), pure anchors (#x), and text
inside code fences or inline code. A target resolves when git tracks it, or tracks a file under it
(a folder link); an untracked file on disk does not count, so the result is the same in CI.
A leading `/` resolves from the repo root. Prints each broken link as `file:line: target`;
exit 1 when any is broken, 0 otherwise.
"""

from __future__ import annotations

import argparse
import posixpath
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote

INLINE = re.compile(r"!?\[[^\]]*\]\(\s*(<[^>]*>|[^)\s]+)")
REFDEF = re.compile(r"^\s{0,3}\[[^\]]+\]:\s*(<[^>]*>|\S+)")
FENCE = re.compile(r"^\s{0,3}(```|~~~)")
INLINE_CODE = re.compile(r"`(?:[^`\n]|\n(?![ \t]*\n))*`")
SCHEME = re.compile(r"^[A-Za-z][A-Za-z0-9+.-]*:")


def tracked(repo_root: Path) -> set[str]:
    out = subprocess.run(["git", "-C", str(repo_root), "ls-files", "-z"], check=True, capture_output=True).stdout
    return {p for p in out.decode("utf-8").split("\0") if p}


def targets(text: str):
    fence = None
    lines = text.splitlines()
    for i, line in enumerate(lines):
        m = FENCE.match(line)
        if m:
            fence = None if fence == m.group(1) else (fence or m.group(1))
            lines[i] = ""
        elif fence:
            lines[i] = ""
    # inline code may wrap onto the next line, never across a blank line; newlines are kept for line numbers
    text = INLINE_CODE.sub(lambda m: "\n" * m.group().count("\n"), "\n".join(lines))
    for n, line in enumerate(text.split("\n"), 1):
        for m in list(INLINE.finditer(line)) + list(filter(None, [REFDEF.match(line)])):
            yield n, m.group(1).strip("<>")


def broken_links(repo_root: Path) -> list[tuple[str, int, str]]:
    files = tracked(repo_root)
    dirs = {posixpath.dirname(p) for p in files}
    dirs |= {d for p in list(dirs) for d in _parents(p)}
    out = []
    for rel in sorted(p for p in files if p.startswith("docs/") and p.endswith(".md")):
        text = (repo_root / rel).read_text(encoding="utf-8", errors="replace")
        for line, raw in targets(text):
            if not raw or raw.startswith("#") or SCHEME.match(raw):
                continue
            path = unquote(raw.split("#", 1)[0].split("?", 1)[0])
            base = "" if path.startswith("/") else posixpath.dirname(rel)
            resolved = posixpath.normpath(posixpath.join(base, path.lstrip("/")))
            if resolved not in files and resolved not in dirs and resolved != ".":
                out.append((rel, line, raw))
    return out


def _parents(path: str):
    while path:
        path = posixpath.dirname(path)
        yield path


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo-root", type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args()
    broken = broken_links(args.repo_root)
    for rel, line, raw in broken:
        print(f"{rel}:{line}: {raw}")
    print(f"{len(broken)} broken relative links in docs/**/*.md")
    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main())
