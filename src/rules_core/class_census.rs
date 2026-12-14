//! The merged, corpus-wide class-id census: every distinct class id the
//! engine's registries and the converted corpus know about, in one place.
//!
//! # Why this exists
//!
//! `docs/architecture/status.md`'s "Class/level compute coverage" table
//! (measured 2026-09-20) was built by a **temporary** integration test
//! (`tests/zz_class_census.rs`) that merged eight registries into one
//! `BTreeMap<slug, Row>`, ran the sweep, and was then deleted -- "no
//! committed binary keeps a merged corpus-wide class census live day to
//! day," as that doc's own words put it. Epic F (`docs/release/
//! SD-36-consolidation/epic-f-class-completion.md` §2, batch F0) makes that
//! merge a **permanent** instrument instead of a one-time throwaway, so the
//! next time this number needs re-deriving nobody has to reconstruct the
//! merge from prose. This module is F0a: the merged registry alone --
//! no sweep, no `--json` output, no CLI (`src/bin/class_census.rs` and the
//! sweep-and-compute half are later F0 steps).
//!
//! # The eight raw sources, and the ninth that never adds a new family
//!
//! Every class id comes from exactly one of these eight raw registries,
//! claimed in this precedence order (see [`ClassFamily`]):
//!
//! 1. [`ClassId::ALL`](crate::rules_core::rules_catalog::crb::class_tables::ClassId::ALL) (CRB, `core_rulebook`)
//! 2. `ApgClassId::ALL` (APG, `advanced_players_guide`)
//! 3. `AcgClassId::ALL` (ACG, `advanced_class_guide`)
//! 4. `PuClassId::ALL` (Pathfinder Unchained, `pathfinder_unchained`)
//! 5. `UcClassId::ALL` (Ultimate Combat, `ultimate_combat`)
//! 6. `untabled_base_class_chassis::untabled_base_class_registry()` (untabled exotic base classes)
//! 7. `crb_untabled_class_chassis::covered_classes()` (CRB NPC / `Ex-*` classes)
//! 8. every converted class record, corpus-wide, whose principal rule's
//!    `tags` carry `"Prestige"` (Prestige) -- read through
//!    [`class_chassis_sheet_rules::records`], the same reader
//!    `generic_class_chassis` itself uses, over every real book directory
//!    `data/sheet_rules` actually holds (never a hand-typed book list; see
//!    [`prestige_scan_books`]).
//!
//! These eight are pairwise disjoint by construction: a converted record's
//! `TYPE:` heads make it exactly one of Base.PC (tabled), Base.NPC, `Ex-*`,
//! or Prestige, never two -- `no_class_id_sits_in_two_families` (below)
//! proves that holds for the current corpus rather than assuming it.
//!
//! `generic_class_chassis`'s own population (`covered_classes()`, 122
//! classes since SD-36 Epic F2a appended `core_rulebook` and
//! `advanced_players_guide` to its books; 78 before) is a **ninth** source,
//! folded in last. For 120 of its 122 ids it only widens an existing
//! entry's [`ClassCensusEntry::registries`] and [`ClassCensusEntry::books`]:
//! the id is already claimed by one of the eight above. An id none of the
//! eight claims is recorded under [`ClassFamily::GenericOnly`] rather than
//! silently guessed into one of the other eight --
//! `generic_only_ids_are_exactly_the_two_apg_ex_classes` pins, by name,
//! the two it holds since F2a (APG's Ex-Antipaladin and Ex-Inquisitor), so
//! any further straggler is caught by name.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
#[cfg(test)]
use std::process::Command;

#[cfg(test)]
use crate::rules_core::sheet_rule::ClassRef;

use crate::rules_core::character_input::{
    CharacterClassLevel, CharacterInput, load_character_input_fixture,
};
use crate::rules_core::class_seeds::{FIXTURE_RELATIVE_PATH, canonical_seeds_for, input_for};
use crate::rules_core::corpus_loader::live_sheet_rules;
use crate::rules_core::pilot_compute::class_chassis_sheet_rules;
use crate::rules_core::pilot_compute::crb_untabled_class_chassis;
use crate::rules_core::pilot_compute::generic_class_chassis_covered_classes;
use crate::rules_core::pilot_compute::untabled_base_class_chassis::untabled_base_class_registry;
use crate::rules_core::pilot_compute::{HeadlessReceiptStatus, build_pilot_headless_receipt};
use crate::rules_core::rules_catalog::acg::AcgClassId;
use crate::rules_core::rules_catalog::apg::ApgClassId;
use crate::rules_core::rules_catalog::crb::class_tables::ClassId;
use crate::rules_core::rules_catalog::pathfinder_unchained::class_chassis::PuClassId;
use crate::rules_core::rules_catalog::ultimate_combat::UcClassId;
use crate::rules_core::character_input::SelectedChoice;
use crate::rules_core::sheet_rule::{Applies, Choice, Cmp, Expr, Granter, Holdable, OptionSet, SpellKind};
use crate::support::paths::repo_root;

/// PF1's own character-level cap -- the ceiling every fully tabled base
/// class (CRB/APG/ACG/Pathfinder Unchained/Ultimate Combat) reads to, and
/// the same constant `docs/architecture/status.md`'s own evidence line
/// cites (`v06_class_state_dump` -> `max_level=20`).
const DEFAULT_TABLED_MAX_LEVEL: u8 = 20;

/// The partition family a census entry belongs to. A strict partition:
/// every class id is in exactly one family (`no_class_id_sits_in_two_families`).
/// Mirrors `docs/architecture/status.md`'s "Per-family breakdown" table
/// row for row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassFamily {
    Crb,
    Apg,
    Acg,
    PathfinderUnchained,
    UltimateCombat,
    UntabledExoticBase,
    CrbNpcEx,
    Prestige,
    /// Never populated today (`no_generic_only_stragglers_today`) -- the
    /// escape hatch for a class `generic_class_chassis` names that none of
    /// the eight canonical sources claims, so such a class is recorded
    /// honestly instead of guessed into one of the other eight families.
    GenericOnly,
}

impl ClassFamily {
    pub fn label(self) -> &'static str {
        match self {
            ClassFamily::Crb => "CRB",
            ClassFamily::Apg => "APG",
            ClassFamily::Acg => "ACG",
            ClassFamily::PathfinderUnchained => "Pathfinder Unchained",
            ClassFamily::UltimateCombat => "Ultimate Combat",
            ClassFamily::UntabledExoticBase => "Untabled exotic base classes",
            ClassFamily::CrbNpcEx => "CRB NPC / Ex-* classes",
            ClassFamily::Prestige => "Prestige",
            ClassFamily::GenericOnly => "generic_class_chassis-only (unclaimed by any of the eight canonical sources)",
        }
    }
}

/// One distinct class id's merged census row.
#[derive(Debug, Clone)]
pub struct ClassCensusEntry {
    pub class_id: String,
    pub family: ClassFamily,
    /// Every book this id's chassis was actually found in, across every
    /// registry that named it (deduplicated, first-seen order).
    pub books: Vec<String>,
    /// Every raw source that named this id (deduplicated, first-seen
    /// order) -- how `every_registry_is_swept_once` shows overlaps.
    pub registries: Vec<&'static str>,
    pub max_level: u8,
    pub is_prestige: bool,
    /// The position this id was first claimed at, over the registries in [`census`]'s claim
    /// order (CRB, APG, ACG, Unchained, UC, untabled, CRB NPC/Ex, Prestige, then the ninth
    /// source) and each registry's own order -- what "registry order" means for the creation
    /// roster ([`class_creation_roster`]), since the map itself is keyed by id.
    pub registry_order: usize,
}

fn add_unique(list: &mut Vec<String>, value: &str) {
    if !list.iter().any(|v| v == value) {
        list.push(value.to_string());
    }
}

fn add_registry(list: &mut Vec<&'static str>, value: &'static str) {
    if !list.contains(&value) {
        list.push(value);
    }
}

/// Every real book directory under `data/sheet_rules`, sorted -- never a
/// hand-typed list. Reuses [`crate::rules_core::settled_corpus::corpus_book_dirs`],
/// the same dynamic directory-walk `data/corpus`'s own authoring-time
/// generator and whole-corpus parity proofs already use, pointed at
/// `data/sheet_rules` instead: both are "every real book directory under a
/// corpus root, skipping `_`-prefixed bookkeeping directories," which is
/// exactly what a corpus-wide Prestige-tag sweep needs.
pub fn prestige_scan_books() -> Vec<String> {
    let root = repo_root().join("data/sheet_rules");
    let mut books: Vec<String> = crate::rules_core::settled_corpus::corpus_book_dirs(&root)
        .into_iter()
        .filter_map(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()))
        .collect();
    books.sort();
    books
}

/// One raw source's claimed ids, keyed by class id, for the overlap check
/// `no_class_id_sits_in_two_families` runs before any precedence rule
/// papers over a real collision. Test-only: `census()` itself never needs
/// the raw, pre-merge sets, only `no_class_id_sits_in_two_families` does.
#[cfg(test)]
type RawClaims = BTreeMap<&'static str, BTreeSet<String>>;

#[cfg(test)]
fn raw_claims() -> RawClaims {
    let mut raw: RawClaims = BTreeMap::new();

    let crb: BTreeSet<String> = ClassId::ALL
        .iter()
        .map(|id| format!("class:{}", format!("{id:?}").to_lowercase()))
        .collect();
    raw.insert("crb_class_id", crb);

    let apg: BTreeSet<String> =
        ApgClassId::ALL.iter().map(|id| format!("class:{}", id.name())).collect();
    raw.insert("apg_class_id", apg);

    let acg: BTreeSet<String> =
        AcgClassId::ALL.iter().map(|id| format!("class:{}", id.name())).collect();
    raw.insert("acg_class_id", acg);

    let pu: BTreeSet<String> =
        PuClassId::ALL.iter().map(|id| format!("class:{}", id.name())).collect();
    raw.insert("pu_class_id", pu);

    let uc: BTreeSet<String> =
        UcClassId::ALL.iter().map(|id| format!("class:{}", id.name())).collect();
    raw.insert("uc_class_id", uc);

    let untabled: BTreeSet<String> =
        untabled_base_class_registry().iter().map(|meta| meta.class_id.clone()).collect();
    raw.insert("untabled_base_class_registry", untabled);

    let crb_npc_ex: BTreeSet<String> =
        crb_untabled_class_chassis::covered_classes().into_iter().map(|meta| meta.class_id).collect();
    raw.insert("crb_untabled_class_chassis", crb_npc_ex);

    let books = prestige_scan_books();
    let book_refs: Vec<&str> = books.iter().map(String::as_str).collect();
    let prestige: BTreeSet<String> = class_chassis_sheet_rules::records(&book_refs)
        .into_iter()
        .filter(|(_, chassis)| chassis.tags.iter().any(|t| t == "Prestige"))
        .map(|((_, slug), _)| format!("class:{slug}"))
        .collect();
    raw.insert("prestige_tagged_record", prestige);

    raw
}

/// Every distinct class id known to the engine, merged from the eight raw
/// registries plus `generic_class_chassis`'s own population. See this
/// module's doc comment for the precedence rule and why the ninth source
/// never introduces a new family (short of the honestly-named
/// `ClassFamily::GenericOnly` escape hatch).
pub fn census() -> BTreeMap<String, ClassCensusEntry> {
    let mut entries: BTreeMap<String, ClassCensusEntry> = BTreeMap::new();

    let claim = |entries: &mut BTreeMap<String, ClassCensusEntry>,
                 class_id: String,
                 family: ClassFamily,
                 book: &str,
                 registry: &'static str,
                 max_level: u8,
                 is_prestige: bool| {
        let registry_order = entries.len();
        entries
            .entry(class_id.clone())
            .and_modify(|e| {
                add_unique(&mut e.books, book);
                add_registry(&mut e.registries, registry);
            })
            .or_insert_with(|| ClassCensusEntry {
                class_id,
                family,
                books: vec![book.to_string()],
                registries: vec![registry],
                max_level,
                is_prestige,
                registry_order,
            });
    };

    for id in ClassId::ALL {
        let class_id = format!("class:{}", format!("{id:?}").to_lowercase());
        claim(&mut entries, class_id, ClassFamily::Crb, "core_rulebook", "crb_class_id", DEFAULT_TABLED_MAX_LEVEL, false);
    }
    for id in ApgClassId::ALL {
        let class_id = format!("class:{}", id.name());
        claim(&mut entries, class_id, ClassFamily::Apg, "advanced_players_guide", "apg_class_id", DEFAULT_TABLED_MAX_LEVEL, false);
    }
    for id in AcgClassId::ALL {
        let class_id = format!("class:{}", id.name());
        claim(&mut entries, class_id, ClassFamily::Acg, "advanced_class_guide", "acg_class_id", DEFAULT_TABLED_MAX_LEVEL, false);
    }
    for id in PuClassId::ALL {
        let class_id = format!("class:{}", id.name());
        claim(&mut entries, class_id, ClassFamily::PathfinderUnchained, "pathfinder_unchained", "pu_class_id", DEFAULT_TABLED_MAX_LEVEL, false);
    }
    for id in UcClassId::ALL {
        let class_id = format!("class:{}", id.name());
        claim(&mut entries, class_id, ClassFamily::UltimateCombat, "ultimate_combat", "uc_class_id", DEFAULT_TABLED_MAX_LEVEL, false);
    }
    for meta in untabled_base_class_registry() {
        claim(
            &mut entries,
            meta.class_id.clone(),
            ClassFamily::UntabledExoticBase,
            &meta.source_book,
            "untabled_base_class_registry",
            meta.max_level,
            false,
        );
    }
    for meta in crb_untabled_class_chassis::covered_classes() {
        let slug = meta.class_id.strip_prefix("class:").unwrap_or(&meta.class_id).to_string();
        let max_level = class_chassis_sheet_rules::record("core_rulebook", &slug)
            .map(|record| record.max_level)
            .unwrap_or(DEFAULT_TABLED_MAX_LEVEL);
        claim(
            &mut entries,
            meta.class_id.clone(),
            ClassFamily::CrbNpcEx,
            "core_rulebook",
            "crb_untabled_class_chassis",
            max_level,
            false,
        );
    }

    let books = prestige_scan_books();
    let book_refs: Vec<&str> = books.iter().map(String::as_str).collect();
    for ((book, slug), chassis) in class_chassis_sheet_rules::records(&book_refs) {
        if !chassis.tags.iter().any(|t| t == "Prestige") {
            continue;
        }
        let class_id = format!("class:{slug}");
        claim(&mut entries, class_id, ClassFamily::Prestige, &book, "prestige_tagged_record", chassis.max_level, true);
    }

    // The ninth source: `generic_class_chassis`'s own population. Folded in
    // last, and never claims a family a prior source did not already
    // establish -- see this module's doc comment. A class id it names that
    // none of the eight above claimed is recorded under
    // `ClassFamily::GenericOnly`, never silently folded into an existing
    // family.
    for meta in generic_class_chassis_covered_classes() {
        let is_prestige = meta.tags.iter().any(|t| t == "Prestige");
        let registry_order = entries.len();
        entries
            .entry(meta.class_id.clone())
            .and_modify(|e| {
                add_unique(&mut e.books, &meta.book);
                add_registry(&mut e.registries, "generic_class_chassis");
            })
            .or_insert_with(|| ClassCensusEntry {
                class_id: meta.class_id.clone(),
                family: ClassFamily::GenericOnly,
                books: vec![meta.book.clone()],
                registries: vec!["generic_class_chassis"],
                max_level: meta.max_level,
                is_prestige,
                registry_order,
            });
    }

    entries
}

/// `census()`'s entries grouped by family, counted -- the partition
/// `every_registry_is_swept_once` prints in its own assertion message.
pub fn family_counts(entries: &BTreeMap<String, ClassCensusEntry>) -> BTreeMap<ClassFamily, usize> {
    let mut counts: BTreeMap<ClassFamily, usize> = BTreeMap::new();
    for entry in entries.values() {
        *counts.entry(entry.family).or_insert(0) += 1;
    }
    counts
}

// ---------------------------------------------------------------------------
// F0b: the base-class sweep and the deterministic sheet dump.
//
// F0a (above) only merges the registries; nothing here computes a status.
// F0b adds the sweep itself -- but only for NON-prestige ids. A prestige
// class alone is never a legitimate Computed measurement (it needs a
// carrier class per the entry gate, `epic-f-class-completion.md` §2) so
// prestige rows are left for the next F0 step and reported
// `"not_swept_yet"` by `src/bin/class_census.rs` rather than swept here
// with a misleading single-class posture.
// ---------------------------------------------------------------------------

/// One claim-blocking diagnostic from a class sweep, plus exactly which
/// levels it fires at. Mirrors `v06_class_state_dump`'s own
/// `BlockingDiagnostic` shape -- the two describe the same kind of evidence
/// and should describe it the same way.
#[derive(Debug, Clone)]
pub struct CensusBlockingDiagnostic {
    pub id: String,
    pub message: String,
    pub levels: Vec<u8>,
}

/// One non-prestige class's real, engine-derived state across its own
/// level sweep (`1..=entry.max_level`, alone, no other class levels).
#[derive(Debug, Clone)]
pub struct ClassSweepResult {
    pub class_id: String,
    pub family: ClassFamily,
    pub books: Vec<String>,
    pub registries: Vec<&'static str>,
    pub max_level: u8,
    pub levels_computed: Vec<u8>,
    pub levels_blocked: Vec<u8>,
    pub blocking: Vec<CensusBlockingDiagnostic>,
}

impl ClassSweepResult {
    /// Every swept level reached `HeadlessReceiptStatus::Computed`.
    pub fn computed(&self) -> bool {
        self.levels_blocked.is_empty()
    }
}

/// Load the shared deterministic pilot input fixture -- the exact same file
/// and loader `v06_class_state_dump` uses, read at runtime from
/// `CARGO_MANIFEST_DIR` rather than `include_str!`ed (this is a lib
/// function a `src/bin/*.rs` target calls, and only ever from a repo
/// checkout).
pub fn load_sweep_fixture() -> Result<CharacterInput, String> {
    let fixture_path = repo_root().join(FIXTURE_RELATIVE_PATH);
    let fixture_text = std::fs::read_to_string(&fixture_path)
        .map_err(|e| format!("could not read {}: {e}", fixture_path.display()))?;
    let load = load_character_input_fixture(&fixture_text);
    if !load.diagnostics.is_empty() {
        return Err(format!(
            "shared deterministic fixture failed to load cleanly: {:?}",
            load.diagnostics
        ));
    }
    load.character_input
        .ok_or_else(|| "shared deterministic fixture produced no CharacterInput record".to_owned())
}

/// Sweep one class -- alone, `1..=entry.max_level`, the same real fixed
/// loadout plus canonical seeds `v06_class_state_dump` uses (via
/// [`crate::rules_core::class_seeds::input_for`]) -- and collect its real
/// engine state. A panic inside the compute pipeline is itself a real,
/// reportable blocker rather than a crash (mirrors
/// `v06_class_state_dump`'s own `state_for`).
pub fn sweep_class(fixture: &CharacterInput, entry: &ClassCensusEntry) -> ClassSweepResult {
    let class_name = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);
    let mut levels_computed = Vec::new();
    let mut levels_blocked = Vec::new();
    let mut blocking: Vec<CensusBlockingDiagnostic> = Vec::new();

    for level in 1..=entry.max_level {
        let input = input_for(fixture, class_name, level);

        // Same posture as `v06_class_state_dump::state_for`: a panic is
        // caught and reported as a named blocking diagnostic rather than
        // aborting the whole sweep.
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
                    None => blocking.push(CensusBlockingDiagnostic {
                        id,
                        message: format!(
                            "the compute pipeline PANICS for {} at level {level} instead of \
                             returning a receipt, so no status can be derived: {detail}",
                            entry.class_id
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
                    // than once per computation; we want the set of
                    // affected levels, not a multiset.
                    if existing.levels.last() != Some(&level) {
                        existing.levels.push(level);
                    }
                }
                None => blocking.push(CensusBlockingDiagnostic {
                    id: d.id.clone(),
                    message: d.message.clone(),
                    levels: vec![level],
                }),
            }
        }
    }

    ClassSweepResult {
        class_id: entry.class_id.clone(),
        family: entry.family,
        books: entry.books.clone(),
        registries: entry.registries.clone(),
        max_level: entry.max_level,
        levels_computed,
        levels_blocked,
        blocking,
    }
}

/// Sweep every NON-prestige class id in `entries`, alone, `1..=max_level`
/// each. Prestige ids are deliberately excluded -- see this section's doc
/// comment above.
pub fn sweep_non_prestige(
    fixture: &CharacterInput,
    entries: &BTreeMap<String, ClassCensusEntry>,
) -> Vec<ClassSweepResult> {
    entries.values().filter(|e| !e.is_prestige).map(|e| sweep_class(fixture, e)).collect()
}

/// The full headless receipt for one class at one level, rendered as
/// stable, sorted, timestamp-free text -- what `class_census --sheet-dump`
/// prints. Explanations and diagnostics are sorted by id with a stable sort
/// (so genuine same-id repeats keep their relative emission order), which
/// is what makes two runs byte-identical regardless of any incidental
/// ordering inside the compute pipeline itself.
pub fn sheet_dump_text(fixture: &CharacterInput, class_name: &str, level: u8) -> String {
    let input = input_for(fixture, class_name, level);
    let receipt = build_pilot_headless_receipt(&input);

    let mut explanations = receipt.computation.explanations.clone();
    explanations.sort_by(|a, b| a.id.cmp(&b.id));
    let mut diagnostics = receipt.computation.diagnostics.clone();
    diagnostics.sort_by(|a, b| a.id.cmp(&b.id));

    let mut out = String::new();
    out.push_str(&format!("class: class:{class_name}\n"));
    out.push_str(&format!("level: {level}\n"));
    out.push_str(&format!("status: {:?}\n", receipt.status));
    out.push_str(&format!("explanations: {}\n", explanations.len()));
    for e in &explanations {
        out.push_str(&format!("  id={} value={} detail={}\n", e.id, e.value, e.detail));
    }
    out.push_str(&format!("diagnostics: {}\n", diagnostics.len()));
    for d in &diagnostics {
        out.push_str(&format!(
            "  id={} claim_blocking={} message={}\n",
            d.id, d.claim_blocking, d.message
        ));
    }
    out
}

// ---------------------------------------------------------------------------
// F1 §3b.3 -- the blast-radius instrument: `--sheet-dump <build>
// --with-sheet-rules` adds the converted print path (held rule ids,
// rendered sheet lines) to the same headless receipt `sheet_dump_text`
// already prints, so a before/after diff across the link-repair converter
// change classifies cleanly by prefix (`EXPL|`, `DIAG|`, `HELD|`, `LINE|`).
// ---------------------------------------------------------------------------

/// Parses a `--sheet-dump` BUILD spec for the `--with-sheet-rules` mode: one
/// `<class-id>:<level>` pair, or several joined by `+` for a multiclass mix
/// (`"fighter:4+wizard:4"`). Each segment splits on its OWN last `:` (a
/// class id already contains one, e.g. `class:fighter`) and accepts an
/// optional `class:` prefix -- the same shape
/// `src/bin/class_census.rs`'s single-class `parse_sheet_dump_arg` already
/// parses, generalized to more than one segment.
pub fn parse_sheet_dump_build(raw: &str) -> Result<Vec<(String, u8)>, String> {
    if raw.trim().is_empty() {
        return Err("--sheet-dump build spec is empty".to_owned());
    }
    raw.split('+')
        .map(|segment| {
            let (id_part, level_part) = segment.rsplit_once(':').ok_or_else(|| {
                format!("--sheet-dump expects <class-id>:<level>, got {segment:?} (whole build: {raw:?})")
            })?;
            let level: u8 = level_part
                .parse()
                .map_err(|e| format!("--sheet-dump level {level_part:?} is not a valid u8: {e}"))?;
            let class_name = id_part.strip_prefix("class:").unwrap_or(id_part);
            if class_name.is_empty() {
                return Err(format!("--sheet-dump class id is empty in {segment:?}"));
            }
            Ok((class_name.to_owned(), level))
        })
        .collect()
}

/// The real production-shaped input for a `--sheet-dump --with-sheet-rules`
/// build: one class ([`input_for`]) or a multiclass mix ([`input_for_mix`]),
/// with `race_override` substituted for the fixture's own race when given.
/// `race_override` may be a bare slug (`"dwarf"`) or already `race:`-prefixed
/// (`"race:dwarf"`) -- both reach the same `chosen.race_id` shape
/// [`CharacterFacts::from_character`] and the race table readers expect.
fn input_for_sheet_dump_build(
    fixture: &CharacterInput,
    build: &[(String, u8)],
    race_override: Option<&str>,
) -> CharacterInput {
    let mut input = match build {
        [(class_name, level)] => input_for(fixture, class_name, *level),
        classes => {
            let refs: Vec<(&str, u8)> = classes.iter().map(|(c, l)| (c.as_str(), *l)).collect();
            input_for_mix(fixture, &refs)
        }
    };
    if let Some(race) = race_override {
        input.chosen.race_id =
            if race.starts_with("race:") { race.to_owned() } else { format!("race:{race}") };
    }
    input
}

/// `class_census --sheet-dump <build> --with-sheet-rules`'s full output.
///
/// Adds the converted print path to the same headless-receipt evidence
/// [`sheet_dump_text`] prints: this build's held rule ids (`HELD|`) and
/// rendered sheet lines (`LINE|`), from the SAME `held_set`/`render_sheet`
/// calls the desktop's `sheet_lines_for` makes (`character_hub.rs`), built
/// from [`HeldSeed::from_character`]/[`CharacterFacts::from_character`]
/// exactly as that function does. It seeds no extra racial sub-traits: the
/// race resolver that supplies the desktop's `extra_race_traits` argument
/// (`resolve_racial_traits_for_character`) is desktop-crate code this
/// `rules_core`-only instrument cannot reach (§3.4a) -- a bare `HeldSeed`
/// still resolves every rule seeded by class/feat/trait/equipment/spell/
/// skill/race, just not a race's own gated sub-traits (languages, weapon
/// familiarity).
///
/// Every section is sorted by its own stable key and no timestamp appears
/// anywhere, so two runs over the same build produce byte-identical text
/// (`sheet_dump_with_rules_text_is_deterministic_across_two_runs`). When the
/// process-wide package handle ([`crate::rules_core::sheet_rule_package::package`])
/// itself is unavailable, `HELD|`/`LINE|` are replaced by one named
/// `PACKAGE_ERROR|` line -- never silently omitted, never a fabricated
/// empty held set.
pub fn sheet_dump_with_rules_text(
    fixture: &CharacterInput,
    build: &[(String, u8)],
    race_override: Option<&str>,
) -> String {
    use crate::rules_core::sheet_rule::{CharacterFacts, HeldSeed, held_set, render_sheet};

    let input = input_for_sheet_dump_build(fixture, build, race_override);
    let receipt = build_pilot_headless_receipt(&input);

    let mut out = String::new();
    let build_label = build.iter().map(|(c, l)| format!("{c}:{l}")).collect::<Vec<_>>().join("+");
    out.push_str(&format!("BUILD| {build_label}\n"));
    if let Some(race) = race_override {
        out.push_str(&format!("RACE_OVERRIDE| {race}\n"));
    }
    out.push_str(&format!("STATUS| {:?}\n", receipt.status));

    let mut explanations = receipt.computation.explanations.clone();
    explanations.sort_by(|a, b| a.id.cmp(&b.id));
    for e in &explanations {
        out.push_str(&format!("EXPL| id={} value={} detail={}\n", e.id, e.value, e.detail));
    }

    let mut diagnostics = receipt.computation.diagnostics.clone();
    diagnostics.sort_by(|a, b| a.id.cmp(&b.id));
    for d in &diagnostics {
        out.push_str(&format!("DIAG| id={} claim_blocking={} message={}\n", d.id, d.claim_blocking, d.message));
    }

    match crate::rules_core::sheet_rule_package::package() {
        Ok(package) => {
            let seed = HeldSeed::from_character(&input, &receipt.computation);
            let facts = CharacterFacts::from_character(&input, &receipt.computation).with_linked_picks(package, &seed);
            let held = held_set(package, &seed, &facts);
            let mut held_ids: Vec<&str> =
                held.rules.keys().filter(|id| !held.removed.contains(*id)).map(String::as_str).collect();
            held_ids.sort_unstable();
            for id in held_ids {
                out.push_str(&format!("HELD| {id}\n"));
            }

            let mut lines = render_sheet(package, &seed, &facts);
            lines.sort_by(|a, b| a.id.cmp(&b.id));
            for line in &lines {
                out.push_str(&format!(
                    "LINE| id={} kind={} label={} printed={} condition={}\n",
                    line.id,
                    line.kind,
                    line.label,
                    line.printed,
                    line.condition.as_deref().unwrap_or("-"),
                ));
            }
        }
        Err(reason) => {
            out.push_str(&format!("PACKAGE_ERROR| {reason}\n"));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// SD-36 Epic F1b R2/population scan (`epic-f-class-completion.md` §3b.2,
// §3b.6 "population scan"): `class_census --duplicates` reports, per
// facet-to-rule join, what the OLD (pre-R2) naive tail walk resolved to
// versus what the CORRECTED join (`sheet_line_join::rule_for_explanation`)
// resolves to -- a precise, mechanical measurement of exactly which facets
// the fix changes the answer for, over a real, named population. This
// replaces the coarse label-text proxy the print-paths investigation used
// (`desktop-print-paths.md` §4), which existed only because R2 did not
// exist yet on this branch.
// ---------------------------------------------------------------------------

/// Measurement-only reproduction of `HeldSeed::from_character`'s PRE-R2 exact-tail walk
/// (`sheet_rule.rs`, before SD-36 Epic F1b): tries `{class}_{tail}` then bare `{tail}` for each
/// leading run of the remaining dot-segments, longest first, first exact-slug hit wins. Kept
/// here, never in production code, solely so this scan can report how many facets the R2 fix
/// actually changes the answer for -- it decides nothing about what holds or prints.
fn pre_r2_naive_join(package: &crate::rules_core::sheet_rule::SheetRulePackage, class: &str, explanation_id: &str) -> Option<crate::rules_core::sheet_rule::RuleId> {
    let rest = explanation_id.strip_prefix("class_feature.").unwrap_or(explanation_id);
    let segs: Vec<&str> = rest.split('.').collect();
    for i in 0..segs.len() {
        let tail = segs[i..].join("_");
        for candidate in [format!("{class}_{tail}"), tail.clone()] {
            if let Some(id) = package.find("class_feature", &candidate) {
                return Some(id.clone());
            }
        }
    }
    None
}

/// One bespoke class-feature facet's before/after join, in one build.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DuplicateFacetRow {
    pub build: String,
    pub class: String,
    pub explanation_id: String,
    /// The PRE-R2 naive walk's answer, if any.
    pub before: Option<String>,
    /// `true` when `before` is the class's own PRINCIPAL `class_feature` rule (the exact
    /// mis-join review finding 2 names -- a facet id collapsing onto `<class_slug>` with no
    /// feature-word suffix). This is what would print a spurious, duplicate class_feature line
    /// for this class today.
    pub before_is_principal: bool,
    /// The CORRECTED join's answer: `"matched:<id>"`, `"ambiguous:<id>|<id>|..."`, or `"none"`.
    pub after: String,
    /// `true` when `before != after` (in the `Some(id) == JoinResult::Matched(id)` sense) --
    /// the R2 fix changed this facet's join.
    pub changed: bool,
}

/// Every `class_feature.*` facet a build's chassis grounds, before/after R2, for the given
/// (already-computed) build.
pub fn scan_duplicates_for_build(
    package: &crate::rules_core::sheet_rule::SheetRulePackage,
    build_label: &str,
    input: &CharacterInput,
    computation: &crate::rules_core::pilot_compute::PilotBaseChassisComputation,
) -> Vec<DuplicateFacetRow> {
    use crate::rules_core::sheet_line_join::{JoinResult, rule_for_explanation};
    use crate::rules_core::sheet_rule::HeldSeed;

    let seed = HeldSeed::from_character(input, computation);
    let mut rows = Vec::with_capacity(seed.class_features.len());
    for (class, explanation_id) in &seed.class_features {
        let before = pre_r2_naive_join(package, class, explanation_id);
        let principal = package.find("class_feature", class).cloned();
        let before_is_principal = before.is_some() && before == principal;
        let after_result = rule_for_explanation(package, class, explanation_id);
        let after = match &after_result {
            JoinResult::Matched(id) => format!("matched:{id}"),
            JoinResult::Ambiguous(ids) => format!("ambiguous:{}", ids.join("|")),
            JoinResult::None => "none".to_owned(),
        };
        let changed = match (&before, &after_result) {
            (Some(b), JoinResult::Matched(a)) => b != a,
            (Some(_), _) => true,
            (None, JoinResult::Matched(_)) => true,
            (None, _) => false,
        };
        rows.push(DuplicateFacetRow {
            build: build_label.to_owned(),
            class: class.clone(),
            explanation_id: explanation_id.clone(),
            before,
            before_is_principal,
            after,
            changed,
        });
    }
    rows
}

/// The scan's aggregate counts, plus every row (for the receipt and for naming unjoinable
/// pairs). `builds_scanned` and `facets_scanned` are this report's own stated denominators --
/// no figure here is quoted without one.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DuplicateScanReport {
    pub population: String,
    pub builds_scanned: usize,
    pub facets_scanned: usize,
    pub before_principal_mismatches: usize,
    pub after_matched: usize,
    pub after_ambiguous: usize,
    pub after_none: usize,
    pub changed_by_r2: usize,
    /// Review finding 3: named, counted prestige classes the scan could NOT build a carrier for
    /// (no converted gate, gate did not resolve to a known carrier, or no carrier at all) --
    /// `"<class_id>: <reason>"` each, straight from [`carrier_assignment`]'s own named `Err`.
    /// Never silently folded into `builds_scanned`'s denominator; the population string and the
    /// stage receipt's own denominator must both be read against `prestige_swept -
    /// prestige_skipped.len()`, not against `prestige_swept` alone.
    pub prestige_skipped: Vec<String>,
    pub rows: Vec<DuplicateFacetRow>,
}

fn summarize(population: &str, builds_scanned: usize, prestige_skipped: Vec<String>, rows: Vec<DuplicateFacetRow>) -> DuplicateScanReport {
    let before_principal_mismatches = rows.iter().filter(|r| r.before_is_principal).count();
    let after_matched = rows.iter().filter(|r| r.after.starts_with("matched:")).count();
    let after_ambiguous = rows.iter().filter(|r| r.after.starts_with("ambiguous:")).count();
    let after_none = rows.iter().filter(|r| r.after == "none").count();
    let changed_by_r2 = rows.iter().filter(|r| r.changed).count();
    DuplicateScanReport {
        population: population.to_owned(),
        builds_scanned,
        facets_scanned: rows.len(),
        before_principal_mismatches,
        after_matched,
        after_ambiguous,
        after_none,
        changed_by_r2,
        prestige_skipped,
        rows,
    }
}

/// `class_census --duplicates`'s population: every NON-prestige census entry at its own
/// `max_level` (the same denominator [`sweep_non_prestige`] already sweeps), every prestige
/// class's carrier build at its own `max_level` (one carrier per class -- the first one
/// [`determine_carriers`] names, when it can be named at all), and every row of the committed
/// multiclass mix panel ([`load_mix_panel`]). A prestige class whose carrier cannot be
/// determined contributes no row and is not counted in `builds_scanned` -- honest, not silently
/// padded.
pub fn duplicate_scan(
    fixture: &CharacterInput,
    entries: &BTreeMap<String, ClassCensusEntry>,
    package: &crate::rules_core::sheet_rule::SheetRulePackage,
) -> DuplicateScanReport {
    let mut rows = Vec::new();
    let mut builds = 0usize;
    let mut prestige_skipped = Vec::new();

    for e in entries.values().filter(|e| !e.is_prestige) {
        let slug = e.class_id.strip_prefix("class:").unwrap_or(&e.class_id);
        let input = input_for(fixture, slug, e.max_level);
        let receipt = build_pilot_headless_receipt(&input);
        builds += 1;
        rows.extend(scan_duplicates_for_build(package, &format!("{slug}:{}", e.max_level), &input, &receipt.computation));
    }

    for e in entries.values().filter(|e| e.is_prestige) {
        let slug = e.class_id.strip_prefix("class:").unwrap_or(&e.class_id).to_owned();
        // Review finding 3: every prestige entry the sweep names must be accounted for, one way
        // or the other -- `carrier_assignment` already names WHY a class cannot be carried
        // (no converted gate at all, or a gate that does not resolve to a known carrier), so a
        // class this loop cannot build a carrier for is pushed to `prestige_skipped` with that
        // reason, never silently dropped from the denominator.
        let (carriers, picks) = match carrier_choice(e) {
            Ok(choice) => (choice.carriers, choice.picks),
            Err(reason) => {
                prestige_skipped.push(reason);
                continue;
            }
        };
        let Some(carrier) = carriers.into_iter().next() else {
            prestige_skipped.push(format!("{}: carrier_assignment returned no carrier", e.class_id));
            continue;
        };
        let gate = prestige_applies_gate(&e.books, &slug)
            .expect("carrier_assignment already loaded this class's gate successfully above");
        let ge = evaluate_carrier(carrier, &gate, e.max_level);
        let input =
            input_for_mix_with_picks(fixture, &[(carrier.slug(), ge.carrier_level), (slug.as_str(), e.max_level)], &picks);
        let receipt = build_pilot_headless_receipt(&input);
        builds += 1;
        let label = format!("{}:{}+{}:{}", carrier.slug(), ge.carrier_level, slug, e.max_level);
        rows.extend(scan_duplicates_for_build(package, &label, &input, &receipt.computation));
    }

    if let Ok(panel) = load_mix_panel() {
        for row in &panel {
            let classes: Vec<(&str, u8)> = row.classes.iter().map(|(c, l)| (c.as_str(), *l)).collect();
            let input = input_for_mix(fixture, &classes);
            let receipt = build_pilot_headless_receipt(&input);
            builds += 1;
            let label = format!("mix_panel::{}", row.key);
            rows.extend(scan_duplicates_for_build(package, &label, &input, &receipt.computation));
        }
    }

    let population = format!(
        "every non-prestige census entry @ own max_level + {} of {} prestige carriers ({} named, no carrier determinable) @ own max_level + the full multiclass mix panel",
        entries.values().filter(|e| e.is_prestige).count() - prestige_skipped.len(),
        entries.values().filter(|e| e.is_prestige).count(),
        prestige_skipped.len(),
    );
    summarize(&population, builds, prestige_skipped, rows)
}

// ---------------------------------------------------------------------------
// F0c: prestige classes in the census -- the deterministic carrier build.
//
// A prestige class is never a legitimate `Computed` measurement ALONE (§2 of
// `epic-f-class-completion.md`): PF1's own entry requirements only a carrier
// build can satisfy. This section reads each prestige class's converted
// `applies` gate, picks the carrier(s) the reviewed carrier rule (review
// finding 14) names, sweeps the prestige levels 1..=max_level in that mix,
// and separately confirms the class alone is still Blocked (the negative
// control F0b already exercises the machinery for via `sweep_class`).
// ---------------------------------------------------------------------------

/// The carrier class a prestige class's converted entry gate selects.
/// Wizard/Cleric are always CRB `core_rulebook` records; Fighter is the
/// caster-less floor. `Named` (SD-36 F3c2) is a class the gate itself names
/// by level (`ClassLevel(<class>) >= n`): that class is the carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PrestigeCarrier {
    Wizard,
    Cleric,
    Fighter,
    Named(&'static str),
}

impl PrestigeCarrier {
    pub fn slug(self) -> &'static str {
        match self {
            PrestigeCarrier::Wizard => "wizard",
            PrestigeCarrier::Cleric => "cleric",
            PrestigeCarrier::Fighter => "fighter",
            PrestigeCarrier::Named(slug) => slug,
        }
    }

    /// The carrier a gate's `ClassLevel(<slug>)` term names: the three §2 carriers by their own
    /// variant, any other class as `Named` (slug interned once per process; the set is bounded by
    /// the class ids the converted gates name).
    fn for_class(slug: &str) -> PrestigeCarrier {
        match slug {
            "wizard" => PrestigeCarrier::Wizard,
            "cleric" => PrestigeCarrier::Cleric,
            "fighter" => PrestigeCarrier::Fighter,
            other => {
                static INTERNED: std::sync::OnceLock<std::sync::Mutex<BTreeSet<&'static str>>> =
                    std::sync::OnceLock::new();
                let set = INTERNED.get_or_init(|| std::sync::Mutex::new(BTreeSet::new()));
                let mut guard = set.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                let interned = match guard.get(other) {
                    Some(existing) => *existing,
                    None => {
                        let leaked: &'static str = Box::leak(other.to_owned().into_boxed_str());
                        guard.insert(leaked);
                        leaked
                    }
                };
                PrestigeCarrier::Named(interned)
            }
        }
    }

    /// The spell tradition this carrier provides, or `None` for Fighter
    /// (which provides no casting at all). A `Named` carrier is never
    /// credited with a tradition here: it is chosen for the class level the
    /// gate names, and a spell-kind term alongside it does not translate
    /// ([`choose_carriers`] refuses the pair by name).
    fn spell_kind(self) -> Option<SpellKind> {
        match self {
            PrestigeCarrier::Wizard => Some(SpellKind::Arcane),
            PrestigeCarrier::Cleric => Some(SpellKind::Divine),
            PrestigeCarrier::Fighter | PrestigeCarrier::Named(_) => None,
        }
    }

    /// This carrier's converted chassis (BAB row), from the book its converted class record is
    /// in (CRB for the three §2 carriers).
    fn chassis(self) -> Option<&'static class_chassis_sheet_rules::ClassChassis> {
        match self {
            PrestigeCarrier::Named(slug) => {
                let package = live_sheet_rules()?;
                let id = package.find("class", slug)?;
                let book = id.split(':').next()?;
                class_chassis_sheet_rules::record(book, slug)
            }
            other => class_chassis_sheet_rules::record("core_rulebook", other.slug()),
        }
    }
}

/// `lower_snake` of a converted tag or label, the way the converter slugs ids.
fn snake(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_owned()
}

/// SD-36 F3c2: the pick `class_slug` records when a gate names `option` (a converted rule id) as
/// something the character holds -- `Some` only when `option` is an option of a choice the class
/// offers, read from the class's own canonical seeds (`class_seeds`), in one of the two id spaces
/// a seed uses:
///
/// - a converted chooser (`offers: Rules` under its own id) that grants `option`
///   (`Granter::Choice(<chooser>)`): the pick is `(<chooser>, <option>)`;
/// - a legacy `choice:<pool>` id whose selections are `<ns>:<member>`: `option` carries the pool
///   as its own TYPE tag (`Sorcerer Bloodline` for `choice:sorcerer_bloodline`) AND its id is
///   `<pool>_<member>` (the oracle key `Sorcerer Bloodline ~ Draconic`): the pick is
///   `(choice:<pool>, <ns>:<member>)`.
///
/// Anything else is `None`: the term does not translate, and no pick is guessed.
fn carrier_pick_for_option(class_slug: &str, option: &str) -> Option<SelectedChoice> {
    let package = live_sheet_rules()?;
    let rule = package.rule(option)?;
    let option_slug = option.rsplit(':').next()?;
    // Every choice the class seeds by the PF1 level cap: the question is which of the class's
    // choices offers `option`, not whether that pick is due yet -- the mix is seeded at its own
    // levels by `input_for_mix_with_picks`.
    let (choices, _) = canonical_seeds_for(class_slug, DEFAULT_TABLED_MAX_LEVEL);
    choices.into_iter().find_map(|seed| {
        if let Some(chooser) = package.rule(&seed.choice_set_id)
            && matches!(&chooser.offers, Some(Choice { id, from: OptionSet::Rules { .. }, .. }) if id == &seed.choice_set_id)
        {
            return rule
                .granted_by
                .iter()
                .any(|g| matches!(&g.by, Granter::Choice(ch) if ch == &seed.choice_set_id))
                .then(|| SelectedChoice { choice_set_id: seed.choice_set_id.clone(), selection_id: option.to_owned() });
        }
        let pool = seed.choice_set_id.strip_prefix("choice:")?;
        let member = option_slug.strip_prefix(pool)?.strip_prefix('_')?;
        let (namespace, _) = seed.selection_id.split_once(':')?;
        (!member.is_empty() && rule.tags.iter().any(|t| snake(t) == pool)).then(|| SelectedChoice {
            choice_set_id: seed.choice_set_id.clone(),
            selection_id: format!("{namespace}:{member}"),
        })
    })
}

/// `true` when `expr` reads ANY caster signal -- a specific-kind
/// `HighestSpellLevel` term or a bare `CasterLevel` term (which names no
/// kind at all). Used only by [`gate_has_any_caster_signal`] to detect a
/// gate this rule cannot ground, never to pick a carrier itself.
fn expr_mentions_any_caster_signal(expr: &Expr) -> bool {
    match expr {
        Expr::HighestSpellLevel(_) | Expr::CasterLevel(_) => true,
        Expr::Sum(terms) => terms.iter().any(expr_mentions_any_caster_signal),
        Expr::Mul(a, b) | Expr::Div(a, b) | Expr::Min(a, b) | Expr::Max(a, b) => {
            expr_mentions_any_caster_signal(a) || expr_mentions_any_caster_signal(b)
        }
        Expr::Floor(inner) | Expr::Ceil(inner) => expr_mentions_any_caster_signal(inner),
        _ => false,
    }
}

/// `true` when ANY clause of `gate`, at any depth (including inside
/// `Applies::Not`/`Applies::AtLeast`), reads a caster signal -- a
/// `HighestSpellLevel` of any kind, or a bare `CasterLevel` term. This is
/// the full recursive scan the old, over-eager `gate_mentions_spell_kind`
/// used to be; kept only to detect a clause [`choose_carriers`] cannot
/// translate (finding 4's guard), never to select a carrier.
fn gate_has_any_caster_signal(gate: &Applies) -> bool {
    match gate {
        Applies::All(terms) => terms.iter().any(gate_has_any_caster_signal),
        Applies::AtLeast { of, .. } => of.iter().any(gate_has_any_caster_signal),
        Applies::Not(inner) => gate_has_any_caster_signal(inner),
        Applies::Compare { lhs, rhs, .. } => {
            expr_mentions_any_caster_signal(lhs) || expr_mentions_any_caster_signal(rhs)
        }
        _ => false,
    }
}

/// The carrier-selection rule, specified in `epic-f-class-completion.md` §2
/// (review finding 14), tightened by the F0-check fix for findings 1 and 4,
/// and widened by F3c to walk `AtLeast` / `Not` clauses with ONE rule.
///
/// Every top-level clause of the gate is translated by [`translate_clause`]
/// into what it asks of the carrier build: numeric requirements (the three
/// §2 axes), caster kinds demanded, caster kinds forbidden. An `AtLeast`
/// clause is translated by trying its branches in oracle order and taking
/// the first `n` that translate; which branch was taken is recorded in the
/// reason. `HighestSpellLevel(Any)` is read the same way, as "at least 1 of
/// Arcane, Divine" in that order. Then: wizard for a demanded Arcane term,
/// cleric for Divine, both for the dual-caster case (`mystic_theurge`),
/// wizard-else-cleric for an `Any` term (the first carrier the gate does not
/// forbid), and the fighter floor when nothing is demanded (a `Not` of a
/// spell-kind term is a prohibition, which the fighter meets). A clause that
/// carries a caster signal but does not translate -- a caster term only
/// reachable through a situational, feat, class-level or choice branch
/// (`dragon_disciple`'s spontaneous-caster clause), or a bare
/// `CasterLevel` -- makes the class `Err`, named by the clause itself,
/// never a guessed carrier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierChoice {
    pub carriers: Vec<PrestigeCarrier>,
    /// SD-36 F3c2: `(carrier slug, pick)` -- a gate-named option of a choice the carrier offers,
    /// recorded as that carrier's pick in its mix (replacing the carrier's canonical pick for
    /// the same choice).
    pub picks: Vec<(String, SelectedChoice)>,
    /// Why these carriers: the demanding term(s), every `AtLeast` branch
    /// taken, every prohibition met. Printed as the census's
    /// `carrier_reason`.
    pub reason: String,
}

/// What one entry-gate clause asks of the carrier build once translated.
#[derive(Debug, Clone, Default)]
struct CarrierDemand {
    numeric: Vec<NumericRequirement>,
    demands: Vec<SpellKind>,
    forbids: Vec<SpellKind>,
    notes: Vec<String>,
    /// SD-36 F3c2: classes a `ClassLevel(<class>) >= n` term names.
    classes: Vec<String>,
    /// SD-36 F3c2: `Holds(Rule(<option>))` targets not yet resolved to a named class's pick
    /// ([`settle_options`]).
    options: Vec<String>,
    /// SD-36 F3c2: options resolved to `(class, pick)`.
    picks: Vec<(String, SelectedChoice)>,
}

impl CarrierDemand {
    fn merge(&mut self, other: CarrierDemand) {
        for class in other.classes {
            if !self.classes.contains(&class) {
                self.classes.push(class);
            }
        }
        self.options.extend(other.options);
        self.picks.extend(other.picks);
        self.numeric.extend(other.numeric);
        for kind in other.demands {
            if !self.demands.contains(&kind) {
                self.demands.push(kind);
            }
        }
        for kind in other.forbids {
            if !self.forbids.contains(&kind) {
                self.forbids.push(kind);
            }
        }
        self.notes.extend(other.notes);
    }
}

/// `Some` when every term of `term` translates to a carrier + level: a
/// numeric requirement on one of the three §2 axes (a spell-kind term also
/// demands that kind; `Psychic` has no carrier and does not translate), a
/// `Not` of a spell-kind term (a prohibition), the converter's two
/// bookkeeping rows, an `All` of translatable terms, or an `AtLeast` whose
/// first `n` translatable branches in oracle order exist. Anything else --
/// a feat, a situational text, another class's level, a choice, a bare
/// `CasterLevel` -- does not translate.
fn translate_clause(term: &Applies) -> Option<CarrierDemand> {
    settle_options(translate_raw(term)?)
}

/// SD-36 F3c2: resolve every pending `Holds(Rule(<option>))` of `demand` to a pick of a class the
/// same demand names by level ([`carrier_pick_for_option`]). `None` when any option is not an
/// option of a choice a named class offers: the clause does not translate.
fn settle_options(mut demand: CarrierDemand) -> Option<CarrierDemand> {
    for option in std::mem::take(&mut demand.options) {
        let (class, pick) = demand
            .classes
            .iter()
            .find_map(|class| carrier_pick_for_option(class, &option).map(|pick| (class.clone(), pick)))?;
        demand.notes.push(format!(
            "Holds {option}: an option of {class}'s {} choice, seeded as its pick {}",
            pick.choice_set_id, pick.selection_id
        ));
        demand.picks.push((class, pick));
    }
    Some(demand)
}

/// Every `k`-subset of `0..len` in lexicographic (oracle) order.
fn combinations(len: usize, k: usize) -> Vec<Vec<usize>> {
    if k == 0 {
        return vec![Vec::new()];
    }
    if k > len {
        return Vec::new();
    }
    let mut out = Vec::new();
    for first in 0..=(len - k) {
        for rest in combinations(len - first - 1, k - 1) {
            let mut combo = vec![first];
            combo.extend(rest.into_iter().map(|i| i + first + 1));
            out.push(combo);
        }
    }
    out
}

fn translate_raw(term: &Applies) -> Option<CarrierDemand> {
    match term {
        Applies::All(nested) => {
            let mut demand = CarrierDemand::default();
            for t in nested {
                demand.merge(translate_raw(t)?);
            }
            Some(demand)
        }
        // The first `n` branches, in oracle order, that translate AND whose gate-named options
        // settle together (F3c2: a `Holds` option settles only against a class level another
        // taken branch names; without one it is the untranslatable term it always was).
        Applies::AtLeast { n, of } => {
            let need = usize::from(*n);
            let translated: Vec<(usize, CarrierDemand)> =
                of.iter().enumerate().filter_map(|(i, branch)| translate_raw(branch).map(|d| (i + 1, d))).collect();
            for combo in combinations(translated.len(), need) {
                let mut demand = CarrierDemand::default();
                let mut taken: Vec<usize> = Vec::new();
                for index in combo {
                    let (branch, branch_demand) = &translated[index];
                    let mut branch_demand = branch_demand.clone();
                    let label = format!("at least {n} of {}, branch {branch}", of.len());
                    for req in &mut branch_demand.numeric {
                        req.description = format!("{label}: {}", req.description);
                    }
                    demand.merge(branch_demand);
                    taken.push(*branch);
                }
                let Some(mut demand) = settle_options(demand) else { continue };
                demand.notes.push(format!(
                    "at least {n} of {}: took branch(es) {taken:?} in oracle order",
                    of.len()
                ));
                return Some(demand);
            }
            None
        }
        Applies::Holds { what: Holdable::Rule(option), .. } => {
            Some(CarrierDemand { options: vec![option.clone()], ..CarrierDemand::default() })
        }
        Applies::Not(inner) => match classify_term(inner) {
            TermClass::Numeric(NumericRequirement { axis: NumericAxis::HighestSpellLevel(kind), .. }) => {
                Some(CarrierDemand { forbids: vec![kind], ..CarrierDemand::default() })
            }
            _ => None,
        },
        other => match classify_term(other) {
            TermClass::AlwaysMet => Some(CarrierDemand::default()),
            TermClass::Numeric(req) => {
                let mut demand = CarrierDemand::default();
                if let NumericAxis::HighestSpellLevel(kind) = &req.axis {
                    if *kind == SpellKind::Psychic {
                        return None;
                    }
                    demand.demands.push(kind.clone());
                }
                if let NumericAxis::ClassLevel(class) = &req.axis {
                    demand.classes.push(class.clone());
                }
                demand.numeric.push(req);
                Some(demand)
            }
            _ => None,
        },
    }
}

/// `true` when `carrier` casts spells of `kind` (`Any` = casts at all).
fn carrier_casts(carrier: PrestigeCarrier, kind: &SpellKind) -> bool {
    match (carrier.spell_kind(), kind) {
        (Some(_), SpellKind::Any) => true,
        (Some(own), k) => own == *k,
        (None, _) => false,
    }
}

pub fn choose_carriers(gate: &Applies) -> Result<CarrierChoice, String> {
    let mut demand = CarrierDemand::default();
    for term in top_level_terms(gate) {
        match translate_clause(term) {
            Some(d) => demand.merge(d),
            None if gate_has_any_caster_signal(term) => {
                return Err(format!(
                    "a clause carries a caster term but no branch of it translates to a carrier + \
                     level (every branch needs a term outside BaseAttack / SkillRanks / \
                     HighestSpellLevel(Arcane|Divine|Any) / Not of a spell-kind term), so no \
                     carrier can be named: {term:?}"
                ));
            }
            None => {}
        }
    }
    let forbidden = |carrier: PrestigeCarrier| demand.forbids.iter().any(|k| carrier_casts(carrier, k));
    let mut carriers: Vec<PrestigeCarrier> = Vec::new();
    let mut reason: Vec<String> = Vec::new();
    // SD-36 F3c2: a class the gate names by level is the carrier. A spell-kind demand beside it
    // is not credited to the named class (its casting is not read here), so the pair is refused
    // by name rather than a carrier shown to meet half the gate.
    if !demand.classes.is_empty() {
        if !demand.demands.is_empty() {
            return Err(format!(
                "the gate names class level(s) {:?} AND demands spell kind(s) {:?}; a named-class carrier is not \
                 read for its casting, so no single carrier can be shown to meet both: {gate:?}",
                demand.classes, demand.demands
            ));
        }
        for class in &demand.classes {
            carriers.push(PrestigeCarrier::for_class(class));
            reason.push(format!("ClassLevel({class}) named -> {class}"));
        }
    }
    if demand.demands.contains(&SpellKind::Arcane) {
        carriers.push(PrestigeCarrier::Wizard);
        reason.push("HighestSpellLevel(Arcane) demanded -> wizard".to_owned());
    }
    if demand.demands.contains(&SpellKind::Divine) {
        carriers.push(PrestigeCarrier::Cleric);
        reason.push("HighestSpellLevel(Divine) demanded -> cleric".to_owned());
    }
    if carriers.is_empty() && demand.demands.contains(&SpellKind::Any) {
        let Some(carrier) =
            [PrestigeCarrier::Wizard, PrestigeCarrier::Cleric].into_iter().find(|c| !forbidden(*c))
        else {
            return Err(format!(
                "the gate demands HighestSpellLevel(Any) but forbids both caster carriers: {gate:?}"
            ));
        };
        carriers.push(carrier);
        reason.push(format!(
            "HighestSpellLevel(Any) demanded, read as at least 1 of [Arcane, Divine] in that order -> {}",
            carrier.slug()
        ));
    }
    if carriers.is_empty() {
        carriers.push(PrestigeCarrier::Fighter);
        reason.push("no caster term demanded -> fighter floor".to_owned());
    }
    if let Some(bad) = carriers.iter().find(|c| forbidden(**c)) {
        return Err(format!(
            "the gate both demands and forbids the {} carrier's spell kind: {gate:?}",
            bad.slug()
        ));
    }
    for kind in &demand.forbids {
        reason.push(format!("Not HighestSpellLevel({kind:?}) -- a prohibition the carrier meets"));
    }
    reason.extend(demand.notes);
    Ok(CarrierChoice { carriers, picks: demand.picks, reason: reason.join("; ") })
}

/// The carriers [`choose_carriers`] names, without the reason.
pub fn determine_carriers(gate: &Applies) -> Result<Vec<PrestigeCarrier>, String> {
    choose_carriers(gate).map(|choice| choice.carriers)
}

/// One translatable numeric entry-gate axis: the three shapes §2 names.
#[derive(Debug, Clone, PartialEq)]
enum NumericAxis {
    BaseAttack,
    SkillRanks,
    HighestSpellLevel(SpellKind),
    /// SD-36 F3c2: `ClassLevel(<class>) >= n` -- met only by that class as the carrier.
    ClassLevel(String),
}

#[derive(Debug, Clone)]
struct NumericRequirement {
    description: String,
    axis: NumericAxis,
    required: i32,
}

/// One top-level `applies` clause, classified into the buckets §2's carrier
/// rule and entry-gate column need.
#[derive(Debug, Clone)]
enum TermClass {
    /// No requirement stated (`Applies::Always`).
    AlwaysMet,
    /// Always includes; prints its own condition text. Counted `met`.
    Situational(String),
    /// One of the three translatable numeric axes.
    Numeric(NumericRequirement),
    /// A recognized clause the carrier build never holds by construction
    /// (a feat, alignment, deity, race, item, choice, language, ...) --
    /// unmet, not unknown: the shape is understood, the carrier just lacks
    /// it (§2: "feats, alignment, deity, race, or 'special'").
    NonNumericUnmet(String),
    /// A gate shape this rule was not told how to read. Reported `unknown`
    /// by name -- never guessed (§2's own risk clause).
    Unrecognized(String),
}

fn numeric_axis_of(e: &Expr) -> Option<NumericAxis> {
    match e {
        Expr::BaseAttack => Some(NumericAxis::BaseAttack),
        Expr::SkillRanks(_) => Some(NumericAxis::SkillRanks),
        Expr::HighestSpellLevel(kind) => Some(NumericAxis::HighestSpellLevel(kind.clone())),
        Expr::ClassLevel(class) => Some(NumericAxis::ClassLevel(class.clone())),
        _ => None,
    }
}

fn flip_cmp(op: Cmp) -> Cmp {
    match op {
        Cmp::Lt => Cmp::Gt,
        Cmp::Lte => Cmp::Gte,
        Cmp::Gt => Cmp::Lt,
        Cmp::Gte => Cmp::Lte,
        other => other,
    }
}

fn classify_term(term: &Applies) -> TermClass {
    match term {
        Applies::Always => TermClass::AlwaysMet,
        Applies::Never => TermClass::NonNumericUnmet("Never".to_owned()),
        Applies::Situational { text } => TermClass::Situational(text.clone()),
        // Two converter-added bookkeeping rows every prestige class's own
        // gate carries (§0.9: "this cycle added the class's own level
        // ceiling to the converted applies gate"): the class's own level
        // ceiling (`ClassLevel(this class) <= max_level`, trivially true
        // for a sweep already bounded to `1..=max_level`) and an
        // archetype/variant off-switch (`Var(id) == 0`, trivially true for
        // a synthetic carrier build that selects no archetype -- nothing
        // holds a nonzero contribution to it). Neither is a real PF1 entry
        // requirement a player ever evaluates, so both are recognized and
        // folded into `met`, never reported as an unmet or unknown clause.
        Applies::Compare { lhs: Expr::ClassLevel(_), op: Cmp::Lte, rhs: Expr::Const(_) } => {
            TermClass::AlwaysMet
        }
        Applies::Compare { lhs: Expr::Var(_), op: Cmp::Eq, rhs: Expr::Const(0) } => TermClass::AlwaysMet,
        Applies::Compare { lhs, op, rhs } => {
            // Only a plain `<numeric axis> {Gte|Gt|Eq} Const(n)` (either
            // order) is a translatable numeric requirement; any other
            // Compare shape is a gate this rule cannot read -- Unrecognized,
            // never guessed.
            let (axis_expr, cmp, const_expr) = match (numeric_axis_of(lhs), numeric_axis_of(rhs)) {
                (Some(_), None) => (lhs, *op, rhs),
                (None, Some(_)) => (rhs, flip_cmp(*op), lhs),
                _ => {
                    return TermClass::Unrecognized(format!(
                        "Compare {{ {lhs:?} {op:?} {rhs:?} }}"
                    ));
                }
            };
            let axis = numeric_axis_of(axis_expr).expect("checked above");
            let n = match const_expr {
                Expr::Const(n) => *n,
                other => {
                    return TermClass::Unrecognized(format!(
                        "Compare against non-constant {other:?}"
                    ));
                }
            };
            let required = match cmp {
                Cmp::Gte | Cmp::Eq => n,
                Cmp::Gt => n + 1,
                other => {
                    return TermClass::Unrecognized(format!(
                        "Compare with unsupported operator {other:?}"
                    ));
                }
            };
            let description = match &axis {
                NumericAxis::BaseAttack => format!("BaseAttack >= {required}"),
                NumericAxis::SkillRanks => format!("SkillRanks >= {required}"),
                NumericAxis::HighestSpellLevel(kind) => {
                    format!("HighestSpellLevel {kind:?} >= {required}")
                }
                NumericAxis::ClassLevel(class) => format!("ClassLevel {class} >= {required}"),
            };
            TermClass::Numeric(NumericRequirement { description, axis, required })
        }
        Applies::Holds { what, .. } => TermClass::NonNumericUnmet(format!("Holds {what:?}")),
        Applies::Chosen { choice, option } => {
            TermClass::NonNumericUnmet(format!("Chosen {{ {choice:?}, {option:?} }}"))
        }
        Applies::ItemHas { tags, n } => {
            TermClass::NonNumericUnmet(format!("ItemHas {{ {tags:?}, {n} }}"))
        }
        // A compound "at least N of ..." or negated clause is a recognized
        // gate shape (real PF1 prestige gates use it constantly -- e.g.
        // Mystic Theurge's "at least 2 of: 3 ranks Knowledge (arcana),
        // 3 ranks Knowledge (religion)"), but combinatorially satisfying an
        // N-of-M clause against a level solve is outside the three
        // translatable axes §2 names. Printed and bucketed under the
        // documented "special" category -- recognized, non-blocking, never
        // silently passed -- rather than reported `unknown` (which is
        // reserved for a shape this rule truly cannot read at all).
        Applies::AtLeast { n, of } => {
            TermClass::NonNumericUnmet(format!("special: at least {n} of {of:?}"))
        }
        Applies::Not(inner) => TermClass::NonNumericUnmet(format!("special: Not({inner:?})")),
        Applies::All(nested) => TermClass::NonNumericUnmet(format!("special: nested All({nested:?})")),
    }
}

fn top_level_terms(gate: &Applies) -> Vec<&Applies> {
    match gate {
        Applies::All(terms) => terms.iter().collect(),
        other => vec![other],
    }
}

/// Smallest level `1..=DEFAULT_TABLED_MAX_LEVEL` at which `carrier` meets
/// `req`, or `None` when it is unreachable at all -- a caster-level axis of
/// the wrong kind (the dual-caster cross term: the wizard mix can never
/// satisfy a Divine term), or a requirement past the level cap.
fn level_meeting(carrier: PrestigeCarrier, req: &NumericRequirement) -> Option<u8> {
    match &req.axis {
        NumericAxis::BaseAttack => {
            let chassis = carrier.chassis()?;
            (1..=DEFAULT_TABLED_MAX_LEVEL).find(|&level| {
                chassis
                    .row_at(level)
                    .map(|r| i32::from(r.base_attack_bonus) >= req.required)
                    .unwrap_or(false)
            })
        }
        NumericAxis::SkillRanks => {
            let level = req.required.max(1);
            (level <= i32::from(DEFAULT_TABLED_MAX_LEVEL)).then_some(level as u8)
        }
        NumericAxis::HighestSpellLevel(kind) => {
            if !carrier_casts(carrier, kind) {
                return None;
            }
            // A full caster's spell level L is first reachable at class
            // level 2L-1 (§2's own stated formula).
            let level = (2 * req.required - 1).max(1);
            (level <= i32::from(DEFAULT_TABLED_MAX_LEVEL)).then_some(level as u8)
        }
        NumericAxis::ClassLevel(class) => {
            if carrier.slug() != class {
                return None;
            }
            let level = req.required.max(1);
            (level <= i32::from(DEFAULT_TABLED_MAX_LEVEL)).then_some(level as u8)
        }
    }
}

/// The value `carrier` actually reaches at `level` on `req`'s own axis --
/// what an unmet-by-the-cap line prints (§2's stated precedence).
fn value_reached(carrier: PrestigeCarrier, req: &NumericRequirement, level: u8) -> i32 {
    match &req.axis {
        NumericAxis::BaseAttack => carrier
            .chassis()
            .and_then(|chassis| chassis.row_at(level))
            .map(|r| i32::from(r.base_attack_bonus))
            .unwrap_or(0),
        NumericAxis::SkillRanks => i32::from(level),
        NumericAxis::HighestSpellLevel(kind) => {
            if carrier_casts(carrier, kind) {
                (i32::from(level) + 1) / 2
            } else {
                0
            }
        }
        NumericAxis::ClassLevel(class) => {
            if carrier.slug() == class {
                i32::from(level)
            } else {
                0
            }
        }
    }
}

/// One carrier's real, printed entry-gate verdict against one prestige
/// class's converted gate -- non-blocking (§2: "print, do not simulate"),
/// but never silently dropped either.
#[derive(Debug, Clone)]
pub struct CarrierEntryGate {
    pub carrier: PrestigeCarrier,
    pub carrier_level: u8,
    pub status: &'static str,
    pub met: Vec<String>,
    pub unmet: Vec<String>,
    pub unknown: Vec<String>,
}

/// Evaluates `gate` for one `carrier`: the smallest carrier level meeting
/// every numeric term (floor 5), the cap precedence (§2: "the carrier +
/// prestige max_level <= 20 cap always wins"), and every non-numeric or
/// unrecognized clause named explicitly.
fn evaluate_carrier(carrier: PrestigeCarrier, gate: &Applies, prestige_max_level: u8) -> CarrierEntryGate {
    let mut numeric: Vec<NumericRequirement> = Vec::new();
    let mut met: Vec<String> = Vec::new();
    let mut unmet: Vec<String> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();

    for term in top_level_terms(gate) {
        // F3c: an `AtLeast` / `Not` / nested `All` clause the carrier rule
        // translates (see [`translate_clause`]) joins the level solve with
        // the branch(es) it took, and a spell-kind prohibition is judged
        // against this carrier. One that does not translate prints as the
        // "special" clause it always was.
        if matches!(term, Applies::AtLeast { .. } | Applies::Not(_) | Applies::All(_))
            && let Some(demand) = translate_clause(term)
        {
            numeric.extend(demand.numeric);
            for (class, pick) in &demand.picks {
                if class == carrier.slug() {
                    met.push(format!(
                        "gate-named option seeded as {class}'s pick {} -> {}",
                        pick.choice_set_id, pick.selection_id
                    ));
                }
            }
            for kind in &demand.forbids {
                if carrier_casts(carrier, kind) {
                    unmet.push(format!(
                        "Not HighestSpellLevel {kind:?} (carrier {} casts it)",
                        carrier.slug()
                    ));
                } else {
                    met.push(format!("Not HighestSpellLevel {kind:?}"));
                }
            }
            continue;
        }
        match classify_term(term) {
            TermClass::AlwaysMet => {}
            TermClass::Situational(text) => met.push(format!("Situational: {text}")),
            TermClass::Numeric(req) => numeric.push(req),
            TermClass::NonNumericUnmet(desc) => unmet.push(desc),
            TermClass::Unrecognized(desc) => unknown.push(desc),
        }
    }

    // Requirements this carrier can never reach at all (wrong-kind caster
    // axis, or past the level cap) are unmet outright, not part of the
    // level solve below.
    let mut reachable: Vec<&NumericRequirement> = Vec::new();
    for req in &numeric {
        match level_meeting(carrier, req) {
            Some(_) => reachable.push(req),
            None => unmet.push(format!(
                "{} (carrier {} cannot ever reach this)",
                req.description,
                carrier.slug()
            )),
        }
    }

    let mut carrier_level: u8 = 5;
    for req in &reachable {
        if let Some(level) = level_meeting(carrier, req) {
            carrier_level = carrier_level.max(level);
        }
    }

    // §2's stated precedence: the level cap always wins.
    if u16::from(carrier_level) + u16::from(prestige_max_level) > 20 {
        carrier_level = 20u8.saturating_sub(prestige_max_level);
    }

    for req in &reachable {
        let needed = level_meeting(carrier, req).unwrap_or(u8::MAX);
        if needed <= carrier_level {
            met.push(req.description.clone());
        } else {
            let reached = value_reached(carrier, req, carrier_level);
            unmet.push(format!(
                "{} (needs level {needed}, capped carrier reaches level {carrier_level} => {reached})",
                req.description
            ));
        }
    }

    let status = if !unknown.is_empty() {
        "unknown"
    } else if !unmet.is_empty() {
        "unmet"
    } else {
        "met"
    };

    CarrierEntryGate { carrier, carrier_level, status, met, unmet, unknown }
}

/// The converted `applies` gate for one prestige class, tried against every
/// book the census found it in (a class can be tagged `Prestige` in more
/// than one book pre-dedupe). `None` only when no book's record can be
/// loaded at all.
fn prestige_applies_gate(books: &[String], slug: &str) -> Option<Applies> {
    prestige_entry_gate_in(live_sheet_rules()?, books, slug)
}

/// [`prestige_applies_gate`] against a package the caller already holds (the desktop loads its
/// own copy of `data/sheet_rules/`), so both read the same record the same way.
pub fn prestige_entry_gate_in(
    package: &crate::rules_core::sheet_rule::SheetRulePackage,
    books: &[String],
    slug: &str,
) -> Option<Applies> {
    for book in books {
        if let Some(rule) = package.rule(&format!("{book}:class:{slug}")) {
            return Some(rule.applies.clone());
        }
    }
    package.find("class", slug).and_then(|id| package.rule(id)).map(|r| r.applies.clone())
}

/// The fast half of F0c: which carrier(s) a prestige class's own gate
/// selects, with no engine sweep. `Err` only when the converted record
/// cannot be loaded at all -- named by class id, never silently skipped.
pub fn carrier_assignment(entry: &ClassCensusEntry) -> Result<Vec<PrestigeCarrier>, String> {
    carrier_choice(entry).map(|choice| choice.carriers)
}

/// [`carrier_assignment`] with the gate-named carrier picks (SD-36 F3c2) and the reason.
pub fn carrier_choice(entry: &ClassCensusEntry) -> Result<CarrierChoice, String> {
    let slug = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);
    let gate = prestige_applies_gate(&entry.books, slug).ok_or_else(|| {
        format!("{}: no converted class record found in {:?}", entry.class_id, entry.books)
    })?;
    choose_carriers(&gate).map_err(|reason| format!("{}: {reason}", entry.class_id))
}

/// Build the real production-shaped multiclass input for a carrier class
/// plus the prestige class under test, at their own fixed/swept levels.
/// Mirrors [`crate::rules_core::class_seeds::input_for`]'s single-class
/// shape, widened to more than one class level.
fn input_for_mix(fixture: &CharacterInput, classes: &[(&str, u8)]) -> CharacterInput {
    input_for_mix_with_picks(fixture, classes, &[])
}

/// [`input_for_mix`] plus the carrier picks a gate names (SD-36 F3c2): each pick replaces the
/// canonical pick its class seeds under the same choice.
fn input_for_mix_with_picks(fixture: &CharacterInput, classes: &[(&str, u8)], picks: &[(String, SelectedChoice)]) -> CharacterInput {
    let mut input = fixture.clone();
    input.case_id = Some(format!(
        "class_census.prestige_mix.{}",
        classes.iter().map(|(name, level)| format!("{name}{level}")).collect::<Vec<_>>().join(".")
    ));
    input.chosen.class_levels = classes
        .iter()
        .map(|(name, level)| CharacterClassLevel { class_id: format!("class:{name}"), level: *level })
        .collect();
    for (name, level) in classes {
        let (mut choices, spells) = canonical_seeds_for(name, *level);
        let own: Vec<&SelectedChoice> = picks.iter().filter(|(class, _)| class == name).map(|(_, pick)| pick).collect();
        if !own.is_empty() {
            choices.retain(|c| !own.iter().any(|pick| pick.choice_set_id == c.choice_set_id));
            choices.extend(own.into_iter().cloned());
        }
        input.chosen.selected_choices.extend(choices);
        input.chosen.spells_selected.extend(spells);
    }
    input
}

/// One carrier mix's real, engine-derived sweep of a prestige class's own
/// levels (`1..=max_level`), carrier level fixed. Same panic-caught posture
/// as [`sweep_class`].
#[derive(Debug, Clone)]
pub struct PrestigeMixSweep {
    pub carrier: PrestigeCarrier,
    pub carrier_level: u8,
    pub prestige_class_id: String,
    pub max_level: u8,
    pub levels_computed: Vec<u8>,
    pub levels_blocked: Vec<u8>,
    pub blocking: Vec<CensusBlockingDiagnostic>,
}

impl PrestigeMixSweep {
    pub fn computed(&self) -> bool {
        self.levels_blocked.is_empty()
    }
}

pub fn sweep_prestige_mix(
    fixture: &CharacterInput,
    carrier: PrestigeCarrier,
    carrier_level: u8,
    entry: &ClassCensusEntry,
    picks: &[(String, SelectedChoice)],
) -> PrestigeMixSweep {
    let prestige_slug = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);
    let mut levels_computed = Vec::new();
    let mut levels_blocked = Vec::new();
    let mut blocking: Vec<CensusBlockingDiagnostic> = Vec::new();

    for level in 1..=entry.max_level {
        let input = input_for_mix_with_picks(fixture, &[(carrier.slug(), carrier_level), (prestige_slug, level)], picks);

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
                    None => blocking.push(CensusBlockingDiagnostic {
                        id,
                        message: format!(
                            "the compute pipeline PANICS for the {}/{} mix at prestige level \
                             {level} instead of returning a receipt: {detail}",
                            carrier.slug(),
                            entry.class_id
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
                    if existing.levels.last() != Some(&level) {
                        existing.levels.push(level);
                    }
                }
                None => blocking.push(CensusBlockingDiagnostic {
                    id: d.id.clone(),
                    message: d.message.clone(),
                    levels: vec![level],
                }),
            }
        }
    }

    PrestigeMixSweep {
        carrier,
        carrier_level,
        prestige_class_id: entry.class_id.clone(),
        max_level: entry.max_level,
        levels_computed,
        levels_blocked,
        blocking,
    }
}

/// One prestige class's full F0c row: its carrier(s), each carrier mix's
/// real engine sweep and printed entry-gate verdict, its combined
/// `entry_gate` status, and its own `alone_status` negative control
/// ([`sweep_class`], reused unchanged -- a prestige class alone is swept
/// the exact same way a base class is, the only difference is what the
/// caller expects the answer to be).
#[derive(Debug, Clone)]
pub struct PrestigeCensusRow {
    pub class_id: String,
    pub books: Vec<String>,
    pub max_level: u8,
    pub carriers: Vec<PrestigeCarrier>,
    pub mixes: Vec<(PrestigeMixSweep, CarrierEntryGate)>,
    pub entry_gate_status: &'static str,
    /// The row's own combined status -- `"computed"` when every mix reached
    /// `Computed`, `"blocked"` when at least one mix has an empty `mixes`
    /// vec, that must always mean the carrier was never named (`"unknown"`),
    /// never a vacuous `Vec::iter().all()` over zero mixes reading as
    /// trivially true (F0-check finding 4). `load_error` and an
    /// undeterminable carrier (`carrier_unknown_reason`) both land here.
    pub status: &'static str,
    /// Set only when the converted gate loads but [`determine_carriers`]
    /// cannot ground it with confidence (F0-check finding 1/4) -- named by
    /// the gate itself, distinct from [`Self::load_error`] (record missing
    /// entirely).
    pub carrier_unknown_reason: Option<String>,
    /// Set whenever a carrier is named: [`CarrierChoice::reason`] -- the
    /// demanding term(s), every `AtLeast` branch taken, every prohibition
    /// met (F3c).
    pub carrier_reason: Option<String>,
    pub alone: ClassSweepResult,
    pub load_error: Option<String>,
}

/// The row-level status derived from its carrier mixes: `"unknown"` for an
/// empty `mixes` (carrier could not be named, or the record could not be
/// loaded at all -- never treated as vacuously `"computed"`), `"computed"`
/// when every mix reached `Computed`, `"blocked"` otherwise.
fn combined_mix_status(mixes: &[(PrestigeMixSweep, CarrierEntryGate)]) -> &'static str {
    if mixes.is_empty() {
        "unknown"
    } else if mixes.iter().all(|(sweep, _)| sweep.computed()) {
        "computed"
    } else {
        "blocked"
    }
}

fn combine_entry_gate_status(mixes: &[(PrestigeMixSweep, CarrierEntryGate)]) -> &'static str {
    if mixes.len() == 1 {
        return mixes[0].1.status;
    }
    let statuses: Vec<&str> = mixes.iter().map(|(_, g)| g.status).collect();
    if statuses.iter().all(|s| *s == "met") {
        "met"
    } else if statuses.contains(&"met") {
        // §2 (review finding 14): partially-met is used ONLY for the
        // dual-caster case, when one independent-carrier mix succeeds while
        // the other fails its own entry gate.
        "partially-met"
    } else if statuses.contains(&"unknown") {
        "unknown"
    } else {
        "unmet"
    }
}

pub fn build_prestige_row(fixture: &CharacterInput, entry: &ClassCensusEntry) -> PrestigeCensusRow {
    let alone = sweep_class(fixture, entry);
    let slug = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);

    let Some(gate) = prestige_applies_gate(&entry.books, slug) else {
        return PrestigeCensusRow {
            class_id: entry.class_id.clone(),
            books: entry.books.clone(),
            max_level: entry.max_level,
            carriers: Vec::new(),
            mixes: Vec::new(),
            entry_gate_status: "unknown",
            status: "unknown",
            carrier_unknown_reason: None,
            carrier_reason: None,
            alone,
            load_error: Some(format!(
                "no converted class record found for {} in {:?} -- reported unknown, never defaulted",
                entry.class_id, entry.books
            )),
        };
    };

    let choice = match choose_carriers(&gate) {
        Ok(choice) => choice,
        // The gate loads but no carrier can be named with confidence
        // (F0-check findings 1/4): report unknown by the class's own name,
        // never a carrier the gate forbids or a guessed dual requirement.
        Err(reason) => {
            return PrestigeCensusRow {
                class_id: entry.class_id.clone(),
                books: entry.books.clone(),
                max_level: entry.max_level,
                carriers: Vec::new(),
                mixes: Vec::new(),
                entry_gate_status: "unknown",
                status: "unknown",
                carrier_unknown_reason: Some(format!("{}: {reason}", entry.class_id)),
                carrier_reason: None,
                alone,
                load_error: None,
            };
        }
    };
    let CarrierChoice { carriers, picks, reason: carrier_reason } = choice;
    let mixes: Vec<(PrestigeMixSweep, CarrierEntryGate)> = carriers
        .iter()
        .map(|carrier| {
            let ge = evaluate_carrier(*carrier, &gate, entry.max_level);
            let sweep = sweep_prestige_mix(fixture, *carrier, ge.carrier_level, entry, &picks);
            (sweep, ge)
        })
        .collect();

    let entry_gate_status = combine_entry_gate_status(&mixes);
    let status = combined_mix_status(&mixes);

    PrestigeCensusRow {
        class_id: entry.class_id.clone(),
        books: entry.books.clone(),
        max_level: entry.max_level,
        carriers,
        mixes,
        entry_gate_status,
        status,
        carrier_unknown_reason: None,
        carrier_reason: Some(carrier_reason),
        alone,
        load_error: None,
    }
}

/// Every prestige class id in `entries`, its carrier build swept.
pub fn sweep_prestige(
    fixture: &CharacterInput,
    entries: &BTreeMap<String, ClassCensusEntry>,
) -> Vec<PrestigeCensusRow> {
    entries.values().filter(|e| e.is_prestige).map(|e| build_prestige_row(fixture, e)).collect()
}

// ---------------------------------------------------------------------------
// F0d: the multiclass mix panel.
//
// The EXISTING multiclass negative-control tests (§2, "Mix panel"; §5,
// review finding 8) already pin 185 real (class, level) + (class, level)
// mixes -- `scripts/extract_multiclass_census_panel.py` extracts every one
// of them MECHANICALLY from its own source (`tests/class_level_progression_11_to_20/rows.rs`'s
// `MULTICLASS_NEG_ROWS`, the hand-written tests inside
// `tests/class_level_progression_11_to_20/*.rs` that are NOT part of that array,
// `tests/class_level_progression_2_to_10/rows.rs`'s `multiclass_negative_controls!`
// invocations, the hand-written tests inside `tests/class_level_progression_2_to_10/*.rs`
// that don't call that macro, and every hand-written top-level file with
// its own such test) into the committed
// `tests/fixtures/rules_core/multiclass_census_panel.json`. This section
// re-sweeps each of those exact mixes through the real engine and reports
// each one's real status plus its claim-blocking diagnostic ids -- the
// measurement F3 needs before any F3 code is written (§5: "What
// claim-blocks `[barbarian 12, fighter 1]` is not measured yet").
// ---------------------------------------------------------------------------

/// One multiclass negative-control test's own input, read from the
/// committed panel data file -- never retyped, see
/// `scripts/extract_multiclass_census_panel.py`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct MixPanelRow {
    /// Stable, source-traceable identifier (`"<bucket>::<test_fn>"`).
    pub key: String,
    /// Repo-relative path of the test file this row's input was extracted
    /// from.
    pub source_file: String,
    /// The real `#[test] fn` name this row's input was extracted from.
    pub test_fn: String,
    /// The mix itself, in the order the originating test built it
    /// (always the class under test first, the widening class second, in
    /// every row measured today).
    pub classes: Vec<(String, u8)>,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct MixPanelDocument {
    row_count: usize,
    rows: Vec<MixPanelRow>,
}

/// Repo-relative path to the committed panel data file, read at runtime
/// (mirrors [`load_sweep_fixture`]'s own repo-root-relative read, not
/// `include_str!`ed -- this is a lib fn only ever called from a repo
/// checkout).
pub const MIX_PANEL_RELATIVE_PATH: &str = "tests/fixtures/rules_core/multiclass_census_panel.json";

/// Load the committed multiclass mix panel. `Err` names the path and the
/// real parse/shape failure -- never a silently empty panel.
pub fn load_mix_panel() -> Result<Vec<MixPanelRow>, String> {
    let path = repo_root().join(MIX_PANEL_RELATIVE_PATH);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("could not read {}: {e}", path.display()))?;
    let document: MixPanelDocument = serde_json::from_str(&text)
        .map_err(|e| format!("could not parse {} as the mix-panel document shape: {e}", path.display()))?;
    if document.rows.len() != document.row_count {
        return Err(format!(
            "{}: its own row_count field ({}) does not match the actual rows array length ({}) -- \
             the file was hand-edited or truncated, not regenerated by the extractor",
            path.display(),
            document.row_count,
            document.rows.len()
        ));
    }
    Ok(document.rows)
}

/// One mix-panel row's real, engine-derived state -- a single fixed
/// build (not a level sweep: the panel's own input IS the level, per
/// row), same panic-caught posture as [`sweep_class`]/[`sweep_prestige_mix`].
#[derive(Debug, Clone)]
pub struct MixPanelSweepResult {
    pub key: String,
    pub source_file: String,
    pub test_fn: String,
    pub classes: Vec<(String, u8)>,
    pub computed: bool,
    /// Every claim-blocking diagnostic id the real computation raised for
    /// this mix, deduplicated and sorted -- empty when `computed` is true.
    pub blocking_diagnostic_ids: Vec<String>,
}

pub fn sweep_mix_panel_row(fixture: &CharacterInput, row: &MixPanelRow) -> MixPanelSweepResult {
    let classes: Vec<(&str, u8)> = row.classes.iter().map(|(c, l)| (c.as_str(), *l)).collect();
    let input = input_for_mix(fixture, &classes);

    let outcome =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build_pilot_headless_receipt(&input)));

    let (computed, blocking_diagnostic_ids) = match outcome {
        Ok(receipt) => {
            let mut ids: Vec<String> = receipt
                .computation
                .diagnostics
                .iter()
                .filter(|d| d.claim_blocking)
                .map(|d| d.id.clone())
                .collect();
            ids.sort();
            ids.dedup();
            (receipt.status == HeadlessReceiptStatus::Computed, ids)
        }
        Err(payload) => {
            let detail = payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "<non-string panic payload>".to_owned());
            eprintln!(
                "class_census: mix panel row {} ({:?}) PANICS instead of returning a receipt: {detail}",
                row.key, row.classes
            );
            (false, vec!["engine.panic".to_owned()])
        }
    };

    MixPanelSweepResult {
        key: row.key.clone(),
        source_file: row.source_file.clone(),
        test_fn: row.test_fn.clone(),
        classes: row.classes.clone(),
        computed,
        blocking_diagnostic_ids,
    }
}

/// Sweep every row in the panel, in the order it is stored (sorted by
/// `key`, see the extractor).
pub fn sweep_mix_panel(fixture: &CharacterInput, panel: &[MixPanelRow]) -> Vec<MixPanelSweepResult> {
    panel.iter().map(|row| sweep_mix_panel_row(fixture, row)).collect()
}

/// Histogram of claim-blocking diagnostic ids across the whole panel --
/// `docs/stc/stc-36-consolidation/artifacts/epic-f/mix-panel-histogram.md`'s
/// own source of truth. Counts ROWS a diagnostic id blocks, not raw
/// occurrences (each row's own id list is already deduplicated by
/// [`sweep_mix_panel_row`]).
pub fn mix_panel_blocking_histogram(results: &[MixPanelSweepResult]) -> BTreeMap<String, usize> {
    let mut histogram: BTreeMap<String, usize> = BTreeMap::new();
    for result in results {
        for id in &result.blocking_diagnostic_ids {
            *histogram.entry(id.clone()).or_insert(0) += 1;
        }
    }
    histogram
}

// ---------------------------------------------------------------------------
// SD-36 F4a: the desktop creation roster and its named reasons
// (`epic-f-class-completion.md` §6, acceptance F4.1 / F4.5).
//
// ONE rule, read off the census itself so the picker and the census can never
// diverge: a class is offered at creation iff it is Computed at every level of
// its own sweep AND its converted principal states a hit die (the HP line
// needs one) AND it is not a prestige class (prestige is legal only in a mix,
// §9) AND it is not an Ex-* state (census-only, ruled 2026-09-21, §9/§14).
// Every class the roster leaves out carries exactly one named reason -- never
// a bare `false`.
// ---------------------------------------------------------------------------

/// Why a census class is, or is not, on the desktop creation roster. A closed set: a class is
/// never left off without one of the four named reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RosterReason {
    /// Offered at creation.
    Offered,
    /// Computed at every level, but the class's converted principal states no hit die, so the
    /// sheet has no HP figure to print.
    HitDieAbsent,
    /// Blocked at one or more levels of its own sweep.
    NotComputed,
    /// A prestige class: offered only at level-up, in a mix (§9).
    Prestige,
    /// An Ex-* state (a class a character falls into, not one taken): census-only.
    ExState,
}

impl RosterReason {
    pub fn in_desktop_roster(self) -> bool {
        self == RosterReason::Offered
    }
}

/// `true` when `entry` is an Ex-* state: its id is `ex_<class>` AND its converted class
/// principal is a hidden record (`print: false`, the oracle's `VISIBLE:NO` -- the tag PCGen
/// marks a class state a character falls into rather than takes). Read off the record, not the
/// name alone: an `ex_` id whose record prints is not one.
pub fn is_ex_state(entry: &ClassCensusEntry) -> bool {
    let Some(slug) = entry.class_id.strip_prefix("class:") else { return false };
    if !slug.starts_with("ex_") {
        return false;
    }
    let Some(package) = live_sheet_rules() else { return false };
    package.find("class", slug).and_then(|id| package.rule(id)).is_some_and(|rule| !rule.print)
}

/// The hit die the roster reads for `entry` -- SD-36 F6b: the engine's one hit-die rule,
/// [`hit_die_source`](crate::rules_core::pilot_compute::hit_die_source::hit_die_source) (the
/// bespoke class module that computes the class's hit points first, then the converted record),
/// so a class is offered iff the engine has a source to compute its hit points from, and the die
/// the roster serves is the die they are computed from.
pub fn roster_hit_die(entry: &ClassCensusEntry) -> Option<u8> {
    crate::rules_core::pilot_compute::hit_die_source::hit_die_source(&entry.class_id).map(|source| source.die)
}

/// The roster rule, for one census row. `computed_every_level` is the row's own sweep result
/// ([`ClassSweepResult::computed`]); a prestige row is never swept alone for the roster, so its
/// value is not read. Precedence when more than one reason applies: prestige, Ex-* state,
/// not computed, hit die absent.
pub fn roster_reason(entry: &ClassCensusEntry, computed_every_level: bool) -> RosterReason {
    if entry.is_prestige {
        RosterReason::Prestige
    } else if is_ex_state(entry) {
        RosterReason::ExState
    } else if !computed_every_level {
        RosterReason::NotComputed
    } else if roster_hit_die(entry).is_none() {
        RosterReason::HitDieAbsent
    } else {
        RosterReason::Offered
    }
}

/// One class the desktop's Create picker offers.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ClassRosterEntry {
    /// `class:<slug>`.
    pub id: String,
    /// The converted class principal's own label.
    pub display_name: String,
    pub family: ClassFamily,
    /// The first book the census found the class in.
    pub book: String,
    pub hit_die: u8,
    pub max_level: u8,
}

/// Every census row's roster reason, sweeping each non-prestige class once. Returns
/// `(entry, sweep, reason)` in census id order; a prestige row carries no sweep.
///
/// SD-36 F4b: the sweeps run on up to [`ROSTER_SWEEP_THREADS`] scoped threads. The sweep is
/// ~1,200 engine computations (63 classes x their levels); single-threaded it measured 463 s in
/// a debug build (`f4b-receipt.md`), which the desktop's Create picker cannot wait on. Each
/// class's sweep is independent and the result order is the census id order either way, so the
/// output is identical to the sequential sweep.
pub fn roster_reasons(
    fixture: &CharacterInput,
    entries: &BTreeMap<String, ClassCensusEntry>,
) -> Vec<(ClassCensusEntry, Option<ClassSweepResult>, RosterReason)> {
    let rows: Vec<&ClassCensusEntry> = entries.values().collect();
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, ROSTER_SWEEP_THREADS);
    let mut sweeps: Vec<Option<ClassSweepResult>> = vec![None; rows.len()];
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|worker| {
                let rows = &rows;
                scope.spawn(move || {
                    rows.iter()
                        .enumerate()
                        .skip(worker)
                        .step_by(threads)
                        .filter(|(_, entry)| !entry.is_prestige)
                        .map(|(index, entry)| (index, sweep_class(fixture, entry)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for worker in workers {
            for (index, sweep) in worker.join().expect("a roster sweep worker panicked outside catch_unwind") {
                sweeps[index] = Some(sweep);
            }
        }
    });
    rows.into_iter()
        .zip(sweeps)
        .map(|(entry, sweep)| {
            let computed = sweep.as_ref().is_some_and(ClassSweepResult::computed);
            (entry.clone(), sweep, roster_reason(entry, computed))
        })
        .collect()
}

/// The most threads [`roster_reasons`] sweeps on (the box's memory guard: 8 concurrent lanes).
pub const ROSTER_SWEEP_THREADS: usize = 8;

/// The converted class principal's own label for `entry` (its slug when no record is found).
pub fn roster_display_name(entry: &ClassCensusEntry) -> String {
    let slug = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);
    live_sheet_rules()
        .and_then(|package| package.find("class", slug).and_then(|id| package.rule(id)))
        .map(crate::rules_core::sheet_rule::display_label)
        .unwrap_or_else(|| slug.to_string())
}

/// The desktop's class creation roster: every census class whose [`roster_reason`] is
/// [`RosterReason::Offered`], grouped by family (in [`ClassFamily`] order) and, within a
/// family, in registry order ([`ClassCensusEntry::registry_order`]). Engine-derived -- each
/// class is swept at every level -- and computed once per process. `Err` names why the census
/// could not be swept (the shared fixture did not load), never an empty roster.
pub fn class_creation_roster() -> Result<Vec<ClassRosterEntry>, String> {
    static ROSTER: std::sync::OnceLock<Result<Vec<ClassRosterEntry>, String>> = std::sync::OnceLock::new();
    ROSTER
        .get_or_init(|| {
            let mut offered: Vec<ClassCensusEntry> = class_roster_reasons()?
                .into_iter()
                .filter(|(_, reason)| reason.in_desktop_roster())
                .map(|(entry, _)| entry)
                .collect();
            offered.sort_by_key(|entry| (entry.family, entry.registry_order));
            offered
                .into_iter()
                .map(|entry| {
                    let hit_die = roster_hit_die(&entry)
                        .ok_or_else(|| format!("{}: offered with no hit die", entry.class_id))?;
                    Ok(ClassRosterEntry {
                        display_name: roster_display_name(&entry),
                        family: entry.family,
                        book: entry.books.first().cloned().unwrap_or_default(),
                        hit_die,
                        max_level: entry.max_level,
                        id: entry.class_id,
                    })
                })
                .collect()
        })
        .clone()
}

// ---------------------------------------------------------------------------
// SD-36 F4b: a prestige class's entry requirements, printed and judged against a REAL
// character (`epic-f-class-completion.md` §6; ruling §9.2: PRINT met/unmet, never block).
//
// The census judges the same gate against a synthetic carrier build (`evaluate_carrier`). A
// player at level-up has a real build, so each printed term is judged by the engine's own gate
// evaluator (`sheet_rule::evaluate_applies`) against the character's held set and facts -- the
// same evaluator, held set and facts the feat option filter and the sheet use. The term split
// and the bookkeeping filter are the census translator's own (`top_level_terms`,
// `classify_term`), so the census and the level-up dialog print the same requirements.
// ---------------------------------------------------------------------------

/// A printed entry requirement's verdict for one character. Never a block (§9.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryRequirementVerdict {
    Met,
    Unmet,
    /// The evaluator cannot decide it from the build; the condition prints for the table.
    Situational,
}

impl EntryRequirementVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            EntryRequirementVerdict::Met => "met",
            EntryRequirementVerdict::Unmet => "unmet",
            EntryRequirementVerdict::Situational => "situational",
        }
    }
}

/// One top-level term of a prestige class's converted entry gate, in words, with its verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrestigeEntryRequirement {
    pub text: String,
    pub verdict: EntryRequirementVerdict,
    /// `Some` only for [`EntryRequirementVerdict::Situational`]: the condition, in the rule's words.
    pub condition: Option<String>,
}

/// `entry`'s entry requirements (a prestige class), one per top-level term of its converted
/// gate, judged against `held` / `facts`. The two converter bookkeeping rows every prestige
/// gate carries (its own level ceiling and the archetype off-switch; see [`classify_term`]) are
/// not PF1 requirements and are not printed. `Err` names the class when its record cannot be
/// found -- never an empty list standing in for "no requirements".
pub fn prestige_entry_requirements(
    package: &crate::rules_core::sheet_rule::SheetRulePackage,
    entry: &ClassCensusEntry,
    held: &crate::rules_core::sheet_rule::HeldSet,
    facts: &crate::rules_core::sheet_rule::CharacterFacts,
) -> Result<Vec<PrestigeEntryRequirement>, String> {
    use crate::rules_core::level_up_option_filter::describe_gate;
    use crate::rules_core::sheet_rule::{EvalContext, Gate, evaluate_applies};
    if !entry.is_prestige {
        return Err(format!("{}: not a prestige class; it has no entry requirements", entry.class_id));
    }
    let slug = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);
    let gate = prestige_entry_gate_in(package, &entry.books, slug)
        .ok_or_else(|| format!("{}: no converted class record found in {:?}", entry.class_id, entry.books))?;
    Ok(top_level_terms(&gate)
        .into_iter()
        .filter(|term| !matches!(classify_term(term), TermClass::AlwaysMet))
        .map(|term| {
            let (verdict, condition) = match evaluate_applies(term, held, package, facts, EvalContext::default()) {
                Gate::Include => (EntryRequirementVerdict::Met, None),
                Gate::Exclude => (EntryRequirementVerdict::Unmet, None),
                Gate::Situational(condition) => (EntryRequirementVerdict::Situational, Some(condition)),
            };
            PrestigeEntryRequirement { text: describe_gate(package, term), verdict, condition }
        })
        .collect())
}

/// Every census row's roster reason, computed once per process -- the one sweep both
/// [`class_creation_roster`] and the desktop's withheld list read, so they cannot diverge.
pub fn class_roster_reasons() -> Result<Vec<(ClassCensusEntry, RosterReason)>, String> {
    static REASONS: std::sync::OnceLock<Result<Vec<(ClassCensusEntry, RosterReason)>, String>> =
        std::sync::OnceLock::new();
    REASONS
        .get_or_init(|| {
            let fixture = load_sweep_fixture()?;
            Ok(roster_reasons(&fixture, &census()).into_iter().map(|(entry, _, reason)| (entry, reason)).collect())
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn partition_message(entries: &BTreeMap<String, ClassCensusEntry>) -> String {
        let counts = family_counts(entries);
        let mut parts: Vec<String> =
            counts.iter().map(|(family, count)| format!("{}={count}", family.label())).collect();
        parts.sort();
        format!("measured total={} ({})", entries.len(), parts.join(", "))
    }

    #[test]
    fn every_registry_is_swept_once() {
        let entries = census();
        // Every id appears exactly once -- guaranteed by construction
        // (`BTreeMap<String, _>`), but a duplicate `class_id` field inside
        // two different map slots (a bug in the merge, not the type) would
        // still be a real defect, so check it directly rather than trust
        // the map shape alone.
        let mut seen_ids: BTreeSet<&str> = BTreeSet::new();
        for (key, entry) in &entries {
            assert_eq!(key, &entry.class_id, "map key must equal the entry's own class_id");
            assert!(seen_ids.insert(entry.class_id.as_str()), "{} swept more than once: {}", entry.class_id, partition_message(&entries));
        }
        // Every entry names at least one registry and one book -- a class
        // id with zero provenance would mean the merge inserted it without
        // ever calling `claim`, which should be unreachable.
        for entry in entries.values() {
            assert!(!entry.registries.is_empty(), "{}: no registry recorded ({})", entry.class_id, partition_message(&entries));
            assert!(!entry.books.is_empty(), "{}: no book recorded ({})", entry.class_id, partition_message(&entries));
        }
        // The measured partition by family, always computed into `message`
        // so a future failure names exactly which family moved. Re-derive
        // with `cargo test --locked -j 2 --lib
        // class_census::tests::every_registry_is_swept_once -- --nocapture`
        // (temporarily insert `panic!("{message}")` above this line to see
        // it on a green run).
        let message = partition_message(&entries);
        let counts = family_counts(&entries);
        // Measured 2026-09-21, independently in this code (not copied from
        // the doc): Crb=11, Apg=6, Acg=10, PathfinderUnchained=4,
        // UltimateCombat=3, UntabledExoticBase=20, CrbNpcEx=7, Prestige=74.
        // 11+6+10+4=31 tabled + 3 + 20 + 7 + 74 = 135, exactly
        // `docs/architecture/status.md`'s own "31+3+20+7+74 = 135" partition
        // (measured there 2026-09-20 by a now-deleted throwaway test this
        // module replaces with a permanent one). Asserted per family, not
        // only as a total, so a family that shrinks while another grows by
        // the same amount cannot hide behind an unchanged total. No
        // `scripts/retro.py correction` needed: the measured total already
        // equals the previously published figure -- if a future run of
        // this test goes red, that IS the corpus movement to log.
        assert_eq!(counts.get(&ClassFamily::Crb).copied().unwrap_or(0), 11, "{message}");
        assert_eq!(counts.get(&ClassFamily::Apg).copied().unwrap_or(0), 6, "{message}");
        assert_eq!(counts.get(&ClassFamily::Acg).copied().unwrap_or(0), 10, "{message}");
        assert_eq!(counts.get(&ClassFamily::PathfinderUnchained).copied().unwrap_or(0), 4, "{message}");
        assert_eq!(counts.get(&ClassFamily::UltimateCombat).copied().unwrap_or(0), 3, "{message}");
        assert_eq!(counts.get(&ClassFamily::UntabledExoticBase).copied().unwrap_or(0), 20, "{message}");
        assert_eq!(counts.get(&ClassFamily::CrbNpcEx).copied().unwrap_or(0), 7, "{message}");
        // + 1 Prestige: technology_guide's Technomancer (the book joined `CLASS_FAMILY_BOOKS`): 74 -> 75.
        assert_eq!(counts.get(&ClassFamily::Prestige).copied().unwrap_or(0), 75, "{message}");
        // SD-36 Epic F2a (2026-09-24): +2, `GenericOnly`. Appending
        // `core_rulebook` and `advanced_players_guide` to `generic_class_
        // chassis`'s `CLASS_FAMILY_BOOKS` brought APG's two `Ex-*` variant
        // classes (Ex-Antipaladin, Ex-Inquisitor) into the ninth source, and
        // none of the eight canonical sources claims them -- see
        // `generic_only_ids_are_exactly_the_two_apg_ex_classes`. 135 + 2 = 137;
        // every one of the 135 earlier ids keeps its family (the per-family
        // asserts above are unchanged). Logged as a scripts/retro.py correction.
        assert_eq!(counts.get(&ClassFamily::GenericOnly).copied().unwrap_or(0), 2, "{message}");
        assert_eq!(entries.len(), 138, "measured census total moved off 138 (135 + F2a's 2 GenericOnly + the Technomancer) -- {message}");
    }

    #[test]
    #[ignore = "slow"]
    fn census_id_set_matches_the_published_partition() {
        // F0-check finding 3 (RED first): the F0.1 acceptance row
        // (`epic-f-class-completion.md` §2) names this exact test as the
        // review-finding-12d pin -- the instrument tied to `status.md`'s
        // PREVIOUSLY published partition (31+3+20+7+74=135 ids, 42 of 61
        // non-prestige Computed) BEFORE this same batch is allowed to read
        // its own denominator. `every_registry_is_swept_once` pins only the
        // per-family COUNTS; nothing before this test asserted the merged
        // id SET partitions cleanly (no id double-counted inside one
        // family's own set, only across families) or ran the real sweep to
        // pin `computed` itself -- until this test, the acceptance row's
        // own `cargo test ... census_id_set_matches_the_published_partition`
        // command matched zero tests and passed vacuously.
        let entries = census();
        // 137 since SD-36 Epic F2a: the published 135 plus the two
        // `GenericOnly` APG `Ex-*` classes (see `every_registry_is_swept_once`).
        // 138 since technology_guide's Technomancer joined the prestige family.
        assert_eq!(entries.len(), 138, "merged census id set moved off 138 (135 + 2 GenericOnly + the Technomancer)");

        let mut by_family: BTreeMap<ClassFamily, BTreeSet<String>> = BTreeMap::new();
        for entry in entries.values() {
            by_family.entry(entry.family).or_default().insert(entry.class_id.clone());
        }
        let non_prestige_total: usize = by_family
            .iter()
            .filter(|(family, _)| **family != ClassFamily::Prestige)
            .map(|(_, ids)| ids.len())
            .sum();
        assert_eq!(non_prestige_total, 63, "non-prestige id SET moved off 31+3+20+7+2 GenericOnly=63");
        assert_eq!(
            by_family.get(&ClassFamily::Prestige).map(BTreeSet::len).unwrap_or(0),
            75,
            "prestige id SET moved off 75 (the published 74 + the Technomancer)"
        );
        // The SET-level check the count-only test does not make: summing
        // each family's own de-duplicated SET size must still reach 135 --
        // a duplicate class id inside one family's `BTreeSet` would
        // silently undercount only THAT family's own set without this
        // line, while `every_registry_is_swept_once`'s literal per-family
        // counts (measured off `entries`, the same map) would not catch it
        // either, since both would still read off the same underlying map.
        let union_of_family_sets: usize = by_family.values().map(BTreeSet::len).sum();
        assert_eq!(
            union_of_family_sets, 137,
            "family id sets do not partition the full 137 -- {by_family:?}"
        );

        // The real, engine-derived half of review finding 12d's pin:
        // `computed` against the published figure (of the 61 non-prestige
        // ids), run through the exact shared fixture every other sweep in
        // this module uses -- never read back off the artifact JSON this
        // same batch also writes. Raised 42 -> 59 by SD-36 Epic F step 2
        // (the proficiency fallback to the converted record: 17 of the 19
        // classes blocked only on `combat.baseline_weapon_proficiency_unknown`
        // gained an answer; antipaladin and magus stay Unknown), logged as a
        // scripts/retro.py correction. Corrected 59 -> 58 on 2026-09-22 (reader
        // batch blocker 2): Commoner was counted Computed off an incomplete
        // closure -- its one-simple-weapon pick is unseen, and it read Known(false)
        // for every simple weapon. It is Unknown now, logged as a scripts/retro.py
        // correction (reader-remainder.md mechanism F). Raised 58 -> 60 on
        // 2026-09-22 by SD-36 Epic F1c-1 (grant-by-type selectors convert):
        // antipaladin and magus, Blocked only on the proficiency answer, now read
        // their Simple + Martial tiers from the converted record; logged as a
        // scripts/retro.py correction. Commoner is the one non-prestige remainder.
        // Raised 60 -> 61 on 2026-09-23 by SD-36 Epic F1c-3 (defect D6): the
        // Commoner's one-simple-weapon pick is linked at ingest to the Simple-tier
        // weapon list its pool's one member offers, and its canonical seed
        // (`class_seeds::COMMONER_CANONICAL_WEAPON`) records the pick; the census
        // Longsword is outside the pick's options, so it reads Known(false).
        // 61 of 61 non-prestige; logged as a scripts/retro.py correction.
        // Raised 61 -> 63 of 63 on 2026-09-24 by SD-36 Epic F2a: the population
        // grew by the two `GenericOnly` APG `Ex-*` classes (Ex-Antipaladin,
        // Ex-Inquisitor), and the new generic class-family gate arm computes
        // both off their converted records (chassis hand-checked in
        // `generic_class_chassis::tests::the_two_apg_ex_classes_resolve_their_parent_class_chassis`).
        // No earlier id changed status (artifacts/epic-f/stage-f2-f3/
        // f2a-census-before-after.md); logged as a scripts/retro.py correction.
        // Corrected 63 -> 61 of 63 on 2026-09-24 by SD-36 Epic F3b3: the selected-skill check
        // now reads each class's class skills from its converted record, and Expert and Psion
        // answer Unknown there (their class skills are the player's choice -- Expert's ten
        // chosen skills, Psion's discipline SUBCLASS-line CSKILL -- which the record does not
        // resolve), so their Climb/Intimidate/Swim lines are refused by name
        // (`skill.selected_modifier.class_skill_unknown`) instead of printed without a +3 the
        // record cannot support. Logged as a scripts/retro.py correction.
        // Raised 61 -> 62 of 63 on 2026-09-24 by SD-36 Epic F3c2: the Expert's ten class-skill
        // picks are a choice, now seeded through `class_seeds::EXPERT_CANONICAL_CLASS_SKILLS`
        // and read by the class-skill reader under the converted chooser
        // (`core_rulebook:class_feature:expert_class_skills`, `ClassSkillChosen`). Psion stays
        // refused: its base class skills exist only on the discipline SUBCLASS lines, which the
        // converter does not carry (artifacts/epic-f/stage-f2-f3/f3c2-receipt.md).
        // Raised 62 -> 63 of 63 on 2026-09-24 by SD-36 Epic F3c3: the converter carries PCGen's
        // SUBCLASS lines as a class choice whose options carry each line's CSKILL / SUBCLASSLEVEL
        // grants, and Psion's canonical discipline (Egoist, the first line in oracle order) is
        // seeded through class_seeds; its class skills answer through that option
        // (artifacts/epic-f/stage-f2-f3/f3c3-receipt.md). Logged as a scripts/retro.py correction.
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let previous_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let results = sweep_non_prestige(&fixture, &entries);
        std::panic::set_hook(previous_hook);
        assert_eq!(results.len(), 63, "non-prestige sweep population moved off 63");
        let computed = results.iter().filter(|r| r.computed()).count();
        assert_eq!(
            computed, 63,
            "measured non-prestige Computed count moved off 63 of 63 -- \
             log a scripts/retro.py correction before moving this pin"
        );
    }

    #[test]
    fn prestige_list_matches_the_entry_requirement_fixture() {
        use crate::rules_core::pilot_compute::prestige_class_entry_gate::prestige_class_entry_requirements;

        let entries = census();
        let census_prestige: BTreeSet<String> = entries
            .values()
            .filter(|e| e.family == ClassFamily::Prestige)
            .map(|e| e.class_id.clone())
            .collect();
        let fixture_prestige: BTreeSet<String> =
            prestige_class_entry_requirements().iter().map(|req| req.class_id.clone()).collect();

        let only_in_census: Vec<&String> = census_prestige.difference(&fixture_prestige).collect();
        let only_in_fixture: Vec<&String> = fixture_prestige.difference(&census_prestige).collect();
        assert!(
            only_in_census.is_empty() && only_in_fixture.is_empty(),
            "prestige list mismatch (census {} of fixture {}): only in census = {:?}, only in fixture = {:?}",
            census_prestige.len(),
            fixture_prestige.len(),
            only_in_census,
            only_in_fixture,
        );
        assert_eq!(census_prestige.len(), 75, "measured prestige-tagged class count, of the fixture's own 75");
    }

    #[test]
    fn no_class_id_sits_in_two_families() {
        // Checks the RAW sources, before the first-claimed-wins precedence
        // in `census()` has a chance to paper over a real collision: if two
        // of the eight canonical sources ever name the same id, that is a
        // genuine defect (a class the corpus tags two incompatible ways at
        // once), not something the merge should silently resolve.
        let raw = raw_claims();
        let mut offenders: BTreeMap<String, Vec<&'static str>> = BTreeMap::new();
        let names: Vec<&'static str> = raw.keys().copied().collect();
        for i in 0..names.len() {
            for j in (i + 1)..names.len() {
                let a = &raw[names[i]];
                let b = &raw[names[j]];
                for id in a.intersection(b) {
                    offenders.entry(id.clone()).or_default().extend([names[i], names[j]]);
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "class id(s) claimed by more than one canonical source: {offenders:?}"
        );

        // And the merged census itself: every entry's family must be one
        // the class id's own raw membership actually supports (catches a
        // `claim()` call site accidentally using the wrong `ClassFamily`
        // constant for its own loop).
        let entries = census();
        for entry in entries.values() {
            if entry.family == ClassFamily::GenericOnly {
                continue;
            }
            let registry_for_family = match entry.family {
                ClassFamily::Crb => "crb_class_id",
                ClassFamily::Apg => "apg_class_id",
                ClassFamily::Acg => "acg_class_id",
                ClassFamily::PathfinderUnchained => "pu_class_id",
                ClassFamily::UltimateCombat => "uc_class_id",
                ClassFamily::UntabledExoticBase => "untabled_base_class_registry",
                ClassFamily::CrbNpcEx => "crb_untabled_class_chassis",
                ClassFamily::Prestige => "prestige_tagged_record",
                ClassFamily::GenericOnly => unreachable!(),
            };
            assert!(
                entry.registries.contains(&registry_for_family),
                "{}: family {} but its own claiming registry {:?} is not in registries {:?}",
                entry.class_id,
                entry.family.label(),
                registry_for_family,
                entry.registries,
            );
        }
    }

    #[test]
    fn generic_only_ids_are_exactly_the_two_apg_ex_classes() {
        // Until SD-36 Epic F2a this pinned an EMPTY list: `generic_class_
        // chassis`'s 78 classes were fully subsumed by the other eight sources
        // (56 Prestige + 19 of 20 untabled-exotic + 3 Ultimate Combat = 78).
        // F2a appended `core_rulebook` and `advanced_players_guide` to its
        // `CLASS_FAMILY_BOOKS` (78 -> 122). 42 of the 44 new slugs are already
        // claimed (CRB table 10, APG table 6, untabled Antipaladin, CRB NPC/Ex
        // 7, 18 prestige); the remaining two are APG's `Ex-*` variant classes,
        // the exact analogues of CRB's Ex-Barbarian/Ex-Paladin that
        // `crb_untabled_class_chassis` registers -- no canonical source claims
        // an APG `Ex-*` class. Named family decision: they stay `GenericOnly`,
        // listed here by name; any other straggler is a new class needing its
        // own decision, not a silent default.
        let entries = census();
        let stragglers: Vec<&str> = entries
            .values()
            .filter(|e| e.family == ClassFamily::GenericOnly)
            .map(|e| e.class_id.as_str())
            .collect();
        assert_eq!(
            stragglers,
            vec!["class:ex_antipaladin", "class:ex_inquisitor"],
            "generic_class_chassis named a class no other source claims"
        );
        for id in &stragglers {
            let entry = &entries[*id];
            assert!(!entry.is_prestige, "{id} is a base (Ex-*) class, not prestige");
            assert_eq!(entry.books, vec!["advanced_players_guide".to_string()], "{id}");
        }
    }

    #[test]
    fn prestige_scan_books_is_measured_not_guessed() {
        let books = prestige_scan_books();
        assert!(books.contains(&"core_rulebook".to_string()));
        assert!(!books.iter().any(|b| b.starts_with('_')), "book list must exclude bookkeeping dirs: {books:?}");
        // Measured directly: `find data/sheet_rules -maxdepth 1 -type d
        // ! -path data/sheet_rules ! -name '_*' | wc -l`.
        assert!(books.len() >= 30, "measured book-dir count looks too small: {} ({:?})", books.len(), books);
    }

    // -----------------------------------------------------------------
    // F0b RED-first tests (docs/stc/stc-36-consolidation/
    // epic-f-class-completion.md §2): the sweep itself and the
    // determinism of `--sheet-dump`'s output. Both fail to compile before
    // `sweep_non_prestige`/`sheet_dump_text` exist, which is this
    // codebase's own established RED shape for a new lib API (see
    // `every_registry_is_swept_once`'s F0a precedent).
    // -----------------------------------------------------------------

    #[test]
    #[ignore = "slow"]
    fn sweep_covers_exactly_the_non_prestige_ids() {
        let entries = census();
        let expected: BTreeSet<String> =
            entries.values().filter(|e| !e.is_prestige).map(|e| e.class_id.clone()).collect();
        // 63 = 138 - Prestige's 75, the same partition
        // `every_registry_is_swept_once` measures per family
        // (11+6+10+4=31 tabled + 3 UltimateCombat + 20 UntabledExoticBase +
        // 7 CrbNpcEx + 2 GenericOnly = 63; the 2 since SD-36 Epic F2a).
        assert_eq!(expected.len(), 63, "non-prestige count moved off 138-75=63");

        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let results = sweep_non_prestige(&fixture, &entries);
        let actual: BTreeSet<String> = results.iter().map(|r| r.class_id.clone()).collect();
        assert_eq!(
            actual, expected,
            "sweep_non_prestige must cover exactly the registry's non-prestige ids, no more, no fewer"
        );
        assert_eq!(results.len(), expected.len(), "an id was swept more than once");
        assert!(
            results.iter().all(|r| r.family != ClassFamily::Prestige),
            "no prestige row may appear in the non-prestige sweep"
        );
    }

    #[test]
    fn sheet_dump_text_is_deterministic_across_two_runs() {
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let first = sheet_dump_text(&fixture, "fighter", 5);
        let second = sheet_dump_text(&fixture, "fighter", 5);
        assert_eq!(
            first, second,
            "two runs of sheet_dump_text for the same class/level must be byte-for-byte identical"
        );
        assert!(first.contains("class: class:fighter"));
        assert!(first.contains("level: 5"));
        assert!(!first.is_empty());
    }

    // -----------------------------------------------------------------
    // F1 §3b.3 -- `--sheet-dump <build> --with-sheet-rules` (RED first: the
    // module `rules_core::sheet_rule_package` and these functions did not
    // exist before this commit).
    // -----------------------------------------------------------------

    #[test]
    fn parse_sheet_dump_build_reads_a_single_class() {
        assert_eq!(parse_sheet_dump_build("wizard:5"), Ok(vec![("wizard".to_owned(), 5)]));
        assert_eq!(parse_sheet_dump_build("class:wizard:5"), Ok(vec![("wizard".to_owned(), 5)]));
    }

    #[test]
    fn parse_sheet_dump_build_reads_a_multiclass_mix() {
        assert_eq!(
            parse_sheet_dump_build("fighter:4+wizard:4"),
            Ok(vec![("fighter".to_owned(), 4), ("wizard".to_owned(), 4)])
        );
        assert_eq!(
            parse_sheet_dump_build("class:fighter:4+class:wizard:9"),
            Ok(vec![("fighter".to_owned(), 4), ("wizard".to_owned(), 9)])
        );
    }

    #[test]
    fn parse_sheet_dump_build_rejects_malformed_segments() {
        assert!(parse_sheet_dump_build("").is_err());
        assert!(parse_sheet_dump_build("wizard").is_err(), "no level at all");
        assert!(parse_sheet_dump_build("wizard:notanumber").is_err());
        assert!(parse_sheet_dump_build(":5").is_err(), "empty class id");
        assert!(parse_sheet_dump_build("fighter:4+").is_err(), "trailing + with an empty segment");
    }

    #[test]
    fn sheet_dump_with_rules_text_is_deterministic_across_two_runs() {
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let build = parse_sheet_dump_build("wizard:5").expect("valid build spec");
        let first = sheet_dump_with_rules_text(&fixture, &build, None);
        let second = sheet_dump_with_rules_text(&fixture, &build, None);
        assert_eq!(
            first, second,
            "two runs of sheet_dump_with_rules_text for the same build must be byte-for-byte identical"
        );
        assert!(first.contains("BUILD| wizard:5"));
        assert!(first.contains("STATUS| Computed"), "the deterministic Wizard fixture reaches Computed:\n{first}");
        assert!(first.lines().any(|l| l.starts_with("EXPL| ")), "no EXPL| lines:\n{first}");
        // The package loads for real in this checkout (`data/sheet_rules/`
        // is present), so this build must reach the held/rendered section,
        // never the `PACKAGE_ERROR|` fallback.
        assert!(!first.contains("PACKAGE_ERROR|"), "the real package must load:\n{first}");
        assert!(first.lines().any(|l| l.starts_with("HELD| ")), "no HELD| lines:\n{first}");
        // Wizard's own class rule must be among the held ids -- the most
        // basic possible proof the held set is real, not empty.
        assert!(
            first.lines().any(|l| l.starts_with("HELD| ") && l.contains(":class:wizard")),
            "Wizard's own class rule must be held:\n{first}"
        );
    }

    #[test]
    fn sheet_dump_with_rules_text_covers_a_multiclass_mix_build() {
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let build = parse_sheet_dump_build("fighter:4+wizard:4").expect("valid mix build spec");
        let text = sheet_dump_with_rules_text(&fixture, &build, None);
        assert!(text.contains("BUILD| fighter:4+wizard:4"));
        assert!(
            text.lines().any(|l| l.starts_with("HELD| ") && l.contains(":class:fighter")),
            "Fighter's own class rule must be held in the mix:\n{text}"
        );
        assert!(
            text.lines().any(|l| l.starts_with("HELD| ") && l.contains(":class:wizard")),
            "Wizard's own class rule must be held in the mix:\n{text}"
        );
    }

    #[test]
    fn sheet_dump_with_rules_text_applies_a_race_override() {
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let build = parse_sheet_dump_build("fighter:1").expect("valid build spec");
        let default_race = sheet_dump_with_rules_text(&fixture, &build, None);
        let overridden = sheet_dump_with_rules_text(&fixture, &build, Some("dwarf"));
        assert!(overridden.contains("RACE_OVERRIDE| dwarf"));
        assert_ne!(
            default_race, overridden,
            "a real race override must change the output (a different race is a different held set)"
        );
        // Bare slug and pre-prefixed form reach the identical result.
        let overridden_prefixed = sheet_dump_with_rules_text(&fixture, &build, Some("race:dwarf"));
        assert_eq!(
            overridden.replacen("RACE_OVERRIDE| dwarf", "RACE_OVERRIDE| race:dwarf", 1),
            overridden_prefixed
        );
    }

    #[test]
    fn every_line_in_sheet_dump_with_rules_text_carries_a_known_stable_prefix() {
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let build = parse_sheet_dump_build("wizard:5").expect("valid build spec");
        let text = sheet_dump_with_rules_text(&fixture, &build, None);
        const KNOWN_PREFIXES: &[&str] =
            &["BUILD| ", "RACE_OVERRIDE| ", "STATUS| ", "EXPL| ", "DIAG| ", "HELD| ", "LINE| ", "PACKAGE_ERROR| "];
        for line in text.lines() {
            assert!(
                KNOWN_PREFIXES.iter().any(|p| line.starts_with(p)),
                "line has no known stable prefix, diffs cannot classify it: {line:?}"
            );
        }
    }

    // -----------------------------------------------------------------
    // F0c RED-first tests (docs/stc/stc-36-consolidation/
    // epic-f-class-completion.md §2, review finding 14): the deterministic
    // prestige carrier build. Both `determine_carriers`/`carrier_assignment`
    // fail to compile before this batch's code exists, the same established
    // RED shape F0a/F0b already used for a new lib API.
    // -----------------------------------------------------------------

    fn prestige_entries(entries: &BTreeMap<String, ClassCensusEntry>) -> Vec<&ClassCensusEntry> {
        let mut prestige: Vec<&ClassCensusEntry> = entries.values().filter(|e| e.is_prestige).collect();
        prestige.sort_by(|a, b| a.class_id.cmp(&b.class_id));
        prestige
    }

    #[test]
    fn prestige_carrier_is_deterministic() {
        let entries = census();
        let prestige = prestige_entries(&entries);
        assert_eq!(prestige.len(), 75, "measured prestige population moved off 75");
        for entry in &prestige {
            let first = carrier_assignment(entry);
            let second = carrier_assignment(entry);
            assert_eq!(
                first, second,
                "{}: carrier_assignment is not deterministic across two calls",
                entry.class_id
            );
        }
    }

    #[test]
    fn every_prestige_class_gets_a_carrier_or_is_named_unknown() {
        let entries = census();
        let prestige = prestige_entries(&entries);
        assert_eq!(prestige.len(), 75, "measured prestige population moved off 75");

        // `carrier_assignment`'s `Err` covers two distinct root causes, kept
        // apart here by their own distinguishable message shape: a LOAD
        // failure ("no converted class record found...", still pinned at 0
        // -- every converted prestige class record loads) versus a gate that
        // loads fine but that the carrier rule cannot GROUND with confidence
        // (F0-check findings 1/4: a caster signal reachable only through
        // `Not`/`AtLeast`, never as a mandatory positive top-level term).
        let mut load_failures: Vec<String> = Vec::new();
        let mut ungroundable: Vec<String> = Vec::new();
        for entry in &prestige {
            match carrier_assignment(entry) {
                Ok(carriers) => {
                    assert!(!carriers.is_empty(), "{}: got zero carriers, not a named Unknown", entry.class_id);
                    assert!(
                        carriers.len() <= 2,
                        "{}: more than the documented dual-caster carrier count: {carriers:?}",
                        entry.class_id
                    );
                }
                Err(reason) if reason.contains("no converted class record found") => {
                    load_failures.push(reason)
                }
                Err(reason) => ungroundable.push(reason),
            }
        }
        assert!(
            load_failures.is_empty(),
            "prestige class(es) with no loadable converted gate (must be named, not silently \
             dropped): {load_failures:?}"
        );
        // Measured after the F0-check fix for findings 1/4: these 7 gates
        // each carry a mandatory, top-level caster-level term this
        // two-carrier (wizard-Arcane/cleric-Divine) model cannot ground --
        // three (`dragon_disciple`, `evangelist`, `pure_legion_enforcer`)
        // are the named finding-1 defects (a caster mention reachable only
        // through `Not`/`AtLeast`); the other four (`dark_tempest`,
        // `elocater`, `psion_uncarnate`, `thrallherd`) carry a mandatory,
        // top-level `HighestSpellLevel(Any)` term -- a real caster
        // requirement neither Arcane- nor Divine-specific, so this model
        // (which only knows wizard-for-Arcane and cleric-for-Divine) cannot
        // pick one without guessing either. Re-derive with `cargo test
        // --locked -j 2 --lib \
        // class_census::tests::every_prestige_class_gets_a_carrier_or_is_named_unknown \
        // -- --nocapture`.
        // Raised 7 -> 11 on 2026-09-23 by SD-36 Epic F1c-3: a class whose name
        // is product identity ships a placeholder corpus key, and its closure
        // used to miss its own `CLASS:<name>` continuation rows -- its
        // prerequisites among them. Read now, four gates carry a caster term
        // reachable only through an `AtLeast` (arcane OR divine):
        // `harrower` (its `PRETEXT` states `PRESPELLTYPE:1,Arcane=3,Divine=3`
        // in rule syntax, converted as the token it is), `hellknight_signifer`,
        // `pathfinder_savant`, `storm_kindler`.
        // Lowered 11 -> 1 on 2026-09-24 by SD-36 Epic F3c: the carrier rule
        // walks `AtLeast` branches in oracle order, reads
        // `HighestSpellLevel(Any)` as "at least 1 of Arcane, Divine", and
        // reads a `Not` of a spell-kind term as a prohibition. Six `Any`
        // gates and harrower / pathfinder_savant name wizard; evangelist
        // (BAB +5 branch) and pure_legion_enforcer (prohibition) name the
        // fighter floor. dragon_disciple remains: every branch of its
        // caster clause needs a spontaneous caster, a sorcerer level or a
        // draconic bloodline -- none a carrier + level term.
        // Lowered 1 -> 0 on 2026-09-24 by SD-36 Epic F3c2: a gate branch naming
        // `ClassLevel(<class>) >= n` makes that class the carrier, and a `Holds` option of a
        // choice it offers is seeded as its pick -- dragon_disciple's third branch names the
        // sorcerer and the draconic bloodline
        // (`dragon_disciple_names_its_sorcerer_carrier_and_seeds_the_draconic_bloodline`).
        assert_eq!(
            ungroundable.len(),
            0,
            "measured ungroundable-gate prestige count moved off 0: {ungroundable:?}"
        );
    }

    #[test]
    fn a_prestige_row_referencing_caster_level_names_a_caster_carrier_or_reports_unknown() {
        // F0-check findings 1 and 4 (RED first): a prestige class whose
        // gate reads a caster level / spell-kind term ONLY inside a
        // `Not` (a negation -- "cannot cast X") or an `AtLeast` (one
        // OPTIONAL alternative among several) is a caster-SHAPED gate the
        // carrier rule cannot ground -- it must report `Unknown` by name,
        // never a carrier the gate itself forbids (`pure_legion_enforcer`
        // picking cleric although its own text is "Cannot cast divine
        // spells") or a guessed carrier past an unmodelled requirement
        // (`dragon_disciple`'s spontaneous-arcane-caster clause,
        // `evangelist`'s optional dual-caster alternative).
        let pure_legion_enforcer_gate = Applies::All(vec![
            Applies::Situational { text: "Special: Cannot cast divine spells.".to_owned() },
            Applies::Not(Box::new(Applies::Compare {
                lhs: Expr::HighestSpellLevel(SpellKind::Divine),
                op: Cmp::Gte,
                rhs: Expr::Const(1),
            })),
        ]);
        // F3c: the prohibition is read as one -- the fighter floor, which
        // casts nothing, never the cleric the gate forbids.
        assert_eq!(
            determine_carriers(&pure_legion_enforcer_gate).expect("a prohibition names the fighter floor"),
            vec![PrestigeCarrier::Fighter]
        );

        let dragon_disciple_gate = Applies::AtLeast {
            n: 3,
            of: vec![
                Applies::Situational { text: "requires a spontaneous caster".to_owned() },
                Applies::Compare {
                    lhs: Expr::HighestSpellLevel(SpellKind::Arcane),
                    op: Cmp::Gte,
                    rhs: Expr::Const(1),
                },
                Applies::Not(Box::new(Applies::Compare {
                    lhs: Expr::ClassLevel("sorcerer".to_owned()),
                    op: Cmp::Gte,
                    rhs: Expr::Const(1),
                })),
            ],
        };
        // Still Err under F3c: n = 3 of 3 needs the situational
        // spontaneous-caster clause, which translates to no carrier.
        determine_carriers(&dragon_disciple_gate)
            .expect_err("an AtLeast-wrapped Arcane term must never select wizard");

        let evangelist_gate = Applies::AtLeast {
            n: 1,
            of: vec![
                Applies::Compare { lhs: Expr::BaseAttack, op: Cmp::Gte, rhs: Expr::Const(5) },
                Applies::AtLeast {
                    n: 1,
                    of: vec![
                        Applies::Compare {
                            lhs: Expr::HighestSpellLevel(SpellKind::Divine),
                            op: Cmp::Gte,
                            rhs: Expr::Const(3),
                        },
                        Applies::Compare {
                            lhs: Expr::HighestSpellLevel(SpellKind::Arcane),
                            op: Cmp::Gte,
                            rhs: Expr::Const(3),
                        },
                    ],
                },
                Applies::Situational { text: "5 ranks".to_owned() },
            ],
        };
        // F3c: the first branch in oracle order (BAB +5) translates, so the
        // fighter floor carries it -- never both wizard and cleric.
        let evangelist = choose_carriers(&evangelist_gate).expect("the BAB branch translates");
        assert_eq!(evangelist.carriers, vec![PrestigeCarrier::Fighter]);
        assert!(evangelist.reason.contains("took branch(es) [1]"), "reason: {}", evangelist.reason);

        // A bare `Expr::CasterLevel` (no `HighestSpellLevel` at all) buried
        // in a `Not` is caster-shaped too and must also report Unknown --
        // `gate_has_any_caster_signal` reads `CasterLevel`, not only
        // `HighestSpellLevel`.
        let bare_caster_level_gate = Applies::Not(Box::new(Applies::Compare {
            lhs: Expr::CasterLevel(ClassRef::Holder),
            op: Cmp::Gte,
            rhs: Expr::Const(1),
        }));
        determine_carriers(&bare_caster_level_gate)
            .expect_err("a Not-wrapped bare CasterLevel term must never fall through to Fighter");

        // The real corpus rows named in the F0-check finding must exhibit
        // the same behaviour through the full `carrier_assignment` path,
        // not only the synthetic-gate unit coverage above.
        let entries = census();
        for (class_id, expected) in [
            ("class:pure_legion_enforcer", Some(vec![PrestigeCarrier::Fighter])),
            // F3c2: the gate's third caster branch names `ClassLevel(sorcerer) >= 1` -> the
            // sorcerer carries it (never the wizard the F0-check finding refused).
            ("class:dragon_disciple", Some(vec![PrestigeCarrier::Named("sorcerer")])),
            ("class:evangelist", Some(vec![PrestigeCarrier::Fighter])),
            ("class:harrower", Some(vec![PrestigeCarrier::Wizard])),
            ("class:dark_tempest", Some(vec![PrestigeCarrier::Wizard])),
        ] {
            let entry = entries.get(class_id).unwrap_or_else(|| panic!("{class_id} must be in the census"));
            let result = carrier_assignment(entry);
            match expected {
                Some(carriers) => assert_eq!(result.as_ref().ok(), Some(&carriers), "{class_id}: {result:?}"),
                None => assert!(result.is_err(), "{class_id}: expected Unknown (Err) -- got {result:?}"),
            }
        }

        // A class whose caster term IS mandatory and top-level (never
        // wrapped in Not/AtLeast) must still ground normally --
        // `arcane_archer` (§0.7) and `mystic_theurge` (both terms
        // independently mandatory) are unaffected by this guard.
        let arcane_archer =
            entries.get("class:arcane_archer").expect("arcane_archer must be in the census");
        assert_eq!(
            carrier_assignment(arcane_archer).expect("arcane_archer's gate must ground"),
            vec![PrestigeCarrier::Wizard]
        );
        let mystic_theurge =
            entries.get("class:mystic_theurge").expect("mystic_theurge must be in the census");
        assert_eq!(
            carrier_assignment(mystic_theurge).expect("mystic_theurge's gate must ground"),
            vec![PrestigeCarrier::Wizard, PrestigeCarrier::Cleric]
        );
    }

    #[test]
    fn prestige_carrier_distribution_is_measured_and_printed() {
        // Not a pinned-number assertion (§8 review finding 8's own
        // "measured, never guessed" posture) -- just proves the three
        // buckets §2's own review-finding-14 evidence names are all
        // reachable from this code, and prints the real split for the F0c
        // commit's own summary to quote. Re-derive with:
        // `cargo test --locked -j 2 --lib \
        //   class_census::tests::prestige_carrier_distribution_is_measured_and_printed \
        //   -- --nocapture`
        let entries = census();
        let prestige = prestige_entries(&entries);
        let mut wizard_only = 0usize;
        let mut cleric_only = 0usize;
        let mut dual = 0usize;
        let mut fighter = 0usize;
        let mut unknown = 0usize;
        let mut named = 0usize;
        let mut dual_names: Vec<&str> = Vec::new();
        let mut unknown_names: Vec<&str> = Vec::new();
        let mut named_names: Vec<&str> = Vec::new();
        for entry in &prestige {
            match carrier_assignment(entry) {
                Ok(carriers) => match carriers.as_slice() {
                    [PrestigeCarrier::Wizard] => wizard_only += 1,
                    [PrestigeCarrier::Cleric] => cleric_only += 1,
                    [PrestigeCarrier::Fighter] => fighter += 1,
                    [PrestigeCarrier::Wizard, PrestigeCarrier::Cleric] => {
                        dual += 1;
                        dual_names.push(&entry.class_id);
                    }
                    [PrestigeCarrier::Named(_)] => {
                        named += 1;
                        named_names.push(&entry.class_id);
                    }
                    other => panic!("{}: unexpected carrier shape {other:?}", entry.class_id),
                },
                // F0-check findings 1/4: a caster-shaped gate the rule
                // cannot ground (a caster signal reachable only through
                // Not/AtLeast) is Unknown, not guessed into a bucket.
                Err(_) => {
                    unknown += 1;
                    unknown_names.push(&entry.class_id);
                }
            }
        }
        assert_eq!(
            wizard_only + cleric_only + dual + fighter + unknown + named,
            75,
            "carrier buckets must partition all 75 prestige classes"
        );
        // F0-check finding 7(b): §2's own review-finding-14 evidence
        // (23 BAB-term + 43 neither = 66 fighter-carrier, 2 dual, 6
        // single-caster) was measured BEFORE the F0-check fix for findings
        // 1/4, and disagreed with the implementation's own pre-fix
        // measurement (59/2/13) by 7 classes without a logged correction.
        // Both are now superseded: pin the full four-way split the fixed
        // carrier rule actually measures (`scripts/retro.py` correction
        // logged in this cycle's F0-check-fix commit body), not only the
        // dual count.
        // SD-36 Epic F1c-3 (2026-09-23): the product-identity classes' own
        // `CLASS:<name>` continuation rows (their prerequisites) are read now.
        // Magaambyan Arcanist's mandatory arcane term moves it fighter ->
        // wizard (6 -> 7); it and the four new ungroundable gates (harrower,
        // hellknight_signifer, pathfinder_savant, storm_kindler) leave the
        // fighter floor (55 -> 50).
        // SD-36 Epic F3c (2026-09-24): the carrier rule walks `AtLeast` /
        // `Any` / `Not` (see `every_prestige_class_gets_a_carrier_or_is_named_unknown`):
        // wizard 7 -> 15 (+6 `Any` gates, +harrower, +pathfinder_savant),
        // fighter 50 -> 52 (+evangelist, +pure_legion_enforcer).
        // + technology_guide's Technomancer (PRESPELLTYPE Arcane): wizard 15 -> 16.
        assert_eq!(wizard_only, 16, "measured wizard-only prestige carrier count moved off 16");
        assert_eq!(cleric_only, 5, "measured cleric-only prestige carrier count moved off 5");
        assert_eq!(fighter, 52, "measured fighter-floor prestige carrier count moved off 52");
        // Measured after the F0-check fix for findings 1/4: mystic_theurge
        // is the only class whose Arcane AND Divine terms are BOTH
        // mandatory, positive, top-level clauses (grounding independently
        // to wizard and cleric). evangelist's dual-caster clause is one
        // OPTIONAL alternative inside an `AtLeast`, and dragon_disciple's
        // Arcane clause and pure_legion_enforcer's Divine clause are each
        // reachable only through an `AtLeast`/`Not` -- all three are now
        // Unknown, not guessed.
        assert_eq!(
            dual, 1,
            "measured dual-caster (BOTH terms mandatory and top-level) prestige count moved off \
             the F0-check-fixed 1 (mystic_theurge only): got {dual_names:?}"
        );
        assert!(
            dual_names.contains(&"class:mystic_theurge"),
            "the one dual-caster id moved off mystic_theurge: {dual_names:?}"
        );
        // Also 7, for the same two root causes named in
        // `every_prestige_class_gets_a_carrier_or_is_named_unknown`'s own
        // comment (three Not/AtLeast-only caster mentions, four mandatory
        // top-level `HighestSpellLevel(Any)` terms this model cannot assign
        // to either carrier without guessing).
        // 7 -> 11 on 2026-09-23 (SD-36 Epic F1c-3): see
        // `every_prestige_class_gets_a_carrier_or_is_named_unknown`.
        // 11 -> 1 on 2026-09-24 (SD-36 Epic F3c).
        // 1 -> 0 on 2026-09-24 (SD-36 Epic F3c2): dragon_disciple's gate names
        // `ClassLevel(sorcerer) >= 1`, so the sorcerer is its (named) carrier -- the one gate of
        // 74 that names a class level at all.
        assert!(unknown_names.is_empty(), "measured ungroundable-gate prestige set moved off []: {unknown_names:?}");
        assert_eq!(unknown, 0);
        assert_eq!(named_names, vec!["class:dragon_disciple"], "named-class carriers moved off [dragon_disciple]");
        assert_eq!(named, 1);
    }

    #[test]
    fn a_dual_caster_prestige_class_gets_two_independent_carriers() {
        let entries = census();
        let mystic_theurge = entries
            .get("class:mystic_theurge")
            .expect("mystic_theurge must be in the prestige census");
        let carriers = carrier_assignment(mystic_theurge).expect("mystic_theurge's gate must load");
        assert_eq!(
            carriers,
            vec![PrestigeCarrier::Wizard, PrestigeCarrier::Cleric],
            "mystic_theurge's gate carries both an Arcane and a Divine HighestSpellLevel term"
        );
    }

    #[test]
    fn a_bare_bab_prestige_class_gets_the_fighter_floor() {
        let entries = census();
        let arcane_archer = entries
            .get("class:arcane_archer")
            .expect("arcane_archer must be in the prestige census");
        let carriers = carrier_assignment(arcane_archer).expect("arcane_archer's gate must load");
        // Arcane Archer's real gate (§0.7) carries `HighestSpellLevel
        // Arcane >= 1` among its clauses -- it is a caster-entry prestige
        // class, so its carrier is Wizard, never the Fighter floor. This
        // pins the carrier rule against the one class this document's own
        // §0.7 already names, rather than only against synthetic gates.
        assert_eq!(
            carriers,
            vec![PrestigeCarrier::Wizard],
            "arcane_archer's own §0.7-cited gate carries an Arcane HighestSpellLevel term"
        );
    }

    #[test]
    fn carrier_rule_is_pure_over_synthetic_gates() {
        // Direct unit coverage of `determine_carriers`, independent of the
        // corpus, so the rule's own four branches are pinned even if a
        // future corpus edit happened to leave no real class exercising one
        // of them.
        let bab_only = Applies::Compare { lhs: Expr::BaseAttack, op: Cmp::Gte, rhs: Expr::Const(5) };
        assert_eq!(determine_carriers(&bab_only).unwrap(), vec![PrestigeCarrier::Fighter]);

        let arcane_only = Applies::Compare {
            lhs: Expr::HighestSpellLevel(SpellKind::Arcane),
            op: Cmp::Gte,
            rhs: Expr::Const(1),
        };
        assert_eq!(determine_carriers(&arcane_only).unwrap(), vec![PrestigeCarrier::Wizard]);

        let divine_only = Applies::Compare {
            lhs: Expr::HighestSpellLevel(SpellKind::Divine),
            op: Cmp::Gte,
            rhs: Expr::Const(1),
        };
        assert_eq!(determine_carriers(&divine_only).unwrap(), vec![PrestigeCarrier::Cleric]);

        let dual = Applies::All(vec![arcane_only, divine_only]);
        assert_eq!(
            determine_carriers(&dual).unwrap(),
            vec![PrestigeCarrier::Wizard, PrestigeCarrier::Cleric]
        );

        // F3c: a `Not` of a spell-kind term is a prohibition -- the
        // fighter floor meets it, and it is never read as a demand.
        let not_wrapped = Applies::Not(Box::new(Applies::Compare {
            lhs: Expr::HighestSpellLevel(SpellKind::Arcane),
            op: Cmp::Gte,
            rhs: Expr::Const(1),
        }));
        assert_eq!(determine_carriers(&not_wrapped).unwrap(), vec![PrestigeCarrier::Fighter]);

        // F3c: an `AtLeast` takes its first translatable branch in oracle
        // order, and the reason names the branch.
        let at_least_wrapped = Applies::AtLeast {
            n: 1,
            of: vec![Applies::Compare {
                lhs: Expr::HighestSpellLevel(SpellKind::Divine),
                op: Cmp::Gte,
                rhs: Expr::Const(1),
            }],
        };
        assert_eq!(determine_carriers(&at_least_wrapped).unwrap(), vec![PrestigeCarrier::Cleric]);
        let skips_an_untranslatable_branch = Applies::AtLeast {
            n: 1,
            of: vec![
                Applies::Situational { text: "requires a spontaneous caster".to_owned() },
                Applies::Compare {
                    lhs: Expr::HighestSpellLevel(SpellKind::Arcane),
                    op: Cmp::Gte,
                    rhs: Expr::Const(3),
                },
                Applies::Compare {
                    lhs: Expr::HighestSpellLevel(SpellKind::Divine),
                    op: Cmp::Gte,
                    rhs: Expr::Const(3),
                },
            ],
        };
        let choice = choose_carriers(&skips_an_untranslatable_branch).unwrap();
        assert_eq!(choice.carriers, vec![PrestigeCarrier::Wizard]);
        assert!(choice.reason.contains("took branch(es) [2]"), "reason: {}", choice.reason);

        // F3c: `HighestSpellLevel(Any)` is "at least 1 of Arcane, Divine" in
        // that order -- wizard, unless the gate forbids arcane casting.
        let any_caster = Applies::Compare {
            lhs: Expr::HighestSpellLevel(SpellKind::Any),
            op: Cmp::Gte,
            rhs: Expr::Const(2),
        };
        assert_eq!(determine_carriers(&any_caster).unwrap(), vec![PrestigeCarrier::Wizard]);
        let any_but_not_arcane = Applies::All(vec![
            any_caster.clone(),
            Applies::Not(Box::new(Applies::Compare {
                lhs: Expr::HighestSpellLevel(SpellKind::Arcane),
                op: Cmp::Gte,
                rhs: Expr::Const(1),
            })),
        ]);
        assert_eq!(determine_carriers(&any_but_not_arcane).unwrap(), vec![PrestigeCarrier::Cleric]);

        // A gate that demands and forbids the same kind names no carrier.
        let contradiction = Applies::All(vec![
            Applies::Compare {
                lhs: Expr::HighestSpellLevel(SpellKind::Divine),
                op: Cmp::Gte,
                rhs: Expr::Const(1),
            },
            Applies::Not(Box::new(Applies::Compare {
                lhs: Expr::HighestSpellLevel(SpellKind::Divine),
                op: Cmp::Gte,
                rhs: Expr::Const(1),
            })),
        ]);
        assert!(determine_carriers(&contradiction).is_err());

        // A caster term only reachable through a branch that does not
        // translate (a psychic kind: no carrier casts it) stays Err.
        let psychic_only = Applies::Compare {
            lhs: Expr::HighestSpellLevel(SpellKind::Psychic),
            op: Cmp::Gte,
            rhs: Expr::Const(1),
        };
        assert!(determine_carriers(&psychic_only).is_err());

        // A gate with no caster signal at all, anywhere, still floors to
        // Fighter -- the guard only fires for a caster signal it can see
        // but cannot ground.
        let no_caster_signal_at_all =
            Applies::Not(Box::new(Applies::Compare { lhs: Expr::BaseAttack, op: Cmp::Gte, rhs: Expr::Const(1) }));
        assert_eq!(determine_carriers(&no_caster_signal_at_all).unwrap(), vec![PrestigeCarrier::Fighter]);
    }

    #[test]
    fn the_bab_cap_precedent_never_bites_today() {
        // §2's own review-finding-14 evidence: 23 prestige classes carry a
        // bare BaseAttack term, max value 7 -- `fighter 7 + max_level 10 =
        // 17 <= 20`, so the cap is never actually reached by a BAB term
        // alone. Pin the arithmetic itself (not the corpus scan, which
        // `prestige_carrier_distribution_is_measured_and_printed` already
        // covers indirectly): a BAB-7 requirement never needs capping
        // against any prestige class's own real max_level.
        let req = NumericRequirement {
            description: "BaseAttack >= 7".to_owned(),
            axis: NumericAxis::BaseAttack,
            required: 7,
        };
        let level = level_meeting(PrestigeCarrier::Fighter, &req).expect("fighter must reach BAB 7");
        assert_eq!(level, 7, "fighter's own BAB is full (1:1 with level)");
        // §2's own evidence uses the real 10-level ceiling most BAB-gated
        // prestige classes carry (`DEFAULT_PRESTIGE_MAX_LEVEL`); the doc's
        // own arithmetic (`fighter 7 + max_level 10 = 17 <= 20`) is pinned
        // directly, not generalised past what the corpus actually shows.
        let prestige_max_level = 10u8;
        assert!(
            u16::from(level) + u16::from(prestige_max_level) <= 20,
            "a BAB-7 requirement must never trip the level cap at the real 10-level prestige ceiling"
        );
    }

    #[test]
    #[ignore = "slow"]
    fn every_prestige_class_alone_is_measured_today() {
        // Negative-control measurement (§2's second census column,
        // `alone_status`): every prestige class swept ALONE -- reusing
        // `sweep_class` exactly as F0b's own base-class sweep does -- so
        // this batch's commit can quote the real, measured
        // `BASELINE_CENSUS_PRESTIGE_ALONE_BLOCKED` figure rather than assert
        // one. Not itself the RED-until-F2 test (below): this one only
        // proves the sweep runs and records what it finds.
        let entries = census();
        let prestige = prestige_entries(&entries);
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let results: Vec<ClassSweepResult> =
            prestige.iter().map(|entry| sweep_class(&fixture, entry)).collect();
        assert_eq!(results.len(), 75, "an id was swept more than once, or one was skipped");
        let blocked = results.iter().filter(|r| !r.computed()).count();
        // Recorded, not forced: today's honest baseline is that every
        // prestige class alone is Blocked (no chassis population accepts a
        // bare-Prestige-tagged id per §0.5), matching
        // `BASELINE_CENSUS_PRESTIGE_ALONE_BLOCKED=74`. If a future corpus
        // or engine change makes one of these Computed alone, this
        // assertion goes red and the baseline moves with a logged
        // `scripts/retro.py correction` -- not a silent widening.
        assert_eq!(
            blocked, 75,
            "prestige-alone Blocked count moved off the measured baseline of 75 -- log a correction \
             before raising BASELINE_CENSUS_PRESTIGE_ALONE_BLOCKED"
        );
    }

    #[test]
    #[ignore = "slow"]
    fn prestige_alone_is_blocked_with_the_game_rule() {
        // §2: "every prestige class alone must be Blocked with the F2
        // game-rule diagnostic (74 of 74)." Pinned RED until Epic F2b named
        // that id (this test's placeholder was
        // `class_chassis.prestige_requires_a_carrier_class`); F2b's rule is
        // `compute_class_chassis`'s prestige-alone branch, swept here at every
        // level of every prestige class, not only level 1.
        const F2_GAME_RULE_DIAGNOSTIC_ID: &str = "prestige_class.requires_base_class_levels";

        let entries = census();
        let prestige = prestige_entries(&entries);
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let mut missing: Vec<String> = Vec::new();
        for entry in &prestige {
            let result = sweep_class(&fixture, entry);
            assert!(!result.computed(), "{}: expected Blocked alone, got Computed", entry.class_id);
            let has_game_rule_diagnostic =
                result.blocking.iter().any(|b| b.id == F2_GAME_RULE_DIAGNOSTIC_ID);
            if !has_game_rule_diagnostic {
                missing.push(entry.class_id.clone());
            }
        }
        assert!(
            missing.is_empty(),
            "prestige classes Blocked alone but not by the F2 game-rule diagnostic \
             ({F2_GAME_RULE_DIAGNOSTIC_ID}): {missing:?}"
        );
    }

    #[test]
    #[ignore = "slow"]
    fn build_prestige_row_covers_every_prestige_class_with_a_mix_per_carrier() {
        let entries = census();
        let prestige = prestige_entries(&entries);
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        for entry in prestige.iter().take(3) {
            let row = build_prestige_row(&fixture, entry);
            assert!(row.load_error.is_none(), "{}: {:?}", entry.class_id, row.load_error);
            assert_eq!(row.mixes.len(), row.carriers.len(), "{}: one mix per named carrier", entry.class_id);
            for (sweep, gate) in &row.mixes {
                assert_eq!(
                    sweep.levels_computed.len() + sweep.levels_blocked.len(),
                    usize::from(entry.max_level),
                    "{}: every prestige level must be swept exactly once",
                    entry.class_id
                );
                assert!(
                    ["met", "unmet", "unknown"].contains(&gate.status),
                    "{}: entry gate status must be one of met/unmet/unknown, got {}",
                    entry.class_id,
                    gate.status
                );
            }
            assert!(
                ["met", "unmet", "unknown", "partially-met"].contains(&row.entry_gate_status),
                "{}: row entry_gate_status {} is not one of the four documented values",
                entry.class_id,
                row.entry_gate_status
            );
        }
    }

    #[test]
    #[ignore = "slow"]
    fn f3c_carriers_named_through_at_least_any_and_not_reach_the_engine() {
        // SD-36 F3c. Before F3c these rows had no carrier (`mixes` empty, status
        // "unknown"); the census measured 11 such rows (census-f3c-0.json).
        let entries = census();
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let row = |id: &str| build_prestige_row(&fixture, entries.get(id).unwrap_or_else(|| panic!("{id}")));

        // An `AtLeast` of Arcane-or-Divine: branch 1 (Arcane) in oracle order.
        let harrower = row("class:harrower");
        assert_eq!(harrower.status, "computed", "{:?}", harrower.mixes.iter().map(|m| &m.0.blocking).collect::<Vec<_>>());
        assert_eq!(harrower.carriers, vec![PrestigeCarrier::Wizard]);
        let reason = harrower.carrier_reason.as_deref().expect("a named carrier carries its reason");
        assert!(reason.contains("at least 1 of 2: took branch(es) [1]"), "{reason}");

        // A mandatory `HighestSpellLevel(Any) >= 2`, plus an at-least-4-of-4 skill clause
        // whose 6-rank terms lift the carrier to level 6.
        let storm_kindler = row("class:storm_kindler");
        assert_eq!(storm_kindler.status, "computed");
        assert_eq!(storm_kindler.mixes[0].1.carrier_level, 6);
        assert!(storm_kindler.carrier_reason.as_deref().unwrap_or("").contains("HighestSpellLevel(Any)"));

        // A prohibition names the fighter floor. Its converted save formula is the oracle-formula
        // defect pinned in multiclass_fold; since STC-47 E4.2 the fold reads the oracle's own
        // good/poor declaration for it, so the mix computes.
        let pure_legion_enforcer = row("class:pure_legion_enforcer");
        assert_eq!(pure_legion_enforcer.carriers, vec![PrestigeCarrier::Fighter]);
        let blocking: Vec<&str> = pure_legion_enforcer.mixes[0].0.blocking.iter().map(|b| b.id.as_str()).collect();
        assert!(blocking.is_empty(), "{blocking:?}");
        assert_eq!(pure_legion_enforcer.status, "computed");

        // F3c2: the third caster branch names the sorcerer and the draconic bloodline; the
        // sorcerer 5 mix (draconic pick seeded) reaches the engine. F3c4 (pin moved,
        // retro-logged): the Draconic pick links to its converted option, leaving ONE line,
        // `combat.baseline_weapon_proficiency_unknown` (closure defect `Internal|Bite`). F3c5
        // (pin moved, retro-logged): that Internal natural-attack helper row converts as
        // `Fact::NaturalAttack("Bite")` on Dragon Bite, so Dragon Disciple's closure is attested
        // and the proficiency reader answers Known(empty) -- "Dragon disciples gain no
        // proficiency with any weapon or armor" (CRB p.380). The mix computes at every level.
        let dragon_disciple = row("class:dragon_disciple");
        assert_eq!(dragon_disciple.carriers, vec![PrestigeCarrier::Named("sorcerer")]);
        assert_eq!(dragon_disciple.mixes[0].1.carrier_level, 5);
        let blocking: Vec<&str> = dragon_disciple.mixes[0].0.blocking.iter().map(|b| b.id.as_str()).collect();
        assert!(blocking.is_empty(), "{blocking:?}");
        assert_eq!(dragon_disciple.status, "computed");
    }

    // -----------------------------------------------------------------
    // F0d tests (docs/stc/stc-36-consolidation/epic-f-class-completion.md
    // §2 "Mix panel", §5 review finding 8): the multiclass mix panel, its
    // sweep, and the grep-measured sync check on its own size.
    // -----------------------------------------------------------------

    #[test]
    fn mix_panel_loads_and_matches_its_own_row_count() {
        let panel = load_mix_panel().expect("committed mix panel must load and parse cleanly");
        assert!(!panel.is_empty(), "mix panel must not be empty");
        for row in &panel {
            assert_eq!(
                row.classes.len(),
                2,
                "{}: every panel row today is a two-class mix (class under test + widening \
                 class), got {:?}",
                row.key,
                row.classes
            );
        }
        let keys: BTreeSet<&str> = panel.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys.len(), panel.len(), "panel keys must be unique (no test double-counted)");
    }

    /// The sync test: the panel's own size must equal the number of
    /// EXISTING multiclass negative-control tests, measured fresh by grep
    /// every time this test runs -- never pinned as a bare literal that
    /// could silently drift from the real test suites the panel claims to
    /// mirror (review finding 8's own "measured, never guessed" mandate,
    /// applied to F0d's own denominator, not just F3's).
    ///
    /// Three independent, stated commands, re-derivable by hand:
    ///
    /// ```text
    /// git grep -ohE 'multiclass_[a-z0-9_]+_is_not_promoted_by_this_slice' -- tests/class_level_progression_11_to_20/ | sort -u | wc -l
    /// git grep -ohE 'multiclass_[a-z0-9_]+_is_not_promoted_by_this_slice' -- tests/class_level_progression_2_to_10/ | sort -u | wc -l
    /// find tests -mindepth 1 -maxdepth 2 -name '*.rs' -not -path 'tests/class_level_progression_*' -print0 | xargs -0 grep -l 'fn multiclass_.*_is_not_promoted_by_this_slice' | wc -l
    /// ```
    ///
    /// Measured 2026-09-21: 88 + 84 + 13 = 185 -- `BASELINE_CENSUS_MIX_COMPUTED`'s
    /// own provenance (`scripts/verify-baselines.env`). The first two
    /// greps count the DISTINCT `multiclass_..._is_not_promoted_by_this_slice`
    /// identifier text occurring anywhere in each directory -- this single
    /// pattern matches BOTH a macro invocation's `$fn_name` argument (the
    /// `MULTICLASS_NEG_ROWS`/`multiclass_negative_controls!`-driven tests)
    /// AND a hand-written `fn <name>(` definition (the tests in the same
    /// directories that don't call the shared macro), because both shapes
    /// spell the bare identifier as literal text somewhere in the file --
    /// verified against `cargo test --test class_level_progression_11_to_20 -- --list \|
    /// grep -c multiclass` (88) and `cargo test --test class_level_progression_2_to_10
    /// -- --list \| grep -c multiclass` (84) matching byte-for-byte at
    /// authoring time (not re-run here: spawning a nested `cargo test`
    /// from inside `cargo test --lib` would violate this repo's
    /// one-cargo-command-at-a-time discipline).
    #[test]
    fn mix_panel_size_matches_the_measured_multiclass_negative_control_count() {
        let repo_root = repo_root();

        let unique_identifier_count = |dir: &str| -> usize {
            let output = Command::new("git")
                .args([
                    "grep",
                    "-ohE",
                    r"multiclass_[a-z0-9_]+_is_not_promoted_by_this_slice",
                    "--",
                    dir,
                ])
                .current_dir(&repo_root)
                .output()
                .unwrap_or_else(|e| panic!("git grep must be runnable inside a git checkout: {e}"));
            let exit_code = output.status.code();
            assert!(
                exit_code == Some(0) || exit_code == Some(1),
                "git grep -- {dir} exited unexpectedly (status={exit_code:?}); stderr:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            let text = String::from_utf8_lossy(&output.stdout);
            let unique: BTreeSet<&str> = text.lines().collect();
            unique.len()
        };

        let upper_levels_count = unique_identifier_count("tests/class_level_progression_11_to_20/");
        let lower_levels_count = unique_identifier_count("tests/class_level_progression_2_to_10/");

        let find_output = Command::new("bash")
            .arg("-c")
            .arg(
                "find tests -mindepth 1 -maxdepth 2 -name '*.rs' -not -path 'tests/class_level_progression_*' -print0 \
                 | xargs -0 grep -l 'fn multiclass_.*_is_not_promoted_by_this_slice' \
                 | wc -l",
            )
            .current_dir(&repo_root)
            .output()
            .unwrap_or_else(|e| panic!("find/grep/wc pipeline must be runnable: {e}"));
        assert!(
            find_output.status.success(),
            "hand-written top-level file count pipeline failed: {}",
            String::from_utf8_lossy(&find_output.stderr)
        );
        let top_level_count: usize = String::from_utf8_lossy(&find_output.stdout)
            .trim()
            .parse()
            .unwrap_or_else(|e| panic!("hand-written top-level file count was not a number: {e}"));

        let measured = upper_levels_count + lower_levels_count + top_level_count;

        let panel = load_mix_panel().expect("committed mix panel must load and parse cleanly");
        assert_eq!(
            panel.len(),
            measured,
            "mix panel has {} rows but the measured multiclass negative-control test count is \
             {upper_levels_count} (class_level_progression_11_to_20) + {lower_levels_count} (class_level_progression_2_to_10) \
             + {top_level_count} (hand-written top-level files) = {measured} -- re-run \
             `python3 scripts/extract_multiclass_census_panel.py` and commit the result",
            panel.len()
        );
        // Pinned so a future reader sees the measured figure without
        // re-running the greps -- if this goes red before the panel-size
        // assert above does, the pin moved, not the panel; log a
        // `scripts/retro.py correction` and update this literal together
        // with `scripts/verify-baselines.env`'s `BASELINE_CENSUS_MIX_COMPUTED`
        // comment.
        assert_eq!(measured, 185, "measured multiclass negative-control test count moved off 185");
    }

    #[test]
    #[ignore = "slow"]
    fn sweep_mix_panel_row_reports_a_real_status_and_dedupes_blocking_ids() {
        // Deliberately does NOT assert a specific class's expected status
        // by guessing: the census sweeps every mix through ONE shared
        // canonical fixture (`load_sweep_fixture`/`class_seeds`), not each
        // test's own individually-tuned fixture file, so a row's real
        // engine status here can legitimately differ from what its
        // originating hand-written test asserts against ITS OWN fixture.
        //
        // Measured directly (debugged via a full explanation/diagnostic
        // dump before this assertion was written, then removed --
        // `multiclass_barbarian_level10_is_not_promoted_by_this_slice`'s
        // panel row): the receipt is genuinely `Computed`, with exactly
        // the un-bounded `class_feature.barbarian.rage_execution.not_raging`
        // / `class_feature.fighter.weapon_and_armor_proficiency`
        // recognition records and zero claim-blocking diagnostics -- NOT
        // Blocked, unlike the original test's own dedicated level-10
        // fixture (which carries some other deliberate incompleteness
        // that keeps ITS receipt Blocked for an unrelated reason). Every
        // one of the panel's 185 mixes measures the same way under this
        // shared fixture: all 11 classes this panel exercises (barbarian,
        // bard, cleric, druid, fighter, monk, paladin, ranger, rogue,
        // sorcerer, wizard) are already in F0b's own measured 42-of-61
        // Computed-alone set (`docs/stc/stc-36-consolidation/artifacts/
        // epic-f/census-f0b.json`), so pairing any two of them recognizes
        // both halves' bounded progression correctly without introducing
        // a NEW claim-blocking diagnostic -- a real, wired, engine-derived
        // result (both classes' own explanations are present in the
        // receipt), not a fabricated one. §5's own words -- "what
        // claim-blocks `[barbarian 12, fighter 1]` is not measured yet" --
        // are answered here: under this fixture, NOTHING does; F3 will
        // need its own fixture(s) that actually leave a mix incomplete to
        // ever observe a Blocked mix-panel row.
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let panel = load_mix_panel().expect("committed mix panel must load and parse cleanly");
        let results = sweep_mix_panel(&fixture, &panel);

        assert_eq!(results.len(), panel.len(), "every panel row must produce exactly one sweep result");

        for result in &results {
            assert_eq!(
                result.computed,
                result.blocking_diagnostic_ids.is_empty(),
                "{}: computed={} but blocking_diagnostic_ids={:?} -- these must agree",
                result.key,
                result.computed,
                result.blocking_diagnostic_ids
            );
            let mut sorted_copy = result.blocking_diagnostic_ids.clone();
            sorted_copy.sort();
            sorted_copy.dedup();
            assert_eq!(
                result.blocking_diagnostic_ids, sorted_copy,
                "{}: blocking_diagnostic_ids must already be sorted and deduplicated",
                result.key
            );
        }
        let computed_count = results.iter().filter(|r| r.computed).count();
        // Pinned to the measured figure -- if this ever goes red, that IS
        // real corpus/engine movement worth a `scripts/retro.py
        // correction`, not a test to loosen.
        assert_eq!(
            computed_count,
            185,
            "measured mix-panel Computed count under the shared canonical fixture moved off 185 \
             of 185"
        );
    }

    #[test]
    fn mix_panel_blocking_histogram_sums_to_the_blocked_row_count() {
        let fixture = load_sweep_fixture().expect("shared deterministic fixture must load cleanly");
        let panel = load_mix_panel().expect("committed mix panel must load and parse cleanly");
        // Bounded to a small prefix -- this test proves the histogram's
        // own arithmetic, not the full corpus sweep (the committed
        // `census-f0d.json` artifact is the full, real measurement).
        let sample: Vec<MixPanelRow> = panel.into_iter().take(10).collect();
        let results = sweep_mix_panel(&fixture, &sample);
        let histogram = mix_panel_blocking_histogram(&results);

        let blocked_count = results.iter().filter(|r| !r.computed).count();
        let histogram_row_coverage: usize = {
            // Every Blocked row contributes at least one id to the
            // histogram; a Computed row contributes none. Since a row can
            // name more than one blocking id, sum the histogram's own
            // counts is >= blocked_count, never less, and every id's count
            // cannot exceed the sample size.
            histogram.values().copied().max().unwrap_or(0)
        };
        assert!(
            histogram_row_coverage <= sample.len(),
            "no single diagnostic id can block more rows than the sample itself"
        );
        if blocked_count > 0 {
            assert!(!histogram.is_empty(), "a nonzero Blocked count must produce a nonempty histogram");
        } else {
            assert!(histogram.is_empty(), "zero Blocked rows in the sample must produce an empty histogram");
        }
    }

    #[test]
    fn mix_panel_blocking_histogram_counts_rows_not_raw_occurrences() {
        // F0-check finding 7(a) (RED first): on today's real corpus every
        // one of the 185 mix-panel rows is Computed, so
        // `mix_panel_blocking_histogram_sums_to_the_blocked_row_count`'s
        // only live assertion is `histogram.is_empty()` -- the counting
        // rule itself (rows, not occurrences; per-row ids already
        // deduplicated) is exercised by no test with even one blocked row.
        // This test builds a synthetic `MixPanelSweepResult` vector with a
        // KNOWN shape and asserts the exact resulting map, independent of
        // whatever the live corpus happens to measure.
        fn row(key: &str, computed: bool, ids: &[&str]) -> MixPanelSweepResult {
            MixPanelSweepResult {
                key: key.to_owned(),
                source_file: "synthetic".to_owned(),
                test_fn: "synthetic".to_owned(),
                classes: vec![("fighter".to_owned(), 1)],
                computed,
                blocking_diagnostic_ids: ids.iter().map(|s| (*s).to_owned()).collect(),
            }
        }

        let synthetic = vec![
            row("a", true, &[]),
            row("b", false, &["class_chassis.unsupported"]),
            row("c", false, &["class_chassis.unsupported", "combat.baseline_unsupported"]),
            // A THIRD row also blocked by "class_chassis.unsupported" --
            // proves the histogram counts this id 3 (three ROWS), never 4
            // (which a raw-occurrence count could never produce here
            // anyway, since each row's own id list is already
            // deduplicated) and never 1 (which a buggy "set of ids seen at
            // all" implementation would produce).
            row("d", false, &["class_chassis.unsupported"]),
            row("e", true, &[]),
        ];

        let histogram = mix_panel_blocking_histogram(&synthetic);

        let mut expected: BTreeMap<String, usize> = BTreeMap::new();
        expected.insert("class_chassis.unsupported".to_owned(), 3);
        expected.insert("combat.baseline_unsupported".to_owned(), 1);
        assert_eq!(
            histogram, expected,
            "histogram must count exactly the known synthetic shape: 3 rows blocked by \
             class_chassis.unsupported, 1 by combat.baseline_unsupported"
        );

        // The blocked-row count itself, independent of the histogram, is
        // the other half of the "sums to the blocked row count" name this
        // sibling test carries: 3 of the 5 synthetic rows are blocked.
        let blocked_count = synthetic.iter().filter(|r| !r.computed).count();
        assert_eq!(blocked_count, 3);
    }

    /// SD-36 F3c2 (2): a gate branch that names `ClassLevel(<class>) >= n` makes THAT class the
    /// carrier, and a `Holds(Rule(<option>))` term in the same branch whose target is an option
    /// of a choice the carrier offers is seeded as the carrier's pick for the mix. Dragon
    /// Disciple (CRB p.380) is the one gate of 74 that names a class level: its caster clause's
    /// third branch is "at least 2 of [ClassLevel(sorcerer) >= 1, Holds
    /// sorcerer_bloodline_draconic]".
    #[test]
    fn dragon_disciple_names_its_sorcerer_carrier_and_seeds_the_draconic_bloodline() {
        let gate = prestige_applies_gate(&["core_rulebook".to_owned()], "dragon_disciple").expect("dragon disciple gate");
        let carriers = determine_carriers(&gate).map(|cs| cs.iter().map(|c| c.slug()).collect::<Vec<_>>());
        assert_eq!(carriers, Ok(vec!["sorcerer"]), "{gate:?}");
        let choice = choose_carriers(&gate).expect("named");
        assert_eq!(
            choice.picks,
            vec![(
                "sorcerer".to_owned(),
                SelectedChoice { choice_set_id: "choice:sorcerer_bloodline".to_owned(), selection_id: "bloodline:draconic".to_owned() }
            )],
            "{}",
            choice.reason
        );
        assert!(choice.reason.contains("took branch(es) [3]"), "{}", choice.reason);
        // The carrier level: ClassLevel(sorcerer) >= 1 under the floor of 5; 5 + 10 <= 20.
        let ge = evaluate_carrier(choice.carriers[0], &gate, 10);
        assert_eq!(ge.carrier_level, 5, "{ge:?}");
        assert!(ge.met.iter().any(|m| m.contains("ClassLevel sorcerer >= 1")), "{ge:?}");
        // The mix carries the draconic pick INSTEAD of the sorcerer's canonical arcane one.
        let fixture = load_sweep_fixture().expect("fixture");
        let input = input_for_mix_with_picks(&fixture, &[("sorcerer", 5), ("dragon_disciple", 1)], &choice.picks);
        let bloodlines: Vec<&str> = input
            .chosen
            .selected_choices
            .iter()
            .filter(|c| c.choice_set_id == "choice:sorcerer_bloodline")
            .map(|c| c.selection_id.as_str())
            .collect();
        assert_eq!(bloodlines, vec!["bloodline:draconic"]);
        // Negative control: an option no named class offers does not translate.
        assert!(carrier_pick_for_option("sorcerer", "advanced_class_guide:class_feature:eldritch_scion_spells").is_none());
        assert!(carrier_pick_for_option("wizard", "core_rulebook:class_feature:sorcerer_bloodline_draconic").is_none());
    }

    /// SD-36 F4a (acceptance F4.5, review finding 13): a census row the desktop roster leaves
    /// out always carries a NAMED reason from the closed [`RosterReason`] set -- never a bare
    /// boolean -- and the count per reason is the measured census. Measured 2026-09-26 over the
    /// 137 census ids: offered 59, prestige 74, ex_state 4, not_computed 0, hit_die_absent 0.
    /// §0.4's 7 hit-die-absent class RECORDS are not census ids at all (none carries a
    /// chassis, `the_seven_hit_die_absent_records_have_no_chassis_at_all`), so they are
    /// asserted absent from the census by id rather than present under `hit_die_absent`.
    #[test]
    #[ignore = "slow"]
    fn no_computed_class_is_unoffered_without_a_named_reason() {
        let fixture = load_sweep_fixture().expect("shared fixture loads");
        let entries = census();
        let rows = roster_reasons(&fixture, &entries);
        assert_eq!(rows.len(), 138, "census id count moved off 138");

        let mut by_reason: BTreeMap<RosterReason, Vec<String>> = BTreeMap::new();
        for (entry, sweep, reason) in &rows {
            by_reason.entry(*reason).or_default().push(entry.class_id.clone());
            match reason {
                RosterReason::Offered => {
                    let sweep = sweep.as_ref().expect("an offered class was swept");
                    assert!(sweep.computed() && !sweep.levels_computed.is_empty(), "{} offered but not Computed", entry.class_id);
                    assert!(roster_hit_die(entry).is_some(), "{} offered with no hit die", entry.class_id);
                    assert!(!entry.is_prestige && !is_ex_state(entry), "{} offered but prestige/Ex-*", entry.class_id);
                }
                RosterReason::NotComputed => {
                    assert!(!sweep.as_ref().expect("swept").computed(), "{} named not_computed but is Computed", entry.class_id);
                }
                RosterReason::HitDieAbsent => {
                    assert!(roster_hit_die(entry).is_none(), "{} named hit_die_absent but states one", entry.class_id);
                }
                RosterReason::Prestige => assert!(entry.is_prestige, "{}", entry.class_id),
                RosterReason::ExState => assert!(is_ex_state(entry), "{}", entry.class_id),
            }
            assert_eq!(reason.in_desktop_roster(), *reason == RosterReason::Offered);
        }
        let count = |reason: RosterReason| by_reason.get(&reason).map_or(0, Vec::len);
        let summary = format!("{by_reason:?}");
        assert_eq!(count(RosterReason::Offered), 59, "offered: {summary}");
        assert_eq!(count(RosterReason::Prestige), 75, "prestige: {summary}");
        assert_eq!(count(RosterReason::ExState), 4, "ex_state: {summary}");
        assert_eq!(count(RosterReason::NotComputed), 0, "not_computed: {summary}");
        assert_eq!(count(RosterReason::HitDieAbsent), 0, "hit_die_absent: {summary}");
        assert_eq!(
            by_reason.get(&RosterReason::ExState).cloned().unwrap_or_default(),
            vec!["class:ex_antipaladin", "class:ex_barbarian", "class:ex_inquisitor", "class:ex_paladin"],
        );
        for slug in [
            "psychic_detective",
            "gifted_blade",
            "gifted_blade_marksman_power_list",
            "unlocked_talent",
            "sorcerer_cleric_arcane",
            "vwarlock",
            "vcabalist",
        ] {
            assert!(
                !entries.contains_key(&format!("class:{slug}")),
                "§0.4 hit-die-absent record `{slug}` is now a census id: it must carry a named roster reason"
            );
        }

        // The roster the desktop reads is exactly the offered rows, grouped by family.
        let roster = class_creation_roster().expect("roster builds");
        let mut offered_ids: Vec<String> = by_reason.get(&RosterReason::Offered).cloned().unwrap_or_default();
        let mut roster_ids: Vec<String> = roster.iter().map(|r| r.id.clone()).collect();
        let families: Vec<ClassFamily> = roster.iter().map(|r| r.family).collect();
        let mut sorted_families = families.clone();
        sorted_families.sort();
        assert_eq!(families, sorted_families, "roster is grouped by family");
        offered_ids.sort();
        roster_ids.sort();
        assert_eq!(roster_ids, offered_ids);
    }

    /// SD-36 F6c (b): a printed prestige entry requirement names things by their LABEL, never
    /// by a raw converted id (`core_rulebook:feat:weapon_focus`). Scans every top-level printed
    /// term of every census prestige gate (the lines `prestige_entry_requirements` prints).
    #[test]
    fn no_prestige_requirement_line_prints_a_raw_id() {
        use crate::rules_core::level_up_option_filter::describe_gate;
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("package");
        let is_raw_id = |line: &str| {
            let bytes = line.as_bytes();
            (1..bytes.len().saturating_sub(1)).any(|i| {
                bytes[i] == b':' && !bytes[i - 1].is_ascii_whitespace() && !bytes[i + 1].is_ascii_whitespace()
            })
        };
        let (mut gates, mut lines, mut raw) = (0usize, 0usize, Vec::new());
        let mut archer_line = None;
        for entry in census().values().filter(|entry| entry.is_prestige) {
            let slug = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);
            let gate = prestige_entry_gate_in(package, &entry.books, slug).expect("prestige gate");
            gates += 1;
            for term in top_level_terms(&gate).into_iter().filter(|t| !matches!(classify_term(t), TermClass::AlwaysMet)) {
                lines += 1;
                let text = describe_gate(package, term);
                if is_raw_id(&text) {
                    raw.push(format!("{}: {text}", entry.class_id));
                }
                if entry.class_id == "class:arcane_archer" && text.to_lowercase().contains("longbow") {
                    archer_line = Some(text.clone());
                }
            }
        }
        println!("prestige gates {gates}, printed requirement lines {lines}, lines with a raw id {}", raw.len());
        for line in &raw {
            println!("  RAW {line}");
        }
        assert_eq!(gates, 75, "the census prestige population moved");
        assert!(raw.is_empty(), "{} of {lines} printed requirement lines print a raw id:\n{}", raw.len(), raw.join("\n"));
        let archer_line = archer_line.expect("arcane archer's Weapon Focus (longbow) line");
        assert!(archer_line.contains("requires Longbow chosen for Weapon Focus"), "{archer_line}");
    }

    /// SD-36 F7c (b): every skill term in every census prestige gate prints the skill's LABEL.
    /// Scans the printed top-level terms of all 74 gates; a term that names a skill (ranks, total,
    /// or class skill) must print `skill_label` and must not print the id's lowercased slug.
    #[test]
    fn no_prestige_requirement_line_prints_a_skill_slug() {
        use crate::rules_core::level_up_option_filter::{describe_gate, skill_label};
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("package");
        let skill_ids = |term: &crate::rules_core::sheet_rule::Applies| -> Vec<String> {
            let json = serde_json::to_value(term).expect("term serializes");
            let mut out = Vec::new();
            let mut stack = vec![json];
            while let Some(v) = stack.pop() {
                match v {
                    serde_json::Value::Object(map) => {
                        for (k, v) in map {
                            match (k.as_str(), &v) {
                                ("SkillRanks" | "SkillTotal" | "ClassSkill", serde_json::Value::String(id)) => out.push(id.clone()),
                                _ => stack.push(v),
                            }
                        }
                    }
                    serde_json::Value::Array(items) => stack.extend(items),
                    _ => {}
                }
            }
            out
        };
        let (mut gates, mut lines, mut skill_lines, mut terms) = (0usize, 0usize, 0usize, 0usize);
        let mut slugs = Vec::new();
        let mut examples = Vec::new();
        for entry in census().values().filter(|entry| entry.is_prestige) {
            let slug = entry.class_id.strip_prefix("class:").unwrap_or(&entry.class_id);
            let gate = prestige_entry_gate_in(package, &entry.books, slug).expect("prestige gate");
            gates += 1;
            for term in top_level_terms(&gate).into_iter().filter(|t| !matches!(classify_term(t), TermClass::AlwaysMet)) {
                lines += 1;
                let ids = skill_ids(term);
                if ids.is_empty() {
                    continue;
                }
                skill_lines += 1;
                let text = describe_gate(package, term);
                for id in ids {
                    terms += 1;
                    let label = skill_label(package, &id);
                    let ok = label.as_ref().is_some_and(|label| text.contains(label.as_str()));
                    if !ok || (id.contains('_') && text.contains(&id.replace('_', " "))) {
                        slugs.push(format!("{}: `{id}` in {text:?}", entry.class_id));
                    }
                }
                if examples.len() < 6 {
                    examples.push(format!("{}: {text}", entry.class_id));
                }
            }
        }
        println!(
            "F7c(b) prestige gates {gates}; printed requirement lines {lines}; lines with a skill term {skill_lines}; skill terms {terms}; terms printing a slug {}",
            slugs.len()
        );
        for line in &examples {
            println!("  EXAMPLE {line}");
        }
        assert_eq!(gates, 75, "the census prestige population moved");
        assert!(terms > 0, "the scan found no skill term");
        assert!(slugs.is_empty(), "{} of {terms} skill terms print a slug:\n{}", slugs.len(), slugs.join("\n"));
    }

    /// SD-36 F6c (c): a domain count a class's own `DOMAIN:` grants fill is no pick and prints no
    /// line (`pool_link::withhold_class_granted_domain_counts`). The shaman's
    /// `BONUS:DOMAIN|NUMBER|1` (`acg_classes.lst:221`) is filled by its ten `DOMAIN:<X> (Spirit)`
    /// rows (`acg_classes.lst:259-268`), its spirit-magic lists: ACG p.35 gives the shaman a
    /// spirit, never a domain. Scans every domain-count line in the package.
    #[test]
    fn no_printed_domain_count_is_filled_by_its_own_class_grants() {
        use crate::rules_core::sheet_rule::{split_rule_id, BonusTarget, Granter, OptionSet};
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("package");
        let mut granting = std::collections::BTreeSet::new();
        for rule in package.rules.values().filter(|r| !r.id.contains('#') && split_rule_id(&r.id).1 == "domain") {
            for g in &rule.granted_by {
                if let Granter::Class { id, .. } = &g.by {
                    granting.insert(id.clone());
                }
            }
        }
        let counts: Vec<&crate::rules_core::sheet_rule::SheetRule> = package
            .rules
            .values()
            .filter(|r| matches!(&r.target, Some(BonusTarget::Other(t)) if t == "domains"))
            .collect();
        let offered = counts.iter().filter(|r| r.offers.as_ref().is_some_and(|o| matches!(o.from, OptionSet::Domains))).count();
        let class_owned: Vec<(&str, bool, bool)> = counts
            .iter()
            .filter(|r| split_rule_id(&r.id).1 == "class")
            .map(|r| (r.id.as_str(), r.print, granting.contains(split_rule_id(&r.id).2)))
            .collect();
        let wrong: Vec<&str> =
            class_owned.iter().filter(|(_, print, own)| *print && *own).map(|(id, ..)| *id).collect();
        println!(
            "domain-count lines {}, offering a domain {offered}; on a class record {}: {class_owned:?}; \
             classes whose own DOMAIN: rows grant domains {}: {granting:?}; printed and filled by the class's own grants {}",
            counts.len(),
            class_owned.len(),
            granting.len(),
            wrong.len()
        );
        assert!(wrong.is_empty(), "a domain count its own class's grants fill still prints: {wrong:?}");
        let shaman = package.rule("advanced_class_guide:class:shaman#bonus1").expect("shaman count");
        assert!(!shaman.print && shaman.offers.is_none(), "{shaman:?}");
        // The domain records only such a class grants are its slot's filler: held, never printed
        // under a "Domains" heading (the shaman's ten `<X> (Spirit)` spirit-magic lists).
        let withheld: std::collections::BTreeSet<&str> =
            class_owned.iter().filter(|(_, print, own)| !*print && *own).map(|(id, ..)| split_rule_id(id).2).collect();
        let class_only: Vec<(&str, bool)> = package
            .rules
            .values()
            .filter(|r| !r.id.contains('#') && split_rule_id(&r.id).1 == "domain" && !r.granted_by.is_empty())
            .filter(|r| r.granted_by.iter().all(|g| matches!(&g.by, Granter::Class { id, .. } if withheld.contains(id.as_str()))))
            .map(|r| (r.id.as_str(), r.print))
            .collect();
        println!("domain records only a withheld-count class grants: {} ({} printing): {class_only:?}", class_only.len(), class_only.iter().filter(|(_, p)| *p).count());
        assert_eq!(class_only.len(), 10, "the shaman's ten spirit-magic lists");
        assert!(class_only.iter().all(|(_, print)| !print), "{class_only:?}");
        assert!(package.rule("core_rulebook:domain:air").is_some_and(|r| r.print), "a druid/cleric domain still prints");
        // Cleric and Paladin grant no domain by class row: their counts are the player's picks.
        for id in ["core_rulebook:class:cleric#bonus1", "core_rulebook:class:paladin#bonus1"] {
            let rule = package.rule(id).expect(id);
            assert!(rule.print && rule.offers.is_some(), "{id}");
        }
    }

    /// An `ex_` id is an Ex-* state because its record is hidden, not because of its name.
    #[test]
    fn ex_state_reads_the_record_not_the_name() {
        let entries = census();
        assert!(is_ex_state(&entries["class:ex_paladin"]));
        let mut renamed = entries["class:fighter"].clone();
        assert!(!is_ex_state(&renamed));
        renamed.class_id = "class:ex_fighter".to_string();
        assert!(!is_ex_state(&renamed), "an ex_ id with no hidden record is not an Ex-* state");
    }
}
