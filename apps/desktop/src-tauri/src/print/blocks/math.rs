//! Show the math (operator ruling R4, `decisions.md §19`): for every computed number the sheet
//! printed, the engine's own rows behind it, verbatim; `(no derivation recorded)` where the
//! engine recorded none. It prints the existing explanations, never a new derivation. A Custom tab
//! grant prints as a step of the number it changed (E2.7): its amount and its note.

use super::SheetSources;
use crate::print::model::{SheetBlock, SheetRow};

pub const NO_DERIVATION: &str = "(no derivation recorded)";

/// One entry per printed number in `printed`, in print order, under its block's name.
pub fn math(printed: &[SheetBlock]) -> SheetBlock {
    let mut rows: Vec<SheetRow> = Vec::new();
    for block in printed {
        // A block printed with no heading (the AC boxes, SD-40 E2.18) goes by its first row's label.
        let name = if block.heading.is_empty() { block.rows.first().map_or("", |row| row.label.as_str()) } else { block.heading.as_str() };
        for row in &block.rows {
            let Some(derivation) = &row.derivation else { continue };
            let value = row.values.iter().filter(|value| !value.is_empty()).cloned().collect::<Vec<_>>().join(" ");
            let notes: Vec<String> = if derivation.is_empty() {
                vec![NO_DERIVATION.to_owned()]
            } else {
                derivation.iter().map(|step| format!("{}: {}", step.source, step.detail)).collect()
            };
            rows.push(SheetRow::new(format!("{} · {}", name, row.label), [value]).with_notes(notes));
        }
    }
    if rows.is_empty() {
        rows.push(SheetRow::new("The sheet prints no computed number.", Vec::<String>::new()));
    }
    SheetBlock::new("Show the Math", rows).on_new_page()
}

/// The Pathfinder Math section's breakdown tables (SD-40 E3.5, `decisions.md §23.1` item 4, §24.3.7):
/// every cell page 1 dropped at E2.9–E2.11, Initiative, Saving Throws, Skills and Weapons, each built
/// from what its page-1 block is built from, so they print whether or not page 1 does.
pub fn breakdowns(sources: &SheetSources) -> Vec<SheetBlock> {
    vec![
        super::core::initiative_breakdown(sources).with_id("initiativeMath"),
        super::core::saves_breakdown(sources).with_id("savesMath"),
        super::skills::skills_breakdown(sources).with_id("skillsMath"),
        super::gear::weapons_breakdown(sources).with_id("weaponsMath"),
    ]
}

#[cfg(test)]
mod tests {
    use super::math;
    use crate::print::model::{Derivation, SheetBlock, SheetRow};

    /// A printed number the engine recorded no rows for says so, in the sheet's own words.
    #[test]
    fn print_math_an_empty_derivation_prints_the_no_derivation_note() {
        let printed = [SheetBlock::new("Speed", vec![SheetRow::new("Land", ["30 ft.".to_owned()]).derived(Vec::new())])];
        let block = math(&printed);
        assert_eq!(block.rows.len(), 1);
        assert_eq!(block.rows[0].values, ["30 ft."]);
        assert_eq!(block.rows[0].notes, ["(no derivation recorded)"]);
    }

    /// A block printed with no heading goes by its first row's label, also for its later rows.
    #[test]
    fn print_math_a_block_with_no_heading_goes_by_its_first_rows_label() {
        let step = || vec![Derivation { source: "combat.ac = 15".to_owned(), detail: "10 + 5".to_owned() }];
        let printed = [SheetBlock::new("", vec![SheetRow::new("AC", ["15".to_owned()]).derived(step()), SheetRow::new("Touch", ["12".to_owned()]).derived(step())])];
        let labels: Vec<String> = math(&printed).rows.into_iter().map(|row| row.label).collect();
        assert_eq!(labels, ["AC · AC", "AC · Touch"]);
    }
}
