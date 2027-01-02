"""The owner map (scripts/owner_map.py, scripts/owner-map.toml): which part each tracked file belongs to.

    python3 -m unittest -v scripts/tests/test_owner_map.py

The rules run on a small git repo in a temp dir, with one fault planted per case; the last class reads the real repo.
"""
import io, subprocess, sys, tempfile, unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import owner_map as om  # noqa: E402

MAP = """
[[part]]
name = "book:{book}"
kind = "part"
owns = ["data/{book}/**"]
[[part]]
name = "space"
kind = "part"
owns = ["src/sp_*.rs", "src/w?rd/**"]
[[part]]
name = "shell"
kind = "shared"
handling = "one-owner"
owns = ["Cargo.toml", "*.md"]
[[part]]
name = "engine"
kind = "part"
catch_all = ["src/**"]
"""
FILES = ["Cargo.toml", "README.md", "data/one/a.json", "data/two/deep/b.json", "src/lib.rs", "src/a/b.rs",
         "src/sp_x.rs", "src/word/c.rs"]


class Planted(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name)
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        self.tree(FILES, MAP)

    def tree(self, files, text):
        for f in [*files, "scripts/owner-map.toml"]:
            (self.repo / f).parent.mkdir(parents=True, exist_ok=True)
            (self.repo / f).write_text("x")
        (self.repo / "scripts/owner-map.toml").write_text(text)
        subprocess.run(["git", "add", "--", *files], cwd=self.repo, check=True)

    def run_cli(self, *argv, broad=("Cargo.toml",)):
        out = io.StringIO()
        with redirect_stdout(out), redirect_stderr(out):
            code = om.main(argv, repo=self.repo, broad=broad)
        return code, out.getvalue()

    def test_validate_passes_on_a_tree_where_every_file_has_a_part(self):
        code, out = self.run_cli("validate")
        self.assertEqual(code, 0, out)

    def test_validate_fails_on_a_tracked_file_with_no_rule(self):
        self.tree(["new_folder/x.rs"], MAP)
        code, out = self.run_cli("validate")
        self.assertEqual(code, 1)
        self.assertIn("no rule places new_folder/x.rs", out)

    def test_validate_fails_on_a_glob_that_matches_no_file(self):
        self.tree([], MAP.replace('"*.md"', '"*.md", "moved/**"'))
        code, out = self.run_cli("validate")
        self.assertEqual(code, 1)
        self.assertIn("shell: moved/** places no file", out)

    def test_validate_fails_on_a_glob_whose_files_an_earlier_rule_takes(self):
        self.tree([], MAP.replace('catch_all = ["src/**"]', 'catch_all = ["src/**"]\nowns = ["src/word/c.rs"]'))
        code, out = self.run_cli("validate")
        self.assertEqual(code, 1)
        self.assertIn("engine: src/word/c.rs places no file", out)

    def test_validate_fails_on_a_widely_read_file_in_a_part_without_a_written_exception(self):
        broad = ("Cargo.toml", "src/lib.rs")
        code, out = self.run_cli("validate", broad=broad)
        self.assertEqual(code, 1)
        self.assertIn("src/lib.rs is read by most tests but sits in the part engine", out)
        self.tree([], MAP + '[broad_exceptions]\n"src/lib.rs" = " "\n')
        self.assertEqual(self.run_cli("validate", broad=broad)[0], 1, "an empty reason is no exception")
        self.tree([], MAP + '[broad_exceptions]\n"src/lib.rs" = "moves with the engine"\n')
        self.assertEqual(self.run_cli("validate", broad=broad), (0, "ok: 8 files, 6 rules\n"))

    def test_validate_fails_on_an_exception_nothing_needs(self):
        self.tree([], MAP + '[broad_exceptions]\n"Cargo.toml" = "stale"\n')
        code, out = self.run_cli("validate")
        self.assertEqual(code, 1)
        self.assertIn("exception for Cargo.toml is not needed", out)

    def test_a_map_with_a_wrong_field_is_bad_input(self):
        for bad in (MAP.replace('kind = "shared"', 'kind = "common"'), MAP.replace('handling = "one-owner"\n', ""),
                    MAP.replace("owns", "own"), "[[part]\n", ""):
            self.tree([], bad)
            self.assertEqual(self.run_cli("validate")[0], 2, bad)

    def test_count_adds_up_to_the_tracked_files_and_groups_the_named_segment(self):
        self.tree(["new_folder/x.rs"], MAP)
        code, out = self.run_cli("count")
        self.assertEqual(code, 0)
        rows = [line.split(None, 1) for line in out.splitlines()]
        self.assertEqual(rows[-1], ["9", "total"])
        self.assertEqual(sum(int(n) for n, _ in rows[:-1]), 9)
        self.assertIn(["2", "book:{book} (part, 2 parts)"], rows)
        self.assertIn(["1", "NO RULE"], rows)

    def test_place_names_the_owner_and_marks_a_catch_all(self):
        code, out = self.run_cli("place", "data/three/new.json", "src/new.rs", "src/word/c.rs", "nowhere/x")
        self.assertEqual(code, 0)
        self.assertEqual(out.splitlines(), ["book:three\tdata/three/new.json", "engine\tsrc/new.rs\tcatch-all src/**",
                                            "space\tsrc/word/c.rs", "NO RULE\tnowhere/x"])

    def test_catch_all_lists_only_the_files_no_part_claims(self):
        code, out = self.run_cli("catch-all")
        self.assertEqual(code, 0)
        self.assertEqual(out.splitlines(), ["engine\tsrc/a/b.rs\tcatch-all src/**", "engine\tsrc/lib.rs\tcatch-all src/**"])


class Globs(unittest.TestCase):
    def test_what_each_wildcard_spans(self):
        for glob, path, hit in (("a/*", "a/b", True), ("a/*", "a/b/c", False), ("a/**", "a/b/c", True),
                                ("a/**/x*", "a/x1", True), ("a/**/x*", "a/b/c/x1", True), ("a/**/x*", "a/bx1", False),
                                ("c?t", "cat", True), ("c?t", "ct", False), ("a?b", "a/b", False),
                                ("a/{n}/**", "a/b/c", True), ("a/{n}/**", "a/b", False), ("a.b", "axb", False)):
            self.assertEqual(bool(om.compile_glob(glob).match(path)), hit, (glob, path))


class RealTree(unittest.TestCase):
    def test_the_map_places_every_tracked_file(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = om.main(["validate"])
        self.assertEqual(code, 0, out.getvalue())


if __name__ == "__main__":
    unittest.main()
