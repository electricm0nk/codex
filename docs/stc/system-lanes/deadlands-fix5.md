# Fix lane 5: deadlands

Parked branch `system/deadlands` (no pull request, no merge). Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1
--oneline`). Progress of the lane: `docs/stc/system-lanes/fix5-progress.md` on `system/modern`. No name that PCGen
flags is written here.

## Counts

- Books on the branch: 5 (`git ls-tree --name-only origin/system/deadlands data/corpus/ | grep -c '/deadlands_'`).
- Held: 0; records: 1713 (`grep '^Totals' docs/stc/system-lanes/deadlands-status.md`, made by
  `python3 scripts/system_lane_status.py deadlands`).
- Of the held, for a private repo: 0 (`awk -F'\t' 'NR>3' docs/stc/system-lanes/deadlands-private-repo.tsv | wc -l`).

## What changed

F5: LICENSE.json of the 5 books. F6 b: 4 feats-file rows of deadlands_wayhuckster filed as ability.

The tool files (`scripts/`, `crates/`, `docs/testing/`) are those of `system/modern` after F1-F7, one commit
(`git rev-parse origin/system/deadlands:scripts` is the same on all 11 branches). Unit tests of the changed files:
`python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py scripts/tests/test_book_lane.py
scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
scripts/tests/test_system_lane_no_protected_names.py scripts/tests/test_pi_scrub.py -q`: 175 passed, 2 skipped (the 2
pass with `book_lane_data` on PATH); `cargo test --locked -p codex-ingest --bin book_lane_data`: 2 passed.

## Still open

Nothing for this branch.
