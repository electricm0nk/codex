# CODEX-147 cycle receipt

Card ID: CODEX-147
Status: complete (importer criterion; the 5 rows with no importer cause moved to CODEX-169 and CODEX-170, decision tagged `todd-review`)
YouTrack: CODEX-147 Done, 6 comments (5 read back in the last section; the 6th is the attempt-2 note on the SHA mapping).
Found cards: CODEX-169, CODEX-170 (both `Task`, parent CODEX-1, on sprint 233-3, `relates to` CODEX-147).
Does not cover: the languages Guileful Polyglot's line names (the pick takes no target); whether the cleric's Channel Energy pick holds `Channel Positive Energy` (it cannot until CODEX-169: the record's `applies` reads `DeityAlignment`, which the evaluator never holds); a second domain the `domain` pool does not offer (stays a custom feat, as before); a domain-pool second domain for a class other than the cleric (no sample holds one).

## Commits on origin/tranche-48
Code `6c8952f3d6`, list `0ae2af2ec0`, receipt `5b5898ce1e`. The runs below were made on the same content before the rebase onto `origin/tranche-48`, as `16211ae1fe` (code) and `1d80e8c15f` (list); those SHAs are not on the branch. Content identical: `git diff --stat 16211ae1fe 6c8952f3d6 -- crates` and `git diff --stat 1d80e8c15f 0ae2af2ec0 -- tests` print nothing (checked by the attempt-2 checker; the pre-rebase objects may be gone from other clones).

## Start state
At `origin/tranche-48` `7f736b0bf6`, 6 rows of the card were left:
`grep -c -E 'brigand|guilefulpolyglot|bonusenergyresistance|channelpositive|auraofgood|sunsblessing' tests/fixtures/pcg_characters/differences-sheet.tsv` -> 6
(pf_Cleric auraofgood, channelpositiveenergy, sunsblessing; pf_Paladin bonusenergyresistance2x; pf_Rogue brigand, guilefulpolyglotaklogianthallitvarisian).
The card's list names 16 rows (8 + 5 + 3; its summary says 15); E7.3 (CODEX-92) attempt 4 closed 10.

## Trace (desktop gate dump and a diagnostic of the Class Features offer, removed before commit)
- **sunsblessing:** the importer's DOMAIN path pushes `choice:cleric_domain domain:sun`; the class's one domain choice already holds Glory, so the engine refuses it and Sun became a custom feat. The Class Features sub-tab offers `domain:core_rulebook:domain:sun` (qualified) in pool `domain`, budget `abilities.budget.class_features.domain.granted 2, spent 1` (engine row dump of pf_Cleric). With that pick the sheet holds `core_rulebook:class_feature:domain_power_sun_s_blessing` "Sun's Blessing" and the engine verdict is Ok.
- **channelpositiveenergy:** the offer has `cleric_channel_energy_choice:core_rulebook:class_feature:cleric_channel_energy` "Channel Energy" with a parameter, values `["Channel Negative Energy", "Channel Positive Energy"]`; the matcher skipped every parameter option. `cleric_channel_positive_energy` applies only when `DeityAlignment` holds, and `src/rules_core/sheet_rule.rs` `fn holds` returns `false` for `Holdable::DeityAlignment(_)` (`grep -n 'Holdable::DeityAlignment(_) => false' src/rules_core/sheet_rule.rs`); deity records carry no alignment (`jq -c '.[0].grants' data/sheet_rules/core_rulebook/deity/sarenrae.json` -> only `DeityFavoredWeapon`). -> CODEX-169.
- **auraofgood:** not a Special Ability line of the file; granted by `cleric_aura` only `when DeityAlignment [LG,NG,CG]` (`jq -c '.[0].granted_by' data/sheet_rules/core_rulebook/class_feature/aura_of_good.json`). -> CODEX-169.
- **guilefulpolyglot…:** the line `KEY:Guileful Polyglot Language Selection` is the offered record `advanced_players_guide:class_feature:guileful_polyglot_language_selection` (label "Guileful Polyglot", pool `guileful_polyglot_additional_language`); the matcher compared labels only. PCGen prints the languages in the name; the pick takes no target. -> CODEX-170.
- **bonusenergyresistance2x:** race-alternate favored class bonus; no record (`grep -rl 'FavoredClassPaladin' data/sheet_rules` prints nothing; `RACE_ALTERNATES_GAP` in `src/rules_core/ability_budget.rs`). -> CODEX-170.
- **brigand:** a Kingmaker Player's Guide trait (`kmpg_abilities.lst:9`); the book is not in the corpus (`ls data/sheet_rules | grep -i king` prints nothing). -> CODEX-170.

## Change (`crates/codex-ingest/src/pcg_import/map.rs`)
1. `keep_the_domains_the_engine_takes`: a domain the class's choice refuses is tried as the `domain` pool pick (`domain_pool_pick`: the offered, qualified option of that label), kept when the engine's blocking reasons are a subset of those without it; the DOMAIN report line maps to `abilitySelections domain <record>`. Else a custom feat, as before.
2. `take_the_pool_picks`: picks made before the step are kept (`truncate(before)`, was `clear()`).
3. `match_pool_lines`: a line also matches an option whose record's own name is the key (`guileful_polyglot_language_selection`), and, failing a label match, an option whose parameter value is the key (`Channel Positive Energy`), saved with that value as the target.

## Test first
- Changed `pcg_import_fixtures_a_clerics_domain_lines_are_its_domain_picks` (it pinned Sun as a custom feat with a warning) and added `pcg_import_fixtures_a_pick_named_by_its_record_or_by_its_value_is_the_engines_record`, both in `crates/codex-ingest/src/pcg_import/fixtures_tests.rs` (an existing file: no inventory row changes).
- Red at `7f736b0bf6` + tests: `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --lib pcg_import::fixtures_tests::pcg_import_fixtures_a_` -> `test result: FAILED. 20 passed; 2 failed` (the new test at its picks assertion; the domain test, then written as a separate test, at its picks assertion).
- Green: `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --lib pcg_import::` -> `test result: ok. 38 passed; 0 failed` (guest test-01). The first green attempt failed 1 (the domain pick was wiped by `selections.clear()` in `take_the_pool_picks`): fixed by change 2.

## Desktop gate (guest test-01, uncommitted tree on `7f736b0bf6`, then at `0ae2af2ec0`)
`scripts/run_tests.sh -- bash -c 'D=$(mktemp -d); PCG_PARITY_OUT=$D cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- pcg_import_parity_desktop:: --include-ignored ...'`
-> `test result: FAILED. 35 passed; 1 failed` in 1925.18 s; the one failure:
`a listed difference is no longer measured (delete its row and lower difference-count.txt): pf_Cleric	ability.sunsblessing	held	absent`.
No build gained a difference (no "a difference the committed list does not hold" line; committed characters, operator file, pf_Paladin, pf_Rogue, pf_goldielocks green). Measured rows of the three samples after the change: pf_Cleric auraofgood, channelpositiveenergy; pf_Paladin bonusenergyresistance2x; pf_Rogue brigand, guilefulpolyglotaklogianthallitvarisian.
The row was deleted and the count lowered, commit `0ae2af2ec0`. Re-run there:
`scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- pcg_import_parity_desktop_pf_cleric pcg_import_parity_desktop_the_lists_hold_the_committed_number --include-ignored` -> `test result: ok. 2 passed; 0 failed`.

## Row-count output
- Sheet list rows, two counters: `awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l` 106 -> 105; the same count in python (`sum(1 for l in ...splitlines()[1:] if l.strip())`) -> 105. Import list 10, unchanged. `difference-count.txt` 116 -> 115 (= 105 + 10).
- `LEFT48 R2` (epic-breakdown.md shared command, list folder as argument): 6 at `origin/tranche-48` -> 5 after.
- Card rows: of 16 listed, 11 closed (10 by E7.3, 1 here), 5 moved: CODEX-169 2 (auraofgood, channelpositiveenergy) + CODEX-170 3 (bonusenergyresistance2x, brigand, guilefulpolyglotaklogianthallitvarisian) = 5.

## Picker (`python3 scripts/affected_tests.py --base origin/tranche-48`)
```
2 changed files; 13 test files picked
run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- character_hub:: pcg_sample_dir_import::
    cargo test -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcg_import::map::
  rust integration test targets:
    cargo test -p codex-ingest --test equipment_sets_pcg_population --test pcg_import_custom --test pcg_import_monster_race --test pcg_import_notes --test pcg_import_operator_file --test pcg_import_parity --test pcg_import_sf --test pcg_import_stacks --test pcg_import_unmapped
left to the PR check (slow tier, never per batch; 92; names in --json):
  desktop unittests src/main.rs [codex_desktop]: 92 tests
```
Run: codex-ingest `pcg_import::` (covers `fixtures_tests::` and `map::`) 38 passed; the 9 integration targets 1 + 7 + 5 + 7 + 1 + 21 + 8 + 9 + 6 = 65 passed, 0 failed (guest test-01 at `0ae2af2ec0`); desktop `character_hub:: pcg_sample_dir_import::`: **not completed** -- the run was ended by my own `timeout 3500` after the 9 integration targets (output stops after `pcg_import_unmapped`, then `Terminated`); `character_hub::` is the desktop hub module, far wider than this change. The desktop tests that read the importer's output through the player's import path are the `pcg_import_parity_desktop::` set, run in full above (35 of 36 green, the 36th green after the list change). The rest of `character_hub::` is left to the PR check, which runs the desktop tests. The slow `pcg_import_parity_desktop` tests that read the list were run by name above because the list change needs them; the rest of the slow tier is left to the PR check.

## Audits (card diff `origin/tranche-48...HEAD`; section 6)
1. Bundle-tag leak: `git diff origin/develop -- crates/codex-ingest/src/pcg_import | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'` -> nothing.
2. No-stub: `git diff origin/tranche-48 -- crates src apps scripts | grep -inE '^\+.*\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b'` -> nothing.
3. Name guard: `git diff origin/tranche-48 | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 188 lines, 0 hits`, exit 0.
4. PI: no record or data file changed (`git diff --name-only origin/tranche-48...HEAD` lists two `.rs` files and two fixture lists), so the PI stages read nothing this card changed.
5. Wired integration, four checks on `origin/tranche-48...HEAD` (with `crates/**/*.rs` added to checks 1 and 4): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. No PDF added.

## Build scope
`codex-ingest` lib and its 9 picked integration targets, and the desktop bin `codex-desktop` (test profile), built on guest test-01 at `0ae2af2ec0` (code commit `6c8952f3d6`).

## YouTrack
CODEX-147: State Done, 5 comments, tag `todd-review` (decision block at the top of the description), read back 2026-12-16T21:56:41Z with
`yt -g "$B/issues/CODEX-147?fields=customFields(name,value(name)),comments(id),tags(name)" | jq -c '{s:[.customFields[]|select(.name=="State")|.value.name], n:(.comments|length), t:[.tags[].name]}'` -> `{"s":["Done"],"n":5,"t":["todd-review"]}`.
CODEX-169 and CODEX-170: State Open (Submitted -> Open), on sprint 233-3 (read back from `$B/agiles/218-4/sprints/233-3/issues`).
