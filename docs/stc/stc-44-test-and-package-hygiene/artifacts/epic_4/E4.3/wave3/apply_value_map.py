#!/usr/bin/env python3
"""Apply an E4.3 wave-3 value map (decisions.md section 22 D-21 / D-24). Run from the repo root.

A map is TSV with a header: sub_cause, path, old, new, count.
Every occurrence of `old` in `path` is replaced by `new`; `count` is how many occurrences the
reviewer saw, and a file whose count differs stops the run before anything is written. Rows of one
file apply in map order. `\\n` and `\\t` in old/new are newline and tab. An `old` that starts with
`re:` is a Python regex (multiline mode), `new` its replacement template. Bytes outside the replaced
text are kept.

Usage: python3 apply_value_map.py MAP.tsv [--sub-cause X] [--dry-run]
"""
import re
import sys
from collections import defaultdict
from pathlib import Path


def unesc(s):
    return s.replace("\\n", "\n").replace("\\t", "\t")


def main():
    args = sys.argv[1:]
    dry = "--dry-run" in args
    only = args[args.index("--sub-cause") + 1] if "--sub-cause" in args else None
    lines = [l.rstrip("\n") for l in open(args[0]) if l.strip()]
    rows = [l.split("\t") for l in lines[1:]]
    by_file = defaultdict(list)
    for r in rows:
        if len(r) != 5:
            sys.exit(f"bad row: {r}")
        if only and r[0] != only:
            continue
        by_file[r[1]].append(r)
    out, errors, n = {}, [], 0
    for path, rs in by_file.items():
        text = Path(path).read_text()
        for sc, p, old, new, count in rs:
            old, new = unesc(old), unesc(new)
            if old.startswith("re:"):
                rx = re.compile(old[3:], re.M)
                k = len(rx.findall(text))
            else:
                k = text.count(old)
            if k != int(count):
                errors.append(f"{path}: {old!r} found {k} times, map says {count}")
                continue
            text = rx.sub(new, text) if old.startswith("re:") else text.replace(old, new)
            n += k
        out[path] = text
    if errors:
        sys.exit("\n".join(errors) + f"\n{len(errors)} rows failed; nothing written")
    if not dry:
        for path, text in out.items():
            Path(path).write_text(text)
    print(f"rows {sum(len(v) for v in by_file.values())}; replacements {n}; files {len(out)}")


if __name__ == "__main__":
    main()
