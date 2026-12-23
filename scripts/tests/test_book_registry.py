"""The registration lists are generated from the book folders' list files (data/corpus/*/book.json).

- On the tree as committed, `--check` finds no stale list: every generated block equals what the held books'
  book.json files render (the held books' lists were moved into the blocks unchanged, byte for byte).
- A new book.json with a registry entry for every list adds the book's row to every list; before `--write` the
  check fails (stale), after it passes.
- `--join` gives a book with no registry the rows it needs and can derive: the book table row from pcgen_path, the
  RuleSetId variant and its two book arms when it has feats; none for a kind it lacks.
"""
import json
import os
import re
import shutil
import sys
import tempfile
import unittest
from unittest import mock

SCRIPTS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, SCRIPTS)
import book_registry as BR  # noqa: E402

REPO = os.path.dirname(SCRIPTS)


def scratch_repo() -> str:
    """A temp tree with the list files and every book.json: enough for the generator."""
    tmp = tempfile.mkdtemp(prefix="book_registry_")
    for spec in BR.LISTS:
        dst = os.path.join(tmp, spec.file)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        shutil.copyfile(os.path.join(REPO, spec.file), dst)
    for book in os.listdir(os.path.join(REPO, "data", "corpus")):
        src = os.path.join(REPO, "data", "corpus", book, "book.json")
        if os.path.isfile(src):
            os.makedirs(os.path.join(tmp, "data", "corpus", book))
            shutil.copyfile(src, os.path.join(tmp, "data", "corpus", book, "book.json"))
    return tmp


class TestBookRegistry(unittest.TestCase):
    def test_committed_lists_equal_what_the_held_books_render(self):
        self.assertEqual(BR.check(REPO), [])

    def test_every_held_folder_has_a_book_json(self):
        corpus = os.path.join(REPO, "data", "corpus")
        missing = [b for b in sorted(os.listdir(corpus)) if not os.path.isfile(os.path.join(corpus, b, "book.json"))]
        self.assertEqual(missing, [])

    def test_a_new_book_joins_every_list(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        book = "zz_new_book"
        names = {n for spec in BR.LISTS for row in BR.shapes(spec) for n in re.findall(r"\{(\w+)\}", row)}
        fields = {n: f"Zz{n}" for n in names - {"id", "ID", "pcgen_path"}}
        manifest = {"schema_version": 1, "id": book, "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
                    "registry": {spec.name: [dict(fields)] for spec in BR.LISTS}}
        os.makedirs(os.path.join(tmp, "data", "corpus", book))
        with open(os.path.join(tmp, "data", "corpus", book, "book.json"), "w", encoding="utf-8") as fh:
            json.dump(manifest, fh)
        stale = BR.check(tmp)
        self.assertEqual(sorted(s.split(":")[0] for s in stale), sorted(spec.name for spec in BR.LISTS))
        BR.write(tmp)
        self.assertEqual(BR.check(tmp), [])
        books = {spec.name: BR.blocks(tmp, spec) for spec in BR.LISTS}
        for spec in BR.LISTS:
            row = BR.render_row(spec, BR.Book(book, manifest["pcgen_path"]), fields)
            self.assertIn(row, books[spec.name], spec.name)

    def test_join_derives_the_rows_a_new_book_needs(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        book = "zz_new_book"
        path = os.path.join(tmp, "data", "corpus", book, "book.json")
        os.makedirs(os.path.dirname(path))
        with open(path, "w", encoding="utf-8") as fh:
            json.dump({"schema_version": 1, "id": book, "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
                       "kinds": {"feat": {"pcgen": 2, "held": 0, "excluded": {}}}}, fh)
        with mock.patch.dict(os.environ):
            os.environ.pop("PCGEN_CORPUS_ROOT", None)  # no oracle: the .pcc fields (code, date, files) are not derived
            BR.join(tmp, [book])
        BR.write(tmp)
        self.assertIn(f'    "pathfinder/paizo/campaign_setting/{book}",', BR.blocks(tmp, BR.LIST_BY_NAME["book_dirs"]))
        self.assertIn("    ZzNewBook,", BR.blocks(tmp, BR.LIST_BY_NAME["rule_set_variant"]))
        self.assertIn(f'        RuleSetId::ZzNewBook => "{book}",', BR.blocks(tmp, BR.LIST_BY_NAME["rule_set_book_feat_catalog"]))
        self.assertNotIn(book, BR.blocks(tmp, BR.LIST_BY_NAME["equipment_raw_token_books"]), "no equipment kind")
        self.assertNotIn(book, BR.blocks(tmp, BR.LIST_BY_NAME["class_family_books"]), "no class kind")
        self.assertEqual(BR.check(tmp), [])

    def test_join_gives_a_book_with_a_class_the_class_family_row_after_the_held_books(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        book = "zz_class_book"
        path = os.path.join(tmp, "data", "corpus", book, "book.json")
        os.makedirs(os.path.dirname(path))
        with open(path, "w", encoding="utf-8") as fh:
            json.dump({"schema_version": 1, "id": book, "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
                       "kinds": {"class": {"pcgen": 1, "held": 0, "excluded": {}}}}, fh)
        with mock.patch.dict(os.environ):
            os.environ.pop("PCGEN_CORPUS_ROOT", None)
            BR.join(tmp, [book])
        BR.write(tmp)
        rows = BR.blocks(tmp, BR.LIST_BY_NAME["class_family_books"]).splitlines()
        self.assertEqual(rows[-1], f'    "{book}",', "a new book goes last in the block (the core books stay after it)")
        self.assertIn('    "dark_markets",', rows)
        self.assertEqual(BR.check(tmp), [])

    def test_join_of_the_last_joined_class_books_reproduces_the_class_family_list(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        spec = BR.LIST_BY_NAME["class_family_books"]
        rows = lambda: [r for r in BR.blocks(tmp, spec).splitlines() if not r.strip().startswith("//")]  # noqa: E731
        before = rows()
        books = ["chronicle_of_the_righteous", "city_of_strangers", "dark_markets"]
        for book in books:
            path = os.path.join(tmp, "data", "corpus", book, "book.json")
            with open(path, encoding="utf-8") as fh:
                m = json.load(fh)
            del m["registry"]["class_family_books"]
            BR.write_manifest(path, m)
        BR.write(tmp)
        self.assertEqual(len(rows()), len(before) - 3)
        with mock.patch.dict(os.environ):
            os.environ.pop("PCGEN_CORPUS_ROOT", None)
            BR.join(tmp, books)
        BR.write(tmp)
        self.assertEqual(rows(), before, "the join gives the same rows in the same order (history comments aside)")

    def test_join_registers_the_monster_and_companion_tables_a_transcriber_wrote(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        book = "zz_new_book"
        path = os.path.join(tmp, "data", "corpus", book, "book.json")
        os.makedirs(os.path.dirname(path))
        with open(path, "w", encoding="utf-8") as fh:
            json.dump({"schema_version": 1, "id": book, "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
                       "kinds": {"monster": {"pcgen": 1, "held": 0, "excluded": {}}}}, fh)
        with mock.patch.dict(os.environ):
            os.environ.pop("PCGEN_CORPUS_ROOT", None)
            self.assertNotIn("monster_data_package", BR.join(tmp, [book])[book], "no table on disk: nothing to register")
            for table in ("monster_data/MONSTERS", "companion_data/COMPANIONS"):
                os.makedirs(os.path.join(tmp, "data", "rules_tables", book, os.path.dirname(table)), exist_ok=True)
                open(os.path.join(tmp, "data", "rules_tables", book, table + ".json"), "w").close()
            BR.join(tmp, [book])
        BR.write(tmp)
        monster = BR.blocks(tmp, BR.LIST_BY_NAME["monster_data_package"])
        self.assertIn(f'"{book}/monster_data/MONSTERS" => PhantomData::<cat::monster_chassis::MonsterStatBlock>;', monster)
        self.assertIn(f'"{book}/monster_data/MONSTER_ABILITIES" => PhantomData::<cat::monster_chassis::MonsterAbilityRecord>;', monster)
        companion = BR.blocks(tmp, BR.LIST_BY_NAME["companion_data_package"])
        self.assertIn(f'"{book}/companion_data/COMPANIONS" => PhantomData::<cat::companion_chassis::CompanionRecord>;', companion)
        self.assertNotIn(book, BR.blocks(tmp, BR.LIST_BY_NAME["companion_classes_package"]), "no class table on disk")
        self.assertEqual(BR.check(tmp), [])


if __name__ == "__main__":
    unittest.main()
