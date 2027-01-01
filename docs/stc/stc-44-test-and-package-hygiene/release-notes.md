---
canonical: true
bundle_id: STC-44
slug: test-and-package-hygiene
tranche: 44
date: 2026-12-03
status: final
---

# Campaign Codex 0.44 — Test and Package Hygiene

This release changes how Campaign Codex is tested and released. It adds no feature for players. The local test
run is about 16 times faster. Every test has a verdict and a row in a checked inventory. No code names a planning
package any more, and every package folder lives under `docs/stc/`. Figures are listed under "Figures" as `R-n`,
each with the command that produced it. Run the commands from the repository root.

## Summary

STC-44 measured the test suites first (E0.1), then made them faster: local tests now build with the same test
profile as the PR check (E1.9), 364 slow tests run in a separate `slow` tier (E3.3), and builds use a shared
compile cache, the mold linker and a warm release-check tree (E1.1 – E1.3). The default root and desktop suites
together went from 15,762.5 s to 977.0 s, warm (R-1). Every test unit got a verdict (E3.1); 18 were archived, 34
duplicate pairs merged, and tests were renamed by what they check (E3.3, E3.4). `docs/testing/test-inventory.tsv`
lists every test file and is checked on every PR (E3.6). A guard counts package names in code; it read 4,381 at
the start and reads 0 now (R-4). The 34 `docs/release/SD-*` folders moved to `docs/stc/stc-*` (E4.4, R-5). The
board has 38 cards; this file is E5.2, and E5.3 (graphify, PR, merge) is the last (R-6).

## User-Visible Changes

- **No feature change for players.** The app's screens, rules and data behave as in 0.43.
- **Update files (E4.2, E4.3; `decisions.md §20` R2, `§21` D-16).** The app's update-file check no longer requires
  the `release_notes_path` label or a fixed `tranche_id` value. It still fetches the notes from
  `release_notes_url` and checks `release_notes_hash`. Update files of 0.44 and 0.45 still carry the old values, so
  installed 0.43 apps accept them; 0.46 stops writing them (`DEF-5`).

## Defects Fixed

- **The local suite was 3.7 – 4.1 times slower than CI** because local test builds used `opt-level 0` while the PR
  check used `opt-level 1`: 8,355 s of a 9,886 s root gap (E0.1, `artifacts/epic_0/timing-baseline.md`). Local
  builds now use the PR check's test profile from `.cargo/config.toml`, and
  `scripts/tests/test_local_test_profile.py` fails if the two drift (E1.9).
- **The desktop build script re-ran in every git worktree** because it watched a `HEAD` path that does not exist
  there; it now watches the path `git rev-parse --git-path HEAD` gives (E1.10).
- **The "Verify promotion evidence" check was always red** (E1.7).
- **Census tests passed while they printed failing rows**; they now fail on a row and pass at 0 (E3.5).
- **Five tests and one script read the operator's sample files from an old path** under a package-named variable;
  they read them through one helper, a new folder and a neutral variable (E2.1).
- **Code and tests read files inside planning packages** (checkers of closed packages, the release-notes path
  pattern); the checkers were archived and the release tools find the notes only through the pointer (E4.2).

## Operational Notes

- `docs/stc/current-release.json` names tranche 44 and this file; `apps/desktop/package.json` and
  `tauri.conf.json` are `0.44.0` (R-2). The publish workflow stamps `0.44.<run>` (R-3) and signs the update
  manifest with `UPDATE_SIGNING_KEY`.
- **Package folders:** every bundle package is `docs/stc/stc-<nn>-<slug>/`; `docs/release/` keeps only the
  non-bundle folders (`GE-*`, `template`, `v0.*`, `tranche-17-ui`) (R-5).
- **`scripts/verify.sh`** has 50 stages, 39 in `--quick` (R-7). New: `package-name-guard` (+ selftest),
  `doc-links` (+ selftest), `test-inventory` and `slow`. Removed: `denominator-gate` and `figure-provenance`
  (their checkers are in `archived-tests/scripts/`). `bash scripts/verify.sh --release` runs the release check in
  its own kept tree and build folder.
- **Slow tier:** tests marked `#[ignore = "slow"]` and listed in `scripts/slow-tier.tsv` (97 root, 267 desktop;
  R-8). A plain `cargo test` skips them; `verify.sh` stage `slow` and the PR check run them
  (`python3 scripts/slow_tier.py run` alone).
- **Test inventory:** a new, moved, renamed or archived test file changes its row in
  `docs/testing/test-inventory.tsv` in the same commit; `python3 scripts/test_inventory.py check` fails otherwise
  (R-9). Archived tests are in `archived-tests/`, one `INVENTORY.tsv` row each (R-10).
- **PR check:** two parallel jobs; a docs-only PR skips the test jobs (E1.6).
- `jobs = 6` and the Proxmox host are unchanged (`DEF-3`). A CI runner VM and the operator's desktop as a build
  machine are deferred (`DEF-1`, `DEF-2`), with the figures they wait for in the retrospective §2.
- The retrospective is `docs/retro/test-and-package-hygiene-retrospective.md`.

## Verification Evidence

- Final acceptance (E5.1): `bash scripts/verify.sh` (full) at `c8b23b07fe`, `RESULT: PASS`, 50 of 50 stages:
  root `--workspace` 8,711 passed (`root-full` 6,883 + `ingest-full` 1,828), desktop 1,522, slow tier 97 + 267,
  frontend 230 of 230 files, clippy 0 warnings in three crates, 0 `test result: FAILED` lines. Details and the
  log: `artifacts/epic_5/E5.1_cycle_receipt.md`, `artifacts/epic_5/E5.1/verify.log`.
- Before/after timing, each row with its source JSON and the re-derive command: retrospective §2 and
  `artifacts/epic_1/timing-after.md`.
- `python3 tools/release/resolve_release_notes.py --repo-root .` prints this file's path, and
  `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path <that path>` reports `"status": "ok"`
  (E5.2 receipt).

## Known Issues

- **The full release gate takes 8,872 s on this VM** (E5.1, one run, not a timing run). Only the default suites
  were timed before and after.
- **Timing runs are not protected from other builds.** `scripts/test_timing.py` refuses to start on a busy box but
  does not notice a build that starts during the run (retrospective §3 item 5).
- **The test guest's figures cannot be re-read**; the guest was reset (retrospective §2).
- **Not tested:** macOS and Windows builds and installers; CI per-suite times after the change.
- Legacy wire values (`release_notes_path` label, `tranche_id`, `codex-tranche-2-5`, the `tranche-2.5` and
  `sd-16-e8` labels) remain through 0.45 and are listed by name in the guard (`DEF-5`).

## Figures

- **R-1** Default suites together, warm, seconds, before / after: **15,762.5 / 977.0** (−93.8 %).
  `python3 -c "import json;f=lambda p:(lambda r:r['build_seconds']+r['run_seconds'])(json.load(open(p)));d='docs/stc/stc-44-test-and-package-hygiene/artifacts/';print(round(f(d+'epic_0/E0.1/local-root-warm.json')+f(d+'epic_0/E0.1/local-desktop-warm.json'),1),round(f(d+'epic_1/E1.MC/root-warm.json')+f(d+'epic_1/E1.MC/desktop-warm.json'),1))"`
- **R-2** Desktop manifest versions: **0.44.0,0.44.0**.
  `grep -h -m1 '"version"' apps/desktop/package.json apps/desktop/src-tauri/tauri.conf.json | awk -F'"' '{print $4}' | paste -sd,`
- **R-3** Stamp lines `VERSION="0.44.` in the publish workflow: **1**.
  `awk '/VERSION="0\.44\./' .github/workflows/publish-tester-release.yml | awk 'END{print NR}'`
- **R-4** Package names counted in code by the guard: **0** (4,381 at E0.3).
  `python3 scripts/package_name_guard.py | awk '/total counted/'`; the start:
  `python3 -c "import json;print(json.load(open('docs/stc/stc-44-test-and-package-hygiene/artifacts/epic_0/guard-baseline.json'))['total'])"`
- **R-5** Folders moved / `SD-*` folders left in `docs/release/` / package folders in `docs/stc/`: **34 / 0 / 36**.
  `awk -F'\t' 'NR>1' docs/stc/stc-44-test-and-package-hygiene/artifacts/epic_4/folder-map.tsv | awk 'END{print NR}'`;
  `ls docs/release | awk '/^S[D]-/' | awk 'END{print NR}'`; `ls -d docs/stc/stc-*/ | awk 'END{print NR}'`
- **R-6** Kanban rows, rows `complete`: **38 37** at the E5.2 commit (E5.3 open).
  `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {n++; if ($5 ~ /^ complete *$/) c++} END{print n, c}' docs/stc/stc-44-test-and-package-hygiene/kanban.md`
- **R-7** `verify.sh` stages, full / quick: **50 39**.
  `bash scripts/verify.sh --list | awk 'NR>1 && ($2=="yes"||$2=="no"){n++; if($3=="yes")q++} END{print n,q}'`
- **R-8** Slow-tier tests, root and desktop: **97 267**.
  `awk -F'\t' 'NR>1{c[$1]++} END{print c["root"], c["desktop"]}' scripts/slow-tier.tsv`
- **R-9** Test units = inventory rows: **1,343**.
  `python3 scripts/test_inventory.py check`
- **R-10** Archived-test inventory rows: **22** (18 tests, 4 checker rows).
  `awk -F'\t' 'NR>1' archived-tests/INVENTORY.tsv | awk 'END{print NR}'`

## Does not cover

- R-1 is one run of each suite on one VM (n = 1); the spread between runs is at least 116 s (retrospective §7). The
  slow tier is not in R-1.
- R-6 changes when E5.3 lands; it is pinned to the E5.2 commit.
- R-4 counts the guard's patterns only; a package named another way (a card id alone, a date) is not counted.

## Update Eligibility

Update eligibility is set at publish time by the release manifest (`tools/release/check_release_manifest.py`).
This document does not decide it. The first tester publish of 0.44.x comes after the merge of `tranche-44` into
`develop`; the repo keeps `0.44.0` until the workflow stamps `0.44.<run>`.
