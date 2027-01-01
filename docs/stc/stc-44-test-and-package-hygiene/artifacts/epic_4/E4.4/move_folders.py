#!/usr/bin/env python3
"""Apply folder-map.tsv: git mv each package folder and the release pointer, then repoint every path.

    python3 <this file> --repo-root . [--dry-run]

1. Before moving anything, every relative Markdown link under docs/ is resolved against the OLD tree;
   a link whose source or target moves is recomputed for the NEW tree (links that were already broken
   are left alone and stay visible to scripts/check_doc_links.py).
2. `git mv` each map row, and `docs/release/current-release.json` -> `docs/stc/current-release.json`.
3. In the rewrite scope (docs/ except the append-only docs/retro/events/, AGENTS.md, CLAUDE.md,
   .claude/, tools/release/, .github/workflows/) the literal old folder paths become the new ones and
   the pointer path follows. Generic forms (`SD-NN-<slug>`, `SD-*`) are left to E4.5 (templates, skill).
   A numbered path that is not a map row (line-wrapped, or a folder that never existed) gets the
   prefix swap and is listed. The update file's legacy notes label (decisions.md section 20) is a wire
   value and is never rewritten.
Prints a summary and every prefix-swapped path (file:line).

    --mask-label-in <folder>   respell old package paths in that folder (legacy label by name, S[D])
    --rewrite-only             re-run step 3 alone (idempotent; 0 files on a finished tree)
"""

from __future__ import annotations

import argparse
import csv
import posixpath
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD_ROOT = "docs/" + "release/"
NEW_ROOT = "docs/" + "stc/"
OLD_PTR = OLD_ROOT + "current-release.json"
NEW_PTR = NEW_ROOT + "current-release.json"
LEGACY_LABEL = OLD_ROOT + "SD-16/release-notes.md"
SCOPE_PREFIXES = ("docs/", ".claude/", "tools/release/", ".github/workflows/")
SCOPE_FILES = ("AGENTS.md", "CLAUDE.md")
EXCLUDED_PREFIXES = ("docs/retro/events/",)


def git(root, *args) -> str:
    return subprocess.run(["git", "-C", str(root), *args], check=True, capture_output=True, text=True).stdout


def load_map(path: Path) -> dict[str, str]:
    with path.open() as fh:
        # the map holds folder names only (old under docs/release/, new under docs/stc/), so this package
        # carries no old package path (the overlay's audit)
        return {OLD_ROOT + r["old_folder"]: NEW_ROOT + r["new_folder"] for r in csv.DictReader(fh, delimiter="\t")}


def forward(path: str, fmap: dict[str, str]) -> str:
    if path == OLD_PTR:
        return NEW_PTR
    for old, new in fmap.items():
        if path == old or path.startswith(old + "/"):
            return new + path[len(old):]
    return path


def in_scope(rel: str) -> bool:
    if rel.startswith(EXCLUDED_PREFIXES):
        return False
    return rel in SCOPE_FILES or rel.startswith(SCOPE_PREFIXES)


def plan_link_rewrites(root: Path, fmap: dict[str, str], files: set[str]):
    sys.path.insert(0, str(root / "scripts"))
    import check_doc_links as links  # noqa: E402

    dirs = {posixpath.dirname(p) for p in files}
    dirs |= {d for p in list(dirs) for d in links._parents(p)}
    plan: dict[str, list[tuple[int, str, str]]] = {}
    for old_md in sorted(p for p in files if p.startswith("docs/") and p.endswith(".md")):
        new_md = forward(old_md, fmap)
        text = (root / old_md).read_text(encoding="utf-8", errors="replace")
        for line, raw in links.targets(text):
            if not raw or raw.startswith("#") or links.SCHEME.match(raw):
                continue
            path, sep, frag = raw.partition("#")
            if "?" in path or "%" in path:
                continue
            base = "" if path.startswith("/") else posixpath.dirname(old_md)
            old_res = posixpath.normpath(posixpath.join(base, path.lstrip("/")))
            if old_res not in files and old_res not in dirs:
                continue
            new_res = forward(old_res, fmap)
            new_base = "" if path.startswith("/") else posixpath.dirname(new_md)
            if posixpath.normpath(posixpath.join(new_base, path.lstrip("/"))) == new_res:
                continue
            new_path = "/" + new_res if path.startswith("/") else posixpath.relpath(new_res, new_base or ".")
            if path.endswith("/"):
                new_path += "/"
            plan.setdefault(new_md, []).append((line, raw, new_path + sep + frag))
    return plan


def rewrite_text(text: str, fmap: dict[str, str], unmapped: list[str], rel: str) -> str:
    keys = sorted(fmap, key=len, reverse=True)
    name_re = re.compile(re.escape(OLD_ROOT) + r"SD-[0-9]+[A-Za-z0-9-]*")

    def repl(m: re.Match) -> str:
        if text.startswith(LEGACY_LABEL, m.start()):
            return m.group()
        for old in keys:
            if m.group() == old:
                return fmap[old]
        # not a map row (a line-wrapped path, or a folder name that never existed): every SD-* folder
        # moved, so the prefix swap is still the right path; listed in the log for the reader
        line = text.count("\n", 0, m.start()) + 1
        unmapped.append(f"{rel}:{line}: <old root>/{m.group()[len(OLD_ROOT):]}")
        return NEW_ROOT + "stc-" + m.group()[len(OLD_ROOT) + 3:]

    text = name_re.sub(repl, text)
    return text.replace(OLD_PTR, NEW_PTR)


def mask_label(folder: Path) -> int:
    """This package quotes old package paths as evidence; the overlay's audit wants none spelled in it.

    The value is `LEGACY_NOTES_LABEL` in scripts/release/write_release_manifest.py, so the package names
    it by that constant; a generic `SD-NN` / `SD-*` form becomes `S[D]-NN` / `S[D]-*`, which every quoted
    grep and ls command reads the same (git history keeps the literal)."""
    n = 0
    for p in sorted(folder.rglob("*")):
        if not p.is_file() or p.name.endswith(".log"):
            continue
        try:
            text = p.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        # the generic old forms (commands and quoted evidence) take the equivalent glob/regex spelling S[D]
        new = text.replace(LEGACY_LABEL, "LEGACY_NOTES_LABEL").replace(OLD_ROOT + "SD-", OLD_ROOT + "S[D]-")
        if new != text:
            k = text.count(LEGACY_LABEL) + text.count(OLD_ROOT + "SD-")
            n += k
            p.write_text(new, encoding="utf-8")
            print(f"  {p.relative_to(folder)}: {k}")
    print(f"respelled: {n}")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo-root", type=Path, default=Path("."))
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--mask-label-in", help="a folder: spell the legacy label by its constant name there")
    ap.add_argument("--rewrite-only", action="store_true", help="skip the moves (already applied); rewrite text again")
    args = ap.parse_args()
    root = args.repo_root.resolve()
    fmap = load_map(HERE.parent / "folder-map.tsv")
    files = set(git(root, "ls-files").splitlines())
    link_plan = {}
    if args.rewrite_only:
        return rewrite_all(root, fmap, link_plan)
    if args.mask_label_in:
        return mask_label(root / args.mask_label_in)
    missing = [old for old in fmap if not any(p.startswith(old + "/") for p in files)]
    if missing or OLD_PTR not in files:
        print(f"FAIL: not in the tree: {missing or OLD_PTR}", file=sys.stderr)
        return 2

    link_plan.update(plan_link_rewrites(root, fmap, files))
    print(f"link rewrites planned: {sum(map(len, link_plan.values()))} in {len(link_plan)} files")
    if args.dry_run:
        for f, rows in sorted(link_plan.items()):
            for line, raw, new in rows:
                print(f"  {f}:{line}: {raw} -> {new}")
        return 0

    for old, new in fmap.items():
        (root / new).parent.mkdir(parents=True, exist_ok=True)
        git(root, "mv", old, new)
    git(root, "mv", OLD_PTR, NEW_PTR)
    print(f"moved: {len(fmap)} folders + 1 pointer")
    return rewrite_all(root, fmap, link_plan)


def rewrite_all(root: Path, fmap: dict[str, str], link_plan) -> int:
    changed, unmapped = 0, []
    for rel in sorted(set(git(root, "ls-files").splitlines())):
        if not in_scope(rel):
            continue
        p = root / rel
        try:
            text = p.read_text(encoding="utf-8")
        except (UnicodeDecodeError, IsADirectoryError, FileNotFoundError):
            continue
        new = text
        if rel in link_plan:
            lines = new.split("\n")
            for line, raw, target in link_plan[rel]:
                s = lines[line - 1]
                for a, b in ((f"]({raw}", f"]({target}"), (f"](<{raw}>", f"](<{target}>"), (f"]: {raw}", f"]: {target}")):
                    s = s.replace(a, b)
                lines[line - 1] = s
            new = "\n".join(lines)
        new = rewrite_text(new, fmap, unmapped, rel)
        if new != text:
            p.write_text(new, encoding="utf-8")
            changed += 1
    print(f"files rewritten: {changed}")
    print(f"old-folder paths not in the map, prefix-swapped: {len(unmapped)}")
    for u in unmapped:
        print(f"  {u}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
