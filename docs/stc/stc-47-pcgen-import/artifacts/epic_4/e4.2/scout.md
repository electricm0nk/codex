# E4.2 scout (read-only)
SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47). Base ancestor check OK. No cargo run.
Kanban: E4.2 todo; E0.MC complete (dc730155bf). No origin/stc47/e4.2 branch exists (git branch -r | grep e4.2 empty).

## Still holds (re-checked at the SHA)
- Population: 2740 pairs, 1988 within, rejected: 752 class_unsupported/above, 80 save_shape.unknown/within, 60 save_shape.unrecognized/within
  (awk -F'\t' '!/^#/ && NR>1 && $8=="rejected"{print $9,$6}' <tsv> | sort | uniq -c). TSV at docs/stc/stc-45-abilities-feedback/artifacts/epic_0/multiclass-members.tsv.
- multiclass_fold.rs: multiclass_member :183, table_save_value :171, level_up_mix_blocker :289, mix_rejections :304, tests :621 :654 :796 :817, test at :841 asserts is_supported == rejections.is_empty().
- is_supported_multiclass_mix class_occult_and_psionic.rs:761 (body = len>=2 && multiclass_mix_rejections empty); callers class_shared_core.rs:3485, class_fighter.rs:1278, class_sorcerer_wizard.rs:1394; multiclass_mix_rejections also at class_occult_and_psionic.rs:763 and :3755.
- pu class_chassis_resolve rules_catalog/pathfinder_unchained/class_chassis.rs:139; compute_pu_class_chassis class_occult_and_psionic.rs:1237; save_value_exact class_chassis_sheet_rules.rs:256.
- Pins that flip: multiclass_totals_match_hand_worked_sheets.rs:263 (an_unrecognized_save_shape_blocks_the_mix_by_name); class_census.rs:3504 f3c_carriers_... (pure_legion_enforcer "blocked" at ~:3528); character_hub.rs:21840 (wire rewrite CODEX_WRITE_F4C_WIRE=1 at :21646); spec.json:873; docs/testing/ui-smoke-inventory.md:151 (render, not hand edit); classRoster.test.ts (apps/desktop/src/characterHub).
- BASELINE_CENSUS_PRESTIGE_MIX_COMPUTED=68 at scripts/verify-baselines.env:4479 (comment: remainder 6 of 74). Expected 74 is an ESTIMATE; measure with class_census bin.
- Scout plan wrong-fix traps still apply: do not register Unchained in table_class_id; do not fold the six by converted Expr (+10 at 10th); keep prestige-alone rule.

## Moved: 0 of the plan's checked claims moved (lines/counts identical). Two non-line items changed status:
1. The plan's "E4.2 has no hub token (kanban.md:90)" is stale: row now holds hub,gate,classcore.
2. Q1/Q2 are now lead defaults on the card (Q1 A within-only, Q2 B fixture + --check, no data/ write).

## RED (lead's, reproduced by reading): the proxy reds.json E4.2 exits 1 (TSV has 140 within-rejected rows, so awk count !=0 -> exit 1 as stated). Real RED for build: add assert_eq!(within_rejections,0) to census test (:817) -> fails 140 != 0; fast RED: new lib test every_class_at_a_level_it_has_joins_a_mix_beside_a_fighter (3.. see plan §3).
Files list (write): multiclass_fold.rs, class_census.rs (tests), new fixture + script under tests/fixtures/rules_core/ and scripts/, tests/class_levels/multiclass_totals_match_hand_worked_sheets.rs, apps/desktop/src-tauri/src/character_hub.rs (tests only) + tests/fixtures/desktop_wire/level-up-fighter6-wire.json, apps/desktop/src/characterHub/classRoster.test.ts, apps/desktop/scripts/ui-smoke/spec.json, docs/testing/ui-smoke-inventory.md, docs/testing/test-inventory.*, scripts/verify-baselines.env, epic_4/e4.2 artifacts incl. new multiclass-members.tsv.

## Open questions
- Q3 (Sentinel Fortitude; oracle formula says +1/2 good, ClassSavePoor_Fortitude says poor): decisions.md holds NO ruling (grep sentinel/fortitude -> only unrelated Q-5b). Per D-14 this is a printed-rule-vs-PCGen disagreement class: NO default, goes to operator. The card says the lead puts it to the operator before dispatch; no record of that ruling exists at this SHA. Build stage must not ship Sentinel on the declaration line alone; if no ruling arrives, return blocked-escalated for Sentinel Fortitude (10 rows) after closing the other 130.
- Q-hub token: now named in the row, closed.
- Not verified here: live census (needs cargo), 74 estimate, book tables for the six prestige classes.
