# E4.2 scout, run B3 (read-only)
SHA read: 1a90ff96c820448b8a58d15c7585cb6cac31c243 (origin/tranche-47). Card branch origin/stc47/e4.2 = f3ea657abd (3 commits), merge-base cadb95e2e1; 114 files changed on tranche-47 since the branch point (git diff --name-only origin/stc47/e4.2...origin/tranche-47). Base ancestor check OK. Kanban: E4.2 todo, E0.MC complete.

## Still holds
- Ruling now exists: decisions.md §7.9 Q-6 (2026-12-09): Sentinel Fortitude GOOD. (B2 scout said open; superseded.)
- Branch TSV: 10 within-level rejected rows, all class:sentinel save_shape.unrecognized, levels 1-10 (B1/B2 command, awk row count).
- Of the card's write files only spec.json, test-inventory.{tsv,md}, ui-smoke-inventory.md changed on both sides (conflicts by union + render). multiclass_fold.rs, class_census.rs, verify-baselines.env, status.md untouched on tranche-47.
- Lead RED reproduces on tranche-47 pre-change (140 rows); on the branch the remaining RED is the 10 Sentinel rows.

## Fix points (all at origin/stc47/e4.2)
- scripts/declared_prestige_save_shapes.py:48 Sentinel entry: put "good" for Fortitude slot; regenerate tests/fixtures/rules_core/declared-prestige-save-shapes.json (class:sentinel at line 33; script has --check).
- src/rules_core/pilot_compute/multiclass_fold.rs: :743 comment, :783-801 conflict list assert `[(class:sentinel,0)]` -> empty, :944, :1065-1071 census Sentinel filter -> remove; add failing test first.
- apps/desktop/src-tauri/src/character_hub.rs :21837-21926 (tests only): refused 1 -> 0, `class:sentinel` blocker assert removed; fixtures tests/fixtures/desktop_wire/level-up-fighter6-wire.json via CODEX_WRITE_F4C_WIRE=1.
- apps/desktop/src/characterHub/classRoster.test.ts:178-219: Sentinel no longer refused.
- apps/desktop/scripts/ui-smoke/spec.json ~:979 row level-up-fighter6-blockers-and-labels: drop Sentinel blocker; docs/testing/ui-smoke-inventory.md render.
- scripts/verify-baselines.env:~4486 prestige mix 72 -> 73 (remainder text), docs/architecture/status.md generated table.
- Table: docs/stc/stc-47-pcgen-import/artifacts/epic_4/e4.2/multiclass-members.tsv via MULTICLASS_MEMBERS_OUT (66-min census, run by name, background).
- Then merge origin/tranche-47 into the branch (no force-push; union conflicts in the 4 shared files, render inventories), one verify, name gate, push.

## RED
Lead command exit 1 on pre-change tree. Post-ruling RED: add assert that Sentinel Fortitude folds good / conflicts empty; fails with 1 conflict + 10 rejected rows.

## Open questions
- None blocking. E4.2-d1 (Exalted cleric-carrier mix Blocked on combat.baseline_weapon_proficiency_unknown, prestige_mix_computed 72 of 74): D-14 default, log as discovered card, lead decides owner.
- Claims moved vs B1/B2 scout: 0 line claims (4 shared-file conflicts expected).
