---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
artifact_type: acceptance-and-verification
date: 2026-11-30
status: planning
---

# STC-44 Acceptance and Verification

Each gate lists the command that proves it. Commands run from the repo root of the card's tree. A count is taken
with `awk` or Python, never `grep -o`. Scripts marked *new* do not exist until their card builds them; until then
the gate cannot pass, which is the intended RED.

`PKG=docs/stc/stc-44-test-and-package-hygiene`

## G-W Every code-bearing card

- TDD: the receipt quotes the failing line before the change and the `N passed` line after.
- The identifier audit and the four-check wired-integration audit on added lines (`workflow-instruction.md §6`
  step 5): `OK_NO_BUNDLE_TAGS`, `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
- A test filter that matches 0 tests is a fail.
- The receipt has the rows `closure check`, `RED`, `Does not cover`.

## G-C Package and chores (C0 – C2)

| Card | Command | Expected |
|---|---|---|
| C0 | `git ls-remote --heads origin tranche-44 \| awk 'END{print NR}'` | 1 |
| C0 | the placeholder gate, `workflow-instruction.md §9` | every match is class (a) or (b) |
| C1 | `python3 scripts/retro.py summary --since 2026-11-22 --json \| python3 -c "import json,sys;print(json.load(sys.stdin)['deferrals']['open'])"` | the number C1's receipt proves is truly open |
| C1 | `git diff --name-only <C1 base>..<C1 sha> \| awk '!/^docs\/retro\//' \| awk '!/stc-44/' \| awk 'END{print NR}'` | 0 |
| C2 | `node -p "require('./apps/desktop/package.json').version"` | `0.44.0` |
| C2 | `python3 tools/release/resolve_release_notes.py --repo-root .` | `$PKG/release-notes.md` |

## G-E0 Measure and guards (DoD row 1)

| Card | Command | Expected |
|---|---|---|
| E0.1 | `test -s $PKG/artifacts/epic_0/timing-baseline.json && echo ok` | `ok`; the `.md` names the cause of the gap in one sentence with two numbers |
| E0.1 | `pgrep -x cargo \| awk 'END{print NR}'` immediately before each timing run | 0, quoted in the receipt |
| E0.2 | `python3 scripts/test_inventory.py census \| awk 'END{print NR}'` (*new*) | equals the awk count per kind in `content-unit-inventory.md §1`, or the difference is named |
| E0.3 | `bash scripts/verify.sh --only package-name-guard-selftest` (*new* stage) | PASS |
| E0.3 | `test -s $PKG/artifacts/epic_0/guard-baseline.json && echo ok` | `ok`; the 60-line hand check agrees |
| E0.4 | `awk 'NR==1' $PKG/artifacts/epic_0/run-plan.md` | the projected days for Run A and Run B, and a flag if either is past 7 |
| E0.G | `awk '/^- E0\.G /' $PKG/progress.md \| awk 'END{print NR}'` | ≥ 1 (a dated operator reply) |

## G-E1 Faster test and release process (DoD rows 2 – 5)

| Card | Command | Expected |
|---|---|---|
| E1.9, E1.10 | `python3 scripts/test_timing.py` before and after, the same arguments | the after figure is lower, or the change is reverted and the receipt says so |
| E1.4, E1.MC | the tests-run count from the timing JSON, before and after | equal, or every missing test is named |
| E1.3 | the foreign-tree guard's own test | fails on a build folder last used by another tree |
| E1.4 | `cargo test --doc` still runs in `scripts/verify.sh` and CI | its `test result:` line quoted |
| E1.5 | the wrapper's test: kill a shard, resume | finished shards are not re-run; a seeded failure is re-run alone |
| E1.6 | `gh pr checks <docs-only PR>` and `gh pr checks <code PR>` | the sweep jobs are skipped on the first and run as two jobs on the second; the required check reports on both |
| E1.7 | the promotion checker's tests on a correct and an incorrect PR-body fixture | pass and fail |
| E1.8 | `python3 scripts/files_you_own.py` (*new*) on three producers from SD-43's `files-you-own-not-closed` incidents | each incident's file is in the output |
| E1.MC | `test -s $PKG/artifacts/epic_1/timing-after.md && echo ok` | `ok`; before, after and command per change; the E0.G target met or the remainder named by cause |

## G-E2 Operator samples (DoD row 6)

| Command | Expected |
|---|---|
| the 5 tests, each run by name with the samples present | no `SKIPPED` line; the `N passed` line quoted for each |
| `git grep -n sample_pcg -- ':!*.md' ':!docs/' \| awk 'END{print NR}'` | 0 |
| `git grep -n CODEX_SD42_PCG -- ':!*.md' ':!docs/' \| awk 'END{print NR}'` | 0 |

## G-E3 Evaluate, prune, rename, inventory (DoD rows 7 – 10)

| Card | Command | Expected |
|---|---|---|
| E3.1 | `awk -F'\t' 'NR>1' $PKG/artifacts/epic_3/verdicts.tsv \| awk 'END{print NR}'` | equals E0.2's census count |
| E3.1 | `awk -F'\t' 'NR>1 && $5==""' $PKG/artifacts/epic_3/verdicts.tsv \| awk 'END{print NR}'` (evidence column) | 0 |
| E3.2 | every DELETE and MERGE row has a second-reader column filled | 0 empty |
| E3.G | `awk '/^- E3\.G /' $PKG/progress.md \| awk 'END{print NR}'` | ≥ 1 |
| E3.3, E3.4 | tests run before − deleted − merged away − moved to `slow` = tests run after | the equation holds with four commands |
| E3.3 | every deleted path is an approved row: `comm -23 <(deleted paths) <(approved paths) \| awk 'END{print NR}'` | 0 |
| E3.4 | the two SD-name awk commands in `content-unit-inventory.md §2`, rows 1 and 2 | 0 and 0 |
| E3.5 | each census-style test with one seeded row | non-zero exit, failing line quoted |
| E3.6 | `python3 scripts/test_inventory.py check; echo $?` | 0; with an unlisted test file added, non-zero |
| E3.6 | `bash scripts/verify.sh --list \| awk '/test-inventory/'` | the stage is listed in the quick set |
| E3.MC | root, desktop and frontend suites | green; every `test result: FAILED` attributed to its `Running` line by name |

## G-E4 Code does not name packages (DoD rows 11 – 12)

| Card | Command | Expected |
|---|---|---|
| E4.1 | the ratchet's test: add a package name in code | non-zero; in a comment, zero |
| E4.2 | the guard's "package-path read" class | 0 outside the pointer |
| E4.3, E4.MC | `python3 scripts/package_name_guard.py; echo $?` | count 0 in every class; exit 0 |
| E4.4 | `ls docs/release \| awk '/^SD-/' \| awk 'END{print NR}'` | 0 |
| E4.4 | `ls -d docs/stc/stc-* \| awk 'END{print NR}'` | 36 (34 moved + STC-44 + STC-45), or the receipt names the difference |
| E4.4 | `python3 scripts/check_doc_links.py; echo $?` (*new*) | 0 |
| E4.4 | `test -f docs/stc/current-release.json && ! test -e docs/release/current-release.json && echo POINTER_MOVED` | `POINTER_MOVED` |
| E4.4 | `python3 tools/release/resolve_release_notes.py --repo-root .` | this package's notes path under `docs/stc/` |
| E4.5 | `git grep -n 'docs/release/S[D]-' -- .claude docs/governance \| awk 'END{print NR}'` | 0, or each line is a dated historical note |

## G-CL Closure (DoD rows 13 – 14; E5)

| Command | Expected |
|---|---|
| `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/' $PKG/kanban.md \| awk 'END{print NR}'` | 38 (35 at authoring; E1.9 and E1.10 discovered by E0.4; E4.4a by E4.4), plus any later discovered card added in the same commit as its row |
| `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/ && $5 !~ /^ complete *$/' $PKG/kanban.md \| awk 'END{print NR}'` | 0 at E5.3 (E5.1 exempts E5.1 – E5.3; E5.2 exempts E5.2 – E5.3) |
| `awk '/^## Open blockers/,0' $PKG/progress.md` | no open entry |
| root: `cargo test --locked --no-fail-fast`; desktop: the same in `apps/desktop/src-tauri`; frontend: `npm run typecheck && npm test` (or the runner E1.4 adopted, plus `cargo test --doc`) | green at the final commit |
| `bash scripts/verify.sh` | every stage PASS |
| the before/after timing table in the retrospective and `release-notes.md` | each number with its command |
| `gh pr checks <n>` then the `develop` run of `publish-tester-release.yml` | green on Linux, macOS and Windows |

## Traceability — intake item → cards → gate

| Intake | Cards | Gate |
|---|---|---|
| Item 2 | E2.1 | G-E2 |
| Item 3a (inventory) | E0.2, E3.1, E3.6 | G-E0, G-E3 |
| Item 3b (rename) | E3.4 | G-E3 |
| Item 3c (prune, slow tier) | E3.1, E3.2, E3.G, E3.3 | G-E3 |
| Item 3d (streamline the release check) | E0.1, E1.1 – E1.6, E1.MC | G-E0, G-E1 |
| Item 4a (guard first) | E0.3, E4.1 | G-E0, G-E4 |
| Item 4b (rename and decouple) | E4.2, E4.3 | G-E4 |
| Item 4c (move every package) | E4.4 | G-E4 |
| Item 4d (rule source) | E4.5 | G-E4 |
| Retro input 2 (7-day line) | E0.4, E0.G | G-E0 |
| Retro input 6 (process changes) | E1.5 (shards), E1.8 (`FILES YOU OWN`), E3.5 (census exit), `workflow-instruction.md §12.2` (re-plan) | G-E1, G-E3 |
| Retro input 7 (always-red check) | E1.7 | G-E1 |
| Operator, "evaluate their utility" | E3.1, E3.2, E3.G | G-E3 |
| Review of the SD-43 retrospective | C1 | G-C |

## Does not cover

- These gates prove that tests were kept, named, listed and timed. They do not prove that a kept test is a good
  test.
- The timing gates compare this VM with itself. They say nothing about a different machine (DEF-1, DEF-2).
- The guard proves the absence of the listed name patterns. A package reference spelled another way (a card id
  alone, a date) is not found by it.
