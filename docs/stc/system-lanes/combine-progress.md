# Combine lane: progress (one line per step)

Start again rule: go on from the first step that is not `done`. Branch `system/all`, every commit new on top of
`origin/develop`; no merge, rebase or cherry-pick of a `system/<S>` branch. Pinned PCGen `7f818006e3`
(`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). No name that PCGen flags is written here.

- C1: done. `system/all` cut from `origin/develop` 2e6269017d (`git rev-parse --short origin/develop`).
  BASE=50868e6006f3e616ada8649e4a00348c1c7bf751 (`git merge-base origin/develop origin/system/modern`).
  `origin/system/all` did not exist (`git ls-remote origin refs/heads/system/all`: empty).
- C2: done. Tool files: `git diff --name-only $BASE origin/system/modern -- . ':!data/corpus' ':!docs/stc/system-lanes'`
  18 files; the trees `scripts`, `crates`, `docs/testing` are the same on all 11 heads
  (`git rev-parse origin/system/<S>:scripts`: 6eb3332882 on each). 14 files develop did not change since BASE
  (`git diff --name-only $BASE origin/develop -- <file>` empty) taken from `origin/system/modern`. Changed on both
  sides, merged with `git merge-file <develop> <BASE> <system/modern>`: `scripts/tests/test_book_lane.py` and
  `docs/testing/test-inventory.tsv` clean; `scripts/book_lane.py` 9 conflicts, resolved by hand keeping both
  (develop: `check --after-join`, `make`, `files`, `kind_files`, `keep_unchanged_stamps`, registry kept, the `trait`
  ingest and the folder index of an adventure-path part; system: every system-book function, `license`, `done`,
  `run --again`); `make_records` takes develop's `only` as its 7th argument, the system arguments by keyword.
  `docs/testing/test-inventory.md` rendered again (`python3 scripts/test_inventory.py render`), check
  `ok: 1457 units = 1457 inventory rows`. One merge fix: develop's writers call the term scan through a new name
  `pi_term_hit` (`git diff $BASE origin/develop -- scripts/ingest_generic_kind.py`), so the system switch
  `book_lane.LIST_CHECKS` names it too; without it `NoFixedBlacklistInSystemBooks` failed on the merged tree
  (`'Codex-Named Unit (...)' != 'Gift of <term>'`) and passed on `origin/system/modern` alone (a detached worktree).
  Develop's own tests of the changed files, the develop copies (`git show origin/develop:scripts/tests/<f>`) run
  against the merged tools: `test_book_lane.py` 20 passed, `test_book_inventory_producer.py` 15 passed. The six
  lane unit files (`python3 -m pytest -q scripts/tests/test_system_lane.py scripts/tests/test_system_records.py
  scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
  scripts/tests/test_system_lane_no_protected_names.py`, `book_lane_data` on PATH, pinned PCGen): 175 passed.
  Not re-made: the parked records were written by the writers of BASE; develop's writers since keep a value's
  trailing spaces and put the redaction marker on a redacted row with no `DESC:` (same diff), so a rerun of a
  system book on this branch can differ from its parked records.
- C3: done. One root function: `system_lane.book_rel(id)` / `book_root(repo, id)` (`data/pcgen-systems/<S>/corpus/<id>`
  for an id of `system_lane.SYSTEMS`, by `system_of_book`, the longest system prefix; `data/corpus/<id>` for any
  other id), `system_corpus_rel(S)`. Used by `book_lane.py` (`run_system`, `make_records` out root, `check`,
  `check_state`, `pi_gate` own-path strip, `relicense`, `needs` held status, the `done` skip, the CLI yellow print),
  `system_lane_status.py` (`rows`, `tracked_books`), `system_lane_trial.py` (through `run_system`). The shared
  writers write `<REPO_ROOT>/data/corpus/<id>`; for a system book `book_lane.writer_view` gives them a scratch
  REPO_ROOT whose `data/corpus` links to the system folder. `tracked_books` and `on_system_branch` read the new
  folder and, for a parked branch cut before C3, `data/corpus`. The Rust bin is not changed: `--out` is already a
  path, and with a system game mode its member-typing scope reads no other book (`in_scope` in
  `crates/codex-ingest/src/bin/book_lane_data.rs`), so the move changes nothing it reads. Pathfinder and Starfinder
  paths unchanged (`book_rel` of a non-system id is `data/corpus/<id>`; the Pathfinder `run` is not touched).
  Test first: `SystemBookRoot` (3 tests) red before (`no attribute 'book_rel'`; the run wrote
  `repo/data/corpus/35e_b`; `tracked_books` found no `35e_x` under the new folder), green after. Tests that pinned
  the old folder of a system book moved to the new one (`StatusStates`, `CoreRun`, `HoldRules` of
  `test_system_lane.py`, `SystemLicenseText`, `Fix6LicenceFields` of `test_book_lane.py`, `Trial` of
  `test_system_lane_trial.py`: 6 failed before the move, the root function in place). The six lane unit files:
  178 passed (command of C2). `python3 scripts/test_inventory.py check` ok (no test file added).
- C4: done. One commit per system: gaslight e3f991b177, sagaborn_rpg acdc3b0252, sidewinder dc62edb9c8,
  darwins_world_2 eb5186c627, deadlands 84ca58f9b4, modern b719c2f779, 3e a2f7e1d648, 35e 1812c6e0a2. Per system:
  `git archive origin/system/<S> -- <its data/corpus/<S>_* folders> | tar -x` into a scratch folder outside the repo,
  the folders moved to `data/pcgen-systems/<S>/corpus/`. Own-path fields: only `book.json` `todo[].command` and
  `LICENSE.json` `screening_method_note` hold a repo path, always the book's own `data/corpus/<id>`
  (`git grep -o -E 'data/corpus/[A-Za-z0-9_]+' origin/system/<S> -- 'data/corpus/<S>_*'`, every hit its own id; no
  record file holds one); rewritten to `data/pcgen-systems/<S>/corpus/<id>`. PCGen source paths unchanged.
  Counts, branch / HEAD (folders: `git ls-tree -d --name-only origin/system/<S> data/corpus/ | awk -F/ -v s=<S>_
  'index($3,s)==1' | wc -l` / `git ls-tree -d --name-only HEAD data/pcgen-systems/<S>/corpus/ | wc -l`; files:
  `git ls-tree -r --name-only origin/system/<S> -- data/corpus | awk -F/ -v s=<S>_ 'index($3,s)==1' | wc -l` /
  `git ls-tree -r --name-only HEAD -- data/pcgen-systems/<S>/corpus | wc -l`): gaslight 1/1, 1909/1909; sagaborn_rpg
  1/1, 545/545; sidewinder 2/2, 923/923; darwins_world_2 2/2, 1340/1340; deadlands 5/5, 1723/1723; modern 42/42,
  12188/12188; 3e 64/64, 18509/18509; 35e 75/75, 26082/26082; all 192 folders, 63219 files. Record files (every file
  but book.json and LICENSE.json): gaslight 1907, sagaborn_rpg 543, sidewinder 919, darwins_world_2 1336, deadlands
  1713, modern 12104, 3e 18381, 35e 25932, the same on branch and HEAD. Byte comparison (scratch `c4verify.py`: the
  staged blob id of each file against the branch blob id of the same path; a differing file must be book.json or
  LICENSE.json and equal the branch blob once its own new path is put back): every record file the same blob;
  differing only in the own path: gaslight 1, sagaborn_rpg 1, sidewinder 3, darwins_world_2 3, deadlands 5, modern 69,
  3e 89, 35e 105; other differences 0, missing 0, extra 0 on each. `git status --porcelain -uall -- data/corpus | wc -l`:
  0 after each system. Systems with no book on their branch (no folder): spycraft, 5e, fantasy_craft.
  Incident: the gaslight commit message was written through an unquoted heredoc in the scratch commit script (the
  message is correct: it expanded only the system name); the script then built it with printf for the other 7
  (retro `unquoted-heredoc`, in `docs/retro/events/codex.jsonl`).
- C5: done. `docs/stc/system-lanes/` of the 11 branches brought over (`git checkout origin/system/<S> --
  docs/stc/system-lanes/`): 71 files, no path on two branches (scratch: `git ls-tree -r origin/system/<S> --
  docs/stc/system-lanes/` of each, grouped by path: 0 paths with two blobs, 0 on two branches). Status run for the 11
  systems from the new folder (`python3 scripts/system_lane_status.py <S> --branch system/all`, pinned PCGen,
  `book_lane_data` on PATH): every `<S>-status.md` and `<S>-private-repo.tsv` it wrote is byte-identical to the
  branch's copy (`git status --short`: nothing changed), so no status commit was needed; totals in `README.md`.
  README added: what the folder is, parked data with no rules engine and in no build, the status command, the 4 open
  operator questions, the 2 small defects, each figure with its command. Defects derived here: the 2 elf RACE rows of
  3e filed in `monster_generic/` (README command, 2 paths); the Section 15 line: scratch check, each non-blank line
  after the `15 COPYRIGHT NOTICE` heading of the book folder's OGL text file compared (letters and digits, lower
  case) with the joined `LICENSE.json` `section_15`: 35e_curses 3 lines, 1 not in it; 35e_sherwood 33 lines, 1 not in
  it; in both the PCGen data team's conversion line. Name check of README.md and this file (scratch `namecheck.py`:
  `protected_names` and `hits` of `scripts/tests/test_system_lane_no_protected_names.py`): 0 hits.
- C6: STOPPED. The repo's name guard (`scripts/name_term_guard.py`, the check of the pre-push hook
  `scripts/git-hooks/pre-push`, installed by `scripts/install_git_hooks.sh`) over the diff:
  `git diff origin/develop...origin/system/all | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`:
  exit 1, `stdin 4474383 lines, 132 hits` on 130 added lines, every one in the new data (35e 66, 3e 62, modern 2; 2 hits
  of guard hash 1e6b41f0, 128 of 8d239f1b). The hits by file and line are in `combine-c6-name-guard-hits.tsv`
  (book folder and kind folder, the first 12 hex of the SHA-256 of the file name, the line in the file, the guard
  hash): the file names hold the guarded words too (the guard over the plain path list: 65 hits), so no path is
  written here. To print the paths locally: for each `stdin:<n>` of the command above, `git diff
  origin/develop...origin/system/all | awk -v n=<n> 'NR>n{exit} /^\+\+\+ /{f=substr($0,7)} END{print f}'` (the hook's
  own mapping). Folders: 3e_artifactsoa equipment_generic 61, 35e_practical_enchanter ability 57 and feat_generic 4,
  35e_eclipse ability 4, 35e_diadamon deity 1, 3e_diadamon deity 1, modern_dispatch_47_new_tortuga 1 (book.json or
  LICENSE.json), modern_merchantspiratesandsmugglers 1 (same). The guard was not edited and no record was changed.
  The commit messages of the branch: `git log --format=medium origin/develop..HEAD | python3
  scripts/name_term_guard.py --scan-stdin --token-shapes`: `stdin 171 lines, 0 hits`. This file and the hits file
  through the guard `--plain`: 0 hits. The hook was not installed in this clone (`git config --get
  codex.guardedRefs` empty), so the pushes were not screened by it.
  Not run because of the stop: the commands of `python3 scripts/affected_tests.py --base origin/develop` (it was
  still listing 63k changed files after 12 minutes and was stopped; it printed nothing), the `verify.sh --only`
  stages, `cargo check -p codex-ingest`. Already run in C2/C3: the six lane unit files 178 passed,
  `test_inventory.py check` ok. C7 (pull request text) not written. Operator ruling needed: may these words stand in
  parked data (an allow rule for `data/pcgen-systems`, or a list like `ALLOWED_PATH_HASHES`), or must the 130 lines
  (and the file names) be written again with the words hidden?

COMBINE LANE: STOPPED AT C6
