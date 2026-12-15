#!/usr/bin/env python3
"""Tests for scripts/brief_check.py: the path check and the bare-figure check on a fake git tree.

    python3 -m unittest -v scripts/tests/test_brief_check.py

Every case runs in a temp dir holding its own `git init`; nothing here starts gh, cargo or a network call.
"""
import io, json, os, subprocess, sys, tempfile, unittest
from contextlib import redirect_stdout
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "brief_check.py"
sys.path.insert(0, str(SCRIPT.parent))
import brief_check as bc  # noqa: E402

TREE = {
    "scripts/tool.py": "print(1)\n",
    "docs/notes/pkg/notes.md": "x\n",
    "docs/notes/pkg/artifacts/a.md": "x\n",
    "src/lib.rs": "\n",
}


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        for rel, body in TREE.items():
            p = self.root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(body)
        subprocess.run(["git", "-C", str(self.root), "add", "."], check=True)
        self.cwd = os.getcwd()
        os.chdir(self.root)

    def tearDown(self):
        os.chdir(self.cwd)
        self.tmp.cleanup()

    def check(self, text, name="docs/notes/pkg/brief.md"):
        p = self.root / name
        p.write_text(text)
        return bc.check_text(text, self.root, p.parent)

    def kinds(self, text):
        return [(f["line"], f["kind"], f["text"]) for f in self.check(text)]


class PathCheck(Base):
    def test_missing_path_is_reported_with_its_line(self):
        found = self.kinds("intro\n\nEdit `scripts/nope.py` and scripts/tool.py.\n")
        self.assertEqual(found, [(3, "missing-path", "scripts/nope.py")])

    def test_existing_file_dir_and_doc_relative_paths_pass(self):
        self.assertEqual(self.kinds("See `docs/notes/pkg/` and artifacts/a.md and src/lib.rs:12.\n"), [])

    def test_new_marker_and_create_heading_exempt(self):
        text = ("Add new: `scripts/made.py`.\n\n## Files to create\n\n- `scripts/also_made.py`\n\n"
                "## Other\n\n- `scripts/gone.py`\n")
        self.assertEqual(self.kinds(text), [(9, "missing-path", "scripts/gone.py")])

    def test_absent_on_purpose_ignored_and_grep_patterns_exempt(self):
        (self.root / ".gitignore").write_text("node_modules/\n")
        text = ("`test ! -e scripts/old.py`; the removed `scripts/gone.py`; `scripts/del.py` (deleted);\n"
                "`scripts/made.py` *new*; `docs/notes/pkg/part-e0-f3-...`; a stray `scripts/stray.py`; `ls src/node_modules/pkg/index.js`; `grep -v '^scripts/pattern.py'`\n")
        self.assertEqual(self.kinds(text), [])

    def test_globs_placeholders_urls_and_refs_exempt(self):
        text = ("`scripts/*.py`, `docs/notes/area-N-x/a.md`, `docs/<pkg>/a.md`, `$ROOT/src/x.rs`, "
                "https://example.org/src/x.rs, origin/develop, and/or, `scripts/tool.py::Case`\n")
        self.assertEqual(self.kinds(text), [])


class FigureCheck(Base):
    def test_bare_count_and_percent_flagged(self):
        found = self.kinds("The suite holds 377 tests.\n\nCoverage is 86.6 % and 1,675 files moved.\n")
        self.assertEqual([(l, k) for l, k, _ in found], [(1, "bare-figure"), (3, "bare-figure"), (3, "bare-figure")])
        self.assertIn("377 tests", found[0][2])

    def test_command_in_paragraph_or_following_fence_passes(self):
        self.assertEqual(self.kinds("It holds 377 tests\n(`git ls-files tests | awk 'END{print NR}'`).\n"), [])
        self.assertEqual(self.kinds("It holds 377 tests:\n```\ngit ls-files | wc -l\n```\n"), [])

    def test_named_command_alias_counts_as_command(self):
        self.assertEqual(self.kinds("Population: 659 rows (`OWN`, row `E4.13a`).\n"), [])

    def test_estimate_markers_pass(self):
        self.assertEqual(self.kinds("about 377 tests\n\n~40 files\n\nan estimate: 74 classes\n"), [])

    def test_non_derived_numbers_pass(self):
        text = "\n\n".join([
            "On 2026-12-15 at 10:30 we shipped 0.47.180 and v1.2.",
            "PR #448 and issue 12 and CODEX-53 and card E4.13 and TKT-47 per §7.16.",
            "Step 3 of the run; stage 4; rule 9; exit 2; port 8080; commit 1d418a5b46.",
            "Steps 2 and 3 happen first; steps 1–9 happen inside.",
            "Run with `--commits 300` or --commits 300, at most 5 retries, up to 16 agents, every 30 minutes.",
            "Opus 5.5 and Sonnet 5.5 do the work.",
            "Inside code: `377 tests` stays quiet.",
            "```\n377 tests\n```",
            "# Heading with 12 items",
        ])
        self.assertEqual(self.kinds(text), [])

    def test_ratio_is_a_figure(self):
        self.assertEqual([k for _, k, _ in self.kinds("It reaches 214 of 1,404 rows.\n")], ["bare-figure"])


class Cli(Base):
    def run_cli(self, *args, stdin=None):
        return subprocess.run([sys.executable, str(SCRIPT), *args], input=stdin, capture_output=True,
                              text=True, cwd=self.root)

    def test_exit_codes_and_output_shape(self):
        (self.root / "clean.md").write_text("Nothing countable here.\n")
        (self.root / "dirty.md").write_text("Edit `scripts/nope.py`.\n")
        clean = self.run_cli("clean.md")
        self.assertEqual(clean.returncode, 0, clean.stdout + clean.stderr)
        dirty = self.run_cli("dirty.md")
        self.assertEqual(dirty.returncode, 1)
        lines = dirty.stdout.splitlines()
        self.assertEqual(lines[0], "dirty.md:1: missing-path: scripts/nope.py")
        self.assertTrue(any(l.startswith("brief_check: 1 finding") for l in lines))
        self.assertTrue(any(l.startswith("cannot see:") for l in lines))
        self.assertEqual(self.run_cli("no_such_file.md").returncode, 2)

    def test_stdin_and_json(self):
        r = self.run_cli("-", "--json", stdin="It holds 377 tests.\n")
        self.assertEqual(r.returncode, 1)
        doc = json.loads(r.stdout)
        self.assertEqual(doc["findings"][0]["kind"], "bare-figure")
        self.assertEqual(doc["findings"][0]["file"], "-")
        self.assertIn("cannot_see", doc)

    def test_bad_utf8_is_bad_input(self):
        (self.root / "bin.md").write_bytes(b"\xff\xfe\x00bad")
        self.assertEqual(self.run_cli("bin.md").returncode, 2)


if __name__ == "__main__":
    unittest.main()
