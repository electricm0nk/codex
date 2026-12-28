//! Rest and recovery (SD-43 E2.4, `decisions.md §8`): one source, two surfaces. [`rest_text`] picks
//! the character's rows from the engine's table (`codex::rules_core::rest_text`) or, when the
//! `custom.json` override is set, the GM's words instead (whole-text replace, §30 Q-2.2). The print
//! block after the Bio page and the `load_rest_text` command the Biography tab reads both call it.
//! Every row prints as text; nothing here computes a number.

use std::path::Path;

use codex::rules_core::rest_text::{rest_rows_for, rest_table, RestRow};
use codex::saved_character::local_store::SavedCharacterStore;
use serde::{Deserialize, Serialize};

use super::SheetSources;
use crate::character_custom::{custom_or_empty, CharacterCustomDto};
use crate::character_hub::{read_alternate_trait_keys, resolve_character_root, summarize_envelope, CharacterSummaryDto, LoadSavedCharacterResponse};
use crate::print::model::{SheetBlock, SheetRow};

/// What the character's rest and recovery text is: the table's rows, the GM's override, or the
/// sentence naming what the table lacks for this game system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestTextDto {
    pub rows: Vec<RestRow>,
    /// The `custom.json` override; set, it replaces `rows` on both surfaces.
    pub override_text: Option<String>,
    /// No row and no override: what the table lacks, as a sentence.
    pub gap: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestTextRequest {
    pub character_id: String,
}

/// The rest and recovery text for a loaded character and its Custom record.
pub fn rest_text(loaded: &LoadSavedCharacterResponse, custom: &CharacterCustomDto) -> Result<RestTextDto, String> {
    rest_text_of(&loaded.summary, &loaded.selected_alternate_trait_keys, custom)
}

/// [`rest_text`] from the four saved facts it reads: the summary (game system, race, class summary), the
/// alternate-trait keys and the Custom record. Nothing here needs the sheet's compute.
fn rest_text_of(summary: &CharacterSummaryDto, alternate_trait_keys: &[String], custom: &CharacterCustomDto) -> Result<RestTextDto, String> {
    let override_text = custom.rest_text.clone().filter(|text| !text.trim().is_empty());
    if override_text.is_some() {
        return Ok(RestTextDto { rows: Vec::new(), override_text, gap: None });
    }
    let table = rest_table().as_ref().map_err(Clone::clone)?;
    // `class:wizard:5, class:rogue:1` holds `wizard` and `rogue`; `race:elf` is `elf`.
    let classes: Vec<&str> = summary
        .class_summary
        .split(',')
        .map(str::trim)
        .filter_map(|held| held.strip_prefix("class:").map(|rest| rest.rsplit_once(':').map_or(rest, |(slug, _)| slug)))
        .collect();
    let race = summary.race_id.strip_prefix("race:").unwrap_or(&summary.race_id);
    let system = summary.game_system.as_str();
    let rows: Vec<RestRow> = rest_rows_for(table, system, &classes, race, alternate_trait_keys).into_iter().cloned().collect();
    let gap = rows.is_empty().then(|| {
        let name = match system {
            "pf1" => "Pathfinder",
            crate::sf_adapter::STARFINDER_RULE_SYSTEM_ID => "Starfinder",
            _ => "Cyberpunk RED",
        };
        format!("The rest and recovery table holds no {name} rule: its rows are cited from the Pathfinder books, and the {name} corpus holds no rest rule record.")
    });
    Ok(RestTextDto { rows, override_text: None, gap })
}

/// [`rest_text`] for the saved character at `root`, read from the saved file alone (no sheet compute),
/// its Custom record read as the print reads it (Pathfinder only; the other sheets have no Custom record).
/// The summary is built as each adapter's load builds it.
pub fn rest_text_at_root(root: &Path) -> Result<RestTextDto, String> {
    let game_system = codex::saved_character::local_store::peek_game_system(root).map_err(|err| err.message)?;
    if game_system == codex::rules_core::game_system::GameSystem::CyberpunkRed.id() {
        // A Cyberpunk RED character has no race, class levels or alternate traits (its adapter's summary).
        let summary = CharacterSummaryDto {
            character_id: String::new(),
            display_label: String::new(),
            game_system,
            schema_version: 0,
            saved_at: String::new(),
            race_id: String::new(),
            class_summary: String::new(),
        };
        return rest_text_of(&summary, &[], &CharacterCustomDto::default());
    }
    if game_system == crate::sf_adapter::STARFINDER_RULE_SYSTEM_ID {
        let envelope = crate::sf_adapter::load_starfinder(root)?;
        return rest_text_of(&crate::sf_adapter::summary_dto(&envelope), &[], &CharacterCustomDto::default());
    }
    let envelope = SavedCharacterStore::load(root).map_err(|err| err.message)?;
    let custom = if envelope.game_system == "pf1" { custom_or_empty(root) } else { CharacterCustomDto::default() };
    rest_text_of(&summarize_envelope(&envelope), &read_alternate_trait_keys(&envelope.character_input), &custom)
}

/// The Biography tab's read (E2.5): the same text the print block prints.
#[tauri::command]
pub fn load_rest_text(app: tauri::AppHandle, request: RestTextRequest) -> Result<RestTextDto, String> {
    rest_text_at_root(&resolve_character_root(&app, &request.character_id)?)
}

/// The Rest and Recovery block: each rule, its words and its book and page; or the GM's words (their
/// Markdown as text, `markdown.rs`); or the sentence naming what the table lacks, or why it could
/// not be read.
pub fn rest(sources: &SheetSources) -> SheetBlock {
    let rows = match rest_text(sources.loaded, &sources.custom) {
        Ok(RestTextDto { override_text: Some(words), .. }) => {
            vec![SheetRow::new("The GM's rest and recovery rules", Vec::<String>::new()).with_markdown(&words)]
        }
        Ok(RestTextDto { gap: Some(gap), .. }) => vec![SheetRow::new(gap, Vec::<String>::new())],
        Ok(RestTextDto { rows, .. }) => rows
            .into_iter()
            .map(|row| SheetRow::new(row.rule, Vec::<String>::new()).with_notes([row.text, format!("{}, {}", row.book, row.page)]))
            .collect(),
        Err(reason) => vec![SheetRow::new(reason, Vec::<String>::new())],
    };
    SheetBlock::new("Rest and Recovery", rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use crate::character_custom::save_character_custom_at_root;
    use crate::character_hub::{load_saved_character_at_root, seed_default_characters_at};
    use codex::rules_core::character_input::CharacterClassLevel;
    use codex::saved_character::local_store::SavedCharacterStore;

    const AT: &str = "2026-12-27T00:00:00Z";
    const ELOWEN_ID: &str = "00000000-0000-0000-0000-000000000002";

    /// The seeded Pathfinder character saved as a wizard 5 / rogue 1 elf.
    fn wizard_rogue_elf(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codex-rest-text-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        seed_default_characters_at(&dir, "0.0.0-test").expect("starter seeding succeeds");
        let root = dir.join("characters").join(ELOWEN_ID);
        let mut envelope = SavedCharacterStore::load(&root).expect("the seed loads");
        envelope.character_input.chosen.race_id = "race:elf".to_owned();
        envelope.character_input.chosen.class_levels = vec![
            CharacterClassLevel { class_id: "class:wizard".to_owned(), level: 5 },
            CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 1 },
        ];
        SavedCharacterStore::save(&envelope, &root).expect("the elf saves");
        root
    }

    /// The text the way the load builds it: the whole character through the envelope.
    fn from_a_full_load(root: &Path) -> RestTextDto {
        let loaded = load_saved_character_at_root(root).expect("the full load");
        let custom = if loaded.summary.game_system == "pf1" { custom_or_empty(root) } else { CharacterCustomDto::default() };
        rest_text(&loaded, &custom).expect("the text from the load")
    }

    #[test]
    fn the_rest_text_from_the_saved_file_equals_the_rest_text_from_a_full_load() {
        let root = wizard_rogue_elf("equal");
        let before = from_a_full_load(&root);
        assert!(before.rows.iter().any(|row| row.rule.starts_with("Wizard")), "the wizard's rows: {:?}", before.rows);
        // The sheet's compute needs bio.json; the rest text needs only the saved file.
        std::fs::write(root.join("bio.json"), "not json").expect("bio.json is writable");
        assert!(load_saved_character_at_root(&root).is_err(), "the full load now refuses");
        assert_eq!(rest_text_at_root(&root).expect("the saved file alone reads"), before);

        let house = "House rule: rest at dawn.";
        let custom = CharacterCustomDto { rest_text: Some(house.to_owned()), ..CharacterCustomDto::default() };
        save_character_custom_at_root(&root, &custom, AT).expect("the override saves");
        let over = rest_text_at_root(&root).expect("the override reads");
        assert_eq!((over.rows.len(), over.override_text.as_deref(), over.gap), (0, Some(house), None));
        std::fs::remove_dir_all(root.parent().and_then(Path::parent).expect("app dir")).ok();
    }

    #[test]
    fn the_rest_text_from_the_saved_file_equals_the_rest_text_from_a_full_load_for_starfinder() {
        let root = std::env::temp_dir().join(format!("codex-rest-text-{}-sf", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        let envelope = crate::sf_adapter::tests::envelope("sf-rest", crate::sf_adapter::STARFINDER_RULE_SYSTEM_ID, crate::rule_system_adapter::tests::sf_soldier_3_input());
        SavedCharacterStore::save(&envelope, &root).expect("the Starfinder character saves");
        let before = from_a_full_load(&root);
        assert!(before.gap.is_some(), "the table holds no Starfinder rule: {before:?}");
        assert_eq!(rest_text_at_root(&root).expect("the saved file alone reads"), before);
        std::fs::remove_dir_all(&root).ok();
    }

    /// A measure, not a check: the Biography tab's command time on the saved wizard 5 / rogue 1 elf, the old
    /// way (the whole character loaded) and now (the saved file alone), in this build's profile.
    #[test]
    #[ignore = "a measure: run with --release -- --ignored --nocapture"]
    fn the_biography_command_time_before_and_after() {
        let root = wizard_rogue_elf("measure");
        let time = |run: &dyn Fn() -> RestTextDto| {
            let start = std::time::Instant::now();
            let text = run();
            (start.elapsed().as_millis(), text)
        };
        let (before, a) = time(&|| from_a_full_load(&root));
        let (after, b) = time(&|| rest_text_at_root(&root).expect("reads"));
        assert_eq!(a, b);
        println!("REST full load {before} ms, saved file {after} ms");
        std::fs::remove_dir_all(root.parent().and_then(Path::parent).expect("app dir")).ok();
    }
}
