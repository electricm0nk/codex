"""The `packs-full` verify stage tests every crate under crates/ except codex-ingest, found from crates/*/Cargo.toml.

A new crate is tested by the full gate with no edit to verify.sh; a tree with no such crate fails the stage
rather than passing on nothing. Runs verify.sh on a copied tree with a fake `cargo` on PATH that records its
arguments, so the crate list and the verdict tested are the ones the script computes.

    python3 -m unittest -v scripts/tests/test_verify_packs_full_stage.py
"""
import os, shutil, subprocess, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# What verify.sh reads before its first stage.
NEEDS = ("verify.sh", "verify-baselines.env", "pcgen-oracle-pin.env", "compile-cache.sh")
FAKE_CARGO = """#!/bin/sh
echo "$@" >> "$FAKE_CARGO_CALLS"
echo "     Running unittests src/lib.rs (target/debug/deps/x)"
echo "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"
exit "${FAKE_CARGO_EXIT:-0}"
"""


class PacksFullStage(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = Path(self.tmp.name)
        self.repo, self.bin, self.calls = t / "repo", t / "bin", t / "calls"
        (self.repo / "scripts").mkdir(parents=True)
        for name in NEEDS:
            shutil.copy(ROOT / "scripts" / name, self.repo / "scripts" / name)
        self.crate("codex-ingest", "codex-ingest")
        self.bin.mkdir()
        (self.bin / "cargo").write_text(FAKE_CARGO)
        (self.bin / "cargo").chmod(0o755)

    def tearDown(self):
        self.tmp.cleanup()

    def crate(self, folder, name):
        d = self.repo / "crates" / folder
        d.mkdir(parents=True)
        (d / "Cargo.toml").write_text(f'[package]\nname = "{name}"\nversion = "0.1.0"\n\n[dependencies]\nserde = {{ version = "1" }}\n')

    def verify(self, *args, cargo_exit=0):
        env = {**os.environ, "RETRO_DISABLE": "1", "VERIFY_LOG_DIR": str(Path(self.tmp.name) / "logs"),
               "PATH": f"{self.bin}:{os.environ['PATH']}", "FAKE_CARGO_CALLS": str(self.calls),
               "FAKE_CARGO_EXIT": str(cargo_exit)}
        env.pop("CARGO_TARGET_DIR", None)
        return subprocess.run(["bash", str(self.repo / "scripts/verify.sh"), "--local", *args], env=env,
                              capture_output=True, text=True)

    def cargo_calls(self):
        return self.calls.read_text().splitlines() if self.calls.exists() else []

    def test_stage_is_in_the_full_set_and_not_the_quick_set(self):
        self.assertIn("packs-full", self.verify("--plan").stdout.split())
        self.assertNotIn("packs-full", self.verify("--quick", "--data-unchanged", "--plan").stdout.split())

    def test_every_crate_but_codex_ingest_is_tested_by_its_package_name(self):
        self.crate("pack", "codex-pack")
        self.crate("sheet", "formula-sheet")
        r = self.verify("--only", "packs-full")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        calls = self.cargo_calls()
        self.assertEqual(len(calls), 2, calls)
        for name in ("codex-pack", "formula-sheet"):
            self.assertTrue(any("--locked" in c.split() and f"-p {name}" in c for c in calls), (name, calls))
        self.assertFalse(any("codex-ingest" in c for c in calls), calls)
        self.assertIn("codex-pack: 3 passed", r.stdout)
        self.assertIn("PASS  packs-full", r.stdout)

    def test_a_tree_with_no_crate_but_codex_ingest_fails_the_stage(self):
        r = self.verify("--only", "packs-full")
        self.assertNotEqual(r.returncode, 0, r.stdout)
        self.assertIn("FAIL  packs-full", r.stdout)
        self.assertIn("no crate", r.stdout)
        self.assertEqual(self.cargo_calls(), [])

    def test_a_failing_crate_fails_the_stage(self):
        self.crate("pack", "codex-pack")
        r = self.verify("--only", "packs-full", cargo_exit=101)
        self.assertNotEqual(r.returncode, 0, r.stdout)
        self.assertIn("FAIL  packs-full", r.stdout)
        self.assertIn("codex-pack", r.stdout)


if __name__ == "__main__":
    unittest.main()
