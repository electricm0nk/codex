#!/usr/bin/env python3
"""Tests for scripts/files_you_own.py: a fixture repo, then three real producers named by past
`files-you-own-not-closed` incidents (each must list the file the incident named)."""
import os, subprocess, sys, tempfile, unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import files_you_own as F  # noqa: E402

FIXTURE = {
    "src/rules.rs": "pub fn pick_widget() {}\npub struct WidgetDto { pub id: u32 }\n",
    "src/caller.rs": "fn go() { pick_widget(); }\n",
    "src/producer.rs": "fn make() -> WidgetDto { WidgetDto { id: 1 } }\n",
    "src/main.rs": "mod rules;\ntauri::generate_handler![\n    other,\n    rules::pick_widget,\n];\n",
    "apps/desktop/src/boundary/widget.ts": "export type WidgetDto = { id: number };\n",
    "apps/desktop/scripts/ui-smoke/spec.json": '{"rows":[{"id":"x","target":"WidgetDto"}]}\n',
    "src/widget_test.rs": "fn t() { pick_widget(); }\n",
    "src/unrelated.rs": "fn nothing() {}\n",
}


def make_repo(root):
    subprocess.run(["git", "init", "-q", root], check=True)
    for rel, body in FIXTURE.items():
        p = Path(root, rel)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(body)
    subprocess.run(["git", "-C", root, "add", "."], check=True)


class Fixture(unittest.TestCase):
    def test_categories(self):
        with tempfile.TemporaryDirectory() as d:
            make_repo(d)
            got = F.closure(d, ["pick_widget", "WidgetDto"])
            self.assertIn("src/caller.rs", got["callers"])
            self.assertIn("src/main.rs", got["registrations"])
            self.assertIn("src/producer.rs", got["producers"])
            self.assertIn("apps/desktop/src/boundary/widget.ts", got["boundary"])
            self.assertIn("apps/desktop/scripts/ui-smoke/spec.json", got["ui-smoke"])
            self.assertIn("src/widget_test.rs", got["tests"])
            every = [f for v in got.values() for f in v]
            self.assertNotIn("src/unrelated.rs", every)
            self.assertEqual(len(every), len(set(every)), "a file lists in one category only")

    def test_existing_path_is_listed_first_even_when_its_own_text_never_names_it(self):
        with tempfile.TemporaryDirectory() as root:
            make_repo(root)
            Path(root, "docs").mkdir()
            Path(root, "docs/notes.md").write_text("no stem here\n")
            got = F.closure(root, ["docs/notes.md", "src/rules.rs"])
            self.assertEqual(got["named"], ["docs/notes.md", "src/rules.rs"])
            self.assertNotIn("src/rules.rs", got["callers"])

    def test_line_with_a_form_feed_or_a_byte_that_is_not_utf8_is_read_as_one_line(self):
        with tempfile.TemporaryDirectory() as root:
            make_repo(root)
            Path(root, "src/odd.rs").write_bytes(b"fn a() { pick_widget(); } // \x0c \x1c: tail \x9c\n")
            subprocess.run(["git", "-C", root, "add", "."], check=True)
            self.assertIn("src/odd.rs", F.closure(root, ["pick_widget"])["callers"])

    def test_unknown_symbol_fails(self):
        with tempfile.TemporaryDirectory() as d:
            make_repo(d)
            self.assertEqual(F.main(["--repo", d, "no_such_symbol_anywhere"]), 1)


class Redaction(unittest.TestCase):
    """A listed path that holds a guarded word is written redacted, and the count goes to stderr."""
    WORD = "zorblequix"  # invented word; its hash goes in a throwaway hash file

    def run_cli(self, d, hashes):
        import io, contextlib
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            rc = F.main(["--repo", d, "--hashes", hashes, "pick_widget"])
        return rc, out.getvalue(), err.getvalue()

    def test_path_with_a_guarded_word_is_redacted_and_counted(self):
        import hashlib
        with tempfile.TemporaryDirectory() as d, tempfile.TemporaryDirectory() as h:
            make_repo(d)
            bad = Path(d, f"src/{self.WORD}.rs")
            bad.write_text("fn x() { pick_widget(); }\n")
            subprocess.run(["git", "-C", d, "add", "."], check=True)
            hf = Path(h, "hashes.txt")
            hf.write_text(hashlib.sha256(self.WORD.encode()).hexdigest() + "\n")
            rc, out, err = self.run_cli(d, str(hf))
            self.assertEqual(rc, 0)
            self.assertNotIn(self.WORD, out + err)
            self.assertIn("<existing path redacted: holds a guarded word; sha256 ", out)
            self.assertIn("src/caller.rs", out)
            self.assertEqual(err.strip(), "1 listed lines redacted: hold a guarded word")

    def test_clean_listing_prints_no_redaction_count(self):
        import hashlib
        with tempfile.TemporaryDirectory() as d, tempfile.TemporaryDirectory() as h:
            make_repo(d)
            hf = Path(h, "hashes.txt")
            hf.write_text(hashlib.sha256(self.WORD.encode()).hexdigest() + "\n")
            rc, out, err = self.run_cli(d, str(hf))
            self.assertEqual(err, "")
            self.assertNotIn("redacted", out)


class RealIncidents(unittest.TestCase):
    """symbol -> the file its incident named (docs/retro/events, recurrence_key files-you-own-not-closed)."""
    CASES = [
        ("creation_choice_picks", "apps/desktop/src-tauri/src/abilities.rs"),  # E3.20, E3.28
        ("LAYOUT_DIRS", "apps/desktop/src/campaign/campaignHelpModel.ts"),     # E6.5
        ("BUILD_CHANNEL", "apps/desktop/src-tauri/src/update/seed.rs"),        # E5.1
        ("TraitsSection", "apps/desktop/scripts/ui-smoke/spec.json"),          # E3.3
    ]

    def test_incident_files_are_listed(self):
        for sym, named in self.CASES:
            with self.subTest(sym=sym):
                got = F.closure(str(REPO), [sym])
                self.assertIn(named, [f for v in got.values() for f in v])


if __name__ == "__main__":
    unittest.main()
