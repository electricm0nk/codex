//! Epic 6 — damage-total engine (SD-20 §1.6).
//!
//! Sequential after Epic 5 (equipment-effect engine, closed at `98613ae`)
//! because the full damage-modifier picture reads from equipment stat
//! breadth (STR mod + weapon enhancement + relevant feat effects) —
//! per `scope-draft.md` §1.6. This is Epic 6's only module (no
//! per-category subdirectory, unlike Epics 2/3/5/7 — the file-touch
//! partition lists `src/rules_core/damage_total.rs` as a single
//! one-cycle-at-a-time file, not a directory of per-category files).
//!
//! Work-unit order per Step 2 (one damage-class criterion per cycle):
//! base-dice round-trip, then STR-modifier handling, then
//! weapon-enhancement modifier, then feat-effect modifier, then
//! critical-threat-range, then critical-multiplier. The first work-unit
//! (base-dice round-trip) landed at `208f326`; this cycle lands the
//! second: STR-modifier handling (`resolve_str_damage_modifier`, per
//! PF1's Strength Bonus rule, CRB p.187 — full STR mod for a
//! one-handed/light primary-hand weapon, 1.5x for a two-handed weapon,
//! 0.5x for an off-hand weapon, verified against the corpus's real
//! `WIELD:` token the same way `resolve_base_damage_dice` reads
//! `DAMAGE:`).
//!
//! This cycle lands the fourth work-unit, `resolve_feat_damage_effect`:
//! a feat's damage-modifier contribution, **bounded to feats whose
//! `BONUS:` token is a directly-usable constant** (e.g. Weapon
//! Specialization / Greater Weapon Specialization's real
//! `BONUS:WEAPONPROF=%LIST|DAMAGE|2`), not the PCGen-formula-over-BAB
//! shape feats like Power Attack carry. See
//! `resolve_feat_damage_effect`'s own doc comment for the full in-scope
//! vs. out-of-scope boundary — this cycle resolves the prior blocked
//! attempt (`cycle-2026-07-17T1738`, recorded in the progress doc's
//! `damage:feat_effect` Open Blockers entry), a real gap
//! (`rules_catalog::crb::feats::FeatTableEntry` had no numeric effect
//! field at all) since resolved by `3d962c2`.
//!
//! Adapts `technical-design.md` §2.5's illustrative `compute_damage`
//! seam to this repo's real types per §2.0 (`RulesTables` retired — no
//! `rules_tables: &RulesTables` parameter anywhere; a table-store read,
//! when this epic needs one, imports the specific
//! `rules_catalog::crb::<table>` item directly). The full
//! `compute_damage(attacker, weapon, target, attack_roll) -> DamageRoll`
//! signature is not landed yet — it depends on STR-modifier, weapon-
//! enhancement, feat-effect, and critical-rules work-units this cycle
//! does not touch, and landing it now would mean fabricating those
//! fields. This cycle lands only the base-dice slice of that eventual
//! `DamageRoll`: `resolve_base_damage_dice`, which resolves a weapon
//! `item_id` against the corpus (the exact `equipment_id_resolve` /
//! `equipment_key_token` path `equipment_effects.rs` already uses — see
//! that module's own doc comment) and reads its real `DAMAGE:` token
//! into a structured `DiceExpression`. Verified directly against the
//! live corpus (`core_rulebook/cr_equip_arms_armor.lst`: `KEY:Longsword
//! (Base)` carries `DAMAGE:1d8`, `KEY:Dagger (Base)` carries
//! `DAMAGE:1d4`) — the same `DAMAGE:1d8` token
//! `equipment_effects/arms_armor.rs`'s own unit test already copied
//! verbatim for its weapon-control-record case.
//!
//! The second work-unit, `resolve_str_damage_modifier`, lands the
//! STR-modifier slice the same way: it resolves a weapon `item_id`
//! against the corpus via the identical `equipment_id_resolve` path,
//! reads its real `WIELD:` token, and computes the STR contribution per
//! PF1's Strength Bonus rule. Verified directly against the live corpus:
//! `KEY:Longsword (Base)` carries `WIELD:OneHanded`, `KEY:Dagger (Base)`
//! carries `WIELD:Light`, `KEY:Longspear (Base)` carries
//! `WIELD:TwoHanded` (`core_rulebook/cr_equip_arms_armor.lst` lines 165,
//! 142, 151 respectively).
//!
//! This cycle lands the third work-unit, `resolve_weapon_enhancement_modifier`:
//! a weapon's magical enhancement bonus (e.g. a "+1" weapon), which PF1
//! adds to both the attack roll and the damage roll. Unlike the first two
//! work-units (which read a corpus token directly off the weapon
//! record), this one composes with Epic 5's already-landed,
//! already-closed equipment-effect engine
//! (`equipment_effects::compute_equipment_effects` /
//! `equipment_effects::equipmods::compute_equipmods_effect`) rather than
//! re-deriving the `BONUS:WEAPON|...|TYPE=Enhancement` corpus lookup
//! independently — per this cycle's brief, that lookup is Epic 5's closed
//! authority for this token family. See `resolve_weapon_enhancement_modifier`'s
//! own doc comment for the bounded no-attachment-model scope this
//! composition works within.
//!
//! This cycle lands the fifth work-unit, `resolve_critical_threat_range`
//! (the fourth work-unit, feat-effect modifier, is a separate concurrent
//! cycle's territory and is not touched here): a weapon's
//! critical-threat-range, read directly off its own `CRITRANGE:` corpus
//! token via the identical `equipment_id_resolve` path the first two
//! work-units use — the same "read tokens straight off the resolved
//! record" pattern `equipment_effects/arms_armor.rs` already established.
//! Verified directly against the live corpus
//! (`core_rulebook/cr_equip_arms_armor.lst`: `KEY:Longsword (Base)`
//! carries `CRITRANGE:2` -> threatens 19-20, `KEY:Rapier (Base)` carries
//! `CRITRANGE:3` -> threatens 18-20).
//!
//! This cycle lands the sixth and FINAL work-unit,
//! `resolve_critical_multiplier`: a weapon's critical-hit damage
//! multiplier, read directly off its own `CRITMULT:` corpus token via the
//! identical `equipment_id_resolve` path the other token-reading
//! work-units use, parsing the corpus's `x<N>` value into the numeric
//! multiplier. Verified directly against the live corpus
//! (`core_rulebook/cr_equip_arms_armor.lst`: `KEY:Longsword (Base)`
//! carries `CRITMULT:x2`, `KEY:Longspear (Base)` carries `CRITMULT:x3`,
//! `KEY:Scythe (Base)` carries `CRITMULT:x4`). **This closes Epic 6** —
//! all six damage-class criteria (base-dice, STR-modifier,
//! weapon-enhancement, feat-effect, critical-threat-range,
//! critical-multiplier) are now landed.
//!
//! ## SD-35 `AT-35-E6-003-RULED` cycle 12 — where these values now come from
//!
//! Every "reads its real `<TOKEN>:` token" sentence above is the history of
//! how each work-unit was built, and each rule it states still holds. What
//! changed is the side of the ingest boundary the read happens on
//! (`decisions.md` §11, §19): the `DAMAGE:`, `BASEITEM:`, `WIELD:`,
//! `CRITRANGE:`, `CRITMULT:` and `BONUS:EQMWEAPON|DAMAGESIZE` spellings moved
//! to [`crate::pcgen_import::ir_converter::equipment_record_to_corpus`], and
//! this module reads the settled values off
//! [`crate::rules_core::equipment_record::CorpusEquipmentRecord`], resolved by
//! [`crate::rules_core::equipment_resolver::equipment_id_resolve`]
//! -- the same one resolution, answering in settled values and provenance.
//! The parity of the move is proved over all 7,803 live corpus equipment
//! records by `equipment_record`'s own
//! `every_live_corpus_equipment_record_carries_the_same_weapon_values_the_token_reads_produced`.

use crate::rules_core::character_input::{ActiveState, CharacterInput, EquipmentSelection};
use crate::rules_core::equipment_effects::{attached_weapon_enhancement, is_natural_attack_weapon, stand_in_record, EquipmentEffects};
use crate::rules_core::equipment_record::CorpusEquipmentRecord;
use crate::rules_core::equipment_resolver::{
    equipment_converted_resolve, equipment_id_resolve,
};
use crate::rules_core::pilot_compute::{normalize_weapon_identity, ComputationExplanation};
use crate::rules_core::pilot_compute_corpus::TableCellRef;
use crate::rules_core::rules_catalog::crb::feats::{feat_tables, EffectSelection, FeatEffectBonus};
use crate::rules_core::rules_catalog::RuleSetId;
use crate::rules_core::sheet_rule::{slug, ProseFamily, ProsePiece, SheetRulePackage};
use crate::rules_core::source_content::SourcePackageContent;
use crate::saved_character::equipment_sets::{copy_keys, CopyKey};

/// A PF1 dice expression, e.g. `"1d8"` -> `{ count: 1, die_size: 8 }`,
/// `"2d6"` -> `{ count: 2, die_size: 6 }`. `count` dice, each with
/// `die_size` faces, summed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DiceExpression {
    pub count: u8,
    pub die_size: u8,
}

impl DiceExpression {
    /// Parses a raw corpus `DAMAGE:` token value into a structured
    /// `DiceExpression`. Returns `None` for anything that does not match
    /// PF1's canonical `<count>d<size>` shape, including the degenerate
    /// `0d<n>` / `<n>d0` cases — honest absence rather than a fabricated
    /// default roll.
    pub fn parse(raw: &str) -> Option<DiceExpression> {
        let (count_str, size_str) = raw.split_once('d')?;
        let count: u8 = count_str.parse().ok()?;
        let die_size: u8 = size_str.parse().ok()?;
        if count == 0 || die_size == 0 {
            return None;
        }
        Some(DiceExpression { count, die_size })
    }

    /// A die as a copy's file writes it, with an optional flat term: `1d6+3` -> (1d6, 3),
    /// `1d4-1` -> (1d4, -1), `2d4` -> (2d4, 0). `None` for anything else (`1d6 fire`).
    pub fn parse_with_flat(raw: &str) -> Option<(DiceExpression, i16)> {
        let raw = raw.trim();
        let (die, flat) = match raw.find(['+', '-']) {
            Some(at) => (&raw[..at], raw[at..].strip_prefix('+').unwrap_or(&raw[at..]).parse().ok()?),
            None => (raw, 0),
        };
        Some((DiceExpression::parse(die)?, flat))
    }
}

/// The source name of the flat term a copy's written die adds (`1d6+3`: +3), on its damage parts.
pub const WRITTEN_DIE_FLAT_TERM: &str = "the flat term of the die its file writes";

/// One resolved weapon's base damage dice, with its corpus provenance.
/// This is the base-dice slice of the eventual `DamageRoll`
/// (`technical-design.md` §2.5) — `damage_modifier`,
/// `weapon_specialization_bonus`, `critical_threat_range`,
/// `critical_multiplier`, and `expected_damage` are later work-units'
/// fields, not fabricated here.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRollBaseDice {
    pub weapon_item_id: String,
    pub weapon_record_key: String,
    pub base_dice: DiceExpression,
    pub table_cell: Option<TableCellRef>,
}

/// The damage-total engine's first work-unit (SD-20 §1.6): resolves a
/// weapon selection's `item_id` against the corpus (same resolver path
/// `equipment_effects.rs` uses) and reads its real `DAMAGE:` token into a
/// structured `DiceExpression`.
///
/// Returns `None` when the item does not resolve against the corpus at
/// all, or resolves (directly, or via a `BASEITEM:` chase — see
/// `base_item_damage_dice_token` below) but carries no `DAMAGE:` token
/// anywhere in that chain (e.g. armor, or any other non-weapon item) —
/// both are honest absence, not a fabricated dice expression.
pub fn resolve_base_damage_dice(
    weapon_item_id: &str,
    corpus: &SourcePackageContent,
) -> Option<DamageRollBaseDice> {
    let (record, table_cell) =
        equipment_id_resolve(weapon_item_id, RuleSetId::Crb, corpus)?;
    let base_dice = record
        .base_damage_dice
        .or_else(|| base_item_damage_dice(record, corpus))?;
    let weapon_record_key = record.identity.clone();

    Some(DamageRollBaseDice {
        weapon_item_id: weapon_item_id.to_string(),
        weapon_record_key,
        base_dice,
        table_cell,
    })
}

/// `AT-34-E3-003` (bucket `M`, equipment sub-cause
/// `equipment_own_line_has_no_magnitude_but_closure_wiring_class_does`): a
/// PCGen alias row states no mechanical tokens of its own at all beyond a
/// `BASEITEM:` reference — the real corpus convention for "this record's
/// own stats are its base item's stats." `Crossbow (Light)`
/// (`core_rulebook/cr_equip_arms_armor.lst`) is the live instance: its own
/// row carries `BASEITEM:Light Crossbow (Base)` and no `DAMAGE:` token,
/// while `Light Crossbow (Base)` carries the real `DAMAGE:1d8`.
/// The stand-in item's IDENTITY is settled at ingest
/// ([`CorpusEquipmentRecord::base_item`], SD-35 `AT-35-E6-003-RULED`
/// cycle 12); the one-hop CHASE stays here, because it is a corpus
/// resolution and the converter has no corpus. It goes through the SAME
/// resolver `resolve_base_damage_dice` already calls for its primary
/// lookup — not a new resolution mechanism, a second call to the existing
/// one. A stand-in naming a record that does not resolve, or a chain more
/// than one hop deep, returns `None` rather than guessing or recursing.
fn base_item_damage_dice(
    record: &CorpusEquipmentRecord,
    corpus: &SourcePackageContent,
) -> Option<DiceExpression> {
    base_item_record(record, corpus)?.base_damage_dice
}

/// The record a `BASEITEM:` alias row names, one hop, through the same resolver (see
/// [`base_item_damage_dice`]): its wield, threat range and multiplier are the alias's too (SD-42
/// E4.MC: `Flail (Heavy)`, the record a PCGen import holds, printed `—` for all three).
fn base_item_record<'a>(record: &CorpusEquipmentRecord, corpus: &SourcePackageContent<'a>) -> Option<&'a CorpusEquipmentRecord> {
    equipment_converted_resolve(record.base_item.as_deref()?, corpus)
}

/// The Pathfinder RPG single-die weapon-damage-size progression table
/// (CRB p.187's weapon-size-change note; the same table `BONUS:
/// EQMWEAPON|DAMAGESIZE` steps along -- real corpus example: Core
/// Rulebook's `Special Quality ~ Spikes ~ Shieldbash` (Shield Spikes),
/// `BONUS:EQMWEAPON|DAMAGESIZE|1`, confirmed live against the pinned
/// PCGen oracle this cycle stepping a `DAMAGE:1d4` shield-bash host to
/// `1d6`). Covers only the single-die steps every real corpus
/// `DAMAGESIZE` chain this cycle read actually uses -- `step_single_die`
/// returns `None` for a multi-die base or an out-of-table step rather
/// than fabricate a die past what this table proves.
const SINGLE_DIE_STEP_TABLE: [u8; 8] = [1, 2, 3, 4, 6, 8, 10, 12];

/// Steps a single-die `DiceExpression` up (positive `steps`) or down
/// (negative) `SINGLE_DIE_STEP_TABLE`'s progression. `None` for a
/// multi-die base (`count != 1`), a base die size not in the table, or a
/// step that would land outside it -- never a fabricated die.
pub fn step_single_die(base: DiceExpression, steps: i32) -> Option<DiceExpression> {
    if base.count != 1 {
        return None;
    }
    let idx = SINGLE_DIE_STEP_TABLE.iter().position(|&d| d == base.die_size)? as i32;
    let new_idx = idx + steps;
    if new_idx < 0 {
        return None;
    }
    SINGLE_DIE_STEP_TABLE
        .get(new_idx as usize)
        .map(|&die_size| DiceExpression { count: 1, die_size })
}

/// A Medium weapon's damage die as a copy made for a `size` wielder rolls it (SD-41 E2.12): one
/// size up or down the PF1 Core Rulebook's weapon-size progression (Table 6-5, "Tiny and Large
/// Weapon Damage", and the weapon tables' Small column). `Medium` is the die itself. `None` for
/// a die the progression does not list, one that steps below a die (a Small `1d2` deals `1`),
/// and any size but Small, Medium and Large -- never a guessed die.
// shortcut: one step only (Small, Large); a Tiny or Huge copy needs the multi-step progression.
pub fn weapon_damage_for_size(medium: DiceExpression, size: crate::rules_core::size::SizeCategory) -> Option<DiceExpression> {
    use crate::rules_core::size::SizeCategory;
    // (Medium, Small, Large), each as (count, die).
    type Die = (u8, u8);
    const PROGRESSION: [(Die, Option<Die>, Die); 12] = [
        ((1, 2), None, (1, 3)),
        ((1, 3), Some((1, 2)), (1, 4)),
        ((1, 4), Some((1, 3)), (1, 6)),
        ((1, 6), Some((1, 4)), (1, 8)),
        ((1, 8), Some((1, 6)), (2, 6)),
        ((1, 10), Some((1, 8)), (2, 8)),
        ((1, 12), Some((1, 10)), (3, 6)),
        ((2, 4), Some((1, 6)), (2, 6)),
        ((2, 6), Some((1, 10)), (3, 6)),
        ((2, 8), Some((2, 6)), (3, 8)),
        ((2, 10), Some((2, 8)), (4, 8)),
        ((3, 6), Some((2, 6)), (4, 6)),
    ];
    let dice = |(count, die_size): Die| DiceExpression { count, die_size };
    if size == SizeCategory::Medium {
        return Some(medium);
    }
    let (_, small, large) = PROGRESSION.iter().find(|(m, _, _)| *m == (medium.count, medium.die_size))?;
    match size {
        SizeCategory::Small => small.map(dice),
        SizeCategory::Large => Some(dice(*large)),
        _ => None,
    }
}

/// Resolves a weapon's real base damage die (`resolve_base_damage_dice`)
/// stepped by every `BONUS:EQMWEAPON|DAMAGESIZE|<n>` chain carried by its
/// `EQMOD:`-referenced modifier records (SD-33 remediation wave 6,
/// `eqm-modifier-final` lane, `AT-33-E5-002` -- this shape had no
/// resolver at all before this cycle, confirmed absent by
/// `grep -rn "DAMAGESIZE" src/rules_core/equipment_effects*.rs
/// src/rules_core/damage_total.rs` returning nothing). The die-STEP
/// analogue of `resolve_weapon_enhancement_modifier`'s scalar bonus.
///
/// Returns `None` when the item has no base dice, carries no
/// `DAMAGESIZE` chain (a real "no step to apply" case a caller should
/// distinguish from a covered step by first calling
/// `resolve_base_damage_dice`), or the step lands outside
/// `step_single_die`'s covered table -- honest absence, never a
/// fabricated die.
pub fn resolve_eqmweapon_damagesize_effect(
    weapon_item_id: &str,
    corpus: &SourcePackageContent,
) -> Option<DiceExpression> {
    let record = equipment_converted_resolve(weapon_item_id, corpus)?;
    let base = record.base_damage_dice?;
    let eqmod_records =
        crate::rules_core::equipment_effects::eqmod_referenced_converted_records(record, corpus);
    let steps: i32 = eqmod_records.iter().map(|modifier| modifier.damage_size_steps).sum();
    if steps == 0 {
        return None;
    }
    step_single_die(base, steps)
}

/// Which of PF1's three `WIELD:` corpus categories a weapon record
/// carries — governs how much of the wielder's STR modifier applies to
/// its damage roll (CRB p.187, "Strength Bonus"): `Light` and
/// `OneHanded` weapons wielded in the primary hand get the wielder's
/// full STR modifier; a `TwoHanded` weapon gets 1.5x; any weapon in the
/// off hand gets 0.5x. Fractions always round down, even when the
/// fraction is exactly one-half or the modifier itself is negative
/// (CRB: "such fractions are always rounded down, even if the total is
/// 0 or less").
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WieldCategory {
    Light,
    OneHanded,
    TwoHanded,
}

/// Which hand slot the weapon occupies for this attack — caller-supplied
/// context (a `Light`/`OneHanded` weapon is wielded one-handed by
/// default, but the same physical weapon can be the off-hand weapon in
/// a two-weapon-fighting attack, which halves its STR contribution
/// regardless of its own `WieldCategory`). A `TwoHanded`-category weapon
/// ignores this field (see `str_damage_modifier_for`) — PF1 does not let
/// a two-handed weapon be wielded in an off hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponHandSlot {
    Primary,
    OffHand,
}

/// One resolved weapon's STR-modifier contribution to damage, with its
/// corpus provenance. This is the STR-modifier slice of the eventual
/// `DamageRoll` (`technical-design.md` §2.5) — `weapon_specialization_bonus`,
/// `critical_threat_range`, and `critical_multiplier` are later
/// work-units' fields, not fabricated here. The eventual `DamageRoll`'s
/// `damage_modifier` sums this STR contribution with weapon enhancement
/// and feat effects (later work-units); this slice reports only the STR
/// term.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRollStrModifier {
    pub weapon_item_id: String,
    pub weapon_record_key: String,
    pub wield_category: WieldCategory,
    pub hand: WeaponHandSlot,
    pub str_damage_modifier: i16,
    pub table_cell: Option<TableCellRef>,
}

/// The damage-total engine's second work-unit (SD-20 §1.6): resolves a
/// weapon selection's `item_id` against the corpus (same resolver path
/// `resolve_base_damage_dice` and `equipment_effects.rs` use), reads its
/// real `WIELD:` token, and computes the wielder's STR-modifier
/// contribution to damage per PF1's Strength Bonus rule (CRB p.187).
///
/// Returns `None` when the item does not resolve against the corpus at
/// all, or resolves but carries no `WIELD:` token (e.g. armor, or any
/// other non-weapon item) — both are honest absence, not a fabricated
/// modifier.
pub fn resolve_str_damage_modifier(
    weapon_item_id: &str,
    corpus: &SourcePackageContent,
    str_modifier: i16,
    hand: WeaponHandSlot,
) -> Option<DamageRollStrModifier> {
    str_damage_modifier_held(None, weapon_item_id, corpus, str_modifier, hand)
}

/// [`resolve_str_damage_modifier`] at the wield category `character` holds the weapon at
/// ([`held_wield_category`]); with no character, the record's own.
fn str_damage_modifier_held(
    character: Option<&CharacterInput>,
    weapon_item_id: &str,
    corpus: &SourcePackageContent,
    str_modifier: i16,
    hand: WeaponHandSlot,
) -> Option<DamageRollStrModifier> {
    let (record, table_cell) =
        equipment_id_resolve(weapon_item_id, RuleSetId::Crb, corpus)?;
    let wield_category = match character {
        Some(character) => held_wield_category(character, record, corpus)?,
        None => record.wield_category.or_else(|| base_item_record(record, corpus)?.wield_category)?,
    };
    let weapon_record_key = record.identity.clone();
    let str_damage_modifier = str_damage_modifier_for(str_modifier, wield_category, hand);

    Some(DamageRollStrModifier {
        weapon_item_id: weapon_item_id.to_string(),
        weapon_record_key,
        wield_category,
        hand,
        str_damage_modifier,
        table_cell,
    })
}

/// PF1's Strength Bonus rule (CRB p.187): full STR mod for a one-handed
/// (or light) primary-hand weapon, 1.5x for a two-handed weapon, 0.5x
/// for an off-hand weapon — fractions always round down. `div_euclid`
/// floors toward negative infinity for a positive divisor, which matches
/// the CRB's "even if the total is 0 or less" rounding rule for negative
/// STR modifiers too (e.g. `-1 * 0.5 = -0.5` rounds down to `-1`, not
/// truncates toward zero to `0`).
fn str_damage_modifier_for(str_modifier: i16, wield: WieldCategory, hand: WeaponHandSlot) -> i16 {
    match (wield, hand) {
        (WieldCategory::TwoHanded, _) => (str_modifier * 3).div_euclid(2),
        (_, WeaponHandSlot::OffHand) => str_modifier.div_euclid(2),
        (WieldCategory::Light, WeaponHandSlot::Primary)
        | (WieldCategory::OneHanded, WeaponHandSlot::Primary) => str_modifier,
    }
}

/// The steps the weapon's own wield-category chain moves it by, from its sheet-rule record (else
/// its base item's): a bonus to `weapon wieldcategory` gated on a rules variable at 1 or more. In
/// the book data that variable is the weapon's exotic-use flag (`EstocExoticUse`), which the book
/// sets from Exotic Weapon Proficiency in that weapon in a line the corpus does not hold. `None`
/// for a weapon with no such chain; a chain gated on anything else (a feat, a score) is not read.
fn exotic_wield_chain_steps(record: &CorpusEquipmentRecord) -> Option<i32> {
    use crate::rules_core::sheet_rule::{Applies, BonusTarget, Cmp, Expr, SheetValue};
    let package = crate::rules_core::corpus_loader::live_sheet_rules()?;
    let chain_of = |key: &str| {
        let id = package.find("equipment", &slug(key))?;
        package.siblings_of(id).into_iter().filter_map(|id| package.rule(id)).find_map(|rule| {
            let gated = matches!(&rule.applies, Applies::Compare { lhs: Expr::Var(_), op: Cmp::Gte, rhs: Expr::Const(1) });
            match (&rule.target, &rule.value) {
                (Some(BonusTarget::Other(target)), SheetValue::Number(Expr::Const(steps))) if gated && target == "weapon wieldcategory" => Some(*steps),
                _ => None,
            }
        })
    };
    chain_of(&record.identity).or_else(|| chain_of(record.base_item.as_deref()?))
}

/// Whether the character's Exotic Weapon Proficiency names this weapon, or the weapon its
/// proficiency names (`PROFICIENCY:WEAPON|Sword (Bastard)` on a bound blade).
fn holds_exotic_proficiency_in(character: &CharacterInput, record: &CorpusEquipmentRecord) -> bool {
    let feats = crate::rules_core::pilot_compute::effective_character_feats(character);
    let names = weapon_and_proficiency_names(record);
    crate::rules_core::feat_effects::exotic_weapon_proficiency_targets(&feats, &character.chosen.selected_choices)
        .iter()
        .any(|target| names.contains(&normalize_weapon_identity(target)))
}

/// Whether the weapon has an exotic wield chain the character does not meet: held at its record's
/// heavier category, and so (the estoc's own words) without the finesse its record allows with the pick.
pub fn exotic_wield_withheld(character: &CharacterInput, record: &CorpusEquipmentRecord) -> bool {
    exotic_wield_chain_steps(record).is_some() && !holds_exotic_proficiency_in(character, record)
}

/// [`exotic_wield_withheld`] for a weapon in hand known by its item and its CRB table key.
pub fn exotic_wield_withheld_in_hand(character: &CharacterInput, item_id: &str, table_key: Option<&str>) -> bool {
    exotic_wield_withheld(character, &held_weapon_record(item_id, table_key))
}

/// The wield category this character holds the weapon at: its record's (else its base item's),
/// moved by the record's own exotic wield chain when the character's Exotic Weapon Proficiency
/// names the weapon (an estoc, a bastard sword, a katana, a dwarven waraxe: two-handed, one-handed
/// with the pick). `None` when the record states no wield category.
pub fn held_wield_category(character: &CharacterInput, record: &CorpusEquipmentRecord, corpus: &SourcePackageContent) -> Option<WieldCategory> {
    let stated = record.wield_category.or_else(|| base_item_record(record, corpus)?.wield_category)?;
    let ladder = [WieldCategory::Light, WieldCategory::OneHanded, WieldCategory::TwoHanded];
    match exotic_wield_chain_steps(record) {
        Some(steps) if holds_exotic_proficiency_in(character, record) => {
            let at = ladder.iter().position(|wield| *wield == stated)? as i32;
            Some(ladder[(at + steps).clamp(0, 2) as usize])
        }
        _ => Some(stated),
    }
}

/// One resolved weapon's magical-enhancement contribution to attack and
/// damage. PF1's weapon-enhancement rule: a magic weapon's enhancement
/// bonus applies to **both** the attack roll and the damage roll (e.g. a
/// "+1 longsword" adds +1 to hit and +1 to damage) — confirmed via
/// `technical-design.md` §2.4's illustrative equipment-effects
/// deliverable ("Magic weapons with enhancement bonuses contribute to
/// `attack_bonus_delta`") and §2.5's `damage_modifier` doc comment ("STR
/// mod + weapon enhancement + ..."). Not every `equipmods` enhancement
/// source affects both rolls uniformly, though: a masterwork/special
/// -material record (e.g. `KEY:Material ~ Adamantine ~ Weapon`) carries a
/// narrower `TOHIT`-only `BONUS:WEAPON|...|TYPE=Enhancement` chain, while
/// a true magical "+N" record (e.g. `KEY:Special Ability ~ +1 ~ Weapon`)
/// carries the full `DAMAGE,TOHIT` chain — this engine reads that
/// distinction verbatim off
/// `equipment_effects::equipmods::WeaponEnhancementBonus::affects` rather
/// than assuming uniformity.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRollWeaponEnhancement {
    pub weapon_item_id: String,
    pub weapon_record_key: String,
    pub attack_bonus: i16,
    pub damage_bonus: i16,
    pub table_cell: Option<TableCellRef>,
}

/// The damage-total engine's third work-unit (SD-20 §1.6): weapon
/// -enhancement modifier. Composes with Epic 5's already-landed,
/// already-closed equipment-effect engine
/// (`equipment_effects::compute_equipment_effects`, per that module's own
/// doc comment "closing Epic 5") rather than re-deriving the corpus
/// `BONUS:WEAPON|...|TYPE=Enhancement` lookup independently — per this
/// cycle's brief, Epic 5's `equipment_effects::equipmods::compute_equipmods_effect`
/// is the closed, already-landed authority for that token family.
///
/// This bounded model has no explicit weapon-to-equipmod attachment link
/// — `EquipmentSelection` carries only a flat `item_id`, and
/// `compute_equipment_effects` resolves every equipped selection
/// independently (see that module's own doc comment). A loadout's
/// magical-enhancement equipmod item(s) (e.g. `Special Ability ~ +1 ~
/// Weapon`) are therefore summed across the *entire* already-computed
/// `EquipmentEffects.per_item`, matching the single-primary-weapon
/// tabletop convention this engine's fixtures use elsewhere (one weapon,
/// its enhancement equipmod(s) equipped alongside it). A loadout with
/// more than one weapon and more than one enhancement equipmod would
/// double-count; that is out of this narrow work-unit's bounded scope —
/// the same posture Epic 4's `skill_allocation.rs` module doc comment
/// documents for its own bounded class-skill set, for a future cycle to
/// widen if a real attachment model lands.
///
/// Returns `None` only when the weapon itself does not resolve against
/// the corpus at all (honest absence, matching
/// `resolve_base_damage_dice` / `resolve_str_damage_modifier`). A
/// resolvable weapon with no matching enhancement equipmod in the
/// loadout yields real `0` bonuses (an honest zero contribution — the
/// weapon is real, its enhancement value is genuinely nil), not `None`.
///
/// **`SD31-W17-INTEGRATE-001` fix (OPEN-ISSUES row 309, SD-31 wave 18):**
/// a `WeaponEnhancementBonus` whose `natural_attack_only` field is `true`
/// (the Amulet of Mighty Fists family's `WEAPONPROF=TYPE.Natural` chain,
/// `equipment_effects::equipmods`) now only contributes when
/// `weapon_item_id` itself resolves to a real natural-attack weapon
/// (`equipment_effects::is_natural_attack_weapon` — e.g. CRB's `Unarmed
/// Strike`). Wave 17 shipped this same loadout-wide sum with no such
/// check at all, so an equipped Amulet wrongly bonused every weapon in
/// the loadout, not just natural attacks; reverted at merge time and
/// re-landed correctly here. An ordinary `natural_attack_only: false`
/// bonus (a true magic "+N" weapon, a masterwork/material chain) is
/// unaffected by this check and still applies to whichever single weapon
/// this bounded model attaches it to (see this function's own doc
/// comment above on the no-attachment-model scope).
pub fn resolve_weapon_enhancement_modifier(
    weapon_item_id: &str,
    corpus: &SourcePackageContent,
    equipment_effects: &EquipmentEffects,
) -> Option<DamageRollWeaponEnhancement> {
    let (record, table_cell) =
        equipment_id_resolve(weapon_item_id, RuleSetId::Crb, corpus)?;
    let weapon_record_key = record.identity.clone();
    let weapon_is_natural_attack = is_natural_attack_weapon(record);

    let mut attack_bonus: i16 = 0;
    let mut damage_bonus: i16 = 0;
    for item in &equipment_effects.per_item {
        let Some(bonus) = &item.weapon_enhancement_bonus else {
            continue;
        };
        if bonus.natural_attack_only && !weapon_is_natural_attack {
            continue;
        }
        // A bonus the item states for one weapon (`WEAPONPROF=Longbow`) reaches that weapon only.
        if bonus.weapon_prof_scope.as_deref().is_some_and(|scope| !weapon_names(record).contains(&normalize_weapon_identity(scope))) {
            continue;
        }
        if let Some(tohit) = bonus.tohit_bonus {
            attack_bonus += tohit;
        }
        if let Some(damage) = bonus.damage_bonus {
            damage_bonus += damage;
        }
    }

    Some(DamageRollWeaponEnhancement {
        weapon_item_id: weapon_item_id.to_string(),
        weapon_record_key,
        attack_bonus,
        damage_bonus,
        table_cell,
    })
}

/// One resolved weapon's critical-threat-range, with its corpus
/// provenance. This is the critical-threat-range slice of the eventual
/// `DamageRoll` (`technical-design.md` §2.5) — `critical_multiplier` is
/// the final work-unit's field, not fabricated here. `critical_threat_range`
/// is the inclusive `(low, high)` natural-roll bounds within which the
/// weapon threatens a critical hit, e.g. `(19, 20)` for a longsword.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRollCriticalThreatRange {
    pub weapon_item_id: String,
    pub weapon_record_key: String,
    pub critical_threat_range: (u8, u8),
    pub table_cell: Option<TableCellRef>,
}

/// The damage-total engine's fifth work-unit (SD-20 §1.6):
/// critical-threat-range. Resolves a weapon selection's `item_id` against
/// the corpus (same resolver path `resolve_base_damage_dice` and
/// `resolve_str_damage_modifier` use) and reads its real `CRITRANGE:`
/// token, converting the corpus's raw threat-*width* value (the count of
/// consecutive top natural-roll numbers that threaten) into the inclusive
/// `(low, high)` bounds the eventual `DamageRoll.critical_threat_range`
/// field carries. Per PF1 (CRB p.187, "Critical Hits"): a natural 20
/// always threatens regardless of the weapon's own range, so a width of
/// `1` yields `(20, 20)`; a longsword's width of `2` yields `(19, 20)`; a
/// rapier's width of `3` yields `(18, 20)`.
///
/// Returns `None` when the item does not resolve against the corpus at
/// all, or resolves but carries no `CRITRANGE:` token (e.g. armor, or any
/// other non-weapon item) — both are honest absence, not a fabricated
/// threat range.
pub fn resolve_critical_threat_range(
    weapon_item_id: &str,
    corpus: &SourcePackageContent,
) -> Option<DamageRollCriticalThreatRange> {
    let (record, table_cell) =
        equipment_id_resolve(weapon_item_id, RuleSetId::Crb, corpus)?;
    let critical_threat_range = record
        .critical_threat_range
        .or_else(|| base_item_record(record, corpus)?.critical_threat_range)?;
    let weapon_record_key = record.identity.clone();

    Some(DamageRollCriticalThreatRange {
        weapon_item_id: weapon_item_id.to_string(),
        weapon_record_key,
        critical_threat_range,
        table_cell,
    })
}

/// The keen weapon special ability (CRB p.469): the corpus's `KEY:` of the modifier that writes
/// `BONUS:EQMWEAPON|CRITRANGEDOUBLE`.
pub const KEEN_MODIFIER: &str = "Special Ability ~ Keen ~ Weapon";

/// Whether this modifier id is keen: the id itself, or the record it resolves to.
fn is_keen(modifier: &str, corpus: &SourcePackageContent) -> bool {
    modifier == KEEN_MODIFIER
        || equipment_converted_resolve(modifier, corpus)
            .is_some_and(|record| record.identity == KEEN_MODIFIER || record.name.eq_ignore_ascii_case("keen"))
}

/// What doubles this weapon copy's threat range, if anything: Improved Critical naming it (by its
/// record's or its base item's name), or its benefit from Swashbuckler Weapon Training ("While
/// wielding such a weapon, she gains the benefit of the Improved Critical feat",
/// `BONUS:WEAPONPROF=...|CRITRANGEDOUBLE|1`), else keen on the copy (`applied_modifiers`) or on the
/// record itself (its own `EQMOD:`). PF1 allows one doubling: keen "doesn't stack with any other
/// effects that expand the threat range of a weapon (such as ... the Improved Critical feat)", so
/// one source is named and the range is doubled once. `granted_targets` is
/// [`granted_improved_critical_targets`] of `character`.
pub fn threat_range_doubled_by(
    character: &CharacterInput,
    record: &CorpusEquipmentRecord,
    applied_modifiers: &[String],
    corpus: &SourcePackageContent,
    granted_targets: &[String],
) -> Option<&'static str> {
    let names = weapon_and_proficiency_names(record);
    let feats = crate::rules_core::pilot_compute::effective_character_feats(character);
    // The feat chosen with its weapon, or granted with its targets (a worn item's, a class's).
    let reaches = |targets: &[String]| targets.iter().any(|target| names.contains(&normalize_weapon_identity(target)));
    let improved = reaches(&crate::rules_core::feat_effects::improved_critical_targets_from_choices(&feats, &character.chosen.selected_choices))
        || reaches(granted_targets);
    let keen = applied_modifiers.iter().chain(&record.eqmod_references).any(|modifier| is_keen(modifier, corpus));
    let wield = held_wield_category(character, record, corpus);
    if improved {
        Some("Improved Critical")
    } else if swashbuckler_weapon_training_reaching(character, record, applied_modifiers, wield).is_some() {
        Some("Swashbuckler Weapon Training (the benefit of Improved Critical)")
    } else if keen {
        Some("keen")
    } else {
        None
    }
}

/// The weapons a held record grants Improved Critical with (a worn item's, a class's), by the names
/// the grants write. It computes the character's chassis, so a caller reads it once per character,
/// not once per weapon.
pub fn granted_improved_critical_targets(character: &CharacterInput) -> Vec<String> {
    crate::rules_core::corpus_loader::live_sheet_rules().map_or_else(Vec::new, |package| {
        crate::rules_core::pilot_compute::granted_feats(character, package, &[])
            .into_iter()
            .filter(|grant| grant.feat == "improved_critical")
            .flat_map(|grant| grant.targets)
            .collect()
    })
}

/// Whether Swashbuckler Weapon Training gives a weapon of the CRB table (no corpus record at hand)
/// the benefit of Improved Critical: the selection's `item_id` and the table's key name it.
pub(crate) fn table_weapon_has_swashbuckler_improved_critical(
    character: &CharacterInput,
    item_id: &str,
    table_key: &str,
    applied_modifiers: &[String],
) -> bool {
    swashbuckler_weapon_training_reaching(character, &held_weapon_record(item_id, Some(table_key)), applied_modifiers, None).is_some()
}

/// A threat range doubled (CRB p.136): twice as many numbers, the high end still 20.
pub fn doubled_threat_range((low, high): (u8, u8)) -> (u8, u8) {
    let width = 21_u8.saturating_sub(low);
    (21_u8.saturating_sub(width * 2).max(1), high)
}

/// The threat range a weapon copy shows: its record's ([`resolve_critical_threat_range`]), doubled
/// once when [`threat_range_doubled_by`] names a source, and that source. `granted_targets` is
/// [`granted_improved_critical_targets`] of `character`.
pub fn weapon_critical_threat_range(
    character: &CharacterInput,
    weapon_item_id: &str,
    applied_modifiers: &[String],
    corpus: &SourcePackageContent,
    granted_targets: &[String],
) -> Option<(DamageRollCriticalThreatRange, Option<&'static str>)> {
    let mut range = resolve_critical_threat_range(weapon_item_id, corpus)?;
    let doubled_by = equipment_converted_resolve(weapon_item_id, corpus)
        .and_then(|record| threat_range_doubled_by(character, record, applied_modifiers, corpus, granted_targets));
    if doubled_by.is_some() {
        range.critical_threat_range = doubled_threat_range(range.critical_threat_range);
    }
    Some((range, doubled_by))
}

/// One resolved weapon's critical-hit damage multiplier, with its corpus
/// provenance. This is the critical-multiplier slice of the eventual
/// `DamageRoll` (`technical-design.md` §2.5) — the sixth and final Epic 6
/// work-unit. `critical_multiplier` is the factor a confirmed critical
/// hit's damage is multiplied by, e.g. `2` for a longsword, `4` for a
/// scythe.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRollCriticalMultiplier {
    pub weapon_item_id: String,
    pub weapon_record_key: String,
    pub critical_multiplier: u8,
    pub table_cell: Option<TableCellRef>,
}

/// The damage-total engine's sixth and final work-unit (SD-20 §1.6):
/// critical-multiplier. Resolves a weapon selection's `item_id` against
/// the corpus (same resolver path every prior work-unit uses) and reads
/// its real `CRITMULT:` token, parsing the corpus's `x<N>` value (e.g.
/// `x2`, `x3`, `x4`) into the numeric multiplier the eventual
/// `DamageRoll.critical_multiplier` field carries. Per PF1 (CRB p.187,
/// "Critical Hits"): on a confirmed critical hit, the weapon's damage is
/// multiplied by this factor rather than a uniform x2 across every
/// weapon — a longsword's `CRITMULT:x2` doubles damage, a scythe's
/// `CRITMULT:x4` quadruples it.
///
/// Returns `None` when the item does not resolve against the corpus at
/// all, or resolves but carries no `CRITMULT:` token (e.g. armor, or any
/// other non-weapon item) — both are honest absence, not a fabricated
/// multiplier.
pub fn resolve_critical_multiplier(
    weapon_item_id: &str,
    corpus: &SourcePackageContent,
) -> Option<DamageRollCriticalMultiplier> {
    let (record, table_cell) =
        equipment_id_resolve(weapon_item_id, RuleSetId::Crb, corpus)?;
    let critical_multiplier = record
        .critical_multiplier
        .or_else(|| base_item_record(record, corpus)?.critical_multiplier)?;
    let weapon_record_key = record.identity.clone();

    Some(DamageRollCriticalMultiplier {
        weapon_item_id: weapon_item_id.to_string(),
        weapon_record_key,
        critical_multiplier,
        table_cell,
    })
}

/// One resolved feat's constant-valued damage contribution, with its
/// corpus provenance. This is the feat-effect slice of the eventual
/// `DamageRoll` (`technical-design.md` §2.5) — `critical_threat_range`
/// and `critical_multiplier` are later work-units' fields, not
/// fabricated here. Unlike the three earlier work-units'
/// `table_cell: Option<TableCellRef>` (whose corpus resolver,
/// `equipment_id_resolve`, can find a record but no cell metadata),
/// `table_cell` here is never optional — it is constructed directly from
/// the matched `FeatTableEntry.key`, the same always-`Some` shape
/// `feat_prereqs::combat::resolve_combat_feat_effect`'s own
/// `CombatFeatEffect.table_cell: TableCellRef` (non-`Option`) already
/// uses for this identical table.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRollFeatEffect {
    pub feat_key: String,
    pub damage_bonus: i16,
    pub table_cell: TableCellRef,
}

/// The damage-total engine's fourth work-unit (SD-20 §1.6): feat-effect
/// modifier — **bounded to feats whose `BONUS:` token is a directly
/// usable constant**, per this cycle's explicit scoping (see below).
/// Reads `rules_catalog::crb::feats::feat_tables()` directly (no
/// `RulesTables` parameter, `technical-design.md` §2.0) — the same
/// direct-import pattern `feat_prereqs/combat.rs::resolve_combat_feat_effect`
/// already uses for this table. Deliberately does **not** compose with
/// Epic 3's `feat_prereqs.rs` / `FeatEffects` the way
/// `resolve_weapon_enhancement_modifier` composes with Epic 5's
/// `equipment_effects.rs`: `FeatEffects` (and every per-category effect
/// struct built from it) carries only `feat_id` / `description` /
/// `table_cell` — no numeric field at all (see the progress doc's
/// `damage:feat_effect` Open Blockers entry, resolved 2026-07-17 at
/// `3d962c2`) — so this work-unit reads the table store's own
/// `FeatTableEntry.effect` field directly instead, the same table Epic
/// 3's resolvers already read `key`/`category`/`name`/`description` from.
///
/// ## Scoping: constant-valued feats in scope; formula-based feats still
/// out of scope
///
/// `FeatTableEntry.effect`'s own doc comment explains why this can't be
/// a blanket resolution: many real `cr_feats.lst` `BONUS:` tokens are
/// PCGen formula expressions over runtime character state, not static
/// literals — e.g. Power Attack's damage bonus
/// (`BONUS:VAR|PowerAttackDamageModifier|PowerAttackDamageBase*floor(PowerAttackModifier)`)
/// depends on the wielder's base attack bonus (`BAB`). Resolving a
/// formula like that into a real number needs a full PCGen formula
/// evaluator (parsing `floor()`, variable lookups such as `BAB`, and
/// PCGen's `DEFINE:`-scoped runtime state) — a much larger undertaking
/// than this one cycle's bounded slice, and explicitly out of scope
/// here. Fabricating a plausible resolved integer for a formula-based
/// feat (e.g. hardcoding Power Attack's "+2 damage per 4 BAB" rule text)
/// was already rejected once by this exact work-unit's prior blocked
/// attempt (`cycle-2026-07-17T1738`) as counterfeit completion, and
/// stays rejected here.
///
/// **In scope today:** a feat whose `BONUS:` token qualifier list is
/// exactly `[<category>, "DAMAGE", "<integer>"]` — a bare `DAMAGE`
/// target (not a qualified/compound one like `DAMAGE-SHORTRANGE` or
/// `DAMAGE.ShieldBash`, which apply only under a condition this bounded
/// slice does not model) with a literal, directly-parseable value (not a
/// `VAR`-category token, since `VAR` defines a named formula variable
/// for other tokens to reference, not a direct roll bonus itself).
/// Verified against the real corpus (`core_rulebook/cr_feats.lst`, lines
/// 89 and 185): `KEY:Weapon Specialization` and `KEY:Greater Weapon
/// Specialization` both carry exactly `BONUS:WEAPONPROF=%LIST|DAMAGE|2`
/// (SOURCEPAGE p.137 / p.126: "You gain a +2 bonus on all damage rolls
/// you make using the selected weapon") — a genuine constant `+2`, not a
/// formula. Both resolve through this function.
///
/// **Still out of scope (formula-based; needs a future formula-evaluator
/// cycle to widen):** every feat whose `BONUS:` token category is `VAR`
/// (e.g. Power Attack, Arcane Strike, Shield Master) or whose target is
/// not the bare `DAMAGE` string (e.g. Point-Blank Shot's
/// `TOHIT-SHORTRANGE,DAMAGE-SHORTRANGE`, Double Slice's `DAMAGEMULT:0`).
/// These feats' `FeatTableEntry.effect` is real, landed data (`3d962c2`),
/// but this function honestly returns `None` for them rather than
/// resolving a wrong or fabricated number — the same "honest absence
/// over fabricated default" discipline every other resolver in this file
/// already follows.
///
/// Returns `None` when `feat_key` does not resolve to a real
/// `FeatTableEntry` in the catalog at all (matches `key` or `name`, the
/// same fallback `feat_prereqs`'s per-category resolvers use), when the
/// matched entry carries no `effect` data at all, or when none of its
/// `BONUS:` tokens are a constant-valued `DAMAGE` bonus per the scoping
/// above.
pub fn resolve_feat_damage_effect(feat_key: &str) -> Option<DamageRollFeatEffect> {
    let entry = feat_tables()
        .iter()
        .find(|entry| entry.key == feat_key || entry.name == feat_key)?;
    let effect = entry.effect?;
    let damage_bonus = effect.iter().find_map(constant_damage_bonus)?;

    Some(DamageRollFeatEffect {
        feat_key: entry.key.to_string(),
        damage_bonus,
        table_cell: TableCellRef {
            rule_set: RuleSetId::Crb,
            table: "feats".to_string(),
            row_key: entry.key.to_string(),
            column_key: String::new(),
        },
    })
}

/// A feat bonus is a directly-usable constant damage bonus, per
/// `resolve_feat_damage_effect`'s scoping doc comment, only when it is
/// untyped and unconditional, its target is the bare `DAMAGE` string, its
/// value is an integer, and its category is not the formula-variable
/// category (which defines a named variable for other tokens to reference
/// rather than a direct roll bonus — e.g. Power Attack). Anything else (a
/// qualified/compound target, a non-numeric value, a formula-variable
/// category, a wrong-length qualifier list) is a formula or a
/// non-constant-damage bonus and is honestly excluded, not coerced.
///
/// A row whose bonus is scoped to the character's chosen weapon
/// (`FeatEffectBonus.selection`) carries one fewer qualifier slot, because
/// the selection is no longer spelled inside the chain — SD-35
/// `AT-35-E6-003-SWEEP` cycle 12. Weapon Specialization and Greater Weapon
/// Specialization are that shape, and the match arms below are what keeps
/// their `+2` reaching the sheet.
fn constant_damage_bonus(bonus: &FeatEffectBonus) -> Option<i16> {
    // A typed or conditioned bonus is not a flat constant this slice can add.
    // Before SD-35 `AT-35-E6-003-SWEEP` cycle 7 the stacking label and the
    // guards were extra `qualifiers` elements, so the length check below
    // already excluded every one of them; that cycle moved them into
    // `bonus_type` and `conditions`, and this check keeps the excluded set
    // exactly what it was. It is a deliberate behaviour-preserving guard, not
    // a new rule: whether a typed damage bonus should contribute is a rules
    // question this exit cycle does not answer.
    if bonus.bonus_type.is_some() || !bonus.conditions.is_empty() {
        return None;
    }
    let qualifiers = bonus.qualifiers;

    // SD-35 `AT-35-E6-003-SWEEP` cycle 12 typed the character's own selection
    // out of the chain, which SHORTENS it by one slot on the rows that carry
    // one. Weapon Specialization and its Greater form are exactly such rows
    // (`WEAPONPROF=%LIST|DAMAGE|2` before the conversion), and they are the
    // two feats this function exists to resolve, so the arms below are what
    // preserve their `+2`. The excluded set is unchanged; each arm says why.
    let (category, target, value) = match bonus.selection {
        // The chosen weapon stood in the CATEGORY slot, which is now gone:
        // what remains is `[target, value]`, and the category is "the weapon
        // the character picked" rather than a fixed string. Never `VAR`.
        Some(EffectSelection::ChosenWeapon) => {
            if qualifiers.len() != 2 {
                return None;
            }
            (None, qualifiers[0], qualifiers[1])
        }
        // Every other selection stood in the target slot (Skill Focus, Spell
        // Focus) or in the value slot (Master Craftsman, Multitalented
        // Mastery). Neither is a constant damage bonus, and neither was one
        // before the conversion either: the first is not the bare `DAMAGE`
        // target, and the second never parsed as an integer.
        Some(_) => return None,
        None => {
            if qualifiers.len() != 3 {
                return None;
            }
            (Some(qualifiers[0]), qualifiers[1], qualifiers[2])
        }
    };
    if category == Some("VAR") || target != "DAMAGE" {
        return None;
    }
    value.parse::<i16>().ok()
}

/// One equipped weapon's full damage breakdown — the wiring project's
/// Cycle 5a aggregator (`damage:aggregate_weapons`; see
/// `~/.claude/plans/adaptive-squishing-mccarthy.md`). Composes all six of
/// this module's narrow `resolve_*` work-units for a single weapon into
/// one structured record, plus the character's feat effects (which apply
/// per-character, not per-weapon).
///
/// **Known, bounded limitation — hand slot.** `resolve_str_damage_modifier`
/// takes a `WeaponHandSlot` (`Primary` vs. `OffHand`, which changes the
/// STR-modifier fraction applied). `resolve_weapon_damage_breakdown`
/// always resolves with `WeaponHandSlot::Primary`, because
/// `EquipmentSelection` (the character-input record this aggregator loops
/// over) has no hand-slot field today — there is no chosen-input signal
/// that says "this weapon is in the off hand." A loadout with a genuine
/// two-weapon-fighting off-hand weapon will get an inflated STR modifier
/// from this aggregator until a hand-slot field is added to
/// `EquipmentSelection` (a future, separate cycle's scope — not
/// fabricated here).
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponDamageBreakdown {
    pub weapon_item_id: String,
    pub base_dice: Option<DamageRollBaseDice>,
    pub str_modifier: Option<DamageRollStrModifier>,
    pub weapon_enhancement: Option<DamageRollWeaponEnhancement>,
    pub critical_threat_range: Option<DamageRollCriticalThreatRange>,
    pub critical_multiplier: Option<DamageRollCriticalMultiplier>,
    pub feat_effects: Vec<DamageRollFeatEffect>,
    /// `false` for a carried (`SelectedInactive`) weapon, which only
    /// [`resolve_weapon_damage_breakdown_with_carried`] returns.
    pub in_hand: bool,
    /// `true` for the one Unarmed row the carried view ends with ([`unarmed_strike_row`]).
    pub unarmed: bool,
    /// `true` for an attack a class feature gives, with no copy behind it ([`granted_attack_rows`]):
    /// nothing to drop.
    pub granted: bool,
    /// The strike deals nonlethal damage: the Unarmed row of a character without Improved
    /// Unarmed Strike.
    pub nonlethal: bool,
    /// The weapon fires ammunition (its record, or the record standing in for it, is a `Projectile`).
    pub uses_ammunition: bool,
    /// Pieces of carried ammunition this weapon fires ([`ammunition_carried`]); 0 when it uses none.
    pub ammunition_carried: u32,
    /// The ammunition family the weapon's record names (`Arrow`), for the tab's "Arrow: 20 carried";
    /// `None` for a weapon that names none or uses no ammunition.
    pub ammunition_family: Option<String>,
    /// The copy this row is (its `+N` and ordinal, as the equipment-sets file keys it); `None` on the
    /// Unarmed row.
    pub copy: Option<CopyKey>,
    /// The die this copy deals instead of its record's, as its file writes it (`2d4`, SD-42
    /// `decisions.md §6`); `base_dice` holds it when it reads as dice.
    pub damage_override: Option<String>,
}

/// The corpus record every character's Unarmed row is built from (Core Rulebook
/// `Unarmed Strike`, `arms_armor/unarmed_strike.json`).
pub const UNARMED_STRIKE_ITEM_ID: &str = "item:unarmed_strike";

/// The wiring project's Cycle 5a aggregator: loops `character`'s equipped
/// items, identifies which of them are weapons, and assembles a full
/// per-weapon `WeaponDamageBreakdown` for each.
///
/// **Identification mechanism:** an equipped item is a weapon when
/// `resolve_base_damage_dice` returns `Some` for it — a `None` result IS
/// the "not a weapon" signal (e.g. armor carries no `DAMAGE:` token), the
/// same honest-absence contract every `resolve_*` function in this module
/// already documents. Non-weapon equipped items are silently skipped —
/// they never appear in the output vec at all, not represented as a
/// weapon with `None` fields.
///
/// Only items whose `active_state` is `ActiveState::EquippedActive` are
/// considered; a selected-but-inactive or absent item is not part of the
/// current loadout's damage picture.
///
/// `feat_effects` is gathered **once per character**, not once per
/// weapon: `resolve_feat_damage_effect` takes no weapon parameter because
/// a feat like Weapon Specialization applies universally to whichever
/// weapon it names (this bounded slice does not model per-weapon feat
/// targeting), so the same resolved `feat_effects` vec is attached to
/// every `WeaponDamageBreakdown` in the output.
pub fn resolve_weapon_damage_breakdown(
    character: &CharacterInput,
    corpus: &SourcePackageContent,
    equipment_effects: &EquipmentEffects,
    str_modifier: i16,
) -> Vec<WeaponDamageBreakdown> {
    weapon_rows(character, corpus, equipment_effects, str_modifier, ActiveState::EquippedActive, &CopyFactsIn { quantities: &[], sizes: &[], damage_overrides: &[], bow_ratings: &[], off_hand: &[], both_hands: &[] })
}

/// SD-41 E1.4: the in-hand rows of [`resolve_weapon_damage_breakdown`] (unchanged, first), then
/// one row per carried (`SelectedInactive`) weapon with `in_hand: false`, resolved with the same
/// arithmetic as a weapon in the main hand (a carried `+N` reaches it through its own selection's
/// `attached` bonus, since `equipment_effects` holds in-hand items only). `Absent` weapons have no row.
/// `quantities` are the pieces per copy the equipment-sets file states (E1.6, `decisions.md §30`);
/// a copy it does not name counts one bundle. `sizes` are the copies made for another size than
/// Medium (E2.12): each rolls [`weapon_damage_for_size`]'s die.
pub fn resolve_weapon_damage_breakdown_with_carried(
    character: &CharacterInput,
    corpus: &SourcePackageContent,
    equipment_effects: &EquipmentEffects,
    str_modifier: i16,
    quantities: &[(CopyKey, u32)],
    sizes: &[(CopyKey, crate::rules_core::size::SizeCategory)],
) -> Vec<WeaponDamageBreakdown> {
    resolve_weapon_damage_breakdown_with_copies(character, corpus, equipment_effects, str_modifier, quantities, sizes, &[], &[])
}

/// SD-42 E4.2 (`decisions.md §6, §24`): [`resolve_weapon_damage_breakdown_with_carried`] with
/// `damage_overrides`, the die each named copy deals instead of its record's (the equipment-sets
/// file's `damage_override`, as written). The one place the engine reads it: a copy it names rolls
/// that die whatever its record or size says; a die that does not read as dice leaves `base_dice`
/// absent and the text in `damage_override`. `bow_ratings` are the composite ratings the copies'
/// kept lines state ([`composite_bow_rating`]): the Strength a composite bow adds to its damage.
#[allow(clippy::too_many_arguments)]
pub fn resolve_weapon_damage_breakdown_with_copies(
    character: &CharacterInput,
    corpus: &SourcePackageContent,
    equipment_effects: &EquipmentEffects,
    str_modifier: i16,
    quantities: &[(CopyKey, u32)],
    sizes: &[(CopyKey, crate::rules_core::size::SizeCategory)],
    damage_overrides: &[(CopyKey, String)],
    bow_ratings: &[(CopyKey, i16)],
) -> Vec<WeaponDamageBreakdown> {
    resolve_weapon_damage_breakdown_with_hands(character, corpus, equipment_effects, str_modifier, quantities, sizes, damage_overrides, bow_ratings, &[])
}

/// The copies whose hand `set` records as the off hand, by the imported file or the player's move
/// (ruling D-42). A copy with no recorded hand, such as a second weapon bought beside the first, is
/// swung alone and takes full Strength, even when a slot assigner shows it in the off hand.
pub fn recorded_off_hand_copies(set: &crate::saved_character::equipment_sets::EquipmentSet, copies: &[CopyKey]) -> Vec<CopyKey> {
    recorded_copies_at(set, copies, crate::rules_core::body_slots::BodySlot::WieldOff)
}

/// The copies `set` records as held in both hands (an imported `EQUIPSET:Both Hands` line, or the
/// player's move to the both-hands slot).
pub fn recorded_both_hands_copies(set: &crate::saved_character::equipment_sets::EquipmentSet, copies: &[CopyKey]) -> Vec<CopyKey> {
    recorded_copies_at(set, copies, crate::rules_core::body_slots::BodySlot::WieldTwoHanded)
}

fn recorded_copies_at(set: &crate::saved_character::equipment_sets::EquipmentSet, copies: &[CopyKey], slot: crate::rules_core::body_slots::BodySlot) -> Vec<CopyKey> {
    use crate::saved_character::equipment_sets::{location_of, Location};
    let at = Location::Slot { slot };
    copies.iter().filter(|copy| location_of(set, copy) == at).cloned().collect()
}

/// [`resolve_weapon_damage_breakdown_with_copies`] with `off_hand`, the copies whose hand is recorded
/// as the off hand ([`recorded_off_hand_copies`]): each adds half Strength to its damage (CRB p.187),
/// the others full.
#[allow(clippy::too_many_arguments)]
pub fn resolve_weapon_damage_breakdown_with_hands(
    character: &CharacterInput,
    corpus: &SourcePackageContent,
    equipment_effects: &EquipmentEffects,
    str_modifier: i16,
    quantities: &[(CopyKey, u32)],
    sizes: &[(CopyKey, crate::rules_core::size::SizeCategory)],
    damage_overrides: &[(CopyKey, String)],
    bow_ratings: &[(CopyKey, i16)],
    off_hand: &[CopyKey],
) -> Vec<WeaponDamageBreakdown> {
    resolve_weapon_damage_breakdown_with_grips(character, corpus, equipment_effects, str_modifier, quantities, sizes, damage_overrides, bow_ratings, off_hand, &[])
}

/// [`resolve_weapon_damage_breakdown_with_hands`] with `both_hands`, the copies recorded as held in
/// both hands ([`recorded_both_hands_copies`]). Exotic Weapon Proficiency lets a weapon be used in
/// one hand; it does not make a two-handed grip one-handed, so such a copy keeps its record's own
/// wield category, and with it 1.5 times Strength (CRB p.187).
#[allow(clippy::too_many_arguments)]
pub fn resolve_weapon_damage_breakdown_with_grips(
    character: &CharacterInput,
    corpus: &SourcePackageContent,
    equipment_effects: &EquipmentEffects,
    str_modifier: i16,
    quantities: &[(CopyKey, u32)],
    sizes: &[(CopyKey, crate::rules_core::size::SizeCategory)],
    damage_overrides: &[(CopyKey, String)],
    bow_ratings: &[(CopyKey, i16)],
    off_hand: &[CopyKey],
    both_hands: &[CopyKey],
) -> Vec<WeaponDamageBreakdown> {
    let copies = CopyFactsIn { quantities, sizes, damage_overrides, bow_ratings, off_hand, both_hands };
    let mut rows = weapon_rows(character, corpus, equipment_effects, str_modifier, ActiveState::EquippedActive, &copies);
    rows.extend(weapon_rows(character, corpus, equipment_effects, str_modifier, ActiveState::SelectedInactive, &copies));
    rows.extend(granted_attack_rows(character, corpus, str_modifier));
    rows.extend(unarmed_strike_row(character, corpus, equipment_effects, str_modifier));
    rows
}

/// The APG `Bomb` record an alchemist's bombs are rolled from (`advanced_players_guide/equipment/bomb.json`:
/// a thrown splash weapon, `1d6`, `x2`, 20 feet).
pub const ALCHEMIST_BOMB_ITEM_ID: &str = "item:bomb";

const ALCHEMIST_CLASS_ID: &str = "class:alchemist";

/// The attacks a class feature gives the character with no weapon copy behind them, as the weapon
/// each is rolled as: an alchemist's Bomb, unless a held archetype replaces it (the Vivisectionist,
/// its record's tag `AlchemistBomb`).
pub fn granted_attack_selections(character: &CharacterInput) -> Vec<EquipmentSelection> {
    let bombs = class_level(character, ALCHEMIST_CLASS_ID) >= 1 && !archetype_replaces(character, "AlchemistBomb");
    bombs
        .then(|| EquipmentSelection {
            item_id: ALCHEMIST_BOMB_ITEM_ID.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        })
        .into_iter()
        .collect()
}

/// One row per [`granted_attack_selections`] attack, after the carried weapons: the weapon path's
/// arithmetic and census rules ([`DAMAGE_ABILITY_RULES`]: Bomb's Intelligence), with no held item's
/// `+N` (no item enchants a bomb), marked `granted`. The bomb rolls `1d6` plus `1d6` per odd level
/// past 1st (`alchemist_bomb_damage_dice`).
fn granted_attack_rows(character: &CharacterInput, corpus: &SourcePackageContent, str_modifier: i16) -> Vec<WeaponDamageBreakdown> {
    let mut granted = character.clone();
    granted.chosen.equipment_selections = granted_attack_selections(character);
    let none = CopyFactsIn { quantities: &[], sizes: &[], damage_overrides: &[], bow_ratings: &[], off_hand: &[], both_hands: &[] };
    let dice = crate::rules_core::pilot_compute::alchemist_bomb_damage_dice(class_level(character, ALCHEMIST_CLASS_ID));
    weapon_rows(&granted, corpus, &EquipmentEffects::default(), str_modifier, ActiveState::EquippedActive, &none)
        .into_iter()
        .map(|mut row| {
            if let Some(base) = row.base_dice.as_mut().filter(|_| row.weapon_item_id == ALCHEMIST_BOMB_ITEM_ID) {
                base.base_dice.count = u8::try_from(dice).unwrap_or(base.base_dice.count);
            }
            row.copy = None;
            row.granted = true;
            row
        })
        .chain(class_feature_attacks(character, str_modifier).into_iter().map(class_feature_attack_row))
        .collect()
}

/// An attack a class feature gives with no corpus weapon record to roll it as: a kineticist's blast
/// (its `KB ~ Nd6` natural attack), a dragon disciple's bite, a shifter's claws, a witch's hair. Its
/// die, attack ability and damage terms are the records' own; [`granted_attack_rows`] makes its
/// Weapons row and `pilot_compute_corpus::granted_attack_combat_rows` its attack row.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassFeatureAttack {
    /// The row's name, its record key on the Weapons row (`Kinetic Blast`).
    pub name: &'static str,
    pub dice: DiceExpression,
    /// How many of it the character makes (a shifter's two claws).
    pub attacks: u8,
    pub critical_multiplier: u8,
    /// The ability the attack roll adds (`Strength`, `Dexterity`, `Intelligence`).
    pub attack_ability: &'static str,
    /// A secondary natural attack's `-5`; `0` otherwise.
    pub attack_penalty: i16,
    /// Further named terms of the attack roll (a template's `Wing attack` `-5`, Multiattack's `+3`).
    pub attack_terms: Vec<(String, i16)>,
    /// What the damage roll adds, each named (the Strength a natural attack adds is one of them).
    pub damage: Vec<DamageRollFeatEffect>,
}

const KINETICIST_CLASS_ID: &str = "class:kineticist";
const DARK_ELEMENTALIST: &str = "horror_adventures:class_feature:kineticist_archetype_dark_elementalist";
const PSYCHOKINETICIST: &str = "horror_adventures:class_feature:kineticist_archetype_psychokineticist";
const PREHENSILE_HAIR_PICK: &str = "ultimate_magic:class_feature:witch_hex_prehensile_hair";

/// The [`ClassFeatureAttack`]s `character` holds, `str_modifier` the Strength its natural attacks add:
///
/// * **Kinetic Blast** (kineticist 1st, `KB Selector`): `KB_Tier` d6, `KB_Tier = max(1, (level+1)/2)`,
///   plus `KB_Tier` (`DAMAGE|KB_Tier`) and Constitution (`DAMAGE|CON`), no Strength (`DAMAGE|-STR`),
///   Dexterity to hit (`TOHIT|DEX-STR`). A Dark Elementalist adds Intelligence in place of
///   Constitution (Dark Studies, `INT-CON`), a Psychokineticist Wisdom (Emotional Intensity, `WIS-CON`).
///   The physical blast, as PCGen prints it; an energy blast is a use-time choice (`TEMPBONUS`).
/// * **Dragon Bite** (dragon disciple 2nd): `1d6` (`1d4` Small), Strength and half again (`STR/2`).
/// * **Shifter Claw** (shifter 1st): two claws, `1d<ShifterClawDamage>` by size and level, Strength;
///   the half Strength more (`MAX(STR/2,0)|PREVAREQ:NaturalAttacks,1`) is a sole natural attack's, and
///   the claws are two. `x3` from 17th.
/// * **Hair** (the Prehensile Hair hex): a secondary natural attack, `1d3` (`1d2` Small), Intelligence
///   to hit in place of Strength (`TOHIT|WitchHexStat-STR`), half Intelligence to damage and no
///   Strength (`DAMAGE|-STR`, `HairDamageBonus = WitchHexStat/2`).
/// * A creature's natural attacks from its held templates
///   ([`crate::rules_core::pilot_compute::held_natural_attacks`]).
pub fn class_feature_attacks(character: &CharacterInput, str_modifier: i16) -> Vec<ClassFeatureAttack> {
    use crate::rules_core::pilot_compute::{ability_modifier, apply_human_ability_bonus};
    use crate::rules_core::size::SizeCategory;
    let scores = apply_human_ability_bonus(character, &mut Vec::new());
    let small = crate::rules_core::pilot_compute::character_size(character) == Some(SizeCategory::Small);
    let entry = |book: RuleSetId, source: &str, words: String, value: i16| DamageRollFeatEffect {
        feat_key: words,
        damage_bonus: value,
        table_cell: TableCellRef { rule_set: book, table: "damage_ability_rules".to_owned(), row_key: source.to_owned(), column_key: String::new() },
    };
    let die = |count: u8, die_size: u8| DiceExpression { count, die_size };
    let strength = || entry(RuleSetId::Crb, "Strength", format!("Strength {str_modifier:+}"), str_modifier);
    let mut attacks = Vec::new();

    let kineticist = class_level(character, KINETICIST_CLASS_ID);
    if kineticist >= 1 {
        let tier = kineticist.div_ceil(2).max(1);
        let (source, book, ability, value) = if holds_archetype(character, DARK_ELEMENTALIST) {
            ("Dark Studies", RuleSetId::Ha, "Intelligence", ability_modifier(scores.intelligence))
        } else if holds_archetype(character, PSYCHOKINETICIST) {
            ("Emotional Intensity", RuleSetId::Ha, "Wisdom", ability_modifier(scores.wisdom))
        } else {
            ("KB Selector", RuleSetId::Oa, "Constitution", ability_modifier(scores.constitution))
        };
        attacks.push(ClassFeatureAttack {
            name: "Kinetic Blast",
            dice: die(tier, 6),
            attacks: 1,
            critical_multiplier: 2,
            attack_ability: "Dexterity",
            attack_penalty: 0,
            attack_terms: Vec::new(),
            damage: vec![
                entry(RuleSetId::Oa, "KB Selector", format!("Kinetic Blast: +1 per die ({:+})", tier), i16::from(tier)),
                entry(book, source, format!("{source}: {ability} {value:+}"), value),
            ],
        });
    }
    if class_level(character, "class:dragon_disciple") >= 2 {
        let half = (str_modifier / 2).max(0);
        attacks.push(ClassFeatureAttack {
            name: "Dragon Bite",
            dice: if small { die(1, 4) } else { die(1, 6) },
            attacks: 1,
            critical_multiplier: 2,
            attack_ability: "Strength",
            attack_penalty: 0,
            attack_terms: Vec::new(),
            damage: vec![strength(), entry(RuleSetId::Crb, "Dragon Bite", format!("Dragon Bite: half Strength {half:+}"), half)],
        });
    }
    let shifter = class_level(character, "class:shifter");
    if shifter >= 1 {
        // `ShifterClawDamage`: 4 Medium (3 Small), +2 at 7th (+1 Small), +2 at 11th and at 13th.
        // shortcut: Small and Medium only (every playable race); a Large shifter reads the Medium die.
        let step = |at: u8, by: u8| if shifter >= at { by } else { 0 };
        let size = if small { 3 + step(7, 1) } else { 4 + step(7, 2) } + step(11, 2) + step(13, 2);
        attacks.push(ClassFeatureAttack {
            name: "Shifter Claw",
            dice: die(1, size),
            attacks: 2,
            critical_multiplier: if shifter >= 17 { 3 } else { 2 },
            attack_ability: "Strength",
            attack_penalty: 0,
            attack_terms: Vec::new(),
            damage: vec![strength()],
        });
    }
    if character.chosen.ability_selections.iter().any(|pick| pick.record_key == PREHENSILE_HAIR_PICK) {
        let half = ability_modifier(scores.intelligence) / 2;
        attacks.push(ClassFeatureAttack {
            name: "Hair",
            dice: if small { die(1, 2) } else { die(1, 3) },
            attacks: 1,
            critical_multiplier: 2,
            attack_ability: "Intelligence",
            attack_penalty: -5,
            attack_terms: Vec::new(),
            damage: vec![entry(RuleSetId::Um, "Prehensile Hair", format!("Prehensile Hair: half Intelligence {half:+}"), half)],
        });
    }
    attacks.extend(crate::rules_core::pilot_compute::held_natural_attacks(character, str_modifier));
    attacks
}

/// The Weapons row of a [`ClassFeatureAttack`]: its die, its damage terms, `x2` or its own critical,
/// `20` to threaten, no Strength part (a natural attack names its Strength among its terms), no item's
/// `+N`, granted.
fn class_feature_attack_row(attack: ClassFeatureAttack) -> WeaponDamageBreakdown {
    let key = attack.name.to_owned();
    WeaponDamageBreakdown {
        weapon_item_id: key.clone(),
        base_dice: Some(DamageRollBaseDice { weapon_item_id: key.clone(), weapon_record_key: key.clone(), base_dice: attack.dice, table_cell: None }),
        str_modifier: None,
        weapon_enhancement: None,
        critical_threat_range: Some(DamageRollCriticalThreatRange { weapon_item_id: key.clone(), weapon_record_key: key.clone(), critical_threat_range: (20, 20), table_cell: None }),
        critical_multiplier: Some(DamageRollCriticalMultiplier { weapon_item_id: key.clone(), weapon_record_key: key, critical_multiplier: attack.critical_multiplier, table_cell: None }),
        feat_effects: attack.damage,
        in_hand: true,
        unarmed: false,
        granted: true,
        nonlethal: false,
        uses_ammunition: false,
        ammunition_carried: 0,
        ammunition_family: None,
        copy: None,
        damage_override: None,
    }
}

/// SD-41 E1.5 (`decisions.md §22`): the Unarmed row every character has, the carried view's last.
/// The record's own die, critical and `WIELD:` (`Light`, so full Strength); one size step down for a
/// Small character (`1d3` -> `1d2`); the monk's die by level and size when the character has monk
/// levels ([`monk_unarmed_strike_damage_die_for_size`], the table the Core Rulebook and Unchained
/// Monk paths both read). Only natural-attack enhancements reach it (an Amulet of Mighty Fists), never
/// a held weapon's `+N`. Nonlethal unless the character holds Improved Unarmed Strike.
/// `None` only when the corpus lacks the record.
fn unarmed_strike_row(
    character: &CharacterInput,
    corpus: &SourcePackageContent,
    equipment_effects: &EquipmentEffects,
    str_modifier: i16,
) -> Option<WeaponDamageBreakdown> {
    use crate::rules_core::pilot_compute::{holds_improved_unarmed_strike, monk_unarmed_strike_damage_die_for_size, unarmed_strike_monk_level};
    use crate::rules_core::size::SizeCategory;
    let mut base_dice = resolve_base_damage_dice(UNARMED_STRIKE_ITEM_ID, corpus)?;
    let size = crate::rules_core::pilot_compute::character_size(character);
    let monk_level = unarmed_strike_monk_level(character);
    // shortcut: only the Small and Medium columns are modelled (every playable race); another size has no die.
    let die = match (monk_level, size) {
        (1.., Some(size)) => monk_unarmed_strike_damage_die_for_size(monk_level, size)
            .map(|(face, count, _)| DiceExpression { count: count as u8, die_size: face as u8 }),
        (0, Some(SizeCategory::Medium)) => Some(base_dice.base_dice),
        (0, Some(SizeCategory::Small)) => step_single_die(base_dice.base_dice, -1),
        _ => None,
    };
    let weapon_enhancement = resolve_weapon_enhancement_modifier(UNARMED_STRIKE_ITEM_ID, corpus, equipment_effects).map(|mut part| {
        let natural = || equipment_effects.per_item.iter().filter_map(|item| item.weapon_enhancement_bonus.as_ref()).filter(|bonus| bonus.natural_attack_only);
        part.attack_bonus = natural().filter_map(|bonus| bonus.tohit_bonus).sum();
        part.damage_bonus = natural().filter_map(|bonus| bonus.damage_bonus).sum();
        part
    });
    Some(WeaponDamageBreakdown {
        weapon_item_id: UNARMED_STRIKE_ITEM_ID.to_owned(),
        base_dice: die.map(|die| {
            base_dice.base_dice = die;
            base_dice
        }),
        str_modifier: resolve_str_damage_modifier(UNARMED_STRIKE_ITEM_ID, corpus, str_modifier, WeaponHandSlot::Primary),
        weapon_enhancement,
        critical_threat_range: resolve_critical_threat_range(UNARMED_STRIKE_ITEM_ID, corpus),
        critical_multiplier: resolve_critical_multiplier(UNARMED_STRIKE_ITEM_ID, corpus),
        feat_effects: character.chosen.selected_feats.iter().filter_map(|feat| resolve_feat_damage_effect(feat)).collect(),
        in_hand: true,
        unarmed: true,
        granted: false,
        nonlethal: !holds_improved_unarmed_strike(character),
        uses_ammunition: false,
        ammunition_carried: 0,
        ammunition_family: None,
        copy: None,
        damage_override: None,
    })
}

/// SD-41 E1.6 (`decisions.md §23, §30`): the pieces of ammunition `character` carries for a weapon
/// of `family` (`None`: any ammunition fits): over the `EquippedActive` and `SelectedInactive`
/// copies whose record (or its stand-in) is ammunition of that family, each copy's quantity from
/// `quantities`, else its record's `base_quantity()` (one bundle).
pub fn ammunition_carried(
    character: &CharacterInput,
    corpus: &SourcePackageContent,
    family: Option<&str>,
    quantities: &[(CopyKey, u32)],
) -> u32 {
    let selections = &character.chosen.equipment_selections;
    let keys = copy_keys(selections.iter().map(|selection| (selection.item_id.as_str(), copy_bonus(selection))));
    selections
        .iter()
        .zip(keys)
        .filter(|(selection, _)| selection.active_state != ActiveState::Absent)
        .filter_map(|(selection, key)| {
            let record = equipment_converted_resolve(&selection.item_id, corpus)?;
            let ammunition = Some(record).filter(|r| r.is_ammunition()).or_else(|| stand_in_record(record, corpus))?;
            ammunition.is_ammunition_for(family).then(|| {
                quantities.iter().find(|(copy, _)| *copy == key).map_or_else(
                    || record.base_quantity.or(ammunition.base_quantity).unwrap_or(1),
                    |(_, pieces)| *pieces,
                )
            })
        })
        .sum()
}

/// A copy's `+N`, as the equipment-sets file keys it: the highest `Special Ability ~ +N ~ …` it holds.
fn copy_bonus(selection: &EquipmentSelection) -> u8 {
    use crate::rules_core::body_slots::Enhanceable;
    (1..=10u8)
        .filter(|n| {
            [Enhanceable::Armor, Enhanceable::Shield, Enhanceable::Weapon]
                .iter()
                .any(|kind| selection.applied_modifiers.contains(&kind.modifier_key(*n)))
        })
        .max()
        .unwrap_or(0)
}

/// What holds a [`DamageAbilityRule`]: a feat the character took, a property on the weapon copy,
/// a Class Features pick, or a class feature an archetype grants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageAbilityHolder {
    Feat(&'static str),
    /// The weapon special ability's key, as a copy's `applied_modifiers` holds it.
    WeaponProperty(&'static str),
    /// A Class Features pick (`ability_selections`) of this converted record; its target names the weapon.
    ClassFeaturePick(&'static str),
    /// The feature a held archetype (its converted record id, `archetype_record`) grants from `from_level`
    /// of `class_id`.
    ArchetypeFeature { archetype: &'static str, class_id: &'static str, from_level: u8 },
    /// The feature `class_id` grants from `from_level`, unless a held archetype replaces it (its
    /// record's tag `replaced_by`, as `SwashbucklerFinesse`).
    ClassFeature { class_id: &'static str, from_level: u8, replaced_by: Option<&'static str> },
    /// The copy's own composite rating (`EQMOD BOWSTR|n`, [`composite_bow_rating`]): every bow holds
    /// the rule, and [`DamageAbilityTerm::StrengthUpToRating`] adds nothing to a copy that states none.
    CopyBowRating,
}

/// Which weapons a [`DamageAbilityRule`] reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageAbilityWeapon {
    /// The weapon the feat chose (`feat_effects::chosen_feat_targets`).
    ChosenByFeat,
    Named(&'static str),
    /// The weapon carrying the property.
    Carrying,
    /// The weapon the [`DamageAbilityHolder::ClassFeaturePick`] names.
    ChosenByPick,
    /// A firearm of this wield TYPE word (`OneHanded`: the token's `TYPE.OneHandedFireArm`).
    Firearm(&'static str),
    /// A light or one-handed piercing melee weapon, or one a rule makes count as one (Slashing Grace).
    PiercingMelee,
    /// A weapon whose record carries this TYPE word (`Bow`, `Weapon Group Monk`).
    Typed(&'static str),
}

/// What a [`DamageAbilityRule`] does to the weapon's damage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageAbilityTerm {
    /// Dexterity in place of Strength, when the higher (the texts say "can"/"may").
    DexterityForStrength,
    /// Dexterity added (`DAMAGE|DEX`); `rising` adds 1 per four class levels past the holder's
    /// `from_level` (`DEX+max(0,(GunslingerLvl-5)/4)`).
    DexterityAdded { rising: bool },
    /// Strength added to a weapon that adds none of its own (a bow): the wielder's whole modifier
    /// (`DAMAGE|STR`, adaptive), or up to the copy's rating (`MIN(%CHOICE,STR)`, composite), a
    /// penalty in full either way. One Strength entry however many rules reach the bow.
    StrengthAdded { up_to_rating: bool },
    /// Intelligence added (`AlchemistBombDamageBonus`, `DAMAGE|INT`): one entry however many rules
    /// reach the weapon (Throw Anything's is "already included in the bomb class feature").
    IntelligenceAdded,
}

/// The composite rating a copy's kept lines state (`EQMOD BOWSTR|+2`, or the catalog key
/// `Special Quality ~ Composite Bow Strength Rating|2`, as the PCGen import writes them), `None` when
/// no line states one.
pub fn composite_bow_rating(properties: &[String]) -> Option<i16> {
    properties.iter().find_map(|line| {
        let (key, rating) = line.strip_prefix("EQMOD ")?.split_once('|')?;
        matches!(key.trim(), "BOWSTR" | "Special Quality ~ Composite Bow Strength Rating").then_some(())?;
        rating.trim().trim_start_matches('+').parse().ok()
    })
}

/// The composite rating's attack half (`BONUS:WEAPON|TOHIT|-2|PREVARGT:%CHOICE,STR`, CRB p.147): a
/// bow rated over its wielder's Strength modifier is -2 to hit, with the words its attack row names.
/// `None` at or over the rating, or for a copy that states none.
pub fn composite_bow_attack_penalty(rating: Option<i16>, strength: i16) -> Option<(i16, String)> {
    let rating = rating.filter(|rating| *rating > strength)?;
    Some((-2, format!("-2 Composite Bow Strength Rating: Strength {strength:+} under the bow's rating {rating:+}")))
}

/// One rule of the census of what changes the ability a weapon adds to its damage
/// (`scripts/damage_ability_census.py`; each of its rows names the rule that applies it, or why none
/// does). Every rule here lets the character add Dexterity in place of Strength: the tokens read
/// `max(STR,DEX)-STR` (Fencing Grace, Starry Grace, agile) or `DEX` and `-STR` (Slashing Grace), and the
/// texts say "can" (Slashing Grace, Dervish Dance), so the higher of the two stands, never a lower.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamageAbilityRule {
    pub source: &'static str,
    pub book: RuleSetId,
    pub holder: DamageAbilityHolder,
    pub weapon: DamageAbilityWeapon,
    /// Only while the weapon is wielded in one hand: not a weapon whose `WIELD:` is `TwoHanded`.
    pub one_handed: bool,
    /// The rule also makes the weapon a one-handed piercing melee weapon, for the class features
    /// that ask for one (Swashbuckler Weapon Training).
    pub counts_as_piercing: bool,
    pub term: DamageAbilityTerm,
}

pub const DAMAGE_ABILITY_RULES: &[DamageAbilityRule] = &[
    DamageAbilityRule {
        source: "Slashing Grace",
        book: RuleSetId::Acg,
        holder: DamageAbilityHolder::Feat("Slashing Grace"),
        weapon: DamageAbilityWeapon::ChosenByFeat,
        one_handed: true,
        counts_as_piercing: true,
        term: DamageAbilityTerm::DexterityForStrength,
    },
    DamageAbilityRule {
        source: "Fencing Grace",
        book: RuleSetId::Ui,
        holder: DamageAbilityHolder::Feat("Fencing Grace"),
        weapon: DamageAbilityWeapon::Named("Rapier"),
        one_handed: true,
        counts_as_piercing: false,
        term: DamageAbilityTerm::DexterityForStrength,
    },
    DamageAbilityRule {
        source: "Starry Grace",
        book: RuleSetId::Ui,
        holder: DamageAbilityHolder::Feat("Starry Grace"),
        weapon: DamageAbilityWeapon::Named("Starknife"),
        one_handed: true,
        counts_as_piercing: false,
        term: DamageAbilityTerm::DexterityForStrength,
    },
    DamageAbilityRule {
        source: "Dervish Dance",
        book: RuleSetId::Iswg,
        holder: DamageAbilityHolder::Feat("Dervish Dance"),
        weapon: DamageAbilityWeapon::Named("Scimitar"),
        one_handed: true,
        counts_as_piercing: true,
        term: DamageAbilityTerm::DexterityForStrength,
    },
    DamageAbilityRule {
        source: "Agile",
        book: RuleSetId::Upsi,
        holder: DamageAbilityHolder::WeaponProperty("Special Ability ~ Agile ~ Melee"),
        weapon: DamageAbilityWeapon::Carrying,
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::DexterityForStrength,
    },
    DamageAbilityRule {
        source: "Gun Training",
        book: RuleSetId::Uc,
        holder: DamageAbilityHolder::ClassFeaturePick("ultimate_combat:class_feature:gunslinger_gun_training_choice"),
        weapon: DamageAbilityWeapon::ChosenByPick,
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::DexterityAdded { rising: false },
    },
    DamageAbilityRule {
        source: "Pistol Training",
        book: RuleSetId::Uc,
        holder: DamageAbilityHolder::ArchetypeFeature {
            archetype: "ultimate_combat:class_feature:gunslinger_archetype_pistolero",
            class_id: "class:gunslinger",
            from_level: 5,
        },
        weapon: DamageAbilityWeapon::Firearm("OneHanded"),
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::DexterityAdded { rising: true },
    },
    DamageAbilityRule {
        source: "Musket Training",
        book: RuleSetId::Uc,
        holder: DamageAbilityHolder::ArchetypeFeature {
            archetype: "ultimate_combat:class_feature:gunslinger_archetype_musket_master",
            class_id: "class:gunslinger",
            from_level: 5,
        },
        weapon: DamageAbilityWeapon::Firearm("TwoHanded"),
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::DexterityAdded { rising: true },
    },
    DamageAbilityRule {
        source: "Crossbow Training",
        book: RuleSetId::Acg,
        holder: DamageAbilityHolder::ClassFeaturePick("advanced_class_guide:class_feature:crossbow_training_selection"),
        weapon: DamageAbilityWeapon::ChosenByPick,
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::DexterityAdded { rising: false },
    },
    DamageAbilityRule {
        source: "Finesse Training",
        book: RuleSetId::Pu,
        holder: DamageAbilityHolder::ClassFeaturePick("pathfinder_unchained:class_feature:unchained_rogue_finesse_training_choice"),
        weapon: DamageAbilityWeapon::ChosenByPick,
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::DexterityForStrength,
    },
    // Before the composite rating: an adaptive bow is rated at its wielder's Strength.
    DamageAbilityRule {
        source: "Adaptive",
        book: RuleSetId::Ue,
        holder: DamageAbilityHolder::WeaponProperty("Special Ability ~ Adaptive ~ Ranged"),
        weapon: DamageAbilityWeapon::Carrying,
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::StrengthAdded { up_to_rating: false },
    },
    DamageAbilityRule {
        source: "Composite Bow Strength Rating",
        book: RuleSetId::Crb,
        holder: DamageAbilityHolder::CopyBowRating,
        weapon: DamageAbilityWeapon::Typed("Bow"),
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::StrengthAdded { up_to_rating: true },
    },
    // Before Throw Anything: the bomb's own Intelligence names it.
    DamageAbilityRule {
        source: "Bomb",
        book: RuleSetId::Apg,
        holder: DamageAbilityHolder::ClassFeature { class_id: ALCHEMIST_CLASS_ID, from_level: 1, replaced_by: Some("AlchemistBomb") },
        weapon: DamageAbilityWeapon::Named("Bomb"),
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::IntelligenceAdded,
    },
    DamageAbilityRule {
        source: "Throw Anything",
        book: RuleSetId::Apg,
        holder: DamageAbilityHolder::ClassFeature { class_id: ALCHEMIST_CLASS_ID, from_level: 1, replaced_by: Some("AlchemistThrowAnything") },
        weapon: DamageAbilityWeapon::Typed("Splash"),
        one_handed: false,
        counts_as_piercing: false,
        term: DamageAbilityTerm::IntelligenceAdded,
    },
];

/// The class the Swashbuckler Weapon Training term reads its level from.
const SWASHBUCKLER_CLASS_ID: &str = "class:swashbuckler";

/// [`weapon_names`] and the weapon its proficiency names (normalized), so a rule naming the longbow
/// reaches the composite longbow (`PROFICIENCY:WEAPON|Longbow`).
fn weapon_and_proficiency_names(record: &CorpusEquipmentRecord) -> Vec<String> {
    use crate::rules_core::pilot_compute::equipped_weapon_stat_block;
    let mut names = weapon_names(record);
    names.extend(
        [Some(record.identity.as_str()), record.base_item.as_deref()]
            .into_iter()
            .flatten()
            .filter_map(|name| equipped_weapon_stat_block(name)?.proficiency_name)
            .map(normalize_weapon_identity),
    );
    names
}

/// The weapon's names a rule may name it by (normalized): its record's, and its base item's.
fn weapon_names(record: &CorpusEquipmentRecord) -> Vec<String> {
    std::iter::once(record.identity.as_str()).chain(record.base_item.as_deref()).map(normalize_weapon_identity).collect()
}

/// The PCGen `TYPE:` words of the weapon's record, else of its base item.
fn weapon_type_tags(record: &CorpusEquipmentRecord) -> Vec<String> {
    let Ok(types) = crate::rules_core::equipment_types::equipment_types() else { return Vec::new() };
    std::iter::once(record.identity.as_str())
        .chain(record.base_item.as_deref())
        .find_map(|name| types.get(name.strip_prefix("item:").unwrap_or(name)))
        .cloned()
        .unwrap_or_default()
}

/// The census rules ([`DAMAGE_ABILITY_RULES`]) that reach this weapon copy for this character.
fn damage_ability_rules_reaching(
    character: &CharacterInput,
    record: &CorpusEquipmentRecord,
    applied_modifiers: &[String],
    wield: Option<WieldCategory>,
) -> Vec<&'static DamageAbilityRule> {
    DAMAGE_ABILITY_RULES
        .iter()
        .filter(|rule| !(rule.one_handed && wield == Some(WieldCategory::TwoHanded)))
        .filter(|rule| ability_rule_reaches(character, (rule.source, rule.holder, rule.weapon), record, applied_modifiers, wield))
        .collect()
}

/// Whether the character holds a census rule's `holder` and its `weapon` names this weapon copy.
fn ability_rule_reaches(
    character: &CharacterInput,
    (source, holder, weapon): (&str, DamageAbilityHolder, DamageAbilityWeapon),
    record: &CorpusEquipmentRecord,
    applied_modifiers: &[String],
    wield: Option<WieldCategory>,
) -> bool {
    let names = weapon_names(record);
    let tags = weapon_type_tags(record);
    let picks = |key: &'static str| character.chosen.ability_selections.iter().filter(move |pick| pick.record_key == key);
    let held = match holder {
        DamageAbilityHolder::Feat(feat) => crate::rules_core::feat_identity::holds(&character.chosen.selected_feats, feat),
        DamageAbilityHolder::WeaponProperty(key) => applied_modifiers.iter().any(|held| held == key),
        DamageAbilityHolder::ClassFeaturePick(key) => picks(key).next().is_some(),
        DamageAbilityHolder::ArchetypeFeature { archetype, class_id, from_level } => {
            class_level(character, class_id) >= from_level && holds_archetype(character, archetype)
        }
        DamageAbilityHolder::ClassFeature { class_id, from_level, replaced_by } => {
            class_level(character, class_id) >= from_level && !replaced_by.is_some_and(|tag| archetype_replaces(character, tag))
        }
        DamageAbilityHolder::CopyBowRating => true,
    };
    held && match weapon {
        DamageAbilityWeapon::Carrying => true,
        DamageAbilityWeapon::Named(weapon) => names.contains(&normalize_weapon_identity(weapon)),
        DamageAbilityWeapon::ChosenByFeat => crate::rules_core::feat_effects::chosen_feat_targets(&character.chosen.selected_feats, &character.chosen.selected_choices)
            .iter()
            .filter(|held| crate::rules_core::feat_identity::same(source, &held.feat_id))
            .flat_map(|held| &held.targets)
            .any(|target| names.contains(&normalize_weapon_identity(target))),
        DamageAbilityWeapon::ChosenByPick => match holder {
            DamageAbilityHolder::ClassFeaturePick(key) => {
                picks(key).filter_map(|pick| pick.target.as_deref()).any(|target| names.contains(&normalize_weapon_identity(target)))
            }
            _ => false,
        },
        DamageAbilityWeapon::Firearm(wield_word) => tags.iter().any(|tag| tag == "Firearm") && tags.iter().any(|tag| tag == wield_word),
        DamageAbilityWeapon::PiercingMelee => piercing_melee(character, record, applied_modifiers, wield),
        DamageAbilityWeapon::Typed(word) => tags.iter().any(|tag| tag == word),
    }
}

/// A light or one-handed piercing melee weapon, or one a [`DAMAGE_ABILITY_RULES`] rule makes count
/// as one (Slashing Grace, Dervish Dance): what Swashbuckler Finesse and Weapon Training ask for.
fn piercing_melee(character: &CharacterInput, record: &CorpusEquipmentRecord, applied_modifiers: &[String], wield: Option<WieldCategory>) -> bool {
    let tags = weapon_type_tags(record);
    // With no wield category, the record's TYPE words (`Light`, `OneHanded`) say it.
    let light_or_one_handed = match wield {
        Some(wield) => matches!(wield, WieldCategory::Light | WieldCategory::OneHanded),
        // An exotic wield chain the character does not meet holds it at its heavier category.
        None => tags.iter().any(|tag| tag == "Light" || tag == "OneHanded") && !exotic_wield_withheld(character, record),
    };
    let one_handed_piercing_melee =
        light_or_one_handed && tags.iter().any(|tag| tag == "Melee") && tags.iter().any(|tag| tag == "Piercing");
    one_handed_piercing_melee
        || damage_ability_rules_reaching(character, record, applied_modifiers, wield).iter().any(|rule| rule.counts_as_piercing)
}

/// The ability an [`AttackAbilityRule`] puts on the attack roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackAbility {
    Strength,
    Dexterity,
    Wisdom,
}

/// One rule of the census (`scripts/damage_ability_census.py`) that changes the ability a weapon
/// adds to its attack roll. Each lets the character use `ability` in place of the one that governs
/// (Strength in melee, Dexterity at range) when it is the higher: the tokens read
/// `max(STR,DEX)-STR` (the finesse features), `max(0,STR-DEX)` (Furious Huntress), and the texts
/// say "may" (Zen Archery, Insightful Strike's Replace All with Wisdom, Dervish Dance).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackAbilityRule {
    pub source: &'static str,
    pub book: RuleSetId,
    pub holder: DamageAbilityHolder,
    pub weapon: DamageAbilityWeapon,
    pub ability: AttackAbility,
}

pub const ATTACK_ABILITY_RULES: &[AttackAbilityRule] = &[
    AttackAbilityRule {
        source: "Swashbuckler Finesse",
        book: RuleSetId::Acg,
        holder: DamageAbilityHolder::ClassFeature { class_id: SWASHBUCKLER_CLASS_ID, from_level: 1, replaced_by: Some("SwashbucklerFinesse") },
        weapon: DamageAbilityWeapon::PiercingMelee,
        ability: AttackAbility::Dexterity,
    },
    AttackAbilityRule {
        source: "Champion's Finesse",
        book: RuleSetId::Acg,
        holder: DamageAbilityHolder::ArchetypeFeature {
            archetype: "advanced_class_guide:class_feature:cavalier_archetype_daring_champion",
            class_id: "class:cavalier",
            from_level: 1,
        },
        weapon: DamageAbilityWeapon::PiercingMelee,
        ability: AttackAbility::Dexterity,
    },
    AttackAbilityRule {
        source: "Inspired Finesse",
        book: RuleSetId::Acg,
        holder: DamageAbilityHolder::ArchetypeFeature {
            archetype: "advanced_class_guide:class_feature:swashbuckler_archetype_inspired_blade",
            class_id: SWASHBUCKLER_CLASS_ID,
            from_level: 1,
        },
        weapon: DamageAbilityWeapon::Named("Rapier"),
        ability: AttackAbility::Dexterity,
    },
    AttackAbilityRule {
        source: "Musketeer Instruction",
        book: RuleSetId::Acg,
        holder: DamageAbilityHolder::ArchetypeFeature {
            archetype: "advanced_class_guide:class_feature:swashbuckler_archetype_musketeer",
            class_id: SWASHBUCKLER_CLASS_ID,
            from_level: 1,
        },
        weapon: DamageAbilityWeapon::Named("Rapier"),
        ability: AttackAbility::Dexterity,
    },
    AttackAbilityRule {
        source: "Two-Weapon Finesse",
        book: RuleSetId::Acg,
        holder: DamageAbilityHolder::ArchetypeFeature {
            archetype: "advanced_class_guide:class_feature:swashbuckler_archetype_picaroon",
            class_id: SWASHBUCKLER_CLASS_ID,
            from_level: 1,
        },
        weapon: DamageAbilityWeapon::PiercingMelee,
        ability: AttackAbility::Dexterity,
    },
    AttackAbilityRule {
        source: "Classically Trained",
        book: RuleSetId::AdventurersGuide,
        holder: DamageAbilityHolder::ClassFeature { class_id: "class:codex_named_unit_class_adventurers_guide_ag_classes_lst_474", from_level: 1, replaced_by: None },
        weapon: DamageAbilityWeapon::Named("Longsword"),
        ability: AttackAbility::Dexterity,
    },
    AttackAbilityRule {
        source: "Sabre Fighting",
        book: RuleSetId::AdventurersGuide,
        holder: DamageAbilityHolder::ClassFeature { class_id: "class:codex_named_unit_class_adventurers_guide_ag_classes_lst_325", from_level: 1, replaced_by: None },
        weapon: DamageAbilityWeapon::Named("Sawtooth Sabre"),
        ability: AttackAbility::Dexterity,
    },
    AttackAbilityRule {
        source: "Zen Archery",
        book: RuleSetId::Apg,
        holder: DamageAbilityHolder::ArchetypeFeature {
            archetype: "advanced_players_guide:class_feature:monk_archetype_zen_archer",
            class_id: "class:monk",
            from_level: 3,
        },
        weapon: DamageAbilityWeapon::Typed("Bow"),
        ability: AttackAbility::Wisdom,
    },
    AttackAbilityRule {
        source: "Furious Huntress",
        book: RuleSetId::AdventurersGuide,
        holder: DamageAbilityHolder::ClassFeaturePick("adventurers_guide:class_feature:sanguine_angel_discipline_furious_huntress"),
        weapon: DamageAbilityWeapon::Typed("Bow"),
        ability: AttackAbility::Strength,
    },
    AttackAbilityRule {
        source: "Replace All with Wisdom",
        book: RuleSetId::Uc,
        holder: DamageAbilityHolder::ClassFeaturePick("ultimate_combat:class_feature:replace_all_with_wisdom"),
        weapon: DamageAbilityWeapon::Typed("Weapon Group Monk"),
        ability: AttackAbility::Wisdom,
    },
    AttackAbilityRule {
        source: "Dervish Dance",
        book: RuleSetId::Iswg,
        holder: DamageAbilityHolder::Feat("Dervish Dance"),
        weapon: DamageAbilityWeapon::Named("Scimitar"),
        ability: AttackAbility::Dexterity,
    },
    // `TOHIT.MindBlade|((max(STR,DEX)-STR)+SHIELDACCHECK)|TYPE=NotRanged`: a mind blade's melee attack.
    AttackAbilityRule {
        source: "Mind Blade Finesse",
        book: RuleSetId::Upsi,
        holder: DamageAbilityHolder::ClassFeaturePick("ultimate_psionics:class_feature:blade_skill_mind_blade_finesse"),
        weapon: DamageAbilityWeapon::Typed("MindBlade"),
        ability: AttackAbility::Dexterity,
    },
    // `TOHIT.MELEE|(WIS-STR)*PsionicFocusActive`: no input records the focus, so the row prints the
    // rule of a focused soulknife and says so.
    AttackAbilityRule {
        source: "Focused Offense (while psionically focused)",
        book: RuleSetId::Upsi,
        holder: DamageAbilityHolder::ClassFeaturePick("ultimate_psionics:class_feature:blade_skill_focused_offense"),
        weapon: DamageAbilityWeapon::Typed("Melee"),
        ability: AttackAbility::Wisdom,
    },
];

/// The record a weapon in hand is read by: its item's name, and the CRB table's weapon it is when
/// the table holds it (the name the rules and the TYPE words are found by).
fn held_weapon_record(item_id: &str, table_key: Option<&str>) -> CorpusEquipmentRecord {
    CorpusEquipmentRecord {
        identity: item_id.strip_prefix("item:").unwrap_or(item_id).to_owned(),
        base_item: table_key.map(str::to_owned),
        ..CorpusEquipmentRecord::default()
    }
}

/// The census attack rule ([`ATTACK_ABILITY_RULES`]) that reaches this weapon and puts a higher
/// ability than `governing` (the modifier Strength, Weapon Finesse or range already gave it) on its
/// attack roll: that modifier, and the words its attack row prints. `None` when no rule reaches it
/// or none beats `governing`.
pub fn attack_ability_rule(
    character: &CharacterInput,
    item_id: &str,
    table_key: Option<&str>,
    modifiers: &crate::rules_core::pilot_compute::AbilityModifiers,
    governing: i16,
) -> Option<(i16, String)> {
    let record = held_weapon_record(item_id, table_key);
    ATTACK_ABILITY_RULES
        .iter()
        .filter(|rule| ability_rule_reaches(character, (rule.source, rule.holder, rule.weapon), &record, &[], None))
        .map(|rule| {
            let (word, value) = match rule.ability {
                AttackAbility::Strength => ("Strength", modifiers.strength),
                AttackAbility::Dexterity => ("Dexterity", modifiers.dexterity),
                AttackAbility::Wisdom => ("Wisdom", modifiers.wisdom),
            };
            (value, format!("{}: {word} ({value:+}) in place of the governing ability ({governing:+}) on its attack rolls", rule.source))
        })
        .filter(|(value, _)| *value > governing)
        .max_by_key(|(value, _)| *value)
}

/// Throw Anything's attack half (CRB feat: "a +1 circumstance bonus on attack rolls made with thrown
/// splash weapons", `BONUS:WEAPONPROF=TYPE.Splash|TOHIT|1`): 1 for a splash weapon when the character
/// holds the feat or the alchemist's 1st-level grant of it (the holder of the damage half), else 0.
pub fn throw_anything_attack(character: &CharacterInput, record: &CorpusEquipmentRecord) -> i16 {
    let reaches = |holder| ability_rule_reaches(character, ("Throw Anything", holder, DamageAbilityWeapon::Typed("Splash")), record, &[], None);
    let granted = DAMAGE_ABILITY_RULES.iter().any(|rule| rule.source == "Throw Anything" && reaches(rule.holder));
    i16::from(granted || reaches(DamageAbilityHolder::Feat("Throw Anything")))
}

/// Power Attack's step while the character takes it (CRB feat: "a -1 penalty on all melee attack
/// rolls ... to gain a +2 bonus on all melee damage rolls ... When your base attack bonus reaches +4,
/// and every 4 points thereafter, the penalty increases by -1 and the bonus to damage increases by
/// +2"): `1 + BAB / 4` when the character holds the feat and its toggle row (`power_attack`) is on
/// (`EquippedActive`); `None` otherwise. The step is the attack penalty; [`power_attack_damage`] the damage.
pub fn power_attack_step(character: &CharacterInput, base_attack_bonus: i16) -> Option<i16> {
    use crate::rules_core::pilot_compute::{effective_character_feats, POWER_ATTACK_ITEM_ID};
    let on = character.chosen.equipment_selections.iter().any(|selection| selection.item_id == POWER_ATTACK_ITEM_ID && selection.active_state == ActiveState::EquippedActive);
    (on && crate::rules_core::feat_identity::holds(&effective_character_feats(character), "Power Attack")).then(|| 1 + base_attack_bonus.max(0) / 4)
}

/// The `feat_key` of Power Attack's damage effect on a melee weapon line ([`power_attack_damage`]).
pub const POWER_ATTACK_EFFECT: &str = "Power Attack";

/// Power Attack's damage bonus at `step` (CRB feat: +2 a step; "increased by half (+50%)" with a
/// two-handed weapon; "halved" with an off-hand weapon).
pub fn power_attack_damage(step: i16, wield: WieldCategory, hand: WeaponHandSlot) -> i16 {
    match (wield, hand) {
        (WieldCategory::TwoHanded, _) => step * 3,
        (_, WeaponHandSlot::OffHand) => step,
        _ => step * 2,
    }
}

/// The words a weapon line's attack detail prints for Power Attack at `step`; empty with none.
pub fn power_attack_attack_term(step: Option<i16>) -> String {
    step.map_or_else(String::new, |step| format!(" + Power Attack ({:+})", -step))
}

/// Swashbuckler Weapon Training's attack half (`(level - 1) / 4` on attack rolls with the weapons
/// it reaches, the damage half's weapons): 0 when it does not reach this weapon.
pub fn swashbuckler_weapon_training_attack(character: &CharacterInput, item_id: &str, table_key: Option<&str>, applied_modifiers: &[String]) -> i16 {
    swashbuckler_weapon_training_reaching(character, &held_weapon_record(item_id, table_key), applied_modifiers, None).unwrap_or(0)
}

/// Whether a held archetype replaces the class feature its record tags `tag` (`SwashbucklerFinesse`).
fn archetype_replaces(character: &CharacterInput, tag: &str) -> bool {
    use crate::rules_core::archetype_resolver::ARCHETYPE_CHOICE_ID;
    let Some(package) = crate::rules_core::converted_prose::package() else { return false };
    character
        .chosen
        .selected_choices
        .iter()
        .filter(|choice| choice.choice_set_id == ARCHETYPE_CHOICE_ID)
        .filter_map(|choice| crate::rules_core::ability_budget::archetype_record(package, &choice.selection_id))
        .any(|rule| rule.tags.iter().any(|held| held == tag))
}

/// The character's levels in `class_id`.
fn class_level(character: &CharacterInput, class_id: &str) -> u8 {
    character.chosen.class_levels.iter().filter(|class| class.class_id == class_id).map(|class| class.level).sum()
}

/// Whether a saved archetype (`choice:archetype`) is the converted record `archetype`.
fn holds_archetype(character: &CharacterInput, archetype: &str) -> bool {
    use crate::rules_core::archetype_resolver::ARCHETYPE_CHOICE_ID;
    let Some(package) = crate::rules_core::converted_prose::package() else { return false };
    character
        .chosen
        .selected_choices
        .iter()
        .filter(|choice| choice.choice_set_id == ARCHETYPE_CHOICE_ID)
        .filter_map(|choice| crate::rules_core::ability_budget::archetype_record(package, &choice.selection_id))
        .any(|rule| rule.id == archetype)
}

/// The terms the census rules and Swashbuckler Weapon Training add to one weapon's damage, each as
/// a named entry of its `feat_effects` (the sheet's damage total adds every entry; the print and
/// the tab list them):
///
/// * a [`DAMAGE_ABILITY_RULES`] rule reaching the weapon: Dexterity in place of Strength, the
///   difference `max(Str, Dex) - Str` (no entry when Strength is the higher; one entry however
///   many rules reach it, since each replaces the same Strength);
/// * Swashbuckler Weapon Training (`(level - 1) / 4`, `BONUS:VAR|SwashbucklerWeaponTrainingBonus`):
///   on a light or one-handed piercing melee weapon, or one a rule makes count as one.
///
/// `strength` is the modifier the Strength part read; Dexterity is the character's, after the
/// Human bonus, as the chassis reads it.
fn damage_rule_effects(
    character: &CharacterInput,
    record: &CorpusEquipmentRecord,
    applied_modifiers: &[String],
    wield: Option<WieldCategory>,
    strength: i16,
    bow_rating: Option<i16>,
) -> Vec<DamageRollFeatEffect> {
    use crate::rules_core::pilot_compute::{ability_modifier, apply_human_ability_bonus};
    let rules = damage_ability_rules_reaching(character, record, applied_modifiers, wield);
    let dexterity = ability_modifier(apply_human_ability_bonus(character, &mut Vec::new()).dexterity);
    let cell = |book: RuleSetId, row: &str| TableCellRef { rule_set: book, table: "damage_ability_rules".to_owned(), row_key: row.to_owned(), column_key: String::new() };
    let mut effects = Vec::new();
    let swap = rules.iter().find(|rule| rule.term == DamageAbilityTerm::DexterityForStrength);
    if let Some(rule) = swap.filter(|_| dexterity > strength) {
        effects.push(DamageRollFeatEffect {
            feat_key: format!("{}: Dexterity {dexterity:+} in place of Strength {strength:+}", rule.source),
            damage_bonus: dexterity - strength,
            table_cell: cell(rule.book, rule.source),
        });
    }
    for rule in &rules {
        let DamageAbilityTerm::DexterityAdded { rising } = rule.term else { continue };
        let step = match rule.holder {
            DamageAbilityHolder::ArchetypeFeature { class_id, from_level, .. } if rising => {
                i16::from(class_level(character, class_id).saturating_sub(from_level) / 4)
            }
            _ => 0,
        };
        let feat_key = if step > 0 {
            format!("{}: Dexterity {dexterity:+} and {step:+} for its level", rule.source)
        } else {
            format!("{}: Dexterity {dexterity:+}", rule.source)
        };
        effects.push(DamageRollFeatEffect { feat_key, damage_bonus: dexterity + step, table_cell: cell(rule.book, rule.source) });
    }
    let bow = rules.iter().find_map(|rule| match rule.term {
        DamageAbilityTerm::StrengthAdded { up_to_rating: false } => Some((rule, strength, None)),
        DamageAbilityTerm::StrengthAdded { up_to_rating: true } => bow_rating.map(|rating| (rule, strength.min(rating), Some(rating))),
        _ => None,
    });
    if let Some((rule, value, rating)) = bow {
        let feat_key = match rating {
            Some(rating) => format!("{}: Strength {strength:+} up to the bow's rating {rating:+}", rule.source),
            None => format!("{}: Strength {strength:+}", rule.source),
        };
        effects.push(DamageRollFeatEffect { feat_key, damage_bonus: value, table_cell: cell(rule.book, rule.source) });
    } else if wield.is_none() {
        // CRB Chapter 8, Strength Bonus: the record's own `BONUS:WEAPON|DAMAGE|min(STR,0)` (a bow) or
        // `|STR` (a sling) on a weapon whose WIELD adds no Strength part.
        // shortcut: read by the TYPE word, since the settled record keeps no bonus chain; a new
        // projectile family with its own Strength chain needs its word here.
        let tags = weapon_type_tags(record);
        let typed = |word: &str| tags.iter().any(|tag| tag == word);
        if typed("Sling") && strength != 0 {
            effects.push(DamageRollFeatEffect { feat_key: format!("Sling: Strength {strength:+}"), damage_bonus: strength, table_cell: cell(RuleSetId::Crb, "Strength Bonus") });
        } else if typed("Bow") && strength < 0 {
            effects.push(DamageRollFeatEffect { feat_key: format!("Bow: Strength penalty {strength:+}"), damage_bonus: strength, table_cell: cell(RuleSetId::Crb, "Strength Bonus") });
        }
    }
    if let Some(rule) = rules.iter().find(|rule| rule.term == DamageAbilityTerm::IntelligenceAdded) {
        let intelligence = ability_modifier(apply_human_ability_bonus(character, &mut Vec::new()).intelligence);
        effects.push(DamageRollFeatEffect {
            feat_key: format!("{}: Intelligence {intelligence:+}", rule.source),
            damage_bonus: intelligence,
            table_cell: cell(rule.book, rule.source),
        });
    }
    if let Some(training) = swashbuckler_weapon_training_reaching(character, record, applied_modifiers, wield) {
        effects.push(DamageRollFeatEffect {
            feat_key: "Swashbuckler Weapon Training".to_owned(),
            damage_bonus: training,
            table_cell: cell(RuleSetId::Acg, "Swashbuckler Weapon Training"),
        });
    }
    effects
}

/// Swashbuckler Weapon Training's bonus when it reaches this weapon (`(level - 1) / 4`, from 5th
/// level): a light or one-handed piercing melee weapon, or one a rule makes count as piercing.
/// `None` when it does not reach it.
fn swashbuckler_weapon_training_reaching(
    character: &CharacterInput,
    record: &CorpusEquipmentRecord,
    applied_modifiers: &[String],
    wield: Option<WieldCategory>,
) -> Option<i16> {
    let training = crate::rules_core::pilot_compute::swashbuckler_weapon_training_bonus(class_level(character, SWASHBUCKLER_CLASS_ID));
    (training > 0 && piercing_melee(character, record, applied_modifiers, wield)).then_some(training)
}

/// Alchemical silver (CRB p.155, "Alchemical Silver"): "a silvered slashing or piercing weapon
/// takes a -1 penalty on damage rolls" (`BONUS:WEAPON|DAMAGE|-1|PRETYPE:1,PIERCING,SLASHING`); the
/// material is a modifier on the copy. `None` for any other copy.
fn silver_damage_penalty(record: &CorpusEquipmentRecord, applied_modifiers: &[String], corpus: &SourcePackageContent) -> Option<DamageRollFeatEffect> {
    let silver = applied_modifiers
        .iter()
        .filter_map(|id| equipment_converted_resolve(id, corpus))
        .find(|modifier| modifier.identity == "Material ~ Alchemical Silver" || modifier.identity == "ALCHM")?;
    let tags = weapon_type_tags(record);
    tags.iter().any(|tag| tag == "Piercing" || tag == "Slashing").then(|| DamageRollFeatEffect {
        feat_key: "Alchemical Silver: -1 on damage with a silvered piercing or slashing weapon".to_owned(),
        damage_bonus: -1,
        table_cell: TableCellRef { rule_set: RuleSetId::Crb, table: "equipmods".to_owned(), row_key: silver.identity.clone(), column_key: String::new() },
    })
}

/// A worn item's damage line for a weapon it names (Greater Bracers of Archery: "+1 competence
/// bonus on damage rolls" with a longbow or shortbow the wearer is proficient with): the weapon, the
/// value, the line's label and its bonus type.
type WornDamageLine = (String, i16, String, Option<String>);

/// The [`WornDamageLine`]s the worn (`EquippedActive`) items state, rendered once per character from
/// the live rule package, as the attack half is (`worn_item_attack_terms`). Empty when no worn record
/// states a weapon line, or no package loads.
fn worn_item_named_damage(character: &CharacterInput) -> Vec<WornDamageLine> {
    use crate::rules_core::pilot_compute::{character_is_proficient_with, equipped_weapon_stat_block};
    use crate::rules_core::sheet_rule::{render_sheet, BonusTarget, CharacterFacts, HeldSeed, SheetLineValue, WeaponRef};
    let Some(package) = crate::rules_core::corpus_loader::live_sheet_rules() else { return Vec::new() };
    let damage_weapon = |id: &str| match package.rule(id).and_then(|rule| rule.target.as_ref()) {
        Some(BonusTarget::Damage(WeaponRef::Named(weapon))) => Some(weapon.clone()),
        _ => None,
    };
    let mut worn = character.clone();
    worn.chosen.equipment_selections.retain(|selection| selection.active_state == ActiveState::EquippedActive);
    let records: Vec<&str> = worn
        .chosen
        .equipment_selections
        .iter()
        .filter_map(|selection| package.find("equipment", &slug(selection.item_id.strip_prefix("item:").unwrap_or(&selection.item_id))).map(String::as_str))
        .collect();
    let weapons: Vec<String> =
        records.iter().flat_map(|id| (0..).map_while(move |n| package.rule(&format!("{id}#weapon{n}")).map(|_| format!("{id}#weapon{n}")))).filter_map(|id| damage_weapon(&id)).collect();
    if weapons.is_empty() {
        return Vec::new();
    }
    // The line gates on proficiency with the weapon it names; the record carries none, so the facts
    // take the engine's own verdict, as the attack half does.
    let mut facts = CharacterFacts::from_record(&worn);
    for weapon in weapons {
        if equipped_weapon_stat_block(&weapon).and_then(|entry| character_is_proficient_with(character, entry)) == Some(true) {
            facts.proficiencies.insert(weapon);
        }
    }
    render_sheet(package, &HeldSeed::from_record(&worn), &facts)
        .iter()
        .filter(|line| line.condition.is_none() && records.contains(&line.id.split('#').next().unwrap_or(&line.id)))
        .filter_map(|line| {
            let SheetLineValue::Resolved(value) = line.value else { return None };
            let weapon = damage_weapon(&line.id)?;
            let bonus_type = package.rule(&line.id)?.bonus_type.as_ref().map(|t| t.name.clone());
            Some((weapon, i16::try_from(value).ok()?, line.label.clone(), bonus_type))
        })
        .collect()
}

/// The [`WornDamageLine`]s that name this weapon (its record's or base item's name, or the weapon its
/// proficiency names, so a longbow's line covers the composite longbow); one bonus of a type counts,
/// the higher.
fn worn_damage_reaching(lines: &[WornDamageLine], record: &CorpusEquipmentRecord) -> Vec<DamageRollFeatEffect> {
    let names = weapon_and_proficiency_names(record);
    let mut best: Vec<&WornDamageLine> = Vec::new();
    for line in lines.iter().filter(|line| names.contains(&normalize_weapon_identity(&line.0))) {
        match best.iter_mut().find(|held| held.3.is_some() && held.3 == line.3) {
            Some(held) if held.1 < line.1 => *held = line,
            Some(_) => {}
            None => best.push(line),
        }
    }
    best.into_iter()
        .map(|(_, value, label, _)| DamageRollFeatEffect {
            feat_key: format!("{label} (worn)"),
            damage_bonus: *value,
            table_cell: TableCellRef { rule_set: RuleSetId::Crb, table: "equipment".to_owned(), row_key: label.clone(), column_key: String::new() },
        })
        .collect()
}

/// What the equipment-sets file states per copy, as [`weapon_rows`] reads it.
struct CopyFactsIn<'a> {
    quantities: &'a [(CopyKey, u32)],
    sizes: &'a [(CopyKey, crate::rules_core::size::SizeCategory)],
    damage_overrides: &'a [(CopyKey, String)],
    bow_ratings: &'a [(CopyKey, i16)],
    off_hand: &'a [CopyKey],
    both_hands: &'a [CopyKey],
}

/// One breakdown per weapon selection in `state`, in input order.
fn weapon_rows(
    character: &CharacterInput,
    corpus: &SourcePackageContent,
    equipment_effects: &EquipmentEffects,
    str_modifier: i16,
    state: ActiveState,
    copies: &CopyFactsIn,
) -> Vec<WeaponDamageBreakdown> {
    let CopyFactsIn { quantities, sizes, damage_overrides, bow_ratings, off_hand, both_hands } = copies;
    let feat_effects: Vec<DamageRollFeatEffect> = character
        .chosen
        .selected_feats
        .iter()
        .filter_map(|feat_key| resolve_feat_damage_effect(feat_key))
        .collect();
    let worn_damage = worn_item_named_damage(character);
    let power_attack = (state == ActiveState::EquippedActive)
        .then(|| power_attack_step(character, crate::rules_core::pilot_compute::compute_pilot_base_chassis(character).base_attack_bonus))
        .flatten();

    // Read once for every weapon row: it computes the chassis.
    let granted_targets = std::cell::OnceCell::new();
    let selections = &character.chosen.equipment_selections;
    let keys = copy_keys(selections.iter().map(|selection| (selection.item_id.as_str(), copy_bonus(selection))));
    selections
        .iter()
        .zip(keys)
        .filter(|(selection, _)| selection.active_state == state)
        .filter_map(|(selection, key)| {
            let weapon_item_id = selection.item_id.as_str();
            if crate::rules_core::pilot_compute_corpus::is_shield_with_no_bash(weapon_item_id, corpus) {
                return None;
            }
            let mut base_dice = resolve_base_damage_dice(weapon_item_id, corpus)?;
            let size = sizes.iter().find(|(copy, _)| *copy == key).map(|(_, size)| *size);
            let damage_override = damage_overrides.iter().find(|(copy, _)| *copy == key).map(|(_, die)| die.clone());
            // The copy's own die is its size's already (PCGen writes the die the copy deals).
            let written = damage_override.as_deref().and_then(DiceExpression::parse_with_flat);
            let die = match (&damage_override, size) {
                (Some(_), _) => written.map(|(die, _)| die),
                (None, None) => Some(base_dice.base_dice),
                (None, Some(size)) => weapon_damage_for_size(base_dice.base_dice, size),
            };
            let base_dice = die.map(|die| {
                base_dice.base_dice = die;
                base_dice
            });
            let ammunition_user = equipment_converted_resolve(weapon_item_id, corpus).and_then(|record| {
                Some(record).filter(|r| r.uses_ammunition()).or_else(|| stand_in_record(record, corpus).filter(|base| base.uses_ammunition()))
            });

            let hand = if off_hand.contains(&key) { WeaponHandSlot::OffHand } else { WeaponHandSlot::Primary };
            // Held in both hands, the weapon keeps its record's category: the exotic pick frees a hand, not the grip.
            let held_by = Some(character).filter(|_| !both_hands.contains(&key));
            let strength = str_damage_modifier_held(held_by, weapon_item_id, corpus, str_modifier, hand);
            let mut feat_effects = feat_effects.clone();
            if let Some((_, flat)) = written.filter(|(_, flat)| *flat != 0) {
                feat_effects.push(DamageRollFeatEffect {
                    feat_key: WRITTEN_DIE_FLAT_TERM.to_owned(),
                    damage_bonus: flat,
                    table_cell: TableCellRef { rule_set: RuleSetId::Crb, table: "equipment".to_owned(), row_key: weapon_item_id.to_owned(), column_key: "damage_override".to_owned() },
                });
            }
            if let Some(record) = equipment_converted_resolve(weapon_item_id, corpus) {
                let wield = strength.as_ref().map(|part| part.wield_category);
                let bow_rating = bow_ratings.iter().find(|(copy, _)| *copy == key).map(|(_, rating)| *rating);
                feat_effects.extend(damage_rule_effects(character, record, &selection.applied_modifiers, wield, str_modifier, bow_rating));
                feat_effects.extend(silver_damage_penalty(record, &selection.applied_modifiers, corpus));
                feat_effects.extend(worn_damage_reaching(&worn_damage, record));
                if let (Some(step), Some(part)) = (power_attack, strength.as_ref().filter(|_| weapon_type_tags(record).iter().any(|tag| tag == "Melee"))) {
                    feat_effects.push(DamageRollFeatEffect {
                        feat_key: POWER_ATTACK_EFFECT.to_owned(),
                        damage_bonus: power_attack_damage(step, part.wield_category, hand),
                        table_cell: TableCellRef { rule_set: RuleSetId::Crb, table: "feats".to_owned(), row_key: "Power Attack".to_owned(), column_key: String::new() },
                    });
                }
            }

            Some(WeaponDamageBreakdown {
                weapon_item_id: weapon_item_id.to_string(),
                base_dice,
                str_modifier: strength,
                weapon_enhancement: resolve_weapon_enhancement_modifier(
                    weapon_item_id,
                    corpus,
                    equipment_effects,
                )
                .map(|mut enhancement| {
                    // This selection's own `+N`, which no other weapon in the loadout shares. One
                    // bonus type, so the higher stands, not the sum.
                    let attached = equipment_converted_resolve(weapon_item_id, corpus).map(|record| {
                        attached_weapon_enhancement(record, &selection.applied_modifiers, corpus)
                    });
                    if let Some(attached) = attached {
                        enhancement.attack_bonus = enhancement.attack_bonus.max(attached.tohit);
                        enhancement.damage_bonus = enhancement.damage_bonus.max(attached.damage);
                    }
                    enhancement
                }),
                critical_threat_range: weapon_critical_threat_range(
                    character,
                    weapon_item_id,
                    &selection.applied_modifiers,
                    corpus,
                    granted_targets.get_or_init(|| granted_improved_critical_targets(character)),
                )
                .map(|(range, _)| range),
                critical_multiplier: resolve_critical_multiplier(weapon_item_id, corpus),
                feat_effects,
                in_hand: state == ActiveState::EquippedActive,
                unarmed: false,
                granted: false,
                nonlethal: false,
                uses_ammunition: ammunition_user.is_some(),
                ammunition_carried: ammunition_user
                    .map_or(0, |weapon| ammunition_carried(character, corpus, weapon.ammunition_family(), quantities)),
                ammunition_family: ammunition_user.and_then(|weapon| weapon.ammunition_family()).map(str::to_owned),
                copy: Some(key),
                damage_override,
            })
        })
        .collect()
}

/// SD-40 E2.14: one weapon's damage as the sheet prints it, the die and one signed sum (`1d8+4`),
/// as the `combat.weapon_damage_total.<weapon>` row. The sum is facets the load response already
/// holds, added and nothing else: the Strength part [`resolve_weapon_damage_breakdown`] read
/// (`strength`: its value and the corpus `WIELD:` word), the weapon's enhancement to damage, the
/// weapon's feat damage row (`feat_row`: [`weapon_feat_damage_row_id`], the Specialization feats
/// that name this weapon) and each item damage bonus in `damage_bonuses`. A feat's own entry in
/// `damage_bonuses` (`resolve_feat_damage_effect` knows it) is not added again: the feat row
/// already holds it, for the weapon the feat chose. Its value is the sum; its detail opens with
/// the printed `1d8+4` and names every part. `None` when the weapon has no dice: absence, never `0`.
///
/// The Strength part is the one the copy's hand gives (`resolve_weapon_damage_breakdown_with_hands`):
/// half for a copy whose hand is recorded as the off hand (CRB p.187, ruling D-42).
pub fn weapon_damage_total_row(
    weapon_record_key: &str,
    dice: Option<DiceExpression>,
    strength: Option<(i16, String)>,
    enhancement: Option<i16>,
    feat_row: Option<i16>,
    damage_bonuses: &[(String, i16)],
) -> Option<ComputationExplanation> {
    let dice = dice?;
    let mut parts: Vec<String> = Vec::new();
    let mut sum = 0_i16;
    if let Some((value, wield)) = &strength {
        sum += value;
        parts.push(format!("Strength {value:+} ({wield} WIELD)"));
    }
    if let Some(value) = enhancement {
        sum += value;
        parts.push(format!("enhancement {value:+}"));
    }
    match feat_row {
        Some(value) => {
            sum += value;
            parts.push(format!("feats naming this weapon {value:+}"));
        }
        None => parts.push("no feat damage row for this weapon".to_owned()),
    }
    for (source, value) in damage_bonuses.iter().filter(|(source, _)| resolve_feat_damage_effect(source).is_none()) {
        sum += value;
        parts.push(format!("{source} {value:+}"));
    }
    let die = format!("{}d{}", dice.count, dice.die_size);
    let printed = if sum == 0 { die.clone() } else { format!("{die}{sum:+}") };
    Some(ComputationExplanation {
        id: format!("combat.weapon_damage_total.{}", normalize_weapon_identity(weapon_record_key)),
        value: sum,
        detail: format!(
            "{printed}: damage with the equipped {weapon_record_key}: the {die} die + {} = {printed}. \
             A copy in the off hand adds half its wielder's Strength.",
            parts.join(" + ")
        ),
    })
}

/// The id of one weapon line, `<slug>` for a kind's first held copy and `<slug>.<n>` for
/// the n-th further copy (the hub's SD-42 E4.15 `copy_row` form). The attack rows
/// (`pilot_compute_corpus`, `ground_per_weapon_combat_totals`) and [`weapon_copy_lines`] count the copies
/// the same way: in hand first, then carried, each in saved order.
pub fn weapon_copy_line(slug: &str, nth: usize) -> String {
    if nth == 0 { slug.to_owned() } else { format!("{slug}.{nth}") }
}

/// The [`weapon_copy_line`] of each Weapons row, in order: its kind is its record's slug, and the n-th
/// row of a kind is the kind's n-th further copy. The breakdowns' order (in hand, then carried, then
/// granted, then Unarmed) is the attack rows' order, so a row and its attack rows share the line id.
pub fn weapon_copy_lines(breakdowns: &[WeaponDamageBreakdown]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    breakdowns
        .iter()
        .map(|breakdown| {
            let key = breakdown.base_dice.as_ref().map_or(breakdown.weapon_item_id.as_str(), |dice| dice.weapon_record_key.as_str());
            let kind = normalize_weapon_identity(key);
            let nth = seen.iter().filter(|seen| **seen == kind).count();
            seen.push(kind.clone());
            weapon_copy_line(&kind, nth)
        })
        .collect()
}

/// A weapon line part, `combat.weapon_base_damage.<line>`, the die the copy deals as printed
/// (`1d8`), value 0: its size's die, or the die its file writes, which the breakdown already holds.
/// `None` when the row states no die.
pub fn weapon_base_damage_row(line: &str, breakdown: &WeaponDamageBreakdown) -> Option<ComputationExplanation> {
    let (die, key) = match (&breakdown.base_dice, &breakdown.damage_override) {
        // The die as its file writes it, flat term and all (`1d6+3`).
        (Some(dice), Some(written)) => (written.trim().to_owned(), dice.weapon_record_key.clone()),
        (Some(dice), None) => (format!("{}d{}", dice.base_dice.count, dice.base_dice.die_size), dice.weapon_record_key.clone()),
        (None, Some(written)) => (written.trim().to_owned(), breakdown.weapon_item_id.clone()),
        (None, None) => return None,
    };
    Some(ComputationExplanation {
        id: format!("combat.weapon_base_damage.{line}"),
        value: 0,
        detail: format!(
            "{die}: base damage of the {key}, the die this copy deals (its size's, or the die its file writes).{}",
            if breakdown.in_hand { "" } else { crate::rules_core::pilot_compute_corpus::CARRIED_WEAPON_ROW_NOTE }
        ),
    })
}

/// The type tags of a weapon (`data/equipment_types.json`): its own, else `<key> (Base)`'s, else its
/// record's or its base item's when a corpus is given.
fn weapon_line_type_tags(weapon_record_key: &str, corpus: Option<&SourcePackageContent>) -> Option<&'static Vec<String>> {
    let types = crate::rules_core::equipment_types::equipment_types().as_ref().ok()?;
    let key = weapon_record_key.strip_prefix("item:").unwrap_or(weapon_record_key);
    types.get(key).or_else(|| types.get(&format!("{key} (Base)"))).or_else(|| {
        let record = equipment_converted_resolve(weapon_record_key, corpus?)?;
        types.get(&record.identity).or_else(|| types.get(record.base_item.as_deref()?))
    })
}

/// A line's category as the sheet prints it, `<proficiency>-<use>`:
/// the proficiency its tags name (`Simple`, `Martial`, `Exotic`; `Martial/Exotic` for a weapon tagged
/// both, as the bastard sword; `Natural`; else `Non-Standard`, a shield or a splash weapon), and its use
/// (`Melee`, `Ranged`, or `Both (Melee)` and `Both (Ranged)` for a melee weapon that is also thrown, its
/// melee line and its thrown line). `None` for a record with no tags.
pub fn weapon_category_words(weapon_record_key: &str, corpus: Option<&SourcePackageContent>, thrown_line: bool) -> Option<String> {
    let tags = weapon_line_type_tags(weapon_record_key, corpus)?;
    let has = |tag: &str| tags.iter().any(|t| t == tag);
    let proficiency = if has("Natural") {
        "Natural"
    } else if has("Martial") && has("Exotic") {
        "Martial/Exotic"
    } else if has("Simple") {
        "Simple"
    } else if has("Martial") {
        "Martial"
    } else if has("Exotic") {
        "Exotic"
    } else {
        "Non-Standard"
    };
    let both = has("Melee") && has("Thrown");
    let use_words = match (thrown_line, both, has("Melee"), has("Ranged")) {
        (true, _, _, _) => "Both (Ranged)",
        (false, true, _, _) => "Both (Melee)",
        (false, false, true, _) => "Melee",
        (false, false, false, true) => "Ranged",
        _ => return None,
    };
    Some(format!("{proficiency}-{use_words}"))
}

/// A line's category row (`combat.weapon_category.<line>`, value 0, its words
/// first, [`weapon_category_words`]) and its critical multiplier row (`combat.weapon_crit_multiplier.<line>`).
pub fn weapon_line_part_rows(
    line: &str,
    weapon_record_key: &str,
    corpus: Option<&SourcePackageContent>,
    thrown_line: bool,
    critical_multiplier: Option<u8>,
) -> Vec<ComputationExplanation> {
    let mut rows = Vec::new();
    if let Some(words) = weapon_category_words(weapon_record_key, corpus, thrown_line) {
        rows.push(ComputationExplanation {
            id: format!("combat.weapon_category.{line}"),
            value: 0,
            detail: format!("{words}: category of the {weapon_record_key}, its proficiency and its use, from its type tags."),
        });
    }
    if let Some(multiplier) = critical_multiplier {
        rows.push(ComputationExplanation {
            id: format!("combat.weapon_crit_multiplier.{line}"),
            value: i16::from(multiplier),
            detail: format!("x{multiplier}: critical multiplier of the {weapon_record_key}, its record's CRITMULT."),
        });
    }
    rows
}

/// The id of the row holding a weapon's feat damage (`combat.weapon_damage_bonus.<weapon>`), the
/// part [`weapon_damage_total_row`] reads as `feat_row`.
pub fn weapon_feat_damage_row_id(weapon_record_key: &str) -> String {
    format!("combat.weapon_damage_bonus.{}", normalize_weapon_identity(weapon_record_key))
}

/// The first answer `reads` gives from the weapon's sheet-rule record, else from its base item's
/// (a variant such as `Dagger (Adamantine)` states no line of its own). Without a corpus only the
/// weapon's own record is read.
fn weapon_rule_reading<'a, T>(
    package: &'a SheetRulePackage,
    corpus: Option<&SourcePackageContent>,
    weapon_record_key: &str,
    reads: impl Fn(&'a crate::rules_core::sheet_rule::SheetRule) -> Option<T>,
) -> Option<T> {
    let of = |key: &str| package.rule(package.find("equipment", &slug(key))?).and_then(&reads);
    of(weapon_record_key).or_else(|| of(equipment_converted_resolve(weapon_record_key, corpus?)?.base_item.as_deref()?))
}

/// The words of a record's stat-block line `label` (`Range` -> `80`), `None` when it has none.
fn stat_line(rule: &crate::rules_core::sheet_rule::SheetRule, label: &str) -> Option<String> {
    // The first line of the label: a record two books state holds the line twice (`10` and `10`).
    let words: String = rule
        .prose
        .iter()
        .find(|segment| matches!(&segment.family, ProseFamily::StatBlock(name) if name == label))?
        .pieces
        .iter()
        .filter_map(|piece| match piece {
            ProsePiece::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    let words = words.trim();
    (!words.is_empty()).then(|| words.to_owned())
}

fn range_feet(rule: &crate::rules_core::sheet_rule::SheetRule) -> Option<u16> {
    stat_line(rule, "Range")?.trim_end_matches("ft.").trim().parse::<u16>().ok()
}

/// SD-40 E2.14: the range increment, in feet, the weapon's record states (`RANGE:10` on
/// `Dagger (Base)`), read from its sheet-rule record's Range line; a variant that states none
/// (`Dagger (Adamantine)`) reads its base item's. `None` for a weapon with no range (a melee
/// weapon) or one whose range is not a whole number of feet.
pub fn weapon_range_increment(
    package: &SheetRulePackage,
    corpus: &SourcePackageContent,
    weapon_record_key: &str,
) -> Option<u16> {
    weapon_rule_reading(package, Some(corpus), weapon_record_key, range_feet)
}

/// A weapon's range increment row (`combat.weapon_range_increment.<weapon>`, its record's Range
/// line; 0 when the record states none) and the range bands of a ranged weapon (CRB Chapter 8, "Range"): -2 per full range increment past
/// the first, out to 5 increments for a thrown weapon and 10 for a projectile weapon. A firearm
/// (Ultimate Combat, "Firearms") reaches 5 increments and resolves against touch AC within the
/// first (early firearms). Each band's row holds every attack of the full attack at that band
/// (`attacks`, the weapon's iterative attack rows); a firearm adds its misfire and capacity rows,
/// its record's own `Misfire` and `Capacity` lines. Empty for a weapon with no range increment, or
/// one neither thrown, projectile nor a firearm.
pub fn weapon_range_and_firearm_rows(
    corpus: Option<&SourcePackageContent>,
    weapon_record_key: &str,
    slug_id: &str,
    attacks: &[i16],
) -> Vec<ComputationExplanation> {
    let Some(package) = crate::rules_core::sheet_rule_package::package().as_ref().ok() else {
        return Vec::new();
    };
    // The range increment itself: 0 for a weapon whose record states none (a melee weapon).
    let mut rows: Vec<ComputationExplanation> = Vec::new();
    let increment = weapon_rule_reading(package, corpus, weapon_record_key, range_feet);
    if increment.is_some() || weapon_rule_reading(package, corpus, weapon_record_key, |_| Some(())).is_some() {
        rows.push(ComputationExplanation {
            id: format!("combat.weapon_range_increment.{slug_id}"),
            value: increment.map_or(0, |feet| i16::try_from(feet).unwrap_or(i16::MAX)),
            detail: match increment {
                Some(feet) => format!("{feet} ft.: range increment of the {weapon_record_key}, its record's Range line."),
                None => format!("0: the {weapon_record_key} states no range increment: it is not thrown or fired."),
            },
        });
    }
    let Some((increment, bands, touch_bands, kind, misfire, capacity)) =
        weapon_rule_reading(package, corpus, weapon_record_key, |rule| {
            let increment = range_feet(rule)?;
            let tagged = |tag: &str| rule.tags.iter().any(|t| t == tag);
            let (bands, touch_bands, kind) = if tagged("Firearm") {
                (5_u16, 1_u16, "a firearm reaches 5 range increments and resolves against touch AC within the first")
            } else if tagged("Projectile") {
                (10, 0, "a projectile weapon reaches 10 range increments")
            } else if tagged("Thrown") {
                (5, 0, "a thrown weapon reaches 5 range increments")
            } else {
                return None;
            };
            Some((increment, bands, touch_bands, kind, stat_line(rule, "Misfire"), stat_line(rule, "Capacity")))
        })
    else {
        return rows;
    };
    rows.extend((1..=bands)
        .map(|band| {
            let penalty = 2 * (band as i16 - 1);
            let printed: Vec<String> = attacks.iter().map(|attack| format!("{:+}", attack - penalty)).collect();
            let reach = if band == 1 {
                format!("up to {increment} ft.")
            } else {
                format!("{}-{} ft.", increment * (band - 1) + 1, increment * band)
            };
            let against = if band <= touch_bands { " Against touch AC." } else { "" };
            ComputationExplanation {
                id: format!("combat.weapon_range_band.{slug_id}.{band}"),
                value: attacks.first().map_or(-penalty, |attack| attack - penalty),
                detail: format!(
                    "{}: range band {band} of {bands} ({reach}) with the {weapon_record_key}: each attack \
                     of the full attack -{penalty}, -2 per full range increment ({increment} ft.) past \
                     the first; {kind}.{against}",
                    printed.join("/")
                ),
            }
        })
        );
    if let Some(misfire) = misfire {
        let high = misfire.rsplit('-').next().and_then(|n| n.trim().parse::<i16>().ok());
        if let Some(high) = high {
            rows.push(ComputationExplanation {
                id: format!("combat.weapon_misfire.{slug_id}"),
                value: high,
                detail: format!(
                    "{misfire}: misfire value of the {weapon_record_key}: an attack roll whose natural \
                     result is {misfire} misfires (the weapon gains the broken condition)."
                ),
            });
        }
    }
    if let Some(capacity) = capacity.and_then(|text| text.parse::<i16>().ok()) {
        rows.push(ComputationExplanation {
            id: format!("combat.weapon_capacity.{slug_id}"),
            value: capacity,
            detail: format!("{capacity}: capacity of the {weapon_record_key}: the shots it holds before it must be reloaded."),
        });
    }
    rows
}

/// The id suffix and name of a weapon's thrown line (`combat.weapon_attack_bonus.daggerthrown`,
/// `Dagger (Thrown)`) and of its Hand of the Acolyte line.
pub const THROWN_LINE: (&str, &str) = ("thrown", "Thrown");
pub const HAND_OF_THE_ACOLYTE_LINE: (&str, &str) = ("handoftheacolyte", "Hand of the Acolyte");

/// Hand of the Acolyte's reach (CRB Magic domain): a foe within 30 feet, one attack.
const HAND_OF_THE_ACOLYTE_FEET: i16 = 30;

/// The Magic domain grants Hand of the Acolyte (a cleric's or an inquisitor's domain pick).
pub fn holds_hand_of_the_acolyte(character: &CharacterInput) -> bool {
    character.chosen.selected_choices.iter().any(|choice| choice.choice_set_id.ends_with("_domain") && choice.selection_id == "domain:magic")
}

/// `Dagger (Thrown)`: a line's name, the weapon's own without `item:` and ` (Base)`.
pub fn weapon_line_name(weapon_record_key: &str, label: &str) -> String {
    let name = weapon_record_key.strip_prefix("item:").unwrap_or(weapon_record_key);
    format!("{} ({label})", name.strip_suffix(" (Base)").unwrap_or(name))
}

/// A melee weapon's second lines, beside its melee rows in `rows` (CRB Chapter 8, "Attack Bonus"):
///
/// * **Thrown** (a record tagged `Melee` and `Thrown`, as PCGen prints `Dagger (Thrown)`): its attack
///   with Dexterity in place of the melee line's ability (`melee.1`), each attack of its full attack,
///   its threat range, its feat damage row, its range increment and bands. The melee line's range
///   reads 0 and loses its bands: a weapon swung reaches no farther than its wielder.
/// * **Hand of the Acolyte** (the Magic domain, [`holds_hand_of_the_acolyte`]): any melee weapon in
///   hand flies at a foe within 30 feet, one attack (a standard action), Wisdom in place of Dexterity.
///
/// The damage total of each is the hub's (Strength in full, as a thrown weapon's). `melee` is the
/// base attack bonus and the melee line's ability modifier; `name` the weapon's name, whose letters
/// and digits are its rows' key; `nth` the copy's place among its kind: the n-th further
/// copy's lines are `<slug>.<n>` and `<slug>thrown.<n>`. Nothing for a weapon with no melee attack row in `rows`.
#[allow(clippy::too_many_arguments)]
pub fn thrown_line_rows(
    character: &CharacterInput,
    corpus: Option<&SourcePackageContent>,
    weapon_record_key: &str,
    name: &str,
    nth: usize,
    melee: (i16, i16),
    modifiers: &crate::rules_core::pilot_compute::AbilityModifiers,
    rows: &mut Vec<ComputationExplanation>,
) {
    let (base_attack_bonus, melee_ability) = melee;
    let kind = normalize_weapon_identity(name);
    let slug = weapon_copy_line(&kind, nth);
    let Some(attack) = rows.iter().find(|row| row.id == format!("combat.weapon_attack_bonus.{slug}")).map(|row| row.value) else { return };
    let Some(package) = crate::rules_core::sheet_rule_package::package().as_ref().ok() else { return };
    let tagged = |tag: &str| weapon_rule_reading(package, corpus, weapon_record_key, |rule| rule.tags.iter().any(|t| t == tag).then_some(())).is_some();
    if !tagged("Melee") {
        return;
    }
    let mut lines = Vec::new();
    if tagged("Thrown") {
        lines.push((THROWN_LINE, "Dexterity", modifiers.dexterity, "a thrown weapon's attack adds Dexterity"));
        let increment = format!("combat.weapon_range_increment.{slug}");
        let band = format!("combat.weapon_range_band.{slug}.");
        rows.retain(|row| !row.id.starts_with(&band));
        if let Some(row) = rows.iter_mut().find(|row| row.id == increment) {
            row.value = 0;
            row.detail = format!("0: the {name} swung; thrown, its range is its {} line's.", weapon_line_name(name, THROWN_LINE.1));
        }
    }
    if holds_hand_of_the_acolyte(character) {
        lines.push((
            HAND_OF_THE_ACOLYTE_LINE,
            "Wisdom",
            modifiers.wisdom,
            "Hand of the Acolyte (Magic domain): one attack with the melee weapon in hand at a foe within 30 feet, a standard action, Wisdom in place of Dexterity",
        ));
    }
    let named = |rows: &[ComputationExplanation], prefix: &str, line_slug: &str| rows.iter().find(|row| row.id == format!("{prefix}{slug}")).map(|row| ComputationExplanation {
        id: format!("{prefix}{line_slug}"),
        ..row.clone()
    });
    // A thrown attack is a ranged attack: it adds what worn items add to ranged attacks beyond the
    // every-attack lines the melee line already holds.
    let (worn_ranged, worn_ranged_words) = crate::rules_core::pilot_compute::feat_skill_bonus_sheet_rules::worn_item_ranged_attack_term(character);
    for ((suffix, label), ability_name, ability, why) in lines {
        let line = weapon_line_name(name, label);
        let line_slug = weapon_copy_line(&format!("{kind}{suffix}"), nth);
        let ranged = if suffix == THROWN_LINE.0 { worn_ranged } else { 0 };
        let ranged_term = if ranged == 0 { String::new() } else { format!(" + worn items on ranged attacks ({ranged:+}: {worn_ranged_words})") };
        // The melee line's Power Attack penalty is not on this line: it is not a melee attack.
        let power_attack = power_attack_step(character, base_attack_bonus).unwrap_or(0);
        let power_attack_term = if power_attack == 0 { String::new() } else { format!(" less its Power Attack ({:+})", -power_attack) };
        let value = attack - melee_ability + ability + ranged + power_attack;
        let mut added = vec![ComputationExplanation {
            id: format!("combat.weapon_attack_bonus.{line_slug}"),
            value,
            detail: format!(
                "Attack bonus with the equipped {line}: the {name}'s attack ({attack:+}) with {ability_name} ({ability:+}) in place of \
                 its melee ability ({melee_ability:+}){power_attack_term}{ranged_term} = {value}: {why}; its damage adds Strength."
            ),
        }];
        added.extend(named(rows, "combat.weapon_threat_range_low.", &line_slug));
        added.extend(named(rows, "combat.weapon_damage_bonus.", &line_slug));
        added.extend(named(rows, "combat.weapon_crit_multiplier.", &line_slug));
        if suffix == THROWN_LINE.0 {
            let tagged_key = if weapon_line_type_tags(weapon_record_key, corpus).is_some() { weapon_record_key } else { name };
            added.extend(weapon_line_part_rows(&line_slug, tagged_key, corpus, true, None));
            let iterative = crate::rules_core::pilot_compute::iterative_attack_rows(&line_slug, &line, base_attack_bonus, value);
            let attacks: Vec<i16> = iterative.iter().map(|row| row.value).collect();
            added.extend(iterative);
            added.extend(weapon_range_and_firearm_rows(corpus, weapon_record_key, &line_slug, &attacks));
        } else {
            added.push(ComputationExplanation {
                id: format!("combat.weapon_range_increment.{line_slug}"),
                value: HAND_OF_THE_ACOLYTE_FEET,
                detail: format!("{HAND_OF_THE_ACOLYTE_FEET} ft.: Hand of the Acolyte reaches a foe within {HAND_OF_THE_ACOLYTE_FEET} feet with the {name}, one attack; no range increment."),
            });
        }
        rows.extend(added);
    }
}

#[cfg(test)]
mod tests {
    use super::*;







    #[test]
    fn dice_expression_parse_examples() {
        assert_eq!(
            DiceExpression::parse("1d8"),
            Some(DiceExpression {
                count: 1,
                die_size: 8
            })
        );
        assert_eq!(
            DiceExpression::parse("2d6"),
            Some(DiceExpression {
                count: 2,
                die_size: 6
            })
        );
        assert_eq!(DiceExpression::parse("0d8"), None);
        assert_eq!(DiceExpression::parse("1d0"), None);
        assert_eq!(DiceExpression::parse("garbage"), None);
    }





    #[test]
    fn str_damage_modifier_for_examples() {
        assert_eq!(
            str_damage_modifier_for(3, WieldCategory::OneHanded, WeaponHandSlot::Primary),
            3
        );
        assert_eq!(
            str_damage_modifier_for(3, WieldCategory::TwoHanded, WeaponHandSlot::Primary),
            4
        );
        assert_eq!(
            str_damage_modifier_for(3, WieldCategory::Light, WeaponHandSlot::OffHand),
            1
        );
        assert_eq!(
            str_damage_modifier_for(-1, WieldCategory::Light, WeaponHandSlot::OffHand),
            -1,
            "floor(-0.5) = -1, per CRB's round-down-even-below-zero rule"
        );
        assert_eq!(
            str_damage_modifier_for(-3, WieldCategory::TwoHanded, WeaponHandSlot::Primary),
            -5,
            "floor(1.5 * -3) = floor(-4.5) = -5"
        );
    }













    /// Real verbatim token from `KEY:Weapon Specialization`
    /// (`core_rulebook/cr_feats.lst` line 185): `BONUS:WEAPONPROF=%LIST|DAMAGE|2`.
    #[test]
    fn weapon_specialization_yields_its_real_constant_damage_bonus() {
        let resolved = resolve_feat_damage_effect("Weapon Specialization")
            .expect("Weapon Specialization is a real Combat feat with a constant BONUS: token");
        assert_eq!(resolved.feat_key, "Weapon Specialization");
        assert_eq!(resolved.damage_bonus, 2);
        assert_eq!(resolved.table_cell.table, "feats");
        assert_eq!(resolved.table_cell.row_key, "Weapon Specialization");
    }

    /// Power Attack's `BONUS:` tokens are all `VAR`-category PCGen
    /// formula expressions over BAB — out of this work-unit's bounded
    /// scope. Honest `None`, not a fabricated resolved integer.
    #[test]
    fn power_attack_formula_based_bonus_is_out_of_scope() {
        assert!(resolve_feat_damage_effect("Power Attack").is_none());
    }

    #[test]
    fn unrecognized_feat_key_yields_none_not_fabricated() {
        assert!(resolve_feat_damage_effect("Not A Real Feat In The Catalog").is_none());
    }





    #[test]
    fn constant_damage_bonus_examples() {
        assert_eq!(
            constant_damage_bonus(&FeatEffectBonus {
                qualifiers: &["DAMAGE", "2"],
                bonus_type: None,
                conditions: &[],
                selection: Some(EffectSelection::ChosenWeapon),
            }),
            Some(2)
        );
        assert_eq!(
            constant_damage_bonus(&FeatEffectBonus {
                qualifiers: &["VAR", "PowerAttackDamageBase", "2"],
                bonus_type: None,
                conditions: &[],
                selection: None,
            }),
            None,
            "a VAR-category token defines a formula variable, not a direct bonus"
        );
        assert_eq!(
            constant_damage_bonus(&FeatEffectBonus {
                qualifiers: &["COMBAT", "TOHIT-SHORTRANGE,DAMAGE-SHORTRANGE", "1"],
                bonus_type: None,
                conditions: &[],
                selection: None,
            }),
            None,
            "a compound/qualified target is not the bare DAMAGE this slice models"
        );
        assert_eq!(
            constant_damage_bonus(&FeatEffectBonus {
                qualifiers: &["HP", "CURRENTMAX", "max(3,TL)"],
                bonus_type: None,
                conditions: &[],
                selection: None,
            }),
            None,
            "a non-numeric value signals a formula, not a constant"
        );
    }
}

/// SD-33 remediation wave 6 (`eqm-modifier-final` lane, `AT-33-E5-002`):
/// the `EQMWEAPON|DAMAGESIZE` shape's own tests -- a genuinely unhandled
/// shape before this cycle (confirmed absent by
/// `grep -rn "DAMAGESIZE" src/rules_core/equipment_effects*.rs
/// src/rules_core/damage_total.rs` returning nothing pre-cycle).
#[cfg(test)]
mod eqmweapon_damagesize_tests {
    use super::*;


    #[test]
    fn single_die_step_table_covers_the_real_progression() {
        assert_eq!(
            step_single_die(DiceExpression { count: 1, die_size: 4 }, 1),
            Some(DiceExpression { count: 1, die_size: 6 }),
            "1d4 stepped up one must be 1d6"
        );
        assert_eq!(
            step_single_die(DiceExpression { count: 1, die_size: 6 }, -1),
            Some(DiceExpression { count: 1, die_size: 4 }),
            "1d6 stepped down one must be 1d4"
        );
        assert_eq!(
            step_single_die(DiceExpression { count: 1, die_size: 12 }, 1),
            None,
            "stepping past the table's top must be honest None, not a fabricated die"
        );
        assert_eq!(
            step_single_die(DiceExpression { count: 2, die_size: 6 }, 1),
            None,
            "a multi-die base (2d6) is outside this table's covered cases"
        );
    }


}

/// SD-40 E2.14: one damage total per weapon in hand, and the range increment its record states.
#[cfg(test)]
mod weapon_damage_total_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::equipment_effects::compute_equipment_effects;
    use std::path::Path;

    fn core_rulebook() -> SourcePackageContent<'static> {
        load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }])
    }

    fn breakdown(item: &str, modifiers: &[&str], feats: &[&str], str_modifier: i16) -> WeaponDamageBreakdown {
        let corpus = core_rulebook();
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:3\n\
             ability=strength:19\nability=dexterity:13\nability=constitution:14\nability=intelligence:14\n\
             ability=wisdom:12\nability=charisma:8\n",
        )
        .character_input
        .expect("the fixture loads");
        input.chosen.selected_feats = feats.iter().map(|feat| (*feat).to_owned()).collect();
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: modifiers.iter().map(|m| (*m).to_owned()).collect(),
        }];
        let effects = compute_equipment_effects(&input.chosen.equipment_selections, &corpus);
        resolve_weapon_damage_breakdown(&input, &corpus, &effects, str_modifier).remove(0)
    }

    fn row_of(weapon: &WeaponDamageBreakdown, feat_row: i16, items: &[(&str, i16)]) -> Option<ComputationExplanation> {
        let mut feats: Vec<(String, i16)> =
            weapon.feat_effects.iter().map(|feat| (feat.feat_key.clone(), feat.damage_bonus)).collect();
        feats.extend(items.iter().map(|(name, value)| ((*name).to_owned(), *value)));
        weapon_damage_total_row(
            weapon.base_dice.as_ref().map(|dice| dice.weapon_record_key.as_str()).unwrap_or(&weapon.weapon_item_id),
            weapon.base_dice.as_ref().map(|dice| dice.base_dice),
            weapon.str_modifier.as_ref().map(|part| (part.str_damage_modifier, format!("{:?}", part.wield_category))),
            weapon.weapon_enhancement.as_ref().map(|part| part.damage_bonus),
            Some(feat_row),
            &feats,
        )
    }

    /// Aldric's longsword (Strength 19, +4; one-handed in the primary hand; no `+N`; his feat
    /// damage row reads 0): the printed value is the die and the one signed sum, `1d8+4`.
    #[test]
    fn weapon_damage_total_of_aldrics_longsword_is_the_die_and_one_sum() {
        let sword = breakdown("Longsword (Base)", &[], &[], 4);
        let row = row_of(&sword, 0, &[]).expect("a weapon with dice has a total");
        let facets = sword.str_modifier.as_ref().unwrap().str_damage_modifier
            + sword.weapon_enhancement.as_ref().map_or(0, |part| part.damage_bonus);
        assert_eq!(row.id, "combat.weapon_damage_total.longsword");
        assert_eq!(weapon_feat_damage_row_id("Longsword (Base)"), "combat.weapon_damage_bonus.longsword");
        assert_eq!(row.value, facets);
        assert_eq!(row.value, 4);
        assert!(row.detail.starts_with("1d8+4:"), "{}", row.detail);
        assert!(row.detail.contains("Strength +4 (OneHanded WIELD)"), "{}", row.detail);
    }

    /// Every part sums: Strength +4, the sword's own `+1`, the feat row's Weapon Specialization
    /// `+2` and an item's `+3` -> `1d8+10`. The breakdown's own Weapon Specialization entry (`+2`
    /// on every weapon) is not added a second time. A negative sum keeps its sign (`1d8-1`); a
    /// zero sum prints the die alone.
    #[test]
    fn weapon_damage_total_sums_strength_enhancement_feats_and_items() {
        let sword = breakdown("Longsword (Base)", &["Special Ability ~ +1 ~ Weapon"], &["Weapon Specialization"], 4);
        assert_eq!(sword.feat_effects.iter().map(|feat| feat.damage_bonus).sum::<i16>(), 2, "{:?}", sword.feat_effects);
        let row = row_of(&sword, 2, &[("Gauntlet of Everything", 3)]).unwrap();
        assert_eq!(row.value, 10, "{}", row.detail);
        assert!(row.detail.starts_with("1d8+10:"), "{}", row.detail);
        assert!(row.detail.contains("feats naming this weapon +2") && row.detail.contains("Gauntlet of Everything +3"), "{}", row.detail);
        assert!(row_of(&breakdown("Longsword (Base)", &[], &[], -1), 0, &[]).unwrap().detail.starts_with("1d8-1:"));
        assert!(row_of(&breakdown("Longsword (Base)", &[], &[], 0), 0, &[]).unwrap().detail.starts_with("1d8:"));
    }

    /// A weapon the Core Rulebook table does not hold by its own name (`Dagger (Adamantine)`) has
    /// its feat damage row on the corpus path too, so its total holds Weapon Specialization
    /// (Dagger): `+2`, read from the base weapon the feat chose.
    #[test]
    fn weapon_damage_total_feat_row_of_a_variant_weapon() {
        let corpus = core_rulebook();
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:4\n\
             ability=strength:19\nability=dexterity:13\nability=constitution:14\nability=intelligence:14\n\
             ability=wisdom:12\nability=charisma:8\n",
        )
        .character_input
        .expect("the fixture loads");
        input.chosen.selected_feats = vec!["feat:weapon_specialization".to_owned()];
        input.chosen.selected_choices.push(crate::rules_core::character_input::SelectedChoice {
            choice_set_id: "choice:weapon_specialization_target".to_owned(),
            selection_id: "weapon:Dagger".to_owned(),
        });
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: "Dagger (Adamantine)".to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        }];
        let base = crate::rules_core::pilot_compute::compute_pilot_base_chassis(&input);
        let rows = crate::rules_core::pilot_compute_corpus::corpus_weapon_attack_rows(&base, &input, &corpus);
        let id = weapon_feat_damage_row_id("Dagger (Adamantine)");
        let row = rows.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("no {id} in {rows:#?}"));
        assert_eq!(row.value, 2, "{}", row.detail);
    }

    /// A weapon with no dice has no total row: absence, never `0`.
    #[test]
    fn weapon_damage_total_needs_dice() {
        assert_eq!(weapon_damage_total_row("Net (Base)", None, None, None, None, &[]), None);
    }

    /// The range increment is the record's own `RANGE:` (the dagger's 10 ft.), or its base item's
    /// for a variant that states none; a melee weapon has none.
    #[test]
    fn weapon_damage_total_range_increment_is_the_records() {
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("the converted package loads");
        let corpus = core_rulebook();
        assert_eq!(weapon_range_increment(package, &corpus, "Dagger (Base)"), Some(10));
        assert_eq!(weapon_range_increment(package, &corpus, "Dagger (Adamantine)"), Some(10));
        assert_eq!(weapon_range_increment(package, &corpus, "Longsword (Base)"), None);
    }
}

/// SD-41 E1.4: a carried (`SelectedInactive`) weapon gets a row from the carried view, marked
/// `in_hand: false`, with the same arithmetic as the weapon held in the main hand; the in-hand
/// view is unchanged and `Absent` weapons appear in neither.
#[cfg(test)]
mod carried_weapon_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::equipment_effects::compute_equipment_effects;
    use std::path::Path;

    type Resolver = fn(&CharacterInput, &SourcePackageContent, &EquipmentEffects, i16) -> Vec<WeaponDamageBreakdown>;

    fn select(item: &str, state: ActiveState, modifiers: &[&str]) -> EquipmentSelection {
        EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: state == ActiveState::EquippedActive,
            active_state: state,
            applied_modifiers: modifiers.iter().map(|m| (*m).to_owned()).collect(),
        }
    }

    /// The callers' shape: equipment effects over the in-hand selections only.
    fn rows(selections: Vec<EquipmentSelection>, resolve: Resolver) -> Vec<WeaponDamageBreakdown> {
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:3\n\
             ability=strength:19\nability=dexterity:13\nability=constitution:14\nability=intelligence:14\n\
             ability=wisdom:12\nability=charisma:8\n",
        )
        .character_input
        .expect("the fixture loads");
        input.chosen.selected_feats = vec!["Weapon Specialization".to_owned()];
        input.chosen.equipment_selections = selections;
        let held: Vec<EquipmentSelection> = input
            .chosen
            .equipment_selections
            .iter()
            .filter(|s| s.active_state == ActiveState::EquippedActive)
            .cloned()
            .collect();
        let effects = compute_equipment_effects(&held, &corpus);
        resolve(&input, &corpus, &effects, 4)
    }

    const PLUS_ONE: &[&str] = &["Special Ability ~ +1 ~ Weapon"];

    /// A carried `+1` longsword: one weapon row, `in_hand: false`, and every other field equal to the same
    /// sword held in the main hand (its `+1` reaches it through its own selection).
    #[test]
    fn carried_weapon_with_carried_gets_a_row_not_in_hand() {
        let carried = rows(vec![select("Longsword (Base)", ActiveState::SelectedInactive, PLUS_ONE)], |i, c, e, s| resolve_weapon_damage_breakdown_with_carried(i, c, e, s, &[], &[]));
        assert_eq!(carried.len(), 2, "the sword, then the Unarmed row (E1.5): {carried:#?}");
        assert!(!carried[0].in_hand);
        let enhancement = carried[0].weapon_enhancement.as_ref().expect("a weapon has an enhancement part");
        assert_eq!((enhancement.attack_bonus, enhancement.damage_bonus), (1, 1));

        let held = rows(vec![select("Longsword (Base)", ActiveState::EquippedActive, PLUS_ONE)], resolve_weapon_damage_breakdown);
        assert_eq!(held.len(), 1);
        assert!(held[0].in_hand);
        assert_eq!(WeaponDamageBreakdown { in_hand: true, ..carried[0].clone() }, held[0], "same arithmetic as in hand");
    }

    /// A copy made for a Large wielder rolls the Large die (1d8 -> 2d6), a Small one the Small die
    /// (1d6); a copy with no size rolls the record's. The progression, one step either way.
    #[test]
    fn carried_weapon_sized_copy_rolls_its_size_die() {
        use crate::rules_core::size::SizeCategory;
        let die = |count, die_size| DiceExpression { count, die_size };
        assert_eq!(weapon_damage_for_size(die(1, 8), SizeCategory::Large), Some(die(2, 6)));
        assert_eq!(weapon_damage_for_size(die(1, 8), SizeCategory::Small), Some(die(1, 6)));
        assert_eq!(weapon_damage_for_size(die(2, 6), SizeCategory::Small), Some(die(1, 10)));
        assert_eq!(weapon_damage_for_size(die(1, 12), SizeCategory::Large), Some(die(3, 6)));
        assert_eq!(weapon_damage_for_size(die(1, 8), SizeCategory::Medium), Some(die(1, 8)));
        assert_eq!(weapon_damage_for_size(die(1, 2), SizeCategory::Small), None, "a Small 1d2 deals 1, not a die");
        assert_eq!(weapon_damage_for_size(die(1, 8), SizeCategory::Huge), None);

        let swords = || vec![select("Longsword (Base)", ActiveState::SelectedInactive, &[]), select("Longsword (Base)", ActiveState::SelectedInactive, &[])];
        let dice = |rows: Vec<WeaponDamageBreakdown>| -> Vec<Option<DiceExpression>> {
            rows.iter().filter(|row| !row.unarmed).map(|row| row.base_dice.as_ref().map(|dice| dice.base_dice)).collect()
        };
        let sized = rows(swords(), |i, c, e, s| {
            let second = CopyKey { item_id: "Longsword (Base)".to_owned(), bonus: 0, ordinal: 1 };
            resolve_weapon_damage_breakdown_with_carried(i, c, e, s, &[], &[(second, SizeCategory::Large)])
        });
        assert_eq!(dice(sized), vec![Some(die(1, 8)), Some(die(2, 6))], "the second copy is the Large one");
    }

    /// SD-42 E4.2 (`decisions.md §6, §24`): a copy whose file writes its own die (a `.pcg` line's
    /// `_DAMAGE|2d4`) rolls that die, as written, whatever its record or its size says, and the
    /// engine's damage total prints it; the other copy keeps its record's 1d8. A die that does not
    /// read as dice leaves the die absent (never the record's) and keeps the words.
    #[test]
    fn copy_override_damage_die_prints_as_written() {
        use crate::rules_core::size::SizeCategory;
        let swords = || vec![select("Longsword (Base)", ActiveState::EquippedActive, &[]), select("Longsword (Base)", ActiveState::EquippedActive, &[])];
        let held = rows(swords(), |i, c, e, s| {
            let first = CopyKey { item_id: "Longsword (Base)".to_owned(), bonus: 0, ordinal: 0 };
            resolve_weapon_damage_breakdown_with_copies(i, c, e, s, &[], &[(first.clone(), SizeCategory::Large)], &[(first, "2d4".to_owned())], &[])
        });
        let dice: Vec<Option<DiceExpression>> = held.iter().filter(|row| !row.unarmed).map(|row| row.base_dice.as_ref().map(|dice| dice.base_dice)).collect();
        assert_eq!(dice, vec![Some(DiceExpression { count: 2, die_size: 4 }), Some(DiceExpression { count: 1, die_size: 8 })], "{held:#?}");
        assert_eq!((held[0].damage_override.as_deref(), held[1].damage_override.as_deref()), (Some("2d4"), None));
        assert_eq!(held[0].copy, Some(CopyKey { item_id: "Longsword (Base)".to_owned(), bonus: 0, ordinal: 0 }));
        let strength = held[0].str_modifier.as_ref().map(|part| (part.str_damage_modifier, "OneHanded".to_owned()));
        let total = weapon_damage_total_row("Longsword (Base)", held[0].base_dice.as_ref().map(|dice| dice.base_dice), strength, None, None, &[]).expect("a die, a total");
        assert!(total.detail.starts_with("2d4+4:"), "{}", total.detail);

        let words = rows(vec![select("Longsword (Base)", ActiveState::EquippedActive, &[])], |i, c, e, s| {
            let first = CopyKey { item_id: "Longsword (Base)".to_owned(), bonus: 0, ordinal: 0 };
            resolve_weapon_damage_breakdown_with_copies(i, c, e, s, &[], &[], &[(first, "1d6 fire".to_owned())], &[])
        });
        assert_eq!((words[0].base_dice.as_ref(), words[0].damage_override.as_deref()), (None, Some("1d6 fire")), "{words:#?}");
    }

    /// A copy whose file writes its die with a flat term (`_DAMAGE|1d6+3`, `1d4-1`) rolls the die and
    /// adds the term to its damage total; its base damage row prints the die as written.
    #[test]
    fn a_written_die_with_a_flat_term_rolls_the_die_and_adds_the_term() {
        let sword = || vec![select("Longsword (Base)", ActiveState::EquippedActive, &[])];
        let first = || CopyKey { item_id: "Longsword (Base)".to_owned(), bonus: 0, ordinal: 0 };
        let plus = rows(sword(), |i, c, e, s| resolve_weapon_damage_breakdown_with_copies(i, c, e, s, &[], &[], &[(CopyKey { item_id: "Longsword (Base)".to_owned(), bonus: 0, ordinal: 0 }, "1d6+3".to_owned())], &[]));
        let minus = rows(sword(), |i, c, e, s| resolve_weapon_damage_breakdown_with_copies(i, c, e, s, &[], &[], &[(CopyKey { item_id: "Longsword (Base)".to_owned(), bonus: 0, ordinal: 0 }, "1d4-1".to_owned())], &[]));
        assert_eq!(plus[0].copy, Some(first()));
        for (held, written, die, flat) in [(plus, "1d6+3", DiceExpression { count: 1, die_size: 6 }, 3_i16), (minus, "1d4-1", DiceExpression { count: 1, die_size: 4 }, -1)] {
            assert_eq!(held[0].base_dice.as_ref().map(|dice| dice.base_dice), Some(die), "{written}: {held:#?}");
            let strength = held[0].str_modifier.as_ref().map(|part| (part.str_damage_modifier, "OneHanded".to_owned()));
            let str_value = strength.as_ref().map_or(0, |(value, _)| *value);
            let bonuses: Vec<(String, i16)> = held[0].feat_effects.iter().map(|feat| (feat.feat_key.clone(), feat.damage_bonus)).collect();
            let total = weapon_damage_total_row("Longsword (Base)", Some(die), strength, None, None, &bonuses).expect("a die, a total");
            assert_eq!(total.value, str_value + flat, "{written}: {}", total.detail);
            let base = weapon_base_damage_row("longsword", &held[0]).expect("a base damage row");
            assert!(base.detail.starts_with(&format!("{written}:")), "{written}: {}", base.detail);
        }
    }

    /// SD-42 E4.2: with no override for a copy — none at all, or one naming another copy — the rows,
    /// the carried weight and the listed price are what they were.
    #[test]
    fn copy_override_absent_changes_nothing() {
        use crate::rules_core::encumbrance::{compute_encumbrance, compute_encumbrance_sized, copy_listed_copper};
        use crate::rules_core::size::SizeCategory;
        let loadout = || vec![select("Longsword (Base)", ActiveState::EquippedActive, PLUS_ONE), select("Dagger (Base)", ActiveState::SelectedInactive, &[])];
        let before = rows(loadout(), |i, c, e, s| resolve_weapon_damage_breakdown_with_carried(i, c, e, s, &[], &[]));
        let other = rows(loadout(), |i, c, e, s| {
            let elsewhere = CopyKey { item_id: "Longsword (Base)".to_owned(), bonus: 1, ordinal: 5 };
            resolve_weapon_damage_breakdown_with_copies(i, c, e, s, &[], &[], &[(elsewhere, "2d4".to_owned())], &[])
        });
        assert_eq!(other, before);
        assert!(before.iter().all(|row| row.damage_override.is_none()));

        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let elsewhere = CopyKey { item_id: "Dagger (Base)".to_owned(), bonus: 0, ordinal: 3 };
        let plain = compute_encumbrance(&loadout(), &corpus, 12, SizeCategory::Medium, &[], &[]);
        let named_elsewhere = compute_encumbrance_sized(&loadout(), &corpus, 12, SizeCategory::Medium, &[], &[], &[], &[(elsewhere, 0.25)], &[], None);
        assert_eq!(named_elsewhere, plain);
        assert_eq!(copy_listed_copper(Some(15.0), None, 1, 1), Some(crate::rules_core::money::gp_to_copper(15.0)));
    }

    /// The old entry point keeps its contract: in-hand weapons only, each `in_hand: true`.
    #[test]
    fn carried_weapon_old_entry_point_unchanged_in_hand_only() {
        let old = rows(
            vec![
                select("Longsword (Base)", ActiveState::EquippedActive, &[]),
                select("Dagger (Base)", ActiveState::SelectedInactive, &[]),
            ],
            resolve_weapon_damage_breakdown,
        );
        assert_eq!(old.iter().map(|row| (row.weapon_item_id.as_str(), row.in_hand)).collect::<Vec<_>>(), [("Longsword (Base)", true)]);
        assert!(rows(vec![select("Dagger (Base)", ActiveState::SelectedInactive, PLUS_ONE)], resolve_weapon_damage_breakdown).is_empty());
    }

    /// The carried view lists the in-hand rows first, byte-identical to the old entry point's, then
    /// the carried rows (input order within each group).
    #[test]
    fn carried_weapon_in_hand_rows_identical_between_entry_points() {
        let loadout = || {
            vec![
                select("Dagger (Base)", ActiveState::SelectedInactive, PLUS_ONE),
                select("Longsword (Base)", ActiveState::EquippedActive, PLUS_ONE),
                select("Breastplate (Base)", ActiveState::EquippedActive, &[]),
                select("Heavy Mace (Base)", ActiveState::EquippedActive, &[]),
            ]
        };
        let old = rows(loadout(), resolve_weapon_damage_breakdown);
        let new = rows(loadout(), |i, c, e, s| resolve_weapon_damage_breakdown_with_carried(i, c, e, s, &[], &[]));
        assert_eq!(old.len(), 2, "{old:#?}");
        assert_eq!(new.len(), 4, "the Unarmed row last (E1.5): {new:#?}");
        assert_eq!(new[..2], old[..]);
        assert_eq!((new[2].weapon_item_id.as_str(), new[2].in_hand), ("Dagger (Base)", false));
    }

    /// An `Absent` weapon has no row in either view; a carried non-weapon has none either (the carried view holds only its Unarmed row).
    #[test]
    fn carried_weapon_absent_has_no_row_in_either() {
        let loadout = || {
            vec![
                select("Longsword (Base)", ActiveState::Absent, PLUS_ONE),
                select("Breastplate (Base)", ActiveState::SelectedInactive, &[]),
            ]
        };
        assert!(rows(loadout(), resolve_weapon_damage_breakdown).is_empty());
        let carried = rows(loadout(), |i, c, e, s| resolve_weapon_damage_breakdown_with_carried(i, c, e, s, &[], &[]));
        assert!(carried.iter().all(|row| row.unarmed), "only the Unarmed row (E1.5): {carried:#?}");
    }
}

/// SD-41 E1.5: the carried view always ends with one Unarmed row, built from the Core Rulebook
/// `Unarmed Strike` record: `1d3` nonlethal for a Medium character, the record's die one step down
/// for a Small one, the monk's die when the character has monk levels, lethal with Improved Unarmed
/// Strike. Its attack and feat damage rows are the per-weapon melee path's over the same record.
#[cfg(test)]
mod unarmed_row_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::equipment_effects::compute_equipment_effects;
    use crate::rules_core::pilot_compute::{compute_pilot_base_chassis, unarmed_strike_combat_rows};
    use std::path::Path;

    fn input(race: &str, class: &str, feats: &[&str], selections: Vec<EquipmentSelection>) -> CharacterInput {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:{race}\nclass_level=class:{class}\n\
             ability=strength:19\nability=dexterity:13\nability=constitution:14\nability=intelligence:14\n\
             ability=wisdom:12\nability=charisma:8\n"
        ))
        .character_input
        .expect("the fixture loads");
        input.chosen.selected_feats = feats.iter().map(|feat| (*feat).to_owned()).collect();
        input.chosen.equipment_selections = selections;
        input
    }

    fn select(item: &str, state: ActiveState, modifiers: &[&str]) -> EquipmentSelection {
        EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: state == ActiveState::EquippedActive,
            active_state: state,
            applied_modifiers: modifiers.iter().map(|m| (*m).to_owned()).collect(),
        }
    }

    fn rows(input: &CharacterInput) -> Vec<WeaponDamageBreakdown> {
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let held: Vec<EquipmentSelection> = input
            .chosen
            .equipment_selections
            .iter()
            .filter(|s| s.active_state == ActiveState::EquippedActive)
            .cloned()
            .collect();
        let effects = compute_equipment_effects(&held, &corpus);
        resolve_weapon_damage_breakdown_with_carried(input, &corpus, &effects, 4, &[], &[])
    }

    fn unarmed(input: &CharacterInput) -> WeaponDamageBreakdown {
        let rows = rows(input);
        let last = rows.last().expect("the Unarmed row is always there").clone();
        assert!(last.unarmed && last.in_hand, "{last:#?}");
        assert_eq!(rows.iter().filter(|row| row.unarmed).count(), 1, "{rows:#?}");
        last
    }

    fn dice(row: &WeaponDamageBreakdown) -> Option<(u8, u8)> {
        row.base_dice.as_ref().map(|dice| (dice.base_dice.count, dice.base_dice.die_size))
    }

    /// Aldric (Human Fighter 3, Strength 19): a `+1` longsword in hand and a dagger carried, then the
    /// Unarmed row last: `1d3`, nonlethal, no share of the sword's `+1`; its attack row is base
    /// attack +3 and Strength +4; its damage total prints `1d3+4`. The old entry point has no
    /// Unarmed row.
    #[test]
    fn unarmed_row_is_last_and_nonlethal_for_aldric() {
        let aldric = input(
            "human",
            "fighter:3",
            &[],
            vec![
                select("Longsword (Base)", ActiveState::EquippedActive, &["Special Ability ~ +1 ~ Weapon"]),
                select("Dagger (Base)", ActiveState::SelectedInactive, &[]),
            ],
        );
        let all = rows(&aldric);
        assert_eq!(
            all.iter().map(|row| (row.weapon_item_id.as_str(), row.in_hand, row.unarmed)).collect::<Vec<_>>(),
            [("Longsword (Base)", true, false), ("Dagger (Base)", false, false), (UNARMED_STRIKE_ITEM_ID, true, true)]
        );
        let fist = unarmed(&aldric);
        assert!(fist.nonlethal);
        assert!(!all[0].nonlethal && !all[1].nonlethal);
        assert_eq!(dice(&fist), Some((1, 3)));
        assert_eq!(fist.weapon_enhancement.as_ref().map(|part| (part.attack_bonus, part.damage_bonus)), Some((0, 0)));

        let combat = unarmed_strike_combat_rows(&compute_pilot_base_chassis(&aldric), &aldric);
        let attack = combat.iter().find(|row| row.id == "combat.weapon_attack_bonus.unarmedstrike").expect("an attack row");
        assert_eq!(attack.value, 7, "{}", attack.detail);
        let key = fist.base_dice.as_ref().unwrap().weapon_record_key.clone();
        let feat_row = combat.iter().find(|row| row.id == weapon_feat_damage_row_id(&key)).map(|row| row.value);
        let total = weapon_damage_total_row(
            &key,
            fist.base_dice.as_ref().map(|dice| dice.base_dice),
            fist.str_modifier.as_ref().map(|part| (part.str_damage_modifier, format!("{:?}", part.wield_category))),
            fist.weapon_enhancement.as_ref().map(|part| part.damage_bonus),
            feat_row,
            &[],
        )
        .expect("the Unarmed row has dice");
        assert_eq!(total.id, "combat.weapon_damage_total.unarmedstrike");
        assert!(total.detail.starts_with("1d3+4:"), "{}", total.detail);

        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let effects = compute_equipment_effects(&aldric.chosen.equipment_selections[..1], &corpus);
        assert!(resolve_weapon_damage_breakdown(&aldric, &corpus, &effects, 4).iter().all(|row| !row.unarmed));
    }

    /// A Monk reads the monk's die by level (Medium: 1d8 at 4th, 2d6 at 12th) and is lethal
    /// (the Monk's Improved Unarmed Strike grant).
    #[test]
    fn unarmed_row_monk_progression_and_lethal() {
        let monk4 = unarmed(&input("human", "monk:4", &[], Vec::new()));
        assert_eq!(dice(&monk4), Some((1, 8)));
        assert!(!monk4.nonlethal);
        assert_eq!(dice(&unarmed(&input("human", "monk:12", &[], Vec::new()))), Some((2, 6)));
    }

    /// A Small character reads the record's die one size step down, `1d2`; a Small monk the
    /// monk's Small column (1d6 at 4th).
    #[test]
    fn unarmed_row_small_character_is_1d2() {
        let small = unarmed(&input("halfling", "fighter:1", &[], Vec::new()));
        assert_eq!(dice(&small), Some((1, 2)));
        assert!(small.nonlethal);
        assert_eq!(dice(&unarmed(&input("gnome", "monk:4", &[], Vec::new()))), Some((1, 6)));
    }

    /// Improved Unarmed Strike, chosen, makes the strike lethal and leaves the die; the Unchained
    /// Monk's grant does too.
    #[test]
    fn unarmed_row_improved_unarmed_strike_is_lethal() {
        let chosen = unarmed(&input("human", "fighter:3", &["Improved Unarmed Strike"], Vec::new()));
        assert!(!chosen.nonlethal);
        assert_eq!(dice(&chosen), Some((1, 3)));
        let unchained = unarmed(&input("human", "unchained_monk:1", &[], Vec::new()));
        assert!(!unchained.nonlethal);
        assert_eq!(dice(&unchained), Some((1, 6)));
    }
}

/// SD-41 E1.6 (`decisions.md §23, §30`): a weapon uses ammunition when its settled record (or the
/// record standing in for it) is a `Projectile`; `ammunition_carried` counts the pieces of carried
/// ammunition of the weapon's `CONTAINS` family, a copy without a quantity counting one bundle.
#[cfg(test)]
mod ammunition_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::equipment_effects::compute_equipment_effects;
    use crate::saved_character::equipment_sets::CopyKey;
    use std::path::Path;

    const FLIGHT_ARROWS: &str = "Arrows (Flight/20)";

    fn corpus() -> SourcePackageContent<'static> {
        let books = ["core_rulebook", "advanced_players_guide", "ultimate_equipment"];
        let dirs: Vec<String> = books.iter().map(|book| format!("data/corpus/{book}")).collect();
        let roots: Vec<BookCorpusRoot> =
            books.iter().zip(&dirs).map(|(book, dir)| BookCorpusRoot { book_id: book, dir: Path::new(dir) }).collect();
        load_equipment_corpus(&roots)
    }

    fn select(item: &str, state: ActiveState) -> EquipmentSelection {
        EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: state == ActiveState::EquippedActive,
            active_state: state,
            applied_modifiers: Vec::new(),
        }
    }

    /// Aldric's chassis (Human Fighter 3, Strength 19) holding `selections`, through the carried view.
    fn rows(selections: Vec<EquipmentSelection>, quantities: &[(CopyKey, u32)]) -> Vec<WeaponDamageBreakdown> {
        let corpus = corpus();
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:3\n\
             ability=strength:19\nability=dexterity:13\nability=constitution:14\nability=intelligence:14\n\
             ability=wisdom:12\nability=charisma:8\n",
        )
        .character_input
        .expect("the fixture loads");
        input.chosen.equipment_selections = selections;
        let held: Vec<EquipmentSelection> =
            input.chosen.equipment_selections.iter().filter(|s| s.active_state == ActiveState::EquippedActive).cloned().collect();
        let effects = compute_equipment_effects(&held, &corpus);
        resolve_weapon_damage_breakdown_with_carried(&input, &corpus, &effects, 4, quantities, &[])
    }

    /// A record that only names its `BASEITEM:` (`Flail (Heavy)` -> `Heavy Flail (Base)`, the record a
    /// PCGen import holds) wields, threatens and multiplies as its base, as its dice already do:
    /// the Weapons tab and the print read these facets, and Strength on damage follows the wield.
    #[test]
    fn variant_weapon_facets_follow_the_base_item() {
        let corpus = corpus();
        for (variant, base) in [("Flail (Heavy)", "Heavy Flail (Base)"), ("Battleaxe", "Battleaxe (Base)"), ("Gauntlet (Spiked)", "Spiked Gauntlet (Base)")] {
            let wield = |item: &str| resolve_str_damage_modifier(item, &corpus, 4, WeaponHandSlot::Primary).map(|row| (row.wield_category, row.str_damage_modifier));
            let range = |item: &str| resolve_critical_threat_range(item, &corpus).map(|row| row.critical_threat_range);
            let multiplier = |item: &str| resolve_critical_multiplier(item, &corpus).map(|row| row.critical_multiplier);
            assert!(wield(base).is_some() && range(base).is_some() && multiplier(base).is_some(), "{base} states every facet");
            assert_eq!(wield(variant), wield(base), "{variant} wields as {base}");
            assert_eq!(range(variant), range(base), "{variant} threatens as {base}");
            assert_eq!(multiplier(variant), multiplier(base), "{variant} multiplies as {base}");
        }
        assert_eq!(resolve_str_damage_modifier("Flail (Heavy)", &corpus, 4, WeaponHandSlot::Primary).map(|row| row.str_damage_modifier), Some(6), "two-handed: 1.5 x Str");
        // A ranged base states no wield (no Strength on its damage); its alias still threatens and multiplies as it.
        assert_eq!(resolve_critical_multiplier("Crossbow (Light)", &corpus).map(|row| row.critical_multiplier), Some(2));
    }

    fn row<'a>(rows: &'a [WeaponDamageBreakdown], item: &str) -> &'a WeaponDamageBreakdown {
        rows.iter().find(|row| row.weapon_item_id == item).unwrap_or_else(|| panic!("no row for {item}: {rows:#?}"))
    }

    /// Longbow, light crossbow, pistol and sling carry the `Projectile` type (the bow and crossbow
    /// through the base record they copy); a longsword does not.
    #[test]
    fn uses_ammunition_by_projectile_tag() {
        for (item, uses) in [("Longbow", true), ("Crossbow (Light)", true), ("Pistol", true), ("Sling", true), ("Longsword", false)] {
            let rows = rows(vec![select(item, ActiveState::EquippedActive)], &[]);
            assert_eq!(row(&rows, item).uses_ammunition, uses, "{item}");
        }
    }

    /// A thrown dagger or javelin and the Unarmed row use none, and count none even with arrows carried.
    #[test]
    fn uses_ammunition_thrown_and_unarmed_do_not() {
        let rows = rows(
            vec![
                select("Dagger", ActiveState::EquippedActive),
                select("Javelin", ActiveState::SelectedInactive),
                select(FLIGHT_ARROWS, ActiveState::SelectedInactive),
            ],
            &[],
        );
        for item in ["Dagger", "Javelin", UNARMED_STRIKE_ITEM_ID] {
            let row = row(&rows, item);
            assert_eq!((row.uses_ammunition, row.ammunition_carried), (false, 0), "{item}");
        }
    }

    /// Aldric with a longbow and 3 × "Arrow, Flight (20)" carried: 60 arrows. A copy given a piece
    /// quantity counts that; bolts (another family) and Not Carried arrows count nothing.
    #[test]
    fn uses_ammunition_carried_count_sums_bundles() {
        let loadout = || {
            vec![
                select("Longbow", ActiveState::EquippedActive),
                select(FLIGHT_ARROWS, ActiveState::SelectedInactive),
                select(FLIGHT_ARROWS, ActiveState::SelectedInactive),
                select(FLIGHT_ARROWS, ActiveState::EquippedActive),
                select(FLIGHT_ARROWS, ActiveState::Absent),
                select("Bolts (Crossbow/10)", ActiveState::SelectedInactive),
            ]
        };
        assert_eq!(row(&rows(loadout(), &[]), "Longbow").ammunition_carried, 60);
        let five = CopyKey { item_id: FLIGHT_ARROWS.to_owned(), bonus: 0, ordinal: 1 };
        assert_eq!(row(&rows(loadout(), &[(five, 5)]), "Longbow").ammunition_carried, 45, "20 + 5 + 20");
        let crossbow = rows(vec![select("Crossbow (Light)", ActiveState::EquippedActive), select(FLIGHT_ARROWS, ActiveState::SelectedInactive)], &[]);
        assert_eq!(row(&crossbow, "Crossbow (Light)").ammunition_carried, 0, "arrows are not bolts");
    }
}

/// The census of what changes a weapon's damage ability (`scripts/damage_ability_census.py`): each
/// rule the engine applies, one test each, read on the weapon's damage total row.
#[cfg(test)]
mod damage_ability_rule_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection, SelectedChoice};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::equipment_effects::compute_equipment_effects;
    use std::path::Path;

    /// Strength 10 (+0), Dexterity 22 (+6): a character for whom the swap shows.
    fn character(class_level: &str, feats: &[&str], choices: &[(&str, &str)], item: &str, modifiers: &[&str]) -> CharacterInput {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level={class_level}\n\
             ability=strength:10\nability=dexterity:22\nability=constitution:14\nability=intelligence:12\n\
             ability=wisdom:11\nability=charisma:18\n"
        ))
        .character_input
        .expect("the fixture loads");
        input.chosen.selected_feats = feats.iter().map(|feat| (*feat).to_owned()).collect();
        input.chosen.selected_choices =
            choices.iter().map(|(set, id)| SelectedChoice { choice_set_id: (*set).to_owned(), selection_id: (*id).to_owned() }).collect();
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: modifiers.iter().map(|m| (*m).to_owned()).collect(),
        }];
        input
    }

    /// The weapon's damage total row as the sheet sums it (feat row 0), with `die` the copy's own.
    fn total(input: &CharacterInput, die: Option<&str>) -> ComputationExplanation {
        let corpus = load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "ultimate_combat", dir: Path::new("data/corpus/ultimate_combat") },
        ]);
        let effects = compute_equipment_effects(&input.chosen.equipment_selections, &corpus);
        let selection = &input.chosen.equipment_selections[0];
        let copy = copy_keys([(selection.item_id.as_str(), 0)]).remove(0);
        let overrides: Vec<(CopyKey, String)> = die.map(|die| (copy, die.to_owned())).into_iter().collect();
        let weapon = resolve_weapon_damage_breakdown_with_copies(input, &corpus, &effects, 0, &[], &[], &overrides, &[]).remove(0);
        let bonuses: Vec<(String, i16)> = weapon.feat_effects.iter().map(|feat| (feat.feat_key.clone(), feat.damage_bonus)).collect();
        weapon_damage_total_row(
            weapon.base_dice.as_ref().map(|dice| dice.weapon_record_key.as_str()).unwrap_or(&weapon.weapon_item_id),
            weapon.base_dice.as_ref().map(|dice| dice.base_dice),
            weapon.str_modifier.as_ref().map(|part| (part.str_damage_modifier, format!("{:?}", part.wield_category))),
            weapon.weapon_enhancement.as_ref().map(|part| part.damage_bonus),
            Some(0),
            &bonuses,
        )
        .expect("a weapon with dice has a total")
    }

    const FIGHTER: &str = "class:fighter:6";
    const SLASHING_GRACE_LONGSWORD: [(&str, &str); 1] = [("choice:slashing_grace_target", "weapon:Longsword")];

    /// Slashing Grace: Dexterity in place of Strength on the chosen slashing weapon only.
    #[test]
    fn slashing_grace_adds_dexterity_in_place_of_strength_to_its_chosen_weapon() {
        let sword = total(&character(FIGHTER, &["Slashing Grace"], &SLASHING_GRACE_LONGSWORD, "Longsword (Base)", &[]), None);
        assert_eq!(sword.value, 6, "{}", sword.detail);
        assert!(sword.detail.contains("Slashing Grace"), "{}", sword.detail);
        let scimitar = total(&character(FIGHTER, &["Slashing Grace"], &SLASHING_GRACE_LONGSWORD, "Scimitar (Base)", &[]), None);
        assert_eq!(scimitar.value, 0, "not the chosen weapon: {}", scimitar.detail);
    }

    /// Fencing Grace: Dexterity in place of Strength with a rapier.
    #[test]
    fn fencing_grace_adds_dexterity_in_place_of_strength_to_a_rapier() {
        assert_eq!(total(&character(FIGHTER, &["Fencing Grace"], &[], "Rapier (Base)", &[]), None).value, 6);
        assert_eq!(total(&character(FIGHTER, &["Fencing Grace"], &[], "Longsword (Base)", &[]), None).value, 0);
    }

    /// Starry Grace: Dexterity in place of Strength with a starknife.
    #[test]
    fn starry_grace_adds_dexterity_in_place_of_strength_to_a_starknife() {
        assert_eq!(total(&character(FIGHTER, &["Starry Grace"], &[], "Starknife (Base)", &[]), None).value, 6);
        assert_eq!(total(&character(FIGHTER, &["Starry Grace"], &[], "Rapier (Base)", &[]), None).value, 0);
    }

    /// Dervish Dance: Dexterity in place of Strength with a scimitar.
    #[test]
    fn dervish_dance_adds_dexterity_in_place_of_strength_to_a_scimitar() {
        assert_eq!(total(&character(FIGHTER, &["Dervish Dance"], &[], "Scimitar (Base)", &[]), None).value, 6);
        assert_eq!(total(&character(FIGHTER, &["Dervish Dance"], &[], "Rapier (Base)", &[]), None).value, 0);
    }

    /// The agile weapon property: Dexterity in place of Strength on the weapon that carries it.
    #[test]
    fn agile_property_adds_dexterity_in_place_of_strength_to_its_weapon() {
        assert_eq!(total(&character(FIGHTER, &[], &[], "Longsword (Base)", &["Special Ability ~ Agile ~ Melee"]), None).value, 6);
    }

    /// Each swap is "may": a character whose Strength is the higher keeps Strength.
    #[test]
    fn a_damage_ability_swap_never_lowers_the_damage() {
        let mut input = character(FIGHTER, &["Fencing Grace"], &[], "Rapier (Base)", &[]);
        input.chosen.ability_scores.dexterity = 8;
        assert_eq!(total(&input, None).value, 0);
    }

    /// A swashbuckler 10 with Slashing Grace on her longsword, its die written `2d4`, Dexterity 22:
    /// Dexterity +6 in place of Strength +0, and Swashbuckler Weapon Training's +2, which reaches the
    /// longsword because Slashing Grace makes it a one-handed piercing weapon -> `2d4+8`.
    #[test]
    fn a_swashbucklers_slashing_grace_longsword_reads_its_die_plus_dexterity_and_weapon_training() {
        let input = character("class:swashbuckler:10", &["Slashing Grace"], &SLASHING_GRACE_LONGSWORD, "Longsword (Base)", &[]);
        let row = total(&input, Some("2d4"));
        assert!(row.detail.starts_with("2d4+8:"), "{}", row.detail);
        assert!(row.detail.contains("Swashbuckler Weapon Training"), "{}", row.detail);
        let fighter = total(&character(FIGHTER, &["Slashing Grace"], &SLASHING_GRACE_LONGSWORD, "Longsword (Base)", &[]), Some("2d4"));
        assert!(fighter.detail.starts_with("2d4+6:"), "no training without swashbuckler levels: {}", fighter.detail);
        let rapier = total(&character("class:swashbuckler:10", &[], &[], "Rapier (Base)", &[]), None);
        assert_eq!(rapier.value, 2, "a rapier is one-handed piercing: {}", rapier.detail);
        let scimitar = total(&character("class:swashbuckler:10", &[], &[], "Scimitar (Base)", &[]), None);
        assert_eq!(scimitar.value, 0, "a scimitar is slashing: {}", scimitar.detail);
    }

    /// `character` with one Class Features pick of `record_key` naming `target`.
    fn with_pick(mut input: CharacterInput, pool: &str, record_key: &str, target: &str) -> CharacterInput {
        input.chosen.ability_selections.push(crate::rules_core::character_input::AbilitySelection {
            subtab: "class_features".to_owned(),
            pool: pool.to_owned(),
            record_key: record_key.to_owned(),
            level: 5,
            target: Some(target.to_owned()),
        });
        input
    }

    const GUN_TRAINING_CHOICE: &str = "ultimate_combat:class_feature:gunslinger_gun_training_choice";
    const CROSSBOW_TRAINING: &str = "advanced_class_guide:class_feature:crossbow_training_selection";
    const FINESSE_TRAINING: &str = "pathfinder_unchained:class_feature:unchained_rogue_finesse_training_choice";

    /// Gun Training: Dexterity added to the damage of the firearm the pick names, not another.
    #[test]
    fn gun_training_adds_dexterity_to_the_chosen_firearms_damage() {
        let gunslinger = |item| with_pick(character("class:gunslinger:5", &[], &[], item, &[]), "gun_training_choice", GUN_TRAINING_CHOICE, "Pistol");
        let pistol = total(&gunslinger("Pistol"), None);
        assert_eq!(pistol.value, 6, "{}", pistol.detail);
        assert!(pistol.detail.contains("Gun Training"), "{}", pistol.detail);
        assert_eq!(total(&gunslinger("Musket"), None).value, 0, "not the chosen firearm");
    }

    /// Pistol Training (Pistolero, from gunslinger 5): Dexterity, +1 at 9, 13, 17, on a one-handed firearm.
    #[test]
    fn pistol_training_adds_dexterity_and_its_step_to_one_handed_firearms() {
        let pistolero = [("choice:archetype", "archetype:Gunslinger Archetype ~ Pistolero")];
        let pistol = total(&character("class:gunslinger:9", &[], &pistolero, "Pistol", &[]), None);
        assert_eq!(pistol.value, 7, "Dexterity +6 and +1 at 9th level: {}", pistol.detail);
        assert!(pistol.detail.contains("Pistol Training"), "{}", pistol.detail);
        assert_eq!(total(&character("class:gunslinger:9", &[], &pistolero, "Musket", &[]), None).value, 0, "a musket is two-handed");
        assert_eq!(total(&character("class:gunslinger:4", &[], &pistolero, "Pistol", &[]), None).value, 0, "from 5th level");
        assert_eq!(total(&character("class:gunslinger:9", &[], &[], "Pistol", &[]), None).value, 0, "a Pistolero's feature");
    }

    /// Musket Training (Musket Master, from gunslinger 5): Dexterity on a two-handed firearm.
    #[test]
    fn musket_training_adds_dexterity_to_two_handed_firearms() {
        let musket_master = [("choice:archetype", "ultimate_combat:class_feature:gunslinger_archetype_musket_master")];
        let musket = total(&character("class:gunslinger:5", &[], &musket_master, "Musket", &[]), None);
        assert_eq!(musket.value, 6, "{}", musket.detail);
        assert!(musket.detail.contains("Musket Training"), "{}", musket.detail);
        assert_eq!(total(&character("class:gunslinger:5", &[], &musket_master, "Pistol", &[]), None).value, 0, "a pistol is one-handed");
    }

    /// Crossbow Training: Dexterity added to the damage of the crossbow the pick names.
    #[test]
    fn crossbow_training_adds_dexterity_to_the_chosen_crossbows_damage() {
        let bolt_ace = |item| with_pick(character("class:gunslinger:5", &[], &[], item, &[]), "crossbow_training_selection", CROSSBOW_TRAINING, "Crossbow (Light)");
        let light = total(&bolt_ace("Crossbow (Light)"), None);
        assert_eq!(light.value, 6, "{}", light.detail);
        assert!(light.detail.contains("Crossbow Training"), "{}", light.detail);
        assert_eq!(total(&bolt_ace("Crossbow (Heavy)"), None).value, 0, "not the chosen crossbow");
    }

    /// Finesse Training (the Unchained Rogue's weapon choice): Dexterity in place of Strength on the chosen weapon.
    #[test]
    fn finesse_training_puts_dexterity_in_place_of_strength_on_the_chosen_weapon() {
        let rogue = |item| with_pick(character("class:unchained_rogue:3", &[], &[], item, &[]), "finesse_training_choice", FINESSE_TRAINING, "Rapier");
        let rapier = total(&rogue("Rapier (Base)"), None);
        assert_eq!(rapier.value, 6, "{}", rapier.detail);
        assert!(rapier.detail.contains("Finesse Training"), "{}", rapier.detail);
        assert_eq!(total(&rogue("Dagger (Base)"), None).value, 0, "not the chosen weapon");
    }

    /// The bow's damage total for a character of Strength modifier `strength`, its copy rated `rating`
    /// (the equipment-sets file's `EQMOD BOWSTR|n` line, read by [`composite_bow_rating`]).
    fn bow_total(input: &CharacterInput, strength: i16, rating: Option<i16>) -> ComputationExplanation {
        let corpus = load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "ultimate_equipment", dir: Path::new("data/corpus/ultimate_equipment") },
        ]);
        let effects = compute_equipment_effects(&input.chosen.equipment_selections, &corpus);
        let selection = &input.chosen.equipment_selections[0];
        let copy = copy_keys([(selection.item_id.as_str(), 0)]).remove(0);
        let ratings: Vec<(CopyKey, i16)> = rating.map(|rating| (copy, rating)).into_iter().collect();
        let weapon = resolve_weapon_damage_breakdown_with_copies(input, &corpus, &effects, strength, &[], &[], &[], &ratings).remove(0);
        let bonuses: Vec<(String, i16)> = weapon.feat_effects.iter().map(|feat| (feat.feat_key.clone(), feat.damage_bonus)).collect();
        weapon_damage_total_row(
            &weapon.weapon_item_id,
            weapon.base_dice.as_ref().map(|dice| dice.base_dice),
            weapon.str_modifier.as_ref().map(|part| (part.str_damage_modifier, format!("{:?}", part.wield_category))),
            weapon.weapon_enhancement.as_ref().map(|part| part.damage_bonus),
            Some(0),
            &bonuses,
        )
        .expect("a bow has dice")
    }

    /// Composite Bow Strength Rating (CRB p.147, `MIN(%CHOICE,STR)`): a composite longbow (+2) adds
    /// Strength up to its rating, and a Strength penalty in full; a copy with no rating adds nothing.
    #[test]
    fn a_composite_bows_rating_caps_the_strength_it_adds_to_damage() {
        let bow = character(FIGHTER, &[], &[], "Longbow (Composite)", &[]);
        let strong = bow_total(&bow, 4, Some(2));
        assert_eq!(strong.value, 2, "{}", strong.detail);
        assert!(strong.detail.contains("Composite Bow Strength Rating"), "{}", strong.detail);
        assert_eq!(bow_total(&bow, 1, Some(2)).value, 1, "Strength below the rating");
        assert_eq!(bow_total(&bow, -1, Some(2)).value, -1, "a penalty applies in full");
        assert_eq!(bow_total(&bow, 4, None).value, 0, "no rating on the copy");
    }

    /// Adaptive (UE): the bow is rated at its wielder's Strength, whatever rating the copy states.
    #[test]
    fn an_adaptive_bow_adds_the_wielders_strength_to_damage() {
        let bow = character(FIGHTER, &[], &[], "Longbow (Composite)", &["Special Ability ~ Adaptive ~ Ranged"]);
        let row = bow_total(&bow, 4, Some(2));
        assert_eq!(row.value, 4, "{}", row.detail);
        assert!(row.detail.contains("Adaptive"), "{}", row.detail);
    }

    /// The rating as the equipment-sets file keeps it: PCGen's short key or its catalog key, `+` or not.
    #[test]
    fn composite_bow_rating_reads_the_copys_bowstr_line() {
        let lines = |line: &str| vec![line.to_owned()];
        assert_eq!(composite_bow_rating(&lines("EQMOD BOWSTR|+2")), Some(2));
        assert_eq!(composite_bow_rating(&lines("EQMOD BOWSTR|5")), Some(5));
        assert_eq!(composite_bow_rating(&lines("EQMOD Special Quality ~ Composite Bow Strength Rating|3")), Some(3));
        assert_eq!(composite_bow_rating(&lines("Keen edge")), None);
        assert_eq!(composite_bow_rating(&lines("EQMOD BOWSTR")), None, "no rating stated");
    }

    /// CRB Chapter 8, Strength Bonus: a bow that adds no Strength (a longbow, a composite bow with no
    /// rating) still takes a Strength penalty (`min(STR,0)`); a bonus it does not add.
    #[test]
    fn a_plain_bow_takes_the_wielders_strength_penalty_on_damage() {
        let longbow = character(FIGHTER, &[], &[], "Longbow", &[]);
        let weak = bow_total(&longbow, -1, None);
        assert_eq!(weak.value, -1, "{}", weak.detail);
        assert!(weak.detail.contains("Strength penalty -1"), "{}", weak.detail);
        assert_eq!(bow_total(&longbow, 3, None).value, 0, "a plain bow adds no bonus");
        let composite = character(FIGHTER, &[], &[], "Longbow (Composite)", &[]);
        assert_eq!(bow_total(&composite, -2, None).value, -2, "a composite bow with no rating");
        assert_eq!(bow_total(&composite, -1, Some(2)).value, -1, "the rating's term holds the penalty once");
    }

    /// A sling adds Strength to its damage as a thrown weapon does (`BONUS:WEAPON|DAMAGE|STR`), a
    /// bonus and a penalty alike.
    #[test]
    fn a_sling_adds_the_wielders_strength_to_damage() {
        let sling = character(FIGHTER, &[], &[], "Sling", &[]);
        let row = bow_total(&sling, 2, None);
        assert_eq!(row.value, 2, "{}", row.detail);
        assert!(row.detail.contains("Sling: Strength +2"), "{}", row.detail);
        assert_eq!(bow_total(&sling, -1, None).value, -1);
    }

    /// The rating's attack half (`BONUS:WEAPON|TOHIT|-2|PREVARGT:%CHOICE,STR`, CRB p.147): -2 to hit
    /// while the wielder's Strength modifier is under the rating; nothing at or over it, or unrated.
    #[test]
    fn a_composite_bow_rated_over_the_wielders_strength_is_minus_two_to_hit() {
        let (value, words) = composite_bow_attack_penalty(Some(4), 2).expect("Strength +2 under +4");
        assert_eq!(value, -2);
        assert!(words.contains("Composite Bow Strength Rating"), "{words}");
        assert_eq!(composite_bow_attack_penalty(Some(2), 2), None);
        assert_eq!(composite_bow_attack_penalty(Some(2), 4), None);
        assert_eq!(composite_bow_attack_penalty(None, -3), None);
    }

    const IMPROVED_CRITICAL_LONGSWORD: [(&str, &str); 1] = [("choice:improved_critical_target", "weapon:Longsword")];
    const KEEN: &str = "Special Ability ~ Keen ~ Weapon";

    /// The weapon row's critical (the tab's and the printed sheet's), the copy's die written `2d4`.
    fn critical(input: &CharacterInput) -> (Option<(u8, u8)>, Option<u8>) {
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let effects = compute_equipment_effects(&input.chosen.equipment_selections, &corpus);
        let selection = &input.chosen.equipment_selections[0];
        let copy = copy_keys([(selection.item_id.as_str(), 0)]).remove(0);
        let weapon = resolve_weapon_damage_breakdown_with_copies(input, &corpus, &effects, 0, &[], &[], &[(copy, "2d4".to_owned())], &[]).remove(0);
        (weapon.critical_threat_range.map(|range| range.critical_threat_range), weapon.critical_multiplier.map(|m| m.critical_multiplier))
    }

    /// Improved Critical doubles the threat range of the weapon it names on the weapon row itself:
    /// a longsword copy reads `17-20` x2; a weapon it does not name keeps its own range.
    #[test]
    fn improved_critical_doubles_the_threat_range_of_its_chosen_weapon() {
        let sword = character(FIGHTER, &["Improved Critical"], &IMPROVED_CRITICAL_LONGSWORD, "Longsword (Base)", &[]);
        assert_eq!(critical(&sword), (Some((17, 20)), Some(2)));
        let scimitar = character(FIGHTER, &["Improved Critical"], &IMPROVED_CRITICAL_LONGSWORD, "Scimitar (Base)", &[]);
        assert_eq!(critical(&scimitar), (Some((18, 20)), Some(2)), "not the chosen weapon");
    }

    /// Improved Critical (Longbow) reaches the composite longbow, whose proficiency is the longbow
    /// (PCGen `Composite Longbow (Base)` `PROFICIENCY:WEAPON|Longbow`); worn Bracers of Falcon's Aim
    /// grant Improved Critical with the light crossbow among its targets (APG Aspect of the Falcon),
    /// stowed ones nothing.
    #[test]
    fn improved_critical_reaches_a_weapon_by_its_proficiency_and_by_a_worn_items_grant() {
        let longbow = [("choice:improved_critical_target", "weapon:Longbow")];
        let composite = character(FIGHTER, &["Improved Critical"], &longbow, "Longbow (Composite)", &[]);
        assert_eq!(critical(&composite).0, Some((19, 20)), "the composite longbow is a longbow");
        let mut crossbow = character(FIGHTER, &[], &[], "Crossbow (Light)", &[]);
        assert_eq!(critical(&crossbow).0, Some((19, 20)), "no feat, no bracers");
        crossbow.chosen.equipment_selections.push(EquipmentSelection {
            item_id: "item:bracers_of_falcon_s_aim".to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        });
        assert_eq!(critical(&crossbow).0, Some((17, 20)), "the worn bracers' Improved Critical");
        crossbow.chosen.equipment_selections[1].active_state = ActiveState::SelectedInactive;
        assert_eq!(critical(&crossbow).0, Some((19, 20)), "stowed bracers grant nothing");
    }

    /// Keen doubles the threat range; with Improved Critical as well it is still doubled once.
    #[test]
    fn keen_doubles_the_threat_range_and_never_stacks_with_improved_critical() {
        assert_eq!(critical(&character(FIGHTER, &[], &[], "Longsword (Base)", &[KEEN])), (Some((17, 20)), Some(2)));
        let both = character(FIGHTER, &["Improved Critical"], &IMPROVED_CRITICAL_LONGSWORD, "Longsword (Base)", &[KEEN]);
        assert_eq!(critical(&both), (Some((17, 20)), Some(2)), "one doubling, not two");
    }

    /// Every weapon has a threat range row: a weapon outside the feat table (a variant) as a table
    /// weapon does, and keen on a table weapon widens its row.
    #[test]
    fn every_weapon_has_a_threat_range_row_with_improved_critical_or_keen() {
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let row = |input: &CharacterInput, weapon: &str| {
            let base = crate::rules_core::pilot_compute::compute_pilot_base_chassis(input);
            let mut rows = crate::rules_core::pilot_compute::per_weapon_combat_rows(&base, input);
            rows.extend(crate::rules_core::pilot_compute_corpus::corpus_weapon_attack_rows(&base, input, &corpus));
            let id = format!("combat.weapon_threat_range_low.{}", normalize_weapon_identity(weapon));
            rows.into_iter().find(|row| row.id == id).unwrap_or_else(|| panic!("no {id}"))
        };
        let dagger = character(FIGHTER, &["Improved Critical"], &[("choice:improved_critical_target", "weapon:Dagger")], "Dagger (Adamantine)", &[]);
        let dagger_row = row(&dagger, "Dagger (Adamantine)");
        assert_eq!(dagger_row.value, 17, "{}", dagger_row.detail);
        assert!(dagger_row.detail.contains("Improved Critical"), "{}", dagger_row.detail);
        assert_eq!(row(&character(FIGHTER, &[], &[], "Dagger (Adamantine)", &[]), "Dagger (Adamantine)").value, 19);
        let keen_sword = row(&character(FIGHTER, &[], &[], "Longsword (Base)", &[KEEN]), "Longsword");
        assert_eq!(keen_sword.value, 17, "{}", keen_sword.detail);
    }

    /// Swashbuckler Weapon Training gives the benefit of Improved Critical with the weapons it
    /// reaches: a Swashbuckler 10's longsword under Slashing Grace (its die written `2d4`) reads
    /// `17-20` x2 on the weapon row and its threat range row; a Swashbuckler 4 has no training yet; a
    /// scimitar it does not reach keeps its range.
    #[test]
    fn swashbuckler_weapon_training_doubles_the_threat_range_of_the_weapons_it_reaches() {
        let swashbuckler = character("class:swashbuckler:10", &["Slashing Grace"], &SLASHING_GRACE_LONGSWORD, "Longsword (Base)", &[]);
        assert_eq!(critical(&swashbuckler), (Some((17, 20)), Some(2)));
        let base = crate::rules_core::pilot_compute::compute_pilot_base_chassis(&swashbuckler);
        let rows = crate::rules_core::pilot_compute::per_weapon_combat_rows(&base, &swashbuckler);
        let threat = rows.iter().find(|row| row.id == "combat.weapon_threat_range_low.longsword").expect("the threat range row");
        assert_eq!(threat.value, 17, "{}", threat.detail);
        assert!(threat.detail.contains("Swashbuckler Weapon Training"), "{}", threat.detail);
        let fourth = character("class:swashbuckler:4", &["Slashing Grace"], &SLASHING_GRACE_LONGSWORD, "Longsword (Base)", &[]);
        assert_eq!(critical(&fourth), (Some((19, 20)), Some(2)), "no training before 5th level");
        assert_eq!(critical(&character("class:swashbuckler:10", &[], &[], "Scimitar (Base)", &[])), (Some((18, 20)), Some(2)));
    }
}

/// The census of what changes a weapon's attack ability (`scripts/damage_ability_census.py`, the
/// rules [`ATTACK_ABILITY_RULES`] applies) and Swashbuckler Weapon Training's attack half: one test
/// each, read on the weapon's attack row (`combat.weapon_attack_bonus.<weapon>`) as the sheet reads it.
#[cfg(test)]
mod attack_ability_rule_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, CharacterClassLevel, EquipmentSelection, SelectedChoice};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::pilot_compute::compute_pilot_base_chassis;
    use std::path::Path;

    /// A Dwarf (no floating ability bonus) of `class_level` with Strength 10 (+0), Dexterity 22 (+6),
    /// Wisdom 10 (+0), holding `item` in hand.
    fn character(class_level: &str, item: &str) -> CharacterInput {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:dwarf\nclass_level={class_level}\n\
             ability=strength:10\nability=dexterity:22\nability=constitution:14\nability=intelligence:12\n\
             ability=wisdom:10\nability=charisma:18\n"
        ))
        .character_input
        .expect("the fixture loads");
        input.chosen.selected_feats.clear();
        input.chosen.selected_choices.clear();
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        }];
        input
    }

    fn with_archetype(mut input: CharacterInput, record: &str) -> CharacterInput {
        input.chosen.selected_choices.push(SelectedChoice { choice_set_id: "choice:archetype".to_owned(), selection_id: record.to_owned() });
        input
    }

    fn with_pick(mut input: CharacterInput, record_key: &str) -> CharacterInput {
        input.chosen.ability_selections.push(crate::rules_core::character_input::AbilitySelection {
            subtab: "class_features".to_owned(),
            pool: "class_features".to_owned(),
            record_key: record_key.to_owned(),
            level: 1,
            target: None,
        });
        input
    }

    /// The attack row of the character's weapon: the table path's, else the corpus path's.
    fn attack(input: &CharacterInput) -> ComputationExplanation {
        let corpus = load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "ultimate_equipment", dir: Path::new("data/corpus/ultimate_equipment") },
        ]);
        let base = compute_pilot_base_chassis(input);
        let mut rows = crate::rules_core::pilot_compute::per_weapon_combat_rows(&base, input);
        rows.extend(crate::rules_core::pilot_compute_corpus::corpus_weapon_attack_rows(&base, input, &corpus));
        let id = format!("combat.weapon_attack_bonus.{}", normalize_weapon_identity(&input.chosen.equipment_selections[0].item_id));
        rows.into_iter().find(|row| row.id == id).unwrap_or_else(|| panic!("no {id}"))
    }

    /// What one ability's score moving from 10 to `score` adds to the attack row: the share of that
    /// ability in the attack roll.
    fn share(input: &CharacterInput, set: fn(&mut CharacterInput, i16), score: i16) -> i16 {
        let (mut low, mut high) = (input.clone(), input.clone());
        set(&mut low, 10);
        set(&mut high, score);
        attack(&high).value - attack(&low).value
    }
    fn dexterity(input: &mut CharacterInput, score: i16) {
        input.chosen.ability_scores.dexterity = score;
    }
    fn wisdom(input: &mut CharacterInput, score: i16) {
        input.chosen.ability_scores.wisdom = score;
    }
    fn strength(input: &mut CharacterInput, score: i16) {
        input.chosen.ability_scores.strength = score;
    }

    const INSPIRED_BLADE: &str = "advanced_class_guide:class_feature:swashbuckler_archetype_inspired_blade";
    const MUSKETEER: &str = "advanced_class_guide:class_feature:swashbuckler_archetype_musketeer";
    const PICAROON: &str = "advanced_class_guide:class_feature:swashbuckler_archetype_picaroon";
    const DARING_CHAMPION: &str = "advanced_class_guide:class_feature:cavalier_archetype_daring_champion";
    const ZEN_ARCHER: &str = "advanced_players_guide:class_feature:monk_archetype_zen_archer";

    /// Swashbuckler Finesse: Dexterity on the attack with a light or one-handed piercing melee weapon,
    /// and with a longsword Slashing Grace makes one; not a longsword without it; not for an
    /// archetype that replaces it (Inspired Blade).
    #[test]
    fn swashbuckler_finesse_puts_dexterity_on_a_piercing_melee_weapons_attack() {
        let rapier = attack(&character("class:swashbuckler:1", "Rapier (Base)"));
        assert_eq!(share(&character("class:swashbuckler:1", "Rapier (Base)"), dexterity, 22), 6, "{}", rapier.detail);
        assert!(rapier.detail.contains("Swashbuckler Finesse"), "{}", rapier.detail);
        assert_eq!(share(&character("class:swashbuckler:1", "Longsword (Base)"), dexterity, 22), 0);
        let mut graced = character("class:swashbuckler:1", "Longsword (Base)");
        graced.chosen.selected_feats.push("Slashing Grace".to_owned());
        graced.chosen.selected_choices.push(SelectedChoice { choice_set_id: "choice:slashing_grace_target".to_owned(), selection_id: "weapon:Longsword".to_owned() });
        assert_eq!(share(&graced, dexterity, 22), 6, "{}", attack(&graced).detail);
        let inspired = with_archetype(character("class:swashbuckler:1", "Dagger (Base)"), INSPIRED_BLADE);
        assert_eq!(share(&inspired, dexterity, 22), 0, "Inspired Blade replaces Swashbuckler Finesse");
        assert_eq!(share(&character("class:fighter:1", "Rapier (Base)"), dexterity, 22), 0);
    }

    /// Champion's Finesse (daring champion): Dexterity on a piercing melee weapon's attack.
    #[test]
    fn champions_finesse_puts_dexterity_on_a_piercing_melee_weapons_attack() {
        let champion = with_archetype(character("class:cavalier:1", "Rapier (Base)"), DARING_CHAMPION);
        assert_eq!(share(&champion, dexterity, 22), 6, "{}", attack(&champion).detail);
        assert!(attack(&champion).detail.contains("Champion's Finesse"));
        assert_eq!(share(&character("class:cavalier:1", "Rapier (Base)"), dexterity, 22), 0);
    }

    /// Inspired Finesse (inspired blade): Dexterity on a rapier's attack, not a dagger's.
    #[test]
    fn inspired_finesse_puts_dexterity_on_a_rapiers_attack() {
        let blade = with_archetype(character("class:swashbuckler:1", "Rapier (Base)"), INSPIRED_BLADE);
        assert_eq!(share(&blade, dexterity, 22), 6, "{}", attack(&blade).detail);
        assert!(attack(&blade).detail.contains("Inspired Finesse"));
    }

    /// Musketeer Instruction (musketeer): Dexterity on a rapier's attack, not a dagger's.
    #[test]
    fn musketeer_instruction_puts_dexterity_on_a_rapiers_attack() {
        let musketeer = with_archetype(character("class:swashbuckler:1", "Rapier (Base)"), MUSKETEER);
        assert_eq!(share(&musketeer, dexterity, 22), 6, "{}", attack(&musketeer).detail);
        assert!(attack(&musketeer).detail.contains("Musketeer Instruction"));
        assert_eq!(share(&with_archetype(character("class:swashbuckler:1", "Dagger (Base)"), MUSKETEER), dexterity, 22), 0);
    }

    /// Two-Weapon Finesse (picaroon): Dexterity on a piercing melee weapon's attack.
    #[test]
    fn two_weapon_finesse_puts_dexterity_on_a_piercing_melee_weapons_attack() {
        let picaroon = with_archetype(character("class:swashbuckler:1", "Dagger (Base)"), PICAROON);
        assert_eq!(share(&picaroon, dexterity, 22), 6, "{}", attack(&picaroon).detail);
        assert!(attack(&picaroon).detail.contains("Two-Weapon Finesse"));
    }

    /// Classically Trained (Westcrown Devil): Dexterity on a longsword's attack.
    #[test]
    fn classically_trained_puts_dexterity_on_a_longswords_attack() {
        let devil = character("class:codex_named_unit_class_adventurers_guide_ag_classes_lst_474:1", "Longsword (Base)");
        assert_eq!(share(&devil, dexterity, 22), 6, "{}", attack(&devil).detail);
        assert!(attack(&devil).detail.contains("Classically Trained"));
        assert_eq!(share(&character("class:codex_named_unit_class_adventurers_guide_ag_classes_lst_474:1", "Scimitar (Base)"), dexterity, 22), 0);
    }

    /// Sabre Fighting (Red Mantis Assassin): Dexterity on a sawtooth sabre's attack.
    #[test]
    fn sabre_fighting_puts_dexterity_on_a_sawtooth_sabres_attack() {
        let mantis = character("class:codex_named_unit_class_adventurers_guide_ag_classes_lst_325:1", "Sawtooth Sabre");
        assert_eq!(share(&mantis, dexterity, 22), 6, "{}", attack(&mantis).detail);
        assert!(attack(&mantis).detail.contains("Sabre Fighting"));
        assert_eq!(share(&character("class:fighter:1", "Sawtooth Sabre"), dexterity, 22), 0);
    }

    /// Zen Archery (zen archer, from 3rd level): Wisdom in place of Dexterity on a bow's attack when
    /// higher. Dexterity 12 (+1): Wisdom 20 (+5) reads 4 more than Wisdom 10.
    #[test]
    fn zen_archery_puts_wisdom_on_a_bows_attack() {
        let archer = |level: &str| {
            let mut input = with_archetype(character(level, "Longbow (Base)"), ZEN_ARCHER);
            input.chosen.ability_scores.dexterity = 12;
            input
        };
        assert_eq!(share(&archer("class:monk:3"), wisdom, 20), 4, "{}", attack(&archer("class:monk:3")).detail);
        assert!(attack(&{ let mut a = archer("class:monk:3"); a.chosen.ability_scores.wisdom = 20; a }).detail.contains("Zen Archery"));
        assert_eq!(share(&archer("class:monk:2"), wisdom, 20), 0, "from 3rd level");
    }

    /// Furious Huntress (a sanguine angel's discipline): Strength in place of Dexterity on a bow's
    /// attack when higher. Dexterity 12 (+1): Strength 20 (+5) reads 4 more than Strength 10.
    #[test]
    fn furious_huntress_puts_strength_on_a_bows_attack() {
        let angel = |picked: bool| {
            let mut input = character("class:sanguine_angel:1", "Longbow (Base)");
            input.chosen.ability_scores.dexterity = 12;
            if picked {
                input = with_pick(input, "adventurers_guide:class_feature:sanguine_angel_discipline_furious_huntress");
            }
            input
        };
        assert_eq!(share(&angel(true), strength, 20), 4, "{}", attack(&angel(true)).detail);
        assert_eq!(share(&angel(false), strength, 20), 0);
    }

    /// Replace All with Wisdom (a sensei's Insightful Strike pick): Wisdom on a monk weapon's attack
    /// when higher, not a longsword's. Dexterity 10 here: Wisdom 20 adds its +5.
    #[test]
    fn replace_all_with_wisdom_puts_wisdom_on_a_monk_weapons_attack() {
        let sensei = |item: &str| {
            let mut input = with_pick(character("class:monk:2", item), "ultimate_combat:class_feature:replace_all_with_wisdom");
            input.chosen.ability_scores.dexterity = 10;
            input
        };
        assert_eq!(share(&sensei("Kama (Base)"), wisdom, 20), 5, "{}", attack(&sensei("Kama (Base)")).detail);
        assert_eq!(share(&sensei("Longsword (Base)"), wisdom, 20), 0);
    }

    /// Dervish Dance's attack half: Dexterity on a scimitar's attack, not a rapier's.
    #[test]
    fn dervish_dance_puts_dexterity_on_a_scimitars_attack() {
        let dancer = |item: &str| {
            let mut input = character("class:fighter:1", item);
            input.chosen.selected_feats.push("Dervish Dance".to_owned());
            input
        };
        assert_eq!(share(&dancer("Scimitar (Base)"), dexterity, 22), 6, "{}", attack(&dancer("Scimitar (Base)")).detail);
        assert!(attack(&dancer("Scimitar (Base)")).detail.contains("Dervish Dance"));
        assert_eq!(share(&dancer("Rapier (Base)"), dexterity, 22), 0);
    }

    /// Swashbuckler Weapon Training's attack half: a swashbuckler 10's rapier reads base attack,
    /// Dexterity (Swashbuckler Finesse) and +2; a scimitar it does not reach takes none.
    #[test]
    fn swashbuckler_weapon_training_adds_to_the_attack_of_the_weapons_it_reaches() {
        let input = character("class:swashbuckler:10", "Rapier (Base)");
        let base = compute_pilot_base_chassis(&input);
        let rapier = attack(&input);
        assert_eq!(rapier.value, base.base_attack_bonus + 6 + 2, "{}", rapier.detail);
        assert!(rapier.detail.contains("Swashbuckler Weapon Training"), "{}", rapier.detail);
        let scimitar = attack(&character("class:swashbuckler:10", "Scimitar (Base)"));
        assert!(!scimitar.detail.contains("Swashbuckler Weapon Training"), "{}", scimitar.detail);
    }

    /// The card's figure: a swashbuckler 10 (with a fighter level: base attack +11) with Slashing
    /// Grace on a masterwork longsword, Dexterity 22: base attack +11, Dexterity +6 (Swashbuckler
    /// Finesse, the longsword made one-handed piercing), Weapon Training +2, masterwork +1 = +20.
    /// The masterwork +1 is the copy's `weapon_enhancement` the sheet adds to the row.
    #[test]
    fn a_swashbucklers_slashing_grace_masterwork_longsword_reads_plus_twenty() {
        let mut input = character("class:swashbuckler:10", "Longsword (Base)");
        input.chosen.class_levels.push(CharacterClassLevel { class_id: "class:fighter".to_owned(), level: 1 });
        input.chosen.selected_feats.push("Slashing Grace".to_owned());
        input.chosen.selected_choices.push(SelectedChoice { choice_set_id: "choice:slashing_grace_target".to_owned(), selection_id: "weapon:Longsword".to_owned() });
        input.chosen.equipment_selections[0].applied_modifiers = vec!["Special Quality ~ Masterwork ~ Weapon".to_owned()];
        assert_eq!(compute_pilot_base_chassis(&input).base_attack_bonus, 11);
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let effects = crate::rules_core::equipment_effects::compute_equipment_effects(&input.chosen.equipment_selections, &corpus);
        let masterwork = resolve_weapon_damage_breakdown(&input, &corpus, &effects, 0)[0].weapon_enhancement.as_ref().map_or(0, |part| part.attack_bonus);
        assert_eq!(masterwork, 1);
        let row = attack(&input);
        assert_eq!(row.value + masterwork, 20, "{}", row.detail);
    }

    /// The attack row of a weapon from Ultimate Psionics (a mind blade) or the Core Rulebook.
    fn psionic_attack(input: &CharacterInput) -> ComputationExplanation {
        let corpus = load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "ultimate_psionics", dir: Path::new("data/corpus/ultimate_psionics") },
        ]);
        let base = compute_pilot_base_chassis(input);
        let mut rows = crate::rules_core::pilot_compute::per_weapon_combat_rows(&base, input);
        rows.extend(crate::rules_core::pilot_compute_corpus::corpus_weapon_attack_rows(&base, input, &corpus));
        let id = format!("combat.weapon_attack_bonus.{}", normalize_weapon_identity(&input.chosen.equipment_selections[0].item_id));
        rows.into_iter().find(|row| row.id == id).unwrap_or_else(|| panic!("no {id}"))
    }

    /// Mind Blade Finesse: Dexterity (+6) in place of Strength on a mind blade's attack, not on a
    /// longsword's. Focused Offense: Wisdom (+4) in place of Strength on a melee attack, a mind
    /// blade's or a longsword's, printed as the rule of a psionically focused soulknife.
    #[test]
    fn mind_blade_finesse_and_focused_offense_change_a_soulknifes_melee_attack_ability() {
        const FINESSE: &str = "ultimate_psionics:class_feature:blade_skill_mind_blade_finesse";
        const FOCUSED: &str = "ultimate_psionics:class_feature:blade_skill_focused_offense";
        let blade = "Mind Blade (One-Handed Slashing)";
        let plain = psionic_attack(&character("class:soulknife:1", blade));
        let finesse = psionic_attack(&with_pick(character("class:soulknife:1", blade), FINESSE));
        assert_eq!(finesse.value - plain.value, 6, "{}", finesse.detail);
        assert!(finesse.detail.contains("Mind Blade Finesse"), "{}", finesse.detail);
        let sword = |pick: &str| psionic_attack(&with_pick(character("class:soulknife:1", "Longsword (Base)"), pick));
        assert_eq!(sword(FINESSE).value, psionic_attack(&character("class:soulknife:1", "Longsword (Base)")).value, "a longsword is no mind blade");
        let wise = |item: &str| {
            let mut input = with_pick(character("class:soulknife:1", item), FOCUSED);
            input.chosen.ability_scores.wisdom = 18;
            psionic_attack(&input)
        };
        assert_eq!(wise(blade).value - plain.value, 4, "{}", wise(blade).detail);
        assert!(wise(blade).detail.contains("Focused Offense (while psionically focused)"), "{}", wise(blade).detail);
        assert_eq!(wise("Longsword (Base)").value - psionic_attack(&character("class:soulknife:1", "Longsword (Base)")).value, 4);
    }
}

/// The attacks a class feature gives a character with no weapon copy behind them (the census's
/// `no weapon row` rules, `scripts/damage_ability_census.py`): an alchemist's Bomb gets a Weapons
/// row of its own, its die by level and the Intelligence the class feature adds; Throw Anything adds
/// Intelligence to a splash weapon the alchemist holds.
#[cfg(test)]
mod granted_attack_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection, SelectedChoice};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::pilot_compute::compute_pilot_base_chassis;
    use std::path::Path;

    /// A Dwarf (no Intelligence change) with Strength 10 (+0), Dexterity 22 (+6), Intelligence 18 (+4).
    fn character(class_level: &str, items: &[&str]) -> CharacterInput {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:dwarf\nclass_level={class_level}\n\
             ability=strength:10\nability=dexterity:22\nability=constitution:14\nability=intelligence:18\n\
             ability=wisdom:10\nability=charisma:10\n"
        ))
        .character_input
        .expect("the fixture loads");
        input.chosen.selected_feats.clear();
        input.chosen.selected_choices.clear();
        input.chosen.equipment_selections = items
            .iter()
            .map(|item| EquipmentSelection {
                item_id: (*item).to_owned(),
                equipped_or_active: true,
                active_state: ActiveState::EquippedActive,
                applied_modifiers: Vec::new(),
            })
            .collect();
        input
    }

    fn corpus() -> SourcePackageContent<'static> {
        load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "advanced_players_guide", dir: Path::new("data/corpus/advanced_players_guide") },
        ])
    }

    fn rows(input: &CharacterInput) -> Vec<WeaponDamageBreakdown> {
        let corpus = corpus();
        resolve_weapon_damage_breakdown_with_copies(input, &corpus, &EquipmentEffects::default(), 0, &[], &[], &[], &[])
    }

    fn bomb(input: &CharacterInput) -> Option<WeaponDamageBreakdown> {
        rows(input).into_iter().find(|row| row.weapon_item_id == ALCHEMIST_BOMB_ITEM_ID)
    }

    fn intelligence_entries(row: &WeaponDamageBreakdown) -> Vec<(String, i16)> {
        row.feat_effects.iter().filter(|feat| feat.feat_key.contains("Intelligence")).map(|feat| (feat.feat_key.clone(), feat.damage_bonus)).collect()
    }

    /// An alchemist 5 holding nothing has a Bomb row before the Unarmed row: a granted attack (no
    /// copy, nothing to drop), 3d6 (1d6 + 1d6 at 3rd and 5th), no Strength, Intelligence +4 once
    /// (Bomb; Throw Anything reaches the bomb too and adds nothing more); it prints `3d6+4`.
    #[test]
    fn an_alchemists_bomb_row_rolls_its_level_dice_plus_intelligence() {
        let input = character("class:alchemist:5", &[]);
        let all = rows(&input);
        let row = bomb(&input).expect("an alchemist has a Bomb row");
        assert!(row.granted && row.in_hand && !row.unarmed && row.copy.is_none(), "{row:#?}");
        assert!(all.last().is_some_and(|last| last.unarmed), "the Unarmed row stays last");
        assert_eq!(row.base_dice.as_ref().map(|dice| (dice.base_dice.count, dice.base_dice.die_size)), Some((3, 6)));
        assert!(row.str_modifier.is_none(), "a bomb adds no Strength: {:?}", row.str_modifier);
        assert_eq!(intelligence_entries(&row), [("Bomb: Intelligence +4".to_owned(), 4)]);
        let bonuses: Vec<(String, i16)> = row.feat_effects.iter().map(|feat| (feat.feat_key.clone(), feat.damage_bonus)).collect();
        let total = weapon_damage_total_row("Bomb", row.base_dice.as_ref().map(|dice| dice.base_dice), None, None, Some(0), &bonuses)
            .expect("the bomb has dice");
        assert_eq!(total.id, "combat.weapon_damage_total.bomb");
        assert!(total.detail.starts_with("3d6+4:"), "{}", total.detail);
    }

    /// A fighter has no Bomb row; an alchemist 1's bomb is 1d6.
    #[test]
    fn only_an_alchemist_has_a_bomb_row() {
        assert!(bomb(&character("class:fighter:5", &[])).is_none());
        let first = bomb(&character("class:alchemist:1", &[])).expect("an alchemist 1 has bombs");
        assert_eq!(first.base_dice.as_ref().map(|dice| (dice.base_dice.count, dice.base_dice.die_size)), Some((1, 6)));
    }

    /// The Vivisectionist replaces bomb (its record's `AlchemistBomb` tag): no Bomb row.
    #[test]
    fn an_archetype_that_replaces_bomb_leaves_no_bomb_row() {
        let mut input = character("class:alchemist:5", &[]);
        input.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: "choice:archetype".to_owned(),
            selection_id: "ultimate_magic:class_feature:alchemist_archetype_vivisectionist".to_owned(),
        });
        assert!(bomb(&input).is_none());
    }

    /// Throw Anything: an alchemist adds Intelligence to a splash weapon he holds (Acid); a fighter
    /// holding the same flask adds none.
    #[test]
    fn throw_anything_adds_intelligence_to_a_held_splash_weapon() {
        let acid = |class: &str| rows(&character(class, &["Acid (Flask)"])).into_iter().find(|row| row.weapon_item_id == "Acid (Flask)").expect("the flask's row");
        assert_eq!(intelligence_entries(&acid("class:alchemist:1")), [("Throw Anything: Intelligence +4".to_owned(), 4)]);
        assert!(intelligence_entries(&acid("class:fighter:1")).is_empty());
    }

    /// The Bomb row's attack row: base attack (+3 at alchemist 5) + Dexterity (+6) + size (+0) +
    /// Throw Anything (+1, a thrown splash weapon) = 10, a thrown ranged attack.
    #[test]
    fn the_bomb_row_has_an_attack_row_of_base_attack_and_dexterity() {
        let input = character("class:alchemist:5", &[]);
        let corpus = corpus();
        let combat = crate::rules_core::pilot_compute_corpus::granted_attack_combat_rows(&compute_pilot_base_chassis(&input), &input, &corpus);
        let attack = combat.iter().find(|row| row.id == "combat.weapon_attack_bonus.bomb").expect("the bomb's attack row");
        assert_eq!(attack.value, 10, "{}", attack.detail);
        assert!(granted_attack_selections(&character("class:fighter:5", &[])).is_empty());
    }

    fn row_named(input: &CharacterInput, str_modifier: i16, name: &str) -> Option<WeaponDamageBreakdown> {
        let corpus = corpus();
        resolve_weapon_damage_breakdown_with_copies(input, &corpus, &EquipmentEffects::default(), str_modifier, &[], &[], &[], &[])
            .into_iter()
            .find(|row| row.weapon_item_id == name)
    }

    fn dice_and_terms(row: &WeaponDamageBreakdown) -> ((u8, u8), Vec<(String, i16)>) {
        let dice = row.base_dice.as_ref().map(|dice| (dice.base_dice.count, dice.base_dice.die_size)).expect("dice");
        (dice, row.feat_effects.iter().map(|feat| (feat.feat_key.clone(), feat.damage_bonus)).collect())
    }

    fn with_archetype(mut input: CharacterInput, archetype: &str) -> CharacterInput {
        input.chosen.selected_choices.push(SelectedChoice { choice_set_id: "choice:archetype".to_owned(), selection_id: archetype.to_owned() });
        input
    }

    fn with_prehensile_hair(mut input: CharacterInput) -> CharacterInput {
        input.chosen.ability_selections.push(crate::rules_core::character_input::AbilitySelection {
            subtab: "class_features".to_owned(),
            pool: "Witch Hex".to_owned(),
            record_key: "ultimate_magic:class_feature:witch_hex_prehensile_hair".to_owned(),
            level: 1,
            target: None,
        });
        input
    }

    /// A kineticist 5's Kinetic Blast row: 3d6 (`KB_Tier` 3), +1 per die and Constitution (+2), no
    /// Strength, granted; it prints `3d6+5`. A kineticist 1's is 1d6; a fighter has none.
    #[test]
    fn a_kineticist_has_a_kinetic_blast_row_of_its_dice_and_constitution() {
        let row = row_named(&character("class:kineticist:5", &[]), 3, "Kinetic Blast").expect("a Kinetic Blast row");
        assert!(row.granted && row.in_hand && row.str_modifier.is_none() && row.copy.is_none(), "{row:#?}");
        let (dice, terms) = dice_and_terms(&row);
        assert_eq!(dice, (3, 6));
        assert_eq!(terms, [("Kinetic Blast: +1 per die (+3)".to_owned(), 3), ("KB Selector: Constitution +2".to_owned(), 2)]);
        let total = weapon_damage_total_row("Kinetic Blast", row.base_dice.map(|dice| dice.base_dice), None, None, None, &terms).expect("dice");
        assert!(total.detail.starts_with("3d6+5:"), "{}", total.detail);
        assert!(row_named(&character("class:fighter:5", &[]), 3, "Kinetic Blast").is_none());
        assert_eq!(dice_and_terms(&row_named(&character("class:kineticist:1", &[]), 0, "Kinetic Blast").expect("1st")).0, (1, 6));
    }

    /// Dark Studies puts Intelligence (+4) in place of Constitution; Emotional Intensity Wisdom (+0).
    #[test]
    fn the_dark_elementalist_and_psychokineticist_blasts_add_intelligence_and_wisdom() {
        let ability = |archetype: &str| {
            let row = row_named(&with_archetype(character("class:kineticist:5", &[]), archetype), 0, "Kinetic Blast").expect("a blast row");
            dice_and_terms(&row).1.into_iter().skip(1).collect::<Vec<_>>()
        };
        assert_eq!(ability("horror_adventures:class_feature:kineticist_archetype_dark_elementalist"), [("Dark Studies: Intelligence +4".to_owned(), 4)]);
        assert_eq!(ability("horror_adventures:class_feature:kineticist_archetype_psychokineticist"), [("Emotional Intensity: Wisdom +0".to_owned(), 0)]);
    }

    /// A dragon disciple 2's bite: 1d6, Strength (+4) and half again (+2); none at 1st.
    #[test]
    fn a_dragon_disciples_bite_adds_strength_and_half_again() {
        let row = row_named(&character("class:dragon_disciple:2", &[]), 4, "Dragon Bite").expect("a Dragon Bite row");
        assert!(row.granted && row.str_modifier.is_none());
        assert_eq!(dice_and_terms(&row), ((1, 6), vec![("Strength +4".to_owned(), 4), ("Dragon Bite: half Strength +2".to_owned(), 2)]));
        assert!(row_named(&character("class:dragon_disciple:1", &[]), 4, "Dragon Bite").is_none());
    }

    /// A shifter's two claws: 1d4 at 1st, 1d6 at 7th, 1d10 at 13th, Strength once each (two claws,
    /// so no half Strength more); x3 from 17th.
    #[test]
    fn a_shifters_claws_roll_their_die_by_level_and_add_strength() {
        let claw = |level: u8| row_named(&character(&format!("class:shifter:{level}"), &[]), 2, "Shifter Claw").expect("a Shifter Claw row");
        assert_eq!(dice_and_terms(&claw(1)), ((1, 4), vec![("Strength +2".to_owned(), 2)]));
        assert_eq!(dice_and_terms(&claw(7)).0, (1, 6));
        assert_eq!(dice_and_terms(&claw(13)).0, (1, 10));
        assert_eq!(claw(17).critical_multiplier.map(|crit| crit.critical_multiplier), Some(3));
        let attacks = class_feature_attacks(&character("class:shifter:1", &[]), 2);
        assert_eq!(attacks.iter().find(|attack| attack.name == "Shifter Claw").map(|attack| attack.attacks), Some(2));
    }

    /// A witch with the Prehensile Hair hex: a 1d3 Hair row, half Intelligence (+2), no Strength; a
    /// witch without it has none.
    #[test]
    fn a_witch_with_prehensile_hair_has_a_hair_row_of_half_intelligence() {
        assert!(row_named(&character("class:witch:1", &[]), 4, "Hair").is_none());
        let row = row_named(&with_prehensile_hair(character("class:witch:1", &[])), 4, "Hair").expect("a Hair row");
        assert_eq!(dice_and_terms(&row), ((1, 3), vec![("Prehensile Hair: half Intelligence +2".to_owned(), 2)]));
    }

    /// The attack rows: a kineticist 5's blast is base attack (+3) + Dexterity (+6) = 9; a witch 1's
    /// hair is base attack (+0) + Intelligence (+4) - 5 (secondary) = -1.
    #[test]
    fn class_feature_attacks_have_attack_rows_of_their_own_ability() {
        let corpus = corpus();
        let attack = |input: &CharacterInput, id: &str| {
            crate::rules_core::pilot_compute_corpus::granted_attack_combat_rows(&compute_pilot_base_chassis(input), input, &corpus)
                .into_iter()
                .find(|row| row.id == id)
                .unwrap_or_else(|| panic!("{id} missing"))
        };
        let blast = attack(&character("class:kineticist:5", &[]), "combat.weapon_attack_bonus.kineticblast");
        assert_eq!(blast.value, 9, "{}", blast.detail);
        let hair = attack(&with_prehensile_hair(character("class:witch:1", &[])), "combat.weapon_attack_bonus.hair");
        assert_eq!(hair.value, -1, "{}", hair.detail);
    }

    /// A natural class-feature attack (the shifter's claws) prints its category row as the sheet words it,
    /// `Natural-Melee`; a kinetic blast is no natural attack and prints none.
    #[test]
    fn a_natural_class_feature_attack_prints_its_category_row() {
        let corpus = corpus();
        let category = |class: &str, id: &str| {
            let input = character(class, &[]);
            crate::rules_core::pilot_compute_corpus::granted_attack_combat_rows(&compute_pilot_base_chassis(&input), &input, &corpus)
                .into_iter()
                .find(|row| row.id == id)
                .map(|row| row.detail)
        };
        let claw = category("class:shifter:1", "combat.weapon_category.shifterclaw").expect("a claw category row");
        assert!(claw.starts_with("Natural-Melee:"), "{claw}");
        assert!(category("class:kineticist:5", "combat.weapon_category.kineticblast").is_none());
        let bite = category("class:dragon_disciple:2", "combat.weapon_category.dragonbite").expect("a bite category row");
        assert!(bite.starts_with("Natural-Melee:"), "{bite}");
        let input = with_prehensile_hair(character("class:witch:1", &[]));
        let hair = crate::rules_core::pilot_compute_corpus::granted_attack_combat_rows(&compute_pilot_base_chassis(&input), &input, &corpus)
            .into_iter()
            .find(|row| row.id == "combat.weapon_category.hair")
            .map(|row| row.detail)
            .expect("a hair category row");
        assert!(hair.starts_with("Natural-Melee:"), "{hair}");
    }
}

/// The line id of each Weapons row (`<slug>` for the
/// kind's first copy, `<slug>.<n>` for the n-th further one, in hand then carried, as the attack rows
/// are keyed), and each line's base damage row: the die the copy deals (its size's, or the die its file
/// writes), never the record's when they differ.
#[cfg(test)]
mod weapon_line_part_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::size::SizeCategory;
    use std::path::Path;

    fn breakdowns(items: &[(&str, ActiveState)], sizes: &[(CopyKey, SizeCategory)]) -> Vec<WeaponDamageBreakdown> {
        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }]);
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:3\n\
             ability=strength:14\nability=dexterity:13\nability=constitution:14\nability=intelligence:10\n\
             ability=wisdom:12\nability=charisma:8\n",
        )
        .character_input
        .expect("the fixture loads");
        input.chosen.equipment_selections = items
            .iter()
            .map(|(item, state)| EquipmentSelection {
                item_id: (*item).to_owned(),
                equipped_or_active: *state == ActiveState::EquippedActive,
                active_state: *state,
                applied_modifiers: Vec::new(),
            })
            .collect();
        resolve_weapon_damage_breakdown_with_carried(&input, &corpus, &EquipmentEffects::default(), 2, &[], sizes)
    }

    #[test]
    fn weapon_lines_name_each_copy_in_hand_then_carried() {
        let rows = breakdowns(
            &[("Dagger (Base)", ActiveState::SelectedInactive), ("Light Crossbow (Base)", ActiveState::EquippedActive), ("Dagger (Base)", ActiveState::EquippedActive)],
            &[],
        );
        let lines = weapon_copy_lines(&rows);
        assert_eq!(
            lines,
            vec!["lightcrossbow".to_owned(), "dagger".to_owned(), "dagger.1".to_owned(), "unarmedstrike".to_owned()],
            "in hand first (the crossbow, the dagger), then the carried dagger, then the Unarmed row"
        );
    }

    #[test]
    fn a_line_base_damage_is_the_die_its_copy_deals() {
        let small = CopyKey { item_id: "Light Crossbow (Base)".to_owned(), bonus: 0, ordinal: 1 };
        let rows = breakdowns(&[("Light Crossbow (Base)", ActiveState::EquippedActive), ("Light Crossbow (Base)", ActiveState::EquippedActive)], &[(small, SizeCategory::Small)]);
        let lines = weapon_copy_lines(&rows);
        let printed: Vec<(String, String)> = rows
            .iter()
            .zip(&lines)
            .take(2)
            .filter_map(|(row, line)| weapon_base_damage_row(line, row))
            .map(|row| (row.id.clone(), row.detail.split_once(':').map_or(String::new(), |(die, _)| die.to_owned())))
            .collect();
        assert_eq!(
            printed,
            vec![
                ("combat.weapon_base_damage.lightcrossbow".to_owned(), "1d8".to_owned()),
                ("combat.weapon_base_damage.lightcrossbow.1".to_owned(), "1d6".to_owned()),
            ],
            "the record's 1d8, and the Small copy's 1d6"
        );
    }
}

#[cfg(test)]
mod weapon_copy_terms_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::equipment_effects::compute_equipment_effects;
    use std::path::Path;

    fn corpus() -> SourcePackageContent<'static> {
        load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }])
    }

    /// A Fighter 3, Strength 14 (+2), holding `items` (item, state, applied modifiers), with the
    /// copies in `off_hand` held in the off hand.
    fn breakdowns(items: &[(&str, ActiveState, &[&str])], off_hand: &[CopyKey]) -> Vec<WeaponDamageBreakdown> {
        let corpus = corpus();
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:3\n\
             ability=strength:14\nability=dexterity:13\nability=constitution:14\nability=intelligence:10\n\
             ability=wisdom:12\nability=charisma:8\n",
        )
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
        let held: Vec<EquipmentSelection> =
            input.chosen.equipment_selections.iter().filter(|s| s.active_state == ActiveState::EquippedActive).cloned().collect();
        let effects = compute_equipment_effects(&held, &corpus);
        resolve_weapon_damage_breakdown_with_hands(&input, &corpus, &effects, 2, &[], &[], &[], &[], off_hand)
    }

    fn of<'a>(rows: &'a [WeaponDamageBreakdown], item: &str) -> &'a WeaponDamageBreakdown {
        rows.iter().find(|row| row.weapon_item_id == item).unwrap_or_else(|| panic!("{item}: {rows:#?}"))
    }

    fn attack_enhancement(row: &WeaponDamageBreakdown) -> i16 {
        row.weapon_enhancement.as_ref().map_or(0, |part| part.attack_bonus)
    }

    /// The greater bracers of archery state bonuses for a longbow and a shortbow only
    /// (`WEAPONPROF=Longbow`, `WEAPONPROF=Shortbow`): a dagger held beside them gains none.
    #[test]
    fn a_bonus_an_item_states_for_one_weapon_does_not_reach_another() {
        let rows = breakdowns(&[("Dagger (Base)", ActiveState::EquippedActive, &[]), ("Bracers of Archery (Greater)", ActiveState::EquippedActive, &[])], &[]);
        assert_eq!(attack_enhancement(of(&rows, "Dagger (Base)")), 0, "{rows:#?}");
    }

    /// CRB "Shield Bash Attacks": a shield's own enhancement or material does not improve its bash;
    /// a weapon enhancement put on the shield (made a magic weapon in its own right) does.
    #[test]
    fn a_shields_own_material_does_not_improve_its_bash() {
        let darkwood = breakdowns(&[("Shield (Heavy/Wooden)", ActiveState::EquippedActive, &["Material ~ Darkwood"])], &[]);
        assert_eq!(attack_enhancement(of(&darkwood, "Shield (Heavy/Wooden)")), 0, "darkwood makes the shield lighter, not a masterwork weapon");
        let armor = breakdowns(&[("Shield (Heavy/Wooden)", ActiveState::EquippedActive, &["Material ~ Darkwood", "Special Ability ~ +1 ~ Shield"])], &[]);
        assert_eq!(attack_enhancement(of(&armor, "Shield (Heavy/Wooden)")), 0, "a +1 shield enhancement improves its Armor Class, not its bash");
        let weapon = breakdowns(&[("Shield (Heavy/Wooden)", ActiveState::EquippedActive, &["Special Ability ~ +1 ~ Weapon"])], &[]);
        assert_eq!(attack_enhancement(of(&weapon, "Shield (Heavy/Wooden)")), 1, "a +1 weapon enhancement on the shield reaches its bash");
    }

    /// CRB: "you can't bash someone with a buckler", so a buckler is no weapon line at all.
    #[test]
    fn a_buckler_is_no_weapon_line() {
        let rows = breakdowns(&[("Darkwood Buckler", ActiveState::EquippedActive, &[]), ("Dagger (Base)", ActiveState::EquippedActive, &[])], &[]);
        assert!(!rows.iter().any(|row| row.weapon_item_id == "Darkwood Buckler"), "{rows:#?}");
        assert!(rows.iter().any(|row| row.weapon_item_id == "Dagger (Base)"));
    }

    /// A carried shield's base-damage row closes as every carried weapon row does, so a reader can
    /// tell it moves no number of the character in hand.
    #[test]
    fn a_carried_copys_base_damage_row_says_it_is_carried() {
        use crate::rules_core::pilot_compute_corpus::CARRIED_WEAPON_ROW_NOTE;
        let rows = breakdowns(&[("Dagger (Base)", ActiveState::EquippedActive, &[]), ("Shield (Heavy/Wooden)", ActiveState::SelectedInactive, &[])], &[]);
        let lines = weapon_copy_lines(&rows);
        let base: Vec<ComputationExplanation> = rows.iter().zip(&lines).filter_map(|(row, line)| weapon_base_damage_row(line, row)).collect();
        let row = |id: &str| base.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("{id}: {base:#?}"));
        assert!(row("combat.weapon_base_damage.shieldheavywooden").detail.ends_with(CARRIED_WEAPON_ROW_NOTE));
        assert!(!row("combat.weapon_base_damage.dagger").detail.ends_with(CARRIED_WEAPON_ROW_NOTE));
    }

    /// CRB p.187: a weapon in the off hand adds half Strength to its damage. Two daggers, the second
    /// in the off hand: +2 and +1.
    #[test]
    fn an_off_hand_copy_adds_half_strength_to_its_damage() {
        let second = CopyKey { item_id: "Dagger (Base)".to_owned(), bonus: 0, ordinal: 1 };
        let rows = breakdowns(&[("Dagger (Base)", ActiveState::EquippedActive, &[]), ("Dagger (Base)", ActiveState::EquippedActive, &[])], &[second]);
        let strength: Vec<(i16, WeaponHandSlot)> =
            rows.iter().filter(|row| row.weapon_item_id == "Dagger (Base)").filter_map(|row| row.str_modifier.as_ref().map(|part| (part.str_damage_modifier, part.hand))).collect();
        assert_eq!(strength, vec![(2, WeaponHandSlot::Primary), (1, WeaponHandSlot::OffHand)]);
    }

    /// Two daggers in hand, the first recorded in the main hand; the second's hand as the set records it.
    fn dagger_strength_with_second_at(second_location: Option<crate::saved_character::equipment_sets::Location>) -> Vec<i16> {
        use crate::rules_core::body_slots::BodySlot;
        use crate::saved_character::equipment_sets::{EquipmentSet, Location, SetEntry};
        let key = |ordinal| CopyKey { item_id: "Dagger (Base)".to_owned(), bonus: 0, ordinal };
        let mut locations = vec![SetEntry { copy: key(0), location: Location::Slot { slot: BodySlot::WieldMain } }];
        locations.extend(second_location.map(|location| SetEntry { copy: key(1), location }));
        let set = EquipmentSet { name: "Default".to_owned(), locations };
        let off_hand = recorded_off_hand_copies(&set, &[key(0), key(1)]);
        let rows = breakdowns(&[("Dagger (Base)", ActiveState::EquippedActive, &[]), ("Dagger (Base)", ActiveState::EquippedActive, &[])], &off_hand);
        rows.iter().filter(|row| row.weapon_item_id == "Dagger (Base)").filter_map(|row| row.str_modifier.as_ref().map(|part| part.str_damage_modifier)).collect()
    }

    /// Ruling D-42: a second weapon bought beside the first has no recorded hand, so it is swung
    /// alone and adds full Strength (CRB p.187 halves it only for an off-hand attack).
    #[test]
    fn a_weapon_bought_beside_another_with_no_recorded_hand_adds_full_strength() {
        assert_eq!(dagger_strength_with_second_at(None), vec![2, 2]);
    }

    /// Ruling D-42: a copy the file or the player puts in the off hand adds half Strength.
    #[test]
    fn a_copy_recorded_in_the_off_hand_adds_half_strength() {
        use crate::rules_core::body_slots::BodySlot;
        use crate::saved_character::equipment_sets::Location;
        assert_eq!(dagger_strength_with_second_at(Some(Location::Slot { slot: BodySlot::WieldOff })), vec![2, 1]);
    }

    /// A record whose sheet rule holds two books' Range lines (`10` and `10`) reads 10 feet, not
    /// the two lines' text run together.
    #[test]
    fn a_range_stated_by_two_books_reads_once() {
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("the sheet-rule package loads");
        assert_eq!(weapon_range_increment(package, &corpus(), "Holy Water (Flask)"), Some(10));
    }
}

/// A weapon whose record makes it one step lighter with Exotic Weapon Proficiency in it (its own
/// wield-category chain): two-handed without the pick, one-handed with it, and the finesse and
/// one-handed damage rules follow the hand it is held in.
#[cfg(test)]
mod exotic_wield_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, EquipmentSelection, SelectedChoice};
    use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
    use crate::rules_core::equipment_effects::compute_equipment_effects;
    use std::path::Path;

    const EWP: &str = "Exotic Weapon Proficiency";
    const EWP_CHOICE: &str = "choice:exotic_weapon_proficiency_target";

    fn corpus() -> SourcePackageContent<'static> {
        load_equipment_corpus(&[
            BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") },
            BookCorpusRoot { book_id: "ultimate_combat", dir: Path::new("data/corpus/ultimate_combat") },
            BookCorpusRoot { book_id: "melee_tactics_toolbox", dir: Path::new("data/corpus/melee_tactics_toolbox") },
        ])
    }

    /// Strength 14 (+2), Dexterity 22 (+6), the weapon in hand.
    fn character(class_level: &str, feats: &[&str], choices: &[(&str, &str)], item: &str) -> CharacterInput {
        let mut input = load_character_input_fixture(&format!(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level={class_level}\n\
             ability=strength:14\nability=dexterity:22\nability=constitution:14\nability=intelligence:12\n\
             ability=wisdom:11\nability=charisma:18\n"
        ))
        .character_input
        .expect("the fixture loads");
        input.chosen.selected_feats = feats.iter().map(|feat| (*feat).to_owned()).collect();
        input.chosen.selected_choices =
            choices.iter().map(|(set, id)| SelectedChoice { choice_set_id: (*set).to_owned(), selection_id: (*id).to_owned() }).collect();
        input.chosen.equipment_selections = vec![EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        }];
        input
    }

    fn weapon(input: &CharacterInput, corpus: &SourcePackageContent, str_modifier: i16) -> WeaponDamageBreakdown {
        let effects = compute_equipment_effects(&input.chosen.equipment_selections, corpus);
        resolve_weapon_damage_breakdown(input, corpus, &effects, str_modifier).remove(0)
    }

    /// The wield category and the Strength on damage the weapon's line reads.
    fn wield(input: &CharacterInput, corpus: &SourcePackageContent) -> (WieldCategory, i16) {
        let part = weapon(input, corpus, 2).str_modifier.expect("a weapon with a wield category");
        (part.wield_category, part.str_damage_modifier)
    }

    fn damage_total(input: &CharacterInput, corpus: &SourcePackageContent, str_modifier: i16) -> ComputationExplanation {
        let weapon = weapon(input, corpus, str_modifier);
        let bonuses: Vec<(String, i16)> = weapon.feat_effects.iter().map(|feat| (feat.feat_key.clone(), feat.damage_bonus)).collect();
        weapon_damage_total_row(
            &weapon.weapon_item_id,
            weapon.base_dice.as_ref().map(|dice| dice.base_dice),
            weapon.str_modifier.as_ref().map(|part| (part.str_damage_modifier, format!("{:?}", part.wield_category))),
            None,
            Some(0),
            &bonuses,
        )
        .expect("a weapon with dice has a total")
    }

    /// The attack row of the weapon in hand, as the sheet reads it.
    fn attack_row(input: &CharacterInput, corpus: &SourcePackageContent) -> ComputationExplanation {
        let base = crate::rules_core::pilot_compute::compute_pilot_base_chassis(input);
        crate::rules_core::pilot_compute_corpus::corpus_weapon_attack_rows(&base, input, corpus)
            .into_iter()
            .find(|row| row.id.starts_with("combat.weapon_attack_bonus."))
            .expect("the weapon in hand has an attack row")
    }

    #[test]
    fn an_estoc_is_two_handed_without_the_exotic_pick_and_one_handed_with_it() {
        let corpus = corpus();
        assert_eq!(wield(&character("class:fighter:6", &[], &[], "Estoc"), &corpus), (WieldCategory::TwoHanded, 3), "Strength x1.5");
        let picked = character("class:fighter:6", &[EWP], &[(EWP_CHOICE, "weapon:Estoc")], "Estoc");
        assert_eq!(wield(&picked, &corpus), (WieldCategory::OneHanded, 2), "Strength x1");
        let elsewhere = character("class:fighter:6", &[EWP], &[(EWP_CHOICE, "weapon:Spiked Chain")], "Estoc");
        assert_eq!(wield(&elsewhere, &corpus), (WieldCategory::TwoHanded, 3), "the pick names another weapon");
    }

    #[test]
    fn slashing_grace_on_an_estoc_adds_dexterity_only_with_the_exotic_pick() {
        let corpus = corpus();
        let grace = ("choice:slashing_grace_target", "weapon:Estoc");
        let with = character("class:fighter:6", &[EWP, "Slashing Grace"], &[(EWP_CHOICE, "weapon:Estoc"), grace], "Estoc");
        let row = damage_total(&with, &corpus, 0);
        assert_eq!(row.value, 6, "Dexterity +6 in place of Strength: {}", row.detail);
        assert!(row.detail.contains("Slashing Grace"), "{}", row.detail);
        let without = character("class:fighter:6", &["Slashing Grace"], &[grace], "Estoc");
        let row = damage_total(&without, &corpus, 0);
        assert_eq!(row.value, 0, "two-handed: Slashing Grace does nothing: {}", row.detail);
    }

    #[test]
    fn an_estoc_without_the_exotic_pick_takes_no_finesse() {
        let corpus = corpus();
        let finesse = |feats: &[&str], choices: &[(&str, &str)]| attack_row(&character("class:fighter:6", feats, choices, "Estoc"), &corpus).detail;
        let without = finesse(&["Weapon Finesse"], &[]);
        assert!(without.contains("governing ability modifier (+2)"), "Weapon Finesse: Strength governs: {without}");
        let with = finesse(&["Weapon Finesse", EWP], &[(EWP_CHOICE, "weapon:Estoc")]);
        assert!(with.contains("governing ability modifier (+6)"), "Weapon Finesse: Dexterity: {with}");

        let swashbuckler = |feats: &[&str], choices: &[(&str, &str)]| attack_row(&character("class:swashbuckler:10", feats, choices, "Estoc"), &corpus).detail;
        let without = swashbuckler(&[], &[]);
        assert!(!without.contains("Swashbuckler Finesse"), "{without}");
        assert!(!without.contains("Swashbuckler Weapon Training"), "{without}");
        let with = swashbuckler(&[EWP], &[(EWP_CHOICE, "weapon:Estoc")]);
        assert!(with.contains("Swashbuckler Finesse"), "{with}");
    }

    /// The Strength on damage of the one weapon in hand, its copy recorded at `slot` in the set.
    fn strength_held_at(input: &CharacterInput, corpus: &SourcePackageContent, slot: crate::rules_core::body_slots::BodySlot) -> (WieldCategory, i16) {
        use crate::saved_character::equipment_sets::{EquipmentSet, Location, SetEntry};
        let item = &input.chosen.equipment_selections[0].item_id;
        let key = CopyKey { item_id: item.clone(), bonus: 0, ordinal: 0 };
        let set = EquipmentSet { name: "Default".to_owned(), locations: vec![SetEntry { copy: key.clone(), location: Location::Slot { slot } }] };
        let keys = [key];
        let effects = compute_equipment_effects(&input.chosen.equipment_selections, corpus);
        let rows = resolve_weapon_damage_breakdown_with_grips(
            input, corpus, &effects, 2, &[], &[], &[], &[],
            &recorded_off_hand_copies(&set, &keys), &recorded_both_hands_copies(&set, &keys),
        );
        let part = rows[0].str_modifier.as_ref().expect("a weapon with a wield category");
        (part.wield_category, part.str_damage_modifier)
    }

    /// Exotic Weapon Proficiency lets the katana be used in one hand; held in both hands (the
    /// `EQUIPSET:Both Hands` line of an imported file) it keeps 1.5 times Strength.
    #[test]
    fn a_katana_held_in_both_hands_keeps_strength_and_a_half_with_the_exotic_pick() {
        use crate::rules_core::body_slots::BodySlot;
        let corpus = corpus();
        let picked = character("class:fighter:6", &[EWP], &[(EWP_CHOICE, "weapon:Katana")], "Katana");
        assert_eq!(strength_held_at(&picked, &corpus, BodySlot::WieldTwoHanded), (WieldCategory::TwoHanded, 3), "both hands: Strength x1.5");
        assert_eq!(strength_held_at(&picked, &corpus, BodySlot::WieldMain), (WieldCategory::OneHanded, 2), "one hand: Strength x1");
        let unpicked = character("class:fighter:6", &[], &[], "Katana");
        assert_eq!(strength_held_at(&unpicked, &corpus, BodySlot::WieldTwoHanded), (WieldCategory::TwoHanded, 3), "no pick: Strength x1.5");
    }

    /// The same rule read off a second, third and fourth weapon's own chain.
    #[test]
    fn a_bastard_sword_is_one_handed_with_the_exotic_pick() {
        let corpus = corpus();
        for (item, target) in [("Bastard Sword (Base)", "weapon:Bastard Sword"), ("Dwarven Waraxe (Base)", "weapon:Dwarven Waraxe"), ("Katana", "weapon:Katana")] {
            assert_eq!(wield(&character("class:fighter:6", &[], &[], item), &corpus), (WieldCategory::TwoHanded, 3), "{item}");
            let picked = character("class:fighter:6", &[EWP], &[(EWP_CHOICE, target)], item);
            assert_eq!(wield(&picked, &corpus), (WieldCategory::OneHanded, 2), "{item}");
        }
        assert_eq!(wield(&character("class:fighter:6", &[EWP], &[(EWP_CHOICE, "weapon:Estoc")], "Greatsword (Base)"), &corpus), (WieldCategory::TwoHanded, 3), "no chain");
    }
}
