// Update-manifest TS parser tests.
//
// Mirror of `parseChannelIndex.test.ts` against the manifest schema.
// The same fixtures drive both lanes (Python jsonschema and TypeScript
// ajv); the inlined raw JSON strings here are byte-for-byte identical
// to the corresponding files at `tests/fixtures/update/*.json`. The
// receipt comment cites the byte-for-byte verification.
//
// AV-SCH coverage provided here:
//   - AV-SCH-2: update-manifest schema exists and is used by shell tests.
//   - AV-SCH-3: signature reserved, null allowed (positive manifest fixture).
//   - AV-SCH-5: manifest locks `tranche_id` and `release_notes_path`.
//   - Notes label (decisions.md §20, DEF-5): `release_notes_path` is optional with no pattern; an
//     update file with the old-form label and one without it both parse. AV-SCH-6 (the label's
//     regex) is retired: the app reads the notes from `release_notes_url`, never from the label.
//   - AV-SCH-8: manifest_url regex; sanity asserted post-parse (channel-index side).

import { assert, assertEqual } from '../testSupport/asserts';
import { parseUpdateManifest } from './parseUpdateManifest';

const UPDATE_MANIFEST_JSON = `{
  "schema_version": "1.1.0",
  "channel": "alpha",
  "version": "0.0.0-alpha.20260704.1",
  "tag": "alpha/0.0.0-alpha.20260704.1",
  "tranche_id": "STC-CODEX-SD-16",
  "source_branch": "develop",
  "source_commit": "d94edcbfc2f3a6f428895eb9c3e504fc7a363ade",
  "release_notes_path": "docs/release/SD-16/release-notes.md",
  "release_notes_url": "https://raw.githubusercontent.com/electricm0nk/codex/develop/release-notes.md",
  "release_notes_hash": "0000000000000000000000000000000000000000000000000000000000000000",
  "linux_appimage": {
    "name": "codex_0.0.0-alpha.20260704.1_amd64.AppImage",
    "url": "https://github.com/electricm0nk/codex/releases/download/alpha/0.0.0-alpha.20260704.1/codex_0.0.0-alpha.20260704.1_amd64.AppImage",
    "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "size_bytes": 1
  },
  "workflow_provenance": {
    "workflow": ".github/workflows/publish-tester-release.yml",
    "run_id": 1,
    "run_attempt": 1
  },
  "eligibility": {
    "min_supported_version": "0.0.0-alpha.20260701.1",
    "appimage_install": true,
    "required_install_kind": "appimage"
  },
  "promotion_lineage": {
    "source_branch": "develop",
    "source_commit": "d94edcbfc2f3a6f428895eb9c3e504fc7a363ade",
    "promoted_at": "2026-07-04T08:45:00Z"
  },
  "signature": null
}`;

const MISSING_SIGNATURE_ALLOWED_JSON = UPDATE_MANIFEST_JSON.replace(
  /\n  },\n  "signature": null\n}/,
  '\n  }\n}',
);
const BAD_PATH_JSON = `{
  "schema_version": "1.1.0",
  "channel": "alpha",
  "version": "0.0.0-alpha.20260704.1",
  "tag": "alpha/0.0.0-alpha.20260704.1",
  "tranche_id": "STC-CODEX-SD-16",
  "source_branch": "develop",
  "source_commit": "d94edcbfc2f3a6f428895eb9c3e504fc7a363ade",
  "release_notes_path": "some/other/path/release-notes.md",
  "release_notes_url": "https://raw.githubusercontent.com/electricm0nk/codex/develop/some/other/path/release-notes.md",
  "release_notes_hash": "0000000000000000000000000000000000000000000000000000000000000000",
  "linux_appimage": {
    "name": "codex_0.0.0-alpha.20260704.1_amd64.AppImage",
    "url": "https://github.com/electricm0nk/codex/releases/download/alpha/0.0.0-alpha.20260704.1/codex_0.0.0-alpha.20260704.1_amd64.AppImage",
    "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "size_bytes": 1
  },
  "workflow_provenance": {
    "workflow": ".github/workflows/publish-tester-release.yml",
    "run_id": 1,
    "run_attempt": 1
  },
  "eligibility": {
    "min_supported_version": "0.0.0-alpha.20260701.1",
    "appimage_install": true,
    "required_install_kind": "appimage"
  },
  "promotion_lineage": {
    "source_branch": "develop",
    "source_commit": "d94edcbfc2f3a6f428895eb9c3e504fc7a363ade",
    "promoted_at": "2026-07-04T08:45:00Z"
  },
  "signature": null
}`;

// ---------- AV-SCH-2 ----------

export function test_av_sch_2_update_manifest_positive(): void {
  const result = parseUpdateManifest(UPDATE_MANIFEST_JSON);
  assert(
    result.ok,
    `update-manifest fixture must parse: ${JSON.stringify(result.ok ? null : result.errors)}`,
  );
  if (result.ok) {
    assertEqual(result.data.tranche_id, 'STC-CODEX-SD-16', 'AV-SCH-5: tranche_id must be canonical');
    assert(
      /^docs\/release\/[^/]+\/release-notes\.md$/.test(result.data.release_notes_path ?? ''),
      'AV-SCH-6: release_notes_path must match the canonical regex',
    );
    assert(result.data.linux_appimage.size_bytes >= 1, 'linux_appimage.size_bytes must be >= 1');
    assertEqual(
      result.data.workflow_provenance.run_attempt,
      1,
      'workflow_provenance.run_attempt must round-trip as a number',
    );
    assertEqual(
      result.data.eligibility.appimage_install,
      true,
      'eligibility.appimage_install must round-trip as a boolean',
    );
  }
}

// ---------- AV-SCH-3 ----------

export function test_av_sch_3_update_manifest_signature_missing_accepted(): void {
  const result = parseUpdateManifest(MISSING_SIGNATURE_ALLOWED_JSON);
  assert(
    result.ok,
    `missing-signature-allowed manifest must parse: ${JSON.stringify(
      result.ok ? null : result.errors,
    )}`,
  );
  if (result.ok) {
    assertEqual(
      result.data.signature,
      undefined,
      'AV-SCH-3: signature may be omitted; missing signature must round-trip as undefined',
    );
  }
}

// ---------- AV-SCH-5 ----------

export function test_av_sch_5_manifest_tranche_id_and_path_locked_at_parse(): void {
  const result = parseUpdateManifest(UPDATE_MANIFEST_JSON);
  assert(result.ok, 'positive manifest must parse');
  if (result.ok) {
    assertEqual(
      result.data.tranche_id,
      'STC-CODEX-SD-16',
      `tranche_id must be STC-CODEX-SD-16 (got ${result.data.tranche_id})`,
    );
    assertEqual(
      result.data.release_notes_path,
      'docs/release/SD-16/release-notes.md',
      `release_notes_path must be canonical (got ${result.data.release_notes_path})`,
    );
  }
}

// ---------- Notes label: optional, no pattern (decisions.md §20) ----------

// The same positive file with the label line removed: the shape 0.47 writes.
const WITHOUT_NOTES_LABEL_JSON = UPDATE_MANIFEST_JSON.split('\n')
  .filter((line) => !line.includes('release_notes_path'))
  .join('\n');

export function test_update_file_with_the_old_form_notes_label_parses(): void {
  const result = parseUpdateManifest(UPDATE_MANIFEST_JSON);
  assert(result.ok, `update file with the old-form label must parse: ${JSON.stringify(result.ok ? null : result.errors)}`);
  if (result.ok) {
    assertEqual(result.data.release_notes_path, 'docs/release/SD-16/release-notes.md', 'old-form label round-trips');
  }
}

export function test_update_file_without_the_notes_label_parses(): void {
  assert(!WITHOUT_NOTES_LABEL_JSON.includes('release_notes_path'), 'fixture must drop the label');
  const result = parseUpdateManifest(WITHOUT_NOTES_LABEL_JSON);
  assert(result.ok, `update file without the label must parse: ${JSON.stringify(result.ok ? null : result.errors)}`);
  if (result.ok) {
    assertEqual(result.data.release_notes_path, undefined, 'absent label stays absent');
  }
}

export function test_any_notes_label_value_parses(): void {
  const result = parseUpdateManifest(BAD_PATH_JSON);
  assert(result.ok, `a label outside the old form must parse: ${JSON.stringify(result.ok ? null : result.errors)}`);
}

// ---------- Invalid JSON input sanity ----------

export function test_parseUpdateManifest_invalid_json_returns_typed_error(): void {
  const result = parseUpdateManifest('{not valid json');
  assert(!result.ok, 'invalid JSON input must NOT parse');
  if (!result.ok) {
    assert(result.errors.length >= 1, 'invalid JSON input must surface at least one ErrorObject');
  }
}

// ---------- Optional Windows MSI artifact identity ----------

const WINDOWS_MSI_MANIFEST_JSON = `{
  "schema_version": "1.1.0",
  "channel": "alpha",
  "version": "0.0.0-alpha.20260711.1",
  "tag": "alpha/0.0.0-alpha.20260711.1",
  "tranche_id": "STC-CODEX-SD-16",
  "source_branch": "develop",
  "source_commit": "d94edcbfc2f3a6f428895eb9c3e504fc7a363ade",
  "release_notes_path": "docs/release/SD-16/release-notes.md",
  "release_notes_url": "https://raw.githubusercontent.com/electricm0nk/codex/develop/release-notes.md",
  "release_notes_hash": "0000000000000000000000000000000000000000000000000000000000000000",
  "linux_appimage": {
    "name": "codex_0.0.0-alpha.20260711.1_amd64.AppImage",
    "url": "https://github.com/electricm0nk/codex/releases/download/alpha/0.0.0-alpha.20260711.1/codex_0.0.0-alpha.20260711.1_amd64.AppImage",
    "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "size_bytes": 1
  },
  "windows_msi": {
    "name": "Codex_0.0.0-alpha.20260711.1_x64_en-US.msi",
    "url": "https://github.com/electricm0nk/codex/releases/download/alpha/0.0.0-alpha.20260711.1/Codex_0.0.0-alpha.20260711.1_x64_en-US.msi",
    "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "size_bytes": 1
  },
  "workflow_provenance": {
    "workflow": ".github/workflows/publish-tester-release.yml",
    "run_id": 1,
    "run_attempt": 1
  },
  "eligibility": {
    "min_supported_version": "0.0.0-alpha.20260701.1",
    "appimage_install": true,
    "required_install_kind": "appimage"
  },
  "promotion_lineage": {
    "source_branch": "develop",
    "source_commit": "d94edcbfc2f3a6f428895eb9c3e504fc7a363ade",
    "promoted_at": "2026-07-11T08:45:00Z"
  },
  "signature": null
}`;

const MACOS_DMG_MANIFEST_JSON = `{
  "schema_version": "1.1.0",
  "channel": "alpha",
  "version": "0.0.0-alpha.20260711.1",
  "tag": "alpha/0.0.0-alpha.20260711.1",
  "tranche_id": "STC-CODEX-SD-16",
  "source_branch": "develop",
  "source_commit": "d94edcbfc2f3a6f428895eb9c3e504fc7a363ade",
  "release_notes_path": "docs/release/SD-16/release-notes.md",
  "release_notes_url": "https://raw.githubusercontent.com/electricm0nk/codex/develop/release-notes.md",
  "release_notes_hash": "0000000000000000000000000000000000000000000000000000000000000000",
  "linux_appimage": {
    "name": "codex_0.0.0-alpha.20260711.1_amd64.AppImage",
    "url": "https://github.com/electricm0nk/codex/releases/download/alpha/0.0.0-alpha.20260711.1/codex_0.0.0-alpha.20260711.1_amd64.AppImage",
    "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "size_bytes": 1
  },
  "macos_dmg": {
    "name": "Codex_0.0.0-alpha.20260711.1_universal.dmg",
    "url": "https://github.com/electricm0nk/codex/releases/download/alpha/0.0.0-alpha.20260711.1/Codex_0.0.0-alpha.20260711.1_universal.dmg",
    "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "size_bytes": 1
  },
  "workflow_provenance": {
    "workflow": ".github/workflows/publish-tester-release.yml",
    "run_id": 1,
    "run_attempt": 1
  },
  "eligibility": {
    "min_supported_version": "0.0.0-alpha.20260701.1",
    "appimage_install": true,
    "required_install_kind": "appimage"
  },
  "promotion_lineage": {
    "source_branch": "develop",
    "source_commit": "d94edcbfc2f3a6f428895eb9c3e504fc7a363ade",
    "promoted_at": "2026-07-11T08:45:00Z"
  },
  "signature": null
}`;

export function test_windows_msi_block_optional_and_typed(): void {
  const result = parseUpdateManifest(WINDOWS_MSI_MANIFEST_JSON);
  assert(
    result.ok,
    `manifest with optional windows_msi must parse: ${JSON.stringify(result.ok ? null : result.errors)}`,
  );
  if (result.ok && result.data.windows_msi !== undefined) {
    assertEqual(
      result.data.windows_msi.name,
      'Codex_0.0.0-alpha.20260711.1_x64_en-US.msi',
      'windows_msi.name must round-trip',
    );
    assertEqual(result.data.windows_msi.size_bytes, 1, 'windows_msi.size_bytes must round-trip');
  } else if (result.ok) {
    assert(false, 'windows_msi must be present in this fixture');
  }
  if (result.ok) {
    assertEqual(result.data.schema_version, '1.1.0', 'schema_version must round-trip as 1.1.0');
  }
}

export function test_macos_dmg_block_optional_and_typed(): void {
  const result = parseUpdateManifest(MACOS_DMG_MANIFEST_JSON);
  assert(
    result.ok,
    `manifest with optional macos_dmg must parse: ${JSON.stringify(result.ok ? null : result.errors)}`,
  );
  if (result.ok && result.data.macos_dmg !== undefined) {
    assertEqual(
      result.data.macos_dmg.name,
      'Codex_0.0.0-alpha.20260711.1_universal.dmg',
      'macos_dmg.name must round-trip',
    );
    assertEqual(result.data.macos_dmg.size_bytes, 1, 'macos_dmg.size_bytes must round-trip');
  } else if (result.ok) {
    assert(false, 'macos_dmg must be present in this fixture');
  }
}

const LINUX_DEB_MANIFEST_JSON = UPDATE_MANIFEST_JSON.replace('"schema_version": "1.1.0"', '"schema_version": "1.2.0"')
  .replace(
    '"workflow_provenance": {',
    `"linux_deb": {
    "name": "Codex_0.16.140_amd64.deb",
    "url": "https://github.com/electricm0nk/codex/releases/download/alpha-v0.16.140-157873a6/Codex_0.16.140_amd64.deb",
    "sha256": "8a603c709ef6a39aabe9a1869bb4be8d93feef9ad5729123e5831f2ff6d168de",
    "size_bytes": 27163196
  },
  "workflow_provenance": {`,
  )
  .replace('"appimage_install": true,', '"appimage_install": true,\n    "deb_install": true,')
  .replace('"required_install_kind": "appimage"', '"required_install_kind": "any"');

export function test_linux_deb_block_optional_and_typed(): void {
  const result = parseUpdateManifest(LINUX_DEB_MANIFEST_JSON);
  assert(
    result.ok,
    `manifest 1.2.0 with linux_deb must parse: ${JSON.stringify(result.ok ? null : result.errors)}`,
  );
  if (result.ok) {
    assertEqual(result.data.linux_deb?.name, 'Codex_0.16.140_amd64.deb', 'linux_deb.name must round-trip');
    assertEqual(result.data.eligibility.deb_install, true, 'eligibility.deb_install must round-trip');
  }
}

export function test_linux_deb_block_rejects_missing_sha256(): void {
  const broken = LINUX_DEB_MANIFEST_JSON.replace(/"sha256": "8a603c[0-9a-f]+",\n\s*/, '');
  assert(broken !== LINUX_DEB_MANIFEST_JSON, 'fixture mutation must change the document');
  assert(!parseUpdateManifest(broken).ok, 'a linux_deb block without sha256 must be rejected');
}

const WINDOWS_NSIS_MANIFEST_JSON = UPDATE_MANIFEST_JSON.replace('"schema_version": "1.1.0"', '"schema_version": "1.3.0"')
  .replace(
    '"workflow_provenance": {',
    `"windows_nsis": {
    "name": "Codex_0.16.140_x64-setup.exe",
    "url": "https://github.com/electricm0nk/codex/releases/download/alpha-v0.16.140-157873a6/Codex_0.16.140_x64-setup.exe",
    "sha256": "9b603c709ef6a39aabe9a1869bb4be8d93feef9ad5729123e5831f2ff6d168de",
    "size_bytes": 71000000
  },
  "workflow_provenance": {`,
  )
  .replace('"appimage_install": true,', '"appimage_install": true,\n    "windows_install": true,');

export function test_windows_nsis_block_optional_and_typed(): void {
  const result = parseUpdateManifest(WINDOWS_NSIS_MANIFEST_JSON);
  assert(result.ok, `manifest 1.3.0 with windows_nsis must parse: ${JSON.stringify(result.ok ? null : result.errors)}`);
  if (result.ok) {
    assertEqual(result.data.windows_nsis?.name, 'Codex_0.16.140_x64-setup.exe', 'windows_nsis.name must round-trip');
    assertEqual(result.data.eligibility.windows_install, true, 'eligibility.windows_install must round-trip');
  }
}

export function test_windows_nsis_block_rejects_missing_sha256(): void {
  const broken = WINDOWS_NSIS_MANIFEST_JSON.replace(/"sha256": "9b603c[0-9a-f]+",\n\s*/, '');
  assert(broken !== WINDOWS_NSIS_MANIFEST_JSON, 'fixture mutation must change the document');
  assert(!parseUpdateManifest(broken).ok, 'a windows_nsis block without sha256 must be rejected');
}

export function test_manifest_1_1_0_without_linux_deb_still_parses(): void {
  assert(parseUpdateManifest(UPDATE_MANIFEST_JSON).ok, 'pre-1.2.0 manifests must keep validating');
}

function run(): void {
  test_av_sch_2_update_manifest_positive();
  test_av_sch_3_update_manifest_signature_missing_accepted();
  test_av_sch_5_manifest_tranche_id_and_path_locked_at_parse();
  test_update_file_with_the_old_form_notes_label_parses();
  test_update_file_without_the_notes_label_parses();
  test_any_notes_label_value_parses();
  test_parseUpdateManifest_invalid_json_returns_typed_error();
  test_windows_msi_block_optional_and_typed();
  test_macos_dmg_block_optional_and_typed();
  test_linux_deb_block_optional_and_typed();
  test_linux_deb_block_rejects_missing_sha256();
  test_manifest_1_1_0_without_linux_deb_still_parses();
  test_windows_nsis_block_optional_and_typed();
  test_windows_nsis_block_rejects_missing_sha256();
  console.log('parseUpdateManifest.test.ts: 14/14 AV-SCH-* + notes label + Windows MSI + macOS DMG + Linux deb assertions passed');
}

run();
