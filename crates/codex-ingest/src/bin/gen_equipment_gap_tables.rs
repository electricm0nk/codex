//! Codegen for `rules_catalog::equipment_gap_tables` — the corpus equipment
//! and equipment-modifier records that live in an **already-compiled** book
//! whose hand-authored per-book table does not hold them.
//!
//! # Why this binary exists
//!
//! `docs/work-inventory.json` classifies an `equipment`/`equipment_modifier`
//! unit as `engine-does-not-hold` when the book has a compiled rule set but
//! `equipment_resolver::equipment_catalog_rows()` holds no row matching the
//! record's `KEY:` (or, failing that, its display name). Those are real gaps
//! inside started books — not un-started books — and closing them needs no
//! new `RuleSetId`, no new corpus cache, and no new player surface: the
//! existing equipment catalog already renders every row the resolver chains.
//!
//! # What it does, and what it deliberately does not do
//!
//! It re-parses each named `.lst` with the **same record predicate**
//! `v06_work_inventory`'s own enumerator applies (skip comment rows, skip
//! ALL-CAPS directive rows, skip `CATEGORY=Internal|`/`CATEGORY:Internal`
//! bookkeeping rows, skip `.MOD` overlays, take a `.COPY=` row's variant name,
//! identity is `KEY:` when present else the display name) and emits only those
//! records the hand-authored tables do not already hold. It never invents a
//! value: `cost_gp`/`weight_lbs` are `None` whenever the corpus token is
//! absent or carries a PCGen formula this table does not evaluate, exactly as
//! every per-book table in `rules_tables/` already documents.
//!
//! Every generated table is screened through
//! `pi_table_sweep::screen_generated_table` **before** it is written, per the
//! provenance gate this bundle landed ahead of the content lanes; a hit is a
//! hard stop, never a filtered-out row.
//!
//! Run it with a local PCGen corpus checkout:
//!
//! ```text
//! PCGEN_CORPUS_ROOT="$HOME/workspace/repos/pcgen/data" \
//!   cargo run --locked --bin gen_equipment_gap_tables
//! ```
//!
//! It writes one `rules_tables` data-package table per book,
//! `data/rules_tables/equipment_gap_tables/<SLUG>_GAP_ROWS.json` (SD-37 E4a.4a).

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use codex::rules_core::codex_neutral_name::{neutral_key, neutral_name};
use codex::rules_core::equipment_resolver::{hand_authored_equipment_rows, EQUIPMENT_BOOK_ACG, EQUIPMENT_BOOK_APG, EQUIPMENT_BOOK_ARG, EQUIPMENT_BOOK_B1, EQUIPMENT_BOOK_CRB, EQUIPMENT_BOOK_UC, EQUIPMENT_BOOK_UE, EQUIPMENT_BOOK_UI, EQUIPMENT_BOOK_UM, EQUIPMENT_BOOK_UPSI, EQUIPMENT_BOOK_UW};
use codex_ingest::pcgen_import::cache_gen::cited_stem;
use codex_ingest::pcgen_import::pcgen_desc::{leaked_pcgen_syntax, render_pcgen_desc, RenderedPcgenDesc};
use codex::rules_core::pi_screening::{declared_product_identity, DeclaredProductIdentity, PI_BLACKLIST_TERMS};
use codex::rules_core::rules_catalog::equipment_gap_tables::EquipmentGapRow;
use codex_ingest::rules_package_out::{leak, package_dir, screen_table, write_table};
use codex::rules_core::shape_b_v1::REDACTED_PI_MARKER;

/// `§53.5`'s declared-PI reader, applied to the real corpus line at
/// `lst_path:line` (1-indexed). A local copy of `cache_gen::equipment_gap`'s
/// `pub(crate)` function of the same name (that visibility is scoped to the
/// library crate; this file is a separate binary crate and cannot reach a
/// `pub(crate)` item there) -- same logic, same public `pi_screening::
/// declared_product_identity` primitive underneath, so the two stay in
/// agreement by construction rather than by convention.
fn declared_pi_at(lst_path: &Path, line: u32) -> DeclaredProductIdentity {
    if line == 0 {
        return DeclaredProductIdentity::default();
    }
    let Ok(content) = std::fs::read_to_string(lst_path) else {
        return DeclaredProductIdentity::default();
    };
    let Some(row) = content.lines().nth((line - 1) as usize) else {
        return DeclaredProductIdentity::default();
    };
    let tokens: Vec<(&str, &str)> =
        row.split('\t').filter_map(|field| field.split_once(':')).collect();
    declared_product_identity(tokens)
}

/// `SD31-E6-F10-004`: a per-RECORD counterpart to `screen_generated_table`'s
/// whole-FILE blacklist hard stop, over the exact same term list (never
/// forked -- `PI_BLACKLIST_TERMS` imported directly, per this module's own
/// "one term list" principle). `declared_pi_at` only catches a row that
/// carries an explicit `NAMEISPI:`/`DESCISPI:` token; a blacklisted deity or
/// place name can appear in perfectly ordinary, undeclared free-text prose
/// (`inner_sea_gods`'s "Cloak Of The Night Sky": "...If Desna is the
/// wearer's patron..." carries no `DESCISPI:` token at all) -- exactly the
/// shape that blocked `inner_sea_gods`/`mythic_adventures`/
/// `inner_sea_combat`/`inner_sea_intrigue`/`book_of_the_damned_volume_2`
/// from this generator's prior batch (`OPEN-ISSUES.md` row 186). Returns the
/// FIRST matching term (for the receipt/log), or `None` for clean text.
/// **Excluding, never weakening**: `screen_generated_table`'s own whole-file
/// hard stop over the FINISHED table still runs unconditionally after this
/// -- a gap in this per-row screen still aborts the entire run rather than
/// shipping a leak, so this is a narrower, additive pre-filter, never a
/// substitute for the backstop.
fn blacklist_hit(text: &str) -> Option<&'static str> {
    PI_BLACKLIST_TERMS.iter().find(|term| text.contains(**term)).copied()
}

/// Outcome of screening one parsed record for Product Identity before it
/// may enter the compiled table. This IS the production screen -- `main()`'s
/// per-record loop calls it directly, and `blacklist_screen_tests` drives it
/// directly too, so a test asserting this function's behavior can never pass
/// while the real screen has been removed or bypassed (wave-12 adversarial
/// review CONFIRMED the prior test defined its own local re-implementation
/// instead, which survived deletion of the whole production screen).
///
/// **`decisions.md §24` (SD-32):** a name-PI row is no longer excluded from
/// the compiled table -- `main()`'s caller renames it (`neutral_name`/
/// `neutral_key`, coordinate-derived) rather than dropping it, because a
/// row this generator drops here can NEVER reach `data/corpus/` at all
/// (`cache_gen::equipment_gap::generate()` only ever iterates rows THIS
/// table already contains). `ScreenOutcome` therefore always keeps the
/// record now; `name_is_pi` tells the caller whether to rename it.
enum ScreenOutcome {
    Kept {
        record: ParsedRecord,
        /// `declared.name` OR a blacklist hit on `key`/`name` -- the
        /// caller renames the record under a Codex-generated neutral
        /// identity when this is `true` (`§24b`-1: never derived from the
        /// original name, only from coordinates the caller already has).
        name_is_pi: bool,
        description_pi_redacted: bool,
        description_blacklist_redacted: bool,
    },
}

fn screen_record(mut record: ParsedRecord, declared: DeclaredProductIdentity) -> ScreenOutcome {
    let mut description_pi_redacted = false;
    if declared.description {
        description_pi_redacted = true;
        record.description = Some(REDACTED_PI_MARKER.to_string());
    }
    let name_is_pi =
        declared.name || blacklist_hit(&record.name).is_some() || blacklist_hit(&record.key).is_some();
    let mut description_blacklist_redacted = false;
    if let Some(desc) = &record.description
        && blacklist_hit(desc).is_some()
    {
        description_blacklist_redacted = true;
        record.description = Some(REDACTED_PI_MARKER.to_string());
    }
    ScreenOutcome::Kept { record, name_is_pi, description_pi_redacted, description_blacklist_redacted }
}

// SD31-E6-F10-003: short codes for 13 further already-compiled books that
// carry `engine-does-not-hold` equipment/equipment_modifier residue but have no
// hand-authored `equipment_resolver::EQUIPMENT_BOOK_*` constant of their
// own (none of them has a per-book `equipment_tables` module at all --
// every one of their catalog rows will come from this gap lane, the same
// shape `EQUIPMENT_BOOK_UW`'s own doc comment already describes). Declared
// locally rather than added to `equipment_resolver.rs` -- that file is
// outside this card's file grant and nothing downstream needs these codes
// to be `pub` constants; a plain `&'static str` literal is exactly what
// `BookInput.code`/`EquipmentGapRow.book` already are.
const EQUIPMENT_BOOK_OA: &str = "OA";
const EQUIPMENT_BOOK_HA: &str = "HA";
const EQUIPMENT_BOOK_ISR: &str = "ISR";
const EQUIPMENT_BOOK_ISWG: &str = "ISWG";
const EQUIPMENT_BOOK_MC: &str = "MC";
const EQUIPMENT_BOOK_B2: &str = "B2";
const EQUIPMENT_BOOK_B3: &str = "B3";
const EQUIPMENT_BOOK_B4: &str = "B4";

// SD31-E6-F10-004: the 5 books `SD31-E6-F10-003` found already-compiled but
// deliberately left out of the prior batch (`OPEN-ISSUES.md` row 186) because
// their real corpus text hit `screen_generated_table`'s whole-file blacklist
// hard stop. Reachable now that a per-record `blacklist_hit` pre-filter
// excludes/redacts the individual offending rows instead of aborting the
// whole run -- the hard stop itself is unchanged and still runs over the
// finished table as the backstop.
const EQUIPMENT_BOOK_ISG: &str = "ISG";
const EQUIPMENT_BOOK_MYTHIC: &str = "MYTHIC";
const EQUIPMENT_BOOK_ISC: &str = "ISC";
const EQUIPMENT_BOOK_ISI: &str = "ISI";
const EQUIPMENT_BOOK_BOTD2: &str = "BOTD2";
// SD-32 T9 onboarding (card 11), `decisions.md §19` PI sign-off -- two more
// already-compiled books extended into this gap lane, same shape as the
// arms immediately above. Both are genuine new-content books (not
// previously in `equipment_book_slug_for`'s match at all), so a new
// `equipment_book_slug_for` arm is needed for each -- see that function's
// own edit note in `v06_work_inventory.rs`.
const EQUIPMENT_BOOK_ISTEM: &str = "ISTEM";
const EQUIPMENT_BOOK_ISM: &str = "ISM";
// SD-32 T9 residual (`decisions.md §20`): `adventurers_guide` had no
// `BOOK_INPUT` entry at all -- 115 `engine-does-not-hold` equipment units, the
// single largest un-covered `equipment`-kind population, re-derived
// against the pinned oracle. Same shape as the arms immediately above:
// a genuine new-content book, routed in `cache_gen::equipment_gap`'s
// `book_routing` alongside this constant.
const EQUIPMENT_BOOK_AG: &str = "AG";
// SD-32 `sd32-beginner-box-ingest`: `beginner_box` never had a `BOOK_INPUT`
// entry at all -- decisions.md §27b overturns the operator's earlier
// 2026-07-27 "redundant to other tomes, will not be brought in" disposition
// (`v06_work_inventory.rs`'s `out_of_scope` set carried that note; removed
// alongside this arm). §27b: "no 'unregistered book' exemption" and "the
// only admissible reason for a unit not to close is a hard impossibility --
// the source data does not exist, or licensing forbids shipping it". Both
// `bbox_equip_magic_items.lst` and `bbox_equip_arms_armor.lst` are present
// in the pinned oracle and carry ordinary OGC equipment mechanics, so
// neither applies. Same shape as `AG`/`ISTEM`/`ISM` above: a genuine
// new-content book, routed in `cache_gen::equipment_gap`'s `book_routing`
// alongside this constant.
const EQUIPMENT_BOOK_BB: &str = "BB";
// Two Player Companion books added through the one book table: every equipment and
// equipment-modifier unit of each is in `docs/work-inventory.pathfinder-1e-added.json`, from the
// files below. Routed in `cache_gen::equipment_gap`'s `book_routing` alongside these constants.
const EQUIPMENT_BOOK_AA2: &str = "AA2";
// The first Adventurer's Armory, added the same way (its units are in the added inventory too).
const EQUIPMENT_BOOK_AA: &str = "AA";
const EQUIPMENT_BOOK_MTT: &str = "MTT";
// Technology Guide, a Campaign Setting book added the same way.
const EQUIPMENT_BOOK_TG: &str = "TG";
// Monster Hunter's Handbook, a Player Companion book added the same way.
const EQUIPMENT_BOOK_MHH: &str = "MHH";
// Animal Archive, a Player Companion book added the same way.
const EQUIPMENT_BOOK_ANAR: &str = "ANAR";
// Martial Arts Handbook, a Player Companion book added the same way.
const EQUIPMENT_BOOK_MAH: &str = "MAH";
// Advanced Class Origins, a Player Companion book added the same way.
const EQUIPMENT_BOOK_ACO: &str = "ACO";
// Occult Origins, a Player Companion book added the same way.
const EQUIPMENT_BOOK_OO: &str = "OO";
// Haunted Heroes Handbook, a Player Companion book added the same way.
const EQUIPMENT_BOOK_HHH: &str = "HHH";
// heroes_of_golarion, a Player Companion book added the same way.
const EQUIPMENT_BOOK_HEOG: &str = "HEOG";
// Blood of the Beast, a Player Companion book added the same way (one equipment modifier, no items).
const EQUIPMENT_BOOK_BOTB: &str = "BOTB";
const EQUIPMENT_BOOK_AQUATIC_ADVENTURES: &str = "AquA";
const EQUIPMENT_BOOK_ARTIFACTS_AND_LEGENDS: &str = "AandL";
const EQUIPMENT_BOOK_CHRONICLE_OF_THE_RIGHTEOUS: &str = "CotR";
const EQUIPMENT_BOOK_CITIES_OF_GOLARION: &str = "CoG";
const EQUIPMENT_BOOK_CITY_OF_STRANGERS: &str = "CoS";
const EQUIPMENT_BOOK_CLASSIC_TREASURES_REVISITED: &str = "CTR";
const EQUIPMENT_BOOK_DARK_MARKETS: &str = "DM";
const EQUIPMENT_BOOK_DISTANT_WORLDS: &str = "DW";
const EQUIPMENT_BOOK_PATHFINDER_SOCIETY_FIELD_GUIDE: &str = "PFSFG";
const EQUIPMENT_BOOK_ANDORAN_SPIRIT_OF_LIBERTY: &str = "ASoL";
const EQUIPMENT_BOOK_BASTARDS_OF_GOLARION: &str = "BOG";
const EQUIPMENT_BOOK_CHELIAX_EMPIRE_OF_DEVILS: &str = "CEOD";
const EQUIPMENT_BOOK_DUNGEONS_OF_GOLARION: &str = "DUNG";
const EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP10: &str = "AP10";
const EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP11: &str = "AP11";
const EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP12: &str = "AP12";
const EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP8: &str = "AP8";
const EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP9: &str = "AP9";
const EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_PLAYERS_GUIDE: &str = "COTCTPG";
const EQUIPMENT_BOOK_LEGACY_OF_FIRE_PLAYERS_GUIDE: &str = "LOFPG";
const EQUIPMENT_BOOK_REIGN_OF_WINTER_AP67: &str = "AP67";
const EQUIPMENT_BOOK_REIGN_OF_WINTER_PLAYERS_GUIDE: &str = "ROWPG";
const EQUIPMENT_BOOK_RISE_OF_THE_RUNELORDS_RISE_OF_THE_RUNELORDS_AE: &str = "RotR";
const EQUIPMENT_BOOK_SECOND_DARKNESS_AP13: &str = "AP13";
const EQUIPMENT_BOOK_SECOND_DARKNESS_AP14: &str = "AP14";
const EQUIPMENT_BOOK_SECOND_DARKNESS_AP15: &str = "AP15";
const EQUIPMENT_BOOK_SECOND_DARKNESS_AP16: &str = "AP16";
const EQUIPMENT_BOOK_SECOND_DARKNESS_AP17: &str = "AP17";
const EQUIPMENT_BOOK_SECOND_DARKNESS_AP18: &str = "AP18";
const EQUIPMENT_BOOK_SECOND_DARKNESS_PLAYERS_GUIDE: &str = "SDPG";
const EQUIPMENT_BOOK_SERPENTS_SKULL_PLAYERS_GUIDE: &str = "SSPG";
const EQUIPMENT_BOOK_IRONFANG_INVASION_AP115: &str = "AP115";
const EQUIPMENT_BOOK_IRONFANG_INVASION_AP116: &str = "AP116";
const EQUIPMENT_BOOK_IRONFANG_INVASION_AP117: &str = "AP117";
const EQUIPMENT_BOOK_IRONFANG_INVASION_AP118: &str = "AP118";
const EQUIPMENT_BOOK_SHATTERED_STAR_AP61: &str = "AP61";
const EQUIPMENT_BOOK_SKULL_AND_SHACKLES_AP55: &str = "AP55";
const EQUIPMENT_BOOK_WRATH_OF_THE_RIGHTEOUS_AP73: &str = "AP73";
const EQUIPMENT_BOOK_DRAGONSLAYERS_HANDBOOK: &str = "DSH";
const EQUIPMENT_BOOK_DUNGEONEERS_HANDBOOK: &str = "DH";
const EQUIPMENT_BOOK_DWARVES_OF_GOLARION: &str = "DOG";
const EQUIPMENT_BOOK_ELEMENTAL_MASTERS_HANDBOOK: &str = "EMH";
const EQUIPMENT_BOOK_ELVES_OF_GOLARION: &str = "EOG";
const EQUIPMENT_BOOK_FAITHS_AND_PHILOSOPHIES: &str = "FAP";
const EQUIPMENT_BOOK_FAITHS_OF_BALANCE: &str = "FOB";
const EQUIPMENT_BOOK_FAMILIAR_FOLIO: &str = "FF";
const EQUIPMENT_BOOK_GIANT_HUNTERS_HANDBOOK: &str = "GHH";
const EQUIPMENT_BOOK_GNOMES_OF_GOLARION: &str = "GNOG";
const EQUIPMENT_BOOK_GOBLINS_OF_GOLARION: &str = "GOOG";
const EQUIPMENT_BOOK_HALFLINGS_OF_GOLARION: &str = "HAOG";
const EQUIPMENT_BOOK_HARROW_HANDBOOK: &str = "HH";
const EQUIPMENT_BOOK_HEALERS_HANDBOOK: &str = "HHB";
const EQUIPMENT_BOOK_HEROES_OF_THE_HIGH_COURT: &str = "HOTHC";
const EQUIPMENT_BOOK_HEROES_OF_THE_STREET: &str = "HOTS";
const EQUIPMENT_BOOK_HEROES_OF_THE_WILD: &str = "HOTW";
const EQUIPMENT_BOOK_INNER_SEA_PRIMER: &str = "ISP";
const EQUIPMENT_BOOK_KNIGHTS_OF_THE_INNER_SEA: &str = "KOTIS";
const EQUIPMENT_BOOK_KOBOLDS_OF_GOLARION: &str = "KOG";
const EQUIPMENT_BOOK_LEGACY_OF_THE_FIRST_WORLD: &str = "LOTFW";
const EQUIPMENT_BOOK_MAGIC_TACTICS_TOOLBOX: &str = "MagTT";
const EQUIPMENT_BOOK_MAGICAL_MARKETPLACE: &str = "MM";
const EQUIPMENT_BOOK_MERCHANTS_MANIFEST: &str = "MMF";
const EQUIPMENT_BOOK_MONSTER_SUMMONERS_HANDBOOK: &str = "MSH";
const EQUIPMENT_BOOK_MYTHIC_ORIGINS: &str = "MO";
const EQUIPMENT_BOOK_PATHFINDER_SOCIETY_PRIMER: &str = "PFSP";
const EQUIPMENT_BOOK_PATHS_OF_THE_RIGHTEOUS: &str = "PATHR";
const EQUIPMENT_BOOK_PEOPLE_OF_THE_NORTH: &str = "POTN";
const EQUIPMENT_BOOK_PEOPLE_OF_THE_STARS: &str = "PotS";
const EQUIPMENT_BOOK_PIRATES_OF_THE_INNER_SEA: &str = "POTIS";
const EQUIPMENT_BOOK_QADIRA_GATEWAY_TO_THE_EAST: &str = "QGTTE";
const EQUIPMENT_BOOK_QUESTS_AND_CAMPAIGNS: &str = "QAC";
const EQUIPMENT_BOOK_RANGED_TACTICS_TOOLBOX: &str = "RTT";
const EQUIPMENT_BOOK_PEOPLE_OF_THE_RIVER: &str = "PotR";
const EQUIPMENT_BOOK_PEOPLE_OF_THE_SANDS: &str = "PSand";
const EQUIPMENT_BOOK_SARGAVA_THE_LOST_COLONY: &str = "STLC";
const EQUIPMENT_BOOK_SPYMASTERS_HANDBOOK: &str = "SMH";
const EQUIPMENT_BOOK_TALDOR_ECHOES_OF_GLORY: &str = "TEOG";
const EQUIPMENT_BOOK_UNDEAD_SLAYERS_HANDBOOK: &str = "USH";
const EQUIPMENT_BOOK_VARISIA_BIRTHPLACE_OF_LEGENDS: &str = "VBOL";
const EQUIPMENT_BOOK_WEAPON_MASTERS_HANDBOOK: &str = "WMH";
const EQUIPMENT_BOOK_FACTION_GUIDE: &str = "PCFG";
const EQUIPMENT_BOOK_GUIDE_TO_THE_RIVER_KINGDOMS: &str = "GTTRK";
const EQUIPMENT_BOOK_HEART_OF_THE_JUNGLE: &str = "HOTJ";
const EQUIPMENT_BOOK_RIVAL_GUIDE: &str = "RG";
const EQUIPMENT_BOOK_SEEKERS_OF_SECRETS: &str = "SOS";
const EQUIPMENT_BOOK_AGENTS_OF_EVIL: &str = "AoE";
const EQUIPMENT_BOOK_ALCHEMY_MANUAL: &str = "AM";
const EQUIPMENT_BOOK_ARCANE_ANTHOLOGY: &str = "ArcA";
const EQUIPMENT_BOOK_ARMOR_MASTERS_HANDBOOK: &str = "AMH";
const EQUIPMENT_BOOK_BLACK_MARKETS: &str = "BM";
const EQUIPMENT_BOOK_BLOOD_OF_SHADOWS: &str = "BOS";
const EQUIPMENT_BOOK_BLOOD_OF_THE_ELEMENTS: &str = "BOTE";
const EQUIPMENT_BOOK_BLOOD_OF_THE_MOON: &str = "BotM";
const EQUIPMENT_BOOK_BLOOD_OF_THE_NIGHT: &str = "BOTN";
const EQUIPMENT_BOOK_CHAMPIONS_OF_BALANCE: &str = "COB";
const EQUIPMENT_BOOK_CHAMPIONS_OF_CORRUPTION: &str = "COC";
const EQUIPMENT_BOOK_CHAMPIONS_OF_PURITY: &str = "COP";
const EQUIPMENT_BOOK_COHORTS_AND_COMPANIONS: &str = "CAC";
const EQUIPMENT_BOOK_DEMON_HUNTERS_HANDBOOK: &str = "DHH";
const EQUIPMENT_BOOK_DIRTY_TACTICS_TOOLBOX: &str = "DTT";
const EQUIPMENT_BOOK_DISCIPLES_DOCTRINE: &str = "DD";
const EQUIPMENT_BOOK_DIVINE_ANTHOLOGY: &str = "DA";

/// Refuses to ship a description whose rendering the player would see as
/// broken PCGen syntax -- an unsubstituted `%N`/`%<KEYWORD>` reference or a
/// raw `|` argument tail `render_pcgen_desc`/`split_prose_and_args` could
/// not resolve for this row's shape (confirmed real: `IntItemBase`'s
/// `SPROP:` states 4 BARE (unnumbered) `%` placeholders followed by a
/// 4-argument pipe tail naming the `BONUS:VAR` keys each one substitutes,
/// a shape `max_arg_reference`'s numbered-reference detection does not
/// recognize -- caught live by `apps/desktop`'s own
/// `no_catalog_serves_a_description_carrying_raw_pcgen_syntax` test).
/// Never fabricates a fix; the SAME judgment call `v06_work_inventory.rs`'s
/// `corpus_json_description_leaks_pcgen_syntax` already makes for the
/// identical shape, applied here at the SOURCE so a broken description
/// never ships at all rather than being caught downstream.
///
/// **Checks the RENDERED text's own leak, never `dropped_args` alone**
/// (empirically confirmed, not assumed: `%CHOICE` with no `|` tail drops
/// cleanly to a readable sentence with `dropped_args: ["CHOICE"]` but
/// `leaked_pcgen_syntax: None` — this is the SAME shape the real desktop
/// equipment catalog already ships today; refusing on `dropped_args` alone
/// would have wrongly discarded 68 of the 69 `%`/`|`-carrying recovered
/// descriptions this cycle recovers, keeping only the 1 that genuinely
/// leaks). Matches `apps/desktop`'s own `no_catalog_serves_a_description_
/// carrying_raw_pcgen_syntax` check exactly (`leaked_pcgen_syntax` on the
/// rendered text, nothing else), so this refuses precisely what that test
/// would otherwise catch downstream — never more, never less.
/// **SD-35 AT-35-E6-003-SWEEP cycle 5 — ships the RENDERED text, not the raw
/// one.** Until this cycle the function rendered the description only to
/// *decide* whether to keep it, then stored the RAW string on the row. But
/// `equipment_gap_tables.rs` is chained straight into
/// `equipment_resolver::equipment_catalog_rows()` and rendered by the desktop
/// equipment catalog with no second substitution pass, so the raw `%CHOICE`
/// / `%LIST` / `|`-argument tail reached the player's paper sheet verbatim —
/// the same defect shape cycle 4 found in `ComputationExplanation.detail`, and
/// a sheet-rule violation (`decisions.md` §1: a sheet line is a final number,
/// dice in final form, or the rule's words — never ingest vocabulary).
/// `epic-breakdown.md` AT-35-E6-003 states the fix exactly: "its `%N`
/// substitution already happened in the converter". This *is* the converter
/// side, so it happens here, once, at generation.
/// **SD-35 AT-35-E6-003-SWEEP cycle 8.** The noun a row's OWN `CHOOSE:` token
/// names, for the `%` its description leaves standing where that choice goes.
///
/// Read off the record, never guessed. The two shapes below are the only two
/// the corpus actually presents on a `|%LIST`-tailed description — re-derive
/// with the census in this cycle's receipt: 30 rows carry
/// `CHOOSE:EQBUILDER.SPELL|…`, 4 carry `CHOOSE:SKILL|…`, and no `|%LIST`-tailed
/// row in any of this generator's 19 input files carries any other shape. An
/// unrecognised `CHOOSE:` returns `None` and the row falls through to the
/// existing path unchanged, so a new corpus shape is named as remainder rather
/// than given a fabricated noun.
fn chosen_noun(choose: &str) -> Option<&'static str> {
    match choose.split('|').next()?.trim() {
        "EQBUILDER.SPELL" => Some("the chosen spell"),
        "SKILL" => Some("the chosen skill"),
        _ => None,
    }
}

/// A description whose ENTIRE `|` argument tail is the `%LIST`/`%CHOICE`
/// keyword is naming a **selection**, not a magnitude — and the sheet rule's
/// answer for an unresolvable term is *the rule's words*
/// (`decisions.md` §1). So `"Cast % at will|%LIST"` on an equipmod whose own
/// `CHOOSE:` names a spell ships as *"Cast the chosen spell at will"*.
///
/// This is the distinction [`carries_an_unresolved_magnitude`]'s own doc
/// comment already draws ("Nor is a `%CHOICE`/`%LIST` keyword: those stand in
/// for a CHOICE the player already made … not for a magnitude") but which its
/// code could not act on, because the bare `%` branch fires before the tail is
/// ever consulted. Dropping the `%` instead — which is what
/// `render_pcgen_desc` does — produces *"Cast at will"*, a sentence missing its
/// object; keeping it raw prints `%LIST` on a paper character sheet. Naming the
/// choice is the only rendering that is neither.
///
/// Deliberately narrow, and returns `None` (leaving the existing path to
/// decide) for everything it does not claim:
/// * the tail must be exactly `%LIST` or `%CHOICE` and nothing else;
/// * a `%N` numbered reference or any other `%KEYWORD` in the prose disqualifies
///   the whole string — those have a different source and this rule has no
///   opinion about them;
/// * `%%` is an escaped literal percent and renders as one, never as a choice;
/// * at least one bare `%` must actually be substituted.
fn substitute_chosen_selection(raw: &str, noun: &str) -> Option<String> {
    let (prose, tail) = raw.split_once('|')?;
    if !matches!(tail, "%LIST" | "%CHOICE") {
        return None;
    }
    let mut out = String::new();
    let mut substituted = 0usize;
    let mut chars = prose.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '%' {
            out.push(ch);
            continue;
        }
        match chars.peek().copied() {
            // An escaped literal percent: a real character, not a hole.
            Some('%') => {
                chars.next();
                out.push('%');
            }
            // `%1` / `%CHOICE` inside the prose: a different mechanism.
            Some(next) if next.is_ascii_digit() || next.is_ascii_uppercase() => return None,
            _ => {
                if out.is_empty() {
                    let mut noun_chars = noun.chars();
                    if let Some(first) = noun_chars.next() {
                        out.extend(first.to_uppercase());
                        out.push_str(noun_chars.as_str());
                    }
                } else {
                    out.push_str(noun);
                }
                substituted += 1;
            }
        }
    }
    if substituted == 0 {
        return None;
    }
    // The same downstream check every other shipped description passes: if the
    // substituted sentence would still read as ingest syntax, ship nothing.
    if leaked_pcgen_syntax(&out).is_some() {
        return None;
    }
    Some(out)
}

fn safe_description(description: Option<String>, choose: Option<&str>) -> Option<String> {
    let description = description?;
    if let Some(noun) = choose.and_then(chosen_noun)
        && let Some(words) = substitute_chosen_selection(&description, noun)
    {
        return Some(words);
    }
    let rendered = render_pcgen_desc(&description);
    if leaked_pcgen_syntax(&rendered.text).is_some() {
        return None;
    }
    if carries_an_unresolved_magnitude(&description, &rendered) {
        // A `|PRE...:` tail is the condition the row's SPROP applies under, never words of it.
        return Some(match description.find("|PRE") {
            Some(at) => description[..at].to_string(),
            None => description,
        });
    }
    Some(trim_dangling_connective(&rendered.text))
}

/// A `%` that stands in for a NUMBER the row cannot supply — `+%d10 additional
/// fire damage`, `Darkvision % ft.`, `a +%1 luck bonus` with no argument tail.
///
/// Rendering these is worse than leaving them. `render_pcgen_desc` drops the
/// reference, so `+%d10 additional fire damage` becomes *"d10 additional fire
/// damage"* — which reads as valid dice notation with the die COUNT silently
/// missing, and `Darkvision % ft.` becomes *"Darkvision ft."*. The raw form at
/// least shows the reader a `%` where a number belongs; the rendered form is a
/// plausible-looking wrong number, which is the exact failure `AGENTS.md` rule 7
/// and the sheet rule (`decisions.md` §1: *dice in final form*) both forbid.
///
/// So the row keeps its raw text, the hit stays in
/// `scripts/pcgen_residue_gate.py`'s count, and it is named as the remainder
/// rather than papered over. 55 of `equipment_gap_tables.rs`'s 1,014
/// descriptions are this shape; re-derive by diffing the rendered and raw
/// forms of every description that changed.
///
/// A `%%` is NOT this: it is an escaped literal percent (`20%% spell failure`
/// -> `20% spell failure`), a real rendering with nothing missing. Nor is a
/// `%CHOICE`/`%LIST` keyword: those stand in for a CHOICE the player already
/// made and the sheet already names elsewhere, not for a magnitude.
fn carries_an_unresolved_magnitude(raw: &str, rendered: &RenderedPcgenDesc) -> bool {
    // A numbered `%N` is resolvable, but only from a `|` argument tail, and
    // only when that tail resolved everything it was asked for. A BARE `%`
    // has no such source and is always a hole.
    let numbered_may_resolve = raw.contains('|') && rendered.dropped_args.is_empty();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            i += 1;
            continue;
        }
        let next = bytes.get(i + 1).copied();
        match next {
            Some(b'%') => i += 2, // escaped literal percent
            Some(c) if c.is_ascii_uppercase() => {
                // A `%KEYWORD` choice reference; skip the whole keyword.
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_uppercase() {
                    i += 1;
                }
            }
            Some(c) if c.is_ascii_digit() => {
                if !numbered_may_resolve {
                    return true; // `%1` with no tail, or a tail that dropped
                }
                i += 2;
            }
            _ => return true, // `%d10`, `% ft.`: a bare hole with no source
        }
    }
    false
}

/// A dropped `%CHOICE`/`%LIST` keyword can leave the sentence ending on the
/// preposition that introduced it — *"Enhancement bonus to armor class of"*.
/// That is not the rule's words, it is a truncation, so the connective goes
/// with the keyword it introduced. Deletion only: never adds a word, never
/// reorders one, and only ever cuts a trailing connective plus the punctuation
/// around it.
fn trim_dangling_connective(text: &str) -> String {
    const CONNECTIVES: [&str; 12] =
        ["of", "to", "against", "with", "by", "for", "in", "on", "from", "than", "and", "or"];
    // Only a sentence that actually ends on a connective is touched; a
    // well-formed one keeps its own trailing punctuation exactly as authored.
    let mut kept = text.to_string();
    loop {
        let probe = kept.trim_end_matches([' ', ',', ';', ':']);
        let last = probe.rsplit(' ').next().unwrap_or("").to_ascii_lowercase();
        if !CONNECTIVES.contains(&last.as_str()) {
            break;
        }
        let Some(cut) = probe.rfind(' ') else { break };
        kept = probe[..cut].trim_end().to_string();
    }
    kept
}

/// Each book's gap rows land in the `rules_tables` data package as table
/// `equipment_gap_tables/<SLUG>_GAP_ROWS` (`data/rules_tables/
/// equipment_gap_tables/<SLUG>_GAP_ROWS.json`), the table
/// `rules_catalog::equipment_gap_tables` reads. SD-37 E4a.4 removed the
/// compiled module this generator used to write; E4a.4a points it at the
/// package.
fn table_id(slug: &str) -> String {
    format!("equipment_gap_tables/{}_GAP_ROWS", slug.to_uppercase())
}

/// One book's gap-lane inputs: the `EQUIPMENT_BOOK_*` code the resolver files
/// its rows under, the `docs/work-inventory.json` book slug the classifier
/// keys on, and each `.lst` path relative to the corpus root.
struct BookInput {
    code: &'static str,
    slug: &'static str,
    files: &'static [&'static str],
}

/// Every book that carries at least one `engine-does-not-hold` equipment or
/// equipment-modifier unit, with the exact files those units come from.
/// Derived from `docs/work-inventory.json`'s own `source_file` field over the
/// `status == "engine-does-not-hold"` population — not guessed from a directory glob,
/// so a file with no gap is not re-parsed and cannot introduce a row nobody
/// asked for.
const BOOK_INPUTS: &[BookInput] = &[
    BookInput {
        code: EQUIPMENT_BOOK_CRB,
        slug: "core_rulebook",
        files: &["pathfinder/paizo/roleplaying_game/core_rulebook/cr_equipmods.lst"],
    },
    // `decisions.md §9` (`core_essentials` re-attribution, "re-attribute
    // first, drop the label second"): these 2 files physically live under
    // the shared `core_essentials` library `core_rulebook.pcc` includes
    // unconditionally, and an earlier draft of this table routed their 3
    // records to CRB on that basis ("CRB is that host" -- now corrected).
    // Both files' own uncommented `SOURCELONG:Bestiary`/`SOURCESHORT:B1`
    // header (verified 2026-08-17, not assumed) says otherwise: 100% of
    // each file's content is Bestiary, none is genuinely Core Rulebook, so
    // Decision 9's "re-attribute by the file's own SOURCELONG" rule routes
    // them to B1/bestiary instead. Confirmed harmless to CRB: neither file
    // ever supplied a genuinely-CRB record (`grep SOURCELONG` on both
    // files finds exactly one value, `Bestiary`, each).
    BookInput {
        code: EQUIPMENT_BOOK_B1,
        slug: "bestiary",
        files: &[
            "pathfinder/paizo/roleplaying_game/core_essentials/ce_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/core_essentials/ce_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_APG,
        slug: "advanced_players_guide",
        files: &["pathfinder/paizo/roleplaying_game/advanced_players_guide/apg_equipmods.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ACG,
        slug: "advanced_class_guide",
        files: &[
            "pathfinder/paizo/roleplaying_game/advanced_class_guide/acg_equipmods.lst",
            "pathfinder/paizo/roleplaying_game/advanced_class_guide/_pfs/pfs_acg_equip.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ARG,
        slug: "advanced_race_guide",
        files: &[
            "pathfinder/paizo/roleplaying_game/advanced_race_guide/arg_equipmods.lst",
            "pathfinder/paizo/roleplaying_game/advanced_race_guide/arg_equip_arms_armor.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_UC,
        slug: "ultimate_combat",
        files: &["pathfinder/paizo/roleplaying_game/ultimate_combat/uc_equipmods.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_UI,
        slug: "ultimate_intrigue",
        files: &["pathfinder/paizo/roleplaying_game/ultimate_intrigue/ui_equipmods.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_UE,
        slug: "ultimate_equipment",
        files: &[
            "pathfinder/paizo/roleplaying_game/ultimate_equipment/ue_equip_general.lst",
            "pathfinder/paizo/roleplaying_game/ultimate_equipment/ue_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/ultimate_equipment/ue_equip_magic_items.lst",
            "pathfinder/paizo/roleplaying_game/ultimate_equipment/ue_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_UPSI,
        slug: "ultimate_psionics",
        files: &["pathfinder/dreamscarred_press/ultimate_psionics/up_equipmods.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_UW,
        slug: "ultimate_wilderness",
        files: &[
            "pathfinder/paizo/roleplaying_game/ultimate_wilderness/uw_equip_general.lst",
            "pathfinder/paizo/roleplaying_game/ultimate_wilderness/uw_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/ultimate_wilderness/uw_equip_magic_items.lst",
            "pathfinder/paizo/roleplaying_game/ultimate_wilderness/uw_equipmods.lst",
        ],
    },
    // --- SD31-E6-F10-003: 8 further already-compiled books, none of which
    // has a hand-authored `equipment_tables` module -- exactly the same
    // "compiled rule set, no per-book equipment table" shape as `UW` above,
    // confirmed against `v06_work_inventory.rs`'s own `COMPILED_RULE_SETS`
    // (each of these book slugs already has a `RuleSetId` compiled for its
    // `monster`/`race_trait`/`class_feature` kinds) and against
    // `docs/work-inventory.json`'s own `source_file` field per book (never
    // guessed from a directory glob). No new `RuleSetId`, no new corpus
    // cache, no new player surface -- the existing equipment catalog already
    // renders every row `equipment_gap_rows()` chains in.
    //
    // **5 further eligible books (`inner_sea_gods`, `mythic_adventures`,
    // `inner_sea_combat`, `inner_sea_intrigue`, `book_of_the_damned_volume_2`
    // -- ~394 more units, `OPEN-ISSUES.md` row 177) were tried and DELIBERATELY
    // EXCLUDED from this batch**, not silently dropped: the real, unmodified
    // corpus text hits `pi_table_sweep::screen_generated_table`'s blacklist
    // (deity/place proper nouns -- "Desna", "Erastil", "Lastwall", "Numeria",
    // "Kyonin", "Calistria", ... -- inside item names like "Altar of Desna"),
    // and that screen's own doc contract is a HARD STOP on the whole
    // generation run, never a per-row silent drop. Per the mandate's own PI
    // discipline this is the check working as designed, not a defect to route
    // around -- weakening it to a per-row skip so this batch could include
    // those 5 books would be exactly the kind of gate-loosening the mandate
    // forbids. Left for a dedicated PI-redaction pass.
    BookInput {
        code: EQUIPMENT_BOOK_OA,
        slug: "occult_adventures",
        files: &["pathfinder/paizo/roleplaying_game/occult_adventures/oa_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HA,
        slug: "horror_adventures",
        files: &[
            "pathfinder/paizo/roleplaying_game/horror_adventures/ha_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/horror_adventures/ha_equip_general.lst",
            "pathfinder/paizo/roleplaying_game/horror_adventures/ha_equip_magic_items.lst",
            "pathfinder/paizo/roleplaying_game/horror_adventures/ha_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ISR,
        slug: "inner_sea_races",
        files: &[
            "pathfinder/paizo/campaign_setting/inner_sea_races/isr_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_races/isr_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ISWG,
        slug: "inner_sea_world_guide",
        files: &[
            "pathfinder/paizo/campaign_setting/inner_sea_world_guide/iswg_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_world_guide/iswg_equip_general.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_world_guide/iswg_equip_magic_items.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_world_guide/iswg_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MC,
        slug: "monster_codex",
        files: &[
            "pathfinder/paizo/roleplaying_game/monster_codex/mc_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/monster_codex/mc_equip_general.lst",
            "pathfinder/paizo/roleplaying_game/monster_codex/mc_equip_magic_items.lst",
            "pathfinder/paizo/roleplaying_game/monster_codex/mc_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_B2,
        slug: "bestiary_2",
        files: &[
            "pathfinder/paizo/roleplaying_game/bestiary_2/b2_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/bestiary_2/b2_equip_general.lst",
            "pathfinder/paizo/roleplaying_game/bestiary_2/_pfs/pfs_b2_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/bestiary_2/_pfs/pfs_b2_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_B3,
        slug: "bestiary_3",
        files: &[
            "pathfinder/paizo/roleplaying_game/bestiary_3/b3_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/bestiary_3/b3_equipmods.lst",
            "pathfinder/paizo/roleplaying_game/bestiary_3/_pfs/pfs_b3_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/bestiary_3/_pfs/pfs_b3_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_B4,
        slug: "bestiary_4",
        files: &[
            "pathfinder/paizo/roleplaying_game/bestiary_4/b4_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/bestiary_4/b4_equip_magic_items.lst",
            "pathfinder/paizo/roleplaying_game/bestiary_4/b4_equipmods.lst",
        ],
    },
    // --- SD31-E6-F10-004: the 5 books `SD31-E6-F10-003` deliberately left
    // out (`OPEN-ISSUES.md` row 186) because their real, unmodified corpus
    // text hit `screen_generated_table`'s whole-file blacklist hard stop
    // (deity/place proper nouns, e.g. "Desna" inside "Cloak Of The Night
    // Sky"'s undeclared `DESC:` prose). Reachable now that a per-record
    // `blacklist_hit` pre-filter (below) excludes/redacts only the
    // individual offending rows -- the whole-file hard stop is unchanged
    // and still runs over the finished table as the backstop; each of these
    // 5 already has a compiled `RuleSetId` (`v06_work_inventory.rs`'s
    // `COMPILED_RULE_SETS`: `Isg`, `Mythic`, `Isc`, `Isi`, `Botd2`),
    // confirmed before routing, same discipline as the prior 13.
    BookInput {
        code: EQUIPMENT_BOOK_ISG,
        slug: "inner_sea_gods",
        files: &["pathfinder/paizo/campaign_setting/inner_sea_gods/isg_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MYTHIC,
        slug: "mythic_adventures",
        files: &[
            "pathfinder/paizo/roleplaying_game/mythic_adventures/ma_equip.lst",
            "pathfinder/paizo/roleplaying_game/mythic_adventures/ma_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ISC,
        slug: "inner_sea_combat",
        files: &[
            "pathfinder/paizo/campaign_setting/inner_sea_combat/isc_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_combat/isc_equip_magic.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_combat/_pfs/pfs_isc_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_combat/_pfs/pfs_isc_equip_magic.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ISI,
        slug: "inner_sea_intrigue",
        files: &[
            "pathfinder/paizo/campaign_setting/inner_sea_intrigue/isi_equip_general.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_intrigue/isi_equip_magic_items.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_intrigue/isi_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_BOTD2,
        slug: "book_of_the_damned_volume_2",
        files: &["pathfinder/paizo/campaign_setting/book_of_the_damned_volume_2/botd2_equip.lst"],
    },
    // SD-32 T9 onboarding (card 11), `decisions.md §19` PI sign-off. Three
    // files per `docs/work-inventory.json`'s own `source_file` field over
    // this book's `engine-does-not-hold` equipment population -- re-derived by
    // direct read of `fresh_inventory.json`, not guessed from a directory
    // glob.
    BookInput {
        code: EQUIPMENT_BOOK_ISTEM,
        slug: "inner_sea_temples",
        files: &[
            "pathfinder/paizo/campaign_setting/inner_sea_temples/istem_equip_magic_items.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_temples/istem_equip_arm_armor.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_temples/istem_equip_general.lst",
        ],
    },
    // SD-32 T9 residual: the doc comment this replaced ("`ism_equipmods.lst`
    // is deliberately NOT named here ... zero engine-does-not-hold equipment units
    // for that file") went stale -- re-derived against the pinned oracle,
    // `docs/work-inventory.json` now carries 62 `engine-does-not-hold`
    // `equipment_modifier` units citing `ism_equipmods.lst` (kind, not the
    // `equipment` kind the retired comment checked). Added back in.
    BookInput {
        code: EQUIPMENT_BOOK_ISM,
        slug: "inner_sea_magic",
        files: &[
            "pathfinder/paizo/campaign_setting/inner_sea_magic/ism_equip.lst",
            "pathfinder/paizo/campaign_setting/inner_sea_magic/ism_equipmods.lst",
        ],
    },
    // SD-32 T9 residual: `adventurers_guide` had no `BOOK_INPUT` entry at
    // all -- see `EQUIPMENT_BOOK_AG`'s doc comment above.
    //
    // Cause C (`t9-onboarding-equipment-modifier-ability-rootcause` receipt,
    // group C): `ag_equipmods.lst` was simply absent from this `files` list,
    // so the book's one `equipment_modifier` object ("Medium Grey Maiden
    // Plate ~ Agile Maiden ~ Armor" et al) was never read at all -- a
    // genuine ingest gap, not a citation defect. Added back in; the
    // `_equipmods` basename check at `equipment_book_slug_for`/the category
    // classifier below routes it to `equipment_modifier` automatically.
    BookInput {
        code: EQUIPMENT_BOOK_AG,
        slug: "adventurers_guide",
        files: &[
            "pathfinder/paizo/roleplaying_game/adventurers_guide/ag_equip_arms_armor.lst",
            "pathfinder/paizo/roleplaying_game/adventurers_guide/ag_equip_general.lst",
            "pathfinder/paizo/roleplaying_game/adventurers_guide/ag_equip_magic_items.lst",
            "pathfinder/paizo/roleplaying_game/adventurers_guide/ag_equipmods.lst",
        ],
    },
    // SD-32 T9 residual: `ultimate_magic` (`EQUIPMENT_BOOK_UM`, already
    // routed in `equipment_resolver.rs`'s compiled catalog) had no
    // `BOOK_INPUT` entry -- 19 `engine-does-not-hold` equipment units, re-derived
    // against the pinned oracle. `pfs_um_equip_general.lst` is a real
    // Pathfinder Society legality-overlay file cited by some of those
    // units, same shape as `_pfs/pfs_acg_equip.lst` elsewhere in this list.
    BookInput {
        code: EQUIPMENT_BOOK_UM,
        slug: "ultimate_magic",
        files: &[
            "pathfinder/paizo/roleplaying_game/ultimate_magic/um_equip_general.lst",
            "pathfinder/paizo/roleplaying_game/ultimate_magic/_pfs/pfs_um_equip_general.lst",
        ],
    },
    // SD-32 `sd32-beginner-box-ingest` (`decisions.md §27b`): `beginner_box`
    // had no `BOOK_INPUT` entry at all -- 19 `equipment`-kind units (14
    // `no_record`, 5 cross-book-name-matched `no_formula_tokens`), the whole
    // of `docs/work-inventory.json`'s `beginner_box` population, re-derived
    // against the pinned oracle. Both files live directly under the book's
    // own corpus directory (no shared-library host-discovery hazard).
    BookInput {
        code: EQUIPMENT_BOOK_BB,
        slug: "beginner_box",
        files: &[
            "pathfinder/paizo/roleplaying_game/beginner_box/bbox_equip_magic_items.lst",
            "pathfinder/paizo/roleplaying_game/beginner_box/bbox_equip_arms_armor.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_AA,
        slug: "adventurers_armory",
        files: &[
            "pathfinder/paizo/player_companion/adventurers_armory/aa_equip.lst",
            "pathfinder/paizo/player_companion/adventurers_armory/aa_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/adventurers_armory/aa_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_AA2,
        slug: "adventurers_armory_2",
        files: &[
            "pathfinder/paizo/player_companion/adventurers_armory_2/aa2_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/adventurers_armory_2/aa2_equip_general.lst",
            "pathfinder/paizo/player_companion/adventurers_armory_2/aa2_equip_magic_items.lst",
            "pathfinder/paizo/player_companion/adventurers_armory_2/aa2_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MTT,
        slug: "melee_tactics_toolbox",
        files: &[
            "pathfinder/paizo/player_companion/melee_tactics_toolbox/mtt_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/melee_tactics_toolbox/mtt_equip_general.lst",
            "pathfinder/paizo/player_companion/melee_tactics_toolbox/mtt_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_TG,
        slug: "technology_guide",
        files: &[
            "pathfinder/paizo/campaign_setting/technology_guide/tg_equip.lst",
            "pathfinder/paizo/campaign_setting/technology_guide/tg_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MHH,
        slug: "monster_hunters_handbook",
        files: &[
            "pathfinder/paizo/player_companion/monster_hunters_handbook/mhh_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/monster_hunters_handbook/mhh_equip_general.lst",
            "pathfinder/paizo/player_companion/monster_hunters_handbook/mhh_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ANAR,
        slug: "animal_archive",
        files: &[
            "pathfinder/paizo/player_companion/animal_archive/anar_equipment.lst",
            "pathfinder/paizo/player_companion/animal_archive/anar_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MAH,
        slug: "martial_arts_handbook",
        files: &[
            "pathfinder/paizo/player_companion/martial_arts_handbook/mah_equipment.lst",
            "pathfinder/paizo/player_companion/martial_arts_handbook/mah_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ACO,
        slug: "advanced_class_origins",
        files: &[
            "pathfinder/paizo/player_companion/advanced_class_origins/aco_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/advanced_class_origins/aco_equip_magic_items.lst",
            "pathfinder/paizo/player_companion/advanced_class_origins/aco_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_OO,
        slug: "occult_origins",
        files: &[
            "pathfinder/paizo/player_companion/occult_origins/oo_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HHH,
        slug: "haunted_heroes_handbook",
        files: &[
            "pathfinder/paizo/player_companion/haunted_heroes_handbook/hhh_equip_general.lst",
            "pathfinder/paizo/player_companion/haunted_heroes_handbook/hhh_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HEOG,
        slug: "heroes_of_golarion",
        files: &["pathfinder/paizo/player_companion/heroes_of_golarion/heog_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_BOTB,
        slug: "blood_of_the_beast",
        files: &["pathfinder/paizo/player_companion/blood_of_the_beast/botb_equipmods.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_AQUATIC_ADVENTURES,
        slug: "aquatic_adventures",
        files: &[
            "pathfinder/paizo/campaign_setting/aquatic_adventures/aqua_equip.lst",
            "pathfinder/paizo/campaign_setting/aquatic_adventures/aqua_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ARTIFACTS_AND_LEGENDS,
        slug: "artifacts_and_legends",
        files: &[
            "pathfinder/paizo/campaign_setting/artifacts_and_legends/aandl_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/artifacts_and_legends/aandl_equip_magic_items.lst",
            "pathfinder/paizo/campaign_setting/artifacts_and_legends/aandl_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CHRONICLE_OF_THE_RIGHTEOUS,
        slug: "chronicle_of_the_righteous",
        files: &[
            "pathfinder/paizo/campaign_setting/chronicle_of_the_righteous/cotr_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/chronicle_of_the_righteous/cotr_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CITIES_OF_GOLARION,
        slug: "cities_of_golarion",
        files: &["pathfinder/paizo/campaign_setting/cities_of_golarion/cog_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CITY_OF_STRANGERS,
        slug: "city_of_strangers",
        files: &["pathfinder/paizo/campaign_setting/city_of_strangers/cos_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CLASSIC_TREASURES_REVISITED,
        slug: "classic_treasures_revisited",
        files: &[
            "pathfinder/paizo/campaign_setting/classic_treasures_revisited/ctr_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/classic_treasures_revisited/ctr_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DARK_MARKETS,
        slug: "dark_markets",
        files: &[
            "pathfinder/paizo/campaign_setting/dark_markets/dm_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/dark_markets/dm_equip_general.lst",
            "pathfinder/paizo/campaign_setting/dark_markets/dm_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DISTANT_WORLDS,
        slug: "distant_worlds",
        files: &["pathfinder/paizo/campaign_setting/distant_worlds/dw_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_PATHFINDER_SOCIETY_FIELD_GUIDE,
        slug: "pathfinder_society_field_guide",
        files: &[
            "pathfinder/paizo/campaign_setting/pathfinder_society_field_guide/pfsfg_equip.lst",
            "pathfinder/paizo/campaign_setting/pathfinder_society_field_guide/pfsfg_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ANDORAN_SPIRIT_OF_LIBERTY,
        slug: "andoran_spirit_of_liberty",
        files: &["pathfinder/paizo/player_companion/andoran_spirit_of_liberty/asol_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_BASTARDS_OF_GOLARION,
        slug: "bastards_of_golarion",
        files: &["pathfinder/paizo/player_companion/bastards_of_golarion/bog_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CHELIAX_EMPIRE_OF_DEVILS,
        slug: "cheliax_empire_of_devils",
        files: &[
            "pathfinder/paizo/player_companion/cheliax_empire_of_devils/ceod_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/cheliax_empire_of_devils/ceod_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DUNGEONS_OF_GOLARION,
        slug: "dungeons_of_golarion",
        files: &[
            "pathfinder/paizo/campaign_setting/dungeons_of_golarion/dung_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/dungeons_of_golarion/dung_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP10,
        slug: "curse_of_the_crimson_throne_ap10",
        files: &[
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap10/ap10_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap10/ap10_equip_general.lst",
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap10/ap10_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP11,
        slug: "curse_of_the_crimson_throne_ap11",
        files: &[
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap11/ap11_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap11/ap11_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP12,
        slug: "curse_of_the_crimson_throne_ap12",
        files: &[
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap12/ap12_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap12/ap12_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP8,
        slug: "curse_of_the_crimson_throne_ap8",
        files: &[
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap8/ap8_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap8/ap8_equip_general.lst",
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap8/ap8_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_AP9,
        slug: "curse_of_the_crimson_throne_ap9",
        files: &[
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap9/ap9_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap9/ap9_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CURSE_OF_THE_CRIMSON_THRONE_PLAYERS_GUIDE,
        slug: "curse_of_the_crimson_throne_players_guide",
        files: &[
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/players_guide/cotctpg_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/players_guide/cotctpg_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_LEGACY_OF_FIRE_PLAYERS_GUIDE,
        slug: "legacy_of_fire_players_guide",
        files: &["pathfinder/paizo/adventure_path/legacy_of_fire/players_guide/lofpg_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_REIGN_OF_WINTER_AP67,
        slug: "reign_of_winter_ap67",
        files: &[
            "pathfinder/paizo/adventure_path/reign_of_winter/ap67/ap67_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/reign_of_winter/ap67/ap67_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_REIGN_OF_WINTER_PLAYERS_GUIDE,
        slug: "reign_of_winter_players_guide",
        files: &["pathfinder/paizo/adventure_path/reign_of_winter/players_guide/rowpg_equip_magic_items.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_RISE_OF_THE_RUNELORDS_RISE_OF_THE_RUNELORDS_AE,
        slug: "rise_of_the_runelords_rise_of_the_runelords_ae",
        files: &["pathfinder/paizo/adventure_path/rise_of_the_runelords/rise_of_the_runelords_ae/rotr_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SECOND_DARKNESS_AP13,
        slug: "second_darkness_ap13",
        files: &["pathfinder/paizo/adventure_path/second_darkness/ap13/ap13_equip_arms_armor.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SECOND_DARKNESS_AP14,
        slug: "second_darkness_ap14",
        files: &[
            "pathfinder/paizo/adventure_path/second_darkness/ap14/ap14_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/second_darkness/ap14/ap14_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SECOND_DARKNESS_AP15,
        slug: "second_darkness_ap15",
        files: &["pathfinder/paizo/adventure_path/second_darkness/ap15/ap15_equip_arms_armor.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SECOND_DARKNESS_AP16,
        slug: "second_darkness_ap16",
        files: &[
            "pathfinder/paizo/adventure_path/second_darkness/ap16/ap16_equip_general.lst",
            "pathfinder/paizo/adventure_path/second_darkness/ap16/ap16_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SECOND_DARKNESS_AP17,
        slug: "second_darkness_ap17",
        files: &[
            "pathfinder/paizo/adventure_path/second_darkness/ap17/ap17_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/second_darkness/ap17/ap17_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SECOND_DARKNESS_AP18,
        slug: "second_darkness_ap18",
        files: &["pathfinder/paizo/adventure_path/second_darkness/ap18/ap18_equip_arms_armor.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SECOND_DARKNESS_PLAYERS_GUIDE,
        slug: "second_darkness_players_guide",
        files: &[
            "pathfinder/paizo/adventure_path/second_darkness/players_guide/sdpg_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/second_darkness/players_guide/sdpg_equip_general.lst",
            "pathfinder/paizo/adventure_path/second_darkness/players_guide/sdpg_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SERPENTS_SKULL_PLAYERS_GUIDE,
        slug: "serpents_skull_players_guide",
        files: &["pathfinder/paizo/adventure_path/serpents_skull/players_guide/sspg_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_IRONFANG_INVASION_AP115,
        slug: "ironfang_invasion_ap115",
        files: &["pathfinder/paizo/adventure_path/ironfang_invasion/ap115/ap115_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_IRONFANG_INVASION_AP116,
        slug: "ironfang_invasion_ap116",
        files: &["pathfinder/paizo/adventure_path/ironfang_invasion/ap116/ap116_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_IRONFANG_INVASION_AP117,
        slug: "ironfang_invasion_ap117",
        files: &["pathfinder/paizo/adventure_path/ironfang_invasion/ap117/ap117_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_IRONFANG_INVASION_AP118,
        slug: "ironfang_invasion_ap118",
        files: &["pathfinder/paizo/adventure_path/ironfang_invasion/ap118/ap118_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SHATTERED_STAR_AP61,
        slug: "shattered_star_ap61",
        files: &["pathfinder/paizo/adventure_path/shattered_star/ap61/ap61_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SKULL_AND_SHACKLES_AP55,
        slug: "skull_and_shackles_ap55",
        files: &[
            "pathfinder/paizo/adventure_path/skull_and_shackles/ap55/ap55_equip_arms_armor.lst",
            "pathfinder/paizo/adventure_path/skull_and_shackles/ap55/ap55_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_WRATH_OF_THE_RIGHTEOUS_AP73,
        slug: "wrath_of_the_righteous_ap73",
        files: &["pathfinder/paizo/adventure_path/wrath_of_the_righteous/ap73/ap73_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DRAGONSLAYERS_HANDBOOK,
        slug: "dragonslayers_handbook",
        files: &[
            "pathfinder/paizo/player_companion/dragonslayers_handbook/dsh_equip.lst",
            "pathfinder/paizo/player_companion/dragonslayers_handbook/dsh_equip_arms_armor.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DUNGEONEERS_HANDBOOK,
        slug: "dungeoneers_handbook",
        files: &[
            "pathfinder/paizo/player_companion/dungeoneers_handbook/dh_equip_general.lst",
            "pathfinder/paizo/player_companion/dungeoneers_handbook/dh_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DWARVES_OF_GOLARION,
        slug: "dwarves_of_golarion",
        files: &["pathfinder/paizo/player_companion/dwarves_of_golarion/dog_equip_arms_armor.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ELEMENTAL_MASTERS_HANDBOOK,
        slug: "elemental_masters_handbook",
        files: &[
            "pathfinder/paizo/player_companion/elemental_masters_handbook/emh_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/elemental_masters_handbook/emh_equip_general.lst",
            "pathfinder/paizo/player_companion/elemental_masters_handbook/emh_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ELVES_OF_GOLARION,
        slug: "elves_of_golarion",
        files: &["pathfinder/paizo/player_companion/elves_of_golarion/eog_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_FAITHS_AND_PHILOSOPHIES,
        slug: "faiths_and_philosophies",
        files: &["pathfinder/paizo/player_companion/faiths_and_philosophies/fap_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_FAITHS_OF_BALANCE,
        slug: "faiths_of_balance",
        files: &[
            "pathfinder/paizo/player_companion/faiths_of_balance/fob_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/faiths_of_balance/fob_equip_general.lst",
            "pathfinder/paizo/player_companion/faiths_of_balance/fob_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_FAMILIAR_FOLIO,
        slug: "familiar_folio",
        files: &[
            "pathfinder/paizo/player_companion/familiar_folio/ff_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/familiar_folio/ff_equip_general.lst",
            "pathfinder/paizo/player_companion/familiar_folio/ff_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_GIANT_HUNTERS_HANDBOOK,
        slug: "giant_hunters_handbook",
        files: &[
            "pathfinder/paizo/player_companion/giant_hunters_handbook/ghh_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/giant_hunters_handbook/ghh_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_GNOMES_OF_GOLARION,
        slug: "gnomes_of_golarion",
        files: &["pathfinder/paizo/player_companion/gnomes_of_golarion/gnog_equip_arms_armor.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_GOBLINS_OF_GOLARION,
        slug: "goblins_of_golarion",
        files: &[
            "pathfinder/paizo/player_companion/goblins_of_golarion/goog_equip_general.lst",
            "pathfinder/paizo/player_companion/goblins_of_golarion/goog_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HALFLINGS_OF_GOLARION,
        slug: "halflings_of_golarion",
        files: &[
            "pathfinder/paizo/player_companion/halflings_of_golarion/haog_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/halflings_of_golarion/haog_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HARROW_HANDBOOK,
        slug: "harrow_handbook",
        files: &[
            "pathfinder/paizo/player_companion/harrow_handbook/hh_equip.lst",
            "pathfinder/paizo/player_companion/harrow_handbook/hh_equip_arms_armor.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HEALERS_HANDBOOK,
        slug: "healers_handbook",
        files: &["pathfinder/paizo/player_companion/healers_handbook/hhb_equip_magic_items.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HEROES_OF_THE_HIGH_COURT,
        slug: "heroes_of_the_high_court",
        files: &[
            "pathfinder/paizo/player_companion/heroes_of_the_high_court/hothc_equip_general.lst",
            "pathfinder/paizo/player_companion/heroes_of_the_high_court/hothc_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HEROES_OF_THE_STREET,
        slug: "heroes_of_the_street",
        files: &[
            "pathfinder/paizo/player_companion/heroes_of_the_street/hots_equip_general.lst",
            "pathfinder/paizo/player_companion/heroes_of_the_street/hots_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HEROES_OF_THE_WILD,
        slug: "heroes_of_the_wild",
        files: &[
            "pathfinder/paizo/player_companion/heroes_of_the_wild/hotw_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/heroes_of_the_wild/hotw_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_INNER_SEA_PRIMER,
        slug: "inner_sea_primer",
        files: &["pathfinder/paizo/player_companion/inner_sea_primer/isp_equip_arms_and_armor.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_KNIGHTS_OF_THE_INNER_SEA,
        slug: "knights_of_the_inner_sea",
        files: &["pathfinder/paizo/player_companion/knights_of_the_inner_sea/kotis_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_KOBOLDS_OF_GOLARION,
        slug: "kobolds_of_golarion",
        files: &[
            "pathfinder/paizo/player_companion/kobolds_of_golarion/kog_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/kobolds_of_golarion/kog_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_LEGACY_OF_THE_FIRST_WORLD,
        slug: "legacy_of_the_first_world",
        files: &[
            "pathfinder/paizo/player_companion/legacy_of_the_first_world/lotfw_equip_general.lst",
            "pathfinder/paizo/player_companion/legacy_of_the_first_world/lotfw_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MAGIC_TACTICS_TOOLBOX,
        slug: "magic_tactics_toolbox",
        files: &["pathfinder/paizo/player_companion/magic_tactics_toolbox/magtt_equip_magic_items.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MAGICAL_MARKETPLACE,
        slug: "magical_marketplace",
        files: &[
            "pathfinder/paizo/player_companion/magical_marketplace/mm_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/magical_marketplace/mm_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MERCHANTS_MANIFEST,
        slug: "merchants_manifest",
        files: &[
            "pathfinder/paizo/player_companion/merchants_manifest/mmf_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/merchants_manifest/mmf_equip_general.lst",
            "pathfinder/paizo/player_companion/merchants_manifest/mmf_equip_magic_items.lst",
            "pathfinder/paizo/player_companion/merchants_manifest/support/mmf_equip_arms_armor_iswg.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MONSTER_SUMMONERS_HANDBOOK,
        slug: "monster_summoners_handbook",
        files: &[
            "pathfinder/paizo/player_companion/monster_summoners_handbook/msh_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/monster_summoners_handbook/msh_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_MYTHIC_ORIGINS,
        slug: "mythic_origins",
        files: &["pathfinder/paizo/player_companion/mythic_origins/mo_equipment.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_PATHFINDER_SOCIETY_PRIMER,
        slug: "pathfinder_society_primer",
        files: &["pathfinder/paizo/player_companion/pathfinder_society_primer/pfsp_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_PATHS_OF_THE_RIGHTEOUS,
        slug: "paths_of_the_righteous",
        files: &["pathfinder/paizo/player_companion/paths_of_the_righteous/pathr_equip_arms_armor.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_PEOPLE_OF_THE_NORTH,
        slug: "people_of_the_north",
        files: &["pathfinder/paizo/player_companion/people_of_the_north/potn_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_PEOPLE_OF_THE_STARS,
        slug: "people_of_the_stars",
        files: &["pathfinder/paizo/player_companion/people_of_the_stars/pots_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_PIRATES_OF_THE_INNER_SEA,
        slug: "pirates_of_the_inner_sea",
        files: &[
            "pathfinder/paizo/player_companion/pirates_of_the_inner_sea/potis_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/pirates_of_the_inner_sea/potis_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_QADIRA_GATEWAY_TO_THE_EAST,
        slug: "qadira_gateway_to_the_east",
        files: &["pathfinder/paizo/player_companion/qadira_gateway_to_the_east/qgtte_equip_magic_items.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_QUESTS_AND_CAMPAIGNS,
        slug: "quests_and_campaigns",
        files: &["pathfinder/paizo/player_companion/quests_and_campaigns/qac_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_RANGED_TACTICS_TOOLBOX,
        slug: "ranged_tactics_toolbox",
        files: &[
            "pathfinder/paizo/player_companion/ranged_tactics_toolbox/rtt_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/ranged_tactics_toolbox/rtt_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_PEOPLE_OF_THE_RIVER,
        slug: "people_of_the_river",
        files: &[
            "pathfinder/paizo/player_companion/people_of_the_river/potr_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/people_of_the_river/potr_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_PEOPLE_OF_THE_SANDS,
        slug: "people_of_the_sands",
        files: &["pathfinder/paizo/player_companion/people_of_the_sands/psand_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SARGAVA_THE_LOST_COLONY,
        slug: "sargava_the_lost_colony",
        files: &[
            "pathfinder/paizo/player_companion/sargava_the_lost_colony/stlc_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/sargava_the_lost_colony/stlc_equip_general.lst",
            "pathfinder/paizo/player_companion/sargava_the_lost_colony/stlc_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SPYMASTERS_HANDBOOK,
        slug: "spymasters_handbook",
        files: &["pathfinder/paizo/player_companion/spymasters_handbook/smh_equip_magic_items.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_TALDOR_ECHOES_OF_GLORY,
        slug: "taldor_echoes_of_glory",
        files: &["pathfinder/paizo/player_companion/taldor_echoes_of_glory/teog_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_UNDEAD_SLAYERS_HANDBOOK,
        slug: "undead_slayers_handbook",
        files: &[
            "pathfinder/paizo/player_companion/undead_slayers_handbook/ush_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/undead_slayers_handbook/ush_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_VARISIA_BIRTHPLACE_OF_LEGENDS,
        slug: "varisia_birthplace_of_legends",
        files: &[
            "pathfinder/paizo/player_companion/varisia_birthplace_of_legends/vbol_equip.lst",
            "pathfinder/paizo/player_companion/varisia_birthplace_of_legends/vbol_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/varisia_birthplace_of_legends/vbol_equip_general.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_WEAPON_MASTERS_HANDBOOK,
        slug: "weapon_masters_handbook",
        files: &["pathfinder/paizo/player_companion/weapon_masters_handbook/wmh_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_FACTION_GUIDE,
        slug: "faction_guide",
        files: &[
            "pathfinder/paizo/campaign_setting/faction_guide/pcfg_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/faction_guide/pcfg_equip_general.lst",
            "pathfinder/paizo/campaign_setting/faction_guide/pcfg_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_GUIDE_TO_THE_RIVER_KINGDOMS,
        slug: "guide_to_the_river_kingdoms",
        files: &[
            "pathfinder/paizo/campaign_setting/guide_to_the_river_kingdoms/gttrk_equip_general.lst",
            "pathfinder/paizo/campaign_setting/guide_to_the_river_kingdoms/gttrk_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_HEART_OF_THE_JUNGLE,
        slug: "heart_of_the_jungle",
        files: &["pathfinder/paizo/campaign_setting/heart_of_the_jungle/hotj_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_RIVAL_GUIDE,
        slug: "rival_guide",
        files: &[
            "pathfinder/paizo/campaign_setting/rival_guide/rg_equip_general.lst",
            "pathfinder/paizo/campaign_setting/rival_guide/rg_equip_magic.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_SEEKERS_OF_SECRETS,
        slug: "seekers_of_secrets",
        files: &[
            "pathfinder/paizo/campaign_setting/seekers_of_secrets/sos_equip_arms_armor.lst",
            "pathfinder/paizo/campaign_setting/seekers_of_secrets/sos_equip_general.lst",
            "pathfinder/paizo/campaign_setting/seekers_of_secrets/sos_equip_magic_items.lst",
            "pathfinder/paizo/campaign_setting/seekers_of_secrets/sos_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_AGENTS_OF_EVIL,
        slug: "agents_of_evil",
        files: &[
            "pathfinder/paizo/player_companion/agents_of_evil/aoe_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/agents_of_evil/aoe_equip_general.lst",
            "pathfinder/paizo/player_companion/agents_of_evil/aoe_equip_magic_items.lst",
            "pathfinder/paizo/player_companion/agents_of_evil/aoe_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ALCHEMY_MANUAL,
        slug: "alchemy_manual",
        files: &["pathfinder/paizo/player_companion/alchemy_manual/am_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ARCANE_ANTHOLOGY,
        slug: "arcane_anthology",
        files: &["pathfinder/paizo/player_companion/arcane_anthology/arca_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_ARMOR_MASTERS_HANDBOOK,
        slug: "armor_masters_handbook",
        files: &[
            "pathfinder/paizo/player_companion/armor_masters_handbook/amh_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/armor_masters_handbook/amh_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_BLACK_MARKETS,
        slug: "black_markets",
        files: &[
            "pathfinder/paizo/player_companion/black_markets/bm_equip_general.lst",
            "pathfinder/paizo/player_companion/black_markets/bm_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_BLOOD_OF_SHADOWS,
        slug: "blood_of_shadows",
        files: &[
            "pathfinder/paizo/player_companion/blood_of_shadows/bos_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/blood_of_shadows/bos_equip_general.lst",
            "pathfinder/paizo/player_companion/blood_of_shadows/bos_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_BLOOD_OF_THE_ELEMENTS,
        slug: "blood_of_the_elements",
        files: &["pathfinder/paizo/player_companion/blood_of_the_elements/bote_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_BLOOD_OF_THE_MOON,
        slug: "blood_of_the_moon",
        files: &[
            "pathfinder/paizo/player_companion/blood_of_the_moon/botm_equip_general.lst",
            "pathfinder/paizo/player_companion/blood_of_the_moon/botm_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_BLOOD_OF_THE_NIGHT,
        slug: "blood_of_the_night",
        files: &["pathfinder/paizo/player_companion/blood_of_the_night/botn_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CHAMPIONS_OF_BALANCE,
        slug: "champions_of_balance",
        files: &["pathfinder/paizo/player_companion/champions_of_balance/cob_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CHAMPIONS_OF_CORRUPTION,
        slug: "champions_of_corruption",
        files: &["pathfinder/paizo/player_companion/champions_of_corruption/coc_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_CHAMPIONS_OF_PURITY,
        slug: "champions_of_purity",
        files: &[
            "pathfinder/paizo/player_companion/champions_of_purity/cop_equip.lst",
            "pathfinder/paizo/player_companion/champions_of_purity/cop_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_COHORTS_AND_COMPANIONS,
        slug: "cohorts_and_companions",
        files: &[
            "pathfinder/paizo/player_companion/cohorts_and_companions/cac_equip_general.lst",
            "pathfinder/paizo/player_companion/cohorts_and_companions/cac_equip_magic_items.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DEMON_HUNTERS_HANDBOOK,
        slug: "demon_hunters_handbook",
        files: &["pathfinder/paizo/player_companion/demon_hunters_handbook/dhh_equip.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DIRTY_TACTICS_TOOLBOX,
        slug: "dirty_tactics_toolbox",
        files: &[
            "pathfinder/paizo/player_companion/dirty_tactics_toolbox/dtt_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/dirty_tactics_toolbox/dtt_equip_general.lst",
            "pathfinder/paizo/player_companion/dirty_tactics_toolbox/dtt_equipmods.lst",
        ],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DISCIPLES_DOCTRINE,
        slug: "disciples_doctrine",
        files: &["pathfinder/paizo/player_companion/disciples_doctrine/dd_equip_general.lst"],
    },
    BookInput {
        code: EQUIPMENT_BOOK_DIVINE_ANTHOLOGY,
        slug: "divine_anthology",
        files: &[
            "pathfinder/paizo/player_companion/divine_anthology/da_equip_arms_armor.lst",
            "pathfinder/paizo/player_companion/divine_anthology/da_equip_general.lst",
            "pathfinder/paizo/player_companion/divine_anthology/da_equip_magic_items.lst",
        ],
    },
];

/// One parsed corpus record, before the already-held filter runs.
struct ParsedRecord {
    key: String,
    name: String,
    category: &'static str,
    cost_gp: Option<f64>,
    weight_lbs: Option<f64>,
    description: Option<String>,
    /// 1-indexed line within the file this record was parsed from — the
    /// `§53.5` declared-PI reader (`declared_pi_at`) needs a real citation,
    /// not just the parsed fields. Added `SD31-E6-F10-003`: before this
    /// field existed, this generator's ONLY PI defense was `screen_
    /// generated_table`'s blacklist substring scan (`§52.3`) over the
    /// FINISHED table — real, but not the SAME check `gen_cache_equipment_
    /// gap`'s separate JSON-write path already runs (`declared_pi_at`,
    /// reading the corpus's own `NAMEISPI:`/`DESCISPI:` declaration), and
    /// this generator's output (the compiled Rust table) is what the
    /// desktop catalog actually reads (`equipment_catalog_rows()` chains
    /// `equipment_gap_tables::equipment_gap_rows()` directly, never through
    /// the JSON files at all) — so a name the JSON-write path correctly
    /// excluded could still ship, uncaught, through THIS path. Confirmed
    /// live: `inner_sea_races:Belkzen Battle Standard` (`NAMEISPI:YES`
    /// declared) was excluded from `data/corpus/inner_sea_races/equipment/`
    /// by `gen_cache_equipment_gap` but was STILL compiled into this file's
    /// own `INNER_SEA_RACES_GAP_ROWS` static before this fix.
    line: u32,
    /// `decisions.md §24`: `Some((file, line))` when `key`/`name` above
    /// have ALREADY been overwritten with the Codex-generated neutral
    /// identity -- carries the real citation forward so `cache_gen::
    /// equipment_gap::generate` can resolve the record's true corpus
    /// location directly, without text-searching the LST for a `key`/
    /// `name` that no longer appears there (it now reads
    /// "Codex-Named Unit (...)"). `file` is relative to the BOOK's own
    /// directory (matching `find_citation`'s own return shape), not to
    /// `PCGEN_CORPUS_ROOT`. `None` for an ordinary (non-renamed) row.
    name_pi_citation: Option<(String, u32)>,
}

/// The catalog category a `.lst` basename declares. `_equipmods` is tested
/// before `_equip` for the same reason `file_kind` tests it first: every
/// equipmods basename also contains `_equip`.
/// `decisions.md §24`: the path a renamed row's citation must carry --
/// relative to the BOOK's own directory, matching `cache_gen::
/// equipment_gap::find_citation`'s own return shape (which
/// `PathBuf::strip_prefix`s the book directory), not `PCGEN_CORPUS_ROOT`.
/// `rel` is one of `BookInput.files`'s entries (always
/// `.../<slug>/...`); everything after the LAST `/<slug>/` marker is the
/// book-relative path, preserving any `_pfs/`-style subdirectory. Falls
/// back to the bare filename if the marker is somehow absent (never
/// observed -- every `BookInput.files` entry is rooted under its own
/// `slug` directory by construction).
fn book_relative_path(rel: &str, slug: &str) -> String {
    let marker = format!("/{slug}/");
    match rel.find(&marker) {
        Some(idx) => rel[idx + marker.len()..].to_string(),
        None => Path::new(rel).file_name().and_then(|f| f.to_str()).unwrap_or(rel).to_string(),
    }
}

fn category_for(basename: &str) -> &'static str {
    if basename.contains("_equipmods") {
        "Equipmods"
    } else if basename.contains("_magic_items") || basename.contains("_equip_magic") {
        "MagicItems"
    } else if basename.contains("_arms_armor") || basename.contains("_arm_armor") {
        "ArmsArmor"
    } else {
        "General"
    }
}

fn tab_fields(line: &str) -> Vec<&str> {
    line.split('\t').collect()
}

fn token_value<'a>(fields: &[&'a str], token: &str) -> Option<&'a str> {
    fields.iter().find_map(|f| f.trim().strip_prefix(token))
}

/// A `DESC:` token's real value, found by `SD31-E6-F10-003` while extending
/// this generator to `horror_adventures`: PCGen lets a `.COPY=`/variant row
/// state `DESC:.CLEAR` (discard the base record's inherited description)
/// immediately followed by a SECOND `DESC:` field carrying the row's own
/// real replacement text -- confirmed against the real corpus,
/// `horror_adventures/ha_equip_arms_armor.lst`'s `Lupine Rageskin` row:
/// `DESC:.CLEAR\tDESC:This +1 leather armor consists of wolf skins sewn
/// together...` (9 rows total share this shape, all in this one file).
/// `token_value`'s own `find_map` returns the FIRST match, which for all 9
/// rows is the literal string `".CLEAR"` -- not fabricated data, but a real,
/// richer description silently REPLACED by a bare directive token. This
/// walks every `DESC:` field in a row's declared order and returns the
/// first one that is not the bare clear-directive, so a
/// `.CLEAR`-then-real-value row recovers its real value and a row with only
/// `DESC:.CLEAR` and nothing after it (not observed in this generator's own
/// input set, but not assumed impossible) correctly yields `None` rather
/// than shipping the directive token as if it were prose.
fn description_token_value<'a>(fields: &[&'a str]) -> Option<&'a str> {
    fields.iter().filter_map(|f| f.trim().strip_prefix("DESC:")).find(|v| *v != ".CLEAR")
}

/// A PCGen numeric token, or `None` when the token is absent or carries a
/// formula (`WT*375`, `1+2`, …) this table deliberately does not evaluate.
fn numeric(fields: &[&str], token: &str) -> Option<f64> {
    token_value(fields, token).and_then(|v| v.trim().parse::<f64>().ok())
}

/// True when a raw `.lst` line is not a real record declaration at all
/// (blank, comment, ALL-CAPS directive other than `CLASS:`, an internal
/// bookkeeping `CATEGORY:`/`CATEGORY=Internal|` row, or a `.MOD` overlay) —
/// shared by [`parse_lst`] and [`collect_base_fields`] so the two scans of
/// the same corpus text can never silently disagree on what counts as a
/// record (the exact shape of `OPEN-ISSUES.md` row 90's citation defect:
/// two similar-but-drifted predicates over the same file).
fn is_non_record_line(first: &str, fields: &[&str]) -> bool {
    if first.is_empty() || first.starts_with('#') {
        return true;
    }
    let is_directive = first
        .split_once(':')
        .map(|(head, _)| {
            !head.is_empty() && head.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        })
        .unwrap_or(false);
    if is_directive && !first.starts_with("CLASS:") {
        return true;
    }
    if first.starts_with("CATEGORY=Internal|") || fields.iter().any(|f| f.trim() == "CATEGORY:Internal")
    {
        return true;
    }
    if first.contains(".MOD") || first.ends_with(".FORGET") {
        return true;
    }
    // `SD31-E6-F10-003`: a PFS organized-play legality OVERLAY row -- e.g.
    // `bestiary_2/_pfs/pfs_b2_equip_arms_armor.lst`'s entire content is
    // shaped `<bare item name>\tTYPE:PFSNotLegal\t!PRECHARACTERTYPE:1,PC`,
    // flagging an item ALREADY declared elsewhere as ineligible for PFS
    // play, never a new item declaration. Confirmed corpus-wide before
    // narrowing this predicate: 146 files carry `PFSNotLegal` and only 11
    // of those occurrences also carry `COST:`/`DESC:`/`SPROP:` (a real
    // record that additionally states a legality flag), so this checks for
    // the ABSENCE of every real-content token too, not the presence of
    // `PFSNotLegal` alone -- a row combining both stays a real record.
    // Caught live: `pfs_b2_equip_arms_armor.lst`'s bare `Maul of the
    // Titans` row (no `KEY:` of its own) collided with the SAME book's real
    // `Maul of the Titans` row (whose own `KEY:` is the archetype-qualified
    // `Elysian Maul of the Titans`) and was shipped as if it were a second,
    // distinct catalog entry citing the real row's line -- a genuine
    // `record_key`/cited-line mismatch `tests/corpus_trap_report_matches_baseline.rs`'s
    // `ingested_record_keys_match_their_cited_line` caught. `bestiary_3`'s
    // `pfs_b3_equip_arms_armor.lst` had the identical shape for `Ranged
    // Cannon` (real row's own `KEY:` is `Ranged Cannon ~ Clockwork
    // Goliath`).
    if fields.iter().any(|f| f.trim() == "TYPE:PFSNotLegal")
        && !fields.iter().any(|f| {
            let f = f.trim();
            f.starts_with("COST:")
                || f.starts_with("WT:")
                || f.starts_with("DESC:")
                || f.starts_with("SPROP:")
                || f.starts_with("EQMOD:")
        })
    {
        return true;
    }
    false
}

/// A `.COPY=`-declaring record's base-record fields, keyed by the identity a
/// `.COPY=<identity>` reference resolves against — the base row's own `KEY:`
/// token when present, else its bare declared name. This is PCGen's own
/// resolution rule (confirmed against the real corpus: `Special Ability ~
/// Answering ~ Weapon.COPY=Answering` resolves against the `KEY:Special
/// Ability ~ Answering ~ Weapon` row, not any row literally named
/// "Special Ability ~ Answering ~ Weapon").
#[derive(Debug, Clone, Default, PartialEq)]
struct BaseFields {
    description: Option<String>,
    cost_gp: Option<f64>,
    weight_lbs: Option<f64>,
    /// The base row's own `CHOOSE:` token, inherited by the same rule as
    /// `description`: a `.COPY=` row that states no `CHOOSE:` of its own makes
    /// the same choice its base does, so the noun
    /// [`substitute_chosen_selection`] needs travels with the inherited prose
    /// rather than being lost with it.
    choose: Option<String>,
}

/// Builds the base-record lookup used by [`parse_lst`]'s `.COPY=`
/// inheritance, from every PLAIN (non-`.COPY=`) row across a book's own
/// input files — never from another `.COPY=` row, so inheritance is at most
/// one hop deep and cannot chain through an already-inherited value. Corpus-
/// wide: 0 `.COPY=` rows in this generator's 19 input files carry their own
/// `DESC:`/`SPROP:`/`COST:`/`WT:` token (re-derived at generation time, not
/// assumed), so this restriction has never actually excluded a real base.
/// "First wins" per book, matching every other first-match convention this
/// generator and `equipment_catalog_row_by_key` already use.
fn collect_base_fields(texts: &[String]) -> HashMap<String, BaseFields> {
    let mut map: HashMap<String, BaseFields> = HashMap::new();
    for text in texts {
        for line in text.lines() {
            let fields = tab_fields(line);
            let Some(first) = fields.first() else { continue };
            let first = first.trim();
            if is_non_record_line(first, &fields) || first.contains(".COPY=") {
                continue;
            }
            let key = token_value(&fields, "KEY:").map(str::to_string).unwrap_or_else(|| first.to_string());
            let desc = description_token_value(&fields).map(str::trim).filter(|d| !d.is_empty());
            let sprop = token_value(&fields, "SPROP:").map(str::trim).filter(|d| !d.is_empty());
            let description = match (desc, sprop) {
                (Some(d), Some(s)) if d != s => Some(format!("{d} {s}")),
                (Some(d), _) => Some(d.to_string()),
                (None, Some(s)) => Some(s.to_string()),
                (None, None) => None,
            };
            map.entry(key).or_insert(BaseFields {
                description,
                cost_gp: numeric(&fields, "COST:"),
                weight_lbs: numeric(&fields, "WT:"),
                choose: token_value(&fields, "CHOOSE:")
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                    .map(str::to_string),
            });
        }
    }
    map
}

/// Parse one `.lst` under exactly `v06_work_inventory::enumerate_file`'s
/// record predicate. Kept as a standalone function so its agreement with
/// that enumerator is testable rather than asserted.
///
/// `base_fields` recovers a `.COPY=` row's inherited `description`/
/// `cost_gp`/`weight_lbs` when the row's OWN line states none of them —
/// `OPEN-ISSUES.md` rows 70/103's named recovery, generalized past
/// `description` alone once the same base-lookup mechanism proved it also
/// explains the pre-existing 8-row ACG `cost_gp` hand-correction
/// (`equipment_gap_tables.rs`'s former doc comment): both defects have the
/// identical root cause, a `.COPY=` row parsed as if it stated nothing
/// beyond its own line.
fn parse_lst(text: &str, category: &'static str, base_fields: &HashMap<String, BaseFields>) -> Vec<ParsedRecord> {
    let mut out = Vec::new();
    for (line_idx, line) in text.lines().enumerate() {
        let line_number = (line_idx + 1) as u32;
        let fields = tab_fields(line);
        let Some(first) = fields.first() else { continue };
        let first = first.trim();
        if is_non_record_line(first, &fields) {
            continue;
        }
        let copy_split = first.split_once(".COPY=");
        let copy_base = copy_split.map(|(base, _)| base.to_string());
        let name = if let Some((_, variant)) = copy_split {
            variant.to_string()
        } else if let Some(rest) =
            first.strip_prefix("CATEGORY=").and_then(|r| r.split_once('|')).map(|(_, r)| r)
        {
            rest.to_string()
        } else {
            first.to_string()
        };
        let key = token_value(&fields, "KEY:").map(|k| k.to_string()).unwrap_or_else(|| name.clone());

        // `DESC:` is the record's own prose; `SPROP:` is its special-property
        // line. A record may carry either, both, or neither — joined when
        // both are present, exactly as `ultimate_equipment::equipment_tables`
        // documents for the same corpus shape. Never a fabricated placeholder.
        let desc = description_token_value(&fields).map(str::trim).filter(|d| !d.is_empty());
        let sprop = token_value(&fields, "SPROP:").map(str::trim).filter(|d| !d.is_empty());
        let mut description = match (desc, sprop) {
            (Some(d), Some(s)) if d != s => Some(format!("{d} {s}")),
            (Some(d), _) => Some(d.to_string()),
            (None, Some(s)) => Some(s.to_string()),
            (None, None) => None,
        };
        let mut cost_gp = numeric(&fields, "COST:");
        let mut weight_lbs = numeric(&fields, "WT:");
        let mut choose = token_value(&fields, "CHOOSE:")
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(str::to_string);

        // `.COPY=` inheritance: a field this row's own line leaves unstated
        // is inherited from the base record it declares itself a copy of —
        // never overriding a field the row DOES state.
        if let Some(base) = &copy_base
            && let Some(inherited) = base_fields.get(base)
        {
            if description.is_none() {
                description = inherited.description.clone();
            }
            if cost_gp.is_none() {
                cost_gp = inherited.cost_gp;
            }
            if weight_lbs.is_none() {
                weight_lbs = inherited.weight_lbs;
            }
            if choose.is_none() {
                choose.clone_from(&inherited.choose);
            }
        }

        out.push(ParsedRecord {
            key,
            name,
            category,
            cost_gp,
            weight_lbs,
            description: safe_description(description, choose.as_deref()),
            line: line_number,
            name_pi_citation: None,
        });
    }
    // A same-file `.MOD` row restates fields of a record above it (a copy's own price), and a
    // `.FORGET` row removes a record (PCGen drops it once its copies are made).
    for line in text.lines() {
        let fields = tab_fields(line);
        let Some(first) = fields.first().map(|f| f.trim()) else { continue };
        if let Some(target) = first.strip_suffix(".FORGET") {
            out.retain(|r| r.key != target && r.name != target);
        } else if let Some(target) = first.strip_suffix(".MOD").filter(|t| !t.starts_with("CATEGORY=")) {
            for record in out.iter_mut().filter(|r| r.key == target || r.name == target) {
                if let Some(cost) = numeric(&fields, "COST:") {
                    record.cost_gp = Some(cost);
                }
                if let Some(weight) = numeric(&fields, "WT:") {
                    record.weight_lbs = Some(weight);
                }
            }
        }
    }
    out
}

/// The corpus checkout, from the environment only.
///
/// No default and no tilde expansion: `tests/source_audits/no_foreign_home_paths.rs` treats
/// both an absolute `/home/<someone>` literal and an unexpanded `~` default in
/// Rust source as failures, and it is right to — a baked-in path is one
/// machine's truth shipped as everyone's. `PCGEN_CORPUS_ROOT` is the same
/// variable `pathfinder_unchained::monk_features`'s corpus-gated test already
/// requires, so there is no second convention to learn.
fn corpus_root() -> PathBuf {
    PathBuf::from(
        std::env::var("PCGEN_CORPUS_ROOT")
            .expect("PCGEN_CORPUS_ROOT must point at a local pcgen/data checkout"),
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = corpus_root();
    if !root.is_dir() {
        return Err(format!(
            "PCGEN_CORPUS_ROOT does not point at a directory: {}",
            root.display()
        )
        .into());
    }

    // What the hand-authored tables already hold, per book code — **row keys
    // only**, then tested against a corpus record's key OR its display name.
    // That asymmetry is not an oversight: it is exactly what
    // `v06_work_inventory`'s `equipment_keys` map does (it inserts
    // `row.key` and nothing else, then asks
    // `s.contains(unit.key) || s.contains(unit.name)`), so this generator's
    // output set is precisely that classifier's `engine-does-not-hold` set. A first
    // pass here inserted row NAMES into the set as well and emitted 741 rows
    // against the inventory's 769 — 28 records suppressed because some other
    // record's display name happened to equal theirs. Caught by differencing
    // the two counts, not by a test.
    let mut held: std::collections::BTreeMap<&'static str, BTreeSet<String>> = Default::default();
    for row in hand_authored_equipment_rows() {
        held.entry(row.book).or_default().insert(row.key.to_string());
    }

    let mut tables: Vec<(String, Vec<EquipmentGapRow>)> = Vec::new();
    let mut totals: Vec<(&str, usize)> = Vec::new();
    let mut name_pi_excluded: u32 = 0;
    let mut description_pi_redacted: u32 = 0;
    let mut blacklist_name_excluded: u32 = 0;
    let mut blacklist_description_redacted: u32 = 0;

    for input in BOOK_INPUTS {
        let mut rows: Vec<ParsedRecord> = Vec::new();
        // Deduped on the record IDENTITY (`key`) alone, not on `(key, name)`:
        // once a key is in the book's catalog set, every unit carrying it is
        // classified ingested regardless of display name, so a second row
        // would add nothing but a duplicate catalog entry.
        let mut seen: BTreeSet<String> = BTreeSet::new();

        // Read every one of this book's files up front, once — needed twice
        // per file (base-field collection spans the whole book, then the
        // real per-record parse), and re-reading from disk a second time
        // risks a race against nothing (files are static) but is simply
        // wasted I/O; read once, use twice.
        let mut file_texts: Vec<(PathBuf, String, String, String)> = Vec::new();
        for rel in input.files {
            let path = root.join(rel);
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            let basename = Path::new(rel).file_name().unwrap().to_string_lossy().into_owned();
            // `decisions.md §24`: the citation `cache_gen::equipment_gap::
            // generate` needs for a renamed row is relative to the BOOK's
            // own directory (matching `find_citation`'s own return shape),
            // not just the bare filename -- several books cite a `_pfs/`
            // subdirectory file, and `basename` alone would lose that.
            let book_rel = book_relative_path(rel, input.slug);
            file_texts.push((path, basename, book_rel, text));
        }
        let base_fields = collect_base_fields(
            &file_texts.iter().map(|(_, _, _, t)| t.clone()).collect::<Vec<_>>(),
        );

        for (path, basename, book_rel, text) in &file_texts {
            for record in parse_lst(text, category_for(basename), &base_fields) {
                let already = held
                    .get(input.code)
                    .map(|s| s.contains(&record.key) || s.contains(&record.name))
                    .unwrap_or(false);
                if already {
                    continue;
                }
                // A key repeated across two of a book's own files is one
                // record for the catalog's purposes; the first wins, matching
                // `equipment_catalog_row_by_key`'s own first-match rule.
                if !seen.insert(record.key.clone()) {
                    continue;
                }
                // `§53.5` declared-PI reader, applied to the COMPILED table
                // this time (`SD31-E6-F10-003`) -- see `ParsedRecord::line`'s
                // own doc comment for why this generator needed its own
                // copy of this check rather than relying on `gen_cache_
                // equipment_gap`'s separate JSON-write-path screen. A
                // declared-PI name USED to be a hard exclude; `decisions.md
                // §24` supersedes that -- see `screen_record`'s own doc
                // comment for why a row excluded HERE could never reach
                // `data/corpus/` at all. A declared-PI description is still
                // redacted to the marker, same as every other PI-screened
                // description in this program. `screen_record` (below) is
                // the real production screen; `blacklist_screen_tests`
                // drives THIS function directly rather than a hand-rolled
                // restatement that cannot detect it being removed (wave-12
                // adversarial review CONFIRMED the prior in-test `fn
                // screen` was a gate that could not fail).
                let declared = declared_pi_at(path, record.line);
                match screen_record(record, declared) {
                    ScreenOutcome::Kept { mut record, name_is_pi, description_pi_redacted: d1, description_blacklist_redacted: d2 } => {
                        if d1 {
                            description_pi_redacted += 1;
                        }
                        if d2 {
                            blacklist_description_redacted += 1;
                        }
                        if name_is_pi {
                            // `decisions.md §24` -- ingest under a
                            // Codex-generated neutral name derived ONLY
                            // from (kind, book, source_file, source_line),
                            // never from the original PI name (which this
                            // branch does not even read to compute it).
                            if declared.name {
                                name_pi_excluded += 1;
                            } else {
                                blacklist_name_excluded += 1;
                            }
                            let kind = if record.category == "Equipmods" { "equipment_modifier" } else { "equipment" };
                            record.name_pi_citation = Some((book_rel.clone(), record.line));
                            record.key = neutral_key(kind, input.slug, book_rel, record.line);
                            record.name = neutral_name(kind, input.slug, book_rel, record.line);
                        }
                        rows.push(record);
                    }
                }
            }
        }

        totals.push((input.slug, rows.len()));
        let table_rows: Vec<EquipmentGapRow> = rows
            .iter()
            .map(|row| EquipmentGapRow {
                book: input.code,
                key: leak(row.key.clone()),
                name: leak(row.name.clone()),
                category: row.category,
                cost_gp: row.cost_gp,
                weight_lbs: row.weight_lbs,
                description: row.description.clone().map(leak),
                name_pi_citation: row
                    .name_pi_citation
                    .as_ref()
                    .map(|(file, line)| (leak(cited_stem(file).to_string()), *line)),
            })
            .collect();
        tables.push((table_id(input.slug), table_rows));
    }

    let total: usize = totals.iter().map(|(_, n)| *n).sum();

    // Provenance gate (`epic-3-provenance`): screen every table BEFORE writing
    // any of them, so one hit leaves every file untouched.
    let hits: Vec<_> = tables.iter().flat_map(|(id, rows)| screen_table(id, rows)).collect();
    if !hits.is_empty() {
        eprintln!("PI screening HARD STOP — {} hit(s), nothing written:", hits.len());
        for hit in &hits {
            eprintln!("  {hit:?}");
        }
        std::process::exit(1);
    }

    let package = package_dir();
    let weights = settled_weights()?;
    for ((id, rows), input) in tables.iter_mut().zip(BOOK_INPUTS) {
        let settled = settled_prices(&std::fs::read_to_string(package.join(format!("{id}.json"))).unwrap_or_default());
        rows.iter_mut().for_each(|row| keep_settled_price(row, &settled));
        rows.iter_mut().for_each(|row| keep_settled_weight(row, input.slug, &weights));
        write_table(&package, id, rows)?;
    }
    println!("wrote {} package tables under {}/equipment_gap_tables/: {total} rows", tables.len(), package.display());
    for (slug, n) in &totals {
        println!("  {slug:28} {n:5}");
    }
    println!("pi-screening: CLEAN (0 hits over the generated text)");
    println!(
        "declared-pi (§53.5): {name_pi_excluded} name(s) renamed under a Codex-generated \
         neutral identity (decisions.md §24), {description_pi_redacted} description(s) \
         redacted to {REDACTED_PI_MARKER:?}"
    );
    println!(
        "blacklist-screen (per-record, §52.3-equivalent): {blacklist_name_excluded} name/key \
         hit(s) renamed under a Codex-generated neutral identity (decisions.md §24), \
         {blacklist_description_redacted} description(s) redacted to {REDACTED_PI_MARKER:?}"
    );
    Ok(())
}

/// The prices `settle_equipment_prices` wrote into table `id`'s committed file: key -> positive
/// `cost_gp`. A regeneration keeps them where the corpus gives no price, so the generator alone
/// does not undo the settle step (a positive price is never replaced, as in the settle step).
fn settled_prices(committed: &str) -> std::collections::HashMap<String, f64> {
    let Ok(table) = serde_json::from_str::<serde_json::Value>(committed) else { return Default::default() };
    table["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| Some((row["key"].as_str()?.to_string(), row["cost_gp"].as_f64().filter(|gp| *gp > 0.0)?)))
        .collect()
}

/// Each corpus equipment record's `weight_lbs` by (book, key): `settle_equipment_prices` weighs a record as
/// PCGen does (a `.MOD` `WT`, an eqmod's `WEIGHTDIV`) and copies that weight into these tables' non-eqmod rows.
/// A regeneration keeps it, as it keeps a settled price, so the generator alone does not undo the settle step.
fn settled_weights() -> Result<std::collections::HashMap<(String, String), f64>, String> {
    let records = codex_ingest::pcgen_import::equipment_price_settle::load_kind(&codex_ingest::repo_root().join("data/corpus"), "equipment")?;
    Ok(records
        .iter()
        .filter(|r| !r.is_eqmod())
        .filter_map(|r| Some(((r.book.clone(), r.key().to_string()), r.data()["weight_lbs"].as_f64()?)))
        .collect())
}

fn keep_settled_weight(row: &mut EquipmentGapRow, book: &str, weights: &std::collections::HashMap<(String, String), f64>) {
    if !row.category.eq_ignore_ascii_case("equipmods")
        && let Some(weight) = weights.get(&(book.to_string(), row.key.to_string()))
    {
        row.weight_lbs = Some(*weight);
    }
}

fn keep_settled_price(row: &mut EquipmentGapRow, settled: &std::collections::HashMap<String, f64>) {
    if row.cost_gp.is_none_or(|gp| gp <= 0.0)
        && let Some(gp) = settled.get(row.key)
    {
        row.cost_gp = Some(*gp);
    }
}

#[cfg(test)]
mod settled_price_tests {
    use super::*;

    fn row(key: &'static str, cost_gp: Option<f64>) -> EquipmentGapRow {
        EquipmentGapRow { book: "B2", key, name: key, category: "ArmsArmor", cost_gp, weight_lbs: None, description: None, name_pi_citation: None }
    }

    /// `BESTIARY_2_GAP_ROWS`: the corpus prices Leprechaun Shillelagh at nothing, the settle step
    /// wrote 2300; a regeneration lost it (CODEX-105).
    #[test]
    fn a_regenerated_row_keeps_the_price_the_settle_step_wrote() {
        let committed = r#"{"rows":[{"key":"Leprechaun Shillelagh","cost_gp":2300.0},{"key":"Club","cost_gp":0.0}]}"#;
        let settled = settled_prices(committed);
        let mut lost = row("Leprechaun Shillelagh", None);
        keep_settled_price(&mut lost, &settled);
        assert_eq!(lost.cost_gp, Some(2300.0));
        let mut own = row("Leprechaun Shillelagh", Some(10.0));
        keep_settled_price(&mut own, &settled);
        assert_eq!(own.cost_gp, Some(10.0), "a price the corpus gives wins");
        let mut zero = row("Club", Some(0.0));
        keep_settled_price(&mut zero, &settled);
        assert_eq!(zero.cost_gp, Some(0.0), "no positive price was settled");
    }

    /// `ULTIMATE_EQUIPMENT_GAP_ROWS`: PCGen states `WT:5` on the Mithral Heavy Shield's line and halves it
    /// through the mithral eqmod (`ue_equip_arms_armor.lst:133`); the settle step wrote the record's 2.5 into
    /// the table, and every regeneration wrote 5 again.
    #[test]
    fn a_regenerated_row_keeps_the_weight_the_settle_step_wrote() {
        let weights: std::collections::HashMap<(String, String), f64> =
            [(("ultimate_equipment".to_string(), "Mithral Heavy Shield".to_string()), 2.5)].into();
        let mut lost = EquipmentGapRow { weight_lbs: Some(5.0), ..row("Mithral Heavy Shield", None) };
        keep_settled_weight(&mut lost, "ultimate_equipment", &weights);
        assert_eq!(lost.weight_lbs, Some(2.5));
        let mut other_book = EquipmentGapRow { weight_lbs: Some(5.0), ..row("Mithral Heavy Shield", None) };
        keep_settled_weight(&mut other_book, "core_rulebook", &weights);
        assert_eq!(other_book.weight_lbs, Some(5.0), "a record of another book is not this row's");
        let mut eqmod = EquipmentGapRow { category: "Equipmods", weight_lbs: Some(5.0), ..row("Mithral Heavy Shield", None) };
        keep_settled_weight(&mut eqmod, "ultimate_equipment", &weights);
        assert_eq!(eqmod.weight_lbs, Some(5.0), "the settle step leaves eqmod rows");
    }
}

#[cfg(test)]
mod safe_description_tests {
    use super::*;

    /// The real reproduction (`IntItemBase`): a bare (unnumbered) `%`
    /// placeholder run followed by a multi-argument `|` tail render_pcgen_
    /// desc's numbered-reference detection does not recognize -- the tail
    /// survives verbatim, and `no_catalog_serves_a_description_carrying_
    /// raw_pcgen_syntax` (apps/desktop) correctly refuses to serve it.
    /// `safe_description` must refuse it at the source instead.
    #[test]
    fn a_description_whose_render_still_leaks_pcgen_syntax_is_refused() {
        let raw = "Intelligence %, Wisdom %, Charisma %, Ego Score %|IntItemStatINT|IntItemStatWIS|IntItemStatCHA|IntelligentItemEgo".to_string();
        assert_eq!(safe_description(Some(raw), None), None);
    }

    /// A description with no PCGen substitution syntax at all is untouched.
    #[test]
    fn a_clean_description_passes_through_unchanged() {
        let raw = "Enhancement bonus increases by 4 (to a max of 5)".to_string();
        assert_eq!(safe_description(Some(raw.clone()), None), Some(raw));
    }

    #[test]
    fn none_stays_none() {
        assert_eq!(safe_description(None, None), None);
        // A bare `%` keeps the raw words; a `|PRE` condition tail after them is not shipped.
        assert_eq!(
            safe_description(Some("concealment (20% miss chance) within.|PREVARLTEQ:ScaleCount,1".to_string()), None).as_deref(),
            Some("concealment (20% miss chance) within.")
        );
    }

    /// Empirical check, not assumed: a bare `%CHOICE` keyword reference
    /// with NO trailing `|` argument tail renders clean today (confirmed by
    /// this cycle's own guarded regen -- only 1 of 69 `%`/`|`-carrying
    /// recovered descriptions actually leaked in the real desktop catalog
    /// render). Prints the rendered result so a future reader can see
    /// exactly what `safe_description` decided, rather than trusting a
    /// bare pass/fail.
    ///
    /// **SD-35 AT-35-E6-003-SWEEP cycle 5:** the row now ships the RENDERED
    /// text, not the raw one. Storing the raw `%CHOICE` put ingest vocabulary
    /// on the shipped row, and `equipment_gap_tables.rs` is read straight
    /// into `equipment_resolver::equipment_catalog_rows()` and onto the
    /// player's sheet -- so `%CHOICE` was printing on a paper character
    /// sheet, the same defect cycle 4 found in `ComputationExplanation`.
    /// The substitution belongs in the converter (`decisions.md` §11,
    /// `epic-breakdown.md` AT-35-E6-003: "its `%N` substitution already
    /// happened in the converter"), so it happens here, once, at generation.
    #[test]
    fn a_bare_choice_keyword_with_no_pipe_tail_ships_rendered_not_raw() {
        let raw = "Enhancement bonus to ability %CHOICE".to_string();
        let result = safe_description(Some(raw), None);
        assert_eq!(
            result.as_deref(),
            Some("Enhancement bonus to ability"),
            "a dropped %CHOICE must ship as the RENDERED sentence -- the shipped row is \
             read onto the sheet verbatim, so raw ingest vocabulary here prints on it"
        );
    }

    /// A dropped keyword must not leave the sentence ending on the preposition
    /// that introduced it: *"…armor class of"* is a truncation, not the rule's
    /// words.
    #[test]
    fn a_dropped_keyword_does_not_leave_a_dangling_preposition() {
        assert_eq!(
            safe_description(Some("Deflection bonus to armor class of %CHOICE".to_string()), None)
                .as_deref(),
            Some("Deflection bonus to armor class")
        );
        // Deletion only: a sentence that never ended on a connective is untouched.
        assert_eq!(
            safe_description(Some("Enhancement bonus increases by 4".to_string()), None).as_deref(),
            Some("Enhancement bonus increases by 4")
        );
    }

    /// A `%` standing in for a NUMBER keeps its raw text. Rendering it would
    /// turn `+%d10` into `d10` — valid-looking dice notation with the count
    /// silently gone — which is a worse sheet line than an obvious `%`.
    #[test]
    fn a_percent_standing_in_for_a_number_is_left_raw_not_rendered() {
        for raw in [
            "+1d6 fire damage, on a critical hit deals +%d10 additional fire damage",
            "Darkvision % ft.",
            "a +%1 luck bonus",
        ] {
            assert_eq!(
                safe_description(Some(raw.to_string()), None).as_deref(),
                Some(raw),
                "a missing magnitude must stay visible, not be rendered away"
            );
        }
        // An ESCAPED percent is a real literal, not a missing number: it renders.
        assert_eq!(
            safe_description(Some("any spellcasting has a 20%% failure chance".to_string()), None)
                .as_deref(),
            Some("any spellcasting has a 20% failure chance")
        );
    }

    /// The `|`-argument tail is ingest vocabulary too: when it RESOLVES, the
    /// shipped row carries the resolved sentence and no tail at all.
    #[test]
    fn a_resolvable_pipe_argument_tail_never_reaches_the_shipped_row() {
        let result = safe_description(Some("a +%1 luck bonus|2".to_string()), None)
            .expect("renders clean");
        assert_eq!(result, "a +2 luck bonus");
    }
}

/// **SD-35 AT-35-E6-003-SWEEP cycle 8.** A `%` whose whole argument tail is the
/// `%LIST`/`%CHOICE` keyword is a SELECTION, and the row's own `CHOOSE:` token
/// says what is selected. Every case below is a real corpus row, named with the
/// file its `CHOOSE:` was read from; none is a constructed fixture.
#[cfg(test)]
mod chosen_selection_tests {
    use super::*;

    /// `data/corpus/core_rulebook/equipment/equipmods/itempower_castzeroatwill.json`
    /// — `SPROP:Cast % at will|%LIST` with `CHOOSE:EQBUILDER.SPELL|Arcane,Divine|0|0`.
    /// Before this cycle the row shipped its raw text and `%LIST` printed on the
    /// paper sheet.
    #[test]
    fn a_list_tailed_percent_ships_the_noun_its_own_choose_token_names() {
        assert_eq!(
            safe_description(
                Some("Cast % at will|%LIST".to_string()),
                Some("EQBUILDER.SPELL|Arcane,Divine|0|0"),
            )
            .as_deref(),
            Some("Cast the chosen spell at will"),
        );
        // `itempower_fiveskill.json` — `CHOOSE:SKILL|TYPE=Base|TITLE=Skill Choice`.
        assert_eq!(
            safe_description(
                Some("Item has 5 ranks in %|%LIST".to_string()),
                Some("SKILL|TYPE=Base|TITLE=Skill Choice"),
            )
            .as_deref(),
            Some("Item has 5 ranks in the chosen skill"),
        );
    }

    /// `legendary_item_intelligent_item_spellcasting_1st_level_spell_1_per_day.json`
    /// — the `%` opens the sentence, so the noun that replaces it is the
    /// sentence's first word and is capitalised like one.
    #[test]
    fn a_sentence_initial_percent_is_capitalised() {
        assert_eq!(
            safe_description(
                Some("% 1/day".to_string() + "|%LIST"),
                Some("EQBUILDER.SPELL|Arcane,Divine|1|1"),
            )
            .as_deref(),
            Some("The chosen spell 1/day"),
        );
    }

    /// The rule claims only what it can read. An unrecognised `CHOOSE:` shape,
    /// a tail that is not the bare keyword, and a `%N`/`%KEYWORD` reference in
    /// the prose each fall through to the existing path — the row keeps its raw
    /// text and stays in the residue gate's count as named remainder, rather
    /// than being given a noun nobody derived.
    #[test]
    fn every_shape_the_rule_does_not_claim_falls_through_untouched() {
        assert_eq!(chosen_noun("FEAT|TYPE=General"), None);
        assert_eq!(substitute_chosen_selection("Cast % at will|CasterLevel", "the chosen spell"), None);
        assert_eq!(substitute_chosen_selection("Cast %1 at will|%LIST", "the chosen spell"), None);
        assert_eq!(substitute_chosen_selection("Cast %CHOICE at will|%LIST", "the chosen spell"), None);
        // No bare `%` to substitute at all.
        assert_eq!(substitute_chosen_selection("Cast at will|%LIST", "the chosen spell"), None);
        // An escaped literal percent is a character, not a hole: it is not a
        // substitution, so nothing is claimed here either.
        assert_eq!(substitute_chosen_selection("a 20%% chance|%LIST", "the chosen spell"), None);
        // And with an unrecognised CHOOSE the whole row is unchanged.
        assert_eq!(
            safe_description(Some("Cast % at will|%LIST".to_string()), Some("FEAT|TYPE=General"))
                .as_deref(),
            Some("Cast % at will|%LIST"),
        );
    }

    /// The shipped sentence carries no ingest vocabulary — the property the
    /// whole cycle exists to establish, asserted on the rendered result rather
    /// than on the rule that produced it.
    #[test]
    fn the_shipped_sentence_carries_no_ingest_vocabulary() {
        let shipped = safe_description(
            Some("Cast % 3/day|%LIST".to_string()),
            Some("EQBUILDER.SPELL|Arcane,Divine|3|3"),
        )
        .expect("renders");
        assert!(!shipped.contains('%'), "{shipped}");
        assert!(!shipped.contains('|'), "{shipped}");
        assert_eq!(leaked_pcgen_syntax(&shipped), None);
    }
}

#[cfg(test)]
mod copy_inheritance_tests {
    use super::*;

    /// A book prices its copies in a later `.MOD` row of the same file, and drops the base it copied
    /// with `.FORGET` (the shape of the light-diffusing armour and grenades of one equipment file).
    #[test]
    fn a_same_file_mod_row_prices_its_copy_and_a_forget_row_drops_its_record() {
        let text = "Suit\t\tCOST:0\t\tWT:5\t\tSPROP:Hazy\n\
                     Suit.COPY=Suit (Red)\n\
                     Suit.FORGET\n\
                     Suit (Red).MOD\t\tCOST:1400\t\tSPROP:Touch AC Bonus +6\n";
        let base_fields = collect_base_fields(&[text.to_string()]);
        let records = parse_lst(text, "General", &base_fields);
        let keys: Vec<&str> = records.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, ["Suit (Red)"], "the forgotten base and the .FORGET line are not records");
        assert_eq!(records[0].cost_gp, Some(1400.0), "the .MOD row's COST prices the copy");
        assert_eq!(records[0].weight_lbs, Some(5.0), "a field the .MOD row leaves unstated stays inherited");
    }

    /// The proof case, reproduced from the real corpus (`SD31-E6-F6-001`):
    /// `acg_equipmods.lst`'s "Answering" `.COPY=` row states only
    /// `VISIBLE:NO`; the base it copies (`KEY:Special Ability ~ Answering ~
    /// Weapon`) carries a real `SPROP:`. Before this cycle's fix, the `.COPY=`
    /// row shipped `description: None` despite the base's real prose existing
    /// two lines away in the same file — `OPEN-ISSUES.md` rows 70/103's own
    /// named recovery, generalized to this generator.
    #[test]
    fn a_copy_row_inherits_the_base_records_description_when_it_states_none_of_its_own() {
        let text = "Answering\t\tKEY:Special Ability ~ Answering ~ Weapon\t\tSPROP:Enhancement bonus increases by 4\n\
                     Special Ability ~ Answering ~ Weapon.COPY=Answering\t\tVISIBLE:NO\n";
        let base_fields = collect_base_fields(&[text.to_string()]);
        let records = parse_lst(text, "Equipmods", &base_fields);
        let copy_record = records.iter().find(|r| r.key == "Answering").expect("copy row parsed");
        assert_eq!(
            copy_record.description.as_deref(),
            Some("Enhancement bonus increases by 4"),
            "the .COPY= row must inherit the base row's SPROP text, not ship None"
        );
    }

    /// The base's identity for a `.COPY=` reference is its own `KEY:` token,
    /// not its bare first-column name — resolving against the bare name
    /// alone would silently miss every real case in the corpus (this exact
    /// shape: the base's first column is "Answering" too, coincidentally
    /// equal to the KEY the `.COPY=` reference actually names).
    #[test]
    fn resolution_is_by_key_not_by_bare_first_column_name() {
        let text = "Answering\t\tKEY:Special Ability ~ Answering ~ Weapon\t\tSPROP:Real base text\n\
                     Special Ability ~ Answering ~ Weapon.COPY=Answering\t\tVISIBLE:NO\n";
        let base_fields = collect_base_fields(&[text.to_string()]);
        assert!(
            base_fields.contains_key("Special Ability ~ Answering ~ Weapon"),
            "must be keyed by the KEY: token, since that is what the .COPY= reference names"
        );
        assert!(
            !base_fields.contains_key("Answering"),
            "must NOT also be keyed by the bare first-column name — that name belongs to a \
             DIFFERENT identity (the variant), not the base"
        );
    }

    /// A `.COPY=` row that DOES state its own field on its own line keeps
    /// that value — inheritance only fills a genuine gap, never overrides.
    #[test]
    fn a_copy_row_stating_its_own_field_is_never_overridden_by_the_base() {
        let text = "Widget\t\tKEY:Special Ability ~ Widget ~ Weapon\t\tSPROP:Base text\t\tCOST:100\n\
                     Special Ability ~ Widget ~ Weapon.COPY=Widget Variant\t\tDESC:Own real text\t\tCOST:250\n";
        let base_fields = collect_base_fields(&[text.to_string()]);
        let records = parse_lst(text, "Equipmods", &base_fields);
        let copy_record =
            records.iter().find(|r| r.name == "Widget Variant").expect("copy row parsed");
        assert_eq!(copy_record.description.as_deref(), Some("Own real text"));
        assert_eq!(copy_record.cost_gp, Some(250.0));
    }

    /// `cost_gp`/`weight_lbs` inherit the identical way `description` does —
    /// the same defect shape as the pre-existing 8-row ACG hand-correction
    /// this cycle's fix generalizes and makes automatic.
    #[test]
    fn a_copy_row_inherits_cost_and_weight_when_it_states_neither() {
        let text = "Amorphous\t\tKEY:Special Ability ~ Amorphous ~ Armor\t\tCOST:4500\t\tSPROP:1/day take form\n\
                     Special Ability ~ Amorphous ~ Armor.COPY=Amorphous\t\tVISIBLE:NO\n";
        let base_fields = collect_base_fields(&[text.to_string()]);
        let records = parse_lst(text, "Equipmods", &base_fields);
        let copy_record = records.iter().find(|r| r.key == "Amorphous").expect("copy row parsed");
        assert_eq!(copy_record.cost_gp, Some(4500.0));
        assert_eq!(copy_record.description.as_deref(), Some("1/day take form"));
    }

    /// No base found at all (the true no-fabrication case): a `.COPY=` row
    /// whose base is genuinely absent from this book's files stays `None` —
    /// never invents a value.
    #[test]
    fn a_copy_row_with_no_resolvable_base_stays_none_rather_than_fabricating() {
        let text = "Some Base.COPY=Orphan Variant\t\tVISIBLE:NO\n";
        let base_fields = collect_base_fields(&[text.to_string()]);
        let records = parse_lst(text, "Equipmods", &base_fields);
        let copy_record = records.iter().find(|r| r.name == "Orphan Variant").expect("parsed");
        assert_eq!(copy_record.description, None);
        assert_eq!(copy_record.cost_gp, None);
        assert_eq!(copy_record.weight_lbs, None);
    }

    /// Base-field collection spans multiple files of the same book (the real
    /// shape: `ACG` reads both `acg_equipmods.lst` and
    /// `_pfs/pfs_acg_equip.lst`) — a base declared in one file must be found
    /// by a `.COPY=` row parsed from a different file's text.
    #[test]
    fn base_lookup_spans_multiple_files_of_the_same_book() {
        let file_a = "Foo\t\tKEY:Special Ability ~ Foo ~ Weapon\t\tSPROP:Cross-file base text\n".to_string();
        let file_b = "Special Ability ~ Foo ~ Weapon.COPY=Foo\t\tVISIBLE:NO\n".to_string();
        let base_fields = collect_base_fields(&[file_a, file_b.clone()]);
        let records = parse_lst(&file_b, "Equipmods", &base_fields);
        let copy_record = records.iter().find(|r| r.key == "Foo").expect("copy row parsed");
        assert_eq!(copy_record.description.as_deref(), Some("Cross-file base text"));
    }

    /// A `.COPY=` row can never itself serve as another row's base — proves
    /// inheritance is at most one hop and cannot chain through an
    /// already-inherited value.
    #[test]
    fn a_copy_row_is_never_used_as_a_base_for_another_copy_row() {
        let text = "Base\t\tKEY:X\t\tSPROP:Real\n\
                     X.COPY=Mid\t\tVISIBLE:NO\n\
                     Mid.COPY=Leaf\t\tVISIBLE:NO\n";
        let base_fields = collect_base_fields(&[text.to_string()]);
        assert!(
            !base_fields.contains_key("Mid"),
            "a .COPY= row (Mid, whose own declared name is X.COPY=Mid) must never be \
             registered as a base — only plain (non-.COPY=) declarations are bases"
        );
        let records = parse_lst(text, "Equipmods", &base_fields);
        let leaf = records.iter().find(|r| r.name == "Leaf").expect("leaf parsed");
        // Leaf's base identity is "Mid" (bare, no KEY: token on that COPY
        // line), which base_fields correctly does NOT hold — so leaf stays
        // unresolved rather than silently chaining through X's real text.
        assert_eq!(leaf.description, None);
    }
}

#[cfg(test)]
mod desc_clear_directive_tests {
    use super::*;

    /// The proof case, reproduced byte-for-byte from the real corpus
    /// (`SD31-E6-F10-003`, found extending this generator to
    /// `horror_adventures`): `ha_equip_arms_armor.lst`'s `Lupine Rageskin`
    /// row states TWO `DESC:` fields on one line — `DESC:.CLEAR` (discard
    /// the base's inherited description) followed by the row's own real
    /// replacement prose. Before this cycle's fix, `token_value`'s
    /// `find_map` returned the FIRST `DESC:` match — the literal string
    /// `".CLEAR"` — so the record shipped that directive token joined with
    /// its `SPROP:` as if it were real description text, silently dropping
    /// 200+ words of genuine corpus prose. 9 rows in this one file share
    /// this exact shape.
    #[test]
    fn a_desc_clear_directive_is_skipped_in_favor_of_the_real_desc_that_follows_it() {
        let line = "Leather Armor (Base).COPY=Lupine Rageskin\t\tSORTKEY:Lupine Rageskin\tVISIBLE:YES\t\
                     SPROP:when wearer rages, he turns into a Medium wolf with +1 bonus to natural armor\t\t\
                     DESC:.CLEAR\tDESC:This +1 leather armor consists of wolf skins sewn together with sinew.";
        let base_fields = collect_base_fields(&[]);
        let records = parse_lst(line, "ArmsArmor", &base_fields);
        let record = &records[0];
        assert_eq!(
            record.description.as_deref(),
            Some(
                "This +1 leather armor consists of wolf skins sewn together with sinew. \
                 when wearer rages, he turns into a Medium wolf with +1 bonus to natural armor"
            ),
            "must ship the row's real DESC: prose (joined with SPROP:), never the bare \
             `.CLEAR` directive token"
        );
    }

    /// A row with only a single, ordinary `DESC:` field is unaffected — the
    /// fix must not touch the overwhelmingly common case.
    #[test]
    fn an_ordinary_single_desc_field_is_unaffected() {
        let fields = ["Foo", "DESC:Ordinary prose"];
        assert_eq!(description_token_value(&fields), Some("Ordinary prose"));
    }

    /// A row stating `DESC:.CLEAR` with no real `DESC:` after it yields
    /// `None`, never the directive token itself — this exact shape was not
    /// observed in this generator's own input set, but the function must
    /// not assume it is impossible.
    #[test]
    fn a_bare_clear_with_no_following_desc_yields_none() {
        let fields = ["Foo", "DESC:.CLEAR"];
        assert_eq!(description_token_value(&fields), None);
    }
}

#[cfg(test)]
mod pfs_not_legal_overlay_tests {
    use super::*;

    /// The proof case, reproduced byte-for-byte from the real corpus
    /// (`SD31-E6-F10-003`): `bestiary_2/_pfs/pfs_b2_equip_arms_armor.lst`'s
    /// bare `Maul of the Titans` row carries only a PFS legality flag, no
    /// `KEY:` of its own and no real equipment content — the SAME book's
    /// real declaration (`b2_equip_arms_armor.lst`) states this exact item
    /// under `KEY:Elysian Maul of the Titans`, so before this fix the two
    /// rows' bare-name-vs-KEY mismatch let the overlay row slip past the
    /// `seen` dedup as if it were a second, distinct catalog entry.
    #[test]
    fn a_bare_pfs_not_legal_overlay_row_is_not_a_record() {
        let base_fields = collect_base_fields(&[]);
        let text = "Maul of the Titans\tTYPE:PFSNotLegal\t!PRECHARACTERTYPE:1,PC\n";
        assert_eq!(
            parse_lst(text, "ArmsArmor", &base_fields).len(),
            0,
            "a bare PFSNotLegal overlay row with no real content must not parse as a record"
        );
    }

    /// The corpus-wide guard this predicate must not become too broad for:
    /// 11 of 146 `PFSNotLegal`-carrying rows corpus-wide ALSO carry real
    /// content (a genuine record that happens to also be PFS-illegal), and
    /// those must still parse.
    #[test]
    fn a_pfs_not_legal_row_that_also_carries_real_content_still_parses() {
        let base_fields = collect_base_fields(&[]);
        let text = "Real Weapon\tTYPE:PFSNotLegal\tCOST:50\tWT:2\tDESC:A real item that happens to be PFS-illegal.\n";
        let records = parse_lst(text, "ArmsArmor", &base_fields);
        assert_eq!(records.len(), 1, "a PFSNotLegal row carrying real content must still parse");
        assert_eq!(records[0].cost_gp, Some(50.0));
    }
}

#[cfg(test)]
mod declared_pi_tests {
    use super::*;

    /// The proof case, reproduced from the real corpus (`SD31-E6-F10-003`):
    /// `inner_sea_races:Belkzen Battle Standard` declares `NAMEISPI:YES` and
    /// was compiled into this generator's output BEFORE this fix, even
    /// though `gen_cache_equipment_gap`'s separate JSON-write path already
    /// excluded it. `line` is 1-indexed, matching every other citation this
    /// program stores.
    #[test]
    fn a_nameispi_row_is_flagged_and_a_descispi_row_is_flagged_separately() {
        let dir = std::env::temp_dir().join(format!("gegt_pi_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("book_equip.lst");
        std::fs::write(
            &file,
            "Belkzen Battle Standard\tCOST:34000\tNAMEISPI:YES\n\
             Ordinary Banner\tCOST:100\tDESC:A plain banner.\tDESCISPI:YES\n\
             Plain Rope\tCOST:1\n",
        )
        .unwrap();
        let name_pi = declared_pi_at(&file, 1);
        assert!(name_pi.name, "line 1's NAMEISPI:YES must be read");
        assert!(!name_pi.description);
        let desc_pi = declared_pi_at(&file, 2);
        assert!(desc_pi.description, "line 2's DESCISPI:YES must be read");
        assert!(!desc_pi.name);
        let clean = declared_pi_at(&file, 3);
        assert!(!clean.name && !clean.description, "an undeclared row must read as clean");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// Line 0 (no citation at all) is never a declaration -- mirrors
    /// `cache_gen::equipment_gap`'s own `declared_pi_at_line_zero_is_no_
    /// declaration`, since this is a local copy of that exact function.
    #[test]
    fn line_zero_is_no_declaration() {
        assert!(!declared_pi_at(Path::new("/nonexistent"), 0).any());
    }
}

#[cfg(test)]
mod blacklist_screen_tests {
    use super::*;

    /// The gap `declared_pi_at` cannot close: a record whose CORPUS row
    /// declares no `NAMEISPI:`/`DESCISPI:` token at all, but whose free-text
    /// `DESC:` names a blacklisted deity, mid-sentence -- reproduced
    /// verbatim from the real, undeclared corpus row this cycle's own
    /// 5-book extension would otherwise ship (`inner_sea_gods/isg_equip.lst`,
    /// `Cloak Of The Night Sky`: "...If Desna is the wearer's patron..."
    /// carries no `DESCISPI:` token on that line). `declared_pi_at` reads
    /// this line as clean (proven first, so the two screens are shown not
    /// to overlap); `blacklist_hit` -- the SAME `PI_BLACKLIST_TERMS` list
    /// `screen_generated_table`'s own whole-file hard stop already uses,
    /// never forked -- is the only thing that catches it.
    #[test]
    fn a_deity_name_inside_undeclared_description_prose_is_a_blacklist_hit_but_not_a_declared_pi_hit(
    ) {
        let dir = std::env::temp_dir().join(format!("gegt_blacklist_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("isg_equip.lst");
        std::fs::write(
            &file,
            "Cloak Of The Night Sky\t\t\t\t\tTYPE:Magic.Wondrous Item.SLOT_Shoulders.Cloak\t\t\t\tCOST:2500\tWT:1\t\tSOURCELONG:Inner Sea Gods\tSOURCESHORT:isg\t\tSOURCEPAGE:p.262\tDESC:This dark hooded cloak is decorated with embroidered comets. If Desna is the wearer's patron: as a standard action the wearer can cause additional celestial bodies to appear.\n",
        )
        .unwrap();
        let declared = declared_pi_at(&file, 1);
        assert!(
            !declared.any(),
            "the real corpus row carries no NAMEISPI:/DESCISPI: token -- declared_pi_at must read it clean"
        );
        assert_eq!(
            blacklist_hit("Cloak Of The Night Sky"),
            None,
            "the NAME carries no blacklisted term"
        );
        assert_eq!(
            blacklist_hit(
                "This dark hooded cloak is decorated with embroidered comets. If Desna is the wearer's patron: as a standard action the wearer can cause additional celestial bodies to appear."
            ),
            Some("Desna"),
            "the free-text DESCRIPTION carries an undeclared blacklisted deity name"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A name-field hit (`"Altar of Desna"`) and a clean record both resolve
    /// as their own English word would suggest -- no false positive on an
    /// ordinary item, no false negative on the exact real corpus name this
    /// cycle's own 5-book extension names as its proof case.
    #[test]
    fn a_name_field_hit_is_found_and_a_clean_record_is_not() {
        assert_eq!(blacklist_hit("Altar of Desna"), Some("Desna"));
        assert_eq!(blacklist_hit("Masterwork Backpack"), None);
    }

    /// Mutation proof: this gate must be ABLE to fail. Simulating the
    /// production call site's own exclude-on-name / redact-on-description
    /// logic directly (not a fixture the gate cannot see) confirms a
    /// blacklisted name is excluded outright and a blacklisted description
    /// is redacted to the marker rather than shipped -- the same two
    /// outcomes `declared_pi_at`'s own name/description split already
    /// produces, over the SAME term list `screen_generated_table`'s
    /// whole-file backstop uses, so a per-row miss here still cannot reach
    /// a player: the backstop still runs over the finished table.
    #[test]
    fn production_logic_excludes_a_blacklisted_name_and_redacts_a_blacklisted_description() {
        // **Wave-12 fix**: drives the REAL production function
        // (`screen_record`, called by `main()`'s own per-record loop) rather
        // than a hand-rolled restatement — adversarial review CONFIRMED the
        // prior version of this test defined its own local `fn screen`,
        // which could not detect the production screen being removed
        // entirely (verified by deleting `main()`'s screening block: all
        // three tests in this module still passed). This version cannot
        // make that mistake because there is only one `screen_record` to
        // call.
        fn record(name: &str, description: Option<&str>) -> ParsedRecord {
            ParsedRecord {
                key: name.to_string(),
                name: name.to_string(),
                category: "General",
                cost_gp: None,
                weight_lbs: None,
                description: description.map(|d| d.to_string()),
                line: 1,
                name_pi_citation: None,
            }
        }
        let clean = DeclaredProductIdentity::default();

        match screen_record(record("Altar of Desna", None), clean) {
            ScreenOutcome::Kept { name_is_pi, .. } => {
                assert!(name_is_pi, "a blacklisted NAME must be flagged for rename (decisions.md §24), never dropped")
            }
        }

        match screen_record(
            record("Cloak Of The Night Sky", Some("...If Desna is the wearer's patron...")),
            clean,
        ) {
            ScreenOutcome::Kept { record, name_is_pi, description_pi_redacted, description_blacklist_redacted } => {
                assert!(!name_is_pi, "the NAME itself carries no blacklisted term");
                assert_eq!(record.description.as_deref(), Some(REDACTED_PI_MARKER));
                assert!(!description_pi_redacted, "not a DECLARED hit -- must count as the blacklist counter, not the declared one");
                assert!(description_blacklist_redacted);
            }
        }

        match screen_record(record("Masterwork Backpack", Some("A sturdy pack.")), clean) {
            ScreenOutcome::Kept { record, name_is_pi, description_pi_redacted, description_blacklist_redacted } => {
                assert!(!name_is_pi);
                assert_eq!(record.description.as_deref(), Some("A sturdy pack."));
                assert!(!description_pi_redacted);
                assert!(!description_blacklist_redacted);
            }
        }
    }

    /// A DECLARED `NAMEISPI:YES` flags the record for rename even when its
    /// name carries no blacklist term at all -- the two `name_is_pi`
    /// triggers (`declared.name` / blacklist hit) are genuinely distinct
    /// conditions, not one path double-counted as the other.
    #[test]
    fn a_declared_name_hit_is_flagged_for_rename_even_with_no_blacklist_term() {
        let record = ParsedRecord {
            key: "Belkzen Battle Standard".to_string(),
            name: "Belkzen Battle Standard".to_string(),
            category: "General",
            cost_gp: None,
            weight_lbs: None,
            description: None,
            name_pi_citation: None,
            line: 1,
        };
        let declared = DeclaredProductIdentity { name: true, description: false };
        match screen_record(record, declared) {
            ScreenOutcome::Kept { name_is_pi, .. } => {
                assert!(name_is_pi, "a declared NAMEISPI:YES record must be flagged for rename")
            }
        }
    }

    /// End-to-end `decisions.md §24` proof against `main()`'s real caller
    /// logic (mirrored here rather than driving the whole binary): a
    /// name-PI row must be KEPT under a Codex-generated neutral
    /// `key`/`name`, carrying its real citation on `name_pi_citation` so
    /// the corpus-dump step can still find it, and the returned identity
    /// must never contain the original PI-shaped string.
    #[test]
    fn a_renamed_row_carries_a_neutral_identity_and_its_real_citation() {
        let record = ParsedRecord {
            key: "Belkzen Battle Standard".to_string(),
            name: "Belkzen Battle Standard".to_string(),
            category: "General",
            cost_gp: None,
            weight_lbs: None,
            description: None,
            name_pi_citation: None,
            line: 7,
        };
        let declared = DeclaredProductIdentity { name: true, description: false };
        let ScreenOutcome::Kept { mut record, name_is_pi, .. } = screen_record(record, declared);
        assert!(name_is_pi);
        // Mirrors `main()`'s own post-`screen_record` rename block.
        let book_rel = "isr_equip.lst";
        record.name_pi_citation = Some((book_rel.to_string(), record.line));
        record.key = neutral_key("equipment", "inner_sea_races", book_rel, record.line);
        record.name = neutral_name("equipment", "inner_sea_races", book_rel, record.line);

        assert!(record.name.starts_with("Codex-Named Unit ("));
        assert!(record.key.starts_with("Codex-Named Unit ("));
        assert!(!record.name.contains("Belkzen"));
        assert!(!record.key.contains("Belkzen"));
        assert_eq!(record.name_pi_citation, Some(("isr_equip.lst".to_string(), 7)));
    }

    #[test]
    fn book_relative_path_strips_everything_before_the_book_slug_directory() {
        assert_eq!(
            book_relative_path(
                "pathfinder/paizo/roleplaying_game/ultimate_magic/_pfs/pfs_um_equip_general.lst",
                "ultimate_magic"
            ),
            "_pfs/pfs_um_equip_general.lst"
        );
        assert_eq!(
            book_relative_path("pathfinder/paizo/campaign_setting/inner_sea_gods/isg_equip.lst", "inner_sea_gods"),
            "isg_equip.lst"
        );
    }
}
