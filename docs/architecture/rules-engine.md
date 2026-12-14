# Rules engine

> Scope: The headless rules-computation spine for Pathfinder 1e, Starfinder 1e and Cyberpunk RED — from chosen character input through the deterministic chassis engine to the boundary contract the GUI consumes.
> Last verified: **2026-12-13 against `tranche-47` (`d1284d48a1`, STC-47 E7.3; every added line checked in the code by the claims critic)** for §3g (weapon lines, the one sheet load, the class armour gate, casting blocks and spell-use rows, the feat lookup order, converter spell lines, monster races); The code is unchanged from there to `3dc9117b4c`, the head merged into `tranche-47` (`git diff --name-only 983a4e832f 3dc9117b4c -- src crates apps` prints 0 lines).
> Last verified: **2026-12-06 against `tranche-45` (STC-45 E7.3)** for the casting-rows stage (`class_casting_tables.rs`) and the feat budget's Custom tab pool (`feat_budget::CUSTOM_POOL`). Earlier: **2026-11-20 against `tranche-22` (`fc465cddd1`, SD-42 E5.3)** for weightless containers (`contents_weight_factors`), `slot_kinds_allowed`, the armor-quality fold in `equipment_effects.rs` and the skill helpers `skill_focus_bonus` / `size_skill_modifier`. Earlier pass: **2026-11-16 against `tranche-21` (`be27ecc83d`, SD-41 E5.3)** for `damage_total.rs`'s carried entry point and Unarmed row, `containers.rs`, the encumbrance arguments (pieces, created items, sizes, modifier divisors), the settled equipment fields and `climb_ft`. Earlier pass: **2026-11-07 against `tranche-19` (`e5c7415d7f`)** for `body_slots.rs` and `feat_budget.rs`. Earlier pass: **2026-10-15 against `tranche-18` (`9d23977679`, SD-38 closure truth-up)** for §3f (the Cyberpunk RED `cpr`
> engine), the `GameSystem` description and the module-map note. Earlier: **2026-10-07 against `tranche/17` (`b99c3d4b02`, SD-37 closure truth-up)** for §3e (the Starfinder 1e
> generic chassis: the `sf_*` readers, `game_system.rs`, the engine master link) and for every reference to the
> Pathfinder rules tables, now a data package read through `src/rules_core/rules_catalog/` (the compiled `rules_tables`
> module no longer exists; see [rules-data-tables.md](./rules-data-tables.md)). Pathfinder compute behaviour is unchanged
> by SD-37: the Aldric and Elowen seed render hashes are equal before and after
> (`awk '/^pf-seed-render (aldric|elowen) /{print $2, substr($3,8,8)}' docs/stc/stc-37-starfinder-1e/artifacts/epic_7/E7.2_logs/pf_hash.log`
> → `aldric 1d830682`, `elowen 8d1a711c`). The SD-36 Epic F figures in §3d were not re-derived this pass; they are
> the Epic F closure values (class census `63 of 63`, `68 of 74`, `185 of 185`). No module under `src/rules_core/`
> reads a PCGen token (`python3 scripts/pcgen_residue_gate.py --check --closure`).
> Maintenance: updated at SD closure — see [README.md](./README.md) §Maintenance contract

This document orients a contributor entering `src/rules_core/` cold. It describes the compute spine
end-to-end, the fail-honest convention every engine in this tree follows, and a catalog of the
per-domain engines with their entry points. It does not restate per-line rules content — read the
cited modules for that.

## Module map

`src/rules_core/` has no subdirectories of its own besides `pilot_compute/`, `equipment_effects/`,
`feat_prereqs/`, `level_up/`, `spellbook/`, `cpr/` (Cyberpunk RED, §3f) and `rules_catalog/` (the last is
[rules-data-tables.md](./rules-data-tables.md)'s territory). `game_system.rs` names the game system a package root belongs to, and
`rules_data_package.rs` loads the Pathfinder table package. Every other file listed here is a flat
sibling module. Grouped by role, not alphabetically — this is what
`ls src/rules_core/*.rs src/rules_core/*/` groups into by reading each module's own doc comment:

```mermaid
flowchart TD
    subgraph input["Input & bridging"]
        character_input["character_input.rs\nCharacterInput, fixture loader"]
        composed_input["composed_input.rs\ncompose(): input + corpus -> ComposedCharacterInput"]
        source_content["source_content.rs\nSourceRef, SourcePackageContent"]
    end

    subgraph chassis["Deterministic chassis"]
        pilot_compute["pilot_compute/\ncompute_pilot_base_chassis, build_pilot_headless_receipt"]
        pilot_compute_corpus["pilot_compute_corpus.rs\ncompute_pilot_with_corpus"]
    end

    subgraph sheetrule["Sheet-rule layer (the corpus)"]
        sheet_rule["sheet_rule.rs\nrender_sheet(), SheetLineValue"]
        sheet_rule_catalog["sheet_rule_catalog.rs\ncatalog rendering, no character"]
        corpus_loader["corpus_loader.rs\nload_sheet_rules, load_equipment_corpus"]
        settled_corpus["settled_corpus.rs\nread_*_bundle()"]
        race_resolver["race_resolver.rs\nload_race_corpus, RaceCorpus::resolve"]
    end

    subgraph domain["Per-domain engines"]
        spellbook["spellbook.rs + spellbook/*"]
        skill_allocation["skill_allocation.rs"]
        feat_prereqs["feat_prereqs.rs + feat_prereqs/*"]
        feat_effects["feat_effects.rs"]
        equipment_effects["equipment_effects.rs + equipment_effects/*"]
        damage_total["damage_total.rs"]
        level_up["level_up.rs + level_up/*"]
        encounters["encounters.rs / party_cr.rs"]
    end

    subgraph boundary["Boundary"]
        contract["contract.rs\nPilotReceipt, to_pilot_receipt, printed_sheet_cell_map"]
        pilot_view_model["pilot_view_model.rs"]
        pilot_failure["pilot_failure.rs"]
    end

    character_input --> composed_input
    source_content --> composed_input
    composed_input --> pilot_compute
    pilot_compute --> pilot_compute_corpus
    corpus_loader --> pilot_compute_corpus
    settled_corpus --> corpus_loader
    race_resolver --> pilot_compute_corpus
    corpus_loader --> sheet_rule
    sheet_rule --> pilot_compute
    pilot_compute_corpus --> contract
    domain --> contract
    sheet_rule_catalog -.->|no character, catalog/picker use only| domain
    contract --> pilot_view_model
    contract --> pilot_failure
```

*This module never simulates a rule it cannot settle to a number, dice, or the rule's own words —
see §"The sheet rule" below; the diagram's `sheetrule` box is what carries that discipline into the
spine.*

`src/support/paths.rs` (new, Epic C1.3) is the shared filesystem-path helper module every one of the
boxes above that touches `data/corpus/` calls into: `repo_root()`, `corpus_root()` (`data/corpus`
joined onto `repo_root()`), and `find_json_files()` (a sorted, deterministic recursive `*.json`
walk that skips `_parity/` directories and `LICENSE.json` files — sorted specifically because
`corpus_loader`/`race_resolver` push records into a `Vec` in walk order, and a resolver breaks a
key collision by position, so filesystem read-order non-determinism would make record precedence
non-deterministic across checkouts). Before this module existed, `repo_root()` was defined
byte-identically in six places and `find_json_files()` in three more; this is a pure move (no
behavior change), consolidating them into one file every caller now imports from.

## The compute spine, end to end

The engine has six layers (five hand-transcribed chassis layers, plus the sheet-rule layer added by
SD-35 — see §"The sheet rule" below). Data flows strictly downward; nothing later in the list
mutates or re-derives what an earlier layer already produced.

```mermaid
flowchart LR
    A["CharacterInput\n(character_input.rs)"] --> B["ComposedCharacterInput\n(composed_input.rs)"]
    B --> C["PilotBaseChassisComputation\n(pilot_compute/, entry: class_shared_core.rs)"]
    C --> D["CorpusPilotReceipt\n(pilot_compute_corpus.rs)"]
    D --> E["PilotReceipt\n(contract.rs::to_pilot_receipt)"]
    E --> F["Vec&lt;PrintedSheetCell&gt;\n(contract.rs::printed_sheet_cell_map)"]
    G["data/sheet_rules/**\n(converted corpus, read via corpus_loader)"] --> C
    H["rules_catalog::&lt;book&gt;::*\n(package-backed chassis tables)"] --> C
```

*One character request, six inputs converge on `compute_pilot_base_chassis`, one receipt exits
through `printed_sheet_cell_map` — nothing downstream of `contract.rs` reaches into any earlier
layer directly.*

```mermaid
sequenceDiagram
    participant UI as Desktop screen
    participant Contract as contract.rs
    participant Corpus as pilot_compute_corpus.rs
    participant Chassis as pilot_compute/ (class dispatch)
    participant Pillars as feat_pillars.rs / feat_pillar_and_pool_aggregation.rs
    participant Seams as race_seams.rs
    participant SheetRule as sheet_rule.rs

    UI->>Contract: to_pilot_receipt(receipt, input, corpus)
    Contract->>Corpus: compute_pilot_with_corpus(input, corpus)
    Corpus->>Chassis: compute_pilot_base_chassis(input)
    Chassis->>Chassis: compute_class_chassis (class_occult_and_psionic.rs)
    Chassis->>Pillars: class-granted feats, pool-group aggregation,\ntotal saves, selected skill modifiers
    Chassis->>Seams: explain race seam for the chosen race
    Chassis->>SheetRule: render_sheet(package, seed, facts)
    SheetRule-->>Chassis: a Vec of SheetLine
    Chassis-->>Corpus: PilotBaseChassisComputation
    Corpus-->>Contract: CorpusPilotReceipt
    Contract->>Contract: resolve feats/equipment,\ncompute weapon damage
    Contract-->>UI: PilotReceipt, printed_sheet_cell_map
```

*The class dispatch call fans out into the per-domain pillar/seam functions cataloged below before
the sheet-rule layer renders the corpus's own words; every arrow is a real function call, not an
illustrative simplification — see the cited modules for the exact call sites.*

### 1. `src/rules_core/character_input.rs` — chosen picks only

`crate::rules_core::character_input::CharacterInput` is the wire shape for what a player chose:
race, class levels, ability scores, selected feats, skill-rank allocations, equipment selections,
spell selections, and free-form selected choices (feat/trait/domain-style picks keyed by
`choice_set_id`/`selection_id`). The module's own header comment states the boundary precisely: it
"deliberately does not compute derived values, evaluate effects, or interpret formulas."
`ChosenCharacterState` (the payload of `CharacterInput.chosen`) is a pure data record — no method on
it computes anything.

The module also owns a plain-text fixture grammar and its loader, `load_character_input_fixture`,
which parses `key=value` lines (`race_id=`, `class_level=`, `ability=`, `feat=`, `skill=`,
`equipment=`, `choice=`, `spell=`, `provenance=`) into a `CharacterInput`. Every malformed or
missing-required-field line produces a `CharacterInputDiagnostic` with `claim_blocking: true` (see
`diagnostic()` at the bottom of the file); the loader either returns a fully valid `CharacterInput`
with zero diagnostics, or `None` with the diagnostics that explain why. This is the first appearance
of the fail-honest pattern described below — it starts at the input boundary, not just inside the
compute engine.

`EquipmentSelection.active_state: ActiveState` (`EquippedActive` / `Absent` / `SelectedInactive`) is
the field every downstream equipment-aware computation filters on; a selection that is merely
recorded but not active contributes nothing (see `src/rules_core/contract.rs`'s `to_pilot_receipt`, which filters
on exactly this field before computing equipment effects).

### 2. `src/rules_core/composed_input.rs` — bridging chosen input with corpus content

`compose(character_input: CharacterInput, corpus: SourcePackageContent) -> ComposedInputLoadResult`
in `src/rules_core/composed_input.rs` is the consumer-side bridge between what the player chose
(`CharacterInput`) and what the loaded PCGen corpus actually contains (`SourcePackageContent`,
defined in `src/rules_core/source_content.rs`). It performs exactly three checks, no rule evaluation:

1. `character_input.source_package_id` must equal `corpus.package_id` — a mismatch is an `Error`-severity `ComposedInputDiagnostic` and `compose` returns `composed: None`.
2. An empty corpus is not fatal — it produces a `Warning`-severity `EmptyCorpus` diagnostic, but `composed` is still populated (the deterministic-pilot path can still evaluate with seeded defaults).
3. Otherwise composition succeeds with zero diagnostics.

The module's doc comment explains why this lives in `rules_core` rather than `pcgen_import`: it is a
"transport-and-shape carrier" — no parsing, no include resolution, no IR conversion. Those live
upstream in `pcgen_import` (`include_resolver`, `ir_converter`, `lst_parser::*`), which
`src/rules_core/composed_input.rs` calls only through its convenience loader `load_composed_core_rulebook` (PCC
entry file → resolved include graph → per-kind LST parse → owned parser containers) and
`project_corpus_from_owned` (owned containers → a borrowed `SourcePackageContent`). The borrow
discipline is deliberate: the corpus's records borrow from the owned parser containers, so the
caller must keep `owned_inputs` alive as long as it uses the corpus — the module comment states this
was chosen over `unsafe` lifetime transmutes to keep the borrow auditable.

`ComposedCharacterInput<'a>` (the `Some` case of `composed`) is the actual input the rest of the
spine consumes: it owns the `CharacterInput` and holds the borrowed `SourcePackageContent`.

### 3. `src/rules_core/pilot_compute/` — the deterministic chassis engine

**A naming note, once, for a newcomer:** "pilot" here is a historical module name (`pilot_compute`,
`PilotReceipt`, `build_pilot_headless_receipt`, …) inherited from this engine's original prototype
phase, well before all 31 fully-tabled classes reached `Computed`. It is not a scope statement and
does not mean this subsystem is a limited trial today — it is the live compute spine for every
class/level combination named in the [class/level coverage catalog](#3-src_rules_corepilot_compute---the-deterministic-chassis-engine)
below.

*Restructured 2026-09-20, SD-36 Epic C1.* Before Epic C1, `pilot_compute.rs` was one ~88,800-line
file (test code included) — by far the largest in `rules_core`. Epic C1 split it into a directory of
41 submodules plus a 297-line `mod.rs`, **as a pure code-move**: every submodule opens with `use
super::*;` (a child module sees a parent's private items in Rust, so nothing needed to be made more
visible than it already was) and `mod.rs` blanket-`pub use`s each submodule back into its own
namespace, so every pre-existing `pilot_compute::<name>` call site outside this directory — the
desktop crate, `crates/codex-ingest`, this file's own inline tests — keeps resolving unqualified,
name for name, with zero call sites edited and zero behavior changed. `mod.rs` itself is now just
module declarations and re-exports (no compute logic); read `class_shared_core.rs` first instead —
it holds the actual entry points.

**The split is by rough file-position windows from the original monolith, not by rewritten
semantics** — several submodule names describe what was locally *around* the code better than what
the code *is*. `compute_class_chassis` and `compute_multiclass_base_chassis` (the class dispatch
table itself) both landed in `class_occult_and_psionic.rs`, not `class_dispatch.rs`; `compute_total_saves`
and `compute_selected_skill_modifiers` both landed in `feat_pillar_and_pool_aggregation.rs`, not
`skills_and_saves.rs`. `class_dispatch.rs`, `skills_and_saves.rs`, `spellcasting.rs`, and
`pool_groups.rs` are, today, almost entirely `#[cfg(test)]` regression suites for logic implemented
in a *different* submodule — a residue of the monolith's own test placement, preserved as-is by the
move. **Treat a submodule's name as a hint, not ground truth; `grep -rn 'pub(super) fn <name>'
src/rules_core/pilot_compute/` is.**

**Entry points** (`src/rules_core/pilot_compute/class_shared_core.rs`, `mod.rs`'s re-export makes
both reachable as `pilot_compute::<name>` from outside this directory exactly as before the split):

- `compute_pilot_base_chassis(input: &CharacterInput) -> PilotBaseChassisComputation` — the core computation. Produces ability modifiers, base attack bonus, base saves, the combat baseline (melee attack bonus for the first melee weapon in hand, or none; armor class for a worn Chain Shirt, or no armor), total saves, selected skill modifiers, and a long tail of per-race and per-class explanation/diagnostic records, all accumulated into one `PilotBaseChassisComputation`.
- `build_pilot_headless_receipt(input: &CharacterInput) -> PilotHeadlessReceipt` — a thin wrapper that runs `compute_pilot_base_chassis` and derives one `HeadlessReceiptStatus` (`Computed` or `Blocked`) from whether any diagnostic in the result is claim-blocking. This is the receipt shape `src/rules_core/pilot_view_model.rs` and `src/rules_core/pilot_failure.rs` consume (see below); it predates and is narrower than the SD-20 boundary contract's `PilotReceipt` (§5).
- `has_supported_class_chassis(input: &CharacterInput) -> bool` (`class_shared_core.rs`) — the single shared gate every other per-domain pillar (`compute_total_saves`, `compute_combat_baseline`, `compute_selected_skill_modifiers`) checks independently of `compute_class_chassis`. It is a long `||` chain of per-class-family `is_supported_<x>_single_class`/`supported_<x>_level` predicates — the module's own comments record more than one wave where a class's chassis dispatched correctly through `compute_class_chassis` but its receipt still never reached `Computed`, because this shared gate had no matching arm. **Adding chassis dispatch for a class and not adding it here is the single most common way a "done" class stays claim-blocked.**

**The pilot_compute/ submodule map** (grouped by role; `pub`/`pub(crate)` visibility per `mod.rs`'s
own declarations — everything else is a private submodule reachable only via the blanket re-export):

```mermaid
flowchart TD
    modrs["mod.rs\n(module decls + pub use re-export only)"]

    subgraph entry["Entry points & dispatch"]
        class_shared_core["class_shared_core.rs\ncompute_pilot_base_chassis, build_pilot_headless_receipt,\nhas_supported_class_chassis"]
        class_occult["class_occult_and_psionic.rs\ncompute_class_chassis (the dispatch table),\ncompute_multiclass_base_chassis"]
    end

    subgraph perclass["Per-class-family pillar/spell explainers (11 files)"]
        pc1["class_fighter.rs / class_barbarian.rs /\nclass_monk.rs / class_rogue.rs"]
        pc2["class_cleric.rs / class_druid_shaman.rs /\nclass_paladin_ranger.rs"]
        pc3["class_sorcerer_wizard.rs /\nclass_wizard_prepared_spellbook.rs / class_bard_skald.rs"]
        pc4["class_alchemist_investigator.rs /\nclass_inquisitor_warpriest.rs /\nclass_hunter_cavalier_swashbuckler.rs"]
        pc5["class_summoner_witch.rs / class_oracle.rs /\nclass_slayer.rs / class_ultimate_combat.rs"]
    end

    subgraph untabled["Classes with no hand-authored chassis table"]
        crb_untabled["crb_untabled_class_chassis.rs\nCRB's 7 NPC/Ex-* classes"]
        base_untabled["untabled_base_class_chassis.rs +\nuntabled_base_class_feature_roster.rs\n20 real base classes, no table"]
        generic_chassis["generic_class_chassis.rs\n78 more PC classes across 14 books,\nlive-dispatched BAB/save chassis (no\nper-class hand-authored explainer)"]
    end

    subgraph converted["Converted-corpus readers"]
        sheet_rules_chassis["class_chassis_sheet_rules.rs\nthe ONE live reader of\ndata/sheet_rules/&lt;book&gt;/class/*.json"]
        resolved_prose["resolved_prose.rs\nrule prose + this character's numbers"]
        grant_consumer["class_feature_grant_consumer.rs\ngeneric class_feature GRANT-fact consumer"]
        domain_power["domain_power.rs\nCleric/Inquisitor domain-power formulas"]
    end

    subgraph shared["Cross-cutting pillars"]
        combat["combat.rs\ncompute_combat_baseline"]
        feat_agg["feat_pillars.rs +\nfeat_pillar_and_pool_aggregation.rs\ncompute_total_saves, compute_selected_skill_modifiers,\nclass-granted feats, generic pool-group aggregation"]
        race_seams["race_seams.rs\nper-race trait recognition family"]
        prestige["prestige_class_entry_gate.rs +\nprestige_class_features.rs +\nprestige_class_features_campaign.rs"]
        companion["companion.rs +\ncompanion_base_stat_table.rs"]
    end

    testonly["class_dispatch.rs, skills_and_saves.rs,\nspellcasting.rs, pool_groups.rs,\nuntabled_base_class_features.rs\n(almost entirely #cfg-test regression suites\nfor logic that lives in the boxes above)"]

    modrs -.->|declares + re-exports| entry
    modrs -.->|declares + re-exports| perclass
    modrs -.->|declares + re-exports| untabled
    modrs -.->|declares + re-exports| converted
    modrs -.->|declares + re-exports| shared
    modrs -.->|declares + re-exports| testonly
    class_shared_core --> class_occult
    class_occult --> perclass
    class_occult --> untabled
```

**Internal organization**, in the order `compute_pilot_base_chassis` calls its helpers (unchanged by
the split — this is the orchestrator's own call sequence, not a file boundary):

| Stage | Representative functions (real location) | What it grounds |
|---|---|---|
| Ability modifiers | `compute_ability_modifiers` (`class_shared_core.rs`) | `floor(score/2) - 5` per ability |
| Class chassis dispatch | `compute_class_chassis`, `compute_multiclass_base_chassis`, `is_supported_multiclass_mix` (`class_occult_and_psionic.rs`); `has_supported_class_chassis` (`class_shared_core.rs`) | Base attack bonus + base saves for the classes/levels the dispatch table recognizes; unsupported input pushes `class_chassis.unsupported` |
| Combat baseline | `compute_combat_baseline`, `unmet_combat_posture_conditions` (`combat.rs`) | Baseline melee attack bonus / armor class. No item is required: Melee is the first melee weapon in hand's, or base attack, Strength and size with none. This path has no corpus, so it refuses a worn item it holds no number for; the corpus twin the sheet reads resolves that item |
| Total saves | `compute_total_saves` (`feat_pillar_and_pool_aggregation.rs`) | Base save + relevant ability modifier, gated on `has_supported_class_chassis` |
| Selected skill modifiers | `compute_selected_skill_modifiers` (`feat_pillar_and_pool_aggregation.rs`), `unmet_selected_skill_posture_conditions` | Climb/Intimidate/Swim only, each at the character's own rank (no rank reads untrained), with a worn armor's check penalty |
| Per-class feature/spell explainers | `explain_fighter_class_features` (`class_fighter.rs`), `explain_hybrid_level1_chassis`/`explain_paladin_level1_chassis_and_spell_burden_separation`/`explain_ranger_level1_chassis_and_class_feature_separation` (`class_paladin_ranger.rs`), `explain_barbarian_level1_chassis` (`class_barbarian.rs`), `explain_monk_level1_chassis` (`class_monk.rs`), `explain_rogue_level1_chassis` (`class_rogue.rs`), `explain_sorcerer_level1_spell_baseline` (`class_sorcerer_wizard.rs`), `explain_wizard_level1_prepared_spell_baseline` (`class_wizard_prepared_spellbook.rs`), `explain_cleric_level1_spell_baseline` (`class_cleric.rs`), `explain_druid_level1_spell_baseline` (`class_druid_shaman.rs`), `explain_bard_level1_spell_baseline` (`class_bard_skald.rs`) | Per-class, per-level named feature and spell-baseline explanation/diagnostic records — one function family per one of the 11 core classes, now spread across the per-class-family submodules above |
| Per-race seams | `explain_human_pilot_race_seam`, `explain_human_trait_bundle`, `explain_dwarf_race_seam`, `explain_elf_race_seam`, `explain_gnome_race_seam`, `explain_half_elf_race_seam`, `explain_half_orc_race_seam`, `explain_halfling_race_seam` (all `race_seams.rs`) | Per-race trait recognition and (where grounded) numeric contribution — one function family per one of the 7 core races (Human's is split across two functions) |
| Casting rows for tabled casters | `explain_tabled_caster_spell_rows`, `diagnose_tabled_caster_known_counts`, `explain_psionic_manifesting_without_a_class_table`, `diagnose_psionic_powers_known` (`class_casting_tables.rs`, called from `class_shared_core.rs`) | Per-day, spells-known and spellbook-size rows for casters whose own class code grounds none (Inquisitor, Oracle, Summoner, Antipaladin, Adept, the six Occult Adventures casters, Magus, the vigilante Warlock and Cabalist, the bestiary racial casters), each table transcribed from the pinned PCGen oracle's `CAST:`/`KNOWN:` rows; a spell level holding more known spells than the table plus the Custom tab's `spells_known` grants is refused (Oracle and Inquisitor keep their own rule) |
| Cross-cutting validation | `validate_fighter_feat_choice_legality` | Input-legality checks that produce diagnostics without computing a value |

Each per-class/per-race function follows the same internal shape: a `supported_<class>_level(input)
-> Option<u8>` gate function decides whether the input's class/level combination is inside the
function's proven range, and the `explain_*`/`compute_*` function either produces real explanation
records or pushes a named claim-blocking diagnostic and stops. This gate-then-explain pairing recurs
at every level band; the functions' own doc comments record which named sub-features are grounded
versus still claim-blocked as of the current level ceiling for that class.

**Multiclass base-chassis dispatch and fold (SD-24 Epic 5; widened v0.6 alpha swarm task 4; generalised
SD-36 Epic F3b).** `compute_multiclass_base_chassis` (`class_occult_and_psionic.rs`) fires whenever
`input.chosen.class_levels.len() >= 2`. `is_supported_multiclass_mix` admits the mix when every member
passes `multiclass_fold::multiclass_member` and at least one member is not a prestige class:

- A non-prestige member's ISOLATED single-class input (the same input with only that class level) passes
  `has_supported_class_chassis`; a prestige member's converted record has a chassis row at that level.
- Each of the member's three saves has a source the fold can sum: the CRB class table (`good_saves_for`,
  the 11 tabled classes) or else `ClassChassis::save_shape` is `Good` or `Poor`. `Degraded`,
  `Unrecognized` or no record is a named claim-blocking diagnostic
  (`multiclass.save_shape.{degraded,unrecognized,unknown}`), never a silent poor save. A class that cannot
  join at all is `multiclass.class_unsupported`; a prestige-only mix states
  `prestige_class.requires_base_class_levels`.

The fold is one generic rule, no class named. BAB is the sum of each member's own BAB (isolated chassis, or
the prestige row). Saves sum each member's EXACT (`Rat`) save value -- `level/2 + 2` / `level/3` for a
table class, the class's own converted `Expr` otherwise (a prestige class's `(level+1)/2` / `(level+1)/3`
table form) -- and floor once. `multiclass_fold::explain_multiclass_fold` then adds the character-level
totals: `multiclass.hit_points` (maximized die for the first-listed class's first level, `die/2 + 1`
after, + Con per level) and `multiclass.skill_points` (each class's skill ranks per level + Int, at least 1,
times its levels; the ranks are the converted record's `Skill ranks per level` row, from `STARTSKILLPTS`
since F3b2, read off the class's chassis record, else its principal, else -- a class-selection class -- the
base class it is taken on). A class alone prints the same term as `class_chassis.skill_points` (F3b3). A
class whose record states no ranks is `class_chassis.skill_points.unknown`, named, non-blocking, and no
total prints (0 of 63 census non-prestige classes since F3b3). Each member's
own lines (`class_feature.*`, `class_spell.*`, `class_chassis.<class>.*`) come verbatim from its isolated
single-class run, re-scoped `multiclass.<class>.<original id>`; its blocking class lines carry over the
same way, so a class that cannot compute alone does not compute in a mix. Prestige entry requirements
print (`multiclass.prestige_entry_gate.{met,unmet}`), never block. Class skills and weapon proficiency
were already unions over `class_levels`; F3b made the weapon union decidable by any one granting class
(a class with no answer no longer turns a Fighter's longsword into Unknown).

Class skills for the selected Climb / Intimidate / Swim lines (SD-36 F3b3) come from each class's
CONVERTED record: `pilot_compute::class_skill_sheet_rules` walks the class principal's held set (the
proficiency reader's walk) and collects `Fact::ClassSkill` / `ClassSkillGroup`. Union over classes; a class
the reader cannot answer uses its cited oracle row only if it has one (`UNREAD_RECORD_SELECTED_CLASS_SKILLS`,
the 9 ACG classes whose `ABILITY:Class|AUTOMATIC|<Class>` edge is unresolved; a test retires each row when
the converter closes it); otherwise the lines are refused by name
(`skill.selected_modifier.class_skill_unknown`; no census class since SD-36 F3c3). A class whose
class skills sit on a sub-class line (Psion: its disciplines' `SUBCLASS:` lines carry the base class
skills, `up_classes.lst:221-256`) answers through the converted sub-class choice (SD-36 F3c3): the
converter writes each class's `SUBCLASS:` lines as one choice sibling on the class record
(`<class id>#subclass`, `offers: Rules { pool: subclass }`) whose options are `subclass` rules
carrying the line's `CSKILL` facts and `SUBCLASSLEVEL` grant edges (`sheet_rule/subclass.rs`); the
canonical pick (the first line in oracle order) is seeded through `class_seeds` and walked like any
other member pick. A class whose class skills ARE a choice
(Expert, CRB p.450: any ten) answers from its Path-A canonical picks, seeded through `class_seeds`
(SD-36 F3c2): a seed under a converted chooser that offers `Skills` and grants `ClassSkillChosen(<own id>)`
makes the picked skill a class skill. Before F3b3 a hand-kept 13-class list decided it, and 35 of 52 classes (79 of 156 lines) printed a record-granted class
skill without its +3 (Barbarian Climb/Swim among them).

An ability-category pick (SD-36 F3c4b): a record carrying `CHOOSE:ABILITYSELECTION|<C>|<criteria>`
and `ABILITY:<C>|<nature>|%LIST` applies the picked row, so every oracle row of category `<C>` its
criteria select that no inventory unit stands for (Sorcerer's `CATEGORY:Sorcerer Bloodline` pick rows,
`cr_abilities_class.lst:2435`) converts as a `pool_option` rule granted by `Granter::Choice(<chooser>)`
(`sheet_rule/pool_option.rs`, 274 options over 12 pools). Its `BONUS:VAR` contributions and `ABILITY:`
edges are what switch a bloodline's lines on: a Draconic pick holds the record, its class skill, arcana,
bonus spells and powers at the levels CRB p.75 states (`tests/class_levels/sorcerer_bloodline_pick_holds_its_powers.rs`).

A natural-attack helper (SD-36 F3c5): a `CATEGORY:Internal` row whose `TYPE:` carries `NaturalAttack`
and that no inventory unit stands for (`Bite`, `ce_abilities_race.lst:249`; `Internal` is
`VISIBLE:NO EDITABLE:NO`, `system/gameModes/Pathfinder/miscinfo.lst:303`) converts, when its whole
object (its row, its `.MOD` rows, the size helpers it grants and their templates) carries nothing but
one natural attack's bookkeeping, as `Fact::NaturalAttack(<attack>)` on the rule whose `ABILITY:`
grants it (`sheet_rule/natural_attack.rs`; 770 helper rows, 681 fact grants on 546 rules). No rule is
added. The fact is never a proficiency, so Dragon Disciple's `Internal|Bite` resolves, its closure is
attested and the proficiency reader answers Known(empty). A helper whose object carries anything else
is named (`_defects/natural-attack-helper-carries-more.json`; 0 rows at F3c5) and its references stay
unresolved. A gate that names a helper (`PREABILITY:1,CATEGORY=Internal,Bite`) stays a `MissingRule`
term: a fact is not holdable (6 rows).

A selection pool the oracle fills (SD-36 F4pre, FS-21): the two tokens that hand out picks among a
category's objects convert as a choice on the pick itself (`sheet_rule/pool_link.rs::link_pool_choices`,
one rule, no member edge) -- `BONUS:ABILITYPOOL|<C>|<n>` into a child ability category with a `TYPE:`
filter offers `Rules { pool: <parent>, tags: <TYPE tags> }` (`Shaman ~ Spirit`, `acg_abilities_class.lst:1386`;
1,686 picks), and `BONUS:DOMAIN|NUMBER|<n>` offers `Domains` (the cleric's `ClericDomainCount`,
`cr_classes.lst:55`; 47 lines). The held set holds an option recorded under a choice the character holds
when the choice's option set selects it (`sheet_rule::offer_selects`) and its own gate includes; the
option is the member record itself, which carries its own grants, so a Battle shaman holds Enemies' Bane
from 8th and an Air cleric Electricity Resistance from 6th (`tests/class_levels/domain_and_spirit_picks_hold_their_powers.rs`).

A character's legacy Path-A pick (SD-36 F3c4): `choice:<pool> -> <ns>:<member>` is linked to the
converted option it names by one rule, `sheet_rule::link_path_a_picks` -- the record whose slug is
`<pool>_<member>` and which carries the pool as its own tag, and the option granting it that a choice
the character is offered (`chooser_offered`) grants; failing that (SD-36 F4pre), the rule named
`<member>` or `<pool>_<member>` that a choice the character holds offers (`domain:air` under the
cleric's domain count, `Shaman Spirit ~ Battle` under `Shaman ~ Spirit`). `CharacterFacts::with_linked_picks` records the
link for the sheet (`with_sheet_rules`), the feat-prerequisite facts and the desktop's feat options;
`sheet_rule_package::linked_picks` gives the pilot compute the same links, each marked with whether the
held set holds the option. The class-skill union reads the character's picks
(`class_skill_sheet_rules::class_skill_view_for`: an Aquatic sorcerer's Swim carries its +3). The
Sorcerer module yields to the record for any bloodline it does not model when the option is held
(`class_feature.sorcerer.bloodline.converted_record`), and names a linked option the held set does not
hold (`class_feature.sorcerer.bloodline.converted_option_not_held`: Imperious and Kobold, FS-19). The
SD-32 generic pool-group pass (`push_generic_pool_group_selection_magnitude`) yields for a linked, held
selection: it had printed member values with no level gate (Draconic 5: Breath Weapon DC 14, a 9th-level
power), and the held set prints each member line from the record at the level it states. Measured:
30 of 32 bloodlines Computed single-class at every level
(`artifacts/epic-f/stage-f2-f3/f3c4-bloodline-sweep-after.md`).

Proved by `tests/class_levels/multiclass_totals_match_hand_worked_sheets.rs` (four mixes against hand-worked PF1 values,
`docs/stc/stc-36-consolidation/artifacts/epic-f/stage-f2-f3/f3b-hand-worked.md`), and for
Fighter+Wizard by `tests/class_levels/multiclass_fighter_wizard_chassis_computes.rs` and the `sd24_multiclass_*`
suite. The fractional save rule (+2 per good-save class, floored once) differs from CRB p.30's core rule
(sum of per-class rounded saves) on some mixes; the hand-worked sheet names where.

**Core output types** (`PilotBaseChassisComputation`, `ComputationExplanation`, `ComputationDiagnostic`,
`HeadlessReceiptStatus` and `PilotHeadlessReceipt` are all defined in `class_shared_core.rs` beside
the two entry points that build them):

- `PilotBaseChassisComputation` — the aggregate struct `compute_pilot_base_chassis` returns: `ability_modifiers`, `base_attack_bonus`, `base_saves`, `baseline_melee_attack_bonus`, `baseline_armor_class`, `total_saves`, `selected_skill_modifiers`, `explanations`, `diagnostics`.
- `ComputationExplanation { id, value, detail }` — one machine-checkable record per computed value.
- `ComputationDiagnostic { id, message, claim_blocking }` — see the fail-honest pattern below.
- `HeadlessReceiptStatus` (`Computed` | `Blocked`) and `PilotHeadlessReceipt { case_id, source_package_id, status, computation }` — the receipt `build_pilot_headless_receipt` returns.

`mod.rs`'s own module doc comment is explicit about what the engine as a whole is not: "not a full
rules engine" — it names the specific PF1 mechanics still out of scope (feat/item/condition-based
save modifiers, weapon damage, active Power Attack math, initiative, general skill modifiers beyond
the three selected skills, armor-check penalties beyond the deterministic posture, feat
prerequisites, oracle parity). Several of those gaps are exactly what the later per-domain engines in
the [per-domain engine catalog](#per-domain-engine-catalog) below exist to fill, without editing this
directory.

### 3a. `crates/codex-ingest/src/pcgen_import/formula_interpreter.rs` and `pilot_compute/domain_power.rs` — the formula
interpreter (SD-31 wave 25/25b, a real architecture change, not an extension of the pattern above)

**Superseded as a live-runtime path by the sheet rule (§ below), current as history.** This
subsection and 3b/3c describe SD-31's wave 25-27 formula-interpreter work as it happened, when the
interpreter was still a candidate for a *runtime* consumer inside `pilot_compute`. SD-35's sheet-rule
converter (§"The sheet rule" below) closed that path instead: the interpreter now runs once, at
ingest time, inside the converter, and the live side reads only its already-resolved JSON output.
`formula_interpreter.rs`/`formula_reproduction_harness.rs`/`formula_interpreter_corpus_wide.rs` also
physically moved off the live side in SD-36 Epic A — they live at
`crates/codex-ingest/src/pcgen_import/` today, not under `src/` at all (see
[corpus-ingest.md](./corpus-ingest.md) §"The crate wall"). `pilot_compute/domain_power.rs` is the one
exception that stayed live: it is a narrow, hand-written arithmetic evaluator over a fixed catalog of
five domain-power formulas, not a general PCGen-formula reader, so it carries no live PCGen token
outside its own `#[cfg(test)]` module (which the residue gate's `cfg_test_ranges`/`code_only` masking
does not count — see [Pitfalls](#pitfalls) below).

**Every function cataloged in the table above is a hand-written, bespoke Rust closed-form
expression, independently derived and verified against the corpus per feature.** That was a pinned
rule (`SD-27 decisions.md §24.1`, "No formula interpreter") until `OPERATOR-RULINGS-2026-08-21.md`
§20 overturned it for this package (folded into `docs/stc/stc-31-corpus-closure-grind/decisions.md`
as Decision 20): PCGen's own `BONUS:`/`DEFINE:` LST tokens already encode this arithmetic, and
hand-transcribing it into a bespoke Rust function per feature was the direct cause of this program's
per-unit throughput cost. Two new submodules, both under `src/rules_core/pilot_compute/`, exist as of
wave 25b:

- **`formula_reproduction_harness.rs`** — mechanically enumerates the existing hand-modelled
  functions from source (>=166, a re-derivable floor, not a hand-maintained list) and defines the
  `FormulaEvaluator` trait every interpreter implementation must satisfy. A small set of its
  enumerated cases (21 as of wave 25b) exercise a real evaluator against them for agreement.
- **`formula_interpreter.rs`** (`PcgenFormulaEvaluator`) — a real recursive-descent parser/evaluator
  for the arithmetic grammar PCGen's own `BONUS:`/`DEFINE:` formula segments carry (integer/ability-
  modifier variables, `+ - * /`, `floor`/`ceil`/`abs`/`min`/`max`/`if`/`classlevel`), semantics
  re-derived from the pinned oracle's REAL resolution chain (`BonusObj.java` → `FormulaFactory.java`
  → `JEPFormula.java` → `VariableProcessor.java` → `pcgen/util/PJEP.java extends org.nfunk.jep.JEP`,
  function library `plugin/jepcommands/*Command.java` — see the module's own doc for the full chain
  and wave 25b integration's correction of an earlier version that cited the wrong PCGen subsystem).
- **`domain_power.rs`** — a narrower, independent arithmetic evaluator applied specifically to
  Cleric/Inquisitor domain-power formulas, extending `ground_or_block_cleric_domain_power`/
  `ground_or_block_inquisitor_domain_power`'s prior Good+Healing allowlist to War and Strength (wave
  25 salvage, merged wave 25b).

**What has NOT changed:** the ruling's own condition. *"Every interpreted value must clear
`derived_evaluator_fixture_check` ... An interpreted value with no fixture is not done."* Neither
`formula_interpreter.rs` nor `formula_reproduction_harness.rs` has a production consumer wired as of
wave 25b — both are `pub` infrastructure with zero non-test callers, banking zero corpus units. The
hand-written pattern the table above describes remains the shipping mechanism for every unit
currently `done`; the interpreter is additive capability, not (yet) a replacement for what already
ships. `domain_power.rs` IS wired (Cleric/Inquisitor War/Strength), because its own fixture gate
(`mod fixture_check_tests`, in-module, corpus-byte-transcription-checked) satisfies the ruling's
condition directly.

**Known, disclosed gaps as of wave 25b** (see `OPEN-ISSUES.md` rows 354-357 and the wave 25b receipt
for the full account): `classlevel("X")` does not verify its class-name argument against a bound
class context (silently wrong, not merely incomplete, for a genuinely cross-class formula — a
confirmed real corpus shape, `bestiary_3`'s `classlevel ("Magical Beast")/2-1`); comparisons do not
yet produce a reusable numeric value outside `if()`'s own condition slot, so boolean-to-int coercion
(`"1+(KineticistLVL>=15)"`) and `&&` (Sorcerer bloodline gates) both refuse rather than evaluate; the
`BONUS:<TAG>|<target>|` envelope, PRE-token gating, and `PREVARGTEQ`-embedded repeated-conditional
clauses are a different PCGen subsystem (`BonusObj`/`MultiTagBonusObj`) entirely out of scope.

**Also new in `pilot_compute/mod.rs` as of wave 25b**: a flat-override `race_trait` compute seam
(`explain_rougarou_flat_override_race_trait`, `explain_gillman_flat_override_race_trait`,
`explain_vanara_flat_override_race_trait`) — the first `race_trait` movement in six waves, grounding
a race's flat Speed/Vision/Natural-Weapon override (and, for Gillman/Vanara, the alternate-trait
`PREFACT`-gated replacement of that override) without a new subsystem, following the same
gate-then-explain shape the per-race seam table above already uses.

### 3b. Wave 26 — the interpreter gets its first production consumers, plus grammar widening

Wave 25b built `formula_interpreter.rs` and proved it against 22 hand-modelled functions but wired
zero consumers. Wave 26 plugged it in:

- **`class_feature_grant_consumer.rs`** now resolves a `class_feature` corpus record's `DESC:` `%N`
  placeholder through the interpreter (`resolve_pcgen_var_chain`, a fixed-point pass over the
  record's own same-record `BONUS:VAR` chain, seeded with the character's real class level) where
  the static, book-agnostic `class_feature_descriptions.rs` catalog (desktop app) has no character
  context to resolve it — that catalog was also fixed this wave to refuse serving a description whose
  `%N` it cannot fill, rather than silently dropping the number (a real, disclosed ~2,389-description
  reduction in raw served count, trading a subtly-wrong sentence for none). 12 class_feature records
  fixture-verified this wave; 1 (`core_rulebook:class_feature:rogue_trapfinding`) newly crosses the
  `derived`+`fixture-verified` → `done` bar. **Reachability caveat** (`OPEN-ISSUES.md` row 366): the
  new consumer row this module emits for Trapfinding is itself suppressed by the pre-existing
  `already_computed_slugs` guard (a hand-modelled `class_chassis.rogue.trapfinding` already occupies
  that slug) — the banked unit's `done` status rests on the `derived` wiring class's own bar
  (evaluator-fixture correctness), not on this new row reaching a live sheet. The value shown to the
  player was, and remains, correct via the pre-existing hand-modelled path.
- **`domain_power.rs`** (its own, separate, `i32`-typed evaluator — NOT `formula_interpreter`'s `f64`
  one; unification is an open question, `OPEN-ISSUES.md` row 368) widened Cleric's own domain
  dispatch to read the shared `DOMAIN_POWER_CATALOG` generically (previously Good/Healing-only even
  though War/Strength already existed and were already served to Inquisitor), and added two new
  catalog entries: Destruction ~ Destructive Smite (`max(DomainDestructionLVL/2,1)`) and Glory ~ Touch
  of Glory (bare `DomainGloryLVL`, no `max()` wrap). 0 board units bank from this — confirmed this
  cycle and pre-existing per `OPEN-ISSUES.md` row 360 — because `v06_work_inventory.rs`'s
  `class_feature_owner` cannot attribute ANY `Domain Power ~ X` corpus row to Cleric or Inquisitor at
  all, not even the already-shipped, already-computed Good/Healing powers.
- **`formula_interpreter.rs` grammar widened**: bare/parenthesised comparisons as first-class
  boolean-as-numeric values (`Expr::Cmp`), `&&`-chains of comparisons (`Expr::And`), and
  `skillinfo("TOTALRANK", ...)` (`Expr::SkillInfoTotalRank`) — all three derived from decompiling the
  pinned `org.scijava:jep:2.4.2` dependency jar's bytecode (`Comparative`/`Logical`/
  `SkillInfoCommand`), not guessed. `corpus_shape_coverage`'s refusal count fell from 431/2,671
  (16.1%) to 118/2,671 (4.4%).
- **`bonus_stack_reader.rs`** (new module) reads the real multi-token `PREVARGTEQ`-gated additive-
  stack shape (`witch_ward_bonus` and ~210–222 similar records/target-variable groups) — several
  `BONUS:VAR` tokens sharing one target, each individually gated, summed only over currently-
  qualifying addends per `PlayerCharacter.getTotalBonusTo`/`BonusManager.sumActiveBonusMap`. Zero
  consumers wired yet (out of this wave's scope). The wave-25-dispatch-named
  "`PREVARGTEQ`-embedded-inside-raw-formula-text" shape does not exist in the real corpus — a
  dispatch-premise correction (`OPEN-ISSUES.md` row 364); this module reads the shape that IS real.
- **`race_trait`**: a formula-shaped seam for Undine's 3 alternate racial traits was built this wave
  and its arithmetic/fixtures were independently verified sound by two separate reviews, but the
  accompanying board-credit change (adding `"undine"` to a coarse race-level allowlist) was found, on
  mutation, to award `done` credit to 11 sibling records with no consumer of any kind — marked GAMED
  and **NOT merged** to `tranche/11`. See `OPEN-ISSUES.md` row 365 for the full finding and two
  remediation paths a future wave can take to land the sound parts (the seam and its fixtures)
  without the gaming vector.

**Known interpreter gaps as of wave 26** (supersedes the wave-25b list above where noted):
`classlevel("X")` still does not verify its class-name argument (unchanged — still a hard
precondition on banking anything through it); `classlevel("X","APPLIEDAS=NONEPIC")`'s 2-arg form is a
real corpus shape, unverified, refuses cleanly; `var`/`count`/`mastervar`/`charbonusto`/`cl` (57
refusals) remain unimplemented; comparisons/`&&`/`skillinfo(TOTALRANK)` are no longer gaps (closed
this wave).

### 3c. Wave 27 — the interpreter's second consumer (ability modifiers), and the class-chassis census

Wave 27's dispatch reframed the program's remaining wall as "features for characters that cannot
exist" and asked how many of the 157 not-done `class` units are Monk-shaped — a chassis table
present, only the `table_class_id` dispatch mapping missing. **The census answer, as of wave 27, was
zero**: every class with a real chassis table anywhere in the codebase *at that time* (34 total,
across CRB/APG/ACG/Pathfinder Unchained/Ultimate Combat) was already dispatched. **This count is now
stale and current work has widened it far past 34, corpus-wide, not just within CRB/APG/ACG/Unchained/
UC**: `untabled_base_class_chassis::resolve` and `crb_untabled_class_chassis::resolve`
(`src/rules_core/pilot_compute/untabled_base_class_chassis.rs`, `class_shared_core.rs:3411-3413`) since
gave all 27 "untabled" base classes (20 exotic + 7 CRB NPC/Ex) a real BAB/save chassis, and
`generic_class_chassis::resolve` — dispatched from `compute_class_chassis`
(`class_occult_and_psionic.rs:997`) — independently gives a further 78 conventional PC classes across
its 14 `CLASS_FAMILY_BOOKS` a real chassis too, test-asserted by
`generic_class_records().len() == 78` (`generic_class_chassis.rs`, then named `all_seventy_eight_conventional_classes_resolve`, now `every_conventional_class_in_class_family_books_resolves` at 122 since SD-36 Epic F2a appended CRB/APG,
7/7 passing). **This "31 + 3 + 27 + 78 = 139" arithmetic is wave 27's own count, historical, and is
now known to be wrong as a distinct-class total** — it double-counts classes that appear in more than
one registry (19 of the 78 also appear in the untabled-exotic registry, 3 more in the Ultimate Combat
registry). Do not cite 139, 78, or any other total from this subsection as current — the real,
overlap-corrected corpus-wide count and the full per-family breakdown live in
[status.md](./status.md)'s "Class/level compute coverage — corpus-wide" table, the one place this
repo's class head-counts are maintained; not restated here. The wave-by-wave narrative that used to live in status.md
(including its own former "wave 27" section) was deleted outright by SD-36 Epic B — see `docs/retro/`
for the retired history.

- **`class_feature_grant_consumer.rs`'s `resolve_pcgen_var_chain` now seeds the six ability-modifier
  abbreviations** (STR/DEX/CON/INT/WIS/CHA) before its fixed-point `BONUS:VAR` pass, so a
  `class_feature` `DESC:` formula referencing a bare ability modifier (not just the character's class
  level) can resolve. Two units newly clear the `derived`+`fixture-verified` bar: Ranger ~ Master
  Hunter, Rogue ~ Master Strike — both riding on pre-existing CRB chassis dispatch, not new class
  support. **Reachability caveat, same shape as wave 26's row 366**: `already_computed_slugs`
  suppresses both new rows in production (a pre-existing hand-modelled `value:0` explanation already
  occupies each slug), so neither value newly reaches a live character sheet this wave — confirmed by
  driving `compute_pilot_base_chassis` across 165 synthetic characters and finding zero
  interpreter-resolved lines. `OPEN-ISSUES.md` row 375 names the concrete unblock
  (`pathfinder_unchained::rogue_features::master_strike_dc` already proves the pattern for the
  Unchained Rogue in the same file).
- **The flat-override `race_trait` seam grew to 5 races** (Rougarou, Gillman, Vanara, **Samsaran,
  Nagaji**), each requiring full per-record coverage of the race's reachable `computed` population
  before being added to `FLAT_OVERRIDE_RACE_TRAIT_RACES` — a direct, disclosed response to wave 26's
  Undine GAMED finding (row 365's partial-coverage shape). One real bug was caught and fixed during
  integration: Nagaji's Hypnotic Gaze is an alternate trait that replaces Serpent's Sense
  (`Nagaji_ReplaceSerpentsSense`, already registered in `race_resolver.rs`'s
  `ALTERNATE_TRAIT_REPLACE_FLAGS`), but the merged seam emitted both unconditionally — fixed by
  gating on `replaced_by_alternate_trait`, mirroring `explain_gillman_flat_override_race_trait`/
  `explain_vanara_flat_override_race_trait`. The credit mechanism itself (`is_seamed`, race-level not
  record-level) still banks all 10 Samsaran+Nagaji units regardless of this fix — see `OPEN-ISSUES.md`
  row 365/378/380 for why that coarseness was left as-is rather than patched piecemeal for one race.
- **No change to `formula_interpreter.rs`, `class_tables.rs`, or any `ClassId`-family enum this
  wave.** Both class-scoped lanes (a corpus-wide census, and a CRB-prestige-class architecture
  investigation) were comment-only diffs; zero classes were made buildable.

### 3c. SD-33 — `formula_interpreter_corpus_wide.rs` regenerates its own population census fresh, never from a frozen file

`crates/codex-ingest/src/pcgen_import/formula_interpreter_corpus_wide.rs` is the corpus-wide *coverage*
harness for `formula_interpreter.rs` above (SD-32 Gate 2, `AT-32-G2-004`) — it runs every
formula-bearing F1..F9 corpus unit through the interpreter and reports agreement/refusal, distinct
from `formula_reproduction_harness.rs`'s narrower 22-function proof set. Before SD-33 it sourced its
population from SD-32's own frozen, committed `docs/stc/stc-32-compute-library-and-cause-closure/artifacts/gate-1-shape-closure/ledger.json`
— a snapshot dated 2026-08-14 that had gone stale two ways: the module's own scan logic, unchanged,
produced a different population (11,338 rows) when re-run against that same frozen file than the
file's own committed figure (4,798) recorded, because the code that could walk the full census
landed after the artifact was frozen; and the frozen ledger itself no longer matched the live corpus
(11,652 real F1..F9 units exist today per `scripts/shape_ledger.py --inventory docs/work-inventory.json`).
`fresh_census_rows` fixes both: it regenerates the Gate 1 census **at scan time**, invoking the same
`scripts/shape_ledger.py` Python classifier SD-32 used (never re-implemented in Rust — the PF1e
family-vocabulary regex rules stay single-sourced in Python) via a scratch output path, then reads
the rows back. `AT-33-E3-004` runs the corpus-wide scan with `--corpus-wide --output` pointed at
`docs/stc/stc-33-computed-value-verification/artifacts/epic-3-engine-coverage/formula_interpreter.corpus-wide.json`
— the binary's own default output path is SD-32's closed `gate-2-engines/` evidence file and is
never overwritten; `--output` is always passed explicitly.

### 3d. SD-36 Epic F — class dispatch: the generic gate arm, the prestige rule, the multiclass fold, the proficiency reader

**Where it stands** (`cargo run --locked -j 8 --bin class_census -- --json <path>`, 2026-09-26): 137
distinct class ids; 63 of 63 non-prestige `Computed` at every level of their own sweep; 74 of 74 prestige
ids Blocked alone (the game rule) and 68 of 74 `Computed` in a carrier mix; mix panel 185 of 185. Every
figure is one mechanical rule applied to converted data, never a per-class case. The census itself is
`src/rules_core/class_census.rs` + `src/bin/class_census.rs` (see [testing.md](./testing.md)); its
canonical per-class picks come from one seed table, `class_seeds::canonical_seeds_for`
(`src/rules_core/class_seeds.rs`), which the desktop's `pf1_adapter.rs` and `v06_class_state_dump` import.

**Proficiency reader (F1/F1c).** `CLASS_WEAPON_PROFICIENCIES` (`rules_catalog/crb/weapon_tables.rs`)
keeps its 42 hand-transcribed rows, first precedence. Every other class is answered by
`class_proficiency_sheet_rules::class_weapon_proficiency_view(class, level)` from the converted package:
it seeds that one class, runs the held-set fixpoint, and collects `Fact::Proficiency` grants from the
held rules (`Effect::FactGrant`, and `Effect::GatedFactGrant` when the grant's own gate holds — a gated
AUTO grant is never granted unconditionally). It answers `ProficiencyAnswer::Known` (possibly empty,
with any weapon pick the character's recorded choice decides) only when the class principal's
`closure_complete` attestation holds — every rule its class line reaches converted with zero closure
defects — and `Unknown { reason }` otherwise, never a fabricated set. The reader reproduces 42 of 42
static rows at level 1; of the 95 classes it walks, 92 are Known at every level and 3 prestige classes
stay Unknown by named mechanism (`every_census_class_has_a_known_proficiency_answer`,
`docs/stc/stc-36-consolidation/artifacts/epic-f/reader-remainder.md`). The weapon union over a mix is
decidable by any one granting class.

**One verdict past the class lists.** `character_weapon_proficiency` is what every attack row, the Melee
total and the wear and buy refusal (`character_lacks_proficiency_with`) read. A weapon no class list covers
goes to `held_weapon_grant`, which seeds what the record holds, with the race's traits off
`race_resolver::applied_race_trait_keys`, and reads the grants held. It reads no computation, since the
computation calls it. Two facts the converter declares on the record, never grants, finish it:
`DeityFavoredWeapon` on a deity (read when a held class rule grants `ProfRef::DeityFavoredWeapon`, for the
deity on the `character.deity` row `SavedCharacterStore::load` writes from `bio.json`), and
`WeaponTreatedAsMartial` on a race's familiarity (the class lists decide that weapon again as Martial).
No deity recorded, or none the rules hold, grants nothing: the -4 stands and the row prints why.
A table shield names no weapon proficiency, so its bash is read by `held_shield_proficiency`, the reader the
refusal uses. An attack row reads Dexterity for a weapon that cannot be swung (`attack_ability_modifier_for`).

**Class skills, sub-classes, bloodlines, picks.** Class skills are read from the converted record
(`class_skill_sheet_rules`); a sub-class choice (`SUBCLASS:`), an ability-category pick (a bloodline), a
natural-attack helper, a selection pool the oracle fills, and a character's Path-A pick linked to its
converted option (`sheet_rule::link_path_a_picks`) are each described under "Multiclass base-chassis
dispatch and fold" above.


**Generic gate arm (F2a).** `has_supported_class_chassis` (`class_shared_core.rs`) gained one arm,
`is_supported_generic_class_family_single_class`: a single-class, non-prestige character whose class
`generic_class_chassis::resolve` answers with a converted BAB/base-save row at that level is admitted.
No class is named; the population is whatever `CLASS_FAMILY_BOOKS` holds (F2a appended the CRB and APG,
so the resolver pin `every_conventional_class_in_class_family_books_resolves` measures 122 distinct
slugs, was 78). Census before/after (`cargo run --locked -j 8 --bin class_census -- --json <path>`,
`docs/stc/stc-36-consolidation/artifacts/epic-f/stage-f2-f3/f2a-census-before-after.md`): no existing
id moved; `ids` 135 -> 137 and `computed` 61 -> 63 of 63 non-prestige, the +2 being the APG
Ex-Antipaladin/Ex-Inquisitor records the widened book list brought in.

**Prestige rule (F2b).** A character whose only class is tagged `Prestige`
(`generic_class_chassis::is_prestige`) gets one claim-blocking diagnostic,
`prestige_class.requires_base_class_levels` ("A prestige class cannot be a character's first class. Add
levels in a base class first."), and no chassis number: BAB, saves and HP print `Blocked`. One branch at
the top of `compute_class_chassis`'s single-class section, keyed on the tag. The entry-requirement report
(`class_chassis.prestige_entry_gate.{met,unmet}`) still prints beside it. Census: 74 of 74 prestige ids
Blocked alone.

**Multiclass fold (F3).** `src/rules_core/pilot_compute/multiclass_fold.rs` is one mechanical rule for
every class with a chassis. Gate (`multiclass_member`): a non-prestige class joins a mix when its isolated
single-class input passes `has_supported_class_chassis`; a prestige class joins when its converted record
has a chassis row at that level; the mix needs at least one non-prestige class; each save progression must
come from the CRB table or a converted `ClassChassis::save_shape` of `Good`/`Poor` (base forms `L/2+2`,
`L/3`; prestige forms `(L+1)/2`, `(L+1)/3`). `Degraded`, `Unrecognized` or no record is a named
claim-blocking diagnostic (`multiclass.save_shape.{degraded,unrecognized,unknown}`), never folded in as a
poor save. Fold: BAB is the sum of each class's BAB; saves sum each class's exact rational value and floor
once; HP (`multiclass.hit_points`) takes the maximized die only for the first-listed class's first level,
`die/2+1` elsewhere, plus Con each level, and a class with no hit die makes HP `Unknown`
(`class_chassis.hit_points.unknown`), never 0; skill points (`multiclass.skill_points`) sum ranks x levels
per class, `Unknown` when a record states no ranks. Class-feature lines come from each class's isolated run,
re-scoped `multiclass.<class>.<id>`, and their claim-blocking class-line diagnostics carry over the same
way. Measured: prestige carrier mixes 68 of 74 `Computed` (6 Blocked on `multiclass.save_shape.unrecognized`,
source formulas with a precedence error), mix panel 185 of 185; 187 multiclass negative controls flipped
to status parity with the class alone; sabotage of the carry-over reddens 14 of 187, 0 restored
(`artifacts/epic-f/stage-f2-f3/f3d-sabotage-log.md`).

**F6b hit-die source rule.** `src/rules_core/pilot_compute/hit_die_source.rs`'s `hit_die_source(class_id)`
is the one place a class's hit die comes from: the same source that COMPUTES the class's hit points also
prints the sheet's `Hit die:` line and decides whether the multiclass roster offers the class at all. It
checks two tiers in order — the bespoke class module (`durability::bespoke_hit_die`: the CRB class table,
then APG/ACG/Pathfinder Unchained) first, then the converted class record's `StatBlock "Hit die"` row
(following a `TakenOnClass` edge for the four Unchained records, which state no die of their own).
`None` from both tiers is Unknown, never a fabricated die. This closes FS-24 (0 of 59 roster classes HP
Unknown, was 5) and the sheet-print half of FS-23: the Core Rulebook Monk's oracle class line still
states `HD:10`, but the CRB class table (the source that actually computes Monk's hit points, operator
ruling 2026-07-29) says d8, so the class line prints `Hit die: d8` and Monk 5 computes 38 HP; the
converted package's own `Hit die d10` row is left as an open oracle-data defect (`f6b-receipt.md` §1,
`forward-scope-register.md` FS-23).

**F6b feat skill bonuses, folded from the held feat record.** `src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs`'s
`feat_skill_bonuses(package, rendered lines)` adds a feat's own printed skill-bonus line into a skill's
total when the line targets `Skill`/`SkillGroup`, resolves to a number, and carries no condition, stacking
by bonus type the way the package's `Var` fold already does. Of the 43 feats carrying a skill-bonus rule
(115 rules on 53 feat records across books), **40 of 43** fold into a skill total (Alertness +2
Perception/+2 Sense Motive among them); 2 are situational-only (printed, never added); 1 has no skill line
on the census fixture. A feat's own prerequisite is still the level-up filter's job; the fold only adds
what the printed line already shows (`f6b-receipt.md` §2).

**F6a class facts for the desktop.** `src/rules_core/pilot_compute/class_facts_sheet_rules.rs`'s
`class_facts(class_id, level)` is what `apps/desktop/src-tauri/src/class_facts.rs`'s `list_class_facts`
command serves the sheet, replacing three deleted hand-kept desktop tables
(`MARTIAL_WEAPON_CLASSES`, `CASTER_CLASSES`, `CLASS_SKILLS`). It answers weapon proficiency (**59 of 59**
roster classes at every level), caster level (**59 of 59**; gated per-rule through
`sheet_rule::sibling_line_gate`, the same line-gate `render_sheet` applies before printing a sibling —
closing the merge-readiness B1 bloodrager-at-level-1 defect, which the ungated read had produced) and
class skills (**50 of 59**; the 9 ACG-class remainder is FS-25, an unresolved `Class|<Class>` converter
edge, printed as `Class skills Unknown` with the reason) (`f6a-receipt.md` §1–§4, `merge-readiness-receipt.md` B1).

**F7a: the printed ability score is the engine's effective score.** `character_hub.rs`'s
`effective_ability_scores_dto` (served on `load_saved_character` as `abilityScores` since v0.8 B-2) has
always applied the race's ability adjustment (a Human's +2, folded in at read time; every other race's
adjustment is already baked into the stored score by the create form). The desktop's own
`scoreFromModifier`, which reconstructed the score as `10 + 2 x modifier`, printed every odd score one too
low (Elowen's Con 13 printed 12). F7a deletes that reconstruction and reads the served `abilityScores`
field directly — no engine-side DTO change was needed, only the desktop read (`f7a-receipt.md` §F7-1). The
Weapons tab's "Also proficient with" line was narrowed the same step to weapon records only
(`class_facts_sheet_rules::WeaponRecordNames`): a name prints only when it is the label of a converted
`Weapon`-tagged equipment record carrying a proficiency category; pseudo-weapon grants (Flurry of Blows,
Unarmed Strike, Spells (Ray)/(Touch), Splash Weapon, Grapple, Mind Blade) are dropped, cutting printed
names from 466 to 302 over the 118-row roster wire (`f7a-receipt.md` §F7-2).

**F7c: class-skill lists hold only skill ids; requirement text prints labels; canonical picks carry a
default-pick marker.** `src/rules_core/pilot_compute/class_skill_sheet_rules.rs`'s `class_skill_view_with`
drops any `ClassSkill` grant that names no converted skill record (Samurai's Mount, `samurai_mount`, was
the one roster case) into `ClassSkillView::not_skills` instead of the skills list.
`src/rules_core/level_up_option_filter.rs`'s `skill_label` prints a skill term's converted-record label
(`Knowledge (Nobility) ranks at least 3`) instead of its raw id (`knowledge nobility ranks at least 3`) —
0 of 286 printed prestige-gate requirement lines carry a slug, was 12. A class skill (or family) that
holds only through a Path-A canonical seed — Expert's ten skills, Summoner's Standard class selection,
Psion's Egoist discipline (**3 of 59** roster classes) — is served as `defaultPicks`/`defaultPickGroups`
and prints with the one `class_seeds::DEFAULT_PICK_MARKER` ("default pick") on the Skills panel and the
allocation dialog, never a plain class skill (`f7c-receipt.md` §a–§c).

### 3e. SD-37 — Starfinder 1e: the generic chassis

Starfinder 1e is a second game system on this engine (`src/rules_core/game_system.rs`: `GameSystem::Pathfinder1e` /
`Starfinder1e` / `CyberpunkRed`, wire ids `pathfinder-1e` / `starfinder-1e` / `cyberpunk-red`, `package_roots` giving each system's
`sheet_rules` root (`Option`: `None` for Cyberpunk RED) and `corpus` root; an unknown id is `UnknownGameSystem`, never a default). It has **no per-class, per-race or per-skill
table**. Seven readers in `src/rules_core/pilot_compute/` total every sheet number from the converted package
(`data/starfinder-1e/sheet_rules/<book>/<kind>/<slug>.json`) over one **held set**:

| Reader | Totals | Terms it reads |
|---|---|---|
| `sf_chassis.rs` | BAB, Fort/Ref/Will, Hit Points, Stamina, Resolve, key ability | the class's `BaseAttack`, `BaseSave`, `Hp`, `Stamina` rows; the race's `Hp` row; three SRD system rules (ability modifier into saves, Con into Stamina, ½ level plus key modifier into Resolve) |
| `sf_defense.rs` | EAC, KAC, initiative; the held set itself (`held`, `held_set`) | 10, the worn armour's `Eac`/`Kac` rows, Dex capped by the armour's max Dex, every other held row targeting the total, folded by bonus type |
| `sf_skills.rs` | every skill the package holds | ranks, the skill's key-ability modifier, the +3 trained class-skill bonus, the armour check penalty, held rows, all from the same held set |
| `sf_spells.rs` | spells per day, spells known, save DCs, levels 0-6 | the class's `SpellCell` / `SpellsKnown` rows, bonus spells from the key ability, other held rows; 0-level per day is printed as unlimited, never a number |
| `sf_loadout.rs` | credits spent and remaining, bulk, bulk limits | each item's `Price` and `Bulk` rows times quantity, applied upgrades/fusions/materials, augmentations (0 bulk), Table 11-5 starting credits |
| `sf_abilities.rs` | final ability scores | race and theme adjustments from the held set, point buy, the 5/10/15/20 increases (`increase_term`) |
| `sf_attack.rs` | melee/ranged attack, per-weapon attack and damage | BAB, Str or Dex modifier, proficiency, the package's per-weapon rows; a weapon no row names gets no total and prints its dice |

The held set is the race, the class's first-level `BaseClass` template, the theme and every record they grant, to a
fixpoint, plus the worn armour and the picks; `sf_defense::held` turns a build into it and the `CharacterFacts` the
rows' gates read. `sheet_rule::CharacterFacts::master_vars` carries a master's variables to a companion (a Mechanic's
drone). A term a reader cannot resolve is a named `SfChassisRefusal` (`REFUSED_MULTICLASS_KEY_ABILITY`,
unknown modifier, item with no price, ...), never a 0. Each total is one `sf.*` `ComputationExplanation` row whose
`detail` lists every term added into it (the paper-sheet rule: one number per sheet line, every term that resolves added
in). The desktop assembles these in `apps/desktop/src-tauri/src/sf_adapter.rs` (`build_from_input`), which adds the one join
the readers leave to the caller, the bulk condition's max-Dex cap and -5 Strength/Dexterity check penalty.

What the Starfinder side does not cover is in [status.md](./status.md) §"Starfinder 1e". The Pathfinder census, the
multiclass fold and the class dispatch of §3d are Pathfinder-only.

### 3f. SD-38 — Cyberpunk RED: the `cpr` engine

Cyberpunk RED (`GameSystem::CyberpunkRed`, id `cyberpunk-red`) does **not** run on the sheet-rule evaluator or `pilot_compute/`. It has no
PCGen data, hence no converted package (`GameSystem::sheet_rules_relative` is `None`, and `corpus_loader`'s live sheet-rule lookup answers
`None` for it); its rules live in `src/rules_core/cpr/` and read the hand-transcribed corpus at `data/cyberpunk-red/corpus/` (see
[corpus-ingest.md](./corpus-ingest.md) §"The Cyberpunk RED corpus"). The paper-sheet rule governs: only a value that lands on the sheet as a
number is computed; text rules are printed, and dice stay literal on the sheet. Each computed value is one `cpr.<area>.<field>` explanation row
(`sheet.rs`); no frontend code re-derives one. Table values are read from corpus records, with three exceptions held as code in `netrunning.rs`:
NET Actions per Interface rank (1-3 → 2, 4-6 → 3, 7-9 → 4, 10 → 5, p. 197), a Cyberdeck's own slots (Poor 5, Standard 7, Excellent 9) and the slots a
Program (1) or Black ICE (2) takes. How a loader treats a bad corpus table varies by module: the `ip_cost` loader (`improvement.rs`) refuses a table
that is missing, short, out of order or that disagrees with its own rate, and `reputation.rs`, `critical.rs` and `skills.rs` refuse a record count or
shape they do not expect. Other loaders were not audited for this by the SD-38 claims critic.

| Module | Computes | Refuses |
|---|---|---|
| `stats.rs` | HP, Seriously Wounded threshold, Death Save, Humanity, current EMP, MOVE, LUCK (`cpr.derived.*`) | |
| `skills.rs` | each of the 66 Master Skill List skill bases (STAT + level), the creation points spent and left | an 86-point budget overrun, a (x2) skill priced wrong, a skill above 6 (Edgerunner: below 2), a Basic skill under 2 |
| `armor.rs` | head and body SP (highest source wins, no stacking), the single worst Armor Penalty, REF/DEX/MOVE after it | |
| `critical.rs` | the HP below which each Wound State begins, the Stabilization DVs, Death Save, Base Death Save Penalty from the recorded Critical Injuries | an injury or threshold the corpus does not hold; the same Critical Injury recorded twice (it is rerolled, p. 187) |
| `cyberware.rs` | preset Humanity Loss, option slots used per container, cyberware SP, BODY after Grafted Muscle / Bone Lace / Linear Frames, Kerenzikov Initiative bonus, the therapy cap on Humanity | a piece installed over its container's slots; a rolled loss outside the piece's dice range |
| `roles.rs` | for each of the ten Roles, the values a Role Ability Rank 1-10 puts on the sheet (Charismatic Impact, Combat Awareness, NET Actions, Maker, Medicine, Believability, Backup, Haggle, Vehicle Familiarity, ...) | a rank outside 1-10 |
| `improvement.rs` | the Improvement Point price of a Skill Level (Typical 20 x, Difficult 40 x) or Role Ability Rank (60 x) and the Role switch rule | a skipped Level/Rank, a Level past 10, a switch before Rank 4, a table that disagrees with its own rate |
| `netrunning.rs` | NET Actions per Turn from the Interface rank, a Cyberdeck's slots available and used | a loadout over the deck's slots |
| `reputation.rs` | the Facedown additive term (COOL + Reputation + 1d10, the die printed, never rolled), the replace-only-if-higher Reputation rule | a Reputation Level outside 1-10 |
| `kit.rs` | the Streetrat/Edgerunner starting kit lines and cash, the Complete Package budget (2,550eb plus 800eb of Fashion), each purchase's price | a purchase over the budget |

`input.rs` holds the player's choices and their text grammars (`CprCharacterInput`: the ten STATs; `CprSheetChoices`, `CprLifepath`,
`CprRoleChoices`, `CprKit`, all five defined in `input.rs`; the store saves each to its own text file, see [persistence.md](./persistence.md)). `sheet.rs`'s `compose_sheet(catalogs, input, choices)` assembles one sheet through the modules
in the order their values feed each other (cyberware, then Humanity and EMP, armour, the Derived STATs and wound thresholds, skills, Role
Ability and the Cyberdeck block, Reputation, then the ledger boxes), and refuses the whole sheet if any choice is one the book refuses; no partial
sheet is returned. `store.rs` is the saved-character store ([persistence.md](./persistence.md)). Play-time state is not simulated: current HP and
LUCK, ablation, the Wound State and its penalties, skill checks, NET-run play and in-play dice are written in by the player, and the sheet prints
their rules.

What the Cyberpunk side does not cover is in [status.md](./status.md) §"Cyberpunk RED". The Pathfinder census, the multiclass fold and the
class dispatch of §3d are Pathfinder-only.

### 3g. STC-47 — what the PCGen import package changed in the PF engine

STC-47 compared imported characters with PCGen's own sheet, row by row, and fixed the engine where the two
differed. The import side is in [pcg-import.md](./pcg-import.md). These are the engine mechanisms it left.

**Weapon lines: one line per held copy.** `weapon_copy_line` (`damage_total.rs`) names a line `<slug>` for a
kind's first held copy and `<slug>.<n>` for the n-th further copy. `weapon_copy_lines` and the attack rows
count copies in the same order: in hand, then carried, then granted, then Unarmed, each in saved order. So a
Weapons row and its attack rows share one line id. Each line has the
parts `combat.weapon_category.<line>`, `combat.weapon_crit_multiplier.<line>` and
`combat.weapon_base_damage.<line>` (`weapon_base_damage_row`: the die as printed, value 0).
`baseline_attack_rows` (`pilot_compute_corpus.rs`) writes the sheet's melee and ranged lines. Each is base
attack + Strength (melee) or Dexterity (ranged) + size + what worn items state on every attack, with no weapon
term. Each further attack of the full attack, at most four in all, is a
`combat.baseline_<kind>_iterative_attack.<n>` row (n from 2), 5 lower each time. `carried_weapon_combat_rows`
writes a carried weapon's lines as if it were wielded in the main hand. It takes only the weapons in hand, so a
carried or stowed item is never worn on these lines. A carried copy's line comes after its kind's copies in
hand.

**One load for the whole sheet.** `encumbrance::SheetLoad` is a thread-local hold. `SheetLoad::hold(level)`
sets the load, and dropping it restores the load held before. `encumbrance::sheet_load()` reads it.
`carried_load` (`pilot_compute_corpus.rs`) returns the held load when there is one. Otherwise it weighs the
load as the corpus receipt does: each copy one bundle at Medium size, because no equipment-sets file reaches
the engine. Three callers hold a load:

- The sheet (`load_saved_character_and_weapon_copies_at_root`, `character_hub.rs`) holds the load `sheet_weighing` gives: sizes,
  pieces, stated weights, containers and created items.
- `compute_pilot_with_corpus` holds `carried_load` around the headless chassis, so both twins read one load.
- Recompute (`recomputeCharacter.rs`) holds `sheet_load_at_root`, so its Armor Class is the sheet's.

The skills, max Dexterity, Armor Class and the class armour gate read that one load while it is held. Known
limit: the mutation commands (`mutate_saved_character_gated_at_root`, `pf1_adapter.rs`: level-up, a feat, skill
ranks) and the create, clone and import responses hold nothing, so the snapshot they return weighs by
`carried_load`'s own fallback; a character near a load limit can show an Armor Class from the other load until
the sheet is reloaded. Open, STC-48 packet R11 (STC-47 tail review T-1).

**The class armour gate.** The headless combat rows (`combat.rs`) count as encumbered when the held load is
not Light, and none held reads as Light. They pass this to `worn_defense` (`class_shared_core.rs`), which feeds
`class_armor_class_bonuses`. `worn_defense` reads a worn armour's weight from its proficiency tag
(`ArmorProf<weight>`) first, and from its weight tag only when there is none. A record that states neither
`Armor` nor `Shield` is read through its resolved record, then its base item. Mithral armour (a modifier on the
copy, or in the record's own modifiers) is one category lighter.

**Casting blocks and spell-use rows.** `explain_casting_blocks` (`spellcasting.rs`) writes one casting block per
held casting class. A block holds the class level, the caster level, concentration (caster level + casting
modifier), a save DC per spell level it casts (10 + spell level + modifier), and the per-day and known rows a
class table holds that the class's own code did not write. A row the class code already wrote under the same
`casting_key` is kept as it is. No block is written for a class level above 20. A class that a held record
grants casting levels in (`granted_casting_levels`, `class_casting_tables.rs`: a creature's race, an archetype's
template) gets a block too, at the granted level. After the blocks, `spell_use::explain_spell_uses` writes one
set of rows per held spell use under `spell_use.<kind>.<source>.<spell level>.<spell>.<field>`, where `<kind>`
is `class`, `race` or `item`. The rows hold its caster level, its DC when the spell allows a save, and its uses
with their time unit. A row already written is not written twice.

**Same-name lookup order for feats.** `SheetRulePackage::find` (`sheet_rule.rs`) picks among the books that
carry a slug in this order:

1. `core_rulebook` first.
2. For a feat, the newest printing by `book_source_date` (the `BOOK_SOURCE_DATES` table); equal dates go to the
   first book id. A first book with no date (a variant line) keeps the first book.
3. Every other kind takes the lexicographically first book id.

`feat_prereqs::feat_rule_index` stores, under both a feat's slug and its label, the printing `find` resolves.
So the prerequisite gate reads the same printing as the sheet and the catalog. Known limit: the index takes
the first entry under a folded key (`or_insert_with`), so a label can claim a key before another record's slug
does. That case is open and goes to STC-48 (`decisions.md §7.14`).

**Converter spell lines.** When a record's first line is a spell line, the converter (`convert.rs`, the
principal/sibling split) keeps the record (an item, a class feature, a racial trait) as the principal. The spell
stays on its own `#spell<n>_<spell>` line under the spell's name. An item's principal is held for anyone who
wears it. Any other record keeps the gate the folded line gave it.

**Monster races.** The held set holds a race with no race record through its creature record
(`<book>:monster:<race>`, `held_set_skipping` in `sheet_rule.rs`), so what that record grants is held for every reader.
A Monster-tagged class is held only where `generic_class_chassis::resolve_monster` gives the race a row for it.
Otherwise `monster_class_not_granted` refuses it with the claim-blocking
`class_chassis.monster_class_not_granted`, whether it is the only class (`class_occult_and_psionic.rs`) or part
of a mix (`multiclass_fold.rs`). A creature's size is the size a held template sets, else its race row's
(`creature_race::character_size`). Its other movement modes are `creature_speed_rows`. A creature's record
declares its racial hit dice as levels of a Monster-typed class (`RACIAL_HIT_DICE_FACT`, `RacialHitDice`), and
such a class can declare a creature kit that adds levels to them, such as a dragon's age kit
(`CREATURE_KIT_LEVELS_FACT`, `CreatureKitLevels`).

### 4. `src/rules_core/pilot_compute_corpus.rs` — the corpus-aware wrapping seam

`compute_pilot_with_corpus(input: &CharacterInput, corpus: &SourcePackageContent) ->
CorpusPilotReceipt` in `src/rules_core/pilot_compute_corpus.rs` wraps `compute_pilot_base_chassis`
with corpus-derived contributions **without modifying `src/rules_core/pilot_compute/mod.rs` itself** — the module doc
comment states this explicitly as a design constraint, so that every caller of the unwrapped chassis
function keeps working unchanged. `CorpusPilotReceipt { base: PilotBaseChassisComputation,
corpus_derived: CorpusDerivedSection }` is the result: `base` is the unchanged chassis computation,
`corpus_derived` adds two things the chassis alone cannot prove:

- `school_coverage: BTreeMap<Pf1SchoolId, SchoolCoverage>` — every entry in `input.chosen.spells_selected` that resolves against the corpus (via `spell_resolver::spell_id_resolve`) grouped by PF1 spell school, each carrying a `TableCellRef` when the corpus record can be pinned to a canonical Paizo table cell.
- `equipped_items: Vec<ResolvedEquipment>` — every equipment selection that resolves against the corpus (via `equipment_resolver::equipment_id_resolve`), carrying the resolved record's name/key and an (as of this module) `DerivedEquipmentStats::default()` placeholder — populating real per-item stats is explicitly out of scope here and is what `src/rules_core/equipment_effects.rs` (see the [per-domain engine catalog](#per-domain-engine-catalog) below) exists to do instead.

Resolution here is deliberately generic: it reads a resolved corpus record's own `school`/category
field rather than dispatching through per-school or per-category code, per the module's doc comment.
`TableCellRef { rule_set, table, row_key, column_key }` is the shared "this claim is anchored to a
specific Paizo source-book table cell, not just a corpus record's existence" proof type — it recurs
across `src/rules_core/pilot_compute_corpus.rs` and `src/rules_core/equipment_effects.rs`. (The
retired support-state matrix's `grounding_ref` field used the same pattern, SD-36 D3.)

### 5. `src/rules_core/contract.rs` — the boundary contract and the only sanctioned exit surface

`src/rules_core/contract.rs` is the GUI-facing boundary: everything the desktop app is allowed to
render comes through this module's types, never by reaching into `src/rules_core/pilot_compute/mod.rs` or any
per-domain engine directly. Its own header doc comment names it the contract's "code-level home."

- `CharacterInputPermutation` (`BrandNew` | `MidBuild` | `Multiclass`) and `classify_character_input(input: &CharacterInput) -> CharacterInputPermutation` classify an input into one of three canonical shapes the contract documents: multiclass takes precedence over mid-build, mid-build over brand-new (see the function body for the exact precedence and thresholds).
- `PilotReceipt` is the full GUI-facing receipt. It does not duplicate `PilotBaseChassisComputation`/`CorpusPilotReceipt` — it composes with them: `chassis` is the unchanged chassis computation, `corpus_derived` is the unchanged corpus-derived section, and `diagnostics` hoists the chassis's diagnostics to the receipt's top level. On top of that it adds the real per-domain engine outputs: `skills: SkillTotals`, `spellbook: SpellbookCoverage`, `feats: Vec<ResolvedFeat>`, `equipment_effects: EquipmentEffects`, `weapon_damage: Vec<WeaponDamageBreakdown>`.
- `to_pilot_receipt(receipt: &CorpusPilotReceipt, input: &CharacterInput, corpus: &SourcePackageContent) -> PilotReceipt` is the function that actually builds a `PilotReceipt`: it resolves `input.chosen.selected_feats` against `rules_catalog::crb::feats::feat_tables()` (an unmatched feat string is silently skipped, never fabricated into a category), filters `equipment_selections` to `ActiveState::EquippedActive` before computing equipment effects, and reuses that same filtered `equipped` slice and its `EquipmentEffects` result when calling `damage_total::resolve_weapon_damage_breakdown` rather than recomputing either.
- `compute_level_up_preview(character: &CharacterInput, from_level: u8, to_level: u8) -> LevelUpPlan` is a thin pass-through to `level_up::compute_level_up_grants`. It is deliberately **not** a `PilotReceipt` field — the doc comment explains that Level-Up models a level *transition* (needs two extra parameters no other `PilotReceipt` consumer has), not a current-state snapshot, so it stays a standalone function alongside `PilotReceipt` instead of contaminating it.
- `PrintedSheetCell { cell_id, source_field, value: PrintedSheetCellValue }` and `printed_sheet_cell_map(receipt: &PilotReceipt) -> Vec<PrintedSheetCell>` are the literal cells a printed PF1 character sheet renders. `PrintedSheetCellValue` is either `Number(i16)` or `Blocked` — never a third "unknown" state, and never a fabricated number standing in for a blocked one. Every cell's `source_field` names the exact `PilotReceipt` field path it renders, for auditability. Not every `PilotReceipt` field becomes a cell: `printed_sheet_cell_map`'s own doc comment records, field by field, why `spells_prepared`/`spells_known`/`school_specialization` and `EquipmentEffects.spell_failure_chance` stay reachable only via `receipt.*` directly rather than being flattened into cells that don't fit `Number(i16) | Blocked` cleanly; `PilotReceipt.weapon_damage`'s own field doc comment records the same reasoning for why the full `WeaponDamageBreakdown` structures are never flattened into cells either.

## The sheet rule — the sixth layer, and the one the corpus now enters through

*New 2026-09-15 (SD-35 closure).* The five layers above are the hand-transcribed chassis spine.
Alongside them sits the surface that carries the **whole** corpus — all 49,450 units — into the
engine: `src/rules_core/sheet_rule.rs` (`pub mod sheet_rule;`, `src/rules_core/mod.rs:49`).

**The rule it implements.** Codex is a paper character-sheet generator. A rule is *done* when it
renders as a line a player could write on a sheet: **one final number**, **dice in final form**,
or **the rule's own words**. There is no third state, and there is no simulation: a term the
character does not settle stays as words. That is the shape of `SheetLineValue`, verbatim from
the code:

```rust
pub enum SheetLineValue {
    /// One final number.
    Resolved(i32),
    /// Dice in final form: `"1d8+2"`.
    Dice(String),
    /// The rule's words; nothing to compute, or a term the character does not settle yet.
    Words,
}
```

**The data it reads.** `data/sheet_rules/` — our own schema, written once at ingest by
`crates/codex-ingest/src/bin/sheet_rule_convert.rs` (see [corpus-ingest.md](./corpus-ingest.md) and
[overview.md](./overview.md) §"The converter/live boundary"). **Nothing in `src/rules_core/`
reads a PCGen token**; the engine's input is JSON in our shape. `corpus_loader::load_sheet_rules`
builds a `SheetRulePackage` from `<book>/<kind>/**/*.json` plus the per-variable contribution
tables under `_vars/`; `corpus_loader::live_sheet_rules()` is the process-wide `OnceLock` handle
the live paths use.

**The types.** `SheetRule` is one record in our schema — `value: SheetValue`, `also:
Vec<(ValueRole, SheetValue)>` for the second and third numbers on one line (uses, CL, DC),
`prose: Vec<ProseSegment>` (the rule's words with typed slots), `applies: Applies` (may *this*
character hold it: class+level, race, feat, choice, facts), `target: Option<BonusTarget>` (which
sheet total the value feeds), and `bonus_type: Option<BonusType>` with a `StackMode` for the
cross-rule fold. `Rat` is the exact rational used so a fractional progression never rounds twice.

**The entry point.** `sheet_rule::render_sheet(package, seed, facts) -> Vec<SheetLine>`
(`src/rules_core/sheet_rule.rs:1957`) resolves the held set to a fixpoint and renders each held
rule. A `SheetLine` carries `printed: String` — the value **as the player writes it** (`"+2"`,
`"15"`, `"1d8+2"`, `""` for words) — so no consumer re-derives a number to display it.

**Where it meets the spine.** `PilotReceipt`-side computation carries the result:
`sheet_lines: Vec<sheet_rule::SheetLine>` on the computation result, a field of
`PilotBaseChassisComputation` (`src/rules_core/pilot_compute/class_shared_core.rs:33`, moved there
by the Epic C1 split — the field and the `render_sheet` call that fills it both used to sit directly
in `pilot_compute/mod.rs`), filled by `render_sheet` inside `class_shared_core.rs`'s own
`compute_pilot_base_chassis` body (`class_shared_core.rs:46-50`). The desktop shell maps it to
`SheetLineDto` (`apps/desktop/src-tauri/src/character_hub.rs:634`) with `form` ∈ `number | dice |
words` — see [desktop-app.md](./desktop-app.md).

**Catalog rendering without a character.** `src/rules_core/sheet_rule_catalog.rs` renders the
same records for pickers and reference lists, where no character exists to settle a slot:
`catalog_prose`, `catalog_description`, `catalog_field_summary`, and
`prose_has_a_slot_no_character_settles` — the last is the explicit test for "this line cannot be
a number here", which is why a catalog entry shows words rather than a fabricated value.

## The corpus loaders: `source_content`, `settled_corpus`, `corpus_loader`, `race_resolver`

These four modules are `rules_core`'s own side of the converter/live boundary
([overview.md](./overview.md) §"The converter/live boundary"): they read data the converter already
produced, never a PCGen token, and every one of them treats a whole book directory going missing as
a **named, loud** fact rather than a silent empty result.

### `src/rules_core/source_content.rs` — the canonical envelope and `SourceRef`

This is the type home the ingest pipeline (now `crates/codex-ingest/src/pcgen_import/`) builds into
and every book-agnostic resolver reads back out of. Full stage-by-stage derivation lives in
[corpus-ingest.md](./corpus-ingest.md) §"Stage 6"; the two facts a `rules_core` contributor needs
directly:

- **`SourceRef { source_path: String, line: u32 }`** — the provenance anchor every record and
  diagnostic carries. `source_path` is a `String`, not a `PathBuf`, deliberately: records built by
  `rules_core`'s own live loaders (`corpus_loader`, `race_resolver`) cite a JSON file's repo-relative
  path, not an LST line, so the field is a general "where this came from" string rather than a
  filesystem-typed value. `line == 0` is the canonical placeholder for a container-level diagnostic
  with no specific line (see `IRDiagnostic::to_canonical`'s doc comment, cited in
  [corpus-ingest.md](./corpus-ingest.md)).
- **`SourcePackageContent<'a> { package_id, source_ref, records, diagnostics }`** — the corpus-rooted
  aggregate every resolver (`equipment_id_resolve`, `spell_id_resolve`, `load_sheet_rules`) is handed.
  `records_by_kind` returns a deterministically ordered (sorted by `(lst_file, line)`, ties broken by
  insertion order) filtered `Vec` — this ordering, not filesystem read order, is what makes a
  duplicate-key resolution deterministic across two checkouts of the same corpus.

### `src/rules_core/settled_corpus.rs` — the per-book settled bundle

The live loaders below do not re-derive a corpus record's meaning from its raw JSON `data` object at
run time any more (SD-35 `AT-35-E6-003-RULED` cycles 13-15, `decisions.md` §11/§19 — "no PCGen in
live code"). Instead, `crates/codex-ingest/src/bin/gen_settled_corpus.rs` converts each record **once, at authoring
time**, into a typed settled record (`CorpusEquipmentRecord`, `CorpusRaceRecord`,
`CorpusRaceTraitRecord`) and writes the whole book's bundle to
`data/corpus/<book>/_settled/<kind>.json` — a file sitting *beside* the kind directories
(`equipment/`, `race/`, `race_trait/`), not inside one, so no existing corpus walk needed a new skip
rule to avoid it. `settled_bundle_path(book_dir, kind)` and `bundle_key(kind_dir, record_path)` (the
`/`-joined, platform-independent key every bundle indexes by) are the two functions
`corpus_loader.rs`/`race_resolver.rs` call to read a bundle back with serde.

**Staleness is loud, not silent.** `gen_settled_corpus --check` regenerates every bundle in memory
and byte-compares, the same contract `sheet_rule_convert --check` uses; a corpus record present on
disk with no matching bundle entry is a named loader diagnostic, not a record that quietly vanishes.

### `src/rules_core/corpus_loader.rs` and `src/rules_core/race_resolver.rs` — the loud missing-book diagnostics

Both modules load every given book's corpus directory (`BookCorpusRoot { book_id, dir }`, a shared
input type `race_resolver` reuses rather than re-declaring) and both distinguish **two different
kinds of absence**, because conflating them once shipped a real defect: a packaged build whose
resolved corpus root had no bundled `data/corpus` at all produced "No race could be read from the
corpus" with nothing in the diagnostics naming why.

| Case | What it means | What happens |
|---|---|---|
| A whole book directory (`root.dir`) does not exist | A packaged build's resolved root has no bundled `data/corpus`, or a book was removed/renamed | **Loud**: a diagnostic naming the exact missing path is pushed (`"book directory not found: {}"`), and the loop `continue`s to the next book — one missing book never aborts the others |
| A present book simply has no `equipment/`/`race/`/`race_trait/` subdirectory | Legitimate — books are wired in incrementally, and not every book carries every content family (APG and Inner Sea Races, for example, legitimately have only one of `race`/`race_trait`) | **Silent**: `continue`s with no diagnostic — this is not an error |

`corpus_loader::load_equipment_corpus` and `race_resolver::load_race_corpus` both implement this
same two-way split (`corpus_loader.rs`'s comment cites `race_resolver`'s identical guard as its own
precedent, and vice versa — the two modules were built to mirror each other's shape exactly, per
`race_resolver.rs`'s own module doc comment). A settled-bundle read failure gets the same loud
treatment: `settled_corpus::read_equipment_bundle` returning `Err` pushes a diagnostic naming the
bundle path and the error, and that book contributes nothing rather than degrading to a
partially-populated result.

`race_resolver.rs` additionally resolves PF1's alternate-racial-trait swap rule declaratively (a
standard trait applies **iff** no selected alternate trait has set its `suppressed_by_flag` —
`decisions.md §26`), classifying every corpus trait into one of four roles
(`TraitRole::Default`/`Alternate`/`FlagGranted`/`Unclassified`, in strict precedence order) without
interpreting any `BONUS:` formula itself — it hands resolved traits' raw tokens/bonus chains back for
downstream hand-modelled functions to read, exactly as a raw-LST-parsed record would have been read
before the settled-bundle cutover. `ResolvedTraits.unmatched_selections` (a saved character's trait
selection that matched nothing) and `.inert_flags` (an alternate's swap target missing from the
loaded books) are two more named "this input is not what we expected" surfaces, distinct from a
missing book directory, that a caller can render as a real diagnostic instead of a silent drop.

## The fail-honest pattern

This is the single most important convention for anyone touching the engine, and it holds at every
layer described above, not just inside `src/rules_core/pilot_compute/mod.rs`.

**The rule**: every computed value carries an explanation record proving how it was derived; every
diagnostic carries a `claim_blocking: bool`; a computation is blocked if and only if at least one
claim-blocking diagnostic exists in its diagnostic list. The engine never fabricates a value it
cannot prove — it either computes the value for real (with an explanation record) or it withholds it
and returns an explicit blocked posture, never a zero or a guess presented as data.

**Where to see the mechanism directly**:

- `PilotBaseChassisComputation`'s numeric fields (`base_attack_bonus`, `base_saves`, `total_saves`, `baseline_melee_attack_bonus`, `baseline_armor_class`, `selected_skill_modifiers`) are computed to their real value on the supported path, or explicitly zeroed while a claim-blocking diagnostic is pushed on the unsupported path. `compute_total_saves` (`src/rules_core/pilot_compute/mod.rs`) is a clean, short example: if `!has_supported_class_chassis(input)`, it pushes `defense.total_save.unsupported` with `claim_blocking: true` and returns `BaseSaves::default()` — it does not attempt a partial computation.
- `build_pilot_headless_receipt` derives `HeadlessReceiptStatus` purely from whether `computation.diagnostics.iter().any(|d| d.claim_blocking)` — this is the status-derivation logic in one line, and it is the canonical place to see "blocked iff any claim-blocking diagnostic exists" implemented.
- `src/rules_core/contract.rs`'s `printed_sheet_cell_map` reads the same pattern one layer up: it checks specific diagnostic ids (`CLASS_CHASSIS_UNSUPPORTED_DIAGNOSTIC_ID`, `TOTAL_SAVE_UNSUPPORTED_DIAGNOSTIC_ID`, `COMBAT_BASELINE_UNSUPPORTED_DIAGNOSTIC_ID`, via the local `diagnostic_blocking` helper) to decide, cell by cell, whether to render `PrintedSheetCellValue::Blocked` instead of the chassis's zeroed number. The module doc comment is explicit that these diagnostic ids are additive/OR'd per cell, not a single blanket check — a fully-supported chassis can still have its combat-baseline cells blocked by a more specific posture failure, and vice versa.
- Not every diagnostic is claim-blocking. `src/rules_core/skill_allocation.rs`'s cross-class max-rank-cap diagnostic (`CROSS_CLASS_MAX_RANK_EXCEEDED_ID`) is always `claim_blocking: false`, because the corresponding `SkillTotal.ranks` already carries the real, legal, capped number — the diagnostic is informational, not a block. This is the pattern's other half: a diagnostic without `claim_blocking: true` is a note, not a withheld claim.
- Absence is a third, distinct state from both "computed" and "blocked": `printed_sheet_cell_map`'s doc comment spells out that a `sheet.skill.*` cell renders `Blocked` when `input.chosen.skill_allocations` never named that skill at all — `allocate_skill_ranks` only produces an entry for skills the player actually submitted, so `Blocked` there means "no computed value exists," not "a diagnostic gated this."

**Primary-failure-owner classification** (`src/rules_core/pilot_failure.rs`):
`FailureClassifier::primary_owner(&self) -> PrimaryOwner` maps a `PilotHeadlessReceipt`'s `status`
onto one of five required owners (`ModelFlaw`, `ImporterFlaw`, `EngineFlaw`, `OracleGap`, `UiGap`).
The module's own doc comment is candid about the current classifier's narrowness: `Computed` maps to
`OracleGap` (real outputs exist but no old-vs-new comparison evidence has been claimed yet) and
`Blocked` maps to `EngineFlaw` (the engine failed to compute the required outputs). The three other
owners exist in the vocabulary but are not yet reachable from the current receipt surface — the doc
comment states future work can classify them "as the receipt surface grows to carry importer, model,
and UI signals."

**View-model projection** (`src/rules_core/pilot_view_model.rs`): `PilotViewModel::from_receipt(receipt:
&PilotHeadlessReceipt) -> Self` is the adapter that turns a `PilotHeadlessReceipt` into a
UI-consumer surface. It preserves the same discipline one layer further out: `snapshot:
Option<PilotSnapshot>` is `Some` only when `status == HeadlessReceiptStatus::Computed`; on
`Blocked`, `snapshot` is `None` and the caller has only `explanations`, `diagnostics`, and the
classified `primary_owner` to work with — there is no code path that produces a `PilotSnapshot` from
a blocked receipt.

## Per-domain engine catalog

Each of the following operates independently of `src/rules_core/pilot_compute/mod.rs`'s internals; they are called
either directly by `contract.rs::to_pilot_receipt` or by each other, and none of them edits
`src/rules_core/pilot_compute/mod.rs`.

**`src/rules_core/spellbook.rs`** (Epic 2) — `compute_spellbook_coverage(input, corpus) -> SpellbookCoverage`.
Fills a gap `src/rules_core/pilot_compute_corpus.rs`'s own doc comment names explicitly: the corpus-aware seam
proves spell *reachability* only (a spell resolves against the corpus), never slot math,
prepared/known posture, or spell save DCs. `src/rules_core/spellbook.rs` computes those, dispatching per PF1 spell
school through nine submodules under `src/rules_core/spellbook/` — `src/rules_core/spellbook/abjuration.rs`,
`src/rules_core/spellbook/conjuration.rs`, `src/rules_core/spellbook/divination.rs`, `src/rules_core/spellbook/enchantment.rs`, `src/rules_core/spellbook/evocation.rs`, `src/rules_core/spellbook/illusion.rs`, `src/rules_core/spellbook/necromancy.rs`,
`src/rules_core/spellbook/transmutation.rs`, `src/rules_core/spellbook/universal.rs` — one per PF1 strict spell school, all nine landed.
`SpellbookCoverage` carries `slots_total`/`slots_used` (`BTreeMap<u8, u8>` keyed by spell level)
and `spell_save_dc` (`BTreeMap<String, u8>` keyed by class id) among other fields;
`contract.rs::printed_sheet_cell_map` emits one dynamic sheet cell per present key in each of those
three maps rather than a fixed cell set, so a non-caster naturally produces zero spellbook cells.

**`src/rules_core/skill_allocation.rs`** (Epic 4) — `allocate_skill_ranks(input: &CharacterInput) -> SkillTotals`.
Computes, for each skill the player actually allocated ranks to, whether it is a class skill,
applies the PF1 cross-class half-cap (`ceil((character level + 1) / 2)`) when it is not, and records
untrained-use modifiers (`SkillTotals.untrained_use`) for allocated-but-zero-rank skills. It
deliberately does not enumerate the full skill universe — a skill with no allocation entry at all
has no entry in `totals`, matching the fail-honest "absence, not fabrication" discipline above.

**`src/rules_core/feat_prereqs.rs`** (Epic 3) — `evaluate_feat_prerequisites(feat: &FeatKey) ->
PrerequisiteEvaluation` and `compute_feat_effects(feat: &FeatKey) -> FeatEffects`, dispatching by
`FeatCategory` across four submodules under `src/rules_core/feat_prereqs/`: `src/rules_core/feat_prereqs/general.rs`,
`src/rules_core/feat_prereqs/combat.rs`, `src/rules_core/feat_prereqs/item_creation.rs`, `src/rules_core/feat_prereqs/metamagic.rs` — one per category in
`rules_catalog::crb::feats::feat_tables()` (185 CRB feat records: 50 General, 110 Combat, 8
ItemCreation, 17 Metamagic), all four categories landed. `FeatCategory` also carries `Teamwork`
and `Panache`, which only APG/ACG records use; those two dispatch arms have no landed
evaluation path (every submodule above evaluates against the CRB catalog, which by construction
holds no record of either) and say so rather than reporting a real APG/ACG feat as unrecognized.
The book-spanning catalog the desktop Feat picker serves is
`rules_catalog::feats_all::all_feat_tables()` (23 books joined, 1578 hand-authored entries plus
per-book corpus-gap rows — not just CRB/APG/ACG) — see
[rules-data-tables.md](./rules-data-tables.md) §"Book layout inside the catalog and the package"'s cross-book tables.
Ingesting those records does **not** ground their
mechanical effects: `src/rules_core/feat_effects.rs` still grounds computed effects for a small
subset of CRB feats only.

**`src/rules_core/body_slots.rs`** — which body slot an equipment record occupies, whether the worn set conflicts, and whether the record takes a `+N` enhancement (`slot_of`, `worn_slot`, `slot_conflict`, `enhanceable`), and which slots a copy may sit in (`slot_kinds_allowed`: its own slot; a wielded copy any hand; a slotless copy none — the gear screen's menu, its drag and the move command all ask it, and the per-character slot override lifts it). The record's `Slot:` line wins, then barding and ammunition (no slot), then a slot tag, then the tag-to-slot table in `data/equipment_types.json` under `slots` (written by `gen_equipment_types` from the pinned oracle's slot list), so a table change is one data row.

**`src/rules_core/feat_budget.rs`** — how many feats a Pathfinder 1e character may hold, pool by pool, and which pool each held feat is charged to (`feat_budget`, `FeatBudget::pools`, `over_by`, `refusal`, `explanation_rows`; `level_grants_feat` and `levels_granting_a_feat` for the odd-level `level` pool). The pools come from the rules the character holds, never a per-class table: every held rule whose `target` is `Pool(<feat pool>)` adds its evaluated value, and a class feature with no `Pool` target whose offer hands out feats is a pool sized by its offer's count (a Swashbuckler's `swashbuckler_bonus_feats`, E1.6); a line the converter repeats counts once. The Custom tab's `feat_budget` grants add one more pool, `custom` (`CUSTOM_POOL`, `FeatBudget::with_custom_grants`), which fills after every other pool and names each grant as a source; with no grant there is no such pool.

**`src/rules_core/equipment_effects.rs`** (Epic 5) + submodules + `src/rules_core/equipment_resolver.rs` + `src/rules_core/spell_resolver.rs` —
`compute_equipment_effects(equipped: &[EquipmentSelection], corpus) -> EquipmentEffects` dispatches
across category submodules under `src/rules_core/equipment_effects/`: `src/rules_core/equipment_effects/arms_armor.rs`
(AC/max-dex/spell-failure — the fields `EquipmentStatEffect` is shaped to carry; a worn armor's or shield's own
applied modifiers then lessen its armor check penalty, raise its max Dexterity and lower its spell failure from each
modifier record's stated effect — masterwork or a `+N` by 1, mithral by 3 / +2 / −10%, the largest of each kind only,
in `apply_attached_armor_qualities`),
`src/rules_core/equipment_effects/general.rs` (per-item skill-check circumstance bonuses, via
`ResolvedEquipmentEffect::skill_bonus`), `src/rules_core/equipment_effects/magic_items.rs` (per-item ability-score enhancement
bonuses, via `ResolvedEquipmentEffect::ability_bonus`), `src/rules_core/equipment_effects/equipmods.rs` (per-item weapon
to-hit/damage enhancement bonuses, via `ResolvedEquipmentEffect::weapon_enhancement_bonus`) — the original four Epic 5
categories — plus, added SD-31 wave 18 (operator ruling 2026-08-19, intelligent-item subsystem
in scope): `src/rules_core/equipment_effects/intelligent_item.rs` (a selection-scoped
Intelligence/Wisdom/Charisma/Ego/alignment contribution, via `ResolvedEquipmentEffect::intelligent_item`
— reads the CRB/Mythic Adventures `Intelligent Item ~ ...` `BONUS:VAR` chains directly; the Base
record's own `BaseCostTracker`-formula Ego contribution is honestly skipped, not fabricated; the
`Intelligent Item ~ Power/Purpose` families' own headline mechanics remain unresolved). A scoped
`WeaponEnhancementBonus::natural_attack_only` field (equipmods.rs) marks the Amulet of Mighty Fists
family's bonus as natural-attack-only; **both** live consumers — `damage_total::
resolve_weapon_enhancement_modifier` (the top-level-selection `weapon_enhancement_bonus` path) and
`equipment_effects::resolve_weapon_to_hit_bonus` (the `applied_modifiers`-attachment path the
shipped desktop app's `attach_equipment_modifier_at_root` actually uses) — check
`equipment_effects::is_natural_attack_weapon` on the specific weapon being resolved before applying
it (`OPEN-ISSUES.md` rows 309/318 — the first consumer was fixed in wave 17/18, the second leaked
until wave 18's own integration cycle closed it). Corpus identity resolution for both equipment and
spells is centralized, not duplicated per engine: `equipment_resolver::equipment_id_resolve` and
`spell_resolver::spell_id_resolve` are the sole lookup functions every corpus-aware engine
(`src/rules_core/pilot_compute_corpus.rs`, `src/rules_core/equipment_effects.rs`,
`src/rules_core/spellbook.rs`, `src/rules_core/damage_total.rs`) calls to turn a chosen
`item_id`/`spell_id` into a real corpus record plus an optional `TableCellRef`.

**SD-33 widened equipment bonus-shape coverage further, and fixed two real defects, both TDD
RED→GREEN and both re-derived against real corpus records rather than assumed:**

- **`equipmods.rs`'s `WeaponEnhancementBonus` was carrying only one `bonus: i16` field for both
  to-hit and damage**, sufficient while every observed record's chain applied the same magnitude to
  both — until `ultimate_equipment:equipment:heavy_hammer` surfaced a record with two *separately*
  scoped `BONUS:WEAPON` chains (one `TOHIT`-only, one `DAMAGE`-only, different magnitudes).
  `apply_eqmod_weapon_enhancement_bonus` (`compute_equipmods_effect`'s consumer) summed only the
  first chain it found. Fixed by splitting the struct into independent `tohit_bonus: Option<i16>` /
  `damage_bonus: Option<i16>` fields and summing each chain into its own field — a corpus-wide
  re-scan confirmed `heavy_hammer` is the only affected record.
- **`arms_armor.rs`'s `apply_eqmod_armor_class_bonus` and `general.rs`'s `apply_eqmod_var_bonus`**
  resolve a base equipment record's own `EQMOD:`-referenced modifier record's *separate* `BONUS:`
  chain and sum it into the base item's AC/VAR bonus — closing a gap where an item's `EQMOD:`
  reference (e.g. a material or enhancement modifier attached via `EQMOD:`, not `.MOD`) carried its
  own mechanical bonus that `compute_arms_armor_effect`/`compute_var_effect` never resolved at all.
- **`equipment_resolver::equipment_id_resolve` (via `corpus_loader.rs`'s `equipment_key_token`)**
  previously fell back to matching on a record's `.name` — not `.key` — whenever `raw_tokens`
  carried no literal `KEY:` entry (a keyless LST line whose identity is its own first-column name).
  `.name` diverges from the real identity whenever the record also carries an `OUTPUTNAME:` token,
  which ingestion substitutes into `name` for display (e.g. `Companion Stone (Diplomacy)`'s real key
  vs. its `[NAME]`-unsubstituted `name: "Companion Stone of [NAME]"`) — silently breaking resolution
  for every OUTPUTNAME-bearing, KEY-less record (12 of `ultimate_psionics`'s own equipment records,
  plus the templated-variant shape `Psychoactive Skin (Defender)`/`(Hero)`). Fixed: a synthetic
  `KEY` token is appended from the record's own resolved key when none exists among `raw_tokens`,
  so resolution never falls through to the display name.
- **Two previously-unresolved `BONUS:` qualifier shapes now have real resolvers**:
  `BONUS:EQMWEAPON|DAMAGESIZE|<n>` (`damage_total.rs`, ~line 226 — a weapon-die-size step carried by
  an `EQMOD:`-referenced modifier, e.g. Core Rulebook `cr_equipmods.lst`'s
  `BONUS:EQMWEAPON|DAMAGESIZE|1`) and `BONUS:EQM|WEIGHTDIV|<n>` (`equipment_effects.rs`, ~line 616 —
  a weight-divisor chain, e.g. Advanced Race Guide's Darkleaf Cloth,
  `arg_equipmods.lst`'s `BONUS:EQM|WEIGHTDIV|2`). Both were confirmed unhandled by grep
  (`grep -rn "DAMAGESIZE\|WEIGHTDIV" src/rules_core/`) before being wired.

Together with the pre-existing category set, the engine's equipment-bonus-shape coverage now spans
`VAR` / `COMBAT` (AC) / `WEAPON` / `WEAPONPROF` / `STAT` / `SAVE` / `SITUATION` / `SKILL` /
natural-attack-scoped / special-material / `EQM*`-qualified modifier chains.

The intelligent-item resolver's own DTO shape has a real desktop-facing surface —
`apps/desktop/src-tauri/src/intelligent_item_catalog.rs` (SD-31 wave 18) serves 152 intelligent-item
component records (98 core_rulebook + 71 mythic_adventures, minus 17 `VISIBLE:NO` trigger rows)
grouped by family, each mechanic transcribed with a friendly label/formula/translated prerequisite —
see [desktop-app.md](./desktop-app.md). The two surfaces are independent: the catalog reads raw
corpus equipmods directly (a static component reference), not `compute_equipment_effects`'s
resolved output (a specific character's equipped item); reconciling them into one
per-character "equipped intelligent item" view is a named, un-staffed follow-on
(`OPEN-ISSUES.md` row 318's `next_lever`, `progress.md` `SD31-W18-INTEGRATE-001`).

**`src/rules_core/damage_total.rs`** (Epic 6) — a single flat file (no per-category subdirectory), because per its
own doc comment the full damage-modifier picture is one sequential computation rather than a
per-category dispatch: `resolve_base_damage_dice`, `resolve_str_damage_modifier` (full STR mod
one-handed, 1.5x two-handed, 0.5x off-hand, read from the corpus's real `WIELD:` token),
`resolve_weapon_enhancement_modifier`, `resolve_feat_damage_effect` (bounded to feats whose `BONUS:`
token is a directly-usable constant, e.g. Weapon Specialization — explicitly excludes
PCGen-formula-over-BAB feats like Power Attack), `resolve_critical_threat_range`,
`resolve_critical_multiplier`, composed by the entry point `resolve_weapon_damage_breakdown(input,
corpus, equipment_effects, str_modifier) -> Vec<WeaponDamageBreakdown>`. One `WeaponDamageBreakdown`
per equipped item identified as a weapon; a non-weapon equipped item is silently absent from the
`Vec`, never represented with `None` fields. That entry point is unchanged since SD-41; the desktop's load
response and the print call the additive **`resolve_weapon_damage_breakdown_with_carried(character, corpus,
equipment_effects, str_modifier, quantities, sizes)`**, which returns the in-hand rows, then one row per carried
(`SelectedInactive`) weapon (`in_hand: false`), then an Unarmed strike row built from the corpus record
`item:unarmed_strike` (`unarmed: true`, `nonlethal` unless the character has Improved Unarmed Strike; a monk rolls its level's die,
anyone else 1d3 Medium or one die step down when Small). Each row also carries `uses_ammunition`, `ammunition_family` and `ammunition_carried` (the
piece count of the carried ammunition stacks that match the weapon's family). The matching attack rows come from
`pilot_compute::unarmed_strike_combat_rows` and `pilot_compute_corpus::carried_weapon_combat_rows` (each carried
weapon taken as wielded in the main hand). `weapon_damage_for_size` moves a weapon die one size step (Small and
Large only).

**Skill-total helpers in `src/rules_core/pilot_compute_corpus.rs`** — `size_skill_modifier` (Stealth's size
modifier, and half of it on Fly), `skill_focus_bonus` (+3, +6 from 10 ranks, on the skill Skill Focus names, read
through the shared feat seam `FeatDerivedPillarContributions::skill_focus_bonus` so both compute paths agree) and `weapon_size_attack_penalty` (an
inappropriately sized weapon's −2 per size step on attack; a copy with no size is Medium).

**`src/rules_core/containers.rs`** (SD-41) — `container_loads(set, held, corpus, created, weighed, quantities,
item_sizes) -> Vec<ContainerLoad>`: for each container copy in an equipment set, the weight of what is inside it,
summed recursively over `Inside` locations (a pouch in a backpack adds to both), against its settled
`container_capacity` (`Pounds`, `Unlimited`, `Unstated`); `over` is set only for a stated pound capacity and is
a warning, never a block. Each copy weighs what `encumbrance::compute_encumbrance` weighs it: both sums share
`encumbrance::copy_bundles` (pieces over the record's `base_quantity`), `modifier_weight_divisor` (e.g. mithral)
and `copy_size_multipliers`, so a container load and the carried total cannot disagree. `compute_encumbrance`
itself takes the created items (`extra: &[WeighedCopy]`) and the piece `quantities`;
`compute_encumbrance_sized` also takes the copies' sizes and the contents weight factors.
`contents_weight_factors(set, held, corpus)` gives each copy below 1 the product of its enclosing containers'
`CorpusEquipmentRecord::contents_weight_factor` (the settled `contents_weight_pct` over 100, from PCGen's
`CONTAINS:*N` / `N%`), so what sits in a Bag of Holding or a Handy Haversack (or a Backpack inside one) adds
nothing to the carried total, while `container_loads` still counts it against the bag's capacity. A Create
item container is 1.

**`src/rules_core/level_up.rs`** (Epic 7) + 11 per-class submodules — `compute_level_up_grants(character:
&CharacterInput, from_level: u8, to_level: u8) -> LevelUpPlan`, with one submodule per core class
under `src/rules_core/level_up/`: `src/rules_core/level_up/barbarian.rs`, `src/rules_core/level_up/bard.rs`, `src/rules_core/level_up/cleric.rs`, `src/rules_core/level_up/druid.rs`, `src/rules_core/level_up/fighter.rs`,
`src/rules_core/level_up/monk.rs`, `src/rules_core/level_up/paladin.rs`, `src/rules_core/level_up/ranger.rs`, `src/rules_core/level_up/rogue.rs`, `src/rules_core/level_up/sorcerer.rs`, `src/rules_core/level_up/wizard.rs` — all 11 landed,
closing Epic 7. `LevelUpPlan`'s `automatic_features` field composes read-only with two
already-grounded sources rather than re-deriving them:
`rules_catalog::crb::class_tables::class_tables()` for class-generic BAB/save progression, and
`pilot_compute::compute_pilot_base_chassis`'s own per-class `explanations` for class-specific
pillars (e.g. Barbarian Rage, Uncanny Dodge). This is a read-only composition, not a second copy of
chassis logic. Note a live dispatch limitation surfaced by SD-25's adapter work: `compute_level_up_grants` reads a single implied class off `character.chosen.class_levels` and returns an honestly-empty `LevelUpPlan::default()` for any multiclass mix (it has no per-class-delta parameter). The desktop hub-of-hubs `RuleSystemAdapter::level_up` (see [desktop-app.md](./desktop-app.md) §"Rule-system adapter seam") deliberately takes an explicit `&[ClassLevelDelta]` slice so a multiclass level-up is *expressible* at that seam; widening the free function itself to honor that shape is still open.

**`src/rules_core/encounters.rs`** (SD-22 DM-toolkit) — `Encounter::new(party: &[CharacterSnapshot], monsters:
&[MonsterRef]) -> EncounterResult`, an associated function on the unit struct `Encounter` (named
`new` to match the criterion's literal signature, not because it constructs `Self`). Computes PF1
encounter difficulty (`Difficulty::Easy/Medium/Hard/Deadly`) from the Core Rulebook's Encounter
Design / CR Equivalencies / Experience Point Awards tables, grounded against the public PRD mirror
per the module's own doc comment; an empty `monsters` slice is a direct-rule `Easy`, not derived
from an undefined EL-vs-APL comparison.

**`src/rules_core/party_cr.rs`** (SD-22 DM-toolkit) — `party_challenge_rating(party: &[CharacterSnapshot]) -> f32`
computes Average Party Level per the Core Rulebook's "Step 1 — Determine APL" rule (sum levels /
party size, rounded, then ±1 for parties of 6+ or 3-or-fewer). Returns `f32` to match the
criterion's literal signature even though the rule always yields a whole number.

## Relationship to the data layer and tests

Most engines above read static rule tables rather than embedding rule data inline (`skill_allocation.rs`
is a documented exception — its own module doc comment explains that the table store carries no
class-skill-list table yet, so its bounded Fighter class-skill set is a cited inline constant instead);
the tables are rows in the data package `data/rules_tables/`, read through `src/rules_core/rules_catalog/` (`crb/`, `apg/`, `acg/`, `beastiary1/` and the narrow-book directories — one
directory per sourcebook), each exposing a table accessor engines reference directly — typically a
`pub fn <name>_tables() -> &'static [...]` (`rules_catalog::crb::feats::feat_tables()`), but not
uniformly: `rules_catalog::crb::class_tables::class_tables()` returns an owned `Vec`, and
`rules_catalog::crb::spell_list::SPELL_LIST` is a package-backed `Table`, not a function. A table that cannot be loaded stops the caller with the package error.
See [rules-data-tables.md](./rules-data-tables.md) for how those tables are structured and
sourced. The convention every per-domain engine's doc comment converges on independently — noted
explicitly in `src/rules_core/feat_prereqs.rs`, `src/rules_core/spellbook.rs`, and `src/rules_core/level_up.rs` — is a direct, fully-qualified
`use` of the specific table item, never a generic `RulesTables` indirection type (which does not
exist in this repo; several module doc comments note that the doctrine docs' illustrative signatures
assumed one and that this repo's real modules deliberately dropped it).

Tests for this spine live in the repo-root `tests/` directory (integration tests against the public
API, not `#[cfg(test)]` unit tests inside `rules_core`). Representative files actually opened for
this document:

- `tests/character_records/pilot_ability_modifiers_and_base_chassis.rs` — proves `compute_pilot_base_chassis` against the deterministic GE-06 Human Fighter level-1 fixture (`tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt`), asserting ability modifiers and base chassis values only.
- `crates/codex-ingest/tests/fighter_level1_printed_sheet_end_to_end.rs` — the Epic 8 integration-closure test (lives in `codex-ingest`, not the root crate's `tests/`, because building its fixture corpus needs the real converter): runs the full boundary-contract pipeline (`classify_character_input` → `compute_pilot_with_corpus` → `to_pilot_receipt` → `printed_sheet_cell_map`) against a fixture and asserts every defined sheet cell is a real, non-`Blocked` number matching a golden `expected_output`.
- `tests/class_level_progression_2_to_10/barbarian_level6.rs` (representative of ~400 per-class/per-level widening tests; one module of the single `class_level_progression_2_to_10` binary since SD-35 `AT-35-E1-003` — run it with `cargo test --test class_level_progression_2_to_10 barbarian_level6::`) — chassis assertions only; the matrix-row assertion this file used to pair them with was stripped when the support-state matrix was retired (SD-36 D3).

See [testing.md](./testing.md) for the full test-organization convention.

## Where to start if you're changing X

| If you're changing... | Start here |
|---|---|
| A new class's level-1 chassis or an existing class's level ceiling | The class's own submodule under `src/rules_core/pilot_compute/` (e.g. `class_fighter.rs`, `class_cleric.rs` — `grep -rn 'fn supported_<class>_level' src/rules_core/pilot_compute/` if unsure which file); find `supported_<class>_level` and `explain_<class>_level1_chassis` (or equivalent), add the gate condition and explanation records following the existing pattern, then check `has_supported_class_chassis` in `class_shared_core.rs` grew a matching arm too |
| A new race's trait recognition | `src/rules_core/pilot_compute/race_seams.rs`: the `explain_<race>_race_seam` function family |
| Spell slot/prepared/known math for a school | `src/rules_core/spellbook.rs` + the specific `spellbook/<school>.rs` submodule |
| Skill rank totals, cross-class penalties, untrained use | `src/rules_core/skill_allocation.rs` |
| Feat prerequisites or feat-granted effects | `src/rules_core/feat_prereqs.rs` + the category submodule under `feat_prereqs/` matching the feat's `FeatCategory`; a computed feat *effect* (not just prerequisites) goes in `src/rules_core/feat_effects.rs` |
| Equipment-derived AC/skill/ability/weapon bonuses | `src/rules_core/equipment_effects.rs` + the category submodule under `equipment_effects/` |
| Weapon damage rolls (base dice, STR, enhancement, feats, crits) | `src/rules_core/damage_total.rs` |
| A race's swim, fly or climb speed | `src/rules_core/race_record.rs` (`DeclaredMoveModes`: `swim_ft`, `fly_ft`, `climb_ft`, settled from the race trait's `MOVE:` data); the desktop turns them into `speed.swim` / `speed.fly` / `speed.climb` rows (`character_hub.rs::push_swim_and_fly_rows`) |
| What a container holds, or how a stack of pieces weighs | `src/rules_core/containers.rs` + `src/rules_core/encumbrance.rs` (`copy_bundles`); where a copy is lives in `src/saved_character/equipment_sets.rs` (see [persistence.md](./persistence.md)) |
| What grants happen on level-up for a class | `src/rules_core/level_up.rs` + the per-class submodule under `level_up/` |
| Encounter difficulty or party CR | `src/rules_core/encounters.rs` / `src/rules_core/party_cr.rs` |
| What the GUI is allowed to render, or a new sheet cell | `src/rules_core/contract.rs`: `PilotReceipt`, `to_pilot_receipt`, `printed_sheet_cell_map` |
| Corpus resolution for a chosen item/spell id | `src/rules_core/equipment_resolver.rs` / `src/rules_core/spell_resolver.rs` |
| A whole book's worth of corpus content, or why a book reads empty | `src/rules_core/corpus_loader.rs` / `src/rules_core/race_resolver.rs` (§"The corpus loaders" above) — check the diagnostics before assuming a resolver bug |
| An animal companion's or familiar's computed stat block (AC, HP, saves, attacks — the PLAYER-side pet, ground live) | `src/rules_core/pilot_compute/companion.rs` (`ground_*_companion_stat_block`) + `src/rules_core/pilot_compute/companion_base_stat_table.rs`; natural armor is one of the bonuses these compute — `grep -rli 'natural.armor' src/rules_core/pilot_compute/*.rs` finds every contributor |
| A monster catalog stat block (Bestiary 1 and other book-side monsters, served READ-ONLY, never computed) | `src/rules_core/rules_catalog/beastiary1/` (46 hand-modelled) and `src/rules_core/rules_catalog/monster_chassis.rs` (the chassis rows, `MONSTER_BOOKS` registry) via `apps/desktop/src-tauri/src/monster_catalog.rs` — see [rules-data-tables.md](./rules-data-tables.md) §"Bestiary 1 is served by two tables, deliberately." **AC, HP and saves are deliberately not served here**: they are not corpus tokens (PCGen computes them at runtime from `MONSTERCLASS:`/ability scores, not a literal row), and an empty AC column would be exactly the placeholder `docs/governance/no-stub-mvp-doctrine.md` forbids — see `monster_catalog.rs`'s own module doc for the full reasoning. Two same-named `struct MonsterStatBlock` types exist (`beastiary1/mod.rs` and `monster_chassis.rs`) — they are not the same type. |
| Whether something should count as claim-blocked | Re-read "The fail-honest pattern" above before writing a diagnostic |

## How to add X: three worked examples

### Add a class feature (gate-then-explain)

1. Find the class's submodule under `src/rules_core/pilot_compute/` — `grep -rln 'fn explain_<class>' src/rules_core/pilot_compute/` if the class already has any grounded content, otherwise pick the submodule the class's *family* lives in (barbarian-shaped classes are in `class_barbarian.rs`, spontaneous-caster-shaped classes near `class_sorcerer_wizard.rs`, etc. — see the [pilot_compute/ submodule map](#3-src_rules_corepilot_compute---the-deterministic-chassis-engine) above; when genuinely unsure, `class_shared_core.rs`'s `has_supported_class_chassis` names every class with any supported chassis today).
2. Write (or extend) `supported_<class>_level(input: &CharacterInput) -> Option<u8>` — the gate. It returns the class's own level from `input.chosen.class_levels` only when that class/level combination is inside the range this function proves, `None` otherwise.
3. Write `explain_<class>_level<N>_<feature>(input, out: &mut PilotBaseChassisComputation)` (or extend the class's existing per-level explainer) following an existing sibling's shape exactly: on the gated path, push a real `ComputationExplanation` with a stable `id` naming the feature (e.g. `"class_feature.rogue.trapfinding"`); on the ungated path, push a `ComputationDiagnostic { claim_blocking: true, .. }` naming exactly what is still unsupported — never a partial or fabricated value.
4. Wire the new function into `compute_pilot_base_chassis`'s call sequence (`class_shared_core.rs`) in the same relative position as its sibling per-class calls.
5. If this is the class's *first* grounded chassis content, add its predicate to `has_supported_class_chassis` (`class_shared_core.rs`) — skipping this step is the most common way a class's receipt stays `Blocked` despite real, correct explanation records (see §3's own note on this).
6. Write the test first (TDD is non-negotiable, `AGENTS.md` rule 1): a `tests/sd<NN>_<class>_<feature>.rs` integration test, or a widening row in the `class_level_progression_2_to_10` binary (`tests/class_level_progression_2_to_10/<class>_level<N>.rs`) if this is a per-level-ceiling widening — see [testing.md](./testing.md).

### Add a feat effect

1. `src/rules_core/feat_prereqs.rs` + its category submodule (`feat_prereqs/general.rs`, `combat.rs`, `item_creation.rs`, or `metamagic.rs`, matching the feat's `FeatCategory` in `rules_catalog::crb::feats::feat_tables()`) is where *prerequisite evaluation* lives — start here only if the feat isn't reachable at all yet.
2. A feat's computed **mechanical effect** (not just whether it's legal to take) is a distinct, smaller surface: `src/rules_core/feat_effects.rs`, which grounds a bounded subset of CRB feats today. Add the feat's effect function there, following an existing entry's shape — it composes with `damage_total.rs`/`equipment_effects.rs` rather than duplicating either.
3. A feat a class grants *automatically* (never appears in `selected_feats` because the player never picks it) is a third, separate case: `src/rules_core/pilot_compute/feat_pillars.rs`'s `class_granted_feats`.
4. Prove it with a fixture-backed test under `tests/`, following the fail-honest pattern: an untriggered feat's absence is `None`/no explanation, never a zeroed placeholder.

### Add a race seam

1. `src/rules_core/pilot_compute/race_seams.rs` is the one file — every core race's `explain_<race>_race_seam` function, the flat-override race-trait seams (`explain_<race>_flat_override_race_trait`), and the formula-shaped ones (`explain_undine_formula_race_trait`) all live here.
2. Decide the shape first, because it determines which existing sibling to copy: a flat, level-independent numeric override (Speed/Vision/a natural weapon) is the flat-override shape; a value that depends on evaluating a real corpus formula is the formula shape (`domain_power.rs`-style narrow evaluator, not the general interpreter — see §3a); anything else is the plain `explain_<race>_race_seam` shape.
3. If the race trait is genuinely a corpus-wide, book-agnostic seam (not one of the 7 CRB races' hand-modelled functions), check `race_ids_with_a_magnitude_consumer` first — a race only belongs on that list once it has a *real* magnitude consumer, not just a registration (SD-31 wave 26's Undine finding, cited in §3b above, is the cautionary tale: a coarse race-level allowlist entry awarded credit to 11 records with no consumer at all).
4. Wire it through `race_resolver::load_race_corpus`/`RaceCorpus::resolve` if the seam needs to read the corpus's own alternate-trait swap graph (§"The corpus loaders" above) rather than a hand-authored constant.
5. Test both directions: the trait applies under its base race, and resolves to `None`/absent under every other race — mirroring `rules-data-tables.md`'s guard-then-dispatch acceptance-test convention.

## How to extend

- **A new per-domain engine** (a whole new mechanical surface, not a widening of an existing one): give it its own flat file under `src/rules_core/` (mirroring `damage_total.rs`'s "one sequential computation, no subdirectory" shape) or its own subdirectory with category submodules (mirroring `equipment_effects/`, `feat_prereqs/`, `level_up/`, `spellbook/`) if the domain naturally splits by category. Wire it into `contract.rs::to_pilot_receipt` as a new `PilotReceipt` field, following the fail-honest pattern from the first line of code. Add it to the [per-domain engine catalog](#per-domain-engine-catalog) and the "Where to start" table above in the same PR.
- **A new pilot_compute/ submodule**: only split `pilot_compute/` further when a submodule has grown large enough to be its own review unit — follow the Epic C1 shape exactly (`use super::*;` at the top, re-exported via `mod.rs`'s blanket `pub use`), and update this doc's submodule map and Pitfalls note if the split changes which file a commonly-searched function lives in.
- **A new claim-blocking diagnostic**: re-read "The fail-honest pattern" first. Every diagnostic needs a stable `id`, a human-readable `message` naming exactly what's missing, and an honest `claim_blocking` value — `true` only when no real value exists yet, `false` when a real (possibly capped/adjusted) value was already computed and the diagnostic is informational.
- **A new sheet-rule consumer**: never write a second formula evaluator against `data/sheet_rules/` — `sheet_rule::render_sheet` is the one entry point, and a new consumer reads its `Vec<SheetLine>` output, not the underlying `SheetRule` records directly, unless it's `sheet_rule_catalog.rs`'s catalog-rendering (no-character) case.

## Pitfalls

- **A `pilot_compute/` submodule's filename does not reliably predict its content.** The Epic C1
  split moved code by rough file-position windows from the original ~88,800-line monolith, not by
  rewritten semantics. `compute_class_chassis` lives in `class_occult_and_psionic.rs`;
  `compute_total_saves` lives in `feat_pillar_and_pool_aggregation.rs`; `class_dispatch.rs`,
  `skills_and_saves.rs`, `spellcasting.rs`, and `pool_groups.rs` are almost entirely `#[cfg(test)]`
  regression suites for logic that lives elsewhere. Grep for the function, don't guess from the
  filename.
- **Adding chassis dispatch for a class without adding it to `has_supported_class_chassis`
  (`class_shared_core.rs`) is a real, recurring defect class, not a hypothetical one.** SD-31 wave 20
  (Ultimate Combat's three classes) and SD-34 wave 33 (27 untabled classes) both shipped correct,
  dispatching chassis code whose receipts still never reached `Computed`, because `compute_total_saves`,
  `compute_combat_baseline`, and `compute_selected_skill_modifiers` each check this shared gate
  independently of `compute_class_chassis` itself.
- **A `#[cfg(test)]` region does not trip the PCGen residue gate, and new production code must not
  rely on that to justify a shortcut.** `scripts/pcgen_residue_gate.py`'s `cfg_test_ranges`/`code_only`
  masking excludes comments and test-only code from the live-hit count (operator rulings B14/B15) —
  this is why `pilot_compute/domain_power.rs` can carry a literal `"PREVARLT:..."` string in its own
  test module while the gate still reports `live_hits=0`. That masking exists to avoid false
  positives on legitimate test fixtures, not to create a loophole for a live formula reader; the
  correct home for anything that genuinely needs to parse a PCGen token is
  `crates/codex-ingest/src/pcgen_import/`, never `src/rules_core/`.
- **A missing book directory and a present book with no content subdirectory are different facts,
  and conflating them has shipped a real defect before** ("No race could be read from the corpus,"
  with nothing in the diagnostics naming why — the incident `corpus_loader.rs`/`race_resolver.rs`'s
  own comments cite directly). Always check for the loud, named `"book directory not found: {}"`
  diagnostic before assuming a resolver bug; a silent zero-record book is expected when the book
  legitimately doesn't carry that content family yet.
- **`compute_level_up_grants` (`level_up.rs`) silently returns an honestly-empty `LevelUpPlan::default()`
  for any multiclass mix** — it has no per-class-delta parameter. This is a documented, not a hidden,
  gap (the desktop's `RuleSystemAdapter::level_up` seam is built to eventually take
  `&[ClassLevelDelta]`), but a caller that doesn't know this will silently get "no grants" for a
  multiclass character rather than an error.
- **The formula-interpreter subsections (§3a-3c) describe SD-31 history, not the current live
  path.** The interpreter now runs once at ingest inside the converter
  (`crates/codex-ingest/src/pcgen_import/`); the live side reads only its resolved
  `data/sheet_rules/` output through `sheet_rule::render_sheet`. Do not add a new runtime call into
  `formula_interpreter.rs` from `src/rules_core/` — it would both violate the crate wall (`codex`
  cannot depend on `codex-ingest` in its normal dependency graph) and duplicate work the sheet-rule
  converter already does once, correctly, at authoring time.

