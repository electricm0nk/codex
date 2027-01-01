//! Carrying capacity / encumbrance (v0.6 alpha swarm, task 5).
//!
//! Before this file, carrying capacity and encumbrance were a complete gap
//! (`character_input.rs`'s own `ActiveState` doc comment: "no equipment
//! effect, encumbrance, or inventory behavior is computed here"; confirmed
//! by grep across `src/rules_core/` -- every prior "encumbrance"/"carrying
//! capacity" hit was a doc-comment disclaimer or corpus flavor text, never
//! computation). `equipment_effects.rs`'s per-item stats (AC bonus, max
//! Dex, spell failure) were already real and wired before this task; this
//! file adds the missing weight/capacity pillar alongside it, using
//! `equipment_converted_resolve` (book-agnostic) plus each resolved record's
//! own settled weight and price
//! ([`CorpusEquipmentRecord::weight_and_cost`](crate::rules_core::equipment_record::CorpusEquipmentRecord::weight_and_cost))
//! -- originally
//! this instead re-looked-up weight and cost in the CRB-only compiled
//! `equipment_tables()` static table, which silently dropped both for any
//! non-Core-Rulebook item (real bug found by SD-27's Advanced Race Guide
//! PCGen parity run; see `docs/release/v0.6/book-agnostic-backend-gaps-scoping.md`
//! finding 1).
//!
//! PF1's Table: Carrying Capacity (Strength score -> light/medium/heavy
//! load maximum weight in pounds) is not present in this repo's *ingested*
//! corpus (`data/pathfinder/.../core_rulebook/*.lst`) -- it is
//! core-rulebook prose/table content, not an equipment token stream.
//!
//! It *is*, however, available in machine-readable form in the same PCGen
//! checkout the ingested corpus comes from, as game-mode system data:
//! `$HOME/workspace/repos/pcgen/system/gameModes/Pathfinder/load.lst`.
//! That file is the authoritative source for this module:
//!
//!  - `LOAD:<Strength>|<value>` (lines 10-38) gives the *heavy* maximum for
//!    Strength 0-29.
//!  - `ENCUMBRANCE:Light|1/3`, `Medium|2/3`, `Heavy|1` give the light and
//!    medium maxima as fractions of that same value (truncated to whole
//!    pounds).
//!  - `SIZEMULT:<code>|<value>` (lines 1-8) scales the load value by
//!    creature size. Transcribed in `rules_core::size::SizeCategory::
//!    load_capacity_ratio`, which owns that half of the file.
//!  - `LOADMULT:4` gives the above-29 extrapolation: multiply the row with
//!    the same ones digit by 4 for every 10 points of Strength above it.
//!
//! The table below was originally hand-transcribed from Archives of
//! Nethys's SRD mirror (<https://www.aonprd.com/Rules.aspx?ID=118>) before
//! `load.lst` was identified. That transcription carried one real error --
//! Str 15's medium maximum read 134 (the *heavy* tier's printed lower
//! bound) instead of 133 -- which a three-row spot check missed. Every row
//! is now asserted against the `load.lst`-derived values by
//! `tests/encumbrance.rs`'s
//! `carrying_capacity_thresholds_match_every_row_of_the_real_pcgen_load_lst_table`,
//! and the light/medium columns are no longer transcribed at all: they are
//! derived from the one `LOAD:` column, so the error class that produced
//! the Str-15 bug cannot recur in them.
//!
//! # Creature size
//!
//! Capacity is scaled by creature size (`SIZEMULT:`). This module does not
//! decide what size a character is -- `rules_core::size` owns the size
//! type and `rules_catalog::crb::race_tables::race_size` owns the
//! race-to-size fact, read from each race record's own
//! `FACT:BaseSize|<code>` token. Callers pass a `SizeCategory` in.

use crate::rules_core::character_input::{ActiveState, EquipmentSelection};
use crate::rules_core::equipment_effects::{stand_in_record, worn_item_stated_bonuses};
use crate::rules_core::equipment_resolver::equipment_converted_resolve;
use crate::rules_core::size::SizeCategory;
use crate::rules_core::source_content::SourcePackageContent;
use crate::saved_character::equipment_sets::{copy_keys, CopyKey};

/// `AT-34-E3-003` (bucket `M`, EQUIPMENT sub-causes, cycle 6): whether
/// resolving `item_id` against `corpus` finds a real, parseable `WT:`
/// weight token -- the exact gate [`compute_encumbrance`] itself already
/// applies before counting an item as carried (see that function's own
/// doc comment: "Weight is what makes an item *carried* for encumbrance
/// purposes... Cost is supplementary"). `COST:` alone, with no `WT:`, is
/// deliberately NOT sufficient here for the same reason `compute_
/// encumbrance` does not count it alone: nothing in this crate sums a
/// loadout's cost independent of its weight-anchored per-item entry.
///
/// **Not a new compute path.** `compute_encumbrance` is already called by
/// `pilot_compute_corpus::compute_pilot_with_corpus` and `contract::
/// build_pilot_receipt`, and its own per-item weight/cost breakdown is
/// already rendered on the real character sheet
/// (`apps/desktop/src-tauri/src/character_hub.rs`'s `CarriedItem`/
/// `EncumbranceComputation` DTO fields, `costGp` included). A record whose
/// own corpus line carries only `COST:`/`WT:` magnitude tokens (no
/// `BONUS:`/`TEMPBONUS:`/`DAMAGE:`/... chain of any kind) was never
/// observed by `v06_work_inventory`'s equipment wiring probe
/// (`equipment_key_is_wired`) because that probe only reads
/// `ResolvedEquipmentEffect`'s combat/skill/ability fields plus
/// `damage_total::resolve_base_damage_dice` -- never this module. This
/// function widens what the probe OBSERVES, the same shape `damage_total::
/// resolve_base_damage_dice`'s own doc comment already established for the
/// weapon-damage case (`AT-34-E3-003` cycle 4) and the `TEMPBONUS:` fallback
/// established for `SKILL`/`STAT`/`COMBAT|AC` (cycles 3/5): it does not
/// change what counts as an answer, `compute_encumbrance`'s own gate is
/// unchanged and untouched.
pub fn equipment_key_resolves_a_carried_weight(item_id: &str, corpus: &SourcePackageContent) -> bool {
    let Some(record) = equipment_converted_resolve(item_id, corpus) else {
        return false;
    };
    record.weight_lbs.is_some() || stand_in_record(record, corpus).is_some_and(|base| base.weight_lbs.is_some())
}

/// Max light/medium/heavy load in pounds for one Strength score, per PF1's
/// Table: Carrying Capacity (see module doc comment for the cited source).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarryingCapacityThresholds {
    pub light_max_lbs: f64,
    pub medium_max_lbs: f64,
    pub heavy_max_lbs: f64,
}

/// Row `i` (0-indexed) is Strength score `i + 1`'s **heavy** maximum load
/// in pounds -- `load.lst`'s `LOAD:<Strength>|<value>` column, lines 10-38,
/// transcribed verbatim and nothing else.
///
/// The light and medium tiers are deliberately *not* stored. They are
/// derived from this one column via `load.lst`'s own
/// `ENCUMBRANCE:Light|1/3` and `ENCUMBRANCE:Medium|2/3` fractions, so the
/// module hand-copies exactly one column instead of three. That is not a
/// tidying preference: this table previously stored all three columns and
/// the Strength-15 medium value was wrong (134, where the source derives
/// 133) for exactly as long as it took a row-complete cross-check to
/// notice. Two of the three columns were redundant *and* were the ones
/// carrying the error.
///
/// Deriving is also what makes size scaling correct at all -- see
/// `carrying_capacity_thresholds`.
const PCGEN_LOAD_LST_HEAVY_BY_STRENGTH: [i64; 29] = [
    10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 115, 130, 150, 175, 200, 230, 260, 300, 350, 400, 460,
    520, 600, 700, 800, 920, 1040, 1200, 1400,
];

/// Splits one heavy-tier load value into the three tier maxima for a given
/// creature size, in exact integer arithmetic.
///
/// The order of operations is the whole point, and it is PCGen's:
/// `LoadFacet.getMaxLoad` computes `loadValue * mult * getLoadMultForSize(id)`
/// and `CharacterDisplay.getLoadToken` truncates the result exactly once
/// (`getMaxLoad(mult).intValue()`). So size scales the *load value*, and
/// truncation to whole pounds happens last -- per tier.
///
/// Applying size to already-truncated tier values instead would be wrong,
/// and visibly so: a Small Strength-10 character's light maximum is
/// `(100 * 3/4) / 3 = 25`, but scaling Medium's stored `33` gives
/// `24.75 -> 24`. PF1's published Small column says 25.
///
/// Kept in `i64` rather than `f64` because the truncation is load-bearing:
/// `300.0 * (2.0 / 3.0)` is `199.999...` in IEEE-754 and truncates to 199,
/// where the correct answer is 200. Integer arithmetic has no such edge.
fn tiers_for_heavy_load(heavy_load: i64, size: SizeCategory) -> CarryingCapacityThresholds {
    let (numerator, denominator) = size.load_capacity_ratio();
    let scaled = heavy_load * numerator;
    CarryingCapacityThresholds {
        // ENCUMBRANCE:Light|1/3
        light_max_lbs: (scaled / (denominator * 3)) as f64,
        // ENCUMBRANCE:Medium|2/3
        medium_max_lbs: (scaled * 2 / (denominator * 3)) as f64,
        // ENCUMBRANCE:Heavy|1
        heavy_max_lbs: (scaled / denominator) as f64,
    }
}

/// `added` on the size's multiplier: the pinned oracle's `LoadFacet.getLoadMultForSize`, which adds
/// `BONUS:LOADMULT|TYPE=SIZE` to it. Each tier is the exact load times its share, truncated
/// (`getMaxLoad(mult).intValue()`), so a fractional size is not rescaled from a truncated pound.
fn thresholds_with_size_multiplier(strength_score: i16, size: SizeCategory, added: f64) -> CarryingCapacityThresholds {
    if added == 0.0 {
        return carrying_capacity_thresholds(strength_score, size);
    }
    let heavy = exact_heavy_load_lbs(strength_score, size, added);
    CarryingCapacityThresholds {
        // ENCUMBRANCE:Light|1/3
        light_max_lbs: (heavy / 3.0).floor(),
        // ENCUMBRANCE:Medium|2/3
        medium_max_lbs: (heavy * 2.0 / 3.0).floor(),
        heavy_max_lbs: heavy.floor(),
    }
}

/// What four legs or more add to the size's load multiplier (`ce__sizes.lst`,
/// `BONUS:LOADMULT|TYPE=Size|<n>|PRELEGSGTEQ:4`; CRB "Bigger and Smaller Creatures", quadrupeds):
/// 0 on fewer legs, or none stated (PCGen's two).
pub fn quadruped_load_multiplier(size: SizeCategory, legs: Option<i32>) -> f64 {
    if !legs.is_some_and(|legs| legs >= 4) {
        return 0.0;
    }
    match size {
        SizeCategory::Fine => 0.125,
        SizeCategory::Diminutive | SizeCategory::Tiny | SizeCategory::Small => 0.25,
        SizeCategory::Medium => 0.5,
        SizeCategory::Large => 1.0,
        SizeCategory::Huge => 2.0,
        SizeCategory::Gargantuan => 4.0,
        SizeCategory::Colossal => 8.0,
    }
}

/// PF1 Table: Carrying Capacity, Strength score + creature size -> max
/// light/medium/heavy load.
///
/// Size is a required argument rather than an option with a Medium
/// default, on purpose. A defaulted size is what produced the bug this
/// signature replaces: every caller silently got Medium, and Gnome and
/// Halfling characters were handed `4/3` of their true capacity along with
/// the wrong load tier, max-Dex cap and armor check penalty. Making the
/// parameter explicit means a caller cannot get a Medium answer without
/// having said "Medium".
///
/// Strength scores below 1 are defensively floored to the Strength-1 row
/// (PF1 does not define a player character's carrying capacity below 1).
/// Strength scores above 29 extrapolate via the source table's own stated
/// rule: find the 20-29 row sharing the same "ones" digit and multiply by
/// 4 for every 10 points above that row's Strength (`load.lst`'s
/// `LOADMULT:4`).
pub fn carrying_capacity_thresholds(
    strength_score: i16,
    size: SizeCategory,
) -> CarryingCapacityThresholds {
    let clamped = strength_score.max(1);
    if clamped <= 29 {
        return tiers_for_heavy_load(PCGEN_LOAD_LST_HEAVY_BY_STRENGTH[(clamped - 1) as usize], size);
    }

    // Above the table's Strength-29 ceiling the three tier maxima are
    // scaled together, preserving this function's long-standing
    // extrapolation behaviour (multiply the derived thresholds, rather
    // than re-deriving tiers from a scaled load value -- the two differ by
    // a pound or two once truncation compounds, and changing which one
    // ships is not this task's to decide).
    let ones_digit = ((clamped - 20) % 10 + 10) % 10;
    let base_strength = 20 + ones_digit;
    let base = tiers_for_heavy_load(
        PCGEN_LOAD_LST_HEAVY_BY_STRENGTH[(base_strength - 1) as usize],
        size,
    );
    let tens_above = f64::from((clamped - base_strength) / 10);
    let multiplier = 4.0_f64.powf(tens_above);
    CarryingCapacityThresholds {
        light_max_lbs: base.light_max_lbs * multiplier,
        medium_max_lbs: base.medium_max_lbs * multiplier,
        heavy_max_lbs: base.heavy_max_lbs * multiplier,
    }
}

/// PF1's three named load tiers, plus a fourth honest state for weight
/// beyond even the heavy maximum (PF1: a character carrying more than its
/// heavy load "can't move" -- this crate does not model movement, so this
/// variant only names the state rather than computing any further effect).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncumbranceLevel {
    Light,
    Medium,
    Heavy,
    OverHeavyCapacity,
}

impl EncumbranceLevel {
    /// The maximum Dexterity bonus to AC this *load tier* allows, separate
    /// from any cap a worn armor imposes. `None` for a light load, which
    /// imposes no cap of its own.
    ///
    /// Grounded in the real PCGen engine's own implementation rather than
    /// reconstructed from memory: `PlayerCharacter.java:5362-5368`
    /// (`case MEDIUM -> 3; case HEAVY -> 1; case OVERLOAD -> 0;`, with the
    /// `default` branch -- Light -- applying no load cap).
    ///
    /// A caller combining this with armor's own `MAXDEX` must take the
    /// *lower* of the two, which is what PCGen's own loop does
    /// (`PlayerCharacter.java:5374-5385`): the load cap and each equipped
    /// item's cap both constrain, so the tightest wins.
    pub fn max_dex_cap(self) -> Option<i16> {
        match self {
            EncumbranceLevel::Light => None,
            EncumbranceLevel::Medium => Some(3),
            EncumbranceLevel::Heavy => Some(1),
            EncumbranceLevel::OverHeavyCapacity => Some(0),
        }
    }

    /// The armor check penalty this *load tier* imposes, separate from any
    /// penalty a worn armor imposes. `0` for a light load. Always
    /// non-positive.
    ///
    /// Grounded in `PlayerCharacter.java:5331`
    /// (`(load == Load.MEDIUM) ? -3 : (load == Load.HEAVY) ? -6 : 0`), which
    /// matches the third field of `load.lst`'s own `ENCUMBRANCE:` rows
    /// (`Light|1/3||0`, `Medium|2/3||-3`, `Heavy|1||-6`).
    ///
    /// `OverHeavyCapacity` is this crate's own deliberate choice, NOT a
    /// transcription -- flagged explicitly so nobody reads it as sourced.
    /// PCGen's ternary has no `OVERLOAD` branch and would fall through to
    /// `0`, which is plainly not "less penalising than a heavy load"; it
    /// reads as moot rather than intended, because PF1's actual rule for
    /// exceeding the heavy maximum is that the character *cannot move at
    /// all*. PCGen does model `OVERLOAD` as a real distinct state
    /// elsewhere (`case OVERLOAD -> 0` for the max-Dex cap). Reusing the
    /// heavy penalty is the conservative reading: an overloaded character
    /// is at least as hampered as a heavily loaded one. The full PF1
    /// consequence (no movement) is not modelled here -- this crate does
    /// not model movement; see `EncumbranceLevel`'s own doc comment.
    ///
    /// Note a real PF1 subtlety this does *not* fold in: the load penalty
    /// and equipped armor's penalty do not sum. PCGen takes the more
    /// punishing of the two (`bonus = Math.min(bonus, penaltyForLoad)`,
    /// `PlayerCharacter.java:5344`). Combining is the caller's job, so this
    /// method reports only the load's own contribution.
    pub fn armor_check_penalty(self) -> i16 {
        match self {
            EncumbranceLevel::Light => 0,
            EncumbranceLevel::Medium => -3,
            EncumbranceLevel::Heavy | EncumbranceLevel::OverHeavyCapacity => -6,
        }
    }
}

std::thread_local! {
    static SHEET_LOAD: std::cell::Cell<Option<EncumbranceLevel>> = const { std::cell::Cell::new(None) };
}

/// The load a sheet prints, held while that sheet computes: every engine reader of the carried load
/// ([`sheet_load`]) reads it, so the skills, max Dexterity, Armor Class and the class armor gate read
/// the one load the sheet shows (weighed with the copies' sizes, pieces, weights, containers and
/// created items, which only the sheet's caller knows). Dropping it restores the load held before.
#[must_use = "the load is held only while this value lives"]
pub struct SheetLoad(Option<EncumbranceLevel>);

impl SheetLoad {
    pub fn hold(level: EncumbranceLevel) -> SheetLoad {
        SheetLoad(SHEET_LOAD.with(|held| held.replace(Some(level))))
    }
}

impl Drop for SheetLoad {
    fn drop(&mut self) {
        SHEET_LOAD.with(|held| held.set(self.0));
    }
}

/// The load a [`SheetLoad`] holds on this thread, `None` when none is held.
pub fn sheet_load() -> Option<EncumbranceLevel> {
    SHEET_LOAD.with(std::cell::Cell::get)
}

/// The heavy load before any truncation: the `load.lst` value (extrapolated past Strength 29 as
/// [`carrying_capacity_thresholds`] does) times the size's multiplier with `added` on it.
fn exact_heavy_load_lbs(strength_score: i16, size: SizeCategory, added: f64) -> f64 {
    let clamped = strength_score.max(1);
    let (row, scale) = if clamped <= 29 {
        (clamped, 1.0)
    } else {
        let base = 20 + ((clamped - 20) % 10 + 10) % 10;
        (base, 4.0_f64.powf(f64::from((clamped - base) / 10)))
    };
    let (numerator, denominator) = size.load_capacity_ratio();
    PCGEN_LOAD_LST_HEAVY_BY_STRENGTH[(row - 1) as usize] as f64 * scale * (numerator as f64 + added * denominator as f64) / denominator as f64
}

/// The load against the exact tiers (PCGen divides the weight by the exact maximum load); the
/// printed thresholds are the truncated ones.
fn classify_encumbrance(total_weight_lbs: f64, heavy_load_lbs: f64) -> EncumbranceLevel {
    if total_weight_lbs * 3.0 <= heavy_load_lbs {
        EncumbranceLevel::Light
    } else if total_weight_lbs * 3.0 <= heavy_load_lbs * 2.0 {
        EncumbranceLevel::Medium
    } else if total_weight_lbs <= heavy_load_lbs {
        EncumbranceLevel::Heavy
    } else {
        EncumbranceLevel::OverHeavyCapacity
    }
}

/// One resolved carried item's contribution to the loadout's total weight
/// and total gp value. Both are read from the same resolved record's own
/// settled weight and price, so cost costs no
/// second corpus resolution.
#[derive(Debug, Clone, PartialEq)]
pub struct CarriedItem {
    pub item_id: String,
    pub weight_lbs: f64,
    /// The record's real corpus `COST:` token in gold pieces. `None` is a
    /// genuine corpus absence, never a fabricated zero -- a `(Base)`
    /// template record with no independent price, or an equipment modifier
    /// whose cost is a formula over the base item rather than a fixed
    /// number. An item priced `None` still contributes its weight; it
    /// simply cannot contribute to `EncumbranceComputation::total_carried_cost_gp`.
    pub cost_gp: Option<f64>,
}

/// SD-41 E1.7 (`decisions.md §25`): a copy with no corpus record (a created item) that still
/// weighs: its own stated weight under its projected state, summed like a corpus copy.
#[derive(Debug, Clone, PartialEq)]
pub struct WeighedCopy {
    pub id: String,
    pub weight_lbs: f64,
    pub active_state: ActiveState,
}

/// Real, corpus-grounded carrying-capacity/encumbrance computation for a
/// character's full carried loadout (v0.6 alpha swarm, task 5).
///
/// Weight is summed across every selection with `ActiveState::EquippedActive`
/// or `ActiveState::SelectedInactive` (both represent items the character
/// actually possesses/carries; `Absent` means not carried at all -- mirrors
/// `ActiveState`'s own doc comment). Each selection is resolved to a real
/// corpus record via `equipment_converted_resolve` (already book-agnostic -- it
/// searches the whole loaded corpus, not just Core Rulebook), then that
/// record's own settled weight is read directly (`CorpusEquipmentRecord`)
/// rather than re-looked-up in the CRB-only compiled static table this used
/// to use. An item that does not resolve to a corpus record, or resolves but
/// carries no `WT:` token, is recorded in `unresolved_item_ids`
/// rather than silently contributing a fabricated zero -- so a caller can
/// tell "this loadout weighs exactly 0 lbs" apart from "this loadout's
/// weight could not be fully verified."
#[derive(Debug, Clone, PartialEq)]
pub struct EncumbranceComputation {
    pub per_item: Vec<CarriedItem>,
    pub total_carried_weight_lbs: f64,
    /// Total gp value of every carried item that carries a real corpus
    /// `COST:` token. Items priced `None` (see `CarriedItem::cost_gp`)
    /// contribute nothing rather than a fabricated zero, so this is a
    /// floor on the loadout's value, not necessarily its full value --
    /// `per_item` retains the per-item detail needed to tell the two
    /// apart.
    pub total_carried_cost_gp: f64,
    pub thresholds: CarryingCapacityThresholds,
    pub level: EncumbranceLevel,
    pub unresolved_item_ids: Vec<String>,
    /// The max-Dex cap imposed by `level` alone (`EncumbranceLevel::
    /// max_dex_cap`). `None` under a light load. Does NOT account for any
    /// worn armor's own cap -- a consumer showing an effective cap must
    /// take the lower of this and `EquipmentEffects.max_dex_cap`.
    pub load_max_dex_cap: Option<i16>,
    /// The armor check penalty imposed by `level` alone
    /// (`EncumbranceLevel::armor_check_penalty`); `0` under a light load.
    /// Does NOT account for worn armor's own penalty, and the two do not
    /// sum -- see `EncumbranceLevel::armor_check_penalty`.
    pub load_armor_check_penalty: i16,
}

impl EncumbranceComputation {
    /// Pounds the character can still carry before passing the heavy maximum: the heavy maximum
    /// less the carried total, floored at 0 (an over-capacity load leaves nothing, not a negative).
    pub fn remaining_lbs(&self) -> f64 {
        (self.thresholds.heavy_max_lbs - self.total_carried_weight_lbs).max(0.0)
    }
}

/// Carrying capacity is scaled by `size` per PF1's size rules; see
/// `carrying_capacity_thresholds`.
///
/// This closes the "capacity is computed at Medium size" limitation this
/// function's doc comment used to carry. Creature size now has a real
/// owner (`rules_core::size::SizeCategory`, with the race mapping in
/// `rules_catalog::crb::race_tables::race_size`), so this module consumes a
/// size rather than assuming one -- which was the specific reason the
/// original implementation stopped short of fixing it.
///
/// # Still deferred, deliberately
///
/// PF1 scales more than capacity by size -- weapon damage dice, AC,
/// attack rolls, CMB/CMD, Stealth and Fly checks. **None of those apply
/// size anywhere in this crate**, and none are touched here. Each needs
/// its own corpus verification and each would change shipped numbers, so
/// they stay named gaps rather than half-applied ones. In particular a
/// Small character's weapon damage dice are still computed at Medium in
/// `resolve_weapon_damage_breakdown`.
///
/// SD-41 E1.7 (`decisions.md §25, §30`): `extra` are weighed copies with no corpus record, summed
/// under the same `Absent`-is-nothing rule; `quantities` are the pieces per copy the
/// equipment-sets file states, and a copy weighs (and costs) `record × quantity / base_quantity`.
/// A copy with no entry is one bundle, so `&[], &[]` is the figure this function always gave.
pub fn compute_encumbrance(
    equipment_selections: &[EquipmentSelection],
    corpus: &SourcePackageContent,
    strength_score: i16,
    size: SizeCategory,
    extra: &[WeighedCopy],
    quantities: &[(CopyKey, u32)],
) -> EncumbranceComputation {
    compute_encumbrance_sized(equipment_selections, corpus, strength_score, size, extra, quantities, &[], &[], &[], None)
}

/// [`compute_encumbrance`] with `item_sizes`, the copies made for another size than Medium (SD-41
/// E2.12): each weighs and costs its record × [`copy_size_multipliers`]. `size` is the wearer's.
/// `weight_overrides` (SD-42 E4.2) are the copies whose file states their own weight per unit
/// ([`copy_weight_lbs`]). `weight_factors` (SD-42 E4.7) are what each copy's pounds count toward
/// the carried total, from [`crate::rules_core::containers::contents_weight_factors`] (0 inside a
/// Bag of Holding); a copy with no entry counts in full, and its `per_item` row keeps its own weight.
/// `legs` are the wearer's ([`quadruped_load_multiplier`]); `None` is two.
#[allow(clippy::too_many_arguments)]
pub fn compute_encumbrance_sized(
    equipment_selections: &[EquipmentSelection],
    corpus: &SourcePackageContent,
    strength_score: i16,
    size: SizeCategory,
    extra: &[WeighedCopy],
    quantities: &[(CopyKey, u32)],
    item_sizes: &[(CopyKey, SizeCategory)],
    weight_overrides: &[(CopyKey, f64)],
    weight_factors: &[(CopyKey, f64)],
    legs: Option<i32>,
) -> EncumbranceComputation {
    let mut per_item = Vec::new();
    let mut unresolved_item_ids = Vec::new();
    let mut total_carried_weight_lbs = 0.0_f64;
    let mut total_carried_cost_gp = 0.0_f64;
    let keys = copy_keys(equipment_selections.iter().map(|selection| (selection.item_id.as_str(), copy_bonus(selection))));
    let suit_worn = wears_a_suit_with_gauntlets(equipment_selections, corpus);

    for (selection, key) in equipment_selections.iter().zip(&keys) {
        if selection.active_state == ActiveState::Absent {
            continue;
        }

        let Some(record) = equipment_converted_resolve(&selection.item_id, corpus) else {
            unresolved_item_ids.push(selection.item_id.clone());
            continue;
        };
        let cost = record.weight_and_cost().1;
        // A derived record stating neither reads the record it is made from.
        let stand_in = stand_in_record(record, corpus);
        let cost = cost.or_else(|| stand_in.and_then(|base| base.cost_gp));
        let bundles = copy_bundles(record, stand_in, key, quantities);

        // Weight is what makes an item *carried* for encumbrance purposes,
        // so a record with no `WT:` token is unresolved. Cost is
        // supplementary: a real corpus absence there (a formula-priced
        // modifier, an unpriced `(Base)` template) must not evict an item
        // whose weight is perfectly well known.
        let Some(weight_lbs) = copy_weight_lbs(record, stand_in, key, &selection.applied_modifiers, corpus, quantities, item_sizes, weight_overrides) else {
            unresolved_item_ids.push(selection.item_id.clone());
            continue;
        };
        let part_of_the_suit = suit_worn && (record.comes_with_a_suit || stand_in.is_some_and(|base| base.comes_with_a_suit));
        let weight_lbs = if part_of_the_suit { 0.0 } else { weight_lbs };
        let cost_gp = cost.map(|cost| cost * bundles * copy_size_multipliers(key, item_sizes).0);

        total_carried_weight_lbs += weight_lbs * weight_factors.iter().find(|(copy, _)| copy == key).map_or(1.0, |(_, factor)| *factor);
        total_carried_cost_gp += cost_gp.unwrap_or(0.0);
        per_item.push(CarriedItem { item_id: selection.item_id.clone(), weight_lbs, cost_gp });
    }

    for copy in extra.iter().filter(|copy| copy.active_state != ActiveState::Absent) {
        total_carried_weight_lbs += copy.weight_lbs;
        per_item.push(CarriedItem { item_id: copy.id.clone(), weight_lbs: copy.weight_lbs, cost_gp: None });
    }

    let worn = worn_item_stated_bonuses(equipment_selections, corpus);
    // Both are Size bonuses, which do not stack (`miscinfo.lst` BONUSSTACKS): the larger counts.
    let added = f64::from(worn.load_multiplier()).max(quadruped_load_multiplier(size, legs));
    let thresholds = thresholds_with_size_multiplier(strength_score + worn.load_score(), size, added);
    let level = classify_encumbrance(total_carried_weight_lbs, exact_heavy_load_lbs(strength_score + worn.load_score(), size, added));

    EncumbranceComputation {
        per_item,
        total_carried_weight_lbs,
        total_carried_cost_gp,
        thresholds,
        level,
        unresolved_item_ids,
        load_max_dex_cap: level.max_dex_cap(),
        load_armor_check_penalty: level.armor_check_penalty(),
    }
}

/// Whether a worn suit comes with gauntlets (CRB Gauntlet: "Medium and heavy armors (except
/// breastplate) come with a gauntlet"): an equipped item typed `Armor` and `Medium` or `Heavy`, as
/// PCGen's `PREEQUIP:1,TYPE.Medium,TYPE.Heavy` reads its types, that is not a breastplate. The types
/// are the item's own, else its record's, else its base item's.
fn wears_a_suit_with_gauntlets(equipment_selections: &[EquipmentSelection], corpus: &SourcePackageContent) -> bool {
    let Ok(types) = crate::rules_core::equipment_types::equipment_types() else { return false };
    let tags = |name: &str| {
        let key = name.strip_prefix("item:").unwrap_or(name);
        types.get(key).or_else(|| types.get(&format!("{key} (Base)")))
    };
    equipment_selections.iter().filter(|selection| selection.active_state == ActiveState::EquippedActive).any(|selection| {
        let record = equipment_converted_resolve(&selection.item_id, corpus);
        let names: Vec<&str> = std::iter::once(selection.item_id.as_str())
            .chain(record.map(|record| record.identity.as_str()))
            .chain(record.and_then(|record| record.base_item.as_deref()))
            .collect();
        let breastplate = names.iter().any(|name| name.strip_suffix(" (Base)").unwrap_or(name).eq_ignore_ascii_case("Breastplate"));
        let suit = names.iter().filter_map(|name| tags(name)).find(|tags| tags.iter().any(|tag| tag == "Armor"));
        !breastplate && suit.is_some_and(|tags| tags.iter().any(|tag| tag == "Medium" || tag == "Heavy"))
    })
}

/// What a copy's own `applied_modifiers` divide its weight by (`BONUS:EQM|WEIGHTDIV`: mithral
/// halves it), 1 when none does (SD-41 E2.6). Shared with `containers::container_loads`.
pub fn modifier_weight_divisor(applied_modifiers: &[String], corpus: &SourcePackageContent) -> f64 {
    applied_modifiers
        .iter()
        .filter_map(|id| equipment_converted_resolve(id, corpus)?.weight_divisor)
        .filter(|divisor| *divisor > 0.0)
        .map(f64::from)
        .product()
}

/// The bundles one copy weighs (`decisions.md §30`): its stated pieces over the record's (or its
/// stand-in's) `base_quantity`; a copy with no `quantities` entry is one bundle. Shared with
/// `containers::container_loads`, so a stack weighs the same in a container as on the character.
pub(crate) fn copy_bundles(
    record: &crate::rules_core::equipment_record::CorpusEquipmentRecord,
    stand_in: Option<&crate::rules_core::equipment_record::CorpusEquipmentRecord>,
    key: &CopyKey,
    quantities: &[(CopyKey, u32)],
) -> f64 {
    quantities.iter().find(|(copy, _)| copy == key).map_or(1.0, |(_, pieces)| {
        f64::from(*pieces) / f64::from(record.base_quantity.or(stand_in.and_then(|base| base.base_quantity)).unwrap_or(1).max(1))
    })
}

/// One copy's weight as the engine weighs it, on the character and in a container: one unit's weight
/// times its bundles ([`copy_bundles`]). The unit weighs what the equipment-sets file states for the
/// copy (`weight_override_lbs`, SD-42 E4.2: a `.pcg` line's own `WT`, its size and material already
/// in it), else its record's (or stand-in's) times its size's weight ([`copy_size_multipliers`])
/// over its modifiers' divisor ([`modifier_weight_divisor`]). `None` when neither states a weight.
/// The one place the engine reads a weight override.
#[allow(clippy::too_many_arguments)]
pub(crate) fn copy_weight_lbs(
    record: &crate::rules_core::equipment_record::CorpusEquipmentRecord,
    stand_in: Option<&crate::rules_core::equipment_record::CorpusEquipmentRecord>,
    key: &CopyKey,
    applied_modifiers: &[String],
    corpus: &SourcePackageContent,
    quantities: &[(CopyKey, u32)],
    item_sizes: &[(CopyKey, SizeCategory)],
    weight_overrides: &[(CopyKey, f64)],
) -> Option<f64> {
    let bundles = copy_bundles(record, stand_in, key, quantities);
    if let Some((_, lbs)) = weight_overrides.iter().find(|(copy, _)| copy == key) {
        return Some(lbs * bundles);
    }
    let weight = record.weight_and_cost().0.or_else(|| stand_in.and_then(|base| base.weight_lbs))?;
    Some(weight * bundles * copy_size_multipliers(key, item_sizes).1 / modifier_weight_divisor(applied_modifiers, corpus))
}

/// What `pieces` of a copy list at, in copper, for the sell path (SD-42 E4.2): its file's own price
/// per unit (`cost_override_copper`, a `.pcg` line's `COST`) when it states one, else `price_gp`,
/// the unit's price; a unit is a bundle of `bundle_pieces`, floored to a copper. `None` when
/// neither states a price. The one place the engine reads a price override.
pub fn copy_listed_copper(price_gp: Option<f64>, cost_override_copper: Option<u64>, pieces: u32, bundle_pieces: u32) -> Option<u64> {
    let unit = cost_override_copper.or_else(|| price_gp.map(crate::rules_core::money::gp_to_copper))?;
    Some(unit.saturating_mul(u64::from(pieces)) / u64::from(bundle_pieces.max(1)))
}

/// What a copy's size multiplies its record's `(cost, weight)` by (SD-41 E2.12); `(1, 1)` for a
/// copy `item_sizes` does not name (Medium). Shared with `containers::container_loads`.
pub(crate) fn copy_size_multipliers(key: &CopyKey, item_sizes: &[(CopyKey, SizeCategory)]) -> (f64, f64) {
    item_sizes.iter().find(|(copy, _)| copy == key).map_or((1.0, 1.0), |(_, size)| size.item_cost_and_weight_multipliers())
}

/// A copy's `+N`, as the equipment-sets file keys it: the highest `Special Ability ~ +N ~ …` it holds.
// shortcut: the same body as `damage_total::copy_bonus` (private there, outside E1.7's files); fold the two when a card owns both.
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

// ---- Starfinder 1e: bulk, not pounds ---------------------------------------------------------
//
// SD-37 E4.5. Starfinder measures what a character carries in **bulk**, and its limits are a
// fraction of the Strength score itself (SRD Carrying Capacity,
// <https://www.aonsrd.com/Equipment.aspx>). The oracle's Starfinder game mode states the same
// rule in `load.lst`'s own shape: `LOAD:<Str>|<Str>` (the load value IS the score),
// `ENCUMBRANCE:Unencumbered|1/2`, `ENCUMBRANCE:Encumbered|1`. So the Pathfinder half above
// (pounds, `load.lst` heavy column, size multipliers) does not apply, and this half carries no
// size scaling: the Starfinder rule names none.

/// One item's bulk as its record states it: a number, `L` (light) or a dash (negligible).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemBulk {
    Negligible,
    Light,
    Units(i64),
}

impl ItemBulk {
    /// The record's bulk text (`"3"`, `"L"`, `"-"`, `"—"`). Any other text (`"Varies"`) is
    /// `None`: a bulk this rule cannot add, never a guessed 0.
    pub fn parse(text: &str) -> Option<ItemBulk> {
        match text.trim() {
            "L" | "l" => Some(ItemBulk::Light),
            "-" | "\u{2014}" | "\u{2013}" => Some(ItemBulk::Negligible),
            t => t.parse::<i64>().ok().filter(|n| *n >= 0).map(ItemBulk::Units),
        }
    }
}

/// Total bulk of `(bulk, quantity)` pairs: numeric bulk adds; "every 10 items that have light
/// bulk count as 1 bulk, and fractions don't count"; negligible items add nothing (SRD Item
/// Bulk). Returns `(numeric sum, light-item count)`, so a sheet can print both terms; the total
/// is `numeric + light / 10`.
pub fn bulk_terms(items: impl IntoIterator<Item = (ItemBulk, u32)>) -> (i64, i64) {
    let mut numeric = 0;
    let mut light = 0;
    for (bulk, quantity) in items {
        match bulk {
            ItemBulk::Units(n) => numeric += n * i64::from(quantity),
            ItemBulk::Light => light += i64::from(quantity),
            ItemBulk::Negligible => {}
        }
    }
    (numeric, light)
}

/// Starfinder's two bulk limits for one Strength score (SRD Bulk Limits): up to half the
/// score (rounded down; bulk is whole) without difficulty, and the score itself as the most a
/// character can voluntarily carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BulkLimits {
    /// The most bulk carried without the encumbered condition: half the Strength score.
    pub unencumbered_max: i64,
    /// The most bulk carried without the overburdened condition: the Strength score.
    pub overburdened_above: i64,
}

pub fn bulk_limits(strength_score: i64) -> BulkLimits {
    let strength = strength_score.max(0);
    BulkLimits { unencumbered_max: strength / 2, overburdened_above: strength }
}

/// The condition a bulk total gives (SRD Bulk Limits, Encumbered, Overburdened).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulkCondition {
    Unencumbered,
    Encumbered,
    Overburdened,
}

impl BulkCondition {
    pub fn of(bulk: i64, limits: BulkLimits) -> BulkCondition {
        if bulk <= limits.unencumbered_max {
            BulkCondition::Unencumbered
        } else if bulk <= limits.overburdened_above {
            BulkCondition::Encumbered
        } else {
            BulkCondition::Overburdened
        }
    }

    /// The maximum Dexterity bonus to AC the condition allows (encumbered +2, overburdened +0),
    /// `None` when unencumbered. As with Pathfinder's [`EncumbranceLevel::max_dex_cap`], a
    /// caller combining it with worn armour's max Dex takes the lower.
    pub fn max_dex_cap(self) -> Option<i64> {
        match self {
            BulkCondition::Unencumbered => None,
            BulkCondition::Encumbered => Some(2),
            BulkCondition::Overburdened => Some(0),
        }
    }

    /// The penalty to Strength- and Dexterity-based checks (−5 encumbered or overburdened). The
    /// SRD: "If you are wearing armor, use the worse penalty (from armor or bulk) … The
    /// penalties do not stack" -- combining is the caller's job, as in Pathfinder.
    pub fn check_penalty(self) -> i64 {
        match self {
            BulkCondition::Unencumbered => 0,
            BulkCondition::Encumbered | BulkCondition::Overburdened => -5,
        }
    }

    /// The condition's speed effect, printed (a speed is not a sheet total).
    pub fn speed_text(self) -> Option<&'static str> {
        match self {
            BulkCondition::Unencumbered => None,
            BulkCondition::Encumbered => Some("each movement speed reduced by 10 feet"),
            BulkCondition::Overburdened => Some("each movement speed reduced to 5 feet"),
        }
    }
}

#[cfg(test)]
mod starfinder_bulk_tests {
    use super::*;

    #[test]
    fn item_bulk_reads_a_number_light_and_a_dash() {
        assert_eq!(ItemBulk::parse("3"), Some(ItemBulk::Units(3)));
        assert_eq!(ItemBulk::parse(" L "), Some(ItemBulk::Light));
        assert_eq!(ItemBulk::parse("-"), Some(ItemBulk::Negligible));
        assert_eq!(ItemBulk::parse("\u{2014}"), Some(ItemBulk::Negligible));
        assert_eq!(ItemBulk::parse("Varies"), None);
        assert_eq!(ItemBulk::parse("4,500"), None);
        assert_eq!(ItemBulk::parse("-1"), None);
    }

    /// The SRD's own example: 10 light items are 1 bulk, and so are 19.
    #[test]
    fn ten_light_items_are_one_bulk_and_fractions_do_not_count() {
        let total = |items: Vec<(ItemBulk, u32)>| {
            let (n, l) = bulk_terms(items);
            n + l / 10
        };
        assert_eq!(total(vec![(ItemBulk::Light, 10)]), 1);
        assert_eq!(total(vec![(ItemBulk::Light, 19)]), 1);
        assert_eq!(total(vec![(ItemBulk::Light, 9)]), 0);
        assert_eq!(total(vec![(ItemBulk::Units(2), 2), (ItemBulk::Light, 20), (ItemBulk::Negligible, 50)]), 6);
    }

    #[test]
    fn bulk_limits_are_half_the_strength_score_and_the_score() {
        assert_eq!(bulk_limits(16), BulkLimits { unencumbered_max: 8, overburdened_above: 16 });
        assert_eq!(bulk_limits(15), BulkLimits { unencumbered_max: 7, overburdened_above: 15 });
        let l = bulk_limits(10);
        assert_eq!(BulkCondition::of(5, l), BulkCondition::Unencumbered);
        assert_eq!(BulkCondition::of(6, l), BulkCondition::Encumbered);
        assert_eq!(BulkCondition::of(10, l), BulkCondition::Encumbered);
        assert_eq!(BulkCondition::of(11, l), BulkCondition::Overburdened);
        assert_eq!(BulkCondition::Encumbered.max_dex_cap(), Some(2));
        assert_eq!(BulkCondition::Overburdened.max_dex_cap(), Some(0));
        assert_eq!(BulkCondition::Unencumbered.check_penalty(), 0);
        assert_eq!(BulkCondition::Encumbered.check_penalty(), -5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;




    #[test]
    fn carrying_capacity_thresholds_match_the_cited_table_at_known_rows() {
        assert_eq!(
            carrying_capacity_thresholds(10, SizeCategory::Medium),
            CarryingCapacityThresholds { light_max_lbs: 33.0, medium_max_lbs: 66.0, heavy_max_lbs: 100.0 }
        );
        assert_eq!(
            carrying_capacity_thresholds(18, SizeCategory::Medium),
            CarryingCapacityThresholds { light_max_lbs: 100.0, medium_max_lbs: 200.0, heavy_max_lbs: 300.0 }
        );
        assert_eq!(
            carrying_capacity_thresholds(29, SizeCategory::Medium),
            CarryingCapacityThresholds { light_max_lbs: 466.0, medium_max_lbs: 933.0, heavy_max_lbs: 1400.0 }
        );
    }

    /// Strength 30 = Strength 20's row (same ones digit, one tier of +10
    /// above) multiplied by 4 -- the source table's own extrapolation rule.
    #[test]
    fn carrying_capacity_thresholds_extrapolate_beyond_strength_29() {
        assert_eq!(
            carrying_capacity_thresholds(30, SizeCategory::Medium),
            CarryingCapacityThresholds { light_max_lbs: 133.0 * 4.0, medium_max_lbs: 266.0 * 4.0, heavy_max_lbs: 400.0 * 4.0 }
        );
    }

    fn held(item_id: &str) -> EquipmentSelection {
        EquipmentSelection {
            item_id: item_id.to_owned(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        }
    }

    fn core_rulebook() -> SourcePackageContent<'static> {
        use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
        use std::path::Path;
        load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: Path::new("data/corpus/core_rulebook") }])
    }

    /// A held sheet load is read while it lives, the one held before it after, and none outside.
    #[test]
    fn a_held_sheet_load_is_read_while_it_lives() {
        assert_eq!(sheet_load(), None);
        {
            let _outer = SheetLoad::hold(EncumbranceLevel::Medium);
            {
                let _inner = SheetLoad::hold(EncumbranceLevel::Light);
                assert_eq!(sheet_load(), Some(EncumbranceLevel::Light));
            }
            assert_eq!(sheet_load(), Some(EncumbranceLevel::Medium));
        }
        assert_eq!(sheet_load(), None);
    }

    /// SD-40 E2.8: what the sheet prints as "Remaining" is the heavy maximum less what is carried,
    /// both from this computation. Strength 16 (heavy 230 lb, `load.lst` `LOAD:16|230`) carrying
    /// the Core Rulebook's Chain Shirt (25 lb) and Longsword (4 lb): 230 − 29 = 201.
    #[test]
    fn remaining_lbs_is_the_heavy_maximum_less_the_carried_weight() {
        let corpus = core_rulebook();
        let load = compute_encumbrance(&[held("Chain Shirt (Base)"), held("Longsword (Base)")], &corpus, 16, SizeCategory::Medium, &[], &[]);
        assert_eq!((load.total_carried_weight_lbs, load.thresholds.heavy_max_lbs), (29.0, 230.0), "{load:#?}");
        assert_eq!(load.remaining_lbs(), 201.0);
        let empty = compute_encumbrance(&[], &corpus, 16, SizeCategory::Medium, &[], &[]);
        assert_eq!(empty.remaining_lbs(), 230.0, "nothing carried: the whole heavy maximum remains");
    }

    /// SD-40 E2.8: a load past the heavy maximum leaves 0 lb, never a negative figure. Strength 1
    /// (heavy 10 lb) carrying the 25 lb Chain Shirt is over capacity.
    #[test]
    fn remaining_lbs_reads_zero_over_the_heavy_maximum() {
        let load = compute_encumbrance(&[held("Chain Shirt (Base)")], &core_rulebook(), 1, SizeCategory::Medium, &[], &[]);
        assert_eq!((load.level, load.thresholds.heavy_max_lbs), (EncumbranceLevel::OverHeavyCapacity, 10.0), "{load:#?}");
        assert_eq!(load.remaining_lbs(), 0.0);
    }

    /// The load is classified against the exact tier, the printed limit is the truncated one: a Small
    /// Strength 12 character (heavy 130 x 3/4 = 97.5 lb, light 32.5, printed 32) carrying 32.06 lb is
    /// lightly loaded (PCGen divides the weight by the exact maximum load).
    #[test]
    fn the_load_is_classified_against_the_exact_tier_not_the_printed_one() {
        let carried = |lbs: f64| WeighedCopy { id: "custom:pack".to_owned(), weight_lbs: lbs, active_state: ActiveState::SelectedInactive };
        let load = compute_encumbrance(&[], &core_rulebook(), 12, SizeCategory::Small, &[carried(32.06)], &[]);
        assert_eq!((load.thresholds.light_max_lbs, load.level), (32.0, EncumbranceLevel::Light), "{load:#?}");
        let load = compute_encumbrance(&[], &core_rulebook(), 12, SizeCategory::Small, &[carried(32.6)], &[]);
        assert_eq!(load.level, EncumbranceLevel::Medium, "{load:#?}");
        let load = compute_encumbrance(&[], &core_rulebook(), 10, SizeCategory::Medium, &[carried(200.0)], &[]);
        assert_eq!(load.level, EncumbranceLevel::OverHeavyCapacity, "heavy 100 lb");
    }

    /// A creature on four or more legs carries more for its size (CRB "Bigger and Smaller
    /// Creatures"; `ce__sizes.lst` `BONUS:LOADMULT|TYPE=Size|<n>|PRELEGSGTEQ:4`): a Colossal one
    /// x24, not x16, so a great wyrm with Strength 42 holds PCGen's 66560 / 133120 / 199680; a
    /// Medium one x1.5; a Fine one x1/4 from the exact load (25 lb at Strength 10, not 12 x 2).
    /// Two legs, or none stated, keep the size's multiplier. A worn Size bonus does not stack with it.
    #[test]
    fn a_four_legged_creature_carries_its_sizes_quadruped_load() {
        let tiers = |strength: i16, size: SizeCategory, legs: Option<i32>| {
            let t = compute_encumbrance_sized(&[], &core_rulebook(), strength, size, &[], &[], &[], &[], &[], legs).thresholds;
            (t.light_max_lbs, t.medium_max_lbs, t.heavy_max_lbs)
        };
        assert_eq!(tiers(42, SizeCategory::Colossal, Some(4)), (66560.0, 133120.0, 199680.0));
        assert_eq!(tiers(42, SizeCategory::Colossal, Some(2)), (44368.0, 88736.0, 133120.0));
        assert_eq!(tiers(42, SizeCategory::Colossal, None), tiers(42, SizeCategory::Colossal, Some(2)));
        assert_eq!(tiers(10, SizeCategory::Medium, Some(4)), (50.0, 100.0, 150.0));
        assert_eq!(tiers(10, SizeCategory::Large, Some(6)), (100.0, 200.0, 300.0));
        assert_eq!(tiers(10, SizeCategory::Fine, Some(4)), (8.0, 16.0, 25.0));
    }

    /// SD-41 E1.7 (`decisions.md §25`): a created item with no corpus record ("Food", 5 lb) weighs
    /// what it states while carried, beside the corpus copies.
    fn food_pouch(active_state: ActiveState) -> WeighedCopy {
        WeighedCopy { id: "custom:food".to_owned(), weight_lbs: 5.0, active_state }
    }

    #[test]
    fn extra_weighed_copy_counts_when_carried() {
        let load = compute_encumbrance(
            &[held("Longsword (Base)")],
            &core_rulebook(),
            16,
            SizeCategory::Medium,
            &[food_pouch(ActiveState::SelectedInactive)],
            &[],
        );
        assert_eq!(load.total_carried_weight_lbs, 4.0 + 5.0, "{load:#?}");
        assert!(
            load.per_item.contains(&CarriedItem { item_id: "custom:food".to_owned(), weight_lbs: 5.0, cost_gp: None }),
            "{load:#?}"
        );
    }

    #[test]
    fn extra_weighed_copy_absent_adds_nothing() {
        let load =
            compute_encumbrance(&[held("Longsword (Base)")], &core_rulebook(), 16, SizeCategory::Medium, &[food_pouch(ActiveState::Absent)], &[]);
        assert_eq!(load.total_carried_weight_lbs, 4.0, "Not Carried adds 0: {load:#?}");
        assert_eq!(load.per_item.len(), 1, "{load:#?}");
    }

    /// SD-41 E1.7 (`decisions.md §30`): the Advanced Player's Guide `Arrow, Flight (20)` is one
    /// bundle of 20 pieces weighing 3 lb (`BASEQTY 20`, `WT 3`, `COST 2`).
    const FLIGHT_ARROWS: &str = "Arrows (Flight/20)";

    fn advanced_players_guide() -> SourcePackageContent<'static> {
        use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
        use std::path::Path;
        load_equipment_corpus(&[BookCorpusRoot { book_id: "advanced_players_guide", dir: Path::new("data/corpus/advanced_players_guide") }])
    }

    fn arrows_weighing(quantities: &[(CopyKey, u32)]) -> EncumbranceComputation {
        compute_encumbrance(&[held(FLIGHT_ARROWS)], &advanced_players_guide(), 10, SizeCategory::Medium, &[], quantities)
    }

    fn arrows_copy(ordinal: u32) -> CopyKey {
        CopyKey { item_id: FLIGHT_ARROWS.to_owned(), bonus: 0, ordinal }
    }

    #[test]
    fn piece_quantity_scales_the_bundle_weight() {
        let sixty = arrows_weighing(&[(arrows_copy(0), 60)]);
        assert_eq!((sixty.total_carried_weight_lbs, sixty.total_carried_cost_gp), (9.0, 6.0), "60 of 20 per 3 lb / 2 gp: {sixty:#?}");
        let ten = arrows_weighing(&[(arrows_copy(0), 10)]);
        assert_eq!((ten.total_carried_weight_lbs, ten.total_carried_cost_gp), (1.5, 1.0), "{ten:#?}");
    }

    /// SD-42 E4.2 (`decisions.md §6`): what the sell path lists a copy at. A copy whose file states
    /// its own price (a `.pcg` line's `COST`, "Mourn" at 315 gp over a 15 gp Longsword) lists at
    /// that, never the record's; a bundle's stated price is per bundle; a stated 0 is free, not unpriced.
    #[test]
    fn copy_override_cost_in_sell() {
        assert_eq!(copy_listed_copper(Some(15.0), Some(31_500), 1, 1), Some(31_500), "the line's price");
        assert_eq!(copy_listed_copper(Some(15.0), None, 1, 1), Some(1_500), "the record's, with none stated");
        assert_eq!(copy_listed_copper(Some(1.0), Some(300), 60, 20), Some(900), "60 pieces are 3 bundles of 300 cp");
        assert_eq!(copy_listed_copper(Some(1.0), Some(300), 10, 20), Some(150), "half a bundle");
        assert_eq!(copy_listed_copper(Some(1.0), Some(0), 1, 1), Some(0), "stated free");
        assert_eq!(copy_listed_copper(None, None, 1, 1), None, "unpriced");
    }

    /// CRB Gauntlet: "Medium and heavy armors (except breastplate) come with a gauntlet." A carried
    /// spiked gauntlet weighs nothing beside a worn medium or heavy suit that is not a breastplate
    /// (PCGen `BONUS:EQM|WEIGHTADD|-1*...|PREMULT:3,[PREEQUIP:1,TYPE.Armor],[PREEQUIP:1,TYPE.Medium,TYPE.Heavy],[!PREEQUIP:1,Breastplate]`).
    #[test]
    fn a_gauntlet_weighs_nothing_beside_a_worn_medium_or_heavy_suit_but_a_breastplate() {
        let corpus = core_rulebook();
        let carried = |item: &str| EquipmentSelection { active_state: ActiveState::SelectedInactive, equipped_or_active: false, ..held(item) };
        let gauntlet = |others: &[EquipmentSelection]| {
            let selections: Vec<EquipmentSelection> = others.iter().cloned().chain([carried("Gauntlet (Spiked)")]).collect();
            let load = compute_encumbrance(&selections, &corpus, 16, SizeCategory::Medium, &[], &[]);
            load.per_item.iter().find(|item| item.item_id == "Gauntlet (Spiked)").map(|item| item.weight_lbs)
        };
        assert_eq!(gauntlet(&[]), Some(1.0), "no armour");
        assert_eq!(gauntlet(&[held("Full Plate")]), Some(0.0), "heavy");
        assert_eq!(gauntlet(&[held("Chainmail")]), Some(0.0), "medium");
        assert_eq!(gauntlet(&[held("Breastplate")]), Some(1.0), "a breastplate comes without");
        assert_eq!(gauntlet(&[held("Chain Shirt (Base)")]), Some(1.0), "light");
        assert_eq!(gauntlet(&[carried("Full Plate")]), Some(1.0), "a suit carried, not worn");
    }

    /// The suit as the `.pcg` import makes a worn `+4 adamantine full plate`: the record `Full Plate`
    /// worn with its `+4` armour modifier, the carried gauntlet beside it. The modifier does not hide
    /// the suit's types, so the gauntlet weighs nothing.
    #[test]
    fn a_gauntlet_beside_a_worn_magic_full_plate_weighs_nothing() {
        let corpus = core_rulebook();
        let suit = EquipmentSelection { applied_modifiers: vec!["Special Ability ~ +4 ~ Armor".to_owned()], ..held("Full Plate") };
        let gauntlet = EquipmentSelection { active_state: ActiveState::SelectedInactive, equipped_or_active: false, ..held("Gauntlet (Spiked)") };
        let load = compute_encumbrance(&[suit, gauntlet], &corpus, 16, SizeCategory::Medium, &[], &[]);
        let weight = load.per_item.iter().find(|item| item.item_id == "Gauntlet (Spiked)").map(|item| item.weight_lbs);
        assert_eq!(weight, Some(0.0), "{:?}", load.per_item);
    }

    #[test]
    fn piece_quantity_absent_is_one_bundle() {
        assert_eq!(arrows_weighing(&[]).total_carried_weight_lbs, 3.0, "no entry: one bundle");
        assert_eq!(arrows_weighing(&[(arrows_copy(1), 60)]).total_carried_weight_lbs, 3.0, "another copy's entry does not apply");
    }







}
