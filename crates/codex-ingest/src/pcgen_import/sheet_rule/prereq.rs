//! The PREREQ rows: `PRE<kind>:...` and `!PRE<kind>:...` -> our two-valued `Applies` (plus
//! `Situational`, `SYNTHESIS.md` C9). Each arm cites the mapping-table row it transcribes.

use super::ctx::{split_top_level, RecordCtx, RuleLookup};
use super::formula::{ability, cmp_expr, convert_formula, integer_literal};
use codex::rules_core::game_system::GameSystem;
use codex::rules_core::sheet_rule::{Applies, Cmp, DeityRef, Expr, HeldFilter, Holdable, ProfRef, RuleId, SpellKind};

/// `F/D/T/S/M/L/H/G/C` -> 0..8.
pub fn size_rank(code: &str) -> Option<i32> {
    match code.trim().to_ascii_uppercase().as_str() {
        "F" | "FINE" => Some(0),
        "D" | "DIMINUTIVE" => Some(1),
        "T" | "TINY" => Some(2),
        "S" | "SMALL" => Some(3),
        "M" | "MEDIUM" => Some(4),
        "L" | "LARGE" => Some(5),
        "H" | "HUGE" => Some(6),
        "G" | "GARGANTUAN" => Some(7),
        "C" | "COLOSSAL" => Some(8),
        _ => None,
    }
}

fn count_prefix(body: &str) -> (u8, Vec<String>) {
    let parts = split_top_level(body, ',');
    let mut it = parts.into_iter();
    let first = it.next().unwrap_or_default();
    match first.trim().parse::<u8>() {
        Ok(n) => (n, it.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()),
        Err(_) => (1, std::iter::once(first).chain(it).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()),
    }
}

/// `n` of the listed items. A count above the number of items asks for every one of them: PCGen counts each item
/// once, so the row's number is an error no character can meet (`PREABILITY:3,CATEGORY=FEAT,Combat Expertise`,
/// Kobold Style).
fn at_least(n: u8, of: Vec<Applies>) -> Applies {
    match of.len() {
        0 => Applies::Never,
        1 => of.into_iter().next().unwrap(),
        len => Applies::AtLeast { n: n.min(u8::try_from(len).unwrap_or(u8::MAX)), of },
    }
}

/// `PREABILITY` bodies the pinned data misspells, each read as the one its record means: two names with no comma
/// between them (`ui_abilities_class.lst:865`, `wmh_feats.lst:53`), and `Smite Evil`, which is no record's key and
/// resolved to one archetype's smite (`isg_abilities_feat.lst:73`; other rows ask for the type).
const MISSPELT_ABILITY_LISTS: [(&str, &str); 3] = [
    (
        "2,CATEGORY=Special Ability,Rogue Talent ~ Minor MagicPhantom Thief ~ Broad Education",
        "2,CATEGORY=Special Ability,Rogue Talent ~ Minor Magic,Phantom Thief ~ Broad Education",
    ),
    (
        "3,CATEGORY=FEAT,Spear Dancing Style,Two-Weapon Fighting Weapon Finesse",
        "3,CATEGORY=FEAT,Spear Dancing Style,Two-Weapon Fighting,Weapon Finesse",
    ),
    ("2,CATEGORY=Special Ability,Smite Evil", "1,CATEGORY=Special Ability,TYPE.Smite Evil"),
];

/// A `Holds { RuleTag { pool, tag }, count }` term with the excluded rules that the tag count
/// would otherwise include (same pool, carrying the tag -- read from the excluded record's own
/// accumulated facets) subtracted: `HeldCount(pool, tag) - Σ HeldCount(excluded) >= count`. Any
/// other term, or an exclusion the tag count never includes, is left unchanged.
fn exclude_from_tag_count(ctx: &RecordCtx, term: Applies, excluded: &[RuleId]) -> Applies {
    let Applies::Holds { what: Holdable::RuleTag { pool, tag }, count } = &term else { return term };
    let subtract: Vec<Expr> = excluded
        .iter()
        .filter(|id| {
            ctx.index.facets.get(*id).is_some_and(|(cat, tags)| {
                super::ctx::slug(cat) == *pool && tags.iter().any(|t| t.eq_ignore_ascii_case(tag))
            })
        })
        .map(|id| Expr::Mul(Box::new(Expr::Const(-1)), Box::new(Expr::HeldCount { pool: String::new(), filter: HeldFilter::Rule(id.clone()) })))
        .collect();
    if subtract.is_empty() {
        return term;
    }
    let mut sum = vec![Expr::HeldCount { pool: pool.clone(), filter: HeldFilter::Tag(tag.clone()) }];
    sum.extend(subtract);
    Applies::Compare { lhs: Expr::Sum(sum), op: Cmp::Gte, rhs: Expr::Const(i32::from(*count)) }
}

/// `PRETEXT:<words>`: the words print as a situational requirement. SD-36 F1c-3: some oracle rows
/// write the requirement in PRE syntax inside the text (`iswg_classes.lst:7`, Harrower:
/// `PRETEXT:PRESPELLSCHOOL:3,Divination=0; PRESPELLTYPE:1,Arcane=3,Divine=3`) -- those parts are
/// converted as the PRE tokens they are (all of them required), never printed as source syntax. A
/// part that does not convert prints codex-neutral words instead of the token.
fn pretext(ctx: &mut RecordCtx, body: &str) -> Applies {
    let parts: Vec<&str> = body.split(';').map(str::trim).filter(|p| !p.is_empty()).collect();
    let is_pre = |p: &str| {
        let head = p.trim_start_matches('!').split(':').next().unwrap_or("");
        head.len() > 3 && head.starts_with("PRE") && head[3..].chars().all(|c| c.is_ascii_uppercase())
    };
    if parts.is_empty() || !parts.iter().all(|p| is_pre(p)) {
        return situational(body.trim());
    }
    let terms: Vec<Applies> = parts
        .into_iter()
        .map(|p| convert_pre_token(ctx, p).unwrap_or_else(|_| situational("a further requirement the source states only in rule syntax")))
        .collect();
    Applies::all(terms)
}

/// How many copies of the record being converted the character holds.
fn copies_held(ctx: &RecordCtx) -> Expr {
    Expr::HeldCount { pool: String::new(), filter: HeldFilter::Rule(ctx.record.id.clone()) }
}

fn holds(what: Holdable) -> Applies {
    Applies::Holds { what, count: 1 }
}

fn situational(text: &str) -> Applies {
    Applies::Situational { text: text.to_string() }
}

/// The item phrase behind an equipped-item census operand, or `None` when the operand is
/// something else. `"heavy armor"`, `"shield"`, `"medium armor"` -- never the operand's own
/// text.
///
/// The source format writes "how many pieces of this kind of gear is the character wearing"
/// as a variable holding an item census. The sheet holds no equipment census, and the formula
/// side refuses the operand outright (`formula.rs`, `FORMULA:var(COUNT)`) -- which used to
/// take the whole gate, and with it the whole row the gate sat on, down with it. Under the
/// sheet rule a term nobody can settle is printed as words, not refused (`decisions.md §1`
/// form 3, and §15 R2's RULED shape: omit what cannot be converted, print the remainder,
/// never refuse forever), so this reads the census's own subject out of the operand and hands
/// it to the per-type word templates `PREARMORTYPE` and `PREEQUIP` below already use.
fn equipped_census_phrase(operand: &str) -> Option<String> {
    let inner = operand
        .trim()
        .strip_prefix("var(")?
        .strip_suffix(')')?
        .trim()
        .trim_matches('"')
        .trim();
    let body = inner.strip_prefix("COUNT[")?.strip_suffix(']')?;
    let mut parts = body.split('.');
    if !parts.next()?.eq_ignore_ascii_case("EQTYPE") {
        return None;
    }
    let base = parts.next()?.to_ascii_lowercase();
    if base.is_empty() {
        return None;
    }
    let mut qualifiers: Vec<String> = Vec::new();
    let mut take_next = false;
    for part in parts {
        if part.eq_ignore_ascii_case("IS") {
            take_next = true;
            continue;
        }
        if part.eq_ignore_ascii_case("EQUIPPED") || part.eq_ignore_ascii_case("NOT") {
            take_next = false;
            continue;
        }
        if take_next {
            qualifiers.push(part.to_ascii_lowercase());
            take_next = false;
        } else {
            // An unrecognised selector: the phrase would be a guess. Refuse rather than
            // describe the wrong gear.
            return None;
        }
    }
    qualifiers.push(base);
    Some(qualifiers.join(" "))
}

/// The words for `<equipped census of `phrase`> <op> <n>`. `None` when the right-hand side is
/// not a settled number, in which case the caller falls through to its ordinary refusal.
fn equipped_census_words(op: Cmp, phrase: &str, rhs: &Expr) -> Option<Applies> {
    let Expr::Const(n) = rhs else { return None };
    let n = *n;
    Some(situational(&match (op, n) {
        (Cmp::Lt, 1) | (Cmp::Lte, 0) | (Cmp::Eq, 0) => format!("while wearing no {phrase}"),
        (Cmp::Gte, 1) | (Cmp::Gt, 0) | (Cmp::Ne, 0) => format!("while wearing {phrase}"),
        (Cmp::Lt, _) => format!("while wearing fewer than {n} {phrase}"),
        (Cmp::Lte, _) => format!("while wearing at most {n} {phrase}"),
        (Cmp::Gte, _) => format!("while wearing at least {n} {phrase}"),
        (Cmp::Gt, _) => format!("while wearing more than {n} {phrase}"),
        (Cmp::Eq, _) => format!("while wearing exactly {n} {phrase}"),
        (Cmp::Ne, _) => format!("while not wearing exactly {n} {phrase}"),
    }))
}

/// The words for `<load> <op> <n>`, PCGen's load numbered light 0, medium 1, heavy 2, overloaded 3.
/// `None` for a set of loads these words do not name.
fn load_words(op: Cmp, n: i32) -> Option<Applies> {
    let allowed: Vec<i32> = (0..=3)
        .filter(|l| match op {
            Cmp::Eq => *l == n,
            Cmp::Ne => *l != n,
            Cmp::Lt => *l < n,
            Cmp::Lte => *l <= n,
            Cmp::Gt => *l > n,
            Cmp::Gte => *l >= n,
        })
        .collect();
    let words = match allowed.as_slice() {
        [0] => "while carrying a light load",
        [0, 1] => "while carrying no more than a medium load",
        [0, 1, 2] => "while carrying no more than a heavy load",
        [1] => "while carrying a medium load",
        [2] => "while carrying a heavy load",
        _ => return None,
    };
    Some(situational(words))
}

/// A gate as a 0/1 `Expr` for folding into an addend (row 19 / C17); `None` when the gate
/// reads a held-set fact the arithmetic cannot express.
pub fn applies_as_01(a: &Applies) -> Option<Expr> {
    Some(match a {
        Applies::Always => Expr::Const(1),
        Applies::Never => Expr::Const(0),
        Applies::Compare { lhs, op, rhs } => cmp_expr(*op, lhs.clone(), rhs.clone()),
        Applies::All(v) => {
            let mut acc = Expr::Const(1);
            for x in v {
                acc = Expr::min(acc, applies_as_01(x)?);
            }
            acc
        }
        Applies::AtLeast { n, of } => {
            let mut terms = Vec::new();
            for x in of {
                terms.push(applies_as_01(x)?);
            }
            cmp_expr(Cmp::Gte, Expr::sum(terms), Expr::Const(*n as i32))
        }
        Applies::Not(x) => Expr::sum(vec![Expr::Const(1), Expr::neg(applies_as_01(x)?)]),
        _ => return None,
    })
}

/// Convert one `PRE...` / `!PRE...` token (`KIND:body`) to `Applies`, or refuse.
pub fn convert_pre_token(ctx: &mut RecordCtx, token: &str) -> Result<Applies, String> {
    let t = token.trim();
    if let Some(rest) = t.strip_prefix('!') {
        // Row `!PRE* (all negated forms)`: Not(<the positive conversion>).
        let inner = convert_pre_token(ctx, rest)?;
        return Ok(match inner {
            Applies::Always => Applies::Never,
            Applies::Never => Applies::Always,
            Applies::Situational { .. } => inner,
            // A limit on the record's own copies reads "held below 3", not "not ... held at least 3".
            Applies::Compare { lhs, op: Cmp::Gte, rhs } if lhs == copies_held(ctx) => Applies::Compare { lhs, op: Cmp::Lt, rhs },
            other => Applies::Not(Box::new(other)),
        });
    }
    // SD-35 AT-35-E4-001, row `[redacted PI] token`. A PREMULT body whose nested sub-token is
    // redacted whole (no `<HEAD>:<body>` left to split): `decisions.md` §15 R2 (RULED) omits
    // the withheld requirement and prints the codex-neutral words, never refuses. The
    // top-level path already did this; this nested one degraded the record instead.
    if t.trim().starts_with("[redacted") {
        ctx.pi_declared.push("PRE".to_string());
        return Ok(situational("requirement withheld"));
    }
    let (kind, body) = match t.split_once(':') {
        Some((k, b)) => (k.trim(), b.trim()),
        None => return Err(format!("unmapped:{t}")),
    };
    if body.contains("[redacted PI]") && !matches!(kind, "PREMULT") {
        // C20: a redacted gate prints "requirement withheld".
        ctx.pi_declared.push(kind.to_string());
        return Ok(situational("requirement withheld"));
    }
    convert_pre(ctx, kind, body)
}

fn convert_pre(ctx: &mut RecordCtx, kind: &str, body: &str) -> Result<Applies, String> {
    Ok(match kind {
        // Row PREMULT: AtLeast{N, [sub-clauses]}.
        "PREMULT" => {
            let (n, items) = count_prefix(body);
            let mut of = Vec::new();
            for item in items {
                let inner = item.trim().trim_start_matches('[').trim_end_matches(']');
                of.push(convert_pre_token(ctx, inner)?);
            }
            at_least(n, of)
        }
        // Rows PREVAR*: Compare{resolve(name), op, value}; several pairs are all required.
        "PREVARGTEQ" | "PREVARGT" | "PREVARLT" | "PREVARLTEQ" | "PREVAREQ" | "PREVARNEQ" => {
            let op = match kind {
                "PREVARGTEQ" => Cmp::Gte,
                "PREVARGT" => Cmp::Gt,
                "PREVARLT" => Cmp::Lt,
                "PREVARLTEQ" => Cmp::Lte,
                "PREVAREQ" => Cmp::Eq,
                _ => Cmp::Ne,
            };
            let parts = split_top_level(body, ',');
            if !parts.len().is_multiple_of(2) {
                return Err(format!("{kind} (odd operand count)"));
            }
            let mut terms = Vec::new();
            for pair in parts.chunks(2) {
                // The character's load the sheet does not hold: print the gate's words
                // (Fast Movement, `PREVARLT:ENCUMBERANCE,2,...`, `cr_abilities_class.lst:420`).
                if matches!(pair[0].trim().to_ascii_uppercase().as_str(), "ENCUMBERANCE" | "ENCUMBRANCE")
                    && let Some(words) = integer_literal(pair[1].trim()).and_then(|n| load_words(op, n))
                {
                    terms.push(words);
                    continue;
                }
                // An equipped-item census the sheet does not hold: print the gate's words
                // rather than refuse the row it sits on (`equipped_census_phrase`).
                if let Some(phrase) = equipped_census_phrase(pair[0].trim())
                    && let Ok(rhs) = convert_formula(ctx, pair[1].trim())
                    && let Some(words) = equipped_census_words(op, &phrase, &rhs)
                {
                    terms.push(words);
                    continue;
                }
                let lhs = convert_formula(ctx, pair[0].trim())?;
                let rhs = convert_formula(ctx, pair[1].trim())?;
                if let (Expr::Const(a), Expr::Const(b)) = (&lhs, &rhs) {
                    // Both sides settled at convert time (a DEFINE-only flag against a literal):
                    // the gate is decided now, never printed.
                    let pass = match op {
                        Cmp::Gte => a >= b,
                        Cmp::Gt => a > b,
                        Cmp::Lt => a < b,
                        Cmp::Lte => a <= b,
                        Cmp::Eq => a == b,
                        Cmp::Ne => a != b,
                    };
                    terms.push(if pass { Applies::Always } else { Applies::Never });
                    continue;
                }
                terms.push(Applies::Compare { lhs, op, rhs });
            }
            Applies::all(terms)
        }
        // Row PREABILITY: AtLeast{N, Holds{Rule|RuleTag}}.
        "PREABILITY" => {
            let body = MISSPELT_ABILITY_LISTS.iter().find(|(wrong, _)| *wrong == body).map_or(body, |(_, right)| *right);
            let (n, items) = count_prefix(body);
            let mut category = String::new();
            let mut names_itself = false;
            let mut of = Vec::new();
            let mut excluded: Vec<RuleId> = Vec::new();
            for item in items {
                if item == "CHECKMULT" {
                    continue;
                }
                if let Some(c) = item.strip_prefix("CATEGORY=") {
                    category = c.trim().to_string();
                    continue;
                }
                if let Some(t) = item.strip_prefix("TYPE.").or_else(|| item.strip_prefix("TYPE=")) {
                    of.push(holds(Holdable::RuleTag { pool: super::ctx::slug(&category), tag: t.to_string() }));
                    continue;
                }
                // SD-36 F1c-3: `[<key>]` EXCLUDES that ability from what the other items count
                // (PCGen `PREABILITY` bracket syntax) -- `!PREABILITY:1,CATEGORY=Archetype,
                // TYPE.MonkArchetype,[Archetype Monk]` is "any MonkArchetype archetype other than
                // the standard placeholder". It is never an alternative to hold.
                if let Some(key) = item.trim().strip_prefix('[').and_then(|k| k.strip_suffix(']')) {
                    match resolve_holdable_rule(ctx, &category, key) {
                        Holdable::Rule(id) => excluded.push(id),
                        missing => of.push(holds(missing)),
                    }
                    continue;
                }
                let gate = holdable_gate(ctx, &category, &item);
                // By key as well as by id: a reprinted record's own key resolves to its other printing.
                names_itself |= names_own_row(ctx, &category, &item)
                    || matches!(&gate, Applies::Holds { what: Holdable::Rule(id), .. } if *id == ctx.record.id);
                of.push(gate);
            }
            if !excluded.is_empty() {
                of = of.into_iter().map(|term| exclude_from_tag_count(ctx, term, &excluded)).collect();
            }
            let held_of_type = |term: &Applies| match term {
                Applies::Holds { what: Holdable::RuleTag { pool, tag }, count: 1 } => {
                    Some(Expr::HeldCount { pool: pool.clone(), filter: HeldFilter::Tag(tag.clone()) })
                }
                _ => None,
            };
            let above = usize::from(n) > of.len();
            match of.as_slice() {
                // One `TYPE.` item with a count: PCGen counts the held abilities of that type.
                [Applies::Holds { what: what @ Holdable::RuleTag { .. }, count: 1 }] if n > 1 => Applies::Holds { what: what.clone(), count: n },
                // The record's own key with a count (`!PREABILITY:3,CATEGORY=FEAT,Extra Stamina`): how often it is taken.
                [_] if above && names_itself => Applies::Compare {
                    lhs: copies_held(ctx),
                    op: Cmp::Gte,
                    rhs: Expr::Const(i32::from(n)),
                },
                // More than the types listed: the held abilities of all the types together.
                // shortcut: a count at or below the number of types still counts types, and an ability of two listed types counts twice; count distinct abilities if a row needs it.
                terms if above && !terms.is_empty() && terms.iter().all(|t| held_of_type(t).is_some()) => Applies::Compare {
                    lhs: Expr::sum(terms.iter().filter_map(held_of_type).collect()),
                    op: Cmp::Gte,
                    rhs: Expr::Const(i32::from(n)),
                },
                _ => at_least(n, of),
            }
        }
        // Row PRECLASS: AtLeast{N, Compare{ClassLevel >= lvl}}; SPELLCASTER forms -> HighestSpellLevel.
        "PRECLASS" => {
            let (n, items) = count_prefix(body);
            let mut of = Vec::new();
            for item in items {
                let (name, lvl) = item.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or((item.trim(), "1"));
                let lvl: i32 = lvl.parse().unwrap_or(1);
                if name.eq_ignore_ascii_case("ANY") {
                    of.push(Applies::Compare { lhs: Expr::Level, op: Cmp::Gte, rhs: Expr::Const(lvl) });
                } else if let Some(rest) = name.strip_prefix("SPELLCASTER") {
                    let kind = match rest.trim_start_matches('.').to_ascii_uppercase().as_str() {
                        "ARCANE" => SpellKind::Arcane,
                        "DIVINE" => SpellKind::Divine,
                        "PSYCHIC" => SpellKind::Psychic,
                        _ => SpellKind::Any,
                    };
                    of.push(Applies::Compare { lhs: Expr::HighestSpellLevel(kind), op: Cmp::Gte, rhs: Expr::Const(1) });
                } else if let Some(t) = name.strip_prefix("TYPE.") {
                    of.push(holds(Holdable::ClassTag(t.to_string())));
                } else {
                    of.push(Applies::Compare { lhs: Expr::ClassLevel(ctx.class_id(name)), op: Cmp::Gte, rhs: Expr::Const(lvl) });
                }
            }
            at_least(n, of)
        }
        "PRECLASSLEVELMAX" => {
            let (_, items) = count_prefix(body);
            let mut of = Vec::new();
            for item in items {
                let (name, lvl) = item.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or((item.trim(), "1"));
                let lvl: i32 = lvl.parse().unwrap_or(1);
                of.push(Applies::Compare { lhs: Expr::ClassLevel(ctx.class_id(name)), op: Cmp::Lte, rhs: Expr::Const(lvl) });
            }
            Applies::all(of)
        }
        // Row PRESUBCLASS: Words until the subclass reader exists.
        "PRESUBCLASS" => situational("requires the matching arcane school"),
        // Row PRESTAT: AtLeast{N, Compare{AbilityScore >= n}}.
        "PRESTAT" => {
            let (n, items) = count_prefix(body);
            let mut of = Vec::new();
            for item in items {
                let (ab, score) = item.split_once('=').ok_or_else(|| format!("{kind} (no =)"))?;
                let a = ability(ab.trim()).ok_or_else(|| format!("{kind} (unknown ability)"))?;
                of.push(Applies::Compare { lhs: Expr::AbilityScore(a), op: Cmp::Gte, rhs: Expr::Const(score.trim().parse().unwrap_or(0)) });
            }
            at_least(n, of)
        }
        // Row PRESKILL: AtLeast{N, Compare{SkillRanks(skill) >= ranks}}.
        "PRESKILL" => {
            let (n, items) = count_prefix(body);
            // Several skills of one type: the sheet does not count skills by type, so the words hold the count.
            if let (2.., [item]) = (n, items.as_slice())
                && let Some(typed) = item.strip_prefix("TYPE.").or_else(|| item.strip_prefix("TYPE="))
            {
                let (t, ranks) = typed.split_once('=').unwrap_or((typed, "1"));
                return Ok(situational(&format!("requires {} ranks in each of {n} {} skills", ranks.trim(), t.trim().to_ascii_lowercase())));
            }
            let mut of = Vec::new();
            for item in items {
                let (skill, ranks) = item.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or((item.trim(), "1"));
                let ranks: i32 = ranks.parse().unwrap_or(1);
                if let Some(t) = skill.strip_prefix("TYPE.").or_else(|| skill.strip_prefix("TYPE=")) {
                    of.push(situational(&format!("requires {ranks} ranks in a {} skill", t.to_ascii_lowercase())));
                } else {
                    of.push(Applies::Compare { lhs: Expr::SkillRanks(ctx.skill_id(skill)), op: Cmp::Gte, rhs: Expr::Const(ranks) });
                }
            }
            at_least(n, of)
        }
        "PRECSKILL" => {
            let (n, items) = count_prefix(body);
            let of = items.into_iter().map(|s| holds(Holdable::ClassSkill(ctx.skill_id(&s)))).collect();
            at_least(n, of)
        }
        "PRETOTALAB" => Applies::Compare { lhs: Expr::BaseAttack, op: Cmp::Gte, rhs: Expr::Const(body.trim().parse().unwrap_or(0)) },
        // PCGen `PreAttackTester`: base attack bonus >= n, in both systems. `PreHandsTester` /
        // `PreReachTester` (Starfinder only): the character's hands / reach >= n -- the sheet
        // holds neither as a total, so they print as words.
        "PREATT" | "PREHANDS" | "PREREACH" if kind == "PREATT" || ctx.tree.system != GameSystem::Pathfinder1e => {
            let n: i32 = body.trim().parse().map_err(|_| format!("{kind} (operand {body} is not an integer)"))?;
            match kind {
                "PREATT" => Applies::Compare { lhs: Expr::BaseAttack, op: Cmp::Gte, rhs: Expr::Const(n) },
                "PREHANDS" => situational(&format!("requires at least {n} hands")),
                _ => situational(&format!("requires a reach of at least {n} ft.")),
            }
        }
        "PRECHECKBASE" => {
            let (n, items) = count_prefix(body);
            let mut of = Vec::new();
            for item in items {
                let (save, v) = item.split_once('=').ok_or_else(|| format!("{kind} (no =)"))?;
                let s = match save.trim().to_ascii_uppercase().as_str() {
                    "FORTITUDE" => codex::rules_core::sheet_rule::Save::Fortitude,
                    "REFLEX" => codex::rules_core::sheet_rule::Save::Reflex,
                    "WILL" => codex::rules_core::sheet_rule::Save::Will,
                    _ => return Err(format!("{kind} (unknown save)")),
                };
                of.push(Applies::Compare { lhs: Expr::BaseSave(s), op: Cmp::Gte, rhs: Expr::Const(v.trim().parse().unwrap_or(0)) });
            }
            at_least(n, of)
        }
        "PRELEVEL" | "PREPCLEVEL" => {
            let mut terms = Vec::new();
            for part in body.split(',') {
                let p = part.trim();
                if let Some(v) = p.strip_prefix("MIN=") {
                    terms.push(Applies::Compare { lhs: Expr::Level, op: Cmp::Gte, rhs: Expr::Const(v.parse().unwrap_or(1)) });
                } else if let Some(v) = p.strip_prefix("MAX=") {
                    terms.push(Applies::Compare { lhs: Expr::Level, op: Cmp::Lte, rhs: Expr::Const(v.parse().unwrap_or(20)) });
                } else if let Ok(v) = p.parse::<i32>() {
                    terms.push(Applies::Compare { lhs: Expr::Level, op: Cmp::Gte, rhs: Expr::Const(v) });
                }
            }
            Applies::all(terms)
        }
        "PRELEVELMAX" => Applies::Compare { lhs: Expr::Level, op: Cmp::Lte, rhs: Expr::Const(body.trim().parse().unwrap_or(20)) },
        // Row PREHD (C8): racial hit dice.
        "PREHD" => {
            let mut terms = Vec::new();
            for part in body.split(',') {
                let p = part.trim();
                if let Some(v) = p.strip_prefix("MIN=") {
                    terms.push(Applies::Compare { lhs: Expr::HitDice, op: Cmp::Gte, rhs: Expr::Const(v.parse().unwrap_or(0)) });
                } else if let Some(v) = p.strip_prefix("MAX=") {
                    terms.push(Applies::Compare { lhs: Expr::HitDice, op: Cmp::Lte, rhs: Expr::Const(v.parse().unwrap_or(0)) });
                } else if let Some((a, b)) = p.split_once('+')
                    && b.is_empty()
                {
                    terms.push(Applies::Compare { lhs: Expr::HitDice, op: Cmp::Gte, rhs: Expr::Const(a.parse().unwrap_or(0)) });
                } else if let Ok(v) = p.parse::<i32>() {
                    terms.push(Applies::Compare { lhs: Expr::HitDice, op: Cmp::Gte, rhs: Expr::Const(v) });
                }
            }
            Applies::all(terms)
        }
        // Row PRERACE: Holds{Race|RaceType|RaceSubtype}; a trailing % is a prefix wildcard.
        "PRERACE" => {
            let (n, items) = count_prefix(body);
            let mut of = Vec::new();
            for item in items {
                if let Some(t) = item.strip_prefix("RACETYPE=") {
                    of.push(holds(Holdable::RaceType(t.to_string())));
                } else if let Some(t) = item.strip_prefix("RACESUBTYPE=") {
                    of.push(holds(Holdable::RaceSubtype(t.to_string())));
                } else if let Some(prefix) = item.strip_suffix('%') {
                    let p = prefix.to_ascii_uppercase();
                    let matches: Vec<Applies> = ctx
                        .index
                        .by_kind_name
                        .iter()
                        .filter(|((k, n), _)| (k == "race" || k == "monster") && n.starts_with(&p))
                        .map(|(_, id)| holds(Holdable::Race(id.clone())))
                        .collect();
                    if matches.is_empty() {
                        of.push(holds(Holdable::Race(super::ctx::slug(prefix))));
                    } else {
                        of.push(at_least(1, matches));
                    }
                } else {
                    let id = ctx.resolve_kind("race", &item).or_else(|| ctx.resolve_kind("monster", &item)).unwrap_or_else(|| super::ctx::slug(&item));
                    of.push(holds(Holdable::Race(id)));
                }
            }
            at_least(n, of)
        }
        // Row PREFACT: Holds{Rule(declarer)}; no declarer -> the fact itself (Exclude unless declared).
        "PREFACT" => {
            let (n, items) = count_prefix(body);
            let mut of = Vec::new();
            let mut it = items.into_iter();
            let _set = it.next().unwrap_or_default();
            for item in it {
                let (name, value) = item.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or((item.trim(), "true"));
                let key = (name.to_ascii_uppercase(), value.to_ascii_uppercase());
                match ctx.index.fact_declarers.get(&key) {
                    Some(ids) if !ids.is_empty() => {
                        let alts: Vec<Applies> = ids.iter().map(|id| holds(Holdable::Rule(id.clone()))).collect();
                        of.push(at_least(1, alts));
                    }
                    _ => of.push(holds(Holdable::Fact { name: name.to_string(), value: value.to_string() })),
                }
            }
            at_least(n, of)
        }
        // Head alias of the PRERACE row's `RACETYPE=<t>` clause (the table has no PRERACETYPE row;
        // recorded as a table defect in the cycle receipt).
        "PRERACETYPE" => {
            let (n, items) = count_prefix(body);
            let of = items.into_iter().map(|t| holds(Holdable::RaceType(t))).collect();
            at_least(n, of)
        }
        "PRETEMPLATE" => {
            let (n, items) = count_prefix(body);
            let of = items
                .into_iter()
                .map(|t| {
                    let id = ctx.resolve_kind("template", &t).unwrap_or_else(|| super::ctx::slug(&t));
                    holds(Holdable::Template(id))
                })
                .collect();
            at_least(n, of)
        }
        // Rows PRESIZE* / PREBASESIZE*: Compare{Size|BaseSize op rank}.
        "PRESIZEEQ" | "PRESIZEGTEQ" | "PRESIZEGT" | "PRESIZELTEQ" | "PRESIZELT" | "PREBASESIZEEQ" | "PREBASESIZEGTEQ" | "PREBASESIZEGT" | "PREBASESIZELTEQ" | "PREBASESIZELT" => {
            let base = kind.contains("BASE");
            let op = if kind.ends_with("GTEQ") {
                Cmp::Gte
            } else if kind.ends_with("LTEQ") {
                Cmp::Lte
            } else if kind.ends_with("EQ") {
                Cmp::Eq
            } else if kind.ends_with("GT") {
                Cmp::Gt
            } else {
                Cmp::Lt
            };
            let rank = size_rank(body).ok_or_else(|| format!("{kind} (unknown size code)"))?;
            Applies::Compare { lhs: if base { Expr::BaseSize } else { Expr::Size }, op, rhs: Expr::Const(rank) }
        }
        // Row PREALIGN: Holds{Alignment(set)}; `Deity` -> AlignmentMatchesDeity.
        "PREALIGN" => {
            let set: Vec<String> = body.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            if set.iter().any(|s| s.eq_ignore_ascii_case("Deity")) {
                let mut of = vec![holds(Holdable::AlignmentMatchesDeity)];
                let rest: Vec<String> = set.into_iter().filter(|s| !s.eq_ignore_ascii_case("Deity")).collect();
                if !rest.is_empty() {
                    of.push(holds(Holdable::Alignment(rest)));
                }
                at_least(1, of)
            } else {
                holds(Holdable::Alignment(set))
            }
        }
        // Row PREDEITY: Y/N, names, PANTHEON.<name>.
        "PREDEITY" => {
            let (n, items) = count_prefix(body);
            let mut of = Vec::new();
            for item in items {
                match item.as_str() {
                    "Y" | "YES" => of.push(holds(Holdable::Deity(DeityRef::Any))),
                    "N" | "NO" => of.push(Applies::Not(Box::new(holds(Holdable::Deity(DeityRef::Any))))),
                    other => {
                        if let Some(p) = other.strip_prefix("PANTHEON.") {
                            of.push(holds(Holdable::DeityInPantheon(p.to_string())));
                        } else {
                            let id = ctx.resolve_kind("deity", other).unwrap_or_else(|| super::ctx::slug(other));
                            of.push(holds(Holdable::Deity(DeityRef::Named(id))));
                        }
                    }
                }
            }
            at_least(n, of)
        }
        "PREDEITYDOMAIN" => {
            let (n, items) = count_prefix(body);
            let of = items
                .into_iter()
                .map(|d| {
                    let id = ctx.resolve_kind("domain", &d).unwrap_or_else(|| super::ctx::slug(&d));
                    holds(Holdable::DeityGrantsDomain(id))
                })
                .collect();
            at_least(n, of)
        }
        "PREDEITYALIGN" => holds(Holdable::DeityAlignment(body.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())),
        "PREDOMAIN" => {
            let (n, items) = count_prefix(body);
            let of = items
                .into_iter()
                .map(|d| {
                    if d.eq_ignore_ascii_case("ANY") {
                        return situational("requires a domain");
                    }
                    let id = ctx.resolve_kind("domain", &d).unwrap_or_else(|| super::ctx::slug(&d));
                    holds(Holdable::Rule(id))
                })
                .collect();
            at_least(n, of)
        }
        // Row PREWEAPONPROF: Weapon / TYPE.<x> / DEITYWEAPON.
        "PREWEAPONPROF" => {
            let (n, items) = count_prefix(body);
            // Several weapons of one type (`PREWEAPONPROF:3,TYPE.Natural`, Multiattack): words, as for the skills above.
            if let (2.., [item]) = (n, items.as_slice())
                && let Some(t) = item.strip_prefix("TYPE.").or_else(|| item.strip_prefix("TYPE="))
            {
                return Ok(situational(&format!("requires {n} {} weapons", t.trim().to_ascii_lowercase())));
            }
            let of = items
                .into_iter()
                .map(|w| {
                    if w.eq_ignore_ascii_case("DEITYWEAPON") {
                        holds(Holdable::Proficiency(ProfRef::DeityFavoredWeapon))
                    } else if let Some(t) = w.strip_prefix("TYPE.").or_else(|| w.strip_prefix("TYPE=")) {
                        holds(Holdable::Proficiency(ProfRef::WeaponTag(t.to_string())))
                    } else {
                        holds(Holdable::Proficiency(ProfRef::Weapon(w)))
                    }
                })
                .collect();
            at_least(n, of)
        }
        "PREPROFWITHSHIELD" | "PREPROFWITHARMOR" => {
            let (n, items) = count_prefix(body);
            let of = items
                .into_iter()
                .map(|w| {
                    let tag = w.trim_start_matches("TYPE.").trim_start_matches("TYPE=").to_string();
                    if kind == "PREPROFWITHSHIELD" {
                        holds(Holdable::Proficiency(ProfRef::ShieldGroup(tag)))
                    } else {
                        holds(Holdable::Proficiency(ProfRef::ArmorGroup(tag)))
                    }
                })
                .collect();
            at_least(n, of)
        }
        // Situational rows (C9): the words come from a per-type template, never the token body.
        // The gate holds only for a character with armour of that type among their gear (an armour
        // record carries `ArmorProf<Light|Medium|Heavy>`; a heavy shield carries `Heavy` too, so
        // the bare weight word is read as the armour tag), and prints that it must be worn.
        // shortcut: gear carried but not worn opens the gate; a worn-armour fact would close it.
        "PREARMORTYPE" => {
            let (n, items) = count_prefix(body);
            let tags: Vec<String> = items
                .iter()
                .map(|i| {
                    let tag = i.trim_start_matches("TYPE.").trim_start_matches("TYPE=").trim_end_matches(']');
                    if ["Light", "Medium", "Heavy"].iter().any(|w| w.eq_ignore_ascii_case(tag)) { format!("ArmorProf{tag}") } else { tag.to_string() }
                })
                .collect();
            let words: Vec<String> = tags
                .iter()
                .map(|t| t.strip_prefix("ArmorProf").unwrap_or(t).replace('_', " ").to_ascii_lowercase().trim_end_matches(" armor").to_string())
                .collect();
            let of: Vec<Applies> = tags.into_iter().map(|tag| holds(Holdable::RuleTag { pool: String::new(), tag })).collect();
            Applies::All(vec![at_least(n, of), situational(&format!("while wearing {} armor", words.join(" or ")))])
        }
        "PREEQUIP" | "PREEQUIPPRIMARY" | "PREEQUIPSECONDARY" | "PREEQUIPBOTH" | "PREEQUIPTWOWEAPON" => {
            let (_, items) = count_prefix(body);
            let names: Vec<String> = items.iter().map(|i| i.trim_start_matches("TYPE.").trim_start_matches("TYPE=").to_ascii_lowercase()).collect();
            situational(&format!("while {} is equipped", names.join(" or ")))
        }
        // SD-35 AT-35-E4-001, rows PRESPELLSCHOOL / PRESPELLSCHOOLSUB. The gate counts spells
        // of a school (or sub-school) at or above a spell level; the record does not hold a
        // per-school spell census, so the gate prints its words rather than silently
        // evaluating (`decisions.md` §1 form 3, the same shape as PREDR / PRESA).
        "PRESPELLSCHOOL" | "PRESPELLSCHOOLSUB" => {
            let (n, items) = count_prefix(body);
            let what = if kind == "PRESPELLSCHOOL" { "school" } else { "sub-school" };
            let words: Vec<String> = items
                .iter()
                .map(|i| match i.split_once('=') {
                    Some((school, lvl)) => format!("{} {} spells of level {} or higher", school.trim(), what, lvl.trim()),
                    None => format!("{} {} spells", i.trim(), what),
                })
                .collect();
            situational(&format!("requires {n} {}", words.join(" or ")))
        }
        "PREDR" => situational("requires damage reduction"),
        "PREHANDSGTEQ" | "PREHANDSGT" | "PREHANDSEQ" | "PREHANDSLT" | "PREHANDSLTEQ" => situational(&format!("requires {} hands", body.trim())),
        "PRELEGSGTEQ" => situational(&format!("requires {} or more legs", body.trim())),
        "PREREACHGTEQ" | "PREREACHGT" | "PREREACHEQ" => situational(&format!("requires reach {} ft. or more", body.trim())),
        "PRETEXT" => pretext(ctx, body),
        "PREITEM" => {
            let (_, items) = count_prefix(body);
            situational(&format!("requires {}", items.iter().map(|i| i.to_ascii_lowercase()).collect::<Vec<_>>().join(" or ")))
        }
        // Row PRESPELL / PRESPELLTYPE / PRESPELLCAST / PRESPELLBOOK / PRESPELLDESCRIPTOR.
        "PRESPELL" => {
            let (n, items) = count_prefix(body);
            let of = items
                .into_iter()
                .map(|s| {
                    let id = ctx.resolve_kind("spell", &s).unwrap_or_else(|| super::ctx::slug(&s));
                    holds(Holdable::Spell(id))
                })
                .collect();
            at_least(n, of)
        }
        "PRESPELLTYPE" => {
            let (n, items) = count_prefix(body);
            let mut of = Vec::new();
            for item in items {
                let (k, lvl) = item.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or((item.trim(), "1"));
                let kind = match k.to_ascii_uppercase().as_str() {
                    "ARCANE" => SpellKind::Arcane,
                    "DIVINE" => SpellKind::Divine,
                    "PSYCHIC" => SpellKind::Psychic,
                    _ => SpellKind::Any,
                };
                of.push(Applies::Compare { lhs: Expr::HighestSpellLevel(kind), op: Cmp::Gte, rhs: Expr::Const(lvl.parse().unwrap_or(1)) });
            }
            at_least(n, of)
        }
        "PRESPELLCAST" => {
            let mut terms = Vec::new();
            for part in body.split(',') {
                let p = part.trim();
                if let Some(t) = p.strip_prefix("TYPE=") {
                    let kind = match t.to_ascii_uppercase().as_str() {
                        "ARCANE" => SpellKind::Arcane,
                        "DIVINE" => SpellKind::Divine,
                        "PSYCHIC" => SpellKind::Psychic,
                        _ => SpellKind::Any,
                    };
                    terms.push(Applies::Compare { lhs: Expr::HighestSpellLevel(kind), op: Cmp::Gte, rhs: Expr::Const(1) });
                } else if p.starts_with("MEMORIZE=") {
                    terms.push(situational(if p.ends_with('Y') { "requires a prepared caster" } else { "requires a spontaneous caster" }));
                }
            }
            Applies::all(terms)
        }
        "PRESPELLBOOK" => situational("requires a spellbook"),
        "PRESPELLDESCRIPTOR" => situational("requires a spell with the named descriptor"),
        // Row PREMOVE / PREVISION / PRELANG / PREGENDER / PREAGESET.
        "PREMOVE" => {
            let (n, items) = count_prefix(body);
            let of = items
                .into_iter()
                .map(|m| {
                    let (mode, min) = m.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or((m.trim(), "1"));
                    holds(Holdable::Movement { mode: mode.to_string(), min: min.parse().unwrap_or(1) })
                })
                .collect();
            at_least(n, of)
        }
        "PREVISION" => {
            let (n, items) = count_prefix(body);
            let of = items
                .into_iter()
                .map(|v| {
                    let mode = v.split('=').next().unwrap_or("").trim();
                    holds(Holdable::Vision(mode.to_string()))
                })
                .collect();
            at_least(n, of)
        }
        "PRELANG" => {
            let (n, items) = count_prefix(body);
            let of = items.into_iter().map(|l| holds(Holdable::Language(l))).collect();
            at_least(n, of)
        }
        "PREGENDER" => holds(Holdable::Gender(body.trim().to_string())),
        "PREAGESET" => {
            let (n, items) = count_prefix(body);
            let of = items.into_iter().map(|a| holds(Holdable::AgeCategory(a))).collect();
            at_least(n, of)
        }
        // Row PRETYPE: the ITEM's tags.
        "PRETYPE" => {
            let (n, items) = count_prefix(body);
            let tags = items.into_iter().map(|t| t.replace("EQMODTYPE=", "eqmod ").replace("TYPE=", "").replace('=', " ")).collect();
            Applies::ItemHas { tags, n }
        }
        // Metadata rows: never gate the sheet.
        "PRERULE" | "PRECAMPAIGN" | "PRECHARACTERTYPE" | "PRE" | "PREKIT" | "PREAPPLY" | "PREDEFAULTMONSTER" | "PREPOINTBUYMETHOD" | "PREBIRTHPLACE" | "PRECITY" | "PREREGION" => Applies::Always,
        "PRESA" | "PRESRGTEQ" | "PREUATT" | "PREHASDEITY" | "PREWIELD" | "PREARMORPROF" | "PRESHIELDPROF" | "PREVAR" => situational(&format!("requires {}", body.trim().to_ascii_lowercase())),
        // SD-35 AT-35-E4-001, row `[redacted PI] token`. A PREMULT body whose nested sub-token
        // HEAD is redacted: `decisions.md` §15 R2 (RULED) says omit the withheld requirement
        // and print the codex-neutral words, never refuse. The top-level path already does
        // this (`convert.rs`); the nested path degraded the record instead.
        other if other.starts_with("[redacted") => situational("requirement withheld"),
        other => return Err(format!("unmapped:{other}")),
    })
}

/// Resolve an ability-shaped reference `(category, name)` to a `Holdable`, splitting a
/// parameterised feat (`Weapon Focus (Longsword)`) into base id + option (C18).
///
/// F1 adversarial finding 4: a parent-category retry that lands on an AMBIGUOUS target (more
/// than one converted record shares the same `(parent category, key-or-name)`) is recorded under
/// its own named defect, `ambiguous-parent-category-target`, distinct from a plain
/// `unresolved-references` miss -- never silently resolved to whichever candidate loaded first.
pub fn resolve_holdable_rule(ctx: &mut RecordCtx, category: &str, name: &str) -> Holdable {
    resolve_holdable_rule_with_option(ctx, category, name).0
}

/// A `PREABILITY` item as a gate (SD-36 F3 polish P5). ONE rule: a parameterised reference
/// `<Base> (<Option>)` whose base resolves to a CHOOSER record (its own rows carry a `CHOOSE:`,
/// so its pick is recorded under its own id -- `convert_record`'s `has_choose`, the same key the
/// record's own `Proficiency::Chosen` / `Scope::Chosen` reads) holds the base WITH that option
/// chosen: `All[Holds(base), Chosen { choice: base, option: slug(<Option>) }]`, never the bare
/// base (`uc_feats.lst:345`: `Exotic Weapon Proficiency ~ Firearms` needs `Exotic Weapon
/// Proficiency (Firearms)`, not any Exotic Weapon Proficiency). An option written as a type
/// selector (`Weapon Focus (TYPE=Martial)`: any martial weapon) names no one option id, so the
/// option term is the printed condition `requires a <type> option chosen for <Base>` instead --
/// never an option id no pick carries, never the bare base. Anything else is `Holds` as before.
pub fn holdable_gate(ctx: &mut RecordCtx, category: &str, name: &str) -> Applies {
    match resolve_holdable_rule_with_option(ctx, category, name) {
        (Holdable::Rule(id), Some((base, option))) if is_chooser(ctx, &id) => {
            let selector = option.get(..5).filter(|h| h.eq_ignore_ascii_case("TYPE=") || h.eq_ignore_ascii_case("TYPE.")).map(|_| &option[5..]);
            let term = match selector {
                Some(tag) => situational(&format!("requires a {} option chosen for {base}", tag.trim().to_ascii_lowercase())),
                None => Applies::Chosen { choice: id.clone(), option: Some(codex::rules_core::sheet_rule::slug(&option)) },
            };
            Applies::All(vec![holds(Holdable::Rule(id)), term])
        }
        (what, _) => holds(what),
    }
}

/// Whether rule `id`'s own rows carry a `CHOOSE:` other than `NOCHOICE` -- the record offers a
/// choice keyed by its own id.
fn is_chooser(ctx: &RecordCtx, id: &str) -> bool {
    ctx.index.own_rows.get(id).is_some_and(|rows| {
        rows.iter().any(|r| {
            super::closure::tokenize_row(ctx.tree.row_text(*r))
                .1
                .iter()
                .any(|(k, v)| k == "CHOOSE" && !v.trim().eq_ignore_ascii_case("NOCHOICE"))
        })
    })
}

/// Whether `(category, name)` is the record's own source row's `CATEGORY` and `KEY` (SD-43 E3.23).
/// PCGen gates a record on holding itself (`PREMULT:1,[PREABILITY:1,CATEGORY=Special Ability,
/// Blue ~ Psionic Prodigy],[...]`, `up_abilities_race.lst:41`: applies once held); a record whose
/// corpus key is its codex id is indexed under no row KEY, so the self reference missed.
fn names_own_row(ctx: &RecordCtx, category: &str, name: &str) -> bool {
    let Some(file) = ctx.tree.file_index(&ctx.record.rel_path).filter(|_| ctx.record.line > 0) else {
        return false;
    };
    let own = super::closure::row_identity(ctx.tree.row_text(super::closure::RowRef { file, line: ctx.record.line }));
    !own.key.is_empty() && own.key == name.trim().to_ascii_uppercase() && own.category == category.trim().to_ascii_uppercase()
}

/// [`resolve_holdable_rule`], plus the `(base, option)` a parameterised `<Base> (<Option>)` name
/// carried when only its base resolved (`None` for a name that resolved whole, or did not resolve).
/// `<Base> (<Option>)` or `<Base>(<Option>)` -> `(base, option)`, the option being the whole last
/// parenthesised group, its own parentheses kept (`Improved Critical(Crossbow (Hand))` ->
/// `Improved Critical`, `Crossbow (Hand)`; `ug_spells`' bow-aspect grant writes no space).
pub(super) fn parameter_of(name: &str) -> Option<(&str, &str)> {
    let body = name.trim().strip_suffix(')')?;
    let mut depth = 0usize;
    for (i, c) in body.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' if depth == 0 => {
                let base = body[..i].trim_end();
                return (!base.is_empty()).then(|| (base, body[i + 1..].trim()));
            }
            '(' => depth -= 1,
            _ => {}
        }
    }
    None
}

pub(super) fn resolve_holdable_rule_with_option(ctx: &mut RecordCtx, category: &str, name: &str) -> (Holdable, Option<(String, String)>) {
    match ctx.resolve_rule_checked(category, name) {
        RuleLookup::Found(id) => return (Holdable::Rule(id), None),
        RuleLookup::Ambiguous => {
            ctx.defect("ambiguous-parent-category-target", format!("{}: {category}|{name}", ctx.record.id));
            return (Holdable::MissingRule { pool: super::ctx::slug(category), name: name.to_string() }, None);
        }
        RuleLookup::Missing => {}
    }
    if names_own_row(ctx, category, name) {
        return (Holdable::Rule(ctx.record.id.clone()), None);
    }
    if let Some((base, option)) = parameter_of(name) {
        match ctx.resolve_rule_checked(category, base) {
            RuleLookup::Found(id) => {
                // Parameterised: the base rule, with the option the caller may gate on
                // ([`holdable_gate`]).
                return (Holdable::Rule(id), Some((base.trim().to_string(), option.trim().to_string())));
            }
            RuleLookup::Ambiguous => {
                ctx.defect("ambiguous-parent-category-target", format!("{}: {category}|{base}", ctx.record.id));
                return (Holdable::MissingRule { pool: super::ctx::slug(category), name: name.to_string() }, None);
            }
            RuleLookup::Missing => {}
        }
    }
    // SD-37 E3.5: a Starfinder name that resolves to nothing and is product identity is never
    // printed (a renamed record answers to its row's name through `build_index`).
    if ctx.tree.system != GameSystem::Pathfinder1e && super::prose::pi_hit(ctx.tree.system, name).is_some() {
        ctx.pi_term_hits.push("prerequisite name".to_string());
        ctx.defect("unresolved-references", format!("{}: {category}|[name withheld]", ctx.record.id));
        return (Holdable::MissingRule { pool: super::ctx::slug(category), name: "[name withheld]".to_string() }, None);
    }
    ctx.defect("unresolved-references", format!("{}: {category}|{name}", ctx.record.id));
    (Holdable::MissingRule { pool: super::ctx::slug(category), name: without_glued_token(name).to_string() }, None)
}

/// A name with a next token glued on by a missing `|` in the row (`Trait ~ Urban AcolytePREALIGN:LN,NG`): the
/// name before it. PCGen matches no rule by that name either; the sheet never prints the token.
fn without_glued_token(name: &str) -> &str {
    let b = name.as_bytes();
    for i in (1..b.len()).filter(|&i| name.is_char_boundary(i) && name[i..].starts_with("PRE")) {
        let tail = &b[i + 3..];
        let caps = tail.iter().take_while(|c| c.is_ascii_uppercase()).count();
        if caps > 0 && tail.get(caps) == Some(&b':') {
            return name[..i].trim_end();
        }
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::closure::{Closure, PinnedTree};
    use super::super::ctx::{CorpusIndex, RecordRef};
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::PathBuf;

    #[test]
    fn a_name_with_a_glued_prerequisite_token_loses_the_token() {
        assert_eq!(without_glued_token("Trait ~ Urban AcolytePREALIGN:LN,NG,TN"), "Trait ~ Urban Acolyte");
        assert_eq!(without_glued_token("Prestidigitation"), "Prestidigitation");
        assert_eq!(without_glued_token("PRESENCE: none"), "PRESENCE: none");
        assert_eq!(without_glued_token("Élan PREx"), "Élan PREx");
    }

    /// A minimal `PinnedTree` carrying only an `ability_category_parent` entry -- everything
    /// else `resolve_holdable_rule` never reads through `RecordCtx::resolve_rule_checked`.
    fn tree_with_parent(pairs: &[(&str, &str)]) -> PinnedTree {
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
            ability_category_parent: pairs.iter().map(|(c, p)| (c.to_string(), p.to_string())).collect(),
            ability_category_type: BTreeMap::new(),
            ability_category_pool: BTreeMap::new(),
            armor_class_split: BTreeMap::new(),
            foreign: Default::default(),
        }
    }

    fn minimal_record(id: &str) -> RecordRef {
        RecordRef {
            id: id.to_string(),
            book: "book".into(),
            kind: "feat".into(),
            name: "Source Record".into(),
            key: "SOURCE RECORD".into(),
            category: "FEAT".into(),
            type_facet: String::new(),
            rel_path: "book/source.lst".into(),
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

    /// The four heads the added books carry with no mapping row (`_tokens.json` census:
    /// `unmapped:PREATT`, `PRELEGSGTEQ`, `PREREGION`, `PRESIZEGT`) each read under a row now:
    /// base attack, legs as words, a region as no gate, size as a rank.
    #[test]
    fn the_added_books_prerequisite_heads_each_have_a_row() {
        for head in ["PREATT", "PRELEGSGTEQ", "PREREGION", "PRESIZEGT"] {
            assert!(super::super::table::row_for_head(head, "").is_some(), "{head} has a mapping row");
        }
        let tree = tree_with_parent(&[]);
        let index = CorpusIndex::default();
        let record = minimal_record("book:feat:sure_footed");
        let closure = Closure::default();
        let mut ctx = RecordCtx::new(&tree, &index, &record, &closure);
        assert_eq!(convert_pre_token(&mut ctx, "PRELEGSGTEQ:4"), Ok(Applies::Situational { text: "requires 4 or more legs".into() }));
        assert_eq!(convert_pre_token(&mut ctx, "PREREGION:Varisia"), Ok(Applies::Always));
    }

    /// F1 adversarial finding 4, the `resolve_holdable_rule` half: an ambiguous parent-retry
    /// target must be recorded under its OWN named defect kind
    /// (`ambiguous-parent-category-target`), never folded into `unresolved-references`, and
    /// `resolve_holdable_rule` must return `MissingRule` (never guess a `Rule`).
    #[test]
    fn an_ambiguous_parent_retry_target_gets_its_own_named_defect() {
        let tree = tree_with_parent(&[("COMBAT FEAT", "FEAT")]);
        let mut index = CorpusIndex::default();
        index.by_cat_key.insert(("FEAT".into(), "ALERTNESS".into()), "book:feat:alertness_first".into());
        index.ambiguous_cat_key.insert(("FEAT".into(), "ALERTNESS".into()));
        let record = minimal_record("book:feat:antipaladin_smite_good");
        let closure = Closure::default();
        let mut ctx = RecordCtx::new(&tree, &index, &record, &closure);

        let held = resolve_holdable_rule(&mut ctx, "Combat Feat", "Alertness");

        assert!(matches!(held, Holdable::MissingRule { .. }), "an ambiguous target must never resolve to a Rule: {held:?}");
        assert!(
            ctx.defects.get("ambiguous-parent-category-target").is_some_and(|lines| lines.iter().any(|l| l.contains("Combat Feat|Alertness"))),
            "expected an ambiguous-parent-category-target defect naming the reference: {:?}",
            ctx.defects
        );
        assert!(
            ctx.defects.get("unresolved-references").is_none_or(|lines| lines.is_empty()),
            "an ambiguous target is a distinct defect kind from a plain miss: {:?}",
            ctx.defects
        );
    }

    /// The same reference resolves cleanly (a `Rule`, no defect) once the ambiguity is gone --
    /// proves the ambiguity check, not the retry itself, is what refused the match above.
    #[test]
    fn an_unambiguous_parent_retry_target_still_resolves_normally() {
        let tree = tree_with_parent(&[("COMBAT FEAT", "FEAT")]);
        let mut index = CorpusIndex::default();
        index.by_cat_key.insert(("FEAT".into(), "ALERTNESS".into()), "book:feat:alertness_only".into());
        let record = minimal_record("book:feat:antipaladin_smite_good");
        let closure = Closure::default();
        let mut ctx = RecordCtx::new(&tree, &index, &record, &closure);

        let held = resolve_holdable_rule(&mut ctx, "Combat Feat", "Alertness");

        assert_eq!(held, Holdable::Rule("book:feat:alertness_only".into()));
        assert!(ctx.defects.is_empty(), "a clean resolution must carry no defect: {:?}", ctx.defects);
    }

    /// UP p.311, `up_abilities_race.lst:41`: Blue ~ Psionic Prodigy is gated
    /// `PREMULT:1,[PREABILITY:1,CATEGORY=Special Ability,Blue ~ Psionic Prodigy],[...]` -- it applies
    /// once held. Its corpus key is the codex id, so no index answers its own row's KEY; the self
    /// reference resolves to the record's own id, never an unholdable `MissingRule`.
    #[test]
    fn a_gate_naming_its_own_key_resolves_to_its_own_id() {
        let mut tree = tree_with_parent(&[]);
        tree.files.push(super::super::closure::LstFile {
            rel_path: "book/source.lst".into(),
            book: "book".into(),
            family: super::super::closure::FileFamily::Ability,
            is_pfs: false,
            lines: vec!["Psionic Prodigy\tKEY:Blue ~ Psionic Prodigy\tCATEGORY:Special Ability\tBONUS:ABILITYPOOL|Unlocked Talent Feat|1".into()],
        });
        let index = CorpusIndex::default();
        let mut record = minimal_record("ultimate_psionics:monster_ability:blue_psionic_prodigy");
        record.key = "ultimate_psionics:monster_ability:blue_psionic_prodigy".into();
        record.category = String::new();
        let closure = Closure::default();
        let mut ctx = RecordCtx::new(&tree, &index, &record, &closure);

        let held = resolve_holdable_rule(&mut ctx, "Special Ability", "Blue ~ Psionic Prodigy");

        assert_eq!(held, Holdable::Rule("ultimate_psionics:monster_ability:blue_psionic_prodigy".into()));
        assert!(ctx.defects.is_empty(), "a self reference is no unresolved reference: {:?}", ctx.defects);
        // Another record's key, or its own key under another category, is still a miss.
        assert!(matches!(resolve_holdable_rule(&mut ctx, "Special Ability", "Blue ~ Stealthy"), Holdable::MissingRule { .. }));
        assert!(matches!(resolve_holdable_rule(&mut ctx, "Feat", "Blue ~ Psionic Prodigy"), Holdable::MissingRule { .. }));
    }

    #[test]
    fn size_ranks_are_the_pathfinder_ordinals() {
        assert_eq!(size_rank("M"), Some(4));
        assert_eq!(size_rank("Large"), Some(5));
        assert_eq!(size_rank("X"), None);
    }

    #[test]
    fn count_prefix_defaults_to_one() {
        assert_eq!(count_prefix("1,A,B"), (1, vec!["A".into(), "B".into()]));
        assert_eq!(count_prefix("2,A"), (2, vec!["A".into()]));
        assert_eq!(count_prefix("A"), (1, vec!["A".into()]));
    }

    #[test]
    fn applies_01_encodes_compare_gates_only() {
        let g = Applies::Compare { lhs: Expr::Level, op: Cmp::Gte, rhs: Expr::Const(8) };
        assert!(applies_as_01(&g).is_some());
        let h = Applies::Holds { what: Holdable::Rule("a:b:c".into()), count: 1 };
        assert!(applies_as_01(&h).is_none());
    }

    /// `PREARMORTYPE:1,TYPE.ArmorProfHeavy` (the default record's grant of the armour gauntlet,
    /// `cr_abilities_class.lst`) holds only for a character with heavy armour among their gear,
    /// and prints "while wearing heavy armor". A bare weight word reads as the armour tag, since a
    /// heavy shield is tagged `Heavy` too.
    #[test]
    fn an_armour_type_gate_asks_for_armour_of_that_type() {
        let tree = tree_with_parent(&[]);
        let index = CorpusIndex::default();
        let record = minimal_record("book:class_feature:default");
        let closure = Closure::default();
        let mut ctx = RecordCtx::new(&tree, &index, &record, &closure);
        let heavy = |tag: &str| Applies::Holds { what: Holdable::RuleTag { pool: String::new(), tag: tag.into() }, count: 1 };
        for token in ["PREARMORTYPE:1,TYPE.ArmorProfHeavy", "PREARMORTYPE:1,TYPE.Heavy"] {
            let gate = convert_pre_token(&mut ctx, token).expect(token);
            assert_eq!(gate, Applies::All(vec![heavy("ArmorProfHeavy"), Applies::Situational { text: "while wearing heavy armor".into() }]), "{token}");
        }
        let either = convert_pre_token(&mut ctx, "PREARMORTYPE:1,TYPE.Medium,TYPE.Heavy").unwrap();
        assert_eq!(
            either,
            Applies::All(vec![
                Applies::AtLeast { n: 1, of: vec![heavy("ArmorProfMedium"), heavy("ArmorProfHeavy")] },
                Applies::Situational { text: "while wearing medium or heavy armor".into() },
            ])
        );
    }

    fn grit_shared(count: u8) -> Applies {
        Applies::Holds { what: Holdable::RuleTag { pool: "special_ability".into(), tag: "GritShared".into() }, count }
    }

    /// `PREABILITY:2,CATEGORY=Special Ability,TYPE.GritShared` counts the held abilities of that
    /// type (PCGen's combined grit and panache line): two of them, not two of one listed term,
    /// which no character can meet. A count of 1 reads as before.
    #[test]
    fn an_ability_type_gate_with_a_count_asks_for_that_many_held_abilities_of_the_type() {
        let tree = tree_with_parent(&[]);
        let index = CorpusIndex::default();
        let record = minimal_record("book:class_feature:default");
        let closure = Closure::default();
        let mut ctx = RecordCtx::new(&tree, &index, &record, &closure);
        assert_eq!(convert_pre_token(&mut ctx, "PREABILITY:2,CATEGORY=Special Ability,TYPE.GritShared"), Ok(grit_shared(2)));
        assert_eq!(convert_pre_token(&mut ctx, "PREABILITY:1,CATEGORY=Special Ability,TYPE.GritShared"), Ok(grit_shared(1)));
    }

    /// The converted gate on a made-up build: with grit and panache held, the combined pool line is
    /// held once, its points the sum of the two pools, and the separate panache points line is gone;
    /// with panache alone there is no combined line and the panache points line reads as before.
    #[test]
    fn a_character_with_grit_and_panache_holds_one_combined_pool_line_and_panache_alone_holds_none() {
        use codex::rules_core::sheet_rule::{render_sheet, CharacterFacts, HeldSeed, SheetLineValue, SheetRule, SheetRulePackage, VarTable};
        let tree = tree_with_parent(&[]);
        let index = CorpusIndex::default();
        let record = minimal_record("book:class_feature:default");
        let closure = Closure::default();
        let mut ctx = RecordCtx::new(&tree, &index, &record, &closure);
        let gate = serde_json::to_value(convert_pre_token(&mut ctx, "PREABILITY:2,CATEGORY=Special Ability,TYPE.GritShared").unwrap()).unwrap();
        let rule = |id: &str, value: serde_json::Value, tags: &[&str], granted_by: serde_json::Value| -> SheetRule {
            serde_json::from_value(serde_json::json!({
                "id": format!("book:class_feature:{id}"), "label": id, "value": value, "applies": "Always", "print": true,
                "pool": "special_ability", "tags": tags, "subject": "Character", "repeatable": false, "granted_by": granted_by,
                "provenance": {"book": "book", "kind": "class_feature", "closure_rows": [], "oracle_pin": "", "converter_version": ""}
            }))
            .unwrap()
        };
        let by = |id: &str, when: serde_json::Value| serde_json::json!([{"by": {"Rule": format!("book:class_feature:{id}")}, "when": when}]);
        let mut package = SheetRulePackage::new();
        package.insert_rule(rule("default", serde_json::json!("Text"), &[], serde_json::json!([])));
        package.insert_rule(rule("grit", serde_json::json!("Text"), &["GritShared"], serde_json::json!([])));
        package.insert_rule(rule("panache", serde_json::json!("Text"), &["GritShared"], serde_json::json!([])));
        package.insert_rule(rule("combined", serde_json::json!({"Number": {"Sum": [{"Var": "vpanache"}, {"Var": "vgrit"}]}}), &[], by("default", gate.clone())));
        package.insert_rule(rule("panache_points", serde_json::json!({"Number": {"Var": "vpanache"}}), &[], by("panache", serde_json::json!({"Not": gate}))));
        for (var, owner, points) in [("vgrit", "grit", 1), ("vpanache", "panache", 6)] {
            package.insert_var(
                serde_json::from_value::<VarTable>(serde_json::json!({
                    "var": var, "declared_by": [format!("book:class_feature:{owner}")], "provenance": {},
                    "contributions": [{"rule_id": format!("book:class_feature:{owner}"), "expr": {"Const": points}, "when": "Always"}]
                }))
                .unwrap(),
            );
        }
        package.finish();
        let render = |held: &[&str]| {
            let seed = HeldSeed { rule_ids: held.iter().map(|id| format!("book:class_feature:{id}")).collect(), ..Default::default() };
            let lines = render_sheet(&package, &seed, &CharacterFacts { level: 11, ..Default::default() });
            ["combined", "panache_points"].map(|id| lines.iter().find(|l| l.id == format!("book:class_feature:{id}")).map(|l| l.value.clone()))
        };
        assert_eq!(render(&["default", "grit", "panache"]), [Some(SheetLineValue::Resolved(7)), None], "one combined line, the pools' sum");
        assert_eq!(render(&["default", "panache"]), [None, Some(SheetLineValue::Resolved(6))], "panache alone reads as before");
    }

    fn rule_held(id: &str) -> Applies {
        holds(Holdable::Rule(id.into()))
    }

    /// Converts `token` on a feat `Limited Feat` of the made-up book, with every key of `known` a converted record
    /// `book:<kind>:<slug>` under its category.
    fn convert_with(known: &[(&str, &str, &str)], token: &str) -> Applies {
        let mut tree = tree_with_parent(&[]);
        tree.files.push(super::super::closure::LstFile {
            rel_path: "book/source.lst".into(),
            book: "book".into(),
            family: super::super::closure::FileFamily::Ability,
            is_pfs: false,
            lines: vec!["Limited Feat\tCATEGORY:FEAT".into()],
        });
        let mut index = CorpusIndex::default();
        for (category, key, id) in known {
            index.by_cat_key.insert((category.to_ascii_uppercase(), key.to_ascii_uppercase()), id.to_string());
        }
        let record = minimal_record("book:feat:limited_feat");
        let closure = Closure::default();
        let mut ctx = RecordCtx::new(&tree, &index, &record, &closure);
        convert_pre_token(&mut ctx, token).expect(token)
    }

    /// Reading 1 (`pu_feats.lst:19`, `acg_feats.lst:22`): a count above 1 over the record's own key is a limit on
    /// how often it is taken. It counts copies of this record, also when the key resolves to another book's printing
    /// (`botb_feats.lst:96`), and reads the same with `CHECKMULT`.
    #[test]
    fn a_count_over_the_records_own_key_is_a_limit_on_its_copies() {
        let copies = |op| Applies::Compare {
            lhs: Expr::HeldCount { pool: String::new(), filter: HeldFilter::Rule("book:feat:limited_feat".into()) },
            op,
            rhs: Expr::Const(3),
        };
        for id in ["book:feat:limited_feat", "other_book:feat:limited_feat"] {
            let known = [("FEAT", "Limited Feat", id)];
            assert_eq!(convert_with(&known, "!PREABILITY:3,CATEGORY=FEAT,Limited Feat"), copies(Cmp::Lt), "{id}");
            assert_eq!(convert_with(&known, "!PREABILITY:3,CHECKMULT,CATEGORY=FEAT,Limited Feat"), copies(Cmp::Lt), "{id}");
            assert_eq!(convert_with(&known, "PREABILITY:3,CATEGORY=FEAT,Limited Feat"), copies(Cmp::Gte), "{id}");
        }
        // Taken once only: the gate as it was.
        assert_eq!(
            convert_with(&[("FEAT", "Limited Feat", "book:feat:limited_feat")], "!PREABILITY:1,CATEGORY=FEAT,Limited Feat"),
            Applies::Not(Box::new(rule_held("book:feat:limited_feat")))
        );
    }

    /// Reading 2 (`cr_classes_prestige.lst`, Loremaster): a count above the number of types counts the held records
    /// of all the types together. At or below that number the gate stays as it was.
    #[test]
    fn a_count_above_its_types_counts_the_types_together() {
        let count = |tag: &str| Expr::HeldCount { pool: "feat".into(), filter: HeldFilter::Tag(tag.into()) };
        assert_eq!(
            convert_with(&[], "PREABILITY:3,CATEGORY=FEAT,TYPE=Metamagic,TYPE=ItemCreation"),
            Applies::Compare { lhs: Expr::Sum(vec![count("Metamagic"), count("ItemCreation")]), op: Cmp::Gte, rhs: Expr::Const(3) }
        );
        let tag = |tag: &str| holds(Holdable::RuleTag { pool: "feat".into(), tag: tag.into() });
        assert_eq!(
            convert_with(&[], "PREABILITY:2,CATEGORY=FEAT,TYPE=Metamagic,TYPE=ItemCreation"),
            Applies::AtLeast { n: 2, of: vec![tag("Metamagic"), tag("ItemCreation")] }
        );
    }

    /// Reading 3: the sheet does not count skills or weapon proficiencies by type, so a count over one type prints as
    /// one sentence that holds the count. A count of 1 stays as it was.
    #[test]
    fn a_skill_or_weapon_count_over_one_type_is_a_sentence_with_the_count() {
        assert_eq!(convert_with(&[], "PRESKILL:2,TYPE.Knowledge=4"), situational("requires 4 ranks in each of 2 knowledge skills"));
        assert_eq!(convert_with(&[], "PREWEAPONPROF:3,TYPE.Natural"), situational("requires 3 natural weapons"));
        assert_eq!(convert_with(&[], "PRESKILL:1,TYPE.Knowledge=4"), situational("requires 4 ranks in a knowledge skill"));
        assert_eq!(convert_with(&[], "PREWEAPONPROF:1,TYPE.Natural"), holds(Holdable::Proficiency(ProfRef::WeaponTag("Natural".into()))));
    }

    /// Reading 4: a count above the number of named items asks for every item listed.
    #[test]
    fn a_count_above_its_named_items_asks_for_all_of_them() {
        let known = [("FEAT", "Combat Expertise", "book:feat:combat_expertise"), ("FEAT", "Dodge", "book:feat:dodge")];
        assert_eq!(convert_with(&known, "PREABILITY:3,CATEGORY=FEAT,Combat Expertise"), rule_held("book:feat:combat_expertise"));
        assert_eq!(
            convert_with(&known, "PREABILITY:12,CATEGORY=FEAT,Combat Expertise,Dodge"),
            Applies::AtLeast { n: 2, of: vec![rule_held("book:feat:combat_expertise"), rule_held("book:feat:dodge")] }
        );
        assert!(matches!(convert_with(&[], "PRESKILL:4,Bluff=6,Disguise=8,Stealth=8"), Applies::AtLeast { n: 3, of } if of.len() == 3));
        assert!(matches!(convert_with(&[], "PREMULT:2,[PRESKILL:1,Bluff=11,Stealth=11]"), Applies::AtLeast { n: 1, of } if of.len() == 2));
    }

    /// Reading 5: the three item lists the pinned data misspells, each as its row means it. The same words under a
    /// count the list can meet are not touched.
    #[test]
    fn a_misspelt_item_list_reads_as_the_items_it_means() {
        let known = [
            ("SPECIAL ABILITY", "Rogue Talent ~ Minor Magic", "book:class_feature:minor_magic"),
            ("SPECIAL ABILITY", "Phantom Thief ~ Broad Education", "book:class_feature:broad_education"),
            ("SPECIAL ABILITY", "Smite Evil", "book:class_feature:hospitaler_smite_evil"),
            ("FEAT", "Spear Dancing Style", "book:feat:spear_dancing_style"),
            ("FEAT", "Two-Weapon Fighting", "book:feat:two_weapon_fighting"),
            ("FEAT", "Weapon Finesse", "book:feat:weapon_finesse"),
        ];
        assert_eq!(
            convert_with(&known, "PREABILITY:2,CATEGORY=Special Ability,Rogue Talent ~ Minor MagicPhantom Thief ~ Broad Education"),
            Applies::AtLeast { n: 2, of: vec![rule_held("book:class_feature:minor_magic"), rule_held("book:class_feature:broad_education")] }
        );
        assert_eq!(
            convert_with(&known, "PREABILITY:3,CATEGORY=FEAT,Spear Dancing Style,Two-Weapon Fighting Weapon Finesse"),
            Applies::AtLeast { n: 3, of: ["spear_dancing_style", "two_weapon_fighting", "weapon_finesse"].map(|s| rule_held(&format!("book:feat:{s}"))).to_vec() }
        );
        assert_eq!(
            convert_with(&known, "PREABILITY:2,CATEGORY=Special Ability,Smite Evil"),
            holds(Holdable::RuleTag { pool: "special_ability".into(), tag: "Smite Evil".into() })
        );
        assert_eq!(convert_with(&known, "PREABILITY:1,CATEGORY=Special Ability,Smite Evil"), rule_held("book:class_feature:hospitaler_smite_evil"));
    }
}

/// The converted data, read the way the app reads it: each gate that asked for more items than it listed now opens
/// for the character who meets it, or stops the pick it limits.
#[cfg(test)]
mod converted_count_gate_tests {
    use codex::rules_core::character_input::{AbilityScores, CharacterClassLevel, CharacterInput, ChosenCharacterState};
    use codex::rules_core::corpus_loader::live_sheet_rules;
    use codex::rules_core::feat_prereqs::converted_gate::{describe, verdicts, TermVerdict};
    use codex::rules_core::feat_prereqs::{character_prereq_facts, evaluate_feat_key_prerequisites, PrereqFacts};
    use codex::rules_core::sheet_rule::{
        evaluate_expr, held_set, render_sheet, var_id, CharacterFacts, EvalContext, Expr, HeldSeed, Rat, SheetRulePackage,
    };

    fn package() -> &'static SheetRulePackage {
        live_sheet_rules().expect("data/sheet_rules loads in a checkout")
    }

    fn input(class: &str, level: u8, feats: &[&str]) -> CharacterInput {
        CharacterInput {
            case_id: None,
            source_package_id: "count-gates".to_owned(),
            chosen: ChosenCharacterState {
                selected_traits: Vec::new(),
                race_id: "race:human".to_owned(),
                class_levels: vec![CharacterClassLevel { class_id: format!("class:{class}"), level }],
                ability_scores: AbilityScores { strength: 14, dexterity: 14, constitution: 14, intelligence: 14, wisdom: 14, charisma: 14 },
                selected_feats: feats.iter().map(|feat| (*feat).to_owned()).collect(),
                skill_allocations: Vec::new(),
                equipment_selections: Vec::new(),
                selected_choices: Vec::new(),
                spells_selected: Vec::new(),
                class_ability_activations: Vec::new(),
                ability_selections: Vec::new(),
            },
            selection_provenance: Vec::new(),
        }
    }

    fn facts(class: &str, level: u8, feats: &[&str]) -> PrereqFacts {
        character_prereq_facts(&input(class, level, feats)).expect("facts")
    }

    /// Why `feat` is refused to this character, or `None` when it is open.
    fn refusal(feat: &str, facts: &PrereqFacts) -> Option<String> {
        evaluate_feat_key_prerequisites(feat, facts).unwrap_or_else(|| panic!("{feat} is in the catalog")).unavailable_reason()
    }

    #[test]
    fn kobold_style_is_open_to_a_character_with_combat_expertise() {
        let small = |feats: &[&str]| {
            let mut halfling = input("fighter", 5, feats);
            halfling.chosen.race_id = "race:halfling".to_owned();
            refusal("Kobold Style", &character_prereq_facts(&halfling).expect("facts"))
        };
        assert_eq!(small(&["Combat Expertise"]), None);
        assert!(small(&[]).is_some_and(|why| why.contains("Combat Expertise")));
    }

    /// The sheet does not count skills by type, so the count is a sentence and refuses nobody.
    #[test]
    fn dilettante_prints_its_five_knowledge_skills_and_refuses_nobody() {
        assert_eq!(refusal("Dilettante", &facts("fighter", 1, &[])), None);
        let gate = &package().rule("seekers_of_secrets:feat:dilettante").expect("dilettante").applies;
        assert_eq!(describe(package(), gate), "requires 2 ranks in each of 5 knowledge skills");
    }

    #[test]
    fn protectors_strike_is_open_to_a_plain_paladin() {
        assert_eq!(refusal("Protector's Strike", &facts("paladin", 5, &[])), None);
        assert!(refusal("Protector's Strike", &facts("paladin", 4, &[])).is_some_and(|why| why.contains("base attack bonus")));
    }

    #[test]
    fn a_loremaster_needs_three_metamagic_or_item_creation_feats() {
        let feat_part = |feats: &[&str]| {
            let facts = facts("wizard", 10, feats);
            let gate = &package().rule("core_rulebook:class:loremaster").expect("loremaster").applies;
            let mut found: Vec<TermVerdict> = verdicts(package(), facts.held(), facts.facts(), gate)
                .into_iter()
                .filter(|v| matches!(v, TermVerdict::Met(w) | TermVerdict::Unmet(w) if w.contains("Metamagic")))
                .collect();
            assert_eq!(found.len(), 1, "one feat part: {found:?}");
            found.remove(0)
        };
        let three = feat_part(&["Empower Spell", "Extend Spell", "Silent Spell"]);
        assert!(matches!(three, TermVerdict::Met(_)), "three metamagic feats: {three:?}");
        let mixed = feat_part(&["Empower Spell", "Brew Potion", "Craft Wand"]);
        assert!(matches!(mixed, TermVerdict::Met(_)), "one metamagic and two item creation feats: {mixed:?}");
        for two in [&["Empower Spell", "Extend Spell"], &["Empower Spell", "Brew Potion"]] {
            assert!(feat_part(two).blocks(), "{two:?}");
        }
    }

    /// Both printings: each gate counts the copies of its own record. The character holds Combat Stamina by the id the
    /// gate names.
    #[test]
    fn a_fourth_extra_stamina_is_refused_and_the_third_is_not_and_prints() {
        for id in ["pathfinder_unchained:feat:extra_stamina", "blood_of_the_beast:feat:extra_stamina"] {
            let rule = package().rule(id).expect(id);
            let build = |copies: usize| {
                let mut seed = HeldSeed { rule_ids: vec!["pathfinder_unchained:feat:combat_stamina".into()], ..Default::default() };
                seed.rule_ids.extend(std::iter::repeat_n(id.to_string(), copies));
                (seed, CharacterFacts { level: 10, base_attack: 10, ..Default::default() })
            };
            let refused = |copies: usize| {
                let (seed, facts) = build(copies);
                verdicts(package(), &held_set(package(), &seed, &facts), &facts, &rule.applies).into_iter().filter(TermVerdict::blocks).collect::<Vec<_>>()
            };
            for copies in 0..=2 {
                assert_eq!(refused(copies), [], "{id}: pick {} is open", copies + 1);
            }
            assert_eq!(refused(3), [TermVerdict::Unmet("Extra Stamina held below 3".into())], "{id}: pick 4");
            let (seed, facts) = build(3);
            assert_eq!(render_sheet(package(), &seed, &facts).iter().filter(|l| l.id == id).count(), 1, "{id}: three copies held, one line");
        }
    }

    /// The same limit, read the way the add path reads it: from the character's feat list, which holds the newer printing
    /// of Combat Stamina than the one the gate names.
    #[test]
    fn the_feat_picker_offers_extra_stamina_three_times_and_refuses_the_fourth() {
        let refused = |copies: usize| {
            let mut feats = vec!["Combat Stamina"];
            feats.extend(std::iter::repeat_n("Extra Stamina", copies));
            refusal("Extra Stamina", &facts("fighter", 10, &feats))
        };
        assert_eq!([0, 1, 2].map(refused), [None, None, None]);
        assert!(refused(3).is_some_and(|why| why.contains("held below 3")), "{:?}", refused(3));
        assert!(refusal("Extra Stamina", &facts("fighter", 10, &[])).is_some_and(|why| why.contains("Combat Stamina")));
    }

    /// Each Terrain Mastery after the one that picked a terrain raises that terrain's bonus by 2
    /// (`FavoredTerrain5` = `FavoredTerrainCount*2-10`).
    #[test]
    fn favored_terrain_cold_moves_when_cold_is_the_fifth_mastery_or_a_later_one() {
        let bonus = |cold: u8, masteries: u8| {
            let id = |n| format!("ultimate_combat:class_feature:terrain_mastery_{n}");
            let mut seed = HeldSeed { rule_ids: (1..=masteries).map(id).collect(), ..Default::default() };
            seed.rule_ids.push("ultimate_combat:class_feature:terrain_mastery_tracker".into());
            seed.rule_ids.push("core_rulebook:class_feature:favored_terrain_cold".into());
            let mut facts = CharacterFacts { level: 20, ..Default::default() };
            for n in 1..=masteries {
                let terrain = if n == cold { "cold" } else { "desert" };
                facts.choices.insert(id(n), vec![(terrain.into(), terrain.into())]);
            }
            let held = held_set(package(), &seed, &facts);
            evaluate_expr(&Expr::Var(var_id("FavoredTerrainCold")), &held, package(), &facts, EvalContext::default())
        };
        for cold in 1..=9 {
            assert_eq!(bonus(cold, 10), Rat::int(i64::from(10 - cold) * 2), "Cold as mastery {cold} of 10");
        }
        assert_eq!([bonus(5, 5), bonus(5, 6)], [Rat::int(0), Rat::int(2)], "Cold as the fifth mastery, before and after the sixth");
    }
}
