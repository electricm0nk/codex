//! SD-19 §2.5 equipment cards: arms_armor, general and magic_items — full coverage.
//!
//! Per the operator's amended loop instruction (2026-07-16, "i want to
//! make sure that we brought in ALL spells, ALL armor, ALL weapons, ALL
//! equipment, not just samples"), this proves **every** real-corpus record
//! of `cr_equip_arms_armor.lst`, `cr_equip_general.lst` and
//! `cr_equip_magic_items.lst` — not a representative sample — is
//! (a) resolvable via `equipment_id_resolve`, (b) present in
//! `CorpusPilotReceipt.corpus_derived.equipped_items` after a call to
//! `compute_pilot_with_corpus`, and (c) carries a non-`None` `TableCellRef`
//! grounding it to the CRB table store's now-complete
//! `equipment_data::{arms_armor, general, magic_items}` tables (generated from
//! the same real corpus files — see those modules' own doc comments for the
//! generation method).
//!
//! STC-44 E3.3 merged the general and magic_items cards into this one: the three
//! files had one test with the same body, differing only in the corpus file and
//! its pinned record count, so it now runs once per file from the `BOOKS` table.
//!
//! This supersedes the prior representative-sample cycles (`e08607e`,
//! `eaaa6b7`, `1689b16`), which were correct against the original scope doc's
//! "representative sample" criterion but not against the amended "every item"
//! criterion. It required the SD-17 parser-merge fix (`22eeed9`) to land first —
//! without it, `.COPY=` records and coincidentally-same-named plain
//! records collapsed into merged `EquipmentRecord`s, making full
//! per-item resolution structurally impossible — and the equipment resolver's
//! exact-name-match fix (KEY-less records distinguished only by parenthesized
//! content, e.g. container-size variants, were colliding under the lossy
//! normalized-name fallback).
//!
//! Reads the real PCGen corpus directly (the per-cycle `CORPUS_ROOT`
//! pattern from `decisions.md` §6.6), skipping with a documented
//! `eprintln!` when `CORPUS_ROOT` is unset.

use std::path::PathBuf;

use codex_ingest::pcgen_import::ir_converter::convert_equipment_record;
use codex_ingest::pcgen_import::lst_parser::equipment::parse_equipment_file;
use codex::rules_core::character_input::{
    AbilityScores, ActiveState, CharacterClassLevel, CharacterInput, ChosenCharacterState,
    EquipmentSelection,
};
use codex::rules_core::equipment_resolver::equipment_id_resolve;
use codex::rules_core::pilot_compute_corpus::compute_pilot_with_corpus;
use codex::rules_core::rules_catalog::RuleSetId;
use codex::rules_core::source_content::{SourcePackageContent, SourceRef};

/// Each Core Rulebook equipment file and its pinned distinct-record count.
const BOOKS: &[(&str, usize)] = &[("arms_armor", 310), ("general", 453), ("magic_items", 1556)];

/// The record's corpus identity: its own `KEY:` when the source line carried
/// one, else its name.
///
/// SD-35 `AT-35-E6-003-RULED` cycle 13: this was
/// `equipment_resolver::equipment_key_token`, which took an ingest-format
/// parser row and lived on the live side. The rule is settled as
/// `CorpusEquipmentRecord::identity` now, so a test holding a parser row asks
/// the converter for it.
fn row_identity(record: &codex_ingest::pcgen_import::lst_parser::equipment::EquipmentRecord) -> String {
    codex_ingest::pcgen_import::ir_converter::equipment_record_to_corpus(record).identity
}

fn corpus_root() -> Option<PathBuf> {
    match std::env::var("CORPUS_ROOT") {
        Ok(value) => {
            let path = PathBuf::from(value);
            if path.is_dir() { Some(path) } else { None }
        }
        Err(_) => None,
    }
}

fn cr_equip_path(root: &std::path::Path, book: &str) -> PathBuf {
    root.join(format!("pathfinder/paizo/roleplaying_game/core_rulebook/cr_equip_{book}.lst"))
}

fn base_input(label: &str) -> CharacterInput {
    CharacterInput {
        case_id: Some(label.to_string()),
        source_package_id: label.to_string(),
        chosen: ChosenCharacterState {
            selected_traits: Vec::new(),
            race_id: "human".to_string(),
            class_levels: vec![CharacterClassLevel {
                class_id: "fighter".to_string(),
                level: 1,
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

#[test]
fn every_real_corpus_item_resolves_reaches_equipped_items_and_grounds_through_table_cell() {
    let Some(root) = corpus_root() else {
        eprintln!(
            "CORPUS_ROOT not set or not a directory; skipping (set \
             CORPUS_ROOT=$HOME/workspace/repos/pcgen/data to enable)"
        );
        return;
    };
    for &(book, expected_count) in BOOKS {
        every_item_of_one_file_resolves(&root, book, expected_count);
    }
}

fn every_item_of_one_file_resolves(root: &std::path::Path, book: &str, expected_count: usize) {
    let cr_equip = cr_equip_path(root, book);
    if !cr_equip.is_file() {
        eprintln!(
            "canonical cr_equip_{book}.lst not present at {}; skipping",
            cr_equip.display()
        );
        return;
    }

    let parsed = parse_equipment_file(&cr_equip)
        .unwrap_or_else(|e| panic!("cr_equip_{book}.lst must parse: {e:?}"));
    assert!(
        !parsed.entries.is_empty(),
        "corpus-existence check must find {book} records"
    );
    assert_eq!(
        parsed.entries.len(),
        expected_count,
        "expected {expected_count} distinct {book} records post-merge-fix; if this \
         changes the corpus or the parser changed — regenerate \
         equipment_data::{book}"
    );

    let label = format!("cr_equip_{book}");
    let source_ref = SourceRef {
        source_path: cr_equip.display().to_string(),
        line: 1,
    };
    let mut corpus = SourcePackageContent::empty(&label, source_ref);
    for record in &parsed.entries {
        corpus.push(convert_equipment_record(record));
    }

    // Every record's own canonical identity (KEY: token, falling back to
    // name) must resolve, and its table_cell must now be grounded (the
    // table store was generated from this exact corpus file).
    let mut input = base_input(&label);
    for record in &parsed.entries {
        let identity = row_identity(record);
        let identity = identity.as_str();
        let resolved = equipment_id_resolve(identity, RuleSetId::Crb, &corpus);
        let (resolved_record, table_cell) = resolved.unwrap_or_else(|| {
            panic!("expected equipment_id_resolve to resolve '{identity}'")
        });
        assert_eq!(&resolved_record.name, &record.name);
        assert!(
            table_cell.is_some(),
            "expected '{identity}' to ground through the full CRB table store"
        );
        input.chosen.equipment_selections.push(EquipmentSelection {
            item_id: identity.to_string(),
            equipped_or_active: true,
            active_state: ActiveState::EquippedActive,
            applied_modifiers: Vec::new(),
        });
    }

    let receipt = compute_pilot_with_corpus(&input, &corpus);
    assert_eq!(
        receipt.corpus_derived.equipped_items.len(),
        parsed.entries.len(),
        "expected every one of the {} {book} records to resolve into its own \
         equipped_items entry",
        parsed.entries.len()
    );
    for item in &receipt.corpus_derived.equipped_items {
        assert!(
            item.table_cell.is_some(),
            "expected equipped_items entry for '{}' to carry a table_cell",
            item.item_id
        );
        assert!(!item.equipment_record_name.is_empty());
    }
}
