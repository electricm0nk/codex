"""Selftest for the pre-push hook (scripts/git-hooks/pre-push) and its installer.

Scratch bare remote + clone; invented word hashed into a temp hash list (no
guarded word, no real hash). A token-shaped string is built at run time.
"""

import hashlib
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORD = "zorblequix"
TOKEN = "gh" + "p_" + "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6Q7r8"


def run(cmd, cwd, env=None, **kw):
    e = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t")
    e.update(env or {})
    return subprocess.run(cmd, cwd=cwd, env=e, capture_output=True, text=True, **kw)


class PrePushNameGuard(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.remote = self.tmp / "remote.git"
        self.clone = self.tmp / "clone"
        run(["git", "init", "-q", "--bare", str(self.remote)], self.tmp)
        run(["git", "clone", "-q", str(self.remote), str(self.clone)], self.tmp)
        (self.clone / "scripts").mkdir()
        shutil.copy(ROOT / "scripts/name_term_guard.py", self.clone / "scripts")
        hashes = self.tmp / "hashes.txt"
        hashes.write_text(hashlib.sha256(WORD.encode()).hexdigest() + "\n")
        shutil.copy(hashes, self.clone / "scripts/name_term_hashes.txt")
        self.git("add", "-A")
        self.git("commit", "-qm", "base")
        self.git("branch", "-M", "main")
        self.git("push", "-q", "origin", "main")
        inst = run(["bash", str(ROOT / "scripts/install_git_hooks.sh"), "refs/heads/guarded-main refs/heads/guarded/*"], self.clone)
        self.assertEqual(inst.returncode, 0, inst.stderr)

    def git(self, *a):
        r = run(["git", *a], self.clone)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r.stdout.strip()

    def remote_ref(self, ref):
        r = run(["git", "rev-parse", "-q", "--verify", ref], self.remote)
        return r.stdout.strip() if r.returncode == 0 else ""

    def commit(self, text, msg="work"):
        (self.clone / "f.txt").write_text(text + "\n")
        self.git("add", "f.txt")
        self.git("commit", "-qm", msg)

    def push(self, branch, ref):
        self.git("checkout", "-q", "-B", branch)
        return run(["git", "push", "origin", f"HEAD:refs/heads/{ref}"], self.clone)

    def test_guarded_added_line_is_refused_and_remote_ref_does_not_move(self):
        self.commit(f"hello {WORD}")
        r = self.push("w", "guarded-main")
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(self.remote_ref("refs/heads/guarded-main"), "")
        self.assertNotIn(WORD, r.stdout + r.stderr)
        self.assertIn("f.txt", r.stdout + r.stderr)

    def test_guarded_commit_message_and_token_shape_are_refused(self):
        self.commit("clean", msg=f"about {WORD}")
        self.assertNotEqual(self.push("w", "guarded/x").returncode, 0)
        self.git("reset", "-q", "--hard", "main")
        self.commit(TOKEN)
        r = self.push("w", "guarded/x")
        self.assertNotEqual(r.returncode, 0)
        self.assertNotIn(TOKEN, r.stdout + r.stderr)

    def test_clean_push_passes(self):
        self.commit("nothing special")
        self.assertEqual(self.push("w", "guarded-main").returncode, 0)
        self.assertNotEqual(self.remote_ref("refs/heads/guarded-main"), "")

    def test_other_ref_names_are_untouched(self):
        self.commit(f"hello {WORD}")
        self.assertEqual(self.push("w", "feature/x").returncode, 0)
        self.assertNotEqual(self.remote_ref("refs/heads/feature/x"), "")

    def test_installer_refuses_a_foreign_hook(self):
        hooks = Path(self.git("rev-parse", "--git-common-dir")) 
        hooks = (self.clone / hooks / "hooks") if not hooks.is_absolute() else hooks / "hooks"
        (hooks / "pre-commit").write_text("#!/bin/sh\n")
        r = run(["bash", str(ROOT / "scripts/install_git_hooks.sh"), "refs/heads/guarded-main refs/heads/guarded/*"], self.clone)
        self.assertNotEqual(r.returncode, 0)


if __name__ == "__main__":
    unittest.main()
