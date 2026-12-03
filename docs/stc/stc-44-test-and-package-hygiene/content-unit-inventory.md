---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
artifact_type: content-unit-inventory
date: 2026-11-30
status: planning — baselines measured 2026-11-30 on `e301d33e69`; E0 re-measures each one before launch
---

# STC-44 Content-Unit Inventory

This file says what STC-44 counts, and the baseline of each count. A count without its command is not in this
file. Every count is taken with `awk` (never `grep -o`). A count that moves a baseline is confirmed by a second
implementation in the card that uses it.

## §1 The test unit (Epic 3)

**Definition.** A test unit is one file that holds tests: (a) a Rust file with a `#[test]` or `#[tokio::test]`
attribute, in a `tests/` folder or in `src/`; (b) a frontend `*.test.ts`, `*.test.tsx`, `*.test.mjs` or `*.test.js`
file; (c) a Python `test_*.py` or `*_test.py` file; (d) a shell `test_*.sh`, `test-*.sh`, `*.test.sh` or `*_test.sh` file (kind added by E0.2: the first three kinds missed it). UI-smoke rows are already inventoried in
`docs/testing/ui-smoke-inventory.md` and are not re-counted here. E0.2 may add a kind this definition misses; if
it does, it names the kind, its count and its command, and this file is corrected in the same commit.

| Unit kind | Baseline | Command |
|---|---|---|
| Rust files with a test attribute | 1,041 | `git grep -l -E '#\[(tokio::)?test\]' -- '*.rs' \| awk 'END{print NR}'` |
| … of those, in `tests/` folders | 619 of 1,041 | the same list, then `awk '/(^\|\/)tests?\//' \| awk 'END{print NR}'` |
| … of those, outside `tests/` folders | 422 of 1,041 | `git grep -l -E '#\[test\]' -- '*.rs' \| awk '!/(^\|\/)tests?\//' \| awk 'END{print NR}'` |
| Frontend test files | 232 | `git ls-files \| awk '/\.test\.(ts\|tsx\|mjs\|js)$/' \| awk 'END{print NR}'` |
| Python test files | 76 | `git ls-files \| awk -F/ '$NF ~ /^test_.*\.py$\|_test\.py$/' \| awk 'END{print NR}'` |
| Shell test files (added by E0.2) | 15 | `git ls-files \| awk -F/ '$NF ~ /^test[_-].*\.sh$\|\.test\.sh$\|_test\.sh$/' \| awk 'END{print NR}'` |
| **Planning total** | **1,364** (1,041 + 232 + 76 + 15; was 1,349 before E0.2 added shell) | `python3 scripts/test_inventory.py census \| awk 'END{print NR}'` |
| `#[test]` attributes (single tests, Rust) | 10,120 | `git grep -h -E '#\[test\]' -- '*.rs' \| awk 'END{print NR}'` |
| Root-crate test programs | 292 | `ls tests/*.rs \| awk 'END{print NR}'` |

The intake's "689 test files" counts files of five extensions under `tests/` folders only
(`intake.md` item 3). It is kept as the intake's own acceptance figure and is not the population of Epic 3.

**Per-unit tuple** (one inventory row): `path` · `kind` · `purpose (by function)` · `verdict` (KEEP, MERGE, SLOW,
DELETE) · `evidence` · `tier` (default, slow) · `run cost` (seconds, with the command) · `new path` (if renamed).

## §2 Names that carry a package (Epics 3 and 4)

| Figure | Baseline | Command |
|---|---|---|
| SD-named files in `tests/` folders | 309 of 689 | `git ls-files \| awk '!/^archived-tests\// && /(^\|\/)tests?\// && /\.(rs\|py\|ts\|tsx\|mjs)$/' \| awk -F/ 'tolower($NF) ~ /(^\|[_-])sd[0-9]+/' \| awk 'END{print NR}'` (E3.4 correction: `!/^archived-tests\//` added — the 4 archived files keep their names by `decisions.md §16`; before E3.3 the folder did not exist, so the baseline is unchanged) |
| SD-named source files outside `tests/` folders | 11 | `git ls-files \| awk '!/(^\|\/)tests?\// && /\.(rs\|py\|ts\|tsx\|mjs)$/' \| awk -F/ 'tolower($NF) ~ /(^\|[_-])sd[0-9]+/' \| awk 'END{print NR}'` |
| Rust functions with `sd<n>_` in the name | 19 | `git grep -h -i -E '^\s*(pub )?(async )?fn [a-z0-9_]*sd[0-9]+_' -- '*.rs' \| awk 'END{print NR}'` |
| Non-doc files holding `sd<n>_` or `sd<n>-` | 1,053 | `git grep -l -i -E 'sd[0-9]+[_-]' -- ':!docs' ':!*.md' \| awk 'END{print NR}'` |
| Source files holding `SD-<n>` (comments included) | 1,764 | `git grep -l -E 'SD-[0-9]+' -- '*.rs' '*.ts' '*.tsx' '*.py' '*.sh' '*.mjs' '*.yml' \| awk 'END{print NR}'` |
| Non-doc files holding a `docs/release/` path | 281 | `git grep -l -E 'docs/release/' -- ':!docs' ':!*.md' \| awk 'END{print NR}'` |

**These six figures are not the guard's count.** They include comments, which are allowed. The guard's count —
package names and paths in code **outside comments**, and in names — does not exist yet. E0.3 builds the guard and
writes the first real figure, by class, to `artifacts/epic_0/guard-baseline.json`. Until then the size of Epic 4
is not known; E0.4 sizes it.

## §3 Package folders (Epic 4)

| Figure | Baseline | Command |
|---|---|---|
| `SD-*` folders under `docs/release/` | 34 | `ls -d docs/release/S[D]-* \| awk 'END{print NR}'` |
| Numbers used by two folders | 1 (number 43) | `ls docs/release \| awk '/^SD-/' \| awk -F- '{print $2}' \| sort -n \| uniq -c \| awk '$1>1'` |
| Doc files that link `docs/release/` | 2,069 | `git grep -l 'docs/release/' -- docs \| awk 'END{print NR}'` |

## §4 Time (Epics 0 and 1)

| Figure | Baseline | Source |
|---|---|---|
| Local root suite | 8,423 s | SD-43 `artifacts/epic_7/E7.2_cycle_receipt.md` |
| Local desktop suite | 6,808 s | the same receipt |
| CI root suite step | 2,290 s | `gh api repos/{owner}/{repo}/actions/runs/46324317256/jobs`, step "Run core crate tests" |
| CI desktop suite step | 1,662 s | the same call, step "Run desktop shell tests" |
| Build parallelism | 6 of 24 CPUs | `awk '/^jobs/' .cargo/config.toml`; `nproc` |

The local and CI figures come from different commands on different machines. They show that a gap exists; they
do not show its cause. E0.1 produces the baseline that Epic 1 is measured against: the same command, the same
machine, a quiet box, with build, link and run time split.

## §5 What this inventory does not count

- Assertions inside a test, or how good a test is. A verdict is a judgment with evidence, not a count.
- UI-smoke rows (inventoried elsewhere).
- Tests in the pinned PCGen oracle checkout (not this repo).
- Doc tests as units; they run in the suite and E1.4 keeps them running.
