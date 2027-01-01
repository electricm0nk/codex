# Fix lane 6: sidewinder

Parked branch `system/sidewinder` (no pull request, no merge). Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1
--oneline`). Progress of the lane: `docs/stc/system-lanes/fix6-progress.md` on `system/modern`. No name that PCGen
flags is written here.

## Counts

- Books on the branch: 2 (`git ls-tree --name-only origin/system/sidewinder data/corpus/ | grep -c '/sidewinder_'`).
- Held: 0; records: 919 (`grep '^Totals' docs/stc/system-lanes/sidewinder-status.md`, made by
  `python3 scripts/system_lane_status.py sidewinder` with `book_lane_data` on PATH).
- Of the held, for a private repo: 0 (`awk -F'\t' 'NR>3' docs/stc/system-lanes/sidewinder-private-repo.tsv | wc -l`).

## What changed

- G2: LICENSE.json of the 2 books written again (only that file): product_identity_source names the row flags; section_15 holds the .pcc COPYRIGHT lines and then the Section 15 entries of the book folder's OGL text file the .pcc lacks (2 books gain lines).
- G3: no record changed.

The tool files (`scripts/`, `crates/`, `docs/testing/`) are those of `system/modern` after G1-G3, one commit
(`git rev-parse origin/system/<S>:scripts` is the same on all 11 branches). Unit tests of the changed files:
`python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py scripts/tests/test_book_lane.py
scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
scripts/tests/test_system_lane_no_protected_names.py scripts/tests/test_pi_scrub.py -q` (with `book_lane_data` on
PATH): 185 passed; `python3 scripts/test_inventory.py check`: ok. No Rust file changed.

## Limits

- G1: a plural is `s` or `es` after a flagged name of 3 letters or more; an irregular plural (`-ves`, `-ies` from
  `-y`) is not matched.
- G2: Section 15 entries of a text file wrapped with no closing mark between them are carried as one element (the
  text is whole, the split coarser).

## Still open

Nothing for this branch.
