---
canonical: true
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
tranche: 46
target_version: 0.46.0
date: 2026-12-09
status: final
---

# Campaign Codex 0.46 — Rule Packs

This release lets the app load a game system that does not ship with it. A rule pack is data only. The app gets
a pack from a GitHub release (with a key, when the repo is private) or from one uploaded file, checks it with one
checker, and makes, saves, reopens and prints a character with it. A new engine, named by how the sheet works and
not by any game, computes the sheet. Pathfinder 1e, Starfinder 1e and the other built-in game stay as they were:
the pack path is built beside them. Figures are listed under "Figures" as `R-n`, each with the command that
produced it. Run the commands from the repository root.

## Summary

STC-46 wrote the pack rules down first (`docs/packs/`, R-4), then built the checker (`crates/codex-pack`), the
sheet engine (`crates/formula-sheet`), the app's pack store, screens and print, and proved it end to end with one
real third-party pack, "Pack A" (its maker and licence are shown on screen and printed). The board has 73 cards:
51 at authoring and 22 found in flight (R-1). All cards but E7.2 to E7.5 were `complete` when this file was
written; E7.3 to E7.5 are the architecture docs, graphify and the PR (R-1). The retrospective is
`docs/retro/rule-packs-retrospective.md`.

## User-Visible Changes

- **A Packs screen in Settings.** It lists the packs held, adds one from a GitHub release (with a key kept in the
  operating system's key store, never in a file or a log) or from one file, removes one, and shows a bad pack's
  errors with how to fix each. A good pack is checked again at each start; if a pull fails the last good pack stays.
- **The landing screen lists each loaded pack by its manifest name** beside the built-in systems, and drops it when
  it is removed. Pack A's hard-coded "coming soon" tile is gone.
- **A character from a pack.** Build screens follow the pack's steps in order; the sheet tab shows the engine's
  explanation rows laid out as the pack's layout says; the print holds the same rows with the pack's maker and
  licence on the foot line. A pack character saves with the pack's name and version, reopens from the list, and
  follows the newest pack, with a warning row for a record the pack no longer has. Saves of the existing systems
  load as before.
- **Rules printed, not played.** A pack sheet shows a rules number only as an engine explanation row; the app rolls
  no die and derives no number in TypeScript or in a print block. The checker refuses a die in a pack's formulas.
- **Smoke rows.** 7 new UI smoke rows cover the example pack: add from a file, the landing lists it, build a
  character through every step, the sheet tab, print, reopen, and the landing drops it after removal (R-5).

## Defects Fixed

- **The frontend test runner could end with "unsettled top-level await"** (incident key
  `frontend-test-unsettled-top-level-await`, E7.1): the editor dependency's `node` entry files hold a top-level
  await. The runner now passes `--conditions=development`, and a new test refuses an entry file that holds one.
- **A cargo command at the limit now waits, then exits 75 without starting** (E0.8; E7.1 rulings 2 and 3): every
  cargo start in `scripts/verify.sh`, `scripts/cargo_shards.py` and `scripts/slow_tier.py` goes through the counted
  stand-in; a verify stage that waits out the limit is reported as `cargo slot wait ran out`.
- **The return check read a redacted path as a missing one** (E7.1 ruling 1): it now reads the listing script's
  redaction line, so a file whose path holds a guarded word is owned when the hash of its path is on a line of the
  card's own list. The 4 refusals that stood at the close of Run C (E0.8, E0.9, E2.10, E5.6) print `OK`
  (E7.1 receipt).
- **Defects found by the merge checks** are each a discovered card with its own receipt: the checker's die refusal
  (E2.8, E2.10, E2.11), an explanation row's parts under a cap or a minimum (E3.6, E3.7), the text-kept effects
  (E4.4), the landing's id type (E5.9), the smoke runner's launch (E5.10), a Windows build of the desktop tests
  (E5.11), the pack character's screen, print and reopen (E6.6 to E6.8). 22 cards were found in flight (R-1).

## Operational Notes

- `docs/stc/current-release.json` names tranche 46 and this file; `apps/desktop/package.json` and `tauri.conf.json`
  are `0.46.0` (R-2). The publish workflow stamps `0.46.<run>` (R-3).
- **A name guard** (`verify.sh --only name-terms`) scans new work for third-party game names; the pre-push hook
  (`scripts/install_git_hooks.sh`) runs the same scan on pushes to `tranche-46` and `stc46/*`. The guarded words are
  not written here by design.
- **`verify.sh` lists 55 stages: 53 in the full run, 41 in `--quick`** (R-6). `packs-full` tests `codex-pack` and
  `formula-sheet`; the PR check runs it.
- **The pack key and pull tests** run in CI (E5.7); the Pack A end-to-end test runs in the PR check with the repo's
  secrets and fails, never skips, without them.
- **`scripts/run_tests.sh -- <command>`** is the one door for tests: a free guest first, local under the 3-cargo
  limit when both are held.
- The pack rules for people, form tools and an AI are in `docs/packs/` (`README.md`, `ai-start-here.md`,
  `formulas.md`, `build-steps.md`, `sheet-layout.md`, `versions.md`, `safety.md`, the schemas, an example pack).

## Verification Evidence

- Final acceptance (E7.1): the full verify on a guest (test-01) at `c7cc90e417` and `bash scripts/verify.sh
  --release` on this box at `948f344a51`, each `RESULT: PASS` with 53 of 53 stages (R-7): root-lib 3,284 passed,
  root-full 6,969, ingest-full 1,856, packs-full (`codex-pack` 88, `formula-sheet` 64), desktop 1,609, frontend
  239 of 239 files (R-8). Details: `artifacts/epic_7/E7.1_cycle_receipt.md`,
  `artifacts/epic_7/e7.1/full_verify_stages.txt`.
- The branch against `develop` at this commit (R-9).
- Pack A: the newest release holds 1 `.codexpack` and the checker reports 0 errors on it. This figure is **copied
  from the E7.1 receipt and not re-derived here**: its command needs the Pack A repo variable and a key, and this
  card holds neither.
- `python3 tools/release/resolve_release_notes.py --repo-root .` prints this file's path, and
  `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path <that path>` reports `"status": "ok"`
  (R-10).

## Figures

Each figure was re-derived by this card (E7.2) by the command beside it, except where it says otherwise.

- **R-1** Board rows / rows `complete` / found in flight: **73 / 69 / 22** (E7.2 to E7.5 open).
  `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {n++; if ($5 ~ /^ complete *$/) c++} END{print n, c}' docs/stc/stc-46-rule-packs/kanban.md`;
  `awk '/discovered by/ && /^### /' docs/stc/stc-46-rule-packs/epic-breakdown.md | awk 'END{print NR}'`
- **R-2** Desktop manifest versions: **0.46.0,0.46.0**.
  `grep -h -m1 '"version"' apps/desktop/package.json apps/desktop/src-tauri/tauri.conf.json | awk -F'"' '{print $4}' | paste -sd,`
- **R-3** Stamp lines `VERSION="0.46.` in the publish workflow: **1**.
  `awk '/VERSION="0\.46\./' .github/workflows/publish-tester-release.yml | awk 'END{print NR}'`
- **R-4** Files under `docs/packs` / of them under `schema`: **73 / 55**.
  `git ls-files docs/packs | awk 'END{print NR}'`; `git ls-files docs/packs/schema | awk 'END{print NR}'`
- **R-5** UI smoke rows the package added: **7**.
  `git diff d26fa379aa~1 HEAD -- apps/desktop/scripts/ui-smoke/spec.json | awk '/^\+ *\{"id"|^\+ *"id"/{n++} END{print n}'`
- **R-6** `verify.sh` stages listed / in the full run / in `--quick`: **55 / 53 / 41**.
  `bash scripts/verify.sh --list | awk 'NR>1&&NF{n++} NR>1&&$2=="yes"{f++} NR>1&&$3=="yes"{q++} END{print n,f,q}'`
- **R-7** Stages that passed in the E7.1 full verify: **53** (read from the stored log).
  `awk '/^    PASS/{n++} END{print n}' docs/stc/stc-46-rule-packs/artifacts/epic_7/e7.1/full_verify_stages.txt`
- **R-8** Suite counts (root-lib / root-full / ingest-full / `codex-pack` + `formula-sheet` / desktop / frontend
  files): **3284 / 6969 / 1856 / 88 + 64 / 1609 / 239** (read from the stored log; no test was run again by E7.2).
  `awk '/PASS  (root-lib|root-full|ingest-full|packs-full|desktop|frontend-test)/' docs/stc/stc-46-rule-packs/artifacts/epic_7/e7.1/full_verify_stages.txt`
- **R-9** Branch against `develop` at `4cb762de93` (before this card's commit): **522 files changed, 93,104 insertions, 208 deletions**; commits since the first:
  **213**. `git diff --shortstat origin/develop...4cb762de93`; `git rev-list --count d26fa379aa..4cb762de93`
- **R-10** The validator's status for this file: **ok**, 7 of 7 required sections found.
  `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-46-rule-packs/release-notes.md`

## Known Issues

- **Pack A is the only real pack tried.** The engine and the checker are proved on the example pack and on Pack A;
  a pack with other shapes may reach a rule the checker does not yet name.
- **The GitHub add has no UI smoke row.** E5.8 proved it on the real screen and the CI job "Pack key and pull
  tests" covers the pull.
- **Not tested before the publish:** the macOS and Windows installers and builds run only in the publish after the
  merge.
- **Not in this release:** packs on packs, a book filter in a pack, moving Pathfinder or Starfinder into packs, the
  PCGen game modes, Pack B on the pack path, pack-defined build screens, GitHub sign-in, a pack store
  (`forward-scope-register.md`).

## Update Eligibility

Update eligibility is set at publish time by the release manifest (`tools/release/check_release_manifest.py`).
This document does not decide it. The first tester publish of 0.46.x comes after the merge of `tranche-46` into
`develop`; the repo keeps `0.46.0` until the workflow stamps `0.46.<run>`.
