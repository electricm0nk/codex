#!/usr/bin/env python3
"""Tests for scripts/receipt_return_check.py on a throwaway repo."""
import hashlib, subprocess, sys, tempfile, unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "receipt_return_check.py"
PKG = "docs/pk"
RECEIPT = "- **Does not cover:** (1) the live app %s\n- **Status:** complete\n"


def redaction_line(path):
    """The line files_you_own.py prints in place of a path that holds a guarded word."""
    return f"<existing path redacted: holds a guarded word; sha256 {hashlib.sha256(path.encode()).hexdigest()[:12]}>"


def sh(d, *a):
    return subprocess.run(a, cwd=d, check=True, capture_output=True, text=True).stdout.strip()


class ReceiptReturnCheck(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.TemporaryDirectory()
        self.d = Path(self.t.name)
        sh(self.d, "git", "init", "-q")
        sh(self.d, "git", "config", "user.email", "a@b.c")
        sh(self.d, "git", "config", "user.name", "x")
        self.write("README", "x")
        self.commit("base")
        self.base = sh(self.d, "git", "rev-parse", "HEAD")

    def tearDown(self):
        self.t.cleanup()

    def write(self, rel, text):
        p = self.d / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    def commit(self, msg):
        sh(self.d, "git", "add", "-A")
        sh(self.d, "git", "commit", "-q", "-m", msg)
        return sh(self.d, "git", "rev-parse", "HEAD")

    def run_check(self, receipt_tail, extra=None, fyo=True, row_sha=True, redacted=()):
        self.write(f"{PKG}/artifacts/e1/X1.1_cycle_receipt.md", RECEIPT % receipt_tail)
        if fyo:
            lines = "".join(f"  {redaction_line(f)}\n" for f in redacted)
            self.write(f"{PKG}/artifacts/e1/x1.1/files_you_own.txt", "callers (1)\n  src/a.rs\n" + lines)
        self.write("src/a.rs", "1")
        for f in extra or []:
            self.write(f, "1")
        code = self.commit("card")
        sha = code if row_sha else "(this commit)"
        self.write(f"{PKG}/kanban.md", f"| X1.1 | t | complete | x | `r` / {sha} |\n| X1.2 | t | todo |\n")
        r = subprocess.run([sys.executable, str(SCRIPT), f"{self.d}/{PKG}/artifacts/e1/X1.1_cycle_receipt.md",
                            self.base, code], capture_output=True, text=True)
        return r.returncode, r.stdout

    def test_gap_naming_no_card_is_refused(self):
        code, out = self.run_check("is not driven.")
        self.assertEqual(code, 1)
        self.assertIn("names no card", out)

    def test_gap_naming_a_card_passes(self):
        self.assertEqual(self.run_check("is held by X1.2.")[0], 0)

    def test_gap_with_needs_no_card_reason_passes(self):
        self.assertEqual(self.run_check("needs no card: no file carries it.")[0], 0)

    def test_unlisted_file_is_refused_and_fence_exit_passes(self):
        code, out = self.run_check("held by X1.2.", extra=["src/b.rs"])
        self.assertEqual(code, 1)
        self.assertIn("src/b.rs", out)
        self.tearDown(); self.setUp()
        tail = "held by X1.2.\n- **Fence exit:** src/b.rs, caller of a.rs"
        self.assertEqual(self.run_check(tail, extra=["src/b.rs"])[0], 0)

    def named_path_card(self, extra):
        """A card whose listing came from files_you_own.py run on the one path it names."""
        self.write("docs/n.md", "text with no stem\n")
        listing = subprocess.run([sys.executable, str(SCRIPT.parent / "files_you_own.py"), "--repo", str(self.d),
                                  "docs/n.md"], capture_output=True, text=True).stdout
        self.write(f"{PKG}/artifacts/e1/X1.1_cycle_receipt.md", RECEIPT % "held by X1.2.")
        self.write(f"{PKG}/artifacts/e1/x1.1/files_you_own.txt", listing)
        for f in extra:
            self.write(f, "1")
        code = self.commit("card")
        self.write(f"{PKG}/kanban.md", f"| X1.1 | t | complete | x | `r` / {code} |\n| X1.2 | t | todo |\n")
        r = subprocess.run([sys.executable, str(SCRIPT), f"{self.d}/{PKG}/artifacts/e1/X1.1_cycle_receipt.md",
                            self.base, code], capture_output=True, text=True)
        return r.returncode, r.stdout

    def test_card_that_wrote_only_a_path_it_named_passes(self):
        self.assertEqual(self.named_path_card([]), (0, "OK\n"))

    def test_card_that_wrote_one_more_unnamed_file_is_refused(self):
        code, out = self.named_path_card(["docs/other.md"])
        self.assertEqual(code, 1)
        self.assertIn("docs/other.md", out)

    def test_file_on_a_redaction_line_of_the_list_is_owned(self):
        self.assertEqual(self.run_check("held by X1.2.", extra=["src/b.rs"], redacted=["src/b.rs"]), (0, "OK\n"))

    def test_file_on_no_line_is_refused_beside_a_redacted_one(self):
        code, out = self.run_check("held by X1.2.", extra=["src/b.rs", "src/c.rs"], redacted=["src/b.rs"])
        self.assertEqual(code, 1)
        self.assertIn("src/c.rs", out)
        self.assertNotIn("src/b.rs", out)

    def test_redaction_line_with_another_hash_does_not_own_the_file(self):
        code, out = self.run_check("held by X1.2.", extra=["src/b.rs"], redacted=["src/other.rs"])
        self.assertEqual(code, 1)
        self.assertIn("src/b.rs", out)

    def test_missing_files_you_own_is_refused(self):
        code, out = self.run_check("held by X1.2.", fyo=False)
        self.assertEqual(code, 1)
        self.assertIn("files_you_own.txt", out)

    def test_board_row_without_a_sha_is_refused(self):
        code, out = self.run_check("held by X1.2.", row_sha=False)
        self.assertEqual(code, 1)
        self.assertIn("commit SHA", out)


if __name__ == "__main__":
    unittest.main()
