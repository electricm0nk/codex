"""Every cargo start on this box is counted: at most 3 cargo processes run at once.

The 3-cargo limit was a line in every dispatch prompt and was broken again and again (retro key cargo-limit).
The control (scripts/compile-cache.sh): `cargo_slot_wait` counts the processes named cargo and claims a free
slot in one step under a lock; with RUN_TESTS_MAX_CARGO or more it polls up to a limit, then returns 75 and
nothing is started. It is asked at every start: by the `cargo` shell function, and by a `cargo` stand-in that
the door (scripts/run_tests.sh, for a run on this box) and scripts/verify.sh put first on PATH, so a script
that starts cargo itself is counted too. The tests count stand-in processes under a unique name
(CARGO_LIMIT_NAME) and use their own lock, so the real cargo processes of other lanes never change a result
and no real slot is held.
"""
import json, os, shutil, subprocess, sys, tempfile, unittest, uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/compile-cache.sh"
RUN_TESTS = ROOT / "scripts/run_tests.sh"
TARGET = '{"reason":"compiler-artifact","profile":{"test":true},"target":{"kind":["lib"],"name":"x","doctest":false}}'


class SlotStandIns(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        d = self.d = Path(self.dir.name)
        self.name = "cslot" + uuid.uuid4().hex[:8]
        self.standin = d / self.name
        shutil.copy("/bin/sleep", self.standin)
        self.marker = d / "started"
        # The real cargo stand-in. It writes one marker line per start. TAKE_A_SLOT: its first start also puts
        # one more counted process on the box (another lane taking a slot between two starts). STAY=<s>: it
        # stays a counted process for <s> seconds, as a real cargo does.
        (d / "cargo").write_text(
            "#!/bin/sh\n"
            f'echo "$*" >> "{self.marker}"\n'
            f"""case " $* " in *" --no-run "*) echo '{TARGET}';; esac\n"""
            f'if [ -n "$TAKE_A_SLOT" ] && [ ! -e "{d}/taken" ]; then : > "{d}/taken"; "{self.standin}" 300 >/dev/null 2>&1 & fi\n'
            f'[ -n "$STAY" ] && exec "{self.standin}" "$STAY"\n'
            "exit 0\n")
        (d / "cargo").chmod(0o755)
        self.procs = []

    def tearDown(self):
        for p in self.procs:
            p.kill(); p.wait()
        subprocess.run(["pkill", "-x", self.name])
        self.dir.cleanup()

    def hold(self, n):
        self.procs += [subprocess.Popen([str(self.standin), "300"]) for _ in range(n)]

    def env(self, **more):
        return {"HOME": os.environ["HOME"], "PATH": f"{self.d}:/usr/bin:/bin", "CARGO_LIMIT_NAME": self.name,
                "CARGO_LIMIT_WAIT": "2", "CARGO_LIMIT_POLL": "1", "CARGO_SLOT_LOCK": str(self.d / "slot.lock"),
                "RETRO_DISABLE": "1", **more}

    def starts(self):
        return self.marker.read_text().splitlines() if self.marker.exists() else []


class CargoSlotGate(SlotStandIns):
    """The `cargo` function of a shell that sourced scripts/compile-cache.sh."""

    def popen(self, **env):
        return subprocess.Popen(["/bin/bash", "-c", f'source "{SCRIPT}" && cargo build'], env=self.env(**env),
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)

    def call(self, **env):
        p = self.popen(**env)
        out, err = p.communicate()
        return subprocess.CompletedProcess(p.args, p.returncode, out, err)

    def test_three_running_cargo_processes_refuse_the_call(self):
        self.hold(3)
        r = self.call()
        self.assertEqual(r.returncode, 75, r.stderr)
        self.assertEqual(self.starts(), [], "the real cargo was started at the limit")

    def test_two_running_cargo_processes_let_the_call_start(self):
        self.hold(2)
        r = self.call()
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(self.starts(), ["build"])

    def test_a_machine_with_no_other_cargo_starts_at_once(self):
        # a test guest and a CI runner: the count is of the machine the call is on
        self.assertEqual(self.call().returncode, 0)
        self.assertEqual(self.starts(), ["build"])

    def test_a_slot_freed_inside_the_wait_lets_the_call_start(self):
        self.hold(3)
        self.procs[0].kill(); self.procs[0].wait()
        self.assertEqual(self.call().returncode, 0)

    def test_the_door_mark_does_not_let_a_call_start_at_the_limit(self):
        self.hold(3)
        r = self.call(CARGO_SLOT_HELD="1")
        self.assertEqual(r.returncode, 75, r.stderr)
        self.assertEqual(self.starts(), [])

    def test_the_door_no_longer_sets_the_mark(self):
        self.assertNotIn("CARGO_SLOT_HELD=1", RUN_TESTS.read_text())

    def test_two_starts_at_the_same_moment_take_the_one_free_slot_once(self):
        self.hold(2)
        a, b = self.popen(STAY="6"), self.popen(STAY="6")
        codes = sorted(p.wait() for p in (a, b))
        for p in (a, b):
            p.stdout.close(); p.stderr.close()
        self.assertEqual(self.starts(), ["build"], "both calls took the one free slot")
        self.assertEqual(codes, [0, 75])

    def test_a_cargo_started_by_a_counted_cargo_is_not_counted_against_its_parent(self):
        self.hold(3)
        self.assertEqual(self.call(CARGO_SLOT_COUNTED="1").returncode, 0)
        self.assertEqual(self.starts(), ["build"])


class CargoStandIn(SlotStandIns):
    """The `cargo` stand-in a run puts first on PATH: counts, then becomes the real cargo."""

    def setUp(self):
        super().setUp()
        self.bin = self.d / "bin"
        subprocess.run(["/bin/bash", "-c", f'source "{SCRIPT}" && cargo_slot_standin "{self.bin}"'],
                       env=self.env(), check=True)

    def run_standin(self, path=None, **env):
        return subprocess.run([str(path or self.bin / "cargo"), "metadata"], env=self.env(**env),
                              capture_output=True, text=True)

    def test_a_start_at_the_limit_waits_then_exits_75_and_starts_no_cargo(self):
        self.hold(3)
        r = self.run_standin()
        self.assertEqual(r.returncode, 75, r.stderr)
        self.assertEqual(self.starts(), [])

    def test_a_start_below_the_limit_becomes_the_real_cargo(self):
        self.hold(2)
        self.assertEqual(self.run_standin().returncode, 0)
        self.assertEqual(self.starts(), ["metadata"])

    def test_a_stand_in_whose_process_is_named_like_cargo_does_not_count_itself(self):
        # run under the counted name, with a direct shebang, so its own process is one the count sees
        twin = self.d / "twin" / self.name
        twin.parent.mkdir()
        twin.write_text((self.bin / "cargo").read_text().replace("#!/usr/bin/env bash", "#!/bin/bash", 1))
        twin.chmod(0o755)
        self.hold(2)
        r = self.run_standin(twin)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(self.starts(), ["metadata"])


class DoorRunOnThisBox(SlotStandIns):
    """scripts/run_tests.sh with no guest: the command runs here, and every cargo it starts is counted."""

    def door(self, *cmd, **env):
        e = self.env(RUN_TESTS_GUESTS="", RUN_TESTS_STATE=str(self.d / "state"), RUN_TESTS_LOCAL_WAIT="2", **env)
        return subprocess.run(["/bin/bash", str(RUN_TESTS), "--", *cmd], cwd=ROOT, env=e, capture_output=True, text=True)

    def test_a_door_run_does_not_wait_on_itself(self):
        self.hold(2)
        r = self.door("cargo", "build")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(self.starts(), ["build"])

    def test_each_cargo_of_a_chain_in_one_door_run_is_counted(self):
        self.hold(2)  # `cargo one` starts as the 3rd; another lane takes the slot before `cargo two`
        r = self.door("bash", "-c", "cargo one; cargo two", TAKE_A_SLOT="1")
        self.assertEqual(r.returncode, 75, r.stdout + r.stderr)
        self.assertEqual(self.starts(), ["one"], "the second cargo of the chain started as a 4th process")

    def test_a_verify_stage_under_the_door_starts_once_with_two_others_running(self):
        self.hold(2)
        r = self.door("bash", "scripts/verify.sh", "--local", "--only", "root-lib", VERIFY_LOG_DIR=str(self.d / "logs"))
        self.assertEqual(len(self.starts()), 1, r.stdout + r.stderr)
        self.assertNotIn("slot wait", r.stdout)


class VerifyRunCountsEveryCargoStart(SlotStandIns):
    """A verify run is counted by the door once, at its start. Each cargo start inside it counts again."""

    def setUp(self):
        super().setUp()
        self.logs = self.d / "logs"

    def stage(self, **more):
        """One cargo stage of the real verify.sh, on this machine, with the stand-in cargo."""
        return subprocess.run(["/bin/bash", str(ROOT / "scripts/verify.sh"), "--local", "--only", "root-lib"],
                              env=self.env(VERIFY_LOG_DIR=str(self.logs), **more), capture_output=True, text=True)

    def test_a_stage_at_the_limit_waits_then_ends_as_a_slot_wait_and_starts_no_cargo(self):
        self.hold(3)
        r = self.stage()
        self.assertNotEqual(r.returncode, 0)
        self.assertRegex(r.stdout, r"FAIL  root-lib  \(cargo slot wait ran out")
        self.assertIn("slot wait ran out: root-lib", r.stdout)
        self.assertEqual(self.starts(), [], "cargo was started at the limit")

    def test_the_door_mark_no_longer_lets_a_later_stage_start_uncounted(self):
        self.hold(3)
        r = self.stage(CARGO_SLOT_HELD="1")
        self.assertRegex(r.stdout, r"FAIL  root-lib  \(cargo slot wait ran out")
        self.assertEqual(self.starts(), [], "CARGO_SLOT_HELD let a stage start as a 4th cargo process")

    def test_a_machine_with_no_other_cargo_is_not_held(self):
        r = self.stage()
        self.assertEqual(len(self.starts()), 1, r.stdout + r.stderr)
        self.assertNotIn("slot wait", r.stdout)

    def shards(self, **more):
        self.stage()  # leaves the run's cargo stand-in under the log folder
        self.marker.unlink(missing_ok=True)
        e = self.env(CARGO_SLOT_MARK=str(self.logs / "cargo-slot-wait-ran-out"), **more)
        e["PATH"] = f"{self.logs / 'bin'}:{e['PATH']}"
        return subprocess.run([sys.executable, str(ROOT / "scripts/cargo_shards.py"), "--state", str(self.d / "state"),
                               "--", "--locked"], cwd=self.d, env=e, capture_output=True, text=True)

    def test_the_shard_tool_build_start_is_counted(self):
        self.hold(3)
        r = self.shards()
        self.assertEqual(r.returncode, 75, r.stdout + r.stderr)
        self.assertIn("no cargo slot", r.stdout)
        self.assertEqual(self.starts(), [])

    def test_each_shard_start_is_counted_and_a_run_out_wait_leaves_the_shard_not_run(self):
        self.hold(2)  # the build starts as the 3rd; a 3rd other process arrives before the shard starts
        r = self.shards(TAKE_A_SLOT="1")
        self.assertEqual(r.returncode, 75, r.stdout + r.stderr)
        self.assertEqual(len(self.starts()), 1, "a shard was started as a 4th cargo process")
        state = json.loads((self.d / "state" / "results.json").read_text())
        self.assertEqual([s["status"] for s in state["shards"]], ["not-run"])

    def test_no_cargo_start_of_a_verify_run_names_cargo_by_a_path(self):
        # every start resolves `cargo` on PATH, where the run's stand-in is first
        for f in ("scripts/verify.sh", "scripts/cargo_shards.py", "scripts/slow_tier.py"):
            for n, line in enumerate((ROOT / f).read_text().splitlines(), 1):
                if not line.lstrip().startswith("#"):
                    self.assertNotRegex(line, r"(command cargo|/bin/cargo|\$CARGO_HOME\S*cargo) (test|run|clippy|tree|metadata)", f"{f}:{n}")


if __name__ == "__main__":
    unittest.main()
