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


class ProducerTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        t = self._tmp.name
        self.repo, self.corpus = os.path.join(t, "repo"), os.path.join(t, "corpus")
        _touch(os.path.join(self.repo, BIP.FROZEN),
               json.dumps({"units": [{"id": "held:skill:x", "book": "held", "kind": "skill"}]}))
        nb = os.path.join(self.corpus, BOOK_DIRS["newbook"])
        _touch(os.path.join(nb, "nb_skills.lst"),
               "# comment\nSOURCELONG:x\n"
               "Appraise\tKEYSTAT:INT\tTYPE:Base\n"         # line 3: a unit
               "Appraise\tKEYSTAT:INT\n"                    # line 4: same KEY again
               "Climb.MOD\tACHECK:YES\n"                    # line 5: a .MOD row
               "Swim.FORGET\tX\n\t\n"                       # line 6: .FORGET; a blank-ish row
               "Bluff.COPY=Fib\tVISIBLE:NO\n")              # line 8: a copy unit
        _touch(os.path.join(nb, "nb_datacontrols.lst"), "FACTDEF:x\tY\n")  # identity has ':' -> not a row
        _touch(os.path.join(nb, "nb_variables.lst"), "Thing\tX\n")         # engine config row
        _touch(os.path.join(self.corpus, BOOK_DIRS["held"], "h_skills.lst"), "Swim\tKEYSTAT:STR\n")

    def tearDown(self):
        self._tmp.cleanup()

    def produce(self, books):
        return BIP.produce(self.repo, self.corpus, "pin", books, BOOK_DIRS)

    def test_no_book_makes_the_empty_file(self):
        inv = self.produce([])
        self.assertEqual((inv["books"], inv["units"], inv["totals"]["units"]), ([], [], 0))

    def test_a_book_gets_its_units_and_every_row_one_disposition(self):
        inv = self.produce(["newbook"])
        self.assertEqual([(u["id"], u["origin"], u["source_line"], u["visible"]) for u in inv["units"]],
                         [("newbook:skill:appraise", "declared", 3, True), ("newbook:skill:fib", "copy", 8, False)])
        book = inv["books"][0]
        self.assertEqual(book["rows"], sum(book["dispositions"].values()))
        d = book["dispositions"]
        self.assertEqual((d["duplicate_key_row"], d["mod_record"], d["forget_directive"], d["engine_config_file"]),
                         (1, 1, 1, 1))
        self.assertEqual(BIP.render(inv), BIP.render(self.produce(["newbook"])))  # deterministic

    def test_a_book_with_frozen_units_or_not_in_the_table_is_refused(self):
        with self.assertRaisesRegex(BIP.Refused, "frozen"):
            self.produce(["held"])
        with self.assertRaisesRegex(BIP.Refused, "not a row of the book table"):
            self.produce(["elsewhere"])

    def test_an_unknown_file_family_is_refused_not_skipped(self):
        _touch(os.path.join(self.corpus, BOOK_DIRS["newbook"], "nb_mystery.lst"), "Thing\tX\n")
        with self.assertRaisesRegex(BIP.Refused, "UNCLASSIFIED_FILES"):
            self.produce(["newbook"])

    def test_a_row_of_an_unproven_kind_refuses_the_book(self):
        _touch(os.path.join(self.corpus, BOOK_DIRS["newbook"], "nb_feats.lst"), "Dodge\tTYPE:General\n")
        self.assertNotIn("feat", BIP.KINDS_PROVEN)
        with self.assertRaisesRegex(BIP.Refused, "unproven kind.*feat"):
            self.produce(["newbook"])


if __name__ == "__main__":
    unittest.main()
