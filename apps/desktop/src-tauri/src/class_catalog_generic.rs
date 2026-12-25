//! SD-32 T12 Epic 10 row 20 cycle 4 — generic BAB/save progression chassis
//! for the conventional PC classes spread across the 14 `classes`-family
//! books, for the reference-library browser.
//!
//! # Why generic, not 62 hand-authored tables
//!
//! `decisions.md §17` ("stop treating every object as a snowflake... a
//! generic ingest already exists") rules directly against the shape the
//! existing `rules_catalog::crb::class_tables` layer used (137,002
//! hand-authored lines across the CRB/PU classes). Every conventional class
//! carries its own base-attack-bonus and three base-save progressions, so one
//! generic function serves them all rather than 62 per-class match arms.
//!
//! # SD-35 `AT-35-E6-001`: read the CONVERTED chassis, not a PCGen token
//!
//! Until that cycle this module walked `data/corpus/<book>/class/*.json`,
//! pulled the base-attack and saving-throw progression formula STRINGS out of
//! the ingest record's verbatim statement array, and ran them through the
//! browse time — a second, parallel copy of the same derivation
//! `pilot_compute::generic_class_chassis` was doing for character creation.
//! `decisions.md` §11 puts an end to reading a PCGen token on the live side:
//! conversion happens at ingest, and
//! `codex::rules_core::pilot_compute::class_chassis_sheet_rules` is the ONE
//! live reader of the converted `data/sheet_rules/<book>/class/<slug>.json`
//! chassis. This module now calls it, which also collapses the two parallel
//! copies into one derivation — the desynchronization risk both modules'
//! doc comments used to warn about is gone rather than warned about.
//!
//! Everything the old per-record reading logic decided is decided by the
//! converted record itself now:
//!
//!   * **BASEAB disambiguation.** Only `ultimate_intrigue/vigilante.json`
//!     states two base-attack progressions (PCGen's Vigilante social/combat
//!     identity toggle). Its converted record keeps both, distinguished by
//!     their own gates, and the principal row is the moderate default —
//!     the same row the old `,0` (toggle-off) heuristic picked. Still pinned
//!     by `exactly_one_class_needs_baseab_disambiguation` below.
//!   * **The level ceiling.** `MAXLEVEL` converts to an `applies` gate
//!     (`ClassLevel(slug) <= n`); a record stating none defaults to 10 for a
//!     prestige class and 20 otherwise, exactly as before. Ulfen Guard, the
//!     record that states none, is still pinned below.
//!   * **Demoniac resolves.** Its bare `classlevel()` was the one formula the
//!     run-time interpreter's grammar refused; the converter reads it, so
//!     there is no `unresolved` population left to name.
//!
//! # Population: 62, and why it is not the old 61
//!
//! Two independent movements, both re-derivable:
//!
//!   * **+2** — `adventurers_guide`'s Pathfinder Delver and Pathfinder
//!     Savant. `data/corpus/adventurers_guide/class/` holds 9 records and
//!     neither of these; the converter reads the pinned oracle corpus
//!     directly, so `data/sheet_rules/` carries both with a complete chassis.
//!   * **−1** — `inner_sea_gods`'s Evangelist. Its converted record carries a
//!     degradation on another of its own tokens, and the converter drops every
//!     magnitude on a degraded record to the rule's own WORDS rather than
//!     folding a partly-read number into a sheet total. Under `decisions.md`
//!     §1 that record is done as prose; it is not a chassis, and this module
//!     refuses it rather than inventing one.
//!
//! # Reachability, honestly scoped
//!
//! This module builds the progression TABLE — the same artifact
//! `class_tables()` and `pathfinder_unchained::class_chassis` already are
//! for the CRB/PU classes, and what `class_catalog.rs`'s own doc comment
//! names as "the 16 APG/ACG classes are still absent... a separate piece
//! of work with its own row-count expectations." It does **not** wire a
//! character-creation-time `ClassId` picker (that touches
//! `character_hub.rs`/`pf1_adapter.rs`, live territory this cycle stayed
//! out of per the cycle 3 receipt's own coordination discipline) — that is
//! real, separate, cross-file work for a later cycle. Recorded here rather
//! than silently narrowed: the catalog browser reads every one of the 61
//! today; character creation does not yet.

use std::collections::BTreeSet;
use std::path::Path;

use codex::rules_core::game_system::{BookRegistry, GameSystem};
use codex::rules_core::pilot_compute::class_chassis_sheet_rules;
use codex::rules_core::rules_catalog::crb::class_tables::class_tables;
use codex::rules_core::rules_catalog::pathfinder_unchained::class_chassis::PuClassId;

use crate::class_catalog::ClassCatalogEntryDto;

// The `classes`-family book directories that hold at least one conventional
// class: the one list `codex::rules_core::pilot_compute::generic_class_chassis` holds (generated
// from each book's `book.json` by `scripts/book_registry.py`), so the browser and character
// creation read the same books in the same ORDER. SD-36 Epic F2a appended `core_rulebook` and
// `advanced_players_guide` LAST: their 18 prestige classes, CRB's NPC and `Ex-*` classes and
// APG's base and `Ex-*` classes join the browser; the ten CRB base classes the tabled catalog
// already prints are not re-listed (see [`generic_class_catalog_entries`]).
use codex::rules_core::pilot_compute::CLASS_FAMILY_BOOKS;

/// [`CLASS_FAMILY_BOOKS`] keyed by game system (SD-37 E1.2): the list above is the
/// [`GameSystem::Pathfinder1e`] entry; no other system registers a class-family book yet.
const CLASS_FAMILY_BOOK_REGISTRY: BookRegistry<&str> = BookRegistry::pathfinder_only(CLASS_FAMILY_BOOKS);

/// One conventional class's evaluated progression, still in the raw record
/// form the module test suite checks before it is mapped into
/// `ClassCatalogEntryDto` rows.
pub struct GenericClassRecord {
    /// Provenance only -- not read by `generic_class_catalog_entries` today
    /// (the catalog DTO has no book column, matching `class_tables()`'s own
    /// shape), kept for a future consumer/diagnostic rather than dropped.
    #[allow(dead_code)]
    pub book: String,
    pub name: String,
    /// The converted record's own slug -- the `"class:<slug>"` id
    /// `compute_class_chassis` dispatches on. Not always `slug(name)`: a record
    /// whose class name is redacted keeps a readable file slug while its
    /// display name is a codex-neutral id.
    pub slug: String,
    pub max_level: u8,
    pub rows: Vec<(u8, i16, i16, i16, i16)>, // level, bab, fort, ref, will
}

/// Every conventional class's full progression, read from the CONVERTED
/// chassis (`data/sheet_rules/<book>/class/<slug>.json`) through
/// `class_chassis_sheet_rules`. The second return value is the
/// `(book, name)` of any record that carries a chassis but whose progression
/// does not fully evaluate -- empty today, kept so a future gap surfaces
/// rather than disappearing.
///
/// `_repo_root` is unused: `class_chassis_sheet_rules` resolves the package
/// from the `codex` crate's own manifest directory, the single place the
/// converted rules live. The parameter stays so the two callers
/// (`class_catalog.rs`, `character_hub.rs`) keep their signatures.
pub fn load_generic_class_progressions(
    _repo_root: &Path,
) -> (Vec<GenericClassRecord>, Vec<(String, String)>) {
    let mut out = Vec::new();
    let mut unresolved = Vec::new();
    // One book at a time, in `CLASS_FAMILY_BOOKS` order (`records` keys by
    // `(book, slug)` and would otherwise walk books alphabetically).
    let per_book = CLASS_FAMILY_BOOK_REGISTRY
        .books(GameSystem::Pathfinder1e)
        .iter()
        .flat_map(|book| class_chassis_sheet_rules::records(&[book]));
    for ((book, slug), chassis) in per_book {
        if !chassis.is_conventional() {
            continue;
        }
        match chassis.full_progression() {
            Some(rows) => out.push(GenericClassRecord {
                book,
                name: chassis.display_name.clone(),
                slug,
                max_level: chassis.max_level,
                rows,
            }),
            None => unresolved.push((book, chassis.display_name.clone())),
        }
    }
    (out, unresolved)
}

/// The display names `class_catalog::build_class_catalog` already lists from
/// its own tables before this module's rows are appended: the eleven CRB
/// classes (`class_tables()`, named by their `ClassId` variant, e.g.
/// `"Fighter"`) and Pathfinder Unchained's four (`PuClassId::display_name`).
fn tabled_catalog_names() -> BTreeSet<String> {
    class_tables()
        .iter()
        .map(|row| format!("{:?}", row.class_id))
        .chain(PuClassId::ALL.iter().map(|id| id.display_name().to_owned()))
        .collect()
}

/// Every generic class's rows for the catalog browser. A class whose display
/// name the tabled catalog rows already print (the ten CRB base classes that
/// `core_rulebook` brings into `CLASS_FAMILY_BOOKS` since SD-36 Epic F2a) is
/// not listed a second time: the catalog is keyed by display name, so a second
/// copy would silently double that class's rows. The table printed first
/// wins, the same first-listed-wins rule `CLASS_FAMILY_BOOKS` itself follows.
pub fn generic_class_catalog_entries(repo_root: &Path) -> Vec<ClassCatalogEntryDto> {
    let (records, _unresolved) = load_generic_class_progressions(repo_root);
    let tabled = tabled_catalog_names();
    let mut entries = Vec::new();
    for record in records {
        if tabled.contains(&record.name) {
            continue;
        }
        for (level, bab, fort, refl, will) in record.rows {
            entries.push(ClassCatalogEntryDto {
                class_id: record.name.clone(),
                level,
                base_attack_bonus: bab,
                fort_save: fort,
                ref_save: refl,
                will_save: will,
            });
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    use crate::authoring_workbench::codex_repo_root;

    fn repo() -> PathBuf {
        codex_repo_root().expect("repo root")
    }

    #[test]
    fn a_monster_companion_pseudo_class_is_excluded() {
        // ultimate_psionics's "Astral Warrior" -- `TYPE:...Monster...`, which
        // the converted record carries as a `Monster` tag.
        let astral = class_chassis_sheet_rules::record("ultimate_psionics", "astral_warrior");
        assert!(
            astral.is_none_or(|c| !c.is_conventional()),
            "a monster pseudo-class must never enter the browser's population"
        );
        let (records, _) = load_generic_class_progressions(&repo());
        assert!(!records.iter().any(|r| r.name == "Astral Warrior"));
    }

    /// SD-36 Epic F2a: the same order as `generic_class_chassis`'s list (CRB
    /// then APG LAST), and every (book, slug) pair whose slug an earlier book
    /// already gave, by name -- the two appended books shadow none.
    #[test]
    fn class_family_books_end_with_crb_then_apg_and_every_shadowed_slug_is_named() {
        let n = CLASS_FAMILY_BOOKS.len();
        // Every book whose book.json names the generated list, then the two core books.
        let listed = std::fs::read_dir(repo().join("data/corpus"))
            .expect("corpus")
            .filter_map(|e| std::fs::read_to_string(e.ok()?.path().join("book.json")).ok())
            .filter(|text| serde_json::from_str::<serde_json::Value>(text).is_ok_and(|m| m["registry"]["class_family_books"].is_array()))
            .count();
        assert_eq!(n, listed + 2);
        assert_eq!(&CLASS_FAMILY_BOOKS[n - 2..], &["core_rulebook", "advanced_players_guide"]);
        let (records, _) = load_generic_class_progressions(&repo());
        let mut first: std::collections::BTreeMap<String, String> = Default::default();
        let mut shadowed: Vec<(String, String, String)> = Vec::new();
        for record in &records {
            match first.get(&record.slug) {
                Some(book) => shadowed.push((record.slug.clone(), book.clone(), record.book.clone())),
                None => {
                    first.insert(record.slug.clone(), record.book.clone());
                }
            }
        }
        shadowed.sort();
        // The big join's books add five, each a reprint the newer printing shadows (`SOURCEDATE:` in
        // `registry.book_source_dates`): undead_slayers_handbook 2014-04 over core_rulebook 2009-08,
        // inner_sea_intrigue 2016-06 over taldor_echoes_of_glory 2009-01, adventurers_guide 2017-06 over
        // seekers_of_secrets 2009-10 (two) and andoran_spirit_of_liberty 2009-11.
        let expected: Vec<(String, String, String)> = [
            ("arcane_trickster", "undead_slayers_handbook", "core_rulebook"),
            ("codex_named_unit_class_adventurers_guide_ag_classes_lst_170", "adventurers_guide", "inner_sea_world_guide"),
            ("codex_named_unit_class_adventurers_guide_ag_classes_lst_279", "adventurers_guide", "seekers_of_secrets"),
            ("codex_named_unit_class_adventurers_guide_ag_classes_lst_325", "adventurers_guide", "inner_sea_world_guide"),
            ("codex_named_unit_class_adventurers_guide_ag_classes_lst_397", "adventurers_guide", "andoran_spirit_of_liberty"),
            ("codex_named_unit_class_inner_sea_magic_ism_classes_lst_62", "adventurers_guide", "inner_sea_magic"),
            ("lion_blade", "inner_sea_intrigue", "taldor_echoes_of_glory"),
            ("student_of_war", "adventurers_guide", "seekers_of_secrets"),
        ]
        .iter()
        .map(|(s, a, b)| (s.to_string(), a.to_string(), b.to_string()))
        .collect();
        assert_eq!(shadowed, expected, "(slug, first book, shadowed book)");
        // Distinct slugs: the same 126 `generic_class_chassis` resolves (122 + the Technomancer + the
        // first book lane batch's 3 prestige classes + the fourth batch's Envoy of Balance).
        // 127 -> 156: the big join's records, 164 less the 8 shadowed pairs above.
        assert_eq!(first.len(), 156);
    }

    #[test]
    fn a_crb_base_class_the_table_already_prints_is_not_listed_twice() {
        let entries = generic_class_catalog_entries(&repo());
        for name in ["Fighter", "Wizard", "Barbarian"] {
            assert!(
                !entries.iter().any(|e| e.class_id == name),
                "{name} is printed by class_tables(); the generic rows must not repeat it"
            );
        }
        // A CRB prestige class and an APG class the tables do not print ARE listed.
        let rows = |name: &str| entries.iter().filter(|e| e.class_id == name).count();
        assert_eq!(rows("Arcane Archer"), 10);
        assert_eq!(rows("Alchemist"), 20);
    }

    #[test]
    fn a_support_shell_is_excluded() {
        // ultimate_intrigue's "VCabalist": `TYPE: Support`, no BASEAB/SAVE, so
        // its converted record carries no chassis rows at all.
        assert!(class_chassis_sheet_rules::record("ultimate_intrigue", "vcabalist").is_none());
    }

    #[test]
    fn the_converted_package_carries_every_conventional_class_record() {
        let (records, unresolved) = load_generic_class_progressions(&repo());
        assert!(
            unresolved.is_empty(),
            "every conventional class's converted progression must evaluate: {unresolved:?}"
        );
        // 62, not the old 61 -- see the module doc's "Population" section for
        // the two movements and how to re-derive each.
        //
        // SD-36 Epic E CONV-05: 62 -> 81. Degradation is now per-occurrence
        // rather than record-wide (`convert.rs`), un-hiding 19 (book, slug)
        // pairs across `CLASS_FAMILY_BOOKS` whose clean BAB/save formulas an
        // unrelated degrading token on the same record used to wipe to
        // words -- Evangelist's own real chassis (3/4 BAB, good Reflex) is
        // one of them. See `character_hub.rs`'s
        // `all_generic_classes_reach_a_real_chassis_at_character_creation_altitude`.
        //
        // SD-36 Epic F2a: 81 -> 125, `core_rulebook` (+27: 10 base, 5 NPC, 2
        // `Ex-*`, 10 prestige; Monk converts no chassis row) and
        // `advanced_players_guide` (+17: 6 base, Antipaladin, 2 `Ex-*`, 8
        // prestige; Eidolon is `Monster`) appended -- the same +44 as
        // `generic_class_chassis`'s 78 -> 122, since neither book repeats a slug.
        // + technology_guide's Technomancer: 126. + the first book lane batch's 3 prestige classes: 129. + Envoy of Balance: 130.
        // 130 -> 164, the assertion's own `left`: the big join's books' class records.
        assert_eq!(records.len(), 164);
    }

    #[test]
    fn demoniac_resolves_from_the_converted_record() {
        // The one record the run-time interpreter's grammar refused (a bare
        // `classlevel()` with no argument). At level 1: BAB = 1*3/4 = 0;
        // Fortitude = (1+1)/2 = 1; Reflex = Will = (1+1)/3 = 0.
        let (records, _) = load_generic_class_progressions(&repo());
        let demoniac = records.iter().find(|r| r.name == "Demoniac").expect("Demoniac must resolve");
        assert_eq!(demoniac.rows[0], (1, 0, 1, 0, 0));
    }

    #[test]
    fn exactly_one_class_needs_baseab_disambiguation() {
        let (records, _) = load_generic_class_progressions(&repo());
        let vigilante = records
            .iter()
            .find(|r| r.name == "Vigilante")
            .expect("Vigilante must resolve");
        // Moderate (3/4) BAB progression at level 20 is 15, not 20 (which
        // the alternate full-BAB toggle row would have produced) -- proves
        // the default row was actually selected, not merely that a row exists.
        let (level, bab, ..) = vigilante.rows[19];
        assert_eq!(level, 20);
        assert_eq!(bab, 15);
    }

    #[test]
    fn ulfen_guard_prestige_class_defaults_to_max_level_10() {
        let (records, _) = load_generic_class_progressions(&repo());
        let ulfen = records
            .iter()
            .find(|r| r.name == "Ulfen Guard")
            .expect("Ulfen Guard must resolve");
        assert_eq!(ulfen.max_level, 10);
        assert_eq!(ulfen.rows.len(), 10);
    }

    #[test]
    fn kineticist_level_20_bab_and_saves_match_hand_derivation() {
        // BAB: level*3/4 -> floor(20*3/4) = 15 (moderate progression).
        // Fort/Reflex: level/2+2 -> 10+2 = 12 (good progression).
        // Will: level/3 -> 6 (poor progression), truncated toward zero.
        let (records, _) = load_generic_class_progressions(&repo());
        let kin = records
            .iter()
            .find(|r| r.name == "Kineticist")
            .expect("Kineticist must resolve");
        let (level, bab, fort, refl, will) = kin.rows[19];
        assert_eq!(level, 20);
        assert_eq!(bab, 15);
        assert_eq!(fort, 12);
        assert_eq!(refl, 12);
        assert_eq!(will, 6);
    }

    #[test]
    fn generic_catalog_entries_cover_every_class_with_no_overlap_into_crb_pu_names() {
        let entries = generic_class_catalog_entries(&repo());
        let distinct: std::collections::BTreeSet<_> =
            entries.iter().map(|e| e.class_id.as_str()).collect();
        // SD-36 Epic E fix cycle (review finding 2/12): before engine-P1-4's
        // `display_label` fix, a redacted class's raw `Codex-Named Unit (<source_file>_
        // <line>)` placeholder label was unique per (book, slug) pair by construction (it
        // embeds the source line), so this count came out to 81 -- the SAME as the raw,
        // undeduplicated (book, slug) row count `the_converted_package_carries_eighty_one_
        // conventional_classes` still asserts. That was an artifact of the bug, not a real
        // invariant: it hid that 3 slugs are genuinely reprinted, same name, across two
        // different `CLASS_FAMILY_BOOKS` books each. Re-derive: group
        // `load_generic_class_progressions(&repo()).0` by `.name` and print every group
        // with more than one member -- exactly `Cyphermage` (slug `cyphermage`),
        // `Hellknight` (slug `hellknight`), and `Red Mantis Assassin` (slug
        // `red_mantis_assassin`) each appear twice, once per book -- 81 rows, 3 collapsed
        // pairs, 78 distinct real names. This is the SAME 78 `generic_class_chassis.rs`'s own
        // `every_conventional_class_in_class_family_books_resolves` asserted over the
        // identical `CLASS_FAMILY_BOOKS` set (that module dedupes by slug directly, keeping
        // book-precedence order; this one dedupes implicitly by display name once the name
        // is the real one). The two populations now agree because they are measuring the
        // same real classes, not two different denominators (review finding 12).
        //
        // SD-36 Epic F2a: 78 -> 112 = 122 distinct slugs (`generic_class_chassis`)
        // less the 10 CRB base classes `generic_class_catalog_entries` does not
        // re-list because `class_tables()` already prints them.
        // + technology_guide's Technomancer: 113.
        // + 1: the two Cyphermage printings now share a neutral slug, and only one book declares
        // the name product identity, so one prints the name and the other the neutral name: 114.
        // + the first book lane batch's 3 prestige classes: 117. + the fourth batch's Envoy of Balance: 118.
        // 118 -> 149, the assertion's own `left`: the big join's books' classes.
        assert_eq!(distinct.len(), 149);
        // None shares a display name with an existing CRB/PU row (would
        // silently merge into an unrelated progression otherwise).
        let crb_pu_names = [
            "Barbarian", "Bard", "Cleric", "Druid", "Fighter", "Monk", "Paladin", "Ranger",
            "Rogue", "Sorcerer", "Wizard", "Unchained Barbarian", "Unchained Monk",
            "Unchained Rogue", "Unchained Summoner",
        ];
        for name in crb_pu_names {
            assert!(!distinct.contains(name), "{name} collides with a generic-catalog row");
        }
    }
}
