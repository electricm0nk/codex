//! Shared helpers hand-copied across 300+ integration test files
//! (SD-34 fable-review finding R10-F2). This module is NOT compiled as
//! its own test binary -- `tests/common/mod.rs` is only pulled in by
//! `mod common;` from the individual `tests/*.rs` binaries that need it,
//! exactly like the copies it replaces.
#![allow(dead_code)]

use codex::rules_core::character_input::{CharacterInput, load_character_input_fixture};
use codex::rules_core::pilot_compute::{ComputationExplanation, PilotBaseChassisComputation};

pub fn load(fixture: &str) -> CharacterInput {
    let result = load_character_input_fixture(fixture);
    assert!(
        result.diagnostics.is_empty(),
        "fixture should load cleanly: {:?}",
        result.diagnostics
    );
    result
        .character_input
        .expect("valid fixture should produce a character input record")
}

pub fn explanation<'a>(
    computation: &'a PilotBaseChassisComputation,
    id: &str,
) -> &'a ComputationExplanation {
    computation
        .explanations
        .iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| {
            panic!(
                "expected explanation id '{id}', got {:?}",
                computation.explanations
            )
        })
}

pub fn has_explanation(computation: &PilotBaseChassisComputation, id: &str) -> bool {
    computation.explanations.iter().any(|e| e.id == id)
}

/// The classes that own a casting block: the engine's `casting_stat` roster
/// (`src/rules_core/pilot_compute/class_casting_tables.rs`: its tabled casters, the caster-level rules,
/// the psionic manifesters, the paladin, the ranger and the kineticist). A class outside this list
/// has no casting block, so a casting-shaped id under it is a leak, not a block.
const CASTING_CLASSES: &[&str] = &[
    // tabled casters
    "antipaladin", "inquisitor", "oracle", "summoner", "unchained_summoner", "guardian_naga",
    "sorcerer_cleric_arcane", "spirit_naga", "adept", "medium", "mesmerist", "occultist", "psychic",
    "psychic_detective", "spiritualist", "vcabalist", "vwarlock", "magus",
    // caster-level rules
    "bard", "cleric", "druid", "sorcerer", "wizard", "alchemist", "witch", "arcanist", "bloodrager",
    "hunter", "investigator", "shaman", "skald", "warpriest",
    // psionic manifesters
    "psion", "cryptic", "tactician", "dread", "wilder", "marksman", "psychic_warrior", "vitalist",
    // the rest of the roster
    "paladin", "ranger", "kineticist",
];

/// True for an explanation id that belongs to a held casting class's casting block: its class
/// level, caster level, concentration, and its per-day, base, known and save-DC rows per spell
/// level. A multiclass mix gives every held casting class such a block, so the multiclass
/// negative controls (which assert the mix gains none of the class's own bounded chassis
/// explanations) must not count these. Mirrors `casting_key` in
/// `src/rules_core/pilot_compute/spellcasting.rs` exactly: the same segment counts (3 or 4 for the
/// level rows, 4 or 5 for the per-spell-level rows, the extra segment being `spontaneous` or
/// `partial_caster`, and a book segment for `class_spell`), and only for a class in [`CASTING_CLASSES`].
pub fn is_held_casting_block_id(id: &str) -> bool {
    let id = match id.strip_prefix("multiclass.") {
        Some(rest) => match rest.split_once('.') {
            Some((_, tail)) => tail,
            None => return false,
        },
        None => id,
    };
    let segments: Vec<&str> = id.split('.').collect();
    let casts = |class: &str| CASTING_CLASSES.contains(&class);
    let spell_level = |level: &str| {
        level
            .strip_prefix("spell_level_")
            .or_else(|| level.strip_prefix("extract_level_"))
            .is_some_and(|n| n.parse::<u8>().is_ok())
    };
    let row_kind = |kind: &str| {
        matches!(
            kind,
            "total_spells_per_day" | "total_extracts_per_day" | "base_spells_per_day" | "spell_save_dc" | "extract_save_dc" | "spells_known"
        )
    };
    match segments.as_slice() {
        ["class_chassis", class, "class_level" | "caster_level" | "concentration"] => casts(class),
        ["class_chassis", class, "partial_caster", "effective_caster_level"] => casts(class),
        ["class_chassis", class, kind, level] => casts(class) && row_kind(kind) && spell_level(level),
        ["class_chassis", class, "spontaneous" | "partial_caster", kind, level] => casts(class) && row_kind(kind) && spell_level(level),
        // `class_spell.<book>.<class>...`: the book is not the class.
        ["class_spell", _book, class, kind, level] => casts(class) && row_kind(kind) && spell_level(level),
        ["class_spell", _book, class, "spontaneous" | "partial_caster", kind, level] => casts(class) && row_kind(kind) && spell_level(level),
        _ => false,
    }
}

/// SD-36 Epic F3d (decisions.md §14): the multiclass negative controls' assertion (b),
/// STATUS PARITY with the class alone. Formerly "must stay claim-blocked in this slice".
///
/// The mix (`mix_fixture`, this class's own fixture widened to a Class+Fighter mix) must
/// get the same receipt status as the unmodified class-alone fixture, and the same
/// claim-blocking diagnostic set once the fold's `multiclass.<class>.` re-scope is
/// stripped (the F3b `class_dispatch` precedent,
/// `..._computes_exactly_when_it_computes_alone`). A Computed class stays Computed in a
/// mix; a class blocked alone stays blocked on exactly its own lines -- no line lost, no
/// multiclass-only line added. Vacuity guard: the mix loads at least two classes and more
/// than the class alone.
pub fn assert_multiclass_status_parity(label: &str, alone_fixture: &str, mix_fixture: &str) {
    use codex::rules_core::pilot_compute::build_pilot_headless_receipt;
    use std::collections::BTreeSet;

    let alone = load(alone_fixture);
    let mix = load(mix_fixture);
    assert!(
        mix.chosen.class_levels.len() >= 2,
        "{label}: the mix must load at least two classes: {:?}",
        mix.chosen.class_levels
    );
    assert!(
        alone.chosen.class_levels.len() < mix.chosen.class_levels.len(),
        "{label}: the mix must load more classes than the class alone: alone {:?}, mix {:?}",
        alone.chosen.class_levels,
        mix.chosen.class_levels
    );
    let rescopes: Vec<String> = mix
        .chosen
        .class_levels
        .iter()
        .map(|cl| format!("multiclass.{}.", cl.class_id.strip_prefix("class:").unwrap_or(&cl.class_id)))
        .collect();
    let alone_receipt = build_pilot_headless_receipt(&alone);
    let mix_receipt = build_pilot_headless_receipt(&mix);
    let alone_blockers: BTreeSet<String> = alone_receipt
        .computation
        .diagnostics
        .iter()
        .filter(|d| d.claim_blocking)
        .map(|d| d.id.clone())
        .collect();
    let mix_blockers: BTreeSet<String> = mix_receipt
        .computation
        .diagnostics
        .iter()
        .filter(|d| d.claim_blocking)
        .map(|d| {
            rescopes
                .iter()
                .find_map(|p| d.id.strip_prefix(p.as_str()))
                .unwrap_or(&d.id)
                .to_owned()
        })
        .collect();
    assert_eq!(
        mix_receipt.status, alone_receipt.status,
        "{label}: the mix's receipt status must equal the class alone's; mix blockers \
         {mix_blockers:?}, alone blockers {alone_blockers:?}"
    );
    assert_eq!(
        mix_blockers, alone_blockers,
        "{label}: the mix's claim-blocking set (multiclass.<class>. re-scope stripped) must \
         equal the class alone's"
    );
}
