# Archived tests

Tests whose job is done, moved here instead of deleted (operator, 2026-12-01; STC-44 `decisions.md §16`).
Each file sits at `archived-tests/<its original path>`, unchanged. `INVENTORY.tsv` has one row per file:
where it lived, what it checked, why it was archived, what still covers the behaviour, the date and the
commit that moved it.

Nothing reads this folder: no cargo workspace, frontend runner, Python test run, test census
(`scripts/test_inventory.py`) or package-name guard (`scripts/package_name_guard.py`). Pruning it is a
later decision (planned deferral DEF-4).
