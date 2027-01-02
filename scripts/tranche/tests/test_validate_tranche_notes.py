"""
Tests for the tranche release-notes mechanical validator.

Doctrine (programs/codex/requirements/SD-16-feedback-loop-and-self-update-hardening):

  - Each tranche has a release manifest that explicitly binds:
        tranche_id          (e.g. "2.5")
        release_notes_path  (repo-relative path to release-notes.md)
        channel             (alpha | beta | stable)
  - The release-notes.md at that path must contain every required section
    heading (H2 level, exact match, in canonical order), and no section may be
    empty.
  - The validator MUST refuse to invent, fall back to defaults, or coerce
    partial inputs into success.
  - The release lane MUST NOT infer tranche_id from PR titles, branch names,
    or file paths alone; the manifest is the only source of truth.
  - The validator MUST exit non-zero on any failure and print a final JSON
    report line on stdout.

These tests pin that contract.
"""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]
VALIDATOR = REPO_ROOT / "scripts" / "tranche" / "validate-tranche-notes.py"


def _run_validator(*args: str, cwd: Path, validator: Path = VALIDATOR) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(validator), *args],
        cwd=cwd,
        capture_output=True,
        text=True,
    )


REQUIRED_SECTIONS = [
    "Summary",
    "User-Visible Changes",
    "Defects Fixed",
    "Operational Notes",
    "Verification Evidence",
    "Known Issues",
    "Update Eligibility",
]
# The package number the `since` values of these tests are checked against.
BUNDLE_LINE = f"bundle_id: STC-{7}"


def _write_release_notes(path: Path, body: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body, encoding="utf-8")


def _valid_notes_body() -> str:
    sections = "\n\n".join(f"## {name}\n\n- _placeholder line._" for name in REQUIRED_SECTIONS)
    return f"---\n{BUNDLE_LINE}\n---\n\n{sections}\n".replace(
        "## User-Visible Changes", _player_part([_change()]) + "\n## User-Visible Changes"
    )


def _change(**over) -> dict:
    return {"system": "pathfinder-1e", "since": "0.7", "text": "Every feat prints its rules text."} | over


def _player_part(changes) -> str:
    return f"## What changed for a player\n\n```json player-changes\n{json.dumps(changes)}\n```\n"


def _valid_manifest_yaml(tranche_id: str = "2.5") -> str:
    return textwrap.dedent(
        f"""\
        schema_version: v1
        tranche_id: "{tranche_id}"
        channel: "alpha"
        promotion_branch: "develop"
        release_notes_path: "release-notes.md"
        """
    )


class _Workspace:
    """Helper that builds a minimal repo-shaped fixture with a tranche manifest + notes."""

    def __init__(self, root: Path) -> None:
        self.root = root
        # Mirror the canonical validator location into the fixture.
        (root / "scripts" / "tranche").mkdir(parents=True, exist_ok=True)
        if VALIDATOR.exists():
            shutil.copy(VALIDATOR, root / "scripts" / "tranche" / "validate-tranche-notes.py")

    def write_manifest(
        self,
        *,
        tranche_id: str = "2.5",
        release_notes_path: str = "release-notes.md",
        channel: str = "alpha",
        promotion_branch: str = "develop",
        notes_subdir: str | None = None,
        spec_dir: str = "feedback-loop-and-self-update-hardening",
    ) -> Path:
        # Spec-domain directory layout: programs/codex/requirements/<spec_dir>/tranche-<id>/manifest.yaml
        mdir = (
            self.root
            / "programs"
            / "codex"
            / "requirements"
            / spec_dir
            / f"tranche-{tranche_id}"
        )
        mdir.mkdir(parents=True, exist_ok=True)
        manifest = mdir / "manifest.yaml"
        manifest.write_text(
            textwrap.dedent(
                f"""\
                schema_version: v1
                tranche_id: "{tranche_id}"
                channel: "{channel}"
                promotion_branch: "{promotion_branch}"
                release_notes_path: "{release_notes_path}"
                """
            ),
            encoding="utf-8",
        )
        # Notes are written at <tranche-dir>/release-notes.md by default, or under
        # <tranche-dir>/<notes_subdir>/release-notes.md when notes_subdir is provided.
        if notes_subdir is None:
            notes_path = mdir / "release-notes.md"
        else:
            notes_path = mdir / notes_subdir / "release-notes.md"
        _write_release_notes(notes_path, _valid_notes_body())
        return manifest


class ValidatorImportSmokeTest(unittest.TestCase):
    def test_validator_script_exists(self) -> None:
        self.assertTrue(
            VALIDATOR.exists(),
            f"Validator script missing at {VALIDATOR}",
        )


class ManifestValidationTest(unittest.TestCase):
    def test_valid_manifest_passes(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            ws = _Workspace(Path(td))
            manifest = ws.write_manifest()
            proc = _run_validator("--manifest", str(manifest), cwd=Path(td))
            self.assertEqual(
                proc.returncode,
                0,
                msg=f"expected success\nstdout:\n{proc.stdout}\nstderr:\n{proc.stderr}",
            )
            # Last non-empty line of stdout must be a JSON report.
            report_line = next(
                (ln for ln in reversed(proc.stdout.strip().splitlines()) if ln.strip()),
                "",
            )
            report = json.loads(report_line)
            self.assertEqual(report["status"], "ok")
            self.assertEqual(report["tranche_id"], "2.5")
            self.assertEqual(report["channel"], "alpha")
            self.assertEqual(report["required_sections_found"], REQUIRED_SECTIONS)

    def test_missing_required_section_fails(self) -> None:
        bad_body = _valid_notes_body().replace(
            "## Update Eligibility\n\n- _placeholder line._",
            "## Update Eligibility\n",
        )
        with tempfile.TemporaryDirectory() as td:
            ws = _Workspace(Path(td))
            manifest = ws.write_manifest()
            spec_dir = manifest.parent
            _write_release_notes(spec_dir / "release-notes.md", bad_body)
            proc = _run_validator("--manifest", str(manifest), cwd=Path(td))
            self.assertNotEqual(proc.returncode, 0)
            report_line = next(
                (ln for ln in reversed(proc.stdout.strip().splitlines()) if ln.strip()),
                "",
            )
            report = json.loads(report_line)
            self.assertEqual(report["status"], "error")
            self.assertTrue(
                any("empty" in e.lower() for e in report["errors"]),
                f"expected an 'empty section' error, got: {report['errors']}",
            )

    def test_missing_section_heading_fails(self) -> None:
        sections = REQUIRED_SECTIONS[:-1]
        bad_body = "\n\n".join(f"## {n}\n\n- _x_" for n in sections) + "\n"
        with tempfile.TemporaryDirectory() as td:
            ws = _Workspace(Path(td))
            manifest = ws.write_manifest()
            spec_dir = manifest.parent
            _write_release_notes(spec_dir / "release-notes.md", bad_body)
            proc = _run_validator("--manifest", str(manifest), cwd=Path(td))
            self.assertNotEqual(proc.returncode, 0)
            report_line = next(
                (ln for ln in reversed(proc.stdout.strip().splitlines()) if ln.strip()),
                "",
            )
            report = json.loads(report_line)
            self.assertEqual(report["status"], "error")
            self.assertTrue(
                any("Update Eligibility" in e for e in report["errors"]),
                f"expected missing-section error naming 'Update Eligibility', got: {report['errors']}",
            )

    def test_manifest_with_unknown_channel_fails(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            ws = _Workspace(Path(td))
            manifest = ws.write_manifest(channel="canary")
            proc = _run_validator("--manifest", str(manifest), cwd=Path(td))
            self.assertNotEqual(proc.returncode, 0)
            report_line = next(
                (ln for ln in reversed(proc.stdout.strip().splitlines()) if ln.strip()),
                "",
            )
            report = json.loads(report_line)
            self.assertTrue(
                any("channel" in e for e in report["errors"]),
                f"expected channel error, got: {report['errors']}",
            )

    def test_manifest_tranche_id_must_match_directory(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            bad_dir = _Workspace(Path(td)).write_manifest().parent
            bad_dir.mkdir(parents=True, exist_ok=True)
            bad_manifest = bad_dir / "manifest.yaml"
            bad_manifest.write_text(
                textwrap.dedent(
                    """\
                    schema_version: v1
                    tranche_id: "3.0"
                    channel: "alpha"
                    promotion_branch: "develop"
                    release_notes_path: "release-notes.md"
                    """
                ),
                encoding="utf-8",
            )
            _write_release_notes(bad_dir / "release-notes.md", _valid_notes_body())
            proc = _run_validator("--manifest", str(bad_manifest), cwd=Path(td))
            self.assertNotEqual(proc.returncode, 0)
            report_line = next(
                (ln for ln in reversed(proc.stdout.strip().splitlines()) if ln.strip()),
                "",
            )
            report = json.loads(report_line)
            self.assertTrue(
                any("directory" in e.lower() or "tranche" in e.lower() for e in report["errors"]),
                f"expected directory-mismatch error, got: {report['errors']}",
            )

    def test_release_notes_path_must_resolve_under_manifest_dir(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            ws = _Workspace(Path(td))
            manifest = ws.write_manifest(release_notes_path="../../../etc/passwd")
            proc = _run_validator("--manifest", str(manifest), cwd=Path(td))
            self.assertNotEqual(proc.returncode, 0)
            report_line = next(
                (ln for ln in reversed(proc.stdout.strip().splitlines()) if ln.strip()),
                "",
            )
            report = json.loads(report_line)
            self.assertTrue(
                any(
                    "release_notes_path" in e or "under" in e.lower() or "contain" in e.lower()
                    for e in report["errors"]
                ),
                f"expected release_notes_path containment error, got: {report['errors']}",
            )

    def test_release_notes_file_missing_fails(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            ws = _Workspace(Path(td))
            manifest = ws.write_manifest(release_notes_path="missing-release-notes.md")
            proc = _run_validator("--manifest", str(manifest), cwd=Path(td))
            self.assertNotEqual(proc.returncode, 0)
            report_line = next(
                (ln for ln in reversed(proc.stdout.strip().splitlines()) if ln.strip()),
                "",
            )
            report = json.loads(report_line)
            self.assertTrue(
                any("not found" in e.lower() or "missing" in e.lower() for e in report["errors"]),
                f"expected missing-file error, got: {report['errors']}",
            )

    def test_section_order_must_match_schema(self) -> None:
        reordered = list(REQUIRED_SECTIONS)
        reordered[0], reordered[1] = reordered[1], reordered[0]
        bad_body = "\n\n".join(f"## {n}\n\n- _x_" for n in reordered) + "\n"
        with tempfile.TemporaryDirectory() as td:
            ws = _Workspace(Path(td))
            manifest = ws.write_manifest()
            spec_dir = manifest.parent
            _write_release_notes(spec_dir / "release-notes.md", bad_body)
            proc = _run_validator("--manifest", str(manifest), cwd=Path(td))
            self.assertNotEqual(proc.returncode, 0)
            report_line = next(
                (ln for ln in reversed(proc.stdout.strip().splitlines()) if ln.strip()),
                "",
            )
            report = json.loads(report_line)
            self.assertTrue(
                any("order" in e.lower() for e in report["errors"]),
                f"expected order error, got: {report['errors']}",
            )


class PlayerPart(unittest.TestCase):
    """The program-readable player part: one block, three keys, player words, a build of this package."""

    def _report(self, body: str, game_system_rs: str | None = "") -> dict:
        """Check `body`. `game_system_rs` replaces the repo's system file: None = no such file."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            notes = root / "release-notes.md"
            _write_release_notes(notes, body)
            validator = VALIDATOR
            if game_system_rs != "":
                _Workspace(root)
                validator = root / "scripts" / "tranche" / VALIDATOR.name
                if game_system_rs is not None:
                    _write_release_notes(root / "src" / "rules_core" / "game_system.rs", game_system_rs)
            result = _run_validator("--release-notes-path", str(notes), cwd=root, validator=validator)
            report = json.loads(result.stdout.strip().splitlines()[-1])
            self.assertEqual(result.returncode == 0, report["status"] == "ok")
            return report

    def _with(self, part: str, **kw) -> dict:
        return self._report(_valid_notes_body().replace(_player_part([_change()]), part), **kw)

    def assertRefused(self, report: dict, reason: str) -> None:
        self.assertEqual(report["status"], "error")
        self.assertIn(reason, " ".join(report["errors"]))

    def test_good_parts_pass_and_are_counted(self) -> None:
        for changes in (
            [],
            [_change()],
            [_change(since="0.7.209"), _change(system="starfinder-1e")],
            [_change(system="all"), _change(system="rule-packs"), _change(text="x" * 300)],
        ):
            report = self._with(_player_part(changes))
            self.assertEqual((report["status"], report["player_changes"]), ("ok", len(changes)), report)

    def test_a_missing_doubled_or_misplaced_part_fails(self) -> None:
        good = _player_part([_change()])
        block = good.split("\n\n", 1)[1]
        for part in ("", good + good, good + block, "## What changed for a player\n\nSee above.\n"):
            self.assertRefused(self._with(part), "one '## What changed for a player' section")
        self.assertRefused(self._report(self._without_part() + "\n" + good), "between")

    def _without_part(self) -> str:
        return _valid_notes_body().replace(_player_part([_change()]), "")

    def test_an_unreadable_block_fails(self) -> None:
        good = _player_part([_change()])
        self.assertRefused(self._with(good.replace("}]", "},]")), "not JSON")
        self.assertRefused(self._with(_player_part({"changes": []})), "JSON list")

    def test_a_bad_entry_fails(self) -> None:
        for bad, reason in (
            ({"system": "pathfinder"}, "system must be"),
            ({"system": ["all"]}, "system must be"),
            ({"since": "0.6"}, "since must be"),
            ({"since": "next"}, "since must be"),
            ({"since": 0.7}, "since must be"),
            ({"text": ""}, "text must hold"),
            ({"text": "x" * 301}, "text must hold"),
            ({"text": 7}, "text must hold"),
            ({"text": f"Fixed CODEX-{7}."}, "player words"),
            ({"text": "As D-34 says."}, "player words"),
            ({"text": "Card E12.3 landed."}, "player words"),
            ({"text": "See docs/packs/README.md."}, "player words"),
            ({"text": "The `marks` list."}, "player words"),
            ({"text": "two\nlines"}, "player words"),
            ({"kind": "fix"}, "exactly the keys"),
        ):
            with self.subTest(bad):
                self.assertRefused(self._with(_player_part([_change(**bad)])), reason)
        self.assertRefused(self._with(_player_part(["text"])), "exactly the keys")

    def test_the_notes_need_a_package_number(self) -> None:
        self.assertRefused(self._report(_valid_notes_body().replace(BUNDLE_LINE, "")), "bundle_id")

    def test_system_ids_come_from_the_system_file(self) -> None:
        source = (
            "    pub const fn id(self) -> &'static str {\n        match self {\n"
            '            GameSystem::New => "new-system",\n        }\n    }\n'
        )
        part = _player_part([_change(system="new-system")])
        self.assertEqual(self._with(part, game_system_rs=source)["status"], "ok")
        self.assertRefused(self._with(_player_part([_change()]), game_system_rs=source), "system must be")
        for broken in (None, "// no ids\n", source.replace('"new-system"', "NEW_ID")):
            self.assertRefused(self._with(part, game_system_rs=broken), "game_system.rs")


if __name__ == "__main__":
    unittest.main()