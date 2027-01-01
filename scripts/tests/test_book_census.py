#!/usr/bin/env python3
"""Tests for `scripts/book_census.py` on a small PCGen-shaped fixture tree."""

import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest import mock

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import book_census as BC  # noqa: E402


def _touch(path, content=""):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(content)


BOOK_DIRS = {"core_rulebook": "pathfinder/paizo/roleplaying_game/core_rulebook"}


def _fixture(tmp):
    pc = os.path.join(tmp, "pcgen")
    core = os.path.join(pc, "pathfinder/paizo/roleplaying_game/core_rulebook")
    _touch(os.path.join(core, "core.pcc"))
    _touch(os.path.join(core, "_pfs/core_pfs.pcc"))  # an extra .pcc inside the book
    _touch(os.path.join(pc, "pathfinder/paizo/pathfinder_rpg_core.pcc"))  # outside any book
    _touch(
        os.path.join(core, "cr_classes.lst"),
        "CLASS:Fighter\tHD:10\nCLASS:Fighter\tSTARTSKILLPTS:2\n1\tBONUS:x\n"
        "CLASS:Wizard\tHD:6\nCLASS:Rogue.MOD\tHD:8\n",
    )
    _touch(os.path.join(core, "cr_equip.lst"), "Longsword\tCOST:15\nDagger.MOD\tCOST:3\n")
    _touch(
        os.path.join(core, "cr_abilities.lst"),
        "Power Attack\tCATEGORY:FEAT\tDESC:x\nDodge\tCATEGORY:FEAT\n",
    )
    _touch(os.path.join(core, "cr_abilities_class.lst"), "Bravery\tCATEGORY:Special Ability\tDESC:x\n")
    _touch(os.path.join(core, "cr_races.lst"), "Human\tSIZE:M\n")
    pcomp = os.path.join(pc, "pathfinder/paizo/player_companion/melee_tactics_toolbox")
    _touch(os.path.join(pcomp, "mtt.pcc"))
    _touch(os.path.join(pcomp, "mtt_equip.lst"), "Estoc\tCOST:10\n")
    data = os.path.join(tmp, "data")
    for rel in ("equipment/arms_armor/longsword.json", "equipment/equipmods/keen.json",
                "feat/dodge.json", "class/fighter.json", "class_feature/bravery/bravery.json"):
        _touch(os.path.join(data, "corpus/core_rulebook", rel), "{}")
    os.makedirs(os.path.join(data, "sheet_rules/core_rulebook"))
    os.makedirs(os.path.join(data, "sheet_rules/_vars"))
    return pc, data


def _row(rows, folder):
    return dict(zip(BC.HEADER, next(r for r in rows if r[2] == folder) + ["-"]))


class BookCensusTest(unittest.TestCase):
    def test_every_pcc_book_gets_a_row_with_pcgen_and_held_counts_per_kind(self):
        with tempfile.TemporaryDirectory() as tmp:
            pc, data = _fixture(tmp)
            rows, acc = BC.build(pc, data, BOOK_DIRS)
            core = _row(rows, "core_rulebook")
            self.assertEqual(core["mapped"], "core_rulebook")
            self.assertEqual(
                [core[f"pcgen_{k}"] for k in BC.KINDS], ["1", "2", "0", "2", "1", "1"]
            )
            self.assertEqual(core["pcgen_mod_rows"], "1")
            self.assertEqual([core[f"held_{k}"] for k in BC.KINDS], ["1", "1", "0", "1", "0", "1"])
            self.assertEqual(core["pcc_files"], "2")
            mtt = _row(rows, "melee_tactics_toolbox")
            self.assertEqual((mtt["publisher"], mtt["line"], mtt["mapped"]),
                             ("paizo", "player_companion", "none"))
            self.assertEqual(mtt["pcgen_equipment"], "1")
            self.assertEqual(acc, {"pcc_total": 4, "rows": 2, "extra_pcc_inside_books": 1,
                                   "pcc_outside_books": 1})

    def test_a_copy_row_with_no_tab_is_an_equipment_unit_and_a_forget_row_is_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            pc, data = _fixture(tmp)
            core = os.path.join(pc, "pathfinder/paizo/roleplaying_game/core_rulebook")
            _touch(
                os.path.join(core, "cr_equip.lst"),
                "Longsword\tCOST:15\nDagger.MOD\tCOST:3\n"
                "Longsword.COPY=Longsword (Red)\nLongsword.COPY=Longsword (Blue)\n"
                "Longsword.FORGET\n",
            )
            rows, _acc = BC.build(pc, data, BOOK_DIRS)
            core_row = _row(rows, "core_rulebook")
            self.assertEqual(core_row["pcgen_equipment"], "3")
            self.assertEqual(core_row["pcgen_mod_rows"], "1")

    @mock.patch.object(BC.FileFinder, "BOOK_DIRS", BOOK_DIRS)
    def test_check_passes_on_a_fresh_tsv_and_carries_the_last_column(self):
        with tempfile.TemporaryDirectory() as tmp:
            pc, data = _fixture(tmp)
            out = os.path.join(tmp, "census.tsv")
            argv = ["--pcgen-root", pc, "--data-root", data, "--output", out]
            with redirect_stdout(io.StringIO()):
                self.assertEqual(BC.main(argv), 0)
            with open(out) as fh:
                text = fh.read()
            lines = text.splitlines()
            lines[1] = lines[1].rsplit("\t", 1)[0] + "\tneeded-by-test-set"
            _touch(out, "\n".join(lines) + "\n")
            with redirect_stdout(io.StringIO()):
                self.assertEqual(BC.main(argv), 0)
                self.assertEqual(BC.main(argv + ["--check"]), 0)
            with open(out) as fh:
                self.assertTrue(fh.read().splitlines()[1].endswith("\tneeded-by-test-set"))

    @mock.patch.object(BC.FileFinder, "BOOK_DIRS", BOOK_DIRS)
    def test_check_fails_on_a_stale_tsv_and_on_an_unmapped_folder_of_ours(self):
        with tempfile.TemporaryDirectory() as tmp:
            pc, data = _fixture(tmp)
            out = os.path.join(tmp, "census.tsv")
            argv = ["--pcgen-root", pc, "--data-root", data, "--output", out]
            with redirect_stdout(io.StringIO()):
                BC.main(argv)
            _touch(os.path.join(pc, "pathfinder/paizo/roleplaying_game/core_rulebook/cr_spells.lst"),
                   "Fireball\tLEVEL:3\n")
            os.makedirs(os.path.join(data, "sheet_rules/homebrew_book"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(BC.main(argv + ["--check"]), 1)
            self.assertIn("is stale", err.getvalue())
            self.assertIn("homebrew_book has no entry in the mapping table", err.getvalue())

    def test_check_fails_when_a_mapping_entry_matches_no_book(self):
        with tempfile.TemporaryDirectory() as tmp:
            pc, data = _fixture(tmp)
            dirs = dict(BOOK_DIRS, bestiary="pathfinder/paizo/roleplaying_game/bestiary")
            rows, acc = BC.build(pc, data, dirs)
            with redirect_stdout(io.StringIO()):
                errors = BC.check(None, rows, acc, data, dirs)
            self.assertEqual(len(errors), 1)
            self.assertIn("bestiary", errors[0])


if __name__ == "__main__":
    unittest.main()
