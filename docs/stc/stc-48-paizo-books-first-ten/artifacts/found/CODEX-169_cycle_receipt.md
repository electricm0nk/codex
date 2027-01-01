# CODEX-169 cycle receipt

Card ID: CODEX-169 (found in CODEX-147; sub-step of CODEX-147 and CODEX-91). Status: complete.
YouTrack: CODEX-169 State Done (read back by REST after the write); comments: 4 (the E7.2 note, start, step, done).
Found cards: none.
Commits on `stc48/found-CODEX-169` (rebased onto origin/tranche-48 at landing; find them with `git log --grep 'found CODEX-169'`): `f6f6096a26` (converter, evaluator, store, regenerated deities), `cbe15ac5dd` (choice granter by label, list rows), plus this receipt. Base: origin/tranche-48 `d60d842bdb`.

## Criterion
"Sheet-rule evaluator holds a DeityAlignment leaf so a good cleric of a good deity gets Aura of Good and Channel Positive Energy." Rows of `tests/fixtures/pcg_characters/differences-sheet.tsv`: `pf_Cleric ability.auraofgood held absent`, `pf_Cleric ability.channelpositiveenergy held absent`.

## Files (lead grant 2026-12-17)
- `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`: a PF deity's `ALIGN:` (e.g. `ALIGN:NG`, `cr_deities.lst:10`) is declared on the deity record as `FactDeclare DeityAlignment <code>`, as `DEITYWEAP` already is.
- `data/sheet_rules/**/deity/*.json`: regenerated, 455 files changed (`git show --stat f6f6096a26 -- data | tail -1`). 455 of 459 deity records now carry the fact (`for f in data/sheet_rules/*/deity/*.json; do jq -e '[.[0].grants[]?|select(.FactDeclare.name=="DeityAlignment")]|length>0' $f >/dev/null || echo $f; done` lists the 4 without: `none`, `aroden`, `razmir`, `the_peacock_spirit`, whose rows carry no `ALIGN`). No other data file moved; `data/corpus` is not written by this converter and did not move.
- `src/rules_core/sheet_rule.rs`: `DEITY_ALIGNMENT_FACT`; `Evaluator::deity_alignment` reads the recorded deity (`CHARACTER_DEITY_CHOICE_ID`) and its record's fact; `holds(DeityAlignment)` decides from it; `undecided_leaf(DeityAlignment)` is undecided only when no deity the rules hold is recorded. `CharacterFacts::from_character` / `from_record` read the alignment from the record's `character.alignment` row. `held_set`'s `Granter::Choice` also matches a pick saved as the member's words (its label slug): the importer saves `Channel Positive Energy ~ Cleric` as the Channel Energy pick with the value `Channel Positive Energy`.
- `src/rules_core/pilot_compute/class_shared_core.rs`: `CHARACTER_ALIGNMENT_CHOICE_ID = "character.alignment"`.
- `src/saved_character/local_store.rs`: every PF load writes one `character.alignment` row (`alignment:NG`) from the bio's alignment words (the nine names; `True Neutral` and `Neutral` -> `TN`), as the deity row is kept.
- `tests/fixtures/pcg_characters/differences-sheet.tsv` (2 rows deleted), `difference-count.txt` 115 -> 113 (`awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l` 105 -> 103).
- This receipt, the `progress.md` cycle-log line, `docs/retro/events/stc48-found-codex-169.jsonl`.
- No new test file, so no test-inventory row (test functions added to existing files). Version files untouched (D-27).

## Tests (TDD)
New tests:
- `rules_core::sheet_rule::evaluate_tests::a_deity_alignment_gate_reads_the_recorded_deitys_declared_alignment` (synthetic package: NG deity grants, LE deity does not, no deity undecided on a printed line).
- `rules_core::sheet_rule::evaluate_tests::a_good_cleric_of_a_good_deity_holds_aura_of_good` (real package: cleric 1 NG of Sarenrae holds `core_rulebook:class_feature:aura_of_good`; LE of Asmodeus does not).
- `rules_core::sheet_rule::evaluate_tests::a_channel_energy_pick_named_in_words_holds_the_member_it_names` (real package: positive for NG/Sarenrae, neither for LE/Asmodeus with positive, negative for LE/Asmodeus with negative).
- `rules_core::sheet_rule::evaluate_tests::the_recorded_alignment_row_is_the_characters_alignment_fact`.
- `saved_character::local_store::tests::the_alignment_row_follows_the_bio_on_every_load`.

Red: `scripts/run_tests.sh -- cargo test -p codex --lib -- deity_alignment_gate the_recorded_alignment_row a_good_cleric_of_a_good_deity the_alignment_row_follows` with the constants only -> `0 passed; 4 failed` (`left: None right: Some("NG")`; `Sarenrae is NG: her cleric holds Aura of Good`; `left: [] right: ["alignment:NG"]`). The channel test, written after the first desktop gate showed the channel row still absent: `scripts/run_tests.sh -- cargo test -p codex --lib -- a_channel_energy_pick_named_in_words` on test-01 -> `left: [false, false] right: [true, false]`, `1 failed`.
Green: same channel command plus `rules_core::sheet_rule::` on test-01 at cbe15ac5dd -> `62 passed; 0 failed`; all five new tests also ran green inside the picker runs below.

## affected_tests.py
Round 1, `python3 scripts/affected_tests.py --base origin/tranche-48` at `f6f6096a26` -> `460 changed files; 496 test files picked`; run now: 20 commands (2 desktop unit/target, 6 rust unit sets, 10 integration targets, 1 python, 1 frontend); 318 slow tests left to the PR check (desktop main 221, root lib 47, `sheet_rule_convert_gate` 21, others). Rules: each Rust file rule 2 (module of its lib), `data/sheet_rules/**` rule 3. Before the receipt test was moved out of `src/rules_core/sheet_rule_package.rs` the picker said FULL for that file (the package handle); the test was moved into `sheet_rule.rs` and that file is not changed. Full print: scratchpad `picker169.txt` (the command re-derives it).
Round 2 (after `cbe15ac5dd`), `python3 scripts/affected_tests.py --base f6f6096a26` -> `4 changed files; 116 test files picked`; run now: 6 commands.

Runs (through `scripts/run_tests.sh`, `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-169[-desk]`):
| round / head | what | host | result |
|---|---|---|---|
| 1 / f6f6096a26 | the 18 root and ingest run-now commands, then `cargo test -p codex --lib -- saved_character::local_store::`, then `scripts/verify.sh --local --only sheet-rules-check` | test-01 | 19 of 19 `CMD_EXIT=0`, every `test result:` `0 failed` (codex lib 1975 passed; class_features 591; class_levels 1136; codex-ingest lib 252; 21 ingest targets ok), python 39 OK; `PASS sheet-rules-check (records=53490 converted=53490 refused=0 rules=83447 var_tables=6623 verdict=PASS)` |
| 1 / f6f6096a26 | desktop bin run-now list; `--test packaged_resources`; frontend 2 files; `pcg_import_parity_desktop:: --include-ignored` | test-02 | desktop 1108 passed 0 failed; packaged_resources 2 passed; frontend `0/2` on the guest (no `npm ci` in the guest command; locally after `npm ci`: `2/2 test files passed`); parity gate 35 passed, 1 failed: `a listed difference is no longer measured ...: pf_Cleric ability.auraofgood held absent` (pf_Cleric: fields 294, equal 288, ruled 5, differences 1 = channelpositiveenergy) |
| 2 / cbe15ac5dd | the 5 non-desktop run-now commands | test-01 | 5 of 5 `CMD_EXIT=0` (codex lib 1109 passed; codex-ingest lib 194; class_levels 40; ingest targets ok; python 7 OK) |
| 2 / cbe15ac5dd | desktop run-now list; `pcg_import_parity_desktop:: --include-ignored` | test-02 | desktop 851 passed, 0 failed; parity gate `36 passed; 0 failed` (pf_Cleric no longer fails: both rows gone from the list and not measured) |

Slow tier and whole-workspace runs: left to the PR check (AGENTS.md rule 10).

## Audits (diff `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: no output.
2. No-stub (case-insensitive): no output.
3. Name guard: `name-terms: stdin 3494 lines, 0 hits`, exit 0.
4. PI: `scripts/verify.sh --local --only pi-sweep --only declared-pi-audit` -> `PASS pi-sweep`, `PASS declared-pi-audit (clean)`, `RESULT: PASS`. The deity records keep their `pi` provenance; only a fact grant was added.
5. Wired integration (four checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

## Does not cover
- The desktop gate proves only pf_Cleric's two rows (an NG cleric of an NG deity) plus no new difference in the other 35 gate tests; the unit tests add an LE cleric of an LE deity. No committed build is an evil cleric, a neutral cleric of a good deity, or a cleric with no deity (`Deity Named none` still never holds: `facts.deity` is not filled by this change).
- The alignment row now decides every `Holdable::Alignment` gate on a loaded PF character (before it was always undecided); the picked tests and the desktop gate saw no other row move, but alignment-gated lines on characters outside the committed builds were not inspected one by one.
- A bio alignment written in other words than the nine names (e.g. `NG`, `Unaligned`) states no alignment.
- The Choice-by-label match is proven for the cleric's Channel Energy pick; other pools whose picks are saved as words were not enumerated.
- `DeityInPantheon`, `DeityGrantsDomain` and `AlignmentMatchesDeity` stay undecided.
