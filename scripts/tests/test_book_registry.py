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
    for _name, rel, _text in BR.module_files(BR.manifests(REPO)):
        os.makedirs(os.path.dirname(os.path.join(tmp, rel)), exist_ok=True)
        shutil.copyfile(os.path.join(REPO, rel), os.path.join(tmp, rel))
    return tmp


class TestBookRegistry(unittest.TestCase):
    def test_committed_lists_equal_what_the_held_books_render(self):
        self.assertEqual(BR.check(REPO), [])

    def test_label_blocks_render_each_served_key_with_the_books_campaign(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        path = os.path.join(tmp, "data", "corpus", "core_rulebook", "book.json")
        with open(path, encoding="utf-8") as fh:
            m = json.load(fh)
        m["campaign"] = "Core \"Rule\" Book's Title"
        m["registry"]["equipment_catalog_book"] = [{"at": 0, "code": "ZZQ"}]
        m["registry"]["spell_catalog_book"] = [{"at": 0, "code": "ZZS", "code2": "ZZS2", "shape": 1}]
        m["registry"]["rule_set_variant"] = [{"at": 0, "variant": "ZzVar"}]
        BR.write_manifest(path, m)
        BR.write(tmp)
        label = json.dumps(m["campaign"])
        text = open(os.path.join(tmp, "apps/desktop/src/bookLabels.ts"), encoding="utf-8").read()
        for key in ("ZZQ", "ZZS", "ZZS2", "ZzVar", "core_rulebook"):
            self.assertIn(f'  "{key}": {label},', text, key)
        self.assertEqual(BR.check(tmp), [])
        with open(os.path.join(tmp, "apps/desktop/src/bookLabels.ts"), "w", encoding="utf-8") as fh:
            fh.write(text.replace(f'  "ZZQ": {label},', '  "ZZQ": "stale",'))
        self.assertTrue(any(l.startswith("book_label_equipment:") for l in BR.check(tmp)))

    def test_every_code_the_catalogs_serve_has_a_label(self):
        ms = BR.manifests(REPO)
        labels = {n: {k for _b, e in BR.label_entries(BR.LIST_BY_NAME[n], ms) for k in [json.loads(e["key"])]}
                  for n in ("book_label_equipment", "book_label_spell", "book_label_feat_variant")}
        both = set().union(*labels.values())
        for rust, name in (("equipment_catalog.rs", "book_label_equipment"), ("spell_catalog.rs", "book_label_spell"), ("race_catalog.rs", None)):
            with open(os.path.join(REPO, "apps/desktop/src-tauri/src", rust), encoding="utf-8") as fh:
                served = set(re.findall(r'^\s*(?:pub )?const BOOK_\w+: &str = "(\w+)";', fh.read(), re.M))
            self.assertEqual(sorted(served - (labels[name] if name else both)), [], f"{rust}: codes with no label")

    def test_every_held_folder_has_a_book_json(self):
        corpus = os.path.join(REPO, "data", "corpus")
        missing = [b for b in sorted(os.listdir(corpus)) if not os.path.isfile(os.path.join(corpus, b, "book.json"))]
        self.assertEqual(missing, [])

    def test_a_new_book_joins_every_list(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        book = "zz_new_book"
        names = {n for spec in BR.LISTS if not spec.source for row in BR.shapes(spec) for n in re.findall(r"\{(\w+)\}", row)}
        fields = {n: f"Zz{n}" for n in names - {"id", "ID", "pcgen_path"}}
        manifest = {"schema_version": 1, "id": book, "campaign": "Zz Title", "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
                    "registry": {spec.name: [dict(fields)] for spec in BR.LISTS if not spec.source}}
        os.makedirs(os.path.join(tmp, "data", "corpus", book))
        with open(os.path.join(tmp, "data", "corpus", book, "book.json"), "w", encoding="utf-8") as fh:
            json.dump(manifest, fh)
        stale = BR.check(tmp)
        self.assertEqual(sorted(s.split(":")[0] for s in stale), sorted(spec.name for spec in BR.LISTS))
        BR.write(tmp)
        self.assertEqual(BR.check(tmp), [])
        books = {spec.name: BR.blocks(tmp, spec) for spec in BR.LISTS}
        for spec in BR.LISTS:
            if spec.source:
                continue
            row = BR.render_row(spec, BR.Book(book, manifest["pcgen_path"]), fields)
            self.assertIn(row, books[spec.name], spec.name)

    def test_join_derives_the_rows_a_new_book_needs(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        book = "zz_new_book"
        path = os.path.join(tmp, "data", "corpus", book, "book.json")
        os.makedirs(os.path.dirname(path))
        with open(path, "w", encoding="utf-8") as fh:
            json.dump({"schema_version": 1, "id": book, "campaign": "Zz Title", "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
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
            json.dump({"schema_version": 1, "id": book, "campaign": "Zz Title", "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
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
        ms = BR.manifests(tmp)  # the last three books joined to the list (highest `at`), whichever batch that was
        books = sorted((e["at"], b) for b, m in ms.items() for e in (m.get("registry") or {}).get("class_family_books", []))
        books = [b for _, b in books[-3:]]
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
            json.dump({"schema_version": 1, "id": book, "campaign": "Zz Title", "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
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
        # A registered table needs its catalog replacement too (control_tests' REPLACED list).
        self.assertIn(f'"{book}/monster_data/MONSTERS",', BR.blocks(tmp, BR.LIST_BY_NAME["monster_data_replaced"]))
        self.assertIn(f'"{book}/companion_data/COMPANION_ABILITIES",', BR.blocks(tmp, BR.LIST_BY_NAME["companion_data_replaced"]))
        self.assertNotIn(book, BR.blocks(tmp, BR.LIST_BY_NAME["companion_classes_replaced"]), "no class table on disk")
        self.assertEqual(BR.check(tmp), [])

    def test_join_gives_a_chassis_book_its_screen_codes_and_lists_its_names_as_todo(self):
        # A chassis book with no wire code panics the companion or monster screen; with no label it reaches the
        # reader as a bare code. The code is derived; the names are not, so the join names them as todo.
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        book = "zz_new_book"
        path = os.path.join(tmp, "data", "corpus", book, "book.json")
        os.makedirs(os.path.dirname(path))
        with open(path, "w", encoding="utf-8") as fh:
            json.dump({"schema_version": 1, "id": book, "campaign": "Zz Title", "pcgen_path": f"pathfinder/paizo/campaign_setting/{book}",
                       "kinds": {"monster": {"pcgen": 1, "held": 0, "excluded": {}}},
                       "registry": {"equipment_gap_routing": [{"at": 999, "code": "ZZB"}]}}, fh)
        for table in ("monster_data/MONSTERS", "companion_data/COMPANIONS"):
            os.makedirs(os.path.join(tmp, "data", "rules_tables", book, os.path.dirname(table)), exist_ok=True)
            open(os.path.join(tmp, "data", "rules_tables", book, table + ".json"), "w").close()
        with mock.patch.dict(os.environ):
            os.environ.pop("PCGEN_CORPUS_ROOT", None)
            todo = BR.join(tmp, [book])[book]
        BR.write(tmp)
        for name in ("companion_wire_code", "monster_wire_code"):
            self.assertIn(f'        "{book}" => "ZZB",', BR.blocks(tmp, BR.LIST_BY_NAME[name]), name)
        self.assertEqual(sorted(n for n in todo if "screen" in n or "display" in n),
                         ["companion_screen_label", "monster_display_name", "monster_screen_label"])
        self.assertEqual(BR.check(tmp), [])

    def test_join_gives_a_spell_book_its_module_and_every_spell_list(self):
        tmp = scratch_repo()
        self.addCleanup(shutil.rmtree, tmp)
        oracle = tempfile.mkdtemp(prefix="book_registry_oracle_")
        self.addCleanup(shutil.rmtree, oracle)
        book, rel = "zz_new_book", "pathfinder/paizo/campaign_setting/zz_new_book"
        os.makedirs(os.path.join(oracle, rel))
        with open(os.path.join(oracle, rel, "zz.pcc"), "w", encoding="utf-8") as fh:
            fh.write("SOURCESHORT:ZzB\nSOURCEDATE:2011-08\n")
        open(os.path.join(oracle, rel, "zz_spells.lst"), "w").close()
        path = os.path.join(tmp, "data", "corpus", book, "book.json")
        os.makedirs(os.path.dirname(path))
        with open(path, "w", encoding="utf-8") as fh:
            json.dump({"schema_version": 1, "id": book, "pcgen_path": rel, "campaign": "Zz New Book",
                       "kinds": {"spell": {"pcgen": 2, "held": 2, "excluded": {}}}}, fh)
        with mock.patch.dict(os.environ, {"PCGEN_CORPUS_ROOT": oracle}):
            self.assertEqual(BR.join(tmp, [book]), {book: []})
        BR.write(tmp)
        module = os.path.join(tmp, "src", "rules_core", "rules_catalog", book)
        with open(os.path.join(module, "spell_list.rs"), encoding="utf-8") as fh:
            spell_list = fh.read()
        self.assertIn(f'Table::new("{book}/spell_list/SPELL_LIST")', spell_list)
        self.assertIn(f'schemars(rename = "{book}__spell_list__SpellListEntry")', spell_list)
        with open(os.path.join(module, "mod.rs"), encoding="utf-8") as fh:
            self.assertIn("pub mod spell_list;", fh.read())
        block = lambda name: BR.blocks(tmp, BR.LIST_BY_NAME[name])  # noqa: E731
        self.assertIn(f"pub mod {book};", block("catalog_module"))
        self.assertIn(f'        "ZzB" => "{book}",', block("spell_catalog_book"))
        self.assertIn(f'        lst_rel: "{rel}/zz_spells.lst",', block("spell_ingest_books"))
        self.assertIn("        copy_variants: false,", block("spell_ingest_books"), "a .COPY= row would lose its base's NAMEISPI")
        self.assertIn(f'                "{book}",', block("spell_ingest_ids"))
        self.assertIn('            spell_file: "zz_spells.lst",', block("spell_lane_books"))
        self.assertIn(f"rules_catalog::{book}::spell_list::SPELL_LIST", block("spell_lane_books"))
        self.assertIn('                book: "ZzB",', block("spell_resolver_rows"))
        self.assertIn('                description: serve_description("ZzB", entry.key),', block("spell_catalog_expected"))
        self.assertIn('                    "ZzB",', block("spell_catalog_known_book"))
        self.assertIn(f'        "{book}/spell_list/SPELL_LIST" => of_table(&cat::{book}::spell_list::SPELL_LIST);',
                      block("spell_list_package"))
        self.assertIn(f'    "{book}/spell_list/SPELL_LIST",', block("spell_list_replaced"))
        self.assertIn(f'            "data/rules_tables/{book}",', block("ingest_diagnostic_book"))
        self.assertIn(f'                "{book}",', block("ingest_diagnostic_order"))
        self.assertEqual(BR.check(tmp), [])
        with open(os.path.join(module, "mod.rs"), "a", encoding="utf-8") as fh:
            fh.write("// edited by hand\n")
        self.assertEqual([s.split(":")[0] for s in BR.check(tmp)], ["spell_module"])


class PrimaryFileFromTheManifest(unittest.TestCase):
    """The class feature anchor file comes from book.json `kinds.class_feature.files` (written by the lane tool):
    a book whose abilities_class files all sit in a sub-folder still gets one, with its folder."""

    def derive(self, files):
        m = {"id": "zz_book", "pcgen_path": "pathfinder/zz/zz_book",
             "kinds": {"class_feature": {"pcgen": 1, "held": 0, "excluded": {}, "files": files}}}
        with mock.patch.dict(os.environ):
            os.environ.pop("PCGEN_CORPUS_ROOT", None)
            return BR.derived_fields(m).get("file")

    def test_a_sub_folder_file_is_the_anchor_with_its_folder(self):
        self.assertEqual(self.derive(["support/boa_abilities_class_acg.lst", "support/boa_abilities_class_um.lst"]),
                         "support/boa_abilities_class_acg.lst")

    def test_the_top_level_file_wins_over_the_sub_folder_ones(self):
        self.assertEqual(self.derive(["support/dd_abilities_class_aqua.lst", "dd_abilities_class.lst"]),
                         "dd_abilities_class.lst")

    def test_a_book_with_no_abilities_class_file_gets_none(self):
        self.assertIsNone(self.derive(["zz_abilities_race.lst"]))


class VariantOfABookWhoseIdHoldsATerm(unittest.TestCase):
    """A `RuleSetId` variant is screened for Product Identity terms (gen_feat_gap_tables stops on one): a book whose
    id holds a term is named by its book code, as the held `heroes_of_golarion` is (`Heog`)."""

    def derive(self, book):
        with tempfile.TemporaryDirectory() as corpus:
            os.makedirs(os.path.join(corpus, "pathfinder/zz", book))
            with open(os.path.join(corpus, "pathfinder/zz", book, "x.pcc"), "w") as fh:
                fh.write("SOURCESHORT:BoG\n")
            with mock.patch.dict(os.environ, {"PCGEN_CORPUS_ROOT": corpus}):
                return BR.derived_fields({"id": book, "pcgen_path": f"pathfinder/zz/{book}"})["variant"]

    def test_an_id_with_a_term_takes_its_code(self):
        self.assertEqual(self.derive("bastards_of_golarion"), "Bog")

    def test_an_id_without_a_term_keeps_its_words(self):
        self.assertEqual(self.derive("faiths_of_purity"), "FaithsOfPurity")


if __name__ == "__main__":
    unittest.main()
