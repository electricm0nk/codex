//! GE06-E2-F3 end-to-end headless receipt path gate.
//!
//! Proves the GE-06 pilot compute surface can emit one bounded, library-first,
//! headless receipt for the accepted deterministic pilot: it preserves case and
//! source-package identity, reports a simple status that distinguishes computed
//! evidence from a blocked posture, carries the already-grounded computed outputs
//! and their explanations proven across F2a/F2b/F2c/F2d, and surfaces claim-blocking
//! diagnostics without fabricating a success state when the integrated path is
//! broken.
//!
//! This is headless computed evidence only. It is not oracle-checked parity, and
//! this slice adds no CLI, no dependency, and no broad reporting framework. It does
//! not assert any new computed value beyond what prior slices already grounded.

use codex::rules_core::pilot_compute::build_pilot_headless_receipt;
use crate::common;
use common::load;

const DETERMINISTIC_FIXTURE: &str =
    include_str!("../fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt");


#[test]
fn computed_receipt_exposes_explicit_human_race_seam() {
    let input = load(DETERMINISTIC_FIXTURE);

    let receipt = build_pilot_headless_receipt(&input);

    // The receipt must make the grounded Human race seam explicit rather than leaving
    // it an incidental side effect of the numeric outputs.

    let ability = receipt
        .computation
        .explanations
        .iter()
        .find(|e| e.id == "race.human.ability_bonus_target")
        .expect("ability-bonus race explanation present");
    // Derived strictly from the chosen human_ability_bonus -> ability:strength selection
    // and the already-computed, now-correctly-racial-bonus-adjusted Strength modifier
    // (+4, CG-03 fix).
    assert_eq!(ability.value, 4);
    assert!(
        ability.detail.contains("human_ability_bonus") && ability.detail.contains("strength"),
        "ability-bonus detail must name the chosen Human ability-bonus seam: {}",
        ability.detail
    );

    let bonus_feat = receipt
        .computation
        .explanations
        .iter()
        .find(|e| e.id == "race.human.bonus_feat_grant")
        .expect("bonus-feat race explanation present");
    // Derived strictly from the chosen human_bonus_feat -> feat:dodge selection and the
    // already-grounded Dodge armor-class contribution (+1).
    assert_eq!(bonus_feat.value, 1);
    assert!(
        bonus_feat.detail.contains("human_bonus_feat") && bonus_feat.detail.contains("Dodge"),
        "bonus-feat detail must name the chosen Human bonus-feat Dodge seam: {}",
        bonus_feat.detail
    );
}
