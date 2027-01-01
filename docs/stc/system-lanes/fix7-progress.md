# Fix lane 7: progress (one line per step)

Start again rule: go on from the first step that is not `done`. Branch `system/all`, every commit new on top of
`origin/system/all`. No guarded word and no name that PCGen flags is written here; files are named by hash.

- G1: done. Operator ruling 2026-12-26 (option A). `scripts/name_term_guard.py` reads
  `scripts/name_term_allowed_path_hashes.txt` (one SHA-256 of an exact repo-relative path per line, a comment line
  with the ruling and its date) into `ALLOWED_PATH_HASHES` with the one built-in hash. 78 hashes
  (`grep -c -v '^#' scripts/name_term_allowed_path_hashes.txt`): the files of every `stdin:<n>` hit of the gate
  command before the change, mapped by the hook's `+++` rule (78 distinct files; the hits file has 78 distinct
  folder and file-hash pairs: `awk -F'\t' 'NR>1{print $1$2}' docs/stc/system-lanes/combine-c6-name-guard-hits.tsv | sort -u | wc -l`),
  together with the files whose name holds a guarded word. The name count is 13 hits on 13 files, not the 65 that C6
  wrote (`git diff --name-only origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --plain`:
  `stdin 63311 lines, 13 hits`; retro correction filed), and every one of those 13 files is also in the content set,
  so 78 in all. Test first: `AllowedPathFile` of `scripts/tests/test_name_term_guard.py` (3 tests: the file is read
  and a non-hex line is an error; an allowed system file passes and the same word in four other paths under
  `data/pcgen-systems` fails; every hash of the repo list is a tracked file under `data/pcgen-systems`). Red before
  (`no attribute 'load_allowed_paths'`), green after: `python3 -m unittest scripts/tests/test_name_term_guard.py`
  24 tests OK. Gate: `git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`
  exit 0, `name-terms: stdin 4474716 lines, 0 hits`. Other modes: the `verify.sh` stage `name-terms` form
  (`python3 scripts/name_term_guard.py`, the new folders) exit 0, `5 of 5 folders present, 119 files scanned, 0 hits`;
  the commit messages (`git log --format=medium origin/develop..HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`)
  exit 0, `stdin 197 lines, 0 hits`; the pre-push hook form, each commit of `git rev-list origin/develop..HEAD` through
  `git show --format=medium --first-parent -m <c> | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`:
  16 commits, 0 failed. No hash was removed from `scripts/name_term_hashes.txt` and no record changed.
- G2: done. `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` before:
  `package_path_read 0 -> 6`, FAIL; the six hits (`--hits <out.tsv>`) were all in `scripts/tests/test_system_lane.py`.
  Fix: the test builds its hand list where the tool reads it in the temp repo (`L.holds_file(<temp repo>, "35e")`),
  reads the status files beside it, and checks each system's hand list against the 35e one
  (`Path(L.holds_file("/r", "35e")).with_name("<S>-holds.tsv")`); the folder itself is pinned once by its path parts,
  as the tool joins them (`book_lane.holds_file` uses `os.path.join` of the parts). No baseline change. After: exit 0,
  `package_path_read 0`, `total counted: 0`. `python3 -m pytest -q scripts/tests/test_system_lane.py` (pinned PCGen):
  116 passed, 2 skipped. Committed with G3 (one test file holds both).
- G3: done. Longest path before: 252 (`git ls-tree -r --name-only HEAD | awk '{print length($0)}' | sort -rn | head -1`),
  one file under `data/pcgen-systems/3e/corpus/3e_srdbasic/ability/`; the only system path over 200
  (`git ls-tree -r --name-only HEAD -- data/pcgen-systems | awk 'length($0)>200' | wc -l`: 1; next 175). Test first:
  `LongRecordNames` of `scripts/tests/test_system_lane.py` (2 tests), red before (`no attribute 'MAX_REPO_PATH'`);
  the run test also red with the new call taken out (2 paths over 200). Fix: `book_lane.MAX_REPO_PATH = 200`,
  `capped_record_path` (a longer name is cut so the path is 200 long and ends in `_` plus the first 10 hex of the
  SHA-256 of the full file name; a name that fits is unchanged) and `cap_record_names`, called in `make_records` for a
  system book after the last Python writer pass and before `book_lane_data`. The shared Pathfinder writers are not
  changed. The file renamed with `git mv` to `book_lane.capped_record_path(<old>)` (252 -> 200); no `book.json`,
  `LICENSE.json` or index names it (`git grep -c -F <old stem> HEAD -- data/pcgen-systems`: nothing). Gate: longest
  path of the branch 240, develop's 240 (`git ls-tree -r --name-only origin/develop | awk '{print length($0)}' | sort -rn | head -1`);
  the 240 paths are develop's own `data/corpus` files.
- G4: done. The lane's name check (`protected_names` and `hits` of
  `scripts/tests/test_system_lane_no_protected_names.py`, pinned PCGen 7f818006e3, over every file of
  `docs/stc/system-lanes/`) before: 6 hits in 75 files: `35e-private-repo.tsv` lines 12 and 49, `35e-status.md` lines
  102 and 106, `modern-private-repo.tsv` line 11, `modern-status.md` line 34; in each the flagged word is a folder name
  of the PCGen path. The files are made by `scripts/system_lane_status.py`, so the command was fixed: test first,
  `StatusHidesFlaggedNames` of `scripts/tests/test_system_lane.py` (2 tests), red before (`no attribute 'hide_names'`;
  the invented flagged name in the written file), green after. `flagged_names` takes the rule of the check (the
  `NAMEISPI:YES` names of the systems in the data, less rules words, SRD words and Python names; ordinary words
  matched as written, others with case ignored); `hide_names` writes a match as `[redacted PI <first 8 hex of the
  SHA-256 of the text as written>]`, in both written files; `--todo` is not changed. Made again:
  `python3 scripts/system_lane_status.py <S> --branch system/all` for the 11 systems (`book_lane_data` built with
  `cargo build --locked --release -p codex-ingest --bin book_lane_data`, `RUSTFLAGS=""` because this box has no
  `mold`): the totals lines the same as before, `git diff -U0 -- docs/stc/system-lanes`: 6 rows changed in 4 files,
  nothing else. Gate: the check over the folder `0 hits in 75 files`. The six lane unit files (command of
  combine-progress.md C2): 182 passed (178 of C3 plus the 4 new tests of G3 and G4).
- G6: done. `README.md` has a new section "Decided rulings" with the name guard ruling (no guarded word in it:
  `python3 scripts/name_term_guard.py --scan-stdin --plain < docs/stc/system-lanes/README.md`, 0 hits). The open
  operator questions are still true on this head: question 3's command gives 35e 50, 3e 9, modern 10,
  fantasy_craft 1; question 2's command prints 16 ids; 35e_shadmar and the two 5e books still held for the same
  reasons (`grep '^| 35e_shadmar \|^| 5e_' docs/stc/system-lanes/35e-status.md docs/stc/system-lanes/5e-status.md`).
  None was answered by this lane, so the list is unchanged.
- G5: done (written after G6; the runs are on head 92381b9756 less only this docs line). Non-data files of the
  diff: 21 (`git diff --name-only origin/develop...HEAD -- . ':!data/pcgen-systems' ':!docs/stc/system-lanes' | wc -l`).
  `... | xargs python3 scripts/affected_tests.py`: 14 test files picked, no FULL. Run, every one green:
  `python3 -m unittest` of the 12 Python test files it printed (`test_affected_tests`, `test_book_inventory_producer`,
  `test_book_lane`, `test_name_term_guard`, `test_pack_example`, `test_pre_push_name_guard`, `test_reclaim`,
  `test_system_lane`, `test_system_lane_no_protected_names`, `test_system_lane_trial`, `test_system_records`,
  `test_test_inventory`; pinned PCGen, `book_lane_data` on PATH): `Ran 288 tests`, OK, none skipped;
  `cargo test -p codex-ingest --bin book_lane_data`: 2 passed; `cargo test -p codex-ingest --test
  book_lane_data_writes_only_its_folder`: 2 passed; `cargo check -p codex-ingest`: exit 0 (all with `RUSTFLAGS=""`:
  no `mold` here). The six lane unit files (combine-progress.md C2 command): 182 passed.
  `python3 scripts/test_inventory.py check`: `ok: 1457 units = 1457 inventory rows` (no test file added).
  `scripts/verify.sh --local --only <stage>`, one stage a call: `name-terms` PASS (5 of 5 folders, 119 files, 0 hits),
  `test-inventory` PASS (10 selftest cases), `package-name-guard` PASS (no class rose above the baseline),
  `package-name-guard-selftest` PASS (29 cases), `doc-links-selftest` PASS (7 cases), `doc-links` PASS (0 broken
  links; docs were added). No other stage names a changed file (`grep -n <name> scripts/verify.sh` for each changed
  tool file: only `name_term_guard` and the test inventory). Not run (AGENTS.md rule 10): the slow tier, the full
  suite, the release check.
  The PR check, `.github/workflows/pr-tests.yml`, job by job:
  `changes`: the file list is over the API's 3,000 cap, so `code=true`; its two checks are the test inventory check
  and the package name guard, both exit 0 on this head (above), so it cannot fail on them.
  `root`: `cargo test --workspace`, the `packs-full` stage and the root slow tier. The diff changes two Rust files, both
  of `codex-ingest` (`git diff --name-only origin/develop...HEAD -- crates src tests Cargo.toml Cargo.lock`), and their
  tests pass here; no other crate is changed, so `packs-full` reads nothing new; no slow-tier test names the lane
  (`grep -c -i book_lane scripts/slow-tier.tsv`: 0) and the list is not changed. No Rust code names
  `data/pcgen-systems` (`git grep -n pcgen-systems -- apps crates .github scripts/verify.sh`: nothing) or walks the
  repo's `data/` folder as a whole (`git grep` for `read_dir`, `WalkDir` and `join("data")` in `*.rs`: every hit
  is under `data/corpus` or another named folder, or the oracle's own data). Not proved: the whole workspace was not
  run here; the PR check is the gate. The added data is 100,469,643 bytes in 63,219 files
  (`git ls-tree -r -l HEAD -- data/pcgen-systems | awk '{s+=$4; n++} END{print n, s}'`), on a runner that frees disk
  first.
  `desktop` and `desktop-slow`: nothing under `apps/` changed (`git diff --name-only origin/develop...HEAD -- apps | wc -l`: 0)
  and `tauri.conf.json` names no system folder, so neither can fail because of this diff.
  `pack-a`: one ignored desktop test of pack A (`.github/workflows/pack-a-tests.yml`); nothing it builds changed.
  `report`: passes when the four jobs pass.
  The long path (G3) matters to the Windows build of `.github/workflows/publish-tester-release.yml` (after a merge, on a
  manual run only); the longest path is now develop's own 240.
- G7: done. `pull-request.md`: the text of one pull request `system/all` into `develop` (not opened here). The guard
  `--plain` over it: 0 hits; the lane's name check over the whole folder: `0 hits in 76 files`. Last gates on the head
  with it: the diff guard `stdin 4475136 lines, 0 hits`; the commit messages `stdin 280 lines, 0 hits`; the hook form
  over `git rev-list origin/develop..HEAD`: 24 commits, 0 refused; the package name guard exit 0; the test inventory
  check ok.
- End: no pull request opened, nothing merged. The build folder of this lane (`$HOME/cargo-target/fix7-system-all`)
  deleted.

FIX LANE 7: DONE
