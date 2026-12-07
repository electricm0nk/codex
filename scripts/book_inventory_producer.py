#!/usr/bin/env python3
"""The work inventory of Pathfinder books added after the frozen `docs/work-inventory.json`.

The frozen inventory holds the books it was made with and is never edited. A book that comes in later
gets its units here, in `docs/work-inventory.pathfinder-1e-added.json`, which the sheet-rule converter
reads after the frozen file (`read_inventory`, `crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs`).

Which books are "added" is the explicit list of `--book` arguments, kept in the output's `books`; it is
never "the table minus the frozen file". A `--book` must be a row of the one book table
(`BOOK_DIRS` in `crates/codex-ingest/src/pcgen_import/system_books.rs`) and must have no unit in the
frozen file.

Rows are read with the independent census walker's rules (`census_independent.py`): its filename
classifier, its row-dependent ability rules, and its row predicate (comment, blank and directive lines
are not rows). Every row of an added book lands in exactly one disposition, and units + non-units ==
rows per book is checked here. A unit is produced only for a kind in `KINDS_PROVEN`: a kind whose units,
made by these rules over the frozen books, equal the frozen file's units of that kind both ways, as
(book, kind, source_file, source_line). `--agreement <tsv>` measures that (it writes only the TSV). A
book holding a unit row of an unproven kind is refused (exit 1 naming the kind), never half-produced.

Usage:
  book_inventory_producer.py --out FILE [--book ID ...]      write the file
  book_inventory_producer.py --check --out FILE               make it again for its books; exit 1 on a difference
  book_inventory_producer.py --agreement TSV                  per-kind agreement with the frozen books
Exit: 0 ok; 1 refused (off pin, unknown file family, unproven kind, frozen book, difference); 2 usage/IO.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)
import census_independent as CI  # noqa: E402
from supersession_register_gate import FileFinder  # noqa: E402

REPO = os.path.dirname(SCRIPTS)
FROZEN = "docs/work-inventory.json"
OUT_DEFAULT = "docs/work-inventory.pathfinder-1e-added.json"

# Kinds whose units these rules make exactly as the frozen file holds them (both ways, all frozen
# books). Re-derive: `python3 scripts/book_inventory_producer.py --agreement <tsv>`; a kind is proven
# when its row shows frozen_only=0 and produced_only=0.
KINDS_PROVEN: frozenset[str] = frozenset({"deity", "domain", "power", "skill", "trait"})

DISPOSITIONS = ("unit_declared", "unit_copy", "mod_record", "forget_directive", "duplicate_key_row",
                "not_a_unit_row", "engine_config_file")


class Refused(Exception):
    pass


def rows(path: str):
    """(line_no, line) of every row: the census walker's predicate, with 1-based line numbers."""
    with open(path, "r", encoding="utf-8", errors="replace") as fh:
        for i, raw in enumerate(fh, 1):
            line = raw.rstrip("\n").rstrip("\r")
            if not line.strip() or line.lstrip().startswith("#") or "\t" not in line:
                continue
            ident = line.split("\t", 1)[0]
            if ":" in ident and not ident.startswith("CLASS:"):
                continue  # directive line (SOURCELONG: ...); a class row is `CLASS:<name>`
            yield i, line


def row_kind(bucket, key, line, tracked):
    """The census walker's per-row kind: (True, kind) for a unit kind, (False, label) otherwise."""
    if bucket == "kind":
        return True, key
    if bucket == "row_dependent":
        cat = CI._row_category_tag(line)
        if CI._row_is_pf1_trait(line):
            return True, "trait"
        if cat and cat.upper() == "FEAT":
            return True, "feat"
        kf = CI._key_field(line)
        if kf and any(kf in keys for keys in tracked.values()):
            return False, f"ability_category:{cat or 'UNKNOWN'}"
        if CI._ABILITY_CONTENT_RE.search(line):
            return True, "ability"
        return False, f"ability_category:{cat or 'UNKNOWN'}"
    if bucket == "row_dependent_class_feature":
        cat = CI._row_category_tag(line)
        if cat and cat.upper() == "INTERNAL" and CI._row_is_bare_internal_marker(line):
            return False, "ability_category:Internal"
        return True, "class_feature"
    return False, key


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "_", text.lower()).strip("_") or "unnamed"


def field(line: str, prefix: str):
    for f in line.split("\t")[1:]:
        if f.startswith(prefix):
            return f[len(prefix):]
    return None


def enumerate_book(corpus: str, book: str, rel: str, tracked) -> tuple[dict, list]:
    """One book's disposition counts and its units (every kind, proven or not)."""
    base = os.path.join(corpus, rel)
    disp = Counter({d: 0 for d in DISPOSITIONS})
    units, seen, nrows, unknown = [], set(), 0, []
    for dirpath, dirs, files in os.walk(base):
        dirs.sort()
        for fn in sorted(files):
            if not fn.lower().endswith(".lst"):
                continue
            bucket, key = CI._classify_kind_by_filename(fn, book)
            if bucket == "kind_unenumerable" and str(key).startswith("unclassified:"):
                unknown.append(os.path.relpath(os.path.join(dirpath, fn), corpus))
                continue
            for ln_no, line in rows(os.path.join(dirpath, fn)):
                nrows += 1
                if bucket == "non_object_file":
                    disp["engine_config_file"] += 1
                    continue
                ident = line.split("\t", 1)[0]
                up = ident.upper()
                if up.endswith(".FORGET"):
                    disp["forget_directive"] += 1
                    continue
                if up.endswith(".MOD") or up.startswith("CLASS:") and ".MOD" in up:
                    disp["mod_record"] += 1
                    continue
                is_unit, kind = row_kind(bucket, key, line, tracked)
                if kind == "class":
                    is_unit = ident.startswith("CLASS:")  # the other rows of a class file are its level lines
                if not is_unit:
                    disp["not_a_unit_row"] += 1
                    continue
                name = re.sub(r"^CATEGORY=[^|]*\|", "", ident)
                name = name[len("CLASS:"):] if name.startswith("CLASS:") else name
                origin = "declared"
                if ".COPY=" in up:
                    origin, name = "copy", name.split(".COPY=", 1)[1]
                key_field = field(line, "KEY:") or name
                uid = f"{book}:{kind}:{slug(key_field)}"
                if uid in seen:
                    disp["duplicate_key_row"] += 1
                    continue
                seen.add(uid)
                disp["unit_copy" if origin == "copy" else "unit_declared"] += 1
                units.append({
                    "id": uid, "book": book, "kind": kind, "name": name, "corpus_key": key_field,
                    "origin": origin, "visible": "VISIBLE:NO" not in line.split("\t")[1:],
                    "type_facet": field(line, "TYPE:"), "source_file": fn, "source_line": ln_no,
                })
    if unknown:
        raise Refused("UNCLASSIFIED_FILES " + " ".join(unknown))
    n_units = disp["unit_declared"] + disp["unit_copy"]
    if sum(disp.values()) != nrows or n_units != len(units):
        raise Refused(f"{book}: dispositions {sum(disp.values())} != rows {nrows}")
    return {"id": book, "dir": rel, "rows": nrows, "units": n_units, "dispositions": dict(disp)}, units


def oracle_paths():
    corpus = os.environ.get("PCGEN_CORPUS_ROOT")
    repo_dir = os.environ.get("PCGEN_REPO_DIR") or (os.path.dirname(corpus) if corpus else None)
    if not corpus or not os.path.isdir(corpus):
        raise Refused("NO ORACLE: set PCGEN_CORPUS_ROOT (scripts/fetch-pcgen-oracle.sh)")
    return corpus, repo_dir


def pinned_sha(repo: str, repo_dir: str | None) -> str:
    with open(os.path.join(repo, "scripts/pcgen-oracle-pin.env"), encoding="utf-8") as fh:
        pin = next(l.split("=", 1)[1].split("#")[0].strip() for l in fh if l.startswith("PCGEN_ORACLE_SHA="))
    head = subprocess.run(["git", "-C", repo_dir or ".", "rev-parse", "HEAD"], capture_output=True,
                          text=True).stdout.strip()
    if head != pin:
        raise Refused(f"OFF_PIN oracle HEAD {head or '?'} != pin {pin}")
    return pin


def frozen_books(repo: str) -> set[str]:
    with open(os.path.join(repo, FROZEN), encoding="utf-8") as fh:
        return {u["book"] for u in json.load(fh)["units"]}


def tracked_keys(corpus: str, book_dirs: dict[str, str]):
    """The census walker's KEY: sets for the ability duplicate check, over every table book."""
    pf = os.path.join(corpus, "pathfinder")
    scope = [CI.BookDir(rel_path=os.path.relpath(os.path.join(corpus, d), pf), book_id=b, category="")
             for b, d in book_dirs.items()]
    return CI._collect_tracked_keys(pf, scope)


def produce(repo: str, corpus: str, sha: str, books: list[str], book_dirs: dict[str, str]) -> dict:
    frozen = frozen_books(repo)
    for b in books:
        if b not in book_dirs:
            raise Refused(f"{b}: not a row of the book table (system_books.rs BOOK_DIRS)")
        if b in frozen:
            raise Refused(f"{b}: has units in the frozen {FROZEN}; an added book has none")
    tracked = tracked_keys(corpus, book_dirs)
    out_books, units = [], []
    for b in sorted(set(books)):
        info, us = enumerate_book(corpus, b, book_dirs[b], tracked)
        unproven = sorted({u["kind"] for u in us} - KINDS_PROVEN)
        if unproven:
            raise Refused(f"{b}: unproven kind(s) {', '.join(unproven)} (KINDS_PROVEN; see --agreement)")
        out_books.append(info)
        units.extend(us)
    return {
        "schema_version": 1,
        "generated_by": "scripts/book_inventory_producer.py",
        "oracle_sha": sha,
        "contract": ("Units of the Pathfinder books added after the frozen docs/work-inventory.json, one per "
                     "record of a proven kind. Every row of an added book is in exactly one disposition; "
                     "units + non-units = rows per book. Deterministic: no timestamp."),
        "kinds_proven": sorted(KINDS_PROVEN),
        "books": out_books,
        "totals": {"books": len(out_books), "units": len(units),
                   "by_kind": dict(sorted(Counter(u["kind"] for u in units).items()))},
        "units": units,
    }


def render(inv: dict) -> str:
    return json.dumps(inv, indent=1, sort_keys=True) + "\n"


def agreement(repo: str, corpus: str, book_dirs: dict[str, str], tsv: str) -> int:
    with open(os.path.join(repo, FROZEN), encoding="utf-8") as fh:
        funits = json.load(fh)["units"]
    frozen = defaultdict(set)
    for u in funits:
        frozen[u["kind"]].add((u["book"], u["source_file"], u["source_line"]))
    books = sorted({u["book"] for u in funits})
    tracked = tracked_keys(corpus, book_dirs)
    produced = defaultdict(set)
    for b in books:
        for u in enumerate_book(corpus, b, book_dirs[b], tracked)[1]:
            produced[u["kind"]].add((u["book"], u["source_file"], u["source_line"]))
    with open(tsv, "w", encoding="utf-8") as fh:
        fh.write("kind\tfrozen\tproduced\tboth\tfrozen_only\tproduced_only\n")
        for k in sorted(set(frozen) | set(produced)):
            f, p = frozen[k], produced[k]
            fh.write(f"{k}\t{len(f)}\t{len(p)}\t{len(f & p)}\t{len(f - p)}\t{len(p - f)}\n")
    print(f"agreement over {len(books)} frozen books -> {tsv}")
    return 0


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out")
    ap.add_argument("--book", action="append", default=[])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--agreement")
    ap.add_argument("--repo", default=REPO)
    a = ap.parse_args(argv)
    if not (a.out or a.agreement) or (a.check and a.book):
        ap.print_usage(sys.stderr)
        return 2
    book_dirs = FileFinder.BOOK_DIRS
    try:
        corpus, repo_dir = oracle_paths()
        sha = pinned_sha(a.repo, repo_dir)
        if a.agreement:
            return agreement(a.repo, corpus, book_dirs, a.agreement)
        out = a.out if os.path.isabs(a.out) else os.path.join(a.repo, a.out)
        if a.check:
            with open(out, encoding="utf-8") as fh:
                have = fh.read()
            books = [b["id"] for b in json.loads(have)["books"]]
            if render(produce(a.repo, corpus, sha, books, book_dirs)) != have:
                print(f"DIFFERS {a.out}: run book_inventory_producer.py --out {a.out}"
                      + "".join(f" --book {b}" for b in books), file=sys.stderr)
                return 1
            print(f"OK {a.out} books={len(books)}")
            return 0
        inv = produce(a.repo, corpus, sha, a.book, book_dirs)
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(render(inv))
        print(f"wrote {a.out} books={inv['totals']['books']} units={inv['totals']['units']}")
        return 0
    except Refused as e:
        print(str(e), file=sys.stderr)
        return 1
    except OSError as e:
        print(f"IO: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
