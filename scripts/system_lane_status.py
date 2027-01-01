#!/usr/bin/env python3
"""How far a game system's lane is: one row per `.pcc` under the system folder of the pinned PCGen data.

  system_lane_status.py <system> [--repo <root>]   writes docs/stc/system-lanes/<system>-status.md and
                                                    <system>-private-repo.tsv, prints the totals
  system_lane_status.py <system> --branch system/<system>-clean   reads the folders of that origin/ branch
  system_lane_status.py <system> --todo             prints the books that are open content and not done, one per
                                                    line (id, tab, PCGen path), grouped by publisher sub-folder
                                                    (`# <publisher>` lines); the book lanes take their list from it

A row: book id (`system_lane.book_id`), PCGen path, type (book: it owns files; campaign: it owns none, it lists
other books' files or `.pcc`; homebrew: never ingested), open content (`ISOGL:YES`, or an Open Game License
COPYRIGHT line), folder on the branch (its book.json is tracked in git), record count (record files in its folder),
check (green/red: `book_lane.py check`; none: no folder), pi_review (needed: a `LICENSE:` line of the `.pcc` claims
names, or a Product Identity hold rule holds it), held (H3: `book_lane.hold_reason`, `-` when none; a held book is
not in `--todo`), left out (P6: the reason `more-books-left-out.tsv` gives, `-` when none; not in `--todo`). Made by this command only, never by hand. A name the data flags (`NAMEISPI:YES`) is not written
in either file: it is `[redacted PI <8 hex of its SHA-256>]` (`hide_names`); `--todo` prints the paths as they are.

`<system>-private-repo.tsv` (operator ruling R4, 2026-12-25): one row per `.pcc` with a private deal (`ISLICENSED:YES`
or a permission or use-policy sentence, `book_lane.private_deal`) or that needs such a book: id, PCGen path, where
(`<file>:<line> (<rule>)`, `; `-joined), hold (`own`, `need <id>`, or both). These books are for a private repo.

Exit: 0 ok; 2 usage or no oracle.
"""
from __future__ import annotations

import argparse
import builtins
import hashlib
import json
import keyword
import re
import os
import subprocess
import sys
from collections import Counter

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)
import book_lane as L  # noqa: E402
import system_lane as S  # noqa: E402
import system_records as SR  # noqa: E402

REPO = os.path.dirname(SCRIPTS)
COLUMNS = ("id", "path", "type", "game_mode", "open", "on_branch", "records", "check", "not_written",
           "not_ingested", "pi_review", "held", "left_out")
HEADER = ("book id", "PCGen path", "type", "game mode", "open content", "folder on origin/system", "records", "check",
          "units not written", "rows not ingested", "pi_review", "held", "left out")
# More books lane part 2, P6: a book the more books lane leaves out (no hold rule holds it, a gate or a pending
# operator ruling keeps it out) shows the reason of this file in the `left out` column; it is no work-list line.
LEFT_OUT_FILE = os.path.join("docs", "stc", "system-lanes", "more-books-left-out.tsv")


def left_out(repo: str) -> dict[str, str]:
    """{book id: reason} of `LEFT_OUT_FILE` (columns `book` and `reason`; empty when the file is absent)."""
    try:
        lines = open(os.path.join(repo, LEFT_OUT_FILE), encoding="utf-8").read().splitlines()
    except OSError:
        return {}
    if not lines:
        return {}
    head = lines[0].split("\t")
    if "book" not in head or "reason" not in head:
        return {}
    b, r = head.index("book"), head.index("reason")
    out: dict[str, str] = {}
    for line in lines[1:]:
        f = line.split("\t")
        if len(f) > max(b, r) and f[b]:
            out.setdefault(f[b], f[r])
    return out


def tracked_books(repo: str, system: str, branch: str | None = None) -> set[str]:
    """F7: the books whose folder is on `origin/<branch>` (default `system/<system>`; rulings lane R5:
    `system/<system>-clean`) (`git ls-tree`, not the local index): under the system's folder
    (`system_lane.system_corpus_rel`, combine lane C3) or, on a parked branch cut before C3, under `data/corpus`."""
    here = S.system_corpus_rel(system)
    r = subprocess.run(["git", "-C", repo, "ls-tree", "-r", "--name-only", f"origin/{branch or 'system/' + system}", "--",
                        here, "data/corpus"], capture_output=True, text=True)
    out = set()
    for p in r.stdout.split():
        if not p.endswith("/book.json"):
            continue
        bid = p[len(here) + 1:].split("/")[0] if p.startswith(here + "/") else p.split("/")[2]
        if S.system_of_book(bid) == system:
            out.add(bid)
    return out


def not_written(root: str) -> int:
    try:
        m = json.load(open(os.path.join(root, "book.json"), encoding="utf-8"))
        return sum(k.get("pcgen", 0) - k.get("held", 0) for k in m.get("kinds", {}).values())
    except (OSError, ValueError, AttributeError):
        return 0


def pi_review(root: str, corpus: str, pcc: str, repo: str = REPO) -> str:
    """G3d: the book.json value (a marked rules word makes it `needed`), else the `.pcc`'s `LICENSE:` notice; H3:
    `needed` whenever a Product Identity hold rule holds the book (`book_lane.hold_rules`, rule `pi`)."""
    if any(k == "pi" for k, _r in L.hold_rules(corpus, pcc, repo)):
        return "needed"
    try:
        return json.load(open(os.path.join(root, "book.json"), encoding="utf-8"))["license"]["pi_review"]
    except (OSError, ValueError, KeyError, TypeError):
        return SR.license_notice(corpus, pcc)["pi_review"]


def rows_not_ingested(root: str) -> int:
    """G6: rows of own files no kind enumerates (`files.not_ingested`) plus `.MOD` rows merged nowhere."""
    try:
        m = json.load(open(os.path.join(root, "book.json"), encoding="utf-8"))
        return sum(v["rows"] for v in (m.get("files") or {}).get("not_ingested", {}).values()) + \
            len((m.get("rows") or {}).get("mod_rows_not_merged", []))
    except (OSError, ValueError, AttributeError, KeyError, TypeError):
        return 0


def rows(corpus: str, repo: str, system: str, check_fn=None, state_fn=None, branch=None) -> list[dict]:
    if state_fn is None:
        state_fn = (lambda r, b: ("red", e) if (e := check_fn(r, b)) else ("green", [])) if check_fn else L.check_state
    tracked = tracked_books(repo, system, branch)
    out_books = left_out(repo)
    out = []
    for pcc in S.system_pccs(corpus, system, homebrew=True):
        bid = S.book_id(corpus, pcc)
        root = S.book_root(repo, bid)
        has_folder = os.path.isfile(os.path.join(root, "book.json"))
        mode = S.game_mode(corpus, pcc)
        kind = S.pcc_type(corpus, pcc)
        if kind == "book" and not S.in_game_mode(corpus, pcc):  # F9: e.g. eclipse_pf.pcc (GAMEMODE:Pathfinder)
            kind = "other game mode"
        out.append({"id": bid, "path": pcc, "type": kind,
                    "game_mode": mode or "-",
                    "open": "yes" if S.is_open(corpus, pcc) else "no",
                    "on_branch": "yes" if bid in tracked else "no",
                    "records": sum(1 for _ in L.records(root)),
                    "check": state_fn(repo, bid)[0] if has_folder else "none",
                    "not_written": not_written(root) if has_folder else "-",
                    "not_ingested": rows_not_ingested(root) if has_folder else "-",
                    "pi_review": pi_review(root, corpus, pcc, repo),
                    "held": L.hold_reason(corpus, pcc, repo) or "-",
                    "left_out": out_books.get(bid, "-")})
    return out


def is_done(r: dict) -> bool:
    return r["on_branch"] == "yes" and r["check"] in ("green", "yellow")


def todo_lines(rs: list[dict]) -> list[str]:
    out, last = [], None
    for r in sorted((r for r in rs if r["type"] == "book" and r["open"] == "yes" and not is_done(r)
                     and r.get("held", "-") == "-" and r.get("left_out", "-") == "-"),  # H3, P6: not worked
                    key=lambda r: (r["path"].split("/")[1], r["path"])):
        pub = r["path"].split("/")[1]
        if pub != last:
            out.append(f"# {pub}")
            last = pub
        out.append(f"{r['id']}\t{r['path']}")
    return out


def totals(rs: list[dict]) -> str:
    t = Counter(r["type"] for r in rs)
    books = [r for r in rs if r["type"] == "book"]
    return (f"pcc {len(rs)}; books {t['book']} (open {sum(r['open'] == 'yes' for r in books)}); campaigns "
            f"{t['campaign']}; homebrew {t['homebrew']}; other game mode {t['other game mode']}; folders on branch {sum(r['on_branch'] == 'yes' for r in rs)}; "
            f"done {sum(is_done(r) for r in books)}; held {sum(r.get('held', '-') != '-' for r in rs)}; "
            f"left out {sum(r.get('left_out', '-') != '-' for r in rs)}; check green {sum(r['check'] == 'green' for r in rs)}; "
            f"check yellow {sum(r['check'] == 'yellow' for r in rs)}; check red {sum(r['check'] == 'red' for r in rs)}; "
            f"records {sum(r['records'] for r in rs)}")


def render(system: str, rs: list[dict]) -> str:
    lines = [f"# System lane status: {system}", "",
             f"Made by `python3 scripts/system_lane_status.py {system}`; never edited by hand. Work list: "
             f"`python3 scripts/system_lane_status.py {system} --todo`.", "",
             f"Totals: {totals(rs)}.", "",
             "| " + " | ".join(HEADER) + " |", "|" + "---|" * len(HEADER)]
    lines += ["| " + " | ".join(str(r[c]).replace("|", "\\|") for c in COLUMNS) + " |" for r in rs]  # K2
    return "\n".join(lines) + "\n"


# Fix lane 7 G4: the written status files hold no name the data flags. The rule is the lane's name check
# (`scripts/tests/test_system_lane_no_protected_names.py`): every `NAMEISPI:YES` name of the systems present in the
# data, less the rules words, the SRD words and the names of the Python language; a name whose every word is written
# in lower case in some row is an ordinary word and is matched as written, any other with case ignored. A match is
# the marker below with the first 8 hex of the SHA-256 of the text as written, so the row stays findable.
HIDDEN = "[redacted PI {}]"
_LOWER = re.compile(r"(?<![A-Za-z'])[a-z][a-z']*")


def flagged_names(corpus: str) -> tuple[set[str], set[str]]:
    """(ordinary, other): the flagged names of the systems of `system_lane.SYSTEMS` that are in the data."""
    skip, marked, lower = {w.lower() for w in dir(builtins)} | set(keyword.kwlist), set(), set()
    for s in S.SYSTEMS:
        if not os.path.isdir(os.path.join(corpus, s)):
            continue
        skip |= SR.rules_words(corpus, s) | SR.srd_words(corpus, s)
        for dp, _d, fs in os.walk(os.path.join(corpus, s)):
            for f in fs:
                if f.endswith(".lst"):
                    p = os.path.join(dp, f)
                    marked |= set(SR.file_pi_marks(p, f))
                    with open(p, encoding="utf-8", errors="replace") as fh:
                        lower.update(_LOWER.findall(fh.read()))
    keep = {n for n in marked if n.lower() not in skip and L._norm(n).strip() not in skip}
    ordinary = {n for n in keep if all(w in lower for w in L._norm(n).split())}
    return ordinary, keep - ordinary


def _name_regex(names, cased: bool):
    seqs = {tuple(re.findall(r"[^\W_]+", n if cased else n.lower())) for n in names}
    alts = sorted((q for q in seqs if q), key=lambda q: (-len(" ".join(q)), q))
    if not alts:
        return None
    body = "|".join(r"[\W_]+".join(re.escape(w) for w in q) for q in alts)
    return re.compile(r"(?<![^\W_])(?:" + body + r")(?![^\W_])", 0 if cased else re.IGNORECASE)


def hide_names(text: str, ordinary, other) -> str:
    """`text` with each flagged name (whole words, any marks between them) replaced by the marker."""
    for pat in (_name_regex(other, False), _name_regex(ordinary, True)):
        if pat is not None:
            text = pat.sub(lambda m: HIDDEN.format(hashlib.sha256(m.group(0).encode()).hexdigest()[:8]), text)
    return text


def hidden_rows(rs: list[dict], ordinary, other) -> list[dict]:
    return [{k: hide_names(v, ordinary, other) if isinstance(v, str) else v for k, v in r.items()} for r in rs]


PRIVATE_COLUMNS = ("id", "pcgen_path", "where", "hold")


def private_rows(corpus: str, system: str) -> list[dict]:
    """R4: the rows of `<system>-private-repo.tsv`, sorted by id."""
    out = []
    for pcc in S.system_pccs(corpus, system, homebrew=True):
        places = L.private_deal(corpus, pcc)
        if not places:
            continue
        holds = []
        for _p, _n, _r, need in places:
            h = "own" if need is None else f"need {need}"
            if h not in holds:
                holds.append(h)
        out.append({"id": S.book_id(corpus, pcc), "path": pcc,
                    "where": "; ".join(f"{p}:{n} ({r})" for p, n, r, _need in places), "hold": "; ".join(holds)})
    return sorted(out, key=lambda r: r["id"])


def render_private(system: str, rs: list[dict]) -> str:
    lines = [f"# System lane {system}: books for a private repo (operator ruling R4, 2026-12-25)",
             f"# Made by `python3 scripts/system_lane_status.py {system}`; never edited by hand. Rows: {len(rs)}.",
             "\t".join(PRIVATE_COLUMNS)]
    lines += ["\t".join(str(r[c]).replace("\t", " ") for c in ("id", "path", "where", "hold")) for r in rs]
    return "\n".join(lines) + "\n"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("system")
    ap.add_argument("--todo", action="store_true")
    ap.add_argument("--repo", default=REPO)
    ap.add_argument("--branch", help="the origin/ branch whose folders count (default system/<system>)")
    a = ap.parse_args(argv)
    corpus = os.environ.get("PCGEN_CORPUS_ROOT")
    if not corpus or not os.path.isdir(os.path.join(corpus, a.system)):
        print(f"NO ORACLE: PCGEN_CORPUS_ROOT has no {a.system}/", file=sys.stderr)
        return 2
    if a.system not in S.SYSTEMS:
        print(f"{a.system}: not in system_lane.SYSTEMS", file=sys.stderr)
        return 2
    rs = rows(corpus, os.path.abspath(a.repo), a.system, branch=a.branch)
    if a.todo:
        print("\n".join(todo_lines(rs)))
        return 0
    out = os.path.join(a.repo, "docs", "stc", "system-lanes", f"{a.system}-status.md")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    names = flagged_names(corpus)  # G4: the written files hold no flagged name; --todo above prints them as they are
    with open(out, "w", encoding="utf-8") as fh:
        fh.write(render(a.system, hidden_rows(rs, *names)))
    priv = private_rows(corpus, a.system)
    with open(os.path.join(os.path.dirname(out), f"{a.system}-private-repo.tsv"), "w", encoding="utf-8") as fh:
        fh.write(render_private(a.system, hidden_rows(priv, *names)))
    print(totals(rs))
    print(f"private repo: {len(priv)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
