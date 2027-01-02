#!/usr/bin/env python3
"""Draft prototype. count | place <file>... | dump | check <part>[,<part>] <base>   (base...HEAD)"""
import re, subprocess, sys, tomllib
from collections import Counter
from pathlib import Path
MAP = tomllib.loads((Path(__file__).parent/"owner-map.toml").read_text())["part"]
def rx(g):
    out = ""
    for t in re.split(r"(\*\*/|\*\*|\*|\{\w+\})", g):
        out += {"**/": "(?:.*/)?", "**": ".*", "*": "[^/]*"}.get(t) or (f"(?P<{t[1:-1]}>[^/]+)" if t[:1] == "{" else re.escape(t))
    return re.compile(out + r"\Z")
RULES = [(p["name"], rx(g), g) for p in MAP for g in p["owns"]]
def owner(f):
    for name, r, g in RULES:
        if m := r.match(f):
            return re.sub(r"\{(\w+)\}", lambda k: m[k[1]], name), g
    return None, None
def ls(*a): return [x for x in subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout.split("\0") if x]
if __name__ == "__main__":
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == "count":
        c = Counter(); hit = Counter()
        for f in ls("ls-files", "-z"):
            o, g = owner(f); c[(o or "NO RULE").split(":")[0]] += 1; hit[g] += 1
        for k, n in c.most_common(): print(f"{n:7d} {k}")
        print(f"{sum(c.values()):7d} total"); print("dead globs:", [g for *_, g in RULES if not hit[g]])
    elif cmd == "check":
        mine, bad = set(args[0].split(",")), 0
        for f in ls("diff", "--name-only", "--no-renames", "-z", f"{args[1]}...HEAD"):
            o, _ = owner(f)
            if o not in mine: bad = 1; print(f"outside {args[0]}: {f} (owner: {o})")
        sys.exit(bad)
    else:
        for f in args or ls("ls-files", "-z"): print(owner(f)[0], f, sep="\t")
