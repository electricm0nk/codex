#!/usr/bin/env python3
"""Resolve the release notes the publish workflow ships.

Prints the repo-relative path of the current tranche's release notes, taken from the committed
pointer `docs/release/current-release.json`:

    {"tranche": 16, "notes_path": "docs/release/SD-36-consolidation/release-notes.md"}

Fails (exit 2, reason on stderr) when the pointer is missing, names a file that is absent, empty
or still a closure placeholder, is not a relative `<folder>/release-notes.md` path inside the repo, or
disagrees with the tranche of `apps/desktop/package.json` (`0.<tranche>.<build>`). Only the path
goes to stdout so the workflow can capture it. No folder is pinned in code: the pointer is the one
source (decisions.md section 8 of the hygiene package).

With --channel-manifest it prints the pointer's `channel_manifest` instead: the tranche manifest the
publish workflow's channel-index steps read (fails when the key or the file is missing).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import NoReturn

POINTER = "docs/release/current-release.json"
NOTES_PATH_PATTERN = re.compile(r"^(?!/)(?!.*(?:^|/)\.\.(?:/|$))[^/]+(?:/[^/]+)*/release-notes\.md$")
PLACEHOLDER_MARKERS = ("Populated at closure", "Pre-population placeholder")


def _fail(message: str) -> NoReturn:
    print(f"FAIL: {message}", file=sys.stderr)
    raise SystemExit(2)


def read_pointer(repo_root: Path) -> dict:
    pointer_path = repo_root / POINTER
    if not pointer_path.is_file():
        _fail(f"{POINTER} is missing; it names the current tranche's release notes")
    try:
        return json.loads(pointer_path.read_text(encoding="utf-8"))
    except ValueError as err:
        _fail(f"{POINTER} is not JSON: {err!r}")


def channel_manifest(repo_root: Path) -> str:
    path = read_pointer(repo_root).get("channel_manifest")
    if not path:
        _fail(f"{POINTER} names no channel_manifest (the tranche manifest the channel index reads)")
    if not (repo_root / path).is_file():
        _fail(f"channel_manifest does not exist: {path}")
    return path


def resolve(repo_root: Path) -> str:
    pointer = read_pointer(repo_root)
    try:
        tranche = pointer["tranche"]
        notes_path = pointer["notes_path"]
    except KeyError as err:
        _fail(f"{POINTER} must be {{\"tranche\": <int>, \"notes_path\": <path>}}: {err!r}")

    version = json.loads((repo_root / "apps/desktop/package.json").read_text(encoding="utf-8"))["version"]
    parts = version.split(".")
    if len(parts) < 2 or not parts[1].isdigit() or int(parts[1]) != tranche:
        _fail(
            f"{POINTER} is for tranche {tranche} but apps/desktop/package.json is {version}; "
            "bump both together at closure"
        )

    if not NOTES_PATH_PATTERN.match(notes_path):
        _fail(f"notes_path {notes_path!r} must be a relative <folder>/release-notes.md path inside the repo")
    notes_file = repo_root / notes_path
    if not notes_file.is_file():
        _fail(f"release notes file does not exist: {notes_path}")
    body = notes_file.read_text(encoding="utf-8")
    if not body.strip():
        _fail(f"release notes are empty: {notes_path}")
    for marker in PLACEHOLDER_MARKERS:
        if marker in body:
            _fail(f"release notes are still a closure placeholder ({marker!r}): {notes_path}")
    return notes_path


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--repo-root", required=True, type=Path)
    parser.add_argument("--channel-manifest", action="store_true", help="print the pointer's channel_manifest instead")
    args = parser.parse_args(argv)
    print(channel_manifest(args.repo_root) if args.channel_manifest else resolve(args.repo_root))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
