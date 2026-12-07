"""A `cargo` typed in a shell that sourced scripts/compile-cache.sh waits for a slot or is refused.

The 3-cargo limit was a line in every dispatch prompt and was broken 5 times. The control is a `cargo`
shell function: with MAX or more processes named cargo it polls up to a limit, then exits 75 without
starting the real cargo. The test counts stand-in processes under a unique name (CARGO_LIMIT_NAME), so
the real cargo processes of other lanes never change its result, and holds no real slot.
"""
import os, shutil, subprocess, tempfile, unittest, uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/compile-cache.sh"
RUN_TESTS = ROOT / "scripts/run_tests.sh"


class CargoSlotGate(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        d = Path(self.dir.name)
        self.name = "cslot" + uuid.uuid4().hex[:8]
        shutil.copy("/bin/sleep", d / self.name)
        self.marker = d / "started"
        fake = d / "cargo"  # the real cargo stand-in: leaves a marker when it is started
        fake.write_text(f'#!/bin/sh\necho "$*" > "{self.marker}"\n')
        fake.chmod(0o755)
        self.procs = []

    def tearDown(self):
        for p in self.procs:
            p.kill(); p.wait()
        self.dir.cleanup()

    def hold(self, n):
        self.procs += [subprocess.Popen([str(Path(self.dir.name) / self.name), "300"]) for _ in range(n)]

    def call(self, **env):
        e = {"HOME": os.environ["HOME"], "PATH": f"{self.dir.name}:/usr/bin:/bin", "CARGO_LIMIT_NAME": self.name,
             "CARGO_LIMIT_WAIT": "2", "CARGO_LIMIT_POLL": "1", **env}
        return subprocess.run(["/bin/bash", "-c", f'source "{SCRIPT}" && cargo build'], env=e, capture_output=True, text=True)

    def test_three_running_cargo_processes_refuse_the_call(self):
        self.hold(3)
        r = self.call()
        self.assertEqual(r.returncode, 75, r.stderr)
        self.assertFalse(self.marker.exists(), "the real cargo was started at the limit")

    def test_two_running_cargo_processes_let_the_call_start(self):
        self.hold(2)
        r = self.call()
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(self.marker.read_text().strip(), "build")

    def test_a_slot_freed_inside_the_wait_lets_the_call_start(self):
        self.hold(3)
        self.procs[0].kill(); self.procs[0].wait()
        self.assertEqual(self.call().returncode, 0)

    def test_a_run_the_door_holds_is_not_held_twice(self):
        self.hold(3)
        r = self.call(CARGO_SLOT_HELD="1")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue(self.marker.exists())

    def test_the_door_marks_its_command_as_holding_a_slot(self):
        self.assertIn("CARGO_SLOT_HELD=1", RUN_TESTS.read_text())


if __name__ == "__main__":
    unittest.main()
