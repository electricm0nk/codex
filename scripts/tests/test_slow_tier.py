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


def real(ws="desktop"):
    return [r for r in slow_tier.rows() if r["workspace"] == ws]


class Parts(unittest.TestCase):
    def test_parts_cover_every_listed_row_exactly_once(self):
        for ws in ("root", "desktop"):
            want = sorted((r["suite"], r["test"]) for r in real(ws))
            for n in range(1, 5):
                got = [(r["suite"], r["test"]) for p in slow_tier.parts(ws, slow_tier.rows(), n) for r in p]
                self.assertEqual(sorted(got), want, (ws, n))
                self.assertEqual(len(got), len(set(got)), (ws, n))

    def test_rows_sharing_a_test_name_land_in_one_part(self):
        # `--exact` names a test, not a suite: a name in two parts would run in both and break each tally.
        for n in range(1, 5):
            home = {}
            for i, p in enumerate(slow_tier.parts("desktop", slow_tier.rows(), n)):
                for r in p:
                    self.assertEqual(home.setdefault(r["test"], i), i, r["test"])

    def test_the_split_is_deterministic_from_the_list(self):
        a = slow_tier.parts("desktop", slow_tier.rows(), 2)
        b = slow_tier.parts("desktop", list(reversed(slow_tier.rows())), 2)
        self.assertEqual(a, b)

    def test_parts_are_balanced_by_listed_seconds(self):
        # Greedy largest-first puts each unit on the lightest part, so no part exceeds the mean by more than
        # the heaviest single unit (a test name with all its rows).
        for ws in ("root", "desktop"):
            units = {}
            for r in real(ws):
                units[r["test"]] = units.get(r["test"], 0.0) + float(r["seconds"])
            for n in range(1, 5):
                loads = [sum(float(r["seconds"]) for r in p) for p in slow_tier.parts(ws, slow_tier.rows(), n)]
                self.assertLessEqual(max(loads), sum(loads) / n + max(units.values()) + 1e-6, (ws, n, loads))


    def test_parts_command_prints_each_part_count_and_seconds(self):
        done = subprocess.run([sys.executable, str(Path(slow_tier.__file__)), "parts", "desktop", "2"],
                              capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stderr)
        lines = done.stdout.strip().splitlines()
        self.assertEqual(len(lines), 2)
        self.assertEqual(sum(int(l.split()[2]) for l in lines), len(real()))


class FakeCargo:
    """Stands in for subprocess.Popen for `cargo`: records the command and prints `test <name> ... ok` per given
    name, except the names in `drop`. Any other program (the `git grep` of `check`) goes to the real Popen."""
    calls, real, drop = [], subprocess.Popen, []

    def __new__(cls, cmd, **kw):
        return super().__new__(cls) if cmd[0] == "cargo" else cls.real(cmd, **kw)

    def __init__(self, cmd, **_):
        FakeCargo.calls.append(cmd)
        names = [n for n in cmd[cmd.index("--exact") + 1:] if n not in FakeCargo.drop]
        by_suite = {}
        for r in slow_tier.rows():
            if r["test"] in names:
                by_suite.setdefault(r["suite"], []).append(r["test"])
        out = []
        for suite, tests in sorted(by_suite.items()):
            target, binary = suite.rsplit(" [", 1)
            out += [f"     Running {target} (target/debug/deps/{binary[:-1]}-0123abcd)\n", f"running {len(tests)} tests\n"]
            out += [f"test {t} ... ok\n" for t in tests + FakeCargo.extra]
        self.stdout = out

    def wait(self):
        return 0


class Run(unittest.TestCase):
    def run_main(self, *argv, extra=(), drop=()):
        FakeCargo.calls, FakeCargo.extra, FakeCargo.drop = [], list(extra), list(drop)
        slow_tier.subprocess.Popen = FakeCargo
        self.addCleanup(setattr, slow_tier.subprocess, "Popen", FakeCargo.real)
        with open("/dev/null", "w") as sink:
            real_out, sys.stdout = sys.stdout, sink
            try:
                code = slow_tier.main(list(argv))
            finally:
                sys.stdout = real_out
        return code, FakeCargo.calls

    def test_a_run_without_a_part_builds_the_whole_workspace_command(self):
        for ws in ("root", "desktop"):
            code, calls = self.run_main("run", ws)
            self.assertEqual((code, calls), (0, [slow_tier.command(ws, slow_tier.rows())]))

    def test_a_part_runs_only_its_names_and_passes_when_they_all_pass(self):
        whole = []
        for k in (1, 2):
            code, [cmd] = self.run_main("run", "desktop", "--part", f"{k}/2")
            self.assertEqual(code, 0)
            self.assertEqual(cmd, slow_tier.command("desktop", slow_tier.parts("desktop", slow_tier.rows(), 2)[k - 1]))
            whole += cmd[cmd.index("--exact") + 1:]
        self.assertEqual(sorted(whole), sorted({r["test"] for r in real()}))

    def test_a_bad_part_exits_non_zero_with_a_message_and_starts_no_cargo(self):
        for bad in ("0/2", "3/2", "1/0", "x", "1/", "/2", "1/2/3", "-1/2", "a/b", "300/300"):
            with self.assertRaises(SystemExit) as stop:
                self.run_main("run", "desktop", "--part", bad)
            self.assertIn("--part", str(stop.exception.code), bad)
            self.assertEqual(FakeCargo.calls, [], bad)
        with self.assertRaises(SystemExit):
            self.run_main("run", "desktop", "--part")

    def test_a_part_fails_when_one_of_its_listed_tests_did_not_run(self):
        dropped = slow_tier.parts("desktop", slow_tier.rows(), 2)[0][0]["test"]
        code, [cmd] = self.run_main("run", "desktop", "--part", "1/2", drop=[dropped])
        self.assertIn(dropped, cmd)  # cargo was asked for it, and printed no line for it
        self.assertEqual(code, 1)

    def test_a_part_fails_when_a_test_of_another_part_ran(self):
        other = slow_tier.parts("desktop", slow_tier.rows(), 2)[1][0]["test"]
        code, _ = self.run_main("run", "desktop", "--part", "1/2", extra=[other])
        self.assertEqual(code, 1)


if __name__ == "__main__":
    unittest.main()
