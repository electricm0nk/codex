# Pull request: system/5e-rules-book into develop

Title: System lanes: the fifth edition rules book, as shipped (ruling 2026-12-27, option A)

Not opened by the lane; this is the text for it. Open it after pull request 466 (`system/more-books`) is merged:
this branch was cut from that branch and holds its commits until then.

## What it adds

One parked book: 5e_system_reference_document_5_0, written by the lane tool as PCGen ships it.

- Records: 3172 (`find data/pcgen-systems/5e/corpus/5e_system_reference_document_5_0 -mindepth 2 -name '*.json' | wc -l`).
- Files: 3174 (`find data/pcgen-systems/5e/corpus/5e_system_reference_document_5_0 -type f | wc -l`).
- Longest path: 147 characters (`find data/pcgen-systems/5e/corpus/5e_system_reference_document_5_0 -type f | awk '{print length($0)}' | sort -rn | head -1`).
- Made by `python3 scripts/book_lane.py run --id 5e_system_reference_document_5_0 --pcgen-path
  5e/wizards_of_the_coast/srd5/_system_reference_document_5.0.pcc` at the pinned PCGen 7f818006e3.

The operator ruled on 2026-12-27 (option A): the book comes in with two guarded words as shipped. They are ordinary
words of the rules (guard hashes 8d239f1b and b751bfb6), no product or company name. The exact files that hold them
are allowed by the SHA-256 of their path in `scripts/name_term_allowed_path_hashes.txt`, under a comment line with
the ruling. That is 24 new allow entries
(`awk '/^#.*2026-12-27/{f=1;next} /^#/{f=0} f' scripts/name_term_allowed_path_hashes.txt | wc -l`); 22 of these
files also hold the word in their name. No folder rule, no pattern. The guard's code and its hash list are unchanged.
The file now holds 102 entries (`grep -c -v '^#' scripts/name_term_allowed_path_hashes.txt`).

The helper book 5e_universal_rules (already in) takes its licence from this book. Its `LICENSE.json` `licence_from`
names 5e_system_reference_document_5_0, which is now in the repo
(`python3 -c "import json;print(json.load(open('data/pcgen-systems/5e/corpus/5e_universal_rules/LICENSE.json'))['licence_from']['book'])"`).

Docs: README (open question 1 moved to the decided rulings; totals), `5e-status.md` made again,
`more-books-left-out.tsv` (the book marked written, reason `-`), the lane's progress file.

## Files

`git diff --stat origin/system/more-books...HEAD | tail -1` (until pull request 466 is merged; then
`origin/develop...HEAD`): the book's 3174 files, the allow file, and five docs under `docs/stc/system-lanes/`.
No other parked book changes (`git diff --name-only origin/system/more-books...HEAD -- data/pcgen-systems | awk -F/ '{print $5}' | sort -u`:
one id). Nothing under `data/corpus`, `apps`, `.github`, `crates`, `Cargo.toml` or `Cargo.lock`
(`git diff --stat origin/system/more-books...HEAD -- data/corpus apps .github Cargo.toml Cargo.lock crates`: empty).

## Checks

- Name guard over this lane's work: `git diff origin/system/more-books...HEAD | python3 scripts/name_term_guard.py
  --scan-stdin --token-shapes`: exit 0, 0 hits.
- Name guard over the whole branch: `git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin
  --token-shapes` with `origin/develop` at 1c8e757dc9: exit 0, 0 hits.
- Book gate: `python3 scripts/book_lane.py gate --id 5e_system_reference_document_5_0`: exit 0, 0 hits.
- Lane check: `python3 scripts/book_lane.py check --id 5e_system_reference_document_5_0` (with `book_lane_data` on
  PATH): yellow, exit 0, 14 todo lines; every unit written or named.
- Status: `python3 scripts/system_lane_status.py 5e --branch system/5e-rules-book`: folders on branch 2, left out 0,
  check yellow 2, check red 0, records 3347.
- Package name guard: `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`:
  PASS, baseline unchanged.
- Test inventory: `python3 scripts/test_inventory.py check`: ok, 1457 units = 1457 rows.
- No path over 200 characters under `data/pcgen-systems` (`find data/pcgen-systems -type f | awk 'length($0)>200' | wc -l`: 0).
- Unit tests (rule 10: only the guard and the lane tests), with the pinned PCGen data tree checked out:
  `python3 -m pytest -q scripts/tests/<file>.py`: test_name_term_guard 24 passed; test_book_lane 25 passed;
  test_system_lane 139 passed, 3 skipped; test_system_lane_no_protected_names 3 passed; test_system_lane_trial
  2 passed.

## What was not checked

- The Rust workspace tests, the slow tier, the typecheck and the frontend tests were not run locally. No code
  changed; the pull request check runs them.
- The 14 todo lines of the book were not worked (`python3 scripts/book_lane.py check --id
  5e_system_reference_document_5_0`); they are the lane tool's own todo list in `book.json`.
- The guard does not read the added lines of a file whose path is allowed. Before the 24 paths were allowed
  (`awk '/^#.*2026-12-27/{f=1;next} /^#/{f=0} f' scripts/name_term_allowed_path_hashes.txt | wc -l`), the
  guard over the book's diff found only the two ruled hashes (8d239f1b 99 hits, b751bfb6 2, no other; command
  and output in `docs/stc/system-lanes/5e-rules-book-progress.md` Q2); a later
  change to those files is not scanned.
