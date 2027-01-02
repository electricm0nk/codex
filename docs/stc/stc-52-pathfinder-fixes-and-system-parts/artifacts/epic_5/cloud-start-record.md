# Cloud start record: one fresh cloud session works on `pf1e-print`

- **Card:** E5.4 (its cloud run). **Branch:** `stc52/cloud-start-print`. **Base:** `origin/tranche-52` at `d91077e0d196a671d4aa861262f26b2a66f28a81`.
- **Status:** the part's check passes, the write-scope check exits 0, the branch is pushed. One file is asked for from `tools` (the inventory row, below); until it lands `test_inventory.py check` exits 1 on this branch.
- **Code commit:** `3bcf668e2548ffb317c5050794f71fc33fe30a1a`. **Files:** `apps/desktop/src-tauri/src/print/blocks/math.rs` (a test module only), `docs/retro/events/stc52-e5-4-cloud.jsonl`, this receipt.

Every block below is literal output. Where a log is long, only lines are left out. Two things are replaced: the path of the session's scratch folder (`<scratch>`), and one guarded word in a module name (`<guarded word>`, gap 8).

## The box

`nproc`: 4. `free -g`, `df -h .` and `/etc/os-release` before the setup, 2027-01-02 06:46 UTC:

```text
               total        used        free      shared  buff/cache   available
Mem:              15           0          12           0           2          15
Swap:              0           0           0
Filesystem      Size  Used Avail Use% Mounted on
/dev/vda        252G   12G   58G  17% /
PRETTY_NAME="Ubuntu 24.04.5 LTS"
VERSION="24.04.5 LTS (Noble Numbat)"
```

After the setup: `rustc 1.100.1 (20ddd0171 2026-11-25)`, node `v22.24.0`, `mold 2.30.0 (compatible with GNU ld)`.
The branch was made with `git checkout -b stc52/cloud-start-print origin/tranche-52`: exit 0, 06:46:20 to 06:46:23 UTC with the fetch.

## Steps before the first change

### 1. The setup script (18 s)

```text
Sat Jan  2 06:46:30 UTC 2027
cloud_setup.sh: packages done at 18 s
cloud_setup.sh: rust done at 18 s
cloud_setup.sh: node done at 18 s
ok       git, curl, python3 3.11 or newer
ok       gcc 12.1 or newer
ok       mold linker
ok       desktop libraries
ok       rust 1.96.0 or newer
ok       node 22 or newer, with npm
exit 0
Sat Jan  2 06:46:48 UTC 2027
```

### 2. The four checks every session runs, on the untouched tree

```text
$ git fetch origin
Sat Jan  2 06:47:00 UTC 2027
exit 0
Sat Jan  2 06:47:01 UTC 2027
```

```text
$ python3 scripts/owner_map.py check --part pf1e-print --base origin/tranche-52 --package docs/stc/stc-52-pathfinder-fixes-and-system-parts
Sat Jan  2 06:47:00 UTC 2027
ok: 0 changed files inside pf1e-print
exit 0
Sat Jan  2 06:47:01 UTC 2027
```

```text
$ python3 scripts/owner_map.py validate
Sat Jan  2 06:47:00 UTC 2027
ok: 254998 files, 192 rules
exit 0
Sat Jan  2 06:47:03 UTC 2027
```

```text
$ python3 scripts/affected_tests.py --base origin/tranche-52
Sat Jan  2 06:47:00 UTC 2027
0 changed files; 0 test files picked
note: a search by name; a test that reads the changed code only through another function or module is not picked, and its slow tests are not listed; the PR check is the gate (back-test: python3 scripts/affected_tests.py backtest --commits 300)

run now:
  nothing (no test or stage names a changed file)

why (rule per changed file):
exit 0
Sat Jan  2 06:47:02 UTC 2027
```

### 3. The build, cold (about 10 minutes)

```text
$ scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop --no-run
Sat Jan  2 06:47:00 UTC 2027
run_tests.sh: running here (no guest configured)
    Finished `test` profile [optimized] target(s) in 9m 34s
  Executable unittests src/main.rs (apps/desktop/src-tauri/target/debug/build/codex-desktop/538f952189f5c73c/out/codex_desktop-538f952189f5c73c)
exit 0
Sat Jan  2 06:56:36 UTC 2027
```

### 4. The part's check before the first change

```text
$ scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- print::
Sat Jan  2 06:56:36 UTC 2027
run_tests.sh: running here (no guest configured)
    Finished `test` profile [optimized] target(s) in 9.52s
     Running unittests src/main.rs (apps/desktop/src-tauri/target/debug/build/codex-desktop/538f952189f5c73c/out/codex_desktop-538f952189f5c73c)
running 178 tests
test print::blocks::print_pf_blocks::print_pf_blocks_a_row_left_open_or_out_of_order_is_refused ... ok
test print::blocks::print_pf_blocks::print_pf_blocks_a_left_behind_item_is_owned_with_no_weight ... ok
test result: ok. 73 passed; 0 failed; 105 ignored; 0 measured; 1613 filtered out; finished in 46.78s
exit 0
Sat Jan  2 06:57:33 UTC 2027
```

## The change

Two unit tests in `print::blocks::math::tests`. No other line of the file changed: `git diff origin/tranche-52 -- apps/desktop/src-tauri/src/print/blocks/math.rs` shows only added lines at the end.
The behaviour existed already, so the red runs are runs with the rule broken on purpose.

### Rule 1 broken: `vec![NO_DERIVATION.to_owned()]` replaced by `Vec::new()`

```text
$ scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- print::blocks::math::
Sat Jan  2 06:57:41 UTC 2027
run_tests.sh: running here (no guest configured)
    Finished `test` profile [optimized] target(s) in 59.84s
     Running unittests src/main.rs (apps/desktop/src-tauri/target/debug/build/codex-desktop/538f952189f5c73c/out/codex_desktop-538f952189f5c73c)
running 2 tests
test print::blocks::math::tests::print_math_a_block_with_no_heading_goes_by_its_first_rows_label ... ok
test print::blocks::math::tests::print_math_an_empty_derivation_prints_the_no_derivation_note ... FAILED
---- print::blocks::math::tests::print_math_an_empty_derivation_prints_the_no_derivation_note stdout ----
thread 'print::blocks::math::tests::print_math_an_empty_derivation_prints_the_no_derivation_note' (29718) panicked at src/print/blocks/math.rs:58:9:
assertion `left == right` failed
  left: []
 right: ["(no derivation recorded)"]
    print::blocks::math::tests::print_math_an_empty_derivation_prints_the_no_derivation_note
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 1791 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p codex-desktop --bin codex-desktop`
exit 101
Sat Jan  2 06:58:42 UTC 2027
```

### Rule 2 broken: `block.rows.first().map_or("", |row| row.label.as_str())` replaced by `""`

```text
$ scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- print::blocks::math::
Sat Jan  2 06:58:42 UTC 2027
run_tests.sh: running here (no guest configured)
    Finished `test` profile [optimized] target(s) in 48.02s
     Running unittests src/main.rs (apps/desktop/src-tauri/target/debug/build/codex-desktop/538f952189f5c73c/out/codex_desktop-538f952189f5c73c)
running 2 tests
test print::blocks::math::tests::print_math_an_empty_derivation_prints_the_no_derivation_note ... ok
test print::blocks::math::tests::print_math_a_block_with_no_heading_goes_by_its_first_rows_label ... FAILED
---- print::blocks::math::tests::print_math_a_block_with_no_heading_goes_by_its_first_rows_label stdout ----
thread 'print::blocks::math::tests::print_math_a_block_with_no_heading_goes_by_its_first_rows_label' (30382) panicked at src/print/blocks/math.rs:67:9:
assertion `left == right` failed
  left: [" · AC", " · Touch"]
 right: ["AC · AC", "AC · Touch"]
    print::blocks::math::tests::print_math_a_block_with_no_heading_goes_by_its_first_rows_label
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 1791 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p codex-desktop --bin codex-desktop`
exit 101
Sat Jan  2 06:59:32 UTC 2027
```

Each broken rule fails its own test and leaves the other green. The file was then put back; `cmp` with the good copy found no difference.

## Checks on the finished change

### The part's check

```text
$ scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- print::
Sat Jan  2 06:59:32 UTC 2027
run_tests.sh: running here (no guest configured)
    Finished `test` profile [optimized] target(s) in 49.25s
     Running unittests src/main.rs (apps/desktop/src-tauri/target/debug/build/codex-desktop/538f952189f5c73c/out/codex_desktop-538f952189f5c73c)
running 180 tests
test print::blocks::math::tests::print_math_a_block_with_no_heading_goes_by_its_first_rows_label ... ok
test print::blocks::math::tests::print_math_an_empty_derivation_prints_the_no_derivation_note ... ok
test print::blocks::print_pf_blocks::print_pf_blocks_a_row_left_open_or_out_of_order_is_refused ... ok
test print::blocks::print_pf_blocks::print_pf_blocks_a_left_behind_item_is_owned_with_no_weight ... ok
test result: ok. 75 passed; 0 failed; 105 ignored; 0 measured; 1613 filtered out; finished in 47.26s
exit 0
Sat Jan  2 07:01:09 UTC 2027
```

The 105 ignored tests (104 `slow`, 1 measure; `#[ignore]` reasons in the same log) did not run. They are left to the pull request check.

### The four checks

The fetch ran once more before the last push, see "The push".

```text
$ python3 scripts/owner_map.py check --part pf1e-print --base origin/tranche-52 --package docs/stc/stc-52-pathfinder-fixes-and-system-parts
Sat Jan  2 06:57:39 UTC 2027
ok: 2 changed files inside pf1e-print
exit 0
Sat Jan  2 06:57:40 UTC 2027
```

```text
$ python3 scripts/owner_map.py validate
Sat Jan  2 06:57:39 UTC 2027
ok: 254999 files, 192 rules
exit 0
Sat Jan  2 06:57:41 UTC 2027
```

```text
$ python3 scripts/affected_tests.py --base origin/tranche-52
Sat Jan  2 06:57:39 UTC 2027
2 changed files; 5 test files picked
note: a search by name; a test that reads the changed code only through another function or module is not picked, and its slow tests are not listed; the PR check is the gate (back-test: python3 scripts/affected_tests.py backtest --commits 300)

run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- abilities:: print::blocks::math:: print::layout::<guarded word>:: print::layout::sf1e:: tab_command_timing::

left to the PR check (slow tier, never per batch; 8; names in --json):
  desktop unittests src/main.rs [codex_desktop]: 8 tests

why (rule per changed file):
  apps/desktop/src-tauri/src/print/blocks/math.rs: rule 2 rust source: bin codex-desktop of codex-desktop, module print::blocks::math
  docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_5/cloud-start-record.md: rule 6 docs: docs
exit 0
Sat Jan  2 06:57:41 UTC 2027
```

The tests the picker printed, through the door:

```text
$ scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- abilities:: print::blocks::math:: print::layout::<guarded word>:: print::layout::sf1e:: tab_command_timing::
Sat Jan  2 07:01:10 UTC 2027
run_tests.sh: running here (no guest configured)
    Finished `test` profile [optimized] target(s) in 0.68s
test result: ok. 23 passed; 0 failed; 9 ignored; 0 measured; 1761 filtered out; finished in 9.50s
exit 0
Sat Jan  2 07:01:21 UTC 2027
```

### The test inventory

```text
$ python3 scripts/test_inventory.py check
Sat Jan  2 06:57:39 UTC 2027
unlisted	apps/desktop/src-tauri/src/print/blocks/math.rs
FAIL: 1 problems; a new test file adds its row to docs/testing/test-inventory.tsv, then `test_inventory.py render`; a slow test adds its row to scripts/slow-tier.tsv
exit 1
Sat Jan  2 06:57:40 UTC 2027
```

## The push

The first push (this receipt alone, early) ran before the part's check had finished: the cold build was still going. It held one docs file.

```text
$ python3 scripts/owner_map.py check --part pf1e-print --base origin/tranche-52 --package docs/stc/stc-52-pathfinder-fixes-and-system-parts
Sat Jan  2 06:52:25 UTC 2027
ok: 1 changed files inside pf1e-print
exit 0
Sat Jan  2 06:52:25 UTC 2027
```

```text
$ bash -c git diff -U0 origin/tranche-52... | python3 scripts/name_term_guard.py --scan-stdin
Sat Jan  2 06:52:25 UTC 2027
name-terms: stdin 25 lines, 0 hits
exit 0
Sat Jan  2 06:52:26 UTC 2027
```

```text
$ git push -u origin stc52/cloud-start-print
Sat Jan  2 06:52:26 UTC 2027
remote: 
remote: Create a pull request for 'stc52/cloud-start-print' on GitHub by visiting:        
remote:      https://github.com/electricm0nk/codex/pull/new/stc52/cloud-start-print        
remote: 
To https://github.com/electricm0nk/codex
 * [new branch]            stc52/cloud-start-print -> stc52/cloud-start-print
branch 'stc52/cloud-start-print' set up to track 'origin/stc52/cloud-start-print'.
exit 0
Sat Jan  2 06:52:28 UTC 2027
```

The second push, with the code. The part's check had last run on the same code (06:59:32 to 07:01:09 UTC), only docs and the event file came after it, so it did not run again (`AGENTS.md` rule 10).

```text
$ git fetch origin
Sat Jan  2 07:02:46 UTC 2027
exit 0
Sat Jan  2 07:02:47 UTC 2027
```

```text
$ python3 scripts/owner_map.py check --part pf1e-print --base origin/tranche-52 --package docs/stc/stc-52-pathfinder-fixes-and-system-parts
Sat Jan  2 07:02:47 UTC 2027
ok: 3 changed files inside pf1e-print
exit 0
Sat Jan  2 07:02:47 UTC 2027
```

```text
$ bash -c git diff -U0 origin/tranche-52... | python3 scripts/name_term_guard.py --scan-stdin
Sat Jan  2 07:02:47 UTC 2027
name-terms: stdin 385 lines, 0 hits
exit 0
Sat Jan  2 07:02:47 UTC 2027
```

```text
$ git push origin stc52/cloud-start-print
Sat Jan  2 07:02:47 UTC 2027
To https://github.com/electricm0nk/codex
   829dccbe2e..130f29c743  stc52/cloud-start-print -> stc52/cloud-start-print
exit 0
Sat Jan  2 07:02:49 UTC 2027
```

A third push adds only this section. Its own output cannot be in the file it pushes.

## Shared changes asked for

1. **`tools`: `docs/testing/test-inventory.tsv` and its page.** Why: `math.rs` had no test, so its first `#[test]` makes it a new unit of the inventory. What waits: `python3 scripts/test_inventory.py check`, which every pull request runs; a pull request with this branch is red without the row. Tried on a copy outside the repo, with the script's own `check()`: `ok: 1467 units = 1467 inventory rows`. The second hunk is what `test_inventory.py render` writes.

```diff
diff --git a/docs/testing/test-inventory.tsv b/docs/testing/test-inventory.tsv
index 039c81aa7d..e24c0614c2 100644
--- a/docs/testing/test-inventory.tsv
+++ b/docs/testing/test-inventory.tsv
@@ -53,0 +54 @@ apps/desktop/src-tauri/src/print/blocks/markdown.rs	rust-src	Checks that the pri
+apps/desktop/src-tauri/src/print/blocks/math.rs	rust-src	Checks that the printed sheet's math page says "(no derivation recorded)" under a number with an empty derivation, and names a block with no heading by its first row's label.	KEEP	2 unit tests of math: the note of an empty derivation; the labels of both rows of a block with an empty heading	default	-	-
diff --git a/docs/testing/test-inventory.md b/docs/testing/test-inventory.md
index 7022f45f5d..507b28fc8a 100644
--- a/docs/testing/test-inventory.md
+++ b/docs/testing/test-inventory.md
@@ -17 +17 @@ earlier path, `-` if it kept its name.
-1466 units.
+1467 units.
@@ -72,0 +73 @@ earlier path, `-` if it kept its name.
+| apps/desktop/src-tauri/src/print/blocks/math.rs | rust-src | Checks that the printed sheet's math page says "(no derivation recorded)" under a number with an empty derivation, and names a block with no heading by its first row's label. | KEEP | 2 unit tests of math: the note of an empty derivation; the labels of both rows of a block with an empty heading | default | - | - |
```

## Gaps: what the page did not say, or said wrongly

1. **The page sends a test to "a test file that exists already", but not that a source file with no test yet counts as a new one.** A test module in such a file needs an inventory row, a `tools` file. The task asked for exactly that, so the task cannot pass all the pull request's checks inside its part. The four checks do not show it: only `test_inventory.py check` does, and the page names it for `tools` alone.
2. **The pull request check also runs `scripts/package_name_guard.py`, which the page does not name, and it is red on the base.** Nothing of this branch is in the hits: they are `scripts/owner-map.toml:272` (2), `scripts/tranche/tests/test_validate_tranche_notes.py:65` and `:395`, `scripts/tranche/validate-tranche-notes.py:54`.

```text
$ python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json
  string_or_data: 0 -> 3
  package_path_read: 0 -> 2
FAIL: package names rose in string_or_data, package_path_read; run with --hits <out.tsv> to list them, and remove the name or move it into a comment or a doc
exit 1
```

3. **The commands under "Checks" and the name-guard line say `origin/develop`.** "Start" step 3 says to put the task's base into every check "below"; the name-guard line stands in a table and is easy to miss. This session used `origin/tranche-52` there too.
4. **No times.** The page does not say that the first build of the part takes about 10 minutes on 4 cores, nor that a changed line then costs about 50 to 60 s to build and the check about 47 s to run.
5. **`print::` is wider than the part.** The filter also matches modules such as `sf_sheet_print::`, which other parts own, and 105 of its tests are ignored. The page does not say that a green check leaves those out.
6. **Tracking.** `git checkout -b <branch> origin/tranche-52` makes the new branch track the shared base. This session removed that (`git branch --unset-upstream`) and pushed by name. `--no-track` in the page would prevent it.
7. **The rules loaded at the start were those of the default branch.** The box starts on `develop` (`7a18d86bce`), and its `AGENTS.md` is 6 lines shorter than the base's (`git diff --stat origin/tranche-52 7a18d86bce -- AGENTS.md`). Reading `AGENTS.md` after the checkout matters.
8. **The picker's own output fails the name guard.** For `print/blocks/math.rs` it prints a test filter that holds the short folder word of the third built-in system. Pasted into a receipt, as `AGENTS.md` rule 10 asks, it made the guard exit 1, and this session's second push was held back before it left the box. The page says not to write that word only in the section of `third-builtin`.

```text
FAIL name-terms: guarded word (hash a8266cc0) at stdin:259
FAIL name-terms: guarded word (hash a8266cc0) at stdin:274
name-terms: stdin 375 lines, 2 hits
exit 1
```

9. **The base moved during the run**, from `d91077e0d1` to `ff7d6a8416`. The page says when to merge `develop`, not when to merge another base branch. This branch did not merge it; every check result here is for a tree on `d91077e0d1`.

## What this run does not prove

- The box had Rust and Node already, so the parts of `cloud_setup.sh` that install them did not run.
- No PCGen data was fetched: this part's check needs none.
- No printed page was looked at: no output changed. The two tests read the block `math` returns, not the PDF.
- The operator's sample characters, YouTrack and Vault were not there. Nothing here read them; the card was not moved.
