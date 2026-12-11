"""Tests for scripts/test_timing.py: the log parser, the CI-log split, the skip diff, and one real run."""
import json, os, subprocess, sys, tempfile, time, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import test_timing as tt  # noqa: E402

SCRIPT = Path(__file__).resolve().parents[1] / "test_timing.py"

LOCAL_LOG = """\
2026-11-30T10:00:00.000000Z      Running unittests src/lib.rs (/t/debug/deps/demo-0123abcd)
2026-11-30T10:00:00.100000Z running 3 tests
2026-11-30T10:00:00.200000Z test a::ig ... ignored, needs the oracle
2026-11-30T10:00:00.300000Z test a::fast ... ok <0.001s>
2026-11-30T10:00:02.500000Z test a::slow ... ok <2.200s>
2026-11-30T10:00:02.600000Z test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 4 filtered out; finished in 2.30s
2026-11-30T10:00:03.000000Z      Running tests/b.rs (/t/debug/deps/b-89ab)
2026-11-30T10:00:03.100000Z test bad ... FAILED <0.500s>
2026-11-30T10:00:03.600000Z test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
2026-11-30T10:00:04.000000Z    Doc-tests demo
2026-11-30T10:00:04.100000Z test src/lib.rs - f (line 3) ... ok
2026-11-30T10:00:05.000000Z test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.90s
"""

ESC = "\x1b"
CI_LOG = f"""\
2026-11-30T15:09:48.2013589Z ##[group]Run cargo test --locked --workspace
2026-11-30T15:09:48.3000000Z {ESC}[1m{ESC}[92m   Compiling{ESC}[0m demo v0.1.0
2026-11-30T15:13:53.5359183Z {ESC}[1m{ESC}[92m    Finished{ESC}[0m `test` profile [optimized] target(s) in 4m 05s
2026-11-30T15:13:54.0000000Z {ESC}[1m{ESC}[92m     Running{ESC}[0m unittests src/lib.rs (target/debug/deps/demo-ffff)
2026-11-30T15:13:55.0000000Z test a::fast ... ok
2026-11-30T15:13:56.0000000Z test a::ig ... ignored
2026-11-30T15:14:00.0000000Z test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 6.00s
2026-11-30T15:14:10.0000000Z ##[group]Run cargo test --locked
2026-11-30T15:14:10.1000000Z    Compiling shell v0.1.0
2026-11-30T15:15:10.1000000Z     Finished `test` profile [optimized] target(s) in 1m 00s
2026-11-30T15:15:11.0000000Z      Running unittests src/main.rs (target/debug/deps/shell-eeee)
2026-11-30T15:15:12.0000000Z test s::one ... ok
2026-11-30T15:15:20.0000000Z test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.00s
2026-11-30T15:15:30.0000000Z ##[group]Run actions/setup-node@v6
"""


class ParseLog(unittest.TestCase):
    def test_suites_tests_counts_and_slowest(self):
        r = tt.parse_log(LOCAL_LOG.splitlines())
        self.assertEqual([s["suite"] for s in r["suites"]],
                         ["unittests src/lib.rs [demo]", "tests/b.rs [b]", "Doc-tests demo"])
        self.assertEqual(r["counts"], {"suites": 3, "passed": 3, "failed": 1, "ignored": 1,
                                       "filtered_out": 4, "run": 4, "test_lines": 5})
        # the second count, from the per-test lines, agrees with the result lines
        self.assertEqual(r["counts_from_test_lines"], {"ok": 3, "FAILED": 1, "ignored": 1})
        self.assertAlmostEqual(r["suites"][0]["seconds"], 2.6, places=3)
        self.assertEqual(r["slowest"][0], {"suite": "unittests src/lib.rs [demo]", "test": "a::slow",
                                           "status": "ok", "seconds": 2.2})
        # a test with no reported time (doc test) is listed but never ranked
        self.assertNotIn("src/lib.rs - f (line 3)", [t["test"] for t in r["slowest"]])
        self.assertIn(("Doc-tests demo", "src/lib.rs - f (line 3)", "ok", None), r["tests"])
        self.assertIn(("unittests src/lib.rs [demo]", "a::ig", "ignored", None), r["tests"])

    def test_ci_log_split_into_build_and_run_per_step(self):
        steps = tt.parse_ci_log(CI_LOG.splitlines())
        self.assertEqual(sorted(steps), ["desktop", "root"])
        root = steps["root"]
        self.assertAlmostEqual(root["build_seconds"], 245.3346, places=3)
        self.assertAlmostEqual(root["run_seconds"], 16.4641, places=3)
        self.assertIsNone(root["link_seconds_wall"])  # the CI log carries no link time
        self.assertEqual(root["counts"]["run"], 1)
        self.assertEqual(root["counts"]["ignored"], 1)
        self.assertEqual(steps["desktop"]["counts"]["passed"], 1)
        self.assertAlmostEqual(steps["desktop"]["build_seconds"], 60.1, places=3)

    def test_link_union_merges_overlapping_intervals(self):
        self.assertEqual(tt.union_seconds([(0, 2), (1, 3), (5, 6)]), 4)


class SkipDiff(unittest.TestCase):
    def test_runs_here_but_skipped_or_absent_there(self):
        a = [("s", "x", "ok", 1.0), ("s", "y", "ok", None), ("s", "z", "ignored", None), ("s", "w", "ok", None),
             ("s", "v", "ok", None), ("t", "v", "ok", None)]
        # CI writes `Running` (stderr) and test lines (stdout) as two streams, so a test can be filed under
        # the neighbouring suite there; the diff keys on the test name and its count, not on the suite.
        b = [("s", "x", "ok", None), ("s", "y", "ignored", None), ("s", "z", "ok", None),
             ("u", "v", "ok", None)]
        d = tt.skip_diff(a, b)
        self.assertEqual(d["a_only"], [("v", 1), ("w", 1), ("y", 1)])
        self.assertEqual(d["b_only"], [("z", 1)])


class BusyMark(unittest.TestCase):
    """The run samples the cargo process count while it runs; above 1 (the run's own cargo) means busy."""

    def sampled(self, counts):
        it = iter(counts)
        orig = tt.cargo_count
        tt.cargo_count = lambda: next(it, counts[-1])
        try:
            s = tt.CargoSampler(interval=0.01)
            s.start()
            time.sleep(0.15)
            return s.finish()
        finally:
            tt.cargo_count = orig

    def test_a_second_cargo_mid_run_is_busy(self):
        self.assertTrue(self.sampled([1, 1, 3, 1]))

    def test_only_its_own_cargo_is_not_busy(self):
        self.assertFalse(self.sampled([1, 1, 1]))


class RealRun(unittest.TestCase):
    """One real `cargo test` on a two-file crate: build, link and run are split, and counts are read back."""

    def test_run_writes_the_split(self):
        base = Path.home() / "cargo-target"
        base = base if base.is_dir() else None  # never a build folder under /tmp when the box has one
        with tempfile.TemporaryDirectory(dir=base) as d:
            crate = Path(d) / "demo"
            (crate / "src").mkdir(parents=True)
            (crate / "tests").mkdir()
            (crate / "Cargo.toml").write_text('[package]\nname = "demo"\nversion = "0.1.0"\nedition = "2021"\n')
            (crate / "src/lib.rs").write_text(
                "#[cfg(test)] mod t {\n"
                "  #[test] fn slow() { std::thread::sleep(std::time::Duration::from_millis(300)); }\n"
                "  #[test] #[ignore] fn ig() {}\n}\n")
            (crate / "tests/a.rs").write_text("#[test] fn integ() {}\n")
            out = Path(d) / "out.json"
            env = dict(os.environ, CARGO_TARGET_DIR=str(Path(d) / "target"))
            p = subprocess.run([sys.executable, str(SCRIPT), "run", "desktop", "--dir", str(crate),
                                "--out", str(out), "--allow-busy", "--no-locked"],
                               env=env, capture_output=True, text=True)
            self.assertEqual(p.returncode, 0, p.stderr + p.stdout)
            r = json.loads(out.read_text())
            self.assertTrue(r["target_dir_empty_at_start"])
            self.assertGreater(r["build_seconds"], 0)
            self.assertGreaterEqual(r["link_invocations"], 2)  # the lib test binary and tests/a.rs
            self.assertGreater(r["link_seconds_wall"], 0)
            self.assertEqual(r["counts"]["run"], 2)
            self.assertEqual(r["counts"]["ignored"], 1)
            self.assertEqual(r["slowest"][0]["test"], "t::slow")
            self.assertGreaterEqual(r["slowest"][0]["seconds"], 0.25)
            self.assertEqual(r["exit_code"], 0)
            self.assertIn("busy", r)  # true only when a sample saw a second cargo process


if __name__ == "__main__":
    unittest.main()
