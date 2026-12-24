//! SD-36 F1c-3, defect D6: a player's pick into an ability pool, linked at ingest to the options
//! the pool offers.
//!
//! PCGen's `BONUS:ABILITYPOOL|<Category>|<n>` hands out `<n>` picks in a child
//! `ABILITYCATEGORY` whose members are every ability of its parent `CATEGORY:` carrying all of its
//! `TYPE:` tags (`cr_abilitycategories.lst:136`, `Simple Weapon Proficiency Choice` ->
//! `CATEGORY:Special Ability TYPE:SingleSimpleWeaponProficiency`). The converter writes the pick
//! as `target: Pool(<category slug>)` and, before this, no link from that pool to its members:
//! the member's converted `pool` is its parent category's slug, so no converted rule named the
//! pick's pool, and a reader could not see what the pick offers.
//!
//! One rule, no per-class case: a pick (non-zero `Pool` target, no `offers` of its own) whose
//! pool is a child category with a `TYPE:` filter, whose filter selects EXACTLY ONE converted
//! record, and whose one member offers a weapon choice resolved at ingest to oracle
//! weapon-proficiency names (`convert::weapon_choice_options`), gets
//! `offers: { id: <pick>, count: <pick value>, from: Rules { pool: <parent slug>, tags: <TYPE
//! tags> } }` -- the same `OptionSet::Rules` shape `CHOOSE:ABILITYSELECTION` already converts
//! to. The pick is then a weapon choice with named options, not an unlinked pool.
//!
//! Pools with several members (a bonus-feat list where one feat grants a proficiency), pools
//! whose member's weapon options depend on the character (`PC`, a deity's weapon) and every
//! non-weapon pool are left as they were, and named by mechanism in the F1c-3 receipt.

use std::collections::{BTreeMap, BTreeSet};

use codex::rules_core::sheet_rule::{Applies, Choice, Expr, OptionSet, SheetRule, SheetValue};

use super::closure::PinnedTree;
use super::ctx::slug;
use super::weapon_membership::WeaponMembershipIndex;

/// The child-category views the tree declares: pool slug -> (parent pool slug, `TYPE:` tags).
/// Two categories whose names slug alike are left out (never guessed).
pub fn category_views(tree: &PinnedTree) -> BTreeMap<String, (String, Vec<String>)> {
    let mut out: BTreeMap<String, Option<(String, Vec<String>)>> = BTreeMap::new();
    for (name, tags) in &tree.ability_category_type {
        let Some(parent) = tree.ability_category_parent.get(name) else { continue };
        let view = (slug(parent), tags.clone());
        out.entry(slug(name)).and_modify(|v| {
            if v.as_ref() != Some(&view) {
                *v = None;
            }
        }).or_insert(Some(view));
    }
    out.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect()
}

/// Whether `rule` carries every tag in `tags` (case-insensitive, as PCGen matches `TYPE`).
fn carries_all(rule: &SheetRule, tags: &[String]) -> bool {
    tags.iter().all(|t| rule.tags.iter().any(|o| o.eq_ignore_ascii_case(t)))
}

/// A rule that offers a weapon choice resolved to oracle weapon-proficiency names.
pub fn offers_resolved_weapons(rule: &SheetRule, membership: &WeaponMembershipIndex) -> bool {
    match rule.offers.as_ref().map(|o| &o.from) {
        Some(OptionSet::Weapons(names)) => !names.is_empty() && names.iter().all(|n| membership.weapon_named(n).is_some()),
        _ => false,
    }
}

/// Link every qualifying pick in `files` (see the module doc). Returns the ids of the picks
/// linked.
pub fn link_weapon_choice_pools(
    views: &BTreeMap<String, (String, Vec<String>)>,
    membership: &WeaponMembershipIndex,
    files: &mut BTreeMap<String, Vec<SheetRule>>,
) -> Vec<String> {
    // Principal rules by their own pool.
    let mut by_pool: BTreeMap<&str, Vec<&SheetRule>> = BTreeMap::new();
    for rules in files.values() {
        for rule in rules.iter().filter(|r| !r.id.contains('#')) {
            by_pool.entry(rule.pool.as_str()).or_default().push(rule);
        }
    }
    let mut links: BTreeMap<String, Choice> = BTreeMap::new();
    for rules in files.values() {
        for pick in rules {
            let Some(codex::rules_core::sheet_rule::BonusTarget::Pool(pool)) = &pick.target else { continue };
            let SheetValue::Number(count) = &pick.value else { continue };
            if matches!(count, Expr::Const(0)) || pick.offers.is_some() || by_pool.contains_key(pool.as_str()) {
                continue;
            }
            let Some((parent, tags)) = views.get(pool) else { continue };
            let members: Vec<&&SheetRule> =
                by_pool.get(parent.as_str()).into_iter().flatten().filter(|m| carries_all(m, tags)).collect();
            let [member] = members.as_slice() else { continue };
            if !offers_resolved_weapons(member, membership) {
                continue;
            }
            links.insert(
                pick.id.clone(),
                Choice {
                    id: pick.id.clone(),
                    count: count.clone(),
                    from: OptionSet::Rules { pool: parent.clone(), tags: tags.clone(), requires: Applies::Always },
                },
            );
        }
    }
    for rules in files.values_mut() {
        for rule in rules.iter_mut() {
            if let Some(choice) = links.get(&rule.id) {
                rule.offers = Some(choice.clone());
            }
        }
    }
    links.into_keys().collect()
}

/// The `BonusTarget::Other` word `convert.rs` writes for `BONUS:DOMAIN|NUMBER|<n>`.
pub const DOMAIN_COUNT_TARGET: &str = "domains";

/// What [`link_pool_choices`] linked, by the oracle token that hands out the pick.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PoolChoices {
    /// `BONUS:ABILITYPOOL|<C>|<n>` picks now offering the members of `<C>`.
    pub ability_pools: Vec<String>,
    /// `BONUS:DOMAIN|NUMBER|<n>` lines now offering the domains.
    pub domain_counts: Vec<String>,
}

/// SD-36 F4pre (FS-21): a selection pool the oracle fills becomes a converted CHOICE.
///
/// The oracle hands out a pick among a category's objects by two tokens:
///
/// - `BONUS:ABILITYPOOL|<C>|<n>` -- `<n>` picks in the ability category `<C>`, whose members are
///   every ability of its parent `CATEGORY:` carrying all of its `TYPE:` tags
///   (`acg_abilities_class.lst:1386`, `Shaman ~ Spirit`: `BONUS:ABILITYPOOL|Shaman Spirit|1`;
///   `acg_abilitycategories.lst:100`, `Shaman Spirit` = `CATEGORY:Special Ability
///   TYPE:ShamanSpirit`);
/// - `BONUS:DOMAIN|NUMBER|<n>` -- `<n>` picks among the domains (`cr_classes.lst:55`,
///   `CLASS:Cleric ... BONUS:DOMAIN|NUMBER|ClericDomainCount`, `BONUS:VAR|ClericDomainCount|2`).
///
/// ONE rule over both, D6's shape without its single-member-weapon restriction: every such pick
/// (a non-zero count, no `offers` of its own) gets `offers: { id: <pick>, count: <pick value>,
/// from: <the category's members> }` -- `Rules { pool: <parent slug>, tags: <TYPE tags> }` for an
/// ability category with a `TYPE:` filter that selects at least one converted record,
/// `Domains` for the domain count. The options are the member records themselves, which carry
/// their own grants (the Battle spirit's `ABILITY:` edges, the Air domain's `Core Domain ~ Air
/// Domain`), so the engine holds a recorded option under a held choice
/// (`sheet_rule::held_set`) and each member line at the level the record states.
///
/// No member edge is written: the option set names the members, and a category the size of the
/// feat list would otherwise carry one `Granter::Choice` edge per member per pick (measured in
/// the F4pre receipt). Left out, as before: a pool whose name is itself a parent category, a
/// category with no `TYPE:` view (or two that slug alike), a filter selecting no converted
/// record, a negative count (a record spending a pick it fills itself).
pub fn link_pool_choices(views: &BTreeMap<String, (String, Vec<String>)>, files: &mut BTreeMap<String, Vec<SheetRule>>) -> PoolChoices {
    let mut by_pool: BTreeMap<&str, Vec<&SheetRule>> = BTreeMap::new();
    for rules in files.values() {
        for rule in rules.iter().filter(|r| !r.id.contains('#')) {
            by_pool.entry(rule.pool.as_str()).or_default().push(rule);
        }
    }
    let mut out = PoolChoices::default();
    let mut links: BTreeMap<String, Choice> = BTreeMap::new();
    for rules in files.values() {
        for pick in rules {
            if pick.offers.is_some() {
                continue;
            }
            let SheetValue::Number(count) = &pick.value else { continue };
            if matches!(count, Expr::Const(n) if *n <= 0) {
                continue;
            }
            let from = match &pick.target {
                Some(codex::rules_core::sheet_rule::BonusTarget::Pool(pool)) => {
                    if by_pool.contains_key(pool.as_str()) {
                        continue;
                    }
                    let Some((parent, tags)) = views.get(pool) else { continue };
                    if !by_pool.get(parent.as_str()).into_iter().flatten().any(|m| carries_all(m, tags)) {
                        continue;
                    }
                    out.ability_pools.push(pick.id.clone());
                    OptionSet::Rules { pool: parent.clone(), tags: tags.clone(), requires: Applies::Always }
                }
                Some(codex::rules_core::sheet_rule::BonusTarget::Other(t)) if t == DOMAIN_COUNT_TARGET => {
                    out.domain_counts.push(pick.id.clone());
                    OptionSet::Domains
                }
                _ => continue,
            };
            links.insert(pick.id.clone(), Choice { id: pick.id.clone(), count: count.clone(), from });
        }
    }
    for rules in files.values_mut() {
        for rule in rules.iter_mut() {
            if let Some(choice) = links.get(&rule.id) {
                rule.offers = Some(choice.clone());
            }
        }
    }
    out.ability_pools.sort();
    out.domain_counts.sort();
    out
}

/// The member filter of a child ability category whose picks carry no `offers` (`_pool_members.json`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PoolMembers {
    /// The records of this package pool (the parent category's slug) ...
    pub member_pool: String,
    /// ... carrying ANY of these tags (case-insensitive): `TYPE:A.B` is either type
    /// (`AbilityCategory.populate`), which `OptionSet::Rules` (every tag) cannot say ...
    pub any_tags: Vec<String>,
    /// ... and every rule its `ABILITYLIST:` names, resolved to converted ids.
    pub rules: Vec<String>,
}

/// Every `ABILITYCATEGORY:` declaration with a parent: slug -> (parent name, `TYPE:` tags, `ABILITYLIST:` keys).
pub type CategoryDeclarations = BTreeMap<String, CategoryDeclaration>;
/// One declaration: (parent name, `TYPE:` tags, `ABILITYLIST:` keys).
pub type CategoryDeclaration = (String, Vec<String>, Vec<String>);

/// The [`CategoryDeclarations`] of `tree`.
/// Declarations of one slug merge (tags and keys unite). One slug declared under two parents takes the
/// declarations of the newest printing (`SOURCEDATE:`, the supersession ruling, `reprint.rs`): the Viking Bonus
/// Feat of `uw_abilitycategories.lst:47` over `potn_abilitycategories.lst:12`. With no single newest
/// book (a book undated, or one date) it is left out.
pub fn category_declarations(tree: &PinnedTree) -> CategoryDeclarations {
    let mut out: BTreeMap<String, Option<CategoryDeclaration>> = BTreeMap::new();
    // slug -> (book, parent) pairs, to settle a slug declared under two parents.
    let mut parents: BTreeMap<String, BTreeSet<(&str, String)>> = BTreeMap::new();
    for file in tree.files.iter().filter(|f| !f.is_pfs) {
        for raw in &file.lines {
            let (head, tokens) = super::closure::tokenize_row(raw);
            let Some(name) = head.trim().strip_prefix("ABILITYCATEGORY:").map(str::trim).filter(|n| !n.is_empty()) else { continue };
            let parent = tokens.iter().find(|(k, _)| k.eq_ignore_ascii_case("CATEGORY")).map(|(_, v)| v.trim()).filter(|p| !p.is_empty() && !p.eq_ignore_ascii_case(name));
            if let Some(parent) = parent {
                parents.entry(slug(name)).or_default().insert((file.book.as_str(), parent.to_ascii_uppercase()));
            }
        }
    }
    // The parent of the one newest book, for a slug its books declare under two parents.
    let newest_parent = |books: &BTreeSet<(&str, String)>| -> Option<String> {
        let dated: Vec<(&String, &String)> = books.iter().map(|(book, parent)| tree.source_dates.get(*book).map(|d| (d, parent))).collect::<Option<_>>()?;
        let latest = dated.iter().map(|(d, _)| *d).max()?;
        match dated.iter().filter(|(d, _)| *d == latest).collect::<Vec<_>>()[..] {
            [(_, parent)] => Some((*parent).clone()),
            _ => None,
        }
    };
    let settled: BTreeMap<String, String> = parents
        .iter()
        .filter(|(_, books)| books.iter().map(|(_, parent)| parent).collect::<BTreeSet<_>>().len() > 1)
        .filter_map(|(s, books)| newest_parent(books).map(|p| (s.clone(), p)))
        .collect();
    for file in tree.files.iter().filter(|f| !f.is_pfs) {
        for raw in &file.lines {
            let (head, tokens) = super::closure::tokenize_row(raw);
            let Some(name) = head.trim().strip_prefix("ABILITYCATEGORY:").map(str::trim).filter(|n| !n.is_empty()) else { continue };
            let token = |key: &'static str| tokens.iter().filter(move |(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.trim());
            let Some(parent) = token("CATEGORY").next().filter(|p| !p.is_empty() && !p.eq_ignore_ascii_case(name)) else { continue };
            if settled.get(&slug(name)).is_some_and(|newest| !newest.eq_ignore_ascii_case(parent)) {
                continue;
            }
            let tags: Vec<String> = token("TYPE").flat_map(|v| v.split('.')).map(str::trim).filter(|t| !t.is_empty() && *t != "*").map(str::to_string).collect();
            let keys: Vec<String> = token("ABILITYLIST").flat_map(|v| v.split('|')).map(str::trim).filter(|k| !k.is_empty()).map(str::to_string).collect();
            let entry = out.entry(slug(name)).or_insert_with(|| Some((parent.to_string(), Vec::new(), Vec::new())));
            match entry {
                Some((p, t, k)) if p.eq_ignore_ascii_case(parent) => {
                    t.extend(tags.into_iter().filter(|x| !t.contains(x)).collect::<Vec<_>>());
                    k.extend(keys.into_iter().filter(|x| !k.contains(x)).collect::<Vec<_>>());
                }
                _ => *entry = None,
            }
        }
    }
    out.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect()
}

/// A category named after a record whose name is product identity (`<name>` or `<name> Focus`) is
/// granted in the shipped data under that record's neutral identifier where its name stood:
/// each such declaration also answers that spelling. `renamed` is (neutral identifier, slug of the
/// name the record's source row declares).
pub fn alias_renamed_category_names(decls: &mut CategoryDeclarations, renamed: impl IntoIterator<Item = (String, String)>) {
    for (neutral, source) in renamed {
        let aliases: Vec<(String, CategoryDeclaration)> = decls
            .range(source.clone()..)
            .take_while(|(slug, _)| slug.starts_with(&source))
            .filter(|(slug, _)| slug.len() == source.len() || slug[source.len()..].starts_with('_'))
            .map(|(slug, decl)| (format!("{neutral}{}", &slug[source.len()..]), decl.clone()))
            .collect();
        for (alias, decl) in aliases {
            decls.entry(alias).or_insert(decl);
        }
    }
}

/// A category tag that joins a renamed record's source name into one word (`<Name>Domain`) is
/// shipped on the category's members with the record's neutral identifier where the name stood: each
/// such tag is also answered in that spelling. `renamed` maps a joined source name (upper, letters and
/// digits) to the record's neutral identifier; a name shorter than six letters is never read inside
/// a tag, and a name is read only as whole words of the tag (it starts at a capital and the next
/// letter, if any, is a capital).
pub fn neutralize_category_tags(decls: &mut CategoryDeclarations, renamed: &BTreeMap<String, String>) {
    for (_, tags, _) in decls.values_mut() {
        let mut neutral: Vec<String> = Vec::new();
        for tag in tags.iter() {
            let upper = tag.to_ascii_uppercase();
            let bytes = tag.as_bytes();
            let whole_words = |at: usize, len: usize| {
                (at == 0 || bytes[at].is_ascii_uppercase()) && bytes.get(at + len).is_none_or(|next| !next.is_ascii_lowercase())
            };
            for (name, identifier) in renamed.iter().filter(|(name, _)| name.len() >= 6) {
                if let Some(at) = upper.find(name.as_str()).filter(|at| whole_words(*at, name.len())) {
                    let spelled = format!("{}{identifier}{}", &tag[..at], &tag[at + name.len()..]);
                    if !tags.contains(&spelled) && !neutral.contains(&spelled) {
                        neutral.push(spelled);
                    }
                }
            }
        }
        tags.extend(neutral);
    }
}

/// One Internal row's choice: (chosen category, listed names), or `None` when it does not choose and grant plain names.
type ChosenList = Option<(String, Vec<String>)>;

/// STC-45 E6.10: a category whose `TYPE:` tags no converted record of its parent carries, and whose tagged
/// rows are all `CATEGORY:Internal` choosers of one category that grant what they choose
/// (`CHOOSE:ABILITYSELECTION|<C>|<names>` + `ABILITY:<C>|AUTOMATIC|%LIST`), offers the records those rows
/// list: its declaration becomes `(<C>, no tags, <names>)`. The oracle's Bellflower Training Feat
/// (`scom_abilitycategories.lst:75`, parent `Class Feature`) has one member, an Internal row listing seven
/// feats (`scom_abilities_class.lst:803`), so PCGen offers nothing; the record states the seven feats.
/// A row naming its options by anything but plain names (`TYPE=`, `ALL`) leaves the category as it is.
pub fn read_internal_choosers_through<'a>(rows: impl IntoIterator<Item = &'a str>, decls: &mut CategoryDeclarations, files: &BTreeMap<String, Vec<SheetRule>>) {
    // tag (upper) -> per Internal row carrying it: Some((chosen category, names)) when it chooses and grants plain names.
    let mut choosers: BTreeMap<String, Vec<ChosenList>> = BTreeMap::new();
    for raw in rows {
        if super::closure::row_identity(raw).category != "INTERNAL" {
            continue;
        }
        let (_, tokens) = super::closure::tokenize_row(raw);
        let values = |key: &'static str| tokens.iter().filter(move |(k, _)| k == key).map(|(_, v)| v.trim());
        let choice = values("CHOOSE").find_map(|v| {
            let fields: Vec<&str> = v.split('|').map(str::trim).collect();
            let [sel, category, names @ ..] = fields.as_slice() else { return None };
            let plain = !names.is_empty() && names.iter().all(|n| !n.is_empty() && !n.contains(['=', '[', '%', '.']) && !n.eq_ignore_ascii_case("ALL"));
            (sel.eq_ignore_ascii_case("ABILITYSELECTION") && plain).then(|| (category.to_string(), names.iter().map(|n| n.to_string()).collect::<Vec<_>>()))
        });
        let granted = |category: &str| {
            values("ABILITY").any(|v| {
                let f: Vec<&str> = v.split('|').map(str::trim).collect();
                f.len() >= 3 && f[0].eq_ignore_ascii_case(category) && f[1].eq_ignore_ascii_case("AUTOMATIC") && f[2..].contains(&"%LIST")
            })
        };
        let choice = choice.filter(|(category, _)| granted(category));
        for tag in values("TYPE").flat_map(|v| v.split('.')).map(str::trim).filter(|t| !t.is_empty()) {
            choosers.entry(tag.to_ascii_uppercase()).or_default().push(choice.clone());
        }
    }
    for (parent, tags, keys) in decls.values_mut() {
        let parent_pool = slug(parent);
        let filled = files.values().flatten().any(|r| r.pool == parent_pool && r.tags.iter().any(|t| tags.iter().any(|x| x.eq_ignore_ascii_case(t))));
        if tags.is_empty() || !keys.is_empty() || filled {
            continue;
        }
        let rows: Vec<&ChosenList> = tags.iter().filter_map(|t| choosers.get(&t.to_ascii_uppercase())).flatten().collect();
        let Some(Some((category, _))) = rows.first() else { continue };
        if !rows.iter().all(|r| r.as_ref().is_some_and(|(c, _)| c.eq_ignore_ascii_case(category))) {
            continue;
        }
        let mut names: Vec<String> = Vec::new();
        for (_, listed) in rows.iter().copied().flatten() {
            names.extend(listed.iter().filter(|n| !names.contains(n)).cloned().collect::<Vec<_>>());
        }
        *parent = category.clone();
        tags.clear();
        *keys = names;
    }
}

/// SD-43 E3.14: the member filter of every pool a converted rule grants (a positive `Pool` target) whose
/// grants carry no `offers` of records -- a `TYPE:A.B` category (either type) or an `ABILITYLIST:` one, which the
/// single-`Rules` offer [`link_pool_choices`] writes cannot express. `resolve(parent, key)` names the
/// converted rule an `ABILITYLIST:` key is; a key it cannot name is left out (never guessed). A pool whose
/// name is itself a parent category, or whose filter is empty, is left out.
pub fn pool_member_filters(
    decls: &CategoryDeclarations,
    resolve: impl Fn(&str, &str) -> Option<String>,
    files: &BTreeMap<String, Vec<SheetRule>>,
) -> BTreeMap<String, PoolMembers> {
    use codex::rules_core::sheet_rule::BonusTarget;
    let rules = || files.values().flatten();
    let own_pools: std::collections::BTreeSet<&str> = rules().filter(|r| !r.id.contains('#')).map(|r| r.pool.as_str()).collect();
    // pool -> (granted a positive count, some grant offers members). Only an offer of records lists members (the
    // engine's `ability_budget::pool_offer`): the Lantern Bearer's `Favored Enemy` grant offers its +2 to +4 bonus.
    let mut grants: BTreeMap<&str, (bool, bool)> = BTreeMap::new();
    for rule in rules() {
        let (Some(BonusTarget::Pool(pool)), SheetValue::Number(count)) = (&rule.target, &rule.value) else { continue };
        let entry = grants.entry(pool.as_str()).or_default();
        entry.0 |= !matches!(count, Expr::Const(n) if *n <= 0);
        entry.1 |= rule.offers.as_ref().is_some_and(|offer| matches!(offer.from, OptionSet::Rules { .. } | OptionSet::Domains));
    }
    let mut out = BTreeMap::new();
    for (pool, (positive, offered)) in grants {
        let Some((parent, tags, keys)) = decls.get(pool) else { continue };
        if !positive || offered || own_pools.contains(pool) {
            continue;
        }
        let mut members: Vec<String> = keys.iter().filter_map(|key| resolve(parent, key)).collect();
        members.sort();
        members.dedup();
        if tags.is_empty() && members.is_empty() {
            continue;
        }
        out.insert(pool.to_string(), PoolMembers { member_pool: slug(parent), any_tags: tags.clone(), rules: members });
    }
    out
}

/// SD-36 F6c: a `BONUS:DOMAIN|NUMBER` count on a CLASS record whose class grants its domains
/// itself -- some domain record carries that class's own automatic grant (`Granter::Class`, the
/// class's `DOMAIN:` rows) -- is the oracle's slot for those grants, not a pick the player makes:
/// the granted records hold and print under their own labels. ONE rule, no class named: such a
/// count keeps no `offers` and does not print (`print: false`). Measured: the shaman's count
/// (`acg_classes.lst:221` `BONUS:DOMAIN|NUMBER|1`), whose ten `DOMAIN:<X> (Spirit)` rows
/// (`acg_classes.lst:259-268`) are its spirit-magic lists (ACG p.35: the shaman takes a spirit,
/// never a domain). The domain records such a class alone grants (every `granted_by` edge is that
/// class's automatic grant) are the oracle's filler for that slot, not domains the character takes:
/// they stay held but print no line of their own (`print: false`) -- the class feature whose
/// holding gates the grant prints the rule once (the shaman's `Life (Spirit)` spirit prints its
/// spirit-magic spells; its `Life (Spirit)` DOMAIN record carries no prose). Runs after the grant
/// edges are attached. Returns the count rule ids withheld and the domain records unprinted.
pub fn withhold_class_granted_domain_counts(files: &mut BTreeMap<String, Vec<SheetRule>>) -> (Vec<String>, Vec<String>) {
    use codex::rules_core::sheet_rule::{split_rule_id, Granter};
    let mut granting: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for rules in files.values() {
        for rule in rules.iter().filter(|r| !r.id.contains('#') && split_rule_id(&r.id).1 == "domain") {
            for g in &rule.granted_by {
                if let Granter::Class { id, .. } = &g.by {
                    granting.insert(id.clone());
                }
            }
        }
    }
    let mut withheld = Vec::new();
    for rules in files.values_mut() {
        for rule in rules.iter_mut() {
            let (_, kind, owner) = split_rule_id(&rule.id);
            let is_domain_count = rule.offers.as_ref().is_some_and(|o| matches!(o.from, OptionSet::Domains) && o.id == rule.id)
                && matches!(&rule.target, Some(codex::rules_core::sheet_rule::BonusTarget::Other(t)) if t == DOMAIN_COUNT_TARGET);
            if kind == "class" && is_domain_count && granting.contains(owner) {
                rule.offers = None;
                rule.print = false;
                withheld.push(rule.id.clone());
            }
        }
    }
    let withheld_classes: std::collections::BTreeSet<String> =
        withheld.iter().map(|id| split_rule_id(id).2.to_owned()).collect();
    let mut unprinted = Vec::new();
    for rules in files.values_mut() {
        for rule in rules.iter_mut().filter(|r| !r.id.contains('#') && split_rule_id(&r.id).1 == "domain") {
            let only_withheld_class = !rule.granted_by.is_empty()
                && rule.granted_by.iter().all(|g| matches!(&g.by, Granter::Class { id, .. } if withheld_classes.contains(id)));
            if only_withheld_class && rule.print {
                rule.print = false;
                unprinted.push(rule.id.clone());
            }
        }
    }
    withheld.sort();
    unprinted.sort();
    (withheld, unprinted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex::rules_core::sheet_rule::{BonusTarget, Subject};

    /// A category named after a record whose name is product identity (`Pathfinders Past Focus`) is
    /// granted, in the shipped data, under that record's neutral key (`Codex-Named Unit (<coordinates>)
    /// Focus`): the declaration answers the neutral spelling too. A category whose name only begins
    /// with the same letters (`Pathfinders Pasta`) is not the record's.
    /// A member of `Varisian Pilgrim Domain Choice` ships its `VarisianPilgrimDomain` tag with the
    /// archetype's neutral identifier where the archetype's name stood; the category's member filter
    /// answers both spellings, and a tag naming no renamed record is left as it is.
    #[test]
    fn a_category_tag_joining_a_renamed_records_name_also_answers_its_neutral_spelling() {
        let mut decls: CategoryDeclarations = [
            ("pilgrim_domain_choice".to_string(), ("Special Ability".to_string(), vec!["VarisianPilgrimDomain".to_string()], Vec::new())),
            ("other".to_string(), ("Special Ability".to_string(), vec!["Domain".to_string()], Vec::new())),
        ]
        .into_iter()
        .collect();
        let renamed: BTreeMap<String, String> = [("VARISIANPILGRIM".to_string(), "codex_named_unit_class_feature_x_lst_187".to_string())].into_iter().collect();
        neutralize_category_tags(&mut decls, &renamed);
        assert_eq!(decls["pilgrim_domain_choice"].1, vec!["VarisianPilgrimDomain".to_string(), "codex_named_unit_class_feature_x_lst_187Domain".to_string()]);
        assert_eq!(decls["other"].1, vec!["Domain".to_string()]);
        let mut inside_a_word: CategoryDeclarations =
            [("revelation".to_string(), ("Special Ability".to_string(), vec!["GeneralRevelation".to_string()], Vec::new()))].into_iter().collect();
        neutralize_category_tags(&mut inside_a_word, &[("GENERALR".to_string(), "codex_named_unit_x_1".to_string())].into_iter().collect());
        assert_eq!(inside_a_word["revelation"].1, vec!["GeneralRevelation".to_string()], "a name is never read inside a word of the tag");
    }

    fn tree_of(files: &[(&str, &str)], dates: &[(&str, &str)]) -> PinnedTree {
        use super::super::closure::{FileFamily, LstFile};
        PinnedTree {
            system: codex::rules_core::game_system::GameSystem::Pathfinder1e,
            root: std::path::PathBuf::new(),
            book_paths: BTreeMap::new(),
            source_dates: dates.iter().map(|(b, d)| (b.to_string(), d.to_string())).collect(),
            files: files
                .iter()
                .map(|(book, line)| LstFile { rel_path: format!("{book}/x_abilitycategories.lst"), book: book.to_string(), family: FileFamily::Other, is_pfs: false, lines: vec![line.to_string()] })
                .collect(),
            mod_index: BTreeMap::new(),
            base_index: BTreeMap::new(),
            keyed_index: BTreeMap::new(),
            define_index: BTreeMap::new(),
            bonus_var_index: BTreeMap::new(),
            class_rows: BTreeMap::new(),
            level_lines: BTreeMap::new(),
            fact_index: BTreeMap::new(),
            pfs_base_keys: Default::default(),
            pfs_mod_index: BTreeMap::new(),
            ability_category_parent: BTreeMap::new(),
            ability_category_type: BTreeMap::new(),
            ability_category_pool: BTreeMap::new(),
            armor_class_split: BTreeMap::new(),
            foreign: Default::default(),
        }
    }

    /// One category declared by two books under two parents (Viking Bonus Feat: `CATEGORY:FEAT` in
    /// `uw_abilitycategories.lst:47`, `CATEGORY:Special Ability` in `potn_abilitycategories.lst:12`) takes the
    /// newest printing's declaration (`SOURCEDATE:`); with no single newest date it is left out.
    #[test]
    fn a_category_declared_under_two_parents_takes_the_newest_printing() {
        let older = ("older", "ABILITYCATEGORY:Viking Bonus Feat\tCATEGORY:Special Ability\tTYPE:VikingBonusFeatChoice");
        let newer = ("newer", "ABILITYCATEGORY:Viking Bonus Feat\tCATEGORY:FEAT\tTYPE:VikingBonusFeatChoice");
        let want: CategoryDeclaration = ("FEAT".into(), vec!["VikingBonusFeatChoice".into()], Vec::new());
        for files in [[older, newer], [newer, older]] {
            let decls = category_declarations(&tree_of(&files, &[("older", "2015-07"), ("newer", "2017-02")]));
            assert_eq!(decls.get("viking_bonus_feat"), Some(&want), "either file order");
        }
        assert_eq!(category_declarations(&tree_of(&[older, newer], &[("older", "2017-02"), ("newer", "2017-02")])).get("viking_bonus_feat"), None, "one date");
        assert_eq!(category_declarations(&tree_of(&[older, newer], &[("newer", "2017-02")])).get("viking_bonus_feat"), None, "an undated book");
    }

    #[test]
    fn a_category_named_after_a_renamed_record_answers_its_neutral_spelling() {
        let decl: CategoryDeclaration = ("Special Ability".into(), vec!["Focus".into()], Vec::new());
        let mut decls: CategoryDeclarations =
            [("pathfinders_past_focus".to_string(), decl.clone()), ("pathfinders_pasta".to_string(), decl.clone())].into_iter().collect();
        alias_renamed_category_names(&mut decls, [("codex_named_unit_class_feature_x_lst_1041".to_string(), "pathfinders_past".to_string())]);
        assert_eq!(decls.get("codex_named_unit_class_feature_x_lst_1041_focus"), Some(&decl));
        assert_eq!(decls.len(), 3, "only the record's own category is aliased: {decls:?}");
    }

    fn rule(id: &str, pool: &str, tags: &[&str], value: SheetValue, target: Option<BonusTarget>) -> SheetRule {
        SheetRule {
            id: id.into(),
            label: id.into(),
            value,
            also: Vec::new(),
            prose: Vec::new(),
            applies: Applies::Always,
            target,
            bonus_type: None,
            print: true,
            pool: pool.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            subject: Subject::Character,
            repeatable: false,
            granted_by: Vec::new(),
            offers: None,
            grants: Vec::new(),
            closure_complete: false,
            always_held: false,
            provenance: Default::default(),
        }
    }

    /// The F4pre rule over a toy package: an `ABILITYPOOL` pick into a child category with a
    /// member offers `Rules`; a domain count offers `Domains`; a pick with no member, a zero or
    /// negative count, a pick that already offers, and a pool named after a parent category do
    /// not.
    #[test]
    fn ability_pool_picks_and_domain_counts_offer_their_members() {
        let n = |v: i32| SheetValue::Number(Expr::Const(v));
        let pool = |p: &str| Some(BonusTarget::Pool(p.into()));
        let mut files: BTreeMap<String, Vec<SheetRule>> = BTreeMap::new();
        let mut put = |r: SheetRule| {
            files.insert(r.id.clone(), vec![r]);
        };
        put(rule("b:class_feature:spirit_pick", "special_ability", &[], n(1), pool("fx_spirit")));
        put(rule("b:class_feature:empty_pick", "special_ability", &[], n(1), pool("fx_empty")));
        put(rule("b:class_feature:zero_pick", "special_ability", &[], n(0), pool("fx_spirit")));
        put(rule("b:class_feature:spend_pick", "special_ability", &[], n(-1), pool("fx_spirit")));
        put(rule("b:class_feature:parent_pick", "special_ability", &[], n(1), pool("special_ability")));
        let mut offering = rule("b:class_feature:offering_pick", "special_ability", &[], n(1), pool("fx_spirit"));
        offering.offers = Some(Choice { id: offering.id.clone(), count: Expr::Const(1), from: OptionSet::FreeText });
        put(offering);
        put(rule("b:class_feature:fx_spirit_battle", "special_ability", &["FxSpirit", "SpecialQuality"], SheetValue::Text, None));
        put(rule("b:class:fx#bonus1", "", &[], n(2), Some(BonusTarget::Other(DOMAIN_COUNT_TARGET.into()))));
        let views: BTreeMap<String, (String, Vec<String>)> = [
            ("fx_spirit".to_string(), ("special_ability".to_string(), vec!["fxspirit".to_string()])),
            ("fx_empty".to_string(), ("special_ability".to_string(), vec!["NoSuchTag".to_string()])),
        ]
        .into_iter()
        .collect();
        let out = link_pool_choices(&views, &mut files);
        assert_eq!(out.ability_pools, vec!["b:class_feature:spirit_pick".to_string()]);
        assert_eq!(out.domain_counts, vec!["b:class:fx#bonus1".to_string()]);
        let offers = |id: &str| files[id][0].offers.clone();
        assert_eq!(
            offers("b:class_feature:spirit_pick"),
            Some(Choice {
                id: "b:class_feature:spirit_pick".into(),
                count: Expr::Const(1),
                from: OptionSet::Rules { pool: "special_ability".into(), tags: vec!["fxspirit".into()], requires: Applies::Always },
            })
        );
        assert_eq!(offers("b:class:fx#bonus1").map(|c| c.from), Some(OptionSet::Domains));
        for id in ["b:class_feature:empty_pick", "b:class_feature:zero_pick", "b:class_feature:spend_pick", "b:class_feature:parent_pick"] {
            assert_eq!(offers(id), None, "{id}");
        }
        assert_eq!(offers("b:class_feature:offering_pick").map(|c| c.from), Some(OptionSet::FreeText));
    }

    /// SD-43 E3.14: a granted pool with no offer keeps its category's filter -- `TYPE:A.B` as either tag, an
    /// `ABILITYLIST:` key as its resolved rule; an offered pool, an ungranted one, a parent-named one and a
    /// key that resolves to nothing are left out.
    #[test]
    fn a_granted_pool_with_no_offer_keeps_its_category_member_filter() {
        let n = |v: i32| SheetValue::Number(Expr::Const(v));
        let pool = |p: &str| Some(BonusTarget::Pool(p.into()));
        let mut files: BTreeMap<String, Vec<SheetRule>> = BTreeMap::new();
        for r in [
            rule("b:class_feature:flame#bonus1", "special_ability", &[], SheetValue::Number(Expr::Var("v".into())), pool("fx_flame")),
            rule("b:class_feature:listed", "special_ability", &[], n(1), pool("fx_listed")),
            rule("b:class_feature:spend", "special_ability", &[], n(-1), pool("fx_spent")),
            rule("b:class_feature:parent", "special_ability", &[], n(1), pool("special_ability")),
        ] {
            files.insert(r.id.clone(), vec![r]);
        }
        let mut offering = rule("b:class_feature:offering", "special_ability", &[], n(1), pool("fx_offered"));
        offering.offers = Some(Choice {
            id: offering.id.clone(),
            count: Expr::Const(1),
            from: OptionSet::Rules { pool: "special_ability".into(), tags: vec!["Offered".into()], requires: Applies::Always },
        });
        files.insert(offering.id.clone(), vec![offering]);
        // A grant offering a number (the Lantern Bearer's +2 to +4 bonus) offers no member: its pool keeps the filter.
        let mut bonus = rule("b:class_feature:bonus", "special_ability", &[], n(1), pool("fx_numbered"));
        bonus.offers = Some(Choice { id: bonus.id.clone(), count: Expr::Const(1), from: OptionSet::Number { min: Expr::Const(2), max: Expr::Const(4) } });
        files.insert(bonus.id.clone(), vec![bonus]);
        let decl = |tags: &[&str], keys: &[&str]| ("Special Ability".to_string(), tags.iter().map(|t| t.to_string()).collect(), keys.iter().map(|k| k.to_string()).collect());
        let decls: CategoryDeclarations = [
            ("fx_flame", decl(&["FlameRevelation", "GeneralRevelation"], &[])),
            ("fx_listed", decl(&[], &["Known Key", "Unknown Key"])),
            ("fx_spent", decl(&["Spent"], &[])),
            ("fx_offered", decl(&["Offered"], &[])),
            ("fx_numbered", decl(&["Enemy"], &[])),
            ("special_ability", decl(&["Any"], &[])),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        let resolve = |parent: &str, key: &str| (parent == "Special Ability" && key == "Known Key").then(|| "b:class_feature:known".to_string());
        let out = pool_member_filters(&decls, resolve, &files);
        assert_eq!(out.keys().collect::<Vec<_>>(), ["fx_flame", "fx_listed", "fx_numbered"]);
        assert_eq!(
            out["fx_flame"],
            PoolMembers { member_pool: "special_ability".into(), any_tags: vec!["FlameRevelation".into(), "GeneralRevelation".into()], rules: Vec::new() }
        );
        assert_eq!(out["fx_listed"].rules, ["b:class_feature:known"]);
    }

    /// A category whose `TYPE:` filter no record of its parent carries, and whose tagged rows are
    /// `CATEGORY:Internal` choosers granting what they choose (the oracle's Bellflower Training Feat,
    /// `scom_abilities_class.lst:803`), offers the records those rows list; a category a parent record
    /// fills, and one whose Internal row grants nothing it chooses, keep their filter.
    #[test]
    fn a_category_filled_only_by_internal_choosers_offers_the_records_they_list() {
        let rows = [
            "Training Feat\tCATEGORY:Internal\tTYPE:Fx Training\tCHOOSE:ABILITYSELECTION|FEAT|Bodyguard|Jet Dash\tABILITY:Feat|AUTOMATIC|%LIST",
            "Held Chooser\tCATEGORY:Internal\tTYPE:Fx Held\tCHOOSE:ABILITYSELECTION|FEAT|Bodyguard\tABILITY:Feat|AUTOMATIC|%LIST",
            "Mute Chooser\tCATEGORY:Internal\tTYPE:Fx Mute\tCHOOSE:ABILITYSELECTION|FEAT|Bodyguard",
        ];
        let decl = |tag: &str| ("Class Feature".to_string(), vec![tag.to_string()], Vec::new());
        let mut decls: CategoryDeclarations =
            [("fx_training".to_string(), decl("Fx Training")), ("fx_held".to_string(), decl("Fx Held")), ("fx_mute".to_string(), decl("Fx Mute"))].into_iter().collect();
        let mut files: BTreeMap<String, Vec<SheetRule>> = BTreeMap::new();
        files.insert("held".into(), vec![rule("b:class_feature:held", "class_feature", &["Fx Held"], SheetValue::Text, None)]);
        read_internal_choosers_through(rows, &mut decls, &files);
        assert_eq!(decls["fx_training"], ("FEAT".to_string(), Vec::new(), vec!["Bodyguard".to_string(), "Jet Dash".to_string()]));
        assert_eq!(decls["fx_held"], decl("Fx Held"), "a parent record carries the tag");
        assert_eq!(decls["fx_mute"], decl("Fx Mute"), "the row grants nothing it chooses");
    }

    /// SD-36 F6c: a class's domain count is withheld exactly when a domain record carries that
    /// class's own automatic grant; another class's count, and a class-feature's count, keep theirs.
    #[test]
    fn a_domain_count_its_own_class_grants_fill_is_withheld() {
        use codex::rules_core::sheet_rule::{Grant, Granter};
        let count = |id: &str| {
            let mut r = rule(id, "", &[], SheetValue::Number(Expr::Const(1)), Some(BonusTarget::Other(DOMAIN_COUNT_TARGET.into())));
            r.offers = Some(Choice { id: id.into(), count: Expr::Const(1), from: OptionSet::Domains });
            r
        };
        let mut spirit = rule("b:domain:battle_spirit", "", &[], SheetValue::Text, None);
        spirit.granted_by.push(Grant { by: Granter::Class { id: "fx".into(), at_level: 0 }, when: Applies::Always });
        let mut files: BTreeMap<String, Vec<SheetRule>> = BTreeMap::new();
        for r in [count("b:class:fx#bonus1"), count("b:class:cleric#bonus1"), count("b:class_feature:fx_bond#bonus1"), spirit] {
            files.insert(r.id.clone(), vec![r]);
        }
        let mut feature = count("b:class_feature:fx#bonus1");
        feature.id = "b:class_feature:fx#bonus1".into();
        files.insert(feature.id.clone(), vec![feature]);
        let mut druidic = rule("b:domain:air", "", &[], SheetValue::Text, None);
        druidic.granted_by.push(Grant { by: Granter::Class { id: "druid".into(), at_level: 0 }, when: Applies::Always });
        files.insert(druidic.id.clone(), vec![druidic]);
        let (withheld, unprinted) = withhold_class_granted_domain_counts(&mut files);
        assert_eq!(withheld, vec!["b:class:fx#bonus1".to_string()]);
        // The domain only fx's own grant reaches stops printing; a domain another class grants (whose
        // count, if any, was not withheld) still prints.
        assert_eq!(unprinted, vec!["b:domain:battle_spirit".to_string()]);
        assert!(!files["b:domain:battle_spirit"][0].print && files["b:domain:air"][0].print);
        let r = &files["b:class:fx#bonus1"][0];
        assert!(r.offers.is_none() && !r.print);
        for id in ["b:class:cleric#bonus1", "b:class_feature:fx_bond#bonus1", "b:class_feature:fx#bonus1"] {
            assert!(files[id][0].offers.is_some() && files[id][0].print, "{id}");
        }
    }
}
