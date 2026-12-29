//! The Abilities tab's chosen picks (SD-43 E3.11, `decisions.md §20`): after the Feats block, each
//! sub-tab's picks under the sub-tab's heading, in the tab's order, and the favored class bonus
//! under its own. Each pick prints by the name its sub-tab's Selected list shows and the rule text
//! the engine carries for it; no number (the bonuses' totals are already on the sheet).

use std::path::Path;

use super::SheetSources;
use crate::print::model::{SheetBlock, SheetRow};

/// One heading's picks: each its name and the engine's rule text, when it carries one.
pub struct ChosenAbilities {
    pub heading: &'static str,
    pub picks: Vec<(String, Option<String>)>,
}

/// The sub-tabs after Feats in the tab's order (`AbilitiesTab.tsx` `ABILITY_SUB_TABS`), each its
/// command id and heading; the Favored Class Bonus is a section of Class Features there, so it
/// follows Class Features here.
const SUBTABS: [(&str, &str); 7] = [
    ("racial_abilities", "Racial Abilities"),
    ("traits", "Traits"),
    ("archetype", "Archetype"),
    ("background", "Background"),
    ("class_features", "Class Features"),
    ("favored_class", "Favored Class Bonus"),
    ("misc", "Misc"),
];

/// Each sub-tab's held picks as the sub-tab lists them (`list_ability_options_at_root`).
pub(crate) fn chosen_abilities_at_root(root: &Path) -> Result<Vec<ChosenAbilities>, String> {
    SUBTABS
        .iter()
        .map(|&(subtab, heading)| {
            let listed = crate::abilities::list_ability_options_at_root(root, subtab)?;
            Ok(ChosenAbilities { heading, picks: held_picks(&listed) })
        })
        .collect()
}

/// Each held pick once, at its first place, by the words the engine serves for it (`held_labels`, the words its
/// Selected row reads: `+1 Skill Rank (Diplomacy)`) and its option's rule text; a repeatable pick held more than once
/// carries its count the way the sub-tab's Selected row does (`Minor Magic x2`).
fn held_picks(listed: &crate::abilities::AbilityOptionsDto) -> Vec<(String, Option<String>)> {
    let mut held: Vec<(&String, usize)> = Vec::new();
    for id in &listed.selected {
        match held.iter_mut().find(|(seen, _)| *seen == id) {
            Some((_, copies)) => *copies += 1,
            None => held.push((id, 1)),
        }
    }
    held.into_iter()
        .map(|(id, copies)| {
            let name = listed.held_labels.get(id).cloned().unwrap_or_else(|| format!("{id} (no longer in the loaded rules)"));
            // A pick naming a target (`<option id>|<target>`) or a level (`<option id>@<level>`) carries its option's text.
            let base = codex::rules_core::ability_budget::split_target(id).0;
            let base = codex::rules_core::ability_budget::favored_pick_of(base).map_or_else(|| base.to_owned(), |(record, _)| format!("{}:{record}", codex::rules_core::ability_budget::FAVORED_BONUS_POOL));
            let text = listed.options.iter().find(|option| &option.id == id || option.id == base).and_then(|option| option.description.clone());
            (if copies > 1 { format!("{name} x{copies}") } else { name }, text)
        })
        .collect()
}

/// The engine's pool rows (`ability_budget_now`, with the Custom tab's `ability_pool:` grants):
/// `abilities.budget.<sub-tab>.<pool>.{granted,spent,remaining}`.
const BUDGET_PREFIX: &str = "abilities.budget.";

/// Each pooled sub-tab's pick count as one line, the Feats block's way: `<pool> <spent> of <granted>`
/// per pool, in the engine's order, with every row behind it. It prints on the math sheet only (E2.7:
/// a Custom tab `ability_pool:` grant's note prints on the row of the count it raised); the Abilities
/// page stays rule text (SD-43 `decisions.md §20`).
pub fn pick_counts(sources: &SheetSources) -> SheetBlock {
    let rows = SUBTABS
        .iter()
        .filter_map(|&(subtab, heading)| {
            let prefix = format!("{BUDGET_PREFIX}{subtab}.");
            let budget: Vec<_> = sources.loaded.explanations.iter().filter(|row| row.id.starts_with(&prefix)).collect();
            let mut pools: Vec<&str> = Vec::new();
            for row in &budget {
                let pool = row.id[prefix.len()..].rsplit_once('.').map_or(&row.id[prefix.len()..], |(pool, _)| pool);
                if !pools.contains(&pool) {
                    pools.push(pool);
                }
            }
            let field = |pool: &str, field: &str| budget.iter().find(|row| row.id == format!("{prefix}{pool}.{field}")).map_or_else(|| "?".to_owned(), |row| row.value.to_string());
            let line = pools.iter().map(|pool| format!("{} {} of {}", pool.replace('_', " "), field(pool, "spent"), field(pool, "granted"))).collect::<Vec<_>>().join(" · ");
            (!pools.is_empty()).then(|| SheetRow::new(format!("{heading} picks"), [line]).of_kind("budget").derived(budget.iter().map(|row| super::derivation(row)).collect()))
        })
        .collect();
    SheetBlock::new("Chosen Abilities", rows)
}

pub fn chosen_abilities(sources: &SheetSources) -> SheetBlock {
    let mut rows: Vec<SheetRow> = Vec::new();
    for chosen in sources.chosen_abilities.iter().filter(|chosen| !chosen.picks.is_empty()) {
        rows.push(SheetRow::new(chosen.heading, Vec::<String>::new()).of_kind("heading"));
        rows.extend(chosen.picks.iter().map(|(name, text)| SheetRow::new(name.clone(), Vec::<String>::new()).with_notes(text.iter().cloned())));
    }
    if rows.is_empty() {
        rows.push(SheetRow::new("No ability is chosen on the Abilities tab.", Vec::<String>::new()));
    }
    SheetBlock::new("Chosen Abilities", rows)
}

#[cfg(test)]
mod tests {
    use super::held_picks;
    use crate::abilities::{held_labels, AbilityOptionDto, AbilityOptionsDto};

    fn option(id: &str, label: &str, text: &str) -> AbilityOptionDto {
        AbilityOptionDto {
            id: id.to_owned(),
            label: label.to_owned(),
            pool: "rogue_talent".to_owned(),
            category: None,
            qualified: true,
            unmet: Vec::new(),
            description: Some(text.to_owned()),
            replaces: None,
            parameter: None,
            repeatable: false,
        }
    }

    /// A repeatable pick held twice prints once with its count (`Minor Magic x2`), at its first place in the held
    /// order; a pick held once prints its name alone; an id the engine does not list prints as itself.
    #[test]
    fn print_chosen_abilities_a_pick_held_twice_prints_once_with_x2() {
        let listed = AbilityOptionsDto {
            budget: Vec::new(),
            options: vec![option("rogue_talent:minor_magic", "Minor Magic", "A cantrip."), option("rogue_talent:fast_stealth", "Fast Stealth", "Full speed.")],
            selected: vec!["rogue_talent:minor_magic".to_owned(), "rogue_talent:fast_stealth".to_owned(), "rogue_talent:minor_magic".to_owned(), "gone".to_owned()],
            held_labels: Default::default(),
        };
        let listed = AbilityOptionsDto { held_labels: held_labels(None, &listed.options, &listed.selected), ..listed };
        assert_eq!(
            held_picks(&listed),
            [
                ("Minor Magic x2".to_owned(), Some("A cantrip.".to_owned())),
                ("Fast Stealth".to_owned(), Some("Full speed.".to_owned())),
                ("gone (no longer in the loaded rules)".to_owned(), None),
            ]
        );
    }

    /// A held GM award that names a skill prints by the award's name and the skill's name, with the award's text under
    /// it, never the saved id (`gm_awards:<record>|skill:diplomacy`).
    #[test]
    fn print_chosen_abilities_a_skill_award_prints_its_name_and_its_skill() {
        let package = crate::character_hub::sheet_rule_package_for(codex::rules_core::game_system::GameSystem::Pathfinder1e).as_ref().expect("package");
        let award = AbilityOptionDto { pool: "gm_awards".to_owned(), ..option("gm_awards:core_rulebook:ability:1_skill_rank__40f367562f28f03e", "+1 Skill Rank", "One more rank.") };
        let selected = vec![format!("{}|skill:diplomacy", award.id)];
        let options = vec![award];
        let listed = AbilityOptionsDto { budget: Vec::new(), held_labels: held_labels(Some(package), &options, &selected), options, selected };
        assert_eq!(held_picks(&listed), [("+1 Skill Rank (Diplomacy)".to_owned(), Some("One more rank.".to_owned()))]);
    }
}
