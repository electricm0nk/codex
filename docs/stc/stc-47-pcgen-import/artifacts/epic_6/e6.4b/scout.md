# E6.4b scout (read-only). SHA read: ceddec25b70d671837aa6ceb2f4574c3387fe4c1 (origin/tranche-47); base b7de7a56a5 is an ancestor.
Kanban: E6.5 complete (5f9f2b75c1), E6.4b todo. Dependency met. No cargo run, no UI smoke; nothing written outside $HAND.

## Still holds (checked at the SHA)
- Census row: sf_creation.rs:1867 `row("ability increases","yes","no","yes","yes", "...no screen changes one after")` (site "character ability increases", level "5, 10, 15, 20"); verdict "cannot change" via verdict() at :1453; GAP_CARDS `("cannot change","E6.4")` at :1417.
- RED reproduces by reading: `awk -F'\t' 'NR>1 && $10=="E6.4" && $9=="cannot change"' <census> | awk 'END{print NR}'` = 1 at BOTH docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv (the lead's RED path) and docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv (the acceptance path); `test ... = 0` exits 1. Both files exist now (E6.5's scout saw only stc-45: the stc-47 copy was added since). Row text: `character ability increases ... cannot change E6.4`.
- sf_level_up.rs: increase applied at :474-500 with `sf_abilities::increase_term(scores[i], new_level)` (sf_abilities.rs:113: +2, +1 at score >= 17); `compose` (:264) writes the final `ability_scores` (:284) and pushes `SelectedChoice` only for the key ability (:279) and the level's picks (:293). No increase record is written today (RED for the replay test).
- SfChoicesDto (sf_choices.rs:89) has feats, feat_picks, spells, gear, class_picks:Option, skill_ranks:Option (E6.5 landed it: same pattern to follow, `None` keeps saved). TS twin: starfinderChoices.ts:30. save path: save_at_root -> with_choices -> preview -> blocked() -> save.
- The three named tests do not exist at the SHA (git grep). Test helpers exist: sf_level_up::tests::{create_seed, level_once, seed_increase}; sf_choices tests already import them.
- No saved field needed: SelectedChoice{choice_set_id, selection_id} exists (character_input.rs:193).
- `sf.ability_increase.<n>` ids are safe in selected_choices: is_class_pick (sf_choices.rs:226) is false for ids with no `book:kind:slug` shape, so apply()/choices_of() neither keep nor drop them as class picks; ability_budget::held_record_picks (:1012) reads selection_ids but skips any with no package rule ("str+2" has none).

## What moved (0 card claims wrong); hazards the card text does not name
1. with_choices (sf_choices.rs ~:660) already moves the final scores by the difference of `creation_adjustments(before/after)`, and carries an explicit `shortcut:` comment: "an increase taken at 17+ (+1, not +2) is not re-derived when a change crosses 17". E6.4b is that case. The replay must run in the same path and the comment must go (or be narrowed) in the same commit. creation_adjustments uses placeholder increases (STR/DEX/CON/INT) only to read pre-increase adjustments; do not let the new replay double count them.
2. Record shape: the card says "one entry per raised score keyed by the level": that is FOUR SelectedChoice rows with the same choice_set_id per increase level. choices_of() must read them back as one 4-tuple per level; the undo reads the recorded step, never recomputes it.
3. Level-up ability code case: `ability_code()` gives upper-case (STR); card example is `str+2`. Default (D-14): lower-case in the record, parse back with the existing parse_ability (check it is case-insensitive at build).
4. Replay order: undo level L..20 steps from the saved final scores, apply new four at L by increase_term, then for each later recorded level re-apply its recorded ability with increase_term on the replayed score (so 16->17 crossing changes a later step: the card's level-10 test). Refusals by name: four different scores (reuse REFUSED_INCREASE_NOT_FOUR_DIFFERENT from sf_level_up), level not due (REFUSED_INCREASE_NOT_DUE), and a level above the character's.
5. The census change test must go through apply/save on a level-5 build made through level_once, compare saved scores, and set `change` = yes only if they move; keep "no" out of the literal (:1867).
6. UI: StarfinderChoicesDialog.tsx is titled "Feats, spells and gear" and renders StarfinderChoicesPanel; the four-score picker is a new section there (or panel prop). E6.5 put its dialog in a new file (StarfinderSkillRanksDialog.tsx); either fits the card's list since files_you_own closes it. Engine rows only: show the new scores from the preview totals, derive no number in TS.

## File list
apps/desktop/src-tauri/src/sf_level_up.rs, sf_choices.rs, sf_creation.rs; apps/desktop/src/boundary/starfinderChoices.ts; characterHub/StarfinderChoicesDialog.tsx (+ StarfinderChoicesPanel.tsx or starfinderChoicesModel.ts/.test.ts if the picker gets a model; inventory row only for a new test file). Census TSV and the GAP_CARDS strike: fold only (sfcensus). Read, not written: main.rs (no new command), old_save_loads_unchanged.rs. Run files_you_own.py on `sf_level_up.rs sf_choices.rs sf_creation.rs starfinderChoices.ts StarfinderChoicesDialog.tsx SfChoicesDto` before the first write; also run `graphify query SfChoicesDto` from the main checkout.

## RED command (lead's, reproduces)
the lead's `for f in ...stc-45.../sf-choice-census.tsv; ...; test "$(awk ... | awk 'END{print NR}')" = 0` -> exit 1, no output (count is 1). Card-level RED: the replay test fails because no `sf.ability_increase.*` record exists; write it first and quote the failing line.

## Open questions and D-14 defaults
- Q1 record case/format: default `<abbrev lower>+<step>`, e.g. `str+2`.
- Q2 old file ("not recorded"): default per card: dialog lists each due increase as not recorded; stating four moves no score; recorded afterwards using the saved score as already final (no replay for that level, step taken from the player's statement is stored but not applied; later levels of an unrecorded file are unrecorded too, so no replay). Needs an old-file load test (SAVED CHARACTERS LOAD).
- Q3 where the later levels' abilities come from when only some are recorded (mixed): default: replay only when every due level >= the changed one is recorded, else refuse by name "increase at level N is not recorded".
- Q4 tests live in sf_choices.rs (already inventoried): no new test file, no inventory row.
- Q5 UI smoke: card has no ui-smoke clause; default none; npm test through the door per D-30 if a model test is added.

## Not covered by this scout
No build, no test run, no UI check; census writer/regeneration command not re-located (E6.5's fold regenerated it); other readers of selected_choices outside src/rules_core and sf_* not enumerated.
