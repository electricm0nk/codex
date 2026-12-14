# E6.4a scout, run B2 (read-only)
SHA read: 94396f2d42939e59c7be470f4dc393ab51e4f35a (origin/tranche-47); branch origin/stc47/e6.4a = a54feb96b40f5d0f9eb5051bc58db5fbcb737995 (2 commits on base cadb95e2e1: aec6353e20 code, a54feb96b4 receipt). Base check OK. Kanban: E6.4a todo, E0.MC complete, E6.5 complete.

## Still holds
- discover() has 3 production callers (sf_choices.rs:501, sf_creation.rs:701, sf_level_up.rs:286) + 2 tests (:1358, :1605). Branch keeps discover's signature, so no caller edit.
- Branch touches only sf_creation.rs and sf_drone_print.rs under apps/ (in the card's file list). `git merge-tree --write-tree origin/tranche-47 origin/stc47/e6.4a` prints one tree sha, no conflict markers: rebase should be textually clean.
- B1 result: 15 of 16 drone rows closed; 1 left: core:ability:drone_mod_greater_resistance (engine self-count in offer_option_includes, src/rules_core/sheet_rule.rs:2724; outside the card's files). B1 status was blocked-escalated.
- The 3 named tests exist on the branch (inline, no inventory row).

## Moved (4)
1. tranche-47 changed sf_creation.rs (+56), sf_level_up.rs (+48), sf_choices.rs since cadb95e2e1 (E6.5/E6.4b work): discover callers moved 411->501, 695->701, 258->286; the rebase must be re-verified (cargo test sf_, census), not assumed green. Cmd: `git diff --name-only cadb95e2e1 origin/tranche-47 -- apps/desktop/src-tauri/src`.
2. The census TSV now EXISTS at tranche-47 (docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv, made by an earlier fold); acceptance awk currently prints 16 rows `cannot pick` named E6.4 = the real RED (exit 1), no longer only the STC-45 proxy. Cmd: `git show origin/tranche-47:<tsv> | awk -F'\t' 'NR>1 && $10=="E6.4" && $9=="cannot pick"' | awk 'END{print NR}'`.
3. GAP_CARDS line `("cannot pick", "E6.4")` is now at sf_creation.rs:1416 (was :1409-1415 block). Fold strikes it.
4. B1 scout claim "no branch yet" is stale: branch exists.

## File list
apps/desktop/src-tauri/src/sf_creation.rs, sf_drone_print.rs (both already changed on branch). Fold-only: sf-choice-census.tsv, GAP_CARDS line (sfcensus). The 1 remaining row needs src/rules_core/sheet_rule.rs (offer_option_includes), NOT in this card's files.

## RED command
Lead's RED (exit 1, no output). Build RED already shown by B1: 3 new tests fail pre-change.

## Open questions (D-14 default)
- Q-A the last row (drone_mod_greater_resistance): the acceptance needs 0 rows, so the 16th row must close. Blocker Discipline says clear it, not defer. Default: fix stage gets write scope to sheet_rule.rs offer_option_includes (evaluate an offered option's gate without its own not-yet-held contribution; held options keep their pick) with a Pathfinder+Starfinder sweep; else escalate to lead for that scope. Not deferred to a proposed E6.4c.
- Q-B (from B1) slot key = drone choosing rule id; Q2 no-race followers offer no slot: kept.
