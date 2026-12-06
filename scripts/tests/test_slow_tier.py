"""The slow test tier runner (scripts/slow_tier.py): the cargo command it builds and the tally that decides it.

    python3 -m unittest -v scripts/tests/test_slow_tier.py
"""
import subprocess, sys, tempfile, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import slow_tier  # noqa: E402

LISTED = [
    {"workspace": "root", "suite": "unittests src/lib.rs [codex]", "test": "a::tests::slow_one", "seconds": "61"},
    {"workspace": "root", "suite": "tests/b.rs [b]", "test": "slow_two", "seconds": "90"},
    {"workspace": "desktop", "suite": "unittests src/main.rs [codex_desktop]", "test": "c::slow_three", "seconds": "70"},
]


def log(*tests):
    out = ["     Running unittests src/lib.rs (target/debug/deps/codex-0123abcd)\n", "running 1 test\n"]
    out += [f"test {t} ... {r}\n" for s, t, r in tests if s == "lib"]
    out += ["     Running tests/b.rs (target/debug/deps/b-0123abcd)\n", "running 2 tests\n"]
    out += [f"test {t} ... {r}\n" for s, t, r in tests if s == "b"]
    return out


class Command(unittest.TestCase):
    def test_root_runs_only_its_listed_names_as_ignored_and_exact(self):
        cmd = slow_tier.command("root", LISTED)
        self.assertEqual(cmd[:4], ["cargo", "test", "--locked", "--workspace"])
        self.assertEqual(cmd[cmd.index("--"):], ["--", "--ignored", "--exact", "a::tests::slow_one", "slow_two"])

    def test_desktop_has_no_workspace_flag(self):
        cmd = slow_tier.command("desktop", LISTED)
        self.assertNotIn("--workspace", cmd)
        self.assertEqual(cmd[-1], "c::slow_three")


class Tally(unittest.TestCase):
    def test_every_listed_test_passing_is_clean(self):
        problems, passed = slow_tier.tally("root", LISTED, log(("lib", "a::tests::slow_one", "ok"), ("b", "slow_two", "ok")))
        self.assertEqual((problems, passed), ([], 2))

    def test_a_listed_test_that_did_not_run_is_a_problem(self):
        problems, passed = slow_tier.tally("root", LISTED, log(("lib", "a::tests::slow_one", "ok")))
        self.assertEqual(passed, 1)
        self.assertEqual(problems, ["listed but did not run: tests/b.rs [b] slow_two"])

    def test_a_failure_and_an_unlisted_test_are_problems(self):
        problems, _ = slow_tier.tally("root", LISTED, log(("lib", "a::tests::slow_one", "FAILED"),
                                                        ("b", "slow_two", "ok"), ("b", "other", "ok")))
        self.assertIn("FAILED unittests src/lib.rs [codex] a::tests::slow_one", problems)
        self.assertIn("ran but is not listed: tests/b.rs [b] other", problems)

    def test_a_harness_false_binary_that_ignores_the_filter_is_not_counted(self):
        # A `harness = false` test binary prints its own `test ... ok` lines and no libtest
        # `running N tests` header; it runs whatever the filter says, so its lines are not the tier's.
        lines = log(("lib", "a::tests::slow_one", "ok"), ("b", "slow_two", "ok"))
        lines += ["     Running tests/own_main.rs (target/debug/deps/own_main-0123abcd)\n",
                  "test whole_file_check ... ok\n"]
        self.assertEqual(slow_tier.tally("root", LISTED, lines), ([], 2))


class Check(unittest.TestCase):
    def fixture_tree(self, source):
        tree = tempfile.TemporaryDirectory()
        self.addCleanup(tree.cleanup)
        Path(tree.name, "t.rs").write_text(source)
        subprocess.run(["git", "init", "-q"], cwd=tree.name, check=True)
        subprocess.run(["git", "add", "t.rs"], cwd=tree.name, check=True)
        return tree.name

    def test_a_slow_test_with_no_list_row_fails_the_check(self):
        root = self.fixture_tree('#[test]\n#[ignore = "slow"]\nfn unlisted_slow_test() {}\n')
        problems = slow_tier.check([], Path(root))
        self.assertEqual(problems, ["marked slow but not in slow-tier.tsv: unlisted_slow_test"])
        done = subprocess.run([sys.executable, str(Path(slow_tier.__file__)), "check", root], capture_output=True)
        self.assertEqual(done.returncode, 1)

    def test_the_committed_list_and_marks_agree(self):
        self.assertEqual(slow_tier.check(slow_tier.rows()), [])


if __name__ == "__main__":
    unittest.main()
