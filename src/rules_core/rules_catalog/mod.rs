//! The package-backed rules catalog (SD-37 E4a.2, `docs/stc/stc-37-starfinder-1e/decisions.md §19`).
//!
//! Every importer of the Pathfinder rules tables reads them through this module, which mirrors
//! the module tree of `rules_tables`. A table is loaded from the data package
//! (`data/rules_tables/<table id>.json`, [`crate::rules_core::rules_data_package`]) the first
//! time it is read and is cached for the life of the process. A table that cannot be loaded
//! stops the caller with the package error: there is no fallback to a compiled copy.
//!
//! What a module here holds:
//! - **row and id types** (`FeatTableEntry`, `ClassId`, `MonsterStatBlock`, ...) and **pure
//!   functions** (formulas over their arguments), defined here. SD-37 E4a.4 moved them out of the
//!   compiled `rules_tables` module, which it removed: a type is not data.
//! - **tables**: a [`Table`] / [`Derived`] static or a function over the package's rows, named as
//!   the compiled table was, so a call site changes only its module path. No table row is
//!   compiled into this module (`rules_data_package::tests::every_file_level_table_is_a_package_table_and_no_array_is_compiled`).
//! - **lookups and views over tables** (`class_chassis_resolve`, `spell_resolve`, `feat_tables`,
//!   `monster_resolve`, ...): the compiled function's own source, reading the tables above.
//! - the compiled module's own `#[cfg(test)]` suites, which now run against the package.
//!
//! The mirror was generated from `rules_tables` by
//! `docs/stc/stc-37-starfinder-1e/artifacts/epic_4a/E4a.2_gen_catalog/gen_catalog.py` (E4a.2)
//! and completed by `artifacts/epic_4a/E4a.4_tools/inline_reexports.py` (E4a.4); both read the
//! compiled module, so neither runs any more. This module is the source now. `golden_tests`
//! holds the digest of every table, view and lookup as the compiled module last answered it.
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::explicit_auto_deref,
    clippy::needless_borrow,
    clippy::type_complexity
)]

#[cfg(test)]
mod control_tests;
#[cfg(test)]
mod golden_tests;

use std::ops::Deref;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::rules_core::rules_data_package as pkg;

/// The module name PF explanation text cites for its tables (Elowen's base attack bonus line reads
/// "Wizard level 5 base attack bonus from <name>, then the crb class table's Wizard row"). That
/// text predates the package, the PF render pins it byte for byte (decisions.md §12.1 SD-i), and
/// an importer must not name a compiled path, so a call site that formats it prints the name from
/// here. Renaming the citation is a PF re-baseline, which only the operator may rule.
pub const COMPILED_MODULE_CITATION: &str = "rules_tables";

/// Rows of table `id`, loaded once per process. A missing or malformed package file is a
/// defect of the install, reported with the file's path.
pub fn rows<T>(id: &'static str) -> &'static [T]
where
    T: Deserialize<'static> + Send + Sync + 'static,
{
    match pkg::table::<T>(id) {
        Ok(rows) => rows,
        Err(error) => panic!("rules_tables package table {id}: {error}"),
    }
}

/// [`rows`] as an owned vector, for the tables a compiled function returned by value.
pub fn rows_vec<T>(id: &'static str) -> Vec<T>
where
    T: Deserialize<'static> + Clone + Send + Sync + 'static,
{
    rows::<T>(id).to_vec()
}

/// A package table read like the compiled `&'static [T]` constant it replaces: it derefs to
/// `[T]`, iterates by reference, and loads on first use.
pub struct Table<T: 'static> {
    id: &'static str,
    cell: OnceLock<&'static [T]>,
}

impl<T: 'static> Table<T> {
    pub const fn new(id: &'static str) -> Self {
        Table {
            id,
            cell: OnceLock::new(),
        }
    }

    /// The table id (`crb/spell_list/SPELL_LIST`).
    pub const fn id(&self) -> &'static str {
        self.id
    }
}

impl<T> Deref for Table<T>
where
    T: Deserialize<'static> + Send + Sync + 'static,
{
    type Target = [T];

    fn deref(&self) -> &[T] {
        self.cell.get_or_init(|| rows::<T>(self.id))
    }
}

impl<'a, T> IntoIterator for &'a Table<T>
where
    T: Deserialize<'static> + Send + Sync + 'static,
{
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.deref().iter()
    }
}

/// A table built once from package rows (a registry that names other tables), read like a
/// `&'static [T]` constant.
pub struct Derived<T: 'static> {
    build: fn() -> Vec<T>,
    cell: OnceLock<&'static [T]>,
}

impl<T: 'static> Derived<T> {
    pub const fn new(build: fn() -> Vec<T>) -> Self {
        Derived {
            build,
            cell: OnceLock::new(),
        }
    }
}

impl<T: Send + Sync + 'static> Deref for Derived<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        self.cell
            .get_or_init(|| &*Box::leak((self.build)().into_boxed_slice()))
    }
}

impl<'a, T: Send + Sync + 'static> IntoIterator for &'a Derived<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.deref().iter()
    }
}

pub mod archetype_swap;
pub mod class_spell_levels;
pub mod companion_chassis;
pub mod equipment_gap_tables;
pub mod feat_gap_tables;
pub mod feats_all;
pub mod monster_chassis;
pub mod simple_kind_tables;
pub mod ultimate_magic_wordsofpower;
// BEGIN GENERATED book_registry catalog_module (scripts/book_registry.py --write; rows from data/corpus/*/book.json)
pub mod acg;
pub mod advanced_class_origins;
pub mod occult_origins;
pub mod haunted_heroes_handbook;
pub mod blood_of_the_beast;
pub mod advanced_race_guide;
pub mod adventurers_armory_2;
pub mod adventurers_guide;
pub mod animal_archive;
pub mod apg;
pub mod beastiary1;
pub mod bestiary;
pub mod bestiary_2;
pub mod bestiary_3;
pub mod bestiary_4;
pub mod bestiary_5;
pub mod bestiary_6;
pub mod bonus_bestiary;
pub mod book_of_the_damned_volume_1;
pub mod book_of_the_damned_volume_2;
pub mod crb;
pub mod horror_adventures;
pub mod inner_sea_bestiary;
pub mod inner_sea_combat;
pub mod inner_sea_faiths;
pub mod inner_sea_gods;
pub mod inner_sea_intrigue;
pub mod inner_sea_magic;
pub mod inner_sea_races;
pub mod inner_sea_temples;
pub mod inner_sea_world_guide;
pub mod melee_tactics_toolbox;
pub mod monster_hunters_handbook;
pub mod technology_guide;
pub mod monster_codex;
pub mod mythic_adventures;
pub mod occult_adventures;
pub mod pathfinder_unchained;
pub mod ultimate_campaign;
pub mod ultimate_combat;
pub mod ultimate_equipment;
pub mod ultimate_intrigue;
pub mod ultimate_magic;
pub mod ultimate_psionics;
pub mod ultimate_wilderness;
pub mod andoran_spirit_of_liberty;
pub mod bastards_of_golarion;
pub mod cheliax_empire_of_devils;
pub mod dungeons_of_golarion;
pub mod hells_vengeance_players_guide;
pub mod reign_of_winter_ap67;
pub mod rise_of_the_runelords_rise_of_the_runelords_ae;
pub mod second_darkness_ap14;
pub mod second_darkness_ap16;
pub mod second_darkness_ap17;
pub mod second_darkness_players_guide;
pub mod ironfang_invasion_ap115;
pub mod ironfang_invasion_ap116;
pub mod ironfang_invasion_ap117;
pub mod skull_and_shackles_ap55;
pub mod dragon_empires_primer;
pub mod dragonslayers_handbook;
pub mod dungeoneers_handbook;
pub mod dwarves_of_golarion;
pub mod elemental_masters_handbook;
pub mod faiths_and_philosophies;
pub mod faiths_of_balance;
pub mod faiths_of_corruption;
pub mod faiths_of_purity;
pub mod familiar_folio;
pub mod giant_hunters_handbook;
pub mod gnomes_of_golarion;
pub mod goblins_of_golarion;
pub mod harrow_handbook;
pub mod healers_handbook;
pub mod heroes_of_the_high_court;
pub mod heroes_of_the_street;
pub mod heroes_of_the_wild;
pub mod humans_of_golarion;
pub mod knights_of_the_inner_sea;
pub mod kobolds_of_golarion;
pub mod legacy_of_dragons;
pub mod legacy_of_the_first_world;
pub mod magic_tactics_toolbox;
pub mod magical_marketplace;
pub mod merchants_manifest;
pub mod monster_summoners_handbook;
pub mod mythic_origins;
pub mod orcs_of_golarion;
pub mod pathfinder_society_primer;
pub mod paths_of_the_righteous;
pub mod people_of_the_north;
pub mod people_of_the_stars;
pub mod pirates_of_the_inner_sea;
pub mod quests_and_campaigns;
pub mod ranged_tactics_toolbox;
pub mod people_of_the_river;
pub mod people_of_the_sands;
pub mod sargava_the_lost_colony;
pub mod spymasters_handbook;
pub mod taldor_echoes_of_glory;
pub mod undead_slayers_handbook;
pub mod agents_of_evil;
pub mod andoran_birthplace_of_freedom;
pub mod aquatic_adventures;
pub mod arcane_anthology;
pub mod armor_masters_handbook;
pub mod artifacts_and_legends;
pub mod black_markets;
pub mod blood_of_angels;
pub mod blood_of_fiends;
pub mod blood_of_shadows;
pub mod blood_of_the_elements;
pub mod blood_of_the_moon;
pub mod blood_of_the_night;
pub mod champions_of_balance;
pub mod champions_of_corruption;
pub mod champions_of_purity;
pub mod chronicle_of_the_righteous;
pub mod cities_of_golarion;
pub mod classic_treasures_revisited;
pub mod cohorts_and_companions;
pub mod dark_markets;
pub mod demon_hunters_handbook;
pub mod dirty_tactics_toolbox;
pub mod disciples_doctrine;
pub mod distant_worlds;
pub mod divine_anthology;
pub mod faction_guide;
pub mod guide_to_the_river_kingdoms;
pub mod pathfinder_society_field_guide;
pub mod rival_guide;
pub mod seekers_of_secrets;
// END GENERATED book_registry catalog_module
/// Identifies which Paizo rule book a table cell or resolved corpus
/// record belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum RuleSetId {
    // BEGIN GENERATED book_registry rule_set_variant (scripts/book_registry.py --write; rows from data/corpus/*/book.json)
    Crb,
    Apg,
    Acg,
    Bestiary1,
    Arg,
    Pu,
    Uca,
    /// Ultimate Intrigue. Epic 24 -- first record family (feats).
    Ui,
    /// Ultimate Equipment. Epic 25 -- first record family (equipment).
    Ue,
    /// Ultimate Wilderness. Epic 26 -- first record family (feats).
    Uw,
    /// Ultimate Combat. Epic 27 -- first record family (feats).
    Uc,
    /// Ultimate Magic. Epic 28 -- first record family (feats).
    Um,
    /// Ultimate Psionics. Epic 29 -- first record family (feats).
    /// Dreamscarred Press, not Paizo -- the last Ultimate book.
    Upsi,
    /// Bonus Bestiary. Epic 5 pilot -- first book to ingest the merged
    /// `monster` + `monster_ability` chassis (`corpus-work-channels.md §9.2`).
    BonusBestiary,
    /// Monster Codex. Epic 6 pilot (race-trait lane, `decisions.md §43`)
    /// and Epic 5's second monster book (`rules_catalog::monster_codex`, 2
    /// monsters + 3 monster abilities).
    ///
    /// Its `race_trait` records are still served off disk from
    /// `data/corpus/monster_codex/race_trait/` rather than from a compiled
    /// table: `decisions.md §24` rules out the formula interpreter a compiled
    /// race-trait table would need. So this book is the one place where the two
    /// halves of "the engine has compiled this book" are visibly different
    /// kinds of thing -- a compiled monster table and a disk-served race-trait
    /// family -- and `COMPILED_RULE_SETS` answers for both.
    MonsterCodex,
    /// Inner Sea Races. Epic 6 round 2 (race-trait lane, extend). Like
    /// `MonsterCodex`, its one ingested family is `race_trait`, served off disk
    /// from `data/corpus/inner_sea_races/race_trait/` rather than from a
    /// compiled table (`decisions.md §24` rules out the formula interpreter a
    /// compiled race-trait table would need). It is the largest single
    /// alternate-racial-trait contribution after ARG's.
    Isr,
    /// Horror Adventures. Epic 6 round 3 (race-trait lane, extend).
    /// Like `MonsterCodex` and `Isr`, its one ingested family is `race_trait`,
    /// served off disk from `data/corpus/horror_adventures/race_trait/` rather
    /// than from a compiled table (`decisions.md §24` rules out the formula
    /// interpreter a compiled race-trait table would need).
    ///
    /// **Only the book's main `ha_abilities_race` is ingested.** Its
    /// `support/ha_abilities_race_oa` is loaded by the pcc under
    /// `PRECAMPAIGN:1,INCLUDES=Occult Adventures`, a book this repo has not
    /// ingested, so that file's one further in-scope row is out of this rule
    /// set's scope by construction rather than by omission.
    Ha,
    /// Princes of Darkness -- Book of the Damned, Volume 1. Epic 5
    /// extend, round 2 (`rules_catalog::book_of_the_damned_volume_1`, 5
    /// monsters + 36 monster abilities). The first `campaign_setting/` book to
    /// carry the monster chassis, and one of only two remaining books in the
    /// lane whose ability rows are ALL owned by a monster row of the same book
    /// (`scripts/classify_monster_ability_rows.py`).
    Botd1,
    /// Lords of Chaos -- Book of the Damned, Volume 2. Epic 5 extend,
    /// round 2 (`rules_catalog::book_of_the_damned_volume_2`, 4 monsters + 17
    /// monster abilities). The book that found the two-`DESC:`-token row shape
    /// -- see its module doc.
    Botd2,
    /// Inner Sea World Guide. Epic 5 extend, round 3
    /// (`rules_catalog::inner_sea_world_guide`, 14 monsters + 25 LINKED monster
    /// abilities). The first book in this lane that is not orphan-free -- 5
    /// further ability rows are namespaced to an `iswg_templates` template
    /// no monster row of this book applies, and are deliberately not ingested
    /// (`OPEN_FINDINGS`) rather than shipped as records nothing can reach. Also
    /// the first whose monsters live in two races files with colliding line
    /// numbers, which is why `MonsterStatBlock` carries a `source_file`.
    Iswg,
    /// Core Essentials. Epic 6 round 4 (race-trait lane, extend). Like
    /// `MonsterCodex`, `Isr` and `Ha`, its one ingested family is `race_trait`,
    /// served off disk from `data/corpus/core_essentials/race_trait/` rather
    /// than from a compiled table (`decisions.md §24` rules out the formula
    /// interpreter a compiled race-trait table would need).
    ///
    /// **Only the two `<race>_abilities_race_subrace` files are ingested,
    /// and that is a narrower claim than the book id suggests.** PCGen uses
    /// `core_essentials/races/<race>/` as physical storage for the shared
    /// racial-trait files of races that belong to Core Rulebook and Bestiary
    /// 1, and `ingest_races` correctly attributes those to `core_rulebook` and
    /// `beastiary`. What belongs to this rule set is the content no other book
    /// declares: Aasimar's and Tiefling's heritage (subrace) traits -- 16
    /// selectable heritages plus the 48 replacement rows they grant.
    ///
    /// `races/skinwalker/` carries the same shape and is deliberately out of
    /// scope: Skinwalker is not one of the 18 races this project models, so
    /// `RaceCorpus::resolve` would return `None` for its chassis whatever the
    /// ingest wrote.
    Ce,
    /// Inner Sea Combat. Epic 7 pilot (companion lane,
    /// `rules_catalog::inner_sea_combat`, 4 companion creatures + 6 companion
    /// abilities). The first book whose ONLY ingested family is `companion`, and
    /// therefore the first proof that the companion chassis stands on its own
    /// rather than riding a book some other lane had already compiled.
    Isc,
    /// Inner Sea Intrigue. Epic 7 pilot round, extend half
    /// (`rules_catalog::inner_sea_intrigue`, 2 familiars + 9 abilities).
    ///
    /// Its 11 units are the ones the race-trait lane handed back: they were
    /// typed `race_trait` by `file_kind`'s `_abilities_race` substring until
    /// that lane's round-2 classifier fix moved them, which left them owned by
    /// no lane at all. This is the lane that owns them.
    Isi,
    /// Bestiary 5. Epic 7 round 2 (companion lane, extend;
    /// `rules_catalog::bestiary_5`, 35 companion creatures + 22 companion
    /// abilities — all 57 of the book's `companion` units). A "bestiary" with
    /// **zero** monsters — its pcc's `CAMPAIGN` line says "Only Player
    /// Options Implemented" — so this rule set exists for its companion rows
    /// and no other family.
    ///
    /// Row-19 desktop reach/catalog reds (2026-08-24): through
    /// 2026-08-23, `_bestiary_5.pcc:69`'s `support/b5_races_companion_oa`
    /// load under `PRECAMPAIGN:1,Occult Adventures` excluded `Familiar (Brain
    /// Mole)` and `Familiar (Chuspiki)` on the premise that Occult Adventures
    /// was an uningested book (the same ruling `RuleSetId::Ha` records for
    /// the same gate on `race_trait`, `decisions.md §47.2`). That premise is
    /// now false — Occult Adventures is ingested (`RuleSetId::Oa`) — and
    /// `decisions.md §27b` separately overturned this exact exclusion shape,
    /// so both rows are now transcribed.
    B5,
    /// Bestiary 6. Epic 7 round 2 (companion lane, extend;
    /// `rules_catalog::bestiary_6`, 14 companion creatures + 12 companion
    /// abilities). The second monster-less bestiary, and the book on which both
    /// of the chassis's `named` and `prerace` ownership shapes fire on all
    /// twelve ability rows at once.
    B6,
    /// Bestiary 2. Epic 7 round 2 (companion lane, extend;
    /// `rules_catalog::bestiary_2`, 15 familiars + 1 ability). The lane's first
    /// FAMILIAR book: its creature rows are `*_races_familiar`
    /// `TYPE:Companion.Familiar.Animal` rows rather than animal companions.
    ///
    /// **This rule set compiles the book's `companion` family and nothing
    /// else.** B2's 782 `monster` / `monster_ability` units belong to the
    /// monster lane (`decisions.md §46`); registering this rule set moves them
    /// from `not-started` to `engine-does-not-hold`, which states the engine's real
    /// relationship to the book more precisely and claims nothing about them.
    B2,
    /// Bestiary 3. Epic 5 extend, round 5 (monster lane;
    /// `rules_catalog::bestiary_3`, 261 monsters + 27 monster abilities). The
    /// cleanest book the lane has taken: no Product Identity row, no `.COPY=`
    /// delta, and every one of its 261 corpus monster rows ships.
    ///
    /// **This rule set compiles the book's `monster` and `monster_ability`
    /// families.** The book's 799 `race_trait` units are a separate question,
    /// and `rules_catalog::bestiary_3`'s header records the finding that 341 of
    /// them are namespaced abilities of the monsters this rule set compiles —
    /// filed under `race_trait` only because `file_kind` reads the first
    /// `TYPE:` segment.
    B3,
    /// Bestiary 4. Epic 5 extend, round 6 (monster lane;
    /// `rules_catalog::bestiary_4`, 206 monsters + 543 monster abilities) — the
    /// largest reachable book left in the lane when round 6 took it.
    ///
    /// **This rule set compiles the book's `monster` and `monster_ability`
    /// families.** 14 of its 220 corpus monster rows declare `NAMEISPI:YES` and
    /// do not ship; they are unique named personas rather than species, which is
    /// what `ogl-pi-blacklist.md` §2.1's per-record predicate screens on. Their
    /// removal is also why 73 of the book's 225 orphan abilities are orphans —
    /// see `rules_catalog::bestiary_4`'s header for both derivations.
    B4,
    /// Inner Sea Bestiary. Epic 5 extend, round 7 (monster lane;
    /// `rules_catalog::inner_sea_bestiary`, 38 monsters + 152 monster
    /// abilities) — the first `campaign_setting/` book in this lane that is a
    /// bestiary in its own right rather than a setting book with creatures in
    /// it.
    ///
    /// **This rule set compiles the book's `monster` and `monster_ability`
    /// families.** Two of its 40 corpus monster rows do not ship, and the
    /// reason is the one this book contributed to the lane: a monster row's
    /// emitted `ability_keys` array carries the KEYS of the abilities it names,
    /// and seven of this book's ability rows are namespaced to a named deity of
    /// this setting — a `pi_screening::PI_BLACKLIST_TERMS` term, deliberately
    /// not spelled here because `pi-sweep` does not read intent
    /// (`decisions.md §52.5`). The abilities are Product Identity, so the
    /// monsters that name them cannot be emitted either — `decisions.md §57.2`'s cascade
    /// running backwards, from ability to owner. See
    /// `rules_catalog::inner_sea_bestiary`'s header.
    Isb,
    /// Inner Sea Gods. Epic 5 extend, round 9 (monster lane;
    /// `rules_catalog::inner_sea_gods`, 39 monsters + 77 monster abilities) —
    /// the first book in this lane whose corpus rows do NOT all live in the
    /// book's root directory.
    ///
    /// **This rule set compiles the book's `monster` and `monster_ability`
    /// families.** 3 of its 39 monster rows and 16 of its 161 ability rows sit
    /// under `support/`, loaded by `_inner_sea_gods.pcc:68`/`:70` under
    /// `PRECAMPAIGN:1,INCLUDES=Bestiary 4` — a gate this repo satisfies since
    /// round 6 registered `bestiary_4`, so those rows are in scope rather than
    /// excluded. The work inventory records every unit's `source_file` as a
    /// bare basename, so both the transcriber and the generator resolve a
    /// citation by searching the book directory rather than joining onto its
    /// root; see `rules_catalog::inner_sea_gods`'s header for the derivation and
    /// for the 16-row `Race Traits ~` bundle finding it records.
    Isg,
    /// Occult Adventures. the book's FIRST compiled rule
    /// set of any kind (no prior lane has ingested any of its content), first
    /// record family: 144 base spells (`rules_catalog::occult_adventures::
    /// spell_list`).
    ///
    /// **Without this variant, `v06_work_inventory::classify`'s book-level
    /// gate (`engine_book_for` -> `rule_set_for` -> `None`) short-circuits
    /// every one of this book's units to `not-started`/
    /// `no_compiled_rule_set_for_book` before the per-kind `Kind::Spell` arm
    /// ever runs its own `spell_levels` lookup** -- discovered via this
    /// cycle's own guarded regen (a real before/after measurement, not
    /// assumed): shipping `spell_resolver::spell_catalog_rows()` alone left
    /// every OA spell unit reading `not-started` unchanged. This is the
    /// SAME book-level gate `RuleSetId::Um` already crossed for Ultimate
    /// Magic's spells -- UM's variant just happened to exist already, from
    /// an EARLIER, unrelated feat-catalog cycle (Epic 28), which is
    /// why this gate's existence was easy to miss until traced.
    Oa,
    /// Mythic Adventures. the book's FIRST compiled rule
    /// set of any kind, first record family: 358 base feat records
    /// (`rules_catalog::feat_gap_tables::MYTHIC_ADVENTURES_FEAT_GAP_ROWS`).
    ///
    /// Same book-level gate `RuleSetId::Oa` records above: without this
    /// variant, every `mythic_adventures` corpus unit reads `not-started`/
    /// `no_compiled_rule_set_for_book` regardless of what any per-kind lane
    /// ships.
    ///
    /// **Decision 10's AMENDMENT governs this book's collisions.** A Mythic
    /// feat's corpus `KEY:` is, by game-mechanic design, the SAME key as the
    /// base feat it upgrades (`Accursed Hex (Mythic)` carries
    /// `KEY:Accursed Hex`, exactly the Core Rulebook feat's own key) --
    /// this is not a reprint collision Decision 10's "newest wins" rule
    /// reaches; it is the paradigm variant case the AMENDMENT names
    /// (`feat:weapon_focus` vs its mythic version). Both stay in the
    /// denominator, both ship, and `feats_all.rs`'s collision test verifies
    /// the shape mechanically rather than accepting it on say-so: every
    /// colliding key's Mythic row carries a `PREABILITY:...,CATEGORY=FEAT,
    /// <that same key>` prerequisite, i.e. the corpus itself states you
    /// must already hold the base feat to take its mythic form.
    ///
    /// **Only `ma_feats`'s non-`.MOD` declarations are ingested here.**
    /// The file's 208 `.MOD` rows (e.g. `Android ~ Vision.MOD`) target
    /// records this book files under `race_trait` elsewhere in the corpus
    /// (Android's racial Vision trait, not a feat) -- rescuing them as
    /// standalone `feat`-kind units would misattribute a race_trait
    /// overlay as a new feat. Reported, not ingested here (`OPEN-ISSUES.md`,
    /// out of this card's `race_trait` file territory).
    Mythic,
    /// Adventurer's Guide. wave-29 (`lane5-book-onboard` lane) -- this
    /// book's FIRST compiled rule set of any kind, first record family: base
    /// spell records (`rules_catalog::adventurers_guide::spell_list::
    /// SPELL_LIST`, transcribed from `ag_spells`).
    ///
    /// Same book-level gate `RuleSetId::Oa`/`RuleSetId::Mythic` record
    /// above: without this variant, every `adventurers_guide` corpus unit
    /// (class_feature, spell, feat, equipment alike) reads `not-started`/
    /// `no_compiled_rule_set_for_book` regardless of what any per-kind
    /// table ships -- `THE-BOX.md` §2.1's G4 finding (`adventurers_guide`
    /// 699 `class_feature` units) is this exact gate.
    AdventurersGuide,
    /// Inner Sea Faiths. Gate 0 book-onboarding precondition
    /// (`gate-0-book-onboarding-precondition`, AT-32-G0-003, one of the
    /// four books `epic-breakdown.md` Epic 4 names) -- this book's FIRST
    /// compiled rule set of any kind, first record family: base spell
    /// records (`rules_catalog::inner_sea_faiths::spell_list::SPELL_LIST`,
    /// transcribed from `isf_spells`). See
    /// `src/bin/ingest_inner_sea_setting_spells.rs` for the ingest path.
    InnerSeaFaiths,
    /// Inner Sea Magic. Gate 0 book-onboarding precondition
    /// (`gate-0-book-onboarding-precondition`, AT-32-G0-003) -- this
    /// book's FIRST compiled rule set of any kind, first record family:
    /// base spell records (`rules_catalog::inner_sea_magic::spell_list::
    /// SPELL_LIST`, transcribed from `ism_spells`).
    ///
    /// Same book-level gate `RuleSetId::AdventurersGuide` record above:
    /// without this variant, every `inner_sea_magic` corpus unit
    /// (class_feature, spell, feat, equipment, equipment_modifier, class
    /// alike) reads `not-started`/`no_compiled_rule_set_for_book`
    /// regardless of what any per-kind table ships -- this book's 218
    /// `class_feature` units are already ingested corpus-wide
    /// (`data/corpus/inner_sea_magic/class_feature/`) but were unreachable
    /// through this exact gate before this variant existed. See
    /// `src/bin/ingest_inner_sea_setting_spells.rs` for the ingest path.
    InnerSeaMagic,
    /// Inner Sea Taverns. Gate 0 book-onboarding precondition
    /// (`gate-0-book-onboarding-precondition`, AT-32-G0-003) -- this
    /// book's FIRST compiled rule set of any kind. Unlike the other three
    /// Gate 0 books, this one has no `*_spells` at all, so its
    /// first record family is `feat` instead: `istav_feats`'s 9 base
    /// declarations, joined via the same `feat_gap_tables` mechanism
    /// `RuleSetId::Mythic` above uses (an empty `hand_authored_feat_tables`
    /// entry plus a `gen_feat_gap_tables::BOOK_INPUTS` row) -- so, like
    /// `Mythic`, this book has no dedicated `rules_catalog::<book>` module
    /// directory of its own.
    InnerSeaTaverns,
    /// Inner Sea Temples. Gate 0 book-onboarding precondition
    /// (`gate-0-book-onboarding-precondition`, AT-32-G0-003) -- this
    /// book's FIRST compiled rule set of any kind, first record family:
    /// base spell records (`rules_catalog::inner_sea_temples::spell_list::
    /// SPELL_LIST`, transcribed from `istem_spells`). See
    /// `src/bin/ingest_inner_sea_setting_spells.rs` for the ingest path.
    InnerSeaTemples,
    /// Adventurer's Armory 2, a Player Companion book added through the one book table
    /// (`system_books::BOOK_DIRS`). Its feats come through `feat_gap_tables`, its spells through
    /// `rules_catalog::adventurers_armory_2::spell_list`.
    AdventurersArmory2,
    /// Melee Tactics Toolbox, a Player Companion book added through the one book table. Its feats
    /// come through `feat_gap_tables`, its spells through
    /// `rules_catalog::melee_tactics_toolbox::spell_list`.
    MeleeTacticsToolbox,
    /// Adventurer's Armory, a Player Companion book added through the one book table. Its feats
    /// come through `feat_gap_tables`; it has no spells.
    AdventurersArmory,
    /// Technology Guide, a Campaign Setting book added through the one book table. Its feats come
    /// through `feat_gap_tables`, its spells through `rules_catalog::technology_guide::spell_list`.
    TechnologyGuide,
    /// Monster Hunter's Handbook, a Player Companion book added through the one book table. Its
    /// feats come through `feat_gap_tables`, its spells through
    /// `rules_catalog::monster_hunters_handbook::spell_list`.
    MonsterHuntersHandbook,
    /// Animal Archive, a Player Companion book added through the one book table. Its feats come
    /// through `feat_gap_tables`, its spells through `rules_catalog::animal_archive::spell_list`.
    AnimalArchive,
    /// Martial Arts Handbook, a Player Companion book added through the one book table. Its feats
    /// come through `feat_gap_tables`; it prints no spells.
    MartialArtsHandbook,
    /// Advanced Class Origins, a Player Companion book added through the one book table. Its
    /// feats come through `feat_gap_tables`, its spells through
    /// `rules_catalog::advanced_class_origins::spell_list`.
    AdvancedClassOrigins,
    /// Occult Origins, a Player Companion book added through the one book table. Its
    /// feats come through `feat_gap_tables`, its spells through
    /// `rules_catalog::occult_origins::spell_list`.
    OccultOrigins,
    /// Haunted Heroes Handbook, a Player Companion book added through the one book table. Its
    /// feats come through `feat_gap_tables`, its spells through
    /// `rules_catalog::haunted_heroes_handbook::spell_list`.
    HauntedHeroesHandbook,
    /// The Player Companion book `heroes_of_golarion` (`SOURCESHORT:HEOG`), added through the one book
    /// table; named by its book code because its title holds a Product Identity term. Its feats come
    /// through `feat_gap_tables`; it has no spells.
    Heog,
    /// Blood of the Beast, a Player Companion book added through the one book table. Its feats come
    /// through `feat_gap_tables`, its spells through `rules_catalog::blood_of_the_beast::spell_list`.
    BloodOfTheBeast,
    Abof,
    AquaticAdventures,
    ArtifactsAndLegends,
    ChronicleOfTheRighteous,
    Cog,
    CityOfStrangers,
    ClassicTreasuresRevisited,
    DarkMarkets,
    PathfinderSocietyFieldGuide,
    Asol,
    FactionGuide,
    Bog,
    GuideToTheRiverKingdoms,
    Ceod,
    RivalGuide,
    CurseOfTheCrimsonThronePlayersGuide,
    SeekersOfSecrets,
    AgentsOfEvil,
    HellsRebelsPlayersGuide,
    AlchemyManual,
    IronGodsPlayersGuide,
    ArcaneAnthology,
    LegacyOfFirePlayersGuide,
    ArmorMastersHandbook,
    RiseOfTheRunelordsRiseOfTheRunelordsAe,
    SecondDarknessAp15,
    BlackMarkets,
    SecondDarknessAp16,
    BloodOfAngels,
    SecondDarknessAp17,
    BloodOfFiends,
    SecondDarknessPlayersGuide,
    BloodOfShadows,
    IronfangInvasionAp115,
    BloodOfTheElements,
    IronfangInvasionAp116,
    BloodOfTheMoon,
    DragonEmpiresPrimer,
    BloodOfTheNight,
    DragonslayersHandbook,
    ChampionsOfBalance,
    DungeoneersHandbook,
    ChampionsOfCorruption,
    Dog,
    ChampionsOfPurity,
    ElementalMastersHandbook,
    CohortsAndCompanions,
    Eog,
    DemonHuntersHandbook,
    FaithsAndPhilosophies,
    DirtyTacticsToolbox,
    FaithsOfBalance,
    DisciplesDoctrine,
    FaithsOfCorruption,
    DivineAnthology,
    FaithsOfPurity,
    FamiliarFolio,
    GiantHuntersHandbook,
    Gnog,
    Goog,
    Haog,
    HarrowHandbook,
    HealersHandbook,
    HeroesOfTheHighCourt,
    HeroesOfTheStreet,
    HeroesOfTheWild,
    KnightsOfTheInnerSea,
    Kog,
    LegacyOfDragons,
    LegacyOfTheFirstWorld,
    MagicTacticsToolbox,
    MagicalMarketplace,
    MerchantsManifest,
    MonsterSummonersHandbook,
    Oog,
    PathfinderSocietyPrimer,
    PathsOfTheRighteous,
    PeopleOfTheNorth,
    PeopleOfTheStars,
    Qgtte,
    QuestsAndCampaigns,
    RangedTacticsToolbox,
    PeopleOfTheRiver,
    PeopleOfTheSands,
    SargavaTheLostColony,
    SpymastersHandbook,
    Teog,
    UndeadSlayersHandbook,
    Vbol,
    WeaponMastersHandbook,
    // END GENERATED book_registry rule_set_variant
}
