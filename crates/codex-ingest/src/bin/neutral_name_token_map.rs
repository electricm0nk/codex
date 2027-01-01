//! A redacted identifier keeps a neutral name: the map of corpus tokens to edit in place, and its
//! application. The corpus is never regenerated.
//!
//! A token value the engine reads as an identifier (`pi_screening::keeps_neutral_name`: a counter,
//! a pool category name, a type tag, a record name) was redacted whole to the marker. `build` reads
//! each such token's value back from the cited row of the pinned oracle and redacts it again the
//! narrow way: the record's own name becomes the record's own neutral name, a blacklist term becomes
//! the term's neutral key, and the rest of the value is kept. A value of a renamed record is
//! written only when it ships no word of the record's own name that the corpus does not already
//! ship in a record that is not renamed; otherwise the token keeps the marker. `build` is run on
//! the tree before `apply`. `apply` writes the map into the records, changing only the lines the
//! map names.
//!
//! Run: `source <(bash scripts/fetch-pcgen-oracle.sh --check --quiet)`, then
//! `cargo run --locked -p codex-ingest --bin neutral_name_token_map -- build > <map.tsv>` and
//! `cargo run --locked -p codex-ingest --bin neutral_name_token_map -- apply <map.tsv>`.
//! A map row is `record path`, `token index`, `token key`, `new value`, tab-separated.
//!
//! `correct <map.tsv>` rewrites a token `build` already wrote whose neutral name is the wrong
//! record's (a group's shared type tag spelled with each member's own neutral name, a word of the
//! name that is not Product Identity replaced with it). A row is `record path`, `token index`,
//! `token key`, `value it holds`, `new value`; a row whose token does not hold that value is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use codex::rules_core::codex_neutral_name::{identifier_of, NAME_PREFIX};
use codex::rules_core::pi_screening::{any_term_hit, keeps_neutral_name, own_name_hit, replace_own_name_with_neutral_key, replace_terms_with_neutral_key};
use codex::rules_core::shape_b_v1::REDACTED_PI_MARKER;
use serde_json::Value;

/// A key's first `~` segment names the group the record is filed under (`Trait ~ <name>`). One
/// shorter than this (letters and digits) is an ordinary word, not a name
/// (`scripts/pi_scrub.py::_MIN_NORMALIZED_NEEDLE_LEN`). Every later segment is part of the record's
/// own name whatever its length: a four-letter name is still a name.
const GROUP_SEGMENT_FLOOR: usize = 6;

fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            json_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "json") && path.file_name().is_some_and(|n| n != "LICENSE.json" && n != "book.json") {
            out.push(path);
        }
    }
}

/// One row's tokens as `(key, value)`, field 0 skipped: the split the generators use.
fn row_tokens(row: &str, keep_bare: bool) -> Vec<(String, String)> {
    row.trim_end_matches('\r')
        .split('\t')
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .skip(1)
        .filter_map(|field| match field.split_once(':') {
            Some((key, value)) => Some((key.to_string(), value.to_string())),
            None => keep_bare.then(|| (field.to_string(), String::new())),
        })
        .collect()
}

/// The record's own original name as the needles `pi_screening::own_name_hit` reads: the row's
/// name and key whole, each `~` segment after the first, and the first when it is long enough to
/// be a name.
fn own_needles(row: &str, tokens: &[(String, String)]) -> Vec<String> {
    let head = row.split('\t').next().unwrap_or("").trim();
    let head = head.split(".MOD").next().unwrap_or(head);
    let mut whole: Vec<&str> = vec![head];
    if let Some((_, name)) = head.split_once(':') {
        whole.push(name);
    }
    whole.extend(tokens.iter().filter(|(key, _)| key == "KEY").map(|(_, value)| value.as_str()));
    let mut needles: Vec<String> = Vec::new();
    for name in whole {
        let segments = name.split('~').map(str::trim).enumerate().filter(|(at, s)| *at > 0 || s.chars().filter(char::is_ascii_alphanumeric).count() >= GROUP_SEGMENT_FLOOR).map(|(_, s)| s);
        for needle in std::iter::once(name.trim()).chain(segments) {
            let needle = needle.to_lowercase();
            if !needle.is_empty() && !needles.contains(&needle) {
                needles.push(needle);
            }
        }
    }
    needles
}

/// The lowercase runs of letters and digits in `text`.
fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase)
}

/// A word of `value` (the neutral names left out) that carries a word of the record's own name
/// (three letters or more) and that no record that is not renamed already ships.
fn new_name_word(value: &str, neutral_key: &str, name_words: &BTreeSet<String>, shipped: &BTreeSet<String>) -> Option<String> {
    let rest = value.replace(neutral_key, " ").replace(&identifier_of(neutral_key), " ");
    words(&rest).find(|word| !shipped.contains(word) && name_words.iter().any(|name| name.len() >= 3 && word.contains(name.as_str())))
}

/// One token the map may write: where it is, what it becomes, and (for a renamed record) the
/// record's neutral key and the words of its own name.
struct Candidate {
    record: String,
    index: usize,
    key: String,
    original: String,
    narrowed: String,
    own: Option<(String, Rc<BTreeSet<String>>)>,
}

#[derive(Default)]
struct Tally {
    redacted: usize,
    no_row: usize,
    not_aligned: usize,
    kept_whole: usize,
    kept_for_a_name_word: usize,
    restored: usize,
    neutral_named: usize,
}

fn build(repo: &Path, oracle: &Path) {
    let mut files = Vec::new();
    json_files(&repo.join("data/corpus"), &mut files);
    let mut rows_of: BTreeMap<String, Option<Vec<String>>> = BTreeMap::new();
    let mut tally = Tally::default();
    // Every word a record that is not renamed ships today, in its key, its name and its tokens.
    let mut shipped_words: BTreeSet<String> = BTreeSet::new();
    let mut candidates: Vec<Candidate> = Vec::new();
    for path in files {
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let Ok(doc) = serde_json::from_str::<Value>(&text) else { continue };
        let Some(shipped) = doc["data"]["raw_tokens"].as_array() else { continue };
        if !doc["codex_generated_name"].as_bool().unwrap_or(false) {
            let texts = shipped.iter().map(|t| &t["value"]).chain([&doc["data"]["key"], &doc["data"]["name"]]);
            for text in texts.filter_map(Value::as_str).filter(|text| *text != REDACTED_PI_MARKER) {
                shipped_words.extend(words(text));
            }
        }
        let wanted: Vec<usize> = shipped
            .iter()
            .enumerate()
            .filter(|(_, t)| t["value"] == REDACTED_PI_MARKER && t["key"].as_str().is_some_and(keeps_neutral_name))
            .map(|(i, _)| i)
            .collect();
        if wanted.is_empty() {
            continue;
        }
        tally.redacted += wanted.len();
        let row = doc["source"]["path"].as_str().zip(doc["source"]["line"].as_u64()).and_then(|(source, line)| {
            let rows = rows_of.entry(source.to_string()).or_insert_with(|| fs::read(oracle.join(source)).ok().map(|bytes| String::from_utf8_lossy(&bytes).split('\n').map(str::to_string).collect()));
            rows.as_ref()?.get((line as usize).checked_sub(1)?).cloned()
        });
        let Some(row) = row else {
            tally.no_row += wanted.len();
            continue;
        };
        // The row is the record's own only when every token the record did not redact is the
        // row's token at the same place.
        let aligned = [true, false].into_iter().map(|keep_bare| row_tokens(&row, keep_bare)).find(|original| {
            original.len() == shipped.len()
                && original.iter().zip(shipped).all(|((key, value), t)| t["key"] == key.as_str() && (t["value"] == REDACTED_PI_MARKER || t["value"] == value.as_str()))
        });
        let Some(original) = aligned else {
            tally.not_aligned += wanted.len();
            continue;
        };
        let own = doc["codex_generated_name"].as_bool().unwrap_or(false).then(|| {
            let neutral_key = ["key", "name"].iter().filter_map(|field| doc["data"][field].as_str()).find(|name| name.starts_with(NAME_PREFIX) && name.ends_with(')'));
            (own_needles(&row, &original), neutral_key.map(str::to_string))
        });
        let relative = path.strip_prefix(repo).unwrap_or(&path).display().to_string();
        let name_words: Option<Rc<BTreeSet<String>>> = own.as_ref().map(|(needles, _)| Rc::new(needles.iter().flat_map(|needle| words(needle)).collect()));
        for index in wanted {
            let (key, value) = &original[index];
            let narrowed = match &own {
                None => value.clone(),
                Some((needles, Some(neutral_key))) => replace_own_name_with_neutral_key(value, needles, neutral_key, &identifier_of(neutral_key)),
                Some((needles, None)) if own_name_hit(value, needles) => REDACTED_PI_MARKER.to_string(),
                Some(_) => value.clone(),
            };
            let narrowed = if narrowed == REDACTED_PI_MARKER { narrowed } else { replace_terms_with_neutral_key(&narrowed) };
            if narrowed == REDACTED_PI_MARKER || narrowed.contains(['\t', '\n']) {
                tally.kept_whole += 1;
                continue;
            }
            assert!(any_term_hit(&narrowed).is_none(), "{relative}[{index}]: a term is left in the new value");
            let own = own.as_ref().and_then(|(_, neutral_key)| neutral_key.clone()).zip(name_words.clone());
            candidates.push(Candidate { record: relative.clone(), index, key: key.clone(), original: value.clone(), narrowed, own });
        }
    }
    for Candidate { record, index, key, original, narrowed, own } in candidates {
        if let Some((neutral_key, name_words)) = &own
            && let Some(word) = new_name_word(&narrowed, neutral_key, name_words, &shipped_words)
        {
            tally.kept_for_a_name_word += 1;
            eprintln!("kept whole: {record}[{index}] {key}: a word of the record's own name would ship for the first time ({} letters)", word.len());
            continue;
        }
        if narrowed == original {
            tally.restored += 1;
        } else {
            tally.neutral_named += 1;
        }
        println!("{record}\t{index}\t{key}\t{narrowed}");
    }
    eprintln!(
        "redacted identifier tokens={} rows written={} (neutral-named={} restored as the row states={}) kept whole={} kept whole for a name word={} row not aligned={} no row={}",
        tally.redacted,
        tally.neutral_named + tally.restored,
        tally.neutral_named,
        tally.restored,
        tally.kept_whole,
        tally.kept_for_a_name_word,
        tally.not_aligned,
        tally.no_row
    );
}

/// `text` with the marker value of each raw token in `rows` (`index` -> new value) replaced; every
/// other byte is kept. `None` when the record's marker lines do not stand one to one for its
/// redacted tokens.
fn with_tokens(text: &str, rows: &BTreeMap<usize, (String, String)>) -> Option<String> {
    let doc: Value = serde_json::from_str(text).ok()?;
    let shipped = doc["data"]["raw_tokens"].as_array()?;
    let is_marker_line = |line: &str| line.trim().trim_end_matches(',') == format!("\"value\": \"{REDACTED_PI_MARKER}\"");
    let redacted: Vec<usize> = shipped.iter().enumerate().filter(|(_, t)| t["value"] == REDACTED_PI_MARKER).map(|(i, _)| i).collect();
    if text.lines().filter(|line| is_marker_line(line)).count() != redacted.len() {
        return None;
    }
    let mut nth = 0;
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        if !is_marker_line(line) {
            out.push_str(line);
            continue;
        }
        let index = redacted[nth];
        nth += 1;
        match rows.get(&index) {
            Some((key, value)) if shipped[index]["key"] == key.as_str() => {
                out.push_str(&line.replace(&format!("\"{REDACTED_PI_MARKER}\""), &serde_json::to_string(value).ok()?));
            }
            Some(_) => return None,
            None => out.push_str(line),
        }
    }
    let after: Value = serde_json::from_str(&out).ok()?;
    rows.iter().all(|(index, (_, value))| after["data"]["raw_tokens"][index]["value"] == value.as_str()).then_some(out)
}

fn apply(repo: &Path, map: &Path) {
    let mut by_record: BTreeMap<String, BTreeMap<usize, (String, String)>> = BTreeMap::new();
    for line in fs::read_to_string(map).unwrap_or_else(|e| panic!("read {map:?}: {e}")).lines() {
        let fields: Vec<&str> = line.splitn(4, '\t').collect();
        let [record, index, key, value] = fields[..] else { panic!("not a map row: {line}") };
        assert!(any_term_hit(value).is_none(), "{record}[{index}]: the map's value carries a blacklist term");
        by_record.entry(record.to_string()).or_default().insert(index.parse().expect("token index"), (key.to_string(), value.to_string()));
    }
    let (mut records, mut tokens, mut refused) = (0usize, 0usize, Vec::new());
    for (record, rows) in &by_record {
        let path = repo.join(record);
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
        match with_tokens(&text, rows) {
            Some(new) => {
                fs::write(&path, new).unwrap_or_else(|e| panic!("write {path:?}: {e}"));
                records += 1;
                tokens += rows.len();
            }
            None => refused.push(record.clone()),
        }
    }
    eprintln!("records written={records} tokens written={tokens} records refused={}", refused.len());
    for record in &refused {
        eprintln!("refused: {record}");
    }
    if !refused.is_empty() {
        std::process::exit(1);
    }
}

/// `text` with the value of raw token `index` (key `key`, holding `old`) set to `new`; every other
/// byte is kept. The token's value line is the `index`-th `"value":` line after `"raw_tokens"`.
/// `None` when the token does not hold `old`, or the edit changes anything else.
fn with_corrected_token(text: &str, index: usize, key: &str, old: &str, new: &str) -> Option<String> {
    let doc: Value = serde_json::from_str(text).ok()?;
    let token = &doc["data"]["raw_tokens"][index];
    if token["key"] != key || token["value"] != old {
        return None;
    }
    let line = format!("\"value\": {}", serde_json::to_string(old).ok()?);
    let (mut in_tokens, mut nth, mut out) = (false, 0usize, String::with_capacity(text.len()));
    for l in text.split_inclusive('\n') {
        in_tokens |= l.trim_start().starts_with("\"raw_tokens\"");
        if in_tokens && l.trim_start().starts_with("\"value\": ") {
            nth += 1;
            if nth == index + 1 {
                if l.trim().trim_end_matches(',') != line {
                    return None;
                }
                out.push_str(&l.replacen(&line, &format!("\"value\": {}", serde_json::to_string(new).ok()?), 1));
                continue;
            }
        }
        out.push_str(l);
    }
    let after: Value = serde_json::from_str(&out).ok()?;
    let (before, now) = (doc["data"]["raw_tokens"].as_array()?, after["data"]["raw_tokens"].as_array()?);
    let others_kept = before.len() == now.len() && before.iter().zip(now).enumerate().all(|(i, (b, a))| i == index || b == a);
    (others_kept && now[index]["value"] == new).then_some(out)
}

fn correct(repo: &Path, map: &Path) {
    let (mut tokens, mut refused) = (0usize, Vec::new());
    for line in fs::read_to_string(map).unwrap_or_else(|e| panic!("read {map:?}: {e}")).lines() {
        let fields: Vec<&str> = line.splitn(5, '\t').collect();
        let [record, index, key, old, new] = fields[..] else { panic!("not a correction row: {line}") };
        assert!(any_term_hit(new).is_none(), "{record}[{index}]: the corrected value carries a blacklist term");
        let path = repo.join(record);
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
        match with_corrected_token(&text, index.parse().expect("token index"), key, old, new) {
            Some(out) => {
                fs::write(&path, out).unwrap_or_else(|e| panic!("write {path:?}: {e}"));
                tokens += 1;
            }
            None => refused.push(format!("{record}[{index}]")),
        }
    }
    eprintln!("tokens corrected={tokens} refused={}", refused.len());
    for row in &refused {
        eprintln!("refused: {row}");
    }
    if !refused.is_empty() {
        std::process::exit(1);
    }
}

fn main() {
    let repo = codex_ingest::repo_root();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["build"] => {
            let oracle = PathBuf::from(std::env::var("PCGEN_CORPUS_ROOT").expect("PCGEN_CORPUS_ROOT unset: source <(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"));
            build(&repo, &oracle);
        }
        ["apply", map] => apply(&repo, Path::new(map)),
        ["correct", map] => correct(&repo, Path::new(map)),
        _ => {
            eprintln!("usage: neutral_name_token_map build | apply <map.tsv> | correct <map.tsv>");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &str = "{\n  \"data\": {\n    \"description\": \"[redacted PI]\",\n    \"raw_tokens\": [\n      {\n        \"key\": \"DESC\",\n        \"value\": \"[redacted PI]\"\n      },\n      {\n        \"key\": \"DEFINE\",\n        \"value\": \"[redacted PI]\"\n      },\n      {\n        \"key\": \"TYPE\",\n        \"value\": \"[redacted PI]\"\n      }\n    ]\n  }\n}\n";

    #[test]
    fn applying_a_map_row_changes_that_tokens_line_and_no_other_byte() {
        let rows = BTreeMap::from([(1, ("DEFINE".to_string(), "codex_named_unit_class_x_1LVL|0".to_string()))]);
        let new = with_tokens(RECORD, &rows).expect("the record's marker lines stand for its tokens");
        assert_eq!(new, RECORD.replacen("\"value\": \"[redacted PI]\"\n      },\n      {\n        \"key\": \"TYPE\"", "\"value\": \"codex_named_unit_class_x_1LVL|0\"\n      },\n      {\n        \"key\": \"TYPE\"", 1));
        assert_eq!(new.matches(REDACTED_PI_MARKER).count(), 3, "the description, DESC and TYPE keep the marker");
    }

    #[test]
    fn correcting_a_token_changes_that_tokens_line_and_no_other_byte() {
        let record = RECORD.replace("\"key\": \"TYPE\",\n        \"value\": \"[redacted PI]\"", "\"key\": \"TYPE\",\n        \"value\": \"codex_named_unit_x_1\"");
        let new = with_corrected_token(&record, 2, "TYPE", "codex_named_unit_x_1", "codex_named_unit_x_9Domain").expect("the token holds the value the row names");
        assert_eq!(new, record.replace("\"codex_named_unit_x_1\"", "\"codex_named_unit_x_9Domain\""));
        assert_eq!(with_corrected_token(&record, 2, "TYPE", "something else", "x"), None, "a token that does not hold the row's value is refused");
        assert_eq!(with_corrected_token(&record, 1, "TYPE", "codex_named_unit_x_1", "x"), None, "a row naming another key is refused");
    }

    #[test]
    fn a_map_row_that_names_another_key_is_refused() {
        let rows = BTreeMap::from([(1, ("TYPE".to_string(), "Trait".to_string()))]);
        assert_eq!(with_tokens(RECORD, &rows), None);
    }

    /// Fictional stand-ins, not real Product Identity names. A short word of the record's own name
    /// that today's needles do not reach must not ship for the first time; a word the corpus
    /// already ships, and the record's own neutral names, may.
    #[test]
    fn a_word_of_the_records_own_name_ships_only_when_the_corpus_already_ships_it() {
        let name_words: BTreeSet<String> = words("boon ~ zarq ~ exalted").collect();
        let shipped: BTreeSet<String> = words("Temp Bonus ~ Exalted Boon.SpecialQuality").collect();
        let key = "Codex-Named Unit (ability_x_1)";
        let found = |value: &str| new_name_word(value, key, &name_words, &shipped);
        assert_eq!(found("Internal|AUTOMATIC|Temp Bonus ~ Exalted of Zarq"), Some("zarq".to_string()));
        assert_eq!(found("VAR|ZarqBoonLVL|1"), Some("zarqboonlvl".to_string()), "joined into an identifier");
        assert_eq!(found("Exalted Boon.SpecialQuality"), None);
        assert_eq!(found("ABILITYPOOL|Codex-Named Unit (ability_x_1) Boon|codex_named_unit_ability_x_1LVL"), None);
    }

    /// Fictional stand-ins, not real Product Identity names.
    #[test]
    fn the_needles_are_the_rows_name_and_key_and_their_long_segments() {
        let row = "CLASS:Ember Lancer\tKEY:Trait ~ Zarq ~ Ember Lancer\tTYPE:Trait";
        let needles = own_needles(row, &row_tokens(row, true));
        assert_eq!(needles, vec!["class:ember lancer", "ember lancer", "trait ~ zarq ~ ember lancer", "zarq"], "the short group word is not a needle; the short name is");
    }
}
