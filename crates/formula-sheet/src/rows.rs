//! A whole pack's explanation rows (technical-design §5): every ability, derived value, track
//! side and slot container of a character, each as `{id, label, value, parts}`. The sheet tab and
//! the print show these rows and derive no number of their own (R-7).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    ComputeError, Computed, Effect, Num, Op, SlotContainer, SlotView, Stacking, Track, TrackView,
    Worn, apply_effects, eval, parse,
};

/// A character's choices: each ability's chosen score by the ability's name, the records picked
/// at each pick list by the list's name, and each track's current side as written on the sheet.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Character {
    pub abilities: BTreeMap<String, i64>,
    pub picks: BTreeMap<String, Vec<String>>,
    pub track_current: BTreeMap<String, i64>,
}

/// One explanation row. `id` is the record's name, with `.current` or `.max` for a track's side,
/// `.slots` or `.used` for a slot container's count and `.warning.<n>` for its warnings; `value`
/// is the number as printed, or a die formula's print text (a warning's is `warning`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub id: String,
    pub label: String,
    pub value: String,
    pub parts: Vec<Part>,
}

/// One step of how a row's value came to be: its base, an effect, a minimum, a worn record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub label: String,
    pub value: String,
}

/// The rows, and one line per value that could not be computed (that value has no row).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sheet {
    pub rows: Vec<Row>,
    pub errors: Vec<String>,
}

fn under(name: &str) -> String {
    name.replace(' ', "_")
}

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

fn num_of(v: &Value) -> Option<Num> {
    v.is_number().then(|| v.to_string().parse().ok()).flatten()
}

/// A formula field as its text: a plain number is written as its digits.
fn text_of(v: &Value) -> Option<String> {
    v.as_str()
        .map(str::to_string)
        .or_else(|| v.is_number().then(|| v.to_string()))
}

fn part(label: impl Into<String>, value: impl ToString) -> Part {
    Part {
        label: label.into(),
        value: value.to_string(),
    }
}

fn row(
    id: impl Into<String>,
    label: impl Into<String>,
    value: impl ToString,
    parts: Vec<Part>,
) -> Row {
    Row {
        id: id.into(),
        label: label.into(),
        value: value.to_string(),
        parts,
    }
}

/// Why a unit has no rows yet: it reads a name not computed yet (it waits for the next pass),
/// or it cannot be computed at all.
enum Fail {
    Wait(String),
    Error(String),
}

impl From<ComputeError> for Fail {
    fn from(e: ComputeError) -> Self {
        match e {
            ComputeError::UnknownName(n) => Self::Wait(n),
            ComputeError::DivideByZero => Self::Error("a division by zero".into()),
            ComputeError::TooLarge => Self::Error("a number too large".into()),
        }
    }
}

impl From<String> for Fail {
    fn from(e: String) -> Self {
        Self::Error(e)
    }
}

impl From<&str> for Fail {
    fn from(e: &str) -> Self {
        Self::Error(e.into())
    }
}

/// The character's side of the computation, fixed before the first value computes.
struct Ctx<'a> {
    character: &'a Character,
    /// Each effect of a picked record, with that record's name.
    effects: Vec<(String, Effect)>,
    plain: Vec<Effect>,
    worn: Vec<Worn>,
    /// Pick lists (`_` for a space) to the records picked there.
    picked: BTreeMap<String, Vec<&'a Value>>,
}

/// What the engine has computed so far.
#[derive(Default)]
struct Known {
    values: BTreeMap<String, Num>,
    tracks: Vec<TrackView>,
    slots: Vec<SlotView>,
}

/// What one unit computed: its rows, and what a formula may read of it from now on.
enum Done {
    Values(Vec<Row>, Vec<(String, Num)>),
    Track(Vec<Row>, TrackView),
    Slot(Vec<Row>, SlotView),
}

impl Ctx<'_> {
    fn read(&self, known: &Known, w: &str) -> Option<Num> {
        if let Some(v) = known.values.get(w) {
            return Some(*v);
        }
        if let Some(v) = known.tracks.iter().find_map(|t| t.read(w)) {
            return Some(v);
        }
        if let Some(v) = known.slots.iter().find_map(|s| s.read(w)) {
            return Some(v);
        }
        // `<pick list>.<field>`: the field (or `values` field) summed over the records picked there.
        let (head, field) = w.split_once('.')?;
        let mut sum = None;
        for r in self.picked.get(head)? {
            if let Some(v) = r
                .get(field)
                .or_else(|| r.get("values")?.get(field))
                .and_then(num_of)
            {
                sum = Some(sum.unwrap_or(Num::from(0)).op(Op::Add, v).ok()?);
            }
        }
        sum
    }

    /// The effects on `target` that hold, as parts that give `apply_effects`' value from `base`:
    /// the largest set as `= n`, each add that counts as `+n`/`-n` (under `highest` stacking only
    /// the largest), then `cap` or `minimum` with its value when that bound changed the value.
    fn effect_parts(
        &self,
        target: &str,
        base: Num,
        stacking: Stacking,
        read: &dyn Fn(&str) -> Option<Num>,
    ) -> Result<Vec<Part>, Fail> {
        let mut parts = vec![];
        let mut set: Option<(&str, Num)> = None;
        let mut adds: Vec<(&str, Num)> = vec![];
        let (mut cap, mut minimum): (Option<Num>, Option<Num>) = (None, None);
        for (source, e) in self.effects.iter().filter(|(_, e)| e.target == target) {
            match e.counts(read)? {
                Some((true, v)) => {
                    if set.is_none_or(|(_, s)| v > s) {
                        set = Some((source, v));
                    }
                }
                Some((false, v)) => adds.push((source, v)),
                None => continue,
            }
            if let Some(c) = &e.cap {
                let c = eval(c, read)?.0;
                cap = Some(cap.map_or(c, |k| k.min(c)));
            }
            if let Some(m) = &e.minimum {
                let m = eval(m, read)?.0;
                minimum = Some(minimum.map_or(m, |k| k.max(m)));
            }
        }
        if let Some((s, v)) = set {
            parts.push(part(s, format!("= {v}")));
        }
        if stacking == Stacking::Highest {
            adds = adds.into_iter().max_by_key(|a| a.1).into_iter().collect();
        }
        let mut value = set.map_or(base, |s| s.1);
        for (_, v) in &adds {
            value = value.op(Op::Add, *v)?;
        }
        parts.extend(adds.into_iter().map(|(s, v)| {
            part(
                s,
                if v.is_negative() {
                    v.to_string()
                } else {
                    format!("+{v}")
                },
            )
        }));
        // The same order as apply_effects: the lowest cap, then the highest minimum (which wins).
        if let Some(c) = cap.filter(|c| *c < value) {
            value = c;
            parts.push(part("cap", c));
        }
        if let Some(m) = minimum.filter(|m| *m > value) {
            parts.push(part("minimum", m));
        }
        Ok(parts)
    }

    fn ability(
        &self,
        r: &Value,
        name: &str,
        read: &dyn Fn(&str) -> Option<Num>,
    ) -> Result<Done, Fail> {
        let key = under(name);
        let base = Num::from(
            *self
                .character
                .abilities
                .get(name)
                .ok_or_else(|| format!("the character has no score for {name}"))?,
        );
        let value = apply_effects(&key, base, &self.plain, Stacking::Sum, read)?;
        let mut parts = vec![part("chosen", base)];
        parts.extend(self.effect_parts(&key, base, Stacking::Sum, read)?);
        let mut names = vec![(key, value)];
        if let Some(a) = str_of(r, "abbreviation") {
            names.push((a.to_string(), value));
        }
        Ok(Done::Values(vec![row(name, name, value, parts)], names))
    }

    fn derived(
        &self,
        r: &Value,
        name: &str,
        read: &dyn Fn(&str) -> Option<Num>,
    ) -> Result<Done, Fail> {
        let key = under(name);
        let (how, text) = match r.get("by_choice") {
            Some(bc) => {
                let step = under(str_of(bc, "step").unwrap_or_default());
                let formulas = bc.get("formulas").and_then(Value::as_object);
                let (chosen, text) = self
                    .character
                    .picks
                    .iter()
                    .filter(|(k, _)| under(k) == step)
                    .flat_map(|(_, v)| v)
                    .find_map(|c| Some((c, formulas?.get(c)?.as_str()?)))
                    .ok_or_else(|| format!("no choice at {step} names one of its formulas"))?;
                (format!("{chosen}: {text}"), text.to_string())
            }
            None => {
                let text = r.get("formula").and_then(text_of).ok_or("no formula")?;
                let how = str_of(r, "formula_text").map_or_else(|| text.clone(), str::to_string);
                (how, text)
            }
        };
        let label = str_of(r, "sheet_label").unwrap_or(name);
        let formula = parse(&text).map_err(|why| format!("the formula {text}: {why}"))?;
        let base = match formula.compute(read)? {
            // A die formula is print text (D-15): no effect or minimum applies to it.
            Computed::Print(p) => {
                return Ok(Done::Values(
                    vec![row(name, label, &p, vec![part(how, &p)])],
                    vec![],
                ));
            }
            Computed::Number(n) => n,
        };
        let stacking = str_of(r, "stacking").map_or(Ok(Stacking::Sum), str::parse)?;
        let mut value = apply_effects(&key, base, &self.plain, stacking, read)?;
        let mut parts = vec![part(how, base)];
        parts.extend(self.effect_parts(&key, base, stacking, read)?);
        if let Some(m) = r.get("minimum").and_then(num_of)
            && m > value
        {
            value = m;
            parts.push(part("minimum", m));
        }
        Ok(Done::Values(
            vec![row(name, label, value, parts)],
            vec![(key, value)],
        ))
    }

    fn track(
        &self,
        r: &Value,
        name: &str,
        read: &dyn Fn(&str) -> Option<Num>,
    ) -> Result<Done, Fail> {
        let max = r.get("max").and_then(text_of).ok_or("no max")?;
        let track = Track::new(name, &max, str_of(r, "start"))?;
        let current = self
            .character
            .track_current
            .get(name)
            .map(|c| Num::from(*c));
        let view = track.compute(current, &self.plain, read)?;
        let base = match parse(&max)?.compute(read)? {
            Computed::Number(n) => n,
            Computed::Print(_) => unreachable!("Track::new refuses a die"),
        };
        // A plain-number max is its own explanation; a formula max shows what it computed.
        let mut parts = match r["max"].is_string() {
            true => vec![part(max, base)],
            false => vec![],
        };
        parts.extend(self.effect_parts(
            &format!("{}.max", under(name)),
            base,
            Stacking::Sum,
            read,
        )?);
        let rows = vec![
            row(
                format!("{name}.current"),
                format!("{name} current"),
                view.current,
                vec![],
            ),
            row(
                format!("{name}.max"),
                format!("{name} max"),
                view.max,
                parts,
            ),
        ];
        Ok(Done::Track(rows, view))
    }

    fn slot(
        &self,
        r: &Value,
        name: &str,
        read: &dyn Fn(&str) -> Option<Num>,
    ) -> Result<Done, Fail> {
        let slots = r.get("slots").and_then(text_of).ok_or("no slots")?;
        let accepts: Vec<&str> = r
            .get("accepts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let view = SlotContainer::new(name, &slots, &accepts)?.compute(&self.worn, read)?;
        let how = match r["slots"].is_string() {
            true => vec![part(slots, view.slots)],
            false => vec![],
        };
        let held = self
            .worn
            .iter()
            .filter(|w| w.slot == name && accepts.contains(&w.kind.as_str()))
            .map(|w| part(w.name.as_str(), w.slot_cost))
            .collect();
        let mut rows = vec![
            row(
                format!("{name}.slots"),
                format!("{name} slots"),
                view.slots,
                how,
            ),
            row(
                format!("{name}.used"),
                format!("{name} used"),
                view.used,
                held,
            ),
        ];
        rows.extend(view.warnings.iter().enumerate().map(|(i, w)| {
            row(
                format!("{name}.warning.{}", i + 1),
                w.as_str(),
                "warning",
                vec![],
            )
        }));
        Ok(Done::Slot(rows, view))
    }
}

/// Every ability, derived value (not text-only), track and slot container of `records`, as rows
/// for `character`: that kind order, each kind in pack order. Effects count from the records the
/// character picked; a picked record with a `slot` is worn there. A value is computed once every
/// value it reads is, so the pack's order does not matter; a loop, or a name nothing gives, is an
/// error line, and the rest still compute.
pub fn pack_rows(records: &[Value], character: &Character) -> Sheet {
    let of = |kind: &'static str| {
        records
            .iter()
            .filter(move |r| str_of(r, "kind") == Some(kind))
    };
    let mut errors = vec![];

    let mut picked: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for step in of("creation_step") {
        let pieces = step.get("pieces").and_then(Value::as_array);
        for piece in pieces.into_iter().flatten() {
            let (Some("pick_list"), Some(list)) = (str_of(piece, "piece"), str_of(piece, "name"))
            else {
                continue;
            };
            let kinds: Vec<&str> = match piece.get("from") {
                Some(Value::Array(ps)) => ps.iter().filter_map(|p| str_of(p, "kind")).collect(),
                Some(f) => str_of(f, "kind").into_iter().collect(),
                None => vec![],
            };
            for chosen in character.picks.get(list).into_iter().flatten() {
                let found = records.iter().find(|r| {
                    str_of(r, "name") == Some(chosen.as_str())
                        && str_of(r, "kind").is_some_and(|k| kinds.contains(&k))
                });
                match found {
                    Some(r) => picked.entry(under(list)).or_default().push(r),
                    None => {
                        errors.push(format!("pick {list}: {chosen} is no record it picks from"))
                    }
                }
            }
        }
    }

    // An effect on an ability written by its abbreviation targets the ability's name.
    let abbreviations: BTreeMap<&str, String> = of("ability")
        .filter_map(|a| Some((str_of(a, "abbreviation")?, under(str_of(a, "name")?))))
        .collect();
    let mut effects = vec![];
    for r in picked.values().flatten() {
        let source = str_of(r, "name").unwrap_or_default();
        for e in r
            .get("effects")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let text = |k: &str| e.get(k).and_then(text_of);
            let target = str_of(e, "target").unwrap_or_default();
            let target = abbreviations.get(target).map_or(target, String::as_str);
            let effect = Effect::new(
                target,
                str_of(e, "op").unwrap_or_default(),
                &text("value").unwrap_or_default(),
                text("when").as_deref(),
                text("cap").as_deref(),
                text("minimum").as_deref(),
            );
            match effect {
                Ok(effect) => effects.push((source.to_string(), effect)),
                Err(why) => errors.push(format!("{source}: an effect on {target}: {why}")),
            }
        }
    }
    let worn = picked
        .values()
        .flatten()
        .filter_map(|r| {
            let values = r.get("values").and_then(Value::as_object);
            Some(Worn {
                kind: str_of(r, "kind")?.to_string(),
                name: str_of(r, "name")?.to_string(),
                slot: str_of(r, "slot")?.to_string(),
                slot_cost: r
                    .get("slot_cost")
                    .and_then(Value::as_u64)
                    .map_or(1, |c| c as u32),
                values: values
                    .into_iter()
                    .flatten()
                    .filter_map(|(k, v)| Some((k.clone(), num_of(v)?)))
                    .collect(),
            })
        })
        .collect();
    let ctx = Ctx {
        character,
        plain: effects.iter().map(|(_, e)| e.clone()).collect(),
        effects,
        worn,
        picked,
    };

    let computes_a_number = |r: &&Value| {
        r.get("text_only") != Some(&Value::Bool(true))
            && (r.get("formula").is_some() || r.get("by_choice").is_some())
    };
    let units: Vec<(&str, &Value)> = of("ability")
        .map(|r| ("ability", r))
        .chain(
            of("derived_value")
                .filter(computes_a_number)
                .map(|r| ("derived_value", r)),
        )
        .chain(of("track").map(|r| ("track", r)))
        .chain(of("slot_container").map(|r| ("slot_container", r)))
        .collect();

    let mut known = Known::default();
    let mut done: Vec<Vec<Row>> = vec![vec![]; units.len()];
    let mut waiting: Vec<(usize, String)> = (0..units.len()).map(|i| (i, String::new())).collect();
    // Each pass computes what it can; a value reading one not computed yet waits for the next
    // pass. A pass that computes nothing ends it: what still waits is a loop or a name nothing gives.
    loop {
        let before = waiting.len();
        let mut still = vec![];
        for (i, _) in waiting {
            let (kind, r) = units[i];
            let name = str_of(r, "name").unwrap_or_default();
            let read = |w: &str| ctx.read(&known, w);
            let result = match kind {
                "ability" => ctx.ability(r, name, &read),
                "derived_value" => ctx.derived(r, name, &read),
                "track" => ctx.track(r, name, &read),
                _ => ctx.slot(r, name, &read),
            };
            match result {
                Ok(Done::Values(rows, names)) => {
                    known.values.extend(names);
                    done[i] = rows;
                }
                Ok(Done::Track(rows, view)) => {
                    known.tracks.push(view);
                    done[i] = rows;
                }
                Ok(Done::Slot(rows, view)) => {
                    known.slots.push(view);
                    done[i] = rows;
                }
                Err(Fail::Wait(n)) => still.push((i, n)),
                Err(Fail::Error(why)) => errors.push(format!("{kind}:{name}: {why}")),
            }
        }
        let progress = still.len() < before;
        waiting = still;
        if waiting.is_empty() || !progress {
            break;
        }
    }
    for (i, n) in waiting {
        let (kind, r) = units[i];
        let name = str_of(r, "name").unwrap_or_default();
        errors.push(format!(
            "{kind}:{name}: reads {n}, which nothing on the character gives (no such value, or a loop)"
        ));
    }
    Sheet {
        rows: done.into_iter().flatten().collect(),
        errors,
    }
}
