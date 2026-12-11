#!/usr/bin/env python3
"""Tests for `scripts/pcg_line_census.py` on small `.pcg` and `map.rs` fixtures."""

import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import pcg_line_census as PLC  # noqa: E402

MAP_RS = '''
pub const MAPPING: &[(&str, KeyRule)] = &[
    ("SKILL", KeyRule::Field("skillAllocations, ranks summed")),
    ("LANGUAGE", KeyRule::Field("the Languages custom feat")),
    ("CHARACTERBIO", KeyRule::Record("Biography")),
    ("BIRTHDAY", KeyRule::Record("Biography")),
    ("PCGVERSION", KeyRule::Setting),
    ("CHARACTERNAME", KeyRule::Field("displayLabel")),
    ("WEAPONPROF", KeyRule::Derived("proficiencies")),
];
'''

RIGHT = {
    "SKILL": "skillAllocations",
    "LANGUAGE": "bio.languages",
    "CHARACTERBIO": "bio.biography",
    "BIRTHDAY": PLC.CUSTOM,
    "PCGVERSION": PLC.SETTING,
    "CHARACTERNAME": "displayLabel",
    "WEAPONPROF": PLC.DERIVED,
    "AUTOSORTGEAR": PLC.SETTING,
}

SECRET = "Zyzzogeton the Unrepeatable"


def _touch(path, content):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(content)


def _fixture(tmp, map_rs=MAP_RS):
    map_path = os.path.join(tmp, "map.rs")
    _touch(map_path, map_rs)
    oracle = os.path.join(tmp, "oracle")
    _touch(
        os.path.join(oracle, "code/a.pcg"),
        "﻿PCGVERSION:2.0\n# Section\n\nCHARACTERNAME:A\n"
        "SKILL:Ride|CLASSBOUGHT:[CLASS:Paladin|RANKS:1.0]\nSKILL:Climb\n"
        "  LANGUAGE:Common|LANGUAGE:Elven\r\nCHARACTERBIO:\n|\n",
    )
    _touch(os.path.join(oracle, "code/old.pcg"), "Tordek\n12,10\n")  # PCGen 2.x: refused
    _touch(os.path.join(oracle, "build/install/copy.pcg"), "PCGVERSION:2.0\nSKILL:Ride\n")  # a build copy
    samples = os.path.join(tmp, "samples")
    _touch(
        os.path.join(samples, "deep/b.pcg"),
        f"CHARACTERNAME:{SECRET}\nCHARACTERBIO:{SECRET} was born.\nAUTOSORTGEAR:Y\nWEAPONPROF:[WEAPON:Club]\n",
    )
    _touch(os.path.join(samples, "b.json"), "{}")
    return map_path, oracle, samples


class PcgLineCensusTest(unittest.TestCase):
    def test_kinds_are_read_the_way_the_importer_parses_a_line(self):
        self.assertEqual(
            PLC.line_kinds("﻿PCGVERSION:1\n#x\n\n |A:b\nB\nC:[D:e|F:g]|H:i\n|\n"),
            ["PCGVERSION", "A", "B", "C"],
        )
        self.assertIsNone(PLC.line_kinds("Tordek\n12,10\n"))

    def test_rows_count_both_populations_and_skip_refused_files_and_build_copies(self):
        with tempfile.TemporaryDirectory() as tmp:
            map_path, oracle, samples = _fixture(tmp)
            rows, stats = PLC.build(map_path, oracle, samples, RIGHT)
        by_kind = {row["line_kind"]: row for row in rows}
        self.assertEqual(stats["oracle_files_read"], 2)
        self.assertEqual(stats["oracle_files_refused"], 1)
        self.assertEqual(stats["sample_files_read"], 1)
        self.assertEqual(by_kind["SKILL"]["count"], 2)
        self.assertEqual(by_kind["CHARACTERBIO"]["oracle_lines"], 1)
        self.assertEqual(by_kind["CHARACTERBIO"]["sample_lines"], 1)
        self.assertEqual(by_kind["CHARACTERBIO"]["count"], 2)
        self.assertEqual(by_kind["CHARACTERNAME"]["files"], 2)
        # A MAPPING key no file holds still gets a row, so a verdict never depends on the population.
        self.assertEqual(by_kind["BIRTHDAY"]["count"], 0)
        self.assertEqual(by_kind["AUTOSORTGEAR"]["today_target"], "unknown key: a custom feat")

    def test_verdicts_follow_mapping_against_the_right_target(self):
        with tempfile.TemporaryDirectory() as tmp:
            map_path, oracle, samples = _fixture(tmp)
            rows, _ = PLC.build(map_path, oracle, samples, RIGHT)
            verdicts = {row["line_kind"]: row["verdict"] for row in rows}
            self.assertEqual(verdicts["SKILL"], "right")
            self.assertEqual(verdicts["LANGUAGE"], "custom-wrong")
            self.assertEqual(verdicts["CHARACTERBIO"], "custom-wrong")
            self.assertEqual(verdicts["AUTOSORTGEAR"], "custom-wrong")
            self.assertEqual(verdicts["BIRTHDAY"], "custom-right")
            self.assertEqual(verdicts["PCGVERSION"], "right")
            self.assertEqual(verdicts["WEAPONPROF"], "right")
            fixed = MAP_RS.replace('Field("the Languages custom feat")', 'Field("bio.languages")').replace(
                'KeyRule::Record("Biography")),\n    ("BIRTHDAY"', 'KeyRule::Field("bio.biography")),\n    ("BIRTHDAY"'
            )
            map_path, _, _ = _fixture(tmp, fixed)
            verdicts = {row["line_kind"]: row["verdict"] for row in PLC.build(map_path, oracle, samples, RIGHT)[0]}
            self.assertEqual(verdicts["LANGUAGE"], "right")
            self.assertEqual(verdicts["CHARACTERBIO"], "right")
            # A kind the app has a place for, reported and kept nowhere, is dropped.
            dropped = MAP_RS.replace('("CHARACTERBIO", KeyRule::Record("Biography"))', '("CHARACTERBIO", KeyRule::Setting)')
            map_path, _, _ = _fixture(tmp, dropped)
            verdicts = {row["line_kind"]: row["verdict"] for row in PLC.build(map_path, oracle, samples, RIGHT)[0]}
            self.assertEqual(verdicts["CHARACTERBIO"], "dropped")

    def test_a_kind_with_no_right_target_fails_the_census(self):
        with tempfile.TemporaryDirectory() as tmp:
            map_path, oracle, samples = _fixture(tmp)
            right = {k: v for k, v in RIGHT.items() if k not in ("AUTOSORTGEAR", "BIRTHDAY")}
            with self.assertRaises(PLC.CensusError) as caught:
                PLC.build(map_path, oracle, samples, right)
            self.assertIn("AUTOSORTGEAR", str(caught.exception))
            self.assertIn("BIRTHDAY", str(caught.exception))

    def test_check_fails_on_custom_wrong_rows_and_the_output_holds_no_sample_text(self):
        with tempfile.TemporaryDirectory() as tmp:
            map_path, oracle, samples = _fixture(tmp)
            out = os.path.join(tmp, "routing.tsv")
            argv = ["--map-rs", map_path, "--oracle-dir", oracle, "--sample-dir", samples, "--output", out]
            original = PLC.RIGHT
            PLC.RIGHT = RIGHT
            try:
                stdout, stderr = io.StringIO(), io.StringIO()
                with redirect_stdout(stdout), redirect_stderr(stderr):
                    self.assertEqual(PLC.main(argv + ["--check"]), 1)
                self.assertIn("custom-wrong=3", stdout.getvalue())
                with open(out, encoding="utf-8") as fh:
                    tsv = fh.read()
                self.assertNotIn("Zyzzogeton", tsv + stdout.getvalue() + stderr.getvalue())
                self.assertEqual(tsv.splitlines()[0].split("\t")[:5], ["line_kind", "count", "today_target", "right_target", "verdict"])
                clean = {k: (v if k not in ("LANGUAGE", "CHARACTERBIO", "AUTOSORTGEAR") else PLC.CUSTOM) for k, v in RIGHT.items()}
                PLC.RIGHT = clean
                with redirect_stdout(io.StringIO()):
                    self.assertEqual(PLC.main(argv + ["--check"]), 0)
            finally:
                PLC.RIGHT = original

    def test_every_key_of_the_real_mapping_has_a_right_target(self):
        mapping = PLC.read_mapping(PLC.MAP_RS)
        self.assertGreater(len(mapping), 50)
        self.assertEqual(sorted(set(mapping) - set(PLC.RIGHT)), [])


if __name__ == "__main__":
    unittest.main()
