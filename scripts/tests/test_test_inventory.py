"""Fixture-tree tests for scripts/test_inventory.py: census (one row per test unit) and check (census = inventory)."""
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


HEADER = "path\tkind\tpurpose\tverdict\tevidence\ttier\trun_cost\trenamed_from\n"


def tree_with_inventory(d, extra=None, drop_rows=(), extra_rows=()):
    """A git tree of FIXTURE (+ extra) whose docs/testing/test-inventory.tsv lists every census unit."""
    root = Path(d)
    for rel, body in {**FIXTURE, **(extra or {})}.items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(body)
    run = lambda *a: subprocess.run(a, cwd=d, capture_output=True, text=True)
    run("git", "init", "-q")
    run("git", "add", "-A")
    units = [l.split("\t") for l in run(sys.executable, str(SCRIPT), "census").stdout.splitlines()]
    rows = [f"{p}\t{k}\tchecks {p}\tKEEP\t-\tdefault\t-\t-\n" for p, k in units if p not in drop_rows]
    rows += [f"{p}\tpython\tchecks {p}\tKEEP\t-\tdefault\t-\t-\n" for p in extra_rows]
    inv = root / "docs/testing/test-inventory.tsv"
    inv.parent.mkdir(parents=True, exist_ok=True)
    inv.write_text(HEADER + "".join(rows))
    run(sys.executable, str(SCRIPT), "render")
    return run


class Check(unittest.TestCase):
    def test_every_unit_listed_passes(self):
        with tempfile.TemporaryDirectory() as d:
            r = tree_with_inventory(d)(sys.executable, str(SCRIPT), "check")
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertIn("11 units", r.stdout)

    def test_an_unlisted_test_file_fails(self):
        with tempfile.TemporaryDirectory() as d:
            run = tree_with_inventory(d)
            Path(d, "py/test_new.py").write_text("")
            run("git", "add", "py/test_new.py")
            r = run(sys.executable, str(SCRIPT), "check")
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("unlisted\tpy/test_new.py", r.stdout)

    def test_a_row_whose_file_is_gone_fails(self):
        with tempfile.TemporaryDirectory() as d:
            r = tree_with_inventory(d, extra_rows=["py/test_removed.py"])(sys.executable, str(SCRIPT), "check")
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("gone\tpy/test_removed.py", r.stdout)

    def test_a_listed_unit_missing_from_the_inventory_fails(self):
        with tempfile.TemporaryDirectory() as d:
            r = tree_with_inventory(d, drop_rows=["src/c.rs"])(sys.executable, str(SCRIPT), "check")
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("unlisted\tsrc/c.rs", r.stdout)

    def test_a_page_not_rendered_from_the_rows_fails(self):
        with tempfile.TemporaryDirectory() as d:
            run = tree_with_inventory(d)
            page = Path(d, "docs/testing/test-inventory.md")
            page.write_text(page.read_text() + "hand edit\n")
            r = run(sys.executable, str(SCRIPT), "check")
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("stale\tdocs/testing/test-inventory.md", r.stdout)

    def test_a_duplicate_row_fails(self):
        with tempfile.TemporaryDirectory() as d:
            r = tree_with_inventory(d, extra_rows=["py/test_a.py"])(sys.executable, str(SCRIPT), "check")
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("duplicate\tpy/test_a.py", r.stdout)

    def test_a_slow_test_missing_from_the_slow_list_fails(self):
        slow = {"scripts/slow-tier.tsv": "workspace\tsuite\ttest\tseconds\n",
                "src/slow.rs": '#[test]\n#[ignore = "slow"]\nfn takes_a_minute() {}\n'}
        with tempfile.TemporaryDirectory() as d:
            r = tree_with_inventory(d, extra=slow)(sys.executable, str(SCRIPT), "check")
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("marked slow but not in slow-tier.tsv: takes_a_minute", r.stdout)

    def test_a_listed_slow_test_passes(self):
        slow = {"scripts/slow-tier.tsv": "workspace\tsuite\ttest\tseconds\nroot\tunittests src/lib.rs [x]\tslow::takes_a_minute\t60\n",
                "src/slow.rs": '#[test]\n#[ignore = "slow"]\nfn takes_a_minute() {}\n'}
        with tempfile.TemporaryDirectory() as d:
            r = tree_with_inventory(d, extra=slow)(sys.executable, str(SCRIPT), "check")
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)


if __name__ == "__main__":
    unittest.main()
