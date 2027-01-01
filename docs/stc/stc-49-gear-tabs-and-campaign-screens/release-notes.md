---
bundle_id: STC-49
slug: gear-tabs-and-campaign-screens
status: closure notes; written at E7.4 before the pull request; the PR check and the build after the merge are the final test evidence
---

# STC-49 Release Notes

Version 0.49.0. `origin/develop` held 0.47.0 when this card ran (`git show origin/develop:apps/desktop/package.json | grep '"version"'`),
so 0.49.0 is the higher value and stands; STC-48 had set no higher version on `origin/tranche-48` either.
If STC-48 merges with a different number, the higher one stays at the second merge (`decisions.md` D-30, D-31).

## Summary

STC-49 rebuilds the Gear screen into three tabs, moves the menu, and reworks the Campaign Manager and Adventure Log
screens. It is the package's own scope only; the PCGen import rows of STC-47 and the STC-48 packets are not in it.

## User-Visible Changes

Each line names the decision that holds it (`decisions.md`) and the card receipt under `artifacts/`.

- **Gear: Loadout, Pack, Stash (D-4, D-13).** Loadout shows what is worn, as a line figure with numbered slot dots and a
  slot table beside it (D-3); Pack shows the carried containers and their contents with weight and type columns that sort
  inside each container; Stash shows everything else. (CODEX-55 to 62.)
- **Wear and take off (D-5 to D-8).** A dropped item picks its own slot; a slot in use swaps; Ring uses the first empty
  place; hands are resolved by the item's needs. (CODEX-60.)
- **Pack icon and vault icon (D-9).** Buttons and drop zones that move the selected item into the carried container with
  the most room, or to the Stash. (CODEX-63.)
- **One-time move (D-10, D-11).** On opening the gear tabs, an item carried in no container (except a slotless wearable)
  moves to a container or the Stash, with a note listing each move. (CODEX-64.)
- **Stat block collapses (D-14).** A triangle folds the block into one line: HP, Initiative, AC, Encumbrance. (CODEX-67.)
- **Menu at the top left on every screen (D-15).** (CODEX-65.) **Open then Cancel returns to the open character (D-16).** (CODEX-66.)
- **Rule-pack characters (D-29).** Saved pack characters show in the Load list and open from there; Close before the save asks first. (CODEX-81.)
- **Campaign Manager (D-17).** A static display in place of the big button, an Open campaign button in the bottom bar. (CODEX-68.)
- **Adventure Log (D-18 to D-21).** A read-only view pane, Add, Edit, Delete in place of "+", a delete question, and a
  per-campaign option that shows the In-game date column. (CODEX-69, 70, 71.)

## Defects Fixed

- The Bio tab: a change of a Bio field did not refresh the weapons table. Fixed (CODEX-140).
- The Spells tab and the printed spell page: a manifester (for example a Psion) showed per-level known lines from the
  class table. Now the lines read `Power level N` (CODEX-141, CODEX-142).
- A development build read an empty corpus when an empty `data/corpus` folder was next to the binary. Fixed (CODEX-122).
- The equipment lookup is built one time per bundle, not one time per item (CODEX-139).
- A character picked on the Load list clears the mark "Load entered from a sheet", so Cancel after Close reaches the
  landing screen (CODEX-126).

## Operational Notes

### Saved-file change

`campaign.json` gains `showAdventureLogDate` (boolean, `#[serde(default)]`, so a file saved before this change reads as
false). Schema version is unchanged (2). Test: `campaign::folder::tests::campaign_date_column_option_defaults_off_and_round_trips`.
One command is added: `delete_adventure_log_entry`. Count by the `desktop-app.md` method: 186 at `tranche-49`, 185 on `origin/develop`.

### Version surfaces

0.47.0 to 0.49.0 in `apps/desktop/package.json`, `package-lock.json` (two places), `src-tauri/tauri.conf.json`,
`src-tauri/Cargo.toml`, the `codex-desktop` entry of `src-tauri/Cargo.lock`, the publish stamp in
`.github/workflows/publish-tester-release.yml`, the build-label fixtures (`git diff --stat HEAD~1 -- apps/desktop/src`)
and the minor-number anchor of `buildVersionTriple.test.ts`. The retirement dates for the legacy update-file label (`0.48`
in `schemas/update`, `scripts/package_name_guard.py`, `docs/architecture/release-pipeline.md`) are STC-48's to move: they
are not touched here.

## Verification Evidence

- The one full UI smoke ran: 289 of 289 rows green or manual, each with its head (`artifacts/epic_6/CODEX-73_cycle_receipt.md`, attempt 7).
- Closure scan E7.1 complete (`artifacts/epic_7/CODEX-74_cycle_receipt.md`); retrospective E7.2 (`docs/retro/gear-tabs-and-campaign-screens-retrospective.md`); sweep E7.3.
- No local full run, slow tier or release check for this card: AGENTS.md rule 10; the PR check (`.github/workflows/pr-tests.yml`) and the build after the merge run them.

## Known Issues

Found work for later packages carries the tag `next-package-intake` in YouTrack (for example CODEX-101, 135, 150). The
pull request check can still find faults this package did not run locally; none is known at the time of writing.

## Update Eligibility

Update eligibility is set at publish time by the release manifest (`tools/release/check_release_manifest.py`). This
document does not decide it. The repo keeps `0.49.0` until the publish workflow stamps `0.49.<run>`.
