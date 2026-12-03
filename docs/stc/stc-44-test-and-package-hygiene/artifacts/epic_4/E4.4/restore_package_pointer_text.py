#!/usr/bin/env python3
"""Undo the pointer-path rewrite inside this package only (its text describes the move, old and new).

Line by line against HEAD: each `docs/<release|stc>/current-release.json` token takes its HEAD spelling.
Run from the repo root before the E4.4 commit."""
import re
import subprocess
from pathlib import Path

PKG = Path(__file__).resolve().parents[3]
TOK = re.compile(r"docs/(?:release|stc)/current-release\.json")
root = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip())
n = 0
for p in sorted(PKG.rglob("*")):
    rel = p.relative_to(root).as_posix()
    if not p.is_file() or p.resolve() == Path(__file__).resolve():
        continue
    head = subprocess.run(["git", "show", f"HEAD:{rel}"], capture_output=True)
    if head.returncode:
        continue
    hl = head.stdout.decode("utf-8", "replace").split("\n")
    cur = p.read_bytes().decode("utf-8", "replace")
    cl = cur.split("\n")
    if len(hl) != len(cl):
        continue
    out = []
    for h, c in zip(hl, cl):
        ht, cm = TOK.findall(h), list(TOK.finditer(c))
        if ht and len(ht) == len(cm):
            for m, t in reversed(list(zip(cm, ht))):
                if m.group() != t:
                    c = c[:m.start()] + t + c[m.end():]
                    n += 1
        out.append(c)
    new = "\n".join(out)
    if new != cur:
        p.write_bytes(new.encode("utf-8"))
        print(" ", rel)
print("pointer tokens restored to their HEAD spelling:", n)
