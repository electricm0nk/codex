"""The test picker (scripts/affected_tests.py): from changed files to the commands that run the tests reading them.

    python3 -m unittest -v scripts/tests/test_affected_tests.py

Every rule runs on a small fake tree built in a temp dir; only the last class reads the real repo. The picker only
prints commands, so no test here can start cargo or npm; `Popen` is replaced anyway to prove it.
"""
import io, json, subprocess, sys, tempfile, unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import affected_tests as at  # noqa: E402

TEST = "#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n"
TREE = {
    "Cargo.toml": '[workspace]\nmembers = ["crates/*"]\n\n[package]\nname = "core"\n',
    "Cargo.lock": "",
    "src/lib.rs": "pub mod a;\npub mod lone;\n",
    "src/a/mod.rs": "pub mod b;\npub mod c;\n",
    "src/a/b.rs": "pub fn thing() {}\n" + TEST,
    "src/a/c.rs": "use crate::a::b::thing;\n" + TEST,
    "src/a/d.rs": "use super::b;\nfn f() { b::thing() }\n" + TEST,
    "src/a/deep/mod.rs": "pub mod leaf;\npub fn run() {}\n",
    "src/a/deep/leaf.rs": "pub fn l() {}\n",
    "tests/facade.rs": "use core::a::deep;\n#[test]\nfn f() { deep::run() }\n",
    "src/lone.rs": "pub fn nobody_names_me() {}\n",
    "src/bin/tool.rs": "fn main() {}\n" + TEST,
    "tests/fam/main.rs": "mod m;\n",
    "tests/fam/m.rs": "use core::a::b;\n#[test]\nfn x() { b::thing() }\n",
    "tests/solo.rs": '#[test]\nfn y() { std::fs::read("data/rules/x.json").unwrap(); }\n',
    "tests/slowpoke.rs": 'use core::a::b;\n#[test]\n#[ignore = "slow"]\nfn heavy() {}\n',
    "crates/dep/Cargo.toml": '[package]\nname = "dep-crate"\n\n[dependencies]\ncore = { path = "../.." }\n',
    "crates/dep/src/lib.rs": "pub fn d() {}\n",
    "crates/dep/tests/uses.rs": "use core::a::b::thing;\n#[test]\nfn z() { thing() }\n",
    "apps/desktop/src-tauri/Cargo.toml": '[workspace]\n\n[package]\nname = "codex-desktop"\n\n'
                                         '[dependencies]\ncore = { path = "../../.." }\n',
    "apps/desktop/src-tauri/src/main.rs": "mod print;\nmod other;\nfn main() {}\n#[test]\nfn r() { print::p() }\n",
    "apps/desktop/src-tauri/src/print/mod.rs": "pub fn p() {}\n" + TEST,
    "apps/desktop/src-tauri/src/other.rs": "fn o() { crate::print::p() }\n" + TEST,
    "apps/desktop/src/x.ts": "export const x = 1;\n",
    "apps/desktop/src/x.test.ts": "import { x } from './x';\n",
    "apps/desktop/src/deep/y.test.ts": "import { x } from '../x';\n",
    "apps/desktop/src/z.ts": "export const z = 2;\n",
    "scripts/tool.py": "print(1)\n",
    "scripts/tests/test_tool.py": "import unittest\nimport tool\nclass T(unittest.TestCase):\n    def test_a(self): pass\n",
    "scripts/tests/test_other.py": "import unittest\n# reads scripts/tool.py too\nclass T(unittest.TestCase):\n"
                                   "    def test_b(self): pass\n",
    "scripts/verify.sh": 'run_tool_check() {\n    python3 scripts/tool.py data/rules/x.json\n}\n'
                         'run_slow() {\n    python3 scripts/slow_tier.py run\n}\n'
                         'case "$stage" in\n    tool-check) run_tool_check ;;\n    slow) run_slow ;;\nesac\n',
    "scripts/slow-tier.tsv": "workspace\tsuite\ttest\tseconds\n"
                             "root\ttests/slowpoke.rs [slowpoke]\theavy\t90\n",
    "docs/readme.md": "nothing reads this\n",
    "docs/contract.json": "{}\n",
    "docs/retro/events/me.jsonl": "{}\n",
    "crates/bare/Cargo.toml": '[package]\nname = "bare"\n',
    "crates/bare/src/lib.rs": "pub fn b() {}\n",
    "data/rules/x.json": "{}\n",
    "data/rules/unread.json": "{}\n",
}


def fake_tree(test, files=TREE):
    tmp = tempfile.TemporaryDirectory()
    test.addCleanup(tmp.cleanup)
    for rel, text in files.items():
        p = Path(tmp.name, rel)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    subprocess.run(["git", "init", "-q"], cwd=tmp.name, check=True)
    subprocess.run(["git", "add", "."], cwd=tmp.name, check=True)
    return Path(tmp.name)


class NoProcess:
    """Stands in for subprocess.Popen: any program but git fails the test (the picker must never run a command)."""
    real = subprocess.Popen

    def __new__(cls, cmd, *a, **kw):
        if cmd[0] != "git":
            raise AssertionError(f"the picker started {cmd[0]}")
        return cls.real(cmd, *a, **kw)


class Base(unittest.TestCase):
    def setUp(self):
        self.repo = fake_tree(self)
        at.subprocess.Popen = NoProcess
        self.addCleanup(setattr, at.subprocess, "Popen", NoProcess.real)
        self.index = at.Index(self.repo)

    def pick(self, *files):
        return at.pick(self.index, list(files))

    def why(self, result, path):
        return next(m for m in result["matches"] if m["file"] == path)


class RustPlace(Base):
    def place(self, path):
        p = at.rust_place(self.index, path)
        return p and (p["workspace"], p["package"], p["kind"], p["target"], p["module"])

    def test_nested_module_file(self):
        self.assertEqual(self.place("src/a/b.rs"), ("root", "core", "lib", "core", "a::b"))

    def test_mod_rs_is_its_directory(self):
        self.assertEqual(self.place("src/a/mod.rs"), ("root", "core", "lib", "core", "a"))

    def test_lib_rs_is_the_crate_root(self):
        self.assertEqual(self.place("src/lib.rs"), ("root", "core", "lib", "core", ""))

    def test_bin_target(self):
        self.assertEqual(self.place("src/bin/tool.rs"), ("root", "core", "bin", "tool", ""))

    def test_integration_target_and_its_module(self):
        self.assertEqual(self.place("tests/solo.rs"), ("root", "core", "test", "solo", ""))
        self.assertEqual(self.place("tests/fam/main.rs"), ("root", "core", "test", "fam", ""))
        self.assertEqual(self.place("tests/fam/m.rs"), ("root", "core", "test", "fam", "m"))

    def test_member_crate(self):
        self.assertEqual(self.place("crates/dep/tests/uses.rs"), ("root", "dep-crate", "test", "uses", ""))

    def test_desktop_workspace_has_no_lib_so_modules_belong_to_its_bin(self):
        self.assertEqual(self.place("apps/desktop/src-tauri/src/print/mod.rs"),
                         ("desktop", "codex-desktop", "bin", "codex-desktop", "print"))


class Rules(Base):
    def test_rule_1_a_changed_test_file_runs_its_own_target(self):
        r = self.pick("tests/fam/m.rs")
        self.assertEqual(r["commands"]["rust_integration"], ["cargo test -p core --test fam -- m::"])
        self.assertEqual(self.why(r, "tests/fam/m.rs")["rule"], "1 test file")
        r = self.pick("scripts/tests/test_tool.py")
        self.assertEqual(r["commands"]["python"], ["python3 -m unittest scripts/tests/test_tool.py"])

    def test_rule_2_rust_source_picks_its_module_and_the_tests_that_name_it(self):
        r = self.pick("src/a/b.rs")
        self.assertEqual(r["tests"], ["crates/dep/tests/uses.rs", "src/a/b.rs", "src/a/c.rs", "src/a/d.rs",
                                      "tests/fam/m.rs", "tests/slowpoke.rs"])
        self.assertIn("cargo test -p core --lib -- a::b:: a::c:: a::d::", r["commands"]["rust_unit"])
        self.assertIn("cargo test -p dep-crate --test uses", r["commands"]["rust_integration"])
        self.assertIn("cargo test -p core --test fam -- m::", r["commands"]["rust_integration"])
        self.assertEqual(r["verdict"], "list")

    def test_rule_2_a_test_of_the_parent_module_reaches_a_child_through_it(self):
        self.assertEqual(self.pick("src/a/deep/leaf.rs")["tests"], ["tests/facade.rs"])

    def test_rule_2_desktop_module(self):
        r = self.pick("apps/desktop/src-tauri/src/print/mod.rs")
        self.assertEqual(r["commands"]["rust_unit"],
                         ["cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop "
                          "--bin codex-desktop -- other:: print::"])

    def test_rule_2_a_crate_root_names_every_module_so_only_its_own_change_runs_it(self):
        self.assertNotIn("apps/desktop/src-tauri/src/main.rs", self.pick("apps/desktop/src-tauri/src/print/mod.rs")["tests"])
        r = self.pick("apps/desktop/src-tauri/src/main.rs")
        self.assertEqual(r["commands"]["rust_unit"],
                         ["cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop "
                          "--bin codex-desktop"])

    def test_rule_2_a_library_crate_root_picks_every_test_of_its_package_and_dependents_naming_it(self):
        r = self.pick("src/lib.rs")
        self.assertEqual(r["no_rule"], [])
        for t in ("tests/facade.rs", "tests/solo.rs", "tests/fam/m.rs", "src/a/b.rs", "crates/dep/tests/uses.rs"):
            self.assertIn(t, r["tests"])
        self.assertIn("cargo test -p core --lib", r["commands"]["rust_unit"])
        self.assertIn("cargo test -p dep-crate --test uses", r["commands"]["rust_integration"])

    def test_rule_2_a_library_crate_root_no_test_reaches_fails_closed(self):
        r = self.pick("crates/bare/src/lib.rs")
        self.assertEqual(r["no_rule"], ["crates/bare/src/lib.rs"])
        self.assertIn("cargo test -p bare", r["commands"]["widened"])

    def test_rule_2_a_module_that_no_test_names_and_has_no_tests_fails_closed(self):
        r = self.pick("src/lone.rs")
        self.assertEqual(r["no_rule"], ["src/lone.rs"])
        self.assertIn("cargo test -p core", r["commands"]["widened"])

    def test_rule_3_data_file_picks_tests_and_stages_that_name_it(self):
        r = self.pick("data/rules/x.json")
        self.assertEqual(r["tests"], ["tests/solo.rs"])
        self.assertEqual(r["commands"]["verify_stages"], ["bash scripts/verify.sh --local --only tool-check"])

    def test_rule_3_data_that_nothing_names_fails_closed(self):
        r = self.pick("data/rules/unread.json")
        self.assertEqual(r["no_rule"], ["data/rules/unread.json"])
        self.assertTrue(r["commands"]["widened"])

    def test_rule_4_script_picks_its_test_and_tests_that_name_it(self):
        r = self.pick("scripts/tool.py")
        self.assertEqual(r["commands"]["python"],
                         ["python3 -m unittest scripts/tests/test_other.py scripts/tests/test_tool.py"])
        self.assertEqual(r["commands"]["verify_stages"], ["bash scripts/verify.sh --local --only tool-check"])

    def test_rule_5_frontend_source_picks_sibling_and_importers(self):
        r = self.pick("apps/desktop/src/x.ts")
        self.assertEqual(r["commands"]["frontend"],
                         ["(cd apps/desktop && npm test -- src/deep/y.test.ts src/x.test.ts)"])

    def test_rule_5_frontend_source_no_test_imports_fails_closed(self):
        r = self.pick("apps/desktop/src/z.ts")
        self.assertEqual(r["no_rule"], ["apps/desktop/src/z.ts"])
        self.assertEqual(r["commands"]["widened"], ["(cd apps/desktop && npm test)"])

    def test_rule_6_docs_pick_nothing_and_exit_zero(self):
        r = self.pick("docs/readme.md")
        self.assertEqual((r["tests"], r["no_rule"], r["verdict"]), ([], [], "list"))
        self.assertEqual(self.why(r, "docs/readme.md")["rule"], "6 docs")

    def test_rule_6_a_data_file_under_docs_that_no_test_names_fails_closed(self):
        r = self.pick("docs/contract.json")
        self.assertEqual(r["no_rule"], ["docs/contract.json"])
        self.assertTrue(r["commands"]["widened"])
        self.assertNotIn("nothing (", at.render(r))

    def test_rule_6_retro_event_logs_are_docs(self):
        r = self.pick("docs/retro/events/me.jsonl")
        self.assertEqual((r["no_rule"], self.why(r, "docs/retro/events/me.jsonl")["rule"]), ([], "6 docs"))

    def test_rule_7_unknown_file_is_never_an_empty_list(self):
        r = self.pick("weird/thing.bin")
        self.assertEqual(r["no_rule"], ["weird/thing.bin"])
        self.assertTrue(any(r["commands"].values()))

    def test_slow_tests_are_listed_apart(self):
        r = self.pick("src/a/b.rs")
        self.assertEqual(r["slow_left_to_pr_check"], ["root tests/slowpoke.rs [slowpoke] heavy"])
        r = self.pick("scripts/slow_tier.py")  # the `slow` stage names it, and never runs per batch either
        self.assertEqual(r["commands"]["verify_stages"], [])
        self.assertEqual(r["slow_left_to_pr_check"], ["verify.sh stage slow"])

    def test_every_output_says_the_search_is_by_name(self):
        out = at.render(self.pick("docs/readme.md"))
        self.assertIn(at.HONESTY, out)
        self.assertIn(at.HONESTY, at.render(self.pick("Cargo.lock")))


class Full(Base):
    def test_each_broad_file_class_is_full(self):
        for path in ("Cargo.toml", "Cargo.lock", "crates/dep/Cargo.toml", ".cargo/config.toml",
                     "apps/desktop/src-tauri/build.rs", "scripts/verify.sh", "tests/common/mod.rs",
                     "src/rules_core/corpus_loader.rs", "apps/desktop/package.json"):
            r = self.pick("docs/readme.md", path)
            self.assertEqual(r["verdict"], "full", path)
            self.assertEqual([f["file"] for f in r["full"]], [path])
            self.assertTrue(r["full"][0]["why"], path)

    def test_full_text_names_the_file(self):
        out = at.render(self.pick("Cargo.lock"))
        self.assertIn("FULL", out)
        self.assertIn("Cargo.lock", out)


class Main(Base):
    def run_main(self, *argv):
        buf = io.StringIO()
        with redirect_stdout(buf):
            code = at.main(list(argv), repo=self.repo)
        return code, buf.getvalue()

    def test_exit_codes(self):
        self.assertEqual(self.run_main("docs/readme.md")[0], 0)
        self.assertEqual(self.run_main("src/a/b.rs")[0], 0)
        self.assertEqual(self.run_main("Cargo.lock")[0], 3)
        self.assertEqual(self.run_main("--base", "no-such-ref")[0], 2)
        self.assertEqual(self.run_main("--bogus")[0], 2)

    def test_json_is_one_object_with_the_same_content(self):
        code, out = self.run_main("--json", "src/a/b.rs", "Cargo.lock")
        data = json.loads(out)
        self.assertEqual(code, 3)
        self.assertEqual(set(data), {"files", "verdict", "full", "commands", "slow_left_to_pr_check", "matches",
                                     "no_rule", "tests", "note"})
        self.assertEqual(set(data["commands"]), {"rust_unit", "rust_integration", "python", "shell", "frontend",
                                                 "verify_stages", "widened"})
        self.assertEqual(data["note"], at.HONESTY)

    def test_no_files_reads_the_diff_against_base_plus_uncommitted_and_untracked(self):
        g = lambda *a: subprocess.run(["git", *a], cwd=self.repo, check=True, capture_output=True)
        g("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base")
        g("branch", "basebr")
        Path(self.repo, "docs/readme.md").write_text("changed\n")
        g("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qam", "docs")
        Path(self.repo, "data/rules/x.json").write_text("[]\n")  # uncommitted
        Path(self.repo, "docs/new.md").write_text("new\n")  # untracked
        code, out = self.run_main("--base", "basebr", "--json")
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(out)["files"], ["data/rules/x.json", "docs/new.md", "docs/readme.md"])


    def test_a_renamed_file_lists_its_old_path_too(self):
        g = lambda *a: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], cwd=self.repo,
                                      check=True, capture_output=True)
        g("commit", "-qm", "base")
        g("branch", "basebr")
        g("mv", "data/rules/x.json", "data/rules/moved.json")
        g("commit", "-qm", "rename")
        code, out = self.run_main("--base", "basebr", "--json")
        self.assertEqual(json.loads(out)["files"], ["data/rules/moved.json", "data/rules/x.json"])


class Backtest(Base):
    def test_backtest_scores_a_commit_whose_test_names_its_module(self):
        g = lambda *a: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], cwd=self.repo,
                                      check=True, capture_output=True)
        g("commit", "-qm", "base")
        Path(self.repo, "src/a/b.rs").write_text("pub fn thing() { }\n" + TEST)
        Path(self.repo, "tests/fam/m.rs").write_text(TREE["tests/fam/m.rs"] + "// more\n")
        g("commit", "-qam", "change b and its test")
        report = at.backtest(at.Index(self.repo), commits=5, ref="HEAD")
        self.assertEqual((report["commits"], report["expected"], report["picked"]), (1, 1, 1))
        self.assertEqual(report["recall"], 1.0)


class RealRepo(unittest.TestCase):
    def test_every_broad_file_in_the_table_exists(self):
        missing = [p for p in at.BROAD if not (at.REPO / p).exists()]
        self.assertEqual(missing, [])

    def test_every_test_file_the_picker_can_print_is_in_the_inventory(self):
        lines = (at.REPO / "docs/testing/test-inventory.tsv").read_text().splitlines()[1:]
        inventory = {l.split("\t", 1)[0] for l in lines}
        self.assertEqual(sorted(set(at.Index(at.REPO).tests) - inventory), [])


if __name__ == "__main__":
    unittest.main()
