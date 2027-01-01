//! v0.6 alpha swarm: engine-derived per-class state dump for the operator's
//! status dashboard.
//!
//! Run via `cargo run --bin v06_class_state_dump`; emits JSON on stdout.
//!
//! **Why this exists.** The operator's dashboard
//! (`~/swarm-observer/PF1e-dashboard.html`) used to derive its 27-class
//! status matrix by regex-scraping hand-written English prose out of
//! `docs/release/v0.6/SWARM_REPORT.md`. Prose drifts the moment somebody
//! forgets to edit it, so the matrix could never be trusted. The engine
//! already knows the truth: a class either reaches
//! `HeadlessReceiptStatus::Computed` through the real compute pipeline or
//! it does not, and when it does not, the claim-blocking diagnostics name
//! the specific remaining gap. This binary dumps exactly that, so the
//! dashboard reads code instead of prose.
//!
//! **Input posture.** Every class is run through the *real fixed loadout*
//! `apps/desktop/src-tauri/src/pf1_adapter.rs`'s `compose_character_input`
//! actually composes for a freshly created character — not a bare,
//! choice-free skeleton. That is the posture the operator's question
//! ("can a user build this class in the app yet?") is actually about.
//! Concretely, this reuses the existing, already-established construction:
//!
//! 1. Load `tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt`
//!    — the same shared fixture `tests/character_records/rogue_on_starting_loadout_computes.rs` already
//!    uses for exactly this purpose, and which that test verified is
//!    byte-for-byte the shape `compose_character_input` produces (race,
//!    ability scores, feats, skill allocations, equipment selections).
//! 2. Swap in the class under test at level 1 (`apply_level_up`'s and
//!    `compose_character_input`'s own single-class shape).
//! 3. Apply the same class-conditional canonical choice/spell seeds
//!    `compose_character_input` applies — Wizard's school specialization +
//!    starter spellbook, Arcanist's Metamagic Knowledge + starter
//!    spellbook, Sorcerer's bloodline + arcane bond, Cleric's domain,
//!    Druid's nature bond, Monk's bonus feat, Cavalier's Order,
//!    Inquisitor's domain, and Oracle's Mystery + Curse. See
//!    `codex::rules_core::class_seeds::canonical_seeds_for` (SD-36 Epic F,
//!    factored out so `src/bin/class_census.rs` can reuse it without
//!    duplicating the table); each seed cites the `pf1_adapter.rs` block
//!    it mirrors.
//!
//! **Level sweep.** Each class is run at every level in `1..=20`, not at a
//! single level. That is not decoration. Paladin and Ranger are blocked
//! *only* at their first level (that chassis slice defers the hybrid spell
//! burden; every later level reaches `Computed`), whereas Monk is blocked at
//! every level. Reporting one level would flatten those two very different
//! situations into the same word. A class counts as complete here only when
//! every swept level reaches `Computed`.
//!
//! Nothing here computes or fabricates a status: `build_pilot_headless_receipt`
//! does that, and this binary only serialises what it returns.
//!
//! This binary is an operator/ops surface (like `gen_cache_acg`), not an
//! app runtime surface — nothing in the shipped app calls it.

use std::path::PathBuf;
use std::process::Command;

use codex::rules_core::character_input::{CharacterInput, load_character_input_fixture};
use codex::rules_core::class_seeds::{FIXTURE_RELATIVE_PATH, canonical_seeds_for, input_for};
use codex::rules_core::pilot_compute::{HeadlessReceiptStatus, build_pilot_headless_receipt};
use codex::rules_core::rules_catalog::acg::AcgClassId;
use codex::rules_core::rules_catalog::apg::ApgClassId;
use codex::rules_core::rules_catalog::crb::class_tables::ClassId;
use codex::rules_core::rules_catalog::pathfinder_unchained::class_chassis::PuClassId;

/// The level range every class is swept over. 20 is PF1's own class ceiling
/// and the `MAXLEVEL:20` every CRB/APG/ACG class table already declares.
const MAX_LEVEL: u8 = 20;

/// One claim-blocking diagnostic, plus exactly which levels it fires at.
struct BlockingDiagnostic {
    id: String,
    message: String,
    levels: Vec<u8>,
}

/// One class's real, engine-derived state across the whole level sweep.
struct ClassState {
    id: String,
    book: &'static str,
    /// Every level in 1..=MAX_LEVEL reaches `Computed`.
    computed: bool,
    /// The creation posture specifically -- what a freshly made character of
    /// this class does in the app today.
    computed_at_level_1: bool,
    levels_computed: Vec<u8>,
    levels_blocked: Vec<u8>,
    blocking: Vec<BlockingDiagnostic>,
    /// SD-36 F4a: every canonical choice seed the sweep applied
    /// (`class_seeds::canonical_seeds_for`, the one seed table the app's
    /// `compose_character_input` also imports), with the first level it is
    /// applied at -- so the dump states the posture it measured.
    seeds: Vec<(String, String, u8)>,
}

/// Lowercase corpus name for a CRB class. `ApgClassId`/`AcgClassId` already
/// expose their own `name()`; `crb::class_tables::ClassId` does not, so this
/// exhaustive `match` supplies the same thing (and the compiler enforces that
/// a newly added CRB class cannot be silently omitted from the dashboard).
fn crb_class_name(class_id: ClassId) -> &'static str {
    match class_id {
        ClassId::Barbarian => "barbarian",
        ClassId::Bard => "bard",
        ClassId::Cleric => "cleric",
        ClassId::Druid => "druid",
        ClassId::Fighter => "fighter",
        ClassId::Monk => "monk",
        ClassId::Paladin => "paladin",
        ClassId::Ranger => "ranger",
        ClassId::Rogue => "rogue",
        ClassId::Sorcerer => "sorcerer",
        ClassId::Wizard => "wizard",
    }
}

/// Sweep one class across every level and collect its real engine state.
fn state_for(fixture: &CharacterInput, class_name: &str, book: &'static str) -> ClassState {
    let mut levels_computed = Vec::new();
    let mut levels_blocked = Vec::new();
    // Preserves first-seen diagnostic order rather than sorting, so the
    // dashboard reads the engine's own emission order.
    let mut blocking: Vec<BlockingDiagnostic> = Vec::new();
    let mut seeds: Vec<(String, String, u8)> = Vec::new();

    for level in 1..=MAX_LEVEL {
        for choice in canonical_seeds_for(class_name, level).0 {
            if !seeds.iter().any(|(set, selection, _)| *set == choice.choice_set_id && *selection == choice.selection_id) {
                seeds.push((choice.choice_set_id, choice.selection_id, level));
            }
        }
        let input = input_for(fixture, class_name, level);

        // A panic inside the compute pipeline is itself a real, reportable
        // blocker -- an operator dashboard that crashed instead of naming it
        // would be hiding the worst kind of gap. `build_pilot_headless_receipt`
        // takes `&CharacterInput` (plain owned data, no interior mutability),
        // so there is no torn state to observe after an unwind here.
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            build_pilot_headless_receipt(&input)
        }));

        let receipt = match outcome {
            Ok(receipt) => receipt,
            Err(payload) => {
                let detail = payload
                    .downcast_ref::<&str>()
                    .map(|s| (*s).to_owned())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "<non-string panic payload>".to_owned());
                levels_blocked.push(level);
                let id = "engine.panic".to_owned();
                match blocking.iter_mut().find(|b| b.id == id) {
                    Some(existing) => existing.levels.push(level),
                    None => blocking.push(BlockingDiagnostic {
                        id,
                        message: format!(
                            "the compute pipeline PANICS for class:{class_name} at this level \
                             instead of returning a receipt, so no status can be derived: \
                             {detail}"
                        ),
                        levels: vec![level],
                    }),
                }
                continue;
            }
        };

        if receipt.status == HeadlessReceiptStatus::Computed {
            levels_computed.push(level);
        } else {
            levels_blocked.push(level);
        }
        for d in receipt.computation.diagnostics.iter().filter(|d| d.claim_blocking) {
            match blocking.iter_mut().find(|b| b.id == d.id) {
                Some(existing) => {
                    // The engine legitimately emits the same diagnostic more
                    // than once per computation; the dashboard wants the set
                    // of affected levels, not a multiset.
                    if existing.levels.last() != Some(&level) {
                        existing.levels.push(level);
                    }
                }
                None => blocking.push(BlockingDiagnostic {
                    id: d.id.clone(),
                    message: d.message.clone(),
                    levels: vec![level],
                }),
            }
        }
    }

    ClassState {
        id: class_name.to_owned(),
        book,
        computed: levels_blocked.is_empty(),
        computed_at_level_1: levels_computed.first() == Some(&1),
        levels_computed,
        levels_blocked,
        blocking,
        seeds,
    }
}

fn real_now_iso8601() -> String {
    let output = Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .expect("system `date` must be available to stamp generated_at");
    String::from_utf8(output.stdout)
        .expect("date output is valid UTF-8")
        .trim()
        .to_string()
}

fn main() {
    let fixture_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_RELATIVE_PATH);
    let fixture_text = match std::fs::read_to_string(&fixture_path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("could not read {}: {e}", fixture_path.display());
            std::process::exit(1);
        }
    };

    let load = load_character_input_fixture(&fixture_text);
    if !load.diagnostics.is_empty() {
        eprintln!(
            "shared deterministic fixture failed to load cleanly: {:?}",
            load.diagnostics
        );
        std::process::exit(1);
    }
    let Some(fixture) = load.character_input else {
        eprintln!("shared deterministic fixture produced no CharacterInput record");
        std::process::exit(1);
    };

    // Silence the default panic printer for the duration of the sweep: every
    // panic is caught, its payload is preserved verbatim in the class's own
    // `engine.panic` blocking diagnostic, and letting the default hook also
    // dump dozens of backtraces to stderr would bury the real signal.
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));

    let mut states = Vec::new();
    for class_id in ClassId::ALL {
        states.push(state_for(&fixture, crb_class_name(*class_id), "CRB"));
    }
    for class_id in ApgClassId::ALL {
        states.push(state_for(&fixture, class_id.name(), "APG"));
    }
    for class_id in AcgClassId::ALL {
        states.push(state_for(&fixture, class_id.name(), "ACG"));
    }
    // SD-27 (2026-07-31): Pathfinder Unchained's four classes. They are
    // REPLACEMENTS for their Core Rulebook / Advanced Player's Guide
    // namesakes, not additions, so they appear here as four additional
    // rows alongside -- never instead of -- `barbarian`, `monk`, `rogue`
    // and `summoner`. Both members of each pair must keep computing; the
    // dump is where a collision between them would show up first.
    for class_id in PuClassId::ALL {
        states.push(state_for(&fixture, class_id.name(), "PU"));
    }

    std::panic::set_hook(previous_hook);

    let classes: Vec<serde_json::Value> = states
        .iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id,
                "book": s.book,
                "computed": s.computed,
                "status": if s.computed { "Computed" } else { "Blocked" },
                "computed_at_level_1": s.computed_at_level_1,
                "levels_computed": s.levels_computed,
                "levels_blocked": s.levels_blocked,
                "canonical_seeds": s
                    .seeds
                    .iter()
                    .map(|(set, selection, from_level)| serde_json::json!({
                        "choice_set_id": set,
                        "selection_id": selection,
                        "from_level": from_level,
                    }))
                    .collect::<Vec<_>>(),
                "blocking_diagnostics": s
                    .blocking
                    .iter()
                    .map(|b| serde_json::json!({
                        "id": b.id,
                        "message": b.message,
                        "levels": b.levels,
                    }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();

    let computed_count = states.iter().filter(|s| s.computed).count();
    let document = serde_json::json!({
        "generated_at": real_now_iso8601(),
        "generated_by": "cargo run --bin v06_class_state_dump",
        "source_of_truth": "codex::rules_core::pilot_compute::build_pilot_headless_receipt",
        "input_posture": format!(
            "{FIXTURE_RELATIVE_PATH} with the class swapped to the class under test, swept over \
             levels 1-{MAX_LEVEL}, plus the canonical per-class choice/spell seeds \
             compose_character_input applies (pf1_adapter.rs). A class counts as computed only \
             when every level in the sweep reaches HeadlessReceiptStatus::Computed."
        ),
        "max_level": MAX_LEVEL,
        "class_count": states.len(),
        "computed_count": computed_count,
        "blocked_count": states.len() - computed_count,
        "classes": classes,
    });

    println!(
        "{}",
        serde_json::to_string_pretty(&document).expect("dashboard document is serialisable")
    );
}
