"""Selftest for scripts/run_tests.sh, the one door for test runs: a free guest first, this box otherwise.

The guests are fakes: a fake `ssh` on PATH runs the remote command in a per-port fake home on this box
(so the real git-bundle sync and checkout run), and exits 255 for a port listed as down.
"""

import json
import os
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
DOOR = ROOT / "scripts" / "run_tests.sh"
VERIFY = ROOT / "scripts" / "verify.sh"

FAKE_SSH = textwrap.dedent(
    """\
    #!/usr/bin/env bash
    # Fake guest: `ssh [-p PORT] [-o OPT]... HOST CMD...` runs CMD under $FAKE_GUESTS/<port>.
    port=22
    while [ $# -gt 0 ]; do
        case "$1" in
            -p) port=$2; shift 2 ;;
            -o) shift 2 ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    shift  # the host
    case " $FAKE_DOWN " in *" $port "*) echo "ssh: connect to host port $port: No route to host" >&2; exit 255 ;; esac
    mkdir -p "$FAKE_GUESTS/$port"
    cd "$FAKE_GUESTS/$port" && HOME="$FAKE_GUESTS/$port" exec bash -c "$*"
    """
)

FAKE_GH_DEPLOY_RUNNING = "#!/usr/bin/env bash\necho 1\n"


def git(cwd, *args):
    subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True)


class Door(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="run-tests-selftest-"))
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        (bin_dir / "ssh").write_text(FAKE_SSH)
        (bin_dir / "ssh").chmod(0o755)
        (bin_dir / "gh").write_text(FAKE_GH_DEPLOY_RUNNING)
        (bin_dir / "gh").chmod(0o755)
        self.tree = self.tmp / "tree"
        self.tree.mkdir()
        git(self.tree, "init", "-q")
        git(self.tree, "config", "user.email", "t@example.invalid")
        git(self.tree, "config", "user.name", "t")
        (self.tree / "probe.sh").write_text('echo "ran in $PWD"; exit "${1:-0}"\n')
        git(self.tree, "add", "probe.sh")
        git(self.tree, "commit", "-q", "-m", "probe")
        self.sha = subprocess.run(["git", "rev-parse", "HEAD"], cwd=self.tree, capture_output=True, text=True).stdout.strip()
        self.state = self.tmp / "state"
        self.env = {
            **os.environ,
            "PATH": f"{bin_dir}:{os.environ['PATH']}",
            "FAKE_GUESTS": str(self.tmp / "guests"),
            "FAKE_DOWN": "",
            "RUN_TESTS_STATE": str(self.state),
            "RUN_TESTS_CONFIG": str(self.tmp / "no-config.env"),
            "RUN_TESTS_GUESTS": "g1=u@fake:2222:url g2=u@fake:2223:url2",
            "RUN_TESTS_MAX_CARGO": "1000",
        }

    def tearDown(self):
        subprocess.run(["rm", "-rf", str(self.tmp)], check=False)

    def door(self, *args, **env):
        return subprocess.run(
            ["bash", str(DOOR), *args], capture_output=True, text=True, timeout=120, env={**self.env, **env}
        )

    def results(self):
        return [json.loads(p.read_text()) for p in sorted((self.state / "results").glob("*.json"))]

    def hold(self, guest):
        lock = self.state / "locks" / f"{guest}.lock"
        lock.mkdir(parents=True)
        (lock / "holder").write_text("another run\n")
        import time

        (lock / "start").write_text(f"{int(time.time())}\n")

    def test_free_guest_answers_and_runs_the_pushed_commit_there(self):
        r = self.door("--tree", str(self.tree), "--", "bash", "probe.sh", "3")
        self.assertEqual(r.returncode, 3, r.stderr)  # the command's real exit code
        self.assertIn(str(self.tmp / "guests" / "2222"), r.stdout)
        [res] = self.results()
        self.assertEqual((res["host"], res["guest"], res["sha"], res["exit"]), ("guest", "g1", self.sha, 3))
        self.assertIn("seconds", res)
        self.assertTrue(Path(res["log"]).read_text().startswith("ran in"))
        self.assertFalse((self.state / "locks" / "g1.lock").exists(), "the guest lock is released")

    def test_uncommitted_change_reaches_the_guest(self):
        (self.tree / "probe.sh").write_text('echo "edited"\n')
        r = self.door("--tree", str(self.tree), "--", "bash", "probe.sh")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("edited", r.stdout)
        [res] = self.results()
        self.assertEqual((res["host"], res["sha"], res["dirty"]), ("guest", self.sha, True))
        self.assertEqual(subprocess.run(["git", "status", "--porcelain"], cwd=self.tree, capture_output=True, text=True).stdout.strip(), "M probe.sh")

    def test_first_guest_held_takes_the_second(self):
        self.hold("g1")
        r = self.door("--tree", str(self.tree), "--", "bash", "probe.sh")
        self.assertEqual(r.returncode, 0, r.stderr)
        [res] = self.results()
        self.assertEqual((res["host"], res["guest"]), ("guest", "g2"))
        self.assertTrue((self.state / "locks" / "g1.lock").exists(), "another run's lock is never taken")

    def test_both_held_runs_here_at_once_and_says_why(self):
        self.hold("g1")
        self.hold("g2")
        r = self.door("--tree", str(self.tree), "--", "bash", "probe.sh", "4")
        self.assertEqual(r.returncode, 4)
        self.assertIn(f"ran in {self.tree}", r.stdout)
        [res] = self.results()
        self.assertEqual(res["host"], "local")
        self.assertEqual(res["guests"], {"g1": "held", "g2": "held"})
        self.assertIn("held", res["reason"])

    def test_guests_down_run_here(self):
        r = self.door("--tree", str(self.tree), "--", "bash", "probe.sh", FAKE_DOWN="2222 2223")
        self.assertEqual(r.returncode, 0)
        [res] = self.results()
        self.assertEqual((res["host"], res["guests"]), ("local", {"g1": "down", "g2": "down"}))
        self.assertFalse((self.state / "locks" / "g1.lock").exists(), "a down guest's lock is released")

    def test_stale_lock_is_reported_not_stolen(self):
        self.hold("g1")
        (self.state / "locks" / "g1.lock" / "start").write_text("1\n")
        r = self.door("--tree", str(self.tree), "--", "true", FAKE_DOWN="2223")
        self.assertIn("older than its limit", r.stderr)
        self.assertEqual(self.results()[0]["guests"]["g1"], "held")
        self.assertTrue((self.state / "locks" / "g1.lock").exists())

    def test_usage_counts_guest_local_and_local_by_reason(self):
        self.door("--tree", str(self.tree), "--", "true")
        self.hold("g1")
        self.hold("g2")
        self.door("--tree", str(self.tree), "--", "true")
        r = self.door("--usage")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("runs on a guest: 1", r.stdout)
        self.assertIn("runs local: 1", r.stdout)
        self.assertIn("local: guest free: 0", r.stdout)
        self.assertIn("local: guests held: 1", r.stdout)
        self.assertIn("from ", r.stdout)

    def test_clean_refuses_while_a_deploy_runs(self):
        r = self.door("--clean", "--tree", str(self.tree), "--", "bash", "probe.sh", RUN_TESTS_DEPLOY_REPO="o/r",
                      RUN_TESTS_DEPLOY_WORKFLOW="Deploy")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("deploy", r.stderr.lower())
        self.assertNotIn("ran in", r.stdout)
        self.assertFalse((self.state / "locks" / "g1.lock").exists())

    def test_verify_goes_through_the_door_unless_local(self):
        src = VERIFY.read_text()
        self.assertIn('run_tests.sh" --tree "$REPO_ROOT" -- bash scripts/verify.sh --local', src)
        self.assertIn("--local)", src)


if __name__ == "__main__":
    unittest.main()
