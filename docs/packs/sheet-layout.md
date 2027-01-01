# Sheet layout (rules 1.2)

A pack may say how its printed sheet looks, in one member of the pack file: `layout/sheet.json`. The layout lists
**pages**; each page lists **pieces**, each with a place on a **12-column grid**. The app turns the layout into the
same printed-sheet document every sheet uses and prints it through the shared print frame; the sheet tab shows the
same layout on screen. The schema is `schema/layout.schema.json`; every example here is invented, and the schema's
example layouts are in `schema/examples/` (`layout-*.json`). The test `scripts/tests/test_pack_sheet_layout.py`
checks that the table below and the schema list the same pieces, that the schema's grid is the print grid, and that
the example below passes.

Since rules 1.1 a pack may instead, or as well, carry its printed sheet as a **sheet form**: one PDF form and a map
saying what fills each of its fields ([The sheet form](#the-sheet-form)).

A layout is data, never code: it places pieces, and it never computes a number. Every number on the sheet is an
engine explanation row (`number`) or the current and maximum of a track (`track`), both worked out by the engine.

## The file

| Field | Meaning |
|---|---|
| `pages` | the sheet's pages, in print order; at least one, at most 50 |
| `pages[].title` | optional: printed at the top of the page |
| `pages[].pieces` | the page's pieces, in print order; at least one |

Nothing else may sit at the top of the file; a misspelt field is refused at check time.

## The grid

Each piece has a `place`:

| Field | Meaning |
|---|---|
| `x` | the first column, 0 to 11 |
| `span` | how many columns wide, 1 to 12; `x + span` is at most 12 (the schema refuses a piece past the last column, at its `span`) |
| `under` | optional, `true`: stacked under the piece before it, in that piece's cell (give the same `x` and `span`) |
| `row_span` | optional: how many grid rows the cell is tall (default 1) |

Pieces fill a page's grid row by row, left to right, in the order listed. Each piece starts where the one before it
in its row ended, and a row is filled to column 12 before the next row starts: `{x: 0, span: 4}`,
`{x: 4, span: 8}` is one full row; a piece across the whole page is `{x: 0, span: 12}`. The print refuses a layout
that leaves a gap in a row or starts a piece out of order, naming the piece.

## The sheet pieces

Every piece names its kind in `piece`, has a `place`, and may have a `heading` printed above it. A piece is closed:
a field its piece does not have is refused.

| Piece | Prints | Its own fields |
|---|---|---|
| `text` | fixed words, as they stand (a section title, a short note) | `text` |
| `number` | one engine explanation row: its label and value | `row` (the row's id); optional `label` in place of the row's own |
| `box_group` | a row of empty boxes the player writes or ticks in | `boxes` (how many, 1 to 100); optional `label` |
| `track` | a track's current and maximum, with room to write the current | `track` (a pointer to a `track` record) |
| `list` | a line for each record of the named kinds the character has | `kinds` (one or more kind names); optional `blank_lines` (empty lines after, 0 to 50) |
| `image` | a picture from the pack | `image`: a member under `images/`, a PNG or JPEG name with no folder (`images/crest.png`) |
| `rule_text` | a record's text, as printed in its book | `record` (a pointer to the record) |

`piece` must be one of the seven. A layout naming any other piece fails the checker **at that piece**
(`/pages/<n>/pieces/<m>/piece`). A new piece is a new rules version (`versions.md`).

A pointer (`track`, `record`) is the record envelope's pointer, `{kind, name}`; the checker refuses one that names
no record of the pack. An image names a member of the pack, never a web address or a file outside it.

## The foot line

The foot of every page of a pack's sheet prints the pack's **name, version, maker and licence line**, from the
pack's `MANIFEST.json`. The app prints it; a layout cannot set, move or remove it (a `foot` field is refused).

## The sheet form

Added in rules 1.1. A pack may hold **one** PDF form, its printed sheet, at the fixed member path `form/sheet.pdf`,
and a **field map** at `form/fields.json`. A PDF at any other path is refused as a second form (`ReadError::ExtraForm`,
[safety.md](safety.md)), so a pack never holds two. The map's schema is `schema/form.schema.json`.

The map holds at least one of four shapes: `fields`, `widgets`, `groups` and (rules 1.2) `marks`.

**`fields`** names form fields, each by its full name in the form, and says what fills each (every widget of the
field) with **exactly one** of:

| Field | Fills the form field with |
|---|---|
| `row` | one engine explanation row's value (the row's id), as the `number` piece prints it |
| `track` | a track's current and maximum (a pointer to a `track` record), as the `track` piece prints it |
| `kinds` | the records of the named kinds the character has, a line each, as the `list` piece prints them |

The map is data, never code: like a layout, it computes nothing; every value it fills is an engine row or a track
the engine worked out. A form field the map does not name stays empty for the player to write in. A field mapped to
two things, or to none, is refused at that field (`LinkError::FormMap`).

**A widget and its index.** A form field shows on the page through its widgets; one field name may sit on several
boxes, and a value set by name shows in every one. A widget is named by the field's full name and its **index**: its
place among the field's widgets in the field's `/Kids` array, from 0. A field that is its own widget has one widget,
index 0. The checker and the print read the index from one definition (`codex_pack::form_fields`), so they never
count differently.

**`widgets`** is a list of entries, each filling **one widget** of a text field: `field` (the full name), `widget`
(the index) and `fill` (one `row`, `track` or `kinds`, as above). It sets that widget's appearance only, not the
field's value, so the field's other widgets stay as they are.

**`groups`** is a list of check box groups, each with `boxes` (one or more, left to right) and `fill` (a `row` or a
`track`, never `kinds`). Box *i*, counting from 1, is on when *i* is at most the number: the row's value, or the
track's current (to fill to a track's maximum, name the row `<track>.max`). A single box is a group of one: on when
the number is 1 or more. A box names a check box `field` and, optionally, one `widget` of it: with `widget`, that
widget's state only; without it, the whole field and every widget. A printed box made of two widgets with two names
is two check box fields: the map names the one it sets, and the other keeps the form's own state.

**`marks`** (added in rules 1.2) is a list of spots where the app draws marks of its own on a page of the form:
marks that are page content, not form fields, so a form needs no box for them and no field changes. Each entry has
`page` (from 1), `x` and `y` (the first mark's centre, in points from the page's lower left corner), `shape` (`dot`, a
filled circle; `box`, a filled square; `cross`), `size` (a mark's width and height in points, 8 when not given),
`max` (the most marks the spot holds, 1 to 1,000) and `fill` (a `row` or a `track`, never `kinds`). The app draws as
many marks as the number, the row's value or the track's current, the first at `x`, `y` and each next one 1.5 sizes
to its right. A number below 0, past `max` or not whole draws no mark (or `max` marks, past it), and the whole value
prints on the added page with a warning, as for a group. The checker places all `max` marks, so every one the print
can draw lies on the page.

**The checker refuses**, each at `form/fields.json::<path>` (`widgets/0`, `groups/1/boxes/2`) with a fix:

| Refusal | When |
|---|---|
| `LinkError::FormNoSuchField` | an entry or box names a field the form does not have; any entry when the pack has no form |
| `LinkError::FormNoSuchWidget` | a widget index the field does not have |
| `LinkError::FormFieldKind` | a `widgets` entry on a field that is not text; a box that is not a check box, or a check box widget with no single on state in its appearance |
| `LinkError::FormWidgetTwice` | one widget filled by two entries: a `fields` entry and a `widgets` entry on one field, two `widgets` entries on one widget, one box in two groups or twice in one, a whole-field box and a box naming one of its widgets |
| `LinkError::FormNoSuchTarget` | a fill naming a row, track or kind the pack does not have |
| `LinkError::FormMarkPlace` | a `marks` entry on a page the form does not have (`marks/0/page`), or one whose marks, all `max` of them, do not lie inside its page (`marks/0`) |
| `LinkError::FormMap` | a break of the schema: a group filled from `kinds`, a group with no box, a `widgets` entry with no `widget`, a mark with no `max` or a shape other than `dot`, `box` and `cross`, a map with none of the four shapes |

A `fields` entry naming a check box passes the checker, as it always has; the print stops on it (below).

The checker reads the form as data and refuses the whole pack, naming the form and the fix, if the form can do
anything ([safety.md](safety.md)): a script or an XFA form (`ReadError::FormScript`), a link or another action that
leaves the file (`ReadError::FormLink`), an embedded file (`ReadError::FormEmbeddedFile`), a launch action or an action
it runs by itself, on open or on a field (`ReadError::FormLaunch`), or if it is not a PDF a reader opens, or is
encrypted (`ReadError::FormNotPdf`). Every object of the form is looked at, those packed in compressed object
streams too. A map entry must name a field the form has, by its full name `parent.child`
(`LinkError::FormNoSuchField`), and a row, track or kind the pack has (`LinkError::FormNoSuchTarget`). A form with no
map passes: every field stays empty. A map with no form is refused.

**A pack with both a form and a layout:** the form prints (it is the printed sheet), and the layout still draws the
sheet tab on screen. A pack with a form and no layout prints the form and shows the default sheet on screen.

Invented, and checked by the test:

```json
{
  "fields": {
    "Box 1": { "row": "Grit" },
    "Box 2": { "track": { "kind": "track", "name": "Oil" } },
    "Box 3": { "kinds": ["item"] }
  },
  "widgets": [
    { "field": "Notes", "widget": 2, "fill": { "row": "Wits" } }
  ],
  "groups": [
    { "boxes": [ { "field": "Tick 1" }, { "field": "Tick 2" }, { "field": "Pair", "widget": 0 } ],
      "fill": { "track": { "kind": "track", "name": "Oil" } } },
    { "boxes": [ { "field": "Tick 3" } ], "fill": { "row": "Oil.max" } }
  ],
  "marks": [
    { "page": 1, "x": 340, "y": 630, "shape": "dot", "max": 12, "fill": { "row": "Stamina" } }
  ]
}
```

**How the form prints.** Print fills a copy of the form and saves it as the sheet PDF; the pack's form is not changed.
Each mapped field gets its value (the field's `V`) and an appearance drawn in the standard Helvetica font, so every
viewer and printer shows the same text: a `row` is the row's value (`not computed` when the engine gave none), a
`track` is `current / max`, a `kinds` entry is the names of the records the character picked, one line each in a
multi-line field and joined by `, ` in a one-line field. The print computes nothing. Only text fields are filled by
name: a `fields` entry naming a check box, a choice or a signature field stops the print with that field's name.

- **One widget.** A `widgets` entry draws its value as the appearance of that one widget only, by the same rule as a
  field (its size, `…`, the added page, a warning naming `<field> (widget <n>)`). The field's value (`V`) is not
  written, so the field's other widgets stay as they are.
- **Check boxes and groups.** A group's number is its engine row's value, or its track's current (`<name>.current`).
  Box *i*, counted from 1 left to right, is on when *i* is at most the number: its widget's appearance state (`/AS`)
  is the widget's on state; every other box is `/Off`. A box ref without `widget` sets the field's value and every
  widget of the field; a box ref with `widget` sets that widget only. A single box is a group of one: on at 1, and
  a larger number marks it and warns as below. The marks follow the character: change the track's current and the
  marked boxes move.
- **A number the group cannot show** is never dropped silently. Not a whole number (`not computed`, `2.5`) or below 0:
  no box is marked. More than the group's boxes: every box is marked. In each case the value prints whole on the added
  page, under the group's first field name, and the print returns a warning naming the group (`groups/<n>`) and the
  page.
- **`NeedAppearances`.** The filled copy sets `/NeedAppearances false` in the form's `/AcroForm`, so a viewer draws the
  appearances the print wrote and does not rebuild them from the field values (a rebuild would draw a field's value
  into a widget the map left alone).

The widget index the print uses is the checker's own (`codex_pack::form_fields`), so the two never count widgets
differently. The form's own page size is kept; the Paper choice does not apply to a form. A character outside the font's Western set prints as
`?` in the appearance; the field's value keeps it.

**A value longer than its field** is never cut silently. The rule: the field keeps its size (the form's own, or, for
a field whose size is 0, "fit", the largest that fits its height, at most 12 points; 9 for a multi-line field); it
shows the start of the value that fits, ending in `…`; the whole value prints on a page added after the form's own
pages, under "Values longer than their field on the sheet", with the field's name; and the print returns a warning
naming the field and that page. A form whose values all fit gets no added page.

**The foot line on a form.** Every page of a filled form, and every added page, carries the foot line (below) at the
foot of the page, at most 6 points and smaller when the line is wider than the page. It is drawn as a locked note
that prints, with its own appearance, so the form's pages and their resources are not changed. It may print over
the form's own art near the page's lower edge.

The form is at most 100 MB, and the whole pack file, the form included, at most 500 MB ([safety.md](safety.md)).

## A pack with no layout

A pack with no `layout/sheet.json` and no sheet form gets the default sheet: every row of every ability, derived value and track,
then the lists.

## An example layout

Invented, and checked by the test:

```json
{
  "pages": [
    {
      "title": "The Lamplighter",
      "pieces": [
        { "piece": "image", "place": { "x": 0, "span": 3 }, "image": "images/crest.png" },
        { "piece": "text", "place": { "x": 3, "span": 9 }, "heading": "Who", "text": "Name, calling and town" },
        { "piece": "number", "place": { "x": 0, "span": 4 }, "row": "Grit" },
        { "piece": "number", "place": { "x": 0, "span": 4, "under": true }, "row": "Stamina", "label": "Stamina" },
        { "piece": "track", "place": { "x": 4, "span": 4 }, "heading": "Oil", "track": { "kind": "track", "name": "Oil" } },
        { "piece": "box_group", "place": { "x": 8, "span": 4 }, "label": "Wounds", "boxes": 5 },
        { "piece": "list", "place": { "x": 0, "span": 12 }, "heading": "Gear", "kinds": ["item"], "blank_lines": 3 }
      ]
    },
    {
      "title": "Rules at hand",
      "pieces": [
        { "piece": "rule_text", "place": { "x": 0, "span": 12 }, "record": { "kind": "ability", "name": "Grit" } }
      ]
    }
  ]
}
```

## What the checker refuses

- a piece the rules do not have, at `/pages/<n>/pieces/<m>/piece`;
- a piece past the grid's last column, at its `place/span`;
- a field a piece, a place, a page or the file does not have (a `foot` among them);
- an image that is not a PNG or JPEG member under `images/`;
- a PDF anywhere but `form/sheet.pdf`;
- a sheet form that holds a script, a link out of the file, an embedded file or a launch or open action, or that is
  not a PDF a reader opens;
- a field map that does not follow `schema/form.schema.json`, at the field that breaks it;
- a field map entry naming a field the form does not have, or a row, track or kind the pack does not have;
- a `widgets` entry or group box naming a widget the field does not have, a field of the wrong kind, or a widget
  another entry fills.
