# E6-limit cycle receipt: the pack limit is 500 MB (operator ruling, D-25)

| Field | Value |
|---|---|
| Card | CODEX-137 (package card E6-limit), status complete |
| Date | 2026-12-14 |
| Base | `origin/tranche-48` `0bd10abb20` |
| Work commit | `a70ed02b2b` (code, docs, tests) and `ee2806f66c` (receipt, decisions) on `origin/tranche-48`; pushed without a rebase (the base had not moved), so the runs of section 3 ran on the landed code |
| YouTrack | CODEX-137 `Done`; tag `todd-review` with the decision block at the top of the description; comment count: `yt -g "$B/issues/CODEX-137/comments?fields=id" \| jq length` (3 after the Done comment: `get_issue` `totalComments` 3, read back with State `Done`, 2026-12-14) |
| Found cards | none |
| Remainder | none |
| Scope | D-20 files plus `scripts/build_example_form.py` (the example form's builder, a pack file; it gained `--pad-to` to build the timing form) and package docs; `git diff --name-only origin/tranche-48...HEAD -- apps/desktop/src/ \| wc -l` -> 0 |

## 1. What changed (`git diff --name-only origin/tranche-48...HEAD`)

| File | Change | Tests that read it |
|---|---|---|
| `crates/codex-pack/src/lib.rs` | `MAX_PACK_BYTES` 50 -> 500 MiB; new `MAX_FORM_BYTES` (100 MiB), `Limits`, `LIMITS`, `read_within` (`read` = `read_within(.., &LIMITS)`); new `ReadError::FormTooLarge` (the form is not loaded by `lopdf` when over) | `cargo test -p codex-pack` (all 9 suites); `verify.sh --only packs-full`; desktop `packs::` (the desktop links the crate) |
| `crates/codex-pack/tests/read.rs` | 3 new tests, 1 rewritten (below) | itself |
| `crates/codex-pack/tests/report.rs` | `FormTooLarge` in the "every refusal names a fix" list | itself |
| `docs/packs/schema/manifest.schema.json` | `x-limits.pack_bytes` 524288000; new `form_bytes` 104857600 | `test_pack_schema_examples`, `test_pack_rule_docs` |
| `docs/packs/safety.md` | limits table: 500 MB pack, 100 MB form; rules rows 500 MB; new row `ReadError::FormTooLarge` | `test_pack_rule_docs` (every checker error named; table equals `x-limits`) |
| `docs/packs/sheet-layout.md` | form 100 MB, pack 500 MB | `test_pack_sheet_layout` |
| `docs/packs/versions.md` | 1.1 row names the raise; a minor may raise a limit, a major may lower one | `test_pack_rule_docs` |
| `docs/architecture/rule-packs.md` | 500 MiB, `MAX_FORM_BYTES` 100 MiB | none (prose) |
| `scripts/build_example_form.py` | `build(pad_to)`, `--pad-to BYTES --out PATH`: the same form grown to an exact size by one unused stream of seeded random bytes; default output unchanged | `test_pack_example` |
| `scripts/tests/test_pack_example.py` | new test of the padded build | itself |
| `scripts/tests/test_pack_rule_docs.py` | the limits test also checks the form row; matches whole table cells | itself |
| `scripts/tests/test_pack_schema_examples.py` | `LIMITS` pinned to 500 MB / 5 MB / 100 MB / 20,000 | itself |
| `docs/testing/test-inventory.tsv`, `.md` | rows of `read.rs` (24 tests) and `test_pack_example.py` | `python3 scripts/test_inventory.py check` |
| package docs | `decisions.md` D-18 marked OVERTURNED, D-25 records the two choices; `technical-design.md §8`; `epic-breakdown.md` E6.2 line; `risks-and-open-questions.md` E6 row closed; `progress.md` cycle log | none (prose) |

`acceptance-and-verification.md` has no E6 line naming 50 MB (`grep -n '50 MB' docs/stc/stc-48-paizo-books-first-ten/acceptance-and-verification.md` -> exit 1), so it is unchanged.

## 2. Decisions without the operator (`todd-review` on CODEX-137, block at the top of the description)

1. **The form limit is 100 MB** (104,857,600 bytes, `MAX_FORM_BYTES`). The real form is 58,079,950 bytes (D-18, `ls -l`), so it fits as it is, 46,777,650 bytes under. Reason for a limit below the pack's: `check_form` loads the whole PDF with `lopdf`; memory grows with the form (section 4: 240 MB max RSS at 58 MB, 443 MB at 100 MB). With no form limit, a 500 MB form would take about 2 GB (an estimate by that slope, not measured). Other options: no form limit; 200 MB.
2. **Version: the raise stays rules 1.1.** The old text of `versions.md` said a major "may ... change a limit" (D-18 read it so). A higher limit only accepts more: every pack valid before is valid after, which is the minor's promise ("only adds"). An older app refuses a larger pack by its own limit (`PackTooLarge`), as it refuses any 1.1 pack by `UpdateTheApp`. `versions.md` now says: a minor may raise a limit, a major may lower one. Rules 1.1 is in no build yet (`git merge-base --is-ancestor bfb78724d0 origin/develop` -> exit 1; `git tag --contains bfb78724d0` -> nothing), so, as D-24's shapes did, the raise joins 1.1 and `RULES_VERSION` stays `(1, 1)`. The form limit is on a member 1.1 adds, so no 1.0 pack meets it. Other options: 1.2; 2.0.

## 3. Tests (test first)

Red: `scripts/run_tests.sh -- cargo test -p codex-pack --test read` on test-02 before the code: `unresolved imports codex_pack::LIMITS, Limits, MAX_FORM_BYTES, read_within`; `no variant named FormTooLarge`. Python red: `python3 -m unittest test_pack_example test_pack_schema_examples test_pack_rule_docs` (in `scripts/tests`) -> `FAILED (failures=1, errors=2)` (x-limits differ; `form_bytes` missing; `build()` takes no `pad_to`).

New and changed tests in `crates/codex-pack/tests/read.rs` (no large file on disk; a stand-in limit is the rules' `LIMITS` with one field set small):
- `the_rules_limits_are_500_mb_a_pack_5_mb_an_image_and_100_mb_the_form`: pins the three constants and `LIMITS`; 58,079,950 < form limit < pack limit.
- `read_passes_a_file_at_the_pack_limit_and_refuses_one_byte_over`: limit = file length -> the file check passes (only `UnpackedTooLarge` remains, the tar is larger); limit = length - 1 -> `[PackTooLarge { bytes: len }]`; limit = unpacked length -> reads.
- `read_refuses_contents_that_unpack_past_the_pack_limit` (rewritten: it built 500 MiB of zeros at the new limit): 256 KiB of zeros in a file under a tenth of its unpacked size; limit = unpacked length -> reads; one less -> `[UnpackedTooLarge]`.
- `read_passes_a_form_at_the_form_limit_and_refuses_one_byte_over_form_too_large`: the test-built clean form; limit = its length -> reads; one less -> `[FormTooLarge { bytes: len }]`.
- Kept: `read_refuses_a_file_over_the_pack_limit` calls `read` itself with `MAX_PACK_BYTES + 1` zero bytes. `vec![0u8; n]` is a zeroed allocation the check never touches (it compares the length first), so it costs address space, not 500 MB of pages.

Green:
- `scripts/run_tests.sh -- cargo test -p codex-pack` on test-02 at `a70ed02b2b`'s tree -> every suite `ok`: check_binary 10, doc_rules 15, links 34, manifest 16, read 24, records 16, report 4 (exit 0).
- `cd scripts/tests && python3 -m unittest test_pack_example test_pack_schema_examples test_pack_rule_docs test_pack_sheet_layout` -> `Ran 34 tests ... OK`.
- `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check` -> `ok: 1422 units = 1422 inventory rows`.
- `scripts/run_tests.sh -- bash -c 'bash scripts/verify.sh --local --only packs-full; ...'` (ran here: test-01 and test-02 held) at `a70ed02b2b` -> `PASS packs-full (codex-pack: 119 passed across 9 suites;formula-sheet: 64 passed across 6 suites)`, `RESULT: PASS`, exit 0. This is the card's acceptance line.
- Same door, same run: `cd apps/desktop/src-tauri && cargo test --locked packs::` -> `test result: ok. 43 passed; 0 failed; 1 ignored; 0 measured; 1672 filtered out; finished in 472.68s`; no `FAILED` or `panicked` line.

Not run, by AGENTS.md rule 10 and the operator's test rule of 2026-12-14: the desktop stage (`verify.sh --only desktop`) and the slow tier; the pull request check runs them. The changed desktop-facing surface is the crate's constants and one new error variant; the desktop `packs::` tests above are the ones that read it. Audit 4 (`--only pi-sweep`, `--only declared-pi-audit`) was started and stopped after 10 minutes waiting on a cargo slot (exit 143); both stages scan `src/rules_core`, `data/rules_tables` and the corpus (`grep -n 'stage_start "pi-sweep\|stage_start "declared-pi' scripts/verify.sh`), and this diff touches none of them (`git diff --name-only origin/tranche-48...HEAD -- src data \| wc -l` -> 0), so they cannot read what changed.

## 4. Checker time on a form near the limit (trust boundary)

Built by `scripts/build_example_form.py --pad-to <bytes> --out <scratch>/form/sheet.pdf` into a copy of `docs/packs/example` outside the repo tree; packed with `sha256sum` + `tar -czf`; checked with the release binary `codex-pack-check <file>` (`cargo build --release -p codex-pack`), timed by `/usr/bin/time -f '%e s %M KB'`, three runs each, on this box (24 cores, `nproc`):

| Form bytes | Pack file bytes | Result | Wall time | Max RSS |
|---|---|---|---|---|
| 58,079,950 (the real form's size) | 58,089,050 | 0 errors, exit 0 | 1.26 / 1.40 / 1.47 s | 240 MB (240,384-240,576 KB) |
| 104,857,600 (the form limit) | 104,874,640 | 0 errors, exit 0 | 2.73 / 2.82 / 2.84 s | 443 MB |
| 104,857,601 (one byte over) | 104,874,610 | `form/sheet.pdf::: the sheet form is 104857601 bytes, over the limit of 100 MB. Fix: save it smaller.`, exit 1 | 1.89-2.37 s | 340 MB |

The same two passing forms checked from the folder (the binary builds the pack first, gzip included): 6.29 s / 240 MB and 10.83 s / 443 MB.

## 5. Audits (on `git diff origin/tranche-48...HEAD`)
1. Bundle tags: nothing printed. 2. No-stub tokens: nothing printed. 3. Name guard: `name-terms: stdin 511 lines, 0 hits`, exit 0.
4. PI: not run, section 3. 5. Wired integration four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS` (with `crates/**/*.rs` added to checks 1 and 4).
6. No foreign PDF: `git diff --name-only --diff-filter=A origin/develop... | grep -i '\.pdf$'` -> only `docs/packs/example/form/sheet.pdf` (built by `scripts/build_example_form.py`; not added by this card); over 200000 bytes -> nothing. This card adds no PDF.

Acceptance grep: `grep -rn '50 MB' docs/packs crates/codex-pack` -> one line, `docs/packs/versions.md:16`, the 1.1 history row: "raises the pack limit from 50 MB to 500 MB". Nothing states 50 MB as the limit.

## 6. Does not cover
- The real Pack A form: the timing form is the example form plus one unused stream of random bytes. The real form has many more objects (270 fields, E6.1); `lopdf`'s time and memory grow with object count too, so the real form may be slower than the 58 MB row. Not measured here (the file never enters this repo).
- An unpacked tar near 500 MB: the checker holds the whole tar and every member in memory (about twice the unpacked size, an estimate, not measured).
- The download path (`apps/desktop/src-tauri/src/packs/github.rs`) reads up to `MAX_PACK_BYTES` by the same constant; no test downloads a large release.
- Process note: the release build of the checker for section 4 was started with `cargo build` directly while 3 cargo processes ran (`pgrep -c '[c]argo'` -> 3), not through the slot wait.
