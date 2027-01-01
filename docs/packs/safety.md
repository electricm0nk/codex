# Safety (rules 1.2)

A pack is **data only**. The app reads it and draws a sheet from it; nothing in a pack is ever run, opened, followed
or fetched. This page lists the limits and every thing the pack checker refuses. The checker is the crate
`crates/codex-pack`; each rule below names the error it reports, as `<Error>::<Kind>` in
[`crates/codex-pack/src/lib.rs`](../../crates/codex-pack/src/lib.rs). The test
`scripts/tests/test_pack_rule_docs.py` checks that every rule here names a check the checker has, and that every
check the checker has is named here or in [versions.md](versions.md).

**One bad thing refuses the whole pack.** The checker reports every error it finds, not the first, one line each:
`<member>:<record>:<field>: <what is wrong>. Fix: <how>`. A pack with any error is refused whole: nothing of it is loaded.

## The limits

| Limit | Value |
|---|---|
| the pack file, and everything it unpacks to | 500 MB |
| one image | 5 MB |
| the sheet form `form/sheet.pdf` | 100 MB |
| all records of the pack together | 20,000 records |

The sheet form also counts toward the pack's 500 MB. Its own limit is lower because the checker loads the whole form
to read every object of it; 100 MB holds a real form of 58 MB as it is. The limits are the manifest schema's `x-limits` ([schema/manifest.schema.json](schema/manifest.schema.json)). They
change only with a new rules version ([versions.md](versions.md)).

## The rules

The checker runs in three passes: it reads the file, then checks the manifest and the records, then the links
between them.

| Rule | Check |
|---|---|
| The pack file is at most 500 MB | `ReadError::PackTooLarge` |
| It unpacks to at most 500 MB (a small file cannot inflate past the limit) | `ReadError::UnpackedTooLarge` |
| It is a gzip tar (`<pack_id>-<version>.codexpack`) | `ReadError::NotGzipTar` |
| Every member path stays inside the pack: no leading `/`, no `..`, no `\` and no drive letter | `ReadError::UnsafePath` |
| No member is a link (symbolic or hard) | `ReadError::Link` |
| Every member is JSON (`.json`), PNG (`.png`), JPEG (`.jpg`, `.jpeg`), the SHA list or the one sheet form `form/sheet.pdf` (rules 1.1, [sheet-layout.md](sheet-layout.md)); nothing else, no script, no program | `ReadError::NotData` |
| A pack holds at most one sheet form, at `form/sheet.pdf`: a PDF (`.pdf`) at any other path is a second form | `ReadError::ExtraForm` |
| The sheet form is at most 100 MB | `ReadError::FormTooLarge` |
| The sheet form is a PDF by its bytes (it starts with `%PDF-`), a PDF reader opens it, and it is not encrypted | `ReadError::FormNotPdf` |
| The sheet form holds no script: no `/JS` or `/JavaScript` key, no `JavaScript` or `RichMediaExecute` action, no XFA form (`/XFA`), no PostScript object (`/Subtype /PS`) | `ReadError::FormScript` |
| The sheet form holds no link or other action that leaves the file or plays media: no `/URI` key, no `URI`, `GoToR`, `GoToE`, `GoToDp`, `SubmitForm`, `ImportData`, `Thread`, `Sound`, `Movie`, `Rendition` or `GoTo3DView` action, no file specification (`/Type /Filespec`) without its file inside. A link to a place in the form itself (`GoTo`, `Named`) passes | `ReadError::FormLink` |
| The sheet form holds no embedded file or media: no `/EmbeddedFiles` or `/EF` key, no `/Type /EmbeddedFile`, no `FileAttachment`, `RichMedia`, `3D`, `Sound`, `Movie` or `Screen` annotation | `ReadError::FormEmbeddedFile` |
| The sheet form holds no launch action and no action it runs by itself: no `Launch` action, no `/OpenAction` (on open) and no `/AA` (on a page, a field or the file) | `ReadError::FormLaunch` |
| No member is in the pack twice | `ReadError::DuplicateMember` |
| One image is at most 5 MB | `ReadError::ImageTooLarge` |
| An image's bytes are the type its name says | `ReadError::ImageBytesNotItsType` |
| The pack holds the SHA list `SHA256SUMS` | `ReadError::ShaListMissing` |
| Each line of the SHA list is `<sha256 hex>  <member>`, as `sha256sum` writes it | `ReadError::ShaListMalformed` |
| The SHA list names every member | `ReadError::ShaNotListed` |
| The SHA list names no member the pack lacks | `ReadError::ShaListedButAbsent` |
| Every member's SHA-256 matches the list | `ReadError::ShaMismatch` |
| The pack holds `MANIFEST.json` | `ManifestError::Missing` |
| The manifest is JSON | `ManifestError::NotJson` |
| The manifest names its maker, not blank; the info screen and the foot of every printed sheet show it | `ManifestError::MakerMissing` |
| The manifest gives the licence, as text or an SPDX id plus its text, not blank | `ManifestError::LicenseMissing` |
| The manifest follows [schema/manifest.schema.json](schema/manifest.schema.json) (`pack_id`, `version`, `engine`, `kinds`, no other field) | `ManifestError::Schema` |
| Each `<kind>.json` member is JSON | `RecordError::NotJson` |
| Each `<kind>.json` member is one JSON array of records | `RecordError::NotAnArray` |
| Every record follows its kind's schema under [schema/kinds/](schema/kinds), or the record envelope [schema/record.schema.json](schema/record.schema.json) for a kind with none | `RecordError::Schema` |
| A record of a kind with no schema of its own has its file's kind | `RecordError::KindDiffersFromFile` |
| The manifest's `kinds` count of a kind is the number of records in its file | `RecordError::CountDiffers` |
| Every `<kind>.json` member is counted in the manifest's `kinds` | `RecordError::KindNotInManifest` |
| The pack holds at most 20,000 records | `RecordError::TooManyRecords` |
| No two records of one kind share a name | `LinkError::DuplicateName` |
| A pointer `{kind, name}` (and an item's `slot`) names a record of the pack, or is marked `unresolved: true` with a note | `LinkError::NoSuchRecord` |
| A kind named by `choices.from`, a step's `from` or `targets`, or a layout list has records | `LinkError::NoSuchKind` |
| Every name in a formula, an effect's `target` or a sheet field's `value` is a known value ([formulas.md](formulas.md)) | `LinkError::UnknownValue` |
| A `from_choice` or `by_choice.step` names a build step or a pick list ([build-steps.md](build-steps.md)) | `LinkError::NoSuchPick` |
| An image the layout names is a member of the pack | `LinkError::NoSuchImage` |
| The layout follows [schema/layout.schema.json](schema/layout.schema.json) ([sheet-layout.md](sheet-layout.md)), among its rules that a `track` piece's pointer names a record of kind `track` | `LinkError::Layout` |
| The sheet form's field map `form/fields.json` follows [schema/form.schema.json](schema/form.schema.json) ([sheet-layout.md](sheet-layout.md)): each form field maps to exactly one engine row, track or list of kinds; a `widgets` entry has its field, widget index and fill; a group has at least one box and is filled from a row or a track, never kinds; a `marks` entry has its page, place, shape, max and a fill from a row or a track; the map holds at least one of `fields`, `widgets`, `groups` and `marks` | `LinkError::FormMap` |
| Every field the map names is a field of the sheet form, by its full name (`parent.child`); a map with no form names fields of nothing and is refused. A form field the map does not name passes and stays empty | `LinkError::FormNoSuchField` |
| Every target of the map is in the pack: a `row` is an engine row id (an ability, a derived value that computes a number, `<track>.current` or `.max`, `<container>.slots` or `.used`), a `track` names a track record, each of `kinds` has records | `LinkError::FormNoSuchTarget` |
| A `widgets` entry or a group box that names a widget names one the field has: its index is its place in the field's `/Kids`, from 0, and a field that is its own widget has widget 0 only | `LinkError::FormNoSuchWidget` |
| A `widgets` entry names a text field; a group box names a check box, and each widget it sets has exactly one on state in its appearance (`/AP /N`) | `LinkError::FormFieldKind` |
| No widget is filled twice: not by a `fields` entry and a `widgets` entry, two `widgets` entries, one box in two groups or twice in one, or a whole-field box and a box naming one of its widgets | `LinkError::FormWidgetTwice` |
| A `marks` entry names a page the sheet form has, and every one of its `max` marks lies inside that page: the first centred at `x`, `y`, each next one 1.5 sizes to its right (rules 1.2, [sheet-layout.md](sheet-layout.md)) | `LinkError::FormMarkPlace` |
| No value is a whole web address (`http:`, `https:`, `www.`, `mailto:`, `data:` and the like, with no space in it): the app follows no link. A value with a space in it is printed words, even one that opens with a scheme word and a colon (`Data: a printed sentence.`) | `LinkError::Url` |
| No value is a whole file path (`/…`, `~/…`, `./…`, `../…`, `C:\…`): a pack names only its own members | `LinkError::FilePath` |
| Every formula follows the grammar of [formulas.md](formulas.md): no operator with nothing after it, no unclosed bracket, no two values with no operator, `ceil`, `floor` and `round` take one argument and `min` and `max` two or more, a die only as a whole top-level term (never in a product, a bracket or a function), at most one comparison, and exactly one in an effect's `when` | `LinkError::Formula` |
| A comparison stands only in an effect's `when` ([formulas.md](formulas.md)) | `LinkError::ComparisonOutsideWhen` |
| A condition (an effect's `when`) holds no die: the engine never rolls, so it cannot decide one ([formulas.md](formulas.md)) | `LinkError::Formula` |
| A die stands only in a derived value's `formula` or a `by_choice` formula: an effect's `value`, `cap` or `minimum`, a track's `max` and a container's `slots` must give a number, and the engine never rolls ([formulas.md](formulas.md)) | `LinkError::Formula` |
| No value (an ability's name or abbreviation, a derived value, a track, a slot container, a build step or a pick list) is named by a function name (`ceil`, `floor`, `round`, `min`, `max`) or a word of the shape of a die (`d6`, `2d10`) ([formulas.md](formulas.md)) | `LinkError::ReservedName` |
| No two build steps share an `order` ([build-steps.md](build-steps.md)) | `LinkError::DuplicateOrder` |
| No two pieces of one build step share a `name` ([build-steps.md](build-steps.md)) | `LinkError::DuplicatePieceName` |
| A `from_choice` names a `pick_list` of its own step or an earlier one ([build-steps.md](build-steps.md)) | `LinkError::FromChoiceNotEarlier` |

A web address or a path written inside a sentence of printed text is words, not a link, and passes; the app never
opens it.

## What never goes in a pack

- **Code of any kind.** No script, program, macro or expression the app would run. A formula is data in a fixed
  grammar ([formulas.md](formulas.md)); the engine reads it, nothing executes it.
- **A link the app would follow**, or a path outside the pack.
- **A key, a password or a token.**
- **Text you have no right to give.** The licence in the manifest must cover everything in the pack; the maker
  answers for it. A pack made from a book carries only what the book's licence lets the maker share.
