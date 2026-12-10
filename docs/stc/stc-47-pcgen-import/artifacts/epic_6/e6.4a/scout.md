# E6.4a scout (read-only)
SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47). Base check OK. Kanban: E6.4a todo; E0.MC complete (dc730155bf). No origin/stc47/e6.4a branch yet.

## Holds (checked at that SHA)
- `grep -n "discover(" apps/desktop/src-tauri/src/sf_*.rs` = 6 lines: sf_choices.rs:411, sf_creation.rs:477 (def), :695, :1352 (test), :1601 (test), sf_level_up.rs:258. 3 production callers (411, 695, 258).
- `discover` walks `held_rules(package, sf)` only (sf_creation.rs:477-); no follower set.
- sf_drone_print.rs has private `followers()` (:51), `master_vars()` (:77), `companion_lines()` pub (:103). Builds follower HeldSeed{rule_ids:[race]} + CharacterFacts{race, choices from build.choices, master_vars}. Needs exposing as a held-set builder (card file list says so).
- Print already reads picks keyed by the choosing rule id (`selected_choices`, sf_drone_print.rs:13, :173 test).
- STC-45 census copy: 17 rows with card E6.4: 16 `cannot pick` + 1 `cannot change` (E6.4b's). The 16 are: drone, 5 drone_mod_*, ai_drone (mechanic, kind other), companion_mod:drone + #bonus1..3, pool_option chassis_selection_combat x2 pools, drone_feat_{skill_focus,weapon_focus,weapon_specialization}. Command: `awk -F'\t' 'NR>1 && $10=="E6.4" && $9=="cannot pick"' docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}'` -> 16.
- GAP_CARDS (sf_creation.rs:1409-1415) has 5 lines incl. ("cannot pick","E6.4"); census test is `choice_census::starfinder_choice_census_...`, `#[ignore="slow"]`, prints only (writes no file).
- Census row for `core:ability:mechanic_artificial_intelligence_drone` says "printed as chosen on the sheet"; its pick=no is part of the 16.

## Moved / needs care (3)
1. Acceptance's TSV `docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv` does NOT exist at origin/tranche-47 (`git ls-tree` on epic_6/ is empty); made by the fold. Acceptance's awk clause cannot pass in build; the lead's RED reads the STC-45 copy (16 rows, exit 1 = RED holds as a proxy). Build proves via the ignored census test printing verdicts (0 `cannot pick` rows named E6.4) and removing the GAP_CARDS line.
2. The three named acceptance tests (`a_mechanic_with_the_drone_is_offered_the_chassis_slot`, `a_drone_mod_the_chassis_does_not_allow_blocks_the_save`, `the_drone_block_prints_the_chosen_chassis`) do not exist yet: all new (RED = they match 0 tests; a 0-match is a FAIL).
3. Card says "census builds one mechanic per drone chassis": the census walk (queue of builds from classes/races/themes) has no drone branch; needs the AI=Drone pick branch added to its walk, plus `classify` must treat follower-held rules. Also census `chooser_of` already maps drone pool members to "race core:race:drone".

Claims moved: 3.

## File list
apps/desktop/src-tauri/src/sf_creation.rs (discover/wrapper, census walk, GAP_CARDS strike line at fold, tests); apps/desktop/src-tauri/src/sf_drone_print.rs (expose held-set builder); sf_choices.rs / sf_level_up.rs only if a caller must pass the master's build (both callers already hold `sf`; the follower needs `build.choices` -> check SfBuild availability at :411 and :258). Test-inventory row only for a new test file (tests are inline: none expected). Token: sfcensus (fold). Cargo: desktop. Lock: lane-sf-drone.

## RED command
The lead's RED (exit 1, no output). Plus build RED: `cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop -- a_mechanic_with_the_drone_is_offered_the_chassis_slot` -> 0 tests matched (FAIL).

## Open questions (D-14 default = pick the narrowest choice, log it)
- Q1 slot key: drone slots keyed by the drone choosing rule id (card says so; default: yes, rule id = slot_id).
- Q2 followers with several races and none chosen: `followers()` refuses (REFUSED_COMPANION_RACE); default: discover offers no drone slots and does not error; the print keeps refusing.
- Q3 where the master's `SfBuild` comes from in discover callers: default add a `build` parameter to a wrapper (`discover_with_followers`) and keep `discover` signature for the two test callers.
- Q4 TSV gap in acceptance (claim 1): default: prove with census test output, fold writes the TSV.
