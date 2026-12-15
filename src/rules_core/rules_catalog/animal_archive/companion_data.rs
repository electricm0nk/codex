//! Package-backed mirror of the compiled `rules_tables` module `animal_archive::companion_data` (written by `scripts/transcribe_companion_tables.py`).
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::explicit_auto_deref,
    clippy::needless_borrow,
    clippy::type_complexity
)]

use crate::rules_core::rules_catalog::companion_chassis::{
    CompanionAbilityDelivery, CompanionAbilityFacet, CompanionAbilityRecord,
    CompanionDescriptionVariant, CompanionRecord, ConditionItem, EffectCondition, NaturalAttack,
    NaturalAttackDamageBonus, SkillAbilityDiffBonus, Speed, StatAdjustment,
};
pub(crate) static COMPANIONS: crate::rules_core::rules_catalog::Table<CompanionRecord> =
    crate::rules_core::rules_catalog::Table::new("animal_archive/companion_data/COMPANIONS");
pub(crate) static COMPANION_ABILITIES: crate::rules_core::rules_catalog::Table<
    CompanionAbilityRecord,
> = crate::rules_core::rules_catalog::Table::new(
    "animal_archive/companion_data/COMPANION_ABILITIES",
);
