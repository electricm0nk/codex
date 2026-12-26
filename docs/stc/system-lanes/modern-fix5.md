# Fix lane 5: modern

Parked branch `system/modern` (no pull request, no merge). Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1
--oneline`). Progress of the lane: `docs/stc/system-lanes/fix5-progress.md` on `system/modern`. No name that PCGen
flags is written here.

## Counts

- Books on the branch: 42 (`git ls-tree --name-only origin/system/modern data/corpus/ | grep -c '/modern_'`).
- Held: 10; records: 12104 (`grep '^Totals' docs/stc/system-lanes/modern-status.md`, made by
  `python3 scripts/system_lane_status.py modern`).
- Of the held, for a private repo: 10 (`awk -F'\t' 'NR>3' docs/stc/system-lanes/modern-private-repo.tsv | wc -l`).

## What changed

F1 a: modern_bnc off (its INFOTEXT requires a book that needs a private-deal book), on the private-repo list. F5: LICENSE.json of the 42 books. F6 b: 100 rows of feats files filed as ability (modern_futuremutations 72, modern_arcanabasics 23, modern_covert_hero 5). Tools F1-F7 made here.

The tool files (`scripts/`, `crates/`, `docs/testing/`) are those of `system/modern` after F1-F7, one commit
(`git rev-parse origin/system/modern:scripts` is the same on all 11 branches). Unit tests of the changed files:
`python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py scripts/tests/test_book_lane.py
scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
scripts/tests/test_system_lane_no_protected_names.py scripts/tests/test_pi_scrub.py -q`: 175 passed, 2 skipped (the 2
pass with `book_lane_data` on PATH); `cargo test --locked -p codex-ingest --bin book_lane_data`: 2 passed.

## Still open

Nothing for this branch.
