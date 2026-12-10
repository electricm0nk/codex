# Formulas (rules 1.0)

A formula is a string in a pack record that the `formula-sheet` engine reads to compute a number for the sheet.
This page is the whole grammar. Every example on it is invented; the test
`scripts/tests/test_pack_formula_grammar.py` parses every row of the two example tables below, so a row added
here is a row tested.

## Where a formula may stand

| Record field | Schema |
|---|---|
| `formula` of a `derived_value` (the one place a die may stand) | `kinds/derived_value.schema.json` |
| each value of `by_choice.formulas` of a `derived_value` (a die may stand here too) | `kinds/derived_value.schema.json` |
| `max` of a `track` (or a plain number; no die) | `kinds/track.schema.json` |
| `slots` of a `slot_container` (or a plain number; no die) | `kinds/slot_container.schema.json` |
| `value`, `cap`, `minimum` of an effect (or a plain number; no die) | `record.schema.json` `$defs/effect` |
| `when` of an effect (a condition: a formula with one comparison and no die) | `record.schema.json` `$defs/effect` |

A die stands only in a derived value's `formula` or a `by_choice` formula: there the sheet prints the die beside
the total. Every other field must give a number, and the engine never rolls, so it cannot compute `d6 + 1` as a
track's `max`, a container's `slots` or an effect's `value`, `cap` or `minimum`, and it cannot decide
`d20 >= GRT` as a condition. The pack checker refuses a die in each of these fields.

Every one of these fields uses `record.schema.json#/$defs/formula`. Its `pattern` lets through only the
characters this grammar uses (letters, digits, `_ . + - * / ( ) ,`, `< > = !` and spaces), so a stray quote, a
`^`, a `%` or a link is refused by the schema alone. The pattern cannot count brackets or order tokens; the full
grammar below is checked by the pack checker (E2) and parsed by the engine (E3).

## The grammar

```text
formula   = sum [ compare sum ]          (a comparison only in an effect's `when`)
compare   = "<" | "<=" | ">" | ">=" | "==" | "!="
sum       = summand { ("+" | "-") summand }
summand   = die | product                (a die only at the top level, see "Dice")
product   = unary { ("*" | "/") unary }
unary     = [ "-" ] atom
atom      = number | call | value | "(" sum ")"
call      = function "(" sum { "," sum } ")"
function  = "ceil" | "floor" | "round"   (one argument)
          | "min" | "max"                (two or more arguments)
value     = name { "." name }
name      = letter-or-_ { letter | digit | "_" }
number    = digits [ "." digits ]
die       = [ digits ] "d" digits        (for example d6, 2d10)
```

Spaces between tokens do not matter. `*` and `/` bind tighter than `+` and `-`; equal operators work left to
right. `/` is exact division: a formula that needs a whole number says how to round (`ceil`, `floor`, `round`).
`round` rounds a half up. The function names and any word of the shape of a die (`d4`, `d20`) are reserved: no
value may be named by one.

## Names

A name reads a value the character has. The pack checker (E2) refuses a formula whose name it cannot find.

| Written | Reads |
|---|---|
| `GRT` or `Grit` | an ability, by its `abbreviation` or its `name` |
| `Stamina` | a derived value, by its `name` |
| `Oil.current`, `Oil.max` | a two-value track's current side or its max; `Oil` alone is the current side |
| `Pack_Frame.light` | a field from `values` of the item worn in a slot (here the slot `Pack Frame`) |
| `Calling.reach` | a field of the record chosen at a build step (here the step `Calling`) |

A name with a space is written with `_` in the space's place (`Pack Frame` is `Pack_Frame`). Names are matched
as written: `GRT` and `grt` are two names.

## Dice

A die (`d6`, `2d10`) is legal only as a whole term added or taken away at the top level (`d20 + GRT`), and only in
a derived value's `formula` or a `by_choice` formula. The engine never rolls it (decisions.md D-15): it computes
the rest of the formula and prints the die beside the total, so `d20 + GRT` with Grit 3 prints `d20 + 3`. A die
inside a bracket, a function or a product is refused. So is a die in any other field: a condition (an effect's
`when`), which the engine could not decide without a roll, and a field that must give a number (an effect's
`value`, `cap` or `minimum`, a track's `max`, a container's `slots`), which the engine could not compute.

## The engine's needs, shape by shape

Each row of the needs table in the package intake, and where a pack writes it. A row that is not a formula
shape names the record field or schema that carries it instead.

| Need | How a pack writes it | Invented example |
|---|---|---|
| `+ - * /` | operators | `GRT + WIT * 2` |
| round up / round down | `ceil`, `floor`, `round` | `ceil((GRT + WIT) / 2)` |
| min, max | `min`, `max` | `min(GRT, WIT)` |
| floor value (never below N) | `max(N, …)`, or a derived value's `minimum` | `max(1, GRT - 2)` |
| read a field of worn gear | `<slot>.<field>` | `8 - Pack_Frame.light` |
| pick a term by an earlier choice | `<step>.<field>`, or a derived value's `by_choice` map (E1.1) | `Calling.reach + 1` |
| effects: add, set, cap, minimum, condition | an effect's `op`, `value`, `cap`, `minimum`; `when` is a condition | `Oil.current < 3` |
| highest-of / worst-once over many sources | `max(…)` / `min(…)`, or a derived value's `stacking: highest` | `max(GRT, WIT, 2)` |
| two-value track; read the current side | `<track>.current`, `<track>.max` | `Oil.max - Oil.current` |
| a track max lowered for good by other records | an effect on `<track>.max` with `op: add` and a negative value | `-2` |
| slot containers | not a formula: the `slot_container` kind (E1.1); an item's `slot` and `slot_cost` | — |
| growth by spending points | not in rules 1.0: growth after creation is later (decisions.md D-14) | — |
| more than one build method, each an ordered step list | not a formula: build steps, `build-steps.md` (E1.3) | — |
| fixed kits with either/or picks; money budgets | not a formula: a record's `choices`; an item's `price` | — |
| repeatable write-in entries; roll tables whose result is text | not a formula: text-only records and `rules_table` | — |
| a die in a printed rule | a top-level die term, printed and never rolled | `d20 + WIT` |

## Accepted examples

| Formula | Shape |
|---|---|
| `4` | a number |
| `2.5` | a number with a fraction |
| `GRT` | an ability by abbreviation |
| `Stamina` | a derived value by name |
| `GRT + WIT * 2` | precedence |
| `(GRT + WIT) / 2` | brackets, exact division |
| `ceil((GRT + WIT) / 2)` | round up |
| `floor(GRT / 3)` | round down |
| `round(WIT / 2)` | round, a half up |
| `min(GRT, WIT)` | smaller of two |
| `max(1, GRT - 2)` | a floor value |
| `max(GRT, WIT, 2)` | highest of many |
| `-GRT + 4` | unary minus |
| `Oil.current` | a track's current side |
| `Oil.max - Oil.current` | both sides of a track |
| `8 - Pack_Frame.light` | a field of worn gear |
| `Calling.reach + 1` | a field of the record chosen at a build step |
| `grit_score + lantern_level` | snake-case names |
| `Oil.current < 3` | a condition (an effect's `when`) |
| `GRT >= WIT + 1` | a condition with a sum |
| `d20 + WIT` | a die, printed not rolled |
| `GRT + 2d6 - 1` | a die between other terms |

## Rejected examples

| Formula | Why |
|---|---|
| `GRT +` | an operator with nothing after it |
| `(GRT + WIT` | an unclosed bracket |
| `GRT WIT` | two values with no operator |
| `ceil(GRT, WIT)` | `ceil` takes one argument |
| `max(GRT)` | `max` takes two or more |
| `2 * d6` | a die in a product |
| `ceil(d6 / 2)` | a die inside a function |
| `GRT < WIT < 3` | more than one comparison |
| `Oil.` | a `.` with no field after it |
| `GRT ^ 2` | `^` is not an operator |
