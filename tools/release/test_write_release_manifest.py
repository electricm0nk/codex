#!/usr/bin/env python3
"""
Tests for the linux_deb support in scripts/release/write_release_manifest.py.

A package-installed (.deb) shell can only self-update when the published manifest carries the
.deb's identity, so the writer must emit `linux_deb` (and schema 1.2.0) whenever a .deb is staged,
and must keep emitting schema 1.1.0 manifests otherwise.

Run: python3 -m pytest tools/release/test_write_release_manifest.py -v
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import jsonschema

REPO_ROOT = Path(__file__).resolve().parents[2]
WRITER = REPO_ROOT / "scripts" / "release" / "write_release_manifest.py"
SCHEMA = json.loads((REPO_ROOT / "schemas" / "update" / "update-manifest.schema.json").read_text())
# The update-file schema compiled into installed 0.43 apps: the label required, in the old form.
# Pinned to the last commit before the label became optional (decisions.md section 20); it equals
# origin/develop's schema at that time. Needs full history (release-tooling-tests.yml fetch-depth 0).
INSTALLED_SCHEMA_COMMIT = "9a79fa331f9121deaa74e114387d6635b6beadee"
NOTES_REL = "notes/release-notes.md"

DEB_BYTES = b"deb-bytes-for-test"
NSIS_BYTES = b"nsis-installer-bytes-for-test"
BASE = "https://github.com/electricm0nk/codex/releases/download/alpha-v0.16.141-abcdef12"


def _stage() -> tuple[Path, Path]:
    root = Path(tempfile.mkdtemp(prefix="write-manifest-"))
    notes = root / NOTES_REL
    notes.parent.mkdir(parents=True)
    notes.write_text("## Summary\n\nreal\n")
    staging = root / "release-staging"
    staging.mkdir()
    (staging / "Codex_0.16.141_amd64.AppImage").write_bytes(b"appimage-bytes")
    (staging / "Codex_0.16.141_amd64.deb").write_bytes(DEB_BYTES)
    (staging / "Codex_0.16.141_x64-setup.exe").write_bytes(NSIS_BYTES)
    return root, staging


def _run(root: Path, staging: Path, *extra: str, install_kind: str = "any") -> subprocess.CompletedProcess:
    out = staging / "update-manifest.json"
    return subprocess.run(
        [
            sys.executable, str(WRITER),
            "--repo-root", str(root),
            "--channel", "alpha",
            "--tag", "alpha/v0.16.141-abcdef12",
            "--version", "0.16.141",
            "--source-branch", "develop",
            "--source-commit", "a" * 40,
            "--release-notes-path", NOTES_REL,
            "--appimage-name", "Codex_0.16.141_amd64.AppImage",
            "--appimage-path", str(staging / "Codex_0.16.141_amd64.AppImage"),
            "--appimage-url", f"{BASE}/Codex_0.16.141_amd64.AppImage",
            "--workflow", ".github/workflows/publish-tester-release.yml",
            "--run-id", "1",
            "--run-attempt", "1",
            "--release-notes-url", "https://raw.githubusercontent.com/electricm0nk/codex/" + "a" * 40 + "/" + NOTES_REL,
            "--min-supported-version", "0.0.0",
            "--appimage-install", "true",
            "--required-install-kind", install_kind,
            "--output", str(out),
            *extra,
        ],
        capture_output=True,
        text=True,
    )


def _deb_flags(staging: Path) -> list[str]:
    return [
        "--linux-deb-name", "Codex_0.16.141_amd64.deb",
        "--linux-deb-path", str(staging / "Codex_0.16.141_amd64.deb"),
        "--linux-deb-url", f"{BASE}/Codex_0.16.141_amd64.deb",
    ]


def _nsis_flags(staging: Path) -> list[str]:
    return [
        "--windows-nsis-name", "Codex_0.16.141_x64-setup.exe",
        "--windows-nsis-path", str(staging / "Codex_0.16.141_x64-setup.exe"),
        "--windows-nsis-url", f"{BASE}/Codex_0.16.141_x64-setup.exe",
    ]


class NotesLabelTests(unittest.TestCase):
    """0.44 and 0.45 write the old-form label as one fixed string so installed apps accept the file;
    the notes themselves come from the path the caller gives (the release pointer's), never the label."""

    def test_the_label_is_the_fixed_legacy_string_whatever_the_notes_path(self) -> None:
        root, staging = _stage()
        result = _run(root, staging)
        self.assertEqual(result.returncode, 0, result.stderr)
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(manifest["release_notes_path"], "docs/release/SD-16/release-notes.md")
        self.assertEqual(manifest["release_notes_hash"], hashlib.sha256((root / NOTES_REL).read_bytes()).hexdigest())

    def test_the_written_file_passes_the_schema_of_installed_apps_and_the_new_one(self) -> None:
        installed = json.loads(subprocess.run(
            ["git", "-C", str(REPO_ROOT), "show", f"{INSTALLED_SCHEMA_COMMIT}:schemas/update/update-manifest.schema.json"],
            capture_output=True, text=True, check=True).stdout)
        self.assertIn("release_notes_path", installed["required"])
        root, staging = _stage()
        for extra in ([], _deb_flags(staging), [*_deb_flags(staging), *_nsis_flags(staging)]):
            with self.subTest(extra=len(extra)):
                result = _run(root, staging, *extra)
                self.assertEqual(result.returncode, 0, result.stderr)
                manifest = json.loads((staging / "update-manifest.json").read_text())
                jsonschema.validate(manifest, installed)
                jsonschema.validate(manifest, SCHEMA)

    def test_the_release_id_is_any_string_in_the_schemas_and_the_writer_keeps_the_legacy_one(self) -> None:
        # decisions.md section 21 D-16: 0.44 drops the const; 0.44 and 0.45 still write the legacy id.
        channel = json.loads((REPO_ROOT / "schemas" / "update" / "channel-index.schema.json").read_text())
        for schema in (SCHEMA, channel):
            self.assertEqual(schema["properties"]["tranche_id"], {
                "type": "string", "description": schema["properties"]["tranche_id"]["description"]})
        root, staging = _stage()
        result = _run(root, staging)
        self.assertEqual(result.returncode, 0, result.stderr)
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(manifest["tranche_id"], "STC-CODEX-SD-16")
        jsonschema.validate({**manifest, "tranche_id": "any-release"}, SCHEMA)

    def test_a_missing_notes_file_is_refused(self) -> None:
        root, staging = _stage()
        (root / NOTES_REL).unlink()
        result = _run(root, staging)
        self.assertEqual(result.returncode, 2)
        self.assertIn("does not exist", result.stderr)


class WindowsNsisManifestTests(unittest.TestCase):
    """The Windows lane ships an NSIS installer (the MSI is not built), so that is what a Windows shell updates from."""

    def test_nsis_block_carries_the_real_hash_and_size_of_the_staged_installer(self) -> None:
        root, staging = _stage()
        result = _run(root, staging, *_nsis_flags(staging))
        self.assertEqual(result.returncode, 0, result.stderr)
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(
            manifest["windows_nsis"],
            {
                "name": "Codex_0.16.141_x64-setup.exe",
                "url": f"{BASE}/Codex_0.16.141_x64-setup.exe",
                "sha256": hashlib.sha256(NSIS_BYTES).hexdigest(),
                "size_bytes": len(NSIS_BYTES),
            },
        )

    def test_nsis_manifest_is_schema_1_3_0_with_windows_install_and_validates(self) -> None:
        root, staging = _stage()
        _run(root, staging, *_nsis_flags(staging))
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(manifest["schema_version"], "1.3.0")
        self.assertIs(manifest["eligibility"]["windows_install"], True)
        self.assertNotIn("deb_install", manifest["eligibility"])
        jsonschema.validate(manifest, SCHEMA)

    def test_deb_and_nsis_together_advertise_both_and_validate(self) -> None:
        root, staging = _stage()
        _run(root, staging, *_deb_flags(staging), *_nsis_flags(staging))
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(manifest["schema_version"], "1.3.0")
        self.assertIs(manifest["eligibility"]["deb_install"], True)
        self.assertIs(manifest["eligibility"]["windows_install"], True)
        jsonschema.validate(manifest, SCHEMA)

    def test_without_nsis_the_manifest_has_no_windows_fields(self) -> None:
        root, staging = _stage()
        _run(root, staging, *_deb_flags(staging))
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(manifest["schema_version"], "1.2.0")
        self.assertNotIn("windows_nsis", manifest)
        self.assertNotIn("windows_install", manifest["eligibility"])

    def test_partial_nsis_flags_are_rejected(self) -> None:
        root, staging = _stage()
        result = _run(root, staging, "--windows-nsis-name", "Codex_0.16.141_x64-setup.exe")
        self.assertEqual(result.returncode, 2)
        self.assertIn("complete triple", result.stderr)

    def test_a_non_exe_installer_name_is_rejected(self) -> None:
        root, staging = _stage()
        (staging / "setup.msi").write_bytes(b"x")
        result = _run(root, staging, "--windows-nsis-name", "setup.msi", "--windows-nsis-path", str(staging / "setup.msi"), "--windows-nsis-url", f"{BASE}/setup.msi")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(".exe", result.stderr)


class LinuxDebManifestTests(unittest.TestCase):
    def test_deb_block_carries_the_real_hash_and_size_of_the_staged_file(self) -> None:
        root, staging = _stage()
        result = _run(root, staging, *_deb_flags(staging))
        self.assertEqual(result.returncode, 0, result.stderr)
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(
            manifest["linux_deb"],
            {
                "name": "Codex_0.16.141_amd64.deb",
                "url": f"{BASE}/Codex_0.16.141_amd64.deb",
                "sha256": hashlib.sha256(DEB_BYTES).hexdigest(),
                "size_bytes": len(DEB_BYTES),
            },
        )

    def test_deb_manifest_is_schema_1_2_0_with_deb_install_and_validates(self) -> None:
        root, staging = _stage()
        _run(root, staging, *_deb_flags(staging))
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(manifest["schema_version"], "1.2.0")
        self.assertIs(manifest["eligibility"]["deb_install"], True)
        self.assertEqual(manifest["eligibility"]["required_install_kind"], "any")
        jsonschema.validate(manifest, SCHEMA)

    def test_without_a_deb_the_manifest_stays_1_1_0_and_has_no_deb_fields(self) -> None:
        root, staging = _stage()
        result = _run(root, staging)
        self.assertEqual(result.returncode, 0, result.stderr)
        manifest = json.loads((staging / "update-manifest.json").read_text())
        self.assertEqual(manifest["schema_version"], "1.1.0")
        self.assertNotIn("linux_deb", manifest)
        self.assertNotIn("deb_install", manifest["eligibility"])
        jsonschema.validate(manifest, SCHEMA)

    def test_partial_deb_flags_are_rejected(self) -> None:
        root, staging = _stage()
        result = _run(root, staging, "--linux-deb-name", "Codex_0.16.141_amd64.deb")
        self.assertEqual(result.returncode, 2)
        self.assertIn("complete triple", result.stderr)

    def test_missing_deb_file_is_rejected(self) -> None:
        root, staging = _stage()
        (staging / "Codex_0.16.141_amd64.deb").unlink()
        result = _run(root, staging, *_deb_flags(staging))
        self.assertEqual(result.returncode, 2)
        self.assertIn("does not exist", result.stderr)


if __name__ == "__main__":
    unittest.main()
