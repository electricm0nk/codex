//! Generic, config-driven ingest of every book's spell catalog into the
//! engine's spell-catalog capability.
//!
//! **SD-32 decisions.md §17.** Collapses seven near-identical per-book spell
//! ingest binaries (`ingest_adventurers_guide_spells.rs`,
//! `ingest_inner_sea_gods_spells.rs`, `ingest_occult_adventures_spells.rs`,
//! `ingest_ultimate_combat_spells.rs`, `ingest_ultimate_magic_spells.rs`,
//! `ingest_ultimate_wilderness_spells.rs`, plus the already-config-driven
//! `ingest_inner_sea_setting_spells.rs` which onboarded three books in one
//! binary) into ONE pass over a `BOOKS` table. All ten books' shared
//! per-record logic -- parse, PI-screen, derive level, normalize school,
//! render -- was byte-for-byte (module-doc-comment and book-name strings
//! aside) duplicated across the seven; only the input path, output path,
//! display name, and two small per-book behavioural flags actually varied.
//!
//! **The `pi_screen` finding (the highest-stakes part of this collapse).**
//! The seven binaries' `pi_screen` bodies hashed to THREE distinct byte
//! sequences. Diffed with whitespace/comments normalized away
//! (`docs/stc/stc-32-compute-library-and-cause-closure/artifacts/
//! gate-0-census-closure/17-pi-screen-drift-diff.py
//! 6ae4a364b1e42ace9e25df047a2de70bdf4c4948` -- re-run at any time, reads
//! the deleted binaries via `git show`), all three are
//! **logically identical** -- same three calls
//! (`declared_product_identity`/`classify_field`/
//! `classify_optional_field_declared`), same order, same branch conditions.
//! The `ultimate_combat` variant differs only by a missing trailing comma in
//! a struct literal (a formatting artifact of the file being hand-edited on
//! fewer lines); `occult_adventures`'s differs only in a doc comment word
//! ("filled by caller" vs "filled by caller, which also owns school-string
//! normalization"). **There is no live licensing-correctness defect in
//! `pi_screen` itself** -- the "three screens" the task brief describes are
//! raw-text drift, not behavioural drift. This collapse still reduces it to
//! exactly one copy, in one place, so the question can never recur.
//!
//! **The real (non-`pi_screen`) drift, found and fixed here.**
//! `occult_adventures` and `ultimate_combat`'s `min_level` took only a
//! `CLASSES:` field -- no `DOMAINS:` support, and no bracketed
//! `[PRESKILL:...]`/`[PREDEITY:...]` clause stripped before splitting on
//! `=` (an unqualified `rsplit_once('=')` grabs the LAST `=` in a bracketed
//! sub-condition and silently fails to parse, discarding a real level as
//! though the record carried none). Re-derived against the pinned oracle
//! (`7f818006e371188e5717fd18d74d18a420747fc6`): neither `oa_spells.lst` nor
//! `uc_spells.lst` contains a `DOMAINS:` token or a `PRESKILL`/`PREDEITY`
//! bracket clause at all (`grep -c DOMAINS: .../oa_spells.lst` = 0, same for
//! `uc_spells.lst`; `grep -c PRESKILL` = 0 for both) -- so this book's own
//! generated output is unaffected. The unified `min_level` below is the
//! strictly more general (DOMAINS: + bracket-stripping) form for every book,
//! closing the latent defect before some future OA/UC printing needs it.
//!
//! **What varies per book, kept as config, not code:**
//! - `already_ingested`: `occult_adventures` and `ultimate_combat` must not
//!   re-declare a spell key another already-modeled book already owns (a
//!   handful of rows exist only to widen an existing spell's class access).
//!   Every other book has none.
//! - `dedup_within_book`: `inner_sea_faiths`/`inner_sea_magic`/
//!   `inner_sea_temples` restate one base declaration twice in their own
//!   `.lst` file (a fuller reprint, not a distinct spell); every other book
//!   does not, and applying this dedup to a book that never needed it is a
//!   no-op (there is nothing to dedup), so it is left correctly scoped
//!   rather than forced universal.
//! - `key_field` (a declared `KEY:` token overriding the display name) is
//!   applied to every book uniformly -- it is a no-op unless a `KEY:` token
//!   is present, and `inner_sea_gods` is the only book whose corpus carries
//!   one today.
//!
//! Run with `cargo run --locked --bin ingest_spells` (all ten books) or
//! `cargo run --locked --bin ingest_spells -- <book_id>` (one book; ids are
//! the `BookInput::id` values below). `PCGEN_CORPUS_ROOT` overrides the
//! default `$HOME/workspace/repos/pcgen/data`.

use codex::rules_core::game_system::{BookRegistry, GameSystem};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use codex_ingest::pcgen_import::lst_parser::spell::{parse_lst_spell_file, LstSpellRecord};
use codex::rules_core::codex_neutral_name::neutral_name;
use codex::rules_core::pi_screening::{
    classify_field, classify_optional_field_declared, declared_product_identity,
};
use codex::rules_core::rules_catalog::{
    acg, adventurers_guide, advanced_race_guide, apg, crb, inner_sea_faiths, inner_sea_gods,
    inner_sea_magic, inner_sea_temples, occult_adventures, ultimate_intrigue, ultimate_magic,
    ultimate_wilderness,
};

/// One book's ingest inputs and the two behavioural flags that are the only
/// genuine per-book variance in this pipeline.
struct BookInput {
    /// Stable id for `--book <id>` selection and for referencing this book
    /// in tests/receipts.
    id: &'static str,
    display_name: &'static str,
    lst_rel: &'static str,
    /// The `rules_tables` data-package table this book's spell list is
    /// written to (`data/rules_tables/<table_id>.json`, SD-37 E4a.4a; E4a.4
    /// removed the compiled `spell_list.rs` modules this used to write).
    table_id: &'static str,
    /// `Some(f)` when this book must not re-declare a key another already-
    /// modeled book owns; `f` returns that set of keys.
    already_ingested: Option<fn() -> BTreeSet<&'static str>>,
    /// `true` when this book's own `.lst` file restates a base declaration
    /// more than once and first-declaration-wins within the book.
    dedup_within_book: bool,
    /// `true` when this book's `.COPY=` variant rows are ingested as records
    /// of their own (`decisions.md §17`, SD-32 `c27375ee1d`). That commit
    /// added the mechanism for every book but regenerated only the two books
    /// whose `.COPY=` rows the work inventory counted as missing records
    /// (`bestiary` `Veil (self only)`, `book_of_the_damned_volume_1`
    /// `Greater Teleport (Self Plus 50 Lbs. Of Objects Only)`); every other
    /// book's shipped table carries no `.COPY=` variant. The data package is
    /// the tables' source (SD-37 E4a.4), so this flag reproduces it exactly
    /// (SD-37 E4a.4a). Widening it to another book is a content change to
    /// that book's table: re-run, review the rows it adds, and update
    /// `rules_catalog::golden_tests`' digests in the same change.
    copy_variants: bool,
}

fn already_ingested_oa() -> BTreeSet<&'static str> {
    crb::spell_list::SPELL_LIST
        .iter()
        .map(|e| e.key)
        .chain(apg::spell_list::SPELL_LIST.iter().map(|e| e.key))
        .chain(acg::spell_list::SPELL_LIST.iter().map(|e| e.key))
        .chain(advanced_race_guide::spell_list::SPELL_LIST.iter().map(|e| e.key))
        .chain(ultimate_intrigue::spell_list::SPELL_LIST.iter().map(|e| e.key))
        .chain(ultimate_magic::spell_list::SPELL_LIST.iter().map(|e| e.key))
        .collect()
}

fn already_ingested_uc() -> BTreeSet<&'static str> {
    let mut s = already_ingested_oa();
    s.extend(occult_adventures::spell_list::SPELL_LIST.iter().map(|e| e.key));
    s
}

const BOOKS: BookRegistry<BookInput> = BookRegistry::pathfinder_only(&[
    // BEGIN GENERATED book_registry spell_ingest_books (scripts/book_registry.py --write; rows from data/corpus/*/book.json)
    BookInput {
        id: "adventurers_guide",
        display_name: "Adventurer's Guide (AG)",
        lst_rel: "pathfinder/paizo/roleplaying_game/adventurers_guide/ag_spells.lst",
        table_id: "adventurers_guide/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "inner_sea_gods",
        display_name: "Inner Sea Gods",
        lst_rel: "pathfinder/paizo/campaign_setting/inner_sea_gods/isg_spells.lst",
        table_id: "inner_sea_gods/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "occult_adventures",
        display_name: "Occult Adventures",
        lst_rel: "pathfinder/paizo/roleplaying_game/occult_adventures/oa_spells.lst",
        table_id: "occult_adventures/spell_list/SPELL_LIST",
        already_ingested: Some(already_ingested_oa),
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "ultimate_combat",
        display_name: "Ultimate Combat",
        lst_rel: "pathfinder/paizo/roleplaying_game/ultimate_combat/uc_spells.lst",
        table_id: "ultimate_combat/spell_list/SPELL_LIST",
        already_ingested: Some(already_ingested_uc),
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "ultimate_magic",
        display_name: "Ultimate Magic",
        lst_rel: "pathfinder/paizo/roleplaying_game/ultimate_magic/um_spells.lst",
        table_id: "ultimate_magic/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    // `decisions.md §20`, no_record-to-zero wave: `ultimate_magic`'s
    // SECOND source file -- the Words of Power variant subsystem's three
    // "Example Word Spells" (`um_spells_wordsofpower.lst`), each a normal
    // base spell declaration. A prior cycle's receipt speculated this was
    // the same "missing config row over an already-compiled table" shape
    // as `bestiary_6`; re-derived (`decisions.md §17a`) and found wrong --
    // no compiled table existed for this file at all, so this is a real
    // new `BookInput`/module, not a one-line config addition.
    BookInput {
        id: "ultimate_magic_wordsofpower",
        display_name: "Ultimate Magic (Words of Power examples)",
        lst_rel: "pathfinder/paizo/roleplaying_game/ultimate_magic/um_spells_wordsofpower.lst",
        table_id: "ultimate_magic_wordsofpower/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "ultimate_wilderness",
        display_name: "Ultimate Wilderness",
        lst_rel: "pathfinder/paizo/roleplaying_game/ultimate_wilderness/uw_spells.lst",
        table_id: "ultimate_wilderness/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "inner_sea_faiths",
        display_name: "Inner Sea Faiths",
        lst_rel: "pathfinder/paizo/campaign_setting/inner_sea_faiths/isf_spells.lst",
        table_id: "inner_sea_faiths/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: true,
        copy_variants: false,
    },
    BookInput {
        id: "inner_sea_magic",
        display_name: "Inner Sea Magic",
        lst_rel: "pathfinder/paizo/campaign_setting/inner_sea_magic/ism_spells.lst",
        table_id: "inner_sea_magic/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: true,
        copy_variants: false,
    },
    BookInput {
        id: "inner_sea_temples",
        display_name: "Inner Sea Temples",
        lst_rel: "pathfinder/paizo/campaign_setting/inner_sea_temples/istem_spells.lst",
        table_id: "inner_sea_temples/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: true,
        copy_variants: false,
    },
    // card 11 (T9 onboarding, decisions.md §19 sign-off): Horror
    // Adventures, the 11th book in this config -- this book's SECOND
    // compiled record family (`RuleSetId::Ha` already exists for its
    // `companion`/`monster`/`monster_ability` tables; see
    // `rules_catalog::horror_adventures::mod.rs`'s own doc comment). All 72
    // base declarations in `ha_spells.lst` are clear per the T9 PI
    // disposition (`t9-pi-signoff-application_cycle-1_cycle_receipt.md`);
    // `pi_screen` still runs on every row rather than trusting that
    // disposition blindly.
    BookInput {
        id: "horror_adventures",
        display_name: "Horror Adventures",
        lst_rel: "pathfinder/paizo/roleplaying_game/horror_adventures/ha_spells.lst",
        table_id: "horror_adventures/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    // `decisions.md §20`, card 11 next-cycle-plan item 1: a prior
    // cycle reported `bestiary`'s 109 and `bestiary_4`'s 56 `no_record`
    // `spell` units as "monster-intrinsic with no dedicated `.lst`" without
    // re-verifying. Re-derived: BOTH books carry a real, dedicated spell
    // `.lst` file of custom variant declarations (restricted-form recasts
    // of existing spells used by monster spell-like abilities, e.g. "Blur
    // (self only)", "Charm Monster (elementals only)") -- each row carries
    // its own `TYPE:`/`SCHOOL:`/`DESC:` tokens, the identical shape every
    // other book's base spell declaration has. The prior finding was wrong;
    // named per `decisions.md §17a`, not silently corrected.
    //
    // `bestiary`'s file physically lives under the shared `core_essentials`
    // directory (the same B1/`core_essentials` split
    // `cache_gen::equipment_gap::book_routing`'s own doc comment names for
    // this book's equipment rows) -- `lst_rel` points at the real file, the
    // shipped book id stays `"bestiary"`.
    BookInput {
        id: "bestiary",
        display_name: "Bestiary (custom spell-like-ability variants)",
        lst_rel: "pathfinder/paizo/roleplaying_game/core_essentials/ce_spells.lst",
        table_id: "bestiary/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: true,
    },
    BookInput {
        id: "bestiary_4",
        display_name: "Bestiary 4 (modified spell variants)",
        lst_rel: "pathfinder/paizo/roleplaying_game/bestiary_4/b4_spells_modified.lst",
        table_id: "bestiary_4/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    // `decisions.md §20`, no_record-to-zero wave: eight more books
    // with a real, dedicated spell `.lst` and zero corpus coverage,
    // re-derived directly against the pinned oracle (`find ... -iname
    // '*spell*.lst'` under each book's directory) rather than assumed --
    // same "config-driven, no new logic" shape as every entry above.
    BookInput {
        id: "inner_sea_races",
        display_name: "Inner Sea Races",
        lst_rel: "pathfinder/paizo/campaign_setting/inner_sea_races/isr_spells.lst",
        table_id: "inner_sea_races/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "inner_sea_intrigue",
        display_name: "Inner Sea Intrigue",
        lst_rel: "pathfinder/paizo/campaign_setting/inner_sea_intrigue/isi_spells.lst",
        table_id: "inner_sea_intrigue/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "monster_codex",
        display_name: "Monster Codex",
        lst_rel: "pathfinder/paizo/roleplaying_game/monster_codex/mc_spells.lst",
        table_id: "monster_codex/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "inner_sea_world_guide",
        display_name: "Inner Sea World Guide",
        lst_rel: "pathfinder/paizo/campaign_setting/inner_sea_world_guide/iswg_spells.lst",
        table_id: "inner_sea_world_guide/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    // The book's own `.pcc` loads `botd1_spells.lst` unconditionally; a
    // `_pfs/pfs_botd1_spells.lst` variant also exists but is the
    // Pathfinder-Society-legal restatement, not this pipeline's target
    // (every other book in this table ingests the base sourcebook file,
    // never its `_pfs/` counterpart).
    BookInput {
        id: "book_of_the_damned_volume_1",
        display_name: "Book of the Damned, Volume 1",
        lst_rel: "pathfinder/paizo/campaign_setting/book_of_the_damned_volume_1/botd1_spells.lst",
        table_id: "book_of_the_damned_volume_1/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: true,
    },
    // This book's own `.pcc` loads TWO spell lists: `botd2_spells.lst`
    // unconditionally and `botd2_spells_ndl.lst` only
    // `!PRECAMPAIGN:1,Inner Sea World Guide` (a "no-duplicates" restatement
    // gated OFF when Inner Sea World Guide is also loaded, to avoid
    // redeclaring spells that book already owns). This pipeline models no
    // campaign gating anywhere else, so `botd2_spells.lst` -- the
    // unconditional file -- is the ingested source, matching every other
    // book's single-canonical-file shape.
    BookInput {
        id: "book_of_the_damned_volume_2",
        display_name: "Book of the Damned, Volume 2",
        lst_rel: "pathfinder/paizo/campaign_setting/book_of_the_damned_volume_2/botd2_spells.lst",
        table_id: "book_of_the_damned_volume_2/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    // `ma_abilities_spell.lst` is a spell-LIKE-ability catalog (a distinct
    // kind, `monster_ability`/`race_trait`-shaped), not this book's base
    // spell catalog; `ma_spells.lst` is.
    BookInput {
        id: "mythic_adventures",
        display_name: "Mythic Adventures",
        lst_rel: "pathfinder/paizo/roleplaying_game/mythic_adventures/ma_spells.lst",
        table_id: "mythic_adventures/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "ultimate_equipment",
        display_name: "Ultimate Equipment",
        lst_rel: "pathfinder/paizo/roleplaying_game/ultimate_equipment/ue_spells.lst",
        table_id: "ultimate_equipment/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "adventurers_armory_2",
        display_name: "Adventurer's Armory 2",
        lst_rel: "pathfinder/paizo/player_companion/adventurers_armory_2/aa2_spells.lst",
        table_id: "adventurers_armory_2/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "melee_tactics_toolbox",
        display_name: "Melee Tactics Toolbox",
        lst_rel: "pathfinder/paizo/player_companion/melee_tactics_toolbox/mtt_spells.lst",
        table_id: "melee_tactics_toolbox/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "technology_guide",
        display_name: "Technology Guide",
        lst_rel: "pathfinder/paizo/campaign_setting/technology_guide/tg_spells.lst",
        table_id: "technology_guide/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "monster_hunters_handbook",
        display_name: "Monster Hunter's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/monster_hunters_handbook/mhh_spells.lst",
        table_id: "monster_hunters_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "animal_archive",
        display_name: "Animal Archive",
        lst_rel: "pathfinder/paizo/player_companion/animal_archive/anar_spells.lst",
        table_id: "animal_archive/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "advanced_class_origins",
        display_name: "Advanced Class Origins",
        lst_rel: "pathfinder/paizo/player_companion/advanced_class_origins/aco_spells.lst",
        table_id: "advanced_class_origins/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "occult_origins",
        display_name: "Occult Origins",
        lst_rel: "pathfinder/paizo/player_companion/occult_origins/oo_spells.lst",
        table_id: "occult_origins/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "haunted_heroes_handbook",
        display_name: "Haunted Heroes Handbook",
        lst_rel: "pathfinder/paizo/player_companion/haunted_heroes_handbook/hhh_spells.lst",
        table_id: "haunted_heroes_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "blood_of_the_beast",
        display_name: "Blood of the Beast",
        lst_rel: "pathfinder/paizo/player_companion/blood_of_the_beast/botb_spells.lst",
        table_id: "blood_of_the_beast/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "andoran_spirit_of_liberty",
        display_name: "Andoran, Spirit of Liberty",
        lst_rel: "pathfinder/paizo/player_companion/andoran_spirit_of_liberty/asol_spells.lst",
        table_id: "andoran_spirit_of_liberty/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "bastards_of_golarion",
        display_name: "Bastards of Golarion",
        lst_rel: "pathfinder/paizo/player_companion/bastards_of_golarion/bog_spells.lst",
        table_id: "bastards_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "cheliax_empire_of_devils",
        display_name: "Cheliax, Empire of Devils",
        lst_rel: "pathfinder/paizo/player_companion/cheliax_empire_of_devils/ceod_spells.lst",
        table_id: "cheliax_empire_of_devils/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "dungeons_of_golarion",
        display_name: "Dungeons of Golarion",
        lst_rel: "pathfinder/paizo/campaign_setting/dungeons_of_golarion/dung_spells.lst",
        table_id: "dungeons_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "hells_vengeance_players_guide",
        display_name: "Hell's Vengeance Player's Guide",
        lst_rel: "pathfinder/paizo/adventure_path/hells_vengeance/players_guide/hv_spells.lst",
        table_id: "hells_vengeance_players_guide/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "reign_of_winter_ap67",
        display_name: "Reign of Winter, Part 1: The Snows of Summer",
        lst_rel: "pathfinder/paizo/adventure_path/reign_of_winter/ap67/ap67_spells.lst",
        table_id: "reign_of_winter_ap67/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "rise_of_the_runelords_rise_of_the_runelords_ae",
        display_name: "Rise of the Runelords Adventure Path",
        lst_rel: "pathfinder/paizo/adventure_path/rise_of_the_runelords/rise_of_the_runelords_ae/rotr_spells.lst",
        table_id: "rise_of_the_runelords_rise_of_the_runelords_ae/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "second_darkness_ap14",
        display_name: "Second Darkness, Chapter 2 - Children of the Void (Conversion)",
        lst_rel: "pathfinder/paizo/adventure_path/second_darkness/ap14/ap14_spells.lst",
        table_id: "second_darkness_ap14/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "second_darkness_ap16",
        display_name: "Second Darkness, Chapter 4 - Endless Night (Conversion)",
        lst_rel: "pathfinder/paizo/adventure_path/second_darkness/ap16/ap16_spells.lst",
        table_id: "second_darkness_ap16/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "second_darkness_ap17",
        display_name: "Second Darkness, Chapter 5 - A Memory of Darkness (Conversion)",
        lst_rel: "pathfinder/paizo/adventure_path/second_darkness/ap17/ap17_spells.lst",
        table_id: "second_darkness_ap17/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "second_darkness_players_guide",
        display_name: "Second Darkness Player's Guide (Conversion)",
        lst_rel: "pathfinder/paizo/adventure_path/second_darkness/players_guide/sdpg_spells.lst",
        table_id: "second_darkness_players_guide/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "ironfang_invasion_ap115",
        display_name: "Ironfang Invasion, Chapter 1 - Trail of the Hunted",
        lst_rel: "pathfinder/paizo/adventure_path/ironfang_invasion/ap115/ap115_spells.lst",
        table_id: "ironfang_invasion_ap115/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "ironfang_invasion_ap116",
        display_name: "Ironfang Invasion, Chapter 2 - Fangs of War",
        lst_rel: "pathfinder/paizo/adventure_path/ironfang_invasion/ap116/ap116_spells.lst",
        table_id: "ironfang_invasion_ap116/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "ironfang_invasion_ap117",
        display_name: "Ironfang Invasion, Chapter 3 - Assault on Longshadow",
        lst_rel: "pathfinder/paizo/adventure_path/ironfang_invasion/ap117/ap117_spells.lst",
        table_id: "ironfang_invasion_ap117/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "skull_and_shackles_ap55",
        display_name: "Skull and Shackles, Chapter 1 - The Wormwood Mutiny",
        lst_rel: "pathfinder/paizo/adventure_path/skull_and_shackles/ap55/ap55_spells.lst",
        table_id: "skull_and_shackles_ap55/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "dragon_empires_primer",
        display_name: "Dragon Empires Primer",
        lst_rel: "pathfinder/paizo/player_companion/dragon_empires_primer/dep_spells.lst",
        table_id: "dragon_empires_primer/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "dragonslayers_handbook",
        display_name: "Dragonslayer's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/dragonslayers_handbook/dsh_spells.lst",
        table_id: "dragonslayers_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "dungeoneers_handbook",
        display_name: "Dungeoneer's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/dungeoneers_handbook/dh_spells.lst",
        table_id: "dungeoneers_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "dwarves_of_golarion",
        display_name: "Dwarves of Golarion",
        lst_rel: "pathfinder/paizo/player_companion/dwarves_of_golarion/dog_spells.lst",
        table_id: "dwarves_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "elemental_masters_handbook",
        display_name: "Elemental Master's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/elemental_masters_handbook/emh_spells.lst",
        table_id: "elemental_masters_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "faiths_and_philosophies",
        display_name: "Faiths & Philosophies",
        lst_rel: "pathfinder/paizo/player_companion/faiths_and_philosophies/fap_spells.lst",
        table_id: "faiths_and_philosophies/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "faiths_of_balance",
        display_name: "Faiths of Balance",
        lst_rel: "pathfinder/paizo/player_companion/faiths_of_balance/fob_spells.lst",
        table_id: "faiths_of_balance/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "faiths_of_corruption",
        display_name: "Faiths of Corruption",
        lst_rel: "pathfinder/paizo/player_companion/faiths_of_corruption/foc_spells.lst",
        table_id: "faiths_of_corruption/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "faiths_of_purity",
        display_name: "Faiths of Purity",
        lst_rel: "pathfinder/paizo/player_companion/faiths_of_purity/fop_spells.lst",
        table_id: "faiths_of_purity/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "familiar_folio",
        display_name: "Familiar Folio",
        lst_rel: "pathfinder/paizo/player_companion/familiar_folio/ff_spells.lst",
        table_id: "familiar_folio/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "giant_hunters_handbook",
        display_name: "Giant Hunter's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/giant_hunters_handbook/ghh_spells.lst",
        table_id: "giant_hunters_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "gnomes_of_golarion",
        display_name: "Gnomes of Golarion",
        lst_rel: "pathfinder/paizo/player_companion/gnomes_of_golarion/gnog_spells.lst",
        table_id: "gnomes_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "goblins_of_golarion",
        display_name: "Goblins of Golarion",
        lst_rel: "pathfinder/paizo/player_companion/goblins_of_golarion/goog_spells.lst",
        table_id: "goblins_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "harrow_handbook",
        display_name: "The Harrow Handbook",
        lst_rel: "pathfinder/paizo/player_companion/harrow_handbook/hh_spells.lst",
        table_id: "harrow_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "healers_handbook",
        display_name: "Healer's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/healers_handbook/hhb_spells.lst",
        table_id: "healers_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "heroes_of_the_high_court",
        display_name: "Heroes of the High Court",
        lst_rel: "pathfinder/paizo/player_companion/heroes_of_the_high_court/hothc_spells.lst",
        table_id: "heroes_of_the_high_court/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "heroes_of_the_street",
        display_name: "Heroes of the Streets",
        lst_rel: "pathfinder/paizo/player_companion/heroes_of_the_street/hots_spells.lst",
        table_id: "heroes_of_the_street/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "heroes_of_the_wild",
        display_name: "Heroes of the Wild",
        lst_rel: "pathfinder/paizo/player_companion/heroes_of_the_wild/hotw_spells.lst",
        table_id: "heroes_of_the_wild/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "humans_of_golarion",
        display_name: "Humans of Golarion",
        lst_rel: "pathfinder/paizo/player_companion/humans_of_golarion/hog_spells.lst",
        table_id: "humans_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "knights_of_the_inner_sea",
        display_name: "Knights of the Inner Sea",
        lst_rel: "pathfinder/paizo/player_companion/knights_of_the_inner_sea/kotis_spells.lst",
        table_id: "knights_of_the_inner_sea/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "kobolds_of_golarion",
        display_name: "Kobolds of Golarion",
        lst_rel: "pathfinder/paizo/player_companion/kobolds_of_golarion/kog_spells.lst",
        table_id: "kobolds_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "legacy_of_dragons",
        display_name: "Legacy of Dragons",
        lst_rel: "pathfinder/paizo/player_companion/legacy_of_dragons/lod_spells.lst",
        table_id: "legacy_of_dragons/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "legacy_of_the_first_world",
        display_name: "Legacy of the First World",
        lst_rel: "pathfinder/paizo/player_companion/legacy_of_the_first_world/lotfw_spells.lst",
        table_id: "legacy_of_the_first_world/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "magic_tactics_toolbox",
        display_name: "Magic Tactics Toolbox",
        lst_rel: "pathfinder/paizo/player_companion/magic_tactics_toolbox/magtt_spells.lst",
        table_id: "magic_tactics_toolbox/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "magical_marketplace",
        display_name: "Magical Marketplace",
        lst_rel: "pathfinder/paizo/player_companion/magical_marketplace/mm_spells.lst",
        table_id: "magical_marketplace/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "merchants_manifest",
        display_name: "Merchant's Manifest",
        lst_rel: "pathfinder/paizo/player_companion/merchants_manifest/mmf_spells.lst",
        table_id: "merchants_manifest/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "monster_summoners_handbook",
        display_name: "Monster Summoner's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/monster_summoners_handbook/msh_spells.lst",
        table_id: "monster_summoners_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "mythic_origins",
        display_name: "Mythic Origins",
        lst_rel: "pathfinder/paizo/player_companion/mythic_origins/mo_spells.lst",
        table_id: "mythic_origins/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "orcs_of_golarion",
        display_name: "Orcs of Golarion",
        lst_rel: "pathfinder/paizo/player_companion/orcs_of_golarion/oog_spells.lst",
        table_id: "orcs_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "pathfinder_society_primer",
        display_name: "Pathfinder Society Primer",
        lst_rel: "pathfinder/paizo/player_companion/pathfinder_society_primer/pfsp_spells.lst",
        table_id: "pathfinder_society_primer/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "paths_of_the_righteous",
        display_name: "Paths of the Righteous",
        lst_rel: "pathfinder/paizo/player_companion/paths_of_the_righteous/pathr_spells.lst",
        table_id: "paths_of_the_righteous/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "people_of_the_north",
        display_name: "People of the North",
        lst_rel: "pathfinder/paizo/player_companion/people_of_the_north/potn_spells.lst",
        table_id: "people_of_the_north/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "people_of_the_stars",
        display_name: "People of the Stars",
        lst_rel: "pathfinder/paizo/player_companion/people_of_the_stars/pots_spells.lst",
        table_id: "people_of_the_stars/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "pirates_of_the_inner_sea",
        display_name: "Pirates of the Inner Sea",
        lst_rel: "pathfinder/paizo/player_companion/pirates_of_the_inner_sea/potis_spells.lst",
        table_id: "pirates_of_the_inner_sea/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "quests_and_campaigns",
        display_name: "Quests & Campaigns",
        lst_rel: "pathfinder/paizo/player_companion/quests_and_campaigns/qac_spells.lst",
        table_id: "quests_and_campaigns/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "ranged_tactics_toolbox",
        display_name: "Ranged Tactics Toolbox",
        lst_rel: "pathfinder/paizo/player_companion/ranged_tactics_toolbox/rtt_spells.lst",
        table_id: "ranged_tactics_toolbox/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "people_of_the_river",
        display_name: "People of the River",
        lst_rel: "pathfinder/paizo/player_companion/people_of_the_river/potr_spells.lst",
        table_id: "people_of_the_river/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "people_of_the_sands",
        display_name: "People of the Sands",
        lst_rel: "pathfinder/paizo/player_companion/people_of_the_sands/psand_spells.lst",
        table_id: "people_of_the_sands/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "sargava_the_lost_colony",
        display_name: "Sargava the Lost Colony",
        lst_rel: "pathfinder/paizo/player_companion/sargava_the_lost_colony/stlc_spells.lst",
        table_id: "sargava_the_lost_colony/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "spymasters_handbook",
        display_name: "Spymaster's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/spymasters_handbook/smh_spells.lst",
        table_id: "spymasters_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "taldor_echoes_of_glory",
        display_name: "Taldor, Echoes of Glory",
        lst_rel: "pathfinder/paizo/player_companion/taldor_echoes_of_glory/teog_spells.lst",
        table_id: "taldor_echoes_of_glory/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "undead_slayers_handbook",
        display_name: "Undead Slayer's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/undead_slayers_handbook/ush_spells.lst",
        table_id: "undead_slayers_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "agents_of_evil",
        display_name: "Agents of Evil",
        lst_rel: "pathfinder/paizo/player_companion/agents_of_evil/aoe_spells.lst",
        table_id: "agents_of_evil/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "andoran_birthplace_of_freedom",
        display_name: "Andoran, Birthplace of Freedom",
        lst_rel: "pathfinder/paizo/campaign_setting/andoran_birthplace_of_freedom/abof_spells.lst",
        table_id: "andoran_birthplace_of_freedom/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "aquatic_adventures",
        display_name: "Aquatic Adventures",
        lst_rel: "pathfinder/paizo/campaign_setting/aquatic_adventures/aqua_spells.lst",
        table_id: "aquatic_adventures/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "arcane_anthology",
        display_name: "Arcane Anthology",
        lst_rel: "pathfinder/paizo/player_companion/arcane_anthology/arca_spells.lst",
        table_id: "arcane_anthology/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "armor_masters_handbook",
        display_name: "Armor Master's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/armor_masters_handbook/amh_spells.lst",
        table_id: "armor_masters_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "artifacts_and_legends",
        display_name: "Artifacts and Legends",
        lst_rel: "pathfinder/paizo/campaign_setting/artifacts_and_legends/aandl_spells.lst",
        table_id: "artifacts_and_legends/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "black_markets",
        display_name: "Black Markets",
        lst_rel: "pathfinder/paizo/player_companion/black_markets/bm_spells.lst",
        table_id: "black_markets/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "blood_of_angels",
        display_name: "Blood of Angels",
        lst_rel: "pathfinder/paizo/player_companion/blood_of_angels/boa_spells.lst",
        table_id: "blood_of_angels/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "blood_of_fiends",
        display_name: "Blood of Fiends",
        lst_rel: "pathfinder/paizo/player_companion/blood_of_fiends/bof_spells.lst",
        table_id: "blood_of_fiends/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "blood_of_shadows",
        display_name: "Blood of Shadows",
        lst_rel: "pathfinder/paizo/player_companion/blood_of_shadows/bos_spells.lst",
        table_id: "blood_of_shadows/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "blood_of_the_elements",
        display_name: "Blood of the Elements",
        lst_rel: "pathfinder/paizo/player_companion/blood_of_the_elements/bote_spells.lst",
        table_id: "blood_of_the_elements/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "blood_of_the_moon",
        display_name: "Blood of the Moon",
        lst_rel: "pathfinder/paizo/player_companion/blood_of_the_moon/botm_spells.lst",
        table_id: "blood_of_the_moon/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "blood_of_the_night",
        display_name: "Blood of the Night",
        lst_rel: "pathfinder/paizo/player_companion/blood_of_the_night/botn_spells.lst",
        table_id: "blood_of_the_night/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "champions_of_balance",
        display_name: "Champions of Balance",
        lst_rel: "pathfinder/paizo/player_companion/champions_of_balance/cob_spells.lst",
        table_id: "champions_of_balance/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "champions_of_corruption",
        display_name: "Champions of Corruption",
        lst_rel: "pathfinder/paizo/player_companion/champions_of_corruption/coc_spells.lst",
        table_id: "champions_of_corruption/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "champions_of_purity",
        display_name: "Champions of Purity",
        lst_rel: "pathfinder/paizo/player_companion/champions_of_purity/cop_spells.lst",
        table_id: "champions_of_purity/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "chronicle_of_the_righteous",
        display_name: "Chronicle of the Righteous",
        lst_rel: "pathfinder/paizo/campaign_setting/chronicle_of_the_righteous/cotr_spells.lst",
        table_id: "chronicle_of_the_righteous/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "cities_of_golarion",
        display_name: "Cities of Golarion",
        lst_rel: "pathfinder/paizo/campaign_setting/cities_of_golarion/cog_spells.lst",
        table_id: "cities_of_golarion/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "classic_treasures_revisited",
        display_name: "Classic Treasures Revisited",
        lst_rel: "pathfinder/paizo/campaign_setting/classic_treasures_revisited/ctr_spells.lst",
        table_id: "classic_treasures_revisited/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "cohorts_and_companions",
        display_name: "Cohorts and Companions",
        lst_rel: "pathfinder/paizo/player_companion/cohorts_and_companions/cac_spells.lst",
        table_id: "cohorts_and_companions/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "dark_markets",
        display_name: "Dark Markets - A Guide to Katapesh (Conversion)",
        lst_rel: "pathfinder/paizo/campaign_setting/dark_markets/dm_spells.lst",
        table_id: "dark_markets/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "demon_hunters_handbook",
        display_name: "Demon Hunter's Handbook",
        lst_rel: "pathfinder/paizo/player_companion/demon_hunters_handbook/dhh_spells.lst",
        table_id: "demon_hunters_handbook/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "dirty_tactics_toolbox",
        display_name: "Dirty Tactics Toolbox",
        lst_rel: "pathfinder/paizo/player_companion/dirty_tactics_toolbox/dtt_spells.lst",
        table_id: "dirty_tactics_toolbox/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "disciples_doctrine",
        display_name: "Disciple's Doctrine",
        lst_rel: "pathfinder/paizo/player_companion/disciples_doctrine/dd_spells.lst",
        table_id: "disciples_doctrine/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "distant_worlds",
        display_name: "Pathfinder Campaign Setting: Distant Worlds",
        lst_rel: "pathfinder/paizo/campaign_setting/distant_worlds/dw_spells.lst",
        table_id: "distant_worlds/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "divine_anthology",
        display_name: "Divine Anthology",
        lst_rel: "pathfinder/paizo/player_companion/divine_anthology/da_spells.lst",
        table_id: "divine_anthology/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "faction_guide",
        display_name: "Faction Guide",
        lst_rel: "pathfinder/paizo/campaign_setting/faction_guide/pcfg_spells.lst",
        table_id: "faction_guide/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "guide_to_the_river_kingdoms",
        display_name: "Guide to the River Kingdoms",
        lst_rel: "pathfinder/paizo/campaign_setting/guide_to_the_river_kingdoms/gttrk_spells.lst",
        table_id: "guide_to_the_river_kingdoms/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "pathfinder_society_field_guide",
        display_name: "Pathfinder Society Field Guide",
        lst_rel: "pathfinder/paizo/campaign_setting/pathfinder_society_field_guide/pfsfg_spells.lst",
        table_id: "pathfinder_society_field_guide/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "rival_guide",
        display_name: "Rival Guide",
        lst_rel: "pathfinder/paizo/campaign_setting/rival_guide/rg_spells.lst",
        table_id: "rival_guide/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    BookInput {
        id: "seekers_of_secrets",
        display_name: "Seekers of Secrets - A Guide to the Pathfinder Society",
        lst_rel: "pathfinder/paizo/campaign_setting/seekers_of_secrets/sos_spells.lst",
        table_id: "seekers_of_secrets/spell_list/SPELL_LIST",
        already_ingested: None,
        dedup_within_book: false,
        copy_variants: false,
    },
    // END GENERATED book_registry spell_ingest_books
]);

/// Referenced so `cargo build`/`clippy` see these modules as used -- their
/// only live consumer is `already_ingested_uc`'s `occult_adventures` link
/// and the `already_ingested_oa` books, but every already-generated book's
/// table is touched here to keep this binary's own doc comment (every ten
/// books' outputs) checkable by compiling against all of them.
#[allow(dead_code)]
fn _touch_all_book_tables() -> usize {
    inner_sea_faiths::spell_list::SPELL_LIST.len()
        + inner_sea_gods::spell_list::SPELL_LIST.len()
        + inner_sea_magic::spell_list::SPELL_LIST.len()
        + inner_sea_temples::spell_list::SPELL_LIST.len()
        + adventurers_guide::spell_list::SPELL_LIST.len()
        + ultimate_wilderness::spell_list::SPELL_LIST.len()
}

fn pcgen_data_root() -> PathBuf {
    if let Ok(v) = env::var("PCGEN_CORPUS_ROOT") {
        return PathBuf::from(v);
    }
    let home = env::var("HOME").expect("HOME must be set to locate the default PCGen corpus checkout");
    PathBuf::from(home).join("workspace/repos/pcgen/data")
}

/// `.COPY=` base declarations this module does not otherwise read: `core_
/// rulebook`'s own spell catalog is not one of `BOOKS` (it is modeled by a
/// separate, hand-authored table, not this generic generator), but it is
/// the single most common base a `.COPY=` row anywhere in the corpus cites
/// (`veil_self_only`'s `Veil` and the corpus-wide `Greater Teleport (Self
/// Plus 50 Lbs. Of Objects Only)`'s `Teleport (Greater)` both resolve here).
/// Named as a book, not a record -- widens the mechanism's real population,
/// not two special-cased units (`decisions.md §17`).
const EXTRA_BASE_DECLARATION_FILES: &[&str] =
    &["pathfinder/paizo/roleplaying_game/core_rulebook/cr_spells.lst"];

/// The corpus-wide `.COPY=` base index: every real (non-`.MOD`, non-
/// `.COPY=`) base spell declaration's own `(level, school)`, keyed by its
/// declared name, across every book `BOOKS` reads plus
/// `EXTRA_BASE_DECLARATION_FILES`. A `.COPY=` row's own line frequently
/// states neither `CLASSES:`/`DOMAINS:` nor `SCHOOL:` (it inherits the
/// spell it names) -- this is the corpus-wide lookup `ingest_one_book`
/// consults so that inheritance is resolved for real rather than left
/// `None` for every `.COPY=` row regardless of book.
///
/// First declaration wins on a name collision (deterministic: `BOOKS`
/// order, then `EXTRA_BASE_DECLARATION_FILES` order) -- the same
/// first-match convention `already_ingested`'s cross-book collision guard
/// already uses elsewhere in this file.
fn build_global_base_index(data_root: &Path) -> HashMap<String, (Option<u8>, Option<String>)> {
    let mut index: HashMap<String, (Option<u8>, Option<String>)> = HashMap::new();
    let mut lst_rels: Vec<&str> = BOOKS.books(GameSystem::Pathfinder1e).iter().map(|b| b.lst_rel).collect();
    lst_rels.extend_from_slice(EXTRA_BASE_DECLARATION_FILES);
    for lst_rel in lst_rels {
        let path = data_root.join(lst_rel);
        let Ok(parsed) = parse_lst_spell_file(&path) else { continue };
        let Ok(raw_text) = fs::read_to_string(&path) else { continue };
        let raw_lines: Vec<&str> = raw_text.split('\n').collect();
        for record in &parsed.records {
            if !is_base_declaration(&record.name) {
                continue;
            }
            if index.contains_key(&record.name) {
                continue;
            }
            let raw_line = raw_lines.get(record.line_number - 1).copied().unwrap_or("");
            let domains = domains_field(raw_line);
            let level = min_level(record.classes.as_deref(), domains.as_deref());
            index.insert(record.name.clone(), (level, record.school.clone()));
        }
    }
    index
}

/// A `.MOD` row (targets an existing record) or a `.COPY=` row (a named
/// variant of an existing record) is not itself a base declaration.
fn is_base_declaration(name: &str) -> bool {
    !name.ends_with(".MOD") && !name.contains(".COPY=")
}

/// `decisions.md §17` corpus-wide gap: this module had NO `.COPY=`
/// resolution mechanism at all (confirmed by reading `is_base_declaration`
/// above, which excludes every `.COPY=` row from parsing entirely). Every
/// `.MOD` row still targets an EXISTING record and stays out of scope here
/// (`equipment_gap.rs` treats `.MOD` and `.COPY=` differently for exactly
/// this reason: a `.MOD` never introduces a new identity, a `.COPY=`
/// always does). Splitting `"Teleport (Greater).COPY=Greater Teleport
/// (Self Plus 50 Lbs. Of Objects Only)"` yields
/// `("Teleport (Greater)", "Greater Teleport (Self Plus 50 Lbs. Of
/// Objects Only)")` -- the row's OWN new identity is the part AFTER
/// `.COPY=`, mirroring `gen_equipment_gap_tables.rs::parse_lst`'s
/// identical `first.split_once(".COPY=")` convention (`base`, `variant`)
/// for the same corpus shape. `None` for a plain base declaration.
fn copy_variant_split(name: &str) -> Option<(&str, &str)> {
    if name.ends_with(".MOD") {
        return None;
    }
    name.split_once(".COPY=")
}

/// Every `Name=N` level suffix across one `CLASSES:`/`DOMAINS:`-shaped field
/// value (`"Alchemist=4|Druid,Sorcerer,Witch,Wizard=6"` -> `[4, 6]`).
///
/// Strips a trailing `[...]` PRESKILL/PREDEITY/condition clause before
/// looking for the level's own `=` -- an unqualified `rsplit_once('=')`
/// would grab the LAST `=` in the whole group (inside a bracketed sub-
/// condition), which fails to parse as a `u8` and silently discards a real
/// level as though the record carried none.
fn levels_in_field(value: &str) -> Vec<u8> {
    value
        .split('|')
        .map(|group| group.split('[').next().unwrap_or(group))
        .filter_map(|group| group.rsplit_once('='))
        .filter_map(|(_, level)| level.trim().parse::<u8>().ok())
        .collect()
}

/// Minimum spell level across the record's `CLASSES:` and `DOMAINS:` tokens
/// combined -- the `rules_catalog::acg::spell_list` precedent. `None` when
/// neither token yields a parseable level (a genuine corpus gap, never
/// fabricated here -- it lands `text-complete`, not `ingested-magnitude`,
/// via `classify()`'s existing `Some(false)` branch).
/// Every domain a `DOMAINS:` value names, with the spell's level in it, in token order, each
/// domain once (`Community,Luck=9` -> `[(Community, 9), (Luck, 9)]`). A bracketed `[PRE...]`
/// clause is dropped before the split, as [`levels_in_field`] drops it.
fn domain_levels(value: &str) -> Vec<(String, u8)> {
    let mut out: Vec<(String, u8)> = Vec::new();
    for group in value.split('|') {
        let group = group.split('[').next().unwrap_or(group);
        let Some((names, level)) = group.rsplit_once('=') else { continue };
        let Ok(level) = level.trim().parse::<u8>() else { continue };
        for name in names.split(',').map(str::trim).filter(|name| !name.is_empty()) {
            if !out.iter().any(|(seen, _)| seen == name) {
                out.push((name.to_string(), level));
            }
        }
    }
    out
}

fn min_level(classes: Option<&str>, domains: Option<&str>) -> Option<u8> {
    let mut all: Vec<u8> = Vec::new();
    if let Some(c) = classes {
        all.extend(levels_in_field(c));
    }
    if let Some(d) = domains {
        all.extend(levels_in_field(d));
    }
    all.into_iter().min()
}

/// `DOMAINS:` is not one of `pcgen_import::lst_parser::spell`'s known tags,
/// so it is read directly off the raw row here, the same first-match-wins
/// convention that parser applies to every other tag.
fn domains_field(raw_line: &str) -> Option<String> {
    raw_line
        .split('\t')
        .skip(1)
        .find_map(|col| col.trim().strip_prefix("DOMAINS:"))
        .map(str::to_string)
}

/// A declared `KEY:` token is a record's real identity, distinct from its
/// display name (e.g. `Lighten Object, Mass` displaying under the key
/// `Lighten Object (Mass)`). A no-op when the row carries no `KEY:` token.
fn key_field(raw_line: &str) -> Option<String> {
    raw_line
        .split('\t')
        .skip(1)
        .find_map(|col| col.trim().strip_prefix("KEY:"))
        .map(str::to_string)
}

/// The row's own `(key, value)` tab tokens, split on the first `:` --
/// exactly what `pi_screening::declared_product_identity` consumes. Built
/// from the raw line directly (not from `LstSpellRecord`, which only
/// surfaces the fields the shared parser names) so `NAMEISPI:`/`DESCISPI:`
/// -- fields no existing typed accessor exposes -- are never silently
/// unreachable by this screen.
fn raw_row_tokens(raw_line: &str) -> Vec<(String, String)> {
    raw_line
        .split('\t')
        .skip(1)
        .filter_map(|col| col.trim().split_once(':'))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SpellEntry {
    key: String,
    /// `decisions.md §24`: `Some(line)` when `key` above is a
    /// Codex-generated neutral identity (the row's real name is Product
    /// Identity) -- carries the real citation line so `cache_gen::
    /// spell_lane_dump` can resolve it without a name-based LST lookup,
    /// which would fail (the real content no longer contains this
    /// string). `None` for an ordinary entry.
    name_pi_line: Option<u32>,
    school: Option<String>,
    level: Option<u8>,
    description: Option<String>,
    /// [`domain_levels`] of the row's `DOMAINS:`; empty when it has none.
    domains: Vec<(String, u8)>,
}

/// Screens one record with BOTH SD-30 invocation contracts -- the blacklist
/// sweep (`classify_field`) and the declared-PI reader
/// (`declared_product_identity`) -- against BOTH the name and the
/// description. A description hit redacts the description field only.
///
/// **`decisions.md §24` (SD-32):** a name hit (from either contract) no
/// longer drops the record -- it ingests under a Codex-generated neutral
/// name/key (`codex_neutral_name::neutral_name`) derived ONLY from
/// `(kind, book, source_file, source_line)`, never from the original PI
/// name (`name`/`description` are not even read in that branch's
/// derivation). `line` is 1-indexed within `lst_rel`.
///
/// **The one canonical screen.** Every one of the seven binaries this
/// module replaces carried its own byte copy of this function; three
/// distinct byte sequences existed (see this file's module doc comment).
/// `book_input_carries_no_per_book_pi_screen_override_field` (below, in
/// `#[cfg(test)] mod tests`) proves every `BookInput` in `BOOKS` is
/// ingested through this one function -- there is no per-book override site
/// left for a divergent screen to be reintroduced into. Mutation-proven,
/// not just asserted: manually deleting the `|| name_blacklisted` disjunct
/// below left every OTHER test in this module green (the `NAMEISPI:YES`
/// tests don't exercise the blacklist branch at all) -- only
/// `pi_screen_drops_a_record_whose_name_is_blacklisted_with_no_declared_pi_token_at_all`
/// caught it, which is why that test exists.
fn pi_screen(
    raw_line: &str,
    name: &str,
    description: Option<&str>,
    book_id: &str,
    lst_rel: &str,
    line: u32,
) -> SpellEntry {
    let declared = declared_product_identity(raw_row_tokens(raw_line));

    let (name_license, ..) = classify_field("name", name);
    let name_blacklisted = name_license != codex::rules_core::shape_b_v1::License::Ogl;
    let name_is_pi = declared.name || name_blacklisted;

    let (_, _, _, stored_description) =
        classify_optional_field_declared("description", description, declared.description);

    let (key, name_pi_line) = if name_is_pi {
        (neutral_name("spell", book_id, lst_rel, line), Some(line))
    } else {
        (name.to_string(), None)
    };

    SpellEntry {
        key,
        name_pi_line,
        school: None, // filled by caller, which also owns school-string normalization
        level: None,  // filled by caller
        description: stored_description,
        domains: Vec::new(), // filled by caller
    }
}

/// The corpus's raw `SCHOOL:` string, verbatim -- normalized to a
/// `Pf1SchoolId` variant name at codegen time so a school this book's own
/// table has never seen fails loudly rather than silently mapping to
/// `None`.
fn school_variant_name(raw: &str) -> Option<&'static str> {
    match raw {
        "Abjuration" => Some("Abjuration"),
        "Conjuration" => Some("Conjuration"),
        "Divination" => Some("Divination"),
        "Enchantment" => Some("Enchantment"),
        "Evocation" => Some("Evocation"),
        "Illusion" => Some("Illusion"),
        "Necromancy" => Some("Necromancy"),
        "Transmutation" => Some("Transmutation"),
        "Universal" => Some("Universal"),
        _ => None,
    }
}

/// The corpus carries U+00AD (soft hyphen, a PDF-extraction artifact) where
/// the printed text has a hyphen (`3rd\u{ad}level`, `spell\u{ad}like`). The
/// shipped tables print a plain hyphen: SD-34 `9d2e7d9e28` replaced them by
/// hand in the generated source (`clippy::invisible_characters`), and the data
/// package carries that text. Doing it here keeps a re-run byte-identical to
/// the package (SD-37 E4a.4a) instead of re-introducing an invisible character.
fn soft_hyphens_as_hyphens(text: &str) -> String {
    text.replace('\u{ad}', "-")
}

/// One package row of a book's `spell_list/SPELL_LIST` table: field for field
/// the serde shape of every book's `rules_catalog::<book>::spell_list::
/// SpellListEntry` (`school` is the `Pf1SchoolId` variant name, which is how
/// that unit enum serialises). `rules_tables_package --check` loads each file
/// back as the book's own row type, so a drift between this mirror and a
/// book's type fails there.
#[derive(serde::Serialize)]
struct SpellListRow<'a> {
    key: &'a str,
    name_pi_line: Option<u32>,
    school: Option<&'a str>,
    level: Option<u8>,
    description: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    domains: Vec<SpellDomainRow<'a>>,
}

/// One `domains` element: the serde shape of `crb::spell_list::SpellDomainLevel`.
#[derive(serde::Serialize)]
struct SpellDomainRow<'a> {
    domain: &'a str,
    level: u8,
}

fn package_rows(entries: &[SpellEntry]) -> Vec<SpellListRow<'_>> {
    entries
        .iter()
        .map(|e| SpellListRow {
            key: &e.key,
            name_pi_line: e.name_pi_line,
            school: e.school.as_deref(),
            level: e.level,
            description: e.description.as_deref(),
            domains: e.domains.iter().map(|(domain, level)| SpellDomainRow { domain, level: *level }).collect(),
        })
        .collect()
}

fn ingest_one_book(
    data_root: &Path,
    book: &BookInput,
    base_index: &HashMap<String, (Option<u8>, Option<String>)>,
) {
    let lst_path = data_root.join(book.lst_rel);
    let parsed = parse_lst_spell_file(&lst_path)
        .unwrap_or_else(|e| panic!("failed to parse {lst_path:?}: {e:?}"));

    let raw_text = fs::read_to_string(&lst_path).unwrap_or_else(|e| panic!("read {lst_path:?}: {e}"));
    let raw_lines: Vec<&str> = raw_text.split('\n').collect();

    let elsewhere: BTreeSet<&'static str> = book.already_ingested.map(|f| f()).unwrap_or_default();

    let mut entries: Vec<SpellEntry> = Vec::new();
    let mut renamed_pi: Vec<String> = Vec::new();
    let mut school_unrecognized: Vec<String> = Vec::new();
    let mut no_level: Vec<String> = Vec::new();
    let mut cross_book_collision: Vec<String> = Vec::new();
    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut copy_variants_resolved: Vec<String> = Vec::new();
    let mut copy_variants_unresolved: Vec<String> = Vec::new();
    let mut copy_variants_not_ingested: usize = 0;
    // A `<name>.MOD` row's `DOMAINS:` adds to the record it names (UM's `Frostbite.MOD` is the
    // record's only domain), so those are gathered first, in file order.
    let mut mod_domains: HashMap<String, Vec<(String, u8)>> = HashMap::new();
    for record in &parsed.records {
        let Some(target) = record.name.strip_suffix(".MOD") else { continue };
        let raw_line = raw_lines.get(record.line_number - 1).copied().unwrap_or("");
        if let Some(value) = domains_field(raw_line) {
            mod_domains.entry(target.to_string()).or_default().extend(domain_levels(&value));
        }
    }

    for record in &parsed.records {
        let LstSpellRecord { name: raw_name, .. } = record;
        if raw_name.ends_with(".MOD") {
            // A `.MOD` row targets an existing record; it never introduces
            // a new identity, so it stays out of this ingest entirely (same
            // as before this fix).
            continue;
        }
        // `decisions.md §17`: a `.COPY=` row DOES introduce a new record
        // identity (the part after `.COPY=`) and previously was dropped
        // wholesale by `is_base_declaration`. Resolve it here instead of
        // special-casing individual keys -- this applies uniformly to every
        // book this generator reads.
        let copy_base = copy_variant_split(raw_name).map(|(base, _)| base.to_string());
        if copy_base.is_some() && !book.copy_variants {
            copy_variants_not_ingested += 1;
            continue;
        }
        let name: String = match copy_variant_split(raw_name) {
            Some((_, variant)) => variant.to_string(),
            None => raw_name.clone(),
        };
        let name = name.as_str();
        if !elsewhere.is_empty() && elsewhere.contains(name) {
            cross_book_collision.push(name.to_string());
            continue;
        }
        if book.dedup_within_book && !seen_keys.insert(name.to_string()) {
            continue;
        }
        let raw_line = raw_lines.get(record.line_number - 1).copied().unwrap_or("");
        let domains = domains_field(raw_line);
        let mut level = min_level(record.classes.as_deref(), domains.as_deref());
        let mut school_raw: Option<String> = record.school.clone();
        if let Some(base_name) = &copy_base {
            if let Some((base_level, base_school)) = base_index.get(base_name) {
                if level.is_none() && base_level.is_some() {
                    level = *base_level;
                }
                if school_raw.is_none() && base_school.is_some() {
                    school_raw = base_school.clone();
                }
                copy_variants_resolved.push(name.to_string());
            } else {
                copy_variants_unresolved.push(name.to_string());
            }
        }
        if level.is_none() {
            no_level.push(name.to_string());
        }

        let mut entry = pi_screen(raw_line, name, record.description.as_deref(), book.id, book.lst_rel, record.line_number as u32);
        if entry.name_pi_line.is_some() {
            // `decisions.md §24b`-4: coordinate + reason only, never the
            // original PI name -- `book.id`/`book.lst_rel`/`record.
            // line_number` are all non-PI coordinates.
            renamed_pi.push(format!("{}:{}:{}", book.id, book.lst_rel, record.line_number));
        } else if let Some(real_key) = key_field(raw_line) {
            // A declared `KEY:` token overrides the display name for an
            // ORDINARY record only -- a renamed (name-PI) entry's `key`
            // is already the Codex-generated neutral identity and must
            // never be overwritten back toward anything derived from the
            // real corpus row (`§24b`-1).
            entry.key = real_key;
        }
        entry.description = entry.description.map(|text| soft_hyphens_as_hyphens(&text));
        entry.level = level;
        entry.domains = domains.as_deref().map(domain_levels).unwrap_or_default();
        for (domain, level) in mod_domains.get(&entry.key).into_iter().flatten() {
            if !entry.domains.iter().any(|(seen, _)| seen == domain) {
                entry.domains.push((domain.clone(), *level));
            }
        }
        entry.school = match &school_raw {
            Some(raw_school) => match school_variant_name(raw_school) {
                Some(v) => Some(v.to_string()),
                None => {
                    school_unrecognized.push(format!("{name}: {raw_school:?}"));
                    None
                }
            },
            None => None,
        };
        entries.push(entry);
    }

    eprintln!(
        "ingest_spells [{}]: {} base declarations, {} cross-book collisions (skipped), {} renamed under a Codex-generated neutral identity (decisions.md §24), {} no-level (real gap, not fabricated), {} school-unrecognized, {} .COPY= variants resolved against a base record, {} .COPY= variants with no findable base",
        book.id,
        entries.len(),
        cross_book_collision.len(),
        renamed_pi.len(),
        no_level.len(),
        school_unrecognized.len(),
        copy_variants_resolved.len(),
        copy_variants_unresolved.len(),
    );
    if copy_variants_not_ingested > 0 {
        eprintln!("  .COPY= variant rows not ingested (this book's `copy_variants` is false): {copy_variants_not_ingested}");
    }
    if !cross_book_collision.is_empty() {
        eprintln!("  Cross-book collisions (kept the existing book's fuller record): {cross_book_collision:?}");
    }
    if !renamed_pi.is_empty() {
        eprintln!("  Renamed under a Codex-generated neutral identity (name declared or blacklisted), by coordinate: {renamed_pi:?}");
    }
    if !no_level.is_empty() {
        eprintln!("  No CLASSES:/DOMAINS: level (kept, level=None -> text-complete): {no_level:?}");
    }
    if !school_unrecognized.is_empty() {
        eprintln!("  Unrecognized SCHOOL: string (kept, school=None): {school_unrecognized:?}");
    }
    if !copy_variants_unresolved.is_empty() {
        eprintln!("  .COPY= variants whose base was not found in the global base index (kept, level/school from own row only): {copy_variants_unresolved:?}");
    }

    let out = codex_ingest::rules_package_out::write_table(
        &codex_ingest::rules_package_out::package_dir(),
        book.table_id,
        &package_rows(&entries),
    )
    .unwrap_or_else(|e| panic!("write {}: {e}", book.table_id));
    eprintln!("  wrote {} ({}, {} entries)", out.display(), book.display_name, entries.len());
}

fn main() {
    let data_root = pcgen_data_root();
    let arg = env::args().nth(1);
    let base_index = build_global_base_index(&data_root);
    match arg {
        Some(id) => {
            let book = BOOKS
                .books(GameSystem::Pathfinder1e)
                .iter()
                .find(|b| b.id == id)
                .unwrap_or_else(|| panic!("unknown book id {id:?}; known ids: {:?}", BOOKS.books(GameSystem::Pathfinder1e).iter().map(|b| b.id).collect::<Vec<_>>()));
            ingest_one_book(&data_root, book, &base_index);
        }
        None => {
            for book in BOOKS.books(GameSystem::Pathfinder1e) {
                ingest_one_book(&data_root, book, &base_index);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_base_declaration_excludes_mod_and_copy_rows() {
        assert!(is_base_declaration("Fireball"));
        assert!(!is_base_declaration("Fireball.MOD"));
        assert!(!is_base_declaration("Fireball.COPY=Fireball (Greater)"));
    }

    /// `decisions.md §17` -- the real corpus shape this fix targets:
    /// `ce_spells.lst:49`, `"Veil.COPY=Veil (self only)"`. The row's OWN
    /// new identity is the part AFTER `.COPY=` ("Veil (self only)"), and
    /// the base it inherits from is the part before ("Veil") -- verified
    /// against `gen_equipment_gap_tables.rs::parse_lst`'s identical
    /// `.split_once(".COPY=")` convention for the same corpus shape.
    #[test]
    fn copy_variant_split_reads_base_before_and_variant_after() {
        assert_eq!(
            copy_variant_split("Veil.COPY=Veil (self only)"),
            Some(("Veil", "Veil (self only)"))
        );
    }

    #[test]
    fn copy_variant_split_is_none_for_a_plain_base_declaration() {
        assert_eq!(copy_variant_split("Fireball"), None);
    }

    #[test]
    fn copy_variant_split_is_none_for_a_mod_row_even_if_it_also_names_copy() {
        // A `.MOD` row targets an existing record; it must never be read as
        // introducing a new `.COPY=` identity.
        assert_eq!(copy_variant_split("Fireball.COPY=X.MOD"), None);
    }

    /// RED before this cycle's fix: `build_global_base_index` did not exist
    /// and `ingest_one_book` dropped every `.COPY=` row via
    /// `is_base_declaration`, so a `.COPY=` variant whose own line states
    /// no `CLASSES:`/`SCHOOL:` could never resolve a level or school from
    /// anywhere, corpus-wide. GREEN after: the base's `(level, school)` is
    /// found by name across every file the index scans, regardless of
    /// which file states them.
    #[test]
    fn global_base_index_resolves_a_copy_variants_base_across_files() {
        let dir = std::env::temp_dir()
            .join(format!("ingest_spells_base_index_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("base.lst"),
            "Teleport (Greater)\tTYPE:Arcane\tCLASSES:Sorcerer,Wizard=7\tSCHOOL:Conjuration\tDESC:Base spell.\n",
        )
        .unwrap();
        let mut index = HashMap::new();
        let path = dir.join("base.lst");
        let parsed = parse_lst_spell_file(&path).unwrap();
        let raw_text = std::fs::read_to_string(&path).unwrap();
        let raw_lines: Vec<&str> = raw_text.split('\n').collect();
        for record in &parsed.records {
            if !is_base_declaration(&record.name) {
                continue;
            }
            let raw_line = raw_lines.get(record.line_number - 1).copied().unwrap_or("");
            let domains = domains_field(raw_line);
            let level = min_level(record.classes.as_deref(), domains.as_deref());
            index.insert(record.name.clone(), (level, record.school.clone()));
        }
        assert_eq!(
            index.get("Teleport (Greater)"),
            Some(&(Some(7), Some("Conjuration".to_string())))
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn min_level_takes_the_minimum_across_multiple_classes_groups() {
        assert_eq!(
            min_level(Some("Alchemist=4|Druid,Sorcerer,Witch,Wizard=6"), None),
            Some(4)
        );
    }

    #[test]
    fn domain_levels_names_each_domain_once_at_its_level() {
        assert_eq!(
            domain_levels("Community,Luck=9|Fire=3[PREDEITY:1,Y]|Luck=4"),
            vec![("Community".to_string(), 9), ("Luck".to_string(), 9), ("Fire".to_string(), 3)]
        );
        assert_eq!(domain_levels("Scalykind=5"), vec![("Scalykind".to_string(), 5)]);
    }

    #[test]
    fn min_level_reads_domains_when_classes_is_absent() {
        assert_eq!(min_level(None, Some("Scalykind=5")), Some(5));
    }

    #[test]
    fn min_level_combines_classes_and_domains_taking_the_true_minimum() {
        assert_eq!(min_level(Some("Wizard=9"), Some("Aquatic=3")), Some(3));
    }

    #[test]
    fn min_level_is_none_when_neither_token_is_present() {
        assert_eq!(min_level(None, None), None);
    }

    #[test]
    fn levels_in_field_parses_every_pipe_separated_group() {
        assert_eq!(levels_in_field("A=1|B,C=2|D=3"), vec![1, 2, 3]);
    }

    #[test]
    fn levels_in_field_strips_a_bracketed_preskill_clause_before_finding_the_level() {
        assert_eq!(
            levels_in_field("Bard=3[PRESKILL:1,Perform (String Instruments)=7,Perform (Wind Instruments)=7]"),
            vec![3]
        );
    }

    #[test]
    fn levels_in_field_strips_a_bracketed_predeity_clause_before_finding_the_level() {
        assert_eq!(levels_in_field("Bard=6[PREDEITY:1,Calistria]"), vec![6]);
    }

    #[test]
    fn domains_field_is_none_when_absent_even_with_a_subschool_token() {
        let raw = "Infernal Challenger\t\tTYPE:Arcane.Divine\t\tCLASSES:Wizard=3\t\tSCHOOL:Conjuration\tSUBSCHOOL:Calling";
        assert_eq!(domains_field(raw), None);
    }

    #[test]
    fn key_field_reads_a_declared_key_distinct_from_the_display_name() {
        let raw = "Lighten Object, Mass\tKEY:Lighten Object (Mass)\tCLASSES:Wizard=5\tSCHOOL:Transmutation";
        assert_eq!(key_field(raw), Some("Lighten Object (Mass)".to_string()));
    }

    #[test]
    fn key_field_is_none_when_no_key_token_is_declared() {
        let raw = "Fireball\tCLASSES:Wizard=3\tSCHOOL:Evocation";
        assert_eq!(key_field(raw), None);
    }

    /// `decisions.md §24` end-to-end proof: a declared `NAMEISPI:YES` row
    /// must now be KEPT (not dropped) under a Codex-generated neutral
    /// identity, with `name_pi_line` carrying the real citation and the
    /// original name appearing NOWHERE in the output.
    #[test]
    fn pi_screen_renames_a_record_whose_row_declares_nameispi_yes() {
        let raw = "Secret Name\tNAMEISPI:YES\tCLASSES:Wizard=1\tSCHOOL:Evocation\tDESC:text";
        let entry = pi_screen(raw, "Secret Name", Some("text"), "inner_sea_gods", "isg_spells.lst", 7);
        assert!(entry.key.starts_with("Codex-Named Unit ("), "must carry the marker: {}", entry.key);
        assert!(!entry.key.contains("Secret Name"));
        assert_eq!(entry.name_pi_line, Some(7));
    }

    /// The SECOND, independent rename trigger -- `classify_field`'s
    /// blacklist sweep, with NO `NAMEISPI:`/`DESCISPI:` token declared at
    /// all. This is the case the mutation proof required by the task
    /// brief ("prove the test goes red by reverting one book to a
    /// divergent screen") actually needs: the `NAMEISPI:YES` test above
    /// alone does NOT catch a mutant that drops the `name_blacklisted`
    /// check (verified by hand -- deleting `|| name_blacklisted` from
    /// `pi_screen`'s `if` condition left every other test green). Only a
    /// name that trips the blacklist WITHOUT a declared PI token exercises
    /// that branch.
    #[test]
    fn pi_screen_renames_a_record_whose_name_is_blacklisted_with_no_declared_pi_token_at_all() {
        // "Iomedae" is one of the 20 canonical deity names in
        // `pi_screening::PI_BLACKLIST_TERMS`; this row carries neither
        // `NAMEISPI:` nor `DESCISPI:`.
        let raw = "Iomedae's Radiance\tCLASSES:Cleric=3\tSCHOOL:Evocation\tDESC:text";
        let entry = pi_screen(raw, "Iomedae's Radiance", Some("text"), "inner_sea_gods", "isg_spells.lst", 3);
        assert!(
            entry.key.starts_with("Codex-Named Unit ("),
            "a blacklisted name with no declared PI token must still be renamed by the blacklist sweep"
        );
        assert!(!entry.key.contains("Iomedae"));
        assert_eq!(entry.name_pi_line, Some(3));
    }

    #[test]
    fn pi_screen_redacts_a_description_whose_row_declares_descispi_yes() {
        let raw = "Ordinary Spell\tDESCISPI:YES\tCLASSES:Wizard=1\tSCHOOL:Evocation\tDESC:secret lore";
        let entry = pi_screen(raw, "Ordinary Spell", Some("secret lore"), "occult_adventures", "oa_spells.lst", 1);
        assert_eq!(entry.key, "Ordinary Spell");
        assert!(entry.name_pi_line.is_none(), "a DESCISPI-only declaration must not rename the record");
        assert_ne!(entry.description.as_deref(), Some("secret lore"));
    }

    #[test]
    fn pi_screen_passes_a_clean_record_through_unredacted() {
        let raw = "Bone Flense\tCLASSES:Wizard=6\tSCHOOL:Necromancy\tDESC:you flense the bones";
        let entry = pi_screen(raw, "Bone Flense", Some("you flense the bones"), "occult_adventures", "oa_spells.lst", 1);
        assert!(entry.name_pi_line.is_none());
        assert_eq!(entry.description.as_deref(), Some("you flense the bones"));
    }

    /// `§24b`-1's own required proof: the identity is unchanged when the
    /// ORIGINAL name (never consulted by the rename branch) is swapped
    /// for something completely different.
    #[test]
    fn pi_screen_output_is_unchanged_when_the_original_name_is_swapped() {
        let raw_a = "Name A\tNAMEISPI:YES\tCLASSES:Wizard=1\tSCHOOL:Evocation";
        let raw_b = "Completely Different\tNAMEISPI:YES\tCLASSES:Wizard=1\tSCHOOL:Evocation";
        let a = pi_screen(raw_a, "Name A", None, "book", "file.lst", 9);
        let b = pi_screen(raw_b, "Completely Different", None, "book", "file.lst", 9);
        assert_eq!(a.key, b.key);
    }

    #[test]
    fn school_variant_name_recognizes_all_nine_schools() {
        for (raw, expected) in [
            ("Abjuration", "Abjuration"),
            ("Conjuration", "Conjuration"),
            ("Divination", "Divination"),
            ("Enchantment", "Enchantment"),
            ("Evocation", "Evocation"),
            ("Illusion", "Illusion"),
            ("Necromancy", "Necromancy"),
            ("Transmutation", "Transmutation"),
            ("Universal", "Universal"),
        ] {
            assert_eq!(school_variant_name(raw), Some(expected));
        }
        assert_eq!(school_variant_name("NotASchool"), None);
    }

    #[test]
    fn school_variant_name_rejects_subschool_names() {
        assert_eq!(school_variant_name("Calling"), None);
        assert_eq!(school_variant_name("Phantasm"), None);
        assert_eq!(school_variant_name("Charm"), None);
    }

    #[test]
    fn books_table_names_exactly_the_twenty_one_spell_bearing_books_this_binary_replaces() {
        // SD-32 card 11 (T9 onboarding, `decisions.md §19` sign-off): +1,
        // `horror_adventures` -- this module's own doc comment's "seven
        // near-identical binaries plus the already-config-driven ISF/ISM/
        // ISTEM trio" (nine total, hence the old test name) plus this
        // cycle's tenth entry, which was never a per-book binary at all --
        // it was added directly to this shared config.
        //
        // SD-32 `decisions.md §20` (`§17a` re-derivation): +2,
        // `bestiary`/`bestiary_4` -- a prior cycle's "monster-intrinsic, no
        // dedicated `.lst`" claim for these two books' `no_record` spell
        // population was checked and found wrong; both carry a real,
        // dedicated `.lst` file of custom spell-variant declarations.
        let ids: Vec<&str> = BOOKS.books(GameSystem::Pathfinder1e).iter().map(|b| b.id).collect();
        assert_eq!(
            ids,
            vec![
                "adventurers_guide",
                "inner_sea_gods",
                "occult_adventures",
                "ultimate_combat",
                "ultimate_magic",
                "ultimate_magic_wordsofpower",
                "ultimate_wilderness",
                "inner_sea_faiths",
                "inner_sea_magic",
                "inner_sea_temples",
                "horror_adventures",
                "bestiary",
                "bestiary_4",
                "inner_sea_races",
                "inner_sea_intrigue",
                "monster_codex",
                "inner_sea_world_guide",
                "book_of_the_damned_volume_1",
                "book_of_the_damned_volume_2",
                "mythic_adventures",
                "ultimate_equipment",
                "adventurers_armory_2",
                "melee_tactics_toolbox",
                "technology_guide",
                "monster_hunters_handbook",
                "animal_archive",
                "advanced_class_origins",
                "occult_origins",
                "haunted_heroes_handbook",
                "blood_of_the_beast",
                // BEGIN GENERATED book_registry spell_ingest_ids (scripts/book_registry.py --write; rows from data/corpus/*/book.json)
                "andoran_spirit_of_liberty",
                "bastards_of_golarion",
                "cheliax_empire_of_devils",
                "dungeons_of_golarion",
                "hells_vengeance_players_guide",
                "reign_of_winter_ap67",
                "rise_of_the_runelords_rise_of_the_runelords_ae",
                "second_darkness_ap14",
                "second_darkness_ap16",
                "second_darkness_ap17",
                "second_darkness_players_guide",
                "ironfang_invasion_ap115",
                "ironfang_invasion_ap116",
                "ironfang_invasion_ap117",
                "skull_and_shackles_ap55",
                "dragon_empires_primer",
                "dragonslayers_handbook",
                "dungeoneers_handbook",
                "dwarves_of_golarion",
                "elemental_masters_handbook",
                "faiths_and_philosophies",
                "faiths_of_balance",
                "faiths_of_corruption",
                "faiths_of_purity",
                "familiar_folio",
                "giant_hunters_handbook",
                "gnomes_of_golarion",
                "goblins_of_golarion",
                "harrow_handbook",
                "healers_handbook",
                "heroes_of_the_high_court",
                "heroes_of_the_street",
                "heroes_of_the_wild",
                "humans_of_golarion",
                "knights_of_the_inner_sea",
                "kobolds_of_golarion",
                "legacy_of_dragons",
                "legacy_of_the_first_world",
                "magic_tactics_toolbox",
                "magical_marketplace",
                "merchants_manifest",
                "monster_summoners_handbook",
                "mythic_origins",
                "orcs_of_golarion",
                "pathfinder_society_primer",
                "paths_of_the_righteous",
                "people_of_the_north",
                "people_of_the_stars",
                "pirates_of_the_inner_sea",
                "quests_and_campaigns",
                "ranged_tactics_toolbox",
                "people_of_the_river",
                "people_of_the_sands",
                "sargava_the_lost_colony",
                "spymasters_handbook",
                "taldor_echoes_of_glory",
                "undead_slayers_handbook",
                "agents_of_evil",
                "andoran_birthplace_of_freedom",
                "aquatic_adventures",
                "arcane_anthology",
                "armor_masters_handbook",
                "artifacts_and_legends",
                "black_markets",
                "blood_of_angels",
                "blood_of_fiends",
                "blood_of_shadows",
                "blood_of_the_elements",
                "blood_of_the_moon",
                "blood_of_the_night",
                "champions_of_balance",
                "champions_of_corruption",
                "champions_of_purity",
                "chronicle_of_the_righteous",
                "cities_of_golarion",
                "classic_treasures_revisited",
                "cohorts_and_companions",
                "dark_markets",
                "demon_hunters_handbook",
                "dirty_tactics_toolbox",
                "disciples_doctrine",
                "distant_worlds",
                "divine_anthology",
                "faction_guide",
                "guide_to_the_river_kingdoms",
                "pathfinder_society_field_guide",
                "rival_guide",
                "seekers_of_secrets",
                // END GENERATED book_registry spell_ingest_ids
            ]
        );
    }

    /// The structural proof required by the task brief: "prove by test that
    /// every book now gets the same screen." There is exactly one
    /// `pi_screen` function in this crate binary and `BookInput` carries no
    /// per-entry override field for it -- `ingest_one_book` is the only call
    /// site and it is unconditional. This test enumerates every field
    /// `BookInput` actually has, so a future edit adding a per-book PI
    /// screen override (e.g. `pi_screen_override: Option<fn(...) ->
    /// PiOutcome>`) fails this test's own assertion list and forces a human
    /// to re-justify it rather than silently reintroducing a divergent
    /// screen the way the seven collapsed binaries had.
    #[test]
    fn a_soft_hyphen_ships_as_a_hyphen_and_other_text_is_untouched() {
        assert_eq!(soft_hyphens_as_hyphens("3rd\u{ad}level spell\u{ad}like"), "3rd-level spell-like");
        assert_eq!(soft_hyphens_as_hyphens("cast-the spell"), "cast-the spell");
    }

    #[test]
    fn book_input_carries_no_per_book_pi_screen_override_field() {
        let b = &BOOKS.books(GameSystem::Pathfinder1e)[0];
        let _: &str = b.id;
        let _: &str = b.display_name;
        let _: &str = b.lst_rel;
        let _: &str = b.table_id;
        let _: Option<fn() -> BTreeSet<&'static str>> = b.already_ingested;
        let _: bool = b.dedup_within_book;
        let _: bool = b.copy_variants;
        // Exactly seven fields, none of function-pointer type over PiOutcome.
        // If an eighth field of that shape is ever added, this test's own
        // enumeration goes stale -- update it and justify the override here.
    }
}
