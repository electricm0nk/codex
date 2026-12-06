---
canonical: true
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
target_version: 0.45.0
date: 2026-12-03
status: placeholder — C1 writes the interim notes; E7.2 writes the final notes
---

# STC-45 Release Notes

STC-45 INTERIM NOTES

Version 0.45.0 is set in `apps/desktop/package.json`, `apps/desktop/src-tauri/tauri.conf.json` and
`apps/desktop/src-tauri/Cargo.toml` (and the `codex-desktop` row of `Cargo.lock`). The release pointer
`docs/stc/current-release.json` names this file.

These are interim notes. No feature of this package has shipped yet; the final notes (E7.2) replace this text, remove
the sentinel line above and carry every figure with its command.

## Not in this release

The import and the rest of Starfinder moved to STC-47 (operator, 2026-12-05; `decisions.md §15`).

- A PCGen import can still end in "Import failed".
- An imported sheet does not agree with PCGen on every value: 10,735 differences at card E3.16
  (`cat tests/fixtures/pcg_characters/difference-count.txt`). The comparison still only goes down.
- Adventurer's Armory 2 and Melee Tactics Toolbox are not in.
- Drizzt Do'Urden is not in.
