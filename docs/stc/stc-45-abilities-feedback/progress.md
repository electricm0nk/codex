---
canonical: true
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
target_version: 0.45.0
date: 2026-12-03
status: running — run 1 (r1) started 2026-12-03
---

# STC-45 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 2 | 1 | C0 complete |
| E0 instruments and censuses | 12 | 0 | not started |
| E1 test set and comparison | 8 | 0 | not started |
| E2 counts, adds and picks | 11 | 0 | not started |
| E3 gear and weapons | 9 | 2 | E3.1 complete; E3.2 complete (already true, test `7a04e095a6`) |
| E4 the import | 14 | 0 | not started |
| E5 one editor | 7 | 0 | not started |
| E6 Starfinder and Cyberpunk RED | 10 | 0 | not started |
| E7 closure | 5 | 0 | not started |
| E8 spells | 7 | 0 | not started |

Re-derive: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++} END {for (e in n) print e, n[e], c[e]+0}' kanban.md | sort`.

## Run handle

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`.)

| Run | Started | Script | Cards (`only`) | Workflow run id |
|---|---|---|---|---|
| r1 | 2026-12-03 | `artifacts/cycle_0/workflow.js` (generated at the C0 commit) | runs A and B and E6.1: 56 dispatched cards; 22 shards (`artifacts/cycle_0/run1_shards.json`) | `wf_95e266ca-b50` (task `wiztt9s5i`); script at `093d0279ce` |
| r2 | 2026-12-03 | `artifacts/cycle_0/workflow.js`, regenerated (it reads the board at each wave, E0.3; tokens are also lock folders across runs) | the two lanes r1 stopped: editor (E5.3 – E5.MC) and spells (E8.2 – E8.MC, E8.7 – E8.9): 14 cards. r1 is still live in the other six lanes; r1 never dispatches a card of these two lanes again (its script holds a stopped card's dependants back) | `wf_de6368e9-447` (task `wlxfk8t7d`); script at `b4509f374c` |
| r3 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated | r2 returned (E5.3, E8.2, E8.7, E8.8 complete; it stopped at wave 2 because the board could not be read while the lead renamed E8.9 to E8.10; the board passes `checkBoard` now: 91 rows). r3 takes the lanes r1 does not hold: tests (E1.4 again with Cargo `all`, then E1.5 – E1.MC), editor (E5.4 – E5.MC), spells (E8.3 – E8.6, E8.10, E8.MC): 15 cards. REDs re-run 2026-12-04, 15 of 15 non-zero (`python3 -I artifacts/cycle_0/run_reds.py E1.4 E1.5 E1.6 E1.7 E1.MC E5.4 E5.5 E5.6 E5.MC E8.3 E8.4 E8.5 E8.6 E8.10 E8.MC`). r1 is live in engine (E2.1) and holds main and gear | `wf_0c648e4f-5f5` (task `w45oxvalb`); script at `f2d7221d9e` |
| r4 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated with the board-read fix (a per-row sum; 4 attempts) | r3 returned (E1.4, E5.4 complete; stopped at wave 2 on the same board-read slip as r2: the board agent miscopied row E7.4). r4 takes the same three lanes: tests (E1.5 – E1.MC), editor (E5.5 – E5.MC), spells (E8.3 – E8.6, E8.10, E8.MC): 13 cards. REDs re-run 2026-12-04, 13 of 13 non-zero. r1 is live: E0.MC in main, then engine and gear | `wf_2bd4cd37-a89` (task `wy8kdxz1x`); script at `71317d628e` |

**Lead's choices for the run script (C0 receipt, "Rulings and defaults applied"):** in-run re-dispatch of a
`partial` or `declined` card, up to 2 more agents; a proven "already true" decline is closed by the next agent;
the lead's RED is a cheap read-only check and the agent runs the full acceptance command first; a `data` lock;
one fixed lock order.

## Dispatch log

(One row per dispatched card: card, time, the RED command, its exit code and failing line.)

**Run r1, recorded 2026-12-03 at `87b4b4ea02` by `python3 -I artifacts/cycle_0/run_reds.py` (56 checks, 0 exited 0).**
Each is a cheap check of the pre-change tree, not the card's full acceptance command.

| Card | RED command | Exit | Failing line |
|---|---|---|---|
| C1 | `test "$(node -p "require('./apps/desktop/package.json').version")" = 0.45.0` | 1 | (no output: the thing the check looks for is absent) |
| E0.1 | `test -f scripts/wait_for.py` | 1 | (no output: the thing the check looks for is absent) |
| E0.2 | `grep -q '"busy"' scripts/test_timing.py` | 1 | (no output: the thing the check looks for is absent) |
| E0.3 | `grep -qi 'dry' docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/workflow.template.js` | 1 | (no output: the thing the check looks for is absent) |
| E0.4 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/E0.4_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.5 | `test -f scripts/book_census.py` | 1 | (no output: the thing the check looks for is absent) |
| E0.6 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/class-spell-lists.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.7 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/multiclass-members.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.8 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/pcg-line-routing.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.9 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/equipment-names.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.10 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/class-feature-census.txt` | 1 | (no output: the thing the check looks for is absent) |
| E0.P | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/run-plan.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.MC | `! awk -F'\|' '$2 ~ /^ E0\.([0-9]+\|P) / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E1.1 | `grep -q 'MISFIRE' scripts/oracle_harness/sheet-totals.txt.ftl && ls tests/fixtures/pcg_characters/*/*.pdf` | 1 | (no output: the thing the check looks for is absent) |
| E1.2 | `test -f tests/fixtures/pcg_characters/difference-count.txt` | 1 | (no output: the thing the check looks for is absent) |
| E1.3 | `test -f scripts/oracle_harness/check_builds.py` | 1 | (no output: the thing the check looks for is absent) |
| E1.4 | `ls tests/fixtures/pcg_characters/*/*.pcg` | 2 | ls: cannot access 'tests/fixtures/pcg_characters/*/*.pcg': No such file or directory |
| E1.5 | `test -d tests/fixtures/pcg_characters/drizzt_dourden` | 1 | (no output: the thing the check looks for is absent) |
| E1.6 | `git grep -q CODEX_SAMPLE_DIR -- crates apps src` | 1 | (no output: the thing the check looks for is absent) |
| E1.7 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_1/difference-table.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E1.MC | `! awk -F'\|' '$2 ~ /^ E1\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E2.1 | `git grep -q neutral_key -- src/bin/enrich_class_raw_tokens.rs crates/codex-ingest/src/pcgen_import/member_typing.rs` | 1 | (no output: the thing the check looks for is absent) |
| E2.2 | `! git grep -q 'PI redaction' -- src/rules_core/ability_budget.rs` | 1 | (no output: the thing the check looks for is absent) |
| E2.3 | `! git grep -q 'converter:' -- src/rules_core/ability_budget.rs` | 1 | (no output: the thing the check looks for is absent) |
| E2.4 | `! git grep -q UNREACHABLE_CARDS -- src` | 1 | (no output: the thing the check looks for is absent) |
| E2.5 | `git grep -q 'feat_budget' -- apps/desktop/src/characterHub/customModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E2.6 | `git grep -q 'copy_from_spellbook\\|CopyFromSpellbook' -- apps/desktop/src-tauri/src` | 1 | (no output: the thing the check looks for is absent) |
| E2.7 | `git grep -q 'GM granted after the big fight' -- apps/desktop/src-tauri/src` | 1 | (no output: the thing the check looks for is absent) |
| E2.8 | `test "$(git grep -n -i 'ignoreFeatBudget\\|ignoreAbilityBudget' -- apps src crates \| awk '!/legacy/' \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| E2.9 | `git grep -qi 'stack' -- crates/codex-ingest/src/sheet_rule/convert.rs` | 1 | (no output: the thing the check looks for is absent) |
| E2.10 | `git grep -q 'x2' -- apps/desktop/src/characterHub/abilitySubTabModel.test.ts` | 1 | (no output: the thing the check looks for is absent) |
| E2.MC | `! awk -F'\|' '$2 ~ /^ E2\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E3.1 | `git grep -qi 'empty first?' -- apps/desktop/src` | 1 | (no output: the thing the check looks for is absent) |
| E3.2 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_3/E3.2_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E3.3 | `git grep -qi 'iterative' -- apps/desktop/src/characterHub/weaponsTabModel.ts src/rules_core/pilot_compute_corpus.rs` | 1 | (no output: the thing the check looks for is absent) |
| E3.4 | `git grep -qi 'dex' -- src/rules_core/pilot_compute/damage_total.rs` | 1 | (no output: the thing the check looks for is absent) |
| E3.5 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_3/E3.5_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E3.6 | `git grep -qi '"capacity"' -- data/sheet_rules/ultimate_combat/equipment/rifle_pepperbox.json` | 1 | (no output: the thing the check looks for is absent) |
| E3.7 | `git grep -qi 'misfire' -- apps/desktop/src/characterHub/weaponsTabModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E3.8 | `git grep -qi 'misfire' -- apps/desktop/src-tauri/src/print/blocks/gear.rs` | 1 | (no output: the thing the check looks for is absent) |
| E3.MC | `! awk -F'\|' '$2 ~ /^ E3\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E5.1 | `git grep -q mdxeditor -- apps/desktop/package.json` | 1 | (no output: the thing the check looks for is absent) |
| E5.2 | `git grep -qi mdxeditor -- apps/desktop/src/editor` | 1 | (no output: the thing the check looks for is absent) |
| E5.3 | `git grep -qi mdxeditor -- apps/desktop/src/campaign/tabs` | 1 | (no output: the thing the check looks for is absent) |
| E5.4 | `test "$(grep -rIl '<textarea' apps/desktop/src --include=*.tsx \| grep -v '\.test\.' \| awk 'END{print NR}')" = 1` | 1 | (no output: the thing the check looks for is absent) |
| E5.5 | `test "$(grep -rlE "from ['\"](@codemirror\|@lezer\|marked)" apps/desktop/src \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| E5.6 | `git grep -qi 'markdown' -- apps/desktop/src-tauri/src/print/blocks/notes.rs apps/desktop/src-tauri/src/print/blocks/bio_notes.rs` | 1 | (no output: the thing the check looks for is absent) |
| E5.MC | `! awk -F'\|' '$2 ~ /^ E5\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E6.1 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E8.1 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_8/spell-surface-census.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E8.2 | `git grep -qi 'school' -- apps/desktop/src/characterHub/spellDialogModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E8.3 | `git grep -qi 'component' -- apps/desktop/src/characterHub/spellsTabModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E8.4 | `git grep -qi 'not castable yet' -- apps/desktop/src` | 1 | (no output: the thing the check looks for is absent) |
| E8.5 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_8/E8.5_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E8.6 | `git grep -qi 'tick\\|checkbox' -- apps/desktop/src-tauri/src/print/blocks/spells.rs` | 1 | (no output: the thing the check looks for is absent) |
| E8.MC | `! awk -F'\|' '$2 ~ /^ E8\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |

**Run r2, recorded 2026-12-03 at `7a120b602a` + this commit's board, by `python3 -I artifacts/cycle_0/run_reds.py E5.3 E8.2 E8.7 E8.8 E8.9 C2`.** E5.4 – E5.MC, E8.3 – E8.6 and E8.MC keep their r1 rows above (not yet dispatched in r1; re-run today: still non-zero).

| Card | RED command | Exit | Failing line |
|---|---|---|---|
| E5.3 | `! grep -q 'Blocked on a cargo slot' docs/stc/stc-45-abilities-feedback/artifacts/epic_5/E5.3_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E8.2 | `git grep -qi domain -- apps/desktop/src/characterHub/spellDialogModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E8.7 | `test "$(awk -F'\t' '$1=="class" && $9=="E8.7"' docs/stc/stc-45-abilities-feedback/artifacts/epic_8/spell-surface-census.tsv \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| E8.8 | `test "$(awk -F'\t' '$1=="class" && $9=="E8.8"' docs/stc/stc-45-abilities-feedback/artifacts/epic_8/spell-surface-census.tsv \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| E8.9 | `test "$(awk -F'\t' '$1=="class" && $9=="E8.9"' docs/stc/stc-45-abilities-feedback/artifacts/epic_8/spell-surface-census.tsv \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| C2 | `test "$(git grep -n -i 'retire in 0\.46' -- scripts \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |

## Operator replies

(Relayed replies are marked: the lead did not hear them directly.)

(One line per reply, dated, quoted. A `decisions.md §12` overrule is written here and in `decisions.md`.)

- 2026-12-03 — scope: "approved."
- 2026-12-03 — models: "ok, let's go with 2." (`decisions.md §11c`)
- 2026-12-03 — **relayed** by session codex-a5 (two messages): "I want to bump all pathfinder related content to STC-47. STC-46
  should be pure Solaris Arcanum." and, to the peer's A/B question on the legacy wire values, "B" (move them to 0.47).
  Applied: `decisions.md §11d`; `docs/stc/stc-47-intake.md`; card C2.
- 2026-12-03 — **relayed** by session codex-a5 (third message): "lets drop the pathfinder folder moves into STC-47, also add
  the implementation of the 3rd party import system to that packages ingress (we'll hammer out details there later)".
  Applied: `docs/stc/stc-47-intake.md` items 5 and 6. Nothing in this package changes.
- 2026-12-03 — the operator, after the lead reported default D-21 (psionic powers deferred as P-7): "Do not defer politics."
  Read by the lead as "Do not defer psionics". Applied: D-21 overruled; P-7 removed; card E8.9 becomes E8.10 with
  the build in scope (a new id, so run r2's dispatch note for E8.9, which said to defer, cannot reach it).
- 2026-12-03 — the test guest: "I want to ensure that it gets used as the default answer to all tests going forward" and
  "I want it to be A place where tests run. It's the fast lane, not the only lane". Applied: `decisions.md §11e`; card C3.
- 2026-12-03 — pace: "Let's try to go as wide and quickly as possible." Weekly quota resets on the morning of
  2026-12-09; a one-time reset may be used before 2026-12-10. See `decisions.md §11b`.

## Operator questions

**None blocks a card.** Three lead defaults the operator may overrule at any time (`decisions.md §12`):

- **D-20 (E8.2):** the Domain filter lists every domain the offered spell records name, for a class that has domains. Not taken: wait for a domain picker.
- **D-21 (E8.9): overruled by the operator** (see Operator replies). Powers are in scope: card E8.10.
- **D-22 (E8.7, E8.8):** a class with no stated per-level spellbook number keeps the borrowed wizard rule, marked `borrowed`; the bestiary racial-caster classes stay in scope.

(A card that needs a ruling writes its question here: what blocks, what was tried, the exact ruling needed.)

## Cycle log

| Card | Date | Status | SHA | Receipt |
|---|---|---|---|---|
| C0 | 2026-12-03 | complete | `ae2e264204` | `artifacts/cycle_0/C0_cycle_receipt.md` |
| C1 | 2026-12-03 | complete | (this commit) | `artifacts/cycle_0/C1_cycle_receipt.md` |
| E1.1 | 2026-12-03 | complete | `d5f4415be2` | `artifacts/epic_1/E1.1_cycle_receipt.md` |
| E6.1 | 2026-12-03 | complete | `6a9e3adce6` | `artifacts/epic_6/E6.1_cycle_receipt.md` |
| E3.1 | 2026-12-03 | complete | `580d1d9ddc` | `artifacts/epic_3/E3.1_cycle_receipt.md` |
| E1.2 | 2026-12-03 | complete | `6ac463850b` | `artifacts/epic_1/E1.2_cycle_receipt.md` |
| E1.3 | 2026-12-03 | complete | `741153427b` | `artifacts/epic_1/E1.3_cycle_receipt.md` |
| E1.4 | 2026-12-03 | blocked-escalated | `81811b172d` (on `stc45/e1.4-characters`) | `artifacts/epic_1/E1.4_cycle_receipt.md` |
| E2.1 | 2026-12-04 | complete | `defc4ad53d` | `artifacts/epic_2/E2.1_cycle_receipt.md` |
| E5.4 | 2026-12-04 | complete | `09a2404679`, `a8d7c9e8ba` | `artifacts/epic_5/E5.4_cycle_receipt.md` |
| E5.5 | 2026-12-04 | complete | `3e98d80335` | `artifacts/epic_5/E5.5_cycle_receipt.md` |

## Discovered

(Cards found during the run, each with the card that found it.)

- E8.7, E8.8, E8.9 — found by E8.1 (`artifacts/epic_8/E8.1_cycle_receipt.md`): casters whose casting rows the
  surfaces miss (5), casters the engine emits no casting row for (17), psionic classes (14).

## Open blockers

- **E8.2 — the domain filter (2 of 6 E8.2 census rows), both add-spell windows.** Needs, all three:
  1. **A cargo slot** (1) for the spells lane: the change is Rust and must build, pass clippy and run its tests.
  2. **Write scope** for `src/rules_core/spell_resolver.rs` (`SpellCatalogRow` gains the record's domain levels),
     the generated per-book spell tables that row is read from and their generator
     (`crates/codex-ingest/src/bin/ingest_spells.rs`; the tables carry no domain data today, so this is a
     re-emit of generated Rust, not a corpus regeneration), and `apps/desktop/src-tauri/src/spell_catalog.rs`
     (`SpellCatalogEntryDto`).
  3. **A ruling on scope:** decisions.md §11 says "filters by level, school and domain"; the card says "domain (for a
     class that has domains)", but no domain picker exists, so a character's domains are unknown. Options: (a) for a
     class that has domains, the Domain drop-down lists every domain the offered records name; (b) wait for a domain
     picker (a new card). No §12 default covers it.
  Tried: attempt 1 finished level + school; attempt 2 (no cargo slot) confirmed the data is absent from
  `SpellCatalogRow` and stopped. E8.3 and later spells-lane cards wait on this.
| E0.1 | 2026-12-03 | complete | (this commit) | `artifacts/epic_0/E0.1_cycle_receipt.md` |
| E0.2 | 2026-12-03 | complete | (this commit) | `artifacts/epic_0/E0.2_cycle_receipt.md` |
| E0.5 | 2026-12-03 | complete | `7c190587e6` | `artifacts/epic_0/E0.5_cycle_receipt.md` |
| E0.3 | 2026-12-03 | complete | (this commit) | `artifacts/epic_0/E0.3_cycle_receipt.md` |
| E0.6 | 2026-12-03 | complete | `499deb4a8b` | `artifacts/epic_0/E0.6_cycle_receipt.md` |
| E0.8 | 2026-12-03 | complete | `99115cd8c5` | `artifacts/epic_0/E0.8_cycle_receipt.md` |
| E5.1 | 2026-12-03 | complete | `8a7cd448fa` | `artifacts/epic_5/E5.1_cycle_receipt.md` |
| E0.9 | 2026-12-03 | complete | `b843a0e4d7` | `artifacts/epic_0/E0.9_cycle_receipt.md` |
| E5.2 | 2026-12-03 | complete | `02c88dad8e` | `artifacts/epic_5/E5.2_cycle_receipt.md` |
| E5.3 | 2026-12-03 | blocked-escalated | `3d330e24a7` | `artifacts/epic_5/E5.3_cycle_receipt.md` |
| E8.1 | 2026-12-03 | complete | `2464d2e0ad` | `artifacts/epic_8/E8.1_cycle_receipt.md` |
| E8.2 | 2026-12-03 | partial | `7b63811fa5` | `artifacts/epic_8/E8.2_cycle_receipt.md` |
| E8.2 (attempt 2) | 2026-12-03 | blocked-escalated | `7b63811fa5` | `artifacts/epic_8/E8.2_cycle_receipt.md` |
| E0.7 | 2026-12-03 | complete | `f65f252dba` | `artifacts/epic_0/E0.7_cycle_receipt.md` |
| E0.10 | 2026-12-03 | complete | `01d3387bd2` | `artifacts/epic_0/E0.10_cycle_receipt.md` |
| E5.3 (r2) | 2026-12-03 | complete | `1d3b5d0cdb` | `artifacts/epic_5/E5.3_cycle_receipt.md` |
| E8.2 (attempt 3, r2) | 2026-12-03 | complete | `3e3cae5790` | `artifacts/epic_8/E8.2_cycle_receipt.md` |

**Cleared by the lead, 2026-12-03 (both cards dispatched again in run r2):**

- **E8.2:** (1) the board row now has Cargo `1`; (2) write scope granted in the dispatch note for `src/rules_core/spell_resolver.rs`, the spell tables' generator `crates/codex-ingest/src/bin/ingest_spells.rs` and the tables it re-emits, and `apps/desktop/src-tauri/src/spell_catalog.rs`, each named as a fence exit in the receipt; (3) the scope question takes lead default D-20.
- **E5.3:** the board row now has Cargo `1`.
- **The cause of both (a board error, class-wide):** a card whose acceptance is a UI smoke row builds the desktop crate, and six such rows said Cargo `no`. Fixed on the board for E3.7, E5.3, E5.4, E6.3, E8.2, E8.3 (`awk -F'|' '$3 ~ /tab|window|text boxes|Tab/ && $8 ~ /no/' kanban.md` now prints E5.5 only, which has no smoke row). E3.7 is still in run r1 with no slot; it will stop there and is dispatched again with a slot.
- **Order across the two live runs (board dependencies, so it is held by the script):** E8.3 now also waits for E2.1 and E3.6 (one writer in `data/`); E2.8 now also waits for E5.4 and E8.3 (one holder of `sheet`).

Open now: (none)
| E0.4 | 2026-12-03 | complete | `(this commit)` | `artifacts/epic_0/E0.4_cycle_receipt.md` |
| E3.2 | 2026-12-03 | declined | `7a04e095a6` | `artifacts/epic_3/E3.2_cycle_receipt.md` |
| E3.2 | 2026-12-03 | complete (attempt 2: already true, standing ruling) | `7a04e095a6` | `artifacts/epic_3/E3.2_cycle_receipt.md` |
| E0.P | 2026-12-03 | complete | `a64da29eaf` | `artifacts/epic_0/E0.P_cycle_receipt.md` |
| E3.3 | 2026-12-03 | complete | `1187538a91` | `artifacts/epic_3/E3.3_cycle_receipt.md` |
| E8.7 | 2026-12-03 | complete | `02894fc3ac` | `artifacts/epic_8/E8.7_cycle_receipt.md` |
| E8.8 | 2026-12-04 | complete | `0aa4a3672f` | `artifacts/epic_8/E8.8_cycle_receipt.md` |
| E1.4 | 2026-12-04 | complete (r3: 54 characters with both difference lists regenerated in one commit; count 1233 → 10643; both parity gates green) | `e4005af0de` | `artifacts/epic_1/E1.4_cycle_receipt.md` |

- **E1.4 — the 54 test characters (`81811b172d`, held on `origin/stc45/e1.4-characters`).** The card's acceptance is
  met there (54 of 54 `.pcg` with export and PDF, every load clean), but landing the folders on `tranche-45` turns
  both parity gates red (`pcg_import_parity`, `pcg_import_parity_desktop`: every new difference is unlisted and the
  total passes `difference-count.txt`). Needs **one cargo slot per workspace** for the tests lane to cherry-pick the
  commit, regenerate `differences-import.tsv` / `differences-sheet.tsv` with `PCG_PARITY_OUT`, raise
  `difference-count.txt`, and push in one commit (receipt, Remainder). E1.5 waits on it.

**Cleared by the lead, 2026-12-04 (E1.4 is dispatched again in the next run):** the board row now has Cargo `all` (both workspaces build for the two parity gates). The brief for the next attempt: cherry-pick `81811b172d` from `origin/stc45/e1.4-characters`, regenerate `differences-import.tsv` and `differences-sheet.tsv` with `PCG_PARITY_OUT`, raise `difference-count.txt`, push in one commit. Cause: a board error of the same class as E5.3 and E8.2 (a card that changes a gate's input had Cargo `no`).

**Closed, 2026-12-04 (r3):** `e4005af0de` lands the 54 characters with `differences-import.tsv` (1376 rows), `differences-sheet.tsv` (9267 rows) and `difference-count.txt` (10643) in one commit; `pcg_import_parity` 4 passed, `pcg_import_parity_desktop --include-ignored` 9 passed (receipt, GREEN r3).
