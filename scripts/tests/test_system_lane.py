"""The lane tool on a game system that is not Pathfinder (system lane 35e): the `.pcc` tag names a file's kind,
a book is one `.pcc` with a stable id, a campaign `.pcc` owns no file, `needs` resolves inside the system, the check
is red on a book without records, a done book is skipped, and the status command lists every `.pcc`.

    python3 -m pytest scripts/tests/test_system_lane.py -q

The tests that read the real `35e` data need the pinned PCGen checkout (`PCGEN_CORPUS_ROOT`) and skip without it.
"""
import hashlib, json, os, shutil, subprocess, sys, tempfile, unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import book_inventory_producer as INV  # noqa: E402
import book_lane as L  # noqa: E402
import system_lane as S  # noqa: E402
import system_lane_status as ST  # noqa: E402

CORPUS = os.environ.get("PCGEN_CORPUS_ROOT", "")
CORE = "35e/wizards_of_the_coast/rsrd/basics/_rsrd_basics.pcc"
HAVE_35E = bool(CORPUS) and (Path(CORPUS) / CORE).is_file()


def scratch_system(tmp: Path) -> Path:
    """A two-book system: a core book, a campaign that lists the core's files from outside, a supplement whose
    feat file is named like nothing, and a homebrew book."""
    core = tmp / "35e/pub_one_press/srd/basics"
    core.mkdir(parents=True)
    (core / "_srd_basics.pcc").write_text(
        "CAMPAIGN:Core Basics\nKEY:Core Key\nGAMEMODE:35e\nPUBNAMESHORT:POP\nISOGL:YES\n"
        "COPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
        "SPELL:core_magic.lst\nKIT:core_kits.lst\nABILITY:core_abilities_class.lst\n")
    (core / "core_magic.lst").write_text("Light\tSCHOOL:Evocation\tCLASSES:Wizard=0\n")
    (core / "core_kits.lst").write_text("STARTPACK:Fighter\n")
    (core / "core_abilities_class.lst").write_text("Bonus Feat\tCATEGORY:Special Ability\tTYPE:ClassFeature\tDESC:x\n")
    camp = tmp / "35e/pub_one_press/srd/campaign"
    camp.mkdir(parents=True)
    (camp / "srd_campaign.pcc").write_text("CAMPAIGN:Core Campaign\nISOGL:YES\nPCC:../basics/_srd_basics.pcc\n"
                                           "SPELL:../basics/core_magic.lst\n")
    sup = tmp / "35e/pub_one_press/supplement_book"
    sup.mkdir(parents=True)
    (sup / "pop_supplement_35e.pcc").write_text(
        "CAMPAIGN:Supplement\nPUBNAMESHORT:POP\nISOGL:YES\nPRECAMPAIGN:1,INCLUDES=Core Key\n"
        "ABILITY:sup_talents.lst\n")
    (sup / "sup_talents.lst").write_text("Power Attack\tCATEGORY:FEAT\tTYPE:General\tDESC:hit hard\n")
    closed = tmp / "35e/closed_house/closed_book"
    closed.mkdir(parents=True)
    (closed / "closed.pcc").write_text("CAMPAIGN:Closed\nISOGL:NO\nSPELL:closed_spells.lst\n")
    (closed / "closed_spells.lst").write_text("Dark\tSCHOOL:Evocation\n")
    home = tmp / "35e/homebrew/mine"
    home.mkdir(parents=True)
    (home / "mine.pcc").write_text("CAMPAIGN:Mine\nISOGL:YES\nSPELL:mine.lst\n")
    (home / "mine.lst").write_text("Mine\tSCHOOL:Evocation\n")
    return tmp


class Classifier(unittest.TestCase):
    """A1: the `.pcc` tag is the truth, the file name a guess."""

    def test_the_tag_names_a_kind_the_file_name_does_not(self):
        self.assertIsNone(INV.file_kind("core_magic.lst"))
        self.assertEqual(INV.kind_from_pcc_tag("SPELL", "core_magic.lst"), "spell")
        self.assertEqual(INV.kind_from_pcc_tag("EQUIPMENT", "rsrd_equip_general.lst"), "equipment")
        self.assertEqual(INV.kind_from_pcc_tag("EQUIPMOD", "x_mods.lst"), "equipment_modifier")
        self.assertEqual(INV.kind_from_pcc_tag("FEAT", "x.lst"), "feat")

    def test_the_name_refines_an_ability_family_tag(self):
        self.assertEqual(INV.kind_from_pcc_tag("ABILITY", "rsrd_abilities_class.lst"), "class_feature")
        self.assertEqual(INV.kind_from_pcc_tag("ABILITY", "rsrd_abilities_race.lst"), "race_trait")
        self.assertEqual(INV.kind_from_pcc_tag("ABILITY", "rsrd_feats.lst"), "feat")
        self.assertEqual(INV.kind_from_pcc_tag("ABILITY", "sup_talents.lst"), "ability")
        self.assertEqual(INV.kind_from_pcc_tag("RACE", "rsrd_races_companion.lst"), "companion")
        self.assertEqual(INV.kind_from_pcc_tag("RACE", "monsters.lst"), "race")
        # a name that says another family never overrides the tag
        self.assertEqual(INV.kind_from_pcc_tag("SPELL", "x_feats.lst"), "spell")

    def test_a_non_object_tag_is_known_and_has_no_kind(self):
        for tag in ("KIT", "WEAPONPROF", "ARMORPROF", "SHIELDPROF", "ABILITYCATEGORY", "COMPANIONMOD",
                    "DATACONTROL", "BIOSET", "STAT", "SIZE", "SAVE", "ALIGNMENT"):
            self.assertIsNone(INV.kind_from_pcc_tag(tag, "x.lst"), tag)
            self.assertIn(tag, INV.NON_OBJECT_TAGS)

    def test_a_pc_race_with_a_cr_is_a_race_in_a_system_book(self):
        # 3.5 races carry CR: (the core seven: `CR:1/2 ... TYPE:Humanoid.PC.Base`); a CR: without a PC type is a monster
        pc = ["Human", "CR:1/2", "TYPE:Humanoid.PC.Base"]
        beast = ["Ogre", "CR:3", "TYPE:Giant"]
        self.assertEqual(INV.refine_kind("race", pc, set(), set(), set(), pc_race_rule=True), "race")
        self.assertEqual(INV.refine_kind("race", beast, set(), set(), set(), pc_race_rule=True), "monster")
        self.assertEqual(INV.refine_kind("race", pc, set(), set(), set()), "monster", "Pathfinder unchanged")

    def test_pathfinder_names_are_unchanged(self):
        self.assertEqual(INV.file_kind("cr_feats.lst"), "feat")
        self.assertEqual(INV.file_kind("cr_abilities_class.lst"), "class_feature")

    @unittest.skipUnless(HAVE_35E, "no pinned PCGen checkout with 35e")
    def test_every_lst_a_35e_pcc_lists_is_named(self):
        unnamed = []
        for pcc in S.system_pccs(CORPUS, "35e"):
            for ref in S.pcc_file_refs(CORPUS, pcc):
                if ref["tag"] not in INV.NON_OBJECT_TAGS and INV.kind_from_pcc_tag(ref["tag"], os.path.basename(ref["path"])) is None:
                    unnamed.append((pcc, ref["tag"], ref["raw"]))
        self.assertEqual(unnamed, [])


class KindsF6(unittest.TestCase):
    """F6: in a system book a class name names a class feature only when it is the whole key part before ` ~ ` or a
    segment of the row's TYPE, not a prefix; `_abilities_racial`, `_racial_abilities`, `_ability_class` files name
    race traits and class features; the `.pcc` tag still wins over the name."""

    def test_a_class_name_must_match_whole(self):
        fields = ["Assassin Vine ~ Blindsight", "CATEGORY:Special Ability", "TYPE:RaceTrait"]
        self.assertEqual(INV.refine_kind("race_trait", fields, set(), {"Assassin"}, {"Assassin"}, pc_race_rule=True),
                         "race_trait")
        self.assertEqual(INV.refine_kind("race_trait", ["Assassin ~ Death Attack", "TYPE:ClassAbility"], set(),
                                         {"Assassin"}, {"Assassin"}, pc_race_rule=True), "class_feature")
        self.assertEqual(INV.refine_kind("race_trait", ["Poison Use", "TYPE:Assassin.Ex"], set(),
                                         {"Assassin"}, {"Assassin"}, pc_race_rule=True), "class_feature")
        # Pathfinder keeps its prefix rule
        self.assertEqual(INV.refine_kind("race_trait", fields, set(), {"Assassin"}, {"Assassin"}), "class_feature")

    def test_more_file_names(self):
        self.assertEqual(INV.kind_from_pcc_tag("ABILITY", "x_abilities_racial.lst"), "race_trait")
        self.assertEqual(INV.kind_from_pcc_tag("ABILITY", "x_racial_abilities.lst"), "race_trait")
        self.assertEqual(INV.kind_from_pcc_tag("ABILITY", "x_ability_class.lst"), "class_feature")
        self.assertEqual(INV.kind_from_pcc_tag("SPELL", "x_ability_class.lst"), "spell")


class BookId(unittest.TestCase):
    """A6: `35e_<short title>`, no publisher name, stable."""

    def test_the_id_rule(self):
        tmp = scratch_system(Path(tempfile.mkdtemp(prefix="system_lane_id_")))
        try:
            self.assertEqual(S.book_id(str(tmp), "35e/pub_one_press/srd/basics/_srd_basics.pcc"), "35e_srd_basics")
            # the publisher's short name (POP), its folder words (pub, one) and the system tag (35e) are dropped
            self.assertEqual(S.book_id(str(tmp), "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc"),
                             "35e_supplement")
            self.assertEqual(S.book_id(str(tmp), "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc"),
                             S.book_id(str(tmp), "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc"))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    @unittest.skipUnless(HAVE_35E, "no pinned PCGen checkout with 35e")
    def test_the_real_ids_are_unique_and_carry_no_publisher(self):
        self.assertEqual(S.book_id(CORPUS, CORE), "35e_rsrd_basics")
        ids = {}
        for pcc in S.system_pccs(CORPUS, "35e"):
            i = S.book_id(CORPUS, pcc)
            self.assertNotIn(i, ids, f"{pcc} and {ids.get(i)}")
            ids[i] = pcc
            pub = pcc.split("/")[1]
            self.assertNotIn(pub, i)
            self.assertTrue(i.startswith("35e_"), i)


class Ownership(unittest.TestCase):
    def test_a_campaign_owns_no_file_and_the_book_owns_its_own(self):
        tmp = scratch_system(Path(tempfile.mkdtemp(prefix="system_lane_own_")))
        try:
            own = S.owned_files(str(tmp), "35e/pub_one_press/srd/basics/_srd_basics.pcc")
            self.assertEqual(sorted((os.path.basename(f["path"]), f["tag"]) for f in own),
                             [("core_abilities_class.lst", "ABILITY"), ("core_kits.lst", "KIT"),
                              ("core_magic.lst", "SPELL")])
            self.assertEqual(S.owned_files(str(tmp), "35e/pub_one_press/srd/campaign/srd_campaign.pcc"), [])
            self.assertEqual(S.pcc_type(str(tmp), "35e/pub_one_press/srd/campaign/srd_campaign.pcc"), "campaign")
            self.assertEqual(S.pcc_type(str(tmp), "35e/pub_one_press/srd/basics/_srd_basics.pcc"), "book")
            self.assertEqual(S.pcc_type(str(tmp), "35e/homebrew/mine/mine.pcc"), "homebrew")
            self.assertFalse(S.is_open(str(tmp), "35e/closed_house/closed_book/closed.pcc"))
            self.assertTrue(S.is_open(str(tmp), "35e/pub_one_press/srd/basics/_srd_basics.pcc"))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class OwnershipFromAParentFolder(unittest.TestCase):
    def test_a_file_no_pcc_sits_above_is_owned_by_the_nearest_pcc_that_lists_it(self):
        # `centaurs/centaurs_35e/x_35e.pcc` lists `../x_races.lst`; no .pcc sits in `centaurs/`
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_parent_"))
        try:
            top = tmp / "35e/pub/guides/centaurs"
            (top / "centaurs_35e").mkdir(parents=True)
            (top / "x_races.lst").write_text("Centaur\tSIZE:L\n")
            (top / "centaurs_35e/x_35e.pcc").write_text("CAMPAIGN:X\nISOGL:YES\nRACE:../x_races.lst\n")
            got = S.owned_files(str(tmp), "35e/pub/guides/centaurs/centaurs_35e/x_35e.pcc")
            self.assertEqual([r["path"] for r in got], ["35e/pub/guides/centaurs/x_races.lst"])
            self.assertEqual(S.pcc_type(str(tmp), "35e/pub/guides/centaurs/centaurs_35e/x_35e.pcc"), "book")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class Needs(unittest.TestCase):
    """A4: `campaign_dirs` walks the system of the book, and a needed campaign resolves to its `.pcc`."""

    def test_a_35e_campaign_resolves(self):
        tmp = scratch_system(Path(tempfile.mkdtemp(prefix="system_lane_needs_")))
        try:
            dirs = L.campaign_dirs(str(tmp), "35e")
            self.assertEqual(dirs["Core Key"], {"35e/pub_one_press/srd/basics/_srd_basics.pcc"})
            got = L.needs(str(tmp), "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc")
            self.assertEqual(got, [{"campaign": "Core Key", "path": "35e/pub_one_press/srd/basics/_srd_basics.pcc",
                                    "status": "lane:35e_srd_basics"}])
            # a PCC: include of PCGen's top-level homebrew folder (or any folder outside the system) is excluded
            sup = tmp / "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc"
            (tmp / "homebrew/conv").mkdir(parents=True)
            (tmp / "homebrew/conv/conv.pcc").write_text("CAMPAIGN:Conv\n")
            sup.write_text(sup.read_text() + "PCC:@/homebrew/conv/conv.pcc\n")
            got = L.needs(str(tmp), "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc")
            self.assertEqual(got[1], {"campaign": "PCC:homebrew/conv/conv.pcc", "path": "homebrew/conv/conv.pcc",
                                      "status": "excluded", "reason": "homebrew: never ingested (a PCGen support include)"})
            todo = L.needs_todo("35e/pub_one_press/supplement_book/pop_supplement_35e.pcc", got, corpus=str(tmp))
            self.assertEqual(todo[0]["where"], "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc")
            self.assertEqual(todo[0]["command"], "grep -n -F 'PCC:@/homebrew/conv/conv.pcc' "
                             "\"$PCGEN_CORPUS_ROOT/35e/pub_one_press/supplement_book/pop_supplement_35e.pcc\"")
            # Pathfinder is walked as before
            self.assertEqual(L.campaign_dirs(str(tmp)), {})
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class SystemCheck(unittest.TestCase):
    """A5: for a system book a green check means records."""

    def manifest(self, held, pcgen, excluded=None):
        return {"kinds": {"spell": {"pcgen": pcgen, "held": held, "excluded": excluded or {}}}}

    def test_zero_records_with_units_in_pcgen_is_red(self):
        errs = L.system_record_errors(self.manifest(0, 3, {L.NOT_WRITTEN: ["a", "b", "c"]}), set())
        self.assertTrue(any("0 records" in e for e in errs), errs)

    def test_a_join_reason_is_red(self):
        errs = L.system_record_errors(self.manifest(1, 2, {L.JOIN: ["b"]}), {("f.lst", 1)})
        self.assertTrue(any("join" in e for e in errs), errs)

    def test_held_must_match_the_records_on_disk(self):
        errs = L.system_record_errors(self.manifest(2, 2), {("f.lst", 1)})
        self.assertTrue(any("on disk" in e for e in errs), errs)
        self.assertEqual(L.system_record_errors(self.manifest(1, 2, {L.NOT_WRITTEN: ["b"]}), {("f.lst", 1)}), [])


class CheckStates(unittest.TestCase):
    """F7: green = every unit written and no todo line; yellow = every unit written or named in a todo line, and at
    least one todo line; red = a unit neither written nor named, 0 records while the source holds rows (a `.MOD`-only
    file counts), or no `book_lane_data` on PATH."""

    def m(self, held, pcgen, excluded=None, todo=(), source_rows=None):
        return {"kinds": {"spell": {"pcgen": pcgen, "held": held, "excluded": excluded or {}}}, "todo": list(todo),
                "rows": {"source_rows": pcgen if source_rows is None else source_rows}}

    def test_green_yellow_red(self):
        one = {("f.lst", 1)}
        self.assertEqual(L.system_state(self.m(1, 1), one, tool="/bin/true")[0], "green")
        todo = [{"what": "spell unit 35e_b:spell:b not written", "where": "f.lst:2", "command": "sed -n 2p f"}]
        self.assertEqual(L.system_state(self.m(1, 2, {L.NOT_WRITTEN: ["35e_b:spell:b"]}, todo), one, tool="/bin/true")[0],
                         "yellow")
        self.assertEqual(L.system_state(self.m(1, 1, todo=[{"what": "x", "where": "y", "command": "z"}]), one,
                                        tool="/bin/true")[0], "yellow")
        state, errs = L.system_state(self.m(1, 2, {L.NOT_WRITTEN: ["35e_b:spell:b"]}), one, tool="/bin/true")
        self.assertEqual(state, "red")
        self.assertTrue(any("35e_b:spell:b" in e for e in errs), errs)

    def test_no_records_while_the_source_holds_rows_is_red(self):
        state, errs = L.system_state(self.m(0, 0, source_rows=4), set(), tool="/bin/true")
        self.assertEqual(state, "red")
        self.assertTrue(any("0 records" in e for e in errs), errs)

    def test_no_tool_is_red(self):
        state, errs = L.system_state(self.m(1, 1), {("f.lst", 1)}, tool=None)
        self.assertEqual(state, "red")
        self.assertTrue(any("book_lane_data" in e for e in errs), errs)

    def test_run_stops_without_the_tool(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f7_"))
        try:
            with self.assertRaises(L.Refused) as cm:
                old = os.environ.get("PATH"), os.environ.get("BOOK_LANE_DATA")
                os.environ["PATH"], os.environ["BOOK_LANE_DATA"] = "/usr/bin:/bin", ""
                try:
                    scratch_run_no_tool(tmp)
                finally:
                    os.environ["PATH"], os.environ["BOOK_LANE_DATA"] = old[0], old[1] or ""
            self.assertIn("book_lane_data", str(cm.exception))
            self.assertFalse((tmp / "repo/data").exists())
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


def scratch_run_no_tool(tmp: Path):
    corpus = tmp / "corpus"
    (corpus / "35e/pub/b").mkdir(parents=True)
    (corpus / "35e/pub/b/b.pcc").write_text("CAMPAIGN:B\nISOGL:YES\nSPELL:b_spells.lst\n")
    (corpus / "35e/pub/b/b_spells.lst").write_text("Light\tSCHOOL:Evocation\n")
    S._OWNERS.clear()
    L.run_system(str(tmp / "repo"), "35e_b", "35e/pub/b/b.pcc", str(corpus), "0" * 40)


class SkipRule(unittest.TestCase):
    """A7: a book with its folder on the branch and a green check is done; `run` on it does nothing."""

    def test_done_needs_the_folder_on_the_branch(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_done_"))
        try:
            subprocess.run(["git", "init", "-q", str(tmp)], check=True)
            self.assertEqual(L.done(str(tmp), "35e_x", check_fn=lambda r, b: []), (False, "folder not on origin/system/35e"))
            (tmp / "data/corpus/35e_x").mkdir(parents=True)
            (tmp / "data/corpus/35e_x/book.json").write_text("{}")
            subprocess.run(["git", "-C", str(tmp), "add", "data"], check=True)
            subprocess.run(["git", "-C", str(tmp), "-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"],
                           check=True)
            # F7: the local index is not enough; the folder must be on origin/system/35e
            self.assertEqual(L.done(str(tmp), "35e_x", check_fn=lambda r, b: []),
                             (False, "folder not on origin/system/35e"))
            subprocess.run(["git", "-C", str(tmp), "update-ref", "refs/remotes/origin/system/35e", "HEAD"], check=True)
            self.assertEqual(L.done(str(tmp), "35e_x", check_fn=lambda r, b: ["bad"]), (False, "check red: bad"))
            self.assertEqual(L.done(str(tmp), "35e_x", check_fn=lambda r, b: []),
                             (True, "folder on origin/system/35e, check green or yellow"))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class SkipOnlySystemBooks(unittest.TestCase):
    """F8: `run` skips a done book only when it is a system book; a Pathfinder or Starfinder book always runs."""

    def test_the_skip_is_for_system_books_only(self):
        calls = []
        saved = L.done, L.run
        L.done = lambda repo, book, check_fn=None: (True, "done")
        L.run = lambda repo, book, rel: calls.append(rel) or {"kinds": {}, "needs": [], "todo": []}
        try:
            for rel in ("pathfinder/paizo/roleplaying_game/core_rulebook", "starfinder/paizo/core_rulebook"):
                self.assertEqual(L.main(["run", "--id", "x", "--pcgen-path", rel]), 0)
            self.assertEqual(L.main(["run", "--id", "35e_x", "--pcgen-path", "35e/pub/x/x.pcc"]), 0)
        finally:
            L.done, L.run = saved
        self.assertEqual(calls, ["pathfinder/paizo/roleplaying_game/core_rulebook", "starfinder/paizo/core_rulebook"])


class Status(unittest.TestCase):
    """A8, A9: one row per `.pcc`, the totals, and the work list grouped by publisher sub-folder."""

    def test_rows_totals_and_todo(self):
        tmp = scratch_system(Path(tempfile.mkdtemp(prefix="system_lane_status_")))
        repo = tmp / "repo"
        try:
            subprocess.run(["git", "init", "-q", str(repo)], check=True)
            rows = ST.rows(str(tmp), str(repo), "35e", check_fn=lambda r, b: [])
            by = {r["path"]: r for r in rows}
            self.assertEqual(len(rows), 5)
            self.assertEqual(by["35e/pub_one_press/srd/campaign/srd_campaign.pcc"]["type"], "campaign")
            self.assertEqual(by["35e/homebrew/mine/mine.pcc"]["type"], "homebrew")
            self.assertEqual(by["35e/closed_house/closed_book/closed.pcc"]["open"], "no")
            core = by["35e/pub_one_press/srd/basics/_srd_basics.pcc"]
            self.assertEqual((core["id"], core["open"], core["on_branch"], core["records"], core["check"]),
                             ("35e_srd_basics", "yes", "no", 0, "none"))
            todo = ST.todo_lines(rows)
            self.assertEqual(todo, ["# pub_one_press",
                                    "35e_srd_basics\t35e/pub_one_press/srd/basics/_srd_basics.pcc",
                                    "35e_supplement\t35e/pub_one_press/supplement_book/pop_supplement_35e.pcc"])
            text = ST.render("35e", rows)
            self.assertIn("| 35e_srd_basics | 35e/pub_one_press/srd/basics/_srd_basics.pcc | book | 35e | yes | no | 0 | none | - |",
                          text)
            self.assertIn("books 3", ST.totals(rows))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class StatusHidesFlaggedNames(unittest.TestCase):
    """Fix lane 7 G4: the files the status command writes (`<S>-status.md`, `<S>-private-repo.tsv`) hold no name the
    data flags (`NAMEISPI:YES`, by the rule of `test_system_lane_no_protected_names.py`): each such name in a cell
    (a PCGen path, a book id, a reason) is the marker `[redacted PI <first 8 hex of the SHA-256 of the name as
    written>]`, so the row stays findable. The work list (`--todo`, printed, not kept) is not changed."""

    def corpus(self, tmp: Path) -> Path:
        scratch_system(tmp)
        book = tmp / "35e/zandrel_house/zandrel_chronicle"
        book.mkdir(parents=True)
        (book / "zandrel.pcc").write_text("CAMPAIGN:Chronicle\nISOGL:YES\nISLICENSED:YES\nFEAT:zandrel_feats.lst\n")
        (book / "zandrel_feats.lst").write_text("Zandrel\tNAMEISPI:YES\tTYPE:General\nPlain Feat\tTYPE:General\n")
        return tmp

    def test_hide_names(self):
        tag = "[redacted PI " + hashlib.sha256(b"zandrel").hexdigest()[:8] + "]"
        self.assertEqual(ST.hide_names("35e/zandrel_house/x.pcc", set(), {"Zandrel"}), f"35e/{tag}_house/x.pcc")
        self.assertEqual(ST.hide_names("a zandrelish word", set(), {"Zandrel"}), "a zandrelish word")
        cased = "[redacted PI " + hashlib.sha256(b"Mirewood").hexdigest()[:8] + "]"
        self.assertEqual(ST.hide_names("Mirewood and mirewood", {"Mirewood"}, set()), f"{cased} and mirewood")
        two = "[redacted PI " + hashlib.sha256(b"quell_moor").hexdigest()[:8] + "]"
        self.assertEqual(ST.hide_names("pub/quell_moor/b.pcc", set(), {"Quell Moor"}), f"pub/{two}/b.pcc")

    def test_the_written_files_hold_no_flagged_name(self):
        tmp = self.corpus(Path(tempfile.mkdtemp(prefix="system_lane_g4_")))
        repo = tmp / "repo"
        old = os.environ.get("PCGEN_CORPUS_ROOT")
        os.environ["PCGEN_CORPUS_ROOT"] = str(tmp)
        try:
            subprocess.run(["git", "init", "-q", str(repo)], check=True)
            self.assertEqual(ST.main(["35e", "--repo", str(repo)]), 0)
            d = Path(L.holds_file(str(repo), "35e")).parent
            tag = "[redacted PI " + hashlib.sha256(b"zandrel").hexdigest()[:8] + "]"
            for f in ("35e-status.md", "35e-private-repo.tsv"):
                text = (d / f).read_text()
                self.assertNotIn("zandrel", text.lower(), f)
                self.assertIn(f"35e/{tag}_house/{tag}_chronicle/{tag}.pcc", text, f)
            self.assertIn("35e/pub_one_press/srd/basics/_srd_basics.pcc", (d / "35e-status.md").read_text())
        finally:
            if old is None:
                os.environ.pop("PCGEN_CORPUS_ROOT", None)
            else:
                os.environ["PCGEN_CORPUS_ROOT"] = old
            shutil.rmtree(tmp, ignore_errors=True)


class StatusPiReview(unittest.TestCase):
    """F2: the status table shows `pi_review` (needed when a LICENSE: line of the .pcc claims names)."""

    def test_pi_review_column(self):
        tmp = scratch_system(Path(tempfile.mkdtemp(prefix="system_lane_pirev_")))
        repo = tmp / "repo"
        try:
            (tmp / "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc").write_text(
                "CAMPAIGN:Supplement\nPUBNAMESHORT:POP\nISOGL:YES\nLICENSE:All Feat Names are Copyright POP.\n"
                "PRECAMPAIGN:1,INCLUDES=Core Key\nABILITY:sup_talents.lst\n")
            S._OWNERS.clear()
            subprocess.run(["git", "init", "-q", str(repo)], check=True)
            by = {r["id"]: r for r in ST.rows(str(tmp), str(repo), "35e", check_fn=lambda r, b: [])}
            self.assertEqual(by["35e_supplement"]["pi_review"], "needed")
            self.assertEqual(by["35e_srd_basics"]["pi_review"], "not needed")
            self.assertIn("pi_review", ST.render("35e", list(by.values())))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class StatusStates(unittest.TestCase):
    """F7: the status table shows green/yellow/red, the count of units not written, and a book is done (left out of
    --todo) when its check is green or yellow and its folder is on origin/system/35e."""

    def test_states_and_counts(self):
        tmp = scratch_system(Path(tempfile.mkdtemp(prefix="system_lane_states_")))
        repo = tmp / "repo"
        try:
            S._OWNERS.clear()
            subprocess.run(["git", "init", "-q", str(repo)], check=True)
            folder = repo / "data/pcgen-systems/35e/corpus/35e_srd_basics"  # combine lane C3
            folder.mkdir(parents=True)
            (folder / "book.json").write_text(json.dumps({"kinds": {"spell": {"pcgen": 3, "held": 1, "excluded": {}}}}))
            subprocess.run(["git", "-C", str(repo), "add", "data"], check=True)
            subprocess.run(["git", "-C", str(repo), "-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"],
                           check=True)
            rows = ST.rows(str(tmp), str(repo), "35e", state_fn=lambda r, b: ("yellow", []))
            core = {r["id"]: r for r in rows}["35e_srd_basics"]
            self.assertEqual((core["check"], core["not_written"], core["on_branch"]), ("yellow", 2, "no"))
            self.assertIn("35e_srd_basics\t", "\n".join(ST.todo_lines(rows)))  # not on origin: not done
            subprocess.run(["git", "-C", str(repo), "update-ref", "refs/remotes/origin/system/35e", "HEAD"], check=True)
            rows = ST.rows(str(tmp), str(repo), "35e", state_fn=lambda r, b: ("yellow", []))
            self.assertNotIn("35e_srd_basics\t", "\n".join(ST.todo_lines(rows)))
            rows = ST.rows(str(tmp), str(repo), "35e", state_fn=lambda r, b: ("red", ["x"]))
            self.assertIn("35e_srd_basics\t", "\n".join(ST.todo_lines(rows)))
            self.assertIn("check red 1", ST.totals(rows))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class OtherGameMode(unittest.TestCase):
    """F9: a book under `35e/` whose `GAMEMODE:` does not list 35e is marked `other game mode` and left out of --todo;
    no `GAMEMODE:` line keeps it in the lane."""

    def test_other_game_mode(self):
        tmp = scratch_system(Path(tempfile.mkdtemp(prefix="system_lane_gm_")))
        repo = tmp / "repo"
        try:
            (tmp / "35e/pub_one_press/supplement_book/pop_supplement_35e.pcc").write_text(
                "CAMPAIGN:Supplement\nGAMEMODE:Pathfinder\nPUBNAMESHORT:POP\nISOGL:YES\nABILITY:sup_talents.lst\n")
            S._OWNERS.clear()
            subprocess.run(["git", "init", "-q", str(repo)], check=True)
            rows = ST.rows(str(tmp), str(repo), "35e", check_fn=lambda r, b: [])
            by = {r["id"]: r for r in rows}
            self.assertEqual(by["35e_supplement"]["type"], "other game mode")
            self.assertEqual(by["35e_supplement"]["game_mode"], "Pathfinder")
            self.assertTrue(S.in_game_mode(str(tmp), "35e/pub_one_press/srd/basics/_srd_basics.pcc"))
            todo = "\n".join(ST.todo_lines(rows))
            self.assertNotIn("35e_supplement", todo)
            self.assertIn("35e_srd_basics", todo)
            self.assertIn("other game mode 1", ST.totals(rows))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class NamePiRaceTrait(unittest.TestCase):
    """A race-trait row whose name is Product Identity is written under a Codex-made name (decisions §24), not
    dropped: `ingest_race_trait_generic` skips it, so the lane hands the rest to `ingest_generic_kind`."""

    def test_a_name_pi_race_trait_is_written_renamed(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_pi_"))
        try:
            book_dir = tmp / "corpus/35e/pub/book"
            book_dir.mkdir(parents=True)
            row = "Secret Patron Guides Me\tKEY:Secret Patron Guides Me\tCATEGORY:Special Ability\tTYPE:RaceTrait\tNAMEISPI:YES\tDESC:+1 luck"
            (book_dir / "b_abilities_race.lst").write_text(row + "\n")
            units = [{"id": "35e_b:race_trait:secret_patron_guides_me", "kind": "race_trait", "name": "Secret Patron Guides Me",
                      "key": "Secret Patron Guides Me", "file": "b_abilities_race.lst", "line": 1}]
            repo = tmp / "repo"
            root = repo / "data/corpus/35e_b"
            root.mkdir(parents=True)
            old = os.environ.get("BOOK_LANE_DATA"), os.environ.get("PATH")
            os.environ["BOOK_LANE_DATA"], os.environ["PATH"] = "", "/usr/bin:/bin"
            try:
                L.make_records(str(repo), str(tmp / "corpus"), "35e_b", "35e/pub/book/b.pcc", units, str(root),
                               by_base={"b_abilities_race.lst": str(book_dir / "b_abilities_race.lst")})
            finally:
                os.environ["BOOK_LANE_DATA"], os.environ["PATH"] = old[0] or "", old[1]
            recs = list((root / "race_trait_generic").glob("*.json"))
            self.assertEqual(len(recs), 1)
            text = recs[0].read_text()
            rec = json.loads(text)
            self.assertTrue(rec["codex_generated_name"])
            self.assertNotIn("Secret Patron", text)
            self.assertEqual(rec["source"]["line"], 1)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class OwnNameScrubbedAfterTheWriters(unittest.TestCase):
    """F1: after the real writers ran, a deity renamed for `NAMEISPI:YES` (the simple ingest) and a race trait (the
    generic ingest) hold their printed name nowhere: not in `description`, not in a token."""

    def test_the_run_scrubs_the_own_name_of_every_writer(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f1_"))
        try:
            book_dir = tmp / "corpus/35e/pub/book"
            book_dir.mkdir(parents=True)
            (book_dir / "b_deities.lst").write_text(
                "Vorlak\tNAMEISPI:YES\tDESC:Keeper of the Ashen Hall\tPREMULT:1,[!PRECLASS:1,Cleric=1],[PRESUBCLASS:1,Vorlak]\n")
            (book_dir / "b_abilities_race.lst").write_text(
                "Quessar's Discourse\tNAMEISPI:YES\tCATEGORY:Special Ability\tTYPE:RaceTrait\t"
                "DESC:Quessar's Discourse (Sp/BL1) speaks\n")
            units = [{"id": "35e_b:deity:vorlak", "kind": "deity", "name": "Vorlak", "key": "Vorlak",
                      "file": "b_deities.lst", "line": 1},
                     {"id": "35e_b:race_trait:quessar_s_discourse", "kind": "race_trait", "name": "Quessar's Discourse",
                      "key": "Quessar's Discourse", "file": "b_abilities_race.lst", "line": 1}]
            repo = tmp / "repo"
            root = repo / "data/corpus/35e_b"
            root.mkdir(parents=True)
            L.make_records(str(repo), str(tmp / "corpus"), "35e_b", "35e/pub/book/b.pcc", units, str(root),
                           by_base={"b_deities.lst": str(book_dir / "b_deities.lst"),
                                    "b_abilities_race.lst": str(book_dir / "b_abilities_race.lst")},
                           tool="/bin/true")
            recs = sorted(root.rglob("*.json"))
            self.assertEqual(len(recs), 2, recs)
            for p in recs:
                text = p.read_text()
                self.assertNotIn("Vorlak", text, p)
                self.assertNotIn("Quessar", text, p)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


def scratch_run(tmp: Path, book_rel: str, files: dict, pcc_text: str, extra=None):
    """Run `run_system` on a scratch system (one book, plus `extra` {rel path: text}) into `tmp/repo`; the Rust
    helper is replaced by `/bin/true` (it has nothing to type in a scratch book)."""
    corpus = tmp / "corpus"
    for rel, text in {**(extra or {}), **{os.path.join(os.path.dirname(book_rel), f): t for f, t in files.items()},
                      book_rel: pcc_text}.items():
        (corpus / rel).parent.mkdir(parents=True, exist_ok=True)
        (corpus / rel).write_text(text)
    S._OWNERS.clear()
    repo = tmp / "repo"
    bid = S.book_id(str(corpus), book_rel)
    old = os.environ.get("PCGEN_CORPUS_ROOT")
    os.environ["PCGEN_CORPUS_ROOT"] = str(corpus)  # the writers resolve source paths from it
    try:
        m = L.run_system(str(repo), bid, book_rel, str(corpus), "0" * 40, tool="/bin/true")
    finally:
        if old is None:
            os.environ.pop("PCGEN_CORPUS_ROOT", None)
        else:
            os.environ["PCGEN_CORPUS_ROOT"] = old
    return m, Path(S.book_root(str(repo), bid))  # combine lane C3: data/pcgen-systems/<S>/corpus/<id>


class BookPiList(unittest.TestCase):
    """F2: a run redacts every name the book (and a book it needs) marks NAMEISPI:YES in every record, in record file
    names and in book.json; a LICENSE: line that claims names gives a todo line and `pi_review: needed`."""

    def test_the_run_redacts_the_book_list_everywhere(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f2_"))
        try:
            core = {"35e/pub/core/core.pcc": "CAMPAIGN:Core\nKEY:Core\nISOGL:YES\nDEITY:core_deities.lst\n",
                    "35e/pub/core/core_deities.lst": "OldOne\tNAMEISPI:YES\tDESC:old\n"}
            m, root = scratch_run(tmp, "35e/pub/setting/setting.pcc", {
                "setting_spells.lst": "Zandrel Gift\tNAMEISPI:YES\tSCHOOL:Evocation\tDESC:a gift\n"
                                      "Wild Empathy (Zandrel)\tSCHOOL:Evocation\tDESC:as the Zandrel do, and the OldOne\n",
                "setting_races.lst": "Zandrel\tNAMEISPI:YES\tTYPE:Humanoid\tSIZE:M\n"
                                     "Setting\tNAMEISPI:YES\tTYPE:Humanoid\tSIZE:S\n"},
                "CAMPAIGN:Setting\nISOGL:YES\nPRECAMPAIGN:1,INCLUDES=Core\n"
                "LICENSE:All Deity Names and Spell Names are Copyright Some House.\n"
                "COPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
                "COPYRIGHT:Sands of Zandrel, Copyright 2001, Some House\n"
                "SPELL:setting_spells.lst\nRACE:setting_races.lst\n", extra=core)
            texts = {str(p.relative_to(root)): p.read_text() for p in root.rglob("*.json")}
            self.assertEqual(sum(1 for p in texts if p not in ("book.json", "LICENSE.json")), 4, sorted(texts))
            for p, t in texts.items():
                self.assertNotIn("zandrel", p.lower())
                for w in ("Zandrel", "OldOne"):
                    self.assertIsNone(__import__("re").search(rf"\b{w}\b", t), (p, w))
            self.assertEqual(m["license"]["pi_review"], "needed")
            self.assertTrue(any("LICENSE" in t["what"] for t in m["todo"]), m["todo"])
            self.assertEqual(m["license"]["section_15_lines_redacted"], [2])
            self.assertEqual(m["id"], "35e_setting")
            self.assertTrue(any("Section 15" in t["what"] for t in m["todo"]), m["todo"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class GluedFlaggedNames(unittest.TestCase):
    """Fix lane 5 F2 (R2): a flagged name glued into a variable name or another formula token (`<name>SR`,
    `Val<name>`) is hidden too. A flagged name of 4 letters or more inside a longer word of a token value (a prose
    token, `DESC:`, `SAB:`, ..., and the record's name, key and description: only its formula part, after the first
    `|`) is replaced when the word is a formula word (a variable the book defines, or a compound word: a capital after
    a small letter, or letters and digits), the whole word, by one neutral key per word (`system_records.glued_key`), the same in every
    record, so `DEFINE:` and `BONUS:VAR|` still agree; a flagged name of 3 letters only when the word is a variable
    the book defines (`DEFINE:`). The gate counts a glued hit."""

    FILES = {
        "g_deities.lst": "Zorbak\tNAMEISPI:YES\tDESC:a god\nQel\tNAMEISPI:YES\tDESC:a city\n"
                         "Ademi\tNAMEISPI:YES\tDESC:a saint\n",
        "g_abilities.lst": "Resist Doom\tCATEGORY:Special Ability\tDEFINE:ZorbakSR|0\tDEFINE:QelRank|1\t"
                           "SAB:Resist (Su) [SR: %]|ZorbakSR\tDESC:Equivalent to a QelTown guard\n",
        "g_feats.lst": "Bane\tCATEGORY:FEAT\tTYPE:General\tBONUS:VAR|ZorbakSR|10+CL\tBONUS:VAR|QelRank|1\t"
                       "PREVARGT:QelTown,1\tPREFEAT:1,Academic Focus\tBONUS:VAR|ZorbakianRank|1\n",
    }
    PCC = ("CAMPAIGN:G\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
           "DEITY:g_deities.lst\nABILITY:g_abilities.lst\nFEAT:g_feats.lst\n")

    def test_the_run_hides_glued_names_with_one_key(self):
        import re as _re
        import system_records as SR
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f2g_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/g/g.pcc", self.FILES, self.PCC)
            text = "\n".join(p.read_text() for p in root.rglob("*.json"))
            self.assertNotIn("ZorbakSR", text)
            self.assertNotIn("QelRank", text)
            key_sr, key_rank = SR.glued_key("ZorbakSR"), SR.glued_key("QelRank")
            self.assertNotEqual(key_sr, key_rank)
            self.assertIsNone(_re.search("(?i)zorbak|qel", key_sr + key_rank))
            self.assertIn(f'"value": "{key_sr}|0"', text)  # the DEFINE
            self.assertIn(f"VAR|{key_sr}|10+CL", text)
            self.assertIn(f"VAR|{key_rank}|1", text)
            self.assertIn(f"]|{key_sr}", text)  # the formula part of SAB
            # 3 letters, not a variable of the book: kept; prose words are kept
            self.assertIn("QelTown", text)
            self.assertIn("Equivalent", text)
            # an ordinary word that holds a flagged name is no formula word: kept; a compound word (an inner capital
            # or a digit) is one
            self.assertIn("Academic Focus", text)
            self.assertNotIn("ZorbakianRank", text)
            self.assertEqual(L.pi_gate(str(root), str(tmp / "corpus"), "35e/pub/g/g.pcc"), [])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_the_gate_counts_a_glued_hit(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f2h_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/g/g.pcc", self.FILES, self.PCC)
            feat = next(p for p in root.rglob("bane*.json"))
            rec = json.loads(feat.read_text())
            rec["data"]["raw_tokens"].append({"key": "BONUS", "value": "VAR|ZorbakSR|1"})
            rec["data"]["raw_tokens"].append({"key": "BONUS", "value": "VAR|QelRank|1"})
            feat.write_text(json.dumps(rec))
            hits = L.pi_gate(str(root), str(tmp / "corpus"), "35e/pub/g/g.pcc")
            self.assertEqual(len([h for h in hits if "glued" in h]), 2, hits)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class OwnNameOnlyInItsTokens(unittest.TestCase):
    """Fix lane 5 F3 (R2): in a record whose own name is flagged, a token that holds the name keeps its text: only the
    name is replaced (the marker; inside a formula word the word's `glued_key`), never the whole token. A `DESC` is
    hidden whole only when the row says `DESCISPI:YES`."""

    def test_only_the_name_goes(self):
        import system_records as SR
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f3_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/w/w.pcc", {
                "w_spells.lst": "Zorvan's Warding Armor\tNAMEISPI:YES\tSCHOOL:Abjuration\tCLASSES:Mana=1\t"
                                "DESC:A field surrounds the subject of a Zorvan's Warding Armor spell, +4 to AC.\t"
                                "BONUS:VAR|ZorvansWardingArmorLVL|1\tFACT:MANA|1\n"
                                "Zorvan's Hidden Rite\tNAMEISPI:YES\tDESCISPI:YES\tSCHOOL:Abjuration\t"
                                "DESC:a secret rite\n"},
                "CAMPAIGN:W\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
                "SPELL:w_spells.lst\n")
            recs = {json.loads(p.read_text())["source"]["line"]: json.loads(p.read_text())
                    for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            one = recs[1]
            tok = {t["key"]: t["value"] for t in one["data"]["raw_tokens"]}
            self.assertEqual(tok["DESC"], f"A field surrounds the subject of a {L.MARKER} spell, +4 to AC.")
            self.assertEqual(one["data"]["description"], tok["DESC"])
            self.assertEqual(tok["BONUS"], f"VAR|{SR.glued_key('ZorvansWardingArmorLVL')}|1")
            self.assertEqual(tok["FACT"], "MANA|1")
            two = recs[2]
            self.assertEqual({t["key"]: t["value"] for t in two["data"]["raw_tokens"]}["DESC"], L.MARKER)
            self.assertEqual(two["data"]["description"], L.MARKER)
            self.assertNotIn("Zorvan", "".join(p.read_text() for p in root.rglob("*.json")))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class PluralOfFlaggedName(unittest.TestCase):
    """Fix lane 6 G1 (R2): a flagged name of 3 letters or more with a plural or possessive ending (`s`, `es`, `'s`,
    `s'`) as a whole word is hidden too, in the record's name, key, file name and every text token, and the gate
    counts it. A shorter flagged name is matched only as written."""

    FILES = {
        "p_languages.lst": "Zorbak\tNAMEISPI:YES\tTYPE:Spoken\nQel\tNAMEISPI:YES\tTYPE:Spoken\n"
                           "Ka\tNAMEISPI:YES\tTYPE:Spoken\n",
        "p_spells.lst": "Detect Zorbaks\tSCHOOL:Divination\tCLASSES:Mana=1\t"
                        "DESC:You sense the Zorbak's aura, the Zorbaks' camps and the Qeles nearby.\n",
        "p_templates.lst": "Brotherhood\tVISIBLE:EXPORT\tSAB:Bonus to damage vs Qels and Kas\n",
    }
    PCC = ("CAMPAIGN:P\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
           "LANGUAGE:p_languages.lst\nSPELL:p_spells.lst\nTEMPLATE:p_templates.lst\n")

    def test_the_plural_and_the_possessive_are_hidden(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g1_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/p/p.pcc", self.FILES, self.PCC)
            paths = [p for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")]
            text = "\n".join(p.read_text() for p in paths)
            for word in ("Zorbaks", "Zorbak's", "Qels", "Qeles"):
                self.assertNotIn(word, text)
            self.assertFalse([p for p in paths if "zorbak" in p.name.lower()], paths)
            self.assertIn("Kas", text)  # a flagged name of 2 letters: only as written
            spell = next(json.loads(p.read_text()) for p in paths if json.loads(p.read_text())["source"]["line"] == 1
                         and "spell" in str(p.parent))
            self.assertEqual(spell["data"]["name"], f"Detect {L.MARKER}")
            self.assertEqual(spell["source"]["record_key"], f"Detect {L.MARKER}")
            self.assertEqual(L.pi_gate(str(root), str(tmp / "corpus"), "35e/pub/p/p.pcc"), [])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_the_gate_counts_a_plural(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g1b_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/p/p.pcc", self.FILES, self.PCC)
            tpl = next(p for p in root.rglob("brotherhood*.json"))
            rec = json.loads(tpl.read_text())
            rec["data"]["raw_tokens"].append({"key": "SAB", "value": "vs Qels"})
            tpl.write_text(json.dumps(rec))
            (tpl.parent / "detect_zorbaks.json").write_text(json.dumps({"data": {}, "source": {}}))
            hits = L.pi_gate(str(root), str(tmp / "corpus"), "35e/pub/p/p.pcc")
            self.assertEqual(len(hits), 2, hits)  # the token and the file name
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class ModMerged(unittest.TestCase):
    """F3: a `.MOD` row of the same book is merged into the record it changes (not dropped); a `.MOD` of a row
    refused for no classifying token is no unit of its own (the refused row still declares its key)."""

    def test_the_mod_is_merged_and_a_refused_row_declares_its_key(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f3_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_spells.lst": "Fireball\tSCHOOL:Evocation\tCLASSES:Wizard=3\tDESC:short.|!PRERULE:1,DisplayFullSpell\n"
                                "Magic Vestment (Armor)\tTEMPDESC:armor\n"
                                "Magic Vestment (Armor).MOD\tTEMPBONUS:EQ|Armor|COMBAT|AC|1\n"
                                "Fireball.MOD\tDESC:A fireball spell is an explosion of flame.|PRERULE:1,DisplayFullSpell\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:b_spells.lst\n")
            recs = {json.loads(p.read_text())["source"]["line"]: json.loads(p.read_text())
                    for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            self.assertNotIn(3, recs)  # the .MOD of the refused row is no record of its own
            fb = recs[1]
            self.assertTrue(any(t["value"].startswith("A fireball spell is an explosion")
                                for t in fb["data"]["effective_tokens"]))
            self.assertEqual(fb["data"]["description"], "short.")
            # F5: the refused row is a unit now, so its .MOD is merged into it as well
            self.assertEqual(m["rows"]["mod_rows_merged"], 2)
            self.assertIn({"key": "TEMPBONUS", "value": "EQ|Armor|COMBAT|AC|1"}, recs[2]["data"]["effective_tokens"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class InternalMod(unittest.TestCase):
    """F3/F5: a `CATEGORY=Internal|X.MOD` row is a `.MOD` row (merged into X's record), not an Internal row."""

    def test_an_internal_mod_is_merged(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_imod_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_abilities_race.lst": "Creature Type\tCATEGORY:Internal\tTYPE:Base\n"
                                        "CATEGORY=Internal|Creature Type.MOD\tABILITY:Special Ability|AUTOMATIC|Dragon Traits\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nABILITY:b_abilities_race.lst\n")
            recs = [json.loads(p.read_text()) for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")]
            self.assertEqual([r["source"]["line"] for r in recs], [1])
            self.assertEqual([x["line"] for x in recs[0]["data"]["mods"]], [2])
            self.assertEqual(m["rows"]["mod_rows_merged"], 1)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class CopyBaseInTheSystem(unittest.TestCase):
    """F4, H2: a `.COPY=` base that is neither in the book nor in a book it names is taken from the open SRD books
    (PCGen loads them through a `PRECAMPAIGN:...BOOKTYPE=Core Rules` need); a base found nowhere is a todo line,
    never a silent copy without its base."""

    def test_the_base_comes_from_the_system_or_is_a_todo(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_copybase_"))
        try:
            # H2: the base of last resort is an SRD book (`system_lane.SYSTEMS["35e"]["core"]`), not any book
            core = {"35e/wizards_of_the_coast/rsrd/core/core.pcc": "CAMPAIGN:Core\nISOGL:YES\n"
                                                                   "COPYRIGHT:Open Game License v 1.0a\nEQUIPMENT:core_equip.lst\n",
                    "35e/wizards_of_the_coast/rsrd/core/core_equip.lst": "Dagger\tTYPE:Weapon.Melee\tCOST:2\tDAMAGE:1d4\n"}
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_equip.lst": "Dagger.COPY=Bayonet\tCOST:5\nNothing Here.COPY=Ghost Blade\tCOST:1\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nPRECAMPAIGN:1,BOOKTYPE=Core Rules\n"
                "EQUIPMENT:b_equip.lst\n", extra=core)
            recs = {json.loads(p.read_text())["data"]["name"]: json.loads(p.read_text())["data"]
                    for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            self.assertEqual(recs["Bayonet"]["copy_of"]["path"], "35e/wizards_of_the_coast/rsrd/core/core_equip.lst")
            self.assertIn({"key": "DAMAGE", "value": "1d4"}, recs["Bayonet"]["effective_tokens"])
            self.assertIn({"key": "COST", "value": "5"}, recs["Bayonet"]["effective_tokens"])
            self.assertIsNone(recs["Ghost Blade"]["copy_of"]["path"])
            self.assertTrue(any("Ghost Blade" in t["what"] or "Nothing Here" in t["what"] for t in m["todo"]), m["todo"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class SimpleKindLeftovers(unittest.TestCase):
    """Trial: a row with a name and no token is a PCGen object (a unit, its `.MOD` merged into it); H4: a `.MOD` row
    of a key no own row declares is a `<kind>_mod/` record (it was a rescued unit in `<kind>_generic/`)."""

    def test_name_only_rows_and_refused_simple_units_are_written(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_left_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_skills.lst": "Craft (Sculpture).MOD\tBONUS:SKILL|Craft (Scrimshaw)|2\n"
                                "Computer Use.MOD\tTYPE:AdeptChoice.NormalSkill\n"
                                "Craft (Sculpture)\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSKILL:b_skills.lst\n")
            self.assertEqual(m["kinds"]["skill"]["pcgen"], m["kinds"]["skill"]["held"], m["kinds"])
            recs = {json.loads(p.read_text())["source"]["line"]: (p.parent.name, json.loads(p.read_text()))
                    for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            self.assertEqual(sorted(recs), [2, 3])
            # H4: a `.MOD` of a key no own row declares is a `<kind>_mod/` record, never an ordinary record
            self.assertEqual(recs[2][0], "skill_mod")
            self.assertEqual(recs[2][1]["data"]["mod_of"]["key"], "Computer Use")
            self.assertEqual([x["line"] for x in recs[3][1]["data"]["mods"]], [1])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class RunAgainRewrites(unittest.TestCase):
    """A system `run` writes the book's records from scratch: a record left from an earlier run (a kind that moved,
    a name that changed) does not stay; LICENSE.json (a reviewed file) is kept."""

    def test_a_stale_record_is_gone_after_a_run(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_again_"))
        try:
            files = {"b_spells.lst": "Light\tSCHOOL:Evocation\n"}
            pcc = "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:b_spells.lst\n"
            _m, root = scratch_run(tmp, "35e/pub/b/b.pcc", files, pcc)
            stale = root / "class_feature_generic/old.json"
            stale.parent.mkdir(parents=True)
            stale.write_text(json.dumps({"source": {"path": "35e/pub/b/b_spells.lst", "line": 1}, "license": "OGL"}))
            lic = json.loads((root / "LICENSE.json").read_text())
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", files, pcc)
            self.assertFalse(stale.exists())
            self.assertFalse(stale.parent.exists())
            self.assertEqual(json.loads((root / "LICENSE.json").read_text())["classified_at"], lic["classified_at"])
            self.assertEqual(m["kinds"]["spell"]["held"], 1)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class LongRecordNames(unittest.TestCase):
    """Fix lane 7 G3: a record file of a system book is named so that its whole repo-relative path is at most
    `book_lane.MAX_REPO_PATH` (200) characters: a longer name is cut and ends in `_` plus the first 10 hex of the
    SHA-256 of the full name, so it stays unique in its folder; every name that fits is left as it is. (Windows allows
    259 characters with the runner's folder prefix.)"""

    def test_the_cap(self):
        self.assertEqual(L.MAX_REPO_PATH, 200)
        folder = "data/pcgen-systems/3e/corpus/3e_b/ability"
        short = f"{folder}/light.json"
        self.assertEqual(L.capped_record_path(short), short)
        fits = f"{folder}/" + "a" * (200 - len(folder) - 1 - 5) + ".json"
        self.assertEqual(len(fits), 200)
        self.assertEqual(L.capped_record_path(fits), fits)
        for tail in ("b", "c"):
            full = "a" * 300 + tail + ".json"
            got = L.capped_record_path(f"{folder}/{full}")
            self.assertEqual(len(got), 200)
            self.assertTrue(got.startswith(f"{folder}/aaaa"))
            self.assertTrue(got.endswith("_" + hashlib.sha256(full.encode()).hexdigest()[:10] + ".json"), got)
        self.assertNotEqual(L.capped_record_path(f"{folder}/{'a' * 300}b.json"),
                            L.capped_record_path(f"{folder}/{'a' * 300}c.json"))

    def test_a_run_writes_capped_names_and_keeps_the_short_ones(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_long_"))
        try:
            long_a = "Ward " + "of the very long name " * 8 + "one"
            long_b = "Ward " + "of the very long name " * 8 + "two"
            files = {"b_spells.lst": f"Light\tSCHOOL:Evocation\n{long_a}\tSCHOOL:Evocation\n"
                                     f"{long_b}\tSCHOOL:Evocation\n"}
            pcc = "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:b_spells.lst\n"
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", files, pcc)
            repo = tmp / "repo"
            paths = sorted(p.relative_to(repo).as_posix() for p in root.rglob("*.json"))
            self.assertEqual([p for p in paths if len(p) > L.MAX_REPO_PATH], [])
            names = [p.rsplit("/", 1)[1] for p in paths if "/spell" in p]
            self.assertIn("light.json", names)
            self.assertEqual(len(names), 3, names)
            self.assertEqual(m["kinds"]["spell"]["held"], 3)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class InternalTwinKey(unittest.TestCase):
    """F5: an Internal row a record points to that shares its key with another row is written too (both rows differ);
    no row is dropped as a duplicate without being named."""

    def test_a_pointed_internal_row_with_a_shared_key_is_written(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_itwin_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_races.lst": "Orc\tTYPE:Humanoid.PC\tSIZE:M\tABILITY:Internal|AUTOMATIC|Bite\n",
                "b_abilities_race.lst": "Bite\tCATEGORY:Special Ability\tTYPE:NaturalAttack\tDESC:bites\n"
                                        "Bite\tCATEGORY:Internal\tTYPE:NaturalAttack\tDEFINE:BiteX|0\tBONUS:VAR|BiteX|1\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nRACE:b_races.lst\nABILITY:b_abilities_race.lst\n")
            cited = {(os.path.basename(json.loads(p.read_text())["source"]["path"]), json.loads(p.read_text())["source"]["line"])
                     for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            self.assertEqual(cited, {("b_races.lst", 1), ("b_abilities_race.lst", 1), ("b_abilities_race.lst", 2)})
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class SubstitutionClassLines(unittest.TestCase):
    """F5/F11: a `SUBSTITUTIONCLASS:`/`SUBCLASS:` line under no `CLASS:` row of the book (a variant of another book's
    class) is named in book.json, never skipped as a header."""

    def test_a_substitution_class_line_is_named(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_subst_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_classes.lst": "SOURCELONG:B\nSUBSTITUTIONCLASS:Bard - Path\tCOST:0\n1\tBONUS:VAR|X|1\n"
                                 "CLASS:Hero\tHD:8\tTYPE:Base.PC\nSUBCLASS:Brave\tCOST:0\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nCLASS:b_classes.lst\n")
            named = {x for v in m["rows"]["not_units"].values() for x in v}
            self.assertIn("b_classes.lst:2", named)
            self.assertIn("b_classes.lst:3", named)
            hero = [json.loads(p.read_text()) for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")]
            self.assertEqual([c["line"] for c in hero[0]["data"]["class_lines"]], [5])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class CopyRows(unittest.TestCase):
    """F4: a `.COPY=` row is a record that holds its base's tokens plus its own changes, names its base, and takes the
    kind of its base; it is never refused for "no classifying token"."""

    def test_a_copy_takes_its_base(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f4_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                # fix lane 5 F6 a: a 35e monster names its MONSTERCLASS (the modern race rule)
                "b_races.lst": "Ghoul\tTYPE:Undead\tCR:1\tSIZE:M\tMOVE:Walk,30\tMONSTERCLASS:Undead:2\n"
                               "Ghoul.COPY=Lacedon\tMOVE:.CLEAR\tMOVE:Swim,30\n"
                               "Lacedon.MOD\tSR:5\n",
                "b_spells.lst": "Stoneskin\tSCHOOL:Abjuration\tCLASSES:Wizard=4\tDESC:hard skin\n"
                                "Stoneskin.COPY=Earthskin\tSOURCEPAGE:p.2\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nRACE:b_races.lst\nSPELL:b_spells.lst\n")
            recs = {}
            for p in root.rglob("*.json"):
                if p.name not in ("book.json", "LICENSE.json"):
                    r = json.loads(p.read_text())
                    recs[r["data"]["name"]] = (p.parent.name, r)
            self.assertEqual(recs["Lacedon"][0], "monster_generic")
            lac = recs["Lacedon"][1]["data"]
            self.assertEqual(lac["copy_of"]["key"], "Ghoul")
            self.assertEqual(lac["copy_of"]["line"], 1)
            self.assertEqual([t["value"] for t in lac["effective_tokens"] if t["key"] == "MOVE"], ["Swim,30"])
            self.assertIn({"key": "CR", "value": "1"}, lac["effective_tokens"])
            # the .MOD of the copy's new name is merged into the copy, never a record of its own
            self.assertIn({"key": "SR", "value": "5"}, lac["effective_tokens"])
            race_lines = sorted(json.loads(p.read_text())["source"]["line"] for p in root.rglob("*.json")
                                if p.name not in ("book.json", "LICENSE.json")
                                and json.loads(p.read_text())["source"]["path"].endswith("b_races.lst"))
            self.assertEqual(race_lines, [1, 2])
            self.assertIn("Earthskin", recs)
            self.assertEqual(recs["Earthskin"][0], "spell_generic")
            self.assertEqual(recs["Earthskin"][1]["data"]["description"], "hard skin")
            self.assertEqual(m["kinds"]["monster"]["held"], 2)
            self.assertEqual(m["kinds"]["spell"]["held"], 2)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class NoSilentDrops(unittest.TestCase):
    """F5: a row with a name and any token is a unit and is written; an Internal row with ABILITY/BONUS/AUTO/TEMPLATE
    tokens is written when a written record points to it; two rows with one key that differ are both written; an
    exact twin and every other row that is no unit is named in book.json with its file and line."""

    def test_every_row_with_a_name_and_a_token_is_written(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f5_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_abilities.lst": "Only Type\tCATEGORY:Special Ability\tTYPE:Special\n",
                "b_spells.lst": "Bestow Curse (-6 to Strength)\tKEY:Bestow Curse Option2a\tTEMPBONUS:ANYPC|STAT|STR|-6\n",
                "b_races.lst": "Half-Elf\tTYPE:Humanoid.PC\tSIZE:M\tABILITY:Internal|AUTOMATIC|Race Traits ~ Half-Elf\n",
                "b_abilities_race.lst": "Race Traits ~ Half-Elf\tCATEGORY:Internal\tABILITY:Special Ability|AUTOMATIC|Low-Light\n"
                                        "Lonely\tCATEGORY:Internal\tBONUS:VAR|X|1\n"
                                        "Elf Bonus\tCATEGORY:Special Ability\tTYPE:FavoredClassBonus\n",
                "b_domains.lst": "Charm\tDESC:one\nCharm\tDESC:two\nGlory\tDESC:g\nGlory\tDESC:g\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nABILITY:b_abilities.lst\n"
                "SPELL:b_spells.lst\nRACE:b_races.lst\nABILITY:b_abilities_race.lst\nDOMAIN:b_domains.lst\n")
            cited = set()
            for p in root.rglob("*.json"):
                if p.name not in ("book.json", "LICENSE.json"):
                    src = json.loads(p.read_text())["source"]
                    cited.add((os.path.basename(src["path"]), src["line"]))
            want = {("b_abilities.lst", 1), ("b_spells.lst", 1), ("b_races.lst", 1), ("b_abilities_race.lst", 1),
                    ("b_abilities_race.lst", 3), ("b_domains.lst", 1), ("b_domains.lst", 2), ("b_domains.lst", 3)}
            self.assertEqual(cited, want)
            for kind, k in m["kinds"].items():
                self.assertEqual(k["pcgen"], k["held"], kind)
            not_units = m["rows"]["not_units"]
            self.assertIn("b_domains.lst:4", not_units["exact twin of an earlier row"])
            self.assertIn("b_abilities_race.lst:2", not_units["CATEGORY:Internal row no written record points to"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class PccLineOptions(unittest.TestCase):
    """F10: the `(INCLUDE:...)`/`(EXCLUDE:...)` option of the book's own `.pcc` line is applied: an excluded row (or a
    row an INCLUDE leaves out) is no unit and is named in book.json."""

    def test_parse(self):
        self.assertEqual(S.parse_option("(EXCLUDE:Draconic|Gnome)"), [("EXCLUDE", None, ["Draconic", "Gnome"])])
        self.assertEqual(S.parse_option("(INCLUDE:CATEGORY=FEAT,Fearless,Invincible)"),
                         [("INCLUDE", "FEAT", ["Fearless", "Invincible"])])
        self.assertTrue(S.option_drops(S.parse_option("(EXCLUDE:Darkness)"), ["Darkness"], None))
        self.assertFalse(S.option_drops(S.parse_option("(EXCLUDE:Darkness)"), ["Light"], None))
        inc = S.parse_option("(INCLUDE:CATEGORY=FEAT,Fearless)")
        self.assertFalse(S.option_drops(inc, ["Fearless"], "FEAT"))
        self.assertTrue(S.option_drops(inc, ["Brave"], "FEAT"))
        self.assertTrue(S.option_drops(S.parse_option("(EXCLUDE:CATEGORY=Special Ability,Summon)"), ["Summon"],
                                       "Special Ability"))
        self.assertFalse(S.option_drops(S.parse_option("(EXCLUDE:CATEGORY=Special Ability,Summon)"), ["Summon"], "FEAT"))

    def test_an_excluded_row_is_not_written(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f10_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_domains.lst": "Darkness\tDESC:dark\nLight\tDESC:light\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nDOMAIN:b_domains.lst|(EXCLUDE:Darkness)\n")
            names = [json.loads(p.read_text())["data"]["name"] for p in root.rglob("*.json")
                     if p.name not in ("book.json", "LICENSE.json")]
            self.assertEqual(names, ["Light"])
            self.assertEqual(m["kinds"]["domain"]["pcgen"], 1)
            self.assertEqual(m["rows"]["not_units"]["excluded by the INCLUDE/EXCLUDE option of its .pcc line"],
                             ["b_domains.lst:1"])
            self.assertFalse(any("option" in t["what"] for t in m["todo"]), m["todo"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class ShallowBookFolder(unittest.TestCase):
    """A 35e book can sit at `35e/<publisher>/<book>/` (4 path segments to its file, Pathfinder has 5): the simple
    ingest writes its records with the data-root path, not a refusal."""

    def test_a_skill_of_a_four_segment_book_is_written(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_shallow_"))
        try:
            book_dir = tmp / "corpus/35e/pub/book"
            book_dir.mkdir(parents=True)
            (book_dir / "b_skills.lst").write_text("Tumble\tKEYSTAT:DEX\tUSEUNTRAINED:NO\n")
            units = [{"id": "35e_b:skill:tumble", "kind": "skill", "name": "Tumble", "key": "Tumble",
                      "file": "b_skills.lst", "line": 1}]
            repo = tmp / "repo"
            root = repo / "data/corpus/35e_b"
            root.mkdir(parents=True)
            old = os.environ.get("BOOK_LANE_DATA"), os.environ.get("PATH")
            os.environ["BOOK_LANE_DATA"], os.environ["PATH"] = "", "/usr/bin:/bin"
            try:
                L.make_records(str(repo), str(tmp / "corpus"), "35e_b", "35e/pub/book/b.pcc", units, str(root),
                               by_base={"b_skills.lst": str(book_dir / "b_skills.lst")})
            finally:
                os.environ["BOOK_LANE_DATA"], os.environ["PATH"] = old[0] or "", old[1]
            recs = list((root / "skill").glob("*.json"))
            self.assertEqual(len(recs), 1)
            self.assertEqual(json.loads(recs[0].read_text())["source"]["path"], "35e/pub/book/b_skills.lst")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


@unittest.skipUnless(HAVE_35E, "no pinned PCGen checkout with 35e")
@unittest.skipUnless(os.environ.get("BOOK_LANE_DATA") or shutil.which("book_lane_data"),
                     "no book_lane_data on PATH (a system run stops without it, F7)")
class CoreRun(unittest.TestCase):
    """A2: `run` on the 35e core book writes records of every kind into the book folder and nothing else."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = Path(tempfile.mkdtemp(prefix="system_lane_run_"))
        cls.book = S.book_id(CORPUS, CORE)
        env = dict(os.environ, BOOK_LANE_DATA="")
        cls.out = subprocess.run([sys.executable, str(REPO / "scripts/book_lane.py"), "run", "--id", cls.book,
                                  "--pcgen-path", CORE, "--repo", str(cls.tmp)], capture_output=True, text=True, env=env)
        cls.root = Path(S.book_root(str(cls.tmp), cls.book))  # combine lane C3

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def test_every_kind_has_records_and_no_kind_is_left_to_a_join(self):
        self.assertEqual(self.out.returncode, 0, self.out.stderr)
        m = json.loads((self.root / "book.json").read_text())
        for kind, k in m["kinds"].items():
            self.assertNotIn(L.JOIN, k["excluded"], kind)
            self.assertGreater(k["held"], 0, kind)
        for kind in ("spell", "feat", "class", "equipment", "skill", "race", "class_feature"):
            self.assertIn(kind, m["kinds"])
        outside = [str(p.relative_to(self.tmp)) for p in self.tmp.rglob("*") if p.is_file()
                   and not str(p.relative_to(self.tmp)).startswith(f"{S.book_rel(self.book)}/")]
        self.assertEqual(outside, [])

    def test_the_licence_carries_section_15(self):
        lic = json.loads((self.root / "LICENSE.json").read_text())
        self.assertTrue(lic["section_15"][0].startswith("Open Game License v 1.0a"))


class LoadedFilesOnly(unittest.TestCase):
    """G1: a `.MOD` row applies to a book only when its file is loaded by the book's own `.pcc`, directly or through
    its `PCC:` includes (a commented line loads nothing); a file under `_universal/` has no owner and makes no book a
    need."""

    def test_a_shared_universal_file_makes_no_need_and_no_foreign_mod_is_merged(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g1_"))
        try:
            other = {"_universal/races.lst": "Default\tTYPE:Humanoid\tSIZE:M\n",
                     "35e/other_house/e/e.pcc": "CAMPAIGN:E\nISOGL:YES\nRACE:*/_universal/races.lst\n"
                                                "SPELL:e_mods.lst\n",
                     "35e/other_house/e/e_mods.lst": "Fireball.MOD\tDESC:other house text\n",
                     "35e/other_house/f/f.pcc": "CAMPAIGN:F\nISOGL:YES\nSPELL:f_mods.lst\n",
                     "35e/other_house/f/f_mods.lst": "Fireball.MOD\tDESC:commented out text\n"}
            m, root = scratch_run(tmp, "35e/pub/c/c.pcc", {
                "c_spells.lst": "Fireball\tSCHOOL:Evocation\tDESC:boom.\n"},
                "CAMPAIGN:C\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nRACE:*/_universal/races.lst\n"
                "SPELL:c_spells.lst\n#SPELL:../../other_house/f/f_mods.lst\n", extra=other)
            corpus = str(tmp / "corpus")
            self.assertNotIn("_universal/races.lst", S.owners(corpus, "35e"))
            import system_records as SR
            self.assertEqual(SR.needed_pccs(corpus, "35e/pub/c/c.pcc"), [])
            rec = json.loads(next(p for p in root.rglob("*.json") if p.parent.name.startswith("spell")).read_text())
            self.assertNotIn("mods", rec["data"])
            self.assertNotIn("other house", json.dumps(rec))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_a_pcc_include_loads_its_files(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g1b_"))
        try:
            other = {"35e/pub/e/e.pcc": "CAMPAIGN:E\nISOGL:YES\nSPELL:e_mods.lst\n",
                     "35e/pub/e/e_mods.lst": "Fireball.MOD\tDESC:included text\n"}
            m, root = scratch_run(tmp, "35e/pub/c/c.pcc", {
                "c_spells.lst": "Fireball\tSCHOOL:Evocation\tDESC:boom.\n"},
                "CAMPAIGN:C\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nPCC:../e/e.pcc\nSPELL:c_spells.lst\n",
                extra=other)
            rec = json.loads(next(p for p in root.rglob("*.json") if p.parent.name.startswith("spell")).read_text())
            self.assertEqual([x["path"] for x in rec["data"]["mods"]], ["35e/pub/e/e_mods.lst"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class RulesWordsStayInTokens(unittest.TestCase):
    """G3d: a marked name that is also a rules word of the system (a TYPE value, token key or row name of the open SRD
    books) is redacted in the marked record's name, key, description and file name only, never inside tokens; the
    book is `pi_review: needed` with the word."""

    def test_a_rules_word_stays_in_tokens_and_the_book_needs_review(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g3d_"))
        try:
            srd = {"35e/wizards_of_the_coast/rsrd/basics/_rsrd_basics.pcc": "CAMPAIGN:Core\nISOGL:YES\nRACE:r.lst\n",
                   "35e/wizards_of_the_coast/rsrd/basics/r.lst": "Zombie\tTYPE:Undead\tSIZE:M\n"}
            m, root = scratch_run(tmp, "35e/pub/setting/setting.pcc", {
                "setting_domains.lst": "Undead\tNAMEISPI:YES\tDESC:the Undead domain of the setting\n"
                                       "Vessani Grace\tNAMEISPI:YES\tDESC:a grace\n",
                "setting_races.lst": "Ghoul Kin\tTYPE:Undead\tSIZE:M\tDESC:kin of the Vessani Grace\n"},
                "CAMPAIGN:Setting\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nDOMAIN:setting_domains.lst\n"
                "RACE:setting_races.lst\n", extra=srd)
            recs = {json.loads(p.read_text())["source"]["path"].rsplit("/", 1)[1] + ":" +
                    str(json.loads(p.read_text())["source"]["line"]): (p, json.loads(p.read_text()))
                    for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            kin = recs["setting_races.lst:1"][1]
            self.assertIn({"key": "TYPE", "value": "Undead"}, kin["data"]["raw_tokens"])
            self.assertNotIn("Vessani", json.dumps(kin))
            p, dom = recs["setting_domains.lst:1"]
            self.assertNotIn("undead", p.name)
            self.assertNotIn("Undead", json.dumps({k: dom["data"][k] for k in ("name", "key", "description")}))
            self.assertEqual(m["license"]["pi_review"], "needed")
            # more books lane part 2, P3: book.json gives a count and the 8-hex hashes, never the word in clear
            self.assertNotIn("pi_rules_words", m["license"])
            self.assertEqual(m["license"]["pi_rules_words_count"], 1)
            self.assertEqual(m["license"]["pi_rules_word_hashes"], [hashlib.sha256(b"undead").hexdigest()[:8]])
            entry = next(t for t in m["todo"] if "rules words" in t["what"])
            self.assertNotIn("undead", json.dumps(entry).lower())
            self.assertNotIn("undead", json.dumps(m["license"]).lower())
            self.assertIn(hashlib.sha256(b"undead").hexdigest()[:8], entry["what"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class PiGateInTheCheck(unittest.TestCase):
    """G4: `check` runs the Product Identity gate and is red on any hit: record contents and file names of the book
    folder, path fields skipped, `_` and `-` as breaks, case ignored; a book with 0 marked names passes."""

    def _check(self, corpus, repo, bid):
        old = os.environ.get("PCGEN_CORPUS_ROOT")
        os.environ["PCGEN_CORPUS_ROOT"] = str(corpus)
        try:
            return L.check(str(repo), bid)
        finally:
            if old is None:
                os.environ.pop("PCGEN_CORPUS_ROOT", None)
            else:
                os.environ["PCGEN_CORPUS_ROOT"] = old

    def test_a_book_with_no_marked_name_passes(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g4a_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {"b_spells.lst": "Light\tSCHOOL:Evocation\tDESC:light.\n"},
                                  "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:b_spells.lst\n")
            self.assertEqual(L.pi_gate(str(root), str(tmp / "corpus"), "35e/pub/b/b.pcc"), [])
            self.assertFalse([e for e in self._check(tmp / "corpus", tmp / "repo", m["id"]) if "Product Identity" in e])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_a_planted_name_in_a_file_name_or_a_record_fails(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g4b_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_spells.lst": "Vessani Grace\tNAMEISPI:YES\tSCHOOL:Evocation\tDESC:grace.\n"
                                "Light\tSCHOOL:Evocation\tDESC:light.\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:b_spells.lst\n")
            corpus, pcc = str(tmp / "corpus"), "35e/pub/b/b.pcc"
            self.assertEqual(L.pi_gate(str(root), corpus, pcc), [])
            light = next(p for p in root.rglob("light*.json"))
            planted = light.with_name("light_vessani_grace.json")
            shutil.copy(light, planted)
            hits = L.pi_gate(str(root), corpus, pcc)
            self.assertEqual(len(hits), 1, hits)
            self.assertIn("light_vessani_grace.json", hits[0])
            planted.unlink()
            rec = json.loads(light.read_text())
            rec["data"]["description"] = "as the VESSANI-grace do"
            light.write_text(json.dumps(rec))
            self.assertEqual(len(L.pi_gate(str(root), corpus, pcc)), 1)
            self.assertTrue([e for e in self._check(tmp / "corpus", tmp / "repo", m["id"]) if "Product Identity" in e])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class ClassModOfAnotherBook(unittest.TestCase):
    """G5: the lines under `CLASS:X.MOD`, X a class of another book, are in a record of kind `class_mod` of this book
    (the class name, the `.MOD` row's tokens, the lines with their line numbers), and named with a true reason; a
    head made only of digits (`24:REPEATLEVEL:4`) is a level line, not a header directive."""

    def test_the_lines_under_a_class_mod_of_another_book_are_in_a_class_mod_record(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g5_"))
        try:
            core = {"35e/pub/core/core.pcc": "CAMPAIGN:Core\nKEY:Core\nISOGL:YES\nCLASS:core_classes.lst\n",
                    "35e/pub/core/core_classes.lst": "CLASS:Barbarian\tHD:12\n1\tBONUS:VAR|Rage|1\n"}
            m, root = scratch_run(tmp, "35e/pub/epic/epic.pcc", {
                "epic_classes.lst": "CLASS:Barbarian.MOD\tMAXLEVEL:NOLIMIT\n"
                                    "24:REPEATLEVEL:4\tBONUS:ABILITYPOOL|Epic Barbarian Feat|1\n"
                                    "22\tBONUS:VAR|WildShapeTimes|1\n"
                                    "CLASS:Epic Hero\tHD:8\n1\tBONUS:VAR|Hero|1\n"},
                "CAMPAIGN:Epic\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nPRECAMPAIGN:1,INCLUDES=Core\n"
                "CLASS:epic_classes.lst\n", extra=core)
            mods = sorted((root / "class_mod").glob("*.json"))
            self.assertEqual(len(mods), 1, list(root.rglob("*.json")))
            rec = json.loads(mods[0].read_text())
            self.assertEqual(rec["source"]["line"], 1)
            self.assertEqual(rec["data"]["name"], "Barbarian")
            self.assertEqual(rec["data"]["mod_of"]["kind"], "class")
            self.assertIn({"key": "MAXLEVEL", "value": "NOLIMIT"}, rec["data"]["raw_tokens"])
            self.assertEqual([(c["line"], c["head"]) for c in rec["data"]["class_lines"]],
                             [(2, "24:REPEATLEVEL:4"), (3, "22")])
            named = {x: r for r, xs in m["rows"]["not_units"].items() for x in xs}
            for ln in (2, 3):
                self.assertIn(".MOD", named[f"epic_classes.lst:{ln}"])
            self.assertIn("in its class record", named["epic_classes.lst:5"])
            self.assertEqual(m["rows"]["mod_rows_not_merged"], [])
            held = {s for v in L.held_sources(str(root)).values() for s in v}
            state, errs = L.system_state(m, held, "/bin/true")
            self.assertNotEqual(state, "red", errs)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class RowsNotIngested(unittest.TestCase):
    """G6: a whole file that is not enumerated (KIT, WEAPONPROF, ...) gets a row count in book.json and one todo line
    per file kind; `.MOD` rows of another book's records left unmerged get one todo line with their count; the
    status table has a `rows not ingested` column; such a book is yellow, never green."""

    def test_not_ingested_rows_are_counted_and_make_the_book_yellow(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g6_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_spells.lst": "Light\tSCHOOL:Evocation\tDESC:light.\n",
                "b_kits.lst": "SOURCELONG:B\n# kits\nSTARTPACK:Fighter\tVISIBLE:QUALIFY\nGEAR:Longsword\n\n",
                "b_kits2.lst": "STARTPACK:Wizard\n",
                "b_wprofs.lst": "Longsword\tTYPE:Martial\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:b_spells.lst\nKIT:b_kits.lst\n"
                "KIT:b_kits2.lst\nWEAPONPROF:b_wprofs.lst\n")
            ni = m["files"]["not_ingested"]
            self.assertEqual(ni["35e/pub/b/b_kits.lst"], {"tag": "KIT", "rows": 2})
            self.assertEqual(ni["35e/pub/b/b_kits2.lst"], {"tag": "KIT", "rows": 1})
            self.assertEqual(ni["35e/pub/b/b_wprofs.lst"], {"tag": "WEAPONPROF", "rows": 1})
            lines = [t for t in m["todo"] if "not ingested" in t["what"]]
            self.assertEqual(len(lines), 2, lines)
            self.assertTrue(any(t["what"].startswith("3 row(s) of 2 KIT file(s)") for t in lines), lines)
            held = {s for v in L.held_sources(str(root)).values() for s in v}
            self.assertEqual(L.system_state(m, held, "/bin/true")[0], "yellow")
            import system_lane_status as ST
            self.assertIn("rows not ingested", ST.HEADER)
            self.assertEqual(ST.rows_not_ingested(str(root)), 4)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class PccRuleLines(unittest.TestCase):
    """System lane modern B3: a line that stands directly in the `.pcc` and carries rules (a tag that is no file line,
    no licence or info line and no campaign setting line: `BONUS:`, `HIDETYPE:`, `ALLOWDUPES:`, ...; in any tab
    field) is listed in book.json `rows.pcc_rule_lines` with its line number, and one todo line gives the count."""

    PCC = ("CAMPAIGN:B\tGAMEMODE:35e\tTYPE:Rules\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\n"
           "INFOTEXT:about\nURL:WEBSITE|http://example.com|x\nSPELL:b_spells.lst\n# BONUS:commented\n"
           "BONUS:ABILITYPOOL|Flaws|1\nSTATUS:RELEASE\tHIDETYPE:FEAT|Hidden\nALLOWDUPES:LANGUAGE\n")

    def test_the_tags(self):
        self.assertEqual(S.pcc_rule_lines_of(self.PCC), [
            {"line": 8, "tag": "BONUS", "text": "BONUS:ABILITYPOOL|Flaws|1"},
            {"line": 9, "tag": "HIDETYPE", "text": "HIDETYPE:FEAT|Hidden"},
            {"line": 10, "tag": "ALLOWDUPES", "text": "ALLOWDUPES:LANGUAGE"}])
        for line in ("ABILITY:x.lst|(INCLUDE:A)", "PCC:@/35e/x/x.pcc", "LSTEXCLUDE:x.lst", "COVER:x.jpg",
                     "LOGO:x.png", "LICENSE:FILE=x.htm", "ISLICENSED:YES", "!PRECAMPAIGN:1,X", "KEY:K", "RANK:3",
                     "SHOWINMENU:NO", "ISMATURE:YES", "DESC:x"):
            self.assertEqual(S.pcc_rule_lines_of(line + "\n"), [], line)
        for line in ("COMPANIONLIST:Mount|ANY", "FORWARDREF:RACE|Ape", "DEFINE:X|0"):
            self.assertEqual(len(S.pcc_rule_lines_of(line + "\n")), 1, line)

    def test_book_json_lists_them_with_a_todo_line(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_b3_"))
        try:
            m, _root = scratch_run(tmp, "35e/pub/b/b.pcc", {"b_spells.lst": "Light\tSCHOOL:Evocation\tDESC:light.\n"},
                                   self.PCC)
            self.assertEqual([r["line"] for r in m["rows"]["pcc_rule_lines"]], [8, 9, 10])
            lines = [t for t in m["todo"] if ".pcc rule line" in t["what"]]
            self.assertEqual(len(lines), 1, m["todo"])
            self.assertTrue(lines[0]["what"].startswith("3 .pcc rule line(s) (ALLOWDUPES, BONUS, HIDETYPE)"), lines)
            self.assertEqual(lines[0]["where"], "35e/pub/b/b.pcc")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class ModOnlyBook(unittest.TestCase):
    """G7: a book whose only rows are `.MOD` rows of another book's records (`35e_eclipse_rsrd`) writes `<kind>_mod/`
    records for them, one todo line names them, and the book is yellow, not red."""

    def test_a_mod_only_book_writes_mod_records(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g7_"))
        try:
            core = {"35e/pub/core/core.pcc": "CAMPAIGN:Core\nKEY:Core\nISOGL:YES\nRACE:core_races.lst\nSKILL:core_skills.lst\n",
                    "35e/pub/core/core_races.lst": "Human\tTYPE:Humanoid\tSIZE:M\n",
                    "35e/pub/core/core_skills.lst": "Climb\tKEYSTAT:STR\n"}
            m, root = scratch_run(tmp, "35e/pub/alt/alt.pcc", {
                "alt_races.lst": "Human.MOD\tBONUS:SKILLPOOL|NUMBER|2\n",
                "alt_skills.lst": "Climb.MOD\tKEYSTAT:DEX\n"},
                "CAMPAIGN:Alt\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nPRECAMPAIGN:1,INCLUDES=Core\n"
                "RACE:alt_races.lst\nSKILL:alt_skills.lst\n", extra=core)
            folders = sorted(p.parent.name for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json"))
            self.assertEqual(folders, ["race_mod", "skill_mod"])
            self.assertEqual(m["rows"]["mod_rows_as_records"], 2)
            self.assertEqual(m["rows"]["mod_rows_not_merged"], [])
            self.assertTrue(any("_mod/" in t["what"] for t in m["todo"]), m["todo"])
            held = {s for v in L.held_sources(str(root)).values() for s in v}
            self.assertEqual(L.system_state(m, held, "/bin/true"), ("yellow", []))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class PrecampaignNamedNeeds(unittest.TestCase):
    """H1: a `PRECAMPAIGN:` part that names a campaign (bare, in `[...]`, or a `BOOKTYPE=` value that is a campaign
    name) is a need, as an `INCLUDES=` part is; the Product Identity screen and gate read the marked names of every
    needed book, direct and through needs of needs."""

    def test_named_precampaign_parts_are_needs_and_their_marks_are_screened(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_h1_"))
        try:
            extra = {"35e/pub/core/core.pcc": "CAMPAIGN:Core\nKEY:Core\nISOGL:YES\nDEITY:core_deities.lst\n",
                     "35e/pub/core/core_deities.lst": "OldOne\tNAMEISPI:YES\tDESC:old\n",
                     "35e/pub/guide/guide.pcc": "CAMPAIGN:Pub - Setting - Player's Guide\nISOGL:YES\n"
                                                "PRECAMPAIGN:1,BOOKTYPE=Core Rules,[Core]\nRACE:guide_races.lst\n",
                     "35e/pub/guide/guide_races.lst": "Ulmarrian\tNAMEISPI:YES\tTYPE:Humanoid\tSIZE:M\n"}
            m, root = scratch_run(tmp, "35e/pub/ap/ap.pcc", {
                "ap_feats.lst": "Rune Lore\tCATEGORY:FEAT\tTYPE:General\tDESC:the Ulmarrian runes of the OldOne\n"},
                "CAMPAIGN:AP\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nPRECAMPAIGN:1,BOOKTYPE=Core Rules\n"
                "PRECAMPAIGN:1,Pub - Setting - Player's Guide\nABILITY:ap_feats.lst\n", extra=extra)
            self.assertIn("35e/pub/guide/guide.pcc", [n["path"] for n in m["needs"]], m["needs"])
            corpus = str(tmp / "corpus")
            self.assertEqual([n["path"] for n in L.needs(corpus, "35e/pub/guide/guide.pcc")], ["35e/pub/core/core.pcc"])
            for p in root.rglob("*.json"):
                t = p.read_text()
                self.assertNotIn("Ulmarrian", t, p)
                self.assertNotIn("OldOne", t, p)
            self.assertEqual(L.pi_gate(str(root), corpus, "35e/pub/ap/ap.pcc"), [])
            rec = next(p for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json"))
            d = json.loads(rec.read_text())
            d["data"]["description"] = "Ulmarrian"
            rec.write_text(json.dumps(d))
            self.assertTrue(L.pi_gate(str(root), corpus, "35e/pub/ap/ap.pcc"))
            # Pathfinder's reader is unchanged: only INCLUDES= parts
            self.assertEqual(L.required_campaigns("PRECAMPAIGN:1,Pub - Guide\nPRECAMPAIGN:1,INCLUDES=Core\n"), ["Core"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class CopyBaseOnlyFromLoadedNeedsOrSrd(unittest.TestCase):
    """H2: a `.COPY=` base is looked up in the files the book's `.pcc` loads, then in the loaded files of its needed
    books, then in the open SRD books; never in a file of any other book of the system. A base found nowhere: the
    record says so (`copy_of.path` None) and the book gets a todo line."""

    def test_a_base_of_an_unrelated_book_is_not_taken(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_h2_"))
        try:
            extra = {"35e/wizards_of_the_coast/rsrd/basics/_rsrd_basics.pcc": "CAMPAIGN:3.5 RSRD Basics\nISOGL:YES\n"
                                                                             "EQUIPMENT:rsrd_equip.lst\n",
                     "35e/wizards_of_the_coast/rsrd/basics/rsrd_equip.lst": "Dagger\tTYPE:Weapon\tCOST:2\tDAMAGE:1d4\n",
                     "35e/pub/guide/guide.pcc": "CAMPAIGN:Guide\nISOGL:YES\nEQUIPMENT:guide_equip.lst\n",
                     "35e/pub/guide/guide_equip.lst": "Halberd\tTYPE:Weapon\tCOST:10\tDAMAGE:1d10\n",
                     "35e/other_house/x/x.pcc": "CAMPAIGN:X\nISOGL:YES\nEQUIPMENT:x_equip.lst\n",
                     "35e/other_house/x/x_equip.lst": "Longspear\tTYPE:Weapon\tCOST:5\tDAMAGE:1d8\n"}
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_equip.lst": "Dagger.COPY=Bayonet\tCOST:5\nHalberd.COPY=Glaive\tCOST:8\nLongspear.COPY=Pike\tCOST:6\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nPRECAMPAIGN:1,BOOKTYPE=Core Rules\n"
                "PRECAMPAIGN:1,Guide\nEQUIPMENT:b_equip.lst\n", extra=extra)
            recs = {json.loads(p.read_text())["data"]["name"]: json.loads(p.read_text())["data"]
                    for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            self.assertEqual(recs["Bayonet"]["copy_of"]["path"], "35e/wizards_of_the_coast/rsrd/basics/rsrd_equip.lst")
            self.assertEqual(recs["Glaive"]["copy_of"]["path"], "35e/pub/guide/guide_equip.lst")
            self.assertIsNone(recs["Pike"]["copy_of"]["path"])
            self.assertNotIn("other_house", json.dumps(recs))
            self.assertTrue(any("Longspear" in t["what"] for t in m["todo"]), m["todo"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


def hold_corpus(tmp: Path) -> Path:
    """H3: one scratch book per hold rule, and one open book that no rule holds."""
    ogl = "COPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
    books = {
        "35e/pub/open_book/open_book.pcc": "CAMPAIGN:Open\nKEY:Open\nGAMEMODE:35e\nISOGL:YES\n" + ogl +
                                           "INFOTEXT:A book of feats.\nSPELL:open_spells.lst\n",
        "35e/pub/open_book/open_spells.lst": "Light\tSCHOOL:Evocation\tDESC:light\n",
        "35e/pub/open_book/OGL.txt": "OPEN GAME LICENSE Version 1.0a\n(e) \"Product Identity\" means product and product "
                                     "line names, logos and identifying marks...\n",
        "35e/pub/lic/lic.pcc": "CAMPAIGN:Lic\nKEY:Lic\nISOGL:YES\nISLICENSED:YES\n" + ogl + "SPELL:lic_spells.lst\n",
        "35e/pub/lic/lic_spells.lst": "Dim\tSCHOOL:Evocation\n",
        "35e/pub/closed/closed.pcc": "CAMPAIGN:Closed\nISOGL:NO\nSPELL:closed_spells.lst\n",
        "35e/pub/closed/closed_spells.lst": "Dark\tSCHOOL:Evocation\n",
        "35e/homebrew/mine/mine.pcc": "CAMPAIGN:Mine\nISOGL:YES\n" + ogl + "SPELL:mine.lst\n",
        "35e/homebrew/mine/mine.lst": "Mine\tSCHOOL:Evocation\n",
        "35e/pub/pf/pf.pcc": "CAMPAIGN:Pf\nGAMEMODE:Pathfinder\nISOGL:YES\n" + ogl + "SPELL:pf.lst\n",
        "35e/pub/pf/pf.lst": "Pf\tSCHOOL:Evocation\n",
        "35e/pub/msrd/msrd.pcc": "CAMPAIGN:Msrd\n#GAMEMODE:Modern\nISOGL:YES\n" + ogl + "SPELL:msrd.lst\n",
        "35e/pub/msrd/msrd.lst": "Gun\tSCHOOL:Evocation\n",
        "35e/pub/names/names.pcc": "CAMPAIGN:Names\nISOGL:YES\n" + ogl + "LICENSE:All Deity Names are Copyright X.\n"
                                   "SPELL:names.lst\n",
        "35e/pub/names/names.lst": "Named\tSCHOOL:Evocation\n",
        "35e/pub/cup/cup.pcc": "CAMPAIGN:Cup\nISOGL:YES\n" + ogl + "INFOTEXT:This dataset uses trademarks used under "
                               "a Community Use Policy.\nSPELL:cup.lst\n",
        "35e/pub/cup/cup.lst": "Cup\tSCHOOL:Evocation\n",
        "35e/pub/needer/needer.pcc": "CAMPAIGN:Needer\nISOGL:YES\n" + ogl + "PRECAMPAIGN:1,Lic\nSPELL:needer.lst\n",
        "35e/pub/needer/needer.lst": "Need\tSCHOOL:Evocation\n",
        "35e/pub/desig/desig.pcc": "CAMPAIGN:Desig\nISOGL:YES\n" + ogl + "SPELL:desig.lst\n",
        "35e/pub/desig/desig.lst": "Zorbian Ward\tSCHOOL:Abjuration\tDESC:a ward\n",
        "35e/pub/desig/OGL.txt": "DESIGNATION OF OPEN CONTENT:\nRegardless of placement within this publication, the "
                                 "following terms are CLOSED CONTENT: Zorbia, Zorbian,\nQuellmoor, the Pale Tower.\n\n"
                                 "OPEN GAME LICENSE Version 1.0a\n",
        "35e/pub/desig_miss/desig_miss.pcc": "CAMPAIGN:DesigMiss\nISOGL:YES\n" + ogl + "SPELL:dm.lst\n",
        "35e/pub/desig_miss/dm.lst": "Ward\tSCHOOL:Abjuration\tDESC:a ward\n",
        "35e/pub/desig_miss/OGL.txt": "the following terms are CLOSED CONTENT: Zorbia.\n",
        "35e/pub/hand/hand.pcc": "CAMPAIGN:Hand\nISOGL:YES\n" + ogl + "SPELL:hand.lst\n",
        "35e/pub/hand/hand.lst": "Hand\tSCHOOL:Evocation\n",
    }
    for rel, text in books.items():
        (tmp / "corpus" / rel).parent.mkdir(parents=True, exist_ok=True)
        (tmp / "corpus" / rel).write_text(text)
    holds = Path(L.holds_file(str(tmp / "repo"), "35e"))  # the hand list where the tool reads it, in the temp repo
    holds.parent.mkdir(parents=True)
    holds.write_text(
        "id\treason\n35e_hand\tlicence text closes its monsters (operator, licence)\n")
    S._OWNERS.clear()
    L._OWN_HOLDS.clear()
    return tmp


class HoldRules(unittest.TestCase):
    """H3: `book_lane.hold_reason` gives each book `held: <reason>` or None, one rule each; `check` is red for a held
    book; the status table has a `held` column and count, `--todo` leaves held books out, and a book with no
    folder is not `pi_review: not needed` when a Product Identity hold rule holds it."""

    def setUp(self):
        self.tmp = hold_corpus(Path(tempfile.mkdtemp(prefix="system_lane_h3_")))
        self.corpus, self.repo = str(self.tmp / "corpus"), str(self.tmp / "repo")

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def reason(self, rel):
        return L.hold_reason(self.corpus, rel, self.repo)

    def test_each_rule(self):
        self.assertIsNone(self.reason("35e/pub/open_book/open_book.pcc"))
        self.assertIn("ISLICENSED:YES", self.reason("35e/pub/lic/lic.pcc"))
        self.assertIn("ISOGL:NO", self.reason("35e/pub/closed/closed.pcc"))
        self.assertIn("homebrew", self.reason("35e/homebrew/mine/mine.pcc"))
        self.assertIn("game mode", self.reason("35e/pub/pf/pf.pcc"))
        self.assertIn("Modern", self.reason("35e/pub/msrd/msrd.pcc"))
        self.assertIn("pi_review", self.reason("35e/pub/names/names.pcc"))
        # system lane modern B5: the reason gives the place, never the sentence or the term (the repo is public)
        self.assertIn("permission or policy sentence in its .pcc (line(s) 4)", self.reason("35e/pub/cup/cup.pcc"))
        self.assertNotIn("Community Use", self.reason("35e/pub/cup/cup.pcc"))
        self.assertIn("35e_lic", self.reason("35e/pub/needer/needer.pcc"))
        # operator ruling R1 (2026-12-25): a designation text whose terms are in the rows holds nothing (the names are
        # unflagged); the designation rule is gone
        self.assertIsNone(self.reason("35e/pub/desig/desig.pcc"))
        self.assertIsNone(self.reason("35e/pub/desig_miss/desig_miss.pcc"))
        self.assertFalse(hasattr(L, "designation_terms"))
        # a hand list row whose reason is a licence or permission stays a hold
        self.assertIn("licence text closes its monsters", self.reason("35e/pub/hand/hand.pcc"))

    def test_check_is_red_for_a_held_book_and_the_run_stores_the_sentence(self):
        old = os.environ.get("PCGEN_CORPUS_ROOT")
        os.environ["PCGEN_CORPUS_ROOT"] = self.corpus
        try:
            m = L.run_system(self.repo, "35e_cup", "35e/pub/cup/cup.pcc", self.corpus, "0" * 40, tool="/bin/true")
            self.assertEqual(m["license"]["permission_lines"],
                             ["INFOTEXT:This dataset uses trademarks used under a Community Use Policy."])
            lic = json.loads((self.tmp / "repo/data/pcgen-systems/35e/corpus/35e_cup/LICENSE.json").read_text())
            self.assertEqual(lic["notice"], m["license"]["permission_lines"])
            errs = L.check(self.repo, "35e_cup")
            self.assertTrue(any(e.startswith("held: ") for e in errs), errs)
            L.run_system(self.repo, "35e_open_book", "35e/pub/open_book/open_book.pcc", self.corpus, "0" * 40,
                         tool="/bin/true")
            self.assertFalse([e for e in L.check(self.repo, "35e_open_book") if e.startswith("held")])
        finally:
            if old is None:
                os.environ.pop("PCGEN_CORPUS_ROOT", None)
            else:
                os.environ["PCGEN_CORPUS_ROOT"] = old

    def test_status_held_column_count_and_todo(self):
        rs = ST.rows(self.corpus, self.repo, "35e", state_fn=lambda r, b: ("none", []))
        by = {r["id"]: r for r in rs}
        self.assertIn("held", ST.COLUMNS)
        self.assertEqual(by["35e_open_book"]["held"], "-")
        self.assertIn("permission or policy sentence in its .pcc (line(s) 4)", by["35e_cup"]["held"])
        self.assertNotIn("Community Use", by["35e_cup"]["held"])  # system lane modern B5: no sentence in the status
        self.assertEqual(by["35e_cup"]["pi_review"], "needed")
        self.assertEqual(by["35e_hand"]["pi_review"], "needed")
        self.assertIn("held 9", ST.totals(rs))  # R1: the designation book is no longer held
        todo = [l.split("\t")[0] for l in ST.todo_lines(rs) if not l.startswith("#")]
        self.assertEqual(sorted(todo), ["35e_desig", "35e_desig_miss", "35e_open_book"])


class PrivateRepoList(unittest.TestCase):
    """Operator ruling R4 (2026-12-25): a book with a private deal (`ISLICENSED:YES` in its `.pcc`, or a permission or
    use-policy sentence in `INFOTEXT:`, `LICENSE:` or `COPYRIGHT:`, artwork sentences aside) and every book that needs
    one stays out of the public repo; the status tool writes them, one row each, to
    `docs/stc/system-lanes/<system>-private-repo.tsv`: id, PCGen path, the file and line that hold it, own or from a
    need."""

    def setUp(self):
        self.tmp = hold_corpus(Path(tempfile.mkdtemp(prefix="system_lane_r4_")))
        self.corpus, self.repo = str(self.tmp / "corpus"), str(self.tmp / "repo")

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def test_the_rows(self):
        self.assertEqual(L.private_deal_places(self.corpus, "35e/pub/lic/lic.pcc"),
                         [("35e/pub/lic/lic.pcc", 4, "ISLICENSED:YES")])
        self.assertEqual(L.private_deal_places(self.corpus, "35e/pub/cup/cup.pcc"),
                         [("35e/pub/cup/cup.pcc", 4, "permission or policy sentence")])
        self.assertEqual(L.private_deal_places(self.corpus, "35e/pub/open_book/open_book.pcc"), [])
        rs = ST.private_rows(self.corpus, "35e")
        self.assertEqual([(r["id"], r["path"], r["where"], r["hold"]) for r in rs], [
            ("35e_cup", "35e/pub/cup/cup.pcc", "35e/pub/cup/cup.pcc:4 (permission or policy sentence)", "own"),
            ("35e_lic", "35e/pub/lic/lic.pcc", "35e/pub/lic/lic.pcc:4 (ISLICENSED:YES)", "own"),
            ("35e_needer", "35e/pub/needer/needer.pcc", "35e/pub/lic/lic.pcc:4 (ISLICENSED:YES)", "need 35e_lic"),
        ])
        text = ST.render_private("35e", rs)
        lines = text.splitlines()
        self.assertEqual(lines[-4], "id\tpcgen_path\twhere\thold")
        self.assertEqual(len(lines[-3:]), 3)
        self.assertTrue(all(len(l.split("\t")) == 4 for l in lines[-4:]))
        self.assertTrue(lines[0].startswith("# "))

    def test_main_writes_both_files(self):
        old = os.environ.get("PCGEN_CORPUS_ROOT")
        os.environ["PCGEN_CORPUS_ROOT"] = self.corpus
        try:
            subprocess.run(["git", "init", "-q", self.repo], check=True)
            self.assertEqual(ST.main(["35e", "--repo", self.repo]), 0)
        finally:
            if old is None:
                os.environ.pop("PCGEN_CORPUS_ROOT", None)
            else:
                os.environ["PCGEN_CORPUS_ROOT"] = old
        d = Path(L.holds_file(self.repo, "35e")).parent  # the status files sit beside the hand list
        self.assertTrue((d / "35e-status.md").is_file())
        rows = [l for l in (d / "35e-private-repo.tsv").read_text().splitlines() if l and not l.startswith("#")]
        self.assertEqual(len(rows), 4)  # the header and 3 books


class InfotextRequiresNeed(unittest.TestCase):
    """Fix lane 5 F1 a: an `INFOTEXT:` sentence that says the book requires another book of the same system is a need
    (`system_records.infotext_needed_pccs`): the name is the needed book's `CAMPAIGN:` or `KEY:`, or its `CAMPAIGN:`
    with a leading `<publisher> - ` part (its `PUBNAMESHORT:` or `PUBNAMELONG:`) taken off, matched as whole words,
    case, punctuation and apostrophes ignored. So a book that requires a held book is held, and is on the
    private-repo list when that book is."""

    def setUp(self):
        self.tmp = hold_corpus(Path(tempfile.mkdtemp(prefix="system_lane_f1a_")))
        self.corpus, self.repo = str(self.tmp / "corpus"), str(self.tmp / "repo")
        ogl = "COPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
        books = {
            "35e/pub/mil/mil.pcc": "CAMPAIGN:Pub House - Blood and Mud - Army Men\nPUBNAMELONG:Pub House\nISOGL:YES\n"
                                   + ogl + "ISLICENSED:YES\nSPELL:mil.lst\n",
            "35e/pub/mil/mil.lst": "Mil\tSCHOOL:Evocation\n",
            "35e/pub/req/req.pcc": "CAMPAIGN:Req\nISOGL:YES\n" + ogl +
                                   "INFOTEXT:Requires at least the Open set and Blood and Mud: Army Men.\nSPELL:req.lst\n",
            "35e/pub/req/req.lst": "Req\tSCHOOL:Evocation\n",
            "35e/pub/req_open/req_open.pcc": "CAMPAIGN:ReqOpen\nISOGL:YES\n" + ogl +
                                             "INFOTEXT:This dataset requires the use of the Open dataset.\nSPELL:ro.lst\n",
            "35e/pub/req_open/ro.lst": "Ro\tSCHOOL:Evocation\n",
            "35e/pub/comp/comp.pcc": "CAMPAIGN:TGM - Player's Companion\nISOGL:YES\n" + ogl + "SPELL:comp.lst\n",
            "35e/pub/comp/comp.lst": "Comp\tSCHOOL:Evocation\n",
            "35e/pub/one/one.pcc": "CAMPAIGN:SRDX - Future\nISOGL:YES\n" + ogl + "SPELL:one.lst\n",
            "35e/pub/one/one.lst": "One\tSCHOOL:Evocation\n",
            "35e/pub/req_comp/req_comp.pcc": "CAMPAIGN:ReqComp\nISOGL:YES\n" + ogl +
                                             "INFOTEXT:It requires the Players Companion, for the future.\nSPELL:rc.lst\n",
            "35e/pub/req_comp/rc.lst": "Rc\tSCHOOL:Evocation\n",
            "35e/pub/no_req/no_req.pcc": "CAMPAIGN:NoReq\nISOGL:YES\n" + ogl +
                                         "INFOTEXT:Goes well with Blood and Mud: Army Men.\nSPELL:nr.lst\n",
            "35e/pub/no_req/nr.lst": "Nr\tSCHOOL:Evocation\n",
        }
        for rel, text in books.items():
            (self.tmp / "corpus" / rel).parent.mkdir(parents=True, exist_ok=True)
            (self.tmp / "corpus" / rel).write_text(text)
        S._OWNERS.clear()
        L._OWN_HOLDS.clear()

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def test_requires_sentence_is_a_need(self):
        import system_records as SR
        self.assertEqual(SR.infotext_needed_pccs(self.corpus, "35e/pub/req/req.pcc"),
                         {"35e/pub/mil/mil.pcc", "35e/pub/open_book/open_book.pcc"})
        self.assertEqual(SR.infotext_needed_pccs(self.corpus, "35e/pub/req_open/req_open.pcc"),
                         {"35e/pub/open_book/open_book.pcc"})
        self.assertEqual(SR.infotext_needed_pccs(self.corpus, "35e/pub/no_req/no_req.pcc"), set())
        # a leading `<part> - ` is taken off when the rest has two words or more, so `Future` alone names nothing
        self.assertEqual(SR.infotext_needed_pccs(self.corpus, "35e/pub/req_comp/req_comp.pcc"), {"35e/pub/comp/comp.pcc"})
        self.assertIn("35e/pub/mil/mil.pcc", SR.needed_pccs(self.corpus, "35e/pub/req/req.pcc"))

    def test_held_and_private(self):
        self.assertIn("needs held book 35e_mil", L.hold_reason(self.corpus, "35e/pub/req/req.pcc", self.repo))
        self.assertIsNone(L.hold_reason(self.corpus, "35e/pub/req_open/req_open.pcc", self.repo))
        self.assertIsNone(L.hold_reason(self.corpus, "35e/pub/no_req/no_req.pcc", self.repo))
        rows = {r["id"]: r["hold"] for r in ST.private_rows(self.corpus, "35e")}
        self.assertEqual(rows.get("35e_req"), "need 35e_mil")


class PermissionFileHold(unittest.TestCase):
    """Fix lane 5 F1 b: a book whose folder holds a permission file is held as R4 (a private deal) and is on the
    private-repo list: a file the `.pcc` names in an `EXTRAFILE:` line (also the `#EXTRAFILE:` comment) whose name
    holds `permission`, or a file of the `.pcc`'s folder whose name starts with `permission` (case ignored). An
    `OGL.txt` named the same way holds nothing."""

    def setUp(self):
        self.tmp = hold_corpus(Path(tempfile.mkdtemp(prefix="system_lane_f1b_")))
        self.corpus, self.repo = str(self.tmp / "corpus"), str(self.tmp / "repo")
        ogl = "COPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
        books = {
            "35e/pub/web/web.pcc": "CAMPAIGN:Web\nISOGL:YES\n" + ogl + "# Do not remove the EXTRAFILE comment.\n"
                                   "#EXTRAFILE:OGL.txt\n#EXTRAFILE:Mail_Permission.txt\nSPELL:web.lst\n",
            "35e/pub/web/web.lst": "Web\tSCHOOL:Evocation\n",
            "35e/pub/web/OGL.txt": "OPEN GAME LICENSE Version 1.0a\n",
            "35e/pub/web/Mail_Permission.txt": "a private mail\n",
            "35e/pub/loose/loose.pcc": "CAMPAIGN:Loose\nISOGL:YES\n" + ogl + "SPELL:loose.lst\n",
            "35e/pub/loose/loose.lst": "Loose\tSCHOOL:Evocation\n",
            "35e/pub/loose/PERMISSION.txt": "a private mail\n",
            "35e/pub/oglx/oglx.pcc": "CAMPAIGN:Oglx\nISOGL:YES\n" + ogl + "#EXTRAFILE:OGL.txt\nSPELL:oglx.lst\n",
            "35e/pub/oglx/oglx.lst": "Oglx\tSCHOOL:Evocation\n",
            "35e/pub/oglx/OGL.txt": "OPEN GAME LICENSE Version 1.0a\n",
            "35e/pub/webneed/webneed.pcc": "CAMPAIGN:WebNeed\nISOGL:YES\n" + ogl + "PRECAMPAIGN:1,Web\nSPELL:wn.lst\n",
            "35e/pub/webneed/wn.lst": "Wn\tSCHOOL:Evocation\n",
        }
        for rel, text in books.items():
            (self.tmp / "corpus" / rel).parent.mkdir(parents=True, exist_ok=True)
            (self.tmp / "corpus" / rel).write_text(text)
        S._OWNERS.clear()
        L._OWN_HOLDS.clear()

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def test_places_and_holds(self):
        self.assertEqual(L.private_deal_places(self.corpus, "35e/pub/web/web.pcc"),
                         [("35e/pub/web/web.pcc", 6, "permission file Mail_Permission.txt")])
        self.assertEqual(L.private_deal_places(self.corpus, "35e/pub/loose/loose.pcc"),
                         [("35e/pub/loose/PERMISSION.txt", 0, "permission file PERMISSION.txt")])
        self.assertEqual(L.private_deal_places(self.corpus, "35e/pub/oglx/oglx.pcc"), [])
        self.assertIn("permission file", L.hold_reason(self.corpus, "35e/pub/web/web.pcc", self.repo))
        self.assertIn("permission file", L.hold_reason(self.corpus, "35e/pub/loose/loose.pcc", self.repo))
        self.assertIsNone(L.hold_reason(self.corpus, "35e/pub/oglx/oglx.pcc", self.repo))
        self.assertIn("needs held book 35e_web", L.hold_reason(self.corpus, "35e/pub/webneed/webneed.pcc", self.repo))
        rows = {r["id"]: r["hold"] for r in ST.private_rows(self.corpus, "35e")}
        self.assertEqual((rows.get("35e_web"), rows.get("35e_loose"), rows.get("35e_webneed")),
                         ("own", "own", "need 35e_web"))
        self.assertNotIn("35e_oglx", rows)


class SystemBookRoot(unittest.TestCase):
    """Combine lane C3: a system book lives at `data/pcgen-systems/<S>/corpus/<id>/`, never under `data/corpus` (the
    folder the app lists and bundles); a Pathfinder or Starfinder book stays at `data/corpus/<id>/`. One root function
    (`system_lane.book_rel`, `book_root`) is used by the run, the check, the gate, the status and the trial."""

    def test_the_root_function(self):
        self.assertEqual(S.book_rel("35e_x"), "data/pcgen-systems/35e/corpus/35e_x")
        self.assertEqual(S.book_rel("3e_x"), "data/pcgen-systems/3e/corpus/3e_x")
        self.assertEqual(S.book_rel("darwins_world_2_x"), "data/pcgen-systems/darwins_world_2/corpus/darwins_world_2_x")
        self.assertEqual(S.book_rel("blood_of_the_ancients"), "data/corpus/blood_of_the_ancients")
        self.assertEqual(S.book_root("/r", "sagaborn_rpg_y"), "/r/data/pcgen-systems/sagaborn_rpg/corpus/sagaborn_rpg_y")
        self.assertEqual(S.book_root("/r", "some_book"), "/r/data/corpus/some_book")
        self.assertEqual(S.system_corpus_rel("modern"), "data/pcgen-systems/modern/corpus")
        self.assertEqual(L.system_of_id("35e_x"), "35e")
        self.assertIsNone(L.system_of_id("some_book"))

    def test_a_run_writes_only_under_the_system_root(self):
        files = {"b_feats.lst": "Steady Hand\tCATEGORY:FEAT\tTYPE:General\tDESC:steady\n"}
        pcc = "CAMPAIGN:Rooted\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nABILITY:b_feats.lst\n"
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_root_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/rooted/b.pcc", files, pcc)
            repo = tmp / "repo"
            self.assertEqual(root, repo / "data/pcgen-systems/35e/corpus" / m["id"])
            self.assertTrue((root / "book.json").is_file())
            self.assertTrue((root / "LICENSE.json").is_file())
            self.assertFalse((repo / "data/corpus").exists(), "a system run wrote under data/corpus")
            written = sorted(str(p.relative_to(repo)) for p in repo.rglob("*") if p.is_file())
            self.assertTrue(written and all(w.startswith(f"data/pcgen-systems/35e/corpus/{m['id']}/") for w in written),
                            written)
            old = os.environ.get("PCGEN_CORPUS_ROOT")
            os.environ["PCGEN_CORPUS_ROOT"] = str(tmp / "corpus")
            try:
                errs = L.check(str(repo), m["id"])
            finally:
                if old is None:
                    os.environ.pop("PCGEN_CORPUS_ROOT", None)
                else:
                    os.environ["PCGEN_CORPUS_ROOT"] = old
            self.assertFalse([e for e in errs if "missing" in e or "data/corpus" in e], errs)
            self.assertEqual(L.pi_gate(str(root), str(tmp / "corpus"), "35e/pub/rooted/b.pcc"), [])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_the_status_and_the_skip_read_the_system_root(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_rootst_"))
        try:
            subprocess.run(["git", "init", "-q", str(tmp)], check=True)
            (tmp / "data/pcgen-systems/35e/corpus/35e_x").mkdir(parents=True)
            (tmp / "data/pcgen-systems/35e/corpus/35e_x/book.json").write_text("{}")
            subprocess.run(["git", "-C", str(tmp), "add", "data"], check=True)
            subprocess.run(["git", "-C", str(tmp), "-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"],
                           check=True)
            subprocess.run(["git", "-C", str(tmp), "update-ref", "refs/remotes/origin/system/all", "HEAD"], check=True)
            subprocess.run(["git", "-C", str(tmp), "update-ref", "refs/remotes/origin/system/35e", "HEAD"], check=True)
            self.assertEqual(ST.tracked_books(str(tmp), "35e", branch="system/all"), {"35e_x"})
            self.assertEqual(ST.tracked_books(str(tmp), "3e", branch="system/all"), set())
            self.assertEqual(L.done(str(tmp), "35e_x", check_fn=lambda r, b: []),
                             (True, "folder on origin/system/35e, check green or yellow"))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class StatusBranchOption(unittest.TestCase):
    """Rulings lane S1 (R5): on `system/<S>-clean` the status reads the folders of that branch: `--branch <name>`
    (default `system/<S>`) names the `origin/` branch whose tree `folder on origin/system` reads."""

    def test_the_branch_named_is_read(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_br_"))
        try:
            subprocess.run(["git", "init", "-q", str(tmp)], check=True)
            (tmp / "data/corpus/35e_x").mkdir(parents=True)
            (tmp / "data/corpus/35e_x/book.json").write_text("{}")
            subprocess.run(["git", "-C", str(tmp), "add", "data"], check=True)
            subprocess.run(["git", "-C", str(tmp), "-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"],
                           check=True)
            subprocess.run(["git", "-C", str(tmp), "update-ref", "refs/remotes/origin/system/35e-clean", "HEAD"],
                           check=True)
            self.assertEqual(ST.tracked_books(str(tmp), "35e"), set())
            self.assertEqual(ST.tracked_books(str(tmp), "35e", branch="system/35e-clean"), {"35e_x"})
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class CopyrightPermission(unittest.TestCase):
    """System lane modern B5: the permission rule reads `COPYRIGHT:` lines too; a sentence of a `COPYRIGHT:` line that
    speaks only of artwork, a cover or a logo holds no book (no image is ever written)."""

    OGL = "COPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"

    def reason(self, copyright_line):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_b5_"))
        try:
            rel = "modern/pub/b/b.pcc"
            (tmp / "corpus/modern/pub/b").mkdir(parents=True)
            (tmp / "corpus" / rel).write_text("CAMPAIGN:B\nGAMEMODE:Modern\nISOGL:YES\n" + self.OGL + copyright_line
                                              + "\nSPELL:b.lst\n")
            (tmp / "corpus/modern/pub/b/b.lst").write_text("Light\tSCHOOL:Evocation\n")
            (tmp / "repo").mkdir()
            S._OWNERS.clear()
            L._OWN_HOLDS.clear()
            return L.hold_reason(str(tmp / "corpus"), rel, str(tmp / "repo"))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_a_permission_sentence_in_a_copyright_line_holds(self):
        r = self.reason("COPYRIGHT:Gear Book, Copyright 2004, Small House. Its names are trademarks used with permission.")
        self.assertIsNotNone(r)
        self.assertIn("permission or policy sentence in its .pcc (line(s) 5)", r)

    def test_an_artwork_cover_or_logo_sentence_does_not_hold(self):
        for line in ("COPYRIGHT:Gear Book, Copyright 2004, Small House. Included artwork is Ann Bee and is included by "
                     "permission. Copyright 2008, Small House.",
                     "COPYRIGHT:Gear Book, Copyright 2004, Small House. Cover art used by permission.",
                     "COPYRIGHT:Gear Book, Copyright 2004. The logo is a trademark of Small House."):
            self.assertIsNone(self.reason(line), line)

    def test_fix5_f7_the_artwork_exception_reads_infotext_and_license_lines(self):
        """Fix lane 5 F7: an `INFOTEXT:` or `LICENSE:` sentence only about artwork, a cover or a logo holds no book; a
        permission sentence beside it still holds."""
        for line in ("INFOTEXT:Cover art used by permission.", "LICENSE:The logo is a trademark of Small House."):
            self.assertIsNone(self.reason(line), line)
        r = self.reason("INFOTEXT:Cover art used by permission. Its names are used under licence by permission.")
        self.assertIn("permission or policy sentence in its .pcc (line(s) 5)", r)

    @unittest.skipUnless(CORPUS and (Path(CORPUS) / "3e").is_dir(), "needs the pinned PCGen checkout")
    def test_fix5_f7_no_real_book_changes_its_hold_state(self):
        """Every `INFOTEXT:`/`LICENSE:` line of the 11 systems that the permission words find (`PERMISSION`) holds a
        sentence that is not only about artwork, so the wider exception changes no book's hold state."""
        import re as _re
        lines = 0
        for system in S.SYSTEMS:
            for dirpath, _d, files in os.walk(Path(CORPUS) / system):
                for f in files:
                    if not f.endswith(".pcc"):
                        continue
                    for line in S.read_file(os.path.join(dirpath, f)).split("\n"):
                        for t, v in S.pcc_tags(line):
                            if t in ("INFOTEXT", "LICENSE") and L.PERMISSION.search(v):
                                lines += 1
                                self.assertTrue(any(L.PERMISSION.search(x) and not L.ARTWORK_ONLY.search(x)
                                                    for x in _re.split(r"(?<=[.!?;])\s+", v)), (f, t))
        self.assertGreater(lines, 0)


class OpenLicenceByPermission(unittest.TestCase):
    """More books lane M1 (operator ruling 2026-12-26): a `.pcc` line that states the book is printed under the open
    licences 'by permission' of the system's publisher is the ordinary open licence statement, not a private deal.
    In such a line the ordinary licence sentences beside it (the OGL use sentence, the publisher's trademark notice,
    the trademark disclaimer, the reservation of the closed portions) hold no book. Everything else still holds:
    another permission sentence, `ISLICENSED:YES`, the same sentences in a line with no by-permission statement."""

    BY = ("INFOTEXT:This printing of Small Book is done under version 1.0a of the Open Game License and the D20 System "
          "Trademark License version 6.0 and the System Reference Document by permission from Wizards of the Coast. ")
    ORDINARY = ("Open Game Content may only be used under and in accordance with the terms of the OGL as fully set "
                "forth in the Legal Appendix. Reproduction or use without the written permission of the publisher is "
                "expressly forbidden, except for the purpose of review or use consistent with the limited license "
                "above. The mention of or reference to any company or product in these pages is not a challenge to "
                "the trademark or copyright concerned. Wizards of the Coast. are Registered Trademarks of Wizards of "
                "the Coast, and are used with Permission.")

    def reason(self, line, head="CAMPAIGN:B\nGAMEMODE:35e\nISOGL:YES\n"):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_m1_"))
        try:
            rel = "35e/pub/b/b.pcc"
            (tmp / "corpus/35e/pub/b").mkdir(parents=True)
            (tmp / "corpus" / rel).write_text(head + CopyrightPermission.OGL + line + "\nSPELL:b.lst\n")
            (tmp / "corpus/35e/pub/b/b.lst").write_text("Light\tSCHOOL:Evocation\n")
            (tmp / "repo").mkdir()
            S._OWNERS.clear()
            L._OWN_HOLDS.clear()
            return L.hold_reason(str(tmp / "corpus"), rel, str(tmp / "repo"))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_the_by_permission_line_with_its_ordinary_sentences_holds_no_book(self):
        self.assertIsNone(self.reason(self.BY + self.ORDINARY))
        self.assertIsNone(self.reason(self.BY.rstrip()))

    def test_another_permission_sentence_in_the_same_line_still_holds(self):
        r = self.reason(self.BY + "Proper names from Small Book are used here with his permission.")
        self.assertIn("permission or policy sentence in its .pcc (line(s) 5)", r or "")

    def test_the_ordinary_sentences_without_the_by_permission_statement_still_hold(self):
        r = self.reason("INFOTEXT:" + self.ORDINARY)
        self.assertIn("permission or policy sentence in its .pcc (line(s) 5)", r or "")

    def test_a_use_policy_sentence_still_holds(self):
        r = self.reason(self.BY + "This dataset uses trademarks owned by Small House, which are used under its "
                        "Community Use Policy.")
        self.assertIn("permission or policy sentence in its .pcc (line(s) 5)", r or "")

    def test_islicensed_still_holds(self):
        r = self.reason(self.BY + self.ORDINARY, head="CAMPAIGN:B\nGAMEMODE:35e\nISOGL:YES\nISLICENSED:YES\n")
        self.assertIn("ISLICENSED:YES in its .pcc", r or "")

    @unittest.skipUnless(CORPUS and (Path(CORPUS) / "3e").is_dir(), "needs the pinned PCGen checkout")
    def test_one_real_line_has_the_by_permission_shape(self):
        """The shape is narrow: over the 11 systems one `.pcc` line has it (the ruling's book), and that book's own
        permission rule no longer holds it."""
        found = []
        for system in S.SYSTEMS:
            for dirpath, _d, files in os.walk(Path(CORPUS) / system):
                for f in files:
                    if f.endswith(".pcc"):
                        rel = os.path.relpath(os.path.join(dirpath, f), CORPUS).replace(os.sep, "/")
                        for n, line in enumerate(S.read(CORPUS, rel).splitlines(), 1):
                            if L.open_by_permission_line(line):
                                found.append((rel, n))
        self.assertEqual(found, [("35e/nitehawk_interactive/shadmar/shadmar.pcc", 29)])
        self.assertEqual(L.permission_line_places(CORPUS, found[0][0]), [])


class LicenceFromTheNeedingBook(unittest.TestCase):
    """More books lane M2 (operator ruling 2026-12-26): a book with no licence line, on the short list
    `system_lane.LICENCE_FROM_NEEDING_BOOK`, needed by an open book, is open content under the licence of the book that
    needs it, and its LICENSE.json takes that book's licence fields and says so. Off the list, or with no open book
    that needs it, it stays not open."""

    HELPER = "5e/wizards_of_the_coast/universal_rules/_universal_rules.pcc"
    SRD = "5e/wizards_of_the_coast/srd5/_system_reference_document_5.0.pcc"

    def corpus(self, helper=HELPER, srd_open=True):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_m2_"))
        self.addCleanup(shutil.rmtree, tmp, True)
        h = tmp / helper
        h.parent.mkdir(parents=True)
        h.write_text("CAMPAIGN:Helper\nKEY:5e - Helper\n#GAMEMODE:5e\nABILITY:ur_abilities.lst\n")
        (h.parent / "ur_abilities.lst").write_text("Help\tCATEGORY:Special Ability\tDESC:x\n")
        srd = tmp / self.SRD
        srd.parent.mkdir(parents=True)
        inc = os.path.relpath(h, srd.parent).replace(os.sep, "/")
        srd.write_text("CAMPAIGN:Core\nGAMEMODE:5e\nCOPYRIGHT:Core Copyright 2016, Big House.\n"
                       f"PCC:{inc}\nSPELL:srd5_spells.lst\n")
        (srd.parent / "srd5_spells.lst").write_text("Light\tSCHOOL:Evocation\n")
        if srd_open:
            (srd.parent / "OGL.txt").write_text("OPEN GAME LICENSE Version 1.0a\n")
        (tmp / "repo").mkdir()
        S._OWNERS.clear()
        L._OWN_HOLDS.clear()
        return str(tmp), helper

    def test_a_listed_book_needed_by_an_open_book_is_open_under_its_licence(self):
        c, h = self.corpus()
        self.assertEqual(S.licence_source(c, h), self.SRD)
        self.assertTrue(S.is_open(c, h))
        self.assertIn("5e_system_reference_document_5_0", S.open_basis(c, h))
        self.assertIsNone(L.hold_reason(c, h, os.path.join(c, "repo")))
        self.assertIsNone(L.hold_reason(c, self.SRD, os.path.join(c, "repo")))

    def test_a_book_off_the_list_stays_not_open(self):
        c, h = self.corpus(helper="5e/wizards_of_the_coast/other_rules/_other_rules.pcc")
        self.assertEqual(S.licence_source(c, h), h)
        self.assertFalse(S.is_open(c, h))
        self.assertIn("not open content", L.hold_reason(c, self.SRD, os.path.join(c, "repo")) or "")

    def test_a_listed_book_with_no_open_book_that_needs_it_stays_not_open(self):
        c, h = self.corpus(srd_open=False)
        self.assertEqual(S.licence_source(c, h), h)
        self.assertFalse(S.is_open(c, h))

    def test_the_list_has_one_entry(self):
        self.assertEqual(sorted(S.LICENCE_FROM_NEEDING_BOOK), [self.HELPER])

    @unittest.skipUnless(CORPUS and (Path(CORPUS) / "5e").is_dir() and shutil.which("book_lane_data"),
                         "needs the pinned PCGen checkout and book_lane_data on PATH")
    def test_the_real_helper_is_written_with_the_needing_books_licence(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_m2_run_"))
        self.addCleanup(shutil.rmtree, tmp, True)
        S._OWNERS.clear()
        L._OWN_HOLDS.clear()
        book = S.book_id(CORPUS, self.HELPER)
        L.run_system(str(tmp), book, self.HELPER, CORPUS, "0" * 40)
        lic = json.loads((Path(S.book_root(str(tmp), book)) / "LICENSE.json").read_text())
        self.assertEqual(lic["section_15"], S.section_15_parts(CORPUS, self.SRD)[0])
        self.assertEqual(lic["licence_from"]["book"], "5e_system_reference_document_5_0")
        self.assertEqual(lic["licence_from"]["pcgen_path"], self.SRD)
        self.assertIn("2026-12-26", lic["licence_from"]["ruling"])
        self.assertIn("5e_system_reference_document_5_0", lic["license_declaration"]["open_game_content"])
        m = json.loads((Path(S.book_root(str(tmp), book)) / "book.json").read_text())
        self.assertEqual(m["license"]["licence_from"], "5e_system_reference_document_5_0")
        # more books lane part 2, P5: a todo entry on the COPYRIGHT lines names the .pcc that supplies the licence
        cr = [t for t in m["todo"] if "COPYRIGHT" in t["what"]]
        self.assertTrue(cr, m["todo"])
        for t in cr:
            self.assertIn(self.SRD, t["command"])
            self.assertNotIn(self.HELPER, t["command"])
            self.assertEqual(t["where"], self.SRD)


class PiReviewBooksComeIn(unittest.TestCase):
    """More books lane M3 (operator ruling 2026-12-26): a marked name that is also a rules word of the system no longer
    holds the book; it is hidden in its own record only (name, key, description, file name), and book.json keeps the
    `pi_review` note. A `LICENSE:` line that claims names still holds (`HoldRules`)."""

    SRD = {"35e/wizards_of_the_coast/rsrd/basics/_rsrd_basics.pcc": "CAMPAIGN:Core\nISOGL:YES\nRACE:r.lst\n",
           "35e/wizards_of_the_coast/rsrd/basics/r.lst": "Zombie\tTYPE:Undead\tSIZE:M\n"}
    PCC = ("CAMPAIGN:Setting\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nDOMAIN:setting_domains.lst\n"
           "RACE:setting_races.lst\n")
    FILES = {"setting_domains.lst": "Undead\tNAMEISPI:YES\tDESC:the Undead domain of the setting\n",
             "setting_races.lst": "Ghoul Kin\tTYPE:Undead\tSIZE:M\tDESC:a kin\n"}

    def test_a_marked_rules_word_holds_no_book_and_book_json_keeps_the_note(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_m3_"))
        self.addCleanup(shutil.rmtree, tmp, True)
        m, root = scratch_run(tmp, "35e/pub/setting/setting.pcc", self.FILES, self.PCC, extra=self.SRD)
        L._OWN_HOLDS.clear()
        self.assertIsNone(L.hold_reason(str(tmp / "corpus"), "35e/pub/setting/setting.pcc", str(tmp / "repo")))
        self.assertEqual(m["license"]["pi_review"], "needed")
        self.assertIn("2026-12-26", m["license"]["pi_review_note"])
        self.assertIn("own record only", m["license"]["pi_review_note"])
        self.assertFalse([e for e in L.check(str(tmp / "repo"), "35e_setting") if e.startswith("held")])


class SmallDefectsM5(unittest.TestCase):
    """More books lane M5. (a) `d20` race rule: a RACE row with `CR:` and no `MONSTERCLASS:`, `FAVCLASS:`, `PC` TYPE
    segment or `LEVELADJUSTMENT:` is still a race when it is a Humanoid player race that gives a starting feat and a
    choice of its sub-templates (`RACETYPE:Humanoid`, `STARTFEATS:`, `TEMPLATE:CHOOSE:`); without any of the three it
    stays a monster. (b) the PCGen data team's conversion line of an OGL text file's Section 15 is an entry though it
    names no year (or prints it with five digits)."""

    ELF = ["Elf (Reef)", "OUTPUTNAME:Reef Elf", "STARTFEATS:1", "SIZE:M", "RACETYPE:Humanoid",
           "TEMPLATE:CHOOSE:Coral Elf|Weed Elf", "CR:1/2"]

    def r(self, fields):
        return INV.refine_kind("race", fields, set(), set(), set(), pc_race_rule=True, race_rule="d20")

    def test_a_humanoid_player_race_with_a_template_choice_is_a_race(self):
        self.assertEqual(self.r(self.ELF), "race")
        for drop in ("STARTFEATS:1", "RACETYPE:Humanoid", "TEMPLATE:CHOOSE:Coral Elf|Weed Elf"):
            self.assertEqual(self.r([f for f in self.ELF if f != drop]), "monster", drop)
        self.assertEqual(self.r([f if f != "RACETYPE:Humanoid" else "RACETYPE:Construct" for f in self.ELF]),
                         "monster")
        self.assertEqual(self.r(self.ELF + ["MONSTERCLASS:Humanoid:1"]), "monster")

    def section_15(self, last):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_m5b_"))
        self.addCleanup(shutil.rmtree, tmp, True)
        (tmp / "OGL.txt").write_text("OPEN GAME LICENSE Version 1.0a\n\n15 COPYRIGHT NOTICE\n"
                                     "Open Game License v 1.0 Copyright 2000, Wizards of the Coast, Inc.\n"
                                     "Small Book copyright 2002, Ann Bee.\n" + last + "\n\nEnd of License\n")
        return S.text_section_15(str(tmp / "OGL.txt"))

    def test_c_a_race_mod_row_of_a_monster_is_filed_with_its_target(self):
        """(c): a RACE `.MOD` row of another book's record is filed in the kind of its target row: `monster_mod/` when
        the system's race rule makes the target a monster, `race_mod/` otherwise."""
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_m5c_"))
        self.addCleanup(shutil.rmtree, tmp, True)
        srd = {"35e/wizards_of_the_coast/rsrd/basics/_rsrd_basics.pcc": "CAMPAIGN:Core\nISOGL:YES\nRACE:r.lst\n",
               "35e/wizards_of_the_coast/rsrd/basics/r.lst": "Gnollkin\tMONSTERCLASS:Humanoid:2\tCR:1\n"
                                                             "Elfkin\tFAVCLASS:Wizard\tSIZE:M\n"}
        m, root = scratch_run(tmp, "35e/pub/alt/alt.pcc", {
            "alt_races.lst": "Gnollkin.MOD\tLANGBONUS:Common\nElfkin.MOD\tLANGBONUS:Sylvan\n"},
            "CAMPAIGN:Alt\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nRACE:alt_races.lst\n", extra=srd)
        folders = {p.parent.name: json.loads(p.read_text())["data"]["mod_of"] for p in root.rglob("*.json")
                   if p.parent.name.endswith("_mod")}
        self.assertEqual(folders["monster_mod"], {"kind": "monster", "key": "Gnollkin", "category": None})
        self.assertEqual(folders["race_mod"], {"kind": "race", "key": "Elfkin", "category": None})

    def test_b_the_conversion_line_is_an_entry(self):
        for last in ("PCGen dataset conversion for Small Book, PCGen Data team (Including, but not limited to Ann Bee)",
                     "PCGen dataset conversion for Small Book Copyright 20078, PCGen Data Team (including Ann Bee)"):
            got = self.section_15(last)
            self.assertEqual(len(got), 3, got)
            self.assertEqual(got[-1], last)
        self.assertEqual(len(self.section_15("Some other text with no year.")), 2)


class ModRowIsNeverAnOrdinaryRecord(unittest.TestCase):
    """H4: a `.MOD` row whose target an own row of the book declares (by key, in a file of the same `.pcc` tag,
    whatever kind the classifier gives the two rows) is merged into that record and writes no record of its own; any
    other own `.MOD` row is a `<kind>_mod/` record with `mod_of`; no record lists its own row in `data.mods`;
    `rows.mod_rows_merged` counts only rows merged into another record."""

    def test_mod_rows(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_h4_"))
        try:
            core = {"35e/pub/core/core.pcc": "CAMPAIGN:Core\nKEY:Core\nISOGL:YES\nRACE:core_races.lst\n",
                    "35e/pub/core/core_races.lst": "Gnoll\tRACETYPE:Humanoid\tTYPE:Humanoid\tSIZE:M\n"}
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_races.lst": "Daemon (Cacodaemon)\tRACETYPE:Outsider\tTYPE:Outsider\tCR:3\tSIZE:M\tMONSTERCLASS:Outsider:3\n"
                               "Daemon (Cacodaemon).MOD\tBONUS:STAT|STR|2\n"
                               "Gnoll.MOD\tLANGBONUS:Abyssal\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nPRECAMPAIGN:1,INCLUDES=Core\n"
                "RACE:b_races.lst\n", extra=core)
            recs = [(p.parent.name, json.loads(p.read_text())) for p in root.rglob("*.json")
                    if p.name not in ("book.json", "LICENSE.json")]
            rows = (tmp / "corpus/35e/pub/b/b_races.lst").read_text().split("\n")
            ordinary_mod = [(k, r["source"]["line"]) for k, r in recs if not k.endswith("_mod")
                            and rows[r["source"]["line"] - 1].split("\t", 1)[0].endswith(".MOD")]
            self.assertEqual(ordinary_mod, [])
            for _k, r in recs:
                self.assertNotIn((r["source"]["path"], r["source"]["line"]),
                                 [(x["path"], x["line"]) for x in r["data"].get("mods", [])])
            daemon = [r for k, r in recs if r["source"]["line"] == 1]
            self.assertEqual([x["line"] for x in daemon[0]["data"]["mods"]], [2])
            mods = [(k, r["data"]["mod_of"]["key"]) for k, r in recs if k.endswith("_mod")]
            self.assertEqual(mods, [("race_mod", "Gnoll")])
            self.assertEqual(m["rows"]["mod_rows_merged"], 1)
            self.assertEqual(m["rows"]["mod_rows_as_records"], 1)
            self.assertEqual(m["rows"]["mod_rows_not_merged"], [])
            held = {s for v in L.held_sources(str(root)).values() for s in v}
            self.assertNotEqual(L.system_state(m, held, "/bin/true")[0], "red")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class ModMatchesByKey(unittest.TestCase):
    """H5: the target of `X.MOD` is the record whose KEY is X, or whose name is X when it has no KEY (PCGen); a
    record named X with another KEY takes none of the `.MOD` rows of X."""

    def test_a_record_with_another_key_takes_no_mod_of_its_name(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_h5_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_abilities.lst": "Darkvision ~ 60\tCATEGORY:Special Ability\tKEY:Darkvision (Half-Bronze)\tDESC:bronze\n"
                                   "Darkvision ~ 60\tCATEGORY:Special Ability\tDESC:plain\n"
                                   "Darkvision ~ 60.MOD\tBONUS:VAR|Darkvision|60\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nABILITY:b_abilities.lst\n")
            recs = {json.loads(p.read_text())["source"]["line"]: json.loads(p.read_text())
                    for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            self.assertNotIn("mods", recs[1]["data"])
            self.assertEqual([x["line"] for x in recs[2]["data"]["mods"]], [3])
            self.assertEqual(m["rows"]["mod_rows_merged"], 1)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class DescriptionJoinsEveryDesc(unittest.TestCase):
    """H6: `description` joins every DESC token of the effective tokens that has no PRE part, in row order (one
    space between); with none such, the first real DESC (as before)."""

    def test_every_unconditioned_desc_is_joined(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_h6_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_spells.lst": "Glow\tSCHOOL:Evocation\tDESC:The target glows.\tDESC:It sheds light %1.|Radius"
                                "\tDESC:A wizard sees more.|PRECLASS:1,Wizard=1\n"
                                "Glow.MOD\tDESC:The glow fades at dawn.\n"
                                "Dim\tSCHOOL:Evocation\tDESC:Only for clerics.|PRECLASS:1,Cleric=1\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:b_spells.lst\n")
            recs = {json.loads(p.read_text())["source"]["line"]: json.loads(p.read_text())
                    for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")}
            self.assertEqual(recs[1]["data"]["description"],
                             "The target glows. It sheds light %1. The glow fades at dawn.")
            self.assertEqual(recs[1]["completeness"], "full")
            self.assertEqual(recs[3]["data"]["description"], "Only for clerics.")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class KindRuleNames(unittest.TestCase):
    """Operator ruling R1 (2026-12-25), replacing K1 of fix lane 4: a deity name that no row flags is no Product
    Identity: its record keeps its name and file name (the writers' rename of every deity, `ingest_simple_filename_kinds.
    NAME_ALWAYS_PI_KINDS`, is not applied to a system book) and the name is redacted nowhere. R2: a deity row flagged
    `NAMEISPI:YES` is renamed, and its name is redacted in every record of the book (a `PREDEITY` token, a
    description, a file name) and read by the gate. The hold rule's permission words hold `authorized`."""

    PCC = ("CAMPAIGN:Pantheon\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nDEITY:p_deities.lst\n"
           "ABILITY:p_feats.lst\n")
    FILES = {"p_deities.lst": "Vashra the Bright (Sun)\tKEY:Vashra Key\tOUTPUTNAME:Sunlord Qel\tDOMAINS:Sun\tDESC:god\n"
                              "Oskel the Grey\tNAMEISPI:YES\tDOMAINS:War\tDESC:a marked god\n",
             "p_feats.lst": "Blessing of Sunlord Qel\tCATEGORY:FEAT\tTYPE:General\tPREDEITY:1,Vashra the Bright (Sun)\t"
                            "DESC:a gift of Sunlord Qel, as Oskel the Grey knows\n"
                            "Plain Gift\tCATEGORY:FEAT\tTYPE:General\tDESC:Vashra Key and Vashra the Bright help\n"}
    SRD = {"35e/wizards_of_the_coast/rsrd/basics/_rsrd_basics.pcc": "CAMPAIGN:Core\nISOGL:YES\nCLASS:c.lst\n",
           "35e/wizards_of_the_coast/rsrd/basics/c.lst": "CLASS:Fighter\tHD:10\n"}

    def test_an_unflagged_deity_name_is_kept_and_a_flagged_one_is_redacted_everywhere(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_k1_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/pantheon/p.pcc", self.FILES, self.PCC, extra=self.SRD)
            corpus, pcc = str(tmp / "corpus"), "35e/pub/pantheon/p.pcc"
            strong, _narrow = __import__("system_records").split_pi(corpus, pcc)
            self.assertIn("Oskel the Grey", strong)
            for n in ("Vashra the Bright (Sun)", "Vashra the Bright", "Vashra Key", "Sunlord Qel"):
                self.assertNotIn(n, strong)
            deities = {p.name: json.loads(p.read_text()) for p in (root / "deity").glob("*.json")}
            self.assertEqual(len(deities), 2, list(deities))
            vashra = next((d for n, d in deities.items() if n.startswith("vashra")), None)
            self.assertIsNotNone(vashra, list(deities))
            self.assertEqual(vashra["data"]["name"], "Vashra the Bright (Sun)")
            self.assertFalse(vashra["codex_generated_name"])
            self.assertEqual(vashra["license"], "OGL")
            marked = next(d for n, d in deities.items() if not n.startswith("vashra"))
            self.assertTrue(marked["codex_generated_name"])
            for p in root.rglob("*"):
                self.assertNotIn("oskel", str(p.relative_to(root)).lower())
                if p.is_file():
                    self.assertNotIn("Oskel", p.read_text(), p)
            recs = [json.loads(p.read_text()) for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")]
            feat = next(r for r in recs if "p_feats" in r["source"]["path"] and r["source"]["line"] == 1)
            self.assertIn("Sunlord Qel", feat["data"]["description"])
            self.assertIn({"key": "PREDEITY", "value": "1,Vashra the Bright (Sun)"}, feat["data"]["raw_tokens"])
            plain = next(r for r in recs if "p_feats" in r["source"]["path"] and r["source"]["line"] == 2)
            self.assertIn("Vashra Key", plain["data"]["description"])
            self.assertEqual(L.pi_gate(str(root), corpus, pcc), [])
            planted = next(p for p in root.rglob("*.json") if "plain" in p.name)
            doc = json.loads(planted.read_text())
            doc["data"]["description"] = "as Oskel the Grey helps"
            planted.write_text(json.dumps(doc))
            hits = L.pi_gate(str(root), corpus, pcc)
            self.assertTrue(any("oskel the grey" in h for h in hits), hits)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_authorized_is_a_permission_word(self):
        self.assertTrue(L.PERMISSION.search("INFOTEXT:This entry was authorized for use in PCGen only"))



class StatusCellPipe(unittest.TestCase):
    """K2 (fix lane 4): a `|` inside a cell of the status table (game mode `35e|3e`) is escaped, so every row has
    the header's column count."""

    def test_a_pipe_in_a_cell_is_escaped(self):
        r = {c: "-" for c in ST.COLUMNS}
        r.update(id="35e_x", path="35e/p/x/x.pcc", type="book", records=0, game_mode="35e|3e")
        lines = ST.render("35e", [r]).splitlines()
        head = next(line for line in lines if line.startswith("| "))
        row = next(line for line in lines if line.startswith("| 35e_x"))
        cells = lambda line: len(__import__("re").split(r"(?<!\\)\|", line.strip().strip("|")))
        self.assertEqual(cells(row), cells(head), row)
        self.assertIn("35e\\|3e", row)



class OwnModRowsAllMerged(unittest.TestCase):
    """K3 (fix lane 4): an own `.MOD` row is merged or written, never left in `rows.mod_rows_not_merged`: a `.MOD`
    identity column with a token after a space (`CLASS:X.MOD PRE:.CLEAR`) is a `.MOD` row of X whose token applies;
    a `CATEGORY=FEAT|X.MOD` row is not taken as declared by an own row of key X in another category (it is written
    as a `feat_mod/` record)."""

    def test_a_space_after_mod_and_a_category_mismatch(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_k3_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/b/b.pcc", {
                "b_classes.lst": "CLASS:Warden\tHD:8\tPRESKILL:1,Climb=4\n"
                                 "CLASS:Warden.MOD PRE:.CLEAR\tPRESKILL:1,Survival=8\n",
                "b_abilities.lst": "Leadership\tCATEGORY:Special Ability\tDESC:leads\n",
                "b_feats.lst": "CATEGORY=FEAT|Leadership.MOD\tTYPE:PureHeart\n"},
                "CAMPAIGN:B\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nCLASS:b_classes.lst\n"
                "ABILITY:b_abilities.lst\nABILITY:b_feats.lst\n")
            self.assertEqual(m["rows"].get("mod_rows_not_merged"), [], m["rows"])
            warden = next(json.loads(p.read_text()) for p in root.rglob("warden*.json"))
            self.assertEqual([x["line"] for x in warden["data"]["mods"]], [2])
            eff = warden["data"]["effective_tokens"]
            self.assertIn({"key": "PRESKILL", "value": "1,Survival=8"}, eff)
            self.assertNotIn({"key": "PRESKILL", "value": "1,Climb=4"}, eff)
            feat = [json.loads(p.read_text()) for p in root.glob("feat_mod/*.json")]
            self.assertEqual([(f["data"]["mod_of"]["key"], f["data"]["mod_of"]["category"]) for f in feat],
                             [("Leadership", "FEAT")])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)



CORE_3E = "3e/wizards_of_the_coast/srd/basics/srdbasic.pcc"
HAVE_3E = bool(CORPUS) and (Path(CORPUS) / CORE_3E).is_file()


class System3e(unittest.TestCase):
    """System lane 3e B1: `3e` is a system of the tools: its game mode `3e`, its SRD folder (the rules-word list and
    the `.COPY=` base), the id prefix `3e_`, the status and hand-list file names. A `35e` path stays `35e`."""

    def test_the_entry(self):
        self.assertEqual(S.SYSTEMS["3e"], {"game_mode": "3e", "core": "3e/wizards_of_the_coast/srd",
                                           "race_rule": "d20"})  # fix lane 6 G3 a
        self.assertEqual(S.system_of("3e/pub/book/book.pcc"), "3e")
        self.assertEqual(S.system_of("35e/pub/book/book.pcc"), "35e")
        self.assertEqual(Path(L.holds_file("/r", "3e")), Path(L.holds_file("/r", "35e")).with_name("3e-holds.tsv"))
        # the folder, by its parts as the tool joins them (a joined path literal in code is a package path read)
        self.assertEqual(Path(L.holds_file("/r", "35e")).relative_to("/r").parts,
                         ("docs", "stc", "system-lanes", "35e-holds.tsv"))
        self.assertEqual(L.system_of_id("3e_x"), "3e")
        self.assertEqual(L.system_of_id("35e_x"), "35e")

    @unittest.skipUnless(HAVE_3E, "no pinned PCGen checkout with 3e")
    def test_the_real_3e_books(self):
        self.assertEqual(S.book_id(CORPUS, CORE_3E), "3e_srdbasic")
        ids = {}
        for pcc in S.system_pccs(CORPUS, "3e"):
            i = S.book_id(CORPUS, pcc)
            self.assertNotIn(i, ids, f"{pcc} and {ids.get(i)}")
            ids[i] = pcc
            self.assertTrue(i.startswith("3e_"), i)
        self.assertTrue(S.in_game_mode(CORPUS, CORE_3E))
        import system_records as SR
        rw = SR.rules_words(CORPUS, "3e")
        self.assertIn("humanoid", rw)
        self.assertIn("magic missile", rw)


CORE_MODERN = "modern/wizards_of_the_coast/msrd/basics/modern_basics/modernbasics.pcc"
HAVE_MODERN = bool(CORPUS) and (Path(CORPUS) / CORE_MODERN).is_file()


class NoFixedBlacklistInSystemBooks(unittest.TestCase):
    """Operator ruling R1 (2026-12-25): the writers' fixed Pathfinder term list (`pi_scrub.PI_BLACKLIST_TERMS`) hides
    nothing in a system book: an unflagged term in a name, a description or a token is kept. R2: `DESCISPI:YES` still
    hides the description. (The term is read from the list at run time; none is written here.)"""

    def test_an_unflagged_list_term_is_kept_and_a_flagged_description_is_hidden(self):
        import pi_scrub
        term = next(t for t in pi_scrub.PI_BLACKLIST_TERMS if t.isalpha() and len(t) >= 6)
        files = {"p_feats.lst": f"Gift of {term}\tCATEGORY:FEAT\tTYPE:General.{term}\tDESC:a gift from {term}\n"
                                "Quiet Gift\tCATEGORY:FEAT\tTYPE:General\tDESCISPI:YES\tDESC:a secret gift\n"}
        pcc = "CAMPAIGN:Gifts\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nABILITY:p_feats.lst\n"
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_r1bl_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/gifts/p.pcc", files, pcc, extra=KindRuleNames.SRD)
            recs = {r["source"]["line"]: r for r in (json.loads(p.read_text()) for p in root.rglob("*.json")
                                                     if p.name not in ("book.json", "LICENSE.json"))}
            gift = recs[1]
            self.assertEqual(gift["data"]["name"], f"Gift of {term}")
            self.assertIn(term, gift["data"]["description"])
            self.assertIn({"key": "TYPE", "value": f"General.{term}"}, gift["data"]["raw_tokens"])
            self.assertFalse(gift["codex_generated_name"])
            self.assertEqual(gift["license"], "OGL")
            self.assertEqual(recs[2]["data"]["description"], "[redacted PI]")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class NoFixedListInOwnNameTokens(unittest.TestCase):
    """Fix lane 5 F4 (R1): the fixed Pathfinder term list of `pi_scrub.scrub_name_pi_tokens` hides nothing in a system
    book, also in a record whose own name is flagged: a token that holds an unflagged list term is kept (only the own
    name goes, F3). Pathfinder keeps the list: `pi_scrub.scrub_name_pi_tokens` still hides the token. (The term is
    read from the list at run time; none is written here.)"""

    def test_system_keeps_the_term_and_pathfinder_hides_it(self):
        import pi_scrub
        term = next(t for t in pi_scrub.PI_BLACKLIST_TERMS if t.isalpha() and len(t) >= 6)
        files = {"p_feats.lst": f"Zorbak's Gift\tNAMEISPI:YES\tCATEGORY:FEAT\tTYPE:General.{term}\t"
                                f"DESC:a gift from {term}\n"}
        pcc = "CAMPAIGN:Gifts\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nABILITY:p_feats.lst\n"
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f4_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/gifts/p.pcc", files, pcc, extra=KindRuleNames.SRD)
            rec = next(json.loads(p.read_text()) for p in root.rglob("*.json")
                       if p.name not in ("book.json", "LICENSE.json"))
            self.assertTrue(rec["codex_generated_name"])
            self.assertIn({"key": "TYPE", "value": f"General.{term}"}, rec["data"]["raw_tokens"])
            self.assertIn(term, rec["data"]["description"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
        toks, hit = pi_scrub.scrub_name_pi_tokens([{"key": "TYPE", "value": f"General.{term}"}], "Zorbak's Gift",
                                                  "Zorbak's Gift")
        self.assertTrue(hit)
        self.assertEqual(toks, [{"key": "TYPE", "value": pi_scrub.REDACTED_PI_MARKER}])


class NoDeityRow(unittest.TestCase):
    """System lane modern B5: a deity row named `None` (the SRD's `no deity` choice) keeps the name `None`, is not
    renamed, and `None` is redacted nowhere (`FACT:Symbol|None`, a description). Operator ruling R1 (2026-12-25):
    another unflagged deity row of the file is not renamed or redacted either."""

    PCC = "CAMPAIGN:Pantheon\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nDEITY:p_deities.lst\nABILITY:p_feats.lst\n"
    FILES = {"p_deities.lst": "None\tDOMAINS:ANY\tDESC:None\tFACT:Symbol|None\n"
                              "Vashra the Bright\tDOMAINS:Sun\tDESC:god\n",
             "p_feats.lst": "Plain Gift\tCATEGORY:FEAT\tTYPE:General\tDESC:None of the gods, not Vashra the Bright\n"}

    def test_a_none_row_is_not_renamed_and_not_redacted(self):
        import system_records as SR
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_mb5_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/pantheon/p.pcc", self.FILES, self.PCC, extra=KindRuleNames.SRD)
            corpus, pcc = str(tmp / "corpus"), "35e/pub/pantheon/p.pcc"
            self.assertFalse(hasattr(SR, "book_kind_names"))  # R1: no name list by kind
            deities = {p.name: json.loads(p.read_text()) for p in (root / "deity").glob("*.json")}
            self.assertEqual(len(deities), 2, list(deities))
            none = deities.get("none.json")
            self.assertIsNotNone(none, list(deities))
            self.assertEqual((none["data"]["name"], none["data"]["key"]), ("None", "None"))
            self.assertFalse(none["codex_generated_name"])
            self.assertIsNone(none["rename"])
            self.assertEqual(none["license"], "OGL")
            self.assertIn({"key": "FACT", "value": "Symbol|None"}, none["data"]["raw_tokens"])
            self.assertEqual(none["data"]["description"], "None")
            other = next(d for n, d in deities.items() if n != "none.json")
            self.assertFalse(other["codex_generated_name"])  # R1: an unflagged deity name is kept too
            self.assertEqual(other["data"]["name"], "Vashra the Bright")
            feat = next(json.loads(p.read_text()) for p in root.rglob("*.json") if "plain" in p.name)
            self.assertTrue(feat["data"]["description"].startswith("None of the gods"), feat["data"]["description"])
            self.assertIn("Vashra", feat["data"]["description"])
            self.assertEqual(L.pi_gate(str(root), corpus, pcc), [])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class SystemModern(unittest.TestCase):
    """System lane modern B1: `modern` is a system of the tools: its game mode `Modern` (the folder
    `system/gameModes/Modern`), its SRD folder (the MSRD books: the rules-word list, the SRD words and the `.COPY=`
    base), the id prefix `modern_`, the status and hand-list file names. A `35e` or `3e` path stays as it was."""

    def test_the_entry(self):
        self.assertEqual(S.SYSTEMS["modern"], {"game_mode": "Modern", "core": "modern/wizards_of_the_coast/msrd",
                                               "race_rule": "monsterclass"})  # M2
        self.assertEqual(S.system_of("modern/pub/book/book.pcc"), "modern")
        self.assertEqual(S.system_of("3e/pub/book/book.pcc"), "3e")
        self.assertEqual(S.system_of("35e/pub/book/book.pcc"), "35e")
        self.assertEqual(Path(L.holds_file("/r", "modern")),
                         Path(L.holds_file("/r", "35e")).with_name("modern-holds.tsv"))
        self.assertEqual(L.system_of_id("modern_x"), "modern")
        self.assertEqual(L.system_of_id("3e_x"), "3e")

    @unittest.skipUnless(HAVE_MODERN, "no pinned PCGen checkout with modern")
    def test_the_real_modern_books(self):
        self.assertEqual(S.book_id(CORPUS, CORE_MODERN), "modern_modernbasics")
        ids = {}
        for pcc in S.system_pccs(CORPUS, "modern"):
            i = S.book_id(CORPUS, pcc)
            self.assertNotIn(i, ids, f"{pcc} and {ids.get(i)}")
            ids[i] = pcc
            self.assertTrue(i.startswith("modern_"), i)
        self.assertTrue(S.in_game_mode(CORPUS, CORE_MODERN))
        self.assertIsNone(L.mode_hold(CORPUS, CORE_MODERN))
        import system_records as SR
        rw = SR.rules_words(CORPUS, "modern")
        self.assertIn("strong", rw)
        self.assertIn("firearm", rw)
        self.assertIn("pistol", SR.srd_words(CORPUS, "modern"))


class NoFixedTermList(unittest.TestCase):
    """Operator ruling R3 (2026-12-25): the fixed list of reserved core-rules names (`scripts/srd_pi_terms.txt`) is
    dropped: no file, no code that reads it, no `srd_pi_terms` field in `book.json`; a book's redacted names are only
    the names it and its needs flag `NAMEISPI:YES` (R2)."""

    def test_the_list_is_gone_and_only_flags_redact(self):
        import system_records as SR
        self.assertFalse((REPO / "scripts/srd_pi_terms.txt").exists())
        for attr in ("srd_pi_terms", "srd_pi_term_forms", "term_forms", "SRD_PI_TERMS_FILE", "TERM_ENDINGS"):
            self.assertFalse(hasattr(SR, attr), attr)
        files = {"q_spells.lst": "Quiet Glow\tNAMEISPI:YES\tSCHOOL:Evocation\tDESC:a glow\n"
                                 "Loud Glow\tSCHOOL:Evocation\tDESC:not the Quiet Glow\n"}
        pcc = "CAMPAIGN:Q\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:q_spells.lst\n"
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_r3_"))
        try:
            m, root = scratch_run(tmp, "3e/pub/q/q.pcc", files, pcc)
            strong, narrow = SR.split_pi(str(tmp / "corpus"), "3e/pub/q/q.pcc")
            self.assertEqual((strong, narrow), (["Quiet Glow"], {}))
            self.assertNotIn("srd_pi_terms", m["license"])
            self.assertEqual(m["license"]["pi_names"], 1)
            loud = next(p for p in root.rglob("*.json") if "loud" in p.name)
            self.assertNotIn("Quiet Glow", loud.read_text())
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class NoHoldForUnmarkedNames(unittest.TestCase):
    """Operator ruling R1 (2026-12-25): a name PCGen ships with no flag holds no book. A book whose rows hold many
    capitalised words found in no SRD row (setting, person, place or brand names) is not held, nor a book that needs
    it; the count (`unmarked_names`) and its threshold are gone. A `NAMEISPI:YES` name is still redacted (R2)."""

    FILES = {
        "3e/wizards_of_the_coast/srd/basics/srdbasic.pcc": "CAMPAIGN:SRD\nISOGL:YES\nGAMEMODE:3e\nSPELL:s.lst\n",
        "3e/wizards_of_the_coast/srd/basics/s.lst": "Light\tSCHOOL:Evocation\tDESC:A Wizard made a glow.\n"
                                                    "Strange Glow\tSCHOOL:Evocation\tDESC:Whenever you cast it\n",
        "3e/pub/setting/setting.pcc": "CAMPAIGN:Setting\nKEY:Setting\nISOGL:YES\nGAMEMODE:3e\nSPELL:x.lst\n",
        "3e/pub/setting/x.lst": "Zorbian Light\tSCHOOL:Evocation\tDESC:Made in Quellmoor, Whenever a Wizard asks.\n"
                                "Glow of Pale Tower\tSCHOOL:Evocation\tNAMEISPI:YES\tDESC:Light\n",
        "3e/pub/plain/plain.pcc": "CAMPAIGN:Plain\nISOGL:YES\nGAMEMODE:3e\nSPELL:y.lst\n",
        "3e/pub/plain/y.lst": "Strange Light\tSCHOOL:Evocation\tDESC:A Glow of Zorbian make.\n",
        "3e/pub/needer/needer.pcc": "CAMPAIGN:Needer\nISOGL:YES\nGAMEMODE:3e\nPRECAMPAIGN:1,INCLUDES=Setting\n"
                                    "SPELL:z.lst\n",
        "3e/pub/needer/z.lst": "Light Two\tSCHOOL:Evocation\tDESC:a glow\n",
    }

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="system_lane_b4_"))
        for rel, text in self.FILES.items():
            (self.tmp / "corpus" / rel).parent.mkdir(parents=True, exist_ok=True)
            (self.tmp / "corpus" / rel).write_text(text)
        (self.tmp / "repo").mkdir()
        S._OWNERS.clear()
        self.corpus, self.repo = str(self.tmp / "corpus"), str(self.tmp / "repo")

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def test_no_hold_and_no_count(self):
        import system_records as SR
        self.assertFalse(hasattr(SR, "unmarked_names"))
        self.assertFalse(hasattr(L, "UNMARKED_NAMES_OVER"))
        for rel in ("3e/pub/setting/setting.pcc", "3e/pub/plain/plain.pcc", "3e/pub/needer/needer.pcc",
                    "3e/wizards_of_the_coast/srd/basics/srdbasic.pcc"):
            self.assertIsNone(L.hold_reason(self.corpus, rel, self.repo), rel)
        strong, _narrow = SR.split_pi(self.corpus, "3e/pub/setting/setting.pcc")
        self.assertIn("Glow of Pale Tower", strong)  # R2: the flagged name is still hidden
        self.assertNotIn("Zorbian Light", strong)



class ModernRaceRule(unittest.TestCase):
    """M2: in the modern system a RACE row is a monster when it names a `MONSTERCLASS:` and a race when it does not
    (the MSRD's playable races carry `CR:` and no `MONSTERCLASS:`; its creature frames carry `MONSTERCLASS:` and no
    `CR:`). Other systems keep the CR rule."""

    human = ["Human", "TYPE:Humanoid", "RACETYPE:Humanoid", "CR:1/2", "FAVCLASS:HIGHESTLEVELCLASS"]
    frame = ["Robot (Armature/Medium)", "TYPE:Construct.Robot", "RACETYPE:Construct", "MONSTERCLASS:Robot:1"]
    beast = ["Ogre", "TYPE:Giant", "CR:3", "MONSTERCLASS:Giant:4"]

    def test_the_system_entry_names_the_rule(self):
        self.assertEqual(S.SYSTEMS["modern"].get("race_rule"), "monsterclass")
        self.assertEqual(S.SYSTEMS["3e"].get("race_rule"), "d20")  # fix lane 6 G3 a: the 35e rule (Fix6Kinds)
        self.assertEqual(INV.race_rule_of("modern_modernbasics"), "monsterclass")
        self.assertEqual(INV.race_rule_of("3e_srdbasics"), "d20")
        self.assertIsNone(INV.race_rule_of("core_rulebook"))

    def test_modern_sorts_by_monsterclass(self):
        r = lambda f: INV.refine_kind("race", f, set(), set(), set(), pc_race_rule=True,  # noqa: E731
                                      race_rule="monsterclass")
        self.assertEqual(r(self.human), "race")
        self.assertEqual(r(self.frame), "monster")
        self.assertEqual(r(self.beast), "monster")

    def test_other_systems_are_unchanged(self):
        self.assertEqual(INV.refine_kind("race", self.human, set(), set(), set(), pc_race_rule=True), "monster")
        self.assertEqual(INV.refine_kind("race", self.frame, set(), set(), set(), pc_race_rule=True), "race")
        self.assertEqual(INV.refine_kind("race", self.human, set(), set(), set()), "monster")

    def test_the_monster_names_of_a_book_follow_the_rule(self):
        d = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, d)
        f = d / "x_races.lst"
        f.write_text("\n".join("\t".join(x) for x in (self.human, self.frame, self.beast)) + "\n")
        mon, _pcs = INV.book_name_sets(str(d), [(str(f), "RACE")], race_rule="monsterclass")
        self.assertEqual(mon, {"Robot (Armature/Medium)", "Ogre"})
        mon, _pcs = INV.book_name_sets(str(d), [(str(f), "RACE")])
        self.assertEqual(mon, {"Human", "Ogre"})



class Fix5Kinds(unittest.TestCase):
    """Fix lane 5 F6: the kind (the folder) of a row; its values do not change. (a) 35e has the modern race rule: a
    RACE row is a monster when it names a `MONSTERCLASS:`; 3e does not: its two RACE rows with `MONSTERCLASS:` and no
    `CR:` carry a `FAVCLASS:`, player races. (b) a system row of a `*_feats*.lst` file whose CATEGORY is not FEAT is
    filed by its CATEGORY, as the `ability` kind files it. (c) a `Starting Occupation` or `Background` row of a race
    abilities file is an `ability`, as gaslight, modern and sidewinder file the category. (d) an exact twin (the same
    fields, the tab runs between them aside; for a row (b) moves, of any kind of the ability family) is no unit."""

    def r(self, kind, fields, system=True, race_rule=None):
        return INV.refine_kind(kind, fields, set(), set(), set(), pc_race_rule=system, race_rule=race_rule)

    def test_a_35e_race_rule(self):
        # fix lane 6 G3 a: 3e has the 35e rule now (`Fix6Kinds`), the rule is named `d20`
        self.assertEqual(S.SYSTEMS["35e"].get("race_rule"), "d20")
        self.assertEqual(INV.race_rule_of("35e_rsrd_monsters"), "d20")
        frame = ["Aboleth", "TYPE:Aberration", "MONSTERCLASS:Aberration:8"]
        self.assertEqual(self.r("race", frame, race_rule=INV.race_rule_of("35e_x")), "monster")
        self.assertEqual(self.r("race", frame, race_rule=INV.race_rule_of("3e_x")), "monster")

    def test_b_feat_file_rows_by_category(self):
        self.assertEqual(self.r("feat", ["Darkvision", "CATEGORY:Special Ability", "TYPE:Racial"]), "ability")
        self.assertEqual(self.r("feat", ["Wings", "CATEGORY:Mutation", "TYPE:Mutation"]), "ability")
        self.assertEqual(self.r("feat", ["Talent X", "CATEGORY:Talent"]), "ability")
        self.assertEqual(self.r("feat", ["Alertness", "CATEGORY:FEAT", "TYPE:General"]), "feat")
        self.assertEqual(self.r("feat", ["Alertness", "TYPE:General"]), "feat")
        self.assertEqual(self.r("feat", ["Darkvision", "CATEGORY:Special Ability"], system=False), "feat")  # Pathfinder

    def test_c_occupation_rows(self):
        self.assertEqual(self.r("race_trait", ["Scavenger", "CATEGORY:Starting Occupation", "TYPE:Occupation"]),
                         "ability")
        self.assertEqual(self.r("race_trait", ["Raised Wild", "CATEGORY:Background"]), "ability")
        self.assertEqual(self.r("race_trait", ["Gills", "CATEGORY:Mutation", "TYPE:Mutation"]), "race_trait")

    def test_d_twins(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_f6d_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/t/t.pcc", {
                "t_abilities_race.lst": "Light Sense\t\t\tKEY:Orc ~ Light Sense\tCATEGORY:Special Ability\tDESC:x\n"
                                        "Light Sense\tKEY:Orc ~ Light Sense\t\t\t\tCATEGORY:Special Ability\t\tDESC:x\n",
                "t_abilities_class.lst": "Sneak\tCATEGORY:Special Ability\tTYPE:ClassFeature\tDESC:y\n",
                "t_feats.lst": "Sneak\tCATEGORY:Special Ability\tTYPE:ClassFeature\tDESC:y\n"
                               "Quick\tCATEGORY:Special Ability\tTYPE:Extraordinary\tDESC:z\n"
                               "Alert\tCATEGORY:FEAT\tTYPE:General\tDESC:w\n"},
                "CAMPAIGN:T\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
                "ABILITY:t_abilities_race.lst\nABILITY:t_abilities_class.lst\nABILITY:t_feats.lst\n")
            twins = m["rows"]["not_units"].get("exact twin of an earlier row", [])
            self.assertIn("t_abilities_race.lst:2", twins)
            self.assertIn("t_feats.lst:1", twins)
            kinds = {json.loads(p.read_text())["data"]["name"]: p.parent.name for p in root.rglob("*.json")
                     if p.name not in ("book.json", "LICENSE.json")}
            self.assertEqual(kinds["Quick"].split("_")[0], "ability")
            self.assertTrue(kinds["Alert"].startswith("feat"))
            self.assertEqual(sum(1 for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")), 4)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class Fix6Kinds(unittest.TestCase):
    """Fix lane 6 G3: the kind (the folder) of a row; its values do not change. (a, b) 3e and sagaborn_rpg have the
    35e race rule (`d20`): a RACE row is a monster when it names a `MONSTERCLASS:`, else a race when it names a
    `FAVCLASS:`; (c) a row with neither is a race when its TYPE has a `PC` segment or it names a `LEVELADJUSTMENT:`
    (a player option), else a monster when it names a `CR:`. Modern keeps `monsterclass` (its races carry `CR:`).
    (d) a `.MOD` row whose head names its target's category (`CATEGORY=Talent|X.MOD`) is filed by that category, as
    its target is. (e) an exact twin `.MOD` row (same kind, target and row text, the tab runs aside) of another
    book's record is no second record: it is named in `rows.not_units` as an exact twin."""

    def r(self, kind, fields, book):
        return INV.refine_kind(kind, fields, set(), set(), set(), pc_race_rule=True, race_rule=INV.race_rule_of(book))

    def test_a_b_the_rule_of_3e_and_sagaborn_is_the_35e_rule(self):
        for s in ("35e", "3e", "sagaborn_rpg"):
            self.assertEqual(S.SYSTEMS[s].get("race_rule"), "d20", s)
        self.assertEqual(S.SYSTEMS["modern"].get("race_rule"), "monsterclass")
        fav = ["Nixie", "FAVCLASS:Bard", "CR:1", "TYPE:Fey", "LEVELADJUSTMENT:2"]
        self.assertEqual(self.r("race", fav, "3e_x"), "race")
        frame = ["Beast", "MONSTERCLASS:Animal:3"]
        self.assertEqual(self.r("race", frame, "sagaborn_rpg_x"), "monster")
        both = ["Centaur", "FAVCLASS:Ranger", "MONSTERCLASS:Monstrous Humanoid:4"]
        self.assertEqual(self.r("race", both, "3e_x"), self.r("race", both, "35e_x"))
        self.assertEqual(self.r("race", both, "3e_x"), "monster")

    def test_c_cr_and_no_favclass_nor_monsterclass(self):
        option = ["Half-Dragon (Elf)", "SIZE:M", "RACETYPE:Humanoid", "LEVELADJUSTMENT:1", "CR:1"]
        tiny = ["Orc (Little)", "SIZE:F", "RACETYPE:Humanoid", "HITDIE:1", "CR:1/2"]
        self.assertEqual(self.r("race", option, "35e_x"), "race")
        self.assertEqual(self.r("race", tiny, "35e_x"), "monster")
        self.assertEqual(self.r("race", tiny + ["TYPE:Humanoid.PC"], "35e_x"), "race")
        self.assertEqual(self.r("race", tiny, "modern_x"), "race")  # the MSRD races carry CR:

    def test_d_e_mod_rows(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_g3d_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/t/t.pcc", {
                "t_feats_hidden.lst": "CATEGORY=Talent|Evasion.MOD\tTYPE:HeroTalent\n"
                                      "Alertness.MOD\tTYPE:General.Hero\n",
                "t_spells_mod.lst": "Light.MOD\tCLASSES:Hero=0\nLight.MOD\t\tCLASSES:Hero=0\n"
                                    "Dark.MOD\tCLASSES:Hero=1\n"},
                "CAMPAIGN:T\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a Copyright 2000, Wizards of the Coast, Inc.\n"
                "ABILITY:t_feats_hidden.lst\nSPELL:t_spells_mod.lst\n")
            folders = sorted(p.parent.name + "/" + p.name for p in root.rglob("*.json")
                             if p.name not in ("book.json", "LICENSE.json"))
            self.assertIn("ability_mod/evasion.json", folders)
            self.assertIn("feat_mod/alertness.json", folders)
            self.assertEqual([f for f in folders if f.startswith("spell_mod/")], ["spell_mod/dark.json",
                                                                                   "spell_mod/light.json"])
            self.assertIn("t_spells_mod.lst:2", m["rows"]["not_units"].get("exact twin of an earlier row", []))
            self.assertEqual(m["rows"]["mod_rows_as_records"], 4)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    @unittest.skipUnless(CORPUS and (Path(CORPUS) / "3e").is_dir(), "needs the pinned PCGen checkout")
    def test_a_the_3e_rows_with_favclass_and_no_monsterclass_are_races(self):
        n = 0
        for dirpath, _d, files in os.walk(Path(CORPUS) / "3e"):
            for f in files:
                if f.endswith(".lst") and "race" in f:
                    for line in S.read_file(os.path.join(dirpath, f)).split("\n"):
                        fields = [x.strip() for x in line.split("\t") if x.strip()]
                        if fields and not fields[0].startswith("#") and ".MOD" not in fields[0] \
                                and any(x.startswith("FAVCLASS:") for x in fields) \
                                and any(x.startswith("CR:") for x in fields) \
                                and not any(x.startswith("MONSTERCLASS:") for x in fields):
                            n += 1
                            self.assertEqual(self.r("race", fields, "3e_x"), "race", fields[0])
        self.assertGreater(n, 0)


# Small systems lane S2: each small system of the PCGen data is a system of the tools. `srd`: the open SRD folder
# whose rows are the system's rules words and SRD words (a system with no SRD of its own reads the SRD its OGL
# names); its own core book is screened like any other book (only books under `srd` are never counted by the
# `many unmarked names` rule). `core`: the folder of the book the others need (None for a one-book system).
SMALL = {
    "deadlands": ({"game_mode": "Deadlands", "core": "deadlands/pinnacle_entertainment/deadlands/deadlands_d20",
                   "srd": "3e/wizards_of_the_coast/srd"}, "deadlands_d20"),
    "darwins_world_2": ({"game_mode": "Darwins_World_2",
                         "core": "darwins_world_2/rpg_objects/darwins_world_2/survivors_guide",
                         "srd": "modern/wizards_of_the_coast/msrd", "race_rule": "monsterclass"},
                        "darwins_world_2_dw2_survivorsguide"),  # rulings lane T4 (b): the modern race rule
    "sidewinder": ({"game_mode": "Sidewinder", "core": "sidewinder/doghouse_rules/sidewinder_recoiled_rpg",
                    "srd": "modern/wizards_of_the_coast/msrd"}, "sidewinder_recoiled"),
    "spycraft": ({"game_mode": "Spycraft", "core": "spycraft/crafty_games/spycraft/spycraft",
                  "srd": "3e/wizards_of_the_coast/srd"}, "spycraft_book"),
    "gaslight": ({"game_mode": "Gaslight", "srd": "modern/wizards_of_the_coast/msrd", "race_rule": "monsterclass"},
                 None),  # one book: no core; rulings lane T4 (b): the modern race rule
    "sagaborn_rpg": ({"game_mode": "Sagaborn", "srd": "3e/wizards_of_the_coast/srd", "race_rule": "d20"}, None),
    "5e": ({"game_mode": "5e", "core": "5e/wizards_of_the_coast/srd5"}, None),  # its own SRD: the SRD book is core
    # the `.pcc` writes `GAMEMODE:FantasyCraft`; the game mode folder is `Fantasy_Craft` (`pcc_mode`)
    "fantasy_craft": ({"game_mode": "Fantasy_Craft", "pcc_mode": "FantasyCraft",
                       "srd": "3e/wizards_of_the_coast/srd"}, None),
}


class SmallSystemEntries(unittest.TestCase):
    """Small systems lane S2: the entry of each small system, its id prefix, files, game mode, SRD vocabulary; the
    results of 35e, 3e and modern do not change (their entries have no `srd`)."""

    def test_the_entries(self):
        for system, (entry, _core_id) in SMALL.items():
            self.assertEqual(S.SYSTEMS[system], entry, system)
            self.assertEqual(S.system_of(f"{system}/pub/book/book.pcc"), system)
            self.assertEqual(L.system_of_id(f"{system}_x"), system)
            self.assertEqual(Path(L.holds_file("/r", system)),
                             Path(L.holds_file("/r", "35e")).with_name(f"{system}-holds.tsv"))
        self.assertEqual(S.pcc_mode("fantasy_craft"), "FantasyCraft")
        self.assertEqual(S.pcc_mode("modern"), "Modern")
        for old in ("35e", "3e", "modern"):
            self.assertNotIn("srd", S.SYSTEMS[old])
            self.assertEqual(S.srd_folder(old), S.SYSTEMS[old]["core"])

    @unittest.skipUnless(bool(CORPUS), "no pinned PCGen checkout")
    def test_the_real_books(self):
        import system_records as SR
        for system, (entry, core_id) in SMALL.items():
            if not (Path(CORPUS) / system).is_dir():
                continue
            ids = {}
            for pcc in S.system_pccs(CORPUS, system):
                i = S.book_id(CORPUS, pcc)
                self.assertNotIn(i, ids, f"{pcc} and {ids.get(i)}")
                ids[i] = pcc
                self.assertTrue(i.startswith(f"{system}_"), i)
                self.assertTrue(S.in_game_mode(CORPUS, pcc), pcc)
                self.assertIsNone(L.mode_hold(CORPUS, pcc), pcc)
            if core_id:  # R1 (2026-12-25): no name count any more
                self.assertIn(core_id, ids)
                self.assertTrue(ids[core_id].startswith(entry["core"] + "/"))
            srd = entry.get("srd", entry.get("core"))
            srd_system = srd.split("/", 1)[0]
            self.assertEqual(SR.rules_words(CORPUS, system), SR.rules_words(CORPUS, srd_system) if
                             S.srd_folder(srd_system) == srd else SR.rules_words(CORPUS, system))
            self.assertTrue(SR.srd_words(CORPUS, system))
            self.assertEqual(S.srd_pccs(CORPUS, system),
                             [p for p in S.system_pccs(CORPUS, srd_system) if p.startswith(srd + "/")])

    def test_race_rule_of_reads_the_longest_prefix(self):
        self.assertIsNone(INV.race_rule_of("deadlands_d20"))
        # rulings lane T4 (b): the d20 Modern based systems whose RACE rows carry CR with no MONSTERCLASS
        self.assertEqual(INV.race_rule_of("darwins_world_2_x"), "monsterclass")
        self.assertEqual(INV.race_rule_of("gaslight_players_guide_2nd"), "monsterclass")
        self.assertIsNone(INV.race_rule_of("sidewinder_recoiled"))
        self.assertEqual(INV.race_rule_of("modern_x"), "monsterclass")



class MarkedRulesWordsReason(unittest.TestCase):
    """Small systems lane (spycraft S3): the `pi_review needed` hold reason, which goes into the committed status
    file, gives the count of marked rules words, never the words (the repo is public). The words are read from the
    data at run time, never written here."""

    @unittest.skipUnless(bool(CORPUS) and (Path(CORPUS) / "spycraft").is_dir(), "no pinned PCGen checkout")
    def test_the_reason_counts_and_does_not_name(self):
        import system_records as SR
        pcc = next(p for p in S.system_pccs(CORPUS, "spycraft") if S.book_id(CORPUS, p) == "spycraft_book")
        _strong, narrow = SR.split_pi(CORPUS, pcc)
        self.assertTrue(narrow)
        # More books lane M3 (operator ruling 2026-12-26): the marked rules words no longer hold the book
        reasons = [r for _k, r in L.hold_rules(CORPUS, pcc)]
        self.assertFalse([r for r in reasons if r.startswith("pi_review needed")], reasons)
        for w in narrow:
            self.assertNotIn(w.lower(), "; ".join(reasons).lower())



class TagHeadedRows(unittest.TestCase):
    """Small systems lane (gaslight S3): a row of a system book whose first field is headed by a tag
    (`ABILITY:CATEGORY=Feat|Calm.MOD`, `DEITY:None`), not a `SOURCE...:` header, a `CLASS:` row or a level line, is a
    row form the tools do not read: it is named in `book.json` `rows.not_units` and counted in a todo line, never
    dropped without a trace."""

    PCC = "CAMPAIGN:Ears\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:e_spells.lst\n"

    def test_a_tag_headed_row_is_named_and_counted(self):
        files = {"e_spells.lst": "SOURCELONG:Ears\tSOURCESHORT:E\n"
                                 "Calm Mind\tSCHOOL:Enchantment\tCLASSES:Wizard=1\tDESC:a quiet mind\n"
                                 "SPELL:Calm Mind.MOD\tDESC:a quieter mind\n"}
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_tag_"))
        try:
            m, root = scratch_run(tmp, "modern/pub/ears/e.pcc", files, self.PCC)
            book = json.loads((root / "book.json").read_text())
            nu = book["rows"]["not_units"]
            key = next((k for k in nu if k.startswith("row headed by a tag")), None)
            self.assertIsNotNone(key, nu)
            self.assertEqual(nu[key], ["e_spells.lst:3"])
            self.assertTrue(any("1 row(s) headed by a tag" in t["what"] for t in book["todo"]), book["todo"])
            self.assertFalse(any("e_spells.lst:1" in v for v in nu.values()))  # the SOURCE header is no row
        finally:
            shutil.rmtree(tmp, ignore_errors=True)



class ClassSubLinesNotTagHeaded(unittest.TestCase):
    """Rulings lane T4 (a): `SUBCLASS:`, `SUBCLASSLEVEL:`, `SUBSTITUTIONCLASS:` and `SUBSTITUTIONLEVEL:` lines under a
    `CLASS:` row are held by the class record (`data.class_lines`); they are no tag-headed row of `rows.not_units`
    (a reason that says not ingested), only the pointer reason that names `data.class_lines`."""

    PCC = "CAMPAIGN:Cls\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nCLASS:c_classes.lst\n"

    def test_the_sub_lines_are_in_the_class_record_only(self):
        files = {"c_classes.lst": "CLASS:Warden\tHD:8\n"
                                  "1\tBONUS:VAR|X|1\n"
                                  "SUBCLASS:Grove Warden\tCOST:0\n"
                                  "SUBCLASSLEVEL:1\tBONUS:VAR|Y|1\n"
                                  "SUBSTITUTIONCLASS:Stone Warden\n"
                                  "SUBSTITUTIONLEVEL:2\tBONUS:VAR|Z|1\n"}
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_t4a_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/cls/c.pcc", files, self.PCC)
            nu = json.loads((root / "book.json").read_text())["rows"]["not_units"]
            self.assertFalse([k for k in nu if k.startswith("row headed by a tag")], nu)
            pointer = [v for k, v in nu.items() if "data.class_lines" in k]
            self.assertEqual(sorted(x for v in pointer for x in v),
                             sorted(f"c_classes.lst:{n}" for n in (2, 3, 4, 5, 6)))
            rec = next(json.loads(p.read_text()) for p in root.rglob("*.json") if "warden" in p.name)
            self.assertEqual([c["line"] for c in rec["data"]["class_lines"]], [2, 3, 4, 5, 6])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class Windows1252Files(unittest.TestCase):
    """Rulings lane T4 (c): an own file of a system book that is not UTF-8 is read as Windows-1252 (the run no longer
    refuses it); `book.json` names it (`files.read_as_windows_1252`) and a todo line says so; a UTF-8 file of the
    same book is read as before and not named."""

    PCC = "CAMPAIGN:Cafe\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nABILITY:c_feats.lst\nSPELL:c_spells.lst\n"

    def test_a_cp1252_file_is_read_and_named(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_t4c_"))
        try:
            rel = "sagaborn_rpg/pub/cafe/c.pcc"
            d = tmp / "corpus/sagaborn_rpg/pub/cafe"
            d.mkdir(parents=True)
            (d / "c_feats.lst").write_bytes("Caf\u00e9 Gift\tCATEGORY:FEAT\tTYPE:General\tDESC:a na\u00efve gift \u2013 kind\n"
                                            .encode("cp1252"))
            (d / "c_spells.lst").write_text("Calm Mind\tSCHOOL:Enchantment\tDESC:a quiet \u00e9clat\n", encoding="utf-8")
            with self.assertRaises(UnicodeDecodeError):
                (d / "c_feats.lst").read_bytes().decode("utf-8")
            m, root = scratch_run(tmp, rel, {}, self.PCC)
            recs = [json.loads(p.read_text()) for p in root.rglob("*.json") if p.name not in ("book.json", "LICENSE.json")]
            gift = next(r for r in recs if "c_feats" in r["source"]["path"])
            self.assertEqual(gift["data"]["name"], "Caf\u00e9 Gift")
            self.assertEqual(gift["data"]["description"], "a na\u00efve gift \u2013 kind")
            calm = next(r for r in recs if "c_spells" in r["source"]["path"])
            self.assertEqual(calm["data"]["description"], "a quiet \u00e9clat")
            book = json.loads((root / "book.json").read_text())
            self.assertEqual(book["files"]["read_as_windows_1252"], ["sagaborn_rpg/pub/cafe/c_feats.lst"])
            self.assertTrue(any("Windows-1252" in t["what"] for t in book["todo"]), book["todo"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class SingleValueThroughTheRun(unittest.TestCase):
    """Rulings lane T4 (d), the M1 test gap: a `.MOD` row and a `.COPY=` row run through the real call sites
    (`book_lane.run_system`, the writers, `system_records.finish_tokens`) replace a single-value token (`CR`, derived
    from the PCGen source in `scripts/single_value_tokens.tsv`) instead of adding a second value."""

    PCC = "CAMPAIGN:Ogres\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nRACE:o_races.lst\n"
    FILES = {"o_races.lst": "Ogre\tTYPE:Giant\tRACETYPE:Giant\tCR:3\tMONSTERCLASS:Giant:4\tSIZE:L\n"
                            "Ogre.MOD\tCR:4\n"
                            "Ogre.COPY=Ogre Chief\tCR:6\n"}

    def test_a_token_twice_in_the_own_row_keeps_the_later_value_after_a_merge(self):
        files = {"o_spells.lst": "Feast\tSCHOOL:Conjuration\tRANGE:Close\tRANGE:Touch\tTEMPDESC:one\tTEMPDESC:two\n"
                                 "Feast.MOD\tDESC:a feast\n"}
        pcc = "CAMPAIGN:Feast\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:o_spells.lst\n"
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_s4tv_"))
        try:
            m, root = scratch_run(tmp, "35e/pub/feast/o.pcc", files, pcc)
            rec = next(json.loads(p.read_text()) for p in root.rglob("*.json") if "feast" in p.name)
            eff = rec["data"]["effective_tokens"]
            self.assertEqual([t["value"] for t in eff if t["key"] == "RANGE"], ["Touch"])
            self.assertEqual([t["value"] for t in eff if t["key"] == "TEMPDESC"], ["two"])
            self.assertIn({"key": "RANGE", "value": "Close"}, rec["data"]["raw_tokens"])  # the row as written
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_mod_and_copy_replace_cr(self):
        import system_records as SR
        self.assertTrue(SR.is_single_value("CR", "RACE"))
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_t4d_"))
        try:
            m, root = scratch_run(tmp, "modern/pub/ogres/o.pcc", self.FILES, self.PCC)
            recs = {r["source"]["line"]: r for r in (json.loads(p.read_text()) for p in root.rglob("*.json")
                                                     if p.name not in ("book.json", "LICENSE.json"))}
            ogre, chief = recs[1], recs[3]
            self.assertEqual([d["line"] for d in ogre["data"]["mods"]], [2])
            crs = [t["value"] for t in ogre["data"]["effective_tokens"] if t["key"] == "CR"]
            self.assertEqual(crs, ["4"])
            self.assertEqual(chief["data"]["copy_of"]["key"], "Ogre")
            crs = [t["value"] for t in chief["data"]["effective_tokens"] if t["key"] == "CR"]
            self.assertEqual(crs, ["6"])
            self.assertIn({"key": "TYPE", "value": "Giant"}, chief["data"]["effective_tokens"])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class OpenByOglText(unittest.TestCase):
    """Small systems lane 5e S4: a `.pcc` with no `ISOGL:` line is open when its `COPYRIGHT:` names the Open Game
    License (as before) or when an OGL text file (a `.txt` holding the licence's title) stands in its own folder;
    not when the text stands only in another folder. `ISOGL:` decides when present."""

    OGL = "OPEN GAME LICENSE Version 1.0a\nThe following text is the property of ...\n"

    def corpus(self):
        d = Path(tempfile.mkdtemp(prefix="system_lane_oglt_"))
        self.addCleanup(shutil.rmtree, d)
        return d

    def test_the_text_in_its_own_folder(self):
        d = self.corpus()
        (d / "5e/pub/a").mkdir(parents=True)
        (d / "5e/pub/a/a.pcc").write_text("CAMPAIGN:A\nSPELL:a.lst\n")
        self.assertFalse(S.is_open(str(d), "5e/pub/a/a.pcc"))
        (d / "5e/pub/a/OGL.txt").write_text(self.OGL)
        self.assertTrue(S.is_open(str(d), "5e/pub/a/a.pcc"))
        self.assertEqual(S.open_basis(str(d), "5e/pub/a/a.pcc"), "OGL text in its own folder: OGL.txt")

    def test_not_from_another_folder_and_isogl_decides(self):
        d = self.corpus()
        (d / "5e/pub/a").mkdir(parents=True)
        (d / "5e/pub/b").mkdir(parents=True)
        (d / "5e/pub/a/OGL.txt").write_text(self.OGL)
        (d / "5e/pub/b/b.pcc").write_text("CAMPAIGN:B\nSPELL:b.lst\n")
        self.assertFalse(S.is_open(str(d), "5e/pub/b/b.pcc"))
        self.assertIsNone(S.open_basis(str(d), "5e/pub/b/b.pcc"))
        (d / "5e/pub/a/n.pcc").write_text("CAMPAIGN:N\nISOGL:NO\n")
        self.assertFalse(S.is_open(str(d), "5e/pub/a/n.pcc"))
        (d / "5e/pub/b/c.pcc").write_text("CAMPAIGN:C\nCOPYRIGHT:Open Game License v 1.0a Copyright 2000\n")
        self.assertEqual(S.open_basis(str(d), "5e/pub/b/c.pcc"), "OGL block in its .pcc")

    @unittest.skipUnless(bool(CORPUS) and (Path(CORPUS) / "5e").is_dir(), "no pinned PCGen checkout")
    def test_the_real_5e_books(self):
        by = {S.book_id(CORPUS, p): p for p in S.system_pccs(CORPUS, "5e")}
        srd = next(p for p in by.values() if "/srd5/" in p)
        uni = next(p for p in by.values() if "/universal_rules/" in p)
        self.assertTrue(S.is_open(CORPUS, srd))
        # More books lane M2 (operator ruling 2026-12-26): no licence line of its own, open under the SRD book's
        self.assertIsNone(S._own_open_basis(CORPUS, uni))
        self.assertFalse(S.has_licence_line(CORPUS, uni))
        self.assertEqual(S.licence_source(CORPUS, uni), srd)
        self.assertTrue(S.is_open(CORPUS, uni))


class OwnFlagGateP1(unittest.TestCase):
    """More books lane part 2, P1 (operator ruling R1, 2026-12-25): the book gate. The names the book's OWN files flag
    `NAMEISPI:YES` do not stand as whole words (also with `s`, `es`, `'s`) in any record name, key, description or
    file name of the book; a flagged name that is a rules word (ruling M3) is a hit only in the records its own rows
    make, and is counted (by hash) where it stands elsewhere. A name only another book flags is no hit."""

    PCC = "35e/pub/setting/setting.pcc"

    def _book(self, tmp):
        srd = {"35e/wizards_of_the_coast/rsrd/basics/_rsrd_basics.pcc": "CAMPAIGN:Core\nISOGL:YES\nRACE:r.lst\n",
               "35e/wizards_of_the_coast/rsrd/basics/r.lst": "Zombie\tTYPE:Undead\tSIZE:M\n",
               "35e/other/o/o.pcc": "CAMPAIGN:Other\nISOGL:YES\nSPELL:o.lst\n",
               "35e/other/o/o.lst": "Korrin Lamp\tNAMEISPI:YES\tSCHOOL:Evocation\n"}
        return scratch_run(tmp, self.PCC, {
            "setting_domains.lst": "Undead\tNAMEISPI:YES\tDESC:the domain\n"
                                   "Vessani Grace\tNAMEISPI:YES\tDESC:a grace\n",
            "setting_races.lst": "Undead Kin\tTYPE:Undead\tSIZE:M\tDESC:kin\n"
                                 "Korrin Lamp Bearer\tTYPE:Humanoid\tSIZE:M\tDESC:carries the Korrin Lamp\n"},
            "CAMPAIGN:Setting\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nDOMAIN:setting_domains.lst\n"
            "RACE:setting_races.lst\n", extra=srd)

    def test_clean_book_other_books_names_kept_rules_word_counted(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_p1a_"))
        try:
            m, root = self._book(tmp)
            self.assertIn("Korrin", json.dumps([json.loads(p.read_text()) for p in root.rglob("*.json")]))
            hits, kept = L.own_flag_gate(str(root), str(tmp / "corpus"), self.PCC)
            self.assertEqual(hits, [])
            h = hashlib.sha256(b"undead").hexdigest()[:8]
            self.assertEqual(kept, {h: 1})
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_planted_own_names_hit_and_print_no_name(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_p1b_"))
        try:
            m, root = self._book(tmp)
            corpus = str(tmp / "corpus")
            kin = next(p for p in root.rglob("undead_kin*.json"))
            planted = kin.with_name("vessani_graces.json")
            shutil.copy(kin, planted)
            hits, _k = L.own_flag_gate(str(root), corpus, self.PCC)
            self.assertEqual(len(hits), 1, hits)
            planted.unlink()
            rec = json.loads(kin.read_text())
            rec["data"]["description"] = "the Vessani Grace's kin"
            kin.write_text(json.dumps(rec))
            hits, _k = L.own_flag_gate(str(root), corpus, self.PCC)
            self.assertEqual(len(hits), 1, hits)
            self.assertNotIn("essani", " ".join(hits))
            self.assertIn(hashlib.sha256(b"vessani grace").hexdigest()[:8], hits[0])
            rec["data"]["description"] = "kin"
            rec["data"]["raw_tokens"] = [{"key": "DESC", "value": "Vessani Grace"}]  # tokens: not the gate's fields
            kin.write_text(json.dumps(rec))
            self.assertEqual(L.own_flag_gate(str(root), corpus, self.PCC)[0], [])
            dom = next(p for p in root.rglob("*.json") if json.loads(p.read_text()).get("source", {}).get("line") == 1
                       and "domains" in json.loads(p.read_text())["source"].get("path", ""))
            rec = json.loads(dom.read_text())
            rec["data"]["name"] = "Undead"  # a rules word in the record its own row makes
            dom.write_text(json.dumps(rec))
            hits, _k = L.own_flag_gate(str(root), corpus, self.PCC)
            self.assertEqual(len(hits), 1, hits)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_the_command_exits_1_on_a_hit(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_p1c_"))
        try:
            m, root = self._book(tmp)
            env = {**os.environ, "PCGEN_CORPUS_ROOT": str(tmp / "corpus")}
            cmd = [sys.executable, str(REPO / "scripts/book_lane.py"), "gate", "--id", m["id"], "--repo", str(tmp / "repo")]
            r = subprocess.run(cmd, env=env, capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertIn("0 hit", r.stdout)
            kin = next(p for p in root.rglob("undead_kin*.json"))
            shutil.copy(kin, kin.with_name("vessani_grace.json"))
            r = subprocess.run(cmd, env=env, capture_output=True, text=True)
            self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
            self.assertNotIn("essani", r.stdout + r.stderr)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class ShadmarFixesP4(unittest.TestCase):
    """More books lane part 2, P4: (a) a data file that is not UTF-8 whose only high bytes are the Mac Roman dashes
    and quotes (0xD0-0xD5) and none of the Windows-1252 range 0x80-0x9F is read as Mac Roman (an apostrophe is
    `\u2019`, not `\u00d5`); a Windows-1252 file is read as before. (b) A `.pcc` INFOTEXT:/LICENSE: line with a
    Designation of Product Identity is carried in LICENSE.json `notice`, from the designation to the end of the
    line, verbatim, the book's own flagged names hidden by the marker."""

    def test_mac_roman_quotes_are_read_as_quotes(self):
        raw = b"Adventurer\xd5s Handbook Copyright 2005 (\xd2Wizards\xd3) \xd0 x"
        self.assertEqual(S.decode(raw), "Adventurer\u2019s Handbook Copyright 2005 (\u201cWizards\u201d) \u2013 x")
        self.assertEqual(S.decode("caf\u00e9 \u2013 \u2019".encode("cp1252")), "caf\u00e9 \u2013 \u2019")
        self.assertEqual(S.decode("\u00d5ld".encode("cp1252") + b" \xe9"), "\u00d5ld \u00e9")

    def test_section_15_of_a_mac_roman_text_file(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_p4a_"))
        try:
            p = tmp / "OGL.txt"
            p.write_bytes(b"15 COPYRIGHT NOTICE\nOpen Game License v 1.0 Copyright 2000, Wizards of the Coast, Inc.\n\n"
                          b"Adventurer\xd5s Handbook Copyright 2005-2009, Some Games\n")
            self.assertEqual(S.text_section_15(str(p))[1], "Adventurer\u2019s Handbook Copyright 2005-2009, Some Games")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_the_designation_is_carried_as_the_notice(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_lane_p4b_"))
        try:
            pcc = ("CAMPAIGN:Lab\nISOGL:YES\nCOPYRIGHT:Open Game License v 1.0a\nSPELL:lab_spells.lst\n"
                   "INFOTEXT:This printing is done under the OGL. Designation of Product Identity: the names of the "
                   "Vessani Grace line. The above Product Identity is not Open Game Content. Any use must bear a "
                   "legal notice.\n")
            m, root = scratch_run(tmp, "35e/pub/lab/lab.pcc", {
                "lab_spells.lst": "Vessani Grace\tNAMEISPI:YES\tSCHOOL:Evocation\tDESC:grace.\n"
                                  "Light\tSCHOOL:Evocation\tDESC:light.\n"}, pcc)
            lic = json.loads((root / "LICENSE.json").read_text())
            self.assertEqual(lic["notice"], ["Designation of Product Identity: the names of the [redacted PI] line. "
                                             "The above Product Identity is not Open Game Content. Any use must bear "
                                             "a legal notice."])
            old = os.environ.get("PCGEN_CORPUS_ROOT")
            os.environ["PCGEN_CORPUS_ROOT"] = str(tmp / "corpus")
            try:
                del lic["notice"]
                (root / "LICENSE.json").write_text(json.dumps(lic))
                self.assertTrue(L.relicense(str(tmp / "repo"), m["id"]))
                self.assertIn("notice", json.loads((root / "LICENSE.json").read_text()))
            finally:
                if old is None:
                    os.environ.pop("PCGEN_CORPUS_ROOT", None)
                else:
                    os.environ["PCGEN_CORPUS_ROOT"] = old
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class StatusLeftOutReason(unittest.TestCase):
    """More books lane part 2, P6: a book of `docs/stc/system-lanes/more-books-left-out.tsv` (columns `book`,
    `reason`) shows its reason in the status table's `left out` column, is no work-list line, and is counted in the
    totals; every other row shows `-`."""

    def test_the_reason_is_in_the_row(self):
        tmp = scratch_system(Path(tempfile.mkdtemp(prefix="system_lane_p6_")))
        repo = tmp / "repo"
        try:
            subprocess.run(["git", "init", "-q", str(repo)], check=True)
            d = repo / "docs/stc/system-lanes"
            d.mkdir(parents=True)
            (d / "more-books-left-out.tsv").write_text(
                "book\treason\tguard hash\n35e_supplement\tname guard hits: waits for a ruling\tabcd1234\n"
                "35e_supplement\tname guard hits: waits for a ruling\tbcde2345\n")
            rows = ST.rows(str(tmp), str(repo), "35e", check_fn=lambda r, b: [])
            by = {r["id"]: r for r in rows}
            self.assertEqual(by["35e_supplement"]["left_out"], "name guard hits: waits for a ruling")
            self.assertEqual(by["35e_srd_basics"]["left_out"], "-")
            self.assertNotIn("35e_supplement\t35e/pub_one_press/supplement_book/pop_supplement_35e.pcc",
                             ST.todo_lines(rows))
            self.assertIn("left out 1", ST.totals(rows))
            self.assertIn("| name guard hits: waits for a ruling |", ST.render("35e", rows))
            self.assertIn("left out", ST.HEADER)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()
