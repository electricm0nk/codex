#!/usr/bin/env python3
"""Check a brief, dispatch prompt or package doc before it is dispatched (AGENTS.md rules 8 and 9).

    python3 scripts/brief_check.py <file.md|-> [--json]

Two checks, run from inside the repo (the paths are resolved against `git ls-files` and the disk):

  missing-path  a repo-looking path (holds a '/' and starts with a top folder of the repo, or ends in a known
                extension) that is neither tracked nor on disk, relative to the repo root or to the doc's folder.
                Exempt: a path the text marks as to be made (`new:`, `add` or `create` right before it, or any path
                under a heading that says create / new files), and a path holding a glob or placeholder (<..>, *,
                $VAR, {..}, N). Paths inside code fences are checked too: a command must name real files.
  bare-figure   a countable figure ("377 tests", "86.6 %", "214 of 1,404") whose paragraph holds no backticked
                command and no code block right after it, and that is not marked an estimate (about, ~, estimate).
                Not counted: dates, times, versions, ids (PR, card, §, step, rule, exit, port...), hashes, numbers in
                code, decimals that are not percents, model names, headings, parameters (--flag 300, at most 5,
                up to 16), durations and sizes, required counts (a sentence with must / shall / should,
                "exactly 21"), a count (not a percent) right after "=", the operands of arithmetic shown in the
                line, a number after a capitalised name ("Java 25") or an abbreviation ("EL 5"), dimensions
                ("7 x 11") and a list item joined by "+" to a word ("4 pouches + chalk").

Exit 0 = clean, 1 = findings, 2 = bad input. The checker prefers missing a figure to raising a false alarm.
"""
from __future__ import annotations

import argparse, json, re, subprocess, sys
from pathlib import Path

CANNOT_SEE = ("cannot see: a figure whose command is stale or wrong, a path that exists but is the wrong one, "
              "a word used with the wrong meaning, a wrong figure marked about or ~, a bare filename with no '/', "
              "a shorthand path whose first folder is not a top folder of the repo, a figure in a paragraph that "
              "holds any backticked command (even one that has nothing to do with the figure)")

EXTS = {"md", "py", "sh", "rs", "ts", "tsx", "mjs", "js", "json", "jsonl", "tsv", "csv", "toml", "yml", "yaml",
        "lst", "pcc", "txt", "html", "css", "env"}
PATH_RE = re.compile(r"(?<![\w/.\-~$])((?:\.{1,2}/)?[\w.\-]+(?:/[\w.\-*<>{}$]*)+)")
CREATE_HEADING = re.compile(r"\b(create|new files?|to be made|to make)\b", re.I)
PLACEHOLDER_SEG = re.compile(r"(^|[-_.])(N|NN|X|XX|YYYY|MM|DD)([-_.]|$)")

CMD_WORDS = {"cd", "python3", "python", "awk", "git", "grep", "rg", "wc", "find", "jq", "gh", "cargo", "bash", "sh",
             "ls", "test", "sed", "sqlite3", "npm", "node", "cat", "sort", "uniq", "head", "tail", "cut", "du",
             "df", "stat", "diff", "comm", "xargs", "make", "npx"}
NUM = r"\d{1,3}(?:,\d{3})+|\d+(?:\.\d+)?"
FIG_RE = re.compile(rf"(?<![\w.\-–/#§:+$])({NUM})(\s?%|(?=\s+of\s+(?:{NUM})\b)|(?=\s+[a-z][a-z\-]+))(?![\w])")
STOP_NEXT = {"is", "are", "was", "were", "the", "a", "an", "and", "or", "to", "in", "on", "at", "for", "by", "with",
             "from", "as", "if", "then", "so", "but", "be", "it", "this", "that", "than", "per", "via", "into",
             "times", "x", "am", "pm", "and/or", "is/are", "plus", "minus", "through", "until", "after", "before"}
UNIT_NEXT = re.compile(r"(?:lbs?|kg|oz|ft|ms|s|sec|secs|seconds?|mins?|minutes?|h|hrs?|hours?|days?|weeks?|"
                       r"months?|years?|"
                       r"[kKmMgGtT]i?[bB]|gb|mb|kb|bytes?|cores?|threads?|cpus?|px|pt|dpi|mm|cm|in|"
                       r"st|nd|rd|th|am|pm|digits?|chars?|characters?|columns?|cols?)\b")
ID_PREV = re.compile(r"(?:pr|prs|issue|issues|card|cards|step|steps|stage|stages|phase|rule|rules|section|item|items|"
                     r"line|lines|row|col|column|exit|port|run|runs|wave|cycle|epic|level|levels|page|pages|"
                     r"chapter|version|tier|batch|lane|lanes|round|day|week|part|option|figure|table|"
                     r"opus|sonnet|haiku|fable|claude|python|node|gh|v|no|number|commit|head|build|pass|"
                     r"slot|guest|test-0|tranche|wave|attempt|try|cap|limit|max|maximum|min|minimum|top|first|last|"
                     r"every|each|within|most|to|least|than|over|under|exactly|x|×|-n|-l|-j|--\w[\w-]*)$", re.I)
DETERMINERS = {"The", "All", "Only", "Each", "Every", "These", "Those", "Both", "Its", "Our", "Their", "This", "That",
               "Another", "Any", "Some", "Over", "Under", "Of", "In", "With", "And", "But", "Then", "Now", "So"}
EST_PREV = re.compile(r"(?:~|≈|about|around|roughly|approx\.?|approximately|circa|nearly|almost|some|expected|"
                      r"estimated?)\s*$", re.I)


def repo_root(start: Path) -> Path:
    out = subprocess.run(["git", "-C", str(start), "rev-parse", "--show-toplevel"], capture_output=True, text=True)
    if out.returncode != 0:
        raise OSError(f"{start} is not inside a git repo")
    return Path(out.stdout.strip())


def tracked(root: Path) -> tuple[set[str], set[str], set[str], set[str]]:
    files = subprocess.run(["git", "-C", str(root), "ls-files"], capture_output=True, text=True,
                           check=True).stdout.splitlines()
    dirs = {"/".join(f.split("/")[:i]) for f in files for i in range(1, f.count("/") + 1)}
    tops = {f.split("/")[0] for f in files if "/" in f}
    # a tail of a tracked path ("src/x.ts" for apps/desktop/src/x.ts) counts: briefs cd into a sub-tree
    suffixes = {f.split("/", i)[-1] for f in files for i in range(1, f.count("/") + 1)}
    suffixes |= {d.split("/", i)[-1] for d in dirs for i in range(1, d.count("/") + 1)}
    return set(files), dirs, tops, suffixes


def _strip_code(line: str) -> str:
    return re.sub(r"`[^`]*`", lambda m: " " * len(m.group(0)), line)


def _has_command(text: str) -> bool:
    for span in re.findall(r"`([^`]+)`", text):
        first = span.strip().split(" ")[0] if span.strip() else ""
        if re.fullmatch(r"[A-Z]{3,6}", first):  # a named command the doc defines (`OWN`, `MECH E4.13a`)
            return True
        if " " in span.strip() and (first in CMD_WORDS or re.search(r"\.(py|sh)$", first)
                                    or "|" in span or first.startswith("./")):
            return True
    return False


def _blocks(lines: list[str]):
    """Yield (paragraph line numbers, fence_after) for prose; code fences are skipped and attach to the
    paragraph right before them."""
    para: list[int] = []
    in_fence = False
    out = []
    for i, raw in enumerate(lines, 1):
        s = raw.strip().lstrip(">").strip()
        if s.startswith("```") or s.startswith("~~~"):
            if not in_fence and para:
                out.append([para, True]); para = []
            elif not in_fence and out:
                out[-1][1] = True
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        new_item = re.match(r"([-*+]|\d+[.)])\s", s) or s.startswith("#") or s.startswith("|")
        if not s or new_item:
            if para:
                out.append([para, False]); para = []
            if not s:
                continue
        para.append(i)
    if para:
        out.append([para, False])
    return out


def check_paths(lines, root: Path, doc_dir: Path, known):
    files, dirs, tops, suffixes = known
    findings = []
    create_section = False
    rel_doc = doc_dir.resolve().relative_to(root.resolve()).as_posix() if doc_dir.resolve().is_relative_to(
        root.resolve()) else None
    for i, line in enumerate(lines, 1):
        s = line.strip()
        if s.startswith("```") or s.startswith("~~~"):
            continue
        if s.startswith("#"):
            create_section = bool(CREATE_HEADING.search(s))
            continue
        if create_section:
            continue
        for m in PATH_RE.finditer(line):
            p = m.group(1)
            before = line[max(0, m.start() - 10):m.start()]
            if (re.search(r"\b(new[:,]|add|create)\s*`?$", before, re.I)
                    or re.match(r"[\s`*_]*\(?new\b", line[m.end():])):
                continue
            if "://" in line[max(0, m.start() - 12):m.end() + 3] or line[m.end():m.end() + 3] == "://":
                continue
            if line[m.end():m.end() + 1] in ("[", "?", "{", "<", "(") and line[m.end():m.end() + 1]:
                continue  # glob or placeholder continues past the match
            if re.search(r"\bgrep(\s+-\w+)*\s+['\"]?\^?$", line[:m.start()]):
                continue  # a grep pattern, not a file
            if (re.search(r"(!\s*-[efd]|test\s+!\s+-[efd]|\b(removed|deleted|retired|old|stray))\s*`?$", line[:m.start()])
                    or re.match(r"[\s`*_]*\(?(deleted|removed)\b", line[m.end():])):
                continue  # the text says the path is gone
            if "..." in p or line[m.end():m.end() + 1] == "…" or p.endswith(("-", "_")):
                continue  # a path cut short on purpose
            p = re.split(r"::|#|:\d", p)[0].rstrip(".,;:)")
            if not p or any(c in p for c in "<>*${}") or "..." in p:
                continue
            segs = [x for x in p.split("/") if x not in ("", ".")]
            if not segs or any(PLACEHOLDER_SEG.search(x) for x in segs):
                continue
            ext = segs[-1].rsplit(".", 1)[-1] if "." in segs[-1] else ""
            if segs[0] not in tops and (ext not in EXTS or not (doc_dir / segs[0]).is_dir()):
                continue  # shorthand like `ui/App.tsx` is not checked; a doc-relative folder's leaf is
            if segs[0].startswith(".") and segs[0] not in ("..",) and segs[0] not in tops:
                continue
            if not ext and len(segs) < 3 and not p.endswith("/"):
                continue  # "docs/git" in prose; a folder is checked when it has 3 parts or a trailing '/'
            norm = "/".join(segs)
            cands = [norm]
            if rel_doc is not None:
                cands.append(Path(rel_doc, *segs).as_posix())
            if any(c in files or c in dirs or (root / c).exists() for c in cands) or norm in suffixes:
                continue
            if any((doc_dir / c).exists() for c in [norm]):
                continue
            findings.append({"line": i, "kind": "missing-path", "text": norm})
    if findings:  # an ignored path (node_modules, target) is made by a build, not by the repo
        paths = sorted({f["text"] for f in findings})  # with '/' too: a dir-only pattern (`target/`) needs it
        ignored = set(subprocess.run(["git", "-C", str(root), "check-ignore", "--no-index", "--", *paths,
                                      *[p.rstrip("/") + "/" for p in paths]],
                                     capture_output=True, text=True).stdout.split())
        findings = [f for f in findings if f["text"] not in ignored and f["text"].rstrip("/") + "/" not in ignored]
    return findings


def check_figures(lines):
    findings = []
    for para, fence_after in _blocks(lines):
        if fence_after:
            continue
        text = "\n".join(lines[i - 1] for i in para)
        if _has_command(text):
            continue
        for i in para:
            raw = lines[i - 1]
            s = raw.strip().lstrip(">").strip()
            if s.startswith("#"):
                continue
            line = _strip_code(raw)
            if re.search(r"\bestimat", line, re.I):
                continue
            # dates, times and versions are blanked first so their parts never read as counts
            line = re.sub(r"\d{4}-\d{2}-\d{2}(?:[T ]\d{2}:\d{2}(?::\d{2})?Z?)?|\d{1,2}:\d{2}|v?\d+(?:\.\d+){2,}",
                          lambda m: " " * len(m.group(0)), line)
            for m in FIG_RE.finditer(line):
                num = m.group(1)
                value = float(num.replace(",", ""))
                pct = bool(m.group(2).strip())
                tail = line[m.end():].lstrip()
                nxt = re.match(r"[\w\-/]+", tail)
                nxt = nxt.group(0).lower() if nxt else ""
                prev = line[:m.start()].rstrip()
                if not pct:
                    if nxt in STOP_NEXT or UNIT_NEXT.fullmatch(nxt) or value < 3:
                        continue
                    if "." in num:  # a count is whole; "6.09 development" is a version
                        continue
                    if re.fullmatch(r"(19|20)\d\d", num):
                        continue
                    if "," not in num and len(num) >= 6:
                        continue
                last = prev.split()[-1] if prev.split() else ""
                if EST_PREV.search(prev.rstrip("*_ ")) or ID_PREV.search(last):
                    continue
                sentence = re.split(r"[.!?]\s", prev)[-1]
                if re.search(r"\b(must|shall|should)\b", sentence, re.I):
                    continue  # a required count in a spec, not a claim
                before = prev.split()[-2] if len(prev.split()) > 1 else ""
                if (not pct and re.fullmatch(r"[A-Z][a-z]+", last) and last not in DETERMINERS
                        and (re.fullmatch(r"[a-z][\w\-']*", before) or not nxt.endswith("s"))):
                    continue  # "Java 25 requirement", "Decision 45 has": a name, not a count ("All 13 books" is)
                if re.fullmatch(r"[A-Z]{2,4}", last):
                    continue  # "EL 5", "APL 1": an abbreviation's value, not a count
                if re.match(r"[\w\-]+\s+(\+\s*[A-Za-z]|[×x*]\s)", tail):
                    continue  # "4 pouches + chalk", "8 specialties × 21": a list or an operand, not a count
                if prev.endswith("=") and nxt != "of" and not pct:
                    continue  # "13 x 13 = 169 computes": the result of arithmetic shown in the line
                if re.search(r"\b(steps?|stages?|items?|rules?|sections?|§§?|cards?|epics?|phases?|waves?|runs?|"
                             r"levels?|tiers?|pages?|chapters?|lines?)"
                             r"\s+[\d.,\s]*(and|or|to|through)$", prev, re.I):
                    continue  # "steps 2 and 3"
                if re.search(rf"(?:{NUM})\s+of$", prev):  # the M of "N of M" is reported with its N
                    continue
                if re.search(r"\b(at most|up to|at least|no more than|more than|fewer than|less than)$", prev, re.I):
                    continue
                pos = re.match(rf"\((\d+) of (\d+)\)", line[m.start() - 1:]) if m.start() else None
                if pos and int(pos.group(2)) < 20:  # shortcut: "(3 of 11)" read as a position, not a count
                    continue
                if nxt == "of" and not pct and not re.match(rf"of\s+({NUM})\b", tail):
                    continue
                snippet = (num + line[m.end(1):m.end()] + (" " + " ".join(tail.split()[:2]) if not pct else "")).strip()
                findings.append({"line": i, "kind": "bare-figure", "text": " ".join(snippet.split())})
    return findings


def check_text(text: str, root: Path, doc_dir: Path, known=None):
    lines = text.splitlines()
    if lines and lines[0].strip() == "---":  # YAML front matter is metadata, not prose
        end = next((k for k in range(1, len(lines)) if lines[k].strip() == "---"), 0)
        lines = [""] * (end + 1) + lines[end + 1:]
    known = known or tracked(root)
    out = check_paths(lines, root, doc_dir, known) + check_figures(lines)
    return sorted(out, key=lambda f: (f["line"], f["kind"]))


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("file", help="brief file, or - for stdin")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    try:
        if a.file == "-":
            text, doc_dir = sys.stdin.buffer.read().decode("utf-8"), Path.cwd()
        else:
            path = Path(a.file)
            text, doc_dir = path.read_bytes().decode("utf-8"), path.resolve().parent
        root = repo_root(doc_dir)
    except (OSError, UnicodeDecodeError) as exc:
        print(f"brief_check: bad input: {a.file}: {exc}", file=sys.stderr)
        return 2
    findings = check_text(text, root, doc_dir)
    for f in findings:
        f["file"] = a.file
    kinds = {k: sum(f["kind"] == k for f in findings) for k in ("missing-path", "bare-figure")}
    n = len(findings)
    summary = (f"brief_check: {n} finding{'s' if n != 1 else ''} ({kinds['missing-path']} missing-path, "
               f"{kinds['bare-figure']} bare-figure) in {a.file}")
    if a.json:
        print(json.dumps({"file": a.file, "findings": findings, "summary": summary, "cannot_see": CANNOT_SEE},
                         indent=2))
    else:
        for f in findings:
            print(f"{a.file}:{f['line']}: {f['kind']}: {f['text']}")
        print(summary)
        print(CANNOT_SEE)
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
