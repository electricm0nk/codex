//! The formula-sheet engine's formulas (docs/packs/formulas.md): parse a formula and compute it
//! from the values a character has. A die is never rolled (decisions.md D-15): a formula that
//! holds one computes to print text.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

mod rows;
pub use rows::{Character, Part, Row, Sheet, pack_rows};

/// An exact number: a fraction kept in lowest terms, so `/` is exact division and `==` is exact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Num {
    n: i128,
    /// Always > 0.
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Num {
    fn new(n: i128, d: i128) -> Result<Self, ComputeError> {
        if d == 0 {
            return Err(ComputeError::DivideByZero);
        }
        let g = gcd(n, d) * d.signum();
        Ok(Self { n: n / g, d: d / g })
    }

    fn op(self, o: Op, r: Self) -> Result<Self, ComputeError> {
        let big = ComputeError::TooLarge;
        let (a, b) = (self, r);
        match o {
            Op::Add | Op::Sub => {
                let rn = if o == Op::Add { b.n } else { -b.n };
                let n =
                    a.n.checked_mul(b.d)
                        .zip(rn.checked_mul(a.d))
                        .ok_or(big.clone())?;
                Self::new(
                    n.0.checked_add(n.1).ok_or(big.clone())?,
                    a.d.checked_mul(b.d).ok_or(big)?,
                )
            }
            Op::Mul => Self::new(
                a.n.checked_mul(b.n).ok_or(big.clone())?,
                a.d.checked_mul(b.d).ok_or(big)?,
            ),
            Op::Div => Self::new(
                a.n.checked_mul(b.d).ok_or(big.clone())?,
                a.d.checked_mul(b.n).ok_or(big)?,
            ),
        }
    }

    fn floor(self) -> Self {
        Self {
            n: self.n.div_euclid(self.d),
            d: 1,
        }
    }

    fn is_negative(self) -> bool {
        self.n < 0
    }
}

impl From<i64> for Num {
    fn from(v: i64) -> Self {
        Self { n: v.into(), d: 1 }
    }
}

impl Ord for Num {
    fn cmp(&self, o: &Self) -> Ordering {
        // shortcut: i128 cross-multiplication overflows only past ~1e19 on each side; no sheet value nears it.
        (self.n * o.d).cmp(&(o.n * self.d))
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// `digits [ "." digits ]`, with an optional leading `-`.
impl FromStr for Num {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (neg, body) = s.strip_prefix('-').map_or((false, s), |b| (true, b));
        let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
        let digits = |p: &str| p.bytes().all(|c| c.is_ascii_digit());
        if whole.is_empty()
            || !digits(whole)
            || !digits(frac)
            || (body.contains('.') && frac.is_empty())
        {
            return Err("not a number");
        }
        let n: i128 = format!("{whole}{frac}")
            .parse()
            .map_err(|_| "a number too large")?;
        let d = 10i128
            .checked_pow(frac.len() as u32)
            .ok_or("a number too large")?;
        Self::new(if neg { -n } else { n }, d).map_err(|_| "not a number")
    }
}

/// A whole number as itself, a fraction as its decimal.
impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.d == 1 {
            write!(f, "{}", self.n)
        } else {
            write!(f, "{}", self.n as f64 / self.d as f64)
        }
    }
}

/// Why a formula could not be computed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComputeError {
    /// The character has no value of this name (written as in the formula).
    UnknownName(String),
    DivideByZero,
    TooLarge,
}

/// What a formula computes to: a number, or the print text of a formula that holds a die.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Computed {
    Number(Num),
    Print(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Func {
    Ceil,
    Floor,
    Round,
    Min,
    Max,
}

const FUNCTIONS: &[(&str, Func)] = &[
    ("ceil", Func::Ceil),
    ("floor", Func::Floor),
    ("round", Func::Round),
    ("min", Func::Min),
    ("max", Func::Max),
];

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(Num),
    /// A value as written, dots kept (`Oil.current`).
    Value(String),
    /// A die as written (`2d6`); the parser lets it stand only as a top-level summand.
    Die(String),
    Neg(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
}

/// A formula of formulas.md with no comparison.
#[derive(Debug, Clone, PartialEq)]
pub struct Formula(Expr);

/// A condition (an effect's `when`): a formula with exactly one comparison and no die.
#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    left: Expr,
    compare: &'static str,
    right: Expr,
}

const COMPARE: &[&str] = &["<=", ">=", "==", "!=", "<", ">"];

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Die(String),
    Num(Num),
    Name(String),
    Op(&'static str),
}

fn is_die(w: &str) -> bool {
    w.trim_start_matches(|c: char| c.is_ascii_digit())
        .strip_prefix('d')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn tokens(text: &str) -> Result<Vec<Tok>, &'static str> {
    const OPS: &[&str] = &[
        "<=", ">=", "==", "!=", "<", ">", "+", "-", "*", "/", "(", ")", ",", ".",
    ];
    let b = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b' ' {
            i += 1;
            continue;
        }
        let start = i;
        if word(b[i]) {
            while i < b.len() && word(b[i]) {
                i += 1;
            }
            let w = &text[start..i];
            if is_die(w) {
                out.push(Tok::Die(w.to_string()));
            } else if b[start].is_ascii_digit() {
                if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                    i += 1;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let num = text[start..i]
                    .parse()
                    .map_err(|_| "a number run into letters")?;
                out.push(Tok::Num(num));
            } else {
                out.push(Tok::Name(w.to_string()));
            }
            continue;
        }
        let op = OPS
            .iter()
            .find(|o| text[i..].starts_with(**o))
            .ok_or("a character the grammar does not use there")?;
        i += op.len();
        out.push(Tok::Op(op));
    }
    Ok(out)
}

struct Parser {
    t: Vec<Tok>,
    i: usize,
    /// Brackets and function calls open around the current token.
    depth: usize,
}

impl Parser {
    fn peek_op(&self, ops: &[&str]) -> Option<&'static str> {
        match self.t.get(self.i) {
            Some(Tok::Op(o)) if ops.contains(o) => Some(o),
            _ => None,
        }
    }

    fn sum(&mut self) -> Result<Expr, &'static str> {
        let mut e = self.summand()?;
        while let Some(o) = self.peek_op(&["+", "-"]) {
            self.i += 1;
            let op = if o == "+" { Op::Add } else { Op::Sub };
            e = Expr::Bin(op, Box::new(e), Box::new(self.summand()?));
        }
        Ok(e)
    }

    fn summand(&mut self) -> Result<Expr, &'static str> {
        if let Some(Tok::Die(d)) = self.t.get(self.i) {
            if self.depth > 0 {
                return Err("a die inside a bracket or a function");
            }
            let die = Expr::Die(d.clone());
            self.i += 1;
            if self.peek_op(&["*", "/"]).is_some() {
                return Err("a die in a product");
            }
            return Ok(die);
        }
        let mut e = self.unary()?;
        while let Some(o) = self.peek_op(&["*", "/"]) {
            self.i += 1;
            let op = if o == "*" { Op::Mul } else { Op::Div };
            e = Expr::Bin(op, Box::new(e), Box::new(self.unary()?));
        }
        Ok(e)
    }

    fn unary(&mut self) -> Result<Expr, &'static str> {
        if self.peek_op(&["-"]).is_some() {
            self.i += 1;
            return Ok(Expr::Neg(Box::new(self.atom()?)));
        }
        self.atom()
    }

    fn atom(&mut self) -> Result<Expr, &'static str> {
        let tok = self
            .t
            .get(self.i)
            .cloned()
            .ok_or("an operator with nothing after it")?;
        self.i += 1;
        match tok {
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::Die(_) if self.depth > 0 => Err("a die inside a bracket or a function"),
            Tok::Die(_) => Err("a die in a product"),
            Tok::Op("(") => {
                self.depth += 1;
                let e = self.sum()?;
                self.close()?;
                Ok(e)
            }
            Tok::Name(w)
                if self.peek_op(&["("]).is_some() && FUNCTIONS.iter().any(|f| f.0 == w) =>
            {
                let f = FUNCTIONS.iter().find(|f| f.0 == w).unwrap().1;
                self.i += 1;
                self.depth += 1;
                let mut args = vec![self.sum()?];
                while self.peek_op(&[","]).is_some() {
                    self.i += 1;
                    args.push(self.sum()?);
                }
                self.close()?;
                match (f, args.len()) {
                    (Func::Ceil | Func::Floor | Func::Round, 1) | (Func::Min | Func::Max, 2..) => {
                        Ok(Expr::Call(f, args))
                    }
                    (Func::Min | Func::Max, _) => Err("min and max take two or more arguments"),
                    _ => Err("ceil, floor and round take one argument"),
                }
            }
            Tok::Name(w) if FUNCTIONS.iter().any(|f| f.0 == w) => {
                Err("a function name with no ( after it")
            }
            Tok::Name(mut w) => {
                while self.peek_op(&["."]).is_some() {
                    self.i += 1;
                    let Some(Tok::Name(field)) = self.t.get(self.i) else {
                        return Err("a . with no field after it");
                    };
                    w = format!("{w}.{field}");
                    self.i += 1;
                }
                Ok(Expr::Value(w))
            }
            Tok::Op(_) => Err("an operator where a value belongs"),
        }
    }

    fn close(&mut self) -> Result<(), &'static str> {
        if self.peek_op(&[")"]).is_none() {
            return Err("an unclosed bracket");
        }
        self.i += 1;
        self.depth -= 1;
        Ok(())
    }
}

/// A left sum and, for a condition, its comparison and right sum.
type Parsed = (Expr, Option<(&'static str, Expr)>);

/// formulas.md "The grammar": `sum [ compare sum ]`.
fn parse_any(text: &str) -> Result<Parsed, &'static str> {
    let t = tokens(text)?;
    if t.is_empty() {
        return Err("an empty formula");
    }
    let mut p = Parser { t, i: 0, depth: 0 };
    let left = p.sum()?;
    let compare = match p.peek_op(COMPARE) {
        Some(c) => {
            p.i += 1;
            Some((c, p.sum()?))
        }
        None => None,
    };
    match p.t.get(p.i) {
        None => Ok((left, compare)),
        Some(Tok::Op(o)) if COMPARE.contains(o) => Err("more than one comparison"),
        Some(Tok::Op(")")) => Err("a ) with no ( before it"),
        Some(_) => Err("two values with no operator between them"),
    }
}

/// Parse a formula with no comparison (every formula field but an effect's `when`).
pub fn parse(text: &str) -> Result<Formula, &'static str> {
    match parse_any(text)? {
        (e, None) => Ok(Formula(e)),
        _ => Err("a comparison outside an effect's when"),
    }
}

/// Parse an effect's `when`: a formula with one comparison and no die.
pub fn parse_condition(text: &str) -> Result<Condition, &'static str> {
    match parse_any(text)? {
        (_, None) => Err("an effect's when is a condition and needs one comparison"),
        (l, Some((_, r))) if has_die(&l) || has_die(&r) => {
            Err("a condition cannot hold a die: the engine never rolls")
        }
        (left, Some((compare, right))) => Ok(Condition {
            left,
            compare,
            right,
        }),
    }
}

fn has_die(e: &Expr) -> bool {
    match e {
        Expr::Die(_) => true,
        Expr::Bin(_, l, r) => has_die(l) || has_die(r),
        _ => false,
    }
}

/// A computed total and the dice beside it, each with its sign (`true` = taken away).
type Sum = (Num, Vec<(bool, String)>);

fn eval(e: &Expr, read: &dyn Fn(&str) -> Option<Num>) -> Result<Sum, ComputeError> {
    let num = |e: &Expr| eval(e, read).map(|s| s.0);
    Ok(match e {
        Expr::Num(n) => (*n, vec![]),
        Expr::Value(w) => (
            read(w).ok_or_else(|| ComputeError::UnknownName(w.clone()))?,
            vec![],
        ),
        Expr::Die(d) => (Num::from(0), vec![(false, d.clone())]),
        Expr::Neg(x) => (Num::from(0).op(Op::Sub, num(x)?)?, vec![]),
        Expr::Bin(op, l, r) => {
            let (lt, mut dice) = eval(l, read)?;
            let (rt, rd) = eval(r, read)?;
            dice.extend(rd.into_iter().map(|(neg, d)| (neg != (*op == Op::Sub), d)));
            (lt.op(*op, rt)?, dice)
        }
        Expr::Call(f, args) => {
            let vals = args.iter().map(num).collect::<Result<Vec<_>, _>>()?;
            let x = vals[0];
            let half = Num { n: 1, d: 2 };
            let v = match f {
                Func::Floor => x.floor(),
                Func::Ceil => Num::from(0).op(Op::Sub, Num::from(0).op(Op::Sub, x)?.floor())?,
                Func::Round => x.op(Op::Add, half)?.floor(),
                Func::Min => vals.into_iter().min().unwrap(),
                Func::Max => vals.into_iter().max().unwrap(),
            };
            (v, vec![])
        }
    })
}

impl Formula {
    /// Compute from `read`, which gives a value by its name as written (`GRT`, `Oil.current`,
    /// `Pack_Frame.light`). A formula that holds a die gives its print text: the dice as written,
    /// then the rest computed (`d20 + GRT` with Grit 3 is `d20 + 3`).
    pub fn compute(&self, read: &dyn Fn(&str) -> Option<Num>) -> Result<Computed, ComputeError> {
        let (total, dice) = eval(&self.0, read)?;
        if dice.is_empty() {
            return Ok(Computed::Number(total));
        }
        let mut text = String::new();
        for (neg, d) in dice {
            text += &match (text.is_empty(), neg) {
                (true, false) => d,
                (true, true) => format!("-{d}"),
                (false, false) => format!(" + {d}"),
                (false, true) => format!(" - {d}"),
            };
        }
        if total.is_negative() {
            text += &format!(" - {}", Num::from(0).op(Op::Sub, total)?);
        } else if total != Num::from(0) {
            text += &format!(" + {total}");
        }
        Ok(Computed::Print(text))
    }
}

impl Condition {
    /// Whether the condition holds for the values `read` gives.
    pub fn holds(&self, read: &dyn Fn(&str) -> Option<Num>) -> Result<bool, ComputeError> {
        let l = eval(&self.left, read)?.0;
        let r = eval(&self.right, read)?.0;
        Ok(match self.compare {
            "<" => l < r,
            "<=" => l <= r,
            ">" => l > r,
            ">=" => l >= r,
            "==" => l == r,
            _ => l != r,
        })
    }
}

/// How the adds on one value stack (a derived value's `stacking`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stacking {
    /// Every add counts.
    #[default]
    Sum,
    /// Only the largest add counts.
    Highest,
}

impl FromStr for Stacking {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "sum" => Ok(Self::Sum),
            "highest" => Ok(Self::Highest),
            _ => Err("stacking is sum or highest"),
        }
    }
}

/// An effect of record.schema.json `$defs/effect`: while `when` holds, `set` replaces the value
/// or `add` adds to it; `cap` and `minimum` bound the value's result.
#[derive(Debug, Clone, PartialEq)]
pub struct Effect {
    pub target: String,
    set: bool,
    value: Expr,
    when: Option<Condition>,
    cap: Option<Expr>,
    minimum: Option<Expr>,
}

impl Effect {
    /// Parse an effect's fields as the record writes them (a plain number as its text).
    pub fn new(
        target: &str,
        op: &str,
        value: &str,
        when: Option<&str>,
        cap: Option<&str>,
        minimum: Option<&str>,
    ) -> Result<Self, &'static str> {
        let set = match op {
            "add" => false,
            "set" => true,
            _ => return Err("an effect's op is add or set"),
        };
        let number = |text: &str| {
            let Formula(e) = parse(text)?;
            if has_die(&e) {
                return Err("a die in an effect's value, cap or minimum: the engine never rolls");
            }
            Ok(e)
        };
        Ok(Self {
            target: target.to_string(),
            set,
            value: number(value)?,
            when: when.map(parse_condition).transpose()?,
            cap: cap.map(number).transpose()?,
            minimum: minimum.map(number).transpose()?,
        })
    }
}

impl Effect {
    /// Whether the effect counts while `when` holds: `Some((is_set, value))`, else `None`.
    pub fn counts(
        &self,
        read: &dyn Fn(&str) -> Option<Num>,
    ) -> Result<Option<(bool, Num)>, ComputeError> {
        if let Some(w) = &self.when
            && !w.holds(read)?
        {
            return Ok(None);
        }
        Ok(Some((self.set, eval(&self.value, read)?.0)))
    }
}

/// The value `target` takes from `base` under the effects on it whose `when` holds: the largest
/// `set` replaces the base, the adds stack by `stacking`, then the lowest `cap` and the highest
/// `minimum` bound the result (a minimum wins over a cap below it).
pub fn apply_effects(
    target: &str,
    base: Num,
    effects: &[Effect],
    stacking: Stacking,
    read: &dyn Fn(&str) -> Option<Num>,
) -> Result<Num, ComputeError> {
    let num = |e: &Expr| eval(e, read).map(|s| s.0);
    let (mut sets, mut adds, mut caps, mut minimums) = (vec![], vec![], vec![], vec![]);
    for e in effects.iter().filter(|e| e.target == target) {
        if let Some(w) = &e.when
            && !w.holds(read)?
        {
            continue;
        }
        let v = num(&e.value)?;
        if e.set {
            sets.push(v)
        } else {
            adds.push(v)
        }
        if let Some(c) = &e.cap {
            caps.push(num(c)?);
        }
        if let Some(m) = &e.minimum {
            minimums.push(num(m)?);
        }
    }
    let start = sets.into_iter().max().unwrap_or(base);
    let added = match stacking {
        Stacking::Sum => adds
            .into_iter()
            .try_fold(Num::from(0), |a, v| a.op(Op::Add, v))?,
        Stacking::Highest => adds.into_iter().max().unwrap_or(Num::from(0)),
    };
    let mut result = start.op(Op::Add, added)?;
    if let Some(c) = caps.into_iter().min() {
        result = result.min(c);
    }
    if let Some(m) = minimums.into_iter().max() {
        result = result.max(m);
    }
    Ok(result)
}

/// A two-value track of kinds/track.schema.json: a max from a number or a formula, and a current
/// side that starts at the max or at zero.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub name: String,
    max: Expr,
    start_zero: bool,
}

impl Track {
    /// Parse a track's `max` (a plain number as its text) and `start` (`max` when absent).
    pub fn new(name: &str, max: &str, start: Option<&str>) -> Result<Self, &'static str> {
        let Formula(max) = parse(max)?;
        if has_die(&max) {
            return Err("a die in a track's max: the engine never rolls");
        }
        let start_zero = match start.unwrap_or("max") {
            "max" => false,
            "zero" => true,
            _ => return Err("a track's start is max or zero"),
        };
        Ok(Self {
            name: name.to_string(),
            max,
            start_zero,
        })
    }

    /// The track's sides: the max computed from `read` and changed by the effects on
    /// `<name>.max`; the current side is `current` as written on the character, else the start,
    /// kept within zero and the max.
    pub fn compute(
        &self,
        current: Option<Num>,
        effects: &[Effect],
        read: &dyn Fn(&str) -> Option<Num>,
    ) -> Result<TrackView, ComputeError> {
        let name = self.name.replace(' ', "_");
        let base = eval(&self.max, read)?.0;
        let max = apply_effects(&format!("{name}.max"), base, effects, Stacking::Sum, read)?;
        let start = if self.start_zero { Num::from(0) } else { max };
        let current = current.unwrap_or(start).min(max).max(Num::from(0));
        Ok(TrackView { name, current, max })
    }
}

/// A track's two sides as computed for a character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackView {
    /// The name as a formula writes it (`_` for a space).
    pub name: String,
    pub current: Num,
    pub max: Num,
}

impl TrackView {
    /// The side a formula name reads: `<name>.current` or the bare `<name>` is the current side,
    /// `<name>.max` the max; any other name is not this track's.
    pub fn read(&self, w: &str) -> Option<Num> {
        match w.strip_prefix(self.name.as_str())? {
            "" | ".current" => Some(self.current),
            ".max" => Some(self.max),
            _ => None,
        }
    }
}

/// A slot container of kinds/slot_container.schema.json: a base that gives a number of slots
/// (a number or a formula) to worn records of the kinds it accepts.
#[derive(Debug, Clone, PartialEq)]
pub struct SlotContainer {
    pub name: String,
    slots: Expr,
    accepts: Vec<String>,
}

/// A record the character wears, as kinds/item.schema.json writes it: the container it fills
/// (`slot`), the slots it uses (`slot_cost`) and its numbers (`values`).
#[derive(Debug, Clone, PartialEq)]
pub struct Worn {
    pub kind: String,
    pub name: String,
    pub slot: String,
    pub slot_cost: u32,
    pub values: Vec<(String, Num)>,
}

impl SlotContainer {
    /// Parse a container's `slots` (a plain number as its text) and `accepts`.
    pub fn new(name: &str, slots: &str, accepts: &[&str]) -> Result<Self, &'static str> {
        let Formula(slots) = parse(slots)?;
        if has_die(&slots) {
            return Err("a die in a container's slots: the engine never rolls");
        }
        if accepts.is_empty() {
            return Err("a container accepts at least one kind");
        }
        Ok(Self {
            name: name.to_string(),
            slots,
            accepts: accepts.iter().map(|k| k.to_string()).collect(),
        })
    }

    /// The container as filled by the `worn` records that name it. A record of a kind it does
    /// not accept fills nothing; it and an over-full container are warning rows, not errors.
    pub fn compute(
        &self,
        worn: &[Worn],
        read: &dyn Fn(&str) -> Option<Num>,
    ) -> Result<SlotView, ComputeError> {
        let slots = eval(&self.slots, read)?.0;
        let mut warnings = vec![];
        let mut held = vec![];
        for w in worn.iter().filter(|w| w.slot == self.name) {
            if self.accepts.contains(&w.kind) {
                held.push(w.clone());
            } else {
                let takes = self.accepts.join(", ");
                warnings.push(format!(
                    "{} is a {}; {} takes {takes}",
                    w.name, w.kind, self.name
                ));
            }
        }
        let used = Num::from(held.iter().map(|w| i64::from(w.slot_cost)).sum::<i64>());
        if used > slots {
            warnings.push(format!(
                "{} holds {used} slots of gear; it has {slots}",
                self.name
            ));
        }
        Ok(SlotView {
            name: self.name.replace(' ', "_"),
            slots,
            used,
            held,
            warnings,
        })
    }
}

/// A slot container as filled for a character.
#[derive(Debug, Clone, PartialEq)]
pub struct SlotView {
    /// The name as a formula writes it (`_` for a space).
    pub name: String,
    pub slots: Num,
    pub used: Num,
    held: Vec<Worn>,
    /// One line per warning row: an over-full container, a record of a kind it does not accept.
    pub warnings: Vec<String>,
}

impl SlotView {
    /// `<name>.<field>`: the sum of `field` over the gear held in the container; gear that does
    /// not carry the field adds nothing, so an empty container reads 0. Any other name is not
    /// this container's.
    pub fn read(&self, w: &str) -> Option<Num> {
        let field = w.strip_prefix(self.name.as_str())?.strip_prefix('.')?;
        if field.contains('.') {
            return None;
        }
        let values = self.held.iter().flat_map(|h| &h.values);
        let mut sum = Num::from(0);
        for (_, v) in values.filter(|(k, _)| k == field) {
            sum = sum.op(Op::Add, *v).ok()?;
        }
        Some(sum)
    }
}
