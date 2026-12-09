# Scout E4.3 (worn-items refusal)
SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47). Base check b7de7a56a5 is an ancestor: OK.
Kanban: E4.3 todo; Depends on E0.MC = complete (dc730155bf, gate D-32). E4.4 depends on E4.3 and E4.2 (E4.4 is later; its notes test carries the import-level form).

## Claims checked: 0 moved
Command family: `git show origin/tranche-47:<path> | awk 'NR>=a&&NR<=b{print NR": "$0}'` and `git grep -n <pat> origin/tranche-47 -- <paths>`.
Holds (all at the cited lines, same as the STC-45 plan @ c846f8fa34):
- pf1_adapter.rs:805 resolve_unified_pilot_snapshot; :817 other_diagnostics_present; :822-824 early `return Err(receipt.computation.diagnostics.clone())`; second arm :932-967 filters the two posture ids and rebuilds them from the corpus unmet lists. Doc comment :795-804 says "original diagnostics verbatim" (to correct).
- feat_pillar_and_pool_aggregation.rs:3307 worn_items_this_path_cannot_read; 2 callers (:2506, :3233) (awk count = 2); 2 "holds no numbers" pushes (:3309 shield, :3319 other); returns early at :3311-3313 when Chain Shirt worn.
- Non-test call sites of resolve_unified_pilot_snapshot: 6 (pf1_adapter.rs:1152; character_hub.rs:2347, 2444, 3059, 8716; characterHub/recomputeCharacter.rs:115). map_diagnostics_dto callers: 5 (character_hub.rs:2351, 2448, 3165, 8723; pf1_adapter.rs:1156); recompute joins messages itself. No caller edit needed.
- "holds no numbers" in src/crates/desktop: 4 lines (2 pushes, combat.rs:2466 test text, pf1_adapter.rs:1052 comment).
- Tests present: pf1_adapter.rs:2707 (insert beside it), :1759 `request_for(character_id, level)` takes a character id (e.g. "fighter-no-spells"); character_hub.rs:15078 (headless-twin pin; pattern to remove Chain Shirt via retain and push "Full Plate (Base)" EquippedActive), :15627, :22409 (import Blocked test), `import_pcg_json` pub(crate) at :8977; PcgSidecarExtras (:8844) needs bio, report, gameSystem, equipmentSets.
- Inventory row for pf1_adapter.rs exists (purpose says "57 tests"; no new file, so no new row).

## File list
Write: apps/desktop/src-tauri/src/pf1_adapter.rs only (fix in resolve_unified_pilot_snapshot + 2 tests in its mod tests). Token `adapter` + lane lock hubimport. Not character_hub.rs (needs `hub`): if the import test needs a helper there, return declined.
Do NOT touch worn_items_this_path_cannot_read or the headless receipt.

## Fix
Drop the early return; compute combat_result and skills_result always; first arm becomes `(Ok(combat), Ok(skills)) if !other_diagnostics_present`; second arm unchanged (keeps the other refusal, filters the two posture ids, adds corpus unmet). Correct the doc comment. Do not just filter the two ids.

## RED command (lead's)
`test -z "$(awk '/if other_diagnostics_present/' apps/desktop/src-tauri/src/pf1_adapter.rs)"` -> exit 1 on the pre-change tree. Caution: it is a text check; the real RED is the behavior test: worn non-Chain-Shirt item (Chain Shirt removed/Absent) + one claim-blocking non-posture refusal => assert no diagnostic message contains "holds no numbers" and the other id is present+claim_blocking; fails today at that assert. Run via `scripts/run_tests.sh -- cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib <name>` (desktop cargo workspace).

## Open questions (D-14 default)
1. Which other refusal is stable (not cleared by E4.1 spell lists or E4.2 class mixes)? Not probed (read-only). Default: probe in build; candidates a spell id in no data, a class level above 20; assert it is present and claim-blocking so the test cannot go Ok.
2. Import-level test form once E4.4 lands (import no longer Blocked): record in Does-not-cover so E4.4 moves it. Default: Blocked-form now.
3. Duplicate chassis line when chassis unsupported is expected; do not fix here.
Does not cover: corpus refusals of other kinds than the one tested; root workspace (no src/ or crates/ change); the operator sample file; TypeScript screens. Run `python3 scripts/slow_tier.py run desktop` if an import test changed.
No operator ruling needed.
