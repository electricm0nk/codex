//! A bare `CATEGORY:Internal` row that an automatic grant names, converted as one rule.
//!
//! # The oracle
//!
//! - `um_abilities_class.lst:426` `Allow Vows <tab> CATEGORY:Internal`: a row that carries nothing
//!   but its name. `um_classes.lst:38` `CLASS:Monk.MOD ABILITY:Internal|AUTOMATIC|Allow Vows`
//!   hands it to every monk, and the Vow Monk archetype (`:427`) is gated on it
//!   (`PREABILITY:1,CATEGORY=Internal,Allow Vows`). Holding the row is the whole of its meaning.
//!
//! # The rule
//!
//! A **flag row** is an ability-family row outside `_pfs/`, a plain row (not `.MOD`/`.COPY=`),
//! whose `CATEGORY:` is `Internal`, whose every token -- on the row and on every `.MOD` row
//! targeting its key -- is identity or display (`CATEGORY`, `KEY`, `TYPE`, `VISIBLE`,
//! `OUTPUTNAME`, `SORTKEY`, `NAMEISPI`, `DESCISPI`, `SOURCE*`), that some row's
//! `ABILITY:Internal|AUTOMATIC|<name or key>` names, and that NO inventory unit stands for (no
//! unit owns the row, and no unit or earlier-registered option answers its `(Internal, KEY)` /
//! `(Internal, name)` pair).
//!
//! Each converts, through the SAME `convert_record` every record goes through, as ONE rule
//! `<book>:internal_flag:<name slug>` -- a sheet rule, never an inventory unit (its own kind, as
//! `pool_option` and `companion_mod` are). Its pairs are registered in the index BEFORE any record
//! converts, so the automatic grant resolves to a grant edge onto it and a gate naming it to
//! `Holds(Rule(<it>))`, instead of an unresolved reference. No inventory unit is added.
//!
//! Named, never guessed (`_defects/internal-flag-*.json`): two flag rows whose ids collide
//! (`internal-flag-id-collision`: the later is named and not converted), and a flag `X` another
//! `Internal` row `X (Y)` extends (`internal-flag-extended-by-another-row`: a reference to `X (Y)`
//! would otherwise resolve as `X` with option `Y`).

use std::collections::{BTreeMap, BTreeSet};

use super::closure::{row_identity, tokenize_row, Closure, FileFamily, PinnedTree, RowRef, RowShape};
use super::ctx::{slug, split_gates, RecordRef};
use codex::rules_core::sheet_rule::RuleId;

const INTERNAL: &str = "INTERNAL";

/// The kind directory (and rule-id kind) a converted flag row is written under.
pub const INTERNAL_FLAG_KIND: &str = "internal_flag";

/// One flag row (module doc).
#[derive(Debug, Clone)]
pub struct InternalFlagDecl {
    pub id: RuleId,
    pub row: RowRef,
    pub book: String,
    pub rel_path: String,
    /// `KEY` (or the name), upper-cased.
    pub key: String,
    pub name: String,
    pub closure: Closure,
}

impl InternalFlagDecl {
    /// The record the row converts as (`convert_record`'s input).
    pub fn record(&self) -> RecordRef {
        RecordRef {
            id: self.id.clone(),
            book: self.book.clone(),
            kind: INTERNAL_FLAG_KIND.into(),
            name: self.name.clone(),
            key: self.key.clone(),
            category: "Internal".into(),
            type_facet: String::new(),
            rel_path: self.rel_path.clone(),
            line: self.row.line,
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
}

/// Whether a token is identity or display only (module doc list).
fn is_identity(head: &str) -> bool {
    let h = head.trim().to_ascii_uppercase();
    h.starts_with("SOURCE") || matches!(h.as_str(), "CATEGORY" | "KEY" | "TYPE" | "VISIBLE" | "OUTPUTNAME" | "SORTKEY" | "NAMEISPI" | "DESCISPI")
}

/// The `Internal` targets (upper) an `ABILITY:Internal|AUTOMATIC|...` token names, on any row
/// outside `_pfs/` whose file `of` accepts.
fn automatic_internal_targets(tree: &PinnedTree, of: impl Fn(FileFamily) -> bool) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for file in tree.files.iter().filter(|f| !f.is_pfs && of(f.family)) {
        for raw in &file.lines {
            if raw.trim_start().starts_with('#') {
                continue;
            }
            for (k, v) in tokenize_row(raw).1 {
                if k.trim() != "ABILITY" {
                    continue;
                }
                let (fields, _) = split_gates(&v);
                if fields.len() < 3 || !fields[0].trim().eq_ignore_ascii_case("Internal") || !fields[1].trim().eq_ignore_ascii_case("AUTOMATIC") {
                    continue;
                }
                out.extend(fields.iter().skip(2).map(|t| t.trim().to_ascii_uppercase()).filter(|t| !t.is_empty()));
            }
        }
    }
    out
}

/// Every flag row of the tree (module doc), with the defects named. `owned(row)` says whether a
/// unit owns the row; `answered(cat, key_or_name)` whether a unit or an earlier option answers
/// the pair.
pub fn scan(tree: &PinnedTree, owned: &dyn Fn(RowRef) -> bool, answered: &dyn Fn(&str, &str) -> bool) -> (Vec<InternalFlagDecl>, BTreeMap<String, Vec<String>>) {
    let named = automatic_internal_targets(tree, |_| true);
    // A creature's racial-traits row (`b1_races.lst:136`, the gold dragon's
    // `ABILITY:Internal|AUTOMATIC|Racial Traits ~ Gold Dragon`): named by a race-file row, it converts
    // with every token it carries (its `BONUS:PCLEVEL`, its variables), not only when bare.
    let racial = automatic_internal_targets(tree, |family| family == FileFamily::Race);
    // Every `Internal` row name (upper): a flag `X` that another row `X (Y)` extends is not converted, since a
    // reference to the unconverted `X (Y)` would then resolve as `X` with option `Y` (`b3_abilities_race.lst:278-279`:
    // `Racial Traits ~ Vulture`, and `Racial Traits ~ Vulture (Giant)`, which carries a grant).
    let internal_names: BTreeSet<String> = tree
        .files
        .iter()
        .filter(|f| !f.is_pfs && f.family == FileFamily::Ability)
        .flat_map(|f| f.lines.iter())
        .filter(|raw| row_identity(raw).category == INTERNAL)
        .map(|raw| tokenize_row(raw).0.trim().to_ascii_uppercase())
        .collect();
    let mut out = Vec::new();
    let mut defects: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut seen: BTreeMap<RuleId, String> = BTreeMap::new();
    for (fi, file) in tree.files.iter().enumerate() {
        if file.is_pfs || file.family != FileFamily::Ability {
            continue;
        }
        for (li, raw) in file.lines.iter().enumerate() {
            let row = RowRef { file: fi, line: li + 1 };
            let ident = row_identity(raw);
            if ident.shape != RowShape::Plain || ident.category != INTERNAL {
                continue;
            }
            let (head, tokens) = tokenize_row(raw);
            let name = head.trim().to_string();
            let upper = name.to_ascii_uppercase();
            if !named.contains(&ident.key) && !named.contains(&upper) {
                continue;
            }
            if owned(row) || answered(INTERNAL, &ident.key) || answered(INTERNAL, &upper) {
                continue;
            }
            let mods = tree.mods_for(FileFamily::Ability, INTERNAL, &ident.key);
            let bare = tokens.iter().all(|(k, _)| is_identity(k))
                && mods.iter().all(|m| tokenize_row(tree.row_text(*m)).1.iter().all(|(k, _)| is_identity(k)));
            if !bare && !racial.contains(&ident.key) && !racial.contains(&upper) {
                continue;
            }
            let cite = tree.cite(row);
            if internal_names.range(format!("{upper} (")..).next().is_some_and(|n| n.starts_with(&format!("{upper} ("))) {
                defects.entry("internal-flag-extended-by-another-row".into()).or_default().push(format!("{name} ({cite})"));
                continue;
            }
            let id = format!("{}:{INTERNAL_FLAG_KIND}:{}", file.book, slug(&name));
            if let Some(first) = seen.get(&id) {
                defects.entry("internal-flag-id-collision".into()).or_default().push(format!("{id}: {cite} (first {first})"));
                continue;
            }
            seen.insert(id.clone(), cite);
            let closure = tree.closure(&file.rel_path, row.line, None, "", "", None);
            out.push(InternalFlagDecl { id, row, book: file.book.clone(), rel_path: file.rel_path.clone(), key: ident.key.clone(), name, closure });
        }
    }
    (out, defects)
}


#[cfg(test)]
mod tests {
    use super::super::closure::tests::tree_from_lines;
    use super::*;

    /// A bare flag row converts wherever an automatic grant names it; a row that carries effects
    /// converts only when a race-file row names it (a creature's racial traits, `b1_races.lst:136`
    /// and `b1_abilities_race.lst:484`), never when a class names it.
    #[test]
    fn a_creatures_racial_traits_row_converts_with_its_tokens() {
        let tree = tree_from_lines(vec![
            ("x/b1_races.lst", vec!["Dragon (Gold)\tABILITY:Internal|AUTOMATIC|Racial Traits ~ Gold Dragon"]),
            ("x/cr_classes.lst", vec!["CLASS:Monk\tABILITY:Internal|AUTOMATIC|Allow Vows|Class Rider"]),
            (
                "x/b1_abilities_race.lst",
                vec![
                    "Racial Traits ~ Gold Dragon\tCATEGORY:Internal\tBONUS:PCLEVEL|Sorcerer/Cleric (Arcane)|(DragonAgeCategory-3)*2|PREVARGTEQ:DragonAgeCategory,4",
                    "Allow Vows\tCATEGORY:Internal",
                    "Class Rider\tCATEGORY:Internal\tBONUS:SKILL|Climb|2",
                ],
            ),
        ]);
        let (flags, defects) = scan(&tree, &|_| false, &|_, _| false);
        let names: Vec<&str> = flags.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["Racial Traits ~ Gold Dragon", "Allow Vows"], "{defects:?}");
    }
}
