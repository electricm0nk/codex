# Build steps (rules 1.0)

A pack says how a character is made with `creation_step` records. The app draws one screen per step, in `order`,
from generic **screen pieces**: the pack describes its screens as data, never as code. The schema is
`schema/kinds/creation_step.schema.json`; every example here is invented, and the schema's example pieces are in
`schema/examples/` (`creation-step-*.json`). The test `scripts/tests/test_pack_build_steps.py` checks that the
table below and the schema list the same pieces.

Making a character runs the steps to the end of creation. Growth after creation (spending points later) is not a
build step in rules 1.0.

## A step

| Field | Meaning |
|---|---|
| `kind` | `creation_step` |
| `name` | the screen's title |
| `order` | where the step stands, from 1; unique within the pack |
| `text` | the rule as printed, shown at the top of the screen |
| `pieces` | what the screen asks for, top to bottom; at least one, unless the step is text-only |
| `text_only` | `true`: the step takes nothing; the screen shows its `text` (a last "you are done" page, for one) |
| `effects` | values the step sets or changes with no question asked (the record envelope's effects) |

A step may carry other fields (a page reference, a note); like every record, a field no schema names is printed as
text and never computed. A **piece** is closed: a field its piece does not have is refused, so a misspelling is
found at check time.

## How a step names a piece

Each entry of `pieces` names its piece in `piece` and its label in `name`:

```json
{ "piece": "pick_list", "name": "Calling", "from": { "kind": "calling" } }
```

`piece` must be one of the six below. A step whose shape no piece covers fails the checker **at that piece**
(`/pieces/<n>/piece`), so the gap is found when the pack is checked, not on a player's screen. A new piece is a new
rules version (`versions.md`).

`name` is unique within its step. A formula reads the record picked by a `pick_list` by the piece's name
(`formulas.md`, "a field of the record chosen at a build step").

## The screen pieces

| Piece | The screen shows | Fields (besides `piece`, `name` and an optional help `text`) |
|---|---|---|
| `pick_list` | a list of records; the player picks `count` of them | `from` (required: `{ "kind": … }` for every record of a kind, or a list of `{kind, name}` pointers); `count` (default 1); `where` (a limit in words, printed above the list); `optional` (`true`: the player may pick none) |
| `point_buy` | one row per target with − and + buttons and the points left | `points` (required); `targets` (required, the same shape as `from`); `range` (required, `{min, max}`); `cost` (a pointer to a `rules_table` giving each value's cost; without it each step above `range.min` costs 1) |
| `array_assignment` | the fixed `values`, each dropped on one target | `values` (required, numbers); `targets` (required); `range` |
| `rolled_value` | `count` boxes the player types into, with the `dice` and `steps` printed; each value is then placed on one target | `targets` (required); `count` (default 1); `dice` (printed, as `2d6` or `d10`); `steps` (how to turn the roll into the value, printed in order); `range` (the typed value must fall inside it) |
| `kit_or_money` | two options: take the ready-made kit, or a budget to buy gear | `kit` (required: `text`, and `from_choice`, the name of a `pick_list` of this or an earlier step whose chosen record lists the kit); `money` (required: `amount`, `unit`, `text`, and `buys`, the most of each kind the budget may buy) |
| `text_box` | a box the player writes in | `lines` (default 1: the box's height on the screen and the sheet) |

### Values: one method of several

`point_buy`, `array_assignment` and `rolled_value` set values. When a step has two or more of them, they are
**methods**: the screen offers them side by side and the player uses exactly one. Each target takes one value.

### The app never rolls

A `rolled_value` prints the dice and the steps; the player rolls at the table and types the result. The app checks
the typed value against `range` and nothing else. The same rule holds for a die in a formula (`formulas.md`,
"Dice"): it is printed, never rolled.

## What the checker refuses

| The pack has | The checker refuses it at |
|---|---|
| a piece not in the table above | `/pieces/<n>/piece` (`enum`) |
| a step with no `pieces` that is not `text_only` | the step (`required`: `pieces`, or `text_only: true`) |
| a field a piece does not have | `/pieces/<n>` (`additionalProperties`) |
| a `pick_list` whose `from` names no record | the pointer (the checker's links check, not the schema) |

## An invented example

A four-step game: a text and pick screen, a values screen with three methods, a gear screen, and a last page.

```json
[
  { "kind": "creation_step", "name": "Who You Are", "order": 1,
    "pieces": [
      { "piece": "text_box", "name": "Name" },
      { "piece": "pick_list", "name": "Calling", "from": { "kind": "calling" } } ] },
  { "kind": "creation_step", "name": "Abilities", "order": 2,
    "pieces": [
      { "piece": "point_buy", "name": "Spend Points", "points": 8,
        "targets": { "kind": "ability" }, "range": { "min": 1, "max": 6 } },
      { "piece": "array_assignment", "name": "Fixed Spread", "values": [5, 4, 3, 2],
        "targets": { "kind": "ability" } },
      { "piece": "rolled_value", "name": "Roll Each", "count": 4, "dice": "2d6",
        "steps": ["Roll 2d6.", "Halve the total, rounding up."],
        "targets": { "kind": "ability" }, "range": { "min": 1, "max": 6 } } ] },
  { "kind": "creation_step", "name": "Gear", "order": 3,
    "pieces": [
      { "piece": "kit_or_money", "name": "Starting Gear",
        "kit": { "text": "The kit your calling lists.", "from_choice": "Calling" },
        "money": { "amount": 40, "unit": "pennies", "buys": [{ "kind": "tool", "count": 1 }] } } ] },
  { "kind": "creation_step", "name": "Set Out", "order": 4, "text_only": true,
    "text": "Print your sheet; the road is waiting." }
]
```
