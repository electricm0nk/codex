---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: acceptance-and-verification
date: 2026-12-06
status: authored, not launched — no gate run yet; the baselines below were read on 2026-12-06
---

# STC-47 Acceptance and Verification

## §1 How to read a gate

Each Definition of Done row of `scope-draft.md §4` has one gate, G-1 to G-13. Each gate has:

- **Command.** The one command that decides the row, run from the repo root on `origin/tranche-47`. It is the same
  command as `spine.json`'s `gate_command`. A check marked *new* does not exist yet; the card named makes it, and no
  weaker check may stand in for it.
- **Pass.** What the command must print or exit with.
- **Closed by.** The cards that close the row (`decisions.md §6`).
- **Today.** The value on 2026-12-06 at `tranche-47` `b7de7a56a5` (which holds `origin/develop` `354fa5e310`), with
  the command that read it. No cargo, test or build ran for this file: a part that needs one says "not run".
- **Does not cover.** The shapes the proof does not reach (`AGENTS.md` rule 7). A gate that passes does not close
  what this list names.

Four rules hold for every gate:

1. **No gate passes with open work.** A gate is run by its closing card, at that card's commit, after every other
   closing card of the row is `complete`. A filed blocker, `partial`, `declined` or `blocked-escalated` is not
   `complete` (row 13).
2. **Zero tests is a fail.** `cargo test <filter>` exits 0 when the filter matches no test. Every cargo part of a gate
   passes only when its log shows `N passed` with N of 1 or more, and the receipt quotes that line. Several gates
   below name a filter that matches no test today.
3. **A missing file is not a 0.** Where a gate pipes `awk` on a file into a count, a missing file makes the first
   `awk` fail and the second print 0. The gate's other clause must catch it (G-13 does; see each gate).
4. **A `ruled` row names its ruling.** A `ruled` row stands only for the seven `ruled` rulings of `decisions.md §2`
   (Q-E1.7-2, -4, -6, -8, -9, -10, and Q-5c of §2.11, ruled 2026-12-06). Its decision cell names the Q id and its section, for example
   `Q-E1.7-8, decisions.md §2.3` (D-11).

Local-only parts (they read `$CODEX_SAMPLE_DIR`, `$PCGEN_REPO_DIR` or the release check's tree) run on the box, not on
`test-01` or `test-02` (`spine.json` `build_lanes.guests.local_only`). Resolve the oracle first:
`eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`.

## §2 The gates, one per Definition of Done row

### G-1 — DoD 1: the comparison's difference count is 0

**Command.**

```bash
bash scripts/verify.sh --local --only preflight-oracle && test "$(cat tests/fixtures/pcg_characters/difference-count.txt)" = 0 && scripts/run_tests.sh -- cargo test --locked --no-fail-fast -p codex-ingest --test pcg_import_parity && python3 scripts/slow_tier.py run desktop && test "$(awk -F'\t' 'FNR>1 && $5=="ruled" && $6 !~ /(Q-E1\.7-(2|4|6|8|9|10)|Q-5c)([^0-9a-z]|$)|answer 1, decisions\.md §7\.11 \([A-Z]/' scripts/oracle_harness/pcg_import_parity/explained.tsv scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv | awk 'END{print NR}')" = 0 && test -s docs/stc/stc-47-pcgen-import/artifacts/epic_0/missing-traits.tsv && echo G1_OK
```

**Pass.** Prints `G1_OK`. The committed count reads 0 **and** both comparison tests pass at the same commit; only then
is the 0 a measurement. Every `ruled` row names one of the seven Q ids (Q-5c added 2026-12-06, `decisions.md §7.7`). `missing-traits.tsv` (*new*, E0.2) is in the
package.

**Closed by.** E0.2, E0.3, E0.4, E4.7, E4.8, E4.9, E4.13, E4.13a – E4.13k, E4.13l1, E4.13l2, E4.13m, E4.13n1 –
E4.13n5, E4.13o, E4.13p, E4.13q, E4.MC (30 cards).

**Today (2026-12-06).** Fails at the second clause.

| Part | Value | Command |
|---|---|---|
| Oracle pin | `pcgen-oracle: OK 7f818006e3…`, exit 0 (the stage's own check script; the verify stage itself not run) | `bash scripts/fetch-pcgen-oracle.sh --check` |
| Committed count | 10735 (9,352 sheet rows + 1,383 import rows) | `cat tests/fixtures/pcg_characters/difference-count.txt`; `awk 'END{print FILENAME, NR-1}'` on `differences-sheet.tsv` and on `differences-import.tsv` |
| `ruled` rows outside the seven | 0; both ledgers hold a header only (1 line each) | the fifth clause (re-run with `Q-5c` on 2026-12-06); `awk 'END{print FILENAME, NR}'` on each ledger |
| `missing-traits.tsv` | absent (`test -s` exits 1) | the sixth clause |
| The two comparison tests | not run | — |

**Does not cover.**

- PCGen prose; a value PCGen does not export; the operator's own file (it is counted and printed, not gated). These
  stay outside "every printed value" after E0.4. Any other shape E0.4 finds not compared is a new card under E4.13
  or a `blocked-escalated` entry asking the operator for a ruling; it is never added to this list by a receipt.
- A build outside the 62 (55 committed `.pcg` files and PCGen's 7 samples:
  `ls tests/fixtures/pcg_characters/*/*.pcg | awk 'END{print NR}'` prints 55). The 38 local samples are imported by
  G-2 and G-3, not compared.
- `slow_tier.py run desktop` runs the slow desktop tier (277 rows:
  `awk -F'\t' '$1=="desktop"' scripts/slow-tier.tsv | awk 'END{print NR}'`). It holds 6 of the 11 tests of
  `pcg_import_parity_desktop.rs` (`awk -F'\t' '$3 ~ /pcg_import_parity_desktop::/' scripts/slow-tier.tsv | awk 'END{print NR}'`;
  `grep -c '#\[test\]' apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`). The other 5 run in G-10's full verify.
- The `ruled` clause checks the Q id only. It does not check that the decision cell also names its section of
  `decisions.md §2`. E4.13n5's review checks it with
  `awk -F'\t' 'FNR>1 && $5=="ruled" && $6 !~ /decisions\.md §2\.[0-9]+/' scripts/oracle_harness/pcg_import_parity/explained*.tsv | awk 'END{print NR}'`
  (prints 0 when every row names it).
- `test -s` proves `missing-traits.tsv` is not empty. It does not prove each row names a source book and whether we
  hold it, or that the count agrees with a re-run; E0.2's own test does.
- The seven rulings' rows are build × field and may move as fixes land; the 12 rows of today (10 measured by
  `decisions.md §2`'s command, 2 for Q-5c by the scout's count, not re-run) are a figure, not a cap (D-11).

### G-2 — DoD 2: every committed file imports with an empty "Import Errors" section

**Command.**

```bash
cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop every_committed_character_imports_with_no_import_errors -- --include-ignored --nocapture && test "$(grep -rn 'STILL_REFUSED' src | awk 'END{print NR}')" = 0 && cargo test --locked --bin codex-desktop pcg_sample_dir_import::every -- --nocapture
```

Run locally with `CODEX_SAMPLE_DIR` set (it holds the 38 local samples; the package never names them, D-13).

**Pass.** Both cargo parts show `1 passed`. No committed character is refused, and no `STILL_REFUSED` line is left. The sample test's output holds
`samples: 38 file results, 38 saved`, and every `Import Errors` line it prints maps, in E4.MC's receipt table, to a
card that is `complete` or to a book that `../stc-48-intake.md` item 2 owns.

**Closed by.** E4.1, E4.2, E4.3, E4.4, E4.13l1, E4.13l2, E5.4, E4.MC.

**Today (2026-12-06).** Fails at the first clause.

| Part | Value | Command |
|---|---|---|
| Committed-set test (*new*, E4.4) | absent | `grep -rn 'every_committed_character_imports_with_no_import_errors' apps/desktop/src-tauri/src \| awk 'END{print NR}'` prints 0 |
| `STILL_REFUSED` lines | 0 — empty because the test that holds the list does not exist yet; 0 of 0 proves nothing | the second clause |
| Sample test | exists: `every_pcg_in_the_sample_dir_saves_or_says_why` (`apps/desktop/src-tauri/src/pcg_sample_dir_import.rs:64`); not run | — |
| Local samples | 38 `.pcg` files | `find "$CODEX_SAMPLE_DIR" -name '*.pcg' \| awk 'END{print NR}'` |

**Does not cover.**

- **The sample test does not fail today.** With `CODEX_SAMPLE_DIR` unset it prints
  `skipped: CODEX_SAMPLE_DIR is not set` and passes. A sample that does not save is printed, not failed (its own doc
  comment: "the gate on all of them saving is a later card's"). The third clause passes alone with nothing proved.
  The Pass line above reads the printed counts for this reason; this is an open question returned with
  this file.
- The map from an error line to a card or an STC-48 book is a table in E4.MC's receipt, not a command.
- A file outside the 55 committed files and the 38 samples. Whether the committed-set test reads PCGen's 7 sample
  characters is E4.4's design; G-3 names all 62 builds.
- The printed sheet and the screen (G-10's UI smoke covers the screen).

### G-3 — DoD 3: no import ends in "Import failed"; what is left out is listed; one report; a build with no key says so

**Command.**

```bash
cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop every_committed_character_imports_with_no_import_errors -- --include-ignored && cargo test --locked --bin codex-desktop import_report_ && cd .. && RUN_DESKTOP_AGENT=g3 node scripts/ui-smoke/run.mjs --only import-errors-section,import-report-decline
```

**Pass.** Each cargo part shows `N passed`, N ≥ 1. `run.mjs` exits 0 with both rows green.

**Closed by.** E4.3, E4.4, E4.5.

**Today (2026-12-06).** Fails: none of the three checks exists.

| Part | Value | Command |
|---|---|---|
| Committed-set test (*new*, E4.4) | absent | as in G-2 |
| `import_report_*` tests (*new*, E4.5) | 0 | `grep -rn 'fn import_report_' apps/desktop/src-tauri/src \| awk 'END{print NR}'` |
| UI smoke rows (*new*, E4.4 and E4.5) | 0 of 2 in `spec.json` | `grep -c '"import-errors-section"' apps/desktop/scripts/ui-smoke/spec.json`; the same for `import-report-decline` |

`run.mjs --only` stops on an unknown id (`--only <id>: no such row id in spec.json`,
`apps/desktop/scripts/ui-smoke/lib/rowSelection.mjs`), so the smoke part cannot pass by running fewer rows. The
`import_report_` filter matches no test today and exits 0: rule 2 of §1 catches it.

**Does not cover.**

- Files outside the named sets: the 62 builds, and the 38 samples when `CODEX_SAMPLE_DIR` is set (D-12). No command
  decides "every file PCGen loads".
- That a sent report reaches its receiver. If E4.5's tests stop at the command boundary, E4.5's receipt says so.
- A build that has a key: the "no key" message is proved on one build with none.

### G-4 — DoD 4: languages, biography and notes land in `bio.json`'s own fields

**Command.**

```bash
python3 -I scripts/pcg_line_census.py --check && scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_notes
```

Run with `CODEX_SAMPLE_DIR` set, so the census also reads the line kinds of the 38 samples (local only).

**Pass.** The census prints `custom-wrong=0` and exits 0; the notes test shows `N passed`, N ≥ 1.

**Closed by.** E4.6.

**Today (2026-12-06).** Fails: the census exits 1.

| Part | Value | Command |
|---|---|---|
| Census | `FAIL: 11 custom-wrong rows: AUTOSORTGEAR, CHARACTERASSET, CHARACTERBIO, CHARACTERCOMP, CHARACTERDESC, CHARACTERDMNOTES, CHARACTERMAGIC, DOMAIN, LANGUAGE, NOTE, TABNAME`; `rows=89 lines=6775 oracle_files=48 (refused 2) sample_files=not read right=56 custom-wrong=11 custom-right=22 dropped=0` | `eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)" && python3 -I scripts/pcg_line_census.py --check` (samples not read) |
| Notes test | exists (`crates/codex-ingest/tests/pcg_import_notes.rs`); not run | — |

**Does not cover.**

- The census gates 11 line kinds, not only languages, biography and notes: `DOMAIN`, `AUTOSORTGEAR` and `TABNAME`
  are among them, so E4.6 clears all 11.
- The census checks how `map.rs` routes each line kind. It does not read a saved `bio.json`; the notes test does, on
  its own fixtures only.
- Run without `CODEX_SAMPLE_DIR`, the census reads 48 oracle files (2 refused) and none of the samples.

### G-5 — DoD 5: the two books are in our data; the two items resolve; the book census is committed

**Command.**

```bash
python3 scripts/book_onboarding_check.py adventurers_armory_2 melee_tactics_toolbox && python3 scripts/book_census.py --check && cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop the_two_new_books_items_resolve
```

**Pass.** All three exit 0; the cargo part shows `1 passed`.

**Closed by.** E4.10, E4.11.

**Today (2026-12-06).** Fails at the first clause.

| Part | Value | Command |
|---|---|---|
| `scripts/book_onboarding_check.py` (*new*, E4.10) | absent | `ls scripts/book_onboarding_check.py` |
| Book census check | exit 0: `rows=186 pcc_total=339 difference=153 (extra .pcc inside book folders=150, .pcc outside any book folder=3) our_folders=38 mapped_rows=38` | `python3 -I scripts/book_census.py --check` (oracle resolved) |
| STC-45's committed census | current: exit 0 against it; 186 rows | `python3 -I scripts/book_census.py --check --output docs/stc/stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv`; `awk 'END{print NR-1}'` on the file |
| `the_two_new_books_items_resolve` (*new*, E4.11) | absent | `grep -rn 'the_two_new_books_items_resolve' apps/desktop/src-tauri/src \| awk 'END{print NR}'` prints 0 |

**Does not cover.**

- **`book_census.py --check` with no `--output` compares no committed file.** It checks the `.pcc` accounting and
  the map of our folders only. The clause "the book census is committed with its per-book counts" needs
  `--output <the committed census>`; after E4.11 our folders are 40 and STC-45's copy goes stale. Where STC-47
  commits its census is an open question returned with this file.
- Items of the two books other than the Spider-silk Bodysuit and the Estoc.
- Whether the licence classification is right. The check proves a classification is present; the licence matrix
  review is E4.10's.
- The 121 first-party books we lack (`../stc-48-intake.md` item 2).

### G-6 — DoD 6: the starter character of E4.12

The operator ruled Q-1 "Keep the name" on 2026-12-06 (`decisions.md §7.1`; D-4 overruled). The character keeps its
name under the exception of 2026-12-03. The gate allows that one name in the files of D-24 and nowhere else, and
the name guard still refuses every guarded name.

**Command.**

```bash
test "$(git grep -l -i 'drizzt\|do.urden' -- apps crates src data scripts tests | awk '!/^(tests\/fixtures\/pcg_characters\/|tests\/fixtures\/desktop_wire\/starter-seed-list-wire\.json$|apps\/desktop\/src-tauri\/src\/character_hub\.rs$|apps\/desktop\/src-tauri\/src\/print\/print_smoke\.rs$|apps\/desktop\/src\/testSupport\/starterSeedListWire\.ts$|apps\/desktop\/src\/characterHub\/buildCharacterHubListSurface\.test\.ts$|apps\/desktop\/src-tauri\/src\/.*starter[^\/]*\.json$|apps\/desktop\/scripts\/ui-smoke\/spec\.json$)/' | awk 'END{print NR}')" = 0 && test "$(git grep -l -i 'drizzt\|do.urden' -- 'apps/desktop/src-tauri/src/*starter*.json' | awk 'END{print NR}')" -ge 1 && git diff origin/develop...origin/tranche-47 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes && grep -q -i 'starter character' docs/governance/ogl-pi-blacklist.md && cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop starter_seed && cd .. && RUN_DESKTOP_AGENT=g6 node scripts/ui-smoke/run.mjs --only load-restore-starter-characters
```

**Pass.** No file outside the D-24 list holds the name (the first clause prints 0); the starter seed's JSON holds it
(1 or more files); the name guard exits 0 over the branch; the blacklist names the exception; the cargo part shows
`N passed` with E4.12's restore test among them; the smoke row is green and restores four starter characters.

**Closed by.** E4.12.

**Today (2026-12-06).** Fails at the second clause.

| Part | Value | Command |
|---|---|---|
| Name outside the D-24 list | **0 files.** The name stands in 180 lines of 6 files, all under `tests/fixtures/pcg_characters/`, which the list allows: `differences-sheet.tsv` 168, `differences-import.tsv` 7, `drizzt_dourden/conversion-notes.md` 2, `drizzt_dourden/drizzt_dourden.pcg` 1, `drizzt_dourden/drizzt_dourden.values.txt` 1, `named-builds.tsv` 1 | the first clause; all files: `git grep -l -i 'drizzt\|do.urden' -- apps crates src data scripts tests \| awk 'END{print NR}'` prints 6; lines: the same with `-n` prints 180; per file `git grep -c -i 'drizzt\|do.urden' -- apps crates src data scripts tests` |
| Seed JSON holds the name | 0 files: no seed JSON exists (`ls apps/desktop/src-tauri/src/*starter*` finds none) | the second clause |
| Name guard over the branch | `name-terms: stdin 287 lines, 0 hits`, exit 0 | the third clause |
| Blacklist | no "starter character" line (`grep -c` prints 0) | `grep -c -i 'starter character' docs/governance/ogl-pi-blacklist.md` |
| `starter_seed` filter | matches the existing `starter_seed_tests` module (`character_hub.rs:25278`); no fourth seed; not run | `grep -n 'mod starter_seed_tests' apps/desktop/src-tauri/src/character_hub.rs` |
| Smoke row | exists (`"id": "load-restore-starter-characters"`, `spec.json:605`); restores the three seeds of today; not run | `grep -n 'load-restore-starter-characters' apps/desktop/scripts/ui-smoke/spec.json` |

**The committed build keeps its name.** The character is already a committed build: folder
`tests/fixtures/pcg_characters/drizzt_dourden/`, added by `402a303ac9` on 2026-12-04
(`git log --format='%h %ad %s' --date=short -- tests/fixtures/pcg_characters/drizzt_dourden`), one of the 55 committed
`.pcg` files. Its build name is the first cell of 175 difference rows. Under the ruling no card renames it; the D-24
list allows its folder.

**Does not cover.**

- The first clause works per file, not per line. A line in an allowed file that uses the name for something other
  than this starter character passes it; E4.12's review reads each such line (`git grep -n -i` with the same
  pattern on the allowed files).
- The name guard (`scripts/name_term_guard.py`) does not know this name; it refuses the names in its hash list
  (STC-46's). Another third-party name that is not in that list is caught by review, not by this gate.
- The `starter_seed` filter passes on the existing seed tests without a fourth seed. The receipt must quote E4.12's
  own restore test by name in the passed list.
- The smoke row passes today with three seeds. E4.12 changes its steps to look for the fourth, or the row proves
  nothing new.
- The grep's scope is `apps crates src data scripts tests`; `docs/` is not searched.
- The character's numbers against PCGen: those are G-1's `drizzt_dourden` rows, owned by E4.13 cards, not E4.12.

### G-7 — DoD 7: the three monster classes are playable and print

**Command.**

```bash
test "$(awk '/fn a_spell_past_the_known_count_of_a_tabled_caster/{f=1} f&&/^            \("[a-z_]+", "[a-z_]+", (None|Some)/{n++} f&&/\] \{/{if(n)exit} END{print n}' apps/desktop/src-tauri/src/pf1_adapter.rs)" = 10 && test "$(grep -c 'waits on the operator' apps/desktop/src-tauri/src/pf1_adapter.rs)" = 0 && python3 scripts/oracle_harness/monster_class_census.py --check && cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop tabled_caster
```

**Pass.** The loop holds 10 of 10 tabled casters; no "waits on the operator" note is left; the census (*new*, E0.1)
agrees with a re-run against the pinned oracle; the cargo part shows `N passed` with the hub test and one print test
per class (their names hold `tabled_caster`, E5.3).

**Closed by.** E0.1, E5.1, E5.2, E5.3, E5.MC.

**Today (2026-12-06).** Fails at the first clause.

| Part | Value | Command |
|---|---|---|
| Tabled casters in the loop | 7 of 10 | the first clause's `awk` |
| "waits on the operator" | 1 (`pf1_adapter.rs:1801`) | `grep -n 'waits on the operator' apps/desktop/src-tauri/src/pf1_adapter.rs` |
| `monster_class_census.py` (*new*, E0.1) | absent | `ls scripts/oracle_harness/monster_class_census.py` |
| `tabled_caster` filter | matches 1 test function today; not run | `grep -rn 'fn .*tabled_caster' apps/desktop/src-tauri/src \| awk 'END{print NR}'` |

**Does not cover.**

- Monster classes, kit classes and monster races past the three (and the Dragon class and Gold Dragon race of E5.4,
  which G-2 covers through `pf_goldielocks`). The census counts them; it does not make them playable.
- The `awk` counts loop rows by their text shape. If E5.2 adds a column to the loop rows, E5.2 re-derives the `awk`
  and its receipt gives the old and the new count with both commands.
- The census check proves agreement with the pinned oracle only (`scripts/pcgen-oracle-pin.env`).

### G-8 — DoD 8: the Starfinder census holds no gap row; `GAP_CARDS` is empty

**Command.**

```bash
test "$(awk -F'\t' 'BEGIN{split("ok|creation fact|granted|not a class, theme, race or archetype choice|no record grants it",a,"|"); for(i in a)S[a[i]]=1} NR>1{if(!($9 in S))n++} END{print n+0}' docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv)" = 0 && test "$(awk '/const GAP_CARDS/{f=1;next} f&&/\];/{exit} f&&/\(/' apps/desktop/src-tauri/src/sf_creation.rs | awk 'END{print NR}')" = 0 && cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop choice_census -- --include-ignored
```

**Pass.** 0 gap rows in this package's census; 0 `GAP_CARDS` lines; the census test shows `1 passed`.

**Closed by.** E6.4a, E6.4b, E6.5, E6.MC.

**Today (2026-12-06).** Fails at the first clause: this package's census does not exist (the `awk` fails and prints
nothing, so `test` fails).

| Part | Value | Command |
|---|---|---|
| Gap rows on STC-45's copy | 27 of 285 rows: `cannot pick` 26, `cannot change` 1 (the other 258: `ok` 192, `not a class, theme, race or archetype choice` 30, `no record grants it` 30, `granted` 5, `creation fact` 1) | the first clause on `docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv`; per verdict `awk -F'\t' 'NR>1{n[$9]++}END{for(k in n)print n[k], k}'` on it |
| `GAP_CARDS` lines | 5: `skill ranks` (E6.5), `cannot pick`, `cannot change`, `gate not enforced`, `count not enforced` (all E6.4) | the second clause |
| Census test | `starfinder_choice_census_every_class_theme_race_and_archetype_choice_has_a_verdict_and_each_gap_a_card` (`sf_creation.rs:1764`); not run | — |

**Does not cover.**

- Choices the census does not enumerate (it lists class, theme, race and archetype choices). A choice outside those
  four kinds is not proved.
- The census proves a pick is offered, saved and changed by the engine; the screen is G-10's two
  `sf-skill-ranks-*` smoke rows.
- Pack B's choice gaps (`scope-draft.md §5`): not this repo's census.

### G-9 — DoD 9: no live line names 0.46 or 0.47 as a retirement version; the legacy wire values stay

**Command.**

```bash
test "$(git grep -n -i -E 'retire in 0\.4[67]|0\.47 stops|until 0\.47' -- . ':!docs/stc' ':!docs/retro' | awk 'END{print NR}')" = 0 && diff <(git show 354fa5e310:scripts/package_name_guard.py | awk '/^LEGACY_WIRE_VALUES/{f=1;next} f&&/^}/{exit} f{split($0,a,"\""); print a[2]}') <(awk '/^LEGACY_WIRE_VALUES/{f=1;next} f&&/^}/{exit} f{split($0,a,"\""); print a[2]}' scripts/package_name_guard.py) && python3 -m unittest scripts/tests/test_package_name_guard.py && test "$(node -p "require('./apps/desktop/package.json').version")" = 0.47.0 && test "$(python3 tools/release/resolve_release_notes.py --repo-root .)" = docs/stc/stc-47-pcgen-import/release-notes.md
```

**Pass.** All clauses exit 0.

**Closed by.** C1 (E7.2 checks the pointer again after any rebase on `develop`, D-19).

**Today (2026-12-06).** Fails at the first clause.

| Part | Value | Command |
|---|---|---|
| Retirement lines | 22 lines in 7 files | the first clause; files: the same `git grep` with `-l` |
| Legacy wire values | diff empty, exit 0; 6 keys | the second clause; keys: the right-hand `awk` piped to `awk 'NF{n++} END{print n}'` |
| Guard unit test | not run | — |
| App version | `0.46.0` | `node -p "require('./apps/desktop/package.json').version"` |
| Pointer | `docs/stc/stc-46-rule-packs/release-notes.md` | `python3 tools/release/resolve_release_notes.py --repo-root .` |

**Does not cover.**

- The regex holds three wordings. A note worded another way is not caught. Known case:
  `apps/desktop/src/update/parseUpdateManifest.test.ts:163` ("the shape 0.47 writes"), which D-18 names; C1 changes
  it and its receipt quotes `grep -n '0\.47 writes' apps/desktop/src/update/parseUpdateManifest.test.ts` printing
  nothing.
- The `diff` proves the six keys are still listed. That they are still accepted rests on the unit test, and an
  installed app upgrading for real rests on E7.5's publish watch.
- Other version surfaces (`Cargo.toml`, `tauri.conf.json`, the lock files) are not read by this command. C1's
  acceptance covers them, not this gate.

### G-10 — DoD 10: nothing that exists breaks

**Command.**

```bash
bash scripts/verify.sh --release && (cd apps/desktop && RUN_DESKTOP_AGENT=g10 node scripts/ui-smoke/run.mjs --only import-errors-section,import-report-decline,load-restore-starter-characters,sf-skill-ranks-creation,sf-skill-ranks-sheet) && gh pr checks tranche-47 | awk -F'\t' '$1 ~ /linux-build-check/{n++; if($2!="pass")bad++} END{exit !(n>0 && !bad)}'
```

**Pass.** The full verify is green, and every `test result: FAILED` line of its log is attributed to its suite by
name in the receipt (there should be none). The five smoke rows are green. At least one `linux-build-check` check on
the pull request reads `pass`, and none reads anything else.

**Closed by.** E0.MC (the baseline), E4.MC, E5.MC, E6.MC, E7.1, E7.5. E7.1 runs the first two parts; E7.5 runs the
third.

**Today (2026-12-06).** Fails.

| Part | Value | Command |
|---|---|---|
| Full verify | not run | — |
| Smoke rows | 1 of 5 in `spec.json` (`load-restore-starter-characters`); the four others absent, so `run.mjs` stops on the first unknown id | `grep -c '"<id>"' apps/desktop/scripts/ui-smoke/spec.json` per id |
| Pull request | none (`[]`) | `gh pr list --head tranche-47 --state all --json number,state` |

**Does not cover.**

- `verify.sh` builds neither the app nor runs the UI smoke; `linux-build-check` is the only place the app is built.
- The smoke rows outside these five. They ran green or not at E0.MC's baseline; G-10 does not re-run them.
- "Every FAILED line attributed" is read from the log by the merge check, not decided by the command.
- The build after merge, and the publish on three systems: E7.5's publish watch.

### G-11 — DoD 11: new work keeps the name rules

**Command.**

```bash
git diff origin/develop...origin/tranche-47 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes && python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json && python3 scripts/test_inventory.py check
```

**Pass.** All three exit 0.

**Closed by.** E0.MC, E4.MC, E5.MC, E6.MC, E7.1 (each merge check runs it, D-17).

**Today (2026-12-06).** Passes, over one commit (`origin/tranche-47` = `b7de7a56a5`).

| Part | Value | Command |
|---|---|---|
| Name and token scan | `name-terms: stdin 287 lines, 0 hits`, exit 0 | the first clause |
| Package names | `PASS: no class rose above the baseline`, exit 0 | the second clause |
| Test inventory | `ok: 1372 units = 1372 inventory rows`, exit 0 | the third clause |

**Does not cover.**

- Commits not yet pushed to `origin/tranche-47`: the scan reads the remote branch.
- Names the guard does not hold. Its hash list is STC-46's (`scripts/name_term_hashes.txt`, read-only for STC-47);
  the E4.12 character's name is not in it; the operator allowed that one name (`decisions.md §7.1`), and G-6
  keeps it to the files of D-24.
- "Named by what it guards" is a review call in each card's adversarial review, not a command. The inventory check
  proves each test file has a row, not that its purpose text is right.

### G-12 — DoD 12: the sweep is done and graphify ran last

**Command.**

```bash
test "$(git ls-remote --heads origin | awk '{sub("refs/heads/","",$2); print $2}' | awk '$0 ~ /^stc47\// || $0=="stc-47-intake"' | awk 'END{print NR}')" = 0 && test "$(git worktree list | awk '/stc47-|stc-47-intake/' | awk 'END{print NR}')" = 0 && test "$(git branch --list 'stc47/*' 'stc-47-intake' | awk 'END{print NR}')" = 0 && test -s docs/retro/pcgen-import-retrospective.md && grep -q -E 'graphify ran at [0-9a-f]{10}' docs/stc/stc-47-pcgen-import/artifacts/epic_7/E7.4_cycle_receipt.md
```

**Pass.** All clauses exit 0. The main checkout, the release check's tree and other bundles' trees may stay (D-23).

**Closed by.** E7.1, E7.4.

**Today (2026-12-06).** Fails.

| Part | Value | Command |
|---|---|---|
| Remote branches | 1 (`stc-47-intake`) | the first clause |
| Worktrees | 1 (`.worktrees/stc-47-intake`) | the second clause |
| Local branches | 1 (`stc-47-intake`) | the third clause |
| Retrospective | absent | `ls docs/retro/pcgen-import-retrospective.md` |
| E7.4 receipt | absent | — |

**Does not cover.**

- The receipt regex takes any 10 hex digits. It does not check that the commit equals `origin/tranche-47`; E7.4's
  receipt also quotes `git rev-parse --short=10 origin/tranche-47` and `git status --porcelain` printing nothing.
- Build folders. `$HOME/cargo-target/stc47-*` is not checked here; E7.1 deletes them and quotes
  `ls -d $HOME/cargo-target/stc47-* 2>/dev/null | awk 'END{print NR}'` printing 0 (0 today).
- A lane branch or tree named outside the `stc47/` and `stc47-` patterns.
- Whether graphify's node-count guard passed. Under the operator ruling of 2026-11-17, an exit 1 is filed and the
  graph stays as it was. E7.4's receipt quotes the exit code, and E7.2's Known issues names it when it is 1.

### G-13 — DoD 13: every row holds and every card is complete

**Command.**

```bash
test "$(awk -F'|' '$2 ~ /^ (C|E)[0-9]/ && $5 !~ /^ complete *$/' docs/stc/stc-47-pcgen-import/kanban.md | awk 'END{print NR}')" = 0 && test "$(awk -F'|' '$2 ~ /^ (C|E)[0-9]/' docs/stc/stc-47-pcgen-import/kanban.md | awk 'END{print NR}')" -ge 58
```

**Pass.** Both clauses exit 0, and G-1 to G-12 passed on the same `origin/tranche-47` commit.

**Closed by.** E7.1 and E7.5 as cards, but no card run decides the row. E7.1 runs the first clause with the E7 rows
left out. E7.5's pre-PR check is the first clause with `&& $2 !~ /E7\.5/` added; it does not stand for DoD row 13.
E7.5's row stays `in-progress` until the merge and the publish are green. The row closes only on the lead's run in
`workflow-instruction.md §11` step 9, after E7.5 is `complete`: G-10's third part, G-12
and G-13 as written, at `origin/tranche-47` = the merged head plus the commit that marks E7.5 `complete`. The lead
pastes all three outputs in `progress.md`, with `git diff --name-only <merged head> origin/tranche-47` to show that
commit touches only the board and `progress.md`. C0, E0.P, E7.2 and E7.3 close no other row; this row holds them.

**Today (2026-12-06).** Fails: the board is not in the repo. The first clause prints 0 on a missing file (rule 3 of
§1); the second prints nothing and `test -ge 58` fails, so the gate holds. On this package's `kanban.md` the second
clause counts 58 card rows, 58 of them `todo`
(`awk -F'|' '$2 ~ /^ (C|E)[0-9]/{print $5}' kanban.md | sort | uniq -c`).

**Does not cover.**

- The board's status column is column 5 (`| ID | Card | Tier | Status | …`). A board laid out another way makes the
  first clause read the wrong cell.
- 58 is a floor. A discovered card raises the count; the gate does not check that each discovered card has a row.
- That the rows above hold on the merged `develop`: E7.5 watches the merge and the publish.
- G-1 to G-9 and G-11 are not re-run at the lead's step 9 commit; they stand from the merged head, which that commit
  differs from only by the board and `progress.md`.

## §3 Gates beside the DoD rows

| ID | Gate | Command | Pass |
|---|---|---|---|
| G-E4 | E4.MC's acceptance (D-22) | G-1 to G-6, run on one commit after every E4 card, E5.MC and E6.MC are `complete` (E4.MC's Depends on) | all six pass; the receipt quotes each `N passed` line and holds G-2's error-line table |
| G-MC | Each merge check (E0.MC, E4.MC, E5.MC, E6.MC) | G-11; `git merge-base --is-ancestor origin/tranche-46 origin/develop` and a rebase when it exits 0 (`decisions.md §8.1`); `git diff --name-only origin/develop...origin/tranche-46 \| awk '/^data\//{n++} END{print n+0}'` | G-11 passes; the STC-46 figures quoted |
| G-W | The wired-integration audit, every code card | the four checks of `docs/governance/no-stub-mvp-doctrine.md` §"Per-cycle audit" over the card's commits | every check passes; output in the cycle receipt |
| G-M | The model is set on every dispatch (`decisions.md §5.4`) | `awk '/agent\(/ && !/model:/' docs/stc/stc-47-pcgen-import/artifacts/cycle_0/workflow.js` | prints nothing (C0, before launch) |

## §4 Traceability: intake → Definition of Done → cards

| Intake / ruling | DoD | Cards |
|---|---|---|
| Item 9, the comparison at 0 (`decisions.md §1.2`) | 1 | E0.3, E0.4, E4.7, E4.8, E4.9, E4.13, E4.13a – E4.13q, E4.MC |
| Rule rulings Q-E1.7-1, -3, -7, -11 (fixes and data, `§2.1`, `§2.2`, `§2.5`, `§2.10`) | 1 | E4.13n1, E4.13n2, E4.13n3, E4.13n4 |
| Rule rulings Q-E1.7-2, -4, -6, -8, -9, -10 (`ruled` rows, `§2.3`, `§2.4`, `§2.6` – `§2.9`) | 1 | E4.13n5 |
| Rule answers of 2026-12-06 (`§7.4` – `§7.8`): Q-4 and Q-5a, b, d are fixes; Q-5c is a `ruled` row (`§2.11`) | 1 | E4.13c, E4.13h, E4.13k, E4.13j; E4.13d |
| Missing traits counted (`§2.10`, D-6) | 1 | E0.2 |
| The two refused files: "Make both work" (`§1.6`); Q-2 "Yes, add it" and Q-3 "Onto its mechanic" (`§7.2`, `§7.3`) | 1, 2 | E5.4, E4.13l1, E6.4a, E4.13l2 |
| Import Errors, no "Import failed" (item 9) | 2, 3 | E4.1, E4.2, E4.3, E4.4, E4.5, E4.MC |
| Languages, biography, notes (item 9) | 4 | E4.6 |
| Books: "Import now, books to 48" (`§1.3`) | 5 | E4.10, E4.11 |
| The starter character (STC-45 `decisions.md §10`; Q-1 "Keep the name", `§7.1`; D-24) | 6 | E4.12 |
| Monster classes: "Keep the first 3 in 47" (`§1.1`) | 7 | E0.1, E5.1, E5.2, E5.3, E5.MC |
| Starfinder rest (`§1.2`); skill ranks "Creation + sheet" (`§1.7`) | 8 | E6.4a, E6.4b, E6.5, E6.MC |
| The upgrade path is not touched (`§1.5`) | 9 | C1 |
| Nothing breaks | 10 | E0.MC, E4.MC, E5.MC, E6.MC, E7.1, E7.5 |
| Name rules (D-17) | 11 | E0.MC, E4.MC, E5.MC, E6.MC, E7.1 |
| The closure includes the sweep; graphify last (`§4.5`) | 12 | E7.1, E7.4 |
| Done is every gate and every card (D-21) | 13 | E7.1, E7.5 |
| Build the package; fan out wide (`§1.9`) | — | C0, E0.P (the run plan); no DoD row of its own |
