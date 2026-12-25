# Tool fix: by-hand pins moved from the tests' own failures

Branch `stc50/fix-auto-pins` from `origin/tranche-50` at bd00293914. Files: `scripts/pins_from_tests.py` (new),
`scripts/book_counts.py` (flag `--pins-from-tests`, 6 lines added: `git diff --stat bd00293914 -- scripts/book_counts.py`), `scripts/tests/test_pins_from_tests.py` and
`scripts/tests/fixtures/pins_from_tests/*.txt` (new), `docs/testing/test-inventory.tsv` and `.md` (one row).

## What it does

`python3 scripts/book_counts.py --pins-from-tests` (or `python3 scripts/pins_from_tests.py [--row NAME ...]`) runs
each row of `ROWS` in `scripts/pins_from_tests.py` through `scripts/run_tests.sh` and reads the output:

- **pin** rows (codex `rules_core` pins, codex-ingest lib pins, codex-ingest test pins, desktop catalog pins, market
  counts): for each `panicked at <file>:<line>:<col>` with `left:` / `right:`, the pin moves only when the file is one
  the row names, the place holds an `assert_eq!`, both sides are integers or integer tuples, and exactly one side is
  a code literal in that assert. The literal moves, and the same number in the assert's message string; `//` history
  comments inside the call stay. The run repeats (at most 6) until green or nothing moves, because a test stops at
  its first failing assert. The codex row runs `scripts/census_prestige_class_entry_requirements.py` first and prints
  whether its fixture changed.
- **digest** row: the golden digest test prints each moved transcript as `"<sha256>  <id>"`; that id's line in
  `golden_digests.txt` is replaced. An id that is not in the file exactly once is refused.
- **writer** rows (`RULES_SCHEMA_OUT`, `CODEX_WRITE_F4C_WIRE=1`): run with the variable set, here and not on a guest
  (`RUN_TESTS_GUESTS=` empty), print the files that changed, then run again without it. The market test rewrites its
  fixtures on every run, so its row also runs here.
- **judgment** rows (reviewed book collisions, cross-book feat key collisions, corpus trap baseline, price-unknown):
  run once, nothing moves, the failure text is printed last.

Output: each move as `moved <file>:<line> <old> -> <new> | <test>`, one state line per row, then every failure that
did not move with the reason and the text the test printed. Exit 0 when every pin, digest and writer row ends green.

## Decisions (made without the operator)

1. A new module, not more code in `book_counts.py`: another agent changes join tools at the same time; the shared
   file gets a flag and one import only.
2. A pin moves only when the failing assert holds exactly one side as a code literal. A const-held pin
   (`GAP_ROW_COUNT` in `feat_prereq_tokens.rs`), a sum (`64 + 2 + 1`), a `report.contains("56/60")` check and a list are
   refused and printed: they need a person or another row shape.
3. The message echo moves with the literal (`"census carries 141 class ids"`, `"moved off 183"`): J4's hand edits did
   the same. History comments do not: in `equipment_catalog.rs` the call holds `// 8468 -> 9414` beside the literal 9414.
4. A row may only edit the files it names. This keeps a red test in an unrelated file from being "fixed" by a pin move;
   a real regression in a named file would still move, so the printed list is what a person reads before the commit.
5. The corpus trap baseline is a judgment row: its failure calls a rise "a real regression" and each join counted
   the new findings by book before moving it (J3, J4).
6. Tests were written after the first draft of the module; red was shown by mutation instead (three mutations,
   each caught by a different test; see Tests). The later fix (`move_all`) was test first.
7. The proof is a replay of a real PR check's failures, not a live run: the live run of three rows in a tree at the
   batch 4 join's pre-pin commit `c17271f6b3` waited over 60 minutes for a cargo slot (`run_tests.sh` slot wait on a
   busy host) and was stopped before its build started, to stay in the time box. Its tree was removed.

## Tests

- `cd scripts && python3 -m unittest tests.test_pins_from_tests tests.test_book_counts`: `Ran 18 tests`, OK.
- The replay below found a defect: one run of the desktop crate prints the same failure twice (the module is in the
  `--bin` and in a `tests/` binary, `tests/../src/equipment_catalog.rs`), and the second copy moved the pin back.
  Test first, `test_a_failure_printed_twice_in_one_run_moves_once` (red: `move_all` did not exist), then `move_all`
  moves a place once per run.
- Mutations, each run then reverted: replacing in comments too fails
  `test_a_multi_line_assert_moves_its_literal_and_keeps_its_history_comment`; dropping the file check fails
  `test_a_list_failure_is_never_moved`; counting a literal in a message as a pin fails
  `test_a_value_only_in_the_message_or_behind_a_const_is_not_moved`.
- The three captured failure texts are from PR check run 51335838034 (jobs 158595086348 and 158595086179;
  `gh api repos/electricm0nk/codex/actions/jobs/<id>/logs`, timestamps cut). The digest text and the tuple and
  underscore failures are written in the test from the code that prints them (`golden_tests.rs` `{differing:#?}`),
  not captured.
- `python3 scripts/test_inventory.py check`: `ok: 1449 units = 1449 inventory rows`.
- `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: PASS.

## Proof on real books

Replay, no cargo: the failures of PR check run 51335838034 (J1 fix round 2; the batch 1 books, 4 jobs:
158595086348 root, 158595086191 desktop shell, 158595086179 and 158595086188 desktop slow parts) fed to `parse_failures`
and `move_all`, against the source at b2df1e0723 (the head that check ran), every file of each log allowed. Script:
the scratch `replay2.py` (per job: `git show b2df1e0723:<file>` into a scratch tree, then `P.move_all`), not committed.

- 9 pins moved, 17 failures not moved: 8 duplicates (`moved already in this run`), 7 with no `left`/`right` (the
  collision census, both trap baselines, the wire fixture, and the per-book description list printed 3 times), 2
  list or text values (feat key collisions, level-up options). Counts, on a fresh scratch tree:
  `python3 replay2.py <tree> | awk '{print $1}' | sort | uniq -c` -> `9 MOVED`, `17 NOT`; the reasons by
  `grep NOT | sed 's/.*:[0-9]* //; s/ |.*//' | sort | uniq -c`.
- Every moved line equals the line the human fix (bd00293914) wrote: for each moved file,
  `diff <(git show b2df1e0723:<file>) tree/<file>` prints only the assert lines, and each new line is found in
  `git show bd00293914:<file>` (`grep -cF`). The 9: prestige entry population 75 -> 78, census ids 138 -> 141 (ingest
  test) and 138 -> 141 (desktop `pf1_adapter.rs`, its message `moved off 141` too), offered Equipmods 2086 -> 2105,
  served equipment rows 9414 -> 9775 (twice; the `// 8468 -> 9414` history comment kept), cross-book keys 384 -> 412,
  priced modifier rows 417 -> 424, ArmsArmor 1251 -> 1294.
- Back to PCGen for the census move 138 -> 141: the three batch 1 prestige classes are
  `chronicle_of_the_righteous/cotr_classes.lst:12`, `city_of_strangers/cos_classes.lst:5`,
  `dark_markets/dm_classes.lst:6` under `$PCGEN_CORPUS_ROOT/pathfinder/paizo/campaign_setting/` (each a `CLASS:` line
  with `TYPE:` holding `Prestige`; `grep -n -m1 -E '^CLASS:[^\t]*\t.*TYPE:[^\t]*Prestige' <book>/*classes*.lst`).
  Their `MAXLEVEL:10`, `10`, `6` are the 26 class catalog rows J1 moved by hand (1828 -> 1854), a pin no row here moves.

## How a join uses it

After `book_counts.py --write` (section 5 step 6), in the join tree, with the oracle env set:

1. `python3 scripts/book_counts.py --pins-from-tests`. It moves the pins of the pin rows, the golden digests, the
   schema and the wire fixtures, and the market counts and fixtures; the prestige fixture is re-derived first.
2. Read the printed `moved` lines and `git diff` of the named files. A move you cannot explain from the batch's books
   is a regression: revert that file and treat it as a red test.
3. Work the printed "not moved" list by hand: judgment rows (review both printings, list a price-unknown row with its
   sources, count trap findings by book), and refused pins (a const, a sum, a `contains` check).
4. `--write`'s 13 pins and the per-book rows still move by `book_counts.py --write`; the `BY_HAND` lines it prints
   that no row of `pins_from_tests.py` covers (the ignored desktop and codex slow tests, ui-smoke spec) stay by hand.

## Not covered

- Pins behind a const, a sum, a `contains` string, or a per-book list in custom panic text (`UE: pinned 595, catalog
  says 598`): printed, not moved.
- New feat categories: the desktop feat category test adds `assert_eq!` lines for a new category; no failure names
  them, so nothing writes them.
- Ignored (slow) tests: no row runs `--ignored` (desktop equipment served rows, class chassis and roster pins of J1 fix
  round 2, resolver free-form collisions, skill-bonus feat counts). They stay `BY_HAND` lines.
- Rust char literals holding `"` inside an assert would misread string bounds (none in the named files today).
- The writer rows trust the test's own writer; the diff is printed, not judged.
- No row ran live. The parser and the mover ran on real failures (the replay); the runner (`run_tests.sh` call, the
  exit 75 retry, the rerun loop, the writer rows, the prestige re-derive command, the digest row on a real golden
  failure, the row filters' test names) ran in no test. The first join that uses it is its first live run: read its
  `moved` list against `git diff` before the commit.
- The digest failure text and the tuple and underscore failures are built from the code that prints them, not captured.
- A real regression in a file a row names that fails an integer `assert_eq!` is moved like a batch count; only the
  printed list and the diff stand between it and the commit.
