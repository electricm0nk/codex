# Desktop App

> Scope: How the Tauri desktop shell is built, how it talks to the Rust backend, and how its frontend surfaces are organized.
> Merge pass: **2026-10-07, `tranche/17` merged with `develop` @ `fd68740f60` (PR #396)** (SD-37 E7.9a) — the bundled resources, the command count (92) and the root-resolution chain were re-derived on the merged tree; the two passes below are otherwise kept as written.
> Last verified: **2026-12-15 against `tranche-49` (STC-49 E7.4)** for the Gear screen's three tabs, the top-left menu, Open then Cancel, the stat line, the Campaign Manager screen and the Adventure Log pane (§"STC-49: gear tabs and campaign screens"), and the command count: 186 by the awk below at this branch (185 on `origin/develop`; the one added is `delete_adventure_log_entry`). The 169 and 184 figures further down are the older passes' counts.
> Earlier: **2026-12-09 against `tranche-46` (`0247d630ba`, STC-46 E7.3)** for the command count (184), the `packs/*`
> inventory rows and the pack sheet in §"Print: blocks, looks, layouts".
> Earlier: **2026-10-15 against `tranche-18` (`9d23977679`, SD-38 closure truth-up)** for the command count (103) and
> inventory rows, the rule-system adapter seam (three adapters), §"Cyberpunk RED surface", the bundled-resources list, the
> Landing chips and the boundary file count.
> Earlier: **2026-10-07 against `tranche/17` (`b99c3d4b02`, SD-37 closure truth-up)** for the command inventory (86
> registered), the rule-system adapter seam (Pathfinder and Starfinder adapters), §"Starfinder 1e surface", the bundled
> resources and the frontend map; the E7.7 claims critic (2026-10-07) also re-derived the **Landing** paragraph of
> §"Character flow" (rule-set chips, per-system catalog links). Sections not named here (the Mode machine, boundary layer,
> persistence-facing commands, ui_probe, the rest of character flow) were last verified 2026-09-28 against `tranche/16` (`b021509e23`) and not re-derived this pass.
> Updated **2026-12-30 against `tranche-51` (STC-51 E8.2)** for the command inventory (191), the `packs/character.rs` and `feat_catalog.rs` rows, two `report_api.rs` rows the table lacked, and the rule-pack character bullet of §"Character flow" (the one Load list); read from `main.rs`, `LoadCharacterScreen.tsx` and `packCharacterList.ts`; the rest is as last verified below.
> Last verified: **2026-12-06 against `tranche-45` (STC-45 E7.3)** for the command inventory (169, unchanged: no command added or removed), `discard_equipment_copy`'s "Empty first?" answer, the Abilities tab under the Starfinder chip, the Custom tab's count grants, the Gear screen's Drop and Discard, and §"STC-45 print content". Earlier: **2026-11-29 against `tranche-43` (SD-43 E7.3)** for the command inventory (169: 11 added by SD-43: the three `abilities.rs` commands, `report_api::report_api_availability` and `send_report`, `describe_market_entry`, `load_rest_text`, `relocate_campaign_folder`, `custom_items_folder`, `export_custom_items`, `import_custom_items`; none removed; both derivations below). Earlier pass: **2026-11-20 against `tranche-22` (`fc465cddd1`, SD-42 E5.3)** for the command inventory (158: 35 added, the five `campaign_drive.rs` commands removed), the `boundary/` count (85 top-level + 10 under `boundary/campaignFolder/`), the campaign folder screens and commands, the editor, the gear screen's SD-42 additions (slot kinds, Customize, the detail panel, stacks), the Settings tabs and the localStorage list. Earlier pass: **2026-11-16 against `tranche-21` (`be27ecc83d`, SD-41 E5.3)** for the command inventory (128), the `boundary/` count (85), the gear screen, the Market, Create and Buy Custom, the campaign dialog and write-through, and the Print path's Inventory and page-1 changes. Earlier pass: **2026-11-14 against `tranche-20` (`2fd74a5c15`, SD-40 E5.4)** for the command inventory (116), the `boundary/` count (75), the Print path (layouts on a 12-column grid, 30 looks, eight section checkboxes), the ☰ menu on every screen, the Biography and Notes tabs, the mutation table (no hit-point tracking), the ui-smoke `spec.json` size and the localStorage list. Earlier pass: **2026-11-07 against `tranche-19` (`e5c7415d7f`)** for the command inventory (118), the `boundary/` count (76), the Print path (Rust and Typst, no `window.print()`), the Settings tabs and the print-assets rule under "Corpus root resolution"; the rest of this file was last verified in the passes that follow. Earlier pass: **2026-10-07 against branch `tranche-16-ui` (base `develop` @ `157873a67e`)** for bundled resources, the dependency list, `load_backend_health`, the update commands, the root-resolution chain and its pitfalls, the command inventory (84) and the Create-screen section; the rest of this file was last verified in the pass that follows. Earlier pass: **2026-09-28 against `tranche/16`, HEAD `b021509e23`** (SD-36 Epic F7: Abilities panel and Weapons tab read the engine's own numbers, class-skill lists hold only skills, prestige/Level-Up requirement labels, Expert/Summoner/Psion default-pick markers — no command added or removed). Earlier pass: **2026-09-27 against `tranche/16`, HEAD `08f8cb5ace`** (SD-36 Epic F6: class facts from the engine, HP source rule, Level Up blockers). Earlier pass: **2026-09-26 against `tranche/16`, HEAD `e70a8745ed`** (SD-36 Epic F5: the class roster from the engine, level-up with prestige classes, and the command count re-derived — **77**, the two roster commands SD-36 Epic F4 added). Earlier pass: **2026-09-20 against `tranche/16`, HEAD `424e93e93c`** (SD-36 consolidation, architecture-docs truth-up; capability-claims pass). Full re-derivation of the command inventory (**75** registered commands, re-counted directly from `generate_handler![...]`), the `CharacterHubPage` Mode machine, the boundary layer, the corpus-root resolution chain, the ui-smoke harness, and the character-mutation surfaces added since the 2026-09-15 pass (equipment purchase/attach, feat/trait selection, skill allocation, bio/money/HP sidecars, DM Toolkit). Several claims in the prior pass were stale and are corrected here (see "Corrections since the last pass" below) rather than annotated as deprecated. This pass additionally re-audits every capability/limitation claim in the file against a fresh instrument run and the code, correcting the "Create" section's Fighter-1-3-only claim (at that pass the create-flow class picker was a hardcoded list of 31 classes; SD-36 Epic F4 replaced it with the engine-served roster — see §"Character flow" for the current roster count).
> Maintenance: updated at SD closure — see [README.md](./README.md) §Maintenance contract

## Corrections since the last pass

The prior version of this doc (2026-09-15) contained claims that no longer hold. They are removed
below, not kept as deprecated notes, per this doc set's own rule — recorded here once so nobody
re-derives the same corrections independently:

- **The DM Toolkit is real, not a stub.** `LandingScreen`'s "DM Toolkit" banner now routes to
  `apps/desktop/src/dmToolkit/DmToolkitScreen.tsx`, a real encounter-builder and DM-console-export
  surface (`EncounterBuilderScreen.tsx`, `dmConsoleExport.ts`, `dmRecordModel.ts`, `dmHistoryModel.ts`,
  `dmLinksModel.ts`), backed by two real Tauri commands (`rate_encounter`, `export_dm_console`). It no
  longer renders `StubScreen.tsx`.
- **Skill allocation and level-up acceptance are now real, persisted mutations**, not in-memory
  no-ops. `SkillAllocationDialog`'s `onAccept` now calls `boundary/setSkillAllocations.ts` →
  `set_skill_allocations`, which loads, replaces the allocation wholesale, recomputes, and re-saves.
  `LevelUpDialog`'s `onAccept` now drives `level_up_character` through a real preview
  (`preview_level_up`) and grant lookup.
- **The sheet's `☰ Menu` has no bare no-ops left.** `Open`, `Recompute`, `Clone`, `Export`, and
  `Print` are all wired to real handlers (`CharacterSheet.tsx`'s `menuItems`).
- **Options live in a `☰` menu on every screen, at the top left** (`layout/AppMenu.tsx`; the dropdown opens to the right): `withOptions` appends an
  `Options` entry, last, that opens the Settings modal; a screen that draws its own `☰` menu in its
  top bar claims the menu (`claimMenu`) and App hides its own. There is no ⚙ button.
- **`StubScreen.tsx` still exists as a component but nothing imports it** (confirmed by grep across
  `apps/desktop/src`) — it is dead code today, not a live placeholder for any screen.
- **The command count is 128** — re-derived by parsing `generate_handler![...]`
  programmatically (`python3` script counting non-empty comma-separated entries after stripping `//` comments, run on `git show <rev>:apps/desktop/src-tauri/src/main.rs`); see
  the inventory below. A second count agrees: `awk '/generate_handler!\[/{f=1} f{print} f&&/\]\)/{exit}' apps/desktop/src-tauri/src/main.rs | sed 's#//.*##; s/.*generate_handler!\[//; s/\].*//' | tr ',' '\n' | awk 'NF' | awk 'END{print NR}'` → 128.
  The same parse gives 116 at the SD-41 merge base `83a8a4f414`; SD-41 added 12 (the equipment-set, Buy Custom,
  Create and campaign commands in the inventory) and removed none.
- **`apps/desktop/src/boundary/` holds 85 non-test files today** (75 at `83a8a4f414`; SD-41 added 10) — `git ls-tree --name-only HEAD apps/desktop/src/boundary/ | grep '\.ts$' | grep -v '\.test\.ts$' | awk 'END{print NR}'`.

## Build shape

The desktop app lives at `apps/desktop/` and is a React 18 + Tauri 2 application. The frontend is Vite-built; the backend is a thin Tauri (Rust) shell over the root headless `codex` crate (and, since SD-36 Epic A, over `crates/codex-ingest` for corpus-ingest tooling only — the desktop shell itself does not depend on it; see [corpus-ingest.md](./corpus-ingest.md)).

- **Entry chain**: `apps/desktop/index.html` loads `/src/main.tsx` as a module script. `apps/desktop/src/main.tsx` mounts `<App />` (from `apps/desktop/src/App.tsx`) into `#root` inside `<React.StrictMode>`, after importing `./theme.css`.
- **Vite config** (`apps/desktop/vite.config.ts`): uses `@vitejs/plugin-react`; both the dev server and the preview server are pinned to port `1420` with `strictPort: true` (the port Tauri's `devUrl` points at), so a port conflict fails loudly instead of silently picking a different port.
- **Tauri shell config** (`apps/desktop/src-tauri/tauri.conf.json`): `build.beforeDevCommand` is `npm run dev`, `build.beforeBuildCommand` is `npm run build`, `build.frontendDist` is `../dist`, `build.devUrl` is `http://localhost:1420`. The app window (`app.windows[0]`) is titled "Codex", `1920x1200`, resizable. Bundle targets are `deb`, `appimage`, `msi`, `nsis`, `app`, `dmg`. Bundled `resources`: `resources/authoring_workbench/guard-stance-package/`, `resources/corpus_fixtures/` (and its `spell/`/`equipment/`/`_settled/` subdirectories), `resources/corpus_bundle/` mapped to `data/corpus/` inside the package (see "The corpus-bundle build step" below), and the rules engine's own runtime reads, each mapped to the same relative path in the package: `data/sheet_rules/`, `data/starfinder-1e/sheet_rules/`, `data/rules_tables/`, `data/class_feature_grants/`, `data/converted/record_vars.json`, `data/equipment_types.json`, and the roster's `tests/fixtures/rules_core/` fixture and mix panel — see "How the rules crate finds its data" below. `main.rs`'s `.setup()` binds the rules-table package root (`authoring_workbench::bind_rules_tables_package_root`) right after the resource directory, before the first table read.
- **src-tauri is a thin IPC shell over the root crate**: `apps/desktop/src-tauri/Cargo.toml` declares `codex = { path = "../../.." }` by relative path, not a published version. Other dependencies: `serde`, `serde_json`, `sha2`, `base64`, `tauri`, `tauri-plugin-opener`, `tauri-plugin-dialog`. `ureq` (blocking HTTP, rustls only — no OpenSSL link dependency) is the one HTTP client; it exists for the `.deb` self-update download (see [update-and-feedback.md](./update-and-feedback.md)).
- **npm scripts** (`apps/desktop/package.json`): `dev` → `vite`; `typecheck` → `tsc --noEmit`; `test` → `node scripts/run-tests.mjs`; `build` → `node ../../scripts/gen-corpus-bundle.mjs && vite build` (the corpus bundle is regenerated on every frontend build, not hand-maintained); `tauri:check` → `cargo check --manifest-path src-tauri/Cargo.toml`. Frontend dependencies: `@tauri-apps/api`, `@tauri-apps/plugin-dialog`, `ajv`, `react`, `react-dom`; dev dependencies include `@tauri-apps/cli`, `vite`, `typescript`, `tsx`.
- **`tsconfig.json`** targets ES2020, `moduleResolution: "Bundler"`, `resolveJsonModule`. Its `include` list additively pulls in `../../schemas/update/*.json` and `../../tests/fixtures/update/**/*.json` from the repo root, which is how `update/loadSchemas.ts` imports the canonical JSON Schema documents as typed modules.
- **Git-sha embedding**: `apps/desktop/src-tauri/build.rs` runs `git rev-parse --short=12 HEAD` at compile time into `CODEX_GIT_SHA`, falling back to `"unknown"` outside a git checkout, and emits `cargo:rerun-if-changed=<HEAD>`, where `<HEAD>` is the absolute path `git rev-parse --git-path HEAD` gives (`build_git_head.rs`; `<repo>/.git/HEAD` in a plain checkout, `<repo>/.git/worktrees/<name>/HEAD` in a git worktree), so the build script re-runs when HEAD moves (checkout, switch, detached commit). A commit on a branch moves the branch ref, not HEAD, and does not re-run it. A watched path that does not exist would re-run it, and recompile the crate, on every build (`apps/desktop/src-tauri/tests/build_script_git_head.rs`). `load_backend_health` reads this via `env!("CODEX_GIT_SHA")` alongside Tauri's `app.package_info().version` (the stamped version from `tauri.conf.json`). It does not use `CARGO_PKG_VERSION`: the release stamp does not touch `Cargo.toml`, so that value stays `0.<tranche>.0` in every published build.

## The `CharacterHubPage` Mode machine

`apps/desktop/src/characterHub/CharacterHubPage.tsx` is the app's actual home screen: a plain
`useState<Mode>` switchboard, no router library. Verified directly against the file's own `type Mode`
union:

```mermaid
stateDiagram-v2
    [*] --> landing
    landing --> create: New Character
    landing --> load: Load Character
    landing --> equipmentCatalog: Browse Equipment
    landing --> spellCatalog: Browse Spells
    landing --> classCatalog: Browse Classes
    landing --> raceCatalog: Browse Races
    landing --> monsterCatalog: Browse Monsters
    landing --> companionCatalog: Browse Companions
    landing --> intelligentItemCatalog: Browse Intelligent Items
    landing --> corpusIngestDiagnostic: Corpus diagnostic
    landing --> dm_toolkit: DM Toolkit
    landing --> campaign_list: Campaign Manager (gated)
    create --> sheet: create_character saves and load_saved_character opens (Pathfinder 1e)
    create --> landing: Back
    load --> sheet: character selected
    load --> landing: Back
    sheet --> landing: Back / delete
    campaign_list --> campaign_create: New Campaign
    campaign_list --> campaign_edit: Edit
    campaign_list --> campaign_sheet: Open
    campaign_create --> campaign_list
    campaign_edit --> campaign_list
    campaign_sheet --> campaign_list
    dm_toolkit --> landing: Back
    equipmentCatalog --> landing: Close
    spellCatalog --> landing: Close
    classCatalog --> landing: Close
    raceCatalog --> landing: Close
    monsterCatalog --> landing: Close
    companionCatalog --> landing: Close
    intelligentItemCatalog --> landing: Close
    corpusIngestDiagnostic --> landing: Close
```
*The Character Hub's own mode machine — every top-level screen the app can show, and how it returns to `landing`.*

The Campaign Manager has no access gate (its top banner is a static display, not a button; Open campaign is in the bottom bar): `campaign-list` lists the known campaign folders and
offers Create, Open and the migration screen (which opens by itself while pre-folder campaigns exist);
see [persistence.md](./persistence.md).

## The boundary layer

**Rule: components never call `invoke()` inline.** IPC calls go through a dedicated wrapper under
`apps/desktop/src/boundary/`, each following the same shape: check `hasTauriRuntime()`, and either
`invoke()` the real Tauri command or — outside a real Tauri runtime (the Vite browser preview, or a
`vitest`/`tsx` test host) — let the caller's runtime layer fall back to browser-preview sample data.

`apps/desktop/src/boundary/runtime.ts` is the shared seam every wrapper (and the direct-invoke
exceptions below) depends on:

```ts
export function hasTauriRuntime(): boolean {
  return typeof window !== 'undefined' && ('__TAURI_INTERNALS__' in window || '__TAURI__' in window);
}
export function formatError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}
```

**85 non-test files** live directly under `apps/desktop/src/boundary/` today (`ls apps/desktop/src/boundary/*.ts | grep -v '\.test\.ts$' | awk 'END{print NR}'`), one per Tauri command family plus the shared `runtime.ts`, and **10 more** under `boundary/campaignFolder/` (`ls apps/desktop/src/boundary/campaignFolder/*.ts | grep -v '\.test\.ts$' | awk 'END{print NR}'`): one file per campaign-folder area (`knownCampaigns.ts`, `campaignFiles.ts`, `adventureLog.ts`, `maps.ts`, `wiki.ts`, `characters.ts`, `attachments.ts`, `migrateCampaign.ts`), the shared `invokeCampaignFolder.ts` and `types.ts`. The full mapping from command to wrapper file is the "Boundary wrapper" column of the command inventory table below — not re-enumerated as a flat list here, since the inventory table is the single source that can't drift out of sync with it.

**Verified exceptions to the "boundary/*.ts only" rule**: files that call `invoke()` directly rather than through a dedicated wrapper, though each still imports `hasTauriRuntime`/`formatError` from `boundary/runtime.ts` and keeps its own testability seam:

- `apps/desktop/src/update/controllerAdapter.ts` — `callInvoke<T>` wraps `invoke()` for `is_install_eligible`, `verify_relaunch_artifact`, `perform_restore_previous` and `perform_install` (the Install button's `controller.install()`); accepts an injectable `invokeImpl`.
- `apps/desktop/src/update/installAction.ts` — `performInstall()` calls `invoke("perform_install", …)` directly; returns a no-runtime sentinel and keeps its DOM output pure as its testability seam. It is no longer on the Install button's path (the button uses `controller.install()`, which carries the eligibility guard).
- `apps/desktop/src/feedback/browserHandoff.ts` — `runBrowserHandoff()` calls `invokeImpl('handoff_defect_report_to_browser', …)` directly (default `invokeImpl` is the real `invoke`).
- `apps/desktop/src/characterHub/CorpusIngestDiagnosticPanel.tsx` — guards on `hasTauriRuntime()` and calls `invoke('corpus_ingest_diagnostic')` directly; no browser-preview fallback (the diagnostic reports real compiled-in table state, which has no meaningful sample stand-in).

## The complete Tauri command inventory

**191 commands are registered** (reachable via `invoke()`; the same parse gives 186 at `origin/develop` before STC-51 (five added since: `pack_delete_character`, `pack_clone_character`, `pack_export_character`, `pack_import_character` and `list_weapon_targets_for_feat`; re-derive both: `git show origin/develop:apps/desktop/src-tauri/src/main.rs | awk '/generate_handler!\[/{f=1} f{print} f&&/\]\)/{exit}' | sed 's#//.*##; s/.*generate_handler!\[//; s/\].*//' | tr ',' '\n' | awk 'NF{n++} END{print n}'`, the same on the working copy), 169 at `origin/develop` before STC-46, 158 at the SD-42 close, 128 at `d6890a6c73`, before SD-42, and 116 at `83a8a4f414`, before SD-41), re-derived by parsing every entry of
`tauri::generate_handler![...]` in `apps/desktop/src-tauri/src/main.rs` with comments stripped
(`python3` one-liner splitting on `,` after a regex-stripped comment pass — a plain `grep -c ','`
overcounts because several list entries carry inline `//` explanatory comments of their own with
commas in their prose). One further `#[tauri::command]`-attributed function exists in the source but
is **not** registered: `perform_retention_sweep` (`update/transaction.rs` — real, tested body, but
omitted from both the `use` import list and `generate_handler!`; see
[update-and-feedback.md](./update-and-feedback.md)). `dm_console_export.rs` also defines
`export_dm_console_to_path`, `#[tauri::command]`-attributed but likewise not in `generate_handler!`.

Grouped by the Rust file that defines each command:

| Module | Commands | What the group does | Main consuming surface |
|---|---|---|---|
| `main.rs` (inline) | `load_pilot_shell_snapshot`, `load_authoring_workbench_snapshot`, `load_backend_health` | Legacy scaffold snapshot; GE-08 authoring-workbench preview; crate-version + git-SHA IPC-liveness probe | superseded scaffold path; tester workbench "Backend" card |
| `browser_handoff.rs` | `handoff_defect_report_to_browser` | Builds + validates a prefilled GitHub "new issue" URL and opens it via `tauri-plugin-opener` | feedback composers ([update-and-feedback.md](./update-and-feedback.md)) |
| `update/transaction.rs` (+ `update/seed.rs`, `update/deb_install.rs`) | `is_install_eligible`, `perform_install`, `perform_restore_previous`, `verify_relaunch_artifact` | Self-update eligibility/install/rollback/verify; `seed.rs` records the running build in `installed-state.json` at startup; `perform_install` is real for `.deb` (download, verify, `pkexec apt-get`), AppImage (staged atomic replace) and Windows (NSIS installer run after Codex exits) installs, in `update/{deb,appimage,windows}_install.rs` over the shared `update/download.rs` | `App.tsx`'s `UpdateSection` ([update-and-feedback.md](./update-and-feedback.md)) |
| `character_hub.rs` | `create_character`, `clone_character`, `list_saved_characters`, `load_saved_character`, `level_up_character`, `preview_level_up`, `add_equipment_selection`, `attach_equipment_modifier`, `purchase_equipment`, `add_spell_selection`, `record_and_prepare_spell_selection`, `add_feat_selection`, `list_feats_for_character`, `remove_feat_selection`, `set_equipment_active_state`, `add_trait_selection`, `remove_trait_selection`, `remove_spell_selection`, `remove_equipment_selection`, `set_skill_allocations`, `save_character_portrait`, `load_character_portrait`, `delete_character_portrait`, `export_character_json`, `update_character_bio`, `load_character_bio`, `load_character_money`, `adjust_character_money`, `delete_character`, `export_character`, `import_character`, `list_race_creation_roster`, `list_class_creation_roster`, `list_level_up_class_options` | The Character Hub's create/load/mutate/persist surface — by far the largest file in the crate (11,544 lines, `wc -l`, 2026-09-26); see "Character flow" below | `apps/desktop/src/characterHub/` |
| `character_hub.rs` (Create-screen additions) | `list_feats_for_draft`, `draft_spell_options`, `starting_wealth_for_class`, `load_character_hit_points` | Ask the backend about a character that is **not saved yet**: the feat catalog with the draft's prerequisite verdicts; spells-per-day rows plus the race's spell-like abilities; the class's maximum starting money (or the reason there is none); the hit point results saved with a character | `CreateCharacterForm.tsx` Manage dialogs, `CharacterSheet.tsx` |
| `character_custom.rs` | `load_character_custom`, `save_character_custom`, `create_custom_item` | The GM's grants and house-rule records (`custom.json`); ability grants are applied to the saved scores. `create_custom_item` is the Market's Create: an equipment record with a free-text name and description, a weight, an optional price (deducted at the active price mode), an optional container capacity and an optional slot, landing Carried | `CustomDialog.tsx`, `CustomTab.tsx`, `CreateCharacterForm.tsx`; `CreateItemDialog.tsx` via `boundary/createCustomItem.ts` |
| `characterHub/appendToCharacter.rs` | `append_to_character` | Batch, corpus-validated equipment append, via `RuleSystemAdapter` | none — no frontend caller (see "Rule-system adapter seam" below) |
| `characterHub/recomputeCharacter.rs` | `recompute_character` | Load + recompute without mutating, via `RuleSystemAdapter` | `CharacterSheet.tsx`'s `☰ Menu` "Recompute" |
| `characterHub/reSaveCharacter.rs` | `re_save_character` | Re-saves under a freshly minted `{id}.rev.N`, via `RuleSystemAdapter` | none — no frontend caller |
| `character_hub.rs` (Create-screen draft previews) | `draft_sheet_preview`, `draft_level_up_preview` | The engine's initiative total and carried load for a Create-screen draft that is not saved yet, and the engine's grant names for the draft's class-level transition (empty is a real answer: per-level grants are grounded for the eleven PF1 Core classes only) | `CreateCharacterForm.tsx` |
| `cpr_creation.rs` | `preview_cyberpunk_character`, `create_cyberpunk_character` | Cyberpunk RED creation by the book's three methods (Streetrat, Edgerunner, Complete Package): template row, STAT rolls from one seedable roller (`CprRoller`; a create sent with a preview's seed draws the same dice), Lifepath, skills, Role Ability sub-choices, starting kit and cash, cyberware; every number is a `cpr.` row | `CyberpunkCreateForm.tsx` via `boundary/cprCreation.ts` |
| `cpr_adapter.rs` | `save_cyberpunk_criticals` | Saves the sheet's critical-injury checklist (an injury whose engine check refuses is not saved) and answers with the reloaded sheet; the module also holds `CyberpunkAdapter` and the three starter requests | `CyberpunkCharacterSheet.tsx` |
| `cpr_improve.rs` | `preview_cyberpunk_improvement`, `apply_cyberpunk_improvement` | Spending Improvement Points on Skill Levels and Role Ability Rank, and changing Role, priced by the engine (`cpr::improvement`); also, at no IP cost, a cyberware install after creation (Humanity Loss entered or rolled with the request's seed, refused outside the piece's dice or over its slots), therapy (Humanity regained, capped at the maximum Humanity) and a Reputation event (Level 1-10, replace-only-if-higher); preview answers with option rows and a `cpr.improve.purchase.<i>.cost` row per purchase, apply saves and reloads the sheet | `CyberpunkImproveDialog.tsx` via `boundary/cprImprove.ts` |
| `cpr_catalog.rs` | `list_cyberpunk_catalog`, `compute_cyberpunk_deck` | Every record of one MANIFEST kind from `data/cyberpunk-red/corpus` (a kind the MANIFEST does not list is refused); a Cyberdeck's slot rows from the engine (`cpr.netrunning.*`), a loadout over the deck's slots refused | `cyberpunkCatalog/CyberpunkCatalogScreen.tsx`, `cyberpunkCatalog/deck/CyberpunkDeckScreen.tsx` via `boundary/loadCyberpunkCatalog.ts`, `boundary/cprDeck.ts` |
| `sf_creation.rs` | `preview_starfinder_character`, `create_starfinder_character` | Starfinder creation flow: race, theme, class, point buy (budget 10, cap 18) served from the converted package and `sf_abilities`; saves the `CharacterInput` `sf_adapter` reads | `StarfinderCreateForm.tsx` via `boundary/starfinderCreation.ts` |
| `sf_level_up.rs` | `preview_starfinder_level_up`, `level_up_starfinder_character` | Starfinder level-up: classes, the 5/10/15/20 increase, skill ranks, owed picks and every `sf.*` total the level changes (`compute_sheet` at both levels); accept saves | `StarfinderLevelUpDialog.tsx` via `boundary/starfinderLevelUp.ts` |
| `sf_choices.rs` | `preview_starfinder_choices`, `save_starfinder_choices`, `list_starfinder_equipment_options` | The one set of feats, spells known and gear the creation form, the level-up dialog and the sheet's "Feats, spells and gear" dialog all edit; prerequisite verdicts from the engine | `StarfinderChoicesDialog.tsx`, `StarfinderChoicesPanel.tsx` via `boundary/starfinderChoices.ts` |
| `sf_catalog.rs` | `list_starfinder_catalog` | The six Starfinder catalogs (races, themes, classes, feats, spells, equipment) read from `data/starfinder-1e/sheet_rules` | `starfinderCatalog/StarfinderCatalogScreen.tsx` via `boundary/loadStarfinderCatalog.ts` |
| `character_hub.rs` (starter seeds) | `restore_starter_characters`, `list_starter_seed_errors` | Re-create the starter characters, returning `{restored, errors}`; return the latest seeding pass's errors (see §"Starter seed characters") | `boundary/restoreStarterCharacters.ts` (`starterCharactersModel.ts`) |
| `character_hub.rs` (SD-39 additions) | `list_held_equipment`, `list_progression_ledger`, `list_feat_levels`, `import_pcg` | What the character holds, as stacks (`list_held_equipment_stacks_at_root`: copies with the same item, bonus, name, location, size, abilities and override flag are one row with a piece `quantity` and their `copies`), each with its `location` in the active set, for the Market's Sell list and the gear screen; the level ledger (`character_ledger.rs`, `ledger.json` beside the character: at what level each feat, spell, skill rank and ability increase was taken); the character levels that grant a feat; a PCGen 6 `.pcg` imported by running the `pcg_import` sidecar (`async`, see [pcg-import.md](./pcg-import.md)) | `GearScreen.tsx` (and both Market dialogs), `ProgressionDrawer.tsx`, `LoadCharacterScreen.tsx` via `boundary/listHeldEquipment.ts`, `boundary/listProgressionLedger.ts`, `boundary/importPcg.ts`; `list_feat_levels` is invoked directly by `characterHub/classRoster.ts` (no boundary file) |
| `equipment_catalog.rs` (Market) | `list_market` | One Market category with the `+N` each row can be bought at, its price, weight and body `slot` (`body_slot_of_item`); which rows exist and what they cost are the backend's answer. A row with no price from any source is served with none and is bought through Negotiate | `MarketDialog.tsx` via `boundary/listMarket.ts` |
| `character_hub.rs` (SD-41 equipment sets) | `move_equipment_copy`, `create_equipment_set`, `rename_equipment_set`, `delete_equipment_set`, `activate_equipment_set`, `discard_equipment_copy`, `rename_equipment_copy` | Edit `equipment_sets.json` (see [persistence.md](./persistence.md)): move n pieces of a stack to a slot, Equipped, Carried, Not Carried or inside a container copy (a move that would put a container inside itself is refused); set CRUD and activation; discard (no refund; a container copy holding anything is refused unless the request answers "Empty first?": `emptyFirst` true moves its contents to Carried, false discards them with it); a copy's custom name. Each re-projects the active set onto the saved `active_state`s. Move, delete, activate and discard answer with the reloaded sheet, create and rename-set with the sets summary, rename-copy with the held stacks | `GearScreen.tsx` via `boundary/moveEquipmentCopy.ts`, `boundary/equipmentSets.ts`, `boundary/discardEquipmentCopy.ts`, `boundary/renameEquipmentCopy.ts` |
| `character_hub.rs` (SD-41 Buy Custom) | `list_custom_equipment_options`, `quote_custom_equipment`, `purchase_custom_equipment` | The options a base item can take (masterwork, enhancement, special abilities, material, Small / Large), the quote (price and weight from the settled modifier prices and the size rule; an unpriced modifier is named and the buy goes through Negotiate) and the purchase (the base copy plus its modifiers, Carried, with its custom name) | `BuyCustomDialog.tsx` via `boundary/listCustomEquipmentOptions.ts`, `boundary/quoteCustomEquipment.ts`, `boundary/purchaseCustomEquipment.ts` |
| `character_hub.rs` (SD-41 campaigns) | `set_character_campaigns` | Writes the character's `campaigns.json` and copies the character to each active campaign at once; answers with the copy warnings | `CampaignMembershipDialog.tsx` via `boundary/setCharacterCampaigns.ts` (the dialog lists the known campaign folders through `boundary/campaignFolder/knownCampaigns.ts` → `list_known_campaigns`) |
| `sf_adapter.rs`, `sf_catalog.rs` (Market) | `starfinder_market_state`, `list_starfinder_market`, `buy_starfinder_market`, `sell_starfinder_market` | The Starfinder Market over the system's own catalog and currency | `SystemMarketDialog.tsx` via `boundary/systemMarket.ts` |
| `cpr_adapter.rs`, `cpr_catalog.rs` (Market) | `cyberpunk_market_state`, `list_cyberpunk_market`, `buy_cyberpunk_market`, `sell_cyberpunk_market` | The Cyberpunk RED Market over the system's own catalog and currency | `SystemMarketDialog.tsx` via `boundary/systemMarket.ts` |
| `print/mod.rs` | `save_sheet_pdf`, `print_sheet_pdf` | The sheet's PDF for a `PrintRequest` (paper, the eight `PrintSections` boxes, the campaigns the frontend's store lists the character in): the character's `LoadSavedCharacterResponse` goes through the system's layout (`print/layout/`: `pf1e.rs`, `sf1e.rs`, `cpr.rs`) into a `SheetDocument` (`print/model.rs`, blocks in `print/blocks/`), which Typst used as a library typesets with the bundled Liberation Sans faces only (`print/typst.rs`). See §"Print: blocks, looks, layouts". `save_sheet_pdf` writes where the save-as dialog said and opens it; `print_sheet_pdf` writes `<temp>/codex-print/<characterId>.pdf` and opens that in the system PDF viewer. Both open through `tauri-plugin-opener`; the print path computes no number | `PrintDialog.tsx` via `boundary/saveSheetPdf.ts` |
| `campaign_folder.rs` (known folders, create, open, migrate) | `list_known_campaigns`, `add_known_campaign_folder`, `forget_known_campaign_folder`, `create_campaign_folder`, `open_campaign_folder`, `save_campaign_json`, `migrate_campaign` | The known-folders list (`<app data>/campaign-folders.json`), making a campaign folder's layout, reading `campaign.json` with its nonce, saving it with conflict detection, and migrating a pre-folder campaign (see [persistence.md](./persistence.md)) | `CampaignManagerScreen.tsx`, `CreateCampaignScreen.tsx`, `EditCampaignScreen.tsx`, `CampaignMigrationScreen.tsx`, `CampaignMembershipDialog.tsx` via `boundary/campaignFolder/knownCampaigns.ts`, `migrateCampaign.ts` |
| `campaign_folder.rs` (files) | `read_campaign_file`, `write_campaign_file`, `stat_campaign_file`, `list_campaign_tree`, `create_party_resources_starter`, `save_attachment` | Plain file IO inside one campaign folder (every path through `folder::relative`); `stat_campaign_file` gives the editor its mtime check; `save_attachment` copies a dropped image into `Attachments/` | the editor and the four tabs, `CampaignHelpScreen.tsx`'s live tree, via `boundary/campaignFolder/campaignFiles.ts`, `attachments.ts` |
| `campaign_folder.rs` (tabs) | `list_adventure_log`, `new_adventure_log_entry`, `delete_adventure_log_entry`, `list_maps`, `add_map`, `set_map_pins`, `list_wiki_folders`, `add_wiki_folder`, `rename_wiki_folder`, `delete_wiki_folder`, `list_wiki_pages`, `new_wiki_page`, `resolve_wiki_link`, `wiki_backlinks`, `search_campaign` | The Adventure Log, Maps and Wiki over `codex::campaign::{adventure_log, maps, wiki}` | `campaign/tabs/{AdventureLogTab,MapsTab,WikiTab}.tsx` via `boundary/campaignFolder/adventureLog.ts`, `maps.ts`, `wiki.ts` |
| `campaign_folder.rs` (characters) | `list_campaign_characters`, `load_campaign_character`, `import_campaign_character`, `diff_campaign_character`, `load_character_campaigns`, `get_device_identity`, `set_device_name` | The `Characters/` backups: list, open read-only, import as a stand-in or as the moved master, the file diff with this device's copy; a character's memberships; this install's device id and name | `CampaignSheet.tsx`'s Characters list, `EncounterBuilderScreen.tsx`'s party (`list_campaign_characters`), `PrintDialog.tsx` (`load_character_campaigns`), `settings/DeviceNameField.tsx` via `boundary/campaignFolder/characters.ts` |
| `character_hub.rs` (SD-42 gear detail) | `describe_held_equipment` | One held copy's record (weight, cost, type, slot, weapon or armor stats, capacity, description, book) and the copy itself (name, size, modifiers, overrides, quantity, location) | `GearDetail.tsx` via `boundary/describeHeldEquipment.ts` |
| `equipment_catalog.rs` | `list_equipment_catalog`, `list_equipment` | The equipment table store of **every ingested PF1 book**, not CRB alone (module's own header doc comment) — **8,119** entries test-pinned (`:1237`) across **29** distinct books; the full book roster and its derivation live in [status.md](./status.md)'s capability matrix, not restated here; additive filtered query | `EquipmentCatalogScreen.tsx`; `CharacterSheet.tsx`'s item pickers |
| `spell_catalog.rs` | `list_spell_catalog`, `list_spells` | **2,481** entries test-pinned (`:945`) across **26** distinct books, exhaustive; the full book roster and its derivation live in [status.md](./status.md)'s capability matrix, not restated here; additive filtered query | `SpellCatalogScreen.tsx`; `CharacterSheet.tsx`'s spell picker |
| `abilities.rs` (SD-43) | `list_ability_options`, `add_ability_selection`, `remove_ability_selection` | The Abilities tab's seven sub-tabs over `src/rules_core/ability_budget.rs` and `ability_prereqs.rs`: the engine lists each sub-tab's pools, members, budgets and refusal reasons; the UI renders those rows and sums nothing. The list command reads the saved character under the game system its envelope names, with the sub-tabs the engine has for that system (Starfinder's class pools are Class Features); add and remove save a Pathfinder pick through the Pathfinder adapter and a Starfinder pick as a held record, and refuse another system's character. |
| `report_api.rs` | `report_api_availability`, `import_report_preview` | Whether the report key is present (`availability`), and the report offered after an import that left things out: a fixed title, the PCGen version when it reads as one, one line per error, and the text that will be sent (`shown`) | `apps/desktop/src/boundary/sendReport.ts` |
| `feat_catalog.rs` | `list_feat_catalog`, `list_feats`, `list_weapon_targets`, `list_weapon_targets_for_feat` | Full feat catalog (2,227 entries across 23 books, see [rules-data-tables.md](./rules-data-tables.md)); filtered query; the weapon-name options a "Weapon Focus"-shaped feat's target picker offers | `FeatsTab`/`buildItemPickerConfig` |
| `class_catalog.rs` | `list_class_catalog` | Class progression table, **1,318** rows test-pinned (`class_catalog.rs`'s own test) — the 11 CRB + 4 Pathfinder Unchained hand-tabled classes at 20 levels each, plus a much larger converted-corpus set of generic PC-class and prestige-class progressions; this is a reference/browse catalog, not a claim that every listed class/level reaches `Computed` (see [rules-engine.md](./rules-engine.md) §1 for which classes actually do) | `ClassCatalogScreen.tsx` |
| `class_facts.rs` | `list_class_facts` | Each requested class-and-level's facts from the engine (weapon proficiency, caster level, class skills, hit die), never a desktop table | `boundary/listClassFacts.ts` (`classFactsModel.ts`, `skillsModel.ts`, `characterProgression.ts`) |
| `class_spell_levels.rs` | `list_class_spell_levels` | Per-class spell levels (corrects the record's own MIN-across-classes `level`), and whether the class knows its whole list (`knowsWholeList`). For such a class (a druid, a cleric) the Spells tab lists every spell of the class list at each level with spells per day, with its description, in folding sections with Level and School filters; the list is derived for the view (`withWholeClassLists`), never saved | `SpellsTab`/`spellsTabModel.ts` |
| `race_catalog.rs` | `list_race_catalog` | Race trait table across **6** books (`RACE_CATALOG_BOOKS`: CRB, Bestiary 1, Bestiary 2, Bestiary 5, Bestiary 6, Advanced Race Guide), not CRB alone | `RaceCatalogScreen.tsx` |
| `race_trait_picker.rs` | `list_alternate_racial_traits`, `resolve_race_alternate_selection` | Alternate-racial-trait swap menu and resolution | `CreateCharacterForm.tsx` racial-trait picker |
| `trait_picker.rs` | `list_available_character_traits` | Pathfinder "character trait" (background trait) catalog | `TraitsTab` |
| `monster_catalog.rs` | `list_monster_catalog` | Bestiary 1's 46 hand-modelled `beastiary1::MonsterStatBlock` rows plus the book's 280-row `monster_chassis` complement, 326 of the book's 330 monster units reaching the wire under one `BOOK_B1` code (4 excluded `.MOD` overlay rows) — see [rules-data-tables.md](./rules-data-tables.md) §"One book is served by two tables, deliberately" | `MonsterCatalogScreen.tsx` |
| `companion_catalog.rs` | `list_companion_catalog` | Animal companion / familiar records | `CompanionCatalogScreen.tsx` |
| `class_feature_descriptions.rs` | `list_class_feature_descriptions` | Real corpus description text joined to sheet explanation ids | `ClassFeaturesTab` |
| `class_feature_feat_bridge.rs` | `list_class_feature_feat_bridge_descriptions` | Serves the matched feat's text for a class feature that is purely a feat grant | `ClassFeaturesTab` (disjoint population from the row above) |
| `class_feature_pool_picker.rs` | `list_class_feature_pool_options` | Browsable option-pool reference catalog (e.g. Rogue Talents) | `ClassFeaturesTab` pool picker |
| `reference_library_catalog.rs` | `list_reference_library_catalog` | Twelve generic corpus content-kind directories as one browsable reference library | reference-library screen |
| `intelligent_item_catalog.rs` | `list_intelligent_item_catalog` | 152 intelligent/legendary-item build components | `IntelligentItemCatalogScreen.tsx` |
| `encounter_rating.rs` | `rate_encounter` | Real `Encounter`/party-CR compute | `dmToolkit/EncounterBuilderScreen.tsx` |
| `dm_console_export.rs` | `export_dm_console` | Writes the DM console's session record/links/history to a caller-chosen path | `dmToolkit/DmToolkitScreen.tsx` |
| `corpus_ingest_diagnostic.rs` | `corpus_ingest_diagnostic` | Per-book ingested-record-kind counts, read from the package-backed catalog tables | `CorpusIngestDiagnosticPanel.tsx` |
| `ui_probe.rs` | `record_ui_probe`, `poll_ui_probe_command` | Dev-only ui-smoke DOM-snapshot sink and command channel — see below | `testSupport/uiProbe.ts` (dev builds only) |
| `packs/store.rs`, `packs/key.rs`, `packs/github.rs` | `list_packs`, `upload_pack`, `remove_pack`, `save_pack_key`, `forget_pack_key`, `add_github_pack` | The rule-pack store, a private repo's key in the system key store, a GitHub release pull — see [rule-packs.md](./rule-packs.md) | `packs/packStore.ts` (Settings' Packs tab, `packs/PacksPanel.tsx`) |
| `packs/character.rs` | `pack_build_steps`, `pack_new_character`, `pack_apply_step`, `pack_compute`, `pack_save_character`, `pack_load_character`, `pack_list_characters`, `pack_delete_character`, `pack_clone_character`, `pack_export_character`, `pack_import_character`, `pack_sheet_inputs`, `pack_print` | A rule-pack character: build steps, engine rows, save/load/delete/clone/export/import ([persistence.md](./persistence.md)), the sheet tab's inputs, print | `packs/build/buildSteps.ts` (`PackBuildScreen.tsx`); `pack_compute` has no frontend caller |

## Sequence — `create_character` end to end

```mermaid
sequenceDiagram
    participant Page as CharacterHubPage.tsx
    participant UI as CreateCharacterForm.tsx
    participant Compose as composeCreateCharacterRequest.ts
    participant Runtime as characterHubRuntime.ts
    participant Boundary as boundary/loadCreateCharacter.ts
    participant Cmd as character_hub.rs::create_character
    participant Engine as codex::rules_core::pilot_compute
    participant Store as SavedCharacterStore

    UI->>Compose: composeCreateCharacterRequest(fields, deps)
    Compose-->>UI: CreateCharacterRequest (pure, no I/O)
    UI->>Runtime: createCharacterRuntime(request)
    Runtime->>Boundary: loadCreateCharacter(request)
    Boundary->>Boundary: hasTauriRuntime()? (throws if not — no preview fallback)
    Boundary->>Cmd: invoke("create_character", { request })
    Cmd->>Cmd: compose_character_input(race, class, level, abilities)
    Cmd->>Engine: build_pilot_headless_receipt(input)
    Engine-->>Cmd: HeadlessReceipt { status, diagnostics }
    alt status == Computed
        Cmd->>Store: SavedCharacterStore::save(envelope)
        Cmd-->>Boundary: CreateCharacterResponse::Saved
    else status != Computed
        Cmd-->>Boundary: CreateCharacterResponse::Blocked { diagnostics }
        Note over Cmd,Store: nothing written to disk
    end
    Boundary-->>Runtime: CreateCharacterOutcome
    Runtime->>Runtime: buildCreateCharacterOutcomeSurface(outcome)
    Runtime-->>UI: CreateCharacterOutcomeSurface
    alt blocked
        Note over UI: the form stays open and shows the reasons
    else saved
        UI->>UI: updateCharacterBio, then saveCharacterCustom (a failure becomes a warning)
        UI->>Page: onCreated({ characterId, warning, formIsOpen })
        Page->>Page: loadSavedCharacterDetail (load_saved_character), then afterCreate
        alt opened
            Note over Page: mode 'sheet', with the warning in the sheet's alert
        else not opened
            Page-->>UI: message: saved, open it from Load Character
            Note over UI: Create stays disabled for this draft
        end
    end
```
*Every hop through the surface/runtime/boundary/command/engine chain for the app's central write path, and where the player lands.*

`compose_character_input` starts every new character with an empty `chosen.spells_selected` and no
equipment/feats beyond a fixed starting loadout; real spells/equipment/feats are added afterward
through the mutation commands in the table above (`add_spell_selection`,
`record_and_prepare_spell_selection`, `purchase_equipment`, `add_equipment_selection`,
`add_feat_selection`, `add_trait_selection`).

## Starter seed characters

`main.rs`'s `.setup()` calls `character_hub::seed_default_character_if_needed`, which resolves the
app-data dir and runs `seed_default_characters_at(app_data_dir, app_version)` over the starter seeds
(`starter_seeds()` in `character_hub.rs`):

| id | label | build | marker |
|---|---|---|---|
| `00000000-0000-0000-0000-000000000001` | Aldric Ironhand | Human Fighter 3 (Str 17 Dex 13 Con 14 Int 14 Wis 12 Cha 8, Human +2 → Str) | `.default_character_seeded` |
| `00000000-0000-0000-0000-000000000002` | Elowen Ashgrave | Human Wizard 5 (Str 8 Dex 14 Con 13 Int 16 Wis 12 Cha 10, Human +2 → Int 18); canonical Wizard seeds (Evocation, Light) plus **Fireball** recorded and prepared | `.default_character_seeded_2` |
| `00000000-0000-0000-0000-000000000003` | Brother Tomas Vane | Cleric 3 / Fighter 2 (prints as "Cleric 3 / Fighter 2"); canonical Cleric seed (domain good, no deity); skills Climb/Intimidate/Swim 1 each, Heal 5, Knowledge (religion) 5, Sense Motive 2 (15 ranks); spells Cure Light Wounds and Spiritual Weapon | `.default_character_seeded_3` |

- **Built through the create path, never a hand-written file.** Each seed is a
  `CreateCharacterRequest` run through `compose_character_input` (the composer `create_character`
  uses), plus `apply_record_and_prepare_spell_selection` for Elowen's Fireball (the mutation the
  Spells tab's first-spell path runs). A seed saves only when `build_pilot_headless_receipt` is
  `Computed`. Fireball's wire id is `"Fireball"`: the CRB spell-list key the engine and the Add Spell
  picker resolve, which is the label of the converted record `core_rulebook:spell:fireball`
  (`ClassSpellList { id: "wizard", spell_level: 3 }`) — pinned by
  `the_fireball_seed_id_is_the_converted_crb_record`.
- **One marker per seed.** An install that already holds Aldric's marker gains Elowen and Tomas on its next
  launch. A marker keeps a deleted seed deleted on launch; the Load screen's "Restore starter characters"
  button (`restore_starter_characters`, returns `{restored, errors}`) brings it back, and reports "Restored:
  <names>" or "All starter characters are already here.".
- **Seed errors are shown.** A seed that fails to build is not silently dropped: `list_starter_seed_errors`
  returns the latest pass's errors and the Load screen shows "A starter character could not be created:
  <errors>".
- **Never overwrite.** A seed whose character directory already exists is skipped (its marker is
  written), marker or not — a player's edits survive a lost marker.
- **Tests.** `character_hub::starter_seed_tests` (20 tests; count: `cargo test --locked -p codex-desktop --bins starter_seed_tests -- --list | grep -c ": test"`, run from `apps/desktop/src-tauri`, includes the list-wire pin); the Load list the frontend
  test reads is the pinned artifact
  `docs/stc/stc-36-consolidation/artifacts/epic-f/stage-f6/f6e-starter-seed-list-wire.json`
  (`CODEX_WRITE_F6E_WIRE=1` rewrites it). ui-smoke rows `load-seed-list-both`, `load-restore-starter-characters` and
  `load-seed-wizard-fireball` prove the three seeds and the restore button in the real app against an isolated app-data root.
- **Known limit, by mechanism.** `compose_character_input` applies one fixed starter loadout to every
  created character regardless of class (Power Attack, Dodge from the Human bonus-feat slot, Weapon
  Focus (longsword); longsword + chain shirt equipped; 1 rank each in Climb/Intimidate/Swim). Elowen
  carries it too, so her sheet lists Power Attack although Str 8 is below its Str 13 prerequisite, and
  her AC counts the chain shirt. That is what the create path gives every class, not a seed-only
  choice; see the F6e receipt. None of the items is required afterward: stowed or sold, the character
  still computes.

## Corpus root resolution

Every catalog loader, `character_hub.rs`, and `authoring_workbench.rs` need to find `data/corpus/`
(or a packaged mirror of it) at runtime. `codex_repo_root()` (`authoring_workbench.rs`) is the shared
resolver:

```mermaid
flowchart TD
    A["codex_repo_root() called"] --> B{"CODEX_REPO_ROOT env var set?"}
    B -- yes --> C["Ok(PathBuf::from(CODEX_REPO_ROOT))"]
    B -- no --> D["packaged_resource_root_candidates():\nAPP_RESOURCE_DIR (Tauri resource_dir,\nset once at app startup)\n-> CODEX_DESKTOP_RESOURCE_DIR env\n-> exe-relative Linux install layouts"]
    D --> E{"first candidate whose\n&lt;candidate&gt;/data/corpus is a real dir?"}
    E -- yes --> F["Ok(that candidate)"]
    E -- no --> G["CARGO_MANIFEST_DIR (compile-time)\nwalk up 3 parents"]
    G --> H["Ok(repo root) — dev builds and cargo test only"]
```
*Resolution order for finding the repo/resource root a corpus-relative path anchors against.*

`main.rs`'s `.setup()` hook calls `authoring_workbench::set_app_resource_dir(app.path().resource_dir())`
once at process start, which is what makes step D's `APP_RESOURCE_DIR` candidate available at all in a
packaged build — without it, a packaged install falls through to the exe-relative guesses and, failing
those, to the compile-time `CARGO_MANIFEST_DIR` path, which does not exist on a tester's machine. This
setup call is the fix SD-36 Epic B landed for the previously-empty race roster in off-checkout builds.
`resolve_package_path` (same file) is the entry point every caller actually uses: an absolute path
passes through unchanged, a `packaged://`-prefixed path resolves against the Tauri resource
directory (falling back to a source-tree path for tests), and everything else anchors at
`codex_repo_root()`.

### How the rules crate finds its data

`codex_repo_root()` serves the desktop crate. The root crate (`codex`, the rules engine) has its own root, `support::paths::repo_root()`, whose default is `env!("CARGO_MANIFEST_DIR")` — the path of the machine that *compiled* the binary (`/home/runner/work/codex/codex` on CI). In an installed app that directory does not exist, so an engine read joined onto it fails: the Create dialog would fall back to its built-in 31-class list ("class roster unavailable: … could not read /home/runner/work/…"), `corpus_loader::live_sheet_rules()` would return `None` without saying so, and the record-vars and class-grant readers would fall back to empty. No test can see this on its own, because tests run from the checkout.

`main.rs`'s `.setup()` calls `codex::set_data_root(authoring_workbench::codex_repo_root()?)` right after `set_app_resource_dir`, before anything touches the engine; `repo_root()` returns that root when installed and the checkout otherwise (tests, bins, `cargo tauri dev`). It is a process-wide `OnceLock`: first call wins. Two controls keep it honest:

- `tests/source_audits/no_baked_manifest_dir_in_production.rs` (root crate) fails if production code, before a file's first `#[cfg(test)]`, reads `CARGO_MANIFEST_DIR` outside `support/paths.rs`. It does not see a baked path built another way or a production read placed after a file's first `#[cfg(test)]` module.
- `apps/desktop/src-tauri/tests/packaged_resources.rs` reads `tauri.conf.json`, lays out **only** what `bundle.resources` lists (symlinks, nothing else) as the resource root, installs it with `set_data_root`, asserts every path the engine joins onto its root exists there (`FIXTURE_RELATIVE_PATH`, `MIX_PANEL_RELATIVE_PATH`, `RECORD_VARS_PATH`, `data/sheet_rules`, `data/class_feature_grants`, `data/corpus`, `data/cyberpunk-red/corpus`), and builds the class roster (more than the 31-class fallback), the sweep fixture, the mix panel and the sheet-rule package from it. It is one `#[test]` in its own process because the root is process-wide.

A new file the engine reads at runtime therefore needs three things at once: the read through `repo_root()`, a `bundle.resources` entry in `tauri.conf.json`, and an assertion in `packaged_resources.rs`. The print fonts (`resources/fonts/*.ttf`) and Typst templates (`resources/print/*.typ` and the looks in `resources/print/looks/*.typ`) are the exception: `print/typst.rs` compiles them into the binary (`include_bytes!`, `include_str!`), so they have no `bundle.resources` entry, and `packaged_resources.rs` asserts that every face and template on disk is compiled in. The `pcg_import` sidecar is bundled as `bundle.externalBin` through `tauri.sidecar.json` (see [pcg-import.md](./pcg-import.md)).

## The corpus-bundle build step

Bundling the raw, git-tracked `data/corpus/` tree wholesale into the installer would ship PCGen
ingest-time residue (`raw_tokens`, `raw_bonus_chains`, undropped trailing token clauses) to a user's
disk — forbidden outright by the PCGen residue gate (`decisions.md` §11). `scripts/gen-corpus-bundle.mjs`
(repo-root `scripts/`, not `apps/desktop/`, precisely because its own source text has to name the
token vocabulary it strips, and `apps/desktop/**` is a zero-carve-out live root for
`scripts/pcgen_residue_gate.py`) instead mirrors only the `data/corpus/<book>/<kind>/` directories the
live loaders actually read (`corpus_loader.rs`, `race_resolver.rs`, `trait_pool.rs`), trims each
record to the fields that loader reads, and strips the residue gate's own pattern vocabulary from
every surviving string as defense in depth. `apps/desktop/package.json`'s `build` script runs it before
`vite build`; `scripts/verify.sh`'s `corpus-bundle` stage re-runs it and checks the result. The output
lands at `apps/desktop/src-tauri/resources/corpus_bundle/` (**64 MiB**, **14,029** JSON files as of this
verification — `du -sh` / `find … -name '*.json' | wc -l`) and `tauri.conf.json` maps that directory to
`data/corpus/` inside the packaged app. `corpus_bundle_parity_test.rs` regenerates the bundle for real
(not from a stale copy) and asserts the same production loaders see the same race/equipment/spell
population and zero diagnostics reading the bundle as reading raw `data/corpus/` — presence on disk is
not the proof; the same loaders reading the same population out of it is.

## DEV-only `ui_probe` commands and the ui-smoke harness

`apps/desktop/src-tauri/src/ui_probe.rs` is the Rust-side half of a headless UI test harness that
drives the real app (via Xvfb + WebKitGTK, see the `run-desktop` skill) and asserts against live DOM
state rather than screenshots or fixed pixel coordinates. Both commands are compiled to real no-ops
under `#[cfg(not(debug_assertions))]` — a release build keeps the same names/signatures (so
`generate_handler!` compiles either way) but never writes to an arbitrary env-provided path.

- **`record_ui_probe(payload)`** — the frontend probe (`apps/desktop/src/testSupport/uiProbe.ts`)
  posts a debounced JSON snapshot of the rendered DOM (headings, body text, every interactive
  element's name and rect) on every mutation; this command writes it, write-temp-then-rename, to the
  path named by `CODEX_UI_PROBE_FILE`. No harness watching → silent no-op.
- **`poll_ui_probe_command()`** — hands the frontend probe one queued DOM command
  (click/type/select/key/scroll) at a time, read from `CODEX_UI_PROBE_CMD_FILE` and claimed atomically
  via a rename to a `.taken` sibling, so a racing poller can never execute the same command twice. The
  frontend executes it against the real DOM (a genuine `el.click()` / native-setter `input` event)
  rather than a synthetic OS-level event — deterministic where `xdotool` under Xvfb+WebKitGTK is not.

```mermaid
flowchart LR
    subgraph Runner["node run.mjs (headless)"]
        Spec["spec.json rows"] --> Steps["per-row steps: click/type/select/scroll"]
        Steps --> CmdFile["write CODEX_UI_PROBE_CMD_FILE"]
        Poll["poll for fresh probe"] --> ProbeFile["read CODEX_UI_PROBE_FILE"]
        Poll --> Assert["assert row's expect/forbid lists against DOM text"]
    end
    subgraph App["running Tauri app (dev build)"]
        UiProbeTs["testSupport/uiProbe.ts"] -->|record_ui_probe| ProbeFile
        UiProbeTs -->|poll_ui_probe_command| CmdFile
        UiProbeTs --> DOM["executes command against real DOM"]
    end
    CmdFile -.consumed by.-> UiProbeTs
    ProbeFile -.written by.-> UiProbeTs
    Assert --> Results["apps/desktop/scripts/ui-smoke/results/*.json\n(not-run skeleton -> pass/fail/manual)"]
```
*The ui-smoke harness closes the loop entirely through files, never through its own IPC — one JSON
probe file and one JSON command file, both write-temp-then-rename for atomicity.*

`apps/desktop/scripts/ui-smoke/spec.json` (**321,475 bytes**, `wc -c`; 182 rows, `python3 -c "import json;print(len(json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows']))"`; 2026-11-14) declares one row per scenario:
`{id, screen, setup?: [rowIds], steps: [{op, target?, text?, key?, ticks?, ms?}], marker, expect:
[string], forbid?: [string], allowGlobalForbid?: [string], selectsNonEmpty?: [selectName], manual?:
reason, notes}`. `setup` is flat (a row's `setup` list runs only those rows' own `steps`, never their
own `setup` transitively) — a row reused as another's setup must list every ancestor it needs
explicitly, in order. `run.mjs` (**41,698 bytes**) applies a `GLOBAL_FORBID` list to every row on top
of its own `forbid` (`'could be read from the corpus'`, `'failure'`, `'Failed to load'`, `'requires the
desktop runtime'`, `'undefined'`, `'NaN'`, `'[object Object]'`), calls `resetToLanding()` before every
row's own setup/steps (clicking `RESET_CLICK_NAMES` in order against whatever is on screen), and
writes results through `lib/resultsSkeleton.mjs`'s not-run → pass/fail/manual state machine so a
truncated run reports exactly which rows never ran, rather than silently omitting them.

## Print: blocks, looks, layouts

The printed sheet has three layers (`apps/desktop/src-tauri/src/print/`); the print path computes no number.

- **Data blocks** (`print/blocks/*.rs`) build `SheetBlock`s (heading, rows of label, values and notes) from what the
  Character Sheet reads: the engine's explanation rows and sheet lines, the bio, custom entries, held equipment and the
  progression ledger. Each block carries a vocabulary id that matches the app's UI block names
  (`print/golden/block_vocabulary.json`).
- **Looks** (`resources/print/looks/*.typ`, 30 files: `ls apps/desktop/src-tauri/resources/print/looks/*.typ | awk 'END{print NR}'`)
  are one Typst template per block kind, named by `print::model::Look` (`Look::ALL` has 30 entries). A look formats the
  strings it is given and never adds or derives. `resources/print/frame.typ` sets up the paper, the font, the title and the footer, then prints the blocks in order; `resources/print/blocks.typ` dispatches each block
  to the look it names. `looks/table.typ` is the generic table look, which Starfinder's and Cyberpunk RED's blocks print in.
  `print/typst.rs` compiles every look into the binary (`include_str!`).
- **Layouts** (`print/layout/pf1e.rs`, `sf1e.rs`, `cpr.rs`) are ordered lists of `Placed` blocks. Each has a `Place` on a
  12-column grid (`model::GRID_COLUMNS`): `at(x, span)` starts a row, `under(x, span)` stacks in the same cell, and
  `spanning_rows(n)` makes a cell taller. `SheetDocument::columns()` is 1 when every block is full width (Starfinder,
  Cyberpunk RED) and 12 otherwise. `typeset` refuses a place past the grid or out of row order (`check_places`).
- **Sections.** Pathfinder's layout is eight sections in box order (`pf1e::SECTIONS`): Primary (page 1: portrait and
  Languages, Character Name and Campaign, Armor Class, Speed, then a left column of the square block with Hit Points,
  Initiative, Encumbrance and Conditions, followed by Weapons, Attack, Saving Throws, Conditional Bonuses and Resistances,
  and a right column of Abilities over Skills), Abilities and Feats, Inventory, Spellbook, Bio, Progression, Math and Notes.
  Every section after Primary opens a new page under a section-title block. A page-1 list that does not fit shrinks
  to the 8 pt floor, then continues at the top of page 2 under "<heading> (continued)". `PrintRequest.sections` names
  the ticked boxes. With none sent, the first-time ticks print (`PrintSections::FIRST_TIME`: Primary, Abilities and
  Feats, Inventory).
- **SD-41 print content.** The Inventory block (`print/blocks/gear.rs`) prints the active set by location: worn by slot,
  Carried with each container's contents nested and its load, Not Carried as names only; stacks print as
  `<name> ×<n>` with the engine's per-bundle weight. Weapons print in hand, then carried marked "(carried)", then the
  Unarmed row; a weapon that uses ammunition gets its own row of tick boxes. Page 1 section titles share one filled
  title bar (`looks/section-title.typ`); Speed is a 2×2 grid with Climb; the portrait box prints the stored portrait,
  else the system logo compiled in from `resources/print/logos/{pf1e,sf1e,cpr}.png` (sources in
  `resources/print/logos/SOURCES.md`), never a word.

- **STC-45 print content.** Each weapon's line prints, under it, its full attack (`combat.weapon_iterative_attack.*`),
  its range bands (`combat.weapon_range_band.*`) and a firearm's misfire and capacity, each in the engine's words
  (`print_pf_blocks.rs` `attack_lines`; the Weapons tab shows the same). The Spells block prints, per class and spell level,
  a heading with the save DC, the spells per day and the number known, then each known spell on its own line: a tick
  box per spell per day of that level (one at level 0, none at a level with no slot), its name and its component
  codes. A caster who prepares from the whole class list (`class_spell_levels.rs` `knows_whole_list`) gets a line for
  every spell of the list at its castable levels (never put in `spells_selected`); a held spell off that list has no
  box. A caster who knows spells also has the heading's own boxes, one per slot, and the number held of the number
  known. The block prints too a psionic class's power points with one box per point, and "Spells from items" (each
  item spell's rule with one box per daily use); it prints the rule and tracks no use. A repeatable pick held more
  than once prints once with its count (`x2`); each pooled Abilities sub-tab's pick count prints on the math sheet
  only (`pick_counts`), with the note of any Custom tab grant that raised it. The free-text boxes (Biography, Notes, the
  Custom record description, the GM's rest text) print their Markdown through `print/blocks/markdown.rs`: headings,
  paragraphs and list items with bold, italic and link spans, each printed as text, never as Typst markup.

- **A rule pack's sheet** (`print/layout/pack.rs` `layout`) is built from the pack's own `layout/sheet.json`, not a
  Rust list: each layout page's title is a section title and each later page opens a new page; each piece (`text`,
  `number`, `track`, `box_group`, `list`, `rule_text`, `image`) becomes one block at its `place`; a piece of any other
  name is refused. Every number is an engine explanation row's `value` with its parts as notes (`row_line`); a row the
  engine did not give prints `not computed`, and a row no piece placed prints under "More rows". A pack with no layout
  prints every row, then the records picked at each pick list. `print::render_document_pdf` typesets it through the
  same frame with a `foot` line (`foot_line`: the pack's name, version, maker and licence), which `frame.typ` prints
  above the page line of every page; the three systems' sheets pass none (`typst::typeset`). Command: `pack_print`
  ([rule-packs.md](./rule-packs.md)).

Adding a print style means adding a list to a layout file, not code in a look. See [testing.md](./testing.md) §"Print tests" for
the golden, block and proof suites.

## Rule-system adapter seam (hub-of-hubs)

The character commands dispatch through a rule-system-agnostic trait rather than calling PF1-specific
free functions by name, so a rule system is added by writing one adapter.

- **`apps/desktop/src-tauri/src/rule_system_adapter.rs`** — `trait RuleSystemAdapter` (object-safe;
  callers hold `Box<dyn RuleSystemAdapter>`). Methods: `rule_system_id`, `chassis_resolve`,
  `level_up` (takes `&[ClassLevelDelta]`, so a multiclass level-up is expressible), `save_character`,
  `append_to_character`, `recompute`, `list_saved_characters`, `load_saved_character`. The one resolver,
  `resolve_rule_system_adapter(rule_system_id)`, maps `"pf1"` to `Pf1Adapter`, `"starfinder-1e"` to `StarfinderAdapter`,
  `"cyberpunk-red"` to `CyberpunkAdapter` and any other id to `StubAdapter`.
- **`apps/desktop/src-tauri/src/pf1_adapter.rs`** — `Pf1Adapter`, wrapping the PF1 compute/persistence free
  functions extracted out of `character_hub.rs`.
- **`apps/desktop/src-tauri/src/sf_adapter.rs`** — `StarfinderAdapter`, the Starfinder 1e implementation (rule-system id
  `"starfinder-1e"`, the same string as `GameSystem::Starfinder1e.id()`, the landing screen's `RuleSetId` and the save
  envelope's `game_system`). `build_from_input` reads a saved `CharacterInput` into a Starfinder build (race and class
  records, final ability scores, held theme and picks, equipment selections with applied upgrades/fusions, skill ranks,
  key-ability and rule choices) and every total comes from the `sf_*` readers
  ([rules-engine.md](./rules-engine.md) §3e) as an `sf.*` explanation row. The printed lines come from
  `sf_sheet_print.rs` (race, theme, class feature, feat, spell, item, upgrade, fusion and augmentation lines, with named
  refusals) and `sf_drone_print.rs` (a Mechanic's drone as its own block of terms).
- **`apps/desktop/src-tauri/src/cpr_adapter.rs`** — `CyberpunkAdapter` (rule-system id `"cyberpunk-red"`, the same string as
  `GameSystem::CyberpunkRed.id()`). It lists, loads and re-saves characters of the Cyberpunk store
  (`rules_core::cpr::store`); a loaded character's numbers are the rows of `compose_sheet` over the corpus, which the sheet renders
  verbatim, and its dice, rule lines and Lifepath answers are the printed lines of `cpr_sheet_print.rs`. The trait is Pathfinder-typed, so
  the methods that take or answer with a Pathfinder chassis or equipment (`chassis_resolve`, `level_up`, `recompute`,
  `append_to_character`) cannot carry a Cyberpunk character: they answer with the empty plan or a refusal that names the reason
  (`cpr_adapter.not_a_pathfinder_chassis`, `cpr_adapter.no_pathfinder_equipment`), never Pathfinder numbers. A load whose saved
  choices the book refuses fails with the engine's reason and returns no partial sheet. The adapter also owns the three starter requests
  (`starter_requests`, see [persistence.md](./persistence.md)).
- **`apps/desktop/src-tauri/src/stub_adapter.rs`** — `StubAdapter`, the governed placeholder
  (registered exception 0002, `docs/governance/wired-integration-stubs-registry.md`) for a
  `rule_system_id` this codebase has no real adapter for: every method reports `"Would render for
  system {id}; not yet implemented"` through its own diagnostic/`Err` channel, never fabricated data. It never
  falls through to Pathfinder logic.

Routing: `append_to_character`, `recompute_character` and `re_save_character` resolve their adapter from
the request's `rule_system_id`. `list_saved_characters` dispatches on the system the landing screen has selected
(`list_saved_characters_via_rule_system`; no id is Pathfinder's listing), and `load_saved_character` on the saved
envelope's own `game_system`, read from `envelope.txt` alone (`load_saved_character_via_envelope`; a Cyberpunk RED envelope goes to `CyberpunkAdapter`, a Starfinder envelope to `StarfinderAdapter`,
every other value, including the legacy values `local_store::derive_legacy_game_system` gives older envelopes,
loads through `Pf1Adapter`). On the frontend, `characterHubRuntime.ts`'s `resolveRuleSystemId` maps the UI's `RuleSetId`
(`pathfinder-1e` to `pf1`; `starfinder-1e` and `cyberpunk-red` pass through). **The other Pathfinder character-mutation commands in the
inventory above** (equipment purchase/attach, feat/trait selection, skill allocation, bio/money/HP) call PF1-specific free
functions in `character_hub.rs` directly and do **not** go through this seam; the Starfinder flows have their own commands
(`sf_*`) and save through `StarfinderAdapter`, and the Cyberpunk RED flows have theirs (`cpr_*`) and save through the Cyberpunk store.

## Starfinder 1e surface

Under the Starfinder 1e chip on `LandingScreen.tsx`:

- **Create** — `StarfinderCreateForm.tsx` (race, theme, class, point buy) over `preview_starfinder_character` /
  `create_starfinder_character`; every list, pick, budget and creation score is served, none is a desktop table.
- **Sheet** — a saved Starfinder character opens `StarfinderCharacterSheet.tsx` (Stamina, HP, Resolve, EAC/KAC, saves,
  initiative, BAB, skills, spells, credits, bulk, melee/ranged attack and a Weapons table), not the Pathfinder layout;
  CMB, CMD, Touch and Flat-Footed do not appear. Every number is an engine explanation row rendered once, pinned by
  `apps/desktop/src/characterHub/starfinderSheet.test.ts` (an `sf.*` row is the only source of a total, so there is no
  hand-kept desktop table).
- **Abilities** — the sheet's "Abilities" button opens the same `AbilitiesTab.tsx` the Pathfinder sheet uses, over
  `abilities.rs` with the sub-tabs the engine serves a Starfinder character; picks are made and removed there.
- **Level up** — `StarfinderLevelUpDialog.tsx` over `preview_starfinder_level_up` / `level_up_starfinder_character`.
  Multiclass is refused by the engine (`sf_chassis.multiclass_key_ability`).
- **Feats, spells and gear** — `StarfinderChoicesDialog.tsx` / `StarfinderChoicesPanel.tsx` over `sf_choices.rs`; gear is
  added through `append_to_character` and `StarfinderAdapter`. Feat counts are printed, not enforced.
- **Catalogs** — with Starfinder selected the landing screen offers the six Starfinder catalogs instead of the
  Pathfinder links (`starfinderCatalog/StarfinderCatalogScreen.tsx`, `list_starfinder_catalog`).
- **Harnesses** — ui-smoke rows `build-/open-starfinder-{soldier,mystic,technomancer,envoy}` create each seed through the
  creation flow, level it, give it feats/spells/gear and reopen it from the saved store; the harness runs against an isolated
  `XDG_DATA_HOME` and records the real store's entry count and sha256 before and after (`127` rows on `tranche-18`, `14` Starfinder; `103` at SD-37).
  `sf_oracle_parity.rs` is the oracle-parity gate (see [homebrew-and-oracle.md](./homebrew-and-oracle.md)). The three
  Pathfinder seeds (Aldric, Elowen, Tomas) have render hashes (`pf_seed_render_hash.rs`; `pf_catalog_dump_hash.rs` hashes the Pathfinder catalog
  outputs); Starfinder has none.

## Cyberpunk RED surface

Under the Cyberpunk Red chip on `LandingScreen.tsx` (`CharacterHubPage.tsx` routes to Create, the sheet and the catalogs; the Improve dialog opens from the sheet):

- **Create** — `CyberpunkCreateForm.tsx` (layout in `cyberpunkCreateLayout.ts`, request model in `cyberpunkCreationModel.ts`) over
  `preview_cyberpunk_character` / `create_cyberpunk_character`: Streetrat, Edgerunner and Complete Package STATs, the Lifepath, the
  skills allocator, Role Ability at Rank 4 with its sub-choices, a starting kit with cash and a cyberware pack with a Humanity preview.
  Every number comes from a `cpr.` row; the desktop holds no Cyberpunk table.
- **Sheet** — a saved Cyberpunk RED character opens `CyberpunkCharacterSheet.tsx` (boxes placed by `cyberpunkSheetLayout.ts`, rows read by
  `cyberpunkSheetModel.ts`: STATs, HP, Seriously Wounded, Death Save, Humanity, 66 skills, wound track, Role Ability, armour, weapons with
  range DVs, cyberware, a Cyberdeck block, Reputation, Improvement Points, Lifepath and a critical-injuries checklist), never the Pathfinder
  layout. Ticking an injury saves through `save_cyberpunk_criticals` and the sheet re-renders from the engine's answer. Text rules are
  printed (`cpr_sheet_print.rs`), not simulated, and dice stay literal.
- **Improve** — `CyberpunkImproveDialog.tsx` (`cyberpunkImproveModel.ts`) over `preview_cyberpunk_improvement` / `apply_cyberpunk_improvement`.
- **Catalogs and tools** — with Cyberpunk Red selected the landing screen offers the Cyberpunk catalog groups instead of the Pathfinder links
  (`cyberpunkCatalog/CyberpunkCatalogScreen.tsx`, `list_cyberpunk_catalog`); that screen also hosts a Cyberdeck calculator
  (`cyberpunkCatalog/deck/CyberpunkDeckScreen.tsx`, `compute_cyberpunk_deck`) and a GM reference page
  (`cyberpunkCatalog/gm/CyberpunkGmPage.tsx`) that shows the corpus's `print_only` kinds as read-only tables and text.
- **Starters** — three starter characters are seeded on a fresh install and returned by Restore starter characters (see
  [persistence.md](./persistence.md)).
- **Harnesses** — 23 of the 127 ui-smoke rows are Cyberpunk rows (`jq -r '[(.rows|length), ([.rows[]|select(.id|test("cyberpunk"))]|length)]|map(tostring)|join(" ")' apps/desktop/scripts/ui-smoke/spec.json` → `127 23`). The Pathfinder render-hash pair and the Starfinder seed-line files are unchanged by it.

## STC-49: gear tabs and campaign screens

Frontend files unless named. Decisions in `docs/stc/stc-49-gear-tabs-and-campaign-screens/decisions.md` (D-n below).

- **Gear tabs** (`GearScreen.tsx`, `characterHub/gearPlaces.ts`). Three tabs, Loadout, Pack, Stash (`GEAR_TABS`; `role="tablist"`, arrow keys). `gearPlaces(rows, slotlessWearable)` gives every row one place: `worn`, `pack`, `stash`, `looseWearable` (a carried slotless wearable) or `toMove` (D-4, D-10). The page does not scroll; only the lists do (D-3).
- **Loadout** (`LoadoutFigure.tsx`, `loadoutSlots.ts`, `loadoutList.ts`): a vector line figure with a numbered dot per slot and a slot table beside it; the list holds only wearable items, wherever they are, with a place tag; worn slotless items are extra rows with no dot (D-13). Sets live here.
- **Wear and take off** (`gearWear.ts`): a dropped item picks its slot; a slot in use swaps; Ring takes the first empty place; hands are settled by the item's needs (D-5 to D-8). Item kind comes from `gearKind.ts` (broad kind: weapon, armor, gear, magic item).
- **Pack and Stash** (`gearPack.ts`; the Stash tab in `GearScreen.tsx`): a table with weight and type before the name; the column buttons sort inside each container only (D-13). The pack icon and vault icon (`gearIcons.ts`) act on the selected row and accept a drop; the pack icon picks the carried container with the most room (`mostRoom`) and tags "(over capacity)" when none fits; it is disabled with a reason when no container is carried (D-9).
- **One-time move** (`gearOneTimeMove.tsx`): on opening the tabs, each `toMove` row is moved by the existing `move_equipment_copy`, and a note lists the moves. Held by the data, not by a stored mark (D-11).
- **Stat line** (`statLine.tsx`): a triangle on the sheet folds the stat block into one line (HP, Initiative, AC, Encumbrance) read from the same sources as the open block; open at each app start (D-14). The Gear tab shows the line only.
- **Navigation** (`hubNavigation.ts`): `loadCancelTarget` sends Cancel on Load back to the open sheet, or to the main screen when the sheet's character was deleted; a campaign return survives Open then Cancel (D-16).
- **Rule-pack characters** (`packs/build/packCharacterList.ts`, `LoadCharacterScreen.tsx`): one Load list. `loadListRows` merges the core characters and the saved pack characters into one list, newest first, one date label, each row keyed `core:<id>` or `pack:<id>`; there is no section or Open button of its own. A click selects a row; a pack row's preview (`PackPreview`) shows its name, the pack's name, the date and the engine rows from `pack_load_character`, and no portrait. Load opens a pack row on its pack's screen. Delete asks first, then sends a pack row to `pack_delete_character` (never to the core `delete_character`, which answers ok for a missing folder) and reads the list again. Clone, Export and Import work for a pack row through `pack_clone_character`, `pack_export_character` and `pack_import_character`; Import tries the pack import first and only a file that is not a pack character reaches the core import, and a file whose pack is not stored shows the pack's lines and saves nothing. The rows show under every rule set chosen on the landing. Close before the save asks (D-29).
- **Campaign Manager** (`campaign/CampaignManagerScreen.tsx`): `CampaignManagerDisplay` is a static div; the bottom bar reads New campaign, Open campaign (disabled with no selection), Open folder, Edit, Help, Cancel (D-17).
- **Adventure Log** (`campaign/tabs/AdventureLogTab.tsx`, `AdventureLogView.tsx`, `adventureLogModel.ts`): list on the left, read-only pane on the right (the first row when none is selected); toolbar Add, Edit (reads Done while the editor is in the pane), Delete, which asks "Are you sure? This will delete for all users." and calls `delete_adventure_log_entry` via `boundary/campaignFolder/adventureLog.ts` (`codex::campaign::adventure_log::delete_entry` removes one `Adventure Log/<name>.md`, nothing else). The In-game date column shows only when the campaign's `showAdventureLogDate` is on (Create and Edit Campaign dialogs; see [persistence.md](./persistence.md)) (D-18 to D-21).

## Frontend directory map

All paths below are under `apps/desktop/src/`.

**`characterHub/`** — the mode machine above, plus the character-creation and character-sheet
machinery: `composeCreateCharacterRequest.ts` (pure request builder), `characterHubRuntime.ts` (DI
runtime layer), `buildCharacterHubListSurface.ts` / `buildCreateCharacterOutcomeSurface.ts` (pure
surface builders), `characterHubModel.ts` (race/class catalogues, PF1 math helpers),
`characterProgression.ts` / `skillsModel.ts` (level/skill-point math), `previewData.ts`
(browser-preview fallback), the item-picker machinery (`ItemPickerModal.tsx`, `itemPickerFilter.ts`,
`buildItemPickerConfig` in `CharacterSheet.tsx`), and per-tab model files (`spellsTabModel.ts`,
`featsTabModel.ts`, `traitsTabModel.ts`, `weaponsTabModel.ts`, `defenseSavesModel.ts`,
`encumbranceTabModel.ts`, `petsTabModel.ts`, `classFeaturesModel.ts`, and others — one model file per
sheet tab, each with its own `*.test.ts`), plus the screen/dialog components (`LandingScreen.tsx`,
`CreateCharacterForm.tsx`, `LoadCharacterScreen.tsx`, `CharacterSheet.tsx`, `LevelUpDialog.tsx`,
`SkillAllocationDialog.tsx`, `PortraitUpload.tsx`, `CharacterListRow.tsx`, `CorpusIngestDiagnosticPanel.tsx`,
`StarfinderCreateForm.tsx`, `StarfinderCharacterSheet.tsx`, `StarfinderLevelUpDialog.tsx`, `StarfinderChoicesDialog.tsx`, `StarfinderChoicesPanel.tsx` (the Starfinder surface above), `StubScreen.tsx` — unreferenced today, see "Corrections" above).

**`dmToolkit/`** — real DM-facing surface: `DmToolkitScreen.tsx`, `EncounterBuilderScreen.tsx`, plus
model files for encounter building, DM console export, session history, and DM-to-player links
(`encounterBuilderModel.ts`, `dmConsoleExport.ts`, `dmConsoleModel.ts`, `dmHistoryModel.ts`,
`dmLinksModel.ts`, `dmRecordModel.ts`). Backed by `rate_encounter` and `export_dm_console`.

**`campaign/`** — the campaign folder's screens (`CampaignManagerScreen.tsx`, `CreateCampaignScreen.tsx`,
`EditCampaignScreen.tsx`, `CampaignSheet.tsx`, `CampaignMigrationScreen.tsx`, `CampaignHelpScreen.tsx`), the four
tabs under `campaign/tabs/` (`PartyResourcesTab.tsx`, `AdventureLogTab.tsx`, `MapsTab.tsx`, `WikiTab.tsx`) and their
pure models (`campaignFolderModel.ts`, `campaignMembersModel.ts`, `campaignMigrationModel.ts`, `campaignHelpModel.ts`,
`charactersModel.ts`, `adventureLogModel.ts`, `mapsModel.ts`, `wikiModel.ts`, `tabs/partyResourcesModel.ts`).
Everything is read from the folder through `boundary/campaignFolder/` — see [persistence.md](./persistence.md).

**`editor/`** — the Markdown editor every campaign tab mounts (`MdxMarkdownEditor.tsx`, MDXEditor; `mdxPlugins.ts`
its plugin list) and the free-text field the sheet and dialogs mount (`MarkdownField.tsx`): `mdxWikilinks.tsx` with
`wikilinks.ts` (`[[` completion and link clicks), `autosave.ts` (writes 1 s after the last edit and on blur,
comparing the file's mtime first; a difference raises "Changed on disk" and blocks writes until answered), `imageDrop.ts` (drag-in images to
`Attachments/`) and `roundTrip.ts` (the file is written back byte-for-byte: BOM, line endings and the final newline
kept; fixtures under `editor/fixtures/`).

**`classCatalog/`, `raceCatalog/`, `spellCatalog/`, `equipmentCatalog/`, `intelligentItemCatalog/`,
`monsterCatalog/`, `companionCatalog/`** — near-identical catalog browsers, each a `*Screen.tsx` +
`*Runtime.ts` pair (see the DI pattern below). **`starfinderCatalog/`** is the Starfinder equivalent
(`StarfinderCatalogScreen.tsx`, `starfinderCatalogModel.ts`); **`cyberpunkCatalog/`** is the Cyberpunk RED equivalent
(`CyberpunkCatalogScreen.tsx`, `cyberpunkCatalogModel.ts`, plus `deck/` and `gm/`).

**`testerWorkbench/`** — the tester workbench and its feedback composers: `loadTesterWorkbenchSurface.ts`
/ `loadTesterWorkbenchSurfaceRuntime.ts` assemble the `TesterWorkbenchSurface` driving `App.tsx`'s
"Developer" tab. Subdirectories: `diagnostics/`, `status/`, `update/`, `feedback/` (bug/enhancement
composers — detailed in [update-and-feedback.md](./update-and-feedback.md)). **SD-36 Epic B removed**
the support-debt and breadth-claim-audit panels that used to live here (`SupportDebtPanel`,
`BreadthClaimAuditPanel`) along with the retired `v06_work_inventory`/`reach_gate` instruments they
read from — confirmed absent by grep across `apps/desktop/src`.

**`operatorTriage/`** — `buildOperatorTriageDraft.ts`, a single pure draft-builder module; no UI
component.

**`feedback/`, `update/`** — the real self-update chain and the browser-handoff half of feedback
submission, both covered in [update-and-feedback.md](./update-and-feedback.md).

**`release/`, `releaseChecks/`** — tests-only directories (only `*.test.ts` files, no implementation
module): `release/` holds `buildVersionTriple.test.ts`, `releaseClosureChecklistDoc.test.ts` and `windowConfig.test.ts`;
`releaseChecks/` holds a re-anchored `releaseClosureChecklistDoc.test.ts` and `buildLabelFixtureFreshness.test.ts`
(its `buildVersionTriple.test.ts` duplicate was merged into `release/`'s in STC-44 E3.3). See
[release-pipeline.md](./release-pipeline.md).

**`settings/`** — the settings modal and its panels. `SettingsModal.tsx` defines `SettingsTab =
'appearance' | 'print' | 'friends' | 'update' | 'bug' | 'enhancement' | 'developer'`. `PrintPanel.tsx` / `printPaper.ts` hold the paper every printed sheet uses (A4 until the player picks US Letter, `localStorage`); `printSections.ts` holds the print dialog's eight ticks per character (`localStorage` `codex.print.sections.<characterId>`; first time: Primary, Abilities and Feats, Inventory); `featPickerPreference.ts` holds the feat picker's "Hide feats I don't qualify for" setting. `AppearancePanel.tsx`
/ `themeMode.ts` / `communityTheme.ts` / `ThemeBrowserModal.tsx` / `obsidianThemeCatalog.ts` handle
theme selection, localStorage-backed. `FriendsSection.tsx` / `friends.ts` is a localStorage-backed friends list
(the Friends tab); `DeviceNameField.tsx` edits this device's name (`set_device_name`, the name a campaign backup's
`master.json` shows). There is no Google Drive panel.

**`testSupport/`** — shared test fixtures and the ui-smoke frontend probe: `makeSurface.ts`,
`makeCharacterSummary.ts`, `asserts.ts`, `uiProbe.ts` (the DOM-snapshot/command-channel client
described above).

**`boundary/`** — the Tauri IPC wrapper layer described above.

## The surface/runtime DI pattern

Nearly every screen follows the same dependency-injection shape: a pure `build*Surface` (or
`compose*`) function with no I/O, paired with a `*Runtime.ts` module supplying the real boundary
loader under Tauri and a hardcoded browser-preview fallback otherwise. Screens call only the
`*Runtime` function; they never import `invoke()` or a boundary file directly. See the sequence
diagram above for the worked `create_character` example, and [conventions.md](./conventions.md)
§"`build*Surface`/`*Runtime` DI + browser-preview fallback" for the cross-cutting statement of the
rule.

The catalog screens follow the identical shape but with a fallback: `loadClassCatalogRuntime()`
returns a small hardcoded `buildPreviewCatalog()` array when `!hasTauriRuntime()`, letting the screen
render in the Vite browser preview without touching Tauri. Character creation has **no** such
fallback — `boundary/loadCreateCharacter.ts` throws outside a Tauri runtime, since a fabricated
"created" outcome would misrepresent persistence.

## Character flow

**Landing** (`LandingScreen.tsx`) offers six rule-set chips, of which three are selectable (`available: true`:
Pathfinder 1e, Cyberpunk Red and Starfinder 1e; Solarus Arcanum, Traveller MGT 2e and World of Darkness are shown disabled;
`awk '/available: true/{t++} /available: false/{f++} END{print t, f}' apps/desktop/src/characterHub/LandingScreen.tsx` → `3 3`),
and action banners: New Character, Load Character, Campaign Manager (gated), DM Toolkit (real, see above), and the
catalog browsers of the selected system: the seven Pathfinder browsers, the six Starfinder catalogs
(§"Starfinder 1e surface"), or the Cyberpunk RED catalog groups (§"Cyberpunk RED surface").

**Create** (`CreateCharacterForm.tsx`) drives the DI chain in the sequence diagram above.
A saved Pathfinder character opens on its sheet: the form saves the bio, then the Custom data, then
`CharacterHubPage.tsx` makes one `load_saved_character` call and goes to mode `sheet`; Close on that sheet
goes to the Load list. `afterCreate` (`hubNavigation.ts`) decides where the player lands: the sheet; the form with a
message when the saved character could not be opened (Create then stays disabled, so the draft is not saved
twice); no jump when the player has left the form. A bio or Custom save that failed shows in the sheet's
alert (`openingWarning` of `CharacterSheet.tsx`). A refused create stays on the form with its reasons. The create forms of the two
other built-in systems do not open the sheet: they show their own result.
The class picker reads the engine's class roster: `list_class_creation_roster`
(`apps/desktop/src-tauri/src/character_hub.rs`) serves `class_census::class_creation_roster()`, and
`classRoster.ts` / `classCatalog.ts` install it. The roster offers **59** classes — every
non-prestige class the class census measures `Computed` at every level of its own sweep and that
states a hit die (63 of 63 non-prestige Computed, less the 4 Ex-* states, census-only by ruling),
grouped by family (`<optgroup>`), each with its own `max_level`. Census `roster_offered=59`
(`cargo run --locked -j 8 --bin class_census -- --json <path>`, 2026-09-26). While the roster loads,
nothing is offered; if the command fails, the form prints `class roster unavailable: <diagnostic>`
and falls back to the compiled-in 31-row `CLASS_OPTIONS_FALLBACK` (`characterHubModel.ts:421`).
The census sweep holds race fixed to a single Human fixture, so "every level" is proven, "every race"
is not proven by this instrument — see [status.md](./status.md) §Posture for race-creation breadth.

### The Create screen's columns and Manage dialogs

The window opens maximized (`tauri.conf.json`) and the Create screen uses the whole width
(`layout/screenLayout.ts`).

- **Levels** (`LevelsPanel.tsx`, `levelsModel.ts`): classes are added one level at a time from a
  dropdown. Level 1 takes the full hit die; each later level defaults to die/2 + 1 (rounded down) with
  a dice button to reroll. The rolls plus the Constitution modifier fill the HP box.
  `CreateCharacterRequest` carries `additionalLevels` (applied through `apply_level_up`) and
  `hitPointLevels`, validated by `validate_hit_point_levels` and saved as `hit_points.json`;
  the sheet reads them back (`load_character_hit_points`), so HP is not re-rolled on reload.
- **Manage boxes** (`ManageBox.tsx`) open **Manage dialogs**. Pick-once options (racial traits,
  traits, feats) use `TransferListDialog.tsx` over the pure `transferListModel.ts`: Options and
  Selected columns with `<` `>`, a **Qualified** filter (on by default), the remaining count on top,
  the clicked item's full description below. Spells use the same dialog with a **per-spell-level
  quota** (`groupLimits`) and a read-only **Innate** column. Skills reuse `SkillAllocationDialog.tsx`
  (`+`/`-` ranks, remaining points on top). Equipment uses `CreationEquipmentDialog.tsx`.
- **Draft questions.** "Qualified" for an unsaved character is asked of the backend
  (`list_feats_for_draft`, `draft_spell_options`) through `build_create_input`, the same builder
  `create_character` uses, so what the dialog offers is what creation accepts.
- **One atomic create.** Feats, skill ranks, spells and equipment ride on `CreateCharacterRequest`
  (`selectedFeats`, `skillAllocations`, `selectedSpells`, `selectedEquipment`, `priceMode`) and are
  applied inside `build_create_input` before the build is computed. A refusal saves nothing:
  `create.feat_unqualified`, `create.equipment_unaffordable`, `create.equipment_no_price`.
- **Starting money** is the class's maximum roll (`money::starting_wealth_max_gp`, 53 classes; 6
  classes publish none and start at 0 gp with a note: `money::starting_wealth_unpublished_reason`).
  PCGen carries no starting-wealth token; the values come from the d20pfsrd class pages.
- **Pricing** (`priceMode.ts`, `PriceModeControl.tsx`): cashless / buy 100% sell 50% (default) /
  character build 100/100. It is chosen on the equipment screen and **never saved** on the character.
- **Equipment categories** (`equipmentCategories.ts`, `ItemPickerModal.tsx`): a category rail plus
  search over `data/equipment_types.json`, which `crates/codex-ingest`'s `gen_equipment_types`
  derives from PCGen's TYPE data.
- **Custom** (`character_custom.rs`, `customModel.ts`, `CustomDialog.tsx`, `CustomTab.tsx`): grants
  and house-rule records in `custom.json`. An *ability* grant is baked into the saved ability score
  (new revision), so every derived number stays the engine's. *Hit point* and *skill point* grants
  are added by the sheet to the HP total and the skill pool. A count grant raises a maximum by its amount
  (at least 1; many may stack): `feat_budget` adds the feat budget's `custom` pool, `ability_pool:<traits |
  class_features | background | misc>` that Abilities sub-tab's pool, and `spells_known:<class>:<spell level>` is saved
  on the character as a selected choice the engine's known count reads. A `feat_budget` or `ability_pool:` grant prints
  on the math sheet as a step of the count it raised, with its amount and its note. Custom feats, spells and magic devices
  are raw objects (name, stat lines, description) that are listed and printed; the engine does not
  compute from them. Custom **equipment** may also state `bonuses` (target from a fixed list:
  attack, damage, ac, each save, each ability, each skill, speed, initiative, hit_points, cmb, cmd;
  `bonus_target_is_known`) and a body `slot`, and be `worn` or `leftBehind`; a worn item's bonuses
  are stacked by the engine's type rule (`WornItemBonuses`) and its slot counts against stock items'
  (`list_held_equipment_at_root`). A text-only record is unchanged. `custom.json` also holds the
  **Overrides** group (`Overrides`: feats without prerequisites, weapons and armor without
  proficiency, spells outside the class list, ignore slot limits, alignment
  restrictions, encumbrance; no flag lifts a count, which a Custom tab grant raises), each flag read by the command that enforces the rule it names; what a
  flag let in is recorded in `ledger.json`'s `admitted` list and tagged on the sheet and the print.
- **Gear screen** (`GearScreen.tsx`, `gearScreenModel.ts`, SD-41): the Gear tab's equipment area. The left side
  lists the held stacks with the engine's weight labels (filter All / Equipped / Not equipped), then one table per
  container copy holding its direct contents (`containerTables`). The right side is the location tree: the worn slots,
  Equipped, Carried with containers nested, and Not Carried, each container showing its `containerLoads` figure
  ("x of y lb", flagged when over capacity unless the "Ignore container capacity limits" override is on). A row moves
  through its "Move to" menu or by drag and drop (`DRAG_FORMAT`; `tauri.conf.json` sets `dragDropEnabled: false` so the
  webview receives HTML drag events); Drop moves it to Not Carried (a container with its contents still inside), Sell
  and Discard are separate; Discard of a container holding anything asks "Empty first?" with Yes (its contents move to
  Carried), No (they are discarded with it) and Cancel. The set bar creates,
  renames, deletes and activates sets. A copy is offered and accepted only in a slot of its kind
  (`slot_kinds_allowed`; the slot override lifts it). Identical copies at one place are one row with a count; a
  container copy that holds anything is its own row, and copies with different names never share one; Move to asks "how many?" to split a stack.
  One Customize button per row (`CustomizeCopyDialog.tsx`) renames that copy or attaches a modifier to it; selecting a
  row opens `GearDetail.tsx` (`describe_held_equipment`). The screen sums nothing: every weight and load is the load
  response's.
- **Market** (`MarketDialog.tsx`, `marketModel.ts`, `BuyCustomDialog.tsx`, `CreateItemDialog.tsx`, SD-41): a table of
  Item, Price, Weight and Slot, sortable on every column (`sortEntries`), a description box for the selected row, "Only
  Show Affordable" (`affordable`, against the character's balance the sheet passes in, at the active price mode), a Quantity, and Negotiate on
  Buy and on Sell. `purchase_equipment` and `remove_equipment_selection` take a piece `quantity` and an optional
  `negotiatedPriceCopper`; a row with no price buys only through Negotiate (`buyRoute`). Purchases land Carried. Buy
  Custom and Create open their own dialogs (commands above).
- **Campaigns on the sheet** (`CampaignMembershipDialog.tsx`, `campaignMembershipModel.ts`, SD-41): the Campaign
  field opens a dialog listing the known campaign folders with a checkbox each; saving writes `campaigns.json`
  (keeping each membership's stand-in flag and backup counter) and writes the character's backup into each active
  campaign's `Characters/`. Under Skills, one "Open <name>" button per active campaign opens it in
  the Campaign Manager. A failed campaign copy shows as "Campaign copy failed: …" from the load response's
  `mirrorWarnings`.
- **Print** (`PrintDialog.tsx`, `boundary/saveSheetPdf.ts`, `print/`): the sheet's "Print" opens a dialog with the paper (A4 or US Letter, starting from Settings, Print) and eight section checkboxes in box order (Primary, Abilities and Feats, Inventory, Spellbook, Bio, Progression, Math, Notes), remembered per character by `settings/printSections.ts`; Starfinder and Cyberpunk RED read Primary, Spellbook, Bio and Math. The dialog sends the character's campaigns with every print. **Save PDF** asks where with the native save-as dialog; **Print** has the backend write the same PDF to a temp file and open it in the system PDF viewer. Rust makes the PDF (`save_sheet_pdf`, `print_sheet_pdf`); there is no `@media print` path and no `window.print()`.

Class facts come from the engine, not desktop tables (SD-36 F6a/F6b,
`docs/stc/stc-36-consolidation/artifacts/epic-f/stage-f6/`): `list_class_facts`
(`class_facts_sheet_rules.rs`) serves each held class's weapon proficiency, caster level and class
skills; `classFactsModel.ts` folds them for the Weapons tab, the Caster Level box and the Skills panel.
Answered at every level on the 59 offered classes (`every_roster_class_answer_is_counted`): weapon
proficiency 59 of 59, caster level 59 of 59, class skills 50 of 59 — the 9 ACG classes print
`Class skills Unknown for <Class> (<reason>)` (an unresolved `Class|<Class>` edge in the package, a
converter step). Hit points: the roster's die is `hit_die_source` (bespoke module first, then the
converted record), so 0 of 59 print HP `Unknown`. Hand-kept class tables in `apps/desktop/src`: 0
(`MARTIAL_WEAPON_CLASSES`, `CASTER_CLASSES`, `CLASS_SKILLS` deleted); `CLASS_OPTIONS_FALLBACK` is
read only when the roster command fails, with the failure printed. Feat skill bonuses (Alertness and
39 more of 43) fold from the feat record into the skill totals.

**F7 sheet-visible fixes** (`docs/stc/stc-36-consolidation/artifacts/epic-f/stage-f7/`): the
Weapons tab's "Also proficient with" line filters to weapon records only — PCGen pseudo-weapons
(Flurry of Blows, Spells (Ray)/(Touch), Splash Weapon, Unarmed Strike, Grapple) print on 0 of 8
sampled app characters (were shown on several NPC/monk/samurai-style classes). A class-skill list
holds only converted skill records (Samurai's `samurai_mount` dropped). The Abilities panel prints
`list_class_facts`'s companion field, the character's own `abilityScores`, never
`10 + 2×modifier`; every odd score (Elowen's Con 13, Aldric's Str 19) now prints correctly. Expert,
Summoner and Psion canonical Path-A picks print `(default pick)` beside the skill/family they grant,
3 of 59 roster classes. Prestige and Level Up requirement lines print the skill's label, never a
slug (`level_up_option_filter::skill_label`).

**Level Up** (`LevelUpDialog.tsx`) reads `list_level_up_class_options`: advance a held class, add a
roster base class, or add any census prestige class. Prestige classes are always offered; each
prints its entry requirements met/unmet/situational (by label, not raw choice id: 0 of 286 requirement lines carry a raw id, re-confirmed unchanged by SD-36 F7c) and never blocks the choice (SD-36 Epic F §9). An option the multiclass gate refuses (`level_up_mix_blocker`) is shown disabled with the gate's named reason, listed under "Cannot be taken (N)", and Accept stays disabled for it (SD-36 F6c: on a Human Fighter 6, 123 of 133 options compute, 10 are refused with the blocker shown — the 6 FS-15 prestige classes and the 4 Unchained base classes, FS-27).
UI evidence: ui-smoke rows `create-character-{samurai,magus,warrior,kineticist,inquisitor-generic}`
and `level-up-fighter6-into-arcane-archer[-accept]`, 7 of 7 green
(`docs/stc/stc-36-consolidation/artifacts/ui-smoke/f4/results.json`). See
[status.md](./status.md) §"Class/level compute coverage — corpus-wide" for the full class table —
not restated here.

**Sheet** (`CharacterSheet.tsx`) renders a Pathbuilder-style three-column layout, consuming
`LoadSavedCharacterResponse`'s `PilotSnapshotDto` (ability modifiers, BAB, saves, baseline AC, skill
modifiers) and `CorpusDerivedDto` (spell-school/equipment reachability). Per-tab model files
(`spellsTabModel.ts`, `featsTabModel.ts`, `traitsTabModel.ts`, `weaponsTabModel.ts`, `petsTabModel.ts`,
`encumbranceTabModel.ts`, `classFeaturesModel.ts`) each pair with a real mutation command:

| Tab / action | Mutation command | Persists? |
|---|---|---|
| Add/remove equipment (manual) | `add_equipment_selection` / `remove_equipment_selection` | yes |
| Buy equipment (deducts gold) | `purchase_equipment` | yes |
| Attach an equipment modifier (deducts gold) | `attach_equipment_modifier` | yes |
| Toggle equipped/carried | `set_equipment_active_state` | yes |
| Add/remove a spell | `add_spell_selection` / `remove_spell_selection` | yes |
| First spell bootstrap (Known + Prepared together) | `record_and_prepare_spell_selection` | yes |
| Add/remove a feat | `add_feat_selection` / `remove_feat_selection` | yes |
| Add/remove a character trait | `add_trait_selection` / `remove_trait_selection` | yes |
| Skill allocation dialog accept | `set_skill_allocations` (wholesale replace) | yes |
| Level-up dialog accept | `level_up_character` (previewed first via `preview_level_up`) | yes |
| Bio panel (alignment, deity, sex, age, height, weight, hair, eyes), Languages, and the Biography and Notes tabs (one text area each, saved on blur) | `update_character_bio` / `load_character_bio` | yes — `bio.json` sidecar (see [persistence.md](./persistence.md)) |
| Money adjustments | `load_character_money` / `adjust_character_money` | yes — `money.json` sidecar |
| Portrait upload/view/delete | `save_character_portrait` / `load_character_portrait` / `delete_character_portrait` | yes — `portrait.png` |
| `☰ Menu` → Open / Recompute / Clone / Export / Print | real handlers, no bare no-ops | Recompute/Clone/Export persist or read; Print opens `PrintDialog.tsx`, whose Save PDF and Print call `save_sheet_pdf` and `print_sheet_pdf` |

`record_and_prepare_spell_selection` exists specifically to break a bootstrap deadlock: a Wizard's
`Computed` gate requires a non-empty recorded **and** a non-empty prepared spell set simultaneously,
but `add_spell_selection` only ever appends one spell in one mode per call, and an intermediate state
that doesn't independently reach `Computed` is never persisted — so the character's *first* spell must
be recorded and prepared in one atomic call. Every subsequent spell uses the plain
`add_spell_selection`.

`abilityScoreMethods.ts` defines the ability-score generation methods the Create form can offer
(`manual`, `pool`, `straight`, `pointBuy`, plus dice-roll variants); its own doc comment states
`manual` is "today's only behavior, kept as the default." `portraitImageProcessing.ts` does
client-side portrait prep (canvas-based center-crop + resize to `256`px, animated GIFs flattened to
their first frame) before any bytes cross the Tauri boundary — there is no image-processing crate on
the Rust side.

## State approach

There is no state-management library (no Redux/Zustand/etc.). Screen-level state is local `useState`
mode unions. **localStorage usage** (grepped exhaustively across `apps/desktop/src`):

- `campaign/campaignMigrationModel.ts`, `CampaignManagerScreen.tsx`, `CampaignMigrationScreen.tsx`,
  `boundary/campaignFolder/migrateCampaign.ts` — read the pre-folder campaigns (`codex.campaigns`,
  `codex.campaign.assets.<id>`) only to migrate them into campaign folders; campaigns themselves live on disk (see
  [persistence.md](./persistence.md)).
- `settings/friends.ts` — a friends list, same pattern.
- `settings/communityTheme.ts` — installed community theme CSS and the active-theme id.
- `settings/themeMode.ts` — light/dark/system theme mode.
- `settings/printPaper.ts`, `settings/printSections.ts` — the print paper and the print dialog's ticks per character.
- `settings/featPickerPreference.ts` — the feat picker's "Hide feats I don't qualify for".
- `campaign/campaignMembersModel.ts` — the last "Your name" typed on this install (`codex.campaign.yourName`), the creator's member #1 name.
- `dmToolkit/dmRecordModel.ts` — DM Toolkit records keyed by the campaign folder's path.

Everything else that looks persistent (bio, money, equipment/spell/feat/trait selections, skill
allocation, level-up) is real disk state reached through the mutation commands table above, not
localStorage — see [persistence.md](./persistence.md).

## Testing hooks

`apps/desktop/src/testSupport/makeSurface.ts` is the canonical fixture-building convention: a single
exported factory returning a complete, valid object with shallow-spreadable `overrides`. See
[testing.md](./testing.md) for `npm test` → `apps/desktop/scripts/run-tests.mjs` and the wider fixture
convention.

## How to extend

**Add a new screen** (worked example: any `*Catalog/` browser):
1. Add the Rust command (`#[tauri::command]` function + one line in `main.rs`'s `generate_handler!`).
2. Add `boundary/load<Thing>.ts` following `boundary/loadClassCatalog.ts`'s shape.
3. Add `<thing>/<Thing>Runtime.ts` with a real-boundary branch and a `buildPreviewCatalog()` fallback.
4. Add `<thing>/<Thing>Screen.tsx` calling only the `*Runtime` function.
5. Add a `Mode` variant to `CharacterHubPage.tsx`'s union, a `setMode('<thing>')` call site in
   `LandingScreen.tsx`, and a render branch in `CharacterHubPage.tsx`.
6. Add a ui-smoke row to `apps/desktop/scripts/ui-smoke/spec.json` (`{id, screen, steps, marker,
   expect}`), reusing an existing row's `setup` list to reach the new screen if it isn't reachable from
   a fresh landing state alone.

**Add a new Tauri command**: write the `#[tauri::command]` function (delegate to a private, unit-tested
`_at_root`/`_impl` core per [conventions.md](./conventions.md)'s command/pure-fn split), add it to
`generate_handler!`, add a `boundary/*.ts` wrapper (or document why not, per the boundary-rule
exceptions above), and add it to the command inventory table in this doc.

**Add a ui-smoke row**: read `spec.json`'s own `$comment` header first (row shape, `setup` semantics,
`op: 'select'`/`op: 'scroll'` details); reuse an existing row's `setup` chain to reach a nested screen
rather than duplicating the click path; every row must clear the `GLOBAL_FORBID` list on top of its
own `forbid`.

## Pitfalls

- **A stale doc claim is worse than no claim.** This doc's own 2026-09-15 pass asserted the DM Toolkit
  was a stub, the sheet menu had bare no-ops, and skill-allocation acceptance was in-memory-only — all
  three had already graduated to real, persisted behavior by this pass. Re-verify a "stub"/"no-op"
  claim against the actual current file before repeating it forward.
- **The corpus bundle must be regenerated, not hand-copied.** `gen-corpus-bundle.mjs` strips
  ingest-time PCGen residue; copying `data/corpus/` directly into `resources/corpus_bundle/` re-ships
  the exact PI/token leak the residue gate exists to catch. Always go through `npm run build` or
  `scripts/verify.sh`'s `corpus-bundle` stage.
- **`APP_RESOURCE_DIR` must be set before any corpus loader runs.** It is set once, in `main.rs`'s
  `.setup()` hook, before `seed_default_character_if_needed`. A refactor that reorders `.setup()`'s
  body, or a test harness that constructs commands without going through `main.rs`, will silently fall
  back to the exe-relative/`CARGO_MANIFEST_DIR` candidates — which do not exist on a tester's real
  install (this was the actual pre-SD-36 defect: an empty race roster in packaged builds).
  `first_candidate_root_carrying_corpus` is unit-tested as a pure function specifically so this can be
  covered without mutating the process-global `APP_RESOURCE_DIR`/`CODEX_DESKTOP_RESOURCE_DIR` state a
  concurrently-running test could also read.
- **`set_data_root` must run before the engine does.** The class-roster sweep is a `OnceLock` started from `.setup()`; a first engine call made before `set_data_root` caches its failure for the life of the process. Keep the `set_data_root` call above the roster thread in `.setup()`'s body.
- **`RUN_DESKTOP_AGENT` must be unique per concurrently-dispatched ui-smoke run** — it names the probe
  and command-channel files; two agents sharing a value will race each other's DOM commands.
  `resetToLanding()` runs before every row's own setup/steps and can leave the page mid-scroll if a
  row's own content pushed its own "Back"/"Cancel" affordance below the fold — the `op: 'scroll',
  direction: 'up'` step exists for exactly this recovery case.
- **`character_hub.rs` is 10,838 lines and growing** — every new mutation command (bio/money/HP,
  equipment purchase/attach, feat/trait selection) has landed in this one file rather than a
  `characterHub/` submodule sibling. Follow the module's own precedent of splitting out a submodule
  (as `appendToCharacter.rs`/`recomputeCharacter.rs`/`reSaveCharacter.rs` already did) before adding
  substantially more surface to it, rather than growing it further by default.
- **Not every mutation command goes through the rule-system adapter.** Only `append_to_character`,
  `recompute_character`, and `re_save_character` dispatch through `RuleSystemAdapter`. A new PF1
  mutation command added by copying `add_equipment_selection`'s shape will call PF1 free functions
  directly, same as its siblings — that is consistent with today's code, not a gap to "fix" by
  routing everything through the adapter.

## See also

- [update-and-feedback.md](./update-and-feedback.md) — the self-update chain and the feedback/defect-report submission chain in full detail.
- [release-pipeline.md](./release-pipeline.md) — how the channel index and update manifest this app fetches are published, and how the desktop installer itself is built.
- [rules-engine.md](./rules-engine.md) — the root `codex` crate's compute engine this app's `character_hub.rs` calls into.
- [persistence.md](./persistence.md) — `SavedCharacterStore` / `CampaignStore` on-disk formats, including the sidecar files this doc's mutation-command table references.
- [testing.md](./testing.md) — the desktop app's test runner and fixture conventions.
- [conventions.md](./conventions.md) — cross-cutting idioms (DI seams, honest-degradation wording, command/pure-fn split).
- [status.md](./status.md) — current capability/stub status across the whole repo.
