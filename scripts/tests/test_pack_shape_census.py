import json, subprocess, sys, tempfile, unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "pack_shape_census.py"


class PackShapeCensus(unittest.TestCase):
    def test_one_row_per_kind_field_with_counts_and_types(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d)
            (src / "MANIFEST.json").write_text("{}")
            (src / "alpha.json").write_text(json.dumps([{"a": 1, "b": "x"}, {"a": 2.5}, {"a": None}]))
            (src / "beta.json").write_text(json.dumps([{"a": [1]}]))
            out = Path(d) / "out.tsv"
            r = subprocess.run([sys.executable, str(SCRIPT), str(src), str(out)], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            rows = [l.split("\t") for l in out.read_text().splitlines()]
            self.assertEqual(rows[0], ["kind", "field", "records", "kind_records", "value_types", "engine_needs"])
            got = {(r[0], r[1]): r[2:5] for r in rows[1:]}
            self.assertEqual(got[("alpha", "a")][:2], ["3", "3"])
            self.assertEqual(got[("alpha", "a")][2], "float,int,null")
            self.assertEqual(got[("alpha", "b")][:2], ["1", "3"])
            self.assertEqual(got[("beta", "a")][2], "list")
            self.assertEqual(len(got), 3)

    def test_missing_dir_fails(self):
        r = subprocess.run([sys.executable, str(SCRIPT), "/nonexistent-dir", "/dev/null"], capture_output=True)
        self.assertNotEqual(r.returncode, 0)


if __name__ == "__main__":
    unittest.main()
