#!/usr/bin/env python3
"""Tests for `scripts/oracle_harness/check_builds.py`, the gate over our own import test set
(`tests/fixtures/pcg_characters/builds.tsv`).

A hermetic fixture repo holds three base classes, one prestige class, one NPC class, one fallen
(`ex_`) class and one monster class; each test breaks one rule of a passing set and asserts the
gate names that rule. The last test runs the gate on the committed set.
"""

import json
import os
import shutil
import sys
import tempfile
import unittest

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts", "oracle_harness"))
import check_builds as C  # noqa: E402

SEED = 7


def _record(book, slug, tags):
    return {"id": f"{book}:class:{slug}", "label": slug.title(), "tags": tags}


CLASSES = {
    ("core", "fighter"): ["Base", "PC"],
    ("core", "wizard"): ["Base", "PC"],
    ("other", "skald"): ["Base", "PC"],
    ("other", "shifter"): ["Base", "PC"],
    ("other", "rogue"): ["Base", "PC", "Rogue"],
    ("other", "monk"): ["Base", "PC"],
    ("other", "unchained_monk"): ["AltMonkChoice", "Monk Class Selection"],
    ("core", "eldritch_knight"): ["PC", "Prestige"],
    ("core", "commoner"): ["Base", "NPC"],
    ("core", "ex_paladin"): ["Base", "PC"],
    ("bestiary", "dragon"): ["Monster"],
}


def make_repo(root):
    for (book, slug), tags in CLASSES.items():
        d = os.path.join(root, "data", "sheet_rules", book, "class")
        os.makedirs(d, exist_ok=True)
        recs = [_record(book, slug, tags), {"id": f"{book}:class:{slug}#bonus0", "label": "x", "tags": tags}]
        with open(os.path.join(d, f"{slug}.json"), "w") as f:
            json.dump(recs, f)


def full_slots():
    return {s: f"+1 item for {s}" for s in C.SLOTS}


def good_rows():
    """One row per fixture base class; levels follow the seeded draw."""
    draw = C.seeded_levels(SEED, C.base_classes(REPO))
    rows = []
    for slug in sorted(draw):
        lvl = draw[slug]
        row = {
            "slug": slug,
            "classes": f"{slug}:{lvl}",
            "level": str(lvl),
            "race": "Human",
            "feats": "Power Attack",
            "containers": "",
            "link": f"https://example.org/{slug}",
        }
        row.update(full_slots())
        rows.append(row)
    return rows


REPO = None


class CheckBuildsTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global REPO
        cls.tmp = tempfile.mkdtemp()
        make_repo(cls.tmp)
        REPO = cls.tmp

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp)

    def passing(self):
        rows = good_rows()
        rows[0]["race"] = "Drow"
        for row in rows[:3]:
            row["containers"] = "Backpack{Rope (silk)}"
        skald = next(r for r in rows if r["slug"] == "skald")
        lvl = int(skald["level"])
        return rows, skald, lvl

    def errors(self, rows, min_multiclass=1):
        return C.check_rows(rows, SEED, REPO, min_multiclass=min_multiclass)

    def test_the_class_list_is_base_pc_classes_and_unchained_minus_fallen(self):
        self.assertEqual(
            C.base_classes(REPO),
            ["fighter", "monk", "rogue", "shifter", "skald", "unchained_monk", "wizard"],
        )

    def test_the_seeded_draw_repeats_and_stays_in_1_to_20(self):
        a = C.seeded_levels(SEED, C.base_classes(REPO))
        self.assertEqual(a, C.seeded_levels(SEED, C.base_classes(REPO)))
        self.assertTrue(all(1 <= v <= 20 for v in a.values()))

    def _passing_set(self):
        rows, skald, lvl = self.passing()
        if lvl < 2:
            self.skipTest("seed draws skald at level 1")
        skald["classes"] = f"skald:{lvl - 1}/shifter:1"
        return rows

    def test_a_complete_set_passes(self):
        self.assertEqual(self.errors(self._passing_set()), [])

    def test_a_missing_class_is_named(self):
        rows = [r for r in self._passing_set() if r["slug"] != "monk"]
        self.assertTrue(any("monk" in e and "no row" in e for e in self.errors(rows)), self.errors(rows))

    def test_a_level_off_the_seeded_draw_fails(self):
        rows = self._passing_set()
        row = next(r for r in rows if r["slug"] == "wizard")
        lvl = int(row["level"])
        new = lvl + 1 if lvl < 20 else lvl - 1
        row["level"], row["classes"] = str(new), f"wizard:{new}"
        self.assertTrue(any("wizard" in e and "seeded draw" in e for e in self.errors(rows)))

    def test_class_levels_must_sum_to_the_row_level(self):
        rows = self._passing_set()
        row = next(r for r in rows if r["slug"] == "fighter")
        row["classes"] = f"fighter:{int(row['level'])}/wizard:1"
        self.assertTrue(any("fighter" in e and "sum" in e for e in self.errors(rows)))

    def test_an_empty_slot_at_level_3_or_above_fails_and_below_3_is_allowed(self):
        rows = self._passing_set()
        high = next(r for r in rows if int(r["level"]) >= 3)
        high["Neck"] = ""
        self.assertTrue(any(high["slug"] in e and "Neck" in e for e in self.errors(rows)))
        low = dict(high, level="2", classes=f"{high['slug']}:2")
        self.assertEqual(C.slot_errors(low), [])

    def test_plain_armour_or_weapon_fails(self):
        rows = self._passing_set()
        rows[1]["Armor"] = "Leather armor"
        rows[2]["WieldMain"] = "Longsword"
        errs = self.errors(rows)
        self.assertTrue(any(rows[1]["slug"] in e and "Armor" in e and "plain" in e for e in errs), errs)
        self.assertTrue(any(rows[2]["slug"] in e and "WieldMain" in e and "plain" in e for e in errs), errs)

    def test_masterwork_alone_is_plain(self):
        self.assertFalse(C.is_magic_or_special("Masterwork longsword"))
        self.assertTrue(C.is_magic_or_special("Cold iron longsword"))
        self.assertTrue(C.is_magic_or_special("+2 mithral breastplate"))
        self.assertTrue(C.is_magic_or_special("Celestial armor"))

    def test_too_few_multiclass_rows_fail(self):
        rows = self._passing_set()
        self.assertTrue(any("multiclass" in e for e in self.errors(rows, min_multiclass=6)))

    def test_no_skald_shifter_row_fails(self):
        rows = self._passing_set()
        skald = next(r for r in rows if r["slug"] == "skald")
        skald["classes"] = f"skald:{skald['level']}"
        self.assertTrue(any("Skald/Shifter" in e for e in self.errors(rows)))

    def test_no_drow_fails(self):
        rows = self._passing_set()
        rows[0]["race"] = "Elf"
        self.assertTrue(any("drow" in e for e in self.errors(rows)))

    def test_fewer_than_three_container_rows_fail(self):
        rows = self._passing_set()
        rows[0]["containers"] = ""
        self.assertTrue(any("container" in e for e in self.errors(rows)))

    def test_a_row_with_no_link_fails(self):
        rows = self._passing_set()
        rows[3]["link"] = ""
        self.assertTrue(any(rows[3]["slug"] in e and "link" in e for e in self.errors(rows)))

    def test_an_unknown_class_fails(self):
        rows = self._passing_set()
        rows[0]["classes"] = rows[0]["classes"] + "/nonesuch:1"
        rows[0]["level"] = str(int(rows[0]["level"]) + 1)
        self.assertTrue(any("nonesuch" in e for e in self.errors(rows)))

    def test_the_committed_set_passes(self):
        path = os.path.join(REPO_ROOT, C.DEFAULT_BUILDS)
        seed, rows = C.read_builds(path)
        self.assertEqual(C.check_rows(rows, seed, REPO_ROOT), [])


if __name__ == "__main__":
    unittest.main()
