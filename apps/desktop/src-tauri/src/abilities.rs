//! The Abilities sub-tabs' commands (SD-43 E3.2, `technical-design.md` §3.2): list a sub-tab's
//! options with `qualified` and the unmet reasons, add a pick, remove one. The budget and the
//! prerequisites are the engine's (`codex::rules_core::ability_budget`); this file loads the saved
//! character, asks the engine, and saves through the same recompute-before-persist gate every add
//! path uses. Feats keep their own commands.
//!
//! **Racial Abilities** (SD-43 E3.6) are the race's alternate racial traits, offered and refused by the
//! race picker's own resolution (`race_trait_picker::build_alternate_racial_traits` /
//! `build_race_selection`, the functions behind `list_alternate_racial_traits` /
//! `resolve_race_alternate_selection`) and saved where creation saves them (`selected_choices`,
//! `choice:race_alternate_trait`). Two alternates that replace the same racial trait are refused. They
//! have no count budget, so the sub-tab serves no budget rows; a replaced trait that grants a feat
//! leaves the Feats sub-tab's racial pool (`feat_budget` reads the applied racial traits).
//!
//! **Archetype** (SD-43 E3.7) is an `ability_budget` sub-tab: the engine lists each held class's
//! archetypes and refuses one replacing a class feature a held archetype already replaces; a pick is
//! saved as a `SelectedChoice` under `ARCHETYPE_CHOICE_ID`.
//!
//! **Favored Class** (SD-43 E3.8, `decisions.md §19`) is an `ability_budget` sub-tab shown as a section of
//! Class Features: the favored class, then a bonus per level of it. A PCGen import's favored class bonus
//! is already Custom grants (`pcg_import/map.rs` `add_favored_class_bonus`, ids `favored-class-…`); those
//! spend the bonus pool here ([`imported_favored_bonuses`]) so the same levels are not paid twice.
//!
//! **Background** and **Misc** (SD-43 E3.9) are `ability_budget` sub-tabs over PCGen's ability categories shown
//! there; a pick is saved as an `ability_selections` row like a Class Features pick, at the character's level.
//!
//! **Game system** (STC-45 E6.2): the list command reads the saved character under the system its envelope names
//! ([`system_at_root`]), from that system's package, for the sub-tabs the engine has for it (`SubTab::of_system`:
//! Starfinder's class pools are Class Features). Add and remove save a Pathfinder character through Pathfinder's
//! adapter and a Starfinder one as a held record (E6.4, [`add_starfinder_pick_at_root`]); they refuse another
//! system's character by name ([`pathfinder_character`]).

use std::collections::BTreeMap;
use std::path::Path;

use codex::rules_core::ability_budget::{
    ability_budget, ability_budget_in, ability_options, award_target, ability_options_in, creation_choice_picks, creation_choice_picks_in, creation_choice_swap, favored_class_budget, favored_next_level, favored_pick_of, pick_option_id, split_target, target_label, AbilityOption,
    SubTab, FAVORED_BONUS_POOL, FAVORED_CLASS_CHOICE_ID, FAVORED_CLASS_POOL,
};
use codex::rules_core::ability_prereqs;
use codex::rules_core::sheet_rule::SheetRulePackage;
use codex::rules_core::archetype_resolver::ARCHETYPE_CHOICE_ID;
use codex::rules_core::character_input::AbilitySelection;
use codex::rules_core::game_system::GameSystem;
use codex::rules_core::character_input::{CharacterInput, SelectedChoice};
use codex::rules_core::pilot_compute::{compute_pilot_base_chassis, race_alternate_trait_selection_id, RACE_ALTERNATE_TRAIT_CHOICE_ID};
use codex::saved_character::local_store::SavedCharacterStore;
use serde::{Deserialize, Serialize};

use crate::character_ledger::{selected_ids, AdmittedKind, AdmittedRecordDto, OverrideFlag};
use crate::pf1_adapter::mutate_saved_character_admitting_at_root;
use crate::character_hub::{
    apply_add_trait_selection, map_explanations_dto, mutate_saved_character_at_root, read_alternate_trait_keys,
    remove_trait_selection_at_root, resolve_alternate_trait_choices, resolve_character_root, sheet_rule_package_for,
    CreateCharacterResponse, ExplanationDto,
};
use crate::race_trait_picker::{build_alternate_racial_traits, build_race_selection, RaceSelectionRequest};

/// The Racial Abilities sub-tab's id; its picks are the race picker's, not an `ability_budget` sub-tab's.
const RACIAL_ABILITIES: &str = "racial_abilities";
/// The pool an alternate racial trait is listed under.
const ALTERNATE_POOL: &str = "alternate_racial_trait";

/// This character's race's alternate racial traits, each refused while a held alternate already replaces
/// a trait it replaces (the `PREMULT` self-exclusion guard the picker reads) or while it replaces nothing
/// in the loaded books; and the held keys.
fn racial_options(input: &CharacterInput) -> Result<(Vec<AbilityOptionDto>, Vec<String>), String> {
    let held = read_alternate_trait_keys(input);
    let resolution =
        build_race_selection(&RaceSelectionRequest { race_key: input.chosen.race_id.clone(), selected_alternate_keys: held.clone() });
    // A monster race is no race-corpus record: it has no alternate racial traits to list.
    if !resolution.errors.is_empty() && codex::rules_core::race_resolver::monster_race_row(&input.chosen.race_id).is_some() {
        return Ok((Vec::new(), held));
    }
    if !resolution.errors.is_empty() {
        return Err(resolution.errors.join("; "));
    }
    let menu = build_alternate_racial_traits();
    let race = menu
        .races
        .iter()
        .find(|race| race.race_key == resolution.race_key)
        .ok_or_else(|| format!("the race picker lists no race {:?}", resolution.race_key))?;
    let options = race
        .alternates
        .iter()
        .map(|alternate| {
            let replaced = |flag: &str| {
                let names: Vec<&str> = alternate.replaces.iter().filter(|r| r.flag == flag).map(|r| r.name.as_str()).collect();
                if names.is_empty() { flag.to_owned() } else { names.join(", ") }
            };
            let mut unmet: Vec<String> = resolution
                .blocked_alternates
                .iter()
                .chain(&resolution.conflicting_selections)
                .filter(|blocked| blocked.key == alternate.key)
                .map(|blocked| {
                    format!("replaces {}, which {} already replaces; a racial trait is replaced once", replaced(&blocked.flag), blocked.blocked_by_name)
                })
                .collect();
            unmet.extend(alternate.unmatched_flags.iter().map(|flag| {
                format!("its {flag} replaces and grants nothing in the loaded books, so the trait it names would stay")
            }));
            let replaces: Vec<&str> = alternate.replaces.iter().map(|r| r.name.as_str()).collect();
            AbilityOptionDto {
                id: alternate.key.clone(),
                label: alternate.name.clone(),
                pool: ALTERNATE_POOL.to_owned(),
                category: (!replaces.is_empty()).then(|| format!("Replaces {}", replaces.join(", "))),
                qualified: unmet.is_empty(),
                unmet,
                description: Some(alternate.description.clone()).filter(|d| !d.trim().is_empty()),
                replaces: None,
                parameter: None,
                repeatable: false,
            }
        })
        .collect();
    Ok((options, held))
}

/// Saves `key` beside the held alternates once the creation path's validation accepts the new set.
fn add_racial_ability_at_root(root: &Path, key: &str, saved_at: &str) -> Result<CreateCharacterResponse, String> {
    let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
    let (options, mut held) = racial_options(&input)?;
    if held.iter().any(|k| k == key) {
        return Err(format!("This character already holds '{key}'."));
    }
    let option = options.iter().find(|o| o.id == key).ok_or_else(|| format!("'{key}' is not an alternate racial trait of this character's race"))?;
    if !option.qualified {
        return Err(format!("'{}' cannot be taken by this character: {}", option.label, option.unmet.join("; ")));
    }
    held.push(key.to_owned());
    let choices: Vec<SelectedChoice> = resolve_alternate_trait_choices(&input.chosen.race_id, &held)
        .map_err(|diagnostics| diagnostics.into_iter().map(|d| d.message).collect::<Vec<_>>().join("; "))?;
    mutate_saved_character_at_root(root, saved_at, |input| {
        input.chosen.selected_choices.retain(|c| c.choice_set_id != RACE_ALTERNATE_TRAIT_CHOICE_ID);
        input.chosen.selected_choices.extend(choices);
    })
}

fn remove_racial_ability_at_root(root: &Path, key: &str, saved_at: &str) -> Result<CreateCharacterResponse, String> {
    let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
    if !read_alternate_trait_keys(&input).iter().any(|k| k == key) {
        return Err(format!("This character does not hold '{key}'."));
    }
    let selection = race_alternate_trait_selection_id(key);
    mutate_saved_character_at_root(root, saved_at, |input| {
        input.chosen.selected_choices.retain(|c| !(c.choice_set_id == RACE_ALTERNATE_TRAIT_CHOICE_ID && c.selection_id == selection));
    })
}

/// The id prefix the PCGen import gives its favored class bonus grants (`pcg_import/map.rs`).
const IMPORTED_FAVORED_GRANT_PREFIX: &str = "favored-class-";

/// How many favored class bonuses a PCGen import took as Custom grants: one a hit point or skill rank.
pub(crate) fn imported_favored_bonuses(root: &Path) -> i64 {
    crate::character_custom::load_character_custom_at_root(root)
        .map(|custom| custom.grants.iter().filter(|grant| grant.id.starts_with(IMPORTED_FAVORED_GRANT_PREFIX)).map(|grant| i64::from(grant.value.max(0))).sum())
        .unwrap_or(0)
}

/// A sub-tab's budget; Favored Class with the imported bonuses spent; with the Custom tab's `ability_pool:<sub-tab>` grants.
fn budget_at_root(
    system: GameSystem,
    root: &Path,
    package: &codex::rules_core::sheet_rule::SheetRulePackage,
    input: &CharacterInput,
    subtab: SubTab,
) -> Result<codex::rules_core::ability_budget::AbilityBudget, String> {
    let budget = match (system, subtab) {
        (GameSystem::Pathfinder1e, SubTab::FavoredClass) => favored_class_budget(package, input, imported_favored_bonuses(root)),
        (GameSystem::Pathfinder1e, _) => ability_budget(package, input, subtab),
        _ => ability_budget_in(system, package, input, subtab)?,
    };
    Ok(budget.with_custom_grants(&crate::character_custom::pick_grants(&crate::character_custom::custom_or_empty(root), subtab.id())))
}

fn subtab_of(id: &str) -> Result<SubTab, String> {
    SubTab::from_id(id).ok_or_else(|| format!("'{id}' is not an Abilities sub-tab with an engine budget"))
}

fn package(system: GameSystem) -> Result<&'static codex::rules_core::sheet_rule::SheetRulePackage, String> {
    sheet_rule_package_for(system).as_ref().map_err(Clone::clone)
}

/// The game system the saved character at `root` names, read from its envelope alone. Starfinder and Cyberpunk RED
/// name themselves; every other value (Pathfinder's `"pf1"`, the legacy values of older saves) is Pathfinder, the
/// reading `rule_system_adapter::load_saved_character_via_envelope` gives it.
fn system_at_root(root: &Path) -> Result<GameSystem, String> {
    let named = codex::saved_character::local_store::peek_game_system(root).map_err(|err| err.message)?;
    Ok(GameSystem::from_id(&named).unwrap_or(GameSystem::Pathfinder1e))
}

/// `Err` unless the character at `root` is Pathfinder's: a pick is saved and recomputed by Pathfinder's adapter, so
/// another system's character is refused here, untouched, until its own save path takes picks.
fn pathfinder_character(root: &Path) -> Result<(), String> {
    match system_at_root(root)? {
        GameSystem::Pathfinder1e => Ok(()),
        system => Err(format!("A {system} character's picks are not saved through the Abilities sub-tabs; only a {} character's are", GameSystem::Pathfinder1e)),
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListAbilityOptionsRequest {
    pub character_id: String,
    pub subtab: String,
}

/// One option as the sub-tab renders it.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AbilityOptionDto {
    pub id: String,
    pub label: String,
    pub pool: String,
    pub category: Option<String>,
    pub qualified: bool,
    pub unmet: Vec<String>,
    /// The record's rule text when the engine carries it.
    pub description: Option<String>,
    /// The held pick this option replaces instead of taking room: another member of a level-1 selection pool a
    /// creation choice fills renames that choice (E3.13, [`creation_choice_swap`]).
    pub replaces: Option<String>,
    /// The parameter a pick of it names (E3.26: a class feature's weapon, spell, skill); Add sends it as
    /// `<id>|<value>`. `None` when it takes none.
    pub parameter: Option<ParameterChoiceDto>,
    /// The engine takes this pick more than once (PCGen `MULT:YES`, `AbilityBudget::repeatable`): the Selected
    /// row offers one more copy and reads its count. Favored class bonuses are not: each is its own level's row.
    pub repeatable: bool,
}

/// A class feature's parameter choice (E3.26): the offer's words and the values the corpus lists; no values means
/// the player writes it in.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ParameterChoiceDto {
    pub words: String,
    pub values: Vec<String>,
}

impl From<AbilityOption> for AbilityOptionDto {
    fn from(option: AbilityOption) -> Self {
        AbilityOptionDto {
            id: option.id,
            label: option.label,
            pool: option.pool,
            category: option.category,
            qualified: option.qualified,
            unmet: option.unmet,
            description: option.description,
            replaces: None,
            parameter: option.parameter.map(|parameter| ParameterChoiceDto { words: parameter.words, values: parameter.values }),
            repeatable: false,
        }
    }
}

/// A sub-tab's options and its `abilities.budget.<subtab>.*` rows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilityOptionsDto {
    pub budget: Vec<ExplanationDto>,
    pub options: Vec<AbilityOptionDto>,
    /// The option ids the character holds, in saved order (Class Features: `<pool>:<record id>`).
    pub selected: Vec<String>,
    /// The words each held id reads by on the Selected list and on the printed sheet, one source for both
    /// ([`held_labels`]): `+1 Skill Rank (Bluff)`, never the saved id.
    pub held_labels: BTreeMap<String, String>,
}

/// The words each held pick reads by: its option's label, with the printed name of the target it names
/// (`+1 Skill Rank (Bluff)`: a skill by its skill record's name, a language or a class feature's parameter as saved) or
/// the level a favored class bonus is charged to. A pick whose record or target the loaded rules no longer list says so.
pub(crate) fn held_labels(package: Option<&SheetRulePackage>, options: &[AbilityOptionDto], selected: &[String]) -> BTreeMap<String, String> {
    let label_of = |id: &str| options.iter().find(|option| option.id == id).map(|option| option.label.clone());
    let words = |id: &str| -> String {
        if let Some(label) = label_of(id) {
            return label;
        }
        if let Some(label) = favored_pick_of(id).and_then(|(record, level)| Some(format!("{} (level {level})", label_of(&format!("{FAVORED_BONUS_POOL}:{record}"))?))) {
            return label;
        }
        let (base, target) = split_target(id);
        match (label_of(base), target) {
            (Some(name), Some(target)) => match package.map_or_else(|| Some(target.to_owned()), |package| target_label(package, target)) {
                Some(target) => format!("{name} ({target})"),
                None => format!("{name} ({target}, not in the loaded rules)"),
            },
            _ => format!("{id} (no longer in the loaded rules)"),
        }
    };
    selected.iter().map(|id| (id.clone(), words(id))).collect()
}

#[tauri::command(async)]
pub fn list_ability_options(app: tauri::AppHandle, request: ListAbilityOptionsRequest) -> Result<AbilityOptionsDto, String> {
    let _files = crate::character_hub::lock_character_files();
    let root = resolve_character_root(&app, &request.character_id)?;
    list_ability_options_at_root(&root, &request.subtab)
}

/// A sub-tab's options, computed once per saved state (`sheet_compute_cache`).
pub(crate) fn list_ability_options_at_root(root: &Path, subtab: &str) -> Result<AbilityOptionsDto, String> {
    crate::sheet_compute_cache::kept_answer(root, &format!("ability_options:{subtab}"), || compute_ability_options_at_root(root, subtab))
}

/// The sub-tab ids `list_ability_options` answers for the character at `root`: Racial Abilities and the engine's
/// sub-tabs for a Pathfinder character, the engine's sub-tabs of its system for another.
pub(crate) fn ability_subtabs_at_root(root: &Path) -> Vec<&'static str> {
    let Ok(system) = system_at_root(root) else { return Vec::new() };
    let racial = (system == GameSystem::Pathfinder1e).then_some(RACIAL_ABILITIES);
    racial.into_iter().chain(SubTab::of_system(system).iter().map(|subtab| subtab.id())).collect()
}

fn compute_ability_options_at_root(root: &Path, subtab: &str) -> Result<AbilityOptionsDto, String> {
    #[cfg(test)]
    crate::sheet_compute_cache::note_compute();
    let system = system_at_root(root)?;
    if subtab == RACIAL_ABILITIES {
        if system != GameSystem::Pathfinder1e {
            return Err(format!("{system} has no {RACIAL_ABILITIES} sub-tab"));
        }
        let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
        let (options, selected) = racial_options(&input)?;
        let held_labels = held_labels(None, &options, &selected);
        return Ok(AbilityOptionsDto { budget: Vec::new(), options, selected, held_labels });
    }
    let subtab = subtab_of(subtab)?;
    let package = package(system)?;
    let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
    let mut selected = selected_ids(&input, subtab);
    let mut options: Vec<AbilityOptionDto> = ability_options_in(system, package, &input, subtab)?.into_iter().map(AbilityOptionDto::from).collect();
    let budget = budget_at_root(system, root, package, &input, subtab)?;
    // Another system's save holds a pick as a record; the engine's budget names each one it charged.
    if system != GameSystem::Pathfinder1e {
        selected = budget.held_ids().map(str::to_owned).collect();
    }
    if subtab != SubTab::FavoredClass {
        for option in &mut options {
            option.repeatable = budget.repeatable(package, &option.id);
        }
    }
    // A bloodline chosen at creation is its Class Features pool's pick (E3.13); another member replaces it once the
    // pool is full (a cleric's second domain takes room beside the first, E3.28).
    if subtab == SubTab::ClassFeatures {
        let chosen: Vec<String> = creation_choice_picks_in(system, package, &input)?.into_iter().map(|(id, _)| id).collect();
        for option in &mut options {
            let full = budget.pool(&option.pool).is_none_or(|pool| pool.remaining() <= 0);
            option.replaces = chosen.iter().filter(|_| full).find(|held| **held != option.id && held.split_once(':').is_some_and(|(pool, _)| pool == option.pool)).cloned();
        }
        selected.extend(chosen);
    }
    let held_labels = held_labels(Some(package), &options, &selected);
    Ok(AbilityOptionsDto { budget: map_explanations_dto(&budget.explanation_rows()), options, selected, held_labels })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilitySelectionRequest {
    pub character_id: String,
    pub subtab: String,
    /// An option's `id` from `list_ability_options`.
    pub option_id: String,
    pub saved_at: String,
}

/// Adds the pick when the engine's budget has room and the character qualifies; otherwise `Err`
/// with the engine's reason, leaving the saved character untouched.
#[tauri::command(async)]
pub fn add_ability_selection(app: tauri::AppHandle, request: AbilitySelectionRequest) -> Result<CreateCharacterResponse, String> {
    let _files = crate::character_hub::lock_character_files();
    let root = resolve_character_root(&app, &request.character_id)?;
    add_ability_selection_at_root(&root, &request.subtab, &request.option_id, &request.saved_at)
}

pub(crate) fn add_ability_selection_at_root(
    root: &Path,
    subtab: &str,
    option_id: &str,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    if system_at_root(root)? == GameSystem::Starfinder1e {
        return add_starfinder_pick_at_root(root, subtab, option_id, saved_at);
    }
    pathfinder_character(root)?;
    if subtab == RACIAL_ABILITIES {
        return add_racial_ability_at_root(root, option_id, saved_at);
    }
    let subtab = subtab_of(subtab)?;
    let package = package(GameSystem::Pathfinder1e)?;
    let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
    let overrides = crate::character_custom::load_character_custom_at_root(root).map(|custom| custom.overrides).unwrap_or_default();
    let mut flags: Vec<OverrideFlag> = Vec::new();
    let budget = budget_at_root(GameSystem::Pathfinder1e, root, package, &input, subtab)?;
    // A member of a level-1 selection pool a creation choice fills renames that choice (E3.13): the pool keeps one pick.
    let swap = if subtab == SubTab::ClassFeatures { creation_choice_swap(package, &input, option_id) } else { None };
    if let Some(refusal) = budget.refusal(package, option_id).filter(|_| swap.is_none()) {
        return Err(refusal);
    }
    let base = compute_pilot_base_chassis(&input);
    // A Class Features option that takes a parameter (E3.26), or a GM award that takes a target, arrives as `<id>|<value>`.
    let (base_id, target) =
        if matches!(subtab, SubTab::ClassFeatures | SubTab::Background | SubTab::Misc) { split_target(option_id) } else { (option_id, None) };
    let option = ability_options(package, &input, &base, subtab)
        .into_iter()
        .find(|option| option.id == base_id)
        .ok_or_else(|| format!("'{base_id}' is not an option of the {} sub-tab", subtab.id()))?;
    let target = match (&option.parameter, target.map(str::trim)) {
        (None, None) => None,
        (None, Some(_)) => return Err(format!("{} takes no choice", option.label)),
        (Some(parameter), None | Some("")) => return Err(format!("Choose {} for {} first", parameter.words, option.label)),
        (Some(_), Some(value)) if value.contains(['|', '\n']) => return Err(format!("A choice for {} may not hold '|' or a line break", option.label)),
        (Some(parameter), Some(value)) if !parameter.values.is_empty() && !parameter.values.iter().any(|offered| offered == value) => {
            return Err(format!("'{value}' is not one of {} for {}", parameter.words, option.label));
        }
        (Some(_), Some(value)) => Some(value.to_owned()),
    };
    if let Some(refusal) = ability_prereqs::refusal(&option) {
        if !overrides.abilities_without_prerequisites {
            return Err(refusal);
        }
        flags.push(OverrideFlag::AbilitiesWithoutPrerequisites);
    }
    // Past the pool there is no grant to charge a pick to: it lands on the character's level.
    let character_level = input.chosen.class_levels.iter().map(|class| class.level).sum::<u8>().max(1);
    let admit = |id: &str| admitted_rows(id, &flags);
    if let Some((old, new)) = swap {
        return mutate_saved_character_admitting_at_root(root, saved_at, admit(option_id), |input| {
            input.chosen.selected_choices.iter_mut().filter(|c| **c == old).for_each(|c| *c = new.clone());
        });
    }
    match subtab {
        SubTab::Traits => mutate_saved_character_admitting_at_root(root, saved_at, admit(option_id), |input| apply_add_trait_selection(input, option_id, None)),
        SubTab::ClassFeatures => {
            let (pool, record_key) = base_id.split_once(':').ok_or_else(|| format!("'{option_id}' names no class feature pool"))?;
            let level = budget
                .pool(pool)
                .and_then(|pool| pool.next_pick_level())
                // A pick a Custom tab grant makes room for lands on the character's level.
                .or_else(|| (budget.custom_room() > 0).then_some(character_level))
                .ok_or_else(|| format!("The {pool} pool has no grant left to charge '{}' to", option.label))?;
            let pick = AbilitySelection { subtab: subtab.id().to_owned(), pool: pool.to_owned(), record_key: record_key.to_owned(), level, target };
            mutate_saved_character_admitting_at_root(root, saved_at, admit(option_id), |input| input.chosen.ability_selections.push(pick))
        }
        SubTab::Background | SubTab::Misc => {
            let (pool, record_key) = base_id.split_once(':').ok_or_else(|| format!("'{option_id}' names no {} pool", subtab.id()))?;
            // A GM award's target saves as the import saves it: a skill as its skill id, a language as its name.
            let target = match target {
                Some(value) => Some(award_target(package, record_key, &value).ok_or_else(|| format!("'{value}' is not a choice of {}", option.label))?),
                None => None,
            };
            let pick = AbilitySelection { subtab: subtab.id().to_owned(), pool: pool.to_owned(), record_key: record_key.to_owned(), level: character_level, target };
            let language = awarded_language(package, &pick).map(str::to_owned);
            let mut languages = known_languages_at_root(root)?;
            if let Some(language) = &language {
                if languages.iter().any(|known| known.eq_ignore_ascii_case(language)) {
                    return Err(format!("This character already knows {language}."));
                }
            }
            let response = mutate_saved_character_admitting_at_root(root, saved_at, admit(option_id), |input| input.chosen.ability_selections.push(pick))?;
            if let Some(language) = language {
                languages.push(language);
                save_languages_at_root(root, languages)?;
            }
            Ok(response)
        }
        SubTab::Archetype => {
            let choice = SelectedChoice { choice_set_id: ARCHETYPE_CHOICE_ID.to_owned(), selection_id: option_id.to_owned() };
            mutate_saved_character_admitting_at_root(root, saved_at, admit(option_id), |input| input.chosen.selected_choices.push(choice))
        }
        SubTab::FavoredClass => match option_id.split_once(':') {
            Some((FAVORED_CLASS_POOL, class)) => {
                let choice = SelectedChoice { choice_set_id: FAVORED_CLASS_CHOICE_ID.to_owned(), selection_id: class.to_owned() };
                mutate_saved_character_admitting_at_root(root, saved_at, admit(option_id), |input| input.chosen.selected_choices.push(choice))
            }
            Some((_, record_key)) => {
                let level = favored_next_level(&input, imported_favored_bonuses(root))
                    .ok_or_else(|| format!("No level of the favored class is left to charge '{}' to", option.label))?;
                let pick = AbilitySelection { subtab: subtab.id().to_owned(), pool: FAVORED_BONUS_POOL.to_owned(), record_key: record_key.to_owned(), level, target: None };
                mutate_saved_character_admitting_at_root(root, saved_at, admit(&format!("{option_id}@{level}")), |input| input.chosen.ability_selections.push(pick))
            }
            None => Err(format!("'{option_id}' names no favored class pool")),
        },
    }
}

/// The language a saved GM award pick adds (`Add Language`, its target), if it is one.
fn awarded_language<'a>(package: &codex::rules_core::sheet_rule::SheetRulePackage, pick: &'a AbilitySelection) -> Option<&'a str> {
    let offer = package.rule(&pick.record_key)?.offers.as_ref()?;
    matches!(offer.from, codex::rules_core::sheet_rule::OptionSet::Languages(_)).then_some(pick.target.as_deref()?)
}

/// The languages the character knows, as the sheet reads them: the bio's Languages, else the default (Common).
fn known_languages_at_root(root: &Path) -> Result<Vec<String>, String> {
    let stored = crate::character_hub::load_character_bio_at_root(root)?.languages;
    Ok(if stored.is_empty() { crate::character_hub::known_languages().known } else { stored })
}

fn save_languages_at_root(root: &Path, languages: Vec<String>) -> Result<(), String> {
    let bio = crate::character_hub::load_character_bio_at_root(root)?;
    crate::character_hub::save_character_bio_at_root(root, &crate::character_hub::CharacterBioDto { languages, ..bio })
}

/// A Starfinder pool pick (STC-45 E6.4): the engine's budget refuses one past the pool's count (a Custom tab
/// `ability_pool:<sub-tab>` add makes room: the Pathfinder shape, `decisions.md` D-10), the option's gate refuses
/// one the character does not meet, and the pick is saved the way a Starfinder save holds one: its record, held.
fn add_starfinder_pick_at_root(root: &Path, subtab: &str, option_id: &str, saved_at: &str) -> Result<CreateCharacterResponse, String> {
    let system = GameSystem::Starfinder1e;
    let subtab = subtab_of(subtab)?;
    let package = package(system)?;
    let input = crate::sf_adapter::load_starfinder(root)?.character_input;
    if let Some(refusal) = budget_at_root(system, root, package, &input, subtab)?.refusal(package, option_id) {
        return Err(refusal);
    }
    let option = ability_options_in(system, package, &input, subtab)?
        .into_iter()
        .find(|option| option.id == option_id)
        .ok_or_else(|| format!("'{option_id}' is not an option of the {} sub-tab", subtab.id()))?;
    if let Some(parameter) = &option.parameter {
        return Err(format!("{} takes {}, which a {system} pick does not save", option.label, parameter.words));
    }
    if let Some(refusal) = ability_prereqs::refusal(&option) {
        return Err(refusal);
    }
    let (_, record) = option_id.split_once(':').ok_or_else(|| format!("'{option_id}' names no {} pool", subtab.id()))?;
    save_starfinder_at_root(root, saved_at, |input| input.chosen.selected_feats.push(record.to_owned()))
}

/// Removes a Starfinder pick the Abilities sub-tab added; a pick held by a creation choice is changed in the
/// "Feats, spells and gear" dialog, so it is refused here by name.
fn remove_starfinder_pick_at_root(root: &Path, subtab: &str, option_id: &str, saved_at: &str) -> Result<CreateCharacterResponse, String> {
    let system = GameSystem::Starfinder1e;
    let subtab = subtab_of(subtab)?;
    let package = package(system)?;
    let input = crate::sf_adapter::load_starfinder(root)?.character_input;
    if !budget_at_root(system, root, package, &input, subtab)?.held_ids().any(|id| id == option_id) {
        return Err(format!("This character does not hold '{option_id}'."));
    }
    let (_, record) = option_id.split_once(':').ok_or_else(|| format!("'{option_id}' names no {} pool", subtab.id()))?;
    let at = input
        .chosen
        .selected_feats
        .iter()
        .rposition(|held| held == record)
        .ok_or_else(|| format!("'{option_id}' is a creation choice: change it in the \"Feats, spells and gear\" dialog"))?;
    save_starfinder_at_root(root, saved_at, |input| {
        input.chosen.selected_feats.remove(at);
    })
}

/// The changed Starfinder character saved as its next revision with its sheet recomputed; refused, nothing saved,
/// when the engine refuses the build.
fn save_starfinder_at_root(root: &Path, saved_at: &str, change: impl FnOnce(&mut CharacterInput)) -> Result<CreateCharacterResponse, String> {
    let package = package(GameSystem::Starfinder1e)?;
    let mut envelope = crate::sf_adapter::load_starfinder(root)?;
    change(&mut envelope.character_input);
    let sheet = crate::sf_adapter::compute_sheet(package, &envelope.character_input).map_err(|refusal| format!("{}: {}", refusal.id, refusal.message))?;
    let next = crate::sf_adapter::next_revision_id(&envelope.character_id, &envelope.revision_id);
    envelope.revision_id = next.clone();
    envelope.latest_authoritative_revision_ref = next;
    envelope.saved_at = saved_at.to_owned();
    let mirror_warnings = crate::character_hub::save_and_mirror(&envelope, root)?;
    Ok(CreateCharacterResponse::Saved {
        summary: Box::new(crate::sf_adapter::summary_dto(&envelope)),
        snapshot: Box::new(crate::sf_adapter::snapshot_dto(&sheet.to_chassis())),
        corpus_derived: Box::new(crate::sf_adapter::corpus_derived_dto(&sheet)),
        starting_wealth_note: None,
        mirror_warnings,
    })
}

fn admitted_rows(id: &str, flags: &[OverrideFlag]) -> Vec<AdmittedRecordDto> {
    flags.iter().map(|flag| AdmittedRecordDto::new(AdmittedKind::Ability, id, *flag)).collect()
}

/// Removes a held pick; `Err` when the character does not hold it.
#[tauri::command(async)]
pub fn remove_ability_selection(app: tauri::AppHandle, request: AbilitySelectionRequest) -> Result<CreateCharacterResponse, String> {
    let _files = crate::character_hub::lock_character_files();
    let root = resolve_character_root(&app, &request.character_id)?;
    remove_ability_selection_at_root(&root, &request.subtab, &request.option_id, &request.saved_at)
}

pub(crate) fn remove_ability_selection_at_root(
    root: &Path,
    subtab: &str,
    option_id: &str,
    saved_at: &str,
) -> Result<CreateCharacterResponse, String> {
    if system_at_root(root)? == GameSystem::Starfinder1e {
        return remove_starfinder_pick_at_root(root, subtab, option_id, saved_at);
    }
    pathfinder_character(root)?;
    if subtab == RACIAL_ABILITIES {
        return remove_racial_ability_at_root(root, option_id, saved_at);
    }
    match subtab_of(subtab)? {
        SubTab::Traits => remove_trait_selection_at_root(root, option_id, saved_at),
        subtab @ (SubTab::ClassFeatures | SubTab::Background | SubTab::Misc) => {
            let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
            let held = |pick: &AbilitySelection| pick.subtab == subtab.id() && pick_option_id(pick) == option_id;
            let Some(at) = input.chosen.ability_selections.iter().rposition(held) else {
                // A pick a creation choice holds (E3.13: the bloodline chosen at creation) is removed with its choice.
                let chosen = if subtab == SubTab::ClassFeatures { creation_choice_picks(package(GameSystem::Pathfinder1e)?, &input) } else { Vec::new() };
                let (_, choice) = chosen.into_iter().find(|(id, _)| id == option_id).ok_or_else(|| format!("This character does not hold '{option_id}'."))?;
                return mutate_saved_character_at_root(root, saved_at, |input| input.chosen.selected_choices.retain(|c| *c != choice));
            };
            let language = awarded_language(package(GameSystem::Pathfinder1e)?, &input.chosen.ability_selections[at]).map(str::to_owned);
            let response = mutate_saved_character_at_root(root, saved_at, |input| {
                input.chosen.ability_selections.remove(at);
            })?;
            // The language an Add Language pick added leaves with it.
            if let Some(language) = language {
                let mut languages = known_languages_at_root(root)?;
                if let Some(known) = languages.iter().position(|known| known.eq_ignore_ascii_case(&language)) {
                    languages.remove(known);
                    save_languages_at_root(root, languages)?;
                }
            }
            Ok(response)
        }
        SubTab::Archetype => {
            let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
            let held = |c: &SelectedChoice| c.choice_set_id == ARCHETYPE_CHOICE_ID && c.selection_id == option_id;
            if !input.chosen.selected_choices.iter().any(held) {
                return Err(format!("This character does not hold '{option_id}'."));
            }
            mutate_saved_character_at_root(root, saved_at, |input| input.chosen.selected_choices.retain(|c| !held(c)))
        }
        // Removing the favored class removes its bonuses: they were its levels'.
        subtab @ SubTab::FavoredClass => {
            let input = SavedCharacterStore::load(root).map_err(|err| err.message)?.character_input;
            if !selected_ids(&input, subtab).iter().any(|id| id == option_id) {
                return Err(format!("This character does not hold '{option_id}'."));
            }
            let pick = favored_pick_of(option_id);
            mutate_saved_character_at_root(root, saved_at, |input| match pick {
                Some((record, level)) => input.chosen.ability_selections.retain(|p| !(p.subtab == subtab.id() && p.record_key == record && p.level == level)),
                None => {
                    input.chosen.selected_choices.retain(|c| c.choice_set_id != FAVORED_CLASS_CHOICE_ID);
                    input.chosen.ability_selections.retain(|p| p.subtab != subtab.id());
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED_AT: &str = "2026-11-23T00:00:00Z";

    /// Aldric Ironhand (Human Fighter 3, no traits), copied from the old-save fixture.
    fn aldric_root(label: &str) -> std::path::PathBuf {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/old-save");
        let root = std::env::temp_dir().join(format!("codex-abilities-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp root");
        for entry in std::fs::read_dir(&fixture).expect("fixture") {
            let entry = entry.expect("fixture file");
            std::fs::copy(entry.path(), root.join(entry.file_name())).expect("copy");
        }
        root
    }

    fn held_traits(root: &Path) -> Vec<String> {
        SavedCharacterStore::load(root).expect("reload").character_input.chosen.selected_traits
    }

    #[test]
    fn abilities_traits_add_until_the_pool_is_full_then_refuse_and_remove() {
        let root = aldric_root("traits");
        let listed = list_ability_options_at_root(&root, "traits").expect("options");
        let remaining = |rows: &[ExplanationDto]| rows.iter().find(|r| r.id == "abilities.budget.traits.traits.remaining").map(|r| r.value);
        assert_eq!(remaining(&listed.budget), Some(2));
        assert!(listed.options.iter().any(|o| o.id == "trait:trait_acrobat" && o.qualified));

        add_ability_selection_at_root(&root, "traits", "trait:trait_acrobat", SAVED_AT).expect("first trait");
        let refusal = add_ability_selection_at_root(&root, "traits", "trait:trait_ambitious", SAVED_AT).expect_err("a second Social trait");
        assert!(refusal.contains("Social"), "{refusal}");
        add_ability_selection_at_root(&root, "traits", "trait:trait_axe_to_grind", SAVED_AT).expect("a Combat trait");
        let refusal = add_ability_selection_at_root(&root, "traits", "trait:trait_air_touched", SAVED_AT).expect_err("a third trait");
        assert!(refusal.contains("traits pool"), "{refusal}");
        assert_eq!(held_traits(&root), ["trait:trait_acrobat", "trait:trait_axe_to_grind"]);
        assert_eq!(remaining(&list_ability_options_at_root(&root, "traits").expect("options").budget), Some(0));

        remove_ability_selection_at_root(&root, "traits", "trait:trait_acrobat", SAVED_AT).expect("remove");
        assert_eq!(held_traits(&root), ["trait:trait_axe_to_grind"]);
        assert!(list_ability_options_at_root(&root, "no_such_subtab").is_err(), "a sub-tab with no engine budget is refused");
        std::fs::remove_dir_all(&root).ok();
    }

    /// `decisions.md §3`: a Custom tab add on the Traits sub-tab is one more pick; removing it leaves the sub-tab one over.
    #[test]
    fn abilities_a_custom_pick_grant_admits_a_pick_past_the_full_pool_and_removing_it_leaves_one_over() {
        let root = aldric_root("custom-pick-grant");
        add_ability_selection_at_root(&root, "traits", "trait:trait_acrobat", SAVED_AT).expect("first trait");
        add_ability_selection_at_root(&root, "traits", "trait:trait_axe_to_grind", SAVED_AT).expect("a Combat trait");
        let refusal = add_ability_selection_at_root(&root, "traits", "trait:trait_air_touched", SAVED_AT).expect_err("a third trait");
        assert!(refusal.contains("traits pool"), "{refusal}");

        let mut custom = crate::character_custom::load_character_custom_at_root(&root).expect("custom");
        let grant = crate::character_custom::CustomGrantDto {
            id: "gm-trait".to_owned(),
            label: "Campaign trait".to_owned(),
            target: "ability_pool:traits".to_owned(),
            value: 1,
            reason: "the GM's campaign gives one".to_owned(),
        };
        custom.grants.push(grant);
        crate::character_custom::save_character_custom_at_root(&root, &custom, SAVED_AT).expect("a +1 pick grant saves");
        let row = |id: &str| list_ability_options_at_root(&root, "traits").expect("options").budget.into_iter().find(|r| r.id == id).map(|r| r.value);
        assert_eq!(row("abilities.budget.traits.custom.remaining"), Some(1));
        add_ability_selection_at_root(&root, "traits", "trait:trait_air_touched", SAVED_AT).expect("the grant makes room");
        assert!(admitted(&root).is_empty(), "admitted with no override flag");
        assert_eq!(row("abilities.budget.traits.custom.remaining"), Some(0));

        custom.grants.clear();
        crate::character_custom::save_character_custom_at_root(&root, &custom, SAVED_AT).expect("removing the grant saves");
        assert_eq!(row("abilities.budget.traits.traits.remaining"), Some(-1), "one over its maximum");
        std::fs::remove_dir_all(&root).ok();
    }

    /// E3.26: Minor Magic (Core Rulebook, Rogue Talents) takes a 0-level sorcerer/wizard spell; the sub-tab offers the
    /// spells, saves the chosen one as the pick's `target`, lists the pick under it and removes it by it.
    #[test]
    #[ignore = "slow"]
    fn abilities_class_features_minor_magic_saves_its_spell_as_the_picks_target() {
        const MINOR_MAGIC: &str = "core_rulebook:class_feature:rogue_talent_minor_magic";
        let root = aldric_root("parameter-choice");
        mutate_saved_character_at_root(&root, SAVED_AT, |input| {
            input.chosen.class_levels =
                vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 2 }];
        })
        .expect("make Aldric a Rogue 2");
        add_ability_selection_at_root(&root, "class_features", &format!("rogue_talent:{MINOR_MAGIC}"), SAVED_AT).expect("Minor Magic");
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        let id = format!("rogue_talent_minor_magic_choice:{MINOR_MAGIC}");
        let option = listed.options.iter().find(|o| o.id == id).unwrap_or_else(|| panic!("no {id}"));
        let parameter = option.parameter.as_ref().expect("Minor Magic takes a spell");
        assert!(parameter.values.iter().any(|v| v == "Acid Splash"), "{:?}", parameter.values);

        let refusal = add_ability_selection_at_root(&root, "class_features", &id, SAVED_AT).expect_err("no spell named");
        assert!(refusal.contains("first"), "{refusal}");
        let refusal = add_ability_selection_at_root(&root, "class_features", &format!("{id}|Fireball"), SAVED_AT).expect_err("not a cantrip");
        assert!(refusal.contains("is not one of"), "{refusal}");
        add_ability_selection_at_root(&root, "class_features", &format!("{id}|Acid Splash"), SAVED_AT).expect("Acid Splash");
        let picks = SavedCharacterStore::load(&root).expect("reload").character_input.chosen.ability_selections;
        assert!(picks.iter().any(|p| p.pool == "rogue_talent_minor_magic_choice" && p.target.as_deref() == Some("Acid Splash")), "{picks:?}");
        let held = format!("{id}|Acid Splash");
        assert!(list_ability_options_at_root(&root, "class_features").expect("options").selected.contains(&held));

        remove_ability_selection_at_root(&root, "class_features", &held, SAVED_AT).expect("remove");
        let picks = SavedCharacterStore::load(&root).expect("reload").character_input.chosen.ability_selections;
        assert!(!picks.iter().any(|p| p.target.is_some()), "{picks:?}");
        std::fs::remove_dir_all(&root).ok();
    }

    /// A repeatable talent (Minor Magic, PCGen `MULT:YES`) is served `repeatable`, a talent that is not (Fast Stealth)
    /// is not; a Rogue 4 holds Minor Magic twice, the Chosen Abilities print reads `Minor Magic x2`, and Remove takes
    /// one copy away.
    #[test]
    #[ignore = "slow"]
    fn abilities_class_features_a_repeatable_talent_taken_twice_is_served_repeatable_and_prints_x2() {
        const MINOR_MAGIC: &str = "rogue_talent:core_rulebook:class_feature:rogue_talent_minor_magic";
        const FAST_STEALTH: &str = "rogue_talent:core_rulebook:class_feature:rogue_talent_fast_stealth";
        let root = aldric_root("repeatable-twice");
        mutate_saved_character_at_root(&root, SAVED_AT, |input| {
            input.chosen.class_levels =
                vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 4 }];
        })
        .expect("make Aldric a Rogue 4");
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        let repeatable = |id: &str| listed.options.iter().find(|o| o.id == id).unwrap_or_else(|| panic!("no {id}")).repeatable;
        assert!(repeatable(MINOR_MAGIC), "Minor Magic is MULT:YES");
        assert!(!repeatable(FAST_STEALTH), "Fast Stealth is not");

        add_ability_selection_at_root(&root, "class_features", MINOR_MAGIC, SAVED_AT).expect("Minor Magic");
        add_ability_selection_at_root(&root, "class_features", MINOR_MAGIC, SAVED_AT).expect("Minor Magic again");
        let held = list_ability_options_at_root(&root, "class_features").expect("options").selected;
        assert_eq!(held.iter().filter(|id| *id == MINOR_MAGIC).count(), 2, "{held:?}");
        let chosen = crate::print::blocks::chosen_abilities_at_root(&root).expect("chosen abilities");
        let features = chosen.iter().find(|c| c.heading == "Class Features").expect("Class Features");
        let names: Vec<&str> = features.picks.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["Minor Magic x2"], "one printed row with its count");

        remove_ability_selection_at_root(&root, "class_features", MINOR_MAGIC, SAVED_AT).expect("remove one");
        let chosen = crate::print::blocks::chosen_abilities_at_root(&root).expect("chosen abilities");
        let features = chosen.iter().find(|c| c.heading == "Class Features").expect("Class Features");
        assert_eq!(features.picks.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["Minor Magic"], "one copy left");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    #[ignore = "slow"]
    fn abilities_class_features_a_rogue_4_takes_two_talents_charged_to_levels_2_and_4_then_is_refused() {
        let root = aldric_root("class-features");
        mutate_saved_character_at_root(&root, SAVED_AT, |input| {
            input.chosen.class_levels =
                vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 4 }];
        })
        .expect("make Aldric a Rogue 4");
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        let row = |rows: &[ExplanationDto], field: &str| {
            rows.iter().find(|r| r.id == format!("abilities.budget.class_features.rogue_talent.{field}")).map(|r| r.value)
        };
        assert_eq!(row(&listed.budget, "granted"), Some(2));
        let talents: Vec<&AbilityOptionDto> = listed.options.iter().filter(|o| o.pool == "rogue_talent" && o.qualified).collect();
        assert!(talents.len() >= 2, "{} qualified rogue talents", talents.len());
        let (first, second) = (talents[0].id.clone(), talents[1].id.clone());

        add_ability_selection_at_root(&root, "class_features", &first, SAVED_AT).expect("first talent");
        add_ability_selection_at_root(&root, "class_features", &second, SAVED_AT).expect("second talent");
        let picks = SavedCharacterStore::load(&root).expect("reload").character_input.chosen.ability_selections;
        let levels: Vec<(String, u8)> = picks.iter().map(|p| (format!("{}:{}", p.pool, p.record_key), p.level)).collect();
        assert_eq!(levels, [(first.clone(), 2), (second.clone(), 4)]);
        let third = talents.iter().map(|o| o.id.clone()).find(|id| *id != first && *id != second).expect("a third talent");
        let refusal = add_ability_selection_at_root(&root, "class_features", &third, SAVED_AT).expect_err("no third talent at Rogue 4");
        assert!(refusal.contains("rogue_talent pool"), "{refusal}");
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        assert_eq!(row(&listed.budget, "remaining"), Some(0));
        assert_eq!(listed.selected, [first.clone(), second.clone()]);

        remove_ability_selection_at_root(&root, "class_features", &first, SAVED_AT).expect("remove");
        assert_eq!(list_ability_options_at_root(&root, "class_features").expect("options").selected, [second]);
        std::fs::remove_dir_all(&root).ok();
    }

    /// A Sorcerer 1 chooses one bloodline (Core Rulebook, Sorcerer). The bloodline chosen at creation is the pool's
    /// pick: listed as held, the pool full; picking another bloodline renames that creation choice, so the character
    /// never holds two.
    #[test]
    #[ignore = "slow"]
    fn abilities_class_features_a_sorcerer_1_holds_one_bloodline_and_a_second_renames_the_creation_choice() {
        let root = aldric_root("sorcerer-bloodline");
        let made = mutate_saved_character_at_root(&root, SAVED_AT, |input| {
            input.chosen.class_levels =
                vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:sorcerer".to_owned(), level: 1 }];
            input.chosen.selected_choices.retain(|c| c.choice_set_id != "choice:fighter_bonus_feat");
            // The creation seeds: `choice:sorcerer_bloodline -> bloodline:arcane` and the arcane bond.
            input.chosen.selected_choices.extend(codex::rules_core::class_seeds::canonical_seeds_for("sorcerer", 1).0);
        })
        .expect("make Aldric a Sorcerer 1 of the Arcane bloodline");
        assert!(matches!(made, CreateCharacterResponse::Saved { .. }), "{made:?}");
        let arcane = "sorcerer_bloodline:core_rulebook:pool_option:sorcerer_bloodline_arcane_bloodline";
        let draconic = "sorcerer_bloodline:core_rulebook:pool_option:sorcerer_bloodline_draconic_bloodline";
        // The held bloodline implies its kind, the `Bloodline` pool's pick (E3.20).
        let kind = "bloodline:core_rulebook:class_feature:sorcerer_standard_bloodline_selection";
        let row = |rows: &[ExplanationDto], field: &str| {
            rows.iter().find(|r| r.id == format!("abilities.budget.class_features.sorcerer_bloodline.{field}")).map(|r| r.value)
        };
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        assert_eq!(row(&listed.budget, "granted"), Some(1));
        assert_eq!(row(&listed.budget, "remaining"), Some(0));
        assert_eq!(listed.selected, [arcane, kind]);
        assert_eq!(listed.budget.iter().find(|r| r.id == "abilities.budget.class_features.bloodline.remaining").map(|r| r.value), Some(0));
        let offered = listed.options.iter().find(|o| o.id == draconic).expect("draconic offered");
        assert_eq!(offered.replaces.as_deref(), Some(arcane), "another bloodline replaces the creation one");
        // Picking another bloodline renames the creation choice: one bloodline, the sheet's bloodline seam reads it.
        let swapped = add_ability_selection_at_root(&root, "class_features", draconic, SAVED_AT).expect("the draconic bloodline");
        assert!(matches!(swapped, CreateCharacterResponse::Saved { .. }), "{swapped:?}");
        let saved = SavedCharacterStore::load(&root).expect("reload").character_input;
        let bloodlines: Vec<&str> =
            saved.chosen.selected_choices.iter().filter(|c| c.choice_set_id == "choice:sorcerer_bloodline").map(|c| c.selection_id.as_str()).collect();
        assert_eq!(bloodlines, ["bloodline:draconic"]);
        assert!(saved.chosen.ability_selections.is_empty(), "no second pick beside the choice");
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        assert_eq!((listed.selected, row(&listed.budget, "remaining")), (vec![draconic.to_owned(), kind.to_owned()], Some(0)));
        // Removing it would leave a Sorcerer with no bloodline: the sheet refuses that save and the bloodline stays.
        let removed = remove_ability_selection_at_root(&root, "class_features", draconic, SAVED_AT).expect("a response");
        assert!(matches!(removed, CreateCharacterResponse::Blocked { .. }), "{removed:?}");
        assert_eq!(list_ability_options_at_root(&root, "class_features").expect("options").selected, [draconic, kind]);
        std::fs::remove_dir_all(&root).ok();
    }

    /// Background (E0.1: 22 categories, 162 records): every character takes one region of origin (Inner Sea World
    /// Guide); a second is refused naming the pool; the pick saves, lists as selected, and removes.
    #[test]
    fn abilities_background_one_region_of_origin_then_refused_and_misc_lists_the_gm_awards() {
        let root = aldric_root("background");
        let listed = list_ability_options_at_root(&root, "background").expect("background options");
        let granted = listed.budget.iter().find(|r| r.id == "abilities.budget.background.region_of_origin.granted").map(|r| r.value);
        assert_eq!(granted, Some(1));
        let regions: Vec<&AbilityOptionDto> = listed.options.iter().filter(|o| o.pool == "region_of_origin" && o.qualified).collect();
        assert!(regions.len() >= 2, "{} regions", regions.len());
        let (first, second) = (regions[0].id.clone(), regions[1].id.clone());
        add_ability_selection_at_root(&root, "background", &first, SAVED_AT).expect("a region");
        let refusal = add_ability_selection_at_root(&root, "background", &second, SAVED_AT).expect_err("a second region");
        assert!(refusal.contains("region_of_origin pool"), "{refusal}");
        let listed = list_ability_options_at_root(&root, "background").expect("background options");
        assert_eq!(listed.selected, std::slice::from_ref(&first));
        let pick = SavedCharacterStore::load(&root).expect("reload").character_input.chosen.ability_selections;
        assert_eq!((pick[0].subtab.as_str(), pick[0].level), ("background", 3), "saved at Aldric's level");
        remove_ability_selection_at_root(&root, "background", &first, SAVED_AT).expect("remove");
        assert!(list_ability_options_at_root(&root, "background").expect("options").selected.is_empty());

        let misc = list_ability_options_at_root(&root, "misc").expect("misc options");
        let award = misc.options.iter().find(|o| o.pool == "gm_awards" && o.qualified && o.parameter.is_none()).expect("a GM award that takes no target");
        add_ability_selection_at_root(&root, "misc", &award.id, SAVED_AT).expect("a GM award (an editable pool)");
        assert_eq!(list_ability_options_at_root(&root, "misc").expect("misc").selected, std::slice::from_ref(&award.id));
        std::fs::remove_dir_all(&root).ok();
    }

    /// A GM award that takes a target, added on the Misc sub-tab: with no target it is refused naming what to choose;
    /// `+1 Skill Rank` with Bluff saves the pick the import saves (`gm_awards`, target `skill:bluff`), which the rank
    /// fold reads as one rank; `Add Language` with Elven saves its pick and adds Elven to the languages (Common kept),
    /// refuses a language the character knows, and removing the pick takes the language away again.
    #[test]
    fn abilities_misc_a_gm_award_that_takes_a_target_saves_it_and_moves_the_sheet() {
        const RANK: &str = "gm_awards:core_rulebook:ability:1_skill_rank__40f367562f28f03e";
        const LANGUAGE: &str = "gm_awards:core_rulebook:ability:add_language";
        let root = aldric_root("gm-award-target");
        let refusal = add_ability_selection_at_root(&root, "misc", RANK, SAVED_AT).expect_err("no skill named");
        assert!(refusal.starts_with("Choose ") && refusal.contains("+1 Skill Rank"), "{refusal}");
        add_ability_selection_at_root(&root, "misc", &format!("{RANK}|Bluff"), SAVED_AT).expect("+1 Skill Rank in Bluff");
        let input = SavedCharacterStore::load(&root).expect("reload").character_input;
        let pick = input.chosen.ability_selections.iter().find(|p| p.subtab == "misc").expect("the award's pick");
        assert_eq!((pick.pool.as_str(), pick.record_key.as_str(), pick.target.as_deref()), ("gm_awards", "core_rulebook:ability:1_skill_rank__40f367562f28f03e", Some("skill:bluff")));
        let ranks = codex::rules_core::skill_allocation::misc_pick_skill_ranks(&input);
        assert_eq!(ranks.get("skill:bluff"), Some(&1), "{ranks:?}");
        let listed = list_ability_options_at_root(&root, "misc").expect("misc");
        assert!(listed.selected.iter().any(|id| id == &format!("{RANK}|skill:bluff")));
        // The held pick's words are served: the award's name with its skill's name, not the saved id.
        assert_eq!(listed.held_labels.get(&format!("{RANK}|skill:bluff")).map(String::as_str), Some("+1 Skill Rank (Bluff)"));

        let refusal = add_ability_selection_at_root(&root, "misc", LANGUAGE, SAVED_AT).expect_err("no language named");
        assert!(refusal.starts_with("Choose ") && refusal.contains("Add Language"), "{refusal}");
        add_ability_selection_at_root(&root, "misc", &format!("{LANGUAGE}|Elven"), SAVED_AT).expect("Add Language Elven");
        let languages = crate::character_hub::load_character_bio_at_root(&root).expect("bio").languages;
        assert!(languages.iter().any(|l| l == "Elven") && languages.iter().any(|l| l == "Common"), "{languages:?}");
        let labels = list_ability_options_at_root(&root, "misc").expect("misc").held_labels;
        assert_eq!(labels.get(&format!("{LANGUAGE}|Elven")).map(String::as_str), Some("Add Language (Elven)"), "{labels:?}");
        let refusal = add_ability_selection_at_root(&root, "misc", &format!("{LANGUAGE}|Elven"), SAVED_AT).expect_err("Elven is known");
        assert!(refusal.contains("already knows Elven"), "{refusal}");
        remove_ability_selection_at_root(&root, "misc", &format!("{LANGUAGE}|Elven"), SAVED_AT).expect("remove the language award");
        let languages = crate::character_hub::load_character_bio_at_root(&root).expect("bio").languages;
        assert!(!languages.iter().any(|l| l == "Elven"), "{languages:?}");
        std::fs::remove_dir_all(&root).ok();
    }

    /// The feat budget's racial pool, as the Feats sub-tab reads it: `feats.budget.racial.granted`, or 0 when no row.
    fn racial_feat_pool(root: &Path) -> i64 {
        let input = SavedCharacterStore::load(root).expect("reload").character_input;
        let base = compute_pilot_base_chassis(&input);
        let budget = crate::character_hub::feat_budget_for(&input, &base, &Default::default()).expect("feat budget");
        budget.pools().iter().find(|pool| pool.id == "racial").map_or(0, |pool| pool.granted)
    }

    /// Piety (Horror Adventures p.41): "This racial trait replaces the bonus feat racial trait." So does
    /// Rationalize; a human replaces the bonus feat once.
    #[test]
    fn abilities_racial_abilities_a_human_alternate_replaces_the_bonus_feat_and_a_second_replacing_it_is_refused() {
        let root = aldric_root("racial-abilities");
        assert_eq!(racial_feat_pool(&root), 1, "a human's bonus feat before any alternate");
        let listed = list_ability_options_at_root(&root, "racial_abilities").expect("options");
        for key in ["Human ~ Piety", "Human ~ Rationalize"] {
            assert!(listed.options.iter().any(|o| o.id == key && o.qualified), "{key} offered and qualified");
        }

        add_ability_selection_at_root(&root, "racial_abilities", "Human ~ Piety", SAVED_AT).expect("Piety");
        let input = SavedCharacterStore::load(&root).expect("reload").character_input;
        assert_eq!(crate::character_hub::read_alternate_trait_keys(&input), ["Human ~ Piety"]);
        assert_eq!(racial_feat_pool(&root), 0, "the feat budget's racial pool follows the replaced trait");
        let listed = list_ability_options_at_root(&root, "racial_abilities").expect("options");
        assert_eq!(listed.selected, ["Human ~ Piety"]);
        let rationalize = listed.options.iter().find(|o| o.id == "Human ~ Rationalize").expect("Rationalize still listed");
        assert!(!rationalize.qualified && rationalize.unmet.iter().any(|r| r.contains("Piety") && r.contains("Bonus Feat")), "{:?}", rationalize.unmet);

        let refusal = add_ability_selection_at_root(&root, "racial_abilities", "Human ~ Rationalize", SAVED_AT).expect_err("a second bonus-feat alternate");
        assert!(refusal.contains("Piety") && refusal.contains("Bonus Feat"), "{refusal}");
        let input = SavedCharacterStore::load(&root).expect("reload").character_input;
        assert_eq!(crate::character_hub::read_alternate_trait_keys(&input), ["Human ~ Piety"], "the refusal saved nothing");

        remove_ability_selection_at_root(&root, "racial_abilities", "Human ~ Piety", SAVED_AT).expect("remove Piety");
        assert_eq!(racial_feat_pool(&root), 1, "the bonus feat comes back");
        std::fs::remove_dir_all(&root).ok();
    }

    /// Acrobat and Rake (Advanced Player's Guide) both replace trapfinding; a class feature is replaced once.
    /// Pirate (Ultimate Combat) replaces the 2nd-level rogue talent, so the Class Features rogue talent pool shrinks.
    #[test]
    #[ignore = "slow"]
    fn abilities_archetype_a_rogue_with_two_archetypes_replacing_trapfinding_is_refused_naming_the_slot() {
        let root = aldric_root("archetype");
        mutate_saved_character_at_root(&root, SAVED_AT, |input| {
            input.chosen.class_levels =
                vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 4 }];
        })
        .expect("make Aldric a Rogue 4");
        let talents = |root: &Path| {
            let listed = list_ability_options_at_root(root, "class_features").expect("class features");
            listed.budget.iter().find(|r| r.id == "abilities.budget.class_features.rogue_talent.granted").map_or(0, |r| r.value)
        };
        assert_eq!(talents(&root), 2, "a Rogue 4's rogue talents before any archetype");

        let listed = list_ability_options_at_root(&root, "archetype").expect("archetype options");
        for key in ["archetype:Rogue Archetype ~ Acrobat", "archetype:Rogue Archetype ~ Rake", "archetype:Rogue Archetype ~ Pirate"] {
            assert!(listed.options.iter().any(|o| o.id == key && o.qualified), "{key} offered and qualified");
        }
        assert!(listed.options.iter().all(|o| o.pool == "rogue"), "only the held class's archetypes are offered");
        // Escapologist (Occult Adventures) names no replaced feature; its own converted gate excludes it beside Acrobat.
        const ESCAPOLOGIST: &str = "occult_adventures:class_feature:rogue_archetype_escapologist";
        assert!(listed.options.iter().any(|o| o.id == ESCAPOLOGIST && o.qualified), "Escapologist offered and qualified");
        let cat_burglar = listed.options.iter().find(|o| o.id == "archetype:Rogue Archetype ~ Cat Burglar").expect("Cat Burglar listed");
        assert!(!cat_burglar.qualified && cat_burglar.unmet.iter().any(|r| r.contains("Catfolk")), "a human is no catfolk: {:?}", cat_burglar.unmet);

        add_ability_selection_at_root(&root, "archetype", "archetype:Rogue Archetype ~ Acrobat", SAVED_AT).expect("Acrobat");
        let input = SavedCharacterStore::load(&root).expect("reload").character_input;
        assert!(codex::rules_core::archetype_resolver::archetype_claims_slot(&input, "Rogue", "RogueTrapfinding"), "saved as choice:archetype");
        let listed = list_ability_options_at_root(&root, "archetype").expect("archetype options");
        assert_eq!(listed.selected, ["archetype:Rogue Archetype ~ Acrobat"]);
        let escapologist = listed.options.iter().find(|o| o.id == ESCAPOLOGIST).expect("Escapologist still listed");
        assert!(!escapologist.qualified && escapologist.unmet.iter().any(|r| r.contains("Acrobat")), "{:?}", escapologist.unmet);
        let rake = listed.options.iter().find(|o| o.id == "archetype:Rogue Archetype ~ Rake").expect("Rake still listed");
        assert!(!rake.qualified && rake.unmet.iter().any(|r| r.contains("Trapfinding") && r.contains("Acrobat")), "{:?}", rake.unmet);

        let refusal = add_ability_selection_at_root(&root, "archetype", "archetype:Rogue Archetype ~ Rake", SAVED_AT).expect_err("a second trapfinding archetype");
        assert!(refusal.contains("Trapfinding") && refusal.contains("Acrobat"), "{refusal}");
        let input = SavedCharacterStore::load(&root).expect("reload").character_input;
        let held: Vec<&str> = input.chosen.selected_choices.iter().filter(|c| c.choice_set_id == "choice:archetype").map(|c| c.selection_id.as_str()).collect();
        assert_eq!(held, ["archetype:Rogue Archetype ~ Acrobat"], "the refusal saved nothing");

        add_ability_selection_at_root(&root, "archetype", "archetype:Rogue Archetype ~ Pirate", SAVED_AT)
            .expect_err("Pirate also replaces trapfinding");
        remove_ability_selection_at_root(&root, "archetype", "archetype:Rogue Archetype ~ Acrobat", SAVED_AT).expect("remove Acrobat");
        add_ability_selection_at_root(&root, "archetype", "archetype:Rogue Archetype ~ Pirate", SAVED_AT).expect("Pirate");
        assert_eq!(talents(&root), 1, "Pirate replaces the 2nd-level rogue talent: the pool follows");
        std::fs::remove_dir_all(&root).ok();
    }

    /// Major Magic (Core Rulebook): "A rogue must have the minor magic rogue talent ... before selecting this talent."
    #[test]
    #[ignore = "slow"]
    fn abilities_class_features_a_talent_whose_prerequisite_is_another_talent_is_refused_until_that_talent_is_held() {
        let root = aldric_root("class-feature-prereqs");
        mutate_saved_character_at_root(&root, SAVED_AT, |input| {
            input.chosen.class_levels =
                vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 4 }];
        })
        .expect("make Aldric a Rogue 4");
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        let id_of = |label: &str| {
            listed.options.iter().find(|o| o.pool == "rogue_talent" && o.label == label).map(|o| o.id.clone()).unwrap_or_else(|| panic!("no {label}"))
        };
        let (minor, major) = (id_of("Minor Magic"), id_of("Major Magic"));
        let refusal = add_ability_selection_at_root(&root, "class_features", &major, SAVED_AT).expect_err("Major Magic before Minor Magic");
        assert!(refusal.contains("Minor Magic"), "{refusal}");

        add_ability_selection_at_root(&root, "class_features", &minor, SAVED_AT).expect("Minor Magic");
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        let major = listed.options.iter().find(|o| o.id == major).expect("Major Magic still offered");
        assert!(!major.unmet.iter().any(|reason| reason.contains("Minor Magic")), "{:?}", major.unmet);
        std::fs::remove_dir_all(&root).ok();
    }

    fn set_override(root: &Path, flip: impl FnOnce(&mut crate::character_custom::Overrides)) {
        let mut custom = crate::character_custom::load_character_custom_at_root(root).expect("custom");
        flip(&mut custom.overrides);
        crate::character_custom::save_character_custom_at_root(root, &custom, SAVED_AT).expect("saving the flag");
    }

    fn admitted(root: &Path) -> Vec<(String, crate::character_ledger::OverrideFlag)> {
        let input = SavedCharacterStore::load(root).expect("reload").character_input;
        crate::character_ledger::admitted_records_at_root(root, &input)
            .into_iter()
            .filter(|row| row.kind == crate::character_ledger::AdmittedKind::Ability)
            .map(|row| (row.id, row.override_flag))
            .collect()
    }

    /// Major Magic needs Minor Magic. `abilities_without_prerequisites` off, refused; on, admitted and flagged; the
    /// flag does not lift the count budget, and removing the pick takes the flag row with it.
    #[test]
    #[ignore = "slow"]
    fn abilities_without_prerequisites_admits_an_unqualified_pick_and_flags_it_off_refuses() {
        let root = aldric_root("override-prereq");
        mutate_saved_character_at_root(&root, SAVED_AT, |input| {
            input.chosen.class_levels =
                vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 4 }];
        })
        .expect("make Aldric a Rogue 4");
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        let major = listed.options.iter().find(|o| o.pool == "rogue_talent" && o.label == "Major Magic").expect("Major Magic").id.clone();
        add_ability_selection_at_root(&root, "class_features", &major, SAVED_AT).expect_err("off: refused");
        assert!(admitted(&root).is_empty());

        set_override(&root, |flags| flags.abilities_without_prerequisites = true);
        add_ability_selection_at_root(&root, "class_features", &major, SAVED_AT).expect("on: admitted");
        assert_eq!(admitted(&root), [(major.clone(), crate::character_ledger::OverrideFlag::AbilitiesWithoutPrerequisites)]);
        assert_eq!(list_ability_options_at_root(&root, "class_features").expect("options").selected, std::slice::from_ref(&major));

        remove_ability_selection_at_root(&root, "class_features", &major, SAVED_AT).expect("remove");
        assert!(admitted(&root).is_empty(), "the row goes when the pick does");
        std::fs::remove_dir_all(&root).ok();
    }

    /// The sheet row `id`'s value as the Character Sheet loads it.
    fn sheet_row(root: &Path, id: &str) -> Option<i16> {
        let loaded = crate::character_hub::load_saved_character_at_root(root).expect("the sheet loads");
        loaded.explanations.iter().find(|row| row.id == id).map(|row| row.value)
    }

    const FIGHTER: &str = "favored_class:class:fighter";
    const BONUS_HIT_POINT: &str = "favored_class_bonus:core_rulebook:class_feature:favored_class_bonus_hit_point";
    const BONUS_SKILL_RANK: &str = "favored_class_bonus:core_rulebook:class_feature:favored_class_bonus_skill_rank";

    /// Core Rulebook p.31, Favored Class: "Whenever a character gains a level in his favored class, he
    /// receives either + 1 hit point or + 1 skill rank." Aldric is a Fighter 3: favored Fighter, a hit
    /// point at each of levels 1-3 is +3 on the sheet's maximum hit points; a fourth is refused.
    #[test]
    fn abilities_favored_class_a_fighter_3_takes_a_hit_point_at_levels_1_to_3_and_the_sheet_adds_3() {
        let root = aldric_root("favored-hp");
        let before = sheet_row(&root, "hit_points.max").expect("Aldric's hit points");
        let listed = list_ability_options_at_root(&root, "favored_class").expect("favored class options");
        assert!(listed.options.iter().any(|o| o.id == FIGHTER && o.qualified), "{:?}", listed.options);
        let hit_point = listed.options.iter().find(|o| o.id == BONUS_HIT_POINT).expect("the +1 hit point option");
        assert!(!hit_point.qualified && hit_point.unmet.iter().any(|r| r.contains("favored class")), "{:?}", hit_point.unmet);

        add_ability_selection_at_root(&root, "favored_class", FIGHTER, SAVED_AT).expect("favored Fighter");
        for _ in 0..3 {
            add_ability_selection_at_root(&root, "favored_class", BONUS_HIT_POINT, SAVED_AT).expect("a hit point");
        }
        let refusal = add_ability_selection_at_root(&root, "favored_class", BONUS_HIT_POINT, SAVED_AT).expect_err("a fourth at Fighter 3");
        assert!(refusal.contains("favored_class_bonus pool"), "{refusal}");
        let picks = SavedCharacterStore::load(&root).expect("reload").character_input.chosen.ability_selections;
        let levels: Vec<u8> = picks.iter().filter(|p| p.subtab == "favored_class").map(|p| p.level).collect();
        assert_eq!(levels, [1, 2, 3], "one bonus charged to each Fighter level");
        assert_eq!(sheet_row(&root, "hit_points.max"), Some(before + 3));
        assert_eq!(sheet_row(&root, "favored_class.hit_points"), Some(3));
        std::fs::remove_dir_all(&root).ok();
    }

    /// The same rule's other option: a skill rank at level 2 is +1 to the skill point pool.
    #[test]
    #[ignore = "slow"]
    fn abilities_favored_class_a_skill_rank_at_level_2_adds_1_to_the_skill_pool() {
        let root = aldric_root("favored-skill");
        let before = sheet_row(&root, "hit_points.max").expect("Aldric's hit points");
        assert_eq!(sheet_row(&root, "favored_class.skill_ranks"), Some(0), "no favored class: no extra rank");
        add_ability_selection_at_root(&root, "favored_class", FIGHTER, SAVED_AT).expect("favored Fighter");
        add_ability_selection_at_root(&root, "favored_class", BONUS_HIT_POINT, SAVED_AT).expect("level 1: a hit point");
        add_ability_selection_at_root(&root, "favored_class", BONUS_SKILL_RANK, SAVED_AT).expect("level 2: a skill rank");
        let picks = SavedCharacterStore::load(&root).expect("reload").character_input.chosen.ability_selections;
        let taken: Vec<(String, u8)> = picks.iter().filter(|p| p.subtab == "favored_class").map(|p| (p.record_key.clone(), p.level)).collect();
        assert_eq!(
            taken,
            [
                ("core_rulebook:class_feature:favored_class_bonus_hit_point".to_owned(), 1),
                ("core_rulebook:class_feature:favored_class_bonus_skill_rank".to_owned(), 2)
            ]
        );
        assert_eq!(sheet_row(&root, "favored_class.skill_ranks"), Some(1), "the skill pool's +1");
        assert_eq!(sheet_row(&root, "hit_points.max"), Some(before + 1));
        let listed = list_ability_options_at_root(&root, "favored_class").expect("options");
        assert_eq!(listed.selected.len(), 3, "the class and two bonuses: {:?}", listed.selected);
        let skill_pick = listed.selected.iter().find(|id| id.starts_with(BONUS_SKILL_RANK)).expect("the skill pick").clone();
        remove_ability_selection_at_root(&root, "favored_class", &skill_pick, SAVED_AT).expect("remove the skill rank");
        assert_eq!(sheet_row(&root, "favored_class.skill_ranks"), Some(0));
        std::fs::remove_dir_all(&root).ok();
    }

    /// A PCGen import carries its favored class bonus as Custom grants (`pcg_import/map.rs`
    /// `add_favored_class_bonus`): three hit points are +3 once, and they spend the favored class pool,
    /// so the sheet cannot take the same three levels' bonuses again.
    #[test]
    fn abilities_favored_class_an_imported_bonus_is_not_counted_twice() {
        let dir = std::env::temp_dir().join(format!("codex-abilities-favored-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let pcg = dir.join("fighter.pcg");
        let mut text = String::from("PCGVERSION:2.0\nCHARACTERNAME:Favored\nGAMEMODE:Pathfinder_RPG\nRACE:Human\nCLASS:Fighter|LEVEL:3\n");
        text.push_str("STAT:STR|SCORE:16\nSTAT:DEX|SCORE:12\nSTAT:CON|SCORE:14\nSTAT:INT|SCORE:10\nSTAT:WIS|SCORE:10\nSTAT:CHA|SCORE:8\n");
        text.push_str("ABILITY:Favored Class Bonus|TYPE:NORMAL|CATEGORY:Special Ability|KEY:Favored Class Bonus ~ Hit Point|APPLIEDTO:,,|TYPE:FavoredClassBonus\n");
        std::fs::write(&pcg, text).expect("write the file");
        let out = dir.join("out.json");
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        codex_ingest::pcg_import::run(&pcg, &out, &repo).expect("the converter reads the file");
        let root = dir.join("character");
        let json = std::fs::read_to_string(&out).expect("the converter's JSON");
        crate::character_hub::import_pcg_json(&json, &root, "favored-import", SAVED_AT, "0.0.0-test").expect("the import runs");
        let custom = crate::character_custom::load_character_custom_at_root(&root).expect("custom.json");
        let imported: Vec<(&str, i32)> = custom.grants.iter().map(|g| (g.target.as_str(), g.value)).collect();
        assert_eq!(imported, [("hit_points", 3)], "the import's own grant");
        let with_grant = sheet_row(&root, "hit_points.max").expect("hit points");

        add_ability_selection_at_root(&root, "favored_class", FIGHTER, SAVED_AT).expect("favored Fighter");
        let listed = list_ability_options_at_root(&root, "favored_class").expect("options");
        let row = |field: &str| listed.budget.iter().find(|r| r.id == format!("abilities.budget.favored_class.favored_class_bonus.{field}")).map(|r| r.value);
        assert_eq!((row("granted"), row("spent"), row("remaining")), (Some(3), Some(3), Some(0)), "{:?}", listed.budget);
        let refusal = add_ability_selection_at_root(&root, "favored_class", BONUS_HIT_POINT, SAVED_AT).expect_err("the import already took levels 1-3");
        assert!(refusal.contains("favored_class_bonus pool"), "{refusal}");
        assert_eq!(sheet_row(&root, "hit_points.max"), Some(with_grant), "the imported +3 counted once");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A saved Starfinder operative of `level`, a human with nothing picked.
    fn operative_root(label: &str, level: u8) -> std::path::PathBuf {
        use crate::sf_adapter::{tests::{envelope, seed_input}, STARFINDER_RULE_SYSTEM_ID};
        let root = std::env::temp_dir().join(format!("codex-abilities-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let input = seed_input(("operative", level, "human"), [10, 16, 12, 14, 10, 10], &[], &[], "second_skin", &[], Vec::new());
        SavedCharacterStore::save(&envelope(label, STARFINDER_RULE_SYSTEM_ID, input), &root).expect("saves");
        root
    }

    /// E6.2: the sub-tab's command reads a Starfinder character under its own game system. An operative gets its
    /// first exploit at 2nd level (the package's `operative_class_feature_operative_exploit` pool line), so the
    /// Class Features budget grants one there and none at 1st; the pool lists the package's exploits, each with its gate. A sub-tab
    /// Starfinder has no rule for is refused by name.
    #[test]
    fn abilities_class_features_a_starfinder_operative_2_reads_one_exploit_through_the_same_command() {
        let row = |rows: &[ExplanationDto], field: &str| rows.iter().find(|r| r.id == format!("abilities.budget.class_features.operative_exploit.{field}")).map(|r| r.value);
        let first = operative_root("sf-operative-1", 1);
        assert_eq!(row(&list_ability_options_at_root(&first, "class_features").expect("options at 1st").budget, "granted"), None);

        let root = operative_root("sf-operative-2", 2);
        let listed = list_ability_options_at_root(&root, "class_features").expect("options at 2nd");
        assert_eq!(row(&listed.budget, "granted"), Some(1), "{:?}", listed.budget);
        assert_eq!(row(&listed.budget, "remaining"), Some(1));
        let exploits: Vec<&AbilityOptionDto> = listed.options.iter().filter(|o| o.pool == "operative_exploit").collect();
        assert!(exploits.iter().all(|o| o.id.contains(":ability:operative_exploit_")), "every option is an exploit record: {:?}", exploits.iter().map(|o| &o.id).collect::<Vec<_>>());
        assert!(exploits.iter().any(|o| o.id == "operative_exploit:core:ability:operative_exploit_alien_archive" && o.qualified));
        // An exploit the book gives at a later level is listed with its own gate unmet.
        let later: Vec<&&AbilityOptionDto> = exploits.iter().filter(|o| !o.qualified).collect();
        assert!(!later.is_empty() && later.iter().all(|o| !o.unmet.is_empty()), "{later:?}");
        assert!(listed.selected.is_empty());

        // A Starfinder save holds a pick as a record: the exploit held is the pool's pick, charged and selected.
        const ALIEN_ARCHIVE: &str = "core:ability:operative_exploit_alien_archive";
        let mut envelope = SavedCharacterStore::load(&root).expect("loads");
        envelope.character_input.chosen.selected_feats.push(ALIEN_ARCHIVE.to_owned());
        SavedCharacterStore::save(&envelope, &root).expect("saves the held exploit");
        let held = list_ability_options_at_root(&root, "class_features").expect("options with the exploit held");
        assert_eq!((row(&held.budget, "spent"), row(&held.budget, "remaining")), (Some(1), Some(0)));
        assert!(held.selected.contains(&format!("operative_exploit:{ALIEN_ARCHIVE}")), "{:?}", held.selected);

        let refused = list_ability_options_at_root(&root, "traits").expect_err("Starfinder has no traits");
        assert!(refused.contains("starfinder-1e") && refused.contains("traits"), "{refused}");
        for root in [first, root] {
            let _ = std::fs::remove_dir_all(root);
        }
    }

    /// A Starfinder pool pick is added and removed through the Abilities sub-tab: the record is saved as a held
    /// record, the pool's count refuses one more, an option whose gate leaves the character out is refused, the Custom
    /// tab's `ability_pool:class_features` add (the Pathfinder shape) makes room for one more, and a removed pick frees
    /// its room. A refusal saves nothing.
    #[test]
    fn abilities_class_features_a_starfinder_exploit_is_added_up_to_its_count_and_gate_and_removed() {
        const ALIEN_ARCHIVE: &str = "operative_exploit:core:ability:operative_exploit_alien_archive";
        let root = operative_root("sf-operative-add", 2);
        let feats = |root: &Path| SavedCharacterStore::load(root).expect("reloads").character_input.chosen.selected_feats;
        let listed = list_ability_options_at_root(&root, "class_features").expect("options");
        let exploits: Vec<&AbilityOptionDto> = listed.options.iter().filter(|o| o.pool == "operative_exploit").collect();
        let gated = exploits.iter().find(|o| !o.qualified).expect("an exploit with its gate unmet");
        let second = exploits.iter().find(|o| o.qualified && o.id != ALIEN_ARCHIVE).expect("a second open exploit");

        let before = SavedCharacterStore::load(&root).expect("loads");
        let refused = add_ability_selection_at_root(&root, "class_features", &gated.id, SAVED_AT).expect_err("its gate leaves the operative out");
        assert!(refused.contains("cannot be taken"), "{refused}");
        assert_eq!(SavedCharacterStore::load(&root).expect("reloads"), before);
        let refused = add_ability_selection_at_root(&root, "traits", ALIEN_ARCHIVE, SAVED_AT).expect_err("Starfinder has no traits");
        assert!(refused.contains("traits"), "{refused}");

        let saved = add_ability_selection_at_root(&root, "class_features", ALIEN_ARCHIVE, SAVED_AT).expect("the first exploit");
        assert!(matches!(saved, CreateCharacterResponse::Saved { .. }), "{saved:?}");
        assert!(feats(&root).iter().any(|f| f == "core:ability:operative_exploit_alien_archive"), "{:?}", feats(&root));
        assert!(list_ability_options_at_root(&root, "class_features").expect("options").selected.iter().any(|id| id == ALIEN_ARCHIVE));
        let after_one = SavedCharacterStore::load(&root).expect("loads");
        let refused = add_ability_selection_at_root(&root, "class_features", &second.id, SAVED_AT).expect_err("the pool of one is full");
        assert!(refused.contains("No room in the operative_exploit pool"), "{refused}");
        assert_eq!(SavedCharacterStore::load(&root).expect("reloads"), after_one);

        let mut custom = crate::character_custom::load_character_custom_at_root(&root).expect("custom");
        custom.grants.push(crate::character_custom::CustomGrantDto {
            id: "gm-exploit".to_owned(),
            label: "Campaign exploit".to_owned(),
            target: "ability_pool:class_features".to_owned(),
            value: 1,
            reason: "the GM gives one".to_owned(),
        });
        crate::character_custom::save_character_custom_at_root(&root, &custom, SAVED_AT).expect("a +1 pick grant saves");
        add_ability_selection_at_root(&root, "class_features", &second.id, SAVED_AT).expect("the Custom add makes room");
        assert_eq!(feats(&root).iter().filter(|f| f.contains(":ability:operative_exploit_")).count(), 2);

        remove_ability_selection_at_root(&root, "class_features", ALIEN_ARCHIVE, SAVED_AT).expect("removes the first");
        assert!(!feats(&root).iter().any(|f| f == "core:ability:operative_exploit_alien_archive"), "{:?}", feats(&root));
        let refused = remove_ability_selection_at_root(&root, "class_features", ALIEN_ARCHIVE, SAVED_AT).expect_err("no longer held");
        assert!(refused.contains("does not hold"), "{refused}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// E6.2: a Starfinder character saved by its creation flow holds its picks as records and chosen options, and
    /// the budget charges each to its pool. The soldier's fighting style (an option chosen under its chooser) and
    /// the human's +2 (the pool's own record) leave nothing; the mystic's two skill bonuses fill a pool of 2; the
    /// envoy's expertise skill, which creation does not ask for, is still to pick.
    #[test]
    fn abilities_class_features_a_starfinder_character_made_by_creation_has_its_choices_charged_to_their_pools() {
        let made = |seed: &str| {
            let root = std::env::temp_dir().join(format!("codex-abilities-made-{seed}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            crate::sf_level_up::tests::create_seed(seed, &root);
            let listed = list_ability_options_at_root(&root, "class_features").expect("options");
            let _ = std::fs::remove_dir_all(&root);
            listed
        };
        let pool = |listed: &AbilityOptionsDto, pool: &str| {
            let row = |field: &str| listed.budget.iter().find(|r| r.id == format!("abilities.budget.class_features.{pool}.{field}")).map(|r| r.value);
            (row("granted"), row("spent"), row("remaining"))
        };
        let soldier = made("SF-Soldier-3");
        assert_eq!(pool(&soldier, "primary_fighting_style"), (Some(1), Some(1), Some(0)));
        assert_eq!(pool(&soldier, "2_racial_stat_bonus"), (Some(1), Some(1), Some(0)));
        assert!(soldier.selected.iter().any(|id| id == "primary_fighting_style:core:ability:primary_fighting_style_sharpshoot"), "{:?}", soldier.selected);
        assert_eq!(pool(&made("SF-Mystic-5"), "2_racial_bonus_to_skill"), (Some(2), Some(2), Some(0)));
        assert_eq!(pool(&made("SF-Envoy-3"), "skill_expertise"), (Some(1), Some(0), Some(1)));
    }
}
