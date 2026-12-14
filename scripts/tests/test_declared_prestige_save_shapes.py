#!/usr/bin/env python3
"""Tests for `scripts/declared_prestige_save_shapes.py`: a declared save is trusted only when the
class's own formulas agree with it, and a save that disagrees is written `conflict`."""

import os
import sys
import unittest

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import declared_prestige_save_shapes as D  # noqa: E402

CL = 'classlevel("APPLIEDAS=NONEPIC")'


def fields(declared, formulas):
    out = [f"BONUS:VAR|ClassSave{d}_{s}|{CL}" for s, d in declared.items()]
    out += [f"BONUS:SAVE|BASE.{s}|{f}" for s, f in formulas.items()]
    return out


class DeclaredShapes(unittest.TestCase):
    def test_formulas_that_agree_keep_the_declaration(self):
        got = D.shapes(
            fields({"Fortitude": "Poor", "Reflex": "Poor", "Will": "Good"},
                   {"Fortitude": f"{CL}+1/3", "Reflex": f"{CL}+1/3", "Will": f"{CL}+1/2"}),
            "agree",
        )
        self.assertEqual(got, {"Fortitude": "poor", "Reflex": "poor", "Will": "good"})

    def test_a_save_whose_formula_differs_from_its_declaration_group_is_a_conflict(self):
        got = D.shapes(
            fields({"Fortitude": "Poor", "Reflex": "Poor", "Will": "Poor"},
                   {"Fortitude": f"{CL}+1/2", "Reflex": f"{CL}+1/3", "Will": f"{CL}+1/3"}),
            "odd one out",
        )
        self.assertEqual(got, {"Fortitude": "conflict", "Reflex": "poor", "Will": "poor"})

    def test_a_good_save_not_above_a_poor_one_is_a_conflict_on_both(self):
        got = D.shapes(
            fields({"Fortitude": "Good", "Reflex": "Poor", "Will": "Poor"},
                   {"Fortitude": f"{CL}/3", "Reflex": f"{CL}/3", "Will": f"{CL}/3"}),
            "good not above poor",
        )
        self.assertEqual(got["Fortitude"], "conflict")
        self.assertEqual(got["Reflex"], "conflict")

    def test_one_formula_field_may_name_two_saves(self):
        got = D.shapes(
            [f"BONUS:VAR|ClassSaveGood_Fortitude|{CL}", f"BONUS:VAR|ClassSavePoor_Reflex|{CL}",
             f"BONUS:VAR|ClassSavePoor_Will|{CL}", f"BONUS:SAVE|BASE.Will,BASE.Reflex|({CL})/3",
             f"BONUS:SAVE|BASE.Fortitude|({CL}+2)/2"],
            "shared field",
        )
        self.assertEqual(got, {"Fortitude": "good", "Reflex": "poor", "Will": "poor"})

    def test_a_ruling_settles_a_conflict(self):
        self.assertEqual(
            D.apply_rulings("Ruled", {"Fortitude": "conflict", "Reflex": "poor", "Will": "poor"},
                            {("Ruled", "Fortitude"): "good"}),
            {"Fortitude": "good", "Reflex": "poor", "Will": "poor"},
        )

    def test_a_ruling_on_a_slot_that_is_no_conflict_stops_the_script(self):
        with self.assertRaises(SystemExit):
            D.apply_rulings("Ruled", {"Fortitude": "good", "Reflex": "poor", "Will": "poor"},
                            {("Ruled", "Fortitude"): "good"})

    def test_a_missing_declaration_stops_the_script(self):
        with self.assertRaises(SystemExit):
            D.shapes(fields({"Fortitude": "Good"}, {"Fortitude": f"{CL}/2"}), "missing")


if __name__ == "__main__":
    unittest.main()
