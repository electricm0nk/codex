# Rule packs

> Scope: how the app takes a third-party game system as a data-only rule pack: the checker, the pack store and its
> sources, the key store, the formula-sheet engine, the build screens, the saved pack character and its printed sheet.
> Last verified: 2026-12-09 against `tranche-46` (`0247d630ba`, STC-46 E7.3): every claim below was read from the
> code at that commit; each names its file and symbol. Updated 2026-12-30 against `tranche-51`: the checker's rules
> version (1.2), the form's `marks`, and the pack-character commands (Delete, Clone, Export, Import) were read from
> `crates/codex-pack/src/lib.rs`, `apps/desktop/src-tauri/src/packs/form.rs` and `apps/desktop/src-tauri/src/main.rs`.

A **rule pack** is a game system that does not ship with the app: one gzip tar file, `<pack_id>-<version>.codexpack`,
holding JSON records, an optional sheet layout, an optional sheet form (one PDF) and images, never code. The rules a pack follows, and the pages a pack
maker reads, live under `docs/packs/` (`docs/packs/README.md`); this page describes the code that reads a pack.
The two third-party packs the app is tested with are called Pack A and Pack B in this repo.

## The parts

```mermaid
flowchart LR
    File["a .codexpack\n(file dialog or a GitHub release)"] --> Check["crates/codex-pack\nread + check"]
    Check -->|passes| Store["packs/store.rs\n&lt;app data&gt;/packs/"]
    Key["packs/key.rs\nsystem key store"] -.->|private repo| GH["packs/github.rs"]
    GH --> Check
    Store --> Char["packs/character.rs\nbuild steps, save, load"]
    Char --> Engine["crates/formula-sheet\npack_rows"]
    Engine --> Rows["explanation rows"]
    Rows --> Tab["PackSheetTab.tsx"]
    Rows --> Print["print/layout/pack.rs\n+ the shared Typst frame"]
```

| Part | Where | What it does |
|---|---|---|
| Checker | `crates/codex-pack/src/lib.rs` | `read` opens the file; `check` runs the manifest, record and link checks |
| Checker binary | `crates/codex-pack/src/main.rs` | `codex-pack-check <file-or-src-dir>`, for pack repos |
| Pack store | `apps/desktop/src-tauri/src/packs/store.rs` | One checked file per pack in the app's data folder |
| GitHub source | `apps/desktop/src-tauri/src/packs/github.rs` | Pulls a repo's latest release; re-checks every source at start |
| Key store | `apps/desktop/src-tauri/src/packs/key.rs` | A private repo's key, kept only in the system's key store |
| Formula-sheet engine | `crates/formula-sheet/src/lib.rs`, `crates/formula-sheet/src/rows.rs` | Computes a pack character's explanation rows |
| Pack character | `apps/desktop/src-tauri/src/packs/character.rs` | Build steps, compute, save, load, list, sheet inputs, print |
| Pack print layout | `apps/desktop/src-tauri/src/print/layout/pack.rs` | The pack's `layout/sheet.json` as a `SheetDocument` |
| Screens | `apps/desktop/src/packs/` | Settings' Packs tab, the build screens, the sheet tab |

## The checker (`crates/codex-pack`)

The crate is a member of the root workspace (`Cargo.toml` `members = ["crates/*"]`) and depends on no other crate
of this repo (`crates/codex-pack/Cargo.toml`). The desktop links it by path (`apps/desktop/src-tauri/Cargo.toml`).

- **`read`** (`crates/codex-pack/src/lib.rs`) refuses the whole pack on any `ReadError`, and reports every one it
  finds: a file over `MAX_PACK_BYTES` (500 MiB), an unpacked tar over the same limit, a sheet form over `MAX_FORM_BYTES` (100 MiB), a member that is a link, an
  unsafe path, a member that is not JSON, PNG, JPEG or the SHA list, a duplicate member, an image over
  `MAX_IMAGE_BYTES` (5 MiB) or whose bytes are not its type, and every break of the `SHA256SUMS` list (missing,
  malformed, a member not listed, a listed member absent, a hash that does not match). A PDF anywhere but
  `form/sheet.pdf` is `ExtraForm`. The sheet form itself is read as data with `lopdf` (`check_form`): every
  object, object streams opened, is looked at, and a script, a link or action out of the file, an embedded file, a
  launch or self-run action, or bytes that are not an openable, unencrypted PDF each refuse the pack. A passing file
  is a `Pack`: every member by its path.
- **`check`** returns a `Report` whose `lines` hold every error of three checks, not the first, each
  `<member>:<record>:<field>: <what is wrong>. Fix: <how>`:
  - `check_manifest`: `MANIFEST.json` against `docs/packs/schema/manifest.schema.json`; a blank maker or licence
    has its own error. `version_rule` compares the pack's `rules_version` with `RULES_VERSION` (1.2, `crates/codex-pack/src/lib.rs`): a newer one
    asks for a newer app, an older major asks the pack maker to update.
  - `check_records`: each top-level `<kind>.json` is one JSON array; each record is checked against
    `kinds/<kind>.schema.json`, or the record envelope `record.schema.json` for a kind with no schema of its own;
    the manifest's `kinds` counts must match; all records together stay under `MAX_RECORDS` (20,000).
  - `check_links`: every `{kind, name}` pointer resolves, every `{kind}` set names a kind with records, every name
    a formula reads exists, effect targets, build-step choices, an item's slot, the sheet form's field map (its
    schema, pointers, that each field it names is a field of the form by its full name, from `form_fields`, the
    one definition of a widget's index, that each `widgets` entry names a text field's widget and each group box a
    check box with one on state, that no widget is filled twice, and that each row, track and kind it names is in the pack) and the layout (its schema, pointers, image and kinds) resolve, and no string is a web
    address or a file path. `parse_formula` recognises the
    grammar of `docs/packs/formulas.md` and computes nothing.
- **The schemas are embedded at build time.** `crates/codex-pack/build.rs` writes every `*.schema.json` under
  `docs/packs/schema` into `SCHEMAS`, so a schema changed there changes the check without a code change.
- **`codex-pack-check`** (`crates/codex-pack/src/main.rs`) builds a source folder into a pack first (`build`), prints
  one line per error and exits 1 on any error, 2 when the path cannot be read.

## The pack store (`packs/store.rs`)

- **Layout on disk.** `<app data>/packs/<pack_id>.codexpack` beside `<pack_id>.source.json` (`pack_path`,
  `source_path`). `PackSource` is `{kind: file | github, repo?, pulledAt, version, lastError?}`; `pulledAt` is Unix
  seconds.
- **Only a passing pack is stored.** `store` runs `codex_pack::read`, `check` and `check_manifest` (`check_bytes`); a
  pack that fails stores nothing and returns every error. The manifest's `pack_id` must pass `is_pack_id` (1 to 64
  lowercase letters, digits and dashes, not starting with a dash) before it reaches a path. Both files are written
  with `codex::campaign::folder::write_atomic`; a newer copy replaces the old one.
- **Every stored pack is checked again each time it is read.** `list` (sorted by pack id) runs `inspect` on each
  file, which reads and checks it at that call; a pack with errors is listed with them and `offered: false`, and
  keeps its name, version, maker and licence when its manifest still parses. `load` refuses a pack that fails.
- **Commands.** `list_packs`, `upload_pack` (`upload_pack_impl`: the file the dialog picked, stored as a `file`
  source) and `remove_pack` (`remove`: the pack and its source record; a pack already gone is not an error).

## GitHub sources and the key store (`packs/github.rs`, `packs/key.rs`)

- **One pull** (`pull_with`): GET `<api>/repos/<repo>/releases/latest`. When the release's `tag_name`, with a leading
  `v` dropped, equals the version of the offered pack stored from that repo, nothing is downloaded (`Pull::Unchanged`).
  Otherwise the release must carry exactly one `.codexpack` asset; it is downloaded, read up to `MAX_PACK_BYTES`, and
  stored through `store::store` (`Pull::Stored`). A pack the checker refuses is stored nowhere. A 401 or 404 answer
  is `KEY_REFUSED` ("the key does not open this repo").
- **At each start** `main.rs` spawns `check_sources` off the UI thread: every stored `github` source is pulled again;
  a failure keeps the stored pack and `store::record_check` writes why into its `lastError`, which the Packs tab shows.
- **The key.** `key.rs` keeps one entry per `owner/repo` under the service `codex-pack-source` with the `keyring`
  crate (`apple-native`, `windows-native`, `sync-secret-service` features in `apps/desktop/src-tauri/Cargo.toml`).
  `store_key` refuses an empty key; when no key store answers the error starts `NO_KEY_STORE` and names the store's
  failure. `pull` reads the kept key, if any, and sends it as a `Bearer` header; no error text in `github.rs` carries it.
- **Commands.** `save_pack_key`, `forget_pack_key`, `add_github_pack` (`pull` with the kept key).

## The formula-sheet engine (`crates/formula-sheet`)

A root-workspace crate with `serde` and `serde_json` as its only dependencies (`crates/formula-sheet/Cargo.toml`).

- **Formulas** (`crates/formula-sheet/src/lib.rs`): `parse` and `parse_condition` read the grammar of
  `docs/packs/formulas.md`; numbers are exact fractions (`Num`); the functions are `ceil`, `floor`, `round`, `min`,
  `max` (`FUNCTIONS`). A die is never rolled: a formula that holds one computes to its print text (`Computed`).
- **Effects** (`apply_effects`): under the effects whose `when` holds, the largest `set` replaces the base, the adds
  stack by the value's `Stacking`, then the lowest `cap` and the highest `minimum` bound the result.
- **Rows** (`crates/formula-sheet/src/rows.rs` `pack_rows`): every ability, derived value (not text-only), track and
  slot container of the pack as `Row {id, label, value, parts}`. A track's sides are `<name>.current` and
  `<name>.max`; a slot container's counts `<name>.slots` and `<name>.used`. Effects count from the records the
  character picked, and a picked record with a `slot` is worn there. A value computes once every value it reads has;
  a loop, or a name nothing gives, is one line in `Sheet.errors` and the rest still compute.

## Making a pack character (`packs/character.rs`, `apps/desktop/src/packs/build/`)

- **Where it starts.** The landing screen lists each offered pack (`LandingPackList` in
  `apps/desktop/src/characterHub/LandingScreen.tsx`); `CharacterHubPage.tsx` lists the packs again each time the
  landing screen shows and each time Settings closes, and a pack opens `PackBuildScreen` (mode `pack-build`).
  Settings' Packs tab draws `PacksPanel` (`apps/desktop/src/settings/SettingsModal.tsx`).
- **Build steps.** `build_steps` returns the pack's `creation_step` records in `order`, each piece with what its
  screen offers (`options`; a point buy's `costs` priced by `point_cost`; a `kit_or_money` piece's `shop`).
  `BuildPieces.tsx` has one screen piece per kind (`PickListPiece`, `PointBuyPiece`, `ArrayAssignmentPiece`,
  `RolledValuePiece`, `KitOrMoneyPiece`, `TextBoxPiece`); a rolled value is typed, never rolled. The points-left
  counter of a point buy (`pointsLeft` in `apps/desktop/src/packs/build/buildSteps.ts`) is the piece's points less
  the `costs` the command gave for each target's value; `apply_step` checks the answer again.
- **Every answer is checked in Rust.** `apply_step` (command `pack_apply_step`) refuses what the pack does not allow,
  returns every refusal, and leaves the choices unchanged on any.
- **Rows.** `compute` feeds the choices to `formula_sheet::pack_rows`. A record the character names that the pack no
  longer has (an ability, a track, a picked record) is left out of the engine's input and becomes a warning row on
  its line: id `<line>.warning.<n>`, value `warning`.
- **The sheet tab** (`apps/desktop/src/packs/PackSheetTab.tsx`) places the engine rows by the pack's layout on the
  12-column grid the print uses; each value is the row's `value` as given. A row no piece places follows the pages.
  `pack_sheet_inputs` (`sheet_inputs`) gives it the layout and the records its `list` and `rule_text` pieces name.
- Saving, loading and printing are below and in [persistence.md](./persistence.md) and
  [desktop-app.md](./desktop-app.md).

## The saved pack character

`save_character` writes `<app data>/pack-characters/<character_id>.json` (`characters_dir`, `character_path`: a
character id reaches a path only when it is 1 to 64 lowercase letters, digits and dashes). The file is a
`PackCharacter`: `schema_version` (`PACK_CHARACTER_SCHEMA_VERSION` = 1), `character_id` (a UUID v4 from
`new_character`), `display_label`, `saved_at` (Unix seconds), `game_system` (the pack id), `pack: {id, version,
rules_version}` stamped from the stored pack at each save, and `choices: {abilities, picks, track_current, texts}`.
This folder is apart from the characters root, so no save of the three built-in systems is read or written here.

`load_character` refuses a file whose `schema_version` is newer than the app's, then computes the character against
the newest stored copy of its pack: the saved `pack.version` is not required to match. `list_characters` lists a
pack's characters newest first and leaves out a file that does not read as a pack character (it is not deleted).
Detail: [persistence.md](./persistence.md) §"`pack-characters/`: rule-pack characters".

## The printed sheet

`pack_print` (`packs/character.rs`) loads the saved character, lays it out with `print::layout::pack::layout` and
typesets it through the shared frame with `print::render_document_pdf`, which prints `foot_line` (the pack's name,
version, maker and licence) at the foot of every page. With no `filePath` the PDF goes to
`<temp>/codex-print/<character_id>.pdf`; the command then opens it in the system's PDF viewer. A pack that carries a
sheet form (`form/sheet.pdf`, rules 1.1) prints by filling a copy of the form with `packs/form.rs` instead, each mapped
field, one named widget, check box and group of check boxes the engine row or track the screen shows. From rules 1.2 the
form map may also hold `marks`: spots where the app draws marks of its own (`dot`, `box` or `cross`, up to `max` of
them, the first at `x`, `y`, each next one 1.5 sizes to its right) on a page of the form, as page content that needs no
form field (`draw_marks` in `packs/form.rs`; the map's shape is in `docs/packs/sheet-layout.md`). The checker refuses a
mark on a page the form lacks, or one whose `max` marks do not all lie inside the page (`LinkError::FormMarkPlace`). A
rules 1.1 pack loads under the 1.2 checker unchanged: the example pack stays at 1.1. The example pack carries a small one, with one check box and one group, (`docs/packs/example/form/`, built by
`scripts/build_example_form.py`). Detail:
[desktop-app.md](./desktop-app.md) §"Print: blocks, looks, layouts".

## Commands

19 commands, all registered in `apps/desktop/src-tauri/src/main.rs` (`grep -c 'packs::' apps/desktop/src-tauri/src/main.rs`
prints 20: the 19 entries and the start-up `check_sources` call):

| Module | Commands | Frontend caller |
|---|---|---|
| `packs/store.rs` | `list_packs`, `upload_pack`, `remove_pack` | `apps/desktop/src/packs/packStore.ts` |
| `packs/key.rs` | `save_pack_key`, `forget_pack_key` | `apps/desktop/src/packs/packStore.ts` |
| `packs/github.rs` | `add_github_pack` | `apps/desktop/src/packs/packStore.ts` |
| `packs/character.rs` | `pack_build_steps`, `pack_new_character`, `pack_apply_step`, `pack_save_character`, `pack_load_character`, `pack_list_characters`, `pack_delete_character`, `pack_clone_character`, `pack_export_character`, `pack_import_character`, `pack_sheet_inputs`, `pack_print` | `apps/desktop/src/packs/build/buildSteps.ts`; the four character-management commands from `LoadCharacterScreen.tsx` |
| `packs/character.rs` | `pack_compute` | none: registered, no `invoke('pack_compute')` in `apps/desktop/src` |

The Load Character screen lists a saved pack character in the same list as every other character and offers Load, Delete,
Clone, Export and Import for it (desktop-app.md, "Character flow"; persistence.md, "`pack-characters/`"). Delete, Clone, Export
and Import are the four commands above that carry the character's own name; a pack row never reaches a core command.

`removePack` (`packStore.ts`) calls `remove_pack`, then `forget_pack_key` for a GitHub pack's repo unless another
stored pack pulls from the same repo (`keyToForget`). `addGithubPack` calls `save_pack_key` only when a key was typed.

## Tests and gates

- `bash scripts/verify.sh --only packs-full` runs `cargo test --locked --no-fail-fast -p <crate>` for every crate under
  `crates/` but `codex-ingest` (`scripts/verify.sh`, stage `packs-full`).
- The checker's suites are `crates/codex-pack/tests/*.rs`; the engine's `crates/formula-sheet/tests/*.rs`; the
  desktop's are the `#[cfg(test)]` modules of `apps/desktop/src-tauri/src/packs/*.rs`. The example pack
  (`docs/packs/example/`) and its expected rows (`docs/packs/example_expected_rows.json`) are their shared fixture.
- One test in `packs/github.rs` pulls a real private pack repo; it runs only when `PACK_A_REPO` and `PACK_A_TOKEN`
  are set and is otherwise a counted skip.

## What this page does not cover

- The pack rules themselves (schemas, formulas, build steps, the sheet layout, versions): `docs/packs/`.
- What each check refuses in full: `crates/codex-pack/src/lib.rs` `ReadError`, `ManifestError`, `RecordError`,
  `LinkError`.
