#!/usr/bin/env python3
"""Apply the W2 phrase map (decisions.md section 21 D-17, section 22) to Rust `///` doc comments.

Only doc-comment blocks whose text feeds a published rule schema description are edited: a block is
in scope when its whitespace-collapsed text contains a phrase of the map AND that phrase occurs in a
description of schemas/rules/*.schema.json. A phrase may cross a `///` line break; the replacement
joins those lines into one. Run from the repo root; then regenerate the schemas with their generator.

Usage: python3 apply_doc_phrase_map.py MAP.tsv [--dry-run]
"""
import json
import re
import subprocess
import sys
from pathlib import Path


def descriptions():
    out = []

    def walk(v):
        if isinstance(v, dict):
            for k, x in v.items():
                if k == "description" and isinstance(x, str):
                    out.append(" ".join(x.split()))
                else:
                    walk(x)
        elif isinstance(v, list):
            for x in v:
                walk(x)
    for p in sorted(Path("schemas/rules").glob("*.schema.json")):
        walk(json.loads(p.read_text()))
    return out


def phrase_re(old):
    # words of the phrase, any run of whitespace between them may also hold a `///` line break
    words = old.split()
    gap = r"(?:[ \t]*\n[ \t]*///[ \t]*|[ \t]+)"
    return re.compile(gap.join(map(re.escape, words)))


def in_schema_block(text, pos, descs):
    """True when the `///` block holding pos is (whitespace-collapsed) part of a schema description."""
    lines = text.split("\n")
    k = text.count("\n", 0, pos)
    if not lines[k].lstrip().startswith("///"):
        return False
    a = k
    while a > 0 and lines[a - 1].lstrip().startswith("///"):
        a -= 1
    b = k
    while b + 1 < len(lines) and lines[b + 1].lstrip().startswith("///"):
        b += 1
    block = " ".join(" ".join(l.lstrip()[3:] for l in lines[a:b + 1]).split())
    return any(block in d for d in descs)


def main():
    rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1])][1:]
    dry = "--dry-run" in sys.argv
    descs = descriptions()
    live = [(o, n) for o, n in rows if any(" ".join(o.split()) in d for d in descs)]
    dead = [o for o, n in rows if (o, n) not in live]
    if dead:
        sys.exit("map rows not in any schema description: " + " | ".join(dead))
    # a block already edited by an earlier row still matches: keep every description at every step
    step = list(descs)
    for o, n in live:
        step = [d.replace(" ".join(o.split()), " ".join(n.split())) for d in step]
        descs.extend(step)
    files = subprocess.run(["git", "grep", "-l", "-E", "SD-?[0-9]", "--", "src", "crates", "apps/desktop/src-tauri/src"],
                           capture_output=True, text=True, check=True).stdout.split()
    edits = 0
    for f in files:
        if not f.endswith(".rs"):
            continue
        text = Path(f).read_text()
        new = text
        for o, n in live:
            rx = phrase_re(o)
            for m in list(rx.finditer(new)):
                # only inside a `///` block: the line holding the match start must be a doc line
                ls = new.rfind("\n", 0, m.start()) + 1
                if not new[ls:m.start()].lstrip().startswith("///"):
                    continue
                if in_schema_block(new, m.start(), descs):
                    edits += 1
            cur = new
            new = rx.sub(lambda m: n if in_schema_block(cur, m.start(), descs) else m.group(), cur)
        if new != text:
            print(f)
            if not dry:
                Path(f).write_text(new)
    print(f"edits {edits}")


if __name__ == "__main__":
    main()
