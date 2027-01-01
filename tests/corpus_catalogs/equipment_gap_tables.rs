//! The corpus equipment gap lane: every `equipment`/`equipment_modifier`
//! record belonging to an already-compiled book that no hand-authored
//! per-book table holds.
//!
//! These tests pin the properties that make the lane real rather than
//! decorative: the rows reach `equipment_catalog_rows()` (the one function
//! both the desktop catalog and the headless cost resolver read), they add a
//! book the catalog could not serve at all before, they never fabricate a
//! price, and — the non-regression that matters most — every key the
//! hand-authored tables already answered still resolves to the identical
//! hand-authored row at the identical price.

use codex::rules_core::equipment_resolver::{
    equipment_catalog_row_by_key, equipment_catalog_rows, hand_authored_equipment_rows,
    EQUIPMENT_BOOK_UW,
};
use codex::rules_core::rules_catalog::equipment_gap_tables::equipment_gap_rows;

/// The generator's own per-book output, re-derived here from the table rather
/// than transcribed from its stdout. Each figure is that book's
/// `engine-does-not-hold` `equipment` + `equipment_modifier` unit count in
/// `docs/work-inventory.json` at the time this lane landed.
const EXPECTED_PER_BOOK: &[(&str, usize)] = &[
    // `SD31-E6-F10-002`, `decisions.md §9`: 3 of CRB's original 335 gap
    // rows (`Rock (Small)`, `Rock (Medium)`, `Poison (Violet Venom)`)
    // moved to `"B1"` -- both source `.lst` files (under the shared
    // `core_essentials` library) carry an uncommented `SOURCELONG:Bestiary`
    // header, so the re-attribution rule Decision 9 already applies to
    // `monster_ability`/`race_trait`/`race` reaches these 3 equipment rows
    // too. 332 + 3 = 335, the total is unchanged.
    ("CRB", 332),
    ("B1", 3),
    ("APG", 37),
    // 50 -> 48: the two `.FORGET` directive rows (`Dust Knuckles.FORGET`, `False Face.FORGET`) are not items.
    ("ACG", 48),
    ("ARG", 15),
    ("UC", 20),
    ("UI", 7),
    // `SD31-E6-F10-003`: 65 -> 64. Extending this generator's own
    // `declared_pi_at` check over the full compiled table (built for the 8
    // new books below) caught a genuine, pre-existing PI leak this cycle
    // did not introduce: `ultimate_equipment:"Elysian Shield"` declares
    // `NAMEISPI:YES` in the real corpus and was shipping unscreened here.
    // SD-32 `decisions.md §24`: 64 -> 65. The declared-PI row above is no
    // longer excluded whole -- it is INCLUDED under a Codex-generated
    // neutral name (`name_pi_citation` carries its real citation).
    ("UE", 65),
    ("UPSI", 113),
    ("UW", 127),
    // `SD31-E6-F10-003`: 8 further already-compiled books extended into the
    // gap lane, same "no hand-authored table" shape as `UW` above. Each
    // figure is that book's `engine-does-not-hold` `equipment` + `equipment_
    // modifier` population net of its own declared-PI exclusions (12
    // corpus-wide this cycle; `inner_sea_races` -1, `inner_sea_world_guide`
    // -7, `bestiary_4` -3, `ultimate_equipment` -1 above) and, for `B2`/
    // `B3`, net of 1 bare PFS organized-play legality OVERLAY row each
    // (`is_non_record_line`'s `PFSNotLegal` extension): `bestiary_2/_pfs/
    // pfs_b2_equip_arms_armor.lst`'s bare `Maul of the Titans` row (no
    // `KEY:` of its own) and `bestiary_3/_pfs/pfs_b3_equip_arms_armor.lst`'s
    // bare `Ranged Cannon` row were each shipping as a spurious SECOND
    // catalog entry citing the SAME book's real, differently-`KEY:`-ed
    // declaration (`Elysian Maul of the Titans`, `Ranged Cannon ~
    // Clockwork Goliath`) -- a genuine `record_key`/cited-line mismatch
    // `tests/corpus_trap_report_matches_baseline.rs`'s
    // `ingested_record_keys_match_their_cited_line` caught.
    ("OA", 119),
    ("HA", 117),
    // SD-32 `decisions.md §24`: 71 -> 72 (`inner_sea_races`), 46 -> 53
    // (`inner_sea_world_guide`, +7), 5 -> 8 (`bestiary_4`, +3) -- each
    // book's declared-PI/blacklist exclusions are no longer excluded
    // whole; they are INCLUDED under a Codex-generated neutral name.
    ("ISR", 72),
    ("ISWG", 53),
    ("MC", 49),
    ("B2", 7),
    ("B3", 8),
    ("B4", 8),
    // `SD31-E6-F10-004`: 5 further already-compiled books, the ones
    // `SD31-E6-F10-003` deliberately left out of the batch above because
    // their real corpus text hit `screen_generated_table`'s whole-file
    // blacklist hard stop (`OPEN-ISSUES.md` row 186). Reachable now that a
    // per-record `blacklist_hit` pre-filter excludes/redacts only the
    // individual offending rows -- the whole-file hard stop is unchanged
    // and still runs over the finished table (0 hits, confirmed). Each
    // figure is that book's row count after both the declared-PI reader
    // (`ISG` -2, `MYTHIC` -4, no hits for the other 3) and the new
    // blacklist screen (9 name/key exclusions corpus-wide across the 5) net
    // out.
    // SD-32 `decisions.md §24`: each book's declared-PI/blacklist name
    // exclusions are no longer excluded whole -- they are INCLUDED under a
    // Codex-generated neutral name (`name_pi_citation` carries the real
    // citation). 125 -> 150 (`inner_sea_gods`, +25), 252 -> 255
    // (`mythic_adventures`, +3), 65 -> 72 (`inner_sea_combat`, +7),
    // 34 -> 42 (`inner_sea_intrigue`, +8), 5 -> 6
    // (`book_of_the_damned_volume_2`, +1).
    ("ISG", 150),
    ("MYTHIC", 255),
    ("ISC", 72),
    ("ISI", 42),
    ("BOTD2", 6),
    // SD-32 T9 onboarding (card 11), `decisions.md §19` PI sign-off: two
    // more already-compiled books extended into the gap lane. Both figures
    // are that book's `engine-does-not-hold` equipment population, re-derived
    // directly against `fresh_inventory.json`, net of the generator's own
    // declared-PI/blacklist screens (0 hits for either book -- confirmed
    // via this generator's own stdout at the pinned oracle).
    ("ISTEM", 43),
    // SD-32 T9 residual (`decisions.md §20`): 6 -> 68. `cache_gen::equipment_
    // gap`'s `book_routing` had no arm for `"ISM"` (nor `"ISTEM"`/`"AG"`
    // above/below) at all -- the config table generated these rows but the
    // cache writer's `let Some(..) = book_routing(book) else { continue }`
    // silently dropped every one before it ever reached `data/corpus/`.
    // Fixed in `cache_gen::equipment_gap::book_routing`. Separately,
    // `ism_equipmods.lst` was deliberately left out of this book's citation
    // files on a stale "zero engine-does-not-hold equipment units for that file"
    // claim; re-derived against the pinned oracle, 62 `engine-does-not-hold`
    // `equipment_modifier` units cite it. Both fixed together: 6 + 62 = 68.
    ("ISM", 68),
    // SD-32 T9 residual: `adventurers_guide` had no `BOOK_INPUT` entry at
    // all before this cycle -- the single largest un-covered `equipment`
    // population (115 `engine-does-not-hold` units, re-derived against the pinned
    // oracle). 97 of the 115 resolve to a real citation and clear PI
    // screening; the remainder are unresolved citations or PI exclusions,
    // both reported by the generator's own stdout, not fabricated to close
    // the gap.
    // SD-32 `decisions.md §24`: 97 -> 115 (+18). The PI exclusions above
    // are no longer excluded whole -- they are INCLUDED under a
    // Codex-generated neutral name.
    // SD-32 T9 onboarding (card 11) group C, `decisions.md §20` residual:
    // `ag_equipmods.lst` was simply absent from `adventurers_guide`'s
    // `BOOK_INPUTS` `files` list -- the book's one real `equipment_modifier`
    // object ("Medium Grey Maiden Plate" ~ "Special Ability ~ Agile Maiden
    // ~ Armor") was never read at all. Added back in: 115 -> 116 (+1).
    ("AG", 116),
    // SD-32 T9 residual: `ultimate_magic` (`EQUIPMENT_BOOK_UM`, already
    // routed in the compiled catalog) had no `BOOK_INPUT` entry either, but
    // its real residual (19 `engine-does-not-hold` equipment units) turns out to be
    // status `unknown`/`ingested-magnitude` in `docs/work-inventory.json`,
    // not `status == "engine-does-not-hold"` -- this generator's own selection
    // predicate (see its module doc comment) only covers the latter, so 0
    // rows land here. The config entry is added (harmless, additive) and
    // the real residual is named as a next-cycle item rather than widening
    // this generator's predicate untested in the same cycle.
    ("UM", 0),
    // SD-32 `sd32-beginner-box-ingest` (`decisions.md §27b`): `beginner_box`
    // had no `BOOK_INPUT` entry at all -- an inherited "will not be brought
    // in" carve-out `§27b` overturns. 19 = the book's whole `equipment`-kind
    // population (`docs/work-inventory.json`), all 19 resolve to a real
    // citation and clear PI screening except one (`bbox_equip_magic_items.
    // lst:16`, a declared/blacklisted name INCLUDED under a Codex-generated
    // neutral identity per `decisions.md §24`, not excluded).
    ("BB", 19),
    // The two Player Companion books added through the one book table: each figure is the book's
    // `equipment` + `equipment_modifier` units in `docs/work-inventory.pathfinder-1e-added.json`
    // (AA2 258, of them 3 under a Codex-generated neutral name; MTT 91), equal to the rows of its
    // generated table.
    ("AA2", 258),
    ("MTT", 91),
    // Adventurer's Armory, added the same way: 293 equipment + 18 equipment_modifier units, of them
    // 9 under a Codex-generated neutral name.
    ("AA", 311),
    // Technology Guide, added the same way: 239 equipment (215 declared + 24 `.COPY=`) + 43
    // equipment_modifier rows + 1 `.FORGET` row (Scatterlight Suit) the corpus writer skips.
    ("TG", 281),
    ("MHH", 140),
    // Animal Archive: 133 equipment + 2 equipment_modifier rows (`gen_equipment_gap_tables` stdout: 135).
    ("ANAR", 135),
    // Martial Arts Handbook: 13 equipment + 2 equipment_modifier rows (`gen_equipment_gap_tables` stdout: 15).
    ("MAH", 15),
    // Advanced Class Origins: 37 equipment + 6 equipment_modifier rows (`gen_equipment_gap_tables` stdout: 43).
    ("ACO", 43),
    // Occult Origins: 1 equipment row (`gen_equipment_gap_tables` stdout: 1).
    ("OO", 1),
    // Haunted Heroes Handbook: 13 equipment rows (`gen_equipment_gap_tables` stdout: 13).
    ("HHH", 13),
    // heroes_of_golarion: 8 equipment rows (`gen_equipment_gap_tables` stdout: 8).
    ("HEOG", 8),
    ("BOTB", 1),
    ("AandL", 163),
    ("AquA", 33),
    ("CTR", 36),
    ("CoG", 1),
    ("CoS", 6),
    ("CotR", 7),
    ("DM", 44),
    ("DW", 3),
    ("PFSFG", 68),
    ("AM", 145),
    ("ASoL", 9),
    ("AoE", 29),
    ("DUNG", 5),
    ("GTTRK", 6),
    ("HOTJ", 2),
    ("PCFG", 31),
    ("RG", 26),
    ("SOS", 179),
    ("AMH", 49),
    ("ArcA", 17),
    ("BM", 40),
    ("BOS", 36),
    ("BOTE", 13),
    ("BotM", 21),
    ("BOTN", 6),
    ("CAC", 34),
    ("COB", 11),
    ("COC", 27),
    ("COP", 13),
    ("DA", 4),
    ("DD", 17),
    ("DHH", 21),
    ("DTT", 54),
    ("AP10", 13),
    ("AP11", 3),
    ("AP115", 5),
    ("AP116", 3),
    ("AP117", 1),
    ("AP118", 3),
    ("AP12", 8),
    ("AP13", 1),
    ("AP14", 3),
    ("AP15", 3),
    ("AP16", 8),
    ("AP17", 2),
    ("AP18", 1),
    ("AP55", 11),
    ("AP61", 16),
    ("AP67", 11),
    ("AP73", 9),
    ("AP8", 8),
    ("AP9", 3),
    ("BOG", 3),
    ("CEOD", 8),
    ("COTCTPG", 16),
    ("DH", 29),
    ("DOG", 1),
    ("DSH", 41),
    ("EMH", 23),
    ("EOG", 18),
    ("FAP", 14),
    ("FF", 27),
    ("FOB", 14),
    ("GHH", 24),
    ("GNOG", 10),
    ("GOOG", 11),
    ("HAOG", 15),
    ("HH", 12),
    ("HHB", 15),
    ("HOTHC", 19),
    ("HOTS", 25),
    ("HOTW", 32),
    ("ISP", 1),
    ("KOG", 24),
    ("KOTIS", 11),
    ("LOFPG", 8),
    ("LOTFW", 10),
    ("MM", 69),
    ("MMF", 103),
    ("MO", 6),
    ("MSH", 10),
    ("MagTT", 11),
    ("PATHR", 1),
    ("PFSP", 7),
    ("POTIS", 34),
    ("POTN", 14),
    ("PSand", 16),
    ("PotR", 10),
    ("PotS", 22),
    ("QAC", 6),
    ("QGTTE", 2),
    ("ROWPG", 1),
    ("RTT", 61),
    ("RotR", 35),
    ("SDPG", 13),
    ("SMH", 6),
    ("SSPG", 1),
    ("STLC", 9),
    ("TEOG", 9),
    ("USH", 26),
    ("VBOL", 29),
    ("WMH", 9),
];

#[test]
fn the_gap_lane_carries_one_row_per_previously_engine_does_not_hold_unit() {
    let total: usize = equipment_gap_rows().count();
    let expected: usize = EXPECTED_PER_BOOK.iter().map(|(_, n)| *n).sum();
    assert_eq!(
        total, expected,
        "gap row count moved; regenerate with `cargo run --bin gen_equipment_gap_tables` and \
         re-derive the per-book figures from docs/work-inventory.json before changing them"
    );
    assert_eq!(
        total, 5457,
        "3268 = 3270 - 2 (advanced_class_guide: the two `.FORGET` directive rows dropped, `cargo run --bin gen_equipment_gap_tables` stdout). 3270 = 3269 + 1 (blood_of_the_beast, BOTB: 1 equipment_modifier row, `cargo run --bin gen_equipment_gap_tables` stdout). 3269 = 3261 + 8 (heroes_of_golarion, HEOG: 8 equipment rows, `cargo run --bin gen_equipment_gap_tables` stdout). 3261 = 3248 + 13 (haunted_heroes_handbook, HHH: 13 equipment rows, `cargo run --bin gen_equipment_gap_tables` stdout). 3248 = 3247 + 1 (occult_origins, OO: 1 equipment row, `cargo run --bin gen_equipment_gap_tables` stdout). 3247 = 3204 + 43 (advanced_class_origins, ACO: 37 equipment + 6 equipment_modifier rows, `cargo run --bin gen_equipment_gap_tables` stdout). 3204 = 3189 + 15 (martial_arts_handbook, MAH: 13 equipment + 2 equipment_modifier rows, `cargo run --bin gen_equipment_gap_tables` stdout). 3189 = 3054 + 135 (animal_archive, ANAR: 133 equipment + 2 equipment_modifier rows, `cargo run --bin gen_equipment_gap_tables` stdout). 3054 = 2914 + 140 (monster_hunters_handbook, MHH: 140 rows, `cargo run --bin gen_equipment_gap_tables` stdout). 2914 = 2633 + 281 (technology_guide, TG: 283 rows less the base its `.FORGET` row drops and that `.FORGET` line). 2633 = 2322 + 311 (adventurers_armory, AA). 2322 = 1973 + 349 (the two added Player Companion books: AA2 258 + MTT 91, see \
         EXPECTED_PER_BOOK). 1973 = 1954 + 19 (`decisions.md §27b`: `beginner_box` \
         had no BOOK_INPUT entry at all -- see EXPECTED_PER_BOOK's `BB` entry above). \
         1954 = 1953 + 1 (the book-onboarding pass, group C, `decisions.md §20` residual: \
         `ag_equipmods.lst` was absent from adventurers_guide's BOOK_INPUTS, so its one real \
         equipment_modifier object was never read; AG 115 -> 116, see EXPECTED_PER_BOOK above). \
         1953 = 1879 + 74 (`decisions.md §24`: a declared-PI or blacklisted-name row is \
         no longer excluded from this table whole -- it is INCLUDED under a Codex-generated \
         neutral name/key, `name_pi_citation` carrying its real citation forward so `cache_gen::\
         equipment_gap` can still resolve it; 65 declared + 9 blacklist across 10 books: UE +1, \
         ISR +1, ISWG +7, B4 +3, ISG +25, MYTHIC +3, ISC +7, ISI +8, BOTD2 +1, AG +18). \
         1879 = 1720 + 159 new (the book-onboarding residual, `decisions.md §20`: ISM's routing fix + \
         its recovered ism_equipmods.lst citations raise ISM 6 -> 68 (+62), the new AG book \
         adds 97, the new UM book adds 0). 1720 = 1671 + 49 (2 books, the book-onboarding pass \
         card 11: inner_sea_temples 43 + inner_sea_magic 6) = 1190 + 481 new (5 books, \
) - 35 declared-PI exclusions - 9 blacklist name/key exclusions \
         (both net of redactions, which keep the record)"
    );
}

#[test]
fn every_books_gap_row_count_is_pinned() {
    for (code, expected) in EXPECTED_PER_BOOK {
        let actual = equipment_gap_rows().filter(|row| row.book == *code).count();
        assert_eq!(actual, *expected, "gap row count for book {code}");
    }
}

#[test]
fn every_gap_row_reaches_the_shared_catalog() {
    let catalog = equipment_catalog_rows();
    assert_eq!(
        catalog.len(),
        hand_authored_equipment_rows().len() + equipment_gap_rows().count(),
        "the catalog must be exactly the hand tables plus the gap rows — no row dropped, \
         none double-counted"
    );
    // Not a length check alone: a sample of real identities must be findable.
    for row in equipment_gap_rows() {
        assert!(
            catalog.iter().any(|c| c.key == row.key && c.book == row.book),
            "gap row {:?} ({}) never reached equipment_catalog_rows()",
            row.key,
            row.book
        );
    }
}

#[test]
fn ultimate_wilderness_reaches_the_catalog_only_through_the_gap_lane() {
    assert!(
        !hand_authored_equipment_rows().iter().any(|r| r.book == EQUIPMENT_BOOK_UW),
        "UW has no hand-authored equipment table; if one lands, this lane's UW rows are \
         duplicates and must be regenerated"
    );
    let uw = equipment_catalog_rows().iter().filter(|r| r.book == EQUIPMENT_BOOK_UW).count();
    assert_eq!(uw, 127, "every UW catalog row comes from the gap lane");
}

#[test]
fn widening_leaves_every_hand_authored_key_resolving_to_its_original_row() {
    // The gap rows are chained LAST precisely so first-match key lookup is
    // unchanged. Proven, not asserted: for every hand-authored key, the row
    // the shared resolver returns is a hand-authored one with the same price.
    for hand in hand_authored_equipment_rows() {
        let resolved = equipment_catalog_row_by_key(hand.key)
            .unwrap_or_else(|| panic!("hand-authored key {:?} no longer resolves", hand.key));
        // Compared by VALUE, not by pointer: `equipment_catalog_rows()` owns a
        // copied `Vec`, so every row it hands back is a distinct allocation
        // from the hand table's own — a first draft used `std::ptr::eq` and
        // failed on `Arrow (Base)` for that reason alone, not because the row
        // was wrong.
        let original = hand_authored_equipment_rows()
            .iter()
            .find(|h| h.key == hand.key)
            .expect("just iterated it");
        assert_eq!(
            resolved, original,
            "key {:?} now resolves to a different row than its first hand-authored one",
            hand.key
        );
    }
}

#[test]
fn no_gap_row_fabricates_an_identity_or_a_price() {
    for row in equipment_gap_rows() {
        assert!(!row.key.is_empty(), "empty key");
        assert!(!row.name.is_empty(), "empty name on {:?}", row.key);
        assert!(!row.book.is_empty(), "empty book on {:?}", row.key);
        assert!(
            matches!(row.category, "General" | "ArmsArmor" | "MagicItems" | "Equipmods"),
            "unknown category {:?} on {:?}",
            row.category,
            row.key
        );
        if let Some(cost) = row.cost_gp {
            assert!(cost.is_finite() && cost >= 0.0, "nonsense cost on {:?}", row.key);
        }
        if let Some(weight) = row.weight_lbs {
            assert!(weight.is_finite() && weight >= 0.0, "nonsense weight on {:?}", row.key);
        }
        if let Some(desc) = row.description {
            assert!(!desc.trim().is_empty(), "empty description on {:?}", row.key);
        }
    }
}

#[test]
fn a_real_priced_row_and_a_real_honestly_unpriced_row_are_both_present() {
    // A lane that emitted `None` for every price would pass every check above
    // while having ingested nothing usable.
    let priced = equipment_gap_rows().filter(|r| r.cost_gp.is_some()).count();
    assert!(priced > 0, "not one gap row carries a real corpus COST: token");
    let unpriced = equipment_gap_rows().filter(|r| r.cost_gp.is_none()).count();
    assert!(
        unpriced > 0,
        "every row priced is itself suspicious — PCGen formula costs must stay None, not be \
         evaluated into a fabricated flat number"
    );
}
