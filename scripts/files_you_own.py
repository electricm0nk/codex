#!/usr/bin/env python3
"""Print the files a change to the named producers must reach: `FILES YOU OWN`, closed by script.

  files_you_own.py [--repo DIR] <symbol or path>...

A path names its file stem as the symbol. Every tracked file that mentions a symbol as a whole word
is listed once, in the first category that fits (a path argument that exists is listed first, as `named`, so a card that writes exactly the paths it names owns them): ui-smoke spec rows, command/module registrations,
boundary types, DTO producers (struct literals), tests, other callers, docs (anything under docs/, listed last). Exit 1 if a symbol matches nothing.
"""
import argparse, hashlib, re, subprocess, sys
from pathlib import Path

import name_term_guard as guard

CATS = ["named", "ui-smoke", "registrations", "boundary", "producers", "tests", "callers", "docs"]
# shortcut: text heuristics, not a parser; a producer built through a macro or a type alias is missed.
LITERAL = r"(?<!struct )(?<!enum )(?<!impl )(?<!for )(?<!trait )\b{s}\s*\{{|\b{s}\s*=\s*\{{|\bas {s}\b"


def grep(repo, sym):
    # bytes, then "\n" only: a tracked text file may hold a byte that is not UTF-8, or a form feed inside a line
    out = subprocess.run(["git", "-C", repo, "grep", "-nIw", "-e", sym], capture_output=True).stdout
    for line in out.decode(errors="replace").split("\n"):
        if line:
            f, _, rest = line.split(":", 2)
            yield f, rest


def classify(repo, f, lines, sym):
    if f.startswith("docs/"):
        return "docs"
    if "ui-smoke/" in f and f.endswith(".json"):
        return "ui-smoke"
    handler = "generate_handler" in Path(repo, f).read_text(errors="ignore")
    for l in lines:
        s = l.strip()
        if re.match(rf"(pub(\(\w+\))? )?mod\s+{re.escape(sym)}\s*;", s) or (handler and re.match(r"[\w:]+,?$", s)):
            return "registrations"
    if "/boundary/" in f:
        return "boundary"
    if any(re.search(LITERAL.format(s=re.escape(sym)), l) for l in lines):
        return "producers"
    if re.search(r"(^|/)(tests?|__tests__)/|[._]test[._]|_test\.|\.test\.", f):
        return "tests"
    return "callers"


def closure(repo, args):
    hit, named = {}, []  # file -> {symbol: [lines]}
    for a in args:
        is_path = Path(repo, a).is_file()
        sym = Path(a).stem if Path(repo, a).exists() else a
        found = is_path
        if is_path:
            named.append(Path(a).as_posix())
        for f, line in grep(repo, sym):
            found = True
            hit.setdefault(f, {}).setdefault(sym, []).append(line)
        if not found:
            print(f"no tracked file mentions {sym!r}", file=sys.stderr)
    # first category by priority wins across all symbols of the file
    out = {c: [] for c in CATS}
    out["named"] = sorted(set(named))
    for f, by in sorted(hit.items()):
        if f in named:
            continue
        cats = [classify(repo, f, ls, s) for s, ls in by.items()]
        out[min(cats, key=CATS.index)].append(f)
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--repo", default=str(Path(__file__).resolve().parents[1]))
    ap.add_argument("--hashes", default=str(Path(guard.REPO_ROOT, "scripts/name_term_hashes.txt")))
    ap.add_argument("targets", nargs="+")
    a = ap.parse_args(argv)
    got = closure(a.repo, a.targets)
    hashes, redacted = guard.load_hashes(a.hashes), 0
    for c in CATS:
        print(f"{c} ({len(got[c])})")
        for f in got[c]:
            if guard.line_hits(f, hashes):  # the path holds a guarded word: never copy it into a new file
                redacted += 1
                f = f"<existing path redacted: holds a guarded word; sha256 {hashlib.sha256(f.encode()).hexdigest()[:12]}>"
            print(f"  {f}")
    if redacted:
        print(f"{redacted} listed lines redacted: hold a guarded word", file=sys.stderr)
    total = sum(len(v) for v in got.values())
    print(f"total files: {total}")
    return 0 if total else 1


if __name__ == "__main__":
    sys.exit(main())
