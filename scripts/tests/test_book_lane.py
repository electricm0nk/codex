"""The lane tool (scripts/book_lane.py): a run on one unheld book writes only its own corpus folder, and the lane
check fails on a broken folder.

    python3 -m unittest -v scripts/tests/test_book_lane.py

The run tests need the pinned PCGen checkout (`eval "$(bash scripts/fetch-pcgen-oracle.sh --quiet)"`) and skip
without it. The agreement of `needs` with `required_campaigns` on every held book is the Rust test
`the_lane_tool_reads_the_same_required_campaigns_on_every_held_book` (closure.rs).
"""
import json, os, shutil, subprocess, sys, tempfile, unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import book_lane as L  # noqa: E402

TOOL = [sys.executable, str(REPO / "scripts/book_lane.py")]
BOOK, PATH = "distant_worlds", "pathfinder/paizo/campaign_setting/distant_worlds"
CORPUS = os.environ.get("PCGEN_CORPUS_ROOT", "")
HAVE_ORACLE = bool(CORPUS) and (Path(CORPUS) / PATH).is_dir()


def status():
    return subprocess.run(["git", "-C", str(REPO), "status", "--porcelain"], capture_output=True, text=True).stdout


def files_under(root: Path):
    return sorted(str(p.relative_to(root)) for p in root.rglob("*") if p.is_file())


class Parsing(unittest.TestCase):
    def test_required_campaigns_matches_the_rust_fixture(self):
        pcc = ("CAMPAIGN:Book A\nPRECAMPAIGN:1,INCLUDES=Core Book\n"
               "ABILITY:support/botb_feats_bog.lst|PRECAMPAIGN:1,INCLUDES=Book B\n"
               "ABILITY:support/x.lst|PRECAMPAIGN:2,INCLUDES=Book C,INCLUDES=Book D\n"
               "ABILITY:support/y.lst|!PRECAMPAIGN:1,INCLUDES=Not Read")
        self.assertEqual(L.required_campaigns(pcc), ["Core Book", "Book B", "Book C", "Book D"])
        self.assertEqual(L.campaign_name("SOURCELONG:x\nCAMPAIGN:Book B\tRANK:5\n"), "Book B")

    def test_lane_id_follows_d7(self):
        self.assertEqual(L.lane_id(PATH), BOOK)
        self.assertEqual(L.lane_id("pathfinder/paizo/adventure_path/carrion_crown/players_guide"),
                         "carrion_crown_players_guide")


class LicenseRewrite(unittest.TestCase):
    def test_a_kept_licence_note_follows_the_counts(self):
        # The join reruns the lane after its generators: the counts move, and the tool's own note must quote them.
        with tempfile.TemporaryDirectory() as tmp:
            lic = {"records_processed": 2, "records_redacted": 0, "isogl": True, "copyright_lines": 1,
                   "third_party_copyright_lines": []}
            L.write_license(tmp, "b", "p", lic)
            L.write_license(tmp, "b", "p", dict(lic, records_processed=10, records_redacted=1))
            out = json.load(open(os.path.join(tmp, "LICENSE.json")))
            self.assertEqual((out["records_processed"], out["records_redacted"]), (10, 1))
            self.assertTrue(out["screening_method_note"].startswith("records_processed 10 = "))
            self.assertIn("records_redacted 1 = ", out["screening_method_note"])

    def test_a_new_licence_names_no_package(self):
        # Data names a tool by function, never by package (the package-name guard counts strings in data).
        import package_name_guard
        with tempfile.TemporaryDirectory() as tmp:
            L.write_license(tmp, "b", "p", {"records_processed": 1, "records_redacted": 0, "isogl": True,
                                            "copyright_lines": 1, "third_party_copyright_lines": []})
            text = open(os.path.join(tmp, "LICENSE.json"), encoding="utf-8").read()
            self.assertIsNone(package_name_guard.NAME_RE.search(text), text)


class SystemLicenseText(unittest.TestCase):
    """Fix lane 5 F5: a system book's LICENSE.json says what is true (operator rulings R1-R3): names and texts the
    source flags are hidden, names it does not flag are kept as shipped; no word of a term list or of deities,
    persons and places being Product Identity. A kept file gets the true text again (`book_lane.py license --id`
    rewrites only the texts); a Pathfinder book keeps its text."""

    LIC = {"records_processed": 1, "records_redacted": 0, "isogl": True, "copyright_lines": 1,
           "third_party_copyright_lines": []}

    def assert_true_text(self, out):
        text = json.dumps(out)
        self.assertNotIn("blacklist term list", text)
        self.assertNotIn("Named deities", text)
        self.assertEqual(out["license_declaration"]["product_identity_note"], L.SYSTEM_PI_NOTE)
        self.assertIn("not flag", L.SYSTEM_PI_NOTE)

    def test_new_kept_and_pathfinder(self):
        with tempfile.TemporaryDirectory() as tmp:
            L.write_license(tmp, "35e_b", "35e/p/b.pcc", self.LIC, section_15=["Open Game License v 1.0a"])
            self.assert_true_text(json.load(open(os.path.join(tmp, "LICENSE.json"))))
        with tempfile.TemporaryDirectory() as tmp:  # a file written by the old text, then the book is run again
            L.write_license(tmp, "b", "p", self.LIC)
            old = json.load(open(os.path.join(tmp, "LICENSE.json")))
            self.assertIn("blacklist term list", old["license_declaration"]["product_identity_note"])  # Pathfinder
            L.write_license(tmp, "35e_b", "35e/p/b.pcc", self.LIC, section_15=["Open Game License v 1.0a"])
            new = json.load(open(os.path.join(tmp, "LICENSE.json")))
            self.assert_true_text(new)
            self.assertEqual(new["classified_at"], old["classified_at"])

    def test_the_license_command_changes_only_that_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "data/pcgen-systems/35e/corpus/35e_b"  # combine lane C3
            root.mkdir(parents=True)
            L.write_license(str(root), "35e_b", "p", self.LIC)  # the old text
            (root / "book.json").write_text("{}")
            self.assertEqual(L.main(["license", "--id", "35e_b", "--repo", tmp]), 0)
            self.assert_true_text(json.load(open(root / "LICENSE.json")))
            self.assertEqual((root / "book.json").read_text(), "{}")
            self.assertEqual(sorted(p.name for p in root.iterdir()), ["LICENSE.json", "book.json"])


class Fix6LicenceFields(unittest.TestCase):
    """Fix lane 6 G2: (a) a system book's `license_declaration.product_identity_source` says where the hidden names
    come from: the row flags `NAMEISPI:YES` and `DESCISPI:YES`, not the Section 15 / COPYRIGHT block. (b) `section_15`
    is the `.pcc` COPYRIGHT lines and then each Section 15 entry of an OGL text file of the book's folder the `.pcc`
    lacks (`system_lane.full_section_15`), verbatim; text after the Section 15 (another licence) is not read."""

    LIC = SystemLicenseText.LIC
    PCC = ("CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
           "COPYRIGHT:Book One Copyright 2002, Pub House, Inc.\nSPELL:b.lst\n")
    OGL = ("OPEN GAME LICENSE Version 1.0a\n\n1. Definitions: ...\n\n15 COPYRIGHT NOTICE\n\n"
           "Open Game License v1.0a Copyright 2000, Wizards of the Coast, Inc.\n\n"
           "System Reference Document. Copyright 2000. Wizards of the Coast, Inc.; Authors Jonathan Tweet, Monte\n"
           "Cook, Skip Williams.\n\n"
           "Book One Copyright 2002, Pub House, Inc.\n\n"
           "Book One Update Copyright 2003, Pub House, Inc.\n\n"
           "The d20 System License version 3.0\nBy downloading the enclosed files you accept the terms:\n"
           "1. Copyright & Trademark\n")

    def scratch(self, tmp):
        book = Path(tmp) / "corpus/35e/pub/b"
        book.mkdir(parents=True)
        (book / "b.pcc").write_text(self.PCC)
        (book / "b.lst").write_text("Light\tSCHOOL:Evocation\n")
        (book / "ogl.txt").write_text(self.OGL)
        return str(Path(tmp) / "corpus")

    def test_a_the_source_is_the_row_flags(self):
        self.assertIn("NAMEISPI:YES", L.SYSTEM_PI_SOURCE)
        self.assertIn("DESCISPI:YES", L.SYSTEM_PI_SOURCE)
        self.assertNotIn("Product Identity section", L.SYSTEM_PI_SOURCE)
        with tempfile.TemporaryDirectory() as tmp:
            L.write_license(tmp, "b", "p", self.LIC)  # the old text (a Pathfinder book keeps it)
            old = json.load(open(os.path.join(tmp, "LICENSE.json")))
            self.assertIn("COPYRIGHT block", old["license_declaration"]["product_identity_source"])
            L.write_license(tmp, "35e_b", "35e/p/b.pcc", self.LIC, section_15=["Open Game License v 1.0a"])
            new = json.load(open(os.path.join(tmp, "LICENSE.json")))
            self.assertEqual(new["license_declaration"]["product_identity_source"], L.SYSTEM_PI_SOURCE)

    def test_b_the_ogl_text_adds_the_lines_the_pcc_lacks(self):
        import system_lane as S
        with tempfile.TemporaryDirectory() as tmp:
            corpus = self.scratch(tmp)
            self.assertEqual(S.full_section_15(corpus, "35e/pub/b/b.pcc"), [
                "Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.",
                "Book One Copyright 2002, Pub House, Inc.",
                "System Reference Document. Copyright 2000. Wizards of the Coast, Inc.; Authors Jonathan Tweet, Monte "
                "Cook, Skip Williams.",
                "Book One Update Copyright 2003, Pub House, Inc."])

    def test_b_the_license_command_writes_the_lines(self):
        with tempfile.TemporaryDirectory() as tmp:
            corpus = self.scratch(tmp)
            root = Path(tmp) / "repo/data/pcgen-systems/35e/corpus/35e_b"  # combine lane C3
            root.mkdir(parents=True)
            L.write_license(str(root), "35e_b", "35e/pub/b/b.pcc", self.LIC,
                            section_15=["Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.",
                                        "Book One Copyright 2002, Pub House, Inc."])
            (root / "book.json").write_text(json.dumps({"pcgen_path": "35e/pub/b/b.pcc"}))
            before = (root / "book.json").read_text()
            old = os.environ.get("PCGEN_CORPUS_ROOT")
            os.environ["PCGEN_CORPUS_ROOT"] = corpus
            try:
                self.assertEqual(L.main(["license", "--id", "35e_b", "--repo", str(Path(tmp) / "repo")]), 0)
            finally:
                if old is None:
                    os.environ.pop("PCGEN_CORPUS_ROOT", None)
                else:
                    os.environ["PCGEN_CORPUS_ROOT"] = old
            new = json.load(open(root / "LICENSE.json"))
            self.assertEqual(len(new["section_15"]), 4)
            self.assertEqual(new["section_15"][3], "Book One Update Copyright 2003, Pub House, Inc.")
            self.assertEqual(new["section_15_sources"], {"pcc_copyright_lines": 2, "ogl.txt": 2})
            self.assertEqual((root / "book.json").read_text(), before)


class Needs(unittest.TestCase):
    """A scratch corpus: a held book's second .pcc names its campaign by `KEY:`; a needed name nowhere in the data."""

    def test_a_key_of_a_held_books_second_pcc_resolves_and_a_missing_name_is_excluded(self):
        tmp = Path(tempfile.mkdtemp(prefix="book_lane_needs_"))
        try:
            held = tmp / "pathfinder/paizo/roleplaying_game/bestiary"
            held.mkdir(parents=True)
            (held / "bestiary.pcc").write_text("CAMPAIGN:Bestiary\n")
            (held / "_bestiary_for_players.pcc").write_text(
                "CAMPAIGN:Bestiary (Player Options Only)\nKEY:Bestiary ~ Player Options Only\n")
            book = tmp / "pathfinder/paizo/player_companion/some_book"
            book.mkdir(parents=True)
            (book / "some_book.pcc").write_text("CAMPAIGN:Some Book\n"
                                                "PRECAMPAIGN:1,INCLUDES=Bestiary,INCLUDES=Bestiary ~ Player Options Only\n"
                                                "# |PRECAMPAIGN:1,INCLUDES=Gone Book\n")
            got = L.needs(str(tmp), "pathfinder/paizo/player_companion/some_book")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
        b = "pathfinder/paizo/roleplaying_game/bestiary"
        self.assertEqual(got, [
            {"campaign": "Bestiary", "path": b, "status": "held:bestiary"},
            {"campaign": "Bestiary ~ Player Options Only", "path": b, "status": "held:bestiary"},
            {"campaign": "Gone Book", "path": None, "status": "excluded", "reason": "not in the pinned data"}])
        todo = L.needs_todo("pathfinder/paizo/player_companion/some_book", got)
        self.assertEqual(len(todo), 1)
        self.assertIn("Gone Book", todo[0]["what"])
        self.assertTrue(all(todo[0][x] for x in ("what", "where", "command")))


@unittest.skipUnless(shutil.which("node"), "node not on PATH")
class BundleAcceptsTheManifest(unittest.TestCase):
    """`scripts/gen-corpus-bundle.mjs` (the verify.sh corpus-bundle stage) on a scratch corpus with a book.json at
    the book root: the bundle holds the record and nothing of the manifest. The loaders' walk is the Rust test
    `find_json_files_skips_the_book_manifest` (src/support/paths.rs)."""

    def test_the_bundle_takes_records_only(self):
        tmp = Path(tempfile.mkdtemp(prefix="book_lane_bundle_"))
        try:
            (tmp / "scripts").mkdir()
            shutil.copy(REPO / "scripts/gen-corpus-bundle.mjs", tmp / "scripts")
            book = tmp / "data/corpus/some_book"
            (book / "spell").mkdir(parents=True)
            (book / "book.json").write_text(json.dumps({"schema_version": 1, "id": "some_book"}))
            (book / "LICENSE.json").write_text("{}")
            (book / "spell/a.json").write_text(json.dumps({"data": {"name": "A"}, "license": "OGL"}))
            r = subprocess.run(["node", str(tmp / "scripts/gen-corpus-bundle.mjs")], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            out = tmp / "apps/desktop/src-tauri/resources/corpus_bundle"
            self.assertEqual(files_under(out), [".gitkeep", "some_book/spell/a.json"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


@unittest.skipUnless(HAVE_ORACLE, "no pinned PCGen checkout (PCGEN_CORPUS_ROOT)")
class Lane(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.before = status()
        cls.tmp = Path(tempfile.mkdtemp(prefix="book_lane_test_"))
        cls.run_out = subprocess.run(TOOL + ["run", "--id", BOOK, "--pcgen-path", PATH, "--repo", str(cls.tmp)],
                                     capture_output=True, text=True)
        cls.root = cls.tmp / "data/corpus" / BOOK

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def check(self):
        return subprocess.run(TOOL + ["check", "--id", BOOK, "--repo", str(self.tmp)], capture_output=True, text=True)

    def test_run_writes_only_the_books_folder(self):
        self.assertEqual(self.run_out.returncode, 0, self.run_out.stderr)
        outside = [f for f in files_under(self.tmp) if not f.startswith(f"data/corpus/{BOOK}/")]
        self.assertEqual(outside, [], "the run wrote outside data/corpus/<id>/ (decisions.md D-5)")
        self.assertEqual(status(), self.before, "the run changed a file of the repo it was started from")

    def test_run_makes_the_records_of_the_python_kinds(self):
        langs = sorted((self.root / "language").glob("*.json"))
        self.assertEqual(len(langs), 2, "the book's two language rows become records")
        m = json.loads((self.root / "book.json").read_text())
        self.assertEqual(m["kinds"]["language"]["held"], 2)
        self.assertEqual(m["kinds"]["language"]["excluded"], {})

    def test_manifest_accounts_every_unit_and_names_its_needs(self):
        m = json.loads((self.root / "book.json").read_text())
        self.assertEqual(m["id"], BOOK)
        self.assertTrue(m["kinds"], "a book with .lst rows has kinds")
        for kind, k in m["kinds"].items():
            self.assertEqual(k["held"] + sum(len(v) for v in k["excluded"].values()), k["pcgen"], kind)
        self.assertIn({"campaign": "Ultimate Combat", "path": "pathfinder/paizo/roleplaying_game/ultimate_combat",
                       "status": "held:ultimate_combat"}, m["needs"])
        self.assertTrue(m["license"]["isogl"])
        self.assertEqual(m["license"]["third_party_copyright_lines"], [3, 4, 5, 6], "the .pcc credits four third-party monsters")
        self.assertNotIn("Games", (self.root / "book.json").read_text() + (self.root / "LICENSE.json").read_text())

    def test_check_is_green_on_the_fresh_folder(self):
        (self.tmp / "data/corpus/ultimate_combat").mkdir(exist_ok=True)  # a held book the scratch tree lacks
        r = self.check()
        self.assertEqual(r.returncode, 0, r.stderr)

    def test_check_fails_on_a_count_that_does_not_add_up(self):
        p = self.root / "book.json"
        good = p.read_text()
        try:
            m = json.loads(good)
            next(iter(m["kinds"].values()))["pcgen"] += 1
            p.write_text(json.dumps(m))
            r = self.check()
            self.assertEqual(r.returncode, 1)
            self.assertIn("!= pcgen", r.stderr)
        finally:
            p.write_text(good)

    def test_check_takes_an_excluded_need_only_with_its_reason(self):
        p = self.root / "book.json"
        good = p.read_text()
        try:
            m = json.loads(good)
            m["needs"].append({"campaign": "Gone Book", "path": None, "status": "excluded", "reason": "not in the pinned data"})
            p.write_text(json.dumps(m))
            r = self.check()
            self.assertNotIn("Gone Book", r.stderr)
            m["needs"][-1]["reason"] = ""
            p.write_text(json.dumps(m))
            r = self.check()
            self.assertEqual(r.returncode, 1)
            self.assertIn("'Gone Book': excluded without a reason", r.stderr)
        finally:
            p.write_text(good)

    def test_a_rerun_keeps_the_registry_and_the_stamp_of_an_unchanged_record(self):
        # The join reruns the lane after `book_registry.py --join` wrote `registry` into book.json.
        p = self.root / "book.json"
        good = p.read_text()
        rec = sorted((self.root / "language").glob("*.json"))[0]
        rec_good = rec.read_text()
        try:
            m = json.loads(good)
            m["registry"] = {"book_source_dates": [{"at": 1, "date": "2014-08"}]}
            p.write_text(json.dumps(m))
            old = json.loads(rec_good)
            old["ingested_at"] = "2000-01-01T00:00:00Z"
            rec.write_text(json.dumps(old, indent=2) + "\n")
            stamped = rec.read_bytes()
            r = subprocess.run(TOOL + ["run", "--id", BOOK, "--pcgen-path", PATH, "--repo", str(self.tmp)],
                               capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(json.loads(p.read_text()).get("registry"), m["registry"], "the rerun dropped registry")
            self.assertEqual(rec.read_bytes(), stamped, "the rerun re-stamped a record it did not change")
        finally:
            p.write_text(good)
            rec.write_text(rec_good)

    def test_check_fails_on_a_record_without_license(self):
        rec = self.root / "feat" / "x.json"
        rec.parent.mkdir(parents=True, exist_ok=True)
        rec.write_text(json.dumps({"data": {}}))
        try:
            r = self.check()
            self.assertEqual(r.returncode, 1)
            self.assertIn("no license field", r.stderr)
        finally:
            shutil.rmtree(rec.parent)


@unittest.skipUnless(HAVE_ORACLE, "no pinned PCGen checkout (PCGEN_CORPUS_ROOT)")
class EmptyBook(unittest.TestCase):
    """A book with no record on disk: the corpus license test refuses it, so the check must say so. A book whose
    units all wait for the join is green at lane time and red once the join is done (`--after-join`)."""

    EMPTY, EMPTY_PATH = "blood_of_the_ancients", "pathfinder/paizo/player_companion/blood_of_the_ancients"
    WAITS, WAITS_PATH = "carrion_crown_players_guide", "pathfinder/paizo/adventure_path/carrion_crown/players_guide"

    @classmethod
    def setUpClass(cls):
        cls.tmp = Path(tempfile.mkdtemp(prefix="book_lane_empty_"))
        sha = L.INV.pinned_sha(L.REPO, os.environ.get("PCGEN_REPO_DIR") or os.path.dirname(CORPUS))
        for book, path, kinds in (
                (cls.EMPTY, cls.EMPTY_PATH, {}),
                (cls.WAITS, cls.WAITS_PATH, {"trait": {"pcgen": 1, "held": 0, "excluded": {L.JOIN: [f"{cls.WAITS}:trait:x"]}}})):
            root = cls.tmp / "data/corpus" / book
            root.mkdir(parents=True)
            (root / "LICENSE.json").write_text("{}")
            (root / "book.json").write_text(json.dumps({
                "schema_version": L.SCHEMA_VERSION, "id": book, "pcgen_path": path, "campaign": None, "oracle_sha": sha,
                "license": {"records_processed": 0, "records_redacted": 0}, "kinds": kinds, "needs": [], "todo": [],
                "generated_by": "scripts/book_lane.py"}))

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def check(self, book, *extra):
        return subprocess.run(TOOL + ["check", "--id", book, "--repo", str(self.tmp), *extra], capture_output=True, text=True)

    def test_a_book_with_nothing_to_make_fails_and_names_the_rule(self):
        r = self.check(self.EMPTY)
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertIn("FAIL zero records on disk", r.stderr)

    def test_a_book_whose_units_wait_for_the_join_is_green_until_the_join_is_done(self):
        self.assertEqual(self.check(self.WAITS).returncode, 0, self.check(self.WAITS).stderr)
        r = self.check(self.WAITS, "--after-join")
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertIn("FAIL zero records on disk", r.stderr)


class KindFiles(unittest.TestCase):
    """book.json names, per kind, the files its units come from, with the sub-folder (the join's gap lists read
    them; the inventory carries only the file name)."""

    def test_a_units_file_is_named_with_its_sub_folder(self):
        tmp = Path(tempfile.mkdtemp(prefix="book_lane_files_"))
        self.addCleanup(shutil.rmtree, tmp)
        for rel in ("zz_feats.lst", "support/zz_feats_oa.lst", "_pfs/pfs_zz_equip.lst"):
            (tmp / rel).parent.mkdir(parents=True, exist_ok=True)
            (tmp / rel).write_text("")
        units = [{"kind": "feat", "file": "zz_feats.lst"}, {"kind": "feat", "file": "zz_feats_oa.lst"},
                 {"kind": "feat", "file": "zz_feats.lst"}, {"kind": "equipment", "file": "pfs_zz_equip.lst"}]
        self.assertEqual(L.kind_files(str(tmp), units),
                         {"feat": ["support/zz_feats_oa.lst", "zz_feats.lst"], "equipment": ["_pfs/pfs_zz_equip.lst"]})

    def test_files_prints_the_gap_list_paths_and_leaves_out_a_file_of_another_kind(self):
        tmp = Path(tempfile.mkdtemp(prefix="book_lane_files_"))
        self.addCleanup(shutil.rmtree, tmp)
        root = tmp / "data/corpus/zz_book"
        root.mkdir(parents=True)
        (root / "book.json").write_text(json.dumps({"id": "zz_book", "pcgen_path": "pathfinder/zz/zz_book", "kinds": {
            "feat": {"files": ["support/zz_feats_oa.lst", "zz_abilities_class.lst"]}}}))
        r = subprocess.run(TOOL + ["files", "--id", "zz_book", "--kind", "feat", "--repo", str(tmp)],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(r.stdout.splitlines(), [
            "feat\tpathfinder/zz/zz_book/support/zz_feats_oa.lst",
            "# feat\tpathfinder/zz/zz_book/zz_abilities_class.lst\tnot a feat file: the gap generator reads every "
            "row of a listed file as a feat"])


AP_BOOK, AP_PATH = "carrion_crown_players_guide", "pathfinder/paizo/adventure_path/carrion_crown/players_guide"


@unittest.skipUnless(bool(CORPUS) and (Path(CORPUS) / AP_PATH).is_dir(), "no pinned PCGen checkout (PCGEN_CORPUS_ROOT)")
class TraitLane(unittest.TestCase):
    """The lane makes the trait kind (ingest_generic_kind --kind trait, the way the held books got theirs), also
    for an adventure-path part, whose id is not its folder name; `make` remakes a kind on a lane folder."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = Path(tempfile.mkdtemp(prefix="book_lane_trait_"))
        cls.run_out = subprocess.run(TOOL + ["run", "--id", AP_BOOK, "--pcgen-path", AP_PATH, "--repo", str(cls.tmp)],
                                     capture_output=True, text=True)
        cls.root = cls.tmp / "data/corpus" / AP_BOOK

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def manifest(self):
        return json.loads((self.root / "book.json").read_text())

    def test_run_makes_the_trait_records(self):
        self.assertEqual(self.run_out.returncode, 0, self.run_out.stderr)
        self.assertEqual(len(list((self.root / "trait_generic").glob("*.json"))), 6)
        k = self.manifest()["kinds"]["trait"]
        self.assertEqual((k["held"], k["pcgen"], k["excluded"]), (6, 6, {}))
        self.assertEqual(k["files"], ["ccpg_abilities.lst"])

    def test_then_make_remakes_the_kind_and_keeps_the_registry(self):
        m = self.manifest()
        m["registry"] = {"book_dirs": [{}]}
        (self.root / "book.json").write_text(json.dumps(m))
        shutil.rmtree(self.root / "trait_generic")
        r = subprocess.run(TOOL + ["make", "--id", AP_BOOK, "--kind", "trait", "--repo", str(self.tmp)],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(len(list((self.root / "trait_generic").glob("*.json"))), 6)
        self.assertEqual(self.manifest()["kinds"]["trait"]["held"], 6)
        self.assertEqual(self.manifest()["registry"], {"book_dirs": [{}]})


if __name__ == "__main__":
    unittest.main()
