# Fix lane 5: darwins_world_2

Parked branch `system/darwins_world_2` (no pull request, no merge). Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1
--oneline`). Progress of the lane: `docs/stc/system-lanes/fix5-progress.md` on `system/modern`. No name that PCGen
flags is written here.

## Counts

- Books on the branch: 2 (`git ls-tree --name-only origin/system/darwins_world_2 data/corpus/ | grep -c '/darwins_world_2_'`).
- Held: 0; records: 1336 (`grep '^Totals' docs/stc/system-lanes/darwins_world_2-status.md`, made by
  `python3 scripts/system_lane_status.py darwins_world_2`).
- Of the held, for a private repo: 0 (`awk -F'\t' 'NR>3' docs/stc/system-lanes/darwins_world_2-private-repo.tsv | wc -l`).

## What changed

F5: LICENSE.json of the 2 books. F6 c: 163 rows of the race abilities file (152 Starting Occupation, 11 Background) filed as ability.

The tool files (`scripts/`, `crates/`, `docs/testing/`) are those of `system/modern` after F1-F7, one commit
(`git rev-parse origin/system/darwins_world_2:scripts` is the same on all 11 branches). Unit tests of the changed files:
`python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py scripts/tests/test_book_lane.py
scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
scripts/tests/test_system_lane_no_protected_names.py scripts/tests/test_pi_scrub.py -q`: 175 passed, 2 skipped (the 2
pass with `book_lane_data` on PATH); `cargo test --locked -p codex-ingest --bin book_lane_data`: 2 passed.

## Still open

Nothing for this branch.
