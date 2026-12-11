"""Local cargo builds use the same test profile as the PR check, in both cargo workspaces.

The PR check sets CARGO_PROFILE_* env vars; .cargo/config.toml at the repo root must carry the same
values, and no nearer config may override them for the desktop workspace (cargo reads the config of
the directory it runs in and every parent).
"""
import re, tomllib, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github/workflows/pr-tests.yml"
CONFIG = ROOT / ".cargo/config.toml"
DESKTOP = ROOT / "apps/desktop/src-tauri"


def ci_profile_env():
    """{(profile, key): value} from the PR check's CARGO_PROFILE_<PROFILE>_<KEY>: "v" lines."""
    found = {}
    for m in re.finditer(r'^\s*CARGO_PROFILE_(TEST|DEV)_(OPT_LEVEL|DEBUG):\s*"?([^"\s]+)"?\s*$',
                         WORKFLOW.read_text(), re.M):
        key = (m[1].lower(), m[2].lower().replace("_", "-"))
        # Every job in the PR check sets the block; they must agree, or there is no one value to match.
        assert found.setdefault(key, m[3]) == m[3], (key, found[key], m[3])
    return found


class LocalTestProfile(unittest.TestCase):
    def test_ci_sets_the_three_profile_values(self):
        self.assertEqual(set(ci_profile_env()),
                         {("test", "opt-level"), ("test", "debug"), ("dev", "debug")})

    def test_root_cargo_config_matches_ci(self):
        profile = tomllib.loads(CONFIG.read_text()).get("profile", {})
        for (name, key), value in ci_profile_env().items():
            with self.subTest(profile=name, key=key):
                self.assertEqual(str(profile.get(name, {}).get(key)), value)

    def test_no_nearer_config_overrides_the_desktop_workspace(self):
        d = DESKTOP
        while d != ROOT:
            for f in ("config.toml", "config"):
                self.assertFalse((d / ".cargo" / f).exists(), d / ".cargo" / f)
            d = d.parent


if __name__ == "__main__":
    unittest.main()
