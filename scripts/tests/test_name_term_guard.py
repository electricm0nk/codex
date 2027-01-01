"""Selftest for scripts/name_term_guard.py.

The guard holds SHA-256 hashes of guarded words, never the words. This test
uses invented words and writes their hashes into a temp hash file, so it holds
no guarded word and no real hash. A token-shaped string is built at run time
so this file holds none.
"""

import hashlib
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRIPT = HERE.parent / "name_term_guard.py"
sys.path.insert(0, str(HERE.parent))

import name_term_guard as guard  # noqa: E402

WORD = "zorblequix"            # invented single word
PAIR = ("quandle", "fipsy")     # invented two-word term, hashed written together
TOKEN = "gh" + "p_" + "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6Q7r8"


def sha(word):
    return hashlib.sha256(word.encode()).hexdigest()


HASHES = {sha(WORD), sha("".join(PAIR))}


class Words(unittest.TestCase):
    def test_splits_camel_snake_kebab_and_lowercases(self):
        self.assertEqual(
            guard.words("fooBar baz_qux-Quux HTTPServer x2y"),
            ["foo", "bar", "baz", "qux", "quux", "http", "server", "x", "y"],
        )

    def test_candidates_are_words_and_adjacent_pairs(self):
        self.assertEqual(guard.candidates(["a", "b", "c"]), ["a", "b", "c", "ab", "bc"])


class ScanText(unittest.TestCase):
    def hits(self, text):
        return guard.scan_text(text, HASHES)

    def test_single_word_in_any_case_and_inside_identifiers(self):
        for text in (WORD, WORD.upper(), f"let {WORD}_level = 1;", f"fn load{WORD.capitalize()}()"):
            self.assertEqual(len(self.hits(text)), 1, text)

    def test_pair_written_together_spaced_camel_snake_and_kebab(self):
        a, b = PAIR
        for text in (a + b, f"{a} {b}", a + b.capitalize(), f"{a}_{b}", f"{a}-{b}", (a + b).upper()):
            self.assertEqual(len(self.hits(text)), 1, text)

    def test_clean_text_and_partial_words_do_not_hit(self):
        for text in ("plain words only", WORD + "s", "pre" + WORD, PAIR[0], f"{PAIR[1]} {PAIR[0]}"):
            self.assertEqual(self.hits(text), [], text)

    def test_reports_line_numbers_and_never_the_word(self):
        hits = self.hits(f"clean\nclean\nx {WORD}\n")
        self.assertEqual([line for line, _ in hits], [3])
        self.assertNotIn(WORD, repr(hits))


class Diff(unittest.TestCase):
    def test_only_added_lines_and_messages_are_scanned(self):
        diff = (
            "commit 0123\n"
            "Author: someone\n"
            "\n"
            "    message line\n"
            "\n"
            f"diff --git a/{WORD}.txt b/x.txt\n"
            f"--- a/{WORD}.txt\n"
            "+++ b/x.txt\n"
            "@@ -1,2 +1,2 @@\n"
            f" context {WORD}\n"
            f"-removed {WORD}\n"
            "+added clean\n"
        )
        self.assertEqual(guard.diff_lines_to_scan(diff), [(4, "    message line"), (12, "added clean")])
        diff2 = diff + f"+added {WORD}\n\ncommit 4567\n\n    msg {WORD}\n"
        self.assertEqual([n for n, _ in guard.scan_diff(diff2, HASHES)], [13, 17])


class AllowedPath(unittest.TestCase):
    def diff(self, path):
        return f"diff --git a/{path} b/{path}\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1 @@\n+row {WORD}\n"

    def test_the_one_allowed_path_is_skipped_and_the_same_word_elsewhere_fails(self):
        allowed = "data/x/some_record.json"
        guard.ALLOWED_PATH_HASHES = guard.ALLOWED_PATH_HASHES | {sha(allowed)}
        self.addCleanup(setattr, guard, "ALLOWED_PATH_HASHES", guard.ALLOWED_PATH_HASHES - {sha(allowed)})
        self.assertEqual(guard.scan_diff(self.diff(allowed), HASHES), [])
        self.assertEqual(len(guard.scan_diff(self.diff(allowed + ".bak"), HASHES)), 1)
        self.assertEqual(len(guard.scan_diff(self.diff("data/other/" + allowed.split("/")[-1]), HASHES)), 1)
        # an allowed file does not hide the next file in the same diff
        self.assertEqual(len(guard.scan_diff(self.diff(allowed) + self.diff("src/x.rs"), HASHES)), 1)

    def test_the_allowed_hunk_ends_at_the_next_commit_header_of_a_log_stream(self):
        allowed = "data/x/some_record.json"
        guard.ALLOWED_PATH_HASHES = guard.ALLOWED_PATH_HASHES | {sha(allowed)}
        self.addCleanup(setattr, guard, "ALLOWED_PATH_HASHES", guard.ALLOWED_PATH_HASHES - {sha(allowed)})
        stream = ("commit aaaa\nAuthor: A <a@b.c>\nDate: now\n\n    first\n\n" + self.diff(allowed)
                  + f"commit bbbb\nAuthor: A <a@b.c>\nDate: now\n\n    message {WORD}\n\n")
        self.assertEqual(len(guard.scan_diff(stream, HASHES)), 1)
        self.assertEqual(guard.scan_diff(stream.split("commit bbbb")[0], HASHES), [])


class AllowedPathFile(unittest.TestCase):
    """The operator ruling of 2026-12-26: exact files of the parked system data, by path hash, read from a file."""

    def diff(self, path):
        return f"diff --git a/{path} b/{path}\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1 @@\n+row {WORD}\n"

    def test_the_hash_file_is_read_and_a_bad_line_is_an_error(self):
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / "allowed.txt"
            f.write_text(f"# ruling\n{sha('data/pcgen-systems/x/a.json')}\n\n")
            self.assertEqual(guard.load_allowed_paths(f), {sha("data/pcgen-systems/x/a.json")})
            f.write_text("data/pcgen-systems/x/a.json\n")
            with self.assertRaises(ValueError):
                guard.load_allowed_paths(f)
            self.assertEqual(guard.load_allowed_paths(Path(d) / "missing.txt"), set())

    def test_an_allowed_system_file_passes_and_the_same_word_in_any_other_system_path_fails(self):
        allowed = "data/pcgen-systems/35e/corpus/35e_x/ability/one.json"
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / "allowed.txt"
            f.write_text(f"# ruling\n{sha(allowed)}\n")
            old = guard.ALLOWED_PATH_HASHES
            guard.ALLOWED_PATH_HASHES = old | guard.load_allowed_paths(f)
            self.addCleanup(setattr, guard, "ALLOWED_PATH_HASHES", old)
        self.assertEqual(guard.scan_diff(self.diff(allowed), HASHES), [])
        for other in ("data/pcgen-systems/35e/corpus/35e_x/ability/two.json",
                      "data/pcgen-systems/35e/corpus/35e_x/feat_generic/one.json",
                      "data/pcgen-systems/3e/corpus/3e_x/ability/one.json",
                      "data/pcgen-systems/35e/corpus/35e_x/ability/one.json.bak"):
            self.assertEqual(len(guard.scan_diff(self.diff(other), HASHES)), 1, other)

    def test_the_repo_list_names_only_exact_tracked_system_files(self):
        listed = guard.load_allowed_paths(HERE.parent / "name_term_allowed_path_hashes.txt")
        self.assertTrue(listed)
        self.assertTrue(listed <= guard.ALLOWED_PATH_HASHES)
        tracked = subprocess.run(["git", "ls-files", "data/pcgen-systems"], cwd=HERE.parent.parent,
                                 capture_output=True, text=True, check=True).stdout.splitlines()
        by_hash = {sha(p): p for p in tracked}
        self.assertEqual(listed - set(by_hash), set(), "a listed hash is not a tracked file under data/pcgen-systems")
        some = by_hash[sorted(listed)[0]]
        self.assertEqual(guard.scan_diff(self.diff(some), HASHES), [])
        self.assertEqual(len(guard.scan_diff(self.diff(some + "x"), HASHES)), 1)


class TokenShapes(unittest.TestCase):
    def test_token_shapes_hit_without_echoing_the_token(self):
        for prefix in ("ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"):
            tok = prefix + TOKEN[4:]
            hits = guard.token_shapes(f"x\nkey={tok}\n")
            self.assertEqual([n for n, _ in hits], [2], prefix)
            self.assertNotIn(tok, repr(hits))

    def test_pattern_text_alone_does_not_hit(self):
        self.assertEqual(guard.token_shapes("fail on gh[pousr]_ or github_pat_ shapes"), [])


class Cli(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.hashes = self.root / "hashes.txt"
        self.hashes.write_text("# comment\n\n" + "\n".join(sorted(HASHES)) + "\n")

    def tearDown(self):
        self.tmp.cleanup()

    def run_guard(self, *args, stdin=None):
        return subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(self.root), "--hashes", str(self.hashes), *args],
            input=stdin, capture_output=True, text=True,
        )

    def test_missing_folders_are_skipped_and_pass(self):
        r = self.run_guard("docs/packs", "crates/codex-pack")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("0 of 2 folders present", r.stdout)

    def test_planted_file_fails_and_output_holds_no_word(self):
        (self.root / "docs/packs").mkdir(parents=True)
        (self.root / "docs/packs/ok.md").write_text("clean text\n")
        (self.root / "docs/packs/bad.md").write_text(f"line one\nthe {WORD} rule\n")
        r = self.run_guard("docs/packs", "crates/codex-pack")
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertIn("docs/packs/bad.md:2", r.stdout)
        self.assertIn("1 of 2 folders present", r.stdout)
        self.assertNotIn(WORD, r.stdout + r.stderr)

    def test_guarded_word_in_a_file_name_fails(self):
        (self.root / "docs/packs").mkdir(parents=True)
        (self.root / f"docs/packs/{WORD}.md").write_text("clean\n")
        r = self.run_guard("docs/packs")
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertNotIn(WORD, r.stdout + r.stderr)

    def test_clean_folder_passes(self):
        (self.root / "docs/packs").mkdir(parents=True)
        (self.root / "docs/packs/ok.md").write_text("clean text\n")
        r = self.run_guard("docs/packs")
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("1 files scanned", r.stdout)

    def test_scan_stdin_with_token_shapes(self):
        r = self.run_guard("--scan-stdin", "--token-shapes", stdin=f"+clean\n+key {TOKEN}\n")
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("token shape at stdin:2", r.stdout)
        self.assertNotIn(TOKEN, r.stdout + r.stderr)
        r = self.run_guard("--scan-stdin", stdin=f"+key {TOKEN}\n")
        self.assertEqual(r.returncode, 0, r.stdout)
        r = self.run_guard("--scan-stdin", stdin=f"+the {WORD}\n")
        self.assertEqual(r.returncode, 1, r.stdout)

    def test_plain_text_on_stdin_without_plain_is_refused_and_with_plain_is_scanned(self):
        text = f"clean line\nthe {WORD} rule\n"
        r = self.run_guard("--scan-stdin", stdin=text)
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
        self.assertIn("--plain", r.stderr)
        r = self.run_guard("--scan-stdin", "--plain", stdin=text)
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("stdin:2", r.stdout)
        self.assertNotIn(WORD, r.stdout + r.stderr)
        r = self.run_guard("--scan-stdin", "--plain", stdin="clean\n")
        self.assertEqual(r.returncode, 0, r.stdout)

    def test_empty_stdin_and_diff_text_need_no_plain_flag(self):
        self.assertEqual(self.run_guard("--scan-stdin", stdin="").returncode, 0)
        self.assertEqual(self.run_guard("--scan-stdin", stdin="+clean\n").returncode, 0)

    def test_plain_without_scan_stdin_is_a_usage_error(self):
        self.assertEqual(self.run_guard("--plain").returncode, 2)

    def test_empty_hash_file_is_an_error(self):
        self.hashes.write_text("# nothing\n")
        r = self.run_guard("docs/packs")
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)


class SeededList(unittest.TestCase):
    def test_repo_hash_list_is_eight_sha256_lines(self):
        lines = [l for l in (HERE.parent / "name_term_hashes.txt").read_text().splitlines()
                 if l.strip() and not l.startswith("#")]
        self.assertEqual(len(lines), 8)
        for line in lines:
            self.assertRegex(line, r"^[0-9a-f]{64}$")


if __name__ == "__main__":
    unittest.main()
