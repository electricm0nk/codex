"""Linux builds link with mold, locally and in every Linux CI job that runs cargo; macOS and Windows do not.

.cargo/config.toml sets `-fuse-ld=mold` for the x86_64 Linux target only. A Linux CI job that builds must
either install mold, or (an ubuntu:22.04 container, whose gcc 11 has no `-fuse-ld=mold`) set
`RUSTFLAGS: ""`, which makes cargo ignore the config's target rustflags and link with the system linker.
"""
import re, tomllib, unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
CONFIG = ROOT / ".cargo/config.toml"
WORKFLOWS = ROOT / ".github/workflows"
LINUX = "x86_64-unknown-linux-gnu"
MOLD = "link-arg=-fuse-ld=mold"
CARGO_BUILD = re.compile(r"\bcargo (build|test)\b|tauri build")
INSTALLS_MOLD = re.compile(r"apt-get install[^\n]*(\\\n[^\n]*)*\bmold\b")


def cargo_jobs():
    """(workflow, job-id, job) for every job with a step that builds with cargo."""
    for wf in sorted(WORKFLOWS.glob("*.yml")):
        for name, job in (yaml.safe_load(wf.read_text()).get("jobs") or {}).items():
            runs = "\n".join(s.get("run", "") for s in job.get("steps", []))
            if CARGO_BUILD.search(runs):
                yield wf.name, name, job, runs


def container_image(job):
    c = job.get("container")
    return c.get("image") if isinstance(c, dict) else c


class FastLinker(unittest.TestCase):
    def test_config_links_linux_with_mold(self):
        target = tomllib.loads(CONFIG.read_text()).get("target", {})
        self.assertIn(MOLD, target.get(LINUX, {}).get("rustflags", []))

    def test_mold_is_set_for_the_linux_target_only(self):
        config = tomllib.loads(CONFIG.read_text())
        self.assertNotIn("rustflags", config.get("build", {}))
        for triple, table in config.get("target", {}).items():
            if triple != LINUX:
                self.assertNotIn(MOLD, table.get("rustflags", []), triple)

    def test_every_linux_cargo_job_installs_mold_or_opts_out(self):
        seen = 0
        for wf, name, job, runs in cargo_jobs():
            if "ubuntu" not in str(job.get("runs-on")):
                continue
            seen += 1
            with self.subTest(workflow=wf, job=name):
                if container_image(job) == "ubuntu:22.04":
                    self.assertEqual((job.get("env") or {}).get("RUSTFLAGS"), "")
                else:
                    self.assertRegex(runs, INSTALLS_MOLD)
        self.assertGreater(seen, 0)

    def test_macos_and_windows_jobs_unchanged(self):
        for wf, name, job, runs in cargo_jobs():
            if "ubuntu" in str(job.get("runs-on")):
                continue
            # A step guarded by `runner.os == 'Linux'` never runs on macOS or Windows.
            runs = "\n".join(
                s.get("run", "") for s in job.get("steps", []) if "runner.os == 'Linux'" not in str(s.get("if"))
            )
            with self.subTest(workflow=wf, job=name):
                self.assertNotIn("mold", runs)
                self.assertNotIn("RUSTFLAGS", job.get("env") or {})


if __name__ == "__main__":
    unittest.main()
