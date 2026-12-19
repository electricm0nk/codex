# CODEX-189 cycle receipt

- **Card ID:** CODEX-189
- **Status:** complete
- **Objective:** four stale script unit modules red on tranche-48.
- **Files changed:** `scripts/classify_race_trait_rows.py`, `scripts/race_trait_ceiling.py` (roster path moved to `crates/codex-ingest/src/bin/ingest_race_traits.rs`; both silently returned an empty roster before), `scripts/tests/test_classify_race_trait_rows.py` (same path), `scripts/tests/test_fast_linker.py` (ignores steps guarded by `runner.os == 'Linux'` on non-Linux matrix jobs), `scripts/ingest_race_trait_generic.py` (`remediate` keeps fields later passes added, keeps the shipped wiring stamp, never undoes a shipped PI redaction).
- **Causes:** (1) moved file, fixed in the reader and the test. (2) `test_equipment_name_census` already green on origin/tranche-48 (fixed by CODEX-177); proof: `python3 -m unittest scripts/tests/test_equipment_name_census.py` -> `Ran 10 tests ... OK`. (3) `pack-tests` is one matrix job whose Linux-only install step contains `mold`; the test now excludes Linux-guarded steps. (4) the dry run disagreed with the corpus on wiring class (CODEX-170 restamp), on `member_types` fields, and would have un-redacted `bestiary_5/race_trait_generic/deep_one_hybrid_slow.json`.
- **Figures:** `python3 scripts/ingest_race_trait_generic.py --remediate --dry-run --out <f>` then `jq '{scanned,changed}' <f>`: before `scanned 2639, changed 1600` (CODEX-170's figure); after `changed 0` of 2639. No corpus or sheet_rules data regenerated (converter not changed).
- **Tests:** `python3 -m unittest scripts.tests.test_race_trait_remediation scripts.tests.test_classify_race_trait_rows scripts.tests.test_fast_linker scripts.tests.test_equipment_name_census scripts.tests.test_ingest_race_trait_generic` -> `Ran 33 tests ... OK`. Picker (`python3 scripts/affected_tests.py --base origin/tranche-48`): 5 changed files, 6 test files, no stage.
- **Build scope:** script unit set only (python), run locally on the worktree; head recorded in `git log --grep "found CODEX-189"`.
- **Audits:** bundle-tag leaks, no-stub (case-insensitive), name guard (`0 hits`, exit 0) all print nothing on the diff. No PI/data/PDF change.
- **YouTrack:** Done after this commit; see card comments.
- **Found cards:** none.
- **Does not cover:** the real-data remediation proof reads only `data/corpus` as checked out here; no workflow runs the whole script unit set, so other stale modules, if any, are not shown (full set: `python3 -m unittest scripts/tests/test_*.py` -> `Ran 1453 tests, OK (skipped=15)`). Test 3 treats only the literal guard `runner.os == 'Linux'` as Linux-only.
