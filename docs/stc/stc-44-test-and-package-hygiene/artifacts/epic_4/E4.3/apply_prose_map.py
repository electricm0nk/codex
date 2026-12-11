#!/usr/bin/env python3
"""Apply an E4.3 wave-2 prose map (decisions.md section 21). Run from the repo root on a clean tree.

A map is JSON lines, one edit per row:
  {"sub_cause": "P", "path": "...", "line": 49, "old": "<exact text>", "new": "<text>"}
`old` must occur exactly once on that line (1-based, numbered before any edit of the run); it is
replaced by `new`. When `old` is the whole line and `new` is null, the line is deleted. A row whose
`old` is not found exactly once stops the run before any file is written. Bytes outside the edited
lines are kept (line endings, final newline).

Usage: python3 apply_prose_map.py MAP.jsonl [--sub-cause X]
"""
import json
import subprocess
import sys
from collections import defaultdict
from pathlib import Path


def main():
    args = sys.argv[1:]
    only = None
    if "--sub-cause" in args:
        k = args.index("--sub-cause")
        only = args[k + 1]
        del args[k:k + 2]
    rows = [json.loads(l) for l in open(args[0]) if l.strip()]
    if only:
        rows = [r for r in rows if r["sub_cause"] == only]
    dirty = subprocess.run(["git", "status", "--porcelain", "--untracked-files=no"],
                           capture_output=True, text=True, check=True).stdout
    if dirty:
        sys.exit("tree not clean")
    by_file = defaultdict(list)
    for r in rows:
        by_file[r["path"]].append(r)
    out = {}
    errors = []
    for path, rs in by_file.items():
        lines = Path(path).read_text().split("\n")
        drop = set()
        for r in rs:
            i = r["line"] - 1
            text = lines[i]
            if r["new"] is None:
                if text != r["old"]:
                    errors.append(f"{path}:{r['line']}: delete row does not match the whole line")
                drop.add(i)
                continue
            if text.count(r["old"]) != 1:
                errors.append(f"{path}:{r['line']}: old text found {text.count(r['old'])} times")
                continue
            lines[i] = text.replace(r["old"], r["new"])
        out[path] = "\n".join(l for k, l in enumerate(lines) if k not in drop)
    if errors:
        sys.exit("\n".join(errors[:50]) + f"\n{len(errors)} rows failed; nothing written")
    for path, text in out.items():
        Path(path).write_text(text)
    print(f"rows {len(rows)}; files {len(out)}")


if __name__ == "__main__":
    main()
