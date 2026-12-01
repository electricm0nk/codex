"""Fixture-tree test for scripts/test_inventory.py census (one row per test unit)."""
import subprocess, sys, tempfile, unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "test_inventory.py"

FIXTURE = {
    "tests/a.rs": "#[test]\nfn t() {}\n",
    "crates/x/tests/b.rs": "#[tokio::test]\nasync fn t() {}\n",
    "src/c.rs": "#[test]\nfn t() {}\n#[test]\nfn u() {}\n",
    "src/helper.rs": "fn not_a_test() {}\n",
    "tests/helper_only.rs": "fn h() {}\n",
    "ui/a.test.ts": "", "ui/b.test.tsx": "", "ui/c.test.mjs": "", "ui/d.test.js": "",
    "ui/plain.ts": "",
    "py/test_a.py": "", "py/b_test.py": "", "py/notatest.py": "",
    "sh/test_a.sh": "", "sh/b.test.sh": "", "sh/run.sh": "",
}


class Census(unittest.TestCase):
    def test_one_row_per_unit_with_kind(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for rel, body in FIXTURE.items():
                p = root / rel
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(body)
            run = lambda *a: subprocess.run(a, cwd=d, check=True, capture_output=True, text=True)
            run("git", "init", "-q")
            run("git", "add", "-A")
            out = run(sys.executable, str(SCRIPT), "census").stdout.splitlines()
            rows = dict(l.split("\t") for l in out)
            self.assertEqual(len(out), 11)
            kinds = {}
            for k in rows.values():
                kinds[k] = kinds.get(k, 0) + 1
            self.assertEqual(kinds, {"rust-tests-dir": 2, "rust-src": 1, "frontend": 4, "python": 2, "shell": 2})
            self.assertEqual(rows["src/c.rs"], "rust-src")  # two attributes, still one unit
            self.assertEqual(rows["crates/x/tests/b.rs"], "rust-tests-dir")

    def test_the_archived_tests_folder_is_not_a_unit(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for rel, body in {**FIXTURE, "archived-tests/tests/old.rs": "#[test]\nfn t() {}\n",
                              "archived-tests/scripts/tests/test_old.py": ""}.items():
                p = root / rel
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(body)
            run = lambda *a: subprocess.run(a, cwd=d, check=True, capture_output=True, text=True)
            run("git", "init", "-q")
            run("git", "add", "-A")
            out = run(sys.executable, str(SCRIPT), "census").stdout.splitlines()
            self.assertEqual(len(out), 11)
            self.assertFalse([l for l in out if l.startswith("archived-tests/")])


if __name__ == "__main__":
    unittest.main()
