"""A quick verify run on a tree whose data/ differs from its fork point off origin/develop also runs the package checks.

A card that changes a file under data/ and runs only `verify.sh --quick` skipped the three stages that
read data/ against its producers (corpus-sweep, sheet-rules-check, sf-sheet-rules-check): twice a red
rule-package check reached a merge check that way. The quick set now adds them when data/ changed, and
when the fork point cannot be found (fail closed). The decision is taken where the caller's
origin/develop is and travels through the test door as a flag, since a guest holds only the sent commit.
"""
import os, shutil, subprocess, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# What verify.sh reads before its first stage.
NEEDS = ("verify.sh", "verify-baselines.env", "pcgen-oracle-pin.env", "compile-cache.sh")
PACKAGE_CHECKS = ("corpus-sweep", "sheet-rules-check", "sf-sheet-rules-check")


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout.strip()


class QuickSetDataRule(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = Path(self.tmp.name) / "repo"
        (self.repo / "scripts").mkdir(parents=True)
        (self.repo / "data").mkdir()
        for name in NEEDS:
            shutil.copy(ROOT / "scripts" / name, self.repo / "scripts" / name)
        (self.repo / "data/record.json").write_text("{}\n")
        git(self.repo, "init", "-q")
        self.commit("first")
        git(self.repo, "update-ref", "refs/remotes/origin/develop", "HEAD")

    def tearDown(self):
        self.tmp.cleanup()

    def commit(self, message):
        git(self.repo, "add", "-A")
        git(self.repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", message)

    def plan(self, *args):
        env = {**os.environ, "RETRO_DISABLE": "1", "VERIFY_LOG_DIR": str(Path(self.tmp.name) / "logs")}
        env.pop("CARGO_TARGET_DIR", None)
        r = subprocess.run(["bash", str(self.repo / "scripts/verify.sh"), "--local", *args, "--plan"], env=env, capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        return r.stdout.split()

    def test_quick_set_without_a_data_change_has_no_package_check(self):
        (self.repo / "scripts/other.txt").write_text("x\n")
        self.commit("not data")
        stages = self.plan("--quick")
        self.assertIn("preflight-disk", stages)
        for stage in PACKAGE_CHECKS:
            self.assertNotIn(stage, stages)

    def test_quick_set_adds_the_package_checks_when_a_data_file_changed(self):
        (self.repo / "data/record.json").write_text('{"changed": true}\n')
        self.assertTrue(set(PACKAGE_CHECKS) <= set(self.plan("--quick")), "an uncommitted data change")
        self.commit("data")
        self.assertTrue(set(PACKAGE_CHECKS) <= set(self.plan("--quick")), "a committed data change")
        git(self.repo, "reset", "-q", "--hard", "refs/remotes/origin/develop")
        (self.repo / "data/new.json").write_text("{}\n")
        self.assertTrue(set(PACKAGE_CHECKS) <= set(self.plan("--quick")), "an untracked data file")

    def test_quick_set_adds_the_package_checks_when_the_fork_point_is_unknown(self):
        git(self.repo, "update-ref", "-d", "refs/remotes/origin/develop")
        self.assertTrue(set(PACKAGE_CHECKS) <= set(self.plan("--quick")))

    def test_the_callers_decision_travels_as_a_flag_and_only_stays_as_given(self):
        git(self.repo, "update-ref", "-d", "refs/remotes/origin/develop")
        for stage in PACKAGE_CHECKS:
            self.assertNotIn(stage, self.plan("--quick", "--data-unchanged"), "a guest keeps the caller's decision")
        self.assertTrue(set(PACKAGE_CHECKS) <= set(self.plan("--quick", "--data-changed")))
        self.assertEqual(self.plan("--only", "preflight-disk"), ["preflight-disk"])


if __name__ == "__main__":
    unittest.main()
