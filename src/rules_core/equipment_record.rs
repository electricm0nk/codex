//! The live side's own converted equipment record.
//!
//! SD-35 `AT-35-E6-003-RULED` cycle 10, `decisions.md` §11 ("not one line of
//! PCGen in our live code") and §19 (operator ruling B16: naming
//! `pcgen_import` in shipping code under a live root is a hit).
//!
//! ## What this closes
//!
//! Cycle 8 gave the spell kind a converted shape of its own
//! ([`crate::rules_core::spell_record::CorpusSpellRecord`]) and every census
//! since has named the equipment kind as the piece still open: nine live
//! consumers reading `EquipmentRecord.tokens` / `EquipmentRecord.bonus_chains`
//! -- the ingest format's own token arrays -- as their data type.
//!
//! Cycles 8 and 9 both refused a `CorpusEquipmentRecord` that would *carry
//! those arrays*, on the correct ground that moving PCGen token structures
//! under a live root is worse than the hit it clears. **This record carries no
//! array.** Every field on it is a settled value: a weight in pounds, a price
//! in gold, a resolved `+2 enhancement bonus to Str`. The token spelling, the
//! `BONUS:` chain grammar and the qualifier traversal stay on the converter
//! side, in [`crate::pcgen_import::ir_converter::equipment_record_to_corpus`],
//! which is where `decisions.md` §11 rules that rule conversion happens.
//!
//! That is the sheet rule (`decisions.md` §1) applied to the equipment kind:
//! the sheet prints one final number, and the number is settled at ingest.
//!
//! ## Who builds one
//!
//! One producer: [`crate::pcgen_import::ir_converter::equipment_record_to_corpus`],
//! called from [`crate::pcgen_import::ir_converter::convert_equipment_record`],
//! which is the single construction point of the canonical envelope's
//! `Equipment` payload. A record read from `data/corpus/**/equipment/*.json`
//! reaches it through [`crate::rules_core::corpus_loader::load_equipment_corpus`]
//! on exactly the same path, so there is one conversion, not two.
//!
//! ## What is deliberately NOT on it yet
//!
//! Nothing a live consumer still reads off the parser row. Cycle 12 settled
//! the last of them -- the weapon half and the two `EQMOD:`-referenced steps
//! (see below) -- so every remaining `pcgen_import` hit under
//! `src/rules_core/` belongs to a different group than this one.
//!
//! What is still absent is absent because no consumer asks for it, never
//! because a value resisted settling: a field absent from this struct is a
//! question the live side does not ask, not a value we failed to settle.
//!
//! ## What cycle 12 added
//!
//! The weapon half -- what `damage_total` reads (base damage dice and the
//! `BASEITEM:` stand-in identity, wield category, critical threat range and
//! multiplier) -- plus the two values a record contributes **as a referenced
//! modifier** (`damage_size_steps`, `weight_divisor`) and the two weapon
//! predicates `equipment_effects` asked of a parser row (`is_natural_attack`,
//! `is_shield`, with `states_base_damage` carrying the presence half of the
//! "is this an actively-wielded weapon" test). Each is a settled value; the
//! `DAMAGE:`, `BASEITEM:`, `WIELD:`, `CRITRANGE:`, `CRITMULT:`, `TYPE:`,
//! `BONUS:EQMWEAPON|DAMAGESIZE` and `BONUS:EQM|WEIGHTDIV` grammar stayed on
//! the converter.
//!
//! ## What cycle 11 added
//!
//! The armour, skill, named-variable and weapon-enhancement halves -- what
//! `equipment_effects::arms_armor`, `::general` and `::equipmods` read. Each
//! of those three modules held the ingest format's own vocabulary
//! (`ACCHECK:`, `MAXDEX:`, `SPELLFAILURE:`, `BONUS:COMBAT|AC`,
//! `BONUS:SKILL`, `BONUS:VAR`, `BONUS:WEAPON|…|TYPE=Enhancement`, `SR:`,
//! `TEMPBONUS:`, `EQMOD:`) to answer a question whose answer is one settled
//! number. The grammar moved to
//! [`crate::pcgen_import::ir_converter::equipment_record_to_corpus`]; the
//! numbers live here.

use crate::rules_core::damage_total::{DiceExpression, WieldCategory};
use crate::rules_core::equipment_effects::general::{SkillCheckBonus, VarBonus};
use crate::rules_core::equipment_effects::equipmods::WeaponEnhancementBonus;
use crate::rules_core::equipment_effects::intelligent_item::IntelligentItemContribution;
use crate::rules_core::equipment_effects::magic_items::AbilityScoreBonus;
use crate::rules_core::equipment_effects::EquipmentStatEffect;

/// One standing bonus an item states. `target` is the sheet's own word: `ability:strength`,
/// `save:will`, `skill:acrobatics`, `attack`, `initiative`, `speed`, `cmb`, `cmd`; or `skill_set:all`
/// and the like, a word `equipment_effects::skill_set_rows` reads as rows; or `speed_percent`, which
/// is a multiplier in whole percent and not an addend.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StatedBonus {
    pub target: String,
    /// The engine's word for the type. `None` adds to any other.
    pub bonus_type: Option<String>,
    pub value: i16,
}

/// One equipment or equipment-modifier item as the live side holds it: the
/// converted, settled values of a corpus equipment record.
///
/// `None` on an optional field is honest absence -- the source record does not
/// state that value -- never a fabricated zero. This is the same discipline
/// the consumer modules stated before the values moved here.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CorpusEquipmentRecord {
    /// The item's corpus identity: its own key when the source record carried
    /// one, else its name. The same rule
    /// [`crate::rules_core::equipment_resolver::equipment_id_resolve`] uses to
    /// decide what a needle resolves against.
    pub identity: String,
    /// The item's display name.
    pub name: String,
    /// Item weight in pounds.
    pub weight_lbs: Option<f64>,
    /// Item price in gold pieces.
    pub cost_gp: Option<f64>,
    /// The item's settled ability-score enhancement, e.g. a Belt of Giant
    /// Strength +2's `+2` to Str, or a Potion of Bull's Strength's `+4`.
    pub ability_score_bonus: Option<AbilityScoreBonus>,
    /// The item's settled contribution to an intelligent item's stat block.
    /// See [`IntelligentItemContribution`]'s own doc comment for why
    /// `ego_bonus` is a partial sum.
    pub intelligent_item: Option<IntelligentItemContribution>,
    /// The item's own settled armour/shield stat contribution: AC bonus, max
    /// Dex, arcane spell-failure chance and armour check penalty. Every field
    /// `None` for an item that states none of them (a longsword, a trade
    /// good) -- honest absence, never a fabricated zero.
    pub stat_effect: EquipmentStatEffect,
    /// The item's AC contribution **as a referenced modifier**: the same
    /// number [`Self::stat_effect`]'s `armor_class_bonus` carries, minus the
    /// consumable-triggered fallback, which is a character-side temporary
    /// effect and is never summed into a host item's armour total. Kept as
    /// its own field because a modifier record is read only for this value.
    pub armor_class_chain_bonus: Option<i16>,
    /// The bonus type of the chain [`Self::stat_effect`]'s `armor_class_bonus` was read from, in the
    /// engine's word (`Deflection`, `Armor`, `NaturalArmor`). `None` when the chain states none, or
    /// says it stacks with itself, so it adds to any other.
    #[serde(default)]
    pub armor_class_bonus_type: Option<String>,
    /// What the item states standing on the wearer's saves, ability scores and named skills, one
    /// row per target. A condition (a class, a race, a deity) or a formula keeps a chain out: the
    /// item's words print it.
    #[serde(default)]
    pub stated_bonuses: Vec<StatedBonus>,
    /// The item's settled circumstance bonus to one named skill.
    pub skill_check_bonus: Option<SkillCheckBonus>,
    /// The item's settled flat bonuses to named rules variables, one row per
    /// name. Empty when the item states none.
    pub var_bonuses: Vec<VarBonus>,
    /// The item's settled weapon to-hit / damage enhancement.
    pub weapon_enhancement: Option<WeaponEnhancementBonus>,
    /// The item's settled flat Spell Resistance grant.
    pub spell_resistance_bonus: Option<i16>,
    /// The corpus identities of the modifier items attached to this one, in
    /// the order the source record names them. A **list of item identities**,
    /// not a token: the attachment grammar the identities were read out of
    /// stays on the converter side. Some entries resolve to no corpus record
    /// at all -- that is the same resolve-or-skip discipline the live side
    /// applied to the token's own segments before the list was settled.
    pub eqmod_references: Vec<String>,
    /// The item's settled base damage die, e.g. a longsword's `1d8`. `None`
    /// for an item that states no base damage at all, **and** for one whose
    /// stated value is not PF1's canonical `<count>d<size>` shape -- the same
    /// honest absence [`crate::rules_core::damage_total::DiceExpression::parse`]
    /// gave before the value was settled, never a fabricated roll.
    pub base_damage_dice: Option<DiceExpression>,
    /// Whether the source record states a base damage value **at all**,
    /// including one [`Self::base_damage_dice`] declines to parse. This is the
    /// "is this an actively-wielded weapon" signal, which has always been
    /// presence, not parseability: an item that states damage it does not
    /// spell as `<count>d<size>` is still a weapon.
    pub states_base_damage: bool,
    /// The corpus identity of the item whose own stats stand in for this
    /// one's, when the source record states none of its own -- the real corpus
    /// convention behind `Crossbow (Light)` naming `Light Crossbow (Base)`. An
    /// **item identity**, not a token: the caller chases it one hop through the
    /// same resolver, exactly as it did before the identity was settled.
    pub base_item: Option<String>,
    /// The item's settled wield category, which governs how much of the
    /// wielder's Strength modifier reaches its damage roll (CRB p.187). `None`
    /// for an item that states none, and for one stating a category outside
    /// PF1's three.
    pub wield_category: Option<WieldCategory>,
    /// The item's settled critical threat range as inclusive natural-roll
    /// bounds, e.g. `(19, 20)` for a longsword. `None` for an item that states
    /// none, and for a stated width outside `1..=20`.
    pub critical_threat_range: Option<(u8, u8)>,
    /// The item's settled critical-hit damage multiplier, e.g. `2` for a
    /// longsword and `4` for a scythe. `None` for an item that states none,
    /// and for a stated multiplier below `2`.
    pub critical_multiplier: Option<u8>,
    /// The number of steps this item, **as a referenced modifier**, moves its
    /// host weapon's single-die damage progression -- Shield Spikes' `+1`
    /// step. `0` for an item that states none, which is the same "no step to
    /// apply" the caller distinguished before the value was settled.
    pub damage_size_steps: i32,
    /// The divisor this item, **as a referenced modifier**, applies to its
    /// host item's weight -- Darkleaf Cloth's `2`. `None` for an item that
    /// states none.
    pub weight_divisor: Option<f32>,
    /// Whether the item comes with a worn suit of medium or heavy armour other than a breastplate,
    /// so it weighs nothing beside one (CRB Gauntlet: "Medium and heavy armors (except breastplate)
    /// come with a gauntlet"; its weight cancelled under `PREEQUIP:1,TYPE.Medium,TYPE.Heavy`).
    /// Omitted from the settled bundle when `false`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub comes_with_a_suit: bool,
    /// Whether this item is one of PF1's natural attacks. The scope signal a
    /// `natural_attack_only` weapon enhancement (the Amulet of Mighty Fists
    /// family) is checked against before it may reach an ordinary weapon's
    /// roll.
    pub is_natural_attack: bool,
    /// Whether this item is a shield. A real corpus shield states a genuine
    /// shield-bash damage die, and a worn-but-not-bashing shield must not
    /// count as a second wielded weapon -- see
    /// [`crate::rules_core::equipment_effects`]'s own doc comment for the
    /// correction that forced this distinction.
    pub is_shield: bool,
    /// Whether the source record is an equipment **modifier** rather than an
    /// item in its own right.
    ///
    /// SD-35 `AT-35-E6-003-RULED` cycle 13. The canonical envelope answers
    /// `SourceContentPayload::kind_token()` with `"EQUIP"` or `"EQUIPMOD"`, and
    /// it used to read that straight off the parser row's own
    /// `EquipmentRecordKind`. The row left the envelope this cycle, so the
    /// distinction is settled here instead -- the same two-valued answer, from
    /// the same source record, on the side that ships.
    pub is_modifier: bool,
    /// Whether the item is a container a character can put other copies in: its type holds
    /// `Container` and it is not a weapon (SD-41 `decisions.md §31` R2). A weapon's own `CONTAINS`
    /// names its loaded ammunition, not a carried bag. Omitted from the settled bundle when `false`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub container: bool,
    /// What a container holds, settled only when [`Self::container`] is true; `Unstated` otherwise.
    #[serde(default, skip_serializing_if = "ContainerCapacity::is_unstated")]
    pub container_capacity: ContainerCapacity,
    /// What a container's contents weigh toward the carried total, in percent (SD-42 E4.7,
    /// `decisions.md §27.1`): `CONTAINS:*…` (a Bag of Holding) is 0, `CONTAINS:N%…` is 100 − N, any
    /// other 100. The capacity check still counts the contents in full. Omitted when 100.
    #[serde(default = "full_weight_pct", skip_serializing_if = "is_full_weight_pct")]
    pub contents_weight_pct: u8,
    /// Whether the item fires ammunition: its type holds `Projectile` (SD-41 `decisions.md §23`).
    /// `Thrown` does not count. Omitted from the settled bundle when `false`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub uses_ammunition: bool,
    /// The ammunition family an ammunition user's `CONTAINS` names (`Arrow`, `Bolt`,
    /// `FirearmBullet`), spaces removed; `None` when it names none (any ammunition fits).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ammunition_family: Option<String>,
    /// An `Ammunition`-typed item's type words, spaces removed, that a weapon's family is matched
    /// against; empty for anything that is not ammunition.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ammunition_kinds: Vec<String>,
    /// How many pieces one copy is, as the book sells it (`BASEQTY`: `Arrow, Flight (20)` is 20);
    /// `None` when the record states none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_quantity: Option<u32>,
    /// What the record adds to another item's price as an equipment modifier (SD-41
    /// `decisions.md §24`, Buy Custom). `None` when it states no `PLUS`, `ITYPE`, `ITEMCOST` or
    /// `COST` formula: such a modifier costs its flat [`Self::cost_gp`], or nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifier_price: Option<ModifierPrice>,
    /// Each spell the item lets its user cast (`SPELLS`, and a spell-effect modifier's `SPELLNAME`),
    /// in the order the record states them. Empty for an item that gives none. Omitted when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub item_spells: Vec<ItemSpell>,
}

/// One spell an item lets its user cast, as the item's record states it.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ItemSpell {
    /// The spell's name.
    pub spell: String,
    /// How often, as PCGen reads the record: `3/day`, `at will`, `1/round`, `2 charges a use`,
    /// `50 charges`, `1 use`.
    pub uses: String,
    /// The number in [`Self::uses`]; 0 at will, or when the record states a formula.
    pub times: u16,
    /// The caster level the record states, a number or a formula.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caster_level: Option<String>,
    /// The record states a prerequisite for this spell (a `PRE` part of its token).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub prerequisite: bool,
}

/// An equipment modifier's price on a host item, settled from its `COST`, `PLUS`, `ITYPE` and
/// `BONUS:ITEMCOST` chains: every term is linear in the host's base price, its weight and the
/// square of the host's enhancement total, so no formula is read at run time.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModifierPrice {
    /// The enhancement the modifier counts as (`Flaming` is a `+1`-equivalent).
    #[serde(default, skip_serializing_if = "is_zero_i16")]
    pub plus: i16,
    /// Whether it is a masterwork quality (mithral, darkwood): masterwork is in its price.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub masterwork_quality: bool,
    /// Type words the modifier gives its host (`+1`: `WeaponEnhancement`, `Magic`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grants: Vec<String>,
    /// The price terms, summed where each applies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terms: Vec<PriceTerm>,
    /// A term's formula or prerequisite was one the converter cannot state as a term: the
    /// modifier has no price, and a purchase that holds it is priced by Negotiate (`§30` Q6).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unpriced: bool,
}

/// One price term: `flat + per_base × base price + per_lb × weight + per_plus_squared × total²`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PriceTerm {
    /// Host type words, one of which the host must hold; empty for every host.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hosts: Vec<String>,
    /// Type words the host must hold (`PRETYPE`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    /// Type words the host must not hold (`!PRETYPE`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excludes: Vec<String>,
    /// Not charged when another modifier on the host is a masterwork quality.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unless_masterwork_quality: bool,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub flat_gp: f64,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub per_base_gp: f64,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub per_lb_gp: f64,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub per_plus_squared_gp: f64,
}

fn full_weight_pct() -> u8 {
    100
}

fn is_full_weight_pct(pct: &u8) -> bool {
    *pct == 100
}

fn is_zero_i16(n: &i16) -> bool {
    *n == 0
}

fn is_zero_f64(n: &f64) -> bool {
    *n == 0.0
}

/// A host item's price with `modifiers` on it, as PCGen's data prices it: the base, plus each
/// modifier's flat cost or its terms. `host_types` are the base's type words; the modifiers'
/// `grants` join them, and the enhancement total is the modifiers' summed `plus`. `Err` names
/// every modifier whose price is unknown (Negotiate, `decisions.md §30` Q6).
pub fn modified_price_gp(base_gp: f64, base_lb: f64, host_types: &[String], modifiers: &[&CorpusEquipmentRecord]) -> Result<f64, Vec<String>> {
    let prices: Vec<Option<&ModifierPrice>> = modifiers.iter().map(|m| m.modifier_price.as_ref()).collect();
    let mut types: Vec<String> = host_types.iter().map(|t| t.to_ascii_uppercase()).collect();
    types.extend(prices.iter().flatten().flat_map(|p| p.grants.iter().map(|t| t.to_ascii_uppercase())));
    let holds = |word: &String| types.contains(&word.to_ascii_uppercase());
    let plus_total = f64::from(prices.iter().flatten().map(|p| p.plus).sum::<i16>());
    let mut total = base_gp;
    let mut unpriced = Vec::new();
    for (index, (modifier, price)) in modifiers.iter().zip(&prices).enumerate() {
        let Some(price) = price else {
            total += modifier.cost_gp.unwrap_or(0.0);
            continue;
        };
        if price.unpriced {
            unpriced.push(modifier.identity.clone());
            continue;
        }
        let other_masterwork = prices.iter().enumerate().any(|(i, p)| i != index && p.is_some_and(|p| p.masterwork_quality));
        for term in &price.terms {
            let applies = (term.hosts.is_empty() || term.hosts.iter().any(holds))
                && term.requires.iter().all(holds)
                && !term.excludes.iter().any(holds)
                && !(term.unless_masterwork_quality && other_masterwork);
            if applies {
                total += term.flat_gp + term.per_base_gp * base_gp + term.per_lb_gp * base_lb + term.per_plus_squared_gp * plus_total * plus_total;
            }
        }
    }
    if unpriced.is_empty() { Ok(total) } else { Err(unpriced) }
}

/// A container's stated capacity (SD-41 `decisions.md §7`). `Unstated` covers a container that
/// states none. A weight-reduction kind (`*250`, `40%26`) states its capacity behind the flag
/// (SD-42 E4.7); the flag itself is [`CorpusEquipmentRecord::contents_weight_pct`].
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ContainerCapacity {
    Pounds(f64),
    Unlimited,
    #[default]
    Unstated,
}

impl ContainerCapacity {
    pub fn is_unstated(&self) -> bool {
        matches!(self, Self::Unstated)
    }
}

impl CorpusEquipmentRecord {
    /// Whether other copies can be put inside this one.
    pub fn is_container(&self) -> bool {
        self.container
    }

    /// The container's capacity; `Unstated` for a non-container.
    pub fn capacity(&self) -> ContainerCapacity {
        self.container_capacity
    }

    /// What each pound inside this container adds to the carried total (SD-42 E4.7): its
    /// `contents_weight_pct` over 100 for a container, 1 for anything else. A record built from
    /// `Default` states 0 %, so only a settled container reads the field.
    pub fn contents_weight_factor(&self) -> f64 {
        if self.container { f64::from(self.contents_weight_pct.min(100)) / 100.0 } else { 1.0 }
    }

    /// Whether the item fires ammunition (`Projectile`).
    pub fn uses_ammunition(&self) -> bool {
        self.uses_ammunition
    }

    /// The ammunition family the item fires, `None` when any ammunition fits.
    pub fn ammunition_family(&self) -> Option<&str> {
        self.ammunition_family.as_deref()
    }

    /// Whether the item is ammunition.
    pub fn is_ammunition(&self) -> bool {
        !self.ammunition_kinds.is_empty()
    }

    /// Whether the item is ammunition a weapon of `family` fires: any ammunition when the weapon
    /// names no family, else one whose type words or name hold the family (§23), ignoring case
    /// and spaces.
    pub fn is_ammunition_for(&self, family: Option<&str>) -> bool {
        let squash = |text: &str| text.replace(' ', "").to_lowercase();
        self.is_ammunition()
            && family.map(squash).is_none_or(|family| {
                self.ammunition_kinds.iter().any(|kind| squash(kind) == family) || squash(&self.name).contains(&family)
            })
    }

    /// Pieces in one copy: the stated `BASEQTY`, else 1.
    pub fn base_quantity(&self) -> u32 {
        self.base_quantity.unwrap_or(1)
    }

    /// Weight in pounds and price in gold, the pair
    /// [`crate::rules_core::encumbrance`] reads for one carried item.
    pub fn weight_and_cost(&self) -> (Option<f64>, Option<f64>) {
        (self.weight_lbs, self.cost_gp)
    }
}


#[cfg(test)]
mod container_tests {
    //! SD-41 E1.1 (`decisions.md §7, §31`): which settled records are containers and what they hold.
    //! The raw-corpus walks below are this test's second implementation of each figure; the live
    //! side reads only the settled `container` / `container_capacity` fields.
    use super::{ContainerCapacity, CorpusEquipmentRecord};
    use crate::rules_core::settled_corpus::{corpus_book_dirs, read_equipment_bundle, SettledBundleError};
    use std::path::{Path, PathBuf};

    fn repo() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                json_files(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "json") {
                out.push(path);
            }
        }
    }

    /// Every settled equipment record across the 30 corpus books, keyed `<book>/<path>`.
    fn settled() -> Vec<(String, CorpusEquipmentRecord)> {
        let mut rows = Vec::new();
        for book in corpus_book_dirs(&repo().join("data/corpus")) {
            let name = book.file_name().unwrap().to_string_lossy().to_string();
            let bundle = match read_equipment_bundle(&book) {
                Ok(bundle) => bundle,
                Err(SettledBundleError::Missing) if !book.join("equipment").is_dir() => continue,
                Err(err) => panic!("{}: {err}", book.display()),
            };
            rows.extend(bundle.records.into_iter().map(|(key, entry)| (format!("{name}/{key}"), entry.record)));
        }
        rows
    }

    fn settled_record(key: &str) -> CorpusEquipmentRecord {
        settled().into_iter().find(|(k, _)| k == key).unwrap_or_else(|| panic!("no settled record {key}")).1
    }

    /// The source corpus records' first value per token key, from `data/corpus/<book>/equipment/**`.
    fn corpus_token_maps() -> Vec<std::collections::BTreeMap<String, String>> {
        let mut files = Vec::new();
        for book in corpus_book_dirs(&repo().join("data/corpus")) {
            json_files(&book.join("equipment"), &mut files);
        }
        files
            .iter()
            .filter_map(|path| {
                let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
                let tokens = value.get("data")?.get("raw_tokens")?.as_array()?;
                let mut map = std::collections::BTreeMap::new();
                for token in tokens {
                    if let (Some(k), Some(v)) = (token["key"].as_str(), token["value"].as_str()) {
                        map.entry(k.to_string()).or_insert_with(|| v.to_string());
                    }
                }
                Some(map)
            })
            .collect()
    }

    fn kind_of(capacity: &ContainerCapacity) -> &'static str {
        match capacity {
            ContainerCapacity::Pounds(_) => "lb",
            ContainerCapacity::Unlimited => "unlim",
            ContainerCapacity::Unstated => "unstated",
        }
    }

    #[test]
    fn container_tag_population_is_pinned() {
        let mut files = Vec::new();
        for book in std::fs::read_dir(repo().join("data/sheet_rules")).unwrap().flatten() {
            json_files(&book.path().join("equipment"), &mut files);
        }
        let (mut tagged_files, mut tagged_rows, mut weapon_rows) = (0, 0, 0);
        for path in &files {
            let rows: Vec<serde_json::Value> = match serde_json::from_str(&std::fs::read_to_string(path).unwrap()) {
                Ok(serde_json::Value::Array(rows)) => rows,
                _ => continue,
            };
            let has = |row: &serde_json::Value, tag: &str| {
                row["tags"].as_array().is_some_and(|tags| tags.iter().any(|t| t == tag))
            };
            let container_rows: Vec<_> = rows.iter().filter(|row| has(row, "Container")).collect();
            tagged_files += usize::from(!container_rows.is_empty());
            tagged_rows += container_rows.len();
            weapon_rows += container_rows.iter().filter(|row| has(row, "Weapon")).count();
        }
        // + adventurers_armory's equipment rules (15 files, 16 rows, 3 weapons): (243, 284, 126) -> (258, 300, 129).
        // + technology_guide's equipment rules: (258, 300, 129) -> (260, 302, 130).
        // + heroes_of_golarion's Air Repeater and Breech-Loader (two Container weapons): (260, 302, 130) -> (262, 304, 132).
        // + STC-50 batch 1 (J1): (262, 304, 132) -> (279, 328, 133).
        // + STC-50 batch 2 (J2): (279, 328, 133) -> (286, 343, 133).
        // + batch 4 (J4): (286, 343, 133) -> (288, 345, 135) (this test's failing run).
        assert_eq!((tagged_files, tagged_rows, weapon_rows), (330, 416, 165), "sheet-rule Container tag population");
    }

    #[test]
    fn container_capacity_population_is_pinned() {
        // The source population: every corpus record with a CONTAINS token, by its first field.
        let maps = corpus_token_maps();
        // The weight flag (`*`, `N%`) is stripped first: the capacity stands behind it (SD-42 E4.7).
        let first_kind = |value: &str| {
            let first = value.split('|').next().unwrap_or("");
            let first = first.strip_prefix('*').unwrap_or_else(|| first.split_once('%').map_or(first, |(_, rest)| rest));
            if first.starts_with("UNLIM") {
                "unlim"
            } else if first.parse::<f64>().is_ok() {
                "lb"
            } else {
                "other"
            }
        };
        let contains: Vec<&str> = maps.iter().filter_map(|m| m.get("CONTAINS").map(|v| first_kind(v))).collect();
        let count = |rows: &[&str], kind: &str| rows.iter().filter(|k| **k == kind).count();
        assert_eq!(
            (contains.len(), count(&contains, "lb"), count(&contains, "unlim"), count(&contains, "unstated"), count(&contains, "other")),
            // + adventurers_armory's 12 CONTAINS records (3 lb, 9 unlimited): (221, 132, 89) -> (233, 135, 98).
            // + technology_guide's 1 CONTAINS record (unlimited): (233, 135, 98) -> (234, 135, 99).
            // + heroes_of_golarion's 2 CONTAINS records (Air Repeater, Breech-Loader; `CONTAINS:1|FirearmCartridge=..`,
            // a number first): (234, 135, 99) -> (236, 137, 99).
            // + STC-50 batch 1 (J1): (236, 137, 99) -> (252, 147, 105).
            // + STC-50 batch 2 (J2): (252, 147, 105) -> (259, 149, 110).
            // + batch 4 (J4): (259, 149, 110) -> (261, 150, 111) (this test's failing run).
            (305, 168, 137, 0, 0),
            "CONTAINS records by first field, behind the weight flag (the 49 `*` records were unstated)"
        );

        // The settled containers: Container-typed, not a weapon (no DAMAGE, no Weapon type word).
        // Implementation A: the settled bundles. Implementation B: the source records, with the
        // cited capacity override list (`decisions.md §32`) applied by `KEY`.
        let settled = settled();
        let overrides: Vec<serde_json::Value> = serde_json::from_str(
            &std::fs::read_to_string(repo().join("data/capacity_overrides/container-capacities.json")).unwrap(),
        )
        .unwrap();
        let overridden = |m: &std::collections::BTreeMap<String, String>| {
            m.get("KEY").is_some_and(|key| overrides.iter().any(|row| row["key"] == key.as_str()))
        };
        let a: Vec<&str> =
            settled.iter().filter(|(_, r)| r.is_container()).map(|(_, r)| kind_of(&r.capacity())).collect();
        let b: Vec<&str> = maps
            .iter()
            .filter(|m| {
                let words: Vec<&str> = m.get("TYPE").map_or(vec![], |t| t.split('.').collect());
                words.contains(&"Container") && !words.contains(&"Weapon") && !m.contains_key("DAMAGE")
            })
            .map(|m| if overridden(m) { "lb" } else { m.get("CONTAINS").map_or("unstated", |v| match first_kind(v) {
                "other" => "unstated",
                kind => kind,
            }) })
            .collect();
        let tally = |rows: &[&str]| (rows.len(), count(rows, "lb"), count(rows, "unlim"), count(rows, "unstated"));
        assert_eq!(tally(&a), tally(&b), "settled containers agree with the source predicate");
        // 130 -> 139 unlimited +9: the newest equipment book's sash, three hollow canes, four treasure
        // chests and spring-loaded scroll case (1766d2d0c5).
        // 139 -> 153: adventurers_armory's 14 containers, lb +2, unlimited +8, and 4 whose oracle row
        // states no CONTAINS (False-Bottomed Chest, False-Bottomed Cup, Poison Pill Ring and its
        // POISON_RING twin): unstated, as the source says.
        // 153 -> 154: technology_guide's one container, unlimited +1.
        // 154 -> 170: the STC-50 batch 1 containers, lb +10, unlimited +6 (J1, this test's failing run).
        // 170 -> 177: the STC-50 batch 2 containers, lb +2, unlimited +5 (J2, this test's failing run).
        assert_eq!(tally(&a), (199, 102, 90, 7), "settled containers: total, lb, unlimited, unstated (the Backpack: 60 lb)");
        // SD-42 E4.7: the weightless containers, settled (A) and by the source's flag (B).
        let flagged_a = settled.iter().filter(|(_, r)| r.is_container() && r.contents_weight_pct < 100).count();
        let flagged_b = maps
            .iter()
            .filter(|m| {
                let words: Vec<&str> = m.get("TYPE").map_or(vec![], |t| t.split('.').collect());
                words.contains(&"Container") && !words.contains(&"Weapon") && !m.contains_key("DAMAGE")
            })
            .filter(|m| m.get("CONTAINS").is_some_and(|v| v.starts_with('*') || v.split('|').next().is_some_and(|f| f.contains('%'))))
            .count();
        // + 2 with adventurers_armory's Elephant and Pack Animal, Yak (CONTAINS:*690|Any; 48 before).
        // 50 -> 58 with the STC-50 batch 1 containers (J1).
        // 58 -> 60 with the STC-50 batch 2 containers (J2).
        assert_eq!((flagged_a, flagged_b), (61, 61), "weightless containers: settled, source");
        assert!(
            settled.iter().all(|(_, r)| r.is_container() || r.capacity() == ContainerCapacity::Unstated),
            "capacity is settled only on containers"
        );
    }

    /// SD-41 E1.6 (`decisions.md §23, §31`): the settled ammunition fields agree with the source
    /// tokens: `Projectile` users, users naming a `CONTAINS` family, `Ammunition` items, `BASEQTY`.
    #[test]
    fn ammunition_population_is_pinned() {
        let settled = settled();
        let a = (
            settled.iter().filter(|(_, r)| r.uses_ammunition()).count(),
            settled.iter().filter(|(_, r)| r.ammunition_family().is_some()).count(),
            settled.iter().filter(|(_, r)| r.is_ammunition()).count(),
            settled.iter().filter(|(_, r)| r.base_quantity.is_some()).count(),
        );
        let maps = corpus_token_maps();
        let words = |m: &std::collections::BTreeMap<String, String>| m.get("TYPE").map_or(Vec::new(), |t| t.split('.').map(str::to_owned).collect::<Vec<_>>());
        let projectile: Vec<_> = maps.iter().filter(|m| words(m).iter().any(|w| w == "Projectile")).collect();
        let family = |m: &&&std::collections::BTreeMap<String, String>| {
            m.get("CONTAINS").and_then(|c| c.split('|').nth(1)).map(|f| f.split('=').next().unwrap_or("").replace(' ', ""))
                .is_some_and(|f| !f.is_empty() && f != "Any")
        };
        let b = (
            projectile.len(),
            projectile.iter().filter(family).count(),
            maps.iter().filter(|m| words(m).iter().any(|w| w == "Ammunition")).count(),
            maps.iter().filter(|m| m.get("BASEQTY").and_then(|q| q.parse::<u32>().ok()).is_some_and(|q| q > 0)).count(),
        );
        assert_eq!(a, b, "settled ammunition fields agree with the source tokens");
        // + adventurers_armory's records: (89, 78, 243, 38) -> (91, 80, 245, 41).
        // + technology_guide's 3 Ammunition records: (91, 80, 245, 41) -> (91, 80, 248, 41).
        // + heroes_of_golarion's 2 firearms (projectile, each naming its cartridge family) and 6 Ammunition
        // records: (91, 80, 248, 41) -> (93, 82, 254, 41) (this test's failing-run output).
        // + the two APG corrosive burst eqmods (`CRRSVE_BRST_M`, `_R`, `TYPE:Weapon.Ammunition`), whose raw tokens the
        // equipment enricher wrote once (CODEX-105): (93, 82, 254, 41) -> (93, 82, 256, 41).
        // + STC-50 batch 2 (J2): (93, 82, 256, 41) -> (93, 82, 296, 41).
        // + batch 4 (J4): (93, 82, 296, 41) -> (95, 84, 300, 41) (this test's failing run).
        assert_eq!(a, (119, 107, 346, 72), "uses ammunition, names a family, is ammunition, states BASEQTY");
    }

    #[test]
    fn container_capacity_reads_backpack_unlimited() {
        for key in [
            "advanced_players_guide/backpack_masterwork.json",
            "ultimate_equipment/powder_horn.json",
        ] {
            let record = settled_record(key);
            assert!(record.is_container(), "{key} is a container");
            assert_eq!(record.capacity(), ContainerCapacity::Unlimited, "{key}: UNLIM|…");
        }
        assert_eq!(settled_record("core_rulebook/general/sled.json").capacity(), ContainerCapacity::Pounds(2000.0));
        assert_eq!(settled_record("core_rulebook/general/waterskin.json").capacity(), ContainerCapacity::Pounds(4.0));
    }

    /// SD-41 E1.12 (`decisions.md §32`): the operator's 60 lb Backpack reaches the settled record
    /// through the cited override list; Backpack (Masterwork) is not overridden.
    #[test]
    fn container_capacity_backpack_is_60_lb() {
        assert_eq!(settled_record("core_rulebook/general/backpack.json").capacity(), ContainerCapacity::Pounds(60.0));
        assert_eq!(
            settled_record("advanced_players_guide/backpack_masterwork.json").capacity(),
            ContainerCapacity::Unlimited,
            "Backpack (Masterwork) keeps UNLIM|Any"
        );
    }

    /// SD-41 E1.7 (`decisions.md §28, §30`): the settled `BASEQTY` is the pieces in one copy.
    #[test]
    fn base_quantity_reads_the_settled_bundle_size() {
        assert_eq!(settled_record("advanced_players_guide/arrows_flight_20.json").base_quantity(), 20, "Arrow, Flight (20)");
        assert_eq!(settled_record("core_rulebook/general/backpack.json").base_quantity(), 1, "no BASEQTY: one piece");
    }

    /// SD-41 E1.13 (`decisions.md §20`): the CRB bundles ingested as inherited copies keep the
    /// `BASEQTY` their own `.COPY=` line states, so 3 × `Arrows (20)` beside a longbow is 60 arrows.
    #[test]
    fn inherited_copy_bundles_settle_base_quantity() {
        use crate::rules_core::character_input::{load_character_input_fixture, ActiveState, EquipmentSelection};
        use crate::rules_core::corpus_loader::{load_equipment_corpus, BookCorpusRoot};
        use crate::rules_core::damage_total::ammunition_carried;
        for (file, pieces) in [
            ("arrows_20.json", 20),
            ("bolts_crossbow_10.json", 10),
            ("bolts_crossbow_repeating_5.json", 5),
            ("bullets_sling_10.json", 10),
            ("darts_blowgun_10.json", 10),
        ] {
            let record = settled_record(&format!("core_rulebook/arms_armor/{file}"));
            assert_eq!(record.base_quantity, Some(pieces), "{file}");
        }

        let corpus = load_equipment_corpus(&[BookCorpusRoot { book_id: "core_rulebook", dir: &repo().join("data/corpus/core_rulebook") }]);
        let mut input = load_character_input_fixture(
            "case_id=case:test\nsource_package_id=core_rulebook\nrace_id=race:human\nclass_level=class:fighter:3\n\
             ability=strength:19\nability=dexterity:13\nability=constitution:14\nability=intelligence:14\n\
             ability=wisdom:12\nability=charisma:8\n",
        )
            .character_input
            .expect("the fixture loads");
        let select = |item: &str, state: ActiveState| EquipmentSelection {
            item_id: item.to_owned(),
            equipped_or_active: state == ActiveState::EquippedActive,
            active_state: state,
            applied_modifiers: Vec::new(),
        };
        input.chosen.equipment_selections = vec![
            select("Longbow", ActiveState::EquippedActive),
            select("Arrows (20)", ActiveState::SelectedInactive),
            select("Arrows (20)", ActiveState::SelectedInactive),
            select("Arrows (20)", ActiveState::EquippedActive),
        ];
        assert_eq!(ammunition_carried(&input, &corpus, Some("Arrow"), &[]), 60, "longbow + 3 × Arrows (20)");
    }

    #[test]
    fn container_weapon_with_contains_is_not_a_container() {
        // Pistol states DAMAGE 1d8; Wrist Launcher states no DAMAGE but is Weapon-typed. Both name
        // their loaded ammunition in CONTAINS, which is not a carried bag (operator, §31 R2).
        for key in ["ultimate_equipment/pistol.json", "ultimate_intrigue/wrist_launcher.json"] {
            let record = settled_record(key);
            assert!(!record.is_container(), "{key} is a weapon, not a container");
            assert_eq!(record.capacity(), ContainerCapacity::Unstated, "{key}");
        }
    }
}
