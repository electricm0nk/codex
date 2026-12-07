# C1 cycle receipt

Card C1, lane main, tokens gate. Code commit 443fe9a425 on the lead's tree, detached HEAD.

- RED (lead's command): exit 1; version 0.46.0, resolver printed the STC-46 path, retirement grep 23 lines.
- GREEN: version 0.47.0 on package.json, package-lock.json (2 lines), tauri.conf.json, Cargo.toml, the codex-desktop entry of Cargo.lock (1 match by name), the workflow stamp, the version-triple anchor, and the build label in 7 fixture files (7 files, 12 occurrences on 11 lines replaced; `git grep -h -o -F '0.46.0-test' origin/tranche-47 -- apps/desktop/src | awk 'END{print NR}'` prints 12).
- Retirement notes: `git grep -n -i -E 'retire in 0\.4[67]|0\.47 stops|until 0\.47|shape 0\.47' -- . ':!docs/stc' ':!docs/retro' | awk 'END{print NR}'` prints 0 (was 23). Two sentences in release-pipeline.md and the write_release_manifest.py comments (the "Retire in" lines) were edited by hand to 0.47 / 0.48. No legacy wire value removed: the LEGACY_WIRE_VALUES diff against 354fa5e310 is empty.
- Pointer: current-release.json is tranche 47; resolver prints docs/stc/stc-47-pcgen-import/release-notes.md. Interim notes carry the sentinel and 7 non-empty H2s; validator status ok.
- Verify: see verify.json. npm test 231/231 test files passed (local run, last line quoted; the log is not committed because it held guarded words). unittest 29 OK. cargo metadata --locked exit 0. Package-name guard PASS.
- Audits on added lines: identifier audit no hits, token audit no hits, name scan on the code commit: 512 stdin lines, 0 hits; the first receipt commit added a log with 23 hits, removed in the fix commit (still in pushed history: operator ruling needed).
- Fence: no file written outside the card's list. files_you_own.txt stores class counts only (7 lines).
- Discovery: test guests lack apps/desktop/node_modules, so `npm test` through the door fails 0/231 there (nothing wrong with the tree); the pass ran locally after `npm ci`.
- Does not cover: the publish at run time; already-published update files keep the old label; cargo metadata builds nothing; the Rust suites were not run (no .rs changed).
- Fix stage (refuters' points): update-manifest.schema.json description now says 0.44 to 0.47 / 0.48; the write_release_manifest.py docstring says 0.44 to 0.47; release-pipeline.md stamp, version-file and tranche-base lines say 0.47; the fixture-freshness STALE_LABEL is 0.46.0-test; the interim notes sentence names the build label move. Retirement grep widened: `git grep -n -i -E '0\.46 stops|0\.4[0-9] stops' -- . ':!docs/stc' ':!docs/retro'` should print 0.
- Not covered: cargo metadata --locked was not re-run in the fix stage (no Cargo change).

## Run A2
Merged origin/stc47/c1 (be84562106). Whole acceptance chain run as one script, npm clause per D-30; last line: `C1_OK` after `231/231 test files passed.` Not covered: the lead RED does not reproduce on this tree (expected). Locks lane-main, gate, build-2 taken.

## Run A2 close

- Rebase: the card's commits were rebased onto `origin/tranche-47` at `f23a6aac18` (`git rebase origin/tranche-47`, clean, 2 commits: the fix commit and the run A2 receipt commit). The merge commit `c88c03b6d6` was flattened by the rebase; no code changed in it.
- Stale-verify check: `git diff --name-only c88c03b6d6..HEAD -- . ':!docs' | awk 'END{print NR}'` prints 0 (before the rebase; `verify.json` is at `c88c03b6d6`).
- Upstream overlap: the 5 non-docs files that `origin/tranche-47` gained after `b90d931ccc` (`git diff --name-only b90d931ccc origin/tranche-47 -- . ':!docs'`) do not intersect the card's non-docs files (`git diff --name-only origin/tranche-47...HEAD -- . ':!docs'`); overlap 0. The card's diff therefore stands as verified.
- Refuters (run A2, both read `origin/tranche-47` at `b90d931ccc` and `origin/stc47/c1` at `be24af13ef`): criterion lens, `refuted: false`, 0 points (`artifacts/cycle_0/c1/refute-criterion.json`); damage lens, `refuted: false`, 0 points (`artifacts/cycle_0/c1/refute-damage.json`). The damage lens ran `python3 -m unittest scripts/tests/test_package_name_guard.py` (Ran 29 tests OK) and `tools/release` writer and schema tests (Ran 18 tests OK).
- Fold: none. C1 moves no comparison list, so no `diff` fold ran for this card.
- Retro: no retro event was emitted by this close. The run A1 correction (D-26) is recorded in `decisions.md`, not in a new event.
- Does not cover (unchanged from above): the publish at run time, update files already published, and the Rust suites (no `.rs` file changed).
