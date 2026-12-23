//! `Pf1Adapter` — the Pathfinder 1e rule-system's adapter implementation
//! (SD-25 Epic 3 "Hub of Hubs" refactor, Criterion 3.2).
//!
//! Extracted out of `character_hub.rs`, which previously carried this
//! module's mutation logic inline alongside its Tauri command wrappers and
//! wire DTOs. `character_hub.rs` keeps its `#[tauri::command]` surface and
//! DTOs (they are also depended on by `characterHub::appendToCharacter` /
//! `characterHub::reSaveCharacter`, outside this criterion's file-touch
//! grant) and now calls into the functions this module owns; this module
//! owns the actual PF1 rules-application logic: composing a fresh
//! `CharacterInput` from a create-character request, applying one bounded
//! mutation (level up / add equipment / add spell) to an already-saved
//! character's `CharacterInput`, and the shared
//! load -> mutate -> recompute -> re-save -> return-envelope tail every
//! mutation op shares.
//!
//! `Pf1Adapter` (the zero-sized struct below) is the type this criterion's
//! own doc (`cycles/3_2.md`) names as the destination for
//! `impl RuleSystemAdapter for Pf1Adapter`. Criterion 3.1's
//! `RuleSystemAdapter` trait (`rule_system_adapter.rs`) had not landed on
//! `tranche/5-3` as of this cycle's own dispatch (parallel: yes, isolation:
//! worktree — a sibling cycle, not a prerequisite this cycle blocks on per
//! `cycles/3_2.md`'s own "Gated on: E2 complete" line) — `Pf1Adapter::level_up`
//! was written first as a real, wired, tested inherent method under the
//! trait surface's method name, ready to receive the `impl` once 3.1
//! landed. 3.1 landed mid-cycle (a later rebase during this cycle's own
//! push picked it up); the `impl RuleSystemAdapter for Pf1Adapter` block
//! below was then added in the same cycle rather than deferred, using
//! `compute_level_up_grants_for_class` (this cycle's own register-A2 fix,
//! `src/rules_core/level_up.rs`) as `level_up`'s real per-delta dispatch —
//! the fix and its production call site land together, not in two
//! separate cycles.
//!
//! ## Carry-forward register A5 (operator-confirmed, `decisions.md §11`)
//!
//! `mutate_saved_character_at_root` below now advances `envelope.revision_id`
//! on every successful call (via `next_mutation_revision_id`), not just
//! `saved_at`. Before this cycle, only `characterHub::reSaveCharacter`'s own
//! bespoke `next_revision_id` advanced the counter; every mutation routed
//! through this function (`level_up_character`, `add_equipment_selection`,
//! `add_spell_selection`, and `appendToCharacter` via
//! `characterHub::appendToCharacter`, which reuses this same function)
//! silently preserved whatever `revision_id` was already on disk, forever.
//! This is a deliberate, operator-approved behavior change, not a deferred
//! `## DISCOVERED` item.

use std::path::Path;

use codex::rules_core::character_input::{
    AbilityScores, AcquisitionMode, ActiveState, CharacterClassLevel, CharacterInput,
    ChosenCharacterState, EquipmentSelection, SelectedChoice, SkillAllocation, SpellSelection,
};
use codex::rules_core::class_seeds::canonical_seeds_for;
use codex::rules_core::equipment_effects::{worn_item_stated_bonuses, WornItemStatedBonuses};
use codex::rules_core::feat_effects;
use codex::rules_core::level_up::{compute_level_up_grants_for_class, LevelUpPlan};
use codex::rules_core::pilot_compute::{
    build_pilot_headless_receipt, compute_pilot_base_chassis, ComputationDiagnostic,
    ComputationExplanation, PilotBaseChassisComputation, SelectedSkillModifiers,
    COMPANION_SPECIES_CHOICE_ID,
};
#[cfg(test)]
use codex::rules_core::pilot_compute::HeadlessReceiptStatus;
use codex::rules_core::pilot_compute_corpus::{
    compute_combat_baseline_from_corpus, compute_pilot_with_corpus,
    compute_selected_skill_modifiers_from_corpus, corpus_weapon_attack_rows, CorpusAwareCombatBaseline, CorpusPilotReceipt,
};
use codex::rules_core::pilot_view_model::{
    PilotCombatViewModel, PilotCompanionViewModel, PilotDefenseViewModel, PilotSkillViewModel,
    PilotSnapshot, PilotSpellbookViewModel,
};
use codex::rules_core::spellbook::compute_spellbook_coverage;
use codex::rules_core::source_content::SourcePackageContent;
use codex::saved_character::local_store::SavedCharacterStore;

use crate::character_custom::custom_or_empty;
use crate::character_hub::{
    class_alignment_gate_at_root, load_gate_at_root, map_corpus_derived_dto, map_diagnostics_dto, map_snapshot_dto,
    map_summary_dto, summarize_envelope, CreateCharacterRequest, CreateCharacterResponse, DiagnosticDto,
    ListSavedCharactersResponse, LoadSavedCharacterResponse, HUMAN_RACE_ID, SOURCE_PACKAGE_ID,
};
use crate::character_ledger::{
    ledger_after_change_at_root, record_spell_copied_at_root, skill_point_total, spellbook_add_refusal_at_root, write_character_ledger_at_root, AdmittedRecordDto, SpellWayIn,
};
use crate::characterHub::appendToCharacter::{
    append_to_character_at_root, AppendToCharacterResponse, ItemToAppendDto,
};
use crate::characterHub::recomputeCharacter::{recompute_character_at_root, RecomputeCharacterResponse};
use crate::characterHub::reSaveCharacter::{re_save_character_at_root, ReSaveCharacterResponse};
use crate::corpus_fixtures::corpus_fixture_bundle;
use crate::rule_system_adapter::{ClassLevelDelta, RuleSystemAdapter};

/// v0.6 alpha swarm (bootstrap-deadlock fix): the canonical starter spell
/// seeded for every Wizard at class-acquisition time (`compose_character_input`
/// and `apply_level_up`'s new-class-entry branch) — a 0-level Evocation
/// cantrip, the specialist school, so it never trips the opposed-school
/// double slot cost, and well within the level-0 budget (3 slots) at every
/// wizard level `unmet_wizard_spellbook_conditions` currently supports (1-3).
/// The same literal already proven safe by
/// `wizard_level1_reaches_computed_once_a_real_spell_is_recorded_and_prepared`.
///
/// `"Light"` — a real `SPELL_LIST` key (`rules_catalog::crb::spell_list.rs`),
/// not a synthetic placeholder: v0.6 alpha swarm's slot-budget-enforcement
/// fix taught `parse_wizard_spellbook_spell_id` (`pilot_compute.rs`) to
/// resolve real spell catalog keys directly, so production code now seeds a
/// real spell rather than the old `"evocation.0.light"` convention-only
/// value (which still resolves too, via that function's fallback, but
/// there's no reason to keep seeding a placeholder now that the real path
/// exists).
#[cfg(test)]
const WIZARD_STARTER_SPELL_ID: &str = "Light";

/// v0.6 alpha swarm (Path A choice-picker gap closure): needed by
/// `compose_character_input`'s Sorcerer/Cleric/Druid canonical-choice
/// seeding below, mirroring `WIZARD_CLASS_ID`'s own precedent exactly --
/// each of these three classes' engine (`pilot_compute.rs`) can reach
/// `Computed` today, but only once its own real, recognized choice is
/// present, and no picker anywhere in the creation UI can submit one (see
/// `docs/release/v0.6/choice-picker-ui-gap-scoping.md`). Not re-exported
/// from `character_hub.rs` since nothing outside this file needs them yet.
const DRUID_CLASS_ID: &str = "class:druid";

/// v0.6 alpha swarm (Path A choice-picker gap closure, Arcanist's own):
/// needed by `compose_character_input`'s Arcanist canonical-choice
/// seeding below. Unlike Sorcerer/Cleric/Druid (a choice alone
/// sufficient) or Wizard (a spell alone sufficient), Arcanist needs
/// BOTH: a starter spell (the same bootstrap-deadlock shape Wizard has)
/// AND a recognized Metamagic Knowledge choice (the same "no picker
/// exists for this choice set" gap Sorcerer/Cleric/Druid have) --
/// verified directly against `pilot_compute.rs`'s own
/// `single_class_arcanist_with_a_valid_spellbook_and_recognized_metamagic_knowledge_reaches_computed`
/// test that this exact combination is sufficient, with no other
/// precondition, to reach `Computed`. See
/// `docs/release/v0.6/arcanist-metamagic-knowledge-exploit-scoping.md`
/// and `risks-and-open-questions.md` for the full record of this gap.
#[cfg(test)]
const ARCANIST_CLASS_ID: &str = "class:arcanist";
#[cfg(test)]
const ARCANIST_STARTER_SPELL_ID: &str = "Light";
#[cfg(test)]
const ARCANIST_METAMAGIC_KNOWLEDGE_CHOICE_ID: &str = "choice:arcanist_metamagic_knowledge";
/// **Real bug found and fixed (2026-07-25)**: this used to be the bare
/// literal `"Empower Spell"` (zero colons), which live-testing before
/// shipping the `characterHubModel.ts` `CLASS_OPTIONS` entry caught as a
/// real save-time error -- `saved_character::local_store::validate_character_input`
/// requires every `selected_choices` entry's `selection_id` to carry at
/// least one colon to round-trip through the fixture grammar, and a real
/// feat name has none. The compute engine (`pilot_compute.rs`) now
/// expects this exact namespaced value: `ground_or_block_arcanist_metamagic_knowledge`
/// translates it back to the literal `"Empower Spell"` via
/// `arcanist_metamagic_knowledge_feat_name` before ever reaching the feat
/// catalog, so this seed must stay in sync with that translation's own
/// `metamagic:<snake_case_slug>` convention.
#[cfg(test)]
const EMPOWER_SPELL_METAMAGIC_SELECTION: &str = "metamagic:empower_spell";

/// v0.6 alpha swarm (Path A choice-picker gap closure, Monk's own): needed
/// by `compose_character_input`'s Monk canonical-choice seeding below.
/// Monk is the Sorcerer/Cleric/Druid shape, not Wizard's -- a single
/// recognized choice is sufficient, and no bootstrapped spell is involved.
///
/// Monk's engine already computes a complete build at every level 1-20; its
/// one remaining claim-blocking diagnostic
/// (`class_feature.monk.bounded_progression.bonus_feat.unsupported`) fires
/// purely because nothing anywhere seeds `choice:monk_bonus_feat`, so the
/// default posture never exercises a seam that already works. No picker in
/// the creation UI can submit one (Path B in
/// `docs/release/v0.6/choice-picker-ui-gap-scoping.md`).
#[cfg(test)]
const MONK_CLASS_ID: &str = "class:monk";
const MONK_BONUS_FEAT_CHOICE_ID: &str = "choice:monk_bonus_feat";

/// v0.6 alpha swarm (Path A choice-picker gap closure for the three APG
/// chooser-shaped classes, 2026-07-29): Cavalier, Inquisitor and Oracle
/// are the Sorcerer/Cleric/Druid/Monk shape exactly -- each engine
/// (`pilot_compute.rs`) computes a complete build at every level 1-20, but
/// only once its own real, recognized chooser selection is present, and no
/// picker in the creation UI can submit one (Path B in
/// `docs/release/v0.6/choice-picker-ui-gap-scoping.md`). None needs a
/// bootstrapped spell: Inquisitor's and Oracle's own known-spell postures
/// are genuinely valid with zero known spells (unlike Wizard's/Arcanist's
/// prepared spellbooks), and Cavalier has no `SPELLSTAT` at all.
///
/// Each `selection_id` below is the ONE option this codebase actually
/// grounds a power for, and every one is a corpus-verified BASE-class
/// option -- not an archetype-gated record:
///
/// * `order:sword` — `KEY:Order of the Sword`,
///   `TYPE:CavalierClassFeatures.CavalierOrder.SpecialQuality`
///   (`apg_abilities_class.lst:279`), one of the six orders the base
///   `Cavalier ~ Order` feature's own ability-pool grant (`Cavalier
///   Order|1` grants. Its Sense Motive bonus is the grounded power; the
///   other five orders carry only opponent-/ally-conditioned challenge
///   riders.
/// * `domain:good` — the base `Inquisitor ~ Domains` record carries
///   the `InquisitorDomainGood` counter, declared at 0 (`apg_abilities_class.lst:353`), and
///   Good's own Touch of Good is the grounded power. Deliberately the same
///   canonical domain Cleric already seeds, since both classes share
///   `active_touch_of_good_bonus`.
/// * `mystery:battle` + `revelation:battlecry` + `curse:clouded_vision` —
///   `KEY:Battle Mystery` / `KEY:Battle Mystery ~ Battlecry`
///   (`TYPE:...OracleMystery` / `...OracleRevelation`) and `KEY:Oracle ~
///   Clouded Vision` (`TYPE:...OracleCurse`). **Changed 2026-08-17
///   (SD31-E4-F2-002, `OPEN-ISSUES.md` row 185) from the prior default of
///   `mystery:life` alone** — Battle Mystery's own Battlecry revelation is
///   the first `class_feature` unit `archetype_resolver::
///   chooser_option_selected` grounds (`pilot_compute.rs`'s
///   `oracle_level_with_battlecry_revelation`), and this seed is that
///   primitive's own Path A on-screen proof (DoD-8), following the exact
///   same precedent Sorcerer/Cleric/Druid already use — ONE fixed
///   canonical default, no in-game choice yet. Battle needs a SECOND seed
///   (the revelation pick) that Life did not, because revelations are a
///   budgeted selection rather than an automatic grant
///   (`ORACLE_REVELATION_CHOICE_ID`); Clouded Vision's 30-foot cap still
///   needs no second choice, unchanged from before. Life Mystery's own
///   Healing Hands remains fully grounded and covered by
///   `pilot_compute.rs`'s headless tests — only the desktop app's
///   CREATION-time default moved, not the engine's Life Mystery support.
///
/// Verified directly against `pilot_compute.rs`'s own
/// `apg_canonical_choice_path_a_tests`, which proves these exact seeds are
/// sufficient at every level 1-20 with no other precondition, AND that
/// every other posture stays `Blocked` exactly as before.
const CAVALIER_CLASS_ID: &str = "class:cavalier";

/// **Why Dodge, of the seven feats the corpus offers at
/// `MonkBonusFeatLVL,1`.** Verified directly against the PCGen corpus
/// (`.../core_rulebook/cr_abilities_class.lst:1263`):
/// `Monk Bonus Feat ~ Dodge`, gated on `MonkBonusFeatLVL` being at least 1
/// ABILITY:FEAT|VIRTUAL|Dodge` -- genuinely available at level 1, alongside
/// Catch Off-Guard, Combat Reflexes, Deflect Arrows, Improved Grapple,
/// Scorpion Style, and Throw Anything (the 6th/10th-level additions are
/// gated on `MonkBonusFeatLVL` reaching 6 / 10 and are not options here).
///
/// Six of those seven close the burden in `pilot_compute.rs`, but they are
/// not equivalent, and Dodge is the only one that is genuinely resolved
/// under the posture this function actually composes:
///
/// - **Dodge** is the one option the engine CROSS-CHECKS: its
///   `dodge_bonus_feat_is_genuinely_active` gate closes the burden only when
///   `feat:dodge` is really present on `chosen.selected_feats`, so the
///   claimed benefit is one the character actually has. Seeding this choice
///   is therefore what *earns* the `feat:dodge` claim for a Monk — the slot
///   is a real PF1 level-1 Monk bonus feat, and spending it on Dodge is a
///   legal spend of a slot the character genuinely has. (This used to read
///   "it is unconditionally present for every race in the fixed GE-06
///   loadout below"; that unconditional claim is exactly what was removed,
///   because for a non-Human non-Monk no slot granted it at all.)
///   And the benefit is real and already computed:
///   `compute_combat_baseline` applies `DODGE_AC_BONUS` (+1 AC) for any
///   character carrying `feat:dodge`, regardless of which slot granted it.
///   So this seed makes the engine compute a real effect; it is not a token
///   that merely silences a diagnostic (`docs/governance/no-stub-mvp-doctrine.md`).
/// - **Catch Off-Guard / Throw Anything** close as *provably vacuous* under
///   this bounded slice (their entire benefit is improvised/splash weapons,
///   which the deterministic Longsword baseline never models). Legal, but
///   they would hand a player a canonical feat worth exactly zero.
/// - **Combat Reflexes / Scorpion Style / Improved Grapple** each ground a
///   real number, but their closures fire on the choice alone with no
///   `selected_feats` cross-check -- seeding one would claim a feat the
///   character does not carry, so the sheet's Feats tab would show the
///   player nothing for the feat they supposedly picked.
/// - **Deflect Arrows** requires `feat:deflect_arrows` on `selected_feats`
///   (its `text_complete` branch), which this loadout does not carry.
///
/// **Honest caveat.** For a Human, this function also seeds
/// `choice:human_bonus_feat -> feat:dodge`, and the corpus record above
/// is gated on NOT already holding the Dodge feat -- so a Human Monk's
/// canonical posture names Dodge in two slots, which PF1 would treat as a
/// wasted pick. The COMPUTED result is still correct (the +1 dodge bonus is
/// applied once by `compute_combat_baseline`, never doubled), and this is
/// the same class of approximation the fixed GE-06 loadout still makes for
/// Weapon Focus -- it seeds `choice:fighter_bonus_feat`, a Fighter-only
/// class feature, for every class, Wizard included. That remaining unbacked
/// feat claim is NOT closed here: the combat baseline's whole attack
/// formula is Longsword-specific, so it still genuinely requires Weapon
/// Focus, and dropping the claim would re-block every non-Fighter. Closing
/// it needs the weapon loadout widened first. A real per-class bonus-feat
/// picker (Path B) is what replaces both, exactly as for the
/// Sorcerer/Cleric/Druid seeds.
const DODGE_FEAT_SELECTION: &str = "feat:dodge";

/// The Human racial bonus-feat slot. Named as a constant (rather than
/// spelled inline twice) because `compose_character_input` now both *seeds*
/// this slot and *reads it back* to decide whether claiming `feat:dodge` on
/// `selected_feats` is honest — two spellings of one id that must never
/// drift apart, or the seed would silently start claiming a feat no slot
/// granted again.
const HUMAN_BONUS_FEAT_CHOICE_ID: &str = "choice:human_bonus_feat";

/// v0.6 alpha swarm (Path A choice-picker gap closure, the two
/// chooser-shaped power lists): Witch's Hex and Shaman's Spirit. Both are
/// the Sorcerer/Cleric/Druid/Monk shape -- a single recognized choice is
/// sufficient and no bootstrapped spell is involved -- not Wizard's.
///
/// Each engine already computes a complete build at every level 1-20; each
/// had exactly two claim-blocking diagnostics, and BOTH were downstream of
/// the same fact: nothing anywhere seeds the class's one defining chooser,
/// so the default posture never exercised a seam that already worked. No
/// picker in the creation UI can submit one (Path B in
/// `docs/release/v0.6/choice-picker-ui-gap-scoping.md`).
#[cfg(test)]
const WITCH_CLASS_ID: &str = "class:witch";
#[cfg(test)]
const WITCH_HEX_CHOICE_ID: &str = "choice:witch_hex";
#[cfg(test)]
const SHAMAN_CLASS_ID: &str = "class:shaman";
#[cfg(test)]
const SHAMAN_SPIRIT_CHOICE_ID: &str = "choice:shaman_spirit";

/// SD31-E4-F2-003 (2026-08-17): Barbarian's Rage Power chooser
/// (`BARBARIAN_RAGE_POWER_SLOTS`, `pilot_compute.rs`) had no in-game picker
/// at all -- the same "no picker in the creation UI can submit one" gap
/// `WITCH_HEX_CHOICE_ID`'s own doc comment names for Witch/Shaman, except
/// Barbarian already reaches `Computed` WITHOUT any Rage Power selected (the
/// chooser is additive evidence, not a claim-blocking precondition), so this
/// seed exists purely to put a real, corpus-verified selection on-screen for
/// DoD-8 -- not to unblock a stuck posture the way the Witch/Shaman seeds
/// do. `choice:barbarian_rage_power` is the FIRST of ten numbered slots
/// (`BARBARIAN_RAGE_POWER_SLOTS`), available from Barbarian level 2;
/// Superstition is `pilot_compute.rs`'s own representative Rage Power (see
/// `SUPERSTITION_RAGE_POWER_SELECTION`'s doc comment there for why).
///
/// **Real bug found live driving the actual app, not caught by any code
/// gate**: a bare `"superstition"` selection_id (zero colons) fails to
/// SAVE at all -- `saved_character::local_store::validate_character_input`
/// requires at least one colon to round-trip through the fixture grammar,
/// the exact same shape `EMPOWER_SPELL_METAMAGIC_SELECTION`'s own doc
/// comment already documents for Arcanist. This seed therefore persists the
/// NAMESPACED form; `pilot_compute.rs`'s `rage_power_selection_denamespaced`
/// strips the `"rage_power:"` prefix before validating against the real
/// corpus pool, so this and the board's own `--class-feature-probe` (which
/// generates the bare form, per `CLASS_FEATURE_POOLS`'s registered EMPTY
/// namespace for this pool) both ground the identical real value.
#[cfg(test)]
const BARBARIAN_CLASS_ID: &str = "class:barbarian";
#[cfg(test)]
const BARBARIAN_RAGE_POWER_CHOICE_ID: &str = "choice:barbarian_rage_power";
#[cfg(test)]
const SUPERSTITION_RAGE_POWER_SELECTION: &str = "rage_power:superstition";

/// SD31-E4-F2-004: the Unchained Barbarian's own, SEPARATE Rage Power
/// chooser slot -- see the seeding block below (`request.class_id ==
/// UNCHAINED_BARBARIAN_CLASS_ID`) for why this must never share
/// `BARBARIAN_RAGE_POWER_CHOICE_ID`'s id (`decisions.md §10` AMENDMENT).
#[cfg(test)]
const UNCHAINED_BARBARIAN_CLASS_ID: &str = "class:unchained_barbarian";
#[cfg(test)]
const UNCHAINED_BARBARIAN_RAGE_POWER_CHOICE_ID: &str = "choice:unchained_barbarian_rage_power";

/// **Why Flight, of the corpus's 53 base Witch hexes.** Verified directly
/// against the PCGen corpus
/// (`.../advanced_players_guide/apg_abilities_class.lst:892`):
/// `Witch Hex ~ Flight`, a racial-typed +4 Swim bonus, gated only
/// on `WitchHexAbilityLVL` being at least 1 -- genuinely available at level 1.
///
/// Three hexes have a grounded magnitude in `pilot_compute.rs` and any of
/// the three closes the burden, but they are not equivalent. Flight is the
/// only one whose number reaches a total this engine actually computes:
/// `compute_selected_skill_modifiers` folds it into
/// `skill.selected_modifier.swim`. Ward's deflection/resistance bonus is
/// grounded standalone (real AC/save totals exist, but Ward's magnitude is
/// not wired into either), and Cauldron's `+4` insight lands on Craft
/// (Alchemy), which is not among the three skills this engine computes. So
/// this seed makes the engine compute a real, visible effect rather than
/// handing a player a token that merely silences a diagnostic
/// (`docs/governance/no-stub-mvp-doctrine.md`).
#[cfg(test)]
const FLIGHT_HEX_SELECTION: &str = "hex:flight";

/// **Why Life, of the ten primary Shaman Spirits.** Unlike Witch -- where
/// only 3 of 53 hexes have a grounded magnitude -- all ten Spirits already
/// ground their immediately-available base ability, so this picks which one
/// the default posture records, not which one works
/// (`all_ten_spirits_reach_computed_not_just_the_canonical_one` in
/// `pilot_compute.rs` pins that every one of them reaches `Computed`).
///
/// Life earns the seed on magnitude richness. Verified against
/// `.../advanced_class_guide/acg_abilities_class.lst:1600`,
/// `KEY:Life Spirit ~ Channel` carries three real formulas --
/// `ShamanChannelTimes` = 1 + the Charisma modifier,
/// `ShamanChannelDice` = (`ShamanChannelLVL` + 1) / 2,
/// `ShamanChannelDC` = 10 + (`ShamanChannelLVL` / 2) + Charisma -- which
/// `pilot_compute.rs` grounds as three separate explanation records. The
/// other nine each ground a single touch-attack or morale-bonus fact.
///
/// **Honest caveat.** None of the ten base abilities carries a bonus
/// landing on a computed total -- every one feeds a counter behind its
/// own description text -- so unlike Witch's Flight this seed grounds real
/// magnitudes without integrating into an existing total. The Spirit
/// abilities that DO land on real totals (Heavens' Manifestation
/// a bonus to all saves, Life's own Healer's Touch a +4 Heal bonus) are
/// all in the level-8+/16+ gated tiers, which stay deferred.
#[cfg(test)]
const LIFE_SPIRIT_SELECTION: &str = "spirit:life";

/// The Pathfinder 1e `RuleSystemAdapter` implementation. Zero-sized today —
/// every operation below is stateless (it takes the on-disk root / mutation
/// closure it needs as parameters, exactly like this crate's existing
/// `_at_root` free-function convention) — see this module's own top-of-file
/// doc comment for the trait-impl timing note.
///
/// `#[allow(dead_code)]`: not yet constructed by any `#[tauri::command]`
/// call site — criterion 3.4 (Tauri command-surface routes through the
/// hub-of-hubs) wires real callers once criterion 3.1's `RuleSystemAdapter`
/// trait has landed and this type implements it. Exercised today by this
/// module's own `#[cfg(test)]` tests (`pf1_adapter_level_up_delegates_to_the_real_implementation`),
/// which prove `level_up` below is real, wired behavior, not a stub —
/// `cargo check`'s non-test build just cannot see that caller.
#[allow(dead_code)]
pub struct Pf1Adapter;

#[allow(dead_code)]
impl Pf1Adapter {
    /// The `level_up` operation named by `RuleSystemAdapter`'s method
    /// surface (`cycles/3_1.md`). Delegates to `level_up_character_at_root`
    /// below so there is exactly one real implementation of "level up a
    /// saved character's class", not two.
    pub fn level_up(
        &self,
        root: &Path,
        class_id: &str,
        additional_choices: Vec<SelectedChoice>,
        skill_allocations: Option<Vec<SkillAllocation>>,
        saved_at: &str,
    ) -> Result<CreateCharacterResponse, String> {
        level_up_character_at_root(root, class_id, additional_choices, skill_allocations, saved_at)
    }
}

impl RuleSystemAdapter for Pf1Adapter {
    fn rule_system_id(&self) -> &'static str {
        "pf1"
    }

    fn chassis_resolve(&self, input: &CharacterInput) -> PilotBaseChassisComputation {
        compute_pilot_base_chassis(input)
    }

    /// Dispatches each `ClassLevelDelta` through `compute_level_up_grants_for_class`
    /// (this cycle's own register-A2 fix) and merges the resulting plans —
    /// so a multi-delta call (e.g. a Fighter+Wizard mix leveling both sides
    /// in one request) produces the union of every class's real grants,
    /// never the top-level `compute_level_up_grants`'s multiclass-gap empty
    /// default this criterion's carry-forward note describes.
    fn level_up(&self, character: &CharacterInput, deltas: &[ClassLevelDelta]) -> LevelUpPlan {
        let mut plan = LevelUpPlan::default();
        for delta in deltas {
            let sub = compute_level_up_grants_for_class(
                character,
                &delta.class_id,
                delta.from_level,
                delta.to_level,
            );
            plan.automatic_features.extend(sub.automatic_features);
            plan.pick_from_lists.extend(sub.pick_from_lists);
            plan.resource_pool_change.pools.extend(sub.resource_pool_change.pools);
            plan.prerequisites_added.extend(sub.prerequisites_added);
            plan.capstone_threshold = plan.capstone_threshold || sub.capstone_threshold;
        }
        plan
    }

    fn save_character(
        &self,
        root: &Path,
        expected_revision_id: &str,
        saved_at: &str,
    ) -> Result<ReSaveCharacterResponse, String> {
        re_save_character_at_root(root, expected_revision_id, saved_at)
    }

    fn append_to_character(
        &self,
        root: &Path,
        items_to_append: &[ItemToAppendDto],
        saved_at: &str,
    ) -> Result<AppendToCharacterResponse, String> {
        append_to_character_at_root(root, items_to_append, saved_at)
    }

    fn recompute(&self, root: &Path, character_id: &str) -> RecomputeCharacterResponse {
        recompute_character_at_root(root, character_id)
    }

    fn list_saved_characters(
        &self,
        characters_root: &Path,
    ) -> Result<ListSavedCharactersResponse, String> {
        let listing = SavedCharacterStore::list_all(characters_root).map_err(|err| err.message)?;
        Ok(ListSavedCharactersResponse {
            characters: listing.characters.iter().map(map_summary_dto).collect(),
            unreadable_count: listing.unreadable_entries.len(),
        })
    }

    /// Delegates to `character_hub::load_saved_character_at_root` rather
    /// than re-deriving the same load-and-project pipeline a second time.
    ///
    /// This used to be a field-by-field copy of that function, and it was a
    /// silent drop hazard by construction: every field added to
    /// `LoadSavedCharacterResponse` had to be remembered in two places, and
    /// a forgotten one here left this adapter's callers reading a response
    /// missing data the engine had computed — the identical gap
    /// `map_snapshot_dto` was already extracted to close for
    /// `PilotSnapshotDto` (see `rule_system_adapter.rs`'s own note on that
    /// extraction).
    fn load_saved_character(&self, root: &Path) -> Result<LoadSavedCharacterResponse, String> {
        crate::character_hub::load_saved_character_at_root(root)
    }
}

// ----- Pure functions (unit-testable, no AppHandle / filesystem) -----

/// Build a `CharacterInput` for the requested race/class/level. Race, class,
/// and ability scores are the caller's real choices; the skill/equipment
/// loadout is fixed — `unmet_combat_posture_conditions`
/// (`pilot_compute.rs`) requires this exact equipment posture verbatim
/// to reach `Computed`, so widening it would not change which combinations
/// reach `Computed`.
///
/// **That fixed loadout is the GE-06 deterministic pilot fixture**
/// (`tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt`):
/// the Longsword, Chain Shirt, absent shield, inactive Power Attack toggle and
/// rank-1 Climb/Intimidate/Swim allocations. Every character starts with it,
/// and none of its items is required afterward: the engine computes with
/// nothing worn or wielded (the Power Attack row is a feat's switch, not gear).
///
/// `feat:dodge` used to be part of that fixed claim and no longer is: see
/// the `selected_feats` construction below for why a *feat* claim is
/// different in kind from an equipment posture, and what changed in the
/// engine to let it be dropped. Human additionally receives its own canonical
/// choice-slot values — the ability-bonus target is the caller's real
/// choice (`request.ability_bonus_target`); every other race omits the
/// Human-only slots. For every class except Wizard, `spells_selected` is
/// *not* fixed to any hardcoded placeholder (SD-24 Criterion 7.5): no
/// `Computed`-status gate reads it for those classes, `CreateCharacterRequest`
/// collects no spell choices from the caller, and a freshly composed
/// character starts with an empty spellbook that only grows through the
/// real wired `add_spell_selection` / `appendToCharacter` command surface.
///
/// Wizard is the one exception (v0.6 alpha swarm, bootstrap-deadlock fix):
/// `unmet_wizard_spellbook_conditions` (`pilot_compute.rs`) reads
/// `spells_selected` as part of the same `Computed` gate `create_character`
/// requires before persisting, so an empty spellbook meant a freshly
/// created Wizard could never be saved at all — no command exists that can
/// grow a spellbook that was never written to disk in the first place. This
/// seeds one canonical starter spell (`WIZARD_STARTER_SPELL_ID`, a real
/// 0-level Evocation cantrip — the same identity already proven safe
/// against the budget math by `wizard_level1_reaches_computed_once_a_real_spell_is_recorded_and_prepared`)
/// as both `AcquisitionMode::Known` and `AcquisitionMode::Prepared`, the
/// same "fixed canonical default now, real player choice is separate future
/// UI work" pattern already used for the Fighter feat loadout and the
/// Wizard school-specialization choices seeded below.
///
/// Moved here verbatim from `character_hub.rs` (SD-25 Criterion 3.2
/// extraction) — re-exported at `crate::character_hub::compose_character_input`
/// so `characterHub::appendToCharacter` / `characterHub::reSaveCharacter`'s
/// existing `use crate::character_hub::compose_character_input;` import
/// paths keep resolving unchanged.
pub fn compose_character_input(request: &CreateCharacterRequest) -> CharacterInput {
    let mut selected_choices = vec![
        SelectedChoice {
            choice_set_id: "choice:level_1_character_feat".to_owned(),
            selection_id: "feat:power_attack".to_owned(),
        },
        SelectedChoice {
            choice_set_id: "choice:fighter_bonus_feat".to_owned(),
            selection_id: "feat:weapon_focus:weapon:longsword".to_owned(),
        },
    ];

    if request.race_id == HUMAN_RACE_ID {
        selected_choices.push(SelectedChoice {
            choice_set_id: HUMAN_BONUS_FEAT_CHOICE_ID.to_owned(),
            selection_id: DODGE_FEAT_SELECTION.to_owned(),
        });
        selected_choices.push(SelectedChoice {
            choice_set_id: "choice:human_ability_bonus".to_owned(),
            selection_id: format!("ability:{}", request.ability_bonus_target),
        });
    }

    // SD-36 F4a (acceptance F4.3): the class's canonical seeds -- the Path-A
    // defaults a freshly created character of that class records for the
    // choices no picker submits yet (Wizard's school + starter spellbook,
    // Sorcerer's bloodline, Cleric's domain, Oracle's mystery/revelation/curse,
    // the Barbarian's first rage power from 2nd level, ...) -- come from the ONE
    // seed table, `class_seeds::canonical_seeds_for`, which the census,
    // `v06_class_state_dump` and `apply_level_up` read too. Each seed's reason
    // is stated there; this function keeps no copy, so the app and the census
    // can never measure two different postures again (before F4a the Oracle
    // seeds, the Barbarian rage powers and the Expert/Psion picks had drifted
    // apart between the two tables).
    let class_slug = request.class_id.strip_prefix("class:").unwrap_or(&request.class_id);
    let (class_choices, spells_selected) = canonical_seeds_for(class_slug, request.level);
    selected_choices.extend(class_choices);

    // v0.6 alpha swarm (creation-seed honesty fix): `feat:dodge` is claimed
    // ONLY when one of the seeded choice slots above actually granted it --
    // Human's `choice:human_bonus_feat` or Monk's `choice:monk_bonus_feat`,
    // both real PF1 bonus-feat slots that the engine independently
    // cross-checks against `selected_feats` before grounding anything.
    //
    // It used to be claimed unconditionally, for every race and every class,
    // because the combat baseline REQUIRED it: without `feat:dodge`,
    // `unmet_combat_posture_conditions` raised a claim-blocking
    // `combat.baseline_unsupported`, which blanked armor class and melee
    // attack and (since `create_character` refuses to persist anything that
    // is not `Computed`) made the character unsaveable. The engine now
    // treats Dodge as a conditional contribution instead
    // (`pilot_compute::compute_combat_baseline`'s `dodge_armor_class_bonus`
    // and its corpus-aware twin), so the claim can simply stop being made.
    //
    // This matters because `selected_feats` is exactly what the sheet's
    // Feats tab renders, verbatim (`CharacterSheet.tsx`'s `selectedFeats`
    // prop): a Dwarf Fighter level 1 has two feat slots, and the seed was
    // showing the player three feats.
    // SD-32 T12 `epic-10-reference-library-residual-reach` row 20 cycle 7:
    // the real character-creation-time companion-species choice cycle 6
    // named as missing. Only the three companion/mount-bearing classes
    // (Druid, Hunter, Cavalier) read `COMPANION_SPECIES_CHOICE_ID`
    // (`pilot_compute::ground_selected_companion_or_default`); pushing it
    // for any other class would be a dead, never-read choice, matching how
    // every other class-conditional seed in this function is scoped. An
    // omitted `request.companion_species` (every pre-existing caller, and
    // every non-companion class) leaves this a no-op -- the engine's own
    // fallback to that class's prior fixed default (Wolf/Horse) applies
    // unchanged, so this is additive-only, never a regression to any of
    // the 61 classes' already-`Computed` status.
    if let Some(species_slug) = &request.companion_species {
        if request.class_id == DRUID_CLASS_ID
            || request.class_id == "class:hunter"
            || request.class_id == CAVALIER_CLASS_ID
        {
            selected_choices.push(SelectedChoice {
                choice_set_id: COMPANION_SPECIES_CHOICE_ID.to_owned(),
                selection_id: species_slug.clone(),
            });
        }
    }

    // **AT-34-E4-002 (second slice)**: the player's own resolved choice
    // for each fixed-choice open-skill-slot trait, passed through verbatim -- the
    // same "trusted wire list" precedent `selected_feats`/`selected_traits`
    // already follow. An entry that is not a real, corpus-declared
    // (choice_set_id, selection_id) pair for the trait it names is simply
    // inert wherever it is read (`trait_effects::
    // skill_choice_bonuses_from_traits`'s own "omit rather than
    // fabricate" discipline), never a blocked save.
    for choice in &request.trait_skill_choices {
        selected_choices.push(SelectedChoice {
            choice_set_id: choice.choice_set_id.clone(),
            selection_id: choice.selection_id.clone(),
        });
    }

    // v0.8 B-6 (audit item 12): the player's own class choices. Each named
    // set's seeded default(s) are dropped first so the caller's entry is
    // the one the engine reads (`choice_selection` takes the first match
    // for a set); every other seed stays. Applied before the Dodge check
    // below so a caller who overrides a bonus-feat slot does not also get
    // the seeded Dodge on `selected_feats`.
    let overridden_sets: Vec<&str> = request
        .additional_choices
        .iter()
        .map(|choice| choice.choice_set_id.as_str())
        .collect();
    selected_choices.retain(|choice| !overridden_sets.contains(&choice.choice_set_id.as_str()));
    for choice in &request.additional_choices {
        selected_choices.push(SelectedChoice {
            choice_set_id: choice.choice_set_id.clone(),
            selection_id: choice.selection_id.clone(),
        });
    }

    let dodge_is_granted_by_a_seeded_slot = selected_choices.iter().any(|choice| {
        choice.selection_id == DODGE_FEAT_SELECTION
            && (choice.choice_set_id == HUMAN_BONUS_FEAT_CHOICE_ID
                || choice.choice_set_id == MONK_BONUS_FEAT_CHOICE_ID)
    });
    let mut selected_feats = vec!["feat:power_attack".to_owned()];
    if dodge_is_granted_by_a_seeded_slot {
        selected_feats.push(DODGE_FEAT_SELECTION.to_owned());
    }
    // The Fighter's bonus-feat slot picks Weapon Focus; no other class is given it (SD-42 E4.17 (h):
    // the engine no longer requires it of every character).
    if selected_choices.iter().any(|choice| choice.selection_id.starts_with("feat:weapon_focus:")) {
        selected_feats.push("feat:weapon_focus".to_owned());
    }

    CharacterInput {
        case_id: Some(request.character_id.clone()),
        source_package_id: SOURCE_PACKAGE_ID.to_owned(),
        chosen: ChosenCharacterState {
            race_id: request.race_id.clone(),
            class_levels: vec![CharacterClassLevel {
                class_id: request.class_id.clone(),
                level: request.level,
            }],
            ability_scores: AbilityScores {
                strength: request.ability_scores.strength,
                dexterity: request.ability_scores.dexterity,
                constitution: request.ability_scores.constitution,
                intelligence: request.ability_scores.intelligence,
                wisdom: request.ability_scores.wisdom,
                charisma: request.ability_scores.charisma,
            },
            selected_feats,
            skill_allocations: vec![
                SkillAllocation {
                    skill_id: "skill:climb".to_owned(),
                    ranks: 1,
                },
                SkillAllocation {
                    skill_id: "skill:intimidate".to_owned(),
                    ranks: 1,
                },
                SkillAllocation {
                    skill_id: "skill:swim".to_owned(),
                    ranks: 1,
                },
            ],
            equipment_selections: vec![
                EquipmentSelection {
                    item_id: "item:longsword".to_owned(),
                    equipped_or_active: true,
                    active_state: ActiveState::EquippedActive,
                    applied_modifiers: Vec::new(),
                },
                EquipmentSelection {
                    item_id: "item:chain_shirt".to_owned(),
                    equipped_or_active: true,
                    active_state: ActiveState::EquippedActive,
                    applied_modifiers: Vec::new(),
                },
                EquipmentSelection {
                    item_id: "item:shield".to_owned(),
                    equipped_or_active: false,
                    active_state: ActiveState::Absent,
                    applied_modifiers: Vec::new(),
                },
                EquipmentSelection {
                    item_id: "power_attack".to_owned(),
                    equipped_or_active: false,
                    active_state: ActiveState::SelectedInactive,
                    applied_modifiers: Vec::new(),
                },
            ],
            selected_choices,
            // **AT-34-E4-002**: passed through verbatim from the request,
            // the same "trusted wire list" precedent `selected_feats`
            // (above) already follows -- see `CreateCharacterRequest::
            // selected_traits`'s own doc comment for why no validation
            // blocks the save here.
            selected_traits: request.selected_traits.clone(),
            spells_selected,
            class_ability_activations: Vec::new(),
            ability_selections: Vec::new(),
        },
        selection_provenance: Vec::new(),
    }
}

/// Computes the next `{character_id}.rev.N` revision id from the current
/// on-disk one — the same "increment the numeric suffix, restart at 1 for a
/// non-conforming legacy revision_id" logic
/// `characterHub::reSaveCharacter::next_revision_id` already established
/// (that function is private to a file outside this criterion's file-touch
/// grant, so this is a parallel, functionally-identical implementation
/// rather than a shared one — not a behavior fork, the same rule applied in
/// two call sites).
fn next_mutation_revision_id(character_id: &str, current_revision_id: &str) -> String {
    let prefix = format!("{character_id}.rev.");
    let next_n = current_revision_id
        .strip_prefix(prefix.as_str())
        .and_then(|suffix| suffix.parse::<u64>().ok())
        .map(|n| n + 1)
        .unwrap_or(1);
    format!("{prefix}{next_n}")
}

/// v0.6 alpha swarm items 1+27 sub-task 5: the single, unified
/// Computed/Blocked verdict every command below now goes through, replacing
/// the exact-posture-only headless check each used to run directly.
/// `combat.baseline_unsupported`/`skill.selected_modifier.unsupported` are
/// no longer independently claim-blocking here — the corpus-aware
/// combat-baseline/selected-skill pillars (sub-task 4,
/// `pilot_compute_corpus::compute_combat_baseline_from_corpus`/
/// `compute_selected_skill_modifiers_from_corpus`) decide those two
/// specifically, for ANY resolvable armor/shield loadout (weapon and feat
/// requirements unchanged — see that sub-task's own scope note). Every
/// OTHER headless diagnostic (chassis unsupported, spellbook unsupported,
/// etc.) still blocks exactly as before, unaffected by this replacement.
///
/// Returns the projected `PilotSnapshot` (ready for `map_snapshot_dto`) and
/// the already-computed `CorpusPilotReceipt` (ready for
/// `map_corpus_derived_dto`) together, since every caller needs both and
/// computing the corpus-aware receipt twice would be wasteful. On failure,
/// returns the full diagnostic list — the original headless diagnostics
/// with the two posture-specific ones replaced by the real corpus-aware
/// unmet reasons, whether combat or selected-skill blocked or something
/// else (chassis, spellbook, etc.) did: the headless pair is never shown.
pub(crate) fn resolve_unified_pilot_snapshot(
    character_input: &CharacterInput,
    corpus: &SourcePackageContent,
) -> Result<(PilotSnapshot, CorpusPilotReceipt), Vec<ComputationDiagnostic>> {
    // What a worn item states on a score goes in at the score, on this copy, so what the score
    // drives follows from the engine; what it states on a save or on attack goes on that total.
    let worn_items = worn_item_stated_bonuses(&character_input.chosen.equipment_selections, corpus);
    let raised_input = worn_items.raised(character_input);
    let character_input = &raised_input;
    let receipt = build_pilot_headless_receipt(character_input);
    // The headless rows keep their words beside the corpus path's numbers (below): they read the
    // armour the corpus path reads.
    let mut corpus_receipt = {
        let _worn = codex::rules_core::pilot_compute::HeldWornDefense::hold(
            codex::rules_core::pilot_compute::worn_defense(character_input, Some(corpus), false),
        );
        compute_pilot_with_corpus(character_input, corpus)
    };

    let other_diagnostics_present = receipt.computation.diagnostics.iter().any(|diagnostic| {
        diagnostic.claim_blocking
            && diagnostic.id != "combat.baseline_unsupported"
            && diagnostic.id != "skill.selected_modifier.unsupported"
    });

    // Computed even when another refusal stands: the two posture diagnostics the player reads are
    // always the corpus path's, never the headless path's (which holds no numbers for most gear).
    let combat_result =
        compute_combat_baseline_from_corpus(&receipt.computation, character_input, corpus);
    let skills_result =
        compute_selected_skill_modifiers_from_corpus(&receipt.computation, character_input, corpus);

    match (combat_result, skills_result) {
        (Ok(combat), Ok(skills)) if !other_diagnostics_present => {
            // Ruling Q-E1.7-1: the sheet's melee and ranged lines are base attack, ability and
            // size with no weapon, each further attack its own row; a weapon's line keeps its own number.
            let worn_attack_sources = worn_items.attack_sources();
            let baseline_attacks = codex::rules_core::pilot_compute_corpus::baseline_attack_rows(
                &corpus_receipt.base,
                character_input,
                (worn_items.attack(), &worn_attack_sources),
            );
            let baseline_melee = baseline_attacks
                .iter()
                .find(|row| row.id == "combat.baseline_melee_attack_bonus")
                .map(|row| row.value)
                .expect("the corpus path computed, so the race's size is known and the melee line is written");
            let snapshot = PilotSnapshot {
                ability_modifiers: receipt.computation.ability_modifiers,
                base_attack_bonus: receipt.computation.base_attack_bonus,
                base_saves: receipt.computation.base_saves,
                combat: PilotCombatViewModel {
                    baseline_melee_attack_bonus: baseline_melee,
                },
                defense: PilotDefenseViewModel {
                    baseline_armor_class: combat.armor_class,
                    total_save: worn_item_saves(receipt.computation.total_saves, &worn_items),
                    damage_reduction: receipt
                        .computation
                        .explanations
                        .iter()
                        .find(|explanation| {
                            explanation.id == "class_feature.barbarian.damage_reduction"
                        })
                        .map(|explanation| explanation.value)
                        .filter(|&value| value > 0),
                },
                skill: PilotSkillViewModel {
                    selected_modifier: SelectedSkillModifiers {
                        climb: skills.climb,
                        intimidate: skills.intimidate,
                        swim: skills.swim,
                    },
                },
                // Projected through the view model's own function rather
                // than re-derived here: this snapshot is assembled by hand
                // (it substitutes corpus-resolved combat/skill values for
                // the receipt's own), and a second, drifting copy of the
                // companion projection is exactly how the DR extraction
                // just above ended up duplicated.
                companion: PilotCompanionViewModel::from_receipt(&receipt),
                // epic-31-spell-wiring: closes the "third, disconnected
                // twin" finding from `epic-14-harness`
                // (`artifacts/e14-harness-widening.md`'s "F1 -- what
                // actually happened" section) -- `spellbook::compute_spellbook_coverage`
                // was a real, magnitude-bearing computation
                // (`SpellEffect.level` -> `spell_save_dc`)
                // wired only into `contract::PilotReceipt`, a struct no
                // desktop command ever calls. This is the first call site
                // that reaches a `PilotSnapshot` the desktop app actually
                // renders (`character_hub::map_snapshot_dto` ->
                // `PilotSnapshotDto` -> `CharacterSheet.tsx`'s Spells tab).
                spellbook: PilotSpellbookViewModel::from_coverage(&compute_spellbook_coverage(
                    character_input,
                    corpus,
                )),
            };
            // SD-27, decisions.md §28 defect 1 (2026-07-31): touch AC, CMB and
            // CMD travel to the sheet on the explanation channel
            // (`character_hub::load_saved_character_at_root` maps
            // `corpus_receipt.base.explanations` straight onto the wire), so
            // the corpus-aware values must be substituted into it here --
            // exactly the substitution this function already performs one field
            // up, where `combat.armor_class` replaces the receipt's own.
            //
            // Without it the sheet would render the hardcoded path's numbers
            // beside the corpus path's Armor Class. The two agree for every
            // build the app creates today (both paths are pinned equal by
            // `matches_the_hardcoded_baseline_exactly_for_every_currently_computed_build`),
            // but the hardcoded path requires an exact Chain-Shirt/no-shield
            // loadout and produces NO explanation at all once a player equips
            // something else -- while this corpus path still computes. Reading
            // the widened path is what keeps a real equipped shield from
            // silently blanking three cells.
            upsert_corpus_aware_combat_explanations(&mut corpus_receipt, &combat);
            let weapon_rows = corpus_weapon_attack_rows(&corpus_receipt.base, character_input, corpus);
            corpus_receipt.base.explanations.extend(weapon_rows);
            // SD-42 E4.17 (d) and the row-id contract: the melee and ranged lines, what a worn item states on every
            // attack on each; a row already filed keeps its place and takes these words.
            for row in baseline_attacks {
                match corpus_receipt.base.explanations.iter_mut().find(|held| held.id == row.id) {
                    Some(held) => *held = row,
                    None => corpus_receipt.base.explanations.push(row),
                }
            }
            for (id, save) in [
                ("defense.total_save.fortitude", "fortitude"),
                ("defense.total_save.reflex", "reflex"),
                ("defense.total_save.will", "will"),
            ] {
                if let Some(row) = corpus_receipt.base.explanations.iter_mut().find(|row| row.id == id) {
                    row.value += worn_items.save(save);
                }
            }
            codex::rules_core::pilot_compute::upsert_total_part_rows(
                &mut corpus_receipt.base.explanations,
                corpus_receipt.base.base_attack_bonus,
                corpus_receipt.base.base_saves,
                corpus_receipt.base.ability_modifiers,
                codex::rules_core::pilot_compute::character_size(character_input).map(|s| s.armor_class_size_modifier()),
            );
            corpus_receipt.base.total_saves = snapshot.defense.total_save;
            Ok((snapshot, corpus_receipt))
        }
        (combat_result, skills_result) => {
            let mut combat_unmet = combat_result.err().map(|unmet| ComputationDiagnostic {
                id: "combat.baseline_unsupported".to_owned(),
                message: format!(
                    "baseline combat totals need a supported chassis, the Power Attack \
                     row and Weapon Focus, and no item is required to be worn; unmet \
                     conditions: {}",
                    unmet.join("; ")
                ),
                claim_blocking: true,
            });
            let mut skills_unmet = skills_result.err().map(|unmet| ComputationDiagnostic {
                id: "skill.selected_modifier.unsupported".to_owned(),
                message: format!(
                    "selected skill modifiers require every equipped item to resolve \
                     against the corpus with known math; unmet conditions: {}",
                    unmet.join("; ")
                ),
                claim_blocking: true,
            });
            // Each headless posture line is replaced where it stood (the order the player reads, and
            // the comparison lists, stay as they were) or dropped when the corpus path holds it.
            let mut diagnostics: Vec<ComputationDiagnostic> = receipt
                .computation
                .diagnostics
                .iter()
                .filter_map(|diagnostic| match diagnostic.id.as_str() {
                    "combat.baseline_unsupported" => combat_unmet.take(),
                    "skill.selected_modifier.unsupported" => skills_unmet.take(),
                    _ => Some(diagnostic.clone()),
                })
                .collect();
            diagnostics.extend(combat_unmet);
            diagnostics.extend(skills_unmet);
            Err(diagnostics)
        }
    }
}

fn worn_item_saves(
    saves: codex::rules_core::pilot_compute::BaseSaves,
    worn_items: &WornItemStatedBonuses,
) -> codex::rules_core::pilot_compute::BaseSaves {
    codex::rules_core::pilot_compute::BaseSaves {
        fortitude: saves.fortitude + worn_items.save("fortitude"),
        reflex: saves.reflex + worn_items.save("reflex"),
        will: saves.will + worn_items.save("will"),
    }
}

/// The four explanation ids `resolve_unified_pilot_snapshot` re-points at the
/// corpus-aware combat baseline, paired with the value to substitute.
///
/// They are ids, not a struct field, because that is the channel that actually
/// reaches the sheet: `PilotSnapshot` (owned by `rules_core::pilot_view_model`)
/// has no touch/flat-footed/CMB/CMD field, while
/// `LoadSavedCharacterResponse.explanations` already carries every
/// `ComputationExplanation` the engine emits and `CharacterSheet.tsx` already
/// reads it.
///
/// SD-27 `decisions.md §28` (flat-footed defect, 2026-07-31) added the fourth,
/// `defense.flat_footed_armor_class`. Adding it here is not optional plumbing:
/// the engine could compute a flawless flat-footed AC and the sheet would still
/// render React's own wrong one unless the record travels on this channel.
fn upsert_corpus_aware_combat_explanations(
    corpus_receipt: &mut CorpusPilotReceipt,
    combat: &CorpusAwareCombatBaseline,
) {
    let substitutions: [(&str, i16); 4] = [
        ("defense.touch_armor_class", combat.touch_armor_class),
        (
            "defense.flat_footed_armor_class",
            combat.flat_footed_armor_class,
        ),
        ("combat.combat_maneuver_bonus", combat.combat_maneuver_bonus),
        (
            "defense.combat_maneuver_defense",
            combat.combat_maneuver_defense,
        ),
    ];

    for (id, value) in substitutions {
        // Update in place when the hardcoded path emitted the record, so the
        // engine's own corpus-cited derivation prose survives and only the
        // number is re-pointed. `CharacterSheet.tsx` renders `detail` verbatim
        // as a rules citation, so replacing it with adapter-authored prose
        // would manufacture a second, unverified source of rules text -- the
        // hand-authored-rules-data debt `no-stub-mvp-doctrine.md` forbids.
        if let Some(existing) = corpus_receipt
            .base
            .explanations
            .iter_mut()
            .find(|explanation| explanation.id == id)
        {
            existing.value = value;
            continue;
        }
        // The hardcoded path is blocked (a loadout it does not recognize) but
        // this widened one computed. Emitting the record here is the only way
        // the cell reaches the sheet at all; the detail says plainly which path
        // produced it and which terms it contains, rather than borrowing prose
        // that describes a different formula.
        corpus_receipt
            .base
            .explanations
            .push(ComputationExplanation {
                id: id.to_owned(),
                value,
                detail: format!(
                    "{id} = {value}, computed by the corpus-aware combat baseline \
                     (pilot_compute_corpus::compute_combat_baseline_from_corpus) for this \
                     character's actual resolved equipment loadout. The fixed-posture path \
                     (pilot_compute::compute_combat_baseline) did not recognize this loadout and \
                     emitted no record of its own, so its derivation prose is deliberately not \
                     reused here -- it describes a different formula"
                ),
            });
    }

    // Armor Class keeps the row the fixed-posture path wrote, whose prose names its terms. That path
    // refuses armor it holds no numbers for, and the sheet reads this one, so the row is written here
    // then. The melee row is never this path's: its sum holds weapon terms (ruling Q-E1.7-1), and the
    // caller writes the line from `baseline_attack_rows`.
    let corpus_detail = |id: &str, value: i16| {
        format!(
            "{id} = {value}, computed by the corpus-aware combat baseline \
             (pilot_compute_corpus::compute_combat_baseline_from_corpus) for this \
             character's actual resolved equipment loadout"
        )
    };
    // SD-40 E2.7: the Armor Class row and its seven parts are the number the sheet prints
    // (`PilotDefenseViewModel.baseline_armor_class = combat.armor_class`). The fixed path's row and
    // parts stay, verbatim, when its sum is this one. A worn item it does not read (a Ring of
    // Protection beside the Chain Shirt) makes its sum another number: the row then says this path's
    // value and the parts are this path's, so 10 + the parts is the Armor Class on the sheet.
    let id = "defense.baseline_armor_class";
    let explanations = &mut corpus_receipt.base.explanations;
    match explanations.iter_mut().find(|explanation| explanation.id == id) {
        Some(row) if row.value == combat.armor_class => return,
        Some(row) => {
            row.value = combat.armor_class;
            row.detail = corpus_detail(id, combat.armor_class);
        }
        None => explanations.push(ComputationExplanation {
            id: id.to_owned(),
            value: combat.armor_class,
            detail: corpus_detail(id, combat.armor_class),
        }),
    }
    explanations.retain(|explanation| !explanation.id.starts_with("defense.armor_class."));
    let at = explanations.iter().position(|explanation| explanation.id == id).map_or(explanations.len(), |row| row + 1);
    explanations.splice(at..at, combat.armor_class_parts.explanations());
}

/// Shared load -> recompute -> re-save -> return-envelope tail for every
/// `mutate_saved_character` operation: applies `mutate` to the loaded
/// envelope's `CharacterInput`, recomputes via the real engine, and either
/// re-saves and returns `Saved` or leaves the on-disk envelope untouched and
/// returns `Blocked`. Never persists an unproven build — mirrors
/// `create_character`/`clone_character`'s own invariant. `mutate` receives
/// only the `CharacterInput`, so it cannot smuggle in a different `saved_at`
/// or bypass the recompute gate.
///
/// **SD-25 carry-forward register A5** (operator-confirmed 2026-07-21,
/// `decisions.md §11`): every successful call now also advances
/// `envelope.revision_id` (and `latest_authoritative_revision_ref`) to a
/// freshly minted `{character_id}.rev.N`, not just `saved_at` — folded in
/// as part of this extraction per the operator's explicit approval. Every
/// command routed through this function (`level_up_character`,
/// `add_equipment_selection`, `add_spell_selection`, and `appendToCharacter`
/// via `characterHub::appendToCharacter`, which calls this same function)
/// now advances the counter on every mutating call, not just
/// `reSaveCharacter`.
///
/// `pub(crate)` (rather than private) so `characterHub::appendToCharacter`
/// (SD-24 Epic 7, Criterion 7.1) can reuse this module's own
/// load -> mutate -> recompute -> re-save -> return-envelope invariant
/// instead of re-deriving it a second time — re-exported at
/// `crate::character_hub::mutate_saved_character_at_root` so that file's
/// existing `character_hub::mutate_saved_character_at_root(...)` call site
/// keeps resolving unchanged.
pub(crate) fn mutate_saved_character_at_root(
    root: &Path,
    saved_at: &str,
    mutate: impl FnOnce(&mut CharacterInput),
) -> Result<CreateCharacterResponse, String> {
    mutate_saved_character_admitting_at_root(root, saved_at, Vec::new(), mutate)
}

/// [`mutate_saved_character_at_root`] for a change a command has already found the rules refuse:
/// `admitted` is saved beside it, in the same breath.
pub(crate) fn mutate_saved_character_admitting_at_root(
    root: &Path,
    saved_at: &str,
    admitted: Vec<AdmittedRecordDto>,
    mutate: impl FnOnce(&mut CharacterInput),
) -> Result<CreateCharacterResponse, String> {
    mutate_saved_character_gated_at_root(root, saved_at, mutate, |_| Ok(admitted))
}

/// [`mutate_saved_character_at_root`], with one more check over the state the change would leave:
/// `gate` reads the same computation the save would rest on. Its `Err` is a refusal and nothing is
/// written; its `Ok` is what the change lets in under an override.
pub(crate) fn mutate_saved_character_gated_at_root(
    root: &Path,
    saved_at: &str,
    mutate: impl FnOnce(&mut CharacterInput),
    gate: impl FnOnce(&CorpusPilotReceipt) -> Result<Vec<AdmittedRecordDto>, DiagnosticDto>,
) -> Result<CreateCharacterResponse, String> {
    let mut envelope = SavedCharacterStore::load(root).map_err(|err| err.message)?;
    let before = envelope.character_input.clone();

    mutate(&mut envelope.character_input);

    // The load the sheet prints for the changed character, held while this computes, or the
    // response's Armor Class would read another (as Recompute holds it).
    let mut sheet_input = envelope.character_input.clone();
    crate::character_custom::WornItemBonuses::at_root(root, &sheet_input, corpus_fixture_bundle()).raise_abilities(&mut sheet_input);
    let _sheet_load = crate::character_hub::sheet_load_at_root(root, &sheet_input)
        .ok()
        .map(codex::rules_core::encumbrance::SheetLoad::hold);
    let (snapshot, corpus_receipt) =
        match resolve_unified_pilot_snapshot(&envelope.character_input, corpus_fixture_bundle()) {
            Ok(result) => result,
            Err(diagnostics) => {
                return Ok(CreateCharacterResponse::Blocked {
                    diagnostics: map_diagnostics_dto(&diagnostics),
                });
            }
        };
    let admitted = match gate(&corpus_receipt) {
        Ok(admitted) => admitted,
        Err(diagnostic) => return Ok(CreateCharacterResponse::Blocked { diagnostics: vec![diagnostic] }),
    };

    let next_revision_id =
        next_mutation_revision_id(&envelope.character_id, &envelope.revision_id);
    envelope.revision_id = next_revision_id.clone();
    envelope.latest_authoritative_revision_ref = next_revision_id;
    envelope.saved_at = saved_at.to_owned();

    let ledger = ledger_after_change_at_root(root, &before, &envelope.character_input, admitted)?;
    crate::character_hub::save_and_mirror(&envelope, root)?;
    if let Some(ledger) = ledger {
        write_character_ledger_at_root(root, &ledger)?;
    }

    Ok(CreateCharacterResponse::Saved {
        summary: Box::new(summarize_envelope(&envelope)),
        snapshot: Box::new(map_snapshot_dto(&snapshot)),
        corpus_derived: Box::new(map_corpus_derived_dto(&corpus_receipt.corpus_derived, &envelope.character_input.chosen.equipment_selections)),
        starting_wealth_note: None,
        mirror_warnings: crate::character_hub::mirror_warnings_at_root(root),
    })
}

/// Increments `class_id`'s level by 1 on the given `CharacterInput`, or
/// adds a new level-1 entry for `class_id` if the character has none yet
/// (the multiclass "dip" case). Every other field is untouched.
pub fn apply_level_up(character_input: &mut CharacterInput, class_id: &str) {
    if let Some(class_level) = character_input
        .chosen
        .class_levels
        .iter_mut()
        .find(|class_level| class_level.class_id == class_id)
    {
        class_level.level = class_level.level.saturating_add(1);
    } else {
        character_input.chosen.class_levels.push(CharacterClassLevel {
            class_id: class_id.to_owned(),
            level: 1,
        });

        // SD-36 F4a: a class ADDED at level-up records its canonical seeds at
        // its new level (1) through the one seed table
        // (`class_seeds::canonical_seeds_for`) creation reads -- never a copy
        // of its own. This branch runs only the first time `class_id` joins
        // `class_levels` (a class already held takes the increment branch
        // above), so a seed is never recorded twice (which would break, e.g.,
        // `wizard_has_canonical_specialization_selections`'s exact-2
        // opposed-schools count). Before F4a only Wizard, Monk and Arcanist
        // were seeded here, so a Fighter dipping Cavalier, Inquisitor or
        // Oracle blocked on the added class's own choice line
        // (`apply_level_up_seeds_an_added_class_the_way_the_census_mix_does`).
        let class_slug = class_id.strip_prefix("class:").unwrap_or(class_id);
        let (choices, spells) = canonical_seeds_for(class_slug, 1);
        character_input.chosen.selected_choices.extend(choices);
        character_input.chosen.spells_selected.extend(spells);
    }
}

/// Applies one level-up's full choice set on top of `apply_level_up`:
/// appends any additional chosen options (e.g. a hit-die roll record or a
/// feat pick at a feat-gaining level) and, when the caller supplies a full
/// skill-allocation set, replaces `chosen.skill_allocations` wholesale.
///
/// Hit-die-roll and feat-pick choices are modeled as generic
/// `SelectedChoice { choice_set_id, selection_id }` entries — this crate's
/// existing extensible convention for player choices (see
/// `compose_character_input`'s own `choice:level_1_character_feat` /
/// `choice:human_ability_bonus` entries and `pilot_compute.rs`'s
/// `choice_selection` reader) — rather than new dedicated fields on
/// `ChosenCharacterState`. That struct is constructed as a literal at
/// dozens of call sites across this crate's own test suite; adding a
/// required field there would break every one of them for a v0.6 task
/// scoped to persistence, not a rules_core schema change.
///
/// `skill_allocations: None` leaves the character's existing allocations
/// untouched (distinct from `apply_set_skill_allocations`'s own always-
/// replace contract, since a level-up's skill-points step is optional here
/// — the caller may choose to persist skill allocations via the dedicated
/// `set_skill_allocations` command instead).
///
/// Every `SelectedChoice.choice_set_id` must have exactly one colon (two
/// colon-segments, e.g. `"choice:level_2_hit_points"`) and every
/// `selection_id` at least one colon (e.g. `"hp:average"`,
/// `"feat:cleave"`) — `SavedCharacterStore::save`'s own
/// `validate_character_input` enforces this grammar so every choice
/// round-trips through the on-disk fixture format; a caller (or its Tauri
/// wrapper) that violates it fails honestly at save time rather than
/// producing a silently-truncated record.
pub fn apply_level_up_choices(
    character_input: &mut CharacterInput,
    class_id: &str,
    additional_choices: Vec<SelectedChoice>,
    skill_allocations: Option<Vec<SkillAllocation>>,
) {
    apply_level_up(character_input, class_id);
    character_input.chosen.selected_choices.extend(additional_choices);
    if let Some(allocations) = skill_allocations {
        apply_set_skill_allocations(character_input, allocations);
    }
}

/// `level_up_character`'s real implementation: load -> mutate -> recompute
/// -> re-save -> return envelope. Split out from the `#[tauri::command]`
/// wrapper in `character_hub.rs` so it is unit-testable against a real
/// `SavedCharacterStore` fixture without an `AppHandle`.
///
/// Mirrors `create_character`/`clone_character`'s "never persist an
/// unproven build" invariant: if the leveled-up build does not reach
/// `Computed` (e.g. leveling past the range the compute engine currently
/// supports), the saved character on disk is left exactly as it was and
/// `Blocked` is returned with the real diagnostics — the mutation is never
/// silently applied on disk when the recompute fails.
pub(crate) fn level_up_character_at_root(
    root: &Path,
    class_id: &str,
    additional_choices: Vec<SelectedChoice>,
    skill_allocations: Option<Vec<SkillAllocation>>,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    let admitted = match class_alignment_gate_at_root(root, class_id) {
        Ok(admitted) => admitted,
        Err(diagnostic) => return Ok(CreateCharacterResponse::Blocked { diagnostics: vec![diagnostic] }),
    };
    mutate_saved_character_admitting_at_root(root, saved_at, admitted, |character_input| {
        apply_level_up_choices(character_input, class_id, additional_choices, skill_allocations);
    })
}

/// Appends one entry to `chosen.equipment_selections`. `equipped_or_active`
/// is derived from `active_state` (matching `EquipmentSelection`'s own doc
/// comment: the flag is a backward-compatible projection of the state, not
/// an independent choice) — true only for `ActiveState::EquippedActive`.
/// Every other field is untouched.
pub fn apply_add_equipment_selection(
    character_input: &mut CharacterInput,
    item_id: &str,
    active_state: ActiveState,
) {
    character_input.chosen.equipment_selections.push(EquipmentSelection {
        item_id: item_id.to_owned(),
        equipped_or_active: active_state == ActiveState::EquippedActive,
        active_state,
        applied_modifiers: Vec::new(),
    });
}

/// `add_equipment_selection`'s real implementation — see
/// `mutate_saved_character_at_root` for the shared
/// load -> mutate -> recompute -> re-save -> return-envelope semantics.
pub(crate) fn add_equipment_selection_at_root(
    root: &Path,
    item_id: &str,
    active_state: ActiveState,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    let gate = load_gate_at_root(root, item_id, 0, Vec::new());
    mutate_saved_character_gated_at_root(
        root,
        saved_at,
        |character_input| apply_add_equipment_selection(character_input, item_id, active_state),
        gate,
    )
}

/// v0.6 alpha swarm items 1+27 sub-task 6: appends `modifier_item_id` onto
/// the `applied_modifiers` list of the `equipment_selections` entry whose
/// `item_id` matches `item_id` -- mirrors PCGen's own single-entry
/// `CUSTOMIZATION:EQMOD=` convention (an applied equipmod has no separate
/// top-level selection of its own), same as
/// `character_input::EquipmentSelection`'s own doc comment describes.
/// Returns `false` (no mutation) when no selection matches `item_id` --
/// the caller (`attach_equipment_modifier_at_root`) checks this before
/// charging any money, so a not-found target never silently no-ops after
/// a real charge.
pub fn apply_attach_equipment_modifier(
    character_input: &mut CharacterInput,
    item_id: &str,
    modifier_item_id: &str,
) -> bool {
    let selections = &mut character_input.chosen.equipment_selections;
    let Some(index) = first_copy_in_hand(selections, |selection| selection.item_id == item_id) else {
        return false;
    };
    selections[index].applied_modifiers.push(modifier_item_id.to_owned());
    true
}

/// The first selection `names_it` accepts, one the character has with them before one left behind.
/// For a caller that names an item and not a copy, whose copies the player can see only by state.
pub(crate) fn first_copy_in_hand(selections: &[EquipmentSelection], names_it: impl Fn(&EquipmentSelection) -> bool) -> Option<usize> {
    selections
        .iter()
        .position(|selection| names_it(selection) && selection.active_state != ActiveState::Absent)
        .or_else(|| selections.iter().position(names_it))
}

/// Appends one entry to `chosen.spells_selected`. Every other field is
/// untouched.
pub fn apply_add_spell_selection(
    character_input: &mut CharacterInput,
    spell_id: &str,
    source_class_id: &str,
    acquisition_mode: AcquisitionMode,
) {
    character_input.chosen.spells_selected.push(SpellSelection {
        spell_id: spell_id.to_owned(),
        source_class_id: source_class_id.to_owned(),
        acquisition_mode,
    });
}

/// Appends one entry to `chosen.selected_feats`. Every other field is
/// untouched.
pub fn apply_add_feat_selection(character_input: &mut CharacterInput, feat_id: &str) {
    character_input.chosen.selected_feats.push(feat_id.to_owned());
}

/// Appends a chooser feat together with the target it names, recording the
/// target as a real `SelectedChoice` under the feat's own Mechanism-B
/// contract.
///
/// Returns an error rather than silently degrading in the two cases that
/// would otherwise produce a feat the engine cannot read: a target given for
/// a feat that takes none, and a blank target. Both mean the caller and the
/// rules disagree about the feat, and quietly dropping the target would
/// leave a character that looks configured and computes as though it were
/// not.
///
/// The prefix and choice-set id are read from
/// [`feat_effects::chooser_contract_for_feat`] rather than assembled here,
/// so this cannot drift from the producers that consume the result.
pub fn resolve_feat_target_choice(
    feat_id: &str,
    target: Option<&str>,
) -> Result<Option<SelectedChoice>, String> {
    let Some(raw) = target else {
        // No target given. Legitimate for an ordinary feat, and also for a
        // chooser feat whose target has not been named yet -- the engine
        // grounds nothing for it and the sheet reports it as untargeted.
        return Ok(None);
    };
    if raw.trim().is_empty() {
        return Err(format!(
            "{feat_id} was given an empty target; a chooser feat needs a real target or none at all"
        ));
    }
    let Some(contract) = feat_effects::chooser_contract_for_feat(feat_id) else {
        return Err(format!(
            "{feat_id} takes no chosen target, but '{raw}' was supplied"
        ));
    };
    Ok(Some(SelectedChoice {
        choice_set_id: contract.choice_set_id.to_owned(),
        selection_id: format!("{}{}", contract.selection_prefix, raw.trim()),
    }))
}

/// Appends the feat and, when one was resolved, the choice recording its
/// target.
pub fn apply_add_feat_selection_with_target(
    character_input: &mut CharacterInput,
    feat_id: &str,
    target_choice: Option<SelectedChoice>,
) {
    if let Some(choice) = target_choice {
        character_input.chosen.selected_choices.push(choice);
    }
    apply_add_feat_selection(character_input, feat_id);
}

/// `add_feat_selection`'s real implementation — see
/// `mutate_saved_character_at_root` for the shared
/// load -> mutate -> recompute -> re-save -> return-envelope semantics.
pub(crate) fn add_feat_selection_at_root(
    root: &Path,
    feat_id: &str,
    target: Option<&str>,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    add_feat_selection_admitting_at_root(root, feat_id, target, saved_at, Vec::new())
}

/// [`add_feat_selection_at_root`] for a feat the rules refuse and an override let in.
pub(crate) fn add_feat_selection_admitting_at_root(
    root: &Path,
    feat_id: &str,
    target: Option<&str>,
    saved_at: &str,
    admitted: Vec<AdmittedRecordDto>,
) -> Result<CreateCharacterResponse, String> {
    // Resolve before mutating: `mutate_saved_character_at_root` takes an
    // infallible closure, so a rejected target must surface as an error here
    // rather than as a silently feat-only save.
    let target_choice = resolve_feat_target_choice(feat_id, target)?;

    mutate_saved_character_admitting_at_root(root, saved_at, admitted, |character_input| {
        apply_add_feat_selection_with_target(character_input, feat_id, target_choice.clone());
    })
}

/// `add_spell_selection`'s real implementation — see
/// `mutate_saved_character_at_root` for the shared
/// load -> mutate -> recompute -> re-save -> return-envelope semantics.
pub(crate) fn add_spell_selection_at_root(
    root: &Path,
    spell_id: &str,
    source_class_id: &str,
    acquisition_mode: AcquisitionMode,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    add_spell_selection_by_way_at_root(root, spell_id, source_class_id, acquisition_mode, SpellWayIn::Add, saved_at)
}

/// [`add_spell_selection_at_root`] for a spell that goes into a spellbook by `way_in`.
pub(crate) fn add_spell_selection_by_way_at_root(
    root: &Path,
    spell_id: &str,
    source_class_id: &str,
    acquisition_mode: AcquisitionMode,
    way_in: SpellWayIn,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    let learned = acquisition_mode == AcquisitionMode::Known;
    add_spell_by_way_at_root(root, spell_id, source_class_id, learned, way_in, |source| {
        mutate_saved_character_at_root(root, saved_at, |character_input| {
            apply_add_spell_selection(character_input, spell_id, source, acquisition_mode);
        })
    })
}

/// The spellbook's two ways in (`decisions.md §11a` of the abilities package) around the class-list
/// gate, for a spell learned (`learned`: known, or written into a spellbook). The "add" way is
/// refused past the class's per-level number and at a level the character cannot cast yet; the
/// "copy" way is not, and its row in the ledger says so once the save has written it. A caster who
/// knows spells is held to its count by the engine's known-spell rule, either way.
fn add_spell_by_way_at_root(
    root: &Path,
    spell_id: &str,
    source_class_id: &str,
    learned: bool,
    way_in: SpellWayIn,
    add: impl Fn(&str) -> Result<CreateCharacterResponse, String>,
) -> Result<CreateCharacterResponse, String> {
    let refused = |id: &str, message: String| CreateCharacterResponse::Blocked { diagnostics: vec![DiagnosticDto { id: id.to_owned(), message, claim_blocking: true }] };
    if learned && way_in == SpellWayIn::Add {
        let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
        if let Some((id, message)) = spellbook_add_refusal_at_root(root, &input, source_class_id, spell_id)? {
            return Ok(refused(id, message));
        }
    }
    let response = add_spell_under_overrides_at_root(root, spell_id, source_class_id, add)?;
    if learned && way_in == SpellWayIn::Copy && matches!(response, CreateCharacterResponse::Saved { .. }) {
        let held_as = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input.chosen.spells_selected;
        // A copy the class-list switch let in is held under the override's source, not the class's.
        let source = if held_as.iter().any(|spell| spell.spell_id == spell_id && spell.source_class_id == source_class_id) { source_class_id } else { OVERRIDE_SPELL_SOURCE };
        record_spell_copied_at_root(root, source, spell_id)?;
    }
    Ok(response)
}

/// The `source_class_id` of a spell the `spells_outside_class_list` override let in. It belongs to no
/// class's list, slots or known count, so the engine's per-class rules do not read it, and the record
/// itself says how the spell got here.
pub(crate) const OVERRIDE_SPELL_SOURCE: &str = "override:spells_outside_class_list";

/// Why `class_id` cannot hold this spell at all, whatever its level: off its list, or a class that
/// does not cast. A class whose list was never ingested has nothing to refuse from.
fn spell_outside_class_list(class_id: &str, spell_id: &str) -> Option<String> {
    use crate::class_spell_levels::{build_class_spell_levels, SpellcastingStatus};
    let answer = build_class_spell_levels(&[class_id.to_owned()]).classes.pop()?;
    if answer.spellcasting == SpellcastingStatus::NonCaster {
        let class_name = class_id.strip_prefix("class:").unwrap_or(class_id);
        return Some(format!("a {class_name} does not cast spells, so no {class_name} can learn '{spell_id}'"));
    }
    codex::rules_core::pilot_compute::class_spell_membership_refusal(class_id, spell_id)
}

/// The spell add path's gate. Flag off, a spell outside the class's list is refused here for every
/// class, where the engine only checks the classes with a known-spell rule. Flag on, the same spell
/// is saved under [`OVERRIDE_SPELL_SOURCE`]; a spell on the list is saved as the class's own, and the
/// engine's rules for that class (the known count) still refuse it: the flag is about the list, not
/// the count. `add` does the save for a given source class.
fn add_spell_under_overrides_at_root(
    root: &Path,
    spell_id: &str,
    source_class_id: &str,
    add: impl Fn(&str) -> Result<CreateCharacterResponse, String>,
) -> Result<CreateCharacterResponse, String> {
    let admitted = custom_or_empty(root).overrides.spells_outside_class_list;
    let outside = spell_outside_class_list(source_class_id, spell_id);
    match (admitted, outside) {
        (false, Some(message)) => Ok(CreateCharacterResponse::Blocked {
            diagnostics: vec![DiagnosticDto { id: "spell.outside_class_list".to_owned(), message, claim_blocking: true }],
        }),
        (_, None) => add(source_class_id),
        (true, Some(_)) => add(OVERRIDE_SPELL_SOURCE),
    }
}

/// Appends BOTH a `Known` and a `Prepared` entry for the same spell, in one
/// mutation (v0.6 alpha swarm, item 3 / the Wizard spellbook bootstrap fix).
///
/// `unmet_wizard_spellbook_conditions` requires a non-empty recorded
/// (`Known`) set AND a non-empty prepared (`Prepared`) set simultaneously
/// to reach `Computed`. `add_spell_selection` only ever appends one
/// `SpellSelection` (one spell, one mode) per call, and
/// `mutate_saved_character_at_root` discards any mutation that doesn't
/// independently reach `Computed` -- so a `Known`-only call is Blocked
/// (nothing `Prepared` yet) and discarded, and a `Prepared`-only call is
/// *also* Blocked (the prepared spell isn't in the still-empty recorded
/// set, since the first call never persisted) and discarded. Every UI path
/// -- creation or level-up -- was structurally stuck at zero spells
/// regardless of call order. This function breaks that bootstrap deadlock
/// by satisfying both conditions in the same atomic mutation.
///
/// Once a character has at least one spell recorded and prepared this way,
/// the plain `apply_add_spell_selection`/`add_spell_selection_at_root`
/// (either mode) work exactly as before for every subsequent spell --
/// learning more known spells or re-preparing an already-known spell
/// doesn't violate any exactness check on its own. This function exists
/// only to cross that first-spell threshold; it is not a replacement for
/// `add_spell_selection`.
pub fn apply_record_and_prepare_spell_selection(
    character_input: &mut CharacterInput,
    spell_id: &str,
    source_class_id: &str,
) {
    apply_add_spell_selection(character_input, spell_id, source_class_id, AcquisitionMode::Known);
    apply_add_spell_selection(character_input, spell_id, source_class_id, AcquisitionMode::Prepared);
}

/// `record_and_prepare_spell_selection`'s real implementation — see
/// `apply_record_and_prepare_spell_selection`'s own doc comment for why
/// this exists alongside (not instead of) `add_spell_selection_at_root`.
pub(crate) fn record_and_prepare_spell_selection_at_root(
    root: &Path,
    spell_id: &str,
    source_class_id: &str,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    record_and_prepare_spell_selection_by_way_at_root(root, spell_id, source_class_id, SpellWayIn::Add, saved_at)
}

/// [`record_and_prepare_spell_selection_at_root`] for a spell that goes into the spellbook by `way_in`.
pub(crate) fn record_and_prepare_spell_selection_by_way_at_root(
    root: &Path,
    spell_id: &str,
    source_class_id: &str,
    way_in: SpellWayIn,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    add_spell_by_way_at_root(root, spell_id, source_class_id, true, way_in, |source| {
        mutate_saved_character_at_root(root, saved_at, |character_input| {
            apply_record_and_prepare_spell_selection(character_input, spell_id, source);
        })
    })
}

/// Replaces `chosen.skill_allocations` wholesale with the caller's full
/// allocation set. Unlike equipment/spell selections (which append one
/// entry at a time), the skill-allocation dialog always sends its complete
/// draft on accept (v0.6 alpha swarm, task 2), so persistence must replace
/// the whole set rather than append to it.
pub fn apply_set_skill_allocations(
    character_input: &mut CharacterInput,
    skill_allocations: Vec<SkillAllocation>,
) {
    character_input.chosen.skill_allocations = skill_allocations;
}

/// `set_skill_allocations`'s real implementation — see
/// `mutate_saved_character_at_root` for the shared
/// load -> mutate -> recompute -> re-save -> return-envelope semantics.
pub(crate) fn set_skill_allocations_at_root(
    root: &Path,
    skill_allocations: Vec<SkillAllocation>,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
    let custom = crate::character_custom::load_character_custom_at_root(root)?;
    let ranks: i64 = skill_allocations.iter().map(|allocation| i64::from(allocation.ranks)).sum();
    if let Some(total) = skill_point_total(&input, &custom).filter(|total| ranks > *total) {
        return Ok(CreateCharacterResponse::Blocked {
            diagnostics: vec![DiagnosticDto {
                id: "skill.points_over_total".to_owned(),
                message: format!("{ranks} skill ranks are more than the {total} skill points this character has; a skill_points grant on the Custom tab adds more"),
                claim_blocking: true,
            }],
        });
    }
    mutate_saved_character_at_root(root, saved_at, |character_input| {
        apply_set_skill_allocations(character_input, skill_allocations);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character_hub::AbilityScoresDto;
    use codex::saved_character::{
        SavedCharacterEnvelope, SavedCharacterRevisionKind, CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
    };
    use std::path::PathBuf;

    const TEST_SAVED_AT: &str = "2026-07-21T00:00:00Z";
    const GAME_SYSTEM_ID: &str = "pf1";
    const FIGHTER_CLASS_ID: &str = "class:fighter";
    const WIZARD_CLASS_ID: &str = "class:wizard";

    // ----- SD-40 E2.7: the Armor Class's seven parts on the load response -----

    /// The Armor Class row, the snapshot's Armor Class (what the sheet prints) and the seven
    /// `defense.armor_class.*` rows in print order, after asserting `10 + Σ parts` is both.
    fn armor_class_parts_hold(case: &str, sheet: &crate::character_hub::LoadSavedCharacterResponse) -> (i16, Vec<(String, i16)>) {
        let row = sheet.explanations.iter().find(|row| row.id == "defense.baseline_armor_class").unwrap_or_else(|| panic!("{case}: the AC row"));
        let printed = sheet.snapshot.as_ref().unwrap_or_else(|| panic!("{case}: a snapshot")).baseline_armor_class;
        let parts: Vec<(String, i16)> =
            sheet
                .explanations
                .iter()
                .filter(|row| row.id.starts_with("defense.armor_class.") && row.id != codex::rules_core::pilot_compute::ARMOR_CLASS_BASE_ROW_ID)
                .map(|row| (row.id.clone(), row.value))
                .collect();
        let ids: Vec<&str> = parts.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, codex::rules_core::pilot_compute::ArmorClassPart::ALL.map(|part| part.id()), "{case}: eight parts, once each");
        let total = 10 + parts.iter().map(|(_, value)| value).sum::<i16>();
        assert_eq!((total, total), (row.value, printed), "{case}: 10 + {parts:?} is the AC row and the printed AC");
        (printed, parts)
    }

    fn part(parts: &[(String, i16)], name: &str) -> i16 {
        parts.iter().find(|(id, _)| id == &format!("defense.armor_class.{name}")).map(|(_, value)| *value).expect("the part")
    }

    #[test]
    #[ignore = "slow"]
    fn armor_class_parts_sum_to_the_armor_class_for_every_seed_and_probe() {
        use crate::character_hub::{
            adjust_character_money_at_root, load_saved_character_at_root, purchase_equipment_priced_at_root, seed_default_characters_at, PriceMode,
            PurchaseEquipmentResponse,
        };
        use crate::equipment_catalog::{list_market, MarketCategory, MarketFilter};
        use codex::saved_character::local_store::SavedCharacterStore;

        let app_data = tempdir("armor-class-parts");
        seed_default_characters_at(&app_data, "0.0.0-test").expect("starter seeding succeeds");
        let root = |id: &str| app_data.join("characters").join(id);
        let ids = ["00000000-0000-0000-0000-000000000001", "00000000-0000-0000-0000-000000000002", "00000000-0000-0000-0000-000000000003"];
        let mut seeds = Vec::new();
        for (name, id) in ["aldric", "elowen", "tomas"].into_iter().zip(ids) {
            let sheet = load_saved_character_at_root(&root(id)).expect("the seed loads");
            seeds.push(armor_class_parts_hold(name, &sheet));
        }
        let (aldric_ac, aldric) = &seeds[0];
        assert_eq!(
            (part(aldric, "armor"), part(aldric, "dexterity"), part(aldric, "misc"), part(aldric, "deflection"), part(aldric, "dodge")),
            (4, 1, 0, 0, 1),
            "Aldric: Chain Shirt +4, Dex +1, Dodge +1 in its own part: {aldric:?}"
        );

        // E2.MC's probe: a Ring of Protection +1 bought from the Market and worn.
        let ringed = root(ids[0]);
        adjust_character_money_at_root(&ringed, 1_000_000).expect("funds for the Market");
        let filter = MarketFilter { category: MarketCategory::MagicItem, name_contains: Some("Ring of Protection +1".to_owned()), book: None };
        let shelf = list_market(filter).entries;
        let row = shelf.iter().find(|row| row.entry.name == "Ring of Protection +1" && row.entry.cost_gp.is_some()).expect("the Market sells the ring");
        let bought = purchase_equipment_priced_at_root(&ringed, &row.entry.key, ActiveState::EquippedActive, "2026-11-11T00:00:00Z", PriceMode::Standard)
            .expect("the purchase runs");
        assert!(matches!(bought, PurchaseEquipmentResponse::Purchased { .. }), "{bought:?}");
        // A purchase lands Carried (SD-41 `decisions.md §10`); worn by a move.
        crate::character_hub::set_equipment_active_state_at_root(&ringed, &row.entry.key, ActiveState::EquippedActive, "2026-11-11T00:00:01Z").expect("worn");
        let (ring_ac, ring) = armor_class_parts_hold("aldric + Ring of Protection +1", &load_saved_character_at_root(&ringed).expect("loads"));
        assert_eq!((ring_ac, part(&ring, "deflection"), part(&ring, "armor")), (aldric_ac + 1, 1, 4), "{ring:?}");

        // Aldric with no armor: the ringed Aldric with the Chain Shirt taken off. The fixed path
        // refuses a ring with no Chain Shirt and writes no row; this path writes it.
        let bare = root(ids[1]);
        let mut envelope = SavedCharacterStore::load(&root(ids[0])).expect("Aldric's envelope");
        let shirt = envelope.character_input.chosen.equipment_selections.iter_mut().find(|selection| selection.item_id == "item:chain_shirt").expect("worn");
        shirt.active_state = ActiveState::Absent;
        shirt.equipped_or_active = false;
        std::fs::remove_dir_all(&bare).expect("clears a root for the bare copy");
        SavedCharacterStore::save(&envelope, &bare).expect("the bare copy saves");
        let (bare_ac, bare_parts) = armor_class_parts_hold("aldric, no armor", &load_saved_character_at_root(&bare).expect("loads"));
        assert_eq!((bare_ac, part(&bare_parts, "armor"), part(&bare_parts, "deflection")), (aldric_ac - 4 + 1, 0, 1), "{bare_parts:?}");
        std::fs::remove_dir_all(&app_data).ok();
    }

    fn tempdir(label: &str) -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "codex-pf1-adapter-{label}-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("temp dir should be creatable");
        path
    }

    fn request_for(character_id: &str, level: u8) -> CreateCharacterRequest {
        CreateCharacterRequest {
            character_id: character_id.to_owned(),
            display_label: "Pf1Adapter Test Character".to_owned(),
            race_id: "race:human".to_owned(),
            class_id: FIGHTER_CLASS_ID.to_owned(),
            level,
            ability_scores: AbilityScoresDto {
                strength: 16,
                dexterity: 14,
                constitution: 14,
                intelligence: 10,
                wisdom: 12,
                charisma: 8,
            },
            ability_bonus_target: "strength".to_owned(),
            selected_alternate_trait_keys: Vec::new(),
            companion_species: None,
            selected_traits: Vec::new(),
            trait_skill_choices: Vec::new(),
            additional_choices: Vec::new(),
            additional_levels: Vec::new(),
            hit_point_levels: Vec::new(),
            selected_feats: Vec::new(),
            skill_allocations: Vec::new(),
            selected_spells: Vec::new(),
            selected_equipment: Vec::new(),
            price_mode: crate::character_hub::PriceMode::Standard,
            saved_at: TEST_SAVED_AT.to_owned(),
        }
    }

    fn wizard_request_for(character_id: &str, level: u8) -> CreateCharacterRequest {
        CreateCharacterRequest { class_id: WIZARD_CLASS_ID.to_owned(), ..request_for(character_id, level) }
    }

    /// The casters with a spells-known table in `class_casting_tables` and no rule of their own class
    /// code that the hub can hold: the add one past the 1st-level known count is refused, the
    /// class-list switch does not lift it, and a `spells_known:<class>:1` grant admits it as the
    /// class's own spell. The Psychic Detective is an Investigator holding the archetype whose record
    /// carries `TEMPLATE:Psychic Detective` (the oracle gives the class no chassis of its own).
    /// Guardian Naga and Spirit Naga are classes only their own naga race may take: that naga holds
    /// its racial hit dice first, then the class levels. A Couatl, holding only its racial hit dice,
    /// casts as a Sorcerer/Cleric (Arcane) of the level its race grants (9: its 8 and the one level
    /// its one named spellcasting class adds).
    #[test]
    fn a_spell_past_the_known_count_of_a_tabled_caster_is_refused_the_class_list_switch_does_not_lift_it_and_a_spells_known_grant_does() {
        use crate::character_custom::{load_character_custom_at_root, save_character_custom_at_root, CustomGrantDto};
        use codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;
        const AT: &str = "2026-12-05T00:00:00Z";
        // (caster, the class the character takes, the archetype that makes it the caster, the class
        // level its table first opens 1st-level spells at: the Medium's at 4, the race when it is
        // not a Human).
        for (slug, host, archetype, level, race) in [
            ("summoner", "summoner", None, 1, None),
            ("medium", "medium", None, 4, None),
            ("mesmerist", "mesmerist", None, 1, None),
            ("occultist", "occultist", None, 1, None),
            ("psychic", "psychic", None, 1, None),
            ("spiritualist", "spiritualist", None, 1, None),
            ("psychic_detective", "investigator", Some("occult_adventures:class_feature:investigator_archetype_psychic_detective"), 1, None),
            ("guardian_naga", "guardian_naga", None, 12, Some("race:naga (guardian)")),
            ("spirit_naga", "spirit_naga", None, 10, Some("race:naga (spirit)")),
            ("sorcerer_cleric_arcane", "couatl_outsider", None, 12, Some("race:couatl")),
        ] {
            let class_id = format!("class:{slug}");
            let root = tempdir(&format!("known-count-{slug}"));
            let mut envelope = seed_envelope(&format!("known-count-{slug}"), level);
            let request = CreateCharacterRequest {
                race_id: race.unwrap_or("race:human").to_owned(),
                class_id: format!("class:{host}"),
                ability_scores: AbilityScoresDto { strength: 16, dexterity: 16, constitution: 16, intelligence: 16, wisdom: 16, charisma: 16 },
                ..request_for(&format!("known-count-{slug}"), level)
            };
            envelope.character_input = compose_character_input(&request);
            // A monster race holds its racial hit dice first, as creation gives them (once: the Couatl's host is them).
            if let Some((racial_class, hit_dice)) =
                race.and_then(codex::rules_core::pilot_compute::class_chassis_sheet_rules::racial_class_level).filter(|(racial_class, _)| *racial_class != format!("class:{host}"))
            {
                envelope.character_input.chosen.class_levels.insert(0, CharacterClassLevel { class_id: racial_class, level: hit_dice });
            }
            SavedCharacterStore::save(&envelope, &root).expect("save");
            if let Some(archetype) = archetype {
                let response = crate::abilities::add_ability_selection_at_root(&root, "archetype", archetype, AT).expect("the archetype add runs");
                assert!(matches!(response, CreateCharacterResponse::Saved { .. }), "{slug}: the {host} saves the archetype: {response:?}");
            }
            let held = |spell: &str| -> Vec<(String, AcquisitionMode)> {
                let input = SavedCharacterStore::load(&root).unwrap().character_input;
                input.chosen.spells_selected.into_iter().filter(|s| s.spell_id == spell).map(|s| (s.source_class_id, s.acquisition_mode)).collect()
            };

            let list = class_spell_list_entries(&class_id).unwrap_or_else(|| panic!("{slug}: the engine holds no spell list, so no spell of the class has a level to count"));
            let mut refused = None;
            for (spell, _) in list.iter().filter(|(_, spell_level)| *spell_level == 1) {
                if !held(spell).is_empty() {
                    continue;
                }
                match add_spell_selection_at_root(&root, spell, &class_id, AcquisitionMode::Known, AT).unwrap() {
                    CreateCharacterResponse::Saved { .. } => continue,
                    CreateCharacterResponse::Blocked { diagnostics } => {
                        refused = Some((spell.to_string(), diagnostics));
                        break;
                    }
                }
            }
            let (spell, diagnostics) = refused.unwrap_or_else(|| panic!("{slug}: every 1st-level spell was admitted"));
            assert!(diagnostics.iter().any(|d| d.message.contains("over-known")), "{slug}: one over is refused by the count: {diagnostics:?}");
            assert!(held(&spell).is_empty(), "{slug}: nothing saved");

            let mut custom = load_character_custom_at_root(&root).unwrap();
            custom.overrides.spells_outside_class_list = true;
            save_character_custom_at_root(&root, &custom, AT).expect("the switch saves");
            let response = add_spell_selection_at_root(&root, &spell, &class_id, AcquisitionMode::Known, AT).unwrap();
            assert!(matches!(response, CreateCharacterResponse::Blocked { .. }), "{slug}: the class-list switch does not admit a spell past the count: {response:?}");
            assert!(held(&spell).is_empty(), "{slug}: still nothing saved");

            custom.grants.push(CustomGrantDto { id: "grant-0".to_owned(), label: "Boon".to_owned(), target: format!("spells_known:{slug}:1"), value: 1, reason: String::new() });
            save_character_custom_at_root(&root, &custom, AT).expect("the grant saves");
            let response = add_spell_selection_at_root(&root, &spell, &class_id, AcquisitionMode::Known, AT).unwrap();
            assert!(matches!(response, CreateCharacterResponse::Saved { .. }), "{slug}: the grant admits it: {response:?}");
            assert_eq!(held(&spell), vec![(class_id.clone(), AcquisitionMode::Known)], "{slug}: held as the class's own known spell");
            std::fs::remove_dir_all(&root).ok();
        }
    }

    /// A monster class whose record names the one race that may take it (Guardian Naga: the Naga
    /// (Guardian)) is refused to every other race, alone, beside a Fighter level or beside another
    /// naga's racial hit dice, with that race named. Its own naga takes it beside its racial hit
    /// dice, on the class record's row, and the level-up picker offers it to that naga only.
    #[test]
    fn a_monster_class_is_refused_to_a_race_its_prerace_does_not_name() {
        use codex::rules_core::pilot_compute::class_chassis_sheet_rules;
        use codex::rules_core::pilot_compute::{compute_pilot_base_chassis, level_up_mix_blocker};
        const NOT_GRANTED: &str = "class_chassis.monster_class_not_granted";
        const GUARDIAN: &str = "class:guardian_naga";
        let input_of = |race: &str, levels: &[(&str, u8)]| -> CharacterInput {
            let mut input = compose_character_input(&CreateCharacterRequest { race_id: race.to_owned(), ..request_for("prerace", 1) });
            input.chosen.class_levels =
                levels.iter().map(|(class_id, level)| CharacterClassLevel { class_id: (*class_id).to_owned(), level: *level }).collect();
            input
        };

        for (race, levels) in [
            ("race:human", &[(GUARDIAN, 1)][..]),
            ("race:human", &[("class:fighter", 1), (GUARDIAN, 1)][..]),
            ("race:naga (spirit)", &[("class:aberration", 10), (GUARDIAN, 1)][..]),
        ] {
            let base = compute_pilot_base_chassis(&input_of(race, levels));
            let refusal = base.diagnostics.iter().find(|d| d.id == NOT_GRANTED);
            assert!(
                refusal.is_some_and(|d| d.claim_blocking && d.message.contains("bestiary:monster:naga_guardian")),
                "{race} {levels:?}: refused, naming the race the record requires: {:?}",
                base.diagnostics
            );
        }
        let mut leveled = input_of("race:human", &[("class:fighter", 1)]);
        apply_level_up(&mut leveled, GUARDIAN);
        let blocker = level_up_mix_blocker(&leveled, GUARDIAN).expect("the level-up into it is refused");
        assert_eq!(blocker.id, NOT_GRANTED, "{blocker:?}");

        // Its own naga: Aberration 12 (base attack 9) and Guardian Naga 4 (the record's row, x3/4: 3).
        let base = compute_pilot_base_chassis(&input_of("race:naga (guardian)", &[("class:aberration", 12), (GUARDIAN, 4)]));
        assert!(!base.diagnostics.iter().any(|d| d.claim_blocking && d.id.starts_with("class_chassis")), "{:?}", base.diagnostics);
        let row = class_chassis_sheet_rules::record("bestiary", "guardian_naga").and_then(|record| record.row_at(4)).expect("a row at 4");
        assert_eq!(row.base_attack_bonus, 3, "x3/4 of 4, by hand");
        assert_eq!(base.base_attack_bonus, 9 + row.base_attack_bonus);

        let offered = |input: &CharacterInput| {
            crate::character_hub::build_level_up_class_options(input)
                .expect("options")
                .add_base
                .into_iter()
                .find(|option| option.class_id == GUARDIAN)
        };
        let option = offered(&input_of("race:naga (guardian)", &[("class:aberration", 12)])).expect("offered to its naga");
        assert_eq!(option.blocker, None, "{option:?}");
        assert_eq!(offered(&input_of("race:human", &[("class:fighter", 1)])), None, "not offered to a Human");
        assert_eq!(offered(&input_of("race:naga (spirit)", &[("class:aberration", 10)])), None, "not offered to the other naga");
    }

    /// A psionic class's count of powers known is the engine's `<class>_manifesting.powers_known` row:
    /// a Psion 1 (Intelligence 16) knows 3 powers; the add of a 4th 1st-level power of its list is
    /// refused, the class-list switch does not lift it, and a `spells_known:psion:1` grant admits it.
    #[test]
    fn a_power_past_a_psions_known_count_is_refused_and_a_spells_known_grant_admits_it() {
        use crate::character_custom::{load_character_custom_at_root, save_character_custom_at_root, CustomGrantDto};
        use codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;
        const AT: &str = "2026-12-05T00:00:00Z";
        let class_id = "class:psion";
        let root = tempdir("known-count-psion");
        let mut envelope = seed_envelope("known-count-psion", 1);
        let request = CreateCharacterRequest {
            class_id: class_id.to_owned(),
            ability_scores: AbilityScoresDto { strength: 16, dexterity: 16, constitution: 16, intelligence: 16, wisdom: 16, charisma: 16 },
            ..request_for("known-count-psion", 1)
        };
        envelope.character_input = compose_character_input(&request);
        SavedCharacterStore::save(&envelope, &root).expect("save");
        let held = || SavedCharacterStore::load(&root).unwrap().character_input.chosen.spells_selected;
        let powers: Vec<&str> = class_spell_list_entries(class_id).expect("the psion's power list").into_iter().filter(|(_, level)| *level == 1).map(|(power, _)| power).collect();
        for power in &powers[..3] {
            let response = add_spell_selection_at_root(&root, power, class_id, AcquisitionMode::Known, AT).unwrap();
            assert!(matches!(response, CreateCharacterResponse::Saved { .. }), "{power}: within the count: {response:?}");
        }
        let fourth = powers[3];
        let CreateCharacterResponse::Blocked { diagnostics } = add_spell_selection_at_root(&root, fourth, class_id, AcquisitionMode::Known, AT).unwrap() else { panic!("a 4th power is refused") };
        assert!(diagnostics.iter().any(|d| d.message.contains("4 distinct powers known but only 3")), "{diagnostics:?}");
        assert_eq!(held().len(), 3, "nothing saved");

        let mut custom = load_character_custom_at_root(&root).unwrap();
        custom.overrides.spells_outside_class_list = true;
        save_character_custom_at_root(&root, &custom, AT).expect("the switch saves");
        let response = add_spell_selection_at_root(&root, fourth, class_id, AcquisitionMode::Known, AT).unwrap();
        assert!(matches!(response, CreateCharacterResponse::Blocked { .. }), "the class-list switch does not lift the count: {response:?}");

        custom.grants.push(CustomGrantDto { id: "grant-0".to_owned(), label: "Boon".to_owned(), target: "spells_known:psion:1".to_owned(), value: 1, reason: String::new() });
        save_character_custom_at_root(&root, &custom, AT).expect("the grant saves");
        let response = add_spell_selection_at_root(&root, fourth, class_id, AcquisitionMode::Known, AT).unwrap();
        assert!(matches!(response, CreateCharacterResponse::Saved { .. }), "the grant admits it: {response:?}");
        assert!(held().iter().any(|s| s.spell_id == fourth && s.source_class_id == class_id), "held as the psion's own power");
        std::fs::remove_dir_all(&root).ok();
    }

    /// SD-36 F4a (acceptance F4.3): the seeds `compose_character_input` records for a class are
    /// exactly `class_seeds::canonical_seeds_for`'s, for every census class at every level of
    /// its own sweep -- the adapter keeps no seed table of its own. A non-Human race and no
    /// caller choices, so the only other entries are the two fixed Fighter feat slots.
    #[test]
    fn compose_character_input_seeds_every_census_class_exactly_as_class_seeds_does() {
        let fixed = compose_character_input(&CreateCharacterRequest {
            race_id: "race:dwarf".to_owned(),
            ..request_for("seed-parity-base", 1)
        })
        .chosen
        .selected_choices;
        assert_eq!(fixed.len(), 2, "a Dwarf Fighter records only the two fixed feat slots: {fixed:?}");
        let entries = codex::rules_core::class_census::census();
        // 138 with technology_guide's Technomancer; 141 with the first book lane batch's 3 prestige classes.
        assert_eq!(entries.len(), 141, "census id count moved off 141");
        let mut mismatches = Vec::new();
        for entry in entries.values() {
            let slug = entry.class_id.strip_prefix("class:").expect("census ids are class:<slug>");
            for level in 1..=entry.max_level {
                let input = compose_character_input(&CreateCharacterRequest {
                    race_id: "race:dwarf".to_owned(),
                    class_id: entry.class_id.clone(),
                    ..request_for("seed-parity", level)
                });
                let (choices, spells) = canonical_seeds_for(slug, level);
                let mut expected = fixed.clone();
                expected.extend(choices);
                if input.chosen.selected_choices != expected || input.chosen.spells_selected != spells {
                    mismatches.push(format!(
                        "{} {level}: adapter {:?} / {:?} vs class_seeds {:?} / {:?}",
                        entry.class_id,
                        &input.chosen.selected_choices[fixed.len().min(input.chosen.selected_choices.len())..],
                        input.chosen.spells_selected,
                        &expected[fixed.len()..],
                        spells
                    ));
                }
            }
        }
        assert!(mismatches.is_empty(), "{} class-level seed mismatch(es):\n{}", mismatches.len(), mismatches.join("\n"));
    }

    /// SD-27 `decisions.md §28` defect 1, reproduced exactly as it was measured
    /// on screen: a Fighter 1 with STR 14, DEX 18, wearing the Chain Shirt and
    /// carrying Weapon Focus. Only `race_id` varies between the Small and
    /// Medium cases below, so creature size is the single independent variable.
    fn measured_screen_build(character_id: &str, race_id: &str) -> CreateCharacterRequest {
        CreateCharacterRequest {
            race_id: race_id.to_owned(),
            ability_scores: AbilityScoresDto {
                strength: 14,
                dexterity: 18,
                constitution: 14,
                intelligence: 10,
                wisdom: 12,
                charisma: 8,
            },
            ..request_for(character_id, 1)
        }
    }

    /// The six cells, read the way the desktop sheet reads them: Armor Class
    /// and the melee attack bonus off the `PilotSnapshot`, and touch AC /
    /// flat-footed AC / CMB / CMD off the explanation records that travel to
    /// the UI on `LoadSavedCharacterResponse.explanations`.
    ///
    /// `extra_feats` are pushed onto the composed input's `selected_feats`
    /// exactly as a feat-picker grant would land there. `create_character`
    /// seeds no dodge-typed feat (the creation-seed honesty fix removed the
    /// Dodge it used to claim), so a dodge bonus can only be observed here by
    /// adding one — and the flat-footed defect is invisible without one.
    fn measured_cells_with_feats(
        request: &CreateCharacterRequest,
        extra_feats: &[&str],
    ) -> (i16, i16, i16, i16, i16, i16) {
        let mut input = compose_character_input(request);
        for feat in extra_feats {
            input.chosen.selected_feats.push((*feat).to_owned());
        }
        let (snapshot, corpus_receipt) =
            resolve_unified_pilot_snapshot(&input, corpus_fixture_bundle())
                .unwrap_or_else(|diagnostics| {
                    panic!("{} must reach Computed: {diagnostics:?}", request.race_id)
                });
        let explanation = |id: &str| -> i16 {
            corpus_receipt
                .base
                .explanations
                .iter()
                .find(|e| e.id == id)
                .unwrap_or_else(|| {
                    panic!("{} must carry a {id} explanation to the sheet", request.race_id)
                })
                .value
        };
        (
            snapshot.defense.baseline_armor_class,
            explanation("defense.touch_armor_class"),
            explanation("defense.flat_footed_armor_class"),
            explanation("combat.combat_maneuver_bonus"),
            explanation("defense.combat_maneuver_defense"),
            snapshot.combat.baseline_melee_attack_bonus,
        )
    }

    /// The sheet's CMD row keeps the headless words beside the corpus path's number: the total its
    /// words state is that number, in named armour the headless rows cannot read alone. Brawler 18 in
    /// Dwarven Plate (heavy by its base item: no AC Bonus); Swashbuckler 14 in a Breastplate of
    /// Vanishing (mithral in its own record: light, Nimble stays).
    #[test]
    fn the_sheet_s_cmd_words_state_the_total_its_number_holds_in_named_armor() {
        let fixture = codex::rules_core::class_census::load_sweep_fixture().expect("census fixture");
        for (class, level, item) in [("brawler", 18, "Dwarven Plate"), ("swashbuckler", 14, "Breastplate of Vanishing")] {
            let mut input = codex::rules_core::class_seeds::input_for(&fixture, class, level);
            input.chosen.equipment_selections.push(EquipmentSelection {
                item_id: item.to_owned(),
                equipped_or_active: true,
                active_state: ActiveState::EquippedActive,
                applied_modifiers: Vec::new(),
            });
            let (_, corpus_receipt) = resolve_unified_pilot_snapshot(&input, corpus_fixture_bundle()).unwrap_or_else(|d| panic!("{class} {level}: {d:?}"));
            let cmd = corpus_receipt.base.explanations.iter().find(|row| row.id == "defense.combat_maneuver_defense").expect("the CMD row");
            let stated: i16 = cmd.detail.rsplit("= ").next().and_then(|total| total.trim().parse().ok()).unwrap_or_else(|| panic!("no stated total: {}", cmd.detail));
            assert_eq!(stated, cmd.value, "{class} {level} in {item}: {}", cmd.detail);
        }
    }

    /// Ruling Q-E1.7-1: the corpus path's `melee_attack_bonus` holds weapon terms (Weapon Focus here),
    /// so the substitution writes no melee row from it; the sheet's melee row is `baseline_attack_rows`'.
    #[test]
    fn the_corpus_substitution_writes_no_melee_row_with_weapon_terms() {
        let input = compose_character_input(&measured_screen_build("no-weapon-melee-row", "race:human"));
        let receipt = build_pilot_headless_receipt(&input);
        let combat = compute_combat_baseline_from_corpus(&receipt.computation, &input, corpus_fixture_bundle()).expect("the build computes");
        let mut corpus_receipt = compute_pilot_with_corpus(&input, corpus_fixture_bundle());
        corpus_receipt.base.explanations.retain(|row| row.id != "combat.baseline_melee_attack_bonus");
        upsert_corpus_aware_combat_explanations(&mut corpus_receipt, &combat);
        let melee = corpus_receipt.base.explanations.iter().find(|row| row.id == "combat.baseline_melee_attack_bonus");
        assert!(melee.is_none(), "a melee row from the weapon-term sum: {melee:?}");
    }

    /// The no-extra-feats case, which is what `create_character` actually
    /// produces.
    fn measured_cells(request: &CreateCharacterRequest) -> (i16, i16, i16, i16, i16, i16) {
        measured_cells_with_feats(request, &[])
    }

    /// The defect, closed end to end. Measured on screen for a Goblin Fighter 1
    /// (STR 14, DEX 18, BAB +1, Chain Shirt, Weapon Focus):
    ///
    /// ```text
    /// cell     was    PF1 correct
    /// AC       19     19   <- already fixed; must not regress
    /// TOUCH    14     15
    /// CMB      +3     +2
    /// CMD      17     16
    /// MELEE    +4     +5   (the weapon line's; the sheet's melee line is +4 now: no weapon term)
    /// ```
    ///
    /// Asserted through `resolve_unified_pilot_snapshot` rather than against
    /// the engine directly, because the adapter is where the corpus-aware
    /// numbers are substituted onto the channel the sheet actually reads -- a
    /// fix that stopped at the engine would leave every one of these tests
    /// green and the shipped sheet unchanged.
    #[test]
    fn the_measured_small_goblin_fighter_reaches_the_sheet_with_pf1s_own_numbers() {
        let (armor_class, touch, flat_footed, cmb, cmd, melee) =
            measured_cells(&measured_screen_build("goblin-size-cells", "race:goblin"));

        assert_eq!(armor_class, 19, "AC was already correct and must not regress");
        assert_eq!(touch, 15, "touch AC: 19 - the Chain Shirt's 4, not an independent 10 + DEX");
        assert_eq!(
            flat_footed, 15,
            "flat-footed AC: 19 - the denied DEX +4. This build holds no dodge-typed bonus, so \
             the engine must reproduce the view's old `ac - Math.max(0, dexMod)` exactly"
        );
        assert_eq!(cmb, 2, "CMB: BAB +1 + STR +2 + special size -1");
        assert_eq!(cmd, 16, "CMD: 10 + BAB +1 + STR +2 + DEX +4 + special size -1");
        assert_eq!(melee, 4, "melee: BAB +1 + STR +2 + size +1, no weapon term (Weapon Focus is the weapon line's)");
    }

    /// The sheet's melee and ranged lines (base attack, ability, size; no weapon term)
    /// reach the adapter's output with their misc parts, computed after the ranged row and the worn
    /// items are in (A1's `upsert_total_part_rows`), and the snapshot's melee is the melee row.
    #[test]
    fn the_melee_and_ranged_lines_and_their_misc_parts_reach_the_adapter_output() {
        let input = compose_character_input(&measured_screen_build("hobgoblin-size-cells", "race:hobgoblin"));
        let (snapshot, receipt) = resolve_unified_pilot_snapshot(&input, corpus_fixture_bundle()).unwrap_or_else(|d| panic!("{d:?}"));
        let row = |id: &str| receipt.base.explanations.iter().find(|row| row.id == id).map(|row| row.value);
        assert_eq!(row("combat.baseline_melee_attack_bonus"), Some(snapshot.combat.baseline_melee_attack_bonus));
        assert_eq!(row("combat.baseline_melee_attack_misc"), Some(0), "nothing but base attack, Strength and size");
        assert_eq!(row("combat.baseline_ranged_attack_misc"), Some(0), "the ranged row is in before the parts are made");
    }

    /// The regression half. The identical build at Medium size must produce the
    /// pre-fix arithmetic on all five cells -- Medium is PF1's +0 baseline on
    /// both size columns, so no Medium character's sheet may move by a point.
    /// Hobgoblin rather than Human: Human's `choice:human_ability_bonus` would
    /// change Strength and stop size from being the only variable.
    #[test]
    fn the_same_build_at_medium_size_is_byte_identical_to_the_pre_fix_values() {
        let (armor_class, touch, flat_footed, cmb, cmd, melee) =
            measured_cells(&measured_screen_build("hobgoblin-size-cells", "race:hobgoblin"));

        assert_eq!(armor_class, 18);
        assert_eq!(touch, 14);
        assert_eq!(flat_footed, 14);
        assert_eq!(cmb, 3);
        assert_eq!(cmd, 17);
        assert_eq!(melee, 3, "BAB +1 + STR +2, no weapon term");
    }

    /// SD-27 `decisions.md §28`, the flat-footed defect, closed end to end on
    /// the channel the sheet actually reads.
    ///
    /// The defect was measured on screen on a Tiefling whose sheet went
    /// `AC 19 → 20`, `TOUCH 13 → 14` (both correct) and
    /// `FLAT-FOOTED 16 → 17` (PF1's answer is 16) when Dodge was added. That
    /// character's ability spread is not this fixture's, so the numbers pinned
    /// below are **this** build's own, measured the same way:
    ///
    /// ```text
    /// Tiefling Fighter 1, STR 14 / DEX 18, Chain Shirt, Weapon Focus
    /// cell          without Dodge   with Dodge   pre-fix sheet, with Dodge
    /// AC                 18             19               19   <- correct already
    /// TOUCH              14             15               15   <- correct already
    /// FLAT-FOOTED        14             14               15   <- the defect
    /// ```
    ///
    /// The sheet computed flat-footed as `ac - Math.max(0, dexMod)`, which
    /// tracked the +1 Dodge added to `ac` and never subtracted it back out.
    /// PF1: "any situation that denies you your Dexterity bonus to Armor Class
    /// also denies you dodge bonuses", so the correct answer does not move at
    /// all.
    ///
    /// Asserted through `resolve_unified_pilot_snapshot` rather than against
    /// the engine, because the adapter is where the corpus-aware numbers are
    /// substituted onto `LoadSavedCharacterResponse.explanations` — a fix that
    /// stopped at the engine would leave the shipped sheet unchanged.
    #[test]
    fn a_dodge_bonus_moves_armor_class_and_touch_ac_on_the_sheet_and_never_flat_footed_ac() {
        let build = measured_screen_build("tiefling-flat-footed", "race:tiefling");
        let (ac_without, touch_without, ff_without, _, _, _) = measured_cells(&build);
        let (ac_with, touch_with, ff_with, _, _, _) =
            measured_cells_with_feats(&build, &["feat:dodge"]);

        assert_eq!((ac_without, touch_without, ff_without), (18, 14, 14));
        assert_eq!(
            (ac_with, touch_with, ff_with),
            (19, 15, 14),
            "Dodge raises AC and touch AC by 1 each and must leave flat-footed AC alone; the \
             shipped sheet raised it to 15"
        );
    }

    /// Touch AC must never contradict the Armor Class shown beside it. The
    /// shipped sheet displayed `AC 19` and `TOUCH 14` on one panel with a
    /// 4-point armor bonus; that is arithmetically impossible and is exactly
    /// what an independently-computed touch formula lets through.
    #[test]
    fn touch_armor_class_never_contradicts_the_armor_class_on_the_same_panel() {
        const CHAIN_SHIRT_ARMOR_BONUS: i16 = 4;
        for race in ["race:goblin", "race:hobgoblin", "race:halfling", "race:dwarf"] {
            let (armor_class, touch, _, _, _, _) =
                measured_cells(&measured_screen_build("touch-consistency", race));
            assert_eq!(
                touch,
                armor_class - CHAIN_SHIRT_ARMOR_BONUS,
                "{race}: touch AC is the same Armor Class with the armor bonus removed"
            );
        }
    }

    /// The same non-contradiction guard for flat-footed AC, which the shipped
    /// sheet broke in the other direction: it displayed a flat-footed value one
    /// point HIGHER than PF1's, by tracking a dodge bonus into the total and
    /// never removing it. Stated as a difference against the Armor Class on the
    /// same panel, with and without a dodge bonus, so neither number can drift
    /// away from the other.
    #[test]
    fn flat_footed_armor_class_never_contradicts_the_armor_class_on_the_same_panel() {
        const DEXTERITY_BONUS: i16 = 4; // DEX 18 in `measured_screen_build`
        const DODGE_BONUS: i16 = 1;
        for race in ["race:goblin", "race:hobgoblin", "race:halfling", "race:dwarf"] {
            let build = measured_screen_build("flat-footed-consistency", race);

            let (armor_class, _, flat_footed, _, _, _) = measured_cells(&build);
            assert_eq!(
                flat_footed,
                armor_class - DEXTERITY_BONUS,
                "{race}: with no dodge-typed bonus, only the Dexterity bonus is denied"
            );

            let (armor_class, _, flat_footed, _, _, _) =
                measured_cells_with_feats(&build, &["feat:dodge"]);
            assert_eq!(
                flat_footed,
                armor_class - DEXTERITY_BONUS - DODGE_BONUS,
                "{race}: holding Dodge, the dodge bonus is denied too -- so flat-footed AC is \
                 the same number it was without the feat"
            );
        }
    }

    fn arcanist_request_for(character_id: &str, level: u8) -> CreateCharacterRequest {
        CreateCharacterRequest { class_id: ARCANIST_CLASS_ID.to_owned(), ..request_for(character_id, level) }
    }

    fn monk_request_for(character_id: &str, level: u8) -> CreateCharacterRequest {
        CreateCharacterRequest { class_id: MONK_CLASS_ID.to_owned(), ..request_for(character_id, level) }
    }

    fn witch_request_for(character_id: &str, level: u8) -> CreateCharacterRequest {
        CreateCharacterRequest {
            class_id: WITCH_CLASS_ID.to_owned(),
            ..request_for(character_id, level)
        }
    }

    fn shaman_request_for(character_id: &str, level: u8) -> CreateCharacterRequest {
        CreateCharacterRequest {
            class_id: SHAMAN_CLASS_ID.to_owned(),
            ..request_for(character_id, level)
        }
    }

    fn barbarian_request_for(character_id: &str, level: u8) -> CreateCharacterRequest {
        CreateCharacterRequest {
            class_id: BARBARIAN_CLASS_ID.to_owned(),
            ..request_for(character_id, level)
        }
    }

    fn unchained_barbarian_request_for(character_id: &str, level: u8) -> CreateCharacterRequest {
        CreateCharacterRequest {
            class_id: UNCHAINED_BARBARIAN_CLASS_ID.to_owned(),
            ..request_for(character_id, level)
        }
    }

    fn seed_envelope(character_id: &str, level: u8) -> SavedCharacterEnvelope {
        let character_input = compose_character_input(&request_for(character_id, level));
        SavedCharacterEnvelope {
            character_id: character_id.to_owned(),
            revision_id: format!("{character_id}.rev.1"),
            revision_kind: SavedCharacterRevisionKind::Authoritative,
            saved_at: TEST_SAVED_AT.to_owned(),
            schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
            app_or_runtime_version: "codex-dev".to_owned(),
            content_or_rules_provenance: SOURCE_PACKAGE_ID.to_owned(),
            game_system: GAME_SYSTEM_ID.to_owned(),
            latest_authoritative_revision_ref: format!("{character_id}.rev.1"),
            display_label: "Pf1Adapter Test Character".to_owned(),
            character_input,
        }
    }

    /// SD-25 carry-forward register A5's RED -> GREEN proof: before this
    /// cycle, `mutate_saved_character_at_root` preserved whatever
    /// `revision_id` was already on disk on every mutating call. Now every
    /// command routed through it — proven here directly for
    /// `level_up_character`, `add_equipment_selection`, and
    /// `add_spell_selection` (the three that live in this crate's own
    /// file-touch grant; `appendToCharacter` shares this exact function so
    /// it advances too, verified indirectly — its own existing tests in
    /// `characterHub::appendToCharacter`, outside this cycle's grant,
    /// continue to pass unchanged) — advances the counter.
    #[test]
    fn level_up_character_at_root_advances_revision_id() {
        let character_id = "pf1-adapter-revision-level-up";
        let root = tempdir("revision-level-up");
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let response = level_up_character_at_root(
            &root,
            FIGHTER_CLASS_ID,
            Vec::new(),
            None,
            "2026-07-21T01:00:00Z",
        )
        .expect("level up call should not error");

        match response {
            CreateCharacterResponse::Saved { .. } => {}
            CreateCharacterResponse::Blocked { diagnostics } => {
                panic!("Human Fighter level 1 -> 2 must reach Computed, got: {diagnostics:?}")
            }
        }

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert_eq!(
            reloaded.revision_id,
            format!("{character_id}.rev.2"),
            "level_up_character must advance revision_id, not just saved_at"
        );
        assert_eq!(
            reloaded.latest_authoritative_revision_ref,
            format!("{character_id}.rev.2")
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// v0.6 alpha swarm, task 3: level-up HP + choices persistence.
    /// `LevelUpDialog.onAccept` needs to persist a hit-die roll record, any
    /// feat picks at feat-gaining levels, and a skill-allocation update, all
    /// in the same mutation as the level increment. Hit-die/feat choices are
    /// modeled as generic `SelectedChoice` entries (this crate's existing
    /// extensible convention — see `compose_character_input`'s own
    /// `choice:level_1_character_feat` / `choice:human_ability_bonus`
    /// entries) rather than new dedicated fields, so no schema change is
    /// needed on `ChosenCharacterState`.
    #[test]
    fn level_up_character_at_root_persists_additional_choices_and_skill_allocations() {
        let character_id = "pf1-adapter-level-up-choices";
        let root = tempdir("level-up-choices");
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let response = level_up_character_at_root(
            &root,
            FIGHTER_CLASS_ID,
            vec![
                SelectedChoice {
                    choice_set_id: "choice:level_2_hit_points".to_owned(),
                    selection_id: "hp:average".to_owned(),
                },
                SelectedChoice {
                    choice_set_id: "choice:level_2_bonus_feat".to_owned(),
                    selection_id: "feat:cleave".to_owned(),
                },
            ],
            Some(vec![
                SkillAllocation { skill_id: "skill:climb".to_owned(), ranks: 1 },
                SkillAllocation { skill_id: "skill:intimidate".to_owned(), ranks: 1 },
                SkillAllocation { skill_id: "skill:swim".to_owned(), ranks: 1 },
            ]),
            "2026-07-21T01:00:00Z",
        )
        .expect("level up with choices call should not error");

        match response {
            CreateCharacterResponse::Saved { .. } => {}
            CreateCharacterResponse::Blocked { diagnostics } => {
                panic!(
                    "Human Fighter level 1 -> 2 with an additional recorded choice must \
                     still reach Computed (nothing reads these choice_set_ids as a gate), \
                     got: {diagnostics:?}"
                )
            }
        }

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert_eq!(reloaded.character_input.chosen.class_levels[0].level, 2);
        assert!(
            reloaded.character_input.chosen.selected_choices.iter().any(|choice| {
                choice.choice_set_id == "choice:level_2_hit_points"
                    && choice.selection_id == "hp:average"
            }),
            "the hit-point roll choice must be persisted as a real selected_choices entry"
        );
        assert!(
            reloaded.character_input.chosen.selected_choices.iter().any(|choice| {
                choice.choice_set_id == "choice:level_2_bonus_feat"
                    && choice.selection_id == "feat:cleave"
            }),
            "the feat pick at this feat-gaining level must be persisted as a real \
             selected_choices entry"
        );
        assert_eq!(
            reloaded
                .character_input
                .chosen
                .skill_allocations
                .iter()
                .map(|allocation| (allocation.skill_id.as_str(), allocation.ranks))
                .collect::<Vec<_>>(),
            vec![("skill:climb", 1), ("skill:intimidate", 1), ("skill:swim", 1)],
            "a supplied skill-allocation set must replace chosen.skill_allocations wholesale"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn add_equipment_selection_at_root_advances_revision_id() {
        let character_id = "pf1-adapter-revision-equipment";
        let root = tempdir("revision-equipment");
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let response = add_equipment_selection_at_root(
            &root,
            "item:dagger",
            ActiveState::EquippedActive,
            "2026-07-21T01:00:00Z",
        )
        .expect("add-equipment call should not error");

        match response {
            CreateCharacterResponse::Saved { .. } => {}
            CreateCharacterResponse::Blocked { diagnostics } => {
                panic!("adding equipment must reach Computed, got: {diagnostics:?}")
            }
        }

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert_eq!(
            reloaded.revision_id,
            format!("{character_id}.rev.2"),
            "add_equipment_selection must advance revision_id, not just saved_at"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// v0.6 alpha swarm, task 2: skill-point allocation persistence.
    /// `SkillAllocationDialog.onAccept` always sends its complete draft
    /// allocation, so `set_skill_allocations_at_root` must replace
    /// `chosen.skill_allocations` wholesale (not append) while still
    /// advancing the revision counter like every other mutation op.
    #[test]
    fn set_skill_allocations_at_root_advances_revision_id() {
        let character_id = "pf1-adapter-revision-skill-allocations";
        let root = tempdir("revision-skill-allocations");
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let response = set_skill_allocations_at_root(
            &root,
            vec![
                SkillAllocation { skill_id: "skill:swim".to_owned(), ranks: 1 },
                SkillAllocation { skill_id: "skill:intimidate".to_owned(), ranks: 1 },
                SkillAllocation { skill_id: "skill:climb".to_owned(), ranks: 1 },
            ],
            "2026-07-21T01:00:00Z",
        )
        .expect("set-skill-allocations call should not error");

        match response {
            CreateCharacterResponse::Saved { .. } => {}
            CreateCharacterResponse::Blocked { diagnostics } => {
                panic!("re-ordering the supported skill triple must still reach Computed, got: {diagnostics:?}")
            }
        }

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert_eq!(
            reloaded.revision_id,
            format!("{character_id}.rev.2"),
            "set_skill_allocations must advance revision_id, not just saved_at"
        );
        assert_eq!(
            reloaded
                .character_input
                .chosen
                .skill_allocations
                .iter()
                .map(|allocation| allocation.skill_id.as_str())
                .collect::<Vec<_>>(),
            vec!["skill:swim", "skill:intimidate", "skill:climb"],
            "the on-disk allocation must match the caller's new set/order exactly, proving a full replace rather than an append"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// v0.6 alpha swarm: feat exposure. Appending a feat beyond the fixed
    /// Power Attack/Dodge/Weapon Focus posture must still reach Computed --
    /// `unmet_combat_posture_conditions` only requires `selected_feats` to
    /// *contain* Dodge/Weapon Focus (a `.any(...)` check), not match an
    /// exact set the way `skill_allocations` does, so an appended feat is
    /// additive and safe.
    #[test]
    fn add_feat_selection_at_root_appends_and_persists_when_computed() {
        let character_id = "pf1-adapter-revision-feat";
        let root = tempdir("revision-feat");
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let response = add_feat_selection_at_root(&root, "feat:toughness", None, "2026-07-21T01:00:00Z")
            .expect("add-feat call should not error");

        match response {
            CreateCharacterResponse::Saved { .. } => {}
            CreateCharacterResponse::Blocked { diagnostics } => {
                panic!("adding a feat must reach Computed, got: {diagnostics:?}")
            }
        }

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert!(
            reloaded.character_input.chosen.selected_feats.contains(&"feat:toughness".to_owned()),
            "the on-disk envelope must reflect the appended feat: {:?}",
            reloaded.character_input.chosen.selected_feats
        );
        assert_eq!(
            reloaded.revision_id,
            format!("{character_id}.rev.2"),
            "add_feat_selection must advance revision_id, not just saved_at"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// A saved character whose `selected_feats` carries neither shape of the
    /// feat under test, so what the picker sends is the only thing that can
    /// satisfy the engine.
    fn envelope_without(character_id: &str, feat: &str) -> SavedCharacterEnvelope {
        let fold = |raw: &str| -> String {
            let stripped = raw.strip_prefix("feat:").unwrap_or(raw);
            stripped
                .split(':')
                .next()
                .unwrap_or("")
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .map(|c| c.to_ascii_lowercase())
                .collect()
        };
        let wanted = fold(feat);
        let mut envelope = seed_envelope(character_id, 1);
        envelope
            .character_input
            .chosen
            .selected_feats
            .retain(|held| fold(held) != wanted);
        envelope
    }

    /// The identity seam, proven end to end through the command the app's own
    /// `handleAddFeat` / `handleLevelUpFeatPick` call.
    ///
    /// `selected_feats` genuinely mixes two shapes: the catalog `key` the feat
    /// picker sends (`"Dodge"`) and the engine's `feat:snake_case` token that
    /// character creation seeds (`"feat:dodge"`). Every producer and every
    /// posture gate must treat them as the same feat, or a player who picks a
    /// feat from the catalog gets an id no producer can see. Before the shared
    /// identity fold, `unmet_combat_posture_conditions` matched the token by
    /// exact string equality, so picking Dodge (or Weapon Focus) through the
    /// real picker left the character `Blocked` with no armor class and no
    /// melee attack bonus at all.
    ///
    /// Asserted as an equivalence between the two shapes rather than against a
    /// hardcoded armor class, so this cannot rot into pinning a stale number:
    /// what it protects is that the picker's shape and the engine's shape
    /// compute identically.
    #[test]
    fn a_feat_picked_by_catalog_key_computes_exactly_like_its_engine_token() {
        for (catalog_key, engine_token) in [("Dodge", "feat:dodge"), ("Weapon Focus", "feat:weapon_focus")] {
            let label = catalog_key.to_lowercase().replace(' ', "-");

            let key_root = tempdir(&format!("identity-key-{label}"));
            let key_id = format!("pf1-identity-key-{label}");
            SavedCharacterStore::save(&envelope_without(&key_id, catalog_key), &key_root)
                .expect("seed save should succeed");
            let via_key = add_feat_selection_at_root(&key_root, catalog_key, None, TEST_SAVED_AT)
                .expect("add-feat call should not error");

            let token_root = tempdir(&format!("identity-token-{label}"));
            let token_id = format!("pf1-identity-token-{label}");
            SavedCharacterStore::save(&envelope_without(&token_id, catalog_key), &token_root)
                .expect("seed save should succeed");
            let via_token = add_feat_selection_at_root(&token_root, engine_token, None, TEST_SAVED_AT)
                .expect("add-feat call should not error");

            match (&via_key, &via_token) {
                (
                    CreateCharacterResponse::Saved { snapshot: key_snapshot, .. },
                    CreateCharacterResponse::Saved { snapshot: token_snapshot, .. },
                ) => {
                    // `PilotSnapshotDto` carries no `PartialEq`, and adding one
                    // for a test would widen a shipped wire type; its `Debug` is
                    // fully derived, so it is a faithful whole-value compare.
                    assert_eq!(
                        format!("{key_snapshot:?}"),
                        format!("{token_snapshot:?}"),
                        "picking {catalog_key:?} from the catalog must compute exactly what \
                         {engine_token:?} computes"
                    );
                }
                (CreateCharacterResponse::Blocked { diagnostics }, _) => panic!(
                    "picking {catalog_key:?} through the real add_feat_selection path must reach \
                     Computed, got: {diagnostics:?}"
                ),
                (_, CreateCharacterResponse::Blocked { diagnostics }) => panic!(
                    "the {engine_token:?} control arm must reach Computed, got: {diagnostics:?}"
                ),
            }

            std::fs::remove_dir_all(&key_root).ok();
            std::fs::remove_dir_all(&token_root).ok();
        }
    }

    // ----- Wizard spellbook posture fix (v0.6 alpha swarm) -----
    //
    // Before this fix, `compose_character_input` never seeded the
    // `choice:wizard_school_specialization` / `choice:wizard_opposed_schools`
    // selections `unmet_wizard_spellbook_conditions` requires, for ANY class
    // -- so a freshly created Wizard character could never reach Computed no
    // matter what spells a tester later selected, since the specialization
    // check fails before the spellbook-content checks are even reached.
    // Frontend verified this live (fresh creation and multiclassing onto an
    // existing character, both correctly Blocked, never persisted) and it
    // directly blocks alpha bar item 3's "select spells at each
    // spell-gaining level" for Wizard specifically.

    #[test]
    fn compose_character_input_seeds_the_canonical_wizard_school_choices_only_for_wizard() {
        let wizard_input = compose_character_input(&wizard_request_for("wizard-school-seed", 1));
        assert!(
            wizard_input.chosen.selected_choices.iter().any(|c| c.choice_set_id
                == "choice:wizard_school_specialization"
                && c.selection_id == "school:evocation"),
            "a composed Wizard must have the canonical Evocation specialization seeded: {:?}",
            wizard_input.chosen.selected_choices
        );
        let opposed: Vec<&str> = wizard_input
            .chosen
            .selected_choices
            .iter()
            .filter(|c| c.choice_set_id == "choice:wizard_opposed_schools")
            .map(|c| c.selection_id.as_str())
            .collect();
        assert_eq!(
            opposed.len(),
            2,
            "a composed Wizard must have exactly two opposed schools seeded: {opposed:?}"
        );
        assert!(opposed.contains(&"school:necromancy"));
        assert!(opposed.contains(&"school:transmutation"));

        // A non-Wizard class must not receive Wizard-only choice seeds --
        // mirrors the existing Human-only / Fighter-only conditional seeding
        // already in this same function.
        let fighter_input = compose_character_input(&request_for("fighter-no-wizard-seed", 1));
        assert!(
            !fighter_input
                .chosen
                .selected_choices
                .iter()
                .any(|c| c.choice_set_id.starts_with("choice:wizard_")),
            "a composed Fighter must not receive Wizard-only school choices: {:?}",
            fighter_input.chosen.selected_choices
        );
    }

    /// The single most important regression guard for this fix: a real
    /// Wizard level 1 character, with one real spell both recorded
    /// (`AcquisitionMode::Known`) and prepared (`AcquisitionMode::Prepared`)
    /// within budget (a 0-level Evocation cantrip -- the specialist school,
    /// costing 1 of the level-0 budget's 3 slots, no opposed-school
    /// penalty), must reach `Computed`. Before this fix this was
    /// structurally unreachable regardless of which spell was picked, since
    /// the specialization check blocked before spellbook content was even
    /// examined. Exercises `build_pilot_headless_receipt` directly (the
    /// same compute path `add_spell_selection_at_root`'s "never persist an
    /// unproven build" gate calls) rather than two sequential
    /// `add_spell_selection_at_root` calls -- the first of those would
    /// itself return `Blocked` (only `Known`, nothing `Prepared` yet, a
    /// real and correct intermediate state) and therefore never persist,
    /// so a second call couldn't build on it; a real UI would send both
    /// selections as part of one accepted "prepare spells for the day"
    /// action, not this test's own concern.
    #[test]
    fn wizard_level1_reaches_computed_once_a_real_spell_is_recorded_and_prepared() {
        let mut character_input = compose_character_input(&wizard_request_for("wizard-spellbook", 1));
        character_input.chosen.spells_selected.push(SpellSelection {
            spell_id: "Light".to_owned(),
            source_class_id: WIZARD_CLASS_ID.to_owned(),
            acquisition_mode: AcquisitionMode::Known,
        });
        character_input.chosen.spells_selected.push(SpellSelection {
            spell_id: "Light".to_owned(),
            source_class_id: WIZARD_CLASS_ID.to_owned(),
            acquisition_mode: AcquisitionMode::Prepared,
        });

        let receipt = build_pilot_headless_receipt(&character_input);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "Wizard level 1 with the canonical school seeded and one real spell \
             recorded+prepared within budget must reach Computed, got diagnostics: {:?}",
            receipt.computation.diagnostics
        );
    }

    /// epic-31-spell-wiring: `resolve_unified_pilot_snapshot` -- the
    /// function the desktop app actually gates its sheet on -- must now
    /// surface `spellbook::compute_spellbook_coverage`'s real magnitude
    /// (`spell_save_dc`), not merely spell *resolution*. `slots_total` is
    /// deliberately not part of this surface at all -- see `decisions.md`
    /// Decision 37 (populating it would have duplicated the already-real
    /// `class_spell.*.total_spells_per_day.*` chassis computation).
    /// Uses "Alarm" (Abjuration, Wizard level 1 per
    /// `rules_catalog::crb::spell_list::SPELL_LIST`) because it is one of
    /// the two spells `corpus_fixtures::SPELL_FIXTURES` actually loads
    /// (`spell_abjuration.txt`) -- `spellbook::compute_spellbook_coverage`
    /// resolves against the real on-disk corpus, unlike
    /// `build_pilot_headless_receipt` above, so an unfixtured spell id
    /// would silently resolve to nothing here.
    ///
    /// Hand-computed expectation: `wizard_request_for` fixes Intelligence
    /// at 10 (modifier `(10/2)-5 = 0`), so a level-1 spell's save DC is
    /// `10 + 1 + 0 = 11` -- the same `10 + spell level + ability modifier`
    /// formula `spellbook.rs`'s own doc comment names.
    #[test]
    fn resolve_unified_pilot_snapshot_surfaces_a_real_spell_save_dc() {
        let mut character_input =
            compose_character_input(&wizard_request_for("wizard-spellbook-dc", 1));
        character_input.chosen.spells_selected.push(SpellSelection {
            spell_id: "Alarm".to_owned(),
            source_class_id: WIZARD_CLASS_ID.to_owned(),
            acquisition_mode: AcquisitionMode::Known,
        });

        let (snapshot, _corpus_receipt) =
            resolve_unified_pilot_snapshot(&character_input, corpus_fixture_bundle())
                .expect("a Wizard 1 with a resolvable spell must reach Computed");

        let spellbook = snapshot
            .spellbook
            .as_ref()
            .expect("a Wizard holding a real resolved spell must surface spellbook coverage");
        assert_eq!(
            spellbook.spell_save_dc.iter().find(|dc| dc.class_id == WIZARD_CLASS_ID).map(|dc| dc.dc),
            Some(11),
            "10 + spell level 1 + INT modifier 0 = 11; got {:?}",
            spellbook.spell_save_dc
        );
    }

    /// Negative companion to the test above: a build with no resolved
    /// spell at all must surface no spellbook block -- "absent, not
    /// zeroed", the same convention `damage_reduction`/`companion` already
    /// established on `PilotSnapshot`.
    #[test]
    fn resolve_unified_pilot_snapshot_surfaces_no_spellbook_for_a_non_caster() {
        let character_input = compose_character_input(&request_for("fighter-no-spells", 1));

        let (snapshot, _corpus_receipt) =
            resolve_unified_pilot_snapshot(&character_input, corpus_fixture_bundle())
                .expect("a plain Fighter 1 must reach Computed");

        assert!(
            snapshot.spellbook.is_none(),
            "a non-caster with no resolved spell must carry no spellbook block: {:?}",
            snapshot.spellbook
        );
    }

    /// A worn item the headless path holds no number for, beside another refusal: the other refusal
    /// reaches the player, the headless path's "holds no numbers" line does not (the sheet's corpus
    /// path reads the item). The Chain Shirt comes off first: beside it the headless path ignores
    /// every other worn item, and the test would pass for the wrong reason. A Fighter 21 is the other
    /// refusal: no Fighter chassis row past level 20.
    #[test]
    fn resolve_unified_pilot_snapshot_lists_the_other_refusal_without_the_worn_item_line() {
        let mut input = compose_character_input(&request_for("worn-items-beside-a-refusal", 21));
        input.chosen.equipment_selections.retain(|selection| selection.item_id != "item:chain_shirt");
        input.chosen.equipment_selections.push(EquipmentSelection {
            item_id: "Full Plate (Base)".to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        });
        let headless = build_pilot_headless_receipt(&input).computation.diagnostics;
        assert!(headless.iter().any(|d| d.message.contains("holds no numbers")), "the headless path refuses the plate: {headless:?}");

        let diagnostics = resolve_unified_pilot_snapshot(&input, corpus_fixture_bundle()).expect_err("a Fighter 21 is refused");
        assert!(diagnostics.iter().any(|d| d.id == "class_chassis.unsupported" && d.claim_blocking), "{diagnostics:?}");
        let worn_lines: Vec<&str> =
            diagnostics.iter().map(|d| d.message.as_str()).filter(|message| message.contains("holds no numbers")).collect();
        assert!(worn_lines.is_empty(), "the corpus path reads the plate; no worn-item line: {worn_lines:?}");
    }

    /// The same through a PCGen import: a Fighter 21 wearing Full Plate and a Cloak of Resistance is
    /// refused for its level, and the refusal the player reads carries no worn-item line.
    #[test]
    fn import_pcg_json_with_worn_items_and_another_refusal_lists_only_the_other_refusal() {
        use crate::character_hub::{import_pcg_json, CreateCharacterResponse};
        let dir = tempdir("worn-items-import");
        let pcg = dir.join("fighter.pcg");
        let mut text = String::from("PCGVERSION:2.0\nGAMEMODE:Pathfinder_RPG\nCHARACTERNAME:Worn\nRACE:Human\nCLASS:Fighter|LEVEL:21\n");
        text.push_str("STAT:STR|SCORE:16\nSTAT:DEX|SCORE:12\nSTAT:CON|SCORE:14\nSTAT:INT|SCORE:10\nSTAT:WIS|SCORE:10\nSTAT:CHA|SCORE:8\n");
        text.push_str("EQUIPNAME:Full Plate|OUTPUTORDER:1|COST:1500|WT:50.0|QUANTITY:1.0\n");
        text.push_str("EQUIPNAME:Cloak of Resistance +1|OUTPUTORDER:2|COST:1000|WT:1.0|QUANTITY:1.0\n");
        text.push_str("EQUIPSET:Default Set|ID:0.1|USETEMPMODS:Y\n");
        text.push_str("EQUIPSET:Armor|ID:0.1.01|VALUE:Full Plate|QUANTITY:1.0|USETEMPMODS:Y\n");
        text.push_str("EQUIPSET:Shoulders|ID:0.1.02|VALUE:Cloak of Resistance +1|QUANTITY:1.0|USETEMPMODS:Y\n");
        text.push_str("CALCEQUIPSET:0.1\n");
        std::fs::write(&pcg, text).expect("write the file");
        let out = dir.join("out.json");
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        codex_ingest::pcg_import::run(&pcg, &out, &repo).expect("the converter reads the file");
        let json = std::fs::read_to_string(&out).expect("the converter's JSON");
        let root = dir.join("character");

        let response = import_pcg_json(&json, &root, "worn-import", TEST_SAVED_AT, "0.0.0-test").expect("the import runs");
        std::fs::remove_dir_all(&dir).ok();
        let CreateCharacterResponse::Blocked { diagnostics } = response.outcome else {
            panic!("a Fighter 21 is refused");
        };
        assert!(diagnostics.iter().any(|d| d.id == "class_chassis.unsupported" && d.claim_blocking), "{diagnostics:?}");
        let worn_lines: Vec<&str> =
            diagnostics.iter().map(|d| d.message.as_str()).filter(|message| message.contains("holds no numbers")).collect();
        assert!(worn_lines.is_empty(), "no worn-item line: {worn_lines:?}");
    }

    // ----- Pathfinder Unchained classes (SD-27, 2026-07-31) -----

    /// The real app creation path, for all four Unchained classes.
    ///
    /// `v06_class_state_dump` already sweeps these through the same engine,
    /// but it builds its input from a fixture. This test builds it the way
    /// the running app does — `compose_character_input` over a real
    /// `CreateCharacterRequest`, exactly what the Create Character form
    /// sends — so "a player can select this and get output" is proved at
    /// the boundary the player actually crosses, not one adjacent to it.
    ///
    /// No per-class seeding is needed and that is a finding, not an
    /// oversight: unlike Wizard's school, Cleric's domain or Oracle's
    /// mystery, none of the four Unchained classes has a choice-gated
    /// feature that blocks its chassis, so `compose_character_input`'s
    /// fixed loadout is sufficient on its own.
    #[test]
    fn every_unchained_class_reaches_computed_through_the_real_creation_path() {
        for class_id in [
            "class:unchained_barbarian",
            "class:unchained_monk",
            "class:unchained_rogue",
            "class:unchained_summoner",
        ] {
            for level in [1u8, 10, 20] {
                let request = CreateCharacterRequest {
                    class_id: class_id.to_owned(),
                    ..request_for(&format!("{class_id}-{level}"), level)
                };
                let character_input = compose_character_input(&request);
                let receipt = build_pilot_headless_receipt(&character_input);
                assert_eq!(
                    receipt.status,
                    HeadlessReceiptStatus::Computed,
                    "{class_id} level {level} must compute through the real creation path; \
                     diagnostics: {:?}",
                    receipt.computation.diagnostics
                );

                // A class that computes but grounds nothing of its own would
                // pass the status check while being an empty shell, so the
                // receipt must also carry that class's own feature records.
                let own_records = receipt
                    .computation
                    .explanations
                    .iter()
                    .filter(|e| {
                        e.id.starts_with(&format!(
                            "class_feature.pu.{}.",
                            class_id.trim_start_matches("class:")
                        ))
                    })
                    .count();
                assert!(
                    own_records > 0,
                    "{class_id} level {level} must ground its own Pathfinder Unchained \
                     class features, not merely a chassis"
                );

                // And the replacement relationship must be on the receipt.
                assert!(
                    receipt.computation.explanations.iter().any(|e| e.id
                        == format!(
                            "class_chassis.pu.{}.replaces",
                            class_id.trim_start_matches("class:")
                        )),
                    "{class_id} level {level} must record which class it replaces"
                );
            }
        }
    }

    /// The pair must not collide: creating an Unchained Rogue must not
    /// produce a CRB Rogue's records, and vice versa. Checked on the one
    /// pair where the numbers are identical (so only the ids and the feature
    /// records can tell them apart) and on the one pair where they are not.
    #[test]
    fn an_unchained_class_never_resolves_its_namesakes_records() {
        let unchained = compose_character_input(&CreateCharacterRequest {
            class_id: "class:unchained_rogue".to_owned(),
            ..request_for("pu-rogue-collision", 10)
        });
        let crb = compose_character_input(&CreateCharacterRequest {
            class_id: "class:rogue".to_owned(),
            ..request_for("crb-rogue-collision", 10)
        });

        let pu_receipt = build_pilot_headless_receipt(&unchained);
        let crb_receipt = build_pilot_headless_receipt(&crb);

        let has = |receipt: &codex::rules_core::pilot_compute::PilotHeadlessReceipt,
                   prefix: &str| {
            receipt
                .computation
                .explanations
                .iter()
                .any(|e| e.id.starts_with(prefix))
        };

        assert!(has(&pu_receipt, "class_feature.pu.unchained_rogue."));
        assert!(
            !has(&crb_receipt, "class_feature.pu.unchained_rogue."),
            "a Core Rulebook Rogue must never pick up Unchained Rogue records"
        );
        assert!(
            !has(&pu_receipt, "class_chassis.pu.unchained_monk."),
            "one Unchained class must never pick up another's records"
        );

        // The Monk pair, where the chassis itself differs.
        let pu_monk = build_pilot_headless_receipt(&compose_character_input(
            &CreateCharacterRequest {
                class_id: "class:unchained_monk".to_owned(),
                ..request_for("pu-monk-collision", 10)
            },
        ));
        let crb_monk = build_pilot_headless_receipt(&compose_character_input(
            &CreateCharacterRequest {
                class_id: "class:monk".to_owned(),
                ..request_for("crb-monk-collision", 10)
            },
        ));
        let bab = |receipt: &codex::rules_core::pilot_compute::PilotHeadlessReceipt| {
            receipt
                .computation
                .explanations
                .iter()
                .find(|e| e.id == "class_chassis.base_attack_bonus")
                .expect("chassis explanation")
                .value
        };
        assert_eq!(bab(&pu_monk), 10, "Unchained Monk 10 has full base attack bonus");
        assert_eq!(bab(&crb_monk), 7, "CRB Monk 10 has three-quarter base attack bonus");
    }

    // ----- Wizard bootstrap-deadlock fix (v0.6 alpha swarm, item 10) -----
    //
    // Even after the school-choice seeding above, a freshly composed Wizard
    // still could never be SAVED: `create_character` only ever persists a
    // build that independently reaches `Computed`, and a Wizard with zero
    // spells never does (`unmet_wizard_spellbook_conditions` requires a
    // non-empty spellbook). No command could grow a spellbook that was
    // never written to disk in the first place -- `add_spell_selection`
    // only sets one `AcquisitionMode` per call and the "never persist an
    // unproven build" invariant discards any call that doesn't
    // independently reach `Computed`, so a Known-only call is discarded, a
    // Prepared-only call is discarded, and neither builds toward the other
    // (proved directly by `add_spell_selection_at_root_cannot_bootstrap_a_wizard_spellbook_from_zero`
    // above). Fix: seed one canonical starter spell, Known+Prepared, in the
    // SAME mutation as the class-level add -- both at `compose_character_input`
    // (fresh creation) and `apply_level_up`'s new-class-entry branch
    // (multiclass dip) -- so a Wizard never exists in a zero-spell state
    // that would need bootstrapping in the first place.

    #[test]
    fn compose_character_input_seeds_the_canonical_wizard_starter_spell_only_for_wizard() {
        let wizard_input = compose_character_input(&wizard_request_for("wizard-starter-spell", 1));
        let known: Vec<&str> = wizard_input
            .chosen
            .spells_selected
            .iter()
            .filter(|s| {
                s.source_class_id == WIZARD_CLASS_ID && s.acquisition_mode == AcquisitionMode::Known
            })
            .map(|s| s.spell_id.as_str())
            .collect();
        let prepared: Vec<&str> = wizard_input
            .chosen
            .spells_selected
            .iter()
            .filter(|s| {
                s.source_class_id == WIZARD_CLASS_ID
                    && s.acquisition_mode == AcquisitionMode::Prepared
            })
            .map(|s| s.spell_id.as_str())
            .collect();
        assert_eq!(
            known,
            vec![WIZARD_STARTER_SPELL_ID],
            "a composed Wizard must have the canonical starter spell recorded as Known: {:?}",
            wizard_input.chosen.spells_selected
        );
        assert_eq!(
            prepared,
            vec![WIZARD_STARTER_SPELL_ID],
            "a composed Wizard must have the canonical starter spell prepared today: {:?}",
            wizard_input.chosen.spells_selected
        );

        // A non-Wizard class must not receive the Wizard-only starter spell
        // -- mirrors the existing Human-only / Fighter-only / Wizard-choice
        // conditional seeding already in this same function.
        let fighter_input = compose_character_input(&request_for("fighter-no-starter-spell", 1));
        assert!(
            fighter_input.chosen.spells_selected.is_empty(),
            "a composed Fighter must not receive the Wizard-only starter spell: {:?}",
            fighter_input.chosen.spells_selected
        );
    }

    /// The direct proof of the fix: a freshly composed Wizard, with NO
    /// manual spell selection added by the caller (unlike the test above,
    /// which manually seeds a spell to prove the school-choice fix in
    /// isolation), must reach `Computed` purely from what
    /// `compose_character_input` itself seeds. This is the exact starting
    /// state `create_character` builds and tries to save.
    #[test]
    fn wizard_level1_reaches_computed_from_compose_character_input_alone() {
        let character_input = compose_character_input(&wizard_request_for("wizard-starter-computed", 1));

        let receipt = build_pilot_headless_receipt(&character_input);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "a freshly composed Wizard level 1 must reach Computed with no caller-added spells, \
             proving the starter-spell seed alone breaks the bootstrap deadlock: {:?}",
            receipt.computation.diagnostics
        );
    }

    /// Arcanist's own Path A gap closure (v0.6 alpha swarm, 2026-07-25):
    /// mirrors `compose_character_input_seeds_the_canonical_wizard_starter_spell_only_for_wizard`'s
    /// own shape, plus the Metamagic Knowledge choice. A composed
    /// Arcanist must have both the starter spell AND the canonical
    /// Metamagic Knowledge choice seeded; a non-Arcanist class must
    /// receive neither.
    #[test]
    fn compose_character_input_seeds_the_canonical_arcanist_starter_spell_and_metamagic_knowledge_only_for_arcanist()
    {
        let arcanist_input = compose_character_input(&arcanist_request_for("arcanist-starter-spell", 1));
        let known: Vec<&str> = arcanist_input
            .chosen
            .spells_selected
            .iter()
            .filter(|s| {
                s.source_class_id == ARCANIST_CLASS_ID && s.acquisition_mode == AcquisitionMode::Known
            })
            .map(|s| s.spell_id.as_str())
            .collect();
        let prepared: Vec<&str> = arcanist_input
            .chosen
            .spells_selected
            .iter()
            .filter(|s| {
                s.source_class_id == ARCANIST_CLASS_ID
                    && s.acquisition_mode == AcquisitionMode::Prepared
            })
            .map(|s| s.spell_id.as_str())
            .collect();
        assert_eq!(known, vec![ARCANIST_STARTER_SPELL_ID], "{:?}", arcanist_input.chosen.spells_selected);
        assert_eq!(prepared, vec![ARCANIST_STARTER_SPELL_ID], "{:?}", arcanist_input.chosen.spells_selected);

        let metamagic_choice = arcanist_input
            .chosen
            .selected_choices
            .iter()
            .find(|c| c.choice_set_id == ARCANIST_METAMAGIC_KNOWLEDGE_CHOICE_ID)
            .expect("a composed Arcanist must have the canonical Metamagic Knowledge choice seeded");
        assert_eq!(metamagic_choice.selection_id, EMPOWER_SPELL_METAMAGIC_SELECTION);

        let fighter_input = compose_character_input(&request_for("fighter-no-arcanist-seed", 1));
        assert!(
            fighter_input.chosen.spells_selected.is_empty(),
            "a composed Fighter must not receive the Arcanist-only starter spell: {:?}",
            fighter_input.chosen.spells_selected
        );
        assert!(
            !fighter_input
                .chosen
                .selected_choices
                .iter()
                .any(|c| c.choice_set_id == ARCANIST_METAMAGIC_KNOWLEDGE_CHOICE_ID),
            "a composed Fighter must not receive the Arcanist-only Metamagic Knowledge choice: {:?}",
            fighter_input.chosen.selected_choices
        );
    }

    /// **The milestone test**: a freshly composed Arcanist, with NO
    /// manual spell/choice selection added by the caller, must reach
    /// `Computed` purely from what `compose_character_input` itself
    /// seeds -- mirroring `wizard_level1_reaches_computed_from_compose_character_input_alone`
    /// exactly. This is the exact starting state `create_character`
    /// builds and tries to save -- proving Arcanist is now genuinely
    /// product-reachable through the real creation flow, not just
    /// engine-Computed in a hand-built test fixture.
    #[test]
    fn arcanist_level1_reaches_computed_from_compose_character_input_alone() {
        let character_input = compose_character_input(&arcanist_request_for("arcanist-starter-computed", 1));

        let receipt = build_pilot_headless_receipt(&character_input);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "a freshly composed Arcanist level 1 must reach Computed with no caller-added \
             spells/choices, proving the starter-spell + Metamagic Knowledge seed together \
             break the last remaining gap: {:?}",
            receipt.computation.diagnostics
        );
    }

    /// Backlog item 9a (risks-and-open-questions.md): `spells_selected`
    /// wasn't exposed through `load_saved_character`'s response, same shape
    /// of gap as item 8's `selected_feats`. A composed Wizard already has
    /// the seeded starter spell (Known + Prepared), so this is a real
    /// non-empty round-trip proof, not just the empty case.
    #[test]
    fn load_saved_character_surfaces_persisted_spells_selected() {
        let character_id = "pf1-adapter-spells-selected-exposure";
        let root = tempdir("spells-selected-exposure");
        let envelope = SavedCharacterEnvelope {
            character_id: character_id.to_owned(),
            revision_id: format!("{character_id}.rev.1"),
            revision_kind: SavedCharacterRevisionKind::Authoritative,
            saved_at: TEST_SAVED_AT.to_owned(),
            schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
            app_or_runtime_version: "codex-dev".to_owned(),
            content_or_rules_provenance: SOURCE_PACKAGE_ID.to_owned(),
            game_system: GAME_SYSTEM_ID.to_owned(),
            latest_authoritative_revision_ref: format!("{character_id}.rev.1"),
            display_label: "Pf1Adapter Spells Selected Exposure Test".to_owned(),
            character_input: compose_character_input(&wizard_request_for(character_id, 1)),
        };
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let loaded = Pf1Adapter
            .load_saved_character(&root)
            .expect("load_saved_character should succeed");

        assert_eq!(
            loaded.spells_selected.len(),
            2,
            "the seeded starter spell's Known + Prepared entries must both surface: {:?}",
            loaded.spells_selected
        );
        assert!(loaded.spells_selected.iter().any(|s| s.spell_id == WIZARD_STARTER_SPELL_ID
            && s.source_class_id == WIZARD_CLASS_ID
            && matches!(s.acquisition_mode, crate::character_hub::AcquisitionModeDto::Known)));
        assert!(loaded.spells_selected.iter().any(|s| s.spell_id == WIZARD_STARTER_SPELL_ID
            && s.source_class_id == WIZARD_CLASS_ID
            && matches!(s.acquisition_mode, crate::character_hub::AcquisitionModeDto::Prepared)));

        std::fs::remove_dir_all(&root).ok();
    }

    /// A minimal saved character for the chooser-target tests below.
    fn chooser_test_envelope(character_id: &str) -> SavedCharacterEnvelope {
        SavedCharacterEnvelope {
            character_id: character_id.to_owned(),
            revision_id: format!("{character_id}.rev.1"),
            revision_kind: SavedCharacterRevisionKind::Authoritative,
            saved_at: TEST_SAVED_AT.to_owned(),
            schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
            app_or_runtime_version: "codex-dev".to_owned(),
            content_or_rules_provenance: SOURCE_PACKAGE_ID.to_owned(),
            game_system: GAME_SYSTEM_ID.to_owned(),
            latest_authoritative_revision_ref: format!("{character_id}.rev.1"),
            display_label: "Chooser Target Test".to_owned(),
            character_input: compose_character_input(&request_for("race:human", 1)),
        }
    }

    /// Every freshly created character carries the canonical Fighter
    /// bonus-feat seed (`choice:fighter_bonus_feat ->
    /// feat:weapon_focus:weapon:longsword`), so the payload must surface a
    /// real, non-empty target rather than only proving the empty case.
    #[test]
    fn load_saved_character_surfaces_resolved_chooser_feat_targets() {
        let character_id = "pf1-adapter-chooser-targets-exposure";
        let root = tempdir("chooser-targets-exposure");
        let envelope = SavedCharacterEnvelope {
            character_id: character_id.to_owned(),
            revision_id: format!("{character_id}.rev.1"),
            revision_kind: SavedCharacterRevisionKind::Authoritative,
            saved_at: TEST_SAVED_AT.to_owned(),
            schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
            app_or_runtime_version: "codex-dev".to_owned(),
            content_or_rules_provenance: SOURCE_PACKAGE_ID.to_owned(),
            game_system: GAME_SYSTEM_ID.to_owned(),
            latest_authoritative_revision_ref: format!("{character_id}.rev.1"),
            display_label: "Pf1Adapter Chooser Targets Exposure Test".to_owned(),
            character_input: compose_character_input(&request_for("race:human", 1)),
        };
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let loaded = Pf1Adapter
            .load_saved_character(&root)
            .expect("load_saved_character should succeed");

        let weapon_focus = loaded
            .chosen_feat_targets
            .iter()
            .find(|entry| entry.feat_id.contains("weapon_focus") || entry.feat_id == "Weapon Focus")
            .unwrap_or_else(|| {
                panic!(
                    "Weapon Focus's seeded target must surface: {:?}",
                    loaded.chosen_feat_targets
                )
            });
        assert_eq!(weapon_focus.target_kind, "Weapon");
        assert_eq!(
            weapon_focus.targets,
            vec!["longsword".to_owned()],
            "the seeded legacy compound target must resolve, not read as untargeted"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// The write path this whole task exists to create: a chooser feat added
    /// with a target must persist a real `SelectedChoice`, and that target
    /// must come back out through the load payload.
    #[test]
    fn adding_a_chooser_feat_with_a_target_persists_and_surfaces_it() {
        let root = tempdir("add-chooser-feat-with-target");
        let envelope = chooser_test_envelope("add-chooser-feat-with-target");
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        add_feat_selection_at_root(&root, "Skill Focus", Some("Perception"), TEST_SAVED_AT)
            .expect("adding a chooser feat with a target should succeed");

        let loaded = Pf1Adapter
            .load_saved_character(&root)
            .expect("load_saved_character should succeed");

        let skill_focus = loaded
            .chosen_feat_targets
            .iter()
            .find(|entry| entry.feat_id == "Skill Focus")
            .unwrap_or_else(|| {
                panic!("Skill Focus must surface: {:?}", loaded.chosen_feat_targets)
            });
        assert_eq!(skill_focus.target_kind, "Skill");
        assert_eq!(skill_focus.targets, vec!["Perception".to_owned()]);

        std::fs::remove_dir_all(&root).ok();
    }

    /// A chooser feat may legitimately be added without naming its target
    /// yet. That must persist the feat and record no choice -- never a
    /// seeded default, per the same no-silent-seeding rule the producers
    /// follow.
    #[test]
    fn adding_a_chooser_feat_without_a_target_seeds_nothing() {
        let root = tempdir("add-chooser-feat-no-target");
        let envelope = chooser_test_envelope("add-chooser-feat-no-target");
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        add_feat_selection_at_root(&root, "Skill Focus", None, TEST_SAVED_AT)
            .expect("adding a chooser feat without a target should succeed");

        let loaded = Pf1Adapter
            .load_saved_character(&root)
            .expect("load_saved_character should succeed");

        let skill_focus = loaded
            .chosen_feat_targets
            .iter()
            .find(|entry| entry.feat_id == "Skill Focus")
            .expect("the feat is held, so it must be reported as untargeted");
        assert!(
            skill_focus.targets.is_empty(),
            "no target may be invented: {skill_focus:?}"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_target_for_a_feat_that_takes_none_is_rejected() {
        assert!(resolve_feat_target_choice("feat:toughness", Some("Longsword")).is_err());
        assert!(resolve_feat_target_choice("Weapon Focus", Some("   ")).is_err());
        // The legitimate shapes still pass.
        assert!(resolve_feat_target_choice("feat:toughness", None).is_ok());
        assert!(resolve_feat_target_choice("Weapon Focus", Some("Rapier")).is_ok());
    }

    /// The prefix and choice set must come from the feat's own contract, not
    /// be assembled by callers -- otherwise a caller could write a selection
    /// the producers cannot read.
    #[test]
    fn a_resolved_target_uses_the_feats_own_contract() {
        let choice = resolve_feat_target_choice("Improved Critical", Some("Rapier"))
            .expect("valid")
            .expect("a chooser feat with a target yields a choice");
        assert_eq!(choice.choice_set_id, "choice:improved_critical_target");
        assert_eq!(choice.selection_id, "weapon:Rapier");
    }

    /// The multiclass-dip mirror of the test above: leveling a Wizard class
    /// entry onto an existing character (not fresh creation) must also
    /// reach `Computed` with no manual spell selection, proving
    /// `apply_level_up`'s new-class-entry branch seeds the same starter
    /// spell `compose_character_input` does.
    #[test]
    fn wizard_multiclass_dip_reaches_computed_from_apply_level_up_alone() {
        let mut character_input = compose_character_input(&request_for("fighter-then-wizard-dip", 1));
        apply_level_up(&mut character_input, WIZARD_CLASS_ID);

        let receipt = build_pilot_headless_receipt(&character_input);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "multiclassing Wizard onto an existing Fighter must reach Computed with no \
             caller-added spells, proving apply_level_up's new-class-entry branch seeds the \
             same starter spell compose_character_input does: {:?}",
            receipt.computation.diagnostics
        );
    }

    // ----- Rogue end-to-end UI reachability audit (v0.6 alpha swarm) -----
    //
    // Investigated with the same rigor as the Wizard chain: does Rogue
    // actually reach Computed through the real UI creation/level-up path,
    // not just via hand-built test fixtures? Unlike Wizard, Rogue has no
    // bespoke extra posture gate anywhere in pilot_compute.rs (no
    // equivalent of unmet_wizard_spellbook_conditions) -- the one
    // class-conditional sub-check in unmet_combat_posture_conditions is an
    // `is_some()` guard that only ADDS a requirement when Fighter is the
    // dispatch-supported class; it's skipped entirely for Rogue, never
    // blocks it. compose_character_input has no Rogue-specific branch at
    // all (only Wizard gets conditional seeding) -- Rogue receives the
    // exact same fixed loadout as every other non-Wizard class, and task
    // 4's generic chassis dispatch widening already covers it. These two
    // tests confirm empirically, through the real compose_character_input /
    // apply_level_up path (not a hand-built CharacterInput), that this
    // holds for both creation and multiclass dip -- no fix needed, Rogue
    // was already fully reachable.

    #[test]
    fn rogue_level1_reaches_computed_from_compose_character_input_alone() {
        let rogue_request = CreateCharacterRequest {
            class_id: "class:rogue".to_owned(),
            ..request_for("rogue-starter-computed", 1)
        };
        let character_input = compose_character_input(&rogue_request);

        let receipt = build_pilot_headless_receipt(&character_input);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "a freshly composed Rogue level 1 must reach Computed through the real UI creation \
             path, with no gap analogous to Wizard's spellbook posture: {:?}",
            receipt.computation.diagnostics
        );
    }

    #[test]
    fn rogue_multiclass_dip_reaches_computed_from_apply_level_up_alone() {
        let mut character_input = compose_character_input(&request_for("fighter-then-rogue-dip", 1));
        apply_level_up(&mut character_input, "class:rogue");

        let receipt = build_pilot_headless_receipt(&character_input);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "multiclassing Rogue onto an existing Fighter must reach Computed through the real \
             UI level-up path, with no seeding fix needed (unlike Wizard): {:?}",
            receipt.computation.diagnostics
        );
    }

    // ----- Monk end-to-end UI reachability (v0.6 alpha swarm, Path A) -----
    //
    // Monk's engine can already compute a full level-1 build; its one
    // remaining claim-blocking diagnostic
    // (`class_feature.monk.bounded_progression.bonus_feat.unsupported`)
    // fires only because nothing seeds `choice:monk_bonus_feat`, exactly
    // the Sorcerer/Cleric/Druid "no picker exists for this choice set"
    // shape. See `MONK_CLASS_ID`'s own doc comment for why Dodge is the
    // canonical pick.

    /// **The milestone test**: a freshly composed Monk, with NO choice
    /// added by the caller, must reach `Computed` purely from what
    /// `compose_character_input` itself seeds -- mirroring
    /// `arcanist_level1_reaches_computed_from_compose_character_input_alone`
    /// and `wizard_level1_reaches_computed_from_compose_character_input_alone`
    /// exactly. This is the exact starting state `create_character` builds
    /// and tries to save.
    #[test]
    fn monk_level1_reaches_computed_from_compose_character_input_alone() {
        let character_input = compose_character_input(&monk_request_for("monk-starter-computed", 1));

        let receipt = build_pilot_headless_receipt(&character_input);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "a freshly composed Monk level 1 must reach Computed with no caller-added choices, \
             proving the canonical Dodge bonus-feat seed closes the last remaining gap: {:?}",
            receipt.computation.diagnostics
        );
    }

    /// The seed must be genuinely active, not merely recorded: the engine's
    /// `dodge_bonus_feat_is_genuinely_active` gate requires `feat:dodge` to
    /// really be present on `selected_feats` (a Monk who names Dodge in the
    /// slot but does not carry the feat still, correctly, blocks). This
    /// pins that the composed posture satisfies BOTH halves, so the +1
    /// dodge AC bonus this closure claims is one the character really has
    /// -- not a token that merely silences a diagnostic.
    #[test]
    fn composed_monk_carries_both_halves_of_the_dodge_bonus_feat_seed() {
        let character_input = compose_character_input(&monk_request_for("monk-dodge-halves", 1));

        assert!(
            character_input.chosen.selected_choices.iter().any(|c| {
                c.choice_set_id == MONK_BONUS_FEAT_CHOICE_ID
                    && c.selection_id == DODGE_FEAT_SELECTION
            }),
            "the composed Monk must carry the canonical bonus-feat choice: {:?}",
            character_input.chosen.selected_choices
        );
        assert!(
            character_input
                .chosen
                .selected_feats
                .iter()
                .any(|feat| feat == DODGE_FEAT_SELECTION),
            "the composed Monk must genuinely carry feat:dodge, or the seeded choice would be \
             an unmet precondition rather than a real grant: {:?}",
            character_input.chosen.selected_feats
        );

        let receipt = build_pilot_headless_receipt(&character_input);
        assert!(
            receipt.computation.explanations.iter().any(
                |e| e.id == "class_feature.monk.bounded_progression.bonus_feat.dodge_active"
            ),
            "the engine must emit the real dodge_active grounding record, proving the seed is \
             resolved rather than merely tolerated: {:?}",
            receipt.computation.explanations
        );
    }

    /// The composed Witch really carries the canonical Flight hex, and it
    /// really reaches `Computed` through the production compose path --
    /// both halves, so a seed that silences a diagnostic without producing
    /// a computable character would still fail here.
    #[test]
    fn a_composed_witch_gets_the_canonical_flight_hex_and_computes() {
        let witch_input = compose_character_input(&witch_request_for("witch-seed", 1));

        assert!(
            witch_input.chosen.selected_choices.iter().any(|c| {
                c.choice_set_id == WITCH_HEX_CHOICE_ID
                    && c.selection_id == FLIGHT_HEX_SELECTION
            }),
            "a composed Witch must carry the canonical Flight hex: {:?}",
            witch_input.chosen.selected_choices
        );

        let receipt = build_pilot_headless_receipt(&witch_input);
        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "a composed Witch must reach Computed: {:?}",
            receipt.computation.diagnostics
        );
    }

    /// The composed Shaman really carries the canonical Life Spirit and
    /// really computes.
    #[test]
    fn a_composed_shaman_gets_the_canonical_life_spirit_and_computes() {
        let shaman_input = compose_character_input(&shaman_request_for("shaman-seed", 1));

        assert!(
            shaman_input.chosen.selected_choices.iter().any(|c| {
                c.choice_set_id == SHAMAN_SPIRIT_CHOICE_ID
                    && c.selection_id == LIFE_SPIRIT_SELECTION
            }),
            "a composed Shaman must carry the canonical Life Spirit: {:?}",
            shaman_input.chosen.selected_choices
        );

        let receipt = build_pilot_headless_receipt(&shaman_input);
        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "a composed Shaman must reach Computed: {:?}",
            receipt.computation.diagnostics
        );
    }

    /// The composed level-2 Barbarian really carries the canonical
    /// Superstition rage power selection, and the real headless receipt
    /// really carries the grounded save-bonus record -- both halves, so a
    /// seed that lands the choice without the engine ever picking it up
    /// would still fail here. Unlike the Witch/Shaman seeds above, a
    /// Barbarian already reaches `Computed` without this seed (see
    /// `BARBARIAN_RAGE_POWER_CHOICE_ID`'s own doc comment), so this test
    /// checks the grounded explanation record directly rather than the
    /// `Computed` status alone.
    #[test]
    fn a_composed_level2_barbarian_gets_the_canonical_superstition_rage_power_and_computes() {
        let barbarian_input = compose_character_input(&barbarian_request_for("barbarian-seed", 2));

        assert!(
            barbarian_input.chosen.selected_choices.iter().any(|c| {
                c.choice_set_id == BARBARIAN_RAGE_POWER_CHOICE_ID
                    && c.selection_id == SUPERSTITION_RAGE_POWER_SELECTION
            }),
            "a composed level-2 Barbarian must carry the canonical Superstition rage power: {:?}",
            barbarian_input.chosen.selected_choices
        );

        let receipt = build_pilot_headless_receipt(&barbarian_input);
        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "a composed level-2 Barbarian must reach Computed: {:?}",
            receipt.computation.diagnostics
        );
        assert!(
            receipt.computation.explanations.iter().any(
                |e| e.id == "class_feature.barbarian.rage_power.superstition.save_bonus"
            ),
            "the engine must emit the real Superstition save-bonus grounding record, proving \
             the seed is resolved rather than merely tolerated: {:?}",
            receipt.computation.explanations
        );
    }

    /// The Unchained Barbarian's own analogue of the test above -- SD31-E4-F2-004.
    /// A SEPARATE choice-set id from the base class's own seed (verified
    /// directly, not merely asserted an id string differs): the grounded
    /// explanation carries the `pu.unchained_barbarian.` namespace, never the
    /// base class's `class_feature.barbarian.` one.
    #[test]
    fn a_composed_level2_unchained_barbarian_gets_the_canonical_superstition_rage_power_and_computes()
    {
        let input = compose_character_input(&unchained_barbarian_request_for(
            "unchained-barbarian-seed",
            2,
        ));

        assert!(
            input.chosen.selected_choices.iter().any(|c| {
                c.choice_set_id == UNCHAINED_BARBARIAN_RAGE_POWER_CHOICE_ID
                    && c.selection_id == SUPERSTITION_RAGE_POWER_SELECTION
            }),
            "a composed level-2 Unchained Barbarian must carry the canonical Superstition rage \
             power under its OWN choice-set id: {:?}",
            input.chosen.selected_choices
        );

        let receipt = build_pilot_headless_receipt(&input);
        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "a composed level-2 Unchained Barbarian must reach Computed: {:?}",
            receipt.computation.diagnostics
        );
        assert!(
            receipt.computation.explanations.iter().any(
                |e| e.id == "class_feature.pu.unchained_barbarian.rage_power.superstition.save_bonus"
            ),
            "the engine must emit the real Unchained Superstition save-bonus grounding record, \
             under its own class-scoped id, proving the seed is resolved rather than merely \
             tolerated: {:?}",
            receipt.computation.explanations
        );
    }

    /// A level-1 Barbarian must NOT receive the seed -- the corpus's own
    /// Rage Power grant starts at 2nd level, and seeding the choice slot
    /// below that level would be dead input the engine's own `level <
    /// grant_level` guard silently ignores, masking a future regression in
    /// that guard rather than proving anything about this seed's own
    /// level gate.
    #[test]
    fn a_composed_level1_barbarian_gets_no_rage_power_seed() {
        let barbarian_input = compose_character_input(&barbarian_request_for("barbarian-level1", 1));
        assert!(
            !barbarian_input
                .chosen
                .selected_choices
                .iter()
                .any(|c| c.choice_set_id == BARBARIAN_RAGE_POWER_CHOICE_ID),
            "a composed level-1 Barbarian must not receive the Rage Power seed: {:?}",
            barbarian_input.chosen.selected_choices
        );
    }

    /// Both seeds are class-scoped: no other class may pick either up,
    /// mirroring `a_composed_fighter_gets_no_arcanist_seed`'s own negative
    /// check. Also pins that Witch and Shaman do NOT cross-seed each other
    /// -- their hex/spirit lists are parallel but entirely distinct corpus
    /// records (Shaman's `Shaman Hex ~ Charm` carries its own
    /// `ShamanCharmHexDuration`/`ShamanCharmHexDC`, Witch's carries
    /// `WitchCharmSteps`/`WitchHexDC_Charm`), so a shared seed would be
    /// exactly the "shared name is not a shared thing" error.
    #[test]
    fn the_witch_and_shaman_seeds_do_not_leak_across_classes() {
        let fighter_input = compose_character_input(&request_for("fighter-no-seed", 1));
        for choice_set in [WITCH_HEX_CHOICE_ID, SHAMAN_SPIRIT_CHOICE_ID] {
            assert!(
                !fighter_input
                    .chosen
                    .selected_choices
                    .iter()
                    .any(|c| c.choice_set_id == choice_set),
                "a composed Fighter must not receive {choice_set}: {:?}",
                fighter_input.chosen.selected_choices
            );
        }

        let witch_input = compose_character_input(&witch_request_for("witch-no-spirit", 1));
        assert!(
            !witch_input
                .chosen
                .selected_choices
                .iter()
                .any(|c| c.choice_set_id == SHAMAN_SPIRIT_CHOICE_ID),
            "a composed Witch must not receive the Shaman Spirit choice: {:?}",
            witch_input.chosen.selected_choices
        );

        let shaman_input = compose_character_input(&shaman_request_for("shaman-no-hex", 1));
        assert!(
            !shaman_input
                .chosen
                .selected_choices
                .iter()
                .any(|c| c.choice_set_id == WITCH_HEX_CHOICE_ID),
            "a composed Shaman must not receive the Witch Hex choice: {:?}",
            shaman_input.chosen.selected_choices
        );
    }

    /// Leveling a seeded Witch/Shaman must stay `Computed` at every step to
    /// the PF1 cap. `apply_level_up` takes the increment-existing-level
    /// branch for both, so the creation-time seed simply persists and no
    /// second seeding site is owed -- established empirically here rather
    /// than assumed, exactly as `monk_stays_computed_leveling_all_the_way_to_20`
    /// did for Monk.
    #[test]
    fn the_seeded_witch_and_shaman_stay_computed_leveling_all_the_way_to_20() {
        for (class_id, request) in [
            (WITCH_CLASS_ID, witch_request_for("witch-level-sweep", 1)),
            (SHAMAN_CLASS_ID, shaman_request_for("shaman-level-sweep", 1)),
        ] {
            let mut character_input = compose_character_input(&request);

            for expected_level in 2..=20u8 {
                apply_level_up(&mut character_input, class_id);

                assert_eq!(
                    character_input.chosen.class_levels,
                    vec![CharacterClassLevel {
                        class_id: class_id.to_owned(),
                        level: expected_level
                    }],
                    "apply_level_up must increment the existing {class_id} entry"
                );

                let receipt = build_pilot_headless_receipt(&character_input);
                assert_eq!(
                    receipt.status,
                    HeadlessReceiptStatus::Computed,
                    "{class_id} leveled to {expected_level} through the real level-up path \
                     must stay Computed: {:?}",
                    receipt.computation.diagnostics
                );
            }
        }
    }

    /// The seed is Monk-only: no other class may pick up a
    /// `choice:monk_bonus_feat` entry, mirroring
    /// `a_composed_fighter_gets_no_arcanist_seed`'s own negative check.
    #[test]
    fn a_composed_fighter_gets_no_monk_bonus_feat_seed() {
        let fighter_input = compose_character_input(&request_for("fighter-no-monk-seed", 1));

        assert!(
            !fighter_input
                .chosen
                .selected_choices
                .iter()
                .any(|c| c.choice_set_id == MONK_BONUS_FEAT_CHOICE_ID),
            "a composed Fighter must not receive the Monk-only bonus-feat choice: {:?}",
            fighter_input.chosen.selected_choices
        );
    }

    /// Leveling a seeded Monk must stay `Computed` at every step to the PF1
    /// cap: `apply_level_up` takes the increment-existing-level branch here,
    /// so the creation-time seed simply persists and no second seeding site
    /// is owed. This also pins that the further bonus-feat slots PF1 grants
    /// at Monk 2/6/10 (`choice:monk_bonus_feat_2/_3/_4`) are
    /// recognized-when-present but never claim-blocking, so widening the
    /// level range cannot silently reintroduce a blocker.
    #[test]
    fn monk_stays_computed_leveling_all_the_way_to_20() {
        let mut character_input = compose_character_input(&monk_request_for("monk-level-sweep", 1));

        for expected_level in 2..=20u8 {
            apply_level_up(&mut character_input, MONK_CLASS_ID);

            assert_eq!(
                character_input.chosen.class_levels,
                vec![CharacterClassLevel {
                    class_id: MONK_CLASS_ID.to_owned(),
                    level: expected_level
                }],
                "apply_level_up must increment the existing Monk entry, not add a second one"
            );

            let receipt = build_pilot_headless_receipt(&character_input);
            assert_eq!(
                receipt.status,
                HeadlessReceiptStatus::Computed,
                "a Monk leveled up to {expected_level} through the real level-up path must stay \
                 Computed: {:?}",
                receipt.computation.diagnostics
            );
        }
    }

    /// The creation-side mirror: `levelOptions` in `characterHubModel.ts`
    /// feeds the create-character form's level dropdown, which composes
    /// directly at the chosen level rather than leveling up to it. The
    /// engine computes Monk at all 20 (`cargo run --bin v06_class_state_dump`
    /// reports `levels_blocked: []`), and this pins that same truth through
    /// the real production compose path -- so the UI's conservative
    /// `[1]` range is a deliberate, documented UI-verification lag, not an
    /// engine limit hiding behind it.
    #[test]
    fn monk_reaches_computed_at_every_created_level() {
        for level in 1..=20u8 {
            let character_input =
                compose_character_input(&monk_request_for("monk-created-at-level", level));
            let receipt = build_pilot_headless_receipt(&character_input);

            assert_eq!(
                receipt.status,
                HeadlessReceiptStatus::Computed,
                "a freshly composed Monk at level {level} must reach Computed: {:?}",
                receipt.computation.diagnostics
            );
        }
    }

    /// Monk's `CLASS_OPTIONS` entry in `characterHubModel.ts` is being
    /// promoted from `human-diagnostics-only` to `full`, and that label
    /// means specifically "reaches `Computed` for ANY race in
    /// `RACE_OPTIONS`". Nothing in the Monk seam is race-gated
    /// (`supported_monk_level` matches on class levels only, and the Dodge
    /// cross-check reads `selected_feats`, which the Monk branch's own
    /// `choice:monk_bonus_feat` seed backs for every race), but the label
    /// must be earned rather than assumed -- so
    /// this pins it against the real race roster the UI actually offers.
    #[test]
    fn monk_level1_reaches_computed_for_every_race_the_ui_offers() {
        for race_id in [
            "race:human",
            "race:dwarf",
            "race:elf",
            "race:gnome",
            "race:half-elf",
            "race:half-orc",
            "race:halfling",
        ] {
            let request = CreateCharacterRequest {
                race_id: race_id.to_owned(),
                ..monk_request_for("monk-any-race", 1)
            };
            let receipt = build_pilot_headless_receipt(&compose_character_input(&request));

            assert_eq!(
                receipt.status,
                HeadlessReceiptStatus::Computed,
                "Monk level 1 must reach Computed for {race_id}, or the `full` support label in \
                 characterHubModel.ts's CLASS_OPTIONS would overclaim: {:?}",
                receipt.computation.diagnostics
            );
        }
    }

    // ----- The seed must not claim a feat no slot granted -----

    /// **The honesty test.** `compose_character_input` seeds `feat:dodge`
    /// onto `selected_feats` for EVERY freshly created character, and the
    /// Feats tab renders `selected_feats` verbatim
    /// (`CharacterSheet.tsx`'s `selectedFeats` prop), so a player who never
    /// picked Dodge is shown Dodge on their sheet.
    ///
    /// For two postures that claim is genuinely backed by a slot that
    /// really grants the feat, and those stay: a **Human** carries
    /// `choice:human_bonus_feat -> feat:dodge`, and a **Monk** carries
    /// `choice:monk_bonus_feat -> feat:dodge`. Both are real PF1 bonus-feat
    /// slots, and the engine cross-checks each against `selected_feats`
    /// before grounding anything.
    ///
    /// For every other posture no seeded slot grants Dodge at all. A Dwarf
    /// Fighter level 1 has exactly two feat slots
    /// (`choice:level_1_character_feat`, already spent on Power Attack, and
    /// `choice:fighter_bonus_feat`, already spent on Weapon Focus), so the
    /// Dodge on its sheet is a third feat PF1 never gave it.
    ///
    /// This is the no-stub doctrine's "no fixture-only data in production
    /// paths" rule applied to a claimed *character fact* rather than a
    /// claimed *number*.
    #[test]
    fn a_composed_non_human_non_monk_character_does_not_claim_a_feat_no_slot_granted() {
        let request = CreateCharacterRequest {
            race_id: "race:dwarf".to_owned(),
            ..request_for("dwarf-fighter-honest-feats", 1)
        };
        let character_input = compose_character_input(&request);

        let grants_dodge = character_input.chosen.selected_choices.iter().any(|choice| {
            choice.selection_id == DODGE_FEAT_SELECTION
                && (choice.choice_set_id == HUMAN_BONUS_FEAT_CHOICE_ID
                    || choice.choice_set_id == MONK_BONUS_FEAT_CHOICE_ID)
        });
        assert!(
            !grants_dodge,
            "precondition: a Dwarf Fighter must have no seeded slot that grants Dodge, or this \
             test is not exercising the unbacked-claim case: {:?}",
            character_input.chosen.selected_choices
        );

        assert!(
            !character_input
                .chosen
                .selected_feats
                .iter()
                .any(|feat| codex::rules_core::feat_identity::same(feat, DODGE_FEAT_SELECTION)),
            "a freshly composed Dwarf Fighter must NOT carry {DODGE_FEAT_SELECTION}: no seeded \
             choice slot grants it, so the Feats tab would show the player a feat they never \
             picked and PF1 never gave them: {:?}",
            character_input.chosen.selected_feats
        );
    }

    /// The other half of the honesty fix, and the one that makes it safe:
    /// dropping the unbacked Dodge claim must NOT blank the character. The
    /// combat baseline used to *require* `feat:dodge`
    /// (`unmet_combat_posture_conditions`), so a character without it got
    /// a claim-blocking `combat.baseline_unsupported`, an armor class of 0,
    /// a melee attack bonus of 0, and -- because `create_character` refuses
    /// to persist anything that is not `Computed` -- could not be created
    /// at all. Dodge is now a conditional *contribution* rather than a
    /// precondition: a character without it computes the same armor class
    /// exactly one point lower, honestly.
    #[test]
    fn a_composed_non_human_character_still_computes_without_the_dodge_claim() {
        let dwarf = compose_character_input(&CreateCharacterRequest {
            race_id: "race:dwarf".to_owned(),
            ..request_for("dwarf-fighter-still-computes", 1)
        });
        let receipt = build_pilot_headless_receipt(&dwarf);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "dropping the unbacked Dodge claim must not re-block a Dwarf Fighter -- an honest \
             sheet that cannot be saved is not an improvement: {:?}",
            receipt.computation.diagnostics
        );

        // And the armor class is a real, lower number -- not a blanked zero.
        let human = compose_character_input(&request_for("human-fighter-with-dodge", 1));
        let human_receipt = build_pilot_headless_receipt(&human);
        assert_eq!(
            receipt.computation.baseline_armor_class + 1,
            human_receipt.computation.baseline_armor_class,
            "the Dodge-less Dwarf's armor class must be exactly the +1 dodge bonus lower than \
             the Human's (who really does have Dodge via choice:human_bonus_feat), not zeroed"
        );
        assert!(
            receipt.computation.baseline_armor_class > 0,
            "the Dodge-less armor class must be a real computed number, not a blanked 0"
        );
    }

    /// The multiclass-dip mirror. Monk's bonus-feat seam sits behind
    /// `supported_monk_level` (a SINGLE-class Monk). Before SD-36 F3b a
    /// Fighter who dipped Monk never reached it, so this passed with no Monk
    /// seed -- the mix silently dropped Monk's own "no bonus feat chosen"
    /// blocker. Since F3b a mix carries each class's isolated-run blocking
    /// lines, so the dip needs the same second seeding site Wizard and
    /// Arcanist have; this pins that the real UI level-up path supplies it.
    /// A real Computed assertion, not merely "the Monk diagnostic is
    /// absent".
    #[test]
    fn monk_multiclass_dip_reaches_computed_from_apply_level_up_alone() {
        let mut character_input = compose_character_input(&request_for("fighter-then-monk-dip", 1));
        apply_level_up(&mut character_input, MONK_CLASS_ID);

        let receipt = build_pilot_headless_receipt(&character_input);

        assert_eq!(
            receipt.status,
            HeadlessReceiptStatus::Computed,
            "multiclassing Monk onto an existing Fighter must reach Computed through the real \
             UI level-up path: {:?}",
            receipt.computation.diagnostics
        );
    }

    // ----- Real spell slot-budget enforcement (v0.6 alpha swarm) -----
    //
    // Frontend found this live while chasing an unrelated cosmetic issue:
    // parse_wizard_spellbook_spell_id (pilot_compute.rs) only ever
    // recognized the synthetic `<school>.<level>.<name>` convention, so
    // real catalog spell_ids (e.g. "Magic Missile", the literal key
    // spell_catalog.rs hands the frontend picker) silently failed to parse
    // and were dropped from unmet_wizard_spellbook_conditions's slot-budget
    // consumption count -- a Wizard could add unlimited real spells with
    // zero slot enforcement. Fixed by teaching that function to resolve
    // real SPELL_LIST keys directly (no corpus needed -- it's a compiled-in
    // static table, not the same headless/corpus-aware wall that blocked
    // AC widening).
    //
    // This test reproduces frontend's exact live-verified numbers through
    // the real command surface (not a parser-only unit test, per explicit
    // instruction): a level-1 Wizard's 1st-level budget is 2 slots (base 1
    // + specialist bonus 1, Int 10 = +0 bonus). Magic Missile (Evocation,
    // cost 1) + Alarm (Abjuration, cost 1) = 2 consumed, exactly at
    // capacity -- both accepted. Grease (Conjuration, cost 1) as a third
    // prepared 1st-level spell pushes consumption to 3, over budget --
    // must be honestly Blocked and never persisted.
    #[test]
    fn wizard_spell_slot_budget_rejects_a_third_spell_that_exceeds_capacity() {
        let character_id = "pf1-adapter-wizard-slot-budget";
        let root = tempdir("wizard-slot-budget");
        let mut character_input = compose_character_input(&wizard_request_for(character_id, 1));
        character_input.chosen.spells_selected.clear();
        let envelope = SavedCharacterEnvelope {
            character_id: character_id.to_owned(),
            revision_id: format!("{character_id}.rev.1"),
            revision_kind: SavedCharacterRevisionKind::Authoritative,
            saved_at: TEST_SAVED_AT.to_owned(),
            schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
            app_or_runtime_version: "codex-dev".to_owned(),
            content_or_rules_provenance: SOURCE_PACKAGE_ID.to_owned(),
            game_system: GAME_SYSTEM_ID.to_owned(),
            latest_authoritative_revision_ref: format!("{character_id}.rev.1"),
            display_label: "Pf1Adapter Wizard Slot Budget Test".to_owned(),
            character_input,
        };
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let first = record_and_prepare_spell_selection_at_root(
            &root,
            "Magic Missile",
            WIZARD_CLASS_ID,
            "2026-07-23T01:00:00Z",
        )
        .expect("first spell call should not error");
        assert!(
            matches!(first, CreateCharacterResponse::Saved { .. }),
            "Magic Missile alone (1 of 2 slots) must be accepted: {first:?}"
        );

        let second = record_and_prepare_spell_selection_at_root(
            &root,
            "Alarm",
            WIZARD_CLASS_ID,
            "2026-07-23T02:00:00Z",
        )
        .expect("second spell call should not error");
        assert!(
            matches!(second, CreateCharacterResponse::Saved { .. }),
            "Magic Missile + Alarm (2 of 2 slots, exactly at capacity) must be accepted: \
             {second:?}"
        );

        let third = record_and_prepare_spell_selection_at_root(
            &root,
            "Grease",
            WIZARD_CLASS_ID,
            "2026-07-23T03:00:00Z",
        )
        .expect("third spell call should not error");
        assert!(
            matches!(third, CreateCharacterResponse::Blocked { .. }),
            "a third prepared 1st-level spell (3 of 2 slots) must be honestly Blocked, proving \
             real catalog spells now count against the slot budget: {third:?}"
        );

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        let prepared: Vec<&str> = reloaded
            .character_input
            .chosen
            .spells_selected
            .iter()
            .filter(|s| s.acquisition_mode == AcquisitionMode::Prepared)
            .map(|s| s.spell_id.as_str())
            .collect();
        assert_eq!(
            prepared,
            vec!["Magic Missile", "Alarm"],
            "the Blocked third call must not have persisted Grease: {prepared:?}"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// The single most important regression guard for item 3: proves the
    /// bootstrap deadlock is real through the actual persistence command
    /// (add_spell_selection_at_root, called twice, single-mode each time,
    /// exactly how a real UI would call the existing command) and that
    /// record_and_prepare_spell_selection_at_root breaks it.
    ///
    /// A real `compose_character_input`-created Wizard no longer starts
    /// with an empty spellbook (a later fix seeds one canonical starter
    /// spell precisely to route around this deadlock at class-acquisition
    /// time, since nothing could otherwise grow a spellbook that could
    /// never be saved in the first place) -- so this test explicitly clears
    /// `spells_selected` back to empty first, to keep proving the
    /// underlying single-mode-mutation mechanism this deadlock came from,
    /// as a standing regression guard for why the starter-spell seed
    /// exists.
    #[test]
    fn add_spell_selection_at_root_cannot_bootstrap_a_wizard_spellbook_from_zero() {
        let character_id = "pf1-adapter-wizard-bootstrap-deadlock";
        let root = tempdir("wizard-bootstrap-deadlock");
        let mut character_input = compose_character_input(&wizard_request_for(character_id, 1));
        character_input.chosen.spells_selected.clear();
        let envelope = SavedCharacterEnvelope {
            character_id: character_id.to_owned(),
            revision_id: format!("{character_id}.rev.1"),
            revision_kind: SavedCharacterRevisionKind::Authoritative,
            saved_at: TEST_SAVED_AT.to_owned(),
            schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
            app_or_runtime_version: "codex-dev".to_owned(),
            content_or_rules_provenance: SOURCE_PACKAGE_ID.to_owned(),
            game_system: GAME_SYSTEM_ID.to_owned(),
            latest_authoritative_revision_ref: format!("{character_id}.rev.1"),
            display_label: "Pf1Adapter Wizard Bootstrap Test".to_owned(),
            character_input,
        };
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let known_only = add_spell_selection_at_root(
            &root,
            "Light",
            WIZARD_CLASS_ID,
            AcquisitionMode::Known,
            "2026-07-21T01:00:00Z",
        )
        .expect("known-only call should not error");
        assert!(
            matches!(known_only, CreateCharacterResponse::Blocked { .. }),
            "recording alone (nothing prepared yet) must stay honestly Blocked, proving the \
             deadlock is real: {known_only:?}"
        );

        let prepared_only = add_spell_selection_at_root(
            &root,
            "Light",
            WIZARD_CLASS_ID,
            AcquisitionMode::Prepared,
            "2026-07-21T02:00:00Z",
        )
        .expect("prepared-only call should not error");
        assert!(
            matches!(prepared_only, CreateCharacterResponse::Blocked { .. }),
            "the first call never persisted, so this loads the original empty spellbook again \
             and is also Blocked (prepared spell isn't in the still-empty recorded set): \
             {prepared_only:?}"
        );

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert!(
            reloaded.character_input.chosen.spells_selected.is_empty(),
            "neither Blocked call should have persisted anything: {:?}",
            reloaded.character_input.chosen.spells_selected
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// The fix: one atomic call breaks the deadlock the previous test
    /// proves. Same explicit-empty-spellbook setup as that test, for the
    /// same reason (a real `compose_character_input`-created Wizard no
    /// longer starts empty since the starter-spell seed landed).
    #[test]
    fn record_and_prepare_spell_selection_at_root_breaks_the_bootstrap_deadlock() {
        let character_id = "pf1-adapter-wizard-bootstrap-fix";
        let root = tempdir("wizard-bootstrap-fix");
        let mut character_input = compose_character_input(&wizard_request_for(character_id, 1));
        character_input.chosen.spells_selected.clear();
        let envelope = SavedCharacterEnvelope {
            character_id: character_id.to_owned(),
            revision_id: format!("{character_id}.rev.1"),
            revision_kind: SavedCharacterRevisionKind::Authoritative,
            saved_at: TEST_SAVED_AT.to_owned(),
            schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
            app_or_runtime_version: "codex-dev".to_owned(),
            content_or_rules_provenance: SOURCE_PACKAGE_ID.to_owned(),
            game_system: GAME_SYSTEM_ID.to_owned(),
            latest_authoritative_revision_ref: format!("{character_id}.rev.1"),
            display_label: "Pf1Adapter Wizard Bootstrap Fix Test".to_owned(),
            character_input,
        };
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let response = record_and_prepare_spell_selection_at_root(
            &root,
            "Light",
            WIZARD_CLASS_ID,
            "2026-07-21T01:00:00Z",
        )
        .expect("record-and-prepare call should not error");

        match response {
            CreateCharacterResponse::Saved { .. } => {}
            CreateCharacterResponse::Blocked { diagnostics } => {
                panic!(
                    "one atomic record+prepare call must reach Computed on the first spell, \
                     breaking the bootstrap deadlock, got: {diagnostics:?}"
                );
            }
        }

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        let spells = &reloaded.character_input.chosen.spells_selected;
        assert_eq!(spells.len(), 2, "must persist both the Known and Prepared entries: {spells:?}");
        assert!(spells.iter().any(|s| s.acquisition_mode == AcquisitionMode::Known));
        assert!(spells.iter().any(|s| s.acquisition_mode == AcquisitionMode::Prepared));

        // Once bootstrapped, the plain single-mode command works normally
        // for a second spell -- proves this fix doesn't change
        // add_spell_selection's own behavior, just breaks the first-spell
        // deadlock.
        let second = add_spell_selection_at_root(
            &root,
            "Light",
            WIZARD_CLASS_ID,
            AcquisitionMode::Known,
            "2026-07-21T02:00:00Z",
        )
        .expect("a second known-only call should not error");
        assert!(
            matches!(second, CreateCharacterResponse::Saved { .. }),
            "once bootstrapped, plain add_spell_selection must work normally: {second:?}"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    // ----- The Known path's own correctness rule reaches the UI command -----
    //
    // `unmet_wizard_spellbook_conditions` validated the prepared set three
    // ways and the recorded (`Known`) set exactly once: that it was
    // non-empty. Nothing checked a recorded spell was a wizard spell at
    // all, and `CharacterSheet.tsx`'s Add Spell picker writes
    // `acquisitionMode: 'Known'` for every non-bootstrap add against the
    // unfiltered 1185-record catalog -- so a Wizard 1 could pick any of the
    // 543 records on no wizard list and it persisted to disk. These two
    // tests drive the exact command the picker calls
    // (`add_spell_selection_at_root`, `AcquisitionMode::Known`) and pin the
    // two halves of the rule apart, because they are different rules.

    /// A composed Wizard 1, saved exactly as `create_character` saves it,
    /// then asked to record a Cleric/Druid/Bard spell. The command must
    /// refuse and persist nothing.
    fn seeded_wizard_root(character_id: &str, dir_label: &str) -> std::path::PathBuf {
        let root = tempdir(dir_label);
        let character_input = compose_character_input(&wizard_request_for(character_id, 1));
        let envelope = SavedCharacterEnvelope {
            character_id: character_id.to_owned(),
            revision_id: format!("{character_id}.rev.1"),
            revision_kind: SavedCharacterRevisionKind::Authoritative,
            saved_at: TEST_SAVED_AT.to_owned(),
            schema_version: CURRENT_SAVED_CHARACTER_SCHEMA_VERSION,
            app_or_runtime_version: "codex-dev".to_owned(),
            content_or_rules_provenance: SOURCE_PACKAGE_ID.to_owned(),
            game_system: GAME_SYSTEM_ID.to_owned(),
            latest_authoritative_revision_ref: format!("{character_id}.rev.1"),
            display_label: "Pf1Adapter Wizard Known-Spell Rule Test".to_owned(),
            character_input,
        };
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");
        root
    }

    #[test]
    fn add_spell_selection_refuses_a_known_spell_that_is_not_on_the_wizard_list() {
        let root = seeded_wizard_root("pf1-adapter-wizard-offlist", "wizard-known-offlist");

        let response = add_spell_selection_at_root(
            &root,
            "Cure Light Wounds",
            WIZARD_CLASS_ID,
            AcquisitionMode::Known,
            "2026-07-31T01:00:00Z",
        )
        .expect("the command itself should not error -- it reports a refusal, not a crash");

        let CreateCharacterResponse::Blocked { diagnostics } = response else {
            panic!(
                "recording a Cleric/Druid/Bard spell under class:wizard must be refused: \
                 {response:?}"
            );
        };
        let joined = diagnostics
            .iter()
            .map(|d| d.message.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            joined.contains("Cure Light Wounds") && joined.contains("wizard spell list"),
            "the refusal the player sees must name the spell and the rule it broke, got: \
             {joined}"
        );

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert!(
            !reloaded
                .character_input
                .chosen
                .spells_selected
                .iter()
                .any(|s| s.spell_id == "Cure Light Wounds"),
            "a Blocked mutation must persist nothing: {:?}",
            reloaded.character_input.chosen.spells_selected
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// The other half, and the reason this is not the Prepared rule: PF1
    /// CRB *Spellbooks* caps the two free spells gained at each new level
    /// ("of spell levels he can cast"), but *Spells Copied from Another's
    /// Spellbook or a Scroll* places no character-level restriction at all.
    /// A Wizard 1 recording a 9th-level **wizard** spell is a legal PF1
    /// character who simply cannot prepare it, so the command accepts it.
    #[test]
    fn add_spell_selection_accepts_a_known_wizard_spell_above_the_castable_level() {
        let root = seeded_wizard_root("pf1-adapter-wizard-scribe", "wizard-known-scribe");

        // The "copy" way: the "add" way refuses a level not yet castable (`spell.not_castable_yet`).
        let response = add_spell_selection_by_way_at_root(
            &root,
            "Tsunami",
            WIZARD_CLASS_ID,
            AcquisitionMode::Known,
            SpellWayIn::Copy,
            "2026-07-31T01:00:00Z",
        )
        .expect("record call should not error");

        assert!(
            matches!(response, CreateCharacterResponse::Saved { .. }),
            "copying a 9th-level wizard spell into a Wizard 1's spellbook is legal PF1 and \
             must not be refused: {response:?}"
        );

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert!(
            reloaded
                .character_input
                .chosen
                .spells_selected
                .iter()
                .any(|s| s.spell_id == "Tsunami"
                    && s.acquisition_mode == AcquisitionMode::Known),
            "and it must actually persist: {:?}",
            reloaded.character_input.chosen.spells_selected
        );

        // The half that IS gated: preparing it stays refused, so accepting
        // the record above did not quietly open the casting path.
        let prepared = add_spell_selection_at_root(
            &root,
            "Tsunami",
            WIZARD_CLASS_ID,
            AcquisitionMode::Prepared,
            "2026-07-31T02:00:00Z",
        )
        .expect("prepare call should not error");
        assert!(
            matches!(prepared, CreateCharacterResponse::Blocked { .. }),
            "preparing a 9th-level spell at wizard level 1 must stay refused: {prepared:?}"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn add_spell_selection_at_root_advances_revision_id() {
        let character_id = "pf1-adapter-revision-spell";
        let root = tempdir("revision-spell");
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let response = add_spell_selection_at_root(
            &root,
            "Mage Armor",
            "class:wizard",
            AcquisitionMode::Known,
            "2026-07-21T01:00:00Z",
        )
        .expect("add-spell call should not error");

        match response {
            CreateCharacterResponse::Saved { .. } => {}
            CreateCharacterResponse::Blocked { diagnostics } => {
                panic!("adding a spell must reach Computed, got: {diagnostics:?}")
            }
        }

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert_eq!(
            reloaded.revision_id,
            format!("{character_id}.rev.2"),
            "add_spell_selection must advance revision_id, not just saved_at"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// A second consecutive mutation keeps advancing (`.rev.2` -> `.rev.3`),
    /// proving the counter is real, not a second hardcoded constant —
    /// mirrors `reSaveCharacter`'s own equivalent proof test.
    #[test]
    fn mutate_saved_character_at_root_keeps_advancing_across_repeated_calls() {
        let character_id = "pf1-adapter-revision-repeated";
        let root = tempdir("revision-repeated");
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        level_up_character_at_root(
            &root,
            FIGHTER_CLASS_ID,
            Vec::new(),
            None,
            "2026-07-21T01:00:00Z",
        )
        .expect("first level up should not error");
        let after_first = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert_eq!(after_first.revision_id, format!("{character_id}.rev.2"));

        add_equipment_selection_at_root(
            &root,
            "item:dagger",
            ActiveState::EquippedActive,
            "2026-07-21T02:00:00Z",
        )
        .expect("add-equipment should not error");
        let after_second = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert_eq!(after_second.revision_id, format!("{character_id}.rev.3"));

        std::fs::remove_dir_all(&root).ok();
    }

    /// `Pf1Adapter::level_up` (the trait-surface-named inherent method) must
    /// delegate to the exact same real implementation, not a second
    /// parallel one.
    #[test]
    fn pf1_adapter_level_up_delegates_to_the_real_implementation() {
        let character_id = "pf1-adapter-struct-level-up";
        let root = tempdir("struct-level-up");
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        let adapter = Pf1Adapter;
        let response = adapter
            .level_up(&root, FIGHTER_CLASS_ID, Vec::new(), None, "2026-07-21T01:00:00Z")
            .expect("level up call should not error");

        match response {
            CreateCharacterResponse::Saved { summary, .. } => {
                assert_eq!(summary.class_summary, "class:fighter:2");
            }
            CreateCharacterResponse::Blocked { diagnostics } => {
                panic!("Human Fighter level 1 -> 2 must reach Computed, got: {diagnostics:?}")
            }
        }

        let reloaded = SavedCharacterStore::load(&root).expect("reload should succeed");
        assert_eq!(reloaded.revision_id, format!("{character_id}.rev.2"));

        std::fs::remove_dir_all(&root).ok();
    }

    /// `impl RuleSystemAdapter for Pf1Adapter` — proves `Pf1Adapter` genuinely
    /// implements the full seven-method trait surface (criterion 3.1's
    /// `rule_system_adapter.rs`) with real, wired behavior end to end, the
    /// same way `rule_system_adapter.rs`'s own `TestPf1Delegate` test proved
    /// the trait was *implementable* — this proves the *real* extracted
    /// `Pf1Adapter` type is the implementation, not a parallel test-only one.
    #[test]
    fn pf1_adapter_implements_rule_system_adapter_end_to_end() {
        let adapter: Box<dyn RuleSystemAdapter> = Box::new(Pf1Adapter);
        assert_eq!(adapter.rule_system_id(), "pf1");

        let character_id = "pf1-adapter-trait-impl";
        let characters_root = tempdir("trait-impl-root");
        let root = characters_root.join(character_id);
        let envelope = seed_envelope(character_id, 1);
        SavedCharacterStore::save(&envelope, &root).expect("seed save should succeed");

        // chassis_resolve: real compute over a real CharacterInput.
        let chassis = adapter.chassis_resolve(&envelope.character_input);
        assert_eq!(chassis.base_attack_bonus, 1, "human fighter level 1 chassis");

        // level_up: register A2's multiclass-safe dispatch, exercised via a
        // single-delta call here (the multiclass case is proven directly in
        // `src/rules_core/level_up.rs`'s own tests).
        let deltas = [ClassLevelDelta {
            class_id: FIGHTER_CLASS_ID.to_owned(),
            from_level: 1,
            to_level: 2,
        }];
        let plan = adapter.level_up(&envelope.character_input, &deltas);
        assert!(
            !plan.automatic_features.is_empty(),
            "Fighter 1 -> 2 should grant at least one automatic feature"
        );

        // list_saved_characters / load_saved_character: real disk I/O,
        // reusing `character_hub`'s own mapping instead of re-deriving it.
        let listing = adapter
            .list_saved_characters(&characters_root)
            .expect("list_saved_characters should succeed");
        assert!(listing.characters.iter().any(|c| c.character_id == character_id));

        let loaded = adapter
            .load_saved_character(&root)
            .expect("load_saved_character should succeed");
        assert_eq!(loaded.summary.character_id, character_id);
        assert!(loaded.snapshot.is_some());
        // Backlog item 8 (risks-and-open-questions.md): the Feat picker
        // needs a character's full persisted feat list, not just feats
        // added in the current session. Fighter's fixed loadout seeds
        // three feats at composition time, so a freshly-seeded, never-
        // mutated character is proof the load path surfaces persisted
        // feats verbatim, not merely session-appended ones.
        assert_eq!(
            loaded.selected_feats,
            vec![
                "feat:power_attack".to_owned(),
                "feat:dodge".to_owned(),
                "feat:weapon_focus".to_owned(),
            ]
        );
        // Backlog item 9a: this Fighter fixture has no spells at all --
        // proves the empty case round-trips honestly (not fabricated
        // entries). See `load_saved_character_surfaces_persisted_spells_selected`
        // below for the non-empty Wizard case.
        assert!(loaded.spells_selected.is_empty());

        // append_to_character: real corpus-validated batch append.
        let append_result = adapter
            .append_to_character(
                &root,
                &[ItemToAppendDto {
                    item_id: "Dagger (Base)".to_owned(),
                    active_state: crate::character_hub::ActiveStateDto::EquippedActive,
                }],
                "2026-07-21T01:00:00Z",
            )
            .expect("append_to_character should not error");
        assert!(append_result.success, "appending a real item should succeed: {:?}", append_result.error);

        // recompute: real read-and-recompute, no mutation.
        let recomputed = adapter.recompute(&root, character_id);
        assert!(recomputed.success, "recompute should succeed: {:?}", recomputed.error);

        // save_character: real re-save via the revision-conflict-checked path.
        let reloaded_after_append =
            SavedCharacterStore::load(&root).expect("reload after append should succeed");
        let saved = adapter
            .save_character(&root, &reloaded_after_append.revision_id, "2026-07-21T02:00:00Z")
            .expect("save_character should not error");
        assert!(saved.success, "save_character should succeed: {:?}", saved.error);

        let conflict = adapter
            .save_character(&root, "stale-revision-not-on-disk", "2026-07-21T03:00:00Z")
            .expect("save_character should not error even on a conflict rejection");
        assert!(!conflict.success);
        assert_eq!(conflict.error.as_deref(), Some("revision_conflict"));

        std::fs::remove_dir_all(&characters_root).ok();
    }
}
