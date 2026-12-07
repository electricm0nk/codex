#!/usr/bin/env python3
"""Census of monster classes, kit-granted classes and races with racial hit dice in the pinned PCGen data.

Reads every *.lst under $PCGEN_CORPUS_ROOT/pathfinder and writes one row per distinct (kind, name):
  class rows : a `CLASS:<name>` line (a `.MOD` suffix is stripped: same class). Flags are unions over the name's lines.
  race rows  : a definition line with a `MONSTERCLASS:` field (only these races get a row).
  publisher  : `paizo` or `other`; a non-paizo source_file prints as `other` (no third-party folder or book name is written).
Comment lines (first character `#`) are never read. Names and flags only; no rule text.

  monster-typed    a class line whose TYPE: field holds the token Monster (split on `.`)
  hidden           a class line with VISIBLE:NO
  kit-granted      a `CLASS:<name>` line with a LEVEL: field (a kit grant)
  racial-hit-dice  a race line carrying MONSTERCLASS: (`.MOD` / `.COPY` lines dropped, counted)
  first-three      Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane)

  (no flag)  write the TSV        --check  exit 0 only when the TSV equals a fresh run
"""
import argparse, os, re, sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]


def resolve_tsv(repo):
    """The default TSV: the one artifacts folder of the import package, or None (never the repo root)."""
    hit = sorted(Path(repo).glob("docs/*/*pcgen-import/artifacts/epic_0"))
    return hit[0] / "monster-kit-classes.tsv" if len(hit) == 1 else None


FIRST_PARTY = "paizo"  # Paizo-origin books; the only folder the package names as first-party; any other folder prints as `other`
DIRECTIVE = re.compile(r"\.(MOD|FORGET)$")  # PCGen directives on an existing class, not part of its name
FIRST_THREE = {"Guardian Naga", "Spirit Naga", "Sorcerer/Cleric (Arcane)"}
FLAGS = ["monster-typed", "hidden", "kit-granted", "racial-hit-dice", "first-three"]
HEADER = ["name", "kind", "publisher", "source_file"] + FLAGS


def scan(root, only_folder=None):
    """Return ({(kind, name): row dict}, dropped race .MOD/.COPY line count)."""
    base = Path(root) / "pathfinder"
    rows, dropped = {}, 0
    for f in sorted(base.rglob("*.lst")):
        rel = f.relative_to(base).as_posix()
        folder = rel.split("/", 1)[0]
        if only_folder and folder != only_folder:
            continue
        for line in f.read_text(encoding="utf-8", errors="replace").splitlines():
            if not line or line[0] == "#":
                continue
            fields = line.split("\t")
            head = fields[0]
            if head.startswith("CLASS:"):
                kind, name, flags = "class", DIRECTIVE.sub("", head[6:]), set()
                for x in fields[1:]:
                    if x.startswith("TYPE:") and "Monster" in x[5:].split("."):
                        flags.add("monster-typed")
                    if x == "VISIBLE:NO":
                        flags.add("hidden")
                    if x.startswith("LEVEL:"):
                        flags.add("kit-granted")
            elif any(x.startswith("MONSTERCLASS:") for x in fields[1:]) or head.startswith("MONSTERCLASS:"):
                name = head.removeprefix("RACE:")
                if ".MOD" in name or ".COPY" in name:
                    dropped += 1
                    continue
                kind, flags = "race", {"racial-hit-dice"}
            else:
                continue
            if name in FIRST_THREE:
                flags.add("first-three")
            r = rows.setdefault((kind, name), {"name": name, "kind": kind, "folders": set(), "files": set(), "flags": set()})
            r["folders"].add(folder if folder == FIRST_PARTY else "other"); r["files"].add(rel if folder == FIRST_PARTY else "other"); r["flags"] |= flags
    return rows, dropped


def table(rows):
    out = ["\t".join(HEADER)]
    for (kind, name), r in sorted(rows.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        out.append("\t".join([name, kind, ",".join(sorted(r["folders"])), sorted(r["files"])[0]]
                             + ["1" if fl in r["flags"] else "0" for fl in FLAGS]))
    return "\n".join(out) + "\n"


def summary(rows):
    n = lambda fl: sum(fl in r["flags"] for r in rows.values())
    either = sum(bool(r["flags"] & {"monster-typed", "kit-granted", "racial-hit-dice"}) for r in rows.values())
    live = {"monster-typed", "kit-granted", "racial-hit-dice"}
    either_names = len({r["name"] for r in rows.values() if r["flags"] & live})
    in_either = sum(bool(r["flags"] & live) and "first-three" in r["flags"] for r in rows.values())
    return (f"monster-typed={n('monster-typed')} kit-granted={n('kit-granted')} racial-hit-dice={n('racial-hit-dice')} "
            f"either={either} first-three={len({r['name'] for r in rows.values() if 'first-three' in r['flags']})} of {either}"
            f" rows={len(rows)} either-names={either_names} first-three-in-either={in_either}")


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--check", action="store_true")
    p.add_argument("--pcgen-root", default=os.environ.get("PCGEN_CORPUS_ROOT"))
    p.add_argument("--tsv", default=None)
    a = p.parse_args(argv)
    if not a.pcgen_root or not (Path(a.pcgen_root) / "pathfinder").is_dir():
        print('PCGEN_CORPUS_ROOT is unset or has no pathfinder/; run: eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"',
              file=sys.stderr)
        return 2
    tsv = a.tsv or resolve_tsv(REPO)
    if not tsv:
        print("no single import-package artifacts/epic_0 folder found; pass --tsv", file=sys.stderr)
        return 2
    rows, dropped = scan(a.pcgen_root)
    text = table(rows)
    print(f"all-pathfinder: {summary(rows)} race-mod-copy-lines-dropped={dropped}")
    print(f"{FIRST_PARTY}-only: {summary(scan(a.pcgen_root, FIRST_PARTY)[0])}")
    if a.check:
        have = Path(tsv).read_text() if Path(tsv).is_file() else None
        if have != text:
            print("TSV differs from a fresh run" if have is not None else "TSV missing", file=sys.stderr)
            return 1
        return 0
    Path(tsv).write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
