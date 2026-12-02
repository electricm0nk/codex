"""scripts/cargo_shards.py runs a cargo test suite as resumable shards, one per test target.

A run killed midway resumes at the first shard that did not finish: finished shards are not run again.
A shard that failed re-runs only its failed tests. Checked on a real cargo crate built in a scratch folder
under ~/cargo-target (never /tmp), whose tests record each run in a marker file.
"""
import os, signal, subprocess, sys, tempfile, time, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WRAPPER = ROOT / "scripts/cargo_shards.py"

CRATE = {
    "Cargo.toml": '[package]\nname = "shardfix"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n',
    "src/lib.rs": "#[cfg(test)]\nmod tests {\n    #[test]\n    fn lib_ok() { crate::mark(\"lib_ok\") }\n}\n"
                  "pub fn mark(name: &str) {\n"
                  "    use std::io::Write;\n"
                  "    let path = std::env::var(\"SHARD_MARKS\").unwrap();\n"
                  "    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();\n"
                  "    f.write_all(format!(\"{name}\\n\").as_bytes()).unwrap();  // one append write: tests run in parallel\n"
                  "}\n",
    "tests/a_first.rs": "#[test]\nfn a_ok() { shardfix::mark(\"a_ok\") }\n",
    # Blocks while the HOLD file exists, so the test can kill the run inside this shard.
    "tests/b_slow.rs": "#[test]\nfn b_ok() {\n    shardfix::mark(\"b_ok\");\n"
                       "    while std::path::Path::new(&std::env::var(\"SHARD_HOLD\").unwrap()).exists() {\n"
                       "        std::thread::sleep(std::time::Duration::from_millis(50));\n    }\n}\n",
    # Fails while the FAIL file exists.
    "tests/c_seeded.rs": "#[test]\nfn c_ok() { shardfix::mark(\"c_ok\") }\n"
                         "#[test]\nfn c_seeded() {\n    shardfix::mark(\"c_seeded\");\n"
                         "    assert!(!std::path::Path::new(&std::env::var(\"SHARD_FAIL\").unwrap()).exists(), \"seeded failure\");\n}\n",
}


class TestShards(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        base = Path.home() / "cargo-target"
        base.mkdir(parents=True, exist_ok=True)
        cls._tmp = tempfile.TemporaryDirectory(dir=base, prefix="cargo-shards-")
        cls.dir = Path(cls._tmp.name)
        cls.crate = cls.dir / "crate"
        for rel, text in CRATE.items():
            (cls.crate / rel).parent.mkdir(parents=True, exist_ok=True)
            (cls.crate / rel).write_text(text)
        cls.env = dict(os.environ, CARGO_TARGET_DIR=str(cls.dir / "target"),
                       SHARD_MARKS=str(cls.dir / "marks"), SHARD_HOLD=str(cls.dir / "hold"),
                       SHARD_FAIL=str(cls.dir / "fail"))

    @classmethod
    def tearDownClass(cls):
        cls._tmp.cleanup()

    def setUp(self):
        for name in ("marks", "hold", "fail"):
            (self.dir / name).unlink(missing_ok=True)
        self.state = self.dir / f"state-{self._testMethodName}"

    def marks(self):
        p = self.dir / "marks"
        return p.read_text().split() if p.exists() else []

    def wrapper(self, **kw):
        return subprocess.Popen([sys.executable, str(WRAPPER), "--state", str(self.state), "--", "--locked"],
                                cwd=self.crate, env=self.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                text=True, start_new_session=True, **kw)

    def run_wrapper(self):
        p = self.wrapper()
        out, _ = p.communicate(timeout=600)
        return p.returncode, out

    def test_killed_run_resumes_without_rerunning_finished_shards(self):
        subprocess.run(["cargo", "generate-lockfile"], cwd=self.crate, env=self.env, check=True)
        (self.dir / "hold").touch()
        p = self.wrapper()
        deadline = time.time() + 600
        while "b_ok" not in self.marks():
            self.assertIsNone(p.poll(), "the wrapper ended before shard b_slow started")
            self.assertLess(time.time(), deadline)
            time.sleep(0.2)
        os.killpg(p.pid, signal.SIGKILL)  # the whole run dies inside shard b_slow
        p.communicate()
        (self.dir / "hold").unlink()
        self.assertEqual(sorted(self.marks()), ["a_ok", "b_ok", "lib_ok"])

        code, out = self.run_wrapper()
        self.assertEqual(code, 0, out)
        # lib and a_first finished before the kill and are not run again; b_slow ran again; c_seeded ran once.
        self.assertEqual(sorted(self.marks()), ["a_ok", "b_ok", "b_ok", "c_ok", "c_seeded", "lib_ok"])
        # Every finished shard's saved output is in the log, so per-suite counts stay whole.
        self.assertEqual(sum(1 for l in out.splitlines() if l.startswith("test result: ok.")), 5, out)  # lib, a, b, c, doc

    def test_seeded_failure_is_rerun_alone(self):
        subprocess.run(["cargo", "generate-lockfile"], cwd=self.crate, env=self.env, check=True)
        (self.dir / "fail").touch()
        code, out = self.run_wrapper()
        self.assertNotEqual(code, 0, out)
        self.assertIn("test c_seeded ... FAILED", out)
        first = sorted(self.marks())
        self.assertEqual(first, ["a_ok", "b_ok", "c_ok", "c_seeded", "lib_ok"])

        (self.dir / "fail").unlink()
        code, out = self.run_wrapper()
        self.assertEqual(code, 0, out)
        # Only the failed test ran again.
        self.assertEqual(sorted(self.marks()), sorted(first + ["c_seeded"]))

    def test_another_commit_or_command_starts_fresh(self):
        subprocess.run(["cargo", "generate-lockfile"], cwd=self.crate, env=self.env, check=True)
        code, _ = self.run_wrapper()
        self.assertEqual(code, 0)
        p = subprocess.run([sys.executable, str(WRAPPER), "--state", str(self.state), "--", "--locked", "-j", "1"],
                           cwd=self.crate, env=self.env, capture_output=True, text=True, timeout=600)
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        self.assertEqual(sorted(self.marks()), sorted(["a_ok", "b_ok", "c_ok", "c_seeded", "lib_ok"] * 2))


if __name__ == "__main__":
    unittest.main()
