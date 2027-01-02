//! Spells (section 2, SD-40 E3.3: per class the caster level, the save DCs and spells per day the
//! engine computed, the used boxes and the spell names by level) and the Spellbook (section 4: one
//! entry per held spell, its fields and its full text, from the converted rules' spell line, else
//! the spell catalog's school and description).

use std::collections::BTreeMap;

use super::{derivation, words_of, SheetSources};
use crate::character_hub::{AcquisitionModeDto, ExplanationDto};
use crate::character_ledger::AdmittedKind;
use crate::class_spell_levels::knows_whole_list;
use crate::print::layout::NO_VALUE;
use crate::print::model::{Look, SheetBlock, SheetRow};
use codex::rules_core::codex_neutral_name::NAME_PREFIX;
use codex::rules_core::rules_catalog::class_spell_levels;
use codex::rules_core::{converted_prose, sheet_rule};

/// The source class id a spell takes when an override let it in (E6.1).
const OVERRIDE_SOURCE: &str = "override:spells_outside_class_list";

/// Each spell once, in the order first held, with every way the character holds it.
fn held_spells(sources: &SheetSources) -> Vec<(String, Vec<&'static str>, Vec<String>)> {
    let mut held: Vec<(String, Vec<&'static str>, Vec<String>)> = Vec::new();
    for selection in &sources.loaded.spells_selected {
        let mode = match selection.acquisition_mode {
            AcquisitionModeDto::Known => "Known",
            AcquisitionModeDto::Prepared => "Prepared",
            AcquisitionModeDto::Granted => "Granted",
        };
        let index = match held.iter().position(|(id, _, _)| id == &selection.spell_id) {
            Some(index) => index,
            None => {
                held.push((selection.spell_id.clone(), Vec::new(), Vec::new()));
                held.len() - 1
            }
        };
        let (_, modes, sources_of) = &mut held[index];
        if !modes.contains(&mode) {
            modes.push(mode);
        }
        let class = selection.source_class_id.strip_prefix("class:").unwrap_or(&selection.source_class_id);
        if selection.source_class_id != OVERRIDE_SOURCE && !sources_of.iter().any(|known| known == class) {
            sources_of.push(class.to_owned());
        }
    }
    held
}

/// A spell's level for the class that holds it: that class's own spell list (as the Spells tab
/// reads it, `list_class_spell_levels`), else the record's lowest level across classes. `true`: the
/// class has no spell list ingested, or an override let the spell in.
fn spell_level(class: &str, spell: &str) -> (Option<u8>, bool) {
    let list = class_spell_levels::class_spell_list_entries(class);
    if let Some(entries) = &list {
        if let Some((_, level)) = entries.iter().find(|(key, _)| key.eq_ignore_ascii_case(spell)) {
            return (Some(*level), false);
        }
    }
    let lowest = codex::rules_core::spell_resolver::spell_catalog_rows().iter().find(|row| row.key.eq_ignore_ascii_case(spell)).and_then(|row| row.level);
    (lowest, list.is_none())
}

/// The name a spell prints: its key, else, for a key that is an internal stand-in, the name its
/// converted rule states. A record whose name is withheld (product identity) prints as its school
/// and book (`Unnamed conjuration spell (Inner Sea Intrigue)`), never as the stand-in.
fn printed_name(spell: &str) -> String {
    let Some(source) = spell.strip_prefix(NAME_PREFIX) else { return spell.to_owned() };
    let source = source.trim_start_matches(" (spell_");
    let Some(package) = converted_prose::package() else { return "Unnamed spell".to_owned() };
    let books = package.rules_of_kind("spell").map(|rule| rule.provenance.book.as_str());
    let Some(book) = books.filter(|book| source.strip_prefix(book).is_some_and(|rest| rest.starts_with('_'))).max_by_key(|book| book.len()) else {
        return "Unnamed spell".to_owned();
    };
    let rule = converted_prose::rule_id_by_source_row(book, "spell", spell).and_then(|id| package.rule(&id));
    if let Some(rule) = rule.filter(|rule| !rule.label.starts_with(NAME_PREFIX)) {
        return sheet_rule::display_label(rule);
    }
    let row = codex::rules_core::spell_resolver::spell_catalog_rows().iter().find(|row| row.key == spell);
    let school = row.and_then(|row| row.school.as_ref()).map(|school| format!("{} ", school.to_lowercase())).unwrap_or_default();
    format!("Unnamed {school}spell ({})", book.split('_').map(words_of).collect::<Vec<_>>().join(" "))
}

/// The class token of a spells-per-day row id, its spell level and whether it is the total (else the
/// class table's base column): `class_spell.wizard.total_spells_per_day.spell_level_3`,
/// `class_spell.acg.investigator.base_extracts_per_day.extract_level_1`,
/// `class_chassis.sorcerer.spontaneous.total_spells_per_day.spell_level_1` (the Spells tab's
/// `PER_DAY_ID`, `spellsPerDayModel.ts`).
fn per_day_id(id: &str) -> Option<(&str, u8, bool)> {
    let rest = id.strip_prefix("class_spell.").or_else(|| id.strip_prefix("class_chassis."))?;
    let parts: Vec<&str> = rest.split('.').collect();
    let [.., before, kind, level] = parts.as_slice() else { return None };
    let level = level.strip_prefix("spell_level_").or_else(|| level.strip_prefix("extract_level_"))?.parse().ok()?;
    let total = match *kind {
        "total_spells_per_day" | "total_extracts_per_day" => true,
        "base_spells_per_day" | "base_extracts_per_day" => false,
        _ => return None,
    };
    let class = if matches!(*before, "spontaneous" | "partial_caster") { parts.get(parts.len().checked_sub(4)?)? } else { before };
    Some((class, level, total))
}

/// The class token and spell level of a spells-known row id (the Spells tab's `KNOWN_ID`,
/// `spellDialogModel.ts`): `class_chassis.sorcerer.spontaneous.spells_known.spell_level_1`,
/// `class_spell.apg.oracle.spells_known.spell_level_2`.
fn known_id(id: &str) -> Option<(&str, u8)> {
    let rest = id.strip_prefix("class_spell.").or_else(|| id.strip_prefix("class_chassis."))?;
    let (before, level) = rest.split_once(".spells_known.spell_level_")?;
    let before = before.strip_suffix(".spontaneous").unwrap_or(before);
    Some((before.rsplit('.').next()?, level.parse().ok()?))
}

/// The class token and the row of a psionic class's manifesting row id (the Spells tab's `POWER_ID`,
/// `spellsTabModel.ts`): `class_feature.untabled.psion.psion_manifesting.power_points` is
/// `("psion", "power_points")`.
fn power_id(id: &str) -> Option<(&str, &str)> {
    let rest = id.strip_prefix("class_feature.untabled.")?;
    let (token, rest) = rest.split_once('.')?;
    let what = rest.strip_prefix(token)?.strip_prefix("_manifesting.")?;
    matches!(what, "power_points" | "powers_known" | "max_power_level").then_some((token, what))
}

/// A spell's component codes verbatim (`V, S, M`), as the Spells tab shows them (the spell catalog's,
/// from the converted rule's `Components` line; a power's from its own rule's); empty when the record states none.
fn components(spell: &str) -> String {
    let row = codex::rules_core::spell_resolver::spell_catalog_rows().iter().find(|row| row.key.eq_ignore_ascii_case(spell));
    let power = || crate::spell_catalog::power_entries().iter().find(|row| row.key.eq_ignore_ascii_case(spell)).and_then(|row| row.components.clone());
    row.map_or_else(power, |row| crate::spell_catalog::components_for(row.book, row.key)).unwrap_or_default()
}

/// One casting class's lines: its caster level, its per-day, spells-known and save-DC rows by spell
/// level, and the spells it holds (name, level, how held).
#[derive(Default)]
struct Caster<'a> {
    token: String,
    caster_level: Option<&'a ExplanationDto>,
    per_day: BTreeMap<u8, &'a ExplanationDto>,
    known: BTreeMap<u8, &'a ExplanationDto>,
    dc: BTreeMap<u8, &'a ExplanationDto>,
    /// A psionic class's `power_points`, `powers_known` and `max_power_level` rows.
    powers: BTreeMap<&'static str, &'a ExplanationDto>,
    spells: Vec<(String, Option<u8>, Vec<&'static str>)>,
    lowest: bool,
}

/// The Spells block (section 2): per class, its caster level, then per spell level the save DC, the
/// spells per day (the engine's rows) and how many spells it knows / has prepared at that level
/// (`N of M / P` where the engine caps the number known at M); then each spell it knows, with its
/// component codes and its tick boxes: one per spell per day of its level, one at level 0, none at a
/// level it has no slot for. A caster who prepares from the whole class list knows every spell of
/// the list at its castable levels; that list is made here and never joins the character's picks. A
/// caster who knows spells also has a tick box per spell per day on the level's own line, as it
/// spends slots by level; a caster who prepares has none there. Then "Spells from items": each
/// `item_spell.*` row's rule, verbatim, with one tick box per daily use. A psionic class prints,
/// under its line, its power point total with a blank box per point, the powers it knows of the
/// engine's count and its highest power level; its powers print by power level as spells do. The
/// page prints the rule; it does not track use.
pub fn spells(sources: &SheetSources) -> SheetBlock {
    let mut casters: Vec<Caster> = Vec::new();
    let caster = |casters: &mut Vec<Caster>, token: &str| -> usize {
        casters.iter().position(|caster| caster.token == token).unwrap_or_else(|| {
            casters.push(Caster { token: token.to_owned(), ..Caster::default() });
            casters.len() - 1
        })
    };
    for selection in &sources.loaded.spells_selected {
        let mode = match selection.acquisition_mode {
            AcquisitionModeDto::Known => "Known",
            AcquisitionModeDto::Prepared => "Prepared",
            AcquisitionModeDto::Granted => "Granted",
        };
        let (token, class_id) = if selection.source_class_id == OVERRIDE_SOURCE {
            (OVERRIDE_SOURCE, "")
        } else {
            (selection.source_class_id.rsplit(':').next().unwrap_or(&selection.source_class_id), selection.source_class_id.as_str())
        };
        let index = caster(&mut casters, token);
        let held = &mut casters[index];
        match held.spells.iter_mut().find(|(spell, _, _)| spell == &selection.spell_id) {
            Some((_, _, modes)) if !modes.contains(&mode) => modes.push(mode),
            Some(_) => {}
            None => {
                let (level, lowest) = spell_level(class_id, &selection.spell_id);
                held.lowest |= lowest;
                held.spells.push((selection.spell_id.clone(), level, vec![mode]));
            }
        }
    }
    for row in &sources.loaded.explanations {
        if let Some((token, level, total)) = per_day_id(&row.id) {
            let index = caster(&mut casters, token);
            let slot = casters[index].per_day.entry(level).or_insert(row);
            // A total wins over the class table's base column (the Spells tab's rule).
            if total && !slot.id.contains(".total_") {
                *slot = row;
            }
        } else if let Some((token, level)) = known_id(&row.id) {
            let index = caster(&mut casters, token);
            casters[index].known.insert(level, row);
        } else if let Some((token, what)) = power_id(&row.id) {
            let index = caster(&mut casters, token);
            let what = match what {
                "power_points" => "power_points",
                "powers_known" => "powers_known",
                _ => "max_power_level",
            };
            casters[index].powers.insert(what, row);
        }
    }
    // The caster level and the save DCs, for the classes that hold slots or spells.
    for row in &sources.loaded.explanations {
        let Some((token, what)) = row.id.strip_prefix("class_chassis.").and_then(|rest| rest.split_once('.')) else { continue };
        // A spontaneous caster's rows sit under `.spontaneous.` (`class_chassis.sorcerer.spontaneous.spell_save_dc.spell_level_1`).
        let what = what.strip_prefix("spontaneous.").unwrap_or(what);
        let Some(caster) = casters.iter_mut().find(|caster| caster.token == token) else { continue };
        if what == "caster_level" {
            caster.caster_level = Some(row);
        } else if let Some(level) = what.strip_prefix("spell_save_dc.spell_level_").and_then(|level| level.parse().ok()) {
            caster.dc.insert(level, row);
        }
    }
    let mut rows: Vec<SheetRow> = Vec::new();
    for caster in &mut casters {
        let class_id = format!("class:{}", caster.token);
        let whole_list = knows_whole_list(&class_id);
        let list = if whole_list { class_spell_levels::class_spell_list_entries(&class_id).unwrap_or_default() } else { Vec::new() };
        for (spell, level) in &list {
            let castable = caster.per_day.get(level).is_some_and(|row| row.value > 0);
            if castable && !caster.spells.iter().any(|(held, _, _)| held.eq_ignore_ascii_case(spell)) {
                caster.spells.push(((*spell).to_owned(), Some(*level), vec!["Known"]));
            }
        }
        // A held spell the whole list lacks, that no feature grants: its level is another class's, so
        // this class's slots and counts do not apply to it.
        let off_list = |spell: &str, modes: &[&str]| !list.is_empty() && !modes.contains(&"Granted") && !list.iter().any(|(key, _)| key.eq_ignore_ascii_case(spell));
        let caster = &*caster;
        let name = if caster.token == OVERRIDE_SOURCE { "Outside the class list".to_owned() } else { words_of(&caster.token) };
        let mut class = match caster.caster_level {
            Some(row) => SheetRow::new(name, [row.value.to_string()]).derived(vec![derivation(row)]),
            None => SheetRow::new(name, Vec::<String>::new()),
        };
        if caster.lowest {
            class = class.with_notes(["Levels marked by a spell's lowest level across classes: no spell list for this class.".to_owned()]);
        }
        rows.push(class.of_kind("class"));
        // A psionic class: its power point total with that many blank boxes to tick off, the powers
        // it knows of the engine's count (with the Custom tab's grants) and its highest power level.
        if let Some(points) = caster.powers.get("power_points") {
            let held = caster.spells.iter().filter(|(_, _, modes)| modes.contains(&"Known")).count();
            let known = caster.powers.get("powers_known").map_or_else(|| NO_VALUE.to_owned(), |row| row.value.to_string());
            let grants: Vec<_> = (0..=9).flat_map(|level| sources.grant_steps(&format!("spells_known:{}:{level}", caster.token))).collect();
            let highest = caster.powers.get("max_power_level").map_or_else(|| NO_VALUE.to_owned(), |row| row.value.to_string());
            let derived = caster.powers.values().map(|row| derivation(row)).chain(grants).collect();
            rows.push(SheetRow::new("Power points per day", [points.value.to_string(), format!("{held} of {known}"), highest]).of_kind("powers").derived(derived));
        }
        // A manifester's cap is its one powers-known row (the line above); its class record's per-level
        // known table is no per-level cap (the Spells tab's rule), and its levels are power levels.
        let manifester = !caster.powers.is_empty();
        let known_of = |level: u8| caster.known.get(&level).filter(|_| !manifester);
        // A caster with slots and no spells-known row prepares its spells.
        let prepares = !manifester && caster.known.is_empty() && !caster.per_day.is_empty();
        let known_levels = caster.known.iter().filter(|(_, row)| !manifester && row.value > 0).map(|(level, _)| *level);
        let levels: std::collections::BTreeSet<u8> = caster.per_day.keys().copied().chain(known_levels).chain(caster.spells.iter().filter_map(|(_, level, _)| *level)).collect();
        for level in levels {
            let count = |mode: &str| caster.spells.iter().filter(|(_, at, modes)| *at == Some(level) && modes.contains(&mode)).count();
            let per_day = caster.per_day.get(&level);
            let dc = caster.dc.get(&level);
            let known = known_of(level);
            let value = |row: Option<&&ExplanationDto>| row.map_or_else(|| NO_VALUE.to_owned(), |row| row.value.to_string());
            // A caster who knows spells: the number known is the engine's row, beside the count held.
            let held = match known {
                None if whole_list => caster.spells.iter().filter(|(spell, at, modes)| *at == Some(level) && !off_list(spell, modes)).count().to_string(),
                Some(row) => format!("{} of {} / {}", count("Known"), row.value, count("Prepared")),
                None => format!("{} / {}", count("Known"), count("Prepared")),
            };
            let label = if manifester { format!("Power level {level}") } else { format!("Level {level}") };
            let slots = if prepares { String::new() } else { value(per_day) };
            let mut line = SheetRow::new(label, [value(dc), value(per_day), held, slots]).of_kind("level");
            if per_day.is_some_and(|row| !row.id.contains(".total_")) {
                line = line.with_notes(["Spells per day: the class table only, bonus spells not included.".to_owned()]);
            }
            let grants = sources.grant_steps(&format!("spells_known:{}:{level}", caster.token));
            if dc.is_some() || per_day.is_some() || known.is_some() || !grants.is_empty() {
                line = line.derived(dc.into_iter().chain(per_day).chain(known).map(|row| derivation(row)).chain(grants).collect());
            }
            rows.push(line);
        }
        let mut spells: Vec<(String, &(String, Option<u8>, Vec<&'static str>))> = caster.spells.iter().map(|held| (printed_name(&held.0), held)).collect();
        // The whole list prints by name; a character's own picks keep the order they were taken in.
        spells.sort_by_cached_key(|(name, (_, level, _))| (level.unwrap_or(u8::MAX), if whole_list { name.to_lowercase() } else { String::new() }));
        for (name, (spell, level, modes)) in spells {
            let mut tags = sources.override_tags(AdmittedKind::Spell, spell);
            if caster.token == OVERRIDE_SOURCE && tags.is_empty() {
                tags.push(super::override_tag(crate::character_ledger::OverrideFlag::SpellsOutsideClassList));
            }
            // Known and prepared are the level line's counts; a spell a feature grants says so.
            if modes.contains(&"Granted") {
                tags.push("Granted".to_owned());
            }
            let outside = off_list(spell, modes);
            if outside && tags.is_empty() {
                tags.push("not on the class list".to_owned());
            }
            let slots = level.and_then(|level| caster.per_day.get(&level)).map_or(0, |row| row.value);
            let boxes = match level {
                _ if outside => 0,
                // A level-0 spell is not used up; a class with a spells-known table states no count for it.
                Some(0) if slots > 0 || known_of(0).is_some_and(|row| row.value > 0) => 1,
                Some(0) | None => 0,
                Some(_) => slots,
            };
            let boxes = if boxes > 0 { boxes.to_string() } else { String::new() };
            let level = level.map_or_else(|| NO_VALUE.to_owned(), |level| level.to_string());
            rows.push(SheetRow::new(name, [level, components(spell), boxes]).of_kind("spell").with_notes(tags));
        }
    }
    if rows.is_empty() {
        rows.push(SheetRow::new("No spell is known.", Vec::<String>::new()));
    }
    // Spells from items: each item spell's rule, and as many tick boxes as its uses per day (none for
    // charges, a single use or at will: the rule says how often, the page does not track it).
    for row in sources.loaded.explanations.iter().filter(|row| row.id.starts_with("item_spell.")) {
        let daily = if row.value > 0 && row.detail.contains("/day") { row.value.to_string() } else { String::new() };
        rows.push(SheetRow::new(row.detail.clone(), [daily]).of_kind("item").derived(vec![derivation(row)]));
    }
    SheetBlock::new("Spells", rows).in_look(Look::Spells)
}

/// The fields of a Spellbook entry, in print order: the captions the `spellbook` look prints and,
/// but for School and Level, the spell rule's own stat-block labels (`<label>: <words>` lines of its
/// sheet line).
const CARD_FIELDS: [&str; 9] = ["School", "Level", "Casting time", "Components", "Range", "Target or area", "Duration", "Saving throw", "Spell resistance"];

/// The Spellbook (SD-40 E3.3, section 4; R3: PCGen's 3x5 cards as the picture): one entry per held
/// spell, its name, the `CARD_FIELDS` and its text, from the converted rules' spell line (each
/// stat-block line lifted into its field), else the spell catalog's school and description.
pub fn spellbook(sources: &SheetSources) -> SheetBlock {
    let catalog = codex::rules_core::spell_resolver::spell_catalog_rows();
    let mut rows = Vec::new();
    for (spell, _, classes) in held_spells(sources) {
        // By the rule's id first (`<book>:spell:<slug>`): a rule's label can carry a suffix the name lacks.
        let (spell_tail, power_tail) = (format!(":spell:{}", super::feats::feat_slug(&spell)), format!(":power:{}", super::feats::feat_slug(&spell)));
        let is_spell_line = |line: &&crate::character_hub::SheetLineDto| matches!(line.kind.as_str(), "spell" | "power");
        let line = sources
            .loaded
            .sheet_lines
            .iter()
            .filter(is_spell_line)
            .find(|line| line.id.ends_with(&spell_tail) || line.id.ends_with(&power_tail))
            .or_else(|| sources.loaded.sheet_lines.iter().filter(is_spell_line).find(|line| line.label.eq_ignore_ascii_case(&spell)));
        let record = catalog.iter().find(|row| row.key.eq_ignore_ascii_case(&spell));
        let power = crate::spell_catalog::power_entries().iter().find(|row| row.key.eq_ignore_ascii_case(&spell));
        let mut fields: Vec<String> = vec![String::new(); CARD_FIELDS.len()];
        let (mut subschool, mut descriptor) = (None, None);
        let mut text: Vec<String> = Vec::new();
        for words in line.map(|line| line.prose.as_str()).unwrap_or_default().lines() {
            let stat = words.split_once(": ").filter(|(label, _)| CARD_FIELDS.contains(label) || matches!(*label, "Subschool" | "Descriptor"));
            // The first line of a label is the spell's: a record's later `School: FireSchool` or
            // `Descriptor: WoodSchool` line is its elemental-school tag, not a fact the card prints.
            match stat {
                Some(("Subschool", value)) => subschool = subschool.or(Some(value)),
                Some(("Descriptor", value)) => descriptor = descriptor.or(Some(value)),
                Some((label, value)) => {
                    let field = &mut fields[CARD_FIELDS.iter().position(|field| *field == label).expect("a card field")];
                    if field.is_empty() {
                        value.clone_into(field);
                    }
                }
                None => text.push(words.to_owned()),
            }
        }
        if fields[0].is_empty() {
            fields[0] = record.and_then(|row| row.school.clone()).or_else(|| power.and_then(|row| row.school.clone())).unwrap_or_default();
        }
        // `Evocation (Teleportation) [Fire]`, the way the books print a school.
        if let Some(subschool) = subschool {
            fields[0] = format!("{} ({subschool})", fields[0]).trim_start().to_owned();
        }
        if let Some(descriptor) = descriptor {
            fields[0] = format!("{} [{descriptor}]", fields[0]).trim_start().to_owned();
        }
        fields[1] = classes
            .iter()
            .map(|class| format!("{} {}", words_of(class), spell_level(&format!("class:{class}"), &spell).0.map_or_else(|| NO_VALUE.to_owned(), |level| level.to_string())))
            .collect::<Vec<_>>()
            .join(", ");
        for field in &mut fields {
            if field.trim().is_empty() {
                *field = NO_VALUE.to_owned();
            }
        }
        if text.iter().all(|words| words.trim().is_empty()) {
            let words = record.and_then(|row| row.description).map(str::to_owned).or_else(|| power.and_then(|row| row.description.clone()));
            text = vec![words.unwrap_or_else(|| "The rules data hold no text for this spell.".to_owned())];
        }
        rows.push(SheetRow::new(spell, fields).of_kind("spell").with_notes(text));
    }
    // The captions come last: the block's first words are its first spell's name.
    if rows.is_empty() {
        rows.push(SheetRow::new("No spell is known.", Vec::<String>::new()));
    } else {
        rows.push(SheetRow::new("Spell", CARD_FIELDS.map(str::to_owned)).of_kind("captions"));
    }
    SheetBlock::new("Spellbook", rows).in_look(Look::Spellbook).on_new_page()
}
