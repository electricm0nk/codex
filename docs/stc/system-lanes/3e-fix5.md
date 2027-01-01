# Fix lane 5: 3e

Parked branch `system/3e` (no pull request, no merge). Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1
--oneline`). Progress of the lane: `docs/stc/system-lanes/fix5-progress.md` on `system/modern`. No name that PCGen
flags is written here.

## Counts

- Books on the branch: 64 (`git ls-tree --name-only origin/system/3e data/corpus/ | grep -c '/3e_'`).
- Held: 16; records: 18381 (`grep '^Totals' docs/stc/system-lanes/3e-status.md`, made by
  `python3 scripts/system_lane_status.py 3e`).
- Of the held, for a private repo: 9 (`awk -F'\t' 'NR>3' docs/stc/system-lanes/3e-private-repo.tsv | wc -l`).

## What changed

F1 b: 3e_montecookweb off (a permission mail in its folder), on the private-repo list. F2: glued flagged names hidden in 3e_against_the_shadow, 3e_codexarcanis, 3e_mythicraces. F3: 3e_codexarcanis 4 records, 3e_mythicraces 1, 3e_pathshadow book.json. F5: LICENSE.json of the 64 books. F6 b: 577 feats-file rows filed as ability (3e_pathshadow 488, of which 31 exact twins of a class feature record are dropped; 3e_starfarershb 42, 3e_midnight 38, 3e_mythicraces 5, 3e_cityworks 4). F6 a: no change (the 2 MONSTERCLASS rows without CR carry FAVCLASS: player races). F7: the receipt's open question corrected.

The tool files (`scripts/`, `crates/`, `docs/testing/`) are those of `system/modern` after F1-F7, one commit
(`git rev-parse origin/system/3e:scripts` is the same on all 11 branches). Unit tests of the changed files:
`python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py scripts/tests/test_book_lane.py
scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
scripts/tests/test_system_lane_no_protected_names.py scripts/tests/test_pi_scrub.py -q`: 175 passed, 2 skipped (the 2
pass with `book_lane_data` on PATH); `cargo test --locked -p codex-ingest --bin book_lane_data`: 2 passed.

## Still open

Operator: the books held only as pi_review for a rules-word flagged name (3e_dragons, 3e_evil). A 3-letter flagged name in prose (not in a formula word) is not looked for inside a longer word (F2 scope).
