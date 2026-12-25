#!/usr/bin/env python3
"""Tests for `scripts/book_onboarding_check.py`: a fake repo and a fake oracle (hermetic), plus one test
that every place's file and anchor resolve in the real tree."""

import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import book_onboarding_check as C  # noqa: E402

# A line that satisfies each `line` place, with the book put in where the place keys on it.
LINE_TEXT = {
    "licence_matrix_row": "| {book} | x | yes |",
    "rules_catalog_module": "pub mod {book};",
    "book_table_count": "        assert_eq!(table.len(), 38);",
    "feat_gap_total": '        assert_eq!(total, 649, "the feat gap lane is 649 rows");',
    "feats_all_total": "        let total: usize = books.iter().map(|book| book.entries.len()).sum();",
    "feat_catalog_total": '    assert_eq!(total, 2227, "x");',
    "equipment_gap_routing": '        "X" => Some(("{book}", "pathfinder/x")),',
    "equipment_catalog_book": '        "X" => "{book}",',
    "spell_catalog_book": '        "X" => "{book}",',
    "spell_resolver_list": "    {book}::spell_list::SPELL_LIST.iter()",
    "catalog_replaced_spell_list": '    "{book}/spell_list/SPELL_LIST",',
    "catalog_replaced_equipment_gap": '    "equipment_gap_tables/{BOOK}_GAP_ROWS",',
    "catalog_replaced_feat_gap": '    "feat_gap_tables/{BOOK}_FEAT_GAP_ROWS",',
}
END_TEXT = {r"^\]\);": "]);", r"^\];": "];", r"^\}": "}", r"^    \];": "    ];"}
KIND_FILES = {"class": ("nb_classes.lst", "CLASS:Hero\tHD:8\n1\tBONUS:VAR|X|1\n"), "race": ("nb_races.lst", "Elf\tSIZE:M\n"), "feat": ("nb_feats.lst", "Dodge\tTYPE:General\n"),
              "spell": ("nb_spells.lst", "Light\tTYPE:Divine\n"), "equipment": ("nb_equip.lst", "Rope\tCOST:1\n")}


def _touch(path, content):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "a", encoding="utf-8") as fh:
        fh.write(content)


def fake_repo(root, book=None):
    """Every place's file with its anchor; when `book` is given, the book is in every place."""
    for p in C.PLACES:
        if p.find == "block":
            row = book or "otherbook"  # the table needs a row; a book-less repo holds another book
            body = f'    "pathfinder/pub/{row}",\n'
            _touch(os.path.join(root, p.path), f"// head\n{p.anchor}\n{body}{END_TEXT[p.end]}\n")
        elif p.find == "line":
            text = LINE_TEXT[p.id]
            if "{book}" in text or "{BOOK}" in text:
                text = text.format(book=book or "otherbook", BOOK=(book or "otherbook").upper())
            _touch(os.path.join(root, p.path), text + "\n")
        elif p.find == "path" and book:
            path = os.path.join(root, p.path.format(book=book))
            os.makedirs(path if not os.path.splitext(path)[1] else os.path.dirname(path), exist_ok=True)
            if os.path.splitext(path)[1]:
                _touch(path, "{}")
    units = [{"id": f"{book}:feat:x", "book": book}] if book else []
    for rel in C.INVENTORIES:
        with open(os.path.join(root, rel), "w", encoding="utf-8") as fh:
            json.dump({"units": units if rel == C.INVENTORIES[0] else []}, fh)


def fake_race_record(repo, book):
    _touch(os.path.join(repo, "data/corpus", book, "race/elf.json"), "{}")


def fake_oracle(root, book, kinds):
    d = os.path.join(root, "pathfinder", "pub", book)
    _touch(os.path.join(d, f"{book}.pcc"), "")
    _touch(os.path.join(d, "nb_skills.lst"), "Swim\tKEYSTAT:STR\n")
    for k in kinds:
        name, row = KIND_FILES[k]
        _touch(os.path.join(d, name), row)


def run(argv):
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        code = C.main(argv)
    return code, out.getvalue(), err.getvalue()


class CheckerTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.repo = os.path.join(self._tmp.name, "repo")
        self.corpus = os.path.join(self._tmp.name, "corpus")

    def tearDown(self):
        self._tmp.cleanup()

    def args(self, *books):
        return ["--repo", self.repo, "--corpus", self.corpus, *books]

    def test_every_place_has_a_fake_text(self):
        for p in C.PLACES:
            if p.find == "line":
                self.assertIn(p.id, LINE_TEXT)

    def test_a_book_in_no_place_is_faulted_on_every_place_that_applies(self):
        fake_repo(self.repo)
        fake_race_record(self.repo, "newbook")  # the one thing that makes the race places apply; it also fills corpus_folder
        fake_oracle(self.corpus, "newbook", KIND_FILES)
        code, out, _ = run(self.args("newbook"))
        self.assertEqual(code, 1)
        lines = [ln.split("\t") for ln in out.splitlines()]
        self.assertEqual([f[1] for f in lines if f[0] == "newbook"],
                         [p.id for p in C.PLACES if p.cls == "registration" and p.id != "corpus_folder"])
        self.assertEqual([f[1] for f in lines if f[0] == "count"], [p.id for p in C.PLACES if p.cls == "count"])

    def test_a_book_in_every_place_exits_0_and_prints_nothing(self):
        fake_repo(self.repo, "newbook")
        fake_race_record(self.repo, "newbook")
        fake_oracle(self.corpus, "newbook", KIND_FILES)
        self.assertEqual(run(self.args("newbook"))[:2], (0, ""))

    def test_a_kind_place_applies_only_to_a_book_of_that_kind(self):
        fake_repo(self.repo)
        fake_oracle(self.corpus, "newbook", ())
        _, out, _ = run(self.args("newbook"))
        faulted = {ln.split("\t")[1] for ln in out.splitlines()}
        self.assertNotIn("race_corpus_books", faulted)
        self.assertEqual(faulted, {p.id for p in C.PLACES if p.applies == "always"})
        _, _, err = run(self.args("newbook"))
        self.assertNotIn("note:", err, "no race in the oracle: nothing to say")
        _touch(os.path.join(self.corpus, "pathfinder/pub/newbook/nb_races.lst"), "Elf\tSIZE:M\n")
        _, out, err = run(self.args("newbook"))
        self.assertNotIn("race_corpus_books", {ln.split("\t")[1] for ln in out.splitlines()})  # data holds no race record
        self.assertIn("note: newbook: the oracle lists race records and data/corpus/newbook/race holds none", err,
                      "the dropped race kind is said, never silent")
        self.assertNotRegex(err, r"\bD-\d+", "the note states the rule in words, not a planning-document id")
        fake_race_record(self.repo, "newbook")
        _, out, _ = run(self.args("newbook"))
        self.assertIn("race_corpus_books", {ln.split("\t")[1] for ln in out.splitlines()})

    def test_the_catalog_module_applies_only_to_a_book_with_spells(self):
        # Equipment and feats of an added book live in the shared gap tables; only a spell list is a
        # per-book module.
        fake_repo(self.repo)
        fake_oracle(self.corpus, "newbook", ("equipment", "feat"))
        _, out, _ = run(self.args("newbook"))
        self.assertNotIn("rules_catalog_module", {ln.split("\t")[1] for ln in out.splitlines()})
        _touch(os.path.join(self.corpus, "pathfinder/pub/newbook/nb_spells.lst"), "Light\tTYPE:Divine\n")
        _, out, _ = run(self.args("newbook"))
        self.assertIn("rules_catalog_module", {ln.split("\t")[1] for ln in out.splitlines()})

    def test_a_count_never_makes_a_fault(self):
        fake_repo(self.repo, "newbook")
        fake_oracle(self.corpus, "newbook", ("feat",))
        self.assertEqual(run(self.args("newbook"))[0], 0)

    def test_a_book_with_no_oracle_folder_or_no_oracle_is_exit_2(self):
        fake_repo(self.repo)
        fake_oracle(self.corpus, "newbook", ())
        code, _, err = run(self.args("nosuchbook"))
        self.assertEqual(code, 2)
        self.assertIn("nosuchbook", err)
        self.assertEqual(run(["--repo", self.repo, "--corpus", "", "newbook"])[0], 2)

    def test_a_moved_anchor_is_exit_2_naming_the_place_not_a_fault(self):
        fake_repo(self.repo, "newbook")
        fake_oracle(self.corpus, "newbook", ())
        path = os.path.join(self.repo, "src/rules_core/race_resolver.rs")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write("pub const RACE_BOOKS: &[&str] = &[\n];\n")
        code, out, err = run(self.args("newbook"))
        self.assertEqual((code, out), (2, ""))
        self.assertIn("race_corpus_books", err)


class AnchorLengthTest(unittest.TestCase):
    def test_the_class_family_list_is_read_as_a_slice(self):
        place = next(p for p in C.PLACES if p.id == "class_family_books")
        text = 'pub const CLASS_FAMILY_BOOKS: &[&str] = &[\n    "newbook",\n];\n'
        self.assertIn('"newbook"', C._block(text, place))


class RealTreeTest(unittest.TestCase):
    def test_the_catalog_replacement_list_is_a_place_per_table_kind(self):
        ids = {p.id: p.applies for p in C.PLACES}
        self.assertEqual({k: v for k, v in ids.items() if k.startswith("catalog_replaced_")},
                         {"catalog_replaced_spell_list": "spell", "catalog_replaced_equipment_gap": "equipment",
                          "catalog_replaced_feat_gap": "feat"})

    def test_every_place_file_and_anchor_resolves_in_the_tree(self):
        for p in C.PLACES:
            with self.subTest(place=p.id):
                C.anchor_resolves(REPO_ROOT, p)


if __name__ == "__main__":
    unittest.main()
