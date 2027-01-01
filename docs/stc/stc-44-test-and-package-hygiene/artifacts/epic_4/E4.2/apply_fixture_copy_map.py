#!/usr/bin/env python3
"""Write each package file in fixture-copy-map.tsv to its non-package home (E4.2).

Columns: package_source, non_package_copy, transform. The package keeps its closure-time record
(its docs cite these paths); code and tests read the copy. Transforms:

  copy                 byte-identical copy
  scrub                JSON: in every string value, a package path becomes "<rest> (the <slug>
                       package)" and a package name (SD-<n>, sd<n>, tranche/<n>, ...) becomes
                       "package <n>", so the copy holds no package name or path (decisions.md §9)
  home                 text: "/home/<user>/" becomes "$HOME/" (tests/ may not hold a foreign home path)
  project:roster       keep only what the desktop roster tests read
  project:weapon       keep only what the weapon-proficiency census tests read

Run from the repo root: python3 <this> <map.tsv> [--check]   (--check: exit 1 if a copy differs)
"""
import json
import re
import sys
from pathlib import Path

PATH_RE = re.compile(r"docs/(?:release|stc)/([^/\s\"'`]+)/?([^\s\"'`)\]},;<>|]*)")
NAME_RE = re.compile(r"(?<![A-Za-z0-9])(?i:sd-?(\d+)|stc-(\d+)|tranche[-/]?(\d+))(?![0-9])")


def scrub_text(s):
    def path(m):
        slug = re.sub(r"^(?i:sd-?\d+|stc-\d+)-?", "", m.group(1)) or "numbered"
        rest = m.group(2).rstrip("/")
        return f"{rest} (the {slug} package)" if rest else f"the {slug} package"
    s = PATH_RE.sub(path, s)
    return NAME_RE.sub(lambda m: "package " + next(g for g in m.groups() if g), s)


def scrub(v):
    if isinstance(v, str):
        return scrub_text(v)
    if isinstance(v, list):
        return [scrub(x) for x in v]
    if isinstance(v, dict):
        return {scrub_text(k): scrub(x) for k, x in v.items()}
    return v


def project_roster(d):
    rows = lambda k: [{"class_id": r["class_id"], "in_desktop_roster": r["in_desktop_roster"]} for r in d[k]]
    return {"roster_offered": d["roster_offered"], "classes": rows("classes"), "prestige": rows("prestige")}


def project_weapon(d):
    def row(r):
        out = {"class_id": r["class_id"], "status": r.get("status")}
        out["blocking_diagnostics"] = [{"id": x["id"]} for x in r.get("blocking_diagnostics", [])]
        return out
    return {"ids": d["ids"], "classes": [row(r) for r in d["classes"]], "prestige": [row(r) for r in d["prestige"]]}


def render(src, transform):
    if transform == "copy":
        return src.read_bytes()
    if transform == "home":
        return re.sub(r"/home/[a-z_][a-z0-9_-]*/", "$HOME/", src.read_text(encoding="utf-8")).encode("utf-8")
    d = json.loads(src.read_text(encoding="utf-8"))
    d = {"scrub": scrub, "project:roster": project_roster, "project:weapon": project_weapon}[transform](d)
    return (json.dumps(d, indent=2, ensure_ascii=False) + "\n").encode("utf-8")


def main():
    check = "--check" in sys.argv
    lines = Path(sys.argv[1]).read_text().splitlines()[1:]
    rows = [l.split("\t") for l in lines if l.strip()]
    differ = 0
    for src, dst, transform in rows:
        data = render(Path(src), transform)
        d = Path(dst)
        if check:
            differ += not (d.is_file() and d.read_bytes() == data)
            continue
        d.parent.mkdir(parents=True, exist_ok=True)
        d.write_bytes(data)
    print(f"{'checked' if check else 'wrote'} {len(rows)} rows; differing {differ}")
    return 1 if differ else 0


if __name__ == "__main__":
    sys.exit(main())
