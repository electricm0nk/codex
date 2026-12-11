---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
target_version: 0.45.0
artifact_type: content-unit-inventory
date: 2026-12-03
status: planning — baselines measured or quoted 2026-12-03 on `dbf1b52b66`; Epic 0 re-measures each one
---

# STC-45 Content-Unit Inventory

This file says what STC-45 counts, and the baseline of each count. A count without its command is not in this
file, or it is marked **estimate**. Every count is taken with `awk` or Python (never `grep -o`). A count that
moves a baseline is confirmed by a second implementation in the card that uses it.

## §1 The choice site (E2.1 – E2.4)

**Definition.** One place where a class gives the player a choice at a level, as listed by the class-feature
census (`src/rules_core/ability_budget.rs:2608-2973`, fixture `tests/fixtures/abilities/choice-sites.json`).

| Unit kind | Baseline | Command |
|---|---|---|
| Choice sites the census lists | 1329 — measured by E0.10 on `7ba799db56`, 2026-12-03 | `awk -F' [\|] ' '/^\| /{t+=$4} END{print t}' artifacts/epic_0/class-feature-census.txt` (the census output; re-made by `cargo test --locked -j 8 --lib ability_budget_class_features_census_every_class_granted_choice_site -- --ignored --nocapture`) |
| Sites by state | reachable 1001, own sub-tab 224, unreachable 47, removes picks 30, granted (one option) 24, data gap 2, granted (its class's domains) 1 — of 1329 | `awk -F' [\|] ' '/^\| /{s[$2]+=$4} END{for(k in s) print s[k], k}' artifacts/epic_0/class-feature-census.txt` |
| Sites the converted data cannot reach (`PI redaction:` 35, `converter:` 6) | 41 of 1329 — measured by E0.10 (was 42 quoted from SD-43 E3.30 with `converter:` 7; corrected) | `awk -F' [\|] ' '$2=="unreachable"{split($3,a,":"); c[a[1]]+=$4} END{for(k in c) print c[k], k}' artifacts/epic_0/class-feature-census.txt` (a second count in Python agrees: E0.10 receipt) |
| Sites behind an engine gate (`engine gate:`) | 6 of 1329 — measured by E0.10; unchanged | the same |

## §2 The counted thing a character has (E2.5 – E2.8)

| Unit kind | Baseline | Command |
|---|---|---|
| Override flags | 10 | `awk '/pub enum OverrideFlag/,/^}/' apps/desktop/src-tauri/src/character_ledger.rs \| grep -c ','` |
| Count switches to remove | 2 | `git grep -c 'IgnoreFeatBudget\|IgnoreAbilityBudget' -- apps/desktop/src-tauri/src/character_ledger.rs` |
| Custom grant target kinds | 3 | read at `apps/desktop/src-tauri/src/character_custom.rs:302-310` |
| Counts to police (feats, pool picks, spells known, spellbook "add", skill points; not spellbook "copy") | 5 | `technical-design.md §2.1` |
| Classes with a spells-known rule | not measured | `grep -rn "unmet_.*_known_spell_conditions\b" src/rules_core/pilot_compute \| grep "fn " \| awk 'END{print NR}'` |

## §3 The test character and the difference (E1, E4.13)

Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`): E4.13 and the difference count of 0. Here the count may only go down.

**Definition.** A test character is one folder of `tests/fixtures/pcg_characters/` with a `.pcg`, a value
export and a PDF. A difference is one (character, value) pair where PCGen's export and our sheet do not agree
and no `ruled` entry covers it.

| Unit kind | Baseline | Command |
|---|---|---|
| Committed test characters | 0 | `ls tests/fixtures/pcg_characters/*/*.pcg 2>/dev/null \| awk 'END{print NR}'` |
| Pathfinder 1e classes we hold (one build each) | not measured | E1.3: `ls data/sheet_rules/*/class/ \| awk '/\.json$/' \| sort -u \| awk 'END{print NR}'` (E1.3 confirms the folder name and removes prestige and NPC classes by a named rule) |
| Differences | 10818 rows, 77 mechanisms, 23 cards over 62 compared files (E1.7, `python3 scripts/oracle_harness/check_difference_table.py artifacts/epic_1/difference-table.tsv --lists tests/fixtures/pcg_characters --mechanisms artifacts/epic_1/e1.7/mechanisms.tsv --board kanban.md`, paths from the package folder and the repo root); at authoring: not measured, Aonghus alone 28 explained rows + 7 seen defects | E1.7: the row count of `artifacts/epic_1/difference-table.tsv` |
| Local sample files (never committed) | 2 + 36 | `ls ~/workspace/outbox/codex/samples/*.pcg \| wc -l`; `find ~/workspace/outbox/codex/samples/github -name '*.pcg' \| awk 'END{print NR}'` |
| Body slots each character fills | 16 | `awk '/pub enum BodySlot/,/^}/' src/rules_core/body_slots.rs \| awk '/^    [A-Z][A-Za-z]*,/' \| awk 'END{print NR}'` (not run today; the 16 names are in `intake.md` 5e) |

## §4 The book (E0.5, E4.10, E4.11)

Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`): E4.10 and E4.11 (the new-book path; Adventurer's Armory 2, Melee Tactics Toolbox). STC-45 brings in no book.

**Definition.** One PCGen folder with a `.pcc` under `$PCGEN_CORPUS_ROOT/pathfinder/`, mapped to at most one of
our folders by `scripts/supersession_register_gate.py` `BOOK_DIRS`.

| Unit kind | Baseline | Command |
|---|---|---|
| Our book folders | 37 | `ls -d data/sheet_rules/*/ \| grep -v '/_' \| awk 'END{print NR}'` |
| PCGen Paizo folders we lack, by folder name | 263 — **estimate** (name match, not the mapping table) | `intake.md` item 7; replaced by E0.5 |
| Their share of PCGen's Paizo data lines | 36,948 of 130,493 (≈ 28%) — **estimate**, same method | the same |
| Books STC-45 brings in | 2 + what E1.4 names | `awk -F'\t' '$NF=="needed-by-test-set"' artifacts/epic_0/book-census.tsv \| awk 'END{print NR}'` (*new*) |
| Places a new book changes | about 20, not proven complete | `technical-design.md §4.3`; E4.10's checker |

## §5 Spell lists, class mixes, lines, names (E0.6 – E0.9)

| Unit kind | Baseline | Command |
|---|---|---|
| Hard-coded class spell lists | 12 | `grep -n '_SPELL_LIST:' src/rules_core/rules_catalog/*/*_spell_list.rs \| awk 'END{print NR}'` |
| (class, spell) pairs PCGen has and we lack | not measured; at least 6 (Olaf) | E0.6 |
| (class, level) pairs a mix rejects | not measured | E0.7 |
| `.pcg` line kinds sent to Custom wrongly | not measured; at least 4 | E0.8 |
| Equipment rows with a wrong name | not measured; at least 2 kinds | E0.9 list (a) |
| `.pcg` items not matched | not measured; at least 3 | E0.9 list (b) |

## §6 The text field (E5)

| Unit kind | Baseline | Command |
|---|---|---|
| Users of the CodeMirror editor | 4 | `grep -rIl MarkdownEditor apps/desktop/src \| grep -v 'test\|editor/' \| awk 'END{print NR}'` |
| Non-test files with a plain `<textarea` | 7 (6 change; `App.tsx` stays) | `grep -rIl '<textarea' apps/desktop/src --include=*.tsx \| grep -v '\.test\.' \| awk 'END{print NR}'` |
| Files that import CodeMirror, Lezer or `marked` | 10 | `grep -rlE "from ['\"](@codemirror\|@lezer\|marked)" apps/desktop/src \| awk 'END{print NR}'` |

## §7 The choice in the other two games (E6)

E6.1 and E6.6 write the censuses; their verdict counts become this section's rows.

| Starfinder choice sites (E6.1, `artifacts/epic_6/sf-choice-census.tsv`, 292 rows) | Count | Command |
|---|---|---|
| cannot pick | 161 | `awk -F'\t' 'NR>1{n[$9]++} END{for(k in n) print n[k], k}' artifacts/epic_6/sf-choice-census.tsv` |
| cannot change | 90 | same |
| count not enforced | 5 | same |
| granted (a pool line that holds its chooser record) | 5 | same |
| creation fact (the class key ability) | 1 | same |
| not a class, theme, race or archetype choice (feat, item) | 30 | same |
| ok | 0 | same |
| option rows whose gate is not enforced (hidden under `cannot change`) | 30 | `awk -F'\t' 'NR>1 && $7=="no"' artifacts/epic_6/sf-choice-census.tsv \| awk 'END{print NR}'` |

Cyberpunk RED: not measured; deferred by the operator on 2026-12-04 (`forward-scope-register.md` P-7).

At E6.4's close (`6896a61271`): 192 `ok`, 26 `cannot pick`, 1 `cannot change`, 30 `no record grants it`
(the first command above). The 27 open rows are `../stc-47-intake.md` item 10 (17 of E6.4, 10 of E6.5, skill
ranks). Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`). Count: `awk -F'\t' 'NR>1 && ($9=="cannot pick"||$9=="cannot change")' artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}'` prints 27.

## §7a Spells (E8)

| Unit kind | Baseline | Command |
|---|---|---|
| Spellcasting classes by kind (class records whose PCGen class has CAST or KNOWN rows) | 47 of 71 class records with a spell token: knows 17, prepares from the list 8, spellbook 6, other: extracts 2, other: psionics 14; 23 more advance another class, 1 is not a caster (E8.1) | `awk -F'\t' '$1=="class"{c[$4]++} END{for(k in c) print c[k], k}' artifacts/epic_8/spell-surface-census.tsv` |
| Spell records without component codes | 518 of 2462 base spell records (4734 Pathfinder spell records; the other 2272 are `.MOD`, `.COPY`, commented or line-less records) (E8.1) | `awk -F'\t' 'NR>1 && $3=="base" && $4=="no"' artifacts/epic_8/spell-fields.tsv \| awk 'END{print NR}'` |
| Equipment records that give a spell | 1351 records, 1614 item-spell rows; 310 rows state uses per day (E8.1) | `awk -F'\t' 'NR>1{r[$2]=1; n++} END{c=0; for(k in r) c++; print c, n}' artifacts/epic_8/item-spells.tsv` |

## §8 Whole-repo figures

| Unit kind | Baseline | Command |
|---|---|---|
| UI smoke rows | 238 | `python3 -c "import json;print(len(json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows']))"` |
| The six baseline values | stale | `bash scripts/verify.sh --show-actuals` (E0.4) |
| Cards | 85 at authoring; 90 on 2026-12-05, after Epic 4 and E6.5 left (`decisions.md §15`) | `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/' kanban.md \| awk 'END{print NR}'` |
