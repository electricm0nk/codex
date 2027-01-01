//! A pack character (technical-design §7.7, decisions.md D-13): made by the pack's build steps,
//! computed by the formula-sheet engine, saved as one file `pack-characters/<character_id>.json`
//! in the app's data folder. The save names the pack in `game_system` and carries
//! `pack: {id, version, rules_version}`. A pack character is kept apart from the characters root,
//! so no earlier save is read or written by this module (R-9). On load the character follows the
//! newest stored pack (decisions.md §4.2): a record it names that the pack no longer has becomes a
//! warning row on that line, never a crash.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::Manager;

use codex::campaign::folder;
use formula_sheet::{Character, Row};

use super::{form, store};
use crate::print::layout::pack as pack_layout;
use crate::print::model::SheetDocument;
use crate::print::{render_document_pdf, write_rendered_pdf, PrintRequest, RenderedSheet, SavedSheetPdf};

const CHARACTERS_DIR: &str = "pack-characters";
/// The pack-character file's own version; a later change of its shape raises it.
const PACK_CHARACTER_SCHEMA_VERSION: u16 = 1;

/// The pack a character was saved with (D-13).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackRef {
    pub id: String,
    pub version: String,
    pub rules_version: String,
}

/// What the player chose: each ability's value, the records picked at each pick list (and bought
/// at a `kit_or_money` piece) by the piece's name, each track's current side, and each text box.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choices {
    pub abilities: BTreeMap<String, i64>,
    pub picks: BTreeMap<String, Vec<String>>,
    pub track_current: BTreeMap<String, i64>,
    pub texts: BTreeMap<String, String>,
}

/// The saved pack character: the file's content and the commands' character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackCharacter {
    pub schema_version: u16,
    pub character_id: String,
    pub display_label: String,
    /// Unix seconds of the last save; 0 before the first.
    pub saved_at: u64,
    /// The pack id (D-13).
    pub game_system: String,
    pub pack: PackRef,
    pub choices: Choices,
}

/// One build step's answers. `method` names the value piece used when a step offers two or more
/// (build-steps.md "Values: one method of several"); `values` are by target name; `picks` and
/// `texts` by piece name. A `kit_or_money` piece is answered by `texts[piece] = "kit"`, or by the
/// records bought in `picks[piece]`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StepAnswer {
    pub method: Option<String>,
    pub values: BTreeMap<String, i64>,
    pub picks: BTreeMap<String, Vec<String>>,
    pub texts: BTreeMap<String, String>,
}

/// A character with its explanation rows (missing-record warning rows last) and one line per
/// value the engine could not compute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PackView {
    pub character: PackCharacter,
    pub rows: Vec<Row>,
    pub errors: Vec<String>,
}

/// A loaded pack's records, its members (the layout and images the print reads), its manifest's
/// `{id, version, rules_version}` and name, and its sheet's foot line.
struct LoadedPack {
    records: Vec<Value>,
    members: BTreeMap<String, Vec<u8>>,
    pack: PackRef,
    name: String,
    foot: String,
}

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

/// Every record of the pack: each top-level `<kind>.json` member but the manifest (the checker's
/// record members).
fn records_of(pack: &codex_pack::Pack) -> Vec<Value> {
    pack.members
        .iter()
        .filter(|(m, _)| m.as_str() != codex_pack::MANIFEST && !m.contains('/') && m.ends_with(".json"))
        .filter_map(|(_, b)| serde_json::from_slice::<Value>(b).ok())
        .flat_map(|v| v.as_array().cloned().unwrap_or_default())
        .collect()
}

fn load_pack(app_data_dir: &Path, pack_id: &str) -> Result<LoadedPack, Vec<String>> {
    let pack = store::load(app_data_dir, pack_id)?;
    let manifest = codex_pack::check_manifest(&pack).map_err(|errors| errors.iter().map(ToString::to_string).collect::<Vec<_>>())?;
    let text = |field: &str| str_of(&manifest, field).unwrap_or_default().to_string();
    Ok(LoadedPack {
        records: records_of(&pack),
        pack: PackRef { id: text("pack_id"), version: text("version"), rules_version: text("rules_version") },
        name: text("name"),
        foot: crate::print::layout::pack::foot_line(&manifest),
        members: pack.members,
    })
}

/// The record names a piece's `from` or `targets` names: every record of a kind, or the records
/// pointed at that the pack has.
fn source_names<'a>(records: &'a [Value], source: Option<&Value>) -> Vec<&'a str> {
    let has = |kind: &str, name: Option<&str>| {
        records
            .iter()
            .filter(move |r| str_of(r, "kind") == Some(kind) && name.is_none_or(|n| str_of(r, "name") == Some(n)))
            .filter_map(|r| str_of(r, "name"))
            .collect::<Vec<_>>()
    };
    match source {
        Some(Value::Array(pointers)) => pointers.iter().flat_map(|p| str_of(p, "kind").map(|k| has(k, str_of(p, "name"))).unwrap_or_default()).collect(),
        Some(s) => str_of(s, "kind").map(|k| has(k, None)).unwrap_or_default(),
        None => vec![],
    }
}

fn steps(records: &[Value]) -> impl Iterator<Item = &Value> {
    records.iter().filter(|r| str_of(r, "kind") == Some("creation_step"))
}

fn pieces(step: &Value) -> impl Iterator<Item = &Value> {
    step.get("pieces").and_then(Value::as_array).into_iter().flatten()
}

fn int(v: Option<&Value>) -> Option<i64> {
    v.and_then(Value::as_f64).map(|f| f as i64)
}

/// A point-buy value's cost: the `cost` table's row for the value (first column the value, second
/// the points), or each step above `range.min` costs 1.
fn point_cost(records: &[Value], piece: &Value, value: i64) -> Option<i64> {
    let min = int(piece.pointer("/range/min")).unwrap_or(0);
    let Some(cost) = piece.get("cost") else { return Some(value - min) };
    let table = records.iter().find(|r| str_of(r, "kind") == str_of(cost, "kind") && str_of(r, "name") == str_of(cost, "name"))?;
    table.get("rows")?.as_array()?.iter().find(|row| int(row.get(0)) == Some(value)).and_then(|row| int(row.get(1)))
}

/// The pack's build steps in `order`, for the build screens (technical-design §7.8). Each piece is
/// as the pack gives it, plus what its screen offers: `options`, the record names its `from` or
/// `targets` names; a `point_buy`'s `costs`, `[value, points]` for each value of its range that the
/// cost rule prices; a `kit_or_money`'s `shop`, every record with a price as `{kind, name, price}`.
pub fn build_steps(records: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = steps(records).cloned().collect();
    out.sort_by_key(|s| int(s.get("order")));
    for piece in out.iter_mut().filter_map(|s| s.get_mut("pieces").and_then(Value::as_array_mut)).flatten() {
        let given = piece.clone();
        let Some(fields) = piece.as_object_mut() else { continue };
        fields.insert("options".into(), source_names(records, given.get("from").or_else(|| given.get("targets"))).into());
        match str_of(&given, "piece") {
            Some("point_buy") => {
                let (min, max) = (int(given.pointer("/range/min")).unwrap_or(0), int(given.pointer("/range/max")).unwrap_or(0));
                let costs: Vec<Value> = (min..=max).filter_map(|v| point_cost(records, &given, v).map(|c| serde_json::json!([v, c]))).collect();
                fields.insert("costs".into(), costs.into());
            }
            Some("kit_or_money") => {
                let shop: Vec<Value> = records
                    .iter()
                    .filter_map(|r| Some(serde_json::json!({"kind": str_of(r, "kind")?, "name": str_of(r, "name")?, "price": r.get("price").filter(|p| p.is_number())?})))
                    .collect();
                fields.insert("shop".into(), shop.into());
            }
            _ => {}
        }
    }
    out
}

/// Applies one build step's answers to `choices`: every pick list (but an optional one left
/// empty), one value method and every `kit_or_money` piece must be answered, each within what
/// the pack allows. Returns every refusal, not the first; on any, `choices` is unchanged.
pub fn apply_step(records: &[Value], choices: &Choices, step_name: &str, answer: &StepAnswer) -> Result<Choices, Vec<String>> {
    let Some(step) = steps(records).find(|s| str_of(s, "name") == Some(step_name)) else {
        return Err(vec![format!("{step_name}: the pack has no build step of that name.")]);
    };
    let mut out = choices.clone();
    let mut errors = vec![];
    let value_pieces: Vec<&Value> = pieces(step).filter(|p| matches!(str_of(p, "piece"), Some("point_buy" | "array_assignment" | "rolled_value"))).collect();
    let method = match (&answer.method, value_pieces.as_slice()) {
        (Some(m), _) => value_pieces.iter().find(|p| str_of(p, "name") == Some(m.as_str())).copied().or_else(|| {
            errors.push(format!("{step_name}: {m} is not a value method of this step."));
            None
        }),
        (None, [only]) => Some(*only),
        (None, []) => None,
        (None, _) => {
            errors.push(format!("{step_name}: name the value method used."));
            None
        }
    };
    for piece in pieces(step) {
        let (Some(kind), Some(name)) = (str_of(piece, "piece"), str_of(piece, "name")) else { continue };
        let at = format!("{step_name}: {name}");
        match kind {
            "text_box" => {
                if let Some(text) = answer.texts.get(name) {
                    out.texts.insert(name.to_string(), text.clone());
                }
            }
            "pick_list" => {
                let chosen = answer.picks.get(name).cloned().unwrap_or_default();
                let count = int(piece.get("count")).unwrap_or(1) as usize;
                let optional = piece.get("optional").and_then(Value::as_bool).unwrap_or(false);
                if chosen.len() != count && !(optional && chosen.is_empty()) {
                    errors.push(format!("{at}: pick {count}, not {}.", chosen.len()));
                }
                let offered = source_names(records, piece.get("from"));
                errors.extend(chosen.iter().filter(|c| !offered.contains(&c.as_str())).map(|c| format!("{at}: {c} is not on this list.")));
                out.picks.insert(name.to_string(), chosen);
            }
            "kit_or_money" => match (answer.texts.get(name).map(String::as_str), answer.picks.get(name)) {
                (Some("kit"), None) => {
                    out.texts.insert(name.to_string(), "kit".to_string());
                    out.picks.remove(name);
                }
                (None, Some(bought)) => {
                    let money = piece.get("money");
                    let mut spent = 0.0;
                    let mut per_kind: BTreeMap<&str, i64> = BTreeMap::new();
                    for b in bought {
                        match records.iter().find(|r| str_of(r, "name") == Some(b.as_str()) && r.get("price").is_some()) {
                            Some(r) => {
                                spent += r.get("price").and_then(Value::as_f64).unwrap_or(0.0);
                                *per_kind.entry(str_of(r, "kind").unwrap_or_default()).or_default() += 1;
                            }
                            None => errors.push(format!("{at}: {b} is no record with a price.")),
                        }
                    }
                    let amount = money.and_then(|m| m.get("amount")).and_then(Value::as_f64).unwrap_or(0.0);
                    if spent > amount {
                        errors.push(format!("{at}: costs {spent}, over the {amount} to spend."));
                    }
                    for limit in money.and_then(|m| m.get("buys")).and_then(Value::as_array).into_iter().flatten() {
                        let (Some(k), Some(most)) = (str_of(limit, "kind"), int(limit.get("count"))) else { continue };
                        if per_kind.get(k).copied().unwrap_or(0) > most {
                            errors.push(format!("{at}: buys more than {most} of {k}."));
                        }
                    }
                    out.texts.remove(name);
                    out.picks.insert(name.to_string(), bought.clone());
                }
                _ => errors.push(format!("{at}: take the kit or buy with the money, one of the two.")),
            },
            _ => {}
        }
    }
    if let Some(piece) = method {
        let name = str_of(piece, "name").unwrap_or_default();
        let at = format!("{step_name}: {name}");
        let targets = source_names(records, piece.get("targets"));
        let (min, max) = (int(piece.pointer("/range/min")), int(piece.pointer("/range/max")));
        for (target, value) in &answer.values {
            if !targets.contains(&target.as_str()) {
                errors.push(format!("{at}: {target} is not a target of this method."));
            }
            if min.is_some_and(|m| *value < m) || max.is_some_and(|m| *value > m) {
                errors.push(format!("{at}: {target} {value} is outside {}..{}.", min.unwrap_or(i64::MIN), max.unwrap_or(i64::MAX)));
            }
        }
        match str_of(piece, "piece") {
            Some("point_buy") => {
                errors.extend(targets.iter().filter(|t| !answer.values.contains_key(**t)).map(|t| format!("{at}: {t} has no value.")));
                let points = int(piece.get("points")).unwrap_or(0);
                let costs: Option<Vec<i64>> = answer.values.values().map(|v| point_cost(records, piece, *v)).collect();
                match costs.map(|c| c.iter().sum::<i64>()) {
                    Some(spent) if spent > points => errors.push(format!("{at}: spends {spent} points, over the {points}.")),
                    Some(_) => {}
                    None => errors.push(format!("{at}: a value has no cost in the cost table.")),
                }
            }
            Some("array_assignment") => {
                let mut given: Vec<i64> = answer.values.values().copied().collect();
                let mut fixed: Vec<i64> = piece.get("values").and_then(Value::as_array).into_iter().flatten().filter_map(|v| int(Some(v))).collect();
                given.sort_unstable();
                fixed.sort_unstable();
                if given != fixed {
                    errors.push(format!("{at}: place each of the values {fixed:?} once."));
                }
            }
            _ => {
                let count = int(piece.get("count")).unwrap_or(1) as usize;
                if answer.values.len() != count {
                    errors.push(format!("{at}: type {count} values, not {}.", answer.values.len()));
                }
            }
        }
        out.abilities.extend(answer.values.clone());
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}

/// The character's rows from the pack. A record the character names that the pack lacks (a picked
/// record, an ability, a track) is left out of the engine's input and becomes a warning row on its
/// line: id `<line>.warning.<n>`, value `warning`.
pub fn compute(records: &[Value], pack_label: &str, choices: &Choices) -> (Vec<Row>, Vec<String>) {
    let named = |kind: &str, name: &str| records.iter().any(|r| str_of(r, "kind") == Some(kind) && str_of(r, "name") == Some(name));
    let mut warnings: Vec<Row> = vec![];
    let mut warn = |line: &str, missing: &str| {
        let n = warnings.iter().filter(|w| w.id.starts_with(&format!("{line}.warning."))).count() + 1;
        warnings.push(Row {
            id: format!("{line}.warning.{n}"),
            label: format!("{missing} is not in {pack_label}"),
            value: "warning".to_string(),
            parts: vec![],
        });
    };
    let mut character = Character::default();
    for (ability, value) in &choices.abilities {
        if named("ability", ability) {
            character.abilities.insert(ability.clone(), *value);
        } else {
            warn(ability, ability);
        }
    }
    for (track, value) in &choices.track_current {
        if named("track", track) {
            character.track_current.insert(track.clone(), *value);
        } else {
            warn(track, track);
        }
    }
    let list_pieces: Vec<&Value> = steps(records).flat_map(pieces).filter(|p| matches!(str_of(p, "piece"), Some("pick_list" | "kit_or_money"))).collect();
    for (list, chosen) in &choices.picks {
        let piece = list_pieces.iter().find(|p| str_of(p, "name") == Some(list.as_str()));
        let mut kept = vec![];
        for c in chosen {
            let found = match piece {
                Some(p) if str_of(p, "piece") == Some("pick_list") => source_names(records, p.get("from")).contains(&c.as_str()),
                Some(_) => records.iter().any(|r| str_of(r, "name") == Some(c.as_str())),
                None => false,
            };
            if found {
                kept.push(c.clone());
            } else {
                warn(list, c);
            }
        }
        character.picks.insert(list.clone(), kept);
    }
    let sheet = formula_sheet::pack_rows(records, &character);
    let mut rows = sheet.rows;
    rows.extend(warnings);
    (rows, sheet.errors)
}

fn view(loaded: &LoadedPack, character: PackCharacter) -> PackView {
    let (rows, errors) = compute(&loaded.records, &format!("{} {}", loaded.name, loaded.pack.version), &character.choices);
    PackView { character, rows, errors }
}

fn characters_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(CHARACTERS_DIR)
}

/// A character id never reaches a path unless it is lowercase letters, digits and dashes.
fn character_path(app_data_dir: &Path, character_id: &str) -> Result<PathBuf, Vec<String>> {
    let b = character_id.as_bytes();
    let ok = (1..=64).contains(&b.len()) && b[0] != b'-' && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-');
    ok.then(|| characters_dir(app_data_dir).join(format!("{character_id}.json"))).ok_or_else(|| vec![format!("`{character_id}` is not a character id.")])
}

/// A new character of a stored pack that passes the checker, with no choices yet.
pub fn new_character(app_data_dir: &Path, pack_id: &str) -> Result<PackView, Vec<String>> {
    let loaded = load_pack(app_data_dir, pack_id)?;
    let character = PackCharacter {
        schema_version: PACK_CHARACTER_SCHEMA_VERSION,
        character_id: uuid::Uuid::new_v4().to_string(),
        display_label: String::new(),
        saved_at: 0,
        game_system: loaded.pack.id.clone(),
        pack: loaded.pack.clone(),
        choices: Choices::default(),
    };
    Ok(view(&loaded, character))
}

pub fn apply_character_step(app_data_dir: &Path, mut character: PackCharacter, step: &str, answer: &StepAnswer) -> Result<PackView, Vec<String>> {
    let loaded = load_pack(app_data_dir, &character.game_system)?;
    character.choices = apply_step(&loaded.records, &character.choices, step, answer)?;
    Ok(view(&loaded, character))
}

pub fn compute_character(app_data_dir: &Path, character: PackCharacter) -> Result<PackView, Vec<String>> {
    let loaded = load_pack(app_data_dir, &character.game_system)?;
    Ok(view(&loaded, character))
}

/// Saves the character as `pack-characters/<character_id>.json`, stamped with the stored pack's
/// `{id, version, rules_version}` and the time.
pub fn save_character(app_data_dir: &Path, mut character: PackCharacter) -> Result<PackView, Vec<String>> {
    let path = character_path(app_data_dir, &character.character_id)?;
    let loaded = load_pack(app_data_dir, &character.game_system)?;
    character.schema_version = PACK_CHARACTER_SCHEMA_VERSION;
    character.pack = loaded.pack.clone();
    character.saved_at = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let json = serde_json::to_vec_pretty(&character).map_err(|err| vec![err.to_string()])?;
    fs::create_dir_all(characters_dir(app_data_dir)).map_err(|err| vec![format!("{}: {err}", characters_dir(app_data_dir).display())])?;
    folder::write_atomic(&path, &json).map_err(|err| vec![err.message])?;
    Ok(view(&loaded, character))
}

/// Loads a saved character against the newest stored copy of its pack (decisions.md §4.2).
pub fn load_character(app_data_dir: &Path, character_id: &str) -> Result<PackView, Vec<String>> {
    let path = character_path(app_data_dir, character_id)?;
    let bytes = fs::read(&path).map_err(|err| vec![format!("{}: {err}", path.display())])?;
    let character: PackCharacter = serde_json::from_slice(&bytes).map_err(|err| vec![format!("{}: {err}", path.display())])?;
    if character.schema_version > PACK_CHARACTER_SCHEMA_VERSION {
        return Err(vec![format!("{}: saved by a newer app (version {}). Update the app.", path.display(), character.schema_version)]);
    }
    compute_character(app_data_dir, character)
}

/// Deletes a saved character's one file. An id with no saved file is refused, so a screen never
/// reports a delete that removed nothing.
pub fn delete_character(app_data_dir: &Path, character_id: &str) -> Result<(), Vec<String>> {
    let path = character_path(app_data_dir, character_id)?;
    fs::remove_file(&path).map_err(|err| match err.kind() {
        std::io::ErrorKind::NotFound => vec![format!("No saved character `{character_id}`.")],
        _ => vec![format!("{}: {err}", path.display())],
    })
}

/// A saved character copied under a new id, labelled `<label> (Copy)`.
pub fn clone_character(app_data_dir: &Path, character_id: &str) -> Result<PackView, Vec<String>> {
    let source = load_character(app_data_dir, character_id)?;
    let mut copy = source.character;
    copy.display_label = format!("{} (Copy)", print_label(&copy, &load_pack(app_data_dir, &copy.game_system)?.name));
    copy.character_id = uuid::Uuid::new_v4().to_string();
    save_character(app_data_dir, copy)
}

/// Writes a saved character's file content to `file_path` (the shape `import_character` reads).
pub fn export_character(app_data_dir: &Path, character_id: &str, file_path: &Path) -> Result<(), Vec<String>> {
    let character = load_character(app_data_dir, character_id)?.character;
    let json = serde_json::to_vec_pretty(&character).map_err(|err| vec![err.to_string()])?;
    fs::write(file_path, json).map_err(|err| vec![format!("{}: {err}", file_path.display())])
}

/// What `import_character` found in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind")]
pub enum PackImport {
    Imported { view: PackView },
    /// The file is JSON but not a pack character (a core export file): the caller tries the core import.
    NotPackCharacter,
}

/// Imports a pack character file under a fresh id. A pack that is not stored is refused with the
/// lines the pack store gives, and nothing is saved.
pub fn import_character(app_data_dir: &Path, file_path: &Path) -> Result<PackImport, Vec<String>> {
    let bytes = fs::read(file_path).map_err(|err| vec![format!("{}: {err}", file_path.display())])?;
    let value: Value = serde_json::from_slice(&bytes).map_err(|err| vec![format!("{}: {err}", file_path.display())])?;
    if value.get("game_system").is_none() || value.get("choices").is_none() {
        return Ok(PackImport::NotPackCharacter);
    }
    let mut character: PackCharacter = serde_json::from_value(value).map_err(|err| vec![format!("{}: {err}", file_path.display())])?;
    if character.schema_version > PACK_CHARACTER_SCHEMA_VERSION {
        return Err(vec![format!("{}: saved by a newer app (version {}). Update the app.", file_path.display(), character.schema_version)]);
    }
    character.character_id = uuid::Uuid::new_v4().to_string();
    save_character(app_data_dir, character).map(|view| PackImport::Imported { view })
}

/// The title a character's printed sheet carries: its label, or `<pack name> character`.
fn print_label(character: &PackCharacter, pack_name: &str) -> String {
    if character.display_label.is_empty() { format!("{pack_name} character") } else { character.display_label.clone() }
}

/// One saved character of a pack, as the list to open it again shows it; `saved_at_ms` (Unix
/// milliseconds, as a screen's clock reads them) tells apart characters that print under the same label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SavedPackCharacter {
    pub character_id: String,
    pub label: String,
    pub pack_version: String,
    pub saved_at_ms: u64,
}

/// The saved characters of a stored pack, newest first. A file that does not read as a pack
/// character is left out of the list (it is not deleted).
pub fn list_characters(app_data_dir: &Path, pack_id: &str) -> Result<Vec<SavedPackCharacter>, Vec<String>> {
    let loaded = load_pack(app_data_dir, pack_id)?;
    let dir = characters_dir(app_data_dir);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(err) => return Err(vec![format!("{}: {err}", dir.display())]),
    };
    let mut saved: Vec<PackCharacter> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| serde_json::from_slice::<PackCharacter>(&fs::read(p).ok()?).ok())
        .filter(|c| c.game_system == pack_id)
        .collect();
    saved.sort_by(|a, b| b.saved_at.cmp(&a.saved_at).then_with(|| a.character_id.cmp(&b.character_id)));
    Ok(saved
        .iter()
        .map(|c| SavedPackCharacter {
            character_id: c.character_id.clone(),
            label: print_label(c, &loaded.name),
            pack_version: c.pack.version.clone(),
            saved_at_ms: c.saved_at.saturating_mul(1000),
        })
        .collect())
}

/// A saved character's printed sheet, laid out by its pack's layout (technical-design §7.9), and the
/// foot line every page prints: the pack's name, version, maker and licence.
pub fn print_document(app_data_dir: &Path, character_id: &str, request: &PrintRequest) -> Result<(SheetDocument, String), Vec<String>> {
    let PackView { character, rows, .. } = load_character(app_data_dir, character_id)?;
    let loaded = load_pack(app_data_dir, &character.game_system)?;
    Ok((sheet_document(&character, &rows, &loaded, request)?, loaded.foot))
}

fn sheet_document(character: &PackCharacter, rows: &[Row], loaded: &LoadedPack, request: &PrintRequest) -> Result<SheetDocument, Vec<String>> {
    let sheet = pack_layout::PackSheet {
        title: print_label(character, &loaded.name),
        paper: request.paper.typst_name(),
        rows,
        picks: &character.choices.picks,
        records: &loaded.records,
        members: &loaded.members,
    };
    pack_layout::layout(&sheet).map_err(|err| vec![err])
}

/// What the sheet tab reads beside a character's rows (technical-design §7.9): the pack's layout,
/// as the print reads it, and each record a `list` piece's kinds or a `rule_text` piece names, as
/// `{kind, name, text}`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SheetInputs {
    pub layout: Option<Value>,
    pub records: Vec<Value>,
}

pub fn sheet_inputs(app_data_dir: &Path, pack_id: &str) -> Result<SheetInputs, Vec<String>> {
    let loaded = load_pack(app_data_dir, pack_id)?;
    let Some(bytes) = loaded.members.get(pack_layout::LAYOUT_MEMBER) else { return Ok(SheetInputs { layout: None, records: vec![] }) };
    let layout: Value = serde_json::from_slice(bytes).map_err(|err| vec![format!("{}: {err}", pack_layout::LAYOUT_MEMBER)])?;
    let all_pieces: Vec<&Value> = layout.get("pages").and_then(Value::as_array).into_iter().flatten().flat_map(pieces).collect();
    let named = |r: &Value| {
        all_pieces.iter().any(|p| match str_of(p, "piece") {
            Some("list") => p.get("kinds").and_then(Value::as_array).is_some_and(|k| k.iter().any(|k| k.as_str() == str_of(r, "kind"))),
            Some("rule_text") => str_of(r, "kind") == p.pointer("/record/kind").and_then(Value::as_str) && str_of(r, "name") == p.pointer("/record/name").and_then(Value::as_str),
            _ => false,
        })
    };
    let records = loaded
        .records
        .iter()
        .filter(|r| named(r))
        .map(|r| serde_json::json!({"kind": r.get("kind"), "name": r.get("name"), "text": r.get("text")}))
        .collect();
    Ok(SheetInputs { layout: Some(layout), records })
}

/// A saved character's sheet as a PDF: the pack's sheet form filled from the engine rows when the
/// pack has one (docs/packs/sheet-layout.md, "The sheet form"), else its layout through the shared
/// Typst frame.
pub fn render_pdf(app_data_dir: &Path, character_id: &str, request: &PrintRequest) -> Result<RenderedSheet, Vec<String>> {
    let PackView { character, rows, .. } = load_character(app_data_dir, character_id)?;
    let loaded = load_pack(app_data_dir, &character.game_system)?;
    if let Some(sheet_form) = loaded.members.get(codex_pack::FORM) {
        let map = loaded.members.get(codex_pack::FORM_MAP).map(|b| serde_json::from_slice::<Value>(b)).transpose().map_err(|err| vec![format!("{}: {err}", codex_pack::FORM_MAP)])?;
        let values = |target: &Value| form::field_text(target, &rows, &loaded.records, &character.choices.picks);
        let filled = form::fill(sheet_form, map.as_ref(), values, &loaded.foot).map_err(|err| vec![err])?;
        return Ok(RenderedSheet { pdf: filled.pdf, warnings: filled.warnings });
    }
    let document = sheet_document(&character, &rows, &loaded, request)?;
    render_document_pdf(&document, Some(&loaded.foot)).map_err(|err| vec![err])
}

fn app_data(app: &tauri::AppHandle) -> Result<PathBuf, Vec<String>> {
    app.path().app_data_dir().map_err(|err| vec![format!("could not resolve app data directory: {err}")])
}

/// A stored pack's build steps in order, each piece with what its screen offers (`build_steps`).
#[tauri::command]
pub fn pack_build_steps(app: tauri::AppHandle, pack_id: String) -> Result<Vec<Value>, Vec<String>> {
    Ok(build_steps(&load_pack(&app_data(&app)?, &pack_id)?.records))
}

#[tauri::command]
pub fn pack_new_character(app: tauri::AppHandle, pack_id: String) -> Result<PackView, Vec<String>> {
    new_character(&app_data(&app)?, &pack_id)
}

#[tauri::command]
pub fn pack_apply_step(app: tauri::AppHandle, character: PackCharacter, step: String, answer: StepAnswer) -> Result<PackView, Vec<String>> {
    apply_character_step(&app_data(&app)?, character, &step, &answer)
}

#[tauri::command]
pub fn pack_compute(app: tauri::AppHandle, character: PackCharacter) -> Result<PackView, Vec<String>> {
    compute_character(&app_data(&app)?, character)
}

#[tauri::command]
pub fn pack_save_character(app: tauri::AppHandle, character: PackCharacter) -> Result<PackView, Vec<String>> {
    save_character(&app_data(&app)?, character)
}

#[tauri::command]
pub fn pack_load_character(app: tauri::AppHandle, character_id: String) -> Result<PackView, Vec<String>> {
    load_character(&app_data(&app)?, &character_id)
}

/// Deletes a saved character (`delete_character`).
#[tauri::command]
pub fn pack_delete_character(app: tauri::AppHandle, character_id: String) -> Result<(), Vec<String>> {
    delete_character(&app_data(&app)?, &character_id)
}

/// Copies a saved character as `<label> (Copy)` (`clone_character`).
#[tauri::command]
pub fn pack_clone_character(app: tauri::AppHandle, character_id: String) -> Result<PackView, Vec<String>> {
    clone_character(&app_data(&app)?, &character_id)
}

/// Writes a saved character to the file the save dialog chose (`export_character`).
#[tauri::command]
pub fn pack_export_character(app: tauri::AppHandle, character_id: String, file_path: String) -> Result<(), Vec<String>> {
    export_character(&app_data(&app)?, &character_id, Path::new(&file_path))
}

/// Imports the file the open dialog chose (`import_character`).
#[tauri::command]
pub fn pack_import_character(app: tauri::AppHandle, file_path: String) -> Result<PackImport, Vec<String>> {
    import_character(&app_data(&app)?, Path::new(&file_path))
}

/// The saved characters of a stored pack, to open one again (`list_characters`).
#[tauri::command]
pub fn pack_list_characters(app: tauri::AppHandle, pack_id: String) -> Result<Vec<SavedPackCharacter>, Vec<String>> {
    list_characters(&app_data(&app)?, &pack_id)
}

/// The sheet tab's layout and records for a stored pack (`sheet_inputs`).
#[tauri::command]
pub fn pack_sheet_inputs(app: tauri::AppHandle, pack_id: String) -> Result<SheetInputs, Vec<String>> {
    sheet_inputs(&app_data(&app)?, &pack_id)
}

/// What `pack_print` prints: the character, the paper, and where to save the PDF; with no path the
/// PDF goes to the system temp folder (`codex-print/<character_id>.pdf`), as the Print sink does.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackPrintRequest {
    pub character_id: String,
    #[serde(default)]
    pub paper: crate::print::Paper,
    #[serde(default)]
    pub file_path: Option<String>,
}

/// Save PDF or Print for a pack character: writes the sheet, then opens it in the system's PDF viewer.
#[tauri::command]
pub fn pack_print(app: tauri::AppHandle, request: PackPrintRequest) -> Result<SavedSheetPdf, Vec<String>> {
    use tauri_plugin_opener::OpenerExt;
    let print = PrintRequest { paper: request.paper, ..PrintRequest::default() };
    let rendered = render_pdf(&app_data(&app)?, &request.character_id, &print)?;
    // `render_pdf` loaded the character, so its id is a plain character id and the file name stays in the folder.
    let target = match request.file_path {
        Some(path) => PathBuf::from(path),
        None => {
            let dir = std::env::temp_dir().join("codex-print");
            fs::create_dir_all(&dir).map_err(|err| vec![format!("{}: {err}", dir.display())])?;
            dir.join(format!("{}.pdf", request.character_id))
        }
    };
    let saved = write_rendered_pdf(rendered, &target).map_err(|err| vec![err])?;
    app.opener().open_path(saved.file_path.clone(), None::<&str>).map_err(|err| vec![format!("Made {}, but it could not be opened: {err}", saved.file_path)])?;
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packs::store::tests::{copy_tree, example_dir, scratch};
    use crate::packs::store::{SourceKind, store as store_pack};
    use std::collections::BTreeSet;

    fn expected() -> Value {
        serde_json::from_slice(&fs::read(example_dir().join("../example_expected_rows.json")).unwrap()).unwrap()
    }

    fn answer(values: &[(&str, i64)], picks: &[(&str, &[&str])], texts: &[(&str, &str)]) -> StepAnswer {
        StepAnswer {
            method: None,
            values: values.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            picks: picks.iter().map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect())).collect(),
            texts: texts.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        }
    }

    /// The example pack's sample character (docs/packs/example_expected_rows.json), made through
    /// both of the pack's build steps.
    fn sample(app: &Path) -> PackView {
        let new = new_character(app, "lantern-road").expect("a new character of a stored pack");
        let first = apply_character_step(app, new.character, "Who You Are", &answer(&[], &[("Calling", &["Lamplighter"])], &[("Name", "Wren")])).expect("step 1");
        apply_character_step(
            app,
            first.character,
            "Abilities and Gear",
            &answer(&[("Grit", 4), ("Wits", 3), ("Nerve", 4)], &[("Gear", &["Tin Lantern", "Coil of Rope"])], &[]),
        )
        .expect("step 2")
    }

    #[test]
    fn pack_character_saves_and_loads_with_its_pack_and_rows() {
        let app = scratch("character-save");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        let made = sample(&app);
        let want: Vec<Row> = serde_json::from_value(expected()["rows"].clone()).unwrap();
        assert_eq!((made.rows.clone(), made.errors.clone()), (want.clone(), vec![]));

        let saved = save_character(&app, made.character).expect("saves");
        let id = saved.character.character_id.clone();
        let file: Value = serde_json::from_slice(&fs::read(app.join(CHARACTERS_DIR).join(format!("{id}.json"))).unwrap()).unwrap();
        assert_eq!(file["game_system"], "lantern-road");
        assert_eq!(file["pack"], serde_json::json!({"id": "lantern-road", "version": "0.1.0", "rules_version": "1.1"}));
        assert_eq!(file["choices"]["texts"]["Name"], "Wren");
        assert!(!crate::character_hub::characters_root_from_app_data_dir(&app).exists(), "a pack character writes nothing in the characters root");

        let loaded = load_character(&app, &id).expect("loads");
        assert_eq!(loaded.character, saved.character);
        assert_eq!((loaded.rows, loaded.errors), (want, vec![]));
        assert!(load_character(&app, "../escape").is_err());
        assert!(load_character(&app, "absent").is_err());
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn pack_character_loads_after_its_pack_drops_a_record_with_a_warning_row() {
        let app = scratch("character-dropped");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        let id = save_character(&app, sample(&app).character).unwrap().character.character_id;

        // The pack's next version no longer has the Coil of Rope.
        let src = app.join("src");
        copy_tree(&example_dir(), &src);
        let items: Vec<Value> = serde_json::from_slice(&fs::read(src.join("item.json")).unwrap()).unwrap();
        let kept: Vec<&Value> = items.iter().filter(|i| i["name"] != "Coil of Rope").collect();
        fs::write(src.join("item.json"), serde_json::to_vec(&kept).unwrap()).unwrap();
        let mut manifest: Value = serde_json::from_slice(&fs::read(src.join("MANIFEST.json")).unwrap()).unwrap();
        manifest["kinds"]["item"] = kept.len().into();
        manifest["version"] = "0.2.0".into();
        fs::write(src.join("MANIFEST.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        store_pack(&app, &codex_pack::build(&src).unwrap(), SourceKind::File, None).expect("the smaller pack passes");

        let loaded = load_character(&app, &id).expect("loads, never a crash");
        let warning = loaded.rows.iter().find(|r| r.id == "Gear.warning.1").expect("a warning row on the Gear line");
        assert_eq!((warning.value.as_str(), warning.label.as_str()), ("warning", "Coil of Rope is not in Lantern Road 0.2.0"));
        assert_eq!(loaded.rows.iter().filter(|r| r.value == "warning").count(), 1);
        assert_eq!(loaded.errors, Vec::<String>::new());
        let used = loaded.rows.iter().find(|r| r.id == "Pack Frame.used").unwrap();
        assert_eq!(used.value, "1", "the rest still computes from the records the pack has");
        assert_eq!(loaded.character.pack.version, "0.1.0", "the save keeps the pack it was saved with until saved again");
        assert_eq!(save_character(&app, loaded.character).unwrap().character.pack.version, "0.2.0");
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn step_answers_the_pack_does_not_allow_are_refused() {
        let app = scratch("character-refuse");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        let new = new_character(&app, "lantern-road").unwrap().character;
        let refused = |step: &str, a: StepAnswer| apply_character_step(&app, new.clone(), step, &a).unwrap_err();

        assert_eq!(refused("No Such Step", StepAnswer::default()).len(), 1);
        let errors = refused("Who You Are", answer(&[], &[("Calling", &["Lamplighter", "Ferryman"])], &[]));
        assert!(errors.iter().any(|e| e.contains("pick 1, not 2")), "{errors:?}");
        let errors = refused("Who You Are", answer(&[], &[("Calling", &["Tin Lantern"])], &[]));
        assert!(errors.iter().any(|e| e.contains("Tin Lantern is not on this list")), "{errors:?}");
        // 7 + 7 + 7 points of 8; a value past the range; a target that is no ability; Nerve unset.
        let errors = refused("Abilities and Gear", answer(&[("Grit", 6), ("Wits", 6), ("Bulk", 2)], &[("Gear", &["Tin Lantern", "Bridge Token"])], &[]));
        assert!(errors.iter().any(|e| e.contains("Bulk is not a target")), "{errors:?}");
        assert!(errors.iter().any(|e| e.contains("Nerve has no value")), "{errors:?}");
        assert!(errors.iter().any(|e| e.contains("a value has no cost") || e.contains("over the 8")), "{errors:?}");
        let errors = refused("Abilities and Gear", answer(&[("Grit", 6), ("Wits", 6), ("Nerve", 6)], &[("Gear", &["Tin Lantern", "Bridge Token"])], &[]));
        assert!(errors.iter().any(|e| e.contains("spends 21 points, over the 8")), "{errors:?}");
        let errors = refused("Abilities and Gear", answer(&[("Grit", 7), ("Wits", 1), ("Nerve", 1)], &[("Gear", &["Tin Lantern", "Bridge Token"])], &[]));
        assert!(errors.iter().any(|e| e.contains("Grit 7 is outside 1..6")), "{errors:?}");
        fs::remove_dir_all(&app).unwrap();
    }

    /// The build screens' input (technical-design §7.8): the steps in `order`, whatever order the
    /// pack lists them in, each piece with the records it offers, a point buy's cost of each value
    /// by the pack's cost table, and a kit-or-money piece's priced records.
    #[test]
    fn build_steps_come_in_order_with_what_each_piece_offers() {
        let app = scratch("character-build-steps");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        let mut records = load_pack(&app, "lantern-road").unwrap().records;
        let gear = serde_json::json!({"kind": "creation_step", "name": "Set Out", "order": 3, "pieces": [
            {"piece": "kit_or_money", "name": "Starting Gear", "kit": {"text": "The kit."}, "money": {"amount": 4, "unit": "pennies"}}]});
        records.insert(0, gear);

        let steps = build_steps(&records);
        let names: Vec<&str> = steps.iter().filter_map(|s| str_of(s, "name")).collect();
        assert_eq!(names, ["Who You Are", "Abilities and Gear", "Set Out"]);
        let piece = |step: usize, n: usize| &steps[step]["pieces"][n];
        assert_eq!(piece(0, 1)["options"], serde_json::json!(["Ferryman", "Lamplighter"]));
        assert_eq!(piece(0, 0)["options"], serde_json::json!([]), "a text box offers nothing");
        assert_eq!(piece(1, 0)["options"], serde_json::json!(["Grit", "Wits", "Nerve"]));
        assert_eq!(piece(1, 0)["costs"], serde_json::json!([[1, 0], [2, 1], [3, 2], [4, 3], [5, 5], [6, 7]]));
        assert_eq!(piece(1, 1)["options"], serde_json::json!(["Tin Lantern", "Coil of Rope", "Bridge Token"]));
        assert_eq!(piece(1, 1)["where"], "fits in your pack frame", "the pack's own fields stay");
        assert_eq!(
            piece(2, 0)["shop"],
            serde_json::json!([
                {"kind": "item", "name": "Tin Lantern", "price": 3},
                {"kind": "item", "name": "Coil of Rope", "price": 1},
                {"kind": "item", "name": "Bridge Token", "price": 2}
            ])
        );
        fs::remove_dir_all(&app).unwrap();
    }

    /// The sheet tab's inputs (technical-design §7.9): the layout the print reads, and each record
    /// a `list` piece's kinds or a `rule_text` piece names, as `{kind, name, text}`; with no layout
    /// member, no layout and no records (the default sheet lists the picks by name).
    #[test]
    fn pack_sheet_inputs_give_the_example_layout_and_the_records_its_pieces_name() {
        let app = scratch("character-sheet-inputs");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        let inputs = sheet_inputs(&app, "lantern-road").expect("the stored pack's sheet inputs");
        let want: Value = serde_json::from_slice(&fs::read(example_dir().join("layout/sheet.json")).unwrap()).unwrap();
        assert_eq!(inputs.layout, Some(want));
        let named: Vec<(&str, &str)> = inputs.records.iter().map(|r| (str_of(r, "kind").unwrap(), str_of(r, "name").unwrap())).collect();
        assert_eq!(named, [("item", "Tin Lantern"), ("item", "Coil of Rope"), ("item", "Bridge Token"), ("track", "Oil")]);
        let oil = &inputs.records[3];
        assert!(str_of(oil, "text").unwrap().starts_with("Your lamp's oil."), "{oil}");
        assert_eq!(oil.as_object().unwrap().len(), 3, "only kind, name and text go to the tab: {oil}");
        assert!(sheet_inputs(&app, "no-such-pack").is_err());

        let src = app.join("src");
        copy_tree(&example_dir(), &src);
        fs::remove_dir_all(src.join("layout")).unwrap();
        store_pack(&app, &codex_pack::build(&src).unwrap(), SourceKind::File, None).expect("a pack with no layout passes");
        let bare = sheet_inputs(&app, "lantern-road").unwrap();
        assert_eq!((bare.layout, bare.records), (None, vec![]));
        fs::remove_dir_all(&app).unwrap();
    }

    /// R-9 and technical-design §7.7: the saved characters of one stored pack are listed, newest
    /// first, by id, the label the print uses and the pack version each was saved with; none of
    /// another pack is. A file written by hand in the shape saved before the list existed (schema 1)
    /// is listed and opens with the example's rows.
    #[test]
    fn saved_characters_of_a_pack_are_listed_and_none_of_another_pack() {
        let app = scratch("character-list");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        assert_eq!(list_characters(&app, "lantern-road").unwrap(), vec![], "no character saved yet");
        let src = app.join("src");
        copy_tree(&example_dir(), &src);
        let mut manifest: Value = serde_json::from_slice(&fs::read(src.join("MANIFEST.json")).unwrap()).unwrap();
        manifest["pack_id"] = "other-road".into();
        manifest["name"] = "Other Road".into();
        fs::write(src.join("MANIFEST.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        store_pack(&app, &codex_pack::build(&src).unwrap(), SourceKind::File, None).expect("a second pack");

        let old = serde_json::json!({
            "schema_version": 1,
            "character_id": "wren-saved-before",
            "display_label": "Wren",
            "saved_at": 1,
            "game_system": "lantern-road",
            "pack": {"id": "lantern-road", "version": "0.1.0", "rules_version": "1.0"},
            "choices": {
                "abilities": {"Grit": 4, "Wits": 3, "Nerve": 4},
                "picks": {"Calling": ["Lamplighter"], "Gear": ["Tin Lantern", "Coil of Rope"]},
                "track_current": {},
                "texts": {"Name": "Wren"}
            }
        });
        let made = save_character(&app, sample(&app).character).unwrap().character;
        fs::write(app.join(CHARACTERS_DIR).join("wren-saved-before.json"), serde_json::to_vec_pretty(&old).unwrap()).unwrap();
        let other = save_character(&app, new_character(&app, "other-road").unwrap().character).unwrap().character;

        let listed = list_characters(&app, "lantern-road").unwrap();
        let entry = |c: &PackCharacter, label: &str| SavedPackCharacter { character_id: c.character_id.clone(), label: label.into(), pack_version: "0.1.0".into(), saved_at_ms: c.saved_at * 1000 };
        let old_character: PackCharacter = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(listed, vec![entry(&made, "Lantern Road character"), entry(&old_character, "Wren")]);
        assert_eq!(list_characters(&app, "other-road").unwrap(), vec![entry(&other, "Other Road character")]);

        let opened = load_character(&app, "wren-saved-before").expect("the old file opens");
        let want: Vec<Row> = serde_json::from_value(expected()["rows"].clone()).unwrap();
        assert_eq!((opened.rows, opened.errors), (want, vec![]));
        fs::remove_dir_all(&app).unwrap();
    }

    /// Delete removes the character's one file, so its id no longer lists or loads; an id that is
    /// not a character id, and an id with no saved file, are refused (never a quiet success).
    #[test]
    fn delete_removes_the_saved_file_and_refuses_a_bad_or_missing_id() {
        let app = scratch("character-delete");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        let kept = save_character(&app, sample(&app).character).unwrap().character.character_id;
        let gone = save_character(&app, sample(&app).character).unwrap().character.character_id;
        let file = app.join(CHARACTERS_DIR).join(format!("{gone}.json"));
        assert!(file.exists());

        delete_character(&app, &gone).expect("the delete");
        assert!(!file.exists(), "the file is removed");
        let listed: Vec<String> = list_characters(&app, "lantern-road").unwrap().into_iter().map(|c| c.character_id).collect();
        assert_eq!(listed, vec![kept.clone()], "the id no longer lists; the other stays");
        assert!(load_character(&app, &gone).is_err(), "it no longer loads");

        let errors = delete_character(&app, &gone).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&gone)), "a second delete is refused: {errors:?}");
        for bad in ["../escape", "Upper", "", "-dash", "a/b"] {
            let errors = delete_character(&app, bad).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("is not a character id")), "{bad}: {errors:?}");
        }
        assert!(app.join(CHARACTERS_DIR).join(format!("{kept}.json")).exists(), "the kept file stays");
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn a_character_of_a_pack_that_is_gone_is_refused_with_the_reason() {
        let app = scratch("character-no-pack");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        let id = save_character(&app, sample(&app).character).unwrap().character.character_id;
        store::remove(&app, "lantern-road").unwrap();
        let errors = load_character(&app, &id).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("lantern-road")), "{errors:?}");
        fs::remove_dir_all(&app).unwrap();
    }

    /// The print golden of the example character (technical-design §6, §7.9): the pack's layout
    /// prints in its order, every engine row prints with its value, the Gear list names the picked
    /// records only, and the foot of every page holds the pack's name, version, maker and licence.
    #[test]
    fn pack_print_example_character_prints_every_row_by_the_layout_and_the_foot_line() {
        // The layout path: the example without its sheet form (a pack with a form prints the form).
        let app = scratch("character-print");
        let src = app.join("no-form");
        copy_tree(&example_dir(), &src);
        fs::remove_dir_all(src.join("form")).unwrap();
        store_pack(&app, &codex_pack::build(&src).unwrap(), SourceKind::File, None).unwrap();
        let id = save_character(&app, sample(&app).character).unwrap().character.character_id;
        let request = PrintRequest::default();

        let (document, foot) = print_document(&app, &id, &request).expect("lays out");
        assert_eq!(foot, "Lantern Road 0.1.0 · Example Maker · CC0-1.0: No rights reserved: copy, change and share this pack freely.");
        let headings: Vec<&str> = document.blocks.iter().map(|b| b.heading.as_str()).collect();
        let golden = ["Lantern Road", "Who", "", "", "", "Oil", "", "", "", "Gear", "Rules at hand", "Oil", "More rows"];
        assert_eq!(headings, golden, "the layout's pieces, in print order, then the rows no piece places");

        let rendered = render_pdf(&app, &id, &request).expect("renders");
        if let Some(dir) = std::env::var_os("PRINT_GOLDEN_OUT") {
            fs::create_dir_all(&dir).unwrap();
            fs::write(PathBuf::from(dir).join("pack-example-a4.pdf"), &rendered.pdf).unwrap();
        }
        assert!(rendered.warnings.is_empty(), "Typst reports no diagnostics: {:?}", rendered.warnings);
        assert!(render_pdf(&app, &id, &request).unwrap().pdf == rendered.pdf, "two renders are byte-equal");
        let pages = lopdf::Document::load_mem(&rendered.pdf).expect("the PDF parses").get_pages().len();
        assert_eq!(pages, 2, "the page count");

        let unspaced = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let text = unspaced(&pdf_extract::extract_text_from_mem(&rendered.pdf).expect("the PDF's text extracts"));
        assert_eq!(text.matches(&unspaced(&foot)).count(), pages, "the foot line prints on every page: {text}");
        let want: Vec<Row> = serde_json::from_value(expected()["rows"].clone()).unwrap();
        for row in &want {
            assert!(text.contains(&unspaced(&format!("{}{}", row.label, row.value))), "row {} prints with its value {}: {text}", row.id, row.value);
            for part in &row.parts {
                assert!(text.contains(&unspaced(&format!("{}: {}", part.label, part.value))), "row {} prints its part {}: {text}", row.id, part.label);
            }
        }
        assert!(text.contains("TinLantern") && text.contains("CoilofRope") && !text.contains("BridgeToken"), "the Gear list names the picked items only");
        assert!(text.contains(&unspaced("Your lamp's oil. Strike a box for each night on the road")), "the Oil record's rule text prints");
        assert!(text.contains(&"□".repeat(4)), "the Pack Frame slots' 4 boxes print");

        // With no layout member: the default sheet, every row then each pick list; a placed row the
        // engine did not give prints `not computed`.
        let character = load_character(&app, &id).unwrap();
        let loaded = load_pack(&app, "lantern-road").unwrap();
        let mut members = loaded.members.clone();
        members.remove("layout/sheet.json");
        let sheet = pack_layout::PackSheet { title: "t".into(), paper: "a4", rows: &character.rows, picks: &character.character.choices.picks, records: &loaded.records, members: &members };
        let default = pack_layout::layout(&sheet).unwrap();
        assert_eq!(default.blocks.iter().map(|b| b.heading.as_str()).collect::<Vec<_>>(), ["Rows", "Calling", "Gear"]);
        assert_eq!(default.blocks[0].rows.len(), want.len(), "the default sheet prints every row");
        let fewer: Vec<Row> = character.rows.iter().filter(|r| r.id != "Grit").cloned().collect();
        let missing = pack_layout::layout(&pack_layout::PackSheet { rows: &fewer, members: &loaded.members, ..sheet }).unwrap();
        let grit = missing.blocks.iter().flat_map(|b| &b.rows).find(|r| r.label == "Grit").unwrap();
        assert_eq!(grit.values, ["not computed"]);
        fs::remove_dir_all(&app).unwrap();
    }

    /// The example pack's own form (docs/packs/example/form): the example character prints through
    /// it, and each field reads back as docs/packs/example_expected_rows.json says (`form_fields`),
    /// which is also the engine row the screen shows; the fields the map leaves out stay empty.
    #[test]
    fn pack_print_example_character_fills_the_example_form() {
        use crate::packs::form::tests::{foot_lines, read_back};
        let app = scratch("character-example-form");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).expect("the example, form included, passes the checker");
        let id = save_character(&app, sample(&app).character).unwrap().character.character_id;
        let rendered = render_pdf(&app, &id, &PrintRequest::default()).expect("the example form fills");
        assert!(rendered.warnings.is_empty(), "every value fits its field: {:?}", rendered.warnings);
        let fields = read_back(&rendered.pdf);
        let want: BTreeMap<String, String> = serde_json::from_value(expected()["form_fields"].clone()).unwrap();
        // A check box reads back as the state of its widgets (`Yes` or `Off`), a text field as its value.
        let boxes: BTreeSet<String> = codex_pack::form_fields(&rendered.pdf).into_iter().filter(|(_, f)| f.kind == codex_pack::FieldKind::CheckBox).map(|(n, _)| n).collect();
        let got: BTreeMap<String, String> = fields
            .iter()
            .map(|(k, (v, _))| {
                let read = if boxes.contains(k) { crate::packs::form::tests::widgets_of(&rendered.pdf, k).1.iter().map(|(s, _)| s.as_str()).collect::<Vec<_>>().join(",") } else { v.clone() };
                (k.clone(), read)
            })
            .collect();
        assert_eq!(got, want, "each field of the form reads back as the example's expected values");
        for (name, (value, appearance)) in fields.iter().filter(|(n, _)| !boxes.contains(*n)) {
            assert_eq!(value, appearance, "field {name}: the appearance draws its value");
        }
        let on = |names: Vec<String>| crate::packs::form::tests::marks(&rendered.pdf, &names.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(on(vec!["Grit Mark".into()]), [true], "a single box is on for Ready 1");
        assert_eq!(on((1..=9).map(|i| format!("Oil {i}")).collect()), [true, true, true, true, true, true, true, false, false], "the Oil boxes fill to the track's current, 7");
        assert_eq!(on(vec!["Oil 5 under".into()]), [false], "the second field of the printed box stays off");
        let rows = load_character(&app, &id).unwrap().rows;
        for name in ["Grit", "Wits", "Nerve", "Stamina", "Guard"] {
            assert_eq!(fields[name].0, rows.iter().find(|r| r.id == name).unwrap().value, "field {name} is the engine row");
        }
        let pages = lopdf::Document::load_mem(&rendered.pdf).unwrap().get_pages().len();
        assert_eq!(pages, 1, "the example form's one page, none added");
        assert_eq!(foot_lines(&rendered.pdf).len(), pages, "the foot line prints on the page");
        fs::remove_dir_all(&app).unwrap();
    }

    /// A pack with a sheet form prints by filling it: each mapped field reads back as the engine
    /// row the screen shows, and moves when the character changes; every page carries the foot line.
    #[test]
    fn pack_print_with_a_sheet_form_fills_each_mapped_field_with_its_engine_row() {
        use crate::packs::form::tests::{foot_lines, read_back, test_form};
        let app = scratch("character-form");
        let dir = app.join("pack-source");
        copy_tree(&example_dir(), &dir);
        let mut manifest: Value = serde_json::from_slice(&fs::read(dir.join(codex_pack::MANIFEST)).unwrap()).unwrap();
        manifest["rules_version"] = "1.1".into();
        fs::write(dir.join(codex_pack::MANIFEST), serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        fs::create_dir_all(dir.join("form")).unwrap();
        let multiline = 1 << 12;
        fs::write(dir.join(codex_pack::FORM), test_form(&[("Grit", [40, 760, 120, 780], 0), ("Stamina", [40, 730, 120, 750], 0), ("Oil", [40, 700, 160, 720], 0), ("Kit.Gear", [40, 600, 300, 690], multiline), ("Notes", [40, 500, 300, 590], multiline)])).unwrap();
        let map = serde_json::json!({"fields": {"Grit": {"row": "Grit"}, "Stamina": {"row": "Stamina"}, "Oil": {"track": {"kind": "track", "name": "Oil"}}, "Kit.Gear": {"kinds": ["item"]}}});
        fs::write(dir.join(codex_pack::FORM_MAP), serde_json::to_vec_pretty(&map).unwrap()).unwrap();
        store_pack(&app, &codex_pack::build(&dir).unwrap(), SourceKind::File, None).expect("a pack with a form and a map passes the checker");
        let id = save_character(&app, sample(&app).character).unwrap().character.character_id;

        let printed = |app: &Path| {
            let rendered = render_pdf(app, &id, &PrintRequest::default()).expect("the form fills");
            assert!(rendered.warnings.is_empty(), "every value fits: {:?}", rendered.warnings);
            let rows = load_character(app, &id).unwrap().rows;
            (read_back(&rendered.pdf), rows, rendered.pdf)
        };
        let value = |rows: &[Row], id: &str| rows.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("engine row {id}")).value.clone();
        let (fields, rows, pdf) = printed(&app);
        for (field, want) in [("Grit", value(&rows, "Grit")), ("Stamina", value(&rows, "Stamina")), ("Oil", format!("{} / {}", value(&rows, "Oil.current"), value(&rows, "Oil.max")))] {
            assert_eq!(fields[field], (want.clone(), want), "field {field}: its value and its appearance are the engine row");
        }
        assert_eq!((value(&rows, "Grit"), value(&rows, "Stamina")), ("4".into(), "4".into()), "the sample character's rows (example_expected_rows.json)");
        let gear: BTreeSet<&str> = fields["Kit.Gear"].0.lines().collect();
        assert_eq!(gear, BTreeSet::from(["Tin Lantern", "Coil of Rope"]), "the Gear field names the picked items only");
        assert_eq!(fields["Notes"], (String::new(), String::new()), "a field the map does not name stays empty for the player");
        let pages = lopdf::Document::load_mem(&pdf).unwrap().get_pages().len();
        assert_eq!(pages, 2, "the form's own pages, none added");
        assert_eq!(foot_lines(&pdf), vec!["Lantern Road 0.1.0 · Example Maker · CC0-1.0: No rights reserved: copy, change and share this pack freely."; pages], "the foot line prints on every page");

        // One input changes: the fields that read it move with the engine rows.
        let mut character = load_character(&app, &id).unwrap().character;
        character.choices.abilities.insert("Grit".into(), 6);
        save_character(&app, character).unwrap();
        let (moved, rows, _) = printed(&app);
        assert_eq!((value(&rows, "Grit"), value(&rows, "Stamina")), ("6".into(), "5".into()), "the engine moved: Stamina is (Grit + Wits) / 2, round up");
        assert_eq!(moved["Grit"].0, "6");
        assert_eq!(moved["Stamina"], ("5".into(), "5".into()), "the printed field moved with the engine row");
        assert_eq!(moved["Oil"].0, format!("{} / {}", value(&rows, "Oil.current"), value(&rows, "Oil.max")));
        fs::remove_dir_all(&app).unwrap();
    }

    /// A pack whose map fills a group of check boxes from a track and one widget of a text field:
    /// the marked boxes are the track's current, and move when the character's current moves.
    #[test]
    fn pack_print_marks_a_check_box_group_to_the_track_current_and_the_marks_move_with_it() {
        use crate::packs::form::tests::{marks, test_form, widgets_of, with_fields};
        let app = scratch("character-form-group");
        let dir = app.join("pack-source");
        copy_tree(&example_dir(), &dir);
        fs::create_dir_all(dir.join("form")).unwrap();
        let ticks = ["Tick 1", "Tick 2", "Tick 3", "Tick 4", "Tick 5", "Tick 6", "Tick 7"];
        let boxes: Vec<(&str, bool, usize)> = ticks.iter().map(|t| (*t, true, 1)).chain([("Wits", false, 3)]).collect();
        fs::write(dir.join(codex_pack::FORM), with_fields(&test_form(&[("Grit", [40, 760, 120, 780], 0)]), &boxes)).unwrap();
        let map = serde_json::json!({
            "fields": {"Grit": {"row": "Grit"}},
            "widgets": [{"field": "Wits", "widget": 1, "fill": {"row": "Wits"}}],
            "groups": [{"boxes": ticks.iter().map(|t| serde_json::json!({"field": t})).collect::<Vec<_>>(), "fill": {"track": {"kind": "track", "name": "Oil"}}}]
        });
        fs::write(dir.join(codex_pack::FORM_MAP), serde_json::to_vec_pretty(&map).unwrap()).unwrap();
        store_pack(&app, &codex_pack::build(&dir).unwrap(), SourceKind::File, None).expect("a pack with widgets and groups passes the checker");
        let id = save_character(&app, sample(&app).character).unwrap().character.character_id;

        let printed = |app: &Path| {
            let rendered = render_pdf(app, &id, &PrintRequest::default()).expect("the form fills");
            assert!(rendered.warnings.is_empty(), "{:?}", rendered.warnings);
            let rows = load_character(app, &id).unwrap().rows;
            let current: usize = rows.iter().find(|r| r.id == "Oil.current").unwrap().value.parse().unwrap();
            (rendered.pdf, current, rows)
        };
        let (pdf, current, rows) = printed(&app);
        assert_eq!(current, 7, "the sample character's Oil (example_expected_rows.json)");
        assert_eq!(marks(&pdf, &ticks).iter().filter(|m| **m).count(), current, "every box up to the track's current is marked");
        let wits = rows.iter().find(|r| r.id == "Wits").unwrap().value.clone();
        let drawn: Vec<String> = widgets_of(&pdf, "Wits").1.into_iter().map(|(_, d)| d).collect();
        assert_eq!(drawn, ["", wits.as_str(), ""], "the widget entry fills widget 1 only, with the engine row");

        // The character's track moves: the marks follow it.
        let mut character = load_character(&app, &id).unwrap().character;
        character.choices.track_current.insert("Oil".into(), 3);
        save_character(&app, character).unwrap();
        let (pdf, current, _) = printed(&app);
        assert_eq!(current, 3, "the engine row moved");
        assert_eq!(marks(&pdf, &ticks), [true, true, true, false, false, false, false], "the marked boxes moved with the track");
        fs::remove_dir_all(&app).unwrap();
    }

    /// R-9: a save of each existing system, written by its own unchanged writer (the starter
    /// seeding pass, a Starfinder seed, and the checked-in `tests/fixtures/old-save`), still loads
    /// through the envelope router beside a saved pack character; every system of
    /// `GameSystem::ALL` is among them.
    #[test]
    fn old_saves_of_every_existing_system_still_load_beside_a_pack_character() {
        use crate::rule_system_adapter::load_saved_character_via_envelope;
        let app = scratch("character-old-saves");
        store_pack(&app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        save_character(&app, sample(&app).character).unwrap();
        let characters = crate::character_hub::characters_root_from_app_data_dir(&app);

        crate::character_hub::seed_default_characters_at(&app, "0.0.0-test").expect("the starters seed");
        copy_tree(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/old-save"), &characters.join("old-save"));
        let (seed, _, input) = crate::sf_adapter::tests::seeds().into_iter().next().unwrap();
        let envelope = crate::sf_adapter::tests::envelope(seed, crate::sf_adapter::STARFINDER_RULE_SYSTEM_ID, input);
        codex::saved_character::local_store::SavedCharacterStore::save(&envelope, &characters.join(seed)).unwrap();

        let mut loaded = std::collections::BTreeSet::new();
        for entry in fs::read_dir(&characters).unwrap() {
            let root = entry.unwrap().path();
            if !root.is_dir() {
                continue;
            }
            let response = load_saved_character_via_envelope(&root).unwrap_or_else(|e| panic!("{}: {e}", root.display()));
            loaded.insert(response.summary.game_system);
        }
        use codex::rules_core::game_system::GameSystem;
        // A Pathfinder save names its system `pf1`, not `GameSystem::Pathfinder1e.id()`.
        let every: std::collections::BTreeSet<String> =
            GameSystem::ALL.iter().map(|g| if matches!(g, GameSystem::Pathfinder1e) { "pf1" } else { g.id() }.to_string()).collect();
        assert_eq!(loaded, every);
        fs::remove_dir_all(&app).unwrap();
    }

    /// End to end with Pack A (R-12, G-4, G-5): pulls Pack A's latest release (`v0.3.0`) with
    /// PACK_A_REPO and PACK_A_TOKEN, makes a character through every build step by a scripted
    /// choice list, saves it and prints it. Run only by name (`--ignored --exact`), locally and by
    /// the PR check's Pack A job; with either variable unset it fails, it never skips. No record's
    /// name, text or number is written here: the script picks by the shape of the pack.
    ///
    /// The scripted choice list: a text box gets made-up words; a pick list its first `count`
    /// options, but an option whose rules `add` lands on a row that reads a worn slot comes first;
    /// a kit-or-money piece takes the kit; the values step uses its fixed array (never a roll),
    /// placed on the targets in order. No step picks or buys a record with a `slot` (no pick list
    /// offers one and no slotted record has a `price`), so nothing is worn: a row that reads the
    /// worn slot prints the engine's value for an empty slot, plus any picked `add`.
    #[test]
    #[ignore = "needs PACK_A_REPO and PACK_A_TOKEN; the PR check's Pack A job runs it by name"]
    fn pack_a_character_made_through_every_step_prints_only_engine_row_numbers() {
        let repo = std::env::var("PACK_A_REPO").ok().filter(|v| !v.is_empty());
        let key = std::env::var("PACK_A_TOKEN").ok().filter(|v| !v.is_empty());
        let (Some(repo), Some(key)) = (repo, key) else {
            panic!("PACK_A_REPO and PACK_A_TOKEN must both be set: this test fails, never skips, without them (R-12)");
        };
        let app = scratch("character-pack-a");
        let pulled = crate::packs::github::pull_with(&app, crate::packs::github::GITHUB_API, &repo, Some(&key))
            .unwrap_or_else(|err| panic!("the pull failed: {}", err.replace(&key, "<key>").replace(&repo, "<repo>")));
        let crate::packs::github::Pull::Stored(stored) = pulled else { panic!("a first pull stores the pack") };
        assert!(stored.offered, "Pack A passes the checker: {} errors", stored.errors.len());
        assert_eq!(stored.version.as_deref(), Some("0.3.0"), "the latest release is the tag this test is pinned to");
        let loaded = load_pack(&app, &stored.pack_id).unwrap();
        let records = &loaded.records;
        let kind_of = |kind: &'static str| records.iter().filter(move |r| str_of(r, "kind") == Some(kind));

        // The rows that read a worn slot: a derived value whose formula names `<slot>.`.
        let slots: BTreeSet<&str> = records.iter().filter_map(|r| str_of(r, "slot")).collect();
        let reads_slot = |row: &str| kind_of("derived_value").any(|d| str_of(d, "name") == Some(row) && str_of(d, "formula").is_some_and(|f| slots.iter().any(|s| f.contains(&format!("{s}.")))));
        let adds = |r: &Value| -> Vec<(String, String)> {
            r.get("effects").and_then(Value::as_array).into_iter().flatten()
                .filter(|e| str_of(e, "op") == Some("add"))
                .filter_map(|e| Some((str_of(e, "target")?.replace('_', " "), e.get("value")?.to_string())))
                .collect()
        };
        let record = |name: &str| records.iter().find(|r| str_of(r, "name") == Some(name));
        let lands_on_worn_row = |name: &str| record(name).is_some_and(|r| adds(r).iter().any(|(target, _)| reads_slot(target)));

        let steps = build_steps(records);
        assert!(!steps.is_empty(), "Pack A has build steps");
        let mut character = new_character(&app, &stored.pack_id).unwrap().character;
        let mut view = None;
        for (index, step) in steps.iter().enumerate() {
            let name = str_of(step, "name").unwrap();
            let mut answer = StepAnswer::default();
            for piece in pieces(step) {
                let piece_name = str_of(piece, "name").unwrap_or_default().to_string();
                let options: Vec<&str> = piece.get("options").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
                match str_of(piece, "piece") {
                    Some("text_box") => {
                        answer.texts.insert(piece_name, "Made up for the end-to-end test".into());
                    }
                    Some("pick_list") => {
                        let mut ordered = options.clone();
                        ordered.sort_by_key(|o| !lands_on_worn_row(o));
                        let count = int(piece.get("count")).unwrap_or(1) as usize;
                        answer.picks.insert(piece_name, ordered.into_iter().take(count).map(str::to_string).collect());
                    }
                    Some("kit_or_money") => {
                        answer.texts.insert(piece_name, "kit".into());
                    }
                    Some("array_assignment") => {
                        let values = piece.get("values").and_then(Value::as_array).unwrap();
                        answer.values = options.iter().zip(values).map(|(t, v)| (t.to_string(), int(Some(v)).unwrap())).collect();
                        answer.method = Some(piece_name);
                    }
                    _ => {}
                }
            }
            let made = apply_character_step(&app, character, name, &answer).unwrap_or_else(|e| panic!("step {} of {}: {} refusals", index + 1, steps.len(), e.len()));
            character = made.character.clone();
            view = Some(made);
        }
        let view = view.unwrap();
        assert_eq!(view.rows.iter().filter(|r| r.value == "warning").count(), 0, "every pick is a record of the pack");
        let picked: Vec<&String> = character.choices.picks.values().flatten().collect();
        assert!(picked.iter().all(|p| record(p).is_some_and(|r| r.get("slot").is_none())), "nothing is worn: no step picks a slotted record");

        // Each picked record whose `add` lands on a worn-slot row shows as a part of that row (the
        // row is looked up by the value's name with spaces, not the formula's underscored name).
        let worn_adders: Vec<&String> = picked.iter().copied().filter(|p| lands_on_worn_row(p)).collect();
        assert!(!worn_adders.is_empty(), "a picked record adds to a row that reads the worn slot");
        for adder in &worn_adders {
            for (target, value) in adds(record(adder).unwrap()) {
                let row = view.rows.iter().find(|r| r.id == target).unwrap_or_else(|| panic!("the engine gives the row a pick adds to"));
                assert!(row.parts.iter().any(|p| &p.label == *adder && p.value.trim_start_matches('+') == value), "a pick's add is a part of its row");
            }
        }
        let adder_kinds: Vec<&str> = worn_adders.iter().filter_map(|a| record(a).and_then(|r| str_of(r, "kind"))).collect();

        let id = save_character(&app, character.clone()).unwrap().character.character_id;
        let request = PrintRequest::default();
        let (document, foot) = print_document(&app, &id, &request).expect("lays out");
        let rows = load_character(&app, &id).unwrap().rows;

        // Every printed cell with a digit is an engine row's value, and every note an engine part.
        let row_values: BTreeSet<&str> = rows.iter().map(|r| r.value.as_str()).collect();
        let row_parts: BTreeSet<String> = rows.iter().flat_map(|r| r.parts.iter().map(|p| format!("{}: {}", p.label, p.value))).collect();
        let lines = || document.blocks.iter().flat_map(|b| &b.rows);
        for line in lines() {
            for v in line.values.iter().filter(|v| v.chars().any(|c| c.is_ascii_digit())) {
                assert!(row_values.contains(v.as_str()), "a printed value that is no engine row's value");
            }
            for note in &line.notes {
                assert!(row_parts.contains(note), "a printed note that is no engine row's part");
            }
        }
        assert!(rows.iter().all(|r| lines().any(|l| l.values.first() == Some(&r.value))), "every engine row prints");

        // The PDF prints no number the document does not hold: each number's count in the PDF's
        // text is at most its count in the document's words and the engine's values, plus each
        // page's footer (the title, `page N of P`, the foot line).
        let rendered = render_pdf(&app, &id, &request).expect("renders");
        let pages = lopdf::Document::load_mem(&rendered.pdf).expect("the PDF parses").get_pages().len();
        let numbers = |t: &str| -> BTreeMap<String, usize> {
            let mut out = BTreeMap::new();
            for n in t.split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty()) {
                *out.entry(n.trim_start_matches('0').to_string()).or_insert(0) += 1;
            }
            out
        };
        let mut words = document.title.clone();
        for block in &document.blocks {
            words += &format!(" {} ", block.heading);
            for line in &block.rows {
                words += &format!(" {} {} {} ", line.label, line.values.join(" "), line.notes.join(" "));
            }
        }
        for page in 1..=pages {
            words += &format!(" {} page {page} of {pages} {foot} ", document.title);
        }
        let allowed = numbers(&words);
        let text = pdf_extract::extract_text_from_mem(&rendered.pdf).expect("the PDF's text extracts");
        let printed = numbers(&text);
        let extra: Vec<&String> = printed.iter().filter(|(n, c)| allowed.get(*n).copied().unwrap_or(0) < **c).map(|(n, _)| n).collect();
        assert!(extra.is_empty(), "{} numbers print more often than the document holds them", extra.len());
        let unspaced = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        assert_eq!(unspaced(&text).matches(&unspaced(&foot)).count(), pages, "the foot line (maker and licence) prints on every page");
        eprintln!(
            "pack-a end to end: {} steps, {} picks, {} rows, {pages} pages, {} numbers checked; worn-slot rows with a picked add, by the pick's kind: {adder_kinds:?}",
            steps.len(),
            picked.len(),
            rows.len(),
            printed.values().sum::<usize>()
        );
        fs::remove_dir_all(&app).unwrap();
    }

    fn saved_sample(app: &Path) -> PackView {
        store_pack(app, &codex_pack::build(&example_dir()).unwrap(), SourceKind::File, None).unwrap();
        save_character(app, sample(app).character).expect("saves")
    }

    #[test]
    fn clone_makes_a_new_id_labelled_copy_with_the_same_choices() {
        let app = scratch("character-clone");
        let made = saved_sample(&app);
        let copy = clone_character(&app, &made.character.character_id).expect("clones");
        assert_ne!(copy.character.character_id, made.character.character_id);
        assert_eq!(copy.character.display_label, format!("{} (Copy)", print_label(&made.character, "Lantern Road")));
        assert_eq!(copy.character.choices, made.character.choices);
        assert_eq!(copy.rows, made.rows);
        assert_eq!(list_characters(&app, "lantern-road").unwrap().len(), 2, "the copy is a row of the list");
        assert!(clone_character(&app, "absent").is_err());
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn export_then_import_gives_a_fresh_id_with_equal_choices_and_rows() {
        let app = scratch("character-export");
        let made = saved_sample(&app);
        let file = app.join("out.json");
        export_character(&app, &made.character.character_id, &file).expect("exports");
        let PackImport::Imported { view: back } = import_character(&app, &file).expect("imports") else { panic!("a pack character file imports") };
        assert_ne!(back.character.character_id, made.character.character_id);
        assert_eq!(back.character.choices, made.character.choices);
        assert_eq!(back.character.display_label, made.character.display_label);
        assert_eq!(back.rows, made.rows);
        assert_eq!(list_characters(&app, "lantern-road").unwrap().len(), 2);
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn import_of_a_core_export_file_is_not_a_pack_character_and_no_error() {
        let app = scratch("character-import-core");
        let file = app.join("core.json");
        fs::write(&file, br#"{"displayLabel":"Aldric","characterInput":{"sourcePackageId":"core","chosen":{}}}"#).unwrap();
        assert!(matches!(import_character(&app, &file), Ok(PackImport::NotPackCharacter)));
        fs::write(&file, b"not json at all").unwrap();
        assert!(import_character(&app, &file).is_err(), "a file that is no JSON is an error, not a core file");
        fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn import_of_a_file_whose_pack_is_not_stored_gives_lines_and_saves_nothing() {
        let app = scratch("character-import-nopack");
        let made = saved_sample(&app);
        let file = app.join("out.json");
        export_character(&app, &made.character.character_id, &file).unwrap();
        store::remove(&app, "lantern-road").unwrap();
        let before = fs::read_dir(characters_dir(&app)).unwrap().count();
        let lines = import_character(&app, &file).expect_err("no stored pack is not a success");
        assert!(lines.iter().any(|l| l.contains("lantern-road")), "{lines:?}");
        assert_eq!(fs::read_dir(characters_dir(&app)).unwrap().count(), before);
        fs::remove_dir_all(&app).unwrap();
    }
}
