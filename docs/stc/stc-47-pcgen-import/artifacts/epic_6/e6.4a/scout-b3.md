# E6.4a scout, run B3 (read-only)
SHA read: origin/tranche-47 = 1a90ff96c820448b8a58d15c7585cb6cac31c243; card branch origin/stc47/e6.4a = 5937d6b28482297495923619654eb37827fe9a24 (5 commits past tranche-47's merge of B2: aec6353e20, a54feb96b4, 1c5bd70c4d, 1764ad6039, 5937d6b284). Base check OK. Kanban: E6.4a todo, E0.MC complete. D-36 granted (decisions.md line 130).

## Still holds
- Branch carries 15 of 16 drone rows (receipt E6.4a_cycle_receipt.md); only `core:ability:drone_mod_greater_resistance` is open, cause as in the B2 scout: offer_option_includes uses Evaluator::evaluating(&option.id), so the candidate's own +1 to "greater resistance taken" counts (1 < 1).
- Branch app files: sf_creation.rs, sf_drone_print.rs only (in the card's list). Receipt/verify/retro/files_you_own already on branch.
- Merging origin/tranche-47 into the branch: B2 already merged once (1c5bd70c4d); re-merge, then re-run census (confirm with `git merge-tree --write-tree origin/stc47/e6.4a origin/tranche-47` (not run by me)).

## Moved vs the B2 scout (2)
1. D-36 now grants write scope to src/rules_core/sheet_rule.rs under `classcore` (Q-A of the B2 scout is answered: fix it in this card, no E6.4c).
2. sheet_rule.rs line numbers at tranche-47: offer_option_includes at :2724 (self_ev at :2728); the held-set pre-check at :2621-2623 (`.evaluating(&id)`); the self-count is applied in `Evaluator::var` (:2025 declared_by gate, :2037 contribution gate via `rule_counts_as_held`, :1913). E5.1's pending 4 lines (RACIAL_HIT_DICE_FACT const near :638, `git diff origin/tranche-47 origin/stc47/e5.1 -- src/rules_core/sheet_rule.rs`) are far from these; no textual overlap expected.

## Proposed smallest change (one place reaches both callers)
In `Evaluator::var`, contribution loop (~:2037): when `c.rule_id` is `evaluating_self` and NOT `held.holds_itself`, count it only if `table.declared_by` contains `c.rule_id` (the candidate declares that variable itself). Both the fixpoint pre-check (:2623) and offer_option_includes (:2728) go through it, so D-36's rule holds in both with no change to either function. Fighter-capstone case (declares and contributes to its own var) keeps working. Risk: any other candidate that contributes to a variable declared elsewhere AND gates on it now fails its pre-check; the root sweep and both censuses are the proof.

## File list
src/rules_core/sheet_rule.rs (classcore); a failing unit test first (in sheet_rule.rs tests mod or its existing test file; if a new test file, add inventory row); apps/desktop/src-tauri/src/sf_creation.rs GAP_CARDS line `("cannot pick", "E6.4")` and sf-choice-census.tsv are fold-only (sfcensus). Fold must also regenerate the Pathfinder census/comparison per D-36.

## RED
Lead's RED: exit 1, no output (16 rows `cannot pick` named E6.4 at tranche-47; 1 left on the branch). New RED: a sheet_rule test with a chooser offering option O that contributes +1 to var V (declared by another rule D) and gates `V_other < V` style (mirrors 0 < 1 before the pick); it must fail at tranche-47 (option never offered) for "own contribution counted".

## Open questions (D-14 default)
- Does any Pathfinder option gate rely on the self-contribution to a var it does not declare? Default: run root `cargo test --locked --no-fail-fast` through the door plus both censuses; a regression is fixed in the rule's scope or escalated by name.
- Held option keeps its pick: default yes (held => holds_itself true => unchanged path).
Not verified by me: nothing was built or run (read-only stage); the proposal is from reading source only.
