"""Selftest for scripts/run_tests.sh, the one door for test runs: a free guest first, this box otherwise.

The guests are fakes: a fake `ssh` on PATH runs the remote command in a per-port fake home on this box
(so the real git-bundle sync and checkout run), and exits 255 for a port listed as down.
"""

import http.server
import json
import os
import threading
import subprocess
import tempfile
import time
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
    # A guest marked full refuses the sync (its git store cannot take the bundle).
    case "$*" in *codex.git*) [ ! -e "$FAKE_GUESTS/$port.full" ] || { echo "no space left on device" >&2; exit 1; } ;; esac
    cd "$FAKE_GUESTS/$port" && HOME="$FAKE_GUESTS/$port" exec bash -c "$*"
    """
)

FAKE_GH_DEPLOY_RUNNING = "#!/usr/bin/env bash\necho 1\n"
FAKE_GH_NO_DEPLOY = "#!/usr/bin/env bash\necho 0\n"

# A guest's free space and cargo count are files beside its fake home: <port>.avail (KiB) and <port>.cargo.
FAKE_DF = textwrap.dedent(
    """\
    #!/usr/bin/env bash
    f="$(dirname "$HOME")/$(basename "$HOME").avail"
    if [ -f "$f" ]; then printf 'Avail\\n%s\\n' "$(cat "$f")"; else exec /usr/bin/df "$@"; fi
    """
)
FAKE_PGREP = textwrap.dedent(
    """\
    #!/usr/bin/env bash
    f="$(dirname "$HOME")/$(basename "$HOME").cargo"
    if [ -f "$f" ]; then n=$(cat "$f"); for ((i=0;i<n;i++)); do echo $((1000+i)); done; [ "$n" -gt 0 ]; else exec /usr/bin/pgrep "$@"; fi
    """
)
FAKE_KEYSCAN = textwrap.dedent(
    """\
    #!/usr/bin/env bash
    while [ $# -gt 0 ]; do case "$1" in -p) port=$2; shift 2 ;; -t) shift 2 ;; *) shift ;; esac; done
    echo "fake ssh-ed25519 $(cat "$FAKE_GUESTS/$port.key" 2>/dev/null || echo k0)"
    """
)


class StandInReset(http.server.BaseHTTPRequestHandler):
    """Stands in for the secret store and the reset webhook; a reset empties the fake guest's disk."""

    guests = None
    resets = []

    def log_message(self, *a):
        pass

    def _json(self, body, headers=()):
        data = json.dumps(body).encode()
        self.send_response(200)
        for k, v in headers:
            self.send_header(k, v)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_POST(self):
        n = int(self.headers.get("Content-Length") or 0)
        self.rfile.read(n)
        if self.path.startswith("/v1/auth/"):
            return self._json({"auth": {"client_token": "t"}})
        port = self.path.rsplit("/", 1)[1]
        StandInReset.resets.append(port)
        for ext in ("full", "avail"):
            (StandInReset.guests / f"{port}.{ext}").unlink(missing_ok=True)
        (StandInReset.guests / f"{port}.key").write_text("k1")
        self._json({}, [("X-Semaphore-Task-Id", "stand-in-task")])

    def do_GET(self):
        base = f"http://127.0.0.1:{self.server.server_port}/hook"
        self._json({"data": {"data": {"url": f"{base}/2222", "url2": f"{base}/2223", "header": "X-H", "integration_token": "x"}}})


def git(cwd, *args):
    subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True)


class Door(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="run-tests-selftest-"))
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        self.bin = bin_dir
        (bin_dir / "ssh").write_text(FAKE_SSH)
        (bin_dir / "ssh").chmod(0o755)
        (bin_dir / "gh").write_text(FAKE_GH_DEPLOY_RUNNING)
        (bin_dir / "gh").chmod(0o755)
        for name, body in (("df", FAKE_DF), ("pgrep", FAKE_PGREP), ("ssh-keyscan", FAKE_KEYSCAN)):
            (bin_dir / name).write_text(body)
            (bin_dir / name).chmod(0o755)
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

    def stand_in_reset(self):
        """Start the stand-in reset service; returns the env that makes the door's --clean path use it."""
        guests = self.tmp / "guests"
        for port in ("2222", "2223"):
            cargo = guests / port / ".cargo" / "bin"
            cargo.mkdir(parents=True, exist_ok=True)
            (cargo / "cargo").write_text("")
            (cargo / "cargo").chmod(0o755)
        StandInReset.guests = guests
        StandInReset.resets = []
        server = http.server.HTTPServer(("127.0.0.1", 0), StandInReset)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.shutdown)
        (self.bin / "gh").write_text(FAKE_GH_NO_DEPLOY)
        vault_env = self.tmp / "vault.env"
        vault_env.write_text(f"VAULT_ADDR=http://127.0.0.1:{server.server_port}\nVAULT_ROLE_ID=r\nVAULT_SECRET_ID=s\n")
        return {
            "RUN_TESTS_VAULT_ENV": str(vault_env), "RUN_TESTS_RESET_SECRET": "kv/p", "RUN_TESTS_DEPLOY_REPO": "o/r",
            "RUN_TESTS_DEPLOY_WORKFLOW": "Deploy", "RUN_TESTS_RESET_WAIT": "30", "NO_PROXY": "127.0.0.1", "no_proxy": "127.0.0.1",
        }

    def fill_guest(self, port, avail_kb=1000, cargo=0):
        guests = self.tmp / "guests"
        guests.mkdir(exist_ok=True)
        (guests / f"{port}.full").write_text("")
        (guests / f"{port}.avail").write_text(str(avail_kb))
        (guests / f"{port}.cargo").write_text(str(cargo))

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

    def test_a_long_run_keeps_its_lock_fresh_and_a_beating_lock_is_not_called_stale(self):
        lock = self.state / "locks" / "g1.lock" / "beat"
        script = f'a=$(cat {lock}); sleep 3; b=$(cat {lock}); [ "$b" -gt "$a" ]'
        r = self.door("--tree", str(self.tree), "--", "bash", "-c", script, RUN_TESTS_BEAT_EVERY="1")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.hold("g1")
        (self.state / "locks" / "g1.lock" / "start").write_text("1\n")
        (self.state / "locks" / "g1.lock" / "beat").write_text(f"{int(__import__('time').time())}\n")
        r = self.door("--tree", str(self.tree), "--", "true", FAKE_DOWN="2223")
        self.assertNotIn("older than its limit", r.stderr)

    def test_a_killed_door_leaves_no_beating_lock_behind(self):
        lock = self.state / "locks" / "g1.lock"
        killer = self.tmp / "killer.sh"  # a file, so the guest hop's argument re-joining cannot mangle it
        killer.write_text(f"kill -9 $(awk '/^pid /{{print $2}}' {lock}/holder)\n")
        with open(self.tmp / "door.out", "w") as out:  # no pipe: an orphan holding a pipe would hold the wait
            proc = subprocess.Popen(["bash", str(DOOR), "--tree", str(self.tree), "--", "bash", str(killer)],
                                    stdout=out, stderr=out, env={**self.env, "RUN_TESTS_BEAT_EVERY": "1"})
            proc.wait(timeout=60)
        time.sleep(1.5)  # the orphan beat loop gets a turn to see its parent gone
        first = (lock / "beat").read_text()
        time.sleep(2.5)
        self.assertEqual((lock / "beat").read_text(), first, "the beat went on after the door died")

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

    def test_failed_send_to_a_guest_out_of_disk_resets_it_once_and_runs_there(self):
        env = self.stand_in_reset()
        self.fill_guest(2222)
        r = self.door("--tree", str(self.tree), "--", "bash", "probe.sh", **env)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(StandInReset.resets, ["2222"])
        self.assertIn(str(self.tmp / "guests" / "2222"), r.stdout)
        [res] = self.results()
        self.assertEqual((res["host"], res["guest"], res["clean"]), ("guest", "g1", True))

    def test_failed_send_with_the_disk_free_does_not_reset(self):
        env = self.stand_in_reset()
        self.fill_guest(2222, avail_kb=500 * 1048576)
        r = self.door("--tree", str(self.tree), "--", "bash", "probe.sh", **env)
        self.assertEqual(StandInReset.resets, [])
        [res] = self.results()
        self.assertEqual((res["host"], res["guests"]["g1"]), ("local", "sync failed"))
        self.assertNotIn("out of disk", res["reason"])

    def test_guest_with_a_cargo_process_is_not_reset_and_the_reason_says_out_of_disk(self):
        env = self.stand_in_reset()
        self.fill_guest(2222, cargo=1)
        self.door("--tree", str(self.tree), "--", "bash", "probe.sh", **env)
        self.assertEqual(StandInReset.resets, [])
        [res] = self.results()
        self.assertEqual((res["host"], res["guests"]["g1"]), ("local", "sync failed, out of disk"))
        self.assertIn("out of disk", res["reason"])
        self.assertIn("local: guest out of disk: 1", self.door("--usage").stdout)

    def test_verify_goes_through_the_door_unless_local(self):
        src = VERIFY.read_text()
        self.assertIn('run_tests.sh" --tree "$REPO_ROOT" -- bash scripts/verify.sh --local', src)
        self.assertIn("--local)", src)


if __name__ == "__main__":
    unittest.main()
