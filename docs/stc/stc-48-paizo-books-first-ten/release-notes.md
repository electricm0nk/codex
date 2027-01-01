---
bundle_id: STC-48
slug: paizo-books-first-ten
status: closure notes; written at E5.4 before the pull request; the pull request check and the build after the merge are the final test evidence
---

# STC-48 Release Notes

Version 0.49.<build>. There is no 0.48. `origin/develop` holds 0.49.0 (`git show origin/develop:apps/desktop/src-tauri/tauri.conf.json | grep '"version"'`),
and this package changes no version file (`decisions.md` D-27). The build number tells its builds from the STC-49 builds.

## Summary

STC-48 adds ten PF books to the corpus, lets a rule pack carry a sheet PDF form, closes work the PCGen import left open,
fixes the Linux AppImage start on a host with a newer Wayland library, and retires old values in the update files.
Each line below names the card (CODEX-n) and the receipt under `artifacts/`.

## User-Visible Changes

- **Ten PF books (E1.1 to E1.10, CODEX-18 to CODEX-27).** Each book's feats, spells, equipment, races, classes and monsters
  that its receipt lists are in the corpus and reach the sheet. The books and their counts are in
  `artifacts/epic_1/E1.<n>_cycle_receipt.md`. One book (E1.4, CODEX-21) needed a companion lane; its 13 race rows reach the player.
- **A rule pack can carry a sheet PDF form (E6.1 to E6.8, CODEX-83 to 87, CODEX-132 to 134).** The pack ("Pack A") holds one form and a
  field map; Print fills the form and saves it. A form can use one widget, check boxes and check-box groups. Limits: pack 500 MiB,
  form 100 MiB, image 5 MB (receipts `E6-limit`, `E6.2`, `E6.3`). The checker refuses an unsafe form and a bad map. The example pack
  carries a small form (E6.5, E6.8).
- **PCGen import comparison closes (E7.1 to E7.11, CODEX-90 to 100).** The 436 difference rows STC-47 moved here
  (`docs/stc/stc-48-intake.md`) are worked in eleven packets: weapon and armour numbers, converter grants and gear weights and the load,
  importer choices, the comparison readers, casting numbers, speed and skill rows, the creature race on the sheet, same-name records
  in two books, and the review findings. The rows still open are named in `progress.md` ("DISCOVERED") and in each receipt.
- **Linux AppImage starts on a host with a newer Wayland library (E8.1, CODEX-171).** See Defects Fixed.

## Defects Fixed

- **The Linux AppImage showed a blank window on a host with Wayland 1.26 and Mesa 26.3 (CODEX-171).**
  Cause: the AppImage bundled `libwayland-client.so.0` from the build container (Wayland 1.20). The host graphics driver needs three
  symbols that library lacks (`wl_display_create_queue_with_name`, `wl_display_dispatch_queue_timeout`, `wl_fixes_interface`), so the
  driver did not load, WebKit could not make its EGL display, and the web process aborted.
  Fix: `tools/release/drop_host_libraries.py` runs after `tauri build` in `publish-tester-release.yml` and `linux-build-check.yml`. It removes
  the bundled `libwayland-client.so.0`, repacks the AppImage, and `--check` fails the build if the library is still inside. The menu entry
  (`apps/desktop/src-tauri/src/update/self_install.rs`) keeps a launch wrapper the user put around the AppImage path in `Exec`
  and repairs a stale entry. Tests: `update::self_install` (23 Rust tests, 5 new) and `tools/release/test_drop_host_libraries.py` (7 tests).
  Packaged build: Linux build check run 49918239885 at `b8d7bba22c` built `Codex_0.49.0_amd64.AppImage`
  (sha256 `292a4038319f6bfb1eb7b3ad6c817a29f158ed38e363fc1164f569a054afc90d`). In an Arch container (Wayland 1.26.0, Mesa 26.3.2, Xvfb, no GPU)
  the 0.49.197 release stayed blank after 300 s; the new file drew the home screen from the menu entry, from a direct start, after
  self-install and after a file replaced in place, and the menu opened. User data was unchanged after five starts.
  Source: `artifacts/epic_8/E8.1_release_handoff.md`.
- The found cards made during the run (CODEX-104 to CODEX-198) each have a receipt in `artifacts/found/` or an epic folder; the list is in `progress.md`.

## Operational Notes

- **Old update-file values are retired (E4.1, E4.2, CODEX-31, CODEX-32).** The operator ruled on 2026-12-20 that testers are on 0.45 or newer.
  The update file no longer carries `release_notes_path`; the release-line id is `codex-desktop`; the promotion id is `codex-promotion`;
  the feedback labels are `area:shell-update` and `controlled-defect`. An app older than 0.45 may not read a new update file.
  `python3 scripts/package_name_guard.py` has an empty legacy list. Receipts: `artifacts/epic_4/`.
- **Architecture docs.** `docs/architecture/corpus-ingest.md` ("How to onboard a book") and `docs/architecture/rules-data-tables.md`
  ("Adding a new book") say the real book path. The truth-up block is in `artifacts/receipts.md`.
- **Release notes path.** `docs/stc/current-release.json` names this file.

## Verification Evidence

The pull request check is the gate (`AGENTS.md` rule 10); it runs the workspace tests, the desktop tests, the slow tier, the typecheck and the
frontend tests. This package ran no release check. The receipts hold, per card: the failing test first, the picked tests at the card's
code state, the retro events and the audit output. Index: `progress.md` "Cycle log" and `artifacts/*/`. No run number of the pull request
check is written here; it exists only after the pull request is open.

## Known Issues

- The AppImage fix is not proved on a real CachyOS/Niri machine. The container proves the cause and the fix, not the operator's launcher.
- The in-app updater was not used: the update was proved with a file renamed over the install.
- Hardware drawing is not proved: the container has no GPU, so only software rendering was seen. A GPU failure with working software
  drawing is a separate report.
- A Linux host with no `libwayland-client.so.0` no longer starts the AppImage. Every major desktop installs it with its graphics stack.
- Rows still open and cards left on the board: `progress.md` "DISCOVERED" and `python3 scripts/retro.py summary --since 2026-12-13 --json` (`deferrals.open`).

## Update Eligibility

Apps on 0.45 or newer read the new update files. An app older than 0.45 is not supported by this package: it can fail to read the update file,
and its user installs the new build by hand. The update is for testers on the alpha channel; the channel manifest is
`docs/stc/stc-16/tranche-2.5/manifest.yaml`.
