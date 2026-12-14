#[allow(unused_imports)]
pub(crate) use super::*;

mod spell_use;

/// v0.6 alpha swarm: the "later cycle" the four bounded MVP spellcasting
/// ceilings explicitly deferred to.
///
/// `WIZARD_SPELLBOOK_SUPPORTED_MAX_LEVEL`,
/// `ARCANIST_SPELLBOOK_SUPPORTED_MAX_LEVEL`,
/// `WARPRIEST_SPELLBOOK_SUPPORTED_MAX_LEVEL` and
/// `ORACLE_KNOWN_SPELLS_SUPPORTED_MAX_LEVEL` each shipped at 3 because only
/// levels 1-3 of their per-level tables had been transcribed and verified.
/// These tests pin the REAL remaining rows, transcribed literally from the
/// PCGen corpus (see each table function's own doc comment for the exact
/// file and line range), at levels 4, 10 and 20 -- not merely "the ceiling
/// diagnostic no longer fires". A wrong number here is worse than a blocked
/// class, so every row asserted below is the raw corpus row.
///
/// Rows are compared as `Vec` rather than fixed-width arrays so each
/// assertion expresses the intended width (10 columns, spell levels 0-9)
/// independently of the array type it is compared against.
#[cfg(test)]
mod spellcasting_level_cap_widening_tests {
    use super::{
        arcanist_base_spells_per_day, oracle_spells_known_table, warpriest_base_spells_per_day,
        wizard_base_spells_per_day, ARCANIST_SPELLBOOK_SUPPORTED_MAX_LEVEL,
        ORACLE_KNOWN_SPELLS_SUPPORTED_MAX_LEVEL, WARPRIEST_SPELLBOOK_SUPPORTED_MAX_LEVEL,
        WIZARD_SPELLBOOK_SUPPORTED_MAX_LEVEL,
    };

    /// Build one expected row from the corpus's own comma-separated `CAST:`/
    /// `KNOWN:` shape: trailing/absent columns and explicit `0`s both mean an
    /// inaccessible ("--") spell level.
    fn row(cols: &[i16]) -> Vec<Option<i16>> {
        let mut out: Vec<Option<i16>> =
            cols.iter().map(|c| if *c > 0 { Some(*c) } else { None }).collect();
        out.resize(10, None);
        out
    }

    /// All four ceilings must now cover the full 1-20 class-level range.
    #[test]
    fn every_bounded_spellcasting_ceiling_now_covers_all_twenty_levels() {
        assert_eq!(WIZARD_SPELLBOOK_SUPPORTED_MAX_LEVEL, 20);
        assert_eq!(ARCANIST_SPELLBOOK_SUPPORTED_MAX_LEVEL, 20);
        assert_eq!(WARPRIEST_SPELLBOOK_SUPPORTED_MAX_LEVEL, 20);
        assert_eq!(ORACLE_KNOWN_SPELLS_SUPPORTED_MAX_LEVEL, 20);
    }

    /// `cr_classes.lst:306` / `:312` / `:322` (`CLASS:Wizard` level
    /// progression `CAST:` rows).
    #[test]
    fn wizard_spells_per_day_matches_the_raw_corpus_cast_rows() {
        assert_eq!(wizard_base_spells_per_day(4).to_vec(), row(&[4, 3, 2]), "cr_classes.lst:306");
        assert_eq!(
            wizard_base_spells_per_day(10).to_vec(),
            row(&[4, 4, 4, 3, 3, 2]),
            "cr_classes.lst:312"
        );
        assert_eq!(
            wizard_base_spells_per_day(20).to_vec(),
            row(&[4, 4, 4, 4, 4, 4, 4, 4, 4, 4]),
            "cr_classes.lst:322"
        );
        // The already-shipped, independently-verified level 1-3 rows must be
        // preserved byte-for-byte by this widening.
        assert_eq!(wizard_base_spells_per_day(1).to_vec(), row(&[3, 1]), "cr_classes.lst:303");
        assert_eq!(wizard_base_spells_per_day(3).to_vec(), row(&[4, 2, 1]), "cr_classes.lst:305");
    }

    /// `acg_abilities_class.lst:77`, `KEY:Arcanist ~ Spells Prepared`
    /// `BONUS:VAR|ArcanistPreparedLVL_*` formulas evaluated at each level.
    #[test]
    fn arcanist_spells_prepared_matches_the_raw_corpus_bonus_var_formulas() {
        assert_eq!(arcanist_base_spells_per_day(4).to_vec(), row(&[6, 3, 1]));
        assert_eq!(arcanist_base_spells_per_day(10).to_vec(), row(&[9, 5, 4, 3, 2, 1]));
        assert_eq!(arcanist_base_spells_per_day(20).to_vec(), row(&[9, 5, 5, 4, 4, 4, 3, 3, 3, 3]));
        assert_eq!(arcanist_base_spells_per_day(1).to_vec(), row(&[4, 2]));
        assert_eq!(arcanist_base_spells_per_day(3).to_vec(), row(&[5, 3]));
    }

    /// `acg_classes.lst:394` / `:400` / `:410` (`CLASS:Warpriest` level
    /// progression `CAST:` rows). Warpriest is a 6-level caster: spell
    /// levels 7-9 are never accessible, even at class level 20.
    #[test]
    fn warpriest_spells_per_day_matches_the_raw_corpus_cast_rows() {
        assert_eq!(
            warpriest_base_spells_per_day(4).to_vec(),
            row(&[4, 3, 1]),
            "acg_classes.lst:394"
        );
        assert_eq!(
            warpriest_base_spells_per_day(10).to_vec(),
            row(&[5, 5, 4, 3, 1]),
            "acg_classes.lst:400"
        );
        assert_eq!(
            warpriest_base_spells_per_day(20).to_vec(),
            row(&[5, 5, 5, 5, 5, 5, 5]),
            "acg_classes.lst:410"
        );
        assert_eq!(warpriest_base_spells_per_day(1).to_vec(), row(&[3, 1]), "acg_classes.lst:391");
        assert_eq!(warpriest_base_spells_per_day(3).to_vec(), row(&[4, 3]), "acg_classes.lst:393");

        let level20 = warpriest_base_spells_per_day(20);
        for (spell_level, slot) in level20.iter().enumerate().skip(7) {
            assert_eq!(
                *slot, None,
                "Warpriest is a 6-level caster: spell level {spell_level} must stay inaccessible"
            );
        }
    }

    /// `apg_classes.lst:118` / `:124` / `:134` (`CLASS:Oracle` level
    /// progression `KNOWN:` rows).
    #[test]
    fn oracle_spells_known_matches_the_raw_corpus_known_rows() {
        assert_eq!(oracle_spells_known_table(4).to_vec(), row(&[6, 3, 1]), "apg_classes.lst:118");
        assert_eq!(
            oracle_spells_known_table(10).to_vec(),
            row(&[9, 5, 4, 3, 2, 1]),
            "apg_classes.lst:124"
        );
        assert_eq!(
            oracle_spells_known_table(20).to_vec(),
            row(&[9, 5, 5, 4, 4, 4, 3, 3, 3, 3]),
            "apg_classes.lst:134"
        );
        assert_eq!(oracle_spells_known_table(1).to_vec(), row(&[4, 2]), "apg_classes.lst:115");
        assert_eq!(oracle_spells_known_table(3).to_vec(), row(&[5, 3]), "apg_classes.lst:117");
    }

    /// An out-of-range class level stays a real "no such class level"
    /// sentinel for all four tables -- widening the ceiling must not turn an
    /// out-of-range level into a silently-populated row.
    #[test]
    fn out_of_range_levels_still_return_a_fully_empty_row() {
        for level in [0u8, 21u8] {
            assert_eq!(wizard_base_spells_per_day(level).to_vec(), row(&[]), "level {level}");
            assert_eq!(arcanist_base_spells_per_day(level).to_vec(), row(&[]), "level {level}");
            assert_eq!(warpriest_base_spells_per_day(level).to_vec(), row(&[]), "level {level}");
            assert_eq!(oracle_spells_known_table(level).to_vec(), row(&[]), "level {level}");
        }
    }
}

/// v0.6 alpha swarm: the four classes whose last remaining blockers were
/// **spellcasting-shaped** -- Alchemist and Investigator (prepared
/// extracts), Warpriest (prepared spellbook), Bloodrager (its own spell
/// list plus the Bloodline slot its bonus spells hang off).
///
/// Every assertion here runs the SAME canonical seeds
/// `compose_character_input` (`apps/desktop/src-tauri/src/pf1_adapter.rs`)
/// applies at creation time, so a passing test is a claim about what a
/// real freshly created character of that class does in the shipped app,
/// not about a hypothetical hand-built input.
#[cfg(test)]
mod spellcasting_shaped_class_closure_tests {
    use super::{
        build_pilot_headless_receipt, compute_pilot_base_chassis, AcquisitionMode,
        CharacterClassLevel, CharacterInput, HeadlessReceiptStatus, ALCHEMIST_CLASS_ID,
        ALCHEMIST_DISCOVERY_CHOICE_ID,
        ARCANE_BLOODRAGER_BLOODLINE_SELECTION, BLOODRAGER_BLOODLINE_CHOICE_ID,
        BLOODRAGER_CLASS_ID, CANONICAL_EXTRACT_SPELL_ID, DESTRUCTION_BLESSING_SELECTION,
        FERAL_MUTAGEN_DISCOVERY_SELECTION, INVESTIGATOR_CLASS_ID, INVESTIGATOR_TALENT_CHOICE_ID,
        RESILIENCY_TALENT_SELECTION, WARPRIEST_BLESSING_CHOICE_ID, WARPRIEST_CLASS_ID,
        WARPRIEST_STARTER_SPELL_ID,
    };
    use crate::rules_core::character_input::{
        load_character_input_fixture, SelectedChoice, SpellSelection,
    };

    const FIGHTER_LEVEL_1_FIXTURE: &str = include_str!(
        "../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"
    );

    fn choice(set: &str, selection: &str) -> SelectedChoice {
        SelectedChoice {
            choice_set_id: set.to_owned(),
            selection_id: selection.to_owned(),
        }
    }

    fn spell(spell_id: &str, class_id: &str, mode: AcquisitionMode) -> SpellSelection {
        SpellSelection {
            spell_id: spell_id.to_owned(),
            source_class_id: class_id.to_owned(),
            acquisition_mode: mode,
        }
    }

    /// The exact canonical seeds `compose_character_input` applies, per class.
    fn canonical_seeds(class_id: &str) -> (Vec<SelectedChoice>, Vec<SpellSelection>) {
        match class_id {
            ALCHEMIST_CLASS_ID => (
                vec![choice(
                    ALCHEMIST_DISCOVERY_CHOICE_ID,
                    FERAL_MUTAGEN_DISCOVERY_SELECTION,
                )],
                vec![
                    spell(CANONICAL_EXTRACT_SPELL_ID, ALCHEMIST_CLASS_ID, AcquisitionMode::Known),
                    spell(
                        CANONICAL_EXTRACT_SPELL_ID,
                        ALCHEMIST_CLASS_ID,
                        AcquisitionMode::Prepared,
                    ),
                ],
            ),
            INVESTIGATOR_CLASS_ID => (
                vec![choice(INVESTIGATOR_TALENT_CHOICE_ID, RESILIENCY_TALENT_SELECTION)],
                vec![
                    spell(
                        CANONICAL_EXTRACT_SPELL_ID,
                        INVESTIGATOR_CLASS_ID,
                        AcquisitionMode::Known,
                    ),
                    spell(
                        CANONICAL_EXTRACT_SPELL_ID,
                        INVESTIGATOR_CLASS_ID,
                        AcquisitionMode::Prepared,
                    ),
                ],
            ),
            WARPRIEST_CLASS_ID => (
                vec![choice(WARPRIEST_BLESSING_CHOICE_ID, DESTRUCTION_BLESSING_SELECTION)],
                vec![
                    spell(WARPRIEST_STARTER_SPELL_ID, WARPRIEST_CLASS_ID, AcquisitionMode::Known),
                    spell(
                        WARPRIEST_STARTER_SPELL_ID,
                        WARPRIEST_CLASS_ID,
                        AcquisitionMode::Prepared,
                    ),
                ],
            ),
            BLOODRAGER_CLASS_ID => (
                vec![choice(
                    BLOODRAGER_BLOODLINE_CHOICE_ID,
                    ARCANE_BLOODRAGER_BLOODLINE_SELECTION,
                )],
                Vec::new(),
            ),
            other => panic!("no canonical seeds defined for {other}"),
        }
    }

    fn seeded(class_id: &str, level: u8) -> CharacterInput {
        let mut input = load_character_input_fixture(FIGHTER_LEVEL_1_FIXTURE)
            .character_input
            .expect("valid fixture");
        input.chosen.class_levels =
            vec![CharacterClassLevel { class_id: class_id.to_owned(), level }];
        let (choices, spells) = canonical_seeds(class_id);
        input.chosen.selected_choices.extend(choices);
        input.chosen.spells_selected.extend(spells);
        input
    }

    fn bare(class_id: &str, level: u8) -> CharacterInput {
        let mut input = load_character_input_fixture(FIGHTER_LEVEL_1_FIXTURE)
            .character_input
            .expect("valid fixture");
        input.chosen.class_levels =
            vec![CharacterClassLevel { class_id: class_id.to_owned(), level }];
        input
    }

    fn blocking_ids(input: &CharacterInput) -> Vec<String> {
        build_pilot_headless_receipt(input)
            .computation
            .diagnostics
            .into_iter()
            .filter(|d| d.claim_blocking)
            .map(|d| d.id)
            .collect()
    }

    fn explanation_value(input: &CharacterInput, id: &str) -> Option<i16> {
        build_pilot_headless_receipt(input)
            .computation
            .explanations
            .into_iter()
            .find(|e| e.id == id)
            .map(|e| e.value)
    }

    /// The deliverable, stated once for all four: with the canonical
    /// creation seeds in place, every level 1-20 reaches `Computed`.
    #[test]
    fn all_four_spellcasting_shaped_classes_reach_computed_at_every_level() {
        for class_id in [
            ALCHEMIST_CLASS_ID,
            INVESTIGATOR_CLASS_ID,
            WARPRIEST_CLASS_ID,
            BLOODRAGER_CLASS_ID,
        ] {
            for level in 1..=20u8 {
                let input = seeded(class_id, level);
                assert_eq!(
                    build_pilot_headless_receipt(&input).status,
                    HeadlessReceiptStatus::Computed,
                    "{class_id} level {level} must reach Computed with its canonical creation \
                     seeds: {:?}",
                    blocking_ids(&input)
                );
            }
        }
    }

    /// An empty formula book or spellbook is a sheet with blank spell lines, not a refusal: with no
    /// spell recorded, none of the four prepared casters carries a `class_spell.` blocker, and the
    /// slots per day still print. A blank Discovery (Alchemist) or bloodline (Bloodrager) slot is
    /// likewise no refusal. A recorded spell the rules refuse still is (the test below).
    #[test]
    fn an_empty_spellbook_or_a_blank_class_pick_is_no_refusal() {
        for class_id in [ALCHEMIST_CLASS_ID, INVESTIGATOR_CLASS_ID, WARPRIEST_CLASS_ID, super::ARCANIST_CLASS_ID] {
            for level in 1..=20u8 {
                let blocking = blocking_ids(&bare(class_id, level));
                assert!(!blocking.iter().any(|id| id.starts_with("class_spell.")), "{class_id} level {level}: {blocking:?}");
            }
        }
        for (class_id, id) in [
            (ALCHEMIST_CLASS_ID, "class_feature.apg.alchemist.other_features_deferred.unsupported"),
            (BLOODRAGER_CLASS_ID, "class_feature.acg.bloodrager.other_features_deferred.unsupported"),
        ] {
            for level in 1..=20u8 {
                assert!(!blocking_ids(&bare(class_id, level)).iter().any(|b| b == id), "{class_id} level {level}");
            }
        }
        assert_eq!(build_pilot_headless_receipt(&bare(BLOODRAGER_CLASS_ID, 5)).status, HeadlessReceiptStatus::Computed);
        assert_eq!(
            explanation_value(&bare(ALCHEMIST_CLASS_ID, 1), "class_spell.apg.alchemist.total_extracts_per_day.extract_level_1"),
            Some(1),
            "the slots print with no extract recorded"
        );
        // A discovery the engine does not model, recorded, still refuses.
        let mut unknown = bare(ALCHEMIST_CLASS_ID, 2);
        unknown.chosen.selected_choices.push(choice(ALCHEMIST_DISCOVERY_CHOICE_ID, "discovery:not_a_discovery"));
        assert!(blocking_ids(&unknown).iter().any(|b| b == "class_feature.apg.alchemist.other_features_deferred.unsupported"));
    }

    /// Alchemist's and Investigator's extract postures are one shared
    /// mechanism (`alchemist_spell_list`), so an extract seed for one
    /// must never satisfy the other's blocker.
    #[test]
    fn the_two_extract_classes_do_not_cross_satisfy_each_others_formula_books() {
        let mut alchemist = bare(ALCHEMIST_CLASS_ID, 5);
        alchemist.chosen.spells_selected.push(spell(
            CANONICAL_EXTRACT_SPELL_ID,
            INVESTIGATOR_CLASS_ID,
            AcquisitionMode::Known,
        ));
        // The alchemist prepares it: only its own formula book may hold it.
        alchemist.chosen.spells_selected.push(spell(CANONICAL_EXTRACT_SPELL_ID, ALCHEMIST_CLASS_ID, AcquisitionMode::Prepared));
        assert!(
            blocking_ids(&alchemist)
                .contains(&"class_spell.apg.alchemist.prepared_extracts.unsupported".to_owned()),
            "an investigator-sourced extract must not fill an alchemist's formula book"
        );
    }

    /// The prepared-extract grounding is real, not a bypass: it reports
    /// the actual level-1 slot budget off the shipped table.
    #[test]
    fn the_extract_classes_ground_their_real_slot_budgets() {
        assert_eq!(
            explanation_value(
                &seeded(ALCHEMIST_CLASS_ID, 1),
                "class_spell.apg.alchemist.total_extracts_per_day.extract_level_1"
            ),
            Some(1),
            "alchemist level 1: base 1 + Intelligence bonus 0 (fixture Int 10) = 1"
        );
        assert_eq!(
            explanation_value(
                &seeded(INVESTIGATOR_CLASS_ID, 1),
                "class_spell.acg.investigator.total_extracts_per_day.extract_level_1"
            ),
            Some(1),
            "investigator level 1: base 1 + Intelligence bonus 0 = 1"
        );
    }

    /// Warpriest's Channel Energy uses per day: the corpus record says
    /// using it "expends two uses of his fervor ability", so the real
    /// daily count is the already-grounded Fervor pool halved. Fixture
    /// Wisdom 12 (+1): level 4 Fervor = 4/2 + 1 = 3, so 1 channel.
    #[test]
    fn warpriest_channel_energy_uses_are_the_fervor_pool_halved() {
        assert_eq!(
            explanation_value(
                &seeded(WARPRIEST_CLASS_ID, 4),
                "class_feature.acg.warpriest.channel_energy_uses_per_day"
            ),
            Some(1),
            "level 4: Fervor 3 uses / 2 uses per channel = 1 channel"
        );
        assert_eq!(
            explanation_value(
                &seeded(WARPRIEST_CLASS_ID, 20),
                "class_feature.acg.warpriest.channel_energy_uses_per_day"
            ),
            Some(5),
            "level 20: Fervor 11 uses / 2 = 5 channels"
        );
    }

    /// Below its own level-4 gate Channel Energy is correctly absent, not
    /// silently zero-with-no-record.
    #[test]
    fn warpriest_channel_energy_uses_are_absent_below_level_4() {
        assert_eq!(
            explanation_value(
                &seeded(WARPRIEST_CLASS_ID, 3),
                "class_feature.acg.warpriest.channel_energy_uses_per_day"
            ),
            Some(0),
            "correctly absent below the level-4 gate"
        );
    }

    /// Alchemist's canonical Discovery grounds its real corpus
    /// magnitudes, and only from its own level-2 grant gate.
    #[test]
    fn alchemist_feral_mutagen_discovery_grounds_from_its_own_grant_level() {
        assert_eq!(
            explanation_value(
                &seeded(ALCHEMIST_CLASS_ID, 1),
                "class_feature.apg.alchemist.discovery.feral_mutagen_bite_damage_die"
            ),
            None,
            "no Discovery is granted at alchemist level 1 (pool = level/2)"
        );
        assert_eq!(
            explanation_value(
                &seeded(ALCHEMIST_CLASS_ID, 2),
                "class_feature.apg.alchemist.discovery.feral_mutagen_bite_damage_die"
            ),
            Some(8),
            "Feral Mutagen bite: 1d8 for a Medium alchemist"
        );
        assert_eq!(
            explanation_value(
                &seeded(ALCHEMIST_CLASS_ID, 2),
                "class_feature.apg.alchemist.discovery.feral_mutagen_claw_damage_die"
            ),
            Some(6),
            "Feral Mutagen claws: 1d6 for a Medium alchemist"
        );
    }

    /// SD-32 T12 Epic 8 (`epic-2-cause-closure` row 18, pool-shaped class
    /// features): the GENERIC pool-choice magnitude resolver, proven
    /// end-to-end through `compute_pilot_base_chassis` (not a unit-call-
    /// only proof) on a real Discovery this codebase never hand-modelled
    /// by name -- `Discovery ~ Spontaneous Healing`
    /// (`ultimate_magic/class_feature/discovery/spontaneous_healing.json`,
    /// `BONUS:VAR|SpontaneousHealingAmount|floor(AlchemistDiscoveryLVL/2)*5`).
    /// `AlchemistDiscoveryLVL` is never bound by the member record itself
    /// -- it is only defined by the pool's own HEADER record
    /// (`Alchemist ~ Discovery`'s `BONUS:VAR|AlchemistDiscoveryLVL|
    /// AlchemistLVL`), so this also proves the header-chain merge is
    /// load-bearing, not decorative.
    #[test]
    fn spontaneous_healing_discovery_resolves_generically_through_the_pool_header_chain() {
        let mut level4 = bare(ALCHEMIST_CLASS_ID, 4);
        level4.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: ALCHEMIST_DISCOVERY_CHOICE_ID.to_owned(),
            selection_id: "discovery:spontaneous_healing".to_owned(),
        });
        assert_eq!(
            explanation_value(
                &level4,
                "class_feature.apg.alchemist.discovery.generic.spontaneous_healing.\
                 spontaneoushealingamount"
            ),
            Some(10),
            "level 4: floor(AlchemistDiscoveryLVL/2)*5 = floor(4/2)*5 = 10"
        );

        let mut level10 = bare(ALCHEMIST_CLASS_ID, 10);
        level10.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: ALCHEMIST_DISCOVERY_CHOICE_ID.to_owned(),
            selection_id: "discovery:spontaneous_healing".to_owned(),
        });
        assert_eq!(
            explanation_value(
                &level10,
                "class_feature.apg.alchemist.discovery.generic.spontaneous_healing.\
                 spontaneoushealingamount"
            ),
            Some(25),
            "level 10: floor(AlchemistDiscoveryLVL/2)*5 = floor(10/2)*5 = 25"
        );
    }

    /// A real selection recorded BELOW the pool's own grant gate must
    /// never ground a magnitude -- mirrors every hand-picked `ground_*`
    /// function's own level check (`alchemist_feral_mutagen_discovery_
    /// grounds_from_its_own_grant_level`, above).
    #[test]
    fn the_generic_resolver_stays_silent_below_the_pools_own_grant_level() {
        let mut level1 = bare(ALCHEMIST_CLASS_ID, 1);
        level1.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: ALCHEMIST_DISCOVERY_CHOICE_ID.to_owned(),
            selection_id: "discovery:spontaneous_healing".to_owned(),
        });
        assert_eq!(
            explanation_value(
                &level1,
                "class_feature.apg.alchemist.discovery.generic.spontaneous_healing.\
                 spontaneoushealingamount"
            ),
            None,
            "AlchemistDiscoveryLVL/2 grants no Discovery yet at level 1"
        );
    }

    /// MUTATION-PROOF guard: an invented Discovery selection id must never
    /// resolve to a real corpus key or ground a real magnitude, even
    /// though it is recorded under the real, live `choice:
    /// alchemist_discovery` choice set id -- mirrors the Rage Power
    /// `an_invented_selection_id_never_grounds_the_superstition_bonus`
    /// guard's own contract for this new, generic resolver.
    #[test]
    fn an_invented_discovery_selection_never_grounds_a_generic_magnitude() {
        let mut level10 = bare(ALCHEMIST_CLASS_ID, 10);
        level10.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: ALCHEMIST_DISCOVERY_CHOICE_ID.to_owned(),
            selection_id: "discovery:made_up_discovery".to_owned(),
        });
        let computation = compute_pilot_base_chassis(&level10);
        assert!(
            !computation
                .explanations
                .iter()
                .any(|e| e.id.starts_with("class_feature.apg.alchemist.discovery.generic.")),
            "an invented selection id must never ground a real magnitude: {:?}",
            computation.explanations
        );
    }

    /// SD-32 T12 Epic 8 row 18 cycle 20 correction (`§17a`): this test originally pinned the
    /// pre-cycle-20 single-value resolver's "more than one terminal -> ground nothing"
    /// refusal. `Discovery ~ True Mutagen`'s own `MutagenTierLVL` and `MutagenACBonus` are not
    /// ambiguous candidates for one magnitude -- they are two genuinely independent,
    /// unconditional corpus quantities (neither's formula references the other). Cycle 20's
    /// `resolve_pool_member_all_magnitudes` now correctly resolves BOTH, each at its own real,
    /// independently-derived value, restating the same never-guess safety property for the real
    /// capability rather than a blanket refusal (`decisions.md §1a`/`§27b`).
    #[test]
    fn true_mutagen_discovery_resolves_both_independent_terminals_not_a_guess() {
        let mut level10 = bare(ALCHEMIST_CLASS_ID, 10);
        level10.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: ALCHEMIST_DISCOVERY_CHOICE_ID.to_owned(),
            selection_id: "discovery:true_mutagen".to_owned(),
        });
        let computation = compute_pilot_base_chassis(&level10);
        let mut true_mutagen_values: Vec<(String, i16)> = computation
            .explanations
            .iter()
            .filter(|e| e.id.starts_with("class_feature.apg.alchemist.discovery.generic.true_mutagen."))
            .map(|e| (e.id.clone(), e.value))
            .collect();
        true_mutagen_values.sort();
        assert_eq!(
            true_mutagen_values,
            vec![
                (
                    "class_feature.apg.alchemist.discovery.generic.true_mutagen.mutagenacbonus"
                        .to_string(),
                    2
                ),
                (
                    "class_feature.apg.alchemist.discovery.generic.true_mutagen.mutagentierlvl"
                        .to_string(),
                    1
                ),
            ],
            "both of True Mutagen's independent terminals must resolve at their real, \
             independently-derived values (MutagenACBonus=2, MutagenTierLVL=1 at level 10), \
             neither guessed nor dropped: {:?}",
            computation.explanations
        );
    }

    /// A record whose real corpus `BONUS:VAR` rows are PRE-gated
    /// (`Discovery ~ Force Bomb`:
    /// `VAR|ForceBombDieSize|3|PREVAREQ:...,1` vs
    /// `VAR|ForceBombDieSize|4|PREVAREQ:...,0`, two rows for the SAME
    /// target) refuses rather than silently keeping whichever row a naive
    /// last-write-wins parse would pick -- proves
    /// `class_feature_record_tokens_pre_gate_safe`'s own safety gate is
    /// load-bearing at this generic consumer's real call site, not merely
    /// present in the library function.
    #[test]
    fn force_bomb_discovery_refuses_a_pre_gated_multi_row_target() {
        let mut level10 = bare(ALCHEMIST_CLASS_ID, 10);
        level10.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: ALCHEMIST_DISCOVERY_CHOICE_ID.to_owned(),
            selection_id: "discovery:force_bomb".to_owned(),
        });
        let computation = compute_pilot_base_chassis(&level10);
        assert!(
            !computation
                .explanations
                .iter()
                .any(|e| e.id.starts_with("class_feature.apg.alchemist.discovery.generic.force_bomb.")),
            "a PRE-gated multi-row target must refuse, not silently keep the last row: {:?}",
            computation.explanations
        );
    }

    /// Reachability proof (per the dispatch's own "reachability is proven
    /// through a headless pilot receipt" precedent): the real headless
    /// receipt entry point reaches `Computed` for a Human Alchemist with a
    /// genuine, generically-resolved Discovery selection, and the real
    /// receipt's own explanations carry the grounded record.
    #[test]
    fn the_headless_pilot_receipt_carries_the_generic_discovery_magnitude() {
        let mut level4 = seeded(ALCHEMIST_CLASS_ID, 4);
        level4.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: ALCHEMIST_DISCOVERY_CHOICE_ID.to_owned(),
            selection_id: "discovery:spontaneous_healing".to_owned(),
        });
        let receipt = build_pilot_headless_receipt(&level4);
        assert!(
            receipt
                .computation
                .explanations
                .iter()
                .any(|e| e.id
                    == "class_feature.apg.alchemist.discovery.generic.spontaneous_healing.\
                        spontaneoushealingamount"
                    && e.value == 10),
            "the generic Discovery magnitude must reach the real headless receipt's own \
             explanations: {:?}",
            receipt.computation.explanations
        );
    }

    /// Bloodrager's canonical Bloodline grounds Disruptive Bloodrage's
    /// real +2 defensive-casting DC increase from its own level-1 gate,
    /// and the higher rungs only at their own corpus gates.
    #[test]
    fn bloodrager_arcane_bloodline_grounds_its_real_power_ladder_gates() {
        assert_eq!(
            explanation_value(
                &seeded(BLOODRAGER_CLASS_ID, 1),
                "class_feature.acg.bloodrager.bloodline.arcane.disruptive_bloodrage_dc_increase"
            ),
            Some(2),
            "Disruptive Bloodrage is a level-1 bloodline power: +2 defensive-casting DC"
        );
        assert_eq!(
            explanation_value(
                &seeded(BLOODRAGER_CLASS_ID, 11),
                "class_feature.acg.bloodrager.bloodline.arcane.casters_scourge_extra_attacks"
            ),
            None,
            "Caster's Scourge is gated at bloodline progression level 12"
        );
        assert_eq!(
            explanation_value(
                &seeded(BLOODRAGER_CLASS_ID, 12),
                "class_feature.acg.bloodrager.bloodline.arcane.casters_scourge_extra_attacks"
            ),
            Some(2),
            "max(1, DEX modifier): fixture Dexterity 14 => +2"
        );
    }

    /// An unrecognized bloodline selection must NOT clear the blocker --
    /// only the one canonically grounded bloodline does.
    #[test]
    fn an_unrecognized_bloodrager_bloodline_keeps_the_blocker() {
        let mut input = bare(BLOODRAGER_CLASS_ID, 5);
        input
            .chosen
            .selected_choices
            .push(choice(BLOODRAGER_BLOODLINE_CHOICE_ID, "bloodline:draconic"));
        assert_eq!(
            build_pilot_headless_receipt(&input).status,
            HeadlessReceiptStatus::Blocked,
            "only the canonically grounded Arcane bloodline clears the Bloodline blocker"
        );
    }
}


/// One casting block per held casting class: the class level, the caster level,
/// concentration (caster level + casting ability modifier), a save DC per spell level the class casts
/// (10 + spell level + casting ability modifier), and the per-day and known rows a class table holds
/// that the class's own code did not emit. A row the class's code or tables already emit under the
/// same key ([`casting_key`]) is left as it is. Then each held spell's own rows
/// ([`spell_use::explain_spell_uses`]).
///
/// - **Casting ability**: [`class_casting_tables::casting_stat`]. A class with none casts nothing.
/// - **Class levels past 20**: none. PF1 has no 21st class level (`MAXLEVEL:20` on every class record).
/// - **Caster level**: the class's own caster-level row (a partial caster's is its
///   `partial_caster.effective_caster_level` row, [`casting_key`]); else the class record's caster-level
///   rule (`class_facts`); else, for a psionic manifester, the Kineticist and the Unchained Summoner
///   (whose record has no caster-level rule; it casts as the Summoner, at its class level), the class level. Below 1 is no caster level: no caster level, concentration
///   or DC row.
/// - **Spell levels with a DC**: every level the class has a per-day, base or known row or table
///   entry for (a 0-level column of 0 per day and no cantrip known is no 0-level spell), and a
///   manifester's power levels 1 to its highest.
/// - **Per day**: base (the class's own base row, else [`class_casting_tables::base_spells_per_day_table`])
///   plus the bonus spells of the casting ability (none at level 0).
/// - **Known**: [`spells_known_table`]; for a class with no hand known table, its converted class
///   record's `SpellsKnown` rows ([`class_casting_tables::converted_class_table`]).
pub(super) fn explain_casting_blocks(input: &CharacterInput, ability_modifiers: &AbilityModifiers, explanations: &mut Vec<ComputationExplanation>) {
    // A class a held record grants casting levels in (a creature's race, an archetype's template)
    // casts at that level: PCGen's `PCLEVEL` is its caster level.
    let granted = super::class_casting_tables::granted_casting_levels(input);
    let blocks = input.chosen.class_levels.iter().map(|class_level| (class_level, false)).chain(granted.iter().map(|class_level| (class_level, true)));
    for (class_level, is_granted) in blocks {
        let class_id = class_level.class_id.as_str();
        let slug = class_id.strip_prefix("class:").unwrap_or(class_id);
        let level = class_level.level;
        if level > 20 {
            continue;
        }
        let Some(stat) = super::class_casting_tables::casting_stat(slug) else { continue };
        let (stat_name, modifier) = stat.modifier(ability_modifiers);
        let name = capitalized_class_name(slug);
        let has = |explanations: &[ComputationExplanation], kind: &str, at: Option<u8>| {
            explanations.iter().any(|row| casting_key(&row.id).is_some_and(|(class, k, l)| class == slug && k == kind && l == at))
        };
        let value_of = |explanations: &[ComputationExplanation], kind: &str, at: Option<u8>| {
            explanations.iter().find(|row| casting_key(&row.id).is_some_and(|(class, k, l)| class == slug && k == kind && l == at)).map(|row| row.value)
        };
        let prefix = format!("class_chassis.{slug}");
        let push = |explanations: &mut Vec<ComputationExplanation>, kind: &str, at: Option<u8>, id: String, value: i16, detail: String| {
            if !has(explanations, kind, at) {
                explanations.push(ComputationExplanation { id, value, detail });
            }
        };

        push(explanations, "class_level", None, format!("{prefix}.class_level"), i16::from(level), format!("{name} class level {level}"));

        // Per day: base + the casting ability's bonus spells.
        let table = super::class_casting_tables::base_spells_per_day_table(class_id, level).unwrap_or([None; 10]);
        for spell_level in 0..=9u8 {
            let Some(base) = value_of(explanations, "base", Some(spell_level)).or(table[usize::from(spell_level)]) else { continue };
            if spell_level == 0 && base == 0 {
                continue; // a 0-level column of 0 is no daily number
            }
            let bonus = ability_bonus_spells(modifier, i16::from(spell_level));
            push(
                explanations,
                "per_day",
                Some(spell_level),
                format!("{prefix}.total_spells_per_day.spell_level_{spell_level}"),
                base + bonus,
                format!(
                    "{name} spells per day at {name} level {level}, spell level {spell_level}: {} = {base} from the {name} class table + {bonus} bonus from {stat_name} modifier {modifier} (none for 0-level spells)",
                    base + bonus
                ),
            );
        }

        // Known: the hand table, else the converted class record's.
        let (known, source) = match spells_known_table(class_id, level) {
            Some(known) => (known, "the class table"),
            None => (super::class_casting_tables::converted_class_table(input, class_id).1.to_vec(), "the class record's known table"),
        };
        for (spell_level, count) in known.iter().enumerate() {
            let (Some(count), Ok(spell_level)) = (count, u8::try_from(spell_level)) else { continue };
            push(
                explanations,
                "known",
                Some(spell_level),
                format!("{prefix}.spells_known.spell_level_{spell_level}"),
                *count,
                format!("{name} spells known at {name} level {level}, spell level {spell_level}: {count}, from {source}"),
            );
        }

        // Caster level and concentration.
        let manifester = explanations.iter().find(|row| row.id.starts_with(&format!("class_feature.untabled.{slug}.")) && row.id.ends_with("_manifesting.max_power_level")).map(|row| row.value);
        let caster_level = value_of(explanations, "caster_level", None)
            .map(|value| (value, "the class's caster-level row".to_owned()))
            .or_else(|| match super::class_facts_sheet_rules::class_facts(class_id, level).caster_level {
                super::class_facts_sheet_rules::CasterLevelFact::Caster { value, rule } => i16::try_from(value).ok().map(|value| (value, rule)),
                _ => None,
            })
            .or_else(|| (manifester.is_some() || matches!(slug, "kineticist" | "unchained_summoner")).then(|| (i16::from(level), format!("the {name} level"))))
            .or_else(|| is_granted.then(|| (i16::from(level), format!("the {name} levels a held record grants"))))
            .filter(|(value, _)| *value >= 1);
        let Some((caster_level, rule)) = caster_level else { continue };
        push(explanations, "caster_level", None, format!("{prefix}.caster_level"), caster_level, format!("{name} caster level {caster_level}, from {rule}"));
        push(
            explanations,
            "concentration",
            None,
            format!("{prefix}.concentration"),
            caster_level + modifier,
            format!("{name} concentration {}: caster level {caster_level} + {stat_name} modifier {modifier}", caster_level + modifier),
        );

        // A save DC at each spell level the class casts.
        for spell_level in 0..=9u8 {
            let casts = ["per_day", "base", "known"].iter().any(|kind| value_of(explanations, kind, Some(spell_level)).is_some_and(|n| spell_level > 0 || n > 0))
                || manifester.is_some_and(|highest| spell_level >= 1 && i16::from(spell_level) <= highest);
            if !casts {
                continue;
            }
            let dc = 10 + i16::from(spell_level) + modifier;
            push(
                explanations,
                "dc",
                Some(spell_level),
                format!("{prefix}.spell_save_dc.spell_level_{spell_level}"),
                dc,
                format!("{name} save DC, spell level {spell_level}: 10 + {spell_level} + {stat_name} modifier {modifier} = {dc}"),
            );
        }
    }
    for class_level in input.chosen.class_levels.iter().chain(&granted).filter(|class_level| class_level.level <= 20) {
        let slug = class_level.class_id.strip_prefix("class:").unwrap_or(&class_level.class_id);
        let terms = super::class_casting_tables::worn_item_slot_terms(input, slug);
        apply_worn_item_slot_terms(&class_level.class_id, class_level.level, &terms, explanations);
    }
    spell_use::explain_spell_uses(input, ability_modifiers, explanations);
}

/// Adds the worn items' terms ([`class_casting_tables::worn_item_slot_terms`]) to every per-day row
/// of the class, so each twin of one number agrees, with a row of its own per spell level naming the
/// items. A multiplier multiplies the base slots only (CRB Ring of Wizardry: "Bonus spells from high
/// ability scores or school specialization are not doubled"): the class's base row, else its table.
/// A spell level with no per-day row gains no row.
fn apply_worn_item_slot_terms(
    class_id: &str,
    level: u8,
    terms: &super::class_casting_tables::WornSlotTerms,
    explanations: &mut Vec<ComputationExplanation>,
) {
    let slug = class_id.strip_prefix("class:").unwrap_or(class_id);
    let table = super::class_casting_tables::base_spells_per_day_table(class_id, level).unwrap_or([None; 10]);
    let mut own_rows = Vec::new();
    for spell_level in 0..=9u8 {
        let at = usize::from(spell_level);
        let key = |row: &ComputationExplanation, kind: &str| casting_key(&row.id).is_some_and(|(c, k, l)| c == slug && k == kind && l == Some(spell_level));
        if !explanations.iter().any(|row| key(row, "per_day")) {
            continue;
        }
        let (added, adders) = &terms.added[at];
        let (factor, multipliers) = &terms.multiplied[at];
        let base = explanations.iter().find(|row| key(row, "base")).map(|row| row.value).or(table[at]).unwrap_or(0);
        let extra_base = if *factor > 1 { base * (factor - 1) } else { 0 };
        let term = added + extra_base;
        if term == 0 {
            continue;
        }
        let mut words = Vec::new();
        if *added != 0 {
            words.push(format!("{added:+} from {}", adders.join(", ")));
        }
        if extra_base != 0 {
            words.push(format!("{extra_base:+}: {} multiplies the {base} base slots by {factor}", multipliers.join(", ")));
        }
        let words = words.join("; ");
        for row in explanations.iter_mut().filter(|row| key(row, "per_day")) {
            row.value += term;
            row.detail.push_str(&format!("; worn items {words}"));
        }
        own_rows.push(ComputationExplanation {
            id: format!("class_chassis.{slug}.worn_item_spells_per_day.spell_level_{spell_level}"),
            value: term,
            detail: format!("Worn items' term on {slug} spells per day at spell level {spell_level}: {words}"),
        });
    }
    explanations.extend(own_rows);
}

/// The engine key a casting row is read under: `(class slug, kind, spell level)`. It mirrors the
/// comparison reader: a `multiclass.<x>.` prefix is dropped, a `class_spell.<book>.` prefix is not
/// the class, and `spontaneous` and `partial_caster` are not the class. Kinds: `class_level`,
/// `caster_level`, `concentration` (no level); `per_day`, `base`, `dc`, `known` (with a level). A
/// partial caster's `partial_caster.effective_caster_level` row is its caster level.
pub(crate) fn casting_key(id: &str) -> Option<(String, &'static str, Option<u8>)> {
    let id = match id.strip_prefix("multiclass.") {
        Some(rest) => rest.split_once('.')?.1,
        None => id,
    };
    let segments: Vec<&str> = id.split('.').collect();
    if let ["class_chassis", class, "partial_caster", "effective_caster_level"] = segments.as_slice() {
        return Some(((*class).to_owned(), "caster_level", None));
    }
    if let ["class_chassis", class, kind] = segments.as_slice() {
        let kind = match *kind {
            "class_level" => "class_level",
            "caster_level" => "caster_level",
            "concentration" => "concentration",
            _ => return None,
        };
        return Some(((*class).to_owned(), kind, None));
    }
    let ["class_chassis" | "class_spell", between @ .., kind, level] = segments.as_slice() else { return None };
    let level = level.strip_prefix("spell_level_").or_else(|| level.strip_prefix("extract_level_"))?.parse::<u8>().ok()?;
    let kind = match *kind {
        "total_spells_per_day" | "total_extracts_per_day" => "per_day",
        "base_spells_per_day" => "base",
        "spell_save_dc" | "extract_save_dc" => "dc",
        "spells_known" => "known",
        _ => return None,
    };
    let class = between.iter().rev().find(|segment| !matches!(**segment, "spontaneous" | "partial_caster"))?;
    Some(((*class).to_owned(), kind, Some(level)))
}

/// One casting block per held casting class (class level, caster level, concentration, a save DC
/// per spell level, and the per-day and known rows a class table holds but the class's own code
/// does not emit).
#[cfg(test)]
pub(super) mod casting_block_tests {
    use super::casting_key;
    use crate::rules_core::character_input::{load_character_input_fixture, CharacterClassLevel, CharacterInput};
    use crate::rules_core::pilot_compute::{build_pilot_headless_receipt, ComputationExplanation};

    const FIXTURE: &str = include_str!("../../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt");

    pub(super) fn character(race: &str, classes: &[(&str, u8)], stat: (&str, i16)) -> CharacterInput {
        let mut input = load_character_input_fixture(FIXTURE).character_input.expect("the fixture loads");
        input.chosen.race_id = race.to_owned();
        input.chosen.class_levels = classes.iter().map(|(slug, level)| CharacterClassLevel { class_id: format!("class:{slug}"), level: *level }).collect();
        let scores = &mut input.chosen.ability_scores;
        match stat.0 {
            "int" => scores.intelligence = stat.1,
            "wis" => scores.wisdom = stat.1,
            "cha" => scores.charisma = stat.1,
            "con" => scores.constitution = stat.1,
            other => panic!("no stat {other}"),
        }
        input
    }

    pub(super) fn rows(input: &CharacterInput) -> Vec<ComputationExplanation> {
        build_pilot_headless_receipt(input).computation.explanations
    }

    /// The value the comparison reads for `(class, kind, level)`; every row under that key must agree.
    fn read(rows: &[ComputationExplanation], class: &str, kind: &str, level: Option<u8>) -> Option<i16> {
        let values: Vec<i16> = rows
            .iter()
            .filter(|row| casting_key(&row.id).is_some_and(|(c, k, l)| c == class && k == kind && l == level))
            .map(|row| row.value)
            .collect();
        assert!(values.windows(2).all(|pair| pair[0] == pair[1]), "{class} {kind} {level:?}: two rows disagree: {values:?}");
        values.first().copied()
    }

    #[test]
    fn the_key_parser_reads_every_casting_id_shape() {
        assert_eq!(casting_key("class_chassis.cleric.spell_save_dc.spell_level_3"), Some(("cleric".into(), "dc", Some(3))));
        assert_eq!(casting_key("multiclass.sorcerer.class_chassis.sorcerer.spontaneous.spells_known.spell_level_0"), Some(("sorcerer".into(), "known", Some(0))));
        assert_eq!(casting_key("class_spell.apg.antipaladin.total_spells_per_day.spell_level_1"), Some(("antipaladin".into(), "per_day", Some(1))));
        assert_eq!(casting_key("class_spell.apg.alchemist.extract_save_dc.extract_level_2"), Some(("alchemist".into(), "dc", Some(2))));
        assert_eq!(casting_key("class_chassis.paladin.partial_caster.spell_save_dc.spell_level_1"), Some(("paladin".into(), "dc", Some(1))));
        assert_eq!(casting_key("class_chassis.wizard.concentration"), Some(("wizard".into(), "concentration", None)));
        assert_eq!(casting_key("class_chassis.paladin.partial_caster.effective_caster_level"), Some(("paladin".into(), "caster_level", None)));
        assert_eq!(casting_key("multiclass.ranger.class_chassis.ranger.partial_caster.effective_caster_level"), Some(("ranger".into(), "caster_level", None)));
        assert_eq!(casting_key("class_chassis.monk.abundant_step_caster_level"), None);
        assert_eq!(casting_key("class_chassis.druid.animal_companion.base_save.fortitude"), None);
    }

    /// PF1 has no 21st class level (every class record states `MAXLEVEL:20`): a class past 20 gets no
    /// casting block at all.
    #[test]
    fn a_class_past_its_twentieth_level_has_no_casting_block() {
        for (class, stat) in [("wizard", ("int", 16)), ("bard", ("cha", 16)), ("paladin", ("cha", 16))] {
            let rows = rows(&character("race:human", &[(class, 21)], stat));
            for kind in ["class_level", "caster_level", "concentration"] {
                assert_eq!(read(&rows, class, kind, None), None, "{class} 21 {kind}");
            }
        }
    }

    /// A partial caster's caster level is its own `partial_caster.effective_caster_level` row (paladin
    /// level - 3). The block reads that row and pushes no second caster-level row beside it.
    #[test]
    fn a_partial_caster_keeps_its_own_caster_level_row_and_gains_no_second() {
        for class in ["paladin", "ranger"] {
            let stat = if class == "paladin" { ("cha", 16) } else { ("wis", 16) };
            let rows = rows(&character("race:human", &[(class, 10)], stat));
            assert!(!rows.iter().any(|row| row.id == format!("class_chassis.{class}.caster_level")), "{class}: a second caster-level row");
            assert_eq!(read(&rows, class, "caster_level", None), Some(7), "{class} 10: caster level 10 - 3");
            assert_eq!(read(&rows, class, "concentration", None), Some(10), "{class} 10: 7 + 3");
        }
    }

    /// The Unchained Summoner casts from the Summoner's table (Charisma; caster level = class level).
    /// Unchained Summoner 4, Charisma 18: 1st 3 + 1, 2nd 1 + 1 per day; known 6 / 4 / 2; DC 14 at 0.
    #[test]
    fn an_unchained_summoner_has_the_summoners_casting_block() {
        let rows = rows(&character("race:human", &[("unchained_summoner", 4)], ("cha", 18)));
        let class = "unchained_summoner";
        assert_eq!(read(&rows, class, "class_level", None), Some(4));
        assert_eq!(read(&rows, class, "caster_level", None), Some(4));
        assert_eq!(read(&rows, class, "concentration", None), Some(8));
        assert_eq!(read(&rows, class, "per_day", Some(1)), Some(4));
        assert_eq!(read(&rows, class, "per_day", Some(2)), Some(2));
        for (level, known) in [(0u8, 6i16), (1, 4), (2, 2)] {
            assert_eq!(read(&rows, class, "known", Some(level)), Some(known), "known at {level}");
            assert_eq!(read(&rows, class, "dc", Some(level)), Some(14 + i16::from(level)), "dc at {level}");
        }
    }

    /// A cleric 5 with Wisdom 16: class level 5, caster level 5, concentration 5 + 3 = 8, and a save
    /// DC of 10 + spell level + 3 at each spell level the cleric casts (0 to 3).
    #[test]
    fn a_cleric_5_has_a_casting_block_from_its_wisdom() {
        let rows = rows(&character("race:human", &[("cleric", 5)], ("wis", 16)));
        assert_eq!(read(&rows, "cleric", "class_level", None), Some(5));
        assert_eq!(read(&rows, "cleric", "caster_level", None), Some(5));
        assert_eq!(read(&rows, "cleric", "concentration", None), Some(8));
        for level in 0..=3u8 {
            assert_eq!(read(&rows, "cleric", "dc", Some(level)), Some(13 + i16::from(level)), "spell level {level}");
        }
        assert_eq!(read(&rows, "cleric", "dc", Some(4)), None, "a cleric 5 casts no 4th-level spell");
    }

    /// An antipaladin 6 with Charisma 16: caster level 6 - 3 = 3, concentration 6, and a DC only at
    /// spell level 1 (it has no 0-level spells).
    #[test]
    fn an_antipaladin_6_has_a_dc_only_where_it_casts() {
        let rows = rows(&character("race:human", &[("antipaladin", 6)], ("cha", 16)));
        assert_eq!(read(&rows, "antipaladin", "class_level", None), Some(6));
        assert_eq!(read(&rows, "antipaladin", "caster_level", None), Some(3));
        assert_eq!(read(&rows, "antipaladin", "concentration", None), Some(6));
        assert_eq!(read(&rows, "antipaladin", "dc", Some(1)), Some(14));
        assert_eq!(read(&rows, "antipaladin", "dc", Some(0)), None);
    }

    /// A paladin 2 casts nothing yet: its class level row, its own effective caster level row at 0
    /// (paladin level - 3, floored at 0), and no concentration or DC.
    #[test]
    fn a_paladin_2_has_a_class_level_and_no_casting_numbers() {
        let rows = rows(&character("race:human", &[("paladin", 2)], ("cha", 16)));
        assert_eq!(read(&rows, "paladin", "class_level", None), Some(2));
        assert_eq!(read(&rows, "paladin", "caster_level", None), Some(0));
        assert!(!rows.iter().any(|row| row.id == "class_chassis.paladin.caster_level"));
        assert_eq!(read(&rows, "paladin", "concentration", None), None);
        assert_eq!(read(&rows, "paladin", "dc", Some(1)), None);
    }

    /// A Half-Orc bard 10 with Charisma 16: the bard's own spell rows are kept for a Human, so the block
    /// fills its spells known (the class table) and its spells per day (base + Charisma bonus).
    #[test]
    fn a_bard_of_any_race_has_its_known_and_per_day_rows() {
        let rows = rows(&character("race:half_orc", &[("bard", 10)], ("cha", 16)));
        let known = crate::rules_core::pilot_compute::spells_known_table("class:bard", 10).expect("the bard's known table");
        for (level, count) in known.iter().enumerate() {
            let level = u8::try_from(level).unwrap();
            assert_eq!(read(&rows, "bard", "known", Some(level)), *count, "spell level {level}");
        }
        // Bard 10 base 5/4/3/1; Charisma +3 adds 1 at spell levels 1-3.
        for (level, total) in [(1u8, 6i16), (2, 5), (3, 4), (4, 1)] {
            assert_eq!(read(&rows, "bard", "per_day", Some(level)), Some(total), "spell level {level}");
            assert_eq!(read(&rows, "bard", "dc", Some(level)), Some(13 + i16::from(level)), "spell level {level}");
        }
        assert_eq!(read(&rows, "bard", "dc", Some(0)), Some(13), "a bard knows cantrips");
    }

    /// A skald 6 (Human, Charisma 16): its code emits base per-day rows only; the block adds the total.
    #[test]
    fn a_skald_has_a_total_per_day_row_beside_its_base_row() {
        let rows = rows(&character("race:human", &[("skald", 6)], ("cha", 16)));
        for level in 1..=2u8 {
            let base = read(&rows, "skald", "base", Some(level)).unwrap_or_else(|| panic!("skald base at {level}"));
            assert_eq!(read(&rows, "skald", "per_day", Some(level)), Some(base + 1), "spell level {level}: base + 1 from Charisma +3");
        }
    }

    /// An Aasimar oracle 4 / sorcerer 4 (Charisma 18): each class has its own block.
    #[test]
    fn a_multiclass_caster_has_a_block_for_each_class() {
        let rows = rows(&character("race:aasimar", &[("oracle", 4), ("sorcerer", 4)], ("cha", 18)));
        for class in ["oracle", "sorcerer"] {
            assert_eq!(read(&rows, class, "class_level", None), Some(4), "{class}");
            assert_eq!(read(&rows, class, "caster_level", None), Some(4), "{class}");
            assert_eq!(read(&rows, class, "concentration", None), Some(8), "{class}");
            assert_eq!(read(&rows, class, "dc", Some(1)), Some(15), "{class}");
        }
        assert_eq!(read(&rows, "sorcerer", "known", Some(1)), Some(3), "sorcerer 4 knows three 1st-level spells");
    }

    /// A psion 5 with Intelligence 16: manifester level 5, concentration 8, a power DC at each power
    /// level up to its highest.
    #[test]
    fn a_psion_has_a_manifesting_block() {
        let rows = rows(&character("race:human", &[("psion", 5)], ("int", 16)));
        assert_eq!(read(&rows, "psion", "class_level", None), Some(5));
        assert_eq!(read(&rows, "psion", "caster_level", None), Some(5));
        assert_eq!(read(&rows, "psion", "concentration", None), Some(8));
        let highest = rows.iter().find(|row| row.id == "class_feature.untabled.psion.psion_manifesting.max_power_level").expect("the psion's highest power level").value;
        assert!(highest >= 1);
        for level in 1..=highest {
            assert_eq!(read(&rows, "psion", "dc", Some(u8::try_from(level).unwrap())), Some(13 + level), "power level {level}");
        }
    }

    fn wearing(mut input: CharacterInput, item: &str, state: crate::rules_core::character_input::ActiveState) -> CharacterInput {
        let mut selection = input.chosen.equipment_selections[0].clone();
        selection.item_id = item.to_owned();
        selection.active_state = state;
        input.chosen.equipment_selections.push(selection);
        input
    }

    /// CRB Ring of Wizardry: a worn ring doubles the arcane spells per day of one spell level; bonus
    /// spells from a high ability score are not doubled. Sorcerer 5, Charisma 18: 1st level 6 + 1 =
    /// 7; Ring of Wizardry I worn: 6 x 2 + 1 = 13, every row under the key agreeing, and a row naming
    /// the ring's term. The 2nd level is not touched; a ring carried, not worn, doubles nothing.
    #[test]
    fn a_worn_ring_of_wizardry_doubles_the_base_slots_of_its_level() {
        use crate::rules_core::character_input::ActiveState;
        let plain = character("race:human", &[("sorcerer", 5)], ("cha", 18));
        assert_eq!(read(&rows(&plain), "sorcerer", "per_day", Some(1)), Some(7));
        // The live ring record carries `SpellCastMultiplier Arcane|1|2`; the receipt applies it once.
        let worn = rows(&wearing(plain.clone(), "item:ring_of_wizardry_i", ActiveState::EquippedActive));
        assert_eq!(read(&worn, "sorcerer", "per_day", Some(1)), Some(13));
        assert_eq!(read(&worn, "sorcerer", "per_day", Some(2)), read(&rows(&plain), "sorcerer", "per_day", Some(2)));
        let term = worn.iter().find(|row| row.id == "class_chassis.sorcerer.worn_item_spells_per_day.spell_level_1").expect("the ring's own row");
        assert_eq!(term.value, 6);
        assert!(term.detail.contains("Ring of Wizardry I"), "{term:?}");
        let carried = rows(&wearing(plain, "item:ring_of_wizardry_i", ActiveState::SelectedInactive));
        assert_eq!(read(&carried, "sorcerer", "per_day", Some(1)), Some(7), "a ring carried, not worn");
    }

    /// CRB Arcane School: a wizard who names no school is a universalist, with no specialist slot; a
    /// specialist (Evocation, opposed Necromancy and Transmutation) has one more slot at each level
    /// from 1st. Wizard 5, Intelligence 20, Light in the book and prepared: universalist 5 / 3 / 2,
    /// specialist 6 / 4 / 3; the universalist is not refused for want of a school.
    #[test]
    fn a_wizard_who_names_no_school_is_a_universalist_with_no_specialist_slot() {
        use crate::rules_core::character_input::{AcquisitionMode, SelectedChoice, SpellSelection};
        let mut universalist = character("race:human", &[("wizard", 5)], ("int", 20));
        universalist.chosen.selected_choices.retain(|choice| !choice.choice_set_id.starts_with("choice:wizard_"));
        universalist.chosen.spells_selected = [AcquisitionMode::Known, AcquisitionMode::Prepared]
            .into_iter()
            .map(|acquisition_mode| SpellSelection { spell_id: "Light".to_owned(), source_class_id: "class:wizard".to_owned(), acquisition_mode })
            .collect();
        let mut specialist = universalist.clone();
        for (set, school) in [("choice:wizard_school_specialization", "school:evocation"), ("choice:wizard_opposed_schools", "school:necromancy"), ("choice:wizard_opposed_schools", "school:transmutation")] {
            specialist.chosen.selected_choices.push(SelectedChoice { choice_set_id: set.to_owned(), selection_id: school.to_owned() });
        }
        let receipt = build_pilot_headless_receipt(&universalist);
        let blockers: Vec<&str> = receipt.computation.diagnostics.iter().filter(|d| matches!(d.id.as_str(), "class_feature.wizard.school_powers_and_opposed_school_cost.unsupported" | "class_spell.wizard.prepared_spellbook.unsupported")).map(|d| d.id.as_str()).collect();
        assert!(blockers.is_empty(), "{blockers:?}");
        let (universalist, specialist) = (receipt.computation.explanations, rows(&specialist));
        for (level, total) in [(1u8, 5i16), (2, 3), (3, 2)] {
            assert_eq!(read(&universalist, "wizard", "per_day", Some(level)), Some(total), "universalist at {level}");
            assert_eq!(read(&specialist, "wizard", "per_day", Some(level)), Some(total + 1), "specialist at {level}");
        }
    }

    /// The ring is arcane only (CRB Ring of Wizardry, "useful only to arcane spellcasters"): a cleric
    /// 5 wearing Ring of Wizardry I keeps its 1st-level count.
    #[test]
    fn a_ring_of_wizardry_doubles_no_divine_slot() {
        use crate::rules_core::character_input::ActiveState;
        let plain = character("race:human", &[("cleric", 5)], ("wis", 16));
        let worn = rows(&wearing(plain.clone(), "item:ring_of_wizardry_i", ActiveState::EquippedActive));
        assert_eq!(read(&worn, "cleric", "per_day", Some(1)), read(&rows(&plain), "cleric", "per_day", Some(1)));
    }

    /// Cassock of the Clergy (`BONUS:SPELLCAST|TYPE=Divine;LEVEL=0|1`): a divine caster wearing it
    /// prepares one more 0-level spell a day. Druid 5, Wisdom 16: 4 orisons, 5 with the cassock worn;
    /// every row under the key agrees. A sorcerer (arcane) wearing it gains nothing.
    #[test]
    fn a_worn_items_spell_slot_bonus_reaches_the_casters_of_its_spell_type() {
        use crate::rules_core::character_input::ActiveState;
        let druid = character("race:human", &[("druid", 5)], ("wis", 16));
        assert_eq!(read(&rows(&druid), "druid", "per_day", Some(0)), Some(4));
        let worn = rows(&wearing(druid.clone(), "item:cassock_of_the_clergy", ActiveState::EquippedActive));
        assert_eq!(read(&worn, "druid", "per_day", Some(0)), Some(5));
        assert_eq!(read(&rows(&wearing(druid, "item:cassock_of_the_clergy", ActiveState::SelectedInactive)), "druid", "per_day", Some(0)), Some(4));
        let sorcerer = character("race:human", &[("sorcerer", 5)], ("cha", 18));
        let worn = rows(&wearing(sorcerer.clone(), "item:cassock_of_the_clergy", ActiveState::EquippedActive));
        assert_eq!(read(&worn, "sorcerer", "per_day", Some(1)), read(&rows(&sorcerer), "sorcerer", "per_day", Some(1)));
    }

    /// ACG Arcanist: spells per day are the Spells per Day table plus the Intelligence bonus spells;
    /// the Spells Prepared table is a separate number (`acg_abilities_class.lst:76-77`, PCGen's
    /// `ArcanistCastLVL_n` and `ArcanistPreparedLVL_n`). Arcanist 10, Intelligence 20: per day
    /// 4+2, 4+1, 4+1, 4+1, 2+1; prepared 5, 4, 3, 2, 1.
    #[test]
    fn an_arcanists_spells_per_day_come_from_its_spells_per_day_table() {
        let rows = rows(&character("race:human", &[("arcanist", 10)], ("int", 20)));
        for (level, (per_day, prepared)) in [(6i16, 5i16), (5, 4), (5, 3), (5, 2), (3, 1)].into_iter().enumerate() {
            let level = u8::try_from(level + 1).unwrap();
            assert_eq!(read(&rows, "arcanist", "per_day", Some(level)), Some(per_day), "per day at {level}");
            let tables = (super::super::class_summoner_witch::arcanist_spells_per_day(10), super::super::class_summoner_witch::arcanist_base_spells_per_day(10));
            assert_eq!((tables.0[usize::from(level)], tables.1[usize::from(level)]), (Some(per_day - [2, 1, 1, 1, 1][usize::from(level) - 1]), Some(prepared)), "the tables at {level}");
        }
        assert_eq!(super::super::class_summoner_witch::arcanist_spells_per_day(1)[..3], [Some(4), Some(2), None], "Arcanist 1: 2 first-level slots");
        assert_eq!(super::super::class_summoner_witch::arcanist_spells_per_day(20)[1..], [Some(4); 9], "Arcanist 20: 4 slots at every level");
    }

    /// A kineticist 18 with Constitution 18: caster level 18 (its wild talents), concentration 22.
    #[test]
    fn a_kineticist_has_a_caster_level_and_concentration_from_constitution() {
        let rows = rows(&character("race:human", &[("kineticist", 18)], ("con", 18)));
        assert_eq!(read(&rows, "kineticist", "caster_level", None), Some(18));
        assert_eq!(read(&rows, "kineticist", "concentration", None), Some(22));
    }
}
