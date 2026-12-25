//! How many feats a Pathfinder 1e character may hold, pool by pool, and which pool each held feat
//! is charged to.
//!
//! The pools come from the rules the character holds, never a per-class table: every held rule
//! whose `target` is `Pool(<feat pool>)` adds its evaluated value, so a Fighter 3's
//! `fighter_bonus_feat` reads 2 off `fighter_bonus_feats` and an alternate racial trait that replaces
//! `human_bonus_feat` takes the racial pool away. The one pool with no record is `level`: a feat at
//! every odd character level is a rule of the game, not of any class or race. A class feature with no
//! `Pool` target whose offer hands out feats is a pool too, sized by its offer's count (a Swashbuckler's
//! `swashbuckler_bonus_feats`). A record's line repeated by the converter counts once.
//!
//! `selected_feats` is a flat list that does not say which pool an entry came from. Each entry is
//! charged by a best-case assignment: restricted pools fill before open ones, and an entry moves to
//! another pool when that lets a later entry fit. So a character is over budget only when no
//! assignment fits every feat, and a pool the book restricts stays open to what only it can take.

use std::collections::BTreeMap;

use crate::rules_core::ability_budget::pool_members;
use crate::rules_core::character_input::CharacterInput;
use crate::rules_core::level_up_option_filter::FEAT_POOL;
use crate::rules_core::pilot_compute::{ComputationExplanation, PilotBaseChassisComputation};
use crate::rules_core::sheet_rule::{
    evaluate_applies, evaluate_expr, held_set, id_slug, offer_selects, pool_line_gate, split_rule_id, BonusTarget, CharacterFacts,
    EvalContext, Expr, Gate, Granter, HeldSeed, HeldSet, OptionSet, Rat, SheetRule, SheetRulePackage, SheetValue,
};

/// A feat at every odd character level.
pub const LEVEL_POOL: &str = "level";
/// `Pool(feat)` handed out by a racial trait (a human's bonus feat).
pub const RACIAL_POOL: &str = "racial";
/// `Pool(feat)` handed out by anything else: an open feat with no list of its own.
pub const OPEN_BONUS_POOL: &str = "bonus";
/// The feats the GM's Custom tab grants add: an open pool that fills after every other one.
pub const CUSTOM_POOL: &str = "custom";

const EXPLANATION_PREFIX: &str = "feats.budget";
/// The pool a class feature sits in. A feat's own chooser sits in `feat`, a temporary pick in `internal`.
const CLASS_FEATURE_POOL: &str = "special_ability";
/// The pool of the rows an offer picks between before the feat list itself.
const INTERNAL_POOL: &str = "internal";
const FIGHTER_BONUS_FEAT_POOL: &str = "fighter_bonus_feat";
/// The combat baseline requires Weapon Focus of every class, and creation seeds it in this token
/// shape (`feat_pillar_and_pool_aggregation.rs`, `unmet_combat_posture_conditions`). A character
/// with no Fighter pool holds it by that rule, not by spending a pick.
const POSTURE_FEAT_TOKEN: &str = "feat:weapon_focus";

/// Whether this character level grants a feat.
pub fn level_grants_feat(character_level: u8) -> bool {
    character_level % 2 == 1
}

/// Every character level up to `cap` that grants a feat.
pub fn levels_granting_a_feat(cap: u8) -> Vec<u8> {
    (1..=cap).filter(|level| level_grants_feat(*level)).collect()
}

/// One pool of feat picks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatPool {
    pub id: String,
    pub granted: i64,
    pub spent: i64,
    /// `None`: any feat. `Some`: a feat carrying every tag of one of these sets ([`admitted_sets`]).
    admits: Option<Vec<Vec<String>>>,
    /// The feat records an `ABILITYLIST:` member filter names; a feat that is one of them is admitted too.
    named: Vec<String>,
    /// The labels of the rules that grant it.
    sources: Vec<String>,
}

impl FeatPool {
    pub fn remaining(&self) -> i64 {
        self.granted - self.spent
    }

    /// The name a player reads: `level`, `racial`, `fighter bonus feat`.
    pub fn display_name(&self) -> String {
        self.id.replace('_', " ")
    }

    /// Whether the pool takes only some feats and no feat record of the package is one of them.
    pub(crate) fn lists_no_feat(&self, package: &SheetRulePackage) -> bool {
        self.restricted()
            && !package.rules.values().filter(|rule| rule.pool == FEAT_POOL && !rule.id.contains('#')).any(|rule| {
                self.admits(&HeldFeat { tag_sets: vec![rule.tags.clone()], ids: vec![rule.id.clone()] })
            })
    }

    /// Whether the pool takes only some feats.
    fn restricted(&self) -> bool {
        self.admits.is_some() || !self.named.is_empty()
    }

    fn admits(&self, feat: &HeldFeat) -> bool {
        !self.restricted()
            || self.admits.iter().flatten().any(|tags| {
                feat.tag_sets.iter().any(|held| tags.iter().all(|t| held.iter().any(|h| h.eq_ignore_ascii_case(t))))
            })
            || feat.ids.iter().any(|id| self.named.contains(id))
    }
}

/// One entry of `selected_feats` and the tags of the records it can name.
#[derive(Debug, Clone)]
struct HeldFeat {
    tag_sets: Vec<Vec<String>>,
    /// The ids of the records it can name.
    ids: Vec<String>,
}

/// A character's feat pools with every held feat charged.
#[derive(Debug, Clone)]
pub struct FeatBudget {
    pools: Vec<FeatPool>,
    held: Vec<HeldFeat>,
    over_by: i64,
}

impl FeatBudget {
    fn settled(mut pools: Vec<FeatPool>, held: Vec<HeldFeat>) -> FeatBudget {
        pools.sort_by_key(fill_rank);
        let assignment = assign(&pools, &held);
        for pool in &mut pools {
            pool.spent = 0;
        }
        let mut over_by = 0;
        for slot in &assignment {
            match slot {
                Some(pool) => pools[*pool].spent += 1,
                None => over_by += 1,
            }
        }
        // A feat no assignment fits is charged to the last open pool, so `remaining` goes negative
        // on one row and the rows alone say by how much.
        if over_by > 0
            && let Some(open) = pools.iter_mut().rev().find(|pool| !pool.restricted())
        {
            open.spent += over_by;
        }
        pools.sort_by_key(|pool| (display_rank(pool), pool.id.clone()));
        FeatBudget { pools, held, over_by }
    }

    pub fn pools(&self) -> &[FeatPool] {
        &self.pools
    }

    /// This budget with the Custom tab's feat grants, `(amount, words)` each, as one [`CUSTOM_POOL`];
    /// the held feats charged again. No grants, no pool.
    pub fn with_custom_grants(self, grants: &[(i64, String)]) -> FeatBudget {
        if grants.is_empty() {
            return self;
        }
        let mut pools = self.pools;
        pools.push(FeatPool {
            id: CUSTOM_POOL.to_owned(),
            granted: grants.iter().map(|(amount, _)| amount).sum(),
            spent: 0,
            admits: None,
            named: Vec::new(),
            sources: grants.iter().map(|(_, words)| words.clone()).collect(),
        });
        FeatBudget::settled(pools, self.held)
    }

    pub fn pool(&self, id: &str) -> Option<&FeatPool> {
        self.pools.iter().find(|pool| pool.id == id)
    }

    /// How many held feats no assignment of the pools can fit.
    pub fn over_by(&self) -> i64 {
        self.over_by
    }

    /// `feats.budget.<pool>.{granted,spent,remaining}` for every pool.
    pub fn explanation_rows(&self) -> Vec<ComputationExplanation> {
        let row = |pool: &FeatPool, field: &str, value: i64, detail: String| ComputationExplanation {
            id: format!("{EXPLANATION_PREFIX}.{}.{field}", pool.id),
            value: i16::try_from(value).unwrap_or(i16::MAX),
            detail,
        };
        self.pools
            .iter()
            .flat_map(|pool| {
                [
                    row(pool, "granted", pool.granted, format!("Feats granted by {}", pool.sources.join(", "))),
                    row(pool, "spent", pool.spent, format!("Held feats charged to the {} pool", pool.display_name())),
                    row(pool, "remaining", pool.remaining(), format!("Granted minus spent in the {} pool", pool.display_name())),
                ]
            })
            .collect()
    }

    /// Why this character may not take `feat_id` now, naming the pool; `None` when a pool has room.
    pub fn refusal(&self, package: &SheetRulePackage, feat_id: &str) -> Option<String> {
        if self.over_by > 0 {
            let over: Vec<String> = self
                .pools
                .iter()
                .filter(|pool| pool.remaining() < 0)
                .map(|pool| format!("the {} pool has {} of {} spent", pool.display_name(), pool.spent, pool.granted))
                .collect();
            return Some(format!(
                "This character is over its feat budget by {}: {}. Remove a feat before adding another.",
                self.over_by,
                over.join(", ")
            ));
        }
        let wanted = held_feat(package, feat_id);
        let mut held = self.held.clone();
        held.push(wanted.clone());
        if FeatBudget::settled(self.pools.clone(), held).over_by == 0 {
            return None;
        }
        let full: Vec<String> = self
            .pools
            .iter()
            .filter(|pool| pool.admits(&wanted))
            .map(|pool| format!("the {} pool has {} of {} left", pool.display_name(), pool.remaining().max(0), pool.granted))
            .collect();
        Some(format!("'{feat_id}' cannot be taken: no feat pool has room for it ({}).", full.join(", ")))
    }
}

/// The order pools fill in: a restricted pool first, the open ones last, `level` very last.
fn fill_rank(pool: &FeatPool) -> u8 {
    match (pool.restricted(), pool.id.as_str()) {
        (true, _) => 0,
        (false, CUSTOM_POOL) => 5,
        (false, LEVEL_POOL) => 4,
        (false, RACIAL_POOL) => 3,
        (false, OPEN_BONUS_POOL) => 2,
        (false, _) => 1,
    }
}

/// The order rows read in: `level`, `racial`, `bonus`, then the class pools by name.
fn display_rank(pool: &FeatPool) -> u8 {
    match pool.id.as_str() {
        LEVEL_POOL => 0,
        RACIAL_POOL => 1,
        OPEN_BONUS_POOL => 2,
        CUSTOM_POOL => 4,
        _ => 3,
    }
}

/// Places `feat`, moving a feat already placed when that makes room (one augmenting path).
fn place(feat: usize, pools: &[FeatPool], held: &[HeldFeat], seen: &mut [bool], slots: &mut [Option<usize>]) -> bool {
    for (index, pool) in pools.iter().enumerate() {
        if seen[index] || !pool.admits(&held[feat]) {
            continue;
        }
        seen[index] = true;
        let charged = slots.iter().filter(|slot| **slot == Some(index)).count() as i64;
        if charged < pool.granted {
            slots[feat] = Some(index);
            return true;
        }
        for other in 0..held.len() {
            if slots[other] == Some(index) && place(other, pools, held, seen, slots) {
                slots[feat] = Some(index);
                return true;
            }
        }
    }
    false
}

/// A maximum assignment of feats to pool capacity (augmenting paths): `None` for a feat left out.
/// Pools are tried in slice order, so earlier pools fill first.
fn assign(pools: &[FeatPool], held: &[HeldFeat]) -> Vec<Option<usize>> {
    let mut slots = vec![None; held.len()];
    for feat in 0..held.len() {
        let mut seen = vec![false; pools.len()];
        place(feat, pools, held, &mut seen, &mut slots);
    }
    slots
}

/// The rule's feat pool, when its `target` hands out picks the character itself spends on feats.
/// `Pool(feat)` itself, a pool whose offer lists feats, or a pool named for feats by a whole word
/// (`mythic_path_feature_*` is not one). A pick on the companion is the companion's.
pub(crate) fn feat_pool_of(rule: &SheetRule) -> Option<&str> {
    let Some(BonusTarget::Pool(pool)) = &rule.target else { return None };
    let offers_feats = matches!(rule.offers.as_ref().map(|o| &o.from), Some(OptionSet::Rules { pool, .. }) if pool == FEAT_POOL);
    (pool == FEAT_POOL || offers_feats || named_for_the_characters_feats(pool)).then_some(pool.as_str())
}

/// One rule's grant of feat picks.
struct FeatGrant<'a> {
    pool: &'a str,
    amount: &'a Expr,
    /// The tag lists of the offers it draws on; empty when the record names no list.
    lists: Vec<&'a [String]>,
    /// The feat records its member filter names (`ABILITYLIST:`); empty when it names none.
    named: &'a [String],
}

/// The feat picks `rule` hands out: its `Pool` row, or a class feature's offer.
fn feat_grant_of<'a>(package: &'a SheetRulePackage, rule: &'a SheetRule) -> Option<FeatGrant<'a>> {
    if let (Some(pool), SheetValue::Number(amount)) = (feat_pool_of(rule), &rule.value) {
        // A category the converter writes no offer for takes its member filter: the `TYPE:A.B` types (E3.18)
        // and the `ABILITYLIST:` feats it names (E3.21).
        let filter = feat_list_of(rule).is_none().then(|| pool_members(pool)).flatten().filter(|members| members.member_pool == FEAT_POOL);
        let lists = feat_list_of(rule).or(filter.map(|members| members.any_tags.as_slice()).filter(|tags| !tags.is_empty()));
        return Some(FeatGrant { pool, amount, lists: lists.into_iter().collect(), named: filter.map_or(&[], |members| members.rules.as_slice()) });
    }
    offered_feat_grant(package, rule)
}

/// A class feature that hands out feats through an offer, with no `Pool` target: it comes with a class
/// or archetype, and it offers a named feat list directly or through an `internal` row (the source's
/// pick between a feat and a dare). Three look-alikes are not pools: a feat's own chooser and a temporary
/// pick sit in other pools; a row only a pick can hold (`cavalier_tactician_feat`) is spent from the pool
/// that picked it; and an empty list is a chooser over what the character already has.
fn offered_feat_grant<'a>(package: &'a SheetRulePackage, rule: &'a SheetRule) -> Option<FeatGrant<'a>> {
    let granted_outright = rule.granted_by.iter().any(|grant| matches!(grant.by, Granter::Class { .. } | Granter::Rule(_)));
    if rule.target.is_some() || rule.pool != CLASS_FEATURE_POOL || !granted_outright {
        return None;
    }
    let offer = rule.offers.as_ref()?;
    let OptionSet::Rules { pool: from, tags, .. } = &offer.from else { return None };
    if tags.is_empty() {
        return None;
    }
    let lists: Vec<&[String]> = match from.as_str() {
        FEAT_POOL => vec![tags.as_slice()],
        INTERNAL_POOL => package.rules.values().filter(|row| offer_selects(offer, row)).filter_map(feat_list_of).filter(|list| !list.is_empty()).collect(),
        _ => Vec::new(),
    };
    (!lists.is_empty()).then(|| FeatGrant { pool: split_rule_id(&rule.id).2, amount: &offer.count, lists, named: &[] })
}

/// The tags of `rule`'s offer, when it offers from the feat list.
fn feat_list_of(rule: &SheetRule) -> Option<&[String]> {
    match rule.offers.as_ref().map(|offer| &offer.from) {
        Some(OptionSet::Rules { pool, tags, .. }) if pool == FEAT_POOL => Some(tags),
        _ => None,
    }
}

/// An offer's tags as [`FeatPool::admits`] reads them. They are the source category's `TYPE:A.B`, what
/// the pool takes, so a feat need carry one: "combat or grit" (UC p.12), "combat or performance" (UC p.47).
/// No feat in the package carries all three of the Gunslinger's. An empty list admits any tagged feat.
fn admitted_sets(tags: &[String]) -> Vec<Vec<String>> {
    if tags.is_empty() {
        return vec![Vec::new()];
    }
    tags.iter().map(|tag| vec![tag.clone()]).collect()
}

/// Whether `rule` says again what `earlier`, a line of the same record, already said. The converter
/// writes a source `.MOD` row twice for some records, and a
/// `-1` line of `fighter_bonus_feats` repeats too. The offer's own id names the line, not the grant.
pub(crate) fn repeats_the_line(rule: &SheetRule, earlier: &SheetRule) -> bool {
    let offered = |r: &SheetRule| r.offers.as_ref().map(|offer| (offer.count.clone(), offer.from.clone()));
    let (book, kind, slug) = split_rule_id(&rule.id);
    let (earlier_book, earlier_kind, earlier_slug) = split_rule_id(&earlier.id);
    // A record every character holds is one PCGen object (`Default`) that each book `.MOD`s: the book does not name it.
    // Its `.MOD` in a class abilities file is filed as a class feature by the file's name: still that object.
    let same_record = if rule.always_held && earlier.always_held {
        slug == earlier_slug
    } else {
        (book, kind, slug) == (earlier_book, earlier_kind, earlier_slug)
    };
    same_record
        && rule.target == earlier.target
        && rule.value == earlier.value
        && rule.applies == earlier.applies
        && offered(rule) == offered(earlier)
}

/// A grant's value. When it is a variable, a contribution the converter repeated counts once, for the
/// same reason as [`repeats_the_line`]: the `.MOD` rows of `swashbuckler_bonus_feats` reach its pool
/// variable twice, so the variable alone reads 2 at 4th. The sum is the engine's, less the repeats.
pub(crate) fn grant_amount(amount: &Expr, held: &HeldSet, package: &SheetRulePackage, facts: &CharacterFacts, ctx: EvalContext) -> Rat {
    let mut total = evaluate_expr(amount, held, package, facts, ctx.clone());
    let (Expr::Var(var), false) = (amount, total.is_zero()) else { return total };
    let Some(table) = package.vars.get(var) else { return total };
    for (index, repeat) in table.contributions.iter().enumerate() {
        if !table.contributions[..index].contains(repeat) || !held.holds_itself(&repeat.rule_id) || repeat.bonus_type.is_some() {
            continue;
        }
        if evaluate_applies(&repeat.when, held, package, facts, ctx.clone()).includes() {
            total = total + evaluate_expr(&Expr::neg(repeat.expr.clone()), held, package, facts, ctx.clone());
        }
    }
    total
}

fn named_for_the_characters_feats(pool: &str) -> bool {
    let words = || pool.split('_');
    words().any(|w| w == "feat" || w == "feats") && !words().any(|w| w == "companion")
}

/// The tag sets a held feat answers to: the tags of every converted record of that name.
fn held_feat(package: &SheetRulePackage, feat_id: &str) -> HeldFeat {
    // `Weapon Focus (Longbow)` names the `weapon_focus` record.
    let base = feat_id.split_once('(').map_or(feat_id, |(base, _)| base).trim();
    let rules: Vec<&SheetRule> = package.find_all(FEAT_POOL, &id_slug(base)).iter().filter_map(|id| package.rule(id)).collect();
    HeldFeat { tag_sets: rules.iter().map(|rule| rule.tags.clone()).collect(), ids: rules.iter().map(|rule| rule.id.clone()).collect() }
}

/// The pools `input` holds and what it has spent. `race_traits` are the racial traits the race
/// resolver applied, as [`crate::rules_core::pilot_compute`]'s `with_sheet_rules` takes them.
pub fn feat_budget(
    package: &SheetRulePackage,
    input: &CharacterInput,
    base: &PilotBaseChassisComputation,
    race_traits: &[String],
) -> FeatBudget {
    let mut seed = HeldSeed::from_character(input, base);
    seed.race_traits.extend(race_traits.iter().cloned());
    feat_budget_of_seed(package, input, base, &seed)
}

fn feat_budget_of_seed(package: &SheetRulePackage, input: &CharacterInput, base: &PilotBaseChassisComputation, seed: &HeldSeed) -> FeatBudget {
    let facts = CharacterFacts::from_character(input, base).with_linked_picks(package, seed);
    let held = held_set(package, seed, &facts);

    let mut pools: BTreeMap<String, FeatPool> = BTreeMap::new();
    let character_level: i64 = input.chosen.class_levels.iter().map(|c| i64::from(c.level)).sum();
    let level_feats = (1..=character_level).filter(|level| u8::try_from(*level).is_ok_and(level_grants_feat)).count() as i64;
    pools.insert(
        LEVEL_POOL.to_owned(),
        FeatPool {
            id: LEVEL_POOL.to_owned(),
            granted: level_feats,
            spent: 0,
            admits: None,
            named: Vec::new(),
            sources: vec!["a feat at every odd character level".to_owned()],
        },
    );

    let mut counted: Vec<&SheetRule> = Vec::new();
    for (id, entry) in &held.rules {
        if held.removed.contains(id) {
            continue;
        }
        let Some(rule) = package.rule(id) else { continue };
        let Some(grant) = feat_grant_of(package, rule) else { continue };
        if counted.iter().any(|earlier| repeats_the_line(rule, earlier)) {
            continue;
        }
        counted.push(rule);
        let pool = grant.pool;
        let ctx = EvalContext { holder_class: entry.holder_class.clone(), spell_level: entry.spell_level.unwrap_or(0), item_tags: Vec::new() };
        let gate = pool_line_gate(package, &held, &facts, rule, ctx.clone());
        if !gate.includes() {
            continue;
        }
        // The line's open prerequisite prints beside the choice it grants.
        let source = match &gate {
            Gate::Situational(condition) => format!("{} ({condition})", rule.label),
            _ => rule.label.clone(),
        };
        let amount = grant_amount(grant.amount, &held, package, &facts, ctx);
        let amount = if amount.den == 0 { 0 } else { amount.num / amount.den };
        let name = if pool != FEAT_POOL {
            pool
        } else if split_rule_id(id).1 == "race_trait" {
            RACIAL_POOL
        } else {
            OPEN_BONUS_POOL
        };
        let row = pools.entry(name.to_owned()).or_insert_with(|| FeatPool {
            id: name.to_owned(),
            granted: 0,
            spent: 0,
            admits: None,
            named: Vec::new(),
            sources: Vec::new(),
        });
        row.granted += amount;
        if !row.sources.contains(&source) {
            row.sources.push(source);
        }
        for list in grant.lists {
            row.admits.get_or_insert_with(Vec::new).extend(admitted_sets(list));
        }
        row.named.extend(grant.named.iter().filter(|id| !row.named.contains(*id)).cloned().collect::<Vec<_>>());
    }
    pools.retain(|_, pool| pool.granted > 0 || pool.id == LEVEL_POOL);

    let has_fighter_pool = pools.contains_key(FIGHTER_BONUS_FEAT_POOL);
    let mut posture_exempted = false;
    let held_feats: Vec<HeldFeat> = input
        .chosen
        .selected_feats
        .iter()
        .filter(|feat| {
            let exempt = !has_fighter_pool && !posture_exempted && feat.as_str() == POSTURE_FEAT_TOKEN;
            posture_exempted |= exempt;
            !exempt
        })
        .map(|feat| held_feat(package, feat))
        .collect();
    FeatBudget::settled(pools.into_values().collect(), held_feats)
}

/// The character level of the pool slot each entry of `selected_feats` fills, given the character's
/// budget at each of its levels from 1 up (`by_level`). `None` is a feat no assignment fits: as many
/// as [`FeatBudget::over_by`], the latest in saved order.
///
/// A slot opens where its pool's grant rises. Slots are tried earliest first, so saved order fills
/// them in order, and a feat moves to a later slot when that lets a later feat fit. The feat the
/// combat baseline requires takes no slot; it was held from the character's first level.
pub fn feat_slot_levels(selected_feats: &[String], by_level: &[FeatBudget]) -> Vec<Option<u8>> {
    let Some(now) = by_level.last() else { return vec![None; selected_feats.len()] };
    let mut slots: Vec<(usize, FeatPool)> = Vec::new();
    for (index, budget) in by_level.iter().enumerate() {
        for pool in &budget.pools {
            let earlier = index.checked_sub(1).and_then(|previous| by_level[previous].pool(&pool.id)).map_or(0, |p| p.granted);
            slots.extend((earlier..pool.granted).map(|_| (index, FeatPool { granted: 1, spent: 0, ..pool.clone() })));
        }
    }
    slots.sort_by_key(|(index, pool)| (*index, fill_rank(pool)));
    let pools: Vec<FeatPool> = slots.iter().map(|(_, pool)| pool.clone()).collect();
    let mut filled: Vec<Option<usize>> = vec![None; now.held.len()];
    for feat in 0..now.held.len() {
        // The earliest free slot, so an earlier feat keeps its place until a later one cannot fit without moving it.
        let free = (0..pools.len()).find(|slot| !filled.contains(&Some(*slot)) && pools[*slot].admits(&now.held[feat]));
        if free.is_some() {
            filled[feat] = free;
        } else {
            place(feat, &pools, &now.held, &mut vec![false; pools.len()], &mut filled);
        }
    }
    let mut charged = filled.into_iter().map(|slot| slot.and_then(|slot| u8::try_from(slots[slot].0 + 1).ok()));

    let exempt = if now.pool(FIGHTER_BONUS_FEAT_POOL).is_none() {
        selected_feats.iter().position(|feat| feat == POSTURE_FEAT_TOKEN)
    } else {
        None
    };
    (0..selected_feats.len()).map(|index| if exempt == Some(index) { Some(1) } else { charged.next().flatten() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules_core::class_census::load_sweep_fixture;
    use crate::rules_core::class_seeds::input_for;
    use crate::rules_core::corpus_loader::load_sheet_rules;
    use crate::rules_core::pilot_compute::compute_pilot_base_chassis;
    use std::sync::OnceLock;

    fn package() -> &'static SheetRulePackage {
        static PACKAGE: OnceLock<SheetRulePackage> = OnceLock::new();
        PACKAGE.get_or_init(|| load_sheet_rules(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/sheet_rules")).package)
    }

    /// A dwarf when no racial trait is named: a human's race grants its bonus feat (`Human ~ Bonus Feat`,
    /// through `Racial Traits ~ Human`) whatever the trait list says, and a dwarf's grants none.
    fn without_a_racial_feat(input: &mut crate::rules_core::character_input::CharacterInput) {
        input.chosen.race_id = "race:dwarf".to_owned();
    }

    fn budget_of(class: &str, level: u8, race_traits: &[&str], feats: &[&str]) -> FeatBudget {
        let fixture = load_sweep_fixture().expect("census fixture");
        let mut input = input_for(&fixture, class, level);
        if race_traits.is_empty() {
            without_a_racial_feat(&mut input);
        }
        input.chosen.selected_feats = feats.iter().map(|f| (*f).to_owned()).collect();
        let base = compute_pilot_base_chassis(&input);
        let traits: Vec<String> = race_traits.iter().map(|t| (*t).to_owned()).collect();
        feat_budget(package(), &input, &base, &traits)
    }

    fn numbers(budget: &FeatBudget, id: &str) -> (i64, i64, i64) {
        let pool = budget.pool(id).unwrap_or_else(|| panic!("no pool {id} in {:?}", budget.pools()));
        (pool.granted, pool.spent, pool.remaining())
    }

    const HUMAN: &[&str] = &["Human ~ Bonus Feat"];

    fn slot_levels(class: &str, level: u8, race_traits: &[&str], feats: &[&str]) -> Vec<Option<u8>> {
        let saved: Vec<String> = feats.iter().map(|feat| (*feat).to_owned()).collect();
        let by_level: Vec<FeatBudget> = (1..=level).map(|at| budget_of(class, at, race_traits, feats)).collect();
        let levels = feat_slot_levels(&saved, &by_level);
        let unplaced = levels.iter().filter(|level| level.is_none()).count() as i64;
        assert_eq!(unplaced, by_level.last().unwrap().over_by(), "{levels:?}");
        levels
    }

    /// CRB p.55, p.112: a level slot and a Fighter slot at 1, a Fighter slot at 2. First-come would give
    /// Weapon Focus the open slot and leave Toughness, not a combat feat, nowhere to go. Which combat
    /// feat moves up is the assignment's choice; that all three fit is the rule.
    #[test]
    fn ledger_migration_a_feat_moves_to_a_later_slot_when_that_lets_a_later_feat_fit() {
        let feats = ["feat:power_attack", "feat:weapon_focus", "feat:toughness"];
        assert_eq!(slot_levels("fighter", 2, &[], &feats), [Some(2), Some(1), Some(1)]);
    }

    #[test]
    fn ledger_migration_slots_open_at_their_grant_levels_and_the_rest_have_no_level() {
        // Human Fighter 3: racial, level and Fighter at 1, Fighter at 2, level at 3.
        let feats = ["feat:power_attack", "feat:cleave", "feat:dodge", "feat:mobility", "feat:weapon_focus", "feat:toughness"];
        assert_eq!(slot_levels("fighter", 3, HUMAN, &feats), [Some(1), Some(1), Some(1), Some(2), Some(3), None]);
        // A Rogue holds Weapon Focus by the baseline, not on a slot, so the next feat still has level 1's.
        let saved = ["feat:weapon_focus", "feat:toughness", "feat:endurance"];
        assert_eq!(slot_levels("rogue", 3, &[], &saved), [Some(1), Some(1), Some(3)]);
        assert_eq!(feat_slot_levels(&["feat:toughness".to_owned()], &[]), [None], "a character with no level has no slot");
    }

    /// CRB p.21: a human's race grants its bonus feat through its racial traits record, with no trait list named.
    #[test]
    fn feat_budget_a_humans_race_grants_its_bonus_feat() {
        let input = input_for(&load_sweep_fixture().expect("census fixture"), "rogue", 1);
        assert_eq!(input.chosen.race_id, "race:human");
        let budget = feat_budget(package(), &input, &compute_pilot_base_chassis(&input), &[]);
        assert_eq!(budget.pool("racial").map(|p| p.granted), Some(1), "{:?}", budget.pools());
    }

    /// CRB p.55 (Fighter), p.21 (Human), p.112 (a feat at every odd level).
    #[test]
    fn feat_budget_of_a_human_fighter_3_is_two_level_one_racial_two_fighter() {
        let budget = budget_of("fighter", 3, HUMAN, &["feat:power_attack", "feat:dodge", "feat:weapon_focus"]);
        assert_eq!(budget.pool("level").unwrap().granted, 2);
        assert_eq!(budget.pool("racial").unwrap().granted, 1);
        assert_eq!(budget.pool("fighter_bonus_feat").unwrap().granted, 2);
        assert_eq!(budget.over_by(), 0);
        let spent: i64 = budget.pools().iter().map(|p| p.spent).sum();
        assert_eq!(spent, 3, "every held feat is charged once");
        assert_eq!(numbers(&budget, "fighter_bonus_feat"), (2, 2, 0), "three combat feats fill the restricted pool first");
    }

    #[test]
    #[ignore = "slow"]
    fn feat_budget_reads_each_class_pool_from_the_rules_the_class_holds() {
        for (class, level, pool, want) in [
            ("fighter", 1, "fighter_bonus_feat", 1),
            ("fighter", 20, "fighter_bonus_feat", 11),
            ("wizard", 5, "wizard_bonus_feat", 1),
            ("wizard", 20, "wizard_bonus_feat", 4),
            ("monk", 1, "monk_bonus_feat", 1),
            ("monk", 20, "monk_bonus_feat", 6),
            ("brawler", 20, "brawler_bonus_feat", 7),
            ("magus", 20, "magus_bonus_feat", 3),
            ("cavalier", 20, "cavalier_feat", 3),
        ] {
            let budget = budget_of(class, level, &[], &[]);
            assert_eq!(budget.pool(pool).map(|p| p.granted), Some(want), "{class} {level}: {:?}", budget.pools());
        }
        assert!(budget_of("wizard", 4, &[], &[]).pool("wizard_bonus_feat").is_none(), "no pool before the first grant");
        assert_eq!(budget_of("rogue", 20, &[], &[]).pools().len(), 1, "a Rogue has only the level pool");
    }

    #[test]
    fn feat_budget_level_pool_is_a_feat_at_every_odd_character_level() {
        assert_eq!(budget_of("rogue", 1, &[], &[]).pool("level").unwrap().granted, 1);
        assert_eq!(budget_of("rogue", 2, &[], &[]).pool("level").unwrap().granted, 1);
        assert_eq!(budget_of("rogue", 3, &[], &[]).pool("level").unwrap().granted, 2);
        assert_eq!(budget_of("rogue", 20, &[], &[]).pool("level").unwrap().granted, 10);
        assert_eq!(levels_granting_a_feat(5), vec![1, 3, 5]);
    }

    #[test]
    fn feat_budget_a_restricted_pool_only_takes_what_its_offer_lists() {
        // Fighter 1 with no racial trait: one level feat, one combat feat. Toughness is not a combat
        // feat, so two Toughness-shaped picks do not fit even though two slots exist.
        let two_general = budget_of("fighter", 1, &[], &["feat:toughness", "feat:alertness"]);
        assert_eq!(two_general.over_by(), 1);
        let one_of_each = budget_of("fighter", 1, &[], &["feat:toughness", "feat:power_attack"]);
        assert_eq!(one_of_each.over_by(), 0);
        assert_eq!(numbers(&one_of_each, "fighter_bonus_feat"), (1, 1, 0));
        assert_eq!(numbers(&one_of_each, "level"), (1, 1, 0));
    }

    /// The order of `selected_feats` must not change the verdict: a combat feat taken first moves
    /// to the level pool's place when a later feat can only use the other one.
    #[test]
    fn feat_budget_assignment_moves_an_earlier_feat_when_a_later_one_needs_its_pool() {
        for feats in [["feat:power_attack", "feat:toughness"], ["feat:toughness", "feat:power_attack"]] {
            assert_eq!(budget_of("fighter", 1, &[], &feats).over_by(), 0, "{feats:?}");
        }
        // Two restricted pools: the first feat fits either, the second only the first pool.
        let pool = |id: &str, tags: Option<&[&str]>| FeatPool {
            id: id.to_owned(),
            granted: 1,
            spent: 0,
            admits: tags.map(|t| vec![t.iter().map(|s| (*s).to_owned()).collect()]),
            named: Vec::new(),
            sources: vec![id.to_owned()],
        };
        let feat = |tags: &[&str]| HeldFeat { tag_sets: vec![tags.iter().map(|s| (*s).to_owned()).collect()], ids: Vec::new() };
        let settled = FeatBudget::settled(
            vec![pool("x", Some(&["Combat"])), pool("y", Some(&["Teamwork"]))],
            vec![feat(&["Combat", "Teamwork"]), feat(&["Combat"])],
        );
        assert_eq!(settled.over_by(), 0, "the first feat moves to y so the second can have x");
    }

    #[test]
    fn feat_budget_over_budget_is_a_negative_remaining_and_the_rows_say_so() {
        let budget = budget_of("rogue", 1, &[], &["feat:toughness", "feat:alertness", "feat:dodge"]);
        assert_eq!(budget.over_by(), 2);
        assert_eq!(numbers(&budget, "level"), (1, 3, -2));
        let rows = budget.explanation_rows();
        let row = |id: &str| rows.iter().find(|r| r.id == id).map(|r| r.value);
        assert_eq!(row("feats.budget.level.granted"), Some(1));
        assert_eq!(row("feats.budget.level.spent"), Some(3));
        assert_eq!(row("feats.budget.level.remaining"), Some(-2));
    }

    #[test]
    fn feat_budget_refusal_names_the_pool_and_a_room_left_answer_is_none() {
        let budget = budget_of("rogue", 3, &[], &["feat:toughness"]);
        assert_eq!(budget.refusal(package(), "feat:alertness"), None, "one level feat is left");

        let full = budget_of("rogue", 1, &[], &["feat:toughness"]);
        let refused = full.refusal(package(), "feat:alertness").expect("no room");
        assert!(refused.contains("level pool") && refused.contains("0 of 1 left"), "{refused}");

        let over = budget_of("rogue", 1, &[], &["feat:toughness", "feat:alertness"]);
        let refused = over.refusal(package(), "feat:dodge").expect("over budget");
        assert!(refused.contains("over its feat budget by 1") && refused.contains("level pool has 2 of 1 spent"), "{refused}");
    }

    /// Every class holds Weapon Focus for the combat baseline; only a Fighter spends a pick on it.
    #[test]
    fn feat_budget_does_not_charge_a_non_fighter_for_the_baseline_weapon_focus_token() {
        let wizard = budget_of("wizard", 1, &[], &["feat:power_attack", "feat:weapon_focus"]);
        assert_eq!(wizard.over_by(), 0);
        assert_eq!(numbers(&wizard, "level"), (1, 1, 0));

        let picked_too = budget_of("wizard", 1, &[], &["feat:weapon_focus", "Weapon Focus"]);
        assert_eq!(numbers(&picked_too, "level"), (1, 1, 0), "a second Weapon Focus was the player's");

        let fighter = budget_of("fighter", 1, &[], &["feat:weapon_focus"]);
        assert_eq!(numbers(&fighter, "fighter_bonus_feat"), (1, 1, 0));
    }

    #[test]
    fn feat_budget_recognises_both_id_shapes_and_a_target_in_parentheses() {
        for feat in ["feat:power_attack", "Power Attack"] {
            assert_eq!(numbers(&budget_of("fighter", 1, &[], &[feat]), "fighter_bonus_feat"), (1, 1, 0), "{feat}");
        }
        assert_eq!(numbers(&budget_of("fighter", 1, &[], &["Weapon Focus (Longbow)"]), "fighter_bonus_feat"), (1, 1, 0));
    }

    fn granted_at(class: &str, level: u8, pool: &str) -> Option<i64> {
        budget_of(class, level, &[], &[]).pool(pool).map(|p| p.granted)
    }

    /// ACG p.56, UC p.12: a bonus feat at 4th and every four levels after. The grant is an offer, no `Pool` target.
    #[test]
    #[ignore = "slow"]
    fn feat_budget_a_class_that_grants_by_an_offer_has_a_pool() {
        for (class, pool) in [("swashbuckler", "swashbuckler_bonus_feats"), ("gunslinger", "gunslinger_bonus_feats")] {
            assert_eq!(granted_at(class, 3, pool), None, "{class} 3");
            for (level, want) in [(4, 1), (7, 1), (8, 2), (12, 3), (16, 4), (19, 4), (20, 5)] {
                assert_eq!(granted_at(class, level, pool), Some(want), "{class} {level}");
            }
        }
    }

    #[test]
    #[ignore = "slow"]
    fn feat_budget_an_offered_pool_only_takes_what_the_book_lists() {
        // Elf Swashbuckler 4: level 2 + bonus 1. Combat only.
        let swash = budget_of("swashbuckler", 4, &[], &["feat:power_attack", "feat:toughness", "feat:improved_initiative"]);
        assert_eq!(swash.over_by(), 0);
        assert_eq!(numbers(&swash, "swashbuckler_bonus_feats"), (1, 1, 0));
        let grit_is_not_combat = budget_of("swashbuckler", 4, &[], &["feat:extra_grit", "feat:toughness", "feat:alertness"]);
        assert_eq!(grit_is_not_combat.over_by(), 1, "{:?}", grit_is_not_combat.pools());
        // Gunslinger: "combat or grit" (UC p.12). Grit alone fits; all three tags are on no feat at all.
        for feats in [["feat:extra_grit", "feat:toughness", "feat:alertness"], ["feat:power_attack", "feat:toughness", "feat:alertness"]] {
            let budget = budget_of("gunslinger", 4, &[], &feats);
            assert_eq!(budget.over_by(), 0, "{feats:?}");
            assert_eq!(numbers(&budget, "gunslinger_bonus_feats"), (1, 1, 0), "{feats:?}");
        }
        let neither = budget_of("gunslinger", 4, &[], &["feat:endurance", "feat:toughness", "feat:alertness"]);
        assert_eq!(neither.over_by(), 1);
    }

    /// `TYPE:A.B` on a source ability category lists what the pool takes; a feat need carry only one
    /// (UC p.47's Gladiator: "combat or performance"). Psychic Warrior holds the same shape on a `Pool` row.
    #[test]
    fn feat_budget_an_offers_tag_list_is_any_of() {
        for feat in ["feat:power_attack", "feat:greater_psionic_shot"] {
            let budget = budget_of("psychic_warrior", 1, &[], &[feat, "feat:toughness"]);
            assert_eq!(budget.over_by(), 0, "{feat}: {:?}", budget.pools());
            assert_eq!(numbers(&budget, "psychic_warrior_feat"), (1, 1, 0), "{feat}");
        }
    }

    /// ACG p.28: at 3rd and every three levels after. `#bonus6..11` repeat `#bonus0..5` line for line.
    #[test]
    #[ignore = "slow"]
    fn feat_budget_a_repeated_line_counts_once() {
        for (level, want) in [(3, 1), (6, 2), (9, 3), (12, 4), (15, 5), (18, 6), (20, 6)] {
            assert_eq!(granted_at("hunter", level, "hunter_teamwork_feats"), Some(want), "hunter {level}");
        }
        assert_eq!(granted_at("hunter", 2, "hunter_teamwork_feats"), None);
    }

    fn budget_holding(class: &str, level: u8, rule_ids: &[&str]) -> FeatBudget {
        let fixture = load_sweep_fixture().expect("census fixture");
        let mut input = input_for(&fixture, class, level);
        without_a_racial_feat(&mut input);
        input.chosen.selected_feats = Vec::new();
        let base = compute_pilot_base_chassis(&input);
        let mut seed = HeldSeed::from_character(&input, &base);
        seed.rule_ids.extend(rule_ids.iter().map(|id| (*id).to_owned()));
        feat_budget_of_seed(package(), &input, &base, &seed)
    }

    #[test]
    #[ignore = "slow"]
    fn feat_budget_an_archetypes_offer_is_read_by_the_same_rule() {
        // The grant is read. Not its number: the class's own grant stays held once the archetype's
        // off-switch rises (the held set only grows), so both rows add to one variable. E1.6's receipt
        // says so; no live path holds an archetype.
        let daring = &["advanced_class_guide:class_feature:swashbuckler_archetype_daring_infiltrator"];
        assert!(package().rule(daring[0]).is_some());
        let budget = budget_holding("swashbuckler", 4, daring);
        let pool = budget.pool("daring_infiltrator_bonus_feats").unwrap_or_else(|| panic!("{:?}", budget.pools()));
        assert!(pool.granted >= 1 && pool.admits(&HeldFeat { tag_sets: vec![vec!["Combat".to_owned()]], ids: Vec::new() }), "{pool:?}");
        assert!(budget_holding("swashbuckler", 3, daring).pool("daring_infiltrator_bonus_feats").is_none());

        // OA p.100: at 4th, 8th, 12th and 16th.
        let host = &["occult_adventures:class_feature:occultist_archetype_battle_host"];
        assert!(package().rule(host[0]).is_some());
        assert!(budget_holding("occultist", 3, host).pool("battle_host_bonus_feats").is_none());
        for (level, want) in [(4, 1), (8, 2), (16, 4), (20, 4)] {
            let budget = budget_holding("occultist", level, host);
            assert_eq!(budget.pool("battle_host_bonus_feats").map(|p| p.granted), Some(want), "occultist {level}: {:?}", budget.pools());
        }
    }

    /// A feat's own chooser picks among feats the character holds; it hands out nothing.
    #[test]
    fn feat_budget_a_feats_own_chooser_is_not_a_pool() {
        let budget = budget_of("rogue", 3, &[], &["feat:martial_versatility", "feat:point_blank_master"]);
        assert_eq!(budget.pools().iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["level"], "{:?}", budget.pools());
        assert_eq!(budget.over_by(), 0);
        // Martial Flexibility's pick lasts a minute and takes no slot.
        let brawler = budget_holding("brawler", 3, &["advanced_class_guide:class_feature:martial_flexibility_feat"]);
        assert_eq!(brawler.pools().iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["level", "brawler_bonus_feat"], "{:?}", brawler.pools());
    }

    /// What E1.6's receipt lists by name: the record holds the grant in prose, and its gates do not
    /// carry the number. Dragon Disciple's two gates are both "at 2nd"; Sentinel's one is. Inventing a
    /// count from them would be wrong at 5th and 7th, so these read no pool until the record holds one.
    #[test]
    fn feat_budget_a_grant_held_only_as_prose_invents_no_number() {
        for (class, level) in [("dragon_disciple", 8), ("sentinel", 7)] {
            let budget = budget_of(class, level, &[], &[]);
            assert_eq!(budget.pools().iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["level"], "{class}: {:?}", budget.pools());
        }
    }

    /// The whole package, so a new record of this shape, or a look-alike the predicate lets in, is seen.
    #[test]
    fn feat_budget_the_offer_shape_reads_these_records_and_no_others() {
        let mut read: Vec<&str> = package().rules.values().filter(|rule| offered_feat_grant(package(), rule).is_some()).map(|rule| rule.id.as_str()).collect();
        read.sort_unstable();
        assert_eq!(
            read,
            [
                "advanced_class_guide:class_feature:daring_infiltrator_bonus_feats",
                "advanced_class_guide:class_feature:swashbuckler_bonus_feats",
                "occult_adventures:class_feature:battle_host_bonus_feats",
                "technology_guide:class_feature:techslinger_bonus_feats",
                "ultimate_combat:class_feature:gunslinger_bonus_feats",
            ]
        );
        let gunslinger = offered_feat_grant(package(), package().rule("ultimate_combat:class_feature:gunslinger_bonus_feats").unwrap()).unwrap();
        assert_eq!(gunslinger.pool, "gunslinger_bonus_feats");
        assert_eq!(gunslinger.lists, [&["GunslingerFeat".to_owned(), "Combat".to_owned(), "Grit".to_owned()][..]]);
    }

    #[test]
    fn feat_budget_a_line_repeats_only_with_the_same_target_value_gate_and_offer() {
        let line = |n: u8| package().rule(&format!("advanced_class_guide:class_feature:hunter_teamwork_feats#bonus{n}")).unwrap();
        // The record holds each line once (bonus0..5), so a repeat is made here: line 0 said again.
        let mut again = line(0).clone();
        again.id = "advanced_class_guide:class_feature:hunter_teamwork_feats#bonus6".to_owned();
        assert!(repeats_the_line(&again, line(0)));
        assert!(!repeats_the_line(line(1), line(0)), "another level's gate");
        assert!(!repeats_the_line(line(5), line(0)), "another level's gate");
        let principal = package().rule("advanced_class_guide:class_feature:hunter_teamwork_feats").unwrap();
        assert!(!repeats_the_line(line(0), principal));
        let other_record = package().rule("core_rulebook:class_feature:fighter_bonus_feats#bonus1").unwrap();
        assert!(!repeats_the_line(other_record, line(0)));
        // A line of another record, with another gate, is not a repeat either.
        let fighter = |n: u8| package().rule(&format!("core_rulebook:class_feature:fighter_bonus_feats#bonus{n}")).unwrap();
        assert!(!repeats_the_line(fighter(11), other_record), "another level's gate");
    }

    /// Two books `.MOD` the one PCGen object `Default` with the same line (`iswg_abilities.lst:6`,
    /// `gttrk_abilities.lst:6`: `BONUS:ABILITYPOOL|Region of Origin|1|TYPE=Background`): one region of origin, not two.
    #[test]
    fn feat_budget_an_always_held_line_two_books_modify_repeats_and_counts_once() {
        let world = package().rule("inner_sea_world_guide:ability:default").unwrap();
        let river = package().rule("guide_to_the_river_kingdoms:ability:default").unwrap();
        assert!(repeats_the_line(river, world));
        assert!(repeats_the_line(world, river));
        // The same `Default.MOD` in a class abilities file (`isp_abilities_class.lst:33`) is filed as a
        // class feature by its file's name; it is still the one object, and its line counts once.
        let primer = package().rule("inner_sea_primer:class_feature:default").unwrap();
        assert!(repeats_the_line(primer, world));
        assert!(repeats_the_line(world, primer));
    }

    #[test]
    fn feat_budget_only_counts_pools_named_for_the_characters_feats() {
        assert!(!named_for_the_characters_feats("mythic_path_feature_archmage_arcana"), "`feature` is not the word `feat`");
        assert!(named_for_the_characters_feats("wizard_bonus_feat"));
        assert!(named_for_the_characters_feats("hunter_teamwork_feats"));
        assert!(!named_for_the_characters_feats("hunter_precise_companion_feat"), "a companion's pick is not the character's");
    }

    /// The feat-parent pools among the 29 E3.12 gave corpus members, with the class whose seed holds their grant:
    /// a character holding the grant is granted the pool, and the pool takes its own list (one of its category's
    /// types), not any feat. A `TYPE:A.B` category the converter writes no offer for (`DruidShamanEagle`,
    /// `MarksmanBonus.FinesseMarksmanBonus`) is read through its member filter (`_pool_members.json`).
    #[test]
    #[ignore = "slow"]
    fn feat_budget_every_member_typed_feat_pool_takes_its_own_list_for_a_holder_of_its_grant() {
        const POOLS: [(&str, &str); 14] = [
            ("Cloaked Wolf Bonus Feat", "inquisitor"),
            ("Death Slayer Bonus Feat", "death_slayer"),
            ("Druid Bear Shaman Feat", "druid"),
            ("Druid Eagle Shaman Feat", "druid"),
            ("Druid Lion Shaman Feat", "druid"),
            ("Druid Serpent Shaman Feat", "druid"),
            ("Druid Wolf Shaman Feat", "druid"),
            ("Finesse Marksman Bonus Feat", "marksman"),
            ("Mammoth Rider Born Survivor Feat", "mammoth_rider"),
            ("Psionic Fighter Starting Feat", "fighter"),
            ("Sniper Marksman Bonus Feat", "marksman"),
            ("Swashbuckler Weapon Proficiency", "rogue"),
            ("Vexing Daredevil Bonus Stare Feat", "mesmerist"),
            ("Volley Marksman Bonus Feat", "marksman"),
        ];
        let fixture = load_sweep_fixture().expect("census fixture");
        let feats: Vec<HeldFeat> =
            package().rules_of_kind("feat").filter(|rule| !rule.id.contains('#')).map(|rule| HeldFeat { tag_sets: vec![rule.tags.clone()], ids: vec![rule.id.clone()] }).collect();
        let mut failed = Vec::new();
        for (name, class) in POOLS {
            let slug = id_slug(name);
            let grants: Vec<&SheetRule> =
                package().rules.values().filter(|rule| matches!(&rule.target, Some(BonusTarget::Pool(p)) if *p == slug)).collect();
            assert!(grants.iter().any(|rule| feat_pool_of(rule).is_some()), "{name} is a Feats-sub-tab pool");
            let mut held: Vec<String> = grants.iter().map(|rule| rule.id.split('#').next().unwrap_or(&rule.id).to_owned()).collect();
            held.extend(grants.iter().flat_map(|rule| &rule.granted_by).filter_map(|grant| match &grant.by {
                Granter::Rule(id) => Some(id.clone()),
                _ => None,
            }));
            let input = input_for(&fixture, class, 20);
            let base = compute_pilot_base_chassis(&input);
            let mut seed = HeldSeed::from_character(&input, &base);
            seed.rule_ids.extend(held);
            let budget = feat_budget_of_seed(package(), &input, &base, &seed);
            let verdict = match budget.pool(&slug) {
                None => "not granted".to_owned(),
                Some(pool) if !pool.restricted() => format!("takes any feat ({} granted)", pool.granted),
                Some(pool) => match feats.iter().filter(|feat| pool.admits(feat)).count() {
                    0 => "takes no feat".to_owned(),
                    _ => continue,
                },
            };
            failed.push(format!("{name}: {verdict}"));
        }
        assert!(failed.is_empty(), "{} of {} feat pools list no member of their own: {failed:?}", failed.len(), POOLS.len());
    }

    /// The 11 Feats-sub-tab pools whose member filter names only `ABILITYLIST:` rules: every grant of each
    /// reads the names. UC p.39: an ape shaman "gains one of the following bonus feats: Diehard, Endurance,
    /// Great Fortitude, Improved Bull Rush, and Toughness". With the class whose seed holds its grant, the
    /// pool takes the feats the filter names and no other. Not here: `unlocked_talent_feat`, whose one grant
    /// (Blue ~ Psionic Prodigy) is gated on holding itself, a key the converter wrote as `MissingRule`, so no
    /// character is granted it (card E3.23).
    #[test]
    #[ignore = "slow"]
    fn named_feat_filter_pools_take_only_the_feats_they_name() {
        const NAMED_ONLY: [&str; 11] = [
            "amateur_gunslinger_feat",
            "ape_shaman_feat",
            "bat_shaman_feat",
            "boar_shaman_feat",
            "canine_ferocity_feat",
            "contemplative_knowledge_bonus_feat",
            "gendarme_bonus_feat",
            "healing_surge_feat",
            "master_craftsman_feat",
            "rapid_reload_feat",
            "unlocked_talent_feat",
        ];
        for pool_id in NAMED_ONLY {
            let members = pool_members(pool_id).unwrap_or_else(|| panic!("{pool_id} has a member filter"));
            for rule in package().rules.values().filter(|rule| matches!(&rule.target, Some(BonusTarget::Pool(p)) if p == pool_id)) {
                let grant = feat_grant_of(package(), rule).unwrap_or_else(|| panic!("{} is a feat grant", rule.id));
                assert_eq!((grant.lists.len(), grant.named), (0, members.rules.as_slice()), "{}", rule.id);
            }
        }
        const POOLS: [(&str, &str); 10] = [
            ("amateur_gunslinger_feat", "cryptic"),
            ("ape_shaman_feat", "druid"),
            ("bat_shaman_feat", "druid"),
            ("boar_shaman_feat", "druid"),
            ("canine_ferocity_feat", "cavalier"),
            ("contemplative_knowledge_bonus_feat", "wilder"),
            ("gendarme_bonus_feat", "cavalier"),
            ("healing_surge_feat", "wilder"),
            ("master_craftsman_feat", "aegis"),
            ("rapid_reload_feat", "marksman"),
        ];
        let fixture = load_sweep_fixture().expect("census fixture");
        let mut failed = Vec::new();
        for (pool_id, class) in POOLS {
            let members = pool_members(pool_id).unwrap_or_else(|| panic!("{pool_id} has a member filter"));
            assert!(members.any_tags.is_empty() && !members.rules.is_empty(), "{pool_id} is filtered by named rules only");
            let grants: Vec<&SheetRule> =
                package().rules.values().filter(|rule| matches!(&rule.target, Some(BonusTarget::Pool(p)) if p == pool_id)).collect();
            assert!(grants.iter().any(|rule| feat_pool_of(rule).is_some()), "{pool_id} is a Feats-sub-tab pool");
            let mut held: Vec<String> = grants.iter().map(|rule| rule.id.split('#').next().unwrap_or(&rule.id).to_owned()).collect();
            held.extend(grants.iter().flat_map(|rule| &rule.granted_by).filter_map(|grant| match &grant.by {
                Granter::Rule(id) => Some(id.clone()),
                _ => None,
            }));
            let input = input_for(&fixture, class, 20);
            let base = compute_pilot_base_chassis(&input);
            let mut seed = HeldSeed::from_character(&input, &base);
            seed.rule_ids.extend(held);
            let budget = feat_budget_of_seed(package(), &input, &base, &seed);
            let Some(pool) = budget.pool(pool_id) else {
                failed.push(format!("{pool_id}: not granted"));
                continue;
            };
            let named = members.rules.iter().find(|id| package().rule(id).is_some()).expect("a named feat in the package");
            if !pool.admits(&held_feat(package(), split_rule_id(named).2)) {
                failed.push(format!("{pool_id}: refuses its own {named}"));
            }
            if pool.admits(&held_feat(package(), "feat:alertness")) {
                failed.push(format!("{pool_id}: takes Alertness, which it does not name"));
            }
        }
        let ape = budget_holding("druid", 20, &["ultimate_combat:class_feature:druid_archetype_ape_shaman", "ultimate_combat:class_feature:ape_shaman_bonus_feat"]);
        let ape = ape.pool("ape_shaman_feat").unwrap_or_else(|| panic!("{:?}", ape.pools()));
        if !ape.admits(&held_feat(package(), "Toughness")) || ape.admits(&held_feat(package(), "Power Attack")) {
            failed.push(format!("ape_shaman_feat: Toughness in, Power Attack out: {ape:?}"));
        }
        assert!(failed.is_empty(), "{} of {} named-feat pools held by a seed fail: {failed:?}", failed.len(), POOLS.len());
    }

    /// UP p.311: a blue with Psionic Prodigy "gain[s] Unlocked Talent as a bonus feat". Its grant is gated on
    /// holding itself (`PREABILITY ... Blue ~ Psionic Prodigy`), which the converter resolves to its own id
    /// (card E3.23), so the 11th named-feat pool is granted, once, and takes Unlocked Talent and no other feat.
    #[test]
    #[ignore = "slow"]
    fn a_blue_holding_psionic_prodigy_gets_only_unlocked_talent() {
        let prodigy = "ultimate_psionics:monster_ability:blue_psionic_prodigy";
        assert!(package().rule(prodigy).is_some());
        let budget = budget_holding("wilder", 1, &[prodigy]);
        let pool = budget.pool("unlocked_talent_feat").unwrap_or_else(|| panic!("not granted: {:?}", budget.pools()));
        assert_eq!(pool.granted, 1, "{pool:?}");
        assert!(pool.admits(&held_feat(package(), "Unlocked Talent")), "{pool:?}");
        assert!(!pool.admits(&held_feat(package(), "feat:alertness")) && !pool.admits(&held_feat(package(), "Power Attack")), "{pool:?}");
        assert!(budget_holding("wilder", 1, &[]).pool("unlocked_talent_feat").is_none());
    }
}
