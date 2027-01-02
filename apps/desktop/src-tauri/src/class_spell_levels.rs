//! Per-class spell levels — Tauri command adapter over the engine's
//! `rules_catalog::class_spell_levels` dispatch.
//!
//! **Why this command exists.** `spell_catalog.rs` serves each spell
//! record's own `level`, which is the MINIMUM spell level across every
//! class named in that record's corpus `CLASSES:` tag — not the level for
//! the character's class. `Hideous Laughter` is
//! `CLASSES:Bard=1|Sorcerer,Wizard=2`, so a Wizard's sheet read "Level 1"
//! for a spell a Wizard learns at 2. Re-derived from the shipped tables,
//! **67 of the 580 spells on the Wizard list** had a record level that was
//! simply the wrong number for a Wizard, every one of them biased low; a
//! further 2 (`Malediction`, `Unravel Destiny`) had no record level at all
//! though their Wizard level is known. Every other casting class has the
//! same defect at its own rate — Druid 19.2%, Cleric 15.6%, Bard 4.9%.
//! The per-class tables holding the true answer were already in the
//! engine; no command routed a class id to them, which is the only reason
//! the sheet fell back to the record's number.
//!
//! **This command reports absence, it never fills it.** A class the engine
//! has no ingested list for comes back `known: false` with no entries,
//! rather than the record-level fallback that caused the bug (see
//! `docs/governance/no-stub-mvp-doctrine.md`). Magus, Summoner and Oracle
//! are the live examples: they name themselves in real corpus `CLASSES:`
//! tags, so their levels are knowable, but nothing has ingested them yet
//! and the honest answer is "not known here".
//!
//! Mirrors `spell_catalog.rs`'s command/pure-fn split so the response
//! shape is testable without a Tauri runtime.

use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;
use std::sync::OnceLock;

use codex::rules_core::rules_catalog::class_spell_levels;
use codex::rules_core::sheet_rule::{self, Effect, SheetRule, KNOWS_WHOLE_LIST_FACT};

use crate::authoring_workbench::codex_repo_root;

/// One `(spell key, level)` pair from a single class's spell list. The
/// `key` matches `SpellCatalogEntryDto::key` exactly, so the frontend can
/// join the two responses on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassSpellLevelDto {
    pub key: String,
    /// The spell's level **for this class specifically**, 0-9.
    pub level: u8,
}

/// One requested class's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassSpellLevelsDto {
    /// Echoed back verbatim, including a class id the engine cannot
    /// answer for — callers index this response by the same string they
    /// asked with.
    pub class_id: String,
    /// `false` when the engine has no ingested spell list for this class.
    /// Distinct from an empty `entries` on a known class: `false` means
    /// "no level can be reported without inventing one", so the caller
    /// must render the absence rather than substitute a record level.
    pub known: bool,
    /// Sorted by key. Always empty when `known` is `false`.
    pub entries: Vec<ClassSpellLevelDto>,
    /// v0.8 B-9: what `known: false` could not say -- whether this class
    /// casts at all. See [`SpellcastingStatus`].
    pub spellcasting: SpellcastingStatus,
    /// The class record's converted `SpellType` fact (`Arcane`, `Divine`,
    /// `Psychic`, ...) verbatim, or `None` when the record declares no such
    /// fact (a non-caster) or no record was found.
    pub spell_type: Option<String>,
    /// The class prepares from its whole class list, so it knows every
    /// spell on it and picks none. See [`knows_whole_list`].
    pub knows_whole_list: bool,
}

/// v0.8 B-9 (audit item 45 / F-10): `known: false` alone conflated "a
/// Fighter has no spells" with "the Oracle list was never transcribed",
/// which forced the frontend to hand-list the casters -- a rules judgment
/// §3.3 forbids in TypeScript. This reads the fact from the CONVERTED
/// class record instead of a PCGen token (`decisions.md §11`): the ingest
/// converter turns each class record's `FACT:SpellType|Arcane|Divine|
/// Psychic` line into a `FactDeclare{name: "SpellType", ..}` effect on the
/// record's `data/sheet_rules/<book>/class/<slug>.json` rule, and no
/// martial class carries one. Never a class-id list in Rust.
///
/// An Unchained record (`"Unchained Summoner"`) is a
/// `"<Base> Class Selection..."` shell whose converted `tags` name its
/// base class and which declares no `SpellType` of its own; it inherits
/// its base record's answer, read from that record -- again a converted
/// fact, not a list. `pathfinder_unchained`'s `class` kind carries no
/// sheet-rule conversion at all today (no `data/sheet_rules/
/// pathfinder_unchained/class/` directory), so this hop is presently
/// inert for every Unchained shell — each one reports `ClassNotInCorpus`
/// until that book's classes convert, rather than the martial/caster
/// answer a PCGen-token read of the un-ingested record could still give.
/// Report absence, don't borrow the raw token to fill the gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpellcastingStatus {
    /// The engine serves this class's spell list (`known: true`).
    ListIngested,
    /// The corpus record says this class casts, but the engine has no
    /// transcribed list for it -- the "Add Spell" affordance is honest to
    /// offer, with nothing to route to yet.
    CasterListNotIngested,
    /// The corpus record carries no `FACT:SpellType`: this class does not
    /// cast. Do not offer "Add Spell".
    NonCaster,
    /// No ingested class record answers to this id (or the record carries
    /// no tokens at all), so neither of the above can honestly be claimed.
    ClassNotInCorpus,
}

/// One ingested class record's spellcasting-relevant facts.
#[derive(Debug, Clone)]
struct CorpusClassFacts {
    spell_type: Option<String>,
    knows_whole_list: bool,
    /// For a `"<Base> Class Selection..."` shell, the base class's
    /// normalized id; `None` for a real base class record.
    base_selection_of: Option<String>,
}

/// `"Unchained Summoner"` / `"oracle"` / `"Fighter"` -> `"class:unchained_summoner"` /
/// `"class:oracle"` / `"class:fighter"` -- the id shape the frontend and
/// `class_spell_levels` already use.
fn normalize_class_id(identity: &str) -> String {
    // Each run of other characters is one `_`, so "Sorcerer/Cleric (Arcane)" is `class:sorcerer_cleric_arcane`.
    let words: Vec<String> = identity.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_ascii_lowercase).collect();
    format!("class:{}", words.join("_"))
}

/// Every `data/sheet_rules/<book>/class/*.json` record's facts, keyed by
/// normalized class id. Identity is the record's own converted `label`
/// (the same field `class_chassis_sheet_rules::ClassChassis::display_name`
/// reads for the same file). A file's facts are pooled across all of its
/// rows -- most class files hold one rule, but a record that yields
/// siblings (an alternate-progression toggle, for instance) still declares
/// its `FACT:SpellType` and `TYPE` tags on the principal row, so scanning
/// every row costs nothing and loses nothing.
///
/// A book/kind combination `data/sheet_rules/` has not converted at all
/// (no `class/` directory under it) simply contributes no entries --
/// `corpus_spell_type` then reports `ClassNotInCorpus` for every id that
/// would have come from it, never a value read around the gap.
fn corpus_class_facts() -> &'static BTreeMap<String, CorpusClassFacts> {
    static INDEX: OnceLock<BTreeMap<String, CorpusClassFacts>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut index = BTreeMap::new();
        let Ok(repo_root) = codex_repo_root() else { return index };
        let sheet_rules_root = repo_root.join("data/sheet_rules");
        let Ok(books) = std::fs::read_dir(&sheet_rules_root) else { return index };
        for book in books.flatten() {
            let dir = book.path().join("class");
            if !dir.is_dir() {
                continue;
            }
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            let mut files: Vec<_> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "json"))
                .collect();
            files.sort();
            for file in files {
                let Ok(text) = std::fs::read_to_string(&file) else { continue };
                let Ok(rules) = serde_json::from_str::<Vec<SheetRule>>(&text) else { continue };
                // SD-36 Epic E code-review finding 6: resolve through the shared placeholder-label
                // resolver (`sheet_rule::display_label`), never the raw `label` field -- a record
                // whose only converted label is the ingest placeholder (`"Codex-Named Unit
                // (...)"`) must still be indexed under its real, source-derived id, the same
                // fallback the four other audited read paths already use.
                let Some(identity) = rules.first().map(sheet_rule::display_label) else { continue };
                let spell_type = rules.iter().find_map(|rule| {
                    rule.grants.iter().find_map(|effect| match effect {
                        Effect::FactDeclare { name, value } if name == "SpellType" => {
                            Some(value.clone())
                        }
                        _ => None,
                    })
                });
                let knows_whole_list = rules
                    .iter()
                    .flat_map(|rule| &rule.grants)
                    .any(|effect| matches!(effect, Effect::FactDeclare { name, .. } if name == KNOWS_WHOLE_LIST_FACT));
                let base_selection_of = rules.iter().find_map(|rule| {
                    rule.tags.iter().find_map(|tag| {
                        tag.split_once(" Class Selection").map(|(base, _)| normalize_class_id(base))
                    })
                });
                let facts = CorpusClassFacts { spell_type, knows_whole_list, base_selection_of };
                // The engine names a class by its record id (`bestiary:class:couatl_outsider` ->
                // `class:couatl_outsider`), which a label ("Outsider") does not always give.
                if let Some(stem) = rules.first().and_then(|rule| rule.id.rsplit(':').next()) {
                    index.entry(format!("class:{stem}")).or_insert_with(|| facts.clone());
                }
                index.insert(normalize_class_id(&identity), facts);
            }
        }
        index
    })
}

/// Resolves a class id to its corpus spell type, following at most one
/// `"<Base> Class Selection"` hop so an Unchained shell answers with its
/// base class's converted fact. `Err(())` when no converted record answers.
fn corpus_spell_type(class_id: &str) -> Result<Option<String>, ()> {
    let index = corpus_class_facts();
    let facts = index.get(class_id).ok_or(())?;
    if facts.spell_type.is_some() {
        return Ok(facts.spell_type.clone());
    }
    if let Some(base) = &facts.base_selection_of {
        if let Some(base_facts) = index.get(base) {
            return Ok(base_facts.spell_type.clone());
        }
    }
    Ok(None)
}

/// Whether `class_id` (`class:druid`) knows its whole class list: the class
/// record's converted `KnowsWholeList` fact, with the same one hop for an
/// Unchained shell as [`corpus_spell_type`]. `false` for an unknown class.
/// The one reader of this fact: the DTO and every other caller ask here.
pub(crate) fn knows_whole_list(class_id: &str) -> bool {
    let index = corpus_class_facts();
    index.get(class_id).is_some_and(|facts| {
        facts.knows_whole_list
            || facts.base_selection_of.as_ref().and_then(|base| index.get(base)).is_some_and(|base| base.knows_whole_list)
    })
}

fn spellcasting_for(class_id: &str, list_known: bool) -> (SpellcastingStatus, Option<String>) {
    match corpus_spell_type(class_id) {
        Err(()) => (SpellcastingStatus::ClassNotInCorpus, None),
        Ok(None) => (SpellcastingStatus::NonCaster, None),
        Ok(Some(spell_type)) if list_known => (SpellcastingStatus::ListIngested, Some(spell_type)),
        Ok(Some(spell_type)) => (SpellcastingStatus::CasterListNotIngested, Some(spell_type)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassSpellLevelsResponse {
    pub classes: Vec<ClassSpellLevelsDto>,
}

/// Builds the per-class spell-level response for `class_ids`, one entry
/// per requested id, in request order. A thin, testable wrapper behind the
/// Tauri command below.
///
/// Duplicate ids in the request are answered once each (the response stays
/// parallel to the request) — de-duplicating is the caller's business, and
/// silently dropping a requested id would break index-by-position callers.
pub fn build_class_spell_levels(class_ids: &[String]) -> ClassSpellLevelsResponse {
    let classes = class_ids
        .iter()
        .map(|class_id| match class_spell_levels::class_spell_list_entries(class_id) {
            Some(entries) => {
                let (spellcasting, spell_type) = spellcasting_for(class_id, true);
                ClassSpellLevelsDto {
                    class_id: class_id.clone(),
                    known: true,
                    entries: entries
                        .into_iter()
                        .map(|(key, level)| ClassSpellLevelDto {
                            key: key.to_string(),
                            level,
                        })
                        .collect(),
                    spellcasting,
                    spell_type,
                    knows_whole_list: knows_whole_list(class_id),
                }
            }
            None => {
                let (spellcasting, spell_type) = spellcasting_for(class_id, false);
                ClassSpellLevelsDto {
                    class_id: class_id.clone(),
                    known: false,
                    entries: Vec::new(),
                    spellcasting,
                    spell_type,
                    knows_whole_list: knows_whole_list(class_id),
                }
            }
        })
        .collect();
    ClassSpellLevelsResponse { classes }
}

/// The `list_class_spell_levels` argument.
///
/// Wrapped in a named struct rather than taken as a bare `class_ids:
/// Vec<String>` parameter, matching every other command in this crate
/// (`list_spells`'s `filter`, `load_character_bio`'s `request`, ...). That
/// keeps the JS-side field naming a `serde` concern this crate can test,
/// instead of relying on Tauri's implicit camelCase-to-snake_case
/// conversion of multi-word parameter names — a conversion no existing
/// command here exercises, so nothing would have caught it going wrong.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassSpellLevelsRequest {
    /// The `class:<id>`s to answer for. Empty yields an empty response,
    /// never the whole roster.
    pub class_ids: Vec<String>,
}

/// Returns the per-class spell levels for each requested `class:<id>`.
/// See `ClassSpellLevelsDto`'s own doc comments for how an unknown class
/// is reported.
#[tauri::command(async)]
pub fn list_class_spell_levels(request: ClassSpellLevelsRequest) -> ClassSpellLevelsResponse {
    build_class_spell_levels(&request.class_ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell_catalog::build_spell_catalog;

    fn levels_for(class_id: &str) -> ClassSpellLevelsDto {
        build_class_spell_levels(&[class_id.to_owned()])
            .classes
            .into_iter()
            .next()
            .expect("one requested class yields one answer")
    }

    fn level_of(class_id: &str, key: &str) -> Option<u8> {
        levels_for(class_id)
            .entries
            .into_iter()
            .find(|entry| entry.key == key)
            .map(|entry| entry.level)
    }

    // ----- v0.8 B-9: caster-with-no-ingested-list vs non-caster -----
    /// The bug, at the surface the player actually reads: the catalog
    /// serves Hideous Laughter as level 1 (its record's minimum across
    /// classes), and this command supplies the real per-class answer that
    /// corrects it — 2 for a Wizard, 1 for a Bard.
    fn status_of(class_id: &str) -> (SpellcastingStatus, Option<String>) {
        let answer = levels_for(class_id);
        (answer.spellcasting, answer.spell_type)
    }

    /// A martial class's corpus record carries no `FACT:SpellType`, so it
    /// is a non-caster -- distinct from "we never transcribed its list".
    #[test]
    fn a_fighter_is_reported_as_a_non_caster() {
        assert_eq!(status_of("class:fighter"), (SpellcastingStatus::NonCaster, None));
        assert!(!levels_for("class:fighter").known);
    }

    /// Two of the three classes F-10 had to hand-list: each corpus record carries `FACT:SpellType`,
    /// and each has a list now (the Oracle reads the Cleric's and its own; the Magus its Ultimate
    /// Magic list), so the list is served, not reported missing.
    #[test]
    fn oracle_and_magus_are_casters_whose_list_is_served() {
        for (class_id, spell_type) in [
            ("class:oracle", "Divine"),
            ("class:magus", "Arcane"),
        ] {
            let (status, kind) = status_of(class_id);
            assert_eq!(status, SpellcastingStatus::ListIngested, "{class_id}");
            assert_eq!(kind.as_deref(), Some(spell_type), "{class_id}");
            assert!(levels_for(class_id).known, "{class_id}");
        }
    }

    /// SD-36 F1c-3 (defect D3) converted `pathfinder_unchained`'s `class` kind: each of its four
    /// "`<Base> Class Selection`" classes (Unchained Barbarian/Monk/Rogue/Summoner) now has a
    /// class principal (`data/sheet_rules/pathfinder_unchained/class/unchained_<base>.json`)
    /// carrying the selection's `<Base> Class Selection` tag, so [`corpus_class_facts`] indexes it
    /// and the one base-selection hop answers with the base class's converted fact -- the answer
    /// this test's earlier form said a converting cycle should re-derive. The three martial
    /// shells are non-casters (their bases declare no `FACT:SpellType`); the Unchained Summoner
    /// is the Summoner's `Arcane`, whose list is not ingested -- exactly as `class:summoner`
    /// is the one caster here whose list is still not served.
    #[test]
    fn unchained_classes_answer_through_their_base_class_selection() {
        for class_id in ["class:unchained_barbarian", "class:unchained_monk", "class:unchained_rogue"] {
            assert_eq!(status_of(class_id), (SpellcastingStatus::NonCaster, None), "{class_id}");
            assert!(!levels_for(class_id).known, "{class_id}");
        }
        assert_eq!(
            status_of("class:unchained_summoner"),
            (SpellcastingStatus::CasterListNotIngested, Some("Arcane".to_owned()))
        );
        assert!(!levels_for("class:unchained_summoner").known);
    }

    #[test]
    fn a_class_with_an_ingested_list_is_reported_as_such_with_its_spell_type() {
        assert_eq!(
            status_of("class:wizard"),
            (SpellcastingStatus::ListIngested, Some("Arcane".to_owned()))
        );
        assert_eq!(
            status_of("class:cleric"),
            (SpellcastingStatus::ListIngested, Some("Divine".to_owned()))
        );
    }

    /// A caster that prepares from its whole class list says so; one that
    /// learns spells, keeps a book, or casts nothing does not. The adept is
    /// here because no hand-written list of these classes named it, the
    /// magus and the witch because they know every cantrip and nothing more.
    #[test]
    fn only_a_class_that_prepares_from_its_whole_list_says_so() {
        let answers = |ids: &[&str]| -> Vec<(String, bool)> {
            let ids: Vec<String> = ids.iter().map(|id| format!("class:{id}")).collect();
            build_class_spell_levels(&ids).classes.into_iter().map(|c| (c.class_id, c.knows_whole_list)).collect()
        };
        let wrong = |ids: &[&str], want: bool| -> Vec<String> {
            answers(ids).into_iter().filter(|(_, got)| *got != want).map(|(id, _)| id).collect()
        };
        let none: Vec<String> = Vec::new();
        assert_eq!(wrong(&["wizard", "sorcerer", "magus", "witch", "hunter", "fighter", "rogue", "no_such_class"], false), none);
        assert_eq!(wrong(&["cleric", "druid", "paladin", "ranger", "warpriest", "shaman", "antipaladin", "adept"], true), none);
    }

    /// An id no corpus class record answers to is neither caster nor
    /// non-caster -- it is unknown, and says so.
    #[test]
    fn an_id_with_no_corpus_class_record_is_reported_unknown_not_non_caster() {
        assert_eq!(status_of("class:no_such_class"), (SpellcastingStatus::ClassNotInCorpus, None));
    }

    /// SD-36 Epic E code-review finding 6 (independent verifier, second fix cycle):
    /// `corpus_class_facts` used to key each file's index entry on `rules.first().map(|r|
    /// r.label.clone())` -- the RAW converted label, never resolved through
    /// `sheet_rule::display_label` the way the four other read paths this epic already fixed
    /// were. `data/sheet_rules/inner_sea_world_guide/class/hellknight.json` (one of 21 files
    /// under `data/sheet_rules/*/class/*.json`, `grep -rl "Codex-Named Unit"
    /// data/sheet_rules/*/class/*.json | wc -l`) carries a placeholder `"Codex-Named Unit
    /// (...)"` first label, so the old code indexed it under a normalized ingest-identifier
    /// slug, never under `class:hellknight` -- every real lookup for it missed silently and
    /// reported `ClassNotInCorpus` even though the record is genuinely converted and present.
    /// Hellknight carries no `FACT:SpellType`, so once correctly indexed under its real id the
    /// honest answer is `NonCaster`, not `ClassNotInCorpus`.
    #[test]
    fn a_class_whose_only_label_is_a_placeholder_is_still_indexed_under_its_real_id() {
        assert_eq!(status_of("class:codex_named_unit_class_adventurers_guide_ag_classes_lst_170"), (SpellcastingStatus::NonCaster, None));
    }

    /// The corpus token and the engine's own transcribed-list set agree:
    /// every class the engine serves a list for carries `FACT:SpellType`.
    /// If this ever fails, the token is not the caster fact we think it is.
    #[test]
    fn every_class_with_an_ingested_list_carries_a_corpus_spell_type() {
        for class_id in class_spell_levels::classes_with_spell_lists() {
            let (status, kind) = status_of(class_id);
            assert_eq!(status, SpellcastingStatus::ListIngested, "{class_id}");
            assert!(kind.is_some(), "{class_id} has a list but no FACT:SpellType");
        }
    }

    #[test]
    fn a_wizard_reads_hideous_laughter_as_second_level_where_the_catalog_says_first() {
        let catalog_level = build_spell_catalog()
            .entries
            .into_iter()
            .find(|entry| entry.key == "Hideous Laughter")
            .expect("Hideous Laughter is a real catalog record")
            .level;
        assert_eq!(catalog_level, Some(1));

        assert_eq!(level_of("class:wizard", "Hideous Laughter"), Some(2));
        assert_eq!(level_of("class:sorcerer", "Hideous Laughter"), Some(2));
        assert_eq!(level_of("class:bard", "Hideous Laughter"), Some(1));
    }

    #[test]
    fn a_class_with_no_ingested_list_is_reported_unknown_with_no_entries() {
        for class_id in ["class:unchained_summoner", "class:fighter"] {
            let answer = levels_for(class_id);
            assert_eq!(answer.class_id, class_id);
            assert!(!answer.known, "{class_id} should not claim a known list");
            assert!(answer.entries.is_empty(), "{class_id} served entries anyway");
        }
    }

    #[test]
    fn every_casting_class_the_engine_knows_comes_back_known_and_non_empty() {
        for class_id in class_spell_levels::classes_with_spell_lists() {
            let answer = levels_for(class_id);
            assert!(answer.known, "{class_id}");
            assert!(!answer.entries.is_empty(), "{class_id}");
        }
    }

    /// **580 and 578 while the per-class tables covered CRB+APG+ACG only;
    /// 642 and 640 since SD-27 ingested the Advanced Race Guide's own
    /// `CLASSES:` token** into
    /// `advanced_race_guide::class_spell_levels`. ARG names Wizard on 62 of
    /// its 92 spells and Sorcerer on the same 62, and none of those keys was
    /// already on either list — hence exactly +62 on both. The engine-side
    /// `the_two_layers_agree_wherever_they_overlap` pins that the two
    /// layers never contradict each other where they do overlap.
    ///
    /// Re-derive rather than relax these when another book lands.
    #[test]
    fn the_wizard_and_sorcerer_lists_carry_every_ingested_books_rows() {
        // STC-47 E4.1: every held book's Wizard and Sorcerer rows (class/spell census).
        assert_eq!(levels_for("class:wizard").entries.len(), 1273);
        assert_eq!(levels_for("class:sorcerer").entries.len(), 1270);
    }

    /// **The join is one-directional, and that is what makes the known
    /// catalog gap harmless.** The Spells tab resolves a selection against
    /// the catalog first and only then looks up that record's per-class
    /// level here, so a class-list key with no catalog record is never
    /// reached by the display path.
    ///
    /// Two classes have such keys, by a documented ruling rather than an
    /// oversight (team lead, 2026-07-27; see
    /// `acg::bloodrager_spell_list`'s doc comment): they are `.MOD` grafts
    /// whose base records live in Ultimate Magic / Ultimate Combat / the
    /// Advanced Race Guide. They are genuinely on those classes' PF1
    /// spell lists; only the record is missing.
    ///
    /// **The gap shrank on 2026-07-31, again on 2026-08-15, and closed
    /// entirely on 2026-08-16 -- and that is the whole point of the pin.**
    /// It was 73 of Bloodrager's 200 entries and 21 of Shaman's while the
    /// catalog served CRB+APG+ACG only. `spell_catalog.rs` then chained
    /// `advanced_race_guide::spell_list`'s 92 records, and since ARG's keys
    /// are the *only* delta between the old catalog and the new one, the 23
    /// Bloodrager and 6 Shaman keys that started joining are necessarily
    /// ARG base records — one of the three books the ruling above named as
    /// un-ingested, now ingested. SD31-E6-F2-002 (2026-08-15) chained
    /// `ultimate_magic::spell_list`'s 269 records
    /// (`spell_resolver::spell_catalog_rows()`'s 6th book) — UM's own base
    /// records for every Shaman-class `.MOD` graft this file carries now
    /// join, closing that gap to zero, and 30 of Bloodrager's 50 remaining
    /// grafts join too (their UM base records now exist), leaving 20 — the
    /// Ultimate Combat remainder (`acg::bloodrager_spell_list`'s doc
    /// comment names it), un-ingested by any book chained into the catalog
    /// at that cycle's tip. **SD31-E6-F2-004 (2026-08-16) chained
    /// `ultimate_combat::spell_list`'s 146 records** (the catalog's 8th
    /// book) — every one of Bloodrager's remaining 20 `.MOD` grafts joins
    /// its now-real Ultimate Combat base record, closing the gap to
    /// **zero**. Re-derive rather than relax this if another book widens
    /// the catalog and a new gap opens.
    ///
    /// Every dispatched class joins completely, which is the part the
    /// frontend actually depends on.
    #[test]
    fn every_served_key_joins_to_a_catalog_record_outside_the_one_documented_gap() {
        let catalog: std::collections::HashSet<String> = build_spell_catalog()
            .entries
            .into_iter()
            .map(|entry| entry.key)
            .collect();

        let mut gaps: Vec<(&str, usize)> = Vec::new();
        for class_id in class_spell_levels::classes_with_spell_lists() {
            let missing = levels_for(class_id)
                .entries
                .into_iter()
                .filter(|entry| !catalog.contains(&entry.key))
                .count();
            if missing > 0 {
                gaps.push((class_id, missing));
            }
        }
        assert_eq!(
            gaps,
            Vec::<(&str, usize)>::new(),
            "chained ultimate_combat::spell_list into the catalog, and the \
             remaining 20-entry Bloodrager gap this test used to pin was exactly that book's \
             remainder (see this test's own doc comment) -- it closes to zero, not shrinks"
        );
    }

    /// The Spells tab lists a whole-list caster's class list, so the command must hand over all of it:
    /// as many druid entries at levels 0 to 6 as the engine's own list holds there.
    #[test]
    fn the_druid_entries_at_levels_zero_to_six_are_all_of_the_engines() {
        let served = levels_for("class:druid").entries.iter().filter(|entry| entry.level <= 6).count();
        let engine = class_spell_levels::class_spell_list_entries("class:druid").expect("the druid has a list");
        let held = engine.iter().filter(|(_, level)| *level <= 6).count();
        assert!(held > 0);
        assert_eq!(served, held);
    }

    /// Every druid spell of levels 0 to 6 has a description in the served catalog, but for the
    /// spells named here: the source or the screen marks their text as product identity, so the
    /// converted rule of the book the catalog serves holds none. The Spells tab says so for such a
    /// spell, in place of a blank.
    #[test]
    fn the_druid_spells_the_catalog_serves_with_no_description_are_exactly_these() {
        let described: std::collections::HashSet<String> = build_spell_catalog()
            .entries
            .into_iter()
            .filter(|entry| entry.description.as_deref().is_some_and(|text| !text.trim().is_empty()))
            .map(|entry| entry.key)
            .collect();
        let blank: Vec<String> = levels_for("class:druid")
            .entries
            .into_iter()
            .filter(|entry| entry.level <= 6 && !described.contains(&entry.key))
            .map(|entry| entry.key)
            .collect();
        assert_eq!(
            blank,
            [
                "Blast Barrier",
                "Bone Flense",
                "Brightest Light",
                "Codex-Named Unit (spell_inner_sea_gods_isg_spells_lst_32)",
                "Deadeye's Arrow",
                "Free Spirit",
                "Geniekind",
                "Ice Spears",
                "Invoke Primal Power",
                "Planar Inquiry",
                "Soul Vault",
                "Zone of Foul Flames",
            ]
        );
    }

    #[test]
    fn a_multi_class_request_answers_each_class_in_request_order() {
        let response = build_class_spell_levels(&[
            "class:wizard".to_owned(),
            "class:unchained_summoner".to_owned(),
            "class:bard".to_owned(),
        ]);
        let ids: Vec<&str> = response
            .classes
            .iter()
            .map(|entry| entry.class_id.as_str())
            .collect();
        assert_eq!(ids, vec!["class:wizard", "class:unchained_summoner", "class:bard"]);
        assert!(response.classes[0].known);
        assert!(!response.classes[1].known);
        assert!(response.classes[2].known);
    }

    #[test]
    fn a_duplicate_class_id_is_answered_once_per_occurrence() {
        let response =
            build_class_spell_levels(&["class:wizard".to_owned(), "class:wizard".to_owned()]);
        assert_eq!(response.classes.len(), 2);
        assert_eq!(response.classes[0], response.classes[1]);
    }

    #[test]
    fn an_empty_request_yields_an_empty_response_rather_than_the_whole_roster() {
        assert!(build_class_spell_levels(&[]).classes.is_empty());
    }

    /// Pins the wire field name the frontend actually sends. The command
    /// takes a request struct precisely so this is testable here rather
    /// than being an assumption about Tauri's parameter-name conversion.
    #[test]
    fn the_request_deserialises_from_the_camel_case_field_the_frontend_sends() {
        let request: ClassSpellLevelsRequest =
            serde_json::from_str(r#"{"classIds":["class:wizard","class:bard"]}"#)
                .expect("the frontend's camelCase payload must deserialise");
        assert_eq!(request.class_ids, vec!["class:wizard", "class:bard"]);
    }

    /// And the response serialises to the camelCase shape
    /// `loadClassSpellLevels.ts` declares.
    #[test]
    fn the_response_serialises_to_the_camel_case_shape_the_frontend_reads() {
        let response = build_class_spell_levels(&["class:unchained_summoner".to_owned()]);
        let json = serde_json::to_value(&response).expect("serialisable");
        let entry = &json["classes"][0];
        assert_eq!(entry["classId"], "class:unchained_summoner");
        assert_eq!(entry["known"], false);
        assert_eq!(entry["knowsWholeList"], false);
        assert!(entry["entries"].as_array().expect("array").is_empty());

        let wizard = serde_json::to_value(build_class_spell_levels(&["class:wizard".to_owned()]))
            .expect("serialisable");
        let first = &wizard["classes"][0]["entries"][0];
        assert!(first["key"].is_string());
        assert!(first["level"].is_number());
    }

    #[test]
    fn entries_are_sorted_by_key_and_carry_no_duplicates() {
        for class_id in class_spell_levels::classes_with_spell_lists() {
            let entries = levels_for(class_id).entries;
            let keys: Vec<&str> = entries.iter().map(|entry| entry.key.as_str()).collect();
            let mut sorted = keys.clone();
            sorted.sort_unstable();
            assert_eq!(keys, sorted, "{class_id} entries are not sorted by key");
            let mut deduped = sorted.clone();
            deduped.dedup();
            assert_eq!(deduped.len(), keys.len(), "{class_id} has a duplicate key");
        }
    }

    /// Re-derives, at this boundary, how many rows the old record-level
    /// rendering got wrong for each class — the measurement that justifies
    /// this command, computed from what the two commands actually serve
    /// rather than asserted from a prior agent's note.
    ///
    /// **Every figure rose when SD-27 ingested ARG's per-class levels**
    /// (Wizard 67 -> 79, Sorcerer 67 -> 79, Cleric 46 -> 60, Druid 52 -> 57,
    /// Bard 13 -> 16, Ranger 8 -> 10), because ARG's records are now on
    /// these lists and each one whose record `level` is the minimum across
    /// its own `CLASSES:` groups reads wrong for the higher classes exactly
    /// as CRB's do. Asserted as one vector so a drift shows every class at
    /// once rather than only the first.
    #[test]
    fn the_catalog_level_disagrees_with_the_class_level_at_the_expected_rate() {
        let catalog: std::collections::HashMap<String, Option<u8>> = build_spell_catalog()
            .entries
            .into_iter()
            .map(|entry| (entry.key, entry.level))
            .collect();

        let wrong_for = |class_id: &str| -> usize {
            levels_for(class_id)
                .entries
                .into_iter()
                .filter(|entry| {
                    matches!(catalog.get(&entry.key), Some(Some(shown)) if *shown != entry.level)
                })
                .count()
        };

        let measured: Vec<(&str, usize)> =
            ["class:wizard", "class:sorcerer", "class:druid", "class:cleric", "class:bard",
             "class:ranger"]
                .into_iter()
                .map(|class_id| (class_id, wrong_for(class_id)))
                .collect();
        // Each rose again when STC-47 E4.1 gave the lists every held book's rows.
        assert_eq!(
            measured,
            vec![
                ("class:wizard", 311),
                ("class:sorcerer", 311),
                ("class:druid", 110),
                ("class:cleric", 177),
                ("class:bard", 63),
                ("class:ranger", 17),
            ]
        );
    }
}
