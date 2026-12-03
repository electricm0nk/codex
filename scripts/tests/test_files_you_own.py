#!/usr/bin/env python3
"""Tests for scripts/files_you_own.py: a fixture repo, then three real producers named by past
`files-you-own-not-closed` incidents (each must list the file the incident named)."""
import os, subprocess, sys, tempfile, unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import files_you_own as F  # noqa: E402

FIXTURE = {
    "src/rules.rs": "pub fn pick_widget() {}\npub struct WidgetDto { pub id: u32 }\n",
    "src/caller.rs": "fn go() { pick_widget(); }\n",
    "src/producer.rs": "fn make() -> WidgetDto { WidgetDto { id: 1 } }\n",
    "src/main.rs": "mod rules;\ntauri::generate_handler![\n    other,\n    rules::pick_widget,\n];\n",
    "apps/desktop/src/boundary/widget.ts": "export type WidgetDto = { id: number };\n",
    "apps/desktop/scripts/ui-smoke/spec.json": '{"rows":[{"id":"x","target":"WidgetDto"}]}\n',
    "src/widget_test.rs": "fn t() { pick_widget(); }\n",
    "src/unrelated.rs": "fn nothing() {}\n",
}


def make_repo(root):
    subprocess.run(["git", "init", "-q", root], check=True)
    for rel, body in FIXTURE.items():
        p = Path(root, rel)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(body)
    subprocess.run(["git", "-C", root, "add", "."], check=True)


class Fixture(unittest.TestCase):
    def test_categories(self):
        with tempfile.TemporaryDirectory() as d:
            make_repo(d)
            got = F.closure(d, ["pick_widget", "WidgetDto"])
            self.assertIn("src/caller.rs", got["callers"])
            self.assertIn("src/main.rs", got["registrations"])
            self.assertIn("src/producer.rs", got["producers"])
            self.assertIn("apps/desktop/src/boundary/widget.ts", got["boundary"])
            self.assertIn("apps/desktop/scripts/ui-smoke/spec.json", got["ui-smoke"])
            self.assertIn("src/widget_test.rs", got["tests"])
            every = [f for v in got.values() for f in v]
            self.assertNotIn("src/unrelated.rs", every)
            self.assertEqual(len(every), len(set(every)), "a file lists in one category only")

    def test_unknown_symbol_fails(self):
        with tempfile.TemporaryDirectory() as d:
            make_repo(d)
            self.assertEqual(F.main(["--repo", d, "no_such_symbol_anywhere"]), 1)


class RealIncidents(unittest.TestCase):
    """symbol -> the file its incident named (docs/retro/events, recurrence_key files-you-own-not-closed)."""
    CASES = [
        ("creation_choice_picks", "apps/desktop/src-tauri/src/abilities.rs"),  # E3.20, E3.28
        ("LAYOUT_DIRS", "apps/desktop/src/campaign/campaignHelpModel.ts"),     # E6.5
        ("BUILD_CHANNEL", "apps/desktop/src-tauri/src/update/seed.rs"),        # E5.1
        ("TraitsSection", "apps/desktop/scripts/ui-smoke/spec.json"),          # E3.3
    ]

    def test_incident_files_are_listed(self):
        for sym, named in self.CASES:
            with self.subTest(sym=sym):
                got = F.closure(str(REPO), [sym])
                self.assertIn(named, [f for v in got.values() for f in v])


if __name__ == "__main__":
    unittest.main()
