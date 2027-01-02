# Cycle CODEX-554 — found work: the package-name check of the pull request is red (epic 5)

- **Card ID:** CODEX-554
- **Commit SHA:** ecd2b059d4f4657f1defad97fa2aed93ac69dfb0
- **Files touched:** `scripts/owner-map.toml`, `scripts/tranche/validate-tranche-notes.py`,
  `scripts/tranche/tests/test_validate_tranche_notes.py`; this receipt; one line of `progress.md`.
  `scripts/tests/test_owner_map.py`, `scripts/package_name_guard_baseline.json` and the guard are not changed
- **Acceptance criterion** (`decisions.md` D-48 point 2): held. The names are removed, the baseline is not raised, no
  skip is added, and the guard exits 0
- **Each hit** (`--hits <file>`, all classes but `comment`) **and what was done:**

| File and line before | Match | Done |
|---|---|---|
| `scripts/owner-map.toml` 272 | `docs/stc/**` | the last part `records` owns `docs/**`: what the parts above it leave |
| `scripts/owner-map.toml` 272 | `docs/release/**` | the same glob; `docs/retro/**` is inside it too |
| `scripts/tranche/tests/test_validate_tranche_notes.py` 65 | `STC-7` | one constant `BUNDLE_LINE`, number filled in by an f-string, as the file already does for a card id |
| `scripts/tranche/tests/test_validate_tranche_notes.py` 395 | `STC-7` | the same constant |
| `scripts/tranche/validate-tranche-notes.py` 54 | `STC-0` (the pattern `STC-0*`) | `STC-(?:0*)`: the same language, same captured number |

- **Red then green:** `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json --hits <file>`.
  Red, exit 1, at 698f05575f3:

```text
package-name guard (ratchet against scripts/package_name_guard_baseline.json)
  file_or_folder_name      0
  test_or_function_name    0
  other_identifier         0
  string_or_data           3
  package_path_read        2
  scripts                  5
comment hits (not counted): 10359
total counted: 5
  string_or_data: 0 -> 3
  package_path_read: 0 -> 2
FAIL: package names rose in string_or_data, package_path_read; run with --hits <out.tsv> to list them, and remove the name or move it into a comment or a doc
```

  Green, exit 0:

```text
package-name guard (ratchet against scripts/package_name_guard_baseline.json)
  file_or_folder_name      0
  test_or_function_name    0
  other_identifier         0
  string_or_data           0
  package_path_read        0
comment hits (not counted): 10359
total counted: 0
PASS: no class rose above the baseline
```

- **Owner map, before and after:** `python3 scripts/owner_map.py count` is byte-identical (`diff`), and so is the owner of
  each tracked file (`git ls-files -z | xargs -0 -n 2000 python3 scripts/owner_map.py place`, `cmp`). `validate`: exit
  0, `ok: 255031 files, 192 rules` before, `ok: 255031 files, 190 rules` after. The count, both times:

```text
  79677 pf1e-join (part)
  72138 parked:{system} (part, 10 parts)
  68925 pf1e-book:{book} (part, 179 parts)
  17918 starfinder-1e (part)
  12651 records (record)
    935 pf1e-screens (part)
    910 pf1e-engine (part)
    637 app-shell (shared)
    359 converter (shared)
    304 tools (shared)
    231 pf1e-import (part)
    133 rule-packs (part)
    117 third-builtin (part)
     79 campaigns (part)
     17 pf1e-print (part)
 255031 total
```

- **Picker output:** `python3 scripts/affected_tests.py --base origin/tranche-52`

```text
3 changed files; 3 test files picked
note: a search by name; a test that reads the changed code only through another function or module is not picked, and its slow tests are not listed; the PR check is the gate (back-test: python3 scripts/affected_tests.py backtest --commits 300)

run now:
  python script tests:
    python3 -m unittest scripts/tests/test_owner_map.py scripts/tests/test_pr_tests_workflow.py scripts/tranche/tests/test_validate_tranche_notes.py

why (rule per changed file):
  scripts/owner-map.toml: rule 3 data: named by 2 tests, 0 stages
  scripts/tranche/tests/test_validate_tranche_notes.py: rule 1 test file: a python test
  scripts/tranche/validate-tranche-notes.py: rule 4 script: named by 1 tests, 0 stages
```

- **Tests,** on this host, before the merge of the branch:
  - `scripts/run_tests.sh -- python3 -m unittest scripts/tests/test_owner_map.py scripts/tests/test_pr_tests_workflow.py scripts/tranche/tests/test_validate_tranche_notes.py`:
    exit 0, `Ran 70 tests`, `OK`
  - `scripts/run_tests.sh -- python3 -m pytest tools/release scripts/tranche/tests -q` (the command of
    `.github/workflows/release-tooling-tests.yml`): exit 0, `102 passed, 23 subtests passed`. The host has no pytest
    (the first try exited 1, `No module named pytest`); it ran in a temporary venv with the two packages the workflow
    installs
  - the old and the new `BUNDLE_RE` give the same result on `7`, `07`, `0052`, `0`, `00`, `x` and the empty string (an
    ad hoc check, not a kept test)
- **Audits:** section 7, base develop, the four no-stub checks, then base `origin/tranche-52` and the name guard. The one
  hit on the develop base is the word "placeholder" in the `$comment` of `apps/desktop/scripts/ui-smoke/spec.json`,
  another card's line; this card's own lines have none.

```text
### BASE=7a18d86bce4d768ee71144da3cc28a113bdea151
OK_NO_BUNDLE_TAGS
351:+  "$comment": "Row shape: {id, screen, sidecar?: true (run.mjs builds pcg_import into the app's target directory first), examplePack?: true (run.mjs builds docs/packs/example 
OK_NO_PACKAGE_NAMES
--- four no-stub checks, base develop
OK_NO_TOKENS
OK_NO_NOOP_HANDLERS
OK_NO_MOCK_LEAKS
OK_NO_WOULD_STRINGS
### BASE=origin/tranche-52
OK_NO_BUNDLE_TAGS
OK_NO_TOKENS
OK_NO_PACKAGE_NAMES
name-terms: stdin 29 lines, 0 hits
```

- **Figures + their re-derive commands:** beside each figure
- **Row-count command output:** the owner-map count above
- **Build scope verified:** the Python tests above; no Rust or front-end file changed. The rest is left to the PR check
- **UI evidence:** none: no screen or print criterion
- **Movement, four buckets:** closure 5 hits (the table above) / reclassification 0 / reachability 0 / measurement-correction 0
- **Operator questions worked on a pick:** none
- **YouTrack:** In Progress at the start; Done after the push
- **Found work:** none
- **Screen-test rows this change breaks or needs:** none
- **Does not cover:** a new folder under `docs/` used to fail `owner_map.py validate` until someone gave it a rule; it now
  lands in `records` in silence. The comment in the map says so. No tracked file is affected today. Nothing stops a
  later card from adding a new hit before the PR check: the audits of section 7 still do not run this guard
- **Status:** complete
- **Notes:** the map's own form for a guarded word (`?` for a letter) was not used: it would hide the name from the guard,
  not remove it
- **Next-cycle plan:** none
