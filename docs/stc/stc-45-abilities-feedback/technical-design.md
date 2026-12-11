---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
artifact_type: technical-design
date: 2026-12-03
status: planning — every file:line was read at `dbf1b52b66` by the reference pass (`decisions.md §14`); nothing was run
---

# STC-45 Technical Design

Line numbers are from `dbf1b52b66`. A card re-finds its symbols with `python3 scripts/files_you_own.py` and
`graphify query "<symbol>"` before its first write; a line number is a hint, a symbol is the reference.

Short paths: `hub/` = `apps/desktop/src-tauri/src/`; `ui/` = `apps/desktop/src/`; `pc/` =
`src/rules_core/pilot_compute/`; `ingest/` = `crates/codex-ingest/src/`.

## 1. The comparison with PCGen (E1, E4.13)

Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`): E4.13 (the count to 0). The comparison and the count that only goes down stay here (E1).

```
builds.tsv ──► generator ──► <slug>.pcg ──► PCGen (pinned) ──► <slug>.values.txt + <slug>.pdf   (committed)
                                  │
                                  └──► our import ──► our sheet values ──► compare every value ──► difference rows
```

- **Export:** `scripts/oracle_harness/sheet-totals.txt.ftl` and `pcg-gear.txt.ftl`, run by
  `scripts/oracle_harness/pcg_import_parity/run.sh` through `scripts/pcgen-run-character.sh`.
- **Compare:** `crates/codex-ingest/tests/pcg_import_parity.rs` (what the importer reads) and
  `hub/pcg_import_parity_desktop.rs` (what the sheet computes).
- **The count that only goes down:** `tests/fixtures/pcg_characters/difference-count.txt`. A test fails when the
  measured count is above it. A card lowers it in the commit that removes differences. Nothing raises it.
- **One allowed reason:** `ruled`, with the section of `decisions.md` that holds the operator's ruling.
- **PCGen is not needed to run the tests.** The exports are committed. A check that needs the oracle
  (`run.sh --check`) re-makes them and diffs.

**What this proof does not cover:** a rule PCGen itself gets wrong; a class no build uses at the level the seed
gave it; a value neither sheet prints.

## 2. Counts, adds and switches (E2)

### 2.1 One shape for every count

| Count | Maximum from | Refused today in the backend? | Add target (new) |
|---|---|---|---|
| Feats | `feat_budget` (`src/rules_core/feat_budget.rs:377`), via `feat_budget_for` (`hub/character_hub.rs:951`) | yes (`:5357-5362`) | `feat_budget` |
| Ability pool picks | `ability_budget` (`src/rules_core/ability_budget.rs:277`), via `budget_at_root` (`hub/abilities.rs:151`) | yes (`:295-300`) | `ability_pool:<sub-tab>` |
| Spells known | each class's `unmet_*_known_spell_conditions` | only for classes with that rule; bypassed by `spellsOutsideClassList` | `spells_known:<class>:<level>` |
| Spellbook, "add" way | `book_limit` (`hub/character_ledger.rs:297`), and only castable spell levels | no | none (`decisions.md §11a`: "copy" is the way past it) |
| Spellbook, "copy" way | none | no, and it stays so | none |
| Skill points | the engine's total | frontend only (`ui/characterHub/customModel.ts:286`, `:304`) | `skill_points` (exists) |

The target names are the design; E2.5 may choose other spellings and says so in its receipt. A grant is
`CustomGrantDto {id, label, target, value, reason}` (`hub/character_custom.rs:63-74`); `reason` is the note.

### 2.2 The note on the math sheet

A grant changes a number. That number's derivation text gains "; GM grant +N: <note>". The math block prints the
derivation (`hub/print/blocks/math.rs:11-31`). Hit points already say "GM grants +N" with no note
(`hub/character_hub.rs:~3563`).

### 2.3 Files that name the two removed switches

`hub/character_ledger.rs:114`, `:118`; `hub/character_custom.rs:137`, `:146`; `hub/character_hub.rs:5357-5362`,
tests `:18803`, `:18811`, `:18928`, `:19403`, `:19415`, fixture `:23685`; `hub/abilities.rs:295-300`, `:339`,
`:360`, test `:781`; `hub/print/blocks/mod.rs:104`, `:108`; `hub/print/blocks/extras.rs:46`, `:50`;
`print_pf_blocks.rs:412-416`; `ui/characterHub/customModel.ts:86`, `:91`, `:101`, `:106`, `:117`, `:122`;
`CharacterSheet.tsx:4377`, `:4387`; `characterProgression.ts:252`; `AbilitySubTab.tsx:21`, `:24`, `:252`;
`abilitySubTabModel.ts:67-68`, `:95`; tests `customModel.test.ts:171`, `:174`, `OverrideTag.test.ts:14`, `:21`,
`houseRulesModel.test.ts:40`, `characterProgression.test.ts:109-110`, `abilitySubTabModel.test.ts:184`;
`scripts/slow-tier.tsv:114`. Re-derive: `git grep -n -i 'ignoreFeatBudget\|ignoreAbilityBudget\|ignore_feat_budget\|ignore_ability_budget' -- apps src crates scripts`.

**Loading old files.** The `Overrides` struct ignores an unknown key. The `OverrideFlag` enum does not: a
`ledger.json` with `"override":"ignoreFeatBudget"` fails to read. E2.8 keeps a reader for the two old values
that maps them to "no override".

### 2.4 The unreachable sites

Three places must change together (E2.1, E2.2): where the token is redacted
(`ingest/bin/enrich_class_raw_tokens.rs:86-96`; `ingest/pcgen_import/cache_gen/enrich_raw_tokens_shared.rs:129`;
`cache_gen/class_feature.rs:1113`, `:1138`, `:1180`; `pcgen_import/member_typing.rs:224`); the converter
(`sheet_rule/table.rs:349`; `convert.rs:1486`, `:1497`); and the guards that must still pass
(`corpus_literal_sweep.rs`, `bin/declared_pi_shipping_audit.rs`, `src/rules_core/pi_screening.rs`). The
neutral-name precedent: `src/rules_core/codex_neutral_name.rs:75`, `:82`.

## 3. Weapons (E3)

| Number | Today | Card |
|---|---|---|
| Total to-hit | computed (`pc/feat_pillar_and_pool_aggregation.rs:2904`; `src/rules_core/pilot_compute_corpus.rs:811`), printed (`hub/print/blocks/gear.rs:102-130`), not on the tab | E3.7 |
| Iterative attacks | absent | E3.3 |
| Damage ability | Strength only (`pc/damage_total.rs:388`, `:417`) | E3.4 |
| Critical range | record value; Improved Critical for table weapons only (`:3114-3129`); keen absent | E3.5 |
| Range increment | `weapon_range_increment` (`pc/damage_total.rs:1172`), printed, not on the tab | E3.6, E3.7 |
| Misfire, capacity | prose or absent | E3.6 |

Each new number is an engine explanation row. The tab (`ui/characterHub/weaponsTabModel.ts`) and the print
(`gear.rs`) render rows.

## 4. The import (E4)

**Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** This section is kept for STC-47 (`../stc-47-intake.md` item 9). No card of this package
builds it.

### 4.1 The path today

`LoadCharacterScreen.tsx:406-431` → `boundary/importPcg.ts:53` → `import_pcg` (`hub/character_hub.rs:8873`) →
the `pcg_import` sidecar (`ingest/bin/pcg_import.rs`; `ingest/pcg_import/{parse,map,catalog,wire}.rs`) →
`import_pcg_json` (`:8819-8851`) → `import_character_from_json` (`:8534-8614`) →
`resolve_unified_pilot_snapshot` (`hub/pf1_adapter.rs:803`). Any claim-blocking diagnostic → `Blocked` → the
folder is removed (`:8847`) → "Import failed".

### 4.2 The path after E4.4

A loop around the last step: on `Blocked`, map each diagnostic to the request element it names, remove that
element, record `{what, why}`, compute again. The loop ends when the character computes or when a diagnostic
names nothing removable (then the import reports that one thing and the card that owns it is a defect card, not
a user message). The records go to `bio.notes` under `## Import Errors`.

### 4.3 What a new book changes (the checker of E4.10 reads this list)

`src/rules_core/rules_catalog/mod.rs:200` `RuleSetId`; `ingest/pcgen_import/sheet_rule/closure.rs:34`
`EXTRA_BOOK_DIRS`; `ingest/bin/gen_equipment_gap_tables.rs:450` `BOOK_INPUTS`;
`src/rules_core/rules_catalog/equipment_gap_tables.rs:40`; `src/rules_core/rules_data_package.rs:774+`;
`tests/corpus_catalogs/equipment_gap_tables.rs:23`; `hub/equipment_catalog.rs` per-book counts;
`hub/feat_catalog.rs:612`; `cache_gen/class_feature.rs:189`; `cache_gen/feat_gap.rs:255`;
`src/rules_core/race_resolver.rs:553`; `hub/race_catalog.rs:146`; `hub/corpus_full.rs:41`;
`scripts/supersession_register_gate.py:85-124`; `scripts/shape_ledger.py:316`; `data/stubs/`;
the book's `LICENSE.json`; `docs/governance/license-matrix.md`; `docs/architecture/corpus-ingest.md`.
This list is what the reference pass confirmed; it is not proven complete. E4.10's checker is the mechanism
that makes a missing place fail.

### 4.4 Equipment reaches the Market through one function

`equipment_resolver::equipment_catalog_rows()` (`src/rules_core/equipment_resolver.rs:224`): the hand tables
chained with `equipment_gap_tables::equipment_gap_rows()`. A new book's equipment appears only through a
registered gap table.

## 5. The editor (E5)

All CodeMirror code is under `ui/editor/`. Four users, seven plain text boxes (`decisions.md §8`). The boundary
is unchanged: campaign files through `boundary/campaignFolder/`; biography and notes through
`updateCharacterBio` (`boundary/characterBio.ts:74`) into `bio.json`. Print: the sheet goes to Typst as JSON
(`hub/print/typst.rs:93`); E5.6 adds a small Markdown-to-Typst-content step for headings, bold, italic, lists
and links. User text never becomes Typst code.

## 6. Starfinder and Cyberpunk RED (E6)

Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`): E6.5 (skill ranks) and E6.4's 17 open census rows (`../stc-47-intake.md` item 10).

The Pathfinder tab's parts are `AbilitiesTab.tsx`, `AbilitySubTab.tsx`, `abilitySubTabModel.ts`,
`boundary/abilities.ts`, `hub/abilities.rs`, `src/rules_core/ability_budget.rs`. The last two are bound to the
Pathfinder package and base chassis; E6.2 gives them a game-system parameter. Cyberpunk RED has its own model
(`hub/cpr_creation.rs`, `cpr_improve.rs`, `cpr_sheet_print.rs`, `src/rules_core/cpr/sheet.rs`); it gets its
choices shown and asked for, not the Pathfinder tab.

## 6a. Spells (E8)

Two kinds of caster. A **spellbook** caster: two ways in, "add" (capped, castable levels only) and "copy" (no cap, any level), recorded per spell; per-day numbers per level; a spell above the
castable level is allowed and marked. A caster who **knows** spells: capped per level (`§2.1`); per-day numbers.
Existing parts: `ui/characterHub/spellsTabModel.ts`, `spellsPerDayModel.ts`, `spellDialogModel.ts`,
`addSpellAffordanceModel.ts`; `hub/print/blocks/spells.rs` (`spells` `:93`, `spellbook` `:199`, the spell card
fields `:194`, `per_day_id` `:64`). The day's choice of spells is pencil work on the printed page; the app
stores none of it. An item spell is an engine row from the item's record, shown on the tab and printed.

## 7. Process mechanisms (E0)

| Mechanism | File |
|---|---|
| Wait helper | `scripts/wait_for.py` *new* |
| Busy mark | `scripts/test_timing.py` |
| The script reads the board at each step | `artifacts/cycle_0/workflow.template.js` |
| The closure list runs first | the dispatch prefix; `scripts/files_you_own.py` |
| The receipt names command and scope | `receipts.md §2` |
| Baselines | `scripts/verify-baselines.env` |
