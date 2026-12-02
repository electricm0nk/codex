"""Local cargo builds go through the shared compile cache (sccache) when it is installed.

scripts/compile-cache.sh is sourced by scripts/verify.sh and by an agent's shell before cargo runs.
It sets RUSTC_WRAPPER to scripts/sccache-rustc.sh only when sccache is on PATH, so a box without it
(the PR check's runner) still builds; the cache folder is outside /tmp and has a size cap. The wrapper
drops CARGO_TARGET_DIR, which sccache would hash into every key, so two build folders share entries.
"""
import os, subprocess, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/compile-cache.sh"
WRAPPER = ROOT / "scripts/sccache-rustc.sh"
VERIFY = ROOT / "scripts/verify.sh"
NAMES = ("RUSTC_WRAPPER", "SCCACHE_DIR", "SCCACHE_CACHE_SIZE")


def sourced_env(path, **env):
    """The three variables after `source scripts/compile-cache.sh` in a clean shell with this PATH."""
    base = {"HOME": os.environ["HOME"], "PATH": path, **env}
    out = subprocess.run(
        ["/bin/bash", "-c", f'source "{SCRIPT}" && for n in {" ".join(NAMES)}; do echo "$n=${{!n-<unset>}}"; done'],
        env=base, capture_output=True, text=True, check=True).stdout
    return dict(line.split("=", 1) for line in out.splitlines())


class CompileCache(unittest.TestCase):
    def setUp(self):
        self.bin = tempfile.TemporaryDirectory()
        fake = Path(self.bin.name) / "sccache"
        fake.write_text('#!/bin/sh\necho "args=$*"; echo "target=${CARGO_TARGET_DIR-<unset>}"\n')
        fake.chmod(0o755)
        self.with_sccache = f"{self.bin.name}:/usr/bin:/bin"

    def tearDown(self):
        self.bin.cleanup()

    def test_sccache_on_path_becomes_the_compiler_wrapper(self):
        env = sourced_env(self.with_sccache)
        self.assertEqual(env["RUSTC_WRAPPER"], str(WRAPPER))

    def test_wrapper_hands_rustc_to_sccache_without_the_build_folder(self):
        out = subprocess.run([str(WRAPPER), "rustc", "--crate-name", "x"], capture_output=True, text=True, check=True,
                             env={"PATH": self.with_sccache, "CARGO_TARGET_DIR": "/srv/t", "CARGO_PKG_NAME": "x"}).stdout
        self.assertEqual(out.splitlines(), ["args=rustc --crate-name x", "target=<unset>"])

    def test_cache_folder_is_outside_tmp_and_size_is_capped(self):
        env = sourced_env(self.with_sccache)
        self.assertTrue(os.path.isabs(env["SCCACHE_DIR"]), env)
        self.assertFalse(env["SCCACHE_DIR"].startswith("/tmp"), env)
        self.assertRegex(env["SCCACHE_CACHE_SIZE"], r"^[0-9]+G$")

    def test_no_sccache_on_path_leaves_the_build_unwrapped(self):
        self.assertEqual(sourced_env("/usr/bin:/bin")["RUSTC_WRAPPER"], "<unset>")

    def test_caller_settings_win(self):
        env = sourced_env(self.with_sccache, RUSTC_WRAPPER="other", SCCACHE_DIR="/srv/c", SCCACHE_CACHE_SIZE="5G")
        self.assertEqual(env, {"RUSTC_WRAPPER": "other", "SCCACHE_DIR": "/srv/c", "SCCACHE_CACHE_SIZE": "5G"})

    def test_verify_sources_it_before_the_first_cargo_stage(self):
        text = VERIFY.read_text()
        at = text.find('source "$REPO_ROOT/scripts/compile-cache.sh"')
        self.assertNotEqual(at, -1, "scripts/verify.sh does not source scripts/compile-cache.sh")
        self.assertLess(at, text.find("exec cargo"))


if __name__ == "__main__":
    unittest.main()
