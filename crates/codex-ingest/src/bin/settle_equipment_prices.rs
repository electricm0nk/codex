//! Settles equipment prices into the converted corpus and the Market's tables (SD-41 E1.9,
//! `docs/stc/stc-41-gear-and-equipment-sets/decisions.md §26`).
//!
//! The operator: "fix the converter so prices derive as PCGen's data defines them; prices still
//! missing come from d20pfsrd.com into ONE checked-in list with the page URL per item". So, for
//! every converted equipment record (not an eqmod) whose `cost_gp` is missing, zero or negative:
//!
//! 1. **The converter price.** Its cited LST row (`source.path` + `source.line` in the pinned
//!    oracle) and, for a `.COPY=` row, the base row it copies, priced by
//!    [`ir_converter::equipment_price_gp`] (base `COST` + every eqmod's cost). Eqmods resolve to
//!    the converted eqmod records (same book first); `%SPELLCOST` to a converted spell's `COST`.
//! 2. **The cited list.** A key still unpriced takes its row in
//!    `data/price_overrides/d20pfsrd-prices.json` (`[{ key, price_gp, url, fetched_at }]`).
//!
//! It writes the price to the record's `data.cost_gp` (the one field, edited in place: the file's
//! key order, license and PI stamps stay byte for byte) and to the Market's `data/rules_tables`
//! rows of that book and key whose price is missing, zero or negative (template rows, no price and a
//! twin keyed `<key> (Base)`, stay as they are: the Market hides them; eqmod rows stay too). A positive price is
//! never replaced. `gen_settled_corpus` then carries the price into `_settled/equipment.json`
//! (`corpus_equipment_json` reads the settled `cost_gp` over a non-positive `COST` literal).
//!
//! A settled weight (below) reaches the same tables' `weight_lbs` (template rows too; eqmod rows stay), so the
//! catalog and the encumbrance tab read one weight.
//!
//! It also writes the Market price census's record side (`artifacts/epic_1/E1.8/corpus-price-causes.json`
//! in the SD-41 package): per key, the converter cause and eqmod cost kinds, so the desktop census
//! (`apps/desktop/src-tauri/tests/market_price_census.rs`) reads no ingest token (E1.15).
//!
//! ```text
//! cargo run --locked -p codex-ingest --bin settle_equipment_prices              # write
//! cargo run --locked -p codex-ingest --bin settle_equipment_prices -- --check   # exit 1 if a write is due
//! ```
//! Run from the repo root. The oracle is `$PCGEN_CORPUS_ROOT` (default `$HOME/workspace/repos/pcgen/data`).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use codex_ingest::pcgen_import::equipment_price_settle::{
    json_files, load_kind, parse_d20pfsrd_prices, ConverterPrice, Oracle, PriceContext, Record,
};
use serde_json::Value;

const D20PFSRD_PRICES: &str = "data/price_overrides/d20pfsrd-prices.json";

fn pcgen_corpus_root() -> PathBuf {
    match std::env::var("PCGEN_CORPUS_ROOT") {
        Ok(root) => PathBuf::from(root),
        Err(_) => PathBuf::from(std::env::var("HOME").expect("HOME must be set")).join("workspace/repos/pcgen/data"),
    }
}

#[derive(Default)]
struct Report {
    by_outcome: BTreeMap<String, usize>,
    unpriced: BTreeMap<String, usize>,
}

impl Report {
    fn count(&mut self, outcome: &str) {
        *self.by_outcome.entry(outcome.to_string()).or_default() += 1;
    }
}

/// The cited d20pfsrd list: every row must carry a positive price, a d20pfsrd URL and a fetch time.
fn d20pfsrd_prices() -> BTreeMap<String, f64> {
    let Ok(text) = std::fs::read_to_string(D20PFSRD_PRICES) else {
        panic!("{D20PFSRD_PRICES} must exist (an empty list is `[]`)")
    };
    parse_d20pfsrd_prices(&text).unwrap_or_else(|e| panic!("{D20PFSRD_PRICES}: {e}"))
}

fn positive(cost: Option<f64>) -> bool {
    cost.is_some_and(|c| c > 0.0)
}

/// Whether `new` replaces a missing, zero or negative `old`: a positive price always; zero only over
/// a negative (an eqmod-offset literal settles at 0, never below).
fn replaces(old: Option<f64>, new: f64) -> bool {
    !positive(old) && (new > 0.0 || old.is_some_and(|o| o < 0.0) && new >= 0.0) && old != Some(new)
}

fn number(value: f64) -> String {
    serde_json::to_string(&Value::from(value)).unwrap()
}

/// `text` with its single `"<field>": …` line set to `value`; the parsed result must differ from
/// `doc` in `data.<field>` alone.
fn set_record_field(text: &str, doc: &Value, field: &str, value: f64, path: &Path) -> String {
    let opener = format!("\"{field}\":");
    let hits: Vec<usize> = text.lines().enumerate().filter(|(_, l)| l.trim_start().starts_with(&opener)).map(|(i, _)| i).collect();
    assert!(hits.len() <= 1, "{}: expected at most one {field} line", path.display());
    // A record with no such line (an older ingest writes `weight`, not `weight_lbs`) gets one, after
    // its data's `"key"` line.
    let key_line = || text.lines().position(|l| l.starts_with("    \"key\":")).unwrap_or_else(|| panic!("{}: no data key line", path.display()));
    let mut out = String::with_capacity(text.len() + 32);
    for (i, line) in text.split_inclusive('\n').enumerate() {
        if hits.is_empty() {
            out.push_str(line);
            if i == key_line() {
                out.push_str(&format!("    {opener} {},\n", number(value)));
            }
        } else if i == hits[0] {
            let indent = &line[..line.len() - line.trim_start().len()];
            let comma = if line.trim_end().ends_with(',') { "," } else { "" };
            let newline = if line.ends_with('\n') { "\n" } else { "" };
            out.push_str(&format!("{indent}{opener} {}{comma}{newline}", number(value)));
        } else {
            out.push_str(line);
        }
    }
    let mut expected = doc.clone();
    expected["data"][field] = Value::from(value);
    let parsed: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{}: edit broke the JSON: {e}", path.display()));
    assert_eq!(parsed, expected, "{}: the edit moved more than data.{field}", path.display());
    out
}

/// `text` (a `codex.rules_tables/1` table) with the `field` (`cost_gp`, `weight_lbs`) of each row whose
/// index is in `values` set; the parsed result must differ from `doc` in those rows' `field` alone.
fn set_table_field(text: &str, doc: &Value, field: &str, values: &BTreeMap<usize, f64>, path: &Path) -> String {
    let mut expected = doc.clone();
    for (index, value) in values {
        expected["rows"][*index][field] = Value::from(*value);
    }
    let opener = format!("\"{field}\":");
    let mut out = String::with_capacity(text.len() + 64);
    let mut row: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        if indent == 4 && trimmed.starts_with('{') {
            row = Some(row.map_or(0, |r| r + 1));
        }
        match row.and_then(|r| values.get(&r)) {
            Some(value) if indent == 6 && trimmed.starts_with(&opener) => {
                let comma = if line.trim_end().ends_with(',') { "," } else { "" };
                let newline = if line.ends_with('\n') { "\n" } else { "" };
                out.push_str(&format!("{}{opener} {}{comma}{newline}", &line[..indent], number(*value)));
            }
            _ => out.push_str(line),
        }
    }
    let parsed: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{}: edit broke the JSON: {e}", path.display()));
    assert_eq!(parsed, expected, "{}: the edit moved more than the named rows' {field}", path.display());
    out
}

/// The corpus book a Market table belongs to.
fn table_book(rel: &Path) -> Option<String> {
    let first = rel.components().next()?.as_os_str().to_string_lossy().to_string();
    Some(match first.as_str() {
        "crb" => "core_rulebook".to_string(),
        "apg" => "advanced_players_guide".to_string(),
        "acg" => "advanced_class_guide".to_string(),
        "beastiary1" => "beastiary".to_string(),
        "equipment_gap_tables" => rel.file_stem()?.to_string_lossy().strip_suffix("_GAP_ROWS")?.to_ascii_lowercase(),
        other => other.to_string(),
    })
}

/// The Market price census's record side (SD-41 E1.8's cause classifier, moved here by E1.15 so the
/// desktop census reads no ingest token, `decisions.md §17`): per corpus equipment key, its
/// records, the converter cause its first record shows and its eqmods' cost kinds.
const PRICE_CAUSES: &str = "tests/fixtures/market/corpus-price-causes.json";

fn census_tokens<'a>(data: &'a Value, name: &str) -> Vec<&'a str> {
    data["raw_tokens"]
        .as_array()
        .map(|ts| ts.iter().filter(|t| t["key"] == name).filter_map(|t| t["value"].as_str()).collect())
        .unwrap_or_default()
}

/// The eqmod keys an `EQMOD:` token names: `.`-separated, each without its `|` arguments.
fn census_eqmod_keys(data: &Value) -> Vec<String> {
    census_tokens(data, "EQMOD")
        .iter()
        .flat_map(|v| v.split('.'))
        .map(|k| k.split('|').next().unwrap_or("").trim().to_string())
        .filter(|k| !k.is_empty())
        .collect()
}

/// The kind of cost an eqmod record states, from its `COST` token and its `ITEMCOST` bonuses, the
/// hardest first.
fn census_eqmod_cost_kind(record: Option<&Value>) -> &'static str {
    let Some(data) = record else { return "no_corpus_record" };
    let mut formulas: Vec<&str> = census_tokens(data, "COST");
    if let Some(chains) = data["raw_bonus_chains"].as_array() {
        for q in chains.iter().filter_map(|c| c["qualifiers"].as_array()) {
            if q.first().and_then(Value::as_str) == Some("ITEMCOST") {
                formulas.extend(q.get(2).and_then(Value::as_str));
            }
        }
    }
    let any = |needle: &str| formulas.iter().any(|f| f.contains(needle));
    if any("%SPELL") {
        "spell_effect_args"
    } else if any("%CHARGES") {
        "charges_arg"
    } else if any("%CHOICE") {
        "choice_arg"
    } else if any("PLUSTOTAL") {
        "enhancement_plus"
    } else if any("WT") || any("BASECOST") {
        "weight_or_basecost"
    } else if formulas.iter().all(|f| f.trim().parse::<f64>().is_ok()) {
        "numeric"
    } else {
        "other_formula"
    }
}

/// Why a record has no positive price. `no_raw_tokens` is refined by the census, which alone knows
/// the Market's served name (a composite resolved to its base serves another item's name).
fn census_cause(data: &Value) -> &'static str {
    if data["cost_gp"].as_f64().is_some_and(|c| c > 0.0) {
        return "table_disagrees_with_corpus";
    }
    if data["raw_tokens"].as_array().is_none_or(|t| t.is_empty()) {
        return "no_raw_tokens";
    }
    let cost = census_tokens(data, "COST");
    let has_eqmods = !census_eqmod_keys(data).is_empty();
    let literal = cost.first().and_then(|c| c.trim().parse::<f64>().ok());
    match (cost.first(), literal) {
        (Some(_), Some(c)) if c < 0.0 && has_eqmods => "cost_offset_by_eqmod",
        (Some(_), Some(c)) if c < 0.0 => "cost_literal_negative",
        _ if has_eqmods => "price_in_eqmods",
        (Some(_), None) => "cost_formula_unevaluated",
        (Some(_), Some(_)) => "cost_literal_zero",
        (None, _) => "no_cost_token",
    }
}

/// The census artifact over every equipment record (eqmods included), as settled by this run.
fn price_causes(equipment: &[Record]) -> String {
    let mut by_key: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    for r in equipment {
        if let Some(key) = r.data()["key"].as_str() {
            by_key.entry(key).or_default().push(r);
        }
    }
    let first = |key: &str| by_key.get(key).map(|rs| rs[0].data());
    let out: BTreeMap<&str, Value> = by_key
        .iter()
        .map(|(key, rs)| {
            let data = rs[0].data();
            let eqmods = census_eqmod_keys(data);
            let kinds: BTreeMap<&String, &str> =
                eqmods.iter().map(|k| (k, census_eqmod_cost_kind(first(k)))).collect();
            let row = serde_json::json!({
                "corpus": rs.iter().map(|r| r.path.display().to_string()).collect::<Vec<_>>(),
                "cause": census_cause(data),
                "cost_token": census_tokens(data, "COST"),
                "eqmods": eqmods,
                "eqmod_cost_kinds": kinds,
            });
            (*key, row)
        })
        .collect();
    // One key per line: the file stays diffable at ~8k keys.
    let lines: Vec<String> = out.iter().map(|(k, v)| format!("  {}: {v}", Value::from(*k))).collect();
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}

fn main() {
    let check = std::env::args().any(|a| a == "--check");
    let mut oracle = Oracle::new(pcgen_corpus_root());
    let cited = d20pfsrd_prices();

    let corpus = Path::new("data/corpus");
    let mut equipment = load_kind(corpus, "equipment").unwrap_or_else(|e| panic!("run from the repo root: {e}"));
    let prices = PriceContext::new(&equipment, &load_kind(corpus, "spell").unwrap_or_else(|e| panic!("{e}")));

    let mut report = Report::default();
    let mut writes = 0usize;
    // The settled price per (book, key), read by the table pass below.
    let mut settled: HashMap<(String, String), f64> = HashMap::new();
    for record in equipment.iter_mut().filter(|r| !r.is_eqmod()) {
        let old = record.data()["cost_gp"].as_f64();
        if positive(old) {
            continue;
        }
        let key = record.key().to_string();
        let source = &record.doc["source"];
        let new = match prices.converter_price(&mut oracle, &record.book, source["path"].as_str(), source["line"].as_u64()) {
            ConverterPrice::Priced(price) => Some(price),
            ConverterPrice::NoLstCitation => {
                report.count("no_lst_citation");
                None
            }
            ConverterPrice::CitationMiss => {
                report.count("citation_miss");
                None
            }
            // The `.COPY=` base is outside the oracle's files, so the converter cannot price the
            // row; the cited list below still can.
            ConverterPrice::CopyBaseMissing => {
                report.count("copy_base_missing");
                *report.unpriced.entry("copy_base_missing".to_string()).or_default() += 1;
                None
            }
            ConverterPrice::Unpriced(class) => {
                *report.unpriced.entry(class.to_string()).or_default() += 1;
                None
            }
        };
        let mut chosen = new.filter(|p| replaces(old, *p));
        if !chosen.is_some_and(|p| p > 0.0)
            && let Some(price) = cited.get(&key)
        {
            chosen = Some(*price);
            report.count("priced_by_d20pfsrd_list");
        }
        match chosen {
            Some(price) => {
                if new == Some(price) {
                    report.count(if price > 0.0 { "priced_by_converter" } else { "negative_settled_to_zero" });
                }
                settled.insert((record.book.clone(), key.clone()), price);
                let text = set_record_field(&record.text, &record.doc, "cost_gp", price, &record.path);
                writes += 1;
                if !check {
                    std::fs::write(&record.path, &text).unwrap_or_else(|e| panic!("{}: {e}", record.path.display()));
                }
                record.doc["data"]["cost_gp"] = Value::from(price);
                record.text = text;
            }
            None => report.count("still_unpriced"),
        }
    }
    // The weight as PCGen weighs the cited row: a held book's `.MOD` `WT` (UE's Celestial Armor
    // 20 over CRB's inherited 40) and each eqmod's `WEIGHTDIV` (a darkwood buckler 2.5, not its
    // shield's 5). Written only where it differs from what the engine reads without it.
    let mut weights = 0usize;
    for record in equipment.iter_mut().filter(|r| !r.is_eqmod()) {
        let source = &record.doc["source"];
        let (Some(rel), Some(line)) = (source["path"].as_str(), source["line"].as_u64()) else { continue };
        let data = record.data();
        let identities: Vec<&str> = [&data["key"], &data["name"]].into_iter().filter_map(Value::as_str).collect();
        let Some(weight) = prices.converter_weight(&mut oracle, rel, line, &identities) else { continue };
        let now = data["weight_lbs"].as_f64().or(weight.stated);
        let Some(settled) = weight.settled.filter(|w| now.is_none_or(|now| (now - w).abs() > f64::EPSILON)) else { continue };
        let text = set_record_field(&record.text, &record.doc, "weight_lbs", settled, &record.path);
        weights += 1;
        writes += 1;
        if !check {
            std::fs::write(&record.path, &text).unwrap_or_else(|e| panic!("{}: {e}", record.path.display()));
        }
        record.doc["data"]["weight_lbs"] = Value::from(settled);
        record.text = text;
    }
    println!("settle_equipment_prices: weights settled {weights}");
    // The settled weights reach the Market tables as the prices do (the catalog and the encumbrance tab
    // read one weight): every record's settled `weight_lbs`, by book and key.
    let settled_weights: BTreeMap<(String, String), f64> = equipment
        .iter()
        .filter(|r| !r.is_eqmod())
        .filter_map(|r| Some(((r.book.clone(), r.key().to_string()), r.data()["weight_lbs"].as_f64()?)))
        .collect();

    // Records already settled by an earlier run: the tables read their price too.
    for record in equipment.iter().filter(|r| !r.is_eqmod()) {
        if let Some(cost) = record.data()["cost_gp"].as_f64() {
            settled.entry((record.book.clone(), record.key().to_string())).or_insert(cost);
        }
    }

    let mut tables = Vec::new();
    json_files(Path::new("data/rules_tables"), &mut tables);
    let mut table_rows = 0usize;
    let mut table_weights = 0usize;
    for path in tables {
        let text = std::fs::read_to_string(&path).unwrap();
        let doc: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let Some(rows) = doc["rows"].as_array() else { continue };
        let rel = path.strip_prefix("data/rules_tables").unwrap().to_path_buf();
        let Some(book) = table_book(&rel) else { continue };
        let mut costs = BTreeMap::new();
        let mut weights = BTreeMap::new();
        for (index, row) in rows.iter().enumerate() {
            let (Some(key), Some(fields)) = (row["key"].as_str(), row.as_object()) else { continue };
            if !fields.contains_key("cost_gp") {
                continue;
            }
            let old = row["cost_gp"].as_f64();
            // A template has no price and a priced twin keyed `<key> (Base)`; its name is its own.
            let twin = format!("{key} (Base)");
            let template = old.is_none() && rows.iter().any(|other| other["key"].as_str() == Some(twin.as_str()));
            // An eqmod row is not an item (its price is Buy Custom's, `decisions.md §30` Q6), even
            // when an item shares its key (UE `Masterwork Tool`).
            let eqmod = row["category"].as_str().is_some_and(|c| c.eq_ignore_ascii_case("equipmods"));
            // A template's own record weighs what PCGen weighs too (CRB `Spiked Armor`, 5 lb); only its price stays.
            if !eqmod
                && fields.contains_key("weight_lbs")
                && let Some(weight) = settled_weights.get(&(book.clone(), key.to_string()))
                && row["weight_lbs"].as_f64() != Some(*weight)
            {
                weights.insert(index, *weight);
            }
            if template || eqmod {
                continue;
            }
            if let Some(price) = settled.get(&(book.clone(), key.to_string()))
                && replaces(old, *price)
            {
                costs.insert(index, *price);
            }
        }
        if costs.is_empty() && weights.is_empty() {
            continue;
        }
        table_rows += costs.len();
        table_weights += weights.len();
        writes += 1;
        let out = set_table_field(&text, &doc, "cost_gp", &costs, &path);
        let out = if weights.is_empty() {
            out
        } else {
            let priced: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            set_table_field(&out, &priced, "weight_lbs", &weights, &path)
        };
        if !check {
            std::fs::write(&path, out).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        }
    }

    let causes = price_causes(&equipment);
    if std::fs::read_to_string(PRICE_CAUSES).ok().as_deref() != Some(causes.as_str()) {
        writes += 1;
        if !check {
            std::fs::write(PRICE_CAUSES, causes).unwrap_or_else(|e| panic!("{PRICE_CAUSES}: {e}"));
        }
    }

    println!("settle_equipment_prices: records {:?}", report.by_outcome);
    println!("settle_equipment_prices: not evaluated by the converter {:?}", report.unpriced);
    println!("settle_equipment_prices: table rows priced {table_rows}; table rows weighed {table_weights}; files {}", writes);
    if check && writes > 0 {
        eprintln!("settle_equipment_prices --check: {writes} file(s) would change");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_price_replaces_only_a_missing_zero_or_negative_one() {
        assert!(replaces(None, 5.0));
        assert!(replaces(Some(0.0), 5.0));
        assert!(replaces(Some(-150.0), 0.0));
        assert!(!replaces(None, 0.0), "no zero claimed where nothing was stated");
        assert!(!replaces(Some(10.0), 20.0), "a positive price is never replaced");
    }

    #[test]
    fn census_cause_and_eqmod_kind_read_the_record_tokens() {
        let rec = |cost: &str, eqmod: Option<&str>| {
            let mut ts = vec![serde_json::json!({"key": "COST", "value": cost})];
            ts.extend(eqmod.map(|e| serde_json::json!({"key": "EQMOD", "value": e})));
            serde_json::json!({"cost_gp": null, "raw_tokens": ts})
        };
        assert_eq!(census_cause(&serde_json::json!({"cost_gp": 5.0})), "table_disagrees_with_corpus");
        assert_eq!(census_cause(&serde_json::json!({"cost_gp": null, "raw_tokens": []})), "no_raw_tokens");
        assert_eq!(census_cause(&rec("-150", Some("MWORKW"))), "cost_offset_by_eqmod");
        assert_eq!(census_cause(&rec("-150", None)), "cost_literal_negative");
        assert_eq!(census_cause(&rec("0", Some("A.B|1"))), "price_in_eqmods");
        assert_eq!(census_cause(&rec("WT*2", None)), "cost_formula_unevaluated");
        assert_eq!(census_cause(&rec("0", None)), "cost_literal_zero");
        assert_eq!(census_eqmod_keys(&rec("0", Some("A.B|1|2. C"))), ["A", "B", "C"]);
        let chain = |formula: &str| {
            serde_json::json!({"raw_tokens": [], "raw_bonus_chains": [{"qualifiers": ["ITEMCOST", "TYPE.X", formula]}]})
        };
        assert_eq!(census_eqmod_cost_kind(Some(&chain("%CHOICE*2"))), "choice_arg");
        assert_eq!(census_eqmod_cost_kind(Some(&chain("PLUSTOTAL*1000"))), "enhancement_plus");
        assert_eq!(census_eqmod_cost_kind(Some(&rec("150", None))), "numeric");
        assert_eq!(census_eqmod_cost_kind(None), "no_corpus_record");
    }

    #[test]
    fn the_record_edit_moves_cost_gp_alone_and_keeps_key_order() {
        let text = "{\n  \"population\": \"in_scope\",\n  \"data\": {\n    \"key\": \"X\",\n    \"cost_gp\": null,\n    \"weight_lbs\": 1.0\n  },\n  \"license\": \"OGL\"\n}\n";
        let doc: Value = serde_json::from_str(text).unwrap();
        let out = set_record_field(text, &doc, "cost_gp", 10_200.0, Path::new("x.json"));
        assert_eq!(out, text.replace("\"cost_gp\": null", "\"cost_gp\": 10200.0"));
        let out = set_record_field(text, &doc, "weight", 0.0, Path::new("x.json"));
        assert_eq!(out, text.replace("\"key\": \"X\",\n", "\"key\": \"X\",\n    \"weight\": 0.0,\n"), "a missing field is added after the key");
    }
    /// A settled weight reaches the Market table row as a settled price does: the named rows'
    /// `weight_lbs` alone moves (a missing one is written), every other row and field stays.
    #[test]
    fn the_table_edit_moves_the_named_rows_weight_alone() {
        let text = "{\n  \"rows\": [\n    {\n      \"key\": \"A\",\n      \"cost_gp\": 5.0,\n      \"weight_lbs\": null\n    },\n    {\n      \"key\": \"B\",\n      \"cost_gp\": null,\n      \"weight_lbs\": 20.0\n    }\n  ]\n}\n";
        let doc: Value = serde_json::from_str(text).unwrap();
        let out = set_table_field(text, &doc, "weight_lbs", &BTreeMap::from([(0, 20.0), (1, 10.0)]), Path::new("t.json"));
        assert_eq!(out, text.replace("\"weight_lbs\": null", "\"weight_lbs\": 20.0").replace("\"weight_lbs\": 20.0\n    }\n  ]", "\"weight_lbs\": 10.0\n    }\n  ]"));
    }
}
