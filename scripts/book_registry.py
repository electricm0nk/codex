#!/usr/bin/env python3
"""The per-book registration lists, generated from the book folders' list files (`data/corpus/*/book.json`).

A registration list is a table in a Rust source file with one row per book (the book table `BOOK_DIRS`, the
`RuleSetId` variants, `pub mod` lines, the catalog chains and registry lines, ...). Each one sits between two
marker lines in its file:

    // BEGIN GENERATED book_registry <name> ...
    ...
    // END GENERATED book_registry <name>

and is written from the `registry` object of every `book.json`: `registry.<name>` is a list of entries, one per
row the book has in that list. An entry holds the row's own fields (`variant`, `module`, `code`), `at` (the row's
place: rows are sorted by `at`, then by book id; a list sorted by id ignores it) and `comment` (lines printed
verbatim above the row: the held books' history notes). `id`, `ID` (upper case) and `pcgen_path` come from the
book itself. Held books and new books take the same path (decisions.md D-6): a list holds exactly the books whose
`book.json` names it.

Usage:
  book_registry.py --check            exit 1 and one line per stale list
  book_registry.py --write            rewrite every list from the manifests
  book_registry.py --join ID [ID...]  give a new book the rows its book.json, its .pcc and the tables on disk
                                      show it needs, and print each list it needs but could not be given (a join
                                      todo: a field to write into its registry entry by hand); then run --write.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
from collections import namedtuple

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BEGIN = "// BEGIN GENERATED book_registry {name} (scripts/book_registry.py --write; rows from data/corpus/*/book.json)"
END = "// END GENERATED book_registry {name}"

# name, file, row template (or a tuple of shapes: an entry's `shape` picks one, default the first), order ("id" or "at"), head/tail lines inside the block, the kind a new book needs,
# and `needs`: when --join gives a new book the row ("" always, "kind:<k>" the book has units of kind k,
# "file:<path>" the path exists; the generated gap tables are such files).
Spec = namedtuple("Spec", "name file row order head tail needs")
Book = namedtuple("Book", "id pcgen_path")

GAP = "src/rules_core/rules_catalog/"
T = "crate::rules_core::rules_catalog::Table"
LISTS = (
    Spec("book_dirs", "crates/codex-ingest/src/pcgen_import/system_books.rs", '    "{pcgen_path}",', "id",
         ("pub const BOOK_DIRS: BookRegistry<&str> = BookRegistry::pathfinder_only(&[",), ("]);",), ""),
    Spec("catalog_module", GAP + "mod.rs", "pub mod {module};", "at", (), (), "file:" + GAP + "{module}/mod.rs"),
    Spec("rule_set_variant", GAP + "mod.rs", "    {variant},", "at", (), (), "kind:feat"),
    Spec("rule_set_book_feat_catalog", "apps/desktop/src-tauri/src/feat_catalog.rs",
         '        RuleSetId::{variant} => "{id}",', "at", (), (), "kind:feat"),
    Spec("rule_set_book_content_dump", "src/bin/v06_content_state_dump.rs",
         '            RuleSetId::{variant} => "{id}",', "at", (), (), "kind:feat"),
    Spec("equipment_gap_routing", "crates/codex-ingest/src/pcgen_import/cache_gen/equipment_gap.rs",
         '        "{code}" => Some(("{id}", "{pcgen_path}")),', "at", (), (), "file:data/rules_tables/equipment_gap_tables/{ID}_GAP_ROWS.json"),
    Spec("equipment_catalog_book", "apps/desktop/src-tauri/src/equipment_catalog.rs",
         '        "{code}" => "{id}",', "at", (), (), "file:data/rules_tables/equipment_gap_tables/{ID}_GAP_ROWS.json"),
    Spec("spell_catalog_book", "apps/desktop/src-tauri/src/spell_catalog.rs",
         ('        "{code}" => "{id}",', '        "{code}" | "{code2}" => "{id}",'), "at", (), (), "file:" + GAP + "{id}/spell_list.rs"),
    Spec("equipment_raw_token_books", "crates/codex-ingest/src/bin/enrich_equipment_raw_tokens.rs",
         '        "{id}",', "at", (), (), "kind:equipment"),
    Spec("equipment_gap_chain", GAP + "equipment_gap_tables.rs", "        &*{ID}_GAP_ROWS,", "at", (), (), "file:data/rules_tables/equipment_gap_tables/{ID}_GAP_ROWS.json"),
    Spec("equipment_gap_static", GAP + "equipment_gap_tables.rs",
         (f"pub static {{ID}}_GAP_ROWS: {T}<EquipmentGapRow> =\n    {T}::new(\"equipment_gap_tables/{{ID}}_GAP_ROWS\");",
          f"pub static {{ID}}_GAP_ROWS: {T}<EquipmentGapRow> =\n    {T}::new(\n        \"equipment_gap_tables/{{ID}}_GAP_ROWS\",\n    );",
          f"pub static {{ID}}_GAP_ROWS: {T}<\n    EquipmentGapRow,\n> = {T}::new(\n    \"equipment_gap_tables/{{ID}}_GAP_ROWS\",\n);"),
         "at", (), (), "file:data/rules_tables/equipment_gap_tables/{ID}_GAP_ROWS.json"),
    Spec("feat_gap_arm", GAP + "feat_gap_tables.rs", "        RuleSetId::{variant} => &*{ID}_FEAT_GAP_ROWS,", "at",
         (), (), "file:data/rules_tables/feat_gap_tables/{ID}_FEAT_GAP_ROWS.json"),
    Spec("feat_gap_static", GAP + "feat_gap_tables.rs",
         (f"pub static {{ID}}_FEAT_GAP_ROWS: {T}<FeatCatalogRecord> =\n    {T}::new(\"feat_gap_tables/{{ID}}_FEAT_GAP_ROWS\");",
          f"pub static {{ID}}_FEAT_GAP_ROWS: {T}<\n    FeatCatalogRecord,\n> = {T}::new(\"feat_gap_tables/{{ID}}_FEAT_GAP_ROWS\");",
          f"pub static {{ID}}_FEAT_GAP_ROWS: {T}<\n    FeatCatalogRecord,\n> = {T}::new(\n    \"feat_gap_tables/{{ID}}_FEAT_GAP_ROWS\",\n);"),
         "at", (), (), "file:data/rules_tables/feat_gap_tables/{ID}_FEAT_GAP_ROWS.json"),
    Spec("equipment_gap_package", "src/rules_core/rules_data_package.rs",
         '        "equipment_gap_tables/{ID}_GAP_ROWS" => of_table(&cat::equipment_gap_tables::{ID}_GAP_ROWS);', "at",
         (), (), "file:data/rules_tables/equipment_gap_tables/{ID}_GAP_ROWS.json"),
    Spec("feat_gap_package", "src/rules_core/rules_data_package.rs",
         '        "feat_gap_tables/{ID}_FEAT_GAP_ROWS" => of_table(&cat::feat_gap_tables::{ID}_FEAT_GAP_ROWS);', "at",
         (), (), "file:data/rules_tables/feat_gap_tables/{ID}_FEAT_GAP_ROWS.json"),
    # The chassis tables a transcriber wrote (`transcribe_monster_tables.py`, `transcribe_companion_tables.py`):
    # registered so the package normaliser keeps them; `gen_book_cache` then finds the book by its book.json.
    Spec("monster_data_package", "src/rules_core/rules_data_package.rs",
         '        "{id}/monster_data/MONSTERS" => PhantomData::<cat::monster_chassis::MonsterStatBlock>;\n'
         '        "{id}/monster_data/MONSTER_ABILITIES" => PhantomData::<cat::monster_chassis::MonsterAbilityRecord>;',
         "at", (), (), "file:data/rules_tables/{id}/monster_data/MONSTERS.json"),
    Spec("companion_data_package", "src/rules_core/rules_data_package.rs",
         '        "{id}/companion_data/COMPANIONS" => PhantomData::<cat::companion_chassis::CompanionRecord>;\n'
         '        "{id}/companion_data/COMPANION_ABILITIES" => PhantomData::<cat::companion_chassis::CompanionAbilityRecord>;',
         "at", (), (), "file:data/rules_tables/{id}/companion_data/COMPANIONS.json"),
    Spec("companion_classes_package", "src/rules_core/rules_data_package.rs",
         '        "{id}/companion_data/COMPANION_CLASSES" => PhantomData::<cat::companion_chassis::CompanionClassRecord>;',
         "at", (), (), "file:data/rules_tables/{id}/companion_data/COMPANION_CLASSES.json"),
    Spec("equipment_gap_replaced", GAP + "control_tests.rs", '    "equipment_gap_tables/{ID}_GAP_ROWS",', "at",
         (), (), "file:data/rules_tables/equipment_gap_tables/{ID}_GAP_ROWS.json"),
    Spec("feat_gap_replaced", GAP + "control_tests.rs", '    "feat_gap_tables/{ID}_FEAT_GAP_ROWS",', "at",
         (), (), "file:data/rules_tables/feat_gap_tables/{ID}_FEAT_GAP_ROWS.json"),
    Spec("class_feature_primary_files", "crates/codex-ingest/src/pcgen_import/cache_gen/class_feature.rs",
         '    ("{id}", "{pcgen_path}", "{file}"),', "at", (), (), "kind:class_feature"),
    # The books whose class records give a chassis (the core rulebook and its first follow-up stay last, by hand).
    Spec("class_family_books", "src/rules_core/pilot_compute/generic_class_chassis.rs", '    "{id}",', "at", (), (),
         "kind:class"),
    Spec("book_source_dates", "src/rules_core/sheet_rule.rs", '    ("{id}", "{date}"),', "at", (), (), ""),
    Spec("spell_ingest_books", "crates/codex-ingest/src/bin/ingest_spells.rs",
         "    BookInput {\n"
         '        id: "{spell_id}",\n'
         '        display_name: "{display_name}",\n'
         '        lst_rel: "{lst_rel}",\n'
         '        table_id: "{table_id}",\n'
         "        already_ingested: {already_ingested},\n"
         "        dedup_within_book: {dedup_within_book},\n"
         "        copy_variants: {copy_variants},\n"
         "    },", "at", (), (), "kind:spell"),
)
LIST_BY_NAME = {s.name: s for s in LISTS}


class Unusable(Exception):
    pass


def manifests(repo: str) -> dict[str, dict]:
    corpus = os.path.join(repo, "data", "corpus")
    out = {}
    for book in sorted(os.listdir(corpus)):
        path = os.path.join(corpus, book, "book.json")
        if os.path.isfile(path):
            with open(path, encoding="utf-8") as fh:
                m = json.load(fh)
            if m.get("id") != book:
                raise Unusable(f"data/corpus/{book}/book.json: id {m.get('id')!r} is not the folder name")
            out[book] = m
    return out


def shapes(spec: Spec) -> tuple:
    return spec.row if isinstance(spec.row, tuple) else (spec.row,)


def render_row(spec: Spec, book: Book, entry: dict) -> str:
    # An entry field wins over the derived value: a held row spelled unlike its folder (`"bestiary_1"`) keeps it.
    values = {"id": book.id, "ID": book.id.upper(), "pcgen_path": book.pcgen_path}
    row = shapes(spec)[entry.get("shape", 0)]
    for name in re.findall(r"\{(\w+)\}", row):
        if name in entry:
            values[name] = entry[name]
        elif name not in values:
            raise Unusable(f"{spec.name}: data/corpus/{book.id}/book.json entry has no {name!r}")
    return re.sub(r"\{(\w+)\}", lambda m: values[m.group(1)], row)  # not str.format: rows hold literal braces


def render(spec: Spec, ms: dict[str, dict]) -> str:
    rows = []
    for book, m in ms.items():
        for entry in (m.get("registry") or {}).get(spec.name, []):
            key = (book,) if spec.order == "id" else (entry.get("at", float("inf")), book)
            rows.append((key, entry.get("comment", []), render_row(spec, Book(book, m["pcgen_path"]), entry)))
    rows.sort(key=lambda r: r[0])
    lines = list(spec.head)
    for _k, comment, row in rows:
        lines += comment
        lines.append(row)
    return "\n".join(lines + list(spec.tail))


def _bounds(text: str, spec: Spec) -> tuple[int, int, str]:
    """(start, end) offsets of the block body (after the BEGIN line, before the END line) and its indent."""
    b = re.search(rf"^([ \t]*){re.escape(BEGIN.format(name=spec.name))}\n", text, re.M)
    e = re.search(rf"^[ \t]*{re.escape(END.format(name=spec.name))}$", text, re.M)
    if not b or not e or e.start() < b.end():
        raise Unusable(f"{spec.name}: no BEGIN/END GENERATED book_registry {spec.name} pair in {spec.file}")
    return b.end(), e.start(), b.group(1)


def blocks(repo: str, spec: Spec) -> str:
    with open(os.path.join(repo, spec.file), encoding="utf-8") as fh:
        text = fh.read()
    start, end, _ = _bounds(text, spec)
    return text[start:end].rstrip("\n")


def check(repo: str) -> list[str]:
    ms = manifests(repo)
    stale = []
    for spec in LISTS:
        if blocks(repo, spec) != render(spec, ms):
            stale.append(f"{spec.name}: {spec.file} is stale (run python3 scripts/book_registry.py --write)")
    return stale


def write(repo: str) -> list[str]:
    ms = manifests(repo)
    changed = []
    for spec in LISTS:
        path = os.path.join(repo, spec.file)
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
        start, end, _ = _bounds(text, spec)
        body = render(spec, ms)
        new = text[:start] + body + ("\n" if body else "") + text[end:]
        if new != text:
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(new)
            changed.append(spec.name)
    return changed


def write_manifest(path: str, m: dict) -> None:
    """The book_lane.py write_json format (sorted keys, indent 2), so a lane and the join write the same bytes."""
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(json.dumps(m, indent=2, sort_keys=True, ensure_ascii=False) + "\n")


def derived_fields(m: dict) -> dict:
    """The row fields a new book's own data gives: its names from the id, its codes and files from its .pcc
    (read under $PCGEN_CORPUS_ROOT; a field the oracle would give is absent without it)."""
    book = m["id"]
    f = {"module": book, "variant": "".join(w.capitalize() for w in book.split("_")), "spell_id": book,
         "display_name": m.get("campaign") or book, "table_id": f"{book}/spell_list/SPELL_LIST",
         "already_ingested": "None", "dedup_within_book": "false", "copy_variants": "false"}
    corpus = os.environ.get("PCGEN_CORPUS_ROOT")
    folder = os.path.join(corpus, m["pcgen_path"]) if corpus else None
    if folder and os.path.isdir(folder):
        pcc = "".join(open(os.path.join(folder, n), encoding="utf-8", errors="replace").read()
                      for n in sorted(os.listdir(folder)) if n.endswith(".pcc"))
        for key, tag in (("code", "SOURCESHORT"), ("date", "SOURCEDATE")):
            hit = re.search(rf"^{tag}:(\S+)", pcc, re.M)
            if hit:
                f[key] = hit.group(1)
        lsts = sorted(n for n in os.listdir(folder) if n.endswith(".lst"))
        for key, pat in (("file", "abilities_class"), ("lst_rel", "_spells.lst")):
            hits = [n for n in lsts if pat in n]
            if len(hits) == 1:  # two candidates: a person picks (the held books' second files are by hand)
                f[key] = hits[0] if key == "file" else f"{m['pcgen_path']}/{hits[0]}"
    return f


def eligible(repo: str, m: dict, spec: Spec, fields: dict) -> bool:
    if spec.needs.startswith("kind:"):
        return (m.get("kinds") or {}).get(spec.needs[5:], {}).get("pcgen", 0) > 0
    if spec.needs.startswith("file:"):
        values = {"id": m["id"], "ID": m["id"].upper(), **fields}
        return os.path.exists(os.path.join(repo, re.sub(r"\{(\w+)\}", lambda x: values[x.group(1)], spec.needs[5:])))
    return True


def join(repo: str, books: list[str]) -> dict[str, list[str]]:
    """Give each book the rows its book.json, its .pcc and the generated tables on disk show it needs (a list's
    `needs`: always, a kind the book has, a file that exists); return book -> lists it is still not in.
    Run it again after the whole-tree generators: a gap table they wrote then admits the book to its lists."""
    ms = manifests(repo)
    missing = {}
    for book in books:
        if book not in ms:
            raise Unusable(f"data/corpus/{book}/book.json: missing")
        m = ms[book]
        reg = m.setdefault("registry", {})
        derived = derived_fields(m)
        known = {k: v for entries in reg.values() for e in entries for k, v in e.items() if k not in ("at", "comment", "shape")}
        for spec in LISTS:
            if spec.name in reg:
                continue
            names = [n for n in re.findall(r"\{(\w+)\}", shapes(spec)[0]) if n not in ("id", "ID", "pcgen_path")]
            fields = {n: known.get(n, derived.get(n)) for n in names}
            if None in fields.values() or not eligible(repo, m, spec, fields):
                continue
            ats = [e.get("at", -1) for o in ms.values() for e in (o.get("registry") or {}).get(spec.name, [])]
            reg[spec.name] = [dict(fields, **({} if spec.order == "id" else {"at": max(ats, default=-1) + 1}))]
        missing[book] = [s.name for s in LISTS if s.name not in reg and eligible(repo, m, s, {**derived, **known})]
        write_manifest(os.path.join(repo, "data", "corpus", book, "book.json"), m)
    return missing


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--check", action="store_true")
    g.add_argument("--write", action="store_true")
    g.add_argument("--join", nargs="+", metavar="ID")
    ap.add_argument("--repo", default=REPO)
    a = ap.parse_args(argv)
    try:
        if a.check:
            stale = check(a.repo)
            for s in stale:
                print(s)
            print(f"book_registry: {len(LISTS) - len(stale)} of {len(LISTS)} lists current")
            return 1 if stale else 0
        if a.write:
            changed = write(a.repo)
            print(f"book_registry: wrote {len(changed)} list(s): {' '.join(changed) or '-'}")
            return 0
        for book, lists in join(a.repo, a.join).items():
            for name in lists:
                print(f"todo\t{book}\t{name}\t{LIST_BY_NAME[name].file}\tneeded, not derived: write the entry into "
                      f"data/corpus/{book}/book.json registry.{name}, then --write")
        return 0
    except Unusable as e:
        print(f"book_registry: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
