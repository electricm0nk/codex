//! The one place a record's display name is derived (decisions.md §22). A generated record's
//! `name` can be an unfilled source template (`[NAME] Giant-hide`, `Metamagic Rod of [NAME]`)
//! while its variant, `data.key` (`Giant Hide (Hill)`), says which item it is. The name a screen
//! shows comes from [`display_name`]: the operator-approved name for that variant when the
//! approved list holds one, else the record's own name. Every producer of a player-facing name
//! (sheet-rule labels through [`crate::rules_core::sheet_rule::display_label`], the equipment
//! loader, the Market and the feat catalog) asks here, so shipping a name is one table row.

use crate::rules_core::sheet_rule::slug;

/// Approved names by variant (`data.key`). Names are proposed from the book text in
/// `artifacts/epic_4/proposed-names.md`; the operator approved the list at E4.G (decisions.md §22,
/// 20-a), and a record with no row here shows its own name.
const APPROVED: &[(&str, &str)] = &[
    ("Base Focus Power ~ Cloud Mind", "Cloud Mind (Enchantment)"),
    ("Base Focus Power ~ Energy Ray", "Energy Ray (Evocation)"),
    ("Base Focus Power ~ Legacy Weapon", "Legacy Weapon (Transmutation)"),
    ("Base Focus Power ~ Mind Barrier", "Mind Barrier (Abjuration)"),
    ("Base Focus Power ~ Mind Fear", "Mind Fear (Necromancy)"),
    ("Base Focus Power ~ Minor Figment", "Minor Figment (Illusion)"),
    ("Base Focus Power ~ Servitor", "Servitor (Conjuration)"),
    ("Base Focus Power ~ Sudden Insight", "Sudden Insight (Divination)"),
    ("Companion Stone (Diplomacy)", "Companion Stone of Diplomacy"),
    ("Companion Stone (Electrical Protection)", "Companion Stone of Electrical Protection"),
    ("Companion Stone (Far Sight)", "Companion Stone of Far Sight"),
    ("Companion Stone (Fire)", "Companion Stone of Fire"),
    ("Companion Stone (Fortify)", "Companion Stone of Fortify"),
    ("Companion Stone (Truthful Dealings)", "Companion Stone of Truthful Dealings"),
    ("Crossbow (Double)", "Crossbow, Double"),
    ("Giant Hide (Cloud)", "Cloud Giant-hide"),
    ("Giant Hide (Fire)", "Fire Giant-hide"),
    ("Giant Hide (Frost)", "Frost Giant-hide"),
    ("Giant Hide (Hill)", "Hill Giant-hide"),
    ("Giant Hide (Ogre)", "Ogre-hide"),
    ("Giant Hide (Stone)", "Stone Giant-hide"),
    ("Giant Hide (Storm)", "Storm Giant-hide"),
    ("Giant Hide (Troll)", "Troll-hide"),
    ("Implement School Focus Power ~ Aegis", "Aegis (Abjuration)"),
    ("Implement School Focus Power ~ Binding Pattern", "Binding Pattern (Enchantment)"),
    ("Implement School Focus Power ~ Cloak Image", "Cloak Image (Illusion)"),
    ("Implement School Focus Power ~ Color Beam", "Color Beam (Illusion)"),
    ("Implement School Focus Power ~ Conjure Implement", "Conjure Implement (Conjuration)"),
    ("Implement School Focus Power ~ Danger Sight", "Danger Sight (Divination)"),
    ("Implement School Focus Power ~ Energy Blast", "Energy Blast (Evocation)"),
    ("Implement School Focus Power ~ Energy Shield", "Energy Shield (Abjuration)"),
    ("Implement School Focus Power ~ Energy Ward", "Energy Ward (Evocation)"),
    ("Implement School Focus Power ~ Flesh Mend", "Flesh Mend (Conjuration)"),
    ("Implement School Focus Power ~ Flesh Rot", "Flesh Rot (Necromancy)"),
    ("Implement School Focus Power ~ Forced Alliance", "Forced Alliance (Enchantment)"),
    ("Implement School Focus Power ~ Future Gaze", "Future Gaze (Divination)"),
    ("Implement School Focus Power ~ Globe of Negation", "Globe of Negation (Abjuration)"),
    ("Implement School Focus Power ~ Inspired Assault", "Inspired Assault (Enchantment)"),
    ("Implement School Focus Power ~ Light Matrix", "Light Matrix (Evocation)"),
    ("Implement School Focus Power ~ Loci Sentry", "Loci Sentry (Abjuration)"),
    ("Implement School Focus Power ~ Masquerade", "Masquerade (Illusion)"),
    ("Implement School Focus Power ~ Mental Discord", "Mental Discord (Enchantment)"),
    ("Implement School Focus Power ~ Mind Eye", "Mind Eye (Divination)"),
    ("Implement School Focus Power ~ Mind Over Gravity", "Mind Over Gravity (Transmutation)"),
    ("Implement School Focus Power ~ Mind Slumber", "Mind Slumber (Enchantment)"),
    ("Implement School Focus Power ~ Mind Steed", "Mind Steed (Conjuration)"),
    ("Implement School Focus Power ~ Mirage", "Mirage (Illusion)"),
    ("Implement School Focus Power ~ Necromantic Servant", "Necromantic Servant (Necromancy)"),
    ("Implement School Focus Power ~ Obey", "Obey (Enchantment)"),
    ("Implement School Focus Power ~ Object Seer", "Object Seer (Divination)"),
    ("Implement School Focus Power ~ Pain Wave", "Pain Wave (Necromancy)"),
    ("Implement School Focus Power ~ Philosopher's Touch", "Philosopher's Touch (Transmutation)"),
    ("Implement School Focus Power ~ Planar Ward", "Planar Ward (Abjuration)"),
    ("Implement School Focus Power ~ Powerful Connection", "Powerful Connection (Divination)"),
    ("Implement School Focus Power ~ Psychic Curse", "Psychic Curse (Necromancy)"),
    ("Implement School Focus Power ~ Psychic Fog", "Psychic Fog (Conjuration)"),
    ("Implement School Focus Power ~ Purge Corruption", "Purge Corruption (Conjuration)"),
    ("Implement School Focus Power ~ Quickness", "Quickness (Transmutation)"),
    ("Implement School Focus Power ~ Radiance", "Radiance (Evocation)"),
    ("Implement School Focus Power ~ Shadow Beast", "Shadow Beast (Illusion)"),
    ("Implement School Focus Power ~ Shape Mastery", "Shape Mastery (Evocation)"),
    ("Implement School Focus Power ~ Side Step", "Side Step (Conjuration)"),
    ("Implement School Focus Power ~ Size Alteration", "Size Alteration (Transmutation)"),
    ("Implement School Focus Power ~ Soulbound Puppet", "Soulbound Puppet (Necromancy)"),
    ("Implement School Focus Power ~ Spirit Shroud", "Spirit Shroud (Necromancy)"),
    ("Implement School Focus Power ~ Sudden Speed", "Sudden Speed (Transmutation)"),
    ("Implement School Focus Power ~ Telekinetic Mastery", "Telekinetic Mastery (Transmutation)"),
    ("Implement School Focus Power ~ Unraveling", "Unraveling (Abjuration)"),
    ("Implement School Focus Power ~ Unseen", "Unseen (Illusion)"),
    ("Implement School Focus Power ~ Wall of Power", "Wall of Power (Evocation)"),
    ("Implement School Focus Power ~ Watchful Eye", "Watchful Eye (Divination)"),
    ("Ioun Stone (Dull Grey)", "Ioun Stone, Dull Grey"),
    ("Ioun Stone (Green and White)", "Ioun Stone, Green and White"),
    ("Ioun Stone (Rainbow)", "Ioun Stone, Rainbow"),
    ("Meld Stone (Alchemist)", "Meld Stone of the Alchemist"),
    ("Meld Stone (Inflitrator)", "Meld Stone of the Infiltrator"),
    ("Meld Stone (Nimble Trickster)", "Meld Stone of the Nimble Trickster"),
    ("Oil (Of Silence)", "Oil of Silence"),
    ("Psicrown (Astral Legion)", "True Psicrown of the Astral Legion"),
    ("Psicrown (Beast)", "Lesser Psicrown of the Beast"),
    ("Psicrown (Cautious Warrior)", "Greater Psicrown of the Cautious Warrior"),
    ("Psicrown (Discerning Watcher)", "Greater Psicrown of the Discerning Watcher"),
    ("Psicrown (Dominator)", "Greater Psicrown of the Dominator"),
    ("Psicrown (Evader)", "True Psicrown of the Evader"),
    ("Psicrown (Fiery Ruin)", "Lesser Psicrown of Fiery Ruin"),
    ("Psicrown (Force and Fire)", "True Psicrown of Force and Fire"),
    ("Psicrown (Kinetic Control)", "True Psicrown of Kinetic Control"),
    ("Psicrown (Temporal Juggler)", "Greater Psicrown of the Temporal Juggler"),
    ("Psicrown (Traveler)", "Lesser Psicrown of the Traveler"),
    ("Psionatrix (Clairsentience)", "Psionatrix of Clairsentience"),
    ("Psionatrix (Metacreativity)", "Psionatrix of Metacreativity"),
    ("Psionatrix (Psychokinesis)", "Psionatrix of Psychokinesis"),
    ("Psionatrix (Psychometabolism)", "Psionatrix of Psychometabolism"),
    ("Psionatrix (Psychoportation)", "Psionatrix of Psychoportation"),
    ("Psionatrix (Telepathy)", "Psionatrix of Telepathy"),
    ("Psionic Restraint (Average)", "Psionic Restraint, Average"),
    ("Psionic Restraint (Damping)", "Psionic Restraint, Damping"),
    ("Psionic Restraint (Greater)", "Psionic Restraint, Greater"),
    ("Psionic Restraint (Lesser)", "Psionic Restraint, Lesser"),
    ("Psychoactive Skin (Chameleon)", "Skin of the Chameleon"),
    ("Psychoactive Skin (Claw)", "Skin of the Claw"),
    ("Psychoactive Skin (Defender)", "Skin of the Defender"),
    ("Psychoactive Skin (Fiery Response)", "Skin of Fiery Response"),
    ("Psychoactive Skin (Hero)", "Skin of the Hero"),
    ("Psychoactive Skin (Iron)", "Skin of Iron"),
    ("Psychoactive Skin (Nimbleness)", "Skin of Nimbleness"),
    ("Psychoactive Skin (Proteus)", "Skin of Proteus"),
    ("Psychoactive Skin (Psion)", "Skin of the Psion"),
    ("Psychoactive Skin (Spider)", "Skin of the Spider"),
    ("Psychoactive Skin (Troll)", "Skin of the Troll"),
    ("Resonant Power ~ Casting Focus", "Casting Focus (Conjuration)"),
    ("Resonant Power ~ Distortion", "Distortion (Illusion)"),
    ("Resonant Power ~ Glorious Presence", "Glorious Presence (Enchantment)"),
    ("Resonant Power ~ Intense Focus", "Intense Focus (Evocation)"),
    ("Resonant Power ~ Necromantic Focus", "Necromantic Focus (Necromancy)"),
    ("Resonant Power ~ Physical Enhancement", "Physical Enhancement (Transmutation)"),
    ("Resonant Power ~ Third Eye", "Third Eye (Divination)"),
    ("Resonant Power ~ Warding Talisman", "Warding Talisman (Abjuration)"),
    ("Rod (Bouncing/Greater)", "Metamagic Rod, Bouncing, Greater"),
    ("Rod (Bouncing/Lesser)", "Metamagic Rod, Bouncing, Lesser"),
    ("Rod (Bouncing/Normal)", "Metamagic Rod, Bouncing"),
    ("Rod (Dazing/Greater)", "Metamagic Rod, Dazing, Greater"),
    ("Rod (Dazing/Lesser)", "Metamagic Rod, Dazing, Lesser"),
    ("Rod (Dazing/Normal)", "Metamagic Rod, Dazing"),
    ("Rod (Disruptive/Greater)", "Metamagic Rod, Disruptive, Greater"),
    ("Rod (Disruptive/Lesser)", "Metamagic Rod, Disruptive, Lesser"),
    ("Rod (Disruptive/Normal)", "Metamagic Rod, Disruptive"),
    ("Rod (Ectoplasmic/Greater)", "Metamagic Rod, Ectoplasmic, Greater"),
    ("Rod (Ectoplasmic/Lesser)", "Metamagic Rod, Ectoplasmic, Lesser"),
    ("Rod (Ectoplasmic/Normal)", "Metamagic Rod, Ectoplasmic"),
    ("Rod (Elemental Acid/Greater)", "Metamagic Rod, Elemental (Acid), Greater"),
    ("Rod (Elemental Acid/Lesser)", "Metamagic Rod, Elemental (Acid), Lesser"),
    ("Rod (Elemental Acid/Normal)", "Metamagic Rod, Elemental (Acid)"),
    ("Rod (Elemental Cold/Greater)", "Metamagic Rod, Elemental (Cold), Greater"),
    ("Rod (Elemental Cold/Lesser)", "Metamagic Rod, Elemental (Cold), Lesser"),
    ("Rod (Elemental Cold/Normal)", "Metamagic Rod, Elemental (Cold)"),
    ("Rod (Elemental Electricity/Greater)", "Metamagic Rod, Elemental (Electricity), Greater"),
    ("Rod (Elemental Electricity/Lesser)", "Metamagic Rod, Elemental (Electricity), Lesser"),
    ("Rod (Elemental Electricity/Normal)", "Metamagic Rod, Elemental (Electricity)"),
    ("Rod (Elemental Fire/Greater)", "Metamagic Rod, Elemental (Fire), Greater"),
    ("Rod (Elemental Fire/Lesser)", "Metamagic Rod, Elemental (Fire), Lesser"),
    ("Rod (Elemental Fire/Normal)", "Metamagic Rod, Elemental (Fire)"),
    ("Rod (Focused/Greater)", "Metamagic Rod, Focused, Greater"),
    ("Rod (Focused/Lesser)", "Metamagic Rod, Focused, Lesser"),
    ("Rod (Focused/Normal)", "Metamagic Rod, Focused"),
    ("Rod (Intensified/Greater)", "Metamagic Rod, Intensified, Greater"),
    ("Rod (Intensified/Lesser)", "Metamagic Rod, Intensified, Lesser"),
    ("Rod (Intensified/Normal)", "Metamagic Rod, Intensified"),
    ("Rod (Lingering/Greater)", "Metamagic Rod, Lingering, Greater"),
    ("Rod (Lingering/Lesser)", "Metamagic Rod, Lingering, Lesser"),
    ("Rod (Lingering/Normal)", "Metamagic Rod, Lingering"),
    ("Rod (Merciful/Greater)", "Metamagic Rod, Merciful, Greater"),
    ("Rod (Merciful/Lesser)", "Metamagic Rod, Merciful, Lesser"),
    ("Rod (Merciful/Normal)", "Metamagic Rod, Merciful"),
    ("Rod (Persistent/Greater)", "Metamagic Rod, Persistent, Greater"),
    ("Rod (Persistent/Lesser)", "Metamagic Rod, Persistent, Lesser"),
    ("Rod (Persistent/Normal)", "Metamagic Rod, Persistent"),
    ("Rod (Reach/Greater)", "Metamagic Rod, Reach, Greater"),
    ("Rod (Reach/Lesser)", "Metamagic Rod, Reach, Lesser"),
    ("Rod (Reach/Normal)", "Metamagic Rod, Reach"),
    ("Rod (Selective/Greater)", "Metamagic Rod, Selective, Greater"),
    ("Rod (Selective/Lesser)", "Metamagic Rod, Selective, Lesser"),
    ("Rod (Selective/Normal)", "Metamagic Rod, Selective"),
    ("Rod (Sickening/Greater)", "Metamagic Rod, Sickening, Greater"),
    ("Rod (Sickening/Lesser)", "Metamagic Rod, Sickening, Lesser"),
    ("Rod (Sickening/Normal)", "Metamagic Rod, Sickening"),
    ("Rod (Thundering/Greater)", "Metamagic Rod, Thundering, Greater"),
    ("Rod (Thundering/Lesser)", "Metamagic Rod, Thundering, Lesser"),
    ("Rod (Thundering/Normal)", "Metamagic Rod, Thundering"),
    ("SS ~ Diplomacy", "Diplomacy (+1 bonus)"),
    ("SS ~ DiplomacyCS", "Diplomacy (class skill)"),
    ("SS ~ Heal", "Heal (+1 bonus)"),
    ("SS ~ HealCS", "Heal (class skill)"),
    ("SS ~ Intimidate", "Intimidate (+1 bonus)"),
    ("SS ~ IntimidateCS", "Intimidate (class skill)"),
    ("SS ~ KnowArcana", "Knowledge (Arcana) (+1 bonus)"),
    ("SS ~ KnowArcanaCS", "Knowledge (Arcana) (class skill)"),
    ("SS ~ KnowPlanes", "Knowledge (Planes) (+1 bonus)"),
    ("SS ~ KnowPlanesCS", "Knowledge (Planes) (class skill)"),
    ("SS ~ Linguistics", "Linguistics (+1 bonus)"),
    ("SS ~ LinguisticsCS", "Linguistics (class skill)"),
    ("SS ~ Spellcraft", "Spellcraft (+1 bonus)"),
    ("SS ~ SpellcraftCS", "Spellcraft (class skill)"),
    ("SS ~ UMD", "Use Magic Device (+1 bonus)"),
    ("SS ~ UMDCS", "Use Magic Device (class skill)"),
    ("Setting Stone (Invigoration)", "Setting Stone of Invigoration"),
    ("Setting Stone (Kenosis)", "Setting Stone of Kenosis"),
    ("Setting Stone (Power Echo (3rd))", "Setting Stone of Power Echo (3rd)"),
    ("Setting Stone (Power Echo (6th))", "Setting Stone of Power Echo (6th)"),
    ("Setting Stone (Power Echo (9th))", "Setting Stone of Power Echo (9th)"),
    ("Setting Stone (Reconstruction)", "Setting Stone of Reconstruction"),
    ("Skill Focus Knowledge Arcana", "Skill Focus (Knowledge (Arcana))"),
    ("Skill Unlock ~ Phrenology", "Phrenology (Knowledge (Arcana))"),
    ("Sorcerer Bloodline Feat ~ Skill Focus (Knowledge (Arcana))", "Skill Focus (Knowledge (Arcana))"),
    ("Sorcerer Bloodline Feat ~ Skill Focus (Knowledge (Dungeoneering))", "Skill Focus (Knowledge (Dungeoneering))"),
    ("Sorcerer Bloodline Feat ~ Skill Focus (Knowledge (Engineering))", "Skill Focus (Knowledge (Engineering))"),
    ("Sorcerer Bloodline Feat ~ Skill Focus (Knowledge (History))", "Skill Focus (Knowledge (History))"),
    ("Sorcerer Bloodline Feat ~ Skill Focus (Knowledge (Nature))", "Skill Focus (Knowledge (Nature))"),
    ("Sorcerer Bloodline Feat ~ Skill Focus (Knowledge (Planes))", "Skill Focus (Knowledge (Planes))"),
    ("Sorcerer Bloodline Feat ~ Skill Focus (Knowledge (Religion))", "Skill Focus (Knowledge (Religion))"),
    ("[redacted PI]", "Lore (Deity)"),
];

/// The name a screen shows for the record whose variant is `key` and whose own name is `name`.
pub fn display_name(key: &str, name: &str) -> String {
    APPROVED.iter().find(|(k, _)| *k == key).map_or_else(|| name.to_owned(), |(_, n)| (*n).to_owned())
}

/// [`display_name`] for a sheet rule, which carries its variant only as the slug of its id
/// (`slug(data.key)`, the converter's own file name).
pub fn display_name_of_slug(rule_slug: &str, label: &str) -> String {
    APPROVED.iter().find(|(k, _)| slug(k) == rule_slug).map_or_else(|| label.to_owned(), |(_, n)| (*n).to_owned())
}

/// Whether a name still holds an unfilled source template: a `[`, a `]`, or the word `NAME` (§22, 20-b).
pub fn holds_placeholder(name: &str) -> bool {
    name.contains(['[', ']']) || name.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "NAME")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules_core::corpus_loader::load_sheet_rules;
    use crate::rules_core::sheet_rule::{display_label, split_rule_id};
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    const PROPOSAL: &str = "docs/release/SD-43-market-inventory-and-abilities/artifacts/epic_4/proposed-names.md";

    fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                json_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "json") {
                out.push(path);
            }
        }
    }

    /// Every `{key, name}` object anywhere in a rules-table file (the Market's rows).
    fn keyed_names(v: &serde_json::Value, out: &mut Vec<(String, String)>) {
        match v {
            serde_json::Value::Object(map) => {
                if let Some(name) = map.get("name").and_then(|n| n.as_str()) {
                    let key = map.get("key").and_then(|k| k.as_str()).unwrap_or("");
                    out.push((key.to_owned(), name.to_owned()));
                }
                map.values().for_each(|v| keyed_names(v, out));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| keyed_names(v, out)),
            _ => {}
        }
    }

    #[test]
    fn holds_placeholder_reads_brackets_and_the_word_name() {
        assert!(holds_placeholder("[NAME] Giant-hide"));
        assert!(holds_placeholder("Diplomacy [+1]"));
        assert!(holds_placeholder("Rod of NAME"));
        assert!(!holds_placeholder("Named Bullet"));
        assert!(!holds_placeholder("Hill Giant-hide"));
    }

    /// 20-b: one test over every item kind. A display name holding `[`, `]` or `NAME` fails it
    /// unless `proposed-names.md` proposes a name for that record. Three surfaces: every corpus
    /// record's `data.name` (the 201 of 51,474 E0.3 counted), every sheet rule's
    /// [`display_label`], and every rules-table `{key, name}` row (the Market's source).
    #[test]
    #[ignore = "slow"]
    fn no_display_name_of_any_kind_holds_a_placeholder_the_proposal_does_not_cover() {
        let root = crate::support::paths::repo_root();
        let proposal = std::fs::read_to_string(root.join(PROPOSAL)).unwrap_or_default();
        let proposed: BTreeSet<&str> = proposal
            .lines()
            .filter_map(|l| l.strip_prefix("| `data/corpus/"))
            .filter_map(|l| l.split('`').next())
            .collect();

        let mut files = Vec::new();
        json_files(&root.join("data/corpus"), &mut files);
        let (mut scanned, mut offenders) = (0usize, Vec::new());
        let (mut covered_keys, mut covered_slugs) = (BTreeSet::new(), BTreeSet::new());
        for path in &files {
            let rel = path.strip_prefix(root.join("data/corpus")).unwrap().to_string_lossy().replace('\\', "/");
            let parts: Vec<&str> = rel.split('/').collect();
            if parts.len() < 3 || parts.contains(&"_settled") || parts.contains(&"_parity") {
                continue;
            }
            scanned += 1;
            let record: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            let Some(name) = record["data"]["name"].as_str() else { continue };
            let key = record["data"]["key"].as_str().unwrap_or("");
            if proposed.contains(rel.as_str()) {
                covered_keys.insert(key.to_owned());
                let stem = path.file_stem().unwrap().to_string_lossy().to_string();
                covered_slugs.insert((parts[0].to_owned(), parts[1].to_owned(), slug(key)));
                covered_slugs.insert((parts[0].to_owned(), parts[1].to_owned(), stem));
            } else if holds_placeholder(&display_name(key, name)) {
                offenders.push(format!("corpus {rel}: {name:?}"));
            }
        }
        assert!(scanned > 50_000, "the corpus walk must reach every kind (scanned {scanned})");

        let load = load_sheet_rules(&root.join("data/sheet_rules"));
        for rule in load.package.rules.values() {
            let (book, kind, rule_slug) = split_rule_id(&rule.id);
            let shown = display_label(rule);
            if holds_placeholder(&shown) && !covered_slugs.contains(&(book.to_owned(), kind.to_owned(), rule_slug.to_owned())) {
                offenders.push(format!("sheet rule {}: {shown:?}", rule.id));
            }
        }

        let mut tables = Vec::new();
        json_files(&root.join("data/rules_tables"), &mut tables);
        for path in &tables {
            let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            let mut rows = Vec::new();
            keyed_names(&value, &mut rows);
            for (key, name) in rows {
                if holds_placeholder(&display_name(&key, &name)) && !covered_keys.contains(&key) {
                    offenders.push(format!("rules table {} {key:?}: {name:?}", path.strip_prefix(&root).unwrap().display()));
                }
            }
        }

        assert!(
            offenders.is_empty(),
            "{} display names hold an unfilled template no proposed name covers (first 5): {:#?}",
            offenders.len(),
            &offenders[..offenders.len().min(5)]
        );
    }

    /// E4.2: every row of the approved list ships. For each corpus record the proposal names, the
    /// record's own variant and name resolve to exactly the proposed name, and that name holds no
    /// unfilled template; the slug path (sheet rules) agrees.
    #[test]
    fn every_approved_name_ships_for_its_record() {
        let root = crate::support::paths::repo_root();
        let proposal = std::fs::read_to_string(root.join(PROPOSAL)).unwrap();
        let mut rows = 0usize;
        for line in proposal.lines().filter(|l| l.starts_with("| `data/corpus/")) {
            let cells: Vec<&str> = line.split(" | ").map(str::trim).collect();
            let rel = cells[0].trim_start_matches("| `").trim_end_matches('`');
            let want = cells[4].trim_start_matches("**").trim_end_matches("**");
            let record: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join(rel)).unwrap()).unwrap();
            let (key, name) = (record["data"]["key"].as_str().unwrap(), record["data"]["name"].as_str().unwrap());
            assert_eq!(display_name(key, name), want, "{rel}");
            assert_eq!(display_name_of_slug(&slug(key), name), want, "{rel} by slug");
            assert!(!holds_placeholder(want), "{rel}: {want:?}");
            rows += 1;
        }
        assert_eq!(rows, 201, "the approved list has 201 rows");
        assert_eq!(display_name("Giant Hide (Hill)", "[NAME] Giant-hide"), "Hill Giant-hide");
    }
}
