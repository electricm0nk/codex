"""Selftest for scripts/check_doc_links.py: every relative link in docs/**/*.md resolves.

Each case builds a small git repo, so the check sees tracked files the way it does on the real tree.
"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

import check_doc_links as links  # noqa: E402

GOOD = """# Page

[sibling](other.md) [anchor](other.md#part) [dir](sub/) [up](../README.md)
[spaced](<sub/a b.md>) [titled](other.md "Title") [encoded](sub/a%20b.md)
![image](sub/pic.png)
[web](https://example.com/x.md) [mail](mailto:a@b.c) [here](#local)
[ref]: sub/a%20b.md
`[code](missing-in-inline-code.md)`

```
[fenced](missing-in-a-fence.md)
```
"""


def git(root, *args):
    subprocess.run(["git", "-C", str(root), *args], check=True, capture_output=True)


class CheckDocLinksTest(unittest.TestCase):
    def make(self, files):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        for rel, body in files.items():
            p = root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(body)
        git(root, "init", "-q")
        git(root, "add", ".")
        return root

    def base(self):
        return {
            "README.md": "root\n",
            "docs/a/other.md": "# Part\n",
            "docs/a/sub/a b.md": "x\n",
            "docs/a/sub/pic.png": "png\n",
        }

    def test_links_that_resolve_pass(self):
        root = self.make({**self.base(), "docs/a/page.md": GOOD, "docs/README.md": "[a](a/other.md)\n"})
        self.assertEqual(links.broken_links(root), [])

    def test_a_link_to_a_missing_file_is_reported_with_file_and_line(self):
        root = self.make({**self.base(), "docs/a/page.md": "ok\n\nsee [gone](../release/old/notes.md) here\n"})
        self.assertEqual(links.broken_links(root), [("docs/a/page.md", 3, "../release/old/notes.md")])

    def test_a_reference_definition_to_a_missing_file_is_reported(self):
        root = self.make({**self.base(), "docs/a/page.md": "[r]: missing.md\n"})
        self.assertEqual(links.broken_links(root), [("docs/a/page.md", 1, "missing.md")])

    def test_an_untracked_file_does_not_satisfy_a_link(self):
        root = self.make({**self.base(), "docs/a/page.md": "[u](untracked.md)\n"})
        (root / "docs/a/untracked.md").write_text("not in git\n")
        self.assertEqual(links.broken_links(root), [("docs/a/page.md", 1, "untracked.md")])

    def test_inline_code_that_wraps_onto_the_next_line_is_not_a_link(self):
        page = "a `grep \"['x'](release|stc)\" --\n  more` b\n\n[gone](missing.md)\n"
        root = self.make({**self.base(), "docs/a/page.md": page})
        self.assertEqual(links.broken_links(root), [("docs/a/page.md", 4, "missing.md")])

    def test_markdown_outside_docs_is_not_checked(self):
        root = self.make({**self.base(), "notes/page.md": "[gone](missing.md)\n"})
        self.assertEqual(links.broken_links(root), [])

    def test_cli_exit_code_follows_the_result(self):
        script = HERE.parent / "check_doc_links.py"
        good = self.make(self.base())
        bad = self.make({**self.base(), "docs/a/page.md": "[gone](missing.md)\n"})
        ok = subprocess.run([sys.executable, str(script), "--repo-root", str(good)], capture_output=True, text=True)
        self.assertEqual(ok.returncode, 0, ok.stderr)
        self.assertIn("0 broken", ok.stdout)
        fail = subprocess.run([sys.executable, str(script), "--repo-root", str(bad)], capture_output=True, text=True)
        self.assertEqual(fail.returncode, 1)
        self.assertIn("docs/a/page.md:1: missing.md", fail.stdout)


if __name__ == "__main__":
    unittest.main()
