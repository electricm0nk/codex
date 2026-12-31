//! Pathfinder whole-character parity at the desktop.
//!
//! The sidecar's gate (`crates/codex-ingest/tests/pcg_import_parity.rs`) cannot link this crate, so it
//! compares what the importer reads and leaves every Pathfinder total to this gate. Here each Pathfinder
//! sample (`pf_*.pcg` under `$PCGEN_REPO_DIR/code/testsuite/PCGfiles`), every committed test character
//! (a folder of `tests/fixtures/pcg_characters/`) and, on the operator's machine, the operator's file
//! go the way a player's import goes: the converter the sidecar runs, the app's `import_pcg_json` into
//! a fresh root, then `load_saved_character_at_root`. The sheet's own numbers -- the effective ability
//! scores and the engine's explanation rows -- are compared with PCGen's export of the same file (the
//! real engine at the pin).
//!
//! **Every exported value is compared.** [`pcgen_view`] turns each line of the export into a field, or
//! names it a label, a count, prose, or a line the sidecar's gate compares; a key it does not know
//! fails the test. A value the sheet does not have reads `absent` and is a difference: a weapon only
//! PCGen lists, each attack of a full attack after the first, a refused import's every value. The class
//! list a prepared caster casts from (book 0 at a level with no number known) is compared spell by
//! spell (`classlist.<class>.<spell>`, its level) with the class list the app offers
//! (`list_class_spell_levels`) for the class the importer maps PCGen's to, when the imported sheet
//! holds that class; a spell's own numbers (caster level, times, DC) are compared only for a spell the
//! character chose or prepared, not for each spell of the class list. A spell PCGen adds to the class
//! list from a domain, bloodline or archetype is a difference: the app's list is the class's own.
//!
//! **A difference is a row of `tests/fixtures/pcg_characters/differences-sheet.tsv`** (`build, field,
//! pcgen, codex`). A test fails on a measured difference the list does not hold (it names the row) and
//! on a listed row no longer measured (delete the row and lower the count). The rows of this list and
//! of the sidecar's `differences-import.tsv` together are the number in `difference-count.txt`, which
//! only goes down.
//!
//! **One reason lets a difference stand:** a row of `explained_desktop.tsv` (beside the sidecar's
//! `explained.tsv`, in its shape) whose `why` is `ruled` and whose decision names the section (`§`) of
//! the operator's ruling. A ruled row that covers no difference fails. Each operator sample
//! (`operator-<n>`) is held to its rows in `$HOME/workspace/outbox/codex/samples/parity/explained_desktop.tsv`
//! (`operator_samples::operator_verdict`): a difference fails unless a row the operator ruled on holds it,
//! an open-work row is counted and fails, and a listed row no longer measured fails; a sample with no
//! export fails. Its differences are not held to the committed number.
//!
//! A special ability is read from a line of the sheet whose rule's pool is `special_ability`, by its
//! folded label, and from a class feature's, race's or multiclass row whose id holds its name in one
//! segment; that a name matches says the sheet holds a line so named, not that the line is that
//! ability. The sheet's vision is its `senses.<sense>` rows; with none, the race's senses row answers
//! (`none` for a race that grants none), so a sense an item, a feat or a class gives reads as the race's.
//! The engine rows of the row-id contract (a skill's parts, a total's parts, an armour or shield line,
//! a weapon's die, category and multiplier, a casting class's level and concentration, a spell's own
//! numbers) are read through [`ENGINE_READS`], one table. The load is read from the load response
//! (`corpus_derived.encumbrance`), not from a row.
//!
//! **Does not cover:** a value the sheet shows that PCGen's export does not hold (a skill PCGen leaves
//! out; a weapon row only Codex lists); `absent` says this gate found no engine row for the value,
//! which is either a value the sheet lacks or a row [`codex_view`] does not read yet -- the difference
//! table separates the two; a spell on the class list the app offers that PCGen's does not list;
//! PCGen prose (`DESC`); a second copy of one spell in one book; a weapon is matched by its name's
//! words with `+N`, `Masterwork` and `Small` removed, a second weapon of the same words as `<name>#2`,
//! a thrown line as its gear line's long name with `Thrown` (Codex's `<weapon> (Thrown)` line); a weapon
//! PCGen prints plain and again as `<name> [<temporary bonus>]` as the bracketed line only (the plain one has no counterpart);
//! feats, chosen spells, gear lines and money (the sidecar's gate compares them); Starfinder (the
//! sidecar's gate); any `.pcg` but the 4 samples, the committed characters and the operator's top-level
//! `.pcg` files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use codex_ingest::pcg_import::catalog::{Catalog, fold};

use super::*;

const HARNESS: &str = "scripts/oracle_harness/pcg_import_parity";
const LEDGER: &str = "explained_desktop.tsv";
const SAMPLES: [&str; 4] = ["pf_Cleric", "pf_Paladin", "pf_Rogue", "pf_goldielocks"];
/// The committed test characters, the list of this gate's differences, the sidecar gate's list and
/// the number the two lists' rows together are.
const CHARACTERS: &str = "tests/fixtures/pcg_characters";
const DIFFERENCES: &str = "differences-sheet.tsv";
const IMPORT_DIFFERENCES: &str = "differences-import.tsv";
const DIFFERENCE_COUNT: &str = "difference-count.txt";
/// The one reason a difference may stand: the operator ruled on it (the decision names the section).
const RULED: &str = "ruled";
/// An export line that is one value by itself, and its field.
const SCALARS: [(&str, &str); 35] = [
    ("TOTALLEVELS", "level"),
    ("HP", "hp"),
    ("AC.TOTAL", "ac"),
    ("AC.TOUCH", "ac.touch"),
    ("AC.FLATFOOTED", "ac.flatfooted"),
    ("AC.BASE", "ac.base"),
    ("AC.ARMOR", "ac.armor"),
    ("AC.SHIELD", "ac.shield"),
    ("AC.ABILITY", "ac.ability"),
    ("AC.SIZE", "ac.size"),
    ("AC.NATURALARMOR", "ac.naturalarmor"),
    ("AC.DEFLECTION", "ac.deflection"),
    ("AC.DODGE", "ac.dodge"),
    ("AC.MISC", "ac.misc"),
    ("ACCHECK", "armor_check"),
    ("MAXDEX", "max_dex"),
    ("SPELLFAILURE", "spell_failure"),
    ("BAB", "bab"),
    ("ATTACK.MELEE.TOTAL", "attack.melee"),
    ("ATTACK.MELEE.MISC", "attack.melee.misc"),
    ("ATTACK.RANGED.TOTAL", "attack.ranged"),
    ("ATTACK.RANGED.MISC", "attack.ranged.misc"),
    ("VAR.CMB", "cmb"),
    ("VAR.CMD", "cmd"),
    ("INITIATIVEMOD", "initiative"),
    ("INITIATIVEMISC", "initiative.misc"),
    ("INITIATIVEBONUS", "initiative.bonus"),
    ("VISION", "vision"),
    ("DR", "dr"),
    ("SR", "sr"),
    ("TOTAL.WEIGHT", "carried.weight"),
    ("TOTAL.LOAD", "carried.load"),
    ("WEIGHT.LIGHT", "load.light"),
    ("WEIGHT.MEDIUM", "load.medium"),
    ("WEIGHT.HEAVY", "load.heavy"),
];

/// An engine row that is one of PCGen's values by itself, and its field.
const ENGINE_ROWS: [(&str, &str); 24] = [
    ("hit_points.max", "hp"),
    ("defense.baseline_armor_class", "ac"),
    ("defense.touch_armor_class", "ac.touch"),
    ("defense.flat_footed_armor_class", "ac.flatfooted"),
    ("defense.armor_class.armor", "ac.armor"),
    ("defense.armor_class.shield", "ac.shield"),
    ("defense.armor_class.dexterity", "ac.ability"),
    ("defense.armor_class.size", "ac.size"),
    ("defense.armor_class.natural", "ac.naturalarmor"),
    ("defense.armor_class.deflection", "ac.deflection"),
    ("defense.armor_class.misc", "ac.misc"),
    ("class_chassis.base_attack_bonus", "bab"),
    ("combat.baseline_melee_attack_bonus", "attack.melee"),
    ("combat.baseline_ranged_attack_bonus", "attack.ranged"),
    ("combat.combat_maneuver_bonus", "cmb"),
    ("defense.combat_maneuver_defense", "cmd"),
    ("initiative.total", "initiative"),
    ("speed.land", "move.walk"),
    ("ability_modifier.strength", "stat.STR.mod"),
    ("ability_modifier.dexterity", "stat.DEX.mod"),
    ("ability_modifier.constitution", "stat.CON.mod"),
    ("ability_modifier.intelligence", "stat.INT.mod"),
    ("ability_modifier.wisdom", "stat.WIS.mod"),
    ("ability_modifier.charisma", "stat.CHA.mod"),
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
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

/// One number as both sides print it: `+3` -> `3`, `80 ft.` -> `80`, `1,000` -> `1000`, `12.0` -> `12`,
/// `3+1` (a per-day with a domain slot) -> `4`.
fn number(part: &str) -> Option<String> {
    let word = part.split_whitespace().next()?;
    let body = word.strip_prefix('+').unwrap_or(word).replace(',', "");
    if let Ok(n) = body.parse::<f64>() {
        return Some(if n.fract() == 0.0 { (n as i64).to_string() } else { n.to_string() });
    }
    body.split('+').map(|p| p.parse::<i64>().ok()).sum::<Option<i64>>().map(|n| n.to_string())
}

/// A value as both sides print it: every number of it (`+10/+5` -> `10/5`, each attack of a full
/// attack); a value that is no number (`1d8+4`, `19-20`) as PCGen prints it; nothing when PCGen holds none.
fn value(text: &str) -> Option<String> {
    let text = text.trim();
    // `null` is PCGen's print of a value it does not hold.
    (!text.is_empty() && text != "null").then(|| text.split('/').map(number).collect::<Option<Vec<_>>>().map_or_else(|| text.to_owned(), |all| all.join("/")))
}

/// `name`, or `name#2` the second time one list holds it.
fn unique(seen: &mut BTreeMap<String, usize>, name: String) -> String {
    let n = seen.entry(name.clone()).or_insert(0);
    *n += 1;
    if *n == 1 { name } else { format!("{name}#{n}") }
}

/// A weapon as both sides name it: its words, lower case and sorted, without `+N`, `Masterwork`,
/// `Small` (the character's size, not the weapon's kind) or `Flask` (Codex's splash weapon record
/// names its container); Codex's `Wooden` is PCGen's `Wood`.
fn weapon_key(name: &str) -> String {
    let name = name.trim_start_matches('*');
    let mut words: Vec<String> = name
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '+')
        .filter(|w| !w.is_empty() && !w.starts_with('+') && !["masterwork", "small", "flask"].iter().any(|skip| w.eq_ignore_ascii_case(skip)))
        .map(|w| if w.eq_ignore_ascii_case("wooden") { "wood".to_owned() } else { w.to_ascii_lowercase() })
        .collect();
    words.sort();
    words.join("_")
}

/// A skill as both sides key it; PCGen's `Craft (Untrained)` and `Linguistics(Varisian)` are Codex's
/// one Craft and one Linguistics.
fn skill_key(name: &str) -> String {
    let name = name.strip_suffix(" (Untrained)").unwrap_or(name);
    let name = if name.starts_with("Linguistics") { "Linguistics" } else { name };
    catalog().skill_id(name).map_or_else(|| fold(name), |id| fold(id.rsplit(':').next().unwrap_or(&id)))
}

/// PCGen's export of a Pathfinder character as `field -> value`, and every key no arm reads.
fn pcgen_view(text: &str) -> (BTreeMap<String, String>, Vec<String>) {
    let kv: Vec<(&str, &str)> = text.lines().filter_map(|line| line.split_once('=')).collect();
    let by_key: BTreeMap<&str, &str> = kv.iter().copied().collect();
    let get = |key: &str| by_key.get(key).copied().unwrap_or("");
    // A gear line's output name -> its long name (the `.pcg`'s, the one Codex keys a record by).
    let long_of: BTreeMap<&str, &str> = kv
        .iter()
        .filter(|(key, _)| key.starts_with("pcg.gear."))
        .filter_map(|(_, value)| {
            let parts: Vec<&str> = value.split('|').collect();
            Some((parts[0], parts.iter().find_map(|p| p.strip_prefix("long="))?))
        })
        .collect();
    // A weapon, armour, shield or firearm line by its name, in the export's order.
    let mut seen = BTreeMap::new();
    let mut named: BTreeMap<(&str, &str), String> = BTreeMap::new();
    // PCGen prints a weapon a temporary bonus applies to twice: plain, and as `<name> [<bonus>]`. The sheet
    // holds one line, with the bonus switched on, so the bracketed line is the weapon's line and the plain one is not read.
    let with_bonus = |name: &str| name.strip_suffix(']').and_then(|rest| rest.rsplit_once(" [")).map(|(base, _)| base.to_owned());
    let toggled: BTreeSet<String> = kv.iter().filter(|(key, _)| key.ends_with(".NAME")).filter_map(|(_, name)| with_bonus(name.trim_start_matches('*'))).collect();
    for (key, name) in &kv {
        if let [group @ ("WEAPON" | "ARMOR" | "SHIELD" | "FIREARM"), i, "NAME"] = key.split('.').collect::<Vec<_>>().as_slice() {
            let name = name.trim_start_matches('*');
            if toggled.contains(name) {
                continue;
            }
            let base = with_bonus(name).unwrap_or_else(|| name.to_owned());
            let name = base.as_str();
            // A thrown line (`Wooden Stake (Thrown)`, `Dagger +1 (Small/Thrown)`) is its gear line's long name, thrown.
            let thrown = name.strip_suffix(" (Thrown)").map(str::to_owned).or_else(|| name.strip_suffix("/Thrown)").map(|base| format!("{base})")));
            let key = match thrown.as_deref().and_then(|base| long_of.get(base)) {
                Some(long) => weapon_key(&format!("{long} Thrown")),
                None => weapon_key(long_of.get(name).copied().unwrap_or(name)),
            };
            let line = format!("{}.{key}", group.to_ascii_lowercase());
            named.insert((*group, *i), unique(&mut seen, line));
        }
    }
    let (mut out, mut unread) = (BTreeMap::new(), Vec::new());
    let mut put = |key: String, text: &str| {
        if let Some(v) = value(text) {
            out.entry(key).or_insert(v);
        }
    };
    // `TOTAL` is the line's own value; any other part is `<line>.<part>`.
    let part = |line: String, sub: &str| if matches!(sub, "TOTAL" | "SCORE") { line } else { format!("{line}.{}", sub.to_ascii_lowercase()) };
    for (key, text) in &kv {
        let parts: Vec<&str> = key.split('.').collect();
        match parts.as_slice() {
            // The skill points left, compared with the total less the saved ranks ([`skill_points_left`]).
            ["pcg", "skillpoints", "unused"] => put("skillpoints.unused".to_owned(), text),
            // The sidecar's gate compares these (the name, race, classes, feats, gear, money and languages).
            ["NAME" | "RACE"] | ["CLASS" | "FEAT" | "pcg", ..] => {}
            // Book 0 at a level with no number known is a prepared caster's class list: each spell on
            // it is on the class's list at that level.
            ["SPELLMEM", sc, "0", level, _, "NAME"] if value(get(&format!("SPELLLISTKNOWN.{sc}.{level}"))).is_none_or(|n| n == "0") => {
                put(format!("classlist.{}.{}", fold(get(&format!("SPELLLISTCLASS.{sc}"))), fold(text)), level);
            }
            // A count of lines; PCGen's prose; a name another line is keyed by.
            [.., "COUNT"] | [.., "DESC"] | ["STAT" | "CHECK" | "SKILL" | "MOVE" | "POOL" | "SPELLBOOK" | "WEAPON" | "ARMOR" | "SHIELD" | "FIREARM", _, "NAME"] | ["SPELLLISTCLASS", _] | ["SPELLMEM", _, _, _, _, "NAME"] => {}
            ["STAT", i, sub @ ("SCORE" | "MOD")] => put(part(format!("stat.{}", get(&format!("STAT.{i}.NAME"))), sub), text),
            ["CHECK", i, sub] => put(part(format!("save.{}", get(&format!("CHECK.{i}.NAME")).to_ascii_lowercase()), sub), text),
            ["SKILL", i, sub] => put(part(format!("skill.{}", skill_key(get(&format!("SKILL.{i}.NAME")))), sub), text),
            ["MOVE", i, "RATE"] => put(format!("move.{}", fold(get(&format!("MOVE.{i}.NAME")))), text),
            ["POOL", i, "SIZE"] => put(format!("pool.{}", fold(get(&format!("POOL.{i}.NAME")))), text),
            // A spell class slot with no class in it (PCGen prints one past the character's classes).
            ["SPELLLISTCLASS" | "SPELLLISTCAST" | "SPELLLISTKNOWN" | "SPELLLISTDC", sc, _] if get(&format!("SPELLLISTCLASS.{sc}")).is_empty() => {}
            ["SPELLLISTCLASS", sc, sub] => put(format!("spells.{}.{}", fold(get(&format!("SPELLLISTCLASS.{sc}"))), sub.to_ascii_lowercase()), text),
            // A level the class casts: it has a number per day or a number known.
            [list @ ("SPELLLISTCAST" | "SPELLLISTKNOWN" | "SPELLLISTDC"), sc, level] => {
                let of = |list: &str| value(get(&format!("{list}.{sc}.{level}"))).filter(|n| n != "0");
                let kind = match *list {
                    "SPELLLISTCAST" => "per_day",
                    "SPELLLISTKNOWN" => "known",
                    _ => "dc",
                };
                if (of("SPELLLISTCAST").is_some() || of("SPELLLISTKNOWN").is_some()) && (kind == "dc" || of(list).is_some()) {
                    put(format!("spells.{}.{level}.{kind}", fold(get(&format!("SPELLLISTCLASS.{sc}")))), text);
                }
            }
            // `TOTALHIT` is the full attack; each of its attacks is its own `ATTACK.<n>` line. An older
            // export holds no `ATTACK.<n>` line: there each attack of `TOTALHIT` is `attack.<n>`.
            ["WEAPON", i, "TOTALHIT"] => {
                let own = format!("WEAPON.{i}.ATTACK.");
                if let Some(line) = named.get(&("WEAPON", *i)).filter(|_| !kv.iter().any(|(key, _)| key.starts_with(&own))) {
                    for (n, attack) in text.split('/').enumerate() {
                        put(format!("{line}.attack.{n}"), attack);
                    }
                }
            }
            ["WEAPON", i, "ATTACK", n] => {
                if let Some(line) = named.get(&("WEAPON", *i)) {
                    put(format!("{line}.attack.{n}"), text);
                }
            }
            [group @ ("WEAPON" | "ARMOR" | "SHIELD" | "FIREARM"), i, sub] => {
                if let Some(line) = named.get(&(*group, *i)) {
                    put(format!("{line}.{}", sub.to_ascii_lowercase()), if *sub == "CATEGORY" { category_words(text) } else { (*text).to_owned() }.as_str());
                }
            }
            // A spell's own numbers, in the book that holds it. Book 0 at a level with no number known
            // is a prepared caster's whole class list (read above as `classlist.*`), not the character's.
            ["SPELLMEM", sc, book, level, sp, sub] => {
                if *book != "0" || value(get(&format!("SPELLLISTKNOWN.{sc}.{level}"))).is_some_and(|n| n != "0") {
                    let (book, name) = (fold(get(&format!("SPELLBOOK.{book}.NAME"))), fold(get(&format!("SPELLMEM.{sc}.{book}.{level}.{sp}.NAME"))));
                    put(format!("spell.{book}.{level}.{name}.{}", sub.to_ascii_lowercase()), text);
                }
            }
            // The race's own name, a class's bonus-feat bookkeeping (`Monk Bonus Feat`) and a feat the
            // export lists as a feat too are no ability the sheet holds. Nor is a line whose record states
            // no rule: `No Racial Subtype` (`KEY:Racial Subtype ~ None`, an empty subtype pick). Each such
            // record is named here on its own proof; the export does not carry a record's text.
            ["SA", _, "NAME"] => {
                let name = fold(text);
                let a_feat = kv.iter().any(|(key, feat)| key.starts_with("FEAT.") && key.ends_with(".NAME") && fold(feat) == name);
                let bookkeeping = name.strip_suffix("bonusfeat").is_some_and(|class| !class.is_empty()) || name == "noracialsubtype";
                if name != fold(get("RACE")) && !a_feat && !bookkeeping {
                    put(format!("ability.{name}"), "held");
                }
            }
            _ => match SCALARS.iter().find(|(scalar, _)| scalar == key) {
                Some((_, field)) => put((*field).to_owned(), text),
                None => unread.push((*key).to_owned()),
            },
        }
    }
    (out, unread)
}

/// The sheet's view of the imported character, keyed like [`pcgen_view`]: the load response's
/// effective scores and the engine's explanation rows, nothing summed here.
/// The weapon lines of the sheet's attack rows, each slug to PCGen's line key. A held weapon's row words
/// "with the equipped <name>:"; a class feature's attack (a shifter's claws) has no record to hold, and its
/// row words "with <name> (<n> attacks):": PCGen prints it as the natural attack `<name> (Natural/Primary)`
/// (`Secondary` when the row says it is a secondary natural attack).
fn weapon_lines<'a>(rows: &'a [ExplanationDto], seen: &mut BTreeMap<String, usize>) -> BTreeMap<&'a str, String> {
    let mut weapons: BTreeMap<&str, String> = BTreeMap::new();
    for row in rows {
        let Some(slug) = row.id.strip_prefix("combat.weapon_attack_bonus.") else { continue };
        let name = if let Some((_, rest)) = row.detail.split_once("with the equipped ") {
            rest.split_once(':').map(|(name, _)| name.to_owned())
        } else {
            let kind = if row.detail.contains("secondary natural attack") { "Secondary" } else { "Primary" };
            row.detail.strip_prefix("Attack bonus with ").map(|rest| format!("{} (Natural/{kind})", rest.split(['(', ':']).next().unwrap_or(rest).trim()))
        };
        if let Some(name) = name {
            weapons.entry(slug).or_insert_with(|| unique(seen, format!("weapon.{}", weapon_key(&name))));
        }
    }
    weapons
}

/// The second and later attacks of a class feature's full attack ("(2 attacks)"): each is the line's
/// attack at the same bonus, as PCGen prints a shifter's two claws as `attack.0` and `attack.1`.
fn natural_attack_repeats(rows: &[ExplanationDto], weapons: &BTreeMap<&str, String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for row in rows {
        let Some(line) = row.id.strip_prefix("combat.weapon_attack_bonus.").and_then(|slug| weapons.get(slug)) else { continue };
        let count = row.detail.split_once(" attacks)").and_then(|(head, _)| head.rsplit_once('(')).and_then(|(_, n)| n.parse::<usize>().ok());
        for n in 1..count.unwrap_or(0) {
            out.insert(format!("{line}.attack.{n}"), row.value.to_string());
        }
    }
    out
}

/// The critical range, multiplier and range of a class feature's attack line, from its row of the sheet's
/// Weapons table (a held weapon's are engine rows of its own line): the range as the sheet prints it
/// (`20`, `19-20`), the range increment `0` for an attack with none, as PCGen prints it.
fn granted_line_parts(line: &str, threat: Option<[u8; 2]>, multiplier: Option<u8>, range: Option<u16>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some([low, _]) = threat {
        out.insert(format!("{line}.crit"), if low == 20 { "20".to_owned() } else { format!("{low}-20") });
    }
    if let Some(multiplier) = multiplier {
        out.insert(format!("{line}.mult"), multiplier.to_string());
    }
    out.insert(format!("{line}.range"), range.unwrap_or(0).to_string());
    out
}

/// PCGen's category of a natural attack repeats the proficiency in the use words
/// (`Natural-Natural,Melee`); the sheet prints `<proficiency>-<use>`.
fn category_words(text: &str) -> String {
    text.replacen("Natural-Natural,", "Natural-", 1)
}

fn codex_view(sheet: &LoadSavedCharacterResponse) -> BTreeMap<String, String> {
    let s = &sheet.ability_scores;
    let mut out: BTreeMap<String, String> = [("STR", s.strength), ("DEX", s.dexterity), ("CON", s.constitution), ("INT", s.intelligence), ("WIS", s.wisdom), ("CHA", s.charisma)]
        .into_iter()
        .map(|(name, score)| (format!("stat.{name}"), score.to_string()))
        .collect();
    // A weapon's rows end in the engine's own word for it; the attack row's words name the weapon:
    // "Attack bonus with the equipped <name>: ...".
    let mut seen = BTreeMap::new();
    let weapons = weapon_lines(&sheet.explanations, &mut seen);
    out.extend(two_weapon_view(&sheet.explanations, &weapons));
    out.extend(natural_attack_repeats(&sheet.explanations, &weapons));
    for weapon in sheet.weapon_damage.iter().filter(|weapon| weapon.granted) {
        let slug = codex::rules_core::damage_total::weapon_feat_damage_row_id(weapon.weapon_record_key.as_deref().unwrap_or(&weapon.weapon_item_id)).replacen("combat.weapon_damage_bonus.", "", 1);
        if let Some(line) = weapons.get(slug.as_str()) {
            out.extend(granted_line_parts(line, weapon.critical_threat_range, weapon.critical_multiplier, weapon.range_increment));
        }
    }
    // The parts the row-id contract names, read through one table; a full attack, the senses, the load
    // and the special abilities of the sheet's lines. They go first: a row read here answers before the
    // arms below, which read the single attack and the race's senses.
    let mut fields = read_engine_rows(&sheet.explanations, &weapons, &mut seen);
    fields.extend(["melee", "ranged"].into_iter().filter_map(|kind| Some((format!("attack.{kind}"), full_attack(&sheet.explanations, kind)?))));
    fields.extend(sense_words(&sheet.explanations).map(|senses| ("vision".to_owned(), senses)));
    fields.extend(encumbrance_view(&sheet.corpus_derived.encumbrance));
    fields.extend(wizard_cantrip_view(&sheet.explanations, &held_classes(&sheet.summary.class_summary)));
    fields.extend(read_item_spells(&sheet.explanations));
    let sheet_rules = sheet_rule_package_for(codex::rules_core::game_system::GameSystem::Pathfinder1e).as_ref().ok();
    fields.extend(special_ability_view(&sheet.sheet_lines, |id| sheet_rules?.rule(id).map(|rule| rule.pool.clone())));
    fields.extend(trait_ability_view(&sheet.selected_traits));
    for (field, value) in fields {
        out.entry(field).or_insert(value);
    }
    for row in &sheet.explanations {
        let id = row.id.as_str();
        let of_weapon = |prefix: &str| id.strip_prefix(prefix).and_then(|slug| weapons.get(slug));
        let field = ENGINE_ROWS
            .iter()
            .find(|(engine, _)| *engine == id)
            .map(|(_, field)| ((*field).to_owned(), row.value.to_string()))
            .or_else(|| id.strip_prefix("defense.total_save.").map(|save| (format!("save.{save}"), row.value.to_string())))
            .or_else(|| id.strip_prefix("class_chassis.base_save.").map(|save| (format!("save.{save}.base"), row.value.to_string())))
            .or_else(|| id.strip_prefix("skill.total.").map(|skill| (format!("skill.{}", fold(skill)), row.value.to_string())))
            .or_else(|| of_weapon("combat.weapon_attack_bonus.").map(|weapon| (format!("{weapon}.attack.0"), row.value.to_string())))
            // The row holds the low end of the threat range; the sheet prints the range (`19-20`).
            .or_else(|| of_weapon("combat.weapon_threat_range_low.").map(|weapon| (format!("{weapon}.crit"), if row.value == 20 { "20".to_owned() } else { format!("{}-20", row.value) })))
            // The range increment in feet; 0 for a weapon its record states no range for, as PCGen prints it.
            .or_else(|| of_weapon("combat.weapon_range_increment.").map(|weapon| (format!("{weapon}.range"), row.value.to_string())))
            // The row's words open with the damage the sheet prints (`1d8+4: damage with ...`).
            .or_else(|| of_weapon("combat.weapon_damage_total.").zip(row.detail.split_once(':')).map(|(weapon, (damage, _))| (format!("{weapon}.damage"), damage.to_owned())))
            .or_else(|| casting_field(id).map(|field| (field, row.value.to_string())));
        if let Some((field, value)) = field {
            out.entry(field).or_insert(value);
        }
    }
    // Rows read after the rows above, so that none of them changes a field read above.
    for row in &sheet.explanations {
        let id = row.id.as_str();
        let mut put = |field: String, value: String| {
            out.entry(field).or_insert(value);
        };
        // A race's senses: the row's value is the darkvision range and its words name low-light vision;
        // PCGen prints `Darkvision (60 ft.), Low-Light Vision`. `none`: the race grants neither.
        if id.starts_with("race.") && id.ends_with(".senses") {
            let darkvision = (row.value > 0 && row.detail.contains("grants Darkvision")).then(|| format!("Darkvision ({} ft.)", row.value));
            let low_light = row.detail.contains("grants low-light vision").then(|| "Low-Light Vision".to_owned());
            let senses: Vec<String> = darkvision.into_iter().chain(low_light).collect();
            put("vision".to_owned(), if senses.is_empty() { "none".to_owned() } else { senses.join(", ") });
        }
        // Damage reduction as the row's words print it (`... DR 3/- while wearing ...`).
        if id.contains("damage_reduction") && row.value > 0 {
            if let Some(dr) = row.detail.split_once(" DR ").and_then(|(_, rest)| rest.split_whitespace().next()) {
                put("dr".to_owned(), dr.to_owned());
            }
        }
        // PCGen's one `Knowledge (Untrained)` line is the total of a Knowledge skill with 0 ranks.
        if id.starts_with("skill.total.knowledge_") && row.detail.starts_with("0 ranks") {
            put("skill.knowledge".to_owned(), row.value.to_string());
        }
        // Attack <n> of a full attack: the engine counts from 1, its 1 being the attack row read above;
        // PCGen counts from 0, so the engine's <n> is PCGen's `attack.<n-1>`.
        if let Some((slug, n)) = id.strip_prefix("combat.weapon_iterative_attack.").and_then(|rest| rest.rsplit_once('.')) {
            if let (Some(weapon), Ok(n @ 2..)) = (weapons.get(slug), n.parse::<usize>()) {
                put(format!("{weapon}.attack.{}", n - 1), row.value.to_string());
            }
        }
    }
    let later = feature_ability_view(&sheet.explanations).into_iter().chain(perform_stand_in_view(&sheet.sheet_lines, &out)).collect::<Vec<_>>();
    for (field, value) in later {
        out.entry(field).or_insert(value);
    }
    out
}

/// A special ability the sheet holds: a class feature's, a race's or a multiclass row's id names it in one
/// of its segments (`class_feature.untabled.aegis.corpus_record.astral_repair`). A row the engine words as
/// "correctly absent" at the character's level is a feature not held. The Class Features list shows a
/// feature's row under its magnitude's name (`derring_do_uses_per_day`, `deed.kip_up_grant`): the
/// feature is that name less the magnitude's words, the name PCGen prints (`Derring-Do`, `Kip-Up`).
/// A row that words the feature "with a light or one-handed ... weapon" also holds each weapon kind it
/// names, which PCGen prints as its own line (`Precise Strike (Light)`, `Precise Strike (One-Handed)`).
fn feature_ability_view(rows: &[ExplanationDto]) -> BTreeMap<String, String> {
    const MAGNITUDE_WORDS: [&str; 6] = ["_uses_per_day", "_dodge_bonus", "_critical_damage", "_damage", "_grant", "_bonus"];
    const WEAPON_KINDS: [&str; 3] = ["light", "one-handed", "two-handed"];
    let mut out = BTreeMap::new();
    for row in rows.iter().filter(|row| ["class_feature.", "race.", "multiclass."].iter().any(|prefix| row.id.starts_with(prefix)) && !row.detail.contains("correctly absent")) {
        let wielded: Vec<&str> = row.detail.split_once("with a ").and_then(|(_, rest)| rest.split_once(" weapon")).map_or_else(Vec::new, |(kinds, _)| kinds.split(' ').collect());
        for segment in row.id.split('.').skip(1) {
            out.insert(format!("ability.{}", ability_name(segment)), "held".to_owned());
            if let Some(feature) = MAGNITUDE_WORDS.iter().find_map(|words| segment.strip_suffix(words)).filter(|feature| !feature.is_empty()) {
                out.insert(format!("ability.{}", fold(feature)), "held".to_owned());
                for kind in WEAPON_KINDS.iter().filter(|kind| wielded.contains(kind)) {
                    out.insert(format!("ability.{}{}", fold(feature), fold(kind)), "held".to_owned());
                }
            }
        }
    }
    out
}

/// A skill used through a Perform skill (Versatile Performance): the sheet's line words it as
/// `... (ranks in Bluff (Perform (Sing)))`, and PCGen prints that skill as its own line,
/// `Bluff (Perform (Sing))`, with the Perform skill's numbers. `view` holds the Perform skill's fields.
fn perform_stand_in_view(lines: &[SheetLineDto], view: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in lines {
        let Some(stand_in) = line.label.split_once("(ranks in ").and_then(|(_, rest)| rest.strip_suffix(')')) else { continue };
        let Some((_, perform)) = stand_in.split_once(" (Perform (") else { continue };
        let (stand_in, perform) = (fold(stand_in), fold(&format!("Perform ({perform}")));
        for part in ["", ".rank", ".abmod", ".misc", ".acheck"] {
            if let Some(value) = view.get(&format!("skill.{perform}{part}")) {
                out.insert(format!("skill.{stand_in}{part}"), value.clone());
            }
        }
    }
    out
}

/// With a weapon in each hand PCGen's line for it is its two-weapon attack: the hand's row
/// ("Two-weapon fighting, main hand (<record key>): ...") is that weapon's attack, the main hand's
/// first when both hands hold one kind. The hand's penalty (the hand row less the weapon's own attack
/// row) is on each iterative attack of the line too, as PCGen prints the whole line with it.
fn two_weapon_view(rows: &[ExplanationDto], weapons: &BTreeMap<&str, String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut claimed: BTreeSet<&str> = BTreeSet::new();
    let own_attack = |slug: &str| rows.iter().find(|r| r.id == format!("combat.weapon_attack_bonus.{slug}")).map(|r| r.value);
    for hand in ["main", "off"] {
        let Some(row) = rows.iter().find(|row| row.id == format!("combat.weapon_attack_bonus.two_weapon_{hand}_hand")) else { continue };
        let key = row.detail.split_once(" hand (").and_then(|(_, rest)| rest.split_once("): ")).map(|(key, _)| key);
        let Some(base) = key.map(|key| codex::rules_core::damage_total::weapon_feat_damage_row_id(key).replacen("combat.weapon_damage_bonus.", "", 1)) else { continue };
        // The copies of one kind are the base slug and `<slug>.<n>`; the hand's row states the attack of the copy it is.
        let stated = row.detail.split_once("its attack (+").and_then(|(_, rest)| rest.split_once(')')).and_then(|(n, _)| n.parse::<i16>().ok());
        let mut copies: Vec<&str> = weapons.keys().copied().filter(|slug| *slug == base || slug.strip_prefix(&format!("{base}.")).is_some_and(|n| n.parse::<usize>().is_ok())).filter(|slug| !claimed.contains(slug)).collect();
        copies.sort_by_key(|slug| (own_attack(slug) != stated, slug.len(), *slug));
        let Some(slug) = copies.first().copied() else { continue };
        claimed.insert(slug);
        let weapon = &weapons[slug];
        out.insert(format!("{weapon}.attack.0"), row.value.to_string());
        let own = own_attack(slug).unwrap_or(row.value);
        for later in rows {
            let n = later.id.strip_prefix(&format!("combat.weapon_iterative_attack.{slug}.")).and_then(|n| n.parse::<usize>().ok());
            if let Some(n @ 2..) = n {
                out.insert(format!("{weapon}.attack.{}", n - 1), (later.value + row.value - own).to_string());
            }
        }
    }
    out
}

/// A wizard knows every 0-level spell of its list (the spellbook holds them all): each is a known
/// spell at the wizard's caster level, used 1 time, with the save DC of a 0-level spell (the 1st-level DC
/// less 1). `held` is the sheet's `class:<id>`s; no wizard, no rows.
/// The converted books a PCGen file loads (`CAMPAIGN:<book name>` lines), as their folder ids
/// (`Advanced Player's Guide` -> `advanced_players_guide`).
fn file_books(pcg: &str) -> BTreeSet<String> {
    pcg.lines().filter_map(|line| line.strip_prefix("CAMPAIGN:")).map(|name| name.trim().to_ascii_lowercase().replace('\'', "").split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("_")).collect()
}

/// The 0-level spells of the wizard's list that the books a file loads print: the spellbook PCGen holds.
/// A spell no converted book prints, or a file whose books name no converted book, is not held back.
fn wizard_cantrips_in_books(held: &BTreeSet<String>, books: &BTreeSet<String>) -> Vec<&'static str> {
    use codex::rules_core::game_system::GameSystem;
    let Some(entries) = held.contains("class:wizard").then(|| codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries("class:wizard")).flatten() else { return Vec::new() };
    let package = sheet_rule_package_for(GameSystem::Pathfinder1e).as_ref().expect("the converted package loads");
    let mut printed_in: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for id in package.rules.keys().filter(|id| !id.contains('#')) {
        if let [book, "spell", slug] = id.split(':').collect::<Vec<_>>()[..] {
            printed_in.entry(fold(slug)).or_default().insert(book);
        }
    }
    let known_books = printed_in.values().flatten().any(|book| books.contains(*book));
    entries.into_iter().filter(|(key, level)| *level == 0 && (!known_books || printed_in.get(&fold(key)).is_none_or(|printed| printed.iter().any(|book| books.contains(*book))))).map(|(key, _)| key).collect()
}

/// The wizard's known 0-level spells, as PCGen's `SPELLLISTKNOWN` for level 0 counts them: those of the
/// books the file loads.
fn wizard_known_cantrips(held: &BTreeSet<String>, books: &BTreeSet<String>) -> BTreeMap<String, String> {
    let cantrips = wizard_cantrips_in_books(held, books);
    if cantrips.is_empty() { BTreeMap::new() } else { BTreeMap::from([("spells.wizard.0.known".to_owned(), cantrips.len().to_string())]) }
}

fn wizard_cantrip_view(rows: &[ExplanationDto], held: &BTreeSet<String>) -> BTreeMap<String, String> {
    let value_of = |id: &str| rows.iter().find(|row| row.id == id).map(|row| row.value);
    let Some(entries) = held.contains("class:wizard").then(|| codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries("class:wizard")).flatten() else { return BTreeMap::new() };
    let (level, dc) = (value_of("class_chassis.wizard.caster_level"), value_of("class_chassis.wizard.spell_save_dc.spell_level_1").map(|dc| dc - 1));
    let mut out = BTreeMap::new();
    for (key, _) in entries.into_iter().filter(|(_, level)| *level == 0) {
        let name = fold(key);
        out.insert(format!("spell.knownspells.0.{name}.times"), "1".to_owned());
        out.extend(level.map(|level| (format!("spell.knownspells.0.{name}.casterlevel"), level.to_string())));
        out.extend(dc.map(|dc| (format!("spell.knownspells.0.{name}.dc"), dc.to_string())));
    }
    out
}

/// A special ability's name as PCGen's field keys it: a row family (`bomb_damage`, `bomb_dc`) is its
/// one ability, any other name its folded words.
fn ability_name(segment: &str) -> String {
    if segment.starts_with("bomb_") { "bomb".to_owned() } else { fold(segment) }
}

/// PCGen's special ability names with a count or choices in a last parenthesis
/// (`+1 CON Score Bonus (2x)`, `+1 Skill Rank (Bluff, Diplomacy)`): the field moves to the name less that
/// parenthesis when the sheet holds that name and not the whole one, and PCGen does not print it alone.
fn abilities_by_their_names(pcgen: &mut BTreeMap<String, String>, codex: &BTreeMap<String, String>, export: &str) {
    let base = |name: &str| {
        let mut depth = 0;
        let open = name.strip_suffix(')')?.char_indices().rev().find(|(_, c)| {
            depth += i32::from(*c == ')') - i32::from(*c == '(');
            depth < 0
        })?;
        Some(name[..open.0].trim_end().to_owned())
    };
    for name in export.lines().filter_map(|line| line.split_once('=').filter(|(key, _)| key.starts_with("SA.") && key.ends_with(".NAME")).map(|(_, name)| name)) {
        let (whole, Some(short)) = (format!("ability.{}", fold(name)), base(name).map(|short| format!("ability.{}", fold(&short)))) else { continue };
        if codex.contains_key(&short) && !codex.contains_key(&whole) && !pcgen.contains_key(&short) {
            if let Some(value) = pcgen.remove(&whole) {
                pcgen.insert(short, value);
            }
        }
    }
}

/// An item's spell the sheet holds as an `item_spell.<item>.<spell>` row, as PCGen's per-spell numbers:
/// under the `magicitem` book and the item's own, level 0; the uses are the row's value (0 is at will).
fn read_item_spells(rows: &[ExplanationDto]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for row in rows {
        let Some((item, spell)) = row.id.strip_prefix("item_spell.").and_then(|rest| rest.split_once('.')) else { continue };
        let level = row.detail.split_once("caster level ").and_then(|(_, rest)| rest.split(|c: char| !c.is_ascii_digit()).next()).filter(|n| !n.is_empty());
        for book in ["magicitem", item] {
            let key = |part: &str| format!("spell.{book}.0.{spell}.{part}");
            out.extend(level.map(|level| (key("casterlevel"), level.to_owned())));
            out.insert(key("times"), if row.value == 0 { "At Will".to_owned() } else { row.value.to_string() });
            out.insert(key("timeunit"), "Day".to_owned());
        }
    }
    out
}

/// What the tail of an engine row's id names.
#[derive(Clone, Copy)]
enum Tail {
    /// Nothing: the id is the row.
    Exact,
    /// One folded word (a skill, a save, a class).
    Fold,
    /// A weapon copy, keyed by the name its attack row gives it.
    Weapon,
    /// A worn armour or shield copy, keyed by the name its total row gives it.
    Armour,
    Shield,
    /// `<kind>.<source>.<n>.<spell>`: a spell use, keyed by the book PCGen files it under.
    Spell,
}

/// How a row prints.
#[derive(Clone, Copy)]
enum Form {
    /// The row's value (`+3` is `3`).
    Number,
    /// `YES` for 1, `NONE` for 0.
    Flag,
    /// The words the row's detail opens with, up to the first `:`.
    Words,
}

/// Every engine row id of the row-id contract this gate reads, as
/// `(id prefix, id suffix, PCGen field, what the tail names, form)`; `{}` in the field is the tail
/// (a [`Tail::Spell`] row's field is the part's name). One table: a row is added here, not as an arm.
const ENGINE_READS: [(&str, &str, &str, Tail, Form); 33] = [
    ("skill.ranks.", "", "skill.{}.rank", Tail::Fold, Form::Number),
    ("skill.ability_modifier.", "", "skill.{}.abmod", Tail::Fold, Form::Number),
    ("skill.misc.", "", "skill.{}.misc", Tail::Fold, Form::Number),
    ("skill.armor_check.", "", "skill.{}.acheck", Tail::Fold, Form::Flag),
    ("defense.armor_class.base", "", "ac.base", Tail::Exact, Form::Number),
    ("defense.armor_class.dodge", "", "ac.dodge", Tail::Exact, Form::Number),
    ("defense.save_misc.", "", "save.{}.misc", Tail::Fold, Form::Number),
    ("combat.baseline_melee_attack_misc", "", "attack.melee.misc", Tail::Exact, Form::Number),
    ("combat.baseline_ranged_attack_misc", "", "attack.ranged.misc", Tail::Exact, Form::Number),
    ("initiative.misc", "", "initiative.misc", Tail::Exact, Form::Number),
    ("initiative.bonus", "", "initiative.bonus", Tail::Exact, Form::Number),
    ("class_chassis.character_level", "", "level", Tail::Exact, Form::Number),
    // `speed.land` is PCGen's `move.walk` ([`ENGINE_ROWS`]); `move.land` is no PCGen field.
    ("speed.", "", "move.{}", Tail::Fold, Form::Number),
    ("defense.spell_resistance", "", "sr", Tail::Exact, Form::Number),
    ("defense.armor_check_penalty", "", "armor_check", Tail::Exact, Form::Number),
    ("defense.max_dex_bonus", "", "max_dex", Tail::Exact, Form::Number),
    ("defense.arcane_spell_failure", "", "spell_failure", Tail::Exact, Form::Number),
    ("defense.armor_total_ac.", "", "{}.totalac", Tail::Armour, Form::Number),
    ("defense.armor_check_penalty.", "", "{}.accheck", Tail::Armour, Form::Number),
    ("defense.armor_max_dex.", "", "{}.maxdex", Tail::Armour, Form::Number),
    ("defense.armor_spell_failure.", "", "{}.spellfail", Tail::Armour, Form::Number),
    ("defense.shield_total_ac.", "", "{}.totalac", Tail::Shield, Form::Number),
    ("defense.shield_check_penalty.", "", "{}.accheck", Tail::Shield, Form::Number),
    ("defense.shield_spell_failure.", "", "{}.spellfail", Tail::Shield, Form::Number),
    ("combat.weapon_base_damage.", "", "{}.basedamage", Tail::Weapon, Form::Words),
    ("combat.weapon_category.", "", "{}.category", Tail::Weapon, Form::Words),
    ("combat.weapon_crit_multiplier.", "", "{}.mult", Tail::Weapon, Form::Number),
    ("class_chassis.", ".class_level", "spells.{}.level", Tail::Fold, Form::Number),
    ("class_chassis.", ".concentration", "spells.{}.concentration", Tail::Fold, Form::Number),
    ("spell_use.", ".caster_level", "casterlevel", Tail::Spell, Form::Number),
    ("spell_use.", ".save_dc", "dc", Tail::Spell, Form::Number),
    ("spell_use.", ".times", "times", Tail::Spell, Form::Number),
    ("spell_use.", ".time_unit", "timeunit", Tail::Spell, Form::Words),
];

/// The name a worn armour or shield copy's total row gives it (`+5: AC of the worn <name>: ...`), keyed like
/// PCGen's line: `<group>.<words>`, its `#k` the k-th time one list holds it.
fn worn_names<'a>(rows: &'a [ExplanationDto], prefix: &str, group: &str, seen: &mut BTreeMap<String, usize>) -> BTreeMap<&'a str, String> {
    let mut names = BTreeMap::new();
    for row in rows {
        if let Some((slug, name)) = row.id.strip_prefix(prefix).zip(row.detail.split_once("AC of the worn ").and_then(|(_, rest)| rest.split_once(':'))) {
            names.entry(slug).or_insert_with(|| unique(seen, format!("{group}.{}", weapon_key(name.0))));
        }
    }
    names
}

/// The fields of the rows [`ENGINE_READS`] names, keyed as PCGen's export keys them. A row whose
/// copy no attack or total row names reads nothing (its line is not one the sheet prints).
fn read_engine_rows(rows: &[ExplanationDto], weapons: &BTreeMap<&str, String>, seen: &mut BTreeMap<String, usize>) -> BTreeMap<String, String> {
    let armour = worn_names(rows, "defense.armor_total_ac.", "armor", seen);
    let shields = worn_names(rows, "defense.shield_total_ac.", "shield", seen);
    let mut out = BTreeMap::new();
    for row in rows {
        for (prefix, suffix, field, tail, form) in ENGINE_READS {
            let Some(rest) = row.id.strip_prefix(prefix).and_then(|rest| rest.strip_suffix(suffix)) else { continue };
            let fields: Vec<String> = match tail {
                Tail::Exact if rest.is_empty() => vec![field.to_owned()],
                // An unchained class's rows are its core class's (`casting_field`).
                Tail::Fold if !rest.is_empty() && !rest.contains('.') => vec![field.replace("{}", &fold(rest.strip_prefix("unchained_").filter(|_| prefix == "class_chassis.").unwrap_or(rest)))],
                Tail::Weapon => weapons.get(rest).map(|line| field.replace("{}", line)).into_iter().collect(),
                Tail::Armour => armour.get(rest).map(|line| field.replace("{}", line)).into_iter().collect(),
                Tail::Shield => shields.get(rest).map(|line| field.replace("{}", line)).into_iter().collect(),
                Tail::Spell => spell_fields(rest, field),
                _ => continue,
            };
            let text = match form {
                Form::Number => row.value.to_string(),
                Form::Flag => if row.value == 0 { "NONE" } else { "YES" }.to_owned(),
                Form::Words => match row.detail.split_once(':') {
                    Some((words, _)) => words.trim().to_owned(),
                    None => continue,
                },
            };
            for field in fields {
                // At will: PCGen prints the uses as `At Will` and the unit as `Day`.
                if matches!(tail, Tail::Spell) && text == "At Will" && field.ends_with(".timeunit") {
                    out.entry(field.replace(".timeunit", ".times")).or_insert_with(|| text.clone());
                    out.entry(field).or_insert_with(|| "Day".to_owned());
                    continue;
                }
                out.entry(field).or_insert_with(|| text.clone());
            }
        }
    }
    out
}

/// A spell use's fields (`<kind>.<source>.<n>.<spell>`): PCGen keys a spell by its book, and the engine
/// by its source. A race's is the `racial` or `Innate` book (a creature's); an item's the `magicitem` book or a book named for the
/// item; a class's its known or prepared book, or one named for the class.
fn spell_fields(rest: &str, part: &str) -> Vec<String> {
    let mut words = rest.splitn(4, '.');
    let (Some(kind), Some(source), Some(level), Some(spell)) = (words.next(), words.next(), words.next(), words.next()) else { return Vec::new() };
    let books = match kind {
        "race" => vec!["racial".to_owned(), "innate".to_owned()],
        "item" => vec!["magicitem".to_owned(), fold(source)],
        "class" => vec!["knownspells".to_owned(), "preparedspells".to_owned(), "class".to_owned(), fold(source)],
        _ => Vec::new(),
    };
    books.into_iter().map(|book| format!("spell.{book}.{level}.{}.{part}", fold(spell))).collect()
}

/// PCGen's vision line from the `senses.<sense>` rows: each sense by name, with its feet when it has a
/// range (value 1 is a sense with none), sorted by name. `None` when the sheet holds no sense row.
fn sense_words(rows: &[ExplanationDto]) -> Option<String> {
    let mut senses: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let sense = row.id.strip_prefix("senses.").filter(|sense| !sense.contains('.'))?;
            let name = match sense {
                "low_light_vision" => "Low-Light Vision".to_owned(),
                "see_in_darkness" => "See in Darkness".to_owned(),
                other => other.split('_').map(|word| word[..1].to_ascii_uppercase() + &word[1..]).collect::<Vec<_>>().join(" "),
            };
            Some(if row.value > 1 { format!("{name} ({} ft.)", row.value) } else { name })
        })
        .collect();
    senses.sort();
    (!senses.is_empty()).then(|| senses.join(", "))
}

/// A full attack as PCGen prints it, `first/second/...`: the baseline attack row, then each iterative
/// row from the second. `None` when the sheet holds no iterative row (the single-attack arm answers).
fn full_attack(rows: &[ExplanationDto], kind: &str) -> Option<String> {
    let first = rows.iter().find(|row| row.id == format!("combat.baseline_{kind}_attack_bonus"))?;
    let prefix = format!("combat.baseline_{kind}_iterative_attack.");
    let mut later: Vec<(usize, i16)> = rows.iter().filter_map(|row| Some((row.id.strip_prefix(&prefix)?.parse::<usize>().ok().filter(|n| *n >= 2)?, row.value))).collect();
    later.sort();
    (!later.is_empty()).then(|| std::iter::once(first.value).chain(later.into_iter().map(|(_, value)| value)).map(|value| value.to_string()).collect::<Vec<_>>().join("/"))
}

/// A weight as PCGen prints it: two places at most, no trailing zero (`19.5`, `58`).
fn pounds(lbs: f64) -> String {
    number(&((lbs * 100.0).round() / 100.0).to_string()).unwrap_or_default()
}

/// The load the sheet holds: the carried weight, PCGen's word for the band and the three limits.
fn encumbrance_view(load: &EncumbranceDto) -> BTreeMap<String, String> {
    let band = match load.level.as_str() {
        // PCGen's word for the band past Heavy.
        "OverHeavyCapacity" => "Overload",
        other => other,
    };
    BTreeMap::from([
        ("carried.weight".to_owned(), pounds(load.total_carried_weight_lbs)),
        ("carried.load".to_owned(), band.to_owned()),
        ("load.light".to_owned(), pounds(load.light_max_lbs)),
        ("load.medium".to_owned(), pounds(load.medium_max_lbs)),
        ("load.heavy".to_owned(), pounds(load.heavy_max_lbs)),
    ])
}

/// The special abilities of the sheet: each line whose rule's pool is `special_ability`, by its
/// folded label (PCGen's `SA` name, folded). `pool_of` answers a line's pool from its rule's id.
fn special_ability_view(lines: &[SheetLineDto], pool_of: impl Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    lines
        .iter()
        .filter(|line| pool_of(&line.id).is_some_and(|pool| pool == "special_ability"))
        .map(|line| (format!("ability.{}", fold(&line.label)), "held".to_owned()))
        .collect()
}

/// The character's selected traits, which PCGen lists among its special abilities (`SA`), by folded
/// name: `trait:trait_chance_savior` -> `ability.chancesavior`.
fn trait_ability_view(selected_traits: &[String]) -> BTreeMap<String, String> {
    selected_traits
        .iter()
        .filter_map(|id| id.strip_prefix("trait:"))
        .map(|slug| (format!("ability.{}", fold(slug.strip_prefix("trait_").unwrap_or(slug))), "held".to_owned()))
        .collect()
}

/// A casting row as PCGen keys it, under `class_chassis.` or `class_spell.` (also as a
/// `multiclass.<class>.` row; a book's segment, `spontaneous` or `partial_caster` may stand before the
/// class's kind): `total_(spells|extracts)_per_day.(spell|extract)_level_<n>` -> `spells.<class>.<n>.per_day`,
/// `(spell|extract)_save_dc.…` -> `.dc`, `spells_known.…` -> `.known`, and `class_chassis.<class>.caster_level`
/// -> `spells.<class>.casterlevel`, as is a partial caster's `class_chassis.<class>.partial_caster.effective_caster_level`.
/// The class is folded as PCGen's is (`psychic_warrior` -> `psychicwarrior`); an unchained class is its
/// core class, which is the name PCGen prints (`unchained_summoner` -> `summoner`).
fn casting_field(id: &str) -> Option<String> {
    let class_key = |class: &str| fold(class.strip_prefix("unchained_").unwrap_or(class));
    let id = match id.strip_prefix("multiclass.") {
        Some(rest) => rest.split_once('.')?.1,
        None => id,
    };
    let segments: Vec<&str> = id.split('.').collect();
    if let ["class_chassis", class, "caster_level"] | ["class_chassis", class, "partial_caster", "effective_caster_level"] = segments.as_slice() {
        return Some(format!("spells.{}.casterlevel", class_key(class)));
    }
    let ["class_chassis" | "class_spell", between @ .., kind, level] = segments.as_slice() else { return None };
    let level = level.strip_prefix("spell_level_").or_else(|| level.strip_prefix("extract_level_")).filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))?;
    let kind = match *kind {
        "total_spells_per_day" | "total_extracts_per_day" => "per_day",
        "spell_save_dc" | "extract_save_dc" => "dc",
        "spells_known" => "known",
        _ => return None,
    };
    let class = between.iter().rev().find(|segment| !matches!(**segment, "spontaneous" | "partial_caster"))?;
    Some(format!("spells.{}.{level}.{kind}", class_key(class)))
}

/// The classes PCGen prints a spell list for (`SPELLLISTCLASS.<n>`).
fn pcgen_classes(export: &str) -> BTreeSet<String> {
    export
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(key, value)| key.strip_prefix("SPELLLISTCLASS.").is_some_and(|rest| !rest.contains('.')) && !value.trim().is_empty())
        .map(|(_, value)| value.trim().to_owned())
        .collect()
}

/// The `class:<id>`s the imported sheet holds, as the app reads them (`class:fighter:3,class:wizard:1`).
fn held_classes(class_summary: &str) -> BTreeSet<String> {
    class_summary.split(',').filter_map(|held| held.trim().rsplit_once(':')).map(|(class_id, _level)| class_id.to_owned()).collect()
}

/// The class list the app offers for each of `classes` (`list_class_spell_levels`, the class the
/// importer maps the name to) that the sheet holds (`held`): `classlist.<class>.<spell>` -> the
/// spell's level for that class. A class the importer maps to no class or the sheet does not hold, or
/// whose list the engine does not hold, has no row, so each of its spells reads `absent`.
fn class_list_view(classes: &BTreeSet<String>, held: &BTreeSet<String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for name in classes {
        let Some(class_id) = catalog().class_id(name).filter(|class_id| held.contains(*class_id)) else { continue };
        for class in crate::class_spell_levels::build_class_spell_levels(&[class_id.to_owned()]).classes {
            for entry in class.entries {
                out.insert(format!("classlist.{}.{}", fold(name), fold(&entry.key)), entry.level.to_string());
            }
        }
    }
    out
}

/// `(field, pcgen, codex)` over every field of PCGen's view. A value the sheet lacks reads `absent`,
/// and differs.
fn compare(pcgen: &BTreeMap<String, String>, codex: &BTreeMap<String, String>) -> Vec<(String, String, String)> {
    pcgen
        .iter()
        .map(|(field, value)| {
            let codex = match codex.get(field) {
                // A time unit is one word in any case (`rounds/day`, `Rounds/day`).
                Some(unit) if field.ends_with(".timeunit") && unit.eq_ignore_ascii_case(value) => value.clone(),
                Some(other) => other.clone(),
                None => "absent".into(),
            };
            (field.clone(), value.clone(), codex)
        })
        .collect()
}

#[derive(Debug)]
struct Explained {
    build: String,
    field: String,
    pcgen: String,
    codex: String,
}

impl Explained {
    fn covers(&self, field: &str, pcgen: &str, codex: &str) -> bool {
        let cell = |row: &str, value: &str| row == "*" || row == value;
        let field_matches = match self.field.strip_suffix('*') {
            Some(prefix) => field.starts_with(prefix),
            None => self.field == field,
        };
        field_matches && cell(&self.pcgen, pcgen) && cell(&self.codex, codex)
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
            if c[4] != RULED {
                assert!(!committed, "{}: the one reason a difference may stand is `{RULED}`: {line:?}", path.display());
                return None;
            }
            assert!(c[5].contains('§'), "{}: a ruled row names the section of the operator's ruling: {line:?}", path.display());
            Some(Explained { build: c[0].into(), field: c[1].into(), pcgen: c[2].into(), codex: c[3].into() })
        })
        .collect()
}

/// The skill points left: the level-up ledger's total (`skill_point_total`) less the saved ranks;
/// none when the engine states no total.
fn skill_points_left(total: Option<i64>, ranks: impl IntoIterator<Item = i64>) -> Option<i64> {
    total.map(|total| total - ranks.into_iter().sum::<i64>())
}

/// [`sheet_of`]'s sheet.
fn sheet_of(pcg: &Path, label: &str) -> Result<LoadSavedCharacterResponse, String> {
    imported(pcg, label).map(|(sheet, _)| sheet)
}

/// Imports `pcg` as a player does and loads it, with its skill points left ([`skill_points_left`] of the
/// saved file), or the ids of the engine's refusal; the scratch root is removed after.
fn imported(pcg: &Path, label: &str) -> Result<(LoadSavedCharacterResponse, Option<i64>), String> {
    let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let scratch = std::env::temp_dir().join(format!("codex-pcg-parity-{label}-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let out = scratch.join("out.json");
    codex_ingest::pcg_import::run(pcg, &out, &repo_root()).unwrap_or_else(|e| panic!("{label}: the converter reads the file: {e}"));
    let root = scratch.join("characters").join(label);
    let response = import_pcg_json(&std::fs::read_to_string(&out).unwrap(), &root, label, "2026-11-19T00:00:00Z", "0.0.0-test").expect("the import runs");
    let sheet = match response.outcome {
        CreateCharacterResponse::Saved { .. } => {
            let input = SavedCharacterStore::load(&root).expect("the imported character's file loads").character_input;
            let custom = load_character_custom_at_root(&root).expect("the imported character's Custom tab loads");
            let left = skill_points_left(crate::character_ledger::skill_point_total(&input, &custom), input.chosen.skill_allocations.iter().map(|a| i64::from(a.ranks)));
            Ok((load_saved_character_at_root(&root).expect("the imported character loads"), left))
        }
        CreateCharacterResponse::Blocked { diagnostics } => {
            Err(diagnostics.iter().filter(|d| d.claim_blocking).map(|d| d.id.as_str()).collect::<Vec<_>>().join(","))
        }
    };
    let _ = std::fs::remove_dir_all(&scratch);
    sheet
}

/// One build's comparison.
#[derive(Debug, Default)]
struct Compared {
    fields: usize,
    equal: usize,
    ruled: usize,
    /// Every difference no ruling covers: a `build, field, pcgen, codex` row of the committed list.
    differences: BTreeSet<String>,
    /// An export key nothing reads; a ruled row that covers no difference.
    failures: Vec<String>,
}

/// Compares one build and applies its rulings. With `PCG_PARITY_OUT` set, writes the build's
/// difference rows (`<build>.differences.tsv`), every engine row of its sheet (`<build>.rows.tsv`) and
/// every sheet line (`<build>.lines.tsv`).
fn gate(build: &str, pcg: &Path, export: &str, rows: &[Explained]) -> Compared {
    let (mut pcgen, unread) = pcgen_view(export);
    let imported = imported(pcg, build);
    let sheet = imported.as_ref().map(|(sheet, _)| sheet);
    let codex = match &imported {
        Ok((sheet, left)) => codex_view(sheet).into_iter().chain(left.map(|left| ("skillpoints.unused".to_owned(), left.to_string()))).into_iter().chain(class_list_view(&pcgen_classes(export), &held_classes(&sheet.summary.class_summary))).chain(wizard_known_cantrips(&held_classes(&sheet.summary.class_summary), &file_books(&std::fs::read_to_string(pcg).unwrap_or_default()))).collect(),
        // A refused import has none of PCGen's values: every one is a difference, and so is the refusal.
        Err(refused) => {
            pcgen.insert("import".into(), "computes".into());
            BTreeMap::from([("import".to_owned(), format!("refused: {refused}"))])
        }
    };
    abilities_by_their_names(&mut pcgen, &codex, export);
    let mine: Vec<&Explained> = rows.iter().filter(|row| row.build == build).collect();
    let mut used = vec![false; mine.len()];
    let mut out = Compared { failures: unread.iter().map(|key| format!("{build}: the export's `{key}` is read by no arm of pcgen_view")).collect(), ..Compared::default() };
    for (field, pcgen, codex) in compare(&pcgen, &codex) {
        out.fields += 1;
        if pcgen == codex {
            out.equal += 1;
        } else if let Some(at) = mine.iter().position(|row| row.covers(&field, &pcgen, &codex)) {
            used[at] = true;
            out.ruled += 1;
        } else {
            out.differences.insert(format!("{build}\t{field}\t{pcgen}\t{codex}"));
        }
    }
    out.failures.extend(mine.iter().zip(used).filter(|(_, used)| !used).map(|(row, _)| format!("stale ruled row (covers no difference): {row:?}")));
    if let Ok(dir) = std::env::var("PCG_PARITY_OUT") {
        std::fs::create_dir_all(&dir).expect("dump dir");
        let lines = |rows: Vec<String>| rows.join("\n") + "\n";
        std::fs::write(Path::new(&dir).join(format!("{build}.differences.tsv")), lines(out.differences.iter().cloned().collect())).expect("writes");
        let engine_rows = sheet.iter().flat_map(|sheet| &sheet.explanations).map(|row| format!("{}\t{}\t{}", row.id, row.value, row.detail.replace(['\t', '\n'], " "))).collect();
        std::fs::write(Path::new(&dir).join(format!("{build}.rows.tsv")), lines(engine_rows)).expect("writes");
        let sheet_lines = sheet.iter().flat_map(|sheet| &sheet.sheet_lines).map(|line| format!("{}\t{}\t{}\t{}", line.id, line.kind, line.label, line.value)).collect();
        std::fs::write(Path::new(&dir).join(format!("{build}.lines.tsv")), lines(sheet_lines)).expect("writes");
    }
    out
}

/// The rows of a committed difference list (`build, field, pcgen, codex` under a header line).
fn listed(name: &str) -> Vec<String> {
    let path = repo_root().join(CHARACTERS).join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines().skip(1).filter(|line| !line.trim().is_empty()).map(str::to_owned).collect()
}

/// What the committed list says of one build's `measured` differences: every failure, by name.
fn verdict(build: &str, measured: &BTreeSet<String>, listed: &[String]) -> Vec<String> {
    let held: BTreeSet<&String> = listed.iter().filter(|row| row.split('\t').next() == Some(build)).collect();
    let new = measured.iter().filter(|row| !held.contains(row)).map(|row| format!("a difference the committed list does not hold: {row}"));
    let gone = held.iter().filter(|row| !measured.contains(**row)).map(|row| format!("a listed difference is no longer measured (delete its row and lower {DIFFERENCE_COUNT}): {row}"));
    new.chain(gone).collect()
}

/// Compares one committed build and holds it to the committed list: its failures, by name.
fn held_to_the_list(build: &str, pcg: &Path, export: &str) -> Vec<String> {
    let mut result = gate(build, pcg, export, &ledger(&repo_root().join(HARNESS).join(LEDGER), true));
    println!("{build} (desktop): fields compared {}, equal {}, ruled {}, differences {}", result.fields, result.equal, result.ruled, result.differences.len());
    result.failures.extend(verdict(build, &result.differences, &listed(DIFFERENCES)));
    result.failures
}

/// Every build's failures, each build checked even after one fails, so one `PCG_PARITY_OUT` run writes
/// every build's list.
fn every_build_failure(builds: impl IntoIterator<Item = String>, mut check: impl FnMut(&str) -> Vec<String>) -> Vec<String> {
    builds.into_iter().flat_map(|build| check(&build)).collect()
}

fn assert_no_failure(failures: &[String]) {
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

fn sample(name: &str) {
    let pcg = oracle_dir().join("code/testsuite/PCGfiles").join(format!("{name}.pcg"));
    if !pcg.is_file() {
        println!("SKIPPED: the oracle's {name}.pcg is absent at {}", pcg.display());
        return;
    }
    let export = std::fs::read_to_string(repo_root().join(HARNESS).join("exports").join(format!("{name}.txt"))).expect("the committed export; run run.sh");
    assert_no_failure(&held_to_the_list(name, &pcg, &export));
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
#[ignore = "slow"]
fn pcg_import_parity_desktop_pf_cleric() {
    sample("pf_Cleric");
}

#[test]
#[ignore = "slow"]
fn pcg_import_parity_desktop_pf_paladin() {
    sample("pf_Paladin");
}

#[test]
#[ignore = "slow"]
fn pcg_import_parity_desktop_pf_rogue() {
    sample("pf_Rogue");
}

#[test]
fn pcg_import_parity_desktop_pf_goldielocks() {
    sample("pf_goldielocks");
}

/// Every committed Pathfinder test character (a Starfinder one is the sidecar gate's).
#[test]
#[ignore = "slow"]
fn pcg_import_parity_desktop_committed_characters() {
    let characters: BTreeMap<String, (PathBuf, PathBuf)> = committed_characters().into_iter().map(|(build, pcg, export)| (build, (pcg, export))).collect();
    let failures = every_build_failure(characters.keys().cloned(), |build| {
        let (pcg, export) = &characters[build];
        let export = std::fs::read_to_string(export).expect("the character's export");
        if export.lines().any(|line| line.starts_with("name=")) {
            println!("{build}: a Starfinder character (the sidecar's gate compares it)");
            return Vec::new();
        }
        held_to_the_list(build, pcg, &export)
    });
    assert_no_failure(&failures);
}

#[test]
fn pcg_import_parity_desktop_the_lists_hold_the_committed_number_and_name_known_builds() {
    let characters = committed_characters();
    let known: BTreeSet<&str> = SAMPLES.iter().copied().chain(characters.iter().map(|(name, _, _)| name.as_str())).collect();
    let rows = ledger(&repo_root().join(HARNESS).join(LEDGER), true);
    let unknown: Vec<&Explained> = rows.iter().filter(|row| !known.contains(row.build.as_str())).collect();
    assert!(unknown.is_empty(), "ruled rows for no build: {unknown:?}");
    let sheet = listed(DIFFERENCES);
    let strangers: Vec<&String> = sheet.iter().filter(|row| !known.contains(row.split('\t').next().unwrap_or(""))).collect();
    assert!(strangers.is_empty(), "listed differences of no build: {strangers:?}");
    assert_eq!(sheet.iter().collect::<BTreeSet<_>>().len(), sheet.len(), "{DIFFERENCES} holds a row twice");
    let path = repo_root().join(CHARACTERS).join(DIFFERENCE_COUNT);
    let count: usize = std::fs::read_to_string(&path).expect("the committed difference count").trim().parse().expect("one number");
    let total = sheet.len() + listed(IMPORT_DIFFERENCES).len();
    assert_eq!(total, count, "{DIFFERENCES} and {IMPORT_DIFFERENCES} hold {total} rows; {DIFFERENCE_COUNT} says {count} (that number only goes down)");
}

#[test]
fn pcg_import_parity_desktop_a_value_the_sheet_lacks_is_a_difference_and_is_named() {
    let view = |pairs: &[(&str, &str)]| pairs.iter().map(|(field, value)| ((*field).to_owned(), (*value).to_owned())).collect::<BTreeMap<String, String>>();
    // A weapon only PCGen lists, and the second attack of a full attack, are compared.
    let (pcgen, unread) = pcgen_view("WEAPON.0.NAME=Dagger\nWEAPON.0.TOTALHIT=+9/+4\nWEAPON.0.ATTACK.COUNT=2\nWEAPON.0.ATTACK.0=+9\nWEAPON.0.ATTACK.1=+4\nWEAPON.0.CRIT=19-20\nWEAPON.1.NAME=Dagger\nWEAPON.1.RANGE=10 ft.\nHP=30\n");
    assert_eq!(unread, Vec::<String>::new());
    assert_eq!(pcgen, view(&[("hp", "30"), ("weapon.dagger.attack.0", "9"), ("weapon.dagger.attack.1", "4"), ("weapon.dagger.crit", "19-20"), ("weapon.dagger#2.range", "10")]));
    let compared = compare(&pcgen, &view(&[("hp", "30"), ("weapon.dagger.attack.0", "9")]));
    assert_eq!(compared.iter().filter(|(_, pcgen, codex)| pcgen != codex).count(), 3);
    assert!(compared.contains(&("weapon.dagger.attack.1".to_owned(), "4".to_owned(), "absent".to_owned())));
    // A thrown line is its gear line's long name, thrown (Codex's `Stake (Wood) (Thrown)`).
    let (thrown, _) = pcgen_view("pcg.gear.1=Wooden Stake|long=Stake (Wood)|qty=1\nWEAPON.0.NAME=Wooden Stake\nWEAPON.0.RANGE=0 ft.\nWEAPON.1.NAME=Wooden Stake (Thrown)\nWEAPON.1.RANGE=10 ft.\nWEAPON.2.NAME=*Dagger +1 (Small/Thrown)\nWEAPON.2.RANGE=10 ft.\n");
    assert_eq!(thrown, view(&[("weapon.stake_wood.range", "0"), ("weapon.stake_thrown_wood.range", "10"), ("weapon.dagger_thrown.range", "10")]));
    // An export line no arm reads is named, not skipped.
    assert_eq!(pcgen_view("A.NEW.TOKEN=1\n").1, ["A.NEW.TOKEN"]);
    // One more difference than the list holds fails and is named; so does a listed one that is gone.
    let listed = ["a_build\thp\t2\t1".to_owned(), "another\thp\t2\t1".to_owned()];
    let measured = BTreeSet::from(["a_build\thp\t2\t1".to_owned()]);
    assert_eq!(verdict("a_build", &measured, &listed), Vec::<String>::new());
    let injected = BTreeSet::from(["a_build\thp\t2\t1".to_owned(), "a_build\tac\t24\t19".to_owned()]);
    assert_eq!(verdict("a_build", &injected, &listed), ["a difference the committed list does not hold: a_build\tac\t24\t19"]);
    assert!(verdict("a_build", &BTreeSet::new(), &listed)[0].contains("no longer measured"));
}

/// A prepared caster's book 0 at a level with no number known is its class list: each spell on it is
/// compared with the class list the app offers (`list_class_spell_levels`) for a class the sheet holds;
/// its own numbers are not the character's and are not compared. A spell PCGen lists that Codex's list
/// lacks is a difference, and so is every spell of a class the sheet does not hold.
#[test]
fn pcg_import_parity_desktop_a_class_list_spell_that_differs_is_a_difference() {
    let export = "SPELLLISTCLASS.0=Cleric\nSPELLLISTKNOWN.0.1=0\nSPELLBOOK.0.NAME=Known Spells\nSPELLMEM.0.0.1.0.NAME=Cure Light Wounds\nSPELLMEM.0.0.1.0.DC=14\nSPELLMEM.0.0.1.1.NAME=Fireball\n";
    let (pcgen, unread) = pcgen_view(export);
    assert_eq!(unread, Vec::<String>::new());
    assert_eq!(pcgen.get("classlist.cleric.curelightwounds").map(String::as_str), Some("1"), "{pcgen:?}");
    assert!(!pcgen.keys().any(|field| field.starts_with("spell.")), "{pcgen:?}");
    let held = held_classes("class:cleric:3");
    assert!(class_list_view(&pcgen_classes(export), &held_classes("class:fighter:3")).is_empty());
    let codex = class_list_view(&pcgen_classes(export), &held);
    assert_eq!(codex.get("classlist.cleric.curelightwounds").map(String::as_str), Some("1"));
    let differing: Vec<(String, String, String)> = compare(&pcgen, &codex).into_iter().filter(|(field, p, c)| field.starts_with("classlist.") && p != c).collect();
    assert_eq!(differing, [("classlist.cleric.fireball".to_owned(), "1".to_owned(), "absent".to_owned())]);
}

#[test]
fn pcg_import_parity_desktop_every_build_is_compared_before_the_gate_fails() {
    let mut seen = Vec::new();
    let failures = every_build_failure(["a", "b", "c"].map(str::to_owned), |build| {
        seen.push(build.to_owned());
        if build == "a" { Vec::new() } else { vec![format!("{build}: a difference")] }
    });
    assert_eq!(seen, ["a", "b", "c"], "a failing build does not stop the builds after it");
    assert_eq!(failures, ["b: a difference", "c: a difference"]);
}

/// An old export holds a weapon's full attack only as `TOTALHIT`: each of its attacks is compared.
#[test]
fn pcg_import_parity_desktop_a_full_attack_with_no_attack_lines_is_read_attack_by_attack() {
    let view = |pairs: &[(&str, &str)]| pairs.iter().map(|(field, value)| ((*field).to_owned(), (*value).to_owned())).collect::<BTreeMap<String, String>>();
    let (pcgen, unread) = pcgen_view("WEAPON.0.NAME=Rapier\nWEAPON.0.TOTALHIT=+20/+15/+10\n");
    assert!(unread.is_empty(), "{unread:?}");
    assert_eq!(pcgen, view(&[("weapon.rapier.attack.0", "20"), ("weapon.rapier.attack.1", "15"), ("weapon.rapier.attack.2", "10")]));
    // With its `ATTACK.<n>` lines, those are read and `TOTALHIT` is not.
    let (pcgen, _) = pcgen_view("WEAPON.0.NAME=Rapier\nWEAPON.0.TOTALHIT=+20/+15\nWEAPON.0.ATTACK.0=+19\n");
    assert_eq!(pcgen, view(&[("weapon.rapier.attack.0", "19")]));
}

/// An operator row marked `fixable` is open work: it is counted, and its difference still fails.
#[test]
fn pcg_import_parity_desktop_an_operator_row_marked_fixable_is_open_work() {
    let rows = [super::operator_samples::ListRow { build: "operator-1".into(), field: "ac".into(), pcgen: "26".into(), codex: "29".into(), why: "fixable".into(), decision: "a card will fix it".into() }];
    let verdict = super::operator_samples::operator_verdict("operator-1", ["operator-1\tac\t26\t29"], &rows);
    assert_eq!((verdict.explained, verdict.open), (0, 1));
    assert_eq!(verdict.failures, ["open work (fixable), not ruled: operator-1\tac\t26\t29"]);
}

#[test]
#[should_panic(expected = "the one reason a difference may stand is `ruled`")]
fn pcg_import_parity_desktop_a_committed_ledger_row_that_is_not_ruled_is_refused() {
    let path = std::env::temp_dir().join(format!("codex-parity-desktop-ledger-{}.tsv", std::process::id()));
    std::fs::write(&path, "build\tfield\tpcgen\tcodex\twhy\tdecision\na_build\thp\t2\t1\tfixable\ta card will fix it\n").unwrap();
    let rows = std::panic::catch_unwind(|| ledger(&path, true));
    let _ = std::fs::remove_file(&path);
    if let Err(panic) = rows {
        std::panic::resume_unwind(panic);
    }
}

/// Every operator sample: each `.pcg` in `$HOME/workspace/outbox/codex/samples/`, or
/// `$CODEX_OPERATOR_PCG` alone, labelled `operator-<n>`; its export and list stay in `parity/` there.
/// A sample with no export fails, and each difference is held to the sample's list
/// (`operator_samples::operator_verdict`), not to the committed number. Every sample is compared
/// before the test fails.
#[test]
#[ignore = "slow"]
fn pcg_import_parity_desktop_operator_file() {
    use super::operator_samples::{missing_exports, operator_list, operator_samples, operator_samples_dir, operator_verdict, rows_for_no_sample};
    let samples = operator_samples();
    if samples.is_empty() {
        println!("SKIPPED: no operator .pcg under {}", operator_samples_dir().display());
        return;
    }
    let mut failures = missing_exports(&samples);
    let rows = operator_list(&samples[0].export.with_file_name(LEDGER));
    failures.extend(rows_for_no_sample(&rows, &samples));
    for sample in &samples {
        let Ok(export) = std::fs::read_to_string(&sample.export) else {
            println!("{} (desktop): no PCGen export (fails)", sample.label);
            continue;
        };
        if export.lines().any(|line| line.starts_with("name=")) {
            println!("{} (desktop): SKIPPED, a Starfinder character (the sidecar's gate compares it)", sample.label);
            continue;
        }
        let result = gate(&sample.label, &sample.pcg, &export, &[]);
        let verdict = operator_verdict(&sample.label, &result.differences, &rows);
        println!(
            "{} (desktop): fields compared {}, equal {}, differences {}, ruled {}, open work rows {}, failing {}",
            sample.label,
            result.fields,
            result.equal,
            result.differences.len(),
            verdict.explained,
            verdict.open,
            result.differences.len() - verdict.explained
        );
        failures.extend(result.failures);
        failures.extend(verdict.failures);
    }
    assert_no_failure(&failures);
}

/// PCGen's line for a weapon in each hand is its two-weapon attack (CRB Table 8-7), so the view reads
/// the hand's `combat.weapon_attack_bonus.two_weapon_<hand>_hand` row as that weapon's attack, not its
/// single-attack row. The gunslinger's two pistols (the second a copy with its own damage row and no
/// attack row of its own): -6 and -10, a pistol not being light. The halfling rogue's Medium short
/// swords are one-handed for her (CRB "Inappropriately Sized Weapons"), so Two-Weapon Fighting leaves
/// -4 in each hand, PCGen's 4.
#[test]
#[ignore = "slow"]
fn pcg_import_parity_desktop_two_weapons_in_hand_are_read_as_each_hands_attack() {
    let row = |sheet: &LoadSavedCharacterResponse, id: &str| {
        sheet.explanations.iter().find(|row| row.id == format!("combat.weapon_attack_bonus.{id}")).map(|row| row.value).unwrap_or_else(|| panic!("no {id} row"))
    };
    let gunslinger = sheet_of(&repo_root().join(CHARACTERS).join("gunslinger/gunslinger.pcg"), "gunslinger").expect("the gunslinger loads");
    let pistol = row(&gunslinger, "pistol");
    assert_eq!((row(&gunslinger, "two_weapon_main_hand"), row(&gunslinger, "two_weapon_off_hand")), (pistol - 6, pistol - 10));
    assert_eq!(codex_view(&gunslinger).get("weapon.pistol.attack.0"), Some(&(pistol - 6).to_string()), "the main hand's two-weapon attack");
    let rogue = sheet_of(&repo_root().join(CHARACTERS).join("unchained_rogue/unchained_rogue.pcg"), "unchained_rogue").expect("the rogue loads");
    assert_eq!(row(&rogue, "two_weapon_main_hand"), row(&rogue, "swordshort") - 4, "a Medium short sword is not light for a halfling");
    assert_eq!(codex_view(&rogue).get("weapon.short_sword.attack.0").map(String::as_str), Some("4"), "PCGen's 4");
}

/// The view reads a special ability's row, a casting row, a race's senses row, damage reduction, the
/// iterative attacks of a full attack and the untrained Knowledge total, each keyed as PCGen's export
/// keys it, with PCGen's values. The engine counts a full attack's attacks from 1 (its 1 is the attack
/// row), PCGen from 0: the engine's attack 2 is PCGen's `attack.1`.
#[test]
#[ignore = "slow"]
fn pcg_import_parity_desktop_reads_abilities_casting_senses_iterative_attacks_and_damage_reduction() {
    let view = |build: &str| codex_view(&sheet_of(&repo_root().join(CHARACTERS).join(format!("{build}/{build}.pcg")), build).unwrap_or_else(|e| panic!("{build} loads: {e}")));
    let field = |view: &BTreeMap<String, String>, key: &str| view.get(key).cloned().unwrap_or_else(|| "absent".into());
    let aegis = view("aegis");
    assert_eq!([field(&aegis, "ability.astralrepair"), field(&aegis, "vision"), field(&aegis, "dr")], ["held", "Darkvision (60 ft.)", "3/-"]);
    let alchemist = view("alchemist");
    assert_eq!([field(&alchemist, "spells.alchemist.1.per_day"), field(&alchemist, "spells.alchemist.casterlevel")], ["3", "2"]);
    let antipaladin = view("antipaladin");
    assert_eq!([field(&antipaladin, "weapon.gauntlet_spiked.attack.0"), field(&antipaladin, "weapon.gauntlet_spiked.attack.1")], ["9", "4"]);
    assert_eq!(field(&view("bard"), "skill.knowledge"), "7", "Knowledge (Untrained) is the total of a Knowledge skill with 0 ranks");
}

fn row(id: &str, value: i16, detail: &str) -> ExplanationDto {
    ExplanationDto { id: id.to_owned(), value, detail: detail.to_owned() }
}

fn read(rows: &[ExplanationDto], weapons: &[(&str, &str)]) -> BTreeMap<String, String> {
    let weapons: BTreeMap<&str, String> = weapons.iter().map(|(copy, key)| (*copy, (*key).to_owned())).collect();
    read_engine_rows(rows, &weapons, &mut BTreeMap::new())
}

/// Every row id of the row-id contract the one table
/// `ENGINE_READS` reads is keyed as PCGen's export keys it, in the form PCGen prints.
#[test]
fn pcg_import_parity_desktop_the_one_table_reads_every_part_row_of_the_contract() {
    let rows = [
        row("skill.ranks.stealth", 12, "x"),
        row("skill.ability_modifier.stealth", 6, "x"),
        row("skill.misc.stealth", -2, "x"),
        row("skill.armor_check.stealth", 1, "x"),
        row("skill.armor_check.bluff", 0, "x"),
        row("defense.armor_class.base", 10, "x"),
        row("defense.armor_class.dodge", 1, "x"),
        row("defense.save_misc.will", 2, "x"),
        row("combat.baseline_melee_attack_misc", 1, "x"),
        row("combat.baseline_ranged_attack_misc", 0, "x"),
        row("initiative.misc", 0, "x"),
        row("initiative.bonus", 2, "x"),
        row("class_chassis.character_level", 7, "x"),
        row("defense.spell_resistance", 0, "x"),
        row("defense.armor_check_penalty", -3, "x"),
        row("defense.max_dex_bonus", 4, "x"),
        row("defense.arcane_spell_failure", 15, "x"),
        row("defense.armor_total_ac.chainshirt", 4, "+4: AC of the worn Chain Shirt: its armor bonus +4 and enhancement +0"),
        row("defense.armor_check_penalty.chainshirt", -2, "x"),
        row("defense.armor_max_dex.chainshirt", 4, "x"),
        row("defense.armor_spell_failure.chainshirt", 20, "x"),
        row("defense.shield_total_ac.buckler", 1, "+1: AC of the worn Buckler: its shield bonus +1 and enhancement +0"),
        row("defense.shield_check_penalty.buckler", -1, "x"),
        row("defense.shield_spell_failure.buckler", 5, "x"),
        row("combat.weapon_base_damage.longsword", 0, "1d8: base die"),
        row("combat.weapon_category.longsword", 0, "Martial-Melee: proficiency and use"),
        row("combat.weapon_crit_multiplier.longsword", 2, "x"),
        row("class_chassis.psychic_warrior.class_level", 5, "x"),
        row("class_chassis.cleric.concentration", 8, "x"),
    ];
    let view = read(&rows, &[("longsword", "weapon.longsword")]);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    let expected = [
        ("skill.stealth.rank", "12"),
        ("skill.stealth.abmod", "6"),
        ("skill.stealth.misc", "-2"),
        ("skill.stealth.acheck", "YES"),
        ("skill.bluff.acheck", "NONE"),
        ("ac.base", "10"),
        ("ac.dodge", "1"),
        ("save.will.misc", "2"),
        ("attack.melee.misc", "1"),
        ("attack.ranged.misc", "0"),
        ("initiative.misc", "0"),
        ("initiative.bonus", "2"),
        ("level", "7"),
        ("sr", "0"),
        ("armor_check", "-3"),
        ("max_dex", "4"),
        ("spell_failure", "15"),
        ("armor.chain_shirt.totalac", "4"),
        ("armor.chain_shirt.accheck", "-2"),
        ("armor.chain_shirt.maxdex", "4"),
        ("armor.chain_shirt.spellfail", "20"),
        ("shield.buckler.totalac", "1"),
        ("shield.buckler.accheck", "-1"),
        ("shield.buckler.spellfail", "5"),
        ("weapon.longsword.basedamage", "1d8"),
        ("weapon.longsword.category", "Martial-Melee"),
        ("weapon.longsword.mult", "2"),
        ("spells.psychicwarrior.level", "5"),
        ("spells.cleric.concentration", "8"),
    ];
    for (key, value) in expected {
        assert_eq!(field(key), value, "{key}");
    }
    // A part the table does not know is no field: the id of an unrelated row reads nothing.
    assert!(read(&[row("class_chassis.cleric.sneak_attack", 1, "x"), row("skill.ranks.", 1, "x")], &[]).is_empty());
}

/// A spell's own numbers are keyed by the book PCGen files it under: a race's spell-like ability in
/// `racial`, an item's in `magicitem` or the item's own name, a class's in its known or prepared book.
#[test]
fn pcg_import_parity_desktop_reads_a_per_spell_row_under_the_book_pcgen_prints() {
    let rows = [
        row("spell_use.race.drow.0.faeriefire.caster_level", 5, "x"),
        row("spell_use.item.ring_of_feather_falling.0.featherfall.times", 0, "x"),
        row("spell_use.item.ring_of_feather_falling.0.featherfall.time_unit", 0, "Day: at will"),
        row("spell_use.class.cleric.1.bless.save_dc", 12, "x"),
    ];
    let view = read(&rows, &[]);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    assert_eq!(field("spell.racial.0.faeriefire.casterlevel"), "5");
    assert_eq!(field("spell.magicitem.0.featherfall.times"), "0");
    assert_eq!(field("spell.ringoffeatherfalling.0.featherfall.times"), "0");
    assert_eq!(field("spell.ringoffeatherfalling.0.featherfall.timeunit"), "Day");
    assert_eq!([field("spell.knownspells.1.bless.dc"), field("spell.preparedspells.1.bless.dc"), field("spell.cleric.1.bless.dc")], ["12"; 3]);
}

/// A class's spell-like ability is also filed under PCGen's `class` book, and PCGen's time unit is
/// the same word in any case (`rounds/day` against the engine's `Rounds/day`).
#[test]
fn pcg_import_parity_desktop_a_class_spell_like_ability_reads_under_the_class_book_and_its_unit_in_any_case() {
    let rows = [row("spell_use.class.paladin.0.detectevil.time_unit", 0, "Rounds/day: Detect Evil")];
    let view = read(&rows, &[]);
    assert_eq!(view.get("spell.class.0.detectevil.timeunit").map(String::as_str), Some("Rounds/day"));
    let pcgen = BTreeMap::from([("spell.class.0.detectevil.timeunit".to_owned(), "rounds/day".to_owned())]);
    assert_eq!(compare(&pcgen, &view), [("spell.class.0.detectevil.timeunit".to_owned(), "rounds/day".to_owned(), "rounds/day".to_owned())]);
}

/// A creature's spell-like ability sits in PCGen's `Innate` book as well as `racial`; an at-will use
/// (the engine's time unit "At Will", no uses row) is printed by PCGen as uses "At Will" per "Day".
#[test]
fn pcg_import_parity_desktop_reads_an_innate_at_will_spell_as_pcgen_prints_it() {
    let rows = [row("spell_use.race.dragon_gold.0.bless.caster_level", 30, "x"), row("spell_use.race.dragon_gold.0.bless.time_unit", 0, "At Will: Bless")];
    let view = read(&rows, &[]);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    assert_eq!([field("spell.innate.0.bless.casterlevel"), field("spell.racial.0.bless.casterlevel")], ["30"; 2]);
    assert_eq!([field("spell.innate.0.bless.times"), field("spell.innate.0.bless.timeunit")], ["At Will", "Day"]);
}

/// A movement mode the engine holds besides the land speed (`speed.swim`, `speed.fly`) is PCGen's
/// `move.<mode>` line.
#[test]
fn pcg_import_parity_desktop_reads_each_movement_mode() {
    let view = read(&[row("speed.swim", 60, "x"), row("speed.fly", 250, "x")], &[]);
    assert_eq!([view.get("move.swim").map(String::as_str), view.get("move.fly").map(String::as_str)], [Some("60"), Some("250")]);
}

/// A partial caster's caster level (Paladin, Ranger) is its chassis's `partial_caster.effective_caster_level`
/// row; an unchained class's casting rows are keyed by its core class's name, as PCGen prints them.
#[test]
fn pcg_import_parity_desktop_reads_a_partial_casters_level_and_an_unchained_casters_rows() {
    assert_eq!(casting_field("class_chassis.paladin.partial_caster.effective_caster_level").as_deref(), Some("spells.paladin.casterlevel"));
    assert_eq!(casting_field("class_spell.pu.unchained_summoner.total_spells_per_day.spell_level_1").as_deref(), Some("spells.summoner.1.per_day"));
    assert_eq!(casting_field("class_chassis.wizard.caster_level").as_deref(), Some("spells.wizard.casterlevel"));
}

/// A sense is one row per sense held from any source; the sheet prints them by name, ranged ones with
/// their feet. No sense row is no field, so the race row's read (`none`) still answers.
#[test]
fn pcg_import_parity_desktop_reads_the_senses_rows_as_pcgens_vision_line() {
    let rows = [row("senses.low_light_vision", 1, "x"), row("senses.darkvision", 60, "x"), row("senses.blindsense", 30, "x")];
    assert_eq!(sense_words(&rows).as_deref(), Some("Blindsense (30 ft.), Darkvision (60 ft.), Low-Light Vision"));
    assert_eq!(sense_words(&[row("race.human.senses", 0, "x")]), None);
}

/// The first attack of a full attack is the baseline row, each further one its iterative row, joined
/// by `/` as PCGen prints them (`+10/+5` is `10/5` once read).
#[test]
fn pcg_import_parity_desktop_joins_the_baseline_iterative_attacks() {
    let rows = [
        row("combat.baseline_melee_iterative_attack.3", 1, "x"),
        row("combat.baseline_melee_attack_bonus", 11, "x"),
        row("combat.baseline_melee_iterative_attack.2", 6, "x"),
        row("combat.baseline_ranged_attack_bonus", 8, "x"),
    ];
    assert_eq!(full_attack(&rows, "melee").as_deref(), Some("11/6/1"));
    assert_eq!(full_attack(&rows, "ranged"), None, "no iterative row: the single-attack arm reads the first");
}

/// The sheet's load: the carried weight, the band PCGen words and the three limits, in pounds.
#[test]
fn pcg_import_parity_desktop_reads_the_encumbrance_weight_band_and_limits() {
    let load = |level: &str, carried: f64| EncumbranceDto {
        total_carried_weight_lbs: carried,
        total_carried_cost_gp: 0.0,
        light_max_lbs: 58.0,
        medium_max_lbs: 116.0,
        heavy_max_lbs: 175.0,
        remaining_lbs: 0.0,
        level: level.to_owned(),
        load_max_dex_cap: None,
        load_armor_check_penalty: 0,
        per_item: Vec::new(),
        unresolved_item_ids: Vec::new(),
    };
    let view = encumbrance_view(&load("Medium", 64.0600000001));
    let expected = [("carried.weight", "64.06"), ("carried.load", "Medium"), ("load.light", "58"), ("load.medium", "116"), ("load.heavy", "175")];
    for (key, value) in expected {
        assert_eq!(view.get(key).map(String::as_str), Some(value), "{key}");
    }
    assert_eq!(encumbrance_view(&load("Light", 19.5)).get("carried.weight").map(String::as_str), Some("19.5"));
    assert_eq!(encumbrance_view(&load("OverHeavyCapacity", 400.0)).get("carried.load").map(String::as_str), Some("Overload"));
}

/// A special ability is a line of the sheet whose rule's pool is `special_ability`, keyed by its
/// folded label; a line of another pool (a feat) is no ability.
#[test]
fn pcg_import_parity_desktop_reads_the_special_ability_lines_of_the_sheet() {
    let line = |id: &str, label: &str| SheetLineDto { id: id.to_owned(), kind: "class_feature".to_owned(), label: label.to_owned(), form: "words".to_owned(), value: String::new(), also: Vec::new(), prose: String::new(), condition: None };
    let lines = [line("core_rulebook:class_feature:evasion", "Evasion"), line("core_rulebook:feat:dodge", "Dodge"), line("core_rulebook:class_feature:trap_sense", "Trap Sense")];
    let pool_of = |id: &str| match id {
        "core_rulebook:feat:dodge" => Some("feat".to_owned()),
        "core_rulebook:class_feature:evasion" | "core_rulebook:class_feature:trap_sense" => Some("special_ability".to_owned()),
        _ => None,
    };
    let view = special_ability_view(&lines, pool_of);
    assert_eq!(view.keys().map(String::as_str).collect::<Vec<_>>(), ["ability.evasion", "ability.trapsense"]);
    assert!(view.values().all(|v| v == "held"));
}

/// A class feature the Class Features list shows under its magnitude's row is the ability PCGen prints:
/// a multiclass swashbuckler's Derring-Do uses row and its Kip-Up grant row are `ability.derringdo` and
/// `ability.kipup`. A row worded "correctly absent" is no ability.
#[test]
fn pcg_import_parity_desktop_a_class_features_magnitude_row_is_the_ability_pcgen_prints() {
    let rows = [
        row("multiclass.swashbuckler.class_feature.acg.swashbuckler.derring_do_uses_per_day", 6, "x"),
        row("multiclass.swashbuckler.class_feature.acg.swashbuckler.deed.kip_up_grant", 0, "x"),
        row("multiclass.swashbuckler.class_feature.acg.swashbuckler.precise_strike_critical_damage", 20, "x"),
        row("class_feature.acg.swashbuckler.deed.superior_feint_grant", 0, "correctly absent at level 3"),
    ];
    let view = feature_ability_view(&rows);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    assert_eq!([field("ability.derringdo"), field("ability.kipup"), field("ability.precisestrike")], ["held"; 3], "{view:?}");
    assert_eq!(field("ability.superiorfeint"), "absent");
}

/// One sheet row for a feature that works "with a light or one-handed ... weapon" holds each weapon kind
/// PCGen prints as its own line (`Precise Strike (Light)`, `Precise Strike (One-Handed)`); a kind the row
/// does not name is not held.
#[test]
fn pcg_import_parity_desktop_a_feature_row_naming_weapon_kinds_holds_each_kinds_line() {
    let rows = [row("multiclass.swashbuckler.class_feature.acg.swashbuckler.precise_strike_damage", 3, "Swashbuckler level 3 Precise Strike: +3 bonus damage with a light or one-handed piercing melee weapon, equal to swashbuckler level.")];
    let view = feature_ability_view(&rows);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    assert_eq!([field("ability.precisestrike"), field("ability.precisestrikelight"), field("ability.precisestrikeonehanded")], ["held"; 3], "{view:?}");
    assert_eq!(field("ability.precisestriketwohanded"), "absent");
}

/// A skill used through a Perform skill: the sheet's Versatile Performance line names the skill and its
/// Perform skill, and PCGen's line for it (`Bluff (Perform (Sing))`) has the Perform skill's numbers.
#[test]
fn pcg_import_parity_desktop_a_perform_stand_in_the_sheet_states_is_the_perform_skills_line() {
    let line = |label: &str| SheetLineDto { id: "x".to_owned(), kind: "class_feature".to_owned(), label: label.to_owned(), form: "words".to_owned(), value: "+1".to_owned(), also: Vec::new(), prose: String::new(), condition: None };
    let lines = [line("Skald Versatile Performance (Sing) (ranks in Bluff (Perform (Sing)))"), line("Skald Versatile Performance (Sing)")];
    let view: BTreeMap<String, String> = [("skill.performsing", "6"), ("skill.performsing.rank", "1"), ("skill.performsing.abmod", "5"), ("skill.performsing.misc", "0"), ("skill.performsing.acheck", "NONE")].into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
    let stand_in = perform_stand_in_view(&lines, &view);
    assert_eq!(
        stand_in.into_iter().collect::<Vec<_>>(),
        [("skill.bluffperformsing", "6"), ("skill.bluffperformsing.abmod", "5"), ("skill.bluffperformsing.acheck", "NONE"), ("skill.bluffperformsing.misc", "0"), ("skill.bluffperformsing.rank", "1")].map(|(k, v)| (k.to_owned(), v.to_owned()))
    );
}

/// PCGen lists a trait among the special abilities; the sheet holds it as a selected trait, keyed
/// by its folded name (the id's `trait_` part is no part of the name). An id of another kind is none.
#[test]
fn pcg_import_parity_desktop_a_selected_trait_is_a_special_ability_pcgen_lists() {
    let selected = ["trait:trait_chance_savior".to_owned(), "trait:reactionary".to_owned(), "trait_choice:x".to_owned()];
    let view = trait_ability_view(&selected);
    assert_eq!(view.keys().map(String::as_str).collect::<Vec<_>>(), ["ability.chancesavior", "ability.reactionary"]);
    assert!(view.values().all(|v| v == "held"));
}

/// A weapon in each hand: PCGen's line for it is its two-weapon attack, and the hand's penalty (the
/// hand row less the weapon's own attack row) is on each of the iterative attacks of that line too.
#[test]
fn pcg_import_parity_desktop_the_two_weapon_penalty_is_on_every_attack_of_the_line() {
    let rows = [
        row("combat.weapon_attack_bonus.lance", 18, "Attack bonus with the equipped Lance: x"),
        row("combat.weapon_attack_bonus.two_weapon_main_hand", 12, "Two-weapon fighting, main hand (Lance (Base)): x"),
        row("combat.weapon_iterative_attack.lance.1", 18, "x"),
        row("combat.weapon_iterative_attack.lance.2", 13, "x"),
        row("combat.weapon_iterative_attack.lance.3", 8, "x"),
    ];
    let weapons = BTreeMap::from([("lance", "weapon.lance".to_owned())]);
    let view = two_weapon_view(&rows, &weapons);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    assert_eq!([field("weapon.lance.attack.0"), field("weapon.lance.attack.1"), field("weapon.lance.attack.2")], ["12", "7", "2"]);
}

/// Two copies of one weapon kind, one in each hand: the off hand's line is the second copy's, read by the
/// attack its row states, with the off hand's penalty on every iterative attack of that copy.
#[test]
fn pcg_import_parity_desktop_the_off_hand_copy_of_the_same_kind_reads_as_its_own_line() {
    let rows = [
        row("combat.weapon_attack_bonus.scimitar", 21, "Attack bonus with the equipped +3 frost scimitar: x"),
        row("combat.weapon_attack_bonus.scimitar.1", 20, "Attack bonus with the equipped +2 defending scimitar: x"),
        row("combat.weapon_iterative_attack.scimitar.1", 21, "x"),
        row("combat.weapon_iterative_attack.scimitar.2", 16, "x"),
        row("combat.weapon_iterative_attack.scimitar.1.1", 20, "x"),
        row("combat.weapon_iterative_attack.scimitar.1.2", 15, "x"),
        row("combat.weapon_attack_bonus.two_weapon_main_hand", 17, "Two-weapon fighting, main hand (Scimitar (Base)): its attack (+21) + two-weapon penalty (-4; x) = +17."),
        row("combat.weapon_attack_bonus.two_weapon_off_hand", 16, "Two-weapon fighting, off hand (Scimitar (Base)): its attack (+20) + two-weapon penalty (-4; x) = +16."),
    ];
    let weapons = BTreeMap::from([("scimitar", "weapon.frost_scimitar".to_owned()), ("scimitar.1", "weapon.defending_scimitar".to_owned())]);
    let view = two_weapon_view(&rows, &weapons);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    assert_eq!([field("weapon.frost_scimitar.attack.0"), field("weapon.frost_scimitar.attack.1")], ["17", "12"], "{view:?}");
    assert_eq!([field("weapon.defending_scimitar.attack.0"), field("weapon.defending_scimitar.attack.1")], ["16", "11"], "{view:?}");
}

/// A weapon PCGen prints plain and again with a temporary bonus (`<name> [<bonus>]`) is the sheet's one line with
/// the bonus on: the bracketed line takes the weapon's key and the plain one is not read.
#[test]
fn pcg_import_parity_desktop_a_weapon_line_with_a_temporary_bonus_reads_as_the_weapons_line() {
    let export = "WEAPON.0.NAME=*Flail +1 (Heavy)\nWEAPON.0.ATTACK.0=+12\nWEAPON.0.DAMAGE=1d10+7\nWEAPON.1.NAME=*Flail +1 (Heavy) [Power Attack (Two-Handed)]\nWEAPON.1.ATTACK.0=+10\nWEAPON.1.DAMAGE=1d10+13\nWEAPON.2.NAME=*Spiked Gauntlet\nWEAPON.2.ATTACK.0=+10\n";
    let (view, _) = pcgen_view(export);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    assert_eq!([field("weapon.flail_heavy.attack.0"), field("weapon.flail_heavy.damage"), field("weapon.gauntlet_spiked.attack.0")], ["10", "1d10+13", "10"], "{view:?}");
    assert!(view.keys().all(|key| !key.contains("power") && !key.contains('#')), "{view:?}");
}

/// The wizard knows every 0-level spell of its list; the sheet reads each as a known spell at the
/// wizard's level, with the save DC of a 0-level spell (the 1st-level DC less 1).
#[test]
fn pcg_import_parity_desktop_a_wizard_knows_every_cantrip_of_its_list() {
    let rows = [row("class_chassis.wizard.caster_level", 5, "x"), row("class_chassis.wizard.spell_save_dc.spell_level_1", 16, "x")];
    let view = wizard_cantrip_view(&rows, &BTreeSet::from(["class:wizard".to_owned()]));
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    assert_eq!([field("spell.knownspells.0.acidsplash.casterlevel"), field("spell.knownspells.0.acidsplash.times"), field("spell.knownspells.0.acidsplash.dc")], ["5", "1", "15"]);
    assert!(wizard_cantrip_view(&rows, &BTreeSet::from(["class:fighter".to_owned()])).is_empty(), "another class has no cantrip book");
}

/// An alchemist's bomb rows (`bomb_damage`, `bomb_dc`, `bomb_uses_per_day`) are the one `Bomb` ability.
#[test]
fn pcg_import_parity_desktop_a_row_family_reads_as_its_one_ability() {
    assert_eq!(ability_name("bomb_damage"), "bomb");
    assert_eq!(ability_name("bomb_uses_per_day"), "bomb");
    assert_eq!(ability_name("astral_repair"), "astralrepair");
}

/// PCGen lists the race, a class's bonus-feat bookkeeping and a feat it also lists as special
/// abilities; none is an ability the sheet holds.
#[test]
fn pcg_import_parity_desktop_the_races_name_and_bonus_feat_bookkeeping_are_no_abilities() {
    let export = "RACE=Tiefling\nSA.0.NAME=Tiefling\nSA.1.NAME=Bonus Feat\nSA.2.NAME=Monk Bonus Feat\nSA.3.NAME=Scribe Scroll\nSA.4.NAME=Evasion\nFEAT.0.NAME=Scribe Scroll\n";
    let (view, _) = pcgen_view(export);
    let abilities: Vec<&str> = view.keys().filter(|key| key.starts_with("ability.")).map(String::as_str).collect();
    assert_eq!(abilities, ["ability.bonusfeat", "ability.evasion"]);
}

/// PCGen's "No Racial Subtype" line records an empty subtype pick (its record's whole text is "You have
/// chosen no racial subtype."); it states no rule, so it is no ability the sheet holds.
#[test]
fn pcg_import_parity_desktop_a_line_whose_record_states_no_rule_is_no_ability() {
    let export = "RACE=Human\nSA.0.NAME=No Racial Subtype\nSA.1.NAME=Evasion\n";
    let (view, _) = pcgen_view(export);
    let abilities: Vec<&str> = view.keys().filter(|key| key.starts_with("ability.")).map(String::as_str).collect();
    assert_eq!(abilities, ["ability.evasion"]);
}

/// An item's spell the sheet holds as an `item_spell` row (the item's folded name, the spell) is
/// PCGen's per-spell numbers under the `magicitem` book and the item's own book.
#[test]
fn pcg_import_parity_desktop_an_item_spell_row_reads_under_the_magic_item_book_and_the_items_name() {
    let rows = [row("item_spell.ringoffeatherfalling.featherfall", 0, "Ring of Feather Falling: Feather Fall, at will, caster level 1")];
    let view = read_item_spells(&rows);
    let field = |key: &str| view.get(key).map_or("absent", String::as_str);
    for book in ["magicitem", "ringoffeatherfalling"] {
        assert_eq!([field(&format!("spell.{book}.0.featherfall.casterlevel")), field(&format!("spell.{book}.0.featherfall.times")), field(&format!("spell.{book}.0.featherfall.timeunit"))], ["1", "At Will", "Day"], "{book}");
    }
}

/// A splash weapon's flask and a wooden stake name one weapon on both sides: Codex's record names
/// (`Acid (Flask)`, `Wooden Stake`) key as PCGen's (`Acid`, `Stake (Wood)`).
#[test]
fn pcg_import_parity_desktop_a_flask_and_a_wooden_stake_key_as_pcgen_names_them() {
    for (codex, pcgen) in [
        ("Acid (Flask)", "Acid"),
        ("Alchemist's Fire (Flask)", "Alchemist's Fire"),
        ("Holy Water (Flask)", "Holy Water"),
        ("Wooden Stake", "Stake (Wood)"),
        ("Wooden Stake (Thrown)", "Stake (Thrown/Wood)"),
    ] {
        assert_eq!(weapon_key(codex), weapon_key(pcgen), "{codex}");
    }
    assert_eq!(weapon_key("Stake (Wood)"), "stake_wood");
}

/// An unchained caster's level and concentration rows are keyed by its core class, as PCGen prints them.
#[test]
fn pcg_import_parity_desktop_an_unchained_casters_level_and_concentration_read_under_its_core_class() {
    let fields = read(&[row("class_chassis.unchained_summoner.concentration", 8, "x"), row("class_chassis.unchained_summoner.class_level", 4, "x")], &[]);
    assert_eq!(fields.get("spells.summoner.concentration").map(String::as_str), Some("8"), "{fields:?}");
    assert_eq!(fields.get("spells.summoner.level").map(String::as_str), Some("4"), "{fields:?}");
}

/// A class feature's attack row ("with Shifter Claw (2 attacks)") is PCGen's natural attack line
/// `Shifter Claw (Natural/Primary)`, its two claws the line's `attack.0` and `attack.1`; a held
/// weapon's row ("with the equipped Longsword") keeps its own key.
#[test]
fn pcg_import_parity_desktop_a_class_features_attack_reads_as_pcgens_natural_attack_line() {
    let rows = [
        row("combat.weapon_attack_bonus.shifterclaw", 12, "Attack bonus with Shifter Claw (2 attacks): base attack bonus (+3) + Strength (+9) = 12."),
        row("combat.weapon_attack_bonus.hair", 3, "Attack bonus with Hair: base (+3) + Intelligence (+5) + secondary natural attack (-5) = 3."),
        row("combat.weapon_attack_bonus.longsword", 7, "Attack bonus with the equipped Longsword: base (+3) = 7."),
    ];
    let weapons = weapon_lines(&rows, &mut BTreeMap::new());
    assert_eq!(weapons.get("shifterclaw").map(String::as_str), Some("weapon.claw_natural_primary_shifter"));
    assert_eq!(weapons.get("hair").map(String::as_str), Some("weapon.hair_natural_secondary"));
    assert_eq!(weapons.get("longsword").map(String::as_str), Some("weapon.longsword"));
    let repeats = natural_attack_repeats(&rows, &weapons);
    assert_eq!(repeats, BTreeMap::from([("weapon.claw_natural_primary_shifter.attack.1".to_owned(), "12".to_owned())]));
}

/// A class feature's attack line reads its critical range, multiplier and range from the Weapons table's
/// row (a range increment of none prints `0`), and PCGen's natural-attack category is the sheet's words.
#[test]
fn pcg_import_parity_desktop_a_class_features_attack_line_reads_its_weapons_table_row() {
    let parts = granted_line_parts("weapon.claw_natural_primary_shifter", Some([20, 20]), Some(2), None);
    assert_eq!(parts, BTreeMap::from([("weapon.claw_natural_primary_shifter.crit".to_owned(), "20".to_owned()), ("weapon.claw_natural_primary_shifter.mult".to_owned(), "2".to_owned()), ("weapon.claw_natural_primary_shifter.range".to_owned(), "0".to_owned())]));
    assert_eq!(granted_line_parts("weapon.x", Some([19, 20]), None, Some(10)).get("weapon.x.crit").map(String::as_str), Some("19-20"));
    assert_eq!(category_words("Natural-Natural,Melee"), "Natural-Melee");
    assert_eq!(category_words("Martial-Melee"), "Martial-Melee");
}

/// The wizard's known 0-level spells are those of the books the file loads: its count is PCGen's level-0
/// `known`, and a book not loaded holds none back.
#[test]
fn pcg_import_parity_desktop_a_wizard_knows_the_cantrips_of_the_books_the_file_loads() {
    let wizard = BTreeSet::from(["class:wizard".to_owned()]);
    let books = file_books("CAMPAIGN:Core Rulebook\nCAMPAIGN:Ultimate Equipment\nCAMPAIGN:Advanced Player's Guide\n");
    assert_eq!(books.len(), 3);
    assert_eq!(wizard_known_cantrips(&wizard, &books), BTreeMap::from([("spells.wizard.0.known".to_owned(), "21".to_owned())]));
    let more = wizard_cantrips_in_books(&wizard, &file_books("CAMPAIGN:Core Rulebook\nCAMPAIGN:Ultimate Combat\n"));
    assert!(more.iter().any(|key| fold(key) == "hauntedfeyaspect"), "a loaded book's cantrip is in the book");
    assert!(!wizard_cantrips_in_books(&wizard, &books).iter().any(|key| fold(key) == "hauntedfeyaspect"));
    assert!(wizard_known_cantrips(&BTreeSet::from(["class:fighter".to_owned()]), &books).is_empty());
}

/// A creature's Fly total takes its size's Fly modifier (CRB Fly: Colossal -8), and a swim speed gives
/// a +8 racial bonus on Swim (CRB Swim): the gold dragon great wyrm's totals are PCGen's (Fly 19, Swim 24).
#[test]
fn pcg_import_parity_desktop_a_creatures_fly_takes_its_size_and_a_swim_speed_adds_8_to_swim() {
    let pcg = oracle_dir().join("code/testsuite/PCGfiles/pf_goldielocks.pcg");
    if !pcg.is_file() {
        println!("SKIPPED: the oracle's pf_goldielocks.pcg is absent at {}", pcg.display());
        return;
    }
    let sheet = sheet_of(&pcg, "pf_goldielocks_fly_swim").expect("the great wyrm imports");
    let row = |id: &str| sheet.explanations.iter().find(|row| row.id == id).map(|row| (row.value, row.detail.clone()));
    let total = |skill: &str| row(&format!("skill.total.{skill}")).map(|(value, _)| value);
    assert_eq!((total("fly"), total("swim")), (Some(19), Some(24)), "fly {:?}; swim {:?}", row("skill.total.fly"), row("skill.total.swim"));
    assert!(row("skill.total.swim").is_some_and(|(_, detail)| detail.contains("swim speed +8 racial")), "{:?}", row("skill.total.swim"));
}

/// PCGen's skill points left (`pcg.skillpoints.unused=`, its `SKILLPOINTS.UNUSED` token) is the
/// `skillpoints.unused` field; the language list (`pcg.languages=`) is the sidecar gate's, no field here.
#[test]
fn pcg_import_parity_desktop_the_skill_points_left_are_read_and_compared() {
    let view = |pairs: &[(&str, &str)]| pairs.iter().map(|(field, value)| ((*field).to_owned(), (*value).to_owned())).collect::<BTreeMap<String, String>>();
    let (pcgen, unread) = pcgen_view("pcg.skillpoints.unused=0\npcg.languages=Common, Elven\n");
    assert!(unread.is_empty(), "{unread:?}");
    assert_eq!(pcgen, view(&[("skillpoints.unused", "0")]));
    // Codex's side is the skill point total less the saved ranks: three points not spent differ.
    assert_eq!(skill_points_left(Some(40), [10, 12, 15]), Some(3));
    assert_eq!(skill_points_left(None, [1]), None, "a total the engine cannot state is no value");
    let codex = view(&[("skillpoints.unused", "3")]);
    assert_eq!(compare(&pcgen, &codex), [("skillpoints.unused".to_owned(), "0".to_owned(), "3".to_owned())]);
    // An export made before the template held the key compares no skill points left.
    let (old, _) = pcgen_view("HP=30\n");
    assert_eq!(compare(&old, &codex.into_iter().chain([("hp".to_owned(), "30".to_owned())]).collect()), [("hp".to_owned(), "30".to_owned(), "30".to_owned())]);
}

/// PCGen prints an ability taken more than once with its count (`+1 CON Score Bonus (2x)`) and an ability
/// with choices with them (`+1 Skill Rank (Bluff, Diplomacy)`); the sheet's line carries the record's own
/// label. Such a field is compared under the name less its last parenthesis when the sheet holds that
/// name and not the whole one. A field the sheet holds whole, or a base PCGen also prints alone, stays.
#[test]
fn pcg_import_parity_desktop_an_ability_with_its_count_or_choices_is_compared_by_its_name() {
    let export = "SA.0.NAME=+1 CON Score Bonus (2x)\nSA.1.NAME=+1 Skill Rank (Bluff, Diplomacy, Knowledge (Planes))\nSA.2.NAME=Add Language (Elven)\nSA.3.NAME=Weapon Training (Light)\nSA.4.NAME=Precise Strike (Light)\nSA.5.NAME=Precise Strike\n";
    let (mut pcgen, unread) = pcgen_view(export);
    assert!(unread.is_empty(), "{unread:?}");
    let codex: BTreeMap<String, String> =
        ["ability.1conscorebonus", "ability.1skillrank", "ability.weapontraininglight", "ability.weapontraining", "ability.precisestrike"].iter().map(|field| ((*field).to_owned(), "held".to_owned())).collect();
    abilities_by_their_names(&mut pcgen, &codex, export);
    assert_eq!(
        pcgen.keys().map(String::as_str).collect::<Vec<_>>(),
        ["ability.1conscorebonus", "ability.1skillrank", "ability.addlanguageelven", "ability.precisestrike", "ability.precisestrikelight", "ability.weapontraininglight"]
    );
}
