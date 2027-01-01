#!/usr/bin/env python3
"""Apply the E3.3 MERGE edits named in a map file: remove duplicated test functions and assertions.

  merge_apply.py MAP.tsv [REPLACEMENT_DIR]

MAP columns (header row): action, path, arg.
  remove_fn     path  fn-name     remove a test function with its attributes and the comments directly above it
  remove_text   path  text        remove one exact text block (\\n escapes newlines); it must occur exactly once
  replace_file  path  file        replace the file with REPLACEMENT_DIR/<file>
  git_rm        path  -           remove the file from the tree (git rm)
  append_text   path  text        insert text (\\n escapes) before the anchor line given after a '|' : text|anchor
Exits non-zero, having changed nothing further, on the first edit that does not apply exactly.
"""
import re, subprocess, sys
from pathlib import Path

ROOT = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True,
                           check=True).stdout.strip())


def remove_fn(text, name):
    lines = text.split("\n")
    hits = [i for i, l in enumerate(lines) if re.match(r"^(\s*)(pub\s+)?(async\s+)?fn\s+" + re.escape(name) + r"\s*\(", l)]
    if len(hits) != 1:
        raise SystemExit(f"remove_fn {name}: {len(hits)} definitions")
    i = hits[0]
    indent = re.match(r"\s*", lines[i]).group()
    start = i
    while start > 0 and lines[start - 1].strip().startswith(("#[", "///", "//")):
        start -= 1
    end = next(j for j in range(i, len(lines)) if lines[j] == indent + "}")
    if end + 1 < len(lines) and lines[end + 1].strip() == "" and (start == 0 or lines[start - 1].strip() == ""):
        end += 1
    del lines[start:end + 1]
    return "\n".join(lines)


def drop_empty_test_module(text):
    """Drop a trailing `#[cfg(test)] mod tests { ... }` that no longer holds a test."""
    m = re.search(r"\n#\[cfg\(test\)\]\nmod tests \{\n(.*)\n\}\n?$", text, re.S)
    if m and "#[test]" not in m.group(1):
        return text[: m.start()] + "\n"
    return text


def main():
    rows = [l.split("\t") for l in Path(sys.argv[1]).read_text().splitlines()[1:] if l.strip()]
    repl = Path(sys.argv[2]) if len(sys.argv) > 2 else None
    for action, rel, arg in rows:
        p = ROOT / rel
        if action == "git_rm":
            subprocess.run(["git", "rm", "-q", rel], cwd=ROOT, check=True)
            continue
        if action == "replace_file":
            p.write_text((repl / arg).read_text())
            continue
        text = p.read_text()
        if action == "remove_fn":
            text = drop_empty_test_module(remove_fn(text, arg))
        elif action == "remove_text":
            block = arg.replace("\\n", "\n")
            if text.count(block) != 1:
                raise SystemExit(f"remove_text {rel}: block occurs {text.count(block)} times: {block[:80]!r}")
            text = text.replace(block, "")
        elif action == "append_text":
            body, anchor = arg.split("|", 1)
            body, anchor = body.replace("\\n", "\n"), anchor.replace("\\n", "\n")
            if text.count(anchor) != 1:
                raise SystemExit(f"append_text {rel}: anchor occurs {text.count(anchor)} times")
            text = text.replace(anchor, body + anchor)
        else:
            raise SystemExit(f"unknown action {action}")
        p.write_text(text)
        print(f"{action}\t{rel}\t{arg[:60]}")


if __name__ == "__main__":
    main()
