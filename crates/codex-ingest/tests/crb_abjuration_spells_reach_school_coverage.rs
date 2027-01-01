//! SD-19 §2.4 spell-school cards: all nine schools.
//!
//! Proves every real-corpus spell of each school in `cr_spells.lst` is (a)
//! resolvable via `spell_id_resolve`, and (b) present in
//! `CorpusPilotReceipt.corpus_derived.school_coverage[<school>].spells`
//! after a call to `compute_pilot_with_corpus`. Each school's record count
//! (`grep -c "SCHOOL:<School>" cr_spells.lst`) and one named record
//! (`grep -n "^<Spell>\b" cr_spells.lst`) were independently confirmed before
//! the per-school tests were written, per the loop instruction's Step 4
//! corpus-existence check.
//!
//! STC-44 E3.3 merged the nine per-school files (Abjuration … Universal) into
//! this one: they held the same two tests, differing only in the school, its
//! pinned count and its named record, so each test now runs over the `SCHOOLS`
//! table.
//!
//! Reads the real PCGen corpus directly (the per-cycle `CORPUS_ROOT`
//! pattern from `decisions.md` §6.6, distinct from the slice-ship
//! `spell_equipment_resolvers_and_corpus_pilot` test's checked-in fixtures) rather than
//! hand-copying fixture files. Skips with a documented `eprintln!` when
//! `CORPUS_ROOT` is unset, matching SD-17-B-4/B-5's skip semantics.

use std::path::PathBuf;

use codex_ingest::pcgen_import::ir_converter::convert_spell_record;
use codex_ingest::pcgen_import::lst_parser::spell::parse_lst_spell_file;
use codex::rules_core::character_input::{
    AbilityScores, AcquisitionMode, CharacterClassLevel, CharacterInput, ChosenCharacterState,
    SpellSelection,
};
use codex::rules_core::pilot_compute_corpus::compute_pilot_with_corpus;
use codex::rules_core::rules_catalog::RuleSetId;
use codex::rules_core::rules_catalog::crb::spell_list::Pf1SchoolId;
use codex::rules_core::source_content::{SourcePackageContent, SourceRef};
use codex::rules_core::spell_resolver::spell_id_resolve;

/// Each school: its `SCHOOL:` token, its id, its pinned record count and one named record.
const SCHOOLS: &[(&str, Pf1SchoolId, usize, &str)] = &[
    ("Abjuration", Pf1SchoolId::Abjuration, 73, "Shield of Faith"),
    ("Conjuration", Pf1SchoolId::Conjuration, 116, "Acid Arrow"),
    ("Divination", Pf1SchoolId::Divination, 50, "Comprehend Languages"),
    ("Enchantment", Pf1SchoolId::Enchantment, 60, "Aid"),
    ("Evocation", Pf1SchoolId::Evocation, 87, "Burning Hands"),
    ("Illusion", Pf1SchoolId::Illusion, 47, "Blur"),
    ("Necromancy", Pf1SchoolId::Necromancy, 62, "Animate Dead"),
    ("Transmutation", Pf1SchoolId::Transmutation, 152, "Air Walk"),
    ("Universal", Pf1SchoolId::Universal, 5, "Wish"),
];

fn corpus_root() -> Option<PathBuf> {
    match std::env::var("CORPUS_ROOT") {
        Ok(value) => {
            let path = PathBuf::from(value);
            if path.is_dir() { Some(path) } else { None }
        }
        Err(_) => None,
    }
}

fn cr_spells_path(root: &std::path::Path) -> PathBuf {
    root.join("pathfinder/paizo/roleplaying_game/core_rulebook/cr_spells.lst")
}

fn base_input(label: &str) -> CharacterInput {
    CharacterInput {
        case_id: Some(label.to_string()),
        source_package_id: label.to_string(),
        chosen: ChosenCharacterState {
            selected_traits: Vec::new(),
            race_id: "human".to_string(),
            class_levels: vec![CharacterClassLevel {
                class_id: "wizard".to_string(),
                level: 10,
            }],
            ability_scores: AbilityScores {
                strength: 10,
                dexterity: 10,
                constitution: 10,
                intelligence: 10,
                wisdom: 10,
                charisma: 10,
            },
            selected_feats: Vec::new(),
            skill_allocations: Vec::new(),
            equipment_selections: Vec::new(),
            selected_choices: Vec::new(),
            spells_selected: Vec::new(),
            class_ability_activations: Vec::new(),
            ability_selections: Vec::new(),
        },
        selection_provenance: Vec::new(),
    }
}

/// The `cr_spells.lst` path when `CORPUS_ROOT` holds it; `None` (with the skip printed) otherwise.
fn cr_spells_or_skip() -> Option<PathBuf> {
    let Some(root) = corpus_root() else {
        eprintln!(
            "CORPUS_ROOT not set or not a directory; skipping (set \
             CORPUS_ROOT=$HOME/workspace/repos/pcgen/data to enable)"
        );
        return None;
    };
    let cr_spells = cr_spells_path(&root);
    if !cr_spells.is_file() {
        eprintln!("canonical cr_spells.lst not present at {}; skipping", cr_spells.display());
        return None;
    }
    Some(cr_spells)
}

#[test]
fn every_school_spell_count_matches_real_corpus() {
    let Some(cr_spells) = cr_spells_or_skip() else {
        return;
    };
    let spell_file = parse_lst_spell_file(&cr_spells).expect("cr_spells.lst must parse");
    for &(school, _, expected_count, named) in SCHOOLS {
        let records: Vec<_> = spell_file
            .records
            .iter()
            .filter(|r| r.school.as_deref() == Some(school))
            .collect();

        // Pinned to the real corpus's own count, independently grepped before
        // the per-school test was written (see module doc comment).
        assert_eq!(
            records.len(),
            expected_count,
            "expected {expected_count} SCHOOL:{school} records in cr_spells.lst"
        );
        assert!(
            records.iter().any(|r| r.name == named),
            "expected '{named}' among the resolved {school} records"
        );
    }
}

#[test]
fn every_spell_of_every_school_resolves_and_reaches_school_coverage() {
    let Some(cr_spells) = cr_spells_or_skip() else {
        return;
    };
    let spell_file = parse_lst_spell_file(&cr_spells).expect("cr_spells.lst must parse");
    for &(school, school_id, _, _) in SCHOOLS {
        let school_records: Vec<_> = spell_file
            .records
            .iter()
            .filter(|r| r.school.as_deref() == Some(school))
            .collect();
        assert!(
            !school_records.is_empty(),
            "corpus-existence check must find {school} records"
        );

        let label = format!("cr_spells_{}", school.to_lowercase());
        let source_ref = SourceRef {
            source_path: cr_spells.display().to_string(),
            line: 1,
        };
        let mut corpus = SourcePackageContent::empty(&label, source_ref);
        for record in &school_records {
            corpus.push(convert_spell_record(record));
        }

        // (a) every spell of the school resolves via spell_id_resolve.
        for record in &school_records {
            assert!(
                spell_id_resolve(&record.name, RuleSetId::Crb, &corpus).is_some(),
                "expected spell_id_resolve to resolve {school} spell '{}'",
                record.name
            );
        }

        // (b) every spell of the school is present in
        // corpus_derived.school_coverage[school].spells after a call to
        // compute_pilot_with_corpus. (c) each selection is tagged with a real
        // acquisition_mode on the input side.
        let mut input = base_input(&label);
        for record in &school_records {
            input.chosen.spells_selected.push(SpellSelection {
                spell_id: record.name.clone(),
                source_class_id: "wizard".to_string(),
                acquisition_mode: AcquisitionMode::Known,
            });
        }

        let receipt = compute_pilot_with_corpus(&input, &corpus);
        let coverage = receipt
            .corpus_derived
            .school_coverage
            .get(&school_id)
            .unwrap_or_else(|| panic!("expected a {school} entry in corpus_derived.school_coverage"));

        let mut expected: Vec<String> = school_records.iter().map(|r| r.name.clone()).collect();
        expected.sort();
        assert_eq!(
            coverage.spells, expected,
            "expected school_coverage[{school}].spells to carry every real-corpus {school} spell"
        );

        // (d) the row's grounding reaches the foundation slice's table store
        // through the bootstrap table cell.
        assert!(
            coverage.table_cell.is_some(),
            "expected school_coverage[{school}].table_cell to resolve through the foundation slice's table store"
        );
    }
}
