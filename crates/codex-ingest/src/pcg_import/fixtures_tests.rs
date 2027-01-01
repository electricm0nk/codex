//! Every `.pcg` the oracle and the repo hold goes through the converter, and what comes out goes
//! through the checks the app runs on import. The filter is `pcg_import_fixtures`.
//!
//! **Does not cover:** the desktop's own `import_character` command (E7.2 runs a built binary through
//! it; the verdict here is that command's engine pipeline, retyped), whether a mapped name means the
//! same rule in a 3e or 3.5e file, or a PCGen file that holds a key no fixture does.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use codex::rules_core::character_input::{
    AbilityScores, AbilitySelection, AcquisitionMode, ActiveState, CharacterClassLevel, CharacterInput, ChosenCharacterState, EquipmentSelection,
    SelectedChoice, SkillAllocation, SpellSelection,
};
use codex::rules_core::corpus_loader::{BookCorpusRoot, load_book_corpus};
use codex::rules_core::pilot_compute::build_pilot_headless_receipt;
use codex::rules_core::pilot_compute_corpus::{compute_combat_baseline_from_corpus, compute_selected_skill_modifiers_from_corpus};
use codex::rules_core::source_content::SourcePackageContent;

use super::catalog::Catalog;
use super::map::{CUSTOM_PROPERTIES, KeyRule, MAPPING, SF_SOURCE_PACKAGE_ID, character_input_of, convert, starfinder_verdict};
use super::parse::parse;
use super::wire::{CustomRecord, ImportFile, Outcome};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| Catalog::load(&repo_root()).expect("the checkout holds converted rules"))
}

fn oracle_dir() -> PathBuf {
    match std::env::var("PCGEN_REPO_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var("HOME").expect("HOME")).join("workspace/repos/pcgen"),
    }
}

fn pcg_files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            pcg_files_under(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "pcg") {
            out.push(path);
        }
    }
}

/// F-16: the repo's fixtures and whatever the oracle checkout holds. A CI checkout is sparse and
/// holds fewer than a full clone; `code/testsuite/PCGfiles` is in its cone.
fn fixtures() -> Vec<PathBuf> {
    let mut files = Vec::new();
    pcg_files_under(&repo_root().join("scripts/oracle_harness/eqm-fixtures"), &mut files);
    let repo_count = files.len();
    assert_eq!(repo_count, 13, "scripts/oracle_harness/eqm-fixtures/*.pcg");
    pcg_files_under(&oracle_dir(), &mut files);
    assert!(files.len() - repo_count >= 42, "the pinned oracle's code/testsuite/PCGfiles holds 42 .pcg; found {}", files.len() - repo_count);
    files.sort();
    files
}

/// PCGen 2.4's positional format, which predates `PCGVERSION` (`none_PdfBuster.pcg`: `VERSION:2.4.4`).
/// `decisions.md` §12 reads PCGen 6.x, so these are refused by name.
fn is_older_than_the_format(path: &Path) -> bool {
    let text = String::from_utf8_lossy(&std::fs::read(path).expect("fixture")).into_owned();
    !text.lines().any(|line| line.starts_with("PCGVERSION:") || line.starts_with("CHARACTERNAME:"))
}

/// A Starfinder companion file (`sf_mechanic_drone`): refused by name (`decisions.md §21` Q-A).
fn is_a_starfinder_companion(path: &Path) -> bool {
    let text = String::from_utf8_lossy(&std::fs::read(path).expect("fixture")).into_owned();
    text.lines().any(|line| line == "GAMEMODE:Starfinder") && text.lines().any(|line| line.starts_with("MASTER:"))
}

/// The Starfinder engine's verdict through the import's own catalog (`map::starfinder_verdict`).
fn sf_verdict(file: &ImportFile) -> Result<(), Vec<String>> {
    let package = catalog().for_game_mode("Starfinder").expect("the Starfinder catalog").starfinder_package().expect("its package");
    starfinder_verdict(package, &character_input_of(file)).map_err(|reason| vec![reason])
}

fn converted(path: &Path) -> ImportFile {
    let text = String::from_utf8_lossy(&std::fs::read(path).expect("fixture")).into_owned();
    convert(&text, &path.display().to_string(), catalog()).unwrap_or_else(|err| panic!("{}: {err}", path.display()))
}

fn oracle_fixture(name: &str) -> ImportFile {
    converted(&oracle_dir().join("code/testsuite/PCGfiles").join(name))
}

/// The JSON read back as the app reads it: a file that does not fit the `CharacterInput` here does
/// not fit `character_input_from_dto` there.
fn character_input(file: &ImportFile) -> CharacterInput {
    let json = serde_json::to_value(file).expect("serializes");
    let chosen = &json["characterInput"]["chosen"];
    let text = |value: &serde_json::Value| value.as_str().expect("a string").to_owned();
    let list = |key: &str| chosen[key].as_array().unwrap_or_else(|| panic!("{key} is a list")).clone();
    let abilities = &chosen["abilityScores"];
    let score = |key: &str| abilities[key].as_i64().expect("a score") as i16;
    CharacterInput {
        case_id: Some("import".to_owned()),
        source_package_id: text(&json["characterInput"]["sourcePackageId"]),
        chosen: ChosenCharacterState {
            race_id: text(&chosen["raceId"]),
            class_levels: list("classLevels")
                .iter()
                .map(|row| CharacterClassLevel { class_id: text(&row["classId"]), level: row["level"].as_u64().expect("a level") as u8 })
                .collect(),
            ability_scores: AbilityScores {
                strength: score("strength"),
                dexterity: score("dexterity"),
                constitution: score("constitution"),
                intelligence: score("intelligence"),
                wisdom: score("wisdom"),
                charisma: score("charisma"),
            },
            selected_feats: list("selectedFeats").iter().map(text).collect(),
            skill_allocations: list("skillAllocations")
                .iter()
                .map(|row| SkillAllocation { skill_id: text(&row["skillId"]), ranks: row["ranks"].as_u64().expect("ranks") as u8 })
                .collect(),
            equipment_selections: list("equipmentSelections")
                .iter()
                .map(|row| {
                    let active_state = match row["activeState"].as_str() {
                        Some("EquippedActive") => ActiveState::EquippedActive,
                        Some("SelectedInactive") => ActiveState::SelectedInactive,
                        Some("Absent") => ActiveState::Absent,
                        other => panic!("not an ActiveStateDto: {other:?}"),
                    };
                    EquipmentSelection {
                        item_id: text(&row["itemId"]),
                        equipped_or_active: active_state == ActiveState::EquippedActive,
                        active_state,
                        applied_modifiers: row["appliedModifiers"].as_array().map(|rows| rows.iter().map(text).collect()).unwrap_or_default(),
                    }
                })
                .collect(),
            selected_choices: list("selectedChoices")
                .iter()
                .map(|row| SelectedChoice { choice_set_id: text(&row["choiceSetId"]), selection_id: text(&row["selectionId"]) })
                .collect(),
            selected_traits: list("selectedTraits").iter().map(text).collect(),
            spells_selected: list("spellsSelected")
                .iter()
                .map(|row| SpellSelection {
                    spell_id: text(&row["spellId"]),
                    source_class_id: text(&row["sourceClassId"]),
                    acquisition_mode: match row["acquisitionMode"].as_str() {
                        Some("Known") => AcquisitionMode::Known,
                        Some("Prepared") => AcquisitionMode::Prepared,
                        Some("Granted") => AcquisitionMode::Granted,
                        other => panic!("not an AcquisitionModeDto: {other:?}"),
                    },
                })
                .collect(),
            class_ability_activations: Vec::new(),
            ability_selections: chosen["abilitySelections"]
                .as_array()
                .map(|rows| {
                    rows.iter()
                        .map(|row| AbilitySelection {
                            subtab: text(&row["subtab"]),
                            pool: text(&row["pool"]),
                            record_key: text(&row["recordKey"]),
                            level: row["level"].as_u64().expect("a level") as u8,
                            target: row["target"].as_str().map(str::to_owned),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        },
        selection_provenance: Vec::new(),
    }
}

fn app_corpus() -> &'static SourcePackageContent<'static> {
    static CORPUS: OnceLock<SourcePackageContent<'static>> = OnceLock::new();
    CORPUS.get_or_init(|| {
        let dir = repo_root().join("apps/desktop/src-tauri/resources/corpus_fixtures");
        load_book_corpus(&[BookCorpusRoot { book_id: "desktop_ui_fixtures", dir: dir.as_path() }])
    })
}

/// `resolve_unified_pilot_snapshot`'s verdict (`pf1_adapter.rs`), the gate `import_character` saves
/// behind: the two posture diagnostics are decided by the corpus pillars, every other one blocks.
fn engine_verdict(input: &CharacterInput) -> Result<(), Vec<String>> {
    let receipt = build_pilot_headless_receipt(input);
    let blocking: Vec<String> = receipt
        .computation
        .diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic.claim_blocking && diagnostic.id != "combat.baseline_unsupported" && diagnostic.id != "skill.selected_modifier.unsupported"
        })
        .map(|diagnostic| diagnostic.id.clone())
        .collect();
    if !blocking.is_empty() {
        return Err(blocking);
    }
    let mut unmet = Vec::new();
    if let Err(reasons) = compute_combat_baseline_from_corpus(&receipt.computation, input, app_corpus()) {
        unmet.extend(reasons);
    }
    if let Err(reasons) = compute_selected_skill_modifiers_from_corpus(&receipt.computation, input, app_corpus()) {
        unmet.extend(reasons);
    }
    if unmet.is_empty() { Ok(()) } else { Err(unmet) }
}

#[test]
fn pcg_import_fixtures_every_file_converts_and_every_line_is_reported() {
    let files = fixtures();
    let mut lines_total = 0usize;
    let mut refused = 0usize;
    for path in &files {
        let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
        if is_older_than_the_format(path) {
            let err = convert(&text, "old.pcg", catalog()).unwrap_err();
            assert!(err.contains("old.pcg is not a PCGen 6 character"), "{err}");
            refused += 1;
            continue;
        }
        if is_a_starfinder_companion(path) {
            let err = convert(&text, "companion.pcg", catalog()).unwrap_err();
            assert!(err.contains("companion.pcg is a Drone file, a companion of"), "{err}");
            refused += 1;
            continue;
        }
        let file = converted(path);
        let data_lines = parse(&text).len();
        lines_total += data_lines;
        let read_lines = file.report.lines.iter().filter(|line| line.outcome != Outcome::Added).count();
        assert_eq!(read_lines, data_lines, "{}: every line of the file has one report line", path.display());
        assert!(!file.display_label.trim().is_empty(), "{}", path.display());
        assert!(!file.character_input.chosen.class_levels.is_empty(), "{}", path.display());
        let input = character_input(&file);
        let expected = if file.report.game_mode == "Starfinder" { SF_SOURCE_PACKAGE_ID } else { "pf1.core_rulebook" };
        assert_eq!(input.source_package_id, expected, "{}", path.display());
        let custom = [&file.custom.feats, &file.custom.equipment, &file.custom.spells];
        let mut ids = std::collections::BTreeSet::new();
        for record in custom.iter().flat_map(|records| records.iter()) {
            assert!(ids.insert(record.id.clone()), "{}: duplicate custom id {}", path.display(), record.id);
            assert!(!record.name.trim().is_empty() && record.name.chars().count() <= 400,"{}: {:?}", path.display(), record.name);
            assert!(record.description.chars().count() <= 10_000);
            assert!(record.stats.len() <= 40);
            for stat in &record.stats {
                assert!(!stat.label.trim().is_empty() && !stat.value.trim().is_empty(), "{}: {record:?}", path.display());
            }
        }
    }
    println!("pcg_import_fixtures: {} files, {refused} refused as older than the format, {lines_total} data lines", files.len());
    assert!(refused >= 1, "none_PdfBuster.pcg is in the pinned oracle's PCGfiles");
}

/// The partition is the file's own: a file naming only a race and classes Codex holds must compute.
/// One that names another cannot, and the import's refusal is the engine's, by name; those are
/// PCGen's test characters and other game systems' classes.
#[test]
fn pcg_import_fixtures_a_file_of_held_classes_computes() {
    let mut computed = 0usize;
    let mut refused_by_class = Vec::new();
    let mut wrong = Vec::new();
    for path in fixtures().into_iter().filter(|path| !is_older_than_the_format(path) && !is_a_starfinder_companion(path)) {
        let file = converted(&path);
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let verdict = if file.game_system == SF_SOURCE_PACKAGE_ID { sf_verdict(&file) } else { engine_verdict(&character_input(&file)) };
        println!("{name}: mode={} classes={:?} race={:?} verdict={:?}", file.report.game_mode, file.report.unmapped_classes, file.report.unmapped_race, verdict);
        match (file.report.unmapped_classes.is_empty() && file.report.unmapped_race.is_none(), verdict) {
            (true, Ok(())) => computed += 1,
            (true, Err(reasons)) => wrong.push(format!("{name}: {reasons:?}")),
            (false, _) => refused_by_class.push(name),
        }
    }
    println!("pcg_import_fixtures: {computed} computed; {} name a class or race Codex does not hold: {refused_by_class:?}", refused_by_class.len());
    assert!(wrong.is_empty(), "files of held classes must compute:\n{}", wrong.join("\n"));
    assert!(computed >= 13, "at least the 13 repo fixtures; got {computed}");
}

/// Every SPELLNAME line is a kept spell or a custom spell, and some real ones are kept: a list the
/// engine takes in full must not all fall to custom.
#[test]
fn pcg_import_fixtures_a_spell_is_kept_or_custom_and_most_are_kept() {
    let (mut kept, mut custom) = (0usize, 0usize);
    for path in fixtures().into_iter().filter(|path| !is_older_than_the_format(path) && !is_a_starfinder_companion(path)) {
        let file = converted(&path);
        for line in file.report.lines.iter().filter(|line| line.key == "SPELLNAME") {
            match line.outcome {
                Outcome::Mapped => {
                    kept += 1;
                    assert!(file.character_input.chosen.spells_selected.iter().any(|spell| spell.spell_id == line.from), "{}: {}", path.display(), line.from);
                }
                Outcome::Custom => custom += 1,
                other => panic!("{}: a spell line came out {other:?}", path.display()),
            }
        }
    }
    println!("pcg_import_fixtures: SPELLNAME lines, {kept} kept, {custom} custom");
    assert!(kept > 0, "no spell survived, so the proof above would be empty");
}

/// `pf_Paladin.pcg`, a whole level 6 character, field by field against the file's own lines.
/// `DEITY:None` is PCGen's word for no deity. The bio's Deity moves a Cleric's weapon row, which says
/// "no deity the rules hold is named none" of a name and "no deity is recorded" of nothing.
#[test]
fn pcg_import_fixtures_deity_none_is_no_deity() {
    assert_eq!(oracle_fixture("3e_SWizSam.pcg").bio.deity, "");
}

#[test]
fn pcg_import_fixtures_paladin_reads_what_the_file_says() {
    let file = oracle_fixture("pf_Paladin.pcg");
    let chosen = &file.character_input.chosen;
    assert_eq!(file.display_label, "Florian Syrkov");
    assert_eq!(chosen.race_id, "race:human");
    assert_eq!((chosen.class_levels[0].class_id.as_str(), chosen.class_levels[0].level), ("class:paladin", 6));
    // STAT:STR|SCORE:16 + ABILITY KEY:+2 Strength; DEX has neither. A Human's +2 is the choice, which
    // the engine adds (`apply_human_ability_bonus`), so the saved score is before it, as Create saves it.
    assert_eq!(chosen.ability_scores.strength, 16);
    assert_eq!(chosen.ability_scores.dexterity, 12);
    assert_eq!(chosen.ability_scores.charisma, 14);
    assert!(chosen.selected_choices.iter().any(|c| c.choice_set_id == "choice:human_ability_bonus" && c.selection_id == "ability:strength"));

    for feat in ["Reward of Grace", "Power Attack", "Weapon Focus", "Skill Focus"] {
        assert!(chosen.selected_feats.iter().any(|held| held == feat), "{feat}: {:?}", chosen.selected_feats);
    }
    assert!(chosen.selected_choices.iter().any(|c| c.choice_set_id == "choice:weapon_focus_target" && c.selection_id == "weapon:Flail (Heavy)"));
    assert!(chosen.selected_choices.iter().any(|c| c.choice_set_id == "choice:skill_focus_target" && c.selection_id == "skill:Diplomacy"));

    let ranks = |id: &str| chosen.skill_allocations.iter().find(|skill| skill.skill_id == id).map(|skill| skill.ranks);
    // CLASSBOUGHT RANKS:2.0, and the favored class bonus's four ranks (`APPLIEDTO:Diplomacy` x4).
    assert_eq!(ranks("skill:diplomacy"), Some(6));
    assert_eq!(ranks("skill:knowledge_religion"), Some(1));
    assert_eq!(ranks("skill:acrobatics"), None, "a SKILL line with no CLASSBOUGHT buys nothing");

    let rows = |id: &str| chosen.equipment_selections.iter().filter(|row| row.item_id == id).collect::<Vec<_>>();
    let plate = rows("Full Plate");
    assert_eq!(plate.len(), 1);
    assert_eq!(plate[0].active_state, "EquippedActive", "EQUIPSET:Armor");
    assert_eq!(plate[0].applied_modifiers, ["Special Ability ~ +1 ~ Armor"]);
    let flail = rows("Flail (Heavy)");
    assert_eq!(flail[0].active_state, "EquippedActive", "EQUIPSET:Both Hands");
    assert_eq!(flail[0].applied_modifiers, ["Special Ability ~ +1 ~ Weapon"]);
    assert_eq!(rows("Dagger")[0].active_state, "SelectedInactive", "EQUIPSET:Carried");
    assert_eq!(rows("Bedroll")[0].active_state, "Absent", "inside the saddlebags on the Not Carried horse");
    // QUANTITY:5.0 in two places: 3 Carried, 2 on the horse, so two stacks, one row each (SD-42 §5).
    let javelins: Vec<&str> = rows("Javelin").iter().map(|row| row.active_state.as_str()).collect();
    assert_eq!(javelins, ["SelectedInactive", "Absent"]);
    let pieces: Vec<Option<u32>> = ["Javelin|0|0", "Javelin|0|1"].iter().map(|key| file.equipment_sets.copies.get(*key).and_then(|facts| facts.quantity)).collect();
    assert_eq!(pieces, [Some(3), Some(2)]);

    // Ultimate Combat's Compel Hostility is on the engine's paladin list (its `uc_spells.lst` row
    // names Paladin at 1st level), so it is a held spell, not a custom one.
    assert!(!file.custom.spells.iter().any(|record| record.name == "Compel Hostility"), "{:?}", file.custom.spells);
    assert!(file.report.lines.iter().any(|line| line.key == "SPELLNAME" && line.from == "Compel Hostility" && line.outcome == Outcome::Mapped));

    assert_eq!(file.money.total_copper, 48_800, "MONEY:488");
    assert_eq!(file.bio.alignment, "Lawful Good");
    assert_eq!(file.bio.deity, "Abadar");
    assert_eq!(file.bio.player_name, "James");
    assert_eq!(file.bio.sex, "Male");
    assert_eq!(file.bio.languages, ["Varisian", "Common"]);
    assert!(file.bio.biography.starts_with("The Syrkov family"), "{}", file.bio.biography);
    assert!(!file.custom.feats.iter().any(|record| record.name == "Languages" || record.name == "Biography"), "{:?}", file.custom.feats);

    // In no line of the file, and each one says so.
    let added: Vec<&str> = file.report.lines.iter().filter(|line| line.outcome == Outcome::Added).map(|line| line.to.as_str()).collect();
    assert!(!added.iter().any(|to| to.contains("item:longsword")), "no gear is required: {added:?}");
    assert!(!added.iter().any(|to| to.contains("weapon_focus") && to.contains("selectedFeats")), "the file holds Weapon Focus: {added:?}");
    assert_eq!(engine_verdict(&character_input(&file)), Ok(()));
}

/// SD-42 E4.17 (c), (h): `pf_Cleric.pcg`'s own hit points per level (`CLASSABILITIESLEVEL`
/// `HITPOINTS:8` x3) are the character's `hit_points.json`; its favored class bonus (one hit point,
/// a rank each in Knowledge (Religion) and (Planes)) is the ranks and the two grants that pay for
/// them; and it holds no Weapon Focus, so none is added. PCGen's own total is 25: 24 + the bonus point.
#[test]
fn pcg_import_fixtures_cleric_hit_points_and_favored_class_bonus() {
    let file = oracle_fixture("pf_Cleric.pcg");
    let levels: Vec<(&str, u8)> =
        file.hit_points.as_ref().expect("the file states every level's hit points").levels.iter().map(|level| (level.class_id.as_str(), level.value)).collect();
    assert_eq!(levels, [("class:cleric", 8), ("class:cleric", 8), ("class:cleric", 8)]);
    let grants: Vec<(&str, i32)> = file.custom.grants.iter().map(|grant| (grant.target.as_str(), grant.value)).collect();
    assert_eq!(grants, [("hit_points", 1), ("skill_points", 2)]);
    let chosen = &file.character_input.chosen;
    let ranks = |id: &str| chosen.skill_allocations.iter().find(|skill| skill.skill_id == id).map(|skill| skill.ranks);
    assert_eq!((ranks("skill:knowledge_religion"), ranks("skill:knowledge_planes")), (Some(1), Some(1)));
    assert!(!file.custom.feats.iter().any(|record| record.name.contains("Bonus Hit Point") || record.name.contains("Bonus Skill Point")), "{:?}", file.custom.feats);
    assert!(!chosen.selected_feats.iter().any(|feat| feat.contains("weapon_focus") || feat == "Weapon Focus"), "{:?}", chosen.selected_feats);
    assert_eq!(engine_verdict(&character_input(&file)), Ok(()), "a character without Weapon Focus computes");
}

/// `pf_Cleric.pcg`'s two `DOMAIN` lines (Glory, Sun; `SOURCE:[TYPE:PCClass|NAME:Cleric|…]`): Glory,
/// whose powers the engine computes, is the cleric's domain pick in place of the default one. The
/// class's one domain choice refuses Sun (`class_feature.cleric.domain_powers.unsupported`), so Sun is
/// the Class Features sub-tab's `domain` pool pick (the cleric's second domain), the DOMAIN line is
/// mapped to it, and the character still computes.
/// **Does not cover:** a second domain the `domain` pool does not offer (it stays a custom feat, with a
/// Notes line and a warning).
#[test]
fn pcg_import_fixtures_a_clerics_domain_lines_are_its_domain_picks() {
    let file = oracle_fixture("pf_Cleric.pcg");
    let domains: Vec<&str> = file.character_input.chosen.selected_choices.iter().filter(|c| c.choice_set_id == "choice:cleric_domain").map(|c| c.selection_id.as_str()).collect();
    assert_eq!(domains, ["domain:glory"]);
    let picks: Vec<(&str, &str)> = file.character_input.chosen.ability_selections.iter().map(|pick| (pick.pool.as_str(), pick.record_key.as_str())).collect();
    assert!(picks.contains(&("domain", "core_rulebook:domain:sun")), "{picks:?}");
    assert!(!file.custom.feats.iter().any(|record| ["Glory", "Sun"].contains(&record.name.as_str())), "{:?}", file.custom.feats);
    assert!(!file.report.warnings.iter().any(|warning| warning.starts_with("Sun:")), "{:?}", file.report.warnings);
    assert!(file.report.lines.iter().any(|line| line.to == "abilitySelections domain core_rulebook:domain:sun"), "the DOMAIN line is mapped to the pick");
    assert_eq!(engine_verdict(&character_input(&file)), Ok(()));
}

/// A domain the package cannot link for the class stays a custom feat with a Notes line, and the
/// class keeps its default pick.
#[test]
fn pcg_import_fixtures_a_domain_with_no_record_stays_a_custom_feat() {
    let text = "PCGVERSION:2.0\nCHARACTERNAME:Test\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Cleric|LEVEL:1\n\
DOMAIN:Zzinvented|SOURCE:[TYPE:PCClass|NAME:Cleric|LEVEL:1]\n";
    let file = convert(text, "inline.pcg", catalog()).unwrap();
    let domains: Vec<&str> = file.character_input.chosen.selected_choices.iter().filter(|c| c.choice_set_id == "choice:cleric_domain").map(|c| c.selection_id.as_str()).collect();
    assert_eq!(domains, ["domain:good"]);
    assert!(file.custom.feats.iter().any(|record| record.name == "Zzinvented"), "{:?}", file.custom.feats);
    assert!(file.bio.notes.contains("- Zzinvented (DOMAIN)"), "{}", file.bio.notes);
}

/// A larger bonus is several grants of at most 12 (`custom.json`'s limit), and a file that does not
/// state every level's hit points keeps the sheet's default rule.
#[test]
fn pcg_import_fixtures_favored_class_bonus_splits_into_grants_of_twelve() {
    let mut text = String::from("PCGVERSION:2.0\nCHARACTERNAME:Test\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Fighter|LEVEL:14\n");
    text.push_str(&format!("ABILITY:Favored Class Bonus|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Favored Class Bonus ~ Hit Point|APPLIEDTO:{}|TYPE:FavoredClassBonus\n", ",".repeat(13)));
    text.push_str("CLASSABILITIESLEVEL:Fighter=1|HITPOINTS:10\n");
    let file = convert(&text, "inline.pcg", catalog()).unwrap();
    let grants: Vec<(&str, i32)> = file.custom.grants.iter().map(|grant| (grant.target.as_str(), grant.value)).collect();
    assert_eq!(grants, [("hit_points", 12), ("hit_points", 2)]);
    assert_eq!(file.hit_points, None, "one level of fourteen stated");
}

/// A race's adjustment lands on the saved score, and these are PCGen's own totals: run through the
/// real engine (`scripts/pcgen-run-character.sh`, `STAT.n`), `pf_Rogue.pcg` prints Str 12, Dex 22,
/// Int 15, Cha 14, where Dex and Int each carry a worn +2 item the sheet adds for itself, and
/// `pf_Cleric.pcg` prints Cha 17: the saved 15, plus the Human's +2 the file sends to Charisma, which
/// is the `choice:human_ability_bonus` the engine adds (`apply_human_ability_bonus`), as Create saves it.
#[test]
fn pcg_import_fixtures_a_race_adjustment_lands_on_the_score() {
    let file = oracle_fixture("pf_Rogue.pcg");
    let scores = &file.character_input.chosen.ability_scores;
    assert_eq!(file.character_input.chosen.race_id, "race:halfling");
    assert_eq!((scores.strength, scores.dexterity, scores.intelligence, scores.charisma), (12, 20, 13, 14));
    let cleric = oracle_fixture("pf_Cleric.pcg");
    assert_eq!(cleric.character_input.chosen.ability_scores.charisma, 15);
    assert!(cleric.character_input.chosen.selected_choices.iter().any(|c| c.choice_set_id == "choice:human_ability_bonus" && c.selection_id == "ability:charisma"));
}

#[test]
fn pcg_import_fixtures_an_item_codex_does_not_hold_is_custom_with_its_place() {
    let dir = repo_root().join("scripts/oracle_harness/eqm-fixtures");
    let file = converted(&dir.join("custom_eqm_combo.pcg"));
    let leather = file.custom.equipment.iter().find(|record| record.name == "CUSTOMEQM ~ Leather Dragonhide").expect("custom item");
    // A Create item (`decisions.md §7`): weighed and priced from the line, held where the set puts it.
    assert_eq!((leather.weight_lbs, leather.price_gp, leather.container_capacity_lbs), (Some(0.0), Some(0.0), None), "{leather:?}");
    let copy = codex::saved_character::equipment_sets::CopyKey { item_id: format!("custom:{}", leather.id), bonus: 0, ordinal: 0 };
    assert_eq!(codex::saved_character::equipment_sets::location_of(file.equipment_sets.active_set(), &copy), codex::saved_character::equipment_sets::Location::Equipped);
    assert!(file.report.lines.iter().any(|line| line.outcome == Outcome::Custom && line.to == "CUSTOMEQM ~ Leather Dragonhide"));
}

#[test]
fn pcg_import_fixtures_an_unknown_key_is_a_custom_record_and_a_report_line() {
    let text = "PCGVERSION:2.0\nCHARACTERNAME:Test\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Fighter|LEVEL:1\nSOMENEWKEY:some value\n";
    let file = convert(text, "inline.pcg", catalog()).unwrap();
    assert_eq!(file.report.unknown_keys, ["SOMENEWKEY"]);
    let record = file.custom.feats.iter().find(|record| record.name == "some value").expect("custom record");
    assert!(record.stats.iter().any(|stat| stat.label == "PCGen key" && stat.value == "SOMENEWKEY"));
    assert!(file.report.lines.iter().any(|line| line.key == "SOMENEWKEY" && line.outcome == Outcome::Custom));
}

#[test]
fn pcg_import_fixtures_a_file_that_is_no_character_is_refused_by_name() {
    let err = convert("hello\nworld\n", "notes.txt", catalog()).unwrap_err();
    assert!(err.contains("notes.txt is not a PCGen 6 character"), "{err}");
}

/// `decisions.md §8`: a Starfinder file reads Starfinder records, and the Starfinder engine computes it.
#[test]
fn pcg_import_fixtures_a_starfinder_soldier_computes() {
    let file = oracle_fixture("sf_soldier.pcg");
    assert_eq!(file.report.game_mode, "Starfinder");
    assert_eq!(file.game_system, "starfinder-1e");
    assert!(file.report.unmapped_classes.is_empty(), "{:?}", file.report.unmapped_classes);
    assert!(!file.custom.feats.iter().any(|record| record.name == "Soldier"));
    assert_eq!(file.character_input.chosen.class_levels[0].class_id, "core:class:soldier");
    sf_verdict(&file).expect("the Starfinder engine computes the imported soldier");
}

/// The mapping table doc prints every row of the tables it documents, word for word: [`MAPPING`] and
/// [`CUSTOM_PROPERTIES`] (SD-42 `decisions.md §6`), so a row the code changes cannot go stale in the doc.
#[test]
fn pcg_import_fixtures_the_mapping_doc_lists_every_key() {
    let doc = std::fs::read_to_string(repo_root().join("docs/architecture/pcg-import.md")).expect("the mapping table doc");
    let missing: Vec<&str> = MAPPING.iter().map(|(key, _)| *key).filter(|key| !doc.contains(&format!("`{key}`"))).collect();
    assert!(missing.is_empty(), "docs/architecture/pcg-import.md does not list: {missing:?}");
    assert!(MAPPING.iter().any(|(_, rule)| matches!(rule, KeyRule::Setting)));
    let mut keys = String::from("| `.pcg` key | Outcome | Goes to |\n|---|---|---|\n");
    for (key, rule) in MAPPING {
        let (outcome, goes_to) = match rule {
            KeyRule::Field(what) => ("mapped", *what),
            KeyRule::Record(what) => ("custom", *what),
            KeyRule::Derived(what) => ("derived", *what),
            KeyRule::Setting => ("setting", "PCGen's own setup; reported only"),
        };
        keys.push_str(&format!("| `{key}` | {outcome} | {goes_to} |\n"));
    }
    let mut properties = String::from("| `EQUIPNAME` property | Goes to |\n|---|---|\n");
    for (property, goes_to) in CUSTOM_PROPERTIES {
        // A `|` inside a cell is Markdown's `\|`.
        properties.push_str(&format!("| `{}` | {} |\n", property.replace('|', "\\|"), goes_to.replace('|', "\\|")));
    }
    for (name, table) in [("MAPPING", keys), ("CUSTOM_PROPERTIES", properties)] {
        assert!(doc.contains(&table), "docs/architecture/pcg-import.md does not print {name} as the code holds it; print:\n{table}");
    }
}

/// The file's rank is the row the engine reads, on all three, with nothing held back. A file with no
/// row in one writes none: the engine reads it untrained, and the character still computes.
#[test]
fn pcg_import_fixtures_a_files_rank_in_climb_intimidate_swim_is_the_row_the_engine_reads() {
    let file = oracle_fixture("35e_L10(fighter-human).pcg");
    let rank_of = |skill: &str| file.character_input.chosen.skill_allocations.iter().find(|row| row.skill_id == skill).map(|row| row.ranks);
    assert_eq!(rank_of("skill:climb"), Some(13));
    assert!(!file.custom.feats.iter().any(|record| record.name == "Skill ranks from PCGen"), "{:?}", file.custom.feats);
    assert!(!file.report.warnings.iter().any(|warning| warning.contains("the file buys")), "{:?}", file.report.warnings);
    assert!(!file.report.lines.iter().any(|line| line.outcome == Outcome::Added && line.to.contains("skillAllocations")), "no rank is added");

    let input = character_input(&file);
    engine_verdict(&input).expect("the file's own ranks compute");
    let total = |input: &CharacterInput| {
        let receipt = build_pilot_headless_receipt(input);
        compute_selected_skill_modifiers_from_corpus(&receipt.computation, input, app_corpus()).expect("computes").climb
    };
    let mut at_eleven = input.clone();
    at_eleven.chosen.skill_allocations.iter_mut().find(|row| row.skill_id == "skill:climb").unwrap().ranks = 11;
    assert_eq!(total(&input) - total(&at_eleven), 2, "the total follows the rank");

    let mut no_rank = input.clone();
    no_rank.chosen.skill_allocations.retain(|row| row.skill_id != "skill:climb");
    engine_verdict(&no_rank).expect("no rank reads untrained, it does not refuse");
}

/// The test set's own builds (`tests/fixtures/pcg_characters/<build>/<build>.pcg`).
fn test_set_build(name: &str) -> ImportFile {
    converted(&repo_root().join("tests/fixtures/pcg_characters").join(name).join(format!("{name}.pcg")))
}

fn test_set_builds() -> Vec<String> {
    let dir = repo_root().join("tests/fixtures/pcg_characters");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("the test set")
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| dir.join(name).join(format!("{name}.pcg")).is_file())
        .collect();
    names.sort();
    names
}

const ONE_FIGHTER: &str = "PCGVERSION:2.0\nCHARACTERNAME:Test\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Fighter|LEVEL:1\n";

/// PCGen's `EQUIPSET` names a piece by the item's output name (`Headband of Mental Prowess +6 (Wis,
/// Cha)`), its `EQUIPNAME` line by the key (`... (WIS/CHA) +6`). Both are names of one record, so the
/// entry places the line, and the piece is worn, not Not Carried.
#[test]
fn pcg_import_fixtures_an_equipset_entry_naming_the_items_output_name_places_it() {
    let text = format!(
        "{ONE_FIGHTER}CALCEQUIPSET:0.1\nEQUIPSET:Default Set|ID:0.1\nEQUIPSET:Headband|ID:0.1.10|VALUE:Headband of Mental Prowess +6 (Wis, Cha)|QUANTITY:1.0\nEQUIPNAME:Headband of Mental Prowess (WIS/CHA) +6|OUTPUTORDER:1|QUANTITY:1.0\n"
    );
    let file = convert(&text, "inline.pcg", catalog()).unwrap();
    assert!(!file.report.warnings.iter().any(|warning| warning.contains("names no line")), "{:?}", file.report.warnings);
    let rows: Vec<_> = file.character_input.chosen.equipment_selections.iter().filter(|row| row.item_id.contains("Headband")).collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].active_state, "EquippedActive", "EQUIPSET:Headband");
}

/// Every entry of every test-set build's worn set places a line: none is read as Not Carried
/// because its name is the item's other name.
#[test]
fn pcg_import_fixtures_every_test_set_equipset_entry_places_a_line() {
    let unplaced: Vec<String> = test_set_builds()
        .iter()
        .flat_map(|name| {
            test_set_build(name).report.warnings.into_iter().filter(|warning| warning.contains("names no line")).map(move |warning| format!("{name}: {warning}"))
        })
        .collect();
    assert!(unplaced.is_empty(), "{unplaced:#?}");
}

/// PCGen saves an unchained class as its core class plus a `<Class> ~ Unchained Class` ability
/// line; Codex holds the unchained class as its own record, so the class, its hit points and the
/// line all name it, and no custom feat is left for the line.
#[test]
fn pcg_import_fixtures_an_unchained_class_line_maps_the_class_to_its_unchained_record() {
    let text = "PCGVERSION:2.0\nCHARACTERNAME:Test\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Monk|LEVEL:2\nCLASSABILITIESLEVEL:Monk=1|HITPOINTS:10\nCLASSABILITIESLEVEL:Monk=2|HITPOINTS:6\nABILITY:Class|TYPE:NORMAL|CATEGORY:Class|KEY:Monk ~ Unchained Class\n";
    let file = convert(text, "inline.pcg", catalog()).unwrap();
    let chosen = &file.character_input.chosen;
    assert_eq!(chosen.class_levels.iter().map(|class| (class.class_id.as_str(), class.level)).collect::<Vec<_>>(), [("class:unchained_monk", 2)]);
    assert!(!file.custom.feats.iter().any(|record| record.name.contains("Unchained")), "{:?}", file.custom.feats);
    let hit_points = file.hit_points.as_ref().expect("the file's hit points cover every level");
    assert!(hit_points.levels.iter().all(|level| level.class_id == "class:unchained_monk"), "{hit_points:?}");
    assert!(file.report.lines.iter().any(|line| line.key == "ABILITY" && line.to.contains("class:unchained_monk")), "the line is reported as mapped");
}

/// The four unchained builds of the test set import as their unchained class and compute.
#[test]
fn pcg_import_fixtures_the_unchained_builds_compute_as_their_unchained_class() {
    for name in ["unchained_barbarian", "unchained_monk", "unchained_rogue", "unchained_summoner"] {
        let file = test_set_build(name);
        assert_eq!(file.character_input.chosen.class_levels[0].class_id, format!("class:{name}"), "{name}");
        engine_verdict(&character_input(&file)).unwrap_or_else(|unmet| panic!("{name}: {unmet:?}"));
    }
}

/// A trait line is a selected trait when the engine holds the trait (D-39): `pf_Paladin`'s campaign
/// trait gives +2 initiative, and Rich Parents is a trait the Traits sub-tab offers (a converted
/// `trait` record). `pf_Rogue`'s campaign trait Brigand is held by the engine's trait table (its
/// four situational skill bonuses), so it is a selected trait too, not a custom feat.
#[test]
fn pcg_import_fixtures_a_trait_the_engine_holds_is_a_selected_trait() {
    let file = oracle_fixture("pf_Paladin.pcg");
    assert_eq!(file.character_input.chosen.selected_traits, ["trait:trait_rich_parents", "trait:trait_chance_savior"]);
    assert!(!file.custom.feats.iter().any(|record| record.name == "Chance Savior" || record.name == "Rich Parents ~ Trait"), "{:?}", file.custom.feats);
    let rogue = oracle_fixture("pf_Rogue.pcg");
    let mut rogue_traits = rogue.character_input.chosen.selected_traits.clone();
    rogue_traits.sort();
    assert_eq!(rogue_traits, ["trait:trait_brigand", "trait:trait_natural_born_leader"]);
    // The file's `KIT:Brigand` line (the trait's starting kit) stays its own custom record.
    let ability_line = |record: &&CustomRecord| record.stats.iter().any(|stat| stat.label == "PCGen key" && stat.value == "ABILITY");
    assert!(!rogue.custom.feats.iter().filter(ability_line).any(|record| record.name == "Brigand"), "{:?}", rogue.custom.feats);
    let input = character_input(&file);
    let initiative = |input: &CharacterInput| {
        build_pilot_headless_receipt(input).computation.explanations.into_iter().find(|row| row.id == "initiative.total").map(|row| row.value)
    };
    let mut without = input.clone();
    without.chosen.selected_traits.clear();
    assert_eq!(initiative(&input).zip(initiative(&without)).map(|(with, without)| with - without), Some(2));
}


/// A `CATEGORY:Special Ability` pool pick is the class feature record the character's pools offer, saved
/// as the app's Class Features pick: `pf_Rogue`'s talents and `pf_Paladin`'s mercies and divine bond
/// (the keys of an older PCGen data set: `Staggered Mercy`, `Canny Observer ~ Rogue Talent`). The
/// picks leave the custom feats, the character still computes, and the report maps the lines.
/// **Does not cover:** a pick that names a target (Guileful Polyglot's languages), a favored class bonus
/// (`pcg_import_fixtures_a_race_alternate_favored_class_bonus_is_its_record`).
#[test]
fn pcg_import_fixtures_a_class_feature_pool_pick_is_the_engines_record() {
    for (sample, expected) in [
        (
            "pf_Rogue.pcg",
            &[
                "core_rulebook:class_feature:rogue_talent_crippling_strike",
                "core_rulebook:class_feature:rogue_talent_improved_evasion",
                "advanced_players_guide:class_feature:rogue_talent_canny_observer",
                "core_rulebook:class_feature:rogue_talent_trap_spotter",
            ][..],
        ),
        ("pf_Paladin.pcg", &["core_rulebook:class_feature:divine_bond_celestial_spirit", "core_rulebook:class_feature:mercy_staggered", "core_rulebook:class_feature:mercy_sickened"][..]),
    ] {
        let file = oracle_fixture(sample);
        let held: Vec<&str> = file.character_input.chosen.ability_selections.iter().map(|pick| pick.record_key.as_str()).collect();
        for record in expected {
            assert!(held.contains(record), "{sample}: {record} in {held:?}");
            let label = record.rsplit('_').next().unwrap_or(record);
            assert!(!file.custom.feats.iter().any(|feat| feat.name.to_lowercase().contains(label) && !feat.name.contains('(')), "{sample}: {label} left the custom feats: {:?}", file.custom.feats);
        }
        // A race alternate favored class bonus is the Favored Class sub-tab's pick (`…_race_alternate_favored_class_bonus_is_its_record`).
        assert!(file.character_input.chosen.ability_selections.iter().all(|pick| ["class_features", "favored_class"].contains(&pick.subtab.as_str())), "{sample}");
        assert!(file.report.lines.iter().filter(|line| line.to.starts_with("abilitySelections ")).count() >= expected.len(), "{sample}: each pick is a mapped line");
        let ids: Vec<&str> = file.custom.feats.iter().map(|feat| feat.id.as_str()).collect();
        assert!(ids.iter().enumerate().all(|(at, id)| *id == format!("pcg-feat-{}", at + 1)), "{sample}: custom feats numbered in order: {ids:?}");
        engine_verdict(&character_input(&file)).unwrap_or_else(|unmet| panic!("{sample}: {unmet:?}"));
    }
}

/// A row the file does not hold is added only while the engine refuses the character without it:
/// an Alchemist whose file records its own extracts is given no default extract.
#[test]
fn pcg_import_fixtures_a_default_row_is_added_only_while_the_engine_needs_it() {
    let text = "PCGVERSION:2.0\nCHARACTERNAME:Test\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Alchemist|LEVEL:1\n\
        SPELLNAME:Shield|TIMES:1|CLASS:Alchemist|BOOK:Known Spells|SPELLLEVEL:1|SOURCE:[TYPE:CLASS|NAME:Alchemist]\n\
        SPELLNAME:Shield|TIMES:1|CLASS:Alchemist|BOOK:Prepared Spells|SPELLLEVEL:1|SOURCE:[TYPE:CLASS|NAME:Alchemist]\n";
    let file = convert(text, "inline.pcg", catalog()).unwrap();
    let spells: Vec<(&str, &str)> =
        file.character_input.chosen.spells_selected.iter().map(|spell| (spell.spell_id.as_str(), spell.acquisition_mode.as_str())).collect();
    assert_eq!(spells, [("Shield", "Known"), ("Shield", "Prepared")], "the file's own extracts, and no default one");
    assert!(!file.report.lines.iter().any(|line| line.outcome == Outcome::Added && line.to.contains("Cure Light Wounds")), "no report line for a row not added");
    engine_verdict(&character_input(&file)).expect("the file's own extracts compute");

    // The same class with no extract in its file computes with an empty formula book: no default
    // extract and no default Discovery is added, as the engine refuses neither blank.
    let bare = convert("PCGVERSION:2.0\nCHARACTERNAME:Test\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Alchemist|LEVEL:2\n", "inline.pcg", catalog()).unwrap();
    engine_verdict(&character_input(&bare)).expect("computes with blank extract lines");
    assert!(bare.character_input.chosen.spells_selected.is_empty(), "{:?}", bare.character_input.chosen.spells_selected);
    assert!(!bare.report.lines.iter().any(|line| line.outcome == Outcome::Added && (line.to.contains("Cure Light Wounds") || line.to.contains("discovery"))), "{:?}", bare.report.lines);
}

/// PCGen writes a special material as an eqmod and no `WT` (`Material ~ Mithril ~ Armor / Light`):
/// the material that divides the item's weight is a modifier the engine reads, so mithral and
/// darkwood weigh half, as PCGen weighs them.
#[test]
fn pcg_import_fixtures_a_material_that_lightens_an_item_is_a_modifier_the_engine_weighs() {
    use codex::rules_core::encumbrance::modifier_weight_divisor;
    let text = format!(
        "{ONE_FIGHTER}EQUIPNAME:+1 mithral chain shirt|CUSTOMIZATION:[BASEITEM:Chain Shirt|DATA:NAME=+1 mithral chain shirt$EQMOD=Material ~ Mithril ~ Armor / Light.Special Ability ~ +1 ~ Armor]|OUTPUTORDER:0|QUANTITY:1.0\n\
         EQUIPNAME:+1 darkwood heavy wooden shield|CUSTOMIZATION:[BASEITEM:Shield (Heavy/Wooden)|DATA:NAME=+1 darkwood heavy wooden shield$EQMOD=Material ~ Darkwood.Special Ability ~ +1 ~ Shield]|OUTPUTORDER:1|QUANTITY:1.0\n\
         EQUIPNAME:Cold iron dagger|CUSTOMIZATION:[BASEITEM:Dagger|DATA:NAME=Cold iron dagger$EQMOD=Material ~ Cold Iron]|OUTPUTORDER:2|QUANTITY:1.0\n"
    );
    let file = convert(&text, "inline.pcg", catalog()).unwrap();
    let row = |item: &str| file.character_input.chosen.equipment_selections.iter().find(|row| row.item_id == item).unwrap_or_else(|| panic!("{item}"));
    let divisor = |item: &str| modifier_weight_divisor(&row(item).applied_modifiers, super::map::equipment_corpus());
    assert_eq!([divisor("Chain Shirt"), divisor("Shield (Heavy/Wooden)"), divisor("Dagger")], [2.0, 2.0, 1.0]);
    assert_eq!(row("Chain Shirt").applied_modifiers, ["Special Ability ~ +1 ~ Armor", "Material ~ Mithril ~ Armor / Light"], "the +N stays first");
    assert!(row("Dagger").applied_modifiers.is_empty(), "a material that does not lighten stays a Buy Custom part only");
    assert_eq!(row("Chain Shirt").eqmods, ["Material ~ Mithril ~ Armor / Light"], "the Buy Custom part is kept");
}

/// PCGen writes a resized magic item's own `EQMOD` list again in its customisation: the record
/// already folds its own +3, so the line does not add that +3 again, and keeps none of the
/// record's parts as text. A plain base keeps the +1 the line adds.
#[test]
fn pcg_import_fixtures_an_items_own_eqmods_are_not_attached_a_second_time() {
    let text = format!(
        "{ONE_FIGHTER}EQUIPNAME:Celestial Armor (Small)|OUTPUTORDER:0|COST:22400.0|WT:10.0|QUANTITY:1.0|NOTE:|CUSTOMIZATION:[BASEITEM:Celestial Armor|DATA:NAME=Celestial Armor (Small)$KEY=AUTOSIZESCelestial Armor$SIZE=S$EQMOD=Material ~ Steel.Special Ability ~ +3 ~ Armor.Special Ability ~ Enhancement Cost&pipe;13100]\n\
         EQUIPNAME:+1 mithral chain shirt|CUSTOMIZATION:[BASEITEM:Chain Shirt|DATA:NAME=+1 mithral chain shirt$EQMOD=Material ~ Mithril ~ Armor / Light.Special Ability ~ +1 ~ Armor]|OUTPUTORDER:1|QUANTITY:1.0\n"
    );
    let file = convert(&text, "inline.pcg", catalog()).unwrap();
    let row = |item: &str| file.character_input.chosen.equipment_selections.iter().find(|row| row.item_id == item).unwrap_or_else(|| panic!("{item}"));
    assert!(row("Celestial Armor").applied_modifiers.is_empty(), "{:?}", row("Celestial Armor").applied_modifiers);
    assert!(!file.bio.notes.contains("Enhancement Cost"), "{}", file.bio.notes);
    assert!(!file.report.warnings.iter().any(|warning| warning.contains("Celestial Armor")), "{:?}", file.report.warnings);
    assert_eq!(row("Chain Shirt").applied_modifiers, ["Special Ability ~ +1 ~ Armor", "Material ~ Mithril ~ Armor / Light"]);
}

/// A Starfinder pick goes under the class's own core slot when a core rule offers it: a mechanic
/// trick is the Mechanic Trick class feature's pick, not the pick of another book's trick that also
/// offers tricks (Technological Innovator), which the character does not hold.
#[test]
fn pcg_import_fixtures_a_starfinder_pick_goes_under_the_core_rule_that_offers_it() {
    let package = catalog().for_game_mode("Starfinder").expect("the Starfinder catalog").starfinder_package().expect("its package");
    let pick = super::map::starfinder_pick(package, &["mechanic_trick_overclocking".to_owned()], &[]).expect("a rule offers the trick");
    assert_eq!(pick.selection_id, "core:ability:mechanic_trick_overclocking");
    assert_eq!(pick.choice_set_id, "core:ability:mechanic_class_feature_mechanic_trick");
}

/// A pick whose first slot is full goes under the next rule that offers it: the mechanic's second
/// AI (Exocortex, after Drone) is the pick of Control Net's "Add Another AI", not a second pick of
/// the one-pick AI slot, and the character still computes.
///
/// Does not cover: what the exocortex grants at its level. With a second AI the level comes from the
/// file's "Mechanic AI Level Divestment" lines, and the converted package holds no record for them.
#[test]
fn pcg_import_fixtures_a_second_pick_of_a_full_slot_goes_under_the_next_slot_that_offers_it() {
    let file = oracle_fixture("sf_mechanic.pcg");
    let picks: Vec<(&str, &str)> =
        file.character_input.chosen.selected_choices.iter().map(|choice| (choice.choice_set_id.as_str(), choice.selection_id.as_str())).collect();
    let ai_slot = "core:ability:mechanic_class_feature_artificial_intelligence";
    assert!(picks.contains(&(ai_slot, "core:ability:mechanic_artificial_intelligence_drone")), "{picks:?}");
    assert_eq!(picks.iter().filter(|(slot, _)| *slot == ai_slot).count(), 1, "the AI slot offers one pick: {picks:?}");
    assert!(
        picks.contains(&("core:pool_option:mechanic_control_net_selection_add_another_ai", "core:ability:mechanic_artificial_intelligence_exocortex")),
        "{picks:?}"
    );
    assert_eq!(sf_verdict(&file), Ok(()));
}

/// With a second AI, a mechanic's AI levels come from the file's "Mechanic AI Level Divestment"
/// lines, each a repeatable pick whose `APPLIEDTO` lists one entry per time it was taken: the
/// oracle's level-20 mechanic took `+1` and `+4` twice each for the drone and for the exocortex
/// (`sf_mechanic.pcg:155-158`), so each AI is level 10 (2 x 1 + 2 x 4). The party run of the oracle
/// prints the same drone level (`tests/fixtures/starfinder/oracle-builds/sf_mechanic_drone.oracle.txt`:
/// `master.var.drone_companion_lvl=10`).
#[test]
fn pcg_import_fixtures_a_divested_mechanic_holds_each_ai_at_the_level_its_picks_give() {
    use codex::rules_core::pilot_compute::sf_defense;
    use codex::rules_core::sheet_rule::{EvalContext, Expr, evaluate_expr};
    let file = oracle_fixture("sf_mechanic.pcg");
    let package = catalog().for_game_mode("Starfinder").expect("the Starfinder catalog").starfinder_package().expect("its package");
    let (build, _) = super::map::starfinder_build(package, &character_input_of(&file));
    let held = sf_defense::held(package, &build).expect("held");
    for label in ["Drone Companion LVL", "Exocortex Companion LVL"] {
        let var = package.vars.values().find(|v| v.label == label).unwrap_or_else(|| panic!("{label}: no variable")).var.clone();
        let level = evaluate_expr(&Expr::Var(var), &held.held, package, &held.facts, EvalContext::default()).trunc();
        assert_eq!(level, 10, "{label}");
    }
}

/// The oracle's level-20 mechanic chose ten mechanic tricks; the import holds every one of them,
/// so the Starfinder engine prints each as a class feature.
#[test]
fn pcg_import_fixtures_a_mechanics_chosen_tricks_are_held() {
    use codex::rules_core::pilot_compute::sf_defense;
    let file = oracle_fixture("sf_mechanic.pcg");
    let package = catalog().for_game_mode("Starfinder").expect("the Starfinder catalog").starfinder_package().expect("its package");
    let (build, _) = super::map::starfinder_build(package, &character_input_of(&file));
    let held = sf_defense::held(package, &build).expect("held");
    let tricks: Vec<&str> = file
        .character_input
        .chosen
        .selected_choices
        .iter()
        .map(|choice| choice.selection_id.as_str())
        .filter(|id| id.contains(":mechanic_trick_"))
        .collect();
    assert_eq!(tricks.len(), 10, "{tricks:?}");
    let missing: Vec<&&str> = tricks.iter().filter(|id| !held.held.rules.contains_key(**id) || held.held.removed.contains(**id)).collect();
    assert!(missing.is_empty(), "chosen tricks the engine does not hold: {missing:?}");
}

/// A Pack B feat that offers a skill (Skill Focus) saves the file's `APPLIEDTO` skill as the
/// feat's own pick, keyed as the choices dialog saves it (the offer's id, the skill's slug), and the
/// character still computes.
#[test]
fn pcg_import_fixtures_a_pack_b_feats_skill_target_is_the_feats_pick() {
    let file = oracle_fixture("sf_mechanic.pcg");
    let picks: Vec<(&str, &str)> =
        file.character_input.chosen.selected_choices.iter().map(|choice| (choice.choice_set_id.as_str(), choice.selection_id.as_str())).collect();
    assert!(picks.contains(&("core:feat:skill_focus", "engineering")), "{picks:?}");
    assert!(!file.report.warnings.iter().any(|warning| warning.starts_with("core:feat:skill_focus:")), "{:?}", file.report.warnings);
    assert_eq!(sf_verdict(&file), Ok(()));
}

/// One `EQUIPNAME` line that two `EQUIPSET` entries place is two copies, each at its own place: the
/// paladin's wooden stakes carried and in the horse's saddlebags; the rogue's small dagger and cold
/// iron rapier stowed on the riding dog, apart from the dagger and rapier in hand.
#[test]
fn pcg_import_fixtures_a_line_in_two_places_is_two_copies_at_their_places() {
    use codex::saved_character::equipment_sets::{CopyKey, Location, location_of};
    let places = |file: &ImportFile, item: &str| -> Vec<String> {
        let set = file.equipment_sets.active_set();
        let mut out: Vec<String> = file
            .equipment_sets
            .copies
            .keys()
            .filter_map(|key| {
                let parts: Vec<&str> = key.rsplitn(3, '|').collect();
                (parts.get(2) == Some(&item)).then(|| CopyKey { item_id: item.to_owned(), bonus: parts[1].parse().unwrap(), ordinal: parts[0].parse().unwrap() })
            })
            .map(|copy| match location_of(set, &copy) {
                Location::Inside { container } => format!("inside {}", container.item_id),
                Location::Slot { .. } | Location::Equipped => "worn".to_owned(),
                other => format!("{other:?}"),
            })
            .collect();
        out.sort();
        out
    };
    let paladin = oracle_fixture("pf_Paladin.pcg");
    assert_eq!(places(&paladin, "Stake (Wood)"), ["Carried", "inside Saddlebags"]);
    let rogue = oracle_fixture("pf_Rogue.pcg");
    assert_eq!(places(&rogue, "Dagger"), ["inside Dog (Riding)", "worn"]);
    assert_eq!(places(&rogue, "Rapier"), ["inside Dog (Riding)", "worn"]);
}

/// Two different ioun stone lines of one piece each, one a renamed custom copy, are two gear lines of
/// one piece each, both worn, even where the set's entry states 2 for the first: the entry places at
/// most the pieces its line holds (`decisions.md` D-61 of the UI-testing package).
#[test]
fn pcg_import_fixtures_two_ioun_stone_lines_are_two_worn_pieces_whatever_the_entry_count() {
    let text = "PCGVERSION:2.0\nCHARACTERNAME:Test\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Fighter|LEVEL:1\n\
EQUIPNAME:Ioun Stone (Dusty Rose Prism)|OUTPUTORDER:1|COST:5000|WT:0.0|QUANTITY:1.0|NOTE:\n\
EQUIPNAME:Zzinvented Green Stone|OUTPUTORDER:2|COST:30000|WT:0.0|QUANTITY:1.0|NOTE:|CUSTOMIZATION:[BASEITEM:Ioun Stone (Pale Green Prism)|DATA:NAME=Zzinvented Green Stone$KEY=Ioun Stone (Pale Green Prism)]\n\
CALCEQUIPSET:0.1\nEQUIPSET:Default Set|ID:0.1|USETEMPMODS:Y\n\
EQUIPSET:Equipped|ID:0.1.01|VALUE:Ioun Stone (Dusty Rose Prism)|QUANTITY:2.0|USETEMPMODS:Y\n\
EQUIPSET:Equipped|ID:0.1.02|VALUE:Zzinvented Green Stone|QUANTITY:1.0|USETEMPMODS:Y\n";
    let file = convert(text, "inline.pcg", catalog()).unwrap();
    let set = file.equipment_sets.active_set();
    let mut copies: Vec<(String, Option<u32>, String)> = file
        .equipment_sets
        .copies
        .iter()
        .map(|(key, facts)| {
            let parts: Vec<&str> = key.rsplitn(3, '|').collect();
            let copy = codex::saved_character::equipment_sets::CopyKey { item_id: parts[2].to_owned(), bonus: parts[1].parse().unwrap(), ordinal: parts[0].parse().unwrap() };
            let at = codex::saved_character::equipment_sets::location_of(set, &copy);
            (copy.item_id, facts.quantity, format!("{at:?}"))
        })
        .collect();
    copies.sort();
    assert_eq!(copies.len(), 2, "two stacks: {copies:?}");
    assert_ne!(copies[0].0, copies[1].0, "two different gear lines: {copies:?}");
    assert!(copies.iter().all(|(_, pieces, at)| *pieces == Some(1) && at == "Equipped"), "one piece each, both worn, in no slot: {copies:?}");
}

/// An ioun stone takes no body slot and has no limit (`decisions.md` D-61 of the UI-testing package):
/// every ioun record the engine holds is slotless, and the engine's slot check lets one more ioun
/// stone on beside a full set of slotted items and five stones already worn.
#[test]
fn pcg_import_fixtures_ioun_stones_take_no_slot_and_are_worn_beside_a_full_set() {
    use codex::rules_core::body_slots::{slot_conflict, slot_of, BodySlot};
    let package = codex::rules_core::corpus_loader::live_sheet_rules().expect("the sheet rules load");
    let iouns: Vec<_> = package.rules.values().filter(|rule| rule.id.as_str().contains(":equipment:") && rule.tags.iter().any(|tag| tag == "Ioun")).collect();
    assert!(iouns.len() >= 10, "the ioun stone records: {}", iouns.len());
    for rule in &iouns {
        assert_eq!(slot_of(rule).unwrap(), BodySlot::None, "{}", rule.id.as_str());
    }
    let full = [
        ("armor", BodySlot::Armor),
        ("shield", BodySlot::Shield),
        ("sword", BodySlot::WieldMain),
        ("belt", BodySlot::Belt),
        ("body", BodySlot::Body),
        ("chest", BodySlot::Chest),
        ("eyes", BodySlot::Eyes),
        ("feet", BodySlot::Feet),
        ("hands", BodySlot::Hands),
        ("head", BodySlot::Head),
        ("headband", BodySlot::Headband),
        ("neck", BodySlot::Neck),
        ("ring", BodySlot::Ring),
        ("ring", BodySlot::Ring),
        ("shoulders", BodySlot::Shoulders),
        ("wrist", BodySlot::Wrist),
    ];
    let mut worn: Vec<(&str, BodySlot)> = full.to_vec();
    worn.extend(std::iter::repeat(("ioun stone", BodySlot::None)).take(5));
    for (name, slot) in full {
        assert!(slot_conflict(&worn, slot).unwrap().is_some(), "the set is full: one more {name} is refused");
    }
    assert_eq!(slot_conflict(&worn, BodySlot::None).unwrap(), None, "one more ioun stone goes on");
}

/// A fighter's bonus-feat pick is tried as each Weapon Focus the file holds, in file order, before the
/// longsword it is given: the file's own weapon, never one it does not name, when the engine takes it.
#[test]
fn pcg_import_fixtures_a_fighters_bonus_pick_is_tried_as_the_files_weapon_focus() {
    use super::wire::ChoiceWire;
    let pick = |set: &str, selection: &str| ChoiceWire { choice_set_id: set.to_owned(), selection_id: selection.to_owned() };
    let file_choices = [pick("choice:improved_critical_target", "weapon:Glaive"), pick("choice:weapon_focus_target", "weapon:Glaive"), pick("choice:weapon_focus_target", "weapon:Waraxe (Dwarven)")];
    assert_eq!(super::map::fighter_bonus_selections(&file_choices), ["feat:weapon_focus:weapon:Glaive", "feat:weapon_focus:weapon:Waraxe (Dwarven)"]);
    assert!(super::map::fighter_bonus_selections(&[pick("choice:improved_critical_target", "weapon:Glaive")]).is_empty());
    let file = converted(&repo_root().join("tests/fixtures/pcg_characters/barbarian/barbarian.pcg"));
    let chosen = &file.character_input.chosen;
    let bonus = chosen.selected_choices.iter().find(|choice| choice.choice_set_id == "choice:fighter_bonus_feat").expect("a fighter's bonus pick");
    assert_eq!(bonus.selection_id, "feat:weapon_focus:weapon:Greataxe", "the engine takes a Weapon Focus on any weapon");
    // The pick the import kept computes no worse than the longsword would.
    let mut longsword = character_input(&file);
    for choice in longsword.chosen.selected_choices.iter_mut().filter(|choice| choice.choice_set_id == "choice:fighter_bonus_feat") {
        choice.selection_id = "feat:weapon_focus:weapon:longsword".to_owned();
    }
    assert!(super::map::blocking_reasons(&character_input(&file)).is_subset(&super::map::blocking_reasons(&longsword)));
}

/// A file whose temporary bonus is Power Attack (`TEMPBONUS:FEAT=Power Attack (Two-Handed)`) imports
/// the Power Attack toggle on whenever the engine computes the character no worse with it on; a file
/// with no such bonus keeps it off. The line itself stays a custom feat, as every temporary bonus is.
#[test]
fn pcg_import_fixtures_a_power_attack_temporary_bonus_turns_the_toggle_on() {
    let toggle = |file: &ImportFile| file.character_input.chosen.equipment_selections.iter().find(|row| row.item_id == "power_attack").expect("the toggle row").active_state.clone();
    let paladin = oracle_fixture("pf_Paladin.pcg");
    let mut on = character_input(&paladin);
    let mut off = on.clone();
    for (input, state) in [(&mut on, ActiveState::EquippedActive), (&mut off, ActiveState::SelectedInactive)] {
        input.chosen.equipment_selections.iter_mut().filter(|row| row.item_id == "power_attack").for_each(|row| {
            row.active_state = state;
            row.equipped_or_active = state == ActiveState::EquippedActive;
        });
    }
    let engine_takes_it_on = super::map::blocking_reasons(&on).is_subset(&super::map::blocking_reasons(&off));
    assert_eq!(toggle(&paladin), if engine_takes_it_on { "EquippedActive" } else { "SelectedInactive" });
    assert!(paladin.report.lines.iter().any(|line| line.key == "TEMPBONUS" && line.outcome == Outcome::Custom), "the line is still kept");
    let rogue = oracle_fixture("pf_Rogue.pcg");
    assert_eq!(toggle(&rogue), "SelectedInactive", "no temporary bonus, no toggle");
    assert!(super::map::power_attack_bonus("FEAT=Power Attack (Two-Handed)") && super::map::power_attack_bonus("FEAT=Power Attack"));
    assert!(!super::map::power_attack_bonus("FEAT=Deadly Aim") && !super::map::power_attack_bonus("SPELL=Bless"));
}

/// A `CATEGORY:Special Ability` line is also an offered pick when its key is the record's own name
/// (`Guileful Polyglot Language Selection`, the record `guileful_polyglot_language_selection`, whose
/// label is `Guileful Polyglot`) or one of the values the pick asks for (`Channel Positive Energy ~
/// Cleric` is the cleric's `Channel Energy` pick with the value `Channel Positive Energy`).
/// The languages Guileful Polyglot's line names are [`pcg_import_fixtures_a_picks_applied_to_entries_are_its_parameter_picks`]'s.
#[test]
fn pcg_import_fixtures_a_pick_named_by_its_record_or_by_its_value_is_the_engines_record() {
    for (sample, pool, record, target, line_key) in [
        ("pf_Rogue.pcg", "guileful_polyglot_additional_language", "advanced_players_guide:class_feature:guileful_polyglot_language_selection", None, "Guileful Polyglot Language Selection"),
        ("pf_Cleric.pcg", "cleric_channel_energy_choice", "core_rulebook:class_feature:cleric_channel_energy", Some("Channel Positive Energy"), "Channel Positive Energy ~ Cleric"),
    ] {
        let file = oracle_fixture(sample);
        let picks: Vec<(&str, &str, Option<&str>)> =
            file.character_input.chosen.ability_selections.iter().map(|pick| (pick.pool.as_str(), pick.record_key.as_str(), pick.target.as_deref())).collect();
        assert!(picks.contains(&(pool, record, target)), "{sample}: {picks:?}");
        assert!(!file.custom.feats.iter().any(|feat| feat.name == line_key), "{sample}: {:?}", file.custom.feats);
        engine_verdict(&character_input(&file)).unwrap_or_else(|unmet| panic!("{sample}: {unmet:?}"));
    }
}

/// A pool pick whose record asks for a value (`CHOOSE:LANG`) and whose line names n entries
/// (`APPLIEDTO:Aklo,Hallit,Giant,Varisian`) is n copies of the pick, each with its own parameter pick
/// naming one entry, so the record is held n times and the sheet line names what was chosen.
/// **Does not cover:** a line whose entries the engine refuses (the base pick alone is kept then).
#[test]
fn pcg_import_fixtures_a_picks_applied_to_entries_are_its_parameter_picks() {
    let record = "advanced_players_guide:class_feature:guileful_polyglot_language_selection";
    let file = oracle_fixture("pf_Rogue.pcg");
    let picks = &file.character_input.chosen.ability_selections;
    let copies = picks.iter().filter(|pick| pick.record_key == record && pick.pool == "guileful_polyglot_additional_language").count();
    let mut targets: Vec<&str> =
        picks.iter().filter(|pick| pick.record_key == record && pick.pool == "guileful_polyglot_language_selection_choice").filter_map(|pick| pick.target.as_deref()).collect();
    targets.sort_unstable();
    assert_eq!((copies, targets), (4, vec!["Aklo", "Giant", "Hallit", "Varisian"]), "{picks:?}");
    engine_verdict(&character_input(&file)).unwrap_or_else(|unmet| panic!("pf_Rogue: {unmet:?}"));
}

/// A race alternate favored class bonus line (`pf_Paladin`'s `KEY:Bonus Energy Resistance|APPLIEDTO:,|
/// TYPE:…FavoredClassPaladin`) is that converted record taken on the Favored Class sub-tab, once per
/// `APPLIEDTO` entry, at the favored class's levels left after the +1 skill rank lines (4 ranks: levels
/// 1-4), and the file's favored class (`ABILITY:Favored Class|…|KEY:Paladin`) is saved; no custom feat stays.
/// **Does not cover:** a file whose alternate names no converted record (it stays a custom feat).
#[test]
fn pcg_import_fixtures_a_race_alternate_favored_class_bonus_is_its_record() {
    let record = "advanced_players_guide:race_trait:favored_class_bonus_energy_resistance_paladin";
    let file = oracle_fixture("pf_Paladin.pcg");
    let chosen = &file.character_input.chosen;
    assert!(chosen.selected_choices.iter().any(|c| c.choice_set_id == "choice:favored_class" && c.selection_id == "class:paladin"), "{:?}", chosen.selected_choices);
    let levels: Vec<u8> =
        chosen.ability_selections.iter().filter(|p| p.subtab == "favored_class" && p.pool == "favored_class_bonus" && p.record_key == record).map(|p| p.level).collect();
    assert_eq!(levels, [5, 6], "{:?}", chosen.ability_selections);
    assert!(!file.custom.feats.iter().any(|r| r.name == "Bonus Energy Resistance"), "{:?}", file.custom.feats);
    engine_verdict(&character_input(&file)).unwrap_or_else(|unmet| panic!("pf_Paladin: {unmet:?}"));
}

/// A natural weapon (`EQUIPNAME:Bite (Natural/Primary)` in a `Natural-Primary` set entry) is the
/// race's or template's attack, not a carried item: no gear line, and its report line says why.
#[test]
fn pcg_import_fixtures_a_natural_weapon_is_no_gear_line() {
    let file = oracle_fixture("pf_goldielocks.pcg");
    let natural = ["Bite (Natural/Primary)", "Claws (Natural/Primary)", "Tail Slap (Natural/Primary)", "Wing (Natural/Primary)"];
    let gear: Vec<&str> = file.custom.equipment.iter().map(|record| record.name.as_str()).chain(file.character_input.chosen.equipment_selections.iter().map(|row| row.item_id.as_str())).collect();
    assert!(!gear.iter().any(|name| ["bite", "claw", "slap", "wing"].iter().any(|word| name.to_lowercase().contains(word))), "{gear:?}");
    for name in natural {
        let line = file.report.lines.iter().find(|line| line.key == "EQUIPNAME" && line.from == name).unwrap_or_else(|| panic!("{name}: no report line"));
        assert_eq!((line.outcome, line.to.as_str()), (Outcome::Derived, "not held: a natural attack of the race or template"), "{name}");
    }
}

/// A feat that adds a power (`Expanded Knowledge|APPLIEDTO:Adapt Body`) saves the power as its pick,
/// with no "no place to go" warning.
#[test]
fn pcg_import_fixtures_expanded_knowledge_saves_its_power() {
    let file = converted(&repo_root().join("tests/fixtures/pcg_characters/psion/psion.pcg"));
    let chosen = &file.character_input.chosen;
    assert!(chosen.selected_choices.iter().any(|c| c.choice_set_id == "choice:expanded_knowledge_target" && c.selection_id == "power:Adapt Body"), "{:?}", chosen.selected_choices);
    assert!(!file.report.warnings.iter().any(|w| w.contains("Expanded Knowledge")), "{:?}", file.report.warnings);
}
