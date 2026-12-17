"""The `slow` verify stage names each failed slow test in its own output, not only in a log file.

Through the door the stage runs on a test guest and its log sits in the guest's /tmp; the caller reads only the
streamed output. Runs verify.sh on a copied tree with a fake `scripts/slow_tier.py` that fails two tests.

    python3 -m unittest -v scripts/tests/test_verify_slow_stage.py
"""
import os, shutil, subprocess, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NEEDS = ("verify.sh", "verify-baselines.env", "pcgen-oracle-pin.env", "compile-cache.sh")
FAKE_SLOW_TIER = """import sys
print("test a::one ... FAILED")
print("slow tier root: 1 of 3 listed tests passed; cargo exit 101")
print("  FAILED tests/one.rs a::one")
print("  listed but did not run: tests/two.rs b::two")
sys.exit(1)
"""


class SlowStage(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = Path(self.tmp.name) / "repo"
        (self.repo / "scripts").mkdir(parents=True)
        for name in NEEDS:
            shutil.copy(ROOT / "scripts" / name, self.repo / "scripts" / name)
        (self.repo / "scripts/slow_tier.py").write_text(FAKE_SLOW_TIER)

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_failed_slow_test_is_named_in_the_stage_output(self):
        env = {**os.environ, "RETRO_DISABLE": "1", "VERIFY_LOG_DIR": str(Path(self.tmp.name) / "logs")}
        env.pop("CARGO_TARGET_DIR", None)
        r = subprocess.run(["bash", str(self.repo / "scripts/verify.sh"), "--local", "--only", "slow"], env=env,
                           capture_output=True, text=True)
        self.assertNotEqual(r.returncode, 0, r.stdout)
        self.assertIn("FAIL  slow", r.stdout)
        self.assertIn("FAILED tests/one.rs a::one", r.stdout)
        self.assertIn("listed but did not run: tests/two.rs b::two", r.stdout)


if __name__ == "__main__":
    unittest.main()
