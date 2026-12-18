//! SD-36 F1c-4, defect D7: the always-held global abilities.
//!
//! # The oracle rule
//!
//! PCGen gives every character every stat and every check the loaded data declares:
//! `PlayerCharacter()` runs `statFacet.addAll(id, ...PCStat...)` and
//! `checkFacet.addAll(id, ...PCCheck...)` (`code/src/java/pcgen/core/PlayerCharacter.java:572-573`)
//! -- the rows of every `STAT:` and `SAVE:` file a `.pcc` names (`core_rulebook.pcc:52-53`,
//! `SAVE:cr__saves.lst` / `STAT:cr__stats.lst`). A token on such a row therefore applies to
//! every character, and an unconditional `ABILITY:<category>|AUTOMATIC|<key>` on one grants that
//! ability to every character. Pathfinder states exactly one: the Strength row's
//! `ABILITY:Internal|AUTOMATIC|Default` (`cr__stats.lst:4`, and the Core Essentials twin) -- the
//! global `Default` ability every book `.MOD`s its bookkeeping variables onto
//! (`apg_abilities_class.lst:715,717`: `DEFINE:StandardSummonerAllowed|0`,
//! `BONUS:VAR|StandardSummonerAllowed|1`).
//!
//! # What the converter writes
//!
//! Every converted record whose `(CATEGORY, KEY)` is such a global grant's target -- the base
//! row and each book's `.MOD` record alike, since PCGen folds them all into the one object --
//! gets `always_held: true` on its principal ([`SheetRule::always_held`]). One mechanism, read
//! from the oracle's own rows: no record is named here, and a grant carrying any `PRE` item is
//! not unconditional and is not followed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use codex::rules_core::sheet_rule::SheetRule;

use super::closure::{row_identity, tokenize_row, PinnedTree, RowRef, RowShape};
use super::ctx::CorpusIndex;
use super::rule_file_rel;

/// One unconditional global ability grant: `(CATEGORY upper, KEY upper)` and the row citing it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GlobalGrant {
    pub category: String,
    pub key: String,
    pub cite: String,
}

/// The `(CATEGORY, KEY)` targets of an `ABILITY:` token value when it is an unconditional
/// automatic grant (`<category>|AUTOMATIC|<key>[|<key>...]`, no `PRE`/`!PRE` item); else none.
pub fn unconditional_automatic_targets(value: &str) -> Vec<(String, String)> {
    let parts: Vec<&str> = value.split('|').map(str::trim).collect();
    if parts.len() < 3 || !parts[1].eq_ignore_ascii_case("AUTOMATIC") {
        return Vec::new();
    }
    let keys = &parts[2..];
    if keys.iter().any(|k| k.starts_with("PRE") || k.starts_with("!PRE") || k.starts_with('[')) {
        return Vec::new();
    }
    keys.iter()
        .filter(|k| !k.is_empty() && !k.contains('='))
        .map(|k| (parts[0].to_ascii_uppercase(), k.to_ascii_uppercase()))
        .collect()
}

/// The `.lst` files every character holds every row of: each `STAT:` / `SAVE:` file a `.pcc`
/// under a book directory names, as corpus-relative paths.
fn global_object_files(tree: &PinnedTree) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for dir in tree.book_paths.values() {
        let mut pccs = Vec::new();
        walk_pcc(dir, &mut pccs);
        for pcc in pccs {
            let Ok(text) = std::fs::read_to_string(&pcc) else { continue };
            let pcc_dir = pcc.parent().unwrap_or(dir);
            for line in text.lines() {
                let line = line.trim();
                let Some(target) = line.strip_prefix("STAT:").or_else(|| line.strip_prefix("SAVE:")) else { continue };
                let target = target.split('|').next().unwrap_or("").trim();
                let path = match target.strip_prefix("@/") {
                    Some(rest) => tree.root.join(rest),
                    None => pcc_dir.join(target),
                };
                let rel = path.strip_prefix(&tree.root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                out.insert(rel);
            }
        }
    }
    out
}

fn walk_pcc(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("pcc") {
                out.push(path);
            }
        }
    }
    out.sort();
}

/// Every unconditional `ABILITY:...|AUTOMATIC|...` grant on a row of a global object file.
pub fn global_grants(tree: &PinnedTree) -> Vec<GlobalGrant> {
    let files = global_object_files(tree);
    let mut out = BTreeSet::new();
    for (fi, file) in tree.files.iter().enumerate() {
        if file.is_pfs || !files.contains(&file.rel_path) {
            continue;
        }
        for (li, raw) in file.lines.iter().enumerate() {
            if raw.trim_start().starts_with('#') {
                continue;
            }
            let (_, tokens) = tokenize_row(raw);
            for (k, v) in tokens {
                if k != "ABILITY" {
                    continue;
                }
                for (category, key) in unconditional_automatic_targets(&v) {
                    out.insert(GlobalGrant { category, key, cite: tree.cite(RowRef { file: fi, line: li + 1 }) });
                }
            }
        }
    }
    out.into_iter().collect()
}

/// Set `always_held` on the principal of every converted record a [`GlobalGrant`] targets.
/// Returns `(marked record ids, grants that named no converted record)`.
pub fn mark_always_held(
    tree: &PinnedTree,
    files: &mut BTreeMap<String, Vec<SheetRule>>,
    index: &CorpusIndex,
    grants: &[GlobalGrant],
) -> (BTreeSet<String>, Vec<GlobalGrant>) {
    let mut marked = BTreeSet::new();
    let mut unresolved = Vec::new();
    for g in grants {
        let mut hit = false;
        for r in &index.records {
            // The record's identity is its own source row's (`row_identity`): a `.MOD` row states
            // its category in its first field (`CATEGORY=Internal|Default.MOD`), never as a token.
            // A `_pfs/` overlay row is not part of the default data set (the B9 rule every closure
            // index already applies), so it is not an always-held record.
            let Some(fi) = (r.line > 0).then(|| tree.file_index(&r.rel_path)).flatten().filter(|&fi| !tree.files[fi].is_pfs) else { continue };
            let id = row_identity(tree.row_text(RowRef { file: fi, line: r.line }));
            if matches!(id.shape, RowShape::NotARecord | RowShape::LevelLine(_)) || id.category != g.category || id.key != g.key {
                continue;
            }
            if let Some(first) = files.get_mut(&rule_file_rel(&r.book, &r.kind, &r.id)).and_then(|rules| rules.first_mut()) {
                first.always_held = true;
                marked.insert(first.id.clone());
                hit = true;
            }
        }
        if !hit {
            unresolved.push(g.clone());
        }
    }
    (marked, unresolved)
}

/// The `unresolved-references` defect line for a global grant no converted record answers.
pub fn unresolved_global_line(g: &GlobalGrant) -> String {
    format!("{}|{} ({}): an always-held global grant names no converted record", g.category, g.key, g.cite)
}

/// SD-37 E7.1: the variable bookkeeping of one always-held global no population record stands
/// for (Starfinder's `Default`), converted as one always-held record.
pub struct GlobalBookkeeping {
    pub grant: GlobalGrant,
    /// The record: principal only, `always_held`, printing nothing and folding no bonus.
    pub rule: SheetRule,
    pub converted: super::convert::Converted,
}

/// SD-37 E7.1: convert each Starfinder global [`mark_always_held`] could not mark into one
/// always-held record carrying the global's own rows' variable bookkeeping.
///
/// Starfinder's `Default` (`scr__stats.lst:4`, `ABILITY:Internal|AUTOMATIC|Default`) is an
/// internal helper no population record stands for, so nothing was marked and its rows were
/// dropped: its `DEFINE:`s (E4.2 folded those, [`defined_at_zero_only_on`]) and its unconditional
/// `BONUS:VAR` rows, among them `BONUS:VAR|EffectiveLVL|TL|TYPE=Base` (`scr_abilities.lst:68`), the
/// character level every weapon specialization's damage reads. With the global dropped,
/// `EffectiveLVL` was 0 on every character but a drone.
///
/// The record is the global's base row and every `.MOD` row onto it (the closure PCGen folds into
/// the one object), converted by the one record converter. Only its variable declarations and
/// contributions are kept: an always-held record is the BASE STATE of every evaluation
/// ([`SheetRule::always_held`]) -- its declarations, and its contributions whose own gate is
/// `Always`, count for every character -- and its principal prints nothing, targets nothing and
/// grants nothing. Its other tokens (an `ABILITY:` grant, a `BONUS:SKILL` with a `PRE`) are not
/// carried: each stays what it was before, unconverted. Pathfinder is not touched (its `Default`
/// is the PFS overlay's record, `core_rulebook:ability:default`).
///
/// Returns the converted globals and the grants still unresolved.
pub fn convert_unconverted_globals(
    tree: &PinnedTree,
    index: &CorpusIndex,
    unresolved: &[GlobalGrant],
) -> (Vec<GlobalBookkeeping>, Vec<GlobalGrant>) {
    use codex::rules_core::game_system::GameSystem;
    use codex::rules_core::sheet_rule::{Applies, SheetValue};

    let mut out = Vec::new();
    let mut still = Vec::new();
    for g in unresolved {
        let base = (tree.system == GameSystem::Starfinder1e)
            .then(|| tree.base_index.get(&(super::closure::FileFamily::Ability, g.key.clone())).copied())
            .flatten()
            .filter(|r| !tree.files[r.file].is_pfs)
            .filter(|r| {
                let id = row_identity(tree.row_text(*r));
                id.category == g.category && matches!(id.shape, RowShape::Plain)
            });
        let Some(base) = base else {
            still.push(g.clone());
            continue;
        };
        let file = &tree.files[base.file];
        let (name, _) = tokenize_row(tree.row_text(base));
        let name = name.trim().to_string();
        let record = super::ctx::RecordRef {
            id: format!("{}:ability:{}", file.book, super::ctx::slug(&name)),
            book: file.book.clone(),
            kind: "ability".into(),
            name: name.clone(),
            key: name.clone(),
            category: g.category.clone(),
            type_facet: String::new(),
            rel_path: file.rel_path.clone(),
            line: base.line,
            shipped_tokens: None,
            prerequisites: Vec::new(),
            copy_base_key: None,
            license_pi: false,
            pi_fields: Vec::new(),
            description: None,
            class_name: None,
            class_selection_of: None,
            joined: true,
        };
        let closure = tree.closure(&file.rel_path, base.line, None, &g.category, &g.key, None);
        let converted = super::convert::convert_record(tree, index, &record, &closure);
        let Some(first) = converted.rules.first() else {
            still.push(g.clone());
            continue;
        };
        let mut rule = first.clone();
        rule.id = record.id.clone();
        rule.label = name;
        rule.value = SheetValue::Text;
        rule.also = Vec::new();
        rule.prose = Vec::new();
        rule.applies = Applies::Always;
        rule.target = None;
        rule.bonus_type = None;
        rule.print = false;
        rule.granted_by = Vec::new();
        rule.offers = None;
        rule.grants = Vec::new();
        rule.always_held = true;
        rule.provenance.closure_rows = closure.rows.iter().map(|r| r.cite.clone()).collect();
        out.push(GlobalBookkeeping { grant: g.clone(), rule, converted });
    }
    (out, still)
}

/// Each always-held global's carried rows ([`carried_rows`]) in each book no record of it stands
/// for (`records`: the population), as `(grant, book, rows)`.
fn uncovered_global_rows<'t>(tree: &'t PinnedTree, records: &[super::ctx::RecordRef], grants: &[GlobalGrant]) -> Vec<(GlobalGrant, &'t str, Vec<(RowRef, Vec<(String, String)>)>)> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for g in grants {
        if !seen.insert((g.category.clone(), g.key.clone())) {
            continue;
        }
        let is_global = |text: &str| {
            let id = row_identity(text);
            matches!(id.shape, RowShape::Plain | RowShape::Mod) && id.category == g.category && id.key == g.key
        };
        let covered: BTreeSet<&str> = records
            .iter()
            .filter_map(|r| (r.line > 0).then(|| tree.file_index(&r.rel_path)).flatten().map(|fi| (fi, r.line)))
            .filter(|&(fi, line)| !tree.files[fi].is_pfs && is_global(tree.row_text(RowRef { file: fi, line })))
            .map(|(fi, _)| tree.files[fi].book.as_str())
            .collect();
        if covered.is_empty() {
            continue; // no record stands for it anywhere: `convert_unconverted_globals`
        }
        let mut by_book: BTreeMap<&str, Vec<RowRef>> = BTreeMap::new();
        for (fi, file) in tree.files.iter().enumerate() {
            if file.is_pfs || covered.contains(file.book.as_str()) {
                continue;
            }
            for li in 0..file.lines.len() {
                let row = RowRef { file: fi, line: li + 1 };
                if is_global(tree.row_text(row)) {
                    by_book.entry(file.book.as_str()).or_default().push(row);
                }
            }
        }
        for (book, global_rows) in by_book {
            let rows = carried_rows(tree, &global_rows);
            if !rows.is_empty() {
                out.push((g.clone(), book, rows));
            }
        }
    }
    out
}

/// The `(CATEGORY, KEY)` pairs (upper) the carried global rows grant (`Darkvision`, `Fire Traits`):
/// abilities every character may be handed, which convert even when no inventory unit stands for
/// them (`internal_flag::scan`).
pub fn uncovered_global_grant_targets(tree: &PinnedTree, records: &[super::ctx::RecordRef], grants: &[GlobalGrant]) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    for (_, _, rows) in uncovered_global_rows(tree, records, grants) {
        for (k, v) in rows.iter().flat_map(|(_, tokens)| tokens) {
            if k != "ABILITY" {
                continue;
            }
            let (fields, _) = super::ctx::split_gates(v);
            if fields.len() >= 3 && fields[1].trim().eq_ignore_ascii_case("AUTOMATIC") {
                let category = fields[0].trim().to_ascii_uppercase();
                out.extend(fields.iter().skip(2).map(|t| t.trim().to_ascii_uppercase()).filter(|t| !t.is_empty()).map(|t| (category.clone(), t)));
            }
        }
    }
    out
}

/// The global's rows a book holds when no record of that book stands for the global.
///
/// Pathfinder's `Default` is a record in some books (`core_rulebook:class_feature:default`: the
/// ingest folds every `.MOD` row of its own book into it) but not in others: Core Essentials holds
/// the base row and the `.MOD` rows that DEFINE each `<Energy>ResistanceBonus` and grant
/// `Resistance to <Energy>` once it reaches 1 (`ce_abilities_race.lst:9,41-45`). Those rows were
/// dropped, so a tiefling's fiendish resistance raised a variable no held record declared and the
/// resistance was never held. Each such book's grant rows and the variables they read ([`carried_rows`],
/// outside `_pfs/`, file order) convert, through the one record converter, as one always-held
/// record `<book>:ability:<name>`: its variable declarations are the base state, as for
/// [`convert_unconverted_globals`], and its `ABILITY:` grants are kept, each gated as written. The
/// global's other rows there are not carried. A global no record stands for in any book is
/// skipped: it is [`convert_unconverted_globals`]'s.
pub fn convert_uncovered_global_rows(tree: &PinnedTree, index: &CorpusIndex, grants: &[GlobalGrant]) -> Vec<GlobalBookkeeping> {
    use codex::rules_core::sheet_rule::{Applies, SheetValue};
    use super::closure::{ClosureRow, ClosureRowKind};

    let mut out = Vec::new();
    for (g, book, mut rows) in uncovered_global_rows(tree, &index.records, grants) {
        {
            // The base row first (PCGen order: base -> `.MOD`s), then file order.
            rows.sort_by_key(|(r, _)| (row_identity(tree.row_text(*r)).shape != RowShape::Plain, *r));
            let first = rows[0].0;
            let name = global_name(tree.row_text(first));
            let file = &tree.files[first.file];
            let record = super::ctx::RecordRef {
                id: format!("{book}:ability:{}", super::ctx::slug(&name)),
                book: book.to_string(),
                kind: "ability".into(),
                name: name.clone(),
                key: name.clone(),
                category: g.category.clone(),
                type_facet: String::new(),
                rel_path: file.rel_path.clone(),
                line: first.line,
                shipped_tokens: None,
                prerequisites: Vec::new(),
                copy_base_key: None,
                license_pi: false,
                pi_fields: Vec::new(),
                description: None,
                class_name: None,
                class_selection_of: None,
                joined: true,
            };
            let closure = super::closure::Closure {
                rows: rows
                    .iter()
                    .enumerate()
                    .map(|(i, (r, tokens))| ClosureRow {
                        cite: tree.cite(*r),
                        row: Some(*r),
                        tokens: tokens.clone(),
                        kind: if i == 0 { ClosureRowKind::Base } else { ClosureRowKind::Mod },
                        level_gate: None,
                    })
                    .collect(),
                own_rows: rows.iter().map(|(r, _)| *r).collect(),
                overlay: None,
            };
            let converted = super::convert::convert_record(tree, index, &record, &closure);
            let Some(principal) = converted.rules.first() else { continue };
            let mut rule = principal.clone();
            rule.id = record.id.clone();
            rule.label = name;
            rule.value = SheetValue::Text;
            rule.also = Vec::new();
            rule.prose = Vec::new();
            rule.applies = Applies::Always;
            rule.target = None;
            rule.bonus_type = None;
            rule.print = false;
            rule.granted_by = Vec::new();
            rule.offers = None;
            rule.grants = Vec::new();
            rule.always_held = true;
            rule.provenance.closure_rows = closure.rows.iter().map(|r| r.cite.clone()).collect();
            out.push(GlobalBookkeeping { grant: g.clone(), rule, converted });
        }
    }
    out
}

/// The rows of one book's global that convert, each with the tokens it carries. A **grant row**
/// holds only `DEFINE` and `ABILITY` tokens, and each grant is gated on a variable the global
/// DEFINEs in this book (`ce_abilities_race.lst:42`: `DEFINE:ColdResistanceBonus|0`, `ABILITY:Special
/// Ability|AUTOMATIC|Resistance to Cold|PREVARGTEQ:ColdResistanceBonus,1`; `:32`, `Darkvision` once
/// `DarkvisionRange`, DEFINEd on `:59`, reaches 1) or on the race (`:1660`, `Fire Traits` for the
/// `Fire` subtype): the ability a counter or the creature hands out. Any other row carries only its
/// `DEFINE`s of the variables a grant row reads that no grant row DEFINEs (`:59` also DEFINEs
/// `PoisonSaveDC`, which no grant reads, and raises it by a `BONUS:VAR`; neither is carried). Every other row (bookkeeping a record of the variable's own already declares,
/// an ungated grant, a `TEMPLATE:`) is not carried.
fn carried_rows(tree: &PinnedTree, rows: &[RowRef]) -> Vec<(RowRef, Vec<(String, String)>)> {
    let tokens_of = |r: &RowRef| tokenize_row(tree.row_text(*r)).1;
    let define_name = |v: &str| v.split('|').next().unwrap_or("").trim().to_ascii_uppercase();
    let defined: BTreeSet<String> =
        rows.iter().flat_map(|r| tokens_of(r)).filter(|(k, _)| k == "DEFINE").map(|(_, v)| define_name(&v)).collect();
    let read_vars = |grant: &str| -> Vec<String> {
        grant
            .split("PREVAR")
            .skip(1)
            .map(|rest| rest.split_once(':').map(|(_, n)| n).unwrap_or("").split([',', '|', ']']).next().unwrap_or("").trim().to_ascii_uppercase())
            .collect()
    };
    let gated = |grant: &str| grant.contains("|PRERACE:") || read_vars(grant).iter().any(|v| defined.contains(v));
    let mut out = Vec::new();
    let mut read: BTreeSet<String> = BTreeSet::new();
    let mut grant_defines: BTreeSet<String> = BTreeSet::new();
    for r in rows {
        let tokens = tokens_of(r);
        let grants: Vec<&String> = tokens.iter().filter(|(k, _)| k == "ABILITY").map(|(_, v)| v).collect();
        if !grants.is_empty() && tokens.iter().all(|(k, _)| k == "DEFINE" || k == "ABILITY") && grants.iter().all(|g| gated(g)) {
            read.extend(grants.iter().flat_map(|g| read_vars(g)));
            grant_defines.extend(tokens.iter().filter(|(k, _)| k == "DEFINE").map(|(_, v)| define_name(v)));
            out.push((*r, tokens));
        }
    }
    for r in rows {
        let tokens = tokens_of(r);
        let kept: Vec<(String, String)> = tokens
            .into_iter()
            .filter(|(k, v)| k == "DEFINE" && read.contains(&define_name(v)) && !grant_defines.contains(&define_name(v)))
            .collect();
        if !kept.is_empty() {
            out.push((*r, kept));
        }
    }
    out
}

/// A global row's object name: the plain row's first field, or the `.MOD` row's target
/// (`CATEGORY=Internal|Default.MOD` -> `Default`).
fn global_name(text: &str) -> String {
    let first = tokenize_row(text).0;
    let first = first.trim();
    let target = first.rsplit('|').next().unwrap_or(first);
    target.strip_suffix(".MOD").unwrap_or(target).trim().to_string()
}

/// SD-37 E4.2: whether variable `name` is DEFINEd only on always-held global objects that NO
/// converted record stands for (`unconverted`, the grants [`mark_always_held`] could not mark),
/// and only at `0`.
///
/// Starfinder's global `Default` ability (`scr__stats.lst:4`, `ABILITY:Internal|AUTOMATIC|Default`)
/// is a `CATEGORY:Internal` helper no inventory unit stands for, so it has no record to mark
/// `always_held`, and every bookkeeping variable it DEFINEs (`CATEGORY=Internal|Default.MOD
/// DEFINE:CS_First_Culture|0`, `scr_abilities.lst:104`; `DEFINE:MysticChannelSkillBonus|0`, :73)
/// came out with no declarer -- which the variable fold reads as 0 whatever the character holds.
/// A variable every character holds at 0 folds exactly like one declared by each of its
/// contributors: 0 until a held contributor adds to it, then the fold of the held contributions.
/// The caller writes `declared_by` that way; a non-zero DEFINE, or a DEFINE anywhere else, keeps
/// the variable undeclared.
pub fn defined_at_zero_only_on(tree: &PinnedTree, name: &str, unconverted: &[GlobalGrant]) -> bool {
    let Some(rows) = tree.define_index.get(&name.trim().to_ascii_uppercase()) else { return false };
    !rows.is_empty()
        && rows.iter().all(|row| {
            if tree.files[row.file].is_pfs {
                return false;
            }
            let text = tree.row_text(*row);
            let id = row_identity(text);
            let on_global = unconverted.iter().any(|g| g.category == id.category && g.key == id.key);
            let zero = tokenize_row(text).1.iter().filter(|(k, _)| k == "DEFINE").any(|(_, v)| {
                v.split_once('|').is_some_and(|(n, value)| n.trim().eq_ignore_ascii_case(name.trim()) && value.trim() == "0")
            });
            on_global && zero
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_unconditional_automatic_grant_is_global() {
        assert_eq!(unconditional_automatic_targets("Internal|AUTOMATIC|Default"), vec![("INTERNAL".into(), "DEFAULT".into())]);
        assert!(unconditional_automatic_targets("Internal|AUTOMATIC|Default|PRERACE:1,Elf").is_empty());
        assert!(unconditional_automatic_targets("Internal|AUTOMATIC|Default|!PREVARGT:X,0").is_empty());
        assert!(unconditional_automatic_targets("Special Ability|VIRTUAL|Darkvision").is_empty());
        assert!(unconditional_automatic_targets("1,CATEGORY=Special Ability,TYPE.Racial Vision").is_empty());
        assert!(unconditional_automatic_targets("Internal|AUTOMATIC|TYPE=Something").is_empty());
    }

    fn record_at(id: &str, rel_path: &str, line: usize) -> super::super::ctx::RecordRef {
        super::super::ctx::RecordRef {
            id: id.into(),
            book: "test".into(),
            kind: "class_feature".into(),
            name: "Default".into(),
            key: "Default".into(),
            category: String::new(),
            type_facet: String::new(),
            rel_path: rel_path.into(),
            line,
            shipped_tokens: None,
            prerequisites: Vec::new(),
            copy_base_key: None,
            license_pi: false,
            pi_fields: Vec::new(),
            description: None,
            class_name: None,
            class_selection_of: None,
            joined: true,
        }
    }

    /// `ce_abilities_race.lst:42`: the global `Default`'s threshold-grant row in a book no record
    /// of `Default` stands for converts as one always-held record, whose `ABILITY:` grant hands
    /// `Resistance to Cold` to whoever's `ColdResistanceBonus` reaches 1, and which declares that
    /// variable for every character. A race-subtype grant is carried too (its own test below); the
    /// base row and a bookkeeping row are not; a book with a `Default` record of its own (its rows
    /// fold into that record) is not converted again.
    #[test]
    fn a_global_row_no_record_stands_for_converts_with_its_grants_and_declarations() {
        use super::super::closure::tests::tree_from_lines;
        use codex::rules_core::sheet_rule::{Applies, Granter};
        let mut tree = tree_from_lines(vec![
            (
                "x/ce_abilities_race.lst",
                vec![
                    "Default\tCATEGORY:Internal\tDEFINE:FastHealingRate|0",
                    "CATEGORY=Internal|Default.MOD\tDEFINE:ColdResistanceBonus|0\tABILITY:Special Ability|AUTOMATIC|Resistance to Cold|PREVARGTEQ:ColdResistanceBonus,1",
                    "Resistance to Cold\tCATEGORY:Special Ability",
                    "CATEGORY=Internal|Default.MOD\tABILITY:Special Ability|AUTOMATIC|Elf Traits|PRERACE:1,RACESUBTYPE=Elf",
                    "CATEGORY=Internal|Default.MOD\tDEFINE:UseAutoReach|0\tBONUS:VAR|UseAutoReach|1",
                ],
            ),
            ("y/cr_abilities_class.lst", vec!["CATEGORY=Internal|Default.MOD\tDEFINE:Pool_Rage_Power|0"]),
        ]);
        tree.files[0].book = "core_essentials".into();
        tree.files[1].book = "core_rulebook".into();
        let mut index = CorpusIndex::default();
        index.by_cat_key.insert(("SPECIAL ABILITY".into(), "RESISTANCE TO COLD".into()), "bestiary:race_trait:resistance_to_cold".into());
        index.records.push(record_at("core_rulebook:class_feature:default", "y/cr_abilities_class.lst", 1));
        let grants = vec![GlobalGrant { category: "INTERNAL".into(), key: "DEFAULT".into(), cite: "x/ce__stats.lst:4".into() }];

        let out = convert_uncovered_global_rows(&tree, &index, &grants);

        let ids: Vec<&str> = out.iter().map(|g| g.rule.id.as_str()).collect();
        assert_eq!(ids, ["core_essentials:ability:default"]);
        let g = &out[0];
        assert!(g.rule.always_held && !g.rule.print);
        assert_eq!(g.rule.provenance.closure_rows, ["x/ce_abilities_race.lst:2", "x/ce_abilities_race.lst:4"], "the threshold-grant row and the subtype grant");
        let grants_out: Vec<(&str, &Granter, bool)> =
            g.converted.grants_out.iter().map(|(t, gr)| (t.as_str(), &gr.by, gr.when == Applies::Always)).collect();
        assert_eq!(grants_out, [("bestiary:race_trait:resistance_to_cold", &Granter::Rule("core_essentials:ability:default".into()), false)]);
        let mut declared: Vec<&str> = g.converted.var_declares.iter().map(|(_, n)| n.as_str()).collect();
        declared.sort();
        assert_eq!(declared, ["COLDRESISTANCEBONUS"]);
    }

    /// `ce_abilities_race.lst:32` and `:1660`: a grant on a variable another row of the global
    /// DEFINEs (`:59`, `DEFINE:DarkvisionRange|0`, beside variables no grant reads and a `BONUS:VAR`) and
    /// a grant on a race subtype are carried; of `:59` only the variable a carried grant reads is.
    /// A bookkeeping row (`DEFINE` with `BONUS:VAR`) and an ungated grant are not carried.
    #[test]
    fn a_global_grant_on_another_rows_variable_or_on_a_race_subtype_is_carried() {
        use super::super::closure::tests::tree_from_lines;
        use codex::rules_core::sheet_rule::{Applies, Granter, Holdable};
        let mut tree = tree_from_lines(vec![
            (
            "x/ce_abilities_race.lst",
            vec![
                "Default\tCATEGORY:Internal",
                "CATEGORY=Internal|Default.MOD\tABILITY:Special Ability|AUTOMATIC|Darkvision|PREVARGTEQ:DarkvisionRange,1",
                "CATEGORY=Internal|Default.MOD\tDEFINE:PoisonSaveDC|0\tDEFINE:DarkvisionRange|0\tBONUS:VAR|PoisonSaveDC|10+CON",
                "CATEGORY=Internal|Default.MOD\tABILITY:Special Ability|AUTOMATIC|Fire Traits|PRERACE:1,RACESUBTYPE=Fire|PRECHARACTERTYPE:1,NPC,Monster",
                "CATEGORY=Internal|Default.MOD\tDEFINE:UseAutoReach|0\tBONUS:VAR|UseAutoReach|1",
                "CATEGORY=Internal|Default.MOD\tABILITY:Special Ability|AUTOMATIC|Darkvision",
                "Darkvision\tCATEGORY:Special Ability\tDEFINE:DarkvisionRange|0",
                "Fire Traits\tCATEGORY:Special Ability\tVISIBLE:NO",
            ],
            ),
            ("y/cr_abilities_class.lst", vec!["CATEGORY=Internal|Default.MOD\tDEFINE:Pool_Rage_Power|0"]),
        ]);
        tree.files[0].book = "core_essentials".into();
        tree.files[1].book = "core_rulebook".into();
        let mut index = CorpusIndex::default();
        index.by_cat_key.insert(("SPECIAL ABILITY".into(), "DARKVISION".into()), "core_essentials:internal_flag:darkvision".into());
        index.by_cat_key.insert(("SPECIAL ABILITY".into(), "FIRE TRAITS".into()), "core_essentials:internal_flag:fire_traits".into());
        index.records.push(record_at("core_rulebook:class_feature:default", "y/cr_abilities_class.lst", 1));
        let grants = vec![GlobalGrant { category: "INTERNAL".into(), key: "DEFAULT".into(), cite: "x/ce__stats.lst:4".into() }];

        let out = convert_uncovered_global_rows(&tree, &index, &grants);

        let g = &out[0];
        assert_eq!(
            g.rule.provenance.closure_rows,
            ["x/ce_abilities_race.lst:2", "x/ce_abilities_race.lst:3", "x/ce_abilities_race.lst:4"],
            "the two gated grants and the row that DEFINEs the variable one reads"
        );
        let grants_out: Vec<(&str, &Granter, &Applies)> = g.converted.grants_out.iter().map(|(t, gr)| (t.as_str(), &gr.by, &gr.when)).collect();
        let by = Granter::Rule("core_essentials:ability:default".into());
        assert_eq!(grants_out.len(), 2, "{grants_out:?}");
        assert_eq!((grants_out[0].0, grants_out[0].1), ("core_essentials:internal_flag:darkvision", &by));
        assert_eq!(grants_out[1], ("core_essentials:internal_flag:fire_traits", &by, &Applies::Holds { what: Holdable::RaceSubtype("Fire".into()), count: 1 }));
        let mut declared: Vec<&str> = g.converted.var_declares.iter().map(|(_, n)| n.as_str()).collect();
        declared.sort();
        assert_eq!(declared, ["DARKVISIONRANGE"], "only the variable a carried grant reads");
    }
}
