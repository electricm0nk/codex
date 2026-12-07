#!/usr/bin/env python3
"""Census of the campaign traits the test set names that our data lacks.

A `.pcg` names a campaign trait on an `ABILITY:Traits|...` line (the name is its `KEY:` field, else the
first positional field after the category). Racial-trait lines (`ABILITY:<Race> Racial Trait|...`) are NOT
counted: they are race features, not campaign traits.

Population: the committed `.pcg` files, every `.pcg` under `--samples` (default `$CODEX_SAMPLE_DIR`) and the
`--operator` file (default `$CODEX_OPERATOR_PCG`), each file once (by real path).
For each distinct trait name: do we hold a record of that name (a trait corpus record's `data.name`, a sheet-rule
trait's `label`, or the name inside a record's `data.key`, counted apart; the match folds case and punctuation), which book of the pinned PCGen data
defines it, and do we hold that book (the book census `mapped` column). A missing trait gets one row of
`missing-traits.tsv`: salted hash of the name, source book, `book held`, files naming it, disposition.
No name leaves a local file: only a keyed hash (the one public name in PUBLIC_NAMES may be written). The key is
a digest of the whole set of distinct names the test set carries, so a dictionary pass over the public PCGen data
cannot reverse a hash without guessing the whole set; the TSV matches a fresh run whenever the set of names is
unchanged, whatever other sample files come or go.
A pick KEY is `<category> ~ <name>` or `<name> ~ <category>`: the category side is the word `Trait`, dropped.
PCGen's own "No Traits" placeholder ability is counted apart (not a trait).
`--check` fails when a second, independent count of the distinct names (a regex over the raw text) differs, when
a != b + c, when a file of the population could not be read, or when the TSV differs from a fresh run.

    python3 scripts/oracle_harness/trait_census.py --samples "$CODEX_SAMPLE_DIR" --operator "$CODEX_OPERATOR_PCG" --check
    python3 scripts/oracle_harness/trait_census.py --output   # write the TSV

Does not cover: a trait written other than on an `ABILITY:Traits` line; a trait held under another spelling
(only case and punctuation fold); a trait held only under a redacted record name (counted, never matched); a book
census or package folder is found by a sorted glob and ambiguity is an error (pass --book-census and --tsv).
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


def name_hash(name, secret=""):
    return hashlib.sha256(f"{SALT}:{secret}:{fold(name)}".encode()).hexdigest()[:12]


def secret_of(names):
    """The hash key: a digest of the set of folded names. Empty set -> empty key."""
    folded = sorted({fold(n) for n in names})
    return hashlib.sha256("\n".join(folded).encode()).hexdigest() if folded else ""


def pick_name(key):
    """The name inside a pick KEY: `<category> ~ <name>` or `<name> ~ <category>`; the category is `Trait`."""
    parts = [x.strip() for x in key.split(" ~ ")]
    named = [x for x in parts if fold(x) != "trait"]
    return (named or parts)[-1]


def trait_key(line):
    """The whole KEY of an `ABILITY:Traits|...` line, folded (both pick-key orders stay distinct); None otherwise."""
    parts = line.strip().split("|")
    if not parts[0].startswith("ABILITY:") or parts[0][8:].strip().lower() != "traits":
        return None
    return next((fold(p[4:]) for p in parts[1:] if p.startswith("KEY:") and p[4:].strip()), None)


def _named(name, shape):
    return (None, "placeholder") if fold(name) == "notraits" else (name, shape)


def trait_name(line):
    """The trait name of an `ABILITY:Traits|...` line, and its shape; (None, None) for any other line."""
    parts = line.strip().split("|")
    if not parts[0].startswith("ABILITY:") or parts[0][8:].strip().lower() != "traits":
        return None, None
    for p in parts[1:]:
        if p.startswith("KEY:") and p[4:].strip():
            return _named(pick_name(p[4:]), "key")
    for p in parts[1:]:
        if p and ":" not in p:
            return _named(pick_name(p), "positional")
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
    """({folded: [some spelling, number of files naming it, set of whole folded KEYs]}, shape counts, files read)."""
    names, shapes, read = {}, {"key": 0, "positional": 0, "unnamed": 0, "placeholder": 0}, 0
    for f in files:
        in_file, keys = set(), {}
        try:
            fh = open(f, encoding="utf-8", errors="replace")
        except OSError:
            continue
        with fh:
            read += 1
            for line in fh:
                n, shape = trait_name(line)
                if shape:
                    shapes[shape] += 1
                if n:
                    in_file.add(n)
                    keys.setdefault(fold(n), set()).add(trait_key(line))
        for k, x in {fold(x): x for x in in_file}.items():
            rec = names.setdefault(k, [x, 0, set()])
            rec[1] += 1
            rec[2] |= keys[k] - {None}
    return names, shapes, read


def second_count(files):
    """Distinct trait names by a second method (a regex over the raw text, no line parser): the check on `a`."""
    names = set()
    for f in files:
        try:
            text = open(f, encoding="utf-8", errors="replace").read()
        except OSError:
            continue  # named_traits skips it too, so `--check` sees `read < listed`
        for m in re.finditer(r"^ABILITY:\s*traits\s*\|[^\n]*?KEY:([^|\n]*)", text, re.I | re.M):
            left = [fold(x) for x in m.group(1).split(" ~ ") if fold(x) not in ("trait", "notraits")]
            if left:
                names.add(left[-1])
    return len(names)


def held_names(data_root):
    """({folded: exact names}, {folded name inside a data.key}, redacted record count): corpus trait records and
    sheet-rule trait labels. A .pcg names a trait by KEY, so a record's key is read too (a redacted one is not)."""
    held, by_key, redacted = {}, set(), 0
    for f in glob.glob(os.path.join(data_root, "corpus", "*", "trait_generic", "*.json")):
        data = json.load(open(f, encoding="utf-8")).get("data", {})
        name, key = data.get("name", ""), data.get("key", "")
        if name.startswith(REDACTED_PREFIX):
            redacted += 1
        elif name:
            held.setdefault(fold(name), set()).add(name)
        if key and not key.startswith(REDACTED_PREFIX):
            by_key.add(fold(pick_name(key)))
    for f in glob.glob(os.path.join(data_root, "sheet_rules", "*", "trait", "*.json")):
        for rec in json.load(open(f, encoding="utf-8")):
            if rec.get("label"):
                held.setdefault(fold(rec["label"]), set()).add(rec["label"])
    return held, by_key, redacted


def pcgen_books(pcgen_root):
    """{folded trait name or KEY name: set of (triple, folded display name, folded whole KEY)} from `TYPE:...Trait...`
    rows of the pinned data. A `.pcg` names a trait by its KEY, so the display name and the KEY are both indexed;
    a row with no KEY column is keyed by its display name (PCGen's default)."""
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
                raw = [c[4:] for c in cols[1:] if c.startswith("KEY:") and c[4:].strip()]
                entry = (tuple(rel[:3]), fold(cols[0]), fold(raw[0]) if raw else fold(cols[0]))
                for k in [cols[0]] + [pick_name(r) for r in raw]:
                    books.setdefault(fold(k), set()).add(entry)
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
    names, shapes, read = named_traits(files)
    secret = secret_of(names)
    held, by_key, redacted = held_names(data_root)
    books, held_book = pcgen_books(pcgen_root), held_books(book_census)
    rows, folded_only, key_only, n_held = [], 0, 0, 0
    for key, (spelling, count, raw_keys) in names.items():
        if key in held:
            folded_only += spelling not in held[key]
            n_held += 1
            continue
        if key in by_key:  # same name inside one of our records' KEY (the pick order may differ)
            key_only += 1
            n_held += 1
            continue
        hits = sorted(books.get(key, ()))
        # a KEY identical to the .pcg's whole KEY is the same ability (a KEY is its identity in its category, so one
        # ability may sit in several books); else a row whose display name is the name; else any row sharing the
        # name inside its KEY. The book is "held" when any book of the chosen rows is held.
        srcs = sorted({t for t, _, k in hits if k in raw_keys} or {t for t, d, _ in hits if d == key} or {t for t, _, _ in hits})
        book = "/".join(srcs[0][1:]) if srcs else "unknown"
        is_held = any(held_book.get(s, False) for s in srcs)
        if is_held:
            book = "/".join(next(s for s in srcs if held_book.get(s, False))[1:])
        rows.append([name_hash(spelling, secret), PUBLIC_NAMES.get(key, ""), book, "yes" if is_held else "no", str(count),
                     "record needed" if is_held else "ruling needed"])
    rows.sort()
    stats = {"distinct": len(names), "missing": len(rows), "held": n_held, "read": read, "second": second_count(files),
             "folded_only": folded_only, "key_only": key_only, "redacted_held_records": redacted, "shapes": shapes}
    return rows, stats


def render(rows):
    return "\n".join("\t".join(r) for r in [HEADER] + rows) + "\n"


def sole(found, what):
    if len(found) != 1:
        raise SystemExit(f"{what}: {len(found)} candidates {sorted(found)}, need 1; pass --book-census and --tsv")
    return found[0]


def package_dir():
    """The one package folder whose epic breakdown names this script."""
    found = [os.path.dirname(p) for p in glob.glob(os.path.join(REPO_ROOT, "docs", "stc", "*", "epic-breakdown.md"))
             if "trait_census.py" in open(p, encoding="utf-8").read()]
    return sole(found, "package folder (epic breakdowns naming this script)")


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
    book_census = a.book_census or sole(glob.glob(os.path.join(REPO_ROOT, "docs", "stc", "*", "artifacts", "epic_0", "book-census.tsv")), "book census")
    tsv = a.tsv or os.path.join(pkg, "artifacts", "epic_0", "missing-traits.tsv")
    if a.operator and not os.path.isfile(a.operator):
        print("FAIL: --operator names a file that does not exist", file=sys.stderr)
        return 2
    files, listed = read_population(a.fixtures, a.samples, a.operator)
    rows, s = census(files, a.data_root, a.pcgen_root, book_census)
    print(f"traits named: {s['distinct']} (distinct), held: {s['held']}, missing: {s['missing']}, "
          f"files read: {s['read']} of {len(files)} ({listed} listed before the real-path dedupe; operator file {'given' if a.operator else 'not given'})")
    print(f"shapes: {s['shapes']}; held by folded match only: {s['folded_only']}; held by the name inside a record KEY only: {s['key_only']}; "
          f"held records under a redacted name (never matched): {s['redacted_held_records']}")
    if a.output:
        os.makedirs(os.path.dirname(tsv), exist_ok=True)
        open(tsv, "w", encoding="utf-8").write(render(rows))
        print(f"wrote {len(rows)} rows to {os.path.basename(tsv)}")
        return 0
    errors = []
    if s["distinct"] != s["held"] + s["missing"]:
        errors.append("a != b + c")
    if s["second"] != s["distinct"]:
        errors.append(f"second count {s['second']} differs from {s['distinct']}")
    if s["read"] != len(files):
        errors.append(f"read {s['read']} of {len(files)} files")
    if not os.path.isfile(tsv) or open(tsv, encoding="utf-8").read() != render(rows):
        errors.append("the TSV differs from a fresh run")
    for e in errors:
        print(f"FAIL: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
