# STC-51 card plan (cycle 0)

Package `stc-51-ui-testing-fixes`. Source of scope: `docs/stc/stc-51-intake.md` (16 items, 2 rulings, the answers of 2026-12-27).
This page is made from `card-plan.json` in this folder; the JSON is the source. The scout record is in `scout/`.

Count: 29 work cards and 3 closure cards, 32 in all (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));print(d['card_count'])"`).

Nothing was run to make this plan: no build, no test, no app. A cause the scouts did not prove is written as a guess in its card, and the card's first step is to prove it.

## Parallel and serial map

| Epic / Cycle | Parallel? | Tier | Notes |
|---|---|---|---|
| **E0: Measured truth: totals on every operator sample, and the tab-switch measure** | | | |
| E0.1 Totals check reads every operator sample and fails on a difference its open-work list does not hold | yes-always | opus | medium; waits for nothing; items: ruling 2, item 2, item 8, item 9, item 10 |
| E0.2 PCGen's export and the gates hold the skill points left and the languages | yes-after-E0.1 | opus | medium; waits for E0.1; items: ruling 2, item 4, item 5 |
| E0.3 Measured run: PCGen export and totals of every operator sample, written as the package's first receipt | yes-after-E0.2 | opus | small; waits for E0.1, E0.2; items: ruling 2, item 2, item 3, item 4, item 7, item 8, item 9, answers 2026-12-27 (the two questions the lead closed) |
| E0.4 Measure a tab switch: click to settled screen, split into command time and screen time | yes-always | opus | medium; waits for nothing; items: item 11, answer 3, CODEX-150, CODEX-411, CODEX-412 |
| **E1: The import: mapping and totals** | | | |
| E1.1 Import: an item's own eqmods are not attached a second time | yes-after-E0.3 | opus | small; waits for E0.3; items: item 2, item 3 |
| E1.2 Import: stock PCGen lines land as what they are: templates, traits, favored class, placeholders, region, charged item | yes-after-E1.1 | opus | medium; waits for E1.1; items: item 3 |
| E1.3 Import: GM award lines land as the Misc sub-tab's GM awards, once per time taken | yes-after-E1.2 | opus | medium; waits for E1.2, E0.3; items: item 9, item 3 |
| E1.4 Import: the skill points left match PCGen's total (0 on both samples) | yes-after-E1.3 | opus | medium; waits for E1.3, E0.3; items: item 4, ruling 2 |
| **E2: The attack lines and the estoc** | | | |
| E2.1 Screen: every attack of a full attack on the attack lines; range bands as distance and value | yes-after-E7.2 | sonnet | medium; waits for E0.3, E7.2; items: item 7, item 8 |
| E2.2 Engine: Exotic Weapon Proficiency in a weapon makes it one-handed; the estoc then takes finesse and Slashing Grace | yes-always | opus | large; waits for nothing; items: item 10 |
| E2.3 Weapon feats pick from their own list, and the pick is forced: Estoc for Exotic Weapon Proficiency; Slashing Grace takes Estoc only with it | no | opus | large; waits for E2.1, E2.2, E3.2, E7.4; items: item 10 |
| **E3: The Load list: a rule-pack character is one row like every other** | | | |
| E3.1 Load list: a rule-pack character is one row of the one list, with select, preview, Load and Delete | yes-after-E0.4 | opus | medium; waits for E0.4; items: item 1, ruling 1 |
| E3.2 Load list: Clone, Export and Import for a rule-pack character | yes-after-E3.1 | sonnet | medium; waits for E3.1; items: item 1, ruling 1 |
| E3.3 The list of every place the code treats a rule pack apart from core | yes-always | sonnet | small; waits for nothing; items: ruling 1 |
| **E4: Languages on the screen** | | | |
| E4.1 Screen: one Languages field, wrapping, in the Skills panel and the Biography tab | yes-always | sonnet | medium; waits for nothing; items: item 5, item 6 |
| **E5: The print** | | | |
| E5.1 Print: every feat prints its rules text, matched by rule id; no 'Total' caption under the skills table | yes-always | sonnet | medium; waits for nothing; items: item 16, item 13 |
| E5.2 Print: weapon lines carry the full attack and the range bands; attack boxes hold four values on one line | yes-after-E5.1 | opus | medium; waits for E5.1; items: item 15, item 7, item 8 |
| E5.3 Print: page 1 lists the unarmed attack and the weapons in hand; page 2 lists the other weapons that are equipped or in a pack | yes-after-E5.2 | sonnet | medium; waits for E5.2; items: item 12 |
| E5.4 Print: the languages print in the Bio section, not on page 1 | yes-after-E5.3 | sonnet | medium; waits for E5.3; items: item 14 |
| **E6: Waiting cards a user sees** | | | |
| E6.1 Book labels on the equipment, spell, feat and intelligent-item screens come from the book data (CODEX-424) | yes-always | sonnet | medium; waits for nothing; items: CODEX-424, answer 5 |
| E6.2 Spiked gauntlet weight: the import check sees the worn suit, and the fighter row closes (CODEX-143) | yes-after-E0.2 | opus | small; waits for E0.2; items: CODEX-143, answer 5 |
| E6.3 Rule-pack sheet form: marks drawn at a page position (rules 1.2) (CODEX-135) | yes-always | opus | large; waits for nothing; items: CODEX-135, answer 5 |
| **E7: Speed after a character is loaded** | | | |
| E7.1 Speed: the Biography tab reads its rest text from the saved file, with no sheet compute | yes-after-E0.4 | sonnet | small; waits for E0.4; items: item 11 |
| E7.2 Speed: opening a character computes the sheet once; a gear write recomputes once | yes-after-E4.1 | sonnet | small; waits for E0.4, E4.1; items: item 11, CODEX-150 |
| E7.3 Speed: the static catalogs load once per app run | yes-after-E0.4 | sonnet | small; waits for E0.4; items: item 11 |
| E7.4 Speed: the character and catalog commands run off the main thread | yes-after-E7.1 | opus | medium; waits for E0.4, E7.1; items: item 11, CODEX-150 |
| E7.5 Speed: the engine builds the held set once per compute and reads for every character only the rules that need it (CODEX-411, CODEX-412) | no | opus | large; waits for E0.4, E2.2, E6.2; items: CODEX-411, CODEX-412, item 11, answer 5 |
| E7.6 Speed: a character's tab answers come from one compute per saved state (only if the measure still needs it) | no | opus | large; waits for E7.1, E7.2, E7.3, E7.4, E7.5, E2.3; items: item 11, answer 3, CODEX-150 |
| E7.7 Speed: the tab-switch limit is in the package's check | no | sonnet | small; waits for E7.1, E7.2, E7.3, E7.4, E7.5, E7.6; items: item 11, answer 3 |
| **E8: Closure** | | | |
| E8.1 Closure: screen-test rows for every changed screen, run once | no | opus | medium; waits for E1.4, E2.3, E3.2, E3.3, E4.1, E5.4, E6.1, E6.2, E6.3, E7.7; items: item 1, item 5, item 6, item 7, item 8, item 10, CODEX-150 |
| E8.2 Closure: the architecture docs, the package docs and the release notes say what the code now does | yes-after-E8.1 | sonnet | small; waits for E8.1; items: item 1, CODEX-135, ruling 1 |
| E8.3 Closure: board, branch sweep, pull request into develop, build watch, and the alpha that holds each fix | no | sonnet | small; waits for E8.2; items: answer 4, answer 6, CODEX-424, CODEX-143, CODEX-135, CODEX-150, CODEX-411, CODEX-412 |

Cards that can start at once (they wait for nothing): E0.1, E0.4, E2.2, E3.3, E4.1, E5.1, E6.1, E6.3.

## Files with more than one owner, and their order

| File | Cards | Order |
|---|---|---|
| `crates/codex-ingest/src/pcg_import/map.rs` | E1.1, E1.2, E1.3, E1.4 | E1.1 -> E1.2 -> E1.3 -> E1.4 |
| `docs/architecture/pcg-import.md` | E1.2, E1.3 | E1.2 -> E1.3 (changes with map.rs in the same commit; a test reads it) |
| `crates/codex-ingest/tests/pcg_import_stock_parts.rs` | E1.2, E1.3, E1.4 | E1.2 makes it -> E1.3 -> E1.4 |
| `crates/codex-ingest/tests/pcg_import_parity.rs` | E0.1, E0.2, E6.2 | E0.1 -> E0.2 -> E6.2 |
| `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs` | E0.1, E0.2 | E0.1 -> E0.2 |
| `apps/desktop/src/characterHub/CharacterSheet.tsx` | E4.1, E7.2, E2.1, E2.3 | E4.1 -> E7.2 -> E2.1 -> E2.3 |
| `apps/desktop/src-tauri/src/character_hub.rs` | E7.4, E2.3, E7.6 | E7.4 -> E2.3 -> E7.6 |
| `apps/desktop/src-tauri/src/main.rs` | E0.4, E3.1, E3.2, E2.3, E7.6 | E0.4 -> E3.1 -> E3.2 -> E2.3 -> E7.6 |
| `apps/desktop/src-tauri/src/feat_catalog.rs` | E7.4, E2.3 | E7.4 -> E2.3 |
| `apps/desktop/src-tauri/src/abilities.rs` | E7.4, E7.6 | E7.4 -> E7.6 |
| `apps/desktop/src-tauri/src/print/blocks/rest.rs` | E7.1, E7.4 | E7.1 -> E7.4 |
| `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs` | E5.1, E5.2, E5.3, E5.4 | E5.1 -> E5.2 -> E5.3 -> E5.4 |
| `apps/desktop/src-tauri/src/print/blocks/gear.rs` | E5.2, E5.3 | E5.2 -> E5.3 |
| `apps/desktop/src-tauri/src/print/layout/pf1e.rs` | E5.3, E5.4 | E5.3 -> E5.4 |
| `apps/desktop/src-tauri/src/print/golden/block_vocabulary.json` | E5.3, E5.4 | E5.3 -> E5.4 |
| `apps/desktop/src/characterHub/LoadCharacterScreen.tsx (and its test, buildSteps.ts, packs/character.rs)` | E3.1, E3.2 | E3.1 -> E3.2 |
| `apps/desktop/scripts/ui-smoke/run.mjs (and tab-timing.json, lib/tabTiming.mjs, lib/tabTiming.test.mjs, uiSmokeSpecSchema.test.ts)` | E0.4, E7.7 | E0.4 -> E7.7 |
| `src/rules_core/ (one writer at a time across the folder)` | E2.2, E6.2, E7.5 | E2.2 and E6.2 own different files and may run together; E7.5 runs after both |
| `apps/desktop/scripts/ui-smoke/spec.json` | E8.1 | E8.1 only: work cards leave it alone and name the rows they break |
| `docs/testing/test-inventory.tsv and docs/testing/test-inventory.md` | E0.4, E1.2, E1.3, E2.3, E3.1, E4.1, E7.3, E7.4, E7.6 | landing order: the lead lands one card at a time on tranche-51; each card rebases, adds or changes its own row, and re-renders the .md with scripts/test_inventory.py (never merge the .md by hand) |
| `docs/stc/stc-51-ui-testing-fixes/decisions.md` | E2.2, E5.3, E5.4 | append-only sections in landing order; made at package build |
| `docs/stc/stc-51-ui-testing-fixes/progress.md` | E8.2, E8.3 | E8.2 -> E8.3 |

## Rulings needed from the operator

The operator answered all seven on 2026-12-27 (`decisions.md` D-16); the answer column quotes him. R1 to R7 are Q-1 to Q-7 of `risks-and-open-questions.md` §3.

| # | Question | Options | Pick | Cards | Answer (operator, 2026-12-27) |
|---|---|---|---|---|---|
| R1 | Item 14: after the languages move to the Bio section, a default print has no languages, because the Bio box is off by default. Is that what you want? | Yes: languages print only when the Bio box is ticked / Tick the Bio box by default / Keep languages on page 1 when the Bio box is not ticked | Yes: languages print only when the Bio box is ticked (the ruling as given) | E5.4 | "Yes, only with Bio ticked" |
| R2 | Item 12: a weapon that is Not Carried (on the mule) has no engine numbers today, and an earlier ruling keeps it off the Weapons block. Does it print on page 2? | By name only, marked not carried / With full numbers (new engine rows) / Not at all, as today | By name only, marked not carried | E5.3 | "If it's equipped or in the pack.   Not items that are stashed". Lead's reading: page 2 lists a weapon that is equipped or carried in a pack; a stashed weapon (Not Carried, for example on the mule) does not print. Not the lead's pick; close to 'Not at all' for stashed weapons. |
| R3 | Item 12: where do the other weapons print when the Abilities and Feats section is not ticked? | At the top of whichever page comes second / On a page of their own / At the end of page 1, flowing over | At the top of whichever page comes second | E5.3 | "A page of their own". Option 'On a page of their own', not the lead's pick. |
| R4 | Item 10: the rule that makes the estoc one-handed is the same one for the bastard sword, the katana and the dwarven waraxe. May the fix cover all four? Characters that hold the feat on those weapons get new numbers. | Yes: one rule for every such weapon / Estoc only | Yes: one rule for every such weapon | E2.2 | "All four weapons" |
| R5 | Item 10: today Codex lets an estoc take Weapon Finesse and Swashbuckler Finesse without Exotic Weapon Proficiency (Estoc). Its record says finesse needs the feat. Remove finesse from an estoc held without the feat? | Yes: by the record, finesse only with the feat / No: leave it as today | Yes: by the record, finesse only with the feat | E2.2 | "Yes, by the book" |
| R6 | Ruling 2: the old lists beside your samples hold rows marked codex-rule, oracle-departs and desktop-computes (for example one Craft skill where PCGen has several; Not Carried lines). What happens to them? | All count as open work until you rule on each / You rule on the list now, before the first measured run / They stand as explained | All count as open work until you rule on each | E0.1, E0.3 | "All are open work" |
| R7 | Item 1: core characters on Load Character follow the rule set chosen on the landing. A rule pack is not a rule set. When do rule-pack characters show? | Under every rule set, as today / Only when their pack is chosen on the landing | Under every rule set, as today | E3.1 | "Always, as today" |

## Scope map

| Intake part | Cards |
|---|---|
| item 1 | E3.1, E3.2, E8.1, E8.2 |
| item 2 | E0.1, E0.3, E1.1 |
| item 3 | E0.3, E1.1, E1.2, E1.3 |
| item 4 | E0.2, E0.3, E1.4 |
| item 5 | E0.2, E4.1, E8.1 |
| item 6 | E4.1, E8.1 |
| item 7 | E0.3, E2.1, E5.2, E8.1 |
| item 8 | E0.1, E0.3, E2.1, E5.2, E8.1 |
| item 9 | E0.1, E0.3, E1.3 |
| item 10 | E0.1, E2.2, E2.3, E8.1 |
| item 11 | E0.4, E7.1, E7.2, E7.3, E7.4, E7.5, E7.6, E7.7 |
| item 12 | E5.3 |
| item 13 | E5.1 |
| item 14 | E5.4 |
| item 15 | E5.2 |
| item 16 | E5.1 |
| ruling 1 | E3.1, E3.2, E3.3, E8.2 |
| ruling 2 | E0.1, E0.2, E0.3, E1.4 |
| answer 3 | E0.4, E7.6, E7.7 |
| answer 4 | E8.3 |
| answer 5 | E6.1, E6.2, E6.3, E7.5 |
| answer 6 | E8.3 |
| CODEX-424 | E6.1, E8.3 |
| CODEX-143 | E6.2, E8.3 |
| CODEX-135 | E6.3, E8.2, E8.3 |
| CODEX-150 | E0.4, E7.2, E7.4, E7.6, E8.1, E8.3 |
| CODEX-411 | E0.4, E7.5, E8.3 |
| CODEX-412 | E0.4, E7.5, E8.3 |

Items without a card: none. Answer 6 (no graph refresh) orders no work and is a rule of E8.3.

## Later package (not in STC-51)

- Ruling 1, level 2: one save store and one set of commands for core and rule-pack characters (places 5, 6, 7 and 13 of the scout's list).
- Ruling 1, level 3: one build screen, one sheet view and one print path (places 8 to 11).
- Ruling 1, the engine split (place 12): rule-pack characters are computed by another engine than core characters; none of the three offered levels covers it.
- A portrait for a rule-pack character (core keeps one per character; the Load preview skips it at level 1). Operator, 2026-12-27: "Later package".
- The save guard for skill and school chooser feats, and a wider pick list for any feat that item 10 does not need (lead ruling on E2.3, decisions.md D-19).
- Moving the rest of the sync commands off the main thread (E7.4 moves only those a sheet tab or a sheet write calls).
- Re-exporting the committed characters with the new export keys (skill points left, languages); E0.2 compares them only where an export holds the key.
- A record for the gnome knowledge choice: neither Codex's data nor the pinned PCGen data holds it, so it stays a custom record.
- Whether the two other built-in rule systems count as 'packs' under ruling 1: they already share the core list and commands but each has its own sheet. Not asked by the operator.
- CODEX-193, CODEX-101 and CODEX-178, and the other STC-50 todo cards (converter, tools, test time): out by answer 5.

## Cards

### E0: Measured truth: totals on every operator sample, and the tab-switch measure

#### E0.1 Totals check reads every operator sample and fails on a difference its open-work list does not hold

- Items: ruling 2, item 2, item 8, item 9, item 10
- Tier: opus. Size: medium. Parallel: yes-always. Waits for: nothing.
- Done when: On the operator's machine both import gates (root and desktop) and both held-list tests print one line per operator sample, labelled operator-1, operator-2 by sorted place (no name printed). A sample with no PCGen export fails (an absent samples folder, as in CI, still prints SKIPPED). An operator difference fails by name unless that sample's list in the outbox holds it as `ruled` with a section sign, or as `codex-rule` naming the Codex rule and its ruling; every other mark (fixable, oracle-departs, desktop-computes, an old codex-rule row with no named rule) counts as open work, is printed with a count per sample, and does not pass. Every row of the old lists beside the samples counts as open work, whatever its mark, until the operator rules on it (Q-6, operator 2026-12-27: "All are open work"; decisions.md D-16). A listed row no longer measured fails. `run.sh --operator` exports every sample. A weapon whose export holds only TOTALHIT=+20/+15/+10 is compared attack by attack.
- Failing test first: In pcg_import_parity.rs: a temp samples folder with two .pcg files and one parity/<stem>.txt; the selection returns both, names the one without an export as a failure, and an unlisted operator difference fails through verdict(). In pcg_import_parity_desktop.rs: an export with only WEAPON.0.TOTALHIT=+20/+15/+10 yields <line>.attack.0..2; a row marked fixable is counted open and does not explain its difference.
- Owns: `crates/codex-ingest/tests/common/operator_samples.rs`; `crates/codex-ingest/tests/pcg_import_parity.rs`; `crates/codex-ingest/tests/pcg_import_operator_file.rs`; `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`; `apps/desktop/src-tauri/src/import_operator_file.rs`; `scripts/oracle_harness/pcg_import_parity/run.sh`
- Reads: `docs/stc/stc-51-intake.md`; `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/import-totals-check.md`; `scripts/pcgen-run-character.sh`; `scripts/pcgen-oracle-pin.env`; `scripts/run_tests.sh`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity -- --nocapture`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_operator_file -- --nocapture`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml pcg_import_parity_desktop -- --nocapture`
- Notes: Proven by the scout: operator_pcg() returns one file (operator_samples.rs:42-54); operator differences are only printed (pcg_import_parity.rs:958-962). Every operator run is forced onto this host with RUN_TESTS_GUESTS= (a guest has no samples and would pass as SKIPPED). The outbox lists key every row as build `operator`: re-key them outside the repo. The samples and their content never enter the repo. The codex-rule mark is the one item 10 needs for the Slashing Grace estoc rule. No new test file: the tests go in the two gate files. Q-6 is answered (D-16): no old row passes on its old mark; a row passes only once the operator has ruled on it and its list names that ruling.

#### E0.2 PCGen's export and the gates hold the skill points left and the languages

- Items: ruling 2, item 4, item 5
- Tier: opus. Size: medium. Parallel: yes-after-E0.1. Waits for: E0.1.
- Done when: PCGen's export of each operator sample holds the skill points left and the language list. The desktop gate compares the skill points left with Codex's total minus the saved ranks, from values the desktop crate already holds (skill_point_total in character_ledger.rs, minus the sum of the saved skill ranks), with no new field, and the root gate compares the language list with the imported bio languages. A field is compared only where the export holds its key, so the committed exports and values files are not re-made.
- Failing test first: pcgen_view unit tests in both gate files that read `pcg.skillpoints.unused=` and `pcg.languages=` lines into fields, a compare test where the two sides differ, and one where an export without the keys makes no row.
- Owns: `scripts/oracle_harness/pcg_import_parity/pcg-gear.txt.ftl`; `crates/codex-ingest/tests/pcg_import_parity.rs`; `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`
- Reads: `scripts/oracle_harness/sheet-totals.txt.ftl`; `scripts/oracle_harness/make_build_characters.py`; `apps/desktop/src/characterHub/skillsModel.ts`; `apps/desktop/src-tauri/src/character_ledger.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml pcg_import_parity_desktop`
- Notes: PCGen tokens (scout, proven by reading the pinned source): SKILLPOINTS.UNUSED and LANGUAGES. The Skills panel computes the points left in TypeScript (CharacterSheet.tsx:486-489, skillsModel.ts:235-277); this card neither reads nor changes it. The gate reads the Rust total the level-up ledger already uses (`skill_point_total`, character_ledger.rs:648, crate-internal, so the desktop gate can call it) minus the saved ranks, and adds no DTO field. If that total and the panel's differ on a sample, that is a difference row for E1.4, not a change here. Re-exporting the 55 committed characters is a long run and is not done (AGENTS.md rule 10).

#### E0.3 Measured run: PCGen export and totals of every operator sample, written as the package's first receipt

- Items: ruling 2, item 2, item 3, item 4, item 7, item 8, item 9, answers 2026-12-27 (the two questions the lead closed)
- Tier: opus. Size: small. Parallel: yes-after-E0.2. Waits for: E0.1, E0.2.
- Done when: A receipt holds, for each operator sample, from a fresh PCGen export and a fresh Codex import on this host: Armor Class, hit points, Constitution, the three saves, skill points left (PCGen and Codex), every weapon's attack set and its range increment (Codex against the weapon's record: PCGen's export holds no range field, intake item 7 and 8 notes), the language list, and every difference row with its mark; rows marked fixable are counted as open, and so is every row of the old lists, whatever its mark, until the operator rules on it (Q-6, D-16). It also holds the import log's three lists (kept as custom feats, eqmods kept as text, custom parts not applied), whether each imported weapon copy has combat.weapon_iterative_attack and combat.weapon_range_band rows, and the saved skillAllocations, custom grants and available/spent. Each figure carries its command. The open-row count per sample goes on the board. Every open row that no card's criterion names gets a found card (workflow-instruction.md §2.6), one per group of rows with one cause, naming its rows and its sample; the receipt maps every open row to the card that closes it, so no open row is without an owner when E1 starts.
- Failing test first: No new test: this card runs E0.1's and E0.2's gates, which are red on every difference the open-work list does not hold. The first run must fail on the first sample's Armor Class (29 against 26); if it passes, the gate is wrong and the card stops.
- Owns: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/totals-receipt.md (new)`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/import-totals-check.md`; `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/import-mapping.md`; `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/attack-lines.md`
- Runs: `bash scripts/oracle_harness/pcg_import_parity/run.sh --operator`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity -- --nocapture`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_operator_file -- --nocapture`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml pcg_import_parity_desktop_operator_file -- --ignored --nocapture`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml import_operator_file -- --ignored --nocapture`
- Notes: This is the card every guessed cause waits for. The export cost (about 45 s a file, by the script header) is an estimate, not measured. The exports and the open-work lists stay in the outbox; the receipt names the samples only as the first sample (Skald 8 / Shifter 1) and the second sample (Swashbuckler 10 / Gunslinger 1). The old outbox lists date from 2026-11-19, so some rows may be gone. Q-6 is answered (operator, 2026-12-27: "All are open work"): the receipt counts every old row as open until the operator rules on it.

#### E0.4 Measure a tab switch: click to settled screen, split into command time and screen time

- Items: item 11, answer 3, CODEX-150, CODEX-411, CODEX-412
- Tier: opus. Size: medium. Parallel: yes-always. Waits for: nothing.
- Done when: A screen-test run prints, for each sheet tab and each Abilities sub-tab, on a committed character, the default character and a heavy committed multiclass character (and, on this host only, on both operator samples read from a path in an environment variable), the milliseconds from the tab click to the settled screen and the milliseconds of each backend command inside it. An ignored release-profile test prints the engine time of each tab's command on the same committed character. Both outputs are in a receipt with the commands that produced them. The receipt says which share is engine, which is command transport and which is screen.
- Failing test first: lib/tabTiming.test.mjs: synthetic probe snapshots with command records check the settle rule (tab selected, no command pending, no Loading text) and the split (total, command time, remainder).
- Owns: `apps/desktop/src/testSupport/uiProbe.ts`; `apps/desktop/scripts/ui-smoke/run.mjs`; `apps/desktop/scripts/ui-smoke/lib/probe.mjs`; `apps/desktop/scripts/ui-smoke/lib/tabTiming.mjs (new)`; `apps/desktop/scripts/ui-smoke/lib/tabTiming.test.mjs (new)`; `apps/desktop/scripts/ui-smoke/tab-timing.json (new)`; `apps/desktop/src/testSupport/uiSmokeSpecSchema.test.ts`; `apps/desktop/src-tauri/src/tab_command_timing.rs (new)`; `apps/desktop/src-tauri/src/main.rs`; `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/tab-switch-receipt.md (new)`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/performance.md`; `apps/desktop/scripts/ui-smoke/spec.json`; `apps/desktop/src/characterHub/CharacterSheet.tsx`; `apps/desktop/src/characterHub/AbilitiesTab.tsx`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `the node test command affected_tests.py prints for lib/tabTiming.test.mjs and uiSmokeSpecSchema.test.ts`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e0-4 node scripts/ui-smoke/run.mjs --spec tab-timing.json --out $HOME/smoke-stc51-e0-4' (the timing rows only; RUN_TESTS_GUESTS= keeps the operator-sample rows on this host)`; `scripts/run_tests.sh -- cargo test --release --locked --manifest-path apps/desktop/src-tauri/Cargo.toml tab_command_timing -- --ignored --nocapture`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: The timing rows live in their own spec file, so this card does not own spec.json; run.mjs gets a --spec argument (SPEC_PATH is fixed at run.mjs:66 today). The screen tests run a dev build at opt-level 2 (run.mjs:1085-1089) and the probe resolves about 150 ms, so the receipt states both and promises no number for the operator's alpha. The operator samples stay outside the repo: no committed row holds their path. main.rs gets one `mod` line. The heavy character is the slower to load of the rogue fixture (19 levels, 2 classes) and the oracle fixture (13 levels, 3 classes, a caster), by `for f in tests/fixtures/pcg_characters/*/*.pcg; do awk -F'|' -v f="$f" '/^CLASS:/{for(i=1;i<=NF;i++) if($i ~ /^LEVEL:/){split($i,a,":"); s+=a[2]} c++} END{if(c>1) print s, c, f}' "$f"; done | sort -rn | head -4`; the receipt names it and E7.7 uses it.

### E1: The import: mapping and totals

#### E1.1 Import: an item's own eqmods are not attached a second time

- Items: item 2, item 3
- Tier: opus. Size: small. Parallel: yes-after-E0.3. Waits for: E0.3.
- Done when: After import, the first sample (Skald 8 / Shifter 1) reads Armor Class 26. Its gear list holds Celestial Armor with no separate enhancement row, and the import log keeps no `Enhancement Cost` eqmod as text for it. A plain base with an added +1 keeps its +1.
- Failing test first: In fixtures_tests.rs: a customised line whose CUSTOMIZATION repeats the record's own EQMOD list (`Material ~ Steel.Special Ability ~ +3 ~ Armor.Special Ability ~ Enhancement Cost&pipe;13100` on Celestial Armor) converts with empty applied modifiers and no eqmod note; the `+1 mithral chain shirt` case still holds its +1.
- Owns: `crates/codex-ingest/src/pcg_import/map.rs`; `crates/codex-ingest/src/pcg_import/fixtures_tests.rs`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/totals-receipt.md`; `src/rules_core/equipment_effects.rs`; `src/rules_core/equipment_effects/arms_armor.rs`; `data/corpus/core_rulebook/equipment/arms_armor/celestial_armor.json`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity -- --nocapture (operator-1 reads Armor Class 26; the row leaves its open-work list)`
- Notes: Cause is likely, not proven (no run): customised() pushes every +N eqmod as a modifier (map.rs:1538-1541) on a record that already folds its own +3 (character_hub.rs:15779). First step: read the E0.3 receipt's explanation rows for armour (record 9 plus a +3 row). The helmet's `Bonus AC` eqmod is a guess ruled out by arithmetic only; if the receipt shows another source, stop and report. The comparison must strip `|param` and `&pipe;`. First card of the map.rs order.

#### E1.2 Import: stock PCGen lines land as what they are: templates, traits, favored class, placeholders, region, charged item

- Items: item 3
- Tier: opus. Size: medium. Parallel: yes-after-E1.1. Waits for: E1.1.
- Done when: After import of either operator sample: (1) no TEMPLATESAPPLIED line is under 'Lines kept as custom feats' when the package holds a record for it or it is PCGen bookkeeping (`Creature with Class Levels`, `Race Bonus Language ~ ...`), and an invented `TEMPLATE:Half-Shade` still becomes a custom feat; (2) a trait keyed `Trait ~ <name>` is the selected trait with its skill pick, so the first sample's Knowledge (nature) and (geography) and the second sample's Diplomacy carry their +1; (3) the first sample's Abilities tab shows Skald as the favored class; (4) `Human Ethnicity ~ None`, `Racial Subtype ~ None`, `Region ~ None` and `Add Swashbuckler Feat` make no record, and the first sample's region reads as a Region line in the biography; (5) the charged Disguise Kit has no 'Custom parts not applied' line and shows its charges as a property. The gnome knowledge choice, which no data holds, stays a custom record.
- Failing test first: In the new pcg_import_stock_parts.rs, from inline .pcg text: a_template_line_with_a_package_record_or_a_bookkeeping_name_makes_no_record; a_trait_keyed_trait_tilde_name_is_the_selected_trait_with_its_skill_pick; a_favored_class_line_saves_the_choice_and_placeholders_make_no_record; a_charged_item_eqmod_is_a_property_line.
- Owns: `crates/codex-ingest/src/pcg_import/map.rs`; `docs/architecture/pcg-import.md`; `crates/codex-ingest/tests/pcg_import_stock_parts.rs (new)`; `crates/codex-ingest/tests/pcg_import_notes.rs`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/import-mapping.md`; `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/totals-receipt.md`; `apps/desktop/src-tauri/src/trait_picker.rs`; `src/rules_core/trait_effects.rs`; `src/rules_core/ability_budget.rs`; `apps/desktop/src-tauri/src/character_hub.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_stock_parts`; `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_notes`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_operator_file -- --nocapture`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: Proven by reading: every template line is a custom feat by rule (map.rs:116-117); the importer strips only the old ` ~ Trait` suffix (map.rs:1251); `ABILITY:Favored Class` is never read (map.rs:1124). Not looked up: how the Traits sub-tab saves a converted trait's skill pick; read it first, a wrong key computes silently with no pick. The template rule is keyed on the record's label, so a template held under a neutral name still becomes a custom feat: name that uncovered shape in the test's doc. docs/architecture/pcg-import.md must print every MAPPING row word for word (fixtures_tests.rs:498-510), so it changes in the same commit. The 55 committed characters hold none of these line kinds, so the proof is the inline text and the two operator samples only.

#### E1.3 Import: GM award lines land as the Misc sub-tab's GM awards, once per time taken

- Items: item 9, item 3
- Tier: opus. Size: medium. Parallel: yes-after-E1.2. Waits for: E1.2, E0.3.
- Done when: After import, the second sample (Swashbuckler 10 / Gunslinger 1) shows Constitution 18, 126 hit points and Fortitude +9; Bluff and Knowledge (planes) are each 1 higher than before; the feat budget holds the award's one slot; none of the four `GM Awards` lines is a custom feat, and `+1 CON Score Bonus` is held twice. `Add Language` adds only a language the LANGUAGE line lacks. The hit point and Fortitude rows leave the open-work list.
- Failing test first: In pcg_import_stock_parts.rs: gm_award_lines_are_misc_picks_once_per_time_taken: `+1 CON Score Bonus|APPLIEDTO:,` gives two picks of the gm_awards pool and no custom feat, and the engine input reads Constitution +2; `+1 Skill Rank|APPLIEDTO:Diplomacy,Bluff` gives a rank each; `+1 Bonus Feat` gives one feat slot; `Add Language|APPLIEDTO:Elven` with Elven on the LANGUAGE line makes no record.
- Owns: `crates/codex-ingest/src/pcg_import/map.rs`; `docs/architecture/pcg-import.md`; `crates/codex-ingest/tests/pcg_import_stock_parts.rs`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/totals-receipt.md`; `apps/desktop/src-tauri/src/abilities.rs`; `src/rules_core/ability_budget.rs`; `apps/desktop/src-tauri/src/character_custom.rs`; `apps/desktop/src/characterHub/customModel.ts`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_stock_parts`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml pcg_import_parity_desktop_operator_file -- --ignored --nocapture (operator-2: CON 18, HP 126, Fortitude 9)`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: Proven: the lost 2 Constitution is the award taken twice (PCGen's own export prints it `(2x)`); the old outbox reason (a worn item not applied) is wrong. Likely, not run: the line falls to a custom feat because take_the_pool_picks reads only class-feature options and pick_with hard-codes that sub-tab (map.rs:819-829). Two scouts proposed two landings (a Misc pick, a custom grant). The intake says a stock part lands as what it is, so the landing is the Misc pick. First step: prove on the engine's explanation rows that a gm_awards pick moves the ability score, hit points and the save; if the engine does not apply the pick, stop and report the file that must change. Keep the skill rank under its max-rank rule. This card decides the numbers E1.4 starts from.

#### E1.4 Import: the skill points left match PCGen's total (0 on both samples)

- Items: item 4, ruling 2
- Tier: opus. Size: medium. Parallel: yes-after-E1.3. Waits for: E1.3, E0.3.
- Done when: After import both operator samples show 'fully allocated' on the Skills panel, as PCGen shows 0, and E0.2's gate row for the skill points left is gone from both open-work lists. Nothing reads the file's per-level SKILLSREMAINING split: the total decides.
- Failing test first: Written after the proof names the input that leaks: a test of that input in its own module (skillsModel.test.ts for the budget; pcg_import_stock_parts.rs for the rank list or a grant).
- Owns: `crates/codex-ingest/src/pcg_import/map.rs`; `apps/desktop/src/characterHub/skillsModel.ts`; `apps/desktop/src/characterHub/skillsModel.test.ts`; `crates/codex-ingest/tests/pcg_import_stock_parts.rs`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/totals-receipt.md`; `apps/desktop/src/characterHub/CharacterSheet.tsx`; `apps/desktop/src/characterHub/customModel.ts`; `apps/desktop/src/characterHub/characterProgression.ts`; `apps/desktop/src-tauri/src/character_hub.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml pcg_import_parity_desktop_operator_file -- --ignored --nocapture`
- Notes: The cause is a GUESS. Both intake guesses are ruled out by reading: nothing reads SKILLSREMAINING, SKILLSGAINED or SKILLPOOL. Fed the files' own data the sheet's formula gives 0 for both samples (hand arithmetic, not run), so the 5 comes from an input not yet seen. Unordered guesses: a rank line the save drops or merges (specialty Craft, Perform, Profession), a favored-class rank capped while its grant stays, another Intelligence modifier. First step: from the E0.3 receipt, compare saved skillAllocations, grants and available/spent with the file. The owned files are a best guess: if the proof names a file another card owns (character_hub.rs, CharacterSheet.tsx), stop and report so the lead sets the order. Do not fix by reading SKILLSREMAINING.

### E2: The attack lines and the estoc

#### E2.1 Screen: every attack of a full attack on the attack lines; range bands as distance and value

- Items: item 7, item 8
- Tier: sonnet. Size: medium. Parallel: yes-after-E7.2. Waits for: E0.3, E7.2.
- Done when: On the Weapons tab each weapon's Attack cell shows every attack of its full attack from the engine rows (the second sample (Swashbuckler 10 / Gunslinger 1): the named sword reads +20/+15/+10), and the Attack panel's Melee and Ranged tiles show their whole sets (+11/+6/+1). A ranged or thrown weapon lists each range band as its far distance and that band's value (the pistol: 20 ft. +18, 40 ft. +16, 60 ft. +14, and on), with the full attack shown once beside the bands. No number is computed in TypeScript.
- Failing test first: In weaponsTabModel.test.ts: verifiesTheAttackCellHoldsEveryAttackOfTheFullAttack and verifiesEachBandPrintsItsDistanceAndItsOwnValue. In attackPanelModel.test.ts: the Melee tile reads the baseline iterative attack rows joined by '/'.
- Owns: `apps/desktop/src/characterHub/weaponsTabModel.ts`; `apps/desktop/src/characterHub/weaponsTabModel.test.ts`; `apps/desktop/src/characterHub/attackPanelModel.ts`; `apps/desktop/src/characterHub/attackPanelModel.test.ts`; `apps/desktop/src/characterHub/panels/CombatPanels.tsx`; `apps/desktop/src/characterHub/CharacterSheet.tsx`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/totals-receipt.md`; `src/rules_core/damage_total.rs`; `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `the frontend test command affected_tests.py prints for weaponsTabModel.test.ts and attackPanelModel.test.ts`; `npm run typecheck (apps/desktop)`
- Notes: Proven: the engine computes every attack (iterative_attack_rows) and the tab already prints it as a small 'Full attack:' line; the Attack cell shows the first value only (weaponsTabModel.ts:213). A GUESS still open: whether an imported copy lacks its iterative rows. First step: read the E0.3 receipt; if the imported copies have no such rows the cause is in the hub or the import, outside these files, and the card stops and names it. Defaults the intake left to the package: a band carries the first attack's value; every band of the weapon is listed and the list wraps (a projectile weapon has 10). The screen-test row that expects the old words (sheet-weapons-rifle-attacks-and-range-bands) is changed by E8.1, which owns spec.json. Range is checked against the weapon record's range increment (E0.3), not against PCGen, whose export holds no range field. Third in the CharacterSheet.tsx order.

#### E2.2 Engine: Exotic Weapon Proficiency in a weapon makes it one-handed; the estoc then takes finesse and Slashing Grace

- Items: item 10
- Tier: opus. Size: large. Parallel: yes-always. Waits for: nothing.
- Done when: A character with Exotic Weapon Proficiency picked on the Estoc wields the estoc in one hand on the line the player reads (Wield 'One Handed', Strength x1 on damage) and takes Weapon Finesse and Swashbuckler Finesse with it. With Slashing Grace also picked on the Estoc, Dexterity replaces Strength on its damage. Without the Exotic Weapon Proficiency pick the estoc stays two-handed at Strength x1.5, takes neither Weapon Finesse nor Swashbuckler Finesse (Q-5), and Slashing Grace does nothing for it. The rule is generic: it reads the weapon record's own wield-category chain, not the weapon's name, and covers every weapon with that chain: the estoc, the bastard sword, the katana and the dwarven waraxe (Q-4).
- Failing test first: In damage_total.rs tests: an_estoc_is_two_handed_without_the_exotic_pick_and_one_handed_with_it (TwoHanded and x1.5, then OneHanded and x1 with choice:exotic_weapon_proficiency_target = weapon:Estoc); slashing_grace_on_an_estoc_adds_dexterity_only_with_the_exotic_pick; an_estoc_without_the_exotic_pick_takes_no_finesse (Weapon Finesse and Swashbuckler Finesse); a_bastard_sword_is_one_handed_with_the_exotic_pick (the same rule on a second weapon).
- Owns: `src/rules_core/damage_total.rs`; `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs`; `src/rules_core/pilot_compute_corpus.rs`; `src/rules_core/feat_effects.rs`; `docs/stc/stc-51-ui-testing-fixes/decisions.md (new at package build)`; `crates/codex-ingest/tests/weapon_strength_damage_modifier.rs`; `crates/codex-ingest/tests/weapon_damage_golden_fixture.rs`; `crates/codex-ingest/tests/rules_core_damage_total_via_converter.rs`; `crates/codex-ingest/tests/fighter_level1_printed_sheet_end_to_end.rs`; `crates/codex-ingest/tests/weapon_critical_threat_range.rs`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/attack-lines.md`; `data/sheet_rules/melee_tactics_toolbox/equipment/estoc.json`; `data/sheet_rules/_vars/v301df8b0e15a7971.json`; `data/corpus/melee_tactics_toolbox/equipment/estoc.json`; `scripts/pcgen-oracle-pin.env`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test rules_core_damage_total_via_converter`; `the damage_total and pilot_compute_corpus unit tests affected_tests.py prints`; `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test weapon_strength_damage_modifier --test weapon_damage_golden_fixture --test fighter_level1_printed_sheet_end_to_end --test weapon_critical_threat_range`
- Notes: Proven: no engine code reads the wield-category chain, and the variable that switches the estoc has no contributions (PCGen sets it in an Internal line the corpus lacks). Likely: the same gap covers the bastard sword, katana and dwarven waraxe (18 records by the scout's hand count; recount with a walk of data/corpus/*/equipment for chains on *ExoticUse). The operator ruled both on 2026-12-27 (D-16): Q-4 "All four weapons" (the generic rule moves the bastard sword, the katana and the dwarven waraxe too, and characters that hold the feat on them get new numbers); Q-5 "Yes, by the book" (an estoc held without the pick takes neither Weapon Finesse nor Swashbuckler Finesse). Where the finesse facet is read was not looked up by the lead (candidates outside Owns: src/rules_core/pilot_compute/combat.rs, src/rules_core/pilot_compute/class_hunter_cavalier_swashbuckler.rs, src/rules_core/rules_catalog/crb/weapon_tables.rs); if the proof names one of them, the card stops and reports (R-9). The Slashing Grace entry of the damage rules already matches by target name, so the Dexterity half may need no engine change, only its proof. The named Codex rule (Slashing Grace takes the estoc only with the exotic pick; operator, 2026-12-27) is written into the package decisions file by this card. resolve_str_damage_modifier takes no character today: its signature changes at its call sites, which are damage_total.rs and the five codex-ingest test files owned here (`grep -rln resolve_str_damage_modifier --include=*.rs src crates apps` lists 6 files). Owns its rules_core files alone until E7.5.

#### E2.3 Weapon feats pick from their own list, and the pick is forced: Estoc for Exotic Weapon Proficiency; Slashing Grace takes Estoc only with it

- Items: item 10
- Tier: opus. Size: large. Parallel: no. Waits for: E2.1, E2.2, E3.2, E7.4.
- Done when: Taking Exotic Weapon Proficiency at character creation, on the sheet or at level-up forces a weapon pick from the exotic weapons of the loaded books, and Estoc is in the list. Slashing Grace's list holds Estoc only for a character with Exotic Weapon Proficiency (Estoc). The save refuses a weapon chooser feat (Exotic Weapon Proficiency, Slashing Grace, and the weapon feats that share that one picker) with no target, and a target that is not on that feat's list, on every path, creation included; skill and school chooser feats are not changed (D-19). On a character with both picks and an estoc in hand, the Weapons tab reads Dexterity on the estoc's damage.
- Failing test first: In feat_catalog.rs tests: the_exotic_weapon_proficiency_list_holds_estoc_and_no_martial_only_weapon; the_slashing_grace_list_holds_estoc_only_with_the_exotic_pick. In character_hub.rs tests: a_weapon_chooser_feat_with_no_target_is_refused, and the same on the create path; a_skill_chooser_feat_with_no_target_still_saves (the guard does not widen, D-19).
- Owns: `apps/desktop/src-tauri/src/feat_catalog.rs`; `apps/desktop/src-tauri/src/main.rs`; `apps/desktop/src-tauri/src/character_hub.rs`; `apps/desktop/src-tauri/src/pf_catalog_dump_hash.rs`; `apps/desktop/src/boundary/listWeaponTargets.ts`; `apps/desktop/src/characterHub/featTargetOptions.ts`; `apps/desktop/src/characterHub/featTargetOptions.test.ts`; `apps/desktop/src/characterHub/CharacterSheet.tsx`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`; `apps/desktop/src/characterHub/CreateCharacterForm.tsx`; `apps/desktop/src/boundary/addFeatSelection.ts`; `apps/desktop/src/boundary/addFeatSelection.test.ts`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/attack-lines.md`; `src/rules_core/feat_effects.rs`; `data/rules_tables/crb/weapon_tables/WEAPON_TABLE.json`; `scripts/pcgen-oracle-pin.env`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml feat_catalog`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml add_feat_selection`; `the frontend test command affected_tests.py prints for featTargetOptions.test.ts`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: Proven: every weapon feat offers the same 106 core-table rows, Estoc is not among them, the level-up pick saves a chooser feat with no target, and the backend guard accepts it (feat_catalog.rs:1373; CharacterSheet.tsx:3045-3077; character_hub.rs:6104). So the intake's 'if it is in there already' does not hold. The list becomes per feat and per character: a command with arguments, registered in main.rs. Not looked up: where the per-feat list rule comes from (PCGen's CHOOSE lines are not in the Codex feat records); settle it first, re-read at conversion or a Codex table. Weapon Focus needs the same wider list (it is Slashing Grace's prerequisite). Scope (lead ruling, D-19): the guard covers the weapon chooser feats the operator ruled on and the weapon feats that share their one picker; it does not widen to skill or school chooser feats, and another feat's pick list widens only where item 10's criterion needs it. Anything wider is in later_package. The import already carries APPLIEDTO into the pick. Creation saves every feat with no target today (CreateCharacterForm.tsx:886) and its help text sends weapon targets to the sheet (:1305): the create screen gets the same forced pick. The boundary doc of addFeatSelection.ts (lines 25-26) calls an untargeted chooser feat legitimate; it changes with the guard. Last in the CharacterSheet.tsx order; second in the character_hub.rs order; fourth in the main.rs order.

### E3: The Load list: a rule-pack character is one row like every other

#### E3.1 Load list: a rule-pack character is one row of the one list, with select, preview, Load and Delete

- Items: item 1, ruling 1
- Tier: opus. Size: medium. Parallel: yes-after-E0.4. Waits for: E0.4.
- Done when: On Load Character a saved rule-pack character is a row in the same list as every other character: no separate section, no Open button of its own, one sort order (newest first) and one date format. A click selects it and shows a preview with its pack's name and its engine rows. Load opens it on its pack's screen. Delete asks first, then removes it from the list and from disk, and the list is read again. The rule-pack rows show under every rule set chosen on the landing, as today (Q-7). The preview of a rule-pack row shows no portrait (later package).
- Failing test first: In packCharacterList.test.ts: one function merges core rows and pack rows into one newest-first list keyed by kind and id. In packs/character.rs tests: delete removes the character's file, the id no longer lists, and an id that is not a character id is refused.
- Owns: `apps/desktop/src/characterHub/LoadCharacterScreen.tsx`; `apps/desktop/src/characterHub/LoadCharacterScreen.test.ts`; `apps/desktop/src/packs/build/buildSteps.ts`; `apps/desktop/src-tauri/src/packs/character.rs`; `apps/desktop/src-tauri/src/main.rs`; `apps/desktop/src/packs/build/packCharacterList.ts`; `apps/desktop/src/packs/build/packCharacterList.test.ts`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/pack-list-and-waiting-cards.md`; `apps/desktop/src/characterHub/CharacterHubPage.tsx`; `apps/desktop/src/characterHub/buildCharacterHubListSurface.ts`; `apps/desktop/src-tauri/src/character_hub.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml packs::character`; `the frontend test command affected_tests.py prints for LoadCharacterScreen.test.ts and packCharacterList.test.ts`; `npm run typecheck (apps/desktop)`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: Hazard, proven: a pack id sent to the core delete returns ok:true for a missing folder (character_hub.rs:8955-8960), so the screen would say 'Deleted' and keep the file. A pack row gets its own delete command and never reaches the core one. The pack list is fetched once on mount and the hub's refresh re-lists core rows only, so the screen re-reads it itself. Rows are keyed by kind and id; the portrait read is skipped for a pack row. character_hub.rs is not written. The operator ruled 2026-12-27 (Q-7, "Always, as today"; D-16): the pack rows show under every rule set, as today. A portrait for a pack row stays in the later package (operator, 2026-12-27: "Later package"). The purpose row of packCharacterList.test.ts changes in the inventory. Waits for E0.4 only for main.rs (second in its order). The screen-test row pack-load-character-opens-pack-character is changed by E8.1.

#### E3.2 Load list: Clone, Export and Import for a rule-pack character

- Items: item 1, ruling 1
- Tier: sonnet. Size: medium. Parallel: yes-after-E3.1. Waits for: E3.1.
- Done when: With a rule-pack character selected on Load Character, Clone adds '<name> (Copy)' to the list, Export writes a file through the save dialog, and Import of that file adds the character back; it opens on its pack's screen with the same rows. Importing a file whose pack is not stored shows the pack's warning lines, not a silent success.
- Failing test first: In packs/character.rs tests: clone makes a new id with the label '<label> (Copy)' and the same choices; export then import gives a fresh id with equal choices and rows; import of a core export file returns 'not a pack character', not an error.
- Owns: `apps/desktop/src/characterHub/LoadCharacterScreen.tsx`; `apps/desktop/src/characterHub/LoadCharacterScreen.test.ts`; `apps/desktop/src/packs/build/buildSteps.ts`; `apps/desktop/src-tauri/src/packs/character.rs`; `apps/desktop/src-tauri/src/main.rs`
- Reads: `apps/desktop/src-tauri/src/packs/store.rs`; `apps/desktop/src-tauri/src/character_hub.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml packs::character`; `the frontend test command affected_tests.py prints for LoadCharacterScreen.test.ts`; `npm run typecheck (apps/desktop)`
- Notes: The screen cannot read the file itself, so 'Import, Codex file' asks the pack import first and only on 'not a pack character' calls the core import; character_hub.rs stays untouched. Validate the id with the pack store's own path check. These are level-1 commands beside the core ones; one set of commands is level 2 and is in later_package. Third in the main.rs order.

#### E3.3 The list of every place the code treats a rule pack apart from core

- Items: ruling 1
- Tier: sonnet. Size: small. Parallel: yes-always. Waits for: nothing.
- Done when: The package folder holds one page that lists each place where the code treats a rule-pack character apart from a core character, each with its file and line, its level (1, 2, 3 or the engine) and whether STC-51 closes it. Every level-1 place names the card that closes it; the others are the later package's starting list.
- Failing test first: No code test (a document). Its check: python3 scripts/brief_check.py on the page reports no path that does not exist.
- Owns: `docs/stc/stc-51-ui-testing-fixes/pack-differences.md (new)`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/pack-list-and-waiting-cards.md`; `apps/desktop/src-tauri/src/packs/character.rs`; `apps/desktop/src-tauri/src/main.rs`; `apps/desktop/src/characterHub/LandingScreen.tsx`; `apps/desktop/src/packs/build/PackBuildScreen.tsx`; `apps/desktop/src/campaign/charactersModel.ts`
- Runs: `python3 scripts/brief_check.py docs/stc/stc-51-ui-testing-fixes/pack-differences.md`
- Notes: The scout found 13 places and one non-difference (Settings, Packs); count them again from the scout record with awk before writing the figure. Place 13 (campaigns hold only core characters) is likely, not proven: prove or mark it. The intake named three kinds (screens, engine, print path); the code shows two more (the save store and the commands). The engine split is in none of the three offered levels.

### E4: Languages on the screen

#### E4.1 Screen: one Languages field, wrapping, in the Skills panel and the Biography tab

- Items: item 5, item 6
- Tier: sonnet. Size: medium. Parallel: yes-always. Waits for: nothing.
- Done when: On a loaded character (both samples) the Skills panel and the Biography tab each show the whole saved language list, wrapped and readable. An edit in either place shows in the other on leaving the field, without reopening the character. The text '+N bonus language slot (not yet selectable)' is gone.
- Failing test first: LanguagesField.test.ts (static render): a wrapping text area labelled Languages holds the whole list; no 'bonus language slot' text; CharacterSheet.tsx uses the field in the Skills panel and in the Biography branch.
- Owns: `apps/desktop/src/characterHub/CharacterSheet.tsx`; `apps/desktop/src/characterHub/LanguagesField.tsx (new)`; `apps/desktop/src/characterHub/LanguagesField.test.ts (new)`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/languages-and-print-text.md`; `apps/desktop/src/boundary/characterBio.ts`; `docs/stc/stc-40-pf-sheet-design/decisions.md`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `the frontend test command affected_tests.py prints for LanguagesField.test.ts and characterBio.test.ts`; `npm run typecheck (apps/desktop)`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: By the code the text that is cut is the one-line input, not the paragraph above it (likely; no screenshot checked). The commit handler refreshes only the detail, so the second place would stay stale: it must refresh the engine records the way the biography blur does (CharacterSheet.tsx:3810-3831). The bonus-slot text is removed on the STC-40 decision that the TypeScript rule goes (docs/stc/stc-40-pf-sheet-design/decisions.md:460), which was never carried out. 'Biography' is read as the Biography tab. Keep a body-text line: a screen-test row reads it. The new component is its own file, so the change in CharacterSheet.tsx is two call sites. First in the CharacterSheet.tsx order.

### E5: The print

#### E5.1 Print: every feat prints its rules text, matched by rule id; no 'Total' caption under the skills table

- Items: item 16, item 13
- Tier: sonnet. Size: medium. Parallel: yes-always. Waits for: nothing.
- Done when: On the printed Abilities and Feats page a character holding Combat Expertise and Slashing Grace prints each feat's text under its name, and every other held feat still prints its text. The printed Skills table ends with its last skill line: no word 'Total' under it. The card's receipt counts, with its command, the feat, class-line and spell records whose label differs from the saved name, before and after.
- Failing test first: In print_pf_blocks.rs: print_pf_blocks_feats_print_text_when_the_rule_label_differs (a seed with 'Combat Expertise' and 'Point-Blank Shot' pushed into its feats; each row carries the feat's text). A new assertion in print_pf_blocks_skills_print_every_panel_row_in_one_column: the Skills block holds no 'Total'.
- Owns: `apps/desktop/src-tauri/src/print/blocks/feats.rs`; `apps/desktop/src-tauri/src/print/blocks/spells.rs`; `apps/desktop/src-tauri/resources/print/looks/skills.typ`; `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/languages-and-print-text.md`; `src/rules_core/sheet_rule.rs`; `src/rules_core/display_name.rs`; `apps/desktop/src-tauri/src/print/blocks/skills.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_pf_blocks_feats`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_pf_blocks_skills`
- Notes: Proven by reading: the print joins a feat to its text by label (feats.rs:67) and the two rules are labelled 'Combat Expertise (AC)' and 'chosen weapon damage'; both intake guesses (a second record, the pick) are wrong. The existing test repeats the same join (print_pf_blocks.rs:2384), so it passes on a miss: move it to the rule id too. The scout's floor of 71 feat records is from a script that was not kept: treat it as an estimate and recount. A GUESS: the same join loses class and spell text (feats.rs:163, spells.rs:281); count first, and fix those two joins only if the count is above 0. Do not relabel data/sheet_rules. 'Total' is the caption at skills.typ:60, not a sum; the receipt shows the printed page and names the line before removing it. Not checked: whether the screen's Feats tab hides the same text; report it if so. First in the print_pf_blocks.rs order.

#### E5.2 Print: weapon lines carry the full attack and the range bands; attack boxes hold four values on one line

- Items: item 15, item 7, item 8
- Tier: opus. Size: medium. Parallel: yes-after-E5.1. Waits for: E5.1.
- Done when: On the printed sheet each weapon line's Attack cell prints every attack of the full attack, a ranged or thrown weapon prints each band as distance and value, and the Melee, Ranged and weapon Attack boxes print a four-value set such as +20/+15/+10/+5 on one line inside the box. A fit check on a character with base attack +16 or more proves it.
- Failing test first: In print_pf_blocks.rs: a_base_attack_sixteen_character_prints_each_attack_set_inside_its_box (the look's metadata reports that the text fits; red today at 1.1 cm and 0.95 cm), and print_pf_blocks_weapons_print_each_band_as_distance_and_value.
- Owns: `apps/desktop/src-tauri/src/print/blocks/gear.rs`; `apps/desktop/src-tauri/resources/print/looks/weapons.typ`; `apps/desktop/src-tauri/resources/print/looks/attack.typ`; `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs`
- Reads: `apps/desktop/src-tauri/src/print/blocks/core.rs`; `apps/desktop/src-tauri/src/print/typst.rs`; `apps/desktop/src-tauri/src/print/print_golden.rs`; `apps/desktop/src-tauri/resources/print/frame.typ`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_pf_blocks_weapons`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_golden`
- Notes: Proven: the Attack box is 1.1 cm and the weapons Attack column 0.95 cm; a string wider than a fixed box gives no warning, and no test checks fit today. The fit is reported through the look's metadata (typst.rs:251). Page 1's left column is 7 of 12 columns: wider boxes take room from the weapon name, and the Attack block's two-to-a-line grid may become one to a line. The words match E2.1's on the screen (same band form); the two cards share no file.

#### E5.3 Print: page 1 lists the unarmed attack and the weapons in hand; page 2 lists the other weapons that are equipped or in a pack

- Items: item 12
- Tier: sonnet. Size: medium. Parallel: yes-after-E5.2. Waits for: E5.2.
- Done when: On the printed Pathfinder sheet page 1's Weapons block lists only the unarmed strike, natural and class-feature attacks and each weapon in hand (the second sample (Swashbuckler 10 / Gunslinger 1): the named sword and Unarmed). Every other weapon that is equipped or carried in a pack (its rifle, its cane sword pistol) prints with its numbers in an 'Other Weapons' block at the top of page 2. A stashed weapon (Not Carried, for example on the mule) does not print (Q-2). When the Abilities and Feats section is not ticked, the other weapons print on a page of their own (Q-3). The frame's overflow to a 'continued' block still works.
- Failing test first: In print_pf_blocks.rs: a_carried_weapon_prints_on_page_two_and_not_in_page_ones_weapons (a carried dagger); rewrite print_pf_blocks_gear_weapons_in_hand_then_carried_then_unarmed to the new split; a_stashed_weapon_does_not_print; without_abilities_and_feats_the_other_weapons_print_on_a_page_of_their_own.
- Owns: `apps/desktop/src-tauri/src/print/blocks/gear.rs`; `apps/desktop/src-tauri/src/print/blocks/mod.rs`; `apps/desktop/src-tauri/src/print/layout/pf1e.rs`; `apps/desktop/src-tauri/src/print/golden/block_vocabulary.json`; `apps/desktop/src-tauri/resources/print/blocks.typ`; `apps/desktop/src/characterHub/sheetLayout.ts`; `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs`; `docs/stc/stc-51-ui-testing-fixes/decisions.md (new at package build)`
- Reads: `apps/desktop/src-tauri/resources/print/frame.typ`; `src/rules_core/damage_total.rs`; `apps/desktop/src/characterHub/sheetLayout.test.ts`; `docs/stc/stc-41-gear-and-equipment-sets/decisions.md`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_pf_blocks`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_golden`; `the frontend test command affected_tests.py prints for sheetLayout.test.ts`
- Notes: 'In hand' in the data is the weapon row's in_hand flag (equipped copies, Unarmed, natural and class-feature attacks). A weapon that is Not Carried (on the mule) has no engine row at all, and an earlier ruling keeps it off the Weapons block: the operator ruled 2026-12-27 (D-16): Q-2 "If it's equipped or in the pack.   Not items that are stashed" (lead's reading: page 2 lists a weapon that is equipped or carried in a pack; a stashed weapon does not print); Q-3 "A page of their own" (when Abilities and Feats is not ticked, the other weapons print on a page of their own). A print-only block id needs its entry in the screen's vocabulary file (sheetLayout.ts) or the vocabulary test fails.

#### E5.4 Print: the languages print in the Bio section, not on page 1

- Items: item 14
- Tier: sonnet. Size: medium. Parallel: yes-after-E5.3. Waits for: E5.3.
- Done when: On the printed page 1 no Languages block prints. With the Bio box ticked, the Bio section prints 'Languages' and the known languages as one comma list (seven names whole on Letter and A4). With the Bio box not ticked (the default) no languages print (Q-1).
- Failing test first: In print_pf_blocks.rs: rewrite print_pf_blocks_languages_print_a_comma_list_and_write_in_lines and print_pf_blocks_seven_languages_print_whole_under_the_portrait to ask for the Bio box, assert the list on the Bio page and its absence from page 1 (red today: layout/pf1e.rs:27).
- Owns: `apps/desktop/src-tauri/src/print/layout/pf1e.rs`; `apps/desktop/src-tauri/src/print/blocks/core.rs`; `apps/desktop/src-tauri/resources/print/looks/languages.typ`; `apps/desktop/src-tauri/src/print/print_golden.rs`; `apps/desktop/src-tauri/src/print/golden/print_golden.json`; `apps/desktop/src-tauri/src/print/golden/block_vocabulary.json`; `apps/desktop/src-tauri/src/print/print_proof.rs`; `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs`; `docs/stc/stc-51-ui-testing-fixes/decisions.md (new at package build)`
- Reads: `apps/desktop/src-tauri/src/print/mod.rs`; `apps/desktop/src/settings/printSections.ts`; `docs/stc/stc-40-pf-sheet-design/decisions.md`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_pf_blocks_languages`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_golden`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print_proof`
- Notes: The move is one placed line from the sheet list to the Bio list, plus its pins: the page-1 block list goes from 13 to 12 (print_golden.rs:236-250; recount), the golden headings, the proof case that prints seven languages. The Bio box is off by default (print/mod.rs:70-71), so after the move a default print carries no languages: the operator ruled so on 2026-12-27 (Q-1, "Yes, only with Bio ticked"; D-16). The move overrides the STC-40 page-1 placement: record it in the STC-51 decisions file, not in the closed STC-40 one. Removing the cell under the portrait may move page counts in the golden. Last in the print order.

### E6: Waiting cards a user sees

#### E6.1 Book labels on the equipment, spell, feat and intelligent-item screens come from the book data (CODEX-424)

- Items: CODEX-424, answer 5
- Tier: sonnet. Size: medium. Parallel: yes-always. Waits for: nothing.
- Done when: On the equipment catalog, the spell catalog, the feat picker, the Manage dialog and the intelligent-item catalog every book shows by its title, with no bare code and no run-together variant name. The spell catalog offers a filter button for every book it serves.
- Failing test first: In EquipmentCatalogScreen.test.ts, SpellCatalogScreen.test.ts and manageItems.test.ts: every code or variant the corpus serves has a label that differs from the code (replacing the 'defines exactly the served books' pins). In test_book_registry.py: the new label blocks render from the book's `campaign` field and --check flags a stale block.
- Owns: `scripts/book_registry.py`; `scripts/tests/test_book_registry.py`; `apps/desktop/src/bookLabels.ts (new, generated)`; `apps/desktop/src/equipmentCatalog/EquipmentCatalogScreen.tsx`; `apps/desktop/src/equipmentCatalog/EquipmentCatalogScreen.test.ts`; `apps/desktop/src/spellCatalog/SpellCatalogScreen.tsx`; `apps/desktop/src/spellCatalog/SpellCatalogScreen.test.ts`; `apps/desktop/src/characterHub/manageItems.ts`; `apps/desktop/src/characterHub/manageItems.test.ts`; `apps/desktop/src/characterHub/itemPickerFilter.ts`; `apps/desktop/src/characterHub/itemPickerFilter.test.ts`; `apps/desktop/src/intelligentItemCatalog/IntelligentItemCatalogScreen.tsx`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/pack-list-and-waiting-cards.md`; `scripts/verify.sh`; `data/corpus/core_rulebook/book.json`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `python3 scripts/book_registry.py --check`; `the python test command affected_tests.py prints for scripts/tests/test_book_registry.py`; `the frontend test command affected_tests.py prints for the three screen tests`; `npm run typecheck (apps/desktop)`
- Notes: Counts to re-derive at start (scout): `jq -r '.registry.equipment_catalog_book[]?.code' data/corpus/*/book.json | sort -u | wc -l` expected about 132; the same with spell_catalog_known_book about 88; rule_set_variant about 139, keyed on `.variant`, not `.code` (`jq -r '.registry.rule_set_variant[]?.variant' data/corpus/*/book.json | sort -u | wc -l`; with `.code` it prints 1). The card names 3 label surfaces and there are 5. The spell screen's filter buttons come from a 10-code list, so most served spell books cannot be filtered: the filter must come from the books served. Titles with an apostrophe need double-quoted strings. The generated file holds only data, so it adds no test file. No other card owns these files.

#### E6.2 Spiked gauntlet weight: the import check sees the worn suit, and the fighter row closes (CODEX-143)

- Items: CODEX-143, answer 5
- Tier: opus. Size: small. Parallel: yes-after-E0.2. Waits for: E0.2.
- Done when: The fighter fixture (full plate worn) reads its carried spiked gauntlet at 0 lb on the Gear tab and in the carried total. The four breastplate fixtures keep 1 lb, which is the book value. The import check holds no ruled row for the fighter's gauntlet weight.
- Failing test first: In encumbrance.rs tests: a_gauntlet_beside_a_worn_magic_full_plate_weighs_nothing (the suit resolved as the fighter's import makes it). In pcg_import_parity.rs: over the fighter fixture, with the worn suit's state kept, the gauntlet weight reads 0, so the ruled row turns stale and is removed.
- Owns: `crates/codex-ingest/tests/pcg_import_parity.rs`; `scripts/oracle_harness/pcg_import_parity/explained.tsv`; `src/rules_core/encumbrance.rs`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/pack-list-and-waiting-cards.md`; `tests/fixtures/pcg_characters/fighter/fighter.values.txt`; `crates/codex-ingest/tests/fighter_pilot_pcgen_parity.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity`; `the encumbrance unit tests affected_tests.py prints`
- Notes: Intake correction: the engine rule already landed (c8d16b51756), and 4 of the card's 5 rows are breastplate wearers where 1 lb is right; only the fighter is open. The cause is likely, not proven: the check resets every copy to selected-inactive before weighing (pcg_import_parity.rs:392), which hides the worn suit. First step: prove it; if the fighter's imported suit does not carry the armour and heavy tags, the fix is in encumbrance.rs. Not measured: whether the desktop sheet already shows 0 lb. Third in the pcg_import_parity.rs order. Close the YouTrack card when the sheet shows 0 lb.

#### E6.3 Rule-pack sheet form: marks drawn at a page position (rules 1.2) (CODEX-135)

- Items: CODEX-135, answer 5
- Tier: opus. Size: large. Parallel: yes-always. Waits for: nothing.
- Done when: A rule pack whose form map holds a `marks` entry (page, x, y, mark shape, filled from an engine row or a track) prints a sheet with the app-drawn mark at that spot, as many marks as the row's value. A mark placed off the page, or on a page the form does not have, is refused when the pack is added, with a fix line. Packs of rules 1.0 and 1.1 still load.
- Failing test first: In packs/form.rs tests: fill_with_a_marks_entry_draws_that_many_marks_at_its_position_and_changes_no_field. In codex-pack tests: a_mark_off_the_page_and_a_mark_on_a_missing_page_are_refused.
- Owns: `crates/codex-pack/src/lib.rs`; `docs/packs/schema/form.schema.json`; `docs/packs/sheet-layout.md`; `docs/packs/versions.md`; `docs/packs/example/MANIFEST.json`; `docs/packs/example/form/fields.json`; `docs/packs/example/form/sheet.pdf`; `scripts/build_example_form.py`; `scripts/tests/test_pack_example.py`; `scripts/tests/test_pack_sheet_layout.py`; `apps/desktop/src-tauri/src/packs/form.rs`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/pack-list-and-waiting-cards.md`; `apps/desktop/src-tauri/src/packs/character.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked -p codex-pack`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml packs::form`; `the python test command affected_tests.py prints for test_pack_example.py and test_pack_sheet_layout.py`
- Notes: Fully additive (scout, proven): the form map has three shapes today and the checker refuses any entry that names a field the form lacks. The rules version goes from (1,1) to (1,2) with a versions row and a 1.2 schema id. No publisher file, art or font goes into the app repo: the tests use the example form only and call the pack 'Pack A'. The marks are page content, not form fields. docs/architecture/rule-packs.md is updated by E8.2. No other card owns these files.

### E7: Speed after a character is loaded

#### E7.1 Speed: the Biography tab reads its rest text from the saved file, with no sheet compute

- Items: item 11
- Tier: sonnet. Size: small. Parallel: yes-after-E0.4. Waits for: E0.4.
- Done when: Opening the Biography tab runs no engine sheet compute: the rest text is built from the saved file's class summary, race, game system and alternate-trait keys, and it equals the old result for a Pathfinder character, a Starfinder character and a character with an override text. E0.4's measure shows the Biography tab's command time before and after.
- Failing test first: In rest.rs tests: the_rest_text_from_the_saved_file_equals_the_rest_text_from_a_full_load, for a wizard 5 / rogue 1 elf, a Starfinder character and one with a custom rest text.
- Owns: `apps/desktop/src-tauri/src/print/blocks/rest.rs`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/tab-switch-receipt.md`; `apps/desktop/src-tauri/src/rule_system_adapter.rs`; `apps/desktop/src-tauri/src/character_hub.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml print::blocks::rest`
- Notes: Proven by reading: load_rest_text loads the whole character through the envelope only to read four saved fields (rest.rs:67-77). The summary fields must be read exactly as the load builds them. The print block keeps its own path, so the printed text does not change. First in the rest.rs order.

#### E7.2 Speed: opening a character computes the sheet once; a gear write recomputes once

- Items: item 11, CODEX-150
- Tier: sonnet. Size: small. Parallel: yes-after-E4.1. Waits for: E0.4, E4.1.
- Done when: Opening a character runs the sheet load once, not twice. A gear move or a sale runs the write and one reload, not two. E0.4's measure shows the command count for an open and for a gear move before and after.
- Failing test first: In characterSheetRefresh.test.ts: one pure helper builds the engine records from a loaded detail; the mount does not reload when the detail it was handed belongs to the same character and holds engine records; a gear write asks for one reload.
- Owns: `apps/desktop/src/characterHub/CharacterSheet.tsx`; `apps/desktop/src/characterHub/characterSheetRefresh.ts`; `apps/desktop/src/characterHub/characterSheetRefresh.test.ts`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/tab-switch-receipt.md`; `apps/desktop/src/characterHub/LoadCharacterScreen.tsx`; `apps/desktop/src/characterHub/CharacterHubPage.tsx`; `apps/desktop/src/campaign/CampaignSheet.tsx`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `the frontend test command affected_tests.py prints for characterSheetRefresh.test.ts`; `npm run typecheck (apps/desktop)`
- Notes: Proven by reading: the load screen loads the detail and the sheet loads it again on mount (CharacterSheet.tsx:2882-2926); a gear write reloads twice (:3542-3549). The mount reload may be the only refresh for a caller that hands over a detail without engine records (the campaign sheet, the browser preview): check every caller of the sheet before removing it. The waits of the screen-test row sheet-gear-enter-on-worn-item go back to the values CODEX-150 names in E8.1. Second in the CharacterSheet.tsx order.

#### E7.3 Speed: the static catalogs load once per app run

- Items: item 11
- Tier: sonnet. Size: small. Parallel: yes-after-E0.4. Waits for: E0.4.
- Done when: A second visit to Spells, Abilities (Feats, Traits) or Actions sends no new call for the spell list, the feat list, the trait list or the two class-feature description lists: E0.4's command record shows each once per app run. A failed load is not kept. Adding or removing a rule pack clears what it can change.
- Failing test first: catalogOnce.test.ts: two calls with the same arguments resolve from one loader call; a rejected load is tried again on the next call; different arguments are separate entries.
- Owns: `apps/desktop/src/boundary/catalogOnce.ts (new)`; `apps/desktop/src/boundary/catalogOnce.test.ts (new)`; `apps/desktop/src/boundary/listSpells.ts`; `apps/desktop/src/boundary/listFeats.ts`; `apps/desktop/src/boundary/loadCharacterTraits.ts`; `apps/desktop/src/boundary/loadClassFeatureDescriptions.ts`; `apps/desktop/src/boundary/loadClassFeatureFeatBridgeDescriptions.ts`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/tab-switch-receipt.md`; `apps/desktop/src/characterHub/GearScreen.tsx`; `apps/desktop/src-tauri/src/packs/store.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `the frontend test command affected_tests.py prints for catalogOnce.test.ts, listSpells.test.ts and listFeats.test.ts`; `npm run typecheck (apps/desktop)`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: Only the character-free calls are kept; the per-character lists stay live. Not looked up: whether a rule pack changes these catalogs at run time; read the pack store's add and remove first. The existing once-loader in the Gear screen (GearScreen.tsx:135-149) is the pattern. No other card owns these files.

#### E7.4 Speed: the character and catalog commands run off the main thread

- Items: item 11, CODEX-150
- Tier: opus. Size: medium. Parallel: yes-after-E7.1. Waits for: E0.4, E7.1.
- Done when: Every command a sheet tab or a sheet write calls is an async command, so the window repaints and takes a tab click while one runs. A test fails if one of the named commands goes back to sync. Two overlapping calls on one character cannot corrupt its save.
- Failing test first: tests/commands_off_main_thread.rs: reads the named source files and fails naming each listed command that is not marked async (red today: the sheet load is sync at character_hub.rs:3047).
- Owns: `apps/desktop/src-tauri/src/character_hub.rs`; `apps/desktop/src-tauri/src/abilities.rs`; `apps/desktop/src-tauri/src/feat_catalog.rs`; `apps/desktop/src-tauri/src/spell_catalog.rs`; `apps/desktop/src-tauri/src/class_spell_levels.rs`; `apps/desktop/src-tauri/src/trait_picker.rs`; `apps/desktop/src-tauri/src/class_feature_descriptions.rs`; `apps/desktop/src-tauri/src/class_feature_feat_bridge.rs`; `apps/desktop/src-tauri/src/print/blocks/rest.rs`; `apps/desktop/src-tauri/src/character_custom.rs`; `apps/desktop/src-tauri/tests/commands_off_main_thread.rs (new)`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/tab-switch-receipt.md`; `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/performance.md`; `apps/desktop/src-tauri/tests/every_character_root_writer_mirrors.rs`; `src/rules_core/encumbrance.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --test commands_off_main_thread`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --test every_character_root_writer_mirrors`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: Counts to re-derive: `grep -rn -c '#\[tauri::command\]' apps/desktop/src-tauri/src | awk -F: '{s+=$2} END{print s}'` expected about 201 sync, and the same with `(async)` about 8. Only the commands the tabs and sheet writes call are moved; the list is derived from E0.4's command record, not from this card. Likely safe: every per-compute state found is thread-local and the book data is in once-cells. The new risk is two calls at once on one save: prove the save writes atomically and that the sheet disables writes while one is in flight. First in the character_hub.rs order (its change is one attribute per command).

#### E7.5 Speed: the engine builds the held set once per compute and reads for every character only the rules that need it (CODEX-411, CODEX-412)

- Items: CODEX-411, CODEX-412, item 11, answer 5
- Tier: opus. Size: large. Parallel: no. Waits for: E0.4, E2.2, E6.2.
- Done when: One sheet compute builds the held set once and hands it to every reader. The rules read for every character are only those that need it. E0.4's release-profile timing shows the engine time of the sheet load before and after on the same committed character, and the import check stays at a difference count of 0.
- Failing test first: In sheet_rule.rs tests: one_compute_builds_the_held_set_once (a test-only build counter on a multiclass caster seed; red today).
- Owns: `src/rules_core/sheet_rule.rs`; `src/rules_core/ability_budget.rs`; `src/rules_core/pilot_compute/class_shared_core.rs`; `src/rules_core/pilot_compute/class_proficiency_sheet_rules.rs`; `src/rules_core/pilot_compute/spellcasting/spell_use.rs`; `src/rules_core/pilot_compute/class_skill_sheet_rules.rs`; `src/rules_core/level_up_option_filter.rs`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/tab-switch-receipt.md`; `tests/fixtures/pcg_characters/difference-count.txt`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `RUN_TESTS_WIDE_REASON='sheet_rule.rs is read by most engine tests' scripts/run_tests.sh (the full set once, if affected_tests.py says FULL)`; `scripts/run_tests.sh -- cargo test --release --locked --manifest-path apps/desktop/src-tauri/Cargo.toml tab_command_timing -- --ignored --nocapture`
- Notes: The reader list is derived at the start of the card, with `grep -rn -E '\b(held_set|render_sheet|render_held_unprinted)\(' src apps/desktop/src-tauri/src --include=*.rs | awk -F: '{print $1}' | sort | uniq -c` (about 20 files, test code included); the owned list above is the scout's sample, and the card reports any reader file outside it before writing it. It runs after E2.2 and E6.2 so that it is the only writer in src/rules_core. One reader builds the set twice by design (sheet_rule.rs:2970-2974). The CODEX-412 figure of 1,371 rules was not re-derived: derive it first. A wrong held set is a wrong number on a sheet: the import check and the class census must stay green.

#### E7.6 Speed: a character's tab answers come from one compute per saved state (only if the measure still needs it)

- Items: item 11, answer 3, CODEX-150
- Tier: opus. Size: large. Parallel: no. Waits for: E7.1, E7.2, E7.3, E7.4, E7.5, E2.3.
- Done when: Either the measure, run again after E7.1 to E7.5, shows every tab switch under the limit and this card closes with that receipt and no code; or, within one saved state of a character, the sheet load, the gear description, the progression ledger and the ability options reuse one engine compute, any write clears it, and a test shows a second load on an unchanged character runs no compute while a write or an outside edit of the save makes the next one compute again.
- Failing test first: In sheet_compute_cache.rs tests: a_second_load_of_an_unchanged_character_runs_no_compute; a_write_makes_the_next_load_compute; an_outside_edit_of_the_save_makes_the_next_load_compute.
- Owns: `apps/desktop/src-tauri/src/character_hub.rs`; `apps/desktop/src-tauri/src/character_ledger.rs`; `apps/desktop/src-tauri/src/abilities.rs`; `apps/desktop/src-tauri/src/sheet_compute_cache.rs (new)`; `apps/desktop/src-tauri/src/main.rs`; `apps/desktop/src-tauri/tests/every_character_root_writer_mirrors.rs`; `docs/stc/stc-51-ui-testing-fixes/artifacts/E7/tab-switch-after.md (new)`; `docs/testing/test-inventory.tsv`; `docs/testing/test-inventory.md`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/tab-switch-receipt.md`; `apps/desktop/src-tauri/tests/old_save_loads_unchanged.rs`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e7-6 node scripts/ui-smoke/run.mjs --spec tab-timing.json --out $HOME/smoke-stc51-e7-6' (the timing rows)`; `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml sheet_compute_cache`; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`
- Notes: A stale cache is a wrong number on a sheet. Every file the compute reads must be in the key, or every writer must clear it: custom records, the biography, the ledger, equipment sets and campaign copies do not all go through one save call. Last in the character_hub.rs and main.rs orders. The first step is the re-measure; the build is not started if it is not needed.

#### E7.7 Speed: the tab-switch limit is in the package's check

- Items: item 11, answer 3
- Tier: sonnet. Size: small. Parallel: no. Waits for: E7.1, E7.2, E7.3, E7.4, E7.5, E7.6.
- Done when: The package's check runs the timing rows for every sheet tab and Abilities sub-tab on a committed character, the default character and E0.4's heavy committed multiclass character, with a limit of 1000 ms from click to settled screen that every one of N clicks after the load must meet (the worst click decides, not the best), and fails a row over the limit. The off-main-thread test and the load-once test run in the PR check. The receipt names the run, its numbers and the build it ran on, and states that the operator's reading on the alpha is the acceptance of item 11.
- Failing test first: In lib/tabTiming.test.mjs: a_row_over_its_limit_fails_and_a_row_under_it_passes (the worst of N clicks decides, N stated in the spec: one slow click fails the row).
- Owns: `apps/desktop/scripts/ui-smoke/tab-timing.json`; `apps/desktop/scripts/ui-smoke/run.mjs`; `apps/desktop/scripts/ui-smoke/lib/tabTiming.mjs`; `apps/desktop/scripts/ui-smoke/lib/tabTiming.test.mjs`; `apps/desktop/src/testSupport/uiSmokeSpecSchema.test.ts`; `docs/stc/stc-51-ui-testing-fixes/acceptance-and-verification.md (made at package build; the check list)`; `docs/stc/stc-51-ui-testing-fixes/artifacts/E7/tab-switch-guard.md (new)`
- Reads: `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/tab-switch-receipt.md`; `.github/workflows/pr-tests.yml`
- Runs: `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; cargo goes through scripts/run_tests.sh)`; `the node test command affected_tests.py prints for lib/tabTiming.test.mjs and uiSmokeSpecSchema.test.ts`; `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e7-7 node scripts/ui-smoke/run.mjs --spec tab-timing.json --out $HOME/smoke-stc51-e7-7' (the timing rows)`
- Notes: The screen tests run locally, not in the PR workflow, on a dev build at opt-level 2, and a test guest is not the operator's machine: the limit guards that build. If a tab is still over the limit after E7.1 to E7.6, that is a blocker: the card names the tab, its split and what was tried, and stops for the lead. A screen share that the measure shows (the whole sheet component re-renders on a tab change, a guess today) has no card yet: it is raised here with its number.

### E8: Closure

#### E8.1 Closure: screen-test rows for every changed screen, run once

- Items: item 1, item 5, item 6, item 7, item 8, item 10, CODEX-150
- Tier: opus. Size: medium. Parallel: no. Waits for: E1.4, E2.3, E3.2, E3.3, E4.1, E5.4, E6.1, E6.2, E6.3, E7.7.
- Done when: spec.json holds a row for each changed screen behaviour: a pack row selected then loaded, deleted, cloned, exported and imported back; the Weapons tab's full attack and band words; the languages edit showing in the Biography tab without reopening; the forced weapon pick; the gear row's waits at the values CODEX-150 names. The inventory page agrees. One local screen-test run on the final code is green, and its results are in the receipt.
- Failing test first: The new and changed rows, run alone with --only against the head before the fixes where a guest is free: each must fail there for its stated reason.
- Owns: `apps/desktop/scripts/ui-smoke/spec.json`; `docs/testing/ui-smoke-inventory.md`; `docs/stc/stc-51-ui-testing-fixes/artifacts/E8/screen-test-run.md (new)`
- Reads: `apps/desktop/src/testSupport/uiSmokeSpecSchema.test.ts`; `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.md`
- Runs: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e8-1 node scripts/ui-smoke/run.mjs --out $HOME/smoke-stc51-e8-1' (the whole set once, on the final code state)`; `the test command affected_tests.py prints for uiSmokeSpecSchema.test.ts`
- Notes: The only card that writes spec.json, so no work card waits on it. This is the one long local run of the package (AGENTS.md rule 10: the screen tests are what no workflow runs). Rows that break by design before this card: pack-load-character-opens-pack-character, sheet-weapons-rifle-attacks-and-range-bands, sheet-languages-stored-aldric, sheet-gear-enter-on-worn-item. Count the rows with python, not by hand.

#### E8.2 Closure: the architecture docs, the package docs and the release notes say what the code now does

- Items: item 1, CODEX-135, ruling 1
- Tier: sonnet. Size: small. Parallel: yes-after-E8.1. Waits for: E8.1.
- Done when: docs/architecture/desktop-app.md, rule-packs.md and persistence.md describe the one Load list, the pack commands and the form marks as built; the package's progress, decisions and release notes are complete; each figure carries its command; brief_check reports no path that does not exist in the pages this card wrote. The version surfaces read 0.51.0, the build workflow stamps 0.51.<run number>, and docs/stc/current-release.json reads tranche 51 and points at this package's release notes (D-9; the STC-50 move is the model: `git show --stat 21a12009220`). If origin/develop already holds a higher version, the higher one stays.
- Failing test first: For the version: buildVersionTriple.test.ts asserts the 0.51. prefix first and fails, then the version files move; the other owned test files change only their build label. For the docs: python3 scripts/brief_check.py on each page written.
- Owns: `docs/architecture/desktop-app.md`; `docs/architecture/rule-packs.md`; `docs/architecture/persistence.md`; `docs/stc/stc-51-ui-testing-fixes/progress.md (made at package build)`; `docs/stc/stc-51-ui-testing-fixes/release-notes.md (made at package build)`; `docs/stc/stc-51-ui-testing-fixes/HANDOFF.md (made at package build)`; `.github/workflows/publish-tester-release.yml`; `apps/desktop/package.json`; `apps/desktop/package-lock.json`; `apps/desktop/src-tauri/Cargo.toml`; `apps/desktop/src-tauri/Cargo.lock`; `apps/desktop/src-tauri/tauri.conf.json`; `apps/desktop/src/release/buildVersionTriple.test.ts`; `apps/desktop/src/operatorTriage/buildOperatorTriageDraft.test.ts`; `apps/desktop/src/testSupport/makeSurface.ts`; `apps/desktop/src/testerWorkbench/feedback/bug/composeBugReport.test.ts`; `apps/desktop/src/testerWorkbench/feedback/enhancement/composeEnhancementRequest.test.ts`; `apps/desktop/src/testerWorkbench/feedback/evidence/captureFeedbackEvidence.test.ts`; `apps/desktop/src/testerWorkbench/loadTesterWorkbenchSurface.test.ts`; `apps/desktop/src/testerWorkbench/status/createWorkbenchStatus.test.ts`; `docs/stc/current-release.json`
- Reads: `docs/stc/stc-51-ui-testing-fixes/pack-differences.md`; `docs/stc/stc-51-ui-testing-fixes/artifacts/E0/totals-receipt.md`; `docs/stc/stc-51-ui-testing-fixes/artifacts/E7/tab-switch-guard.md`
- Runs: `python3 scripts/brief_check.py <each page written>`; `python3 scripts/affected_tests.py --base origin/tranche-51 (run what it prints; Cargo.toml and Cargo.lock change only their version line, so an exit 3 goes to the lead, prefix step 7)`
- Notes: Docs, plus the version move of D-9: the picker's tests run for the version files; no long run follows it (AGENTS.md rule 10). docs/architecture/pcg-import.md is not here: the import cards change it with the code, because a test reads it.

#### E8.3 Closure: board, branch sweep, pull request into develop, build watch, and the alpha that holds each fix

- Items: answer 4, answer 6, CODEX-424, CODEX-143, CODEX-135, CODEX-150, CODEX-411, CODEX-412
- Tier: sonnet. Size: small. Parallel: no. Waits for: E8.2.
- Done when: Every card of the package is Done on the board, with no open card; the six waiting cards are closed or carry what is left. Local and remote branches of the package that are merged by content are deleted. The pull request into develop is merged with scripts/merge_pr.sh after its check is green. The build after the merge is green, and each intake item's card names the alpha version that holds its fix, for the operator's check.
- Failing test first: No code test. Each wait has an existence check and a time limit.
- Owns: `docs/stc/stc-51-ui-testing-fixes/youtrack.md (made at package build)`; `docs/stc/stc-51-ui-testing-fixes/progress.md (made at package build)`
- Reads: `scripts/merge_pr.sh`; `.github/workflows/pr-tests.yml`; `.github/workflows/publish-tester-release.yml`
- Runs: `gh pr checks <n> --watch`; `scripts/merge_pr.sh <n>`; `gh run watch <build run id>`; `gh release list --limit 1`
- Notes: No graph refresh (answer 6). No release check and no local full suite at closure (AGENTS.md rule 10): the PR check and the build are the gate. Never chain cleanup after a merge with `;`. Never commit on develop. A branch is deleted only when merged by content.
