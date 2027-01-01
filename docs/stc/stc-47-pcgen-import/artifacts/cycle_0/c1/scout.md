# C1 scout (run A2)
SHA read: b90d931ccca8757ef2c996784e54ed655d523e51 (origin/tranche-47); card branch origin/stc47/c1 = be845621068cd89e83b9cd39a759c8237267051b (not an ancestor of tranche-47; 8 files differ).
Base check: b7de7a56a5 is an ancestor of origin/tranche-47: yes.
Kanban row C1 at that SHA: `todo`, depends C0 `complete`.

## What moved (command: git show/grep at origin/tranche-47)
All card claims are already satisfied at tranche-47 (commit 443fe9a425 landed C1's work), so the card's RED no longer reproduces there:
- package.json, tauri.conf.json, Cargo.toml, package-lock.json (both lines), Cargo.lock codex-desktop: all 0.47.0 (was 0.46.0)
- publish-tester-release.yml:129 VERSION="0.47.${GITHUB_RUN_NUMBER}"
- buildVersionTriple.test.ts:79 startsWith('0.47.')
- 7 fixture files carry 0.47.0-test (git grep -c, 7 files), none 0.46.0-test
- current-release.json: tranche 47, notes_path docs/stc/stc-47-pcgen-import/release-notes.md
- release-notes.md: sentinel STC-47 INTERIM NOTES + 7 H2 sections
- retirement grep (card's acceptance pattern, excluding docs/stc, docs/retro): 0 lines (was 23)
So 7 claim groups moved (all to done).

## Still true / differences on stc47/c1
stc47/c1 differs from tranche-47 by: buildLabelFixtureFreshness.test.ts, release-pipeline.md, write_release_manifest.py, update-manifest.schema.json, receipt, verify.json, decisions.md, progress.md, release-notes.md, and deletion of npm_test.log (D-26 says no rewrite needed; never commit raw logs). Re-check by: git diff --stat origin/tranche-47 origin/stc47/c1.

## RED command
The lead's RED (version=0.47.0 && resolver && grep=0) exits 0 now at tranche-47; it only failed pre-C1. Does not reproduce: expected, per lead note.

## File list
Parts 1 and 2 files from the card; docs/stc/current-release.json; release-notes.md.

## Open questions (D-14 default: take decisions.md default, log it)
- Kanban row still `todo` at tranche-47 though the code is in: fold/close stage should set it; default: leave to close stage.
- Acceptance npm clause: D-30 form `npm ci && npm test` via run_tests.sh.
Not run: any cargo/npm/unittest (scout is read-only).
