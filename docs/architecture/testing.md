# Testing

> Scope: testing philosophy and the full verification command set for this repo — this file
> doubles as the "how do I verify my change" runbook and as the reference for how this repo
> writes a test.
> Merge pass: **2026-10-07, `tranche/17` merged with `develop` @ `fd68740f60` (PR #396)** (SD-37 E7.9a): `packaged_resources.rs` and `no_baked_manifest_dir_in_production.rs` added below; floors as recorded in `scripts/verify-baselines.env`.
> Last verified: **2027-01-02 against `tranche-52` (STC-52)** for the "PR check" bullet. Earlier: **2026-12-06 against `tranche-45` (STC-45 E7.3)** for §"`scripts/verify.sh`" stage counts (51 stages, 40 quick; `slow-list-check` added), the `--quick` data rule, the test door (`scripts/run_tests.sh`), the slow-tier counts and the inventory count; each figure with the command beside it. Earlier: **2026-12-03 against `tranche-44` (STC-44 E5.2)** for §"`scripts/verify.sh`" stage counts and groups (50 stages, 39 quick), §"The slow tier, the test inventory and archived tests" (new), the test-naming rule (by role, no package names) and the removal of the denominator gate; each figure with the command beside it. Test-count floors were not re-recorded this pass (the E5.1 full run's figures are in the STC-44 retrospective). Earlier: **2026-11-20 against `tranche-22` (`fc465cddd1`, SD-42 E5.3)** for the test-count floors (re-recorded by SD-42 E5.1 from `verify.sh --full` on `cfa9776b66`: `RESULT: PASS`, root-full 6909 across 300 suites), the `codex-ingest` suite count (135 `tests/*.rs`, 187 binaries), the frontend test-file counts (212 `*.test.ts`, floor 216) and the ui-smoke spec counts (223 rows). Earlier: **2026-11-16 against `tranche-21` (`be27ecc83d`, SD-41 E5.3)** for the test-count floors (re-recorded by SD-41 E5.1 from one `verify.sh --full` run on `34d8e7f593`: 53 stages passed, 0 `test result: FAILED`), the `codex-ingest` suite and bin counts, the desktop `tests/*.rs` targets, the frontend test-file count, the ui-smoke spec counts and the corpus-sweep's price re-derivation. Earlier: **2026-11-14 against `tranche-20` (`2fd74a5c15`, SD-40 E5.4)** for the test-count floors (re-recorded by SD-40 E5.1 from one `verify.sh --full` run on `cc3cc92fde`: 53 stages passed, 0 `test result: FAILED`), the desktop `#[cfg(test)]` file count, `packaged_resources.rs`, the frontend test-file count, the ui-smoke spec counts and §"Print tests" (new). Earlier: **2026-11-07 against `tranche-19` (SD-39 E9.9)** for the test-count floors, file counts and floors line (re-derived from `scripts/verify-baselines.env` and `ls`); earlier: **2026-10-15 against `tranche-18` (`9d23977679`, SD-38 closure truth-up)** for the test-count floors (re-recorded by SD-38 E7.4
> from one full `verify.sh` run on `efe5e27a0a`: 53 stages passed, 0 failed), the root test-file count, the frontend test-file counts, the
> ui-smoke spec size and the Cyberpunk RED gates below. Earlier: **2026-10-07 against `tranche/17` (`b99c3d4b02`, SD-37 closure truth-up)** for §"The three crates" counts,
> §"`scripts/verify.sh`" stage counts, the Starfinder gates and the ui-smoke spec size, each re-derived by the command beside
> it. The test-count floors are the E7.2 full-run values recorded in `scripts/verify-baselines.env` (a full `verify.sh` run
> was not repeated this pass; logs in `docs/stc/stc-37-starfinder-1e/artifacts/epic_7/E7.2_logs/`). The SD-36 receipt
> history in §"The ui-smoke harness" and the Epic F instruments section were last verified 2026-09-29 against `tranche/16`.
> Also verified: **2026-10-07 against branch `tranche-16-ui` (base `develop` @ `157873a67e`)** for the release-tooling, packaged-resources and baked-path rows added to §"Standalone scripts" and the `codex-desktop` paragraph (the other counts below are as of the pass that follows). Earlier pass: **2026-09-29 against `tranche/16` (`165cc205e7`)** for §"The ui-smoke harness" (86-row
> spec, the F6/F7 receipt dirs, and the F6d isolated-app-data-root rule; figures from
> `stage-f6/f6d-receipt.md` and `stage-f7/merge-readiness-receipt.md`). Earlier pass: **2026-09-26
> against `tranche/16` (`e70a8745ed`)** for §"`scripts/verify.sh`" item 10 and
> §"The SD-36 Epic F instruments" (census, structural diff, sabotage parity, status-parity negative
> controls, ui-smoke). Earlier pass: **2026-09-20 against `tranche/16` (`424e93e93c`)** (SD-36 Epic D truth-up +
> this cycle's Epic C2 landed state: the `crates/codex-ingest` split (Epic A), the
> `pilot_compute` submodule split (Epic C1), and the table-driven `tests/class_level_progression_11_to_20`/
> `tests/class_level_progression_2_to_10` rewrite with vacuity guards and sabotage-parity proof (Epic C2.1/C2.2)
> are all committed and reflected below — both families' `rows.rs` exist and are documented in
> "Table-driven test families" and in their own section below; fixed a stale internal anchor link
> to that section left over from the "Epic C2, in progress" → "Epic C2, done" heading rename.
> Prior verification history (SD-35, SD-33, SD-31 sections) is retained only where its content is
> still current; superseded figures were replaced, not appended to.
> Maintenance: updated at SD closure — see [README.md](./README.md) §Maintenance contract

## Testing philosophy

- **Red → green is the expected posture, on every plane.** `AGENTS.md`'s non-negotiable rule 1:
  write or update a failing test before changing production code, confirm it fails for the
  intended reason, then implement the smallest change to pass (`AGENTS.md:34-39`). This applies to
  Rust, TypeScript, and the standalone Python/bash release scripts alike — see
  `scripts/release/__tests__/test-write-release-manifest.test.sh:6-9` ("Writes the test FIRST,
  runs it RED, then implementation, then GREEN, then refactor") and
  `tools/release/test_emit_channel_index.py:106`'s local-import comment, which exists specifically
  so the RED phase (test written, `jsonschema` not yet installed) still collects.
- **A test name is a claim, not a label.** A test file name states its subject by function, never the
  package that wrote it (`tests/corpus_catalogs/class_feature_catalogs_serve_converted_prose.rs`); a test function
  name states the claim itself as a full sentence
  (`every_record_the_class_feature_catalogs_serve_has_converted_prose`). A reader should learn
  what broke from the failing test's name alone, before opening the file. See
  [conventions.md](./conventions.md) §"Test file and function names" for the naming rule and
  §"Provenance naming" for why no new name carries a package (`sdNN`, `stc-NN`, `tranche-N`).
- **Presence gates are not correctness gates.** A test that asserts a field exists, a file was
  written, or a command exited zero proves *presence*; it does not prove the *value* is right. The
  derived-evaluator fixture seam (below) exists precisely because a `wiring_class: derived` unit
  being wired and rendering a number is not the same claim as that number being correct — the seam
  re-derives the expected value from a byte INDEPENDENT of what the engine parsed, so a bug that
  produces a plausible-looking wrong number still fails. When you can, write the correctness gate;
  when you can only write a presence gate today, say so in the test's own doc comment.
- **Oracle parity is a tool-side check, never a live dependency.** `crates/codex-ingest`'s
  `#[ignore]`-gated suites diff this engine's converted output against a pinned real PCGen
  checkout (`scripts/pcgen-oracle-pin.env`). The oracle proves the converter got the source bytes
  right at ingest time; nothing under `src/` or `apps/desktop/` reads PCGen, ever, at runtime — see
  [conventions.md](./conventions.md)'s PCGen-wall doctrine row. Oracle tests are opt-in
  (`--ignored`/`--include-ignored`) because they need a local PCGen data checkout no CI runner
  provides by default.
- **A static source-audit test walks a directory, it never lists files by hand.** `no_foreign_home_paths.rs`,
  `pi_table_sweep.rs`, and `generator_name_key_screening_static_audit.rs` all recursively walk
  `tests/`, `src/`, or `scripts/` at test time and assert a property of every file found — an
  explicit file list would silently stop covering a file added after the test was written. **When
  writing a new static-audit test, walk the directory; never enumerate the files it should
  check.**
- **A baseline is a floor with a written reason, not a target.** Every `BASELINE_*` entry in
  `scripts/verify-baselines.env` only ever moves because a real, measured run changed the number —
  each entry's own comment states which commit, which log, and why (a real test added, a family
  folded into fewer binaries, a suite moved to another crate). Lowering a floor to make a stage
  pass, without that paper trail, is the one thing this file never sanctions.
- **One full verify pass per batch, not a repeated clean gate.** Once `scripts/verify.sh` is
  green for a batch of changes, the next full run is triggered by the *next* batch, not by
  re-running the same gate on an unchanged tree "to be sure."
- **Every figure in this file states its denominator and the command that reproduces it.** See
  [conventions.md](./conventions.md)'s doctrine table. No stage enforces this any more: the denominator
  checker read closed packages' documents and was archived to `archived-tests/scripts/` (STC-44
  `decisions.md` §20 R1); review checks it.
- **A run that can be cut off pre-fills a not-run row.** A long-running sweep (the corpus-literal
  sweep, a per-book cycle) writes its full row set with a `not_run` disposition before starting,
  so a truncated run is visibly incomplete rather than silently reporting only the rows it reached
  — see `docs/retro/` for the incident (a 69-row suite truncated at 47 by a tool timeout was once
  reported complete) this practice exists to prevent.

## Quick reference: what to run for a given change

| You changed... | Run this |
|---|---|
| anything, per batch (AGENTS.md rule 10) | `python3 scripts/affected_tests.py`: prints the commands for the tests that name the changed files (a search by name: a test that reaches the file only through another module is not picked; the PR check is the gate), the slow tests it leaves to the PR check and the rule per file; exit 3 = FULL (a file most tests read: run the full set once); a file under "no rule" is widened, and the printed widened command is enough |
| anything, before the first commit and before each push of a session that has a part | `python3 scripts/owner_map.py check --part <part>[,<part>] --base <ref> [--package docs/stc/<folder>]`: one line per changed file outside the parts, with its owner (exit 1); exit 2 = an unknown part or a bad base; `owner_map.py place <file>` prints a file's part. See "PR check" under [The slow tier](#the-slow-tier-the-test-inventory-and-archived-tests) |
| a brief, dispatch prompt or package doc, before dispatch | `python3 scripts/brief_check.py <file.md>` (or `-` for stdin): lists each repo path that does not exist and each count with no command in its paragraph; exit 1 = findings; it cannot see a stale command, a wrong meaning, or a figure in a paragraph that holds any backticked command |
| merging a pull request | `scripts/merge_pr.sh <n>`: refuses unless the PR is open, mergeable and every check passed; deletes the worktree and branches only after the state reads MERGED, only when they point at the PR's head commit (the remote with a lease), never for a fork's PR; tests in `scripts/tests/test_merge_pr.py` |
| `src/**/*.rs` (rules-core) | `cargo test --locked` from repo root |
| `crates/codex-ingest/**/*.rs` (PCGen converter/oracle) | `cargo test --locked -p codex-ingest` from repo root |
| `apps/desktop/src-tauri/src/**/*.rs` | `cd apps/desktop/src-tauri && cargo test --locked` |
| `apps/desktop/src/**/*.ts(x)` | `cd apps/desktop && npm run typecheck && npm test` |
| any `.rs` you're about to commit | `cargo clippy --locked --tests -- -D warnings`, run in whichever of the three crates you touched (root, `apps/desktop/src-tauri`, `crates/codex-ingest`) |
| `scripts/release/*.py`, `scripts/release/*.sh` | the matching standalone script under [Standalone scripts](#standalone-scripts) |
| `tools/release/*.py` | the matching `tools/release/test_*.py` |
| a release-notes/manifest doctrine change | `scripts/tranche/tests/test_validate_tranche_notes.py` and `tools/ci/test_branch_promotion_guard.sh` |
| you added, moved, renamed or archived a test file | its row in `docs/testing/test-inventory.tsv`, then `python3 scripts/test_inventory.py render` and `python3 scripts/test_inventory.py check` |
| `data/sheet_rules/**` or the sheet-rule schema | `cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --check` and the shape-rule grep in [The sheet-rule data gates](#the-sheet-rule-data-gates) |
| `scripts/gen-corpus-bundle.mjs` or what it mirrors | `bash scripts/verify.sh --only corpus-bundle` and `cargo test -p codex-desktop corpus_bundle_parity` |

None of the standalone scripts below are wired into `npm test` or `cargo test` — each is invoked
directly, and none of them appear in `apps/desktop/scripts/run-tests.mjs`'s glob (`*.test.ts`
only) or in a Cargo test target.

## The three crates, and where their tests live

SD-36 Epic A split what used to be one crate into three (see
[conventions.md](./conventions.md)'s crate table). Each has its own test surface:

```mermaid
flowchart TB
    subgraph root["codex (repo root)"]
        rootlib["src/**/*.rs unit tests (#[cfg(test)])"]
        roottests["tests/*.rs integration suites"]
    end
    subgraph ingest["codex-ingest (crates/codex-ingest)"]
        ingestlib["src/pcgen_import, src/oracle_validation unit tests (crate-local)"]
        ingesttests["crates/codex-ingest/tests/*.rs (~110 suites)"]
        ingestoracle["#[ignore] oracle-parity suites (real PCGen checkout)"]
    end
    subgraph desktop["codex-desktop (apps/desktop/src-tauri)"]
        desktopinline["inline #[cfg(test)] modules, 34 source files"]
        desktopparity["corpus_bundle_parity_test.rs"]
    end
    subgraph frontend["apps/desktop frontend (TypeScript)"]
        fttests["src/**/*.test.ts, self-executing"]
        uismoke["scripts/ui-smoke DOM-probe harness"]
    end
    root -->|dev-dependency only| ingest
    desktop -->|path dependency| root
    desktop -.->|dev-dependency ONLY, never normal| ingest
    frontend --> desktop
```
*The three Cargo crates and the frontend, and which direction each test surface's dependency
points — `codex-desktop` never links `codex-ingest` in a normal build; the arrow is dashed to mark
that it is dev-only.*

- **`codex` (repo root)** — `cargo test --locked` runs unit tests inside `src/` plus every
  integration test file under `tests/*.rs`. There are **292** files matching `tests/*.rs`
  (`ls tests/*.rs | wc -l`, current). The last full-run floors recorded in
  `scripts/verify-baselines.env` (`grep -E '^[A-Z_]+=' scripts/verify-baselines.env | tail -n 20`,
  read with last-assignment-wins semantics — see below): `BASELINE_ROOT_LIB_TESTS=3211`,
  `BASELINE_ROOT_FULL_TESTS=6909`, `BASELINE_ROOT_TEST_BINARIES=300` (re-recorded by SD-42 E5.1). The post-Epic-A
  drop in root's counts was sharp (from `3402`/`7876`/`414` pre-Epic-A) because ~821 unit
  tests and ~859 integration-test entries that used to live under root src/pcgen_import and
  src/oracle_validation (former paths, no longer valid — both are now
  `crates/codex-ingest/src/pcgen_import/` and `crates/codex-ingest/src/oracle_validation/`), and
  their `tests/*.rs` callers, moved wholesale into `codex-ingest` (see the baseline file's own
  comment block for the full reconciliation).
- **`codex-ingest` (`crates/codex-ingest`)** — `cargo test --locked -p codex-ingest` (from repo
  root; it's a workspace member) or `cd crates/codex-ingest && cargo test --locked`. Recorded
  floors: `BASELINE_INGEST_FULL_TESTS=1922`, `BASELINE_INGEST_TEST_BINARIES=187` (`ls crates/codex-ingest/tests/*.rs | awk 'END{print NR}'` → 135
  `tests/*.rs` suites, `ls crates/codex-ingest/src/bin/*.rs | awk 'END{print NR}'` → 51 `src/bin/*.rs` unit-test targets, plus the lib target: 135 + 51 + 1 = 187). Its `#[ignore]`-gated
  suites are the oracle-parity tier (see [Corpus-gated tests](#corpus-gated-tests)); they need a
  real, pinned local PCGen checkout and do not run in a plain `cargo test`.
- **`codex-desktop` (`apps/desktop/src-tauri`)** — `cd apps/desktop/src-tauri && cargo test --locked`.
  A separate crate (`apps/desktop/src-tauri/Cargo.toml`, name `codex-desktop`) that path-depends on
  `codex` and dev-depends **only** on `codex-ingest` (never a normal dependency — the `crate-wall`
  verify stage checks this structurally: `cargo tree --locked -e normal,build` must show zero
  `codex-ingest` lines). Its tests are **inline `#[cfg(test)]` modules**, not separate `tests/*.rs`
  files. As of this verification, **62** source files under `apps/desktop/src-tauri/src/` carry
  one (`grep -rl '#\[cfg(test)\]' apps/desktop/src-tauri/src/ | wc -l`), including
  `corpus_bundle_parity_test.rs` (added for the corpus-bundle work — see
  [The corpus bundle](#the-corpus-bundle-and-its-parity-test) below), `spell_catalog.rs`,
  `race_catalog.rs`, `equipment_catalog.rs`, `character_hub.rs`, `update/transaction.rs`,
  `characterHub/appendToCharacter.rs`, `rule_system_adapter.rs`, `pf1_adapter.rs`, and
  `corpus_ingest_diagnostic.rs`, plus `update/seed.rs` and `update/deb_install.rs` (installed-state seeding and the `.deb` self-update verification, tested through injected `DebSystem`/config-dir seams). Four integration targets sit under `apps/desktop/src-tauri/tests/` (`ls apps/desktop/src-tauri/tests/*.rs | awk 'END{print NR}'` → 4). Because the crate has no lib target, two of them compile the modules they test by `#[path]`: `market_price_census.rs` (the Market price gate: every Market row is priced positive or listed in `data/price_overrides/price-unknown.json` with the sources tried; the included modules' own `#[cfg(test)]` suites build into this binary as well) and `old_save_loads_unchanged.rs` (declared `harness = false` in `Cargo.toml`, so `cfg(test)` is off, the module suites are not compiled a second time, and `main` runs one check: an old save keeps its AC and carried weight when it gains its `Default` set). `every_character_root_writer_mirrors.rs` is a source scan: every function that writes under a character root must call the campaign write-through. The fourth is `apps/desktop/src-tauri/tests/packaged_resources.rs`, an integration test that lays out only what `tauri.conf.json` bundles and asserts the rules engine can build the class roster from it (one `#[test]`, which must keep all its data-root checks because the data root it installs is process-wide), plus a second `#[test]` that the `pcg_import` sidecar and every print asset (fonts, `resources/print/*.typ`, `resources/print/looks/*.typ`) reach every installer (see [desktop-app.md](./desktop-app.md) §How the rules crate finds its data). The root crate gained `tests/source_audits/no_baked_manifest_dir_in_production.rs` for the same defect class. Recorded floor: `BASELINE_DESKTOP_TESTS=1507` (frontend: `BASELINE_FRONTEND_TEST_FILES=198`) (re-derive: the
  desktop test-count line `scripts/verify.sh`'s `desktop` stage prints).

```
cargo clippy --locked --tests -- -D warnings
```
Lints one crate, failing the build on any warning. `scripts/verify.sh`'s `clippy` stage now runs
this **three times** — root, `apps/desktop/src-tauri`, `crates/codex-ingest` — each against its
own `BASELINE_CLIPPY_WARNINGS_{ROOT,DESKTOP,INGEST}` ceiling, all three currently `0` (SD-36 Epic
C1.4: the `-D warnings` flag itself was added this cycle; see
[conventions.md](./conventions.md)'s doctrine table).

### Desktop frontend (TypeScript)

```
cd apps/desktop && npm run typecheck
```
Runs `tsc --noEmit` (`apps/desktop/package.json` `scripts.typecheck`) and passes cleanly on a
fresh `npm ci`.

```
cd apps/desktop && npm test
```
Runs `node scripts/run-tests.mjs` (`apps/desktop/package.json` `scripts.test`) — **not vitest**.
`apps/desktop/scripts/run-tests.mjs` recursively globs every `src/**/*.test.ts` file, then
`spawnSync`s each one individually through `tsx`. Each test file is a self-executing script (no
`describe`/`it` wrapper); it asserts directly and exits non-zero on the first failed assertion.
There are currently **212** `*.test.ts` files (`find apps/desktop/src -iname "*.test.ts" | awk 'END{print NR}'`);
the last recorded floor, `BASELINE_FRONTEND_TEST_FILES`, is `216` (the `frontend-test` stage printed `216/216 files` in the SD-42 E5.1 full run; the runner globs more than the `*.test.ts` pattern this line counts, so the two numbers are not expected to match). The runner
prints `PASS <file>` / `FAIL <file>` per file and a `<n>/<total> test files passed.` summary line.

### Standalone scripts

| Command | What it verifies |
|---|---|
| `python3 tools/release/test_check_release_manifest.py` | `tools/release/check_release_manifest.py` (legacy manifest schema + tranche coherence). `unittest`, 9 test methods. |
| `python3 tools/release/test_check_release_manifest_against_dev_schema.py` | The dev-schema shim. `unittest`, 2 test methods. |
| `python3 tools/release/test_emit_channel_index.py` | `tools/release/emit_channel_index.py`. `unittest`, 3 test methods; one does a local `import jsonschema` scoped inside the test function so the module collects without `jsonschema` installed during RED. |
| `bash scripts/release/test-promotion-gates.test.sh` | `promote-alpha-to-beta.sh`/`promote-beta-to-stable.sh` against a stubbed `gh`; asserts every gate fails/passes correctly and neither script ever calls `gh pr create`. |
| `bash scripts/release/__tests__/test-write-release-manifest.test.sh` | `write_release_manifest.py` + `validate_manifest.py` round-trip. |
| `python3 -m pytest tools/release -q` | The four release-gate tools plus the existing suites: `test_resolve_release_notes.py` (pointer vs app tranche, placeholder/empty/missing notes), `test_assert_version_stamp.py` (stamped files unpacked at the repo root), `test_write_release_manifest.py` (`linux_deb` block, schema 1.2.0, partial triples rejected), `test_verify_release_consistency.py` (builds real `.deb`s with `dpkg-deb`; serves notes from a local HTTP server to prove an HTML page fails the hash check). Needs `jsonschema` and `pytest` (CI installs both). Run from `release-tooling-tests.yml` on any change to the tooling, `schemas/update/**`, `docs/stc/current-release.json` or the publish workflow. Not part of `scripts/verify.sh`. |
| `python3 scripts/tranche/tests/test_validate_tranche_notes.py` | `scripts/tranche/validate-tranche-notes.py`: the manifest, the seven sections, and the player part (`## What changed for a player`, see [release-pipeline.md](./release-pipeline.md#the-player-part)). `unittest`, 15 test methods (`grep -c 'def test_' scripts/tranche/tests/test_validate_tranche_notes.py`). Runs from `release-tooling-tests.yml`. |
| `bash tools/ci/test_branch_promotion_guard.sh` | `tools/ci/branch-promotion-guard.sh`'s `verify_promotion_source` — the exact function the `allow-only-*` GitHub Actions workflows execute at PR time. **Moved here from the `sd16-e5-f1` test directory by SD-36 Epic C2.4** — update any script or CI reference still pointing at the old path. |
| `python3 scripts/release/check_promotion_evidence.py --self-test` | The promotion-evidence gate's own built-in RED-GREEN harness; also the first step `promotion-gates.yml` runs on every PR. |

All `jsonschema`-based validators need the `jsonschema` pip package; CI pins `jsonschema==4.21.1`.

## Print tests

The printed sheet's tests are `#[cfg(test)]` modules of the desktop binary under
`apps/desktop/src-tauri/src/print/`, run from `apps/desktop/src-tauri` with
`cargo test --locked -j 8 <filter> -- --test-threads=8`:

- **`print_golden`** (`print/print_golden.rs`, fixture `print/golden/print_golden.json`): one character per system
  (Pathfinder's Elowen, Starfinder's SF-Mystic-5, Cyberpunk RED's cpr-netrunner-decked) on A4 and Letter with five
  section sets (none = Primary + Abilities and Feats + Inventory, spellbook, math, all = sections 1-7, and Spellbook
  alone). That is 30 cases, one test each (`python3 -c "import json;print(len(json.load(open('apps/desktop/src-tauri/src/print/golden/print_golden.json'))))"` → `30`).
  Each case asserts on the PDF: 0 Typst diagnostics, every page the paper's size, the fixture's page count, the
  layout's headings in order, every label, value and note inside its block, and a byte-equal second render. It does
  not compare pixels: a word in the wrong place on the page passes as long as it stays in its block.
- **`print_pf_blocks`** (`print/blocks/print_pf_blocks.rs`): Pathfinder block and section tests over the seeds.
- **`print_smoke`** (`print/print_smoke.rs`): the Aldric seed through the real print path, as a real PDF.
- **`print_proof`** (`print/print_proof.rs`): with `PRINT_PROOF_OUT=<dir>` set, the Aldric and Elowen seeds print on both
  papers with each of eight section sets, plus Aldric with seven languages: 34 PDFs. With the variable unset it writes
  nothing and passes. `bash scripts/print/rasterize.sh <pdf-dir> <png-dir>` turns them into 60 dpi PNGs (`pdftoppm`) for
  a person or an agent to read. This is the look-at-your-own-output step a look or layout change takes. It is not a gate.
- **`apps/desktop/src-tauri/tests/packaged_resources.rs`** asserts that `print/typst.rs` compiles in exactly the fonts, templates and looks on disk (four faces + `frame.typ` + `blocks.typ` + the looks).

Starfinder's and Cyberpunk RED's golden text and page counts are a regression net for Pathfinder-only print changes:
a diff there is a defect, not a re-baseline.

## Cyberpunk RED gates

Cyberpunk RED has no PCGen oracle, so its correctness rests on three things, none of them an oracle comparison.

- **The corpus manifest check.** `python3 scripts/cpr_manifest_check.py --all` and the root test `tests/corpus_catalogs/cpr_corpus_manifest.rs` are two independent
  implementations of the same checks (every manifest kind exists and holds exactly its `expected` records, every record has a `source_page` `pNNN` in
  `p001`..`p459`, no corpus file is unnamed, the manifest's kinds and expected sum equal the content-unit inventory's kind table). Each fails closed on
  planted corruptions (`--selftest` for the script; plant tests in the Rust twin). The Rust twin runs in `root-full`; the script is run by hand and by
  the SD-38 cards, not by a `verify.sh` stage. **Not covered:** field values, nested sub-table counts, the correctness of a `source_page`.
- **Hand-derived engine values.** `src/rules_core/cpr/` modules pin book values as test constants and `tests/fixtures/cpr/` holds page-pinned fixtures
  (`hp_table_p080.json`, `role_cyberware_p118.json`, `role_rank_values.json`, `sample_sheet_p121.json`, `streetrat_skills_p087.json`).
- **A no-engine cross-check of the starters.** `docs/stc/stc-38-cyberpunk-red/artifacts/epic_7/E7.1/crosscheck.py` re-derives every number on the three
  starter sheets from the book's formulas and the corpus with no engine code and a planted wrong value is rejected.

The packaged-app gate is `apps/desktop/src-tauri/tests/packaged_resources.rs`, which also lays out `data/cyberpunk-red/corpus` from `bundle.resources` and
loads a starter sheet from it. Pathfinder and Starfinder stay byte-identical: the three Pathfinder seed render hashes and the four Starfinder seed-line files
are compared against the bundle's base commit, and a diff is a defect, not a re-baseline.

## `scripts/verify.sh`: stages, groups, and what each protects

`scripts/verify.sh` is the single verification command for this repo. `scripts/verify.sh --list`
(read-only — it only prints and exits, never runs a stage) is the authority on stage membership;
as of this verification it prints **51** stages in `ALL_STAGES`, **40** of which are also in
`QUICK_STAGES` (`--quick`); `bash scripts/verify.sh --list | awk 'NR>1 && ($2=="yes"||$2=="no"){n++; if($3=="yes")q++} END{print n,q}'` → `51 40`
(the stage filter skips the slow-tier note `--list` prints after the table). Both counts come straight from that command's own output, not from a
count maintained by hand in this doc.

```mermaid
flowchart TD
    A["preflight & self-tests\n(disk, oracle pin, producer,\ndoneness, PI-redaction, provenance)"] --> B
    B["repo hygiene\n(package-name-guard + selftest,\nslow-list-check,\ndoc-links + selftest,\ntest-inventory)"] --> C
    C["standing audits & self-tests\n(reachability-audit + selftest,\ngroundtruth-guard-selftest,\nsupersession-gate-selftest,\nshape-coverage-standing-gate + selftest,\ncycle-scope-gate-selftest)"] --> D
    D["data-shape & wall gates\n(missing-engine-tables, corpus-bundle,\ntauri-resources-tracked, pcgen-residue-gate,\ncrate-wall, token-coverage + selftest,\npi-sweep, declared-pi-audit)"] --> E
    E["tooling self-tests\n(audit-selftest, reclaim-selftest,\ndriver-selftest, corpus-sweep-selftest,\ncorpus-trap-audit-selftest)"] --> F
    F["builds & full test suites\n(root-lib, root-full, ingest-full,\ndesktop, slow, corpus-sweep, sheet-rules-check,\nsf-sheet-rules-check, rules-schema-check,\ncorpus-trap-audit, supersession-gate)"] --> G
    G["frontend\n(frontend-install, frontend-test,\nfrontend-typecheck)"] --> H
    H["clippy\n(three crates, -D warnings)"] --> I["class-dump"]
```
*`scripts/verify.sh`'s 51 stages, grouped by what they protect, in execution order. `--quick`
(40 stages) drops the expensive builds group's `root-full`/`ingest-full`/`desktop`/`slow`/`corpus-sweep`/
`sheet-rules-check`/`sf-sheet-rules-check`/`rules-schema-check`/`corpus-trap-audit`/`supersession-gate` rows and `clippy`, keeping every
Python-or-hash-only gate — see `scripts/verify.sh --list`'s own `full`/`quick` columns for the
authoritative per-stage membership. A `--quick` run on a tree whose `data/` differs from its fork point off
`origin/develop` (or whose fork point is unknown) adds `corpus-sweep`, `sheet-rules-check` and `sf-sheet-rules-check`;
`--plan` prints the stages a run would select and runs none.*

What each group actually protects:

1. **Preflight & self-tests** — cheap, build-free, no network. `preflight-oracle` fails RED with
   the exact `scripts/fetch-pcgen-oracle.sh` command when the pinned PCGen checkout
   (`scripts/pcgen-oracle-pin.env`) is absent or off-pin. The `*-selftest` stages prove their
   paired gate can actually fail (mutation-style: plant a defect, confirm RED, revert, confirm
   GREEN) before trusting its green as meaningful.
2. **Repo hygiene** — `package-name-guard` (`scripts/package_name_guard.py`: counts package names —
   `SD-n`, `sdN_`, `stc-n`, `tranche-n` — in code, tests, scripts and data, against the floor in
   `scripts/package_name_guard_baseline.json`, which may only fall; it reads 0 at STC-44 closure),
   `slow-list-check` (`scripts/slow_tier.py check`, after its unit tests: a test marked `#[ignore = "slow"]`
   with no row in `scripts/slow-tier.tsv`, or a row with no marked test, fails),
   `doc-links` (`scripts/check_doc_links.py`: no broken relative link in `docs/**/*.md`) and
   `test-inventory` (`scripts/test_inventory.py check`; see [below](#the-slow-tier-the-test-inventory-and-archived-tests)),
   each with its selftest where it has one. The guard and the inventory check also run on every PR.
3. **Standing audits & self-tests** — `reachability-audit`, `groundtruth-guard-selftest`,
   `supersession-gate-selftest`, `shape-coverage-standing-gate` and its selftest,
   `cycle-scope-gate-selftest` — cross-cutting standing invariants (e.g. a race/class record is
   reachable from a live consumer; a superseded printing doesn't silently re-appear as current)
   that don't belong to any one book or feature.
4. **Data-shape & wall gates** — `corpus-bundle` and
   `tauri-resources-tracked` (see [The corpus bundle](#the-corpus-bundle-and-its-parity-test));
   `pcgen-residue-gate` and `crate-wall` (the PCGen-wall doctrine, structurally enforced — `cargo
   tree`, `cargo metadata` dependency-direction check, a manifest `awk` scan, and the residue
   gate itself, all in one stage); `token-coverage`, `pi-sweep`, `declared-pi-audit` (OGL Product
   Identity discipline — see `docs/governance/ogl-pi-blacklist.md`).
5. **Tooling self-tests** — prove the maintenance scripts themselves (`scripts/reclaim.sh`,
   the corpus-sweep driver, the corpus-trap audit) still fail on a planted defect before the real
   run below trusts their green.
6. **Builds & full test suites** — the expensive group: `root-lib`/`root-full` (`codex`),
   `ingest-full` (`codex-ingest`), `desktop` (`codex-desktop`), `slow` (the slow tier, both
   workspaces), `corpus-sweep` (the corpus-literal
   byte-equality sweep — see [corpus-ingest.md](./corpus-ingest.md)), `sheet-rules-check` and `sf-sheet-rules-check` (the Pathfinder and Starfinder sheet-rule packages regenerate as a no-op; see
   [The sheet-rule data gates](#the-sheet-rule-data-gates)), `rules-schema-check` (the published JSON schemas under `schemas/rules/`, including
   `rules_tables.schema.json`, match their generators), `corpus-trap-audit`,
   `supersession-gate`. Each build stage also runs a **per-suite non-execution check**: it derives
   the expected `tests/*.rs` (or equivalent) suite set from the filesystem and diffs it against the
   `Running tests/<name>.rs` lines the test runner's own log actually produced, failing by name if
   any suite present on disk never ran — a floor on the aggregate pass count cannot catch one
   suite silently dropping out while another appears in the same run.
7. **Frontend** — `frontend-install` (`npm ci`), `frontend-test` (`npm test`),
   `frontend-typecheck` (`npm run typecheck`).
8. **Clippy** — three crates, `-D warnings`, described above.
9. **`class-dump`** — a structural dump of every compiled class's chassis, used to eyeball a
   widening's shape without reading the full engine.
10. **`class-census`** — `cargo run --locked --bin class_census -- --json` (SD-36 Epic F0), then
   `scripts/check_class_census_baselines.py` (five floors in `scripts/verify-baselines.env`:
   `BASELINE_CENSUS_{IDS,COMPUTED,MIX_COMPUTED,PRESTIGE_ALONE_BLOCKED,PRESTIGE_MIX_COMPUTED}`, which
   can only rise) and `scripts/gen_class_status_table.py --check` (status.md's class table matches the
   run). See "The SD-36 Epic F instruments" below.

**No normalized red.** A gate stage that fails twice with the same attribution (e.g.
"environmental fixture") is treated as an incident, not an environment quirk — `root-full` was RED
on 29 of 33 SD-27-tranche runs, always attributed to the same cause, and that normalized red hid
two parity suites that never executed for the whole tranche (`docs/retro/events/tranche8-incident-retro.jsonl`).

**`--release`.** `bash scripts/verify.sh --release` runs the release check in its own kept tree and build folder
(`.worktrees/release-check`, `$HOME/cargo-target/release-check`), so a second check on an unchanged tree starts
warm; `verify.sh` refuses a build folder last used by another source tree (`AGENTS.md` §Concurrency and Measurement).

**The test door.** Every other `verify.sh` run (not `--release`, `--list` or `--help`) re-runs itself through
`scripts/run_tests.sh --tree <repo> -- bash scripts/verify.sh --local …`; `--local` runs it on this box directly.
`scripts/run_tests.sh -- <command>` is the door for any test command: it sends the tree's HEAD (plus any uncommitted
change, as a snapshot commit) to the first free test guest that answers ssh, runs the command there and streams the
output back; when every guest is held or does not answer, it runs the command here once the box has fewer than
`RUN_TESTS_MAX_CARGO` (default 3) cargo processes. Either way it returns the command's exit code and writes one result file (host, guest, SHA,
command, exit code, seconds, reason) under `$RUN_TESTS_STATE/results`. `--clean` resets the guest first. The guests
are named in `RUN_TESTS_GUESTS` (or the config file `~/.config/codex/test-guests.env`); nothing about them is in
the script.

## The slow tier, the test inventory and archived tests

- **Test profile.** `.cargo/config.toml`'s `[profile.test]` (`opt-level = 1`, `debug = 0`) is the PR check's
  profile, for both workspaces; `scripts/tests/test_local_test_profile.py` fails if the two drift. At the default
  profile the root run took 11,813 s on this VM against 3,458 s with it (STC-44 E0.1,
  `docs/stc/stc-44-test-and-package-hygiene/artifacts/epic_0/timing-baseline.md`).
- **Build speed.** `source scripts/compile-cache.sh` (sourced by `verify.sh`) routes rustc through sccache when it
  is installed, a compile cache shared by every worktree and build folder on the box; it does not cache workspace
  crates across worktrees or speed up linking or test runs. Linux builds link with mold
  (`.cargo/config.toml` `[target.x86_64-unknown-linux-gnu]`; `scripts/tests/test_fast_linker.py` checks it).
- **PR check.** `.github/workflows/pr-tests.yml` classifies the changed files, then runs `Test root workspace`
  (with its slow tier, `scripts/slow_tier.py run root`, and the check that the Starfinder rule tree is fresh,
  `sheet_rule_convert --system starfinder-1e --check`), `Test desktop (shell and frontend)`, the desktop slow tier
  as the two-part matrix job `desktop-slow` (`scripts/slow_tier.py run desktop --part K/2`, K = 1, 2),
  `Test scripts (Python)` (job `script-tests`: `python3 -m unittest scripts/tests/test_*.py` and the tests of
  `scripts/oracle_harness/pcg_import_parity`) and `Pack A end to end`, all in parallel; a PR whose every file is under `docs/` or ends in `.md` skips them all.
  `scripts/test_inventory.py check` and
  `scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` run on every PR, docs-only
  included (in the classify job). The `Test (PR into develop)` report job passes when `root`, `desktop`,
  `desktop-slow`, `script-tests` and `pack-a` all passed (code PR) or were all skipped (docs-only PR).
- **Write scope.** The classify job also runs `scripts/owner_map.py check --pr-body --base HEAD^1` on every PR: each
  changed file must lie inside the parts that one line of the PR body names, `Write-scope: <part> [<part>...]
  [docs/stc/<package folder>]`. `Write-scope: lead <reason>` passes unchecked, for a join or a package pull request.
  No line fails and prints what to add. The job reads the body when it runs, so after an edit of the body re-run the
  failed jobs; the edit alone starts no run. A failed check skips the test jobs. The parts are in
  `scripts/owner-map.toml`, read from the base commit, so a PR cannot widen its own part. Always allowed: the named
  package folder, and a retro event file that is new since the base (locally also the one of `$RETRO_ACTOR`). The
  check reads names: it does not see that a change inside one part breaks another.
- **Slow tier.** A test that takes too long for the default run is marked `#[ignore = "slow"]` and listed in
  `scripts/slow-tier.tsv` (workspace, suite, test, measured seconds). A plain `cargo test` skips it; `verify.sh`
  stage `slow` and the PR check run it; `python3 scripts/slow_tier.py run` runs it alone. 99 root and 277 desktop
  tests: `awk -F'\t' 'NR>1{c[$1]++} END{print c["root"], c["desktop"]}' scripts/slow-tier.tsv` → `99 277`.
- **Test inventory.** Every test file (Rust with `#[test]`, `*.test.{ts,tsx,mjs,js}`, `test_*.py`, `test_*.sh`, …)
  is a row of `docs/testing/test-inventory.tsv` (`path`, `kind`, `purpose`, `verdict`, `evidence`, `tier`,
  `run_cost`, `renamed_from`), rendered to `docs/testing/test-inventory.md`. Adding, moving, renaming or archiving
  a test file changes its row in the same commit. `python3 scripts/test_inventory.py check` fails on an unlisted
  file, a row whose file is gone, or a stale render (`ok: 1368 units = 1368 inventory rows` at STC-45 E7.3).
- **Archived tests.** A test whose subject is gone or whose job another test does is moved to
  `archived-tests/` (scripts under `archived-tests/scripts/`), never deleted, with a row in
  `archived-tests/INVENTORY.tsv` (`awk -F'\t' 'NR>1' archived-tests/INVENTORY.tsv | awk 'END{print NR}'` → `22`).
  Nothing builds or runs them.
- **Timing.** `python3 scripts/test_timing.py run <suite>` writes build and run seconds as JSON and refuses to
  start while `pgrep -x cargo` prints anything; it does not notice a build that starts during the run.
- **Grouped test programs.** Root integration tests live in role-named folders, one binary each
  (`tests/<group>/main.rs` declaring one `mod` per file), so one build links one binary per group, not one per file.

## The gates a cycle runs without a build

The expensive gate is the full `scripts/verify.sh` run. These checks are per-cycle, because each is
Python-or-hash only and runs in seconds:

```
python3 scripts/pcgen_residue_gate.py --check   # live PCGen surface; monotonic, only goes down
python3 scripts/token_coverage.py --check        # the remainder, named by token type, counts summing
python3 scripts/package_name_guard.py            # package names in code; the floor may only fall
python3 scripts/test_inventory.py check          # every test file has its inventory row
python3 scripts/check_doc_links.py               # no broken relative link under docs/
```

The denominator and figure-provenance checks are archived (`archived-tests/scripts/denominator_gate.py`);
after adding a figure row, execute its command yourself and confirm it prints the value you wrote.

## The sheet-rule data gates

```
cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --check          # regeneration is a no-op
cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --check   # same, Starfinder 1e
cargo run --locked -p codex-ingest --bin sf_corpus -- --check                     # data/starfinder-1e/corpus is fresh
cargo run --locked -p codex --bin rules_tables_package -- --check                 # data/rules_tables is canonical and owned
grep -rlE 'BONUS:|DEFINE:|PRE[A-Z]+:|%CHOICE|CL=' data/sheet_rules/ | wc -l   # must print 0
```

The `-p codex-ingest` is required: the root `Cargo.toml` deliberately has no
`default-members` (see [getting-started.md](./getting-started.md)), so a bare
`--bin sheet_rule_convert` run from the repo root cannot resolve — the binary
lives in the `codex-ingest` crate, not the root `codex` package.

The second is the shape rule: our sheet-rule data files carry none of the source PCGen token
syntax — see `src/rules_core/sheet_rule.rs`'s module doc and
[conventions.md](./conventions.md)'s "print the rule, not simulate" doctrine row. See
[corpus-ingest.md](./corpus-ingest.md) for the converter that produces this data.

## The SD-36 Epic F instruments

Epic F (class completion) added five instruments. Each answers a question a green suite cannot.

**The class census** (`src/rules_core/class_census.rs`, `src/bin/class_census.rs`). One command,
`cargo run --locked -j 8 --bin class_census -- --json <path>`, merges every engine class registry into
one id set and sweeps it through `build_pilot_headless_receipt`: each non-prestige class at every level
of its own `max_level` on the GE-06 Human fixture with the class swapped in and the canonical seeds of
`class_seeds::canonical_seeds_for`; each prestige class alone (a negative control, expected Blocked) and
in the carrier mix its own converted entry gate selects; and the multiclass mix panel. It prints
`ids=... computed=... blocked=...` and writes per-class JSON (blocking diagnostics per level,
`roster_reason`, `entry_gate`). 2026-09-26: `ids=137 computed=63 blocked=0`, `prestige_alone_blocked=74
prestige_mix_computed=68`, `mix_panel_computed=185` of 185, `roster_offered=59`
(`docs/stc/stc-36-consolidation/artifacts/epic-f/stage-f4-f5/census-f5.json`; a debug build runs about
half an hour single-threaded). `--sheet-dump <dir> --only <class>` renders the sheet lines of one build for
a before/after diff. status.md's class table is generated from it
(`python3 scripts/gen_class_status_table.py [--check] [--json <census.json>]`), and the desktop's class
roster is served from it (`class_census::class_creation_roster`), pinned by
`no_computed_class_is_unoffered_without_a_named_reason`.

**The structural diff** (`docs/stc/stc-36-consolidation/artifacts/epic-f/scripts/structural_diff.py
<scratch_dir> [--baseline data/sheet_rules]`). Every converter change inside Epic F was accepted only
under this protocol: regenerate into a scratch directory, diff it against the read-only committed
package field by field, and require every delta to belong to a pinned delta class
(`structural_diff_<step>_deltas.json`: exact rule id + field pairs, each class re-running its own shape
check on the two records compared); `unexpected field deltas: 0` and `records 49450 -> 49450`. Planted
mutations (`<step>_planted_mutations.py`) must make the diff FAIL, so a pin set that admits anything is
caught. `structural_diff_test.py` is its own unit test. The rest of the gate set: `sheet_rule_convert
--check` exit 0, `pcgen_residue_gate.py --check --closure` PASS, `check_frozen_status.py --check`.

**Sabotage parity.** A test refactor or a flipped assertion is proved by breaking the engine on purpose:
record the set of tests a named sabotage turns red before the change, require the identical set after,
and restore to 0 red. Epic C2's table-driven rewrite used three sabotages; F3d disabled the multiclass
fold's carry-over of each class's claim-blocking lines (14 of 187 negative controls red — the Monk mixes —
0 restored; `artifacts/epic-f/stage-f2-f3/f3d-sabotage-log.md`). A sabotage that reddens nothing is
reported with the mechanism that holds the tests, never as proof.

**Status-parity negative controls** (`tests/common/mod.rs::assert_multiclass_status_parity`). The 187
"multiclass X stays claim-blocked" tests (`class_level_progression_11_to_20`, `class_level_progression_2_to_10`, 43 top-level binaries)
assert that a mix's receipt status equals the class-alone status and that its claim-blocking set, with
the fold's `multiclass.<class>.` re-scope stripped, equals the class-alone set; vacuity guard: the mix
loads at least two classes. Their fixtures are Blocked alone, so asserting `Computed` would fabricate a
success; the Computed proof for mixes is the census mix panel (`decisions.md` §14.2).

**The ui-smoke harness** (`apps/desktop/scripts/ui-smoke/`: `spec.json` 223 rows across 18 screens, 3
manual, 21 of them Starfinder and 29 Cyberpunk RED (`python3 -c "import json;d=json.load(open('apps/desktop/scripts/ui-smoke/spec.json'));r=d['rows'];print(len(r),sum(1 for x in r if 'starfinder' in x['id']),sum(1 for x in r if 'cyberpunk' in x['id']))"` → `223 21 29`); `run.mjs`; the DEV-only `ui_probe` DOM snapshot, see [desktop-app.md](./desktop-app.md)). Run with
`npm run ui-smoke` against one launched app; `results.json` is written as a `not-run` skeleton first, so a
killed run keeps its denominator. `docs/testing/ui-smoke-inventory.md` is generated by
`render-inventory.mjs` (`npm run ui-smoke:doc`). Receipts live under
`docs/stc/stc-36-consolidation/artifacts/ui-smoke/` (`final/`: 66 of 69 green, 3 manual, 2026-09-18;
`f4/`: the 7 class-roster and prestige level-up rows 7 of 7 green, regression 4 of 4, 2026-09-26;
`f6/`: SD-36 Epic F6, F6a/F6c/seed rows plus a full-spec merge-readiness run, 2026-09-27; `f7/`: SD-36
Epic F7, F7c rows plus a full-spec merge-readiness run 82 of 86 green, 0 red, 1 blocked (one
command-channel stall, green on a targeted rerun), 3 manual, 2026-09-28
(`stage-f7/merge-readiness-receipt.md`)).

**F6d: ui-smoke runs against an isolated app-data root, never the operator's real character store.**
Tauri's `app_data_dir` resolves through the `XDG_DATA_HOME`/`XDG_CONFIG_HOME`/`XDG_CACHE_HOME`
environment variables (`dirs` crate; falls back to `~/.local/share/<identifier>` when unset). `run.mjs`
(`apps/desktop/scripts/ui-smoke/lib/appDataIsolation.mjs` + `lib/driver.mjs`) creates a fresh `mkdtemp`
root per run and exports that XDG trio to the launched app; its `assertIsolated` guard refuses to start
(exit 2, no row runs) if the resolved app-data directory equals or sits inside the real
`~/.local/share/io.electricm0nk.codex` store, re-checks the live app process's `/proc/<pid>/environ`
after every launch (and any auto-relaunch), and removes the isolated root at exit unless `--keep-data`
(that removal itself refuses a root containing the real store). Each row lists the isolated
`characters/` directory before and after and deletes any character it created through the app's own
`delete_character` command, so a killed run leaves nothing behind; `results.json` records each row's
`app_data_root` and its `cleanup {created, deleted, leftover, errors}`. Proof run (F6d): the real store's
15,380-entry `find` listing, hashed by path+size+mtime, is byte-identical before and after a live 4-row
run (`stage-f6/f6d-receipt.md`).

## The corpus bundle and its parity test

SD-36 shipped a sanitized, PCGen-residue-free mirror of `data/corpus/` for the desktop app to
bundle (`decisions.md` §8) — `scripts/gen-corpus-bundle.mjs` writes it to
`apps/desktop/src-tauri/resources/corpus_bundle/`. Three checks, each proving a different thing:

- **`bash scripts/verify.sh --only corpus-bundle`** regenerates the bundle, asserts a positive
  `files_copied=` count, and cross-checks the generator's own `RESIDUE_PATTERNS` array against
  `scripts/pcgen_residue_gate.py`'s `DATA_PATTERNS` term-for-term (a Python script and a Node
  script can't share an import, so this stage re-derives one from the other on every run rather
  than letting them silently diverge) before running the full residue gate against the generated
  output.
- **`bash scripts/verify.sh --only tauri-resources-tracked`** asserts every `tauri.conf.json`
  `bundle.resources` key resolves to at least one git-tracked file on a clean checkout — the exact
  check that would have caught an earlier commit's untracked-bundle-resource defect.
- **`cargo test -p codex-desktop corpus_bundle_parity`** (source:
  `apps/desktop/src-tauri/src/corpus_bundle_parity_test.rs`) is the **correctness** proof, not
  just presence: it regenerates the bundle and runs the SAME production loaders
  (`corpus_loader.rs`, `race_resolver.rs`, `trait_pool.rs`) against the raw corpus and the bundle
  in turn, per book, asserting equal equipment/spell record counts, equal race rosters, and zero
  loader diagnostics on both sides. Mutation-tested: narrowing the generator's kind list to drop
  `race`/`race_trait` made this test fail and name the exact missing books; reverting made it pass
  again.

**Scope of the parity claim, stated precisely**: "equal to the raw corpus" holds for the six
`data/corpus/<book>/<kind>/` directories the three live loaders above actually read — it does not
extend to `apps/desktop/src-tauri/src/reference_library_catalog.rs`, a registered but
frontend-unused Tauri command that reads twelve kind directories, only one of which is mirrored;
that command now refuses (a named error) any unmirrored kind rather than returning an empty
catalog when its resolved root isn't a full source checkout.

## The derived-evaluator fixture seam (`tests/fixtures/rules_core/derived-evaluator-fixtures.json`)

A **separate** artifact from the `key=value` character-input fixtures below, and a different kind
of test entirely. It is the instrument that lets a `wiring_class: derived` unit reach `done` in
`docs/work-inventory.json` (now a frozen snapshot — see [status.md](./status.md); the generator
that used to write these stamps, `v06_work_inventory::apply_done_rung_stamps()`, is retired,
SD-36 D3, and the frozen file already carries every stamp it ever wrote).

**Why it exists.** The bar for a `derived` unit is: *the engine's evaluator, run over this repo's
own `data/corpus/` ingest, reproduces a value derived INDEPENDENTLY from the pinned PCGen oracle's
`.lst` bytes.* This is a correctness gate, not a presence gate (see
[Testing philosophy](#testing-philosophy) above) — a `derived` unit rendering *some* number is not
the claim; rendering the *right* number, checked against bytes the evaluator itself never reads,
is.

**Independence is the whole property, and it has two layers.**

1. *Different artifact.* Every `scripts/derive_*_fixtures.py` generator reads only pinned oracle
   bytes; it imports no engine module and opens no file under `data/corpus/`. The engine evaluates
   `data/corpus/`. `docs/work-inventory.json` is read for unit IDENTITY only.
2. *Different bytes, where a family can manage it.* The strongest families pin an expected value
   that comes from a **different row in a different file** than the one the evaluator parses —
   `monster_sla` reads the granted spell's own `CLASSES:` record, `monster_ability` reads the
   owner's `MONSTERCLASS:<type>:<HD>` row — so a fixture entry cannot be a restatement of what the
   evaluator computes. A family that can only pin a value read off the same row it parses is
   weaker, and says so in its own module doc.

**Eleven families** (`run_bar_check` in `src/rules_core/derived_evaluator_fixture_check.rs` runs
all eleven and unions their results): `entries` (equipment `BONUS:STAT`, 94 rows),
`monster_entries` (monster `BONUS:VAR|SLA_CL|` caster level, 77), `monster_sla_entries` (spell-like
save DC → granted spell's LEVEL, 314), `monster_ability_entries` (Universal Monster Rule save-DC
base, summed literal, 92), `monster_ability_formula_entries` (same, full formula
`10+(HD/2)+<STAT>`, 8), `companion_entries` (natural-attack Strength damage, 117),
`companion_skill_entries` (`BONUS:SKILL|Climb,Swim|DEX-STR` ability-diff, 134),
`companion_save_dc_entries` (DESC-embedded save-DC formula, 25), `spell_entries` (caster-level
DURATION, 898), `spell_range_entries` (`RANGE:` keyword → ft/level, 760), `class_feature_entries`
(per-level `BONUS:VAR` scaling, 12).

**Rows and units are not the same count, and the tool says so.** `monster_sla` emits one row per
GRANTED SPELL and clears a unit only when every one of its rows clears; `spell_entries` and
`spell_range_entries` overlap on 414 unit IDs. So `fixtures_total` (a sum of per-family row counts)
is strictly ≥ the number of covered units, and the binary reports `N unit(s) cleared over M
fixture row(s); F failed; N not ingested` rather than conflating them. **A unit that fails ANY
seam is removed from `cleared`** — `cleared` is a union and `failures` is keyed by `unit_id`,
so without that subtraction a unit covered by two seams could be stamped on the strength of the
seam it passed while the seam it failed only appeared in a report nothing reads.

### The generator idempotency contract

**Every `scripts/derive_*_fixtures.py` MUST select its target population on BOTH `grounded` and
`fixture-verified`, and this is load-bearing, not stylistic.** A generator that selects `grounded`
alone emits its rows on the first run and the EMPTY SET on every run after it — silently
withdrawing its own credit at the next regen, with no gate catching it (three of wave 15's four
new generators shipped this defect before their authors caught it). A stamp is never treated as
EVIDENCE: every row is still re-derived from the oracle on every run.

**The check that proves it:** run every generator twice on a stamped tree and `diff -q` the
fixture; all eight families currently re-derive byte-identically. There is no automated test for
this yet (`OPEN-ISSUES.md` row 286).

### Per-family provenance guarantees

Each family ships a `tests/derived_evaluator_fixture_check_<family>.rs` asserting four things
about its own rows: the pinned `upstream_lst` still hashes to the pinned `upstream_lst_sha256`;
the pinned `corpus_field` appears verbatim on the pinned `upstream_line`; the expected values
re-derive from that field by a reference implementation written IN THE TEST (a third
implementation, so no two of generator/evaluator/test can share a bug); and the array is
non-empty with one row per unit, so the file cannot become vacuous. These six files
(`tests/corpus_catalogs/derived_evaluator_fixture_check_class_feature.rs`,
`..._class_feature_consumer_quantity.rs`, `..._companion.rs`, `..._companion_save_dc.rs`,
`..._monster.rs`, `..._monster_sla.rs`, `..._spell_range.rs`) each pull in the shared path helpers
via `#[path = "support/paths.rs"] mod paths;` (see [Path helpers](#path-helpers-for-tests) below).

## Test conventions

- **Integration tests live flat under `tests/*.rs`** (root `codex` crate) **or
  `crates/codex-ingest/tests/*.rs`** (the PCGen-conversion crate), one behavior per file, named by
  originating slice — e.g. `tests/character_records/pilot_ability_modifiers_and_base_chassis.rs`,
  `crates/codex-ingest/tests/equipment_effects_golden_fixture.rs`,
  `crates/codex-ingest/tests/golden_case_fixture_schema.rs`. This provenance-naming pattern makes
  it possible to `cargo test --test <name>` (add `-p codex-ingest` for the ingest crate) a single
  slice's behavior in isolation, and to `grep` the test suite by originating SD/GE without any
  test-registry file.
- **Sibling preservation**: `tests/*.rs`'s one-file-per-slice naming is what makes "every prior
  slice still passes" mechanically checkable — running `cargo test --locked` after a change
  touches every prior slice's file, not just the one you're editing, so a regression in an older
  row surfaces immediately rather than only at the next full-suite run.
- **A large templated family is ONE binary with a per-row module, not one top-level file per
  row** (SD-35 `AT-35-E1-003`; see below and [conventions.md](./conventions.md)'s naming section).
  `cargo test --locked --no-run` is dominated by the library compile plus one link per binary, so
  folding 89 separate `tests/sd18_*_widening.rs` files into one `tests/class_level_progression_11_to_20/main.rs` with
  89 `mod`-declared row files bought a cold-build drop from **188.97 s to 145.89 s** — a 22.8% cut out of 188.97 s —
  measured paired, back-to-back
  (`docs/stc/stc-35-corpus-sheet-completion/artifacts/epic-1-tax-cut/build-time.json`).
  **Write a new integration test into an existing family binary, not a new top-level file**,
  unless the family is genuinely new — one more `tests/<name>.rs` is one more link on every build
  anyone ever runs.

## The `tests/class_level_progression_11_to_20/` and `tests/class_level_progression_2_to_10/` families (Epic C2, done)

These are the two "roster + per-row module" families the tax cut above created, and the ones
SD-36 Epic C2.1/C2.2 further consolidated by moving their two near-universal shapes to table rows
(see [Table-driven test families](#table-driven-test-families) below for the general pattern):

- **`tests/class_level_progression_11_to_20/main.rs`** declares a `roster!` macro expanding to one `mod <class>_level<N>;`
  per row (e.g. `barbarian_level12`, `bard_level11_inspire`) — each still its own file. Run one row:
  `cargo test --test class_level_progression_11_to_20 <class>_level<N>::`. Run one class: `cargo test --test
  class_level_progression_11_to_20 <class>_level`.
- **`tests/class_level_progression_2_to_10/main.rs`** is the same shape for the SD-13 per-class per-level
  progression proofs (`barbarian_level2` .. `barbarian_level10`, etc.).
- **As of this verification, both families still have one file per (class, level) row** — the
  per-row `mod` structure itself was never the target of C2.1/C2.2; what moved was the BODY of the
  two near-universal negative-control shapes inside those files, onto `rows.rs` + a macro
  (`tests/class_level_progression_11_to_20/rows.rs`: 182 rows; `tests/class_level_progression_2_to_10/rows.rs`: 143 rows), while every
  bespoke test kept its own hand-written body in its own file. `cargo test --locked -- --list` is
  byte-identical before and after in both families (saved artifact:
  `docs/stc/stc-36-consolidation/receipts.md`'s Epic C2.1/C2.2 evidence section) — the row COUNT
  the macro expands to matches the entry TEXT exactly, which is the actual proof obligation, not
  merely a matching total. The design doc's ~75,000→~26,000, all-tests-converted estimate did not
  fully land: only the two shapes with a clean, mechanically-verified 1:1 extraction were converted
  this pass (receipts.md's "What stayed bespoke" table has the per-shape reasons for the rest).
- Both families' shared `mod common;` (`tests/common/mod.rs`) provides `load()`/`explanation()`
  helpers hand-extracted from 300+ duplicate copies (SD-34 fable-review finding R10-F2); brought
  in via `#[path = "../common/mod.rs"] mod common;` from `main.rs`. `tests/class_level_progression_11_to_20/support.rs`
  additionally collapses the `load()` + `compute_pilot_base_chassis()` two-line preamble that opened
  816 of that family's 891 tests into one `support::compute(fixture)` call (assert lines untouched).

## Table-driven test families

The pattern `class_level_progression_11_to_20`/`class_level_progression_2_to_10` (Epic C2.1/C2.2) established for converting a
large, near-duplicated hand-written test family into table data, without ever rewriting an
assertion:

- **The shape.** A `rows.rs` (or, for a family whose macro can't hold a runtime `const` — see
  below — the per-row struct-literal syntax at each invocation site) defines a `struct Row { ... }`
  per convertible test shape, plus a `macro_rules!` that takes one or more row blocks and expands
  each into a full `#[test] fn <name>() { ... }` with the row's fields substituted into the exact
  assertion the hand-written body used. The macro invocation sits in the SAME file, under the SAME
  module, with the SAME fn name the hand-written test had, so `cargo test -- --list` output never
  changes shape — only where the test BODY's text lives changes. See
  `tests/class_level_progression_2_to_10/rows.rs`'s `recognition_negative_controls!` / `multiclass_negative_controls!`
  and their invocation in `tests/class_level_progression_2_to_10/barbarian_level2.rs`, or
  `tests/class_level_progression_11_to_20/rows.rs`'s `fighter_neg_control_test!` macro, for worked examples.
  (Design note: a `macro_rules!` cannot iterate a *runtime* `const ROWS: &[Row]` to emit top-level
  items — Rust macros are compile-time/syntactic — so "the rows table" is expressed as the macro's
  own invocation syntax at each call site, one struct-literal-shaped row per test, immediately
  followed by the macro call that turns it into a `#[test]`.)
- **The support.rs helper pattern.** Separately from row/macro conversion, a family-local
  `support.rs` (`tests/class_level_progression_11_to_20/support.rs`) collapses a setup preamble every test shares
  (here, `load(fixture)` + `compute_pilot_base_chassis(&_)`) into one helper fn, leaving every
  test's own assert lines completely untouched — this is a mechanical, scripted substitution
  (`collapse_setup.py`), never a hand-edit, and only ever touches the fixed preamble lines, verified
  first that no site referenced the intermediate variable again (which would have broken the
  collapse).
- **THE SAFETY RULE: assertions are moved, never rewritten.** Every `assert!`/`assert_eq!`/
  `.expect(` in a converted test's old body must survive in the new row/macro form with the exact
  same expected values and the exact same subject expression — as DATA in the row, not re-derived,
  re-typed, or "cleaned up" code. A body that doesn't match the shape's template exactly (a helper-fn
  call, an in-expression comment, a different assert count, a flipped assertion polarity) is left
  bespoke, not forced into the template and not guessed at — see either family's "what stayed
  bespoke" accounting (`docs/stc/stc-36-consolidation/receipts.md`) for what this excluded and
  why. No test is ever deleted, merged, renamed, `#[ignore]`d, or made vacuous by this kind of pass;
  the emitted test list stays byte-identical.
- **Vacuity guards.** Every fixture-mutating macro asserts the substitution happened and the loaded
  character is what the row says — not only that the post-substitution computation's assertions
  still pass. A negative control that mutates a fixture via `.replace(old_sub, new_sub)` can pass
  for the wrong reason if the substitution silently no-ops or produces garbage (SD-36 Epic C2's own
  `MULTICLASS_NEG_ROWS` sabotage-4 finding: a literal backslash-n instead of a real newline meant
  `new_sub` never actually added the second `class_level=` line, so 64 rows passed vacuously). The
  guard: before the replace, assert the fixture contains `old_sub` the expected number of times;
  after, assert the fixture actually changed, and assert the LOADED character (not just the
  computation's explanations) carries the class id/level the row's `new_sub` claims — see
  `boundary_neg_control_test!`/`multiclass_neg_control_test!` in
  `tests/class_level_progression_11_to_20/rows.rs` and `multiclass_negative_controls!` in
  `tests/class_level_progression_2_to_10/rows.rs`.
- **How to add a row.** Extract the row's fields (fixture, prefixes/exact-ids, message text,
  `.replace()` strings, whatever the macro's row syntax takes) mechanically from the existing
  test's own source — never hand-type or re-derive a value — and confirm the extracted fields
  reconstruct the original predicate/assertion exactly before accepting the row (this repo's own
  conversion scripts, e.g. `c2sd13_extract.py`, do this as a regex match-or-reject: anything that
  doesn't reconstruct exactly is excluded and flagged, never silently approximated). Then invoke
  the macro at the exact call site the old test body occupied, with the same fn name. Re-run
  `--list` before/after and diff byte-identical; re-run the full family green.
- **Sabotage-parity: how to prove a test refactor is safe.** A `--list` diff and a green run prove
  the test still exists and still passes — neither proves the assertion still catches the thing it
  was written to catch. The way this repo proves that: apply a single-line, real defect into the
  `src/` code path the test exercises (never into `tests/`), run the suite, save the exact set of
  failing test NAMES, revert the defect (`git apply -R`), confirm `git status -- src` is clean, then
  repeat for a couple more independent single-line defects — each one should trip well over a
  double-digit number of tests, in more than one test family if the shape is shared. After the
  test-file rewrite, re-apply each same defect and diff the new failing-NAME set against the
  pre-rewrite one: an empty diff (same test NAMES, not just the same count) is the proof the
  safety rule actually held. Worked example, three sabotages against both families, run three times
  each to rule out flake, all producing an empty diff:
  ```
  # apply a single-line defect in src/, e.g.:
  #   src/rules_core/pilot_compute/class_barbarian.rs:2381
  #   let fortitude_save = level_value / 2 + 2;  ->  + 3;
  cargo test --locked -j 2 --no-fail-fast --test class_level_progression_2_to_10 --test class_level_progression_11_to_20 \
    2>&1 | grep '^test .* FAILED$' | sed 's/ \.\.\. FAILED$//' | sort > failed-before.txt
  git apply -R defect.patch   # revert, confirm `git status -- src` is clean
  # ... after the test-file rewrite lands ...
  # re-apply the SAME defect, re-run the same command into failed-after.txt
  diff failed-before.txt failed-after.txt   # must be empty
  ```
  Full results for this repo's own C2.1/C2.2 pass:
  `docs/stc/stc-36-consolidation/receipts.md`'s Epic C2.1/C2.2 evidence section and this
  cycle's `baseline.md`. Note (sabotage 4, the vacuity-guard follow-up): the first three sabotages
  above all sit in per-class chassis magnitude formulas and never touch the multiclass gate, so
  none of them could ever trip a `multiclass_*_is_not_promoted_by_this_slice` test — a defect
  shaped like the multiclass gate itself (widening `supported_<class>_level` to wrongly recognize
  a class inside a multiclass mix) needs its own sabotage, run against both the current and
  pre-rewrite trees the same way, to prove that shape's sensitivity specifically.

## Path helpers for tests

Two parallel canonical-path modules exist, one per crate, because `tests/*.rs` binaries compile as
their own crate and cannot reach `codex`'s `pub(crate)` items:

- **`src/support/paths.rs`** — for code inside the `codex` crate itself (`src/**`). `repo_root`,
  `corpus_root`, `corpus_root_if_set`, `pcgen_corpus_root`, `find_json_files`. Replaced six
  independently-drifted copies across `src/rules_core/` (SD-36 Epic C1.3;
  `git grep -c 'fn repo_root' -- src` must show exactly 1 hit — see
  [conventions.md](./conventions.md)).
- **`tests/support/paths.rs`** — for `tests/*.rs` integration-test binaries. `repo_root`,
  `corpus_root`, `corpus_root_if_set`, `pcgen_data_root`, `fixture_root`. Brought into each
  consuming file with `#[path = "support/paths.rs"] mod paths;` (a real re-export is impossible
  across separate test-binary crates, so this is a parallel definition, not a shared one — but it
  is the ONE parallel definition, replacing 32 independently-drifted local copies across 26 files,
  SD-36 Epic C2.3). It carries `#![allow(dead_code)]` deliberately: the module is compiled
  separately into each consuming binary, and no single binary calls all five functions, so under
  the `-D warnings` clippy lock an unused function in one binary's copy would otherwise fail the
  build (SD-36 Epic C2.3). `git ls-files tests/support/paths.rs` must show the file — if it does
  not on a checkout you're working from, that checkout predates Epic C2.3's commit; stage it by
  name (`git add tests/support/paths.rs`) rather than treating its absence as a doc error.

**When you need a repo-root-relative or corpus-relative path in a new test file, add
`#[path = "support/paths.rs"] mod paths;` and `use paths::{...}` — do not write a new local
`repo_root()`.**

## The fixture grammar (`tests/fixtures/rules_core/`)

There are **262** files under `tests/fixtures/rules_core/`
(`ls tests/fixtures/rules_core/ | wc -l`), each a flat `key=value` deterministic-input file. The
loader is `load_character_input_fixture` in `src/rules_core/character_input.rs`:

```rust
pub fn load_character_input_fixture(input: &str) -> CharacterInputLoadResult {
    let mut parsed = ParsedFixture::default();

    for raw_line in input.lines() {
        let line = raw_line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            parsed.diagnostics.push(diagnostic(
                "fixture_line",
                format!("invalid character input line missing '=': {raw_line}"),
            ));
            continue;
        };

        apply_fixture_field(key.trim(), value.trim(), &mut parsed);
    }
    ...
```

Grammar rules, read directly off the parser:

- **One `key=value` pair per line.** No nesting, no indentation-sensitivity, no sections.
- **Blank lines and `#`-prefixed lines are comments**, skipped entirely.
- **Lists are expressed by repeating the key**, not by a list syntax. Keys that model multi-valued
  state (`feat`, `skill`, `equipment`, `choice`, `spell`, `provenance`) each push onto a `Vec`
  rather than overwrite. (`ability` also repeats — six lines per fixture — but assigns each line
  to a named field of a fixed-shape `AbilityScores` struct rather than pushing onto a `Vec`.)
- **Unknown keys are a diagnostic, not a silent ignore** — see
  [conventions.md](./conventions.md)'s "Diagnostics and errors" section.
- **Naming convention**: `pf1_<race>_<class>_level<N>_<slice>_deterministic_input.txt`, e.g.
  `tests/fixtures/rules_core/pf1_dwarf_fighter_level1_deterministic_input.txt`.

### How to add a new deterministic-input fixture (worked example)

1. Copy the closest existing fixture for your race/class combination as a starting point rather
   than writing one from scratch — e.g. start from
   `tests/fixtures/rules_core/pf1_dwarf_fighter_level1_deterministic_input.txt` for a new
   Fighter-chassis fixture.
2. Set `case_id`, `source_package_id`, `race_id`, `class_level`, the six `ability=` lines, and a
   `provenance=` line pointing at the requirement doc that justifies the numbers.
3. Add a `#`-comment block stating explicitly which compute paths stay claim-blocked for this
   fixture — fixtures are as much a statement of what they do NOT cover as what they do.
4. Write the failing test in the relevant `tests/*.rs` file first (RED), confirm it fails for the
   right reason (missing fixture / unimplemented compute path), then implement.
5. Run just that file: `cargo test --locked --test <file-stem-without-.rs>`.

Fixtures never carry a derived/computed value — chosen input only.

## Corpus-gated tests

Some integration tests validate parsing against the real PCGen data corpus (a separate checkout,
not vendored into this repo) rather than the hand-written fixtures above. Most of these now live
in `crates/codex-ingest/tests/` (moved there by SD-36 Epic A); a handful of `src/rules_core`-facing
proofs remain in root `tests/*.rs`. They read `PCGEN_CORPUS_ROOT` and are gated by **two different
mechanisms that coexist**:

**Pattern A — `#[ignore]`-attributed, hard-fails if run without the env var set.** The majority
pattern:

```rust
#[test]
#[ignore = "requires a local PCGen corpus checkout; set PCGEN_CORPUS_ROOT=/path/to/pcgen/data"]
fn resolves_real_core_rulebook_pcc_from_local_pcgen_corpus() {
    let corpus_root = PathBuf::from(
        std::env::var("PCGEN_CORPUS_ROOT")
            .expect("PCGEN_CORPUS_ROOT must point at a local pcgen/data checkout"),
    );
    ...
```

A plain `cargo test --locked` reports these as `... ignored` and does not execute them:

```
PCGEN_CORPUS_ROOT=/path/to/pcgen/data cargo test --locked --test <suite-name> -- --include-ignored
```
`--include-ignored` runs both normal and `#[ignore]`d tests in that binary; `--ignored` runs
*only* the ignored ones.

**Pattern B — plain `#[test]` (no `#[ignore]`), runtime file-existence check with a graceful
`eprintln!` skip.** Used in `crates/codex-ingest/tests/lst_equipment_parser.rs` and
`crates/codex-ingest/tests/lst_metadata_kind_parser.rs`:

```rust
#[test]
fn real_corpus_cr_equip_arms_armor_parses_with_line_numbers_preserved() {
    let corpus_root = std::env::var("PCGEN_CORPUS_ROOT")
        .unwrap_or_else(|_| "/home/ubuntu/workspace/repos/pcgen/data".to_string());
    let path = std::path::PathBuf::from(corpus_root)
        .join("pathfinder/paizo/roleplaying_game/core_rulebook/cr_equip_arms_armor.lst");
    if !path.is_file() {
        eprintln!("skipping: real cr_equip_arms_armor.lst not at {}", path.display());
        return;
    }
    ...
```

These run under a plain `cargo test --locked -p codex-ingest` with no extra flags — no
`PCGEN_CORPUS_ROOT` needed; it just self-skips (counted as a pass by `cargo test`) if the corpus
isn't found. A third variant (`crates/codex-ingest/tests/lst_race_and_ability_parser.rs`) wraps the
same check in an `Option`-returning `corpus_root()` helper — functionally identical, factored
differently.

**When adding a new corpus-gated test, match the pattern of the file you're adding to** — most
`sd17_*`/`sd22_*` files (all now under `crates/codex-ingest/tests/`) use `#[ignore]` (Pattern A);
`lst_equipment_parser.rs` / `lst_metadata_kind_parser.rs` / `lst_race_and_ability_parser.rs` (same
directory) use graceful-skip (Pattern B/C). A handful of `src/rules_core`-facing proofs that don't
touch PCGen conversion at all stay in root `tests/*.rs` and use the same two patterns against
`tests/support/paths.rs`'s `pcgen_data_root()`. **New corpus-gated tests should prefer the
graceful-skip variant** (it runs clean with zero extra flags) unless you're adding to a file that
already uses `#[ignore]`. Both patterns default to `$HOME/workspace/repos/pcgen/data` (resolved via
`std::env::var("HOME")` at runtime, never a hardcoded literal — see `tests/source_audits/no_foreign_home_paths.rs`
for why this repo guards against exactly that) when `PCGEN_CORPUS_ROOT` is unset, before failing
(Pattern A) or skipping (Patterns B/C).

## Desktop test support

Three shared modules under `apps/desktop/src/testSupport/` back the `*.test.ts` suite:

- **`apps/desktop/src/testSupport/asserts.ts`** — `assertEqual<T>(actual, expected, message)` and
  `assert(condition, message)`, both throwing `Error` on failure (which is what makes a
  `tsx`-run file exit non-zero). Extracted because "every test file previously carried its own
  identical copy of these."
- **`apps/desktop/src/testSupport/makeSurface.ts`** — `makeSurface(overrides = {})` returns one
  canonical, fully-populated `TesterWorkbenchSurface` fixture, then shallow-spreads `overrides` on
  top. Built because independent per-test copies drifted when a new required field landed and
  silently broke the submit-flow tests. Tests that need to vary a nested field pass a whole
  replacement nested object, since the spread is shallow.
- **`apps/desktop/src/testSupport/makeCharacterSummary.ts`** — same single-canonical-fixture
  pattern for `CharacterSummaryDto`.

### How to add a new frontend test (worked example)

1. Colocate `<Thing>.test.ts` next to `<Thing>.ts`.
2. Import `assert`/`assertEqual` from `../testSupport/asserts` (adjust the relative path to your
   directory depth) rather than hand-rolling a check.
3. If the code under test needs a DI surface fixture, import `makeSurface`/`makeCharacterSummary`
   and shallow-spread the one field you need to vary — do not construct the full object by hand.
4. Write the test to fail first against the unmodified code, run it directly with
   `npx tsx apps/desktop/src/<path>/<Thing>.test.ts` to confirm RED, implement, confirm GREEN.
5. Run the full frontend suite before committing: `cd apps/desktop && npm test`.

## Wire fixtures (`tests/fixtures/wire/`)

All eight files still live under root `tests/fixtures/wire/parity/` (SD-36 Epic A moved test `.rs`
files across crates; it did not move fixture data): `boundary_contract_parity.json`,
`damage_total_parity.json`, `equipment_effects_parity.json`, `feat_prereqs_parity.json`,
`human_fighter_level_1_tabletop.json`, `level_up_parity.json`, `skill_allocation_parity.json`,
`spellbook_parity.json`. Each is read from disk at test-run time by its own dedicated integration
test **and** by `crates/codex-ingest/tests/fighter_level1_printed_sheet_end_to_end.rs`, which reads
all eight for one cross-cutting readiness proof — via a hand-rolled JSON parser in every case (no
`serde_json` dependency in these test files).

**The path a test resolves the fixture through depends on which crate the test now lives in**
(SD-36 Epic A split these across `tests/*.rs` and `crates/codex-ingest/tests/*.rs`, but the
fixture directory itself did not move, so each side needed a different way back to it):

```rust
// tests/character_records/boundary_contract_wire_fixture_round_trip.rs — stayed in the root `codex` crate:
let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
path.push("tests/fixtures/wire/parity/boundary_contract_parity.json");
```
```rust
// crates/codex-ingest/tests/equipment_effects_golden_fixture.rs — moved to codex-ingest,
// whose own CARGO_MANIFEST_DIR is two directories short of the fixture:
let mut path = codex_ingest::repo_root(); // crates/codex-ingest/src/lib.rs: CARGO_MANIFEST_DIR/../.. , canonicalized
path.push("tests/fixtures/wire/parity/equipment_effects_parity.json");
```

Four dedicated test files stayed at root (`tests/character_records/boundary_contract_wire_fixture_round_trip.rs`,
`tests/character_records/feat_prereqs_wire_fixture_round_trip.rs`, `tests/character_records/level_up_wire_fixture_round_trip.rs`,
`tests/character_records/skill_allocation_wire_fixture_round_trip.rs`); four moved to `crates/codex-ingest/tests/`
(`weapon_damage_golden_fixture.rs`, `equipment_effects_golden_fixture.rs`, `spellbook_coverage_golden_fixture.rs`,
and the `human_fighter_level_1_tabletop.json` reader,
`fighter_level1_printed_sheet_end_to_end.rs`) — re-derive the current split with
`grep -rl '<fixture>.json' tests/*.rs crates/codex-ingest/tests/*.rs` for any fixture before
assuming its reader's location. These fixtures are consumed exclusively by test code — nothing
under `src/` or `apps/desktop/src-tauri/src/` reads them.

## Update fixtures (`tests/fixtures/update/`)

Nine files, documented by their own README (`tests/fixtures/update/README.md`): `alpha.json`,
`alpha.full-manifest.json`, `beta.json`, `stable.json`, `channel-index.bad-tag.json`,
`release-manifest.bad-path.json`, `update-manifest.json`,
`update-manifest.missing-signature-allowed.json`, plus the README. Consumed by BOTH the Python
release-tooling lane (via `python -m jsonschema -i`) and the TypeScript shell-parser lane (via
`parseChannelIndex.ts`/`parseUpdateManifest.ts`); the README carries a fixture-to-schema-rule
mapping table. Unlike the wire fixtures, these are **not read from disk by any test at run time** —
`apps/desktop/tsconfig.json`'s `include` globs them for the TypeScript project's compilation scope,
and the TS parser tests (`parseChannelIndex.test.ts`, `parseUpdateManifest.test.ts`) inline
byte-for-byte copies as string literals. This is a documented-but-manual duplication discipline: if
you edit a fixture here, both lanes must be re-run and their verdicts must agree.

## What not to do

- **Don't mock the corpus.** A test that fabricates a small in-memory stand-in for
  `data/corpus/` proves the parser handles the stand-in, not the real data's shape. Use a real
  corpus subset via `PCGEN_CORPUS_ROOT`/`CORPUS_ROOT`, or the hand-written `key=value`/wire
  fixtures above, never a synthetic corpus tree.
- **Don't assert a count without a sweep.** A count that isn't derived by walking the real
  population (`find`, `git grep -c`, a script's own `--check` mode) is a number someone typed;
  see [conventions.md](./conventions.md)'s denominator doctrine.
- **Don't lower a `BASELINE_*` floor to make a stage pass.** Every lowering needs the paired
  measurement and reason in `scripts/verify-baselines.env`'s own comment, matching a real,
  reviewable cause (a fold, a move to another crate, a deletion) — never a bare number edit.
- **Don't repeat a clean gate.** Once `scripts/verify.sh` is green for a batch, move to the next
  batch; a second full run on the same unchanged tree burns the ~90 minutes for no new
  information.
- **Don't write a new top-level `tests/<name>.rs` for one more row of an existing templated
  family.** Add a module to that family's roster instead — see
  [The `tests/class_level_progression_11_to_20/` and `tests/class_level_progression_2_to_10/` families](#the-testssd18_widening-and-testssd13_progression-families-epic-c2-done)
  above.
- **Don't treat a `#[cfg(test)]`-only helper as dead code you can delete.** Several
  `src/support/paths.rs` functions (`corpus_root_if_set`, `pcgen_corpus_root`, `corpus_subdir`)
  are `#[cfg(test)]`-gated because their only in-scope callers are tests, not because they're
  unused — deleting them breaks the tests that import them.

## How to extend

**Adding a new correctness gate for a `wiring_class: derived` unit family**: follow the derived-
evaluator fixture seam's shape (above) — a `scripts/derive_<family>_fixtures.py` generator reading
ONLY pinned oracle bytes, selecting on both `grounded` and `fixture-verified` (the idempotency
contract), a JSON array added to `derived-evaluator-fixtures.json`, a `run_bar_check` arm in
`src/rules_core/derived_evaluator_fixture_check.rs`, and a
`tests/derived_evaluator_fixture_check_<family>.rs` proving the four per-family provenance
guarantees. Worked precedent: `companion_save_dc_entries` (wave 17) — its own module doc records
exactly which of the two independence layers it achieves and which it doesn't.

**Adding a new `scripts/verify.sh` stage**: name it, add it to `ALL_STAGES` (and `QUICK_STAGES` too
if it's cheap enough to run on every cycle), write a paired `run_<stage>_selftest` if the stage's
own logic could silently pass vacuously (a zero-case run should FAIL, not PASS), and add its
`case` arm to the stage dispatcher. Re-run `scripts/verify.sh --list` to confirm both counts moved
the way you expect before trusting the new stage is wired.

## Related docs

- [conventions.md](./conventions.md) — naming standards and the structural-idiom catalog this file
  cross-references throughout.
- [release-pipeline.md](./release-pipeline.md) — the CI workflows and scripts these tests gate
  (promotion gates, manifest schema validators, publish pipeline).
- [corpus-ingest.md](./corpus-ingest.md) — the PCGen converter and oracle-parity harness these
  tests validate, and the sheet-rule schema the sheet-rules-check gate protects.
- [overview.md](./overview.md) — system-level architecture context.
- [status.md](./status.md) — current SD/tranche state.
