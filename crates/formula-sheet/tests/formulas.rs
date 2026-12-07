//! The formula engine computes every example of docs/packs/formulas.md: each Accepted row to the
//! value stated below (from the invented character of `read`), each Rejected row refused, a die
//! returned as print text, and an effect's `when` with no comparison refused.

use std::collections::BTreeMap;
use std::path::Path;

use formula_sheet::{ComputeError, Computed, Num, parse, parse_condition};

/// The rows of one example table of formulas.md, by its `## ` heading.
fn doc_examples(heading: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/packs/formulas.md");
    let text = std::fs::read_to_string(path).unwrap();
    let mut rows = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            inside = line == format!("## {heading}");
        } else if inside && let Some(rest) = line.strip_prefix("| `") {
            rows.push(rest.split_once("` |").unwrap().0.to_string());
        }
    }
    rows
}

/// An invented character: every name the Accepted table reads.
fn read(name: &str) -> Option<Num> {
    let v = match name {
        "GRT" | "grit_score" => 4,
        "WIT" => 5,
        "Stamina" => 6,
        "Oil.current" => 2,
        "Oil.max" => 6,
        "Pack_Frame.light" => 3,
        "Calling.reach" => 2,
        "lantern_level" => 1,
        _ => return None,
    };
    Some(Num::from(v))
}

/// The value each Accepted row computes to: a number, `true`/`false` for a condition, or the
/// print text of a die.
const STATED: &[(&str, &str)] = &[
    ("4", "4"),
    ("2.5", "2.5"),
    ("GRT", "4"),
    ("Stamina", "6"),
    ("GRT + WIT * 2", "14"),
    ("(GRT + WIT) / 2", "4.5"),
    ("ceil((GRT + WIT) / 2)", "5"),
    ("floor(GRT / 3)", "1"),
    ("round(WIT / 2)", "3"),
    ("min(GRT, WIT)", "4"),
    ("max(1, GRT - 2)", "2"),
    ("max(GRT, WIT, 2)", "5"),
    ("-GRT + 4", "0"),
    ("Oil.current", "2"),
    ("Oil.max - Oil.current", "4"),
    ("8 - Pack_Frame.light", "5"),
    ("Calling.reach + 1", "3"),
    ("grit_score + lantern_level", "5"),
    ("Oil.current < 3", "true"),
    ("GRT >= WIT + 1", "false"),
    ("d20 + WIT", "d20 + 5"),
    ("GRT + 2d6 - 1", "2d6 + 3"),
];

fn compute(text: &str) -> String {
    if let Ok(condition) = parse_condition(text) {
        return condition.holds(&read).unwrap().to_string();
    }
    match parse(text).unwrap().compute(&read).unwrap() {
        Computed::Number(n) => {
            assert_eq!(
                n,
                text_num(&n.to_string()),
                "{text}: the number prints as it is"
            );
            n.to_string()
        }
        Computed::Print(t) => t,
    }
}

fn text_num(s: &str) -> Num {
    s.parse().unwrap()
}

#[test]
fn formula_every_accepted_example_computes_to_its_stated_value() {
    let rows = doc_examples("Accepted examples");
    let stated: BTreeMap<_, _> = STATED.iter().copied().collect();
    let written: Vec<_> = rows.iter().map(String::as_str).collect();
    let mut table: Vec<_> = stated.keys().copied().collect();
    table.sort();
    let mut doc = written.clone();
    doc.sort();
    assert_eq!(
        doc, table,
        "every Accepted row of formulas.md states its value here"
    );
    for text in written {
        assert_eq!(compute(text), stated[text], "{text}");
    }
}

#[test]
fn formula_every_rejected_example_is_refused() {
    let rows = doc_examples("Rejected examples");
    assert!(rows.len() >= 10, "{rows:?}");
    for text in &rows {
        assert!(parse(text).is_err(), "parse took a rejected row: {text}");
        assert!(
            parse_condition(text).is_err(),
            "parse_condition took a rejected row: {text}"
        );
    }
}

#[test]
fn formula_a_die_returns_print_text_with_the_rest_computed() {
    let grit3 = |n: &str| (n == "GRT").then(|| Num::from(3));
    // formulas.md "Dice": `d20 + GRT` with Grit 3 prints `d20 + 3`.
    let print = |t: &str| parse(t).unwrap().compute(&grit3).unwrap();
    assert_eq!(print("d20 + GRT"), Computed::Print("d20 + 3".into()));
    assert_eq!(print("GRT - 3 + d6"), Computed::Print("d6".into()));
    assert_eq!(print("1 - d4 - GRT"), Computed::Print("-d4 - 2".into()));
    assert_eq!(
        print("d8 + d6 - GRT / 2"),
        Computed::Print("d8 + d6 - 1.5".into())
    );
}

#[test]
fn formula_when_without_comparison_is_refused() {
    // As the checker refuses it since 307e94f939: a `when` is a formula with one comparison.
    assert!(parse_condition("Oil.current").is_err());
    assert!(parse_condition("GRT + 1").is_err());
    assert!(parse_condition("Oil.current < 3").is_ok());
}

#[test]
fn formula_comparison_outside_a_condition_and_a_die_in_a_condition_are_refused() {
    assert!(parse("Oil.current < 3").is_err());
    // A die cannot be decided: the engine never rolls (decisions.md D-15).
    assert!(parse_condition("d20 >= GRT").is_err());
}

#[test]
fn formula_round_takes_a_half_up_and_division_is_exact() {
    let none = |_: &str| None;
    let num = |t: &str| match parse(t).unwrap().compute(&none).unwrap() {
        Computed::Number(n) => n,
        other => panic!("{other:?}"),
    };
    assert_eq!(num("round(-5 / 2)"), Num::from(-2));
    assert_eq!(num("round(7 / 2)"), Num::from(4));
    assert_eq!(num("floor(-7 / 2)"), Num::from(-4));
    assert_eq!(num("ceil(-7 / 2)"), Num::from(-3));
    assert_eq!(num("1 / 3 * 3"), Num::from(1));
    assert_eq!(num("0.1 + 0.2"), text_num("0.3"));
}

#[test]
fn formula_unknown_name_and_division_by_zero_are_errors_not_panics() {
    let none = |_: &str| None;
    assert_eq!(
        parse("Oil.max + 1").unwrap().compute(&none),
        Err(ComputeError::UnknownName("Oil.max".into()))
    );
    assert_eq!(
        parse("4 / (2 - 2)").unwrap().compute(&none),
        Err(ComputeError::DivideByZero)
    );
}
