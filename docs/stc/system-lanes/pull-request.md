# Pull request: `system/all` into `develop`

Title: Park the system books of the pinned oracle data, with the system lane tools

## What it adds

- The books of 8 game systems as parked records, one folder per book at `data/pcgen-systems/<S>/corpus/<id>/`.
  `<S>` is the system's folder id in the pinned oracle data (`scripts/pcgen-oracle-pin.env`).
- 192 book folders, 63,219 files, 62,835 records. By system (folders:
  `git ls-tree -d --name-only HEAD data/pcgen-systems/<S>/corpus/ | wc -l`; files:
  `git ls-tree -r --name-only HEAD -- data/pcgen-systems/<S>/corpus | wc -l`; records: the `records` total of
  `grep '^Totals' docs/stc/system-lanes/<S>-status.md`):

  | system | book folders | files | records |
  |---|---|---|---|
  | `35e` | 75 | 26082 | 25932 |
  | `3e` | 64 | 18509 | 18381 |
  | `modern` | 42 | 12188 | 12104 |
  | `deadlands` | 5 | 1723 | 1713 |
  | `darwins_world_2` | 2 | 1340 | 1336 |
  | `sidewinder` | 2 | 923 | 919 |
  | `gaslight` | 1 | 1909 | 1907 |
  | `sagaborn_rpg` | 1 | 545 | 543 |

  Three more systems have no book here: `spycraft`, `5e` and `fantasy_craft` (every book held; see the questions).
- The receipts of the 11 system lanes in `docs/stc/system-lanes/` (76 files with this one: `git ls-files docs/stc/system-lanes | wc -l`),
  with a `README.md` that says what the folder is.

## What it does not do

- No rules engine reads these records. The engine covers two other game systems only.
- They are not in any build. The app lists and bundles `data/corpus` only. Nothing in `apps`, `crates`, `.github`
  or `scripts/verify.sh` names the new folder: `git grep -n pcgen-systems -- apps crates .github scripts/verify.sh`
  prints nothing.
- The app does not list them.

## Tool files changed

21 files outside the data and the receipts
(`git diff --name-status origin/develop...HEAD -- . ':!data/pcgen-systems' ':!docs/stc/system-lanes'`):

- New: `scripts/system_lane.py`, `scripts/system_lane_status.py`, `scripts/system_lane_trial.py`,
  `scripts/system_records.py`, `scripts/derive_single_value_tokens.py`, `scripts/single_value_tokens.tsv`,
  `scripts/name_term_allowed_path_hashes.txt`, and the tests `scripts/tests/test_system_lane.py`,
  `scripts/tests/test_system_lane_no_protected_names.py`, `scripts/tests/test_system_lane_trial.py`,
  `scripts/tests/test_system_records.py`.
- Changed: `scripts/book_lane.py`, `scripts/book_inventory_producer.py`, `scripts/name_term_guard.py`,
  `scripts/tests/test_book_lane.py`, `scripts/tests/test_name_term_guard.py`,
  `crates/codex-ingest/src/bin/book_lane_data.rs`, `crates/codex-ingest/tests/book_lane_data_writes_only_its_folder.rs`,
  `docs/testing/test-inventory.tsv`, `docs/testing/test-inventory.md`, `docs/retro/events/codex.jsonl`.
- The name guard reads a list of exact path hashes of 78 parked files
  (`grep -c -v '^#' scripts/name_term_allowed_path_hashes.txt`). This is the operator ruling of 2026-12-26: those
  files keep the words the source data ships. The guard stays on for every other file.
- A system book's record path is now at most 200 characters (`book_lane.MAX_REPO_PATH`). One parked file was
  renamed to fit. The longest path of the branch is 240, the same as develop
  (`git ls-tree -r --name-only HEAD | awk '{print length($0)}' | sort -rn | head -1`).
- The status files no longer write a name the source data flags. Such a name is written as
  `[redacted PI <8 hex>]`.

## Checks run

All on this branch, with the pinned oracle checkout. Details and heads in `fix7-progress.md` G1 to G5.

- `git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`: exit 0, 0 hits.
- The same guard over each commit, as the pre-push hook runs it: 0 commits refused. Over the commit messages: 0 hits.
- `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: exit 0.
- `python3 scripts/test_inventory.py check`: `ok: 1457 units = 1457 inventory rows`.
- The 12 Python test files that `scripts/affected_tests.py` picks for the non-data files: 288 tests, OK.
- The six lane unit files: 182 passed.
- `cargo test -p codex-ingest --bin book_lane_data`: 2 passed. `cargo test -p codex-ingest --test
  book_lane_data_writes_only_its_folder`: 2 passed. `cargo check -p codex-ingest`: exit 0.
- `scripts/verify.sh --local --only` the stages `name-terms`, `test-inventory`, `package-name-guard`,
  `package-name-guard-selftest`, `doc-links-selftest` and `doc-links`: each PASS.
- The lane's name check over every file of `docs/stc/system-lanes/`: 0 hits.
- Not run here: the full suite, the slow tier and the release check. The PR check runs them.

## Size

- 63,315 files changed (`git diff --name-only origin/develop...HEAD | wc -l`): 63,305 added and 10 changed
  (`git diff --name-status origin/develop...HEAD | awk '{print $1}' | sort | uniq -c`).
- The parked data is 100,469,643 bytes in 63,219 files
  (`git ls-tree -r -l HEAD -- data/pcgen-systems | awk '{s+=$4; n++} END{print n, s}'`).
- The receipts are 358,417 bytes (`git ls-tree -r -l HEAD -- docs/stc/system-lanes | awk '{s+=$4} END{print s}'`,
  measured before this file was added).

## Open operator questions

The four questions of `README.md` §"Open operator questions", unchanged:

1. The licence of the `5e` `universal_rules` book. It and the book that needs it stay held.
2. 16 books held only for a `pi_review`.
3. The 70 books with a private deal, listed in the `<S>-private-repo.tsv` files. Where do they go?
4. The 'by permission' sentence of one `35e` book. Is it a private deal, or the ordinary licence statement?

## Known small defects

1. Two `3e` elf player races are filed as monsters, in `monster_generic/` instead of `race_generic/`.
2. One Section 15 entry of the licence text file is missing from `LICENSE.json` in two `35e` books.

Both are in `README.md` §"Two small defects left", with the commands that find them.
