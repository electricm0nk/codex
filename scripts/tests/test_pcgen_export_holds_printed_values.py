#!/usr/bin/env python3
"""PCGen's committed export of each of its four Pathfinder test characters holds every value the
printed sheet shows that PCGen can export, and PCGen's own PDF sheet of the character sits beside it.

The exports are `scripts/oracle_harness/pcg_import_parity/exports/<character>.txt` and `.pdf`, made by
`scripts/oracle_harness/pcg_import_parity/run.sh` at the pinned oracle; this test reads only the
committed files, so it needs no PCGen checkout.
"""

import os
import unittest

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EXPORTS = os.path.join(REPO_ROOT, "scripts", "oracle_harness", "pcg_import_parity", "exports")
TEMPLATE = os.path.join(REPO_ROOT, "scripts", "oracle_harness", "sheet-totals.txt.ftl")
CHARACTERS = ["pf_Cleric", "pf_Paladin", "pf_Rogue", "pf_goldielocks"]
# Page-level values the printed sheet shows, beyond the per-weapon lines.
PAGE_KEYS = [
    "AC.TOTAL", "AC.TOUCH", "AC.FLATFOOTED", "AC.ARMOR", "AC.SHIELD", "AC.ABILITY", "AC.SIZE",
    "AC.NATURALARMOR", "AC.DEFLECTION", "AC.DODGE", "AC.MISC", "MAXDEX", "SPELLFAILURE", "ACCHECK",
    "HP", "BAB", "VAR.CMB", "VAR.CMD", "INITIATIVEMOD", "SR", "DR", "MOVE.COUNT",
    "TOTAL.WEIGHT", "TOTAL.LOAD", "WEIGHT.LIGHT", "WEIGHT.MEDIUM", "WEIGHT.HEAVY",
    "ARMOR.COUNT", "FIREARM.COUNT", "SPELLCLASS.COUNT",
]
WEAPON_FIELDS = ["NAME", "CATEGORY", "TOTALHIT", "DAMAGE", "CRIT", "MULT", "RANGE", "ATTACK.COUNT"]


def read_export(name):
    with open(os.path.join(EXPORTS, name + ".txt"), encoding="utf-8") as fh:
        return dict(line.split("=", 1) for line in fh.read().splitlines() if "=" in line)


class PcgenExportHoldsPrintedValuesTest(unittest.TestCase):
    def test_every_weapon_has_its_printed_fields(self):
        for name in CHARACTERS:
            kv = read_export(name)
            for i in range(int(kv["WEAPON.COUNT"])):
                for field in WEAPON_FIELDS:
                    self.assertIn(f"WEAPON.{i}.{field}", kv, f"{name}: WEAPON.{i}.{field} missing")

    def test_a_ranged_weapon_has_a_range_increment(self):
        ranged = 0
        for name in CHARACTERS:
            kv = read_export(name)
            for i in range(int(kv["WEAPON.COUNT"])):
                if "Ranged" in kv[f"WEAPON.{i}.CATEGORY"]:
                    ranged += 1
                    self.assertRegex(kv[f"WEAPON.{i}.RANGE"], r"\d", f"{name}: WEAPON.{i} is ranged with no range")
        self.assertGreater(ranged, 0, "no ranged weapon among the four characters: the check proves nothing")

    def test_one_attack_value_per_iterative_attack(self):
        for name in CHARACTERS:
            kv = read_export(name)
            for i in range(int(kv["WEAPON.COUNT"])):
                attacks = kv[f"WEAPON.{i}.TOTALHIT"].split("/")
                self.assertEqual(int(kv[f"WEAPON.{i}.ATTACK.COUNT"]), len(attacks), f"{name}: WEAPON.{i}")
                for n, value in enumerate(attacks):
                    self.assertEqual(kv[f"WEAPON.{i}.ATTACK.{n}"], value.strip(), f"{name}: WEAPON.{i}.ATTACK.{n}")

    def test_the_page_values_are_exported(self):
        for name in CHARACTERS:
            kv = read_export(name)
            for key in PAGE_KEYS:
                self.assertIn(key, kv, f"{name}: {key} missing")

    def test_the_template_exports_firearm_misfire_and_capacity(self):
        with open(TEMPLATE, encoding="utf-8") as fh:
            text = fh.read()
        for key in ("FIREARM.${fa}.MISFIRE=", "FIREARM.${fa}.CAPACITY="):
            self.assertIn(key, text)

    def test_a_pdf_sits_beside_each_export(self):
        for name in CHARACTERS:
            with open(os.path.join(EXPORTS, name + ".pdf"), "rb") as fh:
                self.assertEqual(fh.read(5), b"%PDF-", name)


if __name__ == "__main__":
    unittest.main()
