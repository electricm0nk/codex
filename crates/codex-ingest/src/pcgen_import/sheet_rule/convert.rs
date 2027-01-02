//! One record's closure -> its `SheetRule`(s), or a refusal per token type.
//!
//! The walk is one pass over the closure rows in application order (`.COPY=` base, own rows,
//! level lines, `.MOD` rows). Every token head is routed through the transcribed table
//! (`table::row_for_head`): a `Refuse` row refuses the record under that row's `token_type`; a
//! head with no row refuses it as `unmapped:<HEAD>`; every other row is converted by the arm
//! that cites it below. A formula, gate, or prose refusal bubbles up as its own token type.

use std::collections::{BTreeMap, BTreeSet};

use super::closure::{Closure, ClosureRowKind, PinnedTree, RowRef};
use super::ctx::{parse_bonus_type, slug, split_gates, split_top_level, CorpusIndex, RecordCtx, RecordRef, RuleLookup};
use super::formula::{convert_formula, integer_literal};
use super::prereq::{convert_pre_token, resolve_holdable_rule, resolve_holdable_rule_with_option};
use super::prose::{convert_desc_like, convert_labelled, convert_positional, decode_entities, expand_output_name, pi_hit, strip_editorial_not_implemented_markers};
use super::table::{row_for_head, MapsTo};
use super::weapon_membership::{self, WeaponMembershipIndex};
use codex::rules_core::game_system::GameSystem;
use codex::rules_core::sheet_rule::*;

pub const CONVERTER_VERSION: &str = "sheet_rule_convert/0.16.0";

/// `Effect::FactDeclare` name on an item that multiplies a casting type's (or a class's) spells
/// per day of one level (`BONUS:SPELLCASTMULT|TYPE=Arcane;LEVEL=1|2`, Ring of Wizardry I):
/// `<type or class>|<spell level>|<multiplier>`.
pub const SPELL_CAST_MULTIPLIER_FACT: &str = "SpellCastMultiplier";

/// The result of converting one record.
#[derive(Debug, Default)]
pub struct Converted {
    pub rules: Vec<SheetRule>,
    /// Grant edges this record hands to OTHER rules: `(target rule id, grant)`.
    pub grants_out: Vec<(RuleId, Grant)>,
    /// SD-37 E5.4: the Starfinder `ABILITY:<cat>|AUTOMATIC|<key>` grants among `grants_out`,
    /// `(target rule id, grant)`. PCGen holds an automatic grant's target whatever the target's
    /// own prerequisites say (`decisions.md §21(c)`), so the target's gate also admits "this
    /// grant holds" (`super::waive_automatic_grant_prerequisites`).
    pub automatic_grants: Vec<(RuleId, Grant)>,
    /// Contributions to cross-record variable tables: `(VarId, name upper, contribution)`.
    pub var_contribs: Vec<(VarId, String, VarContribution)>,
    /// Names this record's own rows declare.
    pub var_declares: Vec<(VarId, String)>,
    pub refusals: BTreeSet<String>,
    /// Token shapes the converter could not lower but that do NOT refuse the record
    /// (SD-35 AT-35-E3-001): the record converts and prints its words.
    pub degradations: BTreeSet<String>,
    /// The token census (SD-35 AT-35-E2-004): every mapping-table row key this record's closure
    /// exercised (`unmapped:<HEAD>` / `BONUS:<SUB>` when the table has none).
    pub tokens: BTreeSet<String>,
    /// Refusal shape -> the token type(s) it arose under.
    pub refusal_under: BTreeMap<String, BTreeSet<String>>,
    /// Degradation shape -> the token type(s) it arose under.
    pub degraded_under: BTreeMap<String, BTreeSet<String>>,
    pub defects: BTreeMap<String, Vec<String>>,
    pub var_names: BTreeMap<VarId, String>,
    /// Variable ids with the source name's ORIGINAL case -- the input to the printed label.
    pub var_labels: BTreeMap<VarId, String>,
}

/// The census key for one token: its mapping-table row's `token_type`, else the same
/// `BONUS:<SUB>` / `unmapped:<HEAD>` string the refusal would carry. A PI-redacted head is
/// `[redacted PI] token`.
pub fn token_key(key: &str, value: &str) -> String {
    if key.starts_with("[redacted") {
        return "[redacted PI] token".to_string();
    }
    match row_for_head(key, value) {
        Some(r) => r.token_type.to_string(),
        None if key == "BONUS" => {
            let sub = value.split('|').next().unwrap_or("").split('=').next().unwrap_or("").trim();
            format!("BONUS:{sub}")
        }
        None => format!("unmapped:{key}"),
    }
}

/// A value line the record yields (principal first).
struct Line {
    /// SD-36 Epic E CONV-05: the per-occurrence sequence number ([`RecordCtx::current_seq`])
    /// active when this line was pushed (`None` for the no-token single-line fallback), so a
    /// sibling ROW's degradation -- even one sharing the same generic census `under` key, like
    /// two different `TEMPBONUS` rows on one record -- wipes only the line(s) that occurrence
    /// itself pushed, never a different occurrence's already-successful line.
    seq: Option<usize>,
    suffix: Option<String>,
    label: String,
    value: SheetValue,
    also: Vec<(ValueRole, SheetValue)>,
    target: Option<BonusTarget>,
    bonus_type: Option<BonusType>,
    applies: Applies,
    prose: Vec<ProseSegment>,
}

struct Acc {
    category: String,
    tags: Vec<String>,
    print: bool,
    repeatable: bool,
    output_name: Option<String>,
    desc: Vec<ProseSegment>,
    benefit: Vec<ProseSegment>,
    special: Vec<ProseSegment>,
    aspects: BTreeMap<String, Vec<ProseSegment>>,
    when_active: Vec<ProseSegment>,
    stat_block: Vec<ProseSegment>,
    gates: Vec<Applies>,
    lines: Vec<Line>,
    also: Vec<(ValueRole, SheetValue)>,
    check_type: Option<String>,
    check_count: Option<Expr>,
    offers: Option<Choice>,
    select_count: Option<Expr>,
    grants: Vec<Effect>,
    granted_by: Vec<Grant>,
    /// The correction rows this record grants ([`correction_rules`]).
    correction_grants: Vec<(RowRef, Grant)>,
    subject: Subject,
    desc_redacted: bool,
    tempdesc_seen: bool,
    /// SD-36 F1c-5 (D8): the variable pools (variable name, original case) this record's own
    /// `BONUS:VAR` rows raise, in row order.
    pool_picks: Vec<String>,
    /// SD-37 E4.4: spell-hop lines (`internal_spell_known_grants`), kept apart from `lines` so a
    /// line numbered by `lines.len()` (`#bonus<n>`) keeps its id; appended after every other line.
    sf_spell_hop_lines: Vec<Line>,
    /// A class's `KNOWNSPELLS:<name>` spells and its `SPELLLIST` classes (`known_spell_lines`).
    known_spells: Vec<String>,
    spell_lists: Vec<String>,
    /// The armour lines an item's built-in equipment modifiers lend it (`EQMOD:`), kept apart
    /// like the spell-hop lines and appended after the item's own lines, numbered there: no own
    /// line's id moves, and the order the item's rows state `EQMOD:` in does not move them.
    eqmod_armour_lines: Vec<Line>,
    /// A creature's one named spellcasting class (`ADD:SPELLCASTER|<class>`): the level of that
    /// class it adds, kept apart like the armour lines and appended after the record's own lines.
    spellcaster_lines: Vec<Line>,
    /// SD-37 E6.2: a selection hop's ability-pool lines (`internal_hop_ability_pools`), siblings
    /// pushed after the principal and label rules (like E4.1's `#race_hp`), so no existing
    /// line's id, label or value moves.
    sf_hop_pool_lines: Vec<Line>,
    /// A firearm's misfire value (`SPROP:Misfire 1-2 (5 ft.)` -> `1-2`) and capacity (the most
    /// shots its `CONTAINS:` row loads, `CONTAINS:1|FirearmCartridge=4` -> 4), printed as its
    /// `Misfire` and `Capacity` stat-block lines when the record is tagged `Firearm`.
    firearm_misfire: Option<String>,
    firearm_capacity: Option<u32>,
    /// A firearm's `FUMBLERANGE:` value (`FUMBLERANGE:1-2` -> `1-2`): its misfire where no `SPROP` states one.
    firearm_fumble_range: Option<String>,
    /// The suffixes of the natural-attack lines PCGen types `NaturalSecondary`; each such rule
    /// carries that tag, so the sheet knows a secondary natural attack (Multiattack reads it).
    natural_secondary: Vec<String>,
}

/// A die literal with an optional flat modifier: `"1d8"` -> `("1d8", None)`, `"1d8+2"` ->
/// `("1d8", Some(Const(2)))`; `None` for anything that is not `NdM[+-K]`.
pub fn dice_literal(s: &str) -> Option<(String, Option<Expr>)> {
    let t = s.trim();
    let (dice, modifier) = match t.find(['+', '-']) {
        Some(i) if i > 0 => (&t[..i], Some(&t[i..])),
        _ => (t, None),
    };
    let (n, m) = dice.split_once('d')?;
    if n.is_empty() || m.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) || !m.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let modifier = match modifier {
        Some(mv) => Some(Expr::Const(mv.replace('+', "").parse::<i32>().ok()?)),
        None => None,
    };
    Some((dice.to_string(), modifier))
}

fn save_of(name: &str) -> Option<Save> {
    match name.trim().to_ascii_uppercase().as_str() {
        "FORTITUDE" | "FORT" => Some(Save::Fortitude),
        "REFLEX" | "REF" => Some(Save::Reflex),
        "WILL" => Some(Save::Will),
        _ => None,
    }
}

fn scope_of(ctx: &RecordCtx, target: &str) -> Scope {
    let t = target.trim();
    if t.contains("%LIST") || t.contains("%CHOICE") {
        return Scope::Chosen(ctx.choice_id.clone().unwrap_or_else(|| ctx.record.id.clone()));
    }
    if let Some(x) = t.strip_prefix("SCHOOL.") {
        Scope::School(x.to_string())
    } else if let Some(x) = t.strip_prefix("SUBSCHOOL.") {
        Scope::Subschool(x.to_string())
    } else if let Some(x) = t.strip_prefix("DESCRIPTOR.") {
        Scope::Descriptor(x.to_string())
    } else if let Some(x) = t.strip_prefix("CLASS.") {
        Scope::Class(ctx.class_id(x))
    } else if let Some(x) = t.strip_prefix("SPELL.") {
        if x == "%LIST" || x == "%CHOICE" {
            Scope::Chosen(ctx.choice_id.clone().unwrap_or_else(|| ctx.record.id.clone()))
        } else {
            Scope::Spell(x.to_string())
        }
    } else if t.eq_ignore_ascii_case("ALLSPELLS") || t.eq_ignore_ascii_case("ALL") {
        Scope::All
    } else if t.contains("%LIST") || t.contains("%CHOICE") {
        Scope::Chosen(ctx.choice_id.clone().unwrap_or_else(|| ctx.record.id.clone()))
    } else {
        Scope::Class(ctx.class_id(t))
    }
}

fn weapon_ref(ctx: &RecordCtx, name: &str) -> WeaponRef {
    let n = name.trim();
    if n.contains("%LIST") || n.contains("%CHOICE") {
        WeaponRef::Chosen(ctx.choice_id.clone().unwrap_or_else(|| ctx.record.id.clone()))
    } else if let Some(g) = n.strip_prefix("TYPE.").or_else(|| n.strip_prefix("TYPE=")) {
        WeaponRef::Group(g.to_string())
    } else {
        WeaponRef::Named(n.to_string())
    }
}

/// SD-37 E3.4: a record a Starfinder record names (a language it grants, a weapon it bonuses or
/// is proficient with) prints on the sheet, so the name is screened. A product-identity name
/// (`Castrovelian`, `Skyfire sword (tactical)`) becomes the named record's own name -- matched by
/// the row's name field or its `KEY:` -- which the corpus already renamed
/// (`pcgen_import::sf_corpus`), so the reference still meets its record; a name no record of
/// `kind` declares is withheld. Pathfinder names are unchanged.
fn sf_screened_record_name(ctx: &mut RecordCtx, kind: &str, name: &str) -> Option<String> {
    if ctx.tree.system == GameSystem::Pathfinder1e || pi_hit(ctx.tree.system, name).is_none() {
        return Some(name.to_string());
    }
    let declared = ctx.index.records.iter().find(|r| {
        r.kind == kind
            && ctx.tree.file_index(&r.rel_path).is_some_and(|file| {
                r.line > 0 && r.line <= ctx.tree.files[file].lines.len() && {
                    // The row's own name field (before any `.COPY=`) or its `KEY:`.
                    let row = ctx.tree.row_text(super::closure::RowRef { file, line: r.line });
                    let head = super::closure::tokenize_row(row).0;
                    head.split(".COPY=").next().unwrap_or(&head).trim().eq_ignore_ascii_case(name.trim())
                        || super::closure::row_identity(row).key.eq_ignore_ascii_case(name.trim())
                }
            })
    });
    match declared {
        Some(r) => Some(r.name.clone()),
        None => {
            ctx.pi_term_hits.push(format!("{kind} name"));
            None
        }
    }
}

/// SD-37 E3.4: the formula-system heads a Starfinder record carries (`MODIFY:`, `MODIFYOTHER:`,
/// and `PART:<n>|MODIFY:...` on a weapon), lowered by [`convert_sf_formula_token`]. Pathfinder's
/// 35 `MODIFY*` tokens keep their table reading (`unmapped:<HEAD>`), so its package is unmoved.
fn sf_formula_head(system: GameSystem, key: &str) -> bool {
    system != GameSystem::Pathfinder1e && matches!(key, "MODIFY" | "MODIFYOTHER" | "PART")
}

/// SD-37 E3.5: a Starfinder row whose token was glued onto the previous one with a space instead
/// of a tab (`saa_abilities.lst:102`, `BONUS:VAR|DarkvisionRange|60|TYPE=Base BONUS:VAR|...`;
/// `scom_spells.lst:13`, `SOURCEPAGE: pg. 134 DESC:...`) is read as the two tokens it is. Only the
/// heads measured glued in the eight converted books are split (`BONUS`, `DESC`; 2 rows), and
/// never inside a prose token, whose words may contain anything. A Pathfinder row splits only a
/// glued `SPROP:` (`aa_equip_arms_armor.lst:13`, Rosewood: `BONUS:COMBAT|AC|2|TYPE=Armor SPROP: Must
/// be watered each day.`, whose bonus type otherwise reads `Armor SPROP: ...` and reaches no AC).
fn unglued(system: GameSystem, tokens: &[(String, String)]) -> std::borrow::Cow<'_, [(String, String)]> {
    let glued_heads: &[&str] = if system == GameSystem::Pathfinder1e { &[" SPROP:"] } else { &[" BONUS:", " DESC:"] };
    const PROSE_HEADS: [&str; 6] = ["DESC", "BENEFIT", "TEMPDESC", "ASPECT", "SPROP", "INFOTEXT"];
    let glued = |k: &str, v: &str| !PROSE_HEADS.contains(&k.trim()) && glued_heads.iter().any(|h| v.contains(h));
    if !tokens.iter().any(|(k, v)| glued(k, v)) {
        return std::borrow::Cow::Borrowed(tokens);
    }
    let mut out = Vec::with_capacity(tokens.len() + 1);
    for (k, v) in tokens {
        let (mut key, mut rest) = (k.clone(), v.as_str());
        while !PROSE_HEADS.contains(&key.trim())
            && let Some((at, head)) = glued_heads.iter().filter_map(|h| rest.find(h).map(|i| (i, *h))).min_by_key(|(i, _)| *i)
        {
            out.push((key, rest[..at].trim_end().to_string()));
            key = head.trim().trim_end_matches(':').to_string();
            rest = &rest[at + head.len()..];
        }
        out.push((key, rest.to_string()));
    }
    std::borrow::Cow::Owned(out)
}

/// The Windows-1252 byte a character stands for when UTF-8 was read as 1252: `0x80..=0xFF`, or
/// `None` (ASCII, or not a 1252 character). The five bytes 1252 leaves undefined decode to the C1
/// control of the same number (`scr_spells.lst:56`'s closing quote ends in U+009D).
fn cp1252_byte(c: char) -> Option<u8> {
    const HIGH: [(char, u8); 27] = [
        ('\u{20ac}', 0x80), ('\u{201a}', 0x82), ('\u{192}', 0x83), ('\u{201e}', 0x84), ('\u{2026}', 0x85),
        ('\u{2020}', 0x86), ('\u{2021}', 0x87), ('\u{2c6}', 0x88), ('\u{2030}', 0x89), ('\u{160}', 0x8a),
        ('\u{2039}', 0x8b), ('\u{152}', 0x8c), ('\u{17d}', 0x8e), ('\u{2018}', 0x91), ('\u{2019}', 0x92),
        ('\u{201c}', 0x93), ('\u{201d}', 0x94), ('\u{2022}', 0x95), ('\u{2013}', 0x96), ('\u{2014}', 0x97),
        ('\u{2dc}', 0x98), ('\u{2122}', 0x99), ('\u{161}', 0x9a), ('\u{203a}', 0x9b), ('\u{153}', 0x9c),
        ('\u{17e}', 0x9e), ('\u{178}', 0x9f),
    ];
    match u32::from(c) {
        n @ (0x81 | 0x8d | 0x8f | 0x90 | 0x9d | 0xa0..=0xff) => u8::try_from(n).ok(),
        _ => HIGH.iter().find(|(h, _)| *h == c).map(|(_, b)| *b),
    }
}

/// SD-37 E5.2: Starfinder text the pinned oracle stores as UTF-8 that was once read as
/// Windows-1252 and written back (`scr_spells.lst:56`, *Detect Thoughts*: `â€œListenâ€` + U+009D;
/// 87 records over the eight books, 81 of them spells) is read as the characters it encodes:
///
/// - every run of 1252 characters that spells one valid UTF-8 sequence is that sequence's
///   character (`â€™` -> `’`, `Â°` -> `°`);
/// - three shapes lost a byte to a later clean-up and are mapped by what is left: `â€"` (an en or
///   em dash whose 1252 curly quote was straightened) is `–` before a digit (`â€"4 penalty`) and
///   `—` otherwise (`DR 5/â€"`); `Â` before a space is a no-break space written as a space; `Ã-`
///   is `×` (its 1252 em dash written `-`; `animate_dead`'s "1,000 credits Ã- the total CR").
///
/// Text with none of the three lead characters (`â`, `Â`, `Ã`) is returned as it is; real
/// non-ASCII text (`–2`, `—`, `×`, `°`) never forms a valid sequence and is unchanged.
fn sf_unmisdecoded(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains(['\u{e2}', '\u{c2}', '\u{c3}']) {
        return std::borrow::Cow::Borrowed(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i..].starts_with(&['\u{e2}', '\u{20ac}', '"']) {
            let digit = chars.get(i + 3).is_some_and(char::is_ascii_digit);
            out.push(if digit { '\u{2013}' } else { '\u{2014}' });
            i += 3;
            continue;
        }
        if let Some(lead @ 0xc2..=0xf4) = cp1252_byte(chars[i]) {
            let n = match lead {
                0xc2..=0xdf => 2,
                0xe0..=0xef => 3,
                _ => 4,
            };
            let bytes: Option<Vec<u8>> = chars.get(i..i + n).map(|run| run.iter().filter_map(|c| cp1252_byte(*c)).collect());
            if let Some(decoded) = bytes.filter(|b| b.len() == n).and_then(|b| String::from_utf8(b).ok()) {
                out.push_str(&decoded);
                i += n;
                continue;
            }
        }
        match (chars[i], chars.get(i + 1)) {
            ('\u{c2}', Some(' ')) => {}
            ('\u{c3}', Some('-')) => {
                out.push('\u{d7}');
                i += 1;
            }
            (c, _) => out.push(c),
        }
        i += 1;
    }
    if out == text {
        std::borrow::Cow::Borrowed(text)
    } else {
        std::borrow::Cow::Owned(out)
    }
}

/// [`sf_unmisdecoded`] over every token value of a Starfinder row. Pathfinder rows are unchanged.
fn sf_text_repaired(system: GameSystem, tokens: &[(String, String)]) -> std::borrow::Cow<'_, [(String, String)]> {
    if system == GameSystem::Pathfinder1e || !tokens.iter().any(|(_, v)| matches!(sf_unmisdecoded(v), std::borrow::Cow::Owned(_))) {
        return std::borrow::Cow::Borrowed(tokens);
    }
    std::borrow::Cow::Owned(tokens.iter().map(|(k, v)| (k.clone(), sf_unmisdecoded(v).into_owned())).collect())
}

/// SD-37 E3.5: the prerequisite heads the seven wide books carry that the transcribed Pathfinder
/// table (`table.rs`, SD-35's JSON) has no row for. They convert through
/// [`super::prereq::convert_pre_token`]: `PREATT` (a base-attack floor) in both systems,
/// `PREHANDS` and `PREREACH` for Starfinder only.
fn sf_prereq_head(system: GameSystem, key: &str) -> bool {
    key == "PREATT" || (system != GameSystem::Pathfinder1e && matches!(key, "PREHANDS" | "PREREACH"))
}

/// SD-37 E3.4: one Starfinder formula-system token, by its variable's sheet role
/// ([`super::formula_system::VARIABLE_ROLES`], E3.2) -- the paper-sheet rule (`decisions.md §5`):
///
/// - a **print** role prints one stat-block row with the literal the token states (`Item level
///   3`, `Upgrade slots 1`, a weapon's `Damage 1d6`; `ADD` prints signed, `+1`). Dice stay
///   literal. A value that is a formula, or an operator other than `SET`/`ADD`, degrades by name;
/// - a **compute** role is lowered only where it is a term of a sheet total the record itself
///   adds to: `MODIFYOTHER:PC.MOVEMENT|<mode>|Speed|ADD|<n>` (armour's speed adjustment) is a
///   [`BonusTarget::Speed`] line. Every other compute role (ability scores and modifiers, set by
///   the stat definitions, which are not records) degrades by name.
fn convert_sf_formula_token(ctx: &mut RecordCtx, acc: &mut Acc, key: &str, value: &str) -> Result<(), String> {
    use super::formula_system::{SheetUse, VARIABLE_ROLES};
    let fields: Vec<&str> = value.split('|').map(str::trim).collect();
    // (variable, operator, value, the MODIFYOTHER grouping)
    let (var, op, val, grouping) = match key {
        "MODIFY" if fields.len() >= 3 => (fields[0], fields[1], fields[2], None),
        "MODIFYOTHER" if fields.len() >= 5 => (fields[2], fields[3], fields[4], Some((fields[0], fields[1]))),
        "PART" => match fields.get(1).and_then(|f| f.strip_prefix("MODIFY:")) {
            Some(v) if fields.len() >= 4 => (v, fields[2], fields[3], None),
            _ => return Err("PART (only a MODIFY: part is read)".into()),
        },
        _ => return Err(format!("{key} (shape)")),
    };
    let Some((_, role, sheet)) = VARIABLE_ROLES.iter().find(|(name, _, _)| name.eq_ignore_ascii_case(var)) else {
        return Err(format!("{key} (variable {var} has no sheet role)"));
    };
    match sheet {
        SheetUse::Print => {
            let label = sf_print_role_label(role).ok_or_else(|| format!("{key} (print role {role} has no sheet label)"))?;
            // Two literal shapes the races carry: the body-plan flag (`RaceType_Humanoid|SET|True`)
            // and the space a race occupies as a `width,depth` pair in feet (`Face|SET|10,10`).
            let shaped = match (*role, op) {
                ("humanoid_body_plan", "SET") if val.eq_ignore_ascii_case("true") => Some("humanoid".to_string()),
                ("space", "SET") => val.split_once(',').and_then(|(w, d)| {
                    let (w, d) = (w.trim(), d.trim());
                    let feet = |s: &str| s.parse::<f64>().is_ok_and(|x| x.is_finite() && x >= 0.0);
                    (feet(w) && feet(d)).then(|| if w == d { format!("{w} ft.") } else { format!("{w} ft. by {d} ft.") })
                }),
                _ => None,
            };
            if let Some(text) = shaped {
                push_stat(acc, label, vec![ProsePiece::Text(text)]);
                return Ok(());
            }
            let literal = val.parse::<i64>().is_ok() || is_dice_literal(val);
            if !literal {
                return Err(format!("{key} ({role} value is a formula; a printed value is a literal)"));
            }
            let text = match op {
                "SET" => val.to_string(),
                "ADD" if val.starts_with('-') => val.to_string(),
                "ADD" => format!("+{val}"),
                other => return Err(format!("{key} ({role} operator {other})")),
            };
            push_stat(acc, label, vec![ProsePiece::Text(text)]);
            Ok(())
        }
        SheetUse::Compute => match (*role, op, grouping) {
            ("movement_speed", "ADD", Some((scope, mode))) if scope.eq_ignore_ascii_case("PC.MOVEMENT") => {
                let n = super::formula::integer_literal(val).ok_or_else(|| format!("{key} (movement_speed value {val} is not an integer)"))?;
                acc.lines.push(Line {
                    seq: ctx.current_seq,
                    suffix: Some(format!("speed{}", acc.lines.len())),
                    label: format!("{} ({} speed)", ctx.record.name, mode.to_ascii_lowercase()),
                    value: SheetValue::Number(Expr::Const(n)),
                    also: Vec::new(),
                    target: Some(BonusTarget::Speed(mode.to_string())),
                    bonus_type: None,
                    applies: Applies::Always,
                    prose: Vec::new(),
                });
                Ok(())
            }
            (role, op, _) => Err(format!("{key} (compute role {role} {op} is not a term this record adds)")),
        },
    }
}

/// The stat-block label a printed formula-system role carries.
fn sf_print_role_label(role: &str) -> Option<&'static str> {
    Some(match role {
        "item_level" => "Item level",
        "armor_upgrade_slots" => "Upgrade slots",
        "armor_weapon_slots" => "Weapon slots",
        "upgrade_slots_used" => "Upgrade slots used",
        "android_upgrade_slots_used" => "Android upgrade slots used",
        "aeon_upgrade_slots" => "Aeon upgrade slots",
        "weapon_damage" => "Damage",
        "space" => "Space",
        "reach" => "Reach",
        "hands" => "Hands",
        "legs" => "Legs",
        "humanoid_body_plan" => "Body plan",
        _ => return None,
    })
}

/// `1d6`, `2d10`, `1d4+1`: a dice literal (`DICE` format).
fn is_dice_literal(s: &str) -> bool {
    let (dice, plus) = match s.split_once('+') {
        Some((d, p)) => (d, Some(p)),
        None => (s, None),
    };
    let ok_dice = dice.split_once('d').is_some_and(|(n, d)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    ok_dice && plus.is_none_or(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// The record a Starfinder mapping-table term names as its carrier: its own row's declaration
/// in the pinned tree (`KEY:` else the name field), never the corpus record's key, which a
/// product-identity record replaces with its coordinate's Codex-neutral name; `CLASS:<key>` for a
/// class.
fn sf_mapping_carrier(ctx: &RecordCtx) -> String {
    let own_key = ctx
        .tree
        .file_index(&ctx.record.rel_path)
        .filter(|f| ctx.record.line > 0 && ctx.record.line <= ctx.tree.files[*f].lines.len())
        .map(|file| super::closure::row_identity(ctx.tree.row_text(super::closure::RowRef { file, line: ctx.record.line })).key)
        .filter(|k| !k.is_empty())
        .unwrap_or_else(|| ctx.record.key.to_ascii_uppercase());
    if ctx.record.kind == "class" { format!("CLASS:{own_key}") } else { own_key }
}

/// SD-37 E3.4: the Starfinder reading of the two overloaded bonus heads (`decisions.md §8`).
/// `None` for every other head and for every Pathfinder record, which keep [`bonus_targets`].
///
/// - `BONUS:HP|<pool>|<value>` feeds the pool the SF mapping table's row names
///   ([`super::sf_mapping::hp_pool_row`]): `hit_points` -> [`BonusTarget::Hp`], `stamina` ->
///   [`BonusTarget::Stamina`]. A token no table term claims degrades by name -- never the
///   Pathfinder reading, which put both pools into hit points.
/// - `BONUS:COMBAT|AC|...|TYPE=<t>` feeds each armour-class split ([`BonusTarget::Eac`],
///   [`BonusTarget::Kac`]) whose game-mode `ACTYPE` row does not remove type `<t>`
///   ([`PinnedTree::armor_class_split`]); an untyped bonus feeds both. Other `COMBAT` targets on
///   the same token keep their Pathfinder reading.
fn sf_bonus_targets(ctx: &mut RecordCtx, sub: &str, target: &str, value: &str, bonus_type: Option<&BonusType>) -> Result<Option<Vec<(BonusTarget, String)>>, String> {
    if ctx.tree.system == GameSystem::Pathfinder1e {
        return Ok(None);
    }
    match sub {
        "HP" => {
            let table = super::sf_mapping::converter_table().map_err(|e| format!("BONUS:HP (the Starfinder mapping table does not load: {e})"))?;
            // The carrier is named by its own row's declaration in the pinned tree (`KEY:` else
            // the name field), never by the corpus record's key, which a product-identity record
            // replaces with its coordinate's Codex-neutral name.
            let carrier = sf_mapping_carrier(ctx);
            let pool = target.trim();
            match super::sf_mapping::hp_pool_row(table, &carrier, pool, value) {
                Some("hit_points") => Ok(Some(vec![(BonusTarget::Hp, "hit points".into())])),
                Some("stamina") => Ok(Some(vec![(BonusTarget::Stamina, "Stamina Points".into())])),
                // SD-37 E5.4: the drone class's `-1` cancels its one `HD:1` level (the table's
                // `hit_die_offset` row); neither prints, so the drone's hit points are its
                // `hit_points` term alone (the SRD drone table).
                Some("hit_die_offset") => Ok(Some(Vec::new())),
                _ => Err(format!("BONUS:HP|{pool} (no Starfinder mapping-table term)")),
            }
        }
        "COMBAT" if target.split(',').any(|c| c.trim().eq_ignore_ascii_case("AC")) => {
            let split = &ctx.tree.armor_class_split;
            if split.is_empty() {
                return Err("BONUS:COMBAT|AC (the game mode declares no armour-class split)".into());
            }
            let ty = bonus_type.map(|t| t.name.as_str()).unwrap_or("");
            let mut out = Vec::new();
            for c in target.split(',') {
                if !c.trim().eq_ignore_ascii_case("AC") {
                    out.extend(bonus_targets(ctx, sub, c)?);
                    continue;
                }
                for (name, removes) in split {
                    if removes.contains(ty) {
                        continue;
                    }
                    match name.as_str() {
                        "EAC" => out.push((BonusTarget::Eac, "EAC".to_string())),
                        "KAC" => out.push((BonusTarget::Kac, "KAC".to_string())),
                        other => return Err(format!("BONUS:COMBAT|AC (armour-class split {other} has no sheet total)")),
                    }
                }
            }
            Ok(Some(out))
        }
        _ => Ok(None),
    }
}

/// SD-37 E5.1: the words a Starfinder skill bonus prints for its skill. A Starfinder skill bonus
/// names the oracle's display record (`BONUS:SKILL|Display ~ Perception|2`); its target is
/// already the base skill (E4.2), and its words print the skill's name, never the record key.
/// A Pathfinder record keeps its words unchanged.
fn sf_skill_words(ctx: &RecordCtx, skill: &str) -> String {
    let skill = skill.trim();
    if ctx.tree.system == GameSystem::Starfinder1e
        && let Some(base) = skill.strip_prefix("Display ~ ")
    {
        return base.trim().to_string();
    }
    skill.to_string()
}

/// SD-37 E5.1: a Starfinder race's speeds, by movement mode, as its own row states them. The
/// race row names its modes with a zero (`MOVE:Walk,0`) and states each speed as a variable bonus
/// on the same row (`BONUS:VAR|Walk|30`, `scr_races.lst`; a mode the `MOVE` token does not name
/// too, `BONUS:VAR|Fly|30` on `saa_races.lst` Barathu). A variable counts as a mode when the game
/// mode's own data declares that movement (`MOVEMENT:<mode>` in a `*_dynamic.lst` file, read from
/// the pinned tree). The wide books repeat the speed as `MODIFYOTHER:PC.MOVEMENT|Walk|Speed|SET|30`,
/// which degrades by name. Empty for a Pathfinder record and for every kind but `race`; a mode
/// with two different values is a named defect and is left out, never picked.
/// SD-37 E5.4: the game mode's movement modes (`MOVEMENT:<mode>` rows of the `_dynamic.lst`
/// files), in file order.
fn sf_movement_modes(tree: &PinnedTree) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for mode in tree
        .files
        .iter()
        .filter(|f| f.rel_path.to_ascii_lowercase().ends_with("_dynamic.lst"))
        .flat_map(|f| f.lines.iter())
        .filter_map(|l| l.split('\t').next().and_then(|first| first.trim().strip_prefix("MOVEMENT:")))
        .map(|m| m.trim().to_string())
    {
        if !mode.is_empty() && !out.iter().any(|m| m.eq_ignore_ascii_case(&mode)) {
            out.push(mode);
        }
    }
    out
}

fn sf_race_speeds(ctx: &mut RecordCtx) -> BTreeMap<String, i64> {
    if ctx.tree.system != GameSystem::Starfinder1e || ctx.record.kind != "race" {
        return BTreeMap::new();
    }
    let modes: BTreeSet<String> = ctx
        .tree
        .files
        .iter()
        .filter(|f| f.rel_path.to_ascii_lowercase().ends_with("_dynamic.lst"))
        .flat_map(|f| f.lines.iter())
        .filter_map(|l| l.split('\t').next().and_then(|first| first.trim().strip_prefix("MOVEMENT:")))
        .map(|m| m.trim().to_ascii_lowercase())
        .collect();
    let mut values: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    for (k, v) in ctx.closure.rows.iter().flat_map(|r| r.tokens.iter()) {
        if k.trim() != "BONUS" {
            continue;
        }
        let fields: Vec<&str> = v.trim().split('|').map(str::trim).collect();
        if let ["VAR", var, n] = fields.as_slice()
            && modes.contains(&var.to_ascii_lowercase())
            && let Some(n) = integer_literal(n)
        {
            values.entry((*var).to_string()).or_default().insert(i64::from(n));
        }
    }
    let mut out = BTreeMap::new();
    for (mode, ns) in values {
        if ns.len() == 1 {
            out.insert(mode, *ns.first().expect("one value"));
        } else {
            let id = ctx.record.id.clone();
            ctx.defect("sf-race-speed-ambiguous", format!("{id}: BONUS:VAR|{mode} values {ns:?}"));
        }
    }
    out
}

/// SD-37 E4.1: a Starfinder race's racial Hit Points, lowered onto the race record.
///
/// PCGen states the value two hops from the race (`decisions.md §8`; E3.MC discovery): the race
/// row grants its `CATEGORY:Race` ability (`ABILITY:Race|AUTOMATIC|Android`), that ability grants
/// the `CATEGORY:Internal` selection row (`ABILITY:Internal|AUTOMATIC|Playable Race
/// Selected|Android Race Selection ~ Default`), and the selection row sets the variable
/// (`BONUS:VAR|RaceHP|4`), which the always-held `Default` row adds to the pool
/// (`BONUS:HP|CURRENTMAX|RaceHP`). Neither helper row is an inventory unit, so no converted record
/// carried the number. This walks the grant chain from the race's own rows and returns the one
/// value it reaches, with the sheet total the SF mapping table's `race_hp_var` term routes it to
/// (`hit_points` -> [`BonusTarget::Hp`]); the table is read, not transcribed, so a planted edit
/// to that term (M4) moves the package.
///
/// `Ok(None)`: the table names no racial-HP term (nothing to lower). `Err`: the walk reached no
/// value, or two different ones -- a named defect, never a guessed number.
fn sf_race_hit_points(tree: &PinnedTree, closure: &Closure) -> Result<Option<(BonusTarget, i64)>, String> {
    use super::closure::{tokenize_row, FileFamily};
    use super::sf_mapping::TermShape;
    let table = super::sf_mapping::converter_table().map_err(|e| format!("the Starfinder mapping table does not load: {e}"))?;
    let Some(row) = table.rows.iter().find(|r| r.terms.iter().any(|t| t.shape == TermShape::RaceHpVar)) else {
        return Ok(None);
    };
    let target = match row.id.as_str() {
        "hit_points" => BonusTarget::Hp,
        "stamina" => BonusTarget::Stamina,
        other => return Err(format!("the racial-HP term sits on mapping row {other:?}, which feeds no sheet total")),
    };
    // `<category>|<nature>|<target>|...|<PRE...>` -> the targets (PRE gates and choice selectors dropped).
    let targets = |value: &str, category: &str| -> Vec<String> {
        let mut parts = value.split('|');
        if !parts.next().is_some_and(|c| c.trim().eq_ignore_ascii_case(category)) {
            return Vec::new();
        }
        parts
            .skip(1)
            .map(str::trim)
            .filter(|t| !t.is_empty() && !t.starts_with("PRE") && !t.starts_with("!PRE") && !t.contains('%') && !t.starts_with("TYPE="))
            .map(str::to_ascii_uppercase)
            .collect()
    };
    let tokens_of = |category: &str, key: &str| -> Vec<(String, String)> {
        let mut rows: Vec<_> = tree.keyed_index.get(&(FileFamily::Ability, category.to_string(), key.to_string())).copied().into_iter().collect();
        rows.extend(tree.mods_for(FileFamily::Ability, category, key).iter().copied());
        rows.into_iter().flat_map(|r| tokenize_row(tree.row_text(r)).1).collect()
    };
    let mut values: BTreeSet<i64> = BTreeSet::new();
    for (key, value) in closure.rows.iter().flat_map(|r| r.tokens.iter()) {
        if key.trim() != "ABILITY" {
            continue;
        }
        for race_ability in targets(value, "Race") {
            for (k, v) in tokens_of("RACE", &race_ability) {
                if k.trim() != "ABILITY" {
                    continue;
                }
                for selection in targets(&v, "Internal") {
                    for (k2, v2) in tokens_of("INTERNAL", &selection) {
                        if k2.trim() == "BONUS"
                            && let Some(n) = v2.trim().strip_prefix("VAR|RaceHP|")
                        {
                            values.insert(n.trim().parse::<i64>().map_err(|_| format!("BONUS:VAR|RaceHP|{n} on {selection:?} is not an integer"))?);
                        }
                    }
                }
            }
        }
    }
    match values.len() {
        1 => Ok(values.first().map(|n| (target, *n))),
        0 => Err("no BONUS:VAR|RaceHP reached through the race's Race and Internal ability grants".into()),
        _ => Err(format!("two racial Hit Point values reached: {values:?}")),
    }
}

/// The `CLASSES:` value of a spell record: its shipped tokens, else its source row.
fn spell_classes(tree: &PinnedTree, spell: &RecordRef) -> Vec<String> {
    if let Some(tokens) = &spell.shipped_tokens {
        return tokens.iter().filter(|(k, _)| k.trim() == "CLASSES").map(|(_, v)| v.clone()).collect();
    }
    let Some(text) = tree.file_index(&spell.rel_path).and_then(|i| tree.files[i].lines.get(spell.line.checked_sub(1)?)) else { return Vec::new() };
    super::closure::tokenize_row(text).1.into_iter().filter(|(k, _)| k.trim() == "CLASSES").map(|(_, v)| v).collect()
}

/// A class's `KNOWNSPELLS:<name>` spells (`acg_classes.lst:114`, the Hunter: "all the Summon
/// Nature's Ally spells are automatically known in addition"): a known spell per spell, at its
/// level on the class's lists (the class's own and its `SPELLLIST` classes, read from the
/// spell's `CLASSES`), from the first class level whose `CAST:`/`KNOWN:` cell of that spell level
/// is not 0 (class level 1 for a class with no such table). Its line adds 0 to the count: the
/// class's `KNOWN:` table already counts it (the Hunter's is the Bard's plus one at every spell level
/// it casts from 1st, `acg_classes.lst` and `cr_classes.lst`), and a psionic class's power is listed
/// without counting it (`psion.values.txt` `SPELLLISTKNOWN.1.0=4`). A spell the corpus does not hold,
/// or whose level no list of the class states, is a defect, never a guessed level.
fn known_spell_lines(ctx: &mut RecordCtx, closure: &Closure, class: &str, label: &str, known: &[String], spell_lists: &[String]) -> Vec<Line> {
    let lists: Vec<String> = std::iter::once(ctx.record.name.clone()).chain(spell_lists.iter().cloned()).map(|c| c.to_ascii_uppercase()).collect();
    let mut first_cast: BTreeMap<u8, u8> = BTreeMap::new();
    let mut has_table = false;
    for row in closure.rows.iter().filter(|r| r.kind == ClosureRowKind::LevelLine) {
        let Some(class_level) = row.level_gate else { continue };
        for (_, value) in row.tokens.iter().filter(|(k, _)| matches!(k.trim(), "CAST" | "KNOWN")) {
            has_table = true;
            for (i, cell) in value.split(',').enumerate() {
                if cell.trim().parse::<i32>() != Ok(0) && let Ok(level) = u8::try_from(i) {
                    let at = first_cast.entry(level).or_insert(class_level);
                    *at = (*at).min(class_level);
                }
            }
        }
    }
    let mut out = Vec::new();
    for spell in known {
        if pi_hit(ctx.tree.system, spell).is_some() {
            ctx.pi_term_hits.push("spell known".into());
            continue;
        }
        let mut records: Vec<RecordRef> = ctx.index.records.iter().filter(|r| r.kind == "spell" && r.name.eq_ignore_ascii_case(spell)).cloned().collect();
        // A psionic class knows a power the same way (`up_classes.lst` psion `KNOWNSPELLS:Detect Psionics`).
        if records.is_empty() {
            records = ctx.index.records.iter().filter(|r| r.kind == "power" && r.name.eq_ignore_ascii_case(spell)).cloned().collect();
        }
        let level = records
            .iter()
            .flat_map(|r| spell_classes(ctx.tree, r))
            .flat_map(|v| v.split('|').map(str::to_string).collect::<Vec<_>>())
            .filter_map(|group| {
                let body = group.split('[').next().unwrap_or("");
                let (classes, level) = body.split_once('=')?;
                let level: u8 = level.trim().parse().ok()?;
                classes.split(',').any(|c| lists.contains(&c.trim().to_ascii_uppercase())).then_some(level)
            })
            .min();
        let first = match level {
            Some(_) if !has_table => Some(1),
            Some(l) => first_cast.get(&l).copied(),
            None => None,
        };
        let (Some(level), Some(first)) = (level, first) else {
            ctx.defect("known-spell-unresolved", format!("{}: {spell}", ctx.record.id));
            continue;
        };
        out.push(Line {
            seq: None,
            suffix: Some(format!("known_spell_{}", slug(spell))),
            label: format!("{label}: {spell} (level {level} spell known)"),
            value: SheetValue::Number(Expr::Const(0)),
            also: Vec::new(),
            target: Some(BonusTarget::SpellsKnown { class: class.to_string(), level }),
            bonus_type: None,
            applies: Applies::Compare { lhs: Expr::ClassLevel(class.to_string()), op: Cmp::Gte, rhs: Expr::Const(i32::from(first)) },
            prose: Vec::new(),
        });
    }
    out
}

/// SD-37 E4.4: one row of a Starfinder class's spell progression -- the class's spells per day
/// (`CAST:`) or spells known (`KNOWN:`) at one spell level, over every class level.
#[derive(Debug, Clone, PartialEq)]
struct SfSpellProgressionRow {
    known: bool,
    spell_level: u8,
    /// The first class level whose level line has this column.
    first: u8,
    /// `ClassLevel(class) >= first`: the table's value at each class level, as one expression --
    /// the first level's value plus each later change, stepped in at the level it happens
    /// (`min(1, max(0, ClassLevel - k + 1))` is 1 from class level k on, the encoding the formula
    /// reader already writes for `(X>=k)`).
    value: Expr,
}

/// SD-37 E4.4: a Starfinder class's spell progression, read from its own level lines
/// (`scr_classes.lst` `1<TAB>CAST:0,2<TAB>KNOWN:4,2` ... `20<TAB>CAST:0,5,5,5,5,5,5<TAB>KNOWN:6,6,6,6,6,5,5`).
/// The PF engine holds its class tables in Rust; the Starfinder engine reads only the package
/// (`decisions.md §15` R2), so the converter lowers them: one `SpellCell` row per spell level the
/// class casts per day (a column that is 0 at every level -- the 0-level column, "no limit" in the
/// SRD -- is no per-day number and gets no row) and one `SpellsKnown` row per spell level. `Ok(vec![])`:
/// the class casts no spells. A column with a gap, or a level line stated twice, is an `Err`.
/// A cell that is a formula (`4+InquisitorKnownHack`, `VitalistPowersKnown`) is read as one.
fn sf_spell_progression(ctx: &mut RecordCtx, closure: &Closure, class: &str) -> Result<Vec<SfSpellProgressionRow>, String> {
    // (known?, spell level) -> class level -> value
    let mut columns: BTreeMap<(bool, u8), BTreeMap<u8, Expr>> = BTreeMap::new();
    for row in closure.rows.iter().filter(|r| r.kind == ClosureRowKind::LevelLine) {
        let Some(class_level) = row.level_gate else { continue };
        for (key, value) in &row.tokens {
            let known = match key.trim() {
                "CAST" => false,
                "KNOWN" => true,
                _ => continue,
            };
            for (i, cell) in value.split(',').enumerate() {
                let spell_level = u8::try_from(i).map_err(|_| format!("{key}:{value} at level {class_level}: too many columns"))?;
                let n = match cell.trim().parse::<i32>() {
                    Ok(n) => Expr::Const(n),
                    Err(_) => super::formula::convert_formula(ctx, cell).map_err(|why| format!("{key}:{value} at level {class_level}: {cell:?}: {why}"))?,
                };
                if columns.entry((known, spell_level)).or_default().insert(class_level, n).is_some() {
                    return Err(format!("{key} stated twice at class level {class_level}"));
                }
            }
        }
    }
    let mut out = Vec::new();
    for ((known, spell_level), by_level) in columns {
        if !known && by_level.values().all(|n| *n == Expr::Const(0)) {
            continue;
        }
        let (&first, first_value) = by_level.first_key_value().expect("a column has a first level");
        let mut terms = vec![first_value.clone()];
        let mut previous = (first, first_value);
        for (&level, n) in by_level.iter().skip(1) {
            if level != previous.0 + 1 {
                return Err(format!("{} column {spell_level} jumps from class level {} to {level}", if known { "KNOWN" } else { "CAST" }, previous.0));
            }
            if n != previous.1 {
                let step = Expr::min(Expr::Const(1), Expr::max(Expr::Const(0), Expr::sum(vec![Expr::ClassLevel(class.to_string()), Expr::Const(1 - i32::from(level))])));
                let change = match (n, previous.1) {
                    (Expr::Const(a), Expr::Const(b)) => Expr::Const(a - b),
                    (a, b) => Expr::sum(vec![a.clone(), Expr::mul(Expr::Const(-1), b.clone())]),
                };
                terms.push(Expr::mul(change, step));
            }
            previous = (level, n);
        }
        out.push(SfSpellProgressionRow { known, spell_level, first, value: Expr::sum(terms) });
    }
    Ok(out)
}

/// SD-37 E4.2: the automatic `ABILITY:` grants of a `CATEGORY:Internal` helper row no inventory
/// unit stands for, when every `ABILITY:` grant it makes is a plain automatic one -- a SELECTION
/// HOP.
///
/// The oracle's Starfinder races reach their racial traits two rows from the race (the chain
/// `sf_race_hit_points` documents): the race grants its `CATEGORY:Race` ability, which grants
/// the internal selection row (`ABILITY:Internal|AUTOMATIC|Playable Race Selected|Ysoki Race
/// Selection ~ Default`, `scr_abilities.lst:802`), and only that row grants the traits
/// (`ABILITY:Ysoki Racial Trait|AUTOMATIC|Ysoki Default ~ SCROUNGER|!PREFACT:1,ABILITIES,
/// Ysoki_Scrounger=true`, :814). The selection row is not an inventory unit, so the grant
/// stopped at it (`unresolved-references`) and no character held its race's traits. PCGen
/// applies every token of an ability the character holds; for the hop's `ABILITY:` tokens that
/// means: the record that grants the hop grants the hop's targets, under both grants' gates.
/// Only `ABILITY:` tokens are carried -- the racial Hit Points on the same row are E4.1's
/// (`sf_race_hit_points`). `None`: the row grants no ability, or grants one by choice
/// (`NORMAL`, `%LIST`) -- not a hop; the reference stays unresolved and named.
///
/// SD-37 E5.4: an automatic `TYPE=<tags>` target is a hop target too -- "every ability of this
/// category carrying these tags", the same edge a record's own `TYPE=` grant makes
/// (`ability_type_selector_targets`). The drone's special abilities reach it this way
/// (`Drone Special Abilities`, `scr_abilities.lst:1398`: `ABILITY:Class Feature|AUTOMATIC|
/// TYPE=Drone Special Ability LVL 1|PREVARGTEQ:DroneMasterLVL,1`).
/// SD-37 E6.2: the `BONUS:ABILITYPOOL|<pool>|<n>` tokens of a selection hop's rows (the hop
/// [`internal_hop_grants`] reads), as `(pool name, count, gates)`. PCGen applies every token of
/// an ability the character holds; the hop's `ABILITY:` grants already land on the record that
/// grants the hop, and its ability pools are the same kind of edge: the human's `+2 Racial Stat
/// Bonus` pick is stated only here (`Human Race Selection ~ Default`, `scr_abilities.lst:809`).
/// `Err`: a count that is not a whole number -- a named defect, never a guessed count.
pub(super) fn internal_hop_ability_pools(tree: &PinnedTree, key: &str) -> Result<Vec<(String, i32, Vec<String>)>, String> {
    use super::closure::{tokenize_row, FileFamily};
    let key = key.trim().to_ascii_uppercase();
    let mut rows: Vec<_> = tree.keyed_index.get(&(FileFamily::Ability, "INTERNAL".to_string(), key.clone())).copied().into_iter().collect();
    rows.extend(tree.mods_for(FileFamily::Ability, "INTERNAL", &key).iter().copied());
    let mut out = Vec::new();
    for (k, v) in rows.into_iter().flat_map(|r| tokenize_row(tree.row_text(r)).1) {
        if k.trim() != "BONUS" {
            continue;
        }
        let (fields, gates) = split_gates(&v);
        if fields.len() < 3 || !fields[0].trim().eq_ignore_ascii_case("ABILITYPOOL") {
            continue;
        }
        let n: i32 = fields[2].trim().parse().map_err(|_| format!("{key}: BONUS:ABILITYPOOL count {:?} is not a whole number", fields[2]))?;
        out.push((fields[1].trim().to_string(), n, gates));
    }
    Ok(out)
}

pub(super) fn internal_hop_grants(tree: &PinnedTree, key: &str) -> Option<Vec<String>> {
    use super::closure::{tokenize_row, FileFamily};
    let key = key.trim().to_ascii_uppercase();
    let mut rows: Vec<_> = tree.keyed_index.get(&(FileFamily::Ability, "INTERNAL".to_string(), key.clone())).copied().into_iter().collect();
    rows.extend(tree.mods_for(FileFamily::Ability, "INTERNAL", &key).iter().copied());
    let tokens: Vec<(String, String)> = rows.into_iter().flat_map(|r| tokenize_row(tree.row_text(r)).1).collect();
    let grants: Vec<String> = tokens.iter().filter(|(k, _)| k.trim() == "ABILITY").map(|(_, v)| v.clone()).collect();
    // SD-42 E4.14: a row whose only tokens are ability-pool picks is a hop too (`Personal
    // Upgrade 3`, `scr_abilities.lst:572`, which the `Personal Upgrade Mk 3` item grants:
    // `CATEGORY:Internal BONUS:ABILITYPOOL|Personal Upgrade LVL 14|1`); its pools are the
    // granting record's ([`internal_hop_ability_pools`]). A row carrying anything else
    // (`Playable Race Selected`'s variables and proficiency) is not.
    if grants.is_empty() {
        let pool = |k: &str, v: &str| k == "BONUS" && v.trim_start().to_ascii_uppercase().starts_with("ABILITYPOOL|");
        let pool_only = tokens.iter().any(|(k, v)| pool(k.trim(), v)) && tokens.iter().all(|(k, v)| k.trim() == "CATEGORY" || pool(k.trim(), v));
        return pool_only.then(Vec::new);
    }
    let plain = |v: &String| {
        let (fields, _) = split_gates(v);
        fields.len() >= 3
            && fields[1].trim().eq_ignore_ascii_case("AUTOMATIC")
            && fields.iter().skip(2).all(|t| !t.contains("%LIST") && !t.contains("%CHOICE"))
    };
    (!grants.is_empty() && grants.iter().all(plain)).then_some(grants)
}

/// SD-37 E4.4: the spells a `CATEGORY:Internal` helper row adds to a class's spells known
/// (`SPELLKNOWN:CLASS|Mystic=1|detect thoughts|Mystic=2|zone of truth`), when the row grants no
/// ability -- a SPELL HOP. The oracle's mystic connections reach their connection spells this
/// way: `Empath` grants `ABILITY:Internal|AUTOMATIC|Empath Connection Spell - 2|PREVAREQ:
/// MysticHighestCastableConnectionLVL,2` (`scr_abilities.lst:1588`), and only that row names the
/// spells (:1671). The spells are printed; the count is a sheet total ("one for each level of
/// mystic spell you can cast", SRD Mystic Connection Spell). `(class, spell level, spell)` per
/// spell named; `None`: the row is not a spell hop.
fn internal_spell_known_grants(tree: &PinnedTree, key: &str) -> Option<Vec<(String, u8, String)>> {
    use super::closure::{tokenize_row, FileFamily};
    let key = key.trim().to_ascii_uppercase();
    let mut rows: Vec<_> = tree.keyed_index.get(&(FileFamily::Ability, "INTERNAL".to_string(), key.clone())).copied().into_iter().collect();
    rows.extend(tree.mods_for(FileFamily::Ability, "INTERNAL", &key).iter().copied());
    let tokens: Vec<(String, String)> = rows.into_iter().flat_map(|r| tokenize_row(tree.row_text(r)).1).collect();
    if tokens.iter().any(|(k, _)| k.trim() == "ABILITY") {
        return None;
    }
    let mut out = Vec::new();
    for (_, value) in tokens.iter().filter(|(k, _)| k.trim() == "SPELLKNOWN") {
        let (fields, gates) = split_gates(value);
        if !gates.is_empty() || !fields.first().is_some_and(|f| f.trim().eq_ignore_ascii_case("CLASS")) {
            return None;
        }
        let mut current: Option<(String, u8)> = None;
        for f in fields.iter().skip(1).map(|f| f.trim()) {
            if let Some((class, level)) = f.split_once('=') {
                current = Some((class.trim().to_string(), level.trim().parse().ok()?));
            } else {
                let (class, level) = current.clone()?;
                for spell in f.split(',').map(str::trim).filter(|x| !x.is_empty()) {
                    out.push((class.clone(), level, spell.to_string()));
                }
            }
        }
    }
    (!out.is_empty()).then_some(out)
}

/// SD-43 E3.29 (operator ruling A, progress.md Operator replies 2026-11-27): three
/// `BONUS:ABILITYPOOL` shapes of the pinned oracle that PCGen itself never grants, repaired to the
/// rule their own record states. These values are NOT stated by PCGen.
/// - a gate glued onto the count, its `|` missing: `Hunter Animal Focus|-1PRECLASS:1,Hunter=8`
///   (Plant Master ~ Plant Focus, `uw_abilities_class.lst:677`) is `-1` gated on `PRECLASS:1,Hunter=8`;
/// - a class name and category in the count field: `Special Ability|Barbarian Rage Power|1`
///   (Blood God Disciple ~ Rage Power, `arg_abilities_class.lst:255`; the category is `Rage Power`)
///   is 1 pick in `Rage Power`;
/// - `MyrmidarchWeaponTrainingLVL`, `DEFINE`d 0 and raised by no oracle row
///   (`uc_abilities_class_um.lst:45`), is the magus level its record states (6th, 12th, 18th).
fn repair_ability_pool_defects(classes: &BTreeMap<String, (RuleId, ClassId)>, fields: &mut Vec<String>, gates: &mut Vec<String>) {
    if fields.len() < 3 || !fields[0].eq_ignore_ascii_case("ABILITYPOOL") {
        return;
    }
    if let Some(at) = fields[2].find("PRE")
        && at > 0
        && fields[2][..at].parse::<i32>().is_ok()
    {
        gates.push(fields[2][at..].to_string());
        fields[2].truncate(at);
    }
    if fields.len() == 4
        && fields[2].parse::<i32>().is_err()
        && fields[3].parse::<i32>().is_ok()
        && let Some((class, category)) = fields[2].split_once(' ')
        && classes.contains_key(&class.to_ascii_uppercase())
    {
        fields[1] = category.trim().to_string();
        fields.remove(2);
    }
    for gate in gates.iter_mut() {
        if let Some(level) = gate.strip_prefix("PREVARGTEQ:MyrmidarchWeaponTrainingLVL,") {
            *gate = format!("PRECLASS:1,Magus={level}");
        }
    }
}

/// STC-45 E6.10: class-level variable names the pinned oracle misspells in a `BONUS` formula, read as
/// the name its record states. `TechnomacerLVL` (the Cache Capacitor, `scr_abilities.lst:2042`) is
/// DEFINEd nowhere, so the oracle reads it as 0 and the capacitor never opens; its record states the
/// technomancer's 6th, 12th and 18th level (`TechnomancerLVL`, `scr_classes.lst:159`).
const MISSPELT_VARIABLES: [(&str, &str); 1] = [("TechnomacerLVL", "TechnomancerLVL")];

fn repair_misspelt_variables(fields: &mut [String]) {
    if let Some(formula) = fields.get_mut(2) {
        for (wrong, right) in MISSPELT_VARIABLES {
            *formula = formula.replace(wrong, right);
        }
    }
}

/// The sheet total(s) a `BONUS:<sub>|<target>` feeds, with the label words for the line.
fn bonus_targets(ctx: &mut RecordCtx, sub: &str, target: &str) -> Result<Vec<(BonusTarget, String)>, String> {
    let t = target.trim();
    let chosen = |ctx: &RecordCtx| BonusTarget::Chosen(ctx.choice_id.clone().unwrap_or_else(|| ctx.record.id.clone()));
    Ok(match sub {
        "STAT" => {
            let mut out = Vec::new();
            for a in t.split(',') {
                let a = a.trim();
                if a.contains("%LIST") || a.contains("%CHOICE") {
                    out.push((chosen(ctx), "chosen ability score".to_string()));
                } else if let Some(ab) = super::formula::ability(a).or_else(|| super::formula::ability(a.get(..3).unwrap_or(""))) {
                    out.push((BonusTarget::Ability(ab), format!("{ab:?}")));
                } else {
                    return Err(format!("BONUS:STAT (target {})", a.split('=').next().unwrap_or("?")));
                }
            }
            out
        }
        "SKILL" => {
            let mut out = Vec::new();
            for s in split_top_level(t, ',') {
                let s = s.trim();
                if s.eq_ignore_ascii_case("LIST") || s.contains("%LIST") || s.contains("%CHOICE") {
                    out.push((chosen(ctx), "chosen skill".to_string()));
                } else if let Some(g) = s.strip_prefix("TYPE.").or_else(|| s.strip_prefix("TYPE=")) {
                    out.push((BonusTarget::SkillGroup(g.to_string()), format!("{} skills", g.to_ascii_lowercase())));
                } else if s.eq_ignore_ascii_case("ALL") {
                    out.push((BonusTarget::SkillGroup("All".into()), "all skills".into()));
                } else {
                    out.push((BonusTarget::Skill(ctx.skill_id(s)), sf_skill_words(ctx, s)));
                }
            }
            out
        }
        "COMBAT" => {
            let mut out = Vec::new();
            for c in t.split(',') {
                let c = c.trim();
                let cu = c.to_ascii_uppercase();
                let item = if cu == "AC" {
                    (BonusTarget::Ac, "AC".to_string())
                } else if cu == "BASEAB" {
                    (BonusTarget::BaseAttack, "base attack".to_string())
                } else if cu == "INITIATIVE" {
                    (BonusTarget::Initiative, "initiative".to_string())
                } else if cu == "TOHIT.MELEE" {
                    (BonusTarget::WeaponAttack(WeaponRef::Melee), "melee attack".to_string())
                } else if cu == "TOHIT.RANGED" {
                    (BonusTarget::WeaponAttack(WeaponRef::Ranged), "ranged attack".to_string())
                } else if cu.starts_with("TOHIT") {
                    (BonusTarget::Attack, "attack".to_string())
                } else if cu.starts_with("DAMAGE") {
                    let w = if cu.contains("MELEE") {
                        WeaponRef::Melee
                    } else if cu.contains("RANGED") {
                        WeaponRef::Ranged
                    } else {
                        WeaponRef::Any
                    };
                    (BonusTarget::Damage(w), "damage".to_string())
                } else if cu == "CMB" {
                    (BonusTarget::Cmb, "CMB".into())
                } else if cu == "CMD" {
                    (BonusTarget::Cmd, "CMD".into())
                } else {
                    (BonusTarget::Other(c.to_ascii_lowercase().replace('.', " ")), c.to_ascii_lowercase())
                };
                out.push(item);
            }
            out
        }
        "SAVE" => {
            let mut out = Vec::new();
            for s in t.split(',') {
                let s = s.trim();
                if let Some(b) = s.strip_prefix("BASE.") {
                    let sv = save_of(b).ok_or_else(|| format!("BONUS:SAVE (target {b})"))?;
                    out.push((BonusTarget::BaseSave(sv), format!("base {sv:?} save")));
                } else if s.eq_ignore_ascii_case("ALL") {
                    for sv in [Save::Fortitude, Save::Reflex, Save::Will] {
                        out.push((BonusTarget::Save(sv), format!("{sv:?} save")));
                    }
                } else if s.contains("%LIST") || s.contains("%CHOICE") {
                    out.push((chosen(ctx), "chosen save".to_string()));
                } else {
                    let sv = save_of(s).ok_or_else(|| format!("BONUS:SAVE (target {s})"))?;
                    out.push((BonusTarget::Save(sv), format!("{sv:?} save")));
                }
            }
            out
        }
        "CASTERLEVEL" => {
            if t.ends_with(".RESET") {
                return Ok(Vec::new());
            }
            let sc = scope_of(ctx, t);
            vec![(BonusTarget::CasterLevel(sc), "caster level".into())]
        }
        "DC" => {
            let mut out = Vec::new();
            for s in t.split(',') {
                out.push((BonusTarget::SpellDc(scope_of(ctx, s)), "spell DC".into()));
            }
            out
        }
        "HP" => vec![(BonusTarget::Hp, "hit points".into())],
        "MOVEADD" | "POSTMOVEADD" => {
            let mode = t.trim_start_matches("TYPE.").trim_start_matches("TYPE=").to_string();
            vec![(BonusTarget::Speed(mode.clone()), format!("{} speed", mode.to_ascii_lowercase()))]
        }
        "MOVEMULT" => vec![(BonusTarget::Other("speed multiplier".into()), "speed".into())],
        "VISION" => vec![(BonusTarget::Vision(t.to_string()), t.to_ascii_lowercase())],
        "DR" => vec![(BonusTarget::Dr, format!("DR/{}", t.to_ascii_lowercase()))],
        "SPELLCAST" | "SPELLKNOWN" => {
            let mut class = String::new();
            let mut level: u8 = 0;
            for p in t.split(';') {
                if let Some(c) = p.strip_prefix("CLASS=") {
                    class = c.trim().to_string();
                } else if let Some(l) = p.strip_prefix("LEVEL=") {
                    level = l.trim().parse().unwrap_or(0);
                } else if let Some(ty) = p.strip_prefix("TYPE=") {
                    class = ty.trim().to_string();
                }
            }
            if class.is_empty() {
                return Err(format!("BONUS:{sub} (target shape)"));
            }
            let id = ctx.class_id(&class);
            if sub == "SPELLCAST" {
                vec![(BonusTarget::SpellCell { class: id, level }, format!("level {level} spells per day"))]
            } else {
                vec![(BonusTarget::SpellsKnown { class: id, level }, format!("level {level} spells known"))]
            }
        }
        "ABILITYPOOL" => vec![(BonusTarget::Pool(slug(t)), format!("{} picks", t.to_ascii_lowercase()))],
        "SITUATION" => {
            let mut out = Vec::new();
            for pair in t.split(',') {
                let (skill, situation) = pair.split_once('=').ok_or_else(|| "BONUS:SITUATION (target shape)".to_string())?;
                if situation.contains('%') || situation.contains('=') {
                    return Err("BONUS:SITUATION (target shape)".into());
                }
                let sit = situation.trim().to_ascii_lowercase();
                out.push((BonusTarget::SkillSituation { skill: ctx.skill_id(skill), situation: sit.clone() }, format!("{} ({sit})", sf_skill_words(ctx, skill))));
            }
            out
        }
        "SIZEMOD" => vec![(BonusTarget::Other("size".into()), "size".into())],
        "PCLEVEL" => vec![(BonusTarget::SpellcastingLevels(ctx.class_id(t)), format!("spellcasting as a {}", t.to_ascii_lowercase()))],
        "MISC" => vec![(BonusTarget::Other(t.to_ascii_lowercase()), t.to_ascii_lowercase())],
        "DOMAIN" => vec![(BonusTarget::Other("domains".into()), "domains".into())],
        "SKILLRANK" => {
            if t.contains("%LIST") || t.contains("%CHOICE") {
                vec![(BonusTarget::ChosenSkillRanks(ctx.choice_id.clone().unwrap_or_else(|| ctx.record.id.clone())), "ranks in the chosen skill".into())]
            } else {
                vec![(BonusTarget::Other(format!("ranks in {}", t.to_ascii_lowercase())), format!("ranks in {t}"))]
            }
        }
        "SKILLPOINTS" => vec![(BonusTarget::Other("skill points".into()), "skill points".into())],
        "CONCENTRATION" => vec![(BonusTarget::Other("concentration".into()), "concentration".into())],
        "FEAT" => vec![(BonusTarget::Pool("feat".into()), "feats".into())],
        "LANGUAGES" => vec![(BonusTarget::Other("languages".into()), "languages".into())],
        "UDAM" => vec![(BonusTarget::Other("unarmed damage".into()), "unarmed damage".into())],
        "EQMARMOR" => vec![(BonusTarget::Other(format!("armor {}", t.to_ascii_lowercase())), "armor".into())],
        "RANGEADD" | "RANGEMULT" => vec![(BonusTarget::Other("range".into()), "range".into())],
        "WEAPON" => vec![(BonusTarget::Other(format!("weapon {}", t.to_ascii_lowercase())), "weapon".into())],
        "WIELDCATEGORY" => vec![(BonusTarget::Other("wield category".into()), "wield category".into())],
        "SPECIALTYSPELLKNOWN" => vec![(BonusTarget::Other("specialty spells known".into()), "specialty spells known".into())],
        "SKILLPOOL" => vec![(BonusTarget::Other("skill pool".into()), "skill pool".into())],
        other => return Err(format!("BONUS:{other}")),
    })
}

/// A source qualifier as a game-rule word: `TYPE=Martial` -> `Martial`, `ANY[TYPE=Exotic]` ->
/// `Exotic`, `!PC,TYPE=Spoken` -> `Spoken (not already known)`, `SHIELDTYPE=Tower` -> `Tower`,
/// `EQMODTYPE=Mundane` -> `eqmod Mundane`. No `=` survives.
fn tag_word(s: &str) -> String {
    let mut t = s.trim().to_string();
    if t.contains("%LIST") || t.contains("%CHOICE") {
        return "the chosen option".to_string();
    }
    let mut notes: Vec<&str> = Vec::new();
    if let Some(rest) = t.strip_prefix("!PC,") {
        notes.push("not already known");
        t = rest.to_string();
    } else if let Some(rest) = t.strip_prefix("PC,") {
        notes.push("already known");
        t = rest.to_string();
    }
    if let Some(inner) = t.strip_prefix("ANY[").and_then(|x| x.strip_suffix(']')) {
        t = inner.to_string();
    }
    for prefix in ["EQMODTYPE=", "ARMORTYPE=", "SHIELDTYPE=", "WEAPONTYPE=", "TYPE=", "TYPE."] {
        if let Some(rest) = t.strip_prefix(prefix) {
            t = if prefix == "EQMODTYPE=" { format!("eqmod {rest}") } else { rest.to_string() };
            break;
        }
    }
    t = t.replace('=', " ");
    if notes.is_empty() { t } else { format!("{t} ({})", notes.join(", ")) }
}

/// Map the `TYPE:` facet's dot-segments to tags.
fn tags_of(value: &str) -> Vec<String> {
    value.split('.').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

/// PF1's three weapon proficiency tiers -- directly answerable by
/// `WeaponTableEntry::proficiency`, no oracle lookup needed.
fn is_weapon_tier(tag: &str) -> bool {
    matches!(tag, "Simple" | "Martial" | "Exotic")
}

/// The reach facets `WeaponTableEntry::is_melee`/`is_ranged` answer directly.
fn is_weapon_reach(tag: &str) -> bool {
    matches!(tag, "Melee" | "Ranged")
}

/// Split an `AUTO:WEAPONPROF`'s `TYPE=`/`TYPE.` selector into a `ProfRef`, or record a defect
/// and return `None` when the selector names no real oracle member -- never a fabricated
/// proficiency (SD-36 Epic F1-3). `w` is the selector as split from the row, e.g.
/// `"TYPE=Light.Martial"`.
///
/// - A single tag that is a tier, or already reads `Weapon Group <x>` (matches
///   `WeaponTableEntry::weapon_group` directly): unchanged from today's `ProfRef::WeaponGroup`.
/// - A conjunction (2+ dot-segments) whose every tag is a tier and/or a reach facet: a real
///   list, `ProfRef::WeaponAllOf` -- never the old lossy joined word.
/// - Anything else (a lone membership tag like `Samurai`, `Auto` or `KoboldTailAttachment`, or a
///   conjunction carrying a tag the live weapon record cannot answer, e.g. `Light`/`Thrown`):
///   resolved AT INGEST against the oracle's own weapon-proficiency rows via `membership`, the
///   same as every other non-tier selector (F1 adversarial finding 1 -- there is no hardcoded
///   exclusion list here: both `Auto` and `KoboldTailAttachment` resolve to real, live members,
///   and a two-name carve-out in front of the new machinery would have silently dropped them).
///   A non-empty result becomes `ProfRef::WeaponSet`; an empty one is a named defect, never a
///   grant, and the caller emits no fact for it.
fn weapon_type_selector(ctx: &mut RecordCtx, membership: &WeaponMembershipIndex, w: &str) -> Option<ProfRef> {
    let raw = w.strip_prefix("TYPE=").or_else(|| w.strip_prefix("TYPE.")).unwrap_or(w);
    let segments = tags_of(raw);
    if segments.is_empty() {
        ctx.defect("unrecognized-proficiency-tag", format!("{}: {w}", ctx.record.id));
        return None;
    }
    if segments.len() > 1 && segments.iter().all(|s| is_weapon_tier(s) || is_weapon_reach(s)) {
        return Some(ProfRef::WeaponAllOf(segments));
    }
    if segments.len() == 1 && (is_weapon_tier(&segments[0]) || segments[0].starts_with("Weapon Group ")) {
        return Some(ProfRef::WeaponGroup(tag_word(w)));
    }
    let members = membership.members_with_all(&segments);
    if members.is_empty() {
        ctx.defect("unrecognized-proficiency-tag", format!("{}: {w}", ctx.record.id));
        return None;
    }
    // SD-37 E3.4: each member is a weapon proficiency's name; a product-identity one becomes its
    // proficiency record's renamed name ([`sf_screened_record_name`]; Pathfinder unchanged).
    let members: Vec<String> = members.into_iter().filter_map(|m| sf_screened_record_name(ctx, "proficiency", &m)).collect();
    Some(ProfRef::WeaponSet { label: segments.join("."), members })
}

/// SD-36 F1c-3 (D6): a `CHOOSE:WEAPONPROFICIENCY` argument list resolved AT INGEST to the
/// oracle weapon-proficiency names it offers (name-sorted, deduplicated), or `None` when any
/// argument is not a character-independent weapon set -- then the caller keeps the old words.
///
/// Each `|`-separated argument is one alternative (union). An argument resolves when it is:
/// - a weapon-proficiency name some oracle row carries (`Crossbow (Hand)`);
/// - a `,`-joined conjunction of `TYPE=`/`TYPE.` tags (`TYPE=Simple,TYPE=Piercing`): every
///   oracle weapon carrying all of them ([`WeaponMembershipIndex::members_with_all`]; an
///   alternative no weapon satisfies adds nothing);
/// - either of those wrapped in `ANY[...]` or `!PC[...]` -- `!PC` ("not already held") narrows
///   by the character's own proficiencies, so the options printed are the wrapped set, the
///   superset the rule offers.
///
/// Never resolved here (character- or equipment-dependent, or not a proficiency list): `PC`
/// (already held), a bare `!PC`, `ALL`/`ANY`/`QUALIFIED`, `DEITYWEAPON`, `EQUIPMENT[...]`,
/// `ABILITY=`/`FEAT=` filters, or a union that names no weapon at all.
fn weapon_choice_options(membership: &WeaponMembershipIndex, args: &[String]) -> Option<Vec<String>> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    if args.is_empty() {
        return None;
    }
    for arg in args {
        let a = arg.trim();
        let inner = a
            .strip_prefix("!PC[")
            .or_else(|| a.strip_prefix("ANY["))
            .and_then(|x| x.strip_suffix(']'))
            .unwrap_or(a);
        if inner.is_empty() || inner.contains(['[', ']', '%', '=']) && !inner.starts_with("TYPE") {
            return None;
        }
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        let tags: Option<Vec<String>> =
            parts.iter().map(|p| p.strip_prefix("TYPE=").or_else(|| p.strip_prefix("TYPE.")).map(str::to_string)).collect();
        match tags {
            Some(tags) if !tags.is_empty() && tags.iter().all(|t| !t.is_empty() && !t.contains(['[', ']', '='])) => {
                // An alternative no oracle weapon satisfies adds nothing (PCGen offers nothing
                // for it either); the union must still name at least one weapon.
                out.extend(membership.members_with_all(&tags));
            }
            _ if parts.len() == 1 => {
                out.insert(membership.weapon_named(inner)?.to_string());
            }
            _ => return None,
        }
    }
    (!out.is_empty()).then(|| out.into_iter().collect())
}

/// A `WeaponSet` grant's dedup key: what the selector actually resolves to (its member list,
/// already name-sorted and case-normalized by `WeaponMembershipIndex::members_with_all`), plus
/// whether the grant is gated and on what -- never the raw per-book selector spelling that
/// became `ProfRef::WeaponSet.label`. Two grants with the same key are the SAME proficiency
/// stated twice under different book capitalization (SD-36 Epic F1 re-check round 2, finding
/// 2), not two different ones; a non-`WeaponSet` effect, or two `WeaponSet` grants whose gates
/// genuinely differ, never collapse.
fn weapon_set_dedup_key(effect: &Effect) -> Option<(bool, Vec<String>, Option<String>)> {
    match effect {
        Effect::FactGrant(Fact::Proficiency(ProfRef::WeaponSet { members, .. })) => Some((false, members.clone(), None)),
        Effect::GatedFactGrant { fact: Fact::Proficiency(ProfRef::WeaponSet { members, .. }), when } => Some((true, members.clone(), Some(format!("{when:?}")))),
        _ => None,
    }
}

/// Drop a record's later `WeaponSet` grants once an earlier one already resolved to the same
/// member set under the same gate (SD-36 Epic F1 re-check round 2, finding 2): a record whose
/// PCGen source states one selector under two or three differently-capitalized spellings
/// (`OnehandedFirearm` / `OneHandedFirearm` / `OneHandedFireArm`) converted, after F1-1 made
/// every spelling resolve, to that many identical-content grants -- duplicate lines on the
/// printed sheet. Every other grant shape, and a `WeaponSet` pair whose gates genuinely
/// differ, is left exactly as it was, in its original order.
fn dedup_weapon_set_grants(grants: Vec<Effect>) -> Vec<Effect> {
    let mut seen: Vec<(bool, Vec<String>, Option<String>)> = Vec::new();
    let mut out = Vec::with_capacity(grants.len());
    for g in grants {
        if let Some(key) = weapon_set_dedup_key(&g) {
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
        }
        out.push(g);
    }
    out
}

/// Resolve an `ABILITY:<category>|<nature>|TYPE=<tags>` target -- "every ability of this
/// category whose own `TYPE` facet carries all of these tags" -- to the converted records it
/// grants, AT INGEST, from the corpus index's accumulated facets (`CorpusIndex::facets`, SD-36
/// Epic F1c-1, defect D1). This is PCGen's own selection: the category's abilities filtered on
/// their accumulated `TYPE:` tags (base row, `.COPY=` base and `.MOD` rows alike),
/// case-insensitively (PCGen resolves `TYPE=` case-insensitively; the weapon membership index
/// relies on the same fact). No selector spelling is mapped to a meaning here -- the target
/// records carry their own effects (`Weapon Prof ~ Martial` carries `AUTO:WEAPONPROF|TYPE=Martial`),
/// so the grant reaches exactly what a by-name grant of the same record reaches.
///
/// - The category is matched as written first; only when it selects nothing and the category is
///   a CHILD `ABILITYCATEGORY` (the tree's own `ability_category_parent`) is its parent tried --
///   the same retry order `resolve_rule_in_checked` uses for a by-name target.
/// - Every hit is canonicalised through the same `(category, KEY)` join a by-name grant uses
///   (`resolve_rule_checked`), so a reprint of one ability in two books becomes one edge, never
///   two; a hit that join does not index (its corpus record ships no `CATEGORY` token, so only
///   its closure names the category) is its own target; an ambiguous join is skipped (never
///   guessed), and the record never grants itself.
/// - An empty result is the NAMED defect `grant-by-type` (never a fabricated grant) and returns
///   no target.
fn ability_type_selector_targets(ctx: &mut RecordCtx, category: &str, selector: &str) -> Vec<RuleId> {
    let raw = selector.strip_prefix("TYPE=").or_else(|| selector.strip_prefix("TYPE.")).unwrap_or(selector);
    let tags = tags_of(raw);
    let mut targets: Vec<RuleId> = Vec::new();
    if !tags.is_empty() {
        let cat_u = category.trim().to_ascii_uppercase();
        let parent = ctx.tree.ability_category_parent.get(&cat_u).cloned();
        for cat in std::iter::once(cat_u).chain(parent) {
            let mut seen: BTreeSet<String> = BTreeSet::new();
            for r in &ctx.index.records {
                if r.id == ctx.record.id {
                    continue;
                }
                let Some((own_cat, own_tags)) = ctx.index.facets.get(&r.id) else { continue };
                if !own_cat.eq_ignore_ascii_case(&cat) || !tags.iter().all(|t| own_tags.iter().any(|o| o.eq_ignore_ascii_case(t))) {
                    continue;
                }
                // One PCGen ability, one edge: a reprint of the same (category, KEY) in another
                // book joins to the record a by-name grant reaches, never a second edge.
                let ident = if r.key.trim().is_empty() { r.name.as_str() } else { r.key.as_str() };
                if !seen.insert(ident.trim().to_ascii_uppercase()) {
                    continue;
                }
                let id = match ctx.resolve_rule_checked(&cat, ident) {
                    RuleLookup::Found(id) => id,
                    RuleLookup::Missing => r.id.clone(),
                    RuleLookup::Ambiguous => continue,
                };
                if id != ctx.record.id && !targets.contains(&id) {
                    targets.push(id);
                }
            }
            if !targets.is_empty() {
                break;
            }
        }
    }
    if targets.is_empty() {
        ctx.defect("grant-by-type", format!("{}: {category}|{selector}", ctx.record.id));
    }
    targets
}

/// SD-36 F1c-5 (D8): the first variable pool the record raises becomes the record's choice --
/// `count` the pool variable itself (PCGen sizes the pool by it), options the category's members
/// -- and every member gets a `Granter::Choice(<record>)` edge. A record that already offers a
/// choice, or raises a second pool, keeps one choice and names the rest `pool-pick-collision`.
fn offer_pool_pick(ctx: &mut RecordCtx, acc: &mut Acc, out: &mut Converted) {
    let picks = std::mem::take(&mut acc.pool_picks);
    for (i, var) in picks.iter().enumerate() {
        let Some((pool, members)) = ctx.index.filled_pools.get(&var.to_ascii_uppercase()) else { continue };
        if i > 0 || acc.offers.is_some() {
            ctx.defect(
                "pool-pick-collision",
                format!("{}: raises the {} pool ({}), but the record already offers another choice", ctx.record.id, slug(&pool.category), pool.decl),
            );
            continue;
        }
        acc.offers = Some(Choice {
            id: ctx.record.id.clone(),
            count: Expr::Var(super::ctx::var_id(var)),
            from: OptionSet::Rules { pool: pool.pool.clone(), tags: pool.tags.clone(), requires: Applies::Always },
        });
        for m in &members.resolved {
            if m != &ctx.record.id {
                out.grants_out.push((m.clone(), Grant { by: Granter::Choice(ctx.record.id.clone()), when: Applies::Always }));
            }
        }
    }
}

/// A record's `(CATEGORY, TYPE tags)` accumulated over its whole closure, in application order
/// -- the same fold the `CATEGORY`/`TYPE` arms of `convert_token` apply to the converted rule's
/// `pool`/`tags` (a `.MOD` row's `TYPE` adds, `.CLEAR` / `.CLEAR.<x>` reset, any other `TYPE`
/// replaces). `build_index` stores it per record so a `TYPE=` grant selects on exactly what the
/// converted target record carries.
pub fn accumulated_facets(record: &RecordRef, closure: &Closure) -> (String, Vec<String>) {
    let mut category = record.category.clone();
    let mut tags = tags_of(&record.type_facet);
    for row in &closure.rows {
        let mut typed = false; // a second `TYPE` of one row adds, as the converted rule's tags do
        for (k, v) in &row.tokens {
            let v = v.trim();
            match k.as_str() {
                "CATEGORY" => category = v.to_string(),
                "TYPE" => {
                    let added = std::mem::replace(&mut typed, true);
                    if v == ".CLEAR" {
                        tags.clear();
                    } else if let Some(rest) = v.strip_prefix(".CLEAR.") {
                        tags = tags_of(rest);
                    } else if row.kind == ClosureRowKind::Mod || added {
                        for t in tags_of(v) {
                            if !tags.contains(&t) {
                                tags.push(t);
                            }
                        }
                    } else {
                        tags = tags_of(v);
                    }
                }
                _ => {}
            }
        }
    }
    (category, tags)
}

/// Which prose families the corpus record declares product identity for.
fn declared_pi(record: &RecordRef) -> (bool, bool) {
    let name = record.pi_fields.iter().any(|f| f == "name");
    let desc = record.pi_fields.iter().any(|f| f == "description");
    (name, desc)
}

/// The neutral name of a record whose name is product identity: the corpus's own (its name, else
/// its key), else the same name built from the record's own row (`codex_neutral_name`), which is
/// what the corpus generators write.
pub(super) fn neutral_label(record: &RecordRef) -> String {
    let prefix = codex::rules_core::codex_neutral_name::NAME_PREFIX;
    [&record.name, &record.key]
        .into_iter()
        .find(|s| s.starts_with(prefix))
        .cloned()
        .unwrap_or_else(|| codex::rules_core::codex_neutral_name::neutral_name(&record.kind, &record.book, &record.rel_path, record.line as u32))
}

/// The hit-dice gate of a template band (`HD:<lo>-<hi>:TEMPLATE:<name>`); `<lo>+` has no upper bound.
fn hit_dice_band(band: &str) -> Applies {
    let at_least = |lo: &str| Applies::Compare { lhs: Expr::HitDice, op: Cmp::Gte, rhs: Expr::Const(lo.trim().parse().unwrap_or(0)) };
    if let Some(lo) = band.trim().strip_suffix('+') {
        return at_least(lo);
    }
    let (lo, hi) = band.split_once('-').unwrap_or((band, band));
    Applies::all(vec![
        at_least(lo),
        Applies::Compare { lhs: Expr::HitDice, op: Cmp::Lte, rhs: Expr::Const(hi.trim().parse().unwrap_or(99)) },
    ])
}

/// The closure's rows as cited, the record's own source row first: every reader joins a corpus
/// record to its rules on `closure_rows[0]`. A record converted from a `.MOD` row reads the plain
/// row it modifies first (`plain_targets_of_mod_records`), so its own row moves to the front of
/// the citation; the order the tokens are read in does not change.
fn cited_rows(closure: &Closure, record: &RecordRef) -> Vec<String> {
    let own = format!("{}:{}", record.rel_path, record.line);
    let mut rows: Vec<String> = closure.rows.iter().map(|r| r.cite.clone()).collect();
    if rows.first() != Some(&own)
        && let Some(i) = closure.rows.iter().position(|r| r.cite == own && r.kind == ClosureRowKind::Mod)
    {
        let own = rows.remove(i);
        rows.insert(0, own);
    }
    rows
}

/// A base term the rule floors where the pinned data states no floor: `(variable, base variable,
/// minimum)`. A contribution `BONUS:VAR|<variable>|<base variable>` converts as
/// `max(minimum, <base variable>)`. Grit: the limit, like the points, is the ability modifier with
/// a minimum of 1 (the lead ruling of 2026-12-30); the data's `BONUS:VAR|GunslingerGritLimit|WIS`
/// states none. The floor sits on the read of the whole base, so an archetype that swaps the
/// ability through a `CHA - WIS` term is floored on its total, and a flat bonus adds after it.
const BASE_TERM_FLOORS: &[(&str, &str, i32)] = &[("GritLimit", "GunslingerGritLimit", 1)];

pub fn convert_record(tree: &PinnedTree, index: &CorpusIndex, record: &RecordRef, closure: &Closure) -> Converted {
    let mut ctx = RecordCtx::new(tree, index, record, closure);
    let mut out = Converted::default();
    let (_pi_name, pi_desc) = declared_pi(record);
    if pi_desc {
        ctx.pi_declared.push("description".into());
    }
    let mut acc = Acc {
        category: record.category.clone(),
        tags: tags_of(&record.type_facet),
        print: true,
        repeatable: false,
        output_name: None,
        desc: Vec::new(),
        benefit: Vec::new(),
        special: Vec::new(),
        aspects: BTreeMap::new(),
        when_active: Vec::new(),
        stat_block: Vec::new(),
        gates: Vec::new(),
        lines: Vec::new(),
        also: Vec::new(),
        check_type: None,
        check_count: None,
        offers: None,
        select_count: None,
        grants: Vec::new(),
        granted_by: Vec::new(),
        correction_grants: Vec::new(),
        subject: Subject::Character,
        desc_redacted: pi_desc,
        tempdesc_seen: false,
        pool_picks: Vec::new(),
        sf_spell_hop_lines: Vec::new(),
        known_spells: Vec::new(),
        spell_lists: Vec::new(),
        eqmod_armour_lines: Vec::new(),
        spellcaster_lines: Vec::new(),
        sf_hop_pool_lines: Vec::new(),
        firearm_misfire: None,
        firearm_capacity: None,
        firearm_fumble_range: None,
        natural_secondary: Vec::new(),
    };
    // The choice id is the record's own id when it carries a CHOOSE (pre-scan so %CHOICE
    // markers before the CHOOSE token still bind).
    let has_choose = closure.rows.iter().any(|r| r.tokens.iter().any(|(k, v)| k == "CHOOSE" && !v.trim().eq_ignore_ascii_case("NOCHOICE")));
    if has_choose {
        ctx.choice_id = Some(record.id.clone());
    }
    // Token-less feat records: the `prerequisites` list is the record's PRE closure.
    for pre in &record.prerequisites {
        let (head, tail) = pre.split_once(':').unwrap_or((pre.as_str(), ""));
        let under = token_key(head.trim(), tail);
        ctx.carry(under.clone());
        match convert_pre_token(&mut ctx, pre) {
            Ok(a) => acc.gates.push(a),
            Err(tt) => ctx.refuse_under(&under, tt),
        }
    }

    // SD-36 Epic E CONV-05: a per-occurrence sequence number, distinct from the shared census
    // `under` key -- see [`RecordCtx::current_seq`]'s doc for why `under` alone can't tell two
    // same-headed rows (e.g. two `TEMPBONUS` rows) apart. `failed_seqs` collects every
    // occurrence that degraded, whether directly (an `Err` from `convert_token`) or through a
    // nested prose-slot fallback that still returns `Ok`.
    let mut seq: usize = 0;
    let mut failed_seqs: BTreeSet<usize> = BTreeSet::new();
    for row in &closure.rows {
        let level_gate = row.level_gate;
        let mut typed = false;
        let split = unglued(ctx.tree.system, &row.tokens);
        for (key, value) in sf_text_repaired(ctx.tree.system, &split).iter() {
            let key = key.trim();
            let value = value.as_str();
            if row.kind == ClosureRowKind::LevelLine && !matches!(key, "ABILITY" | "BONUS" | "ADD" | "DOMAIN" | "TEMPLATE" | "SPELLS" | "UDAM" | "UMULT" | "DEFINE" | "AUTO" | "CSKILL") {
                // Class chassis rows (CAST, KNOWN, SPECIALS, ...) the engine already holds.
                continue;
            }
            // The census key: the row this token resolves to, recorded before any branch
            // below decides what to do with it (AT-35-E2-004).
            let sf_formula = sf_formula_head(ctx.tree.system, key);
            let under = if sf_formula { format!("formula-system:{key}") } else { token_key(key, value) };
            ctx.carry(under.clone());
            if sf_formula && !value.contains("[redacted PI]") {
                seq += 1;
                ctx.current_under = Some(under.clone());
                ctx.current_seq = Some(seq);
                ctx.current_seq_degraded = false;
                if let Err(tt) = convert_sf_formula_token(&mut ctx, &mut acc, key, value) {
                    ctx.refuse_under(&under, tt);
                }
                if ctx.current_seq_degraded {
                    failed_seqs.insert(seq);
                }
                ctx.current_under = None;
                ctx.current_seq = None;
                continue;
            }
            if value.contains("[redacted PI]") {
                match key {
                    // `decisions.md` §15 R2 (RULED): omit the redacted field, stamp
                    // `provenance.pi`, print the licensed remainder. The mapping table's own
                    // row rule says the same ("the rest of the record's tokens still
                    // convert"); before AT-35-E3-001 the converter dropped the whole record.
                    "BONUS" | "DEFINE" | "SPELLS" => {
                        ctx.pi_declared.push(key.to_string());
                        if let Some(r) = row_for_head(key, value) {
                            ctx.refuse_under(&under, r.token_type);
                        }
                    }
                    k if k.starts_with("PRE") || k.starts_with("!PRE") => {
                        ctx.pi_declared.push(k.to_string());
                        acc.gates.push(Applies::Situational { text: "requirement withheld".into() });
                    }
                    other => ctx.pi_declared.push(other.to_string()),
                }
                continue;
            }
            if key.starts_with("[redacted") {
                ctx.pi_declared.push("token".into());
                continue;
            }
            match row_for_head(key, value) {
                // No row: the census key IS the refusal shape (`BONUS:<SUB>` / `unmapped:<HEAD>`),
                // except a Starfinder prerequisite head the PF table has no row for.
                None if !sf_prereq_head(ctx.tree.system, key) => {
                    ctx.refuse_under(&under, under.clone());
                    continue;
                }
                Some(trow) if trow.maps_to == MapsTo::Refuse => {
                    ctx.refuse_under(&under, trow.token_type);
                    continue;
                }
                _ => {}
            }
            seq += 1;
            ctx.current_under = Some(under.clone());
            ctx.current_seq = Some(seq);
            ctx.current_seq_degraded = false;
            // PCGen reads every `TYPE:` token of a line: a second one adds its types (an Armory
            // melee weapon's `TYPE:RESIZABLE.Weapon.Melee...` then `TYPE:Cold.CRYO`), as a `.MOD`
            // row's does, never replacing the first.
            let kind = if key == "TYPE" && std::mem::replace(&mut typed, true) {
                ClosureRowKind::Mod
            } else {
                row.kind
            };
            if let Err(tt) = convert_token(&mut ctx, &mut acc, &mut out, key, value, level_gate, kind) {
                ctx.refuse_under(&under, tt);
            }
            if ctx.current_seq_degraded {
                failed_seqs.insert(seq);
            }
            ctx.current_under = None;
            ctx.current_seq = None;
        }
    }

    // SD-36 Epic F1 re-check round 2, finding 2: fix 1 made every spelling of the same oracle
    // weapon-proficiency tag resolve (rather than the earlier round's silent drop), so a record
    // whose PCGen source states the same selector under two or three book-specific spellings
    // (`OnehandedFirearm` / `OneHandedFirearm` / `OneHandedFireArm`) now converts to that many
    // separately-worded grants of the SAME resolved weapon set -- duplicate lines on one
    // record's printed sheet. A `WeaponSet` grant is identified by what it actually resolves
    // to (its member list), never by which book's capitalization produced the label, so once
    // two grants resolve to the same member set only the first survives.
    acc.grants = dedup_weapon_set_grants(acc.grants);
    // A Monster-typed class's creature kits (a dragon's age kits): the levels each adds to a
    // creature's racial hit dice, declared on the class (`CREATURE_KIT_LEVELS_FACT`).
    if ctx.tree.system == GameSystem::Pathfinder1e && record.kind == "class" && acc.tags.iter().any(|t| t == "Monster") {
        for (kit, n) in creature_kits(ctx.tree, &record.name) {
            if pi_hit(ctx.tree.system, &kit).is_none() {
                acc.grants.push(Effect::FactDeclare { name: CREATURE_KIT_LEVELS_FACT.to_string(), value: format!("{kit}:{n}") });
            }
        }
    }
    // SD-37 E4.4: the spell-hop lines go after every other line, so no existing line's id moves.
    let appended = std::mem::take(&mut acc.eqmod_armour_lines).into_iter().chain(std::mem::take(&mut acc.spellcaster_lines));
    for mut line in appended {
        line.suffix = Some(format!("bonus{}", acc.lines.len()));
        acc.lines.push(line);
    }
    let hop_lines = std::mem::take(&mut acc.sf_spell_hop_lines);
    acc.lines.extend(hop_lines);
    // SD-36 F1c-5 (D8): a record that raises a variable pool offers the pick (`pool_pick.rs`).
    offer_pool_pick(&mut ctx, &mut acc, &mut out);
    // ---- assemble -------------------------------------------------------------------------
    // A name PCGen declares product identity (`NAMEISPI:YES` on any row of the object) or the
    // corpus redacted (`pi_field`) never ships: the rule takes the corpus's neutral name.
    let name_is_pi = record.pi_fields.iter().any(|f| f == "name") || ctx.pi_declared.iter().any(|f| f == "name");
    let label = if name_is_pi {
        neutral_label(record)
    } else {
        let base = record.name.clone();
        match &acc.output_name {
            Some(on) => {
                let expanded = expand_output_name(on, &base);
                if pi_hit(ctx.tree.system, &expanded).is_some() {
                    ctx.pi_term_hits.push("output_name".into());
                    base
                } else {
                    expanded
                }
            }
            _ => base,
        }
    };
    if let Some(cnt) = acc.check_count.take() {
        let period = acc.check_type.clone().unwrap_or_else(|| "day".into());
        acc.also.push((ValueRole::Uses { period }, SheetValue::Number(cnt)));
    }
    if let (Some(count), Some(offers)) = (acc.select_count.take(), acc.offers.as_mut()) {
        offers.count = count;
    }
    let mut prose: Vec<ProseSegment> = Vec::new();
    if !acc.desc_redacted {
        prose.append(&mut acc.desc);
    }
    prose.append(&mut acc.benefit);
    prose.append(&mut acc.special);
    for (_, segs) in acc.aspects.iter_mut() {
        prose.append(segs);
    }
    if acc.tags.iter().any(|tag| tag == "Firearm") {
        if let Some(misfire) = acc.firearm_misfire.take().or(acc.firearm_fumble_range.take()) {
            push_stat(&mut acc, "Misfire", vec![ProsePiece::Text(misfire)]);
        }
        if let Some(capacity) = acc.firearm_capacity.take() {
            push_stat(&mut acc, "Capacity", vec![ProsePiece::Text(capacity.to_string())]);
        }
    }
    prose.append(&mut acc.stat_block);
    prose.append(&mut acc.when_active);
    let record_applies = Applies::all(acc.gates.clone());
    let provenance = Provenance {
        book: record.book.clone(),
        kind: record.kind.clone(),
        closure_rows: cited_rows(closure, record),
        oracle_pin: super::oracle_pin(),
        converter_version: CONVERTER_VERSION.into(),
        pi: PiStamp { declared: dedup(ctx.pi_declared.clone()), term_hits: dedup(ctx.pi_term_hits.clone()) },
        overlay: closure.overlay.clone(),
        undeclared_in_pinned_tree: ctx.undeclared_in_pinned_tree.iter().cloned().collect(),
        printing: None,
    };
    let pool = slug(&acc.category);
    // SD-35 AT-35-E3-001. A term this record carried could not be lowered, so no number the
    // converter can write is the number the player would write: the rule prints its words
    // (`decisions.md` §1 form 3). The partly-read magnitudes are dropped rather than folded
    // into a sheet total -- a wrong computed number looks right, an omitted one does not.
    // SD-36 Epic E CONV-05: degradation is per-ROW, not record-wide. A term the converter
    // could not lower must not erase a SIBLING term's own line just because both live on the
    // same record (`advanced_race_guide:equipment:elixir_of_forceful_exhalation`'s trivially
    // convertible +4 Swim competence bonus was wiped alongside a genuinely unconvertible
    // SITUATION-shaped sibling, even though the two are different `TEMPBONUS` rows). A line
    // whose own occurrence (`seq`) is one that actually degraded is wiped to `Text`; a line
    // with no token of its own (`seq: None`, the no-token single-line fallback) keeps the old
    // whole-record behaviour, since it has no narrower occurrence to attribute this to.
    let degraded = !ctx.degradations.is_empty();
    if degraded {
        acc.also.clear();
    }
    for line in acc.lines.iter_mut() {
        let this_degraded = match line.seq {
            Some(s) => failed_seqs.contains(&s),
            None => degraded,
        };
        if this_degraded {
            line.value = SheetValue::Text;
            line.also.clear();
            line.target = None;
            line.bonus_type = None;
        }
    }
    let mut lines: Vec<Line> = std::mem::take(&mut acc.lines).into_iter().filter(|l| l.applies != Applies::Never).collect();
    if lines.is_empty() {
        lines.push(Line { seq: None, suffix: None, label: label.clone(), value: SheetValue::Text, also: Vec::new(), target: None, bonus_type: None, applies: Applies::Always, prose: Vec::new() });
    } else if lines[0].applies != Applies::Always && (pool == "special_ability" || principal_carries_more_than_its_line(&lines, &acc, &out, &record.id)) {
        // SD-36 Epic F1c-2 (defect D2): a line's own condition gates only that line. The
        // principal rule (index 0, `id == record.id`) is the RECORD: the held-set fixpoint admits
        // it by its `applies`, every outgoing `Granter::Rule(record.id)` edge hangs off it, its
        // siblings are held with it, and it carries the record's grants, offers and prose. When
        // the first line pushed carries a PRE of its own (a `BONUS:...|PRE...` token), making it
        // the principal hoisted that line's condition onto everything the record holds --
        // `fighter_class`'s level-20 `BONUS:ABILITYPOOL|Weapon Mastery` gate shut the whole
        // fighter closure at levels 1-19. The record gets its own principal line carrying only
        // the record's gates, and the gated line becomes a sibling carrying its own condition.
        // A record that IS its one line (no sibling, grant, offer or outgoing edge) keeps the
        // line as its principal (CONV-02): there is nothing else for the condition to shut --
        // except a special ability, which the character holds by name whatever its bonus's gate
        // (`Domains.MOD`'s cleric-only `BONUS:ABILITYPOOL` hid the inquisitor's Domains).
        // The principal keeps the label it carried before the split (CONV-02: the record's own
        // label for a single-line record, else the first line's), so every join over principal
        // labels resolves exactly as before.
        let principal_label = if lines.len() > 1 { lines[0].label.clone() } else { label.clone() };
        if !principal_carries_more_than_its_line(&lines, &acc, &out, &record.id) && !lines[0].suffix.as_deref().is_some_and(|s| s.starts_with("spell")) {
            // A special ability split only for its gate: its one line keeps the words it printed
            // under before the split (`Gunslinger Initiative`).
            lines[0].label = label.clone();
        }
        lines.insert(0, Line { seq: None, suffix: None, label: principal_label, value: SheetValue::Text, also: Vec::new(), target: None, bonus_type: None, applies: Applies::Always, prose: Vec::new() });
    } else if lines[0].suffix.as_deref().is_some_and(|s| s.starts_with("spell")) {
        // A record's principal is the record (an item, a class feature, a racial trait): a spell
        // it casts keeps its own `#spell<n>_<spell>` line and the spell's name, which the
        // principal (labelled with the record) would lose. An item is held whoever wears it; any
        // other record keeps the gate the folded line gave it, so it is held exactly as before.
        let applies = if record.kind == "equipment" { Applies::Always } else { lines[0].applies.clone() };
        lines.insert(0, Line { seq: None, suffix: None, label: label.clone(), value: SheetValue::Text, also: Vec::new(), target: None, bonus_type: None, applies, prose: Vec::new() });
    }
    // SD-36 Epic E CONV-02: a single-line record's one line IS the record -- the assembled
    // (OUTPUTNAME/PI-aware) `label` above is always right for it, and must never be second-
    // guessed by comparing text, because the generic BONUS branch's own label format is
    // LITERALLY `"{record.name} ({words})"` (see `bonus_targets`'s callers below) -- never
    // equal to bare `record.name`, by construction, even when this is the record's only line
    // (`core_rulebook:race_trait:human_ability_scores`'s sole line is
    // "+2 to One Ability Score (ability bonus picks)", not "+2 to One Ability Score", even
    // though the record IS that single ability-bonus pick and nothing else). Comparing
    // `line.label == record.name` caught the Wolf/Staff MULTI-line cases only by coincidence
    // (a record's other lines rarely collide with its own name) and broke every single-line
    // record built this way. The real, precise line is "does a LATER line exist that this
    // line's assembled label could be discarding" -- exactly `lines.len() > 1`.
    let is_multi_line = lines.len() > 1;
    // SD-37 E4.1: a Starfinder race's racial Hit Points, a sibling of its own (`#race_hp`) pushed
    // after the principal and label rules above, so no existing line's id, label or value moves.
    if ctx.tree.system == GameSystem::Starfinder1e && record.kind == "race" {
        match sf_race_hit_points(ctx.tree, closure) {
            Ok(Some((target, n))) => lines.push(Line {
                seq: None,
                suffix: Some("race_hp".into()),
                label: format!("{label} (racial Hit Points)"),
                value: SheetValue::Number(Expr::Const(n as i32)),
                also: Vec::new(),
                target: Some(target),
                bonus_type: None,
                applies: Applies::Always,
                prose: Vec::new(),
            }),
            Ok(None) => {}
            Err(why) => ctx.defect("sf-race-hit-points-unresolved", format!("{}: {why}", record.id)),
        }
    }
    // SD-37 E6.2: a selection hop's ability pools, siblings pushed after the label rule above.
    lines.extend(std::mem::take(&mut acc.sf_hop_pool_lines));
    // SD-37 E4.4: a Starfinder class's spell progression (`sf_spell_progression`), siblings of
    // their own pushed after every existing line, so no existing line's id, label or value moves.
    // A Pathfinder class's `CAST:` / `KNOWN:` level lines lower the same way.
    if record.kind == "class" {
        let class = super::ctx::own_class_id(record);
        match sf_spell_progression(&mut ctx, closure, &class) {
            Ok(rows) => {
                for r in rows {
                    let (target, words, suffix) = if r.known {
                        (BonusTarget::SpellsKnown { class: class.clone(), level: r.spell_level }, "spells known", "spells_known")
                    } else {
                        (BonusTarget::SpellCell { class: class.clone(), level: r.spell_level }, "spells per day", "spells_per_day")
                    };
                    lines.push(Line {
                        seq: None,
                        suffix: Some(format!("{suffix}_{}", r.spell_level)),
                        label: format!("{label} (level {} {words})", r.spell_level),
                        value: SheetValue::Number(r.value),
                        also: Vec::new(),
                        target: Some(target),
                        bonus_type: None,
                        applies: Applies::Compare { lhs: Expr::ClassLevel(class.clone()), op: Cmp::Gte, rhs: Expr::Const(i32::from(r.first)) },
                        prose: Vec::new(),
                    });
                }
            }
            Err(why) if ctx.tree.system == GameSystem::Starfinder1e => ctx.defect("sf-spell-progression-unresolved", format!("{}: {why}", record.id)),
            Err(why) => ctx.defect("spell-progression-unresolved", format!("{}: {why}", record.id)),
        }
        let known = std::mem::take(&mut acc.known_spells);
        lines.extend(known_spell_lines(&mut ctx, closure, &class, &label, &known, &acc.spell_lists));
    }
    let mut principal_also = std::mem::take(&mut acc.also);
    for (i, line) in lines.into_iter().enumerate() {
        let id = match (&line.suffix, i) {
            (_, 0) => record.id.clone(),
            (Some(s), _) => format!("{}#{s}", record.id),
            (None, n) => format!("{}#{n}", record.id),
        };
        let mut also = line.also;
        if i == 0 {
            also.append(&mut principal_also);
        }
        let mut line_prose = line.prose;
        if i == 0 {
            line_prose.extend(prose.iter().cloned());
        }
        out.rules.push(SheetRule {
            id,
            // SD-35 AT-35-E5-003: five `mythic_adventures` templates carry upstream PCGen's
            // editorial admission in the record NAME (`... ~ Agile (Not Implemented)`), not
            // only in a description. One scrub here covers every line's label -- principal
            // and derived alike.
            //
            // SD-36 Epic E CONV-02: the principal line (`i == 0`) only inherits the
            // OUTPUTNAME-aware `label` computed above ONLY for a single-line record (see
            // `is_multi_line` above) or for `kind` in `{"equipment", "class"}` -- an item's
            // principal row is the item a player holds and looks up by name (CONV-04), and a
            // class's principal row is the class itself
            // (`pilot_compute::class_chassis_sheet_rules` reads `principal.label` as the
            // class's own display name), so neither is one of the several effects the record
            // grants even when it has more than one line. Every OTHER multi-line record's
            // first line keeps its own distinct descriptive label, whichever index it lands
            // at -- before this, the Wolf's Survival "track by scent" bonus printed as bare
            // "Wolf" only because it happened to be the first BONUS row the closure walk
            // reached, while its 6 sibling ability-score lines (never first) always kept their
            // own labels correctly.
            // A special ability's principal is the ability as PCGen lists it (`Rage`, `Skilled`),
            // not its first bonus (`Rage (Will save)`): the bonus lines keep their own words.
            label: strip_editorial_not_implemented_markers(&if i == 0 && (!is_multi_line || matches!(record.kind.as_str(), "equipment" | "class") || pool == "special_ability") { label.clone() } else { line.label }),
            value: line.value,
            also,
            prose: line_prose,
            applies: Applies::all(vec![record_applies.clone(), line.applies]),
            target: line.target,
            bonus_type: line.bonus_type,
            print: acc.print,
            pool: pool.clone(),
            tags: if line.suffix.as_ref().is_some_and(|suffix| acc.natural_secondary.contains(suffix)) {
                acc.tags.iter().cloned().chain(["NaturalSecondary".to_owned()]).collect()
            } else {
                acc.tags.clone()
            },
            subject: acc.subject,
            repeatable: acc.repeatable,
            granted_by: if i == 0 { acc.granted_by.clone() } else { Vec::new() },
            offers: if i == 0 { acc.offers.clone() } else { None },
            grants: if i == 0 { acc.grants.clone() } else { Vec::new() },
            closure_complete: false,
            always_held: false,
            provenance: provenance.clone(),
        });
    }
    out.refusals = ctx.refusals;
    out.degradations = ctx.degradations;
    out.tokens = ctx.tokens;
    out.refusal_under = ctx.refusal_under;
    out.degraded_under = ctx.degraded_under;
    out.defects = ctx.defects;
    out.var_names = ctx.var_names;
    out.var_labels = ctx.var_labels;
    for (row, grant) in std::mem::take(&mut acc.correction_grants) {
        correction_rules(tree, index, record, row, grant, &mut out);
    }
    out
}

/// A correction row (`closure::CORRECTION_ROWS`) a record grants. No inventory unit stands for it,
/// so its rule is written beside its granter's, under an id of its own, held by that grant.
fn correction_rules(tree: &PinnedTree, index: &CorpusIndex, granter: &RecordRef, row: RowRef, grant: Grant, out: &mut Converted) {
    let text = tree.row_text(row);
    let (name, _) = super::closure::tokenize_row(text);
    let key = text.split('\t').find_map(|t| t.strip_prefix("KEY:")).unwrap_or(&name).trim().to_string();
    let record = RecordRef {
        id: format!("{}:{}:{}", granter.book, granter.kind, slug(&key)),
        book: granter.book.clone(),
        kind: granter.kind.clone(),
        name,
        key,
        category: granter.category.clone(),
        type_facet: String::new(),
        rel_path: tree.files[row.file].rel_path.clone(),
        line: row.line,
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
    let closure = tree.closure(&record.rel_path, record.line, None, &record.category, &record.key, None);
    let mut converted = convert_record(tree, index, &record, &closure);
    if let Some(principal) = converted.rules.first_mut() {
        principal.granted_by.push(grant);
    }
    out.rules.append(&mut converted.rules);
    out.grants_out.append(&mut converted.grants_out);
    out.var_contribs.append(&mut converted.var_contribs);
    out.var_declares.append(&mut converted.var_declares);
    out.var_names.append(&mut converted.var_names);
    out.var_labels.append(&mut converted.var_labels);
    out.refusals.append(&mut converted.refusals);
    for (kind, mut lines) in converted.defects {
        out.defects.entry(kind).or_default().append(&mut lines);
    }
}

/// SD-36 Epic F1c-2: whether the record's principal rule carries anything beyond its first line
/// -- a sibling line, a grant or offer of its own, or a grant edge it hands to another record
/// (`Granter::Rule(record id)`) -- that the first line's own condition must not gate.
fn principal_carries_more_than_its_line(lines: &[Line], acc: &Acc, out: &Converted, record_id: &str) -> bool {
    lines.len() > 1
        || !acc.grants.is_empty()
        || acc.offers.is_some()
        || out.grants_out.iter().any(|(_, g)| matches!(&g.by, Granter::Rule(r) if r == record_id))
}

fn dedup(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v.dedup();
    v
}

fn gates_of(ctx: &mut RecordCtx, gates: &[String], level_gate: Option<u8>) -> Result<Applies, String> {
    let mut terms = Vec::new();
    for g in gates {
        if g == "PRE:.CLEAR" {
            terms.clear();
            continue;
        }
        terms.push(convert_pre_token(ctx, g)?);
    }
    if let Some(l) = level_gate
        && let Some(cls) = ctx.owning_class.clone()
    {
        terms.push(Applies::Compare { lhs: Expr::ClassLevel(cls), op: Cmp::Gte, rhs: Expr::Const(l as i32) });
    }
    Ok(Applies::all(terms))
}

/// The class principal's skill-ranks row label; `class_chassis_sheet_rules` reads it by name.
const SKILL_RANKS_LABEL: &str = "Skill ranks per level";

/// A Starfinder item's price row label (credits); `pilot_compute::sf_loadout` reads it by name.
const SF_PRICE_LABEL: &str = "Price";

/// A `STARTSKILLPTS` value as one number: a literal (`STARTSKILLPTS:4`), or a bare variable the
/// record's own closure `DEFINE`s with a literal and raises only by unconditional literal
/// `BONUS:VAR` rows outside any level line (`STARTSKILLPTS:FighterSkillPoints` +
/// `DEFINE:FighterSkillPoints|0` + `BONUS:VAR|FighterSkillPoints|2`, `cr_classes.lst:141` -> 2).
/// Anything else -- an arithmetic formula, a variable some row raises behind a condition or on a
/// level line, a variable the closure does not define -- is `None`.
fn start_skill_points(ctx: &RecordCtx, value: &str) -> Option<u32> {
    if let Ok(n) = value.parse::<u32>() {
        return Some(n);
    }
    if value.is_empty() || !value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let mut initial: Option<i64> = None;
    let mut raised: i64 = 0;
    for row in &ctx.closure.rows {
        for (key, val) in &row.tokens {
            match key.as_str() {
                "DEFINE" => {
                    let Some((name, init)) = val.split_once('|') else { continue };
                    if !name.trim().eq_ignore_ascii_case(value) {
                        continue;
                    }
                    if row.level_gate.is_some() || initial.is_some() {
                        return None;
                    }
                    initial = Some(init.trim().parse().ok()?);
                }
                "BONUS" => {
                    let fields: Vec<&str> = val.split('|').collect();
                    if fields.first() != Some(&"VAR") || !fields.get(1).is_some_and(|names| names.split(',').any(|n| n.trim().eq_ignore_ascii_case(value))) {
                        continue;
                    }
                    if fields.len() != 3 || row.level_gate.is_some() {
                        return None;
                    }
                    raised += fields[2].trim().parse::<i64>().ok()?;
                }
                _ => {}
            }
        }
    }
    u32::try_from(initial? + raised).ok()
}

/// SD-37 E5.3: a Starfinder equipment modifier states its item level and bulk as special
/// properties (`SPROP:ItemLevel=1`, `SPROP:Bulk=L`, `scr_equipmods.lst`); they are its stat
/// rows -- `"Item level"` and the `"Quality"` row `Bulk: <bulk>`, the shapes an equipment record
/// carries (`QUALITY:Bulk|L`) and `pilot_compute::sf_loadout` reads -- not prose. `None` for
/// every other value, kind and system.
fn sf_modifier_stat(system: GameSystem, kind: &str, value: &str) -> Option<(&'static str, String)> {
    if system != GameSystem::Starfinder1e || kind != "equipment_modifier" {
        return None;
    }
    let (head, rest) = value.split_once('=')?;
    let rest = rest.trim();
    match head.trim() {
        "ItemLevel" if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) => Some(("Item level", rest.to_string())),
        "Bulk" | "BULK" if rest == "L" || rest == "-" || (!rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())) => {
            Some(("Quality", format!("Bulk: {rest}")))
        }
        _ => None,
    }
}

/// The stat-block label of a Starfinder ability-score kit ([`sf_kit_base_scores`]).
const SF_KIT_SCORES_LABEL: &str = "Base ability scores";

/// SD-37 E5.4: `KIT:<n>|<name>` names a `STARTPACK:<name>` row of a kit file; when every line of
/// that kit is a `STAT:` line, the scores it sets, as printed words (`Str 6, Dex 16, Int 6, Wis 8,
/// Cha 6`, in the order the kit states them). `None` for a kit that does anything else (gear,
/// funds, feats), or that the tree does not hold.
fn sf_kit_base_scores(tree: &PinnedTree, value: &str) -> Option<String> {
    use super::closure::FileFamily;
    let name = value.split_once('|').map(|(_, n)| n).unwrap_or(value).trim();
    for file in tree.files.iter().filter(|f| f.family == FileFamily::Kit && !f.is_pfs) {
        let Some(start) = file.lines.iter().position(|l| {
            l.split('\t').next().and_then(|h| h.trim().strip_prefix("STARTPACK:")).is_some_and(|n| n.trim().eq_ignore_ascii_case(name))
        }) else {
            continue;
        };
        let body: Vec<&str> = file.lines[start + 1..]
            .iter()
            .map(|l| l.trim_end_matches('\r'))
            .take_while(|l| !l.trim().is_empty() && !l.trim_start().starts_with("STARTPACK:"))
            .filter(|l| !l.trim_start().starts_with('#'))
            .collect();
        if body.is_empty() || !body.iter().all(|l| l.trim().starts_with("STAT:")) {
            return None;
        }
        let mut words = Vec::new();
        for line in body {
            for pair in line.trim().trim_start_matches("STAT:").split('|') {
                let (stat, n) = pair.split_once('=')?;
                let n: i64 = n.trim().parse().ok()?;
                let stat = stat.trim().to_ascii_lowercase();
                let mut chars = stat.chars();
                let word: String = chars.next().map(|c| c.to_ascii_uppercase()).into_iter().chain(chars).collect();
                words.push(format!("{word} {n}"));
            }
        }
        return (!words.is_empty()).then(|| words.join(", "));
    }
    None
}

/// The creature kits of the tree that add levels of the class named `class`: each kit (a
/// `STARTPACK:` row of a kit file, outside `_pfs/`) whose every line either adds class levels
/// (`CLASS:<name> LEVEL:<n>`) or holds an internal flag (`ABILITY:CATEGORY=Internal|...`), with the
/// levels of `class` it adds: `(kit name, n)` (`b1_kits_race.lst:1791-1793`, `Dragon Age 12 ~ Great
/// Wyrm` -> `CLASS:Dragon LEVEL:22`). A kit that adds anything else (gear, feats, scores) is not one.
fn creature_kits(tree: &PinnedTree, class: &str) -> Vec<(String, u8)> {
    let mut out = Vec::new();
    for file in tree.files.iter().filter(|f| !f.is_pfs && f.rel_path.rsplit('/').next().is_some_and(|base| base.to_ascii_lowercase().contains("kit"))) {
        let lines: Vec<&str> = file.lines.iter().map(|l| l.trim_end_matches('\r')).collect();
        for (at, head) in lines.iter().enumerate() {
            let Some(name) = head.split('\t').next().and_then(|h| h.trim().strip_prefix("STARTPACK:")) else { continue };
            let body: Vec<&str> = lines[at + 1..]
                .iter()
                .take_while(|l| !l.trim().is_empty() && !l.trim_start().starts_with("STARTPACK:"))
                .filter(|l| !l.trim_start().starts_with('#'))
                .copied()
                .collect();
            let creature = body.iter().all(|l| l.trim_start().starts_with("CLASS:") || l.trim_start().starts_with("ABILITY:CATEGORY=Internal|"));
            if !creature {
                continue;
            }
            let levels: u32 = body
                .iter()
                .filter_map(|l| {
                    let mut fields = l.split('\t').map(str::trim).filter(|f| !f.is_empty());
                    let named = fields.next()?.strip_prefix("CLASS:")?.eq_ignore_ascii_case(class);
                    let n = fields.find_map(|f| f.strip_prefix("LEVEL:"))?.parse::<u32>().ok()?;
                    named.then_some(n)
                })
                .sum();
            if let Ok(n) = u8::try_from(levels)
                && n >= 1
            {
                out.push((name.trim().to_string(), n));
            }
        }
    }
    out
}

/// The misfire value a firearm's special property states: `Misfire 1-2 (5 ft.)` -> `1-2`,
/// `Misfire on 1-5 (5 ft)` -> `1-5`; `None` when the words do not open with `Misfire`.
pub fn firearm_misfire(sprop: &str) -> Option<String> {
    let rest = sprop.trim().strip_prefix("Misfire ")?;
    let rest = rest.strip_prefix("on ").unwrap_or(rest);
    let value: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '-').collect();
    let value = value.trim_end_matches('-');
    (!value.is_empty() && value.starts_with(|c: char| c.is_ascii_digit())).then(|| value.to_owned())
}

/// The most of any one load a `CONTAINS:` row holds (`1|FirearmBullet=1|FirearmPellet=1` -> 1,
/// `1|FirearmCartridge=4` -> 4): a firearm's capacity. `None` when no load names a count.
pub fn firearm_capacity(contains: &str) -> Option<u32> {
    contains.split('|').skip(1).filter_map(|load| load.split_once('=')?.1.trim().parse::<u32>().ok()).max()
}

fn push_stat(acc: &mut Acc, label: &str, pieces: Vec<ProsePiece>) {
    if pieces.is_empty() {
        return;
    }
    acc.stat_block.push(ProseSegment { family: ProseFamily::StatBlock(label.to_string()), pieces, applies: None, pick_last: false, suppress_when_all_zero: false });
}

fn text_stat(ctx: &mut RecordCtx, acc: &mut Acc, label: &str, value: &str, field: &str) {
    // `%%` -> `%`, the source's literal-percent escape, collapsed exactly as the `DESC:` path
    // collapses it in `prose::template_pieces` (SD-35 `AT-35-E6-003-SWEEP` cycle 17). A
    // stat-block field is prose that prints, and `core_rulebook:equipment:sphere_of_annihilation`
    // stated *"there is a 50%% chance (01-50 on d%%)"* in its Quality line — the ingest format's
    // own escape on a player's page. Collapsed here and not in `decode_entities`, because the
    // `DESC:` path reads `%%` itself and collapsing before it would turn the escape into a bare
    // slot marker.
    let text = decode_entities(value.trim()).replace("%%", "%");
    if text.is_empty() {
        return;
    }
    if pi_hit(ctx.tree.system, &text).is_some() {
        ctx.pi_term_hits.push(field.to_string());
        return;
    }
    // SD-36 F7b: a stat-block line is prose that prints, so a formula the source wrote into it
    // (`DURATION:(CASTERLEVEL) rounds`) lowers by the same rule as a description's.
    let pieces = super::prose::lower_prose_formulas(ctx, vec![ProsePiece::Text(text)], field);
    push_stat(acc, label, pieces);
}

/// A number-or-formula field as a stat-block piece: a literal stays text, anything else is a slot.
fn number_piece(ctx: &mut RecordCtx, field: &str) -> Result<ProsePiece, String> {
    let f = field.trim();
    if integer_literal(f).is_some() {
        return Ok(ProsePiece::Text(f.to_string()));
    }
    Ok(ProsePiece::Slot(convert_formula(ctx, f)?))
}

#[allow(clippy::too_many_arguments)]
fn convert_token(ctx: &mut RecordCtx, acc: &mut Acc, out: &mut Converted, key: &str, value: &str, level_gate: Option<u8>, row_kind: ClosureRowKind) -> Result<(), String> {
    let v = value.trim();
    match key {
        // SD-37 E5.4: a Starfinder starting kit that only sets ability scores (the drone
        // chassis' `KIT:1|Drone ~ Hover` -> `STARTPACK:Drone ~ Hover` / `STAT:STR=6|DEX=16|INT=6|
        // WIS=8|CHA=6`, `scr_kits.lst:9-10`) prints those scores as the record's
        // `StatBlock "Base ability scores"` row ([`sf_kit_base_scores`]). Any other kit stays
        // metadata, as before.
        "KIT" if ctx.tree.system == GameSystem::Starfinder1e && level_gate.is_none() => {
            if let Some(text) = sf_kit_base_scores(ctx.tree, v) {
                acc.stat_block.retain(|seg| !matches!(&seg.family, ProseFamily::StatBlock(l) if l == SF_KIT_SCORES_LABEL));
                push_stat(acc, SF_KIT_SCORES_LABEL, vec![ProsePiece::Text(text)]);
            }
        }
        // SD-37 E5.4: a Starfinder race's `MONSTERCLASS:<class>:<n>` -- the class a creature of
        // the race holds (`scr_races.lst:20`, the drone: `MONSTERCLASS:Drone:1`) -- is a grant of
        // that class's record by the race, so the class's base attack and save rows print for a
        // follower of the race. A class no record stands for is named, never guessed.
        "MONSTERCLASS" if ctx.tree.system == GameSystem::Starfinder1e && ctx.record.kind == "race" => {
            let class = v.split(':').next().unwrap_or_default().trim().to_ascii_uppercase();
            match ctx.index.classes.get(&class) {
                Some((rule_id, _)) => out.grants_out.push((rule_id.clone(), Grant { by: Granter::Rule(ctx.record.id.clone()), when: Applies::Always })),
                None => ctx.defect("unresolved-references", format!("{}: MONSTERCLASS|{v}", ctx.record.id)),
            }
        }
        // A Pathfinder creature's `MONSTERCLASS:<class>:<n>` is its racial hit dice:
        // `<n>` levels of that Monster-typed class, held as class levels by a character of the
        // race. Declared on the record as `<class rule id>:<n>`; a later row restates it. A class
        // no record stands for, or a count that is not a whole number from 1 to 255, is named.
        "MONSTERCLASS" if ctx.tree.system == GameSystem::Pathfinder1e && matches!(ctx.record.kind.as_str(), "monster" | "race") => {
            let held = v.rsplit_once(':').and_then(|(class, n)| {
                let n = n.trim().parse::<u8>().ok().filter(|n| *n >= 1)?;
                ctx.index.classes.get(&class.trim().to_ascii_uppercase()).map(|(rule_id, _)| format!("{rule_id}:{n}"))
            });
            match held {
                Some(value) => {
                    acc.grants.retain(|e| !matches!(e, Effect::FactDeclare { name, .. } if name == RACIAL_HIT_DICE_FACT));
                    acc.grants.push(Effect::FactDeclare { name: RACIAL_HIT_DICE_FACT.to_string(), value });
                }
                None => ctx.defect("unresolved-references", format!("{}: MONSTERCLASS|{v}", ctx.record.id)),
            }
        }
        // How many legs a Pathfinder creature stands on (`LEGS:4`), declared on its record for the
        // carrying capacity of four legs or more. A later row restates it; a value that is not a
        // whole number declares nothing.
        "LEGS" if ctx.tree.system == GameSystem::Pathfinder1e => {
            acc.grants.retain(|e| !matches!(e, Effect::FactDeclare { name, .. } if name == LEGS_FACT));
            if let Ok(legs) = v.trim().parse::<u16>() {
                acc.grants.push(Effect::FactDeclare { name: LEGS_FACT.to_string(), value: legs.to_string() });
            }
        }
        // SD-37 E4.5: a Starfinder item's `COST:` is its price in credits, a term of the
        // credits-spent sheet total (`decisions.md §5`), so it prints as the item's
        // `StatBlock "Price"` row -- the stat-block shape the engine already reads for an
        // armour's max Dex. A later row restates it (`.MOD`), so the last statement wins. A
        // price that is not one whole number prints no row and is named in
        // `_defects/sf-price-unresolved.json`, never guessed. Pathfinder's `COST:` stays
        // metadata (its prices are read from the corpus, `CorpusEquipmentRecord`).
        // SD-37 E5.3: an equipment modifier's `COST:` (an armour upgrade's, `scr_equipmods.lst`)
        // is its price the same way; installed, it is a term of the credits spent.
        "COST" if ctx.tree.system == GameSystem::Starfinder1e && matches!(ctx.record.kind.as_str(), "equipment" | "equipment_modifier") => match integer_literal(v) {
            Some(n) if n >= 0 && level_gate.is_none() => {
                acc.stat_block.retain(|seg| !matches!(&seg.family, ProseFamily::StatBlock(l) if l == SF_PRICE_LABEL));
                push_stat(acc, SF_PRICE_LABEL, vec![ProsePiece::Text(n.to_string())]);
            }
            _ => ctx.defect("sf-price-unresolved", format!("{}: {v}", ctx.record.id)),
        },
        // A deity's favored weapon, for the classes whose grant names it (`ProfRef::DeityFavoredWeapon`).
        // Declared on the deity's record and never granted there: a deity is not held.
        "DEITYWEAP" if ctx.tree.system == GameSystem::Pathfinder1e => {
            for weapon in v.split('|').map(str::trim).filter(|w| !w.is_empty()) {
                acc.grants.push(Effect::FactDeclare { name: DEITY_FAVORED_WEAPON_FACT.to_string(), value: tag_word(weapon) });
            }
        }
        // A deity's alignment (`ALIGN:NG`), for the gates that read it (`Holdable::DeityAlignment`: a
        // cleric's aura, channel energy). Declared on the deity's record, as its favored weapon is.
        "ALIGN" if ctx.tree.system == GameSystem::Pathfinder1e && ctx.record.kind == "deity" && !v.trim().is_empty() => {
            acc.grants.push(Effect::FactDeclare { name: DEITY_ALIGNMENT_FACT.to_string(), value: v.trim().to_string() });
        }
        // A race's familiarity, `TYPE.Elven=Martial`: those weapons are Martial for its holder, so
        // proficiency still turns on the Martial tier. Membership resolves here, as every `TYPE`
        // selector does. Only the Martial rows reach a sheet: `Shieldbash=Simple` names no weapon.
        "CHANGEPROF" if ctx.tree.system == GameSystem::Pathfinder1e => {
            if let Some((list, "Martial")) = v.split_once('=') {
                let membership = weapon_membership::index(ctx.tree);
                let mut weapons = BTreeSet::new();
                for item in list.split(',').map(str::trim).filter(|w| !w.is_empty()) {
                    match item.strip_prefix("TYPE.").or_else(|| item.strip_prefix("TYPE=")) {
                        Some(raw) => weapons.extend(membership.members_with_all(&tags_of(raw))),
                        None => {
                            weapons.insert(item.to_string());
                        }
                    }
                }
                for weapon in weapons {
                    acc.grants.push(Effect::FactDeclare { name: WEAPON_TREATED_AS_MARTIAL_FACT.to_string(), value: weapon });
                }
            }
        }
        // A Pathfinder item's `EQMOD:` names the equipment modifiers built into it
        // (Celestial Armor's `Special Ability ~ +3 ~ Armor`, `cr_equip_arms_armor.lst:66`). Each
        // modifier's armour bonus (`BONUS:COMBAT|AC|3|TYPE=ArmorEnhancement`, `cr_equipmods.lst:300`)
        // is a line of the item, under the bonus's own gates. Its other rows (price, weight, check
        // penalty) stay with the modifier: the item's own rows already state them.
        "EQMOD" if ctx.tree.system == GameSystem::Pathfinder1e && ctx.record.kind == "equipment" => {
            use super::closure::{tokenize_row, FileFamily};
            for key in v.split('.').map(|k| k.split('|').next().unwrap_or_default().trim()).filter(|k| !k.is_empty()) {
                let upper = key.to_ascii_uppercase();
                let mut rows: Vec<_> = ctx.tree.keyed_index.get(&(FileFamily::EquipmentModifier, String::new(), upper.clone())).copied().into_iter().collect();
                rows.extend(ctx.tree.mods_for(FileFamily::EquipmentModifier, "", &upper).iter().copied());
                for r in rows {
                    let (name, tokens) = tokenize_row(ctx.tree.row_text(r));
                    for (_, bonus) in tokens.iter().filter(|(k, _)| k.trim() == "BONUS") {
                        let (fields, gates) = split_gates(bonus);
                        if fields.len() < 3 || !fields[0].trim().eq_ignore_ascii_case("COMBAT") || !fields[1].trim().eq_ignore_ascii_case("AC") {
                            continue;
                        }
                        let line = gates_of(ctx, &gates, level_gate).and_then(|when| Ok((when, convert_formula(ctx, &fields[2])?)));
                        match line {
                            Ok((applies, expr)) => acc.eqmod_armour_lines.push(Line {
                                seq: ctx.current_seq,
                                suffix: None, // numbered when appended after the item's own lines
                                label: format!("{} ({})", ctx.record.name, name.trim()),
                                value: SheetValue::Number(expr),
                                also: Vec::new(),
                                target: Some(BonusTarget::Ac),
                                bonus_type: fields.iter().skip(3).find_map(|f| parse_bonus_type(f)),
                                applies,
                                prose: Vec::new(),
                            }),
                            Err(why) => ctx.defect("eqmod-armour-bonus-unconverted", format!("{}: {key}: {why}", ctx.record.id)),
                        }
                    }
                }
            }
        }
        // A Pathfinder class's `SPELLSTAT:<ability>` is the ability its spell DCs
        // and concentration read, declared on the class (`SPELL_STAT_FACT`). A later row restates
        // it. `SPELLSTAT:OTHER` (the ability is set elsewhere) names no ability and declares nothing.
        "SPELLSTAT" if ctx.tree.system == GameSystem::Pathfinder1e && ctx.record.kind == "class" => {
            acc.grants.retain(|e| !matches!(e, Effect::FactDeclare { name, .. } if name == SPELL_STAT_FACT));
            if let Some(ab) = super::formula::ability(&v.to_ascii_uppercase()) {
                acc.grants.push(Effect::FactDeclare { name: SPELL_STAT_FACT.to_string(), value: format!("{ab:?}") });
            }
        }
        // A class's named known spells (`KNOWNSPELLS:Detect Psionics`), lowered at assembly, where
        // the class's spell table is read. `LEVEL=n` of 1 or more is a class that knows its whole
        // list, declared as a fact; `LEVEL=0` alone is every cantrip only, and stays metadata.
        "KNOWNSPELLS" if ctx.record.kind == "class" => {
            let whole = v.split('|').any(|n| n.trim().strip_prefix("LEVEL=").and_then(|l| l.parse::<u8>().ok()).is_some_and(|l| l >= 1));
            let fact = Effect::FactDeclare { name: KNOWS_WHOLE_LIST_FACT.to_string(), value: "true".into() };
            if whole && !acc.grants.contains(&fact) {
                acc.grants.push(fact);
            }
            for name in v.split('|').map(str::trim).filter(|n| !n.is_empty() && !n.contains('=')) {
                acc.known_spells.push(name.to_string());
            }
        }
        // The class lists a class's spells come from (`SPELLLIST:2|Druid|Ranger`).
        "SPELLLIST" if ctx.record.kind == "class" => {
            acc.spell_lists.extend(v.split('|').skip(1).map(|c| c.trim().to_string()).filter(|c| !c.is_empty()));
        }
        // A template's `SIZE:` sets the creature's size category (a letter, or a formula such as the
        // dragon's `SIZE:DragonSizeTracker`). A formula the reader cannot take stays metadata.
        "SIZE" if ctx.record.kind == "template" => {
            const LETTERS: &str = "FDTSMLHGC";
            let size = v.trim();
            let expr = if size.len() == 1 { LETTERS.find(size).map(|ordinal| Expr::Const(ordinal as i32)) } else { convert_formula(ctx, size).ok() };
            if let Some(expr) = expr {
                acc.lines.push(Line {
                    seq: ctx.current_seq,
                    suffix: Some("size".into()),
                    label: format!("{} (size)", ctx.record.name),
                    value: SheetValue::Number(expr),
                    also: Vec::new(),
                    target: Some(BonusTarget::Other(SIZE_CATEGORY_TARGET.into())),
                    bonus_type: None,
                    applies: Applies::Always,
                    prose: Vec::new(),
                });
            }
        }
        // ---- identity / metadata rows ------------------------------------------------------
        "KEY" | "SORTKEY" | "SOURCEPAGE" | "SOURCELONG" | "SOURCESHORT" | "SOURCEWEB" | "SOURCEDATE" | "SOURCELINK" | "KIT" | "STARTFEATS" | "FAVCLASS" | "LEVELSPERFEAT" | "RACETYPE"
        | "RACESUBTYPE" | "SUBRACE" | "DEITYWEAP" | "ALIGN" | "USEUNTRAINED" | "ROLE" | "NAMEOPT" | "ITYPE" | "REPLACES" | "FORMATCAT" | "ASSIGNTOALL" | "REGION" | "SUBREGION" | "REMOVABLE" | "VARIANTS"
        | "INFO" | "EXCLUSIVE" | "ALLOWBASECLASS" | "EXCLASS" | "WEAPONBONUS" | "ACHECK" | "CHANGEPROF" | "ADDSPELLLEVEL" | "WT" | "COST" | "PLUS" | "ADDLEVEL" | "KEYSTAT" | "ITEM" | "EQMOD"
        | "ALTEQMOD" | "PROFICIENCY" | "WIELD" | "CHARGES" | "BASEITEM" | "BASEQTY" | "MODS" | "SIZE" | "LEGS" | "HANDS" | "SPELLLEVEL" | "SPELLKNOWN" | "CRMOD"
        | "DEFINESTAT" | "STAT" | "AC" | "LEVELADJUSTMENT" | "SITUATION" | "MONSTERCLASS" | "FACTSET"
        // SD-35 AT-35-E4-001. The class-chassis and equipment-bookkeeping heads the table
        // maps `Metadata`: the class chassis / equipment record already holds each of these,
        // and none of them is a term of a sheet total, so the converter reads and drops them
        // rather than degrading the record for a head the table had no row for.
        | "ALTTYPE" | "ARMORTYPE" | "BONUSSPELLSTAT" | "GROUP" | "ITEMCREATE" | "KNOWNSPELLS"
        | "MEMORIZE" | "MODTOSKILLS" | "NUMPAGES" | "PAGEUSAGE" | "SLOTS" | "SPELLBOOK"
        | "SPELLLIST" | "SPELLSTAT" => {}
        // SD-36 Epic F3b2. `STARTSKILLPTS:x` -- "how many skill points a character gains per
        // level" (PCGen `datafilesclasses.html`, `StartskillptsToken`: a class-line formula) --
        // prints as the class principal's `StatBlock "Skill ranks per level"` row, the same
        // prose-row shape `HD:` gives `"Hit die"`, so the class chassis reads it with the parser
        // it already has. A later row restates it (PCGen: base row, then `.MOD` rows), so the
        // last statement wins. A value this converter cannot fix to one number prints no row and
        // is named in `_defects/skill-ranks-unresolved.json` -- never a guessed count.
        "STARTSKILLPTS" => {
            let fixed = if level_gate.is_none() { start_skill_points(ctx, v) } else { None };
            acc.stat_block.retain(|seg| !matches!(&seg.family, ProseFamily::StatBlock(l) if l == SKILL_RANKS_LABEL));
            match fixed {
                Some(n) => push_stat(acc, SKILL_RANKS_LABEL, vec![ProsePiece::Text(n.to_string())]),
                None => ctx.defect("skill-ranks-unresolved", format!("{}: {v}", ctx.record.id)),
            }
        }
        // SD-35 AT-35-E6-001 (`epic-breakdown.md` `### AT-35-E6-001`, cycle 1 Discovery 3).
        // `MAXLEVEL:<n>` is the class's own level ceiling: above it the class's chassis rows
        // (base attack bonus, the three base saves) do not apply at all. The table
        // (`table.rs`) files it under `Family::Prereq`, and a ceiling IS a gate, so it
        // converts to one instead of being read and dropped as metadata. Nothing downstream
        // has to re-read a PCGen token to learn the ceiling: the live class chassis
        // (`rules_core::pilot_compute::class_chassis_sheet_rules`) reads it straight off the
        // converted `applies`.
        //
        // `MAXLEVEL:NOLIMIT` (38 corpus rows) states there is no ceiling -- no gate, not a
        // gate that is always false. A non-integer value this converter cannot read is left
        // ungated rather than guessed at, exactly as it was before this row existed.
        "MAXLEVEL" => {
            if let (Some(class), Ok(ceiling)) = (ctx.owning_class.clone(), v.parse::<i32>()) {
                acc.gates.push(Applies::Compare {
                    lhs: Expr::ClassLevel(class),
                    op: Cmp::Lte,
                    rhs: Expr::Const(ceiling),
                });
            }
        }
        // SD-35 AT-35-E4-001, row PROHIBITSPELL: the class's barred schools/descriptors are
        // the rule's own words on the sheet (`decisions.md` §1 form 3), never a number.
        // `PROHIBITED:<school>,...` (a class's barred schools, read since SD-36 F1c-3 on the
        // product-identity classes' continuation rows) prints exactly as `PROHIBITSPELL` does.
        "PROHIBITSPELL" | "PROHIBITED" => {
            let (fields, gates) = split_gates(v);
            let when = gates_of(ctx, &gates, level_gate)?;
            let barred: Vec<String> = fields
                .iter()
                .flat_map(|f| f.split(','))
                .map(|f| f.trim().replace("SCHOOL.", "").replace("DESCRIPTOR.", "").replace("SUBSCHOOL.", "").replace("SPELL.", ""))
                .filter(|f| !f.is_empty())
                .collect();
            if !barred.is_empty() {
                acc.special.push(ProseSegment {
                    family: ProseFamily::Special,
                    pieces: vec![ProsePiece::Text(format!("Prohibited: {}.", barred.join(", ")))],
                    applies: match when {
                        Applies::Always => None,
                        other => Some(other),
                    },
                    pick_last: false,
                    suppress_when_all_zero: false,
                });
            }
        }
        "CATEGORY" => {
            acc.category = v.to_string();
        }
        "TYPE" => {
            if v == ".CLEAR" {
                acc.tags.clear();
            } else if let Some(rest) = v.strip_prefix(".CLEAR.") {
                acc.tags = tags_of(rest);
            } else if row_kind == ClosureRowKind::Mod {
                for t in tags_of(v) {
                    if !acc.tags.contains(&t) {
                        acc.tags.push(t);
                    }
                }
            } else {
                acc.tags = tags_of(v);
            }
        }
        "VISIBLE" => {
            // Row VISIBLE (R1): print iff YES | EXPORT | QUALIFY; NO and DISPLAY held silently.
            let head = v.split('|').next().unwrap_or("").trim().to_ascii_uppercase();
            acc.print = matches!(head.as_str(), "YES" | "EXPORT" | "QUALIFY" | "");
        }
        "MULT" => acc.repeatable = v.eq_ignore_ascii_case("YES"),
        // `STACK` is not carried: the engine counts each held copy of a repeatable record (`HeldSet::copies`), as
        // PCGen applies every `BONUS` once per association whatever `STACK` says; `STACK:NO` only refuses the same
        // choice twice, which the pick's own target already refuses.
        "STACK" => {}
        "NAMEISPI" => {
            if v.eq_ignore_ascii_case("YES") {
                ctx.pi_declared.push("name".into());
            }
        }
        "DESCISPI" => {
            if v.eq_ignore_ascii_case("YES") {
                ctx.pi_declared.push("description".into());
                acc.desc_redacted = true;
            }
        }
        "OUTPUTNAME" => acc.output_name = Some(decode_entities(v)),
        "FACT" => {
            if let Some((name, val)) = v.split_once('|') {
                // SD-37 E3.4: a Starfinder fact's value prints (a deity's title), so it is
                // screened; a product-identity value is withheld, never printed. E3.5: so is a
                // fact whose name is product identity (`FACT:SkyfireCenturion|True`), which is
                // recorded without the name.
                if ctx.tree.system != GameSystem::Pathfinder1e {
                    if pi_hit(ctx.tree.system, name).is_some() {
                        ctx.pi_term_hits.push("fact name".to_string());
                        return Ok(());
                    }
                    if pi_hit(ctx.tree.system, val).is_some() {
                        ctx.pi_term_hits.push(format!("fact {}", name.trim()));
                        return Ok(());
                    }
                }
                acc.grants.push(Effect::FactDeclare { name: name.trim().to_string(), value: val.trim().to_string() });
            }
        }
        "DEFINE" => {
            if let Some((name, _)) = v.split_once('|') {
                let id = super::ctx::var_id(name);
                out.var_labels.entry(id.clone()).or_insert_with(|| name.trim().to_string());
                out.var_declares.push((id, name.trim().to_ascii_uppercase()));
            }
        }
        // ---- record-level gates ------------------------------------------------------------
        k if k.starts_with("PRE") || k.starts_with("!PRE") => {
            if k == "PRE" && v == ".CLEAR" {
                acc.gates.clear();
                return Ok(());
            }
            if k == "PRETYPE" {
                // Row PRETYPE: the ITEM's tags -- the rule's subject is the item.
                acc.subject = Subject::Item;
            }
            let a = convert_pre_token(ctx, &format!("{k}:{v}"))?;
            acc.gates.push(a);
        }
        // ---- prose rows --------------------------------------------------------------------
        "DESC" => {
            if v == ".CLEAR" {
                acc.desc.clear();
            } else if let Some(seg) = convert_desc_like(ctx, ProseFamily::Desc, v, "description")? {
                acc.desc.push(seg);
            }
        }
        "BENEFIT" => {
            if v == ".CLEAR" {
                acc.benefit.clear();
            } else if let Some(seg) = convert_desc_like(ctx, ProseFamily::Benefit, v, "benefit")? {
                acc.benefit.push(seg);
            }
        }
        "FUMBLERANGE" => {
            let range = v.trim();
            acc.firearm_fumble_range = (!range.is_empty()).then(|| range.to_owned());
        }
        "CONTAINS" => {
            if let Some(capacity) = firearm_capacity(v) {
                acc.firearm_capacity = Some(capacity);
            }
        }
        "SPROP" | "SAB" => {
            // SD-36 Epic E engine-P2-1: a handful of source `.lst` rows double the token key
            // into the free-text value itself (`SPROP:SPROP:On command...`), so the value the
            // tokenizer hands us after splitting on the FIRST colon still starts with the same
            // key echoed back. Strip that echo before it reaches player-facing prose --
            // `inner_sea_intrigue:equipment_modifier:special_ability_transformative_greater_melee`
            // is the one live corpus record this fires on today.
            let v = v.strip_prefix(&format!("{key}:")).unwrap_or(v);
            if key == "SPROP" {
                if let Some(misfire) = firearm_misfire(v) {
                    acc.firearm_misfire = Some(misfire);
                } else if v.to_ascii_lowercase().contains("never misfires") {
                    // A copy that never misfires (Pistol of the Infinite Sky) drops its base's value.
                    acc.firearm_misfire = None;
                    acc.firearm_fumble_range = None;
                }
            }
            if key == "SPROP"
                && let Some((label, text)) = sf_modifier_stat(ctx.tree.system, &ctx.record.kind, v)
            {
                push_stat(acc, label, vec![ProsePiece::Text(text)]);
            } else if v == ".CLEAR" {
                acc.special.clear();
            } else if let Some(seg) = convert_positional(ctx, ProseFamily::Special, v, key.to_ascii_lowercase().as_str())? {
                acc.special.push(seg);
            }
        }
        "TEMPDESC" => {
            acc.tempdesc_seen = true;
            if let Some(seg) = convert_labelled(ctx, ProseFamily::WhenActive, v, "tempdesc", false)? {
                acc.when_active.push(seg);
            }
        }
        "ASPECT" => {
            let (fields, gates) = split_gates(v);
            let sub = fields.first().map(|s| s.trim().to_string()).unwrap_or_default();
            if sub.contains("[redacted") {
                ctx.pi_declared.push("aspect".into());
                return Ok(());
            }
            if sub.contains('%') {
                // C21: a malformed sub-key carrying a marker is refused by shape.
                return Err("ASPECT:<malformed sub-key>".into());
            }
            if super::table::is_structural_aspect(&sub) {
                return Ok(());
            }
            if sub.ends_with("CheckType") {
                acc.check_type = fields.get(1).map(|s| s.trim().to_ascii_lowercase());
                return Ok(());
            }
            if sub.ends_with("CheckCount") {
                // Row ASPECT:CheckCount: the number of boxes = the named variable's Expr.
                let arg = fields.get(2).or(fields.get(1)).map(|s| s.trim().to_string()).unwrap_or_default();
                if arg.is_empty() {
                    return Err("ASPECT:CheckCount / ASPECT:CheckType (no variable)".into());
                }
                let e = if let Some(n) = integer_literal(&arg) { Expr::Const(n) } else { convert_formula(ctx, &arg)? };
                acc.check_count = Some(e);
                return Ok(());
            }
            let rest: Vec<String> = fields.iter().skip(1).cloned().collect();
            let mut body = rest.join("|");
            if !gates.is_empty() {
                body.push('|');
                body.push_str(&gates.join("|"));
            }
            let family = if sub == "NAME" { ProseFamily::Desc } else { ProseFamily::Aspect(sub.clone()) };
            if let Some(seg) = convert_labelled(ctx, family, &body, "aspect", sub != "NAME")? {
                acc.aspects.entry(sub).or_default().push(seg);
            }
        }
        "SCHOOL" | "SUBSCHOOL" | "DESCRIPTOR" | "DURATION" | "CASTTIME" | "TARGETAREA" | "COMPS" | "SAVEINFO" | "SPELLRES" | "QUALITY" | "UNENCUMBEREDMOVE" | "CR" => {
            let label = match key {
                "SCHOOL" => "School",
                "SUBSCHOOL" => "Subschool",
                "DESCRIPTOR" => "Descriptor",
                "DURATION" => "Duration",
                "CASTTIME" => "Casting time",
                "TARGETAREA" => "Target or area",
                "COMPS" => "Components",
                "SAVEINFO" => "Saving throw",
                "SPELLRES" => "Spell resistance",
                "QUALITY" => "Quality",
                "UNENCUMBEREDMOVE" => "Unencumbered movement",
                _ => "CR",
            };
            let shown = if key == "QUALITY" { v.replace('|', ": ") } else { v.replace('|', ", ") };
            text_stat(ctx, acc, label, &shown, key);
        }
        "CRITRANGE" | "ALTCRITRANGE" => {
            // SD-36 Epic E CONV-01: PCGen's `CRITRANGE:<n>` is a COUNT of the top d20 values
            // that threaten, not the range's low bound -- `CRITRANGE:2` (the CRB Longsword)
            // threatens on 19-20, `CRITRANGE:3` (Rapier) on 18-20. The low bound is `21-n`.
            let n: i32 = v.parse().unwrap_or(1);
            let low = 21 - n;
            let text = if low >= 20 { "20".to_string() } else { format!("{low}-20") };
            push_stat(acc, if key == "CRITRANGE" { "Critical threat" } else { "Alternate critical threat" }, vec![ProsePiece::Text(text)]);
        }
        "CRITMULT" | "ALTCRITMULT" | "UMULT" => {
            let text = if v.starts_with('x') { v.to_string() } else { format!("x{v}") };
            push_stat(acc, "Critical multiplier", vec![ProsePiece::Text(text)]);
        }
        // ---- dice rows ---------------------------------------------------------------------
        "DAMAGE" | "ALTDAMAGE" => {
            // Row DAMAGE / ALTDAMAGE: Dice; `0` / `Special` -> Text.
            match dice_literal(v) {
                Some((dice, modifier)) => acc.lines.push(Line {
                    seq: ctx.current_seq,
                    suffix: if key == "ALTDAMAGE" { Some("alt".into()) } else { None },
                    label: if key == "ALTDAMAGE" { format!("{} (second head)", ctx.record.name) } else { ctx.record.name.clone() },
                    value: SheetValue::Dice { dice, modifier, size_steps: None },
                    also: Vec::new(),
                    target: None,
                    bonus_type: None,
                    applies: Applies::Always,
                    prose: Vec::new(),
                }),
                None => {
                    let words = if v == "0" { "no damage".to_string() } else { v.to_ascii_lowercase() };
                    push_stat(acc, "Damage", vec![ProsePiece::Text(words)]);
                }
            }
        }
        "UDAM" => {
            let parts: Vec<&str> = v.split(',').map(|s| s.trim()).collect();
            if parts.len() == 9 {
                let mut arr: [String; 9] = Default::default();
                for (i, p) in parts.iter().enumerate() {
                    arr[i] = p.to_string();
                }
                acc.lines.push(Line { seq: ctx.current_seq, suffix: None, label: ctx.record.name.clone(), value: SheetValue::DiceBySize(arr), also: Vec::new(), target: None, bonus_type: None, applies: Applies::Always, prose: Vec::new() });
            } else if let Some((dice, modifier)) = dice_literal(parts.first().unwrap_or(&"")) {
                acc.lines.push(Line { seq: ctx.current_seq, suffix: None, label: ctx.record.name.clone(), value: SheetValue::Dice { dice, modifier, size_steps: None }, also: Vec::new(), target: None, bonus_type: None, applies: gates_of(ctx, &[], level_gate)?, prose: Vec::new() });
            } else {
                return Err("UDAM (shape)".into());
            }
        }
        "NATURALATTACKS" => {
            // Row NATURALATTACKS: one Dice line per entry (name, count, die).
            //
            // SD-36 Epic F1 rule-gap investigation (`docs/stc/stc-36-consolidation/
            // artifacts/epic-f/stage4/rule-gap-receipt.md`): the suffix used to be
            // `format!("natural{i}")` where `i` is this ONE token occurrence's own
            // `v.split('|')` position, reset to 0 every time this arm runs. A record whose
            // source row carries the tag more than once (either two `|`-separated groups in
            // one `NATURALATTACKS:` field across two rows, or -- the shape every real
            // collision in the corpus turned out to be -- two or three separate
            // `NATURALATTACKS:` tab fields on the SAME `.lst` line, each a single entry) hits
            // this arm multiple times, each restarting `i` at 0: two single-entry occurrences
            // both mint `#natural0`, and `SheetRulePackage::insert_rule`'s `BTreeMap<RuleId,
            // _>` silently keeps only the last write, dropping the earlier attack's rule from
            // the live package with no diagnostic. `acc.lines.len()` is the running,
            // record-global line count every OTHER multi-emit arm in this match already uses
            // for exactly this reason (`weapon{}` / `bonus{}` / `spell{}_` a few arms below) --
            // unique per record regardless of how many times a token occurs, unlike `i`.
            for entry in v.split('|') {
                let parts: Vec<&str> = entry.split(',').map(|s| s.trim()).collect();
                if parts.len() < 4 {
                    return Err("NATURALATTACKS (shape)".into());
                }
                let name = parts[0].to_string();
                if pi_hit(ctx.tree.system, &name).is_some() {
                    ctx.pi_term_hits.push("natural attack".into());
                    continue;
                }
                let count: u32 = parts[2].trim_start_matches('*').parse().unwrap_or(1);
                // Each entry from here pushes exactly one line, numbered `natural<lines.len()>`.
                if parts[1].split('.').any(|tag| tag.trim().eq_ignore_ascii_case("NaturalSecondary")) {
                    acc.natural_secondary.push(format!("natural{}", acc.lines.len()));
                }
                let (dice, modifier) = match dice_literal(parts[3]) {
                    Some(d) => d,
                    None if parts[3].trim().parse::<i32>().is_ok_and(|n| n > 0) => {
                        // A fixed damage amount (Fine creatures deal 1 point): a final number.
                        let n: i32 = parts[3].trim().parse().unwrap_or(0);
                        let label = if count > 1 { format!("{count} {name}") } else { name.clone() };
                        acc.lines.push(Line { seq: ctx.current_seq, suffix: Some(format!("natural{}", acc.lines.len())), label, value: SheetValue::Number(Expr::Const(n)), also: Vec::new(), target: None, bonus_type: None, applies: Applies::Always, prose: Vec::new() });
                        continue;
                    }
                    None if parts[3].trim() == "0" => {
                        // A touch attack with no damage die: words, like `DAMAGE:0`.
                        let label = if count > 1 { format!("{count} {name}") } else { name.clone() };
                        acc.lines.push(Line { seq: ctx.current_seq, suffix: Some(format!("natural{}", acc.lines.len())), label, value: SheetValue::Text, also: Vec::new(), target: None, bonus_type: None, applies: Applies::Always, prose: vec![ProseSegment { family: ProseFamily::Special, pieces: vec![ProsePiece::Text("touch attack, no damage".into())], applies: None, pick_last: false, suppress_when_all_zero: false }] });
                        continue;
                    }
                    None => return Err("NATURALATTACKS (die shape)".into()),
                };
                let mut prose = Vec::new();
                for extra in parts.iter().skip(4) {
                    if let Some(sp) = extra.strip_prefix("SPROP=") {
                        if pi_hit(ctx.tree.system, sp).is_some() {
                            ctx.pi_term_hits.push("natural attack".into());
                        } else {
                            prose.push(ProseSegment { family: ProseFamily::Special, pieces: vec![ProsePiece::Text(sp.to_string())], applies: None, pick_last: false, suppress_when_all_zero: false });
                        }
                    }
                }
                let label = if count > 1 { format!("{count} {name}") } else { name.clone() };
                acc.lines.push(Line { seq: ctx.current_seq, suffix: Some(format!("natural{}", acc.lines.len())), label, value: SheetValue::Dice { dice, modifier, size_steps: None }, also: Vec::new(), target: None, bonus_type: None, applies: Applies::Always, prose });
            }
        }
        // ---- stat-block numbers --------------------------------------------------------------
        "DR" => {
            let (fields, gates) = split_gates(v);
            let body = fields.first().cloned().unwrap_or_default();
            let (amount, bypass) = body.split_once('/').unwrap_or((body.as_str(), "-"));
            let piece = number_piece(ctx, amount)?;
            let mut seg = ProseSegment { family: ProseFamily::StatBlock("DR".into()), pieces: vec![piece, ProsePiece::Text(format!("/{}", bypass.trim()))], applies: None, pick_last: false, suppress_when_all_zero: false };
            let g = gates_of(ctx, &gates, level_gate)?;
            if g != Applies::Always {
                seg.applies = Some(g);
            }
            acc.stat_block.push(seg);
        }
        "SR" => {
            let (fields, gates) = split_gates(v);
            let body = fields.first().cloned().unwrap_or_default();
            let piece = number_piece(ctx, &body)?;
            let mut seg = ProseSegment { family: ProseFamily::StatBlock("SR".into()), pieces: vec![piece], applies: None, pick_last: false, suppress_when_all_zero: false };
            let g = gates_of(ctx, &gates, level_gate)?;
            if g != Applies::Always {
                seg.applies = Some(g);
            }
            acc.stat_block.push(seg);
        }
        "RANGE" => {
            // Row RANGE: Close/Medium/Long keywords are caster-level formulas; anything else is words.
            let low = v.to_ascii_lowercase();
            let cl = Expr::CasterLevel(ClassRef::Holder);
            let expr = if low.starts_with("close") {
                Some(Expr::sum(vec![Expr::Const(25), Expr::mul(Expr::Const(5), Expr::Floor(Box::new(Expr::div(cl, Expr::Const(2)))))]))
            } else if low.starts_with("medium") {
                Some(Expr::sum(vec![Expr::Const(100), Expr::mul(Expr::Const(10), cl)]))
            } else if low.starts_with("long") {
                Some(Expr::sum(vec![Expr::Const(400), Expr::mul(Expr::Const(40), cl)]))
            } else {
                None
            };
            match expr {
                Some(e) => push_stat(acc, "Range", vec![ProsePiece::Slot(e), ProsePiece::Text(" ft.".into())]),
                None => text_stat(ctx, acc, "Range", v, "range"),
            }
        }
        "MOVE" => {
            let parts: Vec<&str> = v.split(',').map(|s| s.trim()).collect();
            // SD-37 E5.1: a Starfinder race's `MOVE:<mode>,0` prints the speed its row states
            // (`sf_race_speeds`), and a mode only that row states prints after the `MOVE` modes.
            let mut sf_speeds = sf_race_speeds(ctx);
            let sf_race = ctx.tree.system == GameSystem::Starfinder1e && ctx.record.kind == "race";
            let mut unstated = false;
            let mut pieces = Vec::new();
            for pair in parts.chunks(2) {
                if pair.len() < 2 {
                    break;
                }
                // SD-37 E5.4: a Starfinder race whose row states no speed for a `MOVE:<mode>,0`
                // mode (the drone, `scr_races.lst:20`: its speed is its chassis',
                // `scr_abilities.lst:1393-1395` `BONUS:VAR|Walk|<n>`) prints no `<mode> 0 ft.`;
                // its speeds are its movement variables (below).
                if sf_race && pair[1] == "0" && !sf_speeds.keys().any(|m| m.eq_ignore_ascii_case(pair[0])) {
                    unstated = true;
                    continue;
                }
                if !pieces.is_empty() {
                    pieces.push(ProsePiece::Text(", ".into()));
                }
                pieces.push(ProsePiece::Text(format!("{} ", pair[0])));
                let stated = sf_speeds.keys().find(|m| m.eq_ignore_ascii_case(pair[0])).cloned().and_then(|m| sf_speeds.remove(&m));
                let speed = match stated {
                    Some(n) if pair[1] == "0" => ProsePiece::Text(n.to_string()),
                    _ => number_piece(ctx, pair[1])?,
                };
                pieces.push(speed);
                pieces.push(ProsePiece::Text(" ft.".into()));
            }
            for (mode, n) in sf_speeds.into_iter().filter(|(_, n)| *n > 0) {
                if !pieces.is_empty() {
                    pieces.push(ProsePiece::Text(", ".into()));
                }
                pieces.push(ProsePiece::Text(format!("{mode} {n} ft.")));
            }
            // SD-37 E5.4: a race that states no speed at all prints each movement mode of the game
            // mode (`MOVEMENT:` rows, `scr__dynamic.lst:3-7`) as the value of its variable
            // (`DEFINE:Walk|0` ... on the always-held `Default`, `scr_abilities.lst:87`; raised by
            // what the creature holds, `BONUS:VAR|Walk|30`), and a mode whose variable is 0 prints
            // nothing (`suppress_when_all_zero`).
            if unstated && pieces.is_empty() {
                for mode in sf_movement_modes(ctx.tree) {
                    let speed = convert_formula(ctx, &mode)?;
                    acc.stat_block.push(ProseSegment {
                        family: ProseFamily::StatBlock("Speed".to_string()),
                        pieces: vec![ProsePiece::Text(format!("{mode} ")), ProsePiece::Slot(speed), ProsePiece::Text(" ft.".into())],
                        applies: None,
                        pick_last: false,
                        suppress_when_all_zero: true,
                    });
                }
            }
            push_stat(acc, "Speed", pieces);
        }
        "MOVECLONE" => {
            // Row MOVECLONE (C23): `/k` divides, `*k` multiplies, `+k` or bare k adds.
            let parts: Vec<&str> = v.split(',').map(|s| s.trim()).collect();
            if parts.len() < 3 {
                return Err("MOVECLONE (shape)".into());
            }
            let base = Expr::Speed(parts[0].to_string());
            let arg = parts[2];
            let expr = if let Some(k) = arg.strip_prefix('/') {
                Expr::div(base, convert_formula(ctx, k)?)
            } else if let Some(k) = arg.strip_prefix('*') {
                Expr::mul(base, convert_formula(ctx, k)?)
            } else {
                Expr::sum(vec![base, convert_formula(ctx, arg.trim_start_matches('+'))?])
            };
            push_stat(acc, "Speed", vec![ProsePiece::Text(format!("{} ", parts[1])), ProsePiece::Slot(expr), ProsePiece::Text(" ft.".into())]);
        }
        "REACH" => {
            let piece = number_piece(ctx, v)?;
            push_stat(acc, "Reach", vec![piece, ProsePiece::Text(" ft.".into())]);
        }
        "REACHMULT" => text_stat(ctx, acc, "Reach multiplier", v, key),
        "VISION" => {
            let (fields, gates) = split_gates(v);
            let g = gates_of(ctx, &gates, level_gate)?;
            for entry in fields {
                let e = entry.trim();
                if e == ".CLEAR" || e.is_empty() {
                    continue;
                }
                let (name, range) = match e.find('(') {
                    Some(i) => (e[..i].trim().to_string(), Some(e[i + 1..].trim_end_matches(')').trim().to_string())),
                    None => (e.to_string(), None),
                };
                if pi_hit(ctx.tree.system, &name).is_some() {
                    ctx.pi_term_hits.push("vision".into());
                    continue;
                }
                let mut pieces = vec![ProsePiece::Text(name)];
                if let Some(r) = range {
                    let r = r.trim_end_matches('\'').trim();
                    if !r.is_empty() {
                        pieces.push(ProsePiece::Text(" ".into()));
                        pieces.push(number_piece(ctx, r)?);
                        pieces.push(ProsePiece::Text(" ft.".into()));
                    }
                }
                let mut seg = ProseSegment { family: ProseFamily::StatBlock("Senses".into()), pieces, applies: None, pick_last: false, suppress_when_all_zero: false };
                if g != Applies::Always {
                    seg.applies = Some(g.clone());
                }
                acc.stat_block.push(seg);
            }
        }
        "HITDIE" => {
            let n = v.split('|').next().unwrap_or(v).trim();
            push_stat(acc, "Hit die", vec![ProsePiece::Text(format!("d{n}"))]);
        }
        "HD" => {
            if v.contains("TEMPLATE") {
                // Row HD (template band): the band gates a template grant.
                let (band, rest) = v.split_once(':').unwrap_or((v, ""));
                let name = rest.trim_start_matches("TEMPLATE:").trim();
                let id = ctx.resolve_kind("template", name).unwrap_or_else(|| slug(name));
                let when = hit_dice_band(band);
                out.grants_out.push((id, Grant { by: Granter::Rule(ctx.record.id.clone()), when }));
            } else {
                push_stat(acc, "Hit die", vec![ProsePiece::Text(format!("d{}", v.trim()))]);
            }
        }
        "ACCHECK" | "SPELLFAILURE" | "MAXDEX" => {
            let label = match key {
                "ACCHECK" => "Armor check penalty",
                "SPELLFAILURE" => "Arcane spell failure",
                _ => "Max Dex bonus",
            };
            let piece = number_piece(ctx, v)?;
            let mut pieces = vec![piece];
            if key == "SPELLFAILURE" {
                pieces.push(ProsePiece::Text("%".into()));
            }
            push_stat(acc, label, pieces);
        }
        "FOLLOWERS" => {
            let (role, formula) = v.split_once('|').unwrap_or((v, "1"));
            let count = convert_formula(ctx, formula)?;
            acc.grants.push(Effect::FactGrant(Fact::CompanionSlots { role: role.trim().to_string(), count }));
        }
        "TEMPVALUE" => {
            let mut min = Expr::Const(0);
            let mut max = Expr::Const(0);
            for p in v.split('|') {
                if let Some(m) = p.strip_prefix("MIN=") {
                    min = convert_formula(ctx, m)?;
                } else if let Some(m) = p.strip_prefix("MAX=") {
                    max = convert_formula(ctx, m)?;
                }
            }
            ctx.choice_id = Some(ctx.record.id.clone());
            acc.offers = Some(Choice { id: ctx.record.id.clone(), count: Expr::Const(1), from: OptionSet::Number { min, max } });
        }
        // ---- the bonus rows ----------------------------------------------------------------
        "BONUS" | "TEMPBONUS" => {
            let (mut fields, mut gates) = split_gates(v);
            if key == "BONUS" {
                repair_ability_pool_defects(&ctx.index.classes, &mut fields, &mut gates);
                repair_misspelt_variables(&mut fields);
            }
            let situational = if key == "TEMPBONUS" {
                // Row TEMPBONUS (C16): drop the target-scope field; the line is situational.
                if fields.is_empty() {
                    return Err("TEMPBONUS (shape)".into());
                }
                let scope = fields.remove(0);
                if scope.starts_with("EQ") && !fields.is_empty() {
                    // `EQ|<item>|<sub>|...`: the item name field precedes the sub.
                    fields.remove(0);
                }
                true
            } else {
                false
            };
            if fields.len() < 3 {
                return Err(format!("{key} (shape)"));
            }
            let sub_field = fields[0].clone();
            let (sub, sub_arg) = sub_field.split_once('=').map(|(a, b)| (a.trim().to_string(), Some(b.trim().to_string()))).unwrap_or((sub_field.trim().to_string(), None));
            let target = fields[1].clone();
            let formula = fields[2].clone();
            let bonus_type = fields.iter().skip(3).find_map(|f| parse_bonus_type(f));
            let when = gates_of(ctx, &gates, level_gate)?;
            let when = if situational { Applies::all(vec![when, Applies::Situational { text: "when active".into() }]) } else { when };
            match sub.as_str() {
                "VAR" => {
                    // Row BONUS:VAR: a typed contribution to a corpus variable, never a sheet
                    // line -- EXCEPT `AC_Natural_Armor` (SD-36 Epic E CONV-03). PCGen folds
                    // this one named variable into AC through a single shared system rule
                    // (`BONUS:COMBAT|AC|max(AC_Natural_Armor,0)|TYPE=NaturalArmor`) that is
                    // never itself a corpus row and so is never converted -- without a line
                    // here, every record using this idiom (2,162 corpus hits, most Bestiary
                    // monsters, e.g. the Wolf's `BONUS:VAR|AC_Natural_Armor|2|TYPE=Base`)
                    // prints an AC with no natural-armor bonus at all.
                    let expr = convert_formula(ctx, &formula)?;
                    if target.contains("[redacted") {
                        return Err("BONUS:VAR ([redacted PI] value)".into());
                    }
                    for name in target.split(',') {
                        let upper = name.trim().to_ascii_uppercase();
                        if ctx.index.filled_pools.contains_key(&upper)
                            && super::pool_pick::raises_the_pool(&formula)
                            && !acc.pool_picks.iter().any(|p| p.eq_ignore_ascii_case(&upper))
                        {
                            acc.pool_picks.push(name.trim().to_string());
                        }
                        // A flat bonus the Starfinder mapping table routes to a sheet total
                        // (Extra Resolve's `BONUS:VAR|Resolve|2` -> Resolve) is a line on that
                        // total, as `BONUS:HP|ALTHP` is (`sf_bonus_targets`).
                        if ctx.tree.system == GameSystem::Starfinder1e {
                            let table = super::sf_mapping::converter_table().map_err(|e| format!("BONUS:VAR (the Starfinder mapping table does not load: {e})"))?;
                            if super::sf_mapping::var_flat_bonus_row(table, &sf_mapping_carrier(ctx), name, &formula) == Some("resolve") {
                                acc.lines.push(Line { seq: ctx.current_seq, suffix: Some(format!("bonus{}", acc.lines.len())), label: format!("{} (Resolve Points)", ctx.record.name), value: SheetValue::Number(expr.clone()), also: Vec::new(), target: Some(BonusTarget::Resolve), bonus_type: bonus_type.clone(), applies: when.clone(), prose: Vec::new() });
                            }
                        }
                        let id = super::ctx::var_id(name);
                        out.var_labels.entry(id.clone()).or_insert_with(|| name.trim().to_string());
                        let expr = match BASE_TERM_FLOORS.iter().find(|(var, base, _)| name.trim().eq_ignore_ascii_case(var) && formula.trim().eq_ignore_ascii_case(base)) {
                            Some((_, _, floor)) => Expr::max(Expr::Const(*floor), expr.clone()),
                            None => expr.clone(),
                        };
                        out.var_contribs.push((id, name.trim().to_ascii_uppercase(), VarContribution { rule_id: ctx.record.id.clone(), expr: expr.clone(), bonus_type: bonus_type.clone(), when: when.clone() }));
                        if name.trim().eq_ignore_ascii_case("AC_Natural_Armor") {
                            acc.lines.push(Line {
                                seq: ctx.current_seq,
                                suffix: Some(format!("natarmor{}", acc.lines.len())),
                                label: format!("{} (natural armor)", ctx.record.name),
                                value: SheetValue::Number(expr.clone()),
                                also: Vec::new(),
                                target: Some(BonusTarget::Ac),
                                bonus_type: Some(BonusType { name: "NaturalArmor".into(), mode: StackMode::Plain }),
                                applies: when.clone(),
                                prose: Vec::new(),
                            });
                        }
                    }
                }
                // SD-35 AT-35-E4-001 adds EQM / EQMWEAPON / ITEMCOST: an equipment
                // MODIFIER's adjustment to the item it is attached to (weight, hands,
                // crit range, damage size, price). The converter has no equipment-modifier
                // application engine (`EQMOD / ALTEQMOD` and the equipment-modifier COST
                // rows are Metadata for the same reason); the modifier's own sheet line is
                // its name and words.
                "SLOTS" | "FOLLOWERS" | "MONSKILLPTS" | "EQM" | "EQMWEAPON" | "ITEMCOST" => {}
                // A multiplier, not a bonus: a `SpellCell` line would add it to the slots. Each
                // `TYPE=`/`CLASS=` and `LEVEL=` pair is declared on the record as one fact.
                "SPELLCASTMULT" => {
                    let multiplier = integer_literal(&formula).ok_or_else(|| "BONUS:SPELLCASTMULT (value)".to_string())?;
                    if when != Applies::Always {
                        return Err("BONUS:SPELLCASTMULT (gated)".into());
                    }
                    let (mut caster, mut level) = (None, None);
                    for p in target.split(';') {
                        if let Some(t) = p.trim().strip_prefix("TYPE=").or_else(|| p.trim().strip_prefix("CLASS=")) {
                            caster = Some(t.trim().to_string());
                        } else if let Some(l) = p.trim().strip_prefix("LEVEL=") {
                            level = l.trim().parse::<u8>().ok();
                        }
                    }
                    let (Some(caster), Some(level)) = (caster, level) else { return Err("BONUS:SPELLCASTMULT (target shape)".into()) };
                    acc.grants.push(Effect::FactDeclare { name: SPELL_CAST_MULTIPLIER_FACT.to_string(), value: format!("{caster}|{level}|{multiplier}") });
                }
                "WEAPONPROF" => {
                    // Row BONUS:WEAPONPROF=<name>: the property named by the second field.
                    let weapon = weapon_ref(ctx, sub_arg.as_deref().unwrap_or(""));
                    let weapon = match weapon {
                        WeaponRef::Named(n) => match sf_screened_record_name(ctx, "equipment", &n) {
                            Some(n) => WeaponRef::Named(n),
                            None => return Err("BONUS:WEAPONPROF (weapon name withheld: product identity)".into()),
                        },
                        other => other,
                    };
                    let expr = convert_formula(ctx, &formula)?;
                    let prop = target.to_ascii_uppercase();
                    let (bt, words) = match prop.as_str() {
                        "DAMAGE" => (BonusTarget::Damage(weapon.clone()), "damage".to_string()),
                        "TOHIT" => (BonusTarget::WeaponAttack(weapon.clone()), "attack".to_string()),
                        "DAMAGESIZE" => (BonusTarget::DamageSize(weapon.clone()), "damage die steps".to_string()),
                        other => (BonusTarget::Other(format!("weapon {}", other.to_ascii_lowercase())), other.to_ascii_lowercase()),
                    };
                    let wname = match &weapon {
                        WeaponRef::Named(n) => n.clone(),
                        WeaponRef::Group(g) => format!("{g} weapons"),
                        _ => "chosen weapon".into(),
                    };
                    // SD-37 E3.4: the weapon's name prints on the line, so it is screened like
                    // every other printed string; a product-identity name prints as the
                    // record's own (already screened) name instead.
                    let wname = if pi_hit(ctx.tree.system, &wname).is_some() {
                        ctx.pi_term_hits.push("weapon name".into());
                        ctx.record.name.clone()
                    } else {
                        wname
                    };
                    acc.lines.push(Line { seq: ctx.current_seq, suffix: Some(format!("weapon{}", acc.lines.len())), label: format!("{wname} {words}"), value: SheetValue::Number(expr), also: Vec::new(), target: Some(bt), bonus_type: bonus_type.clone(), applies: when, prose: Vec::new() });
                }
                other => {
                    let sf_targets = sf_bonus_targets(ctx, other, &target, &formula, bonus_type.as_ref())?;
                    let expr = convert_formula(ctx, &formula)?;
                    let targets = match sf_targets {
                        Some(t) => t,
                        None => bonus_targets(ctx, other, &target)?,
                    };
                    for (bt, words) in targets {
                        acc.lines.push(Line { seq: ctx.current_seq, suffix: Some(format!("bonus{}", acc.lines.len())), label: format!("{} ({words})", ctx.record.name), value: SheetValue::Number(expr.clone()), also: Vec::new(), target: Some(bt), bonus_type: bonus_type.clone(), applies: when.clone(), prose: Vec::new() });
                    }
                }
            }
        }
        // ---- spell-like abilities -------------------------------------------------------------
        "SPELLS" => {
            // Row SPELLS: one line per spell entry with uses / caster level / DC.
            let (fields, gates) = split_gates(v);
            let when = gates_of(ctx, &gates, level_gate)?;
            let mut times: Option<String> = None;
            let mut unit: String = "day".into();
            let mut cl: Option<String> = None;
            let mut entries: Vec<String> = Vec::new();
            for (i, f) in fields.iter().enumerate() {
                if i == 0 {
                    continue; // spellbook name
                }
                if let Some(t) = f.strip_prefix("TIMES=") {
                    times = Some(t.trim().to_string());
                } else if let Some(u) = f.strip_prefix("TIMEUNIT=") {
                    unit = u.trim().to_ascii_lowercase();
                } else if let Some(c) = f.strip_prefix("CASTERLEVEL=") {
                    cl = Some(c.trim().to_string());
                } else if let Some(c) = f.strip_prefix("DC=") {
                    // Rare alternate DC field: applies to every entry.
                    entries.push(format!(",{c}"));
                } else {
                    entries.push(f.trim().to_string());
                }
            }
            let cl_expr = match cl.as_deref() {
                Some(c) => Some(convert_formula(ctx, c)?),
                None => None,
            };
            let at_will = times.as_deref().is_some_and(|t| t.eq_ignore_ascii_case("ATWILL")) || unit == "constant";
            let uses_expr = if at_will {
                None
            } else {
                match times.as_deref() {
                    Some(t) => Some(convert_formula(ctx, t)?),
                    None => Some(Expr::Const(1)),
                }
            };
            for (i, entry) in entries.iter().enumerate() {
                if entry.starts_with(',') || entry.is_empty() {
                    continue;
                }
                let (spell, dc) = match entry.split_once(',') {
                    Some((s, d)) => (s.trim().to_string(), Some(d.trim().to_string())),
                    None => (entry.trim().to_string(), None),
                };
                if pi_hit(ctx.tree.system, &spell).is_some() {
                    ctx.pi_term_hits.push("spell-like ability".into());
                    continue;
                }
                let mut also = Vec::new();
                if let Some(u) = &uses_expr {
                    also.push((ValueRole::Uses { period: unit.clone() }, SheetValue::Number(u.clone())));
                }
                if let Some(c) = &cl_expr {
                    also.push((ValueRole::CasterLevel, SheetValue::Number(c.clone())));
                }
                if let Some(d) = dc {
                    also.push((ValueRole::SaveDc, SheetValue::Number(convert_formula(ctx, &d)?)));
                }
                let mut prose = Vec::new();
                let value = match &uses_expr {
                    Some(u) => SheetValue::Number(u.clone()),
                    None => {
                        prose.push(ProseSegment { family: ProseFamily::Special, pieces: vec![ProsePiece::Text(if unit == "constant" { "Constant".into() } else { "At will".into() })], applies: None, pick_last: false, suppress_when_all_zero: false });
                        SheetValue::Text
                    }
                };
                acc.lines.push(Line { seq: ctx.current_seq, suffix: Some(format!("spell{}_{}", acc.lines.len(), slug(&spell))), label: spell.clone(), value, also, target: None, bonus_type: None, applies: when.clone(), prose });
                let _ = i;
            }
        }
        // ---- ownership / choice rows ------------------------------------------------------------
        // `GLOBALVAR:ABILITY` is the ingest's own key for an ABILITY token contributed to this
        // record by a global-variable contributor row; the value is an ABILITY token body
        // verbatim, so it routes to the ABILITY row (head alias, SD-35 AT-35-E4-001).
        "ABILITY" | "GLOBALVAR:ABILITY" => {
            // Row ABILITY: a grant edge from this record to each target.
            let (fields, gates) = split_gates(v);
            if fields.len() < 3 {
                return Err("ABILITY (shape)".into());
            }
            let category = fields[0].trim().to_string();
            let nature = fields[1].trim().to_ascii_uppercase();
            let when = gates_of(ctx, &gates, level_gate)?;
            for target in fields.iter().skip(2) {
                let t = target.trim();
                if t.is_empty() || t == ".CLEAR" {
                    continue;
                }
                if t.contains("%LIST") || t.contains("%CHOICE") {
                    continue; // the holder's choice grants the picked option (Choice lane)
                }
                let by = if nature == "NORMAL" { Granter::Choice(ctx.record.id.clone()) } else { Granter::Rule(ctx.record.id.clone()) };
                let by = match level_gate {
                    Some(l) if ctx.record.kind == "class" => Granter::Class { id: ctx.owning_class.clone().unwrap_or_else(|| super::ctx::own_class_id(ctx.record)), at_level: l },
                    _ => by,
                };
                if t.starts_with("TYPE=") || t.starts_with("TYPE.") {
                    // "Every ability of this category carrying these tags" (F1c-1, defect D1):
                    // one edge per resolved record, the same edge a by-name grant makes.
                    for id in ability_type_selector_targets(ctx, &category, t) {
                        out.grants_out.push((id, Grant { by: by.clone(), when: when.clone() }));
                    }
                    continue;
                }
                if let Some(row) = ctx.tree.correction_row(&category, t) {
                    acc.correction_grants.push((row, Grant { by, when: when.clone() }));
                    continue;
                }
                // One object filed as several `.MOD`-row records (`CorpusIndex::mod_fragments`):
                // the grant holds each.
                if let Some(ids) = ctx.index.mod_fragments.get(&(category.to_ascii_uppercase(), t.to_ascii_uppercase()))
                    && ctx.resolve_rule_checked(&category, t) == super::ctx::RuleLookup::Missing
                {
                    for id in ids {
                        out.grants_out.push((id.clone(), Grant { by: by.clone(), when: when.clone() }));
                    }
                    continue;
                }
                // SD-37 E4.2: a Starfinder `CATEGORY:Internal` selection row no unit stands for is
                // a hop -- its own automatic `ABILITY:` grants are this record's
                // ([`internal_hop_grants`]).
                if ctx.tree.system == GameSystem::Starfinder1e
                    && category.eq_ignore_ascii_case("Internal")
                    && ctx.resolve_rule_checked(&category, t) == super::ctx::RuleLookup::Missing
                    && let Some(inner) = internal_hop_grants(ctx.tree, t)
                {
                    for value in inner {
                        let (inner_fields, inner_gates) = split_gates(&value);
                        let inner_category = inner_fields[0].trim().to_string();
                        let inner_when = Applies::all(vec![when.clone(), gates_of(ctx, &inner_gates, None)?]);
                        for inner_target in inner_fields.iter().skip(2).map(|x| x.trim()).filter(|x| !x.is_empty() && *x != ".CLEAR") {
                            if inner_target.starts_with("TYPE=") || inner_target.starts_with("TYPE.") {
                                for id in ability_type_selector_targets(ctx, &inner_category, inner_target) {
                                    out.grants_out.push((id, Grant { by: by.clone(), when: inner_when.clone() }));
                                }
                                continue;
                            }
                            if let Holdable::Rule(id) = resolve_holdable_rule(ctx, &inner_category, inner_target) {
                                out.grants_out.push((id, Grant { by: by.clone(), when: inner_when.clone() }));
                            }
                        }
                    }
                    // SD-37 E6.2: the hop's ability pools are this record's too
                    // ([`internal_hop_ability_pools`]), under the hop's gate.
                    match internal_hop_ability_pools(ctx.tree, t) {
                        Ok(pools) => {
                            for (pool, n, pool_gates) in pools {
                                let pool_when = Applies::all(vec![when.clone(), gates_of(ctx, &pool_gates, None)?]);
                                acc.sf_hop_pool_lines.push(Line {
                                    seq: ctx.current_seq,
                                    suffix: Some(format!("pool_{}", slug(&pool))),
                                    label: format!("{} ({} picks)", ctx.record.name, pool.to_ascii_lowercase()),
                                    value: SheetValue::Number(Expr::Const(n)),
                                    also: Vec::new(),
                                    target: Some(BonusTarget::Pool(slug(&pool))),
                                    bonus_type: None,
                                    applies: pool_when,
                                    prose: Vec::new(),
                                });
                            }
                        }
                        Err(why) => ctx.defect("sf-hop-ability-pool-count", why),
                    }
                    continue;
                }
                // SD-37 E4.4: a Starfinder `CATEGORY:Internal` row no unit stands for that names
                // spells known is a spell hop -- each spell is one spell known on this record,
                // under the grant's gate ([`internal_spell_known_grants`]).
                if ctx.tree.system == GameSystem::Starfinder1e
                    && category.eq_ignore_ascii_case("Internal")
                    && ctx.resolve_rule_checked(&category, t) == super::ctx::RuleLookup::Missing
                    && let Some(spells) = internal_spell_known_grants(ctx.tree, t)
                {
                    for (class, level, spell) in spells {
                        let class_id = ctx.class_id(&class);
                        let shown = if pi_hit(ctx.tree.system, &spell).is_some() {
                            ctx.pi_term_hits.push("spell known".into());
                            "a spell".to_string()
                        } else {
                            spell.clone()
                        };
                        acc.sf_spell_hop_lines.push(Line {
                            seq: ctx.current_seq,
                            suffix: Some(format!("spell_known_{}_{level}_{}", slug(t), slug(&spell))),
                            label: format!("{t}: {shown} (level {level} {class} spell known)"),
                            value: SheetValue::Number(Expr::Const(1)),
                            also: Vec::new(),
                            target: Some(BonusTarget::SpellsKnown { class: class_id, level }),
                            bonus_type: None,
                            applies: when.clone(),
                            prose: Vec::new(),
                        });
                    }
                    continue;
                }
                // SD-36 F3c5: a natural-attack helper no unit stands for (`natural_attack.rs`)
                // converts as its attack fact on this rule.
                if ctx.resolve_rule_checked(&category, t) == super::ctx::RuleLookup::Missing
                    && let Some(helper) = ctx.index.natural_attack_helpers.get(&(category.to_ascii_uppercase(), t.to_ascii_uppercase()))
                {
                    for attack in &helper.attacks {
                        let fact = Fact::NaturalAttack(attack.clone());
                        match &when {
                            Applies::Always => acc.grants.push(Effect::FactGrant(fact)),
                            w => acc.grants.push(Effect::GatedFactGrant { fact, when: w.clone() }),
                        }
                    }
                    continue;
                }
                if let (Holdable::Rule(id), option) = resolve_holdable_rule_with_option(ctx, &category, t) {
                    // A grant that names a target (`Improved Critical(Longbow)`): the edge holds
                    // the feat, and this record declares which target it holds it for.
                    if let Some((_, option)) = option {
                        acc.grants.push(Effect::FactDeclare { name: GRANTED_RULE_OPTION_FACT.to_string(), value: format!("{id}|{option}") });
                    }
                    if ctx.tree.system == GameSystem::Starfinder1e && nature == "AUTOMATIC" && matches!(by, Granter::Rule(_)) {
                        out.automatic_grants.push((id.clone(), Grant { by: by.clone(), when: when.clone() }));
                    }
                    out.grants_out.push((id, Grant { by, when: when.clone() }));
                }
            }
        }
        "AUTO" => {
            let (fields, gates) = split_gates(v);
            let when = gates_of(ctx, &gates, level_gate)?;
            let head = fields.first().map(|s| s.trim().to_ascii_uppercase()).unwrap_or_default();
            let items: Vec<String> = fields.iter().skip(1).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            let choice = ctx.choice_id.clone().unwrap_or_else(|| ctx.record.id.clone());
            let facts: Vec<Fact> = match head.as_str() {
                "LANG" => items
                    .into_iter()
                    .filter_map(|l| if l.contains("%LIST") { Some(Fact::Chosen(choice.clone())) } else { sf_screened_record_name(ctx, "language", &l).map(|l| Fact::Language(tag_word(&l))) })
                    .collect(),
                "WEAPONPROF" => {
                    let membership = weapon_membership::index(ctx.tree);
                    let mut out = Vec::with_capacity(items.len());
                    for w in items {
                        if w.contains("%LIST") {
                            out.push(Fact::Proficiency(ProfRef::Chosen(choice.clone())));
                        } else if w.starts_with("TYPE=") || w.starts_with("TYPE.") {
                            if let Some(p) = weapon_type_selector(ctx, membership, &w) {
                                out.push(Fact::Proficiency(p));
                            }
                        } else if w.eq_ignore_ascii_case("DEITYWEAPONS") {
                            out.push(Fact::Proficiency(ProfRef::DeityFavoredWeapon));
                        } else if let Some(w) = sf_screened_record_name(ctx, "proficiency", &w) {
                            out.push(Fact::Proficiency(ProfRef::Weapon(tag_word(&w))));
                        }
                    }
                    out
                }
                "ARMORPROF" => items.into_iter().map(|a| if a.contains("%LIST") { Fact::Chosen(choice.clone()) } else { Fact::Proficiency(ProfRef::ArmorGroup(tag_word(&a))) }).collect(),
                "SHIELDPROF" => items.into_iter().map(|a| if a.contains("%LIST") { Fact::Chosen(choice.clone()) } else { Fact::Proficiency(ProfRef::ShieldGroup(tag_word(&a))) }).collect(),
                "EQUIP" => items.into_iter().map(|e| Fact::Equipment(tag_word(&e))).collect(),
                _ => return Err(format!("AUTO ({head})")),
            };
            // Review finding 1 (`epic-f-class-completion.md` §0.1a/§3.1 item 4): `when` is the
            // PRE-gate on the individual fact (which named weapon/armor/shield/language), not
            // on the whole rule -- `Grant.when` already carries the rule-level gate elsewhere
            // and must not be conflated with this one. An ungated row (`when == Applies::Always`,
            // the common case) keeps emitting the plain, existing `FactGrant` shape so today's
            // converted JSON deserializes unchanged; a gated row emits the new
            // `Effect::GatedFactGrant` instead of silently discarding its own condition.
            for f in facts {
                if when == Applies::Always {
                    acc.grants.push(Effect::FactGrant(f));
                } else {
                    acc.grants.push(Effect::GatedFactGrant { fact: f, when: when.clone() });
                }
            }
        }
        // `MONCCSKILL` is `MONCSKILL`'s cross-class twin (SD-35 AT-35-E4-001).
        "CSKILL" | "CCSKILL" | "MONCSKILL" | "MONCCSKILL" => {
            let (fields, _gates) = split_gates(v);
            let choice = ctx.choice_id.clone().unwrap_or_else(|| ctx.record.id.clone());
            for s in fields {
                let s = s.trim();
                if s == ".CLEAR" || s.is_empty() {
                    continue;
                }
                let fact = if s.contains("%LIST") || s.eq_ignore_ascii_case("LIST") {
                    Fact::ClassSkillChosen(choice.clone())
                } else if let Some(g) = s.strip_prefix("TYPE=").or_else(|| s.strip_prefix("TYPE.")) {
                    Fact::ClassSkillGroup(g.to_string())
                } else if s.eq_ignore_ascii_case("ALL") {
                    Fact::ClassSkillGroup("All".into())
                } else if key.ends_with("CCSKILL") {
                    Fact::CrossClassSkill(ctx.skill_id(s))
                } else {
                    Fact::ClassSkill(ctx.skill_id(s))
                };
                acc.grants.push(Effect::FactGrant(fact));
            }
        }
        "CLASSES" => {
            // Row CLASSES (C22): spell-level grant on spell-shaped records; class-skill on skills.
            let (fields, _gates) = split_gates(v);
            if ctx.record.kind == "skill" {
                for c in fields.iter().flat_map(|f| f.split(',')) {
                    let c = c.trim();
                    if c.is_empty() || c.eq_ignore_ascii_case("ALL") || c.starts_with('!') {
                        continue;
                    }
                    acc.granted_by.push(Grant { by: Granter::Class { id: ctx.class_id(c), at_level: 1 }, when: Applies::Always });
                }
                return Ok(());
            }
            for group in fields {
                let g = group.trim();
                if g.is_empty() || g == ".CLEAR" {
                    continue;
                }
                let (body, bracket) = match g.find('[') {
                    Some(i) => (&g[..i], Some(g[i + 1..].trim_end_matches(']').to_string())),
                    None => (g, None),
                };
                let when = match bracket {
                    Some(b) => convert_pre_token(ctx, &b)?,
                    None => Applies::Always,
                };
                let (classes, level) = body.split_once('=').unwrap_or((body, "1"));
                let level: u8 = level.trim().parse().unwrap_or(0);
                for c in classes.split(',') {
                    let c = c.trim();
                    if c.is_empty() {
                        continue;
                    }
                    acc.granted_by.push(Grant { by: Granter::ClassSpellList { id: ctx.class_id(c), spell_level: level }, when: when.clone() });
                }
            }
        }
        "DOMAIN" => {
            // Row `class LEVEL grants` (B5): a numbered DOMAIN line -- the class offers the
            // domain. SD-35 AT-35-E4-001, row DOMAIN: the same head on the class's BASE row
            // (not a level line) grants the domain at level 1 -- the class chassis is the
            // granter either way, so the base row is `level_gate` 1 rather than a refusal.
            let (fields, gates) = split_gates(v);
            let when = gates_of(ctx, &gates, level_gate)?;
            let cls = ctx.owning_class.clone().unwrap_or_else(|| super::ctx::own_class_id(ctx.record));
            for d in fields.iter().flat_map(|f| f.split(',')) {
                let d = d.trim();
                if d.is_empty() {
                    continue;
                }
                let id = ctx.resolve_kind("domain", d).unwrap_or_else(|| slug(d));
                out.grants_out.push((id, Grant { by: Granter::Class { id: cls.clone(), at_level: level_gate.unwrap_or(1) }, when: when.clone() }));
            }
        }
        "DOMAINS" => {
            let (fields, gates) = split_gates(v);
            let when = gates_of(ctx, &gates, level_gate)?;
            for d in fields.iter().flat_map(|f| f.split(',')) {
                let d = d.trim();
                if d.is_empty() {
                    continue;
                }
                let id = ctx.resolve_kind("domain", d).unwrap_or_else(|| slug(d));
                out.grants_out.push((id, Grant { by: Granter::Deity(ctx.record.id.clone()), when: when.clone() }));
            }
        }
        "TEMPLATE" => {
            let (fields, gates) = split_gates(v);
            let when = gates_of(ctx, &gates, level_gate)?;
            let mut names: Vec<String> = fields.iter().map(|s| s.trim().to_string()).collect();
            if names.first().is_some_and(|n| n.starts_with("CHOOSE:")) {
                let first = names.remove(0);
                names.insert(0, first.trim_start_matches("CHOOSE:").to_string());
                let ids: Vec<RuleId> = names.iter().map(|n| ctx.resolve_kind("template", n).unwrap_or_else(|| slug(n))).collect();
                ctx.choice_id = Some(ctx.record.id.clone());
                acc.offers = Some(Choice { id: ctx.record.id.clone(), count: Expr::Const(1), from: OptionSet::Templates(ids) });
                return Ok(());
            }
            for n in names {
                if n.contains("%LIST") || n.is_empty() {
                    continue;
                }
                if let Some(base) = n.strip_suffix(".REMOVE") {
                    let id = ctx.resolve_kind("template", base).unwrap_or_else(|| slug(base));
                    acc.grants.push(Effect::Revokes(id));
                    continue;
                }
                let id = ctx.resolve_kind("template", &n).unwrap_or_else(|| slug(&n));
                let by = match level_gate {
                    Some(l) if ctx.record.kind == "class" => Granter::Class { id: ctx.owning_class.clone().unwrap_or_else(|| super::ctx::own_class_id(ctx.record)), at_level: l },
                    _ => Granter::Rule(ctx.record.id.clone()),
                };
                out.grants_out.push((id, Grant { by, when: when.clone() }));
            }
        }
        "SERVESAS" => {
            // Row SERVESAS (C22): counts as a rule, a class, or a race.
            let (fields, _gates) = split_gates(v);
            let head = fields.first().cloned().unwrap_or_default();
            if let Some(cat) = head.strip_prefix("ABILITY=") {
                for n in fields.iter().skip(1) {
                    if let Holdable::Rule(id) = resolve_holdable_rule(ctx, cat, n) {
                        acc.grants.push(Effect::CountsAs(CountsAs::Rule(id)));
                    }
                }
            } else if head == "CLASS" {
                for n in fields.iter().skip(1) {
                    acc.grants.push(Effect::CountsAs(CountsAs::Class(ctx.class_id(n))));
                }
            } else if head == "RACE" {
                for n in fields.iter().skip(1) {
                    let id = ctx.resolve_kind("race", n).unwrap_or_else(|| slug(n));
                    acc.grants.push(Effect::CountsAs(CountsAs::Race(id)));
                }
            }
        }
        "QUALIFY" => {
            let (fields, _gates) = split_gates(v);
            let head = fields.first().cloned().unwrap_or_default();
            if let Some(cat) = head.strip_prefix("ABILITY=") {
                for n in fields.iter().skip(1) {
                    if let Holdable::Rule(id) = resolve_holdable_rule(ctx, cat, n) {
                        acc.grants.push(Effect::Waives(id));
                    }
                }
            }
        }
        "REMOVE" => {
            let (fields, _gates) = split_gates(v);
            let head = fields.first().cloned().unwrap_or_default();
            let cat = if head.eq_ignore_ascii_case("FEAT") { "FEAT".to_string() } else { head.strip_prefix("ABILITY=").unwrap_or(&head).to_string() };
            for n in fields.iter().skip(1) {
                if n.trim().parse::<u8>().is_ok() {
                    continue;
                }
                if let Holdable::Rule(id) = resolve_holdable_rule(ctx, &cat, n) {
                    acc.grants.push(Effect::Revokes(id));
                }
            }
        }
        "ADD" => {
            // PCGen `ADD:<kind>|[<count>|]<choices>` (`ADD:ABILITY|[<count>|]<category>|<nature>|<choices>`): a field
            // before the positional ones is the count. One named choice taken once is PCGen's automatic pick: a grant
            // of that one thing, never an offer (E3.27).
            let (fields, gates) = split_gates(v);
            let head = fields.first().map(|s| s.trim().to_ascii_uppercase()).unwrap_or_default();
            let positional = if head == "ABILITY" { 3 } else { 1 };
            let counted = fields.len() > positional + 1;
            let count = match fields.get(1).filter(|_| counted) {
                Some(c) => match integer_literal(c) {
                    Some(n) => Expr::Const(n),
                    None => convert_formula(ctx, c)?,
                },
                None => Expr::Const(1),
            };
            let body = &fields[(if counted { 2 } else { 1 }).min(fields.len())..];
            let (category, choices_at) = match head.as_str() {
                "ABILITY" => (body.first().map(|s| s.trim().to_string()).unwrap_or_default(), 2),
                _ => ("FEAT".to_string(), 0),
            };
            let choices: Vec<String> = body.iter().skip(choices_at).flat_map(|f| f.split(',')).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            let one = match choices.as_slice() {
                [name] if matches!(count, Expr::Const(1))
                    && !name.contains('%')
                    && !name.to_ascii_uppercase().starts_with("TYPE")
                    && !["ALL", "ANY"].contains(&name.to_ascii_uppercase().as_str()) =>
                {
                    Some(name.clone())
                }
                _ => None,
            };
            // A list naming its classes is a choice of one; `ANY` / `TYPE=` (a prestige class's "+1 level of an existing
            // spellcasting class", a class-level choice) prints as before.
            let named_classes = head == "SPELLCASTER" && choices.len() > 1 && choices.iter().all(|c| !c.to_ascii_uppercase().starts_with("TYPE") && !["ALL", "ANY"].contains(&c.to_ascii_uppercase().as_str()));
            match (head.as_str(), one) {
                ("SPELLCASTER", one_class) if !named_classes => {
                    let who = fields.get(1).cloned().unwrap_or_default();
                    if pi_hit(ctx.tree.system, &who).is_none() {
                        acc.special.push(ProseSegment { family: ProseFamily::Special, pieces: vec![ProsePiece::Text(format!("Casts spells as a {who}."))], applies: None, pick_last: false, suppress_when_all_zero: false });
                    }
                    // A creature's one named spellcasting class is one level of it (PCGen's
                    // `SpellCasterToken.applyChoice`: `PCLEVEL|<class>|1`): a couatl's 8 from its
                    // `BONUS:PCLEVEL` and this 1 make the printed 9th-level caster.
                    if ctx.tree.system == GameSystem::Pathfinder1e && matches!(ctx.record.kind.as_str(), "race" | "monster")
                        && let Some(class) = one_class.as_deref()
                    {
                        let applies = gates_of(ctx, &gates, level_gate)?;
                        acc.spellcaster_lines.push(Line {
                            seq: ctx.current_seq,
                            suffix: None, // numbered when appended after the record's own lines
                            label: format!("{} (a level of spellcasting as a {})", ctx.record.name, class.to_ascii_lowercase()),
                            value: SheetValue::Number(Expr::Const(1)),
                            also: Vec::new(),
                            target: Some(BonusTarget::SpellcastingLevels(ctx.class_id(class))),
                            bonus_type: None,
                            applies,
                            prose: Vec::new(),
                        });
                    }
                }
                ("SPELLCASTER", _) => {
                    ctx.choice_id = Some(ctx.record.id.clone());
                    acc.offers = Some(Choice { id: ctx.record.id.clone(), count, from: OptionSet::Classes(choices.iter().map(|c| ctx.class_id(c)).collect()) });
                }
                ("LANGUAGE", Some(name)) => {
                    if let Some(name) = sf_screened_record_name(ctx, "language", &name) {
                        acc.grants.push(Effect::FactGrant(Fact::Language(tag_word(&name))));
                    }
                }
                ("EQUIP", Some(name)) => {
                    if pi_hit(ctx.tree.system, &name).is_none() {
                        acc.grants.push(Effect::FactGrant(Fact::Equipment(tag_word(&name))));
                    }
                }
                // The one ability is granted as an automatic `ABILITY:` row of the record would grant it.
                ("ABILITY" | "FEAT" | "VFEAT", Some(name)) => {
                    let row = std::iter::once(format!("{category}|AUTOMATIC|{name}")).chain(gates.iter().cloned()).collect::<Vec<_>>().join("|");
                    return convert_token(ctx, acc, out, "ABILITY", &row, level_gate, row_kind);
                }
                ("LANGUAGE" | "FEAT" | "VFEAT" | "ABILITY", None) => {
                    let from = match head.as_str() {
                        "LANGUAGE" => OptionSet::Languages(choices.iter().filter(|s| !s.contains('%')).map(|s| tag_word(s)).collect()),
                        "ABILITY" => OptionSet::Rules { pool: slug(&category), tags: choices.iter().filter_map(|f| f.strip_prefix("TYPE=").map(|t| t.to_string())).collect(), requires: Applies::Always },
                        _ => OptionSet::Rules { pool: "feat".into(), tags: choices.iter().filter_map(|f| f.strip_prefix("TYPE=").map(|t| t.to_string())).collect(), requires: Applies::Always },
                    };
                    ctx.choice_id = Some(ctx.record.id.clone());
                    acc.offers = Some(Choice { id: ctx.record.id.clone(), count, from });
                }
                ("EQUIP", None) => {}
                (other, _) => return Err(format!("ADD ({other})")),
            }
        }
        "CHOOSE" => {
            // Row CHOOSE: the record offers a choice; the option set by selector.
            let (fields, gates) = split_gates(v);
            let selector = fields.first().map(|s| s.trim().to_string()).unwrap_or_default();
            let sel_head = selector.split('=').next().unwrap_or("").to_ascii_uppercase();
            let args: Vec<String> = fields.iter().skip(1).map(|s| s.trim().to_string()).collect();
            let requires = gates_of(ctx, &gates, None)?;
            let from = match sel_head.as_str() {
                "NOCHOICE" => return Ok(()),
                "NUMCHOICES" => {
                    let n = selector.split('=').nth(1).unwrap_or("1");
                    let count = if let Some(c) = integer_literal(n) { Expr::Const(c) } else { convert_formula(ctx, n)? };
                    acc.select_count = Some(count);
                    // The real selector follows in the args; fall through by re-dispatch.
                    let inner = args.join("|");
                    if inner.is_empty() {
                        return Ok(());
                    }
                    return convert_token(ctx, acc, out, "CHOOSE", &inner, level_gate, row_kind);
                }
                "ABILITYSELECTION" | "ABILITY" => {
                    let pool = slug(args.first().map(|s| s.as_str()).unwrap_or(""));
                    // `PC,TYPE=x` / `PC[TYPE=x]`: the `PC` term is held-only, the rest of the alternative its tags.
                    let criteria = super::pool_option::parse_criteria(args.get(1..).unwrap_or(&[]));
                    let held_only = criteria.held_only();
                    let unwrap_pc = |a: &str| a.strip_prefix("PC[").and_then(|r| r.strip_suffix(']')).map(str::to_string).unwrap_or_else(|| a.to_string());
                    let parts: Vec<String> = args
                        .iter()
                        .skip(1)
                        .flat_map(|a| if held_only { unwrap_pc(a.trim()).split(',').map(|p| p.trim().to_string()).filter(|p| !p.eq_ignore_ascii_case("PC")).collect() } else { vec![a.clone()] })
                        .collect();
                    let mut tags: Vec<String> = parts.iter().filter_map(|a| a.strip_prefix("TYPE=").or_else(|| a.strip_prefix("TYPE.")).map(|t| t.to_string())).collect();
                    if held_only {
                        // shortcut: an offer's tags are an OR, so `TYPE=A.B` (all of A and B) offers every held A; exact when the offer can AND tags.
                        tags = tags.iter().map(|t| t.split('.').next().unwrap_or(t).to_string()).collect();
                        tags.dedup();
                    }
                    let offered = Applies::Holds { what: Holdable::Offered, count: 1 };
                    let pick_time = if held_only {
                        Some(offered)
                    } else if criteria.not_held_only() {
                        Some(Applies::Not(Box::new(offered)))
                    } else {
                        None
                    };
                    let requires = match (pick_time, requires) {
                        (None, r) => r,
                        (Some(p), Applies::Always) => p,
                        (Some(p), r) => Applies::All(vec![r, p]),
                    };
                    OptionSet::Rules { pool, tags, requires }
                }
                "SKILL" | "SKILLBONUS" => OptionSet::Skills(args.iter().filter(|a| !a.starts_with("TYPE") && !a.contains('%')).map(|a| ctx.skill_id(a)).collect()),
                "WEAPONPROFICIENCY" => {
                    let membership = weapon_membership::index(ctx.tree);
                    match weapon_choice_options(membership, &args) {
                        Some(names) => OptionSet::Weapons(names),
                        None => OptionSet::Weapons(args.iter().filter(|a| !a.contains('%')).map(|a| tag_word(a)).collect()),
                    }
                }
                "SHIELDPROFICIENCY" | "ARMORPROFICIENCY" => OptionSet::Weapons(args.iter().filter(|a| !a.contains('%')).map(|a| tag_word(a)).collect()),
                "LANG" => OptionSet::Languages(args.iter().filter(|a| !a.contains('%')).map(|a| tag_word(a)).collect()),
                "SCHOOLS" => OptionSet::Schools,
                "CLASS" => OptionSet::Classes(args.iter().map(|a| ctx.class_id(a)).collect()),
                "TEMPLATE" => OptionSet::Templates(args.iter().map(|n| ctx.resolve_kind("template", n).unwrap_or_else(|| slug(n))).collect()),
                "EQUIPMENT" | "EQBUILDER.SPELL" => OptionSet::Equipment,
                "PCSTAT" | "STATBONUS" => OptionSet::FreeText,
                "SPELLS" => {
                    let mut class = String::new();
                    let mut lo = 0u8;
                    let mut hi = 9u8;
                    for a in &args {
                        if let Some(rest) = a.strip_prefix("CLASSLIST=") {
                            let (c, opts) = rest.split_once('[').unwrap_or((rest, ""));
                            class = c.trim().to_string();
                            for o in opts.trim_end_matches(']').split(';') {
                                if let Some(x) = o.strip_prefix("LEVELMIN=") {
                                    lo = x.parse().unwrap_or(0);
                                } else if let Some(x) = o.strip_prefix("LEVELMAX=") {
                                    hi = x.parse().unwrap_or(9);
                                }
                            }
                        }
                    }
                    OptionSet::Spells { class: ctx.class_id(&class), levels: (lo, hi) }
                }
                "STRING" | "USERINPUT" => OptionSet::FreeText,
                "NUMBER" => {
                    let mut min = Expr::Const(0);
                    let mut max = Expr::Const(0);
                    for a in &args {
                        if let Some(m) = a.strip_prefix("MIN=") {
                            min = convert_formula(ctx, m)?;
                        } else if let Some(m) = a.strip_prefix("MAX=") {
                            max = convert_formula(ctx, m)?;
                        }
                    }
                    OptionSet::Number { min, max }
                }
                "DEITY" => OptionSet::Deities,
                "DOMAIN" => OptionSet::Domains,
                "RACE" => OptionSet::Races(args.iter().map(|n| ctx.resolve_kind("race", n).unwrap_or_else(|| slug(n))).collect()),
                other => return Err(format!("CHOOSE ({other})")),
            };
            ctx.choice_id = Some(ctx.record.id.clone());
            let count = acc.select_count.clone().unwrap_or(Expr::Const(1));
            acc.offers = Some(Choice { id: ctx.record.id.clone(), count, from });
        }
        "SELECT" => {
            let count = if let Some(c) = integer_literal(v) { Expr::Const(c) } else { convert_formula(ctx, v)? };
            acc.select_count = Some(count);
        }
        "LANGBONUS" => {
            let langs: Vec<String> = v.split(',').map(tag_word).filter(|s| !s.is_empty() && s != ".CLEAR" && !s.contains('%')).collect();
            if acc.offers.is_none() {
                acc.offers = Some(Choice { id: ctx.record.id.clone(), count: Expr::max(Expr::Const(0), Expr::AbilityMod(Ability::Int)), from: OptionSet::Languages(langs) });
            }
        }
        "COMPANIONLIST" => {
            let (fields, gates) = split_gates(v);
            let _when = gates_of(ctx, &gates, level_gate)?;
            let role = fields.first().cloned().unwrap_or_default();
            // Each entry names a race record (a companion race is a `companion` record) or a race type
            // (`RACETYPE=Companion`, `RACESUBTYPE=PlantCompanion`): the offer names full rule ids, never a bare name.
            // `ANY` adds no id: an empty race list offers every race.
            let mut races: Vec<RuleId> = Vec::new();
            for n in fields.iter().skip(1).flat_map(|f| f.split(',')).map(str::trim).filter(|s| !s.is_empty() && *s != "ANY" && !s.starts_with("FOLLOWERADJUSTMENT")) {
                let found: Vec<RuleId> = match n.strip_prefix("RACETYPE=").map(|t| ("RACETYPE", t)).or_else(|| n.strip_prefix("RACESUBTYPE=").map(|t| ("RACESUBTYPE", t))) {
                    Some((token, t)) => races_of_type(ctx.tree, ctx.index, token, t),
                    // A record whose corpus key is a variant (`Demon (Quasit)` held as `Demon, Quasit (Dex)`) is found by its id slug.
                    None => ["race", "monster", "companion"].iter().find_map(|k| ctx.resolve_kind(k, n)).or_else(|| race_records(ctx.index).into_iter().find(|id| id.rsplit(':').next() == Some(slug(n).as_str())).cloned()).into_iter().collect(),
                };
                if found.is_empty() {
                    ctx.defect("companion-list-unresolved", format!("{}: {n}", ctx.record.id));
                }
                for id in found {
                    if !races.contains(&id) {
                        races.push(id);
                    }
                }
            }
            acc.offers.get_or_insert(Choice { id: ctx.record.id.clone(), count: Expr::Const(1), from: OptionSet::Races(races) });
            let _ = role;
        }
        other => return Err(format!("unmapped:{other}")),
    }
    Ok(())
}

/// The race, monster and companion records whose own rows state `<token>:<type>` (`RACETYPE:Companion`;
/// `RACESUBTYPE:` lists several, `|`-separated), sorted by id.
fn races_of_type(tree: &PinnedTree, index: &CorpusIndex, token: &str, ty: &str) -> Vec<RuleId> {
    use super::closure::tokenize_row;
    race_records(index)
        .into_iter()
        .filter(|id| {
            index.own_rows.get(*id).is_some_and(|rows| {
                rows.iter().any(|r| tokenize_row(tree.row_text(*r)).1.iter().any(|(k, v)| k.trim() == token && v.split('|').any(|t| t.trim().eq_ignore_ascii_case(ty))))
            })
        })
        .cloned()
        .collect()
}

/// Every race, monster and companion record id, sorted.
fn race_records(index: &CorpusIndex) -> BTreeSet<&RuleId> {
    index.by_kind_name.iter().filter(|((k, _), _)| matches!(k.as_str(), "race" | "monster" | "companion")).map(|(_, id)| id).collect()
}

#[cfg(test)]
mod ability_type_selector_tests {
    use super::*;
    use super::super::closure::ClosureRow;
    use std::path::PathBuf;

    pub(super) fn empty_tree() -> PinnedTree {
        PinnedTree {
            system: codex::rules_core::game_system::GameSystem::Pathfinder1e,
            root: PathBuf::new(),
            book_paths: BTreeMap::new(),
            source_dates: BTreeMap::new(),
            files: Vec::new(),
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
            foreign: Default::default(),
        }
    }

    pub(super) fn record(id: &str, name: &str, category: &str, type_facet: &str) -> RecordRef {
        RecordRef {
            id: id.to_string(),
            book: "book".into(),
            kind: "class_feature".into(),
            name: name.into(),
            key: name.into(),
            category: category.into(),
            type_facet: type_facet.into(),
            rel_path: "book/abilities.lst".into(),
            line: 1,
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

    /// A corpus index holding the granting record plus the given targets, joined the same way
    /// `build_index` joins them (`(CATEGORY upper, KEY upper)` and NAME).
    pub(super) fn index_of(records: Vec<RecordRef>) -> CorpusIndex {
        let mut index = CorpusIndex::default();
        for r in &records {
            let cat = r.category.to_ascii_uppercase();
            index.by_cat_key.entry((cat.clone(), r.key.to_ascii_uppercase())).or_insert(r.id.clone());
            index.by_cat_name.entry((cat, r.name.to_ascii_uppercase())).or_insert(r.id.clone());
        }
        for r in &records {
            index.facets.insert(r.id.clone(), accumulated_facets(r, &Closure::default()));
        }
        index.records = records;
        index
    }

    fn convert_with_row(index: &CorpusIndex, token: &str) -> Converted {
        let tree = empty_tree();
        let granter = index.records.iter().find(|r| r.id == "book:class_feature:granter").expect("granter present");
        let closure = Closure {
            rows: vec![ClosureRow { cite: "book/abilities.lst:1".into(), row: None, tokens: vec![("ABILITY".into(), token.into())], kind: ClosureRowKind::Base, level_gate: None }],
            ..Closure::default()
        };
        convert_record(&tree, index, granter, &closure)
    }

    fn fixture() -> CorpusIndex {
        index_of(vec![
            record("book:class_feature:granter", "Granter Proficiencies", "Special Ability", ""),
            record("book:class_feature:prof_simple", "Prof ~ Simple", "Internal", "ProfSimple.ProfMartial"),
            record("book:class_feature:prof_martial", "Prof ~ Martial", "Internal", "ProfMartial"),
            record("book:class_feature:unrelated", "Unrelated", "Internal", "SomethingElse"),
        ])
    }

    fn convert_with_add(index: &CorpusIndex, value: &str) -> Converted {
        let granter = index.records.iter().find(|r| r.id == "book:class_feature:granter").expect("granter present");
        let closure = Closure {
            rows: vec![ClosureRow { cite: "book/abilities.lst:1".into(), row: None, tokens: vec![("ADD".into(), value.into())], kind: ClosureRowKind::Base, level_gate: None }],
            ..Closure::default()
        };
        convert_record(&empty_tree(), index, granter, &closure)
    }

    /// E3.27: PCGen's `ADD:<kind>|[<count>|]<choices>`. One named choice is a grant of it (an ability held, a
    /// language or item granted, a spellcasting class printed); a list is an offer of its members; the category of
    /// `ADD:ABILITY|<category>|<nature>|<name>` is its first field, not a count (`acg_abilities_class.lst:1501`).
    #[test]
    fn an_add_naming_one_choice_grants_it_and_a_list_offers_its_members() {
        let index = index_of(vec![
            record("book:class_feature:granter", "Granter", "Special Ability", ""),
            record("book:class_feature:weapon_choice", "Shaman Battle Master ~ Weapon Choice", "Special Ability", ""),
        ]);
        let c = convert_with_add(&index, "ABILITY|Special Ability|NORMAL|Shaman Battle Master ~ Weapon Choice");
        assert_eq!(c.grants_out.iter().map(|(id, g)| (id.as_str(), &g.by)).collect::<Vec<_>>(), [("book:class_feature:weapon_choice", &Granter::Rule("book:class_feature:granter".into()))]);
        assert!(c.rules[0].offers.is_none(), "{:?}", c.rules[0].offers);

        let c = convert_with_add(&index, "LANGUAGE|Sylvan");
        assert!(c.rules[0].grants.contains(&Effect::FactGrant(Fact::Language("Sylvan".into()))), "{:?}", c.rules[0].grants);
        assert!(c.rules[0].offers.is_none());
        let c = convert_with_add(&index, "EQUIP|1|Spellbook");
        assert!(c.rules[0].grants.contains(&Effect::FactGrant(Fact::Equipment("Spellbook".into()))), "{:?}", c.rules[0].grants);

        let c = convert_with_add(&index, "SPELLCASTER|Bard,Inquisitor,Mesmerist");
        let offer = c.rules[0].offers.as_ref().expect("a list of classes is a choice");
        assert_eq!(offer.from, OptionSet::Classes(vec!["bard".into(), "inquisitor".into(), "mesmerist".into()]));
        let c = convert_with_add(&index, "LANGUAGE|1|TYPE=Spoken");
        assert_eq!(c.rules[0].offers.as_ref().map(|o| &o.from), Some(&OptionSet::Languages(vec!["Spoken".into()])));
    }

    /// RED before F1c-1: the row was dropped into `grant-by-type`. Now every record of the
    /// category carrying the tag gets the same grant edge a by-name grant would make, and no
    /// defect is recorded.
    #[test]
    fn a_type_selector_grants_every_record_of_the_category_carrying_the_tag() {
        let c = convert_with_row(&fixture(), "Internal|AUTOMATIC|TYPE=ProfMartial");
        let targets: Vec<&str> = c.grants_out.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(targets, vec!["book:class_feature:prof_simple", "book:class_feature:prof_martial"], "{:?}", c.grants_out);
        assert!(c.grants_out.iter().all(|(_, g)| g.by == Granter::Rule("book:class_feature:granter".into())));
        assert!(!c.defects.contains_key("grant-by-type"), "a resolved selector carries no defect: {:?}", c.defects);

        // Case-insensitive, conjunctive: `TYPE=profsimple.PROFMARTIAL` selects only the record
        // carrying both tags.
        let c = convert_with_row(&fixture(), "Internal|AUTOMATIC|TYPE=profsimple.PROFMARTIAL");
        let targets: Vec<&str> = c.grants_out.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(targets, vec!["book:class_feature:prof_simple"]);
    }

    /// The facet fold matches the converted rule's own: a `.MOD` row's `TYPE` ADDS a tag (the
    /// Skinwalker `Change Shape (Claw).MOD TYPE:Skinwalker Change Shape Default` shape), a base
    /// row's `TYPE` replaces, `.CLEAR.` resets, and a closure `CATEGORY` names the category.
    #[test]
    fn accumulated_facets_fold_mod_rows_like_the_converted_rule() {
        let r = record("book:class_feature:x", "X", "", "Base");
        let row = |kind, tokens: Vec<(&str, &str)>| ClosureRow { cite: String::new(), row: None, tokens: tokens.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), kind, level_gate: None };
        let closure = Closure {
            rows: vec![
                row(ClosureRowKind::Base, vec![("CATEGORY", "Special Ability"), ("TYPE", "RacialTraits.SpecialQuality")]),
                row(ClosureRowKind::Mod, vec![("TYPE", "Skinwalker Change Shape Default")]),
            ],
            ..Closure::default()
        };
        assert_eq!(accumulated_facets(&r, &closure), ("Special Ability".to_string(), vec!["RacialTraits".to_string(), "SpecialQuality".to_string(), "Skinwalker Change Shape Default".to_string()]));
        let cleared = Closure { rows: vec![row(ClosureRowKind::Mod, vec![("TYPE", ".CLEAR.Only")])], ..Closure::default() };
        assert_eq!(accumulated_facets(&r, &cleared).1, vec!["Only".to_string()]);
    }

    /// One row stating `TYPE` twice (a corpus record whose shipped tokens carry its society-overlay
    /// `.MOD`'s `TYPE:PFSLegal` after its own `TYPE`, blood_of_the_beast `Naga Bloodline ~ Vanishing`)
    /// adds the second to the first, as the converted rule's tags do -- it does not replace it, or a
    /// `TYPE=<power level>` grant finds no record.
    #[test]
    fn a_second_type_in_one_row_adds_to_the_first() {
        let r = record("book:class_feature:x", "X", "", "Base");
        let row = |kind, tokens: Vec<(&str, &str)>| ClosureRow { cite: String::new(), row: None, tokens: tokens.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), kind, level_gate: None };
        let closure = Closure {
            rows: vec![row(ClosureRowKind::Base, vec![("CATEGORY", "Special Ability"), ("TYPE", "Naga Bloodline ~ Power LVL 01.SpellLike"), ("TYPE", "PFSLegal")])],
            ..Closure::default()
        };
        assert_eq!(accumulated_facets(&r, &closure).1, vec!["Naga Bloodline ~ Power LVL 01".to_string(), "SpellLike".to_string(), "PFSLegal".to_string()]);
    }

    /// A selector no record of the category carries (or a real tag under the wrong category)
    /// stays the NAMED `grant-by-type` defect and grants nothing -- never a guess.
    #[test]
    fn an_unexpandable_type_selector_stays_a_named_defect() {
        for token in ["Internal|AUTOMATIC|TYPE=ProfNobodyCarries", "Special Ability|AUTOMATIC|TYPE=ProfMartial"] {
            let c = convert_with_row(&fixture(), token);
            assert!(c.grants_out.is_empty(), "{token}: an unexpandable selector must grant nothing: {:?}", c.grants_out);
            let (category, rest) = token.split_once("|AUTOMATIC|").unwrap();
            let expected = format!("book:class_feature:granter: {category}|{rest}");
            assert_eq!(c.defects.get("grant-by-type"), Some(&vec![expected]), "{token}: {:?}", c.defects);
        }
    }
}

#[cfg(test)]
mod sf_text_repair_tests {
    use super::*;
    use codex::rules_core::game_system::GameSystem;

    /// SD-37 E5.2: the oracle's Starfinder text stored as UTF-8 once read as Windows-1252
    /// prints as the characters it encodes (shapes measured over the eight converted books).
    #[test]
    fn starfinder_mis_decoded_text_prints_as_the_characters_it_encodes() {
        let cases = [
            // scr_spells.lst:56, Detect Thoughts: curly quotes, the closing one's byte 0x9D undefined in 1252.
            ("\u{e2}\u{20ac}\u{153}Listen\u{e2}\u{20ac}\u{9d} to surface thoughts.", "\u{201c}Listen\u{201d} to surface thoughts."),
            ("death\u{e2}\u{20ac}\u{2122}s head", "death\u{2019}s head"),
            ("50\u{c2}\u{b0} and 140\u{c2}\u{b0} F", "50\u{b0} and 140\u{b0} F"),
            // a no-break space the source then wrote as a plain space
            ("prone for 1\u{c2} round.", "prone for 1 round."),
            // en/em dash whose third byte (0x93/0x94, a curly quote in 1252) was straightened to `"`
            ("takes a \u{e2}\u{20ac}\"4 penalty", "takes a \u{2013}4 penalty"),
            ("DR 5/\u{e2}\u{20ac}\" or energy resistance", "DR 5/\u{2014} or energy resistance"),
            // a multiplication sign whose second byte (0x97, an em dash in 1252) was written `-`
            ("1,000 credits \u{c3}- the total CR", "1,000 credits \u{d7} the total CR"),
        ];
        for (raw, want) in cases {
            assert_eq!(sf_unmisdecoded(raw), want, "{raw:?}");
        }
        // Real non-ASCII text is left alone.
        for text in ["a \u{2013}2 penalty", "powered armor\u{2014}they", "15 + 1-1/2 \u{d7} your", "-50\u{b0} and 170\u{b0} F", "plain"] {
            assert!(matches!(sf_unmisdecoded(text), std::borrow::Cow::Borrowed(_)), "{text:?}");
        }
        // Pathfinder rows are read as they are.
        let tokens = vec![("DESC".to_string(), "1\u{c2} round".to_string())];
        assert_eq!(sf_text_repaired(GameSystem::Pathfinder1e, &tokens)[0].1, "1\u{c2} round");
        assert_eq!(sf_text_repaired(GameSystem::Starfinder1e, &tokens)[0].1, "1 round");
    }
}

#[cfg(test)]
mod sf_modifier_stat_tests {
    use super::*;
    use codex::rules_core::game_system::GameSystem;

    /// SD-37 E5.3: a Starfinder equipment modifier's `SPROP:ItemLevel=<n>` and
    /// `SPROP:Bulk=<n|L|->` (`scr_equipmods.lst`: `Infrared sensors ... SPROP:ItemLevel=1
    /// SPROP:Bulk=L`) are its stat rows -- the item level and the `Bulk:` quality an equipment
    /// record carries -- not prose; every other `SPROP`, and Pathfinder's, stays prose.
    #[test]
    fn starfinder_modifier_level_and_bulk_sprops_are_stat_rows() {
        let sf = GameSystem::Starfinder1e;
        assert_eq!(sf_modifier_stat(sf, "equipment_modifier", "ItemLevel=1"), Some(("Item level", "1".to_string())));
        assert_eq!(sf_modifier_stat(sf, "equipment_modifier", "Bulk=L"), Some(("Quality", "Bulk: L".to_string())));
        assert_eq!(sf_modifier_stat(sf, "equipment_modifier", "BULK=-"), Some(("Quality", "Bulk: -".to_string())));
        assert_eq!(sf_modifier_stat(sf, "equipment_modifier", "Bulk=2"), Some(("Quality", "Bulk: 2".to_string())));
        assert_eq!(sf_modifier_stat(sf, "equipment_modifier", "You gain darkvision with a range of 60 feet."), None);
        assert_eq!(sf_modifier_stat(sf, "equipment_modifier", "ItemLevel=varies"), None);
        assert_eq!(sf_modifier_stat(sf, "equipment", "ItemLevel=1"), None);
        assert_eq!(sf_modifier_stat(GameSystem::Pathfinder1e, "equipment_modifier", "Bulk=L"), None);
    }
}

/// SD-42 E4.14: the converted Starfinder package (`data/starfinder-1e/sheet_rules`, kept fresh by
/// `sheet_rule_convert --system starfinder-1e --check`) carries the rows the import ledger named.
#[cfg(test)]
mod sf_engine_row_tests {
    use codex::rules_core::sheet_rule::{BonusTarget, SheetRule};

    fn record(rel: &str) -> Vec<SheetRule> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/starfinder-1e/sheet_rules").join(rel);
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).expect("parses")
    }

    /// `sa_equip.lst:89`: `TYPE:RESIZABLE.Weapon.Melee...` then `TYPE:Cold.CRYO` on one line;
    /// PCGen holds both, so the record is a melee weapon and a cold one.
    #[test]
    fn a_line_with_two_type_tokens_keeps_both() {
        for rel in ["armory/equipment/cryospike_residential.json", "armory/equipment/core_hammer_fusion.json"] {
            let tags = &record(rel)[0].tags;
            for want in ["Weapon", "Melee", "Advanced Melee"] {
                assert!(tags.iter().any(|t| t == want), "{rel}: {want} missing from {tags:?}");
            }
        }
        assert!(record("armory/equipment/cryospike_residential.json")[0].tags.iter().any(|t| t == "CRYO"));
    }

    /// The same union in Pathfinder: `ghoran_abilities_race.lst`'s Seed line carries
    /// `TYPE:RacialTraits.Ghoran Racial Trait...Extraordinary` then `TYPE:BuilderOtherTrait`.
    #[test]
    fn a_pathfinder_line_with_two_type_tokens_keeps_both() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sheet_rules/ultimate_wilderness/race_trait/ghoran_seed.json");
        let rules: Vec<SheetRule> = serde_json::from_str(&std::fs::read_to_string(&path).expect("reads")).expect("parses");
        for want in ["Ghoran Racial Trait", "Extraordinary", "BuilderOtherTrait"] {
            assert!(rules[0].tags.iter().any(|t| t == want), "{want} missing from {:?}", rules[0].tags);
        }
    }

    /// `scr_feats.lst:28` `BONUS:VAR|Resolve|2`, the mapping table's `extra_resolve` term: a +2
    /// line on Resolve.
    #[test]
    fn extra_resolve_is_a_resolve_line() {
        let rules = record("core/feat/extra_resolve.json");
        let lines: Vec<&SheetRule> = rules.iter().filter(|r| r.target == Some(BonusTarget::Resolve)).collect();
        assert_eq!(lines.len(), 1, "{rules:?}");
        assert_eq!(serde_json::to_value(&lines[0].value).unwrap(), serde_json::json!({"Number": {"Const": 2}}));
    }
}

/// SD-43 E3.29 (operator ruling A): the three oracle `BONUS:ABILITYPOOL` defects convert to the
/// pools their records state. These values are not stated by PCGen.
#[cfg(test)]
mod ability_pool_defect_tests {
    use super::*;

    fn fields_of(v: &str) -> (Vec<String>, Vec<String>) {
        let mut classes = BTreeMap::new();
        classes.insert("BARBARIAN".to_string(), ("core_rulebook:class:barbarian".to_string(), "barbarian".to_string()));
        let (mut fields, mut gates) = split_gates(v);
        repair_ability_pool_defects(&classes, &mut fields, &mut gates);
        (fields, gates)
    }

    fn rules(rel: &str) -> Vec<SheetRule> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sheet_rules").join(rel);
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).expect("parses")
    }

    fn pool_lines(rules: &[SheetRule], pool: &str) -> Vec<(i32, String)> {
        rules
            .iter()
            .filter(|r| matches!(&r.target, Some(BonusTarget::Pool(p)) if p == pool))
            .map(|r| match &r.value {
                SheetValue::Number(Expr::Const(n)) => (*n, serde_json::to_string(&r.applies).expect("applies")),
                other => panic!("{}: {other:?}", r.id),
            })
            .collect()
    }

    /// The Cache Capacitor's progression (`scr_abilities.lst:2042`) reads `TechnomacerLVL`, DEFINEd
    /// nowhere (0 in the oracle): it reads the technomancer's level its record states (6th, 12th, 18th).
    #[test]
    fn a_misspelt_class_level_variable_reads_the_class_level() {
        let fields_of = |v: &str| {
            let (mut fields, _) = split_gates(v);
            repair_misspelt_variables(&mut fields);
            fields
        };
        assert_eq!(
            fields_of("VAR|CacheCapacitorProgession|(TechnomacerLVL>=6)+(TechnomacerLVL>=12)+(TechnomacerLVL>=18)")[2],
            "(TechnomancerLVL>=6)+(TechnomancerLVL>=12)+(TechnomancerLVL>=18)"
        );
        assert_eq!(fields_of("VAR|Foo|TechnomancerLVL")[2], "TechnomancerLVL", "a well-spelt name is read as it is");
    }

    #[test]
    fn the_three_oracle_ability_pool_defects_repair_to_their_stated_rule() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(fields_of("ABILITYPOOL|Hunter Animal Focus|-1PRECLASS:1,Hunter=8"), (s(&["ABILITYPOOL", "Hunter Animal Focus", "-1"]), s(&["PRECLASS:1,Hunter=8"])));
        assert_eq!(fields_of("ABILITYPOOL|Special Ability|Barbarian Rage Power|1"), (s(&["ABILITYPOOL", "Rage Power", "1"]), vec![]));
        assert_eq!(
            fields_of("ABILITYPOOL|Weapon Training II|1|PREVARGTEQ:MyrmidarchWeaponTrainingLVL,12"),
            (s(&["ABILITYPOOL", "Weapon Training II", "1"]), s(&["PRECLASS:1,Magus=12"]))
        );
        // Well-formed lines are read as they are.
        assert_eq!(fields_of("ABILITYPOOL|Rage Power|1|TYPE=Base"), (s(&["ABILITYPOOL", "Rage Power", "1", "TYPE=Base"]), vec![]));
        assert_eq!(fields_of("VAR|Foo|-1PRECLASS:1,Hunter=8").0[2], "-1PRECLASS:1,Hunter=8");

        // The regenerated package carries them (`sheet_rule_convert --write`).
        let blood = rules("advanced_race_guide/class_feature/blood_god_disciple_rage_power.json");
        assert_eq!(pool_lines(&blood, "rage_power").len(), 1, "Blood God Disciple ~ Rage Power: one rage power pick");
        let plant = rules("ultimate_wilderness/class_feature/plant_master_plant_focus.json");
        let hunter = pool_lines(&plant, "hunter_animal_focus");
        assert!(hunter.len() == 1 && hunter[0].0 == -1 && hunter[0].1.contains("hunter") && hunter[0].1.contains('8'), "Plant Focus: -1 animal focus at hunter 8: {hunter:?}");
        let myrm = rules("ultimate_combat/class_feature/myrmidarch_weapon_training__dd4e4cb0a86be4b1.json");
        for (pool, level) in [("weapon_training_i", "6"), ("weapon_training_ii", "12"), ("weapon_training_iii", "18")] {
            let lines = pool_lines(&myrm, pool);
            assert!(lines.len() == 1 && lines[0].0 == 1 && lines[0].1.contains("magus") && lines[0].1.contains(level), "Myrmidarch {pool} at magus {level}: {lines:?}");
        }
    }
}

/// A firearm's misfire value and capacity, read from its `SPROP:` and `CONTAINS:` rows (Ultimate
/// Combat, "Firearms"; `uc_equip_arms_armor.lst`).
#[cfg(test)]
mod firearm_line_tests {
    use super::{firearm_capacity, firearm_misfire};

    #[test]
    fn firearm_misfire_reads_the_value_its_special_property_opens_with() {
        assert_eq!(firearm_misfire("Misfire 1-2").as_deref(), Some("1-2"));
        assert_eq!(firearm_misfire("Misfire 1 (5 ft)").as_deref(), Some("1"));
        assert_eq!(firearm_misfire("Misfire 1-2 (10 ft); Scatter 15' cone").as_deref(), Some("1-2"));
        assert_eq!(firearm_misfire("Misfire on 1-5 (5 ft)").as_deref(), Some("1-5"));
        assert_eq!(firearm_misfire("Misfire 1; Only functions on low-gravity worlds.").as_deref(), Some("1"));
        assert_eq!(firearm_misfire("Never needs to be reloaded, never misfires."), None);
        assert_eq!(firearm_misfire("Reduces the misfire value of the affected firearm by 1 (minimum 0)."), None);
    }

    #[test]
    fn firearm_capacity_is_the_most_of_one_load() {
        assert_eq!(firearm_capacity("1|FirearmCartridge=4"), Some(4));
        assert_eq!(firearm_capacity("1|FirearmBullet=1|FirearmPellet=1"), Some(1));
        assert_eq!(firearm_capacity("1|FirearmBullet=2"), Some(2));
        assert_eq!(firearm_capacity("25%|UNLIM"), None);
        assert_eq!(firearm_capacity("2"), None);
    }

    fn misfire_line(tokens: &[(&str, &str)]) -> Option<String> {
        use super::super::closure::{Closure, ClosureRow, ClosureRowKind};
        use super::ability_type_selector_tests::{empty_tree, index_of, record};
        let index = index_of(vec![record("book:equipment:pistol", "Pistol", "", "Weapon.Ranged.Firearm")]);
        let closure = Closure {
            rows: vec![ClosureRow { cite: "book/equip.lst:1".into(), row: None, tokens: tokens.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), kind: ClosureRowKind::Base, level_gate: None }],
            ..Closure::default()
        };
        let converted = super::convert_record(&empty_tree(), &index, &index.records[0], &closure);
        converted.rules.iter().flat_map(|rule| rule.prose.iter()).find(|seg| seg.family == super::ProseFamily::StatBlock("Misfire".into())).map(|seg| format!("{:?}", seg.pieces))
    }

    /// The Inner Sea World Guide's firearms state their misfire as `FUMBLERANGE:1` / `FUMBLERANGE:1-2`
    /// (`iswg_equip_arms_armor.lst:25`-`28`), the token the oracle's sheet prints as `FIREARM.n.MISFIRE`;
    /// a `Misfire` special property, where one is stated, is the value the record prints.
    #[test]
    fn firearm_misfire_reads_fumblerange_where_no_special_property_states_one() {
        assert_eq!(misfire_line(&[("FUMBLERANGE", "1-2"), ("CONTAINS", "1|Firearm Bullet=1")]).as_deref(), Some(r#"[Text("1-2")]"#));
        assert_eq!(misfire_line(&[("FUMBLERANGE", "1"), ("SPROP", "Misfire 1-3 (5 ft.)")]).as_deref(), Some(r#"[Text("1-3")]"#));
        assert_eq!(misfire_line(&[("SPROP", "Misfire 1-3 (5 ft.)"), ("FUMBLERANGE", "1")]).as_deref(), Some(r#"[Text("1-3")]"#));
        assert_eq!(misfire_line(&[("FUMBLERANGE", "1"), ("SPROP", "Never needs to be reloaded, never misfires.")]), None);
        assert_eq!(misfire_line(&[("CONTAINS", "1|Firearm Bullet=1")]), None);
    }
}

/// The tokens the casting, granted-feat and held-line packets read as
/// data -- a feat granted with its target, an equipment modifier's armour bonus on the item that
/// names it, a class's casting ability and its spell table, a speed bonus gated on load and
/// armour, a hit-point bonus counted over held feats of a type, and an at-will spell.
#[cfg(test)]
mod token_lowering_tests {
    use super::super::closure::{ClosureRow, LstFile};
    use super::ability_type_selector_tests::{empty_tree, index_of, record};
    use super::*;

    fn row(tokens: &[(&str, &str)], kind: ClosureRowKind, level_gate: Option<u8>) -> ClosureRow {
        ClosureRow { cite: "book/x.lst:1".into(), row: None, tokens: tokens.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), kind, level_gate }
    }

    fn convert(tree: &PinnedTree, index: &CorpusIndex, id: &str, rows: Vec<ClosureRow>) -> Converted {
        let record = index.records.iter().find(|r| r.id == id).expect("record present");
        convert_record(tree, index, record, &Closure { rows, ..Closure::default() })
    }

    fn of_kind(mut r: RecordRef, kind: &str) -> RecordRef {
        r.kind = kind.into();
        r
    }

    fn unresolved(c: &Converted) -> Vec<String> {
        c.defects.get("unresolved-references").cloned().unwrap_or_default()
    }

    /// `ABILITY:FEAT|AUTOMATIC|Improved Critical(Longbow)` (the bow-aspect spell's grant, no space
    /// before the target, a target that has its own parentheses): the feat is granted, and the
    /// granting record declares the target the grant names -- never an unresolved reference.
    #[test]
    fn a_feat_granted_with_a_target_grants_the_feat_and_declares_the_target() {
        let index = index_of(vec![
            record("book:ability:aspect", "Aspect", "Internal", ""),
            record("book:feat:improved_critical", "Improved Critical", "FEAT", "Combat"),
            record("book:feat:weapon_focus", "Weapon Focus", "FEAT", "Combat"),
        ]);
        for (target, words) in [("Improved Critical(Longbow)", "Longbow"), ("Improved Critical(Crossbow (Hand))", "Crossbow (Hand)"), ("Weapon Focus (Longsword)", "Longsword")] {
            let c = convert(&empty_tree(), &index, "book:ability:aspect", vec![row(&[("ABILITY", &format!("FEAT|AUTOMATIC|{target}"))], ClosureRowKind::Base, None)]);
            let base = if target.starts_with("Weapon") { "book:feat:weapon_focus" } else { "book:feat:improved_critical" };
            assert_eq!(c.grants_out.iter().map(|(id, g)| (id.as_str(), &g.by)).collect::<Vec<_>>(), [(base, &Granter::Rule("book:ability:aspect".into()))], "{target}");
            let declared = Effect::FactDeclare { name: GRANTED_RULE_OPTION_FACT.into(), value: format!("{base}|{words}") };
            assert!(c.rules[0].grants.contains(&declared), "{target}: {:?}", c.rules[0].grants);
            assert!(unresolved(&c).is_empty(), "{target}: {:?}", unresolved(&c));
        }
        // A feat granted whole declares no target.
        let c = convert(&empty_tree(), &index, "book:ability:aspect", vec![row(&[("ABILITY", "FEAT|AUTOMATIC|Weapon Focus")], ClosureRowKind::Base, None)]);
        assert!(!c.rules[0].grants.iter().any(|e| matches!(e, Effect::FactDeclare { name, .. } if name == GRANTED_RULE_OPTION_FACT)), "{:?}", c.rules[0].grants);
    }

    /// `CHOOSE:ABILITY|Ability Focus|PC,TYPE=Ability Focus` (`ce_feats.lst:9`): the `PC` term offers only an
    /// ability the character already holds, and the `TYPE=` beside it is the offer's tag; a row with no `PC`
    /// term offers any member.
    #[test]
    fn a_pc_term_of_an_ability_choice_offers_only_held_abilities() {
        let index = index_of(vec![of_kind(record("book:feat:focus", "Focus", "FEAT", "General"), "feat")]);
        let from_of = |choose: &str| {
            let c = convert(&empty_tree(), &index, "book:feat:focus", vec![row(&[("CHOOSE", choose)], ClosureRowKind::Base, None)]);
            c.rules[0].offers.as_ref().expect("the feat offers a choice").from.clone()
        };
        let held = Applies::Holds { what: Holdable::Offered, count: 1 };
        assert_eq!(from_of("ABILITY|Ability Focus|PC,TYPE=Ability Focus"), OptionSet::Rules { pool: "ability_focus".into(), tags: vec!["Ability Focus".into()], requires: held.clone() });
        // `PC[!TYPE=MasterfulDisplay,TYPE=Performance]` (`uc_feats.lst:210`): the wrapper is held-only, its type the tag.
        assert_eq!(from_of("ABILITY|FEAT|PC[!TYPE=MasterfulDisplay,TYPE=Performance]"), OptionSet::Rules { pool: "feat".into(), tags: vec!["Performance".into()], requires: held.clone() });
        // `PC[TYPE=NaturalAttack.Primary]|PC[TYPE=NaturalAttack.Secondary]` (`apg_abilities_companion.lst:92`): the first type.
        assert_eq!(
            from_of("ABILITY|Internal|PC[TYPE=NaturalAttack.Primary]|PC[TYPE=NaturalAttack.Secondary]"),
            OptionSet::Rules { pool: "internal".into(), tags: vec!["NaturalAttack".into()], requires: held.clone() }
        );
        assert_eq!(from_of("ABILITY|Ability Focus|TYPE=Ability Focus"), OptionSet::Rules { pool: "ability_focus".into(), tags: vec!["Ability Focus".into()], requires: Applies::Always });
    }

    /// A `!PC` term (`CHOOSE:ABILITYSELECTION|Sorcerer Bloodline|!PC,QUALIFIED[TYPE=SorcererBloodlineChoice]`,
    /// `cr_abilities_class.lst:2329`) offers only abilities the character does not already hold.
    #[test]
    fn a_not_pc_term_of_an_ability_choice_offers_only_abilities_not_held() {
        let index = index_of(vec![of_kind(record("book:class_feature:bloodline", "Bloodline", "Sorcerer Bloodline", ""), "class_feature")]);
        let from_of = |choose: &str| {
            let c = convert(&empty_tree(), &index, "book:class_feature:bloodline", vec![row(&[("CHOOSE", choose)], ClosureRowKind::Base, None)]);
            c.rules[0].offers.as_ref().expect("the record offers a choice").from.clone()
        };
        let not_held = Applies::Not(Box::new(Applies::Holds { what: Holdable::Offered, count: 1 }));
        assert_eq!(from_of("ABILITYSELECTION|Sorcerer Bloodline|!PC,QUALIFIED[TYPE=SorcererBloodlineChoice]"), OptionSet::Rules { pool: "sorcerer_bloodline".into(), tags: vec![], requires: not_held.clone() });
        // `kog_feats.lst:18`: `!PC` alone.
        assert_eq!(from_of("ABILITYSELECTION|Kobold Scale Color|!PC"), OptionSet::Rules { pool: "kobold_scale_color".into(), tags: vec![], requires: not_held });
    }

    /// A natural attack PCGen types `NaturalSecondary` (Dragon Attacks (Colossal)'s Wing,
    /// `ce_templates.lst:1009`) carries that tag on its rule; a primary one (the Bite) does not.
    #[test]
    fn a_secondary_natural_attack_carries_the_natural_secondary_tag() {
        let index = index_of(vec![of_kind(record("book:template:attacks", "Attacks", "", ""), "template")]);
        let c = convert(
            &empty_tree(),
            &index,
            "book:template:attacks",
            vec![row(
                &[
                    ("NATURALATTACKS", "Bite,Weapon.Natural.NaturalPrimary.Weapon Group Natural.Melee,*1,4d8"),
                    ("NATURALATTACKS", "Wing,Weapon.Natural.NaturalSecondary.Weapon Group Natural.Melee,*2,2d8"),
                ],
                ClosureRowKind::Base,
                None,
            )],
        );
        let secondary = |label: &str| c.rules.iter().find(|r| r.label == label).map(|r| r.tags.iter().any(|t| t == "NaturalSecondary"));
        assert_eq!(secondary("Bite"), Some(false), "{:?}", c.rules);
        assert_eq!(secondary("2 Wing"), Some(true), "{:?}", c.rules);
    }

    fn tree_with(files: Vec<(&str, Vec<&str>)>) -> PinnedTree {
        let mut tree = empty_tree();
        tree.files = files
            .into_iter()
            .map(|(name, lines)| LstFile { rel_path: name.into(), book: "book".into(), family: super::super::closure::file_family(name), is_pfs: false, lines: lines.into_iter().map(str::to_string).collect() })
            .collect();
        tree.build_indexes();
        tree
    }

    /// An item's `EQMOD:` names the equipment modifiers built into it (Celestial Armor:
    /// `EQMOD:Material ~ Steel.Special Ability ~ +3 ~ Armor.Special Ability ~ Enhancement Cost|13100`,
    /// `cr_equip_arms_armor.lst:66`). The modifier's armour bonus (`BONUS:COMBAT|AC|3|TYPE=ArmorEnhancement`,
    /// `cr_equipmods.lst:300`) is a line of the item; its price and check-penalty rows are not.
    #[test]
    fn an_equipment_modifier_built_into_an_item_lends_the_item_its_armour_bonus() {
        let tree = tree_with(vec![(
            "book/cr_equipmods.lst",
            vec![
                "+3 (Enhancement to Armor)\tKEY:Special Ability ~ +3 ~ Armor\tTYPE:Armor\tPLUS:3\tPRETYPE:1,Armor\tBONUS:COMBAT|AC|3|TYPE=ArmorEnhancement\tBONUS:EQMARMOR|ACCHECK|1|TYPE=Enhancement\tBONUS:ITEMCOST|TYPE.ARMOR|1000",
                "+2 (Enhancement to Shield)\tKEY:Special Ability ~ +2 ~ Shield\tTYPE:Shield\tPLUS:2\tBONUS:COMBAT|AC|2|TYPE=ShieldEnhancement",
            ],
        )]);
        let index = index_of(vec![of_kind(record("book:equipment:celestial_armor", "Celestial Armor", "", "Armor.Light"), "equipment"), of_kind(record("book:equipment:a_shield", "A Shield", "", "Shield"), "equipment")]);
        let armour = |c: &Converted| -> Vec<(String, String)> {
            c.rules.iter().filter(|r| r.target == Some(BonusTarget::Ac)).map(|r| (r.bonus_type.as_ref().map(|t| t.name.clone()).unwrap_or_default(), format!("{:?}", r.value))).collect()
        };
        let c = convert(&tree, &index, "book:equipment:celestial_armor", vec![row(&[("EQMOD", "Material ~ Steel.Special Ability ~ +3 ~ Armor.Special Ability ~ Enhancement Cost|13100")], ClosureRowKind::Base, None)]);
        assert_eq!(armour(&c), [("ArmorEnhancement".to_string(), "Number(Const(3))".to_string())]);
        assert!(!c.rules.iter().any(|r| matches!(&r.target, Some(BonusTarget::Other(o)) if o.contains("accheck"))), "only the armour bonus is lent: {:?}", c.rules);
        let c = convert(&tree, &index, "book:equipment:a_shield", vec![row(&[("EQMOD", "Special Ability ~ +2 ~ Shield")], ClosureRowKind::Base, None)]);
        assert_eq!(armour(&c), [("ShieldEnhancement".to_string(), "Number(Const(2))".to_string())]);
        // An item naming no modifier with an armour bonus lends none.
        let c = convert(&tree, &index, "book:equipment:a_shield", vec![row(&[("EQMOD", "Material ~ Steel")], ClosureRowKind::Base, None)]);
        assert!(armour(&c).is_empty());
        // The lent line goes after the item's own lines, wherever the item states its `EQMOD:`:
        // no own line's id moves, and two printings that state the same tokens in another order
        // (an `EQMOD:` on the item's row, its bonus on a `.MOD` row) convert to the same lines.
        let own = ("BONUS", "SITUATION|Bluff=Feint|5|TYPE=Competence");
        let eqmod = ("EQMOD", "Special Ability ~ +3 ~ Armor");
        let lines = |rows: Vec<ClosureRow>| -> Vec<(String, Option<BonusTarget>)> {
            convert(&tree, &index, "book:equipment:celestial_armor", rows).rules.iter().map(|r| (r.id.clone(), r.target.clone())).collect()
        };
        let one_row = lines(vec![row(&[own, eqmod], ClosureRowKind::Base, None)]);
        let eqmod_first = lines(vec![row(&[eqmod], ClosureRowKind::Base, None), row(&[own], ClosureRowKind::Mod, None)]);
        assert_eq!(one_row, eqmod_first);
        assert!(matches!(one_row[0].1, Some(BonusTarget::SkillSituation { .. })), "the item's own line keeps the principal: {one_row:?}");
        assert_eq!(one_row.last().map(|(id, t)| (id.as_str(), t.clone())), Some(("book:equipment:celestial_armor#bonus1", Some(BonusTarget::Ac))));
    }

    /// A dragon's age kit (`b1_kits_race.lst:1791-1793`: `STARTPACK:Dragon Age 12 ~ Great Wyrm`, an
    /// internal flag and `CLASS:Dragon LEVEL:22`) adds levels of the Monster-typed class to the racial
    /// hit dice: the class record declares each such kit. A kit that also sets scores or gives feats
    /// (a default monster kit) is not one, and a kit adding another class's levels is not this one's.
    #[test]
    fn a_monster_class_declares_the_creature_kits_that_add_its_levels() {
        let tree = tree_with(vec![(
            "book/b1_kits_race.lst",
            vec![
                "STARTPACK:Dragon Age 01 ~ Wyrmling\tTYPE:DragonAgeSelection",
                "ABILITY:CATEGORY=Internal|Dragon Age Selected\tFREE:YES",
                "",
                "STARTPACK:Dragon Age 12 ~ Great Wyrm\tTYPE:DragonAgeSelection\tPRERACE:1,RACETYPE=Dragon",
                "ABILITY:CATEGORY=Internal|Dragon Age Selected\tFREE:YES",
                "CLASS:Dragon\tLEVEL:22",
                "",
                "STARTPACK:Dragon (Black/Young) Default\tTYPE:Default Monster.Dragon",
                "CLASS:Dragon\tLEVEL:4",
                "STAT:STR=10|DEX=11",
                "",
                "STARTPACK:Other Kit\tTYPE:X",
                "CLASS:Fey\tLEVEL:3",
            ],
        )]);
        let index = index_of(vec![of_kind(record("book:class:dragon", "Dragon", "", "Monster"), "class"), of_kind(record("book:class:fighter", "Fighter", "", "Base"), "class")]);
        let kits = |id: &str| -> Vec<String> {
            convert(&tree, &index, id, vec![row(&[("TYPE", if id.ends_with("dragon") { "Monster" } else { "Base" })], ClosureRowKind::Base, None)]).rules[0]
                .grants
                .iter()
                .filter_map(|e| match e {
                    Effect::FactDeclare { name, value } if name == CREATURE_KIT_LEVELS_FACT => Some(value.clone()),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(kits("book:class:dragon"), ["Dragon Age 12 ~ Great Wyrm:22"]);
        assert!(kits("book:class:fighter").is_empty(), "a class that is not Monster-typed declares no kit");
    }

    /// A creature's `ADD:SPELLCASTER|<one class>` (`b1_races.lst:74`, the Couatl's
    /// `ADD:SPELLCASTER|Sorcerer/Cleric (Arcane)`) is one level of that class's spellcasting, as PCGen
    /// applies it (`SpellCasterToken.applyChoice`: `PCLEVEL|<class>|1`), appended after the record's
    /// own lines. A class feature's, or a creature's `ANY`, adds no level.
    #[test]
    fn a_creature_naming_one_spellcasting_class_gains_one_level_of_it() {
        let index = index_of(vec![
            of_kind(record("book:monster:couatl", "Couatl", "", ""), "monster"),
            of_kind(record("book:class_feature:feature", "Feature", "Special Ability", ""), "class_feature"),
        ]);
        let levels = |id: &str, add: &str| -> Vec<(String, String)> {
            let rows = vec![row(&[("BONUS", "PCLEVEL|Sorcerer/Cleric (Arcane)|8"), ("ADD", add)], ClosureRowKind::Base, None)];
            convert(&empty_tree(), &index, id, rows)
                .rules
                .iter()
                .filter(|r| matches!(r.target, Some(BonusTarget::SpellcastingLevels(_))))
                .map(|r| (r.id.clone(), format!("{:?}", r.value)))
                .collect()
        };
        assert_eq!(
            levels("book:monster:couatl", "SPELLCASTER|Sorcerer/Cleric (Arcane)"),
            [("book:monster:couatl".to_string(), "Number(Const(8))".to_string()), ("book:monster:couatl#bonus1".to_string(), "Number(Const(1))".to_string())]
        );
        assert_eq!(levels("book:monster:couatl", "SPELLCASTER|ANY").len(), 1, "a choice of any class adds no level");
        assert_eq!(levels("book:class_feature:feature", "SPELLCASTER|Sorcerer/Cleric (Arcane)").len(), 1, "only a creature's own class adds a level");
    }

    /// `SPELLSTAT:WIS` on a class (`cr_classes.lst`, Cleric) is the ability its spell DCs and
    /// concentration read: declared on the class record, not dropped as metadata.
    /// `SPELLSTAT:OTHER` names no ability and declares nothing.
    #[test]
    fn a_class_declares_its_casting_ability() {
        let index = index_of(vec![of_kind(record("book:class:cleric", "Cleric", "", ""), "class")]);
        let c = convert(&empty_tree(), &index, "book:class:cleric", vec![row(&[("SPELLSTAT", "WIS")], ClosureRowKind::Base, None)]);
        assert!(c.rules[0].grants.contains(&Effect::FactDeclare { name: SPELL_STAT_FACT.into(), value: "Wis".into() }), "{:?}", c.rules[0].grants);
        let c = convert(&empty_tree(), &index, "book:class:cleric", vec![row(&[("SPELLSTAT", "OTHER")], ClosureRowKind::Base, None)]);
        assert!(!c.rules[0].grants.iter().any(|e| matches!(e, Effect::FactDeclare { name, .. } if name == SPELL_STAT_FACT)), "{:?}", c.rules[0].grants);
    }

    /// `LEGS:4` on a creature (`b1_races.lst:136`, Dragon (Gold)) is how many legs it stands on,
    /// which a four-legged creature's carrying capacity reads: declared on the record, not dropped
    /// as metadata. A later row restates it. `LEGS:` with no whole number declares nothing.
    #[test]
    fn a_creature_declares_its_legs() {
        let index = index_of(vec![of_kind(record("book:monster:dragon_gold", "Dragon (Gold)", "", ""), "monster")]);
        let legs = |rows: Vec<ClosureRow>| -> Vec<String> {
            convert(&empty_tree(), &index, "book:monster:dragon_gold", rows).rules[0]
                .grants
                .iter()
                .filter_map(|e| match e {
                    Effect::FactDeclare { name, value } if name == LEGS_FACT => Some(value.clone()),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(legs(vec![row(&[("LEGS", "4")], ClosureRowKind::Base, None)]), ["4"]);
        assert_eq!(legs(vec![row(&[("LEGS", "2")], ClosureRowKind::Base, None), row(&[("LEGS", "4")], ClosureRowKind::Mod, None)]), ["4"]);
        assert!(legs(vec![row(&[("LEGS", "many")], ClosureRowKind::Base, None)]).is_empty());
    }

    /// A Pathfinder class's level lines (`1 CAST:3,1 KNOWN:4,2`) lower to the same `SpellCell` /
    /// `SpellsKnown` rows a Starfinder class's do: one row per spell level, its value stepping in
    /// at the class level it changes, gated from the first level the column appears.
    #[test]
    fn a_pathfinder_class_lowers_its_cast_and_known_level_lines() {
        let index = index_of(vec![of_kind(record("book:class:sorcerer", "Sorcerer", "", ""), "class")]);
        let c = convert(
            &empty_tree(),
            &index,
            "book:class:sorcerer",
            vec![row(&[("HD", "6")], ClosureRowKind::Base, None), row(&[("CAST", "3,1"), ("KNOWN", "4,2")], ClosureRowKind::LevelLine, Some(1)), row(&[("CAST", "4,2"), ("KNOWN", "5,2")], ClosureRowKind::LevelLine, Some(2))],
        );
        let rows: Vec<(BonusTarget, String)> = c.rules.iter().filter(|r| matches!(r.target, Some(BonusTarget::SpellCell { .. } | BonusTarget::SpellsKnown { .. }))).map(|r| (r.target.clone().expect("target"), format!("{:?}", r.value))).collect();
        let class = || "sorcerer".to_string();
        assert_eq!(
            rows.iter().map(|(t, _)| t.clone()).collect::<Vec<_>>(),
            [BonusTarget::SpellCell { class: class(), level: 0 }, BonusTarget::SpellCell { class: class(), level: 1 }, BonusTarget::SpellsKnown { class: class(), level: 0 }, BonusTarget::SpellsKnown { class: class(), level: 1 }]
        );
        // Level-1 spells known: 2 at both levels, one constant.
        assert_eq!(rows[3].1, "Number(Const(2))");
        assert!(rows[0].1.contains("Const(3)") && rows[0].1.contains("ClassLevel(\"sorcerer\")"), "{}", rows[0].1);
    }

    /// A level line whose cells are formulas (`1 KNOWN:4+InquisitorKnownHack,2+InquisitorKnownHack`,
    /// `apg_classes.lst:65`; `KNOWN:0,VitalistPowersKnown`) lowers each cell as a formula: one
    /// `SpellsKnown` row per spell level, never a refused progression.
    #[test]
    fn a_level_line_whose_cells_are_formulas_lowers_each_cell_as_a_formula() {
        let index = index_of(vec![of_kind(record("book:class:inquisitor", "Inquisitor", "", ""), "class")]);
        let c = convert(
            &empty_tree(),
            &index,
            "book:class:inquisitor",
            vec![
                row(&[("HD", "8")], ClosureRowKind::Base, None),
                row(&[("CAST", "0,1"), ("KNOWN", "4+KnownHack,2+KnownHack")], ClosureRowKind::LevelLine, Some(1)),
                row(&[("CAST", "0,2"), ("KNOWN", "5+KnownHack,3+KnownHack")], ClosureRowKind::LevelLine, Some(2)),
            ],
        );
        assert!(c.defects.get("spell-progression-unresolved").is_none_or(Vec::is_empty), "{:?}", c.defects);
        let known = |level| c.rules.iter().find(|r| r.target == Some(BonusTarget::SpellsKnown { class: "inquisitor".into(), level })).map(|r| format!("{:?}", r.value));
        let zero = known(0).expect("a level-0 known row");
        // An undeclared name reads as the oracle's 0, so the cells settle to 4 then 5.
        assert!(zero.starts_with("Number(Sum([Const(4)") && zero.contains("ClassLevel(\"inquisitor\")"), "{zero}");
        assert!(known(1).expect("a level-1 known row").contains("Const(2)"));
        // An integer table is unchanged by the formula reader: a constant column stays one constant.
        let c = convert(&empty_tree(), &index, "book:class:inquisitor", vec![row(&[("KNOWN", "4,2")], ClosureRowKind::LevelLine, Some(1)), row(&[("KNOWN", "5,2")], ClosureRowKind::LevelLine, Some(2))]);
        assert_eq!(c.rules.iter().find(|r| r.target == Some(BonusTarget::SpellsKnown { class: "inquisitor".into(), level: 1 })).map(|r| r.value.clone()), Some(SheetValue::Number(Expr::Const(2))));
    }

    /// A template's `SIZE:` sets the creature's size category: a letter is its ordinal (Fine 0 ..
    /// Colossal 8), a formula its expression (`ce_templates.lst:920`, Dragon Size Tracker:
    /// `SIZE:DragonSizeTracker`, the dragon's size by age). An item's `SIZE:` is the item's own size,
    /// never the wearer's.
    #[test]
    fn a_templates_size_sets_the_creatures_size_category() {
        let tree = super::super::closure::tests::tree_from_lines(vec![("x/ce_abilities_race.lst", vec!["True Dragon Defaults\tCATEGORY:Internal\tDEFINE:DragonSizeTracker|0"])]);
        let size_rows = |id: &str, kind: &str, size: &str| -> Vec<SheetValue> {
            let index = index_of(vec![of_kind(record(id, "A Record", "", ""), kind)]);
            let c = convert(&tree, &index, id, vec![row(&[("SIZE", size)], ClosureRowKind::Base, None)]);
            c.rules.iter().filter(|r| r.target == Some(BonusTarget::Other(codex::rules_core::sheet_rule::SIZE_CATEGORY_TARGET.into()))).map(|r| r.value.clone()).collect()
        };
        assert_eq!(size_rows("book:template:colossal", "template", "C"), [SheetValue::Number(Expr::Const(8))]);
        assert_eq!(size_rows("book:template:tiny", "template", "T"), [SheetValue::Number(Expr::Const(2))]);
        assert_eq!(size_rows("book:template:tracker", "template", "DragonSizeTracker"), [SheetValue::Number(Expr::Var(var_id("DragonSizeTracker")))]);
        assert!(size_rows("book:equipment:a_sword", "equipment", "M").is_empty(), "an item's size is not the wearer's");
    }

    /// Fast Movement's `BONUS:MOVEADD|TYPE=Walk|10|PREVARLT:ENCUMBERANCE,2,var("COUNT[EQTYPE.ARMOR.EQUIPPED.IS.HEAVY]"),1`
    /// (`cr_abilities_class.lst:420`): a +10 walk speed row whose load and armour gate prints as
    /// words, never a record that converts to its description only.
    #[test]
    fn a_speed_bonus_gated_on_load_and_armour_is_a_speed_row() {
        let index = index_of(vec![record("book:class_feature:fast_movement", "Fast Movement", "Special Ability", "")]);
        let c = convert(&empty_tree(), &index, "book:class_feature:fast_movement", vec![row(&[("BONUS", "MOVEADD|TYPE=Walk|10|PREVARLT:ENCUMBERANCE,2,var(\"COUNT[EQTYPE.ARMOR.EQUIPPED.IS.HEAVY]\"),1")], ClosureRowKind::Base, None)]);
        let speed: Vec<&SheetRule> = c.rules.iter().filter(|r| r.target == Some(BonusTarget::Speed("Walk".into()))).collect();
        assert_eq!(speed.len(), 1, "{:?}", c.rules);
        assert_eq!(speed[0].value, SheetValue::Number(Expr::Const(10)));
        let gate = format!("{:?}", speed[0].applies);
        assert!(gate.contains("while carrying no more than a medium load") && gate.contains("while wearing no heavy armor"), "{gate}");
        for (pre, words) in [("PREVAREQ:ENCUMBERANCE,0", "while carrying a light load"), ("PREVARLT:ENCUMBERANCE,1", "while carrying a light load"), ("PREVARLTEQ:ENCUMBERANCE,1", "while carrying no more than a medium load")] {
            let c = convert(&empty_tree(), &index, "book:class_feature:fast_movement", vec![row(&[("BONUS", &format!("MOVEADD|TYPE=Walk|10|{pre}"))], ClosureRowKind::Base, None)]);
            let gate = c.rules.iter().find(|r| r.target.is_some()).map(|r| format!("{:?}", r.applies)).unwrap_or_default();
            assert!(gate.contains(words), "{pre}: {gate}");
        }
    }

    /// The GM awards `+1 Skill Rank` (`BONUS:SKILLRANK|%LIST|1`) and `+1 Skill Bonus` (`BONUS:SKILL|%LIST|1`,
    /// `cr_abilities.lst:438`, `:439`) both offer a skill; the record says which one adds ranks: the rank award targets
    /// the ranks of the chosen skill, the bonus award the chosen skill itself.
    #[test]
    fn a_skill_rank_bonus_on_the_chosen_skill_targets_its_ranks_and_a_skill_bonus_the_skill() {
        let index = index_of(vec![record("book:ability:award", "Award", "GM Award", "")]);
        let target = |bonus: &str| {
            let c = convert(&empty_tree(), &index, "book:ability:award", vec![row(&[("CHOOSE", "SKILL|ALL"), ("BONUS", bonus)], ClosureRowKind::Base, None)]);
            c.rules.into_iter().find_map(|r| r.target).expect("a target")
        };
        let rank = target("SKILLRANK|%LIST|1");
        let bonus = target("SKILL|%LIST|1");
        assert_eq!(bonus, BonusTarget::Chosen("book:ability:award".into()));
        assert_ne!(rank, bonus, "the rank award and the bonus award must not share a record shape");
    }

    /// Starfinder's `+1 Skill Rank` (`BONUS:SKILLRANK|%LIST|1`, `scr_abilities.lst:2414`) is a rank in the chosen
    /// skill as Pathfinder's is; its `+1 Skill Bonus` shape (`BONUS:SKILL|%LIST|1`) stays a bonus on the skill.
    #[test]
    fn a_starfinder_skill_rank_bonus_on_the_chosen_skill_targets_its_ranks() {
        let index = index_of(vec![record("book:ability:award", "Award", "GM Award", "")]);
        let mut tree = empty_tree();
        tree.system = GameSystem::Starfinder1e;
        let target = |bonus: &str| {
            let c = convert(&tree, &index, "book:ability:award", vec![row(&[("CHOOSE", "SKILL|ALL"), ("BONUS", bonus)], ClosureRowKind::Base, None)]);
            c.rules.into_iter().find_map(|r| r.target).expect("a target")
        };
        assert_eq!(target("SKILLRANK|%LIST|1"), BonusTarget::ChosenSkillRanks("book:ability:award".into()));
        assert_eq!(target("SKILL|%LIST|1"), BonusTarget::Chosen("book:ability:award".into()));
    }

    /// Psionic Body's `BONUS:HP|CURRENTMAX|2*COUNT[FEATTYPE=Psionic]` (`up_feats.lst:249`): +2 hit
    /// points per held feat typed Psionic, a hit-point row over a held count.
    #[test]
    fn a_hit_point_bonus_counted_over_held_feats_of_a_type_is_a_hit_point_row() {
        let index = index_of(vec![record("book:feat:psionic_body", "Psionic Body", "FEAT", "Psionic")]);
        let c = convert(&empty_tree(), &index, "book:feat:psionic_body", vec![row(&[("BONUS", "HP|CURRENTMAX|2*COUNT[FEATTYPE=Psionic]")], ClosureRowKind::Base, None)]);
        let hp: Vec<&SheetRule> = c.rules.iter().filter(|r| r.target == Some(BonusTarget::Hp)).collect();
        assert_eq!(hp.len(), 1, "{:?}", c.rules);
        let value = format!("{:?}", hp[0].value);
        assert!(value.contains("Const(2)") && value.contains("HeldCount { pool: \"feat\", filter: Tag(\"Psionic\") }"), "{value}");
    }

    /// `SPELLS:Magic Item|TIMES=ATWILL|CASTERLEVEL=1|Feather Fall`: an at-will use keeps its words
    /// (no count of uses) and its caster level; `TIMEUNIT=Constant` prints Constant. The pinned
    /// oracle's at-will rows state no other time unit than Day and Constant.
    #[test]
    fn an_at_will_spell_keeps_its_words_and_caster_level() {
        let index = index_of(vec![of_kind(record("book:equipment:ring", "Ring", "", "Ring"), "equipment")]);
        for (spells, words) in [("Magic Item|TIMES=ATWILL|CASTERLEVEL=1|Feather Fall", "At will"), ("Magic Item|TIMES=ATWILL|TIMEUNIT=Day|CASTERLEVEL=1|Feather Fall", "At will"), ("Magic Item|TIMES=ATWILL|TIMEUNIT=Constant|CASTERLEVEL=1|Feather Fall", "Constant")] {
            let c = convert(&empty_tree(), &index, "book:equipment:ring", vec![row(&[("SPELLS", spells)], ClosureRowKind::Base, None)]);
            // One line is the record's own principal.
            let line = c.rules.iter().find(|r| r.also.iter().any(|(role, _)| *role == ValueRole::CasterLevel)).unwrap_or_else(|| panic!("{spells}: {:?}", c.rules));
            assert_eq!(line.value, SheetValue::Text, "{spells}");
            assert!(format!("{:?}", line.prose).contains(words), "{spells}: {:?}", line.prose);
            assert!(!line.also.iter().any(|(role, _)| matches!(role, ValueRole::Uses { .. })), "{spells}: no count of uses");
            assert!(line.also.iter().any(|(role, v)| *role == ValueRole::CasterLevel && *v == SheetValue::Number(Expr::Const(1))), "{spells}: {:?}", line.also);
        }
    }

    /// An item whose only line is one spell (`SPELLS:Ring of Feather Falling|TIMES=ATWILL|
    /// CASTERLEVEL=1|Feather Fall`, `cr_equip_magic_items.lst:388`) keeps the spell on a sibling
    /// line named for the spell (`#spell0_feather_fall`, label `Feather Fall`); the principal is
    /// the item. Folded into the principal, the spell's name and its `#spell` id were lost.
    #[test]
    fn an_item_with_one_spell_keeps_the_spell_on_its_own_line() {
        let index = index_of(vec![of_kind(record("book:equipment:ring", "Ring of Feather Falling", "", "Ring"), "equipment")]);
        let c = convert(&empty_tree(), &index, "book:equipment:ring", vec![row(&[("SPELLS", "Ring of Feather Falling|TIMES=ATWILL|CASTERLEVEL=1|Feather Fall")], ClosureRowKind::Base, None)]);
        assert_eq!(c.rules[0].id, "book:equipment:ring");
        assert_eq!(c.rules[0].label, "Ring of Feather Falling");
        assert!(c.rules[0].also.is_empty(), "the principal is the item: {:?}", c.rules[0].also);
        let spell = c.rules.iter().find(|r| r.id == "book:equipment:ring#spell0_feather_fall").unwrap_or_else(|| panic!("{:?}", c.rules.iter().map(|r| &r.id).collect::<Vec<_>>()));
        assert_eq!(spell.label, "Feather Fall");
        assert_eq!(spell.also, vec![(ValueRole::CasterLevel, SheetValue::Number(Expr::Const(1)))]);
    }

    /// A class feature that is one spell-like ability (the paladin's `SPELLS:Class|TIMES=ATWILL|
    /// CASTERLEVEL=...|Detect Evil,11+WIS`, `cr_abilities_class.lst`) keeps the spell on its own
    /// `#spell0_detect_evil` line with its caster level and DC, as an item does; the principal is
    /// the feature and carries no caster level. A gated spell keeps its gate on the principal too,
    /// so the feature is held when it was before.
    #[test]
    fn a_class_feature_with_one_spell_keeps_the_spell_on_its_own_line() {
        let index = index_of(vec![of_kind(record("book:class_feature:detect", "Detect Evil", "", "SpecialQuality"), "class_feature")]);
        let c = convert(&empty_tree(), &index, "book:class_feature:detect", vec![row(&[("SPELLS", "Class|TIMES=ATWILL|CASTERLEVEL=2|Detect Evil,11+WIS")], ClosureRowKind::Base, None)]);
        assert_eq!(c.rules[0].id, "book:class_feature:detect");
        assert!(c.rules[0].also.is_empty(), "the principal is the feature: {:?}", c.rules[0].also);
        let spell = c.rules.iter().find(|r| r.id == "book:class_feature:detect#spell0_detect_evil").unwrap_or_else(|| panic!("{:?}", c.rules.iter().map(|r| &r.id).collect::<Vec<_>>()));
        assert_eq!(spell.label, "Detect Evil");
        assert!(spell.also.iter().any(|(role, v)| *role == ValueRole::CasterLevel && *v == SheetValue::Number(Expr::Const(2))), "{:?}", spell.also);
        assert!(spell.also.iter().any(|(role, _)| *role == ValueRole::SaveDc), "{:?}", spell.also);

        let gated = convert(&empty_tree(), &index, "book:class_feature:detect", vec![row(&[("SPELLS", "Class|TIMES=ATWILL|CASTERLEVEL=2|Detect Evil|PREALIGN:LG")], ClosureRowKind::Base, None)]);
        assert_ne!(gated.rules[0].applies, Applies::Always, "{:?}", gated.rules[0]);
        assert_eq!(gated.rules[0].applies, gated.rules[1].applies);
    }

    /// `BONUS:SPELLCASTMULT|TYPE=Arcane;LEVEL=1|2` (Ring of Wizardry I, `cr_equip_magic_items.lst:414`):
    /// the doubling is declared on the item, `<type>|<level>|<multiplier>`, and the record does not
    /// degrade. A `SpellCell` line would be read as +2 slots, so none is written.
    #[test]
    fn a_spells_per_day_multiplier_is_declared_on_the_item() {
        let index = index_of(vec![of_kind(record("book:equipment:ring_w", "Ring of Wizardry I", "", "Ring"), "equipment")]);
        let c = convert(&empty_tree(), &index, "book:equipment:ring_w", vec![row(&[("BONUS", "SPELLCASTMULT|TYPE=Arcane;LEVEL=1|2")], ClosureRowKind::Base, None)]);
        assert!(c.degradations.is_empty() && c.refusals.is_empty(), "{:?} {:?}", c.degradations, c.refusals);
        assert!(c.rules[0].grants.contains(&Effect::FactDeclare { name: SPELL_CAST_MULTIPLIER_FACT.into(), value: "Arcane|1|2".into() }), "{:?}", c.rules[0].grants);
        assert!(!c.rules.iter().any(|r| matches!(r.target, Some(BonusTarget::SpellCell { .. }))), "{:?}", c.rules);
    }

    /// `BONUS:COMBAT|TOHIT.Ranged|1|TYPE=Competence` (Aspect of the Falcon, `apg_abilities.lst`)
    /// reaches ranged attacks only, and `TOHIT.Melee` melee attacks only; a bare `TOHIT` stays
    /// every attack.
    #[test]
    fn a_ranged_or_melee_attack_bonus_names_its_attack_kind() {
        let index = index_of(vec![record("book:ability:aspect", "Aspect", "Internal", "")]);
        for (target, want) in [
            ("TOHIT.Ranged", BonusTarget::WeaponAttack(WeaponRef::Ranged)),
            ("TOHIT.RANGED", BonusTarget::WeaponAttack(WeaponRef::Ranged)),
            ("TOHIT.Melee", BonusTarget::WeaponAttack(WeaponRef::Melee)),
            ("TOHIT.MELEE", BonusTarget::WeaponAttack(WeaponRef::Melee)),
            ("TOHIT", BonusTarget::Attack),
        ] {
            let c = convert(&empty_tree(), &index, "book:ability:aspect", vec![row(&[("BONUS", &format!("COMBAT|{target}|1|TYPE=Competence"))], ClosureRowKind::Base, None)]);
            let targets: Vec<&BonusTarget> = c.rules.iter().filter_map(|r| r.target.as_ref()).collect();
            assert_eq!(targets, [&want], "{target}");
        }
    }

    /// `KNOWNSPELLS:Summon Nature's Ally I|Summon Nature's Ally II` on the Hunter's class line
    /// (`acg_classes.lst:114`, "all the Summon Nature's Ally spells are automatically known in
    /// addition"): each named spell is a known spell of its level on the class's lists (its own and
    /// its `SPELLLIST` classes, read from the spell's `CLASSES`), from the class level its spell
    /// level is first cast at. It adds 0 to the count: the class's `KNOWN:` table already counts it
    /// (the Hunter's is the Bard's plus one at every spell level from 1st). `KNOWNSPELLS:LEVEL=n`
    /// (the whole list) adds no line; it is a fact (the test below).
    #[test]
    fn a_class_that_knows_named_spells_holds_each_without_adding_to_its_count() {
        let mut sna1 = of_kind(record("book:spell:sna1", "Summon Nature's Ally I", "", ""), "spell");
        sna1.shipped_tokens = Some(vec![("CLASSES".into(), "Druid,Ranger=1".into())]);
        let mut sna2 = of_kind(record("book:spell:sna2", "Summon Nature's Ally II", "", ""), "spell");
        sna2.shipped_tokens = Some(vec![("CLASSES".into(), "Druid,Ranger=2|Shaman=3".into())]);
        let index = index_of(vec![of_kind(record("book:class:hunter", "Hunter", "", ""), "class"), sna1, sna2]);
        let rows = vec![
            row(&[("CLASS", "Hunter"), ("KNOWNSPELLS", "Summon Nature's Ally I|Summon Nature's Ally II"), ("SPELLLIST", "2|Druid|Ranger")], ClosureRowKind::Base, None),
            row(&[("CAST", "4,2,0")], ClosureRowKind::LevelLine, Some(1)),
            row(&[("CAST", "4,2,0")], ClosureRowKind::LevelLine, Some(2)),
            row(&[("CAST", "4,3,0")], ClosureRowKind::LevelLine, Some(3)),
            row(&[("CAST", "4,3,1")], ClosureRowKind::LevelLine, Some(4)),
        ];
        let c = convert(&empty_tree(), &index, "book:class:hunter", rows);
        let known: Vec<(&BonusTarget, &SheetValue, &Applies)> = c.rules.iter().filter(|r| r.id.contains("#known_spell_")).map(|r| (r.target.as_ref().expect("a target"), &r.value, &r.applies)).collect();
        let gate = |n| Applies::Compare { lhs: Expr::ClassLevel("hunter".into()), op: Cmp::Gte, rhs: Expr::Const(n) };
        assert_eq!(
            known,
            [
                (&BonusTarget::SpellsKnown { class: "hunter".into(), level: 1 }, &SheetValue::Number(Expr::Const(0)), &gate(1)),
                (&BonusTarget::SpellsKnown { class: "hunter".into(), level: 2 }, &SheetValue::Number(Expr::Const(0)), &gate(4)),
            ],
            "{:?}",
            c.rules.iter().map(|r| &r.id).collect::<Vec<_>>()
        );
        let whole = convert(&empty_tree(), &index, "book:class:hunter", vec![row(&[("CLASS", "Hunter"), ("KNOWNSPELLS", "LEVEL=0|LEVEL=1")], ClosureRowKind::Base, None)]);
        assert!(!whole.rules.iter().any(|r| r.id.contains("#known_spell_")), "a whole-list KNOWNSPELLS adds no line");
    }

    /// `KNOWNSPELLS:LEVEL=n` with any spell level of 1 or more (the Cleric, `cr_classes.lst:59`; the
    /// Paladin, whose list starts at 1, `:170`) declares once that the class knows its whole list.
    /// `LEVEL=0` alone (the Magus and the Witch: every cantrip) and named spells do not.
    #[test]
    fn a_class_whose_known_spells_are_whole_spell_levels_knows_its_whole_list() {
        let index = index_of(vec![of_kind(record("book:class:cleric", "Cleric", "", ""), "class")]);
        let facts = |known: &[&str]| {
            let rows = known.iter().map(|v| row(&[("CLASS", "Cleric"), ("KNOWNSPELLS", v)], ClosureRowKind::Base, None)).collect();
            let c = convert(&empty_tree(), &index, "book:class:cleric", rows);
            c.rules.iter().flat_map(|r| &r.grants).filter(|e| **e == Effect::FactDeclare { name: KNOWS_WHOLE_LIST_FACT.into(), value: "true".into() }).count()
        };
        assert_eq!(facts(&["LEVEL=0|LEVEL=1|LEVEL=2"]), 1);
        assert_eq!(facts(&["LEVEL=1|LEVEL=2|LEVEL=3|LEVEL=4"]), 1);
        assert_eq!(facts(&["LEVEL=0|LEVEL=1", "LEVEL=2"]), 1, "a later row does not declare it twice");
        assert_eq!(facts(&["LEVEL=0"]), 0, "every cantrip is not the whole list");
        assert_eq!(facts(&["Summon Nature's Ally I"]), 0, "a named spell is not the whole list");
    }

    /// A special ability's own line carries its name (`Skilled`, `Rage`), as PCGen lists it; each
    /// further bonus keeps its words (`Skilled (Stealth)`). A record of another pool (a creature)
    /// keeps its first bonus's words on its first line.
    #[test]
    fn a_special_abilitys_own_line_carries_its_name_and_its_other_lines_their_words() {
        let bonuses = || vec![row(&[("BONUS", "SKILL|Bluff|2|TYPE=Racial"), ("BONUS", "SKILL|Stealth|2|TYPE=Racial")], ClosureRowKind::Base, None)];
        let index = index_of(vec![record("book:race_trait:skilled", "Skilled", "Special Ability", ""), record("book:monster:wolf", "Wolf", "", "")]);
        let labels = |c: &Converted| c.rules.iter().map(|r| r.label.clone()).collect::<Vec<_>>();
        let skilled = convert(&empty_tree(), &index, "book:race_trait:skilled", bonuses());
        assert_eq!(labels(&skilled), ["Skilled", "Skilled (Stealth)"]);
        let wolf = convert(&empty_tree(), &index, "book:monster:wolf", bonuses());
        assert_eq!(labels(&wolf), ["Wolf (Bluff)", "Wolf (Stealth)"]);
    }
}

/// The regenerated Pathfinder package (`sheet_rule_convert --write`,
/// kept fresh by `--check`) carries the rows `token_lowering_tests` lower, on the records the
/// difference table names.
#[cfg(test)]
mod token_lowering_package_tests {
    use super::{GRANTED_RULE_OPTION_FACT, SPELL_STAT_FACT};
    use codex::rules_core::sheet_rule::{BonusTarget, Effect, Expr, Granter, SheetRule, SheetValue};

    fn rules(rel: &str) -> Vec<SheetRule> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sheet_rules").join(rel);
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).expect("parses")
    }

    fn targeted<'a>(rules: &'a [SheetRule], target: &BonusTarget) -> Vec<&'a SheetRule> {
        rules.iter().filter(|r| r.target.as_ref() == Some(target)).collect()
    }

    #[test]
    fn a_class_knows_its_automatic_power_without_counting_it() {
        let psion = rules("ultimate_psionics/class/psion.json");
        let line = psion.iter().find(|r| r.id.ends_with("#known_spell_detect_psionics")).expect("the psion knows Detect Psionics");
        assert_eq!(line.target, Some(BonusTarget::SpellsKnown { class: "psion".into(), level: 0 }));
        assert_eq!(line.value, SheetValue::Number(Expr::Const(0)), "it adds nothing to the known count");
    }

    /// `um_abilities_class.lst:8`: `Domains.MOD` adds `BONUS:ABILITYPOOL|Domain Alternative ~ Inquisition|...|PRECLASS:1,Cleric=1`.
    /// That gate is the pool line's; the inquisitor holds Domains without a cleric level.
    #[test]
    fn a_special_ability_is_held_without_its_one_bonus_lines_gate() {
        let domains = rules("core_rulebook/class_feature/domains.json");
        assert_eq!(domains[0].applies, codex::rules_core::sheet_rule::Applies::Always, "the principal is the ability: {:?}", domains[0].applies);
        let pool = targeted(&domains, &BonusTarget::Pool("domain_alternative_inquisition".into()));
        assert_eq!(pool.len(), 1, "{domains:?}");
        assert!(pool[0].id.starts_with("core_rulebook:class_feature:domains#"), "the gated pool line is a sibling: {}", pool[0].id);
        assert!(format!("{:?}", pool[0].applies).contains("ClassLevel(\"cleric\")"), "the pool line keeps its gate: {:?}", pool[0].applies);
    }

    #[test]
    fn a_bonus_with_a_glued_special_property_keeps_its_bonus_type() {
        let rosewood = rules("adventurers_armory/equipment/rosewood.json");
        let types: Vec<&str> = rosewood.iter().filter_map(|r| r.bonus_type.as_ref()).map(|t| t.name.as_str()).collect();
        assert_eq!(types, ["Armor"], "Rosewood's +2 is an armour bonus");
    }

    #[test]
    fn an_organized_play_mod_row_does_not_reach_the_class_feature_it_modifies() {
        let brew = rules("advanced_players_guide/class_feature/alchemist_brew_potion.json");
        assert!(!brew.iter().flat_map(|r| &r.grants).any(|e| matches!(e, Effect::Revokes(_))), "Brew Potion keeps the feat");
        let bombs = rules("advanced_players_guide/feat/extra_bombs.json");
        assert!(
            !bombs.iter().flat_map(|r| &r.granted_by).any(|g| matches!(&g.by, Granter::Rule(id) if id.contains("brew_potion"))),
            "Extra Bombs is no alchemist grant"
        );
    }

    #[test]
    fn the_bow_aspect_grants_improved_critical_for_each_bow_it_names() {
        let aspect = rules("advanced_players_guide/ability/spell_aspect_of_the_falcon.json");
        let targets: Vec<String> = aspect
            .iter()
            .flat_map(|r| &r.grants)
            .filter_map(|e| match e {
                Effect::FactDeclare { name, value } if name == GRANTED_RULE_OPTION_FACT => value.strip_prefix("core_rulebook:feat:improved_critical|").map(str::to_string),
                _ => None,
            })
            .collect();
        for bow in ["Longbow", "Crossbow (Hand)", "Crossbow (Heavy)", "Crossbow (Light)"] {
            assert!(targets.iter().any(|t| t == bow), "{bow}: {targets:?}");
        }
        let feat = rules("core_rulebook/feat/improved_critical.json");
        assert!(feat[0].granted_by.iter().any(|g| g.by == Granter::Rule("advanced_players_guide:ability:spell_aspect_of_the_falcon".into())), "{:?}", feat[0].granted_by);
    }

    #[test]
    fn celestial_armor_carries_its_plus_three_armour_enhancement() {
        let armour = rules("core_rulebook/equipment/celestial_armor.json");
        let ac = targeted(&armour, &BonusTarget::Ac);
        assert_eq!(ac.iter().map(|r| (r.bonus_type.as_ref().map(|t| t.name.as_str()), &r.value)).collect::<Vec<_>>(), [(Some("ArmorEnhancement"), &SheetValue::Number(Expr::Const(3)))]);
    }

    #[test]
    fn fast_movement_and_psionic_body_are_bonus_rows() {
        let fast = rules("core_rulebook/class_feature/barbarian_fast_movement.json");
        let speed = targeted(&fast, &BonusTarget::Speed("Walk".into()));
        assert_eq!(speed.iter().map(|r| &r.value).collect::<Vec<_>>(), [&SheetValue::Number(Expr::Const(10))]);
        let body = rules("ultimate_psionics/feat/psionic_body.json");
        let hp = targeted(&body, &BonusTarget::Hp);
        assert_eq!(hp.len(), 1, "{body:?}");
        assert!(format!("{:?}", hp[0].value).contains("HeldCount { pool: \"feat\", filter: Tag(\"Psionic\") }"), "{:?}", hp[0].value);
    }

    /// Sorcerer, `cr_classes.lst:246` on: `1 CAST:0,3 KNOWN:4,2` ... `4 CAST:0,6,3`; Cleric `SPELLSTAT:WIS`.
    #[test]
    fn a_pathfinder_class_carries_its_spell_table_and_casting_ability() {
        let sorcerer = rules("core_rulebook/class/sorcerer.json");
        let cell = |level| targeted(&sorcerer, &BonusTarget::SpellCell { class: "sorcerer".into(), level });
        assert!(cell(0).is_empty(), "the 0-level column is 0 at every level: no per-day row");
        assert!(format!("{:?}", cell(1)[0].value).starts_with("Number(Sum([Const(3)"), "{:?}", cell(1)[0].value);
        assert!(format!("{:?}", cell(2)[0].applies).contains("Const(4)"), "2nd-level spells from sorcerer 4: {:?}", cell(2)[0].applies);
        for level in 0..=9 {
            assert_eq!(targeted(&sorcerer, &BonusTarget::SpellsKnown { class: "sorcerer".into(), level }).len(), 1, "known level {level}");
        }
        let cleric = rules("core_rulebook/class/cleric.json");
        assert!(cleric.iter().flat_map(|r| &r.grants).any(|e| *e == Effect::FactDeclare { name: SPELL_STAT_FACT.into(), value: "Wis".into() }));
    }
}

#[cfg(test)]
mod hit_dice_band_tests {
    use super::hit_dice_band;
    use codex::rules_core::sheet_rule::{Applies, Cmp, Expr};

    fn at_least(n: i32) -> Applies {
        Applies::Compare { lhs: Expr::HitDice, op: Cmp::Gte, rhs: Expr::Const(n) }
    }

    /// `HD:30+:TEMPLATE:Great Wyrm` (`ce_templates.lst:956`) grants from 30 hit dice up, with no
    /// upper bound; it must not read as 0..99, which granted the band at every hit die.
    #[test]
    fn an_open_hit_dice_band_grants_from_its_floor_up() {
        assert_eq!(hit_dice_band("30+"), at_least(30));
    }

    #[test]
    fn a_closed_hit_dice_band_keeps_both_bounds() {
        let want = Applies::all(vec![at_least(1), Applies::Compare { lhs: Expr::HitDice, op: Cmp::Lte, rhs: Expr::Const(3) }]);
        assert_eq!(hit_dice_band("1-3"), want);
    }
}

#[cfg(test)]
mod cited_rows_tests {
    use super::super::closure::ClosureRow;
    use super::*;

    fn row(cite: &str, kind: ClosureRowKind) -> ClosureRow {
        ClosureRow { cite: cite.into(), row: None, tokens: Vec::new(), kind, level_gate: None }
    }

    /// A record converted from a `.MOD` row reads its plain row first, but is cited by its own row
    /// first: readers join a corpus record to its rules on `closure_rows[0]`.
    #[test]
    fn a_record_is_cited_by_its_own_row_first() {
        let mut record = ability_type_selector_tests::record("b:ability:racial_traits_goblin", "Racial Traits ~ Goblin", "", "");
        record.rel_path = "goblin_abilities_globalvar.lst".into();
        record.line = 10;
        let closure = Closure {
            rows: vec![row("goblin_abilities_race.lst:10", ClosureRowKind::Base), row("goblin_abilities_globalvar.lst:10", ClosureRowKind::Mod), row("goblin_abilities_globalvar.lst:11", ClosureRowKind::Mod)],
            ..Closure::default()
        };
        assert_eq!(cited_rows(&closure, &record), ["goblin_abilities_globalvar.lst:10", "goblin_abilities_race.lst:10", "goblin_abilities_globalvar.lst:11"]);
        // A record cited by its own row already keeps its order, its own row repeated as a `.MOD` row too.
        let own_first = Closure { rows: vec![row("goblin_abilities_globalvar.lst:10", ClosureRowKind::Base), row("goblin_abilities_globalvar.lst:10", ClosureRowKind::Mod)], ..Closure::default() };
        assert_eq!(cited_rows(&own_first, &record), ["goblin_abilities_globalvar.lst:10", "goblin_abilities_globalvar.lst:10"]);
    }
}

/// A record whose own row declares its name Product Identity (`NAMEISPI:YES`) ships under its
/// neutral name: the label is the corpus's neutral key where the record has one, else the same
/// name built from the row's coordinates; never the PCGen name, and never its `OUTPUTNAME`.
/// Its own row's `NAMEISPI` and the corpus's `pi_field` both count.
#[cfg(test)]
mod declared_pi_name_label_tests {
    use super::ability_type_selector_tests::{empty_tree, index_of, record};
    use super::super::closure::ClosureRow;
    use super::*;

    fn convert_own_row(r: RecordRef, tokens: &[(&str, &str)], kind: ClosureRowKind) -> SheetRule {
        let index = index_of(vec![r.clone()]);
        let closure = Closure {
            rows: vec![ClosureRow {
                cite: format!("{}:{}", r.rel_path, r.line),
                row: None,
                tokens: tokens.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
                kind,
                level_gate: None,
            }],
            ..Closure::default()
        };
        convert_record(&empty_tree(), &index, &r, &closure).rules.into_iter().next().expect("principal rule")
    }

    fn spell(name: &str, key: &str) -> RecordRef {
        let mut r = record("haunted_heroes_handbook:spell:x", name, "", "");
        r.book = "haunted_heroes_handbook".into();
        r.kind = "spell".into();
        r.key = key.into();
        r.rel_path = "pathfinder/paizo/player_companion/haunted_heroes_handbook/hhh_spells.lst".into();
        r.line = 11;
        r
    }

    const NEUTRAL: &str = "Codex-Named Unit (spell_haunted_heroes_handbook_hhh_spells_lst_11)";

    #[test]
    fn a_name_declared_product_identity_on_the_own_row_labels_the_rule_by_its_neutral_name() {
        // No corpus record: the inventory's name is the PCGen name.
        let rule = convert_own_row(spell("Source Name", "Source Name"), &[("NAMEISPI", "YES")], ClosureRowKind::Base);
        assert_eq!(rule.label, NEUTRAL);
        // A corpus record that ships the neutral key but no `data.name`.
        let rule = convert_own_row(spell("Source Name", NEUTRAL), &[("NAMEISPI", "YES")], ClosureRowKind::Base);
        assert_eq!(rule.label, NEUTRAL);
        // The corpus says the name is product identity even when the shipped tokens do not.
        let mut r = spell("Source Name", "Source Name");
        r.pi_fields = vec!["name".into()];
        assert_eq!(convert_own_row(r, &[], ClosureRowKind::Base).label, NEUTRAL);
        // `OUTPUTNAME` does not bring a printed name back.
        let rule = convert_own_row(spell("Source Name", "Source Name"), &[("NAMEISPI", "YES"), ("OUTPUTNAME", "Other Name")], ClosureRowKind::Base);
        assert_eq!(rule.label, NEUTRAL);
    }

    #[test]
    fn a_name_not_declared_product_identity_keeps_its_name() {
        assert_eq!(convert_own_row(spell("Source Name", "Source Name"), &[("NAMEISPI", "NO")], ClosureRowKind::Base).label, "Source Name");
        assert_eq!(convert_own_row(spell("Source Name", "Source Name"), &[], ClosureRowKind::Base).label, "Source Name");
    }

    /// A `.MOD` row that declares the name (`Legendsbane.MOD ... NAMEISPI:YES`, `ma_equip.lst:151`)
    /// makes it product identity as PCGen reads the object.
    #[test]
    fn a_mod_row_declaring_the_name_product_identity_renames_the_record() {
        assert_eq!(convert_own_row(spell("Source Name", "Source Name"), &[("NAMEISPI", "YES")], ClosureRowKind::Mod).label, NEUTRAL);
    }
}

#[cfg(test)]
mod grit_limit_minimum_tests {
    use super::ability_type_selector_tests::{empty_tree, index_of, record};
    use super::super::closure::ClosureRow;
    use super::*;
    use codex::rules_core::sheet_rule::{render_sheet, CharacterFacts, HeldSeed, SheetLineValue, SheetRulePackage, VarTable};

    /// The grit limit is the ability modifier with a minimum of 1, as the points are; a flat
    /// bonus (the favored class quarter, a feat's +2) is added after the minimum. A made-up grit
    /// record with the pinned data's two tokens: a Wisdom modifier of 0 gives a limit of 1, and
    /// one of 3 gives 3.
    #[test]
    fn the_converted_grit_limit_is_the_wisdom_modifier_with_a_minimum_of_one() {
        let grit = record("book:class_feature:grit", "Gunslinger ~ Grit", "Special Ability", "");
        let index = index_of(vec![grit.clone()]);
        let closure = Closure {
            rows: vec![ClosureRow {
                cite: "book/abilities.lst:1".into(),
                row: None,
                tokens: [("BONUS", "VAR|GunslingerGritLimit|WIS"), ("BONUS", "VAR|GritLimit|GunslingerGritLimit"), ("BONUS", "VAR|GritLimit|2")]
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                kind: ClosureRowKind::Base,
                level_gate: None,
            }],
            ..Closure::default()
        };
        // The pinned data declares both variables (`DEFINE:GunslingerGritLimit|0`, `DEFINE:GritLimit|0`).
        let mut tree = empty_tree();
        for name in ["GUNSLINGERGRITLIMIT", "GRITLIMIT"] {
            tree.define_index.insert(name.into(), vec![super::super::closure::RowRef { file: 0, line: 1 }]);
        }
        let converted = convert_record(&tree, &index, &grit, &closure);
        let mut package = SheetRulePackage::new();
        let mut principal = converted.rules.first().expect("principal rule").clone();
        principal.id = grit.id.clone();
        package.insert_rule(principal);
        let mut tables: BTreeMap<VarId, VarTable> = BTreeMap::new();
        for (id, _, contribution) in &converted.var_contribs {
            tables
                .entry(id.clone())
                .or_insert_with(|| serde_json::from_value(serde_json::json!({"var": id, "declared_by": [grit.id], "provenance": {}, "contributions": []})).unwrap())
                .contributions
                .push(contribution.clone());
        }
        for table in tables.into_values() {
            package.insert_var(table);
        }
        let line: SheetRule = serde_json::from_value(serde_json::json!({
            "id": "book:class_feature:limit_line", "label": "limit", "value": {"Number": {"Var": codex::rules_core::sheet_rule::var_id("GritLimit")}},
            "applies": "Always", "print": true, "pool": "special_ability", "subject": "Character", "repeatable": false,
            "granted_by": [{"by": {"Rule": grit.id}, "when": "Always"}],
            "provenance": {"book": "book", "kind": "class_feature", "closure_rows": [], "oracle_pin": "", "converter_version": ""}
        }))
        .unwrap();
        package.insert_rule(line);
        package.finish();
        let limit = |wisdom_mod: i64| {
            let mut facts = CharacterFacts { level: 1, ..Default::default() };
            facts.ability_mods[4] = wisdom_mod;
            let seed = HeldSeed { rule_ids: vec![grit.id.clone()], ..Default::default() };
            render_sheet(&package, &seed, &facts).into_iter().find(|l| l.id == "book:class_feature:limit_line").map(|l| l.value)
        };
        assert_eq!(limit(0), Some(SheetLineValue::Resolved(1 + 2)), "a Wisdom modifier of 0: the minimum 1, then the flat +2");
        assert_eq!(limit(-1), Some(SheetLineValue::Resolved(1 + 2)), "a Wisdom modifier of -1");
        assert_eq!(limit(3), Some(SheetLineValue::Resolved(3 + 2)), "a Wisdom modifier of 3");
    }

    /// The sleuth's luck, with the correction rows read into the tree: the luck record takes the
    /// shared-pool tag, and its points print on a display rule it grants while fewer than two of
    /// the shared pools are held.
    #[test]
    fn the_luck_record_grants_its_points_line_with_a_minimum_of_one() {
        let mut luck = record("book:class_feature:luck", "Sleuth ~ Sleuth's Luck", "Special Ability", "");
        luck.line = 1;
        let mut tree = super::super::closure::tests::tree_from_lines(vec![("book/abilities.lst", vec!["Sleuth's Luck\tKEY:Sleuth ~ Sleuth's Luck\tCATEGORY:Special Ability\tTYPE:SpecialQuality"])]);
        tree.files.push(super::super::closure::correction_file());
        tree.build_indexes();
        let closure = tree.closure(&luck.rel_path, 1, None, &luck.category, &luck.key, None);
        let converted = convert_record(&tree, &index_of(vec![luck.clone()]), &luck, &closure);
        assert!(converted.defects.is_empty(), "{:?}", converted.defects);
        let [principal, points] = converted.rules.as_slice() else { panic!("the record and its points line: {:?}", converted.rules) };
        assert_eq!(principal.tags, ["SpecialQuality", "GritShared"]);
        assert!(principal.also.is_empty(), "the record's own line prints no points");
        assert_eq!((points.id.as_str(), points.label.as_str(), points.tags.len()), ("book:class_feature:display_luck_points", "Luck", 0));
        let shared = Applies::Holds { what: Holdable::RuleTag { pool: "special_ability".into(), tag: "GritShared".into() }, count: 2 };
        assert_eq!(points.granted_by, [Grant { by: Granter::Rule(luck.id.clone()), when: Applies::Not(Box::new(shared)) }]);
        let var = codex::rules_core::sheet_rule::var_id("LuckPoints");
        assert_eq!(points.also, [(ValueRole::Uses { period: "points".into() }, SheetValue::Number(Expr::Var(var.clone())))]);
        let [(id, _, contribution)] = converted.var_contribs.as_slice() else { panic!("one contribution: {:?}", converted.var_contribs) };
        assert_eq!((id, &contribution.expr), (&var, &Expr::max(Expr::Const(1), Expr::AbilityMod(codex::rules_core::sheet_rule::Ability::Cha))));
    }
}
