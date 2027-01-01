#!/usr/bin/env python3
"""Tests for `scripts/oracle_harness/check_difference_table.py`, the check that a difference table holds
every row of the two committed difference lists, a mechanism on every row, and a board card per mechanism.

A hermetic fixture (two lists of 2 and 1 rows, a 3-row table, 2 mechanisms, a 2-card board) passes; each
test then breaks one rule and asserts the check names it.
"""

import os
import sys
import tempfile
import unittest

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts", "oracle_harness"))
import check_difference_table as C  # noqa: E402

HEAD = "build\tfield\tpcgen\tcodex\n"
FILES = {
    "lists/differences-sheet.tsv": HEAD + "a_build\thp\t30\t28\na_build\tac\t20\tabsent\n",
    "lists/differences-import.tsv": HEAD + "a_build\tfeat.dodge\theld\tabsent\n",
    "lists/difference-count.txt": "3\n",
    "table.tsv": "character\tvalue\tpcgen\tcodex\tmechanism\tlist\n"
    "a_build\thp\t30\t28\thit-points\tsheet\na_build\tac\t20\tabsent\tno-row\tsheet\na_build\tfeat.dodge\theld\tabsent\tno-row\timport\n",
    "mechanisms.tsv": "mechanism\tcard\tcause\nhit-points\tE1.1\ta cause\nno-row\tE1.2a\tanother\n",
    "board.md": "| ID | Card |\n|---|---|\n| E1.1 | One |\n| E1.2a | Two |\n",
}


class CheckDifferenceTable(unittest.TestCase):
    def faults(self, **changed):
        with tempfile.TemporaryDirectory() as root:
            os.mkdir(os.path.join(root, "lists"))
            for name, text in {**FILES, **changed}.items():
                with open(os.path.join(root, name), "w", encoding="utf-8") as handle:
                    handle.write(text)
            path = lambda name: os.path.join(root, name)  # noqa: E731
            return C.faults(path("table.tsv"), path("lists"), path("mechanisms.tsv"), path("board.md"))

    def test_a_whole_table_passes(self):
        self.assertEqual(self.faults(), [])

    def test_a_listed_difference_the_table_lacks_is_named(self):
        table = FILES["table.tsv"].replace("a_build\thp\t30\t28\thit-points\tsheet\n", "")
        faults = self.faults(**{"table.tsv": table})
        self.assertTrue(any("a_build\thp\t30\t28" in fault and "lacks" in fault for fault in faults), faults)
        self.assertTrue(any("2 rows" in fault and "3" in fault for fault in faults), faults)

    def test_a_table_row_no_list_holds_is_named(self):
        faults = self.faults(**{"table.tsv": FILES["table.tsv"] + "a_build\tsr\t5\tabsent\tno-row\tsheet\n"})
        self.assertTrue(any("a_build\tsr\t5\tabsent" in fault and "no list" in fault for fault in faults), faults)

    def test_a_row_with_no_mechanism_is_named(self):
        faults = self.faults(**{"table.tsv": FILES["table.tsv"].replace("\thit-points\t", "\t\t")})
        self.assertTrue(any("no mechanism" in fault and "hp" in fault for fault in faults), faults)

    def test_a_mechanism_the_mechanism_file_lacks_is_named(self):
        faults = self.faults(**{"mechanisms.tsv": "mechanism\tcard\tcause\nno-row\tE1.2a\tanother\n"})
        self.assertTrue(any("hit-points" in fault and "names no card" in fault for fault in faults), faults)

    def test_a_card_that_is_not_a_board_row_is_named(self):
        faults = self.faults(**{"board.md": "| ID | Card |\n|---|---|\n| E1.1 | One |\n"})
        self.assertTrue(any("E1.2a" in fault and "not a row" in fault for fault in faults), faults)

    def test_the_committed_number_must_equal_the_rows(self):
        faults = self.faults(**{"lists/difference-count.txt": "4\n"})
        self.assertTrue(any("4" in fault and "3 rows" in fault for fault in faults), faults)


if __name__ == "__main__":
    unittest.main()
