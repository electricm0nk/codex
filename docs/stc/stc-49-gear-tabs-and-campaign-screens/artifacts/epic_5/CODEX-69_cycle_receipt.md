# Cycle receipt: E5.2 Date column option

- **Card ID:** CODEX-69 (E5.2)
- **Status:** complete
- **Base:** `origin/tranche-49` at `06ba20718e`; branch `stc49/E5.2`.
- **Build scope:** through `scripts/run_tests.sh` (guest test-01): `cargo test --locked -p codex --lib campaign::` (67 passed, 0 failed, filter `campaign::`, denominator 3473 lib tests); `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml campaign_folder` (exit 0, compiles the edited literal; 0 tests matched that filter in the lib target); `cd apps/desktop && npm test -- campaign boundary/campaignFolder` (12/12 files, denominator = files whose path holds a word) and `npm run typecheck` (exit 0). Not the full check (AGENTS.md rule 10).
- **Files:** `src/campaign/mod.rs` (field `show_adventure_log_date`, `#[serde(default)]`, camelCase `showAdventureLogDate`); test in `src/campaign/folder.rs`; one-line field added to the snapshot literals in `folder.rs`, `maps.rs`, `wiki.rs`, `adventure_log.rs`, `migrate.rs`, `apps/desktop/src-tauri/src/campaign_folder.rs`; `apps/desktop/src/boundary/campaignFolder/types.ts`; `campaignFolderModel.ts` and `.test.ts`; `CreateCampaignScreen.tsx`; `EditCampaignScreen.tsx`. No new test file, so no inventory row.

## Test names, red then green
- Rust `campaign::folder::tests::campaign_date_column_option_defaults_off_and_round_trips`. RED: `error[E0609]: no field show_adventure_log_date on type CampaignFolderSnapshot` (does not compile, the stated RED). GREEN: passes (opens a campaign.json without the field as false; saves true and reads true).
- TS `campaignFolderModel.test.ts` case `testDateColumnOptionDefaultsOffAndIsSaved`: written after the code, **no red run was observed for it**. It checks the old file reads false, `withDateOption` (used by both dialogs' save) writes the value, and the Create dialog renders the check box unchecked.

## Audits
1 leaks: nothing. 2 no-stub: nothing. 3 name guard (diff vs `origin/tranche-49`): 0 hits (vs `origin/develop` it hits 1 line in other cards' content, which this card did not add). 4 wired: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`. 5 scope: see decisions below.

## Decisions made without the operator (needs-todd)
1. The new Rust field forces a one-line edit in snapshot literals in `maps.rs`, `wiki.rs`, `migrate.rs` and `folder.rs` (only `mod.rs` and `adventure_log.rs` are named in Lane C). Unavoidable for the code to compile.
2. TS field is optional (`showAdventureLogDate?: boolean`): a required field breaks `characterHub/PrintDialog.test.ts` (outside Lane C). Rust always writes it.

- **YouTrack:** Done (read back at the end).
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** none found by reading; rows that open the Create or Edit dialog now show one more check box. Not run (E6.2).
- **Does not cover:** the real window (layout of the check box, themes), the Edit dialog loading and saving through the real backend (only the pure helpers and the Create render are tested), the guest's tauri crate tests beyond compile, the date column itself (E5.4 reads the option).
