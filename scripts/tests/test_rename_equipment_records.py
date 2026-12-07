#!/usr/bin/env python3
"""Tests for `scripts/rename_equipment_records.py` on a two-table, two-record fixture repo."""

import json
import os
import sys
import tempfile
import unittest

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import rename_equipment_records as R  # noqa: E402


def _write(path, doc, newline=True):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(json.dumps(doc, indent=2, ensure_ascii=False) + ("\n" if newline else ""))


def _read(path):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


class RenameEquipmentRecordsTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = self.tmp.name
        self.items = os.path.join(self.repo, "data/rules_tables/book/ITEMS.json")
        self.mods = os.path.join(self.repo, "data/rules_tables/book/MODS.json")
        _write(self.items, {"format": 1, "rows": [
            {"key": "Darkwood Buckler", "name": "Light Wooden Shield (Base)", "cost_gp": 203.0},
            {"key": "Potion of Cure Light Wounds", "name": "Potion", "cost_gp": 50.0},
        ]})
        _write(self.mods, {"format": 1, "rows": [
            {"key": "Bashing", "name": "Bashing", "category": "Equipmods"},
            {"key": "Bashing", "name": "Shield Spikes", "category": "Equipmods", "cost_gp": 0.0},
        ]})
        self.buckler = os.path.join(self.repo, "data/corpus/core/equipment/arms_armor/darkwood_buckler.json")
        _write(self.buckler, {"license": "OGL", "data": {"key": "Darkwood Buckler", "name": "Light Wooden Shield (Base)"}}, newline=False)
        self.potion = os.path.join(self.repo, "data/corpus/core/equipment/magic_items/potion.json")
        _write(self.potion, {"license": "OGL", "data": {"key": "Potion of Cure Light Wounds", "name": "Potion",
                                                        "raw_tokens": [{"key": "KEY", "value": "Potion of Cure Light Wounds"}]}})
        self.map = os.path.join(self.repo, "map.tsv")

    def tearDown(self):
        self.tmp.cleanup()

    def _map(self, *rows):
        with open(self.map, "w", encoding="utf-8") as fh:
            fh.write("\t".join(R.HEADER) + "\n")
            for row in rows:
                fh.write("\t".join(row) + "\n")

    def _run(self, mode):
        return R.main([mode, "--map", self.map, "--repo", self.repo])

    def test_renames_the_addressed_rows_and_carries_the_base_into_the_corpus(self):
        self._map(
            ("book/ITEMS", "Darkwood Buckler", "Light Wooden Shield (Base)", "Darkwood Buckler", "copy-base-name"),
            ("book/ITEMS", "Potion of Cure Light Wounds", "Potion", "Potion of Cure Light Wounds", "copy-base-name"),
            ("book/MODS", "Bashing", "Bashing", "Shield Spikes", "key-as-name"),
            ("corpus/core", "Darkwood Buckler", "Light Wooden Shield (Base)", "Darkwood Buckler", "copy-base-name"),
            ("corpus/core", "Potion of Cure Light Wounds", "Potion", "Potion of Cure Light Wounds", "copy-base-name"),
        )
        self.assertEqual(self._run("check"), 1)
        self.assertEqual(self._run("apply"), 0)
        self.assertEqual(self._run("check"), 0)
        self.assertEqual([r["name"] for r in _read(self.items)["rows"]], ["Darkwood Buckler", "Potion of Cure Light Wounds"])
        # Only the addressed twin of a repeated key moves; it now reads as its twin already did.
        self.assertEqual([r["name"] for r in _read(self.mods)["rows"]], ["Shield Spikes", "Shield Spikes"])
        buckler = _read(self.buckler)
        self.assertEqual(buckler["data"]["name"], "Darkwood Buckler")
        self.assertEqual(buckler["data"]["raw_tokens"], [{"key": "BASEITEM", "value": "Light Wooden Shield (Base)"}])
        self.assertEqual(buckler["license"], "OGL")
        with open(self.buckler, encoding="utf-8") as fh:
            self.assertFalse(fh.read().endswith("\n"), "the file keeps its own last line")
        # A record not cut from a base gets no BASEITEM.
        self.assertEqual(len(_read(self.potion)["data"]["raw_tokens"]), 1)
        # Again: every row is already done, the twins that now share a name included.
        self.assertEqual(self._run("apply"), 0)
        self.assertEqual(self._run("check"), 0)

    def test_refuses_a_row_that_matches_no_record_or_two_and_writes_nothing(self):
        with open(self.items, encoding="utf-8") as fh:
            before = fh.read()
        self._map(
            ("book/ITEMS", "Potion of Cure Light Wounds", "Potion", "Potion of Cure Light Wounds", "copy-base-name"),
            ("book/ITEMS", "Longsword", "Longsword (Base)", "Longsword", "copy-base-name"),
        )
        self.assertEqual(self._run("apply"), 1)
        with open(self.items, encoding="utf-8") as fh:
            self.assertEqual(fh.read(), before)
        with open(self.mods, encoding="utf-8") as fh:
            doc = json.load(fh)
        doc["rows"][1]["name"] = "Bashing"
        _write(self.mods, doc)
        self._map(("book/MODS", "Bashing", "Bashing", "Shield Spikes", "key-as-name"))
        self.assertEqual(self._run("apply"), 1)

    def test_refuses_a_corpus_record_whose_base_item_names_another_base(self):
        doc = _read(self.buckler)
        doc["data"]["raw_tokens"] = [{"key": "BASEITEM", "value": "Buckler (Base)"}]
        _write(self.buckler, doc)
        self._map(("corpus/core", "Darkwood Buckler", "Light Wooden Shield (Base)", "Darkwood Buckler", "copy-base-name"))
        self.assertEqual(self._run("apply"), 1)
        self.assertEqual(_read(self.buckler)["data"]["name"], "Light Wooden Shield (Base)")

    def test_make_map_takes_the_census_name_drops_a_leading_bar_and_adds_the_corpus_twin(self):
        names = os.path.join(self.repo, "names.tsv")
        with open(names, "w", encoding="utf-8") as fh:
            fh.write("# count: 2 rows\n")
            fh.write("book\tkey\tcatalog_name\tpcgen_name\tkind\tpcgen_book\tpcgen_lst\tpcgen_line\tcodex_table\n")
            fh.write("B\tDarkwood Buckler\tLight Wooden Shield (Base)\tDarkwood Buckler\tcopy-base-name\tx\ty\t1\tbook/ITEMS\n")
            fh.write("B\tBashing\tBashing\t|Shield Spikes\tkey-as-name\tx\ty\t2\tbook/MODS\n")
        rows = R.make_map(names, self.repo)
        self.assertEqual([(r["table"], r["new_name"]) for r in rows],
                         [("book/ITEMS", "Darkwood Buckler"), ("corpus/core", "Darkwood Buckler"), ("book/MODS", "Shield Spikes")])


if __name__ == "__main__":
    unittest.main()
