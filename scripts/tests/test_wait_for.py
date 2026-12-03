"""Selftest for scripts/wait_for.py: refuses a missing target, always has a limit, exits 3 at the limit."""

import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "wait_for.py"


def run(*args):
    return subprocess.run([sys.executable, str(SCRIPT), *args], capture_output=True, text=True, timeout=30)


class WaitFor(unittest.TestCase):
    def test_missing_pid_refuses_at_once(self):
        t = time.time()
        r = run("--pid", "999999", "--limit", "5")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("does not exist", r.stdout + r.stderr)
        self.assertLess(time.time() - t, 3)

    def test_missing_file_refuses(self):
        r = run("--file", "/nonexistent/wait_for_x", "--limit", "5")
        self.assertEqual(r.returncode, 2)
        self.assertIn("does not exist", r.stdout + r.stderr)

    def test_no_limit_is_refused(self):
        r = run("--pid", str(os.getpid()), "--limit", "0")
        self.assertEqual(r.returncode, 2)

    def test_pid_that_exits_returns_zero(self):
        p = subprocess.Popen(["sleep", "1"])
        r = run("--pid", str(p.pid), "--limit", "20", "--interval", "0.2")
        p.wait()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_pid_still_alive_at_limit_exits_3_with_state(self):
        p = subprocess.Popen(["sleep", "30"])
        try:
            r = run("--pid", str(p.pid), "--limit", "1", "--interval", "0.2")
        finally:
            p.kill()
            p.wait()
        self.assertEqual(r.returncode, 3)
        self.assertIn("limit", r.stdout)
        self.assertIn("alive", r.stdout)

    def test_file_stops_growing_returns_zero(self):
        with tempfile.NamedTemporaryFile(delete=False) as f:
            f.write(b"x")
        try:
            r = run("--file", f.name, "--limit", "20", "--interval", "0.2", "--quiet", "0.6")
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        finally:
            os.unlink(f.name)

    def test_file_that_keeps_growing_hits_limit(self):
        with tempfile.NamedTemporaryFile(delete=False) as f:
            path = f.name
        p = subprocess.Popen(["sh", "-c", f"while :; do echo x >> {path}; sleep 0.1; done"])
        try:
            r = run("--file", path, "--limit", "2", "--interval", "0.2", "--quiet", "1")
        finally:
            p.kill()
            p.wait()
            os.unlink(path)
        self.assertEqual(r.returncode, 3)
        self.assertIn("bytes", r.stdout)

    def test_run_id_refused_when_gh_cannot_find_it(self):
        with tempfile.TemporaryDirectory() as d:
            gh = Path(d) / "gh"
            gh.write_text("#!/bin/sh\necho 'HTTP 404: Not Found' >&2\nexit 1\n")
            gh.chmod(0o755)
            env = dict(os.environ, PATH=d + os.pathsep + os.environ["PATH"])
            r = subprocess.run([sys.executable, str(SCRIPT), "--run", "1", "--limit", "5"],
                               capture_output=True, text=True, env=env, timeout=30)
        self.assertEqual(r.returncode, 2)
        self.assertIn("does not exist", r.stdout + r.stderr)

    def test_run_id_completed_returns_zero(self):
        with tempfile.TemporaryDirectory() as d:
            gh = Path(d) / "gh"
            gh.write_text("#!/bin/sh\necho '{\"status\":\"completed\",\"conclusion\":\"success\"}'\n")
            gh.chmod(0o755)
            env = dict(os.environ, PATH=d + os.pathsep + os.environ["PATH"])
            r = subprocess.run([sys.executable, str(SCRIPT), "--run", "1", "--limit", "5", "--interval", "0.2"],
                               capture_output=True, text=True, env=env, timeout=30)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("success", r.stdout)


if __name__ == "__main__":
    unittest.main()
