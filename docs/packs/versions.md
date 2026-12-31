# Versions (rules 1.2)

Two numbers live in a pack's `MANIFEST.json`:

- `version` — the pack's own version, `major.minor.patch`. The pack maker sets it; the app shows it and keeps only
  the newest pack (a saved character follows the newest pack).
- `rules_version` — the version of these rules the pack follows, `major.minor`. These rules are **1.2**; every
  schema under [schema/](schema) carries it as `x-rules-version`, and the checker holds the same number
  (`RULES_VERSION` in [`crates/codex-pack/src/lib.rs`](../../crates/codex-pack/src/lib.rs)).

## What each version added

| Version | Added |
|---|---|
| 1.0 | the rules: records and their kinds, the manifest, build steps, formulas, the sheet layout, the limits |
| 1.1 | the sheet form: at most one PDF form at `form/sheet.pdf` and its field map `form/fields.json` ([sheet-layout.md](sheet-layout.md), [schema/form.schema.json](schema/form.schema.json)), with three shapes: `fields` (a text field by name), `widgets` (one widget of a text field, by field name and widget index) and `groups` (check boxes filled left to right to an engine row or a track; one box is a group of one). It also raises the pack limit from 50 MB to 500 MB and gives the form, which 1.1 adds, a limit of its own, 100 MB ([safety.md](safety.md)). Only adds: every pack valid under 1.0 is valid under 1.1 unchanged, and the example pack says `1.1` because it carries a form (the test `check_binary_passes_the_example_of_rules_1_0_under_newer_rules` checks it again without the form, stamped `1.0`). A schema's `$id` names the version that added it (`urn:codex-pack:rules-1.1:form`); the schemas of 1.0 keep theirs |
| 1.2 | marks on the sheet form: a fourth shape of the field map, `marks` ([sheet-layout.md](sheet-layout.md)), each entry a page, a place (`x`, `y`), a mark shape (`dot`, `box` or `cross`), an optional size, the most marks the spot holds (`max`) and a fill (an engine row or a track). The app draws as many marks as the number at that spot, as page content and not as form fields; the checker refuses a mark off its page or on a page the form does not have (`LinkError::FormMarkPlace`). Only adds: every pack valid under 1.0 or 1.1 is valid under 1.2 unchanged, and the example pack stays a 1.1 pack (its map has no marks), so it loads under the 1.2 checker as a 1.1 pack. The form schema's `$id` names 1.2, the version that last changed it (`urn:codex-pack:rules-1.2:form`) |

## The rules

The app loads a pack whose `rules_version` has the app's major and a minor no newer than the app's. An app on rules
1.2 loads packs of 1.0, 1.1 and 1.2. Each rule names the checker error that holds it.

| Rule | Check |
|---|---|
| `rules_version` is `major.minor`: two whole numbers and one dot | `ManifestError::Schema` |
| A pack newer than the app (a newer major, or the same major and a newer minor) is refused: the message says to update the app | `ManifestError::UpdateTheApp` |
| A pack of an older major is refused: the message says the pack maker must update it to the app's major | `ManifestError::PackMakerMustUpdate` |

## What the numbers promise

This is the promise the people who change these rules make to pack makers. It is not a check on a pack; the
checker holds its result (the table above), and the change to the rules is held to it by review.

- **A minor (1.0 → 1.1) only adds.** It may add a kind, an optional field, a screen piece, a sheet piece or a
  formula function, or raise a limit (a higher limit only accepts more; an older app refuses the larger pack by its
  own limit). Every pack valid under 1.0 stays valid under 1.1 unchanged. An older app refuses a 1.1 pack
  (`ManifestError::UpdateTheApp`), because it cannot read what 1.1 added.
- **A major (1.x → 2.0) may break.** It may rename or remove a field or kind, make a field required, narrow a
  value or lower a limit ([safety.md](safety.md)). A pack must be updated by its maker to load
  (`ManifestError::PackMakerMustUpdate`).
- **A patch to a pack's own `version` changes nothing here.** The checker reads `rules_version`, not `version`.
