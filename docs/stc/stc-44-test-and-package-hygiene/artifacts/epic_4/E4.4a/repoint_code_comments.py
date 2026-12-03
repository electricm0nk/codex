#!/usr/bin/env python3
"""E4.4a: repoint old package folder paths in files outside docs/ using E4.4's folder-map.tsv.

    python3 <this file> --repo-root . [--dry-run]

Same rewrite as E4.4/move_folders.py (full folder name -> map row). Additionally a short form
`<old root>/SD-17/` (number only) or a wrapped `SD-32-...` resolves to the unique map folder with that number
when there is exactly one, else takes the `stc-NN` prefix swap. The update file's legacy notes label is a wire
value and stays. Files under docs/ and docs/retro/events/ are not touched (E4.4 did those)."""
import argparse, csv, re, subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = "docs/" + "release/"
NEW = "docs/" + "stc/"
LEGACY = OLD + "SD-16/release-notes.md"

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--repo-root", type=Path, default=Path(".")); ap.add_argument("--dry-run", action="store_true")
    root = ap.parse_args().repo_root.resolve(); dry = ap.parse_args().dry_run
    with (HERE.parent / "folder-map.tsv").open() as fh:
        rows = list(csv.DictReader(fh, delimiter="\t"))
    fmap = {OLD + r["old_folder"]: NEW + r["new_folder"] for r in rows}
    by_num = {}
    for r in rows:
        by_num.setdefault(re.match(r"SD-(\d+)", r["old_folder"]).group(1), []).append(r["new_folder"])
    rx = re.compile(re.escape(OLD) + r"SD-(\d+)([A-Za-z0-9-]*)")

    def repl(m, text):
        if text.startswith(LEGACY, m.start()):
            return m.group()
        if m.group() in fmap:
            return fmap[m.group()]
        num, rest = m.group(1), m.group(2)
        if rest in ("", "-") and len(by_num.get(num, [])) == 1:
            return NEW + by_num[num][0] + ("-" if rest == "-" else "")
        return NEW + "stc-" + num + rest

    files = subprocess.run(["git", "-C", str(root), "ls-files"], capture_output=True, text=True, check=True).stdout.splitlines()
    n = f = 0
    for rel in files:
        if rel.startswith("docs/"):
            continue
        p = root / rel
        try:
            t = p.read_text(encoding="utf-8")
        except (UnicodeDecodeError, IsADirectoryError, FileNotFoundError):
            continue
        new = rx.sub(lambda m: repl(m, t), t)
        if new != t:
            f += 1; n += len(rx.findall(t))
            if not dry:
                p.write_text(new, encoding="utf-8")
    print(f"files: {f} occurrences: {n}")

main()
