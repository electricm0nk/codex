//! The converter's INPUT: the pinned source tree read as rows, with the corrected closure
//! indexes (`SYNTHESIS.md` §C4, `blockers.md` B2/B5/B7/B9, `decisions.md` §15 R3).
//!
//! This is the tool side. It reads `.lst` rows from `$PCGEN_CORPUS_ROOT` (the pinned checkout,
//! `scripts/pcgen-oracle-pin.env`) and answers four questions for the converter:
//!
//! 1. **What rows make up one record's closure** -- the base row (by `source.path:line`), the
//!    plain base a `.COPY=` row inherits from (resolved corpus-wide), every `.MOD` row targeting
//!    the record's KEY (matched on (file family, CATEGORY, KEY-else-name), corpus-wide, with every
//!    file under a `_pfs/` directory skipped -- B9), and for a class the whole `CLASS:X` row set
//!    plus its numbered level lines (B5).
//! 2. **Who declares / contributes to a variable name**, case-insensitively, over every row in
//!    the tree -- including rows the corpus never ingested (B2).
//! 3. **The row for a record with no shipped token list** (B7): the base row read directly.
//! 4. **Which file family a row lives in**, by basename, so `.MOD` rows attach only to a record
//!    of the same object family.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use codex::rules_core::game_system::{BookRegistry, GameSystem};

use crate::pcgen_import::system_books;

/// The corpus subtree whose child directories are a system's books, relative to
/// `PCGEN_CORPUS_ROOT`, per game system (SD-37 E1.3). Pathfinder 1e: every core PF1 book lives
/// under `pathfinder/paizo/roleplaying_game`. A system registers exactly one subtree; one with
/// none registered is refused by [`PinnedTree::load_for`] (Starfinder's include structure is
/// registered by the card that converts it). Which books are read is the one table,
/// [`system_books::BOOK_DIRS`]; a child of this subtree that is not a row is not read.
pub const BOOKS_RELATIVE: BookRegistry<&str> = BookRegistry::pathfinder_only(&["pathfinder/paizo/roleplaying_game"]);

/// Resolve the pinned corpus root: `$PCGEN_CORPUS_ROOT`, else `$HOME/workspace/repos/pcgen/data`.
pub fn corpus_root() -> PathBuf {
    match std::env::var("PCGEN_CORPUS_ROOT") {
        Ok(configured) => PathBuf::from(configured),
        Err(_) => {
            let home = std::env::var("HOME").expect("HOME must be set to locate the pinned corpus checkout");
            PathBuf::from(home).join("workspace/repos/pcgen/data")
        }
    }
}

/// Where [`CORRECTION_ROWS`] sit in the tree. No file of the PCGen checkout has this name, so a
/// converted record that cites it says that the row is Codex's own.
pub const CORRECTIONS_FILE: &str = "codex_corrections/acg_abilities_class.lst";
const CORRECTIONS_BOOK: &str = "advanced_class_guide";

/// Rows a book's rule states and the PCGen data does not. They are read as one more file of the
/// book, before the indexes are built, so a variable, a tag or a `.MOD` they state is found as any
/// other row's is. A plain row here is no inventory unit: it converts with the record whose
/// `ABILITY:` token names it (`convert::correction_rules`).
///
/// The sleuth's luck (`acg_abilities_class.lst:3329`, words only): luck points equal the Charisma
/// modifier, at least 1. They print as grit and panache do: a line of their own, or a share of the
/// combined line (`:4131`) when two or more of the three pools are held.
const CORRECTION_ROWS: &[&str] = &[
    "CATEGORY=Special Ability|Sleuth ~ Sleuth's Luck.MOD\tTYPE:GritShared\tDEFINE:LuckPoints|0\tBONUS:VAR|LuckPoints|max(1,CHA)\tABILITY:Special Ability|AUTOMATIC|Display Luck Points|!PREABILITY:2,CATEGORY=Special Ability,TYPE.GritShared",
    "CATEGORY=Special Ability|Display Combined Grit Panache Luck.MOD\tBONUS:VAR|GritPanacheLuckPoints|LuckPoints",
    "Luck\tKEY:Display Luck Points\tCATEGORY:Special Ability\tASPECT:CheckType|Points\tASPECT:CheckCount|%1|LuckPoints",
];

pub(super) fn correction_file() -> LstFile {
    LstFile {
        rel_path: CORRECTIONS_FILE.to_string(),
        book: CORRECTIONS_BOOK.to_string(),
        family: file_family(CORRECTIONS_FILE),
        is_pfs: false,
        lines: CORRECTION_ROWS.iter().map(|row| row.to_string()).collect(),
    }
}

/// One `.lst` file, held as lines.
pub struct LstFile {
    /// Path relative to the corpus root, forward slashes (`pathfinder/paizo/.../cr_feats.lst`).
    pub rel_path: String,
    pub book: String,
    pub family: FileFamily,
    pub is_pfs: bool,
    pub lines: Vec<String>,
}

/// The object family a `.lst` file declares, by basename (the same filename rule every other
/// corpus instrument uses; `field-name-is-not-field-meaning`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FileFamily {
    /// Abilities, class features, race traits, companions, feats: one namespace keyed by CATEGORY.
    Ability,
    Class,
    Equipment,
    EquipmentModifier,
    Spell,
    Race,
    Template,
    Domain,
    Deity,
    Skill,
    Language,
    Kit,
    Companion,
    Other,
}

pub fn file_family(rel_path: &str) -> FileFamily {
    let base = rel_path.rsplit('/').next().unwrap_or(rel_path).to_ascii_lowercase();
    if base.contains("abilit") || base.contains("feat") {
        FileFamily::Ability
    } else if base.contains("class") {
        FileFamily::Class
    } else if base.contains("equipmod") {
        FileFamily::EquipmentModifier
    } else if base.contains("equip") {
        FileFamily::Equipment
    } else if base.contains("spell") || base.contains("power") {
        FileFamily::Spell
    } else if base.contains("race") || base.contains("bestiary") || base.contains("monster") {
        FileFamily::Race
    } else if base.contains("template") {
        FileFamily::Template
    } else if base.contains("domain") {
        FileFamily::Domain
    } else if base.contains("deit") {
        FileFamily::Deity
    } else if base.contains("skill") {
        FileFamily::Skill
    } else if base.contains("lang") {
        FileFamily::Language
    } else if base.contains("kit") {
        FileFamily::Kit
    } else if base.contains("companion") || base.contains("familiar") {
        FileFamily::Companion
    } else {
        FileFamily::Other
    }
}

/// A row citation: file index into [`PinnedTree::files`] + 1-based line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowRef {
    pub file: usize,
    pub line: usize,
}

/// A numbered class level line: `<level>\t<tokens...>` under a `CLASS:` row.
#[derive(Debug, Clone)]
pub struct LevelLine {
    pub level: u8,
    pub row: RowRef,
}

/// The pinned tree with its indexes.
pub struct PinnedTree {
    /// The game system this tree's books belong to (SD-37 E1.3); keys the per-system book
    /// registries the converter consults (e.g. `reprint::VARIANT_LINE_BOOKS`).
    pub system: GameSystem,
    pub root: PathBuf,
    pub book_paths: BTreeMap<String, PathBuf>,
    /// SD-36 F3b2b: book id -> its publication date, the `SOURCEDATE:` header of the book
    /// directory's own `.pcc` file(s) (`YYYY-MM`). A book whose `.pcc` files state no date, or
    /// two different dates, has no entry: its printings are never ordered (the supersession
    /// ruling dates books from the headers, never from memory).
    pub source_dates: BTreeMap<String, String>,
    pub files: Vec<LstFile>,
    /// `(family, CATEGORY upper, KEY-else-name upper)` -> `.MOD` rows targeting it, tree order,
    /// `_pfs/` files excluded (B9 / R3).
    pub mod_index: BTreeMap<(FileFamily, String, String), Vec<RowRef>>,
    /// `(family, KEY-else-name upper)` -> the PLAIN row declaring it (first wins), for `.COPY=` bases.
    pub base_index: BTreeMap<(FileFamily, String), RowRef>,
    /// `(family, CATEGORY upper, KEY-else-name upper)` -> the plain row, for reference resolution
    /// of names the corpus does not hold.
    pub keyed_index: BTreeMap<(FileFamily, String, String), RowRef>,
    /// Variable NAME (upper) -> every row carrying `DEFINE:<name>|...`.
    pub define_index: BTreeMap<String, Vec<RowRef>>,
    /// Variable NAME (upper) -> every row carrying `BONUS:VAR|<name>|...` (including level lines).
    pub bonus_var_index: BTreeMap<String, Vec<RowRef>>,
    /// Class NAME (upper) -> every `CLASS:<name>` row (continuation rows included), tree order.
    pub class_rows: BTreeMap<String, Vec<RowRef>>,
    /// Class NAME (upper) -> its numbered level lines.
    pub level_lines: BTreeMap<String, Vec<LevelLine>>,
    /// Fact NAME (upper) -> `(value, row)` for every `FACT:<name>|<value>` token.
    pub fact_index: BTreeMap<String, Vec<(String, RowRef)>>,
    /// `_pfs/` files: every `(family, CATEGORY, KEY)` whose BASE row sits in an overlay file.
    pub pfs_base_keys: BTreeSet<(FileFamily, String, String)>,
    /// `_pfs/` files: KEY-else-name (upper) -> the overlay `.MOD` rows targeting it. A corpus record
    /// whose shipped tokens absorbed such a row has them taken out again ([`Self::strip_overlay_mod_tokens`]).
    pub pfs_mod_index: BTreeMap<String, Vec<RowRef>>,
    /// Child `ABILITYCATEGORY` name (upper) -> its declared parent `CATEGORY` (upper), for every
    /// `ABILITYCATEGORY:<name>...CATEGORY:<parent>...` row in the tree whose parent differs from
    /// its own name (a category that names itself under its own `CATEGORY:` token, e.g. `Special
    /// Ability`, is not a child of anything). `_pfs/` overlay rows are excluded, same as
    /// `define_index`/`bonus_var_index`.
    ///
    /// A child name declared with two DIFFERENT parents anywhere in the tree is left OUT of this
    /// map entirely -- [`super::ctx::resolve_rule_in`]'s parent retry must never guess between
    /// them, so an ambiguous child category resolves exactly like one with no known parent (a
    /// miss, which reaches `resolve_holdable_rule`'s own defect row, same as today).
    pub ability_category_parent: BTreeMap<String, String>,
    /// SD-36 F1c-3 (D6): a child `ABILITYCATEGORY`'s member filter -- name (upper) ->
    /// `TYPE:` tags, for every child category in [`Self::ability_category_parent`] that selects
    /// its members by `TYPE:` and names no explicit `ABILITYLIST:`. A name declared with two
    /// different tag sets is left out (never guessed), like an ambiguous parent.
    pub ability_category_type: BTreeMap<String, Vec<String>>,
    /// SD-36 F1c-5 (D8): a category's `POOL:` variable -- category name (upper) -> (the `POOL:`
    /// value upper, the declaring row), for every `ABILITYCATEGORY:` row carrying one. PCGen sizes
    /// the category's pool by that formula (`apg_abilitycategories.lst:267`
    /// `POOL:Pool_Summoner_Class_Selection`). A name declared with two different `POOL:` values is
    /// left out (never guessed).
    pub ability_category_pool: BTreeMap<String, (String, RowRef)>,
    /// SD-37 E3.4: a system whose game mode splits armour class (Starfinder's EAC and KAC) --
    /// split name (`EAC`, `KAC`) -> the bonus types its `ACTYPE:<split>` row removes from the
    /// total (`miscinfo.lst`: `ACTYPE:EAC ADD:TOTAL REMOVE:KAC|KAC_Armor|...`). An `AC` bonus
    /// feeds every split whose removal list does not name its type. Empty for Pathfinder, whose
    /// `AC` is one total.
    pub armor_class_split: BTreeMap<String, BTreeSet<String>>,
    /// The plain rows of books the converter does not convert that a converted book's `.MOD`
    /// rows can modify ([`PinnedTree::mod_target_cite`]); none of them is a row of the tree.
    pub foreign: ForeignRows,
}

/// The plain rows of the books a converted book's `.pcc` requires (`PRECAMPAIGN:...,INCLUDES=`)
/// that are not converted themselves. PCGen loads a support file only beside the book it names,
/// and applies its `.MOD` rows to that book's rows; here they are held only as `.MOD` targets.
#[derive(Default)]
pub struct ForeignRows {
    /// `(family, CATEGORY upper, KEY-else-name upper)` -> `(rel_path, line)` of the plain row (first wins).
    pub keyed: BTreeMap<(FileFamily, String, String), (String, usize)>,
    /// `(rel_path, line)` -> the row's text.
    pub rows: BTreeMap<(String, usize), String>,
}

impl ForeignRows {
    pub fn index(files: impl IntoIterator<Item = LstFile>) -> ForeignRows {
        let mut out = ForeignRows::default();
        for file in files.into_iter().filter(|f| !f.is_pfs) {
            for (li, raw) in file.lines.iter().enumerate() {
                let id = row_identity(raw);
                let slot = (file.family, id.category, id.key);
                if id.shape != RowShape::Plain || out.keyed.contains_key(&slot) {
                    continue;
                }
                let cite = (file.rel_path.clone(), li + 1);
                out.keyed.insert(slot, cite.clone());
                out.rows.insert(cite, raw.clone());
            }
        }
        out
    }
}

/// Every campaign name a `.pcc` text requires: each `INCLUDES=` of a `PRECAMPAIGN:` clause.
fn required_campaigns(pcc: &str) -> Vec<String> {
    pcc.lines()
        .flat_map(|line| line.split(['|', '\t']))
        .filter_map(|clause| clause.trim().strip_prefix("PRECAMPAIGN:"))
        .flat_map(|clause| clause.split(','))
        .filter_map(|part| part.trim().strip_prefix("INCLUDES="))
        .map(|name| name.trim().to_string())
        .collect()
}

/// The name a `.pcc` text declares (`CAMPAIGN:<name>`).
fn campaign_name(pcc: &str) -> Option<String> {
    pcc.lines().find_map(|line| line.split('\t').next()?.trim().strip_prefix("CAMPAIGN:").map(|n| n.trim().to_string()))
}

/// [`ForeignRows`] for `book_paths`: the books their `.pcc` files require, found by the campaign
/// name a `.pcc` under `search` declares (a name two directories declare is never guessed), less
/// the books already in `book_paths`.
fn foreign_rows(root: &Path, search: &Path, book_paths: &BTreeMap<String, PathBuf>) -> ForeignRows {
    let read_pccs = |dir: &Path| -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
        let mut pccs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "pcc")).collect();
        pccs.sort();
        pccs.iter().filter_map(|p| std::fs::read_to_string(p).ok()).collect()
    };
    let required: BTreeSet<String> = book_paths.values().flat_map(|d| read_pccs(d)).flat_map(|t| required_campaigns(&t)).collect();
    let mut pcc_paths = Vec::new();
    walk_files(search, "pcc", &mut pcc_paths);
    let mut dirs_of: BTreeMap<String, BTreeSet<PathBuf>> = BTreeMap::new();
    for p in &pcc_paths {
        if let (Some(name), Some(dir)) = (std::fs::read_to_string(p).ok().as_deref().and_then(campaign_name), p.parent()) {
            dirs_of.entry(name).or_default().insert(dir.to_path_buf());
        }
    }
    let converted: BTreeSet<&PathBuf> = book_paths.values().collect();
    let mut files = Vec::new();
    for name in &required {
        let Some(dirs) = dirs_of.get(name) else { continue };
        let [dir] = dirs.iter().collect::<Vec<_>>()[..] else { continue };
        if converted.contains(dir) {
            continue;
        }
        let book = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let mut paths = Vec::new();
        walk_files(dir, "lst", &mut paths);
        for p in paths {
            if let Ok(text) = std::fs::read_to_string(&p) {
                files.push(LstFile::read(root, &p, &book, &text));
            }
        }
    }
    ForeignRows::index(files)
}

/// Split a raw row into its name field and `(KEY, VALUE)` tokens, tab-separated. A field with
/// no `:` is kept as `(field, "")`. Empty fields (runs of tabs) are dropped.
/// Remove the last contiguous occurrence of `run` (keys and values compared trimmed) from
/// `tokens`; `false` when `run` is empty or absent.
pub fn remove_last_run(tokens: &mut Vec<(String, String)>, run: &[(String, String)]) -> bool {
    let same = |a: &(String, String), b: &(String, String)| a.0.trim() == b.0.trim() && a.1.trim() == b.1.trim();
    if run.is_empty() || run.len() > tokens.len() {
        return false;
    }
    let Some(at) = (0..=tokens.len() - run.len()).rev().find(|&i| tokens[i..i + run.len()].iter().zip(run).all(|(a, b)| same(a, b))) else {
        return false;
    };
    tokens.drain(at..at + run.len());
    true
}

pub fn tokenize_row(row: &str) -> (String, Vec<(String, String)>) {
    let mut fields = row.trim_end_matches('\r').split('\t').filter(|f| !f.trim().is_empty());
    let name = fields.next().unwrap_or("").trim().to_string();
    let tokens = fields
        .map(|f| {
            let f = f.trim();
            match f.find(':') {
                Some(i) => (f[..i].to_string(), f[i + 1..].to_string()),
                None => (f.to_string(), String::new()),
            }
        })
        .collect();
    (name, tokens)
}

/// The identity a row declares or modifies: `(category, key)` both upper-cased, plus whether it
/// is a `.MOD` row, a `.COPY=` row (with its base identity), or a plain row. A `CLASS:` row's
/// key is the class name; a `CATEGORY=X|Name.MOD` first field carries its category; otherwise
/// the category is the row's own `CATEGORY:` token (empty when absent) and the key is the row's
/// `KEY:` token when present, else the name field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowIdentity {
    pub category: String,
    pub key: String,
    pub shape: RowShape,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowShape {
    Plain,
    Mod,
    /// `.COPY=<base>`: the base identity's key (upper).
    Copy(String),
    /// A numbered class level line.
    LevelLine(u8),
    /// A comment, blank, or `###` line.
    NotARecord,
}

pub fn row_identity(row: &str) -> RowIdentity {
    let trimmed = row.trim_end_matches('\r');
    let first_nonblank = trimmed.trim_start();
    if first_nonblank.is_empty() || first_nonblank.starts_with('#') {
        return RowIdentity { category: String::new(), key: String::new(), shape: RowShape::NotARecord };
    }
    let (name, tokens) = tokenize_row(trimmed);
    if let Some(level) = name.split(|c: char| !c.is_ascii_digit()).next().filter(|s| !s.is_empty())
        && name.chars().all(|c| c.is_ascii_digit())
        && let Ok(l) = level.parse::<u8>()
    {
        return RowIdentity { category: String::new(), key: String::new(), shape: RowShape::LevelLine(l) };
    }
    if name.starts_with("SOURCE") || name.starts_with("LICENSE") {
        return RowIdentity { category: String::new(), key: String::new(), shape: RowShape::NotARecord };
    }
    let mut category = String::new();
    let mut base = name.clone();
    if let Some(rest) = base.strip_prefix("CATEGORY=")
        && let Some((cat, rest)) = rest.split_once('|')
    {
        category = cat.trim().to_ascii_uppercase();
        base = rest.to_string();
    }
    if let Some(rest) = base.strip_prefix("CLASS:") {
        base = rest.to_string();
    }
    let shape;
    if let Some(stripped) = base.strip_suffix(".MOD") {
        base = stripped.to_string();
        shape = RowShape::Mod;
    } else if let Some((b, copy_base)) = base.split_once(".COPY=") {
        let copy_from = copy_base.trim().to_ascii_uppercase();
        base = b.to_string();
        shape = RowShape::Copy(copy_from);
    } else {
        shape = RowShape::Plain;
    }
    if shape != RowShape::Mod && category.is_empty()
        && let Some((_, v)) = tokens.iter().find(|(k, _)| k == "CATEGORY")
    {
        category = v.trim().to_ascii_uppercase();
    }
    // A plain row's key is its KEY: token when present.
    let key = if shape == RowShape::Mod {
        base.trim().to_ascii_uppercase()
    } else if let Some((_, v)) = tokens.iter().find(|(k, _)| k == "KEY") {
        v.trim().to_ascii_uppercase()
    } else {
        base.trim().to_ascii_uppercase()
    };
    RowIdentity { category, key, shape }
}

/// A `.COPY=` row's own tokens are applied **after** the tokens it inherits from the row it
/// copies -- PCGen's own order, the one this module's doc and `closure()`'s own comment already
/// state ("base -> own row -> mods").
///
/// SD-35 `AT-35-E6-003` cycle 10. The corpus ingest flattens a `.COPY=` record into ONE
/// `raw_tokens` array with the copy row's own tokens FIRST and the inherited ones after, and
/// `closure()` uses that shipped array in place of the base row's. `convert_token` assigns
/// last-wins for every metadata head, so the flattening silently handed the *inherited* value
/// to every head the copy row overrides. The visible cost: 473 corpus records whose copy row
/// states `VISIBLE:NO` (PCGen's own bookkeeping shadows -- e.g.
/// `Intelligent Item ~ Alignment / Lawful Good.COPY=Intelligent Item Alignment (LG)`, whose
/// inherited `VISIBLE:QUALIFY` won) converted with `print: true`, so the package said a row a
/// player never sees in PCGen's own item builder belongs on a character sheet.
///
/// This is a **stable partition, never a rewrite**: every shipped `(key, value)` pair the copy
/// row itself states moves to the end of the list, in its own order, and nothing else moves.
/// No token is added and none is dropped, so a PI-screened shipped list stays exactly as
/// screened -- the defect was ordering, not absence, and re-reading the unscreened pinned row
/// for content would be a different (and forbidden) change.
///
/// A base row that is not a `.COPY=` row is returned untouched.
fn copy_own_tokens_last(
    shipped: &[(String, String)],
    base_row_text: &str,
    base_identity: &RowIdentity,
) -> Vec<(String, String)> {
    if !matches!(base_identity.shape, RowShape::Copy(_)) {
        return shipped.to_vec();
    }
    let own: BTreeSet<(String, String)> = tokenize_row(base_row_text).1.into_iter().collect();
    if own.is_empty() {
        return shipped.to_vec();
    }
    let mut inherited: Vec<(String, String)> = Vec::with_capacity(shipped.len());
    let mut overrides: Vec<(String, String)> = Vec::new();
    for pair in shipped {
        if own.contains(pair) {
            overrides.push(pair.clone());
        } else {
            inherited.push(pair.clone());
        }
    }
    inherited.extend(overrides);
    inherited
}

impl LstFile {
    fn read(root: &Path, path: &Path, book: &str, text: &str) -> LstFile {
        let rel = path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/");
        let is_pfs = rel.split('/').any(|seg| seg == "_pfs");
        LstFile {
            family: file_family(&rel),
            rel_path: rel,
            book: book.to_string(),
            is_pfs,
            lines: text.split('\n').map(|s| s.trim_end_matches('\r').to_string()).collect(),
        }
    }
}

/// The armour-class splits a game mode declares: every `ACTYPE:<name>` row of the mode whose
/// `<name>` is `EAC` or `KAC`, with the bonus types its `REMOVE:` list takes off the total
/// ([`PinnedTree::armor_class_split`]). A mode with neither row has no split (Pathfinder); a mode
/// with one but not the other is refused by name, never half-split.
pub fn armor_class_split(mode: &[system_books::GameModeFile]) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in mode {
        for row in &file.rows {
            let Some(name) = row.tokens.first().and_then(|t| t.strip_prefix("ACTYPE:")) else { continue };
            if name != "EAC" && name != "KAC" {
                continue;
            }
            let removes: BTreeSet<String> = row
                .tokens
                .iter()
                .filter_map(|t| t.strip_prefix("REMOVE:"))
                .flat_map(|v| v.split('|'))
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect();
            if out.insert(name.to_string(), removes).is_some() {
                return Err(format!("{}:{}: ACTYPE:{name} is declared twice", file.name, row.line_number));
            }
        }
    }
    match out.len() {
        0 | 2 => Ok(out),
        _ => Err(format!("the game mode splits armour class into {:?} only; EAC and KAC are declared together", out.keys().collect::<Vec<_>>())),
    }
}

fn walk_lst(dir: &Path, out: &mut Vec<PathBuf>) {
    walk_files(dir, "lst", out)
}

fn walk_files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
                out.push(path);
            }
        }
    }
    out.sort();
}

/// Each book's `SOURCEDATE:` from the `.pcc` files directly in its directory
/// ([`PinnedTree::source_dates`]).
fn book_source_dates(book_paths: &BTreeMap<String, PathBuf>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (book, dir) in book_paths {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        let mut dates: BTreeSet<String> = BTreeSet::new();
        let mut pccs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "pcc")).collect();
        pccs.sort();
        for p in pccs {
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            for line in text.lines() {
                if let Some(d) = line.trim().strip_prefix("SOURCEDATE:") {
                    dates.insert(d.trim().to_string());
                }
            }
        }
        if dates.len() == 1 {
            out.insert(book.clone(), dates.into_iter().next().unwrap_or_default());
        }
    }
    out
}

impl PinnedTree {
    /// The Pathfinder 1e tree: [`PinnedTree::load_for`] with [`GameSystem::Pathfinder1e`].
    pub fn load(root: &Path) -> Result<PinnedTree, String> {
        PinnedTree::load_for(GameSystem::Pathfinder1e, root)
    }

    /// Read every `.lst` file under every book directory `system` registers and build the
    /// indexes. A system with no [`BOOKS_RELATIVE`] subtree registered is an error naming the
    /// system, never a fallback to another system's books.
    pub fn load_for(system: GameSystem, root: &Path) -> Result<PinnedTree, String> {
        if !system_books::CONVERTED_BOOKS.books(system).is_empty() {
            return PinnedTree::load_converted_books(system, root);
        }
        let [books_relative] = BOOKS_RELATIVE.books(system) else {
            return Err(format!(
                "no PCGen book subtree is registered for game system {system} (closure::BOOKS_RELATIVE); \
                 its corpus cannot be converted yet"
            ));
        };
        let books_dir = root.join(books_relative);
        if !books_dir.is_dir() {
            return Err(format!(
                "pinned corpus not found at {} -- set PCGEN_CORPUS_ROOT to a PCGen data/ checkout",
                books_dir.display()
            ));
        }
        let mut book_paths: BTreeMap<String, PathBuf> = BTreeMap::new();
        for dir in system_books::BOOK_DIRS.books(system) {
            let path = root.join(dir);
            if !path.is_dir() {
                return Err(format!("book directory not found at {} (system_books::BOOK_DIRS)", path.display()));
            }
            book_paths.insert(system_books::pathfinder_book_id(dir), path);
        }
        let source_dates = book_source_dates(&book_paths);
        let mut files: Vec<LstFile> = Vec::new();
        for (book, dir) in &book_paths {
            let mut paths = Vec::new();
            walk_lst(dir, &mut paths);
            for p in paths {
                let Ok(text) = std::fs::read_to_string(&p) else { continue };
                files.push(LstFile::read(root, &p, book, &text));
            }
        }
        files.push(correction_file());
        // A campaign name is looked up among the system's own books (`pathfinder/`) only.
        let system_dir = root.join(books_relative.split('/').next().unwrap_or_default());
        let foreign = foreign_rows(root, &system_dir, &book_paths);
        let mut tree = PinnedTree::indexed(system, root, book_paths, source_dates, files, BTreeMap::new());
        tree.foreign = foreign;
        Ok(tree)
    }

    /// SD-37 E3.4: a system whose books are registered by `.pcc`
    /// ([`system_books::CONVERTED_BOOKS`]) reads exactly the `.lst` files those `.pcc` include --
    /// never a directory walk, which would read an excluded book nested beside or inside a
    /// registered one (`core/_society`, `decisions.md §6`). Each file belongs to the book whose
    /// `.pcc` first includes it; the book id is the last segment of its directory
    /// ([`system_books::book_id`]). The game mode's armour-class split is read here too.
    fn load_converted_books(system: GameSystem, root: &Path) -> Result<PinnedTree, String> {
        let includes = system_books::resolve_converted_book_includes(system, root)?;
        let mut book_paths: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut files: Vec<LstFile> = Vec::new();
        let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
        for (book, resolution) in &includes.books {
            let id = system_books::book_id(book).to_string();
            book_paths.insert(id.clone(), root.join(book.dir));
            for lst in &resolution.lst_files {
                if !seen.insert(lst.path.clone()) {
                    continue;
                }
                let text = std::fs::read_to_string(&lst.path).map_err(|e| format!("{}: {e}", lst.path.display()))?;
                files.push(LstFile::read(root, &lst.path, &id, &text));
            }
        }
        files.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
        let source_dates = book_source_dates(&book_paths);
        let mode = system_books::GAME_MODES.get(system).ok_or_else(|| system_books::no_pcgen_data(system))?;
        let repo_dir = root.parent().ok_or_else(|| format!("{} has no parent (the PCGen checkout)", root.display()))?;
        let armor_class_split = armor_class_split(&system_books::load_game_mode(repo_dir, mode)?)?;
        Ok(PinnedTree::indexed(system, root, book_paths, source_dates, files, armor_class_split))
    }

    fn indexed(
        system: GameSystem,
        root: &Path,
        book_paths: BTreeMap<String, PathBuf>,
        source_dates: BTreeMap<String, String>,
        files: Vec<LstFile>,
        armor_class_split: BTreeMap<String, BTreeSet<String>>,
    ) -> PinnedTree {
        let mut tree = PinnedTree {
            system,
            root: root.to_path_buf(),
            book_paths,
            source_dates,
            files,
            mod_index: BTreeMap::new(),
            base_index: BTreeMap::new(),
            keyed_index: BTreeMap::new(),
            define_index: BTreeMap::new(),
            bonus_var_index: BTreeMap::new(),
            class_rows: BTreeMap::new(),
            level_lines: BTreeMap::new(),
            fact_index: BTreeMap::new(),
            pfs_base_keys: BTreeSet::new(),
            pfs_mod_index: BTreeMap::new(),
            ability_category_parent: BTreeMap::new(),
            ability_category_type: BTreeMap::new(),
            ability_category_pool: BTreeMap::new(),
            armor_class_split,
            foreign: ForeignRows::default(),
        };
        tree.build_indexes();
        tree
    }

    pub(super) fn build_indexes(&mut self) {
        let mut mod_index: BTreeMap<(FileFamily, String, String), Vec<RowRef>> = BTreeMap::new();
        let mut base_index: BTreeMap<(FileFamily, String), RowRef> = BTreeMap::new();
        let mut keyed_index: BTreeMap<(FileFamily, String, String), RowRef> = BTreeMap::new();
        let mut define_index: BTreeMap<String, Vec<RowRef>> = BTreeMap::new();
        let mut bonus_var_index: BTreeMap<String, Vec<RowRef>> = BTreeMap::new();
        let mut class_rows: BTreeMap<String, Vec<RowRef>> = BTreeMap::new();
        let mut level_lines: BTreeMap<String, Vec<LevelLine>> = BTreeMap::new();
        let mut fact_index: BTreeMap<String, Vec<(String, RowRef)>> = BTreeMap::new();
        let mut pfs_base_keys = BTreeSet::new();
        let mut pfs_mod_index: BTreeMap<String, Vec<RowRef>> = BTreeMap::new();
        let mut ability_category_parent: BTreeMap<String, String> = BTreeMap::new();
        let mut ability_category_ambiguous: BTreeSet<String> = BTreeSet::new();
        let mut ability_category_type: BTreeMap<String, Vec<String>> = BTreeMap::new();
        // SD-36 F3b2b: a child category whose declarations disagree only on `TYPE:` has an
        // ambiguous member FILTER, not an ambiguous PARENT. Kept apart from
        // `ability_category_ambiguous` (parent disagreement), which drops the parent too: before,
        // one set served both, so `Cyphermage Class Feature` (`ism_abilitycategories.lst:56` and
        // `ag_abilitycategories.lst:7`, both `CATEGORY:Special Ability`, different `TYPE:`) lost
        // its parent and every reference under it missed.
        let mut ability_category_type_ambiguous: BTreeSet<String> = BTreeSet::new();
        let mut ability_category_listed: BTreeSet<String> = BTreeSet::new();
        // SD-37 E5.4: every `ABILITYLIST:` category's listed keys (upper), for
        // `listed_category_type_views`.
        let mut ability_category_list: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut ability_category_pool: BTreeMap<String, (String, RowRef)> = BTreeMap::new();
        let mut ability_category_pool_ambiguous: BTreeSet<String> = BTreeSet::new();
        // `CATEGORY:Aligned Class` `BONUS:VAR` contributions (name upper, row, the row's own
        // `id.key` upper) buffered here instead of indexed inline -- see the comment where they
        // are pushed, below. Deferred to a second pass over `class_rows` because a row's OWNER
        // may live in a file the forward scan has not reached yet (`class_rows` is built file by
        // file, in the same single pass, and file order is not name order).
        let mut aligned_class_pending: Vec<(String, RowRef, String)> = Vec::new();
        for (fi, file) in self.files.iter().enumerate() {
            let mut current_class: Option<String> = None;
            for (li, raw) in file.lines.iter().enumerate() {
                let row = RowRef { file: fi, line: li + 1 };
                let id = row_identity(raw);
                match &id.shape {
                    RowShape::NotARecord => continue,
                    RowShape::LevelLine(level) => {
                        if let Some(cls) = &current_class {
                            level_lines.entry(cls.clone()).or_default().push(LevelLine { level: *level, row });
                        }
                    }
                    RowShape::Mod => {
                        if !file.is_pfs {
                            mod_index.entry((file.family, id.category.clone(), id.key.clone())).or_default().push(row);
                        } else {
                            pfs_mod_index.entry(id.key.clone()).or_default().push(row);
                        }
                    }
                    RowShape::Plain | RowShape::Copy(_) => {
                        // Only a GENUINE `CLASS:` header row re-anchors `current_class`. Every
                        // other `Plain`/`Copy`-shaped row in a Class-family file -- notably
                        // `SUBCLASS:<School>` and `SUBCLASSLEVEL:<n>` rows, which `row_identity`
                        // also classifies as `Plain` (neither starts with `CLASS:`, neither is a
                        // pure-digit level line) -- must NOT clobber it. Before this fix, the
                        // last such row before a numbered level line silently stole every
                        // following level line's attribution (SD-36 Epic F silent-miss
                        // diagnosis: Wizard's own level-1 self-grant, `cr_classes.lst:301`, filed
                        // under `current_class="SUBCLASSLEVEL:1"` -- a key nothing ever looks
                        // up -- because it sits after eight `SUBCLASS:`/`SUBCLASSLEVEL:1` row
                        // pairs). Checked on the RAW row text (before `row_identity` strips the
                        // `CLASS:` prefix), so a `.COPY=`-shaped class header
                        // (`CLASS:X.COPY=Y`) still counts.
                        let is_class_header = file.family == FileFamily::Class && raw.trim_start().to_ascii_uppercase().starts_with("CLASS:");
                        if is_class_header {
                            current_class = Some(id.key.clone());
                            class_rows.entry(id.key.clone()).or_default().push(row);
                        }
                        if matches!(id.shape, RowShape::Plain) {
                            base_index.entry((file.family, id.key.clone())).or_insert(row);
                            keyed_index.entry((file.family, id.category.clone(), id.key.clone())).or_insert(row);
                            if file.is_pfs {
                                pfs_base_keys.insert((file.family, id.category.clone(), id.key.clone()));
                            }
                        }
                    }
                }
                // Variable and fact declarations: every row shape, every file (B2 needs the
                // never-ingested rows too; `_pfs/` rows are excluded so an overlay-only DEFINE
                // does not resolve as a real declarer).
                if file.is_pfs {
                    continue;
                }
                let (name, tokens) = tokenize_row(raw);
                // `ABILITYCATEGORY:<name>` rows declare a category, sometimes as a CHILD of
                // another (`CATEGORY:<parent>` token on the same row, differing from its own
                // name) -- the map `resolve_rule_in`'s parent retry reads, built here from the
                // tree's own rows, never a hardcoded list (`epic-f-class-completion.md` §3.1
                // item 1).
                let upper_name = name.to_ascii_uppercase();
                if let Some(rest) = upper_name.strip_prefix("ABILITYCATEGORY:") {
                    let own = rest.trim().to_string();
                    if !own.is_empty()
                        && let Some((_, v)) = tokens.iter().find(|(k, _)| k.eq_ignore_ascii_case("CATEGORY"))
                    {
                        let parent = v.trim().to_ascii_uppercase();
                        if !parent.is_empty() && parent != own {
                            match ability_category_parent.get(&own) {
                                Some(existing) if existing != &parent => {
                                    ability_category_ambiguous.insert(own.clone());
                                }
                                Some(_) => {}
                                None => {
                                    ability_category_parent.insert(own.clone(), parent);
                                }
                            }
                        }
                    }
                    if !own.is_empty()
                        && let Some((_, v)) = tokens.iter().find(|(k, _)| k == "POOL")
                    {
                        let pool = v.trim().to_ascii_uppercase();
                        match ability_category_pool.get(&own) {
                            Some((existing, _)) if existing != &pool => {
                                ability_category_pool_ambiguous.insert(own.clone());
                            }
                            Some(_) => {}
                            None => {
                                ability_category_pool.insert(own.clone(), (pool, row));
                            }
                        }
                    }
                    if !own.is_empty() {
                        if tokens.iter().any(|(k, _)| k.eq_ignore_ascii_case("ABILITYLIST")) {
                            ability_category_listed.insert(own.clone());
                            for (_, v) in tokens.iter().filter(|(k, _)| k.eq_ignore_ascii_case("ABILITYLIST")) {
                                ability_category_list.entry(own.clone()).or_default().extend(v.split('|').map(|k| k.trim().to_ascii_uppercase()).filter(|k| !k.is_empty()));
                            }
                        }
                        if let Some((_, v)) = tokens.iter().find(|(k, _)| k.eq_ignore_ascii_case("TYPE")) {
                            let tags: Vec<String> = v.split('.').map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect();
                            match ability_category_type.get(&own) {
                                Some(existing) if existing != &tags => {
                                    ability_category_type_ambiguous.insert(own);
                                }
                                Some(_) => {}
                                None => {
                                    ability_category_type.insert(own, tags);
                                }
                            }
                        }
                    }
                }
                for (k, v) in &tokens {
                    match k.as_str() {
                        "DEFINE" => {
                            if let Some((name, _)) = v.split_once('|') {
                                define_index.entry(name.trim().to_ascii_uppercase()).or_default().push(row);
                            }
                        }
                        "BONUS" => {
                            if let Some(rest) = v.strip_prefix("VAR|")
                                && let Some((names, _)) = rest.split_once('|')
                            {
                                // `BONUS:VAR|<target>|...` names ONE OR MORE comma-separated
                                // target variables (PCGen's own grammar; `bonus_chain_reader.rs`'s
                                // `var_contributions` and `mod.rs`'s per-record
                                // `own_var_contribs` builder both already split on `,` for exactly
                                // this reason). Indexing the raw, unsplit field as one combined
                                // key (`"BloodrageStrBonus,BloodrageConBonus"`) instead of the two
                                // real names it names left `variable_rows("BloodrageStrBonus")`
                                // and `variable_rows("BloodrageConBonus")` unable to find this row
                                // at all under EITHER real name -- so `resolve_variable`'s
                                // same-record-only check saw only the DEFINE row and silently
                                // folded a genuinely multi-record, level-scaling variable
                                // (`Bloodrager ~ Bloodrage`'s Str line, gated identically to its
                                // already-correctly-Var Con/Will siblings by `Bloodrager ~
                                // Greater/Mighty Bloodrage`) to a flat, never-scaling constant
                                // (SD-36 Epic F1 merge-readiness blocker 2: the printed sheet
                                // block showed Con/Will upgrading at 11th/20th level while Str
                                // silently never did -- an internally inconsistent, PF1-wrong
                                // read). A mechanical grammar fix, not a per-class one: it applies
                                // identically to every multi-target `BONUS:VAR` row in the corpus.
                                //
                                // `CATEGORY:Aligned Class` rows (real PCGen shape,
                                // `isg_abilities.lst`: Inner Sea Gods' Evangelist prestige class
                                // re-exports EVERY base class's own level-tracking var under a
                                // MIRROR record of the same name -- `Fighter`/`Vigilante`
                                // `CATEGORY:Aligned Class` both carry
                                // `BONUS:VAR|<Class>_CFP_Level,<Class>LVL|EvangelistLVL-1`) are
                                // NEVER indexed inline here -- buffered instead, and resolved once
                                // `class_rows` (every file's own `CLASS:` headers) is complete
                                // below. Blocker 1c (stage 5) excluded every such row outright, but
                                // that over-reaches on the record that OWNS its own target var --
                                // Inner Sea Gods' `Winter Witch` row's `BONUS:VAR|WinterWitchLVL|
                                // EvangelistLVL-1` declares a name no OTHER row in the pinned tree
                                // ever claims (the Reign of Winter book that would is an Adventure
                                // Path, outside `system_books::BOOK_DIRS`), so excluding it
                                // left `WinterWitchLVL` DEFINEd nowhere -- `resolve_variable`
                                // (`ctx.rs`) reads that as C1(c), undefined, and flattened
                                // `winter_witch#bonus1`'s caster level to a constant. The correct,
                                // mechanical (never per-class) line: an Aligned Class row's target
                                // is excluded only when some OTHER record -- a genuine `CLASS:`
                                // header anywhere in the tree, keyed the same as this row's own
                                // identity -- already owns that class name; Vigilante's and
                                // Fighter's own `CLASS:` rows exist elsewhere in the tree (real
                                // base classes an Aligned Class row merely mirrors), so those stay
                                // excluded exactly as blocker 1c intended.
                                if id.category == "ALIGNED CLASS" {
                                    for name in names.split(',') {
                                        aligned_class_pending.push((name.trim().to_ascii_uppercase(), row, id.key.clone()));
                                    }
                                } else {
                                    for name in names.split(',') {
                                        define_or_push(&mut bonus_var_index, name, row);
                                    }
                                }
                            }
                        }
                        "FACT" => {
                            if let Some((name, val)) = v.split_once('|') {
                                fact_index
                                    .entry(name.trim().to_ascii_uppercase())
                                    .or_default()
                                    .push((val.trim().to_string(), row));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        for name in ability_category_ambiguous.iter().chain(&ability_category_type_ambiguous).chain(&ability_category_listed) {
            ability_category_type.remove(name);
        }
        if self.system == GameSystem::Starfinder1e {
            let listed: BTreeMap<String, BTreeSet<String>> = ability_category_list
                .into_iter()
                .filter(|(name, _)| !ability_category_ambiguous.contains(name) && !ability_category_type_ambiguous.contains(name))
                .collect();
            ability_category_type.extend(listed_category_type_views(&self.files, &ability_category_parent, &listed));
        }
        ability_category_type.retain(|name, tags| !tags.is_empty() && ability_category_parent.contains_key(name));
        for name in &ability_category_ambiguous {
            ability_category_parent.remove(name);
        }
        for name in &ability_category_pool_ambiguous {
            ability_category_pool.remove(name);
        }
        // Resolve the buffered `Aligned Class` `BONUS:VAR` contributions now that `class_rows`
        // holds every file's `CLASS:` headers, tree-wide: a contribution is indexed only when NO
        // genuine `CLASS:<key>` row (the row's own identity key) exists anywhere else in the tree
        // -- otherwise it is a mirror of an externally-owned base class, excluded exactly as
        // blocker 1c intended.
        for (name, row, key) in aligned_class_pending {
            if !class_rows.contains_key(&key) {
                define_or_push(&mut bonus_var_index, &name, row);
            }
        }
        self.mod_index = mod_index;
        self.base_index = base_index;
        self.keyed_index = keyed_index;
        self.define_index = define_index;
        self.bonus_var_index = bonus_var_index;
        self.class_rows = class_rows;
        self.level_lines = level_lines;
        self.fact_index = fact_index;
        self.pfs_base_keys = pfs_base_keys;
        self.pfs_mod_index = pfs_mod_index;
        self.ability_category_parent = ability_category_parent;
        self.ability_category_type = ability_category_type;
        self.ability_category_pool = ability_category_pool;
    }

    /// Take out of a record's shipped tokens every run of tokens an organized-play overlay
    /// `.MOD` row of `key` contributed. The corpus generator folds `_pfs/` `.MOD` rows into a
    /// record's `raw_tokens` (`_pfs/pfs_apg_abilities_class.lst`: Brew Potion gains `ABILITY:FEAT|
    /// AUTOMATIC|Extra Bombs` and `REMOVE:FEAT|Brew Potion`); the closure never reads overlay rows,
    /// so neither does a record that ships its tokens.
    pub fn strip_overlay_mod_tokens(&self, key: &str, tokens: &mut Vec<(String, String)>) {
        for row in self.pfs_mod_index.get(&key.to_ascii_uppercase()).into_iter().flatten() {
            let (_, run) = tokenize_row(self.row_text(*row));
            remove_last_run(tokens, &run);
        }
    }

    pub fn row_text(&self, r: RowRef) -> &str {
        self.files[r.file].lines.get(r.line - 1).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn cite(&self, r: RowRef) -> String {
        format!("{}:{}", self.files[r.file].rel_path, r.line)
    }

    pub fn file_index(&self, rel_path: &str) -> Option<usize> {
        self.files.iter().position(|f| f.rel_path == rel_path)
    }

    /// The plain [`CORRECTION_ROWS`] row `(category, key)` names.
    pub fn correction_row(&self, category: &str, key: &str) -> Option<RowRef> {
        let row = *self.keyed_index.get(&(FileFamily::Ability, category.to_ascii_uppercase(), key.to_ascii_uppercase()))?;
        (self.files[row.file].rel_path == CORRECTIONS_FILE).then_some(row)
    }

    /// The plain row the `.MOD` row of `key` at `rel_path:line` modifies (same family, the category
    /// and key it names), or `None` when that row is not a `.MOD` row of `key`, sits in a `_pfs/`
    /// overlay file, or no such plain row exists outside one. PCGen applies a `.MOD` row to that
    /// row, so a record converted from a `.MOD` row reads it first (a race's
    /// `Racial Traits ~ <race>`, whose plain row holds the race's template).
    pub fn mod_target(&self, rel_path: &str, line: usize, key: &str) -> Option<RowRef> {
        let file = self.file_index(rel_path)?;
        let row = RowRef { file, line };
        let id = row_identity(self.files[file].lines.get(line.checked_sub(1)?)?);
        if id.shape != RowShape::Mod || self.files[file].is_pfs || !id.key.eq_ignore_ascii_case(key.trim()) {
            return None;
        }
        let target = *self.keyed_index.get(&(self.files[file].family, id.category, id.key))?;
        (target != row && !self.files[target.file].is_pfs).then_some(target)
    }

    /// [`Self::mod_target`] as a cite `(rel_path, line)`, or else the plain row of an unconverted
    /// book the tree's books require ([`ForeignRows`]), which [`Self::closure`] reads by that cite.
    pub fn mod_target_cite(&self, rel_path: &str, line: usize, key: &str) -> Option<(String, usize)> {
        if let Some(t) = self.mod_target(rel_path, line, key) {
            return Some((self.files[t.file].rel_path.clone(), t.line));
        }
        let file = &self.files[self.file_index(rel_path)?];
        let id = row_identity(file.lines.get(line.checked_sub(1)?)?);
        if id.shape != RowShape::Mod || file.is_pfs || !id.key.eq_ignore_ascii_case(key.trim()) {
            return None;
        }
        self.foreign.keyed.get(&(file.family, id.category, id.key)).cloned()
    }

    /// The `.MOD` rows targeting `(family, category, key)`, corpus-wide, tree order.
    pub fn mods_for(&self, family: FileFamily, category: &str, key: &str) -> &[RowRef] {
        self.mod_index
            .get(&(family, category.to_ascii_uppercase(), key.to_ascii_uppercase()))
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Every row that declares or contributes to variable `name` (case-insensitive).
    pub fn variable_rows(&self, name: &str) -> Vec<RowRef> {
        let key = name.trim().to_ascii_uppercase();
        let mut out: Vec<RowRef> = Vec::new();
        if let Some(v) = self.define_index.get(&key) {
            out.extend(v.iter().copied());
        }
        if let Some(v) = self.bonus_var_index.get(&key) {
            out.extend(v.iter().copied());
        }
        out.sort();
        out.dedup();
        out
    }

    pub fn is_declared(&self, name: &str) -> bool {
        self.define_index.contains_key(&name.trim().to_ascii_uppercase())
    }
}

fn define_or_push(index: &mut BTreeMap<String, Vec<RowRef>>, name: &str, row: RowRef) {
    index.entry(name.trim().to_ascii_uppercase()).or_default().push(row);
}

/// SD-37 E5.4 (Starfinder only): an `ABILITYLIST:` category whose parent is `CATEGORY:Internal`
/// (a helper category, never a feat or racial-trait list a seed already picks from) and whose
/// listed members are EXACTLY the rows of the parent carrying some one set of `TYPE:` tags gets
/// that tag set as its
/// member view -- the two definitions select the same rows, so the category's picks can offer
/// its members (`pool_link::category_views`) without a new option-set shape. The tag set is the
/// listed rows' shared tags; a category whose listed rows share none, or whose shared tags also
/// select an unlisted row (or miss a listed key), gets no view and stays unlinked, as before.
///
/// The oracle's drone skill unit (`scr_abilitycategories.lst:132`, `ABILITYCATEGORY:DRONE Skill
/// Unit ... CATEGORY:Internal ABILITYLIST:DRONE Skill Unit ~ Acrobatics|...|DRONE Skill Unit ~
/// Stealth`): its six listed rows are the six `CATEGORY:Internal TYPE:Drone Skill Unit` rows
/// (`scr_abilities.lst:1415-1420`).
fn listed_category_type_views(
    files: &[LstFile],
    parents: &BTreeMap<String, String>,
    listed: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeMap<String, Vec<String>> {
    // (parent category upper) -> every plain row's (KEY-or-name upper, TYPE tags as written).
    let listed: BTreeMap<&String, &BTreeSet<String>> = listed.iter().filter(|(name, _)| parents.get(*name).is_some_and(|p| p == "INTERNAL")).collect();
    let wanted: BTreeSet<&String> = listed.keys().filter_map(|name| parents.get(*name)).collect();
    let mut rows: BTreeMap<String, Vec<(String, Vec<String>)>> = BTreeMap::new();
    for file in files.iter().filter(|f| f.family == FileFamily::Ability && !f.is_pfs) {
        for raw in &file.lines {
            let id = row_identity(raw);
            if !matches!(id.shape, RowShape::Plain) || !wanted.contains(&id.category) {
                continue;
            }
            let (head, tokens) = tokenize_row(raw);
            if head.trim_start().to_ascii_uppercase().starts_with("ABILITYCATEGORY:") {
                continue;
            }
            let tags: Vec<String> = tokens
                .iter()
                .rfind(|(k, _)| k == "TYPE")
                .map(|(_, v)| v.split('.').map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect())
                .unwrap_or_default();
            rows.entry(id.category.clone()).or_default().push((id.key.clone(), tags));
        }
    }
    let upper = |tags: &[String]| tags.iter().map(|t| t.to_ascii_uppercase()).collect::<BTreeSet<String>>();
    let mut out = BTreeMap::new();
    for (name, keys) in listed {
        let Some(parent_rows) = parents.get(name).and_then(|p| rows.get(p)) else { continue };
        let members: Vec<&(String, Vec<String>)> = parent_rows.iter().filter(|(k, _)| keys.contains(k)).collect();
        if members.len() != keys.len() {
            continue;
        }
        let Some(((_, first_tags), rest)) = members.split_first() else { continue };
        let shared: Vec<String> = first_tags.iter().filter(|t| rest.iter().all(|(_, o)| upper(o).contains(&t.to_ascii_uppercase()))).cloned().collect();
        if shared.is_empty() {
            continue;
        }
        let shared_u = upper(&shared);
        let selected = parent_rows.iter().filter(|(_, tags)| shared_u.is_subset(&upper(tags))).count();
        if selected == keys.len() {
            out.insert(name.clone(), shared);
        }
    }
    out
}

/// One record's closure: its rows in PCGen application order.
#[derive(Debug, Clone, Default)]
pub struct Closure {
    pub rows: Vec<ClosureRow>,
    /// The record's own rows (base, continuation, copy base) as citations -- what "same record"
    /// means for the variable fold.
    pub own_rows: BTreeSet<RowRef>,
    pub overlay: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ClosureRow {
    pub cite: String,
    pub row: Option<RowRef>,
    pub tokens: Vec<(String, String)>,
    pub kind: ClosureRowKind,
    /// A gate every token on this row carries in addition to its own (class level lines).
    pub level_gate: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosureRowKind {
    Base,
    CopyBase,
    Mod,
    LevelLine,
}

impl PinnedTree {
    /// Build the closure for one record whose base row is `rel_path:line`. `shipped_tokens`
    /// are the corpus record's own (already product-identity-screened) tokens when it has any;
    /// they replace the base row's tokens, and the base row is still cited. `category`/`key` are
    /// the record's identity for `.MOD` matching.
    pub fn closure(
        &self,
        rel_path: &str,
        line: usize,
        shipped_tokens: Option<&[(String, String)]>,
        category: &str,
        key: &str,
        copy_base_key: Option<&str>,
    ) -> Closure {
        let mut out = Closure::default();
        let file_idx = self.file_index(rel_path);
        let family = file_idx.map(|i| self.files[i].family).unwrap_or_else(|| file_family(rel_path));
        let base_ref = file_idx.map(|i| RowRef { file: i, line });
        let cat_u = category.to_ascii_uppercase();
        let key_u = key.to_ascii_uppercase();
        if let Some(i) = file_idx
            && self.files[i].is_pfs
        {
            out.overlay = Some("pfs".to_string());
        }
        // `.COPY=` base first (PCGen order: base -> own row -> mods).
        let base_row_text = base_ref
            .map(|r| self.row_text(r).to_string())
            .or_else(|| self.foreign.rows.get(&(rel_path.to_string(), line)).cloned())
            .unwrap_or_default();
        let base_identity = row_identity(&base_row_text);
        let copy_from = copy_base_key
            .map(|s| s.to_ascii_uppercase())
            .or_else(|| if let RowShape::Copy(b) = &base_identity.shape { Some(b.clone()) } else { None });
        if let Some(copy_key) = copy_from
            && let Some(r) = self.base_index.get(&(family, copy_key))
        {
            let (_, tokens) = tokenize_row(self.row_text(*r));
            out.own_rows.insert(*r);
            out.rows.push(ClosureRow { cite: self.cite(*r), row: Some(*r), tokens, kind: ClosureRowKind::CopyBase, level_gate: None });
        }
        // Own row(s).
        // A shipped list that omits a key its base row states is not the row's token list (an
        // item's `SPELLS:` tokens given to a record that held none): the row is read as for a
        // record with no list, so its bonuses, grants and prose stay.
        let base_tokens = tokenize_row(&base_row_text).1;
        let omits_a_base_key = |t: &[(String, String)]| base_tokens.iter().any(|(key, _)| !t.iter().any(|(k, _)| k == key));
        let shipped_list = shipped_tokens.filter(|t| !t.is_empty() && !omits_a_base_key(t));
        let own_tokens = match shipped_list {
            Some(t) => copy_own_tokens_last(t, &base_row_text, &base_identity),
            None => base_tokens.clone(),
        };
        // The ingest folds a record's own-book `.MOD` row into its shipped list: that row is
        // already read once, as the record's own tokens, when the list holds each of its tokens
        // as many times over as the base row and the `.MOD` row state it together.
        let count = |list: &[(String, String)], tok: &(String, String)| list.iter().filter(|t| *t == tok).count();
        let already_folded = |mod_tokens: &[(String, String)]| {
            shipped_list.is_some_and(|shipped| {
                !mod_tokens.is_empty() && mod_tokens.iter().all(|tok| count(shipped, tok) >= count(&base_tokens, tok) + count(mod_tokens, tok))
            })
        };
        if let Some(r) = base_ref {
            out.own_rows.insert(r);
        }
        out.rows.push(ClosureRow {
            cite: base_ref.map(|r| self.cite(r)).unwrap_or_else(|| format!("{rel_path}:{line}")),
            row: base_ref,
            tokens: own_tokens,
            kind: ClosureRowKind::Base,
            level_gate: None,
        });
        // A class is found by the name its OWN base row declares (`CLASS:<name>`), never by the
        // corpus record's key: a class whose name is product identity ships a codex-named
        // placeholder key (`Codex-Named Unit (class_..._lst_136)`), and keying on it silently
        // dropped the class's continuation rows, level lines and `.MOD` rows -- its prerequisites,
        // class skills and `ABILITY:` grants (SD-36 F1c-3; 21 of 189 class records, e.g. Golden
        // Legionnaire's `ABILITY:Internal|AUTOMATIC|Weapon Prof ~ ...`, `ag_classes.lst:140`).
        // Any other family keyed on that codex-named key is found the same way: another book's
        // `.MOD` row names the real record (`Gozreh's Trident.MOD`, `aco_spells_isg.lst:19`).
        let own_name_key = !base_identity.key.is_empty()
            && matches!(base_identity.shape, RowShape::Plain | RowShape::Copy(_))
            && super::is_codex_placeholder_key(key);
        let key_u = if own_name_key
            || (family == FileFamily::Class
                && base_row_text.trim_start().to_ascii_uppercase().starts_with("CLASS:")
                && !base_identity.key.is_empty())
        {
            base_identity.key.clone()
        } else {
            key_u
        };
        // A class: continuation rows and numbered level lines (B5).
        if family == FileFamily::Class {
            if let Some(rows) = self.class_rows.get(&key_u) {
                for r in rows {
                    if Some(*r) == base_ref {
                        continue;
                    }
                    if file_idx.is_some_and(|i| i != r.file) {
                        // A same-named class in another file is another book's twin; its
                        // rows attach through `.MOD` semantics only when PCGen would merge
                        // them, which it does not for two plain declarations.
                        continue;
                    }
                    let (_, tokens) = tokenize_row(self.row_text(*r));
                    out.own_rows.insert(*r);
                    out.rows.push(ClosureRow { cite: self.cite(*r), row: Some(*r), tokens, kind: ClosureRowKind::Base, level_gate: None });
                }
            }
            if let Some(lines) = self.level_lines.get(&key_u) {
                for ll in lines {
                    if file_idx.is_some_and(|i| i != ll.row.file) {
                        continue;
                    }
                    let (_, tokens) = tokenize_row(self.row_text(ll.row));
                    out.own_rows.insert(ll.row);
                    out.rows.push(ClosureRow {
                        cite: self.cite(ll.row),
                        row: Some(ll.row),
                        tokens,
                        kind: ClosureRowKind::LevelLine,
                        level_gate: Some(ll.level),
                    });
                }
            }
        }
        // `.MOD` rows, corpus-wide, KEY-matched, `_pfs/` excluded (B9 / R3).
        let mod_family = match family {
            FileFamily::Companion => FileFamily::Ability,
            other => other,
        };
        // A record with no category (no corpus record, e.g. a race trait) is keyed by the
        // `CATEGORY:` its own plain row states, the category its `.MOD` rows name.
        let mod_cat = if cat_u.is_empty() && matches!(base_identity.shape, RowShape::Plain | RowShape::Copy(_)) { &base_identity.category } else { &cat_u };
        for r in self.mods_for(mod_family, mod_cat, &key_u) {
            let (_, mut tokens) = tokenize_row(self.row_text(*r));
            if already_folded(&tokens) {
                tokens.clear(); // still cited; its tokens are the record's own
            }
            out.rows.push(ClosureRow { cite: self.cite(*r), row: Some(*r), tokens, kind: ClosureRowKind::Mod, level_gate: None });
        }
        out
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// SD-37 E1.3: the Pathfinder 1e registry entries are the paths the converter has always
    /// read: the one book table holds 45 books, 20 of them outside the one book subtree. E3.4:
    /// Starfinder registers no subtree; it is read through its converted books' `.pcc`
    /// (`system_books::CONVERTED_BOOKS`), so a missing checkout is refused naming the `.pcc` --
    /// never converted from Pathfinder's books.
    #[test]
    fn the_book_subtree_is_keyed_by_game_system() {
        assert_eq!(BOOKS_RELATIVE.books(GameSystem::Pathfinder1e), &["pathfinder/paizo/roleplaying_game"]);
        let table = system_books::BOOK_DIRS.books(GameSystem::Pathfinder1e);
        // + 8 batch 3 books, + 9 batch 4 books.
        assert_eq!(table.len(), 178); // + 11 STC-50 batch 1 books, + 7 batch 2 books; 42 + monster_hunters_handbook + animal_archive + martial_arts_handbook + advanced_class_origins
        // + occult_origins + haunted_heroes_handbook + heroes_of_golarion + blood_of_the_beast
        assert!(table.iter().all(|d| d.starts_with("pathfinder/")));
        let ids: Vec<String> = table.iter().map(|d| system_books::pathfinder_book_id(d)).collect();
        assert!(ids.windows(2).all(|w| w[0] < w[1]), "rows sorted by book id, no id twice: {ids:?}");
        let outside = table.iter().filter(|d| !d.starts_with("pathfinder/paizo/roleplaying_game/")).count();
        // + 8 batch 3 books (player_companion), + 9 batch 4 books (player_companion).
        assert_eq!(outside, 153); // + 11 STC-50 batch 1 books (campaign_setting), + 7 batch 2 books; + advanced_class_origins, occult_origins, haunted_heroes_handbook, heroes_of_golarion, blood_of_the_beast (player_companion)
        for other in GameSystem::ALL.into_iter().filter(|s| *s != GameSystem::Pathfinder1e) {
            assert!(system_books::BOOK_DIRS.books(other).is_empty(), "{other}");
        }
        assert!(BOOKS_RELATIVE.books(GameSystem::Starfinder1e).is_empty());
        let err = match PinnedTree::load_for(GameSystem::Starfinder1e, Path::new("/nonexistent")) {
            Ok(_) => panic!("a missing Starfinder checkout must not load"),
            Err(e) => e,
        };
        assert!(err.contains("starfinder/paizo/core/_starfinder_core_rulebook.pcc"), "{err}");
    }

    /// Before the one table, every child of the book subtree was read, so a folder added under
    /// it at a pin move was converted silently. Now only table rows are read, so a pin move that
    /// adds one fails here, loudly, until the folder is a row (or ruled out). Skips, never
    /// false-passes, when the pinned checkout is absent.
    #[test]
    fn every_folder_of_the_book_subtree_is_a_row_of_the_book_table() {
        let root = corpus_root();
        let subtree = root.join(BOOKS_RELATIVE.books(GameSystem::Pathfinder1e)[0]);
        let Ok(entries) = std::fs::read_dir(&subtree) else {
            eprintln!("skipping: no pinned PCGen corpus checkout at {root:?}");
            return;
        };
        let table = system_books::BOOK_DIRS.books(GameSystem::Pathfinder1e);
        let missing: Vec<String> = entries
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| format!("{}/{}", BOOKS_RELATIVE.books(GameSystem::Pathfinder1e)[0], e.file_name().to_string_lossy()))
            .filter(|dir| !table.contains(&dir.as_str()))
            .collect();
        assert!(missing.is_empty(), "book folders that are not rows of system_books::BOOK_DIRS: {missing:?}");
    }

    /// SD-37 E3.4: the Starfinder game mode's `ACTYPE:EAC` / `ACTYPE:KAC` rows are read as the
    /// armour-class split; a mode with neither row (Pathfinder) has none; a half split is refused.
    #[test]
    fn the_armor_class_split_is_read_from_the_game_mode_rows() {
        let file = |rows: &[&[&str]]| system_books::GameModeFile {
            name: "miscinfo.lst".into(),
            path: PathBuf::from("miscinfo.lst"),
            rows: rows
                .iter()
                .enumerate()
                .map(|(i, r)| system_books::GameModeRow { line_number: i + 1, tokens: r.iter().map(|t| t.to_string()).collect() })
                .collect(),
        };
        let sf = file(&[
            &["ACTYPE:Total", "ADD:TOTAL"],
            &["ACTYPE:EAC", "ADD:TOTAL", "REMOVE:KAC|KAC_Armor|KACArmorEnhancement|KACArmorInsight"],
            &["ACTYPE:KAC", "ADD:TOTAL", "REMOVE:EAC|EAC_Armor|EACArmorEnhancement"],
        ]);
        let split = armor_class_split(&[sf]).unwrap();
        assert_eq!(split.keys().collect::<Vec<_>>(), ["EAC", "KAC"]);
        assert!(split["EAC"].contains("KAC_Armor") && !split["EAC"].contains("EAC_Armor"));
        assert!(split["KAC"].contains("EAC_Armor") && !split["KAC"].contains("KAC_Armor"));
        assert!(armor_class_split(&[file(&[&["ACTYPE:Total", "ADD:TOTAL"]])]).unwrap().is_empty());
        let half = armor_class_split(&[file(&[&["ACTYPE:EAC", "REMOVE:KAC"]])]).unwrap_err();
        assert!(half.contains("EAC and KAC"), "{half}");
    }

    #[test]
    fn row_identity_reads_category_key_and_shape() {
        let id = row_identity("CATEGORY=Special Ability|Foo.MOD\tDESC:x");
        assert_eq!(id, RowIdentity { category: "SPECIAL ABILITY".into(), key: "FOO".into(), shape: RowShape::Mod });
        let id = row_identity("Bar\tKEY:Real Key\tCATEGORY:FEAT\tTYPE:General");
        assert_eq!(id.category, "FEAT");
        assert_eq!(id.key, "REAL KEY");
        assert_eq!(id.shape, RowShape::Plain);
        let id = row_identity("CLASS:Fighter\tHD:10");
        assert_eq!(id.key, "FIGHTER");
        assert_eq!(id.shape, RowShape::Plain);
        let id = row_identity("3\tABILITY:Class|AUTOMATIC|Fighter Armor Training");
        assert_eq!(id.shape, RowShape::LevelLine(3));
        let id = row_identity("Longsword.COPY=Longsword (Base)\tKEY:Longsword");
        assert_eq!(id.shape, RowShape::Copy("LONGSWORD (BASE)".into()));
        assert_eq!(id.key, "LONGSWORD");
        assert_eq!(row_identity("# comment").shape, RowShape::NotARecord);
        assert_eq!(row_identity("SOURCELONG:Core Rulebook\tSOURCESHORT:CR").shape, RowShape::NotARecord);
    }

    #[test]
    fn file_family_is_by_basename() {
        assert_eq!(file_family("x/cr_abilities_class.lst"), FileFamily::Ability);
        assert_eq!(file_family("x/cr_feats.lst"), FileFamily::Ability);
        assert_eq!(file_family("x/cr_classes.lst"), FileFamily::Class);
        assert_eq!(file_family("x/cr_equipmods.lst"), FileFamily::EquipmentModifier);
        assert_eq!(file_family("x/cr_equip_arms_armor.lst"), FileFamily::Equipment);
        assert_eq!(file_family("x/b1_races.lst"), FileFamily::Race);
    }

    /// A `PinnedTree` built directly from in-memory lines (no corpus checkout on disk), for
    /// indexer unit tests that must not pay the ~75s cold build / whole-tree-load cost the live
    /// oracle checkout carries.
    pub(crate) fn tree_from_lines(files: Vec<(&str, Vec<&str>)>) -> PinnedTree {
        let mut tree = PinnedTree {
            system: GameSystem::Pathfinder1e,
            root: PathBuf::new(),
            book_paths: BTreeMap::new(),
            source_dates: BTreeMap::new(),
            files: files
                .into_iter()
                .map(|(name, lines)| LstFile {
                    rel_path: name.to_string(),
                    book: "test".to_string(),
                    family: file_family(name),
                    is_pfs: false,
                    lines: lines.into_iter().map(|s| s.to_string()).collect(),
                })
                .collect(),
            mod_index: BTreeMap::new(),
            base_index: BTreeMap::new(),
            keyed_index: BTreeMap::new(),
            define_index: BTreeMap::new(),
            bonus_var_index: BTreeMap::new(),
            class_rows: BTreeMap::new(),
            level_lines: BTreeMap::new(),
            fact_index: BTreeMap::new(),
            pfs_base_keys: BTreeSet::new(),
            pfs_mod_index: BTreeMap::new(),
            ability_category_parent: BTreeMap::new(),
            ability_category_type: BTreeMap::new(),
            ability_category_pool: BTreeMap::new(),
            armor_class_split: BTreeMap::new(),
            foreign: ForeignRows::default(),
        };
        tree.build_indexes();
        tree
    }

    /// The correction rows, read before the indexes are built: the variable is declared, each `.MOD`
    /// row reaches its record, and only a plain correction row is a [`PinnedTree::correction_row`].
    #[test]
    fn the_correction_rows_are_in_the_indexes() {
        let mut tree = tree_from_lines(vec![("book/abilities.lst", vec!["Sleuth's Luck\tKEY:Sleuth ~ Sleuth's Luck\tCATEGORY:Special Ability"])]);
        tree.files.push(correction_file());
        tree.build_indexes();
        assert!(tree.is_declared("LuckPoints"));
        let luck = tree.closure("book/abilities.lst", 1, None, "Special Ability", "Sleuth ~ Sleuth's Luck", None);
        assert!(luck.rows.iter().any(|r| r.cite == format!("{CORRECTIONS_FILE}:1") && r.tokens.contains(&("TYPE".into(), "GritShared".into()))));
        assert_eq!(tree.mods_for(FileFamily::Ability, "Special Ability", "Display Combined Grit Panache Luck").len(), 1);
        assert_eq!(tree.correction_row("Special Ability", "Display Luck Points"), Some(RowRef { file: 1, line: 3 }));
        assert_eq!(tree.correction_row("Special Ability", "Sleuth ~ Sleuth's Luck"), None);
    }

    #[test]
    fn an_overlay_rows_tokens_leave_only_as_the_whole_run() {
        let t = |k: &str, v: &str| (k.to_string(), v.to_string());
        let mut tokens = vec![t("KEY", "Brew"), t("ABILITY", "FEAT|VIRTUAL|Brew Potion"), t("DESC", "x"), t("ABILITY", "FEAT|AUTOMATIC|Extra Bombs"), t("REMOVE", "FEAT|Brew Potion")];
        let run = vec![t("DESC", "x"), t("ABILITY", "FEAT|AUTOMATIC|Extra Bombs"), t("REMOVE", "FEAT|Brew Potion")];
        assert!(super::remove_last_run(&mut tokens, &run));
        assert_eq!(tokens, vec![t("KEY", "Brew"), t("ABILITY", "FEAT|VIRTUAL|Brew Potion")]);
        // A run the tokens hold only in part is left alone.
        assert!(!super::remove_last_run(&mut tokens, &[t("KEY", "Brew"), t("DESC", "x")]));
        assert_eq!(tokens.len(), 2);
    }

    /// SD-36 Epic F1-1 -- the closure-indexer silent miss (`epic-f-class-completion.md` §0.3):
    /// eight `SUBCLASS:`/`SUBCLASSLEVEL:1` row pairs between a class's `CLASS:` header and its
    /// own level-1 self-grant must not steal `current_class` attribution, or the self-grant files
    /// under a `SUBCLASSLEVEL:1` key no real record ever looks up and silently vanishes from the
    /// class's own closure (no crash, no defect -- diagnosed on Wizard, `cr_classes.lst:277-301`).
    #[test]
    fn a_subclass_row_does_not_steal_current_class_from_its_level_lines() {
        let tree = tree_from_lines(vec![(
            "cr_classes.lst",
            vec![
                "CLASS:Wizard\tHD:6",
                "SUBCLASS:Abjurer\tCOST:0",
                "SUBCLASSLEVEL:1\tABILITY:Class|AUTOMATIC|Abjurer Bonus",
                "SUBCLASS:Evoker\tCOST:0",
                "SUBCLASSLEVEL:1\tABILITY:Class|AUTOMATIC|Evoker Bonus",
                "1\tABILITY:Class|AUTOMATIC|Wizard",
            ],
        )]);
        assert!(!tree.level_lines.contains_key("SUBCLASSLEVEL:1"), "no real class is ever keyed 'SUBCLASSLEVEL:1'; this key must not exist");
        let wizard_lines = tree.level_lines.get("WIZARD").expect("Wizard's own level-1 self-grant must attach to WIZARD");
        assert_eq!(wizard_lines.len(), 1, "exactly the one real level-1 line, not the SUBCLASS/SUBCLASSLEVEL rows");
        assert_eq!(wizard_lines[0].level, 1);
    }

    /// A genuine second `CLASS:` header row (a real continuation, e.g. Wizard's own second and
    /// third `CLASS:Wizard` declarations in the pinned oracle) still re-anchors `current_class`
    /// and is still recorded in `class_rows` -- the fix narrows what counts as a header, it does
    /// not stop recognising real ones.
    #[test]
    fn a_second_class_header_row_still_reanchors_current_class() {
        let tree = tree_from_lines(vec![(
            "cr_classes.lst",
            vec!["CLASS:Wizard\tHD:6", "CLASS:Wizard\tSPELLTYPE:Arcane", "1\tABILITY:Class|AUTOMATIC|Wizard"],
        )]);
        assert_eq!(tree.class_rows.get("WIZARD").map(Vec::len), Some(2), "two header rows, both recorded");
        let wizard_lines = tree.level_lines.get("WIZARD").unwrap();
        assert_eq!(wizard_lines.len(), 1);
    }

    /// A `.COPY=`-shaped class header (`CLASS:X.COPY=Y`) still counts as a header: the RAW-text
    /// check runs before `row_identity` strips the `CLASS:` prefix.
    #[test]
    fn a_copy_shaped_class_header_still_reanchors_current_class() {
        let tree = tree_from_lines(vec![("cr_classes.lst", vec!["CLASS:Ranger (Skirmisher).COPY=Ranger\tHD:8", "1\tABILITY:Class|AUTOMATIC|Ranger (Skirmisher)"])]);
        let lines = tree.level_lines.get("RANGER (SKIRMISHER)").expect("a .COPY= class header still re-anchors current_class");
        assert_eq!(lines.len(), 1);
    }

    /// §3.1 item 1 -- the child->parent `ABILITYCATEGORY` map, built from the tree's own rows
    /// only (never a hardcoded list).
    #[test]
    fn ability_category_parent_maps_a_child_to_its_declared_parent() {
        let tree = tree_from_lines(vec![("cr_abilitycategories.lst", vec!["ABILITYCATEGORY:Wizard Class Feature\tCATEGORY:Special Ability"])]);
        assert_eq!(tree.ability_category_parent.get("WIZARD CLASS FEATURE"), Some(&"SPECIAL ABILITY".to_string()));
    }

    /// A category that declares itself under its own `CATEGORY:` token (e.g. `Special Ability`)
    /// is not a child of anything and must not appear as one.
    #[test]
    fn ability_category_parent_excludes_a_self_referential_category() {
        let tree = tree_from_lines(vec![("cr_abilitycategories.lst", vec!["ABILITYCATEGORY:Special Ability\tCATEGORY:Special Ability"])]);
        assert!(!tree.ability_category_parent.contains_key("SPECIAL ABILITY"));
    }

    /// A child name declared under two DIFFERENT parents anywhere in the tree is ambiguous and
    /// must be left out of the map entirely -- the resolver must never guess between them.
    #[test]
    fn ability_category_parent_excludes_a_name_declared_under_two_different_parents() {
        let tree = tree_from_lines(vec![("cr_abilitycategories.lst", vec!["ABILITYCATEGORY:Weird\tCATEGORY:Special Ability", "ABILITYCATEGORY:Weird\tCATEGORY:Feat"])]);
        assert!(!tree.ability_category_parent.contains_key("WEIRD"), "two different declared parents for the same child name: ambiguous, must not guess");
    }

    /// The same child name declared with the SAME parent more than once (a real, harmless
    /// occurrence in the pinned oracle) is not ambiguous.
    #[test]
    fn ability_category_parent_tolerates_a_repeated_identical_declaration() {
        let tree = tree_from_lines(vec![("cr_abilitycategories.lst", vec!["ABILITYCATEGORY:Wizard Class Feature\tCATEGORY:Special Ability", "ABILITYCATEGORY:Wizard Class Feature\tCATEGORY:Special Ability"])]);
        assert_eq!(tree.ability_category_parent.get("WIZARD CLASS FEATURE"), Some(&"SPECIAL ABILITY".to_string()));
    }

    /// SD-36 Epic F1 merge-readiness blocker 2 -- `BONUS:VAR|<target>|...` names ONE OR MORE
    /// comma-separated target variables (real corpus shape: `Bloodrager ~ Bloodrage`'s own
    /// `BONUS:VAR|BloodrageStrBonus,BloodrageConBonus|4`, and its `Greater`/`Mighty Bloodrage`
    /// siblings' `...|2` continuations). `variable_rows` must find this ONE row under BOTH real
    /// target names, not only under the literal, unsplit `"X,Y"` string -- otherwise
    /// `resolve_variable`'s same-record-only check sees just the local `DEFINE` row for each name
    /// and silently folds a genuinely multi-record, level-scaling variable to a flat constant
    /// (diagnosed: Str froze at the base value while Con/Will, saved only by an unrelated
    /// external single-var reference elsewhere in the corpus, correctly stayed dynamic).
    #[test]
    fn variable_rows_finds_a_comma_separated_bonus_var_target_under_each_of_its_own_names() {
        let tree = tree_from_lines(vec![(
            "acg_abilities_class.lst",
            vec![
                "Bloodrage\tKEY:Bloodrager ~ Bloodrage\tCATEGORY:Special Ability\tDEFINE:BloodrageStrBonus|0\tDEFINE:BloodrageConBonus|0\tBONUS:VAR|BloodrageStrBonus,BloodrageConBonus|4",
                "Greater Bloodrage\tKEY:Bloodrager ~ Greater Bloodrage\tCATEGORY:Special Ability\tBONUS:VAR|BloodrageStrBonus,BloodrageConBonus|2",
                "Mighty Bloodrage\tKEY:Bloodrager ~ Mighty Bloodrage\tCATEGORY:Special Ability\tBONUS:VAR|BloodrageStrBonus,BloodrageConBonus|2",
            ],
        )]);
        let str_rows = tree.variable_rows("BloodrageStrBonus");
        let con_rows = tree.variable_rows("BloodrageConBonus");
        // The base row (DEFINE + BONUS:VAR, deduped to one) plus the Greater and Mighty
        // BONUS:VAR rows -- 3 distinct rows, for EACH name.
        assert_eq!(str_rows.len(), 3, "BloodrageStrBonus must be found on the base, Greater AND Mighty rows, not just the base row");
        assert_eq!(con_rows.len(), 3, "BloodrageConBonus must be found on the base, Greater AND Mighty rows, not just the base row");
        // Str and Con must see the SAME row set (both target names sit on every one of these
        // rows) -- the whole point of the bug being closed.
        assert_eq!(str_rows, con_rows);
    }

    /// SD-36 Epic F1 merge-readiness fallout: a `CATEGORY:Aligned Class` row (real PCGen shape,
    /// `isg_abilities.lst`: Inner Sea Gods' Evangelist prestige class re-exports EVERY base
    /// class's own level var under a mirror record of the same name, e.g.
    /// `BONUS:VAR|Vigilante_CFP_Level,VigilanteLVL|EvangelistLVL-1`) must NOT count toward
    /// `variable_rows`'s corpus-wide index -- it is a DIFFERENT class's (Evangelist's) own
    /// progression view, never part of the base class's own record family, and counting it
    /// defeats the in-record fold `class_chassis_sheet_rules.rs`'s empty-package `row_at` reader
    /// depends on for the base class's OWN chassis (a bare `<Class>LVL` var falling back to a
    /// cross-record `Var` there reads as an unconditional 0, not the class's real progression).
    #[test]
    fn variable_rows_excludes_an_aligned_class_minus_one_mirror_row() {
        let tree = tree_from_lines(vec![
            (
                "ui_classes.lst",
                vec!["CLASS:Vigilante\tHD:8\tDEFINE:VigilanteLVL|0\tBONUS:COMBAT|BASEAB|VigilanteLVL*3/4|TYPE=Base.REPLACE"],
            ),
            (
                "isg_abilities.lst",
                vec!["Vigilante\tCATEGORY:Aligned Class\tTYPE:Aligned Class\tBONUS:VAR|Vigilante_CFP_Level,VigilanteLVL|EvangelistLVL-1"],
            ),
        ]);
        let rows = tree.variable_rows("VigilanteLVL");
        assert_eq!(rows.len(), 1, "only the base class's own DEFINE row -- the Aligned Class mirror row is excluded: {rows:?}");
    }

    /// SD-36 Epic F1 merge-readiness blocker 1c correction: the exclusion above must not reach
    /// past the row's OWN file family. Inner Sea Gods' `Winter Witch` `CATEGORY:Aligned Class`
    /// row (real corpus shape, `abilities_rowpg.lst:24`) is the record that OWNS
    /// `WinterWitchLVL` -- no `CLASS:Winter Witch` row exists ANYWHERE in the pinned tree (the
    /// Reign of Winter Player's Guide that carries one is an Adventure Path book, outside both
    /// `system_books::BOOK_DIRS`) -- so this row must stay indexed: excluding it
    /// turns `WinterWitchLVL` into a name DEFINEd nowhere in the tree, which `resolve_variable`
    /// (`ctx.rs`) reads as C1(c) (undefined -> `Const(0)` + an `undefined-variables` defect),
    /// flattening `inner_sea_gods:ability:winter_witch#bonus1`'s caster-level bonus from
    /// `EvangelistLVL - 1 - 2` to a flat, never-scaling `-2`.
    #[test]
    fn variable_rows_keeps_an_aligned_class_row_that_owns_its_own_target_var() {
        let tree = tree_from_lines(vec![(
            "abilities_rowpg.lst",
            vec![concat!(
                "Winter Witch\tCATEGORY:Aligned Class\tTYPE:Aligned Class\t",
                "PREABILITY:1,CATEGORY=Class,Winter Witch\tBONUS:PCLEVEL|Winter Witch|EvangelistLVL-1\t",
                "BONUS:VAR|WinterWitchLVL|EvangelistLVL-1\tADD:SPELLCASTER|Witch\t",
                "BONUS:CASTERLEVEL|Witch|WinterWitchLVL-2\tBONUS:PCLEVEL|Witch|var(\"WinterWitchLVL\")-2",
            )],
        )]);
        let rows = tree.variable_rows("WinterWitchLVL");
        assert_eq!(
            rows.len(),
            1,
            "no CLASS:Winter Witch row exists anywhere in the pinned tree -- this Aligned Class row is the ONLY declarer, so it must stay indexed: {rows:?}"
        );
    }

    /// A record that holds no full token list, given only the tokens of one key (an item's
    /// `SPELLS:` line), reads its whole base row as it did before: the list does not stand for
    /// the row, so the row's bonuses, grants and description stay. A full shipped list still
    /// replaces the row.
    #[test]
    fn a_shipped_list_that_omits_a_key_of_its_base_row_reads_the_base_row() {
        let row = "Holy Blade\tTYPE:Weapon\tBONUS:VAR|SR|5\tSPELLS:Magic Item|TIMES=1|Dispel Magic\tDESC:A sword.";
        let tree = tree_from_lines(vec![("cr_equip.lst", vec![row])]);
        let own = |shipped: &[(&str, &str)]| {
            let shipped: Vec<(String, String)> = shipped.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            tree.closure("cr_equip.lst", 1, Some(&shipped), "", "Holy Blade", None).rows[0].tokens.clone()
        };
        assert_eq!(own(&[("SPELLS", "Magic Item|TIMES=1|Dispel Magic")]), tokenize_row(row).1);
        let full = [("TYPE", "Weapon"), ("BONUS", "VAR|SR|5"), ("SPELLS", "Magic Item|TIMES=1|Dispel Magic"), ("DESC", "[redacted PI]")];
        assert_eq!(own(&full), full.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>());
    }

    /// A shipped token list that already holds a `.MOD` row's tokens (the ingest folded its own
    /// book's `.MOD` row into the record) does not get that row a second time: the item's
    /// bonus and description are read once. A `.MOD` row the shipped list does not hold (another
    /// book's printing of the same item) still applies.
    #[test]
    fn a_mod_row_the_shipped_list_already_holds_is_read_once() {
        let base = "Leather Armor (Base)\tTYPE:Armor\tACCHECK:-1";
        let copy = "Leather Armor (Base).COPY=Red Armor\tEQMOD:Special Ability ~ +1 ~ Armor\tVISIBLE:YES";
        let modr = "Red Armor.MOD\tTYPE:Magic\tBONUS:SITUATION|Bluff=Feint|5|TYPE=Competence\tDESC:Red.";
        let tree = tree_from_lines(vec![("isg_equip.lst", vec![base, copy, modr])]);
        let bonus_rows = |shipped: Option<&[(String, String)]>| -> usize {
            tree.closure("isg_equip.lst", 2, shipped, "", "Red Armor", None)
                .rows
                .iter()
                .filter(|r| r.tokens.iter().any(|(k, v)| k == "BONUS" && v.starts_with("SITUATION")))
                .count()
        };
        let folded: Vec<(String, String)> = [("TYPE", "Magic"), ("DESC", "Red."), ("BONUS", "SITUATION|Bluff=Feint|5|TYPE=Competence"), ("EQMOD", "Special Ability ~ +1 ~ Armor"), ("VISIBLE", "YES")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert_eq!(bonus_rows(Some(&folded)), 1, "the folded .MOD row is read once");
        let own_only: Vec<(String, String)> = [("EQMOD", "Special Ability ~ +1 ~ Armor"), ("VISIBLE", "YES")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        assert_eq!(bonus_rows(Some(&own_only)), 1, "a .MOD row the list does not hold still applies");
        assert_eq!(bonus_rows(None), 1);
    }

    /// A record whose own row is a `.MOD` row reads the plain row it modifies first, as PCGen does:
    /// a race's `Racial Traits ~ <race>` record is converted from its `.MOD` row, and the plain row
    /// holds the race's identity template. Every `.MOD` row of the key attaches, the record's own once.
    #[test]
    fn a_mod_rows_plain_target_is_read_first() {
        let plain = "Racial Traits ~ Human\tCATEGORY:Internal\tTEMPLATE:Race ~ Human";
        let own = "CATEGORY=Internal|Racial Traits ~ Human.MOD\tDEFINE:Human_ReplaceSize|0";
        let other = "CATEGORY=Internal|Racial Traits ~ Human.MOD\tBONUS:VAR|Human_ReplaceSize|1";
        let tree = tree_from_lines(vec![("human_abilities_race.lst", vec![plain]), ("human_abilities_globalvar.lst", vec![own, other])]);
        let target = tree.mod_target("human_abilities_globalvar.lst", 1, "Racial Traits ~ Human").expect("the plain row");
        assert!(tree.mod_target("human_abilities_globalvar.lst", 1, "Fiery Body").is_none(), "a row of another key is not the record's");
        assert_eq!(tree.cite(target), "human_abilities_race.lst:1");
        let closure = tree.closure("human_abilities_race.lst", 1, None, "", "Racial Traits ~ Human", None);
        let cites: Vec<&str> = closure.rows.iter().map(|r| r.cite.as_str()).collect();
        assert_eq!(cites, ["human_abilities_race.lst:1", "human_abilities_globalvar.lst:1", "human_abilities_globalvar.lst:2"]);
        assert!(closure.rows[0].tokens.iter().any(|(k, v)| k == "TEMPLATE" && v == "Race ~ Human"));
        assert!(tree.mod_target("human_abilities_race.lst", 1, "Racial Traits ~ Human").is_none(), "a plain row modifies nothing");
    }

    /// A support file's `.MOD` row modifies a row of a book the converter does not convert (the
    /// book its `.pcc` line names by `PRECAMPAIGN:...,INCLUDES=`): that book's plain row is read
    /// first, as for a plain row in the tree, cited by its own path; none of its rows is in the tree.
    #[test]
    fn a_mod_rows_plain_target_in_an_unconverted_book_is_read_first() {
        let plain = "Divert Harm\tCATEGORY:FEAT\tTYPE:General\tBONUS:COMBAT|AC|1";
        let own = "CATEGORY=FEAT|Divert Harm.MOD\tTYPE:StyleCombatFeat";
        let mut tree = tree_from_lines(vec![("botb/support/botb_feats_bog.lst", vec![own])]);
        tree.foreign = ForeignRows::index([LstFile {
            rel_path: "bog/bog_feats.lst".into(),
            book: "bog".into(),
            family: file_family("bog_feats.lst"),
            is_pfs: false,
            lines: vec!["# a comment".into(), plain.into()],
        }]);
        assert!(tree.mod_target("botb/support/botb_feats_bog.lst", 1, "Divert Harm").is_none(), "no plain row in the tree");
        assert_eq!(tree.mod_target_cite("botb/support/botb_feats_bog.lst", 1, "Divert Harm"), Some(("bog/bog_feats.lst".to_string(), 2)));
        assert_eq!(tree.mod_target_cite("botb/support/botb_feats_bog.lst", 1, "Fiery Body"), None, "a row of another key is not the record's");
        assert!(tree.file_index("bog/bog_feats.lst").is_none(), "the unconverted book's rows stay out of the tree");
        let closure = tree.closure("bog/bog_feats.lst", 2, None, "", "Divert Harm", None);
        let cites: Vec<&str> = closure.rows.iter().map(|r| r.cite.as_str()).collect();
        assert_eq!(cites, ["bog/bog_feats.lst:2", "botb/support/botb_feats_bog.lst:1"]);
        assert!(closure.rows[0].tokens.iter().any(|(k, v)| k == "BONUS" && v == "COMBAT|AC|1"), "{:?}", closure.rows[0]);
    }

    /// The campaigns a book's `.pcc` requires: every `INCLUDES=` of a `PRECAMPAIGN:` clause, on a
    /// line of its own or on an include line; a negated clause requires nothing.
    #[test]
    fn a_pcc_names_the_campaigns_it_requires() {
        let pcc = "CAMPAIGN:Book A\nPRECAMPAIGN:1,INCLUDES=Core Book\n\
                   ABILITY:support/botb_feats_bog.lst|PRECAMPAIGN:1,INCLUDES=Book B\n\
                   ABILITY:support/x.lst|PRECAMPAIGN:2,INCLUDES=Book C,INCLUDES=Book D\n\
                   ABILITY:support/y.lst|!PRECAMPAIGN:1,INCLUDES=Not Read";
        assert_eq!(
            required_campaigns(pcc),
            ["Core Book", "Book B", "Book C", "Book D"].map(String::from).to_vec()
        );
        assert_eq!(campaign_name("SOURCELONG:x\nCAMPAIGN:Book B\tRANK:5\n"), Some("Book B".to_string()));
    }

    /// The lane tool's `needs` (`scripts/book_lane.py`) reads the same campaigns from a book's
    /// `.pcc` files as [`required_campaigns`], on every row of the book table. Skips, never
    /// false-passes, when the pinned checkout is absent.
    #[test]
    fn the_lane_tool_reads_the_same_required_campaigns_on_every_held_book() {
        let root = corpus_root();
        if !root.join(BOOKS_RELATIVE.books(GameSystem::Pathfinder1e)[0]).is_dir() {
            eprintln!("skipping: no pinned PCGen corpus checkout at {root:?}");
            return;
        }
        let repo = crate::repo_root();
        let mut compared = 0;
        for rel in system_books::BOOK_DIRS.books(GameSystem::Pathfinder1e) {
            let dir = root.join(rel);
            let mut pccs: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "pcc")).collect();
            pccs.sort();
            let mut want: Vec<String> = Vec::new();
            for name in pccs.iter().flat_map(|p| required_campaigns(&std::fs::read_to_string(p).unwrap())) {
                if !want.contains(&name) {
                    want.push(name);
                }
            }
            let out = std::process::Command::new("python3")
                .arg(repo.join("scripts/book_lane.py"))
                .args(["needs", rel])
                .env("PCGEN_CORPUS_ROOT", &root)
                .output()
                .expect("python3 runs the lane tool");
            assert!(out.status.success(), "book_lane.py needs {rel}: {}", String::from_utf8_lossy(&out.stderr));
            let got: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().map(|l| l.split('\t').next().unwrap_or("").to_string()).collect();
            assert_eq!(got, want, "{rel}");
            compared += 1;
        }
        assert!(compared > 40, "compared only {compared} books");
    }

    /// A record whose name is product identity ships a codex-named key; another
    /// book's `.MOD` row names the real spell and must still attach, matched on the name the
    /// record's own base row declares (as for classes), for every family.
    #[test]
    fn a_mod_row_attaches_to_a_record_keyed_by_a_codex_named_key() {
        let base = "Sea God's Trident\tTYPE:Divine\tCLASSES:Cleric=2";
        let modr = "Sea God's Trident.MOD\tCLASSES:Bloodrager=2";
        let tree = tree_from_lines(vec![("isg_spells.lst", vec![base]), ("aco_spells_isg.lst", vec![modr])]);
        let closure = tree.closure("isg_spells.lst", 1, None, "", "Codex-Named Unit (spell_isg_spells_lst_1)", None);
        let mods: Vec<&ClosureRow> = closure.rows.iter().filter(|r| r.kind == ClosureRowKind::Mod).collect();
        assert_eq!(mods.len(), 1, "the .MOD row attaches: {:?}", closure.rows);
        assert_eq!(mods[0].cite, "aco_spells_isg.lst:1");
    }
}
