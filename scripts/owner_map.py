#!/usr/bin/env python3
"""The owner map: which part of the repo a file belongs to, read from scripts/owner-map.toml.

  owner_map.py place <file>...   the owner of each file, and the glob when only a catch-all places it
                                 (files are relative to the repo root; a file need not exist)
  owner_map.py count             tracked files per part, and a total that equals `git ls-files | wc -l`
  owner_map.py catch-all         the tracked files only a catch-all rule places: no part claims them by name
  owner_map.py validate          exit 1 on a tracked file with no rule, on a glob that places no file, and on a file
                                 most tests read (BROAD in affected_tests.py) in a part with no written exception

Exit: 0 fine, 1 a fault `validate` found, 2 bad input or a bad map.

The map is about names. It does not see that a file holds code of a second system, or that a change in one part
breaks another.
"""
import argparse, re, subprocess, sys, tomllib
from collections import Counter, defaultdict
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))
from affected_tests import BROAD  # noqa: E402

REPO = Path(__file__).resolve().parents[1]
MAP_FILE = "scripts/owner-map.toml"
NO_RULE = "NO RULE"
WILDCARD = {"**/": "(?:.*/)?", "**": ".*", "*": "[^/]*", "?": "[^/]"}


class Rule(NamedTuple):
    part: str  # as the map writes it, `{name}` included
    kind: str
    glob: str
    catch_all: bool
    regex: re.Pattern


def compile_glob(glob):
    out = ""
    for token in re.split(r"(\*\*/|\*\*|\*|\?|\{\w+\})", glob):
        out += WILDCARD.get(token) or (f"(?P<{token[1:-1]}>[^/]+)" if token.startswith("{") else re.escape(token))
    return re.compile(out + r"\Z", re.DOTALL)


class OwnerMap:
    def __init__(self, text):
        """`text` is the map file's content. Raises ValueError on a map that says something this tool does not read."""
        data = tomllib.loads(text)
        self.exceptions = data.get("broad_exceptions", {})
        self.rules = []
        for p in data.get("part", []):
            name, kind = p.get("name"), p.get("kind")
            if not name or kind not in ("part", "shared", "record") or not (p.get("owns") or p.get("catch_all")) \
                    or set(p) - {"name", "kind", "handling", "owns", "catch_all"} \
                    or (kind == "shared") != (p.get("handling") in ("generate", "split", "one-owner")):
                raise ValueError(f"{MAP_FILE}: part {name!r} has a missing or unknown field")
            self.rules += [Rule(name, kind, g, key == "catch_all", compile_glob(g))
                           for key in ("owns", "catch_all") for g in p.get(key, [])]
        if not self.rules:
            raise ValueError(f"{MAP_FILE}: no part")

    def place(self, path):
        """(owner, rule) of the first rule that matches; (NO_RULE, None) when none does."""
        for rule in self.rules:
            if m := rule.regex.match(path):
                return re.sub(r"\{(\w+)\}", lambda k: m[k[1]], rule.part), rule
        return NO_RULE, None


def tracked(repo):
    done = subprocess.run(["git", "ls-files", "-z"], cwd=repo, capture_output=True, text=True, check=True)
    return [f for f in done.stdout.split("\0") if f]


def faults(owner_map, files, broad):
    out, used = [], set()
    for f in files:
        _, rule = owner_map.place(f)
        used.add(rule)
        if rule is None:
            out.append(f"no rule places {f}")
    out += [f"{r.part}: {r.glob} places no file (nothing matches it, or earlier rules take every match)"
            for r in owner_map.rules if r not in used]
    for f in broad:
        owner, rule = owner_map.place(f)
        reason = owner_map.exceptions.get(f, "").strip()
        if rule and rule.kind == "part" and not reason:
            out.append(f"{f} is read by most tests but sits in the part {owner}; move it to a shared part or write "
                       "its reason under [broad_exceptions]")
    out += [f"the exception for {f} is not needed" for f in owner_map.exceptions
            if f not in broad or (rule := owner_map.place(f)[1]) is None or rule.kind != "part"]
    return out


def line(path, owner, rule):
    return f"{owner}\t{path}" + (f"\tcatch-all {rule.glob}" if rule and rule.catch_all else "")


def main(argv=None, repo=REPO, broad=BROAD):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("place").add_argument("files", nargs="+")
    for name in ("count", "catch-all", "validate"):
        sub.add_parser(name)
    args = ap.parse_args(argv)
    try:
        owner_map = OwnerMap((Path(repo) / MAP_FILE).read_text())
    except (OSError, ValueError) as e:  # a TOML error is a ValueError
        print(f"owner_map: {e}", file=sys.stderr)
        return 2
    if args.cmd == "place":
        for f in args.files:
            print(line(f, *owner_map.place(f)))
        return 0
    files = tracked(repo)
    if args.cmd == "catch-all":
        for f in files:
            owner, rule = owner_map.place(f)
            if rule and rule.catch_all:
                print(line(f, owner, rule))
    elif args.cmd == "count":
        per, owners = Counter(), defaultdict(set)
        for f in files:
            owner, rule = owner_map.place(f)
            key = f"{rule.part} ({rule.kind}" if rule else NO_RULE
            per[key] += 1
            owners[key].add(owner)
        for key, n in per.most_common():
            many = f", {len(owners[key])} parts" if "{" in key else ""
            print(f"{n:7d} {key}" + (many + ")" if key != NO_RULE else ""))
        print(f"{per.total():7d} total")
    else:
        found = faults(owner_map, files, broad)
        print("\n".join(found) or f"ok: {len(files)} files, {len(owner_map.rules)} rules")
        return 1 if found else 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
