# AI: start here

You are making a **rule pack**: a game system the app does not ship with, written as data. This page tells you what
to read, in which order, and how to work. Follow it exactly; when it and another page disagree, the schemas under
[schema/](schema) win, because the checker reads them.

## Read, in this order

1. [README.md](README.md) — what a pack is: the file, the records, the sheet.
2. [safety.md](safety.md) — the limits and every thing the checker refuses. Read all of it before you write a line.
3. [versions.md](versions.md) — set `rules_version` to `1.1` (a pack of `1.0` still loads).
4. [schema/manifest.schema.json](schema/manifest.schema.json), [schema/record.schema.json](schema/record.schema.json)
   and every schema under [schema/kinds/](schema/kinds). The `description` of each field says what it holds.
5. [formulas.md](formulas.md) — the only grammar a formula may use.
6. [build-steps.md](build-steps.md) and [sheet-layout.md](sheet-layout.md).
7. The [example pack](example) — copy its shape; never copy its content into a real pack.

## From a book to a pack

1. **Check the right to share.** Write the licence into `MANIFEST.json` (`license`) and the maker (`maker`). Put
   in the pack only what that licence lets the maker give away or sell.
2. **List the kinds.** Read the book's character rules and sort what you find into kinds: abilities
   (`ability`), numbers worked out from others (`derived_value`), things that go up and down in play (`track`),
   the steps that make a character (`creation_step`), places gear is worn or carried (`slot_container`), gear
   (`item`), tables (`rules_table`), and fields on the printed sheet (`sheet_field`). Anything else is a record of
   its own kind, carried as text (`text_only: true`).
3. **Write the records**, one `<kind>.json` array per kind, each record with its `name` and the `source_page` it
   came from. Write a rule's number as a formula ([formulas.md](formulas.md)); a die stays a die in the text, the app
   prints it and never rolls it.
4. **Point, do not copy.** A record that uses another names it with a pointer `{kind, name}`. If you cannot find
   the record a pointer needs, mark it `unresolved: true` with a `transcription_note`; never invent one.
5. **Write the build steps** in the order the book makes a character ([build-steps.md](build-steps.md)).
6. **Lay out the sheet** if the book has one ([sheet-layout.md](sheet-layout.md)); without a layout the pack gets the
   default sheet.
7. **Add a sheet form** only if the book's own sheet is a fillable PDF and the licence lets the pack carry it:
   one PDF at `form/sheet.pdf` and a map `form/fields.json` from a form field to an engine row, a track or a kind. A map may also name one widget
   of a text field, and fill check boxes: a group of boxes (a single box is a group of one) filled left to right up to an
   engine row's number or a track's current ([sheet-layout.md](sheet-layout.md), "The sheet form"). The pack then says
   rules `1.1`. The example pack's form is a small one to copy the shape from; it has one check box and one group.
8. **Count** each kind into the manifest's `kinds`.

## The loop: build → check → fix

1. **Build** the pack's source folder: `MANIFEST.json`, the `<kind>.json` files, `layout/sheet.json`, images.
2. **Check** it. The checker prints every error, one line each:
   `<member>:<record>:<field>: <what is wrong>. Fix: <how>`.
3. **Fix** exactly what each line says, then check again. Repeat until the report is empty. Do not stop at the
   first clean file: the pack is done only when the whole pack passes.

The checker is `codex-pack-check`; [README.md](README.md) has its install line. Run it on the source folder
(`codex-pack-check <folder>`): it builds the pack the way a pack's build does and checks it. It exits 0 when the
pack has no error, 1 when it has any, and 2 when the path cannot be read.

## What never goes in a pack

- Code of any kind: no script, macro or program. A formula is data in a fixed grammar.
- A web address the app would follow, or a file path outside the pack.
- A key, a password or a token.
- A number the app should roll, or play it should simulate: the pack states the rule; the app prints it.
- Text the licence does not cover.
- A made-up record to fill a gap: mark the gap `unresolved` and say why.

[safety.md](safety.md) has the full list, each with the checker error that refuses it.
