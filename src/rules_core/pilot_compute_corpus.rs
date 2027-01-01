//! SD-19 corpus-aware compute seam.
//!
//! Wraps [`compute_pilot_base_chassis`] with corpus-derived spell-school
//! and equipment contributions, without modifying `pilot_compute.rs`
//! itself — every landed SD-18 cycle keeps calling the chassis function
//! unchanged. See
//! `programs/codex/requirements/SD-19-corpus-aware-compute-seam/technical-design.md`
//! §1 for the design.
//!
//! This module's own `Pf1SchoolId`/`RuleSetId` types come from `rules_tables`
//! (the SD-19 foundation slice); `PilotReceipt` in the doctrine doc's
//! illustrative code does not exist in this repo — the real chassis
//! function returns `PilotBaseChassisComputation`, which is what `base`
//! wraps here.
//!
//! Resolution here is deliberately **generic**: it reads a resolved
//! corpus record's own school/category rather than dispatching through
//! per-school/per-category files (operator-confirmed 2026-07-16, see the
//! review note atop `technical-design.md`). This satisfies the
//! seam-shapes-correctness proof at slice-ship, before any loop cycle has
//! landed. Future SD-19 cycles ground *evidence tier* (matrix row
//! promotion, exhaustive per-school/category coverage) rather than
//! writing new dispatch code.

use std::collections::BTreeMap;

use crate::rules_core::character_input::{ActiveState, CharacterInput, EquipmentSelection};
use crate::rules_core::damage_total::{resolve_base_damage_dice, resolve_critical_multiplier, weapon_critical_threat_range};
use crate::rules_core::encumbrance::{compute_encumbrance_sized, EncumbranceComputation, EncumbranceLevel};
use crate::rules_core::contract::encumbrance_size;
use crate::rules_core::equipment_effects::{compute_equipment_effects, stand_in_record, EquipmentEffects};
use crate::rules_core::equipment_resolver::{equipment_converted_resolve, equipment_id_resolve};
use crate::rules_core::pilot_compute::character_size;
use crate::rules_core::pilot_compute::{
    apply_human_ability_bonus, armor_class_bonuses_to_cmd, armor_training_level, character_is_proficient_with, choice_selection, worn_defense,
    class_armor_class_bonuses, class_armor_class_bonuses_not_against_touch, class_combat_maneuver_bonus,
    combat_maneuver_bonus, combat_maneuver_defense, compute_pilot_base_chassis,
    equipped_weapon_stat_block, feat_derived_pillar_contributions, per_weapon_combat_rows, fighter_armor_training,
    fighter_level_in_mix, flat_footed_armor_class, iterative_attack_rows, touch_armor_class,
    finesse_attack_ability_modifier, has_supported_class_chassis, normalize_weapon_identity, require_active_state,
    ArmorClassPart, ArmorClassParts, ComputationExplanation, FeatDerivedPillarContributions,
    weapon_focus_bonus_for, weapon_specialization_bonus_for, weapon_training_bonus_for,
    selected_skill_climb_is_class_skill, selected_skill_ranks,
    selected_skill_intimidate_is_class_skill, selected_skill_swim_is_class_skill,
    selected_skill_class_skill_unknowns,
    supported_fighter_level, PilotBaseChassisComputation, ARMOR_CLASS_BASE, CLASS_SKILL_BONUS,
    CLIMB_SKILL_ID, FIGHTER_BONUS_FEAT_CHOICE_ID, FIGHTER_CLASS_ID,
    INTIMIDATE_SKILL_ID, MAX_SUPPORTED_FIGHTER_LEVEL, MAX_SUPPORTED_WIZARD_LEVEL,
    POWER_ATTACK_ITEM_ID, SWIM_SKILL_ID,
    is_weapon_focus_on_a_weapon,
    WEAPON_NONPROFICIENCY_ATTACK_PENALTY, WIZARD_CLASS_ID,
};
use crate::rules_core::pilot_compute::feat_skill_bonus_sheet_rules::worn_item_attack_terms;
use crate::rules_core::rules_catalog::crb::spell_list::Pf1SchoolId;
use crate::rules_core::rules_catalog::RuleSetId;
use crate::rules_core::source_content::SourcePackageContent;
use crate::rules_core::spell_resolver::spell_id_resolve;

/// Corpus-augmented compute result. Wraps the existing chassis
/// computation and adds a corpus-derived section carrying the
/// spell-coverage and equipped-items contributions produced by the seam.
#[derive(Debug, Clone, PartialEq)]
pub struct CorpusPilotReceipt {
    /// The unchanged chassis computation from `compute_pilot_base_chassis`.
    pub base: PilotBaseChassisComputation,
    /// The corpus-derived contributions grounded by this call. Empty when
    /// the input carried no `spells_selected` or `equipment_selections`
    /// entries that resolved against the corpus.
    pub corpus_derived: CorpusDerivedSection,
}

/// Per-domain corpus-derived contributions.
///
/// Deliberately does NOT derive `Default`. It did until `encumbrance` was
/// added, but the derive had no call site anywhere in the workspace, and a
/// defaulted `EncumbranceComputation` would have to invent a carrying
/// capacity for a Strength score nobody supplied -- a fabricated rules
/// value of exactly the kind this crate refuses to produce. Every
/// construction of this type goes through `compute_pilot_with_corpus`,
/// which has a real `CharacterInput` to derive all of it from.
#[derive(Debug, Clone, PartialEq)]
pub struct CorpusDerivedSection {
    pub school_coverage: BTreeMap<Pf1SchoolId, SchoolCoverage>,
    pub equipped_items: Vec<ResolvedEquipment>,
    /// v0.6 alpha swarm item 1, shape (c): the real, corpus-resolved
    /// aggregate equipment-effect totals (`armor_class_delta`,
    /// `armor_check_penalty_total`, `max_dex_cap`, `spell_failure_chance`,
    /// and the bounded single-weapon `attack_bonus_delta`) for the
    /// character's currently `EquippedActive` items, via the same
    /// already-existing `equipment_effects::compute_equipment_effects`
    /// `contract::to_pilot_receipt` already calls for `PilotReceipt`.
    /// Deliberately NOT wired into the claim-gated `PilotBaseChassisComputation`
    /// pillars (`baseline_armor_class`, `baseline_melee_attack_bonus`,
    /// `selected_skill_modifiers`) this receipt's own `base` field carries —
    /// this is an additive, explicitly-not-claim-gated section, the same
    /// posture `equipped_items` above already has.
    pub equipment_effects: EquipmentEffects,
    /// v0.6 alpha swarm (QA finding, 2026-07-24): every `spells_selected`
    /// entry whose `spell_id` did NOT resolve against `corpus` -- verbatim,
    /// not deduplicated against `school_coverage`. Before this field, an
    /// unresolved selection simply vanished from every corpus-derived
    /// output with no trace at all (the loop below `continue`s past it) --
    /// for the desktop app specifically, whose only bundled `corpus` is a
    /// deliberately tiny ~4-record demo fixture
    /// (`apps/desktop/src-tauri/src/corpus_fixtures.rs`), this meant a
    /// real, disk-persisted selection outside that tiny bundle looked
    /// identical to "nothing selected" -- a silent, honest-looking display
    /// bug, not a data-loss bug (the underlying `CharacterInput` field was
    /// never touched). This field makes that absence traceable rather than
    /// silent, matching this crate's "never fabricate, never silently
    /// drop" discipline. Whether/how a caller surfaces this to a user is
    /// its own decision -- this field only guarantees the information
    /// exists to make that decision with.
    pub unresolved_spell_ids: Vec<String>,
    /// Mirrors `unresolved_spell_ids` exactly, for
    /// `equipment_selections[].item_id` that did not resolve against
    /// `corpus`.
    pub unresolved_equipment_item_ids: Vec<String>,
    /// Real carried weight, PF1 carrying-capacity thresholds, load tier,
    /// and that tier's own max-Dex/armor-check penalties
    /// (`encumbrance::compute_encumbrance`).
    ///
    /// `contract::to_pilot_receipt` already computed this for
    /// `PilotReceipt`, but the desktop app reaches the engine through
    /// *this* function, not `contract.rs` -- so before this field, every
    /// weight and encumbrance number the engine computes was unreachable
    /// from the UI. Same additive, explicitly-not-claim-gated posture as
    /// `equipment_effects` above.
    ///
    /// Unlike `equipment_effects`/`equipped_items`, this is NOT scoped to
    /// `EquippedActive` -- a `SelectedInactive` item (owned, in the pack,
    /// simply not worn) still weighs something, matching
    /// `contract::to_pilot_receipt`'s own reasoning.
    pub encumbrance: EncumbranceComputation,
}

/// A canonical Paizo-table-cell reference. Non-`None` proves the corpus
/// record the seam resolved lives at a specific cell of the rule-set's
/// source-book table, not just "a corpus record exists."
#[derive(Debug, Clone, PartialEq)]
pub struct TableCellRef {
    pub rule_set: RuleSetId,
    pub table: String,
    pub row_key: String,
    pub column_key: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchoolCoverage {
    pub school: Pf1SchoolId,
    /// Corpus spell identities (see `spell_resolver`'s doc comment on why
    /// this is the spell's `name`, not a `KEY:` token), sorted.
    pub spells: Vec<String>,
    pub table_cell: Option<TableCellRef>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedEquipment {
    pub item_id: String,
    pub equipment_record_name: String,
    pub equipment_record_key: String,
    pub derived_stats: DerivedEquipmentStats,
    pub table_cell: Option<TableCellRef>,
    /// v0.6 alpha swarm items 1+27 sub-task 6: the resolved records for
    /// this selection's own `applied_modifiers` item_ids (see
    /// `character_input::EquipmentSelection`'s doc comment) -- e.g. a
    /// resolved "+1 Enhancement to Weapon" attached to this Longsword.
    /// Empty for a selection with no `applied_modifiers`, or whose
    /// modifiers all failed to resolve (those land in
    /// `CorpusDerivedSection::unresolved_equipment_item_ids` instead, same
    /// as any other unresolved equipment identity).
    pub applied_modifiers: Vec<ResolvedEquipment>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DerivedEquipmentStats {
    pub armor_bonus: Option<i16>,
    pub attack_bonus: Option<i16>,
    pub max_dex: Option<i16>,
    pub spell_failure: Option<f32>,
}

/// The corpus-aware compute seam. Computes the unchanged chassis, then
/// resolves every `spells_selected` / `equipment_selections` entry
/// against the corpus, grouping resolved spells by school and wrapping
/// resolved equipment with its (currently unpopulated — bounded-baseline
/// non-goal, see `scope-draft.md` §1.1) derived stats.
pub fn compute_pilot_with_corpus(
    input: &CharacterInput,
    corpus: &SourcePackageContent,
) -> CorpusPilotReceipt {
    // The headless rows read the load this path reads (the class armor gate).
    let mut base = {
        let _load = crate::rules_core::encumbrance::SheetLoad::hold(carried_load(input, corpus));
        let _armor = hold_armor_attack_penalty(input, corpus);
        compute_pilot_base_chassis(input)
    };

    let mut school_coverage: BTreeMap<Pf1SchoolId, SchoolCoverage> = BTreeMap::new();
    let mut unresolved_spell_ids = Vec::new();
    for selection in &input.chosen.spells_selected {
        let Some((record, table_cell)) =
            spell_id_resolve(&selection.spell_id, RuleSetId::Crb, corpus)
        else {
            unresolved_spell_ids.push(selection.spell_id.clone());
            continue;
        };
        let Some(school) = record
            .school
            .as_deref()
            .and_then(Pf1SchoolId::from_corpus_str)
        else {
            continue;
        };
        let entry = school_coverage.entry(school).or_insert_with(|| SchoolCoverage {
            school,
            spells: Vec::new(),
            table_cell: table_cell.clone(),
        });
        if !entry.spells.contains(&selection.spell_id) {
            entry.spells.push(selection.spell_id.clone());
        }
        if entry.table_cell.is_none() {
            entry.table_cell = table_cell;
        }
    }
    for coverage in school_coverage.values_mut() {
        coverage.spells.sort();
    }

    let mut equipped_items = Vec::new();
    let mut unresolved_equipment_item_ids = Vec::new();
    for selection in &input.chosen.equipment_selections {
        let Some((record, table_cell)) =
            equipment_id_resolve(&selection.item_id, RuleSetId::Crb, corpus)
        else {
            unresolved_equipment_item_ids.push(selection.item_id.clone());
            continue;
        };
        // SD-35 `AT-35-E6-003-RULED` cycle 13: `record` is the settled
        // `CorpusEquipmentRecord` now, and `identity` IS the KEY-or-name rule
        // `equipment_key_token` applied to the parser row before the move.
        let key = record.identity.clone();

        // v0.6 alpha swarm items 1+27 sub-task 6: resolve this selection's
        // own `applied_modifiers` the same way the selection itself just
        // resolved -- an unresolvable modifier item_id lands in the same
        // flat `unresolved_equipment_item_ids` list a top-level
        // unresolvable selection would (frontend's existing
        // `UnresolvedNotice` already renders off that one list, so this
        // needs no new surfaced-list wiring).
        let mut applied_modifiers = Vec::new();
        for modifier_item_id in &selection.applied_modifiers {
            let Some((modifier_record, modifier_table_cell)) =
                equipment_id_resolve(modifier_item_id, RuleSetId::Crb, corpus)
            else {
                unresolved_equipment_item_ids.push(modifier_item_id.clone());
                continue;
            };
            let modifier_key = modifier_record.identity.clone();
            applied_modifiers.push(ResolvedEquipment {
                item_id: modifier_item_id.clone(),
                equipment_record_name: modifier_record.name.clone(),
                equipment_record_key: modifier_key,
                derived_stats: DerivedEquipmentStats::default(),
                table_cell: modifier_table_cell,
                applied_modifiers: Vec::new(),
            });
        }

        equipped_items.push(ResolvedEquipment {
            item_id: selection.item_id.clone(),
            equipment_record_name: record.name.clone(),
            equipment_record_key: key,
            derived_stats: DerivedEquipmentStats::default(),
            table_cell,
            applied_modifiers,
        });
    }

    // v0.6 alpha swarm item 1, shape (c): mirrors `contract::to_pilot_receipt`'s
    // own `EquippedActive`-only filtering exactly (a `SelectedInactive` or
    // `Absent` item contributes no armor/attack/skill effect, only
    // `equipped_items` above tracks identity for everything owned).
    let equipped: Vec<EquipmentSelection> = input
        .chosen
        .equipment_selections
        .iter()
        .filter(|selection| selection.active_state == ActiveState::EquippedActive)
        .cloned()
        .collect();
    let equipment_effects = compute_equipment_effects(&equipped, corpus);
    base.explanations.extend(item_spell_rows(&equipped, corpus));

    // Carrying capacity needs the effective Strength *score* (not the
    // modifier `base` carries), and reads the unfiltered selection list --
    // both matching `contract::to_pilot_receipt`'s own encumbrance wiring
    // exactly. The explanation `apply_human_ability_bonus` would push is
    // discarded: `compute_pilot_base_chassis` above already pushed it once,
    // for real, into `base`; pushing it again would duplicate an id.
    let mut discarded_explanations = Vec::new();
    let effective_ability_scores = apply_human_ability_bonus(input, &mut discarded_explanations);
    // Creature size scales carrying capacity, matching
    // `contract::to_pilot_receipt`'s own encumbrance wiring exactly -- the
    // same shared `encumbrance_size` seam, so the two receipts
    // cannot drift apart on size again. An unresolvable race pushes that
    // seam's claim-blocking diagnostic onto `base` rather than silently
    // computing at Medium.
    let (size, size_diagnostic) = encumbrance_size(input);
    base.diagnostics.extend(size_diagnostic);
    let encumbrance = compute_encumbrance_sized(
        &input.chosen.equipment_selections,
        corpus,
        effective_ability_scores.strength,
        size,
        &[],
        &[],
        &[],
        &[],
        &[],
        crate::rules_core::pilot_compute::character_legs(input),
    );

    CorpusPilotReceipt {
        base,
        corpus_derived: CorpusDerivedSection {
            school_coverage,
            equipped_items,
            equipment_effects,
            unresolved_spell_ids,
            unresolved_equipment_item_ids,
            encumbrance,
        },
    }
}

/// One row per spell an item worn or held (`EquippedActive`) lets its user cast, from the item's
/// record: `item_spell.<item>.<spell>`, its value the uses (0 at will), its detail the item, the spell,
/// the uses and the caster level. The Spells tab's Items section reads these rows.
pub fn item_spell_rows(equipped: &[EquipmentSelection], corpus: &SourcePackageContent) -> Vec<ComputationExplanation> {
    let slug = |text: &str| text.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
    let mut rows: Vec<ComputationExplanation> = Vec::new();
    for selection in equipped.iter().filter(|selection| selection.active_state == ActiveState::EquippedActive) {
        let Some(record) = equipment_converted_resolve(&selection.item_id, corpus) else { continue };
        for spell in &record.item_spells {
            let id = format!("item_spell.{}.{}", slug(&record.identity), slug(&spell.spell));
            if rows.iter().any(|row| row.id == id) {
                continue;
            }
            let caster_level = spell.caster_level.as_deref().map(|level| format!(", caster level {level}")).unwrap_or_default();
            let prerequisite = if spell.prerequisite { " (the item states a prerequisite)" } else { "" };
            rows.push(ComputationExplanation {
                id,
                value: i16::try_from(spell.times).unwrap_or(i16::MAX),
                detail: format!("{}: {}, {}{caster_level}{prerequisite}", record.identity, spell.spell, spell.uses),
            });
        }
    }
    rows
}

/// v0.6 alpha swarm items 1+27 sub-task 4: real, corpus-resolved
/// `baseline_melee_attack_bonus`/`baseline_armor_class`, replacing
/// `pilot_compute::compute_combat_baseline`'s hardcoded arithmetic (which
/// has zero corpus access by construction, living in the headless layer).
///
/// **Widens armor/shield to any resolvable loadout** -- every
/// `EquippedActive` selection must resolve against `corpus` into a known
/// equipment-table category (mirroring the "corpus-resolved-with-known-math
/// or absent" requirement `items-1-and-27-scoping.md` Part B describes),
/// instead of requiring the exact Chain Shirt / shield-absent posture. Real
/// `armor_class_delta`/`max_dex_cap` (`equipment_effects::compute_equipment_effects`,
/// already summing every resolved armor+shield item) replace the old
/// Chain-Shirt-specific constants.
///
/// **Deliberately keeps the weapon requirement unchanged** (must still be
/// exactly the Longsword) and the `Weapon Focus` feat requirement unchanged
/// (contributing its existing fixed bonus) -- weapon-
/// loadout widening is a distinct, later increment: Fighter Weapon
/// Training's attack bonus is itself hardcoded to the Longsword's "Heavy
/// Blades" weapon-training group, and widening the weapon would need a
/// real weapon-to-training-group mapping this crate does not have yet.
/// Whether the remaining feat *requirement* (as opposed to feat *effects*,
/// already covered by the "never block on an unrecognized feat effect"
/// policy) gets widened is a separate, undecided question, not part of this
/// slice. `Dodge`'s requirement HAS since been dropped -- it is now a
/// conditional contribution below rather than a precondition, because
/// requiring it forced character creation to claim the feat for characters
/// no slot had granted it to.
///
/// `melee_attack_bonus` is base attack + Strength + size (ruling Q-E1.7-1),
/// the fixed path's number: a weapon's enhancement, focus and training are
/// on that weapon's own line (`combat.weapon_attack_bonus.<line>`).
///
/// Returns `Err` with the unmet-condition messages (mirroring
/// `unmet_combat_posture_conditions`'s own message shape) when any
/// requirement fails, including the case where 2+ real weapons are
/// equipped alongside the required Longsword (the attack bonus is
/// genuinely ambiguous then, same honest-absence reasoning
/// `EquipmentEffects.attack_bonus_delta` already uses).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusAwareCombatBaseline {
    pub melee_attack_bonus: i16,
    pub armor_class: i16,
    /// SD-40 E2.7: the terms `armor_class` adds, by PF1 bonus type; `armor_class` is their total.
    pub armor_class_parts: ArmorClassParts,
    /// SD-27, `decisions.md §28` defect 1: PF1 touch Armor Class -- `armor_class`
    /// above with the contributors a touch attack ignores removed. On this path
    /// that is the whole resolved armor+shield delta, since the corpus-aware
    /// formula grounds no natural-armor term.
    pub touch_armor_class: i16,
    /// SD-27, `decisions.md §28` flat-footed defect: PF1 flat-footed Armor
    /// Class -- `armor_class` above with the Dexterity bonus and every
    /// dodge-typed bonus removed. On this path the denied set is the
    /// (MAXDEX-capped) Dexterity contribution plus the shared feat seam's own
    /// dodge total; this formula grounds no class-derived dodge bonus and no
    /// Dexterity-substituting ability, so there is nothing else to deny.
    pub flat_footed_armor_class: i16,
    /// PF1 Combat Maneuver Bonus. See `pilot_compute::combat_maneuver_bonus`,
    /// which is the single owner of the formula both paths call.
    pub combat_maneuver_bonus: i16,
    /// PF1 Combat Maneuver Defense. See
    /// `pilot_compute::combat_maneuver_defense`, likewise shared.
    pub combat_maneuver_defense: i16,
}

/// A weapon the CRB table does not hold, read from its record's type tags (`data/equipment_types.json`):
/// `Net (Base)` is `Ranged`, `Thrown`, `Exotic`. `None` unless the tags name a `Weapon` that is not
/// `Ammunition`. The tags give the tier, the group and whether it is swung; a weapon with no
/// tier tag has no proficiency answer, and owes no penalty. Its damage fields are empty: this
/// entry answers the attack roll only, and the Weapons row reads the record's own damage.
pub fn tagged_weapon_entry(identity: &str) -> Option<crate::rules_core::rules_catalog::crb::weapon_tables::WeaponTableEntry> {
    use crate::rules_core::rules_catalog::crb::weapon_tables::{WeaponProficiency, WeaponTableEntry};
    let identity = identity.strip_prefix("item:").unwrap_or(identity);
    let (key, tags) = crate::rules_core::equipment_types::equipment_types().as_ref().ok()?.get_key_value(identity)?;
    let has = |word: &str| tags.iter().any(|tag| tag == word);
    if !has("Weapon") || has("Ammunition") {
        return None;
    }
    let key: &'static str = key.as_str();
    Some(WeaponTableEntry {
        key,
        damage_die: "",
        critical_threat_range_width: 1,
        critical_multiplier: 2,
        proficiency_name: Some(key.strip_suffix(" (Base)").unwrap_or(key)),
        proficiency: if has("Simple") {
            Some(WeaponProficiency::Simple)
        } else if has("Martial") {
            Some(WeaponProficiency::Martial)
        } else if has("Exotic") {
            Some(WeaponProficiency::Exotic)
        } else {
            None
        },
        weapon_group: tags.iter().find_map(|tag| tag.strip_prefix("Weapon Group ")),
        is_melee: has("Melee"),
        is_ranged: has("Ranged"),
    })
}

/// Whether `input` is proficient with a weapon read from its tags: the one verdict a table weapon
/// reads, and `None`, owing no penalty, for a weapon whose tags name no tier (a Tanglefoot Bag).
/// The Market's refusal reads this too.
pub fn tagged_weapon_proficiency(
    input: &CharacterInput,
    weapon: &crate::rules_core::rules_catalog::crb::weapon_tables::WeaponTableEntry,
) -> Option<bool> {
    weapon.proficiency?;
    character_is_proficient_with(input, weapon)
}

/// Whether `input` is proficient with the weapon a record in hand is: the table's verdict, or the
/// tags' when the table does not hold it.
fn held_weapon_proficiency(
    input: &CharacterInput,
    record_key: &str,
    weapon: &crate::rules_core::rules_catalog::crb::weapon_tables::WeaponTableEntry,
    corpus: &SourcePackageContent,
) -> Option<bool> {
    if weapon_table_row_of(record_key, corpus).is_some() {
        character_is_proficient_with(input, weapon)
    } else {
        tagged_weapon_proficiency(input, weapon)
    }
}

/// The weapon a record in hand is: its table row, else what its type tags say, its own or its base
/// item's.
fn weapon_entry_of(
    record_key: &str,
    corpus: &SourcePackageContent,
) -> Option<crate::rules_core::rules_catalog::crb::weapon_tables::WeaponTableEntry> {
    weapon_table_row_of(record_key, corpus).copied().or_else(|| {
        tagged_weapon_entry(record_key).or_else(|| {
            let record = equipment_converted_resolve(record_key, corpus)?;
            tagged_weapon_entry(&record.identity).or_else(|| tagged_weapon_entry(record.base_item.as_deref()?))
        })
    })
}

/// The weapon-table row of a record in hand: its own, or the base item's when it is a variant
/// (`Dagger (Adamantine)` is a Dagger). `None` for a weapon from another book.
fn weapon_table_row_of(
    record_key: &str,
    corpus: &SourcePackageContent,
) -> Option<&'static crate::rules_core::rules_catalog::crb::weapon_tables::WeaponTableEntry> {
    equipped_weapon_stat_block(record_key).or_else(|| {
        let record = equipment_converted_resolve(record_key, corpus)?;
        equipped_weapon_stat_block(record.base_item.as_deref()?)
    })
}

pub fn compute_combat_baseline_from_corpus(
    base: &PilotBaseChassisComputation,
    input: &CharacterInput,
    corpus: &SourcePackageContent,
) -> Result<CorpusAwareCombatBaseline, Vec<String>> {
    let chosen = &input.chosen;
    let mut unmet = Vec::new();

    if !has_supported_class_chassis(input) {
        unmet.push(format!(
            "missing supported {FIGHTER_CLASS_ID} levels 1-{MAX_SUPPORTED_FIGHTER_LEVEL} or \
             {WIZARD_CLASS_ID} levels 1-{MAX_SUPPORTED_WIZARD_LEVEL} chassis"
        ));
    }

    // The Power Attack toggle, off or on (on: its step is on every melee weapon line, `damage_total::power_attack_step`).
    require_active_state(input, POWER_ATTACK_ITEM_ID, &[ActiveState::SelectedInactive, ActiveState::EquippedActive], &mut unmet);

    // v0.6 alpha swarm (creation-seed honesty fix): Dodge is deliberately NOT
    // required, mirroring `pilot_compute::unmet_combat_posture_conditions`'s
    // own change exactly -- see that function for the full reasoning. This
    // path is the one `create_character` actually gates on
    // (`resolve_unified_pilot_snapshot`), so leaving the requirement here
    // would keep every non-Human, non-Monk character uncreatable.
    //
    // SD-42 E4.17 (h): nor is Weapon Focus, mirroring the same function.
    if fighter_level_in_mix(input).is_some() {
        let fighter_bonus_selection = choice_selection(input, FIGHTER_BONUS_FEAT_CHOICE_ID);
        if !is_weapon_focus_on_a_weapon(fighter_bonus_selection) {
            unmet.push(format!(
                "{FIGHTER_BONUS_FEAT_CHOICE_ID} selection must be Weapon Focus on a weapon \
                 (feat:weapon_focus:weapon:<weapon>), got {fighter_bonus_selection:?}"
            ));
        }
    }

    // v0.6 alpha swarm sub-task 4 (real regression found and fixed during
    // sub-task 5's re-verification): deliberately does NOT require every
    // EquippedActive selection to resolve against corpus. The desktop app's
    // real bundled demo corpus (`corpus_fixtures.rs`) has only 2 equipment
    // records -- an earlier version of this function hard-blocked on any
    // OTHER equipped item (e.g. a Dagger added on top of the required
    // Longsword) failing to resolve, which regressed every existing test
    // that equips a second, non-fixed item the old exact-posture gate never
    // cared about. `compute_equipment_effects` already tolerates an
    // unresolvable selection gracefully (skips it, contributes nothing to
    // any total) -- this function trusts that same tolerance rather than
    // re-imposing a stricter, blocking requirement on top of it.
    let equipped: Vec<EquipmentSelection> = chosen
        .equipment_selections
        .iter()
        .filter(|selection| selection.active_state == ActiveState::EquippedActive)
        .cloned()
        .collect();
    let effects = compute_equipment_effects(&equipped, corpus);

    // Ruling Q-E1.7-1: the melee number is base attack + Strength + size, with no weapon term; every
    // weapon's focus, training, finesse, enhancement and proficiency live on its own line
    // (`corpus_weapon_attack_rows`). The first melee weapon in hand is read only for the refusal
    // below, which the fixed path also makes (`combat.baseline_weapon_proficiency_unknown`).
    let main_hand = effects.per_item.iter().find(|item| {
        is_weapon_in_hand(&item.equipment_record_key, corpus)
            // A bow in hand is not swung. The table or the tags say; a weapon neither holds counts as swung.
            && weapon_entry_of(&item.equipment_record_key, corpus).is_none_or(|weapon| weapon.is_melee)
    });
    let weapon = main_hand.and_then(|main| weapon_entry_of(&main.equipment_record_key, corpus));
    // Only the table's answer can refuse; a weapon read from its tags owes the penalty it is known to.
    let on_table = main_hand.is_some_and(|main| weapon_table_row_of(&main.equipment_record_key, corpus).is_some());
    // Unknown, never assumed: refuse rather than guess, as the fixed path does.
    if let Some((weapon, None)) = main_hand
        .zip(weapon.as_ref())
        .map(|(main, weapon)| (weapon, held_weapon_proficiency(input, &main.equipment_record_key, weapon, corpus)))
        .filter(|_| on_table)
    {
        unmet.push(format!(
            "this character's proficiency with {} is unknown (a class in \
             the mix has no ingested weapon-proficiency record), so the nonproficiency \
             penalty cannot be resolved",
            weapon.key
        ));
    }

    if !unmet.is_empty() {
        return Err(unmet);
    }

    // SD-27, decisions.md §28 defect 1 (2026-07-31): resolved once, ahead of
    // both the attack bonus and the Armor Class, because PF1 gives them the
    // SAME size modifier (Table 8-1) and CMB/CMD the opposite-signed special
    // one. The unresolvable-race case refuses rather than assuming Medium --
    // this function's existing contract for an unknown fact, matching the
    // unknown-proficiency case above.
    let Some(size) = character_size(input) else {
        return Err(vec![format!(
            "race {:?} resolves to no ingested race, so its creature size -- and its size \
             modifiers to Armor Class, touch AC, attack rolls, CMB and CMD -- are unknown",
            chosen.race_id
        )]);
    };
    let size_armor_class_modifier = size.armor_class_size_modifier();

    let strength_modifier = base.ability_modifiers.strength;
    let melee_attack_bonus = base.base_attack_bonus + strength_modifier + size_armor_class_modifier;

    let load = carried_load(input, corpus);
    let effective_max_dex = max_dex_cap_from_corpus(input, &effects, load);
    let dexterity_modifier = base.ability_modifiers.dexterity;
    let dexterity_contribution = match effective_max_dex {
        Some(cap) => dexterity_modifier.min(cap),
        None => dexterity_modifier,
    };
    // SD-27 (`decisions.md` §28, feat-seam defect, 2026-07-31): every
    // feat-derived contribution to this path's pillars, from the ONE seam
    // `pilot_compute::compute_combat_baseline` also reads
    // (`pilot_compute::feat_derived_pillar_contributions`).
    //
    // This file used to reference ZERO `feat_effects` producers while its twin
    // referenced 33, and hand-inlined Dodge as its only feat awareness. Since
    // this is the path `resolve_unified_pilot_snapshot` gates on, that made
    // every other wired feat effect invisible on the shipped sheet while its
    // own tests passed: CRB's Athletic, Persuasive and Intimidating Prowess
    // (skills, below) and ARG's Armor of the Pit (natural armor, here) and Sure
    // and Fleet (Climb, below) all moved a number in `pilot_compute.rs` and
    // moved nothing a player could see. Reading the shared struct -- rather
    // than re-deriving a parallel list of feat calls here -- is what makes
    // wiring one path without the other impossible rather than merely
    // discouraged.
    let feat_contributions =
        feat_derived_pillar_contributions(input, strength_modifier);
    // Conditional contribution, not a precondition -- see
    // `pilot_compute::compute_combat_baseline` for the full reasoning.
    let feat_armor_class_bonus = feat_contributions.armor_class_bonus();
    // SD-27, decisions.md §28 defect 1 (2026-07-31): the creature's PF1
    // Table 8-1 size modifier to Armor Class. Applied HERE TOO, not only in
    // `pilot_compute::compute_combat_baseline` -- and for exactly the reason
    // the nonproficiency penalty above states: this is the path
    // `resolve_unified_pilot_snapshot` / `create_character` actually gate on,
    // so it is the one a player's sheet reads, while
    // `matches_the_hardcoded_baseline_exactly_for_every_currently_computed_build`
    // pins the two paths equal. Applying it on one path only would both leave
    // the shipped sheet wrong and break that parity test.
    //
    // Same stacking position and same modifier-type reasoning as the hardcoded
    // path: after the Dexterity contribution, its own PF1 modifier type, one
    // size per creature so non-stacking holds structurally. `size` and
    // `size_armor_class_modifier` are resolved once, above the attack bonus,
    // because attack rolls take the identical Table 8-1 value.
    let mut armor_class_parts = armor_class_parts_from_corpus(
        &effects,
        (dexterity_modifier, effective_max_dex, dexterity_contribution),
        (format!("{size:?}"), size_armor_class_modifier),
        &feat_contributions,
    );
    let worn = worn_defense(input, Some(corpus), load != EncumbranceLevel::Light);
    let class_bonuses = class_armor_class_bonuses(input, &base.ability_modifiers, worn);
    for bonus in &class_bonuses {
        armor_class_parts.add(bonus.part, bonus.words.clone(), bonus.value);
    }
    let shield_focus = shield_focus_bonus(input, worn);
    armor_class_parts.add(ArmorClassPart::Shield, "Shield Focus (CRB: +1 to the AC bonus of the shield in use; Greater Shield Focus +1 more)", shield_focus);
    let disciple = dragon_disciple_natural_armor(input);
    armor_class_parts.add(ArmorClassPart::Natural, "Dragon Disciple Natural Armor Increase (CRB Table 11-4: +1 at 1st, 4th and 7th level, stacking)", disciple);
    let armor_class = armor_class_parts.total();
    debug_assert_eq!(
        armor_class,
        ARMOR_CLASS_BASE + effects.armor_class_delta + dexterity_contribution + size_armor_class_modifier + feat_armor_class_bonus
            + class_bonuses.iter().map(|b| b.value).sum::<i16>()
            + shield_focus
            + disciple,
        "the parts hold every term of this path's sum"
    );

    // SD-27, decisions.md §28 defect 1 (2026-07-31): touch AC / CMB / CMD on
    // the path the shipped sheet reads. All three used to be computed in React
    // (`CharacterSheet.tsx`), size-blind, with touch AC able to contradict this
    // very Armor Class on the same panel.
    //
    // Touch AC is derived by SUBTRACTION from `armor_class` above -- see
    // `pilot_compute::touch_armor_class` for why that shape rather than a
    // parallel formula. The excluded set is what `effects` holds of a type a touch attack ignores
    // (armor, shield, natural armor: a deflection bonus stays) plus the
    // feat-derived NATURAL armor the shared seam resolved -- taken from that
    // seam's own accessor, not by re-listing its fields, so a future natural-armor
    // feat leaves touch AC on both twins at once. The Dexterity contribution,
    // the size modifier and Dodge's dodge bonus are all retained, which is
    // correct for a touch attack.
    let touch = touch_armor_class(
        armor_class,
        effects.armor_class_not_against_touch() + feat_contributions.excluded_from_touch_armor_class()
            + class_armor_class_bonuses_not_against_touch(&class_bonuses)
            + shield_focus
            + disciple,
    );
    // SD-27, decisions.md §28 (flat-footed defect, 2026-07-31): flat-footed AC
    // on the path the shipped sheet reads. It was the LAST of the four defense
    // cells still computed in React (`CharacterSheet.tsx`'s
    // `ac - Math.max(0, dexMod)`, live since `f5117103`), and it was the one
    // that was also arithmetically wrong: it subtracted the Dexterity bonus and
    // stopped, so a character holding Dodge read a flat-footed AC one point
    // higher than PF1 allows.
    //
    // Applied HERE TOO, not only in `pilot_compute::compute_combat_baseline`,
    // for the reason every other cell on this path states: this is the path
    // `resolve_unified_pilot_snapshot` / `create_character` gate on, so it is
    // the number a player's sheet reads, while
    // `every_catalog_feat_moves_both_compute_paths_identically` pins the two
    // paths equal.
    //
    // The denied set, per term of the `armor_class` sum above:
    //   DENIED -- `dexterity_contribution` (bonus only; see
    //     `pilot_compute::flat_footed_armor_class` on why a Dexterity penalty
    //     is kept) and the shared seam's dodge-typed feat total, taken from its
    //     own accessor rather than by re-listing its fields.
    //   KEPT -- `effects.armor_class_delta` less any dodge-typed item, `size_armor_class_modifier`, and the seam's natural-armor
    //     half. None of the three is a dodge bonus or a Dexterity bonus.
    // Uncanny Dodge: the character is never caught flat-footed, so nothing is denied (CRB Rogue 4).
    let flat_footed = if crate::rules_core::pilot_compute::keeps_dexterity_when_flat_footed(input, base) {
        armor_class
    } else {
        flat_footed_armor_class(
            armor_class,
            dexterity_contribution,
            effects.armor_class_lost_flat_footed()
                + feat_contributions.denied_to_flat_footed_armor_class()
                + class_bonuses.iter().filter(|b| !b.kept_when_flat_footed).map(|b| b.value).sum::<i16>(),
        )
    };
    // Shared formulas, deliberately not re-derived: `pilot_compute` owns both,
    // so the two engine paths cannot drift into two different CMB/CMD rules the
    // way they nearly did on the nonproficiency penalty. `dexterity_modifier`
    // is the RAW ability modifier resolved above, not the MAXDEX-capped
    // `dexterity_contribution` -- see `pilot_compute::combat_maneuver_defense`
    // for why that distinction is deliberate and stated rather than guessed.
    let cmb = combat_maneuver_bonus(
        base.base_attack_bonus,
        strength_modifier,
        dexterity_modifier,
        Some(size),
        size.special_size_modifier(),
    ) + class_combat_maneuver_bonus(input);
    let cmd = combat_maneuver_defense(
        base.base_attack_bonus,
        strength_modifier,
        dexterity_modifier,
        size.special_size_modifier(),
    ) + armor_class_bonuses_to_cmd(input, &base.ability_modifiers, worn);

    Ok(CorpusAwareCombatBaseline {
        melee_attack_bonus,
        armor_class,
        armor_class_parts,
        touch_armor_class: touch,
        flat_footed_armor_class: flat_footed,
        combat_maneuver_bonus: cmb,
        combat_maneuver_defense: cmd,
    })
}

/// CRB Shield Focus ("Increase the AC bonus granted by any shield you are using by 1") and Greater
/// Shield Focus (+1 more, stacking): the shield part's feat term while a shield is worn, else 0. A
/// shield bonus, so a touch attack ignores it.
pub fn shield_focus_bonus(input: &CharacterInput, worn: crate::rules_core::pilot_compute::WornDefense) -> i16 {
    let feats = crate::rules_core::pilot_compute::effective_character_feats(input);
    let held = |feat: &str| i16::from(crate::rules_core::feat_identity::holds(&feats, feat));
    if worn.shield { held("Shield Focus") + held("Greater Shield Focus") } else { 0 }
}

/// CRB Dragon Disciple "Natural Armor Increase": +1 natural armor at 1st, 4th and 7th level, the
/// bonuses stacking with each other and with the character's existing natural armor.
pub fn dragon_disciple_natural_armor(input: &CharacterInput) -> i16 {
    let level: u8 = input.chosen.class_levels.iter().filter(|held| held.class_id == "class:dragon_disciple").map(|held| held.level).sum();
    [1, 4, 7].into_iter().filter(|step| level >= *step).count() as i16
}

/// SD-40 E2.7: the corpus-aware Armor Class's terms by part: each worn item's Armor Class (its
/// enhancement in it, a bonus that lost to a higher one of its type at 0) in the part its bonus type
/// names, the Dexterity contribution after the max Dex cap, the size modifier, and the shared feat
/// seam's natural armor and dodge. Their total is this path's Armor Class.
pub fn armor_class_parts_from_corpus(
    effects: &EquipmentEffects,
    (dexterity_modifier, effective_max_dex, dexterity_contribution): (i16, Option<i16>, i16),
    (size_words, size_modifier): (String, i16),
    feats: &FeatDerivedPillarContributions,
) -> ArmorClassParts {
    let mut parts = ArmorClassParts::default();
    for item in &effects.per_item {
        let value = item.armor_class_bonus.unwrap_or(0) + item.armor_class_enhancement.unwrap_or(0);
        parts.add_typed(&item.equipment_record_key, item.armor_class_bonus_type.as_deref(), value);
    }
    let cap = effective_max_dex.map_or_else(String::new, |cap| format!(" within MAXDEX:{cap}"));
    parts.add(
        ArmorClassPart::Dexterity,
        format!("Dexterity contribution (DEX modifier {dexterity_modifier:+}{cap})"),
        dexterity_contribution,
    );
    parts.add(ArmorClassPart::Size, format!("{size_words} size modifier (PF1 Table 8-1)"), size_modifier);
    parts.add(ArmorClassPart::Natural, "feat natural armor bonus (ARG Armor of the Pit)", feats.natural_armor_bonus);
    parts.add(ArmorClassPart::Dodge, "Dodge (feat:dodge)", feats.dodge_armor_class_bonus);
    parts
}

/// A weapon: it has damage dice, its own or its base item's, the signal the Weapons row reads; or its
/// type tags name a weapon that is not ammunition (`Net (Base)`, a Tanglefoot Bag). A shield's bash
/// is not a weapon in hand to this engine, and a catalog row whose base is a shield
/// (`Shield (Light/Steel)`, `Lion's Shield`) is a shield.
fn is_weapon_in_hand(record_key: &str, corpus: &SourcePackageContent) -> bool {
    (resolve_base_damage_dice(record_key, corpus).is_some() || weapon_entry_of(record_key, corpus).is_some())
        && !is_shield(record_key, corpus)
        && !is_ammunition_alone(record_key, corpus)
}

/// Ammunition that is not also a weapon: it is fired, not swung, though its record may state a damage die
/// (`haog_equip_arms_armor.lst:17` Sharpstones, `TYPE:Ammunition...` with `DAMAGE:1d4`). A Shuriken is both.
fn is_ammunition_alone(record_key: &str, corpus: &SourcePackageContent) -> bool {
    let Ok(types) = crate::rules_core::equipment_types::equipment_types().as_ref() else { return false };
    let key = record_key.strip_prefix("item:").unwrap_or(record_key);
    let tags = types.get(key).or_else(|| equipment_converted_resolve(record_key, corpus).and_then(|record| types.get(&record.identity)));
    tags.is_some_and(|tags| tags.iter().any(|t| t == "Ammunition") && !tags.iter().any(|t| t == "Weapon"))
}

/// A worn shield whose record (or its base item) states a damage die is swung as a weapon, its bash
/// line (CRB, "Shield Bash Attacks"). A buckler is not ([`is_shield_with_no_bash`]): the rule text
/// over the oracle's figure.
fn is_bash_line(record_key: &str, corpus: &SourcePackageContent) -> bool {
    is_shield(record_key, corpus) && !is_shield_with_no_bash(record_key, corpus) && resolve_base_damage_dice(record_key, corpus).is_some()
}

fn is_shield(record_key: &str, corpus: &SourcePackageContent) -> bool {
    equipment_converted_resolve(record_key, corpus).is_some_and(|record| record.is_shield || stand_in_record(record, corpus).is_some_and(|base| base.is_shield))
}

/// A buckler: a shield no one bashes with, whatever its data's die (CRB, "you can't bash someone
/// with a buckler"), so it has no weapon line at all.
pub fn is_shield_with_no_bash(record_key: &str, corpus: &SourcePackageContent) -> bool {
    let Some(record) = equipment_converted_resolve(record_key, corpus) else { return false };
    let base = stand_in_record(record, corpus);
    is_shield(record_key, corpus)
        && [Some(record), base].into_iter().flatten().any(|r| r.name.to_ascii_lowercase().contains("buckler") || r.identity.to_ascii_lowercase().contains("buckler"))
}

/// CRB "Armor Proficiency" and "Shield Proficiency": "a character who is wearing armor with which
/// he is not proficient applies its armor check penalty to attack rolls", and so a shield. The worn
/// (`EquippedActive`) armor and shields the engine finds `input` not proficient with
/// (`character_lacks_proficiency_with`), their armor check penalties with the copy's own material and
/// masterwork in them: the sum (0 or less) and each as `<record> -1`.
pub fn nonproficient_armor_attack_penalty(input: &CharacterInput, corpus: &SourcePackageContent) -> (i16, String) {
    use crate::rules_core::equipment_resolver::{character_lacks_proficiency_with, ItemProficiencyGap};
    let worn: Vec<EquipmentSelection> = input.chosen.equipment_selections.iter().filter(|selection| selection.active_state == ActiveState::EquippedActive).cloned().collect();
    let mut penalty = 0;
    let mut items = Vec::new();
    for item in compute_equipment_effects(&worn, corpus).per_item {
        let Some(check) = item.armor_check_penalty.filter(|check| *check < 0) else { continue };
        if character_lacks_proficiency_with(input, &item.item_id) == ItemProficiencyGap::Armor {
            penalty += check;
            items.push(format!("{} {check:+}", item.equipment_record_key));
        }
    }
    (penalty, items.join(", "))
}

/// Holds [`nonproficient_armor_attack_penalty`] for the headless weapon lines computed while the
/// guard lives (`pilot_compute::ArmorAttackPenalty`).
pub fn hold_armor_attack_penalty(input: &CharacterInput, corpus: &SourcePackageContent) -> crate::rules_core::pilot_compute::ArmorAttackPenalty {
    crate::rules_core::pilot_compute::ArmorAttackPenalty::hold(nonproficient_armor_attack_penalty(input, corpus))
}

/// The attack row of a weapon in hand the CRB table does not hold by its own name, which the headless
/// path cannot ground (`ground_per_weapon_combat_totals`): a variant such as `Dagger (Adamantine)`,
/// or another book's weapon. The same terms: base attack, the governing ability, the Focus feats, the
/// penalty when the table's answer is known, size. Its `+N` is on its Weapons row, as a table weapon's is.
/// Beside it, its feat damage row (`combat.weapon_damage_bonus.<weapon>`, SD-40 E2.14), as the
/// headless path grounds for a table weapon, so its damage total holds the Specialization feats.
pub fn corpus_weapon_attack_rows(
    base: &PilotBaseChassisComputation,
    input: &CharacterInput,
    corpus: &SourcePackageContent,
) -> Vec<ComputationExplanation> {
    let equipped: Vec<EquipmentSelection> = input
        .chosen
        .equipment_selections
        .iter()
        .filter(|selection| selection.active_state == ActiveState::EquippedActive)
        .cloned()
        .collect();
    let size = character_size(input).map_or(0, |size| size.armor_class_size_modifier());
    let worn_terms = worn_item_attack_terms(input);
    let _armor = crate::rules_core::pilot_compute::held_armor_attack_penalty().is_none().then(|| hold_armor_attack_penalty(input, corpus));
    let (armor_penalty, armor_words) = crate::rules_core::pilot_compute::armor_attack_penalty_term();
    let power_attack = crate::rules_core::damage_total::power_attack_step(input, base.base_attack_bonus);
    let mut rows: Vec<ComputationExplanation> = Vec::new();
    // One line per copy in hand, each read with its own selection's modifiers (a keen copy);
    // a kind's n-th further copy is `<slug>.<n>`.
    let mut kinds: Vec<String> = Vec::new();
    let mut cursor = 0;
    // Read once for every line: it computes the chassis.
    let granted_targets = std::cell::OnceCell::new();
    for item in compute_equipment_effects(&equipped, corpus).per_item {
        let Some(at) = equipped[cursor..].iter().position(|selection| selection.item_id == item.item_id) else { continue };
        let selection = &equipped[cursor + at];
        cursor += at + 1;
        let key = item.equipment_record_key.as_str();
        if !(is_weapon_in_hand(key, corpus) || is_bash_line(key, corpus)) || equipped_weapon_stat_block(key).is_some() {
            continue;
        }
        let kind = normalize_weapon_identity(key);
        let nth = kinds.iter().filter(|seen| **seen == kind).count();
        kinds.push(kind.clone());
        let line = crate::rules_core::damage_total::weapon_copy_line(&kind, nth);
        let id = format!("combat.weapon_attack_bonus.{line}");
        let weapon = weapon_entry_of(key, corpus);
        let mods = &base.ability_modifiers;
        let governing = weapon.as_ref().map_or(mods.strength, |weapon| {
            if weapon.is_melee { finesse_attack_ability_modifier(input, weapon, mods) } else { mods.dexterity }
        });
        // A census attack rule (Sabre Fighting, Swashbuckler Finesse ...) whose ability is the higher.
        let table_key = weapon.as_ref().map(|weapon| weapon.key);
        let rule = crate::rules_core::damage_total::attack_ability_rule(input, key, table_key, mods, governing);
        let ability = rule.as_ref().map_or(governing, |(value, _)| *value);
        let rule_detail = rule.map_or_else(String::new, |(_, words)| format!(" {words}."));
        let applied = selection.applied_modifiers.as_slice();
        use crate::rules_core::damage_total::swashbuckler_weapon_training_attack;
        let training = swashbuckler_weapon_training_attack(input, key, table_key, applied);
        // Fighter Weapon Training on its group (ruling Q-E1.7-1: a weapon term): `weapon_training_bonus_for`
        // less the swashbuckler half it also holds, which `training` reads with this copy's modifiers.
        let level = supported_fighter_level(input).unwrap_or(1);
        let fighter_training = weapon.as_ref().map_or(0, |weapon| {
            weapon_training_bonus_for(input, weapon, level) - swashbuckler_weapon_training_attack(input, weapon.key, Some(weapon.key), &[])
        });
        let mut training_term = if training == 0 { String::new() } else { format!(" + Swashbuckler Weapon Training ({training:+})") };
        if fighter_training != 0 {
            training_term.push_str(&format!(" + Fighter Weapon Training ({fighter_training:+})"));
        }
        let training = training + fighter_training;
        let focus = weapon_focus_bonus_by_record(input, key, weapon.as_ref().map(|weapon| weapon.key));
        let (penalty, proficiency_detail) = match weapon.as_ref().and_then(|weapon| held_weapon_proficiency(input, key, weapon, corpus)) {
            Some(false) => (WEAPON_NONPROFICIENCY_ATTACK_PENALTY, ""),
            Some(true) => (0, ""),
            None => (0, " Whether this character is proficient with it is not known, so no penalty is applied."),
        };
        // What worn items add to every attack, to every ranged attack, and to attacks with this weapon by name.
        let is_ranged = weapon.as_ref().is_some_and(|weapon| !weapon.is_melee);
        let names = [key, weapon.as_ref().map_or("", |weapon| weapon.key), weapon.as_ref().and_then(|weapon| weapon.proficiency_name).unwrap_or_default()];
        let (ranged, worn_words) = worn_terms.for_weapon(&names, is_ranged);
        let on = if is_ranged { "ranged attacks" } else { "attacks with it" };
        let ranged_term = if ranged == 0 { String::new() } else { format!(" + worn items on {on} ({ranged:+}: {worn_words})") };
        let throw_anything = equipment_converted_resolve(key, corpus).map_or(0, |record| crate::rules_core::damage_total::throw_anything_attack(input, record));
        let throw_term = if throw_anything == 0 { String::new() } else { format!(" + Throw Anything on a thrown splash weapon ({throw_anything:+})") };
        let power_attack = power_attack.filter(|_| weapon.as_ref().is_some_and(|weapon| weapon.is_melee));
        let power_attack_term = crate::rules_core::damage_total::power_attack_attack_term(power_attack);
        let value = base.base_attack_bonus + ability + focus + penalty + size + training + ranged + throw_anything + armor_penalty - power_attack.unwrap_or(0);
        rows.push(ComputationExplanation {
            id,
            value,
            detail: format!(
                "Attack bonus with the equipped {key}: base attack bonus ({:+}) + governing ability \
                 modifier ({ability:+}) + weapon feats ({focus:+}) + nonproficiency penalty ({penalty}) \
                 + size modifier ({size:+}){training_term}{ranged_term}{throw_term}{armor_words}{power_attack_term} = {value}.{rule_detail}{proficiency_detail}",
                base.base_attack_bonus
            ),
        });
        let iterative = iterative_attack_rows(&line, key, base.base_attack_bonus, value);
        let attacks: Vec<i16> = iterative.iter().map(|row| row.value).collect();
        rows.extend(iterative);
        rows.extend(crate::rules_core::damage_total::weapon_range_and_firearm_rows(Some(corpus), key, &line, &attacks));
        let multiplier = resolve_critical_multiplier(&item.item_id, corpus).map(|m| m.critical_multiplier);
        rows.extend(crate::rules_core::damage_total::weapon_line_part_rows(&line, key, Some(corpus), false, multiplier));
        let damage = weapon_specialization_bonus_for(input, weapon.as_ref().map_or(key, |weapon| weapon.key));
        rows.push(ComputationExplanation {
            id: format!("combat.weapon_damage_bonus.{line}"),
            value: damage,
            detail: format!(
                "Feat damage bonus with the equipped {key}: {damage:+}, the Weapon Specialization / \
                 Greater Weapon Specialization naming it. The feat contribution alone, not a damage \
                 total: combat.weapon_damage_total.<weapon> is the total."
            ),
        });
        // Its threat range row, as a table weapon has (`ground_per_weapon_combat_totals`).
        let modifiers = selection.applied_modifiers.as_slice();
        if let Some((range, doubled_by)) = weapon_critical_threat_range(
            input,
            &item.item_id,
            modifiers,
            corpus,
            granted_targets.get_or_init(|| crate::rules_core::damage_total::granted_improved_critical_targets(input)),
        ) {
            let (low, high) = range.critical_threat_range;
            let multiplier = resolve_critical_multiplier(&item.item_id, corpus).map_or(String::new(), |m| format!("/x{}", m.critical_multiplier));
            let doubling = doubled_by.map_or_else(
                || "Neither Improved Critical nor keen applies to it, so its threat range is the record's.".to_owned(),
                |source| format!("{source} doubles the record's threat range (once: Improved Critical and keen do not stack)."),
            );
            rows.push(ComputationExplanation {
                id: format!("combat.weapon_threat_range_low.{line}"),
                value: i16::from(low),
                detail: format!(
                    "Critical threat range with the equipped {key}: {low}-{high}{multiplier}. {doubling} The value is \
                     the LOW end of the range."
                ),
            });
        }
        // Its thrown line and its Hand of the Acolyte line, beside the rows above.
        crate::rules_core::damage_total::thrown_line_rows(input, Some(corpus), key, key, nth, (base.base_attack_bonus, ability), mods, &mut rows);
    }
    rows
}

/// SD-42 E4.17 (d): the sheet's ranged attack, `combat.baseline_ranged_attack_bonus`: base attack,
/// Dexterity and the size modifier (PF1 Chapter 8, "Attack Bonus": ranged is base attack +
/// Dexterity + size), as the melee row is base attack, the governing ability and size with no
/// weapon. A weapon's own ranged row (its Focus, its `+N`) is `combat.weapon_attack_bonus.<weapon>`.
/// `None` for a race whose size is unknown, the melee baseline's refusal.
pub fn ranged_attack_baseline_row(base: &PilotBaseChassisComputation, input: &CharacterInput) -> Option<ComputationExplanation> {
    let size = character_size(input)?.armor_class_size_modifier();
    let dexterity = base.ability_modifiers.dexterity;
    let value = base.base_attack_bonus + dexterity + size;
    Some(ComputationExplanation {
        id: "combat.baseline_ranged_attack_bonus".to_owned(),
        value,
        detail: format!(
            "Ranged attack: base attack bonus ({:+}) + Dexterity modifier ({dexterity:+}) + size modifier ({size:+}) = {value}",
            base.base_attack_bonus
        ),
    })
}

/// Baseline attack (ruling Q-E1.7-1, `decisions.md §2.1`): the sheet's melee and
/// ranged lines, `combat.baseline_melee_attack_bonus` and `combat.baseline_ranged_attack_bonus`: base
/// attack + Strength (melee) or Dexterity (ranged) + size, with no weapon term, plus what a worn item
/// states on every attack (`worn`: its value and its words); then each further attack of the full
/// attack, `combat.baseline_<kind>_iterative_attack.<n>` (n from 2), 5 lower each (CRB Chapter 8, "Full
/// Attack"). Empty for a race whose size is unknown.
pub fn baseline_attack_rows(base: &PilotBaseChassisComputation, input: &CharacterInput, worn: (i16, &str)) -> Vec<ComputationExplanation> {
    let Some(size) = character_size(input).map(|size| size.armor_class_size_modifier()) else { return Vec::new() };
    let (worn_value, worn_words) = worn;
    let worn_term = if worn_value == 0 { String::new() } else { format!(" + worn items ({worn_value:+}: {worn_words})") };
    let bab = base.base_attack_bonus;
    let mods = &base.ability_modifiers;
    let terms = worn_item_attack_terms(input);
    let mut rows = Vec::new();
    for (kind, ability_name, ability) in [("melee", "Strength", mods.strength), ("ranged", "Dexterity", mods.dexterity)] {
        // What the abilities worn items grant add to every attack, and to ranged attacks too.
        let (extra, extra_words) = terms.for_weapon(&[], kind == "ranged");
        let extra_term = if extra == 0 { String::new() } else { format!(" + worn items on {kind} attacks ({extra:+}: {extra_words})") };
        let value = bab + ability + size + worn_value + extra;
        let count = (1 + (bab - 1).max(0) / 5).min(4);
        let printed: Vec<String> = (0..count).map(|step| format!("{:+}", value - 5 * step)).collect();
        rows.push(ComputationExplanation {
            id: format!("combat.baseline_{kind}_attack_bonus"),
            value,
            detail: format!(
                "{}: {kind} attack, base attack bonus ({bab:+}) + {ability_name} modifier ({ability:+}) + size modifier ({size:+}){worn_term}{extra_term} = {value}, no weapon; each further attack 5 lower.",
                printed.join("/")
            ),
        });
        rows.extend((1..count).map(|step| ComputationExplanation {
            id: format!("combat.baseline_{kind}_iterative_attack.{}", step + 1),
            value: value - 5 * step,
            detail: format!("Attack {} of {count} of the {kind} full attack: the {kind} attack ({value:+}) less {}.", step + 1, 5 * step),
        }));
    }
    rows
}

/// SD-42 E4.17 (b): the size modifier a skill takes (PF1 Table 8-1): Stealth's (Small +4, Large -4)
/// and Fly's, half of it (Small +2, Large -2). 0 for any other skill or an unknown race.
pub fn size_skill_modifier(input: &CharacterInput, skill: &str) -> i16 {
    let Some(size) = character_size(input) else { return 0 };
    match skill {
        "stealth" => size.stealth_size_modifier(),
        "fly" => size.stealth_size_modifier() / 2,
        _ => 0,
    }
}

/// SD-42 E4.17 (e): an inappropriately sized weapon's attack penalty (CRB Chapter 6, "Weapon Size"):
/// -2 per size category between the weapon and its wielder. A copy with no size of its own is
/// Medium, as its damage die is (`CopyFacts.size`). 0 when the wielder's size is unknown.
pub fn weapon_size_attack_penalty(input: &CharacterInput, weapon_size: Option<crate::rules_core::size::SizeCategory>) -> i16 {
    let Some(wielder) = character_size(input) else { return 0 };
    let weapon = weapon_size.unwrap_or(crate::rules_core::size::SizeCategory::Medium);
    -2 * ((wielder as i16) - (weapon as i16)).abs()
}

/// Whether a weapon is light in its wielder's hand (CRB Chapter 6, "Inappropriately Sized Weapons"):
/// its effort category (light, one-handed) moves one step heavier per size category it is larger than
/// its wielder, one lighter per category smaller. A copy with no size of its own is Medium; an unknown
/// wielder size leaves the category as it is.
pub fn weapon_is_light_for_its_wielder(input: &CharacterInput, wield_category: Option<&str>, weapon_size: Option<crate::rules_core::size::SizeCategory>) -> bool {
    let step = match wield_category {
        Some("Light") => 0,
        Some("OneHanded") => 1,
        _ => return false,
    };
    let Some(wielder) = character_size(input) else { return step == 0 };
    let weapon = weapon_size.unwrap_or(crate::rules_core::size::SizeCategory::Medium);
    step + (weapon as i16) - (wielder as i16) <= 0
}

/// SD-42 E4.17 (b): Skill Focus on the skill (`skill:knowledge_planes`'s `knowledge_planes`): +3,
/// +6 from 10 ranks (CRB Skill Focus), when the feat's chosen skill (`choice:skill_focus_target`)
/// names it; 0 otherwise.
/// Read through the shared feat seam (`FeatDerivedPillarContributions::skill_focus_bonus`); the
/// Strength modifier it threads moves only Intimidate, which this does not read.
pub fn skill_focus_bonus(input: &CharacterInput, skill: &str, ranks: i16) -> i16 {
    feat_derived_pillar_contributions(input, 0).skill_focus_bonus(skill, ranks)
}

/// A weapon's Focus bonus: the feat's chosen weapon read by the record's own name (`Flail (Heavy)`),
/// else by the table's or the tags' name for it.
fn weapon_focus_bonus_by_record(input: &CharacterInput, record_key: &str, weapon_key: Option<&str>) -> i16 {
    let by_record = weapon_focus_bonus_for(input, record_key);
    if by_record != 0 { by_record } else { weapon_key.map_or(0, |key| weapon_focus_bonus_for(input, key)) }
}

/// The words closing every row of [`carried_weapon_combat_rows`].
pub const CARRIED_WEAPON_ROW_NOTE: &str = " Carried, not in hand: the total as if wielded in the main hand.";

/// SD-41 E4.5 (`decisions.md §9`, `§21` Q2): the attack rows of every carried weapon
/// (`SelectedInactive`), as if wielded in the main hand: the carried weapons alone, each taken as in
/// hand, through the same two producers a weapon in hand reads (the CRB table's
/// [`per_weapon_combat_rows`], then [`corpus_weapon_attack_rows`]). Additive: a caller keeps any row
/// the weapons in hand already hold under the same id. A carried copy's line follows its kind's
/// copies in hand: with one dagger in hand, a carried dagger is `dagger.1`.
pub fn carried_weapon_combat_rows(
    base: &PilotBaseChassisComputation,
    input: &CharacterInput,
    corpus: &SourcePackageContent,
) -> Vec<ComputationExplanation> {
    let selections = &input.chosen.equipment_selections;
    if !selections.iter().any(|selection| selection.active_state == ActiveState::SelectedInactive) {
        return Vec::new();
    }
    // The armor the character wears is on every line, the carried weapons' too.
    let _armor = hold_armor_attack_penalty(input, corpus);
    let lines = |held: &CharacterInput| {
        let mut rows = per_weapon_combat_rows(base, held);
        rows.extend(corpus_weapon_attack_rows(base, held, corpus));
        rows
    };
    let mut in_hand = input.clone();
    // Power Attack is taken on an attack made, so a weapon in the pack's line holds none of it.
    in_hand.chosen.equipment_selections =
        selections.iter().filter(|selection| selection.active_state == ActiveState::EquippedActive && selection.item_id != POWER_ATTACK_ITEM_ID).cloned().collect();
    // The copies in hand, then the carried ones taken as in hand: the in-hand lines come first.
    let mut held = in_hand.clone();
    // Only the weapons are taken in hand: a carried or stowed item is never worn on these lines.
    held.chosen.equipment_selections.extend(
        selections
            .iter()
            .filter(|selection| selection.active_state == ActiveState::SelectedInactive)
            .filter(|selection| is_weapon_in_hand(&selection.item_id, corpus) || is_bash_line(&selection.item_id, corpus))
            .map(|selection| EquipmentSelection { equipped_or_active: true, active_state: ActiveState::EquippedActive, ..selection.clone() }),
    );
    let in_hand_ids: Vec<String> = lines(&in_hand).into_iter().map(|row| row.id).collect();
    let mut rows: Vec<ComputationExplanation> = lines(&held).into_iter().filter(|row| !in_hand_ids.contains(&row.id)).collect();
    for row in &mut rows {
        row.detail.push_str(CARRIED_WEAPON_ROW_NOTE);
    }
    rows
}

/// The attack rows of the attacks a class feature gives (`damage_total::granted_attack_selections`:
/// an alchemist's Bomb), through the producers a weapon in hand reads, the granted attacks alone;
/// then one per `damage_total::class_feature_attacks` attack (a kinetic blast, a natural attack),
/// which no corpus record holds: base attack + the ability it names + a secondary attack's `-5` +
/// size. Additive, as [`carried_weapon_combat_rows`] is.
pub fn granted_attack_combat_rows(
    base: &PilotBaseChassisComputation,
    input: &CharacterInput,
    corpus: &SourcePackageContent,
) -> Vec<ComputationExplanation> {
    let _armor = hold_armor_attack_penalty(input, corpus);
    let mut granted = input.clone();
    granted.chosen.equipment_selections = crate::rules_core::damage_total::granted_attack_selections(input);
    let mut rows = Vec::new();
    if !granted.chosen.equipment_selections.is_empty() {
        rows.extend(per_weapon_combat_rows(base, &granted));
        rows.extend(corpus_weapon_attack_rows(base, &granted, corpus));
    }
    let size = character_size(input).map_or(0, |size| size.armor_class_size_modifier());
    let mods = &base.ability_modifiers;
    for attack in crate::rules_core::damage_total::class_feature_attacks(input, mods.strength) {
        let ability = match attack.attack_ability {
            "Dexterity" => mods.dexterity,
            "Intelligence" => mods.intelligence,
            _ => mods.strength,
        };
        let terms: i16 = attack.attack_terms.iter().map(|(_, value)| value).sum();
        let value = base.base_attack_bonus + ability + attack.attack_penalty + terms + size;
        let count = if attack.attacks > 1 { format!(" ({} attacks)", attack.attacks) } else { String::new() };
        let mut secondary = if attack.attack_penalty == 0 { String::new() } else { format!(" + secondary natural attack ({:+})", attack.attack_penalty) };
        for (name, term) in &attack.attack_terms {
            secondary.push_str(&format!(" + {name} ({term:+})"));
        }
        // A blast is no natural attack; the claws, the bite and the hair are, as a Natural weapon line reads.
        if attack.name != "Kinetic Blast" {
            rows.push(ComputationExplanation {
                id: format!("combat.weapon_category.{}", normalize_weapon_identity(attack.name)),
                value: 0,
                detail: format!("Natural-Melee: category of the {}, a natural attack.", attack.name),
            });
        }
        rows.push(ComputationExplanation {
            id: format!("combat.weapon_attack_bonus.{}", normalize_weapon_identity(attack.name)),
            value,
            detail: format!(
                "Attack bonus with {}{count}: base attack bonus ({:+}) + {} ({ability:+}){secondary} + size modifier ({size:+}) = {value}.",
                attack.name, base.base_attack_bonus, attack.attack_ability
            ),
        });
    }
    rows
}

/// v0.6 alpha swarm items 1+27 sub-task 4: real, corpus-resolved
/// Climb/Intimidate/Swim selected-skill modifiers, replacing
/// `pilot_compute::compute_selected_skill_modifiers`'s hardcoded Chain
/// Shirt armor-check penalty. Widens the exact "Chain Shirt equipped"
/// requirement to any resolvable armor loadout (or none), using real
/// `armor_check_penalty_total` (`equipment_effects::compute_equipment_effects`)
/// in place of the old Chain-Shirt-specific constant. A rank is never a condition: each total
/// reads the character's own, and no rank reads untrained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CorpusAwareSelectedSkillModifiers {
    pub climb: i16,
    pub intimidate: i16,
    pub swim: i16,
}

/// The load tier of everything `input` carries: the sheet's load while one is held
/// ([`crate::rules_core::encumbrance::SheetLoad`]), else weighed as the corpus receipt weighs it (its
/// `encumbrance`): the effective Strength score and the race's size, each copy one bundle at Medium
/// size, as no equipment-sets file reaches the engine.
pub fn carried_load(input: &CharacterInput, corpus: &SourcePackageContent) -> EncumbranceLevel {
    if let Some(held) = crate::rules_core::encumbrance::sheet_load() {
        return held;
    }
    let strength = apply_human_ability_bonus(input, &mut Vec::new()).strength;
    let (size, _) = encumbrance_size(input);
    compute_encumbrance_sized(&input.chosen.equipment_selections, corpus, strength, size, &[], &[], &[], &[], &[], crate::rules_core::pilot_compute::character_legs(input)).level
}

/// The maximum Dexterity bonus to Armor Class: the worn armor's and shield's cap raised by a
/// Fighter's Armor Training, and the load's cap (CRB Table 7-4: medium +3, heavy +1); the lower
/// wins. `None` when neither caps it.
pub fn max_dex_cap_from_corpus(input: &CharacterInput, effects: &EquipmentEffects, load: EncumbranceLevel) -> Option<i16> {
    let armor = effects.max_dex_cap.map(|cap| cap + fighter_armor_training(armor_training_level(input)).max_dex_increase);
    match (armor, load.max_dex_cap()) {
        (Some(armor), Some(load)) => Some(armor.min(load)),
        (armor, load) => armor.or(load),
    }
}

/// The armor check penalty every Strength and Dexterity skill takes (PF1 Chapter 4): what the worn
/// armor and shield state, their masterwork and material included (`compute_equipment_effects`),
/// less a Fighter's Armor Training, never above 0; or the load's (CRB Table 7-4: medium -3, heavy
/// -6) when that is worse, as the two do not stack. Climb and Swim read it here; the sheet's other
/// Strength and Dexterity skill totals read the same number.
pub fn armor_check_penalty_from_corpus(input: &CharacterInput, corpus: &SourcePackageContent) -> i16 {
    let equipped: Vec<EquipmentSelection> = input
        .chosen
        .equipment_selections
        .iter()
        .filter(|selection| selection.active_state == ActiveState::EquippedActive)
        .cloned()
        .collect();
    let effects = compute_equipment_effects(&equipped, corpus);
    let armor = (effects.armor_check_penalty_total + fighter_armor_training(armor_training_level(input)).armor_check_reduction).min(0);
    armor.min(carried_load(input, corpus).armor_check_penalty())
}

pub fn compute_selected_skill_modifiers_from_corpus(
    base: &PilotBaseChassisComputation,
    input: &CharacterInput,
    corpus: &SourcePackageContent,
) -> Result<CorpusAwareSelectedSkillModifiers, Vec<String>> {
    let mut unmet = Vec::new();

    if !has_supported_class_chassis(input) {
        unmet.push(format!(
            "missing supported {FIGHTER_CLASS_ID} levels 1-{MAX_SUPPORTED_FIGHTER_LEVEL} or \
             {WIZARD_CLASS_ID} levels 1-{MAX_SUPPORTED_WIZARD_LEVEL} chassis"
        ));
    }

    // v0.6 alpha swarm sub-task 4: deliberately does not require every
    // EquippedActive selection to resolve against corpus -- see
    // `compute_combat_baseline_from_corpus`'s own doc comment for the real
    // regression this caused and why `compute_equipment_effects`'s existing
    // graceful-skip tolerance is trusted instead of re-blocking on top of it.
    // SD-36 Epic F3b3: the same named refusal the headless path raises when no class answers a
    // selected skill's class-skill status.
    for unknown in selected_skill_class_skill_unknowns(input) {
        unmet.push(format!("class-skill status unknown for {unknown}"));
    }
    if !unmet.is_empty() {
        return Err(unmet);
    }

    let armor_check_penalty = armor_check_penalty_from_corpus(input, corpus);

    let climb_rank = selected_skill_ranks(input, CLIMB_SKILL_ID);
    let intimidate_rank = selected_skill_ranks(input, INTIMIDATE_SKILL_ID);
    let swim_rank = selected_skill_ranks(input, SWIM_SKILL_ID);
    // v0.6 alpha swarm, Investigator full-build closure: three independent
    // per-skill checks, not one shared scalar -- see
    // `selected_skill_climb_is_class_skill`'s own doc comment in
    // `pilot_compute.rs` for why (Investigator's own real class-skill list
    // is a genuine partial match, Climb/Intimidate yes, Swim no). The +3 also needs a rank in the
    // skill (CRB Chapter 4).
    let climb_class_skill_bonus =
        if climb_rank > 0 && selected_skill_climb_is_class_skill(input) { CLASS_SKILL_BONUS } else { 0 };
    let intimidate_class_skill_bonus =
        if intimidate_rank > 0 && selected_skill_intimidate_is_class_skill(input) { CLASS_SKILL_BONUS } else { 0 };
    let swim_class_skill_bonus =
        if swim_rank > 0 && selected_skill_swim_is_class_skill(input) { CLASS_SKILL_BONUS } else { 0 };

    // SD-27 (`decisions.md` §28, feat-seam defect, 2026-07-31): the same shared
    // seam `pilot_compute::compute_selected_skill_modifiers` reads. Before it,
    // this path -- the one `resolve_unified_pilot_snapshot` gates on, so the one
    // the sheet renders -- consumed no feat effects at all: CRB's Athletic
    // (+2 Climb/Swim), Persuasive (+2 Intimidate) and Intimidating Prowess
    // (Strength to Intimidate), and ARG's Sure and Fleet (+2 Climb) each moved
    // the hardcoded twin's number and moved the player's sheet by nothing.
    let feat_contributions =
        feat_derived_pillar_contributions(input, base.ability_modifiers.strength);

    let climb = climb_rank
        + base.ability_modifiers.strength
        + climb_class_skill_bonus
        + armor_check_penalty
        + feat_contributions.climb_skill_bonus();
    let intimidate = intimidate_rank
        + base.ability_modifiers.charisma
        + intimidate_class_skill_bonus
        + feat_contributions.intimidate_skill_bonus();
    let swim = swim_rank
        + base.ability_modifiers.strength
        + swim_class_skill_bonus
        + armor_check_penalty
        + feat_contributions.swim_skill_bonus();

    Ok(CorpusAwareSelectedSkillModifiers { climb, intimidate, swim })
}


/// SD-41 E4.5 (`decisions.md §9`, `§21` Q2): a carried weapon (`SelectedInactive`) gets its attack row
/// as if wielded in the main hand, by the same two producers as a weapon in hand; the rows of the
/// weapons in hand are not this function's.
#[cfg(test)]
mod carried_weapon_attack_row_tests {
    use super::*;
    use crate::rules_core::character_input::load_character_input_fixture;
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use std::path::Path;

    /// A Human Fighter 3 (base attack +3), Strength 19 (+4), Dexterity 13 (+1).
    fn fighter(selections: &[(&str, ActiveState)]) -> CharacterInput {
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:3\n\
             ability=strength:19\nability=dexterity:13\nability=constitution:14\nability=intelligence:14\n\
             ability=wisdom:12\nability=charisma:8\n",
        )
        .character_input
        .expect("the fixture loads");
        input.chosen.equipment_selections = selections
            .iter()
            .map(|(item, state)| EquipmentSelection {
                item_id: (*item).to_owned(),
                equipped_or_active: *state == ActiveState::EquippedActive,
                active_state: *state,
                applied_modifiers: Vec::new(),
            })
            .collect();
        input
    }

    fn attack(input: &CharacterInput, weapon: &str) -> Option<ComputationExplanation> {
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        carried_weapon_combat_rows(&compute_pilot_base_chassis(input), input, &corpus)
            .into_iter()
            .find(|row| row.id == format!("combat.weapon_attack_bonus.{weapon}"))
    }

    #[test]
    fn carried_weapon_attack_row_longbow_reads_dexterity() {
        let input = fighter(&[("Longsword (Base)", ActiveState::EquippedActive), ("Longbow (Base)", ActiveState::SelectedInactive)]);
        let row = attack(&input, "longbow").expect("the carried longbow's attack row");
        assert_eq!(row.value, 4, "base attack +3, Dexterity +1: {}", row.detail);
        assert!(row.detail.contains("as if wielded in the main hand"), "{}", row.detail);
        assert!(attack(&input, "longsword").is_none(), "the sword in hand is the pilot's row, not this one");
    }

    #[test]
    fn carried_weapon_attack_row_dagger_reads_strength() {
        let input = fighter(&[("Dagger (Base)", ActiveState::SelectedInactive)]);
        let row = attack(&input, "dagger").expect("the carried dagger's attack row");
        assert_eq!(row.value, 7, "base attack +3, Strength +4: {}", row.detail);
    }

    /// A weapon the CRB table does not hold by its name takes the corpus path, carried as in hand.
    #[test]
    fn carried_weapon_attack_row_variant_takes_the_corpus_path() {
        let input = fighter(&[("Dagger (Adamantine)", ActiveState::SelectedInactive)]);
        let row = attack(&input, "daggeradamantine").expect("the carried variant's attack row");
        assert_eq!(row.value, 7, "base attack +3, Strength +4: {}", row.detail);
    }

    #[test]
    fn carried_weapon_attack_row_absent_for_not_carried() {
        let input = fighter(&[("Dagger (Base)", ActiveState::Absent)]);
        assert!(attack(&input, "dagger").is_none());
    }
}

/// SD-42 E4.17: the sheet terms PCGen's export of its own sample characters showed missing --
/// armor check penalty with masterwork and mithral, the ranged attack, Small size on skills and on a
/// Medium weapon, Skill Focus, Halfling Luck, and no Weapon Focus required.
#[cfg(test)]
mod sheet_terms_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, SelectedChoice};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::size::SizeCategory;
    use std::path::Path;

    fn character(race: &str, dexterity: u8) -> CharacterInput {
        load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:{race}\nclass_level=class:fighter:3\n\
             ability=strength:14\nability=dexterity:{dexterity}\nability=constitution:14\nability=intelligence:10\n\
             ability=wisdom:10\nability=charisma:10\n"
        ))
        .character_input
        .expect("the fixture loads")
    }

    fn wearing(mut input: CharacterInput, item: &str, modifiers: &[&str]) -> CharacterInput {
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: modifiers.iter().map(|m| (*m).to_owned()).collect(),
        }];
        input
    }

    fn corpus() -> SourcePackageContent<'static> {
        load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }])
    }

    #[test]
    fn sheet_terms_masterwork_and_mithral_lessen_the_armor_check_penalty() {
        let corpus = corpus();
        let acp = |item: &str, modifiers: &[&str]| armor_check_penalty_from_corpus(&wearing(character("human", 12), item, modifiers), &corpus);
        // The record's -6, less the Fighter 3's Armor Training 1.
        assert_eq!(acp("Full Plate", &[]), -5);
        assert_eq!(acp("Full Plate", &["Special Ability ~ +1 ~ Armor"]), -4, "a +1 armor is masterwork: one less");
        assert_eq!(acp("Full Plate", &["Special Ability ~ +1 ~ Armor", "Special Quality ~ Masterwork ~ Armor"]), -4, "masterwork counts once");
        assert_eq!(acp("Chain Shirt", &["Special Ability ~ +1 ~ Armor", "Material ~ Mithril ~ Armor / Light"]), 0, "mithral: three less, not below 0");
        let effects = compute_equipment_effects(&wearing(character("human", 12), "Chain Shirt", &["Material ~ Mithril ~ Armor / Light"]).chosen.equipment_selections, &corpus);
        assert_eq!(effects.max_dex_cap, Some(6), "mithral raises the chain shirt's max Dexterity 4 by 2");
    }

    /// The load caps the Dexterity bonus and sets the check penalty when it is the worse (CRB Table
    /// 7-4: medium +3 / -3, heavy +1 / -6), and Armor Training reads the Fighter levels in any mix.
    #[test]
    fn sheet_terms_the_load_and_a_multiclass_fighter_s_armor_training_reach_max_dex_and_the_check_penalty() {
        let corpus = corpus();
        let chain_shirt = wearing(character("human", 12), "Chain Shirt", &[]);
        let effects = compute_equipment_effects(&chain_shirt.chosen.equipment_selections, &corpus);
        // Fighter 3: Armor Training 1 lifts the chain shirt's 4 to 5.
        assert_eq!(max_dex_cap_from_corpus(&chain_shirt, &effects, EncumbranceLevel::Light), Some(5));
        assert_eq!(max_dex_cap_from_corpus(&chain_shirt, &effects, EncumbranceLevel::Medium), Some(3), "the load's cap is lower");
        let bare = character("human", 12);
        assert_eq!(max_dex_cap_from_corpus(&bare, &compute_equipment_effects(&[], &corpus), EncumbranceLevel::Heavy), Some(1), "a heavy load caps it alone");
        assert_eq!(max_dex_cap_from_corpus(&bare, &compute_equipment_effects(&[], &corpus), EncumbranceLevel::Light), None);

        let mut mix = wearing(character("human", 12), "Chainmail", &[]);
        mix.chosen.class_levels = vec![
            crate::rules_core::character_input::CharacterClassLevel { class_id: FIGHTER_CLASS_ID.to_owned(), level: 7 },
            crate::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 1 },
        ];
        let effects = compute_equipment_effects(&mix.chosen.equipment_selections, &corpus);
        assert_eq!(max_dex_cap_from_corpus(&mix, &effects, EncumbranceLevel::Light), Some(4), "chainmail 2 + Armor Training 2");
        assert_eq!(armor_check_penalty_from_corpus(&mix, &corpus), -3, "chainmail -5 less Armor Training 2");

        let mut weak = wearing(character("human", 12), "Full Plate", &[]);
        weak.chosen.ability_scores.strength = 3;
        assert_eq!(carried_load(&weak, &corpus), EncumbranceLevel::OverHeavyCapacity, "50 lb on Strength 3");
        assert_eq!(armor_check_penalty_from_corpus(&weak, &corpus), -6, "the load's -6 is worse than the plate's -5");
    }

    #[test]
    fn sheet_terms_ranged_attack_is_base_attack_dexterity_and_size() {
        let input = character("halfling", 16);
        let row = ranged_attack_baseline_row(&compute_pilot_base_chassis(&input), &input).expect("a Halfling's size is known");
        // Fighter 3 base attack +3, Dexterity 16 (+3; a saved score holds the race's adjustment), Small +1.
        assert_eq!((row.id.as_str(), row.value), ("combat.baseline_ranged_attack_bonus", 7), "{}", row.detail);
    }

    #[test]
    fn sheet_terms_small_size_on_stealth_fly_and_a_medium_weapon() {
        let halfling = character("halfling", 12);
        assert_eq!((size_skill_modifier(&halfling, "stealth"), size_skill_modifier(&halfling, "fly"), size_skill_modifier(&halfling, "perception")), (4, 2, 0));
        assert_eq!(weapon_size_attack_penalty(&halfling, None), -2, "an unsized copy is Medium");
        assert_eq!(weapon_size_attack_penalty(&halfling, Some(SizeCategory::Small)), 0);
        assert_eq!(weapon_size_attack_penalty(&character("human", 12), None), 0);
    }

    #[test]
    fn a_light_weapon_is_light_only_for_a_wielder_at_least_its_size() {
        let (halfling, human) = (character("halfling", 12), character("human", 12));
        assert!(weapon_is_light_for_its_wielder(&human, Some("Light"), None));
        assert!(!weapon_is_light_for_its_wielder(&halfling, Some("Light"), None), "a Medium short sword is one-handed for a halfling");
        assert!(weapon_is_light_for_its_wielder(&halfling, Some("Light"), Some(SizeCategory::Small)));
        assert!(weapon_is_light_for_its_wielder(&human, Some("OneHanded"), Some(SizeCategory::Small)), "a Small longsword is light for a human");
        assert!(!weapon_is_light_for_its_wielder(&human, Some("OneHanded"), None));
        assert!(!weapon_is_light_for_its_wielder(&human, None, None), "no wield category: not light");
    }

    #[test]
    fn sheet_terms_skill_focus_names_its_skill_and_doubles_at_ten_ranks() {
        let mut input = character("human", 12);
        input.chosen.selected_feats.push("Skill Focus".to_owned());
        input.chosen.selected_choices.push(SelectedChoice { choice_set_id: "choice:skill_focus_target".to_owned(), selection_id: "skill:Knowledge (Planes)".to_owned() });
        assert_eq!(skill_focus_bonus(&input, "knowledge_planes", 2), 3);
        assert_eq!(skill_focus_bonus(&input, "knowledge_planes", 10), 6);
        assert_eq!(skill_focus_bonus(&input, "diplomacy", 2), 0);
    }

    #[test]
    fn sheet_terms_halfling_luck_is_on_every_save() {
        let save = |race: &str, id: &str| {
            compute_pilot_base_chassis(&character(race, 12)).explanations.iter().find(|row| row.id == id).map(|row| row.value).expect("the save row")
        };
        for id in ["defense.total_save.fortitude", "defense.total_save.will"] {
            assert_eq!(save("halfling", id) - save("human", id), 1, "{id}: Halfling Luck +1, the two otherwise alike");
        }
    }

    /// Uncanny Dodge (CRB Rogue 4): the character keeps its Dexterity bonus when flat-footed, so the
    /// flat-footed AC is the AC. A Rogue 3 has not got it yet.
    #[test]
    fn sheet_terms_uncanny_dodge_keeps_dexterity_on_flat_footed_armor_class() {
        let armor = |level: u8| {
            let mut input = character("human", 16);
            input.chosen.class_levels = vec![crate::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level }];
            input.chosen.equipment_selections.push(EquipmentSelection {
                item_id: POWER_ATTACK_ITEM_ID.to_owned(),
                equipped_or_active: false,
                active_state: ActiveState::SelectedInactive,
                applied_modifiers: Vec::new(),
            });
            let baseline = compute_combat_baseline_from_corpus(&compute_pilot_base_chassis(&input), &input, &corpus()).unwrap_or_else(|unmet| panic!("{unmet:?}"));
            (baseline.armor_class, baseline.flat_footed_armor_class)
        };
        let (ac, flat_footed) = armor(4);
        assert_eq!(flat_footed, ac, "a Rogue 4 keeps Dexterity +3 when flat-footed");
        let (ac, flat_footed) = armor(3);
        assert_eq!(flat_footed, ac - 3, "a Rogue 3 loses Dexterity +3");
    }

    /// A Rogue 3 holding the Power Attack posture the corpus baseline reads.
    fn baseline_rogue() -> CharacterInput {
        let mut input = character("human", 12);
        input.chosen.class_levels = vec![crate::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 3 }];
        input.chosen.equipment_selections.push(EquipmentSelection {
            item_id: POWER_ATTACK_ITEM_ID.to_owned(),
            equipped_or_active: false,
            active_state: ActiveState::SelectedInactive,
            applied_modifiers: Vec::new(),
        });
        input
    }

    /// Shield Focus (CRB): +1 to the AC bonus of the shield in use, so AC and flat-footed AC, not
    /// touch AC; nothing without a shield.
    #[test]
    fn sheet_terms_shield_focus_adds_one_to_a_worn_shield_only() {
        let corpus = corpus();
        let armor = |feat: bool, shield: bool| {
            let mut input = baseline_rogue();
            if feat {
                input.chosen.selected_feats.push("feat:shield_focus".to_owned());
            }
            if shield {
                input.chosen.equipment_selections.push(wearing(character("human", 12), "Shield (Heavy/Steel)", &[]).chosen.equipment_selections.remove(0));
            }
            let baseline = compute_combat_baseline_from_corpus(&compute_pilot_base_chassis(&input), &input, &corpus).unwrap_or_else(|unmet| panic!("{unmet:?}"));
            (baseline.armor_class, baseline.flat_footed_armor_class, baseline.touch_armor_class)
        };
        let (with, without) = (armor(true, true), armor(false, true));
        assert_eq!((with.0 - without.0, with.1 - without.1, with.2 - without.2), (1, 1, 0));
        assert_eq!(armor(true, false), armor(false, false), "no shield, no bonus");
    }

    /// Dragon Disciple (CRB Table 11-4): +1 natural armor at 1st, 4th and 7th level, stacking with
    /// other natural armor. A Dragon Disciple 4 is 2 higher on AC and flat-footed AC, not on touch.
    #[test]
    fn sheet_terms_dragon_disciple_natural_armor_rises_at_first_fourth_and_seventh_level() {
        let corpus = corpus();
        let with_levels = |level: u8| {
            let mut input = baseline_rogue();
            if level > 0 {
                input.chosen.class_levels.push(crate::rules_core::character_input::CharacterClassLevel { class_id: "class:dragon_disciple".to_owned(), level });
            }
            input
        };
        assert_eq!([0, 1, 3, 4, 6, 7, 10].map(|level| dragon_disciple_natural_armor(&with_levels(level))), [0, 1, 1, 2, 2, 3, 3]);
        let armor = |level: u8| {
            let input = with_levels(level);
            let baseline = compute_combat_baseline_from_corpus(&compute_pilot_base_chassis(&input), &input, &corpus).unwrap_or_else(|unmet| panic!("{unmet:?}"));
            (baseline.armor_class, baseline.flat_footed_armor_class, baseline.touch_armor_class)
        };
        let (disciple, none) = (armor(4), armor(0));
        assert_eq!((disciple.0 - none.0, disciple.1 - none.1, disciple.2 - none.2), (2, 2, 0));
    }

    #[test]
    fn sheet_terms_weapon_focus_is_not_required() {
        let input = character("human", 12);
        assert!(!input.chosen.selected_feats.iter().any(|feat| feat.contains("weapon_focus")), "the fixture holds no Weapon Focus");
        let unmet = compute_combat_baseline_from_corpus(&compute_pilot_base_chassis(&input), &input, &corpus()).err().unwrap_or_default();
        assert!(!unmet.iter().any(|reason| reason.contains("missing selected feat")), "{unmet:?}");
    }
}

/// The full attack (CRB Chapter 8, "Full Attack"): one attack per step of the base attack bonus,
/// each 5 lower, a row per attack beside the weapon's attack row, for a table weapon and a corpus
/// weapon alike. The rule printed, not a round played: haste, two weapons and natural attacks are
/// not in these rows.
#[cfg(test)]
mod iterative_attack_row_tests {
    use super::*;
    use crate::rules_core::character_input::load_character_input_fixture;
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use std::path::Path;

    /// A Human Fighter of `level` (base attack = level), Strength 19 (+4), holding `weapon`.
    fn fighter(level: u8, weapon: &str) -> CharacterInput {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:{level}\n\
             ability=strength:19\nability=dexterity:13\nability=constitution:14\nability=intelligence:14\n\
             ability=wisdom:12\nability=charisma:8\n",
        ))
        .character_input
        .expect("the fixture loads");
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: weapon.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        }];
        input
    }

    /// Every row of the weapon's full attack, and its attack row's value.
    fn full_attack(level: u8, weapon: &str, slug: &str) -> (Vec<i16>, i16) {
        let input = fighter(level, weapon);
        let base = compute_pilot_base_chassis(&input);
        assert_eq!(base.base_attack_bonus, i16::from(level), "a Fighter's base attack is its level");
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let mut rows = per_weapon_combat_rows(&base, &input);
        rows.extend(corpus_weapon_attack_rows(&base, &input, &corpus));
        let attack = rows.iter().find(|row| row.id == format!("combat.weapon_attack_bonus.{slug}")).expect("the attack row").value;
        let prefix = format!("combat.weapon_iterative_attack.{slug}.");
        let attacks = (1..=rows.len())
            .map_while(|n| rows.iter().find(|row| row.id == format!("{prefix}{n}")).map(|row| row.value))
            .collect();
        (attacks, attack)
    }

    #[test]
    fn iterative_attacks_follow_the_base_attack_bonus_for_a_table_weapon() {
        for (level, count) in [(1, 1), (5, 1), (6, 2), (11, 3), (16, 4), (20, 4)] {
            let (attacks, attack) = full_attack(level, "Longsword (Base)", "longsword");
            assert_eq!(attacks.len(), count, "base attack +{level}: {attacks:?}");
            let expected: Vec<i16> = (0..count).map(|step| attack - 5 * step as i16).collect();
            assert_eq!(attacks, expected, "base attack +{level}: the first is the attack row, each next 5 lower");
        }
    }

    #[test]
    fn iterative_attacks_follow_the_base_attack_bonus_for_a_corpus_weapon() {
        let (attacks, attack) = full_attack(11, "Dagger (Adamantine)", "daggeradamantine");
        assert_eq!(attacks, vec![attack, attack - 5, attack - 10], "three attacks, 5 apart");
        let (attacks, attack) = full_attack(5, "Dagger (Adamantine)", "daggeradamantine");
        assert_eq!(attacks, vec![attack], "base attack +5 reads one attack");
    }
}

/// Range bands (CRB Chapter 8, "Range": -2 per full range increment past the first; a thrown
/// weapon reaches 5 increments, a projectile weapon 10) and the firearm lines (Ultimate Combat,
/// "Firearms": a firearm reaches 5 increments and resolves against touch AC in the first; its
/// misfire value and capacity are its record's own lines). A row per band, each holding every
/// attack of the full attack at that band, and a row each for misfire and capacity.
#[cfg(test)]
mod range_band_row_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, SelectedChoice};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use std::path::Path;

    /// A Human Fighter 11 (base attack +11), Dexterity `dexterity`, holding `weapon`; every row.
    fn rows_of(weapon: &str, dexterity: u8) -> Vec<ComputationExplanation> {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:11\n\
             ability=strength:12\nability=dexterity:{dexterity}\nability=constitution:14\nability=intelligence:10\n\
             ability=wisdom:12\nability=charisma:8\n",
        ))
        .character_input
        .expect("the fixture loads");
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: weapon.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        }];
        let base = compute_pilot_base_chassis(&input);
        let corpus = load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "ultimate_combat", dir: Path::new("data/corpus/ultimate_combat") },
        ]);
        let mut rows = per_weapon_combat_rows(&base, &input);
        rows.extend(corpus_weapon_attack_rows(&base, &input, &corpus));
        rows
    }

    /// Each band's row value (its first attack) and the attacks its words open with.
    fn bands(rows: &[ComputationExplanation], slug: &str) -> Vec<(i16, String)> {
        let prefix = format!("combat.weapon_range_band.{slug}.");
        (1..=rows.len())
            .map_while(|n| rows.iter().find(|row| row.id == format!("{prefix}{n}")))
            .map(|row| (row.value, row.detail.split_once(':').map_or(String::new(), |(attacks, _)| attacks.to_owned())))
            .collect()
    }

    fn row<'a>(rows: &'a [ComputationExplanation], id: &str) -> &'a ComputationExplanation {
        rows.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("no row {id}"))
    }

    #[test]
    fn range_bands_of_the_pepperbox_rifle_read_three_attacks_two_less_per_band_and_touch_ac_in_the_first() {
        // A Fighter is not proficient with a firearm (-4): Dexterity 32 (+11) brings the attack to +18.
        let rows = rows_of("Rifle (Pepperbox)", 32);
        let slug = normalize_weapon_identity("Rifle (Pepperbox)");
        let attack = row(&rows, &format!("combat.weapon_attack_bonus.{slug}")).value;
        assert_eq!(attack, 18, "base attack +11, Dexterity +11, nonproficient -4: {}", row(&rows, &format!("combat.weapon_attack_bonus.{slug}")).detail);
        assert_eq!(row(&rows, &format!("combat.weapon_range_increment.{slug}")).value, 80, "the rifle's Range line");
        let bands = bands(&rows, &slug);
        assert_eq!(bands.len(), 5, "a firearm reaches five range increments: {bands:?}");
        assert_eq!(bands[0], (18, "+18/+13/+8".to_owned()));
        assert_eq!(bands[1], (16, "+16/+11/+6".to_owned()));
        assert_eq!(bands[4], (10, "+10/+5/+0".to_owned()));
        let first = row(&rows, &format!("combat.weapon_range_band.{slug}.1"));
        assert!(first.detail.contains("Against touch AC.") && first.detail.contains("up to 80 ft."), "{}", first.detail);
        let second = row(&rows, &format!("combat.weapon_range_band.{slug}.2"));
        assert!(!second.detail.contains("Against touch AC.") && second.detail.contains("81-160 ft."), "{}", second.detail);
        let misfire = row(&rows, &format!("combat.weapon_misfire.{slug}"));
        assert_eq!(misfire.value, 2, "{}", misfire.detail);
        assert!(misfire.detail.starts_with("1-2:"), "{}", misfire.detail);
        assert_eq!(row(&rows, &format!("combat.weapon_capacity.{slug}")).value, 4);
    }

    #[test]
    fn range_bands_of_a_projectile_and_a_thrown_table_weapon() {
        let rows = rows_of("Longbow (Base)", 14);
        let bow = bands(&rows, "longbow");
        assert_eq!(bow.len(), 10, "a projectile weapon reaches ten range increments: {bow:?}");
        assert_eq!(bow[9].0, bow[0].0 - 18, "-2 per full increment past the first");
        assert!(!rows.iter().any(|row| row.id.starts_with("combat.weapon_misfire.") || row.detail.contains("Against touch AC.")));
        let rows = rows_of("Dagger (Base)", 14);
        assert_eq!(bands(&rows, "daggerthrown").len(), 5, "a thrown weapon reaches five range increments");
        let rows = rows_of("Longsword (Base)", 14);
        assert!(bands(&rows, "longsword").is_empty(), "a melee weapon has no range band");
        assert_eq!(row(&rows, "combat.weapon_range_increment.longsword").value, 0, "a melee weapon's range increment reads 0");
    }

    /// A melee weapon that can be thrown has a second line, `<weapon>thrown` (PCGen's `Dagger (Thrown)`):
    /// its attack with Dexterity in place of the melee line's Strength, each attack of its full attack,
    /// its threat range, its range increment and bands; the melee line's range reads 0, with no band.
    #[test]
    fn a_thrown_weapon_has_a_thrown_line_with_dexterity_its_full_attack_threat_and_range() {
        // Fighter 11, Strength 12 (+1), Dexterity 16 (+3): the melee dagger +12, thrown +14.
        for (weapon, slug) in [("Dagger (Base)", "dagger"), ("Dagger (Adamantine)", "daggeradamantine")] {
            let rows = rows_of(weapon, 16);
            assert_eq!(row(&rows, &format!("combat.weapon_attack_bonus.{slug}")).value, 12, "{weapon}: the melee line");
            let thrown = row(&rows, &format!("combat.weapon_attack_bonus.{slug}thrown"));
            assert_eq!(thrown.value, 14, "{weapon}: base attack +11, Dexterity +3: {}", thrown.detail);
            assert!(thrown.detail.contains(" (Thrown): "), "{weapon}: the line names itself: {}", thrown.detail);
            let attacks: Vec<i16> = (1..=3).map(|n| row(&rows, &format!("combat.weapon_iterative_attack.{slug}thrown.{n}")).value).collect();
            assert_eq!(attacks, [14, 9, 4], "{weapon}: three attacks at base attack +11");
            assert_eq!(row(&rows, &format!("combat.weapon_threat_range_low.{slug}thrown")).value, 19, "{weapon}: the dagger's 19-20");
            assert_eq!(row(&rows, &format!("combat.weapon_range_increment.{slug}thrown")).value, 10, "{weapon}: the record's 10 ft.");
            assert_eq!(bands(&rows, &format!("{slug}thrown"))[0], (14, "+14/+9/+4".to_owned()), "{weapon}: band 1 is the thrown attack");
            assert_eq!(row(&rows, &format!("combat.weapon_range_increment.{slug}")).value, 0, "{weapon}: the melee line's range reads 0");
            assert!(bands(&rows, slug).is_empty(), "{weapon}: the melee line has no band");
        }
        let rows = rows_of("Longsword (Base)", 16);
        assert!(!rows.iter().any(|row| row.id.contains("thrown")), "a weapon that cannot be thrown has no thrown line");
    }

    /// Hand of the Acolyte (the Magic domain): the melee weapon in hand flies at a foe within 30 feet,
    /// one attack, Wisdom in place of Dexterity. A Cleric 5 (base attack +3), Strength 10, Wisdom 18
    /// (+4), holding a Heavy Mace: its line reads +7; without the domain it has none.
    #[test]
    fn hand_of_the_acolyte_gives_a_held_melee_weapon_a_line_with_wisdom_at_30_feet() {
        let cleric = |domain: &str| {
            let mut input = load_character_input_fixture(
                "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:cleric:5\n\
                 ability=strength:10\nability=dexterity:10\nability=constitution:14\nability=intelligence:10\n\
                 ability=wisdom:18\nability=charisma:8\n",
            )
            .character_input
            .expect("the fixture loads");
            input.chosen.selected_choices.push(SelectedChoice { choice_set_id: "choice:cleric_domain".to_owned(), selection_id: domain.to_owned() });
            input.chosen.equipment_selections = vec![EquipmentSelection {
                item_id: "Mace (Heavy)".to_owned(),
                equipped_or_active: true,
                active_state: ActiveState::EquippedActive,
                applied_modifiers: Vec::new(),
            }];
            let base = compute_pilot_base_chassis(&input);
            let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
            let mut rows = per_weapon_combat_rows(&base, &input);
            rows.extend(corpus_weapon_attack_rows(&base, &input, &corpus));
            rows
        };
        let rows = cleric("domain:magic");
        let line = row(&rows, "combat.weapon_attack_bonus.maceheavyhandoftheacolyte");
        assert_eq!(line.value, 7, "base attack +3, Wisdom +4: {}", line.detail);
        assert!(line.detail.contains("Mace (Heavy) (Hand of the Acolyte): "), "{}", line.detail);
        assert_eq!(row(&rows, "combat.weapon_range_increment.maceheavyhandoftheacolyte").value, 30);
        assert!(!rows.iter().any(|row| row.id.starts_with("combat.weapon_iterative_attack.maceheavyhandoftheacolyte")), "one attack, a standard action");
        assert!(!rows.iter().any(|row| row.id.contains("thrown")), "a heavy mace is not a thrown weapon");
        assert!(!cleric("domain:good").iter().any(|row| row.id.contains("handoftheacolyte")), "no Magic domain, no line");
    }
}

/// An item the character wears or holds that lets its user cast a spell adds an explanation row, read
/// by the Spells tab's Items section; an item put away adds none.
#[cfg(test)]
mod item_spell_row_tests {
    use super::*;
    use crate::rules_core::character_input::load_character_input_fixture;
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use std::path::Path;

    fn rows_wearing_the_helm(state: ActiveState) -> Vec<ComputationExplanation> {
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:3\n\
             ability=strength:14\nability=dexterity:12\nability=constitution:14\nability=intelligence:10\n\
             ability=wisdom:10\nability=charisma:10\n",
        )
        .character_input
        .expect("the fixture loads");
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: "Helm of Teleportation".to_owned(),
            equipped_or_active: state == ActiveState::EquippedActive,
            active_state: state,
            applied_modifiers: Vec::new(),
        }];
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        compute_pilot_with_corpus(&input, &corpus).base.explanations.into_iter().filter(|row| row.id.starts_with("item_spell.")).collect()
    }

    #[test]
    fn item_spell_row_equipped_helm_gives_teleport_three_a_day() {
        let rows = rows_wearing_the_helm(ActiveState::EquippedActive);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].id, "item_spell.helmofteleportation.teleport");
        assert_eq!(rows[0].value, 3, "{}", rows[0].detail);
        assert_eq!(rows[0].detail, "Helm of Teleportation: Teleport, 3/day, caster level 9");
    }

    #[test]
    fn item_spell_row_absent_once_the_helm_is_put_away() {
        assert_eq!(rows_wearing_the_helm(ActiveState::SelectedInactive), Vec::new());
        assert_eq!(rows_wearing_the_helm(ActiveState::Absent), Vec::new());
    }
}

/// One weapon line per held copy. Every copy of a kind gets its own rows, keyed
/// `<slug>` for the kind's first copy and `<slug>.<n>` for the n-th further one, in hand first, then
/// carried; each line holds its category and critical multiplier; a shield that states a damage die
/// is a bash line (a buckler is not: CRB, "you can't bash someone with a buckler"); the sheet's melee
/// and ranged lines are base attack, ability and size with no weapon, each iterative attack a row.
#[cfg(test)]
mod weapon_line_per_copy_tests {
    use super::*;
    use crate::rules_core::character_input::load_character_input_fixture;
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use std::path::Path;

    /// A Human Fighter `level` (base attack = level), Strength 14 (+2), Dexterity 13 (+1), holding `items`.
    fn fighter(level: u8, items: &[(&str, ActiveState, &[&str])]) -> CharacterInput {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:{level}\n\
             ability=strength:14\nability=dexterity:13\nability=constitution:14\nability=intelligence:10\n\
             ability=wisdom:12\nability=charisma:8\n",
        ))
        .character_input
        .expect("the fixture loads");
        input.chosen.equipment_selections = items
            .iter()
            .map(|(item, state, modifiers)| EquipmentSelection {
                item_id: (*item).to_owned(),
                equipped_or_active: *state == ActiveState::EquippedActive,
                active_state: *state,
                applied_modifiers: modifiers.iter().map(|m| (*m).to_owned()).collect(),
            })
            .collect();
        input
    }

    fn corpus() -> SourcePackageContent<'static> {
        load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }])
    }

    /// The rows of the weapons in hand, as the sheet holds them: the table path's, then the corpus path's.
    fn in_hand(input: &CharacterInput) -> Vec<ComputationExplanation> {
        let base = compute_pilot_base_chassis(input);
        let mut rows = per_weapon_combat_rows(&base, input);
        rows.extend(corpus_weapon_attack_rows(&base, input, &corpus()));
        rows
    }

    fn value(rows: &[ComputationExplanation], id: &str) -> Option<i16> {
        rows.iter().find(|row| row.id == id).map(|row| row.value)
    }

    fn printed(rows: &[ComputationExplanation], id: &str) -> Option<String> {
        rows.iter().find(|row| row.id == id).and_then(|row| row.detail.split_once(':').map(|(head, _)| head.to_owned()))
    }

    const IN_HAND: ActiveState = ActiveState::EquippedActive;
    const CARRIED: ActiveState = ActiveState::SelectedInactive;

    #[test]
    fn two_daggers_in_hand_are_two_lines_each_with_its_thrown_line() {
        let rows = in_hand(&fighter(6, &[("Dagger (Base)", IN_HAND, &[]), ("Dagger (Base)", IN_HAND, &[])]));
        for copy in ["dagger", "dagger.1", "daggerthrown", "daggerthrown.1"] {
            assert!(value(&rows, &format!("combat.weapon_attack_bonus.{copy}")).is_some(), "{copy}: an attack row");
            assert!(value(&rows, &format!("combat.weapon_threat_range_low.{copy}")).is_some(), "{copy}: a threat row");
            assert_eq!(value(&rows, &format!("combat.weapon_iterative_attack.{copy}.2")), value(&rows, &format!("combat.weapon_attack_bonus.{copy}")).map(|a| a - 5), "{copy}: its full attack");
        }
        assert!(value(&rows, "combat.weapon_damage_bonus.dagger.1").is_some(), "the second copy's feat damage row");
        assert!(value(&rows, "combat.weapon_attack_bonus.dagger.2").is_none(), "two copies, two lines");
    }

    #[test]
    fn a_keen_rapier_beside_a_plain_one_has_its_own_threat_row() {
        let keen = crate::rules_core::damage_total::KEEN_MODIFIER;
        let rows = in_hand(&fighter(1, &[("Rapier (Base)", IN_HAND, &[]), ("Rapier (Base)", IN_HAND, &[keen])]));
        assert_eq!(value(&rows, "combat.weapon_threat_range_low.rapier"), Some(18));
        assert_eq!(value(&rows, "combat.weapon_threat_range_low.rapier.1"), Some(15), "the keen copy doubles 18-20");
    }

    /// Fighter Weapon Training is a weapon term, so it is on the line of a weapon in its group
    /// (ruling Q-E1.7-1), not on the melee line: a Fighter 5 with Heavy Blades adds +1 to a
    /// variant longsword's line (CRB Fighter, "Weapon Training").
    #[test]
    fn fighter_weapon_training_is_on_the_line_of_a_weapon_in_its_group() {
        let sword = [("Longsword (Cold Iron/Masterwork)", IN_HAND, &[] as &[&str])];
        let line = "combat.weapon_attack_bonus.longswordcoldironmasterwork";
        let untrained = fighter(5, &sword);
        let mut trained = untrained.clone();
        trained.chosen.selected_choices.push(crate::rules_core::character_input::SelectedChoice {
            choice_set_id: "choice:fighter_weapon_training_group".to_owned(),
            selection_id: "group:heavy_blades".to_owned(),
        });
        let before = value(&in_hand(&untrained), line).expect("the variant longsword's line");
        assert_eq!(value(&in_hand(&trained), line), Some(before + 1));
    }

    /// The table weapon's line takes Fighter Weapon Training as the corpus variant's line does, so a
    /// plain longsword and a cold iron one move together.
    #[test]
    fn fighter_weapon_training_is_on_the_table_weapon_line_as_on_the_corpus_line() {
        let items = [("Longsword (Base)", IN_HAND, &[] as &[&str]), ("Longsword (Cold Iron/Masterwork)", IN_HAND, &[])];
        let untrained = fighter(5, &items);
        let mut trained = untrained.clone();
        trained.chosen.selected_choices.push(crate::rules_core::character_input::SelectedChoice {
            choice_set_id: "choice:fighter_weapon_training_group".to_owned(),
            selection_id: "group:heavy_blades".to_owned(),
        });
        for line in ["combat.weapon_attack_bonus.longsword", "combat.weapon_attack_bonus.longswordcoldironmasterwork"] {
            let before = value(&in_hand(&untrained), line).unwrap_or_else(|| panic!("{line}"));
            assert_eq!(value(&in_hand(&trained), line), Some(before + 1), "{line}");
        }
    }

    /// Weapon Focus (Longbow) covers the composite longbow, the longbow a proficiency names: both lines
    /// take its +1, and a shortbow's does not.
    #[test]
    fn weapon_focus_on_the_longbow_covers_the_composite_longbow() {
        let items = [("Longbow (Base)", IN_HAND, &[] as &[&str]), ("Longbow (Composite)", IN_HAND, &[]), ("Shortbow (Base)", IN_HAND, &[])];
        let plain = fighter(1, &items);
        let mut focused = plain.clone();
        focused.chosen.selected_feats.push("feat:weapon_focus".to_owned());
        focused.chosen.selected_choices.push(crate::rules_core::character_input::SelectedChoice {
            choice_set_id: "choice:weapon_focus_target".to_owned(),
            selection_id: "weapon:longbow".to_owned(),
        });
        let (before, after) = (in_hand(&plain), in_hand(&focused));
        let line = |rows: &[ComputationExplanation], id: &str| value(rows, &format!("combat.weapon_attack_bonus.{id}")).unwrap_or_else(|| panic!("{id}: {:?}", rows.iter().map(|r| &r.id).collect::<Vec<_>>()));
        for id in ["longbow", "longbowcomposite"] {
            assert_eq!(line(&after, id), line(&before, id) + 1, "{id}");
        }
        assert_eq!(line(&after, "shortbow"), line(&before, "shortbow"));
    }

    /// Ammunition that states a damage die (`haog_equip_arms_armor.lst:17` Sharpstones, `TYPE:Ammunition...`,
    /// `DAMAGE:1d4`) is fired from a sling, not swung: no attack line. A weapon beside it keeps its line.
    #[test]
    fn ammunition_with_a_damage_die_has_no_attack_line() {
        let input = fighter(1, &[("Sharpstones", IN_HAND, &[]), ("Sharpstones (10)", IN_HAND, &[]), ("Dagger (Adamantine)", IN_HAND, &[])]);
        let corpus = load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "halflings_of_golarion", dir: Path::new("data/corpus/halflings_of_golarion") },
        ]);
        let rows = corpus_weapon_attack_rows(&compute_pilot_base_chassis(&input), &input, &corpus);
        let lines: Vec<&str> = rows.iter().filter(|row| row.id.starts_with("combat.weapon_attack_bonus.")).map(|row| row.id.as_str()).collect();
        assert_eq!(lines, ["combat.weapon_attack_bonus.daggeradamantine", "combat.weapon_attack_bonus.daggeradamantinethrown"]);
    }

    #[test]
    fn two_copies_of_a_corpus_weapon_are_two_lines() {
        let rows = in_hand(&fighter(1, &[("Dagger (Adamantine)", IN_HAND, &[]), ("Dagger (Adamantine)", IN_HAND, &[])]));
        assert!(value(&rows, "combat.weapon_attack_bonus.daggeradamantine").is_some());
        assert!(value(&rows, "combat.weapon_attack_bonus.daggeradamantine.1").is_some());
        assert!(value(&rows, "combat.weapon_threat_range_low.daggeradamantine.1").is_some());
    }

    #[test]
    fn a_carried_copy_follows_the_copies_in_hand() {
        let input = fighter(1, &[("Dagger (Base)", CARRIED, &[]), ("Dagger (Base)", IN_HAND, &[])]);
        let carried = carried_weapon_combat_rows(&compute_pilot_base_chassis(&input), &input, &corpus());
        assert!(value(&carried, "combat.weapon_attack_bonus.dagger").is_none(), "the copy in hand is the first line, not the carried one's");
        let row = carried.iter().find(|row| row.id == "combat.weapon_attack_bonus.dagger.1").expect("the carried copy's line");
        assert!(row.detail.ends_with(CARRIED_WEAPON_ROW_NOTE), "{}", row.detail);
    }

    #[test]
    fn a_heavy_shield_is_a_bash_line_and_a_buckler_is_not() {
        let rows = in_hand(&fighter(1, &[("Shield (Heavy/Steel)", IN_HAND, &[]), ("Darkwood Buckler", IN_HAND, &[])]));
        assert_eq!(value(&rows, "combat.weapon_attack_bonus.shieldheavysteel"), Some(3), "base attack +1, Strength +2");
        assert_eq!(value(&rows, "combat.weapon_crit_multiplier.shieldheavysteel"), Some(2));
        assert_eq!(printed(&rows, "combat.weapon_category.shieldheavysteel").as_deref(), Some("Non-Standard-Melee"));
        assert!(!rows.iter().any(|row| row.id.ends_with(".darkwoodbuckler")), "no bash with a buckler");
    }

    #[test]
    fn each_line_holds_its_category_and_critical_multiplier() {
        let rows = in_hand(&fighter(1, &[("Dagger (Base)", IN_HAND, &[]), ("Bastard Sword (Base)", IN_HAND, &[]), ("Longbow (Base)", IN_HAND, &[])]));
        for (line, category, multiplier) in [
            ("dagger", "Simple-Both (Melee)", 2),
            ("daggerthrown", "Simple-Both (Ranged)", 2),
            ("bastardsword", "Martial/Exotic-Melee", 2),
            ("longbow", "Martial-Ranged", 3),
        ] {
            assert_eq!(printed(&rows, &format!("combat.weapon_category.{line}")).as_deref(), Some(category), "{line}");
            assert_eq!(value(&rows, &format!("combat.weapon_crit_multiplier.{line}")), Some(multiplier), "{line}");
        }
    }

    #[test]
    fn carried_holy_water_is_a_ranged_line() {
        let input = fighter(6, &[("Holy Water (Flask)", CARRIED, &[])]);
        let rows = carried_weapon_combat_rows(&compute_pilot_base_chassis(&input), &input, &corpus());
        let slug = normalize_weapon_identity("Holy Water (Flask)");
        assert_eq!(value(&rows, &format!("combat.weapon_attack_bonus.{slug}")), Some(7), "base attack +6, Dexterity +1");
        assert_eq!(value(&rows, &format!("combat.weapon_iterative_attack.{slug}.2")), Some(2));
        assert_eq!(printed(&rows, &format!("combat.weapon_category.{slug}")).as_deref(), Some("Non-Standard-Ranged"));
    }

    #[test]
    fn the_sheet_melee_and_ranged_lines_are_base_attack_ability_and_size_per_iterative_attack() {
        // A longsword in hand: the melee line holds no weapon term.
        let input = fighter(11, &[("Longsword (Base)", IN_HAND, &[])]);
        let rows = baseline_attack_rows(&compute_pilot_base_chassis(&input), &input, (0, ""));
        let line = |kind: &str| -> Vec<i16> {
            let first = value(&rows, &format!("combat.baseline_{kind}_attack_bonus")).into_iter();
            first.chain((2..=4).filter_map(|n| value(&rows, &format!("combat.baseline_{kind}_iterative_attack.{n}")))).collect()
        };
        assert_eq!(line("melee"), vec![13, 8, 3], "base attack +11, Strength +2, Medium");
        assert_eq!(line("ranged"), vec![12, 7, 2], "base attack +11, Dexterity +1, Medium");
        let worn = baseline_attack_rows(&compute_pilot_base_chassis(&input), &input, (1, "Ring of Sample +1"));
        assert_eq!(value(&worn, "combat.baseline_melee_iterative_attack.3"), Some(4), "what a worn item states on every attack is on each");
    }
}

/// Bracers of Falcon's Aim worn (APG Aspect of the Falcon, +1 competence on ranged attacks): every
/// ranged attack line takes the +1 and no melee line does, on both producers of a weapon line: the
/// ranged baseline and its misc part, a table bow and its full attack, a table dagger's and a corpus
/// dagger's thrown line. The bracers carried, not worn, add nothing.
#[cfg(test)]
mod worn_ranged_attack_tests {
    use super::*;
    use crate::rules_core::character_input::load_character_input_fixture;
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::pilot_compute::upsert_total_part_rows;
    use std::path::Path;

    fn rows(bracers: ActiveState) -> BTreeMap<String, i16> {
        rows_with(&["Longbow (Base)", "Dagger (Base)", "Dagger (Adamantine)", "Longsword (Base)"], &[("item:bracers_of_falcon_s_aim", bracers)])
    }

    fn rows_with(weapons: &[&str], worn: &[(&str, ActiveState)]) -> BTreeMap<String, i16> {
        rows_of("class:fighter:11", weapons, worn)
    }

    fn rows_of(class_level: &str, weapons: &[&str], worn: &[(&str, ActiveState)]) -> BTreeMap<String, i16> {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level={class_level}\n\
             ability=strength:12\nability=dexterity:16\nability=constitution:14\nability=intelligence:10\n\
             ability=wisdom:10\nability=charisma:8\n",
        ))
        .character_input
        .expect("the fixture loads");
        let held = |item: &str, state: ActiveState| EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: state == ActiveState::EquippedActive,
            active_state: state,
            applied_modifiers: Vec::new(),
        };
        input.chosen.equipment_selections =
            weapons.iter().map(|item| held(item, ActiveState::EquippedActive)).chain(worn.iter().map(|(item, state)| held(item, *state))).collect();
        let base = compute_pilot_base_chassis(&input);
        let corpus = load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "ultimate_combat", dir: Path::new("data/corpus/ultimate_combat") },
        ]);
        let mut rows = per_weapon_combat_rows(&base, &input);
        rows.extend(corpus_weapon_attack_rows(&base, &input, &corpus));
        rows.extend(baseline_attack_rows(&base, &input, (0, "")));
        upsert_total_part_rows(&mut rows, base.base_attack_bonus, base.base_saves, base.ability_modifiers, Some(0));
        rows.into_iter().map(|row| (row.id, row.value)).collect()
    }

    /// A carried bow's line is the bow taken in hand and nothing else: bracers in the backpack stay
    /// unworn on it, and worn bracers add their +1 once.
    #[test]
    fn a_carried_bow_s_line_takes_only_the_bow_in_hand() {
        let longbow = |bracers: Option<ActiveState>| {
            let mut input = load_character_input_fixture(
                "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:11\n\
                 ability=strength:12\nability=dexterity:16\nability=constitution:14\nability=intelligence:10\n\
                 ability=wisdom:10\nability=charisma:8\n",
            )
            .character_input
            .expect("the fixture loads");
            let held = |item: &str, state: ActiveState| EquipmentSelection {
                item_id: item.to_owned(),
                equipped_or_active: state == ActiveState::EquippedActive,
                active_state: state,
                applied_modifiers: Vec::new(),
            };
            input.chosen.equipment_selections = std::iter::once(held("Longbow (Base)", ActiveState::SelectedInactive))
                .chain(bracers.map(|state| held("item:bracers_of_falcon_s_aim", state)))
                .collect();
            let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
            carried_weapon_combat_rows(&compute_pilot_base_chassis(&input), &input, &corpus)
                .into_iter()
                .find(|row| row.id == "combat.weapon_attack_bonus.longbow")
                .map(|row| row.value)
                .expect("the carried bow has a line")
        };
        let bare = longbow(None);
        assert_eq!(longbow(Some(ActiveState::SelectedInactive)), bare, "bracers in the backpack add nothing");
        assert_eq!(longbow(Some(ActiveState::EquippedActive)), bare + 1, "worn bracers add +1 once");
    }

    #[test]
    fn worn_falcon_s_aim_adds_one_to_every_ranged_attack_line_and_to_no_melee_line() {
        let (worn, carried) = (rows(ActiveState::EquippedActive), rows(ActiveState::SelectedInactive));
        let moved = |id: &str| worn.get(id).zip(carried.get(id)).map(|(worn, carried)| worn - carried).unwrap_or_else(|| panic!("no {id} row"));
        for id in [
            "combat.baseline_ranged_attack_bonus",
            "combat.baseline_ranged_attack_misc",
            "combat.baseline_ranged_iterative_attack.2",
            "combat.weapon_attack_bonus.longbow",
            "combat.weapon_iterative_attack.longbow.2",
            "combat.weapon_attack_bonus.daggerthrown",
            "combat.weapon_attack_bonus.daggeradamantinethrown",
        ] {
            assert_eq!(moved(id), 1, "{id}");
        }
        for id in [
            "combat.baseline_melee_attack_bonus",
            "combat.weapon_attack_bonus.dagger",
            "combat.weapon_attack_bonus.daggeradamantine",
            "combat.weapon_attack_bonus.longsword",
        ] {
            assert_eq!(moved(id), 0, "{id}");
        }
    }

    /// A line a worn item's ability states on every attack reaches every attack line once: the
    /// Book of Infinite Spells (CRB) gives a non-spellcaster who holds it one negative level, -1 on
    /// all attack rolls. Melee and ranged baselines, a melee weapon, a bow, a dagger and its thrown
    /// line each move by exactly -1.
    #[test]
    fn a_worn_items_every_attack_line_reaches_melee_ranged_and_thrown_lines_once() {
        let weapons = ["Longbow (Base)", "Dagger (Base)", "Longsword (Base)"];
        let plain = rows_with(&weapons, &[]);
        let held = rows_with(&weapons, &[("item:book_of_infinite_spells", ActiveState::EquippedActive)]);
        let moved = |id: &str| held.get(id).zip(plain.get(id)).map(|(after, before)| after - before).unwrap_or_else(|| panic!("no {id} row"));
        for id in [
            "combat.baseline_melee_attack_bonus",
            "combat.baseline_ranged_attack_bonus",
            "combat.weapon_attack_bonus.longsword",
            "combat.weapon_attack_bonus.longbow",
            "combat.weapon_attack_bonus.dagger",
            "combat.weapon_attack_bonus.daggerthrown",
        ] {
            assert_eq!(moved(id), -1, "{id}");
        }
    }

    /// Greater Bracers of Archery (CRB): +2 competence on attack rolls with a longbow or shortbow
    /// the wearer is proficient with, a composite one too; no other line moves. Worn beside the
    /// Falcon's Aim bracers, one competence bonus counts: the higher, +2.
    #[test]
    fn worn_greater_bracers_of_archery_add_two_to_each_bow_line_only() {
        let weapons = ["Longbow (Base)", "Longbow (Composite)", "Shortbow (Base)", "Crossbow (Light)", "Dagger (Base)"];
        let plain = rows_with(&weapons, &[]);
        let archer = rows_with(&weapons, &[("Bracers of Archery (Greater)", ActiveState::EquippedActive)]);
        let both = rows_with(&weapons, &[("Bracers of Archery (Greater)", ActiveState::EquippedActive), ("item:bracers_of_falcon_s_aim", ActiveState::EquippedActive)]);
        let moved = |rows: &BTreeMap<String, i16>, id: &str| rows.get(id).zip(plain.get(id)).map(|(after, before)| after - before).unwrap_or_else(|| panic!("no {id} row"));
        for id in ["combat.weapon_attack_bonus.longbow", "combat.weapon_attack_bonus.longbowcomposite", "combat.weapon_attack_bonus.shortbow", "combat.weapon_iterative_attack.longbow.2"] {
            assert_eq!(moved(&archer, id), 2, "{id}");
            assert_eq!(moved(&both, id), 2, "{id}: one competence bonus");
        }
        for id in ["combat.weapon_attack_bonus.crossbowlight", "combat.weapon_attack_bonus.dagger", "combat.weapon_attack_bonus.daggerthrown", "combat.baseline_ranged_attack_bonus"] {
            assert_eq!(moved(&archer, id), 0, "{id}");
        }
    }

    /// Throw Anything (CRB feat; an alchemist's at 1st level, APG): +1 circumstance on attack rolls
    /// with thrown splash weapons. An alchemist's acid flask is one higher than a fighter's of the same
    /// base attack and Dexterity; a dagger in the same hands does not move.
    #[test]
    fn throw_anything_adds_one_to_a_splash_weapon_attack_only() {
        let weapons = ["Acid (Flask)", "Dagger (Base)"];
        let fighter = rows_of("class:fighter:1", &weapons, &[]);
        let alchemist = rows_of("class:alchemist:2", &weapons, &[]);
        let attack = |rows: &BTreeMap<String, i16>, id: &str| *rows.get(id).unwrap_or_else(|| panic!("no {id} row: {rows:?}"));
        // Both have base attack +1 and Dexterity +3.
        assert_eq!(attack(&fighter, "combat.weapon_attack_bonus.acidflask"), 4);
        assert_eq!(attack(&alchemist, "combat.weapon_attack_bonus.acidflask"), 5);
        assert_eq!(attack(&alchemist, "combat.weapon_attack_bonus.daggerthrown"), attack(&fighter, "combat.weapon_attack_bonus.daggerthrown"));
    }

    /// Power Attack (CRB feat) with its toggle on: at base attack +5 (step 2) every melee weapon line is
    /// 2 lower, the table's heavy flail and a wakizashi the table does not hold alike, and a longbow's
    /// line and a dagger's thrown line do not move; with the toggle off, or without the feat, nothing moves. Its damage is +2 a
    /// step, +50% two-handed: the heavy flail +6, the wakizashi +4, the longbow nothing.
    #[test]
    fn power_attack_on_moves_every_melee_weapon_line_and_no_ranged_one() {
        let weapons = ["Flail (Heavy)", "Wakizashi", "Longbow", "Dagger (Base)"];
        let toggle = |state| [("power_attack", state)];
        let off = rows_of("class:fighter:5\nfeat=feat:power_attack", &weapons, &toggle(ActiveState::SelectedInactive));
        let on = rows_of("class:fighter:5\nfeat=feat:power_attack", &weapons, &toggle(ActiveState::EquippedActive));
        let no_feat = rows_of("class:fighter:5", &weapons, &toggle(ActiveState::EquippedActive));
        let attack = |rows: &BTreeMap<String, i16>, slug: &str| *rows.get(&format!("combat.weapon_attack_bonus.{slug}")).unwrap_or_else(|| panic!("no {slug} row: {rows:?}"));
        // A dagger's melee line takes it; its thrown line, a ranged attack, does not.
        for (slug, moved) in [("flailheavy", -2), ("wakizashi", -2), ("longbow", 0), ("dagger", -2), ("daggerthrown", 0)] {
            assert_eq!(attack(&on, slug) - attack(&off, slug), moved, "{slug}");
            assert_eq!(attack(&no_feat, slug), attack(&off, slug), "{slug}: no feat, no Power Attack");
        }
        let damage = |state| {
            let mut input = load_character_input_fixture(
                "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:5\nfeat=feat:power_attack\n\
                 ability=strength:12\nability=dexterity:16\nability=constitution:14\nability=intelligence:10\nability=wisdom:10\nability=charisma:8\n",
            )
            .character_input
            .expect("the fixture loads");
            let held = |item: &str, state| EquipmentSelection { item_id: item.to_owned(), equipped_or_active: true, active_state: state, applied_modifiers: Vec::new() };
            input.chosen.equipment_selections = weapons.iter().map(|item| held(item, ActiveState::EquippedActive)).chain([held("power_attack", state)]).collect();
            let corpus = load_equipment_corpus(&[
                BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
                BookCorpusRoot { book_id: "ultimate_combat", dir: Path::new("data/corpus/ultimate_combat") },
            ]);
            let effects = compute_equipment_effects(&input.chosen.equipment_selections, &corpus);
            crate::rules_core::damage_total::resolve_weapon_damage_breakdown(&input, &corpus, &effects, 1)
                .into_iter()
                .map(|weapon| (weapon.weapon_item_id, weapon.feat_effects.iter().filter(|effect| effect.feat_key == "Power Attack").map(|effect| effect.damage_bonus).sum::<i16>()))
                .collect::<BTreeMap<String, i16>>()
        };
        let on = damage(ActiveState::EquippedActive);
        assert_eq!([on["Flail (Heavy)"], on["Wakizashi"], on["Longbow"]], [6, 4, 0], "{on:?}");
        assert!(damage(ActiveState::SelectedInactive).values().all(|bonus| *bonus == 0));
    }

    /// Weapon Finesse (CRB): Dexterity in place of Strength on a light weapon. A wakizashi, which the
    /// CRB table does not hold, is light and tagged `Finesseable`: with the feat its line reads
    /// Dexterity (+3), not Strength (+1).
    #[test]
    fn weapon_finesse_reaches_a_finesseable_weapon_the_table_does_not_hold() {
        let attack = |rows: &BTreeMap<String, i16>| *rows.get("combat.weapon_attack_bonus.wakizashi").unwrap_or_else(|| panic!("no wakizashi row: {rows:?}"));
        let plain = rows_of("class:rogue:5", &["Wakizashi"], &[]);
        let finesse = rows_of("class:rogue:5\nfeat=feat:weapon_finesse", &["Wakizashi"], &[]);
        assert_eq!(attack(&finesse) - attack(&plain), 2);
    }

    /// CRB "Armor Proficiency": armor its wearer is not proficient with puts its armor check penalty
    /// on her attack rolls. A wizard (no armor proficiency) in a breastplate (-4) is 4 lower on a
    /// table dagger's line, its thrown line and full attack, and on a dagger the table does not hold
    /// by name; a fighter (proficient with all armor) in the same breastplate is not.
    #[test]
    fn armor_the_wearer_is_not_proficient_with_puts_its_check_penalty_on_every_weapon_line() {
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let lines = |class_level: &str, breastplate: bool| -> (BTreeMap<String, i16>, (i16, String)) {
            let mut input = load_character_input_fixture(&format!(
                "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level={class_level}\n\
                 ability=strength:12\nability=dexterity:16\nability=constitution:14\nability=intelligence:10\n\
                 ability=wisdom:10\nability=charisma:8\n",
            ))
            .character_input
            .expect("the fixture loads");
            let held = |item: &str| EquipmentSelection { item_id: item.to_owned(), equipped_or_active: true, active_state: ActiveState::EquippedActive, applied_modifiers: Vec::new() };
            input.chosen.equipment_selections = ["Dagger (Base)", "Dagger (Adamantine)"].into_iter().chain(breastplate.then_some("Breastplate")).map(held).collect();
            let receipt = compute_pilot_with_corpus(&input, &corpus);
            let mut rows = receipt.base.explanations.clone();
            rows.extend(corpus_weapon_attack_rows(&receipt.base, &input, &corpus));
            (rows.into_iter().filter(|row| row.id.starts_with("combat.weapon_")).map(|row| (row.id, row.value)).collect(), nonproficient_armor_attack_penalty(&input, &corpus))
        };
        let ids = ["combat.weapon_attack_bonus.dagger", "combat.weapon_attack_bonus.daggerthrown", "combat.weapon_iterative_attack.daggerthrown.1", "combat.weapon_attack_bonus.daggeradamantine"];
        for (class_level, moved) in [("class:wizard:5", -4), ("class:fighter:5", 0)] {
            let ((bare, _), (armored, penalty)) = (lines(class_level, false), lines(class_level, true));
            assert_eq!(penalty.0, moved, "{class_level}: {penalty:?}");
            for id in ids {
                let value = |rows: &BTreeMap<String, i16>| *rows.get(id).unwrap_or_else(|| panic!("{class_level}: no {id} row: {rows:?}"));
                assert_eq!(value(&armored) - value(&bare), moved, "{class_level}: {id}");
            }
        }
    }
}
