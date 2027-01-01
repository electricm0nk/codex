# Cycle receipt: E5.3 Delete a recap, backend

- **Card ID:** CODEX-70 (E5.3)
- **Status:** complete
- **Base:** `origin/tranche-49` at `d27099e44a`; branch `stc49/E5.3`; code commit `0eb19362b9` (before the landing rebase).
- **Build scope:** through `scripts/run_tests.sh` (ran here: test-01 and test-02 both held), `CARGO_TARGET_DIR=$HOME/cargo-target/stc49-E5.3`:
  - `cargo test --locked -p codex --lib campaign::adventure_log`: exit 0, 7 passed, 0 failed (filter `campaign::adventure_log`; 3468 lib tests filtered out).
  - `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml campaign_folder`: exit 0; `src/main.rs` unit target 19 passed, 0 failed (1673 filtered out); the integration targets matched 0 tests. This build compiles `main.rs`, so the handler registration compiles.
  - `bash -c 'cd apps/desktop && npm test -- boundary/campaignFolder && npm run typecheck'`: exit 0; 1/1 test files passed (denominator = files whose path holds `boundary/campaignFolder`); `tsc --noEmit` exit 0.
  - Not the full check (AGENTS.md rule 10; the PR check runs it).
- **Files:** `src/campaign/adventure_log.rs` (`delete_entry` + 2 tests), `apps/desktop/src-tauri/src/campaign_folder.rs` (command `delete_adventure_log_entry` + 1 test), `apps/desktop/src-tauri/src/main.rs` (import + one handler line), `apps/desktop/src/boundary/campaignFolder/adventureLog.ts` (`deleteAdventureLogEntry`), `campaignFolder.test.ts` (one more no-runtime case), `docs/testing/test-inventory.tsv` (existing row: "ten" boundary calls -> "eleven", counted by `grep -c 'messageOf(() =>' apps/desktop/src/boundary/campaignFolder/campaignFolder.test.ts` = 11) and the rendered `.md`. No new test file.

## What it does
`delete_entry(dir, rel)` opens the campaign (`folder::open`), resolves `rel` with `folder::relative` (refuses empty, absolute, any `..`, a link that leaves the folder), then requires exactly two parts `Adventure Log/<name>.md` (the files `list` returns), then `symlink_metadata` must say a regular file (a folder or a link is refused, never followed), then `remove_file`. Nothing else is touched; attached pictures stay (D-21).

## Test names, red then green
- `campaign::adventure_log::tests::adventure_log_delete_entry_removes_that_file_only`: deletes one of two entries; `list` shows only the other; every other file of the campaign (campaign.json, the other entry, `Attachments/map.png`, the layout files) is byte-identical (whole-folder map of path -> bytes).
- `campaign::adventure_log::tests::adventure_log_delete_entry_refuses_paths_that_are_not_an_entry`: 12 paths refused, and after each the whole campaign folder is byte-identical: `campaign.json`, `Wiki/NPCs/Ameiko.md`, `Adventure Log/../campaign.json`, `Adventure Log/../Adventure Log/<entry>.md`, `../<file outside the campaign>`, the absolute path of a real entry, `Adventure Log`, `Adventure Log/Old.md` (a folder), `Adventure Log/notes.txt`, `Adventure Log/missing.md`, `""`, `Adventure Log/link.md` (a symlink to campaign.json, unix only). The file outside the campaign is checked unchanged too.
- RED for both (the stated RED): `cargo test --locked -p codex --lib campaign::adventure_log` -> `error[E0425]: cannot find function delete_entry in this scope` (exit 101). GREEN: 7 passed.
- `campaign_folder::tests::adventure_log_delete_command_removes_one_entry` (desktop crate): written with the command before it existed (not run red separately; the same missing-symbol compile error by construction). GREEN: passes: the command deletes one entry, a second delete of it fails, `campaign.json` and `Adventure Log/../campaign.json` are refused, a relative campaign folder is refused, campaign.json bytes unchanged, the kept entry is still a file.
- `campaignFolder.test.ts` new case `delete log entry`: written after the function, no red run observed.

## Audits (diff vs `origin/develop`, at `0eb19362b9`)
1. Bundle-tag leaks: nothing printed.
2. No-stub: nothing printed.
3. Name guard: this card's diff (`git diff HEAD~1 | python3 scripts/name_term_guard.py --scan-stdin`) 0 hits. Against `origin/develop` it hits 2 lines in `artifacts/epic_4/CODEX-65_cycle_receipt.md` and `CODEX-66_cycle_receipt.md` (other cards' content, already on `origin/tranche-49`); that defect is already owned by CODEX-103 ("Found in E4.4: name-term guard fails on the E4.2 and E4.3 receipts"), so no new card.
4. Wired integration (four checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`. Caller: `deleteAdventureLogEntry` -> `delete_adventure_log_entry` (registered `main.rs` handler list) -> `adventure_log::delete_entry`. **No screen calls `deleteAdventureLogEntry` yet: caller lands in E5.4** (as the card allows).
5. Write scope: `git diff --name-only HEAD~1 HEAD` names only Lane C files (`src/campaign/adventure_log.rs`, `campaign_folder.rs`, `main.rs`, `boundary/campaignFolder/*`) plus the test-inventory row and render.

- **YouTrack:** see the final comment on CODEX-70; state read back at the end (Done expected).
- **Found cards:** none (the guard hit is CODEX-103's).
- **Smoke rows this change breaks or needs:** none breaks (no screen changed). E5.4 adds the Delete button rows.
- **Does not cover:** Windows paths (`\` separators, drive prefixes; the refusals are proven on Linux only, and the symlink case is `#[cfg(unix)]`); a case-variant folder name (`adventure log/x.md` is refused even on a case-insensitive file system, which is the safe side); a race where the file is swapped for a link between the check and the delete; the real Tauri IPC (argument names `campaignDir`/`path` are checked only by the frontend typecheck, not by a live window); the frontend Delete flow (E5.4).
