# Rule packs

A **rule pack** is a game system that does not ship with the app. It is one file, `<pack_id>-<version>.codexpack`,
published as a GitHub repo's release or handed over as a file. Anyone may write a pack, give it away or sell it;
the app itself is always free. A pack is **data only**: records, a sheet layout, a sheet form and images, never
code ([safety.md](safety.md)).

These pages are the rules a pack follows, **rules 1.1**. The rules are JSON Schema (2020-12) files under
[schema/](schema); the pages explain them. One checker, the crate `crates/codex-pack`, holds a pack to them: the same
answer for a pack maker and for the app.

## The three layers

1. **The file** — a gzip tar with `MANIFEST.json`, one `<kind>.json` array per kind of record, an optional
   `layout/sheet.json`, an optional sheet form (`form/sheet.pdf`, one PDF, with its field map `form/fields.json`),
   optional PNG or JPEG images, and a SHA-256 list of its members (`SHA256SUMS`).
2. **The records** — every record shares one envelope ([schema/record.schema.json](schema/record.schema.json):
   `kind`, `name`, `source_page`, `text`, `choices`, `effects`, pointers to other records). The kinds the engine
   reads have their own schema under [schema/kinds/](schema/kinds); any other kind is carried as text.
3. **The sheet** — numbers come from formulas the `formula-sheet` engine computes ([formulas.md](formulas.md));
   build steps become the screens that make a character ([build-steps.md](build-steps.md)); the layout places
   pieces on the printed sheet ([sheet-layout.md](sheet-layout.md)). A pack that carries a sheet form prints by
   filling the form instead: a map fills text fields, may name one widget of a field, and fills check boxes and groups of
   check boxes up to a number. The [example pack](example) has a small form with one check box and one group, built by
   `scripts/build_example_form.py`.

## The three kinds of pack maker

- **By hand** — write the JSON in an editor, with the schemas beside you. Start from the [example pack](example).
- **By forms** — a tool that reads the schemas and draws a form for each kind. The JSON Schema is that tool's door;
  any form tool that reads 2020-12 schemas works.
- **By an AI** — hand an AI the page [ai-start-here.md](ai-start-here.md). It says what to read, in which order,
  and the loop to follow.

Whichever way, the pack is done when the checker passes it.

## The loop: build → check → fix

1. **Build** the pack file from a source folder (the [example pack](example) is one: `MANIFEST.json`, the
   `<kind>.json` files, `layout/sheet.json`).
2. **Check** it with the checker, `codex-pack-check`. It reports every error at once, one line each:
   `<member>:<record>:<field>: <what is wrong>. Fix: <how>`.
3. **Fix** each line and check again, until the report is empty.

## The checker

One program checks a pack the same way the app does: `codex-pack-check`. Install it from a tagged
commit of this repo:

```bash
cargo install --locked --git https://github.com/electricm0nk/codex.git --tag <release tag> codex-pack
```

or, from a checkout of this repo, `cargo install --locked --path crates/codex-pack`.

Run it on a built pack or on a pack's source folder:

```bash
codex-pack-check my-pack-0.1.0.codexpack
codex-pack-check src/
```

A source folder is built first the way a pack's build does: every file beneath it by its path, a
fresh `SHA256SUMS`, a repeatable gzip tar. The checker prints one line per error,
`<member>:<record>:<field>: <what is wrong>. Fix: <how>`, every error and not only the first, then
`<path>: <N> errors` on stderr. It exits 0 when the pack has no error, 1 when it has any, and 2 when
the path cannot be read.

`codex-pack-check docs/packs/example` checks the invented example pack and prints `0 errors`.

## Read in this order

1. This page.
2. [safety.md](safety.md) — the limits, what the checker refuses, and what never goes in a pack.
3. [versions.md](versions.md) — `rules_version`, and what a minor and a major may change.
4. [schema/manifest.schema.json](schema/manifest.schema.json) and
   [schema/record.schema.json](schema/record.schema.json), then the kinds under [schema/kinds/](schema/kinds).
5. [formulas.md](formulas.md) — the formula grammar.
6. [build-steps.md](build-steps.md) — how build steps become the screens that make a character.
7. [sheet-layout.md](sheet-layout.md) — the printed sheet's pieces and its 12-column grid.
8. The [example pack](example) — an invented game that uses all of the above.

For an AI: [ai-start-here.md](ai-start-here.md).
