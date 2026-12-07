# C1 scout
SHA read: 3bdb823931fd204b0c7d9a82555ac66969533dd6 (origin/tranche-47; ancestor check of b7de7a56a5 OK). No STC-45 scout plan read (none named).
Dependencies: C0 complete in kanban; C1 todo.

## Holds (all verified by git grep/show at that SHA)
- Retirement grep (acceptance regex, excl docs/stc, docs/retro): 23 lines in 8 files: package_name_guard.py 6, package_name_guard_baseline.json 6, write_release_manifest.py 3, test_package_name_guard.py 3, release-pipeline.md 2, update-manifest.schema.json 1, channel-index.schema.json 1, parseUpdateManifest.test.ts:163 1. Card says 22 in 7 files + 1.
- Versions 0.46.0: package.json:4, tauri.conf.json:4, Cargo.toml:3, package-lock.json lines 3 and 9, Cargo.lock codex-desktop at line 709 (other crates carry 0.47.0 already; edit only the line after name = "codex-desktop").
- publish-tester-release.yml:129 VERSION="0.46.${GITHUB_RUN_NUMBER}"; buildVersionTriple.test.ts:79 startsWith('0.46.') (message says minor=46).
- 0.46.0-test in 7 FIXTURE_FILES, 11 occurrences (operatorTriage 2, makeSurface 2, loadTesterWorkbenchSurface 2, createWorkbenchStatus 2, bug 1, enhancement 1, evidence 1). The 7 listed paths match the card.
- docs/stc/current-release.json: tranche 46, notes_path stc-46 release-notes; channel_manifest key stays.
- Resolver prints the notes_path from the pointer; fails if file has markers "Populated at closure"/"Pre-population placeholder" or tranche disagrees with package.json.
- LEGACY_WIRE_VALUES block is 6 lines; commit 354fa5e310 exists.

## Moved / needs care
- P/release-notes.md is a 9-line placeholder (bundle_id, slug, status line); no H2 sections. Must write sentinel "STC-47 INTERIM NOTES" plus the 7 non-empty H2s in order: Summary, User-Visible Changes, Defects Fixed, Operational Notes, Verification Evidence, Known Issues, Update Eligibility (validate-tranche-notes.py REQUIRED_SECTIONS). STC-46's notes show the layout (sentinel at line 9).
- Sentence edits beyond the grep: release-pipeline.md:175 also says "in 0.44, 0.45 and 0.46 ... 0.47 stops writing it" and :196 "stay through 0.46 and retire in 0.47" -> should read 0.47 / 0.48 consistently (the "through 0.46" text does not match the acceptance regex; edit it by hand so the doc is not self-contradictory). Same for write_release_manifest.py comment lines 63/66 and any "0.46" nearby (read in full before editing).
- package_name_guard_baseline.json holds line-keyed/text-keyed entries: after editing package_name_guard.py text, regenerate or hand-edit the baseline so `package_name_guard.py --baseline` exits 0; run test_package_name_guard.py.
- Cargo.lock edit by name only; `cargo metadata --locked` must pass.
- Card's "this tree lacks STC-46 redaction fix": files_you_own.txt stores counts only.

Claims moved: 0 of the card's figures (22+1=23 reconciles). Doc-only extra: 2 sentences in release-pipeline.md and 2 comment lines to read in context.

## File list
apps/desktop/package.json, package-lock.json, src-tauri/{tauri.conf.json,Cargo.toml,Cargo.lock}; .github/workflows/publish-tester-release.yml; apps/desktop/src/release/buildVersionTriple.test.ts; 7 FIXTURE_FILES; apps/desktop/src/update/parseUpdateManifest.test.ts; scripts/package_name_guard.py, package_name_guard_baseline.json, release/write_release_manifest.py, tests/test_package_name_guard.py; docs/architecture/release-pipeline.md; schemas/update/{update-manifest,channel-index}.schema.json (description text only); docs/stc/current-release.json; docs/stc/stc-47-pcgen-import/release-notes.md; docs/testing only if a test row changes (none expected).

## RED command (lead's)
test "$(node -p "require('./apps/desktop/package.json').version")" = 0.47.0 && ...resolver... && grep count = 0 ; exit 1 today (version 0.46.0, resolver prints stc-46 path, grep 23).

## Open questions (D-14 default)
- Whether to reword "0.44, 0.45 and 0.46" lists in release-pipeline.md: default per D-14 take the minimal consistent edit (0.44 to 0.47 stops -> 0.48), log it.
