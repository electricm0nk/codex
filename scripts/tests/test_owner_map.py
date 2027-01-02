"""The owner map (scripts/owner_map.py, scripts/owner-map.toml): which part each tracked file belongs to.

    python3 -m unittest -v scripts/tests/test_owner_map.py

The rules run on a small git repo in a temp dir, with one fault or foreign change planted per case; the last class reads the real repo.
"""
import io, os, subprocess, sys, tempfile, unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest import mock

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


class TempRepo(unittest.TestCase):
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


class Planted(TempRepo):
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


class WriteScope(TempRepo):
    """`check`: what a session changed since the base, held against the parts it names."""
    EVENTS = "docs/retro/events/"

    def setUp(self):
        super().setUp()
        env = {k: v for k, v in os.environ.items() if k not in ("RETRO_ACTOR", "PR_BODY")}
        patcher = mock.patch.dict(os.environ, env, clear=True)
        patcher.start()
        self.addCleanup(patcher.stop)
        self.tree([self.EVENTS + "other.jsonl", "scripts/owner-map.toml"], MAP)
        self.commit()
        self.git("branch", "base")

    def git(self, *args):
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *args], cwd=self.repo,
                       check=True, capture_output=True)

    def commit(self):
        self.git("commit", "-qm", "x")

    def write(self, *files, text="changed"):
        for f in files:
            (self.repo / f).parent.mkdir(parents=True, exist_ok=True)
            (self.repo / f).write_text(text)

    def check(self, *parts, base="base", more=()):
        return self.run_cli("check", *(a for p in parts for a in ("--part", p)), "--base", base, *more)

    def pr(self, body):
        with mock.patch.dict(os.environ, PR_BODY=body):
            return self.run_cli("check", "--pr-body", "--base", "base")

    def test_a_committed_an_uncommitted_and_an_untracked_foreign_file_are_each_named_with_their_owner(self):
        self.write("src/sp_x.rs", "src/lib.rs")
        self.git("commit", "-qam", "x")
        self.write("README.md", "data/one/new.json")
        code, out = self.check("space")
        self.assertEqual(code, 1, out)
        self.assertEqual(out.splitlines(), ["README.md belongs to shell, outside space",
                                            "data/one/new.json belongs to book:one, outside space",
                                            "src/lib.rs belongs to engine, outside space"])

    def test_the_same_changes_inside_the_parts_pass(self):
        self.write("src/sp_x.rs", "src/lib.rs")
        self.git("commit", "-qam", "x")
        self.write("README.md", "data/one/new.json")
        for parts in (("space", "engine", "shell", "book:one"), ("space,engine, shell", "book:one")):
            self.assertEqual(self.check(*parts), (0, "ok: 4 changed files inside " + ", ".join(
                ["space", "engine", "shell", "book:one"]) + "\n"))

    def test_a_rename_out_of_a_foreign_part_fails(self):
        self.git("mv", "data/one/a.json", "src/sp_a.rs")
        self.commit()
        self.assertEqual(self.check("space"), (1, "data/one/a.json belongs to book:one, outside space\n"))

    def test_a_new_file_no_rule_places_is_outside_every_part(self):
        self.write("new_folder/x.rs")
        self.assertEqual(self.check("space"), (1, "new_folder/x.rs belongs to NO RULE, outside space\n"))

    def test_the_sessions_own_package_folder_passes_and_another_does_not(self):
        self.write("docs/stc/stc-07-mine/a.md", "docs/stc/stc-08-other/a.md", "docs/stc/stc-07-mine-too/a.md")
        for folder in ("docs/stc/stc-07-mine", "docs/stc/stc-07-mine/"):
            code, out = self.check("space", more=("--package", folder))
            self.assertEqual(code, 1)
            self.assertEqual([l.split()[0] for l in out.splitlines()],
                             ["docs/stc/stc-07-mine-too/a.md", "docs/stc/stc-08-other/a.md"])
        for bad in ("docs/stc", "docs/stc/", "docs", "src", "docs/stc/stc-07-mine/../stc-08-other", "docs/stc/.."):
            self.assertEqual(self.check("space", more=("--package", bad))[0], 2, bad)

    def test_the_sessions_own_event_file_passes_and_another_actors_does_not(self):
        self.write(self.EVENTS + "mine.jsonl")
        self.assertEqual(self.check("space")[0], 0, "a file the session started")
        self.write(self.EVENTS + "other.jsonl", self.EVENTS + "deep/x.jsonl", self.EVENTS + "x.py")
        code, out = self.check("space")
        self.assertEqual((code, [l.split()[0] for l in out.splitlines()]),
                         (1, [self.EVENTS + f for f in ("deep/x.jsonl", "other.jsonl", "x.py")]))
        with mock.patch.dict(os.environ, RETRO_ACTOR="Other"):
            self.assertNotIn("other.jsonl", self.check("space")[1], "the file this actor already had at the base")

    def test_a_session_cannot_widen_its_part_in_its_own_map(self):
        self.write("src/lib.rs")
        self.write("scripts/owner-map.toml", text=MAP.replace('"src/sp_*.rs"', '"src/**", "scripts/**"'))
        code, out = self.check("space")
        self.assertEqual(code, 1)
        self.assertIn("src/lib.rs belongs to engine", out)
        self.assertIn("scripts/owner-map.toml belongs to NO RULE", out)

    def test_a_base_with_no_map_reads_the_tree_and_says_so(self):
        self.git("rm", "-q", "--cached", "scripts/owner-map.toml")
        self.commit()
        self.git("branch", "old")
        self.write("src/sp_x.rs", "scripts/owner-map.toml", text=MAP.replace("src/sp_", "scripts/owner-map.toml\", \"src/sp_"))
        code, out = self.check("space", base="old")
        self.assertEqual(code, 0, out)
        self.assertIn("old has no scripts/owner-map.toml; the map is read from the working tree", out)

    def test_bad_input_is_exit_2(self):
        for parts, base in ((("spcae",), "base"), (("space", "book"), "base"), (("",), "base"), (("space",), "nowhere")):
            code, out = self.check(*parts, base=base)
            self.assertEqual(code, 2, (parts, base))
            self.assertTrue(out.strip(), (parts, base))
        self.assertIn("book:{book}", self.check("spcae")[1], "the message lists the parts")

    def test_the_pull_request_body_names_the_parts_and_the_package(self):
        self.write("src/sp_x.rs", "docs/stc/stc-07-mine/a.md")
        self.assertEqual(self.pr("Text.\r\n\r\nWrite-scope: space docs/stc/stc-07-mine\r\nMore.\r\n")[0], 0)
        self.assertEqual(self.pr("Write-scope: shell, space, docs/stc/stc-07-mine/")[0], 0)
        self.assertEqual(self.pr("Write-scope: space")[0], 1, "the package is not named")
        self.assertEqual(self.pr("Write-scope: shell docs/stc/stc-07-mine")[0], 1)

    def test_a_pull_request_body_without_one_usable_line_fails_and_says_what_to_add(self):
        for body in ("", "Text only.", "The Write-scope: space line is missing", "Write-scope:", "Write-scope: lead",
                     "Write-scope: <parts>", "Write-scope: space\nWrite-scope: lead two lines", "Write-scope:\nspace",
                     "Write-scope: docs/stc/stc-07-mine", "Write-scope: leader of all"):
            code, out = self.pr(body)
            self.assertEqual(code, 2, body)
            self.assertIn("Write-scope: lead <reason>", out, body)

    def test_a_lead_pull_request_with_a_reason_passes_with_foreign_files(self):
        self.write("src/lib.rs", "new_folder/x.rs")
        self.assertEqual(self.pr("Write-scope: lead joins the book branches")[0], 0)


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
