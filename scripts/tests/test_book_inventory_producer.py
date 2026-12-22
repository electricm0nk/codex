#!/usr/bin/env python3
"""Tests for `scripts/book_inventory_producer.py` on a small PCGen-shaped fixture tree (hermetic)."""

import json
import os
import sys
import tempfile
import unittest

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import book_inventory_producer as BIP  # noqa: E402


def _touch(path, content):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(content)


BOOK_DIRS = {"held": "pathfinder/pub/held", "newbook": "pathfinder/pub/newbook"}
HELD_UNIT = {"id": "held:skill:swim", "book": "held", "kind": "skill", "name": "Swim", "corpus_key": "Swim",
             "origin": "declared", "visible": True, "type_facet": None, "source_file": "h_skills.lst",
             "source_line": 1}


class ProducerTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        t = self._tmp.name
        self.repo, self.corpus = os.path.join(t, "repo"), os.path.join(t, "corpus")
        _touch(os.path.join(self.repo, BIP.FROZEN), json.dumps({"units": [HELD_UNIT]}))
        self.nb = os.path.join(self.corpus, BOOK_DIRS["newbook"])
        _touch(os.path.join(self.nb, "nb_skills.lst"),
               "# comment\nSOURCELONG:x\n"
               "Appraise\tKEYSTAT:INT\tTYPE:Base\n"         # line 3: a unit
               "Appraise\tKEYSTAT:INT\n"                    # line 4: the same identity again
               "Swim.MOD\tACHECK:YES\n"                     # line 5: a .MOD of a record declared elsewhere
               "Lore.MOD\tACHECK:NO\n"                      # line 6: a .MOD of a record declared nowhere
               "Ride.FORGET\tX\n\t\n"                       # line 7: .FORGET; line 8 is not a row
               "Bluff.COPY=Fib\tVISIBLE:NO\n"               # line 9: a copy unit
               "Lore.MOD\tTYPE:Base\n")                     # line 10: a second .MOD of that base: no unit
        _touch(os.path.join(self.nb, "nb__datacontrols.lst"), "FACTDEF:x\tY\n")  # engine config file
        _touch(os.path.join(self.corpus, BOOK_DIRS["held"], "h_skills.lst"), "Swim\tKEYSTAT:STR\n")

    def tearDown(self):
        self._tmp.cleanup()

    def produce(self, books):
        return BIP.produce(self.repo, self.corpus, "pin", books, BOOK_DIRS)

    def units(self):
        return {(u["kind"], u["corpus_key"], u["origin"], u["source_line"])
                for u in self.produce(["newbook"])["units"]}

    def test_no_book_makes_the_empty_file(self):
        inv = self.produce([])
        self.assertEqual((inv["books"], inv["units"], inv["totals"]["units"]), ([], [], 0))

    def test_a_book_gets_its_units_and_every_row_one_disposition(self):
        inv = self.produce(["newbook"])
        self.assertEqual([(u["id"], u["origin"], u["source_line"], u["visible"]) for u in inv["units"]],
                         [("newbook:skill:appraise", "declared", 3, True), ("newbook:skill:fib", "copy", 9, False),
                          ("newbook:skill:lore", "mod_only", 6, True)])
        book = inv["books"][0]
        self.assertEqual(book["rows"], sum(book["dispositions"].values()))
        d = book["dispositions"]
        self.assertEqual((d["unit_row"], d["mod_record"], d["forget_directive"], d["engine_config_file"],
                          d["comment_or_disabled"], d["directive_line"]), (3, 3, 1, 1, 1, 1))
        self.assertEqual((book["duplicate_identity"], book["duplicate_mod_target"], book["mod_only_rescue"]),
                         (1, 1, 1))
        self.assertEqual(book["units"], d["unit_row"] + book["mod_only_rescue"] - book["duplicate_identity"])
        self.assertEqual(BIP.render(inv), BIP.render(self.produce(["newbook"])))  # deterministic

    def test_a_unit_under_a_third_party_copyright_line_is_left_out_and_listed(self):
        reason = "the creature of a third-party copyright line of the book"
        BIP.THIRD_PARTY_LEFT_OUT["newbook:skill:fib"] = reason
        try:
            inv = self.produce(["newbook"])
        finally:
            del BIP.THIRD_PARTY_LEFT_OUT["newbook:skill:fib"]
        self.assertEqual([u["id"] for u in inv["units"]], ["newbook:skill:appraise", "newbook:skill:lore"])
        book = inv["books"][0]
        self.assertEqual(book["third_party_left_out"], {"newbook:skill:fib": reason})
        self.assertEqual(book["units"], book["dispositions"]["unit_row"] + book["mod_only_rescue"]
                         - book["duplicate_identity"] - len(book["third_party_left_out"]))
        self.assertNotIn("third_party_left_out", self.produce(["newbook"])["books"][0])  # only when it applies

    def test_feat_spell_and_equipment_rows_are_units_only_with_their_classifying_token(self):
        _touch(os.path.join(self.nb, "nb_feats.lst"),
               "Dodge\tTYPE:General\nNothing\tCATEGORY:FEAT\nTold\tDESC:A rule in prose.\n")
        _touch(os.path.join(self.nb, "nb_spells.lst"), "Zap\tSCHOOL:Evocation\nBlank\tDESC:.CLEAR\n")
        _touch(os.path.join(self.nb, "nb_equip.lst"), "Rope\tCOST:1\n")
        got = self.units()
        self.assertTrue({("feat", "Dodge", "declared", 1), ("feat", "Told", "declared", 3),
                         ("spell", "Zap", "declared", 1), ("equipment", "Rope", "declared", 1)} <= got, got)
        self.assertFalse({k for k in got if k[1] in ("Nothing", "Blank")})

    def test_class_race_and_race_ability_rows_take_the_retired_producers_kinds(self):
        _touch(os.path.join(self.nb, "nb_classes.lst"), "CLASS:Hunter\tTYPE:Base.PC\tHD:8\n1\tBONUS:VAR|X|1\n")
        _touch(os.path.join(self.nb, "nb_races.lst"), "Folk\tTYPE:Humanoid\nBeast\tCR:3\n")
        _touch(os.path.join(self.nb, "nb_abilities_race.lst"),
               "Claw\tTYPE:NaturalAttack\n"
               "Folk ~ Keen\tTYPE:RacialTrait\n"
               "Beast ~ Bite\tKEY:Beast ~ Bite\tTYPE:RacialTrait\n"
               "Hunter Bonus\tTYPE:SpecialQuality.FavoredClassBonus\n"
               "Lvl\tTYPE:ClassLevelAdjustment\n")
        _touch(os.path.join(self.nb, "nb_templates.lst"), "Ghostly\tVISIBLE:NO\n")
        got = self.units()
        self.assertTrue({("class", "Hunter", "declared", 1), ("race", "Folk", "declared", 1),
                         ("monster", "Beast", "declared", 2), ("monster_ability", "Claw", "declared", 1),
                         ("race_trait", "Folk ~ Keen", "declared", 2),
                         ("monster_ability", "Beast ~ Bite", "declared", 3),
                         ("template", "Ghostly", "declared", 1)} <= got, got)
        self.assertFalse({k for k in got if k[1] in ("1", "Hunter Bonus", "Lvl")})

    def test_a_mod_row_of_a_row_left_out_on_purpose_makes_no_unit(self):
        # The favored-class-bonus row is no unit by rule; its `.MOD` rows (here one in the society overlay,
        # which only marks it legal there) must not bring it back as a `.MOD`-only unit.
        _touch(os.path.join(self.nb, "nb_abilities_race.lst"),
               "Hunter Bonus\tKEY:Favored Class Bonus ~ Hunter ~ Folk\tTYPE:SpecialQuality.FavoredClassBonus\n"
               "Pick\tKEY:Folk Choice ~ Pick\tCATEGORY:Choice\n")
        _touch(os.path.join(self.nb, "_pfs", "pfs_nb_abilities_race.lst"),
               "CATEGORY=Special Ability|Favored Class Bonus ~ Hunter ~ Folk.MOD\tTYPE:PFSLegal\n"
               "CATEGORY=Special Ability|Folk Choice ~ Pick.MOD\tTYPE:PFSLegal\n")
        inv = self.produce(["newbook"])
        keys = {u["corpus_key"] for u in inv["units"]}
        self.assertFalse({"Favored Class Bonus ~ Hunter ~ Folk", "Folk Choice ~ Pick"} & keys, keys)
        book = inv["books"][0]
        self.assertEqual(book["mod_of_a_row_left_out"], 2)
        self.assertEqual(book["units"], book["dispositions"]["unit_row"] + book["mod_only_rescue"]
                         - book["duplicate_identity"])

    def test_a_mod_row_of_an_internal_row_of_its_own_book_is_no_rescue_the_declaring_row_is_the_unit(self):
        # The book declares the key as a bare `CATEGORY:Internal` row and changes it with its own `.MOD` rows (in its
        # own files or its society overlay). The `.MOD` is never a rescue: the unit is the declaring row, once, cited
        # at its own line. An Internal row of another book is not this rule's: that `.MOD` stays a rescue.
        _touch(os.path.join(self.nb, "nb_abilities_class.lst"),
               "Tail One\tKEY:Heir ~ First Tail\tCATEGORY:Internal\tTYPE:SpecialQuality\n"
               "Heir ~ Feat Tracker\tCATEGORY:Internal\n"
               "CATEGORY=Internal|Heir ~ Feat Tracker.MOD\tBONUS:VAR|X|1\n"
               "CATEGORY=Special Ability|Elder ~ Marker.MOD\tTYPE:PFSLegal\n")
        _touch(os.path.join(self.nb, "_pfs", "pfs_nb_abilities_class.lst"),
               "CATEGORY=Special Ability|Heir ~ First Tail.MOD\tTYPE:PFSLegal\n")
        _touch(os.path.join(self.corpus, BOOK_DIRS["held"], "h_abilities_class.lst"),
               "Elder ~ Marker\tCATEGORY:Internal\n")
        inv = self.produce(["newbook"])
        got = {(u["corpus_key"], u["name"], u["origin"], u["source_file"], u["source_line"])
               for u in inv["units"] if u["kind"] == "class_feature"}
        self.assertEqual(got, {("Heir ~ First Tail", "Tail One", "declared", "nb_abilities_class.lst", 1),
                               ("Heir ~ Feat Tracker", "Heir ~ Feat Tracker", "declared", "nb_abilities_class.lst", 2),
                               ("Elder ~ Marker", "Elder ~ Marker", "mod_only", "nb_abilities_class.lst", 4)})
        book = inv["books"][0]
        self.assertEqual(book["internal_rows_held_for_their_mod"], 2)
        self.assertEqual(book["dispositions"]["internal_namespace"], 0)
        self.assertEqual(book["units"], book["dispositions"]["unit_row"] + book["mod_only_rescue"]
                         - book["duplicate_identity"])

    def test_a_mod_row_whose_target_is_a_typo_of_a_declared_key_is_listed_not_a_unit(self):
        # PCGen typos: a comma for the pipe after `CATEGORY=`, and the key's own head written again at its end.
        # No row declares the typed key; the corrected key is declared, so the row is listed, never a unit.
        _touch(os.path.join(self.nb, "nb_abilities_class.lst"),
               "Heir ~ Evil Spirit\tCATEGORY:Special Ability\tTYPE:X\n"
               "Rager Archetype ~ Prowl\tCATEGORY:Archetype\tTYPE:X\n")
        _touch(os.path.join(self.nb, "_pfs", "pfs_nb_abilities_class.lst"),
               "CATEGORY=Special Ability|Heir ~ Evil SpiritHeir.MOD\tTYPE:PFSLegal\n"
               "CATEGORY=Archetype,Rager Archetype ~ Prowl.MOD\tTYPE:PFSLegal\n"
               "CATEGORY=Special Ability|Heir ~ Lost GiftHeir.MOD\tTYPE:PFSLegal\n")
        inv = self.produce(["newbook"])
        keys = {u["corpus_key"] for u in inv["units"] if u["kind"] == "class_feature"}
        # the third row's corrected key is declared nowhere: not a typo by this rule, so it stays a rescue
        self.assertEqual(keys, {"Heir ~ Evil Spirit", "Rager Archetype ~ Prowl", "Heir ~ Lost GiftHeir"})
        book = inv["books"][0]
        self.assertEqual(book["mod_typo_targets"], {
            "pfs_nb_abilities_class.lst:1": "Heir ~ Evil SpiritHeir -> Heir ~ Evil Spirit",
            "pfs_nb_abilities_class.lst:2": "CATEGORY=Archetype,Rager Archetype ~ Prowl -> Rager Archetype ~ Prowl"})
        self.assertEqual(book["units"], book["dispositions"]["unit_row"] + book["mod_only_rescue"]
                         - book["duplicate_identity"])

    def test_every_kind_is_proven(self):
        self.assertEqual(BIP.KINDS_PROVEN, frozenset(BIP.KINDS))

    def test_agreement_with_a_frozen_file_made_by_the_same_rules_is_zero_both_ways(self):
        tsv = os.path.join(self._tmp.name, "agree.tsv")
        BIP.agreement(self.repo, self.corpus, BOOK_DIRS, tsv)
        with open(tsv, encoding="utf-8") as fh:
            rows = [line.rstrip("\n").split("\t") for line in fh][1:]
        self.assertEqual(rows, [["skill", "1", "1", "1", "0", "0", "0"]])

    def test_asked_books_are_added_to_the_books_already_in_the_file_unless_replace(self):
        out = os.path.join(self._tmp.name, "added.json")
        self.assertEqual(BIP.books_to_write(out, ["a"], False), ["a"])  # no file yet
        _touch(out, json.dumps({"books": [{"id": "b"}, {"id": "a"}]}))
        self.assertEqual(BIP.books_to_write(out, ["c", "a"], False), ["b", "a", "c"])
        self.assertEqual(BIP.books_to_write(out, ["c"], True), ["c"])

    def test_a_file_that_is_not_an_inventory_is_refused_not_a_traceback(self):
        out = os.path.join(self._tmp.name, "bad.json")
        for text in ("{not json", json.dumps({"x": 1}), json.dumps({"books": [{"name": "a"}]})):
            _touch(out, text)
            with self.assertRaisesRegex(BIP.Refused, "not a book inventory"):
                BIP.books_in_file(out)
            with self.assertRaisesRegex(BIP.Refused, "not a book inventory"):
                BIP.books_to_write(out, ["a"], False)
        self.assertEqual(BIP.books_to_write(out, ["a"], True), ["a"])  # --replace never reads it

    def test_a_book_with_frozen_units_or_not_in_the_table_is_refused(self):
        with self.assertRaisesRegex(BIP.Refused, "frozen"):
            self.produce(["held"])
        with self.assertRaisesRegex(BIP.Refused, "not a row of the book table"):
            self.produce(["elsewhere"])

    def test_an_unknown_file_family_is_refused_not_skipped(self):
        _touch(os.path.join(self.nb, "nb_mystery.lst"), "Thing\tX\n")
        with self.assertRaisesRegex(BIP.Refused, "UNCLASSIFIED_FILES"):
            self.produce(["newbook"])

    def test_a_file_that_is_not_utf8_is_refused_and_a_proficiency_file_is_engine_config(self):
        _touch(os.path.join(self.nb, "nb_prof_weapon.lst"), "Sword\tTYPE:Martial\n")
        self.assertEqual(self.produce(["newbook"])["books"][0]["dispositions"]["engine_config_file"], 2)
        with open(os.path.join(self.nb, "nb_feats.lst"), "wb") as fh:
            fh.write(b"Caf\xe9\tTYPE:General\n")
        with self.assertRaisesRegex(BIP.Refused, "UNCLASSIFIED_FILES.*nb_feats.lst"):
            self.produce(["newbook"])


if __name__ == "__main__":
    unittest.main()
