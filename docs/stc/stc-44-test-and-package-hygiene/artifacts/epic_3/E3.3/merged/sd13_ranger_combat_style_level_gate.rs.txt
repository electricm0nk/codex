//! SD13-E5 Ranger Combat Style level-gate correction slice.
//!
//! This cycle was originally scoped to ground the Ranger's level-1
//! archery-vs-two-weapon-combat style CHOICE as a bounded +0 recognition record,
//! mirroring the Favored Enemy choice-recognition idiom. Sanity-checking that
//! premise against the PF1 Core Rulebook Ranger class table (verified against the
//! d20pfsrd Ranger class reference) showed the premise itself was wrong: PF1 grants
//! Combat Style Feat -- the archery-vs-two-weapon-combat style choice AND its first
//! bonus feat -- TOGETHER at 2nd level, not split across a level-1 choice and a
//! level-2 feat grant. There is no separate level-1 combat-style choice to
//! recognize -- mirroring how a prior cycle discovered the Paladin mercy blocker
//! wrongly cited "level-6" instead of "level-3".
//!
//! Given that correction, and given that Ranger level-2+ progression is out of
//! scope for this cycle (the row's chassis seam, `is_single_class_ranger_level1`,
//! stays gated to level 1 only), the honest grounding available this cycle is a
//! level-gate ABSENCE record (value 0) for combat style at level 1 -- mirroring the
//! Paladin mercy level-gate idiom (`class_chassis.paladin.level_gate.mercy`), not a
//! choice-recognition record. This retires the
//! `class_feature.ranger.combat_style.unsupported` claim-blocking diagnostic, which
//! itself carried the mistaken level-1/level-2 split framing.
//!
//! This proof file pins the corrected framing as its own dedicated test surface.
//! The broader Ranger per-pillar decomposition file
//! (`sd13_ranger_level1_chassis_and_class_feature_separation.rs`) also exercises
//! the same production record as part of its full per-pillar sweep; both files
//! must stay green together.

use codex::rules_core::pilot_compute::compute_pilot_base_chassis;
mod common;
use common::load;

const RANGER_FIXTURE: &str =
    include_str!("fixtures/rules_core/pf1_human_ranger_level1_sd13_deterministic_input.txt");

// STC-44 E3.3: the level-gate value, detail and retired-blocker assertions this test also made run once,
// in the Ranger level-1 chassis and class-feature separation tests on the same fixture; the choice-record
// assertion below is the one only this file makes.
#[test]
fn ranger_level1_combat_style_is_grounded_as_a_correct_level_gate_absence_not_a_choice() {
    let input = load(RANGER_FIXTURE);
    let computation = compute_pilot_base_chassis(&input);

    assert!(
        !computation
            .explanations
            .iter()
            .any(|e| e.id == "class_chassis.ranger.combat_style_choice"),
        "no level-1 combat-style CHOICE record may be fabricated -- PF1 grants the style choice \
         together with its first bonus feat at 2nd level, not at 1st: {:?}",
        computation.explanations
    );
}

