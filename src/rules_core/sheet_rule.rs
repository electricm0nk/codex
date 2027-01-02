//! The sheet rule schema -- OUR rule record, schema v2 (SD-35 `technical-design.md` §1-§2,
//! `decisions.md` §1, §11, §15).
//!
//! Nothing in this module knows what a `.lst` file is, what a PCGen token looks like, what a
//! PCGen variable was called, or what `%1` meant. It is the data contract between the ingest-time
//! converter (`crate::pcgen_import::sheet_rule`, tool side, the only reader of PCGen) and the
//! live evaluator (this module's `evaluate`, AT-35-E2-002) that renders the line a player
//! writes on paper: one final number, dice in final form, or the rule's words.
//!
//! `data/sheet_rules/<book>/<kind>/<key>.json` holds a JSON array of [`SheetRule`] for one
//! corpus record (one rule for most records; a record that yields several sheet lines -- a
//! spell-like ability block, a double weapon, a save bonus to all three saves -- carries
//! siblings whose `id` is the record id plus a `#<suffix>`). `data/sheet_rules/_vars/<VarId>.json`
//! holds one [`VarTable`] per corpus variable. Every id inside is an opaque product id
//! (`<book>:<kind>:<slug>` for rules, `v` + 16 hex for variables); no source-format name
//! survives outside `provenance`.

use serde::{Deserialize, Serialize};

use crate::rules_core::game_system::GameSystem;

/// A rule id: `"<book>:<kind>:<slug>"`, the same id `docs/work-inventory.json` keys a unit by.
pub type RuleId = String;
/// An opaque converter-minted variable id: `"v"` + 16 hex of SHA-256 over the upper-cased
/// source name. The name -> id map is written tool-side only.
pub type VarId = String;
/// Mint a [`VarId`] for a source variable name: `"v"` + 16 hex of SHA-256 over the upper-cased
/// name (`technical-design.md` §1, `SYNTHESIS.md` A2). A pure hash -- it knows nothing about
/// what the name meant, which is why it can live on the schema side and be minted by either the
/// converter or a live reader that already holds a name (`record_vars`). The name -> id map is
/// written tool-side only.
pub fn var_id(name: &str) -> VarId {
    use sha2::{Digest, Sha256};
    let upper = name.trim().to_ascii_uppercase();
    let digest = Sha256::digest(upper.as_bytes());
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("v{hex}")
}

/// A class id: the slug of the class name (`"fighter"`, `"psychic_detective"`).
pub type ClassId = String;
/// A skill id: the slug of the skill name (`"perception"`, `"knowledge_arcana"`).
pub type SkillId = String;
/// A pool id: the slug of the record's category (`"special_ability"`, `"feat"`).
pub type PoolId = String;
/// A choice id: the id of the rule that offers the choice.
pub type ChoiceId = String;
/// An option id within a choice: the slug of the option's name.
pub type OptionId = String;
/// A game-rule tag: one dot-segment of the record's type facet (`"Racial Spell-Like Ability"`).
pub type Tag = String;
/// A race id: `<book>:race:<slug>` or the race's slug when the record is not in the corpus.
pub type RaceId = String;

/// Our rule record. No source token, formula string, or variable name in it.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SheetRule {
    pub id: RuleId,
    /// Display name; codex-neutral when the name is product identity.
    pub label: String,
    /// The line's principal value.
    pub value: SheetValue,
    /// Second/third numbers on one line: uses + caster level + save DC.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<(ValueRole, SheetValue)>,
    /// The rule's words with typed slots, filled at evaluate time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prose: Vec<ProseSegment>,
    /// May THIS character hold it.
    pub applies: Applies,
    /// What sheet total this value feeds, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<BonusTarget>,
    /// Stacking type for the cross-rule fold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bonus_type: Option<BonusType>,
    /// Printed on the sheet (`false`: held silently -- a selector or helper record).
    pub print: bool,
    pub pool: PoolId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    pub subject: Subject,
    pub repeatable: bool,
    /// Who hands it out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub granted_by: Vec<Grant>,
    /// Choice-bearing records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<Choice>,
    /// What holding it does to the fact set.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grants: Vec<Effect>,
    /// On a CLASS principal only (defect D4):
    /// the converter attests the class's grant closure complete -- every rule the class line
    /// reaches through `Granter::Class` / `Granter::Rule` edges (a class-selection class's base
    /// class line included) converted with ZERO closure defects (unresolved reference, ambiguous
    /// target, grant-by-type, undefined variable, unrecognized proficiency tag, or a grant edge
    /// onto an unconverted target). Absent (false) is "not attested", never "incomplete proven":
    /// a reader may answer a known EMPTY set only when this is true.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub closure_complete: bool,
    /// On a record principal only (defect D7): the converter attests that EVERY
    /// character holds this record unconditionally -- a global ability the oracle grants from an
    /// object every character holds (PCGen gives every character every `STAT:` and `SAVE:` row,
    /// `PlayerCharacter.java:572-573`; the Pathfinder Strength row carries
    /// `ABILITY:Internal|AUTOMATIC|Default`, `cr__stats.lst:4`). What it changes is the BASE
    /// STATE every evaluation starts from, and nothing else: the record's variable declarations,
    /// and its contributions whose own gate is `Always`, count as held for every character
    /// ([`SheetRulePackage::is_always_held`], read by the variable fold). The record itself is
    /// not seeded into the held set -- it prints no line and folds no bonus of its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub always_held: bool,
    pub provenance: Provenance,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ValueRole {
    Uses { period: String },
    CasterLevel,
    SaveDc,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SheetValue {
    /// Exact evaluation; ONE truncation toward zero at this boundary.
    Number(Expr),
    /// `"1d8"` + `Const(2)` -> `"1d8+2"`; `size_steps` = held die-size steps.
    Dice { dice: String, modifier: Option<Expr>, size_steps: Option<Expr> },
    /// The list form indexed by `Size` ordinal, Fine..Colossal.
    DiceBySize([String; 9]),
    /// Nothing to compute; the prose IS the value.
    Text,
}

/// Words with typed holes. Text pieces are plain English; no marker, no token.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProseSegment {
    pub family: ProseFamily,
    pub pieces: Vec<ProsePiece>,
    /// A segment's own gate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applies: Option<Applies>,
    /// Print only the LAST segment of this family whose gate passes.
    #[serde(default)]
    pub pick_last: bool,
    /// Omit the line when every slot evaluates to 0.
    #[serde(default)]
    pub suppress_when_all_zero: bool,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProseFamily {
    Desc,
    Benefit,
    Special,
    Aspect(String),
    WhenActive,
    StatBlock(String),
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProsePiece {
    Text(String),
    /// `"DC "` + `Slot(...)` -> `"DC 15"`; truncated toward zero once per slot.
    Slot(Expr),
    /// The chosen option's name(s); unmade -> the choice lane's unmade words.
    ChoiceName(ChoiceId),
    /// `"1d6+"` with a modifier stays dice.
    Dice { dice: String, modifier: Option<Expr> },
    /// Dice whose NUMBER is a formula the source wrote into the words
    /// (`(min(10,CASTERLEVEL))d6`, the Fireball damage): `count` dice of `sides` sides. The sheet
    /// prints `5d6` for a caster level 5 character; with no character the catalog prints the
    /// rule's words ("1d6 per caster level (maximum 10d6)").
    DiceCount { count: Expr, sides: u32 },
}

/// Our expression form. Closed vocabulary; every variant names a fact the live character has.
/// Evaluation is exact (rational); nothing here truncates -- the `SheetValue` boundary does, once.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Const(i32),
    /// Total character level.
    Level,
    ClassLevel(ClassId),
    /// `ClassLevel(X)` + held bonus caster levels to X; `Holder` = the class the rule is held through.
    CasterLevel(ClassRef),
    SpellLevel,
    AbilityMod(Ability),
    AbilityScore(Ability),
    /// Race-table size ordinal + held size-step contributions.
    Size,
    /// Race-table size ordinal before templates/evolutions.
    BaseSize,
    /// The size modifier to AC/attack for the current `Size`.
    SizeMod,
    /// Racial / monster-class hit dice; 0 for every PC race.
    HitDice,
    BaseAttack,
    BaseSave(Save),
    SkillRanks(SkillId),
    SkillTotal(SkillId),
    HeldCount { pool: PoolId, filter: HeldFilter },
    ChallengeRating,
    Speed(MoveMode),
    HighestSpellLevel(SpellKind),
    /// Companion records: the master's level.
    MasterLevel,
    MasterVar(VarId),
    /// A corpus variable: folded over the HELD contributions in `_vars/<VarId>.json`.
    Var(VarId),
    Sum(Vec<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    /// Exact division.
    Div(Box<Expr>, Box<Expr>),
    Min(Box<Expr>, Box<Expr>),
    Max(Box<Expr>, Box<Expr>),
    Floor(Box<Expr>),
    Ceil(Box<Expr>),
    /// A term the player settles at pick time; unresolved -> the rule prints as words.
    Choice(ChoiceId),
    /// The modifier of the character's key ability score (Starfinder 1e: the class names it;
    /// [`CharacterFacts::key_ability`]). No key ability recorded -> the rule prints as words.
    KeyAbilityMod,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClassRef {
    Class(ClassId),
    Holder,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ability {
    Str,
    Dex,
    Con,
    Int,
    Wis,
    Cha,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Save {
    Fortitude,
    Reflex,
    Will,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HeldFilter {
    Any,
    Tag(Tag),
    Rule(RuleId),
}

/// A movement mode, as a game-rule word (`"Walk"`, `"Fly"`, `"Swim"`).
pub type MoveMode = String;

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpellKind {
    Any,
    Arcane,
    Divine,
    Psychic,
    /// Starfinder 1e spells: no arcane/divine/psychic split, spell levels 0 to 6.
    Starfinder,
}

impl SpellKind {
    /// The highest spell level of this kind: 9 for the Pathfinder kinds, 6 for Starfinder.
    pub fn max_spell_level(&self) -> u8 {
        match self {
            SpellKind::Any | SpellKind::Arcane | SpellKind::Divine | SpellKind::Psychic => 9,
            SpellKind::Starfinder => 6,
        }
    }
}

/// `data/sheet_rules/_vars/<VarId>.json` -- every contribution to one variable, corpus-wide.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VarTable {
    pub var: VarId,
    /// The words this variable is printed under when a sheet line has to name it.
    ///
    /// [`VarId`] is a content hash, so before this field existed the only way to name a
    /// variable was the source name, and the live side is forbidden to read one
    /// (`decisions.md §11`). The converter writes the label at ingest, spaced out of the
    /// source name mechanically and never interpreted; an empty label means the converter had
    /// no name for the id and the renderer falls back to generic words.
    #[serde(default)]
    pub label: String,
    /// Rules whose closure declares the name; no held declarer -> the value is 0.
    pub declared_by: Vec<RuleId>,
    pub contributions: Vec<VarContribution>,
    pub provenance: VarProvenance,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VarContribution {
    pub rule_id: RuleId,
    pub expr: Expr,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bonus_type: Option<BonusType>,
    pub when: Applies,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VarProvenance {
    /// Source rows (`path:line`) that declare or contribute to this name but belong to no
    /// corpus record -- an ingest remainder, neither refused nor zero.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outside_corpus_rows: Vec<String>,
}

/// A stacking type. `name` is a game-rule word (`"Racial"`, `"Base"`), never a token.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BonusType {
    pub name: String,
    pub mode: StackMode,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StackMode {
    Plain,
    Stack,
    Replace,
}

/// Game-rule constant (Pathfinder): typed bonuses of these types stack; every other
/// same-type pair takes the max. The game mode's `BONUSSTACKS` row
/// (`system/gameModes/Pathfinder/miscinfo.lst:17` at the pinned oracle).
pub const STACKING_TYPES: [&str; 6] =
    ["Defense", "Dodge", "Circumstance", "Racial", "NotRanged", "NotFlatFooted"];

/// Game-rule constant (Starfinder 1e): the Starfinder game mode's `BONUSSTACKS` row
/// (`system/gameModes/Starfinder/miscinfo.lst:17` at the pinned oracle). It names the same six
/// types as Pathfinder's today; it is a separate list so either system's can change alone.
pub const STARFINDER_STACKING_TYPES: [&str; 6] =
    ["Defense", "Dodge", "Circumstance", "Racial", "NotRanged", "NotFlatFooted"];

/// The bonus types that stack with themselves in `system` (the `Var` contribution fold).
pub fn stacking_types(system: GameSystem) -> &'static [&'static str] {
    match system {
        GameSystem::Pathfinder1e => &STACKING_TYPES,
        GameSystem::Starfinder1e => &STARFINDER_STACKING_TYPES,
        // Cyberpunk RED has no sheet-rule package, so no `Var` fold reads its bonus types.
        GameSystem::CyberpunkRed => &[],
    }
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BonusTarget {
    Ability(Ability),
    Skill(SkillId),
    /// A skill in a named situation; the situation prints on the line.
    SkillSituation { skill: SkillId, situation: String },
    Save(Save),
    /// The class save progression itself.
    BaseSave(Save),
    Ac,
    Attack,
    /// The class attack progression itself.
    BaseAttack,
    Damage(WeaponRef),
    Hp,
    /// Starfinder 1e Energy Armor Class.
    Eac,
    /// Starfinder 1e Kinetic Armor Class.
    Kac,
    /// Starfinder 1e Stamina Points.
    Stamina,
    /// Starfinder 1e Resolve Points.
    Resolve,
    Initiative,
    Cmb,
    Cmd,
    Speed(MoveMode),
    Vision(Tag),
    Dr,
    SpellDc(Scope),
    CasterLevel(Scope),
    /// Levels of spellcasting in a class (a monster that casts as a 9th-level sorcerer).
    SpellcastingLevels(ClassId),
    SpellCell { class: ClassId, level: u8 },
    SpellsKnown { class: ClassId, level: u8 },
    Pool(PoolId),
    /// Die-size steps on a weapon's damage.
    DamageSize(WeaponRef),
    WeaponAttack(WeaponRef),
    /// Every skill carrying the tag.
    SkillGroup(Tag),
    /// The thing the player chose on this rule (an ability score, a skill, a spell).
    Chosen(ChoiceId),
    /// Ranks in the skill the player chose on this rule (PCGen `BONUS:SKILLRANK|%LIST`), not a bonus on its total.
    ChosenSkillRanks(ChoiceId),
    Other(String),
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WeaponRef {
    Any,
    Melee,
    Ranged,
    Named(String),
    Group(Tag),
    Chosen(ChoiceId),
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Scope {
    All,
    Class(ClassId),
    School(String),
    Subschool(String),
    Descriptor(String),
    Spell(String),
    Chosen(ChoiceId),
}

/// The gate. Two-valued (Include / Exclude) plus `Situational`, which includes and prints
/// its condition on the line.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Applies {
    Always,
    Never,
    All(Vec<Applies>),
    AtLeast { n: u8, of: Vec<Applies> },
    Not(Box<Applies>),
    Compare { lhs: Expr, op: Cmp, rhs: Expr },
    Holds { what: Holdable, count: u8 },
    Chosen { choice: ChoiceId, option: Option<OptionId> },
    /// `subject = Item`: the item carries at least `n` of the tags.
    ItemHas { tags: Vec<Tag>, n: u8 },
    /// Include; the condition prints on the line.
    Situational { text: String },
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cmp {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Holdable {
    Rule(RuleId),
    RuleTag { pool: PoolId, tag: Tag },
    /// A rule named by the source that resolves to no corpus record (listed in `_defects/`);
    /// evaluates Exclude.
    MissingRule { pool: PoolId, name: String },
    Template(RuleId),
    Spell(RuleId),
    Race(RaceId),
    RaceType(Tag),
    RaceSubtype(Tag),
    Alignment(Vec<String>),
    AlignmentMatchesDeity,
    Deity(DeityRef),
    DeityInPantheon(String),
    DeityGrantsDomain(RuleId),
    DeityAlignment(Vec<String>),
    ClassSkill(SkillId),
    Proficiency(ProfRef),
    Language(String),
    Movement { mode: MoveMode, min: u16 },
    Vision(Tag),
    ClassTag(Tag),
    Gender(Tag),
    AgeCategory(Tag),
    /// A named fact declared by a `FactDeclare` effect on some held rule.
    Fact { name: String, value: String },
    /// The option a choice is offered is one the character already holds other than through that
    /// choice (PCGen's `PC` criterion, `CHOOSE:ABILITY|Ability Focus|PC,...`; `!PC` is its `Not`):
    /// read only by [`offer_option_includes`]; false everywhere else.
    Offered,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DeityRef {
    Any,
    Named(RuleId),
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProfRef {
    Weapon(String),
    WeaponGroup(Tag),
    WeaponTag(Tag),
    ArmorGroup(Tag),
    ShieldGroup(Tag),
    DeityFavoredWeapon,
    /// The weapon the player chose on this rule.
    Chosen(ChoiceId),
    /// A conjunctive weapon selector (PCGen's `TYPE=Martial.Ranged`) whose every tag the live
    /// `WeaponTableEntry` can answer directly -- a tier (`proficiency`) AND/OR a reach
    /// (`is_melee`/`is_ranged`). The earlier converter joined a conjunction into one lossy word (`"Light.Martial"`); this is the list
    /// instead. A conjunct carrying a tag the table cannot answer (e.g. `Light`, `Thrown`) is
    /// never put here -- it becomes a [`ProfRef::WeaponSet`] instead, expanded at ingest.
    WeaponAllOf(Vec<Tag>),
    /// A named membership selector the live weapon table cannot answer generically: a weapon
    /// culture/group tag such as `Samurai` (`uc_profs_weapon.lst:100`'s `Katana.MOD
    /// TYPE:Samurai.HeavyBlade` -- membership exists only as an ADDED tag on the weapons that
    /// carry it, never its own record), or a conjunction containing an unanswerable tag
    /// (`Light.Martial`). `members` is the literal weapon name list, resolved AT INGEST from the
    /// oracle's own weapon-proficiency rows (its base row plus every `.MOD` row naming it) --
    /// never hand-typed (review finding 15). `label` is the selector's own tag
    /// text, kept for display; matching at read time is against `members`, never `label`.
    WeaponSet { label: Tag, members: Vec<String> },
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    pub by: Granter,
    pub when: Applies,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Granter {
    Rule(RuleId),
    Class { id: ClassId, at_level: u8 },
    /// A class spell list holds the rule at this spell level.
    ClassSpellList { id: ClassId, spell_level: u8 },
    Race(RaceId),
    Deity(RuleId),
    Choice(ChoiceId),
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub id: ChoiceId,
    pub count: Expr,
    pub from: OptionSet,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OptionSet {
    Rules { pool: PoolId, tags: Vec<Tag>, requires: Applies },
    Skills(Vec<SkillId>),
    Weapons(Vec<String>),
    Spells { class: ClassId, levels: (u8, u8) },
    Languages(Vec<String>),
    Templates(Vec<RuleId>),
    Classes(Vec<ClassId>),
    Races(Vec<RaceId>),
    Schools,
    Deities,
    Domains,
    Equipment,
    FreeText,
    Number { min: Expr, max: Expr },
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    FactGrant(Fact),
    FactRevoke(Fact),
    CountsAs(CountsAs),
    Waives(RuleId),
    Revokes(RuleId),
    FactDeclare { name: String, value: String },
    /// A fact grant that is conditional on `when` -- the PRE-gate a PCGen `AUTO:WEAPONPROF`
    /// (etc.) row carries on the individual fact, distinct from `Grant.when` (which gates
    /// whether the character may hold the whole RULE, not one fact inside it; review finding 1). Added as a new variant, never a field on `FactGrant`, so every
    /// existing converted `{"FactGrant": ...}` row (ungated: the common case) still
    /// deserializes byte-for-byte unchanged -- the future population diff this enables stays
    /// small (`ungated_fact_grants_deserialize_unchanged`). `resolve_gated_fact_grant` is the
    /// paper-sheet-doctrine reader: the fact counts only when `when` is decidable and true from
    /// the character's own facts; otherwise its condition prints and the fact is withheld,
    /// never approximated as granted.
    GatedFactGrant { fact: Fact, when: Applies },
    /// On a CLASS principal only: this class is a selection taken on the named base class, so
    /// every level in it IS a level in the base class (defect D3). PCGen declares no
    /// `CLASS:` object for such a class -- Pathfinder Unchained's four are `CATEGORY:CLASS`
    /// abilities in the base class's `<Base> Class Selection` pool (`pu_abilities_class.lst`) --
    /// so the character's class line is the base class's, with the selection held on it. The
    /// held-set fixpoint and `Expr::ClassLevel` read it through
    /// [`SheetRulePackage::base_class_of`]; the character's total level is unchanged.
    TakenOnClass(ClassId),
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Fact {
    ClassSkill(SkillId),
    ClassSkillGroup(Tag),
    /// The skill the player chose on this rule becomes a class skill.
    ClassSkillChosen(ChoiceId),
    CrossClassSkill(SkillId),
    Language(String),
    Proficiency(ProfRef),
    Equipment(String),
    /// A companion of this role is available.
    CompanionSlots { role: String, count: Expr },
    /// The fact the player chose on this rule (a language, a proficiency) is granted.
    Chosen(ChoiceId),
    /// The character has this natural attack. A PCGen `CATEGORY:Internal` helper
    /// row (`Bite`, `ce_abilities_race.lst:249`) whose whole object -- its own row, its `.MOD`
    /// rows, the size helpers it grants and their templates -- carries nothing but one natural
    /// attack's bookkeeping (`DEFINE`, `BONUS:VAR`, `BONUS:WEAPONPROF=<the attack>`, `PRE*`,
    /// `TEMPLATE`, `NATURALATTACKS`) converts as this fact on the rule that grants the helper,
    /// named by the attack its `NATURALATTACKS` entries name. A fact, never a proficiency: a
    /// natural attack grants no weapon proficiency. The printed rule's own text states the
    /// attack's damage; nothing is computed from this fact.
    NaturalAttack(String),
}

/// `Effect::FactDeclare` name on a deity's record: one weapon it favors.
pub const DEITY_FAVORED_WEAPON_FACT: &str = "DeityFavoredWeapon";

/// `Effect::FactDeclare` name on a deity's record: its alignment's two-letter code (`NG`).
pub const DEITY_ALIGNMENT_FACT: &str = "DeityAlignment";

/// `Effect::FactDeclare` name on a rule that grants a feat with a target (`ABILITY:FEAT|AUTOMATIC|
/// Improved Critical(Longbow)`): `<granted rule id>|<target as the source writes it>`. The grant
/// edge itself names only the feat; this is where the target lives (the row-id
/// contract `feat.granted.<f>.<t>`).
pub const GRANTED_RULE_OPTION_FACT: &str = "GrantedRuleOption";

/// `Effect::FactDeclare` name on a class: the ability its spells read (`SPELLSTAT:WIS` -> `Wis`,
/// the `Ability` name).
pub const SPELL_STAT_FACT: &str = "SpellStat";

/// `Effect::FactDeclare` name on a class that knows every spell of its class list (a cleric, a
/// druid: `KNOWNSPELLS:LEVEL=1|...`). Always `"true"`; a class without the fact does not.
pub const KNOWS_WHOLE_LIST_FACT: &str = "KnowsWholeList";

/// `Effect::FactDeclare` name on a rule: a weapon that is Martial for whoever holds the rule.
pub const WEAPON_TREATED_AS_MARTIAL_FACT: &str = "WeaponTreatedAsMartial";

/// `Effect::FactDeclare` name on a creature's record: its racial hit dice, as
/// `<class rule id>:<n>` -- `n` levels of that Monster-typed class, held as class levels.
pub const RACIAL_HIT_DICE_FACT: &str = "RacialHitDice";

/// `Effect::FactDeclare` name on a creature's record: how many legs it stands on (`LEGS:4`), the
/// number a four-legged creature's carrying capacity reads.
pub const LEGS_FACT: &str = "Legs";

/// `Effect::FactDeclare` name on a Monster-typed class record: a creature kit that adds levels of
/// the class to a creature's racial hit dice (a dragon's age kit), as `<kit name>:<n>`.
pub const CREATURE_KIT_LEVELS_FACT: &str = "CreatureKitLevels";
/// A worn item that multiplies a casting class's base spells per day of one level (Ring of Wizardry):
/// value `<casting type or class>|<spell level>|<multiplier>`, e.g. `Arcane|1|2`.
pub const SPELL_CAST_MULTIPLIER_FACT: &str = "SpellCastMultiplier";
/// The `Other` target of a template's `SIZE:` line: the size category the template sets, as an
/// ordinal (Fine 0 .. Colossal 8), not a step added to it.
pub const SIZE_CATEGORY_TARGET: &str = "size category";

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CountsAs {
    Rule(RuleId),
    Class(ClassId),
    Race(RaceId),
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Subject {
    Character,
    Item,
}

/// Where the rule came from. The only place a source path or row citation may appear.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Provenance {
    pub book: String,
    pub kind: String,
    /// `path:line` of every closure row read, in application order.
    pub closure_rows: Vec<String>,
    pub oracle_pin: String,
    pub converter_version: String,
    /// Product-identity handling on this rule: field families omitted and why.
    #[serde(default, skip_serializing_if = "PiStamp::is_empty")]
    pub pi: PiStamp,
    /// `"pfs"` when the record's own base row sits in an organized-play overlay file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay: Option<String>,
    /// Variable names this record's formulas read that no row of the pinned oracle
    /// tree declares and that are not oracle built-in terms. The oracle evaluates each as 0, so
    /// the converter wrote `Const(0)` for it; the names are kept here so the reading is visible.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub undeclared_in_pinned_tree: Vec<String>,
    /// On a class record whose slug another book's class record also states, the
    /// converter's supersession reading (`decisions.md` §12) -- the one place publication order
    /// and the one-object proof exist (`codex-ingest` `sheet_rule::reprint`); the runtime package
    /// carries neither otherwise. Absent on every other record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printing: Option<Printing>,
}

/// One printing of an object several books state, as the converter reads it.
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Printing {
    /// This record's book's `.pcc` `SOURCEDATE:` (`YYYY-MM`); `None` when the book states none (or
    /// two), so its printings are never ordered by it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_date: Option<String>,
    /// Every record of this kind and slug across books, this one included, sorted.
    pub printings: Vec<RuleId>,
    /// The reprint resolver's verdict: the newest printing when it proved the printings one
    /// object (`reprint::newest_printing`); `None` when it did not (a variant, or rows it cannot
    /// prove identical).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest: Option<RuleId>,
}

#[cfg_attr(test, derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PiStamp {
    /// Fields omitted because the corpus record declares them product identity.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub declared: Vec<String>,
    /// Fields omitted because a blacklist term appeared in the text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub term_hits: Vec<String>,
}

impl PiStamp {
    pub fn is_empty(&self) -> bool {
        self.declared.is_empty() && self.term_hits.is_empty()
    }
}

/// The refusal report, `data/sheet_rules/_refused.json`: records the converter would not write
/// a rule for, counted per token type (never per unit).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RefusedReport {
    pub records: usize,
    pub converted: usize,
    pub refused: usize,
    /// token type -> number of refused records carrying it.
    pub by_token_type: std::collections::BTreeMap<String, usize>,
    pub entries: Vec<RefusedRecord>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefusedRecord {
    pub id: RuleId,
    pub book: String,
    pub kind: String,
    /// Every token type that refused this record, sorted.
    pub token_types: Vec<String>,
}

// `mul` / `neg` / `div` are folding constructors, not operator overloads: `Expr` is data the
// converter writes and the evaluator reads, never arithmetic performed on `Expr` itself.
#[allow(clippy::should_implement_trait)]
impl Expr {
    /// `Sum` with flattening only: `Sum([a, Sum([b, c]), Const(0)])` -> `Sum([a, b, c])`; term
    /// order is kept and constants are NOT folded, so a converted shape reads exactly as the
    /// mapping table states it (`Sum([Const(10), Const(1), AbilityMod(Cha)])`). A one-term sum is
    /// the term itself; an empty sum is `Const(0)`.
    pub fn sum(terms: Vec<Expr>) -> Expr {
        let mut out: Vec<Expr> = Vec::new();
        for t in terms {
            match t {
                Expr::Sum(inner) => match Expr::sum(inner) {
                    Expr::Sum(v) => out.extend(v),
                    Expr::Const(0) => {}
                    other => out.push(other),
                },
                Expr::Const(0) => {}
                other => out.push(other),
            }
        }
        match out.len() {
            0 => Expr::Const(0),
            1 => out.pop().unwrap(),
            _ => Expr::Sum(out),
        }
    }

    /// `a * b` with constant folding.
    pub fn mul(a: Expr, b: Expr) -> Expr {
        match (&a, &b) {
            (Expr::Const(x), Expr::Const(y)) => Expr::Const((*x as i64 * *y as i64).clamp(i32::MIN as i64, i32::MAX as i64) as i32),
            (Expr::Const(1), _) => b,
            (_, Expr::Const(1)) => a,
            _ => Expr::Mul(Box::new(a), Box::new(b)),
        }
    }

    pub fn neg(a: Expr) -> Expr {
        match a {
            Expr::Const(c) => Expr::Const(c.saturating_neg()),
            other => Expr::Mul(Box::new(Expr::Const(-1)), Box::new(other)),
        }
    }

    pub fn div(a: Expr, b: Expr) -> Expr {
        Expr::Div(Box::new(a), Box::new(b))
    }

    pub fn min(a: Expr, b: Expr) -> Expr {
        Expr::Min(Box::new(a), Box::new(b))
    }

    pub fn max(a: Expr, b: Expr) -> Expr {
        Expr::Max(Box::new(a), Box::new(b))
    }

    /// Every `Var` id referenced anywhere inside this expression.
    pub fn var_ids(&self, out: &mut Vec<VarId>) {
        match self {
            Expr::Var(v) | Expr::MasterVar(v) => out.push(v.clone()),
            Expr::Sum(v) => v.iter().for_each(|e| e.var_ids(out)),
            Expr::Mul(a, b) | Expr::Div(a, b) | Expr::Min(a, b) | Expr::Max(a, b) => {
                a.var_ids(out);
                b.var_ids(out);
            }
            Expr::Floor(a) | Expr::Ceil(a) => a.var_ids(out),
            _ => {}
        }
    }
}

impl Applies {
    /// `All` with flattening: `Always` terms drop, a `Never` term wins, one term is itself,
    /// and a term already in the conjunction is not added twice.
    ///
    /// **Why the dedupe** (SD-35 `AT-35-E6-001`): the converter conjoins a record's own gate
    /// onto each line it emits (`sheet_rule/convert.rs`, the `Applies::all(vec![
    /// record_applies, line.applies])` call), and for a record whose only line-level gate IS
    /// the record gate that produced a conjunction stating every requirement exactly twice --
    /// **963 of the corpus's 1,830 gated feat records** were doubled that way
    /// (`python3 - <<'EOF'` over `data/sheet_rules/*/feat/*.json`, counting `All` gates whose
    /// term list equals itself repeated). It never changed a verdict -- `A and A` is `A` --
    /// but every consumer that REPORTS the gate printed each requirement twice, and
    /// `feat_prereqs` counts terms, so a record with three prerequisites reported six. A
    /// requirement stated twice is one requirement.
    pub fn all(terms: Vec<Applies>) -> Applies {
        let mut out: Vec<Applies> = Vec::new();
        let push = |out: &mut Vec<Applies>, t: Applies| {
            if !out.contains(&t) {
                out.push(t);
            }
        };
        for t in terms {
            match t {
                Applies::Always => {}
                Applies::Never => return Applies::Never,
                Applies::All(inner) => inner.into_iter().for_each(|i| push(&mut out, i)),
                other => push(&mut out, other),
            }
        }
        match out.len() {
            0 => Applies::Always,
            1 => out.pop().unwrap(),
            _ => Applies::All(out),
        }
    }

    pub fn var_ids(&self, out: &mut Vec<VarId>) {
        match self {
            Applies::All(v) => v.iter().for_each(|a| a.var_ids(out)),
            Applies::AtLeast { of, .. } => of.iter().for_each(|a| a.var_ids(out)),
            Applies::Not(a) => a.var_ids(out),
            Applies::Compare { lhs, rhs, .. } => {
                lhs.var_ids(out);
                rhs.var_ids(out);
            }
            _ => {}
        }
    }
}

impl SheetValue {
    pub fn var_ids(&self, out: &mut Vec<VarId>) {
        match self {
            SheetValue::Number(e) => e.var_ids(out),
            SheetValue::Dice { modifier, size_steps, .. } => {
                if let Some(m) = modifier {
                    m.var_ids(out);
                }
                if let Some(s) = size_steps {
                    s.var_ids(out);
                }
            }
            _ => {}
        }
    }
}

impl SheetRule {
    /// Every `Var` id this rule references anywhere (value, also, prose slots, gates, grants).
    pub fn var_ids(&self) -> Vec<VarId> {
        let mut out = Vec::new();
        self.value.var_ids(&mut out);
        for (_, v) in &self.also {
            v.var_ids(&mut out);
        }
        for seg in &self.prose {
            for p in &seg.pieces {
                match p {
                    ProsePiece::Slot(e) => e.var_ids(&mut out),
                    ProsePiece::Dice { modifier: Some(m), .. } => m.var_ids(&mut out),
                    ProsePiece::DiceCount { count, .. } => count.var_ids(&mut out),
                    _ => {}
                }
            }
            if let Some(a) = &seg.applies {
                a.var_ids(&mut out);
            }
        }
        self.applies.var_ids(&mut out);
        for g in &self.granted_by {
            g.when.var_ids(&mut out);
        }
        if let Some(c) = &self.offers {
            c.count.var_ids(&mut out);
            if let OptionSet::Rules { requires, .. } = &c.from {
                requires.var_ids(&mut out);
            }
            if let OptionSet::Number { min, max } = &c.from {
                min.var_ids(&mut out);
                max.var_ids(&mut out);
            }
        }
        for g in &self.grants {
            if let Effect::GatedFactGrant { when, .. } = g {
                when.var_ids(&mut out);
            }
        }
        out.sort();
        out.dedup();
        out
    }
}

// ===========================================================================
// The live evaluator (AT-35-E2-002, `technical-design.md` §2)
//
// Given a rule, the character's held set, the `_vars/` tables and the computed
// character, produce the line the player writes. A match over the enum; no
// parser, no string evaluation. Arithmetic is exact (rational) and truncates
// toward zero exactly once, at the `SheetValue` boundary.
// ===========================================================================

// The character-record readers here read a Pathfinder record (a Starfinder save's ids are made current
// at load, `sheet_rule_package::renamed_ids_to_current`).
fn current_rule_id(id: &str) -> String {
    crate::rules_core::sheet_rule_package::current_rule_id(GameSystem::Pathfinder1e, id)
}

fn current_slug(kind: &str, slug: &str) -> String {
    crate::rules_core::sheet_rule_package::current_slug(GameSystem::Pathfinder1e, kind, slug)
}
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Add, Div, Mul};
use std::sync::OnceLock;

/// An exact rational: `num / den`, `den > 0`, reduced. Division by zero yields 0
/// (`technical-design.md` §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rat {
    pub num: i64,
    pub den: i64,
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

impl Rat {
    pub const ZERO: Rat = Rat { num: 0, den: 1 };

    pub fn int(n: i64) -> Rat {
        Rat { num: n, den: 1 }
    }

    fn normalized(num: i64, den: i64) -> Rat {
        if den == 0 {
            return Rat::ZERO;
        }
        let g = gcd(num, den);
        let (num, den) = (num / g, den / g);
        if den < 0 { Rat { num: -num, den: -den } } else { Rat { num, den } }
    }

    pub fn floor(self) -> Rat {
        Rat::int(self.num.div_euclid(self.den))
    }

    pub fn ceil(self) -> Rat {
        Rat::int(-((-self.num).div_euclid(self.den)))
    }

    /// Truncation toward zero -- the ONE truncation, applied at the sheet boundary.
    pub fn trunc(self) -> i64 {
        self.num / self.den
    }

    pub fn is_zero(self) -> bool {
        self.num == 0
    }
}

impl Add for Rat {
    type Output = Rat;
    fn add(self, o: Rat) -> Rat {
        Rat::normalized(
            self.num.saturating_mul(o.den).saturating_add(o.num.saturating_mul(self.den)),
            self.den.saturating_mul(o.den),
        )
    }
}

impl Mul for Rat {
    type Output = Rat;
    fn mul(self, o: Rat) -> Rat {
        Rat::normalized(self.num.saturating_mul(o.num), self.den.saturating_mul(o.den))
    }
}

/// Exact division; a zero divisor yields 0 (`technical-design.md` §2).
impl Div for Rat {
    type Output = Rat;
    fn div(self, o: Rat) -> Rat {
        if o.num == 0 {
            return Rat::ZERO;
        }
        Rat::normalized(self.num.saturating_mul(o.den), self.den.saturating_mul(o.num))
    }
}

impl PartialOrd for Rat {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Rat {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.num as i128 * other.den as i128).cmp(&(other.num as i128 * self.den as i128))
    }
}

/// The three forms a sheet line takes (`decisions.md` §1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SheetLineValue {
    /// One final number.
    Resolved(i32),
    /// Dice in final form: `"1d8+2"`.
    Dice(String),
    /// The rule's words; nothing to compute, or a term the character does not settle yet.
    Words,
}

/// The line the player writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetLine {
    pub id: RuleId,
    /// The record kind (`"feat"`, `"class_feature"`, ...) -- the middle segment of `id`; the
    /// sheet section groups by it.
    pub kind: String,
    pub label: String,
    pub value: SheetLineValue,
    /// `value` as the player writes it: `"+2"` for a bonus, `"15"` for a plain number,
    /// `"1d8+2"` for dice, `""` for words.
    pub printed: String,
    /// Second/third numbers on the line, each already printed: `"6/day"`, `"CL 5"`, `"DC 15"`.
    pub also: Vec<(String, SheetLineValue)>,
    /// Slots filled, segments joined; nothing unsubstituted.
    pub prose: String,
    /// `Situational` text: "when jumping", "while raging".
    pub condition: Option<String>,
}

/// The whole `data/sheet_rules/` package as the live side reads it: every rule by id, every
/// variable table by id, and the indexes the held-set fixpoint needs. Built by
/// `corpus_loader::load_sheet_rules`.
#[derive(Debug)]
pub struct SheetRulePackage {
    pub rules: BTreeMap<RuleId, SheetRule>,
    pub vars: BTreeMap<VarId, VarTable>,
    /// `kind -> slug -> rule ids` (the same slug may exist in several books).
    by_kind_slug: BTreeMap<String, BTreeMap<String, Vec<RuleId>>>,
    /// `granter rule id -> rules it grants` (`Granter::Rule`).
    grants_from_rule: BTreeMap<RuleId, Vec<RuleId>>,
    /// Rules with a fact-based granter (`Class`, `Race`, `Deity`, `Choice`), by the fact that grants them.
    fact_granted: FactGranted,
    /// `"<lst path>:<line>"` (one [`Provenance::closure_rows`] entry) -> the rules that read
    /// that row. The join a live caller holding a `data/corpus/**/*.json` record needs to find
    /// that record's converted rules: a corpus record states its own `source.path` /
    /// `source.line`, and every rule the converter wrote from that row lists the same
    /// `path:line` in its provenance.
    ///
    /// It exists because the two other joins do not close. `find(kind, slug)` misses any
    /// record whose corpus file name is not the converter's `slug(name)` -- measured over
    /// `kind: trait`, 131 of 487 corpus records (the `codex_named_unit_*` rows, which carry a
    /// synthetic key). This index resolved **487 of 487** of the same population.
    by_closure_row: BTreeMap<String, Vec<RuleId>>,
    /// `class slug -> base class slug`, from every class principal carrying
    /// [`Effect::TakenOnClass`].
    taken_on_class: BTreeMap<ClassId, ClassId>,
    /// Record ids (`book:kind:slug`, no `#suffix`) whose principal carries
    /// [`SheetRule::always_held`].
    always_held: BTreeSet<RuleId>,
    /// The game system this package's rules belong to; it picks the stacking types the
    /// `Var` fold uses ([`stacking_types`]).
    system: GameSystem,
    /// A record whose name is product identity ships under a neutral slug: its old `kind:slug`,
    /// by [`renamed_id_key`] -> the slug it carries now (`_id_aliases.json`). An old id or slug a
    /// saved character holds reads the record through it.
    renamed: BTreeMap<u64, String>,
    /// Every `class_feature` slug with its join words, in slug order, made once (`sheet_line_join`).
    pub(crate) class_feature_words: std::sync::OnceLock<Vec<(String, Vec<String>)>>,
    /// Which build of the indexes this is: a fresh number at each [`SheetRulePackage::finish`], 0 while a
    /// change has not been finished. The kept held sets ([`held_set`]) are keyed by it.
    generation: u64,
}

/// Each converted book's `.pcc` `SOURCEDATE:` (`YYYY-MM`), read as the converter's
/// `book_source_dates` reads it; the order [`SheetRulePackage::find`] uses for a feat two books
/// print. Generated: for each book directory in `codex-ingest`'s `system_books.rs`, the one
/// `SOURCEDATE:` its `.pcc` files state under `$PCGEN_CORPUS_ROOT`. Left out, so undated: a book
/// whose `.pcc` files state no single date; the variant lines (mythic, unchained), whose
/// same-named record is another object (a mythic version), not a reprint; and another
/// publisher's book (`ultimate_psionics`), whose same-named feat is another feat.
const BOOK_SOURCE_DATES: &[(&str, &str)] = &[
    // BEGIN GENERATED book_registry book_source_dates (scripts/book_registry.py --write; rows from data/corpus/*/book.json)
    ("advanced_class_guide", "2014-08"),
    ("advanced_players_guide", "2010-08"),
    ("advanced_race_guide", "2012-06"),
    ("adventurers_armory", "2010-04"),
    ("adventurers_armory_2", "2017-06"),
    ("adventurers_guide", "2017-06"),
    ("beginner_box", "2011-10"),
    ("bestiary", "2009-10"),
    ("bestiary_2", "2010-12"),
    ("bestiary_3", "2012-01"),
    ("bestiary_4", "2013-10"),
    ("bestiary_5", "2015-12"),
    ("bestiary_6", "2017-05"),
    ("bonus_bestiary", "2009-06"),
    ("book_of_the_damned_volume_1", "2009-10"),
    ("book_of_the_damned_volume_2", "2010-10"),
    ("core_rulebook", "2009-08"),
    ("horror_adventures", "2016-08"),
    ("inner_sea_bestiary", "2013-06"),
    ("inner_sea_combat", "2014-08"),
    ("inner_sea_faiths", "2016-03"),
    ("inner_sea_gods", "2014-04"),
    ("inner_sea_intrigue", "2016-06"),
    ("inner_sea_magic", "2011-07"),
    ("inner_sea_races", "2015-09"),
    ("inner_sea_taverns", "2018-03"),
    ("inner_sea_temples", "2015-11"),
    ("inner_sea_world_guide", "2011-03"),
    ("melee_tactics_toolbox", "2015-03"),
    ("monster_hunters_handbook", "2017-04"),
    ("animal_archive", "2013-03"),
    ("martial_arts_handbook", "2018-11"),
    ("advanced_class_origins", "2014-10"),
    ("occult_origins", "2015-10"),
    ("haunted_heroes_handbook", "2016-08"),
    ("blood_of_the_beast", "2016-12"),
    ("technology_guide", "2014-08"),
    ("monster_codex", "2014-11"),
    ("occult_adventures", "2015-07"),
    ("ultimate_campaign", "2013-05"),
    ("ultimate_combat", "2011-01"),
    ("ultimate_equipment", "2012-08"),
    ("ultimate_intrigue", "2016-04"),
    ("ultimate_magic", "2011-05"),
    ("ultimate_wilderness", "2017-11"),
    ("andoran_birthplace_of_freedom", "2015-05"),
    ("aquatic_adventures", "2017-06"),
    ("artifacts_and_legends", "2012-10"),
    ("chronicle_of_the_righteous", "2013-05"),
    ("cities_of_golarion", "2009-11"),
    ("city_of_strangers", "2010-01"),
    ("classic_treasures_revisited", "2010-05"),
    ("dark_markets", "2009-04"),
    ("distant_worlds", "2014-08"),
    ("dragon_empires_gazetteer", "2012-02"),
    ("pathfinder_society_field_guide", "2011-08"),
    ("andoran_spirit_of_liberty", "2009-11"),
    ("bastards_of_golarion", "2014-02"),
    ("faction_guide", "2010-06"),
    ("cheliax_empire_of_devils", "2009-08"),
    ("guide_to_the_river_kingdoms", "2010-03"),
    ("dungeons_of_golarion", "2011-07"),
    ("heart_of_the_jungle", "2010-07"),
    ("carrion_crown_players_guide", "2011-03"),
    ("rival_guide", "2011-05"),
    ("council_of_thieves_players_guide", "2009-08"),
    ("seekers_of_secrets", "2009-10"),
    ("agents_of_evil", "2015-12"),
    ("curse_of_the_crimson_throne_ap10", "2008-07"),
    ("alchemy_manual", "2014-04"),
    ("curse_of_the_crimson_throne_ap11", "2008-08"),
    ("arcane_anthology", "2016-01"),
    ("curse_of_the_crimson_throne_ap12", "2008-08"),
    ("armor_masters_handbook", "2016-05"),
    ("curse_of_the_crimson_throne_ap7", "2008-03"),
    ("curse_of_the_crimson_throne_ap8", "2008-04"),
    ("black_markets", "2015-10"),
    ("curse_of_the_crimson_throne_ap9", "2008-05"),
    ("blood_of_angels", "2012-07"),
    ("curse_of_the_crimson_throne_players_guide", "2008-02"),
    ("blood_of_fiends", "2012-04"),
    ("hells_rebels_players_guide", "2015-09"),
    ("blood_of_shadows", "2016-02"),
    ("hells_vengeance_players_guide", "2015-09"),
    ("iron_gods_players_guide", "2014-01"),
    ("blood_of_the_elements", "2014-06"),
    ("ironfang_invasion_players_guide", "2017-03"),
    ("blood_of_the_moon", "2013-04"),
    ("jade_regent_players_guide", "2011-03"),
    ("blood_of_the_night", "2012-02"),
    ("kingmaker_players_guide", "2010-03"),
    ("champions_of_balance", "2014-03"),
    ("legacy_of_fire_players_guide", "2009-02"),
    ("champions_of_corruption", "2014-09"),
    ("mummys_mask_mummys_mask_players_guide", "2014-03"),
    ("champions_of_purity", "2013-04"),
    ("reign_of_winter_ap67", "2013-02"),
    ("cohorts_and_companions", "2015-06"),
    ("reign_of_winter_players_guide", "2013-02"),
    ("demon_hunters_handbook", "2014-02"),
    ("rise_of_the_runelords_players_guide_ae", "2012-07"),
    ("dirty_tactics_toolbox", "2015-09"),
    ("rise_of_the_runelords_rise_of_the_runelords_ae", "2012-07"),
    ("disciples_doctrine", "2018-01"),
    ("ruins_of_azlant_players_guide", "2017-08"),
    ("divine_anthology", "2016-10"),
    ("second_darkness_ap13", "2008-08"),
    ("second_darkness_ap14", "2008-10"),
    ("second_darkness_ap15", "2008-10"),
    ("second_darkness_ap16", "2008-11"),
    ("second_darkness_ap17", "2008-12"),
    ("second_darkness_ap18", "2009-01"),
    ("second_darkness_players_guide", "2008-08"),
    ("serpents_skull_players_guide", "2010-08"),
    ("ironfang_invasion_ap115", "2017-02"),
    ("ironfang_invasion_ap116", "2017-03"),
    ("ironfang_invasion_ap117", "2017-04"),
    ("ironfang_invasion_ap118", "2017-05"),
    ("shattered_star_ap61", "2013-02"),
    ("shattered_star_shattered_star_players_guide", "2012-08"),
    ("skull_and_shackles_ap55", "2012-04"),
    ("skull_and_shackles_players_guide", "2012-07"),
    ("strange_aeons_players_guide", "2016-08"),
    ("wrath_of_the_righteous_ap73", "2013-09"),
    ("wrath_of_the_righteous_players_guide", "2013-08"),
    ("dragon_empires_primer", "2012-01"),
    ("dragonslayers_handbook", "2013-07"),
    ("dungeoneers_handbook", "2013-03"),
    ("dwarves_of_golarion", "2009-12"),
    ("elemental_masters_handbook", "2017-08"),
    ("elves_of_golarion", "2008-12"),
    ("faiths_and_philosophies", "2013-08"),
    ("faiths_of_balance", "2011-07"),
    ("faiths_of_corruption", "2011-10"),
    ("faiths_of_purity", "2011-04"),
    ("familiar_folio", "2014-12"),
    ("giant_hunters_handbook", "2013-07"),
    ("gnomes_of_golarion", "2010-03"),
    ("goblins_of_golarion", "2011-07"),
    ("halflings_of_golarion", "2010-12"),
    ("harrow_handbook", "2014-07"),
    ("healers_handbook", "2017-02"),
    ("heroes_of_the_high_court", "2017-02"),
    ("heroes_of_the_street", "2015-10"),
    ("heroes_of_the_wild", "2015-04"),
    ("humans_of_golarion", "2014-08"),
    ("inner_sea_primer", "2010-11"),
    ("knights_of_the_inner_sea", "2012-09"),
    ("kobolds_of_golarion", "2013-06"),
    ("legacy_of_dragons", "2016-08"),
    ("legacy_of_the_first_world", "2015-06"),
    ("magic_tactics_toolbox", "2016-07"),
    ("magical_marketplace", "2013-12"),
    ("merchants_manifest", "2018-03"),
    ("monster_summoners_handbook", "2015-07"),
    ("mythic_origins", "2013-09"),
    ("orcs_of_golarion", "2010-12"),
    ("pathfinder_society_primer", "2013-07"),
    ("paths_of_the_righteous", "2016-12"),
    ("people_of_the_north", "2013-01"),
    ("people_of_the_stars", "2014-08"),
    ("pirates_of_the_inner_sea", "2012-04"),
    ("qadira_gateway_to_the_east", "2009-08"),
    ("quests_and_campaigns", "2013-12"),
    ("ranged_tactics_toolbox", "2014-10"),
    ("people_of_the_river", "2014-08"),
    ("people_of_the_sands", "2014-02"),
    ("sargava_the_lost_colony", "2010-07"),
    ("spymasters_handbook", "2016-07"),
    ("taldor_echoes_of_glory", "2009-01"),
    ("undead_slayers_handbook", "2014-04"),
    ("varisia_birthplace_of_legends", "2012-9"),
    ("weapon_masters_handbook", "2015-12"),
    // END GENERATED book_registry book_source_dates
];

/// `book`'s printing date from [`BOOK_SOURCE_DATES`]; `None` for an undated or unknown book.
pub fn book_source_date(book: &str) -> Option<&'static str> {
    BOOK_SOURCE_DATES.iter().find(|(b, _)| *b == book).map(|(_, d)| *d)
}

/// `"Trait ~ Magical Knack"` -> `"trait_magical_knack"`; the slug the converter names a
/// record file by. Lower-case, every non-alphanumeric run is one `_`, ends trimmed.
pub fn slug(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut pending = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            if pending && !out.is_empty() {
                out.push('_');
            }
            pending = false;
            out.push(ch.to_ascii_lowercase());
        } else {
            pending = true;
        }
    }
    out
}

/// The renamed table's file in a sheet-rules directory (old `kind:slug` key -> new slug).
pub const RENAMED_IDS_FILE: &str = "_id_aliases.json";

/// The key the renamed table (`_id_aliases.json`, [`SheetRulePackage::renamed_slug`]) files a
/// renamed record's old `kind` and `slug` under: FNV-1a (64-bit) of `kind:slug`, in hex. Only the
/// hash ships, never the old name; the converter and the package compute it the same way.
pub fn renamed_id_key(kind: &str, slug: &str) -> String {
    format!("{:016x}", renamed_id_hash(kind, slug))
}

/// [`renamed_id_key`] as the number it writes.
pub fn renamed_id_hash(kind: &str, slug: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in kind.bytes().chain([b':']).chain(slug.bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// A renamed table as written (`_id_aliases.json`: hex key -> new slug), keyed by the number; a
/// key that is not hex is dropped.
pub fn renamed_table_of(written: BTreeMap<String, String>) -> BTreeMap<u64, String> {
    written.into_iter().filter_map(|(key, slug)| Some((u64::from_str_radix(&key, 16).ok()?, slug))).collect()
}

/// `"<book>:<kind>:<slug>"` -> `(book, kind, slug)`; a `#suffix` sibling keeps its parent's slug.
pub fn split_rule_id(id: &str) -> (&str, &str, &str) {
    let mut parts = id.splitn(3, ':');
    let book = parts.next().unwrap_or("");
    let kind = parts.next().unwrap_or("");
    let rest = parts.next().unwrap_or("");
    let slug = rest.split('#').next().unwrap_or(rest);
    (book, kind, slug)
}

/// SD-36 Epic E engine-P1-4. `~553` real, player-holdable records (class_feature, trait, class,
/// template, feat, race_trait) have no name the converter could recover from the corpus -- most
/// because the record's own NAME is Product Identity and was correctly redacted at ingest
/// (`provenance.pi.declared` carries `"name"`), a smaller remainder because the source row never
/// carried one at all -- and carry the ingest pipeline's own internal placeholder as their only
/// `label`: `"Codex-Named Unit (<source_file>_<line>)"`. That string is an ingest identifier,
/// never a player-facing word, and must not reach a real character's printed sheet, the
/// level-up option pools, or any desktop DTO. `pub` (not crate-private) because the raw-label
/// leak found in the SD-36 Epic E review reached those surfaces through call sites outside this
/// module entirely -- [`level_up_option_filter::filter_option_pool`] and `label_of`,
/// `pilot_compute::class_chassis_sheet_rules`'s `ClassChassis::display_name`, and the desktop
/// `class_feature_feat_bridge`'s `granted_feat` -- so every place that turns a [`SheetRule`]
/// into a player-facing string must call this function rather than read `rule.label` itself.
/// Neither redaction nor a missing NAME token makes the record's real English name recoverable,
/// so the fallback is the record's own SOURCE-DERIVED name: the slug half of its id, underscores
/// to spaces, title-cased ("order_of_the_rack" -> "Order Of The Rack") -- readable, and traceable
/// back to the record, unlike an internal `source_file_line` citation.
pub fn display_label(rule: &SheetRule) -> String {
    let (_, _, slug) = split_rule_id(&rule.id);
    if !rule.label.starts_with(crate::rules_core::codex_neutral_name::NAME_PREFIX) {
        return crate::rules_core::display_name::display_name_of_slug(slug, &rule.label);
    }
    title_case_slug(slug)
}

fn title_case_slug(slug: &str) -> String {
    slug.split(['_', '-'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// An empty Pathfinder 1e package ([`SheetRulePackage::new`]).
impl Default for SheetRulePackage {
    fn default() -> Self {
        Self::for_system(GameSystem::Pathfinder1e)
    }
}

impl SheetRulePackage {
    /// An empty Pathfinder 1e package: `data/sheet_rules/` and every package built before
    /// Starfinder.
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty package for `system`.
    pub fn for_system(system: GameSystem) -> Self {
        SheetRulePackage {
            rules: BTreeMap::new(),
            vars: BTreeMap::new(),
            by_kind_slug: BTreeMap::new(),
            grants_from_rule: BTreeMap::new(),
            fact_granted: FactGranted::default(),
            by_closure_row: BTreeMap::new(),
            taken_on_class: BTreeMap::new(),
            always_held: BTreeSet::new(),
            system,
            renamed: BTreeMap::new(),
            class_feature_words: std::sync::OnceLock::new(),
            generation: 0,
        }
    }

    /// The game system this package's rules belong to.
    pub fn system(&self) -> GameSystem {
        self.system
    }

    pub fn insert_rule(&mut self, rule: SheetRule) {
        self.generation = 0;
        self.rules.insert(rule.id.clone(), rule);
    }

    pub fn insert_var(&mut self, table: VarTable) {
        self.generation = 0;
        self.vars.insert(table.var.clone(), table);
    }

    /// Build the indexes; call once after the last insert.
    pub fn finish(&mut self) {
        static GENERATIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        self.generation = GENERATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.by_kind_slug.clear();
        self.grants_from_rule.clear();
        self.fact_granted = FactGranted::default();
        self.class_feature_words = std::sync::OnceLock::new();
        self.by_closure_row.clear();
        self.taken_on_class.clear();
        self.always_held.clear();
        for (id, rule) in &self.rules {
            if rule.always_held && !id.contains('#') {
                self.always_held.insert(id.clone());
            }
            let (_, kind, slug) = split_rule_id(id);
            if kind == "class" && !id.contains('#') {
                for effect in &rule.grants {
                    if let Effect::TakenOnClass(base) = effect {
                        self.taken_on_class.insert(slug.to_string(), base.clone());
                    }
                }
            }
            for row in &rule.provenance.closure_rows {
                let ids = self.by_closure_row.entry(row.clone()).or_default();
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
            if !id.contains('#') {
                self.by_kind_slug
                    .entry(kind.to_string())
                    .or_default()
                    .entry(slug.to_string())
                    .or_default()
                    .push(id.clone());
            }
            for grant in &rule.granted_by {
                if let Granter::Rule(granter) = &grant.by {
                    self.grants_from_rule.entry(granter.clone()).or_default().push(id.clone())
                }
            }
        }
        for (id, rule) in &self.rules {
            self.fact_granted.file(id, rule, &self.always_held);
        }
    }

    pub fn rule(&self, id: &str) -> Option<&SheetRule> {
        self.rules.get(id).or_else(|| self.rules.get(&self.renamed_id(id)?))
    }

    /// Install the renamed table (`_id_aliases.json`: [`renamed_id_key`] -> new slug).
    pub fn set_renamed(&mut self, renamed: BTreeMap<String, String>) {
        self.generation = 0;
        self.renamed = renamed_table_of(renamed);
    }

    /// The slug a record renamed from `kind:slug` carries now, if it was renamed.
    pub fn renamed_slug(&self, kind: &str, slug: &str) -> Option<&str> {
        if self.renamed.is_empty() {
            return None;
        }
        self.renamed.get(&renamed_id_hash(kind, slug)).map(String::as_str)
    }

    /// The id a renamed record's old id (`book:kind:old#suffix`) names now.
    pub fn renamed_id(&self, id: &str) -> Option<RuleId> {
        let (book, kind, old) = split_rule_id(id);
        let new = self.renamed_slug(kind, old)?;
        Some(match id.split_once('#') {
            Some((_, suffix)) => format!("{book}:{kind}:{new}#{suffix}"),
            None => format!("{book}:{kind}:{new}"),
        })
    }

    /// The ids filed under `kind` and `slug`, or under the slug a renamed `slug` carries now.
    fn ids_of(&self, kind: &str, slug: &str) -> Option<&Vec<RuleId>> {
        let of_kind = self.by_kind_slug.get(kind)?;
        of_kind.get(slug).or_else(|| of_kind.get(self.renamed_slug(kind, slug)?))
    }

    /// Whether `id` (a principal or one of its `#suffix` siblings) belongs to a record every
    /// character holds unconditionally ([`SheetRule::always_held`], SD-36 F1c-4 D7).
    pub fn is_always_held(&self, id: &str) -> bool {
        !self.always_held.is_empty() && self.always_held.contains(id.split('#').next().unwrap_or(id))
    }

    /// Every always-held record id, in id order.
    pub fn always_held_ids(&self) -> impl Iterator<Item = &RuleId> {
        self.always_held.iter()
    }

    /// The base class a class-selection class is taken on ([`Effect::TakenOnClass`]), if any.
    pub fn base_class_of(&self, class: &str) -> Option<&str> {
        self.taken_on_class.get(class).map(String::as_str)
    }

    /// `classes` plus, for every class-selection class among them, its base class at the same
    /// level ([`Effect::TakenOnClass`]): the class lines the character actually holds.
    pub fn class_lines_held(&self, classes: &[(ClassId, i64)]) -> Vec<(ClassId, i64)> {
        let mut out = classes.to_vec();
        for (class, level) in classes {
            if let Some(base) = self.base_class_of(class) {
                out.push((base.to_string(), *level));
            }
        }
        out
    }

    /// The rules this rule hands out, in package order (`Granter::Rule` read backwards).
    ///
    /// A record that does nothing but apply something else -- a variant row that states only
    /// "this is the base creature with the Celestial Creature template on it" -- carries that
    /// fact on the **other** end of the edge: the template's `granted_by`, not the variant's
    /// own fields. Without this accessor such a record looks empty to a catalog screen, which
    /// is why the desktop catalogs used to re-read the ingest format to describe it
    /// (`sheet_rule_catalog::catalog_field_summary`, SD-35 `AT-35-E6-003`).
    pub fn granted_from(&self, id: &str) -> &[RuleId] {
        self.grants_from_rule.get(id).map_or(&[], Vec::as_slice)
    }

    /// Every converted rule written from the closure row a corpus record cites as its own
    /// origin -- `source.path` and `source.line` off that record's JSON -- in package order.
    ///
    /// This is how a live caller that holds a `data/corpus/**/*.json` record asks the
    /// converted package what that record became, without opening the record's ingest-token
    /// array. Empty when no rule read that row (a refused record, or a book the converter has
    /// not written); an empty answer is reported as "not converted", never as a verdict.
    pub fn rules_for_closure_row(&self, path: &str, line: u64) -> &[RuleId] {
        self.by_closure_row.get(&format!("{path}:{line}")).map_or(&[], Vec::as_slice)
    }

    /// The rule of `kind` with this slug. When several books carry the slug, `core_rulebook`
    /// wins; else, for a feat, the newest dated printing ([`book_source_date`], ties to the first
    /// book id), an undated book's record only when no dated book carries the slug; for
    /// equipment, the first book id whose record states a number when the first book's states
    /// words only; else the lexicographically first book id -- one line per record, never one
    /// per printing.
    pub fn find(&self, kind: &str, slug: &str) -> Option<&RuleId> {
        let ids = self.ids_of(kind, slug)?;
        if let Some(core) = ids.iter().find(|id| id.starts_with("core_rulebook:")) {
            return Some(core);
        }
        let first = ids.iter().min()?;
        // An equipment or race trait printing whose data states words only yields to one stating the
        // bonus as a number (an earlier book's data often carries the rule as prose only).
        if matches!(kind, "equipment" | "race_trait") && ids.len() > 1 && !self.states_a_number(first) {
            if let Some(numeric) = ids.iter().filter(|id| self.states_a_number(id)).min() {
                return Some(numeric);
            }
        }
        if kind != "feat" {
            return Some(first);
        }
        let date = |id: &RuleId| book_source_date(split_rule_id(id).0);
        ids.iter().filter(|id| date(id).is_some()).max_by(|a, b| date(a).cmp(&date(b)).then_with(|| b.cmp(a))).or(Some(first))
    }

    /// Whether the record's principal rule or a sibling states a bonus with a target.
    fn states_a_number(&self, id: &str) -> bool {
        std::iter::once(id).chain(self.siblings_of(id).into_iter().map(String::as_str)).any(|rule| self.rule(rule).is_some_and(|r| r.target.is_some()))
    }

    /// The converted records of a race slug, its `race` record before its `monster` record.
    pub fn race_records<'a>(&'a self, slug: &'a str) -> impl Iterator<Item = &'a RuleId> + 'a {
        ["race", "monster"].into_iter().filter_map(move |kind| self.race_record_of_kind(kind, slug))
    }

    /// The first of [`Self::race_records`]: the record a race seed is held through.
    pub fn race_record(&self, slug: &str) -> Option<&RuleId> {
        ["race", "monster"].into_iter().find_map(|kind| self.race_record_of_kind(kind, slug))
    }

    /// A slug two books share names two creatures (a bestiary monster race and an Animal Archive
    /// companion), so a monster race's record is first sought in the book of its monster-table row.
    pub fn race_record_of_kind(&self, kind: &str, slug: &str) -> Option<&RuleId> {
        let book = crate::rules_core::race_resolver::monster_race_book(slug);
        book.and_then(|book| self.find_all(kind, slug).iter().find(|id| split_rule_id(id).0 == book)).or_else(|| self.find(kind, slug))
    }

    /// Every rule of `kind` with this slug, one per book that carries it (empty when none).
    pub fn find_all(&self, kind: &str, slug: &str) -> &[RuleId] {
        self.ids_of(kind, slug).map_or(&[], Vec::as_slice)
    }

    /// The rule with this slug in every kind that carries it (SD-36 F4pre), one per kind: the
    /// [`SheetRulePackage::find`] printing (`core_rulebook`, else the first book id), never one
    /// per printing -- a domain three books print (Scalykind) is one option.
    pub fn find_in_every_kind(&self, slug: &str) -> Vec<&RuleId> {
        self.by_kind_slug.keys().filter_map(|kind| self.find(kind, slug)).collect()
    }

    /// Every principal rule (no `#` sibling suffix) of `kind`, plus each one's siblings.
    pub fn rules_of_kind<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a SheetRule> + 'a {
        self.rules.values().filter(move |r| split_rule_id(&r.id).1 == kind)
    }

    /// Every distinct slug held under `kind` (one per record file, no `#` siblings, several
    /// books may share a slug -- this yields it once). The candidate pool
    /// [`crate::rules_core::sheet_line_join::rule_for_explanation`] searches when it has no
    /// exact slug to hand `find` directly.
    pub fn slugs_of_kind<'a>(&'a self, kind: &str) -> impl Iterator<Item = &'a str> + 'a {
        self.by_kind_slug.get(kind).into_iter().flat_map(|m| m.keys().map(String::as_str))
    }

    /// The siblings a record file carries alongside its principal rule (`id#suffix`).
    pub(crate) fn siblings_of<'a>(&'a self, id: &str) -> Vec<&'a RuleId> {
        let prefix = format!("{id}#");
        self.rules.range(prefix.clone()..).take_while(|(k, _)| k.starts_with(&prefix)).map(|(k, _)| k).collect()
    }
}

/// Everything the character record and the chassis computation say about this character, as
/// the leaves of `Expr` and `Applies` read it. Built by `CharacterFacts::from_character`;
/// a caller that knows more (the desktop's resolved race) fills the rest in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CharacterFacts {
    /// Total character level.
    pub level: i64,
    /// `(class slug, level)`.
    pub class_levels: Vec<(ClassId, i64)>,
    /// Str, Dex, Con, Int, Wis, Cha.
    pub ability_scores: [i64; 6],
    pub ability_mods: [i64; 6],
    /// Size ordinal, Fine = 0 .. Colossal = 8 (Medium = 4).
    pub size: i64,
    pub base_size: i64,
    pub hit_dice: i64,
    pub base_attack: i64,
    /// Fortitude, Reflex, Will.
    pub base_saves: [i64; 3],
    pub skill_ranks: BTreeMap<SkillId, i64>,
    pub skill_totals: BTreeMap<SkillId, i64>,
    /// `"Walk"` -> feet.
    pub speeds: BTreeMap<MoveMode, i64>,
    pub challenge_rating: i64,
    pub highest_spell_level: i64,
    /// Class slug -> caster level, for a class whose caster level is not its class level (the
    /// chassis' `class_chassis.<class>.partial_caster.effective_caster_level`: Paladin, Ranger).
    /// `ClassRef::Holder` reads it, falling back to the class level for a class not listed here.
    pub caster_levels: BTreeMap<ClassId, i64>,
    pub master_level: i64,
    /// SD-37 E5.4: a companion's master's variables, `VarId -> value` (each the master's own
    /// folded `Expr::Var`), which [`Expr::MasterVar`] reads. Empty for a character with no master
    /// link -- every Pathfinder character today -- where `MasterVar` stays words, as before.
    pub master_vars: BTreeMap<VarId, i64>,
    /// Choice id -> chosen `(option id, option name)`s.
    pub choices: BTreeMap<ChoiceId, Vec<(OptionId, String)>>,
    /// Race slug (`"half_orc"`).
    pub race: Option<String>,
    pub race_types: BTreeSet<Tag>,
    pub race_subtypes: BTreeSet<Tag>,
    pub alignment: Option<String>,
    pub deity: Option<RuleId>,
    pub languages: BTreeSet<String>,
    pub class_skills: BTreeSet<SkillId>,
    /// Weapon names / group tags the character is proficient with.
    pub proficiencies: BTreeSet<String>,
    pub visions: BTreeSet<Tag>,
    pub class_tags: BTreeSet<Tag>,
    pub gender: Option<Tag>,
    pub age_category: Option<Tag>,
    /// SD-36 F3p: every feat the character records WITH its sub-choice, as `(base feat slug,
    /// option words)` ([`feat_sub_choices`]). [`CharacterFacts::with_linked_picks`] records each
    /// under the feat's converted chooser, so a gate on the feat's option reads the pick.
    pub feat_sub_choices: Vec<(String, String)>,
    /// SD-36 F4 merge-readiness blocker 1: the namespace each legacy pick's selection id names,
    /// `choice id -> option id -> namespace` (`choice:cleric_domain -> air -> domain` for
    /// `domain:air`; the segment just before the member). [`link_path_a_picks`] reads it: a bare
    /// `<member>` names an option only of the kind its namespace names. Filled by
    /// [`CharacterFacts::record_pick`].
    pub pick_namespaces: BTreeMap<ChoiceId, BTreeMap<OptionId, String>>,
    /// Starfinder 1e: the character's theme slug (`"ace_pilot"`); `None` for a Pathfinder
    /// character.
    pub theme: Option<String>,
    /// Starfinder 1e: the key ability score the character's class names ([`Expr::KeyAbilityMod`]
    /// reads its modifier); `None` for a Pathfinder character.
    pub key_ability: Option<Ability>,
}

/// SD-36 F3p: every feat `chosen` records together with its sub-choice, as `(base feat slug, option
/// words)`. ONE rule over the two shapes a pick takes: a selected feat `<Base> (<Option>)` (the
/// catalog picker's `"Weapon Focus (Longbow)"`), and a selected choice whose selection id is
/// `feat:<base>:<kind>:<option>` (`feat:weapon_focus:weapon:longsword`). A feat recorded without
/// one contributes nothing.
/// The alignment the record's `character.alignment` row states (`alignment:NG` -> `NG`).
fn recorded_alignment(chosen: &crate::rules_core::character_input::ChosenCharacterState) -> Option<String> {
    chosen
        .selected_choices
        .iter()
        .find(|c| c.choice_set_id == crate::rules_core::pilot_compute::CHARACTER_ALIGNMENT_CHOICE_ID)
        .and_then(|c| c.selection_id.strip_prefix("alignment:"))
        .map(str::to_owned)
}

pub fn feat_sub_choices(chosen: &crate::rules_core::character_input::ChosenCharacterState) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for feat in &chosen.selected_feats {
        // The FIRST parenthesis opens the option (`Exotic Weapon Proficiency (Waraxe (Dwarven))`).
        if let Some((base, option)) = feat.split_once('(')
            && let Some(option) = option.trim_end().strip_suffix(')')
        {
            out.push((id_slug(base.trim()), option.trim().to_string()));
        }
    }
    for choice in &chosen.selected_choices {
        let parts: Vec<&str> = choice.selection_id.split(':').collect();
        if let ["feat", base, _kind, option] = parts.as_slice() {
            out.push((slug(base), (*option).to_string()));
        }
    }
    out.sort();
    out.dedup();
    out
}

fn ability_index(a: Ability) -> usize {
    match a {
        Ability::Str => 0,
        Ability::Dex => 1,
        Ability::Con => 2,
        Ability::Int => 3,
        Ability::Wis => 4,
        Ability::Cha => 5,
    }
}

fn save_index(s: Save) -> usize {
    match s {
        Save::Fortitude => 0,
        Save::Reflex => 1,
        Save::Will => 2,
    }
}

/// `"class:fighter"` -> `"fighter"`; `"race:half-orc"` -> `"half_orc"`; `"skill:climb"` -> `"climb"`.
pub fn id_slug(id: &str) -> String {
    slug(id.rsplit(':').next().unwrap_or(id))
}

/// A character record's selection id (`domain:air`, `book:kind:slug`) as the rules name it now: a
/// record renamed because its name is product identity by its new id or slug.
fn current_selection(selection_id: &str) -> String {
    let renamed = current_rule_id(selection_id);
    if renamed != selection_id {
        return renamed;
    }
    let Some((head, member)) = selection_id.rsplit_once(':') else { return selection_id.to_string() };
    let namespace = slug(head.rsplit(':').next().unwrap_or(head));
    let new = current_slug(&namespace, &slug(member));
    if new == slug(member) {
        selection_id.to_string()
    } else {
        format!("{head}:{new}")
    }
}

/// A character record's class id as the rules name the class: [`id_slug`], then the neutral slug
/// of a class renamed because its name is product identity (an old save's `hellknight`).
fn class_slug(class_id: &str) -> ClassId {
    current_slug("class", &id_slug(class_id))
}

/// Size ordinal (Fine = 0 .. Colossal = 8) of the size modifier table row.
pub fn size_ordinal(size: crate::rules_core::size::SizeCategory) -> i64 {
    use crate::rules_core::size::SizeCategory as S;
    match size {
        S::Fine => 0,
        S::Diminutive => 1,
        S::Tiny => 2,
        S::Small => 3,
        S::Medium => 4,
        S::Large => 5,
        S::Huge => 6,
        S::Gargantuan => 7,
        S::Colossal => 8,
    }
}

fn size_ac_modifier(ordinal: i64) -> i64 {
    match ordinal {
        0 => 8,
        1 => 4,
        2 => 2,
        3 => 1,
        4 => 0,
        5 => -1,
        6 => -2,
        7 => -4,
        _ => -8,
    }
}

impl CharacterFacts {
    /// The facts `compute_pilot_base_chassis`'s input and output already carry. Size comes from
    /// the CRB race table for the seven CRB races (`race_tables::race_size`) and is Medium
    /// otherwise; walk speed is read from the chassis' own `race.<slug>.trait_bundle.speed`
    /// record when it emitted one. Alignment is the record's `character.alignment` row when it
    /// has one. Deity (as `deity`), gender, age category, languages, class skills and
    /// proficiencies are facts the character record does not yet carry: a gate over them
    /// evaluates Exclude (`technical-design.md` §2), never a guessed value.
    pub fn from_character(
        input: &crate::rules_core::character_input::CharacterInput,
        computation: &crate::rules_core::pilot_compute::PilotBaseChassisComputation,
    ) -> CharacterFacts {
        use crate::rules_core::rules_catalog::crb::race_tables::{race_id_from_token, race_size};
        let chosen = &input.chosen;
        let class_levels: Vec<(ClassId, i64)> = chosen.class_levels.iter().map(|c| (class_slug(&c.class_id), i64::from(c.level))).collect();
        let level = class_levels.iter().map(|(_, l)| *l).sum();
        let s = &chosen.ability_scores;
        let m = &computation.ability_modifiers;
        let race = Some(id_slug(&chosen.race_id));
        // A creature a held template resizes (a true dragon by age) takes that size.
        let size = crate::rules_core::pilot_compute::creature_size(input)
            .map(size_ordinal)
            .or_else(|| race_id_from_token(&chosen.race_id).map(|r| size_ordinal(race_size(r))))
            .unwrap_or(4);
        let mut skill_ranks = BTreeMap::new();
        for a in &chosen.skill_allocations {
            *skill_ranks.entry(id_slug(&a.skill_id)).or_insert(0) += i64::from(a.ranks);
        }
        let mut skill_totals = skill_ranks.clone();
        let sel = &computation.selected_skill_modifiers;
        for (skill, modifier) in [("climb", sel.climb), ("intimidate", sel.intimidate), ("swim", sel.swim)] {
            if modifier != 0 {
                *skill_totals.entry(skill.to_string()).or_insert(0) += i64::from(modifier);
            }
        }
        let mut speeds = BTreeMap::new();
        if let Some(speed) = computation
            .explanations
            .iter()
            .find(|e| e.id.starts_with("race.") && e.id.ends_with(".trait_bundle.speed"))
        {
            speeds.insert("Walk".to_string(), i64::from(speed.value));
        }
        let caster_levels = computation
            .explanations
            .iter()
            .filter_map(|e| {
                let class = e.id.strip_prefix("class_chassis.")?.strip_suffix(".partial_caster.effective_caster_level")?;
                Some((class.to_string(), i64::from(e.value)))
            })
            .collect();
        let mut picks = CharacterFacts::default();
        for c in &chosen.selected_choices {
            picks.record_saved_pick(&c.choice_set_id, &c.selection_id);
        }
        // A pick that names a parameter (E3.26: a class feature's weapon, spell, skill) records it under the record's own choice.
        for pick in &chosen.ability_selections {
            if let Some(target) = &pick.target {
                picks.record_saved_pick(&pick.record_key, target);
            }
        }
        CharacterFacts {
            level,
            caster_levels,
            class_levels,
            ability_scores: [s.strength, s.dexterity, s.constitution, s.intelligence, s.wisdom, s.charisma]
                .map(i64::from),
            ability_mods: [m.strength, m.dexterity, m.constitution, m.intelligence, m.wisdom, m.charisma]
                .map(i64::from),
            size,
            base_size: size,
            // PCGen's `HD`: one hit die per class level, the racial class's included.
            hit_dice: level,
            base_attack: i64::from(computation.base_attack_bonus),
            base_saves: [computation.base_saves.fortitude, computation.base_saves.reflex, computation.base_saves.will]
                .map(i64::from),
            skill_ranks,
            skill_totals,
            speeds,
            challenge_rating: 0,
            highest_spell_level: 0,
            master_level: 0,
            choices: picks.choices,
            pick_namespaces: picks.pick_namespaces,
            race,
            alignment: recorded_alignment(chosen),
            feat_sub_choices: feat_sub_choices(chosen),
            ..CharacterFacts::default()
        }
        .with_creature_race(&chosen.race_id)
    }

    /// A creature race's type, subtypes and challenge rating, from its creature row
    /// (`b1_races.lst:136`: `RACETYPE:Dragon`, `RACESUBTYPE:Fire`, `CR:7`); a race with no creature
    /// row keeps none. shortcut: a fractional `CR:` (`1/2`) reads 0; parse it when a rule reads a CR below 1.
    fn with_creature_race(mut self, race_id: &str) -> CharacterFacts {
        if let Some(creature) = crate::rules_core::race_resolver::monster_race(race_id) {
            let tags = |of: Option<&str>| of.into_iter().flat_map(|t| t.split('|')).map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned).collect();
            self.race_types = tags(creature.race_type);
            self.race_subtypes = tags(creature.race_subtype);
            self.challenge_rating = creature.challenge_rating.and_then(|cr| cr.trim().parse().ok()).unwrap_or(0);
        }
        self
    }

    /// The facts the character record gives with no computation, for a reader the computation itself
    /// calls (the weapon proficiency verdict). Base attack, saves, totals and speed are not here.
    pub fn from_record(input: &crate::rules_core::character_input::CharacterInput) -> CharacterFacts {
        let chosen = &input.chosen;
        let class_levels: Vec<(ClassId, i64)> = chosen.class_levels.iter().map(|c| (class_slug(&c.class_id), i64::from(c.level))).collect();
        let s = &chosen.ability_scores;
        let ability_scores = [s.strength, s.dexterity, s.constitution, s.intelligence, s.wisdom, s.charisma].map(i64::from);
        let mut picks = CharacterFacts::default();
        for c in &chosen.selected_choices {
            picks.record_saved_pick(&c.choice_set_id, &c.selection_id);
        }
        // A pick that names a parameter (E3.26: a class feature's weapon, spell, skill) records it under the record's own choice.
        for pick in &chosen.ability_selections {
            if let Some(target) = &pick.target {
                picks.record_saved_pick(&pick.record_key, target);
            }
        }
        let level = class_levels.iter().map(|(_, l)| *l).sum();
        CharacterFacts {
            level,
            hit_dice: level,
            class_levels,
            ability_scores,
            ability_mods: ability_scores.map(|score| (score - 10).div_euclid(2)),
            choices: picks.choices,
            pick_namespaces: picks.pick_namespaces,
            race: Some(id_slug(&chosen.race_id)),
            alignment: recorded_alignment(chosen),
            feat_sub_choices: feat_sub_choices(chosen),
            ..CharacterFacts::default()
        }
        .with_creature_race(&chosen.race_id)
    }

    /// Record one selected choice `choice_set_id -> selection_id` (`choice:cleric_domain ->
    /// domain:air`): the option is the selection's member slug ([`id_slug`], `air`), named by
    /// its last segment (`air`), and the segment before it (`domain`) is kept as the pick's
    /// namespace ([`CharacterFacts::pick_namespaces`]). A selection with no namespace
    /// (`air`) records none.
    pub fn record_pick(&mut self, choice_set_id: &str, selection_id: &str) {
        let member = id_slug(selection_id);
        self.choices
            .entry(choice_set_id.to_owned())
            .or_default()
            .push((member.clone(), selection_id.rsplit(':').next().unwrap_or("").to_string()));
        if let Some(namespace) = selection_id.rsplit(':').nth(1) {
            self.pick_namespaces.entry(choice_set_id.to_owned()).or_default().insert(member, slug(namespace));
        }
    }

    /// [`CharacterFacts::record_pick`] for a pick the character record holds: an old save's pick
    /// of a record renamed since (its name is product identity) names it by its new id and slug.
    fn record_saved_pick(&mut self, choice_set_id: &str, selection_id: &str) {
        self.record_pick(&current_rule_id(choice_set_id), &current_selection(selection_id));
    }
}

/// What the character explicitly holds, by the ids the record carries. Resolved to rule ids
/// by `(kind, slug)`; the fixpoint grows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeldSeed {
    pub race: Option<String>,
    /// `(class slug, level)`.
    pub classes: Vec<(String, i64)>,
    pub feats: Vec<String>,
    pub traits: Vec<String>,
    pub equipment: Vec<String>,
    pub spells: Vec<String>,
    /// Spell slug -> the class slug it was chosen through (`SpellSelection::source_class_id`): the
    /// holder whose caster level the spell's slots read (`ClassRef::Holder`).
    pub spell_classes: BTreeMap<String, ClassId>,
    pub skills: Vec<String>,
    /// Applied racial-trait keys (`"Dwarf ~ Minesight"`), as the race resolver names them.
    pub race_traits: Vec<String>,
    /// `(class slug, chassis explanation id)` for every class-feature record the chassis
    /// already grounds for a held class -- `class_feature.fighter.bravery`.
    pub class_features: Vec<(String, String)>,
    /// Rule ids held outright.
    pub rule_ids: Vec<RuleId>,
}

impl HeldSeed {
    /// The seed the character record and the chassis computation give directly. Racial traits
    /// need the race resolver; a caller that has it appends `race_traits`.
    pub fn from_character(
        input: &crate::rules_core::character_input::CharacterInput,
        computation: &crate::rules_core::pilot_compute::PilotBaseChassisComputation,
    ) -> HeldSeed {
        let mut seed = HeldSeed::from_record(input);
        let classes = &seed.classes;
        let mut class_features = Vec::new();
        for e in &computation.explanations {
            let Some(rest) = e.id.strip_prefix("class_feature.") else { continue };
            if rest.ends_with(".unsupported") {
                continue;
            }
            let owner = classes
                .iter()
                .map(|(c, _)| c.clone())
                .find(|c| rest.split('.').any(|seg| seg == c))
                .unwrap_or_else(|| classes.first().map(|(c, _)| c.clone()).unwrap_or_default());
            class_features.push((owner, e.id.clone()));
        }
        seed.class_features = class_features;
        seed
    }

    /// The seed the character record gives with no computation, so with no chassis-grounded class
    /// features: for a reader the computation itself calls.
    pub fn from_record(input: &crate::rules_core::character_input::CharacterInput) -> HeldSeed {
        let chosen = &input.chosen;
        let classes: Vec<(String, i64)> = chosen.class_levels.iter().map(|c| (class_slug(&c.class_id), i64::from(c.level))).collect();
        // A feat recorded with its sub-choice (`"Weapon Focus (Longbow)"`) names the same converted
        // record as `weapon_focus`: the seed carries both shapes, so the feat is held either way
        // (SD-36 F3p; was local to `feat_prereqs::PrereqFacts::new`).
        let mut feats: Vec<String> = chosen.selected_feats.iter().map(|f| id_slug(f)).collect();
        for (base, _) in feat_sub_choices(chosen) {
            if !feats.contains(&base) {
                feats.push(base);
            }
        }
        HeldSeed {
            race: Some(id_slug(&chosen.race_id)),
            classes,
            feats,
            traits: chosen.selected_traits.iter().map(|t| id_slug(t)).collect(),
            equipment: chosen.equipment_selections.iter().map(|e| id_slug(&e.item_id)).collect(),
            spells: chosen.spells_selected.iter().map(|s| id_slug(&s.spell_id)).collect(),
            // shortcut: a spell chosen through two classes reads the first one's caster level; no seed holds one.
            spell_classes: chosen.spells_selected.iter().rev().map(|s| (id_slug(&s.spell_id), class_slug(&s.source_class_id))).collect(),
            skills: chosen.skill_allocations.iter().filter(|a| a.ranks > 0).map(|a| id_slug(&a.skill_id)).collect(),
            race_traits: Vec::new(),
            class_features: Vec::new(),
            // A saved Class Features, Background or Misc pick (Minor Magic, a corruption) is held outright, so its own
            // rules reach the sheet (E3.15, E3.17); a saved archetype is carried as its selection id, which `held_set`
            // resolves to its record (E3.16).
            // A record's parameter pick (its own `<slug>_choice` pool: Minor Magic's spell) names the copy its pool
            // pick already holds, so it seeds the record only when no pool pick does: a repeatable record counts
            // once per copy. A Favored Class bonus other than the Core Rulebook's two (whose +1s the totals add,
            // `favored_class_bonus_taken`) is a race alternate record, held once per level spent on it.
            rule_ids: chosen
                .ability_selections
                .iter()
                .filter(|pick| {
                    ["class_features", "background", "misc"].contains(&pick.subtab.as_str())
                        || (pick.subtab == "favored_class"
                            && ![crate::rules_core::ability_budget::FAVORED_HIT_POINT, crate::rules_core::ability_budget::FAVORED_SKILL_RANK].contains(&pick.record_key.as_str()))
                })
                .filter(|pick| {
                    let parameter_pool = format!("{}_choice", split_rule_id(&pick.record_key).2);
                    pick.pool != parameter_pool
                        || !chosen.ability_selections.iter().any(|other| other.record_key == pick.record_key && other.pool != parameter_pool)
                })
                .map(|pick| current_rule_id(&pick.record_key))
                .chain(
                    chosen
                        .selected_choices
                        .iter()
                        .filter(|choice| choice.choice_set_id == crate::rules_core::archetype_resolver::ARCHETYPE_CHOICE_ID)
                        .map(|choice| current_rule_id(&choice.selection_id)),
                )
                .collect(),
        }
    }
}

/// One held rule and how it got there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeldRule {
    /// The class the rule is held through, for `ClassRef::Holder`.
    pub holder_class: Option<ClassId>,
    /// The spell level it is held at, for `Expr::SpellLevel`.
    pub spell_level: Option<i64>,
    /// The granting rule, when the fixpoint added it.
    pub via: Option<RuleId>,
}

/// The held set: the fixpoint over the seed (`technical-design.md` §2).
#[derive(Debug, Clone, Default)]
pub struct HeldSet {
    pub rules: BTreeMap<RuleId, HeldRule>,
    /// `FactDeclare` facts from held rules.
    pub declared: BTreeSet<(String, String)>,
    /// `CountsAs(Rule)` from held rules.
    pub counts_as: BTreeSet<RuleId>,
    /// `Waives` / `Revokes` targets from held rules: dropped from the sheet.
    pub removed: BTreeSet<RuleId>,
    /// The classes the character holds by level (`HeldSeed::classes`, level >= 1). A `class`
    /// kind rule id (`<book>:class:<slug>`) counts as held for one of these whether or not the
    /// package carries the class record -- the character holds the class by having levels in
    /// it, and the class-level `Var`s the converter declares on the class record fold from
    /// `ClassLevel`, which the facts carry.
    pub classes: BTreeSet<ClassId>,
    /// How many copies the character holds of a repeatable record (`SheetRule::repeatable`, PCGen `MULT:YES`) it
    /// picked more than once; a record not here is held once. Read through [`HeldSet::copies`].
    pub copies: BTreeMap<RuleId, i64>,
}

impl HeldSet {
    /// How many copies of `id` (or of the record a `#` sibling belongs to) are held: each copy's effects count
    /// (PCGen applies a held ability's every `BONUS` once per association, `BonusManager.getStringListFromBonus`).
    pub fn copies(&self, id: &str) -> i64 {
        self.copies.get(id.split('#').next().unwrap_or(id)).copied().unwrap_or(1)
    }

    /// Whether a gate naming `id` is satisfied: held, counted-as, or a class the character has.
    pub fn holds(&self, id: &str) -> bool {
        self.holds_itself(id) || (!self.removed.contains(id) && self.counts_as.contains(id))
    }

    /// Whether `id` itself is held -- [`HeldSet::holds`] without counts-as. A rule the character
    /// only COUNTS AS holding (the source's SERVESAS) satisfies a prerequisite naming it but
    /// brings none of its own effects: its variable declarations and contributions never fold
    /// (SD-36 Epic F1c merge-readiness blocker 2).
    pub fn holds_itself(&self, id: &str) -> bool {
        if self.removed.contains(id) {
            return false;
        }
        if self.rules.contains_key(id) {
            return true;
        }
        let (_, kind, slug) = split_rule_id(id);
        kind == "class" && !id.contains('#') && self.classes.contains(slug)
    }
}

/// How a gate came out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gate {
    Include,
    Exclude,
    /// Include; the condition prints on the line.
    Situational(String),
}

impl Gate {
    pub fn includes(&self) -> bool {
        !matches!(self, Gate::Exclude)
    }
}

/// Per-evaluation context: the rule being evaluated, and what its holder settles.
#[derive(Debug, Clone, Default)]
pub struct EvalContext {
    pub holder_class: Option<ClassId>,
    pub spell_level: i64,
    /// Tags of the item an `Item`-subject rule sits on; empty for a character rule.
    pub item_tags: Vec<Tag>,
}

struct Evaluator<'a> {
    package: &'a SheetRulePackage,
    held: &'a HeldSet,
    facts: &'a CharacterFacts,
    ctx: EvalContext,
    /// Set when a `Choice` term had no selection: the value prints as words.
    unresolved: std::cell::Cell<bool>,
    /// Variables under evaluation, to stop a self-referential contribution recursing.
    visiting: std::cell::RefCell<Vec<VarId>>,
    /// Set only while `held_set`'s fixpoint is testing whether ONE specific not-yet-held
    /// candidate rule's own `applies` clause is satisfied (`evaluating_self`, below). A real
    /// corpus record can gate its own `applies` on a var that record is itself the sole (or a)
    /// contributor to (`core_rulebook:class_feature:fighter_class`: `DEFINE:Fighter_CFP_Level|0`
    /// / `BONUS:VAR|Fighter_CFP_Level|FighterLVL` on the SAME row that a `.MOD`
    /// `PREVARGTEQ:Fighter_CFP_Level,20` gates the Weapon Mastery capstone grant with) --
    /// `var()`'s `held.holds(rule_id)` gate on each contribution, and its `declared_by` gate, are
    /// both correct in general (an unrelated character must never read another character's
    /// contribution to a same-named var), but applied unconditionally they make a candidate's own
    /// contribution invisible to its own not-yet-decided gate: it can never become held, because
    /// it is not yet held. This field names the ONE rule id whose own contributions and
    /// declarations count even before `held` contains it -- set only for that one pre-check, by
    /// `held_set` itself, never for ordinary already-held line evaluation.
    evaluating_self: Option<RuleId>,
    /// Set only by [`render_sheet`], for the gate that decides whether a line prints and the
    /// condition it prints with (SD-36 Epic F1c merge-readiness blocker 1). A `Holds` leaf over
    /// a fact the character record does not carry ([`Evaluator::undecided_leaf`]) then reads
    /// `Situational(<the leaf in words>)` instead of `Exclude`: the paper sheet prints the rule
    /// with its condition rather than dropping it as though the character had been checked.
    /// The held-set fixpoint, the var fold and every other consumer of a gate keep the
    /// two-valued reading, so no total moves.
    print_undecided: bool,
    /// Set only by [`offer_option_includes`]: the candidate option is held before the pick, other than
    /// through the chooser itself ([`Holdable::Offered`]).
    candidate_held: bool,
}

impl<'a> Evaluator<'a> {
    fn new(package: &'a SheetRulePackage, held: &'a HeldSet, facts: &'a CharacterFacts, ctx: EvalContext) -> Self {
        Evaluator { package, held, facts, ctx, unresolved: std::cell::Cell::new(false), visiting: std::cell::RefCell::new(Vec::new()), evaluating_self: None, print_undecided: false, candidate_held: false }
    }

    /// See [`Evaluator::print_undecided`].
    fn printing_undecided(mut self) -> Self {
        self.print_undecided = true;
        self
    }

    /// A `Holds` leaf this character's facts cannot decide: the fact it reads is one
    /// `CharacterFacts::from_character` documents the character record as not carrying and
    /// the facts in hand leave empty (alignment, deity, gender, age category, languages, class
    /// skills; a deity's alignment when no deity the rules hold is recorded), or one this
    /// evaluator never decides at all (a deity's pantheon or domains, alignment-matches-deity). One rule
    /// over the fact, never over the record naming it; once a caller fills the fact the leaf
    /// is decided again.
    fn undecided_leaf(&self, what: &Holdable) -> bool {
        let f = self.facts;
        match what {
            Holdable::Alignment(_) => f.alignment.is_none(),
            // A race no race or monster record is (`PRERACE:1,TYPE=Raptor` converted as `type_raptor`, an eidolon's
            // form) is another creature's: a companion's, which the character record does not carry.
            Holdable::Race(id) => {
                f.race.is_none()
                    || !["race", "monster"].iter().any(|kind| self.package.rules_of_kind(kind).any(|r| r.id == *id || split_rule_id(&r.id).2 == id.as_str()))
            }
            Holdable::Deity(_) => f.deity.is_none(),
            Holdable::DeityAlignment(_) => self.deity_alignment().is_none(),
            Holdable::AlignmentMatchesDeity | Holdable::DeityInPantheon(_) | Holdable::DeityGrantsDomain(_) => true,
            Holdable::ClassSkill(_) => f.class_skills.is_empty(),
            Holdable::Language(_) => f.languages.is_empty(),
            Holdable::Gender(_) => f.gender.is_none(),
            Holdable::AgeCategory(_) => f.age_category.is_none(),
            // Proficiency is NOT undecided here: the sheet answers it through its own
            // proficiency reader (`pilot_compute::class_proficiency_sheet_rules`), so printing
            // "requires proficiency with Medium armor" beside a fighter's Heavy Armor
            // Proficiency would state as open a condition the same sheet already settles.
            _ => false,
        }
    }

    /// See [`Evaluator::evaluating_self`]'s doc comment: `held_set`'s fixpoint uses this, and
    /// only this, to let a not-yet-held candidate rule's `applies` clause read its OWN
    /// contributions to a var it declares.
    fn evaluating(mut self, id: &RuleId) -> Self {
        self.evaluating_self = Some(id.clone());
        self
    }

    /// Whether `id`'s own variable declarations and contributions fold: held itself (never
    /// merely counted-as, [`HeldSet::holds_itself`]), or the candidate under its own pre-check.
    fn rule_counts_as_held(&self, id: &str) -> bool {
        self.held.holds_itself(id) || self.evaluating_self.as_deref().is_some_and(|s| s == id)
    }

    /// What the held rules add to the challenge rating (`BONUS:MISC|CR|2`, `ce_abilities_race.lst:1234`,
    /// converted to the target `cr`), each under its own gate.
    fn held_challenge_rating_bonus(&self) -> Rat {
        let mut total = Rat::ZERO;
        for (id, rule) in self.held.rules.keys().filter(|id| !self.held.removed.contains(*id)).filter_map(|id| self.package.rule(id).map(|rule| (id, rule))) {
            if let (Some(BonusTarget::Other(target)), SheetValue::Number(expr)) = (&rule.target, &rule.value)
                && target == "cr"
                && self.applies(&rule.applies).includes()
            {
                total = total.add(self.expr(expr).mul(Rat::int(self.held.copies(id))));
            }
        }
        total
    }

    fn class_level(&self, class: &str) -> i64 {
        self.facts
            .class_levels
            .iter()
            .filter(|(c, _)| c == class || self.package.base_class_of(c) == Some(class))
            .map(|(_, l)| *l)
            .sum()
    }

    fn expr(&self, e: &Expr) -> Rat {
        match e {
            Expr::Const(c) => Rat::int(i64::from(*c)),
            Expr::Level => Rat::int(self.facts.level),
            Expr::ClassLevel(c) => Rat::int(self.class_level(c)),
            Expr::CasterLevel(ClassRef::Class(c)) => Rat::int(self.class_level(c)),
            Expr::CasterLevel(ClassRef::Holder) => {
                let caster_level = |c: &str| self.facts.caster_levels.get(c).copied().unwrap_or_else(|| self.class_level(c));
                Rat::int(self.ctx.holder_class.as_deref().map(caster_level).unwrap_or(0))
            }
            Expr::SpellLevel => Rat::int(self.ctx.spell_level),
            Expr::AbilityMod(a) => Rat::int(self.facts.ability_mods[ability_index(*a)]),
            Expr::AbilityScore(a) => Rat::int(self.facts.ability_scores[ability_index(*a)]),
            Expr::Size => Rat::int(self.facts.size),
            Expr::BaseSize => Rat::int(self.facts.base_size),
            Expr::SizeMod => Rat::int(size_ac_modifier(self.facts.size)),
            Expr::HitDice => Rat::int(self.facts.hit_dice),
            Expr::BaseAttack => Rat::int(self.facts.base_attack),
            Expr::BaseSave(s) => Rat::int(self.facts.base_saves[save_index(*s)]),
            Expr::SkillRanks(s) => Rat::int(self.facts.skill_ranks.get(s).copied().unwrap_or(0)),
            Expr::SkillTotal(s) => Rat::int(self.facts.skill_totals.get(s).copied().unwrap_or(0)),
            Expr::HeldCount { pool, filter } => Rat::int(self.held_count(pool, filter)),
            Expr::ChallengeRating => Rat::int(self.facts.challenge_rating).add(self.held_challenge_rating_bonus()),
            Expr::Speed(mode) => Rat::int(self.facts.speeds.get(mode).copied().unwrap_or(0)),
            Expr::HighestSpellLevel(_) => Rat::int(self.facts.highest_spell_level),
            Expr::KeyAbilityMod => match self.facts.key_ability {
                Some(a) => Rat::int(self.facts.ability_mods[ability_index(a)]),
                None => {
                    self.unresolved.set(true);
                    Rat::ZERO
                }
            },
            // SD-36 Epic E engine-P1-2: the companion/eidolon master's facts are not yet a
            // live link on `CharacterFacts` (`from_character` hard-codes `master_level: 0`,
            // and no `MasterVar` table exists) -- the design's own mapping table states the
            // intended behavior is "renders Words until [master facts] land"
            // (`mapping-table.v1.json`), matching the sibling prereq-reporting path
            // (`feat_prereqs/converted_gate.rs`'s `Expr::MasterLevel | Expr::MasterVar(_) =>
            // Some("this character has no master")`). A hard 0/false here would permanently
            // exclude a `MasterVar >= 1` gate, permanently include a `MasterVar == 0` gate, and
            // print a fixed "+0" for a direct value (e.g. the Clockwork Spy's Tinkering) --
            // wrong in all three shapes, never merely absent.
            // SD-37 E5.4: the master link, where the caller supplies one (a Starfinder drone's
            // master, `CharacterFacts::master_vars`).
            Expr::MasterVar(v) if self.facts.master_vars.contains_key(v) => Rat::int(self.facts.master_vars[v]),
            Expr::MasterLevel | Expr::MasterVar(_) => {
                self.unresolved.set(true);
                Rat::ZERO
            }
            Expr::Var(v) => self.var(v),
            Expr::Sum(terms) => terms.iter().fold(Rat::ZERO, |acc, t| acc.add(self.expr(t))),
            Expr::Mul(a, b) => self.expr(a).mul(self.expr(b)),
            Expr::Div(a, b) => self.expr(a).div(self.expr(b)),
            Expr::Min(a, b) => self.expr(a).min(self.expr(b)),
            Expr::Max(a, b) => self.expr(a).max(self.expr(b)),
            Expr::Floor(a) => self.expr(a).floor(),
            Expr::Ceil(a) => self.expr(a).ceil(),
            Expr::Choice(id) => match self.facts.choices.get(id).and_then(|v| v.first()) {
                Some((option, _)) => match option.parse::<i64>() {
                    Ok(n) => Rat::int(n),
                    Err(_) => {
                        self.unresolved.set(true);
                        Rat::ZERO
                    }
                },
                None => {
                    self.unresolved.set(true);
                    Rat::ZERO
                }
            },
        }
    }

    fn held_count(&self, pool: &str, filter: &HeldFilter) -> i64 {
        self.held
            .rules
            .keys()
            .filter(|id| !self.held.removed.contains(*id))
            .filter_map(|id| self.package.rule(id))
            .filter(|r| pool.is_empty() || r.pool == pool)
            .filter(|r| match filter {
                HeldFilter::Any => true,
                HeldFilter::Tag(t) => r.tags.iter().any(|x| x == t),
                HeldFilter::Rule(id) => &r.id == id,
            })
            .map(|r| self.held.copies(&r.id))
            .sum()
    }

    /// The `Var` contribution fold (`technical-design.md` §2): no held declarer -> 0; else every
    /// held contribution whose `when` includes, folded by bonus type -- untyped, `Stack`,
    /// negative and `STACKING_TYPES` contributions sum; the rest of one type take the max; a
    /// type that also has `Replace` contributions is `max(plain + stack, replace)`.
    fn var(&self, id: &str) -> Rat {
        let Some(table) = self.package.vars.get(id) else { return Rat::ZERO };
        // SD-36 F1c-4 (D7): an always-held global's declarations and unconditional contributions
        // are the base state every evaluation starts from ([`SheetRule::always_held`]) -- the
        // held-set fixpoint, the rendered sheet and the class proficiency reader all fold
        // variables here, so all three read the same value.
        if !table.declared_by.iter().any(|d| self.rule_counts_as_held(d) || self.package.is_always_held(d)) {
            return Rat::ZERO;
        }
        if self.visiting.borrow().iter().any(|v| v == id) {
            return Rat::ZERO;
        }
        self.visiting.borrow_mut().push(id.to_string());
        let mut summed = Rat::ZERO;
        let mut plain_max: BTreeMap<&str, Rat> = BTreeMap::new();
        let mut replace_max: BTreeMap<&str, Rat> = BTreeMap::new();
        for c in &table.contributions {
            let base_state = c.when == Applies::Always && self.package.is_always_held(&c.rule_id);
            if !base_state && !self.rule_counts_as_held(&c.rule_id) {
                continue;
            }
            // A not-yet-held candidate's own contribution counts only to a var it declares itself:
            // its gate reads the character before the pick ("taken < 1" reads 0, not its own 1).
            if !base_state && !self.held.holds_itself(&c.rule_id) && !table.declared_by.contains(&c.rule_id) {
                continue;
            }
            let holder = self.held.rules.get(&c.rule_id).cloned().unwrap_or_default();
            let mut inner = Evaluator::new(
                self.package,
                self.held,
                self.facts,
                EvalContext { holder_class: holder.holder_class, spell_level: holder.spell_level.unwrap_or(0), item_tags: Vec::new() },
            );
            inner.evaluating_self = self.evaluating_self.clone();
            *inner.visiting.borrow_mut() = self.visiting.borrow().clone();
            if !inner.applies(&c.when).includes() {
                continue;
            }
            let value = inner.expr(&c.expr).mul(Rat::int(self.held.copies(&c.rule_id)));
            match &c.bonus_type {
                None => summed = summed.add(value),
                Some(t) if t.mode == StackMode::Stack || value < Rat::ZERO || stacking_types(self.package.system).contains(&t.name.as_str()) => {
                    summed = summed.add(value)
                }
                Some(t) if t.mode == StackMode::Replace => {
                    let e = replace_max.entry(t.name.as_str()).or_insert(value);
                    *e = (*e).max(value);
                }
                Some(t) => {
                    let e = plain_max.entry(t.name.as_str()).or_insert(value);
                    *e = (*e).max(value);
                }
            }
        }
        self.visiting.borrow_mut().pop();
        let mut total = summed;
        for (name, plain) in &plain_max {
            match replace_max.get(name) {
                Some(replace) => total = total.add((*plain).max(*replace)),
                None => total = total.add(*plain),
            }
        }
        for (name, replace) in &replace_max {
            if !plain_max.contains_key(name) {
                total = total.add(*replace);
            }
        }
        total
    }

    fn compare(&self, lhs: &Expr, op: Cmp, rhs: &Expr) -> bool {
        let (l, r) = (self.expr(lhs), self.expr(rhs));
        match op {
            Cmp::Eq => l == r,
            Cmp::Ne => l != r,
            Cmp::Lt => l < r,
            Cmp::Lte => l <= r,
            Cmp::Gt => l > r,
            Cmp::Gte => l >= r,
        }
    }

    /// The alignment the recorded deity's record declares (`CHARACTER_DEITY_CHOICE_ID`, the
    /// deity's `DeityAlignment` fact), or none when no deity the rules hold is recorded.
    fn deity_alignment(&self) -> Option<&'a str> {
        let (deity, _) = self.facts.choices.get(crate::rules_core::pilot_compute::CHARACTER_DEITY_CHOICE_ID)?.first()?;
        let rule = self.package.rule(self.package.find("deity", deity)?)?;
        rule.grants.iter().find_map(|effect| match effect {
            Effect::FactDeclare { name, value } if name == DEITY_ALIGNMENT_FACT => Some(value.as_str()),
            _ => None,
        })
    }

    /// Whether another book's printing of the feat `id` is held: a gate names one printing and the character holds the one
    /// [`SheetRulePackage::find`] gives. A mythic feat shares the slug but not the label: it is another feat.
    fn holds_another_printing(&self, id: &str) -> bool {
        let (_, kind, feat) = split_rule_id(id);
        kind == "feat"
            && self.package.rule(id).is_some_and(|named| {
                let same_feat = |p: &&RuleId| self.package.rule(p).is_some_and(|r| r.label == named.label);
                self.package.find_all(kind, feat).iter().filter(same_feat).any(|p| self.held.holds(p))
            })
    }

    fn holds(&self, what: &Holdable, count: u8) -> bool {
        let count = i64::from(count.max(1));
        match what {
            Holdable::Rule(id) => self.held.holds(id) || self.holds_another_printing(id),
            Holdable::Template(id) | Holdable::Spell(id) => self.held.holds(id),
            Holdable::RuleTag { pool, tag } => self.held_count(pool, &HeldFilter::Tag(tag.clone())) >= count,
            Holdable::MissingRule { .. } => false,
            Holdable::Offered => self.candidate_held,
            Holdable::Race(id) => self.facts.race.as_deref() == Some(slug(id).as_str()) || self.facts.race.as_deref() == Some(id.as_str()),
            Holdable::RaceType(t) => self.facts.race_types.contains(t),
            Holdable::RaceSubtype(t) => self.facts.race_subtypes.contains(t),
            Holdable::Alignment(list) => self.facts.alignment.as_ref().is_some_and(|a| list.contains(a)),
            Holdable::AlignmentMatchesDeity => false,
            Holdable::Deity(DeityRef::Any) => self.facts.deity.is_some(),
            Holdable::Deity(DeityRef::Named(id)) => self.facts.deity.as_ref() == Some(id),
            Holdable::DeityAlignment(list) => self.deity_alignment().is_some_and(|a| list.iter().any(|l| l == a)),
            Holdable::DeityInPantheon(_) | Holdable::DeityGrantsDomain(_) => false,
            Holdable::ClassSkill(s) => self.facts.class_skills.contains(s),
            Holdable::Proficiency(p) => match p {
                ProfRef::Weapon(w) => self.facts.proficiencies.contains(w),
                ProfRef::WeaponGroup(t) | ProfRef::WeaponTag(t) | ProfRef::ArmorGroup(t) | ProfRef::ShieldGroup(t) => {
                    self.facts.proficiencies.contains(t)
                }
                ProfRef::DeityFavoredWeapon => false,
                ProfRef::Chosen(c) => self.facts.choices.get(c).is_some_and(|v| !v.is_empty()),
                ProfRef::WeaponAllOf(tags) => tags.iter().all(|t| self.facts.proficiencies.contains(t)),
                ProfRef::WeaponSet { members, .. } => members.iter().any(|m| self.facts.proficiencies.contains(m)),
            },
            Holdable::Language(l) => self.facts.languages.contains(l),
            Holdable::Movement { mode, min } => self.facts.speeds.get(mode).copied().unwrap_or(0) >= i64::from(*min),
            Holdable::Vision(t) => self.facts.visions.contains(t),
            Holdable::ClassTag(t) => self.facts.class_tags.contains(t),
            Holdable::Gender(t) => self.facts.gender.as_ref() == Some(t),
            Holdable::AgeCategory(t) => self.facts.age_category.as_ref() == Some(t),
            Holdable::Fact { name, value } => self.held.declared.contains(&(name.clone(), value.clone())),
        }
    }

    /// Two-valued plus `Situational` (`technical-design.md` §2). A leaf over a fact the
    /// character record does not carry evaluates Exclude.
    fn applies(&self, a: &Applies) -> Gate {
        match a {
            Applies::Always => Gate::Include,
            Applies::Never => Gate::Exclude,
            Applies::All(terms) => {
                let mut conditions = Vec::new();
                for t in terms {
                    match self.applies(t) {
                        Gate::Exclude => return Gate::Exclude,
                        Gate::Situational(text) => conditions.push(text),
                        Gate::Include => {}
                    }
                }
                if conditions.is_empty() { Gate::Include } else { Gate::Situational(conditions.join("; ")) }
            }
            Applies::AtLeast { n, of } => {
                let mut included = 0usize;
                let mut conditions = Vec::new();
                for t in of {
                    match self.applies(t) {
                        Gate::Exclude => {}
                        Gate::Situational(text) => {
                            included += 1;
                            conditions.push(text);
                        }
                        Gate::Include => included += 1,
                    }
                }
                if included < usize::from(*n) {
                    Gate::Exclude
                } else if conditions.is_empty() {
                    Gate::Include
                } else {
                    Gate::Situational(conditions.join("; "))
                }
            }
            Applies::Not(inner) => match self.applies(inner) {
                // Printing: the negation of an undecided condition is undecided too.
                Gate::Situational(text) if self.print_undecided => Gate::Situational(format!("not ({text})")),
                g if g.includes() => Gate::Exclude,
                _ => Gate::Include,
            },
            Applies::Compare { lhs, op, rhs } => {
                let result = self.compare(lhs, *op, rhs);
                // SD-36 Epic E engine-P1-2: a gate comparing a `MasterVar`/`MasterLevel` term
                // has no real master-facts link to compare against yet (`expr()` sets
                // `unresolved` for both). A hard bool here is wrong in BOTH directions -- a
                // `Gte 1` gate permanently excludes a bonus that should sometimes show, an
                // `Eq 0` gate permanently includes one that should be conditional -- so an
                // unresolved comparison reads as words, matching
                // `feat_prereqs/converted_gate.rs`'s sibling treatment of the same terms.
                if self.unresolved.replace(false) {
                    Gate::Situational("this character has no master".into())
                } else if result {
                    Gate::Include
                } else {
                    Gate::Exclude
                }
            }
            Applies::Holds { what, count } => {
                if self.holds(what, *count) {
                    Gate::Include
                } else if self.print_undecided && self.undecided_leaf(what) {
                    Gate::Situational(crate::rules_core::level_up_option_filter::describe_gate(self.package, a))
                } else {
                    Gate::Exclude
                }
            }
            Applies::Chosen { choice, option } => {
                let chosen = self.facts.choices.get(choice);
                let ok = match option {
                    None => chosen.is_some_and(|v| !v.is_empty()),
                    Some(o) => chosen.is_some_and(|v| v.iter().any(|(id, _)| id == o)),
                };
                if ok { Gate::Include } else { Gate::Exclude }
            }
            Applies::ItemHas { tags, n } => {
                let have = tags.iter().filter(|t| self.ctx.item_tags.contains(t)).count();
                if have >= usize::from(*n) && !self.ctx.item_tags.is_empty() { Gate::Include } else { Gate::Exclude }
            }
            Applies::Situational { text } => Gate::Situational(text.clone()),
        }
    }

    fn dice(&self, dice: &str, modifier: Option<&Expr>, size_steps: Option<&Expr>) -> String {
        let mut die = dice.trim().to_string();
        if let Some(steps) = size_steps {
            let n = self.expr(steps).trunc();
            die = step_die(&die, n);
        }
        let modifier = modifier.map(|m| self.expr(m).trunc()).unwrap_or(0);
        fold_dice_modifier(&die, modifier)
    }

    fn value(&self, v: &SheetValue) -> SheetLineValue {
        match v {
            SheetValue::Number(e) => {
                let r = self.expr(e);
                if self.unresolved.replace(false) {
                    SheetLineValue::Words
                } else {
                    SheetLineValue::Resolved(r.trunc().clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
                }
            }
            SheetValue::Dice { dice, modifier, size_steps } => {
                let s = self.dice(dice, modifier.as_ref(), size_steps.as_ref());
                if self.unresolved.replace(false) { SheetLineValue::Words } else { SheetLineValue::Dice(s) }
            }
            SheetValue::DiceBySize(table) => {
                let i = self.facts.size.clamp(0, 8) as usize;
                SheetLineValue::Dice(table[i].clone())
            }
            SheetValue::Text => SheetLineValue::Words,
        }
    }

    fn choice_names(&self, id: &str) -> String {
        let Some(chosen) = self.facts.choices.get(id).filter(|v| !v.is_empty()) else {
            return "(choice not yet made)".to_string();
        };
        let mut names: Vec<String> = chosen.iter().map(|(_, n)| n.clone()).collect();
        names.sort();
        names.dedup();
        match names.len() {
            1 => names.pop().unwrap_or_default(),
            2 => names.join(" and "),
            _ => names.join(", "),
        }
    }

    fn prose(&self, segments: &[ProseSegment]) -> String {
        // Family order: Desc, Benefit, Special, Aspect lines, StatBlock lines, WhenActive.
        let rank = |f: &ProseFamily| match f {
            ProseFamily::Desc => 0,
            ProseFamily::Benefit => 1,
            ProseFamily::Special => 2,
            ProseFamily::Aspect(_) => 3,
            ProseFamily::StatBlock(_) => 4,
            ProseFamily::WhenActive => 5,
        };
        // Within a `pick_last` family only the last included such segment prints.
        let mut last_pick: BTreeMap<String, usize> = BTreeMap::new();
        let included: Vec<bool> = segments
            .iter()
            .map(|s| s.applies.as_ref().map(|a| self.applies(a).includes()).unwrap_or(true))
            .collect();
        for (i, s) in segments.iter().enumerate() {
            if s.pick_last && included[i] {
                last_pick.insert(format!("{:?}", s.family), i);
            }
        }
        let mut lines: Vec<(i32, usize, String)> = Vec::new();
        for (i, s) in segments.iter().enumerate() {
            if !included[i] {
                continue;
            }
            if s.pick_last && last_pick.get(&format!("{:?}", s.family)) != Some(&i) {
                continue;
            }
            let mut text = String::new();
            let mut slots = 0usize;
            let mut nonzero = false;
            // SD-36 Epic E engine-P1-1: a `Slot` (or a `Dice` modifier) wrapping an unresolved
            // `Choice`/`MasterVar` term set `self.unresolved` inside `self.expr()`/`self.dice()`,
            // but the very next statement unconditionally cleared it before the (zero) value
            // was printed -- the core rulebook's Spell Resistance weapon/armor enhancement's
            // "SR" StatBlock line printed "SR: 0" instead of falling back to words, even though
            // the sibling `ChoiceName` piece on the SAME record correctly read
            // "(choice not yet made)". Track it per SEGMENT instead of discarding it per piece,
            // and substitute the whole segment's text with the same words `ChoiceName` already
            // uses when any piece in it was unresolved.
            let mut seg_unresolved = false;
            for p in &s.pieces {
                match p {
                    ProsePiece::Text(t) => text.push_str(t),
                    ProsePiece::Slot(e) => {
                        let n = self.expr(e).trunc();
                        if self.unresolved.replace(false) {
                            seg_unresolved = true;
                        }
                        slots += 1;
                        nonzero |= n != 0;
                        text.push_str(&n.to_string());
                    }
                    ProsePiece::ChoiceName(id) => text.push_str(&self.choice_names(id)),
                    ProsePiece::Dice { dice, modifier } => {
                        text.push_str(&self.dice(dice, modifier.as_ref(), None));
                        if self.unresolved.replace(false) {
                            seg_unresolved = true;
                        }
                    }
                    ProsePiece::DiceCount { count, sides } => {
                        let n = self.expr(count).trunc();
                        if self.unresolved.replace(false) {
                            seg_unresolved = true;
                        }
                        text.push_str(&format!("{n}d{sides}"));
                    }
                }
            }
            if seg_unresolved {
                text = "(choice not yet made)".to_string();
            }
            if s.suppress_when_all_zero && slots > 0 && !nonzero {
                continue;
            }
            let text = text.trim().to_string();
            if text.is_empty() {
                continue;
            }
            let line = match &s.family {
                ProseFamily::Aspect(label) | ProseFamily::StatBlock(label) => format!("{label}: {text}"),
                ProseFamily::WhenActive => format!("When active: {text}"),
                _ => text,
            };
            if !lines.iter().any(|(_, _, l)| *l == line) {
                lines.push((rank(&s.family), i, line));
            }
        }
        lines.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        lines.into_iter().map(|(_, _, l)| l).collect::<Vec<_>>().join("\n")
    }

    fn line(&self, rule: &SheetRule) -> SheetLine {
        self.line_gated(rule, &rule.applies)
    }

    /// A record whose own offer is a list of languages (`CHOOSE:LANG`) names the languages its picks
    /// chose after its label, sorted: `Guileful Polyglot (Aklo, Hallit)`; a favored class bonus record held
    /// n > 1 times names the count: `Bonus Energy Resistance (2x)`. Any other record is its label.
    fn label_with_languages(&self, rule: &SheetRule) -> String {
        let label = display_label(rule);
        // A race alternate favored class bonus taken at n levels names its count, as PCGen prints a stacking ability.
        let copies = self.held.copies(&rule.id);
        if copies > 1 && rule.tags.iter().any(|tag| tag == "FavoredClassBonus") {
            return format!("{label} ({copies}x)");
        }
        let asks_languages = matches!(&rule.offers, Some(Choice { id, from: OptionSet::Languages(_), .. }) if *id == rule.id);
        let mut languages: Vec<&str> = match self.facts.choices.get(&rule.id) {
            Some(picks) if asks_languages => picks.iter().map(|(_, name)| name.as_str()).collect(),
            _ => return label,
        };
        languages.sort_unstable();
        languages.dedup();
        format!("{label} ({})", languages.join(", "))
    }

    /// [`Evaluator::line`] with the condition read from `gate` rather than `rule.applies` --
    /// `render_sheet` passes a sibling's own line gate ([`line_gate`]).
    fn line_gated(&self, rule: &SheetRule, gate: &Applies) -> SheetLine {
        let value = self.value(&rule.value);
        let printed = match &value {
            SheetLineValue::Resolved(n) if rule.target.is_some() => format!("{n:+}"),
            SheetLineValue::Resolved(n) => n.to_string(),
            SheetLineValue::Dice(s) => s.clone(),
            SheetLineValue::Words => String::new(),
        };
        let also = rule
            .also
            .iter()
            .map(|(role, v)| {
                let val = self.value(v);
                let n = match &val {
                    SheetLineValue::Resolved(n) => n.to_string(),
                    SheetLineValue::Dice(s) => s.clone(),
                    SheetLineValue::Words => String::new(),
                };
                let printed = match role {
                    ValueRole::Uses { period } if period == "day" => format!("{n}/day"),
                    ValueRole::Uses { period } => format!("{n} {period}"),
                    ValueRole::CasterLevel => format!("CL {n}"),
                    ValueRole::SaveDc => format!("DC {n}"),
                };
                (printed, val)
            })
            .collect();
        let condition = match self.applies(gate) {
            Gate::Situational(text) => Some(text),
            _ => None,
        };
        let (_, kind, _) = split_rule_id(&rule.id);
        SheetLine {
            id: rule.id.clone(),
            kind: kind.to_string(),
            label: self.label_with_languages(rule),
            value,
            printed,
            also,
            prose: self.prose(&rule.prose),
            condition,
        }
    }
}

/// The damage-die progression (PF1 Core Rulebook, Table: Size and damage; the same ladder
/// Improved Natural Attack steps). A die not on the ladder is returned unchanged.
const DIE_LADDER: [&str; 21] = [
    "1d1", "1d2", "1d3", "1d4", "1d6", "1d8", "1d10", "2d6", "2d8", "3d6", "3d8", "4d6", "4d8", "6d6", "6d8", "8d6",
    "8d8", "12d6", "12d8", "16d6", "16d8",
];

/// Step a die `n` rungs along the ladder (`"1d8"`, 1 -> `"1d10"`; `"1d8"`, -1 -> `"1d6"`).
pub fn step_die(die: &str, n: i64) -> String {
    let d = die.to_ascii_lowercase();
    let d = d.trim();
    let Some(pos) = DIE_LADDER.iter().position(|x| *x == d) else { return die.to_string() };
    let target = (pos as i64 + n).clamp(0, DIE_LADDER.len() as i64 - 1) as usize;
    DIE_LADDER[target].to_string()
}

/// `"1d8"` + 2 -> `"1d8+2"`; + 0 -> `"1d8"`; - 1 -> `"1d8-1"`.
pub fn fold_dice_modifier(die: &str, modifier: i64) -> String {
    if modifier == 0 { die.to_string() } else { format!("{die}{modifier:+}") }
}

/// Evaluate one rule for a character.
pub fn evaluate(rule: &SheetRule, held: &HeldSet, package: &SheetRulePackage, facts: &CharacterFacts, ctx: EvalContext) -> SheetLine {
    Evaluator::new(package, held, facts, ctx).line(rule)
}

/// Evaluate a gate for a character.
pub fn evaluate_applies(a: &Applies, held: &HeldSet, package: &SheetRulePackage, facts: &CharacterFacts, ctx: EvalContext) -> Gate {
    Evaluator::new(package, held, facts, ctx).applies(a)
}

/// Evaluate one converted [`Expr`] for a character -- the same arithmetic
/// [`evaluate`] applies to a rule's own value, exposed for the live consumers that hold an
/// `Expr` directly rather than a whole [`SheetRule`].
///
/// SD-35 `AT-35-E6-001`: this is the live side's ONE arithmetic path. Before this cycle several
/// `rules_core` modules carried a PCGen formula STRING and ran it through the PCGen formula
/// interpreter at run time (`decisions.md` §11: "there should be nothing left of pcgen" on the
/// live side). Conversion from a PCGen token to an `Expr` now happens at ingest, in
/// `src/pcgen_import/`; the live side evaluates the converted `Expr` and nothing else.
pub fn evaluate_expr(e: &Expr, held: &HeldSet, package: &SheetRulePackage, facts: &CharacterFacts, ctx: EvalContext) -> Rat {
    Evaluator::new(package, held, facts, ctx).expr(e)
}

/// [`evaluate_expr`] for an expression whose every term is settled by [`CharacterFacts`] alone
/// -- no `Var`, no `Choice`, no held-set lookup. The overwhelming majority of the converted
/// arithmetic the live chassis and trait tables carry is of exactly this shape (ability
/// modifiers, class levels, total level), and a caller with no package in hand should not have
/// to fabricate one.
pub fn evaluate_expr_from_facts(e: &Expr, facts: &CharacterFacts) -> Rat {
    static EMPTY_PACKAGE: OnceLock<SheetRulePackage> = OnceLock::new();
    static EMPTY_HELD: OnceLock<HeldSet> = OnceLock::new();
    let package = EMPTY_PACKAGE.get_or_init(SheetRulePackage::new);
    let held = EMPTY_HELD.get_or_init(HeldSet::default);
    Evaluator::new(package, held, facts, EvalContext::default()).expr(e)
}

/// The held set: the fixpoint over the seed (`technical-design.md` §2). Seed rules are held
/// because the player holds them; a granted rule joins when its grant's `when` and its own
/// `applies` both include; effects (facts, counts-as, waivers, revokes) apply; repeat until
/// nothing changes. `print == false` rules stay in the set and off the sheet. A rule nothing
/// grants and nothing seeds -- a template no race or choice applied, a monster ability no
/// monster holds -- is never held: `applies` says whether THIS character may hold it, not that
/// it does.
/// The rules a fact grants (`Class`, `Race`, `Deity`, `Choice`), filed under that fact, so the held-set fixpoint
/// reads only the ones the character's facts can satisfy instead of every one in the package (a scan of all of
/// them, once per round per held set, was most of a character's compute time).
#[derive(Debug, Default)]
struct FactGranted {
    by_class: BTreeMap<ClassId, Vec<RuleId>>,
    /// Keyed by the race's slug, as [`CharacterFacts::race`] names it.
    by_race: BTreeMap<String, Vec<RuleId>>,
    by_deity: BTreeMap<RuleId, Vec<RuleId>>,
    by_choice: BTreeMap<ChoiceId, Vec<RuleId>>,
    /// Read for every character: a class grant at level 0 (met with no level in the class), and a rule a
    /// granter grants that the held-set walk cannot reach from what is held (a `class` record, held by the
    /// class levels alone; an always-held record's `#` line).
    always: Vec<RuleId>,
    /// `granter rule id -> the fact-granted rules it also grants`: read for a granter the character only
    /// counts as holding (`HeldSet::counts_as`), which the `grants_from_rule` walk over the held rules does
    /// not visit.
    by_counted_rule: BTreeMap<RuleId, Vec<RuleId>>,
}

impl FactGranted {
    fn file(&mut self, id: &RuleId, rule: &SheetRule, always_held: &BTreeSet<RuleId>) {
        let fact_based = |by: &Granter| matches!(by, Granter::Class { .. } | Granter::Race(_) | Granter::Deity(_) | Granter::Choice(_));
        if !rule.granted_by.iter().any(|grant| fact_based(&grant.by)) {
            return;
        }
        // `HeldSet::holds` and `SheetRulePackage::is_always_held` meet such a granter without it being a held rule.
        let unwalked = |granter: &str| {
            let principal = granter.split('#').next().unwrap_or(granter);
            split_rule_id(granter).1 == "class" || always_held.contains(principal)
        };
        if rule.granted_by.iter().any(|grant| match &grant.by {
            Granter::Class { at_level: 0, .. } => true,
            Granter::Rule(granter) => unwalked(granter),
            _ => false,
        }) {
            self.always.push(id.clone());
            return;
        }
        for grant in &rule.granted_by {
            if let Granter::Rule(granter) = &grant.by {
                let granted = self.by_counted_rule.entry(granter.clone()).or_default();
                if granted.last() != Some(id) {
                    granted.push(id.clone());
                }
            }
        }
        for grant in &rule.granted_by {
            let bucket = match &grant.by {
                Granter::Class { id: class, .. } => self.by_class.entry(class.clone()),
                Granter::Race(race) => self.by_race.entry(slug(race)),
                Granter::Deity(deity) => self.by_deity.entry(deity.clone()),
                Granter::Choice(choice) => self.by_choice.entry(choice.clone()),
                Granter::Rule(_) | Granter::ClassSpellList { .. } => continue,
            }
            .or_default();
            if bucket.last() != Some(id) {
                bucket.push(id.clone());
            }
        }
    }

    /// Every fact-granted rule one of whose granters `classes` and `facts` can satisfy (and maybe others).
    fn candidates<'a>(&'a self, classes: &'a [(ClassId, i64)], facts: &'a CharacterFacts) -> impl Iterator<Item = &'a RuleId> + 'a {
        let of = |ids: Option<&'a Vec<RuleId>>| ids.into_iter().flatten();
        self.always
            .iter()
            .chain(classes.iter().flat_map(move |(class, _)| of(self.by_class.get(class))))
            .chain(facts.race.iter().flat_map(move |race| of(self.by_race.get(race))))
            .chain(facts.deity.iter().flat_map(move |deity| of(self.by_deity.get(deity))))
            .chain(facts.choices.keys().flat_map(move |choice| of(self.by_choice.get(choice))))
    }
}

/// How many held sets a thread keeps ([`held_set`]): one sheet compute of a multiclass caster asks for 9
/// distinct ones (`one_compute_builds_the_held_set_once`).
const HELD_SETS_KEPT: usize = 32;

std::thread_local! {
    /// The last held sets this thread built, newest first, by (package generation, seed, facts).
    static HELD_SETS: std::cell::RefCell<std::collections::VecDeque<(u64, HeldSeed, CharacterFacts, HeldSet)>> =
        const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

/// The held set of `seed` and `facts`. One sheet compute asks for it from many readers (the sheet lines, the
/// unprinted lines, the casting tables, the spell lines, the record rows): the held set is a function of the
/// finished package, the seed and the facts alone, so each distinct one is built once per thread and every
/// later reader is handed a copy of it. A package with an unfinished change (generation 0) is never kept.
pub fn held_set(package: &SheetRulePackage, seed: &HeldSeed, facts: &CharacterFacts) -> HeldSet {
    let generation = package.generation;
    if generation != 0
        && let Some(kept) = HELD_SETS.with(|kept| {
            kept.borrow().iter().find(|(g, s, f, _)| *g == generation && s == seed && f == facts).map(|(_, _, _, held)| held.clone())
        })
    {
        return kept;
    }
    #[cfg(test)]
    held_set_builds::record(seed, facts);
    let held = held_set_skipping(package, seed, facts, &BTreeSet::new(), &BTreeSet::new());
    let replaced = replaced_joins(package, seed, facts, &held);
    let closed = closed_negated_grants(package, facts, &held);
    let held = if replaced.is_empty() && closed.is_empty() { held } else { held_set_skipping(package, seed, facts, &replaced, &closed) };
    if generation != 0 {
        HELD_SETS.with(|kept| {
            let mut kept = kept.borrow_mut();
            kept.push_front((generation, seed.clone(), facts.clone(), held.clone()));
            kept.truncate(HELD_SETS_KEPT);
        });
    }
    held
}

/// Test-only: the held sets built on this thread between [`held_set_builds::start`] and
/// [`held_set_builds::take`], as their (seed, facts).
#[cfg(test)]
pub(crate) mod held_set_builds {
    use super::{CharacterFacts, HeldSeed};
    use std::cell::RefCell;
    std::thread_local! {
        static BUILDS: RefCell<Option<Vec<(HeldSeed, CharacterFacts)>>> = const { RefCell::new(None) };
    }
    pub(crate) fn record(seed: &HeldSeed, facts: &CharacterFacts) {
        BUILDS.with(|b| {
            if let Some(builds) = b.borrow_mut().as_mut() {
                builds.push((seed.clone(), facts.clone()));
            }
        });
    }
    pub(crate) fn start() {
        BUILDS.with(|b| *b.borrow_mut() = Some(Vec::new()));
    }
    pub(crate) fn take() -> Vec<(HeldSeed, CharacterFacts)> {
        BUILDS.with(|b| b.borrow_mut().take().unwrap_or_default())
    }
}

/// The rules the computation's class-feature explanations join to (`HeldSeed::class_features`) whose converted
/// record says the held class no longer grants them: every grant from a held granter has a `when` that excludes
/// (Bravery's `Fighter CF Bravery == 0` once a held archetype replaces it, E3.16). The explanation still prints its
/// own "superseded" line; the replaced rule's sheet line and note leave.
fn replaced_joins(package: &SheetRulePackage, seed: &HeldSeed, facts: &CharacterFacts, held: &HeldSet) -> BTreeSet<RuleId> {
    let seed_classes = package.class_lines_held(&seed.classes);
    let mut replaced = BTreeSet::new();
    for (class, explanation_id) in &seed.class_features {
        let crate::rules_core::sheet_line_join::JoinResult::Matched(id) =
            crate::rules_core::sheet_line_join::rule_for_explanation(package, class, explanation_id)
        else {
            continue;
        };
        let Some(rule) = package.rule(&id) else { continue };
        let ctx = EvalContext { holder_class: Some(class.clone()), ..Default::default() };
        let ev = Evaluator::new(package, held, facts, ctx);
        let mut from_held = rule
            .granted_by
            .iter()
            .filter(|grant| match &grant.by {
                Granter::Rule(g) => held.holds(g),
                Granter::Class { id: c, at_level } => {
                    seed_classes.iter().filter(|(held_class, _)| held_class == c).map(|(_, l)| *l).sum::<i64>() >= i64::from(*at_level)
                }
                _ => false,
            })
            .peekable();
        if from_held.peek().is_some() && from_held.all(|grant| ev.applies(&grant.when) == Gate::Exclude) {
            replaced.insert(id);
        }
    }
    replaced
}

/// Whether the record a class-feature explanation joins to is granted by `class` only at levels the character has
/// not reached: the chassis also explains a feature it says is absent (Bloodrager Eschew Materials at 3, granted
/// at 4), and that explanation must not hold the record or what it grants. A record `class` does not grant by
/// level is never below it.
fn below_its_class_level(package: &SheetRulePackage, id: &RuleId, class: &str, seed_classes: &[(ClassId, i64)]) -> bool {
    let level: i64 = seed_classes.iter().filter(|(held, _)| held == class).map(|(_, l)| *l).sum();
    let mut at_levels = package
        .rule(id)
        .map_or(&[][..], |rule| rule.granted_by.as_slice())
        .iter()
        .filter_map(|grant| match &grant.by {
            Granter::Class { id: c, at_level } if c == class => Some(i64::from(*at_level)),
            _ => None,
        })
        .peekable();
    at_levels.peek().is_some() && at_levels.all(|at| level < at)
}

/// The records the fixpoint added through a grant that holds only while something is NOT held
/// (`Not(Holds tag 2)`: the separate panache points line) and that no held granter grants once the
/// fixpoint is done: a later round brought in what closes the gate. The fixpoint only adds, so they
/// stay in it unless the second run leaves them out.
/// shortcut: one second run; a record whose leaving opens its own gate again is not re-checked.
fn closed_negated_grants(package: &SheetRulePackage, facts: &CharacterFacts, held: &HeldSet) -> BTreeSet<RuleId> {
    fn negates(when: &Applies) -> bool {
        match when {
            Applies::Not(_) => true,
            Applies::All(terms) | Applies::AtLeast { of: terms, .. } => terms.iter().any(negates),
            _ => false,
        }
    }
    held.rules
        .iter()
        .filter(|(id, entry)| {
            let Some(rule) = package.rule(id) else { return false };
            let from_held = |grant: &&Grant| matches!(&grant.by, Granter::Rule(g) if held.holds(g) || package.is_always_held(g));
            if entry.via.is_none() || !rule.granted_by.iter().filter(from_held).any(|grant| negates(&grant.when)) {
                return false;
            }
            let ev = Evaluator::new(package, held, facts, EvalContext { holder_class: entry.holder_class.clone(), ..Default::default() });
            !rule.granted_by.iter().filter(from_held).any(|grant| ev.applies(&grant.when).includes())
        })
        .map(|(id, _)| id.clone())
        .collect()
}

/// [`held_set`], with the class-feature joins in `skip` left out of the seed and the records in
/// `closed` left out of the fixpoint.
fn held_set_skipping(package: &SheetRulePackage, seed: &HeldSeed, facts: &CharacterFacts, skip: &BTreeSet<RuleId>, closed: &BTreeSet<RuleId>) -> HeldSet {
    let mut held = HeldSet::default();
    let add = |held: &mut HeldSet, id: &RuleId, entry: HeldRule| {
        if !held.rules.contains_key(id) {
            held.rules.insert(id.clone(), entry.clone());
            for sib in package.siblings_of(id) {
                held.rules.entry(sib.clone()).or_insert_with(|| entry.clone());
            }
        }
    };

    // 1. The seed. A creature race with no race record is held through its creature record
    // (`<book>:monster:<race>`), as the race resolver reads a monster's size and abilities.
    if let Some(race) = &seed.race
        && let Some(id) = package.race_record(race)
    {
        add(&mut held, id, HeldRule::default());
    }
    // A class-selection class holds its base class's line too (`Effect::TakenOnClass`).
    let seed_classes = package.class_lines_held(&seed.classes);
    held.classes = seed_classes.iter().filter(|(_, level)| *level >= 1).map(|(class, _)| class.clone()).collect();
    for (class, _) in &seed_classes {
        if let Some(id) = package.find("class", class) {
            add(&mut held, id, HeldRule { holder_class: Some(class.clone()), ..Default::default() });
        }
    }
    for (kind, slugs) in [("feat", &seed.feats), ("trait", &seed.traits), ("equipment", &seed.equipment), ("spell", &seed.spells), ("skill", &seed.skills)] {
        for s in slugs {
            if let Some(id) = package.find(kind, s) {
                let holder_class = if kind == "spell" { seed.spell_classes.get(s).cloned() } else { None };
                add(&mut held, id, HeldRule { holder_class, ..Default::default() });
            }
        }
    }
    for key in &seed.race_traits {
        if let Some(id) = package.find("race_trait", &slug(key)) {
            add(&mut held, id, HeldRule::default());
        }
    }
    // SD-36 Epic F1b R2 (`epic-f-class-completion.md` §3b.2, review finding 2): the mechanical
    // facet-to-rule join, corrected -- see `sheet_line_join::rule_for_explanation`'s own doc
    // comment for why the old exact-tail walk this replaced was systematically wrong. Both
    // `Ambiguous` and `None` mean the same thing here: no converted rule for this facet, the
    // bespoke explanation keeps printing alone and R3's "who wins" question never arises.
    for (class, explanation_id) in &seed.class_features {
        if let crate::rules_core::sheet_line_join::JoinResult::Matched(id) =
            crate::rules_core::sheet_line_join::rule_for_explanation(package, class, explanation_id)
            && !skip.contains(&id)
            && !below_its_class_level(package, &id, class, &seed_classes)
        {
            add(&mut held, &id, HeldRule { holder_class: Some(class.clone()), ..Default::default() });
        }
    }
    // A rule id is held as is; an archetype selection id (`archetype:<KEY>`) through its record.
    for id in &seed.rule_ids {
        if let Some(rule) = crate::rules_core::ability_budget::archetype_record(package, id) {
            add(&mut held, &rule.id, HeldRule::default());
        }
    }

    // The favored class (`choice:favored_class`, Core Rulebook p.31) holds PCGen's record of it: the
    // `FavoredClass` ability named for the class (`core_rulebook:class_feature:paladin`), which the class's
    // race alternate bonuses require (`PREABILITY:1,CATEGORY=Special Ability,Paladin`).
    for (class, _) in facts.choices.get(crate::rules_core::ability_budget::FAVORED_CLASS_CHOICE_ID).into_iter().flatten() {
        for kind in ["class_feature", "race_trait", "ability"] {
            if let Some(id) = package.find(kind, class)
                && package.rule(id).is_some_and(|rule| rule.tags.iter().any(|tag| tag == "FavoredClass"))
            {
                // The class holds it, so what it grants (Paladin's Detect Evil) is still the class's.
                add(&mut held, id, HeldRule { holder_class: Some(class.clone()), ..Default::default() });
                break;
            }
        }
    }

    // A repeatable record picked more than once is held once per copy.
    for id in seed.rule_ids.iter().chain(seed.feats.iter().filter_map(|s| package.find("feat", s))) {
        if package.rule(id).is_some_and(|rule| rule.repeatable) {
            *held.copies.entry(id.clone()).or_insert(0) += 1;
        }
    }
    held.copies.retain(|_, n| *n > 1);

    // 2. The fixpoint.
    for _round in 0..64 {
        let before = held.rules.len() + held.declared.len() + held.counts_as.len() + held.removed.len();
        let mut candidates: BTreeSet<RuleId> = BTreeSet::new();
        // A record every character holds (`always_held`: `Default`) grants as a held one does, though it
        // is not itself in the set (it prints no line): the shared Uncanny Dodge once a class's tracker
        // raises its level.
        for id in held.rules.keys().chain(package.always_held_ids()) {
            if let Some(granted) = package.grants_from_rule.get(id) {
                candidates.extend(granted.iter().cloned());
            }
        }
        candidates.extend(package.fact_granted.candidates(&seed_classes, facts).cloned());
        for counted in &held.counts_as {
            if let Some(granted) = package.fact_granted.by_counted_rule.get(counted) {
                candidates.extend(granted.iter().cloned());
            }
        }
        let mut additions: Vec<(RuleId, HeldRule)> = Vec::new();
        for id in candidates {
            if held.rules.contains_key(&id) || closed.contains(&id) {
                continue;
            }
            let Some(rule) = package.rule(&id) else { continue };
            let mut entry: Option<HeldRule> = None;
            for grant in &rule.granted_by {
                let (satisfied, via) = match &grant.by {
                    Granter::Rule(g) => (held.holds(g) || package.is_always_held(g), held.rules.get(g).cloned()),
                    Granter::Class { id: class, at_level } => {
                        let lvl = seed_classes.iter().filter(|(c, _)| c == class).map(|(_, l)| *l).sum::<i64>();
                        (lvl >= i64::from(*at_level), Some(HeldRule { holder_class: Some(class.clone()), ..Default::default() }))
                    }
                    Granter::ClassSpellList { .. } => (false, None),
                    Granter::Race(r) => (facts.race.as_deref() == Some(slug(r).as_str()), None),
                    Granter::Deity(d) => (facts.deity.as_ref() == Some(d), None),
                    Granter::Choice(c) => (choice_names(facts, c, rule), None),
                };
                if !satisfied {
                    continue;
                }
                let ctx = EvalContext {
                    holder_class: via.as_ref().and_then(|v| v.holder_class.clone()),
                    spell_level: via.as_ref().and_then(|v| v.spell_level).unwrap_or(0),
                    item_tags: Vec::new(),
                };
                let ev = Evaluator::new(package, &held, facts, ctx.clone());
                // `rule.applies` (never `grant.when`, which is the SEPARATE grant-path
                // condition, not the candidate's own gate) is evaluated with the candidate's own
                // id "counting as held" for this one pre-check -- see `Evaluator::evaluating_self`
                // doc comment.
                let self_ev = Evaluator::new(package, &held, facts, ctx).evaluating(&id);
                // A feat a held record or a class level grants (`ABILITY:FEAT|AUTOMATIC|...`, `VIRTUAL`) is
                // held whether or not its own prerequisites are met (the Monk's Stunning Fist, a worn item's
                // Improved Critical): its `applies` is the prerequisite a pick must meet, not the grant's.
                let automatic_feat = split_rule_id(&id).1 == "feat" && matches!(grant.by, Granter::Rule(_) | Granter::Class { .. });
                if ev.applies(&grant.when).includes() && (automatic_feat || self_ev.applies(&rule.applies).includes()) {
                    let mut e = via.unwrap_or_default();
                    e.via = match &grant.by {
                        Granter::Rule(g) => Some(g.clone()),
                        _ => None,
                    };
                    entry = Some(e);
                    break;
                }
            }
            if let Some(e) = entry {
                additions.push((id, e));
            }
        }
        // SD-36 F4pre (FS-21): an option recorded under a choice the character holds is held
        // when the choice's option set selects it (`offer_selects`) and its own gate includes --
        // the pick PCGen applies (`BONUS:ABILITYPOOL`, `BONUS:DOMAIN|NUMBER`,
        // `pool_link::link_pool_choices`). Choices whose members carry `Granter::Choice` edges
        // (D8, F3c3, F3c4b) are held through those edges above; this reads the option set.
        for (choice_id, picks) in &facts.choices {
            let Some(chooser) = package.rule(choice_id) else { continue };
            let Some(offer) = chooser.offers.as_ref().filter(|o| &o.id == choice_id) else { continue };
            if !matches!(offer.from, OptionSet::Rules { .. } | OptionSet::Domains) || !held.holds(choice_id) || !offer_open(package, &held, facts, chooser) {
                continue;
            }
            let via = held.rules.get(choice_id).cloned().unwrap_or_default();
            for (option, _) in picks {
                if held.rules.contains_key(option) || additions.iter().any(|(a, _)| a == option) {
                    continue;
                }
                let Some(rule) = package.rule(option) else { continue };
                if offer_option_includes(package, &held, facts, chooser, rule) {
                    additions.push((option.clone(), HeldRule { via: Some(choice_id.clone()), ..via.clone() }));
                }
            }
        }
        for (id, e) in additions {
            add(&mut held, &id, e);
        }
        // A repeatable option chosen n times under the choice it is held through is held n times.
        for (choice_id, picks) in &facts.choices {
            let mut times: BTreeMap<&RuleId, i64> = BTreeMap::new();
            for (option, _) in picks {
                if held.rules.get(option).is_some_and(|h| h.via.as_ref() == Some(choice_id)) && package.rule(option).is_some_and(|rule| rule.repeatable) {
                    *times.entry(option).or_insert(0) += 1;
                }
            }
            for (option, n) in times.into_iter().filter(|(_, n)| *n > 1) {
                let copies = held.copies.entry(option.clone()).or_insert(1);
                *copies = (*copies).max(n);
            }
        }
        // 3. Effects of everything held.
        let ids: Vec<RuleId> = held.rules.keys().cloned().collect();
        for id in ids {
            let Some(rule) = package.rule(&id) else { continue };
            for effect in &rule.grants {
                match effect {
                    Effect::FactDeclare { name, value } => {
                        held.declared.insert((name.clone(), value.clone()));
                    }
                    Effect::CountsAs(CountsAs::Rule(r)) => {
                        held.counts_as.insert(r.clone());
                    }
                    Effect::Waives(r) | Effect::Revokes(r) => {
                        held.removed.insert(r.clone());
                    }
                    _ => {}
                }
            }
        }
        let after = held.rules.len() + held.declared.len() + held.counts_as.len() + held.removed.len();
        if after == before {
            break;
        }
    }
    held
}

/// SD-36 F4pre: whether `offer`'s option set names `rule` as one of its options -- a principal
/// rule (no `#` sibling) of the offered pool carrying any offered tag (`Rules`, `TYPE` matched
/// without case), or a domain (`Domains`). Any, not all (E3.31): a 2+ tag list is a category's
/// `TYPE:A.B` (PCGen's `AbilityCategory` member loop takes an ability of either type) or separate
/// `CHOOSE:...|TYPE=A|TYPE=B` arguments (a union). The set's own `requires` gate is read
/// separately ([`offer_requires`]).
pub fn offer_selects(offer: &Choice, rule: &SheetRule) -> bool {
    if rule.id.contains('#') {
        return false;
    }
    match &offer.from {
        OptionSet::Rules { pool, tags, .. } => {
            &rule.pool == pool && (tags.is_empty() || tags.iter().any(|t| rule.tags.iter().any(|o| o.eq_ignore_ascii_case(t))))
        }
        OptionSet::Domains => split_rule_id(&rule.id).1 == "domain",
        _ => false,
    }
}

/// SD-36 F4 merge-readiness blocker 1: whether the held `chooser`'s own offer is open -- its
/// count evaluates above 0 for this character. A chooser whose count is 0 offers nothing (the
/// paladin's `Paladin (domains)` count prints +0). A count the evaluator cannot settle is not
/// assumed open or closed: it reads as the evaluator returns it.
pub fn offer_open(package: &SheetRulePackage, held: &HeldSet, facts: &CharacterFacts, chooser: &SheetRule) -> bool {
    let Some(offer) = chooser.offers.as_ref() else { return false };
    let via = held.rules.get(&chooser.id).cloned().unwrap_or_default();
    let ctx = EvalContext { holder_class: via.holder_class, spell_level: via.spell_level.unwrap_or(0), item_tags: Vec::new() };
    let n = Evaluator::new(package, held, facts, ctx).evaluating(&chooser.id).expr(&offer.count);
    n.num > 0
}

/// Whether the held `chooser`'s offer may take `option`: the option set selects it, and the set's
/// own condition (`requires`) and the option's own gate (`applies`) include this character,
/// evaluated as the option (the test the held set's choice step applies before it holds a pick).
/// An option already held is tested the same way, as the candidate it was before its pick, so a
/// saved pick stays offered (its own +1 to a "taken < 1" var another rule declares does not count).
pub fn offer_option_includes(package: &SheetRulePackage, held: &HeldSet, facts: &CharacterFacts, chooser: &SheetRule, option: &SheetRule) -> bool {
    let Some(offer) = chooser.offers.as_ref() else { return false };
    let via = held.rules.get(&chooser.id).cloned().unwrap_or_default();
    let ctx = EvalContext { holder_class: via.holder_class, spell_level: via.spell_level.unwrap_or(0), item_tags: Vec::new() };
    // Held through something else (the witch's hex grants its option), never through this choice's own pick.
    let candidate_held = held.holds_itself(&option.id) && held_other_than_through(held, facts, chooser, option);
    let before_pick;
    let held = if held.rules.contains_key(&option.id) {
        let mut h = held.clone();
        h.rules.remove(&option.id);
        before_pick = h;
        &before_pick
    } else {
        held
    };
    let mut self_ev = Evaluator::new(package, held, facts, ctx).evaluating(&option.id);
    self_ev.candidate_held = candidate_held;
    offer_selects(offer, option) && self_ev.applies(&offer_requires(offer)).includes() && self_ev.applies(&option.applies).includes()
}

/// Whether a held `option` is held other than through `chooser`'s own recorded pick of it
/// ([`Holdable::Offered`]): it is not recorded under the chooser, or a rule other than the chooser
/// grants it, or another of its grant edges holds (a class level, the race, the deity, another
/// choice's pick). A pick held through its `Granter::Choice` edge has `HeldRule.via = None`, so
/// `via` alone cannot tell it from a class or race grant.
fn held_other_than_through(held: &HeldSet, facts: &CharacterFacts, chooser: &SheetRule, option: &SheetRule) -> bool {
    if !choice_names(facts, &chooser.id, option) || held.rules.get(&option.id).and_then(|h| h.via.as_ref()).is_some_and(|via| via != &chooser.id) {
        return true;
    }
    // shortcut: an edge's own `when` is not re-read here (the option is held, so its gate held); read it if a `!PC` offer ever keeps a pick a gated grant lost.
    option.granted_by.iter().any(|grant| match &grant.by {
        Granter::Rule(g) => g != &chooser.id && held.holds(g),
        Granter::Class { id, at_level } => facts.class_levels.iter().filter(|(c, _)| c == id).map(|(_, l)| *l).sum::<i64>() >= i64::from(*at_level),
        Granter::ClassSpellList { .. } => false,
        Granter::Race(r) => facts.race.as_deref() == Some(slug(r).as_str()),
        Granter::Deity(d) => facts.deity.as_ref() == Some(d),
        Granter::Choice(c) => c != &chooser.id && choice_names(facts, c, option),
    })
}

/// Whether the character's picks under `choice` name `rule` (its id, its slug, or -- a pick saved as
/// the member's words, `Channel Positive Energy` -- its label).
fn choice_names(facts: &CharacterFacts, choice: &str, rule: &SheetRule) -> bool {
    let (_, _, my_slug) = split_rule_id(&rule.id);
    let my_label = slug(&rule.label);
    facts.choices.get(choice).is_some_and(|v| v.iter().any(|(o, _)| o == my_slug || o == &rule.id || *o == my_label))
}

/// The condition an offered option must meet besides membership (`OptionSet::Rules.requires`;
/// `Always` for every other set).
pub fn offer_requires(offer: &Choice) -> Applies {
    match &offer.from {
        OptionSet::Rules { requires, .. } => requires.clone(),
        _ => Applies::Always,
    }
}

/// SD-36 F3c4: a Path-A pick recorded in the legacy `choice:<pool>` id space
/// (`choice:sorcerer_bloodline -> bloodline:draconic`), linked to the converted option the
/// character's held chooser offers for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedPick {
    /// The legacy choice id (`choice:sorcerer_bloodline`).
    pub choice_set_id: ChoiceId,
    /// The legacy selection's member slug (`draconic`).
    pub member: String,
    /// The converted chooser (`offers: Rules`) the character holds.
    pub chooser: RuleId,
    /// The converted option that chooser offers for the pick.
    pub option: RuleId,
    /// Whether the held set holds the option once the pick is recorded -- `false` when the
    /// option's own gate excludes this character (a race-gated pick row, FS-19). Filled by
    /// [`crate::rules_core::sheet_rule_package::linked_picks`]; `false` from
    /// [`link_path_a_picks`] itself, which does not re-run the fixpoint.
    pub option_held: bool,
}

/// SD-36 F3c4: link every legacy Path-A pick in `facts.choices` to the converted option it
/// names. ONE rule, the inverse of the census's carrier translation
/// (`class_census::carrier_pick_for_option`), no per-pool case:
///
/// - the pick `choice:<pool> -> <ns>:<member>` names the converted record whose slug is
///   `<pool>_<member>` and which carries the pool as its own tag (`Sorcerer Bloodline` for
///   `choice:sorcerer_bloodline`; the oracle key `Sorcerer Bloodline ~ Draconic`);
/// - that record's option is a rule granting it (`Granter::Rule(<option>)`) that is itself
///   granted by a choice (`Granter::Choice(<chooser>)`) the character is offered in `held`
///   ([`chooser_offered`]) -- the
///   converter's ability-category pick (`pool_option`, F3c4b), so the option is exactly the row
///   PCGen applies when the character picks it.
///
/// A pick that names no such record, or whose record several held choosers or options answer,
/// is not linked (never guessed); the caller keeps its own answer for it.
pub fn link_path_a_picks(package: &SheetRulePackage, held: &HeldSet, facts: &CharacterFacts) -> Vec<LinkedPick> {
    let mut out = Vec::new();
    for (choice_set_id, picks) in &facts.choices {
        let Some(pool) = choice_set_id.strip_prefix("choice:") else { continue };
        for (member, _) in picks {
            let record_slug = format!("{pool}_{member}");
            let mut found: BTreeSet<(RuleId, RuleId)> = BTreeSet::new();
            for record_id in package.find_all("class_feature", &record_slug) {
                let Some(record) = package.rule(record_id) else { continue };
                if !record.tags.iter().any(|t| slug(t) == pool) {
                    continue;
                }
                for g in &record.granted_by {
                    let Granter::Rule(option_id) = &g.by else { continue };
                    let Some(option) = package.rule(option_id) else { continue };
                    for og in &option.granted_by {
                        if let Granter::Choice(chooser) = &og.by
                            && chooser_offered(package, held, facts, chooser)
                        {
                            found.insert((chooser.clone(), option_id.clone()));
                        }
                    }
                }
            }
            // SD-36 F4pre: no pick-row option answers, so the pick names the option itself --
            // a rule whose slug is `<member>` or `<pool>_<member>` (the oracle's
            // `<Category> ~ <Member>` key) that a choice the character holds offers
            // ([`offer_selects`]): `domain:air` under the cleric's domain count,
            // `Shaman Spirit ~ Battle` under `Shaman ~ Spirit`'s pool pick.
            //
            // Merge-readiness blocker 1: the bare `<member>` names an option only of the kind
            // the pick's own namespace names (`domain:air` -> kind `domain`;
            // `ability:strength` never names `domain:strength`), and a chooser whose count
            // evaluates to 0 offers nothing ([`offer_open`]).
            if found.is_empty() {
                let offered: Vec<&SheetRule> = held
                    .rules
                    .keys()
                    .filter_map(|id| package.rule(id))
                    .filter(|r| r.offers.as_ref().is_some_and(|o| o.id == r.id && matches!(o.from, OptionSet::Rules { .. } | OptionSet::Domains)))
                    .filter(|r| offer_open(package, held, facts, r))
                    .collect();
                let namespace = facts.pick_namespaces.get(choice_set_id).and_then(|m| m.get(member));
                let bare: Vec<&RuleId> = package
                    .find_in_every_kind(member)
                    .into_iter()
                    .filter(|id| namespace.is_some_and(|ns| split_rule_id(id).1 == ns))
                    .collect();
                for option_id in bare.into_iter().chain(package.find_in_every_kind(&record_slug)) {
                    {
                        let Some(option) = package.rule(option_id) else { continue };
                        for chooser in &offered {
                            if chooser.offers.as_ref().is_some_and(|o| offer_selects(o, option)) {
                                found.insert((chooser.id.clone(), option_id.clone()));
                            }
                        }
                    }
                }
            }
            if found.len() == 1 {
                let (chooser, option) = found.into_iter().next().expect("len 1");
                out.push(LinkedPick { choice_set_id: choice_set_id.clone(), member: member.clone(), chooser, option, option_held: false });
            }
        }
    }
    out
}

/// Whether the character is offered `chooser`: it is held, or it is a standalone choice rule
/// (no granter of its own -- the converter writes `Standard Bloodline`'s pick as
/// `sorcerer_standard_bloodline_selection`, gated `Holds(sorcerer_standard_bloodline)`) whose own
/// gate states a condition and includes against `held`. A standalone chooser with no granter
/// and no gate (`Applies::Always`, e.g. `arcanist_bloodline_development_selection`, whose
/// grant is an unresolved reference) states nothing that ties it to this character, so it is
/// not offered -- never assumed.
pub fn chooser_offered(package: &SheetRulePackage, held: &HeldSet, facts: &CharacterFacts, chooser: &str) -> bool {
    if held.holds(chooser) {
        return true;
    }
    package.rule(chooser).is_some_and(|rule| {
        rule.granted_by.is_empty()
            && rule.offers.is_some()
            && rule.applies != Applies::Always
            && evaluate_applies(&rule.applies, held, package, facts, EvalContext::default()) == Gate::Include
    })
}

impl CharacterFacts {
    /// These facts with every linked Path-A pick ([`link_path_a_picks`]) recorded under its
    /// converted chooser, so the held set holds the picked option (and, through it, the record
    /// and its lines at the levels the record states). A chooser the character already records
    /// a pick under directly keeps that pick; the legacy entry itself is left as it is.
    pub fn with_linked_picks(&self, package: &SheetRulePackage, seed: &HeldSeed) -> CharacterFacts {
        let held = held_set(package, seed, self);
        let links = link_path_a_picks(package, &held, self);
        let mut facts = self.clone();
        for link in links {
            let entry = facts.choices.entry(link.chooser.clone()).or_default();
            if !entry.iter().any(|(o, _)| o == &link.option) {
                entry.push((link.option.clone(), link.option.clone()));
            }
        }
        // SD-36 F3p: a feat recorded with its sub-choice records that option under the feat's
        // converted chooser (the feat record whose `offers.id` is its own id) -- the key an option
        // gate (`Applies::Chosen`) and the feat's own `Chosen` target read.
        for (base, option) in &self.feat_sub_choices {
            let Some(id) = package.find("feat", base) else { continue };
            if package.rule(id).and_then(|r| r.offers.as_ref()).is_none_or(|o| &o.id != id) {
                continue;
            }
            let option_id = slug(option);
            let entry = facts.choices.entry(id.clone()).or_default();
            if !entry.iter().any(|(o, _)| o == &option_id) {
                entry.push((option_id, option.clone()));
            }
        }
        facts
    }
}

/// How a gated fact grant (`Effect::GatedFactGrant`) resolved against a held set (paper-sheet
/// doctrine, SD-36 Epic F1-2 / review finding 1: a conditional proficiency is printed, never
/// granted unconditionally).
#[derive(Debug, Clone, PartialEq)]
pub enum GatedFact {
    /// `when` decided `Include`: the fact is granted plainly.
    Granted(Fact),
    /// `when` decided `Include`-with-caveat (`Gate::Situational`): the fact is NOT granted --
    /// its condition prints instead, exactly as an undecidable gate must never be approximated
    /// as a granted proficiency.
    Conditional { fact: Fact, condition: String },
    /// `when` decided `Exclude`: not granted, nothing to print.
    Excluded,
}

/// The facts-collection half of `Effect::GatedFactGrant`'s contract: a live consumer folding a
/// held rule's `grants` calls this for every `GatedFactGrant` it meets (mirrors how `held_set`'s
/// own fixpoint already evaluates `Grant.when` and `rule.applies` through the same
/// `evaluate_applies`/`Evaluator` machinery, one level down at the per-fact grain). The grant
/// counts only when `when` is decidable and true from the input; otherwise the condition is
/// printed as text and the grant is not counted.
pub fn resolve_gated_fact_grant(
    fact: &Fact,
    when: &Applies,
    package: &SheetRulePackage,
    held: &HeldSet,
    facts: &CharacterFacts,
    ctx: EvalContext,
) -> GatedFact {
    match evaluate_applies(when, held, package, facts, ctx) {
        Gate::Include => GatedFact::Granted(fact.clone()),
        Gate::Situational(condition) => GatedFact::Conditional { fact: fact.clone(), condition },
        Gate::Exclude => GatedFact::Excluded,
    }
}

/// The dedup key `render_sheet` compares consecutive lines on below: `(kind, label, printed,
/// also, condition)`, exactly the tuple documented at its one use site. Named (rather than an
/// inline tuple type) so the dedup accumulator doesn't trip `clippy::type_complexity`.
type SheetLineDedupKey = (String, String, String, Vec<(String, SheetLineValue)>, Option<String>);

/// Every held, printed rule's line, grouped by kind then label: the "Rules and features" section.
/// A `#bonusN` sibling is a bonus line with its own gate (`applies`), held alongside its
/// principal: it prints only when that gate includes -- an unbroken chain shirt's "Broken"
/// line, a Climb bonus gated on a climb speed, a Skill Focus line on a character without the
/// feat stay off the sheet.
///
/// SD-36 Epic F1c merge-readiness blocker 1 -- two class-agnostic rules for a sibling's gate:
/// - A principal's own `applies` is a holding condition (a class's entry requirements, a
///   feat's prerequisites), settled by the principal being held and never re-checked here. The
///   converter's line split (D2) copies it onto every sibling it splits off the record, so the
///   sibling's LINE gate is its `applies` minus that copy ([`line_gate`]).
/// - A leaf of the line gate over a fact the character record does not carry (an alignment, a
///   class-skill list, ...) is undecided, not failed: the line prints with that condition in
///   words ([`Evaluator::undecided_leaf`]).
pub fn render_sheet(package: &SheetRulePackage, seed: &HeldSeed, facts: &CharacterFacts) -> Vec<SheetLine> {
    let held = held_set(package, seed, facts);
    let mut lines = held_lines(package, &held, facts, true);
    // SD-36 Epic F1 merge-readiness blocker 3: `held.rules` is keyed by rule id, so two
    // DIFFERENT ids can each be held and each `print: true` while rendering byte-identical
    // visible content -- a bare, class-agnostic record PF1 writes once (`wild_empathy`,
    // `aura_of_good`, `channel_positive_energy`, `timeless_body`, `evasion_output`) explicitly
    // `granted_by`-aliased by a class-scoped record with the same label, and a `#bonusN` sibling
    // family whose un-filled pick slots all fall back to the same generic placeholder text
    // (`hunter_teamwork_feats#bonus1..N`, unfilled teamwork-feat picks; a weapon-group training
    // tier repeating an earlier tier's own group). Neither shape is a legitimate repeat: a real
    // repeated pick folds into ONE line's own value via `HeldCount`, never N separately-held
    // rule ids with the identical printed line, so any second (and later) rule id producing the
    // SAME (kind, label, printed, also, condition) as an earlier one in this already-sorted list
    // is a pure display artifact and is dropped, keeping only the first (stable on the existing
    // kind/label/id sort, so which of several identical rules "wins" is deterministic, never
    // which one a HashMap iteration happened to visit first).
    let mut seen: Vec<SheetLineDedupKey> = Vec::new();
    lines.retain(|l| {
        let key = (l.kind.clone(), l.label.clone(), l.printed.clone(), l.also.clone(), l.condition.clone());
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
    lines
}

/// Every held rule's line whose `print` flag is `print`, sorted by kind, label and id: the one
/// evaluation [`render_sheet`] (`print: true`) and [`render_held_unprinted`] (`print: false`) share.
fn held_lines(package: &SheetRulePackage, held: &HeldSet, facts: &CharacterFacts, print: bool) -> Vec<SheetLine> {
    let mut lines: Vec<SheetLine> = held
        .rules
        .iter()
        .filter(|(id, _)| !held.removed.contains(*id))
        .filter_map(|(id, entry)| package.rule(id).map(|r| (r, entry)))
        .filter(|(r, _)| r.print == print)
        .filter_map(|(r, entry)| {
            let ctx = EvalContext {
                holder_class: entry.holder_class.clone(),
                spell_level: entry.spell_level.unwrap_or(0),
                item_tags: if r.subject == Subject::Item { r.tags.clone() } else { Vec::new() },
            };
            if !r.id.contains('#') {
                return Some(Evaluator::new(package, held, facts, ctx).line(r));
            }
            if !sibling_line_gate(package, held, facts, r, ctx.clone()).includes() {
                return None;
            }
            let gate = line_gate(package, r);
            Some(Evaluator::new(package, held, facts, ctx).printing_undecided().line_gated(r, &gate))
        })
        .collect();
    lines.sort_by(|a, b| a.kind.cmp(&b.kind).then(a.label.cmp(&b.label)).then(a.id.cmp(&b.id)));
    lines
}

/// SD-40 E2.28: the lines of every held `print: false` rule -- a rule whose value folds into a
/// total and prints no line of its own -- evaluated with the same gate and slot fill as
/// [`render_sheet`]'s. Never printed: read only for the conditional words its prose states
/// (`pilot_compute::conditional_notes`).
pub fn render_held_unprinted(package: &SheetRulePackage, seed: &HeldSeed, facts: &CharacterFacts) -> Vec<SheetLine> {
    held_lines(package, &held_set(package, seed, facts), facts, false)
}

/// Whether a held rule's line is open for this character -- the one decision [`render_sheet`]
/// makes before it prints a `#` sibling: the sibling's [`line_gate`] (its `applies` minus the
/// principal's copied holding condition), with a leaf over a fact the character record does
/// not carry undecided rather than failed ([`Evaluator::undecided_leaf`]). A principal (no `#`)
/// is held on its own `applies` and is always open here. A surface that answers one number
/// off a held rule (the desktop's Caster Level box) calls this so it never prints a value the
/// sheet itself would not print (SD-36 F6 merge-readiness B1: the Bloodrager's caster level
/// opens at Bloodrager level 4).
pub fn sibling_line_gate(
    package: &SheetRulePackage,
    held: &HeldSet,
    facts: &CharacterFacts,
    rule: &SheetRule,
    ctx: EvalContext,
) -> Gate {
    if !rule.id.contains('#') {
        return Gate::Include;
    }
    Evaluator::new(package, held, facts, ctx).printing_undecided().applies(&line_gate(package, rule))
}

/// The gate of a held rule's pool line (a `BONUS:ABILITYPOOL` grant): a `#` sibling's [`sibling_line_gate`], a
/// principal's [`held_record_gate`], each with a leaf over a fact the character record does not carry undecided
/// ([`Evaluator::undecided_leaf`]). Such a line is open to pick and its `Situational` words are the prerequisite the
/// pool prints beside the choice: the sheet prints the rule (a deity's alignment, a companion's race) rather than
/// closing the choice as though the character had been checked.
pub fn pool_line_gate(package: &SheetRulePackage, held: &HeldSet, facts: &CharacterFacts, rule: &SheetRule, ctx: EvalContext) -> Gate {
    if rule.id.contains('#') {
        return sibling_line_gate(package, held, facts, rule, ctx);
    }
    Evaluator::new(package, held, facts, ctx).printing_undecided().applies(&held_record_gate(rule))
}

/// A held record's own `applies` read as the gate of its own line: without the record's own
/// once-only prerequisite (`!PREABILITY:1,<itself>`, converted as "does not hold itself") or limit on its
/// copies (`!PREABILITY:4,<itself>`, converted as "holds fewer than 4 of itself"). PCGen
/// checks that prerequisite when the record is taken; a held record never meets it again, so
/// read as a line gate it closes the line for every character who holds the record (Ultimate
/// Intrigue's Environment Weapon: no terrain pick).
pub fn held_record_gate(rule: &SheetRule) -> Applies {
    let base = rule.id.split('#').next().unwrap_or(&rule.id);
    let itself = |a: &Applies| {
        matches!(a, Applies::Not(inner) if matches!(&**inner, Applies::Holds { what: Holdable::Rule(id), .. } if id == base))
            || matches!(a, Applies::Compare { lhs: Expr::HeldCount { filter: HeldFilter::Rule(id), .. }, op: Cmp::Lt, .. } if id == base)
    };
    match &rule.applies {
        a if itself(a) => Applies::Always,
        Applies::All(terms) if terms.iter().any(itself) => Applies::all(terms.iter().filter(|t| !itself(t)).cloned().collect()),
        other => other.clone(),
    }
}

/// The gate `render_sheet` decides a `#` sibling's line by: the sibling's `applies` with the
/// copy of its principal's own holding condition removed. The copy is recognised structurally,
/// never by record: every decided term of the principal's `applies` (its `All` terms, or the
/// gate itself) appears among the sibling's `All` terms, and those terms are dropped. A
/// `Situational` term is kept -- "when active" belongs on every line of the record. A sibling
/// whose gate does not contain the whole copy keeps its own gate unchanged.
fn line_gate(package: &SheetRulePackage, rule: &SheetRule) -> Applies {
    fn terms(a: &Applies) -> Vec<&Applies> {
        match a {
            Applies::Always => Vec::new(),
            Applies::All(ts) => ts.iter().collect(),
            other => vec![other],
        }
    }
    let Some((principal_id, _)) = rule.id.split_once('#') else { return rule.applies.clone() };
    let Some(principal) = package.rule(principal_id) else { return rule.applies.clone() };
    let copied: Vec<&Applies> =
        terms(&principal.applies).into_iter().filter(|t| !matches!(t, Applies::Situational { .. })).collect();
    let own = terms(&rule.applies);
    if copied.is_empty() || !copied.iter().all(|c| own.contains(c)) {
        return rule.applies.clone();
    }
    let mut rest: Vec<Applies> = own.into_iter().filter(|t| !copied.contains(t)).cloned().collect();
    match rest.len() {
        0 => Applies::Always,
        1 => rest.remove(0),
        _ => Applies::All(rest),
    }
}

/// AT-35-E2-002 -- the evaluator, proven once per value form on real records and once per
/// kind over the live package (`epic-breakdown.md` AT-35-E2-002 Evidence).
#[cfg(test)]
mod evaluate_tests {
    use super::*;
    use crate::rules_core::character_input::{load_character_input_fixture, CharacterInput};
    use crate::rules_core::corpus_loader::load_sheet_rules;
    use crate::rules_core::pilot_compute::{compute_pilot_base_chassis, PilotBaseChassisComputation};
    use std::path::PathBuf;
    use std::sync::OnceLock;

    const FIGHTER_FIXTURE: &str =
        include_str!("../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt");

    fn repo() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    /// The live package, loaded once per test process from `data/sheet_rules/`.
    ///
    /// SD-36 Epic F1 rule-gap investigation
    /// (`docs/stc/stc-36-consolidation/artifacts/epic-f/stage4/rule-gap-receipt.md`),
    /// closed by stage 5's population run
    /// (`docs/stc/stc-36-consolidation/artifacts/epic-f/stage5/population-receipt.md`):
    /// the `NATURALATTACKS` suffix-collision fix in
    /// `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` is now baked into the
    /// TRACKED `data/sheet_rules/` (stage 5's `sheet_rule_convert -- --write` regen), so the
    /// loader's `DuplicateRuleId` diagnostic no longer fires against it at all
    /// (`corpus_loader::tests::the_real_package_accounts_for_every_converted_rule` asserts
    /// zero). No diagnostic of any kind is tolerated here.
    fn package() -> &'static SheetRulePackage {
        static P: OnceLock<SheetRulePackage> = OnceLock::new();
        P.get_or_init(|| {
            let started = std::time::Instant::now();
            let load = load_sheet_rules(&repo().join("data/sheet_rules"));
            assert!(load.diagnostics.is_empty(), "every package file parses: {:?}", &load.diagnostics[..load.diagnostics.len().min(3)]);
            assert!(load.rule_files > 40_000, "the package is generated (cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --write): {} files", load.rule_files);
            eprintln!(
                "sheet_rules package: {} rule files, {} var files, {} rules, loaded in {:?}",
                load.rule_files,
                load.var_files,
                load.package.rules.len(),
                started.elapsed()
            );
            load.package
        })
    }

    fn fighter() -> (CharacterInput, PilotBaseChassisComputation) {
        let input = load_character_input_fixture(FIGHTER_FIXTURE).character_input.expect("the deterministic fixture loads");
        let computation = compute_pilot_base_chassis(&input);
        (input, computation)
    }

    fn fighter_facts() -> CharacterFacts {
        let (input, computation) = fighter();
        CharacterFacts::from_character(&input, &computation)
    }

    fn rule_with_value(value: SheetValue) -> SheetRule {
        SheetRule {
            id: "core_rulebook:race_trait:probe".into(),
            label: "Probe".into(),
            value,
            also: vec![],
            prose: vec![],
            applies: Applies::Always,
            target: None,
            bonus_type: None,
            print: true,
            pool: "special_ability".into(),
            tags: vec![],
            subject: Subject::Character,
            repeatable: false,
            granted_by: vec![],
            offers: None,
            grants: vec![],
            closure_complete: false,
            always_held: false,
            provenance: Provenance::default(),
        }
    }

    #[test]
    fn rat_is_exact_and_truncates_toward_zero_once() {
        let two_thirds = Rat::int(2).div(Rat::int(3));
        // 300 * 2/3 is exactly 200 -- no float drift, no intermediate truncation.
        assert_eq!(Rat::int(300).mul(two_thirds).trunc(), 200);
        // (7 / 2) * 2 = 7 exactly; a per-step floor would have given 6.
        assert_eq!(Rat::int(7).div(Rat::int(2)).mul(Rat::int(2)).trunc(), 7);
        assert_eq!(Rat::int(-7).div(Rat::int(2)).trunc(), -3, "toward zero");
        assert_eq!(Rat::int(-7).div(Rat::int(2)).floor(), Rat::int(-4));
        assert_eq!(Rat::int(7).div(Rat::int(2)).ceil(), Rat::int(4));
        assert_eq!(Rat::int(5).div(Rat::ZERO), Rat::ZERO, "division by zero yields 0");
        assert!(Rat::int(1).div(Rat::int(3)) < Rat::int(1).div(Rat::int(2)));
    }

    /// The racial SLA rule: `10 + spell level + Charisma modifier` prints as one DC. On the real
    /// APG Ill Omen record (spell level 1, folded to `Const(1)` by the converter) at Charisma 14
    /// that is `DC 13`; on the design's own shape (`SpellLevel` as a leaf) at spell level 3 it
    /// is `Resolved(15)`. The trait's spell is its own `#spell` line; the trait line is text.
    #[test]
    fn racial_sla_save_dc_evaluates_to_one_final_number() {
        let package = package();
        let mut facts = fighter_facts();
        facts.ability_mods[ability_index(Ability::Cha)] = 2; // Charisma 14
        let held = HeldSet::default();

        let trait_rule = package.rule("advanced_players_guide:race_trait:racial_sla_ill_omen").expect("the APG Ill Omen trait converted");
        assert!(matches!(trait_rule.value, SheetValue::Text), "the trait line is text: {:?}", trait_rule.value);
        let rule = package
            .rule("advanced_players_guide:race_trait:racial_sla_ill_omen#spell0_ill_omen")
            .expect("the APG Ill Omen SLA converted as the trait's spell line");
        let line = evaluate(rule, &held, package, &facts, EvalContext::default());
        assert_eq!(line.kind, "race_trait");
        assert_eq!(line.label, "Ill Omen");
        assert!(line.also.iter().any(|(printed, v)| printed == "DC 13" && *v == SheetLineValue::Resolved(13)), "{:?}", line.also);
        assert!(line.also.iter().any(|(printed, v)| printed == "CL 1" && *v == SheetLineValue::Resolved(1)), "caster level = character level 1: {:?}", line.also);
        assert!(line.also.iter().any(|(printed, _)| printed == "1/day"), "{:?}", line.also);
        assert_eq!(line.value, SheetLineValue::Resolved(1), "the principal value is the SLA count");

        let shape = rule_with_value(SheetValue::Number(Expr::Sum(vec![Expr::Const(10), Expr::SpellLevel, Expr::AbilityMod(Ability::Cha)])));
        let line = evaluate(&shape, &held, package, &facts, EvalContext { spell_level: 3, ..Default::default() });
        assert_eq!(line.value, SheetLineValue::Resolved(15));
        assert_eq!(line.printed, "15");
    }

    /// The weapon: dice stay dice. The real CRB Longsword is `1d8`; with a `Const(2)` modifier
    /// it folds to `1d8+2`; a size step moves it along the damage ladder.
    #[test]
    fn weapon_evaluates_to_dice_in_final_form() {
        let package = package();
        let facts = fighter_facts();
        let held = HeldSet::default();
        let rule = package.rule("core_rulebook:equipment:longsword").expect("the CRB Longsword converted");
        let line = evaluate(rule, &held, package, &facts, EvalContext::default());
        assert_eq!(line.value, SheetLineValue::Dice("1d8".into()));
        assert_eq!(line.printed, "1d8");
        // SD-36 Epic E CONV-01: `CRITRANGE:2` is a COUNT of the top d20 values that threaten,
        // so the CRB Longsword's real threat range is 19-20, not the raw token value "2-20".
        assert!(line.prose.contains("Critical threat: 19-20"), "{}", line.prose);

        let plus_two = rule_with_value(SheetValue::Dice { dice: "1d8".into(), modifier: Some(Expr::Const(2)), size_steps: None });
        assert_eq!(evaluate(&plus_two, &held, package, &facts, EvalContext::default()).value, SheetLineValue::Dice("1d8+2".into()));
        let str_mod = rule_with_value(SheetValue::Dice { dice: "1d8".into(), modifier: Some(Expr::AbilityMod(Ability::Str)), size_steps: None });
        assert_eq!(evaluate(&str_mod, &held, package, &facts, EvalContext::default()).printed, "1d8+4", "Strength 16 + the Human +2 the chassis applied = 18");
        let stepped = rule_with_value(SheetValue::Dice { dice: "1d8".into(), modifier: None, size_steps: Some(Expr::Const(1)) });
        assert_eq!(evaluate(&stepped, &held, package, &facts, EvalContext::default()).printed, "1d10");
        assert_eq!(step_die("1d8", -1), "1d6");
        assert_eq!(step_die("2d6", 1), "2d8");
        assert_eq!(fold_dice_modifier("1d8", -1), "1d8-1");
    }

    /// The choice trait: a term the player has not settled prints as words, and the chosen
    /// name fills the slot once the choice is made.
    #[test]
    fn choice_trait_evaluates_to_words() {
        let package = package();
        let mut facts = fighter_facts();
        let held = HeldSet::default();
        let rule = package.rule("advanced_players_guide:trait:trait_magical_knack").expect("the APG Magical Knack trait converted");
        let line = evaluate(rule, &held, package, &facts, EvalContext::default());
        assert_eq!(line.value, SheetLineValue::Words);
        assert_eq!(line.printed, "");
        assert!(line.prose.contains("(choice not yet made)"), "{}", line.prose);

        facts.choices.insert(rule.id.clone(), vec![("wizard".into(), "Wizard".into())]);
        let line = evaluate(rule, &held, package, &facts, EvalContext::default());
        assert!(line.prose.contains("Wizard"), "{}", line.prose);
        assert!(!line.prose.contains("(choice not yet made)"));

        let unmade = rule_with_value(SheetValue::Number(Expr::Sum(vec![Expr::Const(1), Expr::Choice("nobody:offers:this".into())])));
        assert_eq!(evaluate(&unmade, &held, package, &facts, EvalContext::default()).value, SheetLineValue::Words, "an unmade numeric choice prints as words");
    }

    /// SD-36 Epic E engine-P1-1: the real CRB Spell Resistance weapon/armor enhancement's
    /// "SR" StatBlock `Slot` over an unmade `Choice` must fall back to words, exactly like the
    /// sibling `ChoiceName` piece on the SAME record already does -- never a silent "SR: 0".
    #[test]
    fn a_slot_over_an_unresolved_choice_falls_back_to_words_not_a_silent_zero() {
        let package = package();
        let facts = fighter_facts();
        let held = HeldSet::default();
        let rule = package.rule("core_rulebook:equipment_modifier:special_ability_bonus_spell_resistance").expect("the CRB Spell Resistance enhancement converted");
        let line = evaluate(rule, &held, package, &facts, EvalContext::default());
        assert!(!line.prose.contains("SR: 0"), "a Slot over an unmade Choice must not print a silent 0: {}", line.prose);
        assert!(line.prose.contains("SR: (choice not yet made)"), "{}", line.prose);

        let mut chosen_facts = facts;
        chosen_facts.choices.insert(rule.id.clone(), vec![("18".into(), "18".into())]);
        let line = evaluate(rule, &held, package, &chosen_facts, EvalContext::default());
        assert!(line.prose.contains("SR: 18"), "once chosen, the real value prints: {}", line.prose);
    }

    /// SD-36 Epic E engine-P1-2: `MasterVar`/`MasterLevel` must render as words, not a
    /// deterministic 0/false, until a real master-facts link exists -- matching the design
    /// doc's own stated intent and the sibling prereq-reporting path
    /// (`feat_prereqs/converted_gate.rs`'s `Expr::MasterLevel | Expr::MasterVar(_) =>
    /// Some("this character has no master")`).
    #[test]
    fn master_var_and_master_level_render_as_words_not_a_deterministic_zero() {
        let package = package();
        let facts = fighter_facts();
        let held = HeldSet::default();

        let direct = rule_with_value(SheetValue::Number(Expr::MasterVar(var_id("Tinkering"))));
        assert_eq!(evaluate(&direct, &held, package, &facts, EvalContext::default()).value, SheetLineValue::Words, "a direct MasterVar value is words, never a hard 0");

        let mut gte_gated = rule_with_value(SheetValue::Text);
        gte_gated.applies = Applies::Compare { lhs: Expr::MasterLevel, op: Cmp::Gte, rhs: Expr::Const(1) };
        let gte_line = evaluate(&gte_gated, &held, package, &facts, EvalContext::default());
        assert_eq!(gte_line.condition.as_deref(), Some("this character has no master"), "a `MasterLevel >= 1` gate must not permanently exclude");

        let mut eq_gated = rule_with_value(SheetValue::Text);
        eq_gated.applies = Applies::Compare { lhs: Expr::MasterVar(var_id("Something")), op: Cmp::Eq, rhs: Expr::Const(0) };
        let eq_line = evaluate(&eq_gated, &held, package, &facts, EvalContext::default());
        assert_eq!(eq_line.condition.as_deref(), Some("this character has no master"), "a `MasterVar == 0` gate must not permanently include");
    }

    /// SD-37 E5.4: a companion whose master is known reads the master's variables. With the
    /// master's `DroneCompanionLVL` in `CharacterFacts::master_vars`, a direct `MasterVar` value
    /// prints that number and a `MasterVar >= 1` gate decides; a variable the master link does
    /// not carry stays words, as for a character with no master.
    #[test]
    fn a_master_var_reads_the_masters_value_when_the_facts_carry_it() {
        let package = package();
        let mut facts = fighter_facts();
        facts.master_vars.insert(var_id("DroneCompanionLVL"), 3);
        let held = HeldSet::default();

        let direct = rule_with_value(SheetValue::Number(Expr::MasterVar(var_id("DroneCompanionLVL"))));
        assert_eq!(evaluate(&direct, &held, package, &facts, EvalContext::default()).value, SheetLineValue::Resolved(3));

        let mut gated = rule_with_value(SheetValue::Text);
        gated.applies = Applies::Compare { lhs: Expr::MasterVar(var_id("DroneCompanionLVL")), op: Cmp::Gte, rhs: Expr::Const(1) };
        assert_eq!(evaluate(&gated, &held, package, &facts, EvalContext::default()).condition, None, "the gate decides: included");
        gated.applies = Applies::Compare { lhs: Expr::MasterVar(var_id("DroneCompanionLVL")), op: Cmp::Gte, rhs: Expr::Const(4) };
        assert!(!evaluate_applies(&gated.applies, &held, package, &facts, EvalContext::default()).includes(), "the gate decides: excluded");

        let other = rule_with_value(SheetValue::Number(Expr::MasterVar(var_id("Tinkering"))));
        assert_eq!(evaluate(&other, &held, package, &facts, EvalContext::default()).value, SheetLineValue::Words, "a variable the link does not carry stays words");
    }

    /// SD-36 Epic E engine-P1-4: a record with no recoverable corpus name (most commonly a
    /// PI-redacted NAME field) must never print the ingest pipeline's own internal placeholder
    /// on a real character's sheet -- `render_sheet()`/the desktop DTO both read `SheetLine.label`,
    /// which is the only thing under test here. The finding's own example, an Order feature of
    /// Inner Sea World Guide whose name is product identity, read by its old id: its id is neutral
    /// now, so the name its id spells is neutral too, never the name the record withholds.
    #[test]
    fn a_placeholder_labelled_record_prints_its_source_derived_name_not_the_ingest_identifier() {
        let package = package();
        let facts = fighter_facts();
        let held = HeldSet::default();
        let rule = package.rule("inner_sea_world_guide:class_feature:order_of_the_rack").expect("the ISWG Order of the Rack class feature converted");
        assert!(rule.label.starts_with("Codex-Named Unit ("), "fixture assumption: this record's raw label is still the ingest-pipeline stand-in");
        let line = evaluate(rule, &held, package, &facts, EvalContext::default());
        assert!(!line.label.starts_with("Codex-Named Unit ("), "the ingest-pipeline stand-in must never reach SheetLine.label: {:?}", line.label);
        assert_eq!(line.label, title_case_slug(split_rule_id(&rule.id).2));
        assert!(line.label.starts_with("Codex Named Unit Class Feature") && !line.label.contains("Rack"), "{:?}", line.label);
    }

    /// The per-kind gate: every rule of every kind in the live package evaluates for a probe
    /// character to a well-formed line -- a number, dice, or words -- with its label. All 23
    /// kinds are present (SD-36 F3c3 added `subclass`: the options of a class's converted
    /// sub-class choice, 52 rules; F3c4b added `pool_option`: the ability-category pick rows a
    /// converted choice offers, 290 rules; the Pathfinder `FOLLOWER:` companion modifiers added
    /// `companion_mod`; the bare `CATEGORY:Internal` rows an automatic grant names, `internal_flag`). Counts per kind are printed for the receipt.
    #[test]
    fn every_kind_in_the_package_evaluates_to_a_well_formed_line() {
        let package = package();
        let (input, computation) = fighter();
        let facts = CharacterFacts::from_character(&input, &computation);
        let held = held_set(package, &HeldSeed::from_character(&input, &computation), &facts);
        let mut per_kind: BTreeMap<String, [usize; 3]> = BTreeMap::new();
        for rule in package.rules.values() {
            let line = evaluate(rule, &held, package, &facts, EvalContext::default());
            assert!(!line.label.is_empty(), "{}: a line has a label", rule.id);
            let slot = per_kind.entry(line.kind.clone()).or_default();
            match &line.value {
                SheetLineValue::Resolved(n) => {
                    let expected = if rule.target.is_some() { format!("{n:+}") } else { n.to_string() };
                    assert_eq!(line.printed, expected, "{}", rule.id);
                    slot[0] += 1;
                }
                SheetLineValue::Dice(s) => {
                    assert_eq!(&line.printed, s, "{}", rule.id);
                    assert!(s.contains('d'), "{}: dice stay dice: {s}", rule.id);
                    slot[1] += 1;
                }
                SheetLineValue::Words => {
                    assert_eq!(line.printed, "", "{}", rule.id);
                    slot[2] += 1;
                }
            }
            for (printed, v) in &line.also {
                assert!(!printed.is_empty(), "{}: an `also` value prints ({v:?})", rule.id);
            }
        }
        for (kind, [n, d, w]) in &per_kind {
            eprintln!("kind={kind} number={n} dice={d} words={w}");
        }
        assert_eq!(per_kind.len(), 23, "every kind the converter wrote: {:?}", per_kind.keys().collect::<Vec<_>>());
    }

    /// The held set is a fixpoint: a granted rule joins when its grant's `when` and its own
    /// `applies` include, an effect on a held rule declares a fact another gate reads, and a
    /// waiver drops a rule from the sheet.
    #[test]
    fn held_set_fixpoint_grants_and_effects() {
        let mut package = SheetRulePackage::new();
        let mut a = rule_with_value(SheetValue::Text);
        a.id = "core_rulebook:feat:seed".into();
        a.label = "Seed".into();
        a.grants = vec![Effect::FactDeclare { name: "Trained".into(), value: "true".into() }];
        let mut b = rule_with_value(SheetValue::Number(Expr::Const(2)));
        b.id = "core_rulebook:class_feature:granted".into();
        b.label = "Granted".into();
        b.granted_by = vec![Grant { by: Granter::Rule(a.id.clone()), when: Applies::Compare { lhs: Expr::Level, op: Cmp::Gte, rhs: Expr::Const(3) } }];
        let mut c = rule_with_value(SheetValue::Text);
        c.id = "core_rulebook:class_feature:by_fact".into();
        c.label = "By Fact".into();
        c.granted_by = vec![Grant { by: Granter::Rule(b.id.clone()), when: Applies::Always }];
        c.applies = Applies::Holds { what: Holdable::Fact { name: "Trained".into(), value: "true".into() }, count: 1 };
        let mut d = rule_with_value(SheetValue::Text);
        d.id = "core_rulebook:class_feature:waived".into();
        d.label = "Waived".into();
        d.granted_by = vec![Grant { by: Granter::Rule(a.id.clone()), when: Applies::Always }];
        let mut e = rule_with_value(SheetValue::Text);
        e.id = "core_rulebook:feat:waiver".into();
        e.label = "Waiver".into();
        e.grants = vec![Effect::Waives(d.id.clone())];
        for r in [a, b, c, d, e] {
            package.insert_rule(r);
        }
        package.finish();
        let seed = HeldSeed { feats: vec!["seed".into(), "waiver".into()], ..Default::default() };

        let facts = CharacterFacts { level: 1, ..Default::default() };
        let held = held_set(&package, &seed, &facts);
        assert!(held.holds("core_rulebook:feat:seed"));
        assert!(!held.holds("core_rulebook:class_feature:granted"), "level 1 does not satisfy the grant's `when`");
        assert!(held.declared.contains(&("Trained".into(), "true".into())));
        assert!(held.removed.contains("core_rulebook:class_feature:waived"));

        let facts = CharacterFacts { level: 3, ..Default::default() };
        let held = held_set(&package, &seed, &facts);
        assert!(held.holds("core_rulebook:class_feature:granted"));
        assert!(held.holds("core_rulebook:class_feature:by_fact"), "the fact the seed declared satisfies the gate");
        let lines = render_sheet(&package, &seed, &facts);
        let ids: Vec<&str> = lines.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, vec!["core_rulebook:class_feature:by_fact", "core_rulebook:class_feature:granted", "core_rulebook:feat:seed", "core_rulebook:feat:waiver"], "grouped by kind then label; the waived rule is off the sheet");
        assert_eq!(lines[1].printed, "2");
    }

    /// SD-36 Epic F1 merge-readiness blocker 2 fallout: a rule may gate its OWN `applies` on a
    /// var that the SAME rule is the sole contributor to (real corpus shape: core_rulebook's
    /// "Fighter" class_feature, `CATEGORY:Class`, `DEFINE:Fighter_CFP_Level|0` plus
    /// `BONUS:VAR|Fighter_CFP_Level|FighterLVL`, is gated for its own Weapon Mastery pool grant
    /// on a `.MOD` row reading `PREVARGTEQ:Fighter_CFP_Level,20` -- the SAME record both writes
    /// and reads `Fighter_CFP_Level`). `var()`'s `held.holds(rule_id)` gate on each contribution,
    /// and its `declared_by` gate, are both correct in general (an unrelated character must never
    /// see someone else's contribution to a same-named var) -- but naively applied during the
    /// fixpoint's own `rule.applies` pre-check for a CANDIDATE rule not yet in `held`, they make
    /// this rule's own contribution invisible to its own gate: it can never become held, because
    /// it is not yet held. `held_set` must special-case exactly this -- the candidate's own
    /// not-yet-held contributions count toward evaluating its OWN `applies` clause -- without
    /// letting an unrelated character see them (a character with no levels in the class must
    /// still read 0).
    #[test]
    fn a_rule_may_gate_its_own_applies_on_a_var_only_it_itself_contributes() {
        let mut package = SheetRulePackage::new();
        let mut self_gated = rule_with_value(SheetValue::Text);
        self_gated.id = "core_rulebook:class_feature:self_gated".into();
        self_gated.granted_by = vec![Grant { by: Granter::Class { id: "fighter".into(), at_level: 1 }, when: Applies::Compare { lhs: Expr::ClassLevel("fighter".into()), op: Cmp::Gte, rhs: Expr::Const(1) } }];
        self_gated.applies = Applies::Compare { lhs: Expr::Var("vselfgate".into()), op: Cmp::Gte, rhs: Expr::Const(20) };
        package.insert_rule(self_gated);
        package.insert_var(VarTable {
            var: "vselfgate".into(),
            label: String::new(),
            declared_by: vec!["core_rulebook:class_feature:self_gated".into()],
            contributions: vec![VarContribution {
                rule_id: "core_rulebook:class_feature:self_gated".into(),
                expr: Expr::ClassLevel("fighter".into()),
                bonus_type: None,
                when: Applies::Always,
            }],
            provenance: VarProvenance::default(),
        });
        package.finish();
        let seed = HeldSeed { classes: vec![("fighter".into(), 20)], ..Default::default() };
        let facts = CharacterFacts { level: 20, class_levels: vec![("fighter".into(), 20)], ..Default::default() };
        let held = held_set(&package, &seed, &facts);
        assert!(held.holds("core_rulebook:class_feature:self_gated"), "the rule's own contribution to its own gate's var must count toward evaluating that gate, or a real corpus record (Fighter's Weapon Mastery capstone gate) can never become held");

        // An unrelated character (no fighter levels at all) must still read the var as 0, never
        // borrowing the rule's own contribution when the rule was never reachable in the first
        // place (`granted_by` never satisfied, so it is never a fixpoint candidate at all).
        let seed0 = HeldSeed { classes: vec![("fighter".into(), 0)], ..Default::default() };
        let facts0 = CharacterFacts { level: 1, class_levels: vec![], ..Default::default() };
        let held0 = held_set(&package, &seed0, &facts0);
        assert!(!held0.holds("core_rulebook:class_feature:self_gated"));
    }

    /// The held-set fixpoint reads only the fact-granted rules the character's facts can satisfy: a
    /// fighter is handed the fighter's rules and the always-read ones, never the 500 another class grants
    /// (a scan of every fact-granted rule per round made the import of one file several times slower).
    #[test]
    fn the_fixpoint_reads_only_the_fact_granted_rules_the_characters_facts_can_meet() {
        let mut package = SheetRulePackage::new();
        let granted = |id: &str, by: Vec<Granter>| {
            let mut rule = rule_with_value(SheetValue::Text);
            rule.id = id.into();
            rule.granted_by = by.into_iter().map(|by| Grant { by, when: Applies::Always }).collect();
            rule
        };
        package.insert_rule(granted("core_rulebook:class_feature:fighter_one", vec![Granter::Class { id: "fighter".into(), at_level: 1 }]));
        package.insert_rule(granted("core_rulebook:class_feature:fighter_five", vec![Granter::Class { id: "fighter".into(), at_level: 5 }]));
        for n in 0..500 {
            package.insert_rule(granted(&format!("core_rulebook:class_feature:wizard_{n}"), vec![Granter::Class { id: "wizard".into(), at_level: 1 }]));
        }
        package.insert_rule(granted("core_rulebook:race_trait:elf_one", vec![Granter::Race("Elf".into())]));
        package.insert_rule(granted("core_rulebook:class_feature:by_rule_too", vec![Granter::Rule("core_rulebook:feat:x".into()), Granter::Deity("core_rulebook:deity:y".into())]));
        package.finish();
        let classes = vec![("fighter".to_string(), 3)];
        let facts = CharacterFacts { level: 3, class_levels: classes.clone(), race: Some("human".into()), ..Default::default() };
        let handed: BTreeSet<&str> = package.fact_granted.candidates(&classes, &facts).map(String::as_str).collect();
        assert_eq!(handed, BTreeSet::from(["core_rulebook:class_feature:fighter_five", "core_rulebook:class_feature:fighter_one"]));
        let elf = CharacterFacts { race: Some("elf".into()), ..facts.clone() };
        assert!(package.fact_granted.candidates(&classes, &elf).any(|id| id == "core_rulebook:race_trait:elf_one"));
        let held = held_set(&package, &HeldSeed { classes: classes.clone(), ..Default::default() }, &facts);
        assert!(held.holds("core_rulebook:class_feature:fighter_one") && !held.holds("core_rulebook:class_feature:fighter_five"));
        assert!(!held.holds("core_rulebook:class_feature:wizard_0"));
    }

    /// A rule granted by a fact and by a rule is read only when one of them can grant it: through the fact's
    /// list, through the held granter's grants, or through a granter the character only counts as holding.
    /// Read for every character, it was one of the fact-granted rules each held set's every round looked at.
    #[test]
    fn a_rule_a_fact_and_a_rule_grant_is_read_only_when_one_of_them_can_grant_it() {
        let mut package = SheetRulePackage::new();
        let rule = |id: &str, by: Vec<Granter>, grants: Vec<Effect>| {
            let mut rule = rule_with_value(SheetValue::Text);
            rule.id = id.into();
            rule.granted_by = by.into_iter().map(|by| Grant { by, when: Applies::Always }).collect();
            rule.grants = grants;
            rule
        };
        let both = "core_rulebook:class_feature:by_rule_too";
        package.insert_rule(rule(both, vec![Granter::Rule("core_rulebook:feat:x".into()), Granter::Deity("core_rulebook:deity:y".into())], vec![]));
        package.insert_rule(rule("core_rulebook:feat:x", vec![], vec![]));
        package.insert_rule(rule("core_rulebook:feat:serves_as_x", vec![], vec![Effect::CountsAs(CountsAs::Rule("core_rulebook:feat:x".into()))]));
        package.finish();
        let facts = CharacterFacts { level: 1, race: Some("human".into()), ..Default::default() };
        assert!(package.fact_granted.candidates(&[], &facts).all(|id| id != both), "not read for a character neither can grant it to");
        assert!(!held_set(&package, &HeldSeed::default(), &facts).holds(both));
        let with_deity = CharacterFacts { deity: Some("core_rulebook:deity:y".into()), ..facts.clone() };
        assert!(held_set(&package, &HeldSeed::default(), &with_deity).holds(both), "the deity grants it");
        let feat = |feat: &str| HeldSeed { feats: vec![feat.into()], ..Default::default() };
        assert!(held_set(&package, &feat("x"), &facts).holds(both), "the held feat grants it");
        assert!(held_set(&package, &feat("serves_as_x"), &facts).holds(both), "a feat that counts as the granter grants it");
    }

    /// An option gated "taken < 1" on a var ANOTHER rule declares, to which the option only
    /// contributes +1 (real shape: a drone mod whose gate reads a "greater taken" var the default
    /// ability declares). While the option is tested before it is held, its own +1 must not count:
    /// the gate reads the character before the pick (0 < 1), so the option is offered and held.
    #[test]
    fn a_candidate_option_does_not_count_its_own_contribution_to_a_var_it_does_not_declare() {
        let mut package = SheetRulePackage::new();
        let mut declarer = rule_with_value(SheetValue::Text);
        declarer.id = "core_rulebook:class_feature:declarer".into();
        declarer.granted_by = vec![Grant { by: Granter::Class { id: "fighter".into(), at_level: 1 }, when: Applies::Always }];
        declarer.offers = Some(Choice { id: "core_rulebook:class_feature:declarer".into(), count: Expr::Const(1), from: OptionSet::Rules { pool: "special_ability".into(), tags: vec![], requires: Applies::Always } });
        package.insert_rule(declarer);
        let mut option = rule_with_value(SheetValue::Text);
        option.id = "core_rulebook:class_feature:taken_once".into();
        option.applies = Applies::Compare { lhs: Expr::Var("vtaken".into()), op: Cmp::Lt, rhs: Expr::Const(1) };
        package.insert_rule(option);
        package.insert_var(VarTable {
            var: "vtaken".into(),
            label: String::new(),
            declared_by: vec!["core_rulebook:class_feature:declarer".into()],
            contributions: vec![VarContribution { rule_id: "core_rulebook:class_feature:taken_once".into(), expr: Expr::Const(1), bonus_type: None, when: Applies::Always }],
            provenance: VarProvenance::default(),
        });
        package.finish();
        let seed = HeldSeed { classes: vec![("fighter".into(), 1)], ..Default::default() };
        let mut facts = CharacterFacts { level: 1, class_levels: vec![("fighter".into(), 1)], ..Default::default() };
        let held = held_set(&package, &seed, &facts);
        let chooser = package.rule("core_rulebook:class_feature:declarer").unwrap();
        let option = package.rule("core_rulebook:class_feature:taken_once").unwrap();
        assert!(offer_option_includes(&package, &held, &facts, chooser, option), "the option's own +1 to a var it does not declare counted toward its own gate (1 < 1)");
        facts.choices.insert("core_rulebook:class_feature:declarer".into(), vec![("core_rulebook:class_feature:taken_once".into(), "Taken once".into())]);
        let held = held_set(&package, &seed, &facts);
        assert!(held.holds("core_rulebook:class_feature:taken_once"), "the picked option is held");
    }

    /// The same shape once the option is held: re-checked for its slot (the save, a change of the
    /// pick), the option reads the character before its pick, so it stays offered (0 < 1, not 1 < 1).
    #[test]
    fn a_held_option_stays_offered_by_its_gate_read_before_its_pick() {
        let mut package = SheetRulePackage::new();
        let mut declarer = rule_with_value(SheetValue::Text);
        declarer.id = "core_rulebook:class_feature:declarer".into();
        declarer.granted_by = vec![Grant { by: Granter::Class { id: "fighter".into(), at_level: 1 }, when: Applies::Always }];
        declarer.offers = Some(Choice { id: "core_rulebook:class_feature:declarer".into(), count: Expr::Const(1), from: OptionSet::Rules { pool: "special_ability".into(), tags: vec![], requires: Applies::Always } });
        package.insert_rule(declarer);
        let mut option = rule_with_value(SheetValue::Text);
        option.id = "core_rulebook:class_feature:taken_once".into();
        option.applies = Applies::Compare { lhs: Expr::Var("vtaken".into()), op: Cmp::Lt, rhs: Expr::Const(1) };
        package.insert_rule(option);
        package.insert_var(VarTable {
            var: "vtaken".into(),
            label: String::new(),
            declared_by: vec!["core_rulebook:class_feature:declarer".into()],
            contributions: vec![VarContribution { rule_id: "core_rulebook:class_feature:taken_once".into(), expr: Expr::Const(1), bonus_type: None, when: Applies::Always }],
            provenance: VarProvenance::default(),
        });
        package.finish();
        let seed = HeldSeed { classes: vec![("fighter".into(), 1)], ..Default::default() };
        let mut facts = CharacterFacts { level: 1, class_levels: vec![("fighter".into(), 1)], ..Default::default() };
        facts.choices.insert("core_rulebook:class_feature:declarer".into(), vec![("core_rulebook:class_feature:taken_once".into(), "Taken once".into())]);
        let held = held_set(&package, &seed, &facts);
        assert!(held.holds("core_rulebook:class_feature:taken_once"), "the picked option is held");
        let chooser = package.rule("core_rulebook:class_feature:declarer").unwrap();
        let option = package.rule("core_rulebook:class_feature:taken_once").unwrap();
        assert!(offer_option_includes(&package, &held, &facts, chooser, option), "the held option's own +1 closed its own slot (1 < 1)");
    }

    /// SD-36 Epic F1 merge-readiness blocker 3: two DIFFERENT rule ids that are both held and
    /// both `print: true` can render the exact same visible line (real corpus shape: PF1 writes
    /// some class features' rule text ONCE, class-agnostic, and a class-scoped record explicitly
    /// grants it as a "counts as" alias -- `core_rulebook:class_feature:wild_empathy`'s own
    /// `granted_by` lists `core_rulebook:class_feature:druid_wild_empathy` and
    /// `ranger_wild_empathy` by name; both the bare and the class-scoped record are held and
    /// printed once Druid's own Wild Empathy is granted, and both carry the identical
    /// `kind`/`label`/`printed`/`condition`). `held.rules` is keyed by rule id, so this can never
    /// be a legitimately-repeated same-id line (a real repeat count folds into ONE line's own
    /// value via `HeldCount`, never N separate identical lines) -- any second rule id producing
    /// byte-identical visible content is a pure display artifact and `render_sheet` must keep
    /// only the first (by its own existing kind/label/id sort order), never print it twice.
    #[test]
    fn render_sheet_folds_two_different_rule_ids_with_identical_visible_content_into_one_line() {
        let mut package = SheetRulePackage::new();
        let mut bare = rule_with_value(SheetValue::Text);
        bare.id = "core_rulebook:class_feature:wild_empathy".into();
        bare.label = "Wild Empathy".into();
        bare.granted_by = vec![Grant { by: Granter::Rule("core_rulebook:class_feature:druid_wild_empathy".into()), when: Applies::Always }];
        let mut scoped = rule_with_value(SheetValue::Text);
        scoped.id = "core_rulebook:class_feature:druid_wild_empathy".into();
        scoped.label = "Wild Empathy".into();
        for r in [bare, scoped] {
            package.insert_rule(r);
        }
        package.finish();
        let seed = HeldSeed { rule_ids: vec!["core_rulebook:class_feature:druid_wild_empathy".into()], ..Default::default() };
        let facts = CharacterFacts::default();
        let held = held_set(&package, &seed, &facts);
        assert!(held.holds("core_rulebook:class_feature:wild_empathy"), "the bare record's own granted_by makes it held whenever its class-scoped alias is");
        assert!(held.holds("core_rulebook:class_feature:druid_wild_empathy"));
        let lines = render_sheet(&package, &seed, &facts);
        let wild_empathy_lines: Vec<&SheetLine> = lines.iter().filter(|l| l.label == "Wild Empathy").collect();
        assert_eq!(wild_empathy_lines.len(), 1, "two rule ids, byte-identical visible content: exactly one line on the sheet, not a duplicate: {:?}", wild_empathy_lines.iter().map(|l| &l.id).collect::<Vec<_>>());
    }

    /// SD-36 Epic F1b R2 (review finding 2): `held_set`'s facet-to-rule join now goes through
    /// `sheet_line_join::rule_for_explanation`. A facet that joins holds and prints its rule
    /// exactly once; a facet that cannot join mechanically (`knockout_dc` has no rule
    /// `brawler_knockout_dc`) does NOT fall back to the class's own PRINCIPAL rule
    /// (`advanced_class_guide:class_feature:brawler`, kept unheld here on purpose) the way the
    /// old naive tail-walk used to -- and, critically, failing to join never disturbs a
    /// DIFFERENT rule this build holds through an unrelated path (the seeded feat here): an
    /// unjoinable facet is reported by the population scan, never silently dropping or removing
    /// another line.
    #[test]
    fn an_unjoinable_facet_never_falls_back_to_the_class_principal_and_never_disturbs_other_held_rules() {
        let mut package = SheetRulePackage::new();
        let mut principal = rule_with_value(SheetValue::Text);
        principal.id = "advanced_class_guide:class_feature:brawler".into();
        let mut knockout = rule_with_value(SheetValue::Text);
        knockout.id = "advanced_class_guide:class_feature:brawler_knockout".into();
        let mut unrelated = rule_with_value(SheetValue::Text);
        unrelated.id = "core_rulebook:feat:acrobatic".into();
        for r in [principal, knockout, unrelated] {
            package.insert_rule(r);
        }
        package.finish();
        let seed = HeldSeed {
            classes: vec![("brawler".into(), 1)],
            feats: vec!["acrobatic".into()],
            // The unjoinable facet: no rule in this package shares `brawler` PLUS this
            // facet's own next word ("unrelated") -- must join to nothing, never to the
            // `brawler` principal above, and never to `brawler_knockout` (a real stem match
            // for a DIFFERENT facet, see the sibling test below, but not this one).
            class_features: vec![("brawler".into(), "class_feature.acg.brawler.unrelated_thing".into())],
            ..Default::default()
        };
        let facts = CharacterFacts::default();
        let held = held_set(&package, &seed, &facts);
        assert!(!held.holds("advanced_class_guide:class_feature:brawler"), "the class principal is never a fallback for an unjoined facet");
        assert!(!held.holds("advanced_class_guide:class_feature:brawler_knockout"), "an unrelated real rule is not a fallback either");
        assert!(held.holds("core_rulebook:feat:acrobatic"), "an unjoinable facet must not disturb a rule held through an unrelated path");
        let lines = render_sheet(&package, &seed, &facts);
        let ids: Vec<&str> = lines.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, vec!["core_rulebook:feat:acrobatic"], "only the unrelated rule prints; the unjoinable facet contributes no line of its own here (the bespoke explanation, not this join, is what still shows its number)");
    }

    /// SD-36 Epic F1c merge-readiness blocker 1: a line gated on a fact the character record
    /// does not carry (`CharacterFacts::from_character`'s own doc: alignment, deity, gender,
    /// age category, languages, class skills) is UNDECIDED, not failed. On the
    /// sheet it prints with its condition in words -- never silently dropped as if the
    /// character had been checked and found not to qualify. A gate over a fact the record
    /// DOES carry (a movement speed, a held feat) is still decided and still drops the line;
    /// the negation of an undecided leaf is undecided too.
    #[test]
    fn a_line_gated_on_an_uncarried_fact_prints_with_its_condition_never_drops() {
        let mut package = SheetRulePackage::new();
        let principal = |id: &str| {
            let mut r = rule_with_value(SheetValue::Text);
            r.id = id.into();
            r.label = "Probe".into();
            r
        };
        let sibling = |id: &str, n: i32, applies: Applies| {
            let mut r = rule_with_value(SheetValue::Number(Expr::Const(n)));
            r.id = id.into();
            r.label = "Probe".into();
            r.applies = applies;
            r
        };
        let class_skill = Applies::All(vec![
            Applies::Holds { what: Holdable::ClassSkill("climb".into()), count: 1 },
            Applies::Compare { lhs: Expr::SkillRanks("climb".into()), op: Cmp::Gte, rhs: Expr::Const(1) },
        ]);
        let alignment = Applies::Holds { what: Holdable::Alignment(vec!["LG".into()]), count: 1 };
        for r in [
            principal("core_rulebook:skill:climb"),
            sibling("core_rulebook:skill:climb#bonus0", 3, class_skill),
            sibling("core_rulebook:skill:climb#bonus1", 8, Applies::Holds { what: Holdable::Movement { mode: "Climb".into(), min: 1 }, count: 1 }),
            principal("core_rulebook:class:paladin"),
            sibling("core_rulebook:class:paladin#bonus0", 1, alignment.clone()),
            sibling("core_rulebook:class:paladin#bonus1", 2, Applies::Not(Box::new(alignment))),
        ] {
            package.insert_rule(r);
        }
        package.finish();
        let seed = HeldSeed {
            skills: vec!["climb".into()],
            rule_ids: vec![
                "core_rulebook:skill:climb#bonus0".into(),
                "core_rulebook:skill:climb#bonus1".into(),
                "core_rulebook:class:paladin".into(),
                "core_rulebook:class:paladin#bonus0".into(),
                "core_rulebook:class:paladin#bonus1".into(),
            ],
            ..Default::default()
        };
        let mut facts = CharacterFacts { level: 1, ..Default::default() };
        facts.skill_ranks.insert("climb".into(), 1);
        let lines = render_sheet(&package, &seed, &facts);
        let line = |id: &str| lines.iter().find(|l| l.id == id);

        let climb = line("core_rulebook:skill:climb#bonus0").expect("the class-skill line prints: the record carries no class-skill list");
        assert_eq!(climb.printed, "3");
        assert!(climb.condition.as_deref().is_some_and(|c| c.contains("class skill")), "{:?}", climb.condition);
        assert!(line("core_rulebook:skill:climb#bonus1").is_none(), "a climb speed is a carried fact: decided, and this character has none");

        let lg = line("core_rulebook:class:paladin#bonus0").expect("the alignment-gated line prints with its condition");
        assert!(lg.condition.as_deref().is_some_and(|c| c.contains("LG")), "{:?}", lg.condition);
        let not_lg = line("core_rulebook:class:paladin#bonus1").expect("the negated undecided gate is undecided too");
        assert!(not_lg.condition.as_deref().is_some_and(|c| c.starts_with("not ") && c.contains("LG")), "{:?}", not_lg.condition);

        // Once the record DOES carry the fact, the gate decides it: no condition, and a
        // failing gate drops the line.
        facts.alignment = Some("CG".into());
        facts.class_skills.insert("climb".into());
        let lines = render_sheet(&package, &seed, &facts);
        let line = |id: &str| lines.iter().find(|l| l.id == id);
        assert_eq!(line("core_rulebook:skill:climb#bonus0").map(|l| l.condition.clone()), Some(None));
        assert!(line("core_rulebook:class:paladin#bonus0").is_none(), "CG is decided: not LG");
        assert_eq!(line("core_rulebook:class:paladin#bonus1").map(|l| l.condition.clone()), Some(None));
    }

    /// A deity-alignment gate (a cleric's aura grants Aura of Good on `Holds DeityAlignment
    /// [LG,NG,CG]`) reads the alignment the recorded deity's record declares: a good deity's
    /// cleric holds the granted rule, an evil deity's does not. With no deity recorded the leaf
    /// stays undecided on a printed line.
    #[test]
    fn a_deity_alignment_gate_reads_the_recorded_deitys_declared_alignment() {
        let mut package = SheetRulePackage::new();
        let deity = |id: &str, alignment: &str| {
            let mut r = rule_with_value(SheetValue::Text);
            r.id = id.into();
            r.label = "Deity".into();
            r.print = false;
            r.grants = vec![Effect::FactDeclare { name: DEITY_ALIGNMENT_FACT.into(), value: alignment.into() }];
            r
        };
        let good_deity = Applies::Holds { what: Holdable::DeityAlignment(vec!["LG".into(), "NG".into(), "CG".into()]), count: 1 };
        let mut source = rule_with_value(SheetValue::Text);
        source.id = "core_rulebook:class_feature:probe_aura".into();
        let mut aura = rule_with_value(SheetValue::Text);
        aura.id = "core_rulebook:class_feature:probe_aura_of_good".into();
        aura.granted_by = vec![Grant { by: Granter::Rule(source.id.clone()), when: good_deity.clone() }];
        let mut line = rule_with_value(SheetValue::Number(Expr::Const(1)));
        line.id = "core_rulebook:class_feature:probe_aura#bonus0".into();
        line.applies = good_deity;
        for r in [deity("core_rulebook:deity:sarenrae", "NG"), deity("core_rulebook:deity:asmodeus", "LE"), source, aura, line] {
            package.insert_rule(r);
        }
        package.finish();
        let seed = HeldSeed { rule_ids: vec!["core_rulebook:class_feature:probe_aura".into(), "core_rulebook:class_feature:probe_aura#bonus0".into()], ..Default::default() };
        let facts_of = |deity: Option<&str>| {
            let mut facts = CharacterFacts { level: 1, ..Default::default() };
            if let Some(deity) = deity {
                facts.record_pick(crate::rules_core::pilot_compute::CHARACTER_DEITY_CHOICE_ID, &format!("deity:{deity}"));
            }
            facts
        };
        let holds = |deity| held_set(&package, &seed, &facts_of(deity)).holds("core_rulebook:class_feature:probe_aura_of_good");
        assert!(holds(Some("sarenrae")), "Sarenrae's record declares NG: the grant holds");
        assert!(!holds(Some("asmodeus")), "Asmodeus's record declares LE: it does not");
        assert!(!holds(None), "no deity recorded: not held");
        let printed = |deity| render_sheet(&package, &seed, &facts_of(deity)).into_iter().find(|l| l.id == "core_rulebook:class_feature:probe_aura#bonus0");
        assert_eq!(printed(Some("sarenrae")).map(|l| l.condition), Some(None), "decided: no condition");
        assert!(printed(Some("asmodeus")).is_none(), "decided against: the line drops");
        assert!(printed(None).expect("undecided: the line prints").condition.is_some());
    }

    /// A good cleric of a good deity holds the converted Aura of Good: the cleric's aura grants
    /// it on `Holds DeityAlignment [LG,NG,CG]`, and the deity's record declares its alignment
    /// (PCGen's `ALIGN:` on the deity row). A cleric of an evil deity does not hold it.
    #[test]
    fn a_good_cleric_of_a_good_deity_holds_aura_of_good() {
        use crate::rules_core::pilot_compute::CHARACTER_DEITY_CHOICE_ID;
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("real data/sheet_rules loads");
        let seed = HeldSeed { classes: vec![("cleric".into(), 1)], ..HeldSeed::default() };
        let held_of = |deity: &str, alignment: &str| {
            let mut facts = CharacterFacts { level: 1, class_levels: vec![("cleric".into(), 1)], alignment: Some(alignment.into()), ..CharacterFacts::default() };
            facts.record_pick(CHARACTER_DEITY_CHOICE_ID, &format!("deity:{deity}"));
            held_set(package, &seed, &facts).holds("core_rulebook:class_feature:aura_of_good")
        };
        assert!(held_of("sarenrae", "NG"), "Sarenrae is NG: her cleric holds Aura of Good");
        assert!(!held_of("asmodeus", "LE"), "Asmodeus is LE: his cleric does not");
    }

    /// The cleric's Channel Energy pick saved with its value in words (`Channel Positive Energy`,
    /// as an imported or a parameter pick records it) holds the member the words name, once the
    /// member's own gate (a non-evil cleric of a non-evil deity) decides.
    #[test]
    fn a_channel_energy_pick_named_in_words_holds_the_member_it_names() {
        use crate::rules_core::pilot_compute::CHARACTER_DEITY_CHOICE_ID;
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("real data/sheet_rules loads");
        let seed = HeldSeed { classes: vec![("cleric".into(), 1)], ..HeldSeed::default() };
        let held_of = |deity: &str, alignment: &str, value: &str| {
            let mut facts = CharacterFacts { level: 1, class_levels: vec![("cleric".into(), 1)], alignment: Some(alignment.into()), ..CharacterFacts::default() };
            facts.record_pick(CHARACTER_DEITY_CHOICE_ID, &format!("deity:{deity}"));
            facts.record_pick("core_rulebook:class_feature:cleric_channel_energy", value);
            let held = held_set(package, &seed, &facts);
            ["positive", "negative"].map(|kind| held.holds(&format!("core_rulebook:class_feature:cleric_channel_{kind}_energy")))
        };
        assert_eq!(held_of("sarenrae", "NG", "Channel Positive Energy"), [true, false], "a good cleric of Sarenrae channels positive energy");
        assert_eq!(held_of("asmodeus", "LE", "Channel Positive Energy"), [false, false], "an evil cleric cannot channel positive energy");
        assert_eq!(held_of("asmodeus", "LE", "Channel Negative Energy"), [false, true], "the other member is named by its own words");
    }

    /// A witch who holds the minor hex Evil Eye holds its `Ability Focus` option (the hex grants
    /// it), so the Ability Focus feat's own prerequisite (hold an `Ability Focus` ability) and its
    /// choice both take the hex; a witch without the hex does not hold the option.
    #[test]
    fn a_witch_holding_a_minor_hex_may_take_ability_focus_on_it() {
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("real data/sheet_rules loads");
        let hex = "advanced_players_guide:class_feature:witch_hex_evil_eye";
        let option = "advanced_players_guide:pool_option:ability_focus_witch_hex_evil_eye";
        let feat = package.rule("bestiary:feat:ability_focus").expect("the feat is in the package");
        let facts = CharacterFacts { level: 1, class_levels: vec![("witch".into(), 1)], ..CharacterFacts::default() };
        let held_with = |rule_ids: Vec<RuleId>| held_set(package, &HeldSeed { classes: vec![("witch".into(), 1)], rule_ids, ..HeldSeed::default() }, &facts);
        let held = held_with(vec![hex.into()]);
        assert!(held.holds(option), "the hex grants its Ability Focus option");
        let ev = Evaluator::new(package, &held, &facts, EvalContext::default()).evaluating(&feat.id);
        assert!(ev.applies(&feat.applies).includes(), "the feat's prerequisite is met by the hex's option");
        assert!(offer_option_includes(package, &held, &facts, feat, package.rule(option).expect("the option is a rule")), "the feat's choice takes the hex");
        let lacked = package.rule("advanced_players_guide:pool_option:ability_focus_witch_hex_misfortune").expect("another hex's option is a rule");
        assert!(!offer_option_includes(package, &held, &facts, feat, lacked), "the feat's choice (PC: held abilities only) leaves out a hex she lacks");
        assert!(!held_with(Vec::new()).holds(option), "no hex, no option");
    }

    /// The sorcerer's bloodline choice (`!PC`: only a bloodline the character does not hold) keeps
    /// the character's own recorded pick and leaves out a bloodline she holds through another grant.
    #[test]
    fn a_bloodline_choice_leaves_out_a_bloodline_held_elsewhere_and_keeps_its_own_pick() {
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("real data/sheet_rules loads");
        let chooser = package.rule("core_rulebook:class_feature:sorcerer_standard_bloodline_selection").expect("the chooser is in the package");
        let arcane = "core_rulebook:pool_option:sorcerer_bloodline_arcane_bloodline";
        let abyssal = package.rule("core_rulebook:pool_option:sorcerer_bloodline_abyssal_bloodline").expect("another bloodline is a rule");
        let mut facts = CharacterFacts { level: 1, class_levels: vec![("sorcerer".into(), 1)], ..CharacterFacts::default() };
        facts.record_pick(&chooser.id, arcane);
        let held_with = |extra: &[&str]| {
            let mut rule_ids: Vec<RuleId> = vec!["core_rulebook:class_feature:sorcerer_standard_bloodline".into(), chooser.id.clone()];
            rule_ids.extend(extra.iter().map(|id| id.to_string()));
            held_set(package, &HeldSeed { classes: vec![("sorcerer".into(), 1)], rule_ids, ..HeldSeed::default() }, &facts)
        };
        let held = held_with(&[]);
        assert!(held.holds(arcane), "the recorded pick is held through the choice");
        assert!(offer_option_includes(package, &held, &facts, chooser, package.rule(arcane).expect("the pick is a rule")), "the choice keeps its own pick");
        assert!(offer_option_includes(package, &held, &facts, chooser, abyssal), "a bloodline she does not hold is offered");
        let held = held_with(&[&abyssal.id]);
        assert!(held.holds(&abyssal.id));
        assert!(!offer_option_includes(package, &held, &facts, chooser, abyssal), "a bloodline held through another grant is left out");
        assert!(offer_option_includes(package, &held, &facts, chooser, package.rule(arcane).expect("the pick is a rule")), "the own pick stays offered");
    }

    /// A held record whose own offer is a list of languages (Guileful Polyglot, `CHOOSE:LANG`) prints the
    /// languages its picks name after its label, sorted, as the sheet names the choice; with no pick, the label alone.
    #[test]
    fn a_language_choice_line_prints_the_languages_picked() {
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("real data/sheet_rules loads");
        let record = "advanced_players_guide:class_feature:guileful_polyglot_language_selection";
        let seed = HeldSeed { classes: vec![("rogue".into(), 6)], rule_ids: vec![record.into(), record.into()], ..HeldSeed::default() };
        let label_of = |picks: &[&str]| {
            let mut facts = CharacterFacts { level: 6, class_levels: vec![("rogue".into(), 6)], ..CharacterFacts::default() };
            for language in picks {
                facts.record_pick(record, language);
            }
            render_sheet(package, &seed, &facts).into_iter().find(|line| line.id == record).map(|line| line.label)
        };
        assert_eq!(label_of(&["Hallit", "Aklo"]).as_deref(), Some("Guileful Polyglot (Aklo, Hallit)"));
        assert_eq!(label_of(&[]).as_deref(), Some("Guileful Polyglot"));
    }

    /// A race alternate favored class bonus taken on the Favored Class sub-tab is held, once per level spent
    /// on it, and its sheet line names how many times (`Bonus Energy Resistance (2x)`), as PCGen prints a
    /// stacking ability; the Core Rulebook's +1 hit point and +1 skill rank picks are counted by the sheet's
    /// totals (`favored_class_bonus_taken`), not held as records.
    #[test]
    fn a_favored_class_race_alternate_is_held_per_level_and_prints_its_count() {
        use crate::rules_core::ability_budget::{FAVORED_BONUS_POOL, FAVORED_CLASS_CHOICE_ID, FAVORED_HIT_POINT};
        use crate::rules_core::character_input::{AbilitySelection, SelectedChoice};
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("real data/sheet_rules loads");
        let record = "advanced_players_guide:race_trait:favored_class_bonus_energy_resistance_paladin";
        let mut input = crate::rules_core::class_seeds::input_for(&crate::rules_core::class_census::load_sweep_fixture().expect("census fixture"), "paladin", 6);
        input.chosen.race_id = "race:human".to_owned();
        input.chosen.selected_choices.push(SelectedChoice { choice_set_id: FAVORED_CLASS_CHOICE_ID.to_owned(), selection_id: "class:paladin".to_owned() });
        let pick = |record_key: &str, level: u8| AbilitySelection { subtab: "favored_class".to_owned(), pool: FAVORED_BONUS_POOL.to_owned(), record_key: record_key.to_owned(), level, target: None };
        let label_with = |picks: Vec<AbilitySelection>| {
            let mut input = input.clone();
            input.chosen.ability_selections = picks;
            let base = crate::rules_core::pilot_compute::compute_pilot_base_chassis(&input);
            let seed = HeldSeed::from_character(&input, &base);
            assert!(!seed.rule_ids.iter().any(|id| id == FAVORED_HIT_POINT), "{:?}", seed.rule_ids);
            render_sheet(package, &seed, &CharacterFacts::from_character(&input, &base)).into_iter().find(|line| line.id == record).map(|line| line.label)
        };
        assert_eq!(package.rule(record).map(|rule| rule.pool.as_str()), Some("special_ability"), "PCGen lists it among the special abilities");
        assert_eq!(label_with(vec![pick(FAVORED_HIT_POINT, 1)]), None, "not taken, not printed");
        assert_eq!(label_with(vec![pick(record, 1)]).as_deref(), Some("Bonus Energy Resistance"));
        assert_eq!(label_with(vec![pick(FAVORED_HIT_POINT, 1), pick(record, 2), pick(record, 3)]).as_deref(), Some("Bonus Energy Resistance (2x)"));
    }

    /// The character's alignment is a row of the record (`character.alignment`, its two-letter
    /// code, kept equal to the bio by the store): the facts carry it, so an alignment gate decides.
    #[test]
    fn the_recorded_alignment_row_is_the_characters_alignment_fact() {
        use crate::rules_core::character_input::{load_character_input_fixture, SelectedChoice};
        let mut input = load_character_input_fixture(include_str!("../../tests/fixtures/rules_core/pf1_human_fighter_level1_ge06_deterministic_input.txt"))
            .character_input
            .expect("valid fixture");
        assert_eq!(CharacterFacts::from_record(&input).alignment, None);
        input.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: crate::rules_core::pilot_compute::CHARACTER_ALIGNMENT_CHOICE_ID.to_owned(),
            selection_id: "alignment:NG".to_owned(),
        });
        assert_eq!(CharacterFacts::from_record(&input).alignment.as_deref(), Some("NG"));
    }

    /// SD-36 Epic F1c merge-readiness blocker 1, second half: the converter's line split (D2)
    /// copies a record's own `applies` -- a prestige class's entry requirements, a feat's
    /// prerequisites -- onto every sibling it splits off. That copy is the principal's holding
    /// condition, settled by the principal being held (tranche/16 never re-checked it on the
    /// principal line), so it never drops a line: a fighter 6 / duelist 1 who lacks Dodge still
    /// prints "Duelist +1" (base attack). A term the sibling adds beyond the copy still decides
    /// the line, and a `Situational` term of the copy still prints as the line's condition.
    #[test]
    fn a_sibling_line_is_gated_by_its_own_terms_not_its_principals_holding_condition() {
        let mut package = SheetRulePackage::new();
        let entry = vec![
            Applies::Holds { what: Holdable::Rule("core_rulebook:feat:dodge".into()), count: 1 },
            Applies::Compare { lhs: Expr::ClassLevel("duelist".into()), op: Cmp::Lte, rhs: Expr::Const(10) },
        ];
        let rule = |id: &str, value: SheetValue, applies: Applies| {
            let mut r = rule_with_value(value);
            r.id = id.into();
            r.label = id.rsplit(':').next().unwrap().into();
            r.applies = applies;
            r
        };
        let mut with = entry.clone();
        with.push(Applies::Compare { lhs: Expr::Const(0), op: Cmp::Gte, rhs: Expr::Const(1) });
        let active = Applies::Situational { text: "when active".into() };
        let raging = vec![active.clone(), Applies::Holds { what: Holdable::Rule("core_rulebook:feat:dodge".into()), count: 1 }];
        for r in [
            rule("core_rulebook:class:duelist", SheetValue::Text, Applies::All(entry.clone())),
            rule("core_rulebook:class:duelist#bonus0", SheetValue::Number(Expr::Const(1)), Applies::All(entry.clone())),
            rule("core_rulebook:class:duelist#bonus1", SheetValue::Number(Expr::Const(2)), Applies::All(with)),
            rule("core_rulebook:class_feature:rage", SheetValue::Text, Applies::All(raging.clone())),
            rule("core_rulebook:class_feature:rage#bonus0", SheetValue::Number(Expr::Const(3)), Applies::All(raging)),
        ] {
            package.insert_rule(r);
        }
        package.finish();
        let seed = HeldSeed {
            rule_ids: ["core_rulebook:class:duelist", "core_rulebook:class:duelist#bonus0", "core_rulebook:class:duelist#bonus1", "core_rulebook:class_feature:rage", "core_rulebook:class_feature:rage#bonus0"]
                .map(String::from)
                .to_vec(),
            ..Default::default()
        };
        let facts = CharacterFacts { level: 7, class_levels: vec![("fighter".into(), 6), ("duelist".into(), 1)], ..Default::default() };
        let lines = render_sheet(&package, &seed, &facts);
        let line = |id: &str| lines.iter().find(|l| l.id == id);
        let bab = line("core_rulebook:class:duelist#bonus0").expect("the entry requirements copied onto the line never drop it");
        assert_eq!((bab.printed.as_str(), bab.condition.as_deref()), ("1", None));
        assert!(line("core_rulebook:class:duelist#bonus1").is_none(), "the line's own extra term still decides it");
        let rage = line("core_rulebook:class_feature:rage#bonus0").expect("prints");
        assert_eq!(rage.condition.as_deref(), Some("when active"), "a Situational term of the copy stays the line's condition");
    }

    /// A record held through a grant that holds only while a count stays low (`Not(Holds tag 2)`: the
    /// separate panache points line, which leaves once grit and panache are both held) leaves the set
    /// when a later round of the fixpoint brings the second tagged record in. Here panache is seeded
    /// and grit arrives one round later, through the record that grants it.
    #[test]
    fn a_record_held_while_a_count_is_low_leaves_once_a_later_round_raises_the_count() {
        let mut package = SheetRulePackage::new();
        let shared = |id: &str| {
            let mut r = rule_with_value(SheetValue::Text);
            r.id = format!("book:class_feature:{id}");
            r.tags = vec!["GritShared".into()];
            r
        };
        let two = Applies::Holds { what: Holdable::RuleTag { pool: "special_ability".into(), tag: "GritShared".into() }, count: 2 };
        let mut gunslinger = rule_with_value(SheetValue::Text);
        gunslinger.id = "book:class_feature:gunslinger".into();
        let mut grit = shared("grit");
        grit.granted_by = vec![Grant { by: Granter::Rule(gunslinger.id.clone()), when: Applies::Always }];
        let panache = shared("panache");
        let mut points = rule_with_value(SheetValue::Number(Expr::Const(6)));
        points.id = "book:class_feature:panache_points".into();
        points.granted_by = vec![Grant { by: Granter::Rule(panache.id.clone()), when: Applies::Not(Box::new(two.clone())) }];
        let mut combined = rule_with_value(SheetValue::Number(Expr::Const(6)));
        combined.id = "book:class_feature:combined".into();
        combined.granted_by = vec![Grant { by: Granter::Rule(panache.id.clone()), when: two }];
        for r in [gunslinger, grit, panache, points, combined] {
            package.insert_rule(r);
        }
        package.finish();
        let held = |ids: &[&str]| {
            let seed = HeldSeed { rule_ids: ids.iter().map(|id| format!("book:class_feature:{id}")).collect(), ..Default::default() };
            let set = held_set(&package, &seed, &CharacterFacts { level: 11, ..Default::default() });
            ["panache_points", "combined"].map(|id| set.holds(&format!("book:class_feature:{id}")))
        };
        assert_eq!(held(&["panache", "gunslinger"]), [false, true], "grit arrives a round later: the points line leaves");
        assert_eq!(held(&["panache"]), [true, false], "panache alone keeps its points line");
    }

    /// On the live package, a made-up Swashbuckler 10 / Gunslinger 1 (Charisma 18, Wisdom 14) prints one
    /// "Grit, Panache & Luck" line whose points are the panache cap plus the grit limit (4 + 2), and no
    /// separate grit or panache points line. A Swashbuckler 10 alone prints no combined line and its
    /// panache points line reads 4. With Wisdom 10 (modifier 0) the grit limit takes its minimum of 1:
    /// the line reads 4 + 1.
    ///
    /// A sleuth (an investigator archetype) has luck points equal to the Charisma modifier, at least 1. An
    /// Investigator 1 alone prints them as one luck points line; with Gunslinger 1 they join the grit in the
    /// combined line, and neither prints its own points line.
    #[test]
    fn the_live_combined_pool_line_sums_the_panache_cap_and_the_grit_limit() {
        use crate::rules_core::character_input::{CharacterClassLevel, SelectedChoice};
        let lines_with = |classes: &[(&str, u8)], charisma: i16, wisdom: i16, archetype: Option<&str>| {
            let (mut input, _) = fighter();
            input.chosen.selected_choices.extend(archetype.map(|key| SelectedChoice { choice_set_id: "choice:archetype".into(), selection_id: format!("archetype:{key}") }));
            input.chosen.class_levels = classes.iter().map(|(c, l)| CharacterClassLevel { class_id: format!("class:{c}"), level: *l }).collect();
            (input.chosen.ability_scores.charisma, input.chosen.ability_scores.wisdom) = (charisma, wisdom);
            let computation = compute_pilot_base_chassis(&input);
            let seed = HeldSeed::from_character(&input, &computation);
            let facts = CharacterFacts::from_character(&input, &computation).with_linked_picks(package(), &seed);
            render_sheet(package(), &seed, &facts)
        };
        let lines_with_wisdom = |classes: &[(&str, u8)], wisdom: i16| lines_with(classes, 18, wisdom, None);
        let lines_for = |classes: &[(&str, u8)]| lines_with_wisdom(classes, 14);
        let points = |lines: &[SheetLine], id: &str| lines.iter().find(|l| l.id == id).map(|l| l.also.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>());
        const COMBINED: &str = "advanced_class_guide:class_feature:display_combined_grit_panache_luck";
        const PANACHE: &str = "advanced_class_guide:class_feature:display_panache_points";
        const GRIT: &str = "ultimate_combat:class_feature:display_grit_points";
        let both = lines_for(&[("swashbuckler", 10), ("gunslinger", 1)]);
        assert_eq!(both.iter().find(|l| l.id == COMBINED).map(|l| l.label.as_str()), Some("Grit, Panache & Luck"));
        assert_eq!([points(&both, COMBINED), points(&both, PANACHE), points(&both, GRIT)], [Some(vec![SheetLineValue::Resolved(6)]), None, None]);
        let alone = lines_for(&[("swashbuckler", 10)]);
        assert_eq!([points(&alone, COMBINED), points(&alone, PANACHE)], [None, Some(vec![SheetLineValue::Resolved(4)])]);
        let low_wisdom = lines_with_wisdom(&[("swashbuckler", 10), ("gunslinger", 1)], 10);
        assert_eq!(points(&low_wisdom, COMBINED), Some(vec![SheetLineValue::Resolved(4 + 1)]), "Wisdom modifier 0: the grit limit's minimum of 1");

        // Every "N points" figure of these three pools, with its line's label (Inspiration counts points too).
        let all_points = |lines: &[SheetLine]| -> Vec<String> {
            let shared = lines.iter().filter(|l| ["Grit", "Panache", "Luck"].iter().any(|pool| l.label.contains(pool)));
            shared.flat_map(|l| l.also.iter().filter(|(printed, _)| printed.ends_with(" points")).map(|(printed, _)| format!("{}: {printed}", l.label))).collect()
        };
        let sleuth = |classes: &[(&str, u8)], charisma: i16| lines_with(classes, charisma, 14, Some("Investigator Archetype ~ Sleuth"));
        assert_eq!(all_points(&sleuth(&[("investigator", 1)], 16)), ["Luck: 3 points"], "Charisma 16");
        assert_eq!(all_points(&sleuth(&[("investigator", 1)], 8)), ["Luck: 1 points"], "Charisma 8: the minimum of 1");
        assert_eq!(all_points(&sleuth(&[("investigator", 1), ("gunslinger", 1)], 16)), ["Grit, Panache & Luck: 5 points"], "luck 3 + grit 2");
        assert_eq!(all_points(&sleuth(&[("investigator", 1), ("swashbuckler", 1)], 16)), ["Grit, Panache & Luck: 6 points"], "luck 3 + panache 3");
        assert_eq!(all_points(&lines_with(&[("investigator", 1)], 16, 14, None)), [] as [&str; 0], "an investigator who is no sleuth has no luck");
    }

    /// Lay of the Land may be taken four times (`acg_feats.lst:109`), each time for a terrain. The limit stops a fifth
    /// pick; it does not close the terrain choices of the four copies held.
    #[test]
    fn four_copies_of_lay_of_the_land_keep_their_terrain_choices() {
        let id = "advanced_class_guide:feat:lay_of_the_land";
        let rule = package().rule(id).expect(id);
        let seed = HeldSeed { rule_ids: vec![id.into(); 4], classes: vec![("hunter".into(), 8)], ..Default::default() };
        let facts = CharacterFacts { level: 8, class_levels: vec![("hunter".into(), 8)], ..Default::default() };
        let held = held_set(package(), &seed, &facts);
        assert_eq!(held.copies(id), 4);
        assert!(pool_line_gate(package(), &held, &facts, rule, EvalContext::default()).includes(), "the four terrain choices stay");
        assert!(!evaluate_applies(&rule.applies, &held, package(), &facts, EvalContext::default()).includes(), "a fifth pick is refused");
    }

    /// Believer's Boon may be taken twice, each time for a domain: the limit refuses a third pick and keeps the two choices.
    #[test]
    fn two_copies_of_believers_boon_keep_their_domain_choices() {
        let id = "advanced_class_guide:feat:believer_s_boon";
        let rule = package().rule(id).expect(id);
        let gates = |copies: usize| {
            let seed = HeldSeed { rule_ids: vec![id.into(); copies], ..Default::default() };
            let facts = CharacterFacts { level: 5, ability_scores: [10, 10, 10, 10, 13, 10], ..Default::default() };
            let held = held_set(package(), &seed, &facts);
            let line = pool_line_gate(package(), &held, &facts, rule, EvalContext::default()).includes();
            (line, evaluate_applies(&rule.applies, &held, package(), &facts, EvalContext::default()).includes())
        };
        assert_eq!(gates(1), (true, true), "one copy: its choice is open, and so is a second pick");
        assert_eq!(gates(2), (true, false), "two copies: the choices stay, a third pick is refused");
    }

    /// A feat gate is met by any printing of the same feat, and a mythic feat that shares the plain feat's slug is another feat.
    #[test]
    fn a_feat_gate_is_met_by_another_printing_and_not_by_the_mythic_feat() {
        let met = |gate: &str, held: &str| {
            let seed = HeldSeed { rule_ids: vec![held.into()], ..Default::default() };
            let facts = CharacterFacts::default();
            let gate = Applies::Holds { what: Holdable::Rule(gate.into()), count: 1 };
            evaluate_applies(&gate, &held_set(package(), &seed, &facts), package(), &facts, EvalContext::default()).includes()
        };
        assert!(met("pathfinder_unchained:feat:combat_stamina", "blood_of_the_beast:feat:combat_stamina"));
        assert!(met("blood_of_the_beast:feat:combat_stamina", "pathfinder_unchained:feat:combat_stamina"));
        assert!(!met("core_rulebook:feat:mobility", "mythic_adventures:feat:mobility"));
        assert!(!met("core_rulebook:feat:mobility", "core_rulebook:feat:dodge"));
    }

    /// The label decides, in a book of any kind: one slug under two labels is two feats.
    #[test]
    fn a_feat_of_the_same_slug_and_another_label_does_not_meet_the_gate() {
        let mut package = SheetRulePackage::new();
        for (book, label) in [("first", "Steady Hand"), ("second", "Steady Hand"), ("third", "Steady Hand (Bow)")] {
            let mut rule = rule_with_value(SheetValue::Text);
            (rule.id, rule.label) = (format!("{book}:feat:steady_hand"), label.into());
            package.insert_rule(rule);
        }
        package.finish();
        let met_by = |book: &str| {
            let seed = HeldSeed { rule_ids: vec![format!("{book}:feat:steady_hand")], ..Default::default() };
            let facts = CharacterFacts::default();
            let gate = Applies::Holds { what: Holdable::Rule("first:feat:steady_hand".into()), count: 1 };
            evaluate_applies(&gate, &held_set(&package, &seed, &facts), &package, &facts, EvalContext::default()).includes()
        };
        assert_eq!(["first", "second", "third"].map(met_by), [true, true, false]);
    }

    /// A repeatable record (PCGen `MULT:YES`) held three times folds its variable contribution three times and
    /// counts three times toward a gate that counts held records; a record that is not repeatable, seeded twice,
    /// counts once. PCGen applies a held ability's every `BONUS` once per association
    /// (`BonusManager.getStringListFromBonus`), so each copy adds.
    #[test]
    fn a_repeatable_record_held_three_times_counts_once_per_copy() {
        let mut package = SheetRulePackage::new();
        let mut focus = rule_with_value(SheetValue::Number(Expr::Var("vfocus".into())));
        focus.id = "occult_adventures:class_feature:focus".into();
        focus.repeatable = true;
        focus.tags = vec!["MentalFocus".into()];
        let mut single = rule_with_value(SheetValue::Number(Expr::Var("vsingle".into())));
        single.id = "occult_adventures:class_feature:single".into();
        single.label = "Single".into();
        let mut gated = rule_with_value(SheetValue::Number(Expr::Const(1)));
        gated.id = "occult_adventures:class_feature:gated".into();
        gated.label = "Gated".into();
        gated.applies = Applies::Holds { what: Holdable::RuleTag { pool: "special_ability".into(), tag: "MentalFocus".into() }, count: 3 };
        gated.granted_by = vec![Grant { by: Granter::Rule(focus.id.clone()), when: Applies::Always }];
        for r in [focus, single, gated] {
            package.insert_rule(r);
        }
        for (var, rule) in [("vfocus", "occult_adventures:class_feature:focus"), ("vsingle", "occult_adventures:class_feature:single")] {
            package.insert_var(VarTable {
                var: var.into(),
                label: String::new(),
                declared_by: vec![rule.into()],
                contributions: vec![VarContribution { rule_id: rule.into(), expr: Expr::Const(1), bonus_type: None, when: Applies::Always }],
                provenance: VarProvenance::default(),
            });
        }
        package.finish();
        let seed = HeldSeed {
            rule_ids: ["focus", "focus", "focus", "single", "single"].map(|s| format!("occult_adventures:class_feature:{s}")).to_vec(),
            ..Default::default()
        };
        let facts = CharacterFacts { level: 5, ..Default::default() };
        let lines = render_sheet(&package, &seed, &facts);
        let value = |id: &str| lines.iter().find(|l| l.id == format!("occult_adventures:class_feature:{id}")).map(|l| l.value.clone());
        assert_eq!(value("focus"), Some(SheetLineValue::Resolved(3)), "three copies fold +1 each");
        assert_eq!(value("single"), Some(SheetLineValue::Resolved(1)), "a record that is not repeatable counts once");
        assert_eq!(value("gated"), Some(SheetLineValue::Resolved(1)), "three copies meet a gate counting three");
    }

    /// A repeatable option chosen twice under one offer (a mechanic's `+4 Increase to Drone Level`, PCGen
    /// `MULT:YES`, `APPLIEDTO:,`) is held twice: its variable contribution folds once per copy, as a
    /// repeatable record seeded twice does.
    #[test]
    fn a_repeatable_option_chosen_twice_under_one_offer_counts_twice() {
        let mut package = SheetRulePackage::new();
        let mut slot = rule_with_value(SheetValue::Text);
        slot.id = "core:pool_option:slot".into();
        slot.label = "Slot".into();
        slot.offers = Some(Choice {
            id: slot.id.clone(),
            count: Expr::Const(4),
            from: OptionSet::Rules { pool: "internal".into(), tags: vec!["Divestment".into()], requires: Applies::Always },
        });
        let mut step = rule_with_value(SheetValue::Number(Expr::Var("vlevel".into())));
        step.id = "core:pool_option:step".into();
        step.label = "Step".into();
        step.pool = "internal".into();
        step.tags = vec!["Divestment".into()];
        step.repeatable = true;
        for r in [slot, step] {
            package.insert_rule(r);
        }
        package.insert_var(VarTable {
            var: "vlevel".into(),
            label: String::new(),
            declared_by: vec!["core:pool_option:step".into()],
            contributions: vec![VarContribution { rule_id: "core:pool_option:step".into(), expr: Expr::Const(4), bonus_type: None, when: Applies::Always }],
            provenance: VarProvenance::default(),
        });
        package.finish();
        let seed = HeldSeed { rule_ids: vec!["core:pool_option:slot".into()], ..Default::default() };
        let pick = ("core:pool_option:step".to_string(), "Step".to_string());
        let mut facts = CharacterFacts { level: 5, ..Default::default() };
        facts.choices.insert("core:pool_option:slot".into(), vec![pick.clone(), pick]);
        let held = held_set(&package, &seed, &facts);
        assert_eq!(held.copies("core:pool_option:step"), 2, "{:?}", held.rules.keys().collect::<Vec<_>>());
        assert_eq!(evaluate_expr(&Expr::Var("vlevel".into()), &held, &package, &facts, EvalContext::default()).trunc(), 8, "4 per copy");
    }

    /// SD-36 Epic F1c merge-readiness blocker 2 (found by the 249-build render): a rule held
    /// only by COUNTS-AS (the source's SERVESAS -- Unchained Rogue ~ Trapfinding serves as the
    /// Core Rulebook Rogue ~ Trapfinding) satisfies a gate that names it, but it is not held:
    /// its own variable contributions never fold. Folding them counted the one Trapfinding
    /// twice, +10 at unchained rogue 5 where PF1 (Pathfinder Unchained, Trapfinding: "a bonus
    /// equal to 1/2 her rogue level (minimum 1)") and the chassis both say +2.
    #[test]
    fn a_counted_as_rule_satisfies_a_gate_but_contributes_nothing_to_a_variable() {
        let mut package = SheetRulePackage::new();
        let mut real = rule_with_value(SheetValue::Number(Expr::Var("vbonus".into())));
        real.id = "pathfinder_unchained:class_feature:real".into();
        real.grants = vec![Effect::CountsAs(CountsAs::Rule("core_rulebook:class_feature:served".into()))];
        let mut served = rule_with_value(SheetValue::Text);
        served.id = "core_rulebook:class_feature:served".into();
        let mut gated = rule_with_value(SheetValue::Number(Expr::Const(1)));
        gated.id = "pathfinder_unchained:class_feature:real#bonus1".into();
        gated.applies = Applies::Holds { what: Holdable::Rule("core_rulebook:class_feature:served".into()), count: 1 };
        for r in [real, served, gated] {
            package.insert_rule(r);
        }
        let contribution = |rule: &str| VarContribution { rule_id: rule.into(), expr: Expr::Const(2), bonus_type: None, when: Applies::Always };
        package.insert_var(VarTable {
            var: "vbonus".into(),
            label: String::new(),
            declared_by: vec!["core_rulebook:class_feature:served".into(), "pathfinder_unchained:class_feature:real".into()],
            contributions: vec![contribution("core_rulebook:class_feature:served"), contribution("pathfinder_unchained:class_feature:real")],
            provenance: VarProvenance::default(),
        });
        package.finish();
        let seed = HeldSeed { rule_ids: vec!["pathfinder_unchained:class_feature:real".into(), "pathfinder_unchained:class_feature:real#bonus1".into()], ..Default::default() };
        let facts = CharacterFacts { level: 5, ..Default::default() };
        let held = held_set(&package, &seed, &facts);
        assert!(held.holds("core_rulebook:class_feature:served"), "counts-as still satisfies a gate naming it");
        let lines = render_sheet(&package, &seed, &facts);
        let real = lines.iter().find(|l| l.id == "pathfinder_unchained:class_feature:real").unwrap();
        assert_eq!(real.value, SheetLineValue::Resolved(2), "only the really-held rule's contribution folds");
        assert!(lines.iter().any(|l| l.id == "pathfinder_unchained:class_feature:real#bonus1"), "the gate naming the served rule includes");
    }

    /// The corrected join finds a real, more specific rule when one exists, and it prints
    /// exactly once (`held_set`'s `add` already refuses a second insert of the same rule id --
    /// R1's "nothing to build").
    #[test]
    fn a_joinable_facet_holds_and_prints_its_rule_exactly_once() {
        let mut package = SheetRulePackage::new();
        let mut principal = rule_with_value(SheetValue::Text);
        principal.id = "advanced_class_guide:class_feature:brawler".into();
        let mut knockout = rule_with_value(SheetValue::Text);
        knockout.id = "advanced_class_guide:class_feature:brawler_knockout".into();
        for r in [principal, knockout] {
            package.insert_rule(r);
        }
        package.finish();
        let seed = HeldSeed {
            classes: vec![("brawler".into(), 1)],
            class_features: vec![("brawler".into(), "class_feature.acg.brawler.knockout".into())],
            ..Default::default()
        };
        let facts = CharacterFacts::default();
        let lines = render_sheet(&package, &seed, &facts);
        let ids: Vec<&str> = lines.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, vec!["advanced_class_guide:class_feature:brawler_knockout"], "joins to the specific rule, not the principal, and prints once");
    }

    /// A chassis explanation for a feature the class has not reached yet (Bloodrager Eschew
    /// Materials at bloodrager 3, "correctly absent") joins to a record the class grants at 4: the
    /// record is not held, so neither it nor the bonus feat it grants is. At 4 both are.
    #[test]
    fn a_joined_class_feature_below_its_class_level_is_not_held() {
        let mut package = SheetRulePackage::new();
        let mut feature = rule_with_value(SheetValue::Text);
        feature.id = "advanced_class_guide:class_feature:bloodrager_eschew_materials".into();
        feature.granted_by = vec![Grant { by: Granter::Class { id: "bloodrager".into(), at_level: 4 }, when: Applies::Always }];
        let mut feat = rule_with_value(SheetValue::Text);
        feat.id = "core_rulebook:feat:eschew_materials".into();
        feat.granted_by = vec![Grant { by: Granter::Rule(feature.id.clone()), when: Applies::Always }];
        for r in [feature, feat] {
            package.insert_rule(r);
        }
        package.finish();
        let held_at = |level: i64| {
            let seed = HeldSeed {
                classes: vec![("bloodrager".into(), level)],
                class_features: vec![("bloodrager".into(), "class_feature.acg.bloodrager.eschew_materials".into())],
                ..Default::default()
            };
            held_set(&package, &seed, &CharacterFacts::default())
        };
        let at_3 = held_at(3);
        assert!(!at_3.holds("advanced_class_guide:class_feature:bloodrager_eschew_materials"), "level 3: the feature is not held");
        assert!(!at_3.holds("core_rulebook:feat:eschew_materials"), "level 3: the bonus feat is not held");
        let at_4 = held_at(4);
        assert!(at_4.holds("core_rulebook:feat:eschew_materials"), "level 4: the bonus feat is held");
    }

    /// The `Var` fold: two Racial +2s to one variable stack (4), two Enhancement bonuses take
    /// the max (3), a `Replace` contribution competes with the plain fold, and a variable
    /// with no held declarer is 0.
    #[test]
    fn var_fold_stacks_by_bonus_type() {
        let mut package = SheetRulePackage::new();
        let mut holder = rule_with_value(SheetValue::Number(Expr::Var("v1".into())));
        holder.id = "core_rulebook:feat:holder".into();
        let mut other = rule_with_value(SheetValue::Text);
        other.id = "core_rulebook:feat:other".into();
        let mut unheld = rule_with_value(SheetValue::Text);
        unheld.id = "core_rulebook:feat:unheld".into();
        for r in [holder, other, unheld] {
            package.insert_rule(r);
        }
        let typed = |name: &str, mode: StackMode| Some(BonusType { name: name.into(), mode });
        let contribution = |rule: &str, n: i32, bonus_type: Option<BonusType>| VarContribution {
            rule_id: format!("core_rulebook:feat:{rule}"),
            expr: Expr::Const(n),
            bonus_type,
            when: Applies::Always,
        };
        package.insert_var(VarTable {
            var: "v1".into(),
            label: String::new(),
            declared_by: vec!["core_rulebook:feat:holder".into()],
            contributions: vec![
                contribution("holder", 2, typed("Racial", StackMode::Plain)),
                contribution("other", 2, typed("Racial", StackMode::Plain)),
                contribution("holder", 2, typed("Enhancement", StackMode::Plain)),
                contribution("other", 3, typed("Enhancement", StackMode::Plain)),
                contribution("holder", 1, None),
                contribution("unheld", 50, None),
            ],
            provenance: VarProvenance::default(),
        });
        package.insert_var(VarTable { var: "v2".into(), label: String::new(), declared_by: vec!["core_rulebook:feat:unheld".into()], contributions: vec![contribution("holder", 9, None)], provenance: VarProvenance::default() });
        package.finish();
        let seed = HeldSeed { feats: vec!["holder".into(), "other".into()], ..Default::default() };
        let facts = CharacterFacts::default();
        let lines = render_sheet(&package, &seed, &facts);
        let holder_line = lines.iter().find(|l| l.id == "core_rulebook:feat:holder").unwrap();
        assert_eq!(holder_line.value, SheetLineValue::Resolved(4 + 3 + 1), "Racial stacks, Enhancement takes the max, untyped sums, the unheld contribution is ignored");

        let held = held_set(&package, &seed, &facts);
        let no_declarer = rule_with_value(SheetValue::Number(Expr::Var("v2".into())));
        assert_eq!(evaluate(&no_declarer, &held, &package, &facts, EvalContext::default()).value, SheetLineValue::Resolved(0));
        let replace = VarTable {
            var: "v3".into(),
            label: String::new(),
            declared_by: vec!["core_rulebook:feat:holder".into()],
            contributions: vec![
                contribution("holder", 2, typed("Enhancement", StackMode::Plain)),
                contribution("other", 5, typed("Enhancement", StackMode::Replace)),
            ],
            provenance: VarProvenance::default(),
        };
        package.insert_var(replace);
        let held = held_set(&package, &seed, &facts);
        let r = rule_with_value(SheetValue::Number(Expr::Var("v3".into())));
        assert_eq!(evaluate(&r, &held, &package, &facts, EvalContext::default()).value, SheetLineValue::Resolved(5), "max(plain, replace)");
    }

    /// The deterministic Human Fighter renders real lines from the live package: its feats, its
    /// longsword's dice, the racial traits the caller's race resolver names, and the class
    /// features the chassis grounded -- grouped by kind. Acrobatic's skill bonus is the
    /// converter's own `Sum`/`Min`/`Max` shape evaluated against real ranks.
    #[test]
    fn a_fixture_fighter_renders_lines_grouped_by_kind() {
        let package = package();
        let (mut input, _) = fighter();
        input.chosen.selected_feats.push("feat:acrobatic".into());
        input.chosen.skill_allocations.push(crate::rules_core::character_input::SkillAllocation { skill_id: "skill:acrobatics".into(), ranks: 10 });
        let computation = compute_pilot_base_chassis(&input);
        let computation = computation.with_sheet_rules(&input, package, &["Human ~ Bonus Feat".to_string(), "Human ~ Skilled".to_string()]);
        let lines = &computation.sheet_lines;
        assert!(!lines.is_empty());
        let facts = CharacterFacts::from_character(&input, &computation);
        let by_id = |id: &str| lines.iter().find(|l| l.id == id).unwrap_or_else(|| panic!("{id} in {:?}", lines.iter().map(|l| &l.id).collect::<Vec<_>>()));
        assert_eq!(by_id("core_rulebook:feat:acrobatic").printed, "+4", "10 ranks in Acrobatics: the +2 becomes +4");
        assert_eq!(by_id("core_rulebook:feat:acrobatic#bonus1").printed, "+2", "no ranks in Fly");
        assert_eq!(by_id("core_rulebook:feat:power_attack").kind, "feat");
        assert_eq!(by_id("core_rulebook:equipment:longsword").printed, "1d8");
        assert_eq!(by_id("core_rulebook:race_trait:human_bonus_feat").kind, "race_trait");
        assert!(lines.iter().any(|l| l.kind == "class_feature" && l.id.contains("fighter")), "a fighter class feature the chassis grounded: {:?}", lines.iter().filter(|l| l.kind == "class_feature").map(|l| &l.id).collect::<Vec<_>>());
        let kinds: Vec<&str> = lines.iter().map(|l| l.kind.as_str()).collect();
        let mut sorted = kinds.clone();
        sorted.sort();
        assert_eq!(kinds, sorted, "grouped by kind");
        assert_eq!(facts.level, 1);
        assert_eq!(facts.class_levels, vec![("fighter".to_string(), 1)]);
        assert_eq!(facts.ability_mods[ability_index(Ability::Str)], 4, "Strength 16 + the Human +2 = 18");
        assert!(!lines.iter().any(|l| l.kind == "template"), "no template is held that nothing granted: {:?}", lines.iter().filter(|l| l.kind == "template").map(|l| &l.id).collect::<Vec<_>>());
        assert!(!lines.iter().any(|l| l.kind == "monster_ability"), "no monster ability is held that nothing granted");
        eprintln!("fixture fighter lines: {} across kinds {:?}", lines.len(), lines.iter().map(|l| l.kind.as_str()).collect::<BTreeSet<_>>());
        assert_eq!(facts.size, 4, "Human is Medium");
        assert_eq!(facts.skill_ranks.get("acrobatics"), Some(&10));
        assert_eq!(facts.race.as_deref(), Some("human"));
    }

    /// A `#bonusN` sibling is a bonus line with its own gate: it prints, and folds into its
    /// target, only when that gate includes. The deterministic fighter has no Climb speed and
    /// no Skill Focus, so `core_rulebook:skill:climb`'s three decided-false siblings (+8 Racial
    /// with a climb speed, +3 / +6 Skill Focus) stay off the sheet and the class-skill +3 is the
    /// only bonus line on the target; PCGen's `SKILL.n.MISC` for the same character carries
    /// exactly that +3 (AT-35-E2-005 cycle 1, disagreements 1-4). Since F1c's D2 line split the
    /// +3 is its own `#bonus0` sibling gated on "Climb is a class skill", a fact the character
    /// record does not carry, so it prints WITH that condition (F1c merge-readiness blocker 1)
    /// rather than dropping. A sibling whose gate includes still prints (Acrobatic's Fly half is
    /// `Always`).
    #[test]
    fn a_sibling_line_prints_only_when_its_own_gate_includes() {
        let package = package();
        let (mut input, _) = fighter();
        input.chosen.selected_feats.push("feat:acrobatic".into());
        let computation = compute_pilot_base_chassis(&input);
        let computation = computation.with_sheet_rules(&input, package, &[]);
        let lines = &computation.sheet_lines;
        let climb: Vec<&str> = lines.iter().filter(|l| l.id.starts_with("core_rulebook:skill:climb")).map(|l| l.id.as_str()).collect();
        assert_eq!(climb, vec!["core_rulebook:skill:climb", "core_rulebook:skill:climb#bonus0"], "the decided-false siblings stay off the sheet");
        let class_skill = lines.iter().find(|l| l.id == "core_rulebook:skill:climb#bonus0").unwrap();
        assert_eq!(class_skill.printed, "+3");
        assert!(class_skill.condition.as_deref().is_some_and(|c| c.contains("class skill")), "{:?}", class_skill.condition);
        let swim: Vec<&str> = lines.iter().filter(|l| l.id.starts_with("core_rulebook:skill:swim")).map(|l| l.id.as_str()).collect();
        assert_eq!(swim, vec!["core_rulebook:skill:swim", "core_rulebook:skill:swim#bonus0"]);
        assert!(lines.iter().any(|l| l.id == "core_rulebook:feat:acrobatic#bonus1"), "an `Always` sibling prints");
        assert!(
            !lines.iter().any(|l| l.id == "core_rulebook:equipment:chain_shirt#bonus1"),
            "the Broken-armor sibling of an unbroken chain shirt stays off the sheet"
        );
        let held = held_set(package, &HeldSeed::from_character(&input, &computation), &CharacterFacts::from_character(&input, &computation));
        assert!(held.holds("core_rulebook:skill:climb#bonus2"), "the sibling is still HELD (its gate is a bonus condition, not a holding condition)");
    }

    /// A `Var` declared by a `class` kind rule is that class's own level variable. The converter
    /// refuses every `class` record today (unmapped `STARTSKILLPTS` / `SPELLSTAT` / ... --
    /// AT-35-E4-001), so no class rule is in the package to seed; the character still HOLDS
    /// the class by its levels, so the declarer counts as held and its `ClassLevel`
    /// contribution folds (AT-35-E2-005 cycle 1, disagreements 5-8). Another class's levels do
    /// not hold it.
    #[test]
    fn a_class_level_var_folds_for_the_class_the_character_holds() {
        let mut package = SheetRulePackage::new();
        let mut feature = rule_with_value(SheetValue::Number(Expr::Var("vlvl".into())));
        feature.id = "core_rulebook:class_feature:bard_thing".into();
        package.insert_rule(feature);
        package.insert_var(VarTable {
            var: "vlvl".into(),
            label: String::new(),
            declared_by: vec!["core_rulebook:class:bard".into()],
            contributions: vec![VarContribution {
                rule_id: "core_rulebook:class:bard".into(),
                expr: Expr::ClassLevel("bard".into()),
                bonus_type: None,
                when: Applies::Always,
            }],
            provenance: VarProvenance::default(),
        });
        package.finish();
        for (class, expected) in [("bard", 5), ("fighter", 0)] {
            let seed = HeldSeed {
                classes: vec![(class.to_string(), 5)],
                rule_ids: vec!["core_rulebook:class_feature:bard_thing".into()],
                ..Default::default()
            };
            let facts = CharacterFacts { class_levels: vec![(class.to_string(), 5)], ..Default::default() };
            let lines = render_sheet(&package, &seed, &facts);
            assert_eq!(lines.len(), 1, "{class}: the class rule itself is not a line (no record)");
            assert_eq!(lines[0].value, SheetLineValue::Resolved(expected), "{class}");
            let held = held_set(&package, &seed, &facts);
            assert_eq!(held.holds("core_rulebook:class:bard"), class == "bard");
            assert!(!held.holds("core_rulebook:class:bard#bonus1"), "a class sibling is not implied by levels");
        }
    }

    /// The live package, on the parity roster's Human Bard: Bardic Performance's rounds per day
    /// is 4 + Cha + 2 per level beyond 1st in the book, `2 + Cha + 2 * BardLevel` in the converted
    /// contribution -- 7 at level 1 and 25 at level 10 with Charisma 16, PCGen's own substituted
    /// DESCRIPTION for the same characters (`oracle-parity/exports/human_bard_l{1,10}.txt`).
    #[test]
    fn bardic_performance_rounds_read_the_bard_level_from_the_held_class() {
        let package = package();
        for (level, expected) in [(1, 7), (10, 25)] {
            let text = format!(
                "case_id=parity-human_bard_l{level}\nsource_package_id=pf1.core_rulebook\nrace_id=race:human\nclass_level=class:bard:{level}\n\
                 ability=strength:12\nability=dexterity:10\nability=constitution:8\nability=intelligence:18\nability=wisdom:14\nability=charisma:16\n\
                 choice=choice:human_ability_bonus:ability:strength\n"
            );
            let input = load_character_input_fixture(&text).character_input.expect("the roster member loads");
            let computation = compute_pilot_base_chassis(&input).with_sheet_rules(&input, package, &[]);
            let line = computation
                .sheet_lines
                .iter()
                .find(|l| l.id == "core_rulebook:class_feature:bard_bardic_performance")
                .unwrap_or_else(|| panic!("bardic performance is held at bard {level}: {:?}", computation.sheet_lines.iter().map(|l| &l.id).collect::<Vec<_>>()));
            let rounds = line.also.iter().find(|(printed, _)| printed.contains("rounds")).map(|(_, v)| v.clone());
            assert_eq!(rounds, Some(SheetLineValue::Resolved(expected)), "bard {level}: {:?}", line.also);
        }
    }

    /// On the live package the rules read for every character are only the two shapes no fact list and no
    /// held granter reaches: a class grant at level 0, and a rule a `class` record or an always-held record's
    /// `#` line grants. It prints how many that is beside how many the old filter (every fact-granted rule
    /// with a rule granter) read.
    #[test]
    fn the_rules_read_for_every_character_are_only_those_no_fact_or_held_granter_reaches() {
        let package = package();
        let fact_based = |by: &Granter| matches!(by, Granter::Class { .. } | Granter::Race(_) | Granter::Deity(_) | Granter::Choice(_));
        let old = package
            .rules
            .values()
            .filter(|rule| rule.granted_by.iter().any(|g| fact_based(&g.by)))
            .filter(|rule| rule.granted_by.iter().any(|g| matches!(g.by, Granter::Rule(_) | Granter::Class { at_level: 0, .. })))
            .count();
        for id in &package.fact_granted.always {
            let rule = package.rule(id).expect("an always-read rule is in the package");
            assert!(
                rule.granted_by.iter().any(|g| match &g.by {
                    Granter::Class { at_level: 0, .. } => true,
                    Granter::Rule(granter) => split_rule_id(granter).1 == "class" || package.is_always_held(granter),
                    _ => false,
                }),
                "{id} is read for every character though a fact list or a held granter reaches it"
            );
        }
        eprintln!("fact-granted rules read for every character: {} (the old filter read {old})", package.fact_granted.always.len());
        assert!(package.fact_granted.always.len() < old, "fewer rules are read for every character");
    }

    /// One sheet compute of a multiclass caster (the chassis with its casting rows, the sheet lines, the
    /// unprinted lines, the held-record rows) asks for the same held set from many readers; each distinct
    /// (seed, facts) it asks for is built once and every later reader is handed that one.
    #[test]
    fn one_compute_builds_the_held_set_once() {
        let package = package();
        let text = "case_id=held-set-once\nsource_package_id=pf1.core_rulebook\nrace_id=race:human\n\
                    class_level=class:bard:5\nclass_level=class:wizard:3\n\
                    ability=strength:10\nability=dexterity:14\nability=constitution:12\nability=intelligence:16\nability=wisdom:10\nability=charisma:16\n\
                    choice=choice:human_ability_bonus:ability:charisma\n";
        let input = load_character_input_fixture(text).character_input.expect("the multiclass caster loads");
        held_set_builds::start();
        let computation = compute_pilot_base_chassis(&input).with_sheet_rules(&input, package, &[]);
        let unprinted = computation.held_unprinted_lines(&input, package, &[]);
        let _rows = computation.held_record_rows(&input, package, &[]);
        let builds = held_set_builds::take();
        assert!(!computation.sheet_lines.is_empty() && !unprinted.is_empty(), "the compute read the held set");
        let mut distinct: Vec<&(HeldSeed, CharacterFacts)> = Vec::new();
        for build in &builds {
            if !distinct.contains(&build) {
                distinct.push(build);
            }
        }
        eprintln!("held-set builds in one compute: {} of {} distinct inputs", builds.len(), distinct.len());
        assert_eq!(builds.len(), distinct.len(), "a held set was built more than once for the same seed and facts");
    }

    /// SD-36 Epic F1-2 (review finding 1): `Effect::GatedFactGrant` is a NEW variant, never a
    /// field added to `FactGrant`, so an ungated proficiency grant's on-disk shape must not
    /// move. These three real `data/sheet_rules/` files each hold one class's weapon-list AUTO
    /// row that the pinned oracle leaves UNGATED (no PRE token on the row at all --
    /// `cr_abilities_class.lst` Wizard/Druid, `uc_abilities_class.lst` Samurai): read the exact
    /// bytes `render()` (`sheet_rule/mod.rs`) wrote, round-trip `Vec<SheetRule> -> JSON`, and
    /// assert the bytes are identical -- the new variant existing must not perturb how the old
    /// one serializes, so the future population diff (the converter change in this same commit)
    /// stays small.
    #[test]
    fn ungated_fact_grants_deserialize_unchanged() {
        for rel in [
            "core_rulebook/class_feature/weapon_and_armor_proficiency_druid.json",
            "core_rulebook/class_feature/wizard_weapon_and_armor_proficiency.json",
            "ultimate_combat/class_feature/samurai_proficiencies.json",
        ] {
            let path = repo().join("data/sheet_rules").join(rel);
            let original = std::fs::read(&path).unwrap_or_else(|e| panic!("{rel}: {e}"));
            let rules: Vec<SheetRule> = serde_json::from_slice(&original).unwrap_or_else(|e| panic!("{rel}: not valid SheetRule JSON: {e}"));
            assert!(
                rules.iter().any(|r| r.grants.iter().any(|g| matches!(g, Effect::FactGrant(Fact::Proficiency(_))))),
                "{rel}: fixture assumption -- carries an ungated `FactGrant(Proficiency(..))` row"
            );
            assert!(
                !rules.iter().any(|r| r.grants.iter().any(|g| matches!(g, Effect::GatedFactGrant { .. }))),
                "{rel}: fixture assumption -- carries no gated row (this file proves the UNGATED shape is unaffected)"
            );
            let mut roundtrip = serde_json::to_string(&rules).unwrap();
            roundtrip.push('\n');
            assert_eq!(
                roundtrip.as_bytes(),
                original.as_slice(),
                "{rel}: an ungated FactGrant row must serialize byte-for-byte unchanged now that GatedFactGrant exists"
            );
        }
    }

    /// E3.15: a saved Class Features pick is held by the sheet's own held set, so its rules reach the sheet and the
    /// print -- not only the Class Features options (`ability_budget`).
    #[test]
    fn rogue_minor_magic_pick_is_held_by_the_sheet() {
        use crate::rules_core::character_input::AbilitySelection;
        let minor_magic = "core_rulebook:class_feature:rogue_talent_minor_magic";
        let fixture = crate::rules_core::class_census::load_sweep_fixture().expect("census fixture");
        let mut input = crate::rules_core::class_seeds::input_for(&fixture, "rogue", 4);
        input.chosen.ability_selections.push(AbilitySelection {
            subtab: "class_features".to_owned(),
            pool: "rogue_talent".to_owned(),
            record_key: minor_magic.to_owned(),
            level: 2,
            target: None,
        });
        let base = compute_pilot_base_chassis(&input);
        let held = held_set(package(), &HeldSeed::from_character(&input, &base), &CharacterFacts::from_character(&input, &base));
        assert!(held.rules.contains_key(minor_magic), "the sheet holds the saved Minor Magic pick");
    }

    /// E3.16: a saved archetype (`choice:archetype`, `archetype:<KEY>`) is held by the sheet's own held set, so the
    /// class feature its record replaces (Two-Handed Fighter replaces Bravery) leaves the sheet and the print.
    #[test]
    fn held_archetype_reaches_the_sheet_held_set() {
        use crate::rules_core::character_input::SelectedChoice;
        let two_handed = "advanced_players_guide:class_feature:fighter_archetype_two_handed_fighter";
        let bravery = "core_rulebook:class_feature:fighter_bravery";
        let fixture = crate::rules_core::class_census::load_sweep_fixture().expect("census fixture");
        let mut input = crate::rules_core::class_seeds::input_for(&fixture, "fighter", 2);
        let base = compute_pilot_base_chassis(&input);
        let held = held_set(package(), &HeldSeed::from_character(&input, &base), &CharacterFacts::from_character(&input, &base));
        assert!(held.rules.contains_key(bravery), "a Fighter 2 with no archetype holds Bravery");
        input.chosen.selected_choices.push(SelectedChoice {
            choice_set_id: "choice:archetype".to_owned(),
            selection_id: "archetype:Fighter Archetype ~ Two-Handed Fighter".to_owned(),
        });
        let base = compute_pilot_base_chassis(&input);
        let held = held_set(package(), &HeldSeed::from_character(&input, &base), &CharacterFacts::from_character(&input, &base));
        assert!(held.rules.contains_key(two_handed), "the sheet holds the saved Two-Handed Fighter archetype");
        assert!(!held.rules.contains_key(bravery), "Two-Handed Fighter replaces Bravery: no Bravery line or note");
    }

    /// E3.17: a saved Misc pick (Horror Adventures' corruption optional rule) is held by the sheet's own held set, so
    /// its rules reach the sheet and the print -- not only the Misc options and pools (`ability_budget`).
    #[test]
    fn misc_pick_is_held_by_the_sheet() {
        use crate::rules_core::character_input::AbilitySelection;
        let corruption = "horror_adventures:ability:rules_use_corruption_standard";
        let fixture = crate::rules_core::class_census::load_sweep_fixture().expect("census fixture");
        let mut input = crate::rules_core::class_seeds::input_for(&fixture, "fighter", 1);
        input.chosen.ability_selections.push(AbilitySelection {
            subtab: "misc".to_owned(),
            pool: "optional_rules_systems".to_owned(),
            record_key: corruption.to_owned(),
            level: 1,
            target: None,
        });
        let base = compute_pilot_base_chassis(&input);
        let held = held_set(package(), &HeldSeed::from_character(&input, &base), &CharacterFacts::from_character(&input, &base));
        assert!(held.rules.contains_key(corruption), "the sheet holds the saved corruption optional rule");
    }

    /// Aquatic Combatant is printed in two books, neither the Core Rulebook; the newer printing
    /// states the +2 Swim as a number, the older one as words only. A character holding the feat
    /// with a rank in Swim gets the +2.
    #[test]
    fn a_feat_two_books_print_resolves_to_the_newer_printing_and_its_swim_bonus() {
        let package = package();
        assert_eq!(package.find("feat", "aquatic_combatant").map(String::as_str), Some("ultimate_wilderness:feat:aquatic_combatant"));
        let (mut input, _) = fighter();
        input.chosen.selected_feats.push("feat:aquatic_combatant".into());
        input.chosen.skill_allocations.push(crate::rules_core::character_input::SkillAllocation { skill_id: "skill:swim".into(), ranks: 1 });
        let lines = compute_pilot_base_chassis(&input).with_sheet_rules(&input, package, &[]).sheet_lines;
        let bonuses = crate::rules_core::pilot_compute::feat_skill_bonus_sheet_rules::feat_skill_bonuses(package, &lines, &[]);
        assert_eq!(bonuses.skills.get("swim"), Some(&2), "{bonuses:#?}");
    }

    /// Any kind but a feat keeps the first book id's printing when books other than the Core
    /// Rulebook print the same name: three books print the Aklys and the lowest book id wins, not
    /// the newest printing.
    #[test]
    fn a_non_feat_two_books_print_keeps_the_first_book() {
        let package = package();
        assert_eq!(package.find_all("equipment", "aklys").len(), 3);
        assert_eq!(package.find("equipment", "aklys").map(String::as_str), Some("adventurers_armory:equipment:aklys"));
        assert_eq!(package.find("feat", "power_attack").map(String::as_str), Some("core_rulebook:feat:power_attack"), "the Core Rulebook stays first");
    }

    /// A mythic record that shares a feat's name is another feat (the mythic version), not a newer
    /// printing: the plain name resolves to the dated printing, so a witch holding Accursed Hex
    /// holds the Ultimate Magic feat and not the mythic one with its granted output feat.
    #[test]
    fn a_variant_line_record_does_not_win_over_a_dated_printing_of_the_feat() {
        let package = package();
        assert_eq!(package.find_all("feat", "accursed_hex").len(), 2);
        assert_eq!(package.find("feat", "accursed_hex").map(String::as_str), Some("ultimate_magic:feat:accursed_hex"));
    }

    /// A feat another publisher prints under the same name is a different feat, not a newer
    /// printing: Feral Combat Training stays the Ultimate Combat feat (2011-01), not the later
    /// other-publisher record (2013-12) with other benefit text.
    #[test]
    fn a_feat_another_publisher_prints_under_the_same_name_is_not_a_newer_printing() {
        let package = package();
        assert_eq!(package.find("feat", "feral_combat_training").map(String::as_str), Some("ultimate_combat:feat:feral_combat_training"));
    }

    /// Every kind but a feat keeps the first book id (an equipment printing stating a number
    /// first): one name per kind of the names whose newest printing would change a number.
    #[test]
    fn a_non_feat_name_two_books_print_keeps_todays_printing_in_every_kind() {
        let package = package();
        for (kind, slug, book) in [
            ("ability", "alchemist", "advanced_players_guide"),
            ("class_feature", "verdant_bloodline", "advanced_class_guide"),
            ("companion", "familiar_dodo", "bestiary_4"),
            ("equipment", "corset_of_the_vishkanya", "advanced_race_guide"),
            ("equipment", "dogslicer", "advanced_race_guide"),
            ("internal_flag", "racial_traits_maenad", "bestiary_4"),
            ("monster", "maenad", "bestiary_4"),
            ("race_trait", "gnome_academician", "advanced_players_guide"),
            ("skill", "craft_tattoos", "inner_sea_magic"),
            ("trait", "trait_child_of_nature", "advanced_players_guide"),
        ] {
            // A record renamed since (its name is product identity) is found by its old slug, in the same book.
            let found = package.find(kind, slug).map(|id| split_rule_id(id).0);
            assert_eq!(found, Some(book), "{kind} {slug}");
        }
    }

    /// An equipment printing whose data states words only yields to a printing of the same name
    /// whose data states the bonus as a number: the Juggler's Kit and the portable Alchemist's
    /// Lab keep their +1 though the first book id (an earlier printing) states them as words.
    #[test]
    fn an_equipment_printing_with_words_only_yields_to_one_stating_its_number() {
        let package = package();
        assert_eq!(package.find("equipment", "juggler_s_kit").map(String::as_str), Some("ultimate_equipment:equipment:juggler_s_kit"));
        assert_eq!(
            package.find("equipment", "alchemist_s_lab_portable").map(String::as_str),
            Some("advanced_players_guide:equipment:alchemist_s_lab_portable")
        );
        // Both printings state words only: the first book id stays.
        assert_eq!(package.find("equipment", "aklys").map(String::as_str), Some("adventurers_armory:equipment:aklys"));
    }

    /// Every book the live package holds either has a printing date or is named undated, so a
    /// newly converted book cannot fall out of the newest-printing order unnoticed.
    #[test]
    fn every_book_in_the_package_has_a_printing_date_or_is_named_undated() {
        // heroes_of_golarion: its `.pcc` states no `SOURCEDATE:`.
        const UNDATED_BOOKS: &[&str] = &["core_essentials", "heroes_of_golarion", "mythic_adventures", "pathfinder_unchained", "ultimate_psionics"];
        let missing: Vec<String> = std::fs::read_dir(repo().join("data/sheet_rules"))
            .expect("the package folder")
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|b| !b.starts_with('_') && book_source_date(b).is_none() && !UNDATED_BOOKS.contains(&b.as_str()))
            .collect();
        assert!(missing.is_empty(), "books with no printing date: {missing:?}");
    }

    /// A record whose name is product identity ships under a neutral id; the old id and the old
    /// slug a saved character holds still read it, through the package's renamed table, which
    /// files the old `kind:slug` by its hash only.
    #[test]
    fn an_old_id_and_an_old_slug_read_the_renamed_record() {
        let mut package = SheetRulePackage::new();
        for id in ["book_a:class:codex_named_unit_class_book_a_x_lst_3", "book_a:class:codex_named_unit_class_book_a_x_lst_3#bonus0", "book_a:class:fighter"] {
            let mut r = rule_with_value(SheetValue::Text);
            r.id = id.into();
            package.insert_rule(r);
        }
        package.set_renamed(BTreeMap::from([(renamed_id_key("class", "old_name"), "codex_named_unit_class_book_a_x_lst_3".to_string())]));
        package.finish();
        let new = "book_a:class:codex_named_unit_class_book_a_x_lst_3";
        assert_eq!(package.rule("book_a:class:old_name").map(|r| r.id.as_str()), Some(new));
        assert_eq!(package.rule("book_a:class:old_name#bonus0").map(|r| r.id.as_str()), Some("book_a:class:codex_named_unit_class_book_a_x_lst_3#bonus0"));
        assert!(package.rule("book_b:class:old_name").is_none(), "another book's old id names nothing");
        assert_eq!(package.find("class", "old_name").map(String::as_str), Some(new));
        assert_eq!(package.find_all("class", "old_name"), [new.to_string()]);
        assert_eq!(package.find("class", "fighter").map(String::as_str), Some("book_a:class:fighter"));
        assert!(package.find("class", "other").is_none());
        assert!(!renamed_id_key("class", "old_name").contains("old"), "the key does not carry the name");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_flattens_and_drops_zero_terms() {
        let e = Expr::sum(vec![Expr::Const(10), Expr::Sum(vec![Expr::Const(1), Expr::AbilityMod(Ability::Cha)]), Expr::Const(0)]);
        assert_eq!(e, Expr::Sum(vec![Expr::Const(10), Expr::Const(1), Expr::AbilityMod(Ability::Cha)]));
        assert_eq!(Expr::sum(vec![]), Expr::Const(0));
        assert_eq!(Expr::sum(vec![Expr::Level]), Expr::Level);
    }

    #[test]
    fn applies_all_drops_always_and_short_circuits_never() {
        assert_eq!(Applies::all(vec![Applies::Always, Applies::Always]), Applies::Always);
        assert_eq!(Applies::all(vec![Applies::Always, Applies::Never]), Applies::Never);
        let h = Applies::Holds { what: Holdable::Rule("a:b:c".into()), count: 1 };
        assert_eq!(Applies::all(vec![Applies::Always, h.clone()]), h);
    }

    #[test]
    fn schema_round_trips_through_json() {
        let rule = SheetRule {
            id: "core_rulebook:race_trait:racial_sla_x".into(),
            label: "X".into(),
            value: SheetValue::Number(Expr::Sum(vec![Expr::Const(10), Expr::SpellLevel, Expr::AbilityMod(Ability::Cha)])),
            also: vec![(ValueRole::Uses { period: "day".into() }, SheetValue::Number(Expr::Const(1)))],
            prose: vec![ProseSegment {
                family: ProseFamily::Desc,
                pieces: vec![ProsePiece::Text("DC ".into()), ProsePiece::Slot(Expr::Var("v0123456789abcdef".into()))],
                applies: None,
                pick_last: false,
                suppress_when_all_zero: false,
            }],
            applies: Applies::Always,
            target: None,
            bonus_type: None,
            print: true,
            pool: "spell_like_ability".into(),
            tags: vec![],
            subject: Subject::Character,
            repeatable: false,
            granted_by: vec![],
            offers: None,
            grants: vec![],
            closure_complete: false,
            always_held: false,
            provenance: Provenance::default(),
        };
        let json = serde_json::to_string(&rule).unwrap();
        let back: SheetRule = serde_json::from_str(&json).unwrap();
        assert_eq!(back, rule);
        assert_eq!(rule.var_ids(), vec!["v0123456789abcdef".to_string()]);
    }

    /// F1 adversarial finding 3: `Effect::GatedFactGrant { when, .. }` is the FIRST effect to
    /// carry an `Applies`, and `var_ids()` must walk `self.grants` to see it -- otherwise a
    /// variable named ONLY by a gated grant's condition gets no `_vars/` table (mod.rs:793) and
    /// the B10 "variable has no table" self-check (mod.rs:1016) can never catch that, since both
    /// consumers read this same function.
    #[test]
    fn var_ids_walks_a_gated_grants_condition_even_when_no_other_slot_names_the_var() {
        let rule = SheetRule {
            id: "advanced_class_guide:class_feature:brawler_weapon_and_armor_proficiency".into(),
            label: "Brawler Weapon and Armor Proficiency".into(),
            value: SheetValue::Text,
            also: vec![],
            prose: vec![],
            applies: Applies::Always,
            target: None,
            bonus_type: None,
            print: true,
            pool: "class_feature".into(),
            tags: vec![],
            subject: Subject::Character,
            repeatable: false,
            granted_by: vec![],
            offers: None,
            grants: vec![Effect::GatedFactGrant {
                fact: Fact::Proficiency(ProfRef::WeaponGroup("simple".into())),
                when: Applies::Compare {
                    lhs: Expr::Var("vbd1b25ed3410aaeb".into()),
                    op: Cmp::Eq,
                    rhs: Expr::Const(0),
                },
            }],
            closure_complete: false,
            always_held: false,
            provenance: Provenance::default(),
        };

        assert_eq!(rule.var_ids(), vec!["vbd1b25ed3410aaeb".to_string()]);
    }

    /// `resolve_gated_fact_grant` (SD-36 Epic F1-2): the facts-collection half of the contract.
    /// A gate that decides plainly `Include` from the input counts the fact.
    #[test]
    fn a_decidable_true_gated_fact_grant_is_counted() {
        let package = SheetRulePackage::new();
        let held = HeldSet::default();
        let facts = CharacterFacts { level: 5, ..Default::default() };
        let fact = Fact::Proficiency(ProfRef::Weapon("Longsword".into()));
        let when = Applies::Compare { lhs: Expr::Level, op: Cmp::Gte, rhs: Expr::Const(1) };
        let resolved = resolve_gated_fact_grant(&fact, &when, &package, &held, &facts, EvalContext::default());
        assert_eq!(resolved, GatedFact::Granted(fact));
    }

    /// A gate that decides plainly `Exclude` withholds the fact silently -- never granted, and
    /// (per the paper-sheet doctrine this fixes) nothing to print either: the character simply
    /// does not meet the condition.
    #[test]
    fn a_decidable_false_gated_fact_grant_is_silently_withheld() {
        let package = SheetRulePackage::new();
        let held = HeldSet::default();
        let facts = CharacterFacts { level: 5, ..Default::default() };
        let fact = Fact::Proficiency(ProfRef::Weapon("Longsword".into()));
        let when = Applies::Compare { lhs: Expr::Level, op: Cmp::Gte, rhs: Expr::Const(99) };
        let resolved = resolve_gated_fact_grant(&fact, &when, &package, &held, &facts, EvalContext::default());
        assert_eq!(resolved, GatedFact::Excluded);
    }

    /// A gate the engine cannot decide from the input (same `MasterVar` shape
    /// `eq_gated_master_var_...`-style tests elsewhere in this module exercise) must NEVER be
    /// approximated as a granted proficiency: the fact is withheld and its condition text is
    /// returned for the paper sheet to print instead -- the exact hazard review finding 1 named
    /// (`docs/governance/no-stub-mvp-doctrine.md`).
    #[test]
    fn an_undecidable_gated_fact_grant_prints_its_condition_and_withholds_the_fact() {
        let package = SheetRulePackage::new();
        let held = HeldSet::default();
        let facts = CharacterFacts::default();
        let fact = Fact::Proficiency(ProfRef::Weapon("Katana".into()));
        let when = Applies::Compare { lhs: Expr::MasterVar(var_id("Something")), op: Cmp::Eq, rhs: Expr::Const(0) };
        let resolved = resolve_gated_fact_grant(&fact, &when, &package, &held, &facts, EvalContext::default());
        match resolved {
            GatedFact::Conditional { fact: f, condition } => {
                assert_eq!(f, Fact::Proficiency(ProfRef::Weapon("Katana".into())));
                assert!(!condition.is_empty(), "the condition prints as words, never a silent grant");
            }
            other => panic!("an undecidable gate must never be approximated as granted or silently dropped: {other:?}"),
        }
    }

    /// A held spell's stat-block slots read the caster level of the class the spell was chosen
    /// through (`SpellSelection::source_class_id`): Elowen's shape, Human Wizard 5 holding Fireball
    /// (Long: 400 ft. + 40 ft./level, CRB p.283) and Light (10 min./level, CRB p.304).
    #[test]
    fn a_held_spells_stat_block_slots_read_its_classs_caster_level() {
        let fixture = "case_id=wizard5-spells\nsource_package_id=pf1.core_rulebook\nrace_id=race:human\nclass_level=class:wizard:5\n\
            ability=strength:8\nability=dexterity:14\nability=constitution:13\nability=intelligence:18\nability=wisdom:12\nability=charisma:10\n\
            spell=Light:class:wizard:prepared\nspell=Fireball:class:wizard:prepared\n";
        let input = crate::rules_core::character_input::load_character_input_fixture(fixture).character_input.expect("the fixture loads");
        let computation = crate::rules_core::pilot_compute::compute_pilot_base_chassis(&input);
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("the converted package loads");
        let lines = render_sheet(package, &HeldSeed::from_record(&input), &CharacterFacts::from_character(&input, &computation));
        let prose = |label: &str| {
            lines.iter().find(|l| l.kind == "spell" && l.label == label).map(|l| l.prose.clone()).unwrap_or_else(|| panic!("{label} is held"))
        };
        assert!(prose("Fireball").lines().any(|l| l == "Range: 600 ft."), "Fireball at caster level 5: {}", prose("Fireball"));
        assert!(prose("Light").lines().any(|l| l == "Duration: 50 minutes"), "Light at caster level 5: {}", prose("Light"));
    }

    /// A held spell's `Holder` caster level is the class's caster level, not its class level: a
    /// Ranger 4 casts at caster level 1 (the chassis' `partial_caster.effective_caster_level`,
    /// level - 3), so Entangle (Long: 400 ft. + 40 ft./level, CRB p.278) reads 440 ft., not 560 ft.
    #[test]
    fn a_held_spells_holder_caster_level_is_the_classs_caster_level_not_its_level() {
        let fixture = "case_id=ranger4-spells\nsource_package_id=pf1.core_rulebook\nrace_id=race:human\nclass_level=class:ranger:4\n\
            ability=strength:14\nability=dexterity:16\nability=constitution:12\nability=intelligence:10\nability=wisdom:14\nability=charisma:8\n\
            spell=Entangle:class:ranger:prepared\n";
        let input = crate::rules_core::character_input::load_character_input_fixture(fixture).character_input.expect("the fixture loads");
        let computation = crate::rules_core::pilot_compute::compute_pilot_base_chassis(&input);
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("the converted package loads");
        let lines = render_sheet(package, &HeldSeed::from_record(&input), &CharacterFacts::from_character(&input, &computation));
        let prose = lines.iter().find(|l| l.kind == "spell" && l.label == "Entangle").map(|l| l.prose.clone()).expect("Entangle is held");
        assert!(prose.lines().any(|l| l == "Range: 440 ft."), "Entangle at ranger caster level 1: {prose}");
    }

    /// A creature race with no race record is held through its creature record, with what that
    /// grants: a gold dragon great wyrm (Dragon 30: age category 12, `floor((DragonLVL-6)/2)`,
    /// `b1_abilities_race.lst:484`) holds Luck, which its racial traits grant from age category 6,
    /// and a wyrmling (Dragon 8: age category 1) does not.
    #[test]
    fn a_creature_race_is_held_through_its_creature_record() {
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("the converted package loads");
        let held_luck = |dragon_levels: u8| {
            let fixture = format!(
                "case_id=gold-dragon\nsource_package_id=pf1.core_rulebook\nrace_id=race:dragon_gold\nclass_level=class:dragon:{dragon_levels}\n\
                ability=strength:10\nability=dexterity:10\nability=constitution:10\nability=intelligence:10\nability=wisdom:10\nability=charisma:10\n"
            );
            let input = crate::rules_core::character_input::load_character_input_fixture(&fixture).character_input.expect("the fixture loads");
            let held = held_set(package, &HeldSeed::from_record(&input), &CharacterFacts::from_record(&input));
            assert!(held.holds("bestiary:monster:dragon_gold"), "the creature record is held at Dragon {dragon_levels}");
            held.holds("bestiary:monster_ability:gold_dragon_luck")
        };
        assert_eq!((held_luck(30), held_luck(8)), (true, false));
    }

    /// A creature race's facts come from its creature row (`b1_races.lst:136`, Dragon (Gold):
    /// `RACETYPE:Dragon`, `RACESUBTYPE:Fire`, `CR:7`), and its challenge rating adds every held
    /// `BONUS:MISC|CR`: a great wyrm (Dragon 30, age category 12) holds the age rows 2 to 12
    /// (`ce_abilities_race.lst:1224-1234`, +16), so CR 23, and its `SR: CR+11` is 34, as PCGen prints.
    #[test]
    fn a_creature_races_type_subtype_and_challenge_rating_are_facts() {
        let package = crate::rules_core::sheet_rule_package::package().as_ref().expect("the converted package loads");
        let fixture = "case_id=gold-dragon\nsource_package_id=pf1.core_rulebook\nrace_id=race:dragon (gold)\nclass_level=class:dragon:30\n\
            ability=strength:10\nability=dexterity:10\nability=constitution:10\nability=intelligence:10\nability=wisdom:10\nability=charisma:10\n";
        let input = crate::rules_core::character_input::load_character_input_fixture(fixture).character_input.expect("the fixture loads");
        let computation = crate::rules_core::pilot_compute::compute_pilot_base_chassis(&input);
        for facts in [CharacterFacts::from_record(&input), CharacterFacts::from_character(&input, &computation)] {
            assert_eq!((facts.race_types.iter().map(String::as_str).collect::<Vec<_>>(), facts.race_subtypes.iter().map(String::as_str).collect::<Vec<_>>(), facts.challenge_rating), (vec!["Dragon"], vec!["Fire"], 7));
        }
        let facts = CharacterFacts::from_record(&input);
        let held = held_set(package, &HeldSeed::from_record(&input), &facts);
        assert_eq!(evaluate_expr(&Expr::ChallengeRating, &held, package, &facts, EvalContext::default()).trunc(), 23);
        let human = CharacterFacts::from_record(&crate::rules_core::character_input::load_character_input_fixture(&fixture.replace("dragon (gold)", "human")).character_input.unwrap());
        assert_eq!((human.race_types.len(), human.race_subtypes.len(), human.challenge_rating), (0, 0, 0), "a race with no creature row states none");
    }
}

/// SD-37 E2.1: the additive schema variants Starfinder 1e needs, and the gate that adding them
/// moved nothing in the Pathfinder package.
#[cfg(test)]
mod schema_variant_tests {
    use super::*;
    use crate::rules_core::game_system::GameSystem;
    use std::path::{Path, PathBuf};

    fn probe(value: SheetValue) -> SheetRule {
        SheetRule {
            id: "core_rulebook:class_feature:probe".into(),
            label: "Probe".into(),
            value,
            also: vec![],
            prose: vec![],
            applies: Applies::Always,
            target: None,
            bonus_type: None,
            print: true,
            pool: "special_ability".into(),
            tags: vec![],
            subject: Subject::Character,
            repeatable: false,
            granted_by: vec![],
            offers: None,
            grants: vec![],
            closure_complete: false,
            always_held: false,
            provenance: Provenance::default(),
        }
    }

    /// EAC, KAC, Stamina and Resolve are sheet totals of their own; each serialises as its bare
    /// variant name, like the unit targets PF already writes (`"Ac"`, `"Hp"`).
    #[test]
    fn starfinder_bonus_targets_round_trip_as_bare_names() {
        for (target, wire) in [
            (BonusTarget::Eac, "\"Eac\""),
            (BonusTarget::Kac, "\"Kac\""),
            (BonusTarget::Stamina, "\"Stamina\""),
            (BonusTarget::Resolve, "\"Resolve\""),
        ] {
            assert_eq!(serde_json::to_string(&target).unwrap(), wire);
            assert_eq!(serde_json::from_str::<BonusTarget>(wire).unwrap(), target);
        }
    }

    /// `KeyAbilityMod` reads the modifier of the ability the character's class names as key.
    #[test]
    fn key_ability_mod_reads_the_key_ability_modifier() {
        let facts = CharacterFacts { ability_mods: [0, 3, 1, 0, 0, 2], key_ability: Some(Ability::Cha), ..Default::default() };
        assert_eq!(evaluate_expr_from_facts(&Expr::KeyAbilityMod, &facts), Rat::int(2));
        let facts = CharacterFacts { key_ability: Some(Ability::Dex), ..facts };
        assert_eq!(evaluate_expr_from_facts(&Expr::KeyAbilityMod, &facts), Rat::int(3));
        assert_eq!(serde_json::to_string(&Expr::KeyAbilityMod).unwrap(), "\"KeyAbilityMod\"");
    }

    /// With no key ability recorded the value is not known: the line prints as words, never a
    /// hard 0 (the same rule `MasterLevel` follows).
    #[test]
    fn key_ability_mod_without_a_key_ability_prints_as_words() {
        let package = SheetRulePackage::new();
        let facts = CharacterFacts { ability_mods: [0, 3, 1, 0, 0, 2], ..Default::default() };
        let line = evaluate(&probe(SheetValue::Number(Expr::KeyAbilityMod)), &HeldSet::default(), &package, &facts, EvalContext::default());
        assert_eq!(line.value, SheetLineValue::Words);
    }

    /// The stacking types come from each system's game mode (`BONUSSTACKS`,
    /// `system/gameModes/<mode>/miscinfo.lst:17` at the pinned oracle): the two lists are
    /// equal today, and each system reads its own.
    #[test]
    fn stacking_types_are_keyed_by_system() {
        let oracle = ["Defense", "Dodge", "Circumstance", "Racial", "NotRanged", "NotFlatFooted"];
        assert_eq!(stacking_types(GameSystem::Pathfinder1e), &oracle[..]);
        assert_eq!(stacking_types(GameSystem::Starfinder1e), &oracle[..]);
        assert_eq!(stacking_types(GameSystem::Pathfinder1e), &STACKING_TYPES[..]);
        assert!(stacking_types(GameSystem::CyberpunkRed).is_empty());
        assert_eq!(SheetRulePackage::new().system(), GameSystem::Pathfinder1e);
        assert_eq!(SheetRulePackage::for_system(GameSystem::Starfinder1e).system(), GameSystem::Starfinder1e);
    }

    /// Starfinder spells have no arcane/divine split and run from level 0 to 6.
    #[test]
    fn the_starfinder_spell_kind_tops_out_at_sixth_level() {
        assert_eq!(serde_json::to_string(&SpellKind::Starfinder).unwrap(), "\"Starfinder\"");
        assert_eq!(SpellKind::Starfinder.max_spell_level(), 6);
        for pf in [SpellKind::Any, SpellKind::Arcane, SpellKind::Divine, SpellKind::Psychic] {
            assert_eq!(pf.max_spell_level(), 9);
        }
    }

    /// `CharacterFacts` carries the theme and the key ability; a PF character has neither.
    #[test]
    fn character_facts_carry_theme_and_key_ability() {
        let pf = CharacterFacts::default();
        assert_eq!((pf.theme.as_deref(), pf.key_ability), (None, None));
        let sf = CharacterFacts { theme: Some("ace_pilot".into()), key_ability: Some(Ability::Wis), ..Default::default() };
        assert_eq!((sf.theme.as_deref(), sf.key_ability), (Some("ace_pilot"), Some(Ability::Wis)));
    }

    fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
            let path = entry.unwrap().path();
            if path.is_dir() {
                json_files(&path, out);
            } else if path.extension().is_some_and(|x| x == "json") {
                out.push(path);
            }
        }
    }

    /// The E2.1 gate: every schema file of the Pathfinder package -- each rule file
    /// (`<book>/<kind>/<slug>.json`, a `Vec<SheetRule>`) and each variable table
    /// (`_vars/<VarId>.json`) -- deserialises with the extended types and re-serialises to the
    /// exact bytes on disk, in the converter's own output form (`serde_json::to_string` + `\n`,
    /// `pcgen_import::sheet_rule::render`). The ledgers (`_refused.json`, `_report.json`,
    /// `_tokens.json`, `_defects/`) are not `SheetRule` data and are not read.
    #[test]
    fn every_pathfinder_sheet_rule_file_round_trips_byte_equal() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(GameSystem::Pathfinder1e.sheet_rules_relative().expect("Pathfinder has a sheet-rule package"));
        let mut files = Vec::new();
        json_files(&root, &mut files);
        files.sort();
        let (mut rule_files, mut var_files, mut ledgers) = (0usize, 0usize, 0usize);
        let mut drift: Vec<String> = Vec::new();
        for path in &files {
            let rel = path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            let bytes = std::fs::read_to_string(path).unwrap();
            let again = if rel.starts_with("_vars/") {
                var_files += 1;
                let table: VarTable = serde_json::from_str(&bytes).unwrap_or_else(|e| panic!("{rel}: {e}"));
                serde_json::to_string(&table).unwrap()
            } else if rel.starts_with('_') {
                ledgers += 1;
                continue;
            } else {
                rule_files += 1;
                let rules: Vec<SheetRule> = serde_json::from_str(&bytes).unwrap_or_else(|e| panic!("{rel}: {e}"));
                serde_json::to_string(&rules).unwrap()
            };
            if again + "\n" != bytes {
                drift.push(rel);
            }
        }
        eprintln!("round-trip: {rule_files} rule files, {var_files} var tables, {ledgers} ledgers skipped, {} drifted", drift.len());
        assert!(rule_files > 40_000 && var_files > 6_000, "the package is generated: {rule_files} rule files, {var_files} var tables");
        assert!(drift.is_empty(), "{} files drift on a round trip, first: {:?}", drift.len(), &drift[..drift.len().min(5)]);
    }
}

/// SD-37 E2.2: the published JSON Schemas under `schemas/rules/`, generated from the serde types
/// above. `RULES_SCHEMA_OUT=<dir>` writes them there (the `rules-schema-check` stage regenerates
/// into a scratch directory and diffs it against the published files); without it the test fails
/// when a published file differs from what the types generate now.
#[cfg(test)]
mod schema_publish_tests {
    use super::*;
    use schemars::{JsonSchema, schema_for};
    use std::path::PathBuf;

    fn render<T: JsonSchema>() -> String {
        let mut text = serde_json::to_string_pretty(&schema_for!(T)).expect("a schema serialises");
        text.push('\n');
        text
    }

    /// Published file name -> generated text. Every root type a package file deserialises into.
    fn generated() -> Vec<(&'static str, String)> {
        vec![
            ("sheet_rule.schema.json", render::<SheetRule>()),
            ("var_table.schema.json", render::<VarTable>()),
            // SD-37 E4a.1: the rules_tables data package (one file per table; rows typed per
            // table by the row types' own derives). Same settings and formatting as `render`.
            ("rules_tables.schema.json", {
                let mut text = serde_json::to_string_pretty(&crate::rules_core::rules_data_package::package_schema())
                    .expect("a schema serialises");
                text.push('\n');
                text
            }),
        ]
    }

    fn published_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schemas").join("rules")
    }

    #[test]
    fn published_schemas_match_the_serde_types() {
        if let Ok(out) = std::env::var("RULES_SCHEMA_OUT") {
            let out = PathBuf::from(out);
            std::fs::create_dir_all(&out).expect("create the output directory");
            for (name, text) in generated() {
                std::fs::write(out.join(name), text).expect("write a schema");
            }
            return;
        }
        for (name, text) in generated() {
            let on_disk = std::fs::read_to_string(published_dir().join(name))
                .unwrap_or_else(|e| panic!("schemas/rules/{name} is not published: {e}"));
            assert!(on_disk == text, "schemas/rules/{name} drifts from the serde types; regenerate with RULES_SCHEMA_OUT");
        }
    }

    #[test]
    fn the_schema_names_the_starfinder_variants_and_every_shape_the_package_uses() {
        let rule = render::<SheetRule>();
        for variant in ["Eac", "Kac", "Stamina", "Resolve", "KeyAbilityMod", "Starfinder"] {
            assert!(rule.contains(&format!("\"{variant}\"")), "SheetRule schema lacks the {variant} variant");
        }
        let table = render::<VarTable>();
        assert!(table.contains("\"declared_by\"") && table.contains("\"contributions\""));
    }

    /// Every top-level key of every sampled real rule file is a property the schema declares, and
    /// every property the schema requires is present: the schema describes the package on disk,
    /// not only the types.
    #[test]
    fn sampled_package_files_agree_with_the_schema_at_the_top_level() {
        let schema: serde_json::Value = serde_json::from_str(&render::<SheetRule>()).unwrap();
        let props = schema["properties"].as_object().expect("properties");
        let required: Vec<&str> = schema["required"].as_array().expect("required").iter().filter_map(|v| v.as_str()).collect();
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data").join("sheet_rules");
        let mut seen = 0usize;
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("read dir").flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if path.is_dir() {
                    if !name.starts_with('_') {
                        stack.push(path);
                    }
                } else if name.ends_with(".json") && !name.starts_with('_') {
                    seen += 1;
                    if !seen.is_multiple_of(97) {
                        continue;
                    }
                    let rules: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
                    for rule in rules {
                        let obj = rule.as_object().expect("a rule is an object");
                        for key in obj.keys() {
                            assert!(props.contains_key(key), "{}: key {key} is not in the schema", path.display());
                        }
                        for key in &required {
                            assert!(obj.contains_key(*key), "{}: required key {key} is absent", path.display());
                        }
                    }
                }
            }
        }
        assert!(seen > 40_000, "walked {seen} rule files");
    }
}
