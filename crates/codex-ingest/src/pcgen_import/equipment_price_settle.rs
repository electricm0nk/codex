//! The converter's equipment-price derivation, shared by `settle_equipment_prices` (which writes
//! a settled `cost_gp`) and `corpus_literal_sweep` (which re-derives it to prove the written value
//! is the converter's and not a hand edit). SD-41 E1.9 / E5.1, `docs/stc/stc-41-gear-and-equipment-sets/decisions.md §26`.
//!
//! One derivation, two readers: a price the sweep cannot find as a flat `COST:` token in the cited
//! row's closure is accepted only when [`PriceContext::converter_price`] reproduces it from the
//! same oracle row, the same eqmod records and the same spell costs the settle bin used.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::ir_converter::{equipment_price_gp, equipment_weight_lbs, EqmodPrice, Unpriced};

pub type Tokens = Vec<(String, String)>;

/// Every `*.json` under `dir`, sorted.
pub fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            json_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "json") {
            out.push(path);
        }
    }
}

/// One converted corpus record: its file, its book directory name, its bytes and its parse.
pub struct Record {
    pub path: PathBuf,
    pub book: String,
    pub text: String,
    pub doc: Value,
}

impl Record {
    pub fn data(&self) -> &Value {
        &self.doc["data"]
    }
    pub fn key(&self) -> &str {
        self.data()["key"].as_str().unwrap_or("")
    }
    pub fn is_eqmod(&self) -> bool {
        self.data()["category"].as_str().is_some_and(|c| c.eq_ignore_ascii_case("equipmods"))
    }
}

/// Every `<corpus_dir>/<book>/<kind>/**/*.json` record, books sorted.
pub fn load_kind(corpus_dir: &Path, kind: &str) -> Result<Vec<Record>, String> {
    let mut books: Vec<PathBuf> = std::fs::read_dir(corpus_dir)
        .map_err(|e| format!("{}: {e}", corpus_dir.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    books.sort();
    let mut out = Vec::new();
    for book in books {
        let mut files = Vec::new();
        json_files(&book.join(kind), &mut files);
        for path in files {
            let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let doc: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            let name = book.file_name().unwrap().to_string_lossy().to_string();
            out.push(Record { path, book: name, text, doc });
        }
    }
    Ok(out)
}

pub fn raw_tokens(data: &Value) -> Tokens {
    data["raw_tokens"]
        .as_array()
        .map(|ts| {
            ts.iter()
                .filter_map(|t| Some((t["key"].as_str()?.to_string(), t["value"].as_str()?.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

pub fn bonus_chains(data: &Value) -> Vec<Vec<String>> {
    data["raw_bonus_chains"]
        .as_array()
        .map(|cs| {
            cs.iter()
                .filter_map(|c| c["qualifiers"].as_array())
                .map(|q| q.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())
                .collect()
        })
        .unwrap_or_default()
}

/// The `KEY:VALUE` fields of one raw LST row, after its first (name) column.
pub fn line_tokens(line: &str) -> Tokens {
    line.split('\t')
        .skip(1)
        .filter_map(|field| field.trim().split_once(':'))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// The pinned oracle's equipment LST files, read once each.
pub struct Oracle {
    root: PathBuf,
    files: Vec<String>,
    lines: HashMap<String, Vec<String>>,
}

impl Oracle {
    pub fn new(root: PathBuf) -> Self {
        fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, root, out);
                } else if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.contains("equip") && n.ends_with(".lst")) {
                    out.push(path.strip_prefix(root).unwrap().to_string_lossy().to_string());
                }
            }
        }
        let mut files = Vec::new();
        walk(&root.join("pathfinder"), &root, &mut files);
        files.sort();
        Oracle { root, files, lines: HashMap::new() }
    }

    pub fn lines(&mut self, rel: &str) -> Option<&Vec<String>> {
        if !self.lines.contains_key(rel) {
            let bytes = std::fs::read(self.root.join(rel)).ok()?;
            let text = String::from_utf8_lossy(&bytes);
            self.lines.insert(rel.to_string(), text.lines().map(str::to_string).collect());
        }
        self.lines.get(rel)
    }

    /// The distinct `WT`s the `<identity>.MOD` rows of the equipment files in `held_dirs` state.
    pub fn mod_weights(&mut self, identities: &[&str], held_dirs: &BTreeSet<String>) -> Vec<f64> {
        let mut out: Vec<f64> = Vec::new();
        for tokens in self.mod_rows(identities, held_dirs) {
            let wt = tokens.into_iter().find(|(k, _)| k == "WT").and_then(|(_, v)| v.trim().parse::<f64>().ok());
            if let Some(wt) = wt.filter(|wt| !out.contains(wt)) {
                out.push(wt);
            }
        }
        out
    }

    /// The tokens of every `<identity>.MOD` row of the equipment files in `held_dirs`, files sorted.
    pub fn mod_rows(&mut self, identities: &[&str], held_dirs: &BTreeSet<String>) -> Vec<Tokens> {
        let targets: Vec<String> = identities.iter().map(|id| format!("{id}.MOD")).collect();
        let files: Vec<String> = self
            .files
            .iter()
            .filter(|f| Path::new(f).parent().is_some_and(|d| held_dirs.contains(d.to_string_lossy().as_ref())))
            .cloned()
            .collect();
        let mut out = Vec::new();
        for file in files {
            let Some(lines) = self.lines(&file) else { continue };
            for line in lines {
                let first = line.split('\t').next().unwrap_or("").trim();
                if targets.iter().any(|t| t == first) {
                    out.push(line_tokens(line));
                }
            }
        }
        out
    }

    /// The plain (not `.COPY=` / `.MOD` / `.FORGET`) row whose `KEY` (else first column) is
    /// `identity`: the citing file first, then its directory, then every other equipment file.
    pub fn base_row(&mut self, cited: &str, identity: &str) -> Option<Tokens> {
        let dir = Path::new(cited).parent().map(Path::to_path_buf);
        let mut order = vec![cited.to_string()];
        let (same, other): (Vec<String>, Vec<String>) = self
            .files
            .iter()
            .filter(|f| f.as_str() != cited)
            .cloned()
            .partition(|f| Path::new(f).parent().map(Path::to_path_buf) == dir);
        order.extend(same);
        order.extend(other);
        for file in order {
            let Some(lines) = self.lines(&file) else { continue };
            for line in lines {
                let first = line.split('\t').next().unwrap_or("").trim();
                if first.is_empty() || first.starts_with('#') || first.contains(".COPY=") || first.contains(".MOD") || first.contains(".FORGET") {
                    continue;
                }
                let tokens = line_tokens(line);
                let id = tokens.iter().find(|(k, _)| k == "KEY").map_or(first, |(_, v)| v.as_str());
                if id == identity {
                    return Some(tokens);
                }
            }
        }
        None
    }
}

/// Parses the cited d20pfsrd list: every row needs a positive price, a d20pfsrd URL and a fetch time.
pub fn parse_d20pfsrd_prices(text: &str) -> Result<BTreeMap<String, f64>, String> {
    let rows: Vec<Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut out = BTreeMap::new();
    for row in rows {
        let key = row["key"].as_str().ok_or_else(|| format!("a row has no key: {row}"))?;
        let price = row["price_gp"].as_f64().filter(|p| *p > 0.0);
        let url_ok = row["url"].as_str().is_some_and(|u| u.starts_with("https://www.d20pfsrd.com/"));
        let fetched = row["fetched_at"].as_str().is_some_and(|f| !f.trim().is_empty());
        match price {
            Some(price) if url_ok && fetched => {
                out.insert(key.to_string(), price);
            }
            _ => return Err(format!("row {key:?} needs a positive price_gp, a d20pfsrd url and fetched_at: {row}")),
        }
    }
    Ok(out)
}

/// What the converter says about one record's cited row.
#[derive(Debug, Clone, PartialEq)]
pub enum ConverterPrice {
    Priced(f64),
    /// The record cites no `.lst` file and line.
    NoLstCitation,
    /// The cited line is not in the oracle file.
    CitationMiss,
    /// The row `.COPY=`s a base the oracle's equipment files do not hold.
    CopyBaseMissing,
    /// The converter does not evaluate this row; the class names why.
    Unpriced(&'static str),
}

/// The eqmod and spell-cost lookups the price formulas need, built from the converted records.
pub struct PriceContext {
    eqmods_by_book: HashMap<(String, String), EqmodPrice>,
    eqmods: HashMap<String, EqmodPrice>,
    spell_costs: HashMap<String, f64>,
    /// Each eqmod's `BONUS:EQM|WEIGHTDIV`, by key (first record wins, as for `eqmods`).
    weight_divisors: HashMap<String, f64>,
    /// The oracle folders the converted equipment records cite: the books Codex holds, whose `.MOD`
    /// rows PCGen applies when it loads them.
    held_dirs: BTreeSet<String>,
}

/// What the converter weighs one record's cited row at: `stated`, the `WT` its row or `.COPY=` base
/// states (what the engine reads without this derivation), and `settled`, after a held book's `.MOD`
/// `WT` and the eqmods' divisors ([`equipment_weight_lbs`]).
#[derive(Debug, Clone, PartialEq)]
pub struct ConverterWeight {
    pub stated: Option<f64>,
    pub settled: Option<f64>,
}

impl PriceContext {
    pub fn new(equipment: &[Record], spells: &[Record]) -> Self {
        let mut eqmods_by_book: HashMap<(String, String), EqmodPrice> = HashMap::new();
        let mut eqmods: HashMap<String, EqmodPrice> = HashMap::new();
        let mut weight_divisors: HashMap<String, f64> = HashMap::new();
        for r in equipment.iter().filter(|r| r.is_eqmod()) {
            let chains = bonus_chains(r.data());
            let price = EqmodPrice::from_tokens(&raw_tokens(r.data()), &chains);
            eqmods_by_book.entry((r.book.clone(), r.key().to_string())).or_insert_with(|| price.clone());
            eqmods.entry(r.key().to_string()).or_insert(price);
            if let Some(divisor) = chains.iter().find(|q| q.len() >= 3 && q[0] == "EQM" && q[1] == "WEIGHTDIV").and_then(|q| q[2].trim().parse::<f64>().ok()) {
                weight_divisors.entry(r.key().to_string()).or_insert(divisor);
            }
        }
        let held_dirs = equipment
            .iter()
            .filter_map(|r| r.doc["source"]["path"].as_str())
            .filter_map(|p| Path::new(p).parent().map(|d| d.to_string_lossy().to_string()))
            .collect();
        let mut spell_costs: HashMap<String, f64> = HashMap::new();
        for s in spells {
            let tokens = raw_tokens(&s.doc["data"]);
            if let Some(cost) = tokens.iter().find(|(k, _)| k == "COST").and_then(|(_, v)| v.trim().parse::<f64>().ok()) {
                for name in [&s.doc["data"]["key"], &s.doc["data"]["name"]].into_iter().filter_map(Value::as_str) {
                    spell_costs.entry(name.to_string()).or_insert(cost);
                }
            }
        }
        PriceContext { eqmods_by_book, eqmods, spell_costs, weight_divisors, held_dirs }
    }

    /// The weight of the row cited as `rel` line `line` for a record known as `identities`. `None`
    /// when the citation misses or a `.COPY=` base is absent; `settled` is `None` too when held books'
    /// `.MOD` rows state different weights (no order between them is read).
    pub fn converter_weight(&self, oracle: &mut Oracle, rel: &str, line: u64, identities: &[&str]) -> Option<ConverterWeight> {
        let row = oracle.lines(rel).and_then(|ls| ls.get((line as usize).checked_sub(1)?)).cloned()?;
        let first = row.split('\t').next().unwrap_or("").trim().to_string();
        let base = match first.split_once(".COPY=") {
            Some((identity, _)) => Some(oracle.base_row(rel, identity)?),
            None => None,
        };
        let own = line_tokens(&row);
        let divisor = |key: &str| self.weight_divisors.get(key).copied();
        let stated = equipment_weight_lbs(&own, base.as_deref(), None, &|_| None);
        let mods = oracle.mod_weights(identities, &self.held_dirs);
        let settled = match mods.as_slice() {
            [] => equipment_weight_lbs(&own, base.as_deref(), None, &divisor),
            [one] => equipment_weight_lbs(&own, base.as_deref(), Some(*one), &divisor),
            _ => None,
        };
        Some(ConverterWeight { stated, settled })
    }

    /// The price of the row cited as `rel` line `line` (1-indexed) for a record of `book`.
    pub fn converter_price(&self, oracle: &mut Oracle, book: &str, rel: Option<&str>, line: Option<u64>) -> ConverterPrice {
        let (Some(rel), Some(line)) = (rel, line.filter(|l| *l > 0)) else { return ConverterPrice::NoLstCitation };
        let Some(row) = oracle.lines(rel).and_then(|ls| ls.get(line as usize - 1)).cloned() else {
            return ConverterPrice::CitationMiss;
        };
        let first = row.split('\t').next().unwrap_or("").trim().to_string();
        let base = first.split_once(".COPY=").map(|(b, _)| b.to_string());
        let base_tokens = match &base {
            Some(identity) => match oracle.base_row(rel, identity) {
                Some(t) => Some(t),
                None => return ConverterPrice::CopyBaseMissing,
            },
            None => None,
        };
        // A held book's `.MOD` rows add their `EQMOD`s to the row, as PCGen loads it.
        let mut own = line_tokens(&row);
        let copied = first.split_once(".COPY=").map(|(_, c)| c.trim().to_string());
        let named = own.iter().find(|(k, _)| k == "KEY").map(|(_, v)| v.clone());
        let identities: Vec<&str> = [copied.as_deref(), named.as_deref(), Some(first.as_str())].into_iter().flatten().collect();
        let added: Vec<(String, String)> =
            oracle.mod_rows(&identities, &self.held_dirs).into_iter().flatten().filter(|(k, _)| k == "EQMOD").collect();
        if !added.is_empty() && !own.iter().any(|(k, _)| k == "EQMOD") {
            // The row's own `EQMOD`s replace its base's; keep the base's before the added ones.
            own.extend(base_tokens.iter().flatten().filter(|(k, _)| k == "EQMOD").cloned());
        }
        own.extend(added);
        let lookup = |k: &str| self.eqmods_by_book.get(&(book.to_string(), k.to_string())).or_else(|| self.eqmods.get(k)).cloned();
        let spell = |name: &str| self.spell_costs.get(name).copied().unwrap_or(0.0);
        match equipment_price_gp(&own, base_tokens.as_deref(), &lookup, &spell) {
            Ok(price) => ConverterPrice::Priced(price),
            Err(Unpriced::ItemCostFormula(_)) => ConverterPrice::Unpriced("item_cost_formula"),
            Err(Unpriced::EqmodMissing(_)) => ConverterPrice::Unpriced("eqmod_missing"),
            Err(Unpriced::Formula(_)) => ConverterPrice::Unpriced("formula_not_evaluated"),
            Err(Unpriced::Prerequisite(_)) => ConverterPrice::Unpriced("itemcost_prerequisite_not_evaluated"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d20pfsrd_list_reads_cited_rows_and_refuses_uncited_ones() {
        assert_eq!(parse_d20pfsrd_prices("[]"), Ok(BTreeMap::new()));
        let row = r#"[{"key":"Bomb","price_gp":150,"url":"https://www.d20pfsrd.com/x/bomb/","fetched_at":"2026-11-13"}]"#;
        assert_eq!(parse_d20pfsrd_prices(row), Ok(BTreeMap::from([("Bomb".to_string(), 150.0)])));
        for bad in [
            r#"[{"key":"Bomb","price_gp":150,"url":"https://example.com/bomb","fetched_at":"2026-11-13"}]"#,
            r#"[{"key":"Bomb","price_gp":0,"url":"https://www.d20pfsrd.com/x/","fetched_at":"2026-11-13"}]"#,
            r#"[{"key":"Bomb","price_gp":150,"url":"https://www.d20pfsrd.com/x/"}]"#,
        ] {
            assert!(parse_d20pfsrd_prices(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_row_with_no_citation_or_a_missing_line_has_no_converter_price() {
        let ctx = PriceContext::new(&[], &[]);
        let mut oracle = Oracle::new(std::env::temp_dir().join("no-such-oracle-root"));
        assert_eq!(ctx.converter_price(&mut oracle, "b", None, Some(3)), ConverterPrice::NoLstCitation);
        assert_eq!(ctx.converter_price(&mut oracle, "b", Some("pathfinder/x_equip.lst"), None), ConverterPrice::NoLstCitation);
        assert_eq!(ctx.converter_price(&mut oracle, "b", Some("pathfinder/x_equip.lst"), Some(3)), ConverterPrice::CitationMiss);
    }

    /// A held book's `<identity>.MOD` row adds its `EQMOD`s to the cited row, as PCGen loads it
    /// (ironfang_invasion ap116: `Club (Base).COPY=Korrigan Club` states the wood, its `.MOD` row the
    /// enhancement cost); a book Codex does not hold adds nothing.
    #[test]
    fn a_held_books_mod_row_adds_its_eqmods_to_the_price() {
        let root = std::env::temp_dir().join(format!("mod-eqmod-oracle-{}", std::process::id()));
        let write = |rel: &str, text: &str| {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write(
            "pathfinder/held/held_equip.lst",
            "Club (Base)\tTYPE:Weapon\tCOST:0\nClub (Base).COPY=Korr\tEQMOD:Material ~ Wood\nKorr.MOD\tEQMOD:Special Ability ~ Enhancement Cost|5100\n",
        );
        write("pathfinder/unheld/unheld_equip.lst", "Korr.MOD\tEQMOD:Special Ability ~ Enhancement Cost|99\n");
        let equipment = [
            record("held", "pathfinder/held/held_equip.lst", serde_json::json!({ "key": "Korr" })),
            record("held", "pathfinder/held/held_equip.lst", serde_json::json!({ "key": "Material ~ Wood", "category": "equipmods", "raw_tokens": [{ "key": "COST", "value": "0" }] })),
            record("held", "pathfinder/held/held_equip.lst", serde_json::json!({ "key": "Special Ability ~ Enhancement Cost", "category": "equipmods", "raw_tokens": [{ "key": "COST", "value": "%CHOICE" }] })),
        ];
        let ctx = PriceContext::new(&equipment, &[]);
        let mut oracle = Oracle::new(root.clone());
        assert_eq!(ctx.converter_price(&mut oracle, "held", Some("pathfinder/held/held_equip.lst"), Some(2)), ConverterPrice::Priced(5100.0));
        std::fs::remove_dir_all(&root).ok();
    }

    fn record(book: &str, path: &str, data: Value) -> Record {
        let doc = serde_json::json!({ "data": data, "source": { "path": path } });
        Record { path: PathBuf::from(format!("{book}.json")), book: book.to_string(), text: doc.to_string(), doc }
    }

    /// A held book's `.MOD` `WT` replaces the weight its first printing states; an eqmod's
    /// `WEIGHTDIV` divides a `.COPY=` row's inherited weight; a book Codex does not hold changes
    /// nothing; two held `.MOD` rows that disagree settle nothing.
    #[test]
    fn a_held_books_mod_weight_and_an_eqmods_divisor_settle_the_weight() {
        let root = std::env::temp_dir().join(format!("weight-oracle-{}", std::process::id()));
        let write = |rel: &str, text: &str| {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write("pathfinder/core/core_equip.lst", "Light Wooden Shield (Base)\tKEY:Light Wooden Shield (Base)\tWT:5\nLight Wooden Shield (Base).COPY=Darkwood Buckler\tKEY:Darkwood Buckler\tEQMOD:Material ~ Darkwood\nBoots (Winged)\tWT:1\nAmulet\tWT:0\n");
        write("pathfinder/later/later_equip.lst", "Boots (Winged).MOD\tWT:2\nAmulet.MOD\tWT:3\n");
        write("pathfinder/other/other_equip.lst", "Boots (Winged).MOD\tWT:9\n");
        write("pathfinder/third/third_equip.lst", "Amulet.MOD\tWT:4\n");
        let equipment = [
            record("core", "pathfinder/core/core_equip.lst", serde_json::json!({ "key": "Darkwood Buckler" })),
            record("core", "pathfinder/core/core_equip.lst", serde_json::json!({ "key": "Material ~ Darkwood", "category": "equipmods", "raw_bonus_chains": [{ "qualifiers": ["EQM", "WEIGHTDIV", "2"] }] })),
            record("later", "pathfinder/later/later_equip.lst", serde_json::json!({ "key": "Later Item" })),
            record("third", "pathfinder/third/third_equip.lst", serde_json::json!({ "key": "Third Item" })),
        ];
        let ctx = PriceContext::new(&equipment, &[]);
        let mut oracle = Oracle::new(root.clone());
        let weigh = |oracle: &mut Oracle, line, id| ctx.converter_weight(oracle, "pathfinder/core/core_equip.lst", line, &[id]);
        assert_eq!(weigh(&mut oracle, 2, "Darkwood Buckler"), Some(ConverterWeight { stated: Some(5.0), settled: Some(2.5) }));
        assert_eq!(weigh(&mut oracle, 3, "Boots (Winged)"), Some(ConverterWeight { stated: Some(1.0), settled: Some(2.0) }));
        assert_eq!(weigh(&mut oracle, 4, "Amulet"), Some(ConverterWeight { stated: Some(0.0), settled: None }));
        assert_eq!(weigh(&mut oracle, 9, "Amulet"), None);
        std::fs::remove_dir_all(&root).ok();
    }
}
