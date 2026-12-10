# Versions (rules 1.0)

Two numbers live in a pack's `MANIFEST.json`:

- `version` — the pack's own version, `major.minor.patch`. The pack maker sets it; the app shows it and keeps only
  the newest pack (a saved character follows the newest pack).
- `rules_version` — the version of these rules the pack follows, `major.minor`. These rules are **1.0**; every
  schema under [schema/](schema) carries it as `x-rules-version`, and the checker holds the same number
  (`RULES_VERSION` in [`crates/codex-pack/src/lib.rs`](../../crates/codex-pack/src/lib.rs)).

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
  formula function. Every pack valid under 1.0 stays valid under 1.1 unchanged. An older app refuses a 1.1 pack
  (`ManifestError::UpdateTheApp`), because it cannot read what 1.1 added.
- **A major (1.x → 2.0) may break.** It may rename or remove a field or kind, make a field required, narrow a
  value or change a limit ([safety.md](safety.md)). A pack must be updated by its maker to load
  (`ManifestError::PackMakerMustUpdate`).
- **A patch to a pack's own `version` changes nothing here.** The checker reads `rules_version`, not `version`.
