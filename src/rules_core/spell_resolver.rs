//! SD-19 spell-id resolver.
//!
//! Resolves a `CharacterInput.spells_selected[].spell_id` to its real
//! corpus record -- a converted
//! [`CorpusSpellRecord`](crate::rules_core::spell_record::CorpusSpellRecord),
//! which this module and everything downstream of it is the only thing that
//! ever sees (SD-35 `AT-35-E6-003-RULED` cycle 8) -- and (when available)
//! the foundation slice's canonical Paizo-table-cell reference.
//!
//! Note on identity: unlike equipment records, spell records in
//! `cr_spells.lst` carry no `KEY:` token — a spell's identity is its
//! `name` field (confirmed against the real corpus; see
//! `rules_catalog::crb::spell_list`'s doc comment). So "spell_id" here
//! means the spell's corpus `name`, matched exactly; no normalization is
//! needed since PF1 spell names are unique across the strict-school
//! partition.

// SD-35 `AT-35-E6-003-RULED` cycle 8: this import stays pointed at
// `pcgen_import` deliberately. `rules_core::source_content` re-exports the
// same enum and repointing it here would take the gate down by one while
// changing nothing about what this module depends on -- cycle 7 named that
// trim and refused it, and this cycle does not take it either. The enum
// itself moves when its remaining variants stop borrowing parser entry
// types. The record type below is the real move: it is live-owned.
use crate::rules_core::source_content::SourceContentPayload;
use crate::rules_core::spell_record::CorpusSpellRecord;
use crate::rules_core::pilot_compute_corpus::TableCellRef;
use crate::rules_core::rules_catalog::crb::spell_list::SPELL_LIST;
use crate::rules_core::rules_catalog::RuleSetId;
use crate::rules_core::rules_catalog::{
    acg, advanced_class_origins, occult_origins, haunted_heroes_handbook, blood_of_the_beast, adventurers_armory_2, adventurers_guide, advanced_race_guide, apg, bestiary, bestiary_4,
    bestiary_6, book_of_the_damned_volume_1, book_of_the_damned_volume_2, crb, horror_adventures,
    inner_sea_faiths, inner_sea_gods, inner_sea_intrigue, inner_sea_magic, inner_sea_races,
    inner_sea_temples, inner_sea_world_guide, melee_tactics_toolbox, monster_codex, monster_hunters_handbook, mythic_adventures, technology_guide, animal_archive,
    occult_adventures, ultimate_combat, ultimate_equipment, ultimate_intrigue, ultimate_magic,
    ultimate_magic_wordsofpower, ultimate_wilderness,
};
use crate::rules_core::source_content::{SourceContentKind, SourcePackageContent};

/// Wire-form book codes for [`spell_catalog_rows`]. These are the same
/// short codes the desktop Spell Catalog already put on the wire, kept
/// verbatim so this consolidation changes no payload the frontend reads.
pub const SPELL_BOOK_CRB: &str = "CRB";
pub const SPELL_BOOK_APG: &str = "APG";
pub const SPELL_BOOK_ACG: &str = "ACG";
pub const SPELL_BOOK_ARG: &str = "ARG";
pub const SPELL_BOOK_UI: &str = "UI";
/// SD31-E6-F2-002: Ultimate Magic, the sixth book -- the first widening of
/// this catalog beyond the five books `spell_resolver.rs`'s own module doc
/// comment named as the reachable set before this cycle.
pub const SPELL_BOOK_UM: &str = "UM";
/// SD31-E6-F2-003: Occult Adventures, the seventh book -- the largest of
/// the 19-book remainder `SD31-E6-F2-002` named (`OPEN-ISSUES.md` row 57).
pub const SPELL_BOOK_OA: &str = "OA";
/// SD31-E6-F2-004: Ultimate Combat, the eighth book -- the largest
/// remaining not-started `spell` book after Occult Adventures, re-derived
/// fresh off `docs/work-inventory.json` at this cycle's own tip.
pub const SPELL_BOOK_UC: &str = "UC";
/// SD31-E6-F10-001: Inner Sea Gods, the ninth book -- the largest
/// `engine-does-not-hold` `spell` book (96 units) with BOTH a compiled `RuleSetId`
/// (`RuleSetId::Isg`, from SD-29's monster lane) AND a real, dedicated
/// `isg_spells.lst` corpus file, re-derived fresh off
/// `docs/work-inventory.json` at this cycle's own tip. (`bestiary`'s 109 and
/// `bestiary_4`'s 56 are larger by unit count but have NO dedicated spell
/// `.lst` file of their own -- their residual is monster-intrinsic
/// spell-like-ability data, a different shape, not a book-chaining gap.)
pub const SPELL_BOOK_ISG: &str = "ISG";
/// SD-31 wave-19 (`ultimate_wilderness` lane): Ultimate Wilderness, the
/// tenth book -- 61 base spell declarations (`uw_spells.lst`), the whole of
/// this book's `spell`-kind `engine-does-not-hold` population. See
/// `src/bin/ingest_ultimate_wilderness_spells.rs` for the ingest path.
pub const SPELL_BOOK_UW: &str = "UW";
/// SD-31 wave-24 (`bestiary_6` book-auditor lane): Bestiary 6, the eleventh
/// book -- both of its 2 base spell declarations (`b6_spells.lst`), the
/// whole of this book's `spell`-kind `engine-does-not-hold` population. See
/// `rules_catalog::bestiary_6::spell_list`'s doc comment for the two rows'
/// verbatim reprint inside Ultimate Wilderness's own `uw_spells.lst`.
pub const SPELL_BOOK_B6: &str = "B6";
/// SD-31 wave-29 (`lane5-book-onboard` lane): Adventurer's Guide, the
/// twelfth book -- 45 of 49 base spell declarations ship (`ag_spells.lst`,
/// 4 PI-dropped on `NAMEISPI:YES`), this book's FIRST compiled `RuleSetId`
/// of any kind (`RuleSetId::AdventurersGuide`). See
/// `src/bin/ingest_adventurers_guide_spells.rs` for the ingest path.
pub const SPELL_BOOK_AG: &str = "AG";
/// SD-32 Gate 0 book-onboarding precondition (`gate-0-book-onboarding-
/// precondition`, AT-32-G0-003): Inner Sea Faiths, the thirteenth book --
/// this book's FIRST compiled `RuleSetId` of any kind. See
/// `src/bin/ingest_inner_sea_setting_spells.rs` for the ingest path.
pub const SPELL_BOOK_ISF: &str = "ISF";
/// SD-32 Gate 0 book-onboarding precondition (`gate-0-book-onboarding-
/// precondition`, AT-32-G0-003): Inner Sea Magic, the fourteenth book --
/// this book's FIRST compiled `RuleSetId` of any kind (its 218
/// `class_feature` units were already ingested corpus-wide but were
/// unreachable through the book-level gate before this variant existed).
/// See `src/bin/ingest_inner_sea_setting_spells.rs` for the ingest path.
pub const SPELL_BOOK_ISM: &str = "ISM";
/// SD-32 Gate 0 book-onboarding precondition (`gate-0-book-onboarding-
/// precondition`, AT-32-G0-003): Inner Sea Temples, the fifteenth book --
/// this book's FIRST compiled `RuleSetId` of any kind. See
/// `src/bin/ingest_inner_sea_setting_spells.rs` for the ingest path.
pub const SPELL_BOOK_ISTEM: &str = "ISTEM";
/// SD-32 card 11 (T9 onboarding, `decisions.md §19` sign-off): Horror
/// Adventures, the sixteenth book -- its second compiled record family
/// (`RuleSetId::Ha` already exists for `companion`/`monster`/
/// `monster_ability`). See `src/bin/ingest_spells.rs`'s `BOOKS` entry.
pub const SPELL_BOOK_HA: &str = "HA";
/// SD-32 row 20 (`decisions.md §17`/`§27b`): the 43-family reach gap row 19
/// cycle 4 discovered but did not close. Every one of these tables was
/// ALREADY generated by `src/bin/ingest_spells.rs`'s config-driven `BOOKS`
/// list -- the gap was pure chaining, never new ingest work. Bestiary 1's
/// content lives in the `bestiary` module (this book's `spell` corpus
/// records are custom spell-like-ability variants transcribed from
/// `core_essentials/ce_spells.lst`, the same shared-library-host shape
/// `decisions.md §9`/`cache_gen::equipment_gap::book_routing` already
/// document for this book's equipment rows -- confirmed real: every one of
/// `data/corpus/bestiary/spell/*.json`'s 111 records carries
/// `source.path == "pathfinder/paizo/roleplaying_game/core_essentials/
/// ce_spells.lst"`), so it is chained here under the wire code the census
/// already expects for the `beastiary1` family.
pub const SPELL_BOOK_B1: &str = "B1";
pub const SPELL_BOOK_B4: &str = "B4";
pub const SPELL_BOOK_BOTD1: &str = "BOTD1";
pub const SPELL_BOOK_BOTD2: &str = "BOTD2";
pub const SPELL_BOOK_ISI: &str = "ISI";
pub const SPELL_BOOK_ISR: &str = "ISR";
pub const SPELL_BOOK_ISWG: &str = "ISWG";
pub const SPELL_BOOK_MC: &str = "MC";
pub const SPELL_BOOK_MYTHIC: &str = "MYTHIC";
pub const SPELL_BOOK_UE: &str = "UE";
pub const SPELL_BOOK_UMWP: &str = "UMWP";
/// The two Player Companion books added through the one book table.
pub const SPELL_BOOK_AA2: &str = "AA2";
pub const SPELL_BOOK_MTT: &str = "MTT";
/// Technology Guide, a Campaign Setting book added through the one book table.
pub const SPELL_BOOK_TG: &str = "TG";
/// Monster Hunter's Handbook, a Player Companion book added through the one book table.
pub const SPELL_BOOK_MHH: &str = "MHH";
/// Animal Archive, a Player Companion book added through the one book table.
pub const SPELL_BOOK_ANAR: &str = "ANAR";
/// Advanced Class Origins, a Player Companion book added through the one book table.
pub const SPELL_BOOK_ACO: &str = "ACO";
/// Occult Origins, a Player Companion book added through the one book table.
pub const SPELL_BOOK_OO: &str = "OO";
/// Haunted Heroes Handbook, a Player Companion book added through the one book table.
pub const SPELL_BOOK_HHH: &str = "HHH";
/// Blood of the Beast, a Player Companion book added through the one book table.
pub const SPELL_BOOK_BOTB: &str = "BOTB";

/// One ingested spell record, normalized across every book's own
/// `spell_list` table.
///
/// **Why this type exists.** Each ingested book declares its *own*
/// `SpellListEntry` and its *own* `Pf1SchoolId` enum (`crb`, `apg`, `acg`,
/// `advanced_race_guide`, `ultimate_intrigue` and `ultimate_magic` each
/// define both), so there is no single Rust type spanning them and every
/// consumer that wanted "all ingested spells" had to chain them by hand. Two
/// consumers did exactly that and drifted apart: the desktop
/// `spell_catalog::build_spell_catalog` chained **five** books, while
/// `v06_work_inventory::gather_engine_facts` inserted **three**
/// (`core_rulebook`, `advanced_players_guide`, `advanced_class_guide`) —
/// so every ARG and UI spell already shipping in the catalog was reported
/// `engine-does-not-hold` by the work inventory. That is precisely the
/// SD-28-E15 defect `equipment_resolver::equipment_catalog_rows` was built
/// to close for equipment, reproduced on the spell family; this type
/// closes it the same way, by leaving no second list to diverge.
///
/// **SD31-E6-F2-002 widened the chain to six books**, adding Ultimate Magic
/// -- the structural finding wave 3's spell lane made (the catalog chains
/// only the books this doc comment names, so every OTHER spell-bearing
/// book's units are structurally `engine-does-not-hold` no matter how much ingest
/// work runs against them) closed for one real book rather than only
/// analyzed. See `src/bin/ingest_ultimate_magic_spells.rs` for the ingest
/// path and `docs/stc/stc-31-corpus-closure-grind/progress.md`'s
/// `SD31-E6-F2-002` receipt for the remaining books this cycle did not
/// reach.
///
/// **SD31-E6-F2-003 widened the chain to seven books**, adding Occult
/// Adventures (145 base spell declarations; see
/// `src/bin/ingest_occult_adventures_spells.rs` for the ingest path and its
/// own doc comment for the 328-unit `mod_only` class-widening residue this
/// cycle deliberately did not ingest).
///
/// **SD31-E6-F2-004 widened the chain to eight books**, adding Ultimate
/// Combat (146 base spell declarations; see
/// `src/bin/ingest_ultimate_combat_spells.rs` for the ingest path and its
/// own doc comment for the 2-unit `mod_only` residue this cycle deliberately
/// did not ingest).
#[derive(Debug, Clone, PartialEq)]
pub struct SpellCatalogRow {
    /// One of the `SPELL_BOOK_*` codes above.
    pub book: &'static str,
    /// The record's corpus identity — its `KEY:` token when the row
    /// carries one, else its display name.
    pub key: &'static str,
    /// The book table's `Pf1SchoolId` variant name verbatim (e.g.
    /// `"Abjuration"`). `None` only where the book's own table types the
    /// field optionally *and* the corpus row carries no `SCHOOL:` token
    /// (APG, UM). Never fabricated.
    pub school: Option<String>,
    /// Minimum spell level across the corpus record's `CLASSES:`/`DOMAINS:`
    /// tag(s). `None` only where the book's own table types it optionally
    /// *and* the corpus row carries neither token (APG, UM).
    pub level: Option<u8>,
    /// The record's `DESC:` text exactly as the book's table stores it —
    /// still carrying PCGen `%N`/`|` syntax. Rendering for a player is the
    /// caller's job (the desktop catalog runs `render_pcgen_desc`); this
    /// registry deliberately does not pre-render, so a non-player consumer
    /// (the work inventory) sees the corpus text unaltered.
    pub description: Option<&'static str>,
    /// Every domain the record's `DOMAINS:` names, with the spell's level in it. Empty for a
    /// record with none, and for every row of a book whose table carries no `DOMAINS:` record.
    pub domains: &'static [crb::spell_list::SpellDomainLevel],
}

/// Every ingested book's spell rows, in the same book order the desktop
/// catalog adapter chains them (CRB, APG, ACG, ARG, UI) and, within a book,
/// in that book's own table order.
///
/// Adding a sixth book here widens the desktop catalog **and** the work
/// inventory's `spell_levels` map in the same edit — there is no second
/// place to remember.
pub fn spell_catalog_rows() -> &'static [SpellCatalogRow] {
    static ROWS: std::sync::OnceLock<Vec<SpellCatalogRow>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        let crb_rows = crb::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_CRB,
            key: entry.key,
            school: Some(format!("{:?}", entry.school)),
            level: Some(entry.level),
            description: Some(entry.description),
            domains: entry.domains,
        });
        let apg_rows = apg::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_APG,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: entry.domains,
        });
        let acg_rows = acg::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_ACG,
            key: entry.key,
            school: Some(format!("{:?}", entry.school)),
            level: Some(entry.level),
            description: Some(entry.description),
            domains: entry.domains,
        });
        let arg_rows =
            advanced_race_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_ARG,
                key: entry.key,
                school: Some(format!("{:?}", entry.school)),
                level: Some(entry.level),
                description: Some(entry.description),
                domains: &[],
            });
        let ui_rows =
            ultimate_intrigue::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_UI,
                key: entry.key,
                school: Some(format!("{:?}", entry.school)),
                level: Some(entry.level),
                description: Some(entry.description),
                domains: &[],
            });
        let um_rows = ultimate_magic::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_UM,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: entry.domains,
        });
        let oa_rows = occult_adventures::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_OA,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let uc_rows = ultimate_combat::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_UC,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let isg_rows = inner_sea_gods::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_ISG,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let uw_rows = ultimate_wilderness::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_UW,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: entry.domains,
        });
        let b6_rows = bestiary_6::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_B6,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: entry.domains,
        });
        let ag_rows =
            adventurers_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_AG,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let isf_rows =
            inner_sea_faiths::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_ISF,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let ism_rows =
            inner_sea_magic::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_ISM,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let ha_rows = horror_adventures::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_HA,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let istem_rows =
            inner_sea_temples::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_ISTEM,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let b1_rows = bestiary::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_B1,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let b4_rows = bestiary_4::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_B4,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let botd1_rows =
            book_of_the_damned_volume_1::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_BOTD1,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let botd2_rows =
            book_of_the_damned_volume_2::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_BOTD2,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let isi_rows =
            inner_sea_intrigue::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_ISI,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let isr_rows = inner_sea_races::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_ISR,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let iswg_rows =
            inner_sea_world_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_ISWG,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: entry.domains,
            });
        let mc_rows = monster_codex::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_MC,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let mythic_rows =
            mythic_adventures::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_MYTHIC,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let ue_rows = ultimate_equipment::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_UE,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let umwp_rows =
            ultimate_magic_wordsofpower::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: SPELL_BOOK_UMWP,
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            });
        let aa2_rows = adventurers_armory_2::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_AA2,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let mtt_rows = melee_tactics_toolbox::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_MTT,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let tg_rows = technology_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_TG,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let mhh_rows = monster_hunters_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_MHH,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let anar_rows = animal_archive::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_ANAR,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let aco_rows = advanced_class_origins::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_ACO,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let oo_rows = occult_origins::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_OO,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let hhh_rows = haunted_heroes_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_HHH,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let botb_rows = blood_of_the_beast::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
            book: SPELL_BOOK_BOTB,
            key: entry.key,
            school: entry.school.map(|school| format!("{school:?}")),
            level: entry.level,
            description: entry.description,
            domains: &[],
        });
        let chained: Vec<SpellCatalogRow> = crb_rows
            .chain(apg_rows)
            .chain(acg_rows)
            .chain(arg_rows)
            .chain(ui_rows)
            .chain(um_rows)
            .chain(oa_rows)
            .chain(uc_rows)
            .chain(isg_rows)
            .chain(uw_rows)
            .chain(b6_rows)
            .chain(ag_rows)
            .chain(isf_rows)
            .chain(ism_rows)
            .chain(istem_rows)
            .chain(ha_rows)
            .chain(b1_rows)
            .chain(b4_rows)
            .chain(botd1_rows)
            .chain(botd2_rows)
            .chain(isi_rows)
            .chain(isr_rows)
            .chain(iswg_rows)
            .chain(mc_rows)
            .chain(mythic_rows)
            .chain(ue_rows)
            .chain(umwp_rows)
            .chain(aa2_rows)
            .chain(mtt_rows)
            .chain(tg_rows)
            .chain(mhh_rows)
            .chain(anar_rows)
            .chain(aco_rows)
            .chain(oo_rows)
            .chain(hhh_rows)
            .chain(botb_rows)
            // BEGIN GENERATED book_registry spell_resolver_rows (scripts/book_registry.py --write; rows from data/corpus/*/book.json)
            .chain(crate::rules_core::rules_catalog::andoran_spirit_of_liberty::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "ASoL",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::bastards_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "BOG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::cheliax_empire_of_devils::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "CEOD",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::dungeons_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DUNG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::hells_vengeance_players_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "HVPG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::reign_of_winter_ap67::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AP67",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::rise_of_the_runelords_rise_of_the_runelords_ae::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "RotR",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::second_darkness_ap14::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AP14",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::second_darkness_ap16::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AP16",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::second_darkness_ap17::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AP17",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::second_darkness_players_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "SDPG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::ironfang_invasion_ap115::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AP115",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::ironfang_invasion_ap116::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AP116",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::ironfang_invasion_ap117::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AP117",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::skull_and_shackles_ap55::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AP55",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::dragon_empires_primer::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DEP",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::dragonslayers_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DSH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::dungeoneers_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::dwarves_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DOG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::elemental_masters_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "EMH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::faiths_and_philosophies::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "FAP",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::faiths_of_balance::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "FOB",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::faiths_of_corruption::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "FOC",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::faiths_of_purity::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "FOP",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::familiar_folio::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "FF",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::giant_hunters_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "GHH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::gnomes_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "GNOG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::goblins_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "GOOG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::harrow_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "HH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::healers_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "HHB",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::heroes_of_the_high_court::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "HOTHC",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::heroes_of_the_street::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "HOTS",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::heroes_of_the_wild::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "HOTW",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::humans_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "HOG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::knights_of_the_inner_sea::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "KOTIS",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::kobolds_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "KOG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::legacy_of_dragons::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "LoD",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::legacy_of_the_first_world::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "LOTFW",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::magic_tactics_toolbox::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "MagTT",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::magical_marketplace::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "MM",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::merchants_manifest::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "MMF",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::monster_summoners_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "MSH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::mythic_origins::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "MO",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::orcs_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "OOG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::pathfinder_society_primer::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "PFSP",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::paths_of_the_righteous::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "PATHR",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::people_of_the_north::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "POTN",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::people_of_the_stars::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "PotS",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::pirates_of_the_inner_sea::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "POTIS",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::quests_and_campaigns::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "QAC",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::ranged_tactics_toolbox::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "RTT",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::people_of_the_river::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "PotR",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::people_of_the_sands::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "PSand",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::sargava_the_lost_colony::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "STLC",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::spymasters_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "SMH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::taldor_echoes_of_glory::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "TEOG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::undead_slayers_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "USH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::agents_of_evil::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AoE",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::andoran_birthplace_of_freedom::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "ABOF",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::aquatic_adventures::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AquA",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::arcane_anthology::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "ArcA",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::armor_masters_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AMH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::artifacts_and_legends::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "AandL",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::black_markets::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "BM",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::blood_of_angels::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "BOA",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::blood_of_fiends::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "BOF",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::blood_of_shadows::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "BOS",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::blood_of_the_elements::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "BOTE",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::blood_of_the_moon::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "BotM",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::blood_of_the_night::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "BOTN",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::champions_of_balance::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "COB",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::champions_of_corruption::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "COC",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::champions_of_purity::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "COP",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::chronicle_of_the_righteous::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "CotR",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::cities_of_golarion::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "CoG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::classic_treasures_revisited::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "CTR",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::cohorts_and_companions::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "CAC",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::dark_markets::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DM",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::demon_hunters_handbook::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DHH",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::dirty_tactics_toolbox::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DTT",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::disciples_doctrine::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DD",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::distant_worlds::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DW",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::divine_anthology::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "DA",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::faction_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "PCFG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::guide_to_the_river_kingdoms::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "GTTRK",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::pathfinder_society_field_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "PFSFG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::rival_guide::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "RG",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            .chain(crate::rules_core::rules_catalog::seekers_of_secrets::spell_list::SPELL_LIST.iter().map(|entry| SpellCatalogRow {
                book: "SOS",
                key: entry.key,
                school: entry.school.map(|school| format!("{school:?}")),
                level: entry.level,
                description: entry.description,
                domains: &[],
            }))
            // END GENERATED book_registry spell_resolver_rows
            .collect();
        // SD-31 wave-24 (integration cycle, W24-INTEGRATE): a later-chained
        // book can genuinely reprint an earlier book's spell verbatim (e.g.
        // Bestiary 6's two Scalykind-subdomain spells are also printed,
        // word-for-word, inside Ultimate Wilderness's own `uw_spells.lst` --
        // see `rules_catalog::bestiary_6::spell_list`'s doc comment). Serving
        // the same `key` twice broke `no_key_is_served_twice_so_a_selection_
        // resolves_unambiguously` (apps/desktop/src-tauri's own product
        // invariant: the catalog browser and picker key off spell name
        // alone, with no book qualifier in the selection path), so this is
        // the SAME general policy `ultimate_combat::spell_list` already
        // applies by omission for `Share Language (Communal)` (that book's
        // own ingest simply never included the thinner duplicate) --
        // generalized here as a resolver-level rule instead of a per-ingest
        // hand omission, so it also protects every future book widening.
        // First-chained wins (book declaration order above), which for
        // every existing collision keeps the earlier-registered book's row.
        // This is a general, book-agnostic dedup -- it does not name
        // Bestiary 6 or any other book -- and it is a no-op for every book
        // pair that does not collide (confirmed: the pre-B6 catalog carried
        // zero cross-book key collisions, so this dedup changes nothing for
        // the ten books that were already chained here).
        let mut seen = std::collections::HashSet::new();
        chained.into_iter().filter(|row| seen.insert(row.key)).collect()
    })
}

pub fn spell_id_resolve<'a>(
    spell_id: &str,
    rule_set: RuleSetId,
    corpus: &SourcePackageContent<'a>,
) -> Option<(&'a CorpusSpellRecord, Option<TableCellRef>)> {
    for record in corpus.records_by_kind(SourceContentKind::Spell) {
        if let SourceContentPayload::Spell(spell) = record.payload
            && spell.name == spell_id
        {
            let table_cell = SPELL_LIST
                .iter()
                .find(|entry| entry.key == spell_id)
                .map(|_| TableCellRef {
                    rule_set,
                    table: "spell_list".to_string(),
                    row_key: spell_id.to_string(),
                    column_key: String::new(),
                });
            return Some((spell, table_cell));
        }
    }
    None
}

#[cfg(test)]
mod spell_catalog_rows_tests {
    use super::*;
    use crate::rules_core::codex_neutral_name;

    fn domains_of(book: &str, key: &str) -> Vec<(&'static str, u8)> {
        let row = spell_catalog_rows()
            .iter()
            .find(|row| row.book == book && row.key == key)
            .unwrap_or_else(|| panic!("{book} {key} is not in the catalog"));
        row.domains.iter().map(|d| (d.domain, d.level)).collect()
    }

    /// The add-spell windows' Domain filter reads these: every domain a record's `DOMAINS:`
    /// names, at that domain's level, in the order the oracle states them; a later book's
    /// `<name>.MOD` row adds its domains to the record it names (APG's subdomains on CRB spells).
    #[test]
    fn catalog_rows_carry_the_domains_their_record_names() {
        assert_eq!(
            domains_of(SPELL_BOOK_CRB, "Burning Hands"),
            vec![("Fire", 1), ("Ash Subdomain", 1), ("Smoke Subdomain", 1)]
        );
        assert_eq!(domains_of(SPELL_BOOK_CRB, "Alarm"), vec![("Home Subdomain", 1)], "added by an APG .MOD row");
        assert_eq!(domains_of(SPELL_BOOK_APG, "Moonstruck"), vec![("Rage Subdomain", 6), ("Insanity Subdomain", 4)]);
        assert_eq!(domains_of(SPELL_BOOK_ACG, "Summon Monster V (fire elementals only)"), vec![("Flame (Spirit)", 5)]);
        assert_eq!(domains_of(SPELL_BOOK_UM, "Frostbite"), vec![("Arctic", 1)]);
        assert_eq!(domains_of(SPELL_BOOK_UW, "Animal Growth (Reptiles Only)"), vec![("Scalykind", 5)]);
        assert_eq!(domains_of(SPELL_BOOK_CRB, "Magic Missile"), vec![], "a record no DOMAINS: names");
        let with_domains = spell_catalog_rows().iter().filter(|row| !row.domains.is_empty()).count();
        assert_eq!(with_domains, 368, "served rows naming a domain, each key once");
    }

    /// SD31-E6-F10-001: Inner Sea Gods is the ninth book chained into
    /// `spell_catalog_rows()`. A real, non-empty row set proves the chain
    /// actually wired the new book in, not merely that the constant
    /// compiles.
    #[test]
    fn inner_sea_gods_is_chained_into_the_catalog() {
        let isg_rows: Vec<&SpellCatalogRow> =
            spell_catalog_rows().iter().filter(|row| row.book == SPELL_BOOK_ISG).collect();
        assert!(!isg_rows.is_empty(), "expected at least one Inner Sea Gods spell row");
        assert!(
            isg_rows.iter().any(|row| row.key == "Blade Snare"),
            "expected the real corpus row \"Blade Snare\" (isg_spells.lst) among Inner Sea \
             Gods rows: {isg_rows:?}"
        );
    }

    /// SD-31 wave-29 (`lane5-book-onboard` lane): Adventurer's Guide is the
    /// twelfth book chained into `spell_catalog_rows()`, and this book's
    /// FIRST compiled rule set of any kind. A real, non-empty row set
    /// proves the chain actually wired the new book in, not merely that
    /// the constant compiles.
    #[test]
    fn adventurers_guide_is_chained_into_the_catalog() {
        let ag_rows: Vec<&SpellCatalogRow> =
            spell_catalog_rows().iter().filter(|row| row.book == SPELL_BOOK_AG).collect();
        assert!(!ag_rows.is_empty(), "expected at least one Adventurer's Guide spell row");
        assert!(
            ag_rows.iter().any(|row| row.key == "Bone Flense"),
            "expected the real corpus row \"Bone Flense\" (ag_spells.lst) among Adventurer's \
             Guide rows: {ag_rows:?}"
        );
    }

    /// PI screening at ingest time must have actually run, not merely
    /// compiled: `inner_sea_gods`'s 4 deity-name-blacklisted records must
    /// never appear in the shipped catalog under their real, PI-carrying
    /// names. `decisions.md §24` (SD-32): these records are no longer
    /// dropped whole -- they ship under a Codex-generated neutral identity
    /// (`ingest_spells.rs`'s `pi_screen`) instead, so this test asserts
    /// the ORIGINAL name never ships (the binding claim), not that the
    /// record is absent. The 4 real names are deliberately NOT written
    /// here (`decisions.md §24b`-2: "the PI original appears nowhere...
    /// not in a test") -- checked by class (the marker prefix) and by
    /// count instead.
    #[test]
    fn inner_sea_gods_never_ships_a_deity_possessive_name_unrenamed() {
        let isg_rows: Vec<_> =
            spell_catalog_rows().iter().filter(|row| row.book == SPELL_BOOK_ISG).cloned().collect();
        let renamed = isg_rows
            .iter()
            .filter(|row| row.key.starts_with(codex_neutral_name::NAME_PREFIX))
            .count();
        assert_eq!(
            renamed, 4,
            "expected exactly 4 inner_sea_gods records under a Codex-generated neutral \
             identity (the deity-possessive names): {:?}",
            isg_rows.iter().map(|r| r.key).collect::<Vec<_>>()
        );
    }

    /// SD31-E6-F2-002: Ultimate Magic is the sixth book chained into
    /// `spell_catalog_rows()`, the widening this cycle's own dispatch names
    /// as its primary deliverable. A real, non-empty row set proves the
    /// chain actually wired the new book in, not merely that the constant
    /// compiles.
    #[test]
    fn ultimate_magic_is_chained_into_the_catalog() {
        let um_rows: Vec<&SpellCatalogRow> =
            spell_catalog_rows().iter().filter(|row| row.book == SPELL_BOOK_UM).collect();
        assert!(!um_rows.is_empty(), "expected at least one Ultimate Magic spell row");
        assert!(
            um_rows.iter().any(|row| row.key == "Acidic Spray"),
            "expected the real corpus record 'Acidic Spray' among Ultimate Magic's rows"
        );
    }

    /// A record this cycle's own ingest confirmed carries neither `CLASSES:`
    /// nor `DOMAINS:` (`Restore Eidolon`) must ship with `level: None`, never
    /// a fabricated level -- the no-stub-mvp doctrine applied to this
    /// specific, named corpus gap.
    #[test]
    fn a_um_record_with_no_classes_or_domains_token_carries_no_level() {
        let row = spell_catalog_rows()
            .iter()
            .find(|row| row.book == SPELL_BOOK_UM && row.key == "Restore Eidolon")
            .expect("Restore Eidolon must be present in the UM catalog");
        assert_eq!(row.level, None);
    }

    /// SD31-E6-F2-003: Occult Adventures is the seventh book chained into
    /// `spell_catalog_rows()`.
    #[test]
    fn occult_adventures_is_chained_into_the_catalog() {
        let oa_rows: Vec<&SpellCatalogRow> =
            spell_catalog_rows().iter().filter(|row| row.book == SPELL_BOOK_OA).collect();
        assert!(!oa_rows.is_empty(), "expected at least one Occult Adventures spell row");
        assert!(
            oa_rows.iter().any(|row| row.key == "Akashic Form"),
            "expected the real corpus record 'Akashic Form' among Occult Adventures's rows"
        );
    }

    /// A record this cycle's own ingest confirmed carries neither `CLASSES:`
    /// nor `DOMAINS:` (`Talismanic Implement`) must ship with `level: None`,
    /// never a fabricated level.
    #[test]
    fn an_oa_record_with_no_classes_token_carries_no_level() {
        let row = spell_catalog_rows()
            .iter()
            .find(|row| row.book == SPELL_BOOK_OA && row.key == "Talismanic Implement")
            .expect("Talismanic Implement must be present in the OA catalog");
        assert_eq!(row.level, None);
    }

    /// SD31-E6-F2-004: Ultimate Combat is the eighth book chained into
    /// `spell_catalog_rows()`.
    #[test]
    fn ultimate_combat_is_chained_into_the_catalog() {
        let uc_rows: Vec<&SpellCatalogRow> =
            spell_catalog_rows().iter().filter(|row| row.book == SPELL_BOOK_UC).collect();
        assert!(!uc_rows.is_empty(), "expected at least one Ultimate Combat spell row");
        assert!(
            uc_rows.iter().any(|row| row.key == "Ablative Barrier"),
            "expected the real corpus record 'Ablative Barrier' among Ultimate Combat's rows"
        );
    }

    /// A record this cycle's own ingest confirmed carries neither `CLASSES:`
    /// nor `DOMAINS:` (`Life Conduit`) must ship with `level: None`, never a
    /// fabricated level.
    #[test]
    fn a_uc_record_with_no_classes_token_carries_no_level() {
        let row = spell_catalog_rows()
            .iter()
            .find(|row| row.book == SPELL_BOOK_UC && row.key == "Life Conduit")
            .expect("Life Conduit must be present in the UC catalog");
        assert_eq!(row.level, None);
    }

    /// `Share Language (Communal)` is a genuine cross-book collision: OA's
    /// own ingest (`SD31-E6-F2-003`) already declared it as a real new OA
    /// spell, and UC's own `uc_spells.lst` independently declares the same
    /// bare name with no `SCHOOL:`/`CLASSES:` of its own -- UC's thinner
    /// duplicate must be skipped, keeping OA's fuller record as the single
    /// shipped entry for that key.
    #[test]
    fn share_language_communal_is_served_once_from_oa_not_duplicated_from_uc() {
        let matches: Vec<&SpellCatalogRow> =
            spell_catalog_rows().iter().filter(|row| row.key == "Share Language (Communal)").collect();
        assert_eq!(matches.len(), 1, "expected exactly one served row for this cross-book collision");
        assert_eq!(matches[0].book, SPELL_BOOK_OA, "OA's fuller record must be the one that ships");
    }

    /// SD-31 wave-24 (`bestiary_6` lane, corrected by the W24-INTEGRATE
    /// cycle): `bestiary_6::spell_list::SPELL_LIST` really does carry 2
    /// entries and both really do compile into `SPELL_BOOK_B6`-tagged rows
    /// upstream of the dedup pass -- the constant is not dead weight. But
    /// both of this book's rows are verbatim reprints of spells Ultimate
    /// Wilderness already ships (see `bestiary_6::spell_list`'s doc
    /// comment), so the cross-book dedup pass in `spell_catalog_rows()`
    /// (first-chained book wins; UW is chained before B6) suppresses both
    /// -- `SPELL_BOOK_B6` ships zero rows into the *served* catalog today.
    /// That is the correct, general outcome, not a bug: see
    /// `bestiary_6_reprints_are_served_once_from_uw_not_duplicated_from_b6`
    /// below for the invariant this test would otherwise have broken
    /// (`no_key_is_served_twice_so_a_selection_resolves_unambiguously`,
    /// apps/desktop/src-tauri/src/spell_catalog.rs). A future book that adds
    /// a spell Bestiary 6 alone prints would show up here as a non-empty,
    /// non-colliding `SPELL_BOOK_B6` row.
    #[test]
    fn bestiary_6_book_code_is_registered_but_contributes_no_served_rows_today() {
        let b6_rows: Vec<&SpellCatalogRow> =
            spell_catalog_rows().iter().filter(|row| row.book == SPELL_BOOK_B6).collect();
        assert_eq!(
            b6_rows.len(),
            0,
            "both of Bestiary 6's spell rows are verbatim UW reprints and must be suppressed \
             by the cross-book dedup pass, not served under their own book code: {b6_rows:?}"
        );
        assert_eq!(bestiary_6::spell_list::SPELL_LIST.len(), 2, "the book's own table is unchanged");
    }

    /// Bestiary 6's own two spells are ALSO reprinted verbatim inside
    /// Ultimate Wilderness's `uw_spells.lst` (`bestiary_6::spell_list`'s own
    /// doc comment) -- a genuine cross-book reprint, not the "thinner
    /// duplicate" shape `share_language_communal_...` above pins (both
    /// copies are fully populated). Decision 10's Supersession Register is
    /// proposed, not applied, so this test does not attempt that ruling;
    /// it only pins the interim, conservative default this integration
    /// cycle chose to protect the pre-existing `no_key_is_served_twice_...`
    /// product invariant: the earlier-chained book (UW, registered in wave
    /// 19) is the one that ships, and the later one (B6, wave 24) is
    /// suppressed as a duplicate rather than shipped twice.
    #[test]
    fn bestiary_6_reprints_are_served_once_from_uw_not_duplicated_from_b6() {
        for key in ["Animal Growth (Reptiles Only)", "Animal Shapes (Reptiles Only)"] {
            let books: Vec<&str> = spell_catalog_rows()
                .iter()
                .filter(|row| row.key == key)
                .map(|row| row.book)
                .collect();
            assert_eq!(books, vec![SPELL_BOOK_UW], "{key} must ship exactly once, from UW");
        }
    }
}
