#!/usr/bin/env python3
"""Census of the campaign traits the test set names that our data lacks.

A `.pcg` names a campaign trait on an `ABILITY:Traits|...` line (the name is its `KEY:` field, else the
first positional field after the category). Racial-trait lines (`ABILITY:<Race> Racial Trait|...`) are NOT
counted: they are race features, not campaign traits.

Population: the committed `.pcg` files, every `.pcg` under `--samples` (default `$CODEX_SAMPLE_DIR`) and the
`--operator` file (default `$CODEX_OPERATOR_PCG`), each file once (by real path).
For each distinct trait name: do we hold a record of that name (a trait corpus record's `data.name`, or a
sheet-rule trait's `label`; the match folds case and punctuation), which book of the pinned PCGen data
defines it, and do we hold that book (the book census `mapped` column). A missing trait gets one row of
`missing-traits.tsv`: salted hash of the name, source book, `book held`, files naming it, disposition.
No name leaves a local file: only the hash (the one public name in PUBLIC_NAMES may be written).

    python3 scripts/oracle_harness/trait_census.py --samples "$CODEX_SAMPLE_DIR" --operator "$CODEX_OPERATOR_PCG" --check
    python3 scripts/oracle_harness/trait_census.py --output   # write the TSV

Does not cover: a trait written other than on an `ABILITY:Traits` line; a trait held under another spelling
(only case and punctuation fold); a trait held only under a redacted record name (counted, never matched).
"""

import argparse
import glob
import hashlib
import json
import os
import re
import sys

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SALT = "census-v1"
# Public: named in the STC-45 progress file already (the operator file's trait).
PUBLIC_NAMES = {"chancesavior": "Chance Savior"}
HEADER = ["name_hash", "name", "source_book", "book_held", "files_naming", "disposition"]
REDACTED_PREFIX = "Codex-Named Unit ("


def fold(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def name_hash(name):
    return hashlib.sha256(f"{SALT}:{fold(name)}".encode()).hexdigest()[:12]


def trait_name(line):
    """The trait name of an `ABILITY:Traits|...` line, and its shape; (None, None) for any other line."""
    parts = line.strip().split("|")
    if not parts[0].startswith("ABILITY:") or parts[0][8:].strip().lower() != "traits":
        return None, None
    for p in parts[1:]:
        if p.startswith("KEY:") and p[4:].strip():
            return p[4:].rsplit(" ~ ", 1)[-1].strip(), "key"  # a pick is `KEY:<category> ~ <name>`
    for p in parts[1:]:
        if p and ":" not in p:
            return p.rsplit(" ~ ", 1)[-1].strip(), "positional"
    return None, "unnamed"


def read_population(fixtures, samples, operator):
    """(files, listed): the .pcg files, each once by real path, and how many were listed before the dedupe."""
    paths = sorted(glob.glob(os.path.join(fixtures, "*", "*.pcg")))
    if samples:
        paths += sorted(glob.glob(os.path.join(samples, "**", "*.pcg"), recursive=True))
    if operator and os.path.isfile(operator):
        paths.append(operator)
    seen, files = set(), []
    for p in paths:
        r = os.path.realpath(p)
        if r not in seen:
            seen.add(r)
            files.append(r)
    return files, len(paths)


def named_traits(files):
    """({folded: (some spelling, number of files naming it)}, shape counts)."""
    names, shapes = {}, {"key": 0, "positional": 0, "unnamed": 0}
    for f in files:
        in_file = set()
        with open(f, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                n, shape = trait_name(line)
                if shape:
                    shapes[shape] += 1
                if n:
                    in_file.add(n)
        for n in {fold(x): x for x in in_file}.items():
            names.setdefault(n[0], [n[1], 0])[1] += 1
    return names, shapes


def held_names(data_root):
    """({folded: exact names}, redacted record count): corpus trait records and sheet-rule trait labels."""
    held, redacted = {}, 0
    for f in glob.glob(os.path.join(data_root, "corpus", "*", "trait_generic", "*.json")):
        name = json.load(open(f, encoding="utf-8")).get("data", {}).get("name", "")
        if name.startswith(REDACTED_PREFIX):
            redacted += 1
        elif name:
            held.setdefault(fold(name), set()).add(name)
    for f in glob.glob(os.path.join(data_root, "sheet_rules", "*", "trait", "*.json")):
        for rec in json.load(open(f, encoding="utf-8")):
            if rec.get("label"):
                held.setdefault(fold(rec["label"]), set()).add(rec["label"])
    return held, redacted


def pcgen_books(pcgen_root):
    """{folded trait name: set of (publisher, line, folder)} from `TYPE:...Trait...` rows of the pinned data."""
    books = {}
    for f in glob.glob(os.path.join(pcgen_root, "pathfinder", "**", "*.lst"), recursive=True):
        rel = os.path.relpath(f, os.path.join(pcgen_root, "pathfinder")).split(os.sep)
        if len(rel) < 4:
            continue
        for line in open(f, encoding="utf-8", errors="replace"):
            if "TYPE:" not in line or line.startswith(("#", "ABILITYCATEGORY")):
                continue
            cols = line.rstrip("\n").split("\t")
            types = [c[5:] for c in cols[1:] if c.startswith("TYPE:")]
            if cols[0] and not cols[0].endswith(".MOD") and any("Trait" in t.split(".") for t in types):
                books.setdefault(fold(cols[0]), set()).add(tuple(rel[:3]))
    return books


def held_books(census):
    """{(publisher, line, folder): True when the census maps it to a book we hold}."""
    out = {}
    with open(census, encoding="utf-8") as fh:
        head = fh.readline().rstrip("\n").split("\t")
        for line in fh:
            row = dict(zip(head, line.rstrip("\n").split("\t")))
            out[(row["publisher"], row["line"], row["folder"])] = row["mapped"] != "none"
    return out


def census(files, data_root, pcgen_root, book_census):
    names, shapes = named_traits(files)
    held, redacted = held_names(data_root)
    books, held_book = pcgen_books(pcgen_root), held_books(book_census)
    rows, folded_only = [], 0
    for key, (spelling, count) in names.items():
        if key in held:
            folded_only += spelling not in held[key]
            continue
        srcs = sorted(books.get(key, ()))
        book = "/".join(srcs[0][1:]) if srcs else "unknown"
        is_held = any(held_book.get(s, False) for s in srcs)
        if is_held:
            book = "/".join(next(s for s in srcs if held_book.get(s, False))[1:])
        rows.append([name_hash(spelling), PUBLIC_NAMES.get(key, ""), book, "yes" if is_held else "no", str(count),
                     "record needed" if is_held else "ruling needed"])
    rows.sort()
    stats = {"distinct": len(names), "missing": len(rows), "held": len(names) - len(rows),
             "folded_only": folded_only, "redacted_held_records": redacted, "shapes": shapes}
    return rows, stats


def render(rows):
    return "\n".join("\t".join(r) for r in [HEADER] + rows) + "\n"


def package_dir():
    """The one package folder whose epic breakdown names this script."""
    found = [os.path.dirname(p) for p in glob.glob(os.path.join(REPO_ROOT, "docs", "stc", "*", "epic-breakdown.md"))
             if "trait_census.py" in open(p, encoding="utf-8").read()]
    if len(found) != 1:
        raise SystemExit(f"package folder: {len(found)} epic breakdowns name this script, need 1")
    return found[0]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--samples", default=os.environ.get("CODEX_SAMPLE_DIR") or None)
    ap.add_argument("--operator", default=os.environ.get("CODEX_OPERATOR_PCG") or None)
    ap.add_argument("--fixtures", default=os.path.join(REPO_ROOT, "tests", "fixtures", "pcg_characters"))
    ap.add_argument("--data-root", default=os.path.join(REPO_ROOT, "data"))
    ap.add_argument("--pcgen-root", default=os.environ.get("PCGEN_CORPUS_ROOT") or None)
    ap.add_argument("--book-census")
    ap.add_argument("--tsv")
    ap.add_argument("--check", action="store_true", help="count, and compare the TSV with a fresh run")
    ap.add_argument("--output", action="store_true", help="write the TSV")
    a = ap.parse_args(argv)
    if not a.samples:
        print("skipped: CODEX_SAMPLE_DIR is not set")
        return 3
    if not a.pcgen_root:
        print("PCGEN_CORPUS_ROOT is unset; run: eval \"$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)\"", file=sys.stderr)
        return 2
    if not (a.check or a.output):
        ap.error("one of --check or --output is needed")
    pkg = package_dir() if not (a.book_census and a.tsv) else None
    book_census = a.book_census or glob.glob(os.path.join(REPO_ROOT, "docs", "stc", "*", "artifacts", "epic_0", "book-census.tsv"))[0]
    tsv = a.tsv or os.path.join(pkg, "artifacts", "epic_0", "missing-traits.tsv")
    files, listed = read_population(a.fixtures, a.samples, a.operator)
    rows, s = census(files, a.data_root, a.pcgen_root, book_census)
    print(f"traits named: {s['distinct']} (distinct), held: {s['held']}, missing: {s['missing']}, "
          f"files read: {len(files)} of {len(files)} ({listed} listed before the real-path dedupe)")
    print(f"shapes: {s['shapes']}; held by folded match only: {s['folded_only']}; "
          f"held records under a redacted name (never matched): {s['redacted_held_records']}")
    if a.output:
        os.makedirs(os.path.dirname(tsv), exist_ok=True)
        open(tsv, "w", encoding="utf-8").write(render(rows))
        print(f"wrote {len(rows)} rows to {os.path.basename(tsv)}")
        return 0
    errors = []
    if s["distinct"] != s["held"] + s["missing"]:
        errors.append("a != b + c")
    if not os.path.isfile(tsv) or open(tsv, encoding="utf-8").read() != render(rows):
        errors.append("the TSV differs from a fresh run")
    for e in errors:
        print(f"FAIL: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
