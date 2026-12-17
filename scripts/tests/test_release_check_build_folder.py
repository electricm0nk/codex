"""The release check (`scripts/verify.sh --release`) starts warm, and no build folder serves another tree.

`--release` runs the check in one permanent worktree, checked out at the caller's commit, with one
permanent build folder, so a second release check rebuilds only what changed. Any run with
CARGO_TARGET_DIR set records the source tree in that folder (`.source-tree`) and refuses a folder
last used by another tree: cargo would otherwise serve that tree's artifacts as a plausible wrong
result (AGENTS.md "Concurrency and Measurement").
"""
import fcntl, os, shutil, subprocess, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VERIFY = ROOT / "scripts/verify.sh"
# What verify.sh reads before its first stage; the copy below needs nothing else.
NEEDS = ("verify.sh", "verify-baselines.env", "pcgen-oracle-pin.env", "compile-cache.sh")


def run(verify, *args, **env):
    full = {**os.environ, "RETRO_DISABLE": "1", **env}
    # --local: without it verify.sh hands the run to the test door, which may send it to a guest
    return subprocess.run(["bash", str(verify), "--local", *args, "--only", "preflight-disk"],
                          env=full, capture_output=True, text=True)


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout.strip()


class BuildFolderGuard(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.folder = Path(self.tmp.name) / "target"
        self.logs = str(Path(self.tmp.name) / "logs")

    def tearDown(self):
        self.tmp.cleanup()

    def test_folder_last_used_by_another_tree_is_refused(self):
        self.folder.mkdir()
        (self.folder / ".source-tree").write_text("/some/other/tree\n")
        r = run(VERIFY, CARGO_TARGET_DIR=str(self.folder), VERIFY_LOG_DIR=self.logs)
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
        self.assertIn("last used by /some/other/tree", r.stderr)
        self.assertNotIn("preflight-disk", r.stdout)
        self.assertEqual((self.folder / ".source-tree").read_text(), "/some/other/tree\n")

    def test_new_folder_runs_and_records_this_tree(self):
        r = run(VERIFY, CARGO_TARGET_DIR=str(self.folder), VERIFY_LOG_DIR=self.logs)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual((self.folder / ".source-tree").read_text().strip(), str(ROOT.resolve()))
        r = run(VERIFY, CARGO_TARGET_DIR=str(self.folder), VERIFY_LOG_DIR=self.logs)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)


class ReleaseCheck(unittest.TestCase):
    """A throwaway repo holding only the files verify.sh reads before its first stage."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.repo, self.tree, self.folder = base / "repo", base / "release-tree", base / "release-target"
        (self.repo / "scripts").mkdir(parents=True)
        for name in NEEDS:
            shutil.copy(ROOT / "scripts" / name, self.repo / "scripts" / name)
        git(self.repo, "init", "-q")
        self.commit("first")
        self.env = {"VERIFY_RELEASE_TREE": str(self.tree), "VERIFY_RELEASE_TARGET_DIR": str(self.folder),
                    "VERIFY_LOG_DIR": str(base / "logs"), "CARGO_TARGET_DIR": str(base / "caller-target")}

    def tearDown(self):
        self.tmp.cleanup()

    def commit(self, message):
        (self.repo / "note.txt").write_text(message)
        git(self.repo, "add", "-A")
        git(self.repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", message)

    def release(self):
        return run(self.repo / "scripts/verify.sh", "--release", **self.env)

    def test_second_release_check_reuses_the_permanent_tree_and_folder(self):
        r = self.release()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn(f"repo:  {self.tree}", r.stdout)
        self.assertEqual(git(self.tree, "rev-parse", "HEAD"), git(self.repo, "rev-parse", "HEAD"))
        self.assertEqual((self.folder / ".source-tree").read_text().strip(), str(self.tree.resolve()))
        self.commit("second")
        r = self.release()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(git(self.tree, "rev-parse", "HEAD"), git(self.repo, "rev-parse", "HEAD"))
        self.assertEqual(git(self.repo, "worktree", "list").count("\n"), 1)  # still one release tree

    def test_uncommitted_caller_changes_are_refused(self):
        (self.repo / "note.txt").write_text("edited")
        r = self.release()
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
        self.assertIn("uncommitted", r.stderr)
        self.assertFalse(self.tree.exists())

    def test_second_release_check_at_the_same_time_is_refused(self):
        self.folder.mkdir()
        with open(self.folder / ".release-check.lock", "w") as held:
            fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
            r = self.release()
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
        self.assertIn("another release check", r.stderr)

    def test_retro_event_lands_in_the_callers_tree_and_leaves_the_release_tree_clean(self):
        # retro.py and its schema are part of the commit, as in the real repo
        (self.repo / "docs/retro").mkdir(parents=True)
        shutil.copy(ROOT / "scripts/retro.py", self.repo / "scripts/retro.py")
        shutil.copy(ROOT / "docs/retro/schema.json", self.repo / "docs/retro/schema.json")
        self.commit("with retro")
        r = run(self.repo / "scripts/verify.sh", "--release", RETRO_DISABLE="", RETRO_ACTOR="release-selftest",
                **self.env)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(git(self.tree, "status", "--porcelain"), "")
        shards = list((self.repo / "docs/retro/events").glob("*.jsonl"))
        self.assertEqual(len(shards), 1, shards)
        self.assertIn('"verification"', shards[0].read_text())


if __name__ == "__main__":
    unittest.main()
