#!/usr/bin/env python3
"""Every pinned place a Pathfinder book must join, and which of them a book is missing from.

A **registration** is a list, folder, file or table row a reader walks or looks up by book: take the
book out of it and a reader stops reading, serving or counting the book, or a gate goes red. The
checker checks each one that applies to the book and prints one line per place the book is missing
from. A **count** is a pinned total a new book moves; it is named once, after the faults, and never
makes a fault (whoever brings the book moves it with its own command). Anything else (one record's
source tag, a comment, a doc) is a mention and is not here.

A place may apply only to a book of one kind (it has classes, races, equipment, feats or spells). The kinds
come from the oracle, read the way the independent census reads them (`census_independent.py`),
never from a hand list. The place list is its own table, `PLACES`, below; it is a floor, not proof
that no other place exists.

Usage: book_onboarding_check.py [--repo DIR] [--corpus DIR] BOOK [BOOK ...]
Output: one line per fault, `<book>\t<place>\t<path>\t<why>`; then, if any book had a fault, the
count places, each line starting `count\t`.
Stderr: a `note:` line for a book whose oracle lists race records while its data holds none (the
race places then do not apply).
Exit: 0 no fault; 1 a fault; 2 usage, a book with no folder in the oracle (or two), no oracle, or a
place whose anchor is gone (a moved list must not look like a clean or a faulty book).
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
from collections import namedtuple

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)
import census_independent as CI  # noqa: E402
from supersession_register_gate import BOOK_TABLE_SOURCE, read_book_table  # noqa: E402

REPO = os.path.dirname(SCRIPTS)
INVENTORIES = ("docs/work-inventory.json", "docs/work-inventory.pathfinder-1e-added.json")

# find: `block` = the book id as a whole word between the `anchor` line and the first line matching
# `end`; `line` = a line matching `anchor` with {book} put in; `path` = the path exists;
# `inventory` = a unit of the book in the frozen or the added inventory.
Place = namedtuple("Place", "id cls find path anchor end applies why")
PLACES = (
    Place("book_table", "registration", "block", BOOK_TABLE_SOURCE,
          "pub const BOOK_DIRS: BookRegistry<&str> = BookRegistry::pathfinder_only(&[", r"^\]\);", "always",
          "the one book table: the converter's closure and the Python book map read it"),
    Place("sheet_rule_package", "registration", "path", "data/sheet_rules/{book}", None, None, "always",
          "the converted sheet-rule package the sheet, the printed sheet and the comparison read"),
    Place("corpus_folder", "registration", "path", "data/corpus/{book}", None, None, "always",
          "the book's corpus records"),
    Place("corpus_licence", "registration", "path", "data/corpus/{book}/LICENSE.json", None, None, "always",
          "the book's licence record beside its corpus"),
    Place("work_inventory", "registration", "inventory", " + ".join(INVENTORIES), None, None, "always",
          "the converter's population: a unit of the book in the frozen or the added inventory"),
    Place("licence_matrix_row", "registration", "line", "docs/governance/license-matrix.md",
          r"^\| {book} \|", None, "always", "the book's own row of the per-book licence table"),
    Place("rules_catalog_module", "registration", "line", "src/rules_core/rules_catalog/mod.rs",
          r"^pub mod {book};", None, "spell",
          "the engine's compiled tables for the book (its spell list; equipment and feats live in the shared gap tables)"),
    Place("race_corpus_books", "registration", "block", "src/rules_core/race_resolver.rs",
          "pub const RACE_CORPUS_BOOKS: &[&str] = &[", r"^\];", "race",
          "the race resolver serves races only from these books"),
    Place("equipment_gap_inputs", "registration", "block", "crates/codex-ingest/src/bin/gen_equipment_gap_tables.rs",
          "const BOOK_INPUTS: &[BookInput] = &[", r"^\];", "equipment",
          "the equipment gap tables are made from these books"),
    Place("feat_gap_inputs", "registration", "block", "crates/codex-ingest/src/bin/gen_feat_gap_tables.rs",
          "const BOOK_INPUTS: &[BookInput] = &[", r"^\];", "feat", "the feat gap tables are made from these books"),
    Place("spell_ingest_books", "registration", "block", "crates/codex-ingest/src/bin/ingest_spells.rs",
          "const BOOKS: BookRegistry<BookInput> = BookRegistry::pathfinder_only(&[", r"^\]\);", "spell",
          "the spell lists are ingested from these books"),
    Place("spell_lane_books", "registration", "block", "crates/codex-ingest/src/pcgen_import/cache_gen/spell_lane_dump.rs",
          "fn book_specs() -> Vec<BookSpec> {", r"^\}", "spell", "the spell lane dump reads these books"),
    Place("class_family_books", "registration", "block", "src/rules_core/pilot_compute/generic_class_chassis.rs",
          "pub const CLASS_FAMILY_BOOKS: &[&str] = &[", r"^\];", "class",
          "the generic class chassis reads class records only from these books"),
    Place("equipment_gap_routing", "registration", "line", "crates/codex-ingest/src/pcgen_import/cache_gen/equipment_gap.rs",
          r'=> Some\(\("{book}",', None, "equipment", "an equipment gap row's book code routes to the book's folder"),
    Place("equipment_catalog_book", "registration", "line", "apps/desktop/src-tauri/src/equipment_catalog.rs",
          r'=> "{book}",', None, "equipment", "the served equipment catalog maps a row's book code to the book"),
    Place("spell_catalog_book", "registration", "line", "apps/desktop/src-tauri/src/spell_catalog.rs",
          r'=> "{book}",', None, "spell", "the served spell catalog maps a row's book code to the book"),
    Place("spell_resolver_list", "registration", "line", "src/rules_core/spell_resolver.rs",
          r"\b{book}::spell_list::SPELL_LIST\b", None, "spell", "the spell resolver reads the book's compiled spell list"),
    Place("race_trait_sources", "registration", "block", "crates/codex-ingest/src/bin/ingest_race_traits.rs",
          "const BOOK_SOURCES: &[BookSource] = &[", r"^\];", "race", "race traits are ingested from these books"),
    Place("catalog_replaced_spell_list", "registration", "line", "src/rules_core/rules_catalog/control_tests.rs",
          r'^\s*"{book}/spell_list/SPELL_LIST",', None, "spell",
          "the catalog replacement list names the book's spell list table"),
    Place("catalog_replaced_equipment_gap", "registration", "line", "src/rules_core/rules_catalog/control_tests.rs",
          r'^\s*"equipment_gap_tables/{BOOK}_GAP_ROWS",', None, "equipment",
          "the catalog replacement list names the book's equipment gap table"),
    Place("catalog_replaced_feat_gap", "registration", "line", "src/rules_core/rules_catalog/control_tests.rs",
          r'^\s*"feat_gap_tables/{BOOK}_FEAT_GAP_ROWS",', None, "feat",
          "the catalog replacement list names the book's feat gap table"),
    Place("book_table_count", "count", "line", "crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs",
          r"assert_eq!\(table\.len\(\), \d+\);", None, "always", "the book table's row count"),
    Place("feat_gap_total", "count", "line", "apps/desktop/src-tauri/src/feat_catalog.rs",
          r"assert_eq!\(total, \d+, \"the feat gap lane is", None, "feat", "the feat gap lane's total"),
    Place("feats_all_total", "count", "line", "src/rules_core/rules_catalog/feats_all.rs",
          r"let total: usize = books\.iter\(\)\.map\(\|book\| book\.entries\.len\(\)\)\.sum\(\);", None, "feat",
          "the compiled feat tables' total (the assert after this line)"),
    Place("feat_catalog_total", "count", "line", "crates/codex-ingest/tests/apg_acg_feat_catalog.rs",
          r"assert_eq!\(total, \d+, ", None, "feat", "the served feat catalog's total"),
    Place("equipment_gap_per_book", "count", "block", "tests/corpus_catalogs/equipment_gap_tables.rs",
          "const EXPECTED_PER_BOOK: &[(&str, usize)] = &[", r"^\];", "equipment",
          "the equipment gap rows per book code"),
)
KIND_OF = {"class": ("class",), "race": ("race",), "equipment": ("equipment", "equipment_modifier"), "feat": ("feat",),
           "spell": ("spell",)}


class Unusable(Exception):
    """Exit 2: the question cannot be answered (never a guess)."""


def _word(book: str) -> re.Pattern:
    return re.compile(rf"(?<![A-Za-z0-9_]){re.escape(book)}(?![A-Za-z0-9_])")


def _same_anchor(line: str, anchor: str) -> bool:
    """A fixed-size list's length moves with every book it gains, so `[&str; N]` matches any N."""
    def norm(text):
        return re.sub(r"\[&str; \d+\]", "[&str; N]", text)
    return norm(line.strip()) == norm(anchor)


def _block(text: str, place: Place) -> str:
    lines = text.splitlines()
    starts = [i for i, ln in enumerate(lines) if _same_anchor(ln, place.anchor)]
    if len(starts) != 1:
        raise Unusable(f"{place.id}: anchor {place.anchor!r} found {len(starts)} times in {place.path}")
    for j in range(starts[0] + 1, len(lines)):
        if re.match(place.end, lines[j]):
            return "\n".join(lines[starts[0] + 1:j])
    raise Unusable(f"{place.id}: no end {place.end!r} after the anchor in {place.path}")


def _read(repo: str, rel: str) -> str:
    try:
        with open(os.path.join(repo, rel), encoding="utf-8") as fh:
            return fh.read()
    except OSError as e:
        raise Unusable(f"{rel}: {e}") from None


def inventory_books(repo: str) -> set[str]:
    books = set()
    for rel in INVENTORIES:
        books |= {u["book"] for u in json.loads(_read(repo, rel))["units"]}
    return books


def holds(repo: str, place: Place, book: str, inv_books) -> bool:
    if place.find == "path":
        return os.path.exists(os.path.join(repo, place.path.format(book=book)))
    if place.find == "inventory":
        return book in inv_books()
    text = _read(repo, place.path)
    if place.find == "block":
        return bool(_word(book).search(_block(text, place)))
    if place.find == "line":
        return bool(re.search(place.anchor.replace("{book}", re.escape(book)).replace("{BOOK}", re.escape(book.upper())),
                               text, re.M))
    raise Unusable(f"{place.id}: unknown find {place.find}")


def anchor_resolves(repo: str, place: Place) -> None:
    """Raise Unusable when a place's file or anchor is gone (a count's own anchor must match too)."""
    if place.find in ("path", "inventory"):
        if place.find == "inventory":
            inventory_books(repo)
        return
    text = _read(repo, place.path)
    if place.find == "block":
        _block(text, place)
    elif "{book}" not in place.anchor and "{BOOK}" not in place.anchor and not re.search(place.anchor, text, re.M):
        raise Unusable(f"{place.id}: anchor {place.anchor!r} not found in {place.path}")


def oracle_folder(repo: str, corpus: str, book: str) -> str:
    """The book's folder under the corpus: the one table first, else the census walker's discovery."""
    try:
        table = dict(read_book_table(os.path.join(repo, BOOK_TABLE_SOURCE)))
    except (OSError, ValueError) as e:
        raise Unusable(f"book table: {e}") from None
    if book in table:
        return table[book]
    found = [bd.rel_path for bd in CI.discover_book_dirs(corpus) if bd.book_id == book]
    if len(found) != 1:
        raise Unusable(f"{book}: {len(found)} book folders in the oracle {found}")
    return "pathfinder/" + found[0]


def book_kinds(corpus: str, rel: str, book: str) -> set[str]:
    pf = os.path.join(corpus, "pathfinder")
    if not os.path.isdir(os.path.join(corpus, rel)):
        raise Unusable(f"{book}: no folder {rel} in the oracle")
    counts = CI.count_objects(pf, [CI.BookDir(rel_path=os.path.relpath(os.path.join(corpus, rel), pf),
                                              book_id=book, category="")])
    have = {k for k, n in counts["counts_by_book_kind"].get(book, {}).items() if n}
    return {kind for kind, members in KIND_OF.items() if have & set(members)}


def check(repo: str, corpus: str | None, books: list[str]):
    """(faults, counts): faults as (book, place) pairs; counts as the count places that apply."""
    for place in PLACES:
        anchor_resolves(repo, place)
    cache = {}

    def inv_books():
        if "inv" not in cache:
            cache["inv"] = inventory_books(repo)
        return cache["inv"]

    faults, counts = [], []
    for book in books:
        if not corpus or not os.path.isdir(corpus):
            raise Unusable("NO ORACLE: set PCGEN_CORPUS_ROOT (scripts/fetch-pcgen-oracle.sh)")
        kinds = book_kinds(corpus, oracle_folder(repo, corpus, book), book)
        if "race" in kinds and not os.path.isdir(os.path.join(repo, "data/corpus", book, "race")):
            # A book whose data holds no race record is not a race book. Whether its
            # conversion lost race records is not this check's question: book_census.py's pcgen_race
            # and held_race columns answer it. Said, so a dropped kind is never silent.
            kinds.discard("race")
            print(f"note: {book}: the oracle lists race records and data/corpus/{book}/race holds none; "
                  "a book with no race record in its data is not a race book, so the race places do not apply; compare pcgen_race and held_race in book_census.py",
                  file=sys.stderr)
        for place in PLACES:
            if place.applies != "always" and place.applies not in kinds:
                continue
            if place.cls == "count":
                if place not in counts:
                    counts.append(place)
            elif not holds(repo, place, book, inv_books):
                faults.append((book, place))
    return faults, counts


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--repo", default=REPO)
    ap.add_argument("--corpus", default=os.environ.get("PCGEN_CORPUS_ROOT"))
    ap.add_argument("books", nargs="+")
    a = ap.parse_args(argv)
    try:
        faults, counts = check(a.repo, a.corpus, a.books)
    except Unusable as e:
        print(f"book_onboarding_check: {e}", file=sys.stderr)
        return 2
    for book, p in faults:
        print(f"{book}\t{p.id}\t{p.path.format(book=book)}\t{p.why}")
    if faults:
        for p in counts:
            print(f"count\t{p.id}\t{p.path}\t{p.why}")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
