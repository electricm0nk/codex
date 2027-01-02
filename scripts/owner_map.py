#!/usr/bin/env python3
"""The owner map: which part of the repo a file belongs to, read from scripts/owner-map.toml.

  owner_map.py place <file>...   the owner of each file, and the glob when only a catch-all places it
                                 (files are relative to the repo root; a file need not exist)
  owner_map.py count             tracked files per part, and a total that equals `git ls-files | wc -l`
  owner_map.py catch-all         the tracked files only a catch-all rule places: no part claims them by name
  owner_map.py validate          exit 1 on a tracked file with no rule, on a glob that places no file, and on a file
                                 most tests read (BROAD in affected_tests.py) in a part with no written exception
  owner_map.py check --part <part>[,<part>] --base <ref> [--package docs/stc/<folder>]
                                 exit 1 with one line per changed file outside the parts, and its owner. It reads the
                                 commits since <ref>, uncommitted and untracked files; a rename counts as both paths.
  owner_map.py check --pr-body --base <ref>
                                 the same, with the scope from the line of a pull request body in $PR_BODY:
                                 `Write-scope: <part> [<part>...] [docs/stc/<folder>]`, or `Write-scope: lead <reason>`

Exit: 0 fine, 1 a fault `validate` found or a file `check` found outside, 2 bad input or a bad map.

`check` always allows the session's own package folder and its own retro event file: one that does not exist at the
base, or the one of $RETRO_ACTOR. It reads the map of the base commit, so a session cannot widen its own part.

The map is about names. It does not see that a file holds code of a second system, or that a change in one part
breaks another.
"""
import argparse, os, re, subprocess, sys, tomllib
from collections import Counter, defaultdict
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))
from affected_tests import BROAD, changed_files, git  # noqa: E402
from retro import slugify  # noqa: E402

REPO = Path(__file__).resolve().parents[1]
MAP_FILE = "scripts/owner-map.toml"
NO_RULE = "NO RULE"
EVENT_FILE = re.compile(r"docs/retro/events/([^/]+)\.jsonl")
PACKAGES = "docs/stc"
PACKAGE = re.compile(PACKAGES + "/stc-[^/]+")
SCOPE_HELP = f"""Put exactly one such line in the pull request body, then re-run the failed job:
  Write-scope: <part> [<part>...] [{PACKAGES}/<your package folder>]
  Write-scope: lead <reason>      (only a join or a package pull request)
`python3 scripts/owner_map.py place <file>` prints the part of a file."""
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


def read_scope(body):
    """(parts, package) of the body's write-scope line; None for a lead's. Raises ValueError without one usable line."""
    found = re.findall(r"^Write-scope:[ \t]*(.*?)\s*$", body, re.MULTILINE)
    if len(found) != 1:
        raise ValueError(f"the pull request body has {len(found)} lines that start with `Write-scope:`, not 1")
    words = re.split(r"[,\s]+", found[0])
    if words[0] == "lead" and len(words) > 1:
        return None
    packages = [w for w in words if w.startswith("docs/")]
    parts = [w for w in words if w and w not in packages]
    if not parts or parts[0] == "lead" or len(packages) > 1:
        raise ValueError("the write-scope line needs a part, or `lead` and a reason")
    return parts, packages[0] if packages else None


def outside(repo, base, parts, package):
    """(changed files, [(file, owner)] outside the parts, a note or None). Raises ValueError on bad input."""
    files = changed_files(repo, base)
    note = None
    if git(repo, "ls-tree", "--name-only", base, "--", MAP_FILE):
        text = git(repo, "show", f"{base}:{MAP_FILE}")
    else:
        text = (Path(repo) / MAP_FILE).read_text()
        note = f"{base} has no {MAP_FILE}; the map is read from the working tree"
    owner_map = OwnerMap(text)
    names = list(dict.fromkeys(r.part for r in owner_map.rules))
    for p in parts:
        if not any(compile_glob(n).match(p) for n in names):
            raise ValueError(f"no part {p!r}; the parts are: {', '.join(names)}")
    package = package and package.removesuffix("/")
    if package and not PACKAGE.fullmatch(package):
        raise ValueError(f"{package!r} is not a package folder ({PACKAGES}/stc-<number>-<name>)")
    actor = os.environ.get("RETRO_ACTOR")
    own_event = actor and slugify(actor)
    foreign = []
    for f in files:
        owner = owner_map.place(f)[0]
        event = EVENT_FILE.fullmatch(f)
        if owner in parts or package and f.startswith(package + "/") \
                or event and (event[1] == own_event or not git(repo, "ls-tree", "--name-only", base, "--", f)):
            continue
        foreign.append((f, owner))
    return files, foreign, note


def check(repo, args):
    if args.pr_body:
        scope = read_scope(os.environ.get("PR_BODY", ""))
        if scope is None:
            print("write scope not checked: a lead's pull request, for the reason its body gives")
            return 0
        parts, package = scope
    else:
        parts, package = [p for given in args.part for p in re.split(r"[,\s]+", given) if p], args.package
        if not parts:
            raise ValueError("--part names no part")
    files, foreign, note = outside(repo, args.base, parts, package)
    if note:
        print(note)
    print("\n".join(f"{f} belongs to {owner}, outside {', '.join(parts)}" for f, owner in foreign)
          or f"ok: {len(files)} changed files inside {', '.join(parts)}")
    return 1 if foreign else 0


def line(path, owner, rule):
    return f"{owner}\t{path}" + (f"\tcatch-all {rule.glob}" if rule and rule.catch_all else "")


def main(argv=None, repo=REPO, broad=BROAD):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("place").add_argument("files", nargs="+")
    for name in ("count", "catch-all", "validate"):
        sub.add_parser(name)
    scope = sub.add_parser("check")
    given = scope.add_mutually_exclusive_group(required=True)
    given.add_argument("--part", action="append")
    given.add_argument("--pr-body", action="store_true")
    scope.add_argument("--base", required=True)
    scope.add_argument("--package")
    args = ap.parse_args(argv)
    if args.cmd == "check":
        if args.pr_body and args.package:
            ap.error("--package goes with --part; a pull request names its package on the write-scope line")
        try:
            return check(repo, args)
        except (OSError, ValueError) as e:
            print(f"owner_map: {e}", *([SCOPE_HELP] if args.pr_body else []), sep="\n", file=sys.stderr)
            return 2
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
