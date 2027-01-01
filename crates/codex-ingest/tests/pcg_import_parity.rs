//! Whole-character parity of the import against the PCGen engine (SD-42 `decisions.md §9`; STC-45 E1.2).
//!
//! Each proof file -- PCGen's 7 sample characters (`$PCGEN_REPO_DIR/code/testsuite/PCGfiles`, exports
//! committed under `scripts/oracle_harness/pcg_import_parity/exports/`), every committed test character
//! (a folder of `tests/fixtures/pcg_characters/` holding a `.pcg` and its `.values.txt` export) and, on
//! the operator's machine, the operator's file -- is rendered twice: by the REAL PCGen engine at the
//! pinned oracle (`run.sh`), and by Codex: `pcg_import::convert`, then, for Starfinder, the engine the
//! sidecar links (the root crate's `sf_*` modules, `map::starfinder_build`).
//!
//! **Every exported value is compared.** A Starfinder export key no arm of [`pcgen_view`] reads fails
//! the test, so a value added to the template cannot go uncompared. A value Codex does not have reads
//! `absent` and is a difference; a refused file differs in every value PCGen exports for it.
//!
//! **A difference is a row of `tests/fixtures/pcg_characters/differences-import.tsv`** (`build, field,
//! pcgen, codex`). The test fails on a measured difference the list does not hold (it names the row),
//! on a listed row no longer measured (delete the row and lower the count), and when the differences of
//! both gates are above the number in `tests/fixtures/pcg_characters/difference-count.txt`. That number
//! only goes down.
//!
//! **One reason lets a difference stand:** a row of `explained.tsv` (`build, field, pcgen, codex, why,
//! decision`) whose `why` is `ruled` and whose decision names the section (`§`) of the operator's
//! ruling. A field ending `*` covers every field with that prefix; a `*` value matches any value. A
//! ruled row that covers no difference fails.
//!
//! Every Pathfinder total (the six scores, HP, AC, attacks, initiative, saves, skills, weapons, armour,
//! spells per day and DC, load) is assembled in the desktop crate, which this crate cannot link (SD-36
//! D1): `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs` compares every one of them, and this
//! gate compares what the importer reads (race, classes, feats with their parameter -- `Spell Focus
//! (Enchantment)` against the engine's chosen target -- chosen spells, gear, money). A Starfinder
//! weapon's category is compared in both its parts: the use and the record's proficiency group (PCGen
//! prints `Non-Standard` for a weapon whose record carries no group of the game mode, so that part
//! is not exported and not compared). The
//! class list a prepared caster casts from (book 0 at a level with no number known) is the desktop
//! gate's: it is compared there with the class list the app offers.
//!
//! **Does not cover:** the Pathfinder totals above (the desktop's gate); the class list above (the
//! desktop's gate); a `.pcg` outside the samples and
//! the committed characters; a value PCGen does not export (a trained-only skill with no ranks, which
//! Codex prints untrained); a gear line's weight where the corpus holds no record for the item (the line reads `absent`),
//! a copy a created item makes (its weight is the hub's), a bag's effect on the carried total, a Starfinder line's weight (bulk); the operator's file's differences are counted and printed, not
//! held to the committed number (its export never enters the repo); PCGen prose.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use codex::rules_core::character_input::{ActiveState, CharacterInput, EquipmentSelection};
use codex::rules_core::corpus_loader::{BookCorpusRoot, load_equipment_corpus};
use codex::rules_core::encumbrance::{ItemBulk, compute_encumbrance_sized};
use codex::rules_core::equipment_resolver::equipment_converted_resolve;
use codex::rules_core::game_system::GameSystem;
use codex::rules_core::source_content::SourcePackageContent;
use codex::rules_core::feat_effects::chosen_feat_targets;
use codex::rules_core::pilot_compute::sf_attack::SfAttackKind;
use codex::rules_core::pilot_compute::{GrantedFeat, granted_feats};
use codex::rules_core::pilot_compute::{sf_abilities, sf_attack, sf_chassis, sf_companion, sf_defense, sf_loadout, sf_skills, sf_spells};
use codex::rules_core::sheet_rule::SheetRulePackage;
use codex::saved_character::equipment_sets::{CopyKey, EquipmentSets, Location, copy_keys, location_of};
use codex_ingest::pcg_import::catalog::{Catalog, fold};
use codex_ingest::pcg_import::map::{character_input_of, companion_master_file, convert, convert_onto_master, record_base_quantity, starfinder_build};
use codex_ingest::pcg_import::parse::parse;

#[path = "common/operator_samples.rs"]
mod operator_samples;
use codex_ingest::pcg_import::wire::{CustomRecord, ImportFile};

const SAMPLES: [&str; 7] = ["pf_Cleric", "pf_Paladin", "pf_Rogue", "pf_goldielocks", "sf_mechanic", "sf_mechanic_drone", "sf_soldier"];
const HARNESS: &str = "scripts/oracle_harness/pcg_import_parity";
/// The committed test characters, the list of this gate's differences, the desktop gate's list and
/// the number the two lists' rows may not exceed.
const CHARACTERS: &str = "tests/fixtures/pcg_characters";
const DIFFERENCES: &str = "differences-import.tsv";
const SHEET_DIFFERENCES: &str = "differences-sheet.tsv";
const DIFFERENCE_COUNT: &str = "difference-count.txt";
/// The Starfinder pools, other than feats, PCGen's export lists by name (`abilities.<pool>`).
const HELD_POOLS: [&str; 3] = ["theme", "class_feature", "racial_trait"];
/// The one reason a difference may stand: the operator ruled on it (the decision names the section).
const RULED: &str = "ruled";
/// A Starfinder export key that is no value of its own: the name the export is checked to be of, the
/// class `pcg.class.*` compares, the credits `pcg.gold` compares, and the two line counts.
const SF_LABELS: [&str; 5] = ["name", "class", "credits", "pcg.classes", "pcg.gear"];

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

/// `+3` / `-1` / `20 ft.` / `3+1` -> the number, or the sum of a `3+1`; of a `+9/+4`, the first
/// ([`numbers`] reads them all).
fn number(text: &str) -> Option<i64> {
    let first = text.trim().split('/').next()?.trim();
    let first = first.split_whitespace().next()?;
    let body = first.strip_prefix('+').unwrap_or(first);
    if let Ok(n) = body.parse::<i64>() {
        return Some(n);
    }
    if let Ok(f) = body.parse::<f64>() {
        return Some(f.round() as i64);
    }
    // `3+1`: PCGen's per-day with a domain slot.
    body.split('+').map(|part| part.trim().parse::<i64>().ok()).sum()
}

/// Every number of a value: `+9/+4` -> `9/4` (each attack of a full attack), `+3` -> `3`.
fn numbers(text: &str) -> Option<String> {
    text.split('/').map(|part| number(part).map(|n| n.to_string())).collect::<Option<Vec<_>>>().map(|all| all.join("/"))
}

fn id_tail(id: &str) -> String {
    fold(id.rsplit(':').next().unwrap_or(id))
}

/// PCGen's export, normalised to `field -> value` (module doc), and every Starfinder key no arm reads.
fn pcgen_view(text: &str, starfinder: bool) -> (BTreeMap<String, String>, Vec<String>) {
    let catalog = if starfinder { catalog().for_game_mode("Starfinder").expect("the Starfinder catalog") } else { catalog() };
    let kv: Vec<(&str, &str)> = text.lines().filter_map(|line| line.split_once('=')).collect();
    let get = |key: &str| kv.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let mut out = BTreeMap::new();
    let put = |out: &mut BTreeMap<String, String>, key: String, value: Option<String>| {
        if let Some(v) = value {
            out.insert(key, v);
        }
    };
    let race = get(if starfinder { "race" } else { "RACE" }).unwrap_or("");
    // `Dragon (Gold) (Great Wyrm)`: a race record's name holds one parenthesised part at most; a
    // second is the SUBRACE of a template the character holds, which PCGen prints after the name.
    let race = match (race.find(" ("), race.rfind(" (")) {
        (Some(first), Some(last)) if last > first => &race[..last],
        _ => race,
    };
    // `Human (Varisian)`: the race by its stem when the full name is no record.
    let race_entry = catalog.race(race).or_else(|| catalog.race(race.split(" (").next().unwrap_or(race)));
    out.insert("race".into(), race_entry.map_or_else(|| fold(race), |entry| id_tail(&entry.id)));
    // PCGen prints a gear line, a container and a weapon by its output name; Codex keys a record by
    // the `.pcg`'s own name, which is the line's long name.
    let long_of: BTreeMap<&str, &str> = kv
        .iter()
        .filter(|(key, _)| key.starts_with("pcg.gear."))
        .filter_map(|(_, value)| {
            let parts: Vec<&str> = value.split('|').collect();
            Some((parts[0], parts.iter().find_map(|p| p.strip_prefix("long="))?))
        })
        .collect();
    let long = |name: &str| long_of.get(name).copied().unwrap_or(name).to_owned();
    // A gear line's output and long names: a book named for an item is that item's granted spells;
    // a book named for a held class (`Inquisitor`) is that class's spell-like abilities.
    let gear_names: BTreeSet<&str> = long_of
        .keys()
        .chain(long_of.values())
        .copied()
        .chain(kv.iter().filter(|(key, _)| key.starts_with("CLASS.") && key.ends_with(".NAME")).map(|(_, value)| *value))
        .collect();
    let mut gear: BTreeMap<String, i64> = BTreeMap::new();
    let mut weight: BTreeMap<String, f64> = BTreeMap::new();
    for (key, value) in &kv {
        // A class held at level 0 (a creature's casting class, its level printed empty) holds no level.
        if let Some(class) = key.strip_prefix("pcg.class.").filter(|_| !value.trim().is_empty()) {
            out.insert(format!("class.{}", catalog.class_id(class).map_or_else(|| fold(class), id_tail)), value.to_string());
        } else if *key == "pcg.languages" {
            out.insert("languages".into(), language_list(value.split(',')));
        } else if *key == "pcg.gold" {
            put(&mut out, "money".into(), value.trim().replace(',', "").parse::<f64>().ok().map(|gp| ((gp * 100.0).round() as i64).to_string()));
        } else if key.starts_with("pcg.gear.") {
            let parts: Vec<&str> = value.split('|').collect();
            let part = |p: &str| parts.iter().find_map(|x| x.strip_prefix(p));
            let place = match part("location=").unwrap_or("").trim() {
                // In no carried or worn place of the set (a mount): what Codex calls Not Carried.
                "" => "notcarried".to_owned(),
                word @ ("Equipped" | "Carried" | "Not Carried") => fold(word),
                container => gear_key(catalog, &long(container)),
            };
            // A natural attack (`Claws (Natural/Primary)`) is a line PCGen prints in its gear list; the sheet's is not gear.
            if is_natural_attack(&long(parts[0])) {
                continue;
            }
            let line = format!("gear.{}@{place}", gear_key(catalog, &long(parts[0])));
            *gear.entry(line.clone()).or_insert(0) += part("qty=").and_then(number).unwrap_or(0);
            // The line's total weight, the printed inventory's Weight column.
            if let Some(wt) = part("wt=").and_then(|wt| wt.trim().parse::<f64>().ok()) {
                *weight.entry(format!("{line}.weight")).or_insert(0.0) += wt;
            }
        }
    }
    out.extend(gear.into_iter().map(|(k, v)| (k, v.to_string())));
    out.extend(weight.into_iter().map(|(k, v)| (k, weight_text(v))));
    if starfinder {
        let mut unread = Vec::new();
        for (key, value) in &kv {
            let parts: Vec<&str> = value.split('|').collect();
            let part = |p: &str| parts.iter().find_map(|x| x.strip_prefix(p)).unwrap_or("");
            if let Some(stat) = key.strip_prefix("stat.") {
                put(&mut out, format!("stat.{stat}"), numbers(value));
            } else if let Some(skill) = key.strip_prefix("skill.") {
                let untrained = part("untrained=") == "NO" && number(part("ranks=")) == Some(0);
                let id = catalog.skill_id(skill).map_or_else(|| fold(skill), |id| id_tail(&id));
                if untrained {
                    out.insert(format!("skill.{id}"), "untrained".into());
                } else {
                    put(&mut out, format!("skill.{id}"), numbers(parts[0]));
                    put(&mut out, format!("skill.{id}.ranks"), numbers(part("ranks=")));
                }
            } else if let Some(weapon) = key.strip_prefix("weapon.") {
                let name = gear_key(catalog, &long(weapon.trim_start_matches('*')));
                put(&mut out, format!("weapon.{name}.attack"), numbers(parts[0]));
                out.insert(format!("weapon.{name}.damage"), part("damage=").trim().to_owned());
                // `ADVANCED MELEE-Melee`: the use is the last word, the proficiency what comes before it.
                // PCGen's `Non-Standard` is no group: the record's TYPE holds none of the game mode's
                // weapon categories (its own data names the group as `Prof Group <group>`).
                let (proficiency, use_) = part("category=").rsplit_once('-').unwrap_or(("", part("category=")));
                out.insert(format!("weapon.{name}.category"), fold(use_));
                if fold(proficiency) != "nonstandard" {
                    out.insert(format!("weapon.{name}.proficiency"), fold(proficiency));
                }
            } else if let Some(kind) = key.strip_prefix("abilities.") {
                for (at, name) in value.split(',').map(str::trim).filter(|name| !name.is_empty()).enumerate() {
                    // A feat by its record; any other ability by its printed name. Codex holds the
                    // theme (the first name of its list) among the feats too.
                    if kind == "feat" || (kind == "theme" && at == 0) {
                        out.extend(feat_fields(catalog, name).into_iter().map(|field| (field, "held".to_owned())));
                    }
                    if kind != "feat" {
                        out.insert(format!("{kind}.{}", fold(name)), "held".into());
                    }
                }
            } else if let Some(rest) = key.strip_prefix("spells.") {
                let Some((class, level)) = rest.rsplit_once('.') else {
                    unread.push((*key).to_owned());
                    continue;
                };
                if number(part("per_day:")).unwrap_or(0) == 0 && number(part("known:")).unwrap_or(0) == 0 {
                    continue;
                }
                let class = fold(class);
                put(&mut out, format!("spells.{class}.{level}.per_day"), numbers(part("per_day:")));
                put(&mut out, format!("spells.{class}.{level}.known"), numbers(part("known:")));
                put(&mut out, format!("spells.{class}.{level}.in_book"), numbers(part("in_book:")));
                // One DC per spell in the book; the level's DC when they agree, else each.
                let dcs: BTreeSet<String> = part("dcs:").split(',').filter_map(numbers).collect();
                if !dcs.is_empty() {
                    out.insert(format!("spells.{class}.{level}.dc"), dcs.into_iter().collect::<Vec<_>>().join(","));
                }
            } else if matches!(*key, "level" | "hp" | "stamina" | "resolve" | "eac" | "kac" | "initiative" | "bab" | "attack.melee" | "attack.ranged" | "acp" | "credits.spent") || key.starts_with("save.") {
                put(&mut out, (*key).to_owned(), numbers(value));
            } else if *key == "bulk" {
                // PCGen prints a light item as a tenth (`7.1`); ten make 1 bulk and fewer add none (SRD Bulk).
                put(&mut out, "bulk".into(), value.split_whitespace().next().and_then(|n| n.parse::<f64>().ok()).map(|bulk| (bulk.floor() as i64).to_string()));
            } else if !(*key == "race" || SF_LABELS.contains(key) || key.starts_with("pcg.")) {
                unread.push((*key).to_owned());
            }
        }
        return (out, unread);
    }
    // Pathfinder: what the importer reads. Every other key is a total the desktop's gate compares
    // (`pcg_import_parity_desktop.rs`, which fails on a key it does not read).
    for (key, value) in &kv {
        let parts: Vec<&str> = key.split('.').collect();
        match parts.as_slice() {
            // A feat line with no name (`FEAT.5.NAME=`) holds no feat.
            ["FEAT", _, "NAME"] if !value.trim().is_empty() => {
                out.extend(feat_fields(catalog, value).into_iter().map(|field| (field, "held".to_owned())));
            }
            // A spell the character chose: in the Known Spells book (0) at a level where its class
            // has a number known (a prepared caster's book 0 is its whole class list), or in a book
            // of its own (`Prepared Spells`, a spellbook) -- not the Innate or Class books.
            ["SPELLMEM", sc, book, level, _, "NAME"] => {
                let known = get(&format!("SPELLLISTKNOWN.{sc}.{level}")).and_then(number).unwrap_or(0) > 0;
                if spell_is_chosen(book, get(&format!("SPELLBOOK.{book}.NAME")).unwrap_or(""), known, &gear_names) {
                    out.insert(format!("spell.{}", fold(value)), "held".into());
                }
            }
            _ => {}
        }
    }
    (out, Vec::new())
}

/// Whether a spell PCGen lists is one the character chose. In the Known Spells book (0) it is chosen at
/// a level where its class has a number known (a prepared caster's book 0 is its whole class list). A
/// book that is a grant is not a choice: Innate, Class (in any case), Racial (the race's), Magic Item,
/// and a book named for a gear line (an item's own) or a held class (its spell-like abilities). Any
/// other book (`Prepared Spells`, a spellbook) is chosen.
fn spell_is_chosen(book: &str, book_name: &str, known_at_level: bool, granting_books: &BTreeSet<&str>) -> bool {
    match (book, book_name) {
        ("0", _) => known_at_level,
        (_, "Innate" | "Racial" | "Magic Item") => false,
        (_, name) if name.eq_ignore_ascii_case("class") => false,
        (_, name) => !granting_books.contains(name),
    }
}

/// A feat's fields as both sides key them: `feat.<record>` for the record the catalog resolves it
/// to; a feat whose full name is no record (`Spell Focus (Enchantment)`) is its stem's record and
/// `feat.<record>.<target>` for each target of its parameter, which Codex holds as the feat's chosen
/// targets; a target by its sorted words ([`gear_name`]: `Heavy Flail` is Codex's `Flail, Heavy`).
fn feat_fields(catalog: &Catalog, name: &str) -> Vec<String> {
    if let Some(key) = catalog.feat_key(name) {
        return vec![format!("feat.{}", id_tail(key))];
    }
    match name.split_once(" (").and_then(|(stem, rest)| Some((catalog.feat_key(stem)?, rest.strip_suffix(')')?))) {
        // PCGen prints every target of one feat as one list: `Improved Critical (Greataxe, Kukri)`.
        Some((key, parameter)) => std::iter::once(format!("feat.{}", id_tail(key))).chain(parameter.split(", ").map(|target| format!("feat.{}.{}", id_tail(key), gear_name(target)))).collect(),
        None => vec![format!("feat.{}", fold(name))],
    }
}

/// A held class's field, as PCGen keys it: an unchained class under its core class's name.
fn class_field(class_id: &str) -> String {
    let tail = id_tail(class_id);
    format!("class.{}", tail.strip_prefix("unchained").unwrap_or(&tail))
}

/// A printed ability's key: its name without a chosen sub-option, as PCGen keys the parent
/// (`Bypass (Computers)` is `bypass`, `Theme Knowledge (Int)` is `themeknowledge`).
fn parent_name(label: &str) -> String {
    fold(label.split_once(" (").map_or(label, |(parent, _)| parent))
}

/// The fields of the feats the held records grant (a worn item's Improved Critical, a class's
/// bonus feat): `feat.<record>` and `feat.<record>.<target>` per target, as [`feat_fields`] keys PCGen's.
/// The sheet shows them as granted lines, apart from the chosen feats; PCGen lists them with those.
fn granted_feat_fields(granted: &[GrantedFeat]) -> Vec<String> {
    granted
        .iter()
        .flat_map(|g| std::iter::once(format!("feat.{}", id_tail(&g.feat))).chain(g.targets.iter().map(|t| format!("feat.{}.{}", id_tail(&g.feat), gear_name(t)))))
        .collect()
}

/// A Starfinder weapon record's proficiency group (`Prof Group Longarms` -> `longarms`).
fn weapon_proficiency(package: &SheetRulePackage, item: &str) -> Option<String> {
    package.rule(item)?.tags.iter().find_map(|tag| tag.strip_prefix("Prof Group ")).map(fold)
}

/// A gear or weapon name as both sides key it: the record the import's own catalog resolves it to
/// (`Gold Piece` is `coin_gold_piece`), else its own words -- in either case folded and sorted, so a
/// name's word order (`Explorer's Outfit`, `Outfit (Explorer's)`) does not part two names.
fn gear_key(catalog: &Catalog, name: &str) -> String {
    gear_name(catalog.equipment_key(name).map_or(name, |key| key.rsplit(':').next().unwrap_or(key)))
}

fn gear_name(name: &str) -> String {
    let mut words: Vec<String> = name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase).collect();
    words.sort();
    words.join("_")
}

/// Every book's equipment records, the Core Rulebook's first (the answer to a name two books print).
fn equipment_corpus() -> &'static SourcePackageContent<'static> {
    static CORPUS: OnceLock<SourcePackageContent<'static>> = OnceLock::new();
    CORPUS.get_or_init(|| {
        let root = GameSystem::Pathfinder1e.package_roots(&repo_root()).corpus;
        let mut books: Vec<(String, PathBuf)> = std::fs::read_dir(&root)
            .expect("the corpus folder")
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| path.join("_settled/equipment.json").is_file())
            .filter_map(|path| Some((path.file_name()?.to_str()?.to_owned(), path)))
            .collect();
        books.sort_by_key(|(name, _)| (name != "core_rulebook", name.clone()));
        let roots: Vec<BookCorpusRoot> = books.iter().map(|(book_id, dir)| BookCorpusRoot { book_id, dir }).collect();
        load_equipment_corpus(&roots)
    })
}

/// A copy's `+N`, as the equipment-sets file keys it (the rule of the root crate's private
/// `encumbrance::copy_bonus`).
// shortcut: copied from the root crate's private rule, as the desktop's `engine_copy_bonus` is; call it once it is exported.
fn copy_bonus(selection: &EquipmentSelection) -> u8 {
    use codex::rules_core::body_slots::Enhanceable;
    (1..=10u8).filter(|n| [Enhanceable::Armor, Enhanceable::Shield, Enhanceable::Weapon].iter().any(|kind| selection.applied_modifiers.contains(&kind.modifier_key(*n)))).max().unwrap_or(0)
}

/// A line's weight as PCGen's weight column prints it: two places (the game mode's `WEIGHTPATTERN:#.##`),
/// a tie to the even place, as Java's `DecimalFormat` rounds by default; `{:.2}` rounds the same way.
fn weight_text(lbs: f64) -> String {
    format!("{lbs:.2}").parse::<f64>().map_or_else(|_| lbs.to_string(), |v| v.to_string())
}

/// What each copy weighs, keyed by its sets-file key (`CopyKey::map_key`): the record's weight times the
/// pieces the file states, as the sheet's load weighs it (`compute_encumbrance_sized` with the copy's
/// own size and weight). A copy is weighed wherever it is: a line's weight is its own, and what a bag
/// lets it count toward the carried total is not part of it. A record the corpus holds with no weight
/// weighs 0; a record the corpus does not hold has no entry, so its line's weight reads `absent`.
fn copy_weights(selections: &[EquipmentSelection], sets: &EquipmentSets, corpus: &SourcePackageContent<'_>) -> BTreeMap<String, f64> {
    let keys = copy_keys(selections.iter().map(|selection| (selection.item_id.as_str(), copy_bonus(selection))));
    let facts = |key: &CopyKey| sets.copies.get(&key.map_key());
    let quantities: Vec<_> = keys.iter().filter_map(|key| Some((key.clone(), facts(key)?.quantity?))).collect();
    let sizes: Vec<_> = keys.iter().filter_map(|key| Some((key.clone(), facts(key)?.size?))).collect();
    let overrides: Vec<_> = keys.iter().filter_map(|key| Some((key.clone(), facts(key)?.weight_override_lbs?))).collect();
    // An absent copy is weighed too: its line holds a weight whether or not it is carried. Every other
    // copy keeps its state, so a worn suit still takes its gauntlet's weight (CRB Gauntlet).
    let weighed: Vec<EquipmentSelection> = selections.iter().cloned().map(|selection| match selection.active_state {
        ActiveState::Absent => EquipmentSelection { active_state: ActiveState::SelectedInactive, ..selection },
        _ => selection,
    }).collect();
    let load = compute_encumbrance_sized(&weighed, corpus, 10, codex::rules_core::size::SizeCategory::Medium, &[], &quantities, &sizes, &overrides, &[], None);
    // `per_item` holds one row for each copy the corpus resolves and weighs, in order.
    let mut rows = load.per_item.iter();
    let mut out = BTreeMap::new();
    for (selection, key) in selections.iter().zip(&keys) {
        if load.unresolved_item_ids.contains(&selection.item_id) {
            if equipment_converted_resolve(&selection.item_id, corpus).is_some() {
                out.insert(key.map_key(), 0.0);
            }
        } else if let Some(row) = rows.next() {
            out.insert(key.map_key(), row.weight_lbs);
        }
    }
    out
}

/// A Starfinder copy's weight, as PCGen's weight column prints bulk: the record's `Bulk:` quality
/// (`L` reads 0.1, a dash 0, a number as it is) times its pieces, 0 for an augmentation, which states
/// none; `None` where the package holds no
/// such equipment record or its bulk is no number, `L` or dash.
fn sf_bulk_weight(package: &SheetRulePackage, item_id: &str, pieces: u32) -> Option<f64> {
    let rule = package.rule(item_id)?;
    let stated = sf_loadout::stat_rows(rule, "Quality").find_map(|q| q.split_once(':').filter(|(head, _)| head.trim().eq_ignore_ascii_case("bulk")).map(|(_, rest)| rest.trim().to_owned()));
    let augmentation = sf_loadout::AUGMENTATION_KINDS.iter().any(|kind| rule.tags.iter().any(|tag| tag == kind));
    let Some(text) = stated else { return augmentation.then_some(0.0) };
    let each = match ItemBulk::parse(&text)? {
        ItemBulk::Negligible => 0.0,
        ItemBulk::Light => 0.1,
        ItemBulk::Units(n) => n as f64,
    };
    Some((each * f64::from(pieces) * 100.0).round() / 100.0)
}

/// What a copy of a Create item weighs: its record's weight per piece times its pieces; `None` for
/// a copy of no Create item or of one with no weight.
fn custom_copy_weight(records: &[CustomRecord], item_id: &str, pieces: u32) -> Option<f64> {
    let id = item_id.strip_prefix("custom:")?;
    Some(records.iter().find(|record| record.id == id)?.weight_lbs? * f64::from(pieces))
}

/// Codex's view of one imported file, keyed like [`pcgen_view`].
fn codex_view(file: &ImportFile, books: &BTreeSet<String>) -> BTreeMap<String, String> {
    let starfinder = file.report.game_mode == "Starfinder";
    let catalog = if starfinder { catalog().for_game_mode("Starfinder").expect("the Starfinder catalog") } else { catalog() };
    let input = character_input_of(file);
    let chosen = &input.chosen;
    let mut out = BTreeMap::new();
    out.insert("race".into(), id_tail(&chosen.race_id));
    for class in &chosen.class_levels {
        out.insert(class_field(&class.class_id), class.level.to_string());
    }
    out.insert("money".into(), file.money.total_copper.to_string());
    out.insert("languages".into(), language_list(file.bio.languages.iter().map(String::as_str)));
    for feat in &chosen.selected_feats {
        out.insert(format!("feat.{}", id_tail(feat)), "held".into());
    }
    // A chooser feat's targets, as the engine resolves them (`Weapon Focus` -> `longsword`), keyed as
    // [`feat_fields`] keys PCGen's.
    for feat in chosen_feat_targets(&chosen.selected_feats, &chosen.selected_choices) {
        for target in &feat.targets {
            out.insert(format!("feat.{}.{}", id_tail(&feat.feat_id), gear_name(target.rsplit(':').next().unwrap_or(target))), "held".into());
        }
    }
    if !starfinder {
        let package = codex::rules_core::sheet_rule_package::package().as_ref().expect("the converted package loads");
        for field in granted_feat_fields(&granted_feats(&input, package, &[])) {
            out.entry(field).or_insert_with(|| "held".into());
        }
        for spell in &chosen.spells_selected {
            out.insert(format!("spell.{}", id_tail(&spell.spell_id)), "held".into());
        }
        for field in class_known_spell_fields(&input, package) {
            out.entry(field).or_insert_with(|| "held".into());
        }
        for field in wizard_cantrip_fields(chosen.class_levels.iter().map(|class| class.class_id.as_str()), books) {
            out.entry(field).or_insert_with(|| "held".into());
        }
    }
    // Every stack, at its place: its custom name keyed as PCGen's name is ([`gear_name`]), else the
    // Create item's name, else the record.
    let custom_name = |item_id: &str| item_id.strip_prefix("custom:").and_then(|id| file.custom.equipment.iter().find(|r| r.id == id)).map(|r| gear_name(&r.name));
    let set = file.equipment_sets.active_set();
    let name_of = |key: &CopyKey| {
        let facts = file.equipment_sets.copies.get(&key.map_key());
        facts.and_then(|f| f.name.as_deref().map(|name| gear_key(catalog, name))).or_else(|| custom_name(&key.item_id)).unwrap_or_else(|| gear_name(key.item_id.rsplit(':').next().unwrap_or(&key.item_id)))
    };
    let mut gear: BTreeMap<String, u64> = BTreeMap::new();
    let mut weight: BTreeMap<String, f64> = BTreeMap::new();
    let sf_package = catalog.starfinder_package().filter(|_| starfinder);
    let weights = if starfinder { BTreeMap::new() } else { copy_weights(&chosen.equipment_selections, &file.equipment_sets, equipment_corpus()) };
    for (map_key, facts) in &file.equipment_sets.copies {
        let mut parts = map_key.rsplitn(3, '|');
        let (ordinal, bonus, item_id) = (parts.next().unwrap_or("0"), parts.next().unwrap_or("0"), parts.next().unwrap_or(""));
        let key = CopyKey { item_id: item_id.to_owned(), bonus: bonus.parse().unwrap_or(0), ordinal: ordinal.parse().unwrap_or(0) };
        let place = match location_of(set, &key) {
            Location::Slot { .. } | Location::Equipped => "equipped".to_owned(),
            Location::Carried => "carried".to_owned(),
            Location::NotCarried => "notcarried".to_owned(),
            Location::Inside { container } => name_of(&container),
        };
        // PCGen's QTY counts bundles; a stack counts pieces (E1.8), so compare in bundles.
        let line = format!("gear.{}@{place}", name_of(&key));
        let sf_weight = || sf_package.and_then(|package| sf_bulk_weight(package, &key.item_id, facts.quantity.unwrap_or(1)));
        if let Some(lbs) = weights.get(map_key).copied().or_else(|| custom_copy_weight(&file.custom.equipment, &key.item_id, facts.quantity.unwrap_or(1))).or_else(sf_weight) {
            *weight.entry(format!("{line}.weight")).or_insert(0.0) += lbs;
        }
        *gear.entry(line).or_insert(0) += u64::from(facts.quantity.unwrap_or(1) / record_base_quantity(&key.item_id));
    }
    out.extend(gear.into_iter().map(|(k, v)| (k, v.to_string())));
    // In the text PCGen's weight column prints.
    out.extend(weight.into_iter().map(|(k, v)| (k, weight_text(v))));
    if starfinder {
        // A weapon is named as its gear line is: a copy's custom name (`Cavitation pistol,
        // thermodynamic (Small)`), else its record.
        let named: BTreeMap<String, String> = file
            .equipment_sets
            .copies
            .iter()
            .filter_map(|(map_key, facts)| Some((map_key.rsplitn(3, '|').nth(2)?.to_owned(), gear_key(catalog, facts.name.as_deref()?))))
            .collect();
        out.insert("level".into(), chosen.class_levels.iter().map(|class| u32::from(class.level)).sum::<u32>().to_string());
        starfinder_totals(&input, &named, &mut out);
    }
    out
}

/// The Starfinder engine's totals (`map::starfinder_verdict`'s pipeline; the app's `compute_sheet`),
/// and every feat the engine holds (a pick's granted feat, as PCGen lists it); `named` is a weapon
/// record's copy name, keyed as its gear line.
fn starfinder_totals(input: &CharacterInput, named: &BTreeMap<String, String>, out: &mut BTreeMap<String, String>) {
    let package = catalog().for_game_mode("Starfinder").unwrap().starfinder_package().unwrap();
    let (build, loadout) = starfinder_build(package, input);
    let (build, _) = sf_abilities::with_item_bonuses(package, &build);
    let mut chassis = sf_chassis::compute(package, &build.chassis).expect("the chassis computes");
    let held = sf_defense::held(package, &build).expect("held");
    sf_chassis::fold_held(package, &mut chassis, &held);
    let defense = sf_defense::compute_with(package, &build, &held).expect("defense");
    let skills = sf_skills::compute_with(package, &build, &held).expect("skills");
    let spells = sf_spells::compute_with(package, &build, &held).expect("spells");
    let carried = sf_loadout::compute(package, &build, &loadout).expect("loadout");
    let attacks = sf_attack::compute_with(package, &held, &chassis.base_attack_bonus, &loadout.carried);
    for id in held.held.rules.keys().filter(|id| !held.held.removed.contains(*id)) {
        // A feat by its record; any other printed ability by its printed name (a record that is not
        // printed is a selector or a helper of one that is).
        match package.rule(id) {
            Some(rule) if rule.pool == "feat" => out.insert(format!("feat.{}", id_tail(id)), "held".into()),
            Some(rule) if rule.print && HELD_POOLS.contains(&rule.pool.as_str()) => out.insert(format!("{}.{}", rule.pool, parent_name(&rule.label)), "held".into()),
            _ => None,
        };
    }
    // A held feat's chosen skills (`Skill Focus` -> `engineering`), the feat's own offer, keyed as
    // [`feat_fields`] keys PCGen's.
    for (choice, options) in &build.choices {
        let Some(rule) = package.rule(choice).filter(|rule| rule.pool == "feat" && held.held.holds(choice)) else { continue };
        if matches!(&rule.offers, Some(offer) if offer.id == *choice && matches!(offer.from, codex::rules_core::sheet_rule::OptionSet::Skills(_))) {
            for option in options {
                out.insert(format!("feat.{}.{}", id_tail(choice), gear_name(option)), "held".into());
            }
        }
    }
    for (name, score) in ["STR", "DEX", "CON", "INT", "WIS", "CHA"].iter().zip(build.chassis.ability_scores) {
        out.insert(format!("stat.{name}"), score.to_string());
    }
    for (key, total) in [
        ("hp", &chassis.hit_points),
        ("stamina", &chassis.stamina),
        ("resolve", &chassis.resolve),
        ("bab", &chassis.base_attack_bonus),
        ("save.Fortitude", &chassis.fortitude),
        ("save.Reflex", &chassis.reflex),
        ("save.Will", &chassis.will),
        ("eac", &defense.eac),
        ("kac", &defense.kac),
        ("initiative", &defense.initiative),
        ("attack.melee", &attacks.melee),
        ("attack.ranged", &attacks.ranged),
        ("bulk", &carried.bulk),
        ("credits.spent", &carried.credits_spent),
    ] {
        out.insert(key.into(), total.total.to_string());
    }
    out.insert("acp".into(), defense.armor_check_penalty.to_string());
    for skill in &skills.skills {
        let id = id_tail(&skill.skill);
        if skill.total.is_some() {
            out.insert(format!("skill.{id}.ranks"), build.skill_ranks.get(&skill.skill).copied().unwrap_or(0).to_string());
        }
        out.insert(format!("skill.{id}"), skill.total.as_ref().map_or_else(|| "untrained".into(), |t| t.total.to_string()));
    }
    for casting in &spells {
        for level in &casting.levels {
            for (field, total) in [("per_day", &level.per_day), ("known", &level.known), ("dc", &level.save_dc)] {
                if let Some(t) = total {
                    out.insert(format!("spells.{}.{}.{field}", id_tail(&casting.class), level.level), t.total.to_string());
                }
            }
        }
    }
    for weapon in &attacks.weapons {
        let name = named.get(&weapon.item).cloned().unwrap_or_else(|| gear_name(weapon.item.rsplit(':').next().unwrap_or(&weapon.item)));
        out.insert(format!("weapon.{name}.attack"), weapon.attack.total.to_string());
        // The printed damage: the record's dice and the engine's bonus, as the sheet joins them.
        let bonus = if weapon.damage.total == 0 { String::new() } else { format!("{:+}", weapon.damage.total) };
        out.insert(format!("weapon.{name}.damage"), format!("{}{bonus}", weapon.dice.as_deref().unwrap_or("")));
        let category = match weapon.kind {
            SfAttackKind::Melee => "melee",
            SfAttackKind::Ranged => "ranged",
            SfAttackKind::Thrown => "thrown",
        };
        out.insert(format!("weapon.{name}.category"), category.into());
        if let Some(proficiency) = weapon_proficiency(package, &weapon.item) {
            out.insert(format!("weapon.{name}.proficiency"), proficiency);
        }
    }
}

/// A creature's natural attack, as PCGen names its gear line: `Claws (Natural/Primary)`.
fn is_natural_attack(long_name: &str) -> bool {
    long_name.contains("(Natural/")
}

/// The wizard's spellbook holds every 0-level spell of its list in the books the file loads; the import reads them as known spells,
/// keyed as [`codex_view`] keys a chosen spell. `class_ids` are the classes the file holds, `books` its books.
/// The converted books a PCGen file loads (`CAMPAIGN:<book name>` lines), as their folder ids
/// (`Advanced Player's Guide` -> `advanced_players_guide`).
fn file_books(pcg: &str) -> BTreeSet<String> {
    pcg.lines().filter_map(|line| line.strip_prefix("CAMPAIGN:")).map(|name| name.trim().to_ascii_lowercase().replace('\'', "").split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("_")).collect()
}

/// Whether a spell is in a book the file loads: the books that print it (the converted package's
/// `<book>:spell:<slug>` records) include one of `books`; a spell no converted book prints, or a file whose
/// books name no converted book, is not held back.
fn spell_in_books(key: &str, books: &BTreeSet<String>) -> bool {
    static PRINTED_IN: std::sync::OnceLock<BTreeMap<String, BTreeSet<String>>> = std::sync::OnceLock::new();
    let printed_in = PRINTED_IN.get_or_init(|| {
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for id in codex::rules_core::sheet_rule_package::package().as_ref().expect("the converted package loads").rules.keys().filter(|id| !id.contains('#')) {
            if let [book, "spell", slug] = id.split(':').collect::<Vec<_>>()[..] {
                out.entry(fold(slug)).or_default().insert(book.to_owned());
            }
        }
        out
    });
    let known_books = printed_in.values().flatten().filter(|book| books.contains(*book)).count() > 0;
    !known_books || printed_in.get(&fold(key)).is_none_or(|printed| printed.iter().any(|book| books.contains(book)))
}

/// The spells and powers a class knows automatically (`KNOWNSPELLS`: the psion's Detect Psionics, the
/// hunter's Summon Nature's Ally), as the engine holds them: the class record's held
/// `#known_spell_<spell>` lines, keyed as [`codex_view`] keys a chosen spell. The file saves no line
/// for them.
fn class_known_spell_fields(input: &CharacterInput, package: &SheetRulePackage) -> Vec<String> {
    use codex::rules_core::sheet_rule::{CharacterFacts, HeldSeed, render_held_unprinted, render_sheet};
    let (seed, facts) = (HeldSeed::from_record(input), CharacterFacts::from_record(input));
    render_sheet(package, &seed, &facts)
        .into_iter()
        .chain(render_held_unprinted(package, &seed, &facts))
        .filter_map(|line| Some(format!("spell.{}", fold(line.id.split_once("#known_spell_")?.1))))
        .collect()
}

fn wizard_cantrip_fields<'a>(class_ids: impl IntoIterator<Item = &'a str>, books: &BTreeSet<String>) -> Vec<String> {
    if !class_ids.into_iter().any(|id| id == "class:wizard") {
        return Vec::new();
    }
    let entries = codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries("class:wizard").unwrap_or_default();
    entries.into_iter().filter(|(key, level)| *level == 0 && spell_in_books(key, books)).map(|(key, _)| format!("spell.{}", id_tail(key))).collect()
}

/// A companion file (a mechanic's drone) is read through its master: the master's own import, with the
/// companion's picks on it. `folder` holds the master file the companion's `MASTER` line names.
fn import_file(pcg: &str, file_name: &str, folder: &Path) -> Result<ImportFile, String> {
    let master = companion_master_file(pcg).and_then(|name| Some((std::fs::read_to_string(folder.join(&name)).ok()?, name)));
    match master {
        Some((master, name)) => convert_onto_master(&master, &name, pcg, file_name, catalog()),
        None => convert(pcg, file_name, catalog()),
    }
}

/// The follower role a companion file's `MASTER` line names (`Drone`); `None` for a character's own file.
fn companion_kind(pcg: &str) -> Option<String> {
    Some(parse(pcg).iter().find(|line| line.key() == "MASTER")?.get("TYPE")?.to_owned())
}

/// A companion file's own sheet, as the engine computes the follower its master holds
/// (`sf_companion`): its race and class level, held feats and abilities, ability scores and totals,
/// keyed as [`pcgen_view`] keys PCGen's. A master that holds no such follower prints its race alone.
fn companion_view(kind: &str, file: &ImportFile) -> BTreeMap<String, String> {
    let mut out = BTreeMap::from([("race".to_owned(), fold(kind))]);
    let Some(package) = catalog().for_game_mode("Starfinder").ok().and_then(|c| c.starfinder_package()) else { return out };
    let (build, _) = starfinder_build(package, &character_input_of(file));
    let master = sf_defense::held(package, &build).expect("the master holds");
    let followers = sf_companion::follower_held(package, &master).expect("the followers hold");
    let Some(drone) = followers.iter().find(|f| f.facts.race.as_deref().is_some_and(|race| fold(race) == fold(kind))) else { return out };
    let totals = sf_companion::totals(package, drone).expect("the follower's totals");
    for id in drone.held.rules.keys().filter(|id| !drone.held.removed.contains(*id)) {
        match package.rule(id) {
            Some(_) if id.split(':').nth(1) == Some("class") && !id.contains('#') => out.insert(format!("class.{}", id_tail(id)), totals.level.to_string()),
            Some(rule) if rule.pool == "feat" => out.insert(format!("feat.{}", id_tail(id)), "held".into()),
            Some(rule) if rule.print && HELD_POOLS.contains(&rule.pool.as_str()) => out.insert(format!("{}.{}", rule.pool, parent_name(&rule.label)), "held".into()),
            _ => None,
        };
    }
    // A held feat's chosen skills, read from the follower's own picks (`Skill Focus` -> `computers`).
    for (choice, options) in &drone.facts.choices {
        let Some(rule) = package.rule(choice).filter(|rule| rule.pool == "feat" && drone.held.holds(choice)) else { continue };
        if matches!(&rule.offers, Some(offer) if offer.id == *choice && matches!(offer.from, codex::rules_core::sheet_rule::OptionSet::Skills(_))) {
            for (option, _) in options {
                out.insert(format!("feat.{}.{}", id_tail(choice), gear_name(option)), "held".into());
            }
        }
    }
    out.insert("level".into(), totals.level.to_string());
    for (name, score) in ["STR", "DEX", "CON", "INT", "WIS", "CHA"].iter().zip(totals.ability_scores) {
        if let Some(score) = score {
            out.insert(format!("stat.{name}"), score.to_string());
        }
    }
    for (key, total) in [
        ("hp", &totals.hit_points),
        ("stamina", &totals.stamina),
        ("resolve", &totals.resolve),
        ("bab", &totals.base_attack_bonus),
        ("save.Fortitude", &totals.fortitude),
        ("save.Reflex", &totals.reflex),
        ("save.Will", &totals.will),
        ("eac", &totals.eac),
        ("kac", &totals.kac),
        ("initiative", &totals.initiative),
        ("attack.melee", &totals.melee),
        ("attack.ranged", &totals.ranged),
    ] {
        out.insert(key.into(), total.total.to_string());
    }
    out.insert("acp".into(), totals.armor_check_penalty.to_string());
    // The import takes a companion file's ability lines only (`map::convert_onto_master`), so the follower
    // carries nothing, bought nothing and holds no credits of its own.
    // shortcut: a companion file's gear lines are not imported; read them here once the import takes them.
    for key in ["bulk", "credits.spent", "money"] {
        out.insert(key.into(), "0".into());
    }
    for skill in &totals.skills.skills {
        let id = id_tail(&skill.skill);
        if skill.total.is_some() {
            out.insert(format!("skill.{id}.ranks"), totals.skill_ranks.get(&skill.skill).copied().unwrap_or(0).to_string());
        }
        out.insert(format!("skill.{id}"), skill.total.as_ref().map_or_else(|| "untrained".into(), |t| t.total.to_string()));
    }
    out
}

/// One `explained.tsv` row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Explained {
    build: String,
    field: String,
    pcgen: String,
    codex: String,
    why: String,
    decision: String,
}

impl Explained {
    fn covers(&self, build: &str, field: &str, pcgen: &str, codex: &str) -> bool {
        let cell = |row: &str, value: &str| row == "*" || row == value;
        self.build == build
            && match self.field.strip_suffix('*') {
                Some(prefix) => field.starts_with(prefix),
                None => self.field == field,
            }
            && cell(&self.pcgen, pcgen)
            && cell(&self.codex, codex)
    }
}

/// The rulings of `path`. A committed ledger holds `ruled` rows only (`committed`); the operator's own
/// file, which this repo cannot edit, may hold older reasons, and those rows explain nothing.
fn ledger(path: &Path, committed: bool) -> Vec<Explained> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    text.lines()
        .skip(1)
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            assert_eq!(c.len(), 6, "{}: 6 tab-separated cells: {line:?}", path.display());
            let row = Explained { build: c[0].into(), field: c[1].into(), pcgen: c[2].into(), codex: c[3].into(), why: c[4].into(), decision: c[5].into() };
            if row.why != RULED {
                assert!(!committed, "{}: the one reason a difference may stand is `{RULED}`: {row:?}", path.display());
                return None;
            }
            assert!(row.decision.contains('§'), "{}: a ruled row names the section of the operator's ruling: {row:?}", path.display());
            Some(row)
        })
        .collect()
}

/// One build compared: `(field, pcgen, codex)` over the union of both views. A value one side lacks
/// reads `absent`, and differs.
fn compare(pcgen: &BTreeMap<String, String>, codex: &BTreeMap<String, String>) -> Vec<(String, String, String)> {
    let fields: BTreeSet<&String> = pcgen.keys().chain(codex.keys()).collect();
    fields
        .into_iter()
        .map(|f| (f.clone(), pcgen.get(f).cloned().unwrap_or_else(|| "absent".into()), codex.get(f).cloned().unwrap_or_else(|| "absent".into())))
        // PCGen's export leaves out a trained-only skill with no ranks (`VIEW=VISIBLE_EXPORT`); Codex
        // prints it untrained. The two say the same thing.
        .filter(|(f, p, c)| !(f.starts_with("skill.") && p == "absent" && c == "untrained"))
        // PCGen exports no proficiency group for a weapon whose record carries none of the game mode's
        // weapon categories (it prints `Non-Standard`), so there is nothing to compare the record's with.
        .filter(|(f, p, _)| !(f.ends_with(".proficiency") && p == "absent"))
        // An export made before the template held the language list (the committed ones) has none to compare.
        .filter(|(f, p, _)| !(f == "languages" && p == "absent"))
        .filter(|(f, p, _)| !(p == "absent" && is_not_carried_gear(f)))
        .collect()
}

/// A Not Carried gear line or its weight (`gear.<item>@notcarried`, `.weight`). Codex keeps Not Carried
/// gear on import; PCGen's export lists only the set's entries, so a line it lacks is kept and not compared.
fn is_not_carried_gear(field: &str) -> bool {
    field.starts_with("gear.") && (field.ends_with("@notcarried") || field.ends_with("@notcarried.weight"))
}

/// How many of Codex's Not Carried gear lines [`compare`] leaves out (PCGen's export lacks them); a
/// line's weight row is left out with it and not counted again.
fn not_carried_left_out(pcgen: &BTreeMap<String, String>, codex: &BTreeMap<String, String>) -> usize {
    codex.keys().filter(|f| f.starts_with("gear.") && f.ends_with("@notcarried") && !pcgen.contains_key(*f)).count()
}

/// A language list as both sides are compared: each name trimmed, sorted, joined by `, ` (PCGen's
/// `LANGUAGES` prints its sorted set so; Codex's bio holds the file's order).
fn language_list<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    names.into_iter().map(str::trim).filter(|name| !name.is_empty()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ")
}

/// The file's character name, as its export must carry it.
fn character_name(pcg: &str) -> String {
    parse(pcg).iter().find(|line| line.key() == "CHARACTERNAME").map(|line| line.value().trim().to_owned()).unwrap_or_default()
}

/// One build's comparison.
#[derive(Debug, Default)]
struct Compared {
    fields: usize,
    equal: usize,
    ruled: usize,
    /// Not Carried gear lines PCGen's export lacks, left out of the comparison ([`not_carried_left_out`]).
    not_carried: usize,
    /// Every difference no ruling covers: a `build, field, pcgen, codex` row of the committed list.
    differences: Vec<String>,
    /// An export key nothing reads; a ruled row that covers no difference.
    failures: Vec<String>,
}

/// Compares one build and applies its rulings. Writes both views to `PCG_PARITY_OUT/<build>.json`
/// when it is set (`compare.py`).
fn gate(build: &str, pcg: &str, folder: &Path, export: &str, rows: &[Explained]) -> Compared {
    let starfinder = pcg.lines().any(|line| line == "GAMEMODE:Starfinder");
    let name_key = if starfinder { "name=" } else { "NAME=" };
    let exported = export.lines().find_map(|line| line.strip_prefix(name_key)).unwrap_or("");
    assert_eq!(exported.trim(), character_name(pcg), "{build}: the export is of another character; re-run run.sh");
    let (mut pcgen, unread) = pcgen_view(export, starfinder);
    let codex = match import_file(pcg, &format!("{build}.pcg"), folder) {
        Ok(file) => match companion_kind(pcg) {
            Some(kind) => companion_view(&kind, &file),
            None => codex_view(&file, &file_books(pcg)),
        },
        // A refused file has none of PCGen's values: every one is a difference, and so is the refusal.
        Err(reason) => {
            pcgen.insert("import".into(), "computes".into());
            BTreeMap::from([("import".to_owned(), format!("refused: {}", reason.split(':').next().unwrap_or("")))])
        }
    };
    let compared = compare(&pcgen, &codex);
    if let Ok(dir) = std::env::var("PCG_PARITY_OUT") {
        std::fs::create_dir_all(&dir).expect("dump dir");
        let rows: Vec<[&str; 3]> = compared.iter().map(|(f, p, c)| [f.as_str(), p.as_str(), c.as_str()]).collect();
        std::fs::write(Path::new(&dir).join(format!("{build}.json")), serde_json::to_string_pretty(&rows).unwrap() + "\n").expect("writes");
    }
    let mine: Vec<&Explained> = rows.iter().filter(|row| row.build == build).collect();
    let mut used = vec![false; mine.len()];
    let mut out = Compared { fields: compared.len(), not_carried: not_carried_left_out(&pcgen, &codex), failures: unread.iter().map(|key| format!("{build}: the export's `{key}` is read by no arm of pcgen_view")).collect(), ..Compared::default() };
    for (field, pcgen, codex) in &compared {
        if pcgen == codex {
            out.equal += 1;
        } else if let Some(at) = mine.iter().position(|row| row.covers(build, field, pcgen, codex)) {
            used[at] = true;
            out.ruled += 1;
        } else {
            out.differences.push(format!("{build}\t{field}\t{pcgen}\t{codex}"));
        }
    }
    out.failures.extend(mine.iter().zip(used).filter(|(_, used)| !used).map(|(row, _)| format!("stale ruled row (covers no difference): {row:?}")));
    out
}

/// The rows of a committed difference list (`build, field, pcgen, codex` under a header line).
fn listed(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines().skip(1).filter(|line| !line.trim().is_empty()).map(str::to_owned).collect()
}

/// What the committed list and number say of the `measured` differences of the builds `compared`:
/// every failure, by name. `other` is the row count of the other gate's list.
fn verdict(measured: &BTreeSet<String>, compared: &BTreeSet<String>, listed: &[String], other: usize, count: usize) -> Vec<String> {
    let build_of = |row: &str| row.split('\t').next().unwrap_or("").to_owned();
    let held: BTreeSet<&String> = listed.iter().collect();
    let mut failures = Vec::new();
    if held.len() != listed.len() {
        failures.push(format!("{DIFFERENCES} holds a row twice"));
    }
    failures.extend(measured.iter().filter(|row| !held.contains(row)).map(|row| format!("a difference the committed list does not hold: {row}")));
    let gone = listed.iter().filter(|row| compared.contains(&build_of(row)) && !measured.contains(*row));
    failures.extend(gone.map(|row| format!("a listed difference is no longer measured (delete its row and lower {DIFFERENCE_COUNT}): {row}")));
    // A build this run could not read (no oracle checkout) keeps its listed rows.
    let total = measured.len() + listed.iter().filter(|row| !compared.contains(&build_of(row))).count() + other;
    if total > count {
        failures.push(format!("{total} differences, above the committed {count} ({DIFFERENCE_COUNT}): that number only goes down"));
    } else if total < count {
        failures.push(format!("{total} differences, below the committed {count}: lower {DIFFERENCE_COUNT} to {total}"));
    }
    failures
}

/// Every committed test character: `(folder name, its .pcg, its .values.txt)`.
fn committed_characters() -> Vec<(String, PathBuf, PathBuf)> {
    let mut folders: Vec<PathBuf> = std::fs::read_dir(repo_root().join(CHARACTERS)).expect("the test characters' folder").flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect();
    folders.sort();
    folders
        .into_iter()
        .map(|folder| {
            let with = |end: &str| {
                let found = std::fs::read_dir(&folder).unwrap().flatten().map(|entry| entry.path()).find(|path| path.to_string_lossy().ends_with(end));
                found.unwrap_or_else(|| panic!("{}: a test character holds a `{end}` file", folder.display()))
            };
            (folder.file_name().unwrap().to_string_lossy().into_owned(), with(".pcg"), with(".values.txt"))
        })
        .collect()
}

#[test]
fn pcg_import_parity_every_difference_is_listed_and_the_count_only_goes_down() {
    let harness = repo_root().join(HARNESS);
    let characters = committed_characters();
    let rows = ledger(&harness.join("explained.tsv"), true);
    let known: BTreeSet<&str> = SAMPLES.iter().copied().chain(characters.iter().map(|(name, _, _)| name.as_str())).collect();
    let unknown: Vec<_> = rows.iter().filter(|row| !known.contains(row.build.as_str())).collect();
    assert!(unknown.is_empty(), "ruled rows for no build: {unknown:?}");
    let samples = SAMPLES.iter().map(|sample| ((*sample).to_owned(), oracle_dir().join("code/testsuite/PCGfiles").join(format!("{sample}.pcg")), harness.join("exports").join(format!("{sample}.txt"))));
    let mut failures = Vec::new();
    let (mut measured, mut compared) = (BTreeSet::new(), BTreeSet::new());
    for (build, pcg, export_path) in samples.chain(characters.iter().cloned()) {
        let Ok(bytes) = std::fs::read(&pcg) else {
            println!("SKIPPED: {build}.pcg is absent at {} (decisions.md §22, P-9)", pcg.display());
            continue;
        };
        let export = std::fs::read_to_string(&export_path).unwrap_or_else(|e| panic!("{}: {e}; run run.sh", export_path.display()));
        let result = gate(&build, &String::from_utf8_lossy(&bytes), pcg.parent().unwrap_or(Path::new(".")), &export, &rows);
        println!("{build}: fields compared {}, equal {}, ruled {}, differences {}, Not Carried gear lines kept and not compared {}", result.fields, result.equal, result.ruled, result.differences.len(), result.not_carried);
        measured.extend(result.differences);
        failures.extend(result.failures);
        compared.insert(build);
    }
    operator_file(&mut failures);
    let fixtures = repo_root().join(CHARACTERS);
    if let Ok(dir) = std::env::var("PCG_PARITY_OUT") {
        let lines: Vec<&str> = std::iter::once("build\tfield\tpcgen\tcodex").chain(measured.iter().map(String::as_str)).collect();
        std::fs::write(Path::new(&dir).join(DIFFERENCES), lines.join("\n") + "\n").expect("writes the measured list");
    }
    let count: usize = std::fs::read_to_string(fixtures.join(DIFFERENCE_COUNT)).expect("the committed difference count").trim().parse().expect("one number");
    failures.extend(verdict(&measured, &compared, &listed(&fixtures.join(DIFFERENCES)), listed(&fixtures.join(SHEET_DIFFERENCES)).len(), count));
    println!("pcg_import_parity: {} of {} builds compared, {} differences (committed number, both gates: {count})", compared.len(), known.len(), measured.len());
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

/// Every operator sample (`decisions.md §10`, `common/operator_samples.rs`), each labelled
/// `operator-<n>` so no name is printed. Its export and its list (`parity/explained.tsv`) stay beside
/// it: nothing of the files enters the repo, and the differences are not held to the committed number.
/// A sample with no export fails; a difference fails unless its list holds it as ruled; an open-work
/// row is counted and fails; a listed row no longer measured fails.
fn operator_file(failures: &mut Vec<String>) {
    let samples = operator_samples::operator_samples();
    if samples.is_empty() {
        println!("SKIPPED: no operator .pcg under {} (decisions.md §10)", operator_samples::operator_samples_dir().display());
        return;
    }
    failures.extend(operator_samples::missing_exports(&samples));
    let list = samples[0].export.with_file_name("explained.tsv");
    let rows = operator_samples::operator_list(&list);
    failures.extend(operator_samples::rows_for_no_sample(&rows, &samples));
    for sample in &samples {
        let (Ok(bytes), Ok(export)) = (std::fs::read(&sample.pcg), std::fs::read_to_string(&sample.export)) else {
            println!("{}: no PCGen export (fails)", sample.label);
            continue;
        };
        let result = gate(&sample.label, &String::from_utf8_lossy(&bytes), sample.pcg.parent().unwrap_or(Path::new(".")), &export, &[]);
        let verdict = operator_samples::operator_verdict(&sample.label, &result.differences, &rows);
        println!(
            "{}: fields compared {}, equal {}, differences {}, ruled {}, open work rows {}, failing {}, Not Carried gear lines kept and not compared {}",
            sample.label,
            result.fields,
            result.equal,
            result.differences.len(),
            verdict.explained,
            verdict.open,
            result.differences.len() - verdict.explained,
            result.not_carried
        );
        failures.extend(result.failures);
        failures.extend(verdict.failures);
    }
}

fn view(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(field, value)| ((*field).to_owned(), (*value).to_owned())).collect()
}

#[test]
fn pcg_import_parity_a_value_codex_lacks_is_a_difference() {
    let compared = compare(&view(&[("hp", "30"), ("weapon.dagger.attack", "9/4")]), &view(&[("hp", "30")]));
    assert_eq!(compared, [("hp".to_owned(), "30".to_owned(), "30".to_owned()), ("weapon.dagger.attack".to_owned(), "9/4".to_owned(), "absent".to_owned())]);
    // Every attack of a full attack is read, not the first.
    assert_eq!(numbers("+9/+4").as_deref(), Some("9/4"));
}

/// `Spell Focus (Enchantment)` is read with its parameter: a Codex Spell Focus in another school is
/// a difference, not a match on the stem.
#[test]
fn pcg_import_parity_a_feat_parameter_that_differs_is_a_difference() {
    let (pcgen, _) = pcgen_view("FEAT.0.NAME=Spell Focus (Enchantment)\n", false);
    assert_eq!(pcgen.get("feat.spellfocus.enchantment").map(String::as_str), Some("held"), "{pcgen:?}");
    // Every target of a feat PCGen prints as one list is its own field.
    let (list, _) = pcgen_view("FEAT.0.NAME=Improved Critical (Greataxe, Kukri)\n", false);
    assert!(list.contains_key("feat.improvedcritical.greataxe") && list.contains_key("feat.improvedcritical.kukri"), "{list:?}");
    // A target is its sorted words, so PCGen's `Heavy Flail` meets Codex's `Flail, Heavy`.
    assert!(pcgen_view("FEAT.0.NAME=Weapon Focus (Heavy Flail)\n", false).0.contains_key("feat.weaponfocus.flail_heavy"));
    let compared = compare(&pcgen, &view(&[("feat.spellfocus", "held"), ("feat.spellfocus.evocation", "held")]));
    let differing: Vec<&str> = compared.iter().filter(|(f, p, c)| f.starts_with("feat.") && p != c).map(|(f, _, _)| f.as_str()).collect();
    assert_eq!(differing, ["feat.spellfocus.enchantment", "feat.spellfocus.evocation"]);
}

/// PCGen prints a feat line with no name (`FEAT.5.NAME=`); it holds no feat, so it is no field.
/// A Starfinder ability that names a chosen sub-option is read by its parent, as PCGen keys it.
#[test]
fn pcg_import_parity_a_sub_option_ability_is_read_by_its_parent_name() {
    assert_eq!(parent_name("Bypass (Computers)"), "bypass");
    assert_eq!(parent_name("Theme Knowledge (Int)"), "themeknowledge");
    assert_eq!(parent_name("Quick Patch"), "quickpatch");
}

/// A feat a worn item grants is read as held, with each target its record names, keyed like PCGen's.
#[test]
fn pcg_import_parity_a_granted_feat_is_read_with_its_targets() {
    let granted = [
        GrantedFeat { feat: "improved_critical".into(), targets: vec!["Longbow".into(), "Crossbow (Hand)".into()], source: "the worn Bracers".into() },
        GrantedFeat { feat: "uncanny_dodge".into(), targets: vec![], source: "the rogue class".into() },
    ];
    assert_eq!(granted_feat_fields(&granted), ["feat.improvedcritical", "feat.improvedcritical.longbow", "feat.improvedcritical.crossbow_hand", "feat.uncannydodge"]);
}

#[test]
fn pcg_import_parity_a_feat_line_with_no_name_is_no_feat() {
    let (pcgen, _) = pcgen_view("FEAT.0.NAME=\nFEAT.1.NAME=Dodge\n", false);
    assert!(!pcgen.contains_key("feat."), "{pcgen:?}");
    assert!(pcgen.contains_key("feat.dodge"), "{pcgen:?}");
}

/// `SMALL ARMS-Ranged` is read with its proficiency part: the freeze ray's record names the Longarms
/// group, so the two differ. `Non-Standard` is PCGen exporting no group, so no part is compared.
#[test]
fn pcg_import_parity_a_proficiency_part_that_differs_is_a_difference() {
    let (pcgen, unread) = pcgen_view("weapon.Freeze ray, glacial=+15|damage=5d4+10|category=SMALL ARMS-Ranged\n", true);
    assert_eq!(unread, Vec::<String>::new());
    assert_eq!(pcgen.get("weapon.freeze_glacial_ray.category").map(String::as_str), Some("ranged"), "{pcgen:?}");
    assert_eq!(pcgen.get("weapon.freeze_glacial_ray.proficiency").map(String::as_str), Some("smallarms"), "{pcgen:?}");
    let package = catalog().for_game_mode("Starfinder").unwrap().starfinder_package().unwrap();
    let codex = weapon_proficiency(package, "armory:equipment:freeze_ray_glacial");
    assert_eq!(codex.as_deref(), Some("longarms"));
    let compared = compare(&pcgen, &view(&[("weapon.freeze_glacial_ray.proficiency", codex.as_deref().unwrap())]));
    assert!(compared.contains(&("weapon.freeze_glacial_ray.proficiency".to_owned(), "smallarms".to_owned(), "longarms".to_owned())), "{compared:?}");
    let (unexported, _) = pcgen_view("weapon.Freeze ray, glacial=+15|damage=5d4+10|category=Non-Standard-Ranged\n", true);
    assert!(!unexported.contains_key("weapon.freeze_glacial_ray.proficiency"), "{unexported:?}");
    assert!(!compare(&unexported, &view(&[("weapon.freeze_glacial_ray.proficiency", "longarms")])).iter().any(|(f, _, _)| f.ends_with(".proficiency")));
}

#[test]
fn pcg_import_parity_names_a_difference_the_list_does_not_hold() {
    let row = |field: &str| format!("a_build\t{field}\t2\t1");
    let listed = [row("hp"), row("money")];
    let compared = BTreeSet::from(["a_build".to_owned()]);
    let measured: BTreeSet<String> = listed.iter().cloned().collect();
    assert_eq!(verdict(&measured, &compared, &listed, 3, 5), Vec::<String>::new(), "the listed differences, at the committed number, pass");
    // One more difference: named, and above the number.
    let mut injected = measured.clone();
    injected.insert(row("stat.STR"));
    let failures = verdict(&injected, &compared, &listed, 3, 5);
    assert!(failures.iter().any(|f| f.contains("does not hold: a_build\tstat.STR\t2\t1")), "{failures:?}");
    assert!(failures.iter().any(|f| f.contains("6 differences, above the committed 5")), "{failures:?}");
    // A difference traded for another keeps the count and still fails, by name.
    let traded: BTreeSet<String> = [row("hp"), row("stat.STR")].into();
    let failures = verdict(&traded, &compared, &listed, 3, 5);
    assert!(failures.iter().any(|f| f.contains("does not hold: a_build\tstat.STR")) && failures.iter().any(|f| f.contains("no longer measured") && f.contains("money")), "{failures:?}");
    // A fixed difference fails until its row is deleted and the number lowered.
    let fixed: BTreeSet<String> = [row("hp")].into();
    assert!(verdict(&fixed, &compared, &listed, 3, 5).iter().any(|f| f.contains("4 differences, below the committed 5")));
    // A build this run could not read keeps its rows.
    assert_eq!(verdict(&BTreeSet::new(), &BTreeSet::new(), &listed, 3, 5), Vec::<String>::new());
}

/// Every operator sample is read, labelled by its sorted place; one with no export fails; a difference
/// its list does not hold fails by name, and one its list holds as open work fails too.
#[test]
fn pcg_import_parity_every_operator_sample_is_read_and_held_to_its_list() {
    let dir = std::env::temp_dir().join(format!("codex-operator-samples-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("parity")).unwrap();
    for name in ["b sample.pcg", "a sample.pcg", "notes.txt"] {
        std::fs::write(dir.join(name), "").unwrap();
    }
    std::fs::write(dir.join("parity/b sample.txt"), "").unwrap();
    let samples = operator_samples::operator_samples_in(&dir, None);
    let missing = operator_samples::missing_exports(&samples);
    let narrowed = operator_samples::operator_samples_in(&dir, Some(&dir.join("b sample.pcg")));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(samples.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(), ["operator-1", "operator-2"], "both samples, by sorted place");
    assert_eq!(samples[1].export, dir.join("parity/b sample.txt"));
    assert_eq!(missing, ["operator-1: PCGen's export is absent under parity/ (run.sh --operator)"], "the sample with no export fails, by label");
    assert_eq!(narrowed.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(), ["operator-2"], "$CODEX_OPERATOR_PCG keeps the file's place");

    let row = |field: &str, why: &str, decision: &str| operator_samples::ListRow { build: "operator-2".into(), field: field.into(), pcgen: "2".into(), codex: "1".into(), why: why.into(), decision: decision.into() };
    let rows = [row("hp", "ruled", "§4 of the operator's ruling"), row("ac", "fixable", "a card will fix it"), row("money", "ruled", "§4")];
    let verdict = operator_samples::operator_verdict("operator-2", ["operator-2\thp\t2\t1", "operator-2\tac\t2\t1", "operator-2\tstat.STR\t2\t1"], &rows);
    assert_eq!((verdict.explained, verdict.open), (1, 1));
    assert!(verdict.failures.iter().any(|f| f == "a difference operator-2's list does not hold: operator-2\tstat.STR\t2\t1"), "{:?}", verdict.failures);
    assert!(verdict.failures.iter().any(|f| f.starts_with("open work (fixable)") && f.ends_with("operator-2\tac\t2\t1")), "{:?}", verdict.failures);
    assert!(verdict.failures.iter().any(|f| f.starts_with("a listed row no longer measured") && f.contains("money")), "{:?}", verdict.failures);
    assert_eq!(verdict.failures.len(), 3, "{:?}", verdict.failures);
}

/// A `codex-rule` row lets a difference stand only when it names the Codex rule and its ruling.
#[test]
fn pcg_import_parity_a_codex_rule_row_explains_only_when_it_names_the_rule_and_the_ruling() {
    let row = |why: &str, decision: &str| operator_samples::ListRow { build: "operator-1".into(), field: "f".into(), pcgen: "1".into(), codex: "2".into(), why: why.into(), decision: decision.into() };
    assert!(row("codex-rule", "CR-1, decisions.md D-5").explains());
    assert!(row("codex-rule", "CR-12 (decisions.md §5)").explains());
    assert!(!row("codex-rule", "codex-rule: Codex holds one Craft skill").explains(), "an old row with no named rule is open work");
    assert!(!row("codex-rule", "CR-1 only").explains(), "a rule with no ruling is open work");
    assert!(!row("ruled", "the operator said so").explains(), "a ruled row names its section");
    for open in ["fixable", "oracle-departs", "desktop-computes"] {
        assert!(!row(open, "§4, CR-1, D-5").explains(), "{open} is open work");
    }
}

/// Codex keeps a Not Carried gear line PCGen's export leaves out (it lists only the set's entries):
/// the line and its weight are not compared, and are counted. A Carried line PCGen lacks still differs.
#[test]
fn pcg_import_parity_a_not_carried_gear_line_is_kept_and_not_compared() {
    let pcgen = view(&[("gear.mule@notcarried", "1")]);
    let codex = view(&[("gear.mule@notcarried", "1"), ("gear.rod@notcarried", "1"), ("gear.rod@notcarried.weight", "5"), ("gear.rope@carried", "1")]);
    let differing: Vec<String> = compare(&pcgen, &codex).into_iter().filter(|(_, p, c)| p != c).map(|(f, _, _)| f).collect();
    assert_eq!(differing, ["gear.rope@carried"], "only the Carried line PCGen lacks differs");
    // One line left out (its weight row goes with it); the mule both sides hold is compared.
    assert_eq!(not_carried_left_out(&pcgen, &codex), 1);
}

#[test]
#[should_panic(expected = "the one reason a difference may stand is `ruled`")]
fn pcg_import_parity_a_committed_ledger_row_that_is_not_ruled_is_refused() {
    let path = std::env::temp_dir().join(format!("codex-parity-ledger-{}.tsv", std::process::id()));
    std::fs::write(&path, "build\tfield\tpcgen\tcodex\twhy\tdecision\na_build\thp\t2\t1\tfixable\ta card will fix it\n").unwrap();
    let rows = std::panic::catch_unwind(|| ledger(&path, true));
    let _ = std::fs::remove_file(&path);
    if let Err(panic) = rows {
        std::panic::resume_unwind(panic);
    }
}

/// A spell in a book that is a grant is not one the character chose: the race's (`Racial`), an item's
/// (`Magic Item`, or a book named for a gear line), `Innate` and `Class`. A spell in a book of the
/// character's own is chosen, and one in Known Spells only at a level its class has a number known.
#[test]
fn pcg_import_parity_a_spell_in_a_granted_book_is_not_chosen() {
    let gear: BTreeSet<&str> = ["Ring of Feather Falling"].into();
    let chosen = |book: &str, name: &str, known: bool| spell_is_chosen(book, name, known, &gear);
    for granted in ["Racial", "Magic Item", "Innate", "Class", "Ring of Feather Falling"] {
        assert!(!chosen("2", granted, true), "{granted}");
    }
    assert!(chosen("1", "Prepared Spells", false), "a book of the character's own");
    assert!(chosen("0", "Known Spells", true) && !chosen("0", "Known Spells", false));
    // A whole export: the racial spell and the item's spell read no field, the known spell does.
    let export = "SPELLBOOK.0.NAME=Known Spells\nSPELLBOOK.1.NAME=Racial\nSPELLBOOK.2.NAME=Ring of Feather Falling\nSPELLLISTKNOWN.0.1=3\n\
        pcg.gear.0=Ring of Feather Falling|qty=1|location=Equipped|long=Ring of Feather Falling\n\
        SPELLMEM.0.0.1.0.NAME=Bless\nSPELLMEM.0.1.0.0.NAME=Dancing Lights\nSPELLMEM.0.2.1.0.NAME=Feather Fall\n";
    let (pcgen, _) = pcgen_view(export, false);
    let spells: Vec<&str> = pcgen.keys().filter(|key| key.starts_with("spell.")).map(String::as_str).collect();
    assert_eq!(spells, ["spell.bless"]);
}

/// A class's own spell-like abilities sit in a book named for the class (`Inquisitor`), or `Class`
/// in any case (`CLASS`): PCGen grants them, the character did not choose them.
#[test]
fn pcg_import_parity_a_spell_in_a_book_named_for_a_held_class_is_not_chosen() {
    let export = "CLASS.0.NAME=Inquisitor\nSPELLBOOK.0.NAME=Known Spells\nSPELLBOOK.2.NAME=Inquisitor\nSPELLBOOK.3.NAME=CLASS\n\
        SPELLLISTKNOWN.1.1=3\nSPELLMEM.1.0.1.0.NAME=Bless\nSPELLMEM.0.2.0.0.NAME=Detect Chaos\nSPELLMEM.0.3.2.0.NAME=Summon Monster II\n";
    let (pcgen, _) = pcgen_view(export, false);
    let spells: Vec<&str> = pcgen.keys().filter(|key| key.starts_with("spell.")).map(String::as_str).collect();
    assert_eq!(spells, ["spell.bless"]);
}

/// PCGen's export lists an unchained class under its core class's name (`Monk`), so Codex keys it so.
#[test]
fn pcg_import_parity_an_unchained_class_is_keyed_by_its_core_name() {
    assert_eq!(class_field("class:unchained_monk"), "class.monk");
    assert_eq!(class_field("class:unchained_summoner"), "class.summoner");
    assert_eq!(class_field("class:fighter"), "class.fighter");
}

/// A copy's weight is the record's weight times the pieces the sets file states, as the sheet's load
/// weighs it: a chain shirt is 25 lb, two longswords 8 lb; a record the corpus does not hold has no
/// weight (its line reads `absent`), not 0.
#[test]
fn pcg_import_parity_a_gear_line_weighs_what_the_sheets_load_weighs() {
    let selection = |item_id: &str| EquipmentSelection { item_id: item_id.to_owned(), equipped_or_active: true, active_state: ActiveState::EquippedActive, applied_modifiers: Vec::new() };
    let selections = [selection("Chain Shirt (Base)"), selection("Longsword (Base)"), selection("No Such Item (Base)")];
    let keys = copy_keys(selections.iter().map(|s| (s.item_id.as_str(), 0)));
    let mut sets = EquipmentSets { schema: 1, active: "Default".to_owned(), sets: Vec::new(), copies: BTreeMap::new() };
    sets.copies.entry(keys[1].map_key()).or_default().quantity = Some(2);
    let core = GameSystem::Pathfinder1e.package_roots(&repo_root()).corpus.join("core_rulebook");
    let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: &core }]);
    let weights = copy_weights(&selections, &sets, &corpus);
    assert_eq!([weights.get(&keys[0].map_key()).copied(), weights.get(&keys[1].map_key()).copied(), weights.get(&keys[2].map_key()).copied()], [Some(25.0), Some(8.0), None], "{weights:?}");
}

/// A copy keeps its worn state while it is weighed: a carried spiked gauntlet beside a worn full plate
/// is part of the suit and weighs 0 (CRB Gauntlet), as the sheet's load weighs it; an absent copy is
/// still weighed at its record's weight.
#[test]
fn pcg_import_parity_a_gauntlet_beside_the_worn_suit_weighs_what_the_sheets_load_weighs() {
    let selection = |item_id: &str, active_state: ActiveState| EquipmentSelection { item_id: item_id.to_owned(), equipped_or_active: active_state == ActiveState::EquippedActive, active_state, applied_modifiers: Vec::new() };
    let suit = EquipmentSelection { applied_modifiers: vec!["Special Ability ~ +4 ~ Armor".to_owned()], ..selection("Full Plate", ActiveState::EquippedActive) };
    let selections = [suit, selection("Gauntlet (Spiked)", ActiveState::SelectedInactive), selection("Longsword (Base)", ActiveState::Absent)];
    let keys = copy_keys(selections.iter().map(|s| (s.item_id.as_str(), copy_bonus(s))));
    let sets = EquipmentSets { schema: 1, active: "Default".to_owned(), sets: Vec::new(), copies: BTreeMap::new() };
    let core = GameSystem::Pathfinder1e.package_roots(&repo_root()).corpus.join("core_rulebook");
    let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: &core }]);
    let weights = copy_weights(&selections, &sets, &corpus);
    assert_eq!([weights.get(&keys[1].map_key()).copied(), weights.get(&keys[2].map_key()).copied()], [Some(0.0), Some(4.0)], "{weights:?}");
}

/// PCGen prints a race with the SUBRACE of a template it holds after the race's own name
/// (`Dragon (Gold) (Great Wyrm)`: the age template `Great Wyrm`, `ce_templates.lst:948`). A race
/// record's name holds one parenthesised part at most, so a second one is the template's, not the race.
#[test]
fn pcg_import_parity_a_templates_subrace_is_not_part_of_the_race() {
    let (pcgen, _) = pcgen_view("RACE=Dragon (Gold) (Great Wyrm)\n", false);
    assert_eq!(pcgen.get("race").map(String::as_str), Some("dragongold"), "{pcgen:?}");
}

/// A class the file holds at level 0 (a creature's casting class, `CLASS:Sorcerer/Cleric
/// (Arcane)|LEVEL:0`, printed with an empty level) holds no level, so it is no class field.
#[test]
fn pcg_import_parity_a_class_held_at_level_0_is_no_class_field() {
    let (pcgen, _) = pcgen_view("pcg.class.Sorcerer/Cleric (Arcane)=\npcg.class.Dragon=30\n", false);
    let classes: Vec<&str> = pcgen.keys().filter(|key| key.starts_with("class.")).map(String::as_str).collect();
    assert_eq!(classes, ["class.dragon"], "{pcgen:?}");
}

/// A Create item weighs its record's weight per piece times its pieces (`Bite (Natural/Primary)`:
/// `WT:0.0`, so 0), as PCGen's line does; a copy of no Create item has no such weight.
#[test]
fn pcg_import_parity_a_create_items_line_weighs_its_records_weight() {
    let record = |id: &str, weight_lbs: Option<f64>| CustomRecord { id: id.to_owned(), name: id.to_owned(), description: String::new(), stats: Vec::new(), weight_lbs, price_gp: None, container_capacity_lbs: None, bonuses: Vec::new() };
    let records = [record("pcg-equipment-1", Some(0.0)), record("pcg-equipment-2", Some(1.5))];
    assert_eq!(custom_copy_weight(&records, "custom:pcg-equipment-1", 1), Some(0.0));
    assert_eq!(custom_copy_weight(&records, "custom:pcg-equipment-2", 3), Some(4.5));
    assert_eq!(custom_copy_weight(&records, "Longsword (Base)", 1), None);
}

/// A line's weight reads as PCGen prints it: 0.125 lb is 0.12 and 0.375 lb is 0.38 (a tie goes to
/// the even place), so a Small item of 0.125 lb is no difference; two weights apart by 0.014 lb still are.
#[test]
fn pcg_import_parity_a_weight_reads_as_pcgen_prints_it() {
    assert_eq!([0.125, 0.375, 0.625, 1.0, 2.5, 0.02].map(weight_text), ["0.12", "0.38", "0.62", "1", "2.5", "0.02"]);
    let (pcgen, _) = pcgen_view("pcg.gear.0=Cap|long=Cap|qty=1|location=Equipped|wt=0.12\n", false);
    assert_eq!(pcgen.get("gear.cap@equipped.weight").map(String::as_str), Some(weight_text(0.125).as_str()));
    assert_ne!(weight_text(0.134), weight_text(0.12));
}

/// A natural attack is a line in PCGen's gear list and no gear of the sheet's.
#[test]
fn pcg_import_parity_a_natural_attack_is_no_gear_line() {
    let export = "pcg.gear.0=Claws|long=Claws (Natural/Primary)|qty=1|location=Equipped|wt=0\npcg.gear.1=Dagger|long=Dagger|qty=1|location=Equipped|wt=1\n";
    let (pcgen, _) = pcgen_view(export, false);
    let gear: Vec<&str> = pcgen.keys().filter(|key| key.starts_with("gear.")).map(String::as_str).collect();
    assert_eq!(gear, ["gear.dagger@equipped", "gear.dagger@equipped.weight"]);
}

/// The wizard's spellbook holds each 0-level spell of its list; another class holds no such book.
#[test]
fn pcg_import_parity_a_wizard_holds_every_cantrip_of_its_list() {
    let books = file_books("CAMPAIGN:Core Rulebook\nCAMPAIGN:Ultimate Equipment\nCAMPAIGN:Advanced Player's Guide\n");
    assert_eq!(books, ["advanced_players_guide", "core_rulebook", "ultimate_equipment"].map(String::from).into());
    let fields = wizard_cantrip_fields(["class:fighter", "class:wizard"], &books);
    assert!(fields.contains(&"spell.acidsplash".to_owned()) && fields.contains(&"spell.magehand".to_owned()), "{fields:?}");
    assert!(!fields.contains(&"spell.magicmissile".to_owned()), "a 1st-level spell is no cantrip");
    assert!(wizard_cantrip_fields(["class:fighter"], &books).is_empty());
    // A cantrip of a book the file does not load is not in its spellbook; loading the book puts it there.
    assert!(!fields.contains(&"spell.hauntedfeyaspect".to_owned()) && !fields.contains(&"spell.oathofanonymity".to_owned()), "{fields:?}");
    let more = file_books("CAMPAIGN:Core Rulebook\nCAMPAIGN:Ultimate Combat\n");
    assert!(wizard_cantrip_fields(["class:wizard"], &more).contains(&"spell.hauntedfeyaspect".to_owned()));
}

/// A class's automatically known power (`KNOWNSPELLS`: the psion's Detect Psionics) is held as the
/// engine holds it, the class record's `#known_spell_` line, though the file saves no line for it.
#[test]
fn pcg_import_parity_a_class_known_spell_is_held() {
    let pcg = std::fs::read_to_string(repo_root().join(CHARACTERS).join("psion/psion.pcg")).expect("the psion file");
    let file = import_file(&pcg, "psion.pcg", &repo_root().join(CHARACTERS).join("psion")).expect("the psion imports");
    let package = codex::rules_core::sheet_rule_package::package().as_ref().expect("the converted package loads");
    let mut input = character_input_of(&file);
    assert_eq!(class_known_spell_fields(&input, package), ["spell.detectpsionics"]);
    assert_eq!(codex_view(&file, &file_books(&pcg)).get("spell.detectpsionics").map(String::as_str), Some("held"));
    input.chosen.class_levels.retain(|class| class.class_id != "class:psion");
    assert!(class_known_spell_fields(&input, package).is_empty(), "no psion level, no known power");
    // The hunter 14 knows Summon Nature's Ally I to V (VI is first cast at hunter 16).
    let pcg = std::fs::read_to_string(repo_root().join(CHARACTERS).join("hunter/hunter.pcg")).expect("the hunter file");
    let file = import_file(&pcg, "hunter.pcg", &repo_root().join(CHARACTERS).join("hunter")).expect("the hunter imports");
    let mut fields = class_known_spell_fields(&character_input_of(&file), package);
    fields.sort();
    assert_eq!(fields, ["i", "ii", "iii", "iv", "v"].map(|n| format!("spell.summonnaturesally{n}")));
}

/// A companion file is read through its master: the master's file beside it is the base, and the
/// companion's own view is its race, not the master's totals.
#[test]
fn pcg_import_parity_a_companion_file_is_read_through_its_master() {
    let drone = "CHARACTERNAME:R2\nMASTER:Mechanic|TYPE:Drone|FILE:mechanic.pcg\n";
    assert_eq!(companion_master_file(drone).as_deref(), Some("mechanic.pcg"));
    assert_eq!(companion_kind(drone).as_deref(), Some("Drone"));
    assert_eq!(companion_kind("CHARACTERNAME:Anyone\n"), None);
}

/// A Starfinder gear line's weight is its record's bulk times its pieces, as PCGen's weight column
/// prints it: `L` reads 0.1, a dash 0, a number as it is; a record the package does not hold has none.
#[test]
fn pcg_import_parity_a_starfinder_gear_line_weighs_its_records_bulk() {
    let package = catalog().for_game_mode("Starfinder").unwrap().starfinder_package().unwrap();
    assert_eq!(sf_bulk_weight(package, "core:equipment:efficient_bandolier", 1), Some(0.1));
    assert_eq!(sf_bulk_weight(package, "core:equipment:efficient_bandolier", 3), Some(0.3));
    assert_eq!(sf_bulk_weight(package, "core:equipment:aegis_series_squad", 1), Some(3.0));
    assert_eq!(sf_bulk_weight(package, "core:equipment:no_such_item", 1), None);
    // An augmentation states no bulk: it is part of the body, 0 (`sf_loadout`'s rule), as PCGen prints it.
    assert_eq!(sf_bulk_weight(package, "core:equipment:personal_upgrade_mk_3", 1), Some(0.0));
}

/// PCGen's language list (`pcg.languages=`, its `LANGUAGES` token, sorted and joined by `, `) is the
/// `languages` field, read in sorted order on both sides; the skill points left (`pcg.skillpoints.unused=`)
/// are the desktop gate's, no field here.
#[test]
fn pcg_import_parity_the_language_list_is_read_and_compared_with_the_bio_languages() {
    let export = "pcg.skillpoints.unused=3\npcg.languages=Common, Elven, Sylvan\n";
    let (pcgen, unread) = pcgen_view(export, false);
    assert!(unread.is_empty(), "{unread:?}");
    assert_eq!(pcgen.get("languages").map(String::as_str), Some("Common, Elven, Sylvan"), "{pcgen:?}");
    assert!(!pcgen.keys().any(|key| key.contains("skillpoints")), "{pcgen:?}");
    // A Starfinder export reads it too, and its key is no unread key.
    let (sf, unread) = pcgen_view(export, true);
    assert!(unread.is_empty() && sf.contains_key("languages"), "{sf:?} {unread:?}");
    // Codex's bio languages, in file order, are compared as a sorted list: a missing one differs.
    let codex = view(&[("languages", &language_list(["Sylvan", "Common"]))]);
    let languages = |compared: Vec<(String, String, String)>| compared.into_iter().filter(|(field, _, _)| field == "languages").collect::<Vec<_>>();
    assert_eq!(languages(compare(&pcgen, &codex)), [("languages".to_owned(), "Common, Elven, Sylvan".to_owned(), "Common, Sylvan".to_owned())]);
    assert_eq!(language_list(["Sylvan", "Elven", "Common"]), "Common, Elven, Sylvan");
}

/// A committed export made before the template held the language list compares no languages: the key
/// is compared only where the export holds it.
#[test]
fn pcg_import_parity_an_export_without_the_language_key_makes_no_row() {
    let (pcgen, _) = pcgen_view("pcg.gold=10\n", false);
    let compared = compare(&pcgen, &view(&[("money", "1000"), ("languages", "Common")]));
    assert!(compared.contains(&("money".to_owned(), "1000".to_owned(), "1000".to_owned())), "{compared:?}");
    assert!(!compared.iter().any(|(field, _, _)| field == "languages"), "{compared:?}");
}
