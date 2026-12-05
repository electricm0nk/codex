#!/usr/bin/env python3
"""Tests for scripts/apply_raw_token_map.py: a row adds or replaces a raw token, a second run changes nothing,
the licence stamps and the file's layout stay, and a record without its stamps is refused."""
import json, sys, tempfile, unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import apply_raw_token_map as A  # noqa: E402

STAMPS = {"license": "OGL", "pi_field": None, "pi_marker": None}


class ApplyRawTokenMap(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        (self.dir / "thin.json").write_text(json.dumps({"data": {"key": "Helm"}, **STAMPS}, indent=2))
        (self.dir / "held.json").write_text(json.dumps({"data": {"raw_tokens": [{"key": "SPELLS", "value": "[redacted PI]"}]}, **STAMPS}, indent=2) + "\n")
        self.map = self.dir / "map.tsv"
        self.map.write_text(
            "record\tkey\told_value\tnew_value\tpcgen_line\n"
            "thin.json\tSPELLS\t\tHelm|TIMES=3|Teleport\tx.lst:1\n"
            "held.json\tSPELLS\t[redacted PI]\tSash|TIMES=1|Feather Fall\tx.lst:2\n"
        )

    def test_rows_apply_once_and_keep_stamps_and_layout(self):
        self.assertEqual(A.run(self.map, self.dir, check=True), 1, "rows not yet applied fail the check")
        self.assertEqual(A.run(self.map, self.dir, check=False), 0)
        thin_text = (self.dir / "thin.json").read_text()
        thin, held = json.loads(thin_text), json.loads((self.dir / "held.json").read_text())
        self.assertEqual(thin["data"]["raw_tokens"], [{"key": "SPELLS", "value": "Helm|TIMES=3|Teleport"}])
        self.assertEqual(held["data"]["raw_tokens"], [{"key": "SPELLS", "value": "Sash|TIMES=1|Feather Fall"}])
        self.assertEqual({k: thin[k] for k in STAMPS}, STAMPS)
        self.assertFalse(thin_text.endswith("\n"), "a file without a final newline keeps none")
        self.assertTrue((self.dir / "held.json").read_text().endswith("\n"))
        self.assertEqual(A.run(self.map, self.dir, check=True), 0, "a second run has nothing to apply")

    def test_a_record_without_its_licence_stamps_is_refused(self):
        (self.dir / "thin.json").write_text(json.dumps({"data": {"key": "Helm"}, "license": "OGL"}))
        with self.assertRaises(ValueError):
            A.run(self.map, self.dir, check=False)


if __name__ == "__main__":
    unittest.main()
