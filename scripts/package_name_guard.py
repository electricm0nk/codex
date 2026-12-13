#!/usr/bin/env python3
"""Count package names and package paths in code, outside comments, and in names.

A package name is a release-bundle tag (the SD-, stc- and tranche- forms with a
number, the sd<n>_ / Sd<n> identifier forms) or a package path (the docs release
and stc folders). Rules: docs/stc/stc-44-test-and-package-hygiene/decisions.md
section 9 (comments and docs are allowed; names, code, strings and data are not).

Counted classes:
  file_or_folder_name    a tracked file or folder whose own name holds a package name
  test_or_function_name  a fn/def/function/shell-function name, or a JS test title
  other_identifier       any other code token (types, modules, constants, calls)
  string_or_data         a string literal, or any data file content (json, yaml, ...)
  package_path_read      a package path outside a comment (the release pointer excepted)

Listed by name, never counted: LEGACY_WIRE_VALUES, each with the version that retires it.

Never counted: comments (kept as class `comment` for the hand check), *.md, docs/, archived-tests/.

Without --baseline it counts only and exits 0 unless the scan itself fails. With
--baseline FILE it is a ratchet: it exits 1 when any counted class rises above the
`by_class` counts in FILE (a --json report). A fall passes; lower FILE in the same
commit so the ratchet holds the new floor. Standard library only.

Usage:
  python3 scripts/package_name_guard.py [--root DIR] [--json OUT] [--hits OUT.tsv]
                                        [--baseline scripts/package_name_guard_baseline.json]
"""

import argparse
import bisect
import json
import re
import subprocess
import sys
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

FILE_NAME = "file_or_folder_name"
FUNCTION = "test_or_function_name"
IDENTIFIER = "other_identifier"
STRING = "string_or_data"
PATH_READ = "package_path_read"
COMMENT = "comment"
LEGACY = "legacy_wire_value"
COUNTED_CLASSES = (FILE_NAME, FUNCTION, IDENTIFIER, STRING, PATH_READ)

# The one allowed package-path read (decisions.md section 8), moved to docs/stc/ by E4.4.
RELEASE_POINTER = "docs/stc/current-release.json"

# Wire values installed apps or published evidence still carry, listed by name, never counted (DEF-5):
# the update file's old-form notes label (decisions.md section 20), its release id (section 21 D-16), and
# the promotion-evidence id and GitHub labels (section 21 D-20).
LEGACY_WIRE_VALUES = {
    "docs/release/SD-16/release-notes.md": "retire in 0.48",
    "STC-CODEX-SD-16": "retire in 0.48",
    "codex-tranche-2-5": "retire in 0.48",
    "tranche-2-5": "retire in 0.48",
    "tranche-2.5": "retire in 0.48",
    "sd-16-e8": "retire in 0.48",
}
_LEGACY_NAMES = sorted((v for v in LEGACY_WIRE_VALUES if not v.startswith("docs/")), key=len, reverse=True)
LEGACY_NAME_RE = re.compile(r"(?<![A-Za-z0-9_.-])(?:" + "|".join(map(re.escape, _LEGACY_NAMES)) + r")(?![A-Za-z0-9_])")

# Files whose test inputs are package names by design (decisions.md section 21 D-18): skipped whole,
# each with its reason. Every other file is counted.
DETECTOR_INPUTS = {
    "scripts/tests/test_identifier_discipline_audit.sh":
        "selftest of the identifier audit: each case feeds it a bundle-tagged name it must catch",
    "apps/desktop/src/feedback/docCommentHygiene.test.ts":
        "doc-comment hygiene check: its pattern and message name the tag it forbids",
}

# Superset of the section 9 list: also sd<n> with no separator, camel Sd<n>,
# tranche/<n>, and the tranche-* branch glob (D-5: a workflow trigger counts).
NAME_RE = re.compile(
    r"(?<![A-Za-z0-9])(?i:sd-?\d+|stc-\d+|tranche[-/]?\d+|tranche-\*)(?![0-9])"
    r"|(?<=[a-z])Sd\d+"
)
PATH_RE = re.compile(r"docs/(?:release|stc)/[^\s\"'`)\]},;<>|]*")
# A lock file's subresource-integrity hash is base64, which can spell a package name by chance.
SRI_HASH_RE = re.compile(r"sha(?:256|384|512)-[A-Za-z0-9+/]+=*")
# Loose superset for the git grep prefilter; NAME_RE/PATH_RE decide.
PREFILTER = r"sd-?[0-9]|stc-[0-9]|tranche|docs/(release|stc)/"

C_EXT = {".rs": "rust", ".ts": "js", ".tsx": "js", ".js": "js", ".jsx": "js",
         ".mjs": "js", ".cjs": "js", ".typ": "c", ".css": "c", ".c": "c",
         ".h": "c", ".go": "c", ".java": "c"}
HASH_EXT = {".py": "py", ".sh": "sh", ".bash": "sh", ".yml": "hashdata",
            ".yaml": "hashdata", ".toml": "hashdata",
            ".env": "hashdata", ".cfg": "hashdata", ".ini": "hashdata"}
FTL_EXT = ".ftl"  # FreeMarker template: `<#-- ... -->` is a comment, the rest is output text (data)
LINEHASH_EXT = {".txt", ".tsv", ".csv", ".lst", ".pcg"}  # '#' opens a comment only at line start
HASH_NAMES = {".gitignore", ".gitattributes", ".dockerignore", "Dockerfile", "Makefile"}
CODE_LANGS = {"rust", "js", "c", "py", "sh"}

DOES_NOT_COVER = [
    "a package referenced another way (a card id alone, a date, a bundle title)",
    "JS regex literals and template ${...} nesting: a template is one string",
    "JSX text between tags is read as code (other_identifier), not as a string",
    "Python docstrings are recognised by shape (a bare triple-quoted statement), not by AST",
    "shell: $'...' strings and nested command substitution quoting",
    "YAML/TOML multi-line quoted scalars: a quote closes at end of line",
    "binary files (git grep -I) and untracked files",
    "extensions outside the C-style, hash-comment and data maps are read as data",
    "HTML: script code is read as data (string_or_data), not split into identifiers and strings",
    "txt/tsv/csv/lst/pcg: '#' opens a comment only at line start; a format with another comment mark is all data",
]


@dataclass
class Hit:
    path: str
    line: int
    cls: str
    match: str

    @property
    def top(self):
        return self.path.split("/", 1)[0] if "/" in self.path else "."


def language(rel, text):
    name = rel.rsplit("/", 1)[-1]
    ext = ("." + name.rsplit(".", 1)[-1]) if "." in name.lstrip(".") else ""
    if ext in C_EXT:
        return C_EXT[ext]
    if ext == FTL_EXT:
        return "ftl"
    if ext in HASH_EXT:
        return HASH_EXT[ext]
    if name in HASH_NAMES:
        return "hashdata"
    if ext in LINEHASH_EXT:
        return "linehash"
    if ext in (".html", ".htm"):
        return "html"
    first = text.split("\n", 1)[0]
    if first.startswith("#!"):
        if "python" in first:
            return "py"
        if "node" in first:
            return "js"
        if "sh" in first:
            return "sh"
    return "data"


# ---------------------------------------------------------------------------
# Lexers: return a list of (start, end, kind, flag); kind is "comment" or
# "string"; flag marks a JS test title or a Python docstring. Code is the rest.
# ---------------------------------------------------------------------------

RUST_CHAR = re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^\\'\n])'")
RUST_RAW = re.compile(r'b?r(#*)"')
JS_TEST_TITLE = re.compile(r"\b(?:it|test|describe)(?:\.\w+)*\s*\(\s*$")


def _quoted_end(text, i, quote, escapes=True, stop_at_newline=False):
    """Index just past the closing quote of a string opened at text[i]."""
    j = i + 1
    n = len(text)
    while j < n:
        ch = text[j]
        if escapes and ch == "\\":
            j += 2
            continue
        if ch == quote:
            return j + 1
        if stop_at_newline and ch == "\n":
            return j
        j += 1
    return n


def lex_c(text, lang):
    segs = []
    i, n = 0, len(text)
    while i < n:
        ch = text[i]
        two = text[i:i + 2]
        if two == "//":
            j = text.find("\n", i)
            j = n if j < 0 else j
            segs.append((i, j, COMMENT, False))
            i = j
        elif two == "/*":
            depth, j = 1, i + 2
            while j < n and depth:
                if lang == "rust" and text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            segs.append((i, j, COMMENT, False))
            i = j
        elif lang == "rust" and ch in "br" and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")) \
                and RUST_RAW.match(text, i):
            m = RUST_RAW.match(text, i)
            close = '"' + m.group(1)
            j = text.find(close, m.end())
            j = n if j < 0 else j + len(close)
            segs.append((i, j, STRING, False))
            i = j
        elif ch == '"' or (lang != "rust" and ch in "'`"):
            # a JS/C '...' or "..." string never crosses a line end: JSX prose like `It's` cannot open one
            j = _quoted_end(text, i, ch, stop_at_newline=lang != "rust" and ch != "`")
            line_start = text.rfind("\n", 0, i) + 1
            title = lang == "js" and bool(JS_TEST_TITLE.search(text[line_start:i]))
            segs.append((i, j, STRING, title))
            i = j
        elif lang == "rust" and ch == "'":
            m = RUST_CHAR.match(text, i)
            if m:
                segs.append((i, m.end(), STRING, False))
                i = m.end()
            else:
                i += 1  # a lifetime
        else:
            i += 1
    return segs


def lex_py(text):
    segs = []
    i, n = 0, len(text)
    depth = 0
    last = "\n"  # last significant code character ("" would be `in` every string)
    while i < n:
        ch = text[i]
        if ch == "#":
            j = text.find("\n", i)
            j = n if j < 0 else j
            segs.append((i, j, COMMENT, False))
            i = j
        elif ch in "\"'":
            triple = text[i:i + 3] == ch * 3
            if triple:
                j = text.find(ch * 3, i + 3)
                while j > 0 and text[j - 1] == "\\":
                    j = text.find(ch * 3, j + 1)
                j = n if j < 0 else j + 3
            else:
                j = _quoted_end(text, i, ch, stop_at_newline=True)
            line_start = text.rfind("\n", 0, i) + 1
            prefix = text[line_start:i].rstrip("rRbBfFuU")
            doc = triple and depth == 0 and not prefix.strip() and last not in "=+%\\,"
            segs.append((i, j, COMMENT if doc else STRING, doc))
            last = ch
            i = j
        else:
            if ch in "([{":
                depth += 1
            elif ch in ")]}":
                depth = max(0, depth - 1)
            if not ch.isspace():
                last = ch
            i += 1
    return segs


HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")


def lex_sh(text):
    segs = []
    i, n = 0, len(text)
    pending = []  # heredoc delimiters opened on the current line
    while i < n:
        ch = text[i]
        if ch == "\n":
            i += 1
            for delim in pending:
                start = i
                while i < n:
                    j = text.find("\n", i)
                    j = n if j < 0 else j
                    if text[i:j].strip() == delim:
                        segs.append((start, i, STRING, False))
                        i = j + 1 if j < n else n
                        break
                    i = j + 1
                else:
                    segs.append((start, n, STRING, False))
            pending = []
        elif ch == "#" and (i == 0 or text[i - 1] in " \t\n;|&("):
            j = text.find("\n", i)
            j = n if j < 0 else j
            segs.append((i, j, COMMENT, False))
            i = j
        elif ch == "\\":
            i += 2
        elif ch == "'":
            j = _quoted_end(text, i, "'", escapes=False)
            segs.append((i, j, STRING, False))
            i = j
        elif ch == '"':
            j = _quoted_end(text, i, '"')
            segs.append((i, j, STRING, False))
            i = j
        elif text.startswith("<<", i) and not text.startswith("<<<", i):
            m = HEREDOC.match(text, i)
            if m:
                pending.append(m.group(2))
                i = m.end()
            else:
                i += 2
        else:
            i += 1
    return segs


def lex_hashdata(text):
    segs = []
    i, n = 0, len(text)
    while i < n:
        ch = text[i]
        prev = text[i - 1] if i else "\n"
        if ch == "#" and prev in " \t\n":
            j = text.find("\n", i)
            j = n if j < 0 else j
            segs.append((i, j, COMMENT, False))
            i = j
        elif ch in "\"'" and prev in " \t\n:[{,=":
            j = _quoted_end(text, i, ch, escapes=ch == '"', stop_at_newline=True)
            segs.append((i, j, STRING, False))
            i = j
        else:
            i += 1
    return segs


LINEHASH_COMMENT = re.compile(r"^[ \t]*#[^\n]*", re.M)
FTL_COMMENT = re.compile(r"<#--.*?-->", re.S)
HTML_COMMENT = re.compile(r"<!--.*?-->|/\*.*?\*/|(?:^|(?<=[ \t]))//[^\n]*", re.S | re.M)


def lex_pattern(text, pattern):
    return [(m.start(), m.end(), COMMENT, False) for m in pattern.finditer(text)]


def lex(text, lang):
    if lang == "linehash":
        return lex_pattern(text, LINEHASH_COMMENT)
    if lang == "html":
        return lex_pattern(text, HTML_COMMENT)
    if lang == "ftl":
        return lex_pattern(text, FTL_COMMENT)
    if lang in ("rust", "js", "c"):
        return lex_c(text, lang)
    if lang == "py":
        return lex_py(text)
    if lang == "sh":
        return lex_sh(text)
    if lang == "hashdata":
        return lex_hashdata(text)
    return []


# ---------------------------------------------------------------------------
# Classification
# ---------------------------------------------------------------------------

FN_BEFORE = re.compile(r"\b(?:fn|def|function)\s+$")
SH_FN_AFTER = re.compile(r"[\w.-]*\s*\(\s*\)")


def scan_text(rel, text):
    lang = language(rel, text)
    segs = lex(text, lang)
    starts = [s[0] for s in segs]
    line_starts = [0] + [m.end() for m in re.finditer("\n", text)]

    def seg_at(pos):
        k = bisect.bisect_right(starts, pos) - 1
        if k >= 0 and segs[k][0] <= pos < segs[k][1]:
            return segs[k]
        return None

    def line_of(pos):
        return bisect.bisect_right(line_starts, pos)

    hits = []
    path_spans = []
    legacy_spans = [(m.start(), m.end()) for m in LEGACY_NAME_RE.finditer(text)] if _LEGACY_NAMES else []
    for a, b in legacy_spans:
        seg = seg_at(a)
        hits.append(Hit(rel, line_of(a), COMMENT if seg and seg[2] == COMMENT else LEGACY, text[a:b]))
    for m in PATH_RE.finditer(text):
        path_spans.append((m.start(), m.end()))
        seg = seg_at(m.start())
        if seg and seg[2] == COMMENT:
            hits.append(Hit(rel, line_of(m.start()), COMMENT, m.group()))
        elif m.group() in LEGACY_WIRE_VALUES:
            hits.append(Hit(rel, line_of(m.start()), LEGACY, m.group()))
        elif m.group() != RELEASE_POINTER:
            hits.append(Hit(rel, line_of(m.start()), PATH_READ, m.group()))

    hash_spans = [(m.start(), m.end()) for m in SRI_HASH_RE.finditer(text)]
    for m in NAME_RE.finditer(text):
        if any(a <= m.start() < b for a, b in path_spans + legacy_spans + hash_spans):
            continue  # part of a path, a legacy value already listed once, or an integrity hash
        seg = seg_at(m.start())
        if seg and seg[2] == COMMENT:
            cls = COMMENT
        elif seg:
            cls = FUNCTION if seg[3] else STRING
        elif lang not in CODE_LANGS:
            cls = STRING
        else:
            start = m.start()
            while start and (text[start - 1].isalnum() or text[start - 1] == "_"):
                start -= 1
            line_start = text.rfind("\n", 0, start) + 1
            before = text[line_start:start]
            is_fn = bool(FN_BEFORE.search(before)) or (
                lang == "sh" and not before.strip() and SH_FN_AFTER.match(text, start))
            cls = FUNCTION if is_fn else IDENTIFIER
        hits.append(Hit(rel, line_of(m.start()), cls, m.group()))
    return hits


ARCHIVE = "archived-tests/"  # retired tests, kept to read, never run or counted


def excluded(rel):
    return rel.startswith(("docs/", ARCHIVE)) or rel.endswith(".md") or rel in DETECTOR_INPUTS


def _git(root, *args):
    proc = subprocess.run(["git", "-C", str(root), *args], capture_output=True)
    if proc.returncode not in (0, 1):
        raise SystemExit(f"package_name_guard: git {' '.join(args)} failed: {proc.stderr.decode()}")
    return [p.decode("utf-8", "replace") for p in proc.stdout.split(b"\0") if p]


def scan_repo(root):
    root = Path(root)
    hits = []
    seen_folders = set()
    for rel in _git(root, "ls-files", "-z"):
        if excluded(rel):
            continue
        parts = rel.split("/")
        for k, part in enumerate(parts):
            if NAME_RE.search(part):
                key = "/".join(parts[:k + 1])
                if k == len(parts) - 1 or key not in seen_folders:
                    seen_folders.add(key)
                    hits.append(Hit(key, 0, FILE_NAME, part))
    candidates = _git(root, "grep", "-l", "-z", "-I", "-i", "-E", PREFILTER,
                      "--", ".", ":!docs", ":!*.md", ":!" + ARCHIVE)
    for rel in candidates:
        if excluded(rel):
            continue
        text = (root / rel).read_bytes().decode("utf-8", "replace")
        hits.extend(scan_text(rel, text))
    return hits


def summarize(hits):
    counted = [h for h in hits if h.cls in COUNTED_CLASSES]
    by_class = {c: 0 for c in COUNTED_CLASSES}
    by_class.update(Counter(h.cls for h in counted))
    by_pair = {}
    for h in counted:
        by_pair.setdefault(h.cls, Counter())[h.top] += 1
    return {
        "total": len(counted),
        "by_class": by_class,
        "by_top_folder": dict(sorted(Counter(h.top for h in counted).items())),
        "by_class_and_top_folder": {c: dict(sorted(v.items())) for c, v in sorted(by_pair.items())},
        "comment_hits_not_counted": sum(1 for h in hits if h.cls == COMMENT),
        "legacy_wire_values": [
            {"value": v, "retire": r,
             "hits": sorted(f"{h.path}:{h.line}" for h in hits if h.cls == LEGACY and h.match == v)}
            for v, r in LEGACY_WIRE_VALUES.items()],
        "does_not_cover": DOES_NOT_COVER,
    }


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--json", help="write the summary as JSON here")
    ap.add_argument("--hits", help="write every hit (comments included) as TSV here")
    ap.add_argument("--baseline", help="fail when any class's count rises above this --json report's by_class")
    args = ap.parse_args(argv)

    hits = scan_repo(args.root)
    report = summarize(hits)
    head = subprocess.run(["git", "-C", args.root, "rev-parse", "HEAD"], capture_output=True, text=True)
    report["head"] = head.stdout.strip() if head.returncode == 0 else None
    report["command"] = "python3 scripts/package_name_guard.py --json <out>"

    print("package-name guard (" + ("ratchet against " + args.baseline if args.baseline else
                                    "count only; does not fail the build") + ")")
    for c in COUNTED_CLASSES:
        print(f"  {c:24s} {report['by_class'][c]}")
    print("by top folder:")
    for top, v in report["by_top_folder"].items():
        print(f"  {top:24s} {v}")
    print(f"comment hits (not counted): {report['comment_hits_not_counted']}")
    print("legacy wire values (listed, not counted):")
    for lv in report["legacy_wire_values"]:
        print(f"  {lv['value']}  {lv['retire']}  ({len(lv['hits'])}: {', '.join(lv['hits'])})")
    print(f"total counted: {report['total']}")
    print("does not cover:")
    for line in DOES_NOT_COVER:
        print(f"  - {line}")

    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=2) + "\n")
    if args.hits:
        with open(args.hits, "w") as fh:
            fh.write("path\tline\tclass\tmatch\n")
            for h in sorted(hits, key=lambda h: (h.path, h.line, h.cls)):
                fh.write(f"{h.path}\t{h.line}\t{h.cls}\t{h.match}\n")
    if not args.baseline:
        return 0

    floor = json.loads(Path(args.baseline).read_text())["by_class"]
    risen = []
    for c in COUNTED_CLASSES:
        was, now = floor.get(c, 0), report["by_class"][c]
        if now != was:
            print(f"  {c}: {was} -> {now}")
        if now > was:
            risen.append(c)
    if risen:
        print(f"FAIL: package names rose in {', '.join(risen)}; run with --hits <out.tsv> to list them, "
              "and remove the name or move it into a comment or a doc")
        return 1
    print("PASS: no class rose above the baseline")
    return 0


if __name__ == "__main__":
    sys.exit(main())
