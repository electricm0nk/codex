---
bundle_id: STC-46
slug: rule-packs
status: interim — C1 wrote these; E7.2 writes the final notes
---

# STC-46 Release Notes

STC-46 INTERIM NOTES

Version 0.46.0. The package is in progress; these notes are replaced by the final notes at E7.2.

## Summary

Interim notes for version 0.46.0. The branch so far adds a name guard verify stage, a `packs-full` verify stage and a new `codex-pack` crate that reads a rule-pack file. E7.2 writes the final notes.

## User-Visible Changes

None yet. No screen, print or save file has changed on this branch.

## Defects Fixed

None yet.

## Operational Notes

- A name guard verify stage scans changes for third-party names.
- A `packs-full` verify stage tests every crate under `crates/` except `codex-ingest`; the PR check runs it.
- The `codex-pack` crate reads a rule-pack file. Nothing in the app calls it yet.

## Verification Evidence

Interim. The baseline run is recorded in the C1 cycle receipt (`artifacts/cycle_0/C1_cycle_receipt.md`) and the E0.3 baseline. E7.2 lists the final figures, each with its command.

## Known Issues

These notes are interim and incomplete. The package is not launched.

## Update Eligibility

Not eligible. This is an in-progress interim note, not a release.
