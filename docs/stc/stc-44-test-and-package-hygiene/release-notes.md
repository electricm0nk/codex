<!-- STC-44 INTERIM NOTES: placeholder for the tranche-44 cut. Replaced by the final notes at closure. -->

# Campaign Codex 0.44 — Test and Package Hygiene (interim)

## Summary

Tranche 44 is in progress. Its work is planned in `docs/stc/stc-44-test-and-package-hygiene/`: test-suite
speed and structure, the package-name guard, and the release process. This interim file only points the
release tooling at this tranche. No user-facing change ships with it.

## User-Visible Changes

- None yet. The tranche's changes are listed as cards in `docs/stc/stc-44-test-and-package-hygiene/kanban.md`.

## Defects Fixed

- None yet. Defects are reproduced and fixed by the cards in that kanban file.

## Operational Notes

- `docs/release/current-release.json` names tranche 44 and this file. `apps/desktop/package.json` is `0.44.0`.
- `python3 tools/release/resolve_release_notes.py --repo-root .` must exit 0 on this tree.

## Verification Evidence

- `python3 tools/release/resolve_release_notes.py --repo-root .` exits 0 and prints this file's path (run on this tree for card C2).
- The release tooling tests pass (run on this tree for card C2).

## Known Issues

- These notes are interim. Nothing in them is a release claim until the closure card replaces this file.

## Update Eligibility

- Not eligible. This is an interim pointer for tranche 44, not a published build.
