# Cycle C1 — cycle_0 / Version 0.46.0, pointer, interim notes

- **Card ID:** C1   **Model:** sonnet   **RETRO_ACTOR:** stc46-c1
- **Commit SHA(s):** see `git log` for the commit named "C1"   **Base SHA:** c3535dcefae14ac38a6fee9e8b43d585585f23c8   **Lane / tree:** main / .worktrees/stc46-main
- **Files touched:** apps/desktop/package.json, package-lock.json, src-tauri/tauri.conf.json, src-tauri/Cargo.toml, src-tauri/Cargo.lock (codex-desktop entry), .github/workflows/publish-tester-release.yml (stamp 0.46.), apps/desktop/src/release/buildVersionTriple.test.ts (anchor), the 7 FIXTURE_FILES build-label fixtures (0.45.0-test to 0.46.0-test), docs/stc/current-release.json, release-notes.md, kanban.md, progress.md
- **FILES YOU OWN closure check:** `$PACKAGE/artifacts/cycle_0/c1/files_you_own.txt`. Re-grepped `0\.45\.[0-9]` under apps/desktop/src, src-tauri/src, the three version files and the workflow; every hit changed. The card text names `apps/desktop/src/releaseChecks/buildLabelFixtureFreshness.test.ts`, which does not exist at that path; it is `apps/desktop/src/release/...`-adjacent in the test list and its 7 FIXTURE_FILES were the files edited (its STALE_LABEL is a prior-bump literal and is unchanged).
- **Acceptance criterion (verbatim):** `node -p "require('./apps/desktop/package.json').version"` → `0.46.0`; `python3 tools/release/resolve_release_notes.py --repo-root .` → this package's `release-notes.md`; `cd apps/desktop && npm test -- buildVersionTriple buildLabelFixtureFreshness` passes.
- **RED:** `test "$(node -p "require('./apps/desktop/package.json').version")" = 0.46.0` exit 1, no output (equals lead's RED). The full acceptance command was not run on the pre-change tree; only this check was.
- **GREEN:** version prints `0.46.0`; resolver prints `docs/stc/stc-46-rule-packs/release-notes.md`; `scripts/run_tests.sh -- ... npm test` on guest test-01 printed `231/231 test files passed` (the name filter is ignored by run-tests.mjs, so the whole desktop suite ran, including both named tests).
- **Figures:** 231 test files — `npm test` in apps/desktop — whole desktop TS suite.
- **Row-count command output:** n/a, no row-counted artifact.
- **Tests added, with their inventory rows:** none added; two existing tests updated by value.
- **Saved-shape check:** n/a, no saved shape changed.
- **Names and content:** no game names, no book content, no key. `name-terms` stage not run (E0.1 not yet landed).
- **Build scope verified:** desktop TS suite on guest test-01 at the base SHA plus the uncommitted tree. No Rust compiled; Cargo.lock edited by hand on the one codex-desktop line (a version-only change).
- **Identifier audit:** not run as a command; the diff adds no identifiers.
- **Wired-integration four-check audit:** not run as commands; the diff has no shipping code, only version literals.
- **Read:** resolver output read; version printed.
- **Movement, four buckets:** n/a
- **Rulings and defaults applied:** none.
- **Does not cover:** a cargo build of apps/desktop/src-tauri (the Cargo.lock hand edit is unbuilt); the publish workflow at run time; fixture files outside the 7 listed.
- **Status:** complete
- **Retro events emitted:** none
- **Discovered cards:** none
- **Next-cycle plan:** E0.1.

## Addendum 2026-12-06: release-notes sections

- RED: `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-46-rule-packs/release-notes.md` exited 2 (7 required H2 sections missing).
- GREEN: same command exited 0 after the seven sections were added.
- Does not cover: the validator checks headings, order and non-empty bodies only; it does not check that the text is true, and the `check-release-manifest` CI job itself was not re-run here.
