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
    /// The row's `CATEGORY:` as written (`Internal`, or `Special Ability` for a row a creature's
    /// racial traits grant).
    pub category: String,
    /// Reached through a creature's racial-traits row (not the row itself): it converts whatever
    /// book its file is in.
    pub racial: bool,
    pub closure: Closure,
}

impl InternalFlagDecl {
    /// Whether the converted rule is held without a line of its own: an `Internal` row is
    /// (`ABILITYCATEGORY:Internal VISIBLE:NO`); a special ability a creature's racial traits grant
    /// prints as its row's `VISIBLE` says (PCGen lists the gold dragon's `Bite`, `Claw` ... `Spells`).
    pub fn holds_silently(&self) -> bool {
        self.category.eq_ignore_ascii_case(INTERNAL)
    }

    /// A racial-grant row with its own `KEY:` (`Bite <tab> KEY:Dragon ~ Bite`): PCGen names it by
    /// that key alone, never by its bare name.
    pub fn named_by_key_only(&self) -> bool {
        self.racial && self.key != self.name.to_ascii_uppercase()
    }

    /// The record the row converts as (`convert_record`'s input).
    pub fn record(&self) -> RecordRef {
        RecordRef {
            id: self.id.clone(),
            book: self.book.clone(),
            kind: INTERNAL_FLAG_KIND.into(),
            name: self.name.clone(),
            key: self.key.clone(),
            category: self.category.clone(),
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

/// What a creature's racial-traits rows grant, transitively, as `(CATEGORY, KEY)` pairs (upper):
/// starting from the `Internal` targets a race-file row names, every `ABILITY:<category>|AUTOMATIC`
/// target of an ability-family row in the set that no unit owns (`ce_abilities_race.lst:1221`, True
/// Dragon Defaults, grants the `Dragon Age Category` special ability, which grants `Dragon Age (2)`
/// ... `(12)`). A row of the same name in another category is not reached.
fn racial_grant_closure(tree: &PinnedTree, seed: &BTreeSet<String>, handed_out: &BTreeSet<(String, String)>, owned: &dyn Fn(RowRef) -> bool) -> BTreeSet<(String, String)> {
    let mut grants: BTreeMap<(String, String), Vec<(String, String)>> = BTreeMap::new();
    for (fi, file) in tree.files.iter().enumerate().filter(|(_, f)| !f.is_pfs && f.family == FileFamily::Ability) {
        for (li, raw) in file.lines.iter().enumerate() {
            let ident = row_identity(raw);
            if ident.shape != RowShape::Plain || owned(RowRef { file: fi, line: li + 1 }) {
                continue;
            }
            let targets = grants.entry((ident.category.clone(), ident.key.clone())).or_default();
            for (k, v) in tokenize_row(raw).1 {
                let (fields, _) = split_gates(&v);
                if k.trim() != "ABILITY" || fields.len() < 3 || !fields[1].trim().eq_ignore_ascii_case("AUTOMATIC") {
                    continue;
                }
                let category = fields[0].trim().to_ascii_uppercase();
                targets.extend(fields.iter().skip(2).map(|t| t.trim().to_ascii_uppercase()).filter(|t| !t.is_empty()).map(|t| (category.clone(), t)));
            }
        }
    }
    let mut out: BTreeSet<(String, String)> = seed.iter().map(|t| (INTERNAL.to_string(), t.clone())).chain(handed_out.iter().cloned()).collect();
    let mut todo: Vec<(String, String)> = out.iter().cloned().collect();
    while let Some(at) = todo.pop() {
        for next in grants.get(&at).into_iter().flatten() {
            if out.insert(next.clone()) {
                todo.push(next.clone());
            }
        }
    }
    out
}

/// Every flag row of the tree (module doc), with the defects named. `owned(row)` says whether a
/// unit owns the row; `answered(cat, key_or_name)` whether a unit or an earlier option answers
/// the pair; `answered_by_key(cat, key)` whether a unit's own KEY is the pair (a racial special ability
/// yields only to that: PCGen reads a grant by key, never by a name another row keys otherwise);
/// `handed_out` holds the `(CATEGORY, KEY)` pairs the always-held global grants
/// (`always_held::uncovered_global_grant_targets`), which convert as a creature's racial grants do.
pub fn scan(
    tree: &PinnedTree,
    owned: &dyn Fn(RowRef) -> bool,
    answered: &dyn Fn(&str, &str) -> bool,
    answered_by_key: &dyn Fn(&str, &str) -> bool,
    handed_out: &BTreeSet<(String, String)>,
) -> (Vec<InternalFlagDecl>, BTreeMap<String, Vec<String>>) {
    let named = automatic_internal_targets(tree, |_| true);
    // A creature's racial-traits row (`b1_races.lst:136`, the gold dragon's
    // `ABILITY:Internal|AUTOMATIC|Racial Traits ~ Gold Dragon`): named by a race-file row, it converts
    // with every token it carries (its `BONUS:PCLEVEL`, its variables), not only when bare.
    let racial_named = automatic_internal_targets(tree, |family| family == FileFamily::Race);
    let racial = racial_grant_closure(tree, &racial_named, handed_out, owned);
    // Every `Internal` row name (upper): a flag `X` that another row `X (Y)` extends is not converted, since a
    // reference to the unconverted `X (Y)` would then resolve as `X` with option `Y` (`b3_abilities_race.lst:278-279`:
    // `Racial Traits ~ Vulture`, and `Racial Traits ~ Vulture (Giant)`, which carries a grant).
    let internal_names: BTreeSet<String> = tree
        .files
        .iter()
        .filter(|f| !f.is_pfs && f.family == FileFamily::Ability)
        .flat_map(|f| f.lines.iter())
        .filter(|raw| row_identity(raw).category == INTERNAL)
        .map(|raw| (row_identity(raw).key, tokenize_row(raw).0.trim().to_ascii_uppercase()))
        // A row keyed otherwise (`uc_abilities_class.lst:1788`, `Darkvision (Communal) <tab> KEY:Magus
        // Spellblend ~ Darkvision (Communal)`) is never referenced by its name.
        .filter(|(key, name)| key == name)
        .map(|(_, name)| name)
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
            if ident.shape != RowShape::Plain {
                continue;
            }
            let (head, tokens) = tokenize_row(raw);
            let name = head.trim().to_string();
            let upper = name.to_ascii_uppercase();
            let in_racial = racial.contains(&(ident.category.clone(), ident.key.clone())) || (ident.category == INTERNAL && racial_named.contains(&upper));
            // A row of another category converts only as part of a creature's racial grants.
            if ident.category != INTERNAL && !in_racial {
                continue;
            }
            if !named.contains(&ident.key) && !named.contains(&upper) && !in_racial {
                continue;
            }
            // A racial-grant row with its own `KEY:` is named by that key alone: a unit of its bare name
            // (`Bite`) is another creature's, not this row (`ce_abilities_race.lst:1239`, `Dragon ~ Bite`).
            let named_by_key_only = in_racial && ident.key != upper;
            // A racial special ability yields only to a unit keyed as it is; an `Internal` row keeps yielding to
            // a unit of its name too (`ce_abilities_race.lst:261`, the `Internal` natural-attack row `Wing`).
            let yields = if in_racial && ident.category != INTERNAL {
                answered_by_key(&ident.category, &ident.key)
            } else {
                answered(&ident.category, &ident.key) || (!named_by_key_only && answered(&ident.category, &upper))
            };
            if owned(row) || yields {
                continue;
            }
            let category = tokens.iter().find(|(k, _)| k.trim() == "CATEGORY").map(|(_, v)| v.trim().to_string()).unwrap_or_else(|| "Internal".into());
            let mods = tree.mods_for(FileFamily::Ability, INTERNAL, &ident.key);
            let bare = tokens.iter().all(|(k, _)| is_identity(k))
                && mods.iter().all(|m| tokenize_row(tree.row_text(*m)).1.iter().all(|(k, _)| is_identity(k)));
            if !bare && !in_racial {
                continue;
            }
            let cite = tree.cite(row);
            // A row named by its key is never reached as `X` with option `Y` (`Crush (Huge)` beside
            // `Crush <tab> KEY:Dragon ~ Crush`).
            if !named_by_key_only && internal_names.range(format!("{upper} (")..).next().is_some_and(|n| n.starts_with(&format!("{upper} ("))) {
                defects.entry("internal-flag-extended-by-another-row".into()).or_default().push(format!("{name} ({cite})"));
                continue;
            }
            let mut id = format!("{}:{INTERNAL_FLAG_KIND}:{}", file.book, slug(&name));
            // A keyed row whose name's id is taken takes its key's (`Dragon ~ Breath Weapon` beside the
            // bare `Breath Weapon` of `ce_abilities.lst:62`).
            if named_by_key_only && seen.contains_key(&id) {
                id = format!("{}:{INTERNAL_FLAG_KIND}:{}", file.book, slug(&ident.key));
            }
            if let Some(first) = seen.get(&id) {
                defects.entry("internal-flag-id-collision".into()).or_default().push(format!("{id}: {cite} (first {first})"));
                continue;
            }
            seen.insert(id.clone(), cite);
            let closure = tree.closure(&file.rel_path, row.line, None, "", "", None);
            out.push(InternalFlagDecl { id, row, book: file.book.clone(), rel_path: file.rel_path.clone(), key: ident.key.clone(), name, category, racial: in_racial && !(ident.category == INTERNAL && racial_named.contains(&upper)), closure });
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
        let (flags, defects) = scan(&tree, &|_| false, &|_, _| false, &|_, _| false, &BTreeSet::new());
        let names: Vec<&str> = flags.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["Racial Traits ~ Gold Dragon", "Allow Vows"], "{defects:?}");
    }

    /// What a creature's racial-traits row grants automatically, and what those rows grant in
    /// turn, converts with its tokens too (`ce_abilities_race.lst:1221-1260`: the defaults row,
    /// the age-category special ability, and the age rows that carry the ability increases),
    /// unless a unit owns it. A special ability a class grants does not.
    #[test]
    fn what_a_creatures_racial_traits_grant_converts_with_its_tokens() {
        let tree = tree_from_lines(vec![
            ("x/b1_races.lst", vec!["Dragon (Gold)\tABILITY:Internal|AUTOMATIC|Racial Traits ~ Gold Dragon"]),
            ("x/cr_classes.lst", vec!["CLASS:Monk\tABILITY:Special Ability|AUTOMATIC|Ki Pool"]),
            (
                "x/ce_abilities_race.lst",
                vec![
                    "Racial Traits ~ Gold Dragon\tCATEGORY:Internal\tABILITY:Internal|AUTOMATIC|True Dragon Defaults",
                    "True Dragon Defaults\tCATEGORY:Internal\tDEFINE:DragonSizeTracker|0\tABILITY:Special Ability|AUTOMATIC|Dragon Age Category|Owned Bite",
                    "Dragon Age Category\tCATEGORY:Special Ability\tDEFINE:DragonAgeCategory|0\tABILITY:Internal|AUTOMATIC|Dragon Age (2)|PREVARGTEQ:DragonAgeCategory,2",
                    "Dragon Age (2)\tCATEGORY:Internal\tBONUS:STAT|STR|4|TYPE=Racial.STACK",
                    "Owned Bite\tCATEGORY:Special Ability\tBONUS:VAR|X|1",
                    "Ki Pool\tCATEGORY:Special Ability\tBONUS:VAR|Ki|1",
                    "Dragon Age (2)\tCATEGORY:Mythic Spell\tBONUS:VAR|Y|1",
                ],
            ),
        ]);
        let owned_line = 5;
        let (flags, defects) = scan(&tree, &|row| row.line == owned_line, &|_, _| false, &|_, _| false, &BTreeSet::new());
        let names: Vec<(&str, &str)> = flags.iter().map(|d| (d.name.as_str(), d.category.as_str())).collect();
        assert_eq!(
            names,
            [("Racial Traits ~ Gold Dragon", "Internal"), ("True Dragon Defaults", "Internal"), ("Dragon Age Category", "Special Ability"), ("Dragon Age (2)", "Internal")],
            "{defects:?}"
        );
    }

    /// A racial-grant row with its own `KEY:` is named by that key alone: a unit that answers its
    /// bare name (`Special Ability|Bite`, some other creature's bite) does not stand for it
    /// (`ce_abilities_race.lst:1239`, `Bite <tab> KEY:Dragon ~ Bite`, which True Dragon Defaults
    /// grants as `Dragon ~ Bite`). A row with no key of its own still yields to a unit of its name.
    #[test]
    fn a_racial_row_with_its_own_key_converts_though_a_unit_answers_its_name() {
        let tree = tree_from_lines(vec![
            ("x/b1_races.lst", vec!["Dragon (Gold)\tABILITY:Internal|AUTOMATIC|True Dragon Defaults", "Wolf\tABILITY:Internal|AUTOMATIC|Bite"]),
            (
                "x/ce_abilities_race.lst",
                vec![
                    "True Dragon Defaults\tCATEGORY:Internal\tABILITY:Special Ability|AUTOMATIC|Dragon ~ Bite|Claw",
                    "Bite\tKEY:Dragon ~ Bite\tCATEGORY:Special Ability\tBONUS:WEAPONPROF=Bite|DAMAGE|max(0,STR/2)",
                    "Claw\tCATEGORY:Special Ability\tBONUS:VAR|X|1",
                ],
            ),
        ]);
        let answered = |cat: &str, key: &str| cat == "SPECIAL ABILITY" && (key == "BITE" || key == "CLAW");
        let (flags, defects) = scan(&tree, &|_| false, &answered, &answered, &BTreeSet::new());
        let names: Vec<(&str, &str)> = flags.iter().map(|d| (d.name.as_str(), d.key.as_str())).collect();
        assert_eq!(names, [("True Dragon Defaults", "TRUE DRAGON DEFAULTS"), ("Bite", "DRAGON ~ BITE")], "{defects:?}");
        // Reached through the racial grants, it converts in its own file's book even though a race row
        // names an `Internal|Bite` of the same name (`mod.rs` keeps a flag only of a converted book or racial).
        assert!(flags[1].racial, "the keyed special ability is a racial-grant row");
    }

    /// A keyed racial-grant row is named by its key, so neither a same-named `Internal` row `X (Y)`
    /// nor an earlier flag of the same name stops it (`ce_abilities_race.lst:1243-1245`: `Crush`,
    /// `Tail Sweep` and `Breath Weapon`, keyed `Dragon ~ <name>`, beside the size rows `Crush (Huge)`
    /// ... and the bare `Breath Weapon` of `ce_abilities.lst:62`): it converts, under its key's id
    /// when its name's id is taken. A special ability prints its line; an `Internal` row does not.
    #[test]
    fn a_keyed_racial_row_converts_beside_a_size_row_and_a_flag_of_its_name() {
        let tree = tree_from_lines(vec![
            ("x/b1_races.lst", vec!["Dragon (Gold)\tABILITY:Internal|AUTOMATIC|True Dragon Defaults"]),
            ("x/cr_classes.lst", vec!["CLASS:Monk\tABILITY:Internal|AUTOMATIC|Breath Weapon"]),
            ("x/ce_abilities.lst", vec!["Breath Weapon\tCATEGORY:Internal"]),
            (
                "x/ce_abilities_race.lst",
                vec![
                    "True Dragon Defaults\tCATEGORY:Internal\tABILITY:Special Ability|AUTOMATIC|Dragon ~ Crush|Dragon ~ Breath Weapon",
                    "Crush (Huge)\tCATEGORY:Internal\tTYPE:NaturalAttack",
                    "Crush\tKEY:Dragon ~ Crush\tCATEGORY:Special Ability\tDEFINE:CrushDC|0",
                    "Breath Weapon\tKEY:Dragon ~ Breath Weapon\tCATEGORY:Special Ability\tDEFINE:BreathWeaponLine|0",
                ],
            ),
        ]);
        let (flags, defects) = scan(&tree, &|_| false, &|_, _| false, &|_, _| false, &BTreeSet::new());
        let ids: Vec<(&str, bool)> = flags.iter().map(|d| (d.id.as_str(), d.holds_silently())).collect();
        assert_eq!(
            ids,
            [
                ("test:internal_flag:breath_weapon", true),
                ("test:internal_flag:true_dragon_defaults", true),
                ("test:internal_flag:crush", false),
                ("test:internal_flag:dragon_breath_weapon", false),
            ],
            "{defects:?}"
        );
    }

    /// An ability the always-held global hands out (`handed_out`: `ce_abilities_race.lst:32`,
    /// `Darkvision` once `DarkvisionRange` reaches 1; `:1660`, `Fire Traits` for the `Fire`
    /// subtype) converts as a racial grant does, with what it grants in turn (`:1705`, `Fire Traits`
    /// grants `Immunity to Fire`, which a unit answers, and `Vulnerability to Cold`). A special
    /// ability prints as its row says. An `Internal` row `X (Y)` keyed otherwise does not extend it
    /// (`uc_abilities_class.lst:1788`, `Darkvision (Communal) <tab> KEY:Magus Spellblend ~ ...`).
    #[test]
    fn an_ability_the_global_hands_out_converts_with_what_it_grants() {
        let tree = tree_from_lines(vec![(
            "x/ce_abilities_race.lst",
            vec![
                "Darkvision\tKEY:Darkvision\tCATEGORY:Special Ability\tDEFINE:DarkvisionRange|0\tDESC:Range %1 ft.|DarkvisionRange",
                "Fire Traits\tCATEGORY:Special Ability\tVISIBLE:NO\tABILITY:Special Ability|AUTOMATIC|Immunity to Fire|Vulnerability to Cold",
                "Immunity to Fire\tCATEGORY:Special Ability\tDESC:You never take fire damage.",
                "Vulnerability to Cold\tCATEGORY:Special Ability\tDESC:You take half again as much damage from Cold.",
                "Elf Traits\tCATEGORY:Special Ability\tVISIBLE:NO",
                "Darkvision (Communal)\tKEY:Magus Spellblend ~ Darkvision (Communal)\tCATEGORY:Internal",
            ],
        )]);
        let handed_out: BTreeSet<(String, String)> = [("SPECIAL ABILITY", "DARKVISION"), ("SPECIAL ABILITY", "FIRE TRAITS")].map(|(c, k)| (c.to_string(), k.to_string())).into();
        // `Immunity to Fire` is a unit's key; `Darkvision` only a unit's name (`apg_abilities_class.lst:1607`,
        // `Darkvision <tab> KEY:Keen Senses ~ Darkvision`), which PCGen never reads for the key `Darkvision`.
        let answered = |cat: &str, key: &str| cat == "SPECIAL ABILITY" && (key == "IMMUNITY TO FIRE" || key == "DARKVISION");
        let by_key = |cat: &str, key: &str| cat == "SPECIAL ABILITY" && key == "IMMUNITY TO FIRE";
        let (flags, defects) = scan(&tree, &|_| false, &answered, &by_key, &handed_out);
        let ids: Vec<(&str, bool, bool)> = flags.iter().map(|d| (d.id.as_str(), d.racial, d.holds_silently())).collect();
        assert_eq!(
            ids,
            [("test:internal_flag:darkvision", true, false), ("test:internal_flag:fire_traits", true, false), ("test:internal_flag:vulnerability_to_cold", true, false)],
            "{defects:?}"
        );
    }
}
