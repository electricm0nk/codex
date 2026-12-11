# STC-44 intake (SD-44)

Opened 2026-11-29 by the operator. Items are listed in the order the operator raised them.
The full SD-44 package is authored from this list when SD-43 closes.

**Scope (operator, 2026-11-30): SD-44 is test work only.** *"SD-44 should be test work only. The other cards that we had kicked to SD-44 should be moved to SD-45."* Feature work and SD-43's feedback round are SD-45 (`../../stc/stc-45-abilities-feedback/intake.md`).

**Folder:** this package is the first one built to the STC standard: `docs/stc/stc-44-test-and-package-hygiene/` (global `stc-bundle-authoring` chassis + `stc-codex-overlay`), not `docs/release/S[D]-NN-*`. The full chassis files are authored here from this intake.

## Retrospective inputs (SD-43, binding on this package)

The SD-43 retrospective is `docs/retro/sd43-market-inventory-and-abilities-retrospective.md`. Its section "Operator conversation (after closure)" (2026-11-30) is the source of this package's scope. What it binds here:

1. **SD-44 is test work only** (items 2, 3, 4 below). Feature work and SD-43's feedback round are STC-45: `docs/stc/stc-45-abilities-feedback/intake.md`.
2. **The 7-day run line.** A run past about 7 days makes the session "dirty" (context compression, token cost, slow iteration). Size the work with measured counts before launch; split into back-to-back runs if one would pass 7 days. Operator quota window: about 10 days from 2026-11-30.
3. **The test and release process grows every release** and needs a review for orphans and rules that keep it fast (item 3).
4. **Tests are named for their function**, never for the package that made them; a test inventory with a purpose per test is a standing requirement (item 3).
5. **Code does not name or read packages**; only comments and docs may (item 4).
6. Process changes the retrospective proposes (section 7 there): re-plan with a date when a ruling multiplies a population; generate `FILES YOU OWN` by script; census acceptance exits non-zero while rows print; long suites run as resumable shards; a release-build look in every screen MC.
7. A check that is always red and always bypassed is a warning, not a control: PR #428's "Verify promotion evidence (test)" (item 3d).

## 1. (Moved to SD-45 on 2026-11-30)

The Class Features choices SD-43 did not reach (SD-43 E3.33 and E3.34) are now `docs/stc/stc-45-abilities-feedback/intake.md` item 1, by the operator's ruling that SD-44 is test work only.

## 2. Operator sample files moved: 5 tests now skip

- **Raised:** 2026-11-30. During the post-SD-43 cleanup the operator moved `~/sample_pcg/` to `~/workspace/outbox/codex/samples/` and chose to point the tests at the new place.
- **What breaks:** 5 tests and 1 script read `$HOME/sample_pcg/` (`git grep -l sample_pcg -- ':!*.md'` prints 6 files; the sixth is `scripts/oracle_harness/pcg_import_parity/run.sh`). With the folder gone they print `SKIPPED` and pass, so the operator-file import and parity checks no longer run:
  - `crates/codex-ingest/tests/pcg_import_diagnosis.rs`
  - `crates/codex-ingest/tests/pcg_import_operator_file.rs`
  - `crates/codex-ingest/tests/pcg_import_parity.rs`
  - `apps/desktop/src-tauri/src/import_operator_file.rs`
  - `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`
- **The change:** read the operator's samples from `$HOME/workspace/outbox/codex/samples/` (one shared helper, not five copies of the path); keep the override, renamed from `$CODEX_SD42_PCG` to `$CODEX_OPERATOR_PCG` (item 4 forbids a package name in a string literal; corrected 2026-11-30); outputs (`parity/`, `diagnosis/`) stay beside the input. Update the doc comments that name `$HOME/sample_pcg`.
- **Acceptance:** with the samples present, each of the 5 tests runs (no `SKIPPED` line) and passes; `git grep -n sample_pcg -- ':!*.md'` prints nothing (docs are excluded: this intake names the old path).

## 3. Test inventory, naming and pruning (the SD-44 core)

- **Raised:** 2026-11-30, SD-43 retrospective. The operator: the test and release process *"seems to be growing quite a bit with every release"* and needs *"a review for orphans and streamlining rules to keep things moving"*; tests *"named for the SD in which they were born"* are *"an extremely poor naming standard - we should be naming tests for their function"*; *"we need to maintain an inventory of tests"*, with a purpose for each, as a standing requirement, and review it for temporary tests to prune or archive.
- **Measured 2026-11-30 on `origin/develop` `9c51a0fbb3`:**
  - 689 test files (`git ls-files | awk '/(^|\/)tests?\// && /\.(rs|py|ts|tsx|mjs)$/' | awk 'END{print NR}'`).
  - 309 of them are named for the SD that created them, e.g. `sd17_b_spells.rs` (`git ls-files | awk '/(^|\/)tests?\// && /\.(rs|py|ts|tsx|mjs)$/' | awk -F/ 'tolower($NF) ~ /(^|[_-])sd[0-9]+/' | awk 'END{print NR}'`; a Python regex over the same list agrees: 309).
  - 10,120 `#[test]` attributes in Rust (`git grep -h -E '#\[test\]' -- '*.rs' | awk 'END{print NR}'`).
  - The only test inventory today is `docs/testing/ui-smoke-inventory.md` (UI smoke rows only).
  - SD-43's release check ran the root suite for 8,423 s and the desktop suite for 6,808 s, one after the other (SD-43 `artifacts/epic_7/E7.2_cycle_receipt.md`); the Class Features census test alone takes about 35–47 minutes (an estimate from SD-43 E3.2x receipts, not re-measured).
- **The work:**
  - **a. Inventory.** One row per test file: what it checks (by function), permanent or temporary, and its run cost. A script finds any test file missing from the inventory; `scripts/verify.sh` fails on one, so the rule holds without anyone remembering it.
  - **b. Rename** the SD-named tests by function. Names never carry an SD, epic, card or agent.
  - **c. Prune.** Remove or archive temporary tests (one-off parity, migration, census and repro tests whose job is done). Move slow tests out of the default run into a named opt-in tier.
  - **d. Streamline the release check.** Independent suites run in parallel (3 lanes on this host); a failure re-runs only the failed tests; a docs-only change does not run the full sweep.
- **Acceptance:** the inventory check exits 0 with every test file listed; 0 test files match the SD-name awk above; the default suite's wall time is measured before and after, with the command.
- **Related:** item 2 (the operator-sample tests) is test work and stays in SD-44.

## 4. Code must not name or reference the packages; move every package to `docs/stc/`

- **Raised:** 2026-11-30, SD-43 retrospective. The operator chose to move every bundle, closed ones too, to the chassis naming `docs/stc/stc-<##>-<description>/` (global `stc-bundle-authoring` v1.5.1 + `stc-codex-overlay`), and gave the reason: *"Our code should not be named for or referencing these in any way. Doing so would be like building your code around the buildnumber - which changes with every build. If something is going to break, i want to know it, i want to fix it. We have done this once before already over the summer but seem to have drifted back."*
- **Why it drifted:** the repo-local skill `.claude/skills/stc-authoring/SKILL.md` still says `docs/release/S[D]-NN-<slug>/` and wins over the global chassis in this repo; nothing fails when code names a package.
- **Measured 2026-11-30 on `origin/develop` `9c51a0fbb3`** (docs and `*.md` excluded unless stated):
  - 34 package folders under `docs/release/S[D]-*` (`ls -d docs/release/S[D]-* | awk 'END{print NR}'`; re-measured on `e301d33e69`, corrected from 35).
  - `docs/release/` path in 281 files, 536 lines (`git grep -l -E 'docs/release/' -- ':!docs' ':!*.md' | awk 'END{print NR}'`; lines: `git grep -c … | awk -F: '{s+=$NF} END{print s}'`). Top: `src/rules_core` 58, `crates/codex-ingest` 51, `apps/desktop` 35, `.github/workflows` 5.
  - `SD-<n>` in 1,764 source files (`git grep -l -E 'SD-[0-9]+' -- '*.rs' '*.ts' '*.tsx' '*.py' '*.sh' '*.mjs' '*.yml' | awk 'END{print NR}'`); most are comments, not yet split by kind.
  - `sd<n>_`/`sd<n>-` names in 1,020 files, 5,075 lines; `tranche<n>` in 82 files.
  - 2,065 doc files link `docs/release/` (`git grep -l 'docs/release/' -- docs | awk 'END{print NR}'`).
- **Clarified by the operator, 2026-11-30:** *"I'm not so sure about cutting ties to package docs. That might be worthy of keeping. I do NOT want tests, function names, or anything beyond comments and documentation to use this. I do still want to go forward with reformating to use the STC standard."*
  - **Allowed:** comments and documentation may name a package and link its docs (the "why" trail stays).
  - **Not allowed:** test names, function, type, module, file and folder names, string literals, fixtures, data, scripts and workflows that name a package (`SD-<n>`, `sd<n>_`, `stc-<n>`, `tranche-<n>`) or read a file under `docs/release/` or `docs/stc/`. Example to fix: the test in `src/rules_core/ability_budget.rs` that reads SD-43's `kanban.md` for card ids.
- **The work:**
  - **a. A guard first.** A check in `scripts/verify.sh` (and CI) counts package names and package paths in code outside comments, and in test, file and folder names. The count may only go down, then reaches 0. Comments and `*.md` are not counted.
  - **b. Rename and decouple** what the guard finds: tests and functions by function; code and tests that read a package file get the fact from a non-package source, or the check goes. Comments stay.
  - **c. Move every package** from `docs/release/S[D]-NN-<slug>/` to `docs/stc/stc-NN-<description>/` with `git mv`, fix doc links, and run the docs link check. The release-notes resolver (`tools/release/resolve_release_notes.py`) and `.github/workflows` that find the current package's notes move with it.
  - **d. Fix the rule source.** Remove the repo-local `stc-authoring` skill or make it defer to the global chassis + overlay, so new packages are created under `docs/stc/`.
- **Acceptance:** the guard exits 0 with a count of 0; `ls docs/release | awk '/^SD-/' | awk 'END{print NR}'` prints 0; the docs link check passes; full root and desktop suites green.
- **Size and timing:** items 3 and 4 touch well over 1,000 files. The operator has a quota window of about 10 days from 2026-11-30 and wants it used for this organizing work if needed. The 7-day run line still holds: the SD-44 plan sizes items 3 and 4 with measured counts before launch and splits into two back-to-back runs if one would pass 7 days.
