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
| E3 gear and weapons | 9 | 1 | E3.1 complete |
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

## Operator replies

(One line per reply, dated, quoted. A `decisions.md §12` overrule is written here and in `decisions.md`.)

- 2026-12-03 — scope: "approved."
- 2026-12-03 — models: "ok, let's go with 2." (`decisions.md §11c`)
- 2026-12-03 — pace: "Let's try to go as wide and quickly as possible." Weekly quota resets on the morning of
  2026-12-09; a one-time reset may be used before 2026-12-10. See `decisions.md §11b`.

## Operator questions

(A card that needs a ruling writes its question here: what blocks, what was tried, the exact ruling needed.)

## Cycle log

| Card | Date | Status | SHA | Receipt |
|---|---|---|---|---|
| C0 | 2026-12-03 | complete | `ae2e264204` | `artifacts/cycle_0/C0_cycle_receipt.md` |
| C1 | 2026-12-03 | complete | (this commit) | `artifacts/cycle_0/C1_cycle_receipt.md` |
| E1.1 | 2026-12-03 | complete | `d5f4415be2` | `artifacts/epic_1/E1.1_cycle_receipt.md` |
| E6.1 | 2026-12-03 | complete | `6a9e3adce6` | `artifacts/epic_6/E6.1_cycle_receipt.md` |
| E3.1 | 2026-12-03 | complete | `580d1d9ddc` | `artifacts/epic_3/E3.1_cycle_receipt.md` |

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
